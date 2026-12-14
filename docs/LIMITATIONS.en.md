[Русский](LIMITATIONS.md) | English

# Limitations and project boundaries

This document records the applicability limits of `dshr`, technical risks and external dependencies. It complements [PLAN.md](PLAN.en.md): almost every limitation has a workaround or an explicitly accepted cost.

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

- macOS: `sandbox-exec`/Seatbelt works, but Apple does not document the profile format; changes are possible in new OS versions.
- Linux: Landlock requires ABI v3 (Linux 6.2+) for the full set of permissions (`REFER`/`TRUNCATE`); on older kernels or without Landlock the sandbox fails closed rather than degrading silently.
- Windows: process isolation is fundamentally harder; Job Objects do not provide Seatbelt-level file isolation. AppContainer (opt-in) was verified on real Windows 11 24H2 (rounds 342–346): writes outside the workspace — `Access is denied`, read-only forbids writes, network is closed (DNS does not resolve), `--network allow` is rejected fail-closed. Setup — 0.2–0.4 s on an empty workspace, but inherited ACLs grow with the tree (~1.2–1.7 ms/file), so for real repositories use a dedicated workspace: `dshr sandbox create <repo>` (a git clone or copy without `target/`/`node_modules/`), then `cd <path> && dshr serve` — ACLs are granted only on a small tree, and the original repository is untouched. Running directly on a repository with `target/` remains slow (this is a documented boundary). Release archives ship an app-local `vcruntime140.dll`, while local builds still require VC++ 2015-2022. Bash on Windows is one live `cmd` per session (the helper starts it with pass-through stdio), so AppContainer is not rebuilt on every call; commands go through a per-call `.cmd` wrapper, and `start /b` may inherit console handles and append a service line to the pipe — for background work use `jobs` or redirect to a file.
- Guaranteeing "zero escapes" on all OSes is impossible; we can guarantee fail-closed behavior and a test suite.
- **Read-scope boundaries (important).** `read-only` and `workspace-write` restrict
  writes but not reads: the Seatbelt profile and Landlock rules still
  allow reading the entire disk (`(allow file-read*)`, `path_beneath_rules(["/"], read)`).
  This is intentional (the agent needs sources, caches and system files), but it means
  that untrusted text (a repository, a web page) can push
  the model to read `~/.ssh`, `.env` or `credentials.json`; for such content
  use a VM/container with a separate user. Linux requires
  Landlock ABI v3 (REFER/TRUNCATE): on kernels ≥ 6.2 `truncate(2)`/`ftruncate(2)`
  outside the workspace are forbidden (verified on Ubuntu 24.04, kernel 6.8, ABI v4),
  inside they work; on kernels 5.13–6.1 the helper returns an error so as not to
  present partial isolation as full. `ioctl` on devices (ABI v5, 6.10+)
  is not covered. `workspace-write` also grants write access to the child's
  temp directory (`TMPDIR`); do not point `TMPDIR` at home or root.

**Workaround:** macOS Seatbelt and Linux Landlock + seccomp are enabled; Windows is fail-closed by default, AppContainer is an experimental opt-in (`DSHR_WINDOWS_SANDBOX`). Fallback — a container/VM provider. The guarantee level is documented per OS.

### 2.4. Cordis compatibility: what works and what does not

