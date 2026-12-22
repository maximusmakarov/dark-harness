//! Versioned host capabilities advertised by dshr.
//!
//! A plugin declares the host contracts it needs (`dsh.capabilities` in its
//! package manifest, copied into a market version's `capabilities`). The host
//! advertises the contracts it actually implements here. Capability ids and
//! versions are a separate namespace from the dshr product version and from
//! DSH API profiles: `1.0.0` below describes a host contract, not a release.
//!
//! Only an explicitly advertised capability can satisfy a requirement. A
//! malformed or future declaration is ignored rather than treated as a block;
//! the contract is a UX-compatibility gate, not a security boundary.

use node_semver::Range as NodeRange;
use serde_json::{Value, json};

pub(crate) const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ProvidedCapability {
    pub(crate) id: &'static str,
    pub(crate) version: &'static str,
    pub(crate) owner: &'static str,
}

/// The closed set of host contracts dshr can honestly satisfy in v1. Each
/// entry corresponds to a real host surface (HTTP routes, config forms,
/// snapshots, session projections and the plugin manager). Known gaps are not
/// listed here; they only map to an owner in `KNOWN_GAP_OWNERS`.
pub(crate) const PROVIDED: &[ProvidedCapability] = &[
    ProvidedCapability {
        id: "host.http-routes",
        version: "1.0.0",
        owner: "dshr-host",
    },
    ProvidedCapability {
        id: "host.config-forms",
        version: "1.0.0",
        owner: "dshr-host",
    },
    ProvidedCapability {
        id: "host.sessions-snapshot",
        version: "1.0.0",
        owner: "dshr-host",
    },
    ProvidedCapability {
        id: "host.session-projections",
        version: "1.0.0",
        owner: "dshr-host",
    },
    ProvidedCapability {
        id: "host.plugin-manager",
        version: "1.0.0",
        owner: "dshr-host",
    },
];

