[Русский](PLUGINS.md) | English

> **Updated 2026-12-21 (t10 INT):** the vendor inventory is refreshed to 0.3.0-rc.4
> (74 reference packages; 38 vendored `ui-*` 0.3.0-rc.4; cordis 4.2.1; decisions:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). The 67-package / 0.2.3-alpha.4 numbers below describe
> the state before t10; the current state is `crates/server/assets/vendor/decisions.json`
> and the [t10 report](plans/2026-12-20-parity-integration.en.md).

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

**Signature threat model (AB-5).** The signature covers the name and the wasm
sha256 and is verified against `trusted_keys` from config, so swapping the
`.wasm`, renaming the plugin or tampering with the manifest without the private
key is rejected; the tests `rejects_unsigned_plugin_when_signature_is_required`,
`rejects_signature_from_untrusted_key`,
`rejects_signature_without_trusted_keys` are green. Boundaries: there is no key
revocation, expiry or transparency log (CT) — a compromised key stays trusted
until it is removed from config; `sha256` without a signature is not
authorization. Key revocation/log criteria are a separate owner decision (see
`docs/TECH-DEBT.md`).

## WASM hot reload

`WasmManager` watches `<home>/plugins` and `.dshr/plugins` (manifest/`.wasm` fingerprints), re-registers `wasm__*` tools on change; `POST /v1/plugins/reload` synchronizes WASM and Cordis, with `wasm_tools` in the response.

## Cordis grants

`plugins.cordis[].grants.read/write` extend `ctx.fs` access beyond the workspace (paths relative to the root); `ctx.exec`/`ctx.net` remain disabled.

## Cordis audit

Every call to `cordis__<plugin>__<tool>` appends a line to `<home>/cordis/audit.jsonl` (time, plugin, tool, ok, error).

## Cordis / npm (sidecar)

JS plugins run in a separate `node` process inside the platform sandbox
(Seatbelt/Landlock/AppContainer) by default: `workspace-write`, `network: allow`
on macOS/Linux and `deny` on Windows. The bootstrap publishes `ctx.tool(...)` as
an MCP server, so tools go through the existing pipeline. If there is a `cordis`
package next to the plugin, a real `Context` is created and
`ctx.plugin(plugin)` is called; otherwise `plugin.apply(ctx)` is called directly.