Compatibility with npm/Cordis plugins is implemented partially per [ADR-013](adr/013-cordis-compat.en.md): the Cordis runtime runs as a sidecar process (system Node, real `cordis` if the package is installed), hot reload and capability grants exist, the client half is a sandboxed iframe with eager registry frames and regional slot mounting; since round 77 the half can bring its own module table via a classic script `dsh.client.runtime` (including a bundled React), since round 78 it can instead optionally take the host's shared runtime `dsh.client.host_modules` (React 19.3.1 + a module table as one immutable artifact per page), since round 79 (C-lite), with host React, `ctx.slots.register(entry, Component)` renders as a React component with host hooks and `ctx.get('sessions')`, and the shared runtime publishes design-system primitives (since round 93, C2.1 — ported from reference: atoms and all 204 icons); round 80 added the services reference plugins expect (`ctx.get('slots')`, `ctx.get('locale')`, `ctx.inject`) and `__DSHR_LAST_ERROR__` diagnostics, and the conformance set grew to two real plugins; round 81 closed React contract discrepancies (types `React.memo`/`forwardRef`, keyed ids `<slot>:<key>`, `ctx.locale.register` + `t()`, `ctx.interval`/`ctx.timeout`), expanded the primitives shim to seven components and brought conformance to n=4, round 82 — to n=6 (`dsh-session-superagent@0.10.12` — composer dock, `dsh-mnemon@0.5.46` — a large multi-region plugin with the reference slot surface), and round 83 brought the set to **n=9** — the goal of [ADR-013](adr/013-cordis-compat.en.md) §6 (8–12 real plugins) was reached (`dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`); round 84 — **C1**: plugin host HTTP routes work end-to-end (sidecar server + allowlist proxy, `connect-src` to the server origin for opt-in frames), the real host half of `@kt11/dsh-deepseek-balance` is no longer stubbed and responds with its JSON through the plugin frame, remaining items — the `sessions`/`sessionProjections` services (closed in round 87, C1.1) and streaming (authentication on plugin routes did not appear, but LAN exposure was closed in round 86); round 85 — **C2**: the design-system shim grew from 7 to 30+ exports based on actual imports of real plugins (components `Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`Menu`/`MenuSurface`/`Modal`/`Toast`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`PathLabel`/`TextShimmer`, named `Icon*` with Proxy fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`), and conformance was brought to n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI remained unmounted without the `pluginManager`/settings host services until C1.2); round 86 — **C1 hardening**: prefix routes (exact wins), a live `routes` table in `GET /v1/plugins/status`, filtering of MCP pseudo-tools and a loopback-only policy for plugin routes (403 when bound outside loopback without `--allow-lan-plugin-routes`), which closed the previously recorded LAN exposure and the exact-only limitation; round 87 — **C1.1**: the sidecar receives DSH-shaped `sessions`/`sessionProjections` from an internal server snapshot (`<home>/cordis/host.json` + `GET /v1/internal/session-snapshot`, refreshed every 5 s), so usage routes of real plugins compute statistics over dshr sessions (projections are simplified, session content is deliberately not bridged); round 89 — **C1.2**: seat-`inject` in slot registrations, Cordis generators in `slots.inject`/`ctx.inject`/`ctx.effect` and the host service `configForms` (stable snapshot, `mutate` revision contract, in-memory form in the frame; file persistence — only for host halves in `<home>/cordis/config-forms/`), so the settings UI of `dsh-plugin-studio`/`dsh-plugin-debugging` actually renders (studio — tabs in Settings, debugging — a card in Plugins with a toggle and Save), and with stubbed host routes it shows honest error states (seat-inject failures are only logged to the frame log); round 91 — **C1.3**: the slot contract was moved to the generated DSH catalog (122 slots with `kind`/`scope`/framework standard-kit, `window.__DSHR_SLOT_META__`) and reference `SlotCore` rules — undeclared/keyed/chain/duplicate registrations, shadowing winners, `children` declarations, deferred `ctx.slots.inject`, standard-kit + `ownerProps`, `ctx.slots.spec(key)` (chain election, and later — in C4.1, round 102 — owner shares of real shell sites were still ahead; store seats were closed in C3.1); round 92 — **C1.4**: host services `webServer`/`ctx.baseUrl`/`configForms` per the reference contract (exact/prefix tables are independent, duplicate `(kind, path)` throws, path validation — absolute pathname without trailing slash/query/hash, `getOrigin()`/`port`/`protocol` return the dshr server origin from host-bridge, `file://` baseUrl, snapshot `{status, value, base, user, revision: number, writable}` with `mutate`/`set`/`unset` and a numeric revision fence; `registerFallback`/`registerUpgrade` in the sidecar are supported since C1.5/C4.2 (rounds 98–101/104)); round 93 — **C2.1**: design-system atoms (`Button`/`Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`TextShimmer`/`StateDot`/`PathLabel`/`Toast`/`Modal`/`Menu`/`MenuSurface`/`Tooltip`) and all **204** `Icon*` ported from reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`, SVG paths and regular/medium strokes, inline instead of a sprite), so the primitives shim is a reference port on `--dsw-alias-*` tokens (shared runtime artifact at the end of C2.4 — 415 972 bytes, after C2.5 — 424 801 bytes, after rounds 98–101 — 1 247 542 bytes), while the full `Tooltip` was brought to a reference port in C2.2 (round 94: placement engine, `ShortcutKeys`, `input-modality`), and in C2.3 (round 95) `Menu`/`MenuItemButton` — the reference kernel (rows/selection/aria, reserve-icon, keyboard walk, one-level submenu, dismissal, `usePointerGrace`/`focusWithoutRing`), and in C2.4 (round 96) — the reference submenu page-layout (single-page with a non-selecting back-row, Escape/ArrowLeft to the parent), 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`; round 97 (C2.5) ported `JsonBlock` from reference and replaced the markdown shim with an API-compatible dependency-free GFM subset `MarkdownText` (upstream micromark/mdast, shiki, KaTeX, footnotes and incremental streaming are not included), and rounds 98–101 closed submenu mechanics (C2.6: side-card/single-page by measured width, `fixed` positioning with flip/clamp, `activeList` keyboard routing, Escape/ArrowLeft to the parent, 200-ms hover grace between levels, `data-menu-back`), store-seats (C3.1: `@deepseek-ai/dsh-client-store` in the module table — `createSnapshotStore`/`defineStore`/`shallowEqual`; `store: handle|factory` in slot registration, framework-owned instance per scope key, `useStore(selector, eq)` + baked `actions`, inject arguments `(sessionId, actions)`; draft — plain deep-copy without `immer`, and `persist` since round 220 is persisted through the shell into `localStorage` (C3.2)), fallback routes (C1.5: `webServer.registerFallback`, one fallback slot, proxying of unreserved unmatched paths) and ownerProps-plumbing (`?ownerProps={...}` → `frame.ownerProps` → props after store/seat share), and round 102 (C4.1) added the shell chat/turn model (a user message opens a turn, the ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action`, `message.action` for user, `composer.actions`) and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`); `registerUpgrade` (WebSocket) is supported since C4.2 (round 104), but this does not give full React compatibility — the path to it is described in [ADR-040](adr/040-react-client-half.en.md) (Proposed, C-full after C-lite — owner's decision; phase C5 per [ADR-042](adr/042-c-full-phase.en.md) closed on 16.11.2026 with recorded boundaries). Boundaries of the current slice:

