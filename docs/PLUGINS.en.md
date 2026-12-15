[Русский](PLUGINS.md) | English

# Plugins: WASM and sidecar

## WASM

Two ABIs are supported: the legacy core module on wasmi (`dshr.wasm.v1`, JSON through packed `ptr<<32|len`) and the component on wasmtime (`dshr:plugin@1.0.0`, WIT, strings through canonical ABI). The host detects the type from the binary automatically; signature and sha256 are verified identically for both.

A plugin is a `.wasm` + YAML manifest in `~/.dshr/plugins` or `<cwd>/.dshr/plugins`.

```yaml
name: echo
description: Echo plugin
wasm: echo.wasm
# optional: sha256: <hex SHA-256>
# optional signature block, written by `dshr plugin sign`:
# signature: <hex Ed25519 signature>
# signer: <hex Ed25519 public key>
```

### Component model (WIT)

```wit
package dshr:plugin@1.0.0;
world plugin {
    export list-tools: func() -> string;
    export call-tool: func(name: string, arguments: string) -> string;
}
```

`list-tools` returns JSON `{"tools":[...]}`; `call-tool` receives the tool name and JSON arguments, returns JSON `{"content":"...","isError":false}`. The component runs on wasmtime with an empty WASI context (no preopens, args, env, or network), fuel 10M, and a 64 MiB memory limit. A ready example is `crates/wasm/tests/guest`, the fixture is `crates/wasm/tests/fixtures/wit_plugin.wasm`; build with: `cd crates/wasm/tests/guest && cargo component build --release`.

### Legacy core ABI

ABI `dshr.wasm.v1`:

| Export | Signature | Purpose |
|---|---|---|
| `memory` | — | guest memory |
| `list_tools` | `() -> i64` | JSON `{"tools":[{name,description,inputSchema}]}` |
| `call_tool` | `(i32, i32) -> i64` | JSON `{"content":"...","isError":false}` |
| `alloc` | `(i32) -> i32` | optional; get a buffer for the JSON request |

The result is packed as `ptr << 32 | len`; the host reads UTF-8 from `memory`.

Properties:
- no host imports, WASI, or network — computation only;
- optional `sha256` check from the manifest;
- optional Ed25519 signature (`sha256` does not replace authorization: the signature binds the content and plugin name to a trusted key);
- fuel limit 10M instructions, memory cap 64 MiB;
- tools get names `wasm__<plugin>__<tool>`;
- the module is instantiated on every call (isolation, but no state caching).

## Signing WASM plugins

The signature covers the message `dshr.wasm.v1\n<name>\n<sha256 wasm>`: renaming the plugin or swapping the `.wasm` breaks verification. Trust is configured only via config, never the manifest:

```yaml
plugins:
  trusted_keys:
    - <hex Ed25519 public key>
```

```sh
dshr plugin keygen --out ~/.dshr/plugins.key   # печатает публичный ключ
dshr plugin sign ~/.dshr/plugins/echo.yaml --key ~/.dshr/plugins.key
dshr plugin verify ~/.dshr/plugins/echo.yaml   # берёт `signer` из манифеста
dshr plugin verify ~/.dshr/plugins/echo.yaml --key <hex public key>
```

Loader behavior (fail-closed): a non-empty `trusted_keys` requires a signature on every plugin; an unsigned plugin, a signature from an untrusted key, or a signature when the key list is empty are rejected. The private key is a 32-byte hex string, and `keygen` writes the file with `0600` permissions on Unix.

## WASM hot reload

`WasmManager` watches `<home>/plugins` and `.dshr/plugins` (manifest/`.wasm` fingerprints), re-registers `wasm__*` tools on change; `POST /v1/plugins/reload` synchronizes WASM and Cordis, with `wasm_tools` in the response.

## Cordis grants

`plugins.cordis[].grants.read/write` extend `ctx.fs` access beyond the workspace (paths relative to the root); `ctx.exec`/`ctx.net` remain disabled.

## Cordis audit

Every call to `cordis__<plugin>__<tool>` appends a line to `<home>/cordis/audit.jsonl` (time, plugin, tool, ok, error).

## Cordis / npm (sidecar)

JS plugins run in a separate `node` process; bootstrap publishes their `ctx.tool(...)` as an MCP server, so tools go through the existing pipeline. If there is a `cordis` package next to the plugin, a real `Context` is created and `ctx.plugin(plugin)` is called; otherwise `plugin.apply(ctx)` is called directly.

```yaml
plugins:
  cordis:
    - name: demo
      entry: plugins/demo.mjs   # файл или каталог пакета, относительно workspace
      env: {}
```

```js
export default {
  apply(ctx) {
    ctx.tool({
      name: "echo",
      description: "Echo",
      inputSchema: { type: "object", properties: { text: { type: "string" } } },
      handler: (args) => `echo:${args.text}`,
    });
  },
};
```

Tools get names `cordis__<plugin>__<tool>`. Capability bus: `ctx.fs` is limited to the workspace root, `ctx.exec` and `ctx.net` throw an error; there is no env inheritance, variables are set explicitly. `DSHR_NODE` overrides the node binary, `DSHR_CORDIS_ROOT` overrides the root (set automatically). If `DSHR_NODE` is not set, the sidecar takes `node` from the installed runtime pack (see below), otherwise from PATH. There is no grant cache: each sidecar launch gets grants fresh from config.

## npm resolver and content-addressed store

`dshr plugin npm add <spec>` does not call `npm`: the package is installed by its own resolver from the `dshr-npm` crate.

- **Registry**: packument requests to `DSHR_NPM_REGISTRY` (default `https://registry.npmjs.org`) with `Accept: application/vnd.npm.install-v1+json`, cache in `<home>/npm/registry`; when the network is unavailable, the cache is used.
- **Specs**: `name`, `name@range`, `@scope/name@range`, dist-tags (`latest`, `beta`); npm range notations are supported — spaces (`>= 2.1.2 < 3.0.0`), hyphen ranges (`1.2.3 - 2.0.0`) and unions (`^1 || ^3`).
- **Graph**: transitive `dependencies`; a compatible version is reused (hoisting into `node_modules`), a conflicting one is nested under `node_modules/<dependent>/node_modules`; `optionalDependencies` are best-effort with `include_optional`, `devDependencies` are ignored.
- **Store**: tarballs are verified by `dist.integrity` (SRI sha512, sha1 fallback) and unpacked once into `<home>/npm/cas/<digest>/`; the tar archive is cached in `<home>/npm/cache/tarballs`. Unpacking rejects absolute paths, `..`, links escaping the package, and special files; the ceiling is 512 MiB.
- **Materialization**: packages are not symlinked but laid out with hard links (fallback: copy). Node resolves a symlink to the real path, so a symlink in the store broke dependency imports from inside the package — the same problem pnpm solves with separate `node_modules` in the store.
- **Lock**: `<install dir>/dshr-npm-lock.json` (`lockfileVersion`, `roots`, exact versions, integrity, paths); `dshr plugin npm update` re-resolves dependencies from `package.json` and rewrites the lock.
- **No lifecycle scripts**: package `preinstall`/`postinstall`/`install` are not executed.

Limitations: `peerDependencies` are not installed (npm ≥ 7 installs them itself), and `workspace:^`/`link:…`/`file:` specs are rejected with an explicit error — sloppily published packages do have such dependencies.

### Host packages `@deepseek-ai/dsh-*`

The sidecar installs a Node resolve hook that substitutes known host packages with built-in shims before importing the plugin:

