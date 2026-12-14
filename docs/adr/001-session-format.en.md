[Русский](001-session-format.md) | English

# 001. Own session format

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

DSH stores the journal as versioned JSONL; we need a format we control and can migrate without regard to 0.2.x.

## Decision

Our own `session.v1.jsonl`: append-only events, numbered generations, migration chain `vN -> vN+1`. zstd compression is deferred to T2: concatenated frames complicate append and repair. Importing DSH sessions is a separate adapter, not the main path.

## Consequences

Full control over evolution and performance; no direct compatibility with DSH journal-reading tools. M1 writes uncompressed JSONL; a zstd wrapper will come with profiling.

## Alternatives

- Keep it as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
