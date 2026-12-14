[Русский](029-durable-teams-retries.md) | English

# 029. Durable teams and workflow retries

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

The agent teams board lived in memory: a process crash lost progress. Workflow steps failed on the first error, although transient failures are typical for network/tool calls.

## Decision

1. **Durable board:** team state is written to `.dshr/teams/<name>.state.json` after every claim/complete/fail. The write is serialized by a mutex so that background workers do not overwrite newer state with an older snapshot.
2. **Resume:** `team` accepts `resume: true`; state is loaded, `in_progress` tasks return to `pending` (the owner is lost), `done` are kept. Without `resume` a new board is created.
3. **Workflow retries:** a step has `retries` (0–10). The step is retried on error; after exhausting them, the error contains the number of attempts.
4. **Boundaries:** team state is a snapshot, not an event log; there is no durable workflow state; there is no backoff/jitter.

## Consequences

- An interrupted team run can be continued without redoing completed tasks.
- Workflow step errors survive transient failures without an external orchestrator.
- Writing the state file is not transactional with respect to kill -9; the last snapshot may lag but does not lose completed tasks.

## Alternatives

- Event-sourced board in SQLite — deferred: a snapshot is sufficient for M7.
- Retry with exponential backoff — deferred: no timings/DLQ.
- Durable workflow — deferred: teams first.
