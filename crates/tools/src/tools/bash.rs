use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
#[cfg(not(windows))]
use base64::Engine;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

use crate::registry::{Tool, ToolCtx, ToolError, ToolOutcome};
use dshr_sandbox::Sandbox;
use std::path::PathBuf;
use std::sync::Arc;

struct Shell {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    /// Windows shell scratch directory for per-command scripts and output.
    #[cfg_attr(not(windows), allow(dead_code))]
    work_dir: Option<PathBuf>,
    /// Whether the startup banner has been consumed (Windows only).
    #[cfg_attr(not(windows), allow(dead_code))]
    primed: bool,
}

impl Drop for Shell {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
        if let Some(dir) = &self.work_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

#[derive(Default)]
pub struct BashTool {
    sandbox: Option<Arc<Sandbox>>,
    shells: Arc<Mutex<HashMap<String, Shell>>>,
}

impl BashTool {
    #[must_use]
    pub fn new(sandbox: Option<Arc<Sandbox>>) -> Self {
        Self {
            sandbox,
            shells: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

const MARKER_PREFIX: &str = "__DSHR_DONE_";
const PROMPT_SENTINEL: &str = "__DSHR_PS1__";

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> &'static str {
        "bash"
    }

    fn description(&self) -> &'static str {
        "Run a shell command in a persistent workspace shell. Returns exit status, stdout, and stderr."
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["command"],
            "additionalProperties": false,
            "properties": {
                "command": {"type": "string", "minLength": 1},
                "timeout_secs": {"type": "integer", "minimum": 1, "maximum": 600}
            }
        })
    }

    async fn execute(&self, ctx: &ToolCtx, args: Value) -> Result<ToolOutcome, ToolError> {
        let command = args["command"]
            .as_str()
            .ok_or_else(|| ToolError::InvalidArgs("command is required".into()))?;
        let timeout =
            Duration::from_secs(args["timeout_secs"].as_u64().unwrap_or(60).clamp(1, 600));
        self.run_persistent(ctx, command, timeout).await
    }
}

