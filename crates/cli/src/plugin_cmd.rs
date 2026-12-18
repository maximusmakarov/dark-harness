use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use dshr_config::ConfigLoader;
use dshr_core::{DshrError, Result};
use dshr_i18n::current;
use dshr_npm::{InstallOptions, Installer, PackageSpec};
use serde_json::{Value, json};

#[derive(Debug, Args)]
pub struct PluginArgs {
    #[command(subcommand)]
    pub action: PluginAction,
}

#[derive(Debug, Subcommand)]
pub enum PluginAction {
    /// List configured plugins
    List {
        #[arg(long)]
        json: bool,
        /// Include Cordis/npm plugins alongside MCP servers
        #[arg(long)]
        all: bool,
    },
    /// Add or replace an MCP plugin
    Add {
        /// Plugin/server name
        name: String,
        /// Command to launch a stdio server
        #[arg(long)]
        command: Option<String>,
        /// Argument (repeatable)
        #[arg(long = "arg", allow_hyphen_values = true)]
        args: Vec<String>,
        /// Environment entry KEY=VALUE (repeatable)
        #[arg(long = "env")]
        env: Vec<String>,
        /// Streamable HTTP endpoint instead of a command
        #[arg(long)]
        url: Option<String>,
    },
    /// Remove an MCP plugin
    Remove {
        /// Plugin/server name
        name: String,
    },
    /// Generate an Ed25519 key pair for signing WASM plugins
    Keygen {
        /// Where to write the secret key (hex). The public key is printed.
        #[arg(long)]
        out: PathBuf,
    },
    /// Sign a WASM plugin manifest
    Sign {
        /// Path to the plugin manifest (*.yaml)
        manifest: PathBuf,
        /// Secret key file written by `plugin keygen`
        #[arg(long)]
        key: PathBuf,
    },
    /// Verify a WASM plugin manifest signature
    Verify {
        /// Path to the plugin manifest (*.yaml)
        manifest: PathBuf,
        /// Public key (hex); defaults to the manifest `signer` field
        #[arg(long)]
        key: Option<String>,
    },
    /// Install and manage npm/Cordis plugins
    Npm {
        #[command(subcommand)]
        action: NpmAction,
    },
}

