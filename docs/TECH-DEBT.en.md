English | [Русский](TECH-DEBT.md)

> **Updated 2026-12-21 (t10 INT):** the vendor inventory is refreshed to 0.3.0-rc.4
> (74 reference packages; 38 vendored `ui-*` 0.3.0-rc.4; cordis 4.2.1; decisions:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). The 67-package / 0.2.3-alpha.4 numbers below describe
> the state before t10; the current state is `crates/server/assets/vendor/decisions.json`
> and the [t10 report](plans/2026-12-20-parity-integration.en.md).

# Tech debt register

Updated as items close; priorities by impact on security and the main scenarios.

Only current debts and accepted boundaries live here. Closed records, the
2026-12-10 historical audit and the old desktop checklist were moved to
[history/TECH-DEBT-ARCHIVE.en.md](history/TECH-DEBT-ARCHIVE.en.md) and are not
the current status. The current summary is [STATUS.en.md](STATUS.en.md). A row
is closed only when it has evidence (test, gate, receipt) or an explicit owner
decision.

## Accepted boundaries (C-full + compat-hardening, 2026-12-16)

C-full was accepted by the owner on 2026-12-13 at the scope of local owner-scope
parity; no separate track is opened. On 2026-12-16 track t8 closed CF-1…CF-6 and
confirmed the boundaries; t5/t6/t7/t9 closed host services/config/thread, the
resolver/lifecycle/native addons and platforms/signing.

- **Native OS folder picker** — P3/optional backlog. Only on product demand:
  Tauri 2, macOS/Windows/Linux matrix, fallback to the server directory browser,
  security review. If the demand appears — a separate UX task, not a return of
  C-full.
- **C-full (design-system, SlotMap, React context)** — closed at the scope of
  local owner-scope parity: 38 official ui packages (14 core + 24 feature), React
  19.3.1, contract 1.2, shell-context v1, owner-renderer/callback/store-seats/`hoc`,
  conformance n=11. Accepted boundaries: the remaining 29 reference packages carry
  owner decisions (`crates/server/assets/vendor/decisions.json`: 28
  equivalent-in-shell, 1 external boundary AB-2), `/` and desktop serve the official React shell (t4), Leptos is the
  `/legacy` fallback, builtin capture is implemented (t3, 2026-12-17), there is no
  automatic golden diff (manual checklist in UI-PARITY-MATRIX §3).
- **Config/thread parity** — implemented as equivalents by t5/t6 (see the table
  below); t5 closed `configEditor`: mutating operations, layers, revisions,
  revision fence, cross-process lock, profile-document migration and fail-closed
  schema validation (DSH profile-patch rows and migrations are the
  `<home>/cordis/profile.json` v2 equivalent, one module per sidecar).
  t6 closed the projection part: an arbitrary unit registry, persisted cache
  `<home>/cordis/projection-cache.json`, redacted event-log/thread RPC
  (`session.events`/`thread`/`fork`/`rewind`, side/rewind origins, stable
  TurnIds) and synchronous `onChanged`/`onEventChanged`.
- **Upstream pnpm manager** — not ported: install/remove/enable go through the CLI
  equivalent (`dshr plugin npm ...`), bundle patches, registry plans, pnpm-lock and
  version exemptions are not reproduced; `allowBuilds`/`pendingBuilds` use the own
  JSON policy (`build-policy.json`, t7). The package resolver is pnpm-compatible to
  the t8 extent: registry/aliases, `workspace:` (a local monorepo and a rewrite for
  the registry), `file:`/`link:`/`portal:`/`.tgz`, git specs and transitive git
  dependencies, lock/offline.
- **Pixel parity** — non-blocking; a non-blank 1280/mobile gate exists, reference
  comparison is a manual review.
- **Platforms:** Windows — network deny-only (owner decision 2026-12-16),
  AppContainer fail-closed, large trees via `dshr sandbox create`; Linux — Landlock
  ABI v3 is mandatory, on ABI v5+ `ioctl` is mediated; read scope is
  `protected` by default (t10), `unrestricted` is an explicit opt-out; the Windows desktop window is checked by a GUI smoke
  (`scripts/windows-gui-smoke.ps1`, CI job `windows-gui`), tray/visuals are a manual checklist.
- **Signing:** Windows Authenticode and Apple Developer ID/notarization are not
  planned (owner decisions 2026-12-17; SignPath Foundation declined on 2026-12-16,
  personal use), artifacts stay unsigned/ad-hoc; pipelines and dry-runs stay optional (B1/B2 removed).
