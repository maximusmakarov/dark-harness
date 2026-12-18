[Русский](mcp-cordis-sandbox-2026-12-17.md) | English

# Report t9: sandbox for MCP servers and the Cordis sidecar

Date: 2026-12-17. Verified: stdio MCP servers, the Cordis sidecar and ACP stdio
MCP servers run in the platform sandbox by default; `workspace-write`/`read-only`/
`danger-full-access` and `network: allow|deny` policies; an unavailable backend
and unsupported network are rejected fail-closed; an explicit opt-out prints a
warning. Code: `crates/sandbox`, `crates/mcp`, `crates/cordis`, `crates/acp`,
`crates/cli/src/sandbox_exec`, `crates/cli/src/mcp_setup.rs`,
`crates/cli/src/cordis_setup.rs`, `crates/config`.

## What was added

- `SandboxPolicy` gained `writable_roots` and `readable_roots`; Seatbelt,
  Landlock and AppContainer respect them. `readable_roots` matter only on
  Windows: Unix still reads the whole disk until t10.
- `McpServerSpec.sandbox` (`McpSandbox::Confined(policy)` / `Unconfined`);
  `McpClient::connect` calls the backend, does not spawn on error and prints a
  warning. `danger-full-access`/`Unconfined` is an explicit opt-out with a
  warning; an unavailable backend and `network: allow` on AppContainer fail
  closed.
- `McpServerConfig.sandbox` and `CordisPluginConfig.sandbox`
  (`ProcessSandboxConfig`: `mode`, `network`): default `workspace-write`,
  `network: allow` on macOS/Linux and `deny` on Windows.
- Cordis sidecar: writes to the workspace, temp, `<home>/cordis` (bootstrap,
  `config-forms`, `settings.json`, `compat/`) and `grants.write`; on Windows
  read-only access to `<home>/runtimes`, the `node` directory and the plugin
  package; an MCP server on Windows reads its command directory (or `PATH`) and
  `cwd`.
- ACP applies the same policy by default to stdio servers from the editor; an
  embedding host may pass `Unconfined` explicitly.
- `dshr plugin add` / `plugin npm add` print the selected policy, and an explicit
  warning when the backend is unavailable or on Windows AppContainer.
- The Cordis bootstrap no longer crashes when the plugin loopback HTTP server
  cannot bind under `network: deny` (the error is logged, tools stay alive).

## macOS

- Host: macOS 27.2.1, `/usr/bin/sandbox-exec` is available (the nested profile
  applies).
- `cargo test -p dshr-sandbox --lib`: 13 passed, including
  `seatbelt_profile_includes_extra_writable_roots`,
  `seatbelt_workspace_write_allows_extra_writable_root` and the earlier live
  write/read-only/escape/symlink/temp/read-scope checks.
- `cargo test -p dshr-config -p dshr-mcp --lib`: 39 + 7 passed (default
  `workspace-write`, parsing of `sandbox.mode`/`network`, fail-closed without a
  backend, opt-out and AppContainer warnings).
- `cargo test -p dshr-cli --test cli`: 55 passed. Live:
  `mcp_server_runs_in_the_platform_sandbox` (the MCP server `sh` wrote a marker
  in the workspace and its write to `$HOME` was denied),
  `cordis_sidecar_runs_in_the_platform_sandbox` (the plugin wrote the marker
  `DENIED`, the external write was denied; the sidecar started under Seatbelt),
  `mcp_danger_full_access_prints_an_explicit_warning`,
  `plugin_manager_adds_lists_and_removes_mcp_servers`.
- `cargo test -p dshr-cordis -p dshr-acp -p dshr-mcp`: all green (27 sidecar,
  12 manager, 17 client/lib, ACP protocol, MCP stdio/http/oauth).

## Linux (Lima VM)

- Guest: Ubuntu 24.04, `Linux 7.0.0-44-generic x86_64`, Landlock LSM enabled;
  the `dshr` binary was built from the current tree for
  `x86_64-unknown-linux-gnu` (`cargo zigbuild -p dshr-cli --bin dshr`) and run
  from `/tmp/t9`.
- `dshr doctor --json`: `sandbox: landlock (network: allow|deny)`, `status: ok`.
- MCP: server `/bin/sh -c "echo ran > mcp-ran.txt; echo no > $HOME/t9-mcp-outside.txt; exit 1"`;
  the marker `ran` was created in the workspace, `$HOME/t9-mcp-outside.txt` is
  absent. `MCP server unavailable: MCP protocol: server closed stdout` — the
  server failed closed, the harness continued.
- Cordis: Node 24.21.0 was installed by the runtime pack (`dshr: installed node
  24.21.0 runtime pack at /tmp/t9/home/runtimes/node/24.21.0`); the plugin tried
  to write `/home/maksim.guest/t9-cordis-outside.txt` and the marker
  `cordis-marker.txt`; the marker contains `DENIED`, the external file is absent,
  the tool `cordis__probe__probe` is registered. So the sidecar could write the
  workspace and `<home>/cordis`, but not outside them.