#[derive(Debug, Subcommand)]
pub enum NpmAction {
    /// Install an npm package as a Cordis plugin
    Add {
        /// npm spec (package, @scope/name@version, file:…)
        spec: String,
        /// Config name and package name when it cannot be derived from the spec
        #[arg(long)]
        name: Option<String>,
        /// Allow package lifecycle scripts for this install
        /// (preinstall/install/postinstall). Blocked by default; the same
        /// opt-in applies to the legacy npm fallback for unsupported specs.
        #[arg(long)]
        allow_lifecycle_scripts: bool,
        /// Approve exact pending build package names (repeatable). Approved
        /// packages run their install scripts after the safe install pass.
        #[arg(long = "approved-build", value_name = "NAME")]
        approved_builds: Vec<String>,
        /// Require cached registry metadata and tarballs; no network access.
        #[arg(long)]
        offline: bool,
        /// Allow native .node/N-API addons in the sidecar for this plugin.
        #[arg(long)]
        allow_native_addons: bool,
    },
    /// List packages whose install scripts await explicit approval
    PendingBuilds {
        #[arg(long)]
        json: bool,
    },
    /// Approve pending install scripts by package name
    ApproveBuilds {
        /// Pending package names from `pending-builds`
        names: Vec<String>,
    },
    /// Remove an installed Cordis plugin
    Remove {
        /// Plugin name
        name: String,
    },
    /// Update installed Cordis plugins
    Update {
        /// Plugin name; all plugins when omitted
        name: Option<String>,
    },
    /// Enable a Cordis plugin
    Enable { name: String },
    /// Disable a Cordis plugin without removing it
    Disable { name: String },
    /// List configured Cordis plugins
    List {
        #[arg(long)]
        json: bool,
    },
    /// Search the npm registry for Cordis plugins
    Search {
        /// Registry query
        query: String,
        /// Maximum number of hits
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    /// Show npm package metadata
    Info {
        /// Package name
        name: String,
        #[arg(long)]
        json: bool,
    },
}

pub async fn execute(loader: &ConfigLoader, args: &PluginArgs) -> Result<u8> {
    match &args.action {
        PluginAction::List { json, all } => list(loader, *json, *all),
        PluginAction::Add {
            name,
            command,
            args,
            env,
            url,
        } => add(loader, name, command.as_deref(), args, env, url.as_deref()),
        PluginAction::Remove { name } => remove(loader, name),
        PluginAction::Keygen { out } => keygen(out),
        PluginAction::Sign { manifest, key } => sign(manifest, key),
        PluginAction::Verify { manifest, key } => verify(manifest, key.as_deref()),
        PluginAction::Npm { action } => npm(loader, action).await,
    }
}

async fn npm(loader: &ConfigLoader, action: &NpmAction) -> Result<u8> {
    match action {
        NpmAction::Add {
            spec,
            name,
            allow_lifecycle_scripts,
            approved_builds,
            offline,
            allow_native_addons,
        } => {
            npm_add(
                loader,
                spec,
                name.as_deref(),
                &NpmAddOptions {
                    allow_lifecycle_scripts: *allow_lifecycle_scripts,
                    approved_builds: approved_builds.clone(),
                    offline: *offline,
                    allow_native_addons: *allow_native_addons,
                },
            )
            .await
        }
        NpmAction::PendingBuilds { json } => pending_builds(loader, *json),
        NpmAction::ApproveBuilds { names } => approve_builds(loader, names),
        NpmAction::Remove { name } => npm_remove(loader, name),
        NpmAction::Update { name } => npm_update(loader, name.as_deref()).await,
        NpmAction::Enable { name } => npm_set_enabled(loader, name, true),
        NpmAction::Disable { name } => npm_set_enabled(loader, name, false),
        NpmAction::List { json } => npm_list(loader, *json),
        NpmAction::Search { query, limit, json } => npm_search(query, *limit, *json),
        NpmAction::Info { name, json } => npm_info(name, *json),
    }
}

#[derive(Debug, PartialEq)]
struct PackageHit {
    name: String,
    version: String,
    description: String,
}

fn npm_search(query: &str, limit: usize, json: bool) -> Result<u8> {
    let url = format!(
        "https://registry.npmjs.org/-/v1/search?text={}&size={}",
        percent_encode(query),
        limit.clamp(1, 100)
    );
    let body = fetch_url(&url)?;
    let hits = parse_search(&body);
    if hits.is_empty() {
        println!("{}", current().npm_no_packages());
        return Ok(0);
    }
    if json {
        let encoded = serde_json::to_string_pretty(
            &hits
                .iter()
                .map(|hit| {
                    json!({
                        "name": hit.name,
                        "version": hit.version,
                        "description": hit.description
                    })
                })
                .collect::<Vec<_>>(),
        )
        .map_err(|error| DshrError::config(error.to_string()))?;
        println!("{encoded}");
        return Ok(0);
    }
    for hit in hits {
        println!("{}@{} — {}", hit.name, hit.version, hit.description);
    }
    Ok(0)
}

fn npm_info(name: &str, json: bool) -> Result<u8> {
    let url = format!("https://registry.npmjs.org/{}", percent_encode(name));
    let body = fetch_url(&url)?;
    let value: Value = serde_json::from_str(&body)
        .map_err(|error| DshrError::config(format!("invalid registry response: {error}")))?;
    let latest = value["dist-tags"]["latest"].as_str().unwrap_or("unknown");
    let entry = &value["versions"][latest];
    let summary = json!({
        "name": name,
        "version": latest,
        "description": entry["description"].as_str().or_else(|| value["description"].as_str()).unwrap_or(""),
        "homepage": entry["homepage"].as_str().or_else(|| value["homepage"].as_str()).unwrap_or(""),
        "repository": entry["repository"]["url"].as_str().unwrap_or(""),
        "tarball": entry["dist"]["tarball"].as_str().unwrap_or("")
    });
    if json {
        let encoded = serde_json::to_string_pretty(&summary)
            .map_err(|error| DshrError::config(error.to_string()))?;
        println!("{encoded}");
    } else {
        let lang = current();
        println!("{}@{}", name, latest);
        println!("{}", summary["description"].as_str().unwrap_or(""));
        let homepage = summary["homepage"].as_str().unwrap_or("");
        if !homepage.is_empty() {
            println!("{}", lang.npm_homepage(homepage));
        }
        let repository = summary["repository"].as_str().unwrap_or("");
        if !repository.is_empty() {
            println!("{}", lang.npm_repository(repository));
        }
    }
    Ok(0)
}

fn fetch_url(url: &str) -> Result<String> {
    let output = std::process::Command::new("curl")
        .args(["-fsSL", "-H", "User-Agent: dshr-cli", url])
        .output()
        .map_err(|error| DshrError::invalid_input(format!("curl: {error}")))?;
    if !output.status.success() {
        return Err(DshrError::invalid_input(format!(
            "registry request failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn percent_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn parse_search(body: &str) -> Vec<PackageHit> {
    let Ok(value) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    value["objects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|object| {
            let package = &object["package"];
            Some(PackageHit {
                name: package["name"].as_str()?.to_owned(),
                version: package["version"].as_str().unwrap_or("").to_owned(),
                description: package["description"].as_str().unwrap_or("").to_owned(),
            })
        })
        .collect()
}

fn npm_binary() -> String {
    std::env::var("DSHR_NPM").unwrap_or_else(|_| "npm".to_owned())
}

fn install_dir(loader: &ConfigLoader, name: &str) -> PathBuf {
    let home = PathBuf::from(loader.home());
    let home = if home.is_absolute() {
        home
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(&home))
            .unwrap_or(home)
    };
    let packages = home.join("cordis").join("packages");
    if loader.profile() == "default" {
        packages.join(name)
    } else {
        packages.join(loader.profile()).join(name)
    }
}

fn plugin_config_path(loader: &ConfigLoader) -> PathBuf {
    if loader.profile() == "default" {
        loader.user_path()
    } else {
        loader.profile_path()
    }
}

#[derive(Debug, Clone, Default)]
struct NpmAddOptions {
    allow_lifecycle_scripts: bool,
    approved_builds: Vec<String>,
    offline: bool,
    allow_native_addons: bool,
}

async fn npm_add(
    loader: &ConfigLoader,
    spec: &str,
    requested_name: Option<&str>,
    options: &NpmAddOptions,
) -> Result<u8> {
    let mut parsed = match PackageSpec::parse(spec) {
        Ok(parsed) => parsed,
        Err(_) if uses_legacy_fallback(spec) => {
            // Only specs the built-in resolver cannot express (a remote
            // tarball URL, a root `workspace:` spec) still use the legacy npm
            // fallback; a malformed or refused git/local spec must keep the
            // resolver's error instead of bypassing validation through npm.
            return npm_add_legacy(loader, spec, requested_name, options);
        }
        Err(error) => return Err(error),
    };
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    parsed.resolve_local_paths(&cwd)?;
    // Keep the user's spec (a branch, not the pinned commit) in package.json;
    // the lock file records the resolved commit for reproducibility, and
    // `plugin npm update` can resolve the branch again.
    let manifest_spec = parsed.manifest_spec();
    let mut installer = Installer::for_home(loader.home());
    if options.offline {
        installer = installer.offline();
    }
    let package = installer.resolve_package_name(&mut parsed, options.offline)?;
    let name = requested_name.unwrap_or(&package).to_owned();
    let dir = install_dir(loader, &name);
    std::fs::create_dir_all(&dir)?;
    let report = installer
        .install(
            &dir,
            std::slice::from_ref(&parsed),
            &InstallOptions {
                offline: options.offline,
                include_optional: true,
            },
        )
        .await?;
    let entry = dir.join("node_modules").join(&package);
    if !entry.is_dir() {
        return Err(DshrError::invalid_input(format!(
            "npm installed no package directory at {}",
            entry.display()
        )));
    }
    write_package_json(&dir, &name, &[(&package, &manifest_spec)])?;
    let pending = apply_build_policy(loader, &dir, options)?;
    report_native_addons(&dir, options.allow_native_addons)?;
    let version = report.version_of(&package).unwrap_or("?").to_owned();
    let mut root = load_raw(loader)?;
    let plugins = cordis_mut(&mut root)?;
    plugins.retain(|plugin| plugin["name"].as_str() != Some(&name));
    let mut entry_json = json!({
        "name": name,
        "entry": entry.display().to_string(),
        "enabled": true
    });
    if options.allow_native_addons {
        entry_json["allow_native_addons"] = json!(true);
    }
    plugins.push(entry_json);
    save_raw(loader, &root)?;
    println!("{}", current().plugin_added(&name));
    print_sandbox_note("Cordis plugin", &name);
    println!(
        "resolved {package}@{version} into {} ({} packages)",
        entry.display(),
        report.packages.len()
    );
    report_pending_builds(&pending);
    Ok(0)
}

/// npm fallback for specs the registry resolver does not handle.
fn npm_add_legacy(
    loader: &ConfigLoader,
    spec: &str,
    requested_name: Option<&str>,
    options: &NpmAddOptions,
) -> Result<u8> {
    let fallback_package = package_name(spec)
        .or_else(|| requested_name.map(ToOwned::to_owned))
        .ok_or_else(|| {
            DshrError::invalid_input(
                "cannot derive the package name; pass --name for file/git specs",
            )
        })?;
    let name = requested_name.unwrap_or(&fallback_package).to_owned();
    let dir = install_dir(loader, &name);
    std::fs::create_dir_all(&dir)?;
    let npm = npm_binary();
    ensure_tool(&npm, "npm")?;
    if is_git_spec(spec) {
        ensure_tool("git", "git")?;
    }
    run_npm(&npm, &["init", "-y"], &dir, false, options.offline)?;
    run_npm(
        &npm,
        &["install", "--prefix", &dir.display().to_string(), spec],
        &dir,
        false,
        options.offline,
    )?;
    let package = installed_package_name(&dir).unwrap_or(fallback_package);
    let entry = dir.join("node_modules").join(&package);
    if !entry.is_dir() {
        return Err(DshrError::invalid_input(format!(
            "npm installed no package directory at {}",
            entry.display()
        )));
    }
    let pending = apply_build_policy(loader, &dir, options)?;
    report_native_addons(&dir, options.allow_native_addons)?;
    let mut root = load_raw(loader)?;
    let plugins = cordis_mut(&mut root)?;
    plugins.retain(|plugin| plugin["name"].as_str() != Some(&name));
    let mut entry_json = json!({
        "name": name,
        "entry": entry.display().to_string(),
        "enabled": true
    });
    if options.allow_native_addons {
        entry_json["allow_native_addons"] = json!(true);
    }
    plugins.push(entry_json);
    save_raw(loader, &root)?;
    println!("{}", current().plugin_added(&name));
    print_sandbox_note("Cordis plugin", &name);
    report_pending_builds(&pending);
    Ok(0)
}

fn npm_remove(loader: &ConfigLoader, name: &str) -> Result<u8> {
    let mut root = load_raw(loader)?;
    let plugins = cordis_mut(&mut root)?;
    let before = plugins.len();
    plugins.retain(|plugin| plugin["name"].as_str() != Some(name));
    if plugins.len() == before {
        return Err(DshrError::not_found(format!(
            "Cordis plugin '{name}' not found"
        )));
    }
    save_raw(loader, &root)?;
    let dir = install_dir(loader, name);
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir)?;
    }
    println!("{}", current().plugin_removed(name));
    Ok(0)
}

fn npm_set_enabled(loader: &ConfigLoader, name: &str, enabled: bool) -> Result<u8> {
    let mut root = load_raw(loader)?;
    if !set_cordis_enabled(&mut root, name, enabled)? {
        return Err(DshrError::not_found(format!(
            "Cordis plugin '{name}' not found"
        )));
    }
    save_raw(loader, &root)?;
    println!("{}", current().plugin_state(name, enabled));
    Ok(0)
}

fn set_cordis_enabled(root: &mut Value, name: &str, enabled: bool) -> Result<bool> {
    let plugins = cordis_mut(root)?;
    let mut found = false;
    for plugin in plugins.iter_mut() {
        if plugin["name"].as_str() == Some(name) {
            plugin["enabled"] = json!(enabled);
            found = true;
        }
    }
    Ok(found)
}

async fn npm_update(loader: &ConfigLoader, name: Option<&str>) -> Result<u8> {
    let config = loader.load()?.config;
    let plugins: Vec<_> = config
        .plugins
        .cordis
        .iter()
        .filter(|plugin| name.is_none_or(|name| plugin.name == name))
        .cloned()
        .collect();
    if plugins.is_empty() {
        return Err(DshrError::not_found(format!(
            "Cordis plugin '{}' not found",
            name.unwrap_or("*")
        )));
    }
    let installer = Installer::for_home(loader.home());
    for plugin in plugins {
        let dir = install_dir(loader, &plugin.name);
        let specs = read_dependencies(&dir)?;
        if specs.is_empty() {
            // Installs created by the npm binary (or a plugin whose
            // dependencies use a spec the resolver does not express) keep
            // their own package.json shape; let npm update them.
            let npm = npm_binary();
            run_npm(
                &npm,
                &["update", "--prefix", &dir.display().to_string()],
                &dir,
                false,
                false,
            )?;
        } else {
            let report = installer
                .install(
                    &dir,
                    &specs,
                    &InstallOptions {
                        include_optional: true,
                        ..InstallOptions::default()
                    },
                )
                .await?;
            let pending = apply_build_policy(loader, &dir, &NpmAddOptions::default())?;
            report_pending_builds(&pending);
            println!(
                "{} ({} packages, {})",
                current().plugin_updated(&plugin.name),
                report.packages.len(),
                report.lock_path.display()
            );
            continue;
        }
        let pending = apply_build_policy(loader, &dir, &NpmAddOptions::default())?;
        report_pending_builds(&pending);
        println!("{}", current().plugin_updated(&plugin.name));
    }
    Ok(0)
}

/// Reads `dependencies` from an installed plugin's package.json.
fn read_dependencies(dir: &Path) -> Result<Vec<PackageSpec>> {
    let path = dir.join("package.json");
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Ok(Vec::new());
    };
    let value: Value = serde_json::from_str(&body).map_err(|error| {
        DshrError::config(format!(
            "npm: {} is not valid JSON: {error}",
            path.display()
        ))
    })?;
    let mut specs = Vec::new();
    if let Some(dependencies) = value.get("dependencies").and_then(Value::as_object) {
        for (name, requirement) in dependencies {
            if let Some(requirement) = requirement.as_str() {
                match PackageSpec::for_dependency(name, requirement) {
                    Ok(spec) => specs.push(spec),
                    Err(error) => {
                        // A URL tarball or another unsupported form: leave the
                        // whole update to the legacy npm path instead of
                        // silently dropping a dependency.
                        tracing::warn!(%name, %requirement, %error, "npm: dependency needs the legacy npm path");
                        return Ok(Vec::new());
                    }
                }
            }
        }
    }
    Ok(specs)
}

