//! Cordis plugin status, settings namespace writes and hot reload.
//!
//! Extracted from the server root (W2); the handlers keep the same auth and
//! error mapping and use `AppState`'s configured plugin supervisor.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use dshr_cordis::SettingsError;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

use crate::{AppState, authorize, authorize_service, valid_plugin_name};

/// Cordis plugin control: live status and hot reload.
///
/// Reloading restarts one sidecar (or all of them) and swaps its tools in the
/// serving registry; agent sessions that are already running pick up the new
/// generation on their next tool call, because they hold the same registry.
pub(crate) async fn plugin_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let plugins = state
        .config
        .plugins
        .as_ref()
        .map(|manager| manager.statuses())
        .unwrap_or_default();
    let wasm: Vec<Value> = state
        .wasm()
        .as_ref()
        .map(|manager| {
            manager
                .plugins()
                .into_iter()
                .map(|(name, tools)| json!({"name": name, "tools": tools, "enabled": true}))
                .collect()
        })
        .unwrap_or_default();
    Ok(Json(json!({"plugins": plugins, "wasm": wasm})))
}

/// Settings namespaces exposed by running plugins (C5.6c).
///
/// The web shell renders one generated page per namespace from this descriptor
/// set; secrets are already stripped by the sidecar, so the payload is safe to
/// hand to the page. Writes go back through [`update_plugin_settings`] with the
/// revision the page rendered.
pub(crate) async fn plugin_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let manager = state
        .config
        .plugins
        .as_ref()
        .ok_or(StatusCode::NOT_IMPLEMENTED)?;
    let namespaces = manager.settings_namespaces().await;
    Ok(Json(json!({"namespaces": namespaces})))
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdatePluginSettings {
    plugin: String,
    ns: String,
    #[serde(default)]
    patch: Value,
    /// Revision the page rendered; `None` writes without a fence (CLI/tests).
    #[serde(default)]
    revision: Option<u64>,
}

pub(crate) async fn update_plugin_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<UpdatePluginSettings>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None)
        .map_err(|status| (status, Json(json!({"error": "unauthorized"}))))?;
    let manager = state.config.plugins.as_ref().ok_or((
        StatusCode::NOT_IMPLEMENTED,
        Json(json!({"error": "no plugin supervisor is attached to this server"})),
    ))?;
    match manager
        .update_settings(&body.plugin, &body.ns, body.patch, body.revision)
        .await
    {
        Ok(namespace) => Ok(Json(json!({"namespace": namespace}))),
        Err(SettingsError::UnknownPlugin(plugin)) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("plugin '{plugin}' is not running")})),
        )),
        Err(SettingsError::UnknownNamespace(ns)) => Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("settings namespace '{ns}' is not registered")})),
        )),
        Err(SettingsError::Revision(current)) => Err((
            StatusCode::CONFLICT,
            Json(json!({"error": "settings moved to a newer revision", "revision": current})),
        )),
        Err(SettingsError::Rejected(message)) => {
            Err((StatusCode::BAD_REQUEST, Json(json!({"error": message}))))
        }
        Err(SettingsError::Transport(message)) => {
            Err((StatusCode::BAD_GATEWAY, Json(json!({"error": message}))))
        }
    }
}

#[derive(Debug, Deserialize, Default)]
pub(crate) struct ReloadPlugins {
    #[serde(default)]
    name: Option<String>,
}

pub(crate) async fn reload_plugins(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ReloadPlugins>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    authorize(&state, &headers, None)
        .map_err(|status| (status, Json(json!({"error": "unauthorized"}))))?;
    if state.config.plugins.is_none() && state.config.wasm.is_none() {
        return Err((
            StatusCode::NOT_IMPLEMENTED,
            Json(json!({"error": "no plugin supervisor is attached to this server"})),
        ));
    }
    let errors = if let Some(manager) = state.config.plugins.as_ref() {
        match body.name.clone() {
            Some(name) => {
                if !valid_plugin_name(&name) {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(json!({"error": "invalid plugin name"})),
                    ));
                }
                match manager.reload(&name).await {
                    Ok(()) => Vec::new(),
                    Err(dshr_cordis::CordisError::NotConfigured(_)) => {
                        return Err((
                            StatusCode::NOT_FOUND,
                            Json(json!({"error": format!("plugin '{name}' is not configured")})),
                        ));
                    }
                    Err(error) => vec![json!({"plugin": name, "error": error.to_string()})],
                }
            }
            None => manager
                .reload_all()
                .await
                .into_iter()
                .map(|(plugin, error)| json!({"plugin": plugin, "error": error}))
                .collect(),
        }
    } else {
        Vec::new()
    };
    let wasm_tools = match state.config.wasm.as_ref() {
        Some(wasm) => wasm.sync().await,
        None => 0,
    };
    let status = if errors.is_empty() {
        StatusCode::OK
    } else {
        StatusCode::BAD_GATEWAY
    };
    let statuses = state
        .config
        .plugins
        .as_ref()
        .map(|manager| manager.statuses())
        .unwrap_or_default();
    let payload = json!({"plugins": statuses, "errors": errors, "wasm_tools": wasm_tools});
    if status == StatusCode::OK {
        Ok(Json(payload))
    } else {
        Err((status, Json(payload)))
    }
}

