[Русский](045-journal-group-commit.md) | English

# 045. Session journal group commit: batches at step boundaries

- **Status:** Accepted
- **Date:** 2026-12-07
- **Refines:** [PERF-PLAN](../history/PERF-PLAN.en.md) P3, [MODELS-PORT](../MODELS-PORT.en.md) (unrelated)
- **Affects:** session-jsonl, agent, ARCHITECTURE §20, PERF-PLAN

## Context

`SessionStore::append` writes one line and calls `sync_data` for every
event. On macOS/APFS the p95 measurement is **4.0 ms** per append; a turn with 4 steps and
three tools writes 8 events, i.e. ~30 ms just for fsync. This is
the most noticeable fixed harness overhead after history scanning.

Upstream `deepseek-harness` `0.2.3-alpha.4` solves the same spot with bounded
write-behind batching: a fixed window, one durable append per batch,
mandatory `flush` before a model request and tool side effects; a crash loses
at most the current batch, previous turns are intact
(`.agents/notes/archived/architecture/2026-08-08-bounded-session-persistence-write-batching.md`).

## Decision

Added `SessionStore::append_batch(&mut Session, Vec<SessionEvent>)`:
continuity check of `seq`, serialization of all lines into one buffer, one
`write_all`, one `sync_data`, then `events.extend`. `append` delegates to
`append_batch` with a single event.

The agent batches events at step boundaries:

- `[TurnStart, UserMessage]` — at turn start;
- `[AssistantMessage, ToolResult…]` — after tools execute, before
  the next model request;
- `[AssistantMessage, TurnEnd]` — on the final step;
- on cancellation/error/budget — the step events already received plus `TurnEnd`
  in one batch;
- provider error — `[AssistantAttempt, TurnEnd]` in one batch.

This is an adaptation of upstream to a synchronous store: there is no background
200 ms timer, because `append` is synchronous and returns an error to the caller;
the flush boundaries coincide with model request and turn end, as in the mandatory
barriers upstream.

## Consequences

- A turn with 4 steps writes 3–4 batches instead of 8+ individual appends; on APFS
  the saving is ~15–25 ms.
- Previous turns remain durable; per-line journal integrity and
  torn-tail recovery are unchanged. On a crash at most the unfinished step/batch
  is lost, not the whole journal.
- `derive_messages` sees events after the batch; order and `seq` do not change.
- On Linux, where fsync is cheaper, the gain is smaller; the budget in `crates/perf`
  compares batching against individual appends, not absolute time.

## Alternatives

- **Keep fsync on every event** — rejected: measured overhead of 30 ms
  per turn.
- **A background writer with a 200 ms timer** — rejected: requires an async queue,
  changes error handling, and adds a timer; step batching gives the main gain
  without a new architecture.
- **Write only at turn end** — rejected: too large a loss window, and it breaks
  observability of an unfinished turn.
