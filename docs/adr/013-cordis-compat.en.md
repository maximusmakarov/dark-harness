[Русский](013-cordis-compat.md) | English

# 013. Compatibility with npm/Cordis plugins alongside WASM

- **Status:** Accepted; sidecar prototype 13.11.2026, hot reload and client-half bridge 14.11.2026, regional slot mounting 14.11.2026 (round 76); confirmed by the owner 2026-11-12 (default modes: `cordis-sidecar`, UI bridge in T3, `postinstall` disabled)
- **Date:** 2026-11-12
- **Clarifies:** [ADR-002](002-plugin-abi.en.md) (its conclusion “not compatible with Cordis/npm” is revoked; the WASM tier and sidecar remain)
- **Affects:** ARCHITECTURE §13, PLAN §3.2/§5, ROADMAP M5b, IMPROVEMENTS §2.3/§5, LIMITATIONS §2.4

## Context

The requirement: **support for DSH npm/Cordis plugins is preserved**, while a new plugin system on WASM is added — and the user does not lose the strengths of Cordis/npm. The previous revision of the plan ([ADR-002](002-plugin-abi.en.md), ARCHITECTURE §13.5) explicitly rejected compatibility, so the decision is being revisited.

What is a DSH plugin (verified against the installed `0.2.2-rc.2`):

- **Host half** — an npm package exporting a Cordis plugin (`apply(ctx, config)` / class / function), mounted by a Loader line in the profile's `cordis.patch.yml`. The code runs in a shared Node process with full access to `fs`, `net`, `child_process`, `process.env` and any npm dependencies.
- **Client half** — a `dsh.client` declaration in `package.json` (platform `web`) and a built bundle in `exports["./client"]`; the browser Cordis Loader compiles them into a lazy CJS module table, UI slots are rendered by React.
- **Strengths** to preserve: the npm ecosystem, HMR and a fast edit loop, the rich object API `ctx.*` (services, events, waterfall hooks, fiber lifecycle), client UI extensions, TypeScript types.

Fundamental limitation: these properties are properties of **JS semantics**. They cannot be “ported” to WASM: the `ctx` object graph, `await` in hooks, ESM/CJS resolving, React/DOM — all of this requires a JS engine. Therefore compatibility and the WASM tier must coexist as **different runtimes under a common contract**, not as one universal format.

## Decision

### 1. One seam — four runtimes

`dshr-plugin` implements the `PluginRuntime` trait and a unified lifecycle (manifest → validate → resolve capabilities → instantiate → health-check → activate → replace/rollback → stop). Runtimes:

| Runtime | What it is | Trust | For whom |
|---|---|---|---|
| `native` | Crate + registration in the composition | full | built-in tools, providers |
| `wasm` | wasmtime component + WIT + capability-grants | limited | third-party tools/hooks without rebuilding |
| `cordis` | JS runtime: real `cordis` + real npm packages | as in DSH, but through the capability bus | existing DSH plugins, TS development |
| `external` | Sidecar over JSON-RPC / MCP | process in a sandbox | third-party servers, languages outside WASM |

All runtimes contribute to **one** registry (tools, hooks, commands, UI slots) and write to **one** audit log. A plugin of one runtime may call a tool of another — only through a host mediator, without direct linking.

### 2. Cordis runtime: execute, not emulate

`cordis` is a small MIT package. We **run it as is** (vendor the version) instead of rewriting its API in Rust: a rewrite would cause eternal drift and still would not run real packages.

Two executions, selected by profile:

- **`cordis-sidecar` — recommended first.** `dshr` starts its own runtime process (runtime pack: a vendored Node-compatible engine or system Node if found), inside — real `cordis` and real npm packages. Communication with the host — the same JSON-RPC as sidecar plugins; the process lives in a sandbox. Semantics match exactly, zero ABI work.
- **`cordis-embedded` — an option later.** A `deno_core` approach (V8 + node-compat shims) in a separate thread/isolate. Keeps “one binary”, but adds on the order of tens of MB and initialization time.

