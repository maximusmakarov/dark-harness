//! Windows: launch the target inside an AppContainer via sandboxrs-windows.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dshr_sandbox::{SandboxMode, SandboxPolicy, denied_read_matches, ensure_network_supported};
use sandboxrs_windows::{Sandbox, SandboxChild, Stdio};

const DEFAULT_SETUP_TIMEOUT_SECS: u64 = 300;

pub fn execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
) -> Result<ExitCode, String> {
    // AppContainer runs without the internetClient capability, so there is no
    // way to grant network access; fail closed instead of pretending. The
    // shared check lives in `dshr-sandbox` and is unit-tested on every host.
    ensure_network_supported("appcontainer", policy.network).map_err(|error| error.to_string())?;
    let timeout = std::env::var("DSHR_SANDBOX_SETUP_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(DEFAULT_SETUP_TIMEOUT_SECS);
    let policy = policy.clone();
    let (setup_tx, setup_rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let (result_tx, result_rx) = std::sync::mpsc::channel::<Result<ExitCode, String>>();
    // The setup deadline covers preparation and spawn only. The child stays
    // owned by this worker thread for its whole life: after `setup_tx` reports
    // the successful spawn, waiting has no deadline. The child's own lifetime
    // limit is `DSHR_SANDBOX_TIMEOUT_SECS` (`0` means no limit) and is enforced
    // by the sandbox Job Object. A setup failure or timeout stays fail-closed:
    // the worker never spawns after reporting an error, and dropping a child
    // that was created after the deadline terminates its Job Object.
    std::thread::spawn(move || {
        let mut prepared = match prepare(&policy, &program, &args) {
            Ok(prepared) => prepared,
            Err(error) => {
                let _ = setup_tx.send(Err(error));
                return;
            }
        };
        if setup_tx.send(Ok(())).is_err() {
            // The parent already gave up on setup: fail closed.
            return;
        }
        let result = run_child(&mut prepared);
        restore_secret_inheritance(&prepared.hardened);
        let _ = result_tx.send(result);
    });
    match setup_rx.recv_timeout(std::time::Duration::from_secs(timeout)) {
        Ok(Ok(())) => {}
        Ok(Err(error)) => return Err(error),
        Err(_) => return Err(format!("sandbox setup exceeded {timeout}s")),
    }
    result_rx
        .recv()
        .map_err(|_| "sandbox child waiter stopped unexpectedly".to_owned())?
}

struct Prepared {
    child: SandboxChild,
    hardened: Vec<PathBuf>,
    timing: bool,
    inherited: bool,
}

fn prepare(
    policy: &SandboxPolicy,
    program: &OsString,
    args: &[OsString],
) -> Result<Prepared, String> {
    let timing = std::env::var_os("DSHR_SANDBOX_TIMING").is_some();
    let setup_started = std::time::Instant::now();
    let workspace = policy.workspace.as_path();
    let read_only = policy.mode == SandboxMode::ReadOnly;
    let base = if read_only {
        let base = std::env::temp_dir().join(format!("dshr-readonly-{}", std::process::id()));
        std::fs::create_dir_all(&base).map_err(|error| error.to_string())?;
        base
    } else {
        workspace.to_path_buf()
    };
    // `0` means no timeout: long-lived service processes (MCP servers, the
    // Cordis sidecar) must outlive a single shell command.
    let process_timeout = std::env::var("DSHR_SANDBOX_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(3600);
    let mut builder = Sandbox::builder(&base);
    if process_timeout > 0 {
        builder = builder.timeout(std::time::Duration::from_secs(process_timeout));
    }
    if read_only {
        builder = builder.read_only(workspace);
    }
    // Extra writable roots are grants for workspace-write mode only; a
    // read-only policy grants nothing beyond the required sinks.
    let writable_roots = if read_only {
        Vec::new()
    } else {
        policy
            .writable_roots
            .iter()
            .filter(|root| root.exists() && !root.starts_with(workspace))
            .collect::<Vec<_>>()
    };
    // Extra readable roots matter on AppContainer, which can read only what it
    // was granted (unlike Unix backends, whose read scope is the whole disk).
    // Roots inside the workspace or a writable root are already covered; a
    // duplicate read-only rule for them would make the policy conflict and
    // fail closed.
    for root in &policy.readable_roots {
        if root.exists()
            && !root.starts_with(workspace)
            && !writable_roots
                .iter()
                .any(|allowed| root.starts_with(allowed.as_path()))
            && !appcontainer_reads_by_default(root)
        {
            builder = builder.read_only(root);
        }
    }
    for root in writable_roots {
        builder = builder.read_write(root);
    }
    // A persistent shell needs a private scratch directory for its per-command
    // script/output files; the parent passes the path and the mode is unchanged
    // for everything else.
    if let Some(dir) = std::env::var_os("DSHR_SANDBOX_RW_DIR").filter(|dir| !dir.is_empty()) {
        builder = builder.read_write(dir);
    }
    let started = std::time::Instant::now();
    let mut metadata_roots = vec![workspace.to_path_buf(), base.clone()];
    metadata_roots.extend(policy.writable_roots.iter().cloned());
    metadata_roots.extend(policy.readable_roots.iter().cloned());
    if let Some(dir) = std::env::var_os("DSHR_SANDBOX_RW_DIR").filter(|dir| !dir.is_empty()) {
        metadata_roots.push(PathBuf::from(dir));
    }
    let sandbox = builder.build().map_err(|error| error.to_string())?;
    if timing {
        eprintln!("dshr sandbox timing: build {:?}", started.elapsed());
    }
    let started = std::time::Instant::now();
    grant_ancestor_metadata(&metadata_roots);
    if timing {
        eprintln!("dshr sandbox timing: ancestors {:?}", started.elapsed());
    }
    let started = std::time::Instant::now();
    // AppContainer tokens include the user's `Users`/`Authenticated Users`
    // groups, so a file in the workspace inherits read access from the parent
    // directory regardless of a deny ACE for the package SID. Secret files
    // inside the granted roots therefore lose inheritance and group access;
    // the owning user, Administrators and SYSTEM keep full control.
    let mut hardened: Vec<PathBuf> = Vec::new();
    if policy.read_scope.is_protected() {
        let user_sid = current_user_sid()?;
        let mut roots = vec![policy.workspace.clone()];
        roots.extend(policy.writable_roots.iter().cloned());
        for root in &policy.readable_roots {
            let lower = root.to_string_lossy().to_lowercase();
            if lower.contains("\\windows\\")
                || lower.contains("\\program files")
                || lower.contains("\\program files (x86)")
            {
                continue;
            }
            roots.push(root.clone());
        }
        for path in denied_read_matches(policy, &roots) {
            protect_secret_path(&path, &user_sid)?;
            hardened.push(path);
        }
    }
    if timing {
        eprintln!("dshr sandbox timing: hardening {:?}", started.elapsed());
    }

    // `inherit` is used by the persistent bash shell: the helper is only a
    // launcher and must not own the pipes, so the shell keeps its stdio for the
    // whole session. One-shot commands keep the piped capture below.
    let inherited = std::env::var_os("DSHR_SANDBOX_STDIO").is_some_and(|value| value == "inherit");
    let stdio = if inherited {
        (Stdio::Inherit, Stdio::Inherit, Stdio::Inherit)
    } else {
        (Stdio::Null, Stdio::Piped, Stdio::Piped)
    };
    let started = std::time::Instant::now();
    // A stdio server may run from a configured cwd different from the policy
    // workspace; the helper is the process that sets the child directory on
    // Windows, so the parent passes it explicitly.
    let cwd = std::env::var_os("DSHR_SANDBOX_CWD")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace.to_path_buf());
    let child = match sandbox
        .command(program)
        .args(args)
        .current_dir(&cwd)
        .stdin(stdio.0)
        .stdout(stdio.1)
        .stderr(stdio.2)
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            restore_secret_inheritance(&hardened);
            return Err(error.to_string());
        }
    };
    if timing {
        eprintln!("dshr sandbox timing: spawn {:?}", started.elapsed());
        eprintln!("dshr sandbox timing: setup {:?}", setup_started.elapsed());
    }
    Ok(Prepared {
        child,
        hardened,
        timing,
        inherited,
    })
}