- `@deepseek-ai/dsh-tools` — `defineTool` (normalizes `parameters` into JSON Schema), `projectToolSchema`, `ToolArgsError`, `ToolContextUnavailableError`, `TOOL_ABORTED_BEFORE_DISPATCH`;
- `@deepseek-ai/dsh-llm` — `createUserMessage`, `createAssistantMessage`, `createSystemMessage`, `createDeveloperMessage`, `createToolResultMessage`, `createMessage`;
- `@deepseek-ai/dsh-error` — `HarnessError`;
- `@deepseek-ai/dsh-brand` — `brandString`.

Unknown `@deepseek-ai/dsh-*` packages are not shimmed yet and produce an explicit resolution error: an honest refusal is better than a wrong export. `file:`/`git+` specs are served by the previous path through the npm binary (`DSHR_NPM`).

## Runtime pack (Node for sidecar)

So that the sidecar does not depend on the system Node, dshr installs a "runtime pack" — an unpacked engine with a pinned sha256:

```sh
dshr runtime install node@22.11.0 \
  --from https://nodejs.org/dist/v22.11.0/node-v22.11.0-darwin-arm64.tar.gz \
  --sha256 <hex из SHASUMS256.txt>
dshr runtime list [--json]
dshr runtime use node@22.11.0
dshr runtime remove node@22.11.0
```

Layout: `<home>/runtimes/<engine>/<version>/` plus `receipt.json`; the active version is the `<engine>/current` file. Binary selection order: `DSHR_NODE` → active `node` pack → `node` from PATH. If nothing is found, the sidecar warning includes a hint about `dshr runtime install`.

Installation is fail-closed: `--sha256` is required; an optional Ed25519 signature (`--signature <hex> --public-key <hex>`) is verified over the archive bytes before unpacking; unpacking rejects absolute paths, `..`, symlinks escaping the pack, and special files, limits the unpacked size to 2 GiB, and is atomic (staging directory + rename), so a failed install does not leave a half-installed pack. `--from` accepts a local `.tar.gz`/`.zip` (offline; the container is detected from archive bytes) or `https://` (downloaded content is cached in `<home>/cache/runtime`). The first installed version becomes active; reinstalling the same version requires `--force`.

Windows Node distributions are shipped as `.zip` (since round 221 the pack supports this container too: the `node@24.21.0` pin is described for `windows-x64`/`windows-arm64`, and `node.exe` is at the pack root); symlinks inside the pack are supported on Unix — on Windows they are rejected.

## Node runtime pack

The Cordis sidecar no longer requires a system `node`: if `DSHR_NODE` is not set and the pack is not installed, `ensure_node` downloads the pinned Node **24.21.0** once (macOS/Linux, arm64/x64) from `nodejs.org` and verifies sha256 from `runtime.rs` (`bed7eea…`, `1462cb3…`, `724282c…`, `6e1db87…`), then unpacks it into `<home>/runtimes/node/24.21.0` and makes it active. The log sign is: `dshr: installed node 24.21.0 runtime pack at …`. Windows (zip distribution) continues to use the system `node`. To disable auto-download: `DSHR_RUNTIME_AUTO=0`; on a network error the sidecar falls back to `node` from PATH with a warning.

## Compatibility with DSH host plugins

Real DSH plugins import host packages (`@deepseek-ai/dsh-tools`, `@deepseek-ai/cordis`) and rely on the reference `ctx` surface. Since round 119 the sidecar covers this:

- **Packages**: `dshr plugin npm add` installs `peerDependencies` (host packages) too, so imports like `import { defineTool } from '@deepseek-ai/dsh-tools'` resolve from the plugin tree. Peers are host singletons: they are installed at the top level, a conflicting copy is skipped with a warning, and an unavailable peer does not fail the install (third-party plugins often pin a peer to an unpublished host version). Graph limits (1500 packages, depth 64) guard against peer cycles with a clear error instead of hanging.
- **`ctx` surface**: `effect` (disposers), `on`/`emit` (plugin events), `provide` + `get` (services), `tools.register`/`tools.list`, `systemPrompt.section`, `sandbox.confine`, `config` and resolution of a **named** `export const Config` (schema defaults) — `apply(ctx, config)` receives config as in Cordis. Since round 121 the `agents` service is a **bridge to the host agent tree**: the server publishes `/v1/internal/agents` (`LiveAgent`: id, session, parent, root, depth, title, model, started_at, monotonic revision), the sidecar polls it every 2 s and gives plugins `list()`, `roots()`, `get(id)`, `isOwnedBy(id, owner)`, `rootOf()`, `resolveName()`, `getProvider()`, plus `agent/created`/`agent/disposed` events on delta. Metadata only: no prompts and no model output cross the bridge. The `commands` service (rounds 121–123) is a plugin slash-command registry (`register`/`list`/`get`/`run`); each command is published to the agent as a `cmd__<plugin>__<name>` tool, available over HTTP (`GET /v1/commands`, `POST /v1/commands/{name}`) and in the TUI as `/name args` (with `/help` for the command list). The `settings` service (round 122) is a layered namespace registry (schema defaults → composite `base` → user layer), persisted in `<home>/cordis/settings.json`, with an API `register`/`describe`/`get`/`update`/`replace`/`mutate` plus `watch` on a scope; `configure({auto})` fixes the auto-page policy (`autoGenerate` in `describe()`, round 224), and since round 239 the descriptor reaches Web Settings: the `__dshr_settings` control tool and `/v1/plugin-settings` render the generated page — fields from schema, secret fields write-only, writes with a revision-fence. Since round 242 (C5.6d) the legacy document `<home>/cordis/settings.yaml` is imported once before the sidecar starts: JSON always wins, the source is renamed to `settings.yaml.imported`, broken YAML is logged and does not block plugins. Since round 120 a `subagents` service was added (`list`/`getProvider`/`registerProvider` + `subagent/provider-*` events): it is a provider registry, not a runtime — the agent tree lives in the host, so `start`/`startActivation` are intentionally absent, and plugins degrade according to their own duck-type checks. Config forms are created lazily (never `undefined`), because plugins read `.writable` without a null check.
- **Tool shape**: `addTool` accepts both the dshr form (`inputSchema`/`handler`) and the host form (`parameters`/`execute` from `defineTool`).

The matrix for all 11 plugins in the set is in [CONFORMANCE.md](CONFORMANCE.en.md) (captured by `scripts/conformance.py`). Verified on a real plugin: `dsh-remote@1.2.0` (59 packages after peers) loads and registers 21 `rw_*` tools; calling `rw_info` via MCP returns its actual text ("No host + workspace configured — call rw_connect…"). `dsh-mnemon@0.5.46` activates, publishes its own slots, and verifies shadow registrations via `ctx.slots.subscribe`/`getVersion` — the `subagents` service and `configForms` are in the shim, so that degradation is gone.

## Plugin route boundaries

Plugin routes are authenticated like the reference WebServer ([ADR-052](adr/052-plugin-route-auth.en.md)):
`webServer.register`/`registerUpgrade`/`registerFallback` carry `auth`
(`required` by default, `anonymous`, `deny`; a function selector cannot cross the
sidecar boundary and is treated as `required`). The `required` policy accepts the
shell's normal credentials (bearer/cookie) or the per-frame capability that the
frame bridge adds to same-origin `fetch`/`XMLHttpRequest` as
`x-dshr-frame-token`, and to `WebSocket`/`EventSource`/`sendBeacon` as the
`__dshr_frame_token` query parameter (the proxy strips it before the sidecar).
The capability is scoped to one plugin, lives for 30 days and dies with the
server process; the `OPTIONS` preflight is handled before the check.
`Origin: null` without a capability gets **401**, a foreign origin gets
**403 `cross-origin plugin request`**. Fetch inside a plugin's blob Worker is
not wrapped; `anonymous` routes are reachable from a sandboxed iframe of any
page — do not put secrets there. The loopback-only policy remains
(`--allow-lan-plugin-routes` is opt-in).