fn write_package_json(dir: &Path, name: &str, dependencies: &[(&str, &str)]) -> Result<()> {
    let mut map = serde_json::Map::new();
    for (package, requirement) in dependencies {
        map.insert((*package).to_owned(), json!(requirement));
    }
    let document = json!({
        "name": name,
        "private": true,
        "dependencies": map,
    });
    let encoded = serde_json::to_vec_pretty(&document)
        .map_err(|error| DshrError::config(format!("npm: package.json: {error}")))?;
    std::fs::write(dir.join("package.json"), encoded)?;
    Ok(())
}

fn npm_list(loader: &ConfigLoader, json: bool) -> Result<u8> {
    let config = loader.load()?.config;
    if json {
        let encoded = serde_json::to_string_pretty(&config.plugins.cordis)
            .map_err(|error| DshrError::config(error.to_string()))?;
        println!("{encoded}");
        return Ok(0);
    }
    if config.plugins.cordis.is_empty() {
        println!("{}", current().no_plugins());
        return Ok(0);
    }
    for plugin in config.plugins.cordis {
        println!(
            "{}: {} ({})",
            plugin.name,
            plugin.entry.display(),
            if plugin.enabled {
                current().enabled()
            } else {
                current().disabled()
            }
        );
    }
    Ok(0)
}

