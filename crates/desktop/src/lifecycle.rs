//! Desktop server lifecycle: spawn `dshr serve`, pick a free port, stop it and
//! maintain the small state files (profile, folder, last-good, logs).

use std::path::Path;
use std::process::Child;

use tauri::AppHandle;

use crate::*;

const HEALTH_TIMEOUT: Duration = Duration::from_secs(20);

/// Kills and reaps a spawned server unless the guard is disarmed. Keeping the
/// child behind a guard means every early return (a failed health wait, a
/// future fallible step or a panic) tears the child down instead of leaking a
/// `dshr serve` process.
struct ChildGuard<'a> {
    child: &'a mut Child,
    armed: bool,
}

impl<'a> ChildGuard<'a> {
    fn new(child: &'a mut Child) -> Self {
        Self { child, armed: true }
    }

    fn disarm(mut self) {
        self.armed = false;
    }
}

impl Drop for ChildGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// Waits for the child to accept TCP connections on `port`. On timeout every
/// path through the guard terminates and reaps the child.
fn wait_health_for_child(child: &mut Child, port: u16, timeout: Duration) -> std::io::Result<()> {
    let guard = ChildGuard::new(child);
    wait_health(port, timeout)?;
    guard.disarm();
    Ok(())
}

pub(crate) fn start_server(
    home: &Path,
    profile: &str,
    folder: Option<&Path>,
    provider: Option<&ProviderSettings>,
) -> Result<(u16, String, Child), Box<dyn std::error::Error>> {
    let network = load_network_settings(home);
    let port = desktop_port(&network)?;
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let binary = find_binary()?;
    std::fs::create_dir_all(home)?;
    let log_path = home.join("desktop.log");
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    let err = log.try_clone()?;
    log_line(
        home,
        &format!(
            "start profile={profile} port={port} bin={} folder={}",
            binary.display(),
            folder.map_or("-".into(), |path| path.display().to_string())
        ),
    );
    let mut command = Command::new(&binary);
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    if let Some(environment) = login_env::apply(&mut command) {
        log_line(
            home,
            &format!(
                "login shell environment: {} variables from {}",
                environment.len(),
                environment.shell
            ),
        );
    }
    let safe_mode = plugins_disabled(home);
    let mut arguments = vec![
        "--home".to_owned(),
        home.display().to_string(),
        "--profile".to_owned(),
        profile.to_owned(),
        "serve".to_owned(),
        "--bind".to_owned(),
        network.bind.clone(),
        "--port".to_owned(),
        port.to_string(),
        "--token".to_owned(),
        token.clone(),
    ];
    if safe_mode {
        arguments.push("--safe-mode".to_owned());
    }
    // The active route and model live in `config.yaml` (shared with the web
    // Models page); only credentials ride in the environment.
    if let Some(provider) = provider {
        command.envs(&provider.env);
    }
    // The embedded server's web UI must not open the browser onboarding: the
    // desktop Settings window owns sign-in and the key surface.
    command.env("DSHR_DESKTOP", "1");
    let mut child = command
        .args(&arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(err))
        .spawn()?;
    wait_health_for_child(&mut child, port, HEALTH_TIMEOUT)?;
    Ok((port, token, child))
}

pub(crate) fn stop_server(app: &AppHandle) {
    if let Some(state) = app.try_state::<DesktopState>()
        && let Ok(mut slot) = state.server.lock()
        && let Some(mut child) = slot.take()
    {
        let _ = child.kill();
        let _ = child.wait();
    }
}

pub(crate) fn desktop_port(network: &NetworkSettings) -> Result<u16, Box<dyn std::error::Error>> {
    let env_port = std::env::var("DSHR_DESKTOP_PORT").ok();
    desktop_port_with(env_port.as_deref(), network.port, free_port)
}

/// Resolves the port the embedded server must listen on. Both
/// `DSHR_DESKTOP_PORT=0` and the saved setting `0` mean "random": a concrete
/// free port is chosen before spawning so health can be awaited on that port
/// (the server cannot report a random port back before it is healthy). An
/// explicit environment value overrides the saved setting, including forcing
/// random with `0`.
fn desktop_port_with(
    env_port: Option<&str>,
    configured_port: u16,
    choose_free: impl FnOnce() -> std::io::Result<u16>,
) -> Result<u16, Box<dyn std::error::Error>> {
    if let Some(value) = env_port {
        let port: u16 = value.parse()?;
        if port != 0 {
            return Ok(port);
        }
        return Ok(choose_free()?);
    }
    if configured_port != 0 {
        return Ok(configured_port);
    }
    Ok(choose_free()?)
}

pub(crate) fn home_dir() -> PathBuf {
    // An empty DSH_HOME (common in `env VAR= cmd` wrappers) would turn every
    // path into a relative one and scatter state across the working directory.
    if let Some(home) = std::env::var_os("DSH_HOME").filter(|value| !value.is_empty()) {
        return PathBuf::from(home);
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".dshr"))
        .unwrap_or_else(|| PathBuf::from(".dshr"))
}

pub(crate) fn plugins_disabled(home: &Path) -> bool {
    home.join("desktop-safe-mode").is_file() || home.join("plugins-disabled").is_file()
}

pub(crate) fn desktop_folder_path(home: &Path) -> PathBuf {
    home.join("desktop-folder")
}

