[Русский](046-auto-review.md) | English

# 046. Auto review: a reviewer instead of a human at the `auto_review` level

- **Status:** Accepted
- **Date:** 2026-12-08
- **Affects:** agent, server, API, ARCHITECTURE §7.3, POST-PARITY P1.6

## Context

The `auto_review` access level was declared in the composer, but the server responded `400`, and the approvals policy always called a human (`Approver`). A mode was needed in which routine approvals do not interrupt work, yet the decision stays explicit, auditable, and does not "silently allow" everything.

## Decision

1. `PermissionMode::AutoReview` — a full-fledged key `auto_review`. The sandbox and mode comparisons treat it as `WorkspaceWrite`; only the approval path differs. A read-only server still responds `403`.
2. `dshr-agent` adds `Reviewer`/`ReviewDecision` and `ReviewAudit`. `ApprovalPolicy`, when a reviewer is present, **does not call** `Approver`: the reviewer's decision replaces the human, and every decision goes to the audit.
3. The server-side `LlmReviewer` makes one short call to the same provider with a strict JSON contract `{decision, reason}`; a 30 s timeout, a provider error, a timeout or an unparseable response — **deny** (fail-closed).
4. `FileReviewAudit` writes one JSON line to `<home>/review-audit.jsonl` (0600) and broadcasts the same decision via the SSE event `review`; a write error is logged but does not override the verdict.
5. Surfaces: the composer includes the level (EXP badge), `/v1/health` and `/permission` accept/store `auto_review`, and the API documents the audit.

## Consequences

- One additional model call per would-be approval: auto review has higher cost and latency than ordinary workspace-write.
- The reviewer is the same provider and model; a separate model/policy is the next step if needed.
- The audit is a local file, with no rotation; a disk error does not cancel an already-made decision but is visible in the logs.
- Boundaries: the set of decidable tools is limited by policy (read-only/preset prohibitions fire before the reviewer), and "remember the decision" is not supported.

## Alternatives

- A heuristic policy without a model — rejected: it cannot distinguish an ordinary `echo` from a destructive command, so it would either falsely deny or let something dangerous through.
- A separate reviewer model — deferred: requires a second route and budget.
