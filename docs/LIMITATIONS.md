Русский | [English](LIMITATIONS.en.md)

> **Актуализация 21.12.2026 (t10 INT):** вендор-инвентарь обновлён до 0.3.0-rc.4
> (74 reference-пакета; 38 вендоренных `ui-*` 0.3.0-rc.4; cordis 4.2.1; решения:
> 23 `equivalent-in-shell`, 5 `implemented-in-shell`, 7 `accepted-gap`,
> 1 `external-boundary`). Числовые сведения о 67 пакетах / 0.2.3-alpha.4 ниже
> относятся к состоянию до t10; актуальное — `crates/server/assets/vendor/decisions.json`
> и [отчёт t10](plans/2026-12-20-parity-integration.md).

# Ограничения и границы проекта

Документ фиксирует границы применимости `dshr`, технические риски и внешние зависимости. Он дополняет [PLAN.md](history/PLAN.md): почти каждое ограничение имеет обход или явно принятую цену.

---

## 1. Назначение документа

- Отделить свойства harness от свойств модели.
- Зафиксировать, что проект сознательно не делает.
- Дать критерии, при которых план пересматривается.

---

## 2. Технические ограничения

### 2.1. Модели в проекте нет

`dshr` — harness, а не модель. Без провайдера (DeepSeek API, OpenAI-совместимый endpoint) или локального инференса (llama.cpp/candle/Metal) система не отвечает на запросы.

**Обход:** mock/replay для разработки; для реальной работы — ключ провайдера или локальная модель.

**Следствие для оценок:** качество агента зависит от модели. Слабая модель → больше шагов, хуже tool-calling, выше расход. Это не дефект harness, но влияет на демонстрации и evals.

### 2.2. Провайдеры и ключи

- Реальные вызовы требуют ключей и бюджета; без них тесты идут на кассетах.
- Поддерживаются два режима аутентификации DeepSeek: API-key и account-токен совместимого клиента (`x-dsh-auth-token`). Второй привязан к конкретному продукту и может истечь; для CI и релиза нужен собственный API-key или OpenAI-совместимый шлюз.
- Anthropic/Gemini имеют свои форматы tool-call и reasoning; паритет по ним — постоянная работа (R12).

**Обход:** кассеты, mock-сервер, контрактные тесты на записанных потоках. Ключи читаются из переменных окружения, в кассеты и логи не попадают.

### 2.3. Песочница — самый рискованный участок