## Services matrix

What the sidecar provides to plugins via `ctx.get('<name>')` / `ctx.<name>`. "Honest stub" means: the service exists, returns an empty/refusal result, and does not pretend data is available.

| Service | Status | What it provides |
|---|---|---|
| `sessions`, `sessionProjections` | works | server session snapshot + live feed (C1.1/C5.3) |
| `configForms` | works | lazy forms, relay to the server store (C1.2/C5.6) |
| `pluginManager` | works | facade over `/v1/plugins/*` (C5.5) |
| `webServer` | works | plugin loopback routes, server proxy (C1) |
| `slots`, `locale` | works | slot registry / bridge locale (C-lite) |
| `agents` | works | bridge to the host agent tree (`/v1/internal/agents`) |
| `settings` | works | `register(ns, schema, {base, applies})`, layers defaults → base → user, persistence `<home>/cordis/settings.json` (C5.6a, round 224): a plugin's `Config` is its namespace under the package name, the value goes to `apply(ctx, config)`, `configure({auto})` sets `autoGenerate` in `describe()`; C5.6c (round 239): `__dshr_settings` + `GET/POST /v1/plugin-settings` + generated page in Settings (fields from schema, secret fields write-only, revision-fence); C5.6d (round 242): legacy `settings.yaml` is imported before the sidecar starts (`.imported`, JSON wins) |
| `commands` | works | registry + `cmd__*` tools + `/v1/commands` + TUI `/name` |
| `subagents` | works (registry) | providers + events; `start`/`startActivation` absent by design |
| `loader` | honest stub | `loaded: true`, `await()` — no-op |
| `profileContext` | honest stub | profile, `cwd`, home |
| `workspaceRegistry` | works | paths from `/v1/internal/host-info` + current root |
| `sessionPersistence` | read-only | `stat`/`list`/`open(read)` from the host snapshot; `create`/`write`/`append` rejected, `flush`/`close` — no-op — the host owns the journal |
| `sessionQuery` | read-only | `list`/`search` by id/title from the same snapshot; refresh ≤ 5 s |
| `agentPresets` | works | `key`/`label`/`role`/`description` from host-info |
| `pluginPackages` | works | `name`/`enabled` of Cordis plugins from host config |
| `jobs` | works | list/get/output/kill via `/v1/internal/jobs`; processes belong to the host `JobManager` |
| `credentials` | honest stub | empty: there is no keyring in the sidecar (secrets live in the host) |
| `approval` | honest stub | fail-closed `deny`: there is no one in the sidecar to ask |
| `agentDefaultModel` | works | `provider`/`model` of the active route from host-info |
| `llm` | works | `stream(options)` goes through `/v1/internal/llm/stream` (NDJSON), `registerAdapter` — local; input — text/thinking/image/tool-call/tool-result, `tools` are converted to ToolDef |
| `conversation` | read-only | `list`/`get`/`messages` from the host snapshot; `messages` — synthetic log (usage/title/request-context), without message text |
| `fs` | works (grants) | read/write/`readdir` within the workspace + grants |
| `exec`, `net` | refused | the capability bus throws an error |
| `skills` | works (providers) | `registerProvider(factory)` → control object `{invalidate}`; bodies are loaded via `__dshr_skills` (ADR-050) |

`agentPresets`, `agentDefaultModel`, `workspaceRegistry`, and `pluginPackages` read `GET /v1/internal/host-info` (internal token): presets, default preset, active provider/model, workspaces, and the Cordis package list. `sessionPersistence`/`sessionQuery` read `/v1/internal/session-snapshot`, `jobs` — `/v1/internal/jobs` (list/output/kill), `llm.stream` — `/v1/internal/llm/stream` (NDJSON; text/thinking/image/tool input). All snapshots are refreshed in the sidecar at least once every 5 seconds.

Skill providers (round 223, [ADR-050](adr/050-plugin-skill-providers.en.md)): `ctx.skills.registerProvider(factory)` is called lazily, `factory(control)` returns `{name, list, get}`; the host fetches candidates with the `__dshr_skills` control tool, and bodies only when the model actually loads a skill. Boundaries: `control.signal` is not passed, `invalidate()` is a no-op (the host rereads the catalog on plugin events), per-agent providers are not bridged.

## Cordis hot reload

The plugin set is a live set, not a snapshot at startup. `dshr serve` brings up `dshr_cordis::CordisManager`: it owns sidecar processes and keeps the serving tool registry (`ToolRegistry` — a shared mutable handle) in line with the config. Reload = stop the sidecar (remove its tools from the registry, the process finishes after in-flight calls) and start a new process with a new generation.

Triggers:

- **File watcher** (enabled by default in `serve`, interval 750 ms): walks the plugin package directory (skips `node_modules`, `.git`, `target`) and compares mtime/size; editing plugin code reloads only that plugin. It also watches `profiles/<profile>/profile.yaml` and `<home>/config.yaml`.
- **Config**: `plugin npm add/remove/enable/disable` (including from the Web UI) change the config; the watcher reconciles — new plugins start, removed ones stop, changed ones (entry/env/grants) restart, without restarting the harness.
- **HTTP/UI**: `POST /v1/plugins/reload` `{ "name": "demo" }` or `{}` for all; the Reload button in the Plugins panel.

Status: `GET /v1/plugins/status` — `plugins` (`name`, `enabled`, `running`, `generation`, `tools`, `routes` (live host routes C1), `started_at`, `error`) and `wasm` (latest discovered WASM plugins: `name`, `tools`, `enabled`). A startup error is remembered in the status, and a retry happens on the next change or Reload. To disable the watcher: `dshr serve --no-watch-plugins`.

Semantics to keep in mind in a plugin: a reload is a new process, so the plugin's in-memory state resets; tools that are already executing finish on the old process. Tools beyond `tools.allowed`/`tools.denied` are not registered (the filter applies to dynamic registrations too).

## Client half (dsh.client)

Metadata is DSH-compatible: `dsh.client` in `package.json` plus a `./client` export.

```json
{
  "name": "@acme/demo",
  "main": "index.mjs",
  "dsh": { "client": { "platform": "web", "entry": "client.js", "immediately": false, "inject": [] } },
  "exports": { "./client": "./client.js" }
}
```

`entry` (or `exports["./client"]`, keys `browser`/`import`/`default`/`require`) must point to a file inside the package; `platform` supports only `web`. The client bundle is an ES module that receives the bridge on activation:

```js
export default function activate(ctx) {
  ctx.slots.register(
    { name: "sidebar.footer.action", id: "demo-footer", title: "Demo", order: 10 },
    (element, props) => { element.textContent = `theme: ${props.theme}`; },
  );
  ctx.effect(() => {
    const timer = setInterval(refresh, 5000);
    return () => clearInterval(timer);
  });
  ctx.onTheme((theme) => document.body.dataset.theme = theme);
  ctx.action("reload").then((result) => ctx.log("reload:", result.ok));
}
```

The registration shape matches the reference: `{ name, id, title, order }` and `ctx.slots.inject(ownerKey, () => ctx.slots.register(...))` — group registrations are removed together, and `ctx.effect(factory)` returns a disposer and belongs to the frame too. The legacy shape `{ slot, render }` is accepted too.

### Slots and regions

A slot name is a key from the DSH slot dictionary; the shell maps it to a **region** of its layout and mounts **a separate iframe per registration** there. React is not needed: `render(element, props)` receives a container and builds the DOM itself. The full DSH dictionary (116 keys of the `@deepseek-ai/dsh-client-ui-*` catalog version 0.2.2-rc.2) is mapped to regions; an unfamiliar name is mounted into the plugin panel (fallback, as before).

