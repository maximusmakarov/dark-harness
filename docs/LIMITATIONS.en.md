[Русский](LIMITATIONS.md) | English

> **Updated 2026-12-21 (t10 INT):** the vendor inventory is refreshed to 0.3.0-rc.4
> (74 reference packages; 38 vendored `ui-*` 0.3.0-rc.4; cordis 4.2.1; decisions:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). The 67-package / 0.2.3-alpha.4 numbers below describe
> the state before t10; the current state is `crates/server/assets/vendor/decisions.json`
> and the [t10 report](plans/2026-12-20-parity-integration.en.md).

# Limitations and project boundaries

This document records the applicability limits of `dshr`, technical risks and external dependencies. It complements [PLAN.md](history/PLAN.en.md): almost every limitation has a workaround or an explicitly accepted cost.

---

## 1. Purpose of the document

- Separate harness properties from model properties.
- Record what the project deliberately does not do.
- Provide criteria for revising the plan.

---

## 2. Technical limitations

### 2.1. There is no model in the project

`dshr` is a harness, not a model. Without a provider (DeepSeek API, OpenAI-compatible endpoint) or local inference (llama.cpp/candle/Metal), the system does not answer requests.

**Workaround:** mock/replay for development; for real work — a provider key or a local model.

**Consequence for evaluations:** agent quality depends on the model. A weak model → more steps, worse tool-calling, higher spend. This is not a harness defect, but it affects demos and evals.

### 2.2. Providers and keys

- Real calls require keys and budget; without them tests run on cassettes.
- Two DeepSeek authentication modes are supported: API-key and account token of a compatible client (`x-dsh-auth-token`). The second is tied to a specific product and may expire; CI and release need their own API-key or an OpenAI-compatible gateway.
- Anthropic/Gemini have their own tool-call and reasoning formats; parity with them is ongoing work (R12).

**Workaround:** cassettes, a mock server, contract tests on recorded streams. Keys are read from environment variables and do not end up in cassettes or logs.

### 2.3. The sandbox is the riskiest area

