[Русский](021-agent-teams.md) | English

# 021. Agent teams: board, ownership, dependencies

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

Parallel workers with a shared plan are needed, but without a distributed system or an external DB. The main risks are double task execution, ownership races, and stuck dependencies.

## Decision

1. **In-memory board** (`dshr-team`): tasks from YAML, statuses `pending`/`in_progress`/`done`/`failed`, owner and result.
2. **Atomic claim** under `tokio::Mutex`: a task is claimed only if all `depends_on` are `done`; two workers will not get the same task.
3. **Concurrent workers** (1–8), each a loop of "claim → subagent → complete/fail". The worker receives the task's prompt, the outputs of its dependencies, and the team input.
4. **Failure** moves the task to `failed`; dependent tasks remain `pending` and are visible as incomplete in the report. Cancellation stops the loop.
5. **Isolation:** `team` is registered only for the parent; child agents cannot start nested teams.

## Consequences

- No double execution and no lost dependencies within a single run.
- The board does not survive a restart and does not accept new tasks while running — that is the next slice.
- No per-worker budgets and no automatic merge; the report is text + statuses.

## Alternatives

- A durable board in SQLite — deferred: weak need without a daemon.
- Dynamic task addition — deferred: complicates completion and ownership.
- One shared agent instead of workers — rejected: provides no parallelism.
