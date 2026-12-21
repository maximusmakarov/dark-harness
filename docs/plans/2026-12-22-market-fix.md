Русский | [English](2026-12-22-market-fix.en.md)

# I2 — исправление магазина плагинов (2026-12-22)

Статус: **выполнено**, проверено на временном home (`TMPDIR`), `~/.dshr` не изменялся.

## 1. Воспроизведение бага на текущем дереве (до фикса)

Стенд: временный home с `plugins.allow_insecure_market_indexes: true` и
`plugins.market_indexes: [http://127.0.0.1:PORT/index.json]`; локальный
fixture-сервер сначала отвечает 502, потом 200 валидным format-1 index.json.
Скрипт воспроизведения (одноразовый, вне репозитория) делал:

| Запрос | HTTP | Время | Upstream hits |
|---|---:|---:|---:|
| `GET /v1/plugins/market/indexes` | 200 (внутри `indexes[0].error`) | 5 ms | 1 |
| `GET /v1/plugins/market/index?url=…` | 502 | 2.3 ms | 1 |
| `GET /v1/plugins/market/index?url=…` (повтор) | 502 | 0.9 ms | 1 |
| `POST /v1/plugins/market/preview` | 502 | 2.1 ms | 1 |
| после переключения upstream на 200: `GET /index` без refresh | 502 | 0.8 ms | 1 |

Лог стенда повторял `~/.dshr/desktop.log:433-435`:

```json
{"level":"ERROR","fields":{"message":"response failed","classification":"Status code: 502 Bad Gateway","latency":"0 ms"},"target":"tower_http::trace::on_failure"}
```

## 2. Root cause (file:line)

1. **Negative cache 502 на 300 s** — до исправления
   `crates/server/src/plugin_index.rs:601-622`: `fetch_index()` клал в общий
   `HashMap` результат `Result<Value, String>` вместе с ошибкой, а TTL
   `CACHE_TTL = 300 s` (`plugin_index.rs:35`) применялся к `Ok` и к `Err`
   одинаково. Один кратковременный 502/таймаут залипал на 5 минут, поэтому
   `index`, `preview` и `install` отвечали 502 за 0–3 ms без похода в сеть.
2. **UI игнорировал ошибку `/indexes`** — до исправления
   `crates/server/assets/next/next.js:547-597`: при всех error-элементах UI
   всё равно выбирал `indexes[0].url` и шёл в `/index`, не показывая причину и
   не имея Retry. Так один 502 превращался в серию 502.
3. **HTTP 200 с `{ok:false}`** — до исправления `plugin_index.rs:2238`:
   неуспешный `dshr plugin npm add` возвращал `200 {ok:false}`; default-panel
   `next.js:644-651` игнорировал `ok` и писал «Installed» после любого 2xx.
4. **Null observability** — `TraceLayer::new_for_http()` логировал только
   classification+latency без route/URL/причины/cache.
5. **Stale `installed`** — `installed_names()` читал только стартовый
   `config.cordis_plugins`, поэтому только что установленный плагин не получал
   метку `installed` в Market до перезапуска.

## 3. Что исправлено

### Сервер — `crates/server/src/plugin_index.rs`

- `CACHE_TTL = 300 s` только для успешных индексов; ошибка живёт
  `NEGATIVE_CACHE_TTL = 2 s` (bounded, ≤ 2 s), см. `cached_index` /
  `fetch_index_with` (`plugin_index.rs:617-673`). `refresh=true` обходит оба
  вида кэша. `preview`/`install` никогда не используют закэшированную ошибку
  (`accept_cached_error = false`, `listed_market_target`).
- `/v1/plugins/market/indexes` принимает `?refresh=true` (`IndexesQuery`,
  `list_indexes`); UI Retry шлёт refresh и на `/indexes`, и на `/index`.
- Структурированный лог каждой 502/504 рынка —
  `market_failure_line`/`log_market_failure` (`plugin_index.rs:676-709`):
  `route=… url=<redacted> reason=… cache=hit|miss duration_ms=… upstream_attempt=0|1`,
  target `dshr::plugin_market`. Первый сбой — `cache=miss upstream_attempt=1`,
  повтор в окне — `cache=hit upstream_attempt=0`.
- Неуспешный install: HTTP 500 + `{ok:false, code:"market.install_failed",
  message:<localized>, error:<english>, output:<full 4000 chars>}`; таймаут
  180 s — HTTP 504 `{ok:false, error:"plugin install timed out"}` (локализуется
  middleware). Процесс установщика запускается с `kill_on_drop(true)`
  (`run_installer`, `plugin_index.rs:2378-2390`).
- `installed_names()` предпочитает живой `CordisManager::statuses()`
  (`plugin_index.rs:1709-1720`) — установленный плагин сразу виден как
  `installed`.
- `install_from_index` возвращает `ok:true` только при успешном exit.

### UI default `/` — `crates/server/assets/next/next.js`

- `loadMarket(query, url, refresh, notice)`: при ошибке `/indexes` выбирает
  здоровый индекс, а если здорового нет — показывает локализованное сообщение
  `market.indexError` с URL и причиной, не вызывая `/index`; ошибки `/index`
  показываются через `message` сервера (URL+причина уже внутри).
