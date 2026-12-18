//! Linux: apply Landlock, then exec the target command.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dshr_sandbox::{NetworkMode, ReadRule, SandboxMode, SandboxPolicy, linux_read_rules};
use landlock::{ABI, Access, AccessFs, Ruleset, RulesetAttr, RulesetCreatedAttr, RulesetStatus};
use seccompiler::{BpfProgram, SeccompAction, SeccompFilter, TargetArch, apply_filter};

pub fn execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
) -> Result<ExitCode, String> {
    apply(policy)?;
    use std::os::unix::process::CommandExt;
    let error = std::process::Command::new(&program).args(&args).exec();
    Err(format!("exec {}: {error}", program.to_string_lossy()))
}

fn apply(policy: &SandboxPolicy) -> Result<(), String> {
    if policy.mode == SandboxMode::DangerFull {
        return Ok(());
    }
    // Ask for ABI v3 rights (REFER/TRUNCATE) at minimum, and ABI v5 rights
    // (IOCTL_DEV) when the running kernel is Linux 6.10+. Without TRUNCATE the
    // sandbox leaves truncate(2)/ftruncate(2) unmediated; without IOCTL_DEV
    // (ABI v5) device ioctls outside the workspace are not mediated. The crate
    // still intersects requested rights with the kernel, and a partial
    // enforcement is rejected below so an older kernel cannot silently
    // downgrade the sandbox.
    let abi = detect_abi()?;
    let all = AccessFs::from_all(abi);
    let read = AccessFs::from_read(abi);
    // Write rights without read rights: the workspace and writable roots stay
    // writable without bulk-reading every file (secret names are excluded by
    // the read rules below).
    let write_only = all & !read;

    let mut ruleset = Ruleset::default()
        .handle_access(all)
        .map_err(|error| format!("handle_access: {error}"))?
        .create()
        .map_err(|error| format!("create ruleset: {error}"))?;

    for rule in linux_read_rules(policy) {
        let (path, rights) = match &rule {
            ReadRule::Whole(path) | ReadRule::File(path) => (path.clone(), read),
            ReadRule::List(path) => (path.clone(), landlock::make_bitflags!(AccessFs::{ReadDir})),
        };
        ruleset = ruleset
            .add_rules(landlock::path_beneath_rules([path], rights))
            .map_err(|error| format!("allow read: {error}"))?;
    }

    match policy.mode {
        SandboxMode::ReadOnly => {
            let dev_null = if abi >= ABI::V5 {
                AccessFs::WriteFile | AccessFs::IoctlDev
            } else {
                landlock::make_bitflags!(AccessFs::{WriteFile})
            };
            ruleset = ruleset
                .add_rules(landlock::path_beneath_rules(
                    [Path::new("/dev/null")],
                    dev_null,
                ))
                .map_err(|error| format!("allow /dev/null: {error}"))?;
        }
        SandboxMode::WorkspaceWrite => {
            let mut paths = vec![policy.workspace.clone(), std::env::temp_dir()];
            for root in &policy.writable_roots {
                // A root that does not exist cannot be granted; the caller's
                // own policy is unchanged, and a later creation is not a
                // silent widening of the sandbox.
                if root.exists() {
                    paths.push(root.clone());
                }
            }
            let dev_null = PathBuf::from("/dev/null");
            if dev_null.exists() {
                paths.push(dev_null);
            }
            ruleset = ruleset
                .add_rules(landlock::path_beneath_rules(paths, write_only))
                .map_err(|error| format!("allow workspace: {error}"))?;
        }
        SandboxMode::DangerFull => return Ok(()),
    }

    let status = ruleset
        .restrict_self()
        .map_err(|error| format!("restrict_self: {error}"))?;
    ensure_full_enforcement(status.ruleset)?;
    if policy.network == NetworkMode::Deny {
        deny_network()?;
    }
    Ok(())
}

