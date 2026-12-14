[Русский](017-external-tools.md) | English

# 017. MCP, web, jobs and subagents: M4 boundaries

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M4 adds external tools and delegation. We need to define what belongs to the core and what is consciously deferred, so as not to drag HTTP transports, durable queues and budgets into M4.

## Decision

1. **MCP — a stdio subset.** Implemented: `initialize`, `notifications/initialized`, `tools/list`, `tools/call`; tools get the name `mcp__<server>__<tool>`. A server that failed to start is logged and skipped — the harness keeps working. HTTP transport, resources, prompts and sampling are deferred.
2. **Web.** `web_fetch` — http/https only, manual redirects (up to 3) with re-validation, blocking of private/loopback/link-local, a 5 MB limit, HTML→text. `web_search` — Brave Search API via `BRAVE_SEARCH_API_KEY`; without a key the tool returns a clear error.
3. **Jobs.** Processes live in the current harness process, output is tailed (64 KB), status and kill via `job_*`. Durable jobs and survival across restarts are deferred.
4. **Subagents.** A child agent gets a new session, the same provider, policy and tool set **without** `subagent` — depth is limited to one by construction. Token/time budgets per tree are deferred.

## Consequences

- External tools do not block startup: partial availability is better than refusal.
- The network and MCP servers are untrusted: SSRF filter, timeouts, output limits.
- M4 closes the "browser/search/background/delegation" scenarios, but is not a full-fledged MCP host.
- Child sessions are visible in `sessions list` and search; the parent receives only the final text.

## Alternatives

- The full MCP SDK with HTTP and sampling right away — rejected: scope and transport instability.
- Durable jobs on SQLite — deferred until real background scenarios appear.
- Recursive subagents without a budget — rejected: risk of an infinite tree and unbounded spending.