- Кнопка `#dshr-market-retry` («Retry»/«Повторить») вызывает loadMarket с
  `refresh=true`; `#dshr-market-index` переключает два индекса, выбор
  сохраняется при поиске; `#dshr-market-install-output` показывает вывод
  установщика.
- `confirmInstall` проверяет `result.ok === true`; `{ok:false}` и не-2xx
  показывают «Install failed: …» и **не** пишут «Installed».
- Новые ключи `PANEL_MESSAGES` (en/ru): `market.retry`, `market.indexSelect`,
  `market.indexError`, `market.installFailed`, `market.installFailedUnknown`.

### Legacy `/legacy` — `crates/web/src/plugin_market_index.rs` (+ dist)

- `with_refresh` + `fetch_entries(state, refresh)` + `load_sources(state, refresh)`:
  Retry запрашивает свежий `/indexes?refresh=true` и `/index?...&refresh=true`.
- `load_sources` предпочитает здоровый источник и не выбирает error-элемент,
  если есть живой.
- Кнопка `.plugin-market-retry` («Retry»/«Повторить») появляется при ошибке
  источника/загрузки.
- Не-2xx install теперь показывает `market_install_failed` в status (а не
  только alert) — «Install failed» и не «Installed».
- Пересобран `crates/web/dist` (`trunk build --release`), сервер встраивает его.

## 4. Карта критериев I2-01…I2-07

| ID | Реализация | Проверка |
|---|---|---|
| I2-01 | `NEGATIVE_CACHE_TTL=2s`, `refresh=true`; Ok — 300 s | unit `failed_fetch_is_not_cached_for_the_full_ttl`, `negative_cache_window_is_bounded`; HTTP `transient_index_failure_is_not_sticky_and_retry_forces_a_fetch`, `index_listing_reports_the_error_and_refresh_recovers`; e2e Retry |
| I2-02 | `next.js` error state + URL + `message` + Retry; `/indexes` all-error не ведёт в `/index`; legacy error alert + Retry | e2e «I2: a failed index shows…», «I2: Retry bypasses…», «I2: the follow-up…cache=hit» |
| I2-03 | `/index` (`total/plugins/nextOffset/metadata`) уже был; добавлен селектор двух индексов и сохранение выбора | e2e «switching between two configured indexes persists across a search»; HTTP `manages_sources_and_searches…`, `sorts_filters_pages…`, `serves_local_git_index…` |
| I2-04 | preview/confirm/install (существовало) + честный результат + live installed | e2e preview → confirm → файл `cordis/packages/dsh-plugin-e2e-panel/package.json` → `/v1/plugins/installed`/`status` → Installed tab; HTTP preview/install валидации |
| I2-05 | HTTP 500 с `{ok:false, output, message, code}`; таймаут 504 + `kill_on_drop` | HTTP `failed_install_returns_an_honest_error_with_output`; unit `installer_timeout_kills_the_child_process`, `install_failure_message_is_localized_and_keeps_the_exit_code`; e2e failed install (alert+output, no «Installed») |
| I2-06 | `market_failure_line`/`log_market_failure` с route/url/reason/cache/duration_ms/upstream_attempt | unit `market_failure_log_names_route_url_reason_cache_duration_and_attempt`; e2e grep `serve.log` (cache=miss, cache=hit, upstream_attempt) |
| I2-07 | 20 s timeout сохранён, ошибка `could not fetch …` локализуется; после сбоя Retry с refresh успешен | HTTP/unit refresh после ошибки; smoke default-индекс — вручную (см. ниже) |

## 5. Верификация

- `cargo test -p dshr-server` → **225 passed, 0 failed** (в т.ч. 4 новых unit и
  4 новых HTTP-теста в `tests/plugin_index.rs`).
- `cargo check --manifest-path crates/desktop/Cargo.toml --locked` → OK.
- `DSHR_RUNTIME_AUTO=0 DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary
  target/debug/dshr` → **414/414 checks passed** (новый блок I2 в official-shell
  сценарии; сценарий /legacy тоже зелёный).
- Ручной repro-скрипт после фикса: `indexes` 200 (1 hit) → `index` 502 cache=hit
  → `refresh=true` после восстановления upstream → 200 (2 hits);
  `desktop`-лог содержит `cache=miss` / `cache=hit`, `upstream_attempt`,
  `duration_ms`, `route=…`, `url=…`, `reason=…`.
- Ручной smoke default-индекса на чистом временном home (без
  `plugins.market_indexes`): `GET /indexes` → 200 за 1.23 s,
  `https://cdn.dsh.so/market/index.json`, `error: null`;
  `GET /index` → 200 за 0.06 s, `total: 16934` (не 502 и не «вечная» загрузка).

Примечание: negative cache намеренно оставлен как **bounded 2 s** (вариант
«bounded negative TTL ≤ 1–2 s + refresh=true» из I2-01), чтобы: (а) серия
одинаковых ошибок в пределах окна не ходила в сеть и логировалась как
`cache=hit` (I2-06), (б) Retry из UI с `refresh=true` восстанавливался сразу,
(в) без refresh ошибка не залипала дольше 2 s. Ни один путь не использует
ошибку из кэша для preview/install.