/// Windows system roots already grant AppContainer read/execute through their
/// default ACLs (as the vendored sandbox crate notes). Explicitly granting a
/// read ACE on `C:\Windows\System32` or `C:\Program Files*` would make the
/// sandbox builder propagate that ACE across the whole tree, which on a cold
/// runner costs more than the 30 s MCP startup budget. PATH entries for bare
/// MCP commands include those roots, so skip the redundant grant.
fn appcontainer_reads_by_default(root: &Path) -> bool {
    let root = root.to_string_lossy().to_lowercase();
    [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
    ]
    .into_iter()
    .filter_map(std::env::var_os)
    .map(|base| base.to_string_lossy().to_lowercase())
    .any(|base| {
        let base = base.trim_end_matches('\\');
        root == base || root.starts_with(&format!("{base}\\"))
    })
}

fn run_child(prepared: &mut Prepared) -> Result<ExitCode, String> {
    let inherited = prepared.inherited;
    let timing = prepared.timing;
    let started = std::time::Instant::now();
    if inherited {
        let status = prepared.child.wait().map_err(|error| error.to_string())?;
        if timing {
            eprintln!("dshr sandbox timing: wait {:?}", started.elapsed());
        }
        let code = status.code().unwrap_or(1);
        return Ok(ExitCode::from((code & 0xff) as u8));
    }
    let output = prepared
        .child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    if timing {
        eprintln!("dshr sandbox timing: wait {:?}", started.elapsed());
    }
    use std::io::Write;
    std::io::stdout()
        .write_all(&output.stdout)
        .map_err(|error| error.to_string())?;
    std::io::stderr()
        .write_all(&output.stderr)
        .map_err(|error| error.to_string())?;
    let code = output.status.code().unwrap_or(1);
    Ok(ExitCode::from((code & 0xff) as u8))
}