| Region | Where in the shell | DSH key examples |
|---|---|---|
| `panel` | plugin panel (tabs) | `panel`, `main`, `conversation.view`, `contextMenu.content`, `rightbar`, `deliverables.*` |
| `sidebar.top` | top of the left column | `sidebar.workspaces`, `sidebar.brand.mark`, `sidebar.brand.name`, `sidebar.toggle.badge` |
| `sidebar.footer` | bottom of the left column | `sidebar.footer.action`, `sidebar.settings`, `sidebar.panellist*`, `sidebar.workspaces.session.menu.item` |
| `sidebar.session.action` | session row | `sidebar.session.action`, `sidebar.session.row.trailing/leading/hover`, `sidebar.workspaces.session.row.action` |
| `settings.section` | Settings dialog body | `settings.section`, `settings.general.item`, `settings.header`, `settings.models.sign-in`, `settings.plugins.tab` |
| `settings.models.card` | provider card on the Models tab (keyed by route) | `settings.models.provider-card` |
| `settings.models.footer` | bottom of the Models tab, after the list and Add | `settings.models.footer` |
| `settings.icon` | Settings navigation | `settings.section.icon` |
| `settings.action` | Settings footer | `settings.action`, `settings.close` |
| `message.action` | under a message | `message.action`, `conversation.chat.assistant-actions`, `conversation.chat.turnTail`, `conversation.chat.user.before`, `conversation.user.text.node` |
| `tool.card` | under a tool card | `tool.call.toolview`, `tool.call.images`, `tool.view.cordis` |
| `conversation.header` | chat header | `conversation.header`, `conversation.session.header.actions`, `.lineage`, `.utilities`, `.corner`, `.views.actions` |
| `composer.actions` | input row | `conversation.input.right/left/activity/model/...`, `conversation.composer*`, `conversation.plan-review.actions` |
| `shell.leading` | left edge of the header | `shell.leading`, `settings.launcher*`, `settings.trigger` |
| `shell.bottom` | bottom bar | `shell.bottom`, `shell.quota-notice`, `workspace.toast` |
| `shell.overlay` | fixed overlay above the shell | `shell.overlay` |
| `plugins.add` | Plugins dialog (above the list) | `plugins.add.actions` |
| `plugins.detail` | Plugins dialog (bottom) | `plugins.detail.*`, `plugins.tab`, `plugins.item`, `plugins.row.config`, `plugins.bundle.*` |
| `approval.detail` | approval dialog | `conversation.approval.detail` |

Repeating regions (`message.action`, `tool.card`, `sidebar.session.action`) are mounted for each occurrence and receive `props.context`:

```js
ctx.slots.register(
  { name: "conversation.chat.assistant-actions", id: "copy" },
  (element, props) => {
    element.textContent = `message #${props.context.index} (${props.context.role})`;
  },
);
```

- message — `{index, role}`; tool card — `{index, role: "tool"}`;
- session row — `{session}`; panel card — `{}`; a registration without context — `null`.

### How frames are mounted

- **Eager registry**: at startup the shell mounts one **hidden** iframe per half (in `inject` order; `immediately` halves come first among roots). These frames publish registrations and their regions — so the panel, sidebar, and dialogs know about slots before the panel is opened.
- **Slot frame**: for each registration (and each occurrence of a repeating region) the shell creates a separate `mode=slot` iframe with `slot`/`id`/`context`; the bundle in it renders exactly that registration. Frames of always-visible regions are mounted at startup; panel frames — when the panel opens, dialog frames — when the dialog opens, repeating ones — together with the row.
- `ctx.effect` and `inject` groups live with the frame: closing a panel/dialog removes its frames (registrations in the registry frame are preserved).
- Theme: the initial one comes in the URL, then the shell broadcasts it to all frames (`onTheme`), no reload needed.
- `resize`: after render (and on window resize) the bridge sends the height, the shell sets the frame's inline-height (24…640 px).
- `reload`: all plugin frames reload the bundle (`v` changes in the URL), the panel stays open.

The bridge (`window.dshr`) in the isolated iframe:

- `ctx.name`, `ctx.theme`, `ctx.protocol === 1`, `ctx.onTheme(listener)`;
- `ctx.slots.register(entry, render)`, `inject(ownerKey, factory)`, `remove(id)`, `list()`; `render(element, props)` receives the slot container (React is not needed);
- `ctx.effect(factory)` — resources with cleanup, removed on `dispose`/unload;
- `ctx.action(action, payload) -> Promise<{ok, result?, error?}>`; the shell performs `close` (close the panel), `reload` (reload the plugin and all its frames), `compose` (`payload.text` — insert into the input field), `notify` (`payload.message` — status line); an unknown action returns `ok: false`;
- `ctx.log(...)` — a line into the shell console.

`postMessage` protocol v1.2: iframe → shell `ready`, `slots`, `action`, `resize`, `error`, `log`; shell → iframe `theme`, `action-result`, and also `activate`/`deactivate` for the registry frame (compatibility). All messages are tagged with `ns: "dshr-client"` / `ns: "dshr-shell"`, `v: 1`, the plugin name, the frame token (`frame`), and the mode (`mode: "registry"|"slot"`). In `slots` and `resize`, `region` comes along; in `ready` — the bundle's readiness.

Bundle delivery — two modes:

- **inline** (default for a single file): the bundle is embedded base64 and executed from a blob URL, CSP forbids any network requests, the iframe origin is opaque;
- **assets** (automatically if the bundle has relative `import`/`require`, or `dsh.client.bundle: "assets"`): the host page gets a one-time capability `/v1/plugins/{name}/asset/{capability}/…` (TTL 1 hour), the module graph is loaded by relative imports along that path, CSP allows only this origin.

### Own UI stack inside a slot (`dsh.client.runtime`)

React is not exposed to the plugin from the shell (the shell is Leptos, ADR-003/ADR-013 §5), so inside a slot use one of two:

- **vanilla DOM** — `render(element, props)` receives a container, then `innerHTML`/`createElement`/templates;
- **own UI stack bundled in** — Preact, Lit, Solid, Vue, Svelte, or **React**: the iframe dictates nothing if the library is baked into the bundle itself.

Legacy bundles built for the reference module table (`require("react")`, `__ModuleLoader__.load({id, factory})`) can bring their own module table as a single classic script via `dsh.client.runtime`:

```json
{
  "dsh": { "client": {
    "platform": "web",
    "entry": "client.js",
    "runtime": "runtime.js"
  } }
}
```

`runtime.js` executes **before** the bundle in the same sandboxed document and can publish `window.__DSHR_MODULES__`; `require(specifier)` in the bundle resolves the id from that table, an unknown id fails with an explicit error. For React it looks like this:

```js
// runtime.js: плагин несёт React 18 UMD + свой мини-шим jsx-runtime
window.__DSHR_MODULES__ = {
  react: window.React,
  "react-dom/client": window.ReactDOM,
  "react/jsx-runtime": { jsx: (type, props, key) => React.createElement(type, { ...props, key }) },
};
// client.js: module-table бандл
window.__ModuleLoader__.load({ id: "@acme/react", factory(require) {
  const React = require("react");
  const { createRoot } = require("react-dom/client");
  return { inject: ["slots"], apply(ctx) {
    ctx.slots.register({ name: "panel", id: "react" }, (el) => {
      createRoot(el).render(React.createElement("h1", null, "hello from React"));
    });
  } };
} });
```

Runtime rules: package-relative path (confinement like the bundle), classic script (not ESM), ≤ 8 MiB, content containing `</script>` is rejected (400), CSP stays network-free, there is no separate signature for the runtime (it is part of the plugin package). Each frame loads the runtime again — that is the price of isolation. Verified on React 18.3.1: rendering, `useState` interactivity, and `ctx.onTheme` work (round 77).

### Plugin host HTTP routes (C1)

The host half can serve its own HTTP routes — that is how real plugins get data (for example, the balance card calls its own `/dsh-balance/deepseek`):

```js
export function apply(ctx) {
  ctx.inject(["webServer"], (scope) => {
    scope.webServer.register({
      name: "my-route",
      kind: "exact",
      path: "/my-plugin/data",
      handler: async (req, res) => {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ ok: true }));
      },
    });
  });
}
```

How this works in dshr:

- the sidecar starts a **loopback-only** HTTP server (`127.0.0.1`, random port) with a per-process token; bootstrap provides `ctx.inject(['webServer'])` and `webServer.register({ name, kind, path, handler })` with regular Node `(req, res)`; `credentials.resolve(name)` reads a value from the environment (keys never reach the browser);
- the Rust server proxies **only paths from the live allowlist** (exact-match, `kind: "exact"`), does not allow registering reserved prefixes (`/v1`, `/dshr`, `/openapi`, UI assets), limits the request body to 1 MiB, the response to 8 MiB, and the timeout to 15 s; an unknown path remains a normal dshr 404;
- routes are live: plugin reload/stop removes them from the allowlist;
- for frames with `host_modules`, CSP opens `connect-src` to the server origin (external network is still forbidden, `default-src 'none'`); frames without `host_modules` stay fully network-free; CORS for opaque-origin frames is allowed only on plugin routes (and preflight is handled before the proxy);
- `kind: "exact"` and `kind: "prefix"` (prefix matches itself and children, longest-prefix wins; exact always beats prefix); routes are visible in `GET /v1/plugins/status` (`routes`), MCP pseudo-tools (`list_resources`/`read_resource`/`list_prompts`/`get_prompt`) no longer enter the plugin tool registry;
- public plugin routes are **not** published to the LAN by default: if the server listens on a non-loopback interface, the proxy answers 403 unless `--allow-lan-plugin-routes` is explicitly passed.

**Services `sessions`/`sessionProjections` (C1.1, live stream since C5.3–C5.4b).** The server publishes the internal URL and per-run token in `<home>/cordis/host.json`. The sidecar is hydrated with a snapshot (`GET /v1/internal/session-snapshot`, recent ≤50 sessions: id/title/model/turns/steps/usage events/`llm_ms`/`turns_detail`, without message content), and then lives on the `GET /v1/internal/session-events` stream (`event: session` — the same record as in the snapshot; `resync` on lag → rehydration, reconnect with backoff). There is no five-second polling; the snapshot is only for hydration/recovery. Services: `ctx.get('sessions')` (`list()`/`get(id)`, objects with `header.createdAt` and a DSH-shaped `log`) and `ctx.get('sessionProjections')` (`snapshot(session).values` with `sessionStats` and `tokenUsage`); `sessionStats.llmMs` is the real sum of step latencies from the journal (C5.4b), `log` carries per-turn usage. dshr has no separate DSH thread model: subagent sessions are independent sessions, so `threads` are not emulated.

C1 limitations: no SSE/WebSocket/streaming and no streaming responses through the proxy; `kind: "exact"` and `kind: "prefix"` (longest-prefix) are supported, there are no other kinds. Plugin routes require auth per ADR-052; when bound outside loopback the server answers 403 unless `--allow-lan-plugin-routes` is explicitly passed.

### webServer and configForms per the reference contract (C1.4)

Host services are aligned with the `deepseek-ai/deepseek-harness` sources:

- **webServer** (`packages/host/webserver`): exact and prefix — independent tables; a duplicate `(kind, path)` throws `webserver: duplicate ... route`; the path must be an absolute pathname without a trailing `/`, `?`, or `#`; `webServer.getOrigin()`/`port`/`protocol` return the dshr server origin from the host bridge; `registerFallback` is supported since C1.5, `registerUpgrade` (WebSocket) — since C4.2: the sidecar keeps an exact-path table of upgrade routes (a duplicate path throws, path rules as for HTTP routes) and tunnels the upgraded connection into dshr; `upgrades` are visible in `GET /v1/plugins/status`;
- **ctx.baseUrl**: like the loader-context reference — the `file://` URL of the plugin package root (host halves like `dsh-plugin-studio` read it for path resolution);
- **configForms** (`packages/client/ui-settings/src/client/config-form-types.ts`): snapshot exactly `{status, value, base, user, revision: number, writable}` with stable identity between reads, `mutate(ops, expectedRevision?)` with atomic `set`/`unset`, `set`/`unset` helpers, numeric revision-fence. In the frame the form is in-memory (edits do not survive reload), for host halves — file-based under `<home>/cordis/config-forms/`.