fn run_npm(
    npm: &str,
    args: &[&str],
    dir: &Path,
    allow_lifecycle_scripts: bool,
    offline: bool,
) -> Result<()> {
    let output = npm_command(npm, args, dir, allow_lifecycle_scripts, offline)
        .output()
        .map_err(|error| DshrError::invalid_input(format!("run {npm}: {error}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr
            .chars()
            .rev()
            .take(600)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        return Err(DshrError::invalid_input(format!(
            "{npm} {} failed: {tail}",
            args.join(" ")
        )));
    }
    Ok(())
}

/// Builds one npm invocation. Package lifecycle scripts are disabled by default
/// (`npm_config_ignore_scripts=1`) and run only when the caller explicitly opted
/// in with `dshr plugin npm add --allow-lifecycle-scripts`.
fn npm_command(
    npm: &str,
    args: &[&str],
    dir: &Path,
    allow_lifecycle_scripts: bool,
    offline: bool,
) -> std::process::Command {
    let mut command = std::process::Command::new(npm);
    command.args(args).current_dir(dir);
    if !allow_lifecycle_scripts {
        command.env("npm_config_ignore_scripts", "1");
    }
    if offline {
        command.env("npm_config_offline", "true");
    }
    command
}

fn ensure_tool(program: &str, label: &str) -> Result<()> {
    match std::process::Command::new(program)
        .arg("--version")
        .output()
    {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(DshrError::invalid_input(format!(
            "{label} is required for this spec but `{program} --version` failed: {}",
            output.status
        ))),
        Err(error) => Err(DshrError::invalid_input(format!(
            "{label} is required for this spec but could not be started: {error}; install {label} or use a registry package spec"
        ))),
    }
}

fn is_git_spec(spec: &str) -> bool {
    let spec = spec.trim();
    spec.starts_with("git+")
        || spec.starts_with("git:")
        || spec.starts_with("git@")
        || spec.starts_with("github:")
        || spec.starts_with("gitlab:")
        || spec.starts_with("bitbucket:")
        || (spec.starts_with("http") && spec.contains(".git"))
}

/// Specs outside the built-in resolver that keep the legacy npm fallback.
fn uses_legacy_fallback(spec: &str) -> bool {
    let spec = spec.trim();
    spec.starts_with("workspace:")
        || ((spec.starts_with("http://") || spec.starts_with("https://")) && !is_git_spec(spec))
}

fn apply_build_policy(
    loader: &ConfigLoader,
    dir: &Path,
    options: &NpmAddOptions,
) -> Result<Vec<String>> {
    use dshr_npm::build_policy::{self, BuildDecision};

    let scripts = build_policy::script_package_paths(&dir.join("node_modules"));
    let mut policy = build_policy::read(loader.home())?;
    let pending_before = policy.pending();
    for name in &options.approved_builds {
        if !scripts.iter().any(|(item, _)| item == name) && !pending_before.contains(name) {
            return Err(DshrError::invalid_input(format!(
                "build approval for '{name}' is stale: it is not a pending build script"
            )));
        }
    }
    let mut changed = false;
    let mut run: Vec<(String, PathBuf)> = Vec::new();
    for (name, path) in &scripts {
        let decision = policy.decision(name);
        let requested = options
            .approved_builds
            .iter()
            .any(|requested| requested == name);
        if decision == Some(BuildDecision::Denied) {
            if requested {
                return Err(DshrError::invalid_input(format!(
                    "build scripts for '{name}' are denied in the build policy"
                )));
            }
            continue;
        }
        if requested || options.allow_lifecycle_scripts || decision == Some(BuildDecision::Approved)
        {
            run.push((name.clone(), path.clone()));
        } else if decision.is_none() && !options.allow_lifecycle_scripts {
            policy
                .allow_builds
                .insert(name.clone(), BuildDecision::Undecided);
            changed = true;
        }
    }
    for name in &options.approved_builds {
        if policy.decision(name) != Some(BuildDecision::Approved) {
            policy
                .allow_builds
                .insert(name.clone(), BuildDecision::Approved);
            changed = true;
        }
    }
    if changed {
        build_policy::save(loader.home(), &policy)?;
    }
    for (name, path) in &run {
        run_package_scripts(name, path)?;
    }
    Ok(policy.pending())
}

/// Runs the approved `preinstall`/`install`/`postinstall` scripts of one
/// package directly, with npm-style environment and `node_modules/.bin` on
/// `PATH`. No other package is touched.
fn run_package_scripts(name: &str, package_dir: &Path) -> Result<()> {
    let manifest_path = package_dir.join("package.json");
    let text = std::fs::read_to_string(&manifest_path).map_err(|error| {
        DshrError::config(format!(
            "npm: cannot read {}: {error}",
            manifest_path.display()
        ))
    })?;
    let value: Value = serde_json::from_str(&text).map_err(|error| {
        DshrError::config(format!(
            "npm: {} is not valid JSON: {error}",
            manifest_path.display()
        ))
    })?;
    let Some(scripts) = value.get("scripts").and_then(Value::as_object) else {
        return Ok(());
    };
    let mut bin_paths = lifecycle_bin_paths(package_dir);
    bin_paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path_value = std::env::join_paths(&bin_paths).unwrap_or_default();
    for event in ["preinstall", "install", "postinstall"] {
        let Some(script) = scripts.get(event).and_then(Value::as_str) else {
            continue;
        };
        if script.trim().is_empty() {
            continue;
        }
        let mut script_file: Option<PathBuf> = None;
        let mut command = if cfg!(windows) {
            // `cmd /C <script>` through std's argv quoting mangles embedded
            // quotes (`node -e "..."`). Stage the npm lifecycle script as a
            // .cmd file, exactly as a user would run it in cmd.exe.
            let path = std::env::temp_dir().join(format!(
                "dshr-lifecycle-{}-{event}-{}.cmd",
                std::process::id(),
                uuid::Uuid::new_v4().simple()
            ));
            std::fs::write(&path, format!("@echo off\r\n{script}\r\n")).map_err(|error| {
                DshrError::invalid_input(format!(
                    "npm: build script {name} ({event}) could not be staged: {error}"
                ))
            })?;
            script_file = Some(path.clone());
            let mut command = std::process::Command::new("cmd");
            command.args(["/D", "/C"]).arg(&path);
            command
        } else {
            let mut command = std::process::Command::new("sh");
            command.args(["-c", script]);
            command
        };
        command.current_dir(package_dir);
        command.env("PATH", &path_value);
        command.env("npm_lifecycle_event", event);
        command.env("npm_lifecycle_script", script);
        command.env("npm_package_json", &manifest_path);
        command.env("npm_package_name", name);
        if let Some(version) = value.get("version").and_then(Value::as_str) {
            command.env("npm_package_version", version);
        }
        let result = command.output();
        if let Some(path) = &script_file {
            let _ = std::fs::remove_file(path);
        }
        let output = result.map_err(|error| {
            DshrError::invalid_input(format!(
                "npm: build script {name} ({event}) could not start: {error}"
            ))
        })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(DshrError::invalid_input(format!(
                "npm: build script {name} ({event}) failed: {}",
                stderr
                    .chars()
                    .rev()
                    .take(600)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            )));
        }
    }
    Ok(())
}

fn lifecycle_bin_paths(package_dir: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for ancestor in package_dir.ancestors() {
        let bin = ancestor.join("node_modules").join(".bin");
        if bin.is_dir() {
            paths.push(bin);
        }
        if ancestor
            .file_name()
            .is_some_and(|name| name == "node_modules")
        {
            break;
        }
    }
    paths
}

fn report_pending_builds(pending: &[String]) {
    if pending.is_empty() {
        return;
    }
    eprintln!(
        "warning: build scripts await approval for: {}; run `dshr plugin npm approve-builds <name>`",
        pending.join(", ")
    );
}

fn report_native_addons(dir: &Path, allowed: bool) -> Result<()> {
    if !has_native_addons(&dir.join("node_modules")) {
        return Ok(());
    }
    if allowed {
        eprintln!(
            "warning: native .node/N-API addons detected; loading is enabled for this plugin (allow_native_addons=true). Review the package before trusting it."
        );
    } else {
        eprintln!(
            "warning: native .node/N-API addons detected; the sidecar blocks native addons by default. Review the package, then pass --allow-native-addons or set plugins.cordis[].allow_native_addons=true."
        );
    }
    Ok(())
}

fn has_native_addons(root: &Path) -> bool {
    let mut budget = 20_000_usize;
    has_native_addons_walk(root, 0, &mut budget)
}

fn has_native_addons_walk(directory: &Path, depth: usize, budget: &mut usize) -> bool {
    if depth > 12 || *budget == 0 {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return false;
    };
    for entry in entries.flatten() {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if has_native_addons_walk(&entry.path(), depth + 1, budget) {
                return true;
            }
        } else if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "node")
        {
            return true;
        }
    }
    false
}