/// Node's module resolution (and cmd/PowerShell path handling) lstat every
/// parent directory up to the drive root. An AppContainer token cannot read
/// attributes outside its granted roots, so `realpathSync` fails with EPERM on
/// `C:\` before the script starts. Grant a non-inheritable SYNCHRONIZE |
/// FILE_READ_ATTRIBUTES ACE to `ALL RESTRICTED APPLICATION PACKAGES` on each
/// ancestor directory: metadata/traversal only, no listing or file reads. The
/// well-known SID keeps the ACE idempotent across runs; best effort because an
/// ancestor may be owned by an administrator. Grant the ACE directly with
/// `SetFileSecurityW`: `icacls /grant` walks the subtree and on a cold runner
/// spends minutes on `C:\`, while the product MCP startup budget is 30 s.
fn grant_ancestor_metadata(roots: &[PathBuf]) {
    let mut ancestors: BTreeSet<PathBuf> = BTreeSet::new();
    for root in roots {
        let mut current = root.as_path();
        while let Some(parent) = current.parent() {
            if parent.as_os_str().is_empty() {
                break;
            }
            if parent.is_dir() {
                ancestors.insert(parent.to_path_buf());
            }
            if parent.parent().is_none() {
                break;
            }
            current = parent;
        }
    }
    for ancestor in ancestors {
        if let Err(error) = sandboxrs_windows::grant_ancestor_read_attributes(&ancestor) {
            eprintln!(
                "dshr sandbox: ancestor metadata {}: {error}",
                ancestor.display()
            );
        }
    }
}

fn current_user_sid() -> Result<String, String> {
    let output = std::process::Command::new("whoami")
        .args(["/user", "/fo", "csv", "/nh"])
        .output()
        .map_err(|error| format!("resolve current user SID: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "resolve current user SID: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&output.stdout)
        .split(',')
        .map(|part| part.trim().trim_matches('"'))
        .find(|part| part.starts_with("S-1-5-"))
        .map(ToOwned::to_owned)
        .ok_or_else(|| "resolve current user SID: no SID in whoami output".to_owned())
}

fn run_icacls(path: &Path, args: &[String]) -> Result<(), String> {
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

/// Re-enables inheritance on hardened secret files after the confined process
/// exits. The parent's ACL (including the current sandbox grant and the normal
/// group access) then applies again, so a later `unrestricted` run can read
/// the file and the user's ACL is not permanently rewritten.
fn restore_secret_inheritance(paths: &[PathBuf]) {
    for path in paths {
        let _ = std::process::Command::new("icacls")
            .arg(path)
            .arg("/inheritance:e")
            .output();
    }
}

fn protect_secret_path(path: &Path, user_sid: &str) -> Result<(), String> {
    let suffix = if path.is_dir() { "(OI)(CI)(F)" } else { "(F)" };
    run_icacls(path, &["/inheritance:r".to_owned()])?;
    for principal in [user_sid, "S-1-5-32-544", "S-1-5-18"] {
        run_icacls(
            path,
            &["/grant:r".to_owned(), format!("*{principal}:{suffix}")],
        )?;
    }
    Ok(())
}
