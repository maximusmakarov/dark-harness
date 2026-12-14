[Русский](028-mcp-http-resources.md) | English

# 028. MCP: Streamable HTTP and resources

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

M4 closed only stdio tools. Remote MCP servers and reading resources require an HTTP transport and `resources/*` methods, otherwise the harness remains local.

## Decision

1. **Transport is selected by `url`:** if it is set — Streamable HTTP, otherwise stdio.
2. **HTTP client:** POST JSON-RPC, `Accept: application/json, text/event-stream`, JSON and SSE parsing, `Mcp-Session-Id` header, arbitrary headers.
3. **Unified backend:** `McpBackend::{Stdio, Http}`; tool and resource adapters do not depend on the transport.
4. **Resources and prompts:** `list_resources`, `read_resource`, `list_prompts`, `get_prompt` are registered for each server; text contents are concatenated, binary is marked.
5. **Plugins:** `plugin add --url` writes the HTTP server to the config.
6. **Sampling:** the stdio client handles `sampling/createMessage` while waiting for a response and calls the provider; there is no HTTP sampling. No fully asynchronous server-initiated loop.
7. **Boundaries:** no GET-SSE, elicitation, OAuth.

## HTTP sampling implementation

The GET-SSE stream opens when a provider is present; `sampling/createMessage` is handled and sent via POST. OAuth client-credentials is implemented; elicitation and refresh are not implemented.

## Consequences

- Remote MCP servers and resources are available without a separate SDK.
- The HTTP client does not reconnect automatically; a session error is visible to the tool.
- MCP remains untrusted: timeouts, output limits, approvals.

## Alternatives

- Use `rmcp` — deferred: the current stdio client already covers the protocol, HTTP was added selectively.
- GET-SSE for server-initiated messages — deferred: not required for tools/resources.
