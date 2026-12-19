use super::*;

pub struct WindowsAcl;

fn icacls(path: &Path, args: &[&str]) -> Result<(), String> {
    let output = std::process::Command::new("icacls")
        .arg(path)
        .args(args)
        .output()
        .map_err(|error| format!("icacls {}: {error}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "icacls {} {:?}: {}",
            path.display(),
            args,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

impl AclBackend for WindowsAcl {
    fn supported(&self) -> bool {
        true
    }

    fn alive(&self, pid: u32) -> bool {
        sandboxrs_windows::process_is_alive(pid)
    }

    fn restore(&mut self, entry: &BaselineEntry) -> Result<(), String> {
        let path = Path::new(&entry.path);
        if entry.original_descriptor.is_empty() {
            return Err(format!(
                "{}: journal has no original descriptor",
                entry.path
            ));
        }
        // F6: restore must be the exact original descriptor. A lossy
        // `icacls /inheritance:e` fallback could return Ok while leaving
        // the DACL different (and per-run ACEs in place), and the caller
        // would drop the baseline entry. Fail instead: the baseline stays
        // on disk and repair retries the exact restore.
        sandboxrs_windows::restore_dacl(path, &entry.original_descriptor).map_err(|error| {
            format!("{error}; exact DACL restore failed, baseline kept for repair/retry")
        })
    }

    fn per_run_sids(&self, path: &Path) -> Result<Vec<String>, String> {
        let snapshot = sandboxrs_windows::snapshot_dacl(path)?;
        Ok(sandboxrs_windows::acl::sddl_appcontainer_sids(
            &snapshot.sddl,
        ))
    }

    fn remove_ace(&mut self, path: &Path, sid: &str) -> Result<(), String> {
        icacls(path, &["/remove:g", &format!("*{sid}")])
    }
}

impl RunBackend for WindowsAcl {
    fn snapshot(&self, path: &Path) -> Result<DaclState, String> {
        let snapshot = sandboxrs_windows::snapshot_dacl(path)
            .map_err(|error| format!("snapshot DACL {}: {error}", path.display()))?;
        Ok(DaclState {
            sddl: snapshot.sddl,
            descriptor_hex: snapshot.descriptor_hex,
            protected: snapshot.protected,
        })
    }

    fn is_dir(&self, path: &Path) -> bool {
        std::fs::symlink_metadata(path)
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false)
    }

    fn apply_hardened(
        &mut self,
        path: &Path,
        sddl: &str,
        user_sid: &str,
        is_dir: bool,
    ) -> Result<bool, String> {
        // Test-only fault injection for the fail-closed rollback test. It
        // must also work in release builds: the D-10 acceptance run uses
        // the release helper binary. It can only make hardening fail --
        // which aborts the run and restores the journaled DACLs -- and can
        // never widen access.
        if std::env::var_os("DSHR_SANDBOX_TEST_FAIL_HARDENING")
            .is_some_and(|value| !value.is_empty() && Path::new(&value) == path)
        {
            return Err("injected hardening failure (test)".to_owned());
        }
        match sandboxrs_windows::apply_dacl_sddl(path, sddl) {
            Ok(()) => Ok(false),
            Err(api_error) => {
                let suffix = if is_dir { "(OI)(CI)(F)" } else { "(F)" };
                let grant = |principal: &str| format!("*{principal}:{suffix}");
                let result = icacls(path, &["/inheritance:r"])
                    .and_then(|()| icacls(path, &["/grant:r", &grant(user_sid)]))
                    .and_then(|()| icacls(path, &["/grant:r", &grant("S-1-5-32-544")]))
                    .and_then(|()| icacls(path, &["/grant:r", &grant("S-1-5-18")]));
                match result {
                    Ok(()) => Ok(true),
                    Err(fallback) => Err(format!("{api_error}; icacls fallback: {fallback}")),
                }
            }
        }
    }
}
