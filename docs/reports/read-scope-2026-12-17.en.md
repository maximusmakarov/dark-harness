[Русский](read-scope-2026-12-17.md) | English

# Report t10: read-scope for secrets

Date: 2026-12-17. Revises the 2026-12-16 decision to read the whole disk (OR-5).
Verified: `sandbox.read_scope: protected` (the default) closes secret
paths/names while keeping system tools, caches and the workspace available;
`unrestricted` is an explicit opt-out; the policy applies to bash/jobs, MCP,
Cordis and ACP MCP. Code: `crates/sandbox`, `crates/config`,
`crates/cli/src/sandbox_exec`, `crates/cli/src/{run,tui,serve,acp,schedule}_cmd.rs`,
`crates/cli/src/mcp_setup.rs`, `crates/cli/src/cordis_setup.rs`, `crates/cordis`,
`crates/server`.

## What was added

- `SandboxPolicy.read_scope` (`protected`/`unrestricted`), `denied_read_paths`,
  `denied_read_names`; `ReadPolicy` with the built-in secret set (`~/.ssh`,
  `~/.aws`, `~/.gnupg`, `~/.azure`, `~/.kube`, `~/.docker`, `~/.config/gcloud`,
  `~/.config/gh`, `~/.netrc`, `~/.git-credentials`, `~/.npmrc`, `~/.pgpass`,
  `~/.local/share/keyrings`, `~/Library/Keychains`, `~/Library/Cookies`,
  `/etc/shadow`, `/etc/gshadow`, `/etc/sudoers`, `/etc/ssl/private`, host keys
  `/etc/ssh/ssh_host_*_key`, names `.env`, `.env.local`/`.env.production`/…,
  `credentials.json|yaml|yml|toml`, `secrets.*`, `id_rsa`/`id_dsa`/`id_ecdsa`/
  `id_ed25519`, `.ssh`, `.aws` and similar).
- Config `sandbox.read_scope`, `sandbox.deny_read`, `sandbox.allow_read`,
  `sandbox.deny_names`; `SandboxConfig::build_policy`/`apply_to` use it in CLI,
  MCP, Cordis, ACP and server per-session bash.
- macOS: Seatbelt keeps `(allow file-read*)` and adds explicit
  `(deny file-read* (subpath …))` and `(deny file-read* (regex …))` name rules.
- Linux: Landlock allow-list of system roots, caches (`~/.cargo/registry`,
  `~/.rustup`, `~/.cache`, `~/.npm`, …), workspace/temp and granted roots;
  directories with secrets are split into `Whole`/`List`/`File` rules
  (`linux_read_rules`); write rights are separated from read rights.
- Windows: AppContainer allow-list plus, for secrets inside granted roots,
  inheritance is disabled and `Users`/`Authenticated Users` are removed (owner,
  Administrators and SYSTEM keep access); inheritance is restored when the
  process exits. Reason: the AppContainer token includes the
  `Users`/`Authenticated Users` groups, so a deny ACE for the package SID alone
  did not close `.env` in the workspace (verified live).
- The helper accepts `--read-scope`, `--deny-read`, `--deny-name`; unknown values
  fail closed.

## macOS

- `cargo test -p dshr-sandbox --lib`: 19 passed, including
  `protected_read_policy_denies_common_secret_names_and_home_secrets`,
  `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`,
  `seatbelt_protected_read_scope_denies_secrets` (workspace `.env` is closed,
  `main.rs` stays readable, `unrestricted` opens `.env`) and
  `seatbelt_protected_read_scope_denies_extra_path_through_symlink` (deny holds
  through a symlink, `/etc/hosts` stays readable).
- `cargo test -p dshr-config --lib`: 40 passed; `cargo test -p dshr-cli`: 56
  passed, including `config_read_scope_denies_and_allows_secrets` (the
  `sandbox.read_scope` config reaches the bash tool: `DENIED` by default,
  `READ` with `unrestricted`).

## Linux (Lima VM)

- Guest: Ubuntu 24.04, `Linux 7.0.0-44-generic x86_64`, Landlock LSM; binary from
  the current tree (`cargo zigbuild -p dshr-cli --bin dshr`), run from `/tmp/t10`.
- Helper `--read-scope protected` in `/tmp/t10/ws`: `.env`, `credentials.json`,
  `sub/.env` → `DENIED`; `ok.txt`, `sub/keep.txt`, `/etc/hosts` → read.
  `$HOME/.ssh/id_rsa` → `DENIED`; `$HOME/.cache/...` → `READ`.
- Helper `--read-scope unrestricted`: `.env` and `credentials.json` → `READ`.
- `cargo test -p dshr-cli --test cli landlock_protected_read_scope_denies_secrets_and_allows_workspace`
  (live on a Linux host) checks the same scenarios via `--readable outside` and
  `unrestricted`.

## Windows 11 (QEMU VM)

- Guest: Windows 11 Enterprise Evaluation 10.0.26100 x64; release binary
  `x86_64-pc-windows-gnu` from the current tree, `C:\work\t10\ws`.
- `--read-scope protected`: `.env`, `credentials.json`, `sub\.env` → empty output
  (`type` did not read them), `ok.txt` → `ok`; `C:\Users\dshr\.ssh\id_rsa`
  remains unreachable (outside the granted roots).
- `--read-scope unrestricted` in the same workspace after protected: `.env` →
  read (ACL inheritance restored when the helper exited).
- `cargo test -p dshr-cli --test windows_sandbox` contains the live test
  `appcontainer_protected_read_scope_denies_workspace_secrets` (ignored on
  non-Windows, runs on a Windows host).
- Mechanics: `icacls <path> /inheritance:r` + `grant:r` for the user SID,
  `S-1-5-32-544` (Administrators), `S-1-5-18` (SYSTEM); after the process exits —
  `icacls <path> /inheritance:e`. It also confirmed that the AppContainer token
  contains `BUILTIN\Users`/`Authenticated Users`, so a deny ACE for the package
  SID alone is insufficient.

## Residual boundaries

- Linux: new files created after startup in a split directory receive no read
  rule; heavy directories `node_modules`/`target`/`.git`/`.venv`/`vendor` are not
  scanned and stay readable wholesale; caches are readable wholesale; `~/.config`
  is not in the allow-list (use `sandbox.allow_read`).
- Windows: `unrestricted` does not open the whole disk (AppContainer still uses
  its allow-list); secrets under other names are not closed; if the helper aborts,
  a secret's ACL may stay without inheritance (the owner/Administrators/SYSTEM
  keep access).
- Secrets with non-standard names, untrusted text content and key compromise
  remain outside the guarantees — use a VM/container for them.
