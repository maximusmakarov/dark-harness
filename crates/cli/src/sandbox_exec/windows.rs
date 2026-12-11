//! Windows: launch the target inside an AppContainer via sandboxrs-windows.

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use sandboxrs_windows::{Sandbox, Stdio};

pub fn execute(
    mode: &str,
    workspace: &Path,
    network: &str,
    program: OsString,
    args: Vec<OsString>,
) -> Result<ExitCode, String> {
    if network == "allow" {
        // AppContainer runs without the internetClient capability, so there is
        // no way to grant network access; fail closed instead of pretending.
        return Err(
            "network access is not supported by the Windows AppContainer sandbox".to_owned(),
        );
    }
    let timeout = std::env::var("DSHR_SANDBOX_SETUP_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(300);
    let workspace = workspace.to_path_buf();
    let mode = mode.to_owned();
    crate::sandbox_exec::run_with_timeout(std::time::Duration::from_secs(timeout), move || {
        execute_inner(&mode, &workspace, &program, &args)
    })
}

fn execute_inner(
    mode: &str,
    workspace: &Path,
    program: &OsString,
    args: &[OsString],
) -> Result<ExitCode, String> {
    let base = if mode == "read-only" {
        let base = std::env::temp_dir().join(format!("dshr-readonly-{}", std::process::id()));
        std::fs::create_dir_all(&base).map_err(|error| error.to_string())?;
        base
    } else {
        workspace.to_path_buf()
    };
    let process_timeout = std::env::var("DSHR_SANDBOX_TIMEOUT_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(3600);
    let mut builder =
        Sandbox::builder(&base).timeout(std::time::Duration::from_secs(process_timeout));
    if mode == "read-only" {
        builder = builder.read_only(workspace);
    }
    // A persistent shell needs a private scratch directory for its per-command
    // script/output files; the parent passes the path and the mode is unchanged
    // for everything else.
    if let Some(dir) = std::env::var_os("DSHR_SANDBOX_RW_DIR").filter(|dir| !dir.is_empty()) {
        builder = builder.read_write(dir);
    }
    // Opt-in phase timing: AppContainer setup dominates cramped Windows hosts,
    // and the numbers decide whether a persistent helper is paying off.
    let timing = std::env::var_os("DSHR_SANDBOX_TIMING").is_some();
    let started = std::time::Instant::now();
    let sandbox = builder.build().map_err(|error| error.to_string())?;
    if timing {
        eprintln!("dshr sandbox timing: build {:?}", started.elapsed());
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
    let mut child = sandbox
        .command(program)
        .args(args)
        .current_dir(workspace)
        .stdin(stdio.0)
        .stdout(stdio.1)
        .stderr(stdio.2)
        .spawn()
        .map_err(|error| error.to_string())?;
    if timing {
        eprintln!("dshr sandbox timing: spawn {:?}", started.elapsed());
    }
    if inherited {
        let status = child.wait().map_err(|error| error.to_string())?;
        if timing {
            eprintln!("dshr sandbox timing: wait {:?}", started.elapsed());
        }
        let code = status.code().unwrap_or(1);
        return Ok(ExitCode::from((code & 0xff) as u8));
    }
    let started = std::time::Instant::now();
    let output = child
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
