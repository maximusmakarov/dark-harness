//! Durable security audit: one JSON line per security-relevant access change.
//!
//! Full access is the explicit opt-out from the sandbox. Every accepted
//! transition into (or out of) `danger_full` — and every CLI process started
//! with `--danger` — leaves a line in `<home>/security-audit.jsonl` (0600 on
//! Unix). The file is local and append-only; a write error is logged and never
//! turns an accepted request into a different response.
//!
//! The audit never stores model credentials or request bodies, only the
//! session id, the access transition and the acknowledgement token.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The only accepted acknowledgement for selecting `danger_full` (D-4).
pub const FULL_ACCESS_ACK: &str = "full-access";

/// Path of the audit file for a given dshr home.
#[must_use]
pub fn audit_path(home: &Path) -> PathBuf {
    home.join("security-audit.jsonl")
}

fn append(home: &Path, entry: &Value) {
    let path = audit_path(home);
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        tracing::error!(path = %parent.display(), %error, "security audit directory create failed");
        return;
    }
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    match options.open(&path) {
        Ok(mut file) => {
            if let Err(error) = writeln!(file, "{entry}") {
                tracing::error!(path = %path.display(), %error, "security audit write failed");
            }
        }
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "security audit open failed");
        }
    }
}

/// Records an accepted server-side permission change whenever it enters or
/// leaves `danger_full`. Changes between the confined levels are not part of
/// the security audit (auto review keeps its own `review-audit.jsonl`).
///
/// A request that keeps the same access level (`from == to`) is not a change:
/// it writes nothing, so repeatedly sending the current level (for example the
/// legacy client always including `preset` + `access` + `ack`) never produces
/// a false `permission_change` event.
///
/// `acknowledge` is the raw token sent by the client for the escalation, or
/// `None` when the request only left full access / changed the preset.
pub fn record_access_change(
    home: &Path,
    session: &str,
    from: Option<&str>,
    to: Option<&str>,
    acknowledge: Option<&str>,
) {
    if from == to {
        return;
    }
    let touches_full_access = from == Some("danger_full") || to == Some("danger_full");
    if !touches_full_access {
        return;
    }
    let entry = json!({
        "at": dshr_session::now_rfc3339(),
        "event": "permission_change",
        "surface": "server",
        "session": session,
        "from": from,
        "to": to,
        "full_access": to == Some("danger_full"),
        "acknowledge": acknowledge,
    });
    append(home, &entry);
}

/// Records a CLI process started with `--danger` (full access). The matched
/// warning is printed by the caller; this keeps the decision auditable even
/// after the process exited.
pub fn record_cli_full_access(home: &Path, surface: &str) {
    let entry = json!({
        "at": dshr_session::now_rfc3339(),
        "event": "cli_full_access",
        "surface": surface,
        "mode": "danger_full",
        "execution": "unconfined",
        "acknowledge": "--danger",
    });
    append(home, &entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_level_is_not_a_change_and_writes_nothing() {
        let home = tempfile::tempdir().expect("home");
        record_access_change(
            home.path(),
            "session-1",
            Some("danger_full"),
            Some("danger_full"),
            Some(FULL_ACCESS_ACK),
        );
        assert!(
            !audit_path(home.path()).exists(),
            "a repeated level must not create an audit line"
        );

        record_access_change(
            home.path(),
            "session-1",
            Some("workspace_write"),
            Some("danger_full"),
            Some(FULL_ACCESS_ACK),
        );
        record_access_change(
            home.path(),
            "session-1",
            Some("danger_full"),
            Some("workspace_write"),
            None,
        );
        let text = std::fs::read_to_string(audit_path(home.path())).expect("audit file");
        let entries: Vec<Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).expect("audit line"))
            .collect();
        assert_eq!(entries.len(), 2, "{text}");
        assert_eq!(entries[0]["from"], "workspace_write");
        assert_eq!(entries[0]["to"], "danger_full");
        assert_eq!(entries[1]["from"], "danger_full");
        assert_eq!(entries[1]["to"], "workspace_write");
        assert!(entries.iter().all(|entry| entry["from"] != entry["to"]));
    }
}
