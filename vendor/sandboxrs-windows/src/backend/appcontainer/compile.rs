//! Compile a `FilesystemPlan` into AppContainer ACL grants.
//!
//! Explicit rules are applied recursively and fail closed. Baseline Windows
//! roots needed to launch executables are granted read/execute best-effort;
//! user policy is never flattened silently.

#[cfg(windows)]
use std::path::Path;

#[cfg(windows)]
use crate::filesystem::Access;
#[cfg(windows)]
use crate::filesystem::FilesystemPlan;
#[cfg(windows)]
use crate::BackendKind;
#[cfg(windows)]
use crate::SandboxError;

#[cfg(windows)]
const FILE_GENERIC_READ: u32 = 0x0012_0089;
#[cfg(windows)]
const FILE_GENERIC_EXECUTE: u32 = 0x0012_00A0;
#[cfg(windows)]
const FILE_ALL_ACCESS: u32 = 0x001F_01FF;

#[cfg(windows)]
pub(crate) fn apply_grants(
    plan: &FilesystemPlan,
    profile: &rappct::AppContainerProfile,
) -> Result<(), SandboxError> {
    for rule in plan.rules() {
        let access = match rule.access() {
            Access::ReadWrite => FILE_ALL_ACCESS,
            Access::ReadOnly => FILE_GENERIC_READ | FILE_GENERIC_EXECUTE,
            Access::Hidden => continue,
        };
        // One inheritable ACE at the root propagates to existing and future
        // children, so walking the tree set the same ACE per entry for no
        // additional authority (and made setup O(files)).
        let started = std::time::Instant::now();
        grant_root(rule.path(), profile, access).map_err(|err| {
            SandboxError::PolicyCompileFailed {
                backend: BackendKind::AppContainer,
                reason: format!("failed granting {}: {err}", rule.path().display()),
            }
        })?;
        let elapsed = started.elapsed();
        if elapsed >= std::time::Duration::from_millis(100)
            && std::env::var_os("DSHR_SANDBOX_TIMING").is_some()
        {
            eprintln!(
                "dshr sandbox timing: grant {} {:?}",
                rule.path().display(),
                elapsed
            );
        }
    }
    // No baseline read/execute grant for SystemRoot/ProgramFiles: an inheritable
    // ACE on C:\Windows makes Windows propagate it across the whole tree
    // (measured 17-38 s per setup). AppContainer already reads system binaries
    // through the default ACLs.
    //
    // Ancestors of the granted roots get a non-inheritable metadata/traverse
    // ACE from the dshr helper itself (see the Windows sandbox helper): Node's
    // module resolution lstat()s every parent up to the drive root.
    Ok(())
}

#[cfg(windows)]
fn grant_root(
    path: &Path,
    profile: &rappct::AppContainerProfile,
    access: u32,
) -> Result<(), String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|err| err.to_string())?;
    let target = if metadata.is_dir() {
        rappct::acl::ResourcePath::Directory(path.to_path_buf())
    } else {
        rappct::acl::ResourcePath::File(path.to_path_buf())
    };
    rappct::acl::grant_to_package(target, &profile.sid, rappct::acl::AccessMask(access))
        .map_err(|err| err.to_string())
}