const OFFICIAL_CATALOG: &str = include_str!("official_bundles.json");

#[derive(Debug, Deserialize)]
struct OfficialBundleEntry {
    #[serde(rename = "packageName")]
    package_name: String,
    kind: String,
    title: Value,
    description: Value,
    #[serde(default)]
    experimental: bool,
    #[serde(default)]
    hidden: bool,
    compatible: bool,
    #[serde(default)]
    install: Option<Vec<String>>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    missing: Vec<String>,
    /// Component that owns the remaining compatibility gap (`dshr-host`,
    /// `dshr-runtime`, `dshr-desktop`); absent for compatible entries.
    #[serde(default)]
    owner: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct OfficialCatalog {
    #[serde(default)]
    source: String,
    #[serde(default)]
    verified: String,
    #[serde(default)]
    verified_against: String,
    #[serde(default)]
    entries: Vec<OfficialBundleEntry>,
}

fn official_catalog() -> OfficialCatalog {
    serde_json::from_str(OFFICIAL_CATALOG).unwrap_or_default()
}

fn package_name_of_spec(spec: &str) -> String {
    dshr_npm::PackageSpec::parse(spec)
        .ok()
        .map(|parsed| parsed.name)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| spec.to_owned())
}

fn official_installed_names(state: &AppState) -> std::collections::HashSet<String> {
    let mut names: std::collections::HashSet<String> = state
        .config
        .cordis_plugins
        .iter()
        .map(|(name, _enabled)| name.clone())
        .collect();
    if let Some(manager) = state.config.plugins.as_ref() {
        names.extend(manager.statuses().into_iter().map(|status| status.name));
    }
    names
}

fn official_entry_json(
    entry: &OfficialBundleEntry,
    installed: &std::collections::HashSet<String>,
) -> Value {
    let specs = entry.install.clone().unwrap_or_default();
    let packages: Vec<Value> = specs
        .iter()
        .map(|spec| {
            json!({
                "spec": spec,
                "name": package_name_of_spec(spec),
            })
        })
        .collect();
    let is_installed = installed.contains(&entry.package_name)
        || packages.iter().any(|package| {
            package["name"]
                .as_str()
                .is_some_and(|name| installed.contains(name))
        });
    let recommended = !entry.hidden && matches!(entry.kind.as_str(), "optional" | "connector");
    let installable = entry.compatible && !packages.is_empty();
    let install = if installable {
        json!({"packages": packages, "specs": specs})
    } else {
        Value::Null
    };
    json!({
        "package": entry.package_name,
        "name": entry.package_name,
        "kind": entry.kind,
        "title": entry.title,
        "description": entry.description,
        "experimental": entry.experimental,
        "hidden": entry.hidden,
        "compatible": entry.compatible,
        "installable": installable,
        "installed": is_installed,
        "recommended": recommended,
        "reason": entry.reason,
        "missing": entry.missing,
        "owner": entry.owner,
        "verified": true,
        "install": install,
    })
}

/// Why an official DSH bundle is known to be incompatible with dshr, if it is.
///
/// Structured reason why an official DSH bundle is known to be incompatible
/// with dshr: the missing host capabilities and the component that owns them.
/// Shared by the official install endpoint and the generic npm/market install
/// paths so a known-incompatible official package is refused everywhere. The
/// curated verdict uses the same block shape as a computed host-capability
/// block, but remains authoritative in v1.
pub(crate) fn official_block(name: &str) -> Option<crate::host_capabilities::CapabilityBlock> {
    official_catalog()
        .entries
        .into_iter()
        .find(|entry| entry.package_name == name && !entry.compatible)
        .map(|entry| crate::host_capabilities::CapabilityBlock {
            reason: entry.reason.unwrap_or_default(),
            missing: entry.missing,
            owner: entry.owner.unwrap_or_else(|| "dshr-host".to_owned()),
        })
}

pub(crate) fn official_block_reason(name: &str) -> Option<String> {
    official_block(name).map(|block| block.reason)
}

fn official_entries(state: &AppState) -> (String, String, String, Vec<Value>) {
    let catalog = official_catalog();
    let installed = official_installed_names(state);
    let entries = catalog
        .entries
        .iter()
        .map(|entry| official_entry_json(entry, &installed))
        .collect();
    (
        catalog.source,
        catalog.verified,
        catalog.verified_against,
        entries,
    )
}