| Works | Does not work or works differently |
|---|---|
| Host half: real `cordis` + npm packages in a sidecar process | Runtime pack exists: `dshr runtime install` (pinned sha256, optional Ed25519 signature, tar.gz/zip) and auto-download of Node 24.21.0 in `ensure_node`; `DSHR_NODE` overrides the binary, `DSHR_RUNTIME_AUTO=0` leaves only the system `node` |
| Installation from npm with transitive dependencies | No own npm resolver/CAS or lock file: `plugin npm add` calls the system `npm install`, package lifecycle scripts are not silenced |
| HMR and a fast plugin edit loop (watcher + `/v1/plugins/reload`) | Native addons (`.node`, N-API, `node-gyp`): `dlopen` is closed — a package with a native part will not load |
| Host `ctx`: `ctx.tool`, `ctx.log`, capability bus `fs` with confinement and grants; `exec`/`net` disabled | Full shim of `@dshr/cordis-compat@1` (services `tools`/`llm`/`settings`/`commands`/…), `worker_threads`/`cluster`, `process.binding` |
| Client half: DSH slot catalog (122 slots, since round 91 — with `kind`/`scope`/standard-kit; plus legacy `panel`/`message.action`, 124 keys in total) → 31 regions (C4.2: `chat.*`/`composer.chain`), an iframe per slot, `context`, theme, resize, host actions; `dsh.client.runtime` — the plugin brings its own UI stack, including React; `dsh.client.host_modules` — tier B PoC: React 19.3.1 and a module table from the host, one immutable load per page; C-lite (rounds 79–85) — React slot components with host hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`/`wide`) and `ctx.get('sessions')`, services `ctx.get('slots')` (registry + `entries(key)`), `ctx.get('locale')` (since round 81 — `register`/`t()`) and `ctx.inject(deps, callback)`, `window.__DSHR_LAST_ERROR__` diagnostics, the bridge React contract (types `React.memo`/`forwardRef`, keyed ids `<slot>:<key>`, `ctx.interval`/`ctx.timeout`), design-system primitives `@deepseek-ai/dsh-client-ui-primitives` (since round 93, C2.1 — ported from reference sources `deepseek-ai/deepseek-harness` @ `39163dd`: atoms `Button`/`Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`TextShimmer`/`StateDot`/`PathLabel`/`Toast`/`Modal`/`Menu`/`MenuSurface`/`Tooltip` and all **204** `Icon*` with exact SVG paths, inline instead of a sprite; since round 94 (C2.2) — full `Tooltip`, since round 95 (C2.3) — `Menu`/`MenuItemButton` kernel, since round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`, since round 97 (C2.5) — reference `JsonBlock` and dependency-free GFM subset `MarkdownText`, and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, 200-ms hover grace), C3.1 store-seats (`@deepseek-ai/dsh-client-store`, `store: handle\|factory`, `useStore`/`actions`, inject arguments `(sessionId, actions)`) and C1.5 fallback routes (`webServer.registerFallback`); round 103 (C2.7) added the upstream markdown stack (micromark/mdast + GFM + math/KaTeX + shiki + footnotes + incremental streaming) as a separate artifact `markdown.js` of 814 222 bytes, so renderer semantics remain; `Spinner`/`useAnchoredPosition` are dshr extensions, the shared runtime artifact is 1 244 361 bytes), conformance from **eleven** real plugins (`@kt11/dsh-deepseek-balance@0.2.1`, `dsh-remote@1.1.2`, `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`, `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`, `@99galaxy/dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`, `dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1`); C1 (round 84) — plugin host HTTP routes: exact/prefix routes are proxied by the sidecar loopback server, the real host half of `@kt11/dsh-deepseek-balance` responds with its JSON; round 86 (C1 hardening) added prefix routes (exact wins, among prefix — the longest), a live `routes` table in `GET /v1/plugins/status`, filtering of MCP pseudo-tools and a loopback-only policy (403 when bound outside loopback without `--allow-lan-plugin-routes`); round 87 (C1.1) — `sessions`/`sessionProjections` services from an internal server snapshot (`/v1/internal/session-snapshot`, token in `<home>/cordis/host.json`, refreshed every 5 s; usage routes of real plugins compute statistics over dshr sessions); round 89 (C1.2) — seat-`inject`, Cordis generators and `configForms` (in-memory writable form in the frame, file-based for host halves), so the settings UI of `dsh-plugin-studio`/`dsh-plugin-debugging` renders instead of being silently inert; rounds 98–101 — **C2.6** submenu mechanics (side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, 200-ms hover grace), **C3.1** store-seats (`@deepseek-ai/dsh-client-store` in the module table, `useStore`/`actions`, inject arguments `(sessionId, actions)`), **C1.5** fallback routes (`webServer.registerFallback`) and ownerProps-plumbing (`?ownerProps={...}` → `frame.ownerProps` → props) | Full design-system `@deepseek-ai/dsh-client-ui-*`, SlotMap remainder closed in C4.2 (round 104): callback bridge for owner props (`settings.section.close`/`openFile`/`inspectCall`), a single owner renderer for chain (one candidate frame each, `matched`), `hoc` nesting of children between frames (`renderSlot` + anchors + `anchor-size`), full chat view (turn/node model, `conversation.chat.node` and the remaining conversation slots) and `webServer.registerUpgrade` (WebSocket tunnel); renderer semantics remains built-in for the two core chat nodes (`user`/`assistant-step`), chain election and owner shares of three real sites — C4.1, round 102; store seats closed in C3.1, rounds 98–101; slot catalog, registration, kinds, winners, children/deferred inject closed in C1.3, round 91, React context and shell state, composition between plugins, arbitrary injection into the shell DOM — out of scope §5 or C-full; the `sessions`/`sessionProjections` bridge — a snapshot with ≤ 5 s latency and a simplified projection (`llmMs`=0, no thread history), session content is deliberately not bridged; browser `configForms` in-memory — edits do not survive a frame reload, DSH configuration engine semantics not reproduced; seat-inject failures are only logged (the component degrades, the plugin stays alive); SSE exists (`GET /v1/sessions/events`, `/v1/config/providers/events`), the WebSocket-upgrade tunnel — since C4.2, plugin response streaming — since round 137 (plugin upgrades are tunneled since C4.2), there is no authentication on plugin routes (risk reduced by the loopback-only policy and opt-in flag); `wide` in host-state is computed from sidebar geometry; conformance set n=11 (goal 8–12 ADR-013 §6 reached; the remaining smoke halves are synthetic), reference host services `pluginManager`/`settings` are absent (their absence is partially compensated by seat-`inject`/`configForms`, the UI degrades honestly); eval-based bundles (`@michengai/dsh-archive-manager` 1.3.6) require `'unsafe-eval'` in CSP — enabled via opt-in `--allow-unsafe-eval` (off by default), `@michengai/dsh-skills-manager` 1.4.8 has not reproduced crashes since round 222 (TECH-DEBT), the `skills` service was added in C6.1; bridge services are a subset of reference ones (`sessionStats` projections simplified, `llmMs`=0); the React version is pinned by the server, CSP of opt-in frames opens the origin for scripts and `connect-src` (C1 host routes); `webServer.registerFallback` is supported since C1.5 (rounds 98–101), `registerUpgrade` (WebSocket) — since C4.2 (round 104: exact-path upgrade routes, tunnel of the upgraded connection without a byte/time budget, `upgrades` in the status), there is no live RPC mirror of settings (forms in-memory/file-based); ownerProps are supplied by real shell sites (C4.1 + C4.2 callback bridge: functions are passed as `$callback` markers), and the full chat-view is implemented in C4.2 (round 104) — boundaries: core chat nodes are rendered by the shell, the node owner share is a row snapshot; full React compatibility was closed by phase C5 on 16.11.2026 ([ADR-042](adr/042-c-full-phase.en.md): renderer semantics, mounted session model, host services); out of scope remain the upstream pnpm manager, DSH configuration engine semantics and builtin-capture |
| Tools and commands of any tier in the shared registry | Behavioral parity of prompts/heuristics — not promised |

**Consequence:** most "tool" plugins of DSH port as-is, simple React UI plugins work through C-lite, host routes of DSH plugins are partially implemented (C1, rounds 84–86: exact/prefix routes are proxied, routes are visible in the status and closed by the loopback-only policy by default, data depending on the `sessions`/`sessionProjections` services comes from the live stream `GET /v1/internal/session-events` (snapshot — hydration/recovery only) with real `llmMs` from step latency and per-turn history; dshr has no separate DSH thread model — subagent sessions are independent; since round 92 (C1.4) the host services `webServer` (exact/prefix route rules, origin accessors), `ctx.baseUrl` and `configForms` (reference-shape snapshot, numeric revision, `set`/`unset`) are aligned with the reference contract; `registerUpgrade` is not supported in the sidecar, while `registerFallback` was closed in C1.5; since round 93 (C2.1) design-system primitives are a reference port: atoms and all 204 icons, since round 94 (C2.2) — full `Tooltip`, since round 95 (C2.3) — `Menu`/`MenuItemButton` kernel, since round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`, and since round 97 (C2.5) — reference `JsonBlock` and dependency-free GFM subset `MarkdownText`, and rounds 98–101 additionally closed submenu mechanics (C2.6), store-seats (C3.1) and fallback routes (C1.5) plus ownerProps-plumbing, so what remained simplified/unclosed is the core renderer semantics (C4.2 closed `hoc` nesting, owner props with functions and full chat-view (the upstream markdown stack was closed in C2.7, round 103: `markdown.js` at 814 222 bytes) — chain election and owner shares of three real sites were closed in C4.1, round 102), complex UI plugins require adaptation or wait for C-full, and plugins with native dependencies do not.

