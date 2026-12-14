[Русский](022-schedules.md) | English

# 022. Schedules: durable cron and autonomous execution

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

We need an autonomous mode: scheduled tasks without a human. A full scheduler with a queue, locks, and retries is a separate subsystem; for the harness, durable records and two run modes are enough.

## Decision

1. **Storage** — `~/.dshr/schedules.yaml`, atomic write (tmp + rename). Fields: `id`, `cron`, `prompt`, `enabled`, `session_id`, `workspace`, `last_run`, `next_run`.
2. **Cron** — the `cron` crate, **UTC and 6 fields with seconds** (`0 */5 * * * *`). When added, it is validated and `next_run` is computed.
3. **`run-due`** — selects `enabled` records with `next_run <= now`, runs the prompt in a new session (or in `--session`), then advances `next_run`. This is the integration point with system cron/systemd.
4. **`daemon`** — the same `run-due` in a loop with an interval and stop on Ctrl-C.
5. **Autonomy** — `AutoApprover`, `WorkspaceWrite`, and sandbox; `--danger` removes restrictions. An execution error does not block future runs: `next_run` is advanced, the error is printed.
6. **Boundaries:** no lock against two daemons, no retries, queue, or distributed execution.

## Consequences

- Schedules survive a restart and do not require a server.
- The same mechanism works both as a cron job and as a long-running daemon.
- Autonomous runs are non-interactive; approvals are not requested, so a sandbox is mandatory.

## Alternatives

- A scheduler inside `serve` — deferred: a CLI daemon is simpler and does not require HTTP.
- A queue/retries in SQLite — deferred: real scenarios first.
- 5-field cron — rejected: the chosen crate uses seconds; the format is recorded in docs.
