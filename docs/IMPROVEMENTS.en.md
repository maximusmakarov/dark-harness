[Русский](IMPROVEMENTS.md) | English

# Positioning: an improved Rust implementation, not a port

Version 1.0 · 12.11.2026

This document records the project's main decision: `dshr` **is not** a line-by-line port of `anywhere-labs/dsh-desktop` (Electron + TypeScript + Cordis) and **is not** a copy of its UI. We take the product concept — "thin shell + powerful agent host + everything is a plugin" — and reimplement it in Rust, removing the architectural compromises of the Electron/Node stack.

---

## 1. What we keep (concept)

| DSH Desktop idea | How it lives in `dshr` |
|---|---|
| Thin shell, host separate | `dshr serve` (host) + TUI/Web/Tauri as thin clients |
| Web carrier on loopback (HTTP/WS) | Same principle: a single protocol between UI and core |
| "Everything is a plugin" | Compilable crates + WASM plugins + Cordis compatibility + MCP |
| Profiles as composition | Declarative YAML profiles and bundles |
| Session as source of truth | Event-sourced journal, resume/fork/replay |
| Sandbox and approvals | Native seam with policies and audit |
| Desktop capabilities (tray, window, updates) | Tauri shell, optional |
| Plugin ecosystem | Own artifact registry (WASM/OCI) + npm-compatible Cordis plugin installation, MCP compatibility |

---

## 2. What we improve

### 2.1. One binary instead of Electron + Node + pnpm

**Was:** the app carries Chromium, Node 24, pnpm, native addons; installation is hundreds of megabytes, updates are complex, ABI issues when Node changes.
**Now:** one static `dshr` binary; TUI and headless work without a GUI; the Web UI is served by the same binary.
**Why:** smaller size, memory, startup time; simpler CI, packaging and support; no npm supply chain.

Compatibility with npm/Cordis plugins is not broken by this: the JS runtime is a separate runtime pack installed only when the profile contains JS plugins ([ADR-013](adr/013-cordis-compat.en.md), item 2).

### 2.2. TUI and headless — first-class

**Was:** a bet on Web/Desktop UI; headless mode exists, no separate TUI surface.
**Now:** `dshr` (TUI), `dshr run` (one-shot), `dshr serve` (HTTP/WS) — three equal surfaces on one engine.
**Why:** work over SSH, in containers, in CI and on weak machines; automation without a browser.

### 2.3. WASM tier by default + preserved npm/Cordis compatibility

**Was:** the only extension path is a Cordis TS module in the same process: HMR and the npm ecosystem, but full runtime access and no isolation.
**Now:** two tiers under one seam. WASM components (wasmtime, capability-grants, limits) for untrusted and portable code; the Cordis runtime (real `cordis` + real npm packages) for compatibility, HMR and the ecosystem; plus a sidecar for languages outside WASM and MCP for external servers. Decision and boundaries — [ADR-013](adr/013-cordis-compat.en.md).
**Why:** do not put the user before a choice of "safe" or "like in DSH"; Cordis's strengths remain where they actually live (JS, UI, ecosystem), while WASM provides isolation.

**What exactly the Cordis tier preserves:** installation from npm with dependency resolution, HMR, the object API `ctx.*` (services, events, hooks), client UI extensions, TS types. The only change is that plugin system calls go through a capability bus (`fs`, `net`, `exec` → policies and audit): plugin code does not change, while rights become observable and constrainable.

### 2.4. Sandbox — part of the core, not a wrapper

**Was:** sandbox providers around subprocess in the Node world, with honest `partial` enforcement.
**Now:** `dshr-sandbox` — a seam with native backends (Seatbelt, bwrap+Landlock, ACL/Job Objects), fail-closed, escape suite in CI.
**Why:** fewer layers, more precise diagnostics, a unified policy for all tools.

### 2.5. Determinism and reproducibility

**Now:** LLM cassettes at the adapter level, golden journals, property tests for events, sandbox escape suite.
**Why:** tests without network and tokens; reproducing user bugs; behavior regression when changing models.

### 2.6. Journal and index instead of a "folder of JSON"

**Now:** append-only JSONL + SQLite FTS5, format migrations, recovery after `kill -9`, search across all sessions.
**Why:** fast search, audit, safe resume, independence from the UI.

### 2.7. Token and cost accounting as a built-in feature

**Now:** usage per step, aggregation by turn/session/subagent tree, limits and warnings.
**Why:** agent runs are expensive; spending must be visible before the bill.

### 2.8. Plugin distribution without the pnpm chain

**Now:** content-addressed store, signed artifacts (WASM/OCI), npm tarballs via an own resolver with a lockfile, version rollback.
**Why:** integrity, reproducibility, absence of pnpm and transitive postinstall scripts while keeping access to the npm ecosystem.

