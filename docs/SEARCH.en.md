[Русский](SEARCH.md) | English

# Session search

ADR-016 defines the gate: by default — a scan; the index is enabled when the threshold is exceeded.

## Benchmark

Synthetic sessions (`crates/search/tests/benchmark.rs`, ignored test):

```sh
DSHR_BENCH_SESSIONS=1000 DSHR_BENCH_EVENTS=20 \
  cargo test -p dshr-search --test benchmark -- --ignored --nocapture
```

Result on the local machine (1 000 sessions, 20 000 events):

```text
scan      121 ms
index     280 ms (построение)
fts        36 ms
```

Scan p95 exceeds 100 ms → the gate permits FTS5.

## Usage

```sh
# построить/перестроить индекс
dshr sessions reindex

# поиск по индексу
dshr sessions search "unique needle" --fts

# поиск сканом (по умолчанию)
dshr sessions search "unique needle"
```

Index: `<session.dir>/search.sqlite`, an FTS5 table with `tokenize='trigram'`.
Short queries (<3 characters) automatically go through a scan.

## Limitations

- The index is not updated automatically during `run`; after new sessions, `sessions reindex` is needed.
- Trigram does not stem/prefix; this is substring search.
- One index per store; concurrent SQLite writes are not coordinated between processes.
- The scan remains the source of truth and the default until an explicit `--fts`.