- **Misc:** market reviews are local + peer-to-peer federation
  (`plugins.review_federation`, no central service);
  `dsh.client.external` is unsupported by design; MCP/Cordis sidecar run in the
  platform sandbox by default (t9, residual boundaries — AB-6); WASM has no key revocation/CT log
  (AB-5); user-facing server error texts are localized ru/en by `ui.language`
  (t7; `message`/`message_key`/`code`, the English `error` and `--json` kept); the plugin-frame locale
  follows `ui.language` (t12, fallback en) and so do native windows/tray (t12);
  `DshrError`/`--json` are English by design.

## Open

There are no open code rows: compat-hardening (t2–t13) and
full-parity-hardening (t2–t18) are closed (code, tests, gates); full verification
t14 and documentation t15 are complete — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.en.md),
final report [reports/full-parity-final-2026-12-18.en.md](reports/full-parity-final-2026-12-18.en.md).
The B8 external remainder is closed by the native acceptance run on Windows
Server 2019 x64 (VMware, non-elevated; [report](reports/b8-native-2026-12-19.en.md)).
B1/B2 were removed by owner decisions, B3/B4/B7 are closed. `web_fetch` distillation is a gated hypothesis, moved to
Deferred; the external review of 2026-12-10 is closed (rounds 336–338), the Windows
family — 342–346, Linux F15 — 347, W5 — 349.

## C-full — owner decision (ADR-041/042), t8 closure (2026-12-16), t15 refresh (2026-12-18)

C-full was accepted by the owner on 2026-12-13 at the scope of local owner-scope
parity. Track t8 (2026-12-16) closed CF-1…CF-6; track t2 (2026-12-17) vendored all 24
feature packages: 38 official ui packages (14 core + 24 feature) are vendored, the
list of 67 reference packages and the remaining 29 decisions
(`crates/server/assets/vendor/reference-ui-packages.txt`, `decisions.json`) are
checked by `scripts/check-vendor-inventory.py`; React 19.3.1; contract `1.2`
(`/v1/health.client_contract`); shell-context v1; the 122-slot SlotMap +
owner-renderer/callback/store-seats/`hoc`; the official shell on `/` and in desktop (t4) with plugin frames/slots (t16); `plugin-smoke` 177/177, web-e2e 142/142, conformance n=11. The
specification and acceptance — [C-FULL-SPEC](C-FULL-SPEC.en.md),
[C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.en.md), [ADR-040](adr/040-react-client-half.en.md),
[ADR-042](adr/042-c-full-phase.en.md).

