Русский | [English](COMPATIBILITY.en.md)

> **Актуализация 21.12.2026 (t10 INT):** вендор-инвентарь обновлён до 0.3.0-rc.4
> (74 reference-пакета; 38 вендоренных `ui-*` 0.3.0-rc.4; cordis 4.2.1; решения:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). Числовые сведения о 67 пакетах / 0.2.3-alpha.4 ниже
> относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`
> и [отчёт t10](plans/2026-12-20-parity-integration.md).

# Совместимость с DSH

Матрица возможностей текущего среза `dshr` (0.3.0 + full-parity-hardening,
18.12.2026) относительно DSH Desktop/CLI. Это единственный лист статуса
возможностей; техдолг и принятые границы — [docs/TECH-DEBT.md](TECH-DEBT.md),
разрывы, доказательства и внешние блокеры — [COMPATIBILITY-GAPS.md](COMPATIBILITY-GAPS.md),
свободная матрица — [FULL-PARITY-PLAN.md](history/FULL-PARITY-PLAN.md), паритет —
[PARITY.md](PARITY.md), детали плагинов — [PLUGINS.md](PLUGINS.md), итоговый
отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).

| Область | dshr | Статус |
|---|---|---|
| TUI | ratatui, стрим, tool-карточки, approvals | ✅ |
| Headless | `dshr run`, JSON output, cassettes | ✅ |
| HTTP/SSE + Web UI | axum, bearer, approvals, JSON-RPC, rate-limit; официальный React-shell на `/` и в desktop (Leptos — fallback `/legacy`); Settings → Quality/General/Connection/Models/Plugins/Market | ✅ |
| Rust SDK | typed HTTP/SSE client | ✅ |
| ACP v1 | initialize/new/load/resume/close/prompt/cancel, permissions, fs, terminal, image/audio/resource, HTTP/stdio MCP; compaction из `config.agent.compaction` | ✅ |
| Сессии | JSONL, resume, fork/rewind/title/search, LLM-заголовки, FTS5, импорт DSH v4; `parent_session`/`origin`/`delegation_depth` для fork/subagent-потомков | ✅ |
| Промпт/AGENTS/skills/compaction | deterministic, discovery, compaction; единый merged-config для CLI/ACP/server | ✅ |
| Инструменты | read/write/edit/apply_patch/glob/grep/bash/todo/ask_user/present | ✅ |
| MCP | stdio/HTTP tools/resources/prompts/sampling (GET-SSE), elicitation в stdio и HTTP | ✅ |
| Web | `web_fetch` SSRF, Brave search | ✅ |
| Jobs | background, output, kill | ✅ |
| Субагенты/workflows/teams | spawn, DAG, durable board; subagent-сессии связаны lineage-полями и `turn_outline` | ✅ |
| Расписания | cron, run-due, daemon, lock | ✅ |
| LSP | hover/definition/references/diagnostics | ✅ |
| Office | docx/xlsx/pptx read/create | ✅ |
| CUA/browser | Chrome navigate/screenshot/click/type/eval | ✅ |
| WASM-плагины | wasmi core + wasmtime component/WIT, fuel, 64 MiB, sha256, Ed25519 при политике подписи; нет отзыва ключей/CT-журнала и hot reload — принятая граница (AB-5) | ✅ |
| npm/Cordis-плагины | sidecar (Node 24.21.0 автоматически или системный), собственный резолвер + CAS/lock, npm-алиасы/workspace-rewrite, lifecycle-политика `build-policy.json`, native addons только по opt-in, hot reload; host-сервисы/config/thread — эквиваленты с границами; design-system — 38 официальных ui-пакетов (14 ядра + 24 feature), React 19.3.1, контракт 1.2, conformance n=11 | ⚠️ частично |
| Plugin market | format-1 индексы (http(s) + git+https/git+ssh/git+file), preview + подтверждение, фильтры/сортировки/пагинация/версии, `engines.dsh` — advisory-предупреждение по DSH API-профилю `0.3.0-rc.4` из `dsh-api-profiles.json` (не по версии продукта dshr), отсутствие `engines.dsh` — `unknown`; реально блокируют только известные отсутствующие host-capabilities (official-каталог, явные `dsh.capabilities` или legacy-overlay) — `capability-blocked` с reason/missing/owner и явным `force:true`; официальные bundles/recommendations (30 записей, совместима 1; перепроверены 18.12.2026, у остальных reason/missing/owner); официального индекса DSH нет; отзывы — локальные + peer-to-peer федерация `plugins.review_federation` (без центрального сервиса) | ⚠️ частично |
| Host HTTP-маршруты плагинов | exact/prefix/fallback/upgrade; стриминг SSE/chunked; auth-политика reference (`required`/`anonymous`/`deny`) + per-frame capability (ADR-052) | ✅ |
| Клиентский рантайм DSH (C-full) | закрыт в объёме local owner-scope parity: 38 официальных ui-пакетов (14 ядра + все 24 feature), React 19.3.1, shell-context v1, SlotMap/owner-renderer/store-seats, официальный shell — штатный на `/` и в desktop (t4), Leptos — fallback `/legacy`; оставшиеся 29 reference-пакетов — решения владельца (28 equivalent-in-shell, 1 AB-2), builtin-capture реализован (t3), golden-diff — принятая граница | ⚠️ частично |
| OTel | OTLP/HTTP traces и metrics, GenAI semconv | ✅ |
| Песочница | macOS Seatbelt; Linux Landlock ABI v3 + seccomp, fail-closed без ABI v3; на ABI v5+ также ограничивается `ioctl`; read-scope — `protected` по умолчанию (t10, п. PL-4), `unrestricted` — явный opt-out | ✅ |
| Windows sandbox | AppContainer по умолчанию, fail-closed при недоступности; сеть только deny (`--network allow` отклоняется), CI-шаг блокирующий | ✅ |
| Desktop | Tauri v2 (loopback `dshr serve`) + PWA; macOS `.app`/DMG, Linux tar+deb, Windows zip + NSIS installer; нативные окна ru/en | ✅ |
| Дистрибутивы | архивы на 5 таргетов, SHA256SUMS, опциональная Ed25519-подпись, provenance, бинарная формула, bottles в GHCR + tap `homebrew-dshr` | ✅ без подписи: Windows Authenticode и Apple notarization не планируются (решения владельца, B1/B2 сняты); целостность — SHA256SUMS/provenance |
| Windows installer | NSIS per-user установщик `dshr-<version>-setup.exe` в релизе; тихая установка/удаление проверяются в CI; Windows-подпись не планируется (B1 снят), опциональный пайплайн остаётся при появлении секретов | ✅ |
| i18n | TUI/CLI ru/en; веб-UI полностью ru/en (оболочка, Models, Settings/Quality/Plugins/Market), переключение в Settings → General без перезагрузки; desktop — ru/en по `DSHR_DESKTOP_LANG`/локали; пользовательские ошибки сервера локализованы ru/en по `ui.language` (`message`/`message_key`/`code`, английский `error` сохранён); 8 языков DSH нет; `DshrError`/`--json` — en по дизайну | ⚠️ частично |
| MCP OAuth | client-credentials + refresh токена | ✅ |
| Settings → Quality | merged-config (defaults → bundles → profile → user), `revision` + `expected_revision` (409), live-применение со следующего хода; ACP compaction следует конфигу | ✅ |
| Thread-модель / `sessionProjections` | lineage, `turnOutline`, `sessionStats`/`tokenUsage`, реестр projection units (`register`/`stateOf`/`readerFor`/`dispose`), persisted cache, `checkpoint`/`restore`/`hydrate`, `session.events`/`thread`/`fork`/`rewind` (side/rewind origins, стабильные TurnId), синхронный `onChanged`/`onEventChanged` | ✅ работает |

Обозначения: ✅ есть, ⚠️ есть с границами/частично, ❌ нет или не поставляется.

Проверка реальных плагинов (conformance — [CONFORMANCE.md](CONFORMANCE.md)): набор
n=11 (`@kt11/dsh-deepseek-balance`, `dsh-remote`, `@ruoyang/dsh-plugin-deepseek-balance`,
`dsh-genui`, `dsh-session-superagent`, `dsh-mnemon`, `@99galaxy/dsh-plugin-market`,
`dsh-plugin-codegraph-panel`, `@goodandready/dsh-plugin-notify`,
`dsh-plugin-debugging`, `dsh-plugin-studio`) проходит в smoke; `dshmarket@1.88.1`
устанавливается и регистрирует `cmd__dshmarket__find-plugin`;
`@nanmicoder/dsh-agent-teams@0.1.34` и `@local/dsh-session-status` требуют
полного набора host-сервисов DSH (в частности `connection` и полноценного
subagent-контракта), которых в dshr нет, и пропускаются с предупреждением. Это
граница C-full, а не регрессия 0.2.x. Для таких плагинов Market показывает
`compatibility.status="capability-blocked"` (`blocking=true`, `compatible=false`,
`advisory=false`, `reason`, `missing`, `owner`); установка по умолчанию
блокируется, но пользователь может нажать «Установить всё равно» (`confirm:true`,
`force:true`) — это не добавляет отсутствующие host-сервисы. С capability
contract v1 такие же блоки вычисляются из явных требований `dsh.capabilities`
(и legacy-overlay) — см. «Host capabilities v1» ниже. Несовпадение
`engines.dsh` — наоборот, только advisory-предупреждение: оно не блокирует
установку и не требует `force`. Источник DSH API-профилей —
`crates/server/assets/vendor/dsh-api-profiles.json` (профиль `0.3.0-rc.4` по
vendor reference); версия продукта dshr в проверке `engines.dsh` не участвует
и отдаётся отдельным полем `dshrVersion`. Отсутствие `engines.dsh` даёт
`unknown`/`unverified`, а не confirmed compatible.

### Как добавить новый DSH API-профиль

`dsh-api-profiles.json` — единственный источник поддержанных поколений API
DSH; продуктовая версия и официальный каталог бандлов в нём не участвуют.
При обновлении vendor reference:

1. Зафиксируйте новый pinned reference в `crates/server/assets/vendor/decisions.json`
   (`reference.repository`, `tag`, `version`, `commit`) вместе с обновлённым
   `reference-ui-packages.txt`.
2. Добавьте запись в `profiles` документа `dsh-api-profiles.json` (schema 1):
   уникальный `id`, `version` из reference и `reference` с тем же
   `repository`/`tag`/`commit`. Старые профили можно оставлять только пока
   мы явно продолжаем принимать их `engines.dsh`-диапазоны.
3. Старший по semver профиль (он же `runtimeVersion` и `apiProfiles[0]`
   после сортировки) обязан совпадать с `reference.version`,
   `reference.repository`, `reference.tag` и `reference.commit` из
   `decisions.json`. Не меняйте для этого продуктовую версию и не
   переиспользуйте версию каталога бандлов (`0.3.0-rc.1`) как API-профиль.
4. Прогоните
   `cargo test -p dshr-server --test api_profiles` и
   `cargo test -p dshr-server plugin_index::tests::dsh_api_profiles_come_from_vendor_reference`
   (плюс `python3 scripts/check-doc-pairs.py` при правке документации).

### Host capabilities v1

Совместимость плагинов с хостом описана версионированными capability-контрактами
(не версией продукта и не DSH API-профилем). Автор объявляет требования в
`package.json` → `dsh.capabilities` (schema 1, `requires: [{id, range}]`), а
публикатор индекса копирует блок в `versions[].capabilities`; гейт Market читает
только копию из индекса. `schema` обязателен и равен 1: отсутствующий/будущий
schema, не-массив `requires`, невалидный id/range или `workspace:` игнорируются
(валидные соседние элементы продолжают действовать), поэтому «неизвестно» никогда
не блокирует. Повторы id допустимы — должны выполняться все диапазоны.

Хост рекламирует закрытый набор `provided` в handshake
`{schema: 1, host: "dshr", provided: [{id, version, owner}]}`: `host.http-routes`,
`host.config-forms`, `host.sessions-snapshot`, `host.session-projections`,
`host.plugin-manager` (все `1.0.0`, owner `dshr-host`). Манифест отдаётся
top-level полем `hostCapabilities` в `GET /v1/plugins/market/index` и
`POST /v1/plugins/market/preview`, в `GET /v1/internal/host-info`, а sidecar
публикует read-only сервис `hostCapabilities`
(`ctx.get('hostCapabilities').snapshot()`, `ctx.inject(['hostCapabilities'], ...)`;
без host bridge — пустой `provided`). Этот handshake — реклама возможностей, а не
отдельный endpoint; версия продукта `dshrVersion` и версии capability не
сравниваются.

Вердикт: официальный курируемый блок (O) авторитетен в v1; затем явные требования
из индекса (D) и legacy-overlay по имени пакета (L) объединяются и проверяются
против `provided`. Неизвестный id или несовпадение диапазона с версией provided —
известный `capability-blocked` (`blocking: true`, `compatible: false`,
`advisory: false`, `reason`, `missing`, `owner`); `missing` дедуплицирован в
порядке источников. Для legacy-overlay reason/owner берутся из записи, для явной
декларации reason генерируется хостом
(`requires host capability <id>; dshr does not advertise it` /
`requires host capability <id> <range>; dshr advertises <version>`), owner — из
реестра известных пробелов (fallback `dshr-host`). Пустой `missing` возвращает
обычный вердикт `engines.dsh`
(`declared-compatible`/`advisory-mismatch`/`unknown`). `force: true` снимает
только capability-блок и только он даёт `forced: true` в успешном install;
advisory/unknown/declared он не меняет. Гейт — UX-совместимость, не граница
безопасности.

Существующие плагины без деклараций сохраняют прежний вердикт (L/O/`engines`);
старый статический список `host_service_incompatibility` заменён данными
legacy-overlay (`connection`, `subagents` → `>=1.0.0`), который исчезнет
автоматически, когда хост начнёт рекламировать эти capability. Official-каталог
остаётся курируемым источником `reason/missing/owner`; инвариантный тест не даёт
рекламировать capability, указанную в `missing` несовместимой официальной записи.
Leptos/React/i18n показывают новую форму без изменений; локализация имён
capability отложена. Механика — `crates/server/src/host_capabilities.rs` и
`compatibility_for_plugin` в `crates/server/src/plugin_index.rs`.

Известные границы текущего среза (полный реестр с критериями и внешними
блокерами — [COMPATIBILITY-GAPS.md](COMPATIBILITY-GAPS.md)):

- **C-full:** все 24 feature-пакета `@deepseek-ai/dsh-client-ui-*` вендорены (t2,
  17.12.2026) вместе с 14 пакетами ядра; оставшиеся 29 reference-пакетов —
  решения владельца в `crates/server/assets/vendor/decisions.json` (28
  equivalent-in-shell, 1 external-boundary AB-2); `/` и desktop — официальный React-shell (t4),
  Leptos — fallback `/legacy`; builtin-capture реализован (t3); автоматический
  golden-diff не поддержан (принятая граница); общего React-контекста между
  iframe нет (у каждого свой JS-реалм).
- **Cordis host:** pnpm-менеджер upstream не портирован — установка/удаление идут
  через CLI-эквивалент; `configEditor` — мутирующий движок профиля (слои, схемы,
  ревизии, миграции `<home>/cordis/profile.json` v2, revision-fence и lock; sidecar
  владеет строками своего модуля); per-agent skill-провайдеры не мостятся;
  `credentials`/`approval` — fail-closed; `worker_threads`/`cluster`/`process.binding`
  недоступны; `conversation`/`sessionPersistence`/`sessionQuery` — read-only.
- **Установка:** собственный pnpm-совместимый резолвер ставит registry/алиасы,
  `workspace:` (локальный монорепозиторий и rewrite), `file:`/`link:`/`portal:`/
  локальные `.tgz` и git-спеки, включая транзитивные git-зависимости; legacy
  `npm` fallback — только для `http(s)://…tgz` и root `workspace:`. Lifecycle-скрипты — только после явного одобрения (`build-policy.json`); native
  addons (`.node`/N-API) заблокированы по умолчанию (`--no-addons`) и требуют
  `allow_native_addons`/`DSHR_ALLOW_NATIVE_ADDONS=1`.