The base binary stays small: the runtime pack is a separate artifact with a hash and signature, installed on demand (`dshr runtime install cordis`) and only when the profile has JS plugins.

### 3. Node-builtins → capabilities (and this is strictly safer than DSH)

The same plugin code, but system calls go through our seams:

| Builtin | How it is served |
|---|---|
| `path`, `url`, `events`, `util`, `buffer`, `string_decoder` | pure JS (Node sources, MIT) — real semantics, requires no privileges |
| `fs`, `fs/promises` | host `ctx.fs`: sandbox policy, confinement to the workspace, read-before-edit, audit; `fs.watch` → host events |
| `child_process` | exec seam: approvals + sandbox; argc/argv outside the policy → a typed refusal |
| `net`, `http(s)`, `dgram` | deny by default; allow-list via capability-grant |
| `process` | filtered environment (secret redaction), without `dlopen`/`binding`; `process.exit` stops the plugin, not the host |
| `crypto` | RNG and keys stay on the host |
| other | `DSH_COMPAT_UNSUPPORTED` — explicit diagnostics, no silent degradation |

Result: an unported DSH plugin runs, but its `fs`/`net`/`exec` are **visible and constrained** — this is a security superset of DSH with the plugin code unchanged.

### 4. The `ctx` surface — contract `dshr:cordis-compat@1`

The shim package `@dshr/cordis-compat` implements DSH services on top of host-RPC: `tools`, `fs`, `shell`, `llm` (stream), `session`/log, `settings`, `storage`, `commands`, `approval`/`userQuestions`, `subagents`, `jobs`, `skills`, `mcp`, `web`. Configuration schemas (`Config`) are supported to the extent plugins need; unsupported items are in the compatibility matrix.

Compatibility is tied to the explicit DSH API profile `0.3.0-rc.4` from `crates/server/assets/vendor/dsh-api-profiles.json` (vendor reference; this used to say “DSH `0.2.x` API”), not to the dshr product version and not to its behavior: we aim for “the plugin loads and does its job”, not byte-for-byte parity of prompts and heuristics. An `engines.dsh` range is an advisory warning (intersected with the DSH API profiles, without blocking installation); only known missing host capabilities really block (`capability-blocked` with reason/missing/owner and an explicit `force:true`).

### 5. Client half: a bridge, not React compatibility

ADR-003 fixes Leptos for the Web UI, while DSH client plugins are React. We will not rewrite the shell in React, so the plugin UI is rendered in an **isolated iframe** and communicates with the shell via a typed `postMessage` bridge; React components and arbitrary injection into the shell DOM remain **out of scope**.

Status 14.11.2026 (round 76): **regional slot mounting is implemented** — a separate phase deferred in the first revision of §5. What has been done:

- **Eager mounting.** All halves are mounted at shell startup as hidden *registry* frames (one per plugin, in `inject` order, `immediately` halves first among roots). Therefore every slot region is known before a panel is opened — exactly the reason why choosing a region was previously impossible.
- **Iframe per slot.** For each registration (and for each occurrence of a repeating region: message, tool card, session row) a separate iframe `mode=slot` is created with the frame token, slot name, id and `context`. The bundle inside renders exactly this registration; `ctx.effect`/`inject` live together with the frame.
- **Full vocabulary.** The DSH `0.2.2-rc.2` slot catalog (116 keys `@deepseek-ai/dsh-client-ui-*`) plus legacy `panel`/`message.action` is laid out across 17 shell regions: `panel`, `sidebar.top`, `sidebar.footer`, `sidebar.session.action`, `settings.section`, `settings.icon`, `settings.action`, `message.action`, `tool.card`, `conversation.header`, `composer.actions`, `shell.leading`, `shell.bottom`, `shell.overlay`, `plugins.add`, `plugins.detail`, `approval.detail`; an unknown name — fallback to the plugin panel.
- **Protocol v1.2.** Frame token and mode in every message, `region` in `slots`/`resize`, `context` for repeating regions, an addressed response to `ctx.action` to the frame that asked.
- **Verification.** Node bridge harness (coverage of the entire catalog, slot mode, regions), server tests for `/host` validation, `scripts/plugin-smoke.py` — 82 checks in headless Chrome (slots by region, eager registry, dialogs, messages, theme, actions, reload).