fn recommendations_from(entries: &[Value]) -> Vec<Value> {
    entries
        .iter()
        .filter(|entry| entry["recommended"] == Value::Bool(true))
        .cloned()
        .collect()
}

/// Official optional/on-demand/connector bundles with dshr compatibility and
/// install targets. Every entry is verified against the pinned official
/// 0.3.0-rc.1 package set; incompatible entries carry `compatible: false`, a
/// concrete reason, the missing capabilities and an owning component. The
/// official shell/client UI is available, so remaining gaps are host services,
/// session writes, bundle-patch composition, native runtimes or desktop-only
/// frame forwarding — never "client UI missing".
pub(crate) async fn official_bundles(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let (source, verified, verified_against, entries) = official_entries(&state);
    let recommendations = recommendations_from(&entries);
    Ok(Json(json!({
        "source": source,
        "runtime_version": env!("CARGO_PKG_VERSION"),
        "verified": verified,
        "verified_against": verified_against,
        "entries": entries,
        "recommendations": recommendations,
    })))
}

/// The recommendation subset of the official catalog (shipped optional bundles
/// and official connectors), mirroring DSH's `plugin-recommendations` catalog.
pub(crate) async fn plugin_recommendations(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, StatusCode> {
    authorize(&state, &headers, None)?;
    let (source, verified, verified_against, entries) = official_entries(&state);
    let recommendations = recommendations_from(&entries);
    Ok(Json(json!({
        "source": source,
        "runtime_version": env!("CARGO_PKG_VERSION"),
        "verified": verified,
        "verified_against": verified_against,
        "recommendations": recommendations,
    })))
}

#[derive(Debug, Deserialize)]
pub(crate) struct InstallOfficialBundle {
    #[serde(alias = "package")]
    name: String,
}

/// Builds the `dshr plugin npm add` invocation for one official bundle target.
/// Lifecycle scripts stay blocked (`npm_config_ignore_scripts=1`).
fn official_install_command(
    executable: &std::path::Path,
    home: &std::path::Path,
    profile: &str,
    spec: &str,
) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(executable);
    command
        .arg("--home")
        .arg(home)
        .arg("--profile")
        .arg(profile)
        .arg("plugin")
        .arg("npm")
        .arg("add")
        .arg(spec)
        .env("npm_config_ignore_scripts", "1")
        .stdin(std::process::Stdio::null());
    command
}

type ControlError = (StatusCode, Json<Value>);