- macOS: `sandbox-exec`/Seatbelt works, but Apple does not document the profile format; changes are possible in new OS versions. **Review procedure (AB-8):** macOS CI with `DSHR_REQUIRE_LIVE=1` runs the `seatbelt_*` suite (write, read-only, escape, symlink, temp, read-scope); after a new major macOS release the profile is re-checked manually, and on incompatibility the backend becomes unavailable and `confine` fails closed — rules must never weaken silently.
- Linux: Landlock requires ABI v3 (Linux 6.2+) for the full set of permissions (`REFER`/`TRUNCATE`); on older kernels or without Landlock the sandbox fails closed rather than degrading silently. Availability is the `landlock_v3_supported` predicate (release ≥ 6.2 and the `landlock` LSM), tested by `landlock_v3_requires_linux_6_2_and_the_landlock_lsm` and `partial_or_missing_enforcement_fails_closed`; on Ubuntu 24.04 (kernel 6.8, ABI v4) `sandbox_denies_truncate_outside_workspace`, `landlock_denies_symlink_escape`, `landlock_read_scope_is_whole_disk`, `sandbox_allows_workspace_write` and `sandbox_blocks_network_syscalls` are green. On Linux 6.10+ (Landlock ABI v5) the helper requests `IOCTL_DEV`: `ioctl` on devices outside the allowed roots (workspace/temp/`/dev/null`) is denied, test `landlock_v5_denies_ioctl_on_device_outside_workspace` (verified on a Linux 7.0.0 VM, Landlock ABI v8); on ABI v3/v4 kernels (`<6.10`) `ioctl` is still unmediated — an accepted boundary for older kernels.
- Windows: process isolation is fundamentally harder; Job Objects do not provide Seatbelt-level file isolation. AppContainer was verified on real Windows 11 24H2 (rounds 342–346): writes outside the workspace — `Access is denied`, read-only forbids writes, network is closed (DNS does not resolve), `--network allow` is rejected fail-closed. **Owner decision (16.12.2026): network stays deny-only.** `--network allow` is rejected before building the AppContainer (exit 125), the shared `ensure_network_supported` check is compiled and tested on every OS (`appcontainer_refuses_network_allow_on_every_host`), Windows CI runs `the_helper_rejects_network_allow`, and `dshr doctor` prints `network: deny-only; --network allow is rejected`. Revisit only with a Windows host testing the `internetClient` capability and a separate decision. **Boundary PL-2 is accepted:** reproducibility via `scripts/bench-windows-sandbox.ps1 -Files 0|2000`, and for real trees `dshr sandbox create`; no persistent helper. Setup — 0.2–0.4 s on an empty workspace, but inherited ACLs grow with the tree (~1.2–1.7 ms/file), so for real repositories use a dedicated workspace: `dshr sandbox create <repo>` (a git clone or copy without `target/`/`node_modules/`), then `cd <path> && dshr serve` — ACLs are granted only on a small tree, and the original repository is untouched. Running directly on a repository with `target/` remains slow (this is a documented boundary). Release archives ship an app-local `vcruntime140.dll`, while local builds still require VC++ 2015-2022. Bash on Windows is one live `cmd` per session (the helper starts it with pass-through stdio), so AppContainer is not rebuilt on every call; commands go through a per-call `.cmd` wrapper, and `start /b` may inherit console handles and append a service line to the pipe — for background work use `jobs` or redirect to a file.
- Guaranteeing "zero escapes" on all OSes is impossible; we can guarantee fail-closed behavior and a test suite.
- **MCP servers and the Cordis sidecar (t9).** stdio MCP servers, the Cordis
  sidecar and ACP stdio servers run in the platform sandbox by default:
  `workspace-write`, `network: allow` on macOS/Linux and `deny` on Windows. The
  policy lives in `mcp.servers[].sandbox` and `plugins.cordis[].sandbox`
  (`read-only`/`workspace-write`/`danger-full-access`, `network: allow|deny`).
  `danger-full-access` is an explicit opt-out with a warning; when the backend is
  unavailable the process does not start (fail-closed, warning, server/plugin
  skipped). The Cordis sidecar may also write `<home>/cordis` (bootstrap,
  `config-forms`, `settings.json`, `compat/`) and `grants.write`; on Windows it
  gets read-only access to `<home>/runtimes`, the `node` directory and the
  plugin package, and an MCP server to its command directory (or `PATH` for a
  bare command) and `cwd`. HTTP MCP is a remote endpoint with no local process.
  **Residual boundaries:** reads follow the t10 policy (`protected` by default);
  `network: allow` on Unix does not restrict the network; Windows AppContainer
  is deny-only, so network-using MCP features and the Cordis loopback host
  bridge/HTTP routes need an explicit `danger-full-access`. On the verified
  Windows 11 24H2 VM t17 fixed launching user-installed Node 24.21.0 (including
  the runtime pack in `<home>/runtimes`): the helper creates a private window
  station + desktop pair for user32/GDI and adds non-inheritable
  `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` on ancestor directories (Node
  `realpath` lstats up to `C:\`). The real Cordis `plugin.mjs` starts with the
  default policy when those ACEs are present (marker `DENIED`, tool
  `cordis__probe__probe`); the full integrated run with helper-added ACEs did
  not complete because the VM was unstable — helper ACEs and Cordis with
  equivalent ACEs were verified. Batch shims (`npx.cmd`, `cmd /c` outside the
  workspace) were not checked separately: on refusal use the explicit
  `danger-full-access` opt-out; writes to temp stay allowed in `workspace-write`.
  Tests:
  `mcp_server_runs_in_the_platform_sandbox`,
  `cordis_sidecar_runs_in_the_platform_sandbox`,
  `mcp_danger_full_access_prints_an_explicit_warning`,
  `confined_fails_closed_without_a_backend`,
  `sidecar_sandbox_is_confined_by_default_with_required_roots`,
  `seatbelt_workspace_write_allows_extra_writable_root`; live report —
  `docs/reports/mcp-cordis-sandbox-2026-12-17.md`.
- **Read policy (t10, revision of the 2026-12-16 decision).**
  `sandbox.read_scope: protected` (the default) denies the built-in secret set:
  `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.azure`, `~/.kube`, `~/.docker`,
  `~/.config/gcloud`, `~/.config/gh`, `~/.netrc`, `~/.git-credentials`,
  `~/.npmrc`, `~/.pgpass`, `~/.local/share/keyrings`, `~/Library/Keychains`,
  `~/Library/Cookies`, `/etc/shadow`, `/etc/gshadow`, `/etc/sudoers`,
  `/etc/ssl/private`, host keys `/etc/ssh/ssh_host_*_key`, and the names `.env`,
  `.env.local`/`.env.production`/…, `credentials.json|yaml|yml|toml`,
  `secrets.*`, `id_rsa`/`id_dsa`/`id_ecdsa`/`id_ed25519`, `.ssh`, `.aws` and
  similar in any readable directory. `sandbox.deny_read` and
  `sandbox.deny_names` extend the set; `sandbox.allow_read` adds readable roots.
  `sandbox.read_scope: unrestricted` is an explicit opt-out (on macOS/Linux it
  restores whole-disk reads; on Windows it only disables the extra secret deny
  ACLs, AppContainer still reads the granted roots).
  **How it works:** the macOS Seatbelt profile keeps `(allow file-read*)` and
  adds explicit `deny` rules for secret paths and regexes for names; Linux
  Landlock uses an allow-list of system roots, caches (`~/.cargo/registry`,
  `~/.rustup`, `~/.cache`, `~/.npm`, …), the workspace/temp and granted roots;
  a directory containing a secret is split into allowed subtrees (files get
  individual rules, secrets get none); Windows AppContainer gets deny ACLs for
  secrets found inside the granted roots. System tools and caches stay
  available.
  **Residual boundaries:** on Linux a new file created after startup inside a
  split directory (one where a secret was found) gets no read rule and is not
  readable inside the sandbox (writes and host reads still work); heavy
  directories (`node_modules`, `target`, `.git`, `.venv`, `vendor`, …) are not
  scanned and stay readable wholesale (a denied name inside them is not
  blocked); caches are readable wholesale; on Linux `~/.config` is not in the
  allow-list (use `sandbox.allow_read`); on Windows `unrestricted` does not
  open the whole disk; on Windows a secret created while the helper runs is
  not hardened (the secret set is snapshotted before start; until the helper
  exits the new file inherits the workspace ACE — accepted A-3 boundary, test
  `acl_secret_created_during_run_is_not_hardened_boundary`), and the fixed
  `S-1-15-2-2` ancestor ACE is never removed; ACL state left by a kill/crash
  is restored by `dshr sandbox repair` (or the next helper), there is no
  background watcher: the secret stays closed (hardened) until repair and
  per-run ACEs may linger; secrets under other names and untrusted text still
  call for a VM/container. `workspace-write` still allows temp writes (do not
  point
  `TMPDIR` at home or root). Tests:
  `protected_read_policy_denies_common_secret_names_and_home_secrets`,
  `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`,
  `seatbelt_protected_read_scope_denies_secrets`,
  `seatbelt_protected_read_scope_denies_extra_path_through_symlink`,
  `landlock_protected_read_scope_denies_secrets_and_allows_workspace`,
  `appcontainer_protected_read_scope_denies_workspace_secrets`,
  `config_read_scope_denies_and_allows_secrets`; live report —
  `docs/reports/read-scope-2026-12-17.md`.

**Workaround:** macOS Seatbelt, Linux Landlock + seccomp and Windows AppContainer are enabled by default; Windows fails closed when AppContainer is unavailable. Fallback — a container/VM provider. The guarantee level is documented per OS.

### 2.4. Cordis compatibility: what works and what does not

Compatibility with npm/Cordis plugins is implemented per [ADR-013](adr/013-cordis-compat.en.md); status as of 2026-12-18 after compat-hardening (t2–t13) and full-parity-hardening (t2–t18), the free-standing matrix — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md), the full register of gaps and accepted boundaries — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md), the final report — [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).

- **Host half.** Real `cordis` + npm packages in a sidecar process; runtime pack: `dshr runtime install` (pinned sha256, optional Ed25519 signature, tar.gz/zip) and auto-download of Node 24.21.0 in `ensure_node` for macOS/Linux/Windows (`DSHR_NODE` overrides the binary, `DSHR_RUNTIME_AUTO=0` keeps the system `node`/PATH); hot reload (watcher + `/v1/plugins/reload`); capability grants.
- **Installation.** Own pnpm-compatible `dshr-npm` resolver: registry packument, semver ranges, dist-tags, transitive `dependencies` (`peerDependencies` best-effort), npm aliases `alias@npm:target@range`; `workspace:*` in a local monorepo resolves to a sibling package, while `workspace:`/`link:`/`file:`/`portal:` in published registry dependencies are rewritten to the registry with a WARN; `file:`/`link:`/`portal:`/local `.tgz` and git specs (`git+https/ssh/file`, `github:`, `#ref`, `#semver:`, a subdirectory) are installed by the own engine, including transitive git dependencies (commit cache `<home>/npm/git`); content-addressed store `<home>/npm/cas`, integrity (sha512/sha1), `dshr-npm-lock.json` with the source and reuse, cache and `--offline` (lock+store+git cache). The legacy `npm` fallback remains only for `http(s)://…tgz` and a root `workspace:`.
- **Lifecycle and native addons.** Every path sets `npm_config_ignore_scripts=1` by default; the policy lives in `<home>/cordis/build-policy.json` (`allowBuilds` true/false/undecided), with `pending-builds`/`approve-builds`/`--approved-build`/`--allow-lifecycle-scripts`; scripts run only after explicit approval. `.node`/N-API is blocked by default (`--no-addons`, `ERR_DLOPEN_DISABLED`), opt-in via `plugins.cordis[].allow_native_addons: true`/`--allow-native-addons`/`DSHR_ALLOW_NATIVE_ADDONS=1` with a risk warning.
- **Host `ctx` and services.** `ctx.tool`/`ctx.log`, capability bus `fs` with confinement and grants; `ctx.get(...)`: `sessions`/`sessionProjections` (thread lineage, `turnOutline`, `sessionStats`/`tokenUsage`, live `session-events`), `settings` (layers defaults→base→profile→user, revision, provenance, `replace`/`mutate`/`watch`, legacy `settings.yaml`), `commands`, `skills` (`signal` + `invalidate()`), `agents`, `subagents` (registry), `pluginManager` (BundleInfo-compatible `list`/`listBundles`, `approvedBuilds`), `webServer` (exact/prefix/fallback/upgrade, auth per ADR-052), `configForms` (server store, frame relay, shared lock/revision), `sandboxPolicy`/`spillStore` (equivalents), `configEditor` (mutating profile engine: `entries`/`configuration`/`edit`/`editRow`/`insert`/`remove`, `watch`/`revision`, schemas/layers/migrations, revision fence and lock; document `<home>/cordis/profile.json` v2), `llm.stream`, `conversation` (read-only), `jobs`, `workspaceRegistry`, `agentPresets`/`agentDefaultModel`/`pluginPackages`, `sessionPersistence`/`sessionQuery` (read-only), `loader`/`profileContext` (stubs). `credentials`/`approval` are fail-closed, `exec`/`net` refuse, client-only `attachments`/`inputTriggers`/`directoryPicker`/`connection` are explicitly unsupported (reason in `ctx.dshr.unsupportedServices`). Host packages `dsh-tools`/`dsh-llm`/`dsh-error`/`dsh-brand`/`dsh-skill` are shimmed; the inventory of the rest is in [PLUGINS.md](PLUGINS.en.md).
- **Client half.** 38 official ui packages are vendored (React 19.3.1): 14 core packages (`ui-primitives`, `ui-theme`, `ui-slots`, `ui-renderer`, `ui-layout`, `ui-sidebar`, `ui-workspace`, `ui-conversation`, `ui-chat`, `ui-context-menu`, `ui-shortcuts`, `ui-responsive`, `ui-session`, `ui-react`) and all 24 feature `ui-*` packages (version `0.2.3-alpha.4`, provenance in `crates/server/assets/vendor/decisions.json`); the `dsh.client.runtime`/`host_modules` contract version 1.2 (`/v1/health.client_contract`, checksum, 8 MiB limit); shell-context v1; the 122-slot catalog and `SlotCore` rules; owner-renderer, ownerProps callback bridge, store seats, `hoc` anchors; conformance n=11. The official shell is the stock shell on `/` and in desktop (t4, 2026-12-17: layout/sidebar/workspace/conversation/chat plus dshr Settings/Plugins/Market panels; plugin frames and slots in its SlotCore since t16, 2026-12-17); Leptos is the `/legacy` fallback; `/next` and `/conversation-probe?demo=shell` are alias/probe routes, the remaining 29 reference packages are owner decisions (28 equivalent-in-shell, 1 external boundary AB-2), builtin capture is implemented (t3, 2026-12-17), an automatic golden diff is an accepted boundary.
- **Thread model and projections.** `SessionHeader` carries `parent_session`/`origin`/`delegation_depth` (fork, subagent, `side`/`rewind`); the server snapshot exposes `turn_outline` (preview ≤50/120), the redacted event log (`seq`/`type`/`at`/`turn_id`/ordinal/preview), `last_seq`, lineage; the sidecar exposes `thread {parentSession, rootSession, origin, delegationDepth, children}`, `sessions.eventLog`/`events`/`readEvents`/`thread` and `sessionProjections` with an arbitrary unit registry (`register`/`stateOf`/`readerFor`/`dispose`), a persisted cache `<home>/cordis/projection-cache.json` (`checkpoint`/`restore`/`hydrate`, `sessionProjectionCache` service) and synchronous `onChanged`/`onEventChanged` at event time. RPC: `session.events`/`thread`/`fork`/`rewind`. Full prompts/messages/tool results never leave the server.
- **Plugin market.** Format-1 indexes over http(s) (http only with `allow_insecure_market_indexes`) and `git+https`/`git+ssh`/`git+file` (ref/path, 5-minute cache, environment and credential scrubbing); preview + mandatory `confirm: true`; category/label filters, sorting (`index`/`relevance`/`published`/`sortKeys`), pagination, version selection and `engines.dsh` checks; official bundles/recommendations (30 entries; re-verified on 2026-12-18 against 0.3.0-rc.1: only `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` installs, the rest are marked `compatible: false` with a reason, `missing` and `owner`). No official DeepSeek index exists; by default the public DSH.SO index `https://cdn.dsh.so/market/index.json` is connected (third-party; remove/replace via `plugins.market_indexes`); reviews live in `<home>/plugin-reviews.json` and are aggregated with peer-to-peer feeds (`plugins.review_federation`, no central service).

| Works | Does not work or works differently |
|---|---|
| Host half: real `cordis` + npm packages in the sidecar; runtime pack and hot reload | The full DSH host-service set is not reproduced: per-agent skill providers are not bridged, `credentials`/`approval` are fail-closed, `worker_threads`/`cluster`/`process.binding` are unavailable; each sidecar owns only its own module's profile rows, the settings layer is above the profile layer, `profile.json` is the JSON equivalent of `cordis.patch.yml` without JS expressions |
| npm installation: own pnpm-compatible resolver, CAS, lock, npm aliases, `workspace:` (local and rewrite), `file:`/`link:`/`.tgz`, git and transitive git dependencies, `--offline` | The legacy `npm` fallback serves only `http(s)://…tgz` and a root `workspace:`; git submodules are not fetched; `pnpm-lock.yaml`/pnpm `allowBuilds` YAML are not used (proprietary `dshr-npm-lock.json`/`build-policy.json`); `devDependencies` are not installed; the upstream pnpm manager (bundle patches/registry plans/version exemptions) is not ported (CLI equivalent) |
| Lifecycle: `build-policy.json`, `pending-builds`/`approve-builds`, `npm_config_ignore_scripts=1` | `--allow-lifecycle-scripts` is a global one-shot; pnpm `allowBuilds` YAML is not used (JSON equivalent) |
| HMR and a fast plugin edit loop (watcher + `/v1/plugins/reload`) | Native addons (`.node`, N-API) are blocked by default (`--no-addons`); opt-in `allow_native_addons`/`DSHR_ALLOW_NATIVE_ADDONS=1` carries the user's privilege risk |
| Host `ctx`: `ctx.tool`, `ctx.log`, capability bus `fs`; settings/sessions/projections/webServer/configForms/sandboxPolicy/spillStore/skills/commands services, etc. | There is no complete `@dshr/cordis-compat@1` (services `tools`/`llm`/`settings`/`commands`/… as a separate package); `exec`/`net` are disabled; client-only services are not provided |
| Client half: 38 official ui packages (14 core + 24 feature), React 19.3.1, contract 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11 | 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 AB-2); the official React shell is the stock shell on `/` and in desktop (t4) with plugin frames/slots (t16), chain election, nested children/anchors and builtin capture (t18); Leptos is the `/legacy` fallback; a chain slot with plugin candidates does not use a stock fallback when every candidate declines; there is no automatic golden diff; each iframe has an isolated JS realm (no shared React context) |
| Thread/projections: lineage, `turnOutline`, projection-unit registry, persisted cache, `session.events`/`thread`/`fork`/`rewind`, synchronous `onChanged`, live `session-events`, read-only persistence/query | Session content in the sidecar is limited to redacted previews/metadata (full prompts/messages/tool results deliberately do not leave the server) |
| Plugin market: format-1 indexes (http(s)+git), preview/confirm, filters/sorting/versions, official bundles (honest compatibility), federated reviews | There is no official DSH index; there is no central reviews service (only peer-to-peer feeds); of 30 official entries only one is compatible (the rest are unsupported host services/session writes/bundle-patch/native runtimes; reasons, `missing` and owners are in the catalog and the t13 report) |
| Tools and commands of any tier in the shared registry | Behavioral parity of prompts/heuristics is not promised |