What still is **out of scope**: React components (`render` builds the DOM itself), `ownerProps`/hooks/chain/hoc slot semantics of DSH, arbitrary injection into the shell DOM. This preserves the Leptos architecture and incidentally gives plugin UI isolation.

Since round 77 a half can bring **its own module table** with one classic script `dsh.client.runtime` (for example a bundled React 18): the bridge resolves `require(specifier)` from `window.__DSHR_MODULES__`, CSP stays network-free. Round 78 added a **tier B PoC**: `dsh.client.host_modules` — a shared host module runtime (React 18.3.1, one versioned immutable artifact per page, browser cache), so a half does not need to embed React into every frame. Round 79 added **C-lite**: React slot components on top of the host runtime, host-state/hooks (`useTheme`/`useSession`/`useSessions`), a partial `ctx.get('sessions')` service, a partial `@deepseek-ai/dsh-client-ui-primitives` shim and conformance with a real MIT plugin `@kt11/dsh-deepseek-balance` (without changes to the client half). This is still not full React compatibility: the full design-system, React context/shell state and SlotMap semantics remain the subject of the C-full tier per [ADR-040](040-react-client-half.en.md).

### 6. Distribution and reproducibility (both tiers)

- npm tarballs are pulled through a content-addressed store with a lock file and signature verification; transitive dependencies are resolved by our own npm-compatible resolver, not pnpm.
- Lifecycle scripts of packages (`postinstall` and others) are **not executed** by default: they are enabled by an explicit install flag, and this event goes into the audit log — otherwise CAS and signatures lose their meaning.
- WASM/OCI artifacts — by the same rules (hash, signature, version rollback, offline mirror).
- Conformance set: 8–12 real DSH plugins from npm, run in CI (nightly) on the matrix “loaded / tools invoked / hooks fired”.

## Consequences

**Pros**

- The npm/Cordis ecosystem, HMR and DX are preserved; WASM provides isolation for untrusted and portable code.
- One registry and one audit log for all tiers → tools are interchangeable, the Plugins UI is one.
- Better security than the reference: capability-mediated builtins and audit where DSH has full access.

**Cons and cost**

- The runtime pack is a new entity: download, hash verification, version, offline mode.
- Two engines = two bug surfaces; Cordis/Node API drift and V8/Node CVEs must be tracked.
- The client half is compatible at the bridge level: some DSH UI plugins will not work without adaptation.
- Estimate: `cordis-sidecar` — 12–18 ID; `cordis-embedded` — +10–15 ID; UI bridge — 8–12 ID (T3).
- The metric “one static binary ≤ 80 MB” remains for the base distribution; with the embedded runtime enabled the budget is revised (≤ 130 MB).

## Alternatives

- **WASM only (the previous ADR-002).** Rejected by the requirement: the ecosystem and DX that were asked to be preserved are lost.
- **Cordis compatibility only, without WASM.** Rejected: untrusted code retains full rights, there is no portable artifact.
- **Rewrite the Cordis API in Rust (without a JS engine).** Rejected: it is an object graph in JS; implementation = constant drift and incompatibility with real packages.
- **Native `.so`/`.dylib`.** Rejected: unstable ABI, zero isolation.
- **Client half on a React island with full slot compatibility.** Deferred: the cost is comparable to a separate frontend project and contradicts ADR-003.

## Implementation (13.11.2026)