| Area | State (2026-12-18) | Boundaries / remaining |
|---|---|---|
| Design-system `@deepseek-ai/dsh-client-ui-*` | 38 official ui packages (14 core + 24 feature) + cordis/zod vendored; `vendor-ui-smoke` checks every entry, `plugin-smoke` the live core surface; `THIRD_PARTY_NOTICES.md` covers all; provenance in `decisions.json` | 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 external boundary AB-2); feature packages are mounted in the official shell (t4, plugin slots t16/t18) |
| React context and shell state | shell-context v1 (`ctx.get('shellContext')`, `useShellContext`, `host-state` alias; the shell is the single owner) | No shared React context between iframes (each has its own JS realm) |
| SlotMap / owner-renderer / mounted model | 122-slot catalog, `SlotCore` rules, chain owner-renderer, ownerProps callback bridge, store seats, `hoc` anchors, full chat view; builtin capture t3: built-in SlotMap entries of the frame and capture via `entries()`, probe tests for shadowing/builtin capture/mounted model; live SSE sessions | the shell renders two core chat nodes while the cell is not shadowed; the mounted model is an event-driven adapter, not the full DSH SlotMap |
| `dsh.client.runtime`/`host_modules` contracts | Version 1.2 in `/v1/health.client_contract`; checksum/8 MiB limit in discovery/`X-DSHR-Runtime-Sha256`; both branches active; `external` rejected | No separate JS-runtime signature (package+checksum) |
| Official shell | `/` and desktop (t4): official layout/sidebar/workspace/conversation/chat plus dshr Settings/Plugins/Market panels; plugin frames/slots, ownerProps/store/callback bridge in the official SlotCore (t16), chain election, nested children/anchors and builtin capture (t18) | Leptos is the `/legacy` fallback; `/next` and `/conversation-probe` are alias/probe routes; a chain slot with plugin candidates does not use a stock fallback when every candidate declines; `panel`/dshr slots without an official region do not render |
| Visual parity | Non-blank 1280/mobile gate + manual checklist in UI-PARITY-MATRIX §3 | No automatic golden diff (owner decision) |
| Host services/config engine | t5 equivalents: `sandboxPolicy`, `spillStore`, `dsh-skill`; `configEditor` with mutating `edit`/`editRow`/`insert`/`remove` + `watch`/`revision`, full schema validation, layers defaults → base → profile (`<home>/cordis/profile.json`, v2) → user, revision fence and a cross-process lock; v1/`entries`/`rows` → v2 migration at boot; settings schema validation/layers/revision/provenance (including the `profile` layer), `replace`/`mutate`/`watch`; client-only services explicitly unsupported; `pluginManager` BundleInfo-compatible | The pnpm manager (bundle patches/registry plans/version exemptions), per-agent skills are not ported; a sidecar owns rows of its own module (a foreign-module row cannot start), the user settings layer is higher than the profile layer and shadows an edit; `credentials`/`approval` are fail-closed |
| Thread model / `sessionProjections` | t6: lineage, `turn_outline` (preview ≤50/120), projection-unit registry (`register`/`stateOf`/`readerFor`/`dispose`), persisted cache, `checkpoint`/`restore`/`hydrate`, redacted event-log/thread RPC (`session.events`/`thread`/`fork`/`rewind`, side/rewind origins, stable TurnIds), synchronous `onChanged`/`onEventChanged`, live `session-events` | Full prompts/messages/tool results never leave the server (bounded previews/metadata only); the sidecar receives the redacted journal |
| npm installation / lifecycle / native addons | Own pnpm-compatible resolver: CAS/lock/`--offline` (lock+store+git cache), npm aliases, `workspace:` in a local monorepo (and a rewrite for the registry), `file:`/`link:`/`portal:`/a local `.tgz`, git specs and transitive git dependencies (commit cache, `#semver:`, subdirectory); `build-policy.json` (`allowBuilds`/`pendingBuilds`/`approvedBuilds`); native addons `--no-addons` + opt-in | The legacy `npm` fallback serves only `http(s)://…tgz` and a root `workspace:`; git submodules are not fetched; proprietary `dshr-npm-lock.json`/`build-policy.json` replace `pnpm-lock.yaml`/pnpm `allowBuilds` YAML; `link:`/`portal:`/workspace are materialized as hard-link copies, not symlinks; the upstream pnpm manager (bundle patches/registry plans/version exemptions) is not ported |
| Plugin market | Format-1 indexes (http(s)+git+https/git+ssh/git+file), preview/confirm, filters/sorting/versions/`engines.dsh`; official bundles (30 entries, 1 compatible; re-verified 2026-12-18) | There is no official DSH index; reviews are local + peer-to-peer federation; the other official entries are `compatible:false` with a reason, `missing` and `owner` (t13) |

External blockers and full evidence per row are in
[COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md); rows PK/HS/CE/TM/QS/UX/GT/DOC are
closed by tracks t2–t14 and marked there.

## Deferred / Won't fix / accepted trade-offs