**Consequence:** most "tool" plugins of DSH port as-is, React UI plugins work via the official vendored packages/slots, host routes and services are implemented to the extent of the conformance set and the documented equivalents; complex UI plugins outside the vendored core and plugins with native dependencies require adaptation/explicit opt-in.

**Workaround:** WASM/sidecar/MCP for what does not port; native dependencies — via the sidecar with explicit `allow_native_addons`; for untrusted content — a VM/container.

**Cost:** runtime pack (tens of MB on demand), Cordis/Node API drift, tracking CVEs of the engine.

### 2.5. Web/Desktop UI — a large separate scope

TUI and headless cover most developer scenarios. A full Web UI (chat, diff, approvals, settings, reconnect) is a frontend project of comparable effort; Desktop (Tauri) adds packaging and auto-update.

**Workaround:** Web UI — after T1; a minimal set of screens; no pixel-perfect parity.

### 2.6. Behavioral parity is not guaranteed

Prompts, compaction heuristics, tool wording, section order — product work. DSH prompts are not copied; therefore behavior will differ.

**Workaround:** our own evals (a set of tasks + success metrics), iterative tuning.

### 2.7. DSH changes fast

The contract reference is 0.2.3-alpha.4 (`da0d984`); the PARITY matrix is deliberately frozen at 0.2.2-rc.3 (`39163dd`) for reproducible comparison; the architecture and API may change. Chasing every release is impractical.