`dshr-cordis`: a JS plugin runs as a separate `node` process, the bootstrap publishes `ctx.tool` through MCP stdio; if the `cordis` package is present, the real `Context.plugin` is used. The capability bus is minimal (`ctx.fs` in the workspace + grants, `exec`/`net` forbidden), no grant cache. This is a vertical slice, not the full 12–18-day scope of the ADR.

## Implementation of hot reload and the client half (14.11.2026)

**Live plugin set.** `ToolRegistry` became a shared handle (`Arc<RwLock<…>>` + a generation counter, `register`/`unregister`/`remove_prefix`/`register_all` on `&self`), so the registry can be changed under a running agent loop: sessions hold the same handle and see the new tool generation from the next call. `dshr_cordis::CordisManager` owns sidecar processes: `start`/`stop`/`reload`/`sync`, generation per launch, status with the last attempt's error, broadcast of lifecycle events. Stopping removes exactly the plugin's tools and kills the backend (`kill_on_drop`) after in-flight calls complete; reloading — a new process, plugin state is reset.

**Triggers.** A polling watcher (750 ms) in `dshr serve`: mtime/size stamps per package directory (excluding `node_modules`/`.git`/`target`) and for `profile.yaml`/`config.yaml`; a config change triggers `sync`, i.e. `plugin npm add/remove/enable/disable` are applied without a restart. Plus `POST /v1/plugins/reload` (`{name}` or all) for the UI and scripts. Disabled by `--no-watch-plugins`. The `tools.allowed`/`denied` filter applies to dynamic registrations too, otherwise a plugin would bypass the allowlist.

**Client half** follows §5 of this ADR: there is no React compatibility, there is a bridge.
- `dsh.client` (`platform: "web"`, `entry` or `exports["./client"]`) is discovered in the package directory; the path is canonicalized and must remain inside the package.
- The host page (`GET /v1/plugins/{name}/host`) runs in `<iframe sandbox="allow-scripts">`: opaque origin, CSP `default-src 'none'` blocks external network, the bundle is embedded as base64 and imported from a blob URL — the token and requests do not leave the shell. Since round 84, a frame that declares `host_modules` additionally gets `connect-src` to the server origin (C1: fetch to its own host routes); frames without `host_modules` stay network-free. `client.js` remains a separate route for debugging.
- The `window.dshr` bridge (protocol v1): `slots.register/remove/list`, `action(action,payload)`, `theme`, `log`; messages are marked with `ns`/`v`. The shell activates a slot, responds to `action` (`close`, `reload`) and shows plugin errors.
- Web UI: the Plugins panel shows client halves, their live status, a Reload button; the panel opens in a sandboxed iframe, deep link `?token=…&plugin=…`.

**What remains of the ADR scope:** React components and arbitrary DOM injection (deliberately out of scope), `ownerProps`/hooks/slot semantics, grant cache, `cordis-embedded`; the conformance set of 8–12 real plugins has been reached (n=11), host routes — partially (C1, round 84).

## Deepening the client half (14.11.2026, rounds 64–66)

The slice was brought from “one slot” to a working model of a DSH half, as far as the bridge without React allows:
- **Slots.** Registration accepts the reference form `{name, id, title, order}` and `ctx.slots.inject(ownerKey, factory)`; the shell builds tabs by slots (`order` order), switches `activate`, closes `deactivate` without losing registrations.
- **Lifecycle.** `ctx.effect` and `inject` groups are removed on `dispose` and frame unload; `immediately` halves are mounted hidden at startup in `inject` order, so their background effects live while the shell is open.
- **Delivery.** One file — inline base64 with a network ban in CSP. A multi-file bundle (detected by relative `import`/`require` or `dsh.client.bundle: "assets"`) is loaded from the capability address `/v1/plugins/{name}/asset/{capability}/…` (TTL 1 hour, confined to the package), CSP allows only the server origin; the token does not get into the frame.
- **Host actions.** `ctx.action` executes `close`, `reload`, `compose` (insert into the prompt), `notify` (status line); the result is returned to the plugin.
- **Reload.** After a supervisor reload the shell bumps the frame version, and an open panel picks up the new bundle without reopening.
- **Verification.** Node bridge harness in `cargo test`, server tests for the capability mode and `scripts/plugin-smoke.py` — 28 checks in headless Chrome (slots, resize, theme, actions, eager frame, multi-file and module-table bundles, hot reload). Replica `replica-diff` estimate for the client half: **98.0/100, must 12/12** (`docs/replica/client-half-parity.md`).