**Workaround:** WASM/sidecar/MCP for what does not port; for native dependencies — a sidecar process running them in real Node.

**Cost:** runtime pack (tens of MB on demand), Cordis/Node API drift, tracking CVEs of the engine.

### 2.5. Web/Desktop UI — a large separate scope

TUI and headless cover most developer scenarios. A full Web UI (chat, diff, approvals, settings, reconnect) is a frontend project of comparable effort; Desktop (Tauri) adds packaging and auto-update.

**Workaround:** Web UI — after T1; a minimal set of screens; no pixel-perfect parity.

### 2.6. Behavioral parity is not guaranteed

Prompts, compaction heuristics, tool wording, section order — product work. DSH prompts are not copied; therefore behavior will differ.

**Workaround:** our own evals (a set of tasks + success metrics), iterative tuning.

### 2.7. DSH changes fast

The reference is 0.2.3-alpha.4 (`da0d984`); PARITY is frozen at 0.2.2-rc.3 (`39163dd`); the architecture and API may change. Chasing every release is impractical.

**Workaround:** the reference is pinned, mapping is by capability rather than by package names; the reference is updated once a quarter.

### 2.8. UI verification

The API and TUI are verified automatically; the visual quality of the Web/Desktop interface requires manual review and feedback. Browser e2e on headless Chrome/CDP covers scenarios but does not assess usability.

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

