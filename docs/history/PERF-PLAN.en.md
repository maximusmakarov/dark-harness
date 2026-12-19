[Русский](PERF-PLAN.md) | English

# Harness (`dshr`) acceleration plan: only measured hot paths

**Status:** closed in round 160 (07.12.2026) — P1–P3 are implemented and measured;
below is the audit, measurements and criteria for the record. The Models port is complete in branch
`models-port-wip` — see [MODELS-PORT](../MODELS-PORT.en.md).

## 1. New inputs

- The share chat [`npl0dw70maiyxi8x1u`](https://chat.deepseek.com/share/npl0dw70maiyxi8x1u)
  lists common Rust speedups for DSH: Node cold start, hooks,
  local CLI operations, a resident worker, a complete rewrite of the core.
- `dshr` is already Rust, so only items confirmed by
  measurements apply. Cold start (`--version` < 5 ms, `serve` ~29 ms), prompt
  (p95 23 µs), search (p95 7.2 ms) and turn-context (p95 0.3 ms) are not problems.
- The original upstream was updated from GitHub to
  `deepseek-harness@da0d984` = `dsh-v0.2.3-alpha.4` (05.12.2026). Its
  session-persistence, benchmark suite and architecture notes are the basis for
  choosing P1–P3. Pin: [reference/REFERENCE.md](../../reference/REFERENCE.md),
  [reference/deepseek-harness.pin.json](../../reference/deepseek-harness.pin.json).

## 2. Audit of fresh upstream

Sparse clone: `reference/dsh-desktop/deepseek-harness` (git-ignored).
Studied:

- `packages/session/session-persistence` — handle model; `stat`/`list`
  return a header snapshot, a revision and hints (`sizeBytes`), **without reading journal
  bodies**; list reuses cached projections; `listConcurrency=3`.
- `packages/session/session-persistence-jsonl` — bounded write-behind batch:
  a fixed 200 ms window from the first event, one durable append per batch,
  a mandatory `flush` before a model request and tool side effects; a crash loses
  at most the current batch, previous turns stay intact.
- `benchmarks/session-corpus` (list 3000, search, fork), `session-open`
  (cold open/resume), `workspace-startup` (5300 header-only sessions + readdir/realpath
  counters) — mandatory upstream gates.
- `perf(session-persistence-jsonl)` — the first listing reuses the root walk;
  `perf(session)` — merges short SQLite frames in one append transaction;
  `perf(workspace)` — each cwd is resolved once with bounded concurrency.

What does not carry over:

| Upstream | Why not in `dshr` |
|---|---|
| Node cold start / hooks | `dshr` is already native; measurements show no problems |
| Workspace registry and cwd resolution | `dshr` has a single workspace, sessions are not spread across cwds |
| Compression/migrations/handles | `dshr` has a different format; porting is a separate project |
| Client React perf | the shell is Leptos |
| Complete rewrite of the core | it is already Rust |

## 3. Baseline and weak spots

Release 0.1.0, macOS/APFS; the hot paths have not changed since.

| Measurement | Now | Conclusion |
|---|---|---|
| prompt build (100 tools) p95 | 23 µs | leave alone |
| session search 10k p95 | 7.2 ms | leave alone |
| turn-context 100k p95 | 0.3 ms | leave alone |
| append + fsync p95 | 4.0 ms/event | **P3** |
| `serve` to health | ~29 ms | leave alone |
| one-shot turn | ~20 ms | — |
| turn with 4 steps/tools | 40–50 ms | **P3** |
| `GET /v1/sessions`, 1000 sessions × 201 events (39 MB) | 97–108 ms | **P1** |
| `dshr sessions list` on the same store | 100–260 ms | **P1** |
| `publish_session` after a turn | `store.list()` + repeated `open` | **P1** |
| `grep`/`glob`/`apply_patch` | synchronous traversal/`std::fs` in async | **P2** |

Reading 1000 `header.json`+`summary.json` pairs on APFS takes ~22–25 ms,
so the server's warm list is additionally cached in memory (like
cached projections upstream).

## 4. Goals

1. `GET /v1/sessions` (1000 sessions, warm): p95 ≤ 5 ms; cold after an update
   (stale/no sidecar) — one-time scan ≤ 1 s, then warm; fresh cold ≤ 50 ms.
2. `publish_session`: p95 ≤ 5 ms; without reading other sessions' journals.
3. `dshr sessions list` (1000 sessions, warm): p95 ≤ 30 ms; the first run on
   an old store does a one-time scan and warms the sidecar.
4. Turn with 4 steps/tools: p95 ≤ 30 ms.
5. While grep/glob/apply_patch run, the ticker/HTTP is delayed ≤ 50 ms.
6. Existing perf budgets do not regress; workspace/web/e2e stay green.

## 5. P1 — metadata-only list and publish

**Sidecar.** `<session>/summary.json`:
`{"version":1,"turns":N,"events":N,"last_seq":N,"journal_len":N,"journal_mtime_ns":N}`.
Written by atomic rename after `TurnEnd`; on `open` it is recomputed if
`last_seq` diverges. `create`/`fork`/`rewind`/`import` reset/write the
sidecar; `set_title` does not touch it.