/// Install one compatible official bundle through the ordinary npm plugin
/// installer. Incompatible official bundle names are refused with their reason.
pub(crate) async fn install_official_bundle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<InstallOfficialBundle>,
) -> Result<Json<Value>, ControlError> {
    authorize_service(&state, &headers)
        .map_err(|status| (status, Json(json!({"error": "unauthorized"}))))?;
    let catalog = official_catalog();
    let Some(entry) = catalog
        .entries
        .iter()
        .find(|entry| entry.package_name == body.name)
    else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("'{}' is not an official DSH bundle", body.name)})),
        ));
    };
    if !entry.compatible {
        let reason = entry
            .reason
            .clone()
            .unwrap_or_else(|| "incompatible with dshr".to_owned());
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": format!(
                    "official bundle '{}' is not compatible with dshr: {reason}",
                    entry.package_name
                ),
                "package": entry.package_name,
                "compatible": false,
                "reason": reason,
                "missing": entry.missing,
                "owner": entry.owner,
            })),
        ));
    }
    let specs = entry.install.clone().unwrap_or_default();
    if specs.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": format!(
                    "official bundle '{}' has no install target",
                    entry.package_name
                )
            })),
        ));
    }
    let executable = std::env::current_exe().map_err(|error| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": error.to_string()})),
        )
    })?;
    let mut ok = true;
    let mut output_text = String::new();
    for spec in &specs {
        let mut command =
            official_install_command(&executable, &state.config.home, &state.config.profile, spec);
        let output = match tokio::time::timeout(Duration::from_secs(180), command.output()).await {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error": error.to_string()})),
                ));
            }
            Err(_) => {
                return Err((
                    StatusCode::GATEWAY_TIMEOUT,
                    Json(json!({"error": "official bundle install timed out"})),
                ));
            }
        };
        output_text.push_str(&String::from_utf8_lossy(&output.stdout));
        output_text.push_str(&String::from_utf8_lossy(&output.stderr));
        if !output.status.success() {
            ok = false;
            break;
        }
    }
    Ok(Json(json!({
        "ok": ok,
        "output": output_text.chars().take(4000).collect::<String>(),
        "package": entry.package_name,
        "specs": specs,
        "compatible": true,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn package_names_of_non_registry_specs_fall_back_to_the_spec() {
        assert_eq!(package_name_of_spec("lodash@^4"), "lodash");
        assert_eq!(package_name_of_spec("@scope/name@1.0.0"), "@scope/name");
        assert_eq!(package_name_of_spec("file:../plugin"), "file:../plugin");
        assert_eq!(
            package_name_of_spec("git+https://example.test/a.git#main"),
            "git+https://example.test/a.git#main"
        );
    }

    #[test]
    fn official_catalog_has_verified_entries_and_keeps_install_targets() {
        let catalog = official_catalog();
        assert_eq!(catalog.entries.len(), 30);
        assert!(!catalog.verified.is_empty());
        assert!(catalog.verified_against.contains("0.3.0-rc.1"));
        let badge = catalog
            .entries
            .iter()
            .find(|entry| entry.package_name == "@deepseek-ai/dsh-experimental-badge-skill-bundle")
            .expect("badge bundle");
        assert!(badge.compatible);
        assert!(badge.owner.is_none());
        assert_eq!(
            badge.install.as_deref(),
            Some(&["@deepseek-ai/dsh-skill-badge@0.3.0-rc.1".to_owned()][..])
        );
        let cua = catalog
            .entries
            .iter()
            .find(|entry| entry.package_name == "@deepseek-ai/dsh-cua-bundle")
            .expect("cua bundle");
        assert!(!cua.compatible);
        assert!(
            cua.reason
                .as_deref()
                .unwrap_or_default()
                .contains("computer-use")
        );
        assert_eq!(cua.owner.as_deref(), Some("dshr-runtime"));
        assert!(cua.install.is_none());
        // Every entry is classified: compatible entries have a verified install
        // target and no gap; incompatible entries name the reason, missing
        // capabilities and owner. No stale client-UI-only reason remains.
        for entry in &catalog.entries {
            let reason = entry.reason.as_deref().unwrap_or_default();
            assert!(
                !reason.contains("client UI runtime (C-full), which dshr does not provide"),
                "{} still has the stale client-UI reason",
                entry.package_name
            );
            if entry.compatible {
                assert!(
                    !entry.install.as_deref().unwrap_or_default().is_empty(),
                    "{}",
                    entry.package_name
                );
                assert!(reason.is_empty(), "{}", entry.package_name);
                assert!(entry.owner.is_none(), "{}", entry.package_name);
                assert!(entry.missing.is_empty(), "{}", entry.package_name);
            } else {
                assert!(entry.install.is_none(), "{}", entry.package_name);
                assert!(!reason.is_empty(), "{}", entry.package_name);
                assert!(!entry.missing.is_empty(), "{}", entry.package_name);
                assert!(
                    entry
                        .owner
                        .as_deref()
                        .is_some_and(|owner| !owner.is_empty()),
                    "{}",
                    entry.package_name
                );
            }
        }
    }

    #[test]
    fn official_install_command_pins_the_spec_and_blocks_scripts() {
        let command = official_install_command(
            Path::new("/bin/dshr"),
            Path::new("/home/user/.dshr"),
            "default",
            "@deepseek-ai/dsh-skill-badge@0.3.0-rc.1",
        );
        let command = command.as_std();
        let args: Vec<&OsStr> = command.get_args().collect();
        assert!(args.contains(&OsStr::new("@deepseek-ai/dsh-skill-badge@0.3.0-rc.1")));
        assert!(
            args.windows(2)
                .any(|pair| pair == [OsStr::new("plugin"), OsStr::new("npm")])
        );
        assert!(command.get_envs().any(|(key, value)| {
            key == OsStr::new("npm_config_ignore_scripts") && value == Some(OsStr::new("1"))
        }));
    }

    #[test]
    fn incompatible_official_packages_are_refused_by_name() {
        assert!(
            official_block_reason("@deepseek-ai/dsh-cua-bundle")
                .is_some_and(|reason| reason.contains("computer-use"))
        );
        assert!(
            official_block_reason("@deepseek-ai/dsh-experimental-badge-skill-bundle").is_none()
        );
        assert!(official_block_reason("some-third-party-plugin").is_none());
    }

    #[test]
    fn official_block_exposes_reason_missing_and_owner() {
        let block = official_block("@deepseek-ai/dsh-cua-bundle").expect("cua block");
        assert!(block.reason.contains("computer-use"), "{}", block.reason);
        assert!(
            block
                .missing
                .iter()
                .any(|item| item == "native-computer-use"),
            "{:?}",
            block.missing
        );
        assert_eq!(block.owner, "dshr-runtime");
        assert!(official_block("@deepseek-ai/dsh-experimental-badge-skill-bundle").is_none());
        assert!(official_block("some-third-party-plugin").is_none());
    }
}