**Workaround:** the reference is pinned, mapping is by capability rather than by package names; the reference is updated once a quarter.

### 2.8. UI verification

The API and TUI are verified automatically; the visual quality of the Web/Desktop interface requires manual review and feedback. Browser e2e on headless Chrome/CDP covers scenarios but does not assess usability.

### 2.9. Desktop updates (Windows/Linux)

The background GitHub Releases check only notifies; download, install and restart
are separate user actions in the tray or Settings, with no automatic file
replacement. The full asset is downloaded again (no delta), `SHA256SUMS` is
mandatory; `SHA256SUMS.sig` is checked against `SHA256SUMS.pub`, and
`DSHR_UPDATE_PUBLIC_KEY` enables strict mode with a pinned key. Unsigned builds
are allowed by owner decision; without a pinned key, the signature from the same
release is a consistency check, not authenticity.
**Windows:** after the application exits, the helper runs the per-user NSIS
`dshr-<version>-setup.exe /S` and opens `%LOCALAPPDATA%\dshr\dshr-desktop.exe`; an
installer failure after the application exits is no longer reflected in the
status, and a portable build is updated by installing into `%LOCALAPPDATA%` rather
than replacing the old files. **Linux:** a system installation opens the `.deb`
via `xdg-open` (the user confirms installation in the package manager); a
portable directory replaces `dshr-desktop`/`dshr` next to the current binary and
requires write permission; there is no desktop package for `aarch64`, only the
`amd64` `.deb` and the generic tar are published. Errors from the helper after
the application exits (a locked file, installer refusal, a missing `.deb` handler)
are not recorded in `desktop-update-state.json`; the status shows the last known
state until the application is started again. Verification —
`cargo test --manifest-path crates/desktop/Cargo.toml`, report
`docs/reports/desktop-updater-2026-12-17.md`.

