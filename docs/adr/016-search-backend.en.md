[Русский](016-search-backend.md) | English

# 016. Session search: scan now, index behind a gate

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

M3 added `sessions search` as a linear pass over JSONL. SQLite FTS5 was discussed as the "obvious" next step. For a local harness this is not obvious: queries are code and identifiers, the corpus is hundreds to thousands of sessions, and the distribution is a single binary on three OSes.

## Decision

1. **The default is a scan.** The source of truth is JSONL; search requires no index rebuild and is always consistent.
2. **Optimize the scan first**, not indexing: search raw lines without full deserialization, `memchr`/`aho-corasick`, no `to_lowercase` on every line.
3. **Introduce the `SearchBackend` seam** (`scan` / `index`) so the backend can change without reworking the CLI.
4. **Gate for the index:** a synthetic benchmark of 1k / 10k / 100k sessions. The index is enabled if p95 > 100 ms or the corpus exceeds 10k sessions / 1 GB.
5. **Choosing the index after the gate:**
   - **SQLite FTS5 + trigram** — if ranked substring search over code is needed; account for the C build, index size, migrations.
   - **Tantivy** — if natural-language ranking, facets and a significantly larger corpus are needed.
   - A custom inverted index — only with demonstrated need.

## Implementation

Synthetic benchmark (1,000 sessions, 20,000 events) on a local machine: scan — 121 ms, FTS5 — 36 ms, index build — 280 ms. The 100 ms threshold is exceeded, so FTS5 trigram is implemented as **opt-in** (`sessions search --fts`, `sessions reindex`). The scan remains the default; the index is not updated automatically.

## Consequences

- The index is not added in M4; search remains a scan.
- There is a measurable criterion for when FTS5/Tantivy are justified, instead of a premature dependency.
- Cost: on large corpora search will be slower until the index is enabled; the gate catches this.

## Alternatives

- FTS5 right away — rejected: C build, duplication, rebuild and code tokenization without a demonstrated need.
- Tantivy right away — rejected: a heavy dependency graph for local sessions.
- Only `LIKE`/`GLOB` in SQLite — rejected: the same O(n) with no gain.