/// Select Landlock ABI v5 (IOCTL_DEV) on Linux 6.10+ and ABI v3 otherwise.
/// The release mapping is the upstream Landlock ABI table: v3 = 6.2, v5 = 6.10.
fn abi_for_release(release: &str) -> Result<ABI, String> {
    let mut parts = release.trim().split('.');
    let major = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u32>().ok());
    let Some((major, minor)) = major.zip(minor) else {
        return Err(format!(
            "cannot parse kernel release '{release}' for Landlock"
        ));
    };
    if major > 6 || (major == 6 && minor >= 10) {
        Ok(ABI::V5)
    } else if major > 6 || (major == 6 && minor >= 2) {
        Ok(ABI::V3)
    } else {
        Err(format!(
            "Landlock sandbox needs ABI v3 (Linux 6.2+); running kernel {release} is too old"
        ))
    }
}

fn detect_abi() -> Result<ABI, String> {
    let release = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map_err(|error| format!("read kernel release: {error}"))?;
    abi_for_release(&release)
}

/// A kernel older than ABI v3 can only enforce part of the requested ruleset;
/// refuse it instead of silently downgrading the sandbox.
fn ensure_full_enforcement(ruleset: RulesetStatus) -> Result<(), String> {
    match ruleset {
        RulesetStatus::FullyEnforced => Ok(()),
        other => Err(format!(
            "Landlock sandbox needs ABI v3 (Linux 6.2+) to enforce TRUNCATE; \
             the running kernel enforces only {other:?}"
        )),
    }
}

/// Network policy uses seccomp on Linux because Landlock did not mediate
/// sockets before ABI v6 (and `ABI::V3` is requested for filesystem rights).
fn deny_network() -> Result<(), String> {
    let syscalls = [
        libc::SYS_socket,
        libc::SYS_socketpair,
        libc::SYS_connect,
        libc::SYS_bind,
        libc::SYS_listen,
        libc::SYS_accept,
        libc::SYS_accept4,
        libc::SYS_sendto,
        libc::SYS_recvfrom,
        libc::SYS_sendmsg,
        libc::SYS_recvmsg,
        libc::SYS_sendmmsg,
        libc::SYS_recvmmsg,
        libc::SYS_getsockname,
        libc::SYS_getpeername,
        libc::SYS_setsockopt,
        libc::SYS_getsockopt,
        libc::SYS_shutdown,
        // io_uring can issue socket/connect operations from ring entries
        // without hitting the socket syscalls above; deny the whole interface.
        libc::SYS_io_uring_setup,
        libc::SYS_io_uring_enter,
        libc::SYS_io_uring_register,
    ];
    let arch = TargetArch::try_from(std::env::consts::ARCH)
        .map_err(|error| format!("seccomp arch: {error}"))?;
    let filter: BpfProgram = SeccompFilter::new(
        syscalls
            .into_iter()
            .map(|number| (number, Vec::new()))
            .collect(),
        SeccompAction::Allow,
        SeccompAction::Errno(libc::EPERM as u32),
        arch,
    )
    .map_err(|error| format!("seccomp filter: {error}"))?
    .try_into()
    .map_err(|error| format!("seccomp compile: {error}"))?;
    apply_filter(&filter).map_err(|error| format!("seccomp apply: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_landlock_abi_from_kernel_release() {
        assert_eq!(abi_for_release("6.10.0").expect("v5"), ABI::V5);
        assert_eq!(abi_for_release("6.11.4").expect("v5"), ABI::V5);
        assert_eq!(abi_for_release("7.1.0").expect("v5"), ABI::V5);
        assert_eq!(abi_for_release("6.8.0").expect("v3"), ABI::V3);
        assert_eq!(abi_for_release("6.2.0").expect("v3"), ABI::V3);
        assert!(abi_for_release("6.1.0").is_err());
        assert!(abi_for_release("garbage").is_err());
    }

    #[test]
    fn partial_or_missing_enforcement_fails_closed() {
        assert!(ensure_full_enforcement(RulesetStatus::FullyEnforced).is_ok());
        let partial =
            ensure_full_enforcement(RulesetStatus::PartiallyEnforced).expect_err("partial");
        assert!(partial.contains("ABI v3"), "{partial}");
        let none = ensure_full_enforcement(RulesetStatus::NotEnforced).expect_err("none");
        assert!(none.contains("ABI v3"), "{none}");
    }
}