impl BashTool {
    async fn run_persistent(
        &self,
        ctx: &ToolCtx,
        command: &str,
        timeout: Duration,
    ) -> Result<ToolOutcome, ToolError> {
        let mut shells = self.shells.lock().await;
        let key = ctx.session_id.as_str().to_owned();
        if !shells.contains_key(&key) {
            shells.insert(key.clone(), spawn_shell(ctx, self.sandbox.as_ref())?);
        }
        let Some(shell) = shells.get_mut(&key) else {
            return Err(ToolError::Failed("shell disappeared".into()));
        };
        // Windows prints a startup banner and a prompt before every command;
        // consume the banner once and make the prompt a fixed sentinel that the
        // reader strips from the result.
        if cfg!(windows) && !shell.primed {
            let primer = format!("{MARKER_PREFIX}PRIMER_{}__", uuid::Uuid::new_v4().simple());
            let line = format!("echo {primer}\r\n");
            if shell.stdin.write_all(line.as_bytes()).await.is_err()
                || shell.stdin.flush().await.is_err()
            {
                if let Some(mut broken) = shells.remove(&key) {
                    let _ = broken.child.start_kill();
                }
                return Err(ToolError::Failed("shell stdin closed".into()));
            }
            let read = read_until_marker(&mut shell.stdout, &primer);
            if tokio::time::timeout(timeout, read).await.is_err() {
                if let Some(mut broken) = shells.remove(&key) {
                    let _ = broken.child.start_kill();
                }
                return Err(ToolError::Timeout);
            }
            shell.primed = true;
        }
        // A per-call nonce keeps a marker printed by the command itself from
        // terminating the read early and desynchronising the shell.
        #[cfg(not(windows))]
        let (lines, marker) = {
            let encoded = base64::engine::general_purpose::STANDARD.encode(command.as_bytes());
            let nonce = uuid::Uuid::new_v4().simple().to_string();
            (
                format!("__dshr_marker={nonce}; eval \"$(printf %s '{encoded}' | base64 -d)\"\n"),
                format!("{MARKER_PREFIX}{nonce}__"),
            )
        };
        #[cfg(windows)]
        let (lines, marker) = windows_shell_command(command, shell)?;
        if shell.stdin.write_all(lines.as_bytes()).await.is_err()
            || shell.stdin.flush().await.is_err()
        {
            if let Some(mut broken) = shells.remove(&key) {
                let _ = broken.child.start_kill();
            }
            return Err(ToolError::Failed("shell stdin closed".into()));
        }
        let read = read_until_marker(&mut shell.stdout, &marker);
        let result = tokio::select! {
            _ = ctx.cancel.cancelled() => None,
            result = tokio::time::timeout(timeout, read) => result.ok(),
        };
        match result {
            Some(Ok((code, output))) => {
                let mut content = format!("exit: {code}");
                if !output.trim().is_empty() {
                    content.push_str("\nstdout:\n");
                    content.push_str(output.trim_end());
                }
                Ok(ToolOutcome {
                    content,
                    is_error: code != 0,
                    files: Vec::new(),
                })
            }
            Some(Err(error)) => {
                // The shell died (or its output blew the cap); drop it so the
                // next call starts a fresh one, and surface the real error
                // instead of misreporting it as a timeout.
                if let Some(mut shell) = shells.remove(&key) {
                    let _ = shell.child.start_kill();
                }
                Err(error)
            }
            None => {
                if let Some(mut shell) = shells.remove(&key) {
                    let _ = shell.child.start_kill();
                }
                if ctx.cancel.is_cancelled() {
                    Err(ToolError::Cancelled)
                } else {
                    Err(ToolError::Timeout)
                }
            }
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn windows_shell_command(command: &str, shell: &Shell) -> Result<(String, String), ToolError> {
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let marker = format!("{MARKER_PREFIX}{nonce}__");
    let work_dir = shell
        .work_dir
        .as_ref()
        .ok_or_else(|| ToolError::Failed("shell scratch directory missing".into()))?;
    let script_path = work_dir.join(format!("{nonce}.cmd"));
    let wrapper_path = work_dir.join(format!("{nonce}-run.cmd"));
    let out_path = work_dir.join(format!("{nonce}.out"));
    let body = command.replace("\r\n", "\n").replace('\n', "\r\n");
    std::fs::write(&script_path, body)
        .map_err(|error| ToolError::Failed(format!("write shell script: {error}")))?;
    let wrapper = format!(
        "@echo off\r\ncall \"{}\"\r\necho {marker}%ERRORLEVEL%\r\n",
        script_path.display()
    );
    std::fs::write(&wrapper_path, wrapper)
        .map_err(|error| ToolError::Failed(format!("write shell wrapper: {error}")))?;
    // Keep the files: deleting an output file that a background child
    // still holds prints "Access is denied." into the shell's stdout.
    let line = format!(
        "call \"{}\" > \"{}\" 2>&1 & type \"{}\"\r\n",
        wrapper_path.display(),
        out_path.display(),
        out_path.display(),
    );
    Ok((line, marker))
}

#[cfg_attr(not(windows), allow(dead_code))]
fn persistent_shell_command(
    sandbox: Option<&Arc<Sandbox>>,
    work_dir: &std::path::Path,
) -> Result<Command, ToolError> {
    let program = std::env::var("COMSPEC").unwrap_or_else(|_| "cmd.exe".to_owned());
    let args = vec!["/Q".to_owned(), "/D".to_owned()];
    let (program, args) = if let Some(sandbox) = sandbox {
        let confined = sandbox
            .confine(&program, &args)
            .map_err(|error| ToolError::Denied(error.to_string()))?;
        (confined.program, confined.args)
    } else {
        (program, args)
    };
    let mut command = Command::new(program);
    command
        .args(args)
        .env("PROMPT", PROMPT_SENTINEL)
        .env("DSHR_SANDBOX_STDIO", "inherit")
        .env("DSHR_SANDBOX_RW_DIR", work_dir)
        // Persistent bash lifetime is the session lifetime: the helper must
        // not impose a command timeout on the long-lived shell. When the
        // session drops the shell, the helper is killed and its Job Object
        // (`KILL_ON_JOB_CLOSE`) terminates the whole shell tree.
        .env("DSHR_SANDBOX_TIMEOUT_SECS", "0");
    Ok(command)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn spawn_windows_shell(ctx: &ToolCtx, sandbox: Option<&Arc<Sandbox>>) -> Result<Shell, ToolError> {
    let work_dir = std::env::temp_dir().join(format!("dshr-bash-{}", ctx.session_id.as_str()));
    if work_dir.exists() {
        let _ = std::fs::remove_dir_all(&work_dir);
    }
    std::fs::create_dir_all(&work_dir)
        .map_err(|error| ToolError::Failed(format!("create shell scratch dir: {error}")))?;
    let command = persistent_shell_command(sandbox, &work_dir)?;
    spawn_shell_common(command, ctx, Some(work_dir))
}

fn spawn_shell(ctx: &ToolCtx, sandbox: Option<&Arc<Sandbox>>) -> Result<Shell, ToolError> {
    #[cfg(windows)]
    {
        spawn_windows_shell(ctx, sandbox)
    }
    #[cfg(not(windows))]
    {
        // Each command writes into its own temp file: a background child that
        // inherits the shell's stdout can only append to that (already removed)
        // file, so its late output cannot leak into the next call's result.
        //
        // The scratch directory is pre-created and added to the sandbox policy
        // as a whole readable/writable root. A protected Linux read scope
        // splits every directory that can contain a denied name into a
        // directory-listing rule plus per-file rules; a temp file created
        // later there would be writable but unreadable (mktemp even opens it
        // O_RDWR and fails), which left the persistent shell unable to capture
        // output on Linux.
        let work_dir = std::env::temp_dir().join(format!("dshr-bash-{}", ctx.session_id.as_str()));
        if work_dir.exists() {
            let _ = std::fs::remove_dir_all(&work_dir);
        }
        std::fs::create_dir_all(&work_dir)
            .map_err(|error| ToolError::Failed(format!("create shell scratch dir: {error}")))?;
        let script = r#"trap 'printf "\n__DSHR_DONE_%s__%s\n" "$__dshr_marker" "$?"' EXIT
exec 2>&1
__dshr_marker=init
while IFS= read -r line; do
  tmp=$(mktemp "${DSHR_BASH_TMPDIR:-/tmp}/dshr-bash.XXXXXX") || break
  eval "$line" >"$tmp" 2>&1
  __dshr_code=$?
  cat "$tmp"
  rm -f "$tmp"
  printf '\n__DSHR_DONE_%s__%s\n' "$__dshr_marker" "$__dshr_code"
done"#;
        let sandbox = sandbox.map(|sandbox| {
            let mut policy = sandbox.policy().clone();
            if !policy.writable_roots.contains(&work_dir) {
                policy.writable_roots.push(work_dir.clone());
            }
            if !policy.readable_roots.contains(&work_dir) {
                policy.readable_roots.push(work_dir.clone());
            }
            Arc::new(sandbox.with_policy(policy))
        });
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        if let Some(sandbox) = &sandbox {
            let confined = sandbox
                .confine("sh", &["-c".to_owned(), script.to_owned()])
                .map_err(|error| ToolError::Denied(error.to_string()))?;
            command = Command::new(confined.program);
            command.args(confined.args);
        }
        command.env("DSHR_BASH_TMPDIR", &work_dir);
        spawn_shell_common(command, ctx, Some(work_dir))
    }
}

fn spawn_shell_common(
    mut command: Command,
    ctx: &ToolCtx,
    work_dir: Option<PathBuf>,
) -> Result<Shell, ToolError> {
    let mut child = command
        .current_dir(&ctx.cwd)
        .kill_on_drop(true)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|error| ToolError::Failed(format!("spawn shell: {error}")))?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| ToolError::Failed("shell stdin missing".into()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ToolError::Failed("shell stdout missing".into()))?;
    Ok(Shell {
        child,
        stdin,
        stdout: BufReader::new(stdout),
        work_dir,
        primed: false,
    })
}

async fn read_until_marker(
    stdout: &mut BufReader<ChildStdout>,
    marker: &str,
) -> Result<(i32, String), ToolError> {
    let mut output = String::new();
    loop {
        let mut line = String::new();
        let read = stdout
            .read_line(&mut line)
            .await
            .map_err(|error| ToolError::Failed(format!("read shell output: {error}")))?;
        if read == 0 {
            return Err(ToolError::Failed("shell exited".into()));
        }
        line = line.replace(PROMPT_SENTINEL, "");
        if let Some(position) = line.find(marker) {
            let code = line[position + marker.len()..].trim().parse().unwrap_or(-1);
            output.push_str(&line[..position]);
            return Ok((code, output));
        }
        output.push_str(&line);
        if output.len() > 1_000_000 {
            return Err(ToolError::Failed("shell output too large".into()));
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::ctx;

    #[tokio::test]
    async fn persists_cwd_and_env_between_calls() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        tool.execute(
            &ctx,
            json!({"command": "cd /tmp && export DSHR_PERSIST=yes"}),
        )
        .await
        .expect("cd");
        let outcome = tool
            .execute(
                &ctx,
                json!({"command": "pwd; printf ' %s' \"$DSHR_PERSIST\""}),
            )
            .await
            .expect("pwd");
        assert!(outcome.content.contains("/tmp"), "{}", outcome.content);
        assert!(outcome.content.contains("yes"), "{}", outcome.content);
    }

    #[tokio::test]
    async fn keeps_sessions_isolated() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let first = ctx(dir.path());
        let second = ctx(dir.path());
        tool.execute(&first, json!({"command": "cd /tmp"}))
            .await
            .expect("cd");
        let outcome = tool
            .execute(&second, json!({"command": "pwd"}))
            .await
            .expect("pwd");
        // Compare against the session's own cwd instead of a `/tmp` needle:
        // `tempfile::tempdir()` itself lives under `/tmp` on Linux, so a
        // substring check would fail there even though the sessions are isolated.
        let workspace = dir.path().canonicalize().expect("canonical workspace");
        let printed = outcome
            .content
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with('/'))
            .unwrap_or_default();
        let printed = std::path::Path::new(printed)
            .canonicalize()
            .unwrap_or_else(|_| std::path::PathBuf::from(printed));
        assert_eq!(printed, workspace, "{}", outcome.content);
        assert_ne!(printed, std::path::Path::new("/tmp"), "{}", outcome.content);
    }

    #[tokio::test]
    async fn runs_command_and_captures_output() {
        let dir = tempfile::tempdir().expect("tempdir");
        let outcome = BashTool::default()
            .execute(&ctx(dir.path()), json!({"command": "printf hello"}))
            .await
            .expect("bash");
        assert!(outcome.content.contains("hello"), "{}", outcome.content);
        assert!(!outcome.is_error);
    }

    #[tokio::test]
    async fn reports_non_zero_exit() {
        let dir = tempfile::tempdir().expect("tempdir");
        let outcome = BashTool::default()
            .execute(&ctx(dir.path()), json!({"command": "exit 3"}))
            .await
            .expect("bash");
        assert!(outcome.is_error);
        assert!(outcome.content.contains("exit: 3"));
    }

    #[tokio::test]
    async fn honours_timeout() {
        let dir = tempfile::tempdir().expect("tempdir");
        let error = BashTool::default()
            .execute(
                &ctx(dir.path()),
                json!({"command": "sleep 5", "timeout_secs": 1}),
            )
            .await
            .expect_err("timeout");
        assert!(matches!(error, ToolError::Timeout));
    }

    #[tokio::test]
    async fn marker_text_in_output_does_not_desynchronise() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        let first = tool
            .execute(&ctx, json!({"command": "printf '__DSHR_DONE__ 0\\n'"}))
            .await
            .expect("first");
        assert!(!first.is_error, "{}", first.content);
        assert!(first.content.contains("__DSHR_DONE__"), "{}", first.content);

        let second = tool
            .execute(&ctx, json!({"command": "printf after"}))
            .await
            .expect("second");
        assert!(!second.is_error, "{}", second.content);
        assert!(second.content.contains("after"), "{}", second.content);
        assert!(
            !second.content.contains("__DSHR_DONE__"),
            "stale marker leaked: {}",
            second.content
        );
    }

    #[tokio::test]
    async fn background_output_does_not_leak_into_the_next_call() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        let first = tool
            .execute(
                &ctx,
                json!({"command": "(sleep 0.3; echo leaked) & echo first"}),
            )
            .await
            .expect("first");
        assert!(first.content.contains("first"), "{}", first.content);

        tokio::time::sleep(Duration::from_millis(500)).await;
        let second = tool
            .execute(&ctx, json!({"command": "printf second"}))
            .await
            .expect("second");
        assert!(second.content.contains("second"), "{}", second.content);
        assert!(
            !second.content.contains("leaked"),
            "background output leaked: {}",
            second.content
        );
    }
}

