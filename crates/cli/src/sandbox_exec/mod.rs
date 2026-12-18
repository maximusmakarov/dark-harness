//! Hidden helper that applies the platform sandbox, then runs the target.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use dshr_sandbox::{NetworkMode, ReadScope, SandboxMode, SandboxPolicy};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

/// Runs `work` on a helper thread and fails closed if it does not finish.
#[cfg(target_os = "windows")]
pub fn run_with_timeout<T, F>(timeout: std::time::Duration, work: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver
        .recv_timeout(timeout)
        .map_err(|_| format!("sandbox setup exceeded {}s", timeout.as_secs()))?
}

pub fn run() -> ExitCode {
    match run_inner() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("dshr sandbox: {error}");
            ExitCode::from(125)
        }
    }
}

fn run_inner() -> Result<ExitCode, String> {
    let mut args = std::env::args_os().skip(2);
    let mut mode = "workspace-write".to_owned();
    let mut workspace = std::env::current_dir().map_err(|error| error.to_string())?;
    let mut network = "deny".to_owned();
    let mut read_scope = "protected".to_owned();
    let mut writable: Vec<PathBuf> = Vec::new();
    let mut readable: Vec<PathBuf> = Vec::new();
    let mut denied_read: Vec<PathBuf> = Vec::new();
    let mut denied_names: Vec<String> = Vec::new();

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--mode") => {
                mode = args
                    .next()
                    .and_then(|value| value.to_str().map(ToOwned::to_owned))
                    .ok_or("missing --mode value")?;
            }
            Some("--workspace") => {
                workspace = args
                    .next()
                    .map(PathBuf::from)
                    .ok_or("missing --workspace value")?;
            }
            Some("--network") => {
                network = args
                    .next()
                    .and_then(|value| value.to_str().map(ToOwned::to_owned))
                    .ok_or("missing --network value")?;
            }
            Some("--writable") => {
                writable.push(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or("missing --writable value")?,
                );
            }
            Some("--readable") => {
                readable.push(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or("missing --readable value")?,
                );
            }
            Some("--read-scope") => {
                read_scope = args
                    .next()
                    .and_then(|value| value.to_str().map(ToOwned::to_owned))
                    .ok_or("missing --read-scope value")?;
            }
            Some("--deny-read") => {
                denied_read.push(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or("missing --deny-read value")?,
                );
            }
            Some("--deny-name") => {
                denied_names.push(
                    args.next()
                        .and_then(|value| value.to_str().map(ToOwned::to_owned))
                        .ok_or("missing --deny-name value")?,
                );
            }
            Some("--") => break,
            other => return Err(format!("unexpected argument: {other:?}")),
        }
    }

    let program = args.next().ok_or("missing command")?;
    let rest = args.collect::<Vec<_>>();
    let mode = SandboxMode::parse(&mode).ok_or_else(|| format!("unknown mode '{mode}'"))?;
    let network =
        NetworkMode::parse(&network).ok_or_else(|| format!("unknown network mode '{network}'"))?;
    let read_scope = ReadScope::parse(&read_scope)
        .ok_or_else(|| format!("unknown read scope '{read_scope}'"))?;
    let policy = SandboxPolicy {
        mode,
        workspace,
        network,
        writable_roots: writable,
        readable_roots: readable,
        read_scope,
        denied_read_paths: denied_read,
        denied_read_names: denied_names,
    };
    platform_execute(&policy, program, rest)
}

#[cfg(target_os = "linux")]
fn platform_execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
) -> Result<ExitCode, String> {
    linux::execute(policy, program, args)
}

#[cfg(target_os = "windows")]
fn platform_execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
) -> Result<ExitCode, String> {
    windows::execute(policy, program, args)
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::run_with_timeout;
    use std::time::Duration;

    #[test]
    fn returns_work_result() {
        let value = run_with_timeout(Duration::from_secs(1), || Ok(7)).expect("result");
        assert_eq!(value, 7);
    }

    #[test]
    fn times_out_blocked_work() {
        let error = run_with_timeout(Duration::from_millis(10), || {
            std::thread::sleep(Duration::from_millis(100));
            Ok(1)
        })
        .expect_err("timeout");
        assert!(error.contains("exceeded"), "{error}");
    }
}