### Primitives ported from the reference (C2.1)

`@deepseek-ai/dsh-client-ui-primitives` is no longer a "similar shim": the components are rewritten from the `deepseek-ai/deepseek-harness @ 39163dd` sources (`packages/client/ui-primitives/src`) — DOM structure, props, ARIA, and behavior match:

- `Button` (variant `primary`/`ghost`/`outline`/`toolbar`, size `md`/`sm`, leading `icon`, `forwardRef`), `Input` (wrapper + leading icon), `Switch` (role switch, `aria-label`, thumb without visible text), `Checkbox` (native input + label, `data-modal-autofocus`), `Tag` (`data-tone`: outline/solid/neutral/quiet/success/info/warning/danger), `Pill` (span/button depending on `onClick`, `active`);
- `SegmentedControl` (tablist with indicator, roving tabindex, walk keys, `<id>-<value>`/`-panel`) and `SegmentedTabs` (Pill tabs, grid, indicator, Left/Right/Home/End with focus wrap);
- `DisclosureRow` (full structure: header/row, expand-on-row-click, previewChevron, `collapsedContent`, `headerAccessory`, `running` shimmer), `TextShimmer` (nested-context, decoration/sweep), `StateDot` (done/warning/ongoing/error/idle, SVG spinner, `appearance: "step"`), `PathLabel` (directory/name split, clipped mask, `title`);
- `Toast` (portal, `role=alert`, success check-circle, `holdMs` + fade, actions, anchor centering), `Modal` (portal, mask, Escape, focus, warning tone, headless, footer), `MenuSurface` (forwardRef, `data-menu-material`/`phase`), `Menu`/`MenuItemButton` — **core port**: data and component rows, separators/labels, reserve-icon, selection `check`/`fill`, `danger`/`current`, disabled-reason via Tooltip, ShortcutKeys, footer group, `children` rows, submenu side-card/single-page layout (menu-submenu-position: to the side if it fits, otherwise a back-row page; hover/ArrowRight), keyboard walk (Arrow/Home/End, Escape with focus return, Tab semantics), outside-dismissal + iframe-blur, autoFocus, `copyOnPointerLeave` grace 200 ms, portal positioning with `minWidthFromAnchor`/`anchorPoint`, dense/compact; `submenuBackLabel`/back-row; reference layout selection `menu-submenu-position.ts` (side card if it fits on the side, otherwise single-page with a non-selecting back-row); hover-grace 200 ms between parent and child cards; `MenuGroup` + `observeStickyMenuGroups` (sticky group headers via Intersection/ResizeObserver) — ported; `Tooltip` — **full port**: label resolver, hover/focus triggers with independent delays, `openOnClick` pinning, Escape/Tab/outside-dismiss, `onlyWhenClipped`, `maxWidth`, portal, nested-suppression, `ShortcutKeys`, deterministic placement engine (reference `tooltip-placement.ts`: side → opposite → perpendicular, viewport clamp) and `pointerModality` (reference `input-modality.ts`);
- **icons**: all **204** reference `Icon*` exports are generated from upstream `icons/artwork.ts` — the same SVG paths/strokes (regular 1, medium 1.3), inline instead of a document sprite; for unknown `Icon*` a Proxy-global remains.