fn pending_builds(loader: &ConfigLoader, json: bool) -> Result<u8> {
    use dshr_npm::build_policy::{self, BuildDecision};

    let policy = build_policy::read(loader.home())?;
    let pending = policy.pending();
    if json {
        let allow: serde_json::Map<String, Value> = policy
            .allow_builds
            .iter()
            .map(|(name, decision)| {
                let value = match decision {
                    BuildDecision::Approved => json!(true),
                    BuildDecision::Denied => json!(false),
                    BuildDecision::Undecided => json!(build_policy::UNDECIDED),
                };
                (name.clone(), value)
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"pendingBuilds": pending, "allowBuilds": allow}))
                .map_err(|error| DshrError::config(error.to_string()))?
        );
    } else if pending.is_empty() {
        println!("no pending builds");
    } else {
        for name in pending {
            println!("{name}");
        }
    }
    Ok(0)
}

fn approve_builds(loader: &ConfigLoader, names: &[String]) -> Result<u8> {
    if names.is_empty() {
        return Err(DshrError::invalid_input(
            "approve-builds requires at least one package name",
        ));
    }
    let pending = dshr_npm::build_policy::approve(loader.home(), names)?;
    println!("approved build scripts: {}", names.join(", "));
    report_pending_builds(&pending);
    Ok(0)
}

fn package_name(spec: &str) -> Option<String> {
    let spec = spec.trim();
    if spec.is_empty()
        || spec.starts_with("file:")
        || spec.starts_with("link:")
        || spec.starts_with("portal:")
        || spec.starts_with("workspace:")
        || spec.starts_with('.')
        || spec.starts_with('/')
        || spec.starts_with("git")
        || spec.starts_with("github:")
        || spec.starts_with("gitlab:")
        || spec.starts_with("bitbucket:")
        || spec.starts_with("http")
    {
        return None;
    }
    if let Some(rest) = spec.strip_prefix('@') {
        let slash = rest.find('/')?;
        let after = &rest[slash + 1..];
        let end = after.find('@').unwrap_or(after.len());
        Some(format!("@{}/{}", &rest[..slash], &after[..end]))
    } else {
        let end = spec.find('@').unwrap_or(spec.len());
        Some(spec[..end].to_owned())
    }
}

fn installed_package_name(dir: &Path) -> Option<String> {
    let node_modules = dir.join("node_modules");
    let body = std::fs::read_to_string(dir.join("package.json")).ok()?;
    let value: Value = serde_json::from_str(&body).ok()?;
    if let Some(dependencies) = value.get("dependencies").and_then(Value::as_object) {
        for name in dependencies.keys() {
            if node_modules.join(name).is_dir() {
                return Some(name.clone());
            }
        }
    }
    let entries = std::fs::read_dir(&node_modules).ok()?;
    for entry in entries.flatten() {
        if !entry.file_type().ok()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('@') {
            let children = std::fs::read_dir(entry.path()).ok()?;
            for child in children.flatten() {
                if child.path().join("package.json").is_file() {
                    return Some(format!("{name}/{}", child.file_name().to_string_lossy()));
                }
            }
        } else if entry.path().join("package.json").is_file() {
            return Some(name);
        }
    }
    None
}

fn keygen(out: &Path) -> Result<u8> {
    let (public, secret) = dshr_wasm::generate_keypair()
        .map_err(|error| DshrError::invalid_input(error.to_string()))?;
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, format!("{secret}\n"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(out, std::fs::Permissions::from_mode(0o600))?;
    }
    println!(
        "{}",
        current().plugin_key_written(&out.display().to_string())
    );
    println!("{}", current().plugin_public_key(&public));
    Ok(0)
}

fn sign(manifest: &Path, key_path: &Path) -> Result<u8> {
    let secret = std::fs::read_to_string(key_path)?.trim().to_owned();
    let public = dshr_wasm::sign_manifest(manifest, &secret)
        .map_err(|error| DshrError::invalid_input(error.to_string()))?;
    println!(
        "{}",
        current().plugin_signed(&manifest.display().to_string())
    );
    println!("{}", current().plugin_public_key(&public));
    Ok(0)
}

