[Русский](054-full-access-ack.md) | English

# 054. Full access: server-side ack, audit and visible dangerous modes (D-4)

- **Status:** Accepted
- **Date:** 2026-12-18
- **Affects:** server, CLI, API, `/legacy`, PRODUCT-READINESS-PLAN (D-4, C-5, E-2)

## Context

`PUT /v1/sessions/{id}/permission` and `POST /v1/sessions/{id}/turns` accepted
`access: "danger_full"` without any confirmation: a client could enable full
access with one JSON line and the server left no trace. Dangerous modes
(`--danger`, `--allow-unsafe-eval`, `sandbox.read_scope: unrestricted`) were
invisible in `/v1/health` and `dshr doctor`, and `dshr run/serve/tui --danger`
printed no warning. D-4 requires a server-side `acknowledge: "full-access"`
for `danger_full` and an updated `/legacy`/tests.

## Decision

1. **Server-side ack.** `PUT /v1/sessions/{id}/permission` with
   `access: "danger_full"` requires exactly `acknowledge: "full-access"`.
   A missing field or any other value is a `400`: the session state does not
   change and nothing is audited. The same token is required for
   `POST /v1/sessions/{id}/turns` with an explicit `access: "danger_full"`,
   otherwise the escalation could bypass the permission endpoint.
2. **Ack relaxes nothing.** The normal limits are checked first: a read-only
   server still answers `403` even with the right `acknowledge`, an unknown
   preset/level is `400`, and preset limits and sandbox policy do not change.
   The ack confirms a choice; it is not a grant.
3. **Audit.** Every accepted change entering or leaving `danger_full` appends
   one JSON line to `<home>/security-audit.jsonl` (0600 on Unix):
   `{at, event:"permission_change", surface:"server", session, from, to,
   full_access, acknowledge}`. A request that keeps access unchanged (`from ==
   to`) is not a change and writes nothing: re-selecting the current level and
   a preset-only request on a danger session are not audited. `POST /turns`
   with a real access change writes there too. A write error is logged and does
   not alter the HTTP response.
   Starting `run`/`serve`/`tui --danger` writes
   `{event:"cli_full_access", surface, mode:"danger_full",
   execution:"unconfined", acknowledge:"--danger"}`.
4. **Health contract for the UI.** `/v1/health` (public, as before) gains an
   `access` object:
   ```json
   {
     "mode": "danger_full",
     "full_access": true,
     "unsafe_eval": false,
     "unrestricted_reads": false,
     "acknowledge": { "danger_full": "full-access" },
     "banners": [
       { "code": "full_access", "severity": "danger" }
     ]
   }
   ```
   `banners` contains only active modes: `full_access` (`danger`),
   `unsafe_eval` (`warning`), `unrestricted_reads` (`warning`). The existing
   `permission_mode` and `unsafe_eval` fields stay for compatibility.
5. **CLI and doctor.** `run`/`serve`/`tui --danger` print an explicit warning
   to stderr before any tool runs. `dshr doctor --json` (and the human output)
   gains an `access` section with the effective mode, `read_scope`, the
   `unconfined_sandbox`/`native_addons` lists and `banners`. Dangerous values
   from the merged config always appear; `doctor --danger` and
   `doctor --allow-unsafe-eval` show the mode the server/runner would get with
   those flags. Doctor runs nothing.
6. **Legacy.** `/legacy` sends `acknowledge: "full-access"` when choosing
   `danger_full`; its existing risk gate stays. The Task 3 UI on `/` uses the
   same contract (a separate client-engineer task).

## Consequences

- Direct API clients that selected `danger_full` without an ack receive `400`;
  this is the intentional breaking change of D-4.
- The ack is not a boundary against a local client that already holds the
  bearer token: it records explicit consent and makes escalation auditable.
  Read-only/sandbox guarantees come from the existing checks, not the token.
- The audit is local and not rotated; secrets and request bodies are never
  written to it.
- Health banners describe server-wide dangerous modes; the current level of a
  session is still read from `GET /permission` and the `PUT` response.

## Alternatives

- A UI-only gate without the server check — rejected by D-4: any other client
  or direct API call would bypass confirmation.
- An ack in a header/query — rejected: the `PUT permission` body is already
  the contract and query strings leak into logs/history.
- Requiring an ack on every turn in `danger_full` — rejected: consent is given
  once when the level is chosen; repeating it every turn is noise.