**Store-seats (C3.1).** The host module `@deepseek-ai/dsh-client-store` is published in the module table (reference `packages/client/store`): `createSnapshotStore` and `defineStore` (init + actions, baked callbacks, `shallowEqual`); `zod`/`immer` semantics are reproduced with a plain deep-copy draft, `persist` since round 220 (C3.2) is actually written to page storage through the shell (key `dshr.store.<plugin>.<key>`; a frame with an opaque origin has no storage of its own, hydration is asynchronous and a local mutation wins over it). A slot registration can declare `store: handle` or a factory; the frame creates an instance on the scope-key (`session` → session id) and passes the component `useStore(selector, eq)` + `actions`, and the `inject` factory for session scope receives `(sessionId, actions)`.

**Fallback routes (C1.5).** `webServer.registerFallback(handler)` is implemented as in the reference (one fallback slot; a second owner is an error); dshr proxies only non-reserved paths to the fallback; `registerUpgrade` (WebSocket) is supported since C4.2 (round 104): an exact-path table of upgrade routes and a tunnel for the upgraded connection.

**ownerProps plumbing + chat/turn model (C4.1).** The shell passes render-site owner props into the frame (`?ownerProps={...}` → `window.__DSHR_FRAME__.ownerProps`), values are validated as a JSON object and merged into props after store/seat share, as in the reference `PropsRuntime`. Real sites: `sidebar.session.action` → `{wide}`; `message.action` for user messages → `{source:{role,index}, kind:"user"}` (reference `UserBeforeOwnerProps`); `composer.actions` → `ComposerChainProps` `{sessionId, session:{id,model,turns}, pendingInteraction:null}`. Chat/turn model: a user message opens a new turn, the ordinal travels in `data-turn` and owner share. Chain slots are elected: the bridge calls `select(ownerProps)` of the registration, on `false` the frame renders nothing and reports `chain-unselected`. Owner props with functions are delivered via the C4.2 callback bridge (`{"$callback":"<name>"}` → function → `ctx.action("callback", ...)`): `settings.section.close` closes settings, `openFile` opens the inspector `/v1/workspace/file`, `inspectCall` — the tool-call inspector. The full chat view (C4.2) mounts `conversation.chat.node` and other conversation slots per node; the two core chat nodes (`user`/`assistant-step`) are rendered by the shell itself.

`JsonBlock` is ported from the reference (collapsible, cap 20,000 characters, `truncatedLabel`). `MarkdownText` is an API-compatible dependency-free renderer: accepts `text`/`labels`/`variant`/`omitHtml`/`textInteractionSource`/`fileMentions`/`pathImages`, renders a GFM subset (headings, paragraphs, lists, fenced code, blockquotes, hr, inline bold/italic/strike/code/links/images with URL sanitization; raw HTML is not rendered), but **not** the upstream mdast/micromark/shiki/KaTeX/footnotes stack. dshr extensions remain (not from the reference): `Spinner`, `useAnchoredPosition`. `writeClipboard` and `useDismissOnOutsidePointer` are ported per reference algorithms.

### Slot contract per the reference catalog (C1.3, SlotMap semantics)

Slot registration is now validated against the **real DSH catalog**, not a hand-written list: `crates/cordis/src/slot-catalog.json` is generated from `deepseek-ai/deepseek-harness` (`packages/extensions/cordis-client-runner/src/client/slot-catalog.ts`, commit `39163dd`) — 122 slots with `kind` (`single`/`list`/`keyed`/`chain`/`hoc`), `scope` (`root`/`session`/`session-maybe`), framework standard-kit, and a slot-`inject` flag. The host page publishes it as `window.__DSHR_SLOT_META__`.

Registration rules match the reference `SlotCore`:

- unknown slot → `slot "<name>" is not declared` (except dshr extension spaces `panel`/`message.action`/`custom.*`/`x-*`/`dshr.*`);
- `keyed` requires `key`, `list`/`hoc` — `id`, `chain` — `select`;
- a second registration into the same cell (`single` — slot, `keyed` — key, otherwise id) with the **same `priority`** throws an error; a different `priority` shadows (the smaller one renders);
- a registration can **declare child slots**: `children: { "my.slot": { kind, scope } }` — the declaration lives with the entry and is removed cascadingly (along with registrations inside it), this unblocked `dsh-mnemon`'s own slots;
- `ctx.slots.inject(key, factory)` waits for the slot **declaration** (reference semantics) and restarts when it appears, rather than just "when services are ready";
- the shell receives only **winners** of cells: `single` — one, `keyed` — one per key, `list`/`chain`/`hoc` — all layers in order (priority → order → registration);
- component props are assembled as in the reference: `standard-kit` (hooks from the catalog; unimplemented ones remain callable and return `undefined`, `sessionId` from host-state) → seat `inject` → **ownerProps** (from `window.__DSHR_FRAME__.ownerProps`) → `t`.

`hoc` nests `children` through parent frame anchors (`renderSlot`/`anchor`/`anchor-size`); owner props with functions are delivered via the callback bridge; chain is served by a single owner-renderer (`ChainHost`: one candidate frame, `select` → `matched`), so several `select === true` do not render several frames; the chat view mounts conversation slots per node, and the two core nodes (`user`/`assistant-step`) are rendered by the shell itself. Chain election and real owner shares (`wide`, `message.action`, `ComposerChainProps`) — C4.1; store-seats — C3.1. Current boundaries — [TECH-DEBT.md](TECH-DEBT.en.md).

### Settings store and `configForms` (C5.6)

`<home>/cordis/config-forms/<entry>.json` (`{value, revision}`) is the shared document of host halves and the server. Since C5.6a the server serves it as the source of truth: `GET /v1/config-forms/{entry}` returns `{status, value, base, user, revision, writable}`, `POST` accepts `{ops:[{op:"set"|"unset", path, value}], expected_revision}` and writes atomically; a stale revision — `409`. Access — bearer or `x-dshr-internal-token`. Browser halves live on this store via a host relay (C5.6b): the frame has neither a token nor network, so `configForms` sends `config-form-read`/`-mutate` to the shell, and the shell answers `config-form-snapshot` after a request to `/v1/config-forms/{entry}`. The file name is the percent-encoded entry per the `encodeURIComponent` rule (scoped id `@scope/name` → `%40scope%2Fname.json`), so the server, sidecar, and web relay address one document; whitespace/control characters in the entry are rejected (`404`). Edits survive frame reload, the local snapshot is updated only from the response, a stale revision is rejected. The host half writes the file directly, but both writers take one `<file>.lock` (`create_new`, wait up to 2 s; server — `503` on timeout, sidecar — `false`), and the sidecar rereads the disk before mutate and checks the fence against the real revision; `revision` is written as a number (the server also reads old string-valued documents).

### Host service `pluginManager` (C5.5)

The host half gets `ctx.get('pluginManager')`: `list()`/`listBundles()` and `status()` read the registry, `setPluginEnabled(name, enabled)`, `installBundle(spec)`, and `removeBundle(name)` change it. Calls go to the server's `/v1/plugins/*` with the per-run `x-dshr-internal-token` from `<home>/cordis/host.json`; the user's bearer token is not given to the plugin. The server's JSON is returned, errors — `{ok:false, error}`. This is a **facade** over dshr CLI operations (`plugin npm add/remove/enable/disable`), not a port of the upstream `PluginManager`: bundle patches, registry plans, `allowBuilds`, and pnpm engine version-exemptions are not reproduced.

### Shadowing the core built-in renderer (C5.1)