| Priority | Debt | Comment |
|---|---|---|
| Hypothesis (gated) | `web_fetch`: distillation — measure first, not code | A large response is cut by `output_limit_chars` (30,000 by default) and spilled to a spill file ([registry.rs:315](../crates/tools/src/registry.rs)), i.e. the model gets "truncated + path" and then reads with `read` offset/limit — exactly the multi-step pattern that `fastsh` removes with a structural map. Truncation **does not** cancel distillation; it creates the reason for it: the truncated tail still has to be read out. Do it (`--query`/`--section` by headings, budget ~8 KB) only on a gate: from session journals (they contain everything — "model-visible means logged") compute the share of `ToolResult` with `web_fetch` where the output-limit fired, and the number of follow-up `read`s before the next model response; the signal — median ≥ 2 follow-ups per such fetch. Until the gate passes, this is a hypothesis, not debt. Round 353: the gate is implemented — `scripts/web-fetch-distill-gate.py` (median follow-up `read`s, share of truncated, JSON, exit code) and `scripts/test-web-fetch-distill-gate.py` (4 cases, in CI). Run on local `~/.dshr`: 3 journals, 0 `web_fetch` → `insufficient data`; we do not write distillation code until the gate passes. Detailed review — [REVIEW-P3-WEB-FETCH](history/REVIEW-P3-WEB-FETCH.en.md): the original gate counted reads of the same step and any reads; in round 355 it was rewritten to a strict metric (read/grep by spill path in the next assistant message), local run — 3 journals / 0 fetch / insufficient data. Main-content extraction and a section map are implemented in round 356 (Wikipedia: spill 256,958 → 250,193 bytes with a TOC, menu removed, the first chunk contains the map `History`/`Syntax and features`; the page is still 8.3× the limit). Round 357: opt-in `tools.web_fetch_max_chars` is added (null = the shared limit; per-tool cap survives `filtered`), measurement 100,000 — 93,839 characters and ≈ 2–3 reads instead of ≈ 9; the default is unchanged. Next step — real traffic for the strict gate. Re-open: run `scripts/web-fetch-distill-gate.py` on real traffic; need ≥ 20 samples and a median ≥ 2 targeted `read`/`grep` in the next assistant message, then implement `--query`/`--section` with fallback to spill. |
| Done (F4, ADR-052) | Plugin routes trusted `Origin: null` | Closed 14.12.2026: routes carry the reference auth policy (`required` by default, `anonymous`, `deny`), the frame bridge adds a per-frame capability to `fetch`/`WebSocket`; `Origin: null` without a capability gets 401 ([ADR-052](adr/052-plugin-route-auth.en.md)). |
| Deferred (owner, 16.11.2026) | Desktop: mandatory policy and differential updates | The official `apps/desktop` 0.2.2-rc.3 covers this with Electron tools; `dshr` defers it by user decision. The NSIS installer is closed: `packaging/windows/dshr.nsi` + `scripts/package-windows.ps1` in the `desktop-windows` job, a silent install/uninstall in CI, self-building in [WINDOWS.md](WINDOWS.en.md). Done in S2: single-instance, login-shell env, CLI launcher. The C-full decision — [ADR-041](adr/041-c-full-decision.en.md). |
| Deferred (accepted boundary) | Windows sandbox: direct launch on a large tree and deny-only network | A real Windows host appeared: Windows 11 Enterprise Evaluation 24H2 x64 in QEMU/TCG (`.vm/`), shipped v0.1.0 and HEAD builds were checked. Rounds 342–346: AppContainer isolates files (inside OK, outside `Access is denied`, read-only forbids writing), the network is closed (DNS does not resolve), `--network allow` is rejected fail-closed, setup — 0.2–0.4 s (was 9–11 s), and large repositories go through `dshr sandbox create` (clone/copy without heavy directories), so ACL is not rolled out over the real tree. A direct AppContainer launch on a repository with `target/` remains slow (~1.2–1.7 ms/file per call) — this is a documented boundary, not forgotten debt; a persistent helper could soften it; the measurement reproduces with `scripts/bench-windows-sandbox.ps1 -Files 0\|2000`. **Owner decision (16.12.2026): network is deny-only** — `--network allow` is rejected (exit 125), the shared `ensure_network_supported` check is tested on every OS, Windows CI runs `the_helper_rejects_network_allow`, `dshr doctor` prints `network: deny-only; --network allow is rejected`; revisit with a Windows host and the `internetClient` capability. AppContainer is the default; the Windows CI step has been blocking since round 348. |
| Closed by owner decision (15.12.2026) | Notarization | A paid Apple Developer ID is not used for the free product; the `.app` is ad-hoc signed. The pipeline (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`, `scripts/notarize-app.sh`) stays optional in case a certificate appears; `scripts/test-signing.sh` (macOS CI) checks the dry-run and refusal with incomplete secrets, `scripts/notarize-app.sh --dry-run` validates inputs; the enablement checklist is in [SIGNING.md](SIGNING.en.md). |
| Closed by owner decision (B1 removed, 2026-12-17) | Windows Authenticode signing | The owner does not buy a paid certificate; SignPath Foundation declined the application on 2026-12-16 (insufficient public recognition), signing is not planned — artifacts stay unsigned and SmartScreen warns. The optional pipeline remains: PFX (`WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD`), the dry-run `scripts/test-sign-windows.ps1` and `release.yml` with `Get-AuthenticodeSignature`; if a certificate appears, signing is enabled without a code change. Integrity — `SHA256SUMS`, provenance or building from source ([WINDOWS.md](WINDOWS.en.md), [SIGNING.md](SIGNING.en.md)). |
| Done (t10, 2026-12-17), residual boundaries | Secret read-scope | `sandbox.read_scope: protected` by default; `deny_read`/`deny_names`/`allow_read`; macOS Seatbelt `deny`+regex, Linux Landlock allow-list with directory splitting, Windows AppContainer deny ACL; `unrestricted` is an explicit opt-out. Secrets (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) are unreadable while caches/tools/workspace stay readable. Residual boundaries: new files in a split Linux directory, skipped `node_modules`/`target`/`.git`, whole caches, Windows `unrestricted` does not open the disk; tests `seatbelt_protected_read_scope_denies_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`; report [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.en.md); [SECURITY.en.md](../SECURITY.en.md), [LIMITATIONS.en.md](LIMITATIONS.en.md) §2.3. |
| Done (2026-12-17), old-kernel boundary | Linux: `ioctl` on ABI v5+ | `linux.rs` chooses ABI v5 on Linux 6.10+ and ABI v3 on 6.2–6.9; on ABI v5+ it requests `IOCTL_DEV`, so `ioctl` on devices outside the allowed roots is denied. Test `landlock_v5_denies_ioctl_on_device_outside_workspace` (verified on a Linux 7.0.0 VM, see reports), unit `selects_landlock_abi_from_kernel_release`/`landlock_v5_requires_linux_6_10_and_the_landlock_lsm`; ABI v3 tests remain. On ABI v3/v4 kernels `ioctl` is not mediated — an accepted boundary. |
| Deferred (owner decision, 16.12.2026) | WASM/plugins: no key revocation or transparency log | The Ed25519 signature covers the name and wasm sha256, trust is only `plugins.trusted_keys`; unsigned/foreign keys are rejected (`rejects_unsigned_plugin_when_signature_is_required`, `rejects_signature_from_untrusted_key`, `rejects_signature_without_trusted_keys`). Revocation/expiry/CT log is a separate owner decision; threat model — [PLUGINS.md](PLUGINS.en.md) and [SECURITY.en.md](../SECURITY.en.md). |
| Done (t9, 2026-12-17), residual boundaries | MCP servers and the Cordis sidecar run in the platform sandbox | stdio MCP, the Cordis sidecar and ACP stdio MCP go through Seatbelt/Landlock/AppContainer by default (`workspace-write`; network allow on macOS/Linux, deny on Windows); policy `sandbox.mode`/`sandbox.network`; `danger-full-access` is an explicit opt-out with a warning; an unavailable backend fails closed; Cordis may write `<home>/cordis` and `grants.write`. Residual boundaries: t10 protected read-scope, unrestricted `network: allow` on Unix, Windows deny-only (network features and the loopback host bridge need an opt-out), trusted code (OR-4). Tests `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; report [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.en.md). [MCP.md](MCP.en.md), [SECURITY.en.md](../SECURITY.en.md). |
| Done (2026-12-17) | Windows desktop GUI smoke | `scripts/windows-gui-smoke.ps1` (WebView2/CDP: window/visibility, Web UI, Settings, Plugins, session, relaunch) + CI job `windows-gui`; recorded Windows 11 VM report — [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) (7/7). The tray icon and visual details remain a manual checklist in [WINDOWS.md](WINDOWS.en.md). |
| Done (2026-12-17) | Federated plugin-market reviews | Peer-to-peer federation: export `GET /v1/plugins/reviews/federation` (`dshr.plugin-reviews.v1`) and aggregate `plugins.review_federation.sources` (`[{url, token_env?}]`, HTTPS by default, 16 sources, 2 MiB, timeout/cache, `source` attribution, dedupe, a failing feed never hides local reviews); `GET /v1/plugins/reviews` and `/v1/plugins/catalog/{name}` aggregate local and remote; the UI uses the combined average/count. Tests `reviews_federation` + config, docs CONFIG/API/PLUGINS/OpenAPI. No central service required. |
| Accepted trade-off | CSP for opt-in frames opens the server origin for scripts and host routes | New network permissions of an opt-in frame (`host_modules`): `script-src ... <origin>` for `/v1/runtime/*` and since round 84 — `connect-src <origin>` for C1 plugin host routes (without it the plugin's browser fetch to its own route failed with "Failed to fetch"); `img-src`/`style-src` are still not expanded, there is no external network, frames without `host_modules` are fully network-free (`connect-src 'none'`). The trade-off is deliberate; host-header injection into CSP is closed by `request_origin` validation. |
| By design | `dsh.client.external` is not supported | External modules are not connected: the bundle is self-contained, brings modules itself via `dsh.client.runtime`, or takes them from the shared host runtime via `dsh.client.host_modules`. |