---

## 3. Organizational constraints

### 3.1. Iterative delivery

The project moves in stages M0–M7; each stage ends with a demo and verification of exit criteria. Large changes are not merged without review.

### 3.2. Estimates are approximate

Until M1 is complete, the margin is ±50 %: the real complexity of SSE parsing, model behavior, and the sandbox is unknown. After M1 — ±25 %.

### 3.3. Bus factor

The project is run by a small team. Risk reduction: ADRs, documentation, CI, reproducible tests, no "magic" in the code.

### 3.4. Review and responsibility

- Dangerous areas (sandbox, approvals, secrets, network) require separate review.
- Publication, releases and legal decisions are made by the project owner.

---

## 4. Economics

| Item | Estimate | Comment |
|---|---|---|
| API tokens for development | $200–$2000 for M0–M4 | Mock-first lowers it to the lower bound |
| API tokens for operation | depends on the model and tasks | Usually the main expense item |
| CI | $0–$50/month | macOS runners are more expensive; nightly runs |
| Time | 4–6 months to T1 | At 60–75 % utilization |

The cost of agent runs can be significant (tens of thousands of tokens per task). The harness must show spend and limits — this is part of T1.

---

## 5. Environment constraints

- macOS (Apple Silicon) is the main development platform; Linux/Windows are verified in CI.
- Availability of Docker/Podman for a fallback sandbox is not guaranteed.
- headless Chrome may be absent — browser e2e (`scripts/web-e2e.py`, `scripts/plugin-smoke.py`) is then skipped.
- Local inference (llama.cpp/Metal) is possible but not guaranteed in performance or quality.