Closed in round 76: regional slot mounting (see the next section).
Closed in round 77: the preliminary enabler `dsh.client.runtime` — the half brings its own module table (including a bundled React), see §5 and [ADR-040](040-react-client-half.en.md).
Remaining: full React compatibility (full design-system, React shell context, SlotMap semantics — **C-full tier** per [ADR-040](040-react-client-half.en.md), a decision is pending; tiers A, B-PoC, C-lite are already implemented), `dsh.client.external`. Plugin host routes were closed partially in round 84 (**C1**: sidecar-proxy with allowlist, CORS, limits) and round 86 (prefix routes, status, MCP pseudo-tool filter, loopback-only LAN policy); the `sessions`/`sessionProjections` services were closed by a snapshot in round 87 (C1.1), seat-inject/generators/configForms were closed in round 89 (C1.2), streaming — remains, the conformance set of real packages reached n=11 (goal 8–12). The slot contract was moved to the generated DSH catalog in round 91 (C1.3); webServer/configForms/baseUrl were aligned with the reference in round 92 (C1.4); design-system atoms and 204 icons were ported from the reference in round 93 (C2.1), the full Tooltip — in round 94 (C2.2), Menu per the reference core — in round 95 (C2.3), submenu page-layout and MenuGroup — in round 96 (C2.4), JsonBlock/the MarkdownText subset — in round 97 (C2.5); submenu mechanics, store-seats, fallback routes and ownerProps — in rounds 98–101 (C2.6/C3.1/C1.5), the chat/turn model and chain election — in round 102 (C4.1).

## Regional slot mounting (14.11.2026, round 76)

The phase that in §5 was called separate: “eager mounting of all halves and an iframe per slot is needed”. Implementation:

- `crates/cordis/src/bridge.js` — protocol v1.2, table `DSH slot key → region` for all 116 catalog keys (+ `panel`/`message.action`), modes `registry`/`slot`; in slot mode the frame renders the requested registration itself with `props.context` and reports `resize`/`error`; in registry mode it publishes registrations with regions.
- `crates/cordis/src/client.rs` — `FrameSpec`/`FrameMode`, the host page embeds `window.__DSHR_FRAME__` (plugin, frame token, mode, slot/id/context, theme).
- `crates/server/src/lib.rs` — `/v1/plugins/{name}/host` accepts `frame`/`mode`/`slot`/`id`/`context` with validation (400 on garbage); CSP and inline/capability delivery are unchanged.
- `crates/web` — shell: a hidden registry frame per half (eager, `inject` order), one iframe per slot in 17 regions (`SlotRegion`/`SlotFrame`/`RegistryFrames`/`PanelRegion`), the `panel` region keeps tabs, dialogs mount/unmount their regions, the theme is broadcast to all frames, `resize` sets the height of a specific frame, `reload` bumps the version of all frames of the plugin, the response to `ctx.action` goes to the sender.
- Checks: `crates/cordis/tests/bridge_harness.mjs` (69 checks, including catalog coverage), `crates/server/tests/plugins_live.rs` (host request validation), `scripts/plugin-smoke.py` (45 checks in headless Chrome), `cargo test`/`clippy` green.

Cost and boundaries: each half is executed once in a registry frame and again in each of its slot frames (isolation is paid for by reloading the bundle — this is a recorded consequence of the “iframe per slot” model); there is still no React compatibility, `render` receives a container and builds the DOM itself.