- macOS: `sandbox-exec`/Seatbelt работает, но Apple не документирует формат профилей; возможны изменения в новых версиях ОС. **Процедура пересмотра (AB-8):** macOS-CI с `DSHR_REQUIRE_LIVE=1` гоняет набор `seatbelt_*` (запись, read-only, escape, symlink, temp, read-scope); после выхода новой мажорной macOS профиль перепроверяется вручную, а при несовместимости backend становится unavailable и `confine` отказывает fail-closed — молча ослаблять правила нельзя.
- Linux: Landlock требует ABI v3 (Linux 6.2+) для полного набора прав (`REFER`/`TRUNCATE`); на более старых ядрах или без Landlock песочница отказывает fail-closed, а не деградирует молча. Доступность проверяет предикат `landlock_v3_supported` (release ≥ 6.2 и LSM `landlock`), тесты `landlock_v3_requires_linux_6_2_and_the_landlock_lsm` и `partial_or_missing_enforcement_fails_closed`; на Ubuntu 24.04 (kernel 6.8, ABI v4) зелёные `sandbox_denies_truncate_outside_workspace`, `landlock_denies_symlink_escape`, `landlock_read_scope_is_whole_disk`, `sandbox_allows_workspace_write` и `sandbox_blocks_network_syscalls`. На Linux 6.10+ (Landlock ABI v5) помощник запрашивает `IOCTL_DEV`: `ioctl` на устройствах вне разрешённых корней (workspace/temp/`/dev/null`) запрещается, тест `landlock_v5_denies_ioctl_on_device_outside_workspace` (проверено на Linux 7.0.0 VM, Landlock ABI v8); на ядрах ABI v3/v4 (`<6.10`) `ioctl` по-прежнему не опосредуется — принятая граница для старых ядер.
- Windows: изоляция процесса принципиально сложнее; Job Objects не дают файловой изоляции уровня Seatbelt. AppContainer проверен на реальной Windows 11 24H2 (раунды 342–346): запись вне workspace — `Access is denied`, read-only запрещает запись, сеть закрыта (DNS не резолвится), `--network allow` отклоняется fail-closed. **Решение владельца (16.12.2026): сеть только deny.** `--network allow` отклоняется до построения AppContainer (exit 125), общая проверка `ensure_network_supported` компилируется и тестируется на всех ОС (`appcontainer_refuses_network_allow_on_every_host`), Windows-CI гоняет `the_helper_rejects_network_allow`, а `dshr doctor` печатает `network: deny-only; --network allow is rejected`. Пересмотр — только с Windows-хостом для проверки capability `internetClient` и отдельным решением. **Граница PL-2 принята:** замер воспроизводится `scripts/bench-windows-sandbox.ps1 -Files 0|2000`, для реального дерева — `dshr sandbox create`; persistent helper не реализован. Setup — 0.2–0.4 с на пустом workspace, но наследуемый ACL растёт с деревом (~1.2–1.7 мс/файл), поэтому для реальных репозиториев используйте dedicated workspace: `dshr sandbox create <repo>` (git-клон или копия без `target/`/`node_modules/`), затем `cd <path> && dshr serve` — ACL выдаётся только на маленькое дерево, а исходный репозиторий не трогается. Прямой запуск на репозитории с `target/` остаётся медленным (это документированная граница). Релизные архивы везут app-local `vcruntime140.dll`, а локальная сборка всё ещё требует VC++ 2015-2022. Bash на Windows — один живой `cmd` на сессию (helper запускает его с pass-through stdio), поэтому AppContainer не пересобирается на каждый вызов; команды идут через per-call `.cmd`-обёртку, а `start /b` может унаследовать консольные handles и дописать служебную строку в пайп — для фона используйте `jobs` или редирект в файл.
- Гарантировать «ноль побегов» на всех ОС нельзя; можно гарантировать fail-closed и набор тестов.
- **MCP-серверы и Cordis-sidecar (t9).** stdio MCP-серверы, Cordis-sidecar и
  stdio-серверы из ACP по умолчанию запускаются в платформенной песочнице:
  `workspace-write`, `network: allow` на macOS/Linux и `deny` на Windows.
  Политика настраивается в `mcp.servers[].sandbox` и
  `plugins.cordis[].sandbox` (`read-only`/`workspace-write`/`danger-full-access`,
  `network: allow|deny`). `danger-full-access` — явный opt-out с предупреждением;
  при недоступном backend процесс не запускается fail-closed (предупреждение,
  MCP-сервер/плагин пропускается). Cordis-sidecar дополнительно пишет
  `<home>/cordis` (bootstrap, `config-forms`, `settings.json`, `compat/`) и
  `grants.write`; на Windows ему выдаётся read-only на `<home>/runtimes`,
  каталог `node` и пакет плагина, MCP-серверу — на каталог команды (или `PATH`
  для команды без пути) и `cwd`. HTTP MCP — удалённый endpoint без локального
  процесса. **Остаточные границы:** чтение — политика t10 (`protected` по
  умолчанию);
  `network: allow` на Unix не ограничивает сеть; на Windows AppContainer
  deny-only, поэтому network-функции MCP и loopback host-bridge/HTTP-маршруты
  Cordis требуют явного `danger-full-access`. На проверенной Windows 11 24H2 VM
  t17 исправил запуск пользовательского Node 24.21.0 (включая runtime-pack в
  `<home>/runtimes`): helper создаёт приватную пару window station + desktop
  для user32/GDI и добавляет non-inheritable `ALL RESTRICTED APPLICATION
  PACKAGES:(S,RA)` на каталоги-предки (Node `realpath` делает lstat до `C:\`).
  Реальный Cordis `plugin.mjs` с default-политикой стартует при этих ACE
  (маркер `DENIED`, инструмент `cordis__probe__probe`); полный интеграционный
  прогон с автоматическими ACE не завершён из-за нестабильности VM — проверены
  helper-ACE и Cordis с эквивалентными ACE. Batch-шимы (`npx.cmd`, `cmd /c`
  вне workspace) отдельно не проверены: при отказе — явный opt-out
  `danger-full-access`; запись в temp по-прежнему разрешена в
  `workspace-write`. Тесты:
  `mcp_server_runs_in_the_platform_sandbox`,
  `cordis_sidecar_runs_in_the_platform_sandbox`,
  `mcp_danger_full_access_prints_an_explicit_warning`,
  `confined_fails_closed_without_a_backend`,
  `sidecar_sandbox_is_confined_by_default_with_required_roots`,
  `seatbelt_workspace_write_allows_extra_writable_root`; live-отчёт —
  `docs/reports/mcp-cordis-sandbox-2026-12-17.md`.
- **Политика чтения (t10, пересмотр решения 16.12.2026).** `sandbox.read_scope:
  protected` (по умолчанию) запрещает читать встроенный набор секретов:
  `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.azure`, `~/.kube`, `~/.docker`,
  `~/.config/gcloud`, `~/.config/gh`, `~/.netrc`, `~/.git-credentials`,
  `~/.npmrc`, `~/.pgpass`, `~/.local/share/keyrings`, `~/Library/Keychains`,
  `~/Library/Cookies`, `/etc/shadow`, `/etc/gshadow`, `/etc/sudoers`,
  `/etc/ssl/private`, ключи хоста `/etc/ssh/ssh_host_*_key`, а также имена
  `.env`, `.env.local`/`.env.production`/…, `credentials.json|yaml|yml|toml`,
  `secrets.*`, `id_rsa`/`id_dsa`/`id_ecdsa`/`id_ed25519`, `.ssh`, `.aws` и
  подобные в любом читаемом каталоге. `sandbox.deny_read` и
  `sandbox.deny_names` расширяют набор, `sandbox.allow_read` добавляет читаемые
  корни. `sandbox.read_scope: unrestricted` — явный opt-out (на macOS/Linux
  возвращает чтение всего диска; на Windows отключает только дополнительные
  secret deny-ACL, AppContainer по-прежнему читает выданные корни).
  **Как это сделано:** macOS Seatbelt сохраняет `(allow file-read*)`, но
  добавляет явные `deny` для секретных путей и regex по именам; Linux Landlock
  использует allow-list системных корней, кэшей (`~/.cargo/registry`,
  `~/.rustup`, `~/.cache`, `~/.npm`, …), workspace/temp и выданных корней;
  каталог с секретом разбивается на разрешённые поддеревья (файлы — отдельными
  правилами, секреты без правила); Windows AppContainer получает deny-ACL для
  найденных секретов внутри выданных корней. Системные инструменты и кэши
  остаются доступны.
  **Остаточные границы:** на Linux новые файлы, созданные после запуска в
  «разбитом» каталоге (где найден секрет), не получают read-правило и не
  читаются внутри песочницы (запись и чтение хостом работают); тяжёлые каталоги
  `node_modules`, `target`, `.git`, `.venv`, `vendor` и т.п. не сканируются и
  читаются целиком (секрет с запрещённым именем внутри них не блокируется);
  кэши читаются целиком; на Linux `~/.config` не входит в allow-list (нужен
  `sandbox.allow_read`); на Windows `unrestricted` не открывает весь диск;
  на Windows секрет, созданный во время работы helper'а, не hardening'ится
  (набор секретов снимается до запуска; до выхода helper'а новый файл
  наследует ACE workspace — принятая граница A-3, тест
  `acl_secret_created_during_run_is_not_hardened_boundary`), а фиксированный
  ACE `S-1-15-2-2` на предках не снимается; ACL-состояние после kill/краха
  восстанавливается `dshr sandbox repair` (или следующим helper'ом), но
  автоматического watcher'а нет — до repair'а секрет остаётся закрытым
  (hardened), а per-run ACE могут висеть;
  секреты под другими именами и содержимое с недоверенным текстом требуют
  VM/контейнера. `workspace-write` по-прежнему разрешает запись в temp
  (`TMPDIR` не указывайте на home/корень). Тесты:
  `protected_read_policy_denies_common_secret_names_and_home_secrets`,
  `linux_read_rules_exclude_secret_files_and_keep_legitimate_paths`,
  `seatbelt_protected_read_scope_denies_secrets`,
  `seatbelt_protected_read_scope_denies_extra_path_through_symlink`,
  `landlock_protected_read_scope_denies_secrets_and_allows_workspace`,
  `appcontainer_protected_read_scope_denies_workspace_secrets`,
  `config_read_scope_denies_and_allows_secrets`; live-отчёт —
  `docs/reports/read-scope-2026-12-17.md`.

**Обход:** macOS Seatbelt, Linux Landlock + seccomp и Windows AppContainer включены по умолчанию; Windows fail-closed, если AppContainer недоступен. Fallback — контейнер/VM-провайдер. Уровень гарантий документируется по ОС.

### 2.4. Совместимость Cordis: что работает, а что нет

Совместимость с npm/Cordis-плагинами реализована по [ADR-013](adr/013-cordis-compat.md); состояние на 18.12.2026 после compat-hardening (t2–t13) и full-parity-hardening (t2–t18), свободная матрица — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md), полный реестр разрывов и принятых границ — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md), итоговый отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).

- **Host-половина.** Реальный `cordis` + npm-пакеты в sidecar-процессе; runtime pack: `dshr runtime install` (pinned sha256, опциональная Ed25519-подпись, tar.gz/zip) и авто-скачивание Node 24.21.0 в `ensure_node` для macOS/Linux/Windows (`DSHR_NODE` переопределяет бинарь, `DSHR_RUNTIME_AUTO=0` оставляет системный `node`/PATH); hot reload (watcher + `/v1/plugins/reload`); capability-гранты.
- **Установка.** Собственный pnpm-совместимый резолвер `dshr-npm`: registry packument, semver-диапазоны, dist-теги, транзитивные `dependencies` (`peerDependencies` — best-effort), npm-алиасы `alias@npm:target@range`; `workspace:*` в локальном монорепозитории разрешается в соседний пакет, а в опубликованных registry-зависимостях `workspace:`/`link:`/`file:`/`portal:` переписываются в registry с WARN; `file:`/`link:`/`portal:`/локальные `.tgz` и git-спеки (`git+https/ssh/file`, `github:`, `#ref`, `#semver:`, подкаталог) ставит собственный движок, включая транзитивные git-зависимости (commit-кэш `<home>/npm/git`); content-addressed store `<home>/npm/cas`, integrity (sha512/sha1), `dshr-npm-lock.json` с источником и повторным использованием, кэш и `--offline` (lock+store+git-кэш). Legacy `npm` fallback остаётся только для `http(s)://…tgz` и root `workspace:`.
- **Lifecycle и native addons.** Все пути по умолчанию передают `npm_config_ignore_scripts=1`; политика `<home>/cordis/build-policy.json` (`allowBuilds` true/false/undecided), `pending-builds`/`approve-builds`/`--approved-build`/`--allow-lifecycle-scripts`; скрипты выполняются только после явного одобрения. `.node`/N-API по умолчанию заблокированы (`--no-addons`, `ERR_DLOPEN_DISABLED`), opt-in `plugins.cordis[].allow_native_addons: true`/`--allow-native-addons`/`DSHR_ALLOW_NATIVE_ADDONS=1` с предупреждением о риске.
- **Host-`ctx` и сервисы.** `ctx.tool`/`ctx.log`, capability-шина `fs` с confinement и грантами; `ctx.get(...)`: `sessions`/`sessionProjections` (thread-lineage, `turnOutline`, `sessionStats`/`tokenUsage`, live `session-events`), `settings` (слои defaults→base→profile→user, revision, provenance, `replace`/`mutate`/`watch`, legacy `settings.yaml`), `commands`, `skills` (`signal` + `invalidate()`), `agents`, `subagents` (реестр), `pluginManager` (BundleInfo-совместимый `list`/`listBundles`, `approvedBuilds`), `webServer` (exact/prefix/fallback/upgrade, auth по ADR-052), `configForms` (серверный store, relay из кадра, общий lock/revision), `sandboxPolicy`/`spillStore` (эквиваленты), `configEditor` (мутирующий движок профиля: `entries`/`configuration`/`edit`/`editRow`/`insert`/`remove`, `watch`/`revision`, схемы/слои/миграции, revision-fence и lock; документ `<home>/cordis/profile.json` v2), `llm.stream`, `conversation` (read-only), `jobs`, `workspaceRegistry`, `agentPresets`/`agentDefaultModel`/`pluginPackages`, `sessionPersistence`/`sessionQuery` (read-only), `loader`/`profileContext` (заглушки). `credentials`/`approval` — fail-closed, `exec`/`net` — отказ, client-only `attachments`/`inputTriggers`/`directoryPicker`/`connection` явно не поддержаны (причина в `ctx.dshr.unsupportedServices`). Host-пакеты `dsh-tools`/`dsh-llm`/`dsh-error`/`dsh-brand`/`dsh-skill` шимятся; инвентаризация остальных — в [PLUGINS.md](PLUGINS.md).
- **Клиентская половина.** Вендорены 38 официальных ui-пакетов (React 19.3.1): 14 пакетов ядра (`ui-primitives`, `ui-theme`, `ui-slots`, `ui-renderer`, `ui-layout`, `ui-sidebar`, `ui-workspace`, `ui-conversation`, `ui-chat`, `ui-context-menu`, `ui-shortcuts`, `ui-responsive`, `ui-session`, `ui-react`) и все 24 feature-пакета `ui-*` (версия `0.2.3-alpha.4`, provenance в `crates/server/assets/vendor/decisions.json`); контракт `dsh.client.runtime`/`host_modules` версии 1.2 (`/v1/health.client_contract`, checksum, лимит 8 МиБ); shell-context v1; каталог 122 слотов и правила `SlotCore`; owner-renderer, callback-мост ownerProps, store-seats, `hoc`-якоря; conformance n=11. Официальный shell — штатный на `/` и в desktop (t4, 17.12.2026: layout/sidebar/workspace/conversation/chat + панели dshr Settings/Plugins/Market; plugin-кадры и слоты в его SlotCore — t16, 17.12.2026); Leptos — fallback на `/legacy`; `/next` и `/conversation-probe?demo=shell` — alias/probe, оставшиеся 29 reference-пакетов — решения владельца (28 equivalent-in-shell, 1 external-boundary AB-2), builtin-capture реализован (t3, 17.12.2026), автоматический golden-diff — принятая граница.
- **Thread-модель и проекции.** `SessionHeader` несёт `parent_session`/`origin`/`delegation_depth` (fork, subagent, `side`/`rewind`); снимок сервера отдаёт `turn_outline` (preview ≤50/120), редактированный event-log (`seq`/`type`/`at`/`turn_id`/ordinal/preview), `last_seq`, lineage; sidecar отдаёт `thread {parentSession, rootSession, origin, delegationDepth, children}`, `sessions.eventLog`/`events`/`readEvents`/`thread` и `sessionProjections` с произвольным реестром units (`register`/`stateOf`/`readerFor`/`dispose`), persisted cache `<home>/cordis/projection-cache.json` (`checkpoint`/`restore`/`hydrate`, сервис `sessionProjectionCache`), синхронным `onChanged`/`onEventChanged` в момент события. RPC: `session.events`/`thread`/`fork`/`rewind`. Полные промпты/сообщения/tool-results не покидают сервер.
- **Плагин-маркет.** Format-1 индексы по http(s) (http — только с `allow_insecure_market_indexes`) и `git+https`/`git+ssh`/`git+file` (ref/path, кэш 5 минут, очистка окружения и credentials); preview + обязательный `confirm: true`; фильтры category/labels, сортировки (`index`/`relevance`/`published`/`sortKeys`), пагинация, выбор версии и проверка `engines.dsh`; официальные bundles/recommendations (30 записей; перепроверены 18.12.2026 на 0.3.0-rc.1: устанавливается только `@deepseek-ai/dsh-experimental-badge-skill-bundle` → `@deepseek-ai/dsh-skill-badge@0.3.0-rc.1`, остальные помечены `compatible: false` с причиной, `missing` и владельцем `owner`). Официального индекса DeepSeek не существует; по умолчанию подключается публичный DSH.SO-индекс `https://cdn.dsh.so/market/index.json` (сторонний, можно удалить/заменить через `plugins.market_indexes`); отзывы хранятся в `<home>/plugin-reviews.json` и агрегируются с peer-to-peer фидами (`plugins.review_federation`, без центрального сервиса).

| Работает | Не работает или работает иначе |
|---|---|
| Host-половина: реальный `cordis` + npm-пакеты в sidecar; runtime pack и hot reload | Полный набор host-сервисов DSH не воспроизведён: per-agent skill-провайдеры не мостятся, `credentials`/`approval` — fail-closed, `worker_threads`/`cluster`/`process.binding` недоступны; каждая сторона sidecar владеет только строками своего модуля профиля, settings-слой выше profile-слоя, `profile.json` — JSON-эквивалент `cordis.patch.yml` без JS-выражений |
| Установка из npm: собственный pnpm-совместимый резолвер, CAS, lock, npm-алиасы, `workspace:` (локально и rewrite), `file:`/`link:`/`.tgz`, git и транзитивные git-зависимости, `--offline` | Legacy `npm` fallback — только `http(s)://…tgz` и root `workspace:`; git-подмодули не скачиваются; `pnpm-lock.yaml`/pnpm `allowBuilds`-YAML не используются (свои `dshr-npm-lock.json`/`build-policy.json`); `devDependencies` не ставятся; pnpm-менеджер upstream (bundle-патчи/registry-планы/version-exemptions) не портирован (CLI-эквивалент) |
| Lifecycle: `build-policy.json`, `pending-builds`/`approve-builds`, `npm_config_ignore_scripts=1` | `--allow-lifecycle-scripts` — глобальный one-shot; pnpm `allowBuilds`-YAML не используется (JSON-эквивалент) |
| HMR и быстрый цикл правки плагина (watcher + `/v1/plugins/reload`) | Native addons (`.node`, N-API) по умолчанию заблокированы (`--no-addons`); opt-in `allow_native_addons`/`DSHR_ALLOW_NATIVE_ADDONS=1` — с риском привилегий пользователя |
| Host-`ctx`: `ctx.tool`, `ctx.log`, capability-шина `fs`; сервисы settings/sessions/projections/webServer/configForms/sandboxPolicy/spillStore/skills/commands и др. | Полного `@dshr/cordis-compat@1` (сервисы `tools`/`llm`/`settings`/`commands`/… как отдельный пакет) нет; `exec`/`net` выключены; client-only сервисы не предоставляются |
| Клиентская половина: 38 официальных ui-пакетов (14 ядра + 24 feature), React 19.3.1, контракт 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11 | 29 reference-пакетов с решениями владельца (28 equivalent-in-shell, 1 AB-2); официальный React-shell — штатный на `/` и в desktop (t4), plugin-кадры/слоты (t16), chain-элекция, nested children/anchor и builtin-capture (t18) в нём; Leptos — fallback `/legacy`; chain-слот с plugin-кандидатами при отказе всех кандидатов не подставляет stock fallback; автоматического golden-diff нет; JS-реалм каждого iframe изолирован (нет общего React-контекста) |
| Thread/projections: lineage, `turnOutline`, реестр projection units, persisted cache, `session.events`/`thread`/`fork`/`rewind`, синхронный `onChanged`, live `session-events`, read-only persistence/query | Содержимое сессии в sidecar — только редактированные preview/метаданные (полные промпты/сообщения/tool-results намеренно не уходят); sidecar владеет только bounded-представлением журнала |
| Plugin-маркет: format-1 индексы (http(s)+git), preview/confirm, фильтры/сортировки/версии, официальные bundles (честная совместимость), федеративные отзывы | Официального индекса DSH нет; центрального сервиса отзывов нет (только peer-to-peer фиды); из 30 официальных записей совместима одна (остальные — неподдержанные host-сервисы/запись сессий/bundle-patch/нативные runtime; причины, `missing` и владельцы — в каталоге и отчёте t13) |
| Инструменты и команды любого тира в общем реестре | Поведенческий паритет промптов/эвристик — не обещан |

**Следствие:** большинство «инструментальных» плагинов DSH переносится как есть, React-UI-плагины работают через официальные вендоренные пакеты/слоты, host-маршруты и сервисы реализованы в объёме conformance-набора и задокументированных эквивалентов; сложные UI-плагины вне вендоренного ядра и плагины с нативными зависимостями требуют адаптации/явного opt-in.

**Обход:** WASM/sidecar/MCP для того, что не переносится; нативные зависимости — через sidecar с явным `allow_native_addons`; для недоверенного контента — VM/контейнер.

**Цена:** runtime pack (десятки МБ по требованию), дрейф Cordis/Node API, отслеживание CVE движка.

### 2.5. Web/Desktop UI — большой отдельный объём

TUI и headless закрывают большинство сценариев разработчика. Полноценный Web UI (чат, diff, approvals, настройки, реконнект) — сопоставимый по трудозатратам фронтенд-проект; Desktop (Tauri) добавляет упаковку и автообновление.

**Обход:** Web UI — после T1; минимальный набор экранов; без pixel-perfect паритета.

### 2.6. Поведенческий паритет не гарантирован

Промпты, эвристики compaction, формулировки инструментов, порядок секций — продуктовая работа. Промпты DSH не копируются; следовательно, поведение будет отличаться.

**Обход:** собственные evals (набор задач + метрики успеха), итеративная настройка.

### 2.7. DSH быстро меняется

Контрактный reference — 0.2.3-alpha.4 (`da0d984`); матрица PARITY намеренно заморожена на 0.2.2-rc.3 (`39163dd`) ради воспроизводимости сверки; архитектура и API могут меняться. Гнаться за каждым релизом нецелесообразно.

**Обход:** референс фиксируется, маппинг — по возможностям, а не по именам пакетов; обновление референса — раз в квартал.

### 2.8. Проверка UI

API и TUI проверяются автоматически; визуальное качество Web/Desktop-интерфейса требует ручного ревью и обратной связи. Браузерный e2e на headless Chrome/CDP покрывает сценарии, но не оценивает удобство.

### 2.9. Desktop-обновления (Windows/Linux)

Фоновая проверка GitHub Releases только уведомляет; скачивание, установка и
перезапуск — отдельные действия пользователя в трее или Settings, автоматической
замены файлов нет. Полный ассет скачивается заново (без delta), `SHA256SUMS`
обязателен; `SHA256SUMS.sig` проверяется по `SHA256SUMS.pub`, а
`DSHR_UPDATE_PUBLIC_KEY` включает строгий режим с закреплённым ключом.
Неподписанные сборки разрешены решением владельца; без закреплённого ключа
подпись из того же релиза — проверка согласованности, не аутентификация.
**Windows:** helper после выхода приложения запускает per-user NSIS
`dshr-<version>-setup.exe /S` и открывает `%LOCALAPPDATA%\dshr\dshr-desktop.exe`;
ошибка установщика после выхода приложения уже не попадает в статус, а
портативная сборка обновляется через установку в `%LOCALAPPDATA%`, а не замену
старых файлов. **Linux:** системная установка открывает `.deb` через `xdg-open`
(пользователь подтверждает установку в пакетном менеджере), portable-каталог
заменяет `dshr-desktop`/`dshr` рядом с текущим бинарём и требует прав записи;
для `aarch64` desktop-пакета нет, публикуется только `amd64` `.deb` и общий tar.
Ошибки helper после выхода приложения (занятый файл, отказ установщика,
отсутствие обработчика `.deb`) не отражаются в `desktop-update-state.json`;
статус показывает последнее известное состояние, пока приложение не запущено
снова. Проверка — `cargo test --manifest-path crates/desktop/Cargo.toml`, отчёт
`docs/reports/desktop-updater-2026-12-17.md`.

---

## 3. Организационные ограничения

### 3.1. Итеративная поставка

Проект движется этапами M0–M7; каждый этап заканчивается демонстрацией и проверкой критериев выхода. Большие изменения не сливаются без ревью.

### 3.2. Оценки приблизительны

До завершения M1 погрешность ±50 %: неизвестны реальные сложности парсинга SSE, поведения модели, песочницы. После M1 — ±25 %.

### 3.3. Bus factor

Проект ведётся небольшой командой. Снижение риска: ADR, документация, CI, воспроизводимые тесты, отсутствие «магии» в коде.

### 3.4. Ревью и ответственность

- Опасные зоны (sandbox, approvals, секреты, сеть) требуют отдельного ревью.
- Публикация, релизы и юридические решения принимаются владельцем проекта.

---

## 4. Экономика

| Статья | Оценка | Комментарий |
|---|---|---|
| API-токены на разработку | $200–$2000 за M0–M4 | Mock-first снижает до нижней границы |
| API-токены на эксплуатацию | зависит от модели и задач | Обычно основная статья расходов |
| CI | $0–$50/мес | macOS-раннеры дороже; ночные прогоны |
| Время | 4–6 мес до T1 | При 60–75 % загрузки |

Стоимость агентных прогонов может быть значительной (десятки тысяч токенов на задачу). Harness должен показывать расход и лимиты — это часть T1.

---

## 5. Ограничения окружения

- macOS (Apple Silicon) — основная платформа разработки; Linux/Windows проверяются в CI.
- Наличие Docker/Podman для fallback-песочницы не гарантировано.
- headless Chrome может отсутствовать — браузерный e2e (`scripts/web-e2e.py`, `scripts/plugin-smoke.py`) тогда пропускается.
- Локальный инференс (llama.cpp/Metal) возможен, но не гарантирован по производительности и качеству.

---

## 6. Юридические и брендовые ограничения

- DSH распространяется под MIT: идеи, архитектура и совместимые интерфейсы — можно; копирование кода — только с сохранением уведомления. Код DSH в проект не копируется.
- Публичное имя продукта — Dark Harness (с 15.12.2026), репозиторий `dark-harness`. Название «DeepSeek Harness», логотипы и тексты не используются как имя продукта; происхождение проекта описано в [ATTRIBUTION](ATTRIBUTION.md), технические идентификаторы `dshr`/`DSHR_*`/`~/.dshr` сохранены для совместимости.
- Промпты DSH не копируются; используются собственные.
- Лицензия проекта: MIT/Apache-2.0 dual — совместима с зависимостями и удобна для встраивания.

---

## 7. Вне scope

| Направление | Причина | Альтернатива |
|---|---|---|
| Полный аналог DSH в одном релизе | Объём — человеко-месяцы | Поэтапный план и рабочие инкременты |
| Копирование плагинов и промптов DSH | Промпты и UI не копируются; host-плагины запускаются через Cordis-рантайм, а не портируются | Свой ABI + runtime pack, свои промпты |
| Гарантия безопасности на всех ОС | Разные механизмы изоляции | Fail-closed + тесты + документированные гарантии |
| Улучшение модели | Не входит в harness | Выбор модели, промпт, инструменты |
| Все функции DSH одновременно | Расползание scope | Тиры T1 → T2 → T3 |

---

## 8. Предпосылки для продолжения

1. **Тир:** T1 (рекомендуется), T2 или исследовательский прототип.
2. **Доступ к модели:** ключ DeepSeek (или совместимый endpoint) либо mock/replay до M4.
3. **Имя проекта:** Dark Harness (публичное имя); технические идентификаторы `dshr` сохранены для совместимости.
4. **Приоритет поверхности:** TUI, headless, Web.
5. **Ревью опасных зон:** approvals, sandbox, работа с секретами.

---

## 9. Критерии остановки

Проект стоит пересмотреть, если:
- после M2 агент не выполняет типовой сценарий «прочитал → изменил → прогнал тесты» без ручных правок;
- sandbox не удаётся сделать fail-closed на macOS за 10 ИД;
- стоимость эксплуатации (токены) превышает ценность по сравнению с готовым DSH;
- поддержка DSH-совместимости требует больше ресурсов, чем собственная экосистема.

---

## 10. Итог

Проект реализуем. Основные ограничения: (а) объём — месяцы, не дни; (б) внешняя модель и ключи; (в) кросс-платформенная песочница; (г) частичная совместимость плагинной экосистемы: host — да (сервисы и config/thread-модель реализованы эквивалентами t5/t6 с записанными границами, включая мутирующий `configEditor`), client — через 38 официальных вендоренных ui-пакетов (14 ядра + 24 feature), React 19.3.1 и слот-мост; C-full закрыт в объёме local owner-scope parity (контракт 1.2, shell-context, SlotMap/owner-renderer/store-seats, conformance n=11), оставшиеся 29 reference-пакетов — решения владельца (28 equivalent-in-shell, 1 external-boundary AB-2), `/` и desktop — официальный React-shell (t4), Leptos — fallback `/legacy`; pnpm-менеджер и per-agent skills не портированы; plugin market поддерживает format-1 индексы (http(s)+git), preview/подтверждение и официальные bundles с честной совместимостью; npm-установка — собственный резолвер с CAS/lock, npm-алиасами и lifecycle-политикой, native addons — явный opt-in. B8 закрыт native-приёмочным прогоном на Windows Server 2019 x64 (VMware, non-elevated; [отчёт](reports/b8-native-2026-12-19.md)); Windows Authenticode не планируется (SignPath Foundation отклонил заявку 16.12.2026; решение владельца 17.12.2026 — личное использование, без подписи), Apple Developer ID/notarization не планируются (личное использование, ad-hoc). Полный реестр — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md); свободная матрица — [FULL-PARITY-PLAN](history/FULL-PARITY-PLAN.md); итоговый отчёт — [reports/full-parity-final-2026-12-18.md](reports/full-parity-final-2026-12-18.md).

При тире T1 и mock-first разработке первый рабочий результат достигается за 4–6 месяцев итераций; каждый этап даёт самостоятельную ценность.