The sidecar policy is configured in `plugins.cordis[].sandbox` (same values as
MCP, see [MCP.en.md](MCP.en.md#sandbox)):

```yaml
plugins:
  cordis:
    - name: demo
      entry: plugins/demo.mjs
      grants:
        read: [shared]
        write: [out]
      sandbox:
        mode: workspace-write   # read-only | workspace-write | danger-full-access
        network: allow          # default: allow on macOS/Linux, deny on Windows
```

By default the sidecar may write the workspace, temp, `<home>/cordis` (bootstrap,
`config-forms`, `settings.json`, `compat/`) and `grants.write` directories; on
Windows it additionally gets read-only access to `<home>/runtimes`, the `node`
directory and the plugin package directory. `grants.read` extends reads on
Windows. `sandbox.mode: danger-full-access` is an explicit opt-out with a
warning; an unavailable backend skips the plugin fail-closed (with a warning).
Native addons stay blocked by the separate `--no-addons` flag.

Windows AppContainer cannot grant network, so `network: allow` is rejected
fail-closed, while the default `deny` leaves the sidecar without the loopback
host bridge and plugin HTTP routes (tools work; plugins that need
`sessions`/`webServer` require an explicit opt-out). On macOS/Linux the t10 read
scope applies (`sandbox.read_scope`; `protected` by default denies secrets while
system files, caches and the workspace stay readable; `unrestricted` is an
explicit opt-out); with `allow`, network is not restricted. Those
are residual boundaries, not a failure of write confinement. On the verified
Windows 11 24H2 VM t17 fixed launching user-installed `node.exe` (Node 24.21.0,
including the runtime pack): the helper creates a private window station/desktop
for user32/GDI and adds `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` on ancestor
directories. The real Cordis `plugin.mjs` starts with the default policy when
those ACEs are present (verified with equivalent ACEs; the full integrated run
with helper-added ACEs did not complete because the VM was unstable). Batch
shims (`npx.cmd`) were not checked separately; on refusal use the explicit
`sandbox.mode: danger-full-access` opt-out. Report —
[reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.en.md).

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

`dshr plugin npm add <spec>` installs a package with its own resolver from the `dshr-npm` crate without calling `npm`: registry packages, npm aliases, local `file:`/`link:`/`portal:`/paths (a directory or a `.tgz`) and git specs, including transitive git dependencies. The legacy `npm` fallback remains only for specs the resolver cannot express: a remote `http(s)://…tgz` URL and a root `workspace:` spec.

- **Registry**: packument requests to `DSHR_NPM_REGISTRY` (default `https://registry.npmjs.org`) with `Accept: application/vnd.npm.install-v1+json`, cache in `<home>/npm/registry`; when the network is unavailable, the cache is used.
- **Specs**: `name`, `name@range`, `@scope/name@range`, dist-tags (`latest`, `beta`), npm aliases `alias@npm:target@range` (and `"alias": "npm:target@range"` in dependencies: the folder stays `node_modules/alias`, the packument and tarball come from `target`), `workspace:*`/`workspace:^`/`workspace:range`, `file:`/`link:`/`portal:` and a local path (a directory or a `.tgz`) both at the top level and in dependencies of a local package (the path resolves relative to it), and git specs (`git+https://`, `git+ssh://`, `git+file://`, `git@host:path`, `github:`/`gitlab:`/`bitbucket:`, `https://…repo.git`) with `#<branch|tag|commit>`, `#semver:<range>` and a subdirectory `&path:/…` or `::path:…`; npm range notations — spaces (`>= 2.1.2 < 3.0.0`), hyphen ranges (`1.2.3 - 2.0.0`) and unions (`^1 || ^3`).
- **Workspace**: inside a local monorepo (`pnpm-workspace.yaml` or `package.json#workspaces`), `workspace:*`/`workspace:^`/`workspace:~` and `workspace:<range>` resolve to the sibling workspace package (the version is checked against the range); without a workspace (a published registry package) the spec is, as before, rewritten to registry `latest`/the range with a WARN.
- **Git**: a git spec needs the system `git`; a shallow `--depth 1 --no-tags` fetch is made, the commit checkout is stored in `<home>/npm/git/<url-hash>/commits/<commit>/` without `.git`, a branch/tag is recorded in a `refs/` cache entry, and `#semver:<range>` picks the highest matching tag. Submodules are not fetched. The `GIT_*` environment is cleared (except `GIT_SSH`/`GIT_SSH_COMMAND`), prompts/askpass are disabled, hooks/fsmonitor/submodules/gc are disabled, protocols are limited to `https:ssh` (`file` for `git+file`), HTTP redirects are disabled; URLs with credentials, `http://`/`git://` and ssh without a user are rejected.
- **Graph**: transitive `dependencies`; a compatible version is reused (hoisting into `node_modules`), a conflicting one is nested under `node_modules/<dependent>/node_modules`; git and local packages are ordinary graph nodes whose dependencies resolve recursively (a transitive git dependency of a registry package is fetched through git); `optionalDependencies` are best-effort with `include_optional`, `devDependencies` are ignored.
- **Store**: tarballs are verified by `dist.integrity` (SRI sha512, sha1 fallback) and unpacked once into `<home>/npm/cas/<digest>/`; the tar archive is cached in `<home>/npm/cache/tarballs`; a local `.tgz` enters the CAS keyed by the sha512 of its bytes. Unpacking rejects absolute paths, `..`, links escaping the package, and special files; the ceiling is 512 MiB.
- **Materialization**: packages are not symlinked but laid out with hard links (fallback: copy). Node resolves a symlink to the real path, so a symlink in the store broke dependency imports from inside the package — the same problem pnpm solves with separate `node_modules` in the store. For local and git packages their own `node_modules`/`.git` are not copied, and links inside a package are checked not to escape it.
- **Lock**: `<install dir>/dshr-npm-lock.json` (`lockfileVersion`, `roots`, exact versions, integrity, paths, dependencies, `optionalDependencies`, `peerDependencies` and `source` — registry/git/local). A repeat install takes versions matching the range from the lock and the git commit from the lock; a dist-tag is resolved fresh online (the lock is used for a tag only with `--offline`). Lock + CAS + git cache allow replaying an install offline without the metadata cache. The wrapper `package.json` keeps the requested spec (for example a git branch), while the resolved commit is in the lock; `dshr plugin npm update` re-resolves dependencies from `package.json` (a git branch is fetched again) and rewrites the lock.
- **Lifecycle/build policy**: every install path passes `npm_config_ignore_scripts=1` by default; the own resolver never runs scripts during installation. After installation dshr scans packages with `preinstall`/`install`/`postinstall`: undecided packages are recorded in `<home>/cordis/build-policy.json` (`allowBuilds`: `true`/`false`/the string "set this to true or false"). Only explicit approvals run: `dshr plugin npm add … --approved-build NAME` (repeatable), `dshr plugin npm approve-builds NAME` after `pending-builds`, or the one-shot global `--allow-lifecycle-scripts`. Approved scripts run directly with an npm-like environment and `node_modules/.bin` on `PATH`; denied scripts never run; `dshr plugin npm pending-builds [--json]` prints the queue. `POST /v1/plugins/install` and market install return `pendingBuilds`/`approvedBuilds`, and `pluginManager.installBundle(spec, {approvedBuilds})` forwards them (the older `allowBuilds` array is accepted as an alias).
- **Native `.node`/N-API addons**: the sidecar starts Node with `--no-addons` by default (loading fails with `ERR_DLOPEN_DISABLED`). Explicit opt-in: `dshr plugin npm add --allow-native-addons` (writes `plugins.cordis[].allow_native_addons: true`), or set the config field manually, or put `DSHR_ALLOW_NATIVE_ADDONS=1` in the plugin/process env. Installation detects `.node` files and warns about the risk; enabled opt-in is logged as well.
- **Offline and limits**: `dshr plugin npm add --offline` reads only cached packuments, the store, the git cache and local files; a missing tarball or git checkout is an explicit error and the network is not used (the legacy path receives `npm_config_offline=true`); graph limits — 1500 packages, depth 64, tarball 512 MiB; CAS/integrity/lock are preserved.
- **Fallback**: only `http(s)://…tgz` and a root `workspace:` spec go to the legacy `npm install` (`DSHR_NPM`, with `npm_config_ignore_scripts=1`); the missing-tool error is clear. The config/entry package name comes from the actually installed `package.json`; `--name` sets the config name and, for legacy specs, additionally supplies a name that cannot be derived from the spec.

Residual acceptable differences: `peerDependencies` are installed best-effort (as optional; a conflict with an already hoisted copy is skipped); `workspace:`/`link:`/`file:` specs in published registry dependencies are rewritten to the registry, so the version may differ from the monorepo; git submodules are not fetched; a proprietary `dshr-npm-lock.json` is used instead of `pnpm-lock.yaml`, and `allowBuilds` lives in the JSON `<home>/cordis/build-policy.json`, not in pnpm YAML; `link:`/`portal:` and workspace packages are materialized as hard-link copies, not symlinks; `devDependencies` are not installed.

### Host packages `@deepseek-ai/dsh-*`

The sidecar installs a Node resolve hook: when an installed `@deepseek-ai/dsh-*`
host package exists, its real export is preferred; built-in shims remain the
fallback for host packages the sidecar does not install:

- `@deepseek-ai/dsh-tools` — `defineTool` (normalizes `parameters` into JSON Schema), `projectToolSchema`, `ToolArgsError`, `ToolContextUnavailableError`, `TOOL_ABORTED_BEFORE_DISPATCH`;
- `@deepseek-ai/dsh-llm` — `createUserMessage`, `createAssistantMessage`, `createSystemMessage`, `createDeveloperMessage`, `createToolResultMessage`, `createMessage`;
- `@deepseek-ai/dsh-error` — `HarnessError`;
- `@deepseek-ai/dsh-brand` — `brandString`, `brandNumber` (needed by `dsh-session` 0.3.0-rc.1);
- `@deepseek-ai/dsh-skill` — `BUNDLED_SKILL_RANK`, `isSkillName`, `isModelInvocable`, `isUserInvocable`, `escapeText`, `renderSkillContent` (used by the official `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`).
- `@deepseek-ai/cordis` — `Service`/`Context`: `Service` registers itself in
  the single-plugin sidecar context (`ctx.provide`/`ctx.reflect.provide`) so
  real host packages import without a full Cordis application;
  `loader.entries()` returns a read-only list for plugin conflict checks.

Other `@deepseek-ai/dsh-*` packages are not shimmed: unless the package is installed as a peer/dependency of the plugin, the import produces an explicit resolution error (an honest refusal is better than a wrong export), and official bundles with known-unsupported host packages are marked `compatible: false` in the official catalog and are not installed. Reference 0.3.0-rc.1 inventory: the packages listed above are shimmed; client-side `@deepseek-ai/dsh-client-*` and `dsh-client-ui-*` belong to the client runtime and are not substituted in the host half; `dsh-mcp-*`/`dsh-host-*`/`dsh-api-*`/`dsh-typert-*` require host services the sidecar does not have; `dsh-plugin-manager`/`dsh-settings`/`dsh-config-editor`/`dsh-official-bundles`/`dsh-app-boot` belong to dshr composition and management, not to a plugin. `file:`/`git+` specs are installed by the own resolver (git specs through the system `git`).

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

The Cordis sidecar no longer requires a system `node`: if `DSHR_NODE` is not set and the pack is not installed, `ensure_node` downloads the pinned Node **24.21.0** once (macOS/Linux/Windows, arm64/x64; on Windows a `.zip` with `node.exe` at the root) from `nodejs.org` and verifies sha256 from `runtime.rs` (`bed7eea…`, `1462cb3…`, `724282c…`, `6e1db87…`, plus `win-x64`/`win-arm64`), then unpacks it into `<home>/runtimes/node/24.21.0` and makes it active. The log sign is: `dshr: installed node 24.21.0 runtime pack at …`. To disable auto-download: `DSHR_RUNTIME_AUTO=0`; without `curl`, on a network error or a download failure the sidecar warns and falls back to `node` from PATH. Without Node and without a network the sidecar does not start and suggests `dshr runtime install`.

## Compatibility with DSH host plugins

Real DSH plugins import host packages (`@deepseek-ai/dsh-tools`, `@deepseek-ai/cordis`) and rely on the reference `ctx` surface. Since round 119 the sidecar covers this:

- **Packages**: `dshr plugin npm add` installs `peerDependencies` (host packages) too, so imports like `import { defineTool } from '@deepseek-ai/dsh-tools'` resolve from the plugin tree. Peers are host singletons: they are installed at the top level, a conflicting copy is skipped with a warning, and an unavailable peer does not fail the install (third-party plugins often pin a peer to an unpublished host version). Graph limits (1500 packages, depth 64) guard against peer cycles with a clear error instead of hanging.
- **`ctx` surface**: `effect` (disposers), `on`/`emit` (plugin events), `provide` + `get` (services), `tools.register`/`tools.list`, `systemPrompt.section`, `sandbox.confine`, `config` and resolution of a **named** `export const Config` (schema defaults) — `apply(ctx, config)` receives config as in Cordis. Since round 121 the `agents` service is a **bridge to the host agent tree**: the server publishes `/v1/internal/agents` (`LiveAgent`: id, session, parent, root, depth, title, model, started_at, monotonic revision), the sidecar polls it every 2 s and gives plugins `list()`, `roots()`, `get(id)`, `isOwnedBy(id, owner)`, `rootOf()`, `resolveName()`, `getProvider()`, plus `agent/created`/`agent/disposed` events on delta. Metadata only: no prompts and no model output cross the bridge. The `commands` service (rounds 121–123) is a plugin slash-command registry (`register`/`list`/`get`/`run`); each command is published to the agent as a `cmd__<plugin>__<name>` tool, available over HTTP (`GET /v1/commands`, `POST /v1/commands/{name}`) and in the TUI as `/name args` (with `/help` for the command list). The `settings` service (round 122) is a layered namespace registry (schema defaults → composite `base` → user layer), persisted in `<home>/cordis/settings.json`, with an API `register`/`describe`/`get`/`update`/`replace`/`mutate` plus `watch` on a scope; `configure({auto})` fixes the auto-page policy (`autoGenerate` in `describe()`, round 224), and since round 239 the descriptor reaches Web Settings: the `__dshr_settings` control tool and `/v1/plugin-settings` render the generated page — fields from schema, secret fields write-only, writes with a revision-fence. Since round 242 (C5.6d) the legacy document `<home>/cordis/settings.yaml` is imported once before the sidecar starts: JSON always wins, the source is renamed to `settings.yaml.imported`, broken YAML is logged and does not block plugins. Since round 120 a `subagents` service was added (`list`/`getProvider`/`registerProvider` + `subagent/provider-*` events): it is a provider registry, not a runtime — the agent tree lives in the host, so `start`/`startActivation` are intentionally absent, and plugins degrade according to their own duck-type checks. Config forms are created lazily (never `undefined`), because plugins read `.writable` without a null check.
- **Tool shape**: `addTool` accepts both the dshr form (`inputSchema`/`handler`) and the host form (`parameters`/`execute` from `defineTool`).

The matrix for all 11 plugins in the set is in [CONFORMANCE.md](CONFORMANCE.en.md) (captured by `scripts/conformance.py`). Verified on a real plugin: `dsh-remote@1.2.0` (59 packages after peers) loads and registers 21 `rw_*` tools; calling `rw_info` via MCP returns its actual text ("No host + workspace configured — call rw_connect…"). `dsh-mnemon@0.5.46` activates, publishes its own slots, and verifies shadow registrations via `ctx.slots.subscribe`/`getVersion` — the `subagents` service and `configForms` are in the shim, so that degradation is gone.

## Plugin market indexes (DSH format 1)

DSH ships no index source: a plugin market is a format-1 JSON file at an https/http URL or in a git repository that the user adds. Dark Harness reads the same indexes:

- in the web UI/desktop: **Plugins → Market** — add/remove a source URL, search the index (name, author, keywords, title/description), filter by the declared categories and labels, sort (index order, relevance, publish date, declared `sortKeys` and direction), page through results (`limit`/`offset`, 10/20/50/100), pick a version from the list (a version whose `engines.dsh` does not match is marked with a warning and is not blocked; only a version with known missing host capabilities can be blocked, and its confirmation offers an explicit “Install anyway” button) and install it only after a preview and explicit confirmation; loading and errors are shown in the section itself, and an http source is flagged with a warning and refused while `allow_insecure_market_indexes` is off;
- in `config.yaml`: `plugins: { market_indexes: ["https://cdn.dsh.so/market/index.json"], allow_insecure_market_indexes: false }` (user layer; `https://`, `git+https://`, `git+ssh://` and local `git+file://` sources are accepted); by default `dshr` connects the public DSH.SO index `https://cdn.dsh.so/market/index.json` (a third-party install-verified/security-audited catalog; DSH itself ships no index); set `market_indexes: []` to remove it or replace it with your own;
- API: `GET/PUT /v1/plugins/market/indexes`, `GET /v1/plugins/market/index?url=…&q=…&category=…&label=…&limit=…&offset=…&refresh=1` (also `text`, `labels`, `sort`, `direction`), `POST /v1/plugins/market/preview {url, name, version}`, `POST /v1/plugins/market/install {url, name, version, confirm: true, force?: true, allow_lifecycle_scripts?}`.

Section screenshots: [dshr-market-1440-dark.png](screenshots/ui/dshr-market-1440-dark.png) and [dshr-market-confirm-1440-dark.png](screenshots/ui/dshr-market-confirm-1440-dark.png); the full 1440×900/1280×800 dark/light matrix is in [docs/screenshots/ui/README.en.md](screenshots/ui/README.en.md).

Validation mirrors DSH's rule executor `@deepseek-ai/dsh-plugin-market-index`: `format: 1`, required `title`, `plugins[].name` (npm name), `versions[].version` (exact SemVer), `publishTimestamp` (integer Unix seconds in `[0, 10^11)`), `source` (`npm` with an optional registry; `git` with a canonical `https://` URL, a 40-hex commit and an optional `path`), localized `title`/`description` with `en` and language ids such as `en`/`pt-BR`, declared `metadata.categories/labels/sortKeys`, `engines.dsh` as a node-semver SemVer range (not `workspace:`), `data:` icons up to 32 KiB or URLs (on a git index only an absolute `https://` URL or `data:`), `publishTimestamp`, and `homepage`/`repository` per the format. Unknown fields are ignored; `null` in `plugin.metadata` and its fields means absent, while it is rejected elsewhere; an error names the JSON path (`$.plugins[0].versions[1].version …`).

Git indexes: an address is `git+https://github.com/owner/repo?path=index.json&ref=main` or `git+ssh://git@host/owner/repo.git?path=…&ref=…` (locally/offline — `git+file:///abs/repo`). `path` defaults to `index.json`; `ref` is a branch name or a full 40-hex commit (remote HEAD by default). Only `path` and `ref` options are accepted; credentials and a `#fragment` are rejected, and SSH requires a user. Reads use the system `git` (must be on PATH): `fetch --depth 1 --filter=blob:none --no-tags` into a temporary bare repository, then `ls-tree`/`cat-file` for a regular file only (symlinks and submodules are rejected), with per-command/operation timeouts, a 16 MiB limit and the shared 5-minute index cache. The `GIT_*` environment is cleared (except `GIT_SSH`/`GIT_SSH_COMMAND`), prompts/askpass are disabled, hooks/fsmonitor/submodules/gc are disabled, protocols are limited to `https:ssh` (or `file` for `git+file`), HTTP redirects are disabled, and URLs with credentials are rejected before any command runs.

Install safety: indexes are accepted over `https://` only by default; `http://` stays disabled until the user layer sets `plugins.allow_insecure_market_indexes: true` (the UI warns, and `GET /v1/plugins/market/indexes` marks such a source with `insecure` and an error). Before installing, the UI calls `POST /v1/plugins/market/preview {url, name, version}` and shows `name`/`version`/`source`/`spec`/`registry`/`commit` plus the lifecycle-script warning. `POST /v1/plugins/market/install` without `confirm: true` returns `400`; lifecycle scripts of the legacy npm fallback (`http(s)://…tgz` and a root `workspace:`) are blocked by default (`npm_config_ignore_scripts=1`) and run only with `confirm: true` + `allow_lifecycle_scripts: true`; the own resolver (npm registry, git and file specs) never runs scripts during installation and runs only those explicitly approved (`--allow-lifecycle-scripts`, `--approved-build` or `build-policy.json`). An install is refused with `400` only for a capability block (`compatibility.blocking: true`, known missing host capabilities) without `force: true`; `force: true` explicitly bypasses a capability block (`forced: true` in the success response) and changes nothing for advisory/unknown/declared targets; an `engines.dsh` mismatch never blocks installation.

Search and ordering: `GET /v1/plugins/market/index` accepts `text` (or `q`), `category`, `labels` (comma-separated, all must match; `label` is a single-label alias), `sort` (`index` by default, `relevance`, `published` by latest `publishTimestamp`, a declared `sortKeys` id or `key:<id>`) and `direction` (`asc`/`desc`; `published` defaults to `desc`, a key to its declared `order`). An undeclared category/label id matches nothing; plugins without a sort-key value follow the others in both directions, and ties keep the index order. `limit` is 1..100 (otherwise `400`), `offset` is the page shift; the response carries `total`, `offset`, `limit`, `nextOffset`, `dshrVersion` (the dshr product version) and normalized `metadata.categories/labels/sortKeys` as `{id: {title, order?}}` records. Every listed version carries `install: {spec, registry?}` and `compatibility` with a `status` of `declared-compatible | advisory-mismatch | unknown | capability-blocked` and the fields `compatible` (`true` only for declared-compatible, `null` only for unknown), `blocking` (`true` only for capability-blocked — the authoritative refusal flag), `advisory` (`true` for advisory-mismatch and unknown), `runtimeVersion` (the DSH API profile, not the product version — currently `0.3.0-rc.4`), `apiProfiles: ["0.3.0-rc.4"]`; declared-compatible adds `matchedProfile`, advisory-mismatch adds `requirements: {"engines.dsh": range}` and `exempted: false`, and capability-blocked adds `reason`, `missing`, `owner`. The `engines.dsh` check intersects the range with the DSH API profiles from `crates/server/assets/vendor/dsh-api-profiles.json` (profile `0.3.0-rc.4` from the vendor reference; prerelease semantics like DSH `includePrerelease: true`); the dshr product version is not part of the verdict and is reported separately as the top-level `dshrVersion` field (in index/preview/install responses). `defaultVersion` is the highest stable version with `blocking != true` (advisory/unknown are eligible), otherwise the highest non-blocked prerelease, otherwise `null`. `preview` exposes `compatibility`/`engines` and returns `200` for capability-blocked targets too; `install` refuses with `400` only when `blocking: true` without `force: true` (`{name}@{version} is not compatible with dshr: {reason}`); an `engines.dsh` mismatch is a warning and does not block installation. Any version listed by the index can be installed (`version` in the request body).

### Host capabilities v1

Plugin-host compatibility is described by versioned capability contracts,
separate from the dshr product version and from DSH API profiles. Authors declare
requirements in `package.json` → `dsh.capabilities`, for example
`{"schema": 1, "requires": [{"id": "host.http-routes", "range": ">=1.0.0"}]}`;
the index publisher copies the same block into `versions[].capabilities` (in v1
the Market gate reads only the index copy; no tarball/manifest is fetched). The
format-1 index validator still ignores unknown fields and never rejects the new
block; its parsing is lenient: `schema` is required and must be integer `1`,
`requires` is an array of objects with non-empty `id` (lowercase `a-z0-9`, then
`a-z0-9._-`) and `range` (node-semver, no `workspace:`), unknown keys are ignored.
A declaration with a missing/future `schema`, non-array `requires` or an invalid
element never blocks: valid siblings keep working, and repeated `id`s require all
ranges to hold. Absent or `null` `capabilities` means no explicit requirements.

The host advertises a closed `provided` set in the handshake
`{schema: 1, host: "dshr", provided: [{id, version, owner}]}`: `host.http-routes`,
`host.config-forms`, `host.sessions-snapshot`, `host.session-projections`,
`host.plugin-manager` (all `1.0.0`, owner `dshr-host`). The top-level
`hostCapabilities` field is returned by `GET /v1/plugins/market/index` and
`POST /v1/plugins/market/preview`, and by `GET /v1/internal/host-info`; the install
response shape is unchanged. The sidecar copies the field from host-info (without
a bridge or with an old server — `{schema: 1, host: "dshr", provided: []}`) and
publishes a read-only `hostCapabilities` service:
`ctx.get('hostCapabilities').snapshot()` and `ctx.inject(['hostCapabilities'], ...)`.
This is advertisement only; the server/Market, not the sidecar, decides whether an
install is blocked.

The `compatibility` verdict: (1) the curated official block (O) is authoritative
in v1; (2) explicit requirements D and the package-name legacy overlay L are
combined; (3) each requirement is checked against `provided` — an unknown id or a
range mismatch with the exact capability version yields `capability-blocked`
(`blocking: true`, `compatible: false`, `advisory: false`, `reason`, `missing`,
`owner`), with `missing` deduplicated in D→L order; (4) when every requirement is
satisfied, the normal `engines.dsh` verdict applies (`declared-compatible`,
`advisory-mismatch` or `unknown`). L uses its stored overlay reason/owner verbatim;
D gets a generated reason (`requires host capability <id>; dshr does not advertise
it` or `requires host capability <id> <range>; dshr advertises <version>`) and the
owner from the known-gap registry with `dshr-host` fallback. "Unknown" (no
declaration, no `engines.dsh`, malformed/future declaration, invalid range) never
blocks; a valid requirement on an unadvertised capability is missing, not unknown.
`force: true` bypasses only a capability block (and only then does a successful
install report `forced: true`); it is a no-op for advisory/unknown/declared.
Capability versions (`1.0.0`) are never compared with `dshrVersion` or
`runtimeVersion`.

Backward compatibility: plugins without declarations (including the 11 conformance
fixtures) keep their previous verdict; the legacy `host_service_incompatibility`
list is replaced by an overlay table (`connection`, `subagents` → `>=1.0.0`), so the
existing `@nanmicoder/dsh-agent-teams` block keeps `missing/owner/reason` but
disappears automatically once the host advertises those capabilities. The official
catalog remains curated; its `reason/missing/owner` and install responses are
unchanged. Leptos and the React shell already block on
`blocking===true`/`capability-blocked` and display reason/missing/owner, so v1
needs no new i18n strings or UI changes. The mechanics live in
`crates/server/src/host_capabilities.rs` and `compatibility_for_plugin` in
`crates/server/src/plugin_index.rs`.

Limits: the index is fetched over https:// (http:// only with `allow_insecure_market_indexes`) with redirects disabled, up to 16 MiB, cached for 5 minutes; supported versions are npm (`<name>@<version>`) and git (`git+https://…git#<commit>[&path:/…]`): the DSH spec with `&path:/dir` is translated to the syntax `git+…git#<commit>::path:dir` and installed by the own resolver (a git checkout by commit, cache, lock); git installs need `git` on the system (no `npm`). DeepSeek publishes no official index — DSH ships none; by default the public DSH.SO index is used (a third-party catalog; remove/replace it in `plugins.market_indexes`); add only trusted format-1 indexes and check the source in the install confirmation.

## Official DSH bundles and recommendations

The official entry list emulates `@deepseek-ai/dsh-official-bundles` 0.3.0-rc.1: 21 optional bundles, 2 on-demand bundles and 7 official connectors with localized `title`/`description` (`en`/`ru`), `experimental`/`hidden` flags and a `recommended` flag (for DSH recommendations: shipped optional bundles and connectors; on-demand bundles are not recommendations). Every entry has a `kind` (`optional`/`on-demand`/`connector`) and a dshr compatibility verdict.

Compatibility is explicit and honest. The catalog was re-verified on 2026-12-18
against 0.3.0-rc.1 (after t2/t4/t5/t6/t8/t9/t12/t16/t18): only
`@deepseek-ai/dsh-experimental-badge-skill-bundle` →
`@deepseek-ai/dsh-skill-badge@0.3.0-rc.1` remains installable (the plugin uses
the sidecar `skills` service; live smoke — sidecar `running: true`,
`__dshr_skills` returns `dsh-badge`). The other 29 entries carry
`compatible: false` with a concrete `reason`, a `missing` list and an `owner`:
the client UI now exists in the official shell (t4/t16/t18), so the reasons are
missing host services/session writes/`connection` (timeline, terminal,
cot-translation, session-auto-resume, connectors/exec-host UI), host packages
and bundle-patch (`cordis.patch.yml`), native/external runtimes
(computer-use, Claude Agent SDK, Codex), `mcpManager`/`worktrees`/
`sessionTitle`/`workflowEngine`/`terminals`/permission presets and
desktop-only frame forwarding. The full matrix is in
`docs/reports/official-bundles-2026-12-18.en.md`. Incompatible entries stay
visible in the catalog and recommendations, but have no install target, show
no Install button and are refused by the API; known-incompatible official names
are also blocked in the generic `POST /v1/plugins/install` and in market
installs: in the market, `preview` returns `200` with
`compatibility.status: "capability-blocked"` (`blocking: true`, `reason`,
`missing`, `owner`), `install` without `force: true` returns `400`, while
`confirm: true` + `force: true` reaches the installer (`forced: true`);
`/v1/plugins/official/install` still refuses an incompatible entry
unconditionally. `verified_against` (`0.3.0-rc.1`) is the provenance of the
`@deepseek-ai/dsh-official-bundles 0.3.0-rc.1` catalog, not a DSH API profile;
the API profile lives separately in `dsh-api-profiles.json` (`0.3.0-rc.4`).

API: `GET /v1/plugins/official` returns `{source, runtime_version, verified, verified_against, entries:[{package, name, kind, title, description, experimental, hidden, compatible, installable, installed, recommended, reason, missing, owner, verified, install:{packages:[{spec, name}], specs}}], recommendations}` (here `runtime_version` is the dshr product version, not an engines verdict); `GET /v1/plugins/recommendations` — `{source, runtime_version, verified, verified_against, recommendations}`; `POST /v1/plugins/official/install {name}` takes an official bundle name, installs its install target(s) for a compatible entry through `plugin npm add` (lifecycle scripts stay blocked), returns `400 {error, package, compatible:false, reason, missing, owner}` for an incompatible entry and `404` for an unknown one. `installable` is true only for `compatible: true` with a non-empty install target; `installed` matches either the bundle name or the installed runtime package. The Web UI shows an **Official DSH bundles** section on the Discover tab: title, package, kind, `Compatible`/`Incompatible`/`Experimental` badges, the incompatibility reason, owning component, and an Install button only for compatible, not-yet-installed entries.

## Federated plugin reviews

There is no central reviews database, but federation works peer-to-peer: every
instance keeps local reviews in `<home>/plugin-reviews.json`, exports them
read-only at `GET /v1/plugins/reviews/federation` (schema
`dshr.plugin-reviews.v1`) and can aggregate feeds of other instances/static HTTPS
hosts listed in `plugins.review_federation.sources` (`[{url, token_env?}]`). A
closed feed's bearer token is read from the environment variable named by
`token_env`; it is never stored in `config.yaml`. Only `https://` feeds are
accepted by default; limits are 16 sources, 2 MiB per feed, `timeout_seconds`,
and `cache_ttl_seconds`. Invalid entries are dropped, unknown packages are
ignored, duplicate `rating/text/at` rows collapse, and a failing feed never hides
local reviews and is reported in `federation`. `GET /v1/plugins/reviews` returns
local reviews (`source: "local"`) plus feed reviews with `source` set to the feed
URL; `GET /v1/plugins/catalog/{name}` aggregates the same reviews. The UI uses
the aggregated average/count without extra configuration. A static/public feed
is just a JSON document in the same schema; a `dshr` instance itself is a
federation node with no separate service required.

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
| `sessions`, `sessionProjections` | works | server session snapshot + live feed; arbitrary projection-unit registry `register(definition)` (`key`/`stateSchema`/`stateVersion`/`init`/`apply`/`wire {viewSchema, view, summary}`) with `stateOf`/`readerFor`/`dispose` handles, key/version sharing; `snapshot`/`snapshotData`/`getProjections`/`cachedSnapshot`/`summaryKeys`/`checkpoint`/`restoreFloor`/`viewCheckpoint`/`restore`/`hydrate`/`onChanged`/`onEventChanged`; synchronous drive at event/feed-frame time; persisted cache `<home>/cordis/projection-cache.json` and `sessionProjectionCache` service; `sessions` provides `list`/`get`/`eventLog`/`events`/`readEvents`/`thread`; events are the redacted journal (`seq`/`type`/`at`/`turn_id`/ordinal/preview), `side`/`rewind` origins, stable TurnIds (C1.1/C5.3, t6) |
| `sessionProjectionCache` | works | persisted projection cache: `cachedSnapshot(header, keys?)` serves client views from checkpoint rows without the log (checks lifecycle `createdAt`/`cwd`/`isSeeded` and `stateVersion`), `invalidate(id)` drops a session's rows; atomic write, `<home>/cordis/projection-cache.json` v1 |
| `configForms` | works | lazy forms, relay to the server store (C1.2/C5.6) |
| `pluginManager` | works (facade with an equivalent) | `list`/`listBundles({names})` return an array of BundleInfo-compatible records over `/v1/plugins/*` (`names` filter; `name/package/official/availability/version/enabled/installed/optional/removable/rows`), `status`, `setPluginEnabled`, `installBundle`/`removeBundle` preserve the response `error`/`body` (C5.5); `installBundle(spec, {approvedBuilds})` forwards approved build packages to `/v1/plugins/install` (the older `allowBuilds` array is an alias), and the response carries `pendingBuilds`/`approvedBuilds`; the DSH pnpm manager (bundle patches, registry plans, version exemptions, pnpm-lock) is not ported — install/remove go through the `dshr plugin npm` CLI, while the package resolver (t8) supports registry/aliases/workspace/file/git, lock and offline; `plugin-manager-probe` conformance |
| `webServer` | works | plugin loopback routes, server proxy (C1) |
| `slots`, `locale` | works | slot registry / bridge locale (C-lite) |
| `agents` | works | bridge to the host agent tree (`/v1/internal/agents`) |
| `settings` | works (config-engine equivalent) | `register/describe/get/update/replace/mutate/watch` on the scope and the service; layers schema defaults → base → profile (`configEditor`) → user, numeric revision, provenance `value/base/profile/user/revision/applies` in the descriptor; a write is validated against the full schema before persistence and a rejected value leaves the document/revision untouched; cloning layers isolates ordinary data and preserves live references (`volatile()`/symbol protocol) instead of flattening them into `{}`; persistence `<home>/cordis/settings.json` (C5.6a, round 224): a plugin's `Config` is its namespace under the package name, the value goes to `apply(ctx, config)`, `configure({auto})` sets `autoGenerate` in `describe()`; C5.6c (round 239): `__dshr_settings` + `GET/POST /v1/plugin-settings` + generated page in Settings (fields from schema, secret fields write-only, revision-fence); C5.6d (round 242): legacy `settings.yaml` is imported before the sidecar starts (`.imported`, JSON wins); DSH profile-patch rows and migrations are implemented by the t5 equivalent (see `configEditor`) |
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
| `skills` | works (providers) | `registerProvider(factory)` → control object `{signal, invalidate}`; `signal` is the sidecar-lifetime AbortSignal and `invalidate()` drops the cached provider so the next `__dshr_skills` recreates it; bodies are loaded via `__dshr_skills` (ADR-050) |
| `sandboxPolicy` | works (equivalent) | `defaultMode`/`workspaceRoot`/`additionalWritableRoots` from `host-info.sandbox` (mapping the server permission mode), `resolve({session, mode})` (session cwd/workspace, session grants), `registerWritableRoot(session, absoluteDir)` returns a disposer, `overrideOf(session)` reads the projection when present; real enforcement stays in the Rust host, sidecar registrations are advisory |
| `spillStore` | works | `saveText({owner:{sessionId}, source, suggestedName, content})` writes a private file under `<workspace>/.dshr/spills/session-<sha256>/<random>-<safeName>` (or `host-info.spillRoot`/`DSHR_SPILL_ROOT`), returns `{locator, bytes, retrievalHint}`; session/file names are sanitized, directory 0700, file 0600; storage errors reject the promise |
| `configEditor` | works (profile engine) | Reference contract `entries()`, `configuration()`, `edit()`, `editRow()`, `insert()`, `remove()` plus `watch()`/`revision`; profile document `<home>/cordis/profile.json` (version 2, patch items `insert`/override), `documentPath` names it; layers schema defaults → base → profile → user (`settings.json`), `configuration()` returns `inherited`/`override`/`inserted`; every mutation runs under a cross-process lock (`profile.json.lock`, `DSHR_CONFIG_EDITOR_LOCK_MS`) with atomic file replacement and a revision fence on the entry snapshot or `options.expectedRevision`; the candidate is validated against the full Config schema before persistence (fail-closed: a rejected value or a structurally invalid schema leaves document/revision untouched); a profile edit shadowed by the higher user layer is refused; `insert` adds a row only for this sidecar's module (a foreign module row cannot start and is refused with rollback), `remove` removes only a row listed by `insert`; a profile-owned row belongs to its sidecar (one module per sidecar); a `disabled` row is available to `editRow` and stores its config as given; v1/`entries`/`rows`/item-list documents migrate to v2 at boot, newer versions are refused without overwrite; `supported: true` is kept for older probes |
| `attachments`, `inputTriggers`, `directoryPicker`, `connection` | explicitly unsupported (client/shell-only) | `ctx.get(name) === undefined`, `ctx.inject([name], …)` does not call the callback, each reason is in `ctx.dshr.unsupportedServices` and `ctx.unsupportedServices`; the conformance probe checks there is no TypeError |

`agentPresets`, `agentDefaultModel`, `workspaceRegistry`, and `pluginPackages` read `GET /v1/internal/host-info` (internal token): presets, default preset, active provider/model, workspaces, the Cordis package list, the current workspace (`workspace`), the spill directory (`spillRoot`), and the sandbox policy (`sandbox: {defaultMode, workspaceRoot, additionalWritableRoots}`). `sessionPersistence`/`sessionQuery` read `/v1/internal/session-snapshot`, `jobs` — `/v1/internal/jobs` (list/output/kill), `llm.stream` — `/v1/internal/llm/stream` (NDJSON; text/thinking/image/tool input). All snapshots are refreshed in the sidecar at least once every 5 seconds.

Skill providers (round 223, [ADR-050](adr/050-plugin-skill-providers.en.md)): `ctx.skills.registerProvider(factory)` is called lazily, `factory(control)` returns `{name, list, get}`; the host fetches candidates with the `__dshr_skills` control tool, and bodies only when the model actually loads a skill. `factory(control)` receives `signal` (the sidecar-lifetime AbortSignal) and `invalidate()`; invalidate drops the cached provider so the next lookup recreates it and sees the changed catalog. Boundary: providers are sidecar-scoped and not per-agent (DSH per-agent providers are not bridged).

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

### Plugin frames in the official shell (t16)

The official React shell on `/` and in desktop starts a plugin host: registry
frames for all `/v1/plugins/clients` (URLs with `shell=official`) report
registrations through the bridge, and every entry enters the official SlotCore
as a React iframe wrapper (`iframe.dshr-plugin-slot-frame`). The host handles
`ready`, `slots`, `resize`, `error`, `action` (including owner callbacks),
`store` (read/write/remove in `dshr.store.<plugin>.<key>`),
`config-form-read`/`config-form-mutate`, `theme` and `shell-context` (sessions,
theme, `language`); `GET /slot-catalog.json` provides the slot catalog used to
separate standard props from ownerProps. Small ownerProps travel in the URL,
large ones in a message after `ready`, and the bridge remounts the boundary so
a late owner share does not leave the slot in error. The t16 remainder is closed by t18 (2026-12-17): plugin chain
election, nested `children`/anchor slots (with ownerProps and `anchor-size`)
and builtin capture work in the official shell; Leptos `/legacy` remains the
fallback. Remaining boundary: a chain slot with plugin candidates does not use
a stock fallback when every candidate declines; `panel`/dshr slots without an
official region do not render.

### Own UI stack inside a slot (`dsh.client.runtime`)

React is not baked into every bundle: inside a slot use one of the approaches below, or request the host shared runtime (`host_modules`, React 19.3.1, see below); the shell is the official React shell, Leptos `/legacy` is the fallback (ADR-003/ADR-013 §5).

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

Runtime rules: package-relative path (confinement like the bundle), classic script (not ESM), ≤ 8 MiB, content containing `</script>` is rejected (400), CSP stays network-free, there is no separate signature for the runtime (it is part of the plugin package). Each frame loads the runtime again — that is the price of isolation. The example uses React 18 UMD; the host shared runtime is React 19.3.1: rendering, `useState` interactivity, and `ctx.onTheme` are verified in smoke.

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

**Services `sessions`/`sessionProjections` (C1.1, live stream since C5.3–C5.4b, t6: projection registry, persisted cache, event-log/thread RPC).** The server publishes the internal URL and per-run token in `<home>/cordis/host.json`. The sidecar is hydrated with a snapshot (`GET /v1/internal/session-snapshot`, recent ≤50 sessions: id/title/cwd/model/turns/steps/usage events/`llm_ms`/`turns_detail`, `turn_outline`, `last_seq`, lineage fields `parent_session`/`origin`/`delegation_depth`/`root_session`, and `events` — the redacted journal: every event with `seq`/DSH-like `type`/`at`/stable `turn_id` and turn ordinal; `user/message` and `assistant/message` carry only bounded previews (≤50/120 characters), `tool/result` carries `tool_call_id`/`name`/`is_error` without content, `compaction` only `replaced_until_seq`), and then lives on the `GET /v1/internal/session-events` stream (`event: session` — the same record as in the snapshot; `resync` on lag → rehydration, reconnect with backoff). There is no five-second polling; the snapshot is only for hydration/recovery.

`ctx.get('sessions')` provides `list()`/`get(id)`; a session object carries `header.createdAt`, `header.cwd`, `header.parentSession`, `header.origin`, `header.delegationDepth`, a DSH-shaped `log`/`events` (`{type, seq, time, data}`; `data.turnId` is the durable journal TurnId), `seq` (cursor `lastSeq + 1`), `lastSeq`, `inheritedEventCount`, `eventAt(seq)`, `snapshotEvents(from, to)`, `readEvents(from, to)` (Promise), and `thread {parentSession, rootSession, origin, delegationDepth, children}`. `sessions.eventLog(id, {fromSeq?, toSeq?})`/`sessions.readEvents(id, from, to)` return the full redacted event log; `sessions.thread(id)` returns the lineage (root, ancestors, children and `lineage` with every tree session's events). Parent/child links come from `parent_session` in the journal header: fork sessions get a parent, while subagent sessions (server and CLI) get `origin: "subagent"` and a `delegationDepth` one above the parent; the fork/session RPCs preserve `origin: "side"` and `origin: "rewind"`; `rootSession` is computed by walking the parent chain.

`ctx.get('sessionProjections')` implements the reference registry and read forms: `register(definition)` accepts `{key, stateSchema, stateVersion, init(header, inheritedEventCount), apply(state, event), wire?: {viewSchema, view(state), summary?}}`, validates a non-negative `stateVersion` and `parse()`-capable schemas, and returns an awaitable handle (`stateOf(session)`, `readerFor(session)`, `dispose()`); same `key`/`stateVersion`/`summary` registrations share one unit and a reference count, while an incompatible version or `summary` is rejected; the last `dispose` removes the key from live drives and snapshots while retained handles stay readable. The drive is synchronous: when a live event arrives (a feed frame or snapshot update), `apply` runs before the handler returns, `onChanged` fires for each changed `view` (`Object.is` comparison), then `onEventChanged` once per event; `asOfSeq` is the shared read cursor. Built-in `sessionStats`/`tokenUsage`/`turnOutline` units register through the same contract (a plugin with the same key replaces the built-in unit). Read forms: `getProjections(session, keys?)`/`snapshot(session, keys?)`/`snapshotData(data, keys?)`/`getProjectionsFromCache(session, keys?)`/`cachedSnapshot(session, keys?)` → `{asOfSeq, values, meta}`; `summaryKeys()` is the stable `sessionStats`/`tokenUsage` set (excluding `turnOutline`); `checkpoint(session)`/`restoreFloor(checkpoint)`/`viewCheckpoint(checkpoint, keys?)`/`restore(checkpoint, events, baseSeq, header, inheritedEventCount)`/`hydrate(session, checkpoint, events, baseSeq)` — checkpoint/restore; `stateOf(session, key)` is the deprecated read. `meta[key]` contains `{seq, stateVersion, registered, error:false}`. `values.sessionStats.llmMs` is the real sum of step latencies from the journal (C5.4b); `values.tokenUsage` is the lifetime usage aggregate.

Persisted projection cache: checkpoint rows `(key → {ver, seq, val})` are written atomically to `<home>/cordis/projection-cache.json` (version 1) with the lifecycle `createdAt`/`cwd`/`isSeeded`; on a cold read a unit starts from a row with matching `stateVersion`/lifecycle and folds only events after its `seq`, while an incompatible or corrupt row leads to a full fold from `init`. The `sessionProjectionCache.cachedSnapshot(header, keys?)` service serves views without reading the log; `invalidate(id)` drops a session's rows.

`values.turnOutline` is the `@deepseek-ai/dsh-session-turn-outline` reference projection: an array of `{turn, seq, prompt, response}` strictly increasing by `turn` (`turn` is the 1..N ordinal of `turn/start`; `seq` is that event's seq). `prompt` previews the turn's first human message (collapsed whitespace, ≤50 characters with an ellipsis), `response` previews the last text-bearing assistant message committed only at `turn/end` (≤120 characters). Full prompts, messages and tool results never enter the snapshot — only these bounded previews; while a turn is open `response` stays empty until `turn/end`.

Privacy: the redacted event-log and thread RPC carry only bounded previews and metadata; full prompts, messages and tool results stay on the server. `summaryKeys()` is derived from live registrations (built-in `sessionStats`/`tokenUsage` are summaries, `turnOutline` is not). `side`/`rewind` origins are created by the RPC (`session.fork {origin}`, `session.rewind`) and preserved in the lineage.

C1 status: SSE/chunked responses are proxied without the 15-second timeout (round 137), WebSocket upgrades are tunnelled since C4.2, `registerFallback` is supported since C1.5; `kind: "exact"` and `kind: "prefix"` are supported (longest-prefix), no other kinds. Plugin routes require auth per ADR-052; when bound outside loopback the server answers 403 unless `--allow-lan-plugin-routes` is explicitly passed.

### webServer and configForms per the reference contract (C1.4)

Host services are aligned with the `deepseek-ai/deepseek-harness` sources:

- **webServer** (`packages/host/webserver`): exact and prefix — independent tables; a duplicate `(kind, path)` throws `webserver: duplicate ... route`; the path must be an absolute pathname without a trailing `/`, `?`, or `#`; `webServer.getOrigin()`/`port`/`protocol` return the dshr server origin from the host bridge; `registerFallback` is supported since C1.5, `registerUpgrade` (WebSocket) — since C4.2: the sidecar keeps an exact-path table of upgrade routes (a duplicate path throws, path rules as for HTTP routes) and tunnels the upgraded connection into dshr; `upgrades` are visible in `GET /v1/plugins/status`;
- **ctx.baseUrl**: like the loader-context reference — the `file://` URL of the plugin package root (host halves like `dsh-plugin-studio` read it for path resolution);
- **configForms** (`packages/client/ui-settings/src/client/config-form-types.ts`):
  snapshot exactly `{status, value, base, user, revision: number, writable}` with
  stable identity between reads, `mutate(ops, expectedRevision?)` with atomic
  `set`/`unset`, `set`/`unset` helpers, numeric revision-fence. The browser form is a
  view of the server store through the shell relay (`config-form-read`/
  `config-form-mutate`), so edits survive reload; host halves use files under
  `<home>/cordis/config-forms/`; a shared `<file>.lock` and revision-fence (CE-2).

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

The host half gets `ctx.get('pluginManager')`: `list()`/`listBundles()` and `status()` read the registry, `setPluginEnabled(name, enabled)`, `installBundle(spec, {approvedBuilds})`, and `removeBundle(name)` change it. Calls go to the server's `/v1/plugins/*` with the per-run `x-dshr-internal-token` from `<home>/cordis/host.json`; the user's bearer token is not given to the plugin. The server's JSON is returned, errors — `{ok:false, error}`. This is a **facade** over dshr CLI operations (`plugin npm add/remove/enable/disable`), not a port of the upstream `PluginManager`: bundle patches, registry plans, pnpm build policy (dshr uses its own `build-policy.json` `approvedBuilds`/`pendingBuilds`), and pnpm engine version-exemptions are not reproduced.

### Shadowing the core built-in renderer (C5.1)

The built-in `conversation.chat.node` renderer is the same keyed-cell entry as a plugin registration, with priority `CORE_RENDERER_PRIORITY = 0`:

- a plugin shadows the built-in renderer **only with `priority < 0`** (reference `dsh-genui` registers `assistant-step` with `priority: -1`); a registration with the default priority leaves the built-in view and documents intent;
- only `keyed` cells are shadowed (`conversation.chat.node` by node key); shell `single` cells remain shell-owned;
- **builtin-capture (t3, 2026-12-17)**: the built-in chat views are entries of the frame's SlotMap: 16 `conversation.chat.node` kinds at `priority: 0` and `conversation.chat.reasoning.body` at `priority: 100`. `slots.entries()` returns them in reference shape (`component`, `options`, `inject`, live `children`), `entriesOfSlot()` returns the shadowing heads per cell. A plugin shadows the cell with `priority < 0` and captures the built-in component (as `dsh-genui` does for reasoning); registering at priority 0 into an occupied built-in cell is a SlotCore error. Built-in entries are never published to the shell as plugin slots; the shell renders its own Leptos builtin while the cell is not shadowed, and a captured built-in component in the frame renders the node data from the owner props ([ADR-042](adr/042-c-full-phase.en.md));
- when there is no plugin, the cell is always rendered by the shell (invariant I1 of ADR-042); a **crashed winning frame** returns the built-in view: the shell remembers `error` per frame token (`renderer_errors`) and resolves the cell to builtin, and the row gets `data-renderer-state="builtin|plugin"` and `data-renderer-token` for diagnostics. An empty render (null component) is a plugin decision, not a failure: the reference does not substitute the built-in view for it.

### Slot-level `inject`, generators, and `configForms` (C1.2)

Real settings plugins use slot contracts that C-lite did not have:

- **seat `inject`**: `ctx.slots.register({ name, inject: () => ({...}) }, Component)` — returned props are added to the component on mount; if the factory threw (depends on a missing host service), the component renders degraded, and the plugin is not marked failed (the event is written to the frame log);
- **Cordis generators**: factories of `slots.inject`, `ctx.inject`, and `ctx.effect` can be `function*`; the body runs, all `yield` disposers are stored, and on teardown they are called in reverse order. This unblocked `dsh-plugin-studio`, which registers tabs with a generator;
- **`configForms`**: `ctx.get('configForms')`/`ctx.configForms` exposes
  `get(entryId)` with the form (`getSnapshot`, `subscribe`, `mutate(ops, revision)`).
  In the frame it is a view of the server store through the shell relay
  (`config-form-read`/`config-form-mutate`), so edits survive reload; host halves
  get the file-based variant from bootstrap (`<home>/cordis/config-forms/<entry>.json`),
  a shared `<file>.lock` and revision-fence.

Effect: `dsh-plugin-studio` renders real tabs in Settings (`settings.plugins.tab`, its own CSS, honest error states when host routes are absent), and `dsh-plugin-debugging` renders a settings card in Plugins (`plugins.bundle.config`) with a working toggle and save in the form.

### Host shared module table (`dsh.client.host_modules`)

A half can request the host shared runtime (tier B, [ADR-040](adr/040-react-client-half.en.md)):

```json
{ "dsh": { "client": {
  "platform": "web",
  "entry": "client.js",
  "host_modules": ["react", "react-dom/client"]
} } }
```

Available ids: `react`, `react/jsx-runtime`, `react/jsx-dev-runtime`, `react-dom`,
`react-dom/client` — the official `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4`
(React 19.3.1, `dshr_cordis::client::HOST_RUNTIME_VERSION`) — and the vendored
official `@deepseek-ai/dsh-client-ui-*` (14 core packages, see below); an unknown id
is rejected at discovery. The `dsh.client.runtime`/`host_modules` contract version
`1.2` is published in `/v1/health.client_contract`; `/v1/plugins/clients` exposes
`runtime_bytes`/`runtime_sha256`.

How it works:

- the host page of a frame adds one classic script
  `<script src="/v1/runtime/react-19.3.1.js" data-dshr-shared-runtime="1"></script>`
  before the bundle; it is the only artifact per page, the browser caches it
  (`Cache-Control: public, max-age=31536000, immutable`) and receives
  `X-DSHR-Runtime-Sha256`; the `dsh.client.runtime` limit is 8 MiB, checked already at
  discovery;
- the runtime publishes the ids in `window.__DSHR_MODULES__`, so `require("react")` /
  `require("react-dom/client")` work in module-table bundles; a plugin-shipped
  `dsh.client.runtime` (if declared) runs after it and can override entries;
- each iframe has its own JS realm, so the runtime executes in every frame; "one
  version per page" means one versioned artifact and one network load, not one shared
  JS context;
- CSP of the frame stays strict: `default-src 'none'`, external network forbidden;
  only the server origin is allowed — `script-src ... <origin>` and
  `connect-src <origin>`; frames without `host_modules` are fully network-free
  (`connect-src 'none'`). For eval-based bundles there is an opt-in
  `--allow-unsafe-eval` (default off): `'unsafe-eval'` only in the plugin frame's
  `script-src`, the shell is unaffected, `/v1/health.unsafe_eval` reflects the flag.

Unified shell context (`shell-context` v1): the shell is the single owner of state
(theme, `wide`, current session, session list); the bridge publishes read-only
`ctx.get('shellContext')` (`getSnapshot`/`subscribe`) and the `useShellContext` hook;
`host-state` is accepted as an alias. C-full boundaries (refreshed by t2/t3):
38 official ui packages are vendored (14 core + 24 feature), owner decisions for
the remaining 29 reference packages are in
`crates/server/assets/vendor/decisions.json`; built-in capture is implemented by
t3 (2026-12-17), an automatic golden diff is an accepted boundary; the official shell is the stock shell on `/` and in desktop (t4, 2026-12-17),
Leptos is the `/legacy` fallback; plugin frames and slots also mount in the
official shell through its SlotCore (t16, 2026-12-17); `/next` and
`/conversation-probe?demo=shell` are alias/probe routes.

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
- `ctx.get('locale')` / `ctx.locale` — a service with `getSnapshot()` → `{active, locale}`, `register(ns, dicts)`, `subscribe(listener)` and `bind(ns)` (returns `t(key, params)`). The active language follows the shell `ui.language` (ru/en, t12/FP-8) through `host-state.language`; switching the language in Settings updates the frames without a reload. Missing keys in the active language fall back to English, unknown keys stay the key;
- `ctx.inject(deps, callback)` — reference fiber helper: `callback(inner)` is called only if **all** dependencies resolve, otherwise it is not called (optional integrations `betterSidebar`/`sidebarRight`/`webTerminals`, etc. simply are not mounted — DSH plugins are designed for exactly this kind of degradation).

The last frame error is available from inside as `window.__DSHR_LAST_ERROR__` (`{message, stack}`) — this simplifies diagnosing real-plugin incompatibility.

**Design system:** frames receive the vendored official `@deepseek-ai/dsh-client-ui-*` (38 packages: 14 core (`ui-primitives`, `ui-theme`, `ui-slots`, `ui-renderer`, `ui-layout`, `ui-sidebar`, `ui-workspace`, `ui-conversation`, `ui-chat`, `ui-context-menu`, `ui-shortcuts`, `ui-responsive`, `ui-session`, `ui-react`) and all 24 feature packages; React 19.3.1) and the `--dsw-*` design tokens; accepted boundaries and the owner decisions for the remaining 29 reference packages are in `crates/server/assets/vendor/decisions.json` (`reference-ui-packages.txt` — 67 packages: 38 vendored, 28 equivalent-in-shell, 1 external boundary AB-2), unknown components are not promised. `React.memo`/`forwardRef` are accepted as a slot type; keyed registrations without `id` get `<slot>:<key>`, `ctx.get('slots').entries(key)` returns the reference shape; locale — `ctx.locale.register`/`t()`, timers are cleared with the frame.

**Conformance (n=11):** real MIT plugins with an upstream client half, unmodified (only `host_modules` added to the manifest):

- `@kt11/dsh-deepseek-balance@0.2.1` — React card in `sidebar.footer.action`, its own CSS, popup on click; the **host half is real** (not a stub): its routes `/dsh-balance/deepseek` and `/dsh-usage/*` are served through the C1 proxy. Without a key the card shows its own `not-configured` branch, with a key in the environment — the real balance; usage routes that depend on session services still return empty data (C1 limitation);
- `dsh-remote@1.1.2` — registers React slots in `conversation.session.header.*`, `sidebar.workspaces.directoryFlow`; activates without errors, optional services (`betterSidebar`, `sidebarRight`, `webTerminals`) are absent and integrations are not mounted — standard degradation;
- `@ruoyang/dsh-plugin-deepseek-balance@1.0.2` — floating badge in `shell.overlay` with `ctx.effect`/`ctx.interval`/`ctx.locale`;
- `dsh-genui@0.3.3` — GenUI toggle in `conversation.input.left`, registrations via `React.memo` and the keyed slot `conversation.chat.node`;
- `dsh-session-superagent@0.10.12` — composer dock (`conversation.composer.dock`);
- `dsh-mnemon@0.5.46` — a large multi-region plugin; activates and publishes slots, verifies its own shadow registrations via `ctx.slots.subscribe/getVersion/entriesOfSlot`;
- `@99galaxy/dsh-plugin-market@1.2.2` — a sidebar entry; uses only `react`; `dsh-plugin-codegraph-panel@0.6.5` — a panel in `settings.section`; `@goodandready/dsh-plugin-notify@0.4.9` — rows in `plugins.item` / `plugins.row.config`.

All eleven fixtures are in `crates/cordis/tests/fixtures/` (sha256 in `package.json`). `@michengai/dsh-archive-manager` requires `unsafe-eval` in CSP (opt-in `--allow-unsafe-eval`, disabled by default; not in n=11); `@michengai/dsh-skills-manager` no longer reproduces the former initialization failure since round 222 (TECH-DEBT) and receives the `skills` service.

C-full is closed at the scope of local owner-scope parity (t8, 2026-12-16): the design-system and SlotMap leftovers no longer "wait for tier C" — official core packages are vendored and shell-context, owner-renderer, store-seats, `hoc` anchors and the full chat view are implemented; accepted boundaries (`/` and desktop serve the official React shell since t4, its plugin frames/slots since t16 on 2026-12-17, Leptos is the `/legacy` fallback; golden diffs are manual; all 24 feature packages are vendored by t2 on 2026-12-17; builtin capture is implemented by t3 on 2026-12-17) are recorded in [C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.en.md) and [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md).

Routes:

- `GET /v1/plugins/clients` — list of halves (`name`, `package`, `platform`, `entry`, `bundle`, `immediately`, `inject`, `runtime`) and parse errors;
- `GET /v1/plugins/{name}/host?token=…&theme=light|dark[&frame=…&mode=registry|slot&slot=…&id=…&context=…]` — host page for `<iframe sandbox="allow-scripts">`; the token is needed only for serving it. `frame` — an opaque shell token (echoed in messages), `mode=slot` + `slot`/`id`/`context` — render one registration; invalid values → 400. If the half has `dsh.client.runtime`, its source is embedded in the page before the bundle;
- `GET /v1/plugins/{name}/asset/{capability}/{path}` — package files by capability (no bearer token; the path is canonicalized and does not leave the package; ≤ 8 MiB);
- `GET /v1/runtime/react-19.3.1.js` — shared module runtime (React 19.3.1 + `bootstrap.js`); public, `immutable` cache, `X-DSHR-Runtime-Sha256`; sources and checksums — `crates/server/assets/runtime/` (`scripts/check-runtime-assets.sh`);
- `GET /v1/plugins/{name}/client.js?token=…` — bundle as a separate file for debugging;
- deep link `/?token=…&plugin=demo` opens the panel; the page connects automatically when the token is in the URL or localStorage.

Limitations: `dsh.client.external` is not connected — the bundle is self-contained or takes modules from `dsh.client.runtime`/`host_modules`; arbitrary injection into the shell DOM is unavailable (only regions from the table); `ownerProps`/hooks/chain/hoc semantics are implemented to the C-full scope (t8); all 24 official feature packages are vendored (t2), but mounting them in the default shell is t4 scope; contract 1.2 and checksums are described in `/v1/health.client_contract`.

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
For `file:` and git specs the name comes from the package `package.json`; `--name` sets the config name (for legacy URL specs it is also needed when the name cannot be derived from the spec). After installation the watcher picks up the config (or `POST /v1/plugins/reload` / the Reload button).

## Sidecar

Sidecar plugins use MCP (stdio or Streamable HTTP) — no separate protocol is needed:

```sh
dshr plugin add fs --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
dshr plugin add remote --url https://mcp.example.com/mcp
```

Tools: `mcp__<server>__<tool>`, resources/prompts — as in [MCP](MCP.en.md).

## Limitations

- Two ABIs: a legacy JSON core module on wasmi and component model/WIT on wasmtime (both — JSON via a string).
- WASM: no hot reload (restart only), no grant cache; memory cap, sha256 and Ed25519 signature exist, but there is no key revocation or transparency log (CT-like) — accepted boundary t9/AB-5.
- Cordis: hot reload exists (watcher + endpoint), capability grants exist; the client half — 38 official vendored ui packages (14 core + 24 feature; React 19.3.1), contract 1.2, shell-context v1, SlotMap/owner-renderer/store-seats, conformance n=11; the remaining 29 reference packages carry owner decisions (28 equivalent-in-shell, 1 AB-2), `/` and desktop serve the official React shell (t4), Leptos is the `/legacy` fallback, golden diffs are an accepted boundary, builtin capture is implemented (t3); host services/config/thread are equivalents with boundaries (t5/t6), the pnpm manager (bundle patches/registry plans/version exemptions) is not ported, the package resolver is pnpm-compatible (t8).
- Installation: own resolver with CAS/lock/npm aliases, `workspace:` (in a local monorepo and rewritten for a registry install), `file:`/`link:`/`portal:` and git specs (including transitive git dependencies); the legacy `npm` fallback serves only `http(s)://…tgz` and a root `workspace:` spec; lifecycle — `build-policy.json` (opt-in only); native addons — opt-in.
- Market: format-1 indexes (http(s)+git), preview/confirm, official bundles (1 compatible), DSH API profile `0.3.0-rc.4` from `dsh-api-profiles.json` (`engines.dsh` is advisory, only known missing host capabilities block, with an explicit `force: true` bypass); reviews are local + peer-to-peer `plugins.review_federation` feeds (no central service).
- The sidecar has no separate manifest format — the MCP config.
- No external blockers: Windows Authenticode and Apple Developer ID are not planned (owner decisions, personal use; B1/B2 removed); the full register is [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.en.md).

## Client contracts after t8 (16.12.2026)

- **Contract version.** The `dsh.client.runtime` / `dsh.client.host_modules`
  contract version `1.2` (bridge protocol `1.2`, major `1`) is published in
  `GET /v1/health` → `client_contract`: `version`, `major`, `bridge_protocol`,
  `host_runtime_version`, `host_modules`, `runtime_max_bytes`,
  `host_runtime_sha256`, `branches` (`plugin_runtime`/`host_modules` — both
  `active`), `signature: "package-integrity"`. A frame sees the version in
  `window.__DSHR_CLIENT_CONTRACT__` and `ctx.contract`.
- **Size and checksum.** `dsh.client.runtime` is limited to 8 MiB already at
  discovery (and again when the host page is served); discovery publishes
  `runtime_bytes` and `runtime_sha256` in `GET /v1/plugins/clients`. The shared
  runtime artifact returns `X-DSHR-Runtime-Sha256`, and the same digest is in
  `/v1/health`. There is no separate JS-runtime signature: integrity is
  provided by the package (npm/integrity) and the checksum; this is a recorded
  boundary.
- **Deprecation plan.** Both branches stay active; removing a branch requires a
  major contract bump and a separate ADR. The bridge accepts the legacy
  `host-state` message name as a `shell-context` alias.
- **`dsh.client.external`.** Explicitly unsupported: discovery returns the
  error "dsh.client.external is not supported: the client half must be
  self-contained …" (AB-3). The bundle is self-contained or uses
  `dsh.client.runtime`/`host_modules`.
- **Single shell context.** The shell is the single state owner and sends
  frames `shell-context` (`version: 1`, `source: "shell"`: theme, `wide`,
  current session, session list). The bridge publishes the read-only service
  `ctx.get('shellContext')` (`getSnapshot`/`subscribe`, no `mutate`) and the
  `useShellContext(selector)` hook; `ctx.get('sessions')` and the other host
  hooks read the same store. There is no independent mutable copy in a frame.
- **Design-system vendor.** 38 official ui packages are vendored: 14 core
  (primitives/react/theme/slots/renderer/layout/session/sidebar/workspace/
  conversation/chat/context-menu/shortcuts/responsive) and all 24 feature
  packages (`ui-account-notifications` … `ui-workflow-run`) at version
  `0.2.3-alpha.4` with LICENSE, checksums, README.dshr.md and provenance in
  `decisions.json`. The pinned reference list (`reference-ui-packages.txt`), the
  owner decisions for the remaining 29 packages (`decisions.json`: 28
  equivalent-in-shell, 1 external boundary AB-2) and the gate
  `scripts/check-vendor-inventory.py` live in `crates/server/assets/vendor/`;
  `scripts/vendor-ui-smoke.mjs` materializes the entry of every vendored
  package. Missing feature packages are not promised.
