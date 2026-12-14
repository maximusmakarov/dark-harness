[Русский](048-server-executed-queue.md) | English

# 048. The persisted follow-up queue is executed by the server

- **Status:** Accepted
- **Date:** 2026-12-08
- **Affects:** ARCHITECTURE (sessions/SSE), API, POST-PARITY P1.5

## Context

Round 204 saved the follow-up queue in `<session>/queue.json`, but executed it in the tab: after a reload the queue was restored, but it stalled without an open shell. Round 208 made execution server-side. The turn-runner is the HTTP handler `start_turn` (validation, runtime, provider, agent loop, SSE), and extracting it into a library function for the queue would mean a large refactoring with risk to all turns.

## Decision

1. The server owns the queue: after a turn completes (and on `POST /v1/sessions/{id}/queue/drain`) it takes the first item from `queue.json` and starts it **through its own HTTP entry point** `POST /v1/sessions/{id}/turns` with the header `x-dshr-queued: 1`. No separate code path appears — it is the same `start_turn`.
2. `AtomicBool draining` serializes "read/take/start", closing the window while `busy` is still false and the self-POST is only in flight.
3. If the self-POST is not accepted, the item is returned to the beginning of the file and `queue` is sent over SSE.
4. The shell is only a view: `PUT` of the list on every change, `queue` (re-read the file) and `turn_started` (add a user node the shell did not send) arrive over SSE; client-side drain is removed.
5. The self-POST goes to `127.0.0.1:<port>` with the server bearer token; when `port == 0` (unit tests), no launch happens and the item remains in the file.

## Alternatives

- **Extract the runner into a function** — cleaner layering, but a large `start_turn` refactoring; deferred.
- **A background worker with a direct call** — the same runner extraction problem.
- **Keep execution in the tab** — does not survive a closed tab; rejected.

## Consequences

- The queue continues without an open shell; reload/server restart does not lose it.
- One extra loopback request per turn; if the self-endpoint is unavailable, the item is not lost.
- Boundaries: an unfinished turn after `kill -9` is not restored (only the queue); one server process per its port is assumed; the token must be valid (clients use the same one).
