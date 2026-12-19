[Русский](MCP.md) | English

# MCP

Two transports are supported: stdio and Streamable HTTP. Tools get the names `mcp__<server>__<tool>`; for each server, `mcp__<server>__list_resources` and `mcp__<server>__read_resource` are also registered.

## stdio

```yaml
mcp:
  servers:
    - name: filesystem
      command: npx
      args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
```

## HTTP

```yaml
mcp:
  servers:
    - name: remote
      url: "https://mcp.example.com/mcp"
      headers:
        Authorization: "Bearer ${TOKEN}"
      oauth:
        token_url: "https://auth.example.com/token"
        client_id: "dshr"
        client_secret: "${CLIENT_SECRET}"
        scope: "mcp"
```

`${TOKEN}` is not expanded automatically — substitute the value via an environment variable or a config profile. The client sends `Accept: application/json, text/event-stream`, supports JSON and SSE responses, and remembers `Mcp-Session-Id`.

For an HTTPS server with an internal/self-signed CA, set the server's `ca_bundle` field to a PEM path: those extra roots are added to the built-in roots; other HTTPS servers are unaffected.

## CLI

```sh
dshr plugin add filesystem --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
dshr plugin add remote --url https://mcp.example.com/mcp
dshr plugin list
```

## Resources and prompts

- `mcp__<server>__list_resources` — a list of `uri/name/description`.
- `mcp__<server>__read_resource` — read by `uri` (text contents; binary is marked).
- `mcp__<server>__list_prompts` — a list of prompts and their arguments.
- `mcp__<server>__get_prompt` — get a prompt by name (`name`, `arguments`) and return the messages.

## Sampling

A server can request generation via `sampling/createMessage` over stdio or HTTP. For HTTP the client keeps a GET-SSE stream and responds with POST; the capability is announced only when a provider is present. The harness calls the model and returns:

```json
{"role":"assistant","content":{"type":"text","text":"..."},"model":"...","stopReason":"endTurn"}
```

HTTP sampling works via GET-SSE outside a client call; stdio — while waiting for the response.

## Boundaries

- Elicitation: stdio servers may call `elicitation/create`; the question goes to the active interface (TUI modal / Web dialog), the answer returns as `accept`, cancellation — `decline`. String fields (including `enum`) are supported; HTTP: elicitation is handled both in the POST response (SSE) and in the background GET-SSE stream while a tool call is active; outside a call the request gets `decline`.
- OAuth: client-credentials on connect, then `refresh_token` after `expires_in` (30 s margin) and a single retry after `401`. If the server returned a new `refresh_token`, it is saved; `scope` is passed in both grants.
- GET-SSE is used for HTTP sampling; other server-notifications are ignored.
- Prompts are supported for stdio and HTTP.
- The HTTP session lives in the client's memory; a reconnect is a new `initialize`.

## Sandbox

stdio servers run in the platform sandbox (Seatbelt/Landlock/AppContainer) by
default. The policy is configured per server:

```yaml
mcp:
  servers:
    - name: filesystem
      command: npx
      args: ["-y", "@modelcontextprotocol/server-filesystem", "."]
      sandbox:
        mode: workspace-write   # read-only | workspace-write | danger-full-access
        network: allow          # default: allow on macOS/Linux, deny on Windows
```

- `workspace-write` (default) allows writes to the workspace, temp and granted
  roots; `read-only` forbids writes; `danger-full-access` is an explicit
  opt-out: the server runs outside the sandbox and prints a warning.
- `network` defaults to `allow` on macOS/Linux and `deny` on Windows
  (AppContainer cannot grant network). An explicit `network: allow` on Windows
  is rejected fail-closed with a warning; the policy never weakens silently.
- If the backend is unavailable (an old Linux kernel without Landlock, no
  `sandbox-exec`), the server does not start: a warning is printed and the MCP
  server is skipped. `sandbox.mode: danger-full-access` is the only explicit
  way to disable the sandbox.
- The HTTP transport is a remote endpoint; there is no local process to
  confine, and `sandbox` is ignored for it.
- On Windows AppContainer can read only the granted roots, so dshr grants
  read-only access to the command's directory (or `PATH` directories for a bare
  command), the configured `cwd` and the workspace. On macOS/Linux the t10 read
  policy applies: `sandbox.read_scope: protected` by default denies secret
  paths/names (`.env`, `credentials.json`, `~/.ssh`, …) while keeping system
  directories, caches and the workspace; `sandbox.allow_read`/`deny_read`/
  `deny_names` configure the set, `unrestricted` is an explicit opt-out
  ([LIMITATIONS](LIMITATIONS.en.md) §2.3).
- On the verified Windows 11 24H2 VM t17 fixed launching user-installed Node
  24.21.0: the helper creates a private window station/desktop for user32/GDI and
  adds `ALL RESTRICTED APPLICATION PACKAGES:(S,RA)` on ancestor directories
  (Node `realpath` lstats up to `C:\\`). Node and the Cordis sidecar start with
  the default policy; the real Cordis `plugin.mjs` was verified with equivalent
  ACEs (marker `DENIED`, tool `cordis__probe__probe`), while the full integrated
  run with helper-added ACEs did not complete because the VM was unstable.
  Batch shims (`npx.cmd`) were not checked separately — the explicit
  `sandbox.mode: danger-full-access` opt-out remains on refusal, and there is no
  silent unconfined launch ([report](reports/mcp-cordis-sandbox-2026-12-17.en.md)).
- MCP servers remain trusted user code (OR-4): the sandbox limits the blast
  radius, it does not make an untrusted server safe. `dshr plugin add` prints
  the selected policy, and an explicit warning on opt-out or an unavailable
  backend.
- ACP applies the same policy by default to stdio servers passed by the editor;
  an embedding host may pass `Unconfined` explicitly only when it provides
  isolation itself.