- **Thread/projections:** реализован реестр projection units, persisted cache,
  полный event-log/thread RPC (`side`/`rewind` origins, стабильные TurnId) и
  синхронный `onChanged`/`onEventChanged` в момент события; полные
  промпты/сообщения/tool-results не уходят с сервера.
- **Market:** источник DSH API-профиля —
  `crates/server/assets/vendor/dsh-api-profiles.json` (`0.3.0-rc.4` по vendor
  reference, не `CARGO_PKG_VERSION`); несовпадение `engines.dsh` — advisory,
  отсутствие — `unknown`; блокируют только известные недостающие
  host-capabilities (official-каталог, явные `dsh.capabilities` или
  legacy-overlay; `capability-blocked` с reason/missing/owner, обход
  `force:true`); официального индекса DeepSeek не существует; отзывы —
  локальные + peer-to-peer федеративные фиды (`plugins.review_federation`, без
  центрального сервиса); из 30 официальных записей совместима одна;
  http-индексы — только с `allow_insecure_market_indexes`; git-индексам нужен
  системный `git`.
- **Платформы/безопасность:** read-scope песочницы — `protected` по умолчанию
  (t10: секреты закрыты, кэши/инструменты/workspace читаются; `unrestricted` —
  явный opt-out); Windows — сеть только deny; Linux требует Landlock ABI v3, на ABI v5+
  ограничивается `ioctl` (на ABI v3/v4 — граница); Windows desktop-окно проверяется
  GUI-smoke (`scripts/windows-gui-smoke.ps1`, CI-джоба `windows-gui`, VM-отчёт),
  трей/визуал — ручной чек-лист; MCP-серверы и Cordis-sidecar в платформенной
  песочнице по умолчанию (доверенный пользовательский код; остаточные границы —
  LIMITATIONS §2.3); `dsh.client.external` не поддерживается by design.
- **Подпись:** Windows Authenticode не планируется (B1 снят, личное использование,
  без подписи; опциональный пайплайн остаётся); macOS — ad-hoc, Developer
  ID/notarization не планируются (B2 снят); пайплайны и чек-листы готовы.
- **i18n:** веб-оболочка полностью ru/en; пользовательские ошибки сервера
  локализованы ru/en по `ui.language` (HTTP/API, SSE хода, plugin/market;
  английский `error` и коды стабильны), локаль plugin-фреймов следует
  `ui.language` (t12); `DshrError`/`ToolError` и `--json` — на английском по дизайну.