The built-in `conversation.chat.node` renderer is the same keyed-cell entry as a plugin registration, with priority `CORE_RENDERER_PRIORITY = 0`:

- a plugin shadows the built-in renderer **only with `priority < 0`** (reference `dsh-genui` registers `assistant-step` with `priority: -1`); a registration with the default priority leaves the built-in view and documents intent;
- only `keyed` cells are shadowed (`conversation.chat.node` by node key); shell `single` cells remain shell-owned;
- **builtin-capture is not supported**: the built-in view is a Leptos component, it cannot be handed to a sandboxed iframe as a React component, so `slots.entries()` contains no built-in entries. A plugin that relies on capturing builtin (like `dsh-genui` for reasoning/fileMentions) degrades to its own rendering — a recorded divergence ([ADR-042](adr/042-c-full-phase.en.md));
- when there is no plugin, the cell is always rendered by the shell (invariant I1 of ADR-042); a **crashed winning frame** returns the built-in view: the shell remembers `error` per frame token (`renderer_errors`) and resolves the cell to builtin, and the row gets `data-renderer-state="builtin|plugin"` and `data-renderer-token` for diagnostics. An empty render (null component) is a plugin decision, not a failure: the reference does not substitute the built-in view for it.

### Slot-level `inject`, generators, and `configForms` (C1.2)

Real settings plugins use slot contracts that C-lite did not have:

- **seat `inject`**: `ctx.slots.register({ name, inject: () => ({...}) }, Component)` — returned props are added to the component on mount; if the factory threw (depends on a missing host service), the component renders degraded, and the plugin is not marked failed (the event is written to the frame log);
- **Cordis generators**: factories of `slots.inject`, `ctx.inject`, and `ctx.effect` can be `function*`; the body runs, all `yield` disposers are stored, and on teardown they are called in reverse order. This unblocked `dsh-plugin-studio`, which registers tabs with a generator;
- **`configForms`**: `ctx.get('configForms')`/`ctx.configForms` exposes `get(entryId)` with the form (`getSnapshot`, `subscribe`, `mutate(ops, revision)`). In the frame it is an in-memory writable form (the card renders and toggles, `mutate` follows the revision contract); edits **do not survive frame reload**. For host halves bootstrap additionally provides a file-based variant (`<home>/cordis/config-forms/<entry>.json`).

Effect: `dsh-plugin-studio` renders real tabs in Settings (`settings.plugins.tab`, its own CSS, honest error states when host routes are absent), and `dsh-plugin-debugging` renders a settings card in Plugins (`plugins.bundle.config`) with a working toggle and save in the form.

### Host shared module table (`dsh.client.host_modules`)

Instead of baking React into every bundle, a half can request the **host shared runtime** (tier B, [ADR-040](adr/040-react-client-half.en.md)):

```json
{ "dsh": { "client": {
  "platform": "web",
  "entry": "client.js",
  "host_modules": ["react", "react-dom/client"]
} } }
```

Available ids: `react`, `react/jsx-runtime`, `react/jsx-dev-runtime`, `react-dom`, `react-dom/client` (React 18.3.1, version pinned by `dshr_cordis::client::HOST_RUNTIME_VERSION`) and `@deepseek-ai/dsh-client-ui-primitives` (a partial independent design-system shim, see below). An unknown id is rejected at discovery.

How it works:

- the host page of such a frame adds one classic script `<script src="/v1/runtime/react-18.3.1.js" data-dshr-shared-runtime="1"></script>` before the bundle; this is the **only** artifact per page — the browser downloads it once and caches it (`Cache-Control: public, max-age=31536000, immutable`), instead of getting ~140 KB of React inside each host page;
- the runtime publishes the same ids in `window.__DSHR_MODULES__` as a plugin-shipped runtime, so `require("react")` / `require("react-dom/client")` work in module-table bundles unchanged; a plugin-shipped `dsh.client.runtime` (if declared) runs after it and can override entries;
- each iframe has its own JS realm (isolation), so the runtime executes in each frame; "one version per page" means one versioned artifact and one network load, not one shared JS context;
- CSP of such a frame stays strict: `default-src 'none'`, external network forbidden; only the server origin is allowed from the network — `script-src ... <origin>` for the runtime and `connect-src <origin>`, otherwise the plugin's browser fetch to its own C1 route would be blocked. Frames without `host_modules` remain fully network-free (`connect-src 'none'`). For eval-based bundles there is an opt-in `--allow-unsafe-eval` (`ServerConfig.allow_unsafe_eval`, default off): it adds `'unsafe-eval'` only to the plugin frame's `script-src` (inline and assets CSP), the shell is not affected, a warning is printed at startup, and `/v1/health.unsafe_eval` reflects the flag for auditing.

Tier B limitations: this is a React runtime and module table, but **not** the full design-system `@deepseek-ai/dsh-client-ui-*`, not the shell's React context, not composition between plugins, and not SlotMap semantics (`ownerProps`/framework-hooks) — the base slot contract is already the reference one (C1.3), but chain dispatch, hoc nesting, and store-seats are tier C-full. The PoC is verified in smoke: the `hosted` fixture contains no React in its bundle and renders an interactive React component from the shared runtime.

### C-lite: React slot components, host hooks, and design-system shim

If a frame has host React (`host_modules` contains `react`), the bridge switches to the **reference render contract**: the value passed to `ctx.slots.register(entry, Component)` is treated as a React component (function or class), not an imperative `render(element, props)` callback. The component receives props:

| Prop | Value |
|---|---|
| `theme`, `wide` | current theme and wide-sidebar flag (updated) |
| `slot`, `id`, `plugin`, `context` | as in imperative mode; `context` — from `mode=slot` |
| `useTheme()` | React hook for the current theme |
| `useSession()` | React hook for the current session (`{id, title}` or `null`) |
| `useSessions(selector?)` | React hook for the session list |
| `useHostState(selector?)` | React hook for all host state |

Host state comes from the shell via the `host-state` message (`theme`, `wide`, `session`, `sessions`) on `ready`, session/list changes, and theme changes; the component re-renders itself, without remounting the frame. A render error is caught by an error boundary: `Plugin render error: …` appears in the region, and the shell gets `error`.

Services in the bridge (C-lite; unknown name — `undefined`):

- `ctx.get('sessions')` — `currentProvideInfo.getSnapshot()/subscribe`, `get(id)`, `list()` (a subset of the reference service, without projections);
- `ctx.get('slots')` / `ctx.slots` — the registry (`inject`/`register`/`remove`/`list`, `entries(key)`/`entriesOfSlot(region)`) plus the reference `subscribe(region, listener)`/`getVersion(region)` for plugins that verify their own shadow registrations;
- `ctx.get('locale')` / `ctx.locale` — a minimal service with `getSnapshot()` → `{active: "en", locale: "en"}`, `register(ns, dicts)`, and `bind(ns)` (returns `t(key, params)`; the shell is English for plugin frames);
- `ctx.inject(deps, callback)` — reference fiber helper: `callback(inner)` is called only if **all** dependencies resolve, otherwise it is not called (optional integrations `betterSidebar`/`sidebarRight`/`webTerminals`, etc. simply are not mounted — DSH plugins are designed for exactly this kind of degradation).

The last frame error is available from inside as `window.__DSHR_LAST_ERROR__` (`{message, stack}`) — this simplifies diagnosing real-plugin incompatibility.

