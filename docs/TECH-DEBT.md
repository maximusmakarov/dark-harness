Русский | [English](TECH-DEBT.en.md)

> **Актуализация 21.12.2026 (t10 INT):** вендор-инвентарь обновлён до 0.3.0-rc.4
> (74 reference-пакета; 38 вендоренных `ui-*` 0.3.0-rc.4; cordis 4.2.1; решения:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). Числовые сведения о 67 пакетах / 0.2.3-alpha.4 ниже
> относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`
> и [отчёт t10](plans/2026-12-20-parity-integration.md).

# Tech debt register

Обновляется по мере закрытия; приоритеты — по влиянию на безопасность и основные сценарии.

Здесь только актуальные долги и принятые границы. Закрытые записи,
исторический аудит 10.12.2026 и старый desktop-чек-лист перенесены в
[history/TECH-DEBT-ARCHIVE.md](history/TECH-DEBT-ARCHIVE.md) и не являются
текущим статусом. Актуальная сводка — [STATUS.md](STATUS.md). Строка
считается закрытой, только когда у неё есть доказательство (тест, гейт,
receipt) или явное решение владельца.

## Принятые границы (C-full + compat-hardening, 16.12.2026)

C-full принят владельцем 13.12.2026 в объёме local owner-scope parity; отдельный
трек не открывается. 16.12.2026 трек t8 закрыл CF-1…CF-6 и подтвердил границы;
t5/t6/t7/t9 закрыли host-сервисы/config/thread, резолвер/lifecycle/native addons и
платформы/подпись.

- **Нативный OS-диалог выбора папки** — P3/optional backlog. Только по
  продуктовому требованию: Tauri 2, матрица macOS/Windows/Linux, fallback
  на серверный directory browser, security-ревью. Появится требование —
  отдельная UX-задача, не возврат C-full.
- **C-full (design-system, SlotMap, React-контекст)** — закрыт в объёме local
  owner-scope parity: 38 официальных ui-пакетов (14 ядра + 24 feature), React 19.3.1,
  контракт 1.2, shell-context v1, owner-renderer/callback/store-seats/`hoc`,
  conformance n=11. Принятые границы: оставшиеся 29 reference-пакетов — решения
  владельца (`crates/server/assets/vendor/decisions.json`: 28 equivalent-in-shell,
  1 external-boundary AB-2), `/` и desktop — официальный React-shell (t4), Leptos — fallback `/legacy`,
  builtin-capture реализован (t3, 17.12.2026), автоматического golden-diff нет (ручной
  чек-лист UI-PARITY-MATRIX §3).
- **Config/thread parity** — реализованы эквиваленты t5/t6 (см. таблицу ниже);
  t5 закрыл `configEditor`: мутирующие операции, слои, ревизии, revision-fence,
  межпроцессный lock, миграция документа профиля и fail-closed schema-валидация
  (DSH profile-patch rows и миграции — эквивалент `<home>/cordis/profile.json`
  v2, один модуль на sidecar). t6 закрыл projection-часть: произвольный реестр
  units, persisted cache `<home>/cordis/projection-cache.json`, редактированный
  event-log/thread RPC (`session.events`/`thread`/`fork`/`rewind`, side/rewind
  origins, стабильные TurnId) и синхронный `onChanged`/`onEventChanged`.
- **pnpm-менеджер upstream** — не портирован: установка/удаление/включение идут
  через CLI-эквивалент (`dshr plugin npm ...`), bundle-патчи, registry-планы,
  pnpm-lock и version-exemptions не воспроизводятся; `allowBuilds`/`pendingBuilds`
  реализованы собственной JSON-политикой (`build-policy.json`, t7). Резолвер
  пакетов pnpm-совместим в объёме t8: registry/алиасы, `workspace:` (локальный
  монорепозиторий и rewrite для registry), `file:`/`link:`/`portal:`/`.tgz`,
  git-спеки и транзитивные git-зависимости, lock/offline.
- **Пиксельный паритет** — non-blocking; non-blank 1280/mobile gate есть,
  эталонное сравнение — ручное ревью.
- **Платформы:** Windows — сеть только deny (решение владельца 16.12.2026),
  AppContainer fail-closed, большой дерево — через `dshr sandbox create`; Linux —
  Landlock ABI v3 обязателен, на ABI v5+ ограничивается `ioctl`; read-scope —
  `protected` по умолчанию (t10), `unrestricted` — явный opt-out; Windows desktop-окно проверяется GUI-smoke
  (`scripts/windows-gui-smoke.ps1`, CI-джоба `windows-gui`), трей/визуал — ручной чек-лист.
- **Подпись:** Windows Authenticode и Apple Developer ID/notarization не планируются
  (решения владельца 17.12.2026; SignPath Foundation отклонил заявку 16.12.2026, личное
  использование), артефакты без подписи/ad-hoc; пайплайны и dry-run опциональны (B1/B2 сняты).
- **Прочее:** отзывы market — локальные + peer-to-peer федерация
  (`plugins.review_federation`, без центрального сервиса);
  `dsh.client.external` не поддержан by design; MCP/Cordis-sidecar в
  платформенной песочнице по умолчанию (t9, остаточные границы — AB-6);
  WASM без отзыва ключей/CT-журнала (AB-5); пользовательские серверные
  error-тексты локализованы ru/en по `ui.language` (t7; `message`/`message_key`/`code`,
  английский `error` и `--json` сохранены); локаль plugin-фреймов следует
  `ui.language` (t12, fallback en), нативные окна/трей — тоже (t12);
  `DshrError`/`--json` — по дизайну.

## Открыто

Открытых строк кода нет: compat-hardening (t2–t13) и full-parity-hardening
(t2–t18) закрыты (код, тесты, гейты); полная верификация t14 и документация t15
завершены — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md), итоговый отчёт
[reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).
Внешний остаток B8 закрыт native-приёмочным прогоном на Windows Server 2019
x64 (VMware, non-elevated; [отчёт](reports/b8-native-2026-12-19.md)).
B1/B2 сняты решениями владельца, B3/B4/B7 закрыты. `web_fetch`-дистилляция — гипотеза с гейтом, вынесена в Deferred;
внешнее ревью 10.12.2026 закрыто (раунды 336–338), Windows-семейство — 342–346,
Linux F15 — 347, W5 — 349.

## C-full — решение владельца (ADR-041/042), закрытие t8 (16.12.2026), актуализация t15 (18.12.2026)

C-full принят владельцем 13.12.2026 в объёме local owner-scope parity. Трек t8
(16.12.2026) закрыл CF-1…CF-6; трек t2 (17.12.2026) вендорил все 24 feature-пакета:
вендорены 38 официальных ui-пакетов (14 ядра + 24 feature), список 67 reference-пакетов
и 29 оставшихся решений (`crates/server/assets/vendor/reference-ui-packages.txt`,
`decisions.json`) проверяются гейтом `scripts/check-vendor-inventory.py`; React
19.3.1; контракт `1.2` (`/v1/health.client_contract`); shell-context v1; SlotMap
122 слота + owner-renderer/callback/store-seats/`hoc`; официальный shell на `/` и в desktop (t4) с plugin-кадрами и слотами (t16);
`plugin-smoke` 177/177, web-e2e 142/142, conformance n=11. Спецификация и приёмка — [C-FULL-SPEC](C-FULL-SPEC.md),
[C-FULL-ACCEPTANCE](C-FULL-ACCEPTANCE.md), [ADR-040](adr/040-react-client-half.md),
[ADR-042](adr/042-c-full-phase.md).

| Направление | Состояние (18.12.2026) | Границы / остаток |
|---|---|---|
| Design-system `@deepseek-ai/dsh-client-ui-*` | Вендорены 38 официальных ui-пакетов (14 ядра + 24 feature) + cordis/zod; entry каждого проверяет `vendor-ui-smoke`, живая поверхность ядра — `plugin-smoke`; `THIRD_PARTY_NOTICES.md` на все; provenance в `decisions.json` | 29 reference-пакетов с решениями владельца (28 equivalent-in-shell, 1 external-boundary AB-2); feature-пакеты смонтированы в официальном shell (t4, plugin-слоты t16/t18) |
| React-контекст и состояние шелла | shell-context v1 (`ctx.get('shellContext')`, `useShellContext`, алиас `host-state`; шелл — единственный владелец) | Общего React-контекста между iframe нет (у каждого свой JS-реалм) |
| SlotMap / owner-renderer / mounted-model | Каталог 122 слотов, правила `SlotCore`, цепной owner-renderer, callback-мост ownerProps, store-seats, `hoc`-якоря, полный chat-view; builtin-capture t3: built-in записи SlotMap кадра и захват через `entries()`, probe-тесты shadowing/builtin-capture/mounted-model; live SSE-сессии | два core-узла чата рендерит шелл, пока ячейка не затенена; mounted-model — событийный адаптер, не полный SlotMap DSH |
| Контракты `dsh.client.runtime`/`host_modules` | Версия 1.2 в `/v1/health.client_contract`; checksum/размер 8 МиБ в discovery/`X-DSHR-Runtime-Sha256`; обе ветки активны; `external` отвергнут | Отдельной подписи JS-runtime нет (пакет+checksum) |
| Официальный shell | `/` и desktop (t4): официальные layout/sidebar/workspace/conversation/chat + панели dshr Settings/Plugins/Market; plugin-кадры/слоты, ownerProps/store/callback-мост в официальном SlotCore (t16), chain-элекция, nested children/anchor и builtin-capture (t18) | Leptos — fallback на `/legacy`; `/next` и `/conversation-probe` — alias/probe; chain-слот с plugin-кандидатами при отказе всех кандидатов не подставляет stock fallback; `panel`/dshr-слоты без official region не рендерятся |
| Визуальный паритет | Non-blank 1280/mobile gate + ручной чек-лист UI-PARITY-MATRIX §3 | Автоматического golden-diff нет (решение владельца) |
| Host-сервисы/config-движок | Эквиваленты t5: `sandboxPolicy`, `spillStore`, `dsh-skill`; `configEditor` с мутирующими `edit`/`editRow`/`insert`/`remove` + `watch`/`revision`, полным schema-валидированием, слоями defaults → base → profile (`<home>/cordis/profile.json`, v2) → user, revision-fence и межпроцессным lock; миграция v1/`entries`/`rows` → v2 на старте; settings schema-валидация/слои/revision/provenance (включая слой `profile`), `replace`/`mutate`/`watch`; client-only сервисы явно unsupported; `pluginManager` BundleInfo-совместим | pnpm-менеджер (bundle-патчи/registry-планы/version-exemptions), per-agent skills не портированы; sidecar владеет строками своего модуля (строка чужого модуля не стартует), пользовательский settings-слой выше profile-слоя и затеняет правку; `credentials`/`approval` fail-closed |
| Thread-модель / `sessionProjections` | t6: lineage, `turn_outline` (preview ≤50/120), реестр projection units (`register`/`stateOf`/`readerFor`/`dispose`), persisted cache, `checkpoint`/`restore`/`hydrate`, редактированный event-log/thread RPC (`session.events`/`thread`/`fork`/`rewind`, side/rewind origins, стабильные TurnId), синхронный `onChanged`/`onEventChanged`, live `session-events` | Полные промпты/сообщения/tool-results не покидают сервер (только bounded preview/метаданные); sidecar получает редактированный журнал |
| npm-установка / lifecycle / native addons | Собственный pnpm-совместимый резолвер: CAS/lock/`--offline` (lock+store+git-кэш), npm-алиасы, `workspace:` в локальном монорепозитории (и rewrite для registry), `file:`/`link:`/`portal:`/локальный `.tgz`, git-спеки и транзитивные git-зависимости (commit-кэш, `#semver:`, подкаталог); `build-policy.json` (`allowBuilds`/`pendingBuilds`/`approvedBuilds`); native addons `--no-addons` + opt-in | Legacy `npm` fallback — только `http(s)://…tgz` и root `workspace:`; git-подмодули не скачиваются; вместо `pnpm-lock.yaml`/pnpm `allowBuilds`-YAML — собственные `dshr-npm-lock.json`/`build-policy.json`; `link:`/`portal:`/workspace материализуются hard-link копией, а не симлинком; pnpm-менеджер upstream (bundle-патчи/registry-планы/version-exemptions) не портирован |
| Плагин-маркет | Format-1 индексы (http(s)+git+https/git+ssh/git+file), preview/confirm, фильтры/сортировки/версии/`engines.dsh`; официальные bundles (30 записей, 1 совместимая; перепроверены 18.12.2026) | Официального индекса DSH нет; отзывы — локальные + peer-to-peer федерация; остальные официальные записи `compatible:false` с причиной, `missing` и владельцем `owner` (t13) |

