[Русский](DESKTOP.md) | English

# Desktop

## Current view (08.12.2026)

The desktop shell starts a local `dshr serve` and opens the same Web UI: a DSH-like sidebar, Settings 800×800, Plugins page, composer modes and access chip. The window is 1280×860 (min 720×480); the transport is the same HTTP/SSE, without native APIs in the page.

![desktop](screenshots/ui/dshr-desktop-1280-dark.png)

Build and run:

```sh
trunk build --release --manifest-path crates/web/Cargo.toml  # from crates/web
scripts/package-desktop.sh 0.1.0
open dist/dshr.app
```

`scripts/package-desktop.sh` puts both binaries (`dshr-desktop` and `dshr serve`) into the bundle, so the embedded server serves the current `crates/web/dist`. Full access in the access menu opens after a DSH-style risk gate (checkbox + disabled confirm). The embedded server runs in `workspace-write` by default; the read-only server option disables it.

## Self-contained application (default)

Like the official DSH Desktop, `dshr-desktop` is **self-contained** by default: on launch it starts an embedded `dshr serve` on a loopback port with a fresh bearer token, waits for `/v1/health`, and opens the UI in the system webview. No separate server needs to be started; on exit the server stops.

Settings live in the **Settings** window (tray → **Settings…**, and on first launch it opens by itself if there is neither a token nor a saved provider):

| Where | Sections | Where it is saved |
|---|---|---|
| Desktop window (tray → Settings…) — **one page in the official design system**: provider cards with a state dot, an editor with an API key (mask + reveal), base URL, model and server; see the screenshots below | `<home>/desktop.env` (0600) and `<home>/desktop-server.json` (0600) |
| Application web UI — the Settings screen with a **sidebar of sections** (Connection / Models / Web search / Plugins); opened by the **Open app settings** button in the desktop window, tray → Settings → Open app settings) | **Connection** (state), **Models** (provider catalog, profile, model list, active route), **Web search** (Brave key), **Plugins** (list of Cordis plugins with toggles) | `config.yaml` + `<home>/models.yaml` — via `/v1/config/model`, `/v1/config/providers`, `/v1/config/search`, `/v1/plugins/*` |

The **Save and restart** button validates the fields (URL scheme, `http(s)`), checks `/v1/health` for attach, writes the files and restarts the shell. An empty token field leaves the previously written secret.

Providers and models are no longer passed via `--provider/--model` flags: they are read by `config.yaml` (the `model` section), which the **Models** web UI edits. The environment (`desktop.env`) supplies only credentials.

### Settings styling

The window is built from **official** styles: tokens of `design-platform.css` and `base.css` (radii, fonts) and classes of `ModelsSection.module.css` (`rowCard`/`credentialDot`/`editor`/`field`/`keyInput`) from `@deepseek-ai/dsh-client-ui-theme` and `dsh-client-ui-settings-models` 0.2.2-rc.3, taken from the installed application without modifications. Therefore the cards, spacing, state dots, buttons and key field match the original rather than imitate it.

![Settings](../docs/screenshots/desktop-settings.png)
![Settings, provider editor](../docs/screenshots/desktop-settings-editor.png)

### Sign-in cancel and timeout

Waiting for browser confirmation is limited by `DSHR_DESKTOP_LOGIN_TIMEOUT_SECS` (5–3600, default 600); the **Cancel sign-in** button in Settings sets a flag, and the wait loop ends with the message `sign-in cancelled`. Both paths are covered by tests along with a full round-trip against the platform stub.

### Sign in with DeepSeek

The **Sign in with DeepSeek** button starts the same browser OAuth as the official client (`@deepseek-ai/dsh-deepseek-account` 0.2.2-rc.3):

1. a local callback server at `127.0.0.1:<port>/oauth/callback`, PKCE S256 and a random `state`;
2. `POST https://platform.deepseek.com/auth-api/v0/dsh/auth_init` with five `x-client-*` headers (`bundle-id` empty, `platform: desktop-mac`, `version`, `locale: en_US`, `timezone-offset`) and `login_source: "desktop"`;
3. the system browser opens the returned `authorize_url`, and the user confirms sign-in;
4. the platform redirects to the callback with `code`, the application verifies `state` and makes `POST .../auth_exchange` (`code`, `code_verifier`, `redirect_uri`, `device_id`, `device_model`, `os_version`);
5. the resulting grant is saved as `DSH_DEEPSEEK_TOKEN` in `desktop.env` (0600), after which the shell restarts.

