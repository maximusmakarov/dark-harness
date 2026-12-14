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
- MCP servers run as ordinary processes/connections without their own sandbox.