---

## 6. Legal and brand constraints

- DSH is distributed under MIT: ideas, architecture and compatible interfaces — allowed; copying code — only with the notice preserved. DSH code is not copied into the project.
- The name "DeepSeek Harness", logos and text are not used in the public product; the working name `dshr` is subject to replacement.
- DSH prompts are not copied; our own are used.
- Project license: MIT/Apache-2.0 dual — compatible with dependencies and convenient for embedding.

---

## 7. Out of scope

| Area | Reason | Alternative |
|---|---|---|
| Full DSH equivalent in one release | Scope — person-months | Phased plan and working increments |
| Copying DSH plugins and prompts | Prompts and UI are not copied; host plugins are run through the Cordis runtime rather than ported | Own ABI + runtime pack, own prompts |
| Security guarantee on all OSes | Different isolation mechanisms | Fail-closed + tests + documented guarantees |
| Model improvement | Not part of the harness | Model selection, prompt, tools |
| All DSH features at once | Scope creep | Tiers T1 → T2 → T3 |

---

## 8. Prerequisites for continuing

1. **Tier:** T1 (recommended), T2 or a research prototype.
2. **Model access:** DeepSeek key (or compatible endpoint) or mock/replay until M4.
3. **Project name:** `dshr` as working name or a replacement before publication.
4. **Surface priority:** TUI, headless, Web.
5. **Review of dangerous areas:** approvals, sandbox, secret handling.