Verified live on 14.12.2026 against a real account: `auth_init` → browser confirmation in Chrome → loopback callback → `auth_exchange` returned a `token`. The resulting `DSH_DEEPSEEK_TOKEN` was checked with a request to `https://api.deepseek.com/anthropic/v1/messages` (HTTP 200, model `deepseek-flash`) and a full `dshr run` with the `deepseek-account` provider (`exit 0`, a model reply was received). The local platform-stub round-trip remains the test `full_sign_in_round_trip_against_a_stub_platform`.

Alternatively, insert an account token or API key manually (keys are obtained at [platform.deepseek.com](https://platform.deepseek.com/api_keys)).

## Attach mode (optional)

If you need to connect to an already running `dshr serve` (your own or a remote one), select "Attach to a running dshr serve" in Settings and specify the URL/token. The application then starts and stops nothing; the provider/account is that server's concern. The file `<home>/desktop-server.json`:

```json
{"mode": "attach", "url": "http://127.0.0.1:4317", "token": "…"}
```

Environment variables override the file: `DSHR_DESKTOP_SERVER_URL`, `DSHR_DESKTOP_TOKEN`. Check without a window: `./target/release/dshr-desktop --check`.

## Forced local mode

`DSHR_DESKTOP_LOCAL=1` or the `--local` flag forces the embedded server, even if an attach URL is recorded in `desktop-server.json` (convenient for CI and debugging).

## Tauri (implemented)

`crates/desktop` is a thin Tauri v2 shell. It does not add a second protocol and does not expose native APIs to the page: it opens the Leptos UI in the system webview (in local mode — on the loopback server it starts). The token is substituted into the URL (`?token=…`) and saved in `localStorage`.

```sh
CARGO_TARGET_DIR=target cargo build --release --manifest-path crates/desktop/Cargo.toml
./target/release/dshr-desktop
# headless-проверка без окна:
./target/release/dshr-desktop --check
```

The crate is outside the workspace (like `crates/web`), so Tauri/WebKit do not end up in Linux CI; on macOS its tests run as a separate CI step.

`DSHR_BIN` sets the path to `dshr`, otherwise the neighboring binary or `PATH` is used; `DSH_HOME` sets the home, `DSHR_DESKTOP_PORT` — a fixed port (0 = random), and the first positional argument is the workspace folder (the server's cwd). The project folder can be chosen in the sidebar (**Workspaces**, `+` or the folder icon in the bottom-right corner; the dialog has both a directory tree (Home expanded, root `/` nearby) and a path field), in the tray (**Open project folder…**), in the Settings window (tray → Settings… → **Project folder** → **Choose…**), or by dragging a folder onto the window: the choice is saved to `<home>/desktop-folder`, the server restarts with that cwd, and new sessions are created in it. Each session remembers its `cwd`; when an old session is opened, tools execute in its folder, not in the current launch folder (see `docs/SERVER.md`).
Closing the window hides it to the tray, while Quit terminates the server.

Single instance: `<home>/desktop.lock` is acquired exclusively for the entire runtime. A second launch prints that the application is already running, passes the folder from argv via `<home>/desktop-pending-folder` and exits; the running shell picks it up and restarts the server. On a restart from the tray, the new process waits for the lock for up to 3 s, so handoff between generations is not lost.

Login-shell environment: a GUI launch on macOS/Linux does not read `~/.zshrc`, and provider keys from there are not visible. The first server start once runs `<login shell> -ilc 'env -0'` (between delimiters, stderr to null, timeout `DSHR_DESKTOP_LOGIN_SHELL_TIMEOUT_MS`, default 10,000 ms, 1–2,147,483,647) and passes the environment to the child `dshr serve`. `PWD`/`OLDPWD`/`SHLVL`/`_`, probe variables and names owned by the shell (`DSHR_*`, `TAURI_*`, `DSH_HOME`) are not overridden; Windows skips the step — the environment there already comes from the registry.

CLI: `<home>/bin/dshr` (and `dshr.cmd` on Windows) is a launcher that runs `dshr` from the bundle with `--home` and the active profile; it works even when the application is closed, and is overwritten on startup, so moving the bundle is picked up. The tray **Install CLI command…** additionally links it into `~/.local/bin/dshr` without overwriting a foreign command.

Shell language: `DSHR_DESKTOP_LANG=ru|en` (by default — the system locale); tray items and shell dialogs are translated. The tray has **About dshr** (version, home, profile, platform) and **Developer tools** (window Tauri devtools).

Tray: Show/Hide, Open in browser, Open terminal, Open config folder, Restart in safe mode / Restart normally, New profile…, Export diagnostics…, Check for updates…, Profile (list `default` + `<home>/profiles/*`, switching via `desktop-profile` and shell restart) and Quit. Window: tray Window → Compatibility/Enhanced/Extended and Material (macOS vibrancy, transparency). Extended — overlay title bar with shifted traffic lights (macOS); on Linux/Windows — a frameless window with a custom titlebar (drag/minimize/maximize/close via Tauri). Settings are stored in `<home>/desktop-window.json`; a change restarts the shell.

Folder: the `<folder>` argument, the saved `<home>/desktop-folder`, or drag-and-drop of a folder onto the window (restarting the server with a new cwd).

Terminal: opens the `<home>/terminal.sh` script with `DSHR_HOME`, the profile and `<home>/bin` in PATH (a private `dshr` shim).

Tray **Network**: Local only / LAN (0.0.0.0, with a token warning) / Set port… (0 = random). Settings — `<home>/desktop-network.json`; a change restarts the shell.

After a successful health check, the profile (not `default`) is written to `<home>/desktop-last-good`; tray **Rollback profile** switches to it and restarts the shell.

Notarization: when `DSHR_CODESIGN_IDENTITY`, `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` (and a certificate) are present, the release signs with Developer ID and does notarytool + staple; otherwise — an ad-hoc signature.

Disable plugins writes `<home>/plugins-disabled` and the server starts with `--safe-mode`; Enable plugins removes the marker.

Safe mode writes the `<home>/desktop-safe-mode` marker and passes `--safe-mode` to the server (skips MCP/Cordis/WASM plugins); "Restart normally" removes the marker.

First launch creates the home, `desktop-profile=default` and README. If the provider is not configured in the environment, the native setup opens on startup (provider, model, API key, base URL for OpenAI-compatible); the settings are written to `<home>/desktop.env` with `0600` permissions and passed to the child `dshr serve`. Tray → Provider setup… changes them and restarts the shell. A startup failure opens a separate recovery window (data URL): Retry, Safe mode, Export diagnostics, Open config folder, Disable/Enable plugins, Quit, profile buttons and per-plugin Cordis buttons (Disable/Enable <name>); the buttons invoke the Tauri command `recovery_action` (a profile switch restarts the shell). `--export-diagnostics` collects `system-info.txt`, `desktop.log`, the output of `dshr doctor` and packs it into `dshr-diagnostics-*.tar.gz`.

Building the `.app` (macOS):

```sh
scripts/package-desktop.sh 0.1.0
# dist/dshr.app — ad-hoc подпись, внутри оба бинаря
./dist/dshr.app/Contents/MacOS/dshr-desktop --check
```

`--check` verifies starting the sidecar server without a window. Updates: "Check for updates…" and a background check of GitHub Releases; "Download update…" downloads the macOS zip, verifies SHA256SUMS, unpacks it to `<home>/updates/<version>` and reveals it in Finder. Tray **Install downloaded update…** (macOS) starts a helper: it waits for the application to exit, replaces the current `.app` and opens the new one. The replacement is user-initiated (a tray button), and there is no notarization.

Owner's decision (08.12.2026): notarization is not required — the product is for personal use, an ad-hoc signature is sufficient. Since round 199 the same is available in Settings → **Updates**: Stable/Beta channel, Check now / Download / Install and status (phase + version + typed error `network|disk|checksum|asset|install|other`). Each step writes `<home>/desktop-update-state.json`, which the server exposes at `/v1/desktop/update` (read-only), and the web UI General shows the "Desktop update" row when the file exists. Before downloading, free space is checked (`df -k`, minimum 250 MiB), so that a full disk is an error `disk` rather than a truncated archive. The recovery window (Retry/Safe mode/Diagnostics/Config/plugins/profiles/Quit) and window modes (compatibility/extended/enhanced + Material) are implemented; the matrix — [PARITY.md](PARITY.en.md), the official `apps/desktop` 0.2.2-rc.3 — there too.

## DMG

`scripts/package-dmg.sh <version>` builds `dist/dshr-<version>.dmg` from the `.app` (Applications link, UDZO); the release workflow adds it after notarization.

## Linux / Windows

Release workflow builds `dshr-<version>-linux-desktop.tar.gz`, `dshr-<version>-windows-desktop.zip` (both binaries) and the NSIS installer `dshr-<version>-setup.exe` — installation, verification and self-building are described in [WINDOWS.md](WINDOWS.en.md). The Linux build requires WebKitGTK (CI installs `libwebkit2gtk-4.1-dev` and appindicator).

## PWA

Web UI serves a PWA manifest and icons; install it as a separate application from the browser:

```sh
dshr serve --port 4317
# открыть http://127.0.0.1:4317, затем «Установить приложение» (Chrome/Edge)
```

What's there:
- `manifest.webmanifest`, `display: standalone`;
- icons 192/512;
- offline mode is not supported: the UI works only while `dshr serve` is running.