The project is feasible. Main limitations: (a) scope — months, not days; (b) external model and keys; (c) cross-platform sandbox; (d) partial compatibility of the plugin ecosystem: host — yes, client — via a bridge; C-lite gives React slot components with host hooks, `ctx.get('sessions')`/`ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject`, `__DSHR_LAST_ERROR__` diagnostics, conformance set n=11 (the ADR-013 §6 goal is reached; C2, round 85 — 30+ exports of the design-system shim; round 89 (C1.2) — seat-`inject`, Cordis generators and `configForms`, so the UI of `dsh-plugin-debugging`/`dsh-plugin-studio` renders, although the reference host services `pluginManager`/settings are still absent and the browser form is in-memory), round 91 (C1.3) — slot contract per the reference DSH catalog (122 slots with `kind`/`scope`/standard-kit; `SlotCore` rules: undeclared/keyed/chain/duplicate, shadowing-winners, `children` declarations, deferred `ctx.slots.inject`, standard-kit + `ownerProps`, `ctx.slots.spec(key)`), and round 92 (C1.4) aligned the host services `webServer`/`ctx.baseUrl`/`configForms` with the reference contract (route rules and origin accessors, `file://` baseUrl, snapshot with numeric revision and `set`/`unset`; `registerFallback` closed in C1.5, `registerUpgrade` — not), and rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats (`@deepseek-ai/dsh-client-store`, framework-owned instance per scope key, `useStore`/`actions`), C1.5 fallback routes and ownerProps-plumbing, although `hoc` nesting, owner props with functions and full chat-view were closed in C4.2 (round 104), and the core renderer semantics remains built-in — chain election and owner shares of three real sites were closed in C4.1, round 102), design-system primitives ported from reference in C2.1–C2.5 (round 93: atoms and all 204 icons; round 94: full `Tooltip` — placement engine, `ShortcutKeys`, `input-modality`; round 95: `Menu`/`MenuItemButton` kernel; round 96: reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups`; round 97 (C2.5): reference `JsonBlock` and dependency-free GFM subset `MarkdownText`, rounds 98–101: C2.6 submenu mechanics (side-card/single-page, `activeList`, hover grace), C3.1 store-seats, C1.5 fallback and ownerProps-plumbing; the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming) was closed in C2.7 (round 103: separate `markdown.js`), renderer semantics remains), and partial host routes of DSH plugins (C1, rounds 84–86: exact/prefix routes are proxied, the real host half of the balance plugin responds, routes are visible in the status, LAN publication only via explicit opt-in; round 87 (C1.1) closed the `sessions`/`sessionProjections` services through a server snapshot (latency ≤ 5 s, simplified projections), but there is no streaming or authentication), but no full design-system (C2.1 closed atoms and icons, C2.2 — full Tooltip, C2.3 — Menu kernel, C2.4 — submenu page-layout/hover grace/MenuGroup, C2.5 — reference JsonBlock and GFM subset MarkdownText, rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback and ownerProps-plumbing; the upstream markdown stack was closed in C2.7 (round 103), renderer semantics remains), no React shell context and SlotMap remnants (C4.2, round 104 closed the callback bridge, single owner-renderer chain, `hoc` nesting and full chat-view; chain election and owner shares of three real sites — C4.1, round 102; store seats — C3.1); renderer semantics for core chat nodes is built into the shell (C-full closed by phase C5 on 16.11.2026, [ADR-042](adr/042-c-full-phase.en.md); boundaries — below); (e) the need to review dangerous areas.

At tier T1 and mock-first development, the first working result is achieved in 4–6 months of iterations; each stage delivers standalone value.