Внешние блокеры и полные доказательства по каждой строке — в
[COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md); строки PK/HS/CE/TM/QS/UX/GT/DOC
закрыты треками t2–t14 и отмечены там.

## Deferred / Won't fix / принятые компромиссы

| Приоритет | Долг | Комментарий |
|---|---|---|
| Hypothesis (gated) | `web_fetch`: дистилляция — сначала замер, не код | Большой ответ режется `output_limit_chars` (30 000 по умолчанию) и сбрасывается в spill-файл ([registry.rs:315](../crates/tools/src/registry.rs)), то есть модель получает «обрезано + путь» и дальше читает `read` с offset/limit — ровно тот многошаговый паттерн, который `fastsh` убирает структурной картой. Усечение **не** отменяет дистилляцию, а создаёт её повод: обрезанный хвост всё равно приходится вычитывать. Делать (`--query`/`--section` по заголовкам, бюджет ~8 КБ) только по гейту: по журналам сессий (в них есть всё — «model-visible means logged») посчитать долю `ToolResult` с `web_fetch`, у которых сработал output-limit, и число follow-up `read` до следующего ответа модели; сигнал — медиана ≥ 2 follow-up на такой fetch. Пока гейт не пройден — это гипотеза, а не долг. Раунд 353: гейт реализован — `scripts/web-fetch-distill-gate.py` (медиана follow-up `read`, доля усечённых, JSON, exit code) и `scripts/test-web-fetch-distill-gate.py` (4 кейса, в CI). Прогон на локальном `~/.dshr`: 3 журнала, 0 `web_fetch` → `insufficient data`; код дистилляции не пишем до прохождения гейта. Детальное ревью — [REVIEW-P3-WEB-FETCH](history/REVIEW-P3-WEB-FETCH.md): исходный гейт считал read того же шага и любые read; в раунде 355 он переписан на строгую метрику (read/grep по spill-пути в следующем assistant-сообщении), локальный прогон — 3 журнала / 0 fetch / insufficient data. Main-content extraction и карта разделов реализованы в раунде 356 (Wikipedia: spill 256 958 → 250 193 байта с TOC, меню убрано, первый кусок содержит карту `History`/`Syntax and features`; страница всё ещё 8.3× лимита). Раунд 357: добавлен opt-in `tools.web_fetch_max_chars` (null = общий лимит; per-tool cap переживает `filtered`), замер 100 000 — 93 839 символов и ≈ 2–3 чтения вместо ≈ 9; дефолт не изменён. Следующий шаг — реальный трафик для строгого гейта. Re-open: прогнать `scripts/web-fetch-distill-gate.py` на реальном трафике; нужно ≥ 20 сэмплов и медиана ≥ 2 targeted `read`/`grep` в следующем assistant-сообщении, затем реализовать `--query`/`--section` с fallback на spill. |
| Done (F4, ADR-052) | Plugin-маршруты доверяли `Origin: null` | Закрыто 14.12.2026: маршруты несут auth-политику reference (`required` по умолчанию, `anonymous`, `deny`), мост добавляет per-frame capability в `fetch`/`WebSocket`; `Origin: null` без capability получает 401 ([ADR-052](adr/052-plugin-route-auth.md)). |
| Deferred (владелец, 16.11.2026) | Desktop: mandatory-policy и дифференциальные обновления | Официальный `apps/desktop` 0.2.2-rc.3 закрывает это Electron-инструментами; `dshr` откладывает по решению пользователя. NSIS-инсталлятор закрыт: `packaging/windows/dshr.nsi` + `scripts/package-windows.ps1` в джобе `desktop-windows`, тихая установка/удаление в CI, самостоятельная сборка — [WINDOWS.md](WINDOWS.md). Сделано в S2: single-instance, login-shell env, CLI-launcher. Решение по C-full — [ADR-041](adr/041-c-full-decision.md). |
| Deferred (принятая граница) | Windows sandbox: прямой запуск на большом дереве и сеть только deny | Реальный Windows-хост появился: Windows 11 Enterprise Evaluation 24H2 x64 в QEMU/TCG (`.vm/`), проверены shipped v0.1.0 и HEAD-сборки. Раунды 342–346: AppContainer изолирует файлы (внутри ок, снаружи `Access is denied`, read-only запрещает запись), сеть закрыта (DNS не резолвится), `--network allow` отклоняется fail-closed, setup — 0.2–0.4 с (было 9–11 с), а большие репозитории идут через `dshr sandbox create` (клон/копия без тяжёлых каталогов), поэтому ACL не раскатывается по реальному дереву. Прямой запуск AppContainer на репозитории с `target/` остаётся медленным (~1.2–1.7 мс/файл на каждый вызов) — это документированная граница, а не забытый долг; persistent helper мог бы её смягчить; замер воспроизводится `scripts/bench-windows-sandbox.ps1 -Files 0\|2000`. **Решение владельца (16.12.2026): сеть только deny** — `--network allow` отклоняется (exit 125), общая проверка `ensure_network_supported` тестируется на всех ОС, Windows-CI гоняет `the_helper_rejects_network_allow`, `dshr doctor` печатает `network: deny-only; --network allow is rejected`; пересмотр — с Windows-хостом и capability `internetClient`. AppContainer включён по умолчанию, CI-шаг на Windows с раунда 348 блокирующий. |
| Закрыто решением владельца (15.12.2026) | Notarization | Платный Apple Developer ID для бесплатного продукта не используется; `.app` подписывается ad-hoc. Пайплайн (`APPLE_*`/`DSHR_CODESIGN_IDENTITY`, `scripts/notarize-app.sh`) остаётся опциональным на случай появления сертификата; `scripts/test-signing.sh` (macOS-CI) проверяет dry-run и отказ при неполных секретах, `scripts/notarize-app.sh --dry-run` проверяет входы; чек-лист включения — [SIGNING.md](SIGNING.md). |
| Закрыто решением владельца (B1 снят, 17.12.2026) | Windows Authenticode-подпись | Владелец не покупает платный сертификат; SignPath Foundation отклонил заявку 16.12.2026 (недостаточно публичной узнаваемости), подпись не планируется — артефакты без подписи, SmartScreen предупреждает. Опциональный пайплайн остаётся: PFX (`WINDOWS_CERTIFICATE`/`WINDOWS_CERTIFICATE_PASSWORD`), dry-run `scripts/test-sign-windows.ps1` и `release.yml` с `Get-AuthenticodeSignature`; при появлении сертификата подпись включается без изменения кода. Целостность — `SHA256SUMS`, provenance или сборка из исходников ([WINDOWS.md](WINDOWS.md), [SIGNING.md](SIGNING.md)). |
| Done (t10, 17.12.2026), остаточные границы | Read-scope секретов | `sandbox.read_scope: protected` по умолчанию; `deny_read`/`deny_names`/`allow_read`; macOS Seatbelt `deny`+regex, Linux Landlock allow-list с разбиением каталогов, Windows AppContainer deny-ACL; `unrestricted` — явный opt-out. Секреты (`~/.ssh`, `~/.aws`, `.env`, `credentials.json`, `secrets.*`, `/etc/shadow`, …) не читаются, кэши/инструменты/workspace читаются. Остаточные границы: новые файлы в разбитом каталоге Linux, пропуск `node_modules`/`target`/`.git`, кэши целиком, Windows `unrestricted` не открывает диск; тесты `seatbelt_protected_read_scope_denies_secrets`, `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`, `landlock_protected_read_scope_denies_secrets_and_allows_workspace`, `appcontainer_protected_read_scope_denies_workspace_secrets`; отчёт [reports/read-scope-2026-12-17.md](reports/read-scope-2026-12-17.md); [SECURITY.md](../SECURITY.md), [LIMITATIONS.md](LIMITATIONS.md) §2.3. |
| Done (17.12.2026), граница для старых ядер | Linux: `ioctl` на ABI v5+ | `linux.rs` выбирает ABI v5 на Linux 6.10+ и ABI v3 на 6.2–6.9; на ABI v5+ запрашивается `IOCTL_DEV` и `ioctl` на устройствах вне разрешённых корней запрещается. Тест `landlock_v5_denies_ioctl_on_device_outside_workspace` (проверен на Linux 7.0.0 VM, см. reports), unit `selects_landlock_abi_from_kernel_release`/`landlock_v5_requires_linux_6_10_and_the_landlock_lsm`; тесты ABI v3 остаются. На ядрах ABI v3/v4 `ioctl` не опосредуется — принятая граница. |
| Deferred (решение владельца, 16.12.2026) | WASM/плагины: нет отзыва ключей и прозрачного журнала | Подпись Ed25519 покрывает имя и sha256 wasm, доверие — только `plugins.trusted_keys`; неподписанный/чужой ключ отклоняются (`rejects_unsigned_plugin_when_signature_is_required`, `rejects_signature_from_untrusted_key`, `rejects_signature_without_trusted_keys`). Отзыв/срок действия/CT-журнал — отдельное решение владельца; модель угроз — [PLUGINS.md](PLUGINS.md) и [SECURITY.md](../SECURITY.md). |
| Done (t9, 17.12.2026), остаточные границы | MCP-серверы и Cordis-sidecar в платформенной песочнице | stdio MCP, Cordis-sidecar и ACP stdio MCP по умолчанию идут через Seatbelt/Landlock/AppContainer (`workspace-write`; network allow на macOS/Linux, deny на Windows); политика `sandbox.mode`/`sandbox.network`; `danger-full-access` — явный opt-out с предупреждением; недоступный backend — fail-closed; Cordis получает запись в `<home>/cordis` и `grants.write`. Остаточные границы: read-scope t10 protected, `network: allow` на Unix без ограничения, Windows deny-only (сетевые функции и loopback host-bridge требуют opt-out), доверенный код (OR-4). Тесты `mcp_server_runs_in_the_platform_sandbox`, `cordis_sidecar_runs_in_the_platform_sandbox`, `confined_fails_closed_without_a_backend`; отчёт [reports/mcp-cordis-sandbox-2026-12-17.md](reports/mcp-cordis-sandbox-2026-12-17.md). [MCP.md](MCP.md), [SECURITY.md](../SECURITY.md). |
| Done (17.12.2026) | Windows desktop GUI-smoke | `scripts/windows-gui-smoke.ps1` (WebView2/CDP: окно/видимость, Web UI, Settings, Plugins, сессия, relaunch) + CI-джоба `windows-gui`; отчёт с Windows 11 VM — [reports/windows-gui-smoke-2026-12-17.json](reports/windows-gui-smoke-2026-12-17.json) (7/7). Иконка трея и визуальные детали остаются ручным чек-листом в [WINDOWS.md](WINDOWS.md). |
| Done (17.12.2026) | Федеративные отзывы plugin market | Peer-to-peer федерация: экспорт `GET /v1/plugins/reviews/federation` (`dshr.plugin-reviews.v1`) и агрегация `plugins.review_federation.sources` (`[{url, token_env?}]`, HTTPS по умолчанию, 16 источников, 2 MiB, таймаут/кэш, атрибуция `source`, dedupe, ошибка фида не скрывает локальные отзывы); `GET /v1/plugins/reviews` и `/v1/plugins/catalog/{name}` агрегируют локальные и удалённые; UI получает общий average/count. Тесты `reviews_federation` + config, docs CONFIG/API/PLUGINS/OpenAPI. Центральный сервис не требуется. |
| Принятый компромисс | CSP opt-in-кадров открывает origin сервера для скриптов и host-маршрутов | Новые сетевые разрешения opt-in кадра (`host_modules`): `script-src ... <origin>` для `/v1/runtime/*` и с раунда 84 — `connect-src <origin>` для C1 host-маршрутов плагина (без него браузерный fetch плагина к своему маршруту падал «Failed to fetch»); `img-src`/`style-src` по-прежнему не расширены, внешней сети нет, кадры без `host_modules` полностью network-free (`connect-src 'none'`). Компромисс осознанный; host-header-инъекция в CSP закрыта валидацией `request_origin`. |
| By design | `dsh.client.external` не поддерживается | Внешние модули не подключаются: бандл самодостаточен, приносит модули сам через `dsh.client.runtime` или берёт их из общего рантайма хоста через `dsh.client.host_modules`. |