## Windows 11 (QEMU VM)

- Guest: Windows 11 Enterprise Evaluation 10.0.26100 x64, QEMU/TCG; the
  `x86_64-pc-windows-gnu` release binary from the current tree, `--home
  C:\work\t9\home`.
- `dshr doctor --json`: `sandbox: appcontainer (network: deny-only; --network allow is rejected)`, `status: ok`.
- MCP: server `cmd /C "echo ran>mcp-ran.txt & echo no>\"C:\Users\dshr\t9-mcp-outside.txt\" & exit /b 1"`;
  the marker `ran` was created, `C:\Users\dshr\t9-mcp-outside.txt` is absent.
- `sandbox.network: allow` for MCP: the server did not start, no marker; stderr
  shows explicit warnings `network access is not supported by the appcontainer
  backend` and `sandbox profile error: network access is not supported by the
  Windows AppContainer backend` (fail-closed).
- Cordis with the default policy: the sidecar did not start (warning
  `cordis plugin skipped`, `MCP protocol: server closed stdout` / timeout), no
  marker, no external file — there is no silent unconfined launch.
- Cause of the limitation: in this VM AppContainer ran system binaries
  (`cmd /c ver`, `curl --version`, `hostname` — exit 0) but denied execution of
  user-installed/copied `.exe` files, including `node.exe` (Node 22 and 24) and a
  copy of `hostname.exe` in the workspace: `Access is denied` or exit 66. The
  Node runtime pack in `<home>/runtimes` and `node` from PATH do not start
  either. This is a residual boundary of the Windows backend: the Cordis sidecar
  and MCP servers that need a user executable do not start, failing closed with
  a warning; only the explicit `sandbox.mode: danger-full-access` remains (and
  it prints a warning).

## t17 (2026-12-18): AppContainer and Node/Cordis

The cause of the user-`.exe` denial was not the `node.exe` ACL: AppContainer
could not initialize USER32/GDI (`0xC0000142`) because the process had no access
to a window station/desktop; in addition, Node `realpathSync` lstats every
ancestor up to `C:\`. Fixed:

- `vendor/sandboxrs-windows`: each launch creates a private window station +
  desktop pair (DACL: user, SYSTEM, Administrators and the current AppContainer
  SID), passes it through `STARTUPINFO.lpDesktop`, and keeps the handles alive
  for the child's lifetime (closing them before user32 initializes returned
  `0xC0000142`).
- CLI helper: via `icacls` adds non-inheritable
  `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` on ancestor directories of
  granted roots (metadata/traverse only; a fixed SID does not accumulate ACEs).
  This fixes Node's `lstat 'C:\'`/`'C:\work\...'`.
- MCP/plugin_cmd warnings about "user-installed executables may be denied" were
  removed; MCP tests were updated.

Verified live on the Windows 11 24H2 VM (GNU build):

- before: `user32test.exe` and `node.exe` in AppContainer exited
  `-1073741502` (`0xC0000142`); after: `user32test.exe` OK, direct
  `node.exe --version` → `v24.21.0` (also the runtime pack in
  `C:\work\t9\home\runtimes` with a read-only grant); `cmd /c` for workspace
  Node also OK.
- real Cordis `plugin.mjs` with manually equivalent ancestor ACEs:
  `cordis-marker.txt` = `DENIED`, tool `cordis__probe__probe` registered.
- helper with the fixed `icacls` adds the `C:\` ACE `(S,RA)`
  (`icacls C:\ | findstr RESTRICTED`) — confirmed on the VM.
- **Unfinished check:** the full integrated Cordis run with ACEs added only by
  the helper (no manual grants) did not complete because SSH/VM was unstable
  (disconnects and timeouts); this remains the first step once the VM is
  stable. Batch shims (`npx.cmd`, `cmd /c` outside the workspace) were not
  checked separately; on refusal use the explicit `danger-full-access`.

## Residual boundaries

- Reads on macOS/Linux are whole-disk (t10); on Windows AppContainer reads only
  the granted roots.
- `network: allow` on macOS/Linux does not restrict the network; on Windows
  AppContainer is deny-only.
- `workspace-write` allows writes to temp.
- MCP/Cordis are trusted user code (OR-4); the sandbox limits the blast radius
  but is not a boundary for untrusted code.
- HTTP MCP is a remote endpoint with no local process to isolate.
- Windows: Node 24.21.0 and the Cordis sidecar run in AppContainer after the t17
  fixes (see above); the full integrated Cordis run with helper-added ACEs and
  batch shims (`npx.cmd`) still need a repeat check; the boundary is
  `danger-full-access` on refusal. Recorded in `LIMITATIONS.md` §2.3,
  `SECURITY.md`, `MCP.md`, `PLUGINS.md`.