#[cfg(all(test, windows))]
mod windows_tests {
    use super::*;
    use crate::test_support::ctx;

    #[tokio::test]
    async fn runs_command_and_persists_cwd() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        tool.execute(&ctx, json!({"command": "cd /d %TEMP%"}))
            .await
            .expect("cd");
        let outcome = tool
            .execute(&ctx, json!({"command": "cd"}))
            .await
            .expect("cd print");
        let temp = std::env::temp_dir()
            .display()
            .to_string()
            .trim_end_matches(['\\', '/'])
            .to_lowercase();
        assert!(
            outcome.content.to_lowercase().contains(&temp),
            "{}",
            outcome.content
        );
    }

    #[tokio::test]
    async fn marker_text_in_output_does_not_desynchronise() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        let first = tool
            .execute(&ctx, json!({"command": "echo __DSHR_DONE__ 0"}))
            .await
            .expect("first");
        assert!(!first.is_error, "{}", first.content);
        assert!(first.content.contains("__DSHR_DONE__"), "{}", first.content);

        let second = tool
            .execute(&ctx, json!({"command": "echo after"}))
            .await
            .expect("second");
        assert!(!second.is_error, "{}", second.content);
        assert!(second.content.contains("after"), "{}", second.content);
        assert!(
            !second.content.contains("__DSHR_DONE__"),
            "stale marker leaked: {}",
            second.content
        );
    }

    #[tokio::test]
    async fn background_output_does_not_leak_into_the_next_call() {
        let dir = tempfile::tempdir().expect("tempdir");
        let tool = BashTool::default();
        let ctx = ctx(dir.path());
        let first = tool
            .execute(
                &ctx,
                json!({"command": "start /b cmd /c \"ping -n 3 127.0.0.1 >nul & echo leaked & echo done>background-done.txt\" & echo first"}),
            )
            .await
            .expect("first");
        assert!(first.content.contains("first"), "{}", first.content);

        // Wait for the background command's own completion marker instead of
        // racing a fixed 2 s sleep against `ping` on a cold runner. The marker
        // is written after `echo leaked`, so the late output has been produced
        // before the next call starts.
        let marker = dir.path().join("background-done.txt");
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        while !marker.exists() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "background command did not finish within 30 s"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
        let second = tool
            .execute(&ctx, json!({"command": "echo second"}))
            .await
            .expect("second");
        assert!(second.content.contains("second"), "{}", second.content);
        assert!(
            !second.content.contains("leaked"),
            "background output leaked: {}",
            second.content
        );
    }

    #[tokio::test]
    async fn reports_non_zero_exit() {
        let dir = tempfile::tempdir().expect("tempdir");
        let outcome = BashTool::default()
            .execute(&ctx(dir.path()), json!({"command": "cmd /c exit 3"}))
            .await
            .expect("bash");
        assert!(outcome.is_error);
        assert!(outcome.content.contains("exit: 3"), "{}", outcome.content);
    }

    #[test]
    fn persistent_bash_lifetime_is_session() {
        let dir = tempfile::tempdir().expect("tempdir");
        let work_dir = dir.path().join("scratch");
        std::fs::create_dir_all(&work_dir).expect("scratch");
        let command = persistent_shell_command(None, &work_dir).expect("command");
        let envs: HashMap<_, _> = command
            .as_std()
            .get_envs()
            .map(|(key, value)| (key.to_os_string(), value.map(std::ffi::OsStr::to_os_string)))
            .collect();
        let env = |name: &str| {
            envs.get(std::ffi::OsStr::new(name))
                .and_then(|value| value.as_deref())
        };
        // `0` removes the helper's process-lifetime limit; the shell is meant
        // to live as long as the session. This test proves only that the
        // helper is configured that way (plus inherit stdio and the scratch
        // dir). It is NOT proof of termination: the AppContainer lifetime is
        // exercised on Windows by
        // `persistent_shell_survives_setup_timeout_and_dies_with_session` in
        // crates/cli/tests/windows_sandbox.rs (survives the setup deadline,
        // then the shell tree reaches EOF when the session/helper is dropped).
        assert_eq!(
            env("DSHR_SANDBOX_TIMEOUT_SECS"),
            Some(std::ffi::OsStr::new("0"))
        );
        assert_eq!(
            env("DSHR_SANDBOX_STDIO"),
            Some(std::ffi::OsStr::new("inherit"))
        );
        assert_eq!(env("DSHR_SANDBOX_RW_DIR"), Some(work_dir.as_os_str()));
    }

    fn sandbox_wrapper() -> PathBuf {
        if let Some(path) =
            std::env::var_os("DSHR_SANDBOX_WRAPPER").filter(|value| !value.is_empty())
        {
            return PathBuf::from(path);
        }
        // cargo places this test harness under target/<triple>/debug/build or
        // target/<triple>/debug/deps; the AppContainer wrapper is the CLI
        // binary built at target/<triple>/debug/dshr.exe by the dshr-cli test
        // builds. Using the test harness itself as the wrapper would never
        // implement __sandbox-exec.
        std::env::current_exe()
            .ok()
            .and_then(|exe| {
                let mut dir = exe.parent();
                while let Some(current) = dir {
                    let candidate = current.join("dshr.exe");
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                    dir = current.parent();
                }
                None
            })
            .unwrap_or_default()
    }

    #[tokio::test]
    async fn persistent_bash_runs_under_appcontainer_and_helper_dies_with_session() {
        let wrapper = sandbox_wrapper();
        if !wrapper.is_file() {
            if std::env::var("DSHR_REQUIRE_LIVE").is_ok_and(|value| value == "1") {
                panic!(
                    "DSHR_REQUIRE_LIVE=1 but the AppContainer helper wrapper {} is missing (set DSHR_SANDBOX_WRAPPER or build the dshr CLI)",
                    wrapper.display()
                );
            }
            eprintln!(
                "skip: AppContainer helper wrapper {} is unavailable (persistent_bash_runs_under_appcontainer_and_helper_dies_with_session)",
                wrapper.display()
            );
            return;
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let workspace = dir.path().join("workspace");
        std::fs::create_dir_all(&workspace).expect("workspace");
        let ctx = ctx(&workspace);
        let sandbox = Arc::new(Sandbox::with_wrapper(
            dshr_sandbox::SandboxPolicy::workspace_write(&workspace),
            wrapper,
        ));
        let tool = BashTool::new(Some(sandbox));
        let outcome = tool
            .execute(&ctx, json!({"command": "echo appcontainer-persistent-ok"}))
            .await
            .expect("bash under AppContainer");
        assert!(
            outcome.content.contains("appcontainer-persistent-ok"),
            "{}",
            outcome.content
        );
        // The helper is the direct child; its Job Object owns the cmd tree.
        let helper_pid = {
            let shells = tool.shells.lock().await;
            shells.values().next().and_then(|shell| shell.child.id())
        }
        .expect("persistent shell helper pid");
        // Dropping the tool is the session-close path: Shell::drop kills the
        // helper, whose Job Object (KILL_ON_JOB_CLOSE) terminates the shell.
        drop(tool);
        let pid = helper_pid;
        // Generous test deadline: a cold runner may take a moment to reap the
        // helper and its Job Object, but a surviving helper is still caught.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        loop {
            let output = std::process::Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/NH"])
                .output()
                .expect("tasklist");
            let text = String::from_utf8_lossy(&output.stdout);
            if !text.contains(&pid.to_string()) {
                break;
            }
            if tokio::time::Instant::now() >= deadline {
                panic!("persistent bash helper process {pid} survived session drop: {text}");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}