/// Owners of known capability gaps. This table only names who could provide a
/// missing capability; it does not decide whether a plugin is blocked.
const KNOWN_GAP_OWNERS: &[(&str, &str)] = &[
    ("connection", "dshr-host"),
    ("subagents", "dshr-host"),
    ("app-boot-profile", "dshr-runtime"),
    ("app-cast", "dshr-runtime"),
    ("claude-agent-sdk", "dshr-runtime"),
    ("codex-app-server", "dshr-runtime"),
    ("native-computer-use", "dshr-runtime"),
    ("subagent-runtime", "dshr-runtime"),
    ("frame-forwarding", "dshr-runtime"),
    ("desktop-only", "dshr-desktop"),
    ("office-kit", "dshr-desktop"),
    ("shared-texture", "dshr-desktop"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Requirement {
    pub(crate) id: String,
    pub(crate) range: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CapabilityBlock {
    pub(crate) reason: String,
    pub(crate) missing: Vec<String>,
    pub(crate) owner: String,
}

/// The host handshake payload: schema version, host name and advertised
/// contracts. It intentionally has no `dshrVersion`.
pub(crate) fn manifest() -> Value {
    let provided: Vec<Value> = PROVIDED
        .iter()
        .map(|capability| {
            json!({
                "id": capability.id,
                "version": capability.version,
                "owner": capability.owner,
            })
        })
        .collect();
    json!({
        "schema": SCHEMA,
        "host": "dshr",
        "provided": provided,
    })
}

pub(crate) fn provided(id: &str) -> Option<&'static ProvidedCapability> {
    PROVIDED.iter().find(|capability| capability.id == id)
}

pub(crate) fn owner_of(id: &str) -> &'static str {
    KNOWN_GAP_OWNERS
        .iter()
        .find(|(known, _)| *known == id)
        .map(|(_, owner)| *owner)
        .unwrap_or("dshr-host")
}

/// A capability id is stable lowercase ASCII with dots, underscores or dashes
/// after the first alphanumeric character.
fn valid_capability_id(id: &str) -> bool {
    let mut bytes = id.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

fn valid_requirement_range(range: &str) -> bool {
    let trimmed = range.trim();
    !trimmed.is_empty() && !trimmed.starts_with("workspace:") && NodeRange::parse(trimmed).is_ok()
}

/// Parse a version's `capabilities` declaration. Unknown keys are ignored,
/// invalid entries are skipped individually, and a wrong/future schema or a
/// non-array `requires` drops the whole declaration without ever blocking.
pub(crate) fn requirements_from_declaration(value: Option<&Value>) -> Vec<Requirement> {
    let Some(value) = value else {
        return Vec::new();
    };
    if value.is_null() {
        return Vec::new();
    }
    let Some(declaration) = value.as_object() else {
        tracing::warn!("ignoring host capability declaration: not an object");
        return Vec::new();
    };
    if declaration
        .get("schema")
        .and_then(Value::as_u64)
        .is_none_or(|schema| schema != u64::from(SCHEMA))
    {
        tracing::warn!(
            schema = ?declaration.get("schema"),
            "ignoring host capability declaration with unsupported or missing schema"
        );
        return Vec::new();
    }
    let Some(requires) = declaration.get("requires").and_then(Value::as_array) else {
        tracing::warn!("ignoring host capability declaration without a requires array");
        return Vec::new();
    };
    let mut requirements = Vec::new();
    for entry in requires {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(range) = entry.get("range").and_then(Value::as_str) else {
            continue;
        };
        if !valid_capability_id(id) || !valid_requirement_range(range) {
            continue;
        }
        requirements.push(Requirement {
            id: id.to_owned(),
            range: range.trim().to_owned(),
        });
    }
    requirements
}

/// Whether `exact` lies inside `range` using the same ordered
/// `includePrerelease`-style check as the DSH API profile comparison.
pub(crate) fn range_allows_exact(range: &str, exact: &str) -> bool {
    let Ok(range) = NodeRange::parse(range) else {
        return false;
    };
    let Ok(exact) = NodeRange::parse(exact) else {
        return false;
    };
    range.intersect(&exact).is_some() && range.allows_any(&exact)
}

/// Evaluate requirements against the advertised host capabilities. An
/// unparsable range is ignored (unknown never blocks); a valid requirement on
/// an unadvertised id or a mismatched version is a known missing capability.
pub(crate) fn evaluate(requirements: &[Requirement]) -> Option<CapabilityBlock> {
    let mut missing: Vec<String> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();
    for requirement in requirements {
        if !valid_requirement_range(&requirement.range) {
            continue;
        }
        let Some(capability) = provided(&requirement.id) else {
            if !missing.contains(&requirement.id) {
                reasons.push(format!(
                    "requires host capability `{}`; dshr does not advertise it",
                    requirement.id
                ));
                missing.push(requirement.id.clone());
            }
            continue;
        };
        if !range_allows_exact(&requirement.range, capability.version)
            && !missing.contains(&requirement.id)
        {
            reasons.push(format!(
                "requires host capability `{}` {}; dshr advertises {}",
                requirement.id, requirement.range, capability.version
            ));
            missing.push(requirement.id.clone());
        }
    }
    let first = missing.first()?;
    Some(CapabilityBlock {
        reason: reasons.join("; "),
        owner: owner_of(first).to_owned(),
        missing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semver::Version;

    fn requirement(id: &str, range: &str) -> Requirement {
        Requirement {
            id: id.to_owned(),
            range: range.to_owned(),
        }
    }

    #[test]
    fn manifest_advertises_versioned_host_capabilities() {
        let manifest = manifest();
        assert_eq!(manifest["schema"], 1);
        assert_eq!(manifest["host"], "dshr");
        assert!(manifest.get("dshrVersion").is_none());
        let provided_entries = manifest["provided"].as_array().expect("provided");
        assert!(!provided_entries.is_empty());
        let mut ids = std::collections::BTreeSet::new();
        for capability in provided_entries {
            let id = capability["id"].as_str().expect("id");
            assert!(valid_capability_id(id), "{id}");
            assert!(ids.insert(id.to_owned()), "duplicate id {id}");
            let version = capability["version"].as_str().expect("version");
            Version::parse(version).expect("provided version is exact SemVer");
            assert!(
                capability["owner"]
                    .as_str()
                    .is_some_and(|owner| !owner.is_empty()),
                "{capability}"
            );
        }
        assert!(ids.contains("host.http-routes"));
        assert!(provided("connection").is_none());
        assert!(provided("subagents").is_none());
    }

    #[test]
    fn satisfied_requirement_does_not_block() {
        assert_eq!(
            evaluate(&[requirement("host.http-routes", ">=1.0.0")]),
            None
        );
        assert_eq!(
            evaluate(&[requirement("host.config-forms", "^1.0.0")]),
            None
        );
    }

    #[test]
    fn unsatisfied_range_blocks_with_provided_version_in_reason() {
        let block = evaluate(&[requirement("host.http-routes", ">=2.0.0")])
            .expect("mismatched range is a capability block");
        assert_eq!(block.missing, vec!["host.http-routes"]);
        assert_eq!(block.owner, "dshr-host");
        assert!(
            block.reason.contains("host.http-routes"),
            "{}",
            block.reason
        );
        assert!(block.reason.contains(">=2.0.0"), "{}", block.reason);
        assert!(block.reason.contains("1.0.0"), "{}", block.reason);
        assert!(
            block.reason.contains("requires host capability"),
            "{}",
            block.reason
        );
    }

    #[test]
    fn unadvertised_capability_blocks_with_owner() {
        let block = evaluate(&[requirement("connection", ">=1.0.0")])
            .expect("unadvertised capability is a capability block");
        assert_eq!(block.missing, vec!["connection"]);
        assert_eq!(block.owner, "dshr-host");
        assert!(
            block.reason.contains("does not advertise it"),
            "{}",
            block.reason
        );
        assert_eq!(owner_of("native-computer-use"), "dshr-runtime");
        assert_eq!(owner_of("desktop-only"), "dshr-desktop");
        assert_eq!(owner_of("unknown-capability"), "dshr-host");
    }

    #[test]
    fn missing_ids_are_deduplicated_in_source_order_and_reasons_are_joined() {
        let block = evaluate(&[
            requirement("host.http-routes", ">=2.0.0"),
            requirement("host.config-forms", ">=1.0.0"),
            requirement("connection", ">=1.0.0"),
            requirement("host.http-routes", ">=3.0.0"),
        ])
        .expect("missing capabilities");
        assert_eq!(block.missing, vec!["host.http-routes", "connection"]);
        assert_eq!(block.reason.matches("requires host capability").count(), 2);
        assert!(block.reason.contains("; "), "{}", block.reason);
    }

    #[test]
    fn malformed_or_future_declaration_does_not_block() {
        let valid = json!({"id": "host.http-routes", "range": ">=1.0.0"});
        for declaration in [
            json!({"schema": 2, "requires": [valid]}),
            json!({"requires": [valid]}),
            json!({"schema": 1, "requires": "nope"}),
            json!({"schema": 1}),
            json!({"schema": 1.0, "requires": [valid]}),
            json!("not an object"),
            json!([1, 2, 3]),
        ] {
            assert_eq!(
                requirements_from_declaration(Some(&declaration)),
                Vec::new(),
                "{declaration}"
            );
        }
        assert_eq!(requirements_from_declaration(None), Vec::new());
        assert_eq!(
            requirements_from_declaration(Some(&Value::Null)),
            Vec::new()
        );

        let declaration = json!({
            "schema": 1,
            "futureKey": true,
            "requires": [
                {"id": "Upper", "range": ">=1.0.0"},
                {"id": "", "range": ">=1.0.0"},
                {"id": "bad id", "range": ">=1.0.0"},
                {"id": "valid.one", "range": ""},
                {"id": "valid.two", "range": "not a range"},
                {"id": "valid.three", "range": "workspace:^1.0.0"},
                "not an object",
                {"id": "host.http-routes", "range": ">=1.0.0", "future": 1},
                {"id": "host.http-routes", "range": ">=2.0.0"},
            ]
        });
        let requirements = requirements_from_declaration(Some(&declaration));
        assert_eq!(
            requirements,
            vec![
                requirement("host.http-routes", ">=1.0.0"),
                requirement("host.http-routes", ">=2.0.0")
            ]
        );
        // The valid duplicate remains actionable; the invalid siblings do not.
        let block = evaluate(&requirements).expect("the >=2.0.0 duplicate fails");
        assert_eq!(block.missing, vec!["host.http-routes"]);
        assert!(block.reason.contains(">=2.0.0"), "{}", block.reason);
    }

    #[test]
    fn capability_requirement_version_is_independent_of_product_and_api_profile() {
        let product = env!("CARGO_PKG_VERSION");
        let profiles: Value =
            serde_json::from_str(include_str!("../assets/vendor/dsh-api-profiles.json"))
                .expect("dsh-api-profiles.json");
        let profile_versions: Vec<&str> = profiles["profiles"]
            .as_array()
            .expect("profiles")
            .iter()
            .filter_map(|profile| profile["version"].as_str())
            .collect();
        assert!(!profile_versions.is_empty());
        for capability in PROVIDED {
            assert_ne!(capability.version, product);
            for profile_version in &profile_versions {
                assert_ne!(capability.version, *profile_version);
            }
        }
    }

    #[test]
    fn official_catalog_missing_ids_are_not_advertised() {
        let catalog: Value =
            serde_json::from_str(include_str!("official_bundles.json")).expect("official catalog");
        let mut checked = 0;
        for entry in catalog["entries"].as_array().expect("entries") {
            if entry["compatible"].as_bool() != Some(false) {
                continue;
            }
            for id in entry["missing"].as_array().expect("missing") {
                let id = id.as_str().expect("missing id");
                assert!(
                    provided(id).is_none(),
                    "official catalog declares {id:?} missing but the host advertises it"
                );
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn range_allows_exact_is_ordered_and_includes_prereleases() {
        assert!(range_allows_exact(">=1.0.0", "1.0.0"));
        assert!(!range_allows_exact(">=2.0.0", "1.0.0"));
        assert!(range_allows_exact(">=1.0.0-rc.1", "1.0.0-rc.2"));
        assert!(!range_allows_exact("not a range", "1.0.0"));
    }
}