### 2.9. Remote-first

**Now:** `dshr serve` can be started on a remote host, TUI/Web connect over HTTP/WS; SSH mode is a standard scenario.
**Why:** development on remote stands, one agent for local and server tasks.

### 2.10. Zero `unsafe` outside FFI and explicit boundaries

**Now:** `#![forbid(unsafe_code)]` in crates, except narrow FFI modules; `cargo-deny`, dependency audit.
**Why:** memory safety is Rust's main argument; it must not be lost in wrappers.

---

## 3. Target metrics (verified in M6)

| Metric | DSH Desktop (Electron) | `dshr` target | How we measure |
|---|---|---|---|
| Installation size | ~300–700 MB | ≤ 80 MB (headless/TUI), ≤ 120 MB (Web UI) | `du` of the release artifact |
| Cold start | 1.5–4 s | < 400 ms (headless/TUI), < 1.5 s (desktop) | hyperfine measurement, 20 runs |
| Idle RAM | 300–800 MB | < 120 MB (headless), < 250 MB (desktop) | RSS after 5 min |
| External runtimes | Node 24, pnpm, Electron | none in the base distribution; JS runtime — a separate package on demand | `otool`/`ldd` + process tree |
| Plugins | TS/Cordis, in-process | WASM + Cordis compatibility + sidecar + MCP | sample plugin of each tier, capability audit |
| DSH plugin compatibility | 100% (reference) | conformance suite of 8–12 real plugins in nightly CI (numeric goal exceeded: n=11 — ADR-013 §6 closed, `web-e2e` smoke gate in CI; no separate nightly run and report yet); suite: `@kt11/dsh-deepseek-balance@0.2.1`, `dsh-remote@1.1.2`, `@ruoyang/dsh-plugin-deepseek-balance@1.0.2`, `dsh-genui@0.3.3`, `dsh-session-superagent@0.10.12`, `dsh-mnemon@0.5.46`, `@99galaxy/dsh-plugin-market@1.2.2`, `dsh-plugin-codegraph-panel@0.6.5`, `@goodandready/dsh-plugin-notify@0.4.9`, `dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1`) | "loaded / tools / hooks" matrix report |
| Sandbox | Node providers | native backends, fail-closed | escape suite |
| Surfaces | Web (Electron) | TUI + Web + headless | e2e for the three surfaces |

DSH Desktop numbers are a reference for the Electron class, not a measurement of a specific build; the `dshr` target is fixed after M6, until then it is a design target. Size and startup budgets apply to the base distribution: with the Cordis runtime installed they are revisited (size up to ≤ 130 MB, startup — with a JS plugin activated).

---

## 4. What we do NOT do

