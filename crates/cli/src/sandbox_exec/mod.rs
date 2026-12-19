//! Hidden helper that applies the platform sandbox, then runs the target.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use dshr_sandbox::{NetworkMode, ReadScope, SandboxMode, SandboxPolicy};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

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
    let invocation = parse_invocation(std::env::args_os().skip(2))?;
    platform_execute(
        &invocation.policy,
        invocation.program,
        invocation.args,
        invocation.acl_home,
    )
}

/// Parsed helper argv. `acl_home` is the harness home the CLI passed as
/// `--home <dir>`: the ACL journal lives in `<home>/sandbox-acl`, the same
/// directory `dshr sandbox repair` / `dshr doctor` read. `None` keeps the
/// helper's own `$DSH_HOME` / `~/.dshr` fallback for direct invocations.
struct Invocation {
    policy: SandboxPolicy,
    acl_home: Option<PathBuf>,
    program: OsString,
    args: Vec<OsString>,
}

fn parse_invocation<I>(args: I) -> Result<Invocation, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    let mut mode = "workspace-write".to_owned();
    let mut workspace = std::env::current_dir().map_err(|error| error.to_string())?;
    let mut network = "deny".to_owned();
    let mut read_scope = "protected".to_owned();
    let mut writable: Vec<PathBuf> = Vec::new();
    let mut readable: Vec<PathBuf> = Vec::new();
    let mut denied_read: Vec<PathBuf> = Vec::new();
    let mut denied_names: Vec<String> = Vec::new();
    let mut acl_home: Option<PathBuf> = None;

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
            Some("--home") => {
                acl_home = Some(
                    args.next()
                        .map(PathBuf::from)
                        .ok_or("missing --home value")?,
                );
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
    Ok(Invocation {
        policy,
        acl_home,
        program,
        args: rest,
    })
}

#[cfg(target_os = "linux")]
fn platform_execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
    _acl_home: Option<PathBuf>,
) -> Result<ExitCode, String> {
    linux::execute(policy, program, args)
}

#[cfg(target_os = "windows")]
fn platform_execute(
    policy: &SandboxPolicy,
    program: OsString,
    args: Vec<OsString>,
    acl_home: Option<PathBuf>,
) -> Result<ExitCode, String> {
    windows::execute(policy, program, args, acl_home)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn platform_execute(
    _policy: &SandboxPolicy,
    _program: OsString,
    _args: Vec<OsString>,
    _acl_home: Option<PathBuf>,
) -> Result<ExitCode, String> {
    Err("the sandbox helper is only available on Linux and Windows".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn helper_parses_explicit_home_argument() {
        let invocation = parse_invocation(os(&[
            "--home",
            r"C:\Users\me\dshr-home",
            "--mode",
            "workspace-write",
            "--workspace",
            r"C:\work",
            "--",
            "cmd",
            "/C",
            "echo ok",
        ]))
        .expect("parse");
        assert_eq!(
            invocation.acl_home,
            Some(PathBuf::from(r"C:\Users\me\dshr-home"))
        );
        assert_eq!(invocation.policy.workspace, PathBuf::from(r"C:\work"));
        assert_eq!(invocation.program, OsString::from("cmd"));
        assert_eq!(invocation.args, os(&["/C", "echo ok"]));
    }

    #[test]
    fn helper_without_home_keeps_its_fallback() {
        let invocation = parse_invocation(os(&[
            "--mode",
            "workspace-write",
            "--workspace",
            r"C:\work",
            "--",
            "cmd",
        ]))
        .expect("parse");
        assert_eq!(invocation.acl_home, None);
        assert_eq!(invocation.program, OsString::from("cmd"));
    }

    #[test]
    fn helper_refuses_a_missing_home_value() {
        let error = parse_invocation(os(&["--home"]))
            .err()
            .expect("missing --home value must fail");
        assert!(error.contains("missing --home value"), "{error}");
    }
}
