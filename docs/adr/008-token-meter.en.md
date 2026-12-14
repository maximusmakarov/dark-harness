[Русский](008-token-meter.md) | English

# 008. Token meter

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

The compaction threshold is needed before the first response, while exact usage arrives only afterwards.

## Decision

The provider's `usage` after the response + a local estimate before the request (`tiktoken-rs`/`tokenizers`); the discrepancy is calibrated.

## Consequences

Works offline and before the first response; two sources require calibration.

## Alternatives

- Keep it as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