- We do not copy DSH Desktop's UI, texts, icons and brand; the design is our own.
- We do not promise React components of DSH client UI plugins as a shell contract: the slot bridge uses eager registry frames and an iframe per registration, the full DSH name dictionary is spread across 17 shell regions rather than being React compatibility; `ownerProps`/hooks semantics are out of scope ([ADR-013](adr/013-cordis-compat.en.md), item 5). At the same time, since round 77 the half can bring its own UI stack via the classic script `dsh.client.runtime` (including React), since round 78 — optionally take React 18.3.1 and a module table from the host via `dsh.client.host_modules` (one immutable artifact per page), and since round 79 (C-lite) — write slots as React components with host-hooks (`useTheme`/`useSession`/`useSessions`/`useHostState`/`wide`), `ctx.get('sessions')` and a partial design-system shim `@deepseek-ai/dsh-client-ui-primitives`; round 80 added the services `ctx.get('slots')`/`ctx.get('locale')`/`ctx.inject`, diagnostics `__DSHR_LAST_ERROR__` and brought conformance to n=2 (`dsh-remote@1.1.2`), and round 81 — the bridge React contract (types `React.memo`/`forwardRef`, keyed-ids `<slot>:<key>`, `ctx.locale.register` + `t()`, `ctx.interval`/`ctx.timeout`), a primitives shim of 7 components and conformance n=4, and round 82 — to n=6 (`dsh-session-superagent@0.10.12` — composer dock, `dsh-mnemon@0.5.46` — a large multi-region and reference slot surface), and round 83 — to n=9, i.e. to the ADR-013 §6 goal (8–12 real plugins): `dsh-plugin-market@1.2.2` (sidebar), `dsh-plugin-codegraph-panel@0.6.5` (settings panel), `@goodandready/dsh-plugin-notify@0.4.9` (plugins page rows). Round 84 added **C1** — host HTTP routes of plugins work (sidecar server + allowlist proxy, `connect-src` to the server origin for opt-in frames; the real host half of `@kt11/dsh-deepseek-balance` answers with its own JSON), with leftovers: streaming, no authentication on plugin routes. Round 85 (C2) expanded the design-system shim from 7 to 30+ exports based on actual imports of real plugins (components `Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`Menu`/`MenuSurface`/`Modal`/`Toast`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`PathLabel`/`TextShimmer`, named `Icon*` with Proxy-fallback, `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer`) and brought conformance to n=11 (`dsh-plugin-debugging@0.8.1`, `dsh-plugin-studio@0.3.1` activate without errors, their settings UI remained inert without the host services `pluginManager`/settings), and round 86 (C1 hardening) added prefix routes, `routes` in `GET /v1/plugins/status`, an MCP pseudo-tool filter and a loopback-only policy with opt-in `--allow-lan-plugin-routes`, and round 87 (C1.1) — the `sessions`/`sessionProjections` services from the server's internal snapshot (usage routes of real plugins compute statistics over dshr sessions; delay ≤ 5 s, projections simplified, session content deliberately not bridged), and round 89 (C1.2) — seat `inject` in slot registrations, Cordis generators in `slots.inject`/`ctx.inject`/`ctx.effect` and the host service `configForms` (an in-memory writable form in the frame, a file-based one in host halves), so the settings UI of `dsh-plugin-studio` (tabs in Settings) and `dsh-plugin-debugging` (a card in Plugins with a working toggle and Save) actually renders instead of remaining inert, and round 91 (C1.3) moved the slot contract to the generated DSH catalog (122 slots with `kind`/`scope`/standard-kit; `SlotCore` rules — undeclared/keyed/chain/duplicate, shadowing-winners, `children` declarations, deferred `ctx.slots.inject`, standard-kit + `ownerProps`, `ctx.slots.spec(key)`), and round 92 (C1.4) aligned the host services `webServer` (exact/prefix route rules, duplicate-throw, origin accessors), `ctx.baseUrl` (`file://` of the package root) and `configForms` (reference-shape snapshot `{status, value, base, user, revision: number, writable}`, numeric revision, `set`/`unset`) with the reference contract, while `registerFallback`/`registerUpgrade` are not supported in the sidecar, and round 93 (C2.1) ported the design-system atoms and all 204 icons from the reference sources (`deepseek-ai/deepseek-harness` @ `39163dd`, `packages/client/ui-primitives/src`: `Button`/`Input`/`Switch`/`Checkbox`/`Tag`/`Pill`/`SegmentedControl`/`SegmentedTabs`/`DisclosureRow`/`TextShimmer`/`StateDot`/`PathLabel`/`Toast`/`Modal`/`Menu`/`MenuSurface`/`Tooltip`, exact SVG icon paths, `--dsw-alias-*` tokens, artifact at the end of the round 375 894 bytes), and round 94 (C2.2) brought `Tooltip` to a full reference port (placement-engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), and round 95 (C2.3) ported the core of `Menu`/`MenuItemButton` per reference (rows/selection/aria, reserve-icon, keyboard walk, one-level submenu, dismissal; artifact 405 323 bytes), and round 96 (C2.4) — reference submenu page-layout (single-page with a non-selecting back-row, Escape/ArrowLeft to the parent), 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), and round 97 (C2.5) — reference `JsonBlock` and an API-compatible dependency-free GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 — C2.6 submenu mechanics (side-card/single-page by measured width, `fixed` flip/clamp, `activeList`, Escape/ArrowLeft, 200-ms hover grace), C3.1 store-seats (`@deepseek-ai/dsh-client-store` in the module table, `useStore`/`actions`, inject arguments), C1.5 fallback routes (`webServer.registerFallback`) and ownerProps plumbing (artifact 430 139 bytes), and round 102 (C4.1) added the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites (`sidebar.session.action`, `message.action` for user, `composer.actions`) and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`), so what remains is the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming), renderer semantics, `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions without a callback bridge and the full chat-view for `conversation.chat.node`. The full design-system, React context/shell state and SlotMap leftovers are the C-full path in [ADR-040](adr/040-react-client-half.en.md), i.e. already an owner decision rather than a C-lite leftover; [ADR-041](adr/041-c-full-decision.en.md) recorded deferral until demand appears.
- We do not make Node a mandatory dependency: the JS runtime is a runtime pack on demand.
- We do not ship Electron and Chromium; desktop — Tauri (system webview), and only as an option.
- We do not promise byte-for-byte parity of prompt behavior and heuristics.
- We do not support "all DSH features" at once: tiers T1→T2→T3.

---

## 5. Improvement trade-offs

| Improvement | What we pay |
|---|---|
| No Electron | Tauri uses the system webview: rendering differences between OSes; UI polish takes longer |
| WASM tier | Own SDK and own ecosystem; UI extensions cannot be built in WASM |
| Cordis compatibility | Runtime pack (tens of MB on demand), Cordis/Node API drift, tracking V8/Node CVEs, client half only via the iframe bridge: you can bring your own React via `dsh.client.runtime`, React from the host — `dsh.client.host_modules`, C-lite gives React slot components with host-hooks, services `ctx.get('slots')`/`locale`/`ctx.inject`, diagnostics `__DSHR_LAST_ERROR__`, conformance n=11 (the ADR-013 §6 goal exceeded; round 85 added `dsh-plugin-debugging`/`dsh-plugin-studio` with inert UI on host services `pluginManager`/settings) and design-system primitives ported from the reference in C2.1–C2.5 (round 93: atoms and all 204 icons from `deepseek-ai/deepseek-harness` @ `39163dd`, artifact at the end of the round 375 894 bytes), and round 94 (C2.2) brought `Tooltip` to a full reference port (placement-engine, `ShortcutKeys`, `input-modality`; artifact 387 613 bytes), and round 95 (C2.3) — the core of `Menu`/`MenuItemButton` (artifact 405 323 bytes), and round 96 (C2.4) — reference submenu page-layout, 200-ms hover grace and `MenuGroup`/`observeStickyMenuGroups` (artifact 415 972 bytes), and round 97 (C2.5) — reference `JsonBlock` and a dependency-free GFM subset `MarkdownText` (artifact 424 801 bytes), and rounds 98–101 — C2.6 submenu mechanics, C3.1 store-seats, C1.5 fallback routes and ownerProps plumbing (artifact 430 139 bytes), and round 102 (C4.1) — the shell chat/turn model (turn ordinal in `data-turn` and owner share), owner shares of three real render sites and chain election in the bridge (`select(ownerProps)`; `false` → empty DOM + `chain-unselected`); what remains is the upstream markdown stack (mdast/shiki/KaTeX/footnotes/streaming), renderer semantics, `hoc` nesting, `registerUpgrade` (WebSocket), owner props with functions without a callback bridge and the full chat-view; C1 (rounds 84–86) adds host HTTP routes of plugins (sidecar server + allowlist proxy, `connect-src` for opt-in frames; prefix routes, `routes` in status, MCP pseudo-tool filter and loopback-only policy with opt-in `--allow-lan-plugin-routes`) with leftovers (streaming, no authentication on plugin routes; `sessions`/`sessionProjections` services since round 87 (C1.1) — a snapshot with ≤ 5 s delay); but without the full design-system/React context of the shell/SlotMap leftovers (`hoc` nesting, renderer semantics, owner props with functions without a callback bridge and the full chat-view; chain election and owner shares of three real sites — in C4.1, round 102; store seats closed in C3.1, rounds 98–101; catalog/registration/kinds/winners/children/deferred inject closed in C1.3, round 91; host services `webServer`/`ctx.baseUrl`/`configForms` aligned with the reference contract in C1.4, round 92; `registerFallback` closed in C1.5, `registerUpgrade` — not; C-full ADR-040) |
| One binary | Rust binary size and build time are higher than a "bare" Node runtime |
| TUI-first | Some users expect a GUI; the Web UI has to catch up |
| Native sandbox | Different guarantees per OS; Windows is harder and later |
| Own session format | No direct compatibility with DSH; import — an adapter |
| Zero `unsafe` | Sometimes slower/more verbose than manual optimizations |

---

## 6. How we prove that it is "improved"

1. **Benchmarks** of size/startup/RAM in CI (artifacts + report).
2. **Escape suite** of the sandbox on macOS/Linux.
3. **Evals**: 20 tasks (search, editing, tests, refactoring) with success/cost metrics.
4. **Parity matrix** of capabilities against DSH 0.2.2-rc.2 — honestly, with `—` where we do not do it.
5. **Public report** "what is better and what we pay for it" after M6.

---

## 7. Impact on the plan

- M0–M2 do not change: core, loop, tools, TUI.
- M1: DeepSeek adapter — Anthropic Messages wire (verified, see [PROVIDER-VERIFICATION.md](PROVIDER-VERIFICATION.en.md)).
- M5: plugins — WASM + signed artifacts; sandbox native.
- M5b: Cordis compatibility — runtime pack, capability bus for builtins, conformance suite ([ADR-013](adr/013-cordis-compat.en.md)).
- M6: Web UI + `dshr serve`; desktop shell (Tauri) moves to T3.
- T3: Tauri, tray, auto-update, signing; comparison with DSH Desktop by §3 metrics.
