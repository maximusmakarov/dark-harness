[Русский](014-tool-approvals.md) | English

# 014. Tools, approvals and the agent loop

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M1 could handle a single request to the model. Agentic work needs tools, argument validation, an access policy and a loop that executes tool-calls and returns results to the model. The policy must work both in headless mode and in the TUI with interactive confirmation.

## Decision

1. **Single registry** (`dshr-tools`) with the `Tool` trait: name, description, JSON Schema, `execute(&ToolCtx, args)`.
2. **Pipeline:** schema validation of arguments → approval → execution → output limiting. Large output is written to a spill file; the context receives a truncated fragment and the path.
3. **Policy** (`ApprovalPolicy`): modes `read-only`, `workspace-write`, `danger-full-access`; reads and searches are always allowed; writes inside the workspace are automatic in `workspace-write`; bash and writes outside the workspace go through an `Approver`.
4. **Denial does not break the turn:** a forbidden call becomes a `tool_result` with `is_error=true`; the model sees the reason and can choose another path.
5. **The agent** (`dshr-agent`) owns the turn/step loop, writes events to the journal (`assistant_message`, `tool_result`, `turn_end`) and notifies the observer about text and tool lifecycle.
6. **The TUI** receives approval through a oneshot channel and shows a modal; headless uses `AutoApprover` (`--yes`/`--danger`) or `DenyApprover`.

## Consequences

- Tools know nothing about the UI or how the decision is made; the policy and UI are replaceable.
- Schemas are a supported subset of JSON Schema (objects, required, types, enum, bounds), not the full standard.
- `bash` kills the process on timeout/cancellation via `kill_on_drop` but does not create a separate process group; persistent sessions and `apply_patch`/`ask_user` are deferred.
- Denials and spill files go into the journal/audit, which simplifies incident analysis.

## Alternatives

- Execute tools without approvals — rejected: unacceptable risk for writes and shell.
- Full `jsonschema` — deferred: a heavy dependency for schemas we write ourselves.
- Tools as WASM plugins — a future tier; built-in tools remain crates.
