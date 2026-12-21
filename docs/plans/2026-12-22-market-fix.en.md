[Русский](2026-12-22-market-fix.md) | English

# I2 — plugin market fix (2026-12-22)

Status: **done**, verified on a temporary home (`TMPDIR`); `~/.dshr` was not modified.

## 1. Reproduction on the current tree (before the fix)

Stand: a temporary home with `plugins.allow_insecure_market_indexes: true` and
`plugins.market_indexes: [http://127.0.0.1:PORT/index.json]`; a local fixture
answered 502 first and then 200 with a valid format-1 index.json.

| Request | HTTP | Time | Upstream hits |
|---|---:|---:|---:|
| `GET /v1/plugins/market/indexes` | 200 (`indexes[0].error` inside) | 5 ms | 1 |
| `GET /v1/plugins/market/index?url=…` | 502 | 2.3 ms | 1 |
| `GET /v1/plugins/market/index?url=…` (repeat) | 502 | 0.9 ms | 1 |
| `POST /v1/plugins/market/preview` | 502 | 2.1 ms | 1 |
| after switching upstream to 200: `GET /index` without refresh | 502 | 0.8 ms | 1 |

The stand log repeated `~/.dshr/desktop.log:433-435`: three `502 Bad Gateway`
lines with `latency: 0 ms` and no upstream request.

```json
{"level":"ERROR","fields":{"message":"response failed","classification":"Status code: 502 Bad Gateway","latency":"0 ms"},"target":"tower_http::trace::on_failure"}
```

## 2. Root cause (file:line)

1. **Negative 502 cache for 300 s** — before the fix
   `crates/server/src/plugin_index.rs:601-622`: `fetch_index()` stored
   `Result<Value, String>` (including `Err`) in the shared map and the 300 s
   `CACHE_TTL` (`plugin_index.rs:35`) applied to errors too. One transient
   502/timeout stuck for 5 minutes, so `index`, `preview` and `install` returned
   502 in 0–3 ms without touching the network.
2. **The UI ignored `/indexes` errors** — before the fix
   `crates/server/assets/next/next.js:547-597`: when every entry had an error,
   the UI still picked `indexes[0].url`, went to `/index`, showed no reason and
   had no Retry.
3. **HTTP 200 with `{ok:false}`** — before the fix `plugin_index.rs:2238`
   returned `200 {ok:false}` for a failed `dshr plugin npm add`; the default
   panel (`next.js:644-651`) ignored `ok` and printed “Installed” on any 2xx.
4. **No observability** — `TraceLayer::new_for_http()` logged only status and
   latency, without route/URL/reason/cache.
5. **Stale `installed`** — `installed_names()` only read the startup
   `config.cordis_plugins`, so a freshly installed plugin was not marked
   `installed` in Market until restart.

## 3. Changes

### Server — `crates/server/src/plugin_index.rs`

- `CACHE_TTL = 300 s` only for successful indexes; an error lives for the
  bounded `NEGATIVE_CACHE_TTL = 2 s` (`cached_index` / `fetch_index_with`,
  `plugin_index.rs:617-673`). `refresh=true` bypasses both caches.
  `preview`/`install` never accept a cached error (`accept_cached_error = false`
  in `listed_market_target`).
- `/v1/plugins/market/indexes` accepts `?refresh=true` (`IndexesQuery`,
  `list_indexes`); UI Retry sends refresh to both `/indexes` and `/index`.
- Structured log for every market 502/504 — `market_failure_line` /
  `log_market_failure` (`plugin_index.rs:676-709`):
  `route=… url=<redacted> reason=… cache=hit|miss duration_ms=… upstream_attempt=0|1`,
  target `dshr::plugin_market`. First failure: `cache=miss upstream_attempt=1`;
  duplicate inside the window: `cache=hit upstream_attempt=0`.
- Failed install: HTTP 500 + `{ok:false, code:"market.install_failed",
  message:<localized>, error:<english>, output:<full 4000 chars>}`; the 180 s
  timeout: HTTP 504 `{ok:false, error:"plugin install timed out"}` (localized by
  middleware). The installer process is started with `kill_on_drop(true)`
  (`run_installer`, `plugin_index.rs:2378-2390`).
- `installed_names()` prefers the live `CordisManager::statuses()`
  (`plugin_index.rs:1709-1720`) — a just-installed plugin is immediately
  `installed`.
- `install_from_index` returns `ok:true` only after a successful exit.

### Default `/` UI — `crates/server/assets/next/next.js`

- `loadMarket(query, url, refresh, notice)`: on `/indexes` errors it picks a
  healthy index; with none healthy it shows the localized `market.indexError`
  with URL and reason and does not call `/index`; `/index` errors display the
  server `message` (URL + reason already inside).
