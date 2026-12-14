[Русский](005-concurrency.md) | English

# 005. tokio + mpsc journal actor

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

Event writing must be serialized, reading — parallel.

## Decision

One writer actor per session, broadcast subscription for readers, `CancellationToken` per turn/step, semaphore for tools.

## Consequences

Predictable `seq` order; the actor is the serialization point and a potential bottleneck.

## Alternatives

- Keep as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