pub(crate) fn load_desktop_folder(home: &Path) -> Option<PathBuf> {
    let value = std::fs::read_to_string(desktop_folder_path(home)).ok()?;
    let path = PathBuf::from(value.trim());
    path.is_dir().then_some(path)
}

pub(crate) fn save_desktop_folder(home: &Path, folder: Option<&Path>) -> Result<(), String> {
    match folder {
        Some(path) => std::fs::write(desktop_folder_path(home), format!("{}\n", path.display()))
            .map_err(|error| error.to_string()),
        None => match std::fs::remove_file(desktop_folder_path(home)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        },
    }
}

pub(crate) fn last_good_path(home: &Path) -> PathBuf {
    home.join("desktop-last-good")
}

pub(crate) fn load_last_good(home: &Path) -> Option<String> {
    std::fs::read_to_string(last_good_path(home))
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty() && value != "default")
}

pub(crate) fn save_last_good(home: &Path, profile: &str) {
    if profile != "default" {
        let _ = std::fs::write(last_good_path(home), format!("{profile}\n"));
    }
}

pub(crate) fn current_profile(home: &Path) -> String {
    std::fs::read_to_string(home.join("desktop-profile"))
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "default".to_owned())
}

pub(crate) fn list_profiles(home: &Path) -> Vec<String> {
    let mut profiles = vec!["default".to_owned()];
    if let Ok(entries) = std::fs::read_dir(home.join("profiles")) {
        for entry in entries.flatten() {
            if entry.path().is_dir()
                && let Some(name) = entry.file_name().to_str()
                && !profiles.iter().any(|existing| existing == name)
            {
                profiles.push(name.to_owned());
            }
        }
    }
    profiles.sort();
    profiles
}

pub(crate) fn log_line(home: &Path, message: &str) {
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("desktop.log"))
    {
        let _ = writeln!(file, "{} {message}", now_seconds());
    }
}

pub(crate) fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}

pub(crate) fn free_port() -> std::io::Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    Ok(listener.local_addr()?.port())
}

pub(crate) fn wait_health(port: u16, timeout: Duration) -> std::io::Result<()> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_millis(250),
        )
        .is_ok()
        {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Err(std::io::Error::other(format!(
        "dshr serve did not start on port {port} within {timeout:?}"
    )))
}

pub(crate) fn find_binary() -> std::io::Result<PathBuf> {
    if let Some(path) = std::env::var_os("DSHR_BIN") {
        return Ok(PathBuf::from(path));
    }
    if let Ok(current) = std::env::current_exe()
        && let Some(parent) = current.parent()
    {
        let sibling = parent.join(if cfg!(windows) { "dshr.exe" } else { "dshr" });
        if sibling.is_file() {
            return Ok(sibling);
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(if cfg!(windows) { "dshr.exe" } else { "dshr" });
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err(std::io::Error::other(
        "dshr binary not found; build `dshr-cli` or set DSHR_BIN",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn_sleeper() -> Child {
        #[cfg(unix)]
        {
            Command::new("sleep")
                .arg("30")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn sleep")
        }
        #[cfg(windows)]
        {
            Command::new("cmd")
                .args(["/C", "ping", "-n", "31", "127.0.0.1"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn ping")
        }
    }

    #[test]
    fn env_port_zero_chooses_a_concrete_free_port_over_the_saved_one() {
        let port = desktop_port_with(Some("0"), 4317, || Ok(45678)).expect("port");
        assert_eq!(port, 45678);
    }

    #[test]
    fn env_port_zero_uses_the_real_free_port_helper() {
        let port = desktop_port_with(Some("0"), 4317, free_port).expect("port");
        assert_ne!(port, 0);
        TcpListener::bind(("127.0.0.1", port)).expect("chosen port is bindable");
    }

    #[test]
    fn an_explicit_env_port_overrides_the_saved_port_without_probing() {
        let port = desktop_port_with(Some("4317"), 9999, || -> std::io::Result<u16> {
            panic!("must not choose a free port for an explicit env port")
        })
        .expect("port");
        assert_eq!(port, 4317);
    }

    #[test]
    fn the_saved_port_is_used_without_the_env_override() {
        let port = desktop_port_with(None, 9999, || -> std::io::Result<u16> {
            panic!("must not choose a free port for a saved fixed port")
        })
        .expect("port");
        assert_eq!(port, 9999);
    }

    #[test]
    fn saved_zero_and_absent_env_choose_a_free_port() {
        let port = desktop_port_with(None, 0, || Ok(45678)).expect("port");
        assert_eq!(port, 45678);
    }

    #[test]
    fn an_invalid_env_port_is_still_an_error() {
        let error = desktop_port_with(Some("not-a-port"), 4317, || Ok(45678))
            .expect_err("invalid port must fail");
        assert!(error.to_string().contains("invalid digit"), "{error}");
    }

    #[test]
    fn a_failed_health_wait_terminates_and_reaps_the_child() {
        let port = free_port().expect("free port");
        let mut child = spawn_sleeper();
        let pid = child.id();
        let error = wait_health_for_child(&mut child, port, Duration::from_millis(300))
            .expect_err("nothing listens on the chosen port");
        assert!(error.to_string().contains("did not start"), "{error}");
        let status = child
            .try_wait()
            .expect("try_wait after cleanup")
            .unwrap_or_else(|| panic!("child {pid} must be terminated and reaped"));
        assert!(!status.success(), "child {pid} must be killed: {status}");
    }
}