- `#dshr-market-retry` (“Retry” / Russian label `Повторить`) reloads with `refresh=true`;
  `#dshr-market-index` switches between two indexes and keeps the choice across
  a search; `#dshr-market-install-output` displays installer output.
- `confirmInstall` checks `result.ok === true`; `{ok:false}` and non-2xx show
  “Install failed: …” and never “Installed”.
- New `PANEL_MESSAGES` keys (en/ru): `market.retry`, `market.indexSelect`,
  `market.indexError`, `market.installFailed`, `market.installFailedUnknown`.

### Legacy `/legacy` — `crates/web/src/plugin_market_index.rs` (+ dist)

- `with_refresh` + `fetch_entries(state, refresh)` + `load_sources(state, refresh)`:
  Retry requests a fresh `/indexes?refresh=true` and `/index?...&refresh=true`.
- `load_sources` prefers a healthy source and does not select an error entry
  when a live one exists.
- `.plugin-market-retry` (“Retry” / `Повторить`) is shown for source/load errors.
- A non-2xx install sets `market_install_failed` in the plugin status too —
  “Install failed”, never “Installed”.
- Rebuilt `crates/web/dist` (`trunk build --release`); the server embeds it.

## 4. I2-01…I2-07 map

| ID | Implementation | Verification |
|---|---|---|
| I2-01 | `NEGATIVE_CACHE_TTL=2s`, `refresh=true`, Ok 300 s | unit `failed_fetch_is_not_cached_for_the_full_ttl`, `negative_cache_window_is_bounded`; HTTP `transient_index_failure_is_not_sticky_and_retry_forces_a_fetch`, `index_listing_reports_the_error_and_refresh_recovers`; e2e Retry |
| I2-02 | `next.js` error state + URL + `message` + Retry; all-error `/indexes` does not go to `/index`; legacy alert + Retry | e2e “I2: a failed index shows…”, “I2: Retry bypasses…”, “I2: the follow-up…cache=hit” |
| I2-03 | `/index` contract already had `total/plugins/nextOffset/metadata`; added two-index selector preserving the choice | e2e “switching between two configured indexes persists across a search”; HTTP `manages_sources_and_searches…`, `sorts_filters_pages…`, `serves_local_git_index…` |
| I2-04 | preview/confirm/install (existing) + honest result + live installed | e2e preview → confirm → `cordis/packages/dsh-plugin-e2e-panel/package.json` → `/v1/plugins/installed`/`status` → Installed tab; HTTP validation tests |
| I2-05 | HTTP 500 with `{ok:false, output, message, code}`; 504 timeout + `kill_on_drop` | HTTP `failed_install_returns_an_honest_error_with_output`; unit `installer_timeout_kills_the_child_process`, `install_failure_message_is_localized_and_keeps_the_exit_code`; e2e failed install (alert+output, no “Installed”) |
| I2-06 | `market_failure_line`/`log_market_failure` with route/url/reason/cache/duration_ms/upstream_attempt | unit `market_failure_log_names_route_url_reason_cache_duration_and_attempt`; e2e grep `serve.log` |
| I2-07 | 20 s timeout kept, `could not fetch …` localized; Retry with refresh succeeds | HTTP/unit refresh after an error; default-index smoke — manual |

## 5. Verification

- `cargo test -p dshr-server` → **225 passed, 0 failed** (4 new unit tests and
  4 new HTTP tests in `tests/plugin_index.rs`).
- `cargo check --manifest-path crates/desktop/Cargo.toml --locked` → OK.
- `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary
  target/debug/dshr` → **414/414 checks passed** (new I2 block in the
  official-shell scenario; the `/legacy` scenario is green too).
- Manual repro after the fix: `indexes` 200 (1 hit) → `index` 502 cache=hit →
  `refresh=true` after upstream recovery → 200 (2 hits); the log contains
  `cache=miss`/`cache=hit`, `upstream_attempt`, `duration_ms`, `route=…`,
  `url=…`, `reason=…`.
- Manual default-index smoke on a clean temporary home (no
  `plugins.market_indexes`): `GET /indexes` → 200 in 1.23 s,
  `https://cdn.dsh.so/market/index.json`, `error: null`;
  `GET /index` → 200 in 0.06 s, `total: 16934` (not 502, not an endless load).

Note: the negative cache is deliberately kept as a **bounded 2 s** window
(“bounded negative TTL ≤ 1–2 s + refresh=true” from I2-01) so that: (a) repeated
identical failures inside the window do not hit the network and are logged as
`cache=hit` (I2-06), (b) UI Retry with `refresh=true` recovers immediately,
(c) without refresh the error never sticks for longer than 2 s. No preview or
install path ever uses a cached error.