fn verify(manifest: &Path, key: Option<&str>) -> Result<u8> {
    let key = match key {
        Some(key) => key.to_owned(),
        None => {
            let text = std::fs::read_to_string(manifest)?;
            let value: Value = serde_saphyr::from_str(&text).map_err(|error| {
                DshrError::config(format!("parse {}: {error}", manifest.display()))
            })?;
            value["signer"]
                .as_str()
                .ok_or_else(|| {
                    DshrError::invalid_input(
                        "manifest has no `signer`; pass --key with the public key",
                    )
                })?
                .to_owned()
        }
    };
    dshr_wasm::verify_manifest(manifest, &key)
        .map_err(|error| DshrError::invalid_input(error.to_string()))?;
    println!(
        "{}",
        current().plugin_verified(&manifest.display().to_string())
    );
    Ok(0)
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
struct PluginRow {
    kind: &'static str,
    name: String,
    source: String,
    enabled: bool,
}

fn inventory_rows(config: &dshr_config::Config, home: &Path, cwd: &Path) -> Vec<PluginRow> {
    let mut rows = Vec::new();
    for server in &config.mcp.servers {
        rows.push(PluginRow {
            kind: "mcp",
            name: server.name.clone(),
            source: server.url.clone().unwrap_or_else(|| {
                let mut source = server.command.clone();
                if !server.args.is_empty() {
                    source.push(' ');
                    source.push_str(&server.args.join(" "));
                }
                source
            }),
            enabled: server.enabled,
        });
    }
    for plugin in &config.plugins.cordis {
        rows.push(PluginRow {
            kind: "cordis",
            name: plugin.name.clone(),
            source: plugin.entry.display().to_string(),
            enabled: plugin.enabled,
        });
    }
    if let Ok(policy) = dshr_wasm::SignaturePolicy::new(&config.plugins.trusted_keys) {
        let dirs = [home.join("plugins"), cwd.join(".dshr/plugins")];
        for plugin in dshr_wasm::discover(&dirs, &policy) {
            let tools = plugin.tools().map_or(0, |tools| tools.len());
            rows.push(PluginRow {
                kind: "wasm",
                name: plugin.name().to_owned(),
                source: format!("{tools} tool(s)"),
                enabled: true,
            });
        }
    }
    rows
}

fn list(loader: &ConfigLoader, json: bool, all: bool) -> Result<u8> {
    let config = loader.load()?.config;
    if all {
        let cwd = std::env::current_dir().unwrap_or_else(|_| loader.home().to_path_buf());
        let rows = inventory_rows(&config, loader.home(), &cwd);
        if json {
            let encoded = serde_json::to_string_pretty(&rows)
                .map_err(|error| DshrError::config(format!("serialize plugins: {error}")))?;
            println!("{encoded}");
            return Ok(0);
        }
        if rows.is_empty() {
            println!("{}", current().no_plugins());
            return Ok(0);
        }
        println!("{:<8} {:<24} {:<40} ENABLED", "KIND", "NAME", "SOURCE");
        for row in rows {
            println!(
                "{:<8} {:<24} {:<40} {}",
                row.kind,
                row.name,
                row.source,
                if row.enabled {
                    current().enabled()
                } else {
                    current().disabled()
                }
            );
        }
        return Ok(0);
    }
    if json {
        let encoded = serde_json::to_string_pretty(&config.mcp.servers)
            .map_err(|error| DshrError::config(format!("serialize plugins: {error}")))?;
        println!("{encoded}");
        return Ok(0);
    }
    if config.mcp.servers.is_empty() {
        println!("{}", current().no_plugins());
        return Ok(0);
    }
    for server in config.mcp.servers {
        println!(
            "{}: {} {} ({})",
            server.name,
            server.url.as_deref().unwrap_or(&server.command),
            server.args.join(" "),
            if server.enabled {
                current().enabled()
            } else {
                current().disabled()
            }
        );
    }
    Ok(0)
}

fn add(
    loader: &ConfigLoader,
    name: &str,
    command: Option<&str>,
    args: &[String],
    env: &[String],
    url: Option<&str>,
) -> Result<u8> {
    if command.is_none() && url.is_none() {
        return Err(DshrError::invalid_input(
            "plugin add requires --command or --url",
        ));
    }
    let mut root = load_raw(loader)?;
    let mut environment = BTreeMap::new();
    for entry in env {
        let Some((key, value)) = entry.split_once('=') else {
            return Err(DshrError::invalid_input(format!(
                "invalid --env '{entry}', expected KEY=VALUE"
            )));
        };
        environment.insert(key.to_owned(), value.to_owned());
    }

    let servers = servers_mut(&mut root)?;
    servers.retain(|server| server["name"].as_str() != Some(name));
    servers.push(json!({
        "name": name,
        "command": command.unwrap_or_default(),
        "args": args,
        "env": environment,
        "url": url,
        "enabled": true
    }));
    save_raw(loader, &root)?;
    println!("{}", current().plugin_added(name));
    print_sandbox_note("MCP server", name);
    Ok(0)
}

/// Announces the sandbox policy after an install/add and warns where the
/// platform cannot enforce it (the process will then be refused fail-closed).
fn print_sandbox_note(kind: &str, name: &str) {
    let backend = dshr_sandbox::Sandbox::platform_backend();
    if !backend.available() {
        eprintln!(
            "warning: platform sandbox backend '{}' is unavailable on this host; {kind} '{name}' will be refused until it is available (set sandbox.mode: danger-full-access explicitly to opt out)",
            backend.name()
        );
        return;
    }
    if !backend.network_allow_supported() {
        eprintln!(
            "note: {kind} '{name}' runs in the platform sandbox ({}, workspace-write by default, network denied because this backend cannot allow it); only install code you trust",
            backend.name()
        );
        return;
    }
    eprintln!(
        "note: {kind} '{name}' runs in the platform sandbox ({}, workspace-write, network allowed by default); only install code you trust",
        backend.name()
    );
}

fn remove(loader: &ConfigLoader, name: &str) -> Result<u8> {
    let mut root = load_raw(loader)?;
    let servers = servers_mut(&mut root)?;
    let before = servers.len();
    servers.retain(|server| server["name"].as_str() != Some(name));
    if servers.len() == before {
        return Err(DshrError::not_found(format!("plugin '{name}' not found")));
    }
    save_raw(loader, &root)?;
    println!("{}", current().plugin_removed(name));
    Ok(0)
}

fn cordis_mut(root: &mut Value) -> Result<&mut Vec<Value>> {
    if !root.is_object() {
        return Err(DshrError::config("configuration root must be a mapping"));
    }
    let plugins = root
        .as_object_mut()
        .ok_or_else(|| DshrError::config("configuration root must be a mapping"))?
        .entry("plugins")
        .or_insert_with(|| json!({"cordis": []}));
    let cordis = plugins
        .as_object_mut()
        .ok_or_else(|| DshrError::config("plugins must be a mapping"))?
        .entry("cordis")
        .or_insert_with(|| json!([]));
    cordis
        .as_array_mut()
        .ok_or_else(|| DshrError::config("plugins.cordis must be a list"))
}

fn load_raw(loader: &ConfigLoader) -> Result<Value> {
    let path = plugin_config_path(loader);
    if !path.is_file() {
        return Ok(json!({
            "version": 1,
            "mcp": {"servers": []}
        }));
    }
    let text = std::fs::read_to_string(&path)?;
    serde_saphyr::from_str(&text)
        .map_err(|error| DshrError::config(format!("parse {}: {error}", path.display())))
}

fn save_raw(loader: &ConfigLoader, value: &Value) -> Result<()> {
    let path = plugin_config_path(loader);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_saphyr::to_string(value)
        .map_err(|error| DshrError::config(format!("serialize config: {error}")))?;
    std::fs::write(&path, text)?;
    Ok(())
}

fn servers_mut(root: &mut Value) -> Result<&mut Vec<Value>> {
    if !root.is_object() {
        return Err(DshrError::config("configuration root must be a mapping"));
    }
    let mcp = root
        .as_object_mut()
        .ok_or_else(|| DshrError::config("configuration root must be a mapping"))?
        .entry("mcp")
        .or_insert_with(|| json!({"servers": []}));
    let servers = mcp
        .as_object_mut()
        .ok_or_else(|| DshrError::config("mcp must be a mapping"))?
        .entry("servers")
        .or_insert_with(|| json!([]));
    servers
        .as_array_mut()
        .ok_or_else(|| DshrError::config("mcp.servers must be a list"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_policy_records_pending_then_runs_only_approved_postinstall() {
        if std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_err()
        {
            eprintln!("node is not installed; skipping build-policy test");
            return;
        }
        let home = tempfile::tempdir().expect("home");
        let loader = ConfigLoader::new(home.path(), "default");
        let dir = install_dir(&loader, "demo");
        let package = dir.join("node_modules/demo-pkg");
        std::fs::create_dir_all(&package).expect("package dir");
        std::fs::write(
            package.join("package.json"),
            json!({
                "name": "demo-pkg",
                "version": "1.0.0",
                "scripts": {
                    "postinstall": "node -e \"require('fs').writeFileSync('marker.txt','ran')\""
                }
            })
            .to_string(),
        )
        .expect("manifest");

        let pending =
            apply_build_policy(&loader, &dir, &NpmAddOptions::default()).expect("first safe pass");
        assert_eq!(pending, vec!["demo-pkg".to_owned()]);
        assert!(
            !package.join("marker.txt").exists(),
            "postinstall must not run without approval"
        );

        let pending = apply_build_policy(
            &loader,
            &dir,
            &NpmAddOptions {
                approved_builds: vec!["demo-pkg".to_owned()],
                ..NpmAddOptions::default()
            },
        )
        .expect("approved pass");
        assert!(pending.is_empty(), "{pending:?}");
        assert_eq!(
            std::fs::read_to_string(package.join("marker.txt")).expect("marker"),
            "ran"
        );
    }

    #[test]
    fn legacy_file_fallback_is_safe_and_runs_only_approved_builds() {
        let npm_ok = std::process::Command::new("npm")
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success());
        if !npm_ok {
            eprintln!("npm is not installed; skipping legacy fallback test");
            return;
        }
        let root = tempfile::tempdir().expect("root");
        let home = root.path().join("home");
        let source = root.path().join("source");
        std::fs::create_dir_all(&source).expect("source");
        std::fs::write(
            source.join("package.json"),
            json!({
                "name": "lc-pkg",
                "version": "1.0.0",
                "main": "index.js",
                "scripts": {
                    "postinstall": "node -e \"require('fs').writeFileSync('marker.txt','ran')\""
                }
            })
            .to_string(),
        )
        .expect("manifest");
        std::fs::write(source.join("index.js"), "module.exports = 1;\n").expect("index");
        let loader = ConfigLoader::new(&home, "default");
        let spec = format!("file:{}", source.display());

        npm_add_legacy(
            &loader,
            &spec,
            Some("local-demo"),
            &NpmAddOptions::default(),
        )
        .expect("safe legacy install");
        let dir = install_dir(&loader, "local-demo");
        let package = dir.join("node_modules/lc-pkg");
        assert!(package.is_dir(), "npm installed the local package");
        assert!(
            !package.join("marker.txt").exists(),
            "postinstall must stay blocked without approval"
        );
        assert_eq!(
            dshr_npm::build_policy::read(loader.home())
                .expect("policy")
                .pending(),
            vec!["lc-pkg".to_owned()]
        );

        npm_add_legacy(
            &loader,
            &spec,
            Some("local-demo"),
            &NpmAddOptions {
                approved_builds: vec!["lc-pkg".to_owned()],
                ..NpmAddOptions::default()
            },
        )
        .expect("approved legacy install");
        assert_eq!(
            std::fs::read_to_string(package.join("marker.txt")).expect("marker"),
            "ran"
        );
    }

    #[test]
    fn git_and_file_specs_use_the_built_in_resolver() {
        let spec = PackageSpec::parse("git+https://example.invalid/plugin.git").expect("git spec");
        assert!(spec.is_non_registry());
        assert_eq!(spec.display(), "git+https://example.invalid/plugin.git");
        let spec = PackageSpec::parse("file:../plugin").expect("file spec");
        assert!(spec.is_non_registry());
        assert_eq!(spec.display(), "file:../plugin");
        assert!(
            PackageSpec::parse("https://example.invalid/plugin.tgz").is_err(),
            "remote tarball URLs keep the documented legacy npm fallback"
        );
        assert!(
            PackageSpec::parse("workspace:*").is_err(),
            "a root workspace spec keeps the legacy fallback"
        );
        assert!(package_name("git+https://example.invalid/plugin.git").is_none());
        assert!(is_git_spec("git+https://example.invalid/plugin.git"));
        assert!(!is_git_spec("@scope/name@1.0.0"));
        assert_eq!(
            package_name("@scope/name@1.0.0").as_deref(),
            Some("@scope/name")
        );
    }

    #[test]
    fn only_unexpressible_specs_use_the_legacy_fallback() {
        assert!(uses_legacy_fallback("https://example.test/plugin.tgz"));
        assert!(uses_legacy_fallback("http://example.test/plugin.tar.gz"));
        assert!(uses_legacy_fallback("workspace:*"));
        assert!(!uses_legacy_fallback("git+http://example.test/plugin.git"));
        assert!(!uses_legacy_fallback(
            "git+https://user:pass@example.test/plugin.git"
        ));
        assert!(!uses_legacy_fallback("file:"));
        assert!(!uses_legacy_fallback("github:bad"));
        assert!(!uses_legacy_fallback("lodash"));
    }

    #[test]
    fn missing_fallback_tool_has_a_clear_error() {
        let error = ensure_tool("dshr-definitely-missing-fallback-tool", "npm")
            .expect_err("missing tool must be reported");
        let message = error.to_string();
        assert!(message.contains("npm is required"), "{message}");
        assert!(message.contains("could not be started"), "{message}");
    }

    #[test]
    fn native_addon_scan_detects_node_binaries() {
        let dir = tempfile::tempdir().expect("dir");
        let node_modules = dir.path().join("node_modules");
        std::fs::create_dir_all(node_modules.join("plain")).expect("plain");
        std::fs::write(node_modules.join("plain/package.json"), "{}").expect("manifest");
        assert!(!has_native_addons(&node_modules));
        std::fs::create_dir_all(node_modules.join("native")).expect("native");
        std::fs::write(node_modules.join("native/addon.node"), b"binary").expect("addon");
        assert!(has_native_addons(&node_modules));
    }

    #[test]
    fn npm_fallback_blocks_lifecycle_scripts_by_default() {
        use std::ffi::OsStr;

        let blocked = npm_command("npm", &["install", "demo"], Path::new("."), false, false);
        assert!(blocked.get_envs().any(|(key, value)| {
            key == OsStr::new("npm_config_ignore_scripts") && value == Some(OsStr::new("1"))
        }));

        let allowed = npm_command("npm", &["install", "demo"], Path::new("."), true, false);
        assert!(
            !allowed
                .get_envs()
                .any(|(key, _)| key == OsStr::new("npm_config_ignore_scripts"))
        );
        let offline = npm_command("npm", &["install", "demo"], Path::new("."), false, true);
        assert!(offline.get_envs().any(|(key, value)| {
            key == OsStr::new("npm_config_offline") && value == Some(OsStr::new("true"))
        }));
    }

    #[test]
    fn derives_npm_package_names() {
        assert_eq!(package_name("cordis").as_deref(), Some("cordis"));
        assert_eq!(package_name("cordis@2.0.0").as_deref(), Some("cordis"));
        assert_eq!(
            package_name("@scope/name@1.2.3").as_deref(),
            Some("@scope/name")
        );
        assert_eq!(package_name("@scope/name").as_deref(), Some("@scope/name"));
        assert!(package_name("file:../plugin").is_none());
        assert!(package_name("./plugin").is_none());
        assert!(package_name("https://example.test/plugin.tgz").is_none());
    }

    #[test]
    fn parses_npm_search_results() {
        let body = r#"{"objects":[
            {"package":{"name":"cordis","version":"3.0.0","description":"plugin framework"}},
            {"package":{"name":"@scope/cordis-tool","version":"1.2.3","description":"tool"}}
        ]}"#;
        let hits = parse_search(body);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].name, "cordis");
        assert_eq!(hits[1].version, "1.2.3");
        assert!(parse_search("not json").is_empty());
    }

    #[test]
    fn encodes_registry_queries() {
        assert_eq!(percent_encode("cordis plugin"), "cordis%20plugin");
        assert_eq!(percent_encode("@scope/name"), "%40scope%2Fname");
        assert_eq!(percent_encode("a+b"), "a%2Bb");
    }

    #[test]
    fn plugin_state_follows_the_active_profile() {
        let dir = std::env::temp_dir().join(format!("dshr-plugin-test-{}", std::process::id()));
        let default = ConfigLoader::new(&dir, "default");
        assert_eq!(plugin_config_path(&default), dir.join("config.yaml"));
        assert_eq!(
            install_dir(&default, "demo"),
            dir.join("cordis/packages/demo")
        );
        let work = ConfigLoader::new(&dir, "work");
        assert_eq!(
            plugin_config_path(&work),
            dir.join("profiles/work/profile.yaml")
        );
        assert_eq!(
            install_dir(&work, "demo"),
            dir.join("cordis/packages/work/demo")
        );
    }

    #[test]
    fn enables_and_disables_cordis_plugins() {
        let mut root = json!({"plugins": {"cordis": [
            {"name": "a", "entry": "/a", "enabled": true},
            {"name": "b", "entry": "/b", "enabled": true}
        ]}});
        assert!(set_cordis_enabled(&mut root, "a", false).expect("disable"));
        assert_eq!(root["plugins"]["cordis"][0]["enabled"], false);
        assert_eq!(root["plugins"]["cordis"][1]["enabled"], true);
        assert!(set_cordis_enabled(&mut root, "b", false).expect("disable b"));
        assert!(!set_cordis_enabled(&mut root, "missing", true).expect("missing"));
    }

    #[test]
    fn cordis_mut_creates_and_preserves_entries() {
        let mut root = json!({"version": 1, "mcp": {"servers": []}});
        let plugins = cordis_mut(&mut root).expect("cordis");
        plugins.push(json!({"name": "a", "entry": "/a", "enabled": true}));
        let plugins = cordis_mut(&mut root).expect("cordis");
        plugins.push(json!({"name": "b", "entry": "/b", "enabled": true}));
        assert_eq!(
            root["plugins"]["cordis"].as_array().expect("array").len(),
            2
        );
        assert_eq!(root["mcp"]["servers"].as_array().expect("array").len(), 0);
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::inventory_rows;
    use dshr_config::{Config, CordisPluginConfig, McpServerConfig};

    #[test]
    fn inventory_discovers_a_wasm_manifest() {
        let home = tempfile::tempdir().expect("home");
        std::fs::create_dir_all(home.path().join("plugins")).expect("plugins");
        std::fs::write(
            home.path().join("plugins/demo.wasm"),
            include_bytes!("../../wasm/tests/fixtures/wit_plugin.wasm"),
        )
        .expect("wasm");
        std::fs::write(
            home.path().join("plugins/demo.yaml"),
            "name: demo\ndescription: demo\nwasm: demo.wasm\n",
        )
        .expect("manifest");
        let rows = inventory_rows(
            &Config::default(),
            home.path(),
            std::path::Path::new("/nonexistent-cwd"),
        );
        let wasm = rows
            .iter()
            .find(|row| row.kind == "wasm")
            .expect("wasm row");
        assert_eq!(wasm.name, "demo");
        assert!(wasm.enabled);
    }

    #[test]
    fn inventory_merges_mcp_and_cordis_rows() {
        let mut config = Config::default();
        config.mcp.servers.push(McpServerConfig {
            name: "echo".into(),
            command: "npx".into(),
            args: vec!["echo".into()],
            ..McpServerConfig::default()
        });
        config.plugins.cordis.push(CordisPluginConfig {
            name: "demo".into(),
            entry: "plugins/demo".into(),
            ..CordisPluginConfig::default()
        });

        let rows = inventory_rows(
            &config,
            std::path::Path::new("/nonexistent-home"),
            std::path::Path::new("/nonexistent-cwd"),
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].kind, "mcp");
        assert_eq!(rows[0].name, "echo");
        assert_eq!(rows[0].source, "npx echo");
        assert_eq!(rows[1].kind, "cordis");
        assert_eq!(rows[1].name, "demo");
        assert_eq!(rows[1].source, "plugins/demo");
    }
}