---

## 9. Stop criteria

The project is worth reconsidering if:
- after M2 the agent does not perform the typical scenario "read → edit → run tests" without manual edits;
- the sandbox cannot be made fail-closed on macOS within 10 person-days;
- operating cost (tokens) exceeds the value compared with ready-made DSH;
- supporting DSH compatibility requires more resources than the own ecosystem.

---

## 10. Summary

The project is feasible. Main limitations: (a) scope — months, not days; (b) external model and keys; (c) cross-platform sandbox; (d) partial compatibility of the plugin ecosystem: host — yes (services and the config/thread model are implemented as equivalents by t5/t6 with recorded boundaries, including the mutating `configEditor`), client — via 38 official vendored ui packages (14 core + 24 feature), React 19.3.1 and the slot bridge; C-full is closed at the scope of local owner-scope parity (contract 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11), the remaining 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 external boundary AB-2), `/` and desktop serve the official React shell (t4) with Leptos as the `/legacy` fallback; the pnpm manager and per-agent skills are not ported; the plugin market supports format-1 indexes (http(s)+git), preview/confirmation and official bundles with honest compatibility; npm installation uses the own resolver with CAS/lock, npm aliases and the lifecycle policy, native addons require explicit opt-in. B8 is closed by the native acceptance run on Windows Server 2019 x64 (VMware, non-elevated; [report](reports/b8-native-2026-12-19.en.md)); Windows Authenticode is not planned (SignPath Foundation declined the application on 2026-12-16; owner decision 2026-12-17 — personal use, unsigned), Apple Developer ID/notarization are not planned (personal use, ad-hoc). The full register is [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md); the free-standing matrix is [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md); the final report is [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).

At tier T1 and mock-first development, the first working result is achieved in 4–6 months of iterations; each stage delivers standalone value.
