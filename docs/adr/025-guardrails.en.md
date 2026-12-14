[Русский](025-guardrails.md) | English

# 025. Guardrails: tree budget, allowlist, lock

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

After the introduction of subagents, workflows, and teams, one turn can spawn many child agents. The `max_steps`/`max_tokens` limits apply to one agent, not to a tree; the config did not allow limiting the tool set; two scheduler daemons could run the same schedule at the same time.

## Decision

1. **Shared token budget** (`Budget`): `Arc<Budget>` in `AgentConfig`, shared by parent and descendants. Before a request the remainder is checked, after the response `input+output` is deducted; exhaustion — `AgentError::BudgetExceeded`. Flag `dshr run --max-total-tokens`.
2. **Tool allowlist/denylist:** `tools.allowed` (if non-empty — only these) and `tools.denied` (always removed). Filtering is applied after all tools are registered, including MCP/LSP/subagents; child agents receive the already filtered set.
3. **Scheduler lock:** `ScheduleLock` creates `schedules.lock` via `create_new`; a second `schedule daemon` gets an error. The lock is released on exit.
4. **Auto-title:** headless `run` sets the title from the first line of the prompt (up to 60 characters) if the session is new.

## Consequences

- The tree's cost can be limited in advance; exceeding it stops the turn, not just one step.
- Tool restriction works for delegated agents too, not just the parent.
- The lock does not survive `kill -9`; a stale file is removed manually (noted in TECH-DEBT).
- Auto-title is a UX improvement and does not affect the journal.

## Alternatives

- A budget per child separately — rejected: it does not limit the tree.
- Filtering only in the prompt — rejected: the tool is still available to the model.
- A PID lock with process checking — deferred: platform differences.