**Design system:** the host runtime publishes `@deepseek-ai/dsh-client-ui-primitives` — a **partial independent shim** (not the upstream package; since round 93 atoms are ported from the reference sources, see C2.1): `Button`, `Input`, `Switch`, `Checkbox`, `Tag`, `Pill`, `Menu`, `MenuSurface`, `Modal`, `Toast`, `Tooltip`, `SegmentedControl`, `SegmentedTabs`, `DisclosureRow`, `PathLabel`, `TextShimmer`, `StateDot`, `Spinner`, `JsonBlock`, `MarkdownText`, `Icon` + named icons (`IconCloseOutlineRegular`, `IconChevronDownOutlineRegular`, `IconSearchOutlineRegular`, `IconSettingsOutlineRegular`, `IconWarning*`, …; any unknown `Icon*` name resolves to a generic glyph), `writeClipboard`, hooks `useAnchoredPosition`/`useDismissOnOutsidePointer` on host React and theme CSS variables (the shim has 30+ exports, C2). This is enough for the real plugins of the conformance set; the full `@deepseek-ai/dsh-client-ui-*` set is tier C-full. `React.memo`/`forwardRef` components are accepted as a slot type; registrations with `key` but no `id` get a unique id (`<slot>:<key>`), and `ctx.get('slots').entries(key)` returns the reference shape with `component`/`options`. Locale: `ctx.locale.register(ns, dicts)` + `t()` in component props (English dictionary; the shell is English). Timers: `ctx.interval`/`ctx.timeout` are removed together with the frame.

**Conformance (n=11):** real MIT plugins with an upstream client half, unmodified (only `host_modules` added to the manifest):

- `@kt11/dsh-deepseek-balance@0.2.1` — React card in `sidebar.footer.action`, its own CSS, popup on click; the **host half is real** (not a stub): its routes `/dsh-balance/deepseek` and `/dsh-usage/*` are served through the C1 proxy. Without a key the card shows its own `not-configured` branch, with a key in the environment — the real balance; usage routes that depend on session services still return empty data (C1 limitation);
- `dsh-remote@1.1.2` — registers React slots in `conversation.session.header.*`, `sidebar.workspaces.directoryFlow`; activates without errors, optional services (`betterSidebar`, `sidebarRight`, `webTerminals`) are absent and integrations are not mounted — standard degradation;
- `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` — floating badge in `shell.overlay` with `ctx.effect`/`ctx.interval`/`ctx.locale`;
- `dsh-genui@0.3.3` — GenUI toggle in `conversation.input.left`, registrations via `React.memo` and the keyed slot `conversation.chat.node`;
- `dsh-session-superagent@0.10.12` — composer dock (`conversation.composer.dock`);
- `dsh-mnemon@0.5.46` — a large multi-region plugin; activates and publishes slots, verifies its own shadow registrations via `ctx.slots.subscribe/getVersion/entriesOfSlot`;
- `@99galaxy/dsh-plugin-market@1.2.2` — a sidebar entry; uses only `react`; `dsh-plugin-codegraph-panel@0.6.5` — a panel in `settings.section`; `@goodandready/dsh-plugin-notify@0.4.9` — rows in `plugins.item` / `plugins.row.config`.

All eleven fixtures are in `crates/cordis/tests/fixtures/` (sha256 in `package.json`). Known limitations of the conformance set: `@michengai/dsh-archive-manager` requires `unsafe-eval` in CSP (runs with opt-in `--allow-unsafe-eval`, disabled by default; not in n=11), `@michengai/dsh-skills-manager` fails on bundle initialization (`Object.assign` on undefined) — both are recorded in TECH-DEBT and not in n=11.

What is still missing after tiers A and B: design-system packages `@deepseek-ai/dsh-client-ui-*`, React context and shell state, composition between plugins, and SlotMap semantics (`ownerProps`, framework-hooks, cardinality/scope). Tier B gives only a React runtime and a module table (version pinned by the server); full React compatibility is **tier C** per [ADR-040](adr/040-react-client-half.en.md).

Routes:

- `GET /v1/plugins/clients` — list of halves (`name`, `package`, `platform`, `entry`, `bundle`, `immediately`, `inject`, `runtime`) and parse errors;
- `GET /v1/plugins/{name}/host?token=…&theme=light|dark[&frame=…&mode=registry|slot&slot=…&id=…&context=…]` — host page for `<iframe sandbox="allow-scripts">`; the token is needed only for serving it. `frame` — an opaque shell token (echoed in messages), `mode=slot` + `slot`/`id`/`context` — render one registration; invalid values → 400. If the half has `dsh.client.runtime`, its source is embedded in the page before the bundle;
- `GET /v1/plugins/{name}/asset/{capability}/{path}` — package files by capability (no bearer token; the path is canonicalized and does not leave the package; ≤ 8 MiB);
- `GET /v1/runtime/react-18.3.1.js` — shared module runtime (React 18.3.1 + `bootstrap.js`, ~143 KB); public, `immutable` cache; sources and checksums — `crates/server/assets/runtime/` (`scripts/check-runtime-assets.sh`);
- `GET /v1/plugins/{name}/client.js?token=…` — bundle as a separate file for debugging;
- deep link `/?token=…&plugin=demo` opens the panel; the page connects automatically when the token is in the URL or localStorage.

Limitations: React components are not supported (ADR-013 §5) — the bundle must export `default`/`apply`/`activate` or use the shim `__ModuleLoader__.load({ id, factory })` and build the DOM itself; `ownerProps`/hooks/chain/hoc slot semantics of DSH are not reproduced — `props` are limited to `{theme, slot, id, plugin, context}`; external modules (`dsh.client.external`) are not connected — the bundle must be self-contained; arbitrary injection into the shell DOM is unavailable (only regions from the table).

### Installing npm plugins

```sh
dshr plugin npm add cordis --name cordis-core
dshr plugin npm add @scope/plugin@1.2.3
dshr plugin npm update [name]
dshr plugin npm remove name
dshr plugin npm list
dshr plugin list --all        # MCP + Cordis + WASM в одном списке (--json для машинного вывода)
```

Managing installed Cordis plugins without removal:

```sh
dshr plugin npm disable <name>
dshr plugin npm enable <name>
```

Searching the npm registry and metadata:

```sh
dshr plugin npm search cordis
dshr plugin npm search cordis --limit 5 --json
dshr plugin npm info cordis
```

The package is installed into `<home>/cordis/packages/<profile>/<name>` (for `default` — without the profile subdirectory); the `plugins.cordis` entry (entry — absolute path to the package directory, `enabled: true`) is written to the user config, and with `--profile <name>` — to `<home>/profiles/<name>/profile.yaml`. `plugin add/remove` for MCP behave the same way.
For `file:`, git, and URL specs the package name must be specified via `--name`. After installation, restart the harness so the sidecar picks up the plugin.

## Sidecar

Sidecar plugins use MCP (stdio or Streamable HTTP) — no separate protocol is needed:

```sh
dshr plugin add fs --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
dshr plugin add remote --url https://mcp.example.com/mcp
```

Tools: `mcp__<server>__<tool>`, resources/prompts — as in [MCP](MCP.en.md).

## Limitations

- Two ABIs: legacy JSON core module on wasmi and component model/WIT on wasmtime (both — JSON via a string).
- WASM: no hot reload (reload only by restart), no grant cache; memory cap, sha256, and Ed25519 signature are present, but there is no key revocation and no transparency log (CT-like).
- Cordis: hot reload exists (watcher + endpoint), capability grants exist; the client half is an iframe bridge with an eager registry, regional slot mounting (full DSH dictionary → 31 regions, unknown name → panel), capability assets, host actions, `dsh.client.runtime` (own UI stack), shared runtime `dsh.client.host_modules` (React 18.3.1 from the server), and C-lite compatibility: React slot components with host hooks/`ctx.get('sessions')`, a partial design-system shim, one real DSH plugin in conformance; the full design-system, shell React context, and SlotMap semantics (`ownerProps`/framework-hooks) remain tier C-full per [ADR-040](adr/040-react-client-half.en.md).
- Sidecar has no separate manifest format — MCP config.
