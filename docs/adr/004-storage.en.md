[Русский](004-storage.md) | English

# 004. JSONL is the truth, SQLite is the index

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

The journal must survive `kill -9`, and search must be fast.

## Decision

The source of truth is append-only JSONL with fsync at turn boundaries; SQLite (WAL, FTS5) is a rebuildable index, not a source of data.

## Consequences

Simple recovery and audit; data duplication and the need to reindex.

## Alternatives

- Keep it as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
