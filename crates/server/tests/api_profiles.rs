//! Guard for the vendored DSH API profile document.
//!
//! `crates/server/assets/vendor/dsh-api-profiles.json` is the single source of
//! truth for `engines.dsh` compatibility. It must stay schema 1, list at least
//! one profile, and its primary (highest semver) profile must match the
//! vendor reference pinned in `decisions.json`. The rule for adding a profile
//! is documented in `docs/COMPATIBILITY.md` / `docs/COMPATIBILITY.en.md`.

use std::collections::HashSet;

use serde_json::Value;

const PROFILES: &str = include_str!("../assets/vendor/dsh-api-profiles.json");
const DECISIONS: &str = include_str!("../assets/vendor/decisions.json");

fn text_field<'a>(value: &'a Value, field: &str, context: &str) -> &'a str {
    value
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{context}: missing string field `{field}`"))
}

#[test]
fn dsh_api_profiles_document_is_schema_1_and_matches_vendor_reference() {
    let document: Value = serde_json::from_str(PROFILES).expect("dsh-api-profiles.json is JSON");
    assert_eq!(
        document.get("schema"),
        Some(&Value::from(1)),
        "dsh-api-profiles.json must declare schema 1"
    );
    assert!(
        !text_field(&document, "source", "dsh-api-profiles.json")
            .trim()
            .is_empty(),
        "dsh-api-profiles.json must name its vendor source"
    );
    let profiles = document
        .get("profiles")
        .and_then(Value::as_array)
        .expect("dsh-api-profiles.json must have a profiles array");
    assert!(
        !profiles.is_empty(),
        "dsh-api-profiles.json must list at least one DSH API profile"
    );

    let decisions: Value = serde_json::from_str(DECISIONS).expect("decisions.json is JSON");
    let reference = decisions
        .get("reference")
        .expect("decisions.json must carry a vendor reference");
    let reference_version = text_field(reference, "version", "decisions.json reference");
    let reference_repository = text_field(reference, "repository", "decisions.json reference");
    let reference_tag = text_field(reference, "tag", "decisions.json reference");
    let reference_commit = text_field(reference, "commit", "decisions.json reference");
    assert!(!reference_version.trim().is_empty());
    assert!(!reference_commit.trim().is_empty());

    let mut ids = HashSet::new();
    let mut versions = HashSet::new();
    let mut primary: Option<(&str, semver::Version, &Value)> = None;
    for profile in profiles {
        let id = text_field(profile, "id", "dsh-api-profiles.json profile");
        let version = text_field(profile, "version", "dsh-api-profiles.json profile");
        assert!(!id.trim().is_empty(), "profile id must not be empty");
        assert!(
            !version.trim().is_empty(),
            "profile version must not be empty"
        );
        let parsed = semver::Version::parse(version).unwrap_or_else(|error| {
            panic!("profile `{id}` has invalid version `{version}`: {error}")
        });
        assert!(
            ids.insert(id.to_owned()),
            "duplicate DSH API profile id `{id}`"
        );
        assert!(
            versions.insert(version.to_owned()),
            "duplicate DSH API profile version `{version}`"
        );
        let profile_reference = profile
            .get("reference")
            .expect("each DSH API profile must name its vendor reference");
        for field in ["repository", "tag", "commit"] {
            assert!(
                !text_field(profile_reference, field, "profile reference")
                    .trim()
                    .is_empty(),
                "profile `{id}` reference.{field} must not be empty"
            );
        }
        if primary
            .as_ref()
            .is_none_or(|(_, version, _)| parsed > *version)
        {
            primary = Some((id, parsed, profile));
        }
    }

    // `runtimeVersion` reports the highest supported profile. That primary
    // profile must be exactly the vendor reference the repository is pinned to.
    let (primary_id, _, primary_profile) = primary.expect("at least one profile was validated");
    let primary_version = text_field(primary_profile, "version", "primary profile");
    assert_eq!(
        primary_version, reference_version,
        "primary profile `{primary_id}` version must equal decisions.json reference.version"
    );
    let primary_reference = primary_profile
        .get("reference")
        .expect("primary profile reference");
    assert_eq!(
        text_field(primary_reference, "repository", "primary profile reference"),
        reference_repository,
        "primary profile repository must match decisions.json reference.repository"
    );
    assert_eq!(
        text_field(primary_reference, "tag", "primary profile reference"),
        reference_tag,
        "primary profile tag must match decisions.json reference.tag"
    );
    assert_eq!(
        text_field(primary_reference, "commit", "primary profile reference"),
        reference_commit,
        "primary profile commit must match decisions.json reference.commit"
    );
}