**`SessionStore::list`.** Reads `header.json` + `summary.json`. Trusts the
sidecar if `journal_len` and `journal_mtime_ns` match the current journal
`stat`; otherwise — fallback scan and best-effort sidecar rewrite. One
`read_dir` of the root. Under `#[cfg(test)]` — a journal read counter to prove
the absence of body-reads on the hot path.

**Server.**
- `publish_session`: no `store.list()`; `spawn_blocking(open(id) →
  session_summary_entry(&Session))` → broadcast.
- `session_summary_entry` accepts `&Session` and does not open again.
- `list_sessions` — `spawn_blocking(store.list())`.
- List cache: `Arc<Mutex<SessionListCache>> { loaded_at, summaries }`, TTL 2 s;
  publish/create/title update one entry; `GET /v1/sessions` serves the cache
  and re-reads on expiry. External CLI changes are visible within the TTL.
- `internal_session_snapshot` — one `spawn_blocking` for list+50 open.

**CLI.** `sessions list` is sped up by the sidecar without changing the output.

## 6. P2 — blocking fs tools

- `GrepTool`/`GlobTool`: argument parsing/`Regex`/`GlobMatcher` in async;
  `WalkBuilder`, reading and matching — in `tokio::task::spawn_blocking`.
- `ApplyPatchTool`: `parse_patch` in async; `std::fs` operations — in
  `spawn_blocking`.
- Check `ctx.cancel.is_cancelled()` inside blocking loops;
  `JoinError` → `ToolError::Failed("tool task panicked: …")`.
- Response limits/format do not change.

## 7. P3 — journal group commit

- `SessionStore::append_batch(&mut Session, Vec<SessionEvent>)`: check
  `seq` continuity, one buffer, one `write_all`, one `sync_data`.
- Agent: `[TurnStart, UserMessage]` at the start; `[AssistantMessage,
  ToolResult…]` after tools before the next request; `[AssistantMessage,
  TurnEnd]` on the final step; on cancellation/error — a batch of received events +
  `TurnEnd`.
- This is an adaptation of upstream bounded batching to a synchronous store:
  no background 200 ms timer, but with a mandatory flush before a model request
  and at a turn boundary. A crash loses at most the current step; previous turns stay intact.
- ADR-045 records the durability semantics.

## 8. Budgets and acceptance

`crates/perf/tests/budgets.rs`:

- the existing 5 budgets;
- list 1000×100 (cold, sidecar) p95 ≤ 30 ms;
- open of one 100k-session p95 ≤ 5 ms;
- batch of 8 events vs 8 separate appends;
- server warm list — unit/integration + manual measurement;
- cancellation of grep/glob/apply_patch — tests with a pre-cancelled token;
  isolation is confirmed by the `spawn_blocking` path and a manual measurement on
  `worker_threads=1` (a deterministic unit test for timer delay is
  unstable on fast disks).

Gates: `scripts/check.sh`, `cargo test -p dshr-perf --release`,
workspace/web/e2e, `cargo deny`.

## 9. Results after implementation

Measurements on macOS/APFS, release, synthetic 1000 sessions:

| Metric | Before | After |
|---|---|---|
| `SessionStore::list` warm (perf budget) | 97–108 ms | **17.7–19.5 ms p95** |
| `GET /v1/sessions` warm (server) | ≈ 100 ms | **0.8–0.9 ms** |
| `GET /v1/sessions` cold after an update | ≈ 100 ms | 370 ms once (sidecar rewrite), then warm |
| `dshr sessions list` warm | 100–260 ms | ~20–30 ms |
| `open` of a 100k-session | — | 2.2 ms p95 |
| append batch of 8 events | 8 × ~3.2 ms | **5.98 ms p95** (one fsync) |
| Turn with 4 steps/tools (release) | 40–50 ms | **~30 ms** |
| web-e2e | 30/30 | **30/30** |

Note: 17.7 ms is p95 of `SessionStore::list` over 1000 sessions with an already
warmed sidecar; 0.8 ms is the server's warm cache. On an old store, the first
list scans the journals, recomputes the counters and writes the sidecar; this is a one-time
update cost.

## 10. Deferred Models port

- Branch `models-port-wip` contains stages 5–7; rounds 161–162 closed live
  apply and R12–R30, `dist` and browser-e2e; the branch is ready for review/merge.
- `MODELS-PORT.md`: stages 1–4 are on `main`; 5–7 — ✅ in the branch.
- On `main`, no Models files were changed in P1–P3.

## 11. Assumptions and risks

- The goal is `dshr`, not the Node version of DSH; the upstream pin is a source of facts, not
  a build dependency.
- We do not run upstream benchmarks in full (1.5 GB Zstd corpus, Node/pnpm);
  we take contracts, budgets and architecture notes.
- macOS/APFS: fsync is expensive; on Linux P3 will give less — budgets are platform-specific.
- The sidecar/cache do not change API responses; the stale window is bounded by the TTL/next turn.
- P3 is a deliberate durability trade-off (ADR-045); if the goal is not reached,
  batches roll back to per-event append.
- We add no new dependencies.
