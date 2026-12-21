Русский | [English](2026-12-22-gap-requirements.en.md)

# R0. Gap-анализ и требования I1–I4: Settings, магазин плагинов, задержка ответа, TLA-покрытие

- **Дата:** 2026-12-22 (Europe/Moscow).
- **Задача:** `t1` (R0), роль `parity-auditor`, attempt 1
  (`4d7ebe75-4393-42fc-91b6-f6bfaf946ade`).
- **Статус:** спецификация готова; продуктовый код (`crates/`, `scripts/`,
  `formal/`) не менялся. Добавлены только два документа:
  `docs/plans/2026-12-22-gap-requirements.md` и `.en.md`.
- **Эталон:** установленный **DeepSeek Harness 0.3.0-rc.4**, tag
  `dsh-v0.3.0-rc.4`, commit `22a53e17f6b4c38096bfa655da76c46f2f9887b3`
  (подтверждён в `docs/plans/2026-12-20-dsh-parity-requirements.md:10-16`).
- **Разрешение пользователя:** прямое копирование официального UI/пакетов
  DeepSeek Harness 0.3.0-rc.4 разрешено. Лицензия официальных пакетов — **MIT**
  (`A/dsh-client-ui-settings/LICENSE:1-20`: «Copyright (c) 2026 DeepSeek»;
  `package.json` → `"license": "MIT"`, `"version": "0.3.0-rc.4"`). Условия
  attribution — в §7.

Обозначения путей:

- `A` = `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar/dsh/node_modules/@deepseek-ai`
  (установленные пакеты 0.3.0-rc.4). Для аудита `app.asar` распакован
  read-only в `/tmp/dsh-official/`; ссылки ниже — на пути внутри `A`.
- `H` = `crates/server/assets/next/next.js` (React-shell Dark Harness, `/`).
- `R` = `crates/server/src/`; `SET` = `crates/server/src/settings_api.rs`;
  `IDX` = `crates/server/src/plugin_index.rs`;
  `T` = `crates/server/src/turn_api.rs`; `TR` = `crates/server/src/turn_runtime.rs`.
- `LLM` = `crates/llm-deepseek/src/lib.rs`; `AG` = `crates/agent/src/lib.rs`;
  `RETRY` = `crates/llm/src/retry.rs`.
- `LS` = `~/.dshr/sessions/ses_01a294a7-4673-7386-8591-9fcb0849c7fe/session.v1.jsonl`
  (строки 1–92 = seq 1–92); `DL` = `~/.dshr/desktop.log`.
- `FOR` = `docs/formal/AUDIT.md`; `FR` = `docs/formal/README.md`.

## 0. Резюме для реализации

| ID | Тема | Вердикт gap-аудита | Главный разрыв / root cause | Критерии |
|---|---|---|---|---|
| **I1** | Settings как DSH 0.3.0-rc.4 | **FAIL (большой разрыв)** | В `H` нет официальной оболочки Settings: ни одного `settings.section`; вместо неё самодельная плоская панель `General` (только язык en/ru), `Models` (provider+model), `Quality` JSON, `Web search` JSON (`H:864-994`). 5 официальных вкладок, 6 групп General, ~15 строк, Models/Account/Agent presets/Remote connection и 4 страницы конфигурации на Plugins отсутствуют. | §2.11, I1-01…I1-13 |
| **I2** | Магазин плагинов | **ROOT CAUSE НАЙДЕН И ВОСПРОИЗВЕДЁН** | `fetch_index` кэширует **ошибку** на `CACHE_TTL=300s` (`IDX:39,601-622`); UI игнорирует ошибку `/indexes` и всё равно идёт в `/index`, не имея Retry (`H:657-711`). Один временный сбой → 5 минут 502 с latency 0 ms. Дополнительно: `install` возвращает HTTP 200 `{ok:false}`, а UI всё равно пишет «Installed» (`IDX:2238`, `H:758-766`). | §3.5, I2-01…I2-07 |
| **I3** | Долгая задержка/пропуск ответа | **ПОДТВЕРЖДЕНО; окно 5+ мин воспроизведено** | После `tool_result` seq 92 (11:44:34Z) LLM-вызов ушёл в тихий retry-loop: 120 s timeout × (1+5 retry) + backoff ≈ 735 s ≈ 12 мин 15 с; ни SSE-события, ни записи в журнал в это время нет (`LLM:143-235`, `RETRY:32-34`, `T:1201-1229`). `cancel` во время `send().await` не прерывает запрос: в репро отмена сработала через **117.98 s**. Отдельно: ошибка компакции возвращает `Err` без `turn_end` (`AG:485-495`). | §4.5, I3-01…I3-10 |
| **I4** | TLA-покрытие | **FAIL (покрыто 3 протокола из ~12)** | `formal/` содержит только `ApprovalGate`, `ClientAssets`, `CordisSupervisor`; нет моделей turn/LLM/SSE/очереди, `ask_user`, записи Settings, рынка плагинов. Нужны минимум `TurnDelivery`, `MarketInstall`, `SettingsWrite` (+ конфиги, инварианты, liveness, план TLC, контрпримеры). | §5.4, I4-01…I4-06 |

---

## 1. Метод и границы

- Официальные пакеты прочитаны из `app.asar` (390 пакетов `@deepseek-ai`,
  включая все `dsh-client-ui-settings*`, `dsh-client-ui-agent-preset`,
  `dsh-client-remote-connection`, `dsh-client-ui-plugin-market`,
  `dsh-client-ui-plugin-manager`, `dsh-settings`,
  `dsh-api-settings-controller`). Версии пакетов — 0.3.0-rc.4.
- Сравнение ведётся с фактическим кодом `H` и Rust-сервера на момент
  2026-12-21/22, а не с `crates/server/assets/vendor/decisions.json`
  (его reference-блок устарел: 0.2.3-alpha.4).
- Временные стенды запускались только с `--home /tmp/...` и токеном стенда;
  `~/.dshr` не изменялся. Секреты из `~/.dshr/config.yaml` в документ не
  включены.
- TLA-прогон: `./formal/run_tlc.sh` → `all models checked` (2026-12-21,
  повторён 2026-12-21 12:04Z).

---

## 2. I1 — Settings официального DSH 0.3.0-rc.4

### 2.1. Оболочка Settings (официальная)

| Факт | Источник |
|---|---|
| Settings — модальная панель **824 × 800** (ограничена viewport), навигация **212 px**; портал рядом с `#root` | `A/dsh-client-ui-settings-general/README.md:25` |
| < 768 px: панель на весь viewport, навигация — горизонтальная полоса со скроллом, активная секция занимает остаток | `A/dsh-client-ui-settings-general/README.md:27,34` |
| Открытие: кнопка Settings внизу сайдбара; команда Desktop `Mod+,`, Web `Mod+Alt+,`; `Esc` закрывает верхний диалог и возвращает фокус; `Mod+/` открывает справку по шорткатам поверх Settings | `A/dsh-client-ui-settings-general/README.md:32,44` |
| Правая/сервисная часть: индикатор `Disconnected/Reconnecting/Connected`, диалог `Service version changed` (Reload / Not now), `settings.launcher`, `settings.notice`, `settings.onboarding` | `A/dsh-client-ui-settings-general/README.md:32,40-44,116-144` |
| Секции — это слот-список `settings.section` (`kind: list, scope: root`); вкладка рисуется через `settings.section.view`; иконка — отдельный `settings.section.icon` | `A/dsh-client-ui-settings/src/client/contract/slots.ts:77-131`; `A/dsh-client-ui-settings-general/src/client/index.ts:312-325` |
| Строки General — слоты `settings.general.group.<id>.item` (6 групп: `general`, `display`, `interaction`, `notifications`, `data`, `updates`); регистрация `id`, `order`, localized `label` | `A/dsh-client-ui-settings-general/README.md:62-68`; `A/dsh-client-ui-settings-general/src/client/index.ts:150-177` |

### 2.2. Вкладки `settings.section` (полный список в 0.3.0-rc.4)

| # | id | order | Подпись (en) | Когда видна | Функции | Регистрация / API |
|---|---|---|---|---|---|---|
| 1 | `account` | **-10** | Account | Только при сохранённой учётной записи; скрыта до загрузки и после sign-out | Логин/статус, профиль и баланс, Usage/Top up, More account information, вход/отмена/ссылка, выход из меню аккаунта, Desktop onboarding, quota notice | `A/dsh-client-ui-settings-account/src/client/index.ts:336-343`; README `:33-39,45,62-73`; `account/watch` |
| 2 | `general` | **0** | General | Всегда | 6 групп и строки из §2.3; Open configuration file; Current version | `A/dsh-client-ui-settings-general/src/client/index.ts:318-325` |
| 3 | `models` | **10** | Models | Всегда | Провайдеры, API-ключи, модели, retry policy, добавление/удаление провайдеров, onboarding | `A/dsh-client-ui-settings-models/src/client/index.ts:143-153`; README `:30-84` |
| 4 | `agent-presets` | **20** | Agent presets | Всегда (если есть roster) | Ростер пресетов, default, View configuration, Creator, справки | `A/dsh-client-ui-agent-preset/src/client/index.ts:314-321`; README `:30-44` |
| 5 | `remote-connection` | **25** | Remote connection | **Только Web**; Desktop-окно секцию не монтирует | Access address + login link, QR-вход, pairing requests, device management | `A/dsh-client-remote-connection/src/client/index.ts:153-161`; README `:12,25-37,57-91` |

Порядок в навигации — по `order`: `account` (-10) → `general` (0) → `models`
(10) → `agent-presets` (20) → `remote-connection` (25). На Desktop
`remote-connection` отсутствует; при sign-out `account` исчезает.

### 2.3. General: группы, строки, поля, действия

| Группа (order) | Item id (order) | Что в UI (en) | Значения / действия | Источник |
|---|---|---|---|---|
| Preferences (`general`, 10) | `language` (0) | **Language** | Меню из 8 языков: English, 中文, 日本語, Español, Français, Deutsch, Русский, Português (pt/pt-PT); применяется сразу, `<html lang>`, сохраняется как `locale.preference` | `A/dsh-client-locale/src/client/index.ts:622-628`; `A/dsh-client-locale/README.md:12,34`; `src/locales/settings.ts:7-36` |
| | `appearance` (10) | **Appearance** | Light / Dark / System | `A/dsh-client-ui-theme/src/client/index.ts:657-665`; `src/client/locales.ts:36-41` |
| | `font-size` (11) | **Font size** (+ More font settings) | Font size текста/кода/терминала ±; Font size text description «Only affects conversation content»; Font family text/code/terminal (через запятую, пусто = default); `px` | `A/dsh-client-ui-theme/src/client/index.ts:666-680`; `src/client/locales.ts:42-59` |
| Chat experience (`display`, 20) | `permission` (0) | **Default session permission** | Read Only / Workspace Write / Full access; Full access — подтверждение риска (`Enable Full access?`, чекбокс, Cancel/Enable) | `A/dsh-client-ui-permission-presets/src/client/index.ts:169-176`; `src/client/locales.ts:26-36` |
| | `transcript-view` (12) | **Work details**, **When to Collapse Work Details**, **Replies After Collapse** | Work details: Compact/Standard/Detailed/Verbose; Collapse: On completion / On next message; Replies: All replies / Final answer only | `A/dsh-client-ui-chat/src/client/apply.ts:213-230`; `src/client/locale.ts:336-370` |
| | `action-cards` (13) | **Personalized recommendations** | Switch + описание/подробности; «Shows recommendation cards below the answer…»; ошибка сохранения | `A/dsh-client-ui-action-cards/src/client/mount.ts:58-62`; `src/client/locales.ts:7-15` |
| | `developer-tools` (15) | **Show coding view** | Toggle `ui-settings.enabled` (по умолчанию true); «Shows trajectory, code diffs, and all Agent presets»; ошибка сохранения | `A/dsh-client-ui-settings-general/src/client/index.ts:89-100`; README `:51`; `src/client/locales.ts` (`developerTools.*`) |
| | `performance-usage` (30) | **Performance & usage** | Compact / Detailed | `A/dsh-client-ui-chat/src/client/apply.ts:202-211`; `src/client/locale.ts:336-339` |
| | `new-file-preview` (35) | **Enable new file preview** | Toggle `newFilePreview`, default **false**; при on — CodeMirror 6 + Find in file | `A/dsh-client-ui-sidebar-documentpreview/src/client/source/index.ts:33-36`; README `:72-74` |
| Interaction and shortcuts (`interaction`, 30) | `composer-enter` (0) | **Send behavior while busy** | Queue / Steer; Enter и Send button; Cmd/Ctrl+Enter использует другое поведение; подсказка | `A/dsh-client-ui-conversation/src/client/apply.ts:198-203`; `src/client/locales.ts` (`settings.enter.*`) |
| | `link-opening` (10) | **Open chat links in** | In-App Sidebar / Default Browser; вариант sidebar показывается при наличии вкладки `browser` | `A/dsh-client-ui-chat/src/client/apply.ts:175-188`; `src/client/locale.ts:340-343` |
| | `shortcuts` (20) | **Keyboard shortcuts** | Редактор привязок: search, запись комбинации, conflict/reserved/unsupported, Remove, Restore default, Restore all defaults (confirm), modified-count, Retry save | `A/dsh-client-ui-shortcuts/src/client/index.ts:42-45`; `src/client/locales.ts:37-68` |
| Data management (`data`, 50) | `session-log-deepseek` (90) | **Upload session log when using the official model API** | Toggle `enabled`; сохраняется сразу; toast при ошибке; только пока Host отдаёт namespace `session-log-deepseek` | `A/dsh-client-ui-settings-session-log/src/client/index.ts:27-38`; README `:12` |
| | `deepseek-chat-import` (92) | **Import DeepSeek chats** | Кнопка `Import` → диалог: From account / Upload ZIP; `Import into` workspace; one-time note; limit note; progress; результат imported/omitted/skipped; ошибки; импорт из аккаунта требует sign-in | `A/dsh-deepseek-chat-import/src/client/mount.ts:149-154`; `src/client/locales.ts:70-118` |
| Notifications (`notifications`, 40) | — | — | Группа пуста и скрыта, пока плагин не добавит строки | `A/dsh-client-ui-settings-general/README.md:68`; `src/client/GeneralGroup.tsx:23-25` |
| Version and updates (`updates`, 60) | `desktop-update-channel` (100) | **Update channel** | Desktop only (preload channel API): Stable / Development / Nightly (Nightly только при unlocked); подтверждение переключения; spinner; toast | `A/dsh-client-ui-settings-general/src/client/index.ts:130-133`; README `:116` |
| | `current-version` (101) | **Current version** | Текст «Current version: {version}» внизу General (Web/Desktop); в Desktop 5 кликов открывают подтверждение разблокировки Nightly | `A/dsh-client-ui-settings-general/src/client/index.ts:107-110`; README `:49` |
| Действия оболочки | — | **Open configuration file** | Только loopback и если Host сообщил `hasDocument`; `settings/openSettingsDocument`; открывает файл нативным редактором; ошибка показывается | `A/dsh-client-ui-settings-general/README.md:104-106,144` |
| | — | Connection/Service version | Disconnected/Reconnecting/Connected; Service version changed с Reload/Not now | README `:32-38,138-140` |

### 2.4. Models — поля и действия

Источник: `A/dsh-client-ui-settings-models/README.md:30-84`, рег. `src/client/index.ts:143-153`.

- **Список провайдеров**: DeepSeek Account первым (только при наличии
  моделей, строка `Signed in`, без редактора), DeepSeek API вторым,
  третьи провайдеры — в порядке directory. Не настроенный provider без ключа
  в first-run posture показывается открытой setup-карточкой до закрытия.
  Редактируемая строка становится карточкой-редактором под своим именем
  (Provider ID рядом, если отличается), закрывается `Cancel`.
- **API key**: primary-поле `API key`; ввод write-only; `Show secret` /
  `Hide secret`; сохранённый ключ — только masked preview (8 точек, если
  провайдер не дал preview) + `Replace API key`, `Clear API key` (clear
  staged до Apply); `API key missing` (красная точка) / зелёная точка
  configured; `autocomplete="new-password"`; пустой ключ сохраняет
  environment/native auth; Gemini API требует ключ; ошибки формата.
- **Models**: развёрнутая секция `Models`; `Add model`; строка модели
  (folded «ID + display name», клик/`Model options` разворачивает): `id`
  (обязателен, уникален), `name`, `contextWindow`, `maxTokens`,
  **Input types** Text/Image (минимум один; DeepSeek — `inputModalities`,
  pi-ai — `input`), **Reasoning levels** (только pi-ai: switch, строки
  `level` + `API value`, add/delete, запрет пустых/дублей; Gemini — только
  minimal/low/medium/high/xhigh без editable value). Drag-n-drop
  упорядочивает свёрнутые строки; `Customized` / `Restore defaults`.
- **Advanced settings** (свернуто): `baseURL` (placeholder endpoint
  профиля), display name и API protocol для не-каталожного pi-ai route.
  **Retry policy**: inherited (по умолчанию), `Transient errors` /
  `All errors`; `maxRetries`; retryable error codes (чекбоксы из схемы,
  словами, например `Rate limited` = `RATE_LIMIT`; коды вне схемы
  показываются как есть; `Custom error code` + `Add`/Enter, trim, без
  дублей, хотя бы один код); `Backoff`: initial delay, max delay, jitter
  ratio; пустое поле = inherited; невалидные значения блокируют Apply и
  разворачивают fold; `Reset to default` (unset).
- **Add model provider**: `Third-party model provider` (выбор из
  установленного pi-ai каталога) или `Custom model API` (Provider ID,
  display name, API address, протокол OpenAI Chat Completions / OpenAI
  Responses / Anthropic Messages / Gemini API, API key, `Fetch available
  models`). Discovery: запрос `llm/discoverModels`; searchable picker,
  Original model id моноширинный; `Select all`/`Deselect all` только
  видимые; `Update list`; копирование id/name/contextWindow/maxTokens/input
  в draft; удаление строки, только если её несёт user layer; подтверждение
  удаления называет провайдера. `Apply` / `Create provider`: проверка
  полей, красные метки, фокус на первой ошибке; `Cancel` откатывает.
- **DeepSeek API card**: endpoint `https://api.deepseek.com/anthropic`
  (Messages), credentials, retry policy, model catalog.
- **First-run**: версионированный notice (запись
  `ui-settings-general.welcomeNoticeVersion`) и условный DeepSeek
  credential-step (`credentialOnboarding`, default true; в Electron
  preload отключает автоматический шаг).
- **Слоты**: `settings.models.provider-card` (keyed), `settings.models.footer`
  (list), `settings.models.sign-in` (выбор способа входа).

### 2.5. Account

Источник: `A/dsh-client-ui-settings-account/README.md:33-73`,
`src/client/index.ts:336-343`, `languages`.

- Секция **первая**; регистрируется только при `status === 'credential-stored'`
  и праве `account/watch`; при загрузке/выходе скрыта.
- Показывает: аватар (32 px) и имя/маску профиля; карточки профиля и баланса
  (recharge funds + bonus credit отдельными строками; currencies сохраняются);
  ссылки `Usage`, `Top up`, `More account information` (Platform usage root,
  native view на Desktop / новая вкладка в Web); ошибки чтения с `Retry`;
  `Sign in` диалог: браузерная авторизация (Desktop — системный браузер;
  Web — preopened tab с `login_source=web` и theme, либо copy-link),
  ожидание/ошибка/повтор, `Copy sign-in link`, закрытие отменяет попытку;
  истёкшая сессия — один раз toast «Model unavailable. Please sign in…».
- Меню аккаунта в сайдбаре: `Sign out` только при сохранённом credential,
  подтверждение (с предупреждением о запущенных account-token tasks), при
  ошибке меню остаётся для retry; `Feedback` открывает Feishu-форму с
  контекстом (uid/version/device_info).
- Desktop onboarding (`settings/onboarding` шаги Account): welcome → credit
  (recharge) → purpose/process/detail; прогресс хранится в
  `ui-settings-account`; завершение применяет `ui-chat.transcriptView`,
  `ui-chat.performanceUsage`, `ui-settings.enabled`; skip-правила; API-key
  bypass; overlay только Desktop.
- Account notifications/quota: `AccountQuotaNotice`, `AccountNotices`,
  `settings.notice`, `shell.quota-notice`; Top up/Cancel; тосты.

### 2.6. Agent presets

Источник: `A/dsh-client-ui-agent-preset/README.md:30-44,51-58`,
`src/client/index.ts:314-321`.

- Вкладка `Agent presets` (order 20) показывает **built-in** и **custom**
  группы карточек пресетов; текущий default подсвечен, карточка выбирается
  целиком; пустая группа кроме custom скрыта; Creator остаётся видимым.
- Действия: выбрать default (пишется в namespace `agent-preset-registry`;
  синхронизирует blank Session на текущей new-task surface); `View
  configuration` — read-only YAML декларации плагинов пресета (включая
  `!!js` условия), Escape закрывает viewer и возвращает фокус; открыть
  справку/гайды для shipped preset (read-only dialog); `Creator` — запуск
  нового Creator-таска (`cordis` preset), если он есть в roster и есть
  conversation flow.
- При `Show coding view` OFF доступны Standard, Chat, Creator и custom; при
  ON добавляются PTC и Minimal. Отключение сбрасывает сохранённый default
  PTC/Minimal в Standard; существующие сессии не меняются.
- API: `agentPresets/list`, `agentPresets/read`, `agentPresets/composed`;
  Host namespace `agent-preset-registry`; при reselect/refusal — Toast с
  причиной; busy/fixed session не принимает staged выбор.

### 2.7. Remote connection (Web only)

Источник: `A/dsh-client-remote-connection/README.md:12,25-37,57-91,93+`,
`src/client/index.ts:153-161`.

- Вкладка `Remote connection` (order 25); на Desktop не регистрируется
  (окно Desktop её не монтирует). Зависит от `connection`,
  `connection.authentication`, `credentials`, `webServer`, `webApp`.
- Карточки: общая подсказка входа; **Access address**: URL (или tokenized
  login link для trusted loopback), `Copy`; для wildcard/untrusted —
  clean URL; проверка предпосылок адреса, ошибки с retry; **QR login**:
  `Create QR code` / regenerating spinner / countdown / expiry banner /
  cancel; QR ссылка содержит `?login=qr` и credential в fragment, одна
  попытка; предупреждения о credential; **Pairing requests**: список
  заявок (sourceIp, authority), Approve/Deny, полный доступ warning,
  ошибка + Retry; **Device management**: текущее устройство первым, имя,
  статус Online/Waiting for connection/Pairing, last sign-in time, Sign
  out (confirm, toast) и Reload; **Add settings options** —
  `settings.remoteConnection.extensions` (list, order, id), замена панели —
  `settings.remoteConnection.content`.
- APIs: `remoteConnection/pairingRequests`, `remoteConnection/decidePairing`,
  owner `loginUrl()`; cookies/QR exchange; `pollIntervalMs=1000`;
  `ticketLifetimeMs=120000`, `cookieMaxAgeDays=30` (defaults; см.
  README:25-35).

### 2.8. Страницы конфигурации на Plugins (не вкладки Settings)

Официальный **Plugins** page (`dsh-client-ui-plugin-manager` +
`dsh-client-ui-plugin-market`) имеет вкладки Installed/Discover; официальные
страницы конфигурации встроенных плагинов лежат в группе **Built-in plugin
settings** в порядке: `Subagent`, `Web search and fetch`, `Agent loop`,
`Shell` (`A/dsh-client-ui-plugin-manager/README.md:28`). Они регистрируются
в `plugins.item` через `ctx.configForms.whileServed(...)`, а не в
`settings.section`.

| Пакет / страница | Поля / действия (en) | Namespace / регистрация |
|---|---|---|
| `dsh-client-ui-settings-shell` — **Shell** | `Command timeout (ms)` (hint: how long one command may run before terminated); `Output cap per stream (bytes)` (hint: spills to temp file); `Overridden` badge + `Reset to default`; `Save`, `Saving…`, `readOnly`, `unavailable`, `invalidNumber`; пустое поле = reset; запись только по Save; при уходе draft теряется | `shell` (bash/pwsh); `src/client/index.ts:50-58`; README `:12,28`; locales `:13-27` |
| `dsh-client-ui-settings-agent-loop` — **Agent loop** | `Parallel tool calls` (верхняя граница parallel-safe calls на шаг); `Overridden`, `Reset to default`, Save, validation | `agent-loop` (`maxParallel`); `src/client/index.ts:47-55`; README `:12,28`; locales `:12-24` |
| `dsh-client-ui-settings-subagent` — **Subagent** | `Limits`: `Maximum recursion depth` (целое ≥0), `Subagent parallelism limit` (целое ≥1) + info-поповеры; `Model selection`: `Default Subagent model` (`Same as parent agent`), `Allow agents to choose models for Subagents` toggle, `Models agents may choose` (multi-select), `Saved but currently unavailable`, `Loading models…`, Retry, conflict; один `Save` пишет оба namespace; независимые отказы; `Overridden`/`Reset` | `subagent`, `subagent-model-selection`; `src/client/index.ts:85-93`; README `:12,28-35`; locales `:26-65` |
| `dsh-client-ui-settings-web-search` — **Web search and fetch** | `Web search provider` и `Web fetch provider` menus (Automatic, DeepSeek Search API, DeepSeek server-side search, Direct fetch, DeepSeek Fetch API, plugin providers, `(not loaded)`); description под меню; guide link; `Results per search` 1–50 (default 10); `Maximum searches per request` (positive int, default 5); `Billing`: Automatic / Signed-in DeepSeek account / DeepSeek API key (+ hints); legacy `API key` и `Base URL` для `web-search-deepseek`; `Overridden`/`Reset to default`; Save; providers Retry | `web`, `web-search-deepseek`, `web-deepseek-api`; `src/client/index.ts:72-79`; README `:12,28-39`; locales `:21-65` |
| `dsh-client-ui-settings-session-log` — строка в General→Data | `Upload session log when using the official model API` toggle (см. §2.3) | `session-log-deepseek`; `src/client/index.ts:27-38` |

### 2.9. Текущее состояние Dark Harness: что реально есть

| Факт | Строки |
|---|---|
| React-shell загружает 14 официальных UI-пакетов: slots, renderer, theme, shortcuts, responsive, session, layout, context-menu, sidebar, workspace, conversation, chat, input-trigger, commands. **Нет** `ui-settings`, `ui-settings-general`, `ui-settings-models`, `ui-settings-account`, `ui-agent-preset`, `remote-connection`, `ui-plugin-manager`, `ui-plugin-market` | `H:4188-4206` |
| `OfficialPanels` рисует самодельную плоскую панель; toolbar `Settings` / `Plugins` / `Market` (`H:835-862`); `settings` = `#dshr-settings-panel` | `H:328-330,384-441,864-994` |
| `loadSettings` дергает 4 эндпоинта: `GET /v1/config/ui`, `/v1/config/model`, `/v1/config/quality`, `/v1/config/search` | `H:483-518` |
| **General**: только `<select id=dshr-settings-language>` со значениями `en`, `ru`; `saveLanguage` → `POST /v1/config/ui`; в UI даже не показаны `credential_onboarding`, `default_preset`, `enter_to_send`, хотя сервер их принимает | `H:876-906,520-559`; `SET:410-530` |
| **Models**: строка `Active: provider / model`, `<select id=dshr-settings-provider>` из `model.routes` (6 статических маршрутов), `<input id=dshr-settings-model>`, кнопка `Save model` → `POST /v1/config/model` `{provider, model}` | `H:907-969,561-592`; `SET:19-26,190-309` |
| **Quality**: `<pre id=dshr-settings-quality>` с `JSON.stringify(settings.quality)`; это не вкладка официального DSH, а самодельный раздел | `H:970-981`; `SET:562-828` |
| **Web search**: `<pre id=dshr-settings-search>` с JSON; официальной страницы Web search and fetch нет | `H:982-993`; `SET:313-408` |
| **Plugins**: плоский список installed plugins с toggle Enable/Disable (`#dshr-plugins-panel`); нет Installed/Discover, Official group, страниц конфигурации | `H:995-1079` |
| **Market**: самодельная вкладка `#dshr-market-panel` (search, select index, preview, confirm install) | `H:1080-1240,657-775` |
| `configForms` в shell — заглушки: `get("ui-chat")` → `chatConfigState`, `get("ui-theme")` → `themeConfigState` с пустыми `values:{}` и `mutate/set/unset → Promise.resolve(true)`; остальные namespace → `emptyConfigState`; `developerTools.enabled` — `nextObservable(true)` | `H:4275-4295` |
| `/v1/config-forms/{entry}` существует только для plugin-host фреймов: читает/пишет `{value,revision}` JSON-файл per entry (`cordis/config-forms/<entry>.json`) | `R/config_forms.rs:16-23,117-...`; `R/lib.rs:674-678`; `H:5795-5830` |
| Официальные `settings.describe/update/replace/mutate`, `credentials.describe/set/unset`, `models.catalog`, `settings/openSettingsDocument` в `H` не реализованы (нет `remote.settings`, `remote.credentials`, `remote.models`) | `A/dsh-api-settings-controller/README.md`; grep `H` |
| Уже есть, но не подключены к панели: `/v1/config/providers`, `/v1/config/providers/{id}/check`, `/events`, `/discover`, `/welcome`, `HEAD/PUT/DELETE /v1/config/providers/{id}`, `/v1/credentials/describe`, `/v1/credentials/{reference}` | `R/lib.rs:564-592` |
| Языки панели: собственные `PANEL_MESSAGES` только `en`/`ru` (`H:1776-1870`); официальные 8 локалей не загружены | `H:1328-1370,1776-1870` |

### 2.10. Матрица разрывов I1 (официально → сейчас)

| Область | Официально 0.3.0-rc.4 | Сейчас в Dark Harness | Разрыв / требование |
|---|---|---|---|
| Оболочка Settings | Модалка 824×800, 212 px nav, 5 `settings.section`, mobile strip <768, Esc/Mod+,/sidebar | Самодельная панель без навигации; toolbar `H:835-862` | **P0.** Вендорить/подключить `ui-settings` + `ui-settings-general`; зарегистрировать shell-слоты; привести геометрию/клавиатуру |
| General / Preferences | Language (8 языков), Appearance (3), Font size + fonts | Только Language en/ru (`H:876-906`) | **P0.** Все 3 строки + 8 локалей + реальные `configForms` |
| General / Chat experience | permission, transcript-view (3 подопции), action-cards, developer-tools, performance-usage, new-file-preview | нет ни одной | **P0.** Весь список; `ui-settings.enabled` связать с `Show coding view`; `newFilePreview` default false |
| General / Interaction | composer-enter, link-opening, shortcuts | нет | **P0.** Включая редактор привязок и Restore defaults |
| General / Data | session-log toggle, Import DeepSeek chats | нет | **P0.** toggle; import-диалог; namespace availability как в эталоне |
| General / Notifications | пусто, пока плагин не добавит | нет | **P0.** Reserved slot; пустой и скрытый |
| General / Updates | Update channel (desktop), Current version, Nightly unlock, Open configuration file | нет | **P0** для Web: Current version + Open config file (loopback); **P0** Desktop: channel + unlock |
| Models | Полный редактор (см. §2.4) | provider select (6 маршрутов) + model input + Save (`H:907-969`) | **P0.** Вендорить `ui-settings-models` и подключить к credentials/providers API; сохранить существующие `provider/model` правки как совместимый путь |
| Account | Вкладка, профиль, баланс, вход/выход, onboarding, quota | нет | **P0.** Нужен account Remote/Host (`account/watch` и операции) + вендоринг; при отсутствии сервиса секция обязана быть скрыта, как в эталоне |
| Agent presets | Ростер, default, View config, guides, Creator | нет (в Rust есть только внутренние `TurnPreset` coding/plan/question/orchestration) | **P0.** Нужны `agentPresets/list/read/composed` + namespace `agent-preset-registry`; связать с существующими пресетами |
| Remote connection | Web-only: access link, QR, pairing, devices | нет | **P0** для Web-сборки; на Desktop не показывать. Нужны `remoteConnection/*` Host API |
| Plugins config pages | Shell, Agent loop, Subagent, Web search and fetch; порядок Subagent→Web search→Agent loop→Shell | нет; Plugins — плоский список | **P0.** Вендорить `ui-settings-shell`, `-agent-loop`, `-subagent`, `-web-search`; подключить к `configForms`/`plugins.item`; страницы должны появляться только при served namespace |
| i18n | 8 языков (`en, zh, ja, es, fr, de, ru, pt`), live switch | 2 языка (`en, ru`), собственные строки | **P0.** Словари официальных пакетов + переключение без reload; `<html lang>` |
| Данные/API | `settings.describe/update/replace/mutate`, `credentials.describe/set/unset`, `models.catalog`, `settings/openSettingsDocument`; `configForms.get(ns)` → `{value,base,user,revision,writable}` с revision fence и общим mirror; `settings/document-updated` | `/v1/config/*` + заглушки `configForms` (`H:4277-4289`); нет единого mirror; `POST /v1/config/model|search` без revision fence (`SET:235-309,366-408`) | **P0.** Реализовать единый settings-слой/Remote-адаптер с revision fence, 409 conflict, redaction; UI не должен писать в обход |
| Кастомные разделы | В официальном Settings нет `Quality`/`Web search JSON` | `H:970-993` — JSON `<pre>` | **P0.** Убрать JSON-заглушки из официальных вкладок; `Quality` (DSH-специфичный) перенести в отдельную DSH-страницу/раздел вне `settings.section`; Web search — официальная страница на Plugins |
| Лицензии | MIT, Copyright (c) 2026 DeepSeek | официальные пакеты в vendored-слое не отражены в этом объёме | **P0.** Attribution по §7 |

### 2.11. Критерии приёмки I1

Все проверки — на временном home (`--home /tmp/...`), без изменения `~/.dshr`.
Формулировки проверяемы через DOM/e2e и HTTP; «официальные» подписи — из
`locale/en.json`/`locales.ts` пакетов 0.3.0-rc.4.

| ID | Критерий | Как проверить |
|---|---|---|
| **I1-01** | Settings открывается из сайдбара и командой; модалка 824×800 (≤viewport), nav 212 px; <768 px — fullscreen + горизонтальный strip; `Esc` закрывает, фокус возвращается на триггер; `Mod+/` не ломает | e2e/Playwright: открыть/закрыть, измерить rect, проверить `aria`/фокус; скриншот-сравнение |
| **I1-02** | Навигация содержит ровно официальные 5 секций в порядке `account`(-10), `general`(0), `models`(10), `agent-presets`(20), `remote-connection`(25); `account` скрыт без credential и появляется первой после sign-in; `remote-connection` отсутствует в Desktop-окне | DOM-запрос к nav (visible names), сценарии signed-out/in, Desktop и Web |
| **I1-03** | Присутствуют все строки §2.3 с официальными значениями/подписями: `language`, `appearance`, `font-size`, `permission`, `transcript-view`, `action-cards`, `developer-tools`, `performance-usage`, `new-file-preview`, `composer-enter`, `link-opening`, `shortcuts`, `session-log-deepseek`, `deepseek-chat-import`, `desktop-update-channel`, `current-version` (условия видимости — как в эталоне) | e2e: для каждого id — найти контрол по accessible name; изменить значение; закрыть/открыть Settings; reload; значение сохранилось и пришло из Host snapshot |
| **I1-04** | Language предлагает 8 языков; переключение сразу меняет подписи (включая открытую панель), `<html lang>`, сохраняется после reload; отсутствующий перевод падает в en | e2e: прогнать 8 значений, проверить `document.documentElement.lang` и 2–3 подписи; reload |
| **I1-05** | Models: порядок провайдеров (Account, DeepSeek API, third-party); полный ключ никогда не попадает в DOM/лог/ответ (только masked preview); Show/Hide, Replace, Clear (staged), Apply/Cancel, ошибки полей; Add provider (обе вкладки), model rows (id/name/contextWindow/maxTokens/Text/Image/reasoning levels), drag-order, Delete с confirm, Restore defaults; Retry policy (inherited/transient/all, max retries, codes, Backoff) сохраняется через settings mutate и переживает reload; `Fetch available models` работает на fixture endpoint | e2e + HTTP-лог: проверить, что в теле/логах нет полного ключа; скриншоты/селекторы; регресс `GET /v1/config/model` сохраняет старую семантику |
| **I1-06** | Account: при отсутствии account-сервиса секция не регистрируется; при наличии — после входа первой, аватар/имя/баланс/recharge bonus/Usage/Top up/More info; sign-in диалог (copy-link, cancel, retry); sign out с confirm из меню; после sign-out секция исчезает | e2e с mock account Remote (или реальный loopback sign-in, если доступен): состояния signed-out/loading/signed-in/error; проверить отсутствие секции без capability |
| **I1-07** | Agent presets: built-in/custom группы, default badge, смена default пишет `agent-preset-registry` и меняет blank-session picker; `View configuration` открывает read-only YAML, Esc закрывает и возвращает фокус; Creator запускает `cordis` task; при `Show coding view` OFF PTC/Minimal скрыты и сброшены | e2e: клики по карточкам, проверка YAML-диалога, проверка настроек Host; переключение developer-tools |
| **I1-08** | Remote connection (только Web): Access address + Copy; Create QR → QR/Countdown/Expiry/Cancel; pairing request Approve/Deny; devices list + Sign out/Reload; Desktop-окно секцию не показывает | e2e с mock `remoteConnection/*`: сценарии QR create/cancel/expire, approve/deny, sign-out; проверить отсутствие в Desktop |
| **I1-09** | Plugins page: вкладки Installed/Discover; Built-in plugin settings в порядке Subagent, Web search and fetch, Agent loop, Shell; каждая страница показывает свои поля/значения/Override/Save/Reset из §2.8; страница скрыта, если namespace не served; Session-log toggle — в General→Data | e2e: открыть каждую страницу, изменить значение, Save, reload, проверить Host config; negative: не serving namespace → нет страницы |
| **I1-10** | В Settings нет `<pre>` с Quality/Web-search JSON и нет подмены official tabs; `Quality` (если нужен DSH) доступен отдельно и не занимает `settings.section`; `Web search and fetch` — официальная страница Plugins; Brave/legacy config при необходимости доступен через неё/отдельную DSH страницу | grep/DOM: в `#dshr-settings-panel` нет `JSON.stringify`; навигация — 5 официальных id; e2e страницы Web search |
| **I1-11** | `configForms.get(ns)` отдаёт реальный snapshot `{value, base, user, revision, writable}`; чтение/запись идут через единый Host document; устаревший `expected_revision` → 409/`settings/conflict`, черновик не теряется; после `settings/document-updated`/reconnect UI синхронизируется; `writable=false` блокирует запись | contract-тесты HTTP + e2e: два клиента/вкладки, одновременная запись, конфликт; перезагрузка; read-only home |
| **I1-12** | i18n: все официальные строки из 8 локалей доступны (включая ru); язык, выбранный в Settings, применяется к официальным пакетам и к DSH-страницам без reload; ошибок «сырых ключей» нет | e2e-скан текста на `settings.*`/`common.*` ключи; матрица 8 языков; smoke ru |
| **I1-13** | Attribution: скопированные официальные файлы несут MIT-заголовок/ссылку на оригинал; в `THIRD_PARTY_NOTICES.md/.en.md` (и/или vendored registry) записаны `@deepseek-ai/<pkg>@0.3.0-rc.4`, repo `deepseek-ai/deepseek-harness`, commit/tag, путь, лицензия MIT; указано, что файлы изменены (если да) | проверкаNotice-файла и diff; лицензии пакетов `LICENSE:1-20`; сборка не удаляет notices |

---

## 3. I2 — Магазин плагинов: анализ 502

### 3.1. Наблюдение из `~/.dshr/desktop.log`

```
433: {"timestamp":"2026-12-21T11:12:42.083982Z","level":"ERROR","fields":{"message":"response failed","classification":"Status code: 502 Bad Gateway","latency":"0 ms"},"target":"tower_http::trace::on_failure"}
434: {"timestamp":"2026-12-21T11:12:51.724964Z", ... "502 Bad Gateway","latency":"0 ms"}
435: {"timestamp":"2026-12-21T11:12:53.906317Z", ... "502 Bad Gateway","latency":"0 ms"}
```

Три 502 за 11.8 с, все с latency **0 ms**. Сервер этого запуска — на порту
57448 (`DL:395-432`, старт `1797851184`); следующий запуск — 11:41:23
порт 54320 (`DL:436-473`). В логе нет пути запроса и причины ошибки —
`tower_http::trace::on_failure` пишет только classification/latency.

### 3.2. Затронутые маршруты и UI

| Маршрут | Поведение | Код |
|---|---|---|
| `GET /v1/plugins/market/indexes` | Всегда HTTP 200; для каждого source делает `fetch_index(url,false)` и кладёт `{url,error,code,message,…}` в элемент массива. Именно этот вызов первым «отравляет» кэш при сбое; в desktop.log он не является 502 | `IDX:1664-1741`; маршрут `R/lib.rs:596-599` |
| `GET /v1/plugins/market/index?url=…` | `fetch_index` Err → `502` `{"error":…}` (сырой текст, без `code/message_key`) | `IDX:1816-1849`; `R/lib.rs:599-601` |
| `POST /v1/plugins/market/preview` | `listed_market_target` → `fetch_index` Err → `502` | `IDX:2077-2103,2132-2141`; `R/lib.rs:601-605` |
| `POST /v1/plugins/market/install` | то же; до проверки `confirm`/совместимости | `IDX:2187-2216`; `R/lib.rs:605-608` |

UI (React-shell):
- `loadMarket(query,url)` (`H:657-711`): `GET /indexes` → выбирает первый
  `index.url && !index.error`; если таких нет — **всё равно** берёт
  `indexes[0].url` (`H:665-670`) и делает `GET /index?url=…`; любой не-2xx
  попадает в общий `market.error` (`H:703-710`); кнопки Retry/обновления
  индекса нет, `refresh` не передаётся.
- `openPanel("market")` (`H:777-782`) вызывает `loadMarket`; поле выбора
  индекса — `<select>` (`H:1090-1100`); preview/confirm — `H:713-775`.
- `confirmInstall` (`H:743-775`) после `POST /install` **не смотрит на
  `result.ok`**, сразу ставит `notice: "Installed …"` и `loadMarket`.
- `desktop.log` не содержит пути и текста ошибки; диагностировать по нему,
  какой из маршрутов вернул 502, невозможно.

### 3.3. Root cause (подтверждён)

1. **Negative caching.** `fetch_index(url, refresh)` при `refresh=false`
   смотрит `cache().get(url)` с TTL `CACHE_TTL = 300 s` (`IDX:39`), но
   кладёт в кэш **и `Err`** (`IDX:613-622`; `CacheEntry.result: Result<Value,String>`).
   Любой сбой первого fetch (сеть/DNS/TLS/20-секундный таймаут/5xx CDN)
   превращается в 5-минутный «мгновенный 502» на всех
   `/index|/preview|/install`, без повторного обращения к источнику.
   `refresh=true` умеет обходить кэш (`IDX:601-612`), но UI его не передаёт.
2. **UI выбирает заведомо сбойный индекс.** При непустом массиве ошибок
   `loadMarket` берёт `indexes[0].url` и снова идёт в `/index`; ошибка
   `/indexes` (200 с `error` в элементе) не показывается как причина и не
   имеет Retry. Пользователь видит общую ошибку, а не «индекс недоступен,
   повторить».
3. **Усугубляющие факторы.** Дефолтный индекс `https://cdn.dsh.so/market/index.json`
   — 13.7 MiB (`curl` 2026-12-21 12:03Z: HTTP 200, `content-length:
   13721034`), таймаут HTTP-клиента 20 s (`IDX:315-327`), `Accept:
   application/json`, `redirect: none`; транзиентный сбой легко попадает в
   п.1. `list_indexes` делает fetch последовательно по всем source без
   параллельности/кэша ошибок-с-коротким-TTL.
4. **Ложный успех установки.** `install_from_index` возвращает
   `Ok(Json({"ok": output.status.success(), "output": …}))` даже при
   ненулевом exit npm (`IDX:2229-2255`, особенно `:2238`); `confirmInstall`
   игнорирует `ok` (`H:758-766`) и показывает «Installed», после чего
   `loadMarket` может снова получить 502. Это отдельный дефект I2.
5. **Наблюдаемость.** 502-ответы не логируют маршрут/URL/причину; в
   `desktop.log:433-435` нет ни пути, ни текста `error`. Невозможно отличить
   сетевой сбой от таймаута/5xx без воспроизведения.

Что именно сломалось в первом запросе в 11:12 — **не восстановить из лога**
(там нет причины). Проверено: сейчас cdn.dsh.so отвечает 200/13.7 MiB;
механизм 0 ms/5 мин воспроизводится на локальном upstream, независимо от
конкретной причины первого сбоя. Гипотезы первого сбоя: транзиентная
сеть/DNS/TLS, таймаут 20 s на 13.7 MiB, 5xx/CDN. Все они дают один и тот же
симптом через negative cache.

### 3.4. Воспроизведение на временном home (без `~/.dshr`)

Стенд: `target/debug/dshr` (сборка 2026-12-21 14:19), `--home /tmp/dshr-gap-market-14670 --safe-mode --port 18090 --token gap-token`; локальный
Python-сервер `127.0.0.1:18091` отвечает `502 {"error":"synthetic upstream
502"}` на `GET /index.json`. `config.yaml` временного home:
`plugins.market_indexes: [http://127.0.0.1:18091/index.json]`,
`allow_insecure_market_indexes: true`.

Результат (2026-12-21 12:03:44Z):

| Запрос | HTTP | curl time | Что произошло |
|---|---:|---:|---|
| `GET /v1/plugins/market/indexes` | 200 | 5.0 ms | один поход в upstream; элемент `error: "...answered HTTP 502"`; ошибка закэширована |
| `GET /v1/plugins/market/index?url=…` (1-й) | 502 | 2.6 ms | из кэша, upstream не тронут |
| `GET /v1/plugins/market/index?url=…` (2-й) | 502 | 1.3 ms | из кэша |
| `POST /v1/plugins/market/preview` | 502 | 3.4 ms | из кэша, до валидации тела |
| **Итого upstream hits** | | | **1** (`GET /index.json`) |

Серверный лог стенда (тот же формат, что `desktop.log`):

```
... 12:03:44.779Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"1 ms"
... 12:03:44.788Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"0 ms"
... 12:03:44.798Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"2 ms"
```

Это дословно повторяет картину `desktop.log:433-435` (три 502, latency 0 ms,
без новых upstream-запросов). Стенд остановлен после снятия логов; временный
home остался только в `/tmp`.

### 3.5. Критерии приёмки I2

Все — на временном home с локальным fixture-индексом; сеть наружу не нужна
(кроме отдельного smoke default-индекса).

| ID | Критерий | Как проверить |
|---|---|---|
| **I2-01** | **Ошибка индекса не залипает на 300 s.** После сбоя fetch и восстановления upstream (fixture: 1-й ответ 502, 2-й — 200 с валидным index.json) следующий `GET /index` (или `retry` из UI) получает 200 и список плагинов; время до восстановления ≤ 2 s от Retry. Допустимые реализации: не кэшировать `Err`; bounded negative TTL (≤ 1–2 s) + `refresh=true`; single-flight с forced retry. Тест: mock upstream считает hits; после восстановления hits увеличивается | HTTP-тест + unit на `fetch_index` (Err не переиспользуется дольше TTL); e2e UI Retry |
| **I2-02** | **UI показывает причину и Retry.** При `GET /index`/`/indexes` ошибке панель Market/Discover показывает локализованное сообщение с URL (redacted) и причиной, кнопку `Retry`; клик делает новый upstream-запрос; при успехе — список; никакого бесконечного «loading» и «0 plugins» без объяснения. Если `/indexes` вернул только error-элементы, UI не делает вид, что индекс валиден | e2e: fixture 502 → сообщение + Retry; upstream переключить на 200 → Retry → карточки плагинов; скриншот/текст |
| **I2-03** | **Список/поиск/выбор индекса работают.** Валидный format-1 fixture index (несколько плагинов, версии, категории/метки/сортировка) отдаётся `/index`: `total`, `plugins`, `nextOffset`, `metadata`; UI показывает карточки и поиск/фильтры (или официальный Discover); переключение между двумя indexes сохраняется | e2e + HTTP contract `IDX:1816-1980` |
| **I2-04** | **Preview + confirm install.** `POST /preview` возвращает точный target: `name`, `version`, `spec`, `npm_spec`, `source`, `compatibility`, `requires_confirmation:true`, `lifecycle_scripts.blocked_by_default:true`; `POST /install` без `confirm:true` → 400; несовместимый `engines.dsh` → 400; `official_block_reason` → 400; чужой/неизвестный index URL → 404/400; plain-http без opt-in → 400. После `confirm:true` с фикстурой (локальный npm-пакет или `git+file://`) установка реально создаёт запись/бандл в профиле, плагин виден в `/v1/plugins/installed`/`status` и загружается; повторная установка не ломает профиль | e2e с локальным npm/git fixture; проверить файлы профиля + `/v1/plugins/installed`; handshake |
| **I2-05** | **Ошибка установки не маскируется.** Если установочная команда завершилась nonzero/ошибкой/timeout, сервер возвращает не-2xx (или `{ok:false, output, code}`), UI показывает сообщение/вывод и **не** пишет «Installed»; состояние индекса/список остаются согласованными. `install` timeout 180 s → 504 с локализованным сообщением; процесс установки не остаётся висеть после таймаута | fixture npm exits 1 → HTTP/UI проверка; e2e/unit на `confirmInstall`; проверка отсутствия «Installed» |
| **I2-06** | **observability.** Каждый 502/504 рынка логируется с маршрутом, redacted URL, причиной, `cache hit/miss`, длительностью и upstream-attempt; три подряд ошибки не выглядят как 0 ms без попытки. `desktop.log` стенда содержит запись с `cache=hit` для 2-й/3-й ошибки и `cache=miss` для первой | grep логов e2e; unit на формат лога |
| **I2-07** | **Таймаут/сеть не превращаются в 5-минутную блокировку.** Медленный (>20 s) или недоступный index даёт понятную ошибку `timeout`/`could not fetch` с Retry; после восстановления сети Retry сразу успешен. Smoke на чистом home с default `https://cdn.dsh.so/market/index.json`: либо список загружается, либо показывается ошибка+Retry (не «вечный» 502). | slow fixture (sleep 21s) + Retry; ручной smoke 13.7 MiB; фиксировать время |

---

## 4. I3 — Задержка ответа и пропуск assistant_message

### 4.1. Наблюдение по сессии `ses_01a294a7-4673-7386-8591-9fcb0849c7fe`

- Второй turn: `turn_start` seq 34, `2026-12-21T11:41:59.369667Z`
  (`LS:34`), `user_message` seq 35, тот же timestamp.
- До seq 92 — 34 `assistant_message`, tool_use/tool_result; замеренные
  `latency_ms` всех assistant_message: 1–5.8 s (максимум 5773 ms).
- `assistant_message` seq 91, `11:44:33.014523Z` (tool_use `bash`);
  `tool_result` seq 92, `2026-12-21T11:44:34.267759Z` (`LS:91-92`).
- После seq 92 в файле **нет** `assistant_message`, `assistant_attempt` или
  `turn_end`; размер 358136 байт, mtime `11:44:34.267888Z`; `summary.json`:
  `events:92, last_seq:92, turns:2, failed:false` — последний turn не
  завершён. Файл не менялся и в 12:00Z (наблюдение «>5 минут»).
- `DL:436-473`: сервер запущен в 11:41:23Z на порту 54320; последних
  записей об ошибке/остановке нет. На 12:02Z процесс на 54320 не слушает
  (`lsof`/`ps`), т.е. приложение/сервер был закрыт до исчерпания retry;
  поэтому в журнале нет и терминальной ошибки.
- `desktop.log` не логирует LLM-запросы/ретраи, поэтому причина сбоя
  upstream не видна; по коду — это окно `send_with_retry`.
- Официальный `ui-chat` умеет закрывать прерванный turn при рестарте процесса:
  `message.failure.interrupted` — «The DSH process exited before this turn
  finished … the turn was closed when DSH restarted. Unfinished tool calls
  have unknown outcomes.» (`A/dsh-client-ui-chat/src/client/locale.ts:429-431`).
  В Rust-сервере поиск `interrupted`/`process exited before this turn` по
  `crates/server/src`, `crates/agent/src`, `crates/session*/src` ничего не
  находит: незавершённый turn после restart остаётся без terminal-записи
  (`summary.failed=false`, `last_seq=92` в наблюдаемой сессии).

### 4.2. Код: почему можно молчать >5 минут

1. `DeepSeekProvider::new` создаёт `reqwest::Client` с
   `.timeout(Duration::from_secs(120))` (`LLM:143-147`). Это **total**
   timeout запроса, включая чтение тела (reqwest 0.12 `TotalTimeoutBody
   body::response`), а не idle timeout.
2. `stream()` вызывает `send_with_retry(&url,&body,&cancel).await?`
   (`LLM:265-277`), затем читает `bytes_stream()` (`LLM:280-313`).
3. `send_with_retry` (`LLM:193-235`):
   - `authorize(...).send().await` — **без `tokio::select!` с `cancel`**;
   - `Ok(response)` не-success → retry, если `plan.should_retry(code)` и
     `plan.has_attempts_left(attempt)`; delay = `plan.delay(attempt,
     retry_after)`;
   - `Err(err)` → retry по `failure_code` (`is_timeout → TIMEOUT`, иначе
     `TRANSPORT`), с тем же delay; при исчерпании → `LlmError::Transport`;
   - `sleep_or_cancel` **уважает** cancel только между попытками
     (`LLM:336-341`).
4. `RetryPlan::default`: `max_retries: 5` (= 6 попыток), initial delay
   500 ms, exponential ×2, max delay 10 s, jitter 10%, retryable codes:
   `EMPTY_RESPONSE, RATE_LIMIT, SERVER, TIMEOUT, TRANSPORT`
   (`RETRY:24-34,125-133,189-195`).
   **Худшее молчание до первой ошибки:** 6 × 120 s + (0.5+1+2+4+8) s
   (±10%) ≈ **735 s ≈ 12 мин 15 с**. После 5 минут ты всё ещё внутри
   3-й попытки; ни одного события в UI/журнале за это время нет.
5. `Agent::run_turn_impl`: после `append_batch(step_events)` с
   `tool_result` цикл идёт на следующий шаг; `maybe_compact` (обычно no-op,
   `AG:485-495`; `crates/compaction/src/lib.rs:89-93`: 2 turns ≤ keep_last
   2 → false), затем `provider.stream(request,cancel).await` (`AG:507-527`);
   до прихода **полного** ответа `assistant_message` в журнал не пишется
   (`AG:529-575`). Текстовые дельты уходят только через
   `observer.on_text` → `ServerEvent::Text` (`AG:532-538`,
   `TR:71-140`); на фазе ожидания `send()`/retry нет ни дельт, ни
   retry-событий.
6. `ServerEvent` не имеет типа «retry/attempt» (`TR:75-139`), а SSE-хендлер
   только пересылает broadcast-события и `KeepAlive::default()`
   (`T:1201-1229`; keepalive — комментарии `:` каждые ~15 s, не `data:`).
   React-shell обрабатывает только `text`, `tool_start`, `tool_end`,
   `approval`, `question`, `done/cancelled/error/resync` (`H:4482-4545`).
   Официальный `ui-chat` имеет строки `message.retry.active/scheduled/
   countdown/failure` (`A/dsh-client-ui-chat/src/client/locale.ts:416-430`),
   но Rust-агент их не эмитит → расходится и UX, и контракт событий.
7. Таймаут после получения заголовков — **не retry**: ошибка чтения
   `bytes_stream` (`LLM:298-301`) выходит из `stream` как
   `LlmError::Transport`; `AG:540-547` пишет `assistant_attempt` +
   `turn_end(Error)` и возвращает `AgentError::Llm`. То есть запрос,
   который уже стримит >120 s, обрывается на 120 s **без** повтора; а запрос,
   который не отдал заголовки, может молчать ~12 мин. Асимметрия.

### 4.3. Воспроизводимый сценарий (реальный прогон 12:05–12:07Z)

Стенд (временный home, `~/.dshr` не тронут):

1. Mock upstream `127.0.0.1:18093`: `POST /v1/messages` читает тело, пишет
   timestamp в лог и **не отправляет заголовки** (sleep 600);
2. `target/debug/dshr --home /tmp/dshr-gap-latency-home --profile default
   --safe-mode serve --port 18094 --token gap-token --no-tools` с окружением
   `DEEPSEEK_API_KEY=gap-test-key DEEPSEEK_BASE_URL=http://127.0.0.1:18093`;
   `config.yaml`: `model.provider=deepseek, model.name=deepseek-flash,
   reasoning_effort=high`;
3. Создать сессию, открыть SSE `GET /v1/sessions/{id}/events?token=gap-token`,
   отправить `POST /v1/sessions/{id}/turns {"prompt":"ping"}`;
4. Через 3 с — вторая сессия B: тот же turn, через 2 с после него
   `POST /v1/sessions/{B}/cancel`;
5. Подождать 122 с и снять журнал/SSE/mock-лог.

Наблюдение:

| Что | Результат |
|---|---|
| Mock POST от сессии A | offset **+0.02 s** от start |
| Mock POST от сессии B | offset +3.07 s |
| Mock POST A (retry #1) | offset **+120.56 s** — 120 s timeout + ~0.5 s jitter backoff |
| SSE A (`/events`, 127 s) | **0 `data:` строк**, только 8 keepalive-комментариев `:` (24 байта); ни text, ни error, ни attempt |
| Журнал A | только `session_created`, `turn_start`, `user_message`; нет assistant_message/attempt/turn_end; summary `events=3` |
| B: cancel → SSE `cancelled`/turn_end | `POST /cancel` вернул `{"cancelled":true}` сразу, но `turn_end(cancelled)` записан только в **+117.98 s** после cancel (B turn_end timestamp = B start + 120.02 s); SSE B получил `data: {"type":"cancelled",...}` только тогда; retry POST от B нет |
| B: `/v1/sessions/{B}/queue`/busy | всё это время turn B остаётся `busy=true`; новый `/turns` → 409 (до terminal) |

Вывод: **пять минут тишины после `tool_result` — это не «пропавший ответ»,
а штатное (по коду) окно 120 s timeout + retries, в котором нет ни одного
события.** После исчерпания попыток (`end_with_attempt`, `AG:859-880`)
должны появиться `assistant_attempt` + `turn_end(Error)` и SSE `error`, но
в наблюдаемой сессии сервер был закрыт раньше (~12:00Z файла нет, порт не
слушает); точное время закрытия в логах отсутствует.

### 4.4. Другие найденные дефекты I3 (обязательны к исправлению)

1. **Cancel не прерывает in-flight `send()`** — `send_with_retry` не
   гоняет `send()` с `cancel.cancelled()`; `select!` есть только в
   `sleep_or_cancel` и в чтении стрима. В репро cancel ждал 117.98 s.
   Пока запрос висит, `runtime.busy=true` (`T:686-692`) → новый turn
   получает 409, очередь не стартует (`T:907-912`), UI-кнопка Stop
   выглядит нерабочей.
2. **Ошибка компакции не пишет `turn_end`.** `maybe_compact(...).await
   .map_err(|e| AgentError::Llm(e.to_string()))?` (`AG:485-495`) выходит
   из `run_turn_impl` без `end_with_attempt`; spawn (`T:859-913`) шлёт
   SSE `error` только в ветке `Err(error)`, но журнал не получает
   terminal-события. При пороге компакции ниже фактического контекста и
   падении суммаризатора ответ теряется навсегда (в журнале только
   `tool_result`/`assistant_message` без `turn_end`). Аналогично
   `Err(error)` из `policy.check` (`AG:821-824`) возвращает ошибку без
   `turn_end`. Модель `TurnDelivery` должна это ловить.
3. **Нет событий прогресса ретраев/попыток.** `ServerEvent` (`TR:75-139`)
   не содержит `retry`, `attempt`, `stream_idle`, `done`-прогресса;
   фронтенд не знает, что запрос повторяется. Официальный DSH показывает
   `Retrying model request`/`Waiting to retry model request` с
   `{retry}/{maximum}`, countdown и `failure` (`A/dsh-client-ui-chat/src/client/locale.ts:416-430`).
4. **Total timeout 120 s на стрим** обрывает длинный ответ и не
   переиспользует retry (см. §4.2 п.7). Нужно решить: idle timeout на
   чанк или total с явным статусом/повтором; тест должен это фиксировать.
5. **`assistant_attempt`/`turn_end` не пишутся, пока запрос в retry** —
   это нормально для in-flight, но UI/журнал должны иметь heartbeat или
   retry-событие, иначе невозможно отличить «работает» от «завис».
6. **Логи не содержат LLM-событий** (`desktop.log` — только MCP/старт/
   `tower_http` ошибки); нельзя по логу понять, был ли timeout/retry.
   Нужно structured-логирование attempt/retry/terminal с session id, но
   без секретов.
7. **Нет reconciliation прерванных turn при рестарте.** Официальный
   `ui-chat` показывает `message.failure.interrupted` и закрывает turn,
   если процесс DSH завершился до конца turn (locale.ts:429-431); в Rust
   такого кода нет. После restart/убийства сервера сессия остаётся с
   висящим turn без `turn_end`/`assistant_attempt`; UI/`summary` не
   сообщают о прерывании.

### 4.5. Критерии приёмки I3

| ID | Критерий | Как проверить |
|---|---|---|
| **I3-01** | **Никакой тишины >5 s в ходе turn.** С момента принятия turn до terminal (assistant text/tool/error/cancel) каждые ≤2 s в SSE приходит семантическое событие прогресса: `text`/`tool_start`/`tool_end`/`retry`/`heartbeat` (с `attempt`, `max`, `deadline`). UI показывает состояние (включая retry-статус с `{retry}/{maximum}`, countdown, failure reason) вместо пустого «Deep diving». | mock upstream stall: SSE-лог обязан содержать `retry`/progress ≤2 s после начала попытки; e2e-скриншот/текст; ручной сценарий из §4.3 |
| **I3-02** | **Ограниченный бюджет ожидания.** При default retry policy и зависшем провайдере первое видимое `retry` ≤2 s, переходы попыток — событиями; суммарное время до terminal `error` ≤ **180 s** (или иной явно задокументированный/настраиваемый предел ≤180 s), а не 735 s. Если пользователь увеличивает `max_retries` в Models, UI показывает увеличенный бюджет; при отключённых ретраях ошибка ≤125 s. | тот же стенд: измерить `t_terminal - t_start`; конфиг retry через Settings; unit на расчёт бюджета |
| **I3-03** | **Stop немедленный.** `POST /v1/sessions/{id}/cancel` во время зависшего `send()`/backoff → SSE `cancelled` и `turn_end(cancelled)` ≤ **1 s** (допустимо ≤2 s на CI), `busy=false`, очередь может стартовать; HTTP-ответ cancel не подменяет фактическую отмену. | репро §4.3: cancel через 2 s; замерить время до `turn_end`/SSE; сейчас 117.98 s — FAIL |
| **I3-04** | **Любой terminal пишется в журнал.** После исчерпания retries, ошибки стрима, ошибки `maybe_compact`, ошибки policy, отмены или `max_steps` в `session.v1.jsonl` есть `turn_end` (и `assistant_attempt` при ошибке без assistant_message); `summary.failed`/статус согласован; SSE получает `error`/`cancelled`/`done`; после terminal `busy=false` и следующий `/turns` → 200. Нет пути «SSE error без turn_end». | unit/integration: mock fail в каждом пути; проверить JSONL; e2e: после error/retry-exhausted повторный turn принимается |
| **I3-05** | **Прозрачность ретраев.** `ServerEvent` + React-shell поддерживают retry-события (attempt/max/delay/failure; без секретов/тел ответа), UI показывает официальные строки `message.retry.*`; отмена в backoff → `cancelled`; `Retry-After` учитывается и виден. | unit SSE contract; e2e mock: 429/503 с Retry-After → показать countdown; cancel |
| **I3-06** | **Стрим и таймаут.** После получения заголовков ответ, который приходит дольше 120 s, не обрывается молча: либо idle timeout считает только паузу между чанками, либо total timeout с явным `error/retry` событием и повтором по политике. Mock: `message_start`, затем пауза >120 s, затем `message_stop`; и mock: пауза в середине → в SSE есть статус/ошибка ≤2 s после таймаута, не теряется частичный текст без сообщения. | mock SSE сервер (Python) два сценария; измерить; проверить журнал |
| **I3-07** | **Очередь.** Пока turn A висит/ретраится, `POST /turns` для второго сообщения → 409 (или очередь через `/queue`), UI ставит его в persisted queue; после terminal A (done/error/cancelled) очередь стартует FIFO ровно один раз, `ServerEvent::TurnStarted`/`Queue` согласованы, turn B получает terminal; cancel A не теряет и не дублирует B. | integration: mock stall → cancel/error → проверить queue.json + журнал/SSE порядка |
| **I3-08** | **Нет busy-leak.** После любого terminal (включая ошибку компакции/policy) `runtime.busy=false`, `cancel=None`; новый turn принимается; `summary`/`last_seq` обновлены. | integration на каждый error-path; `POST /turns` после ошибки |
| **I3-10** | **Прерванный turn закрывается при рестарте.** Если процесс завершился до terminal, после следующего открытия/старта Host turn получает видимый terminal: `assistant_attempt` + `turn_end(Error)` (или запись `interrupted`), UI показывает локализованное сообщение в духе `message.failure.interrupted` (незавершённые tool calls — неизвестный исход), `summary.failed`/статус согласован; повторная отправка не создаёт второй активный turn. | integration: убить сервер во время mock-stall turn, перезапустить на том же home, открыть сессию; проверить JSONL/summary/UI; сейчас `LS` после seq 92 не имеет terminal |
| **I3-09** | **Регресс-сценарий из сессии.** Воспроизведение turn с ≥50 tool_result (или запись сессии) + stall-провайдер: после `tool_result` UI не молчит >2 s; если провайдер отвечает, assistant_message появляется; если нет — видимая ошибка ≤180 s и turn_end; нет «зависшего» `summary.failed=false` без terminal. | e2e-сценарий на temp home; сравнение с `LS:91-92`; отчёт с временем |

---

## 5. I4 — TLA+: инвентарь и новые модели

### 5.1. Базовая линия

- `formal/` содержит 3 модели / 5 конфигов: `ApprovalGate.tla`
  (`ApprovalGate.cfg`, `ApprovalGateLive.cfg`), `ClientAssets.tla`
  (`ClientAssets.cfg`), `CordisSupervisor.tla` (`CordisSupervisor.cfg`,
  `CordisSupervisorLiveness.cfg`). `./formal/run_tlc.sh` (2026-12-21 12:04Z)
  → `all models checked` (`FR:50-56,88-93`; `FOR:48-56`).
- Существующие модели покрывают только approval-gate, capability-билеты
  клиентских ассетов и lifecycle Cordis-сайдкаров (`FOR:111-125`).
  `docs/plans/2026-12-21-tla-coverage-audit.md` фиксирует: turn loop, LLM,
  SSE, очередь, `ask_user` и ожидание ответа — **вне TLA**.

### 5.2. Инвентарь функциональных протоколов харнесса

| Протокол | Реализация (источник) | TLA сейчас | Что не покрыто / новая модель |
|---|---|---|---|
| Approval gate (pending/approved/denied/executed, cancel) | `crates/agent` (`AG:734-838`), `ApprovalGate.tla` | ✅ `ApprovalGate` (safety), `ApprovalGateLive` (liveness) | нет `ask_user`; вопрос-ответ и таймаут 300 s не входят — `TurnDelivery` |
| Capability-билеты клиентских ассетов | `crates/server` (asset serving), `ClientAssets.tla` | ✅ `ClientAssets` | ок |
| Cordis sidecar lifecycle / reload / generations | `crates/cordis`, `CordisSupervisor.tla` | ✅ `CordisSupervisor` (+liveness) | ок; реальные тайминги не моделируются |
| `ask_user` / Question gate (pending question, answer, timeout 300 s, cancel) | `TR:142-186` (`HttpPrompt::ask`), `AG:765-793`; `T:1112-1118,1179-1198` | ❌ нет (только Rust-тесты) | **TurnDelivery**: `AskUser/Answer/Cancel`; инвариант terminal ⇒ нет pending question; liveness ответа при fairness |
| Turn loop: user → LLM → tool_use → tool_result → next step → final | `AG:453-845` (`run_turn_impl`), `T:585-916` | ❌ | **TurnDelivery**: стадии turn, terminal, `assistant_attempt`, no silent/lost turn |
| LLM retry/timeout/cancel | `LLM:143-147,193-235,265-341`; `RETRY:32-34,125-195` | ❌ | **TurnDelivery** (attempt/timeout/retry/cancel) + timed tests; отдельная модель `AttemptBudget` опционально |
| SSE broadcast delivery / lag / resync | `TR:45-46,71-140`; `T:1201-1229`; `H:4482-4545` | ❌ | **TurnDelivery** (live event vs persisted journal); `SSEReplay` future (at-least-once/duplicates/lag) |
| Persisted follow-up queue / busy flag / drain | `T:292-470,686-692,907-912`; `session .../queue.json` | ❌ | **TurnDelivery** (`QueueAdd/Drain`, FIFO, no concurrent turn) |
| Session journal append / resume / summary | `crates/session-jsonl`, `session.v1.jsonl`, `summary.json` | ❌ (persist тесты) | **TurnDelivery** (terminal record); `SessionPersistence` future |
| Settings writes / revision fence / shared mirror | `SET:119-139,477-530,735-828`; `R/config_forms.rs:117-...`; `H:4277-4289`; `config.revision` | ❌ | **SettingsWrite** (stale reject, no lost update, atomic visibility, conflict) |
| Market index fetch/cache/preview/confirm/install | `IDX:39,315-352,601-622,1816-1980,2024-2256`; `H:657-775` | ❌ | **MarketInstall** (negative cache, TTL, preview target/confirm, compatibility, lifecycle opt-in, install result) |
| Plugin install/toggle/update/remove/reload | `R/plugin_registry.rs`, `R/plugin_control.rs`, `R/plugin_proxy.rs`; `CordisSupervisor` покрывает только reload | ⚠️ частично | **MarketInstall** для install; `PluginLifecycle` future для toggle/remove/update |
| Workspace file access/session scope/limits | `fs_api.rs`, `workspace-files/*` (`R/lib.rs:707-720`) | ❌ | `WorkspaceAccess` future (path/session confinement; 64 KiB / 32 MiB limits) |
| MCP startup/timeout/fallback | `mcp_setup`, `desktop.log` WARN | ❌ | `McpStartup` future (timeouts, connected/unavailable, no tool leak) |
| Account / credentials / token lifecycle | account Remote, `api-settings-controller`, credentials | ❌ | `AccountLifecycle` future; `SettingsWrite` только про запись настроек |
| Model provider config reload / apply | `models_api::apply_settings` (`SET:295-308`) | ❌ | `SettingsWrite` + `ModelApply` future |

### 5.3. Новые TLA-модели и инварианты (минимум)

Все три модели — отдельные `.tla` + `.cfg` в `formal/`; пары обязаны быть
добавлены в массив `pairs` в `formal/run_tlc.sh` (сейчас он ручной,
`formal/run_tlc.sh:35-41`), в таблицы `FR:50-56` и `FOR:48-56`.

#### 5.3.1. `TurnDelivery.tla` (+ `TurnDelivery.cfg`, `TurnDeliveryLive.cfg`)

- **Смысл:** связывает persisted turn (user_message/turn_start →
  assistant_message/tool_use/tool_result/assistant_attempt → turn_end),
  live SSE-доставку, `ask_user`/approval и очередь. Не моделирует
  криптографию/сеть/реальные секунды; тайминги — в I3-тестах.
- **Константы:** `Sessions = {s1}`, `Prompts = {p1,p2}`, `Tools = {ask_user,
  bash, read}`, `MaxRetries = 5` (или `Attempts`), `MaxSteps`.
- **Переменные:** `state[s] ∈ {idle, model_wait, streaming, tool_pending,
  awaiting_question, terminal_done, terminal_error, terminal_cancelled}`;
  `busy[s]`; `journal[s]` (sequence/набор тегов событий);
  `pendingQuestion[s]`, `pendingApproval[s]`; `queue[s]` (sequence);
  `attempt[s]`; `cancelRequested[s]`; `liveEvents[s]`.
- **Действия:** `UserSend(s,p)` (idle → model_wait, пишет turn_start +
  user_message, busy'=true); `QueueAdd(s,p)`; `ModelAttemptStart(s)`;
  `ModelRespondText(s)`; `ModelRespondToolUse(s,t)`; `ToolStart(s,t)`;
  `ToolResult(s,t)`; `Continue(s)` (→ model_wait); `AskUser(s)` (→
  awaiting_question + pendingQuestion); `Answer(s)` (→ tool_result +
  Continue); `CancelRequested(s)`; `AttemptTimeout(s)`; `AttemptRetry(s)`
  (attempt < MaxRetries, backoff, тот же turn); `AttemptFail(s)` (terminal
  error + assistant_attempt + turn_end); `Finish(s)` (terminal done +
  assistant_message + turn_end); `CancelCommit(s)` (synthetic
  tool_results для всех открытых tool_use + turn_end Cancelled;
  очищает pendingQuestion/pendingApproval); `DrainNext(s)` (terminal →
  следующий из queue); `DeliverEvent(e)` / `LoseEvent(e)` (SSE может
  потерять/задержать live-событие; persisted journal — источник истины).
- **Инварианты (safety):**
  - `TypeOK`;
  - `AssistantOnlyAfterStart`: `assistant_message`/`tool_use` возможны
    только после `turn_start`+`user_message`;
  - `ToolUseMatched`: в terminal-состоянии (кроме отмены/ошибки до
    исполнения?) каждый `tool_use` имеет ровно один `tool_result`
    (включая синтетический `turn cancelled before a tool result` для
    отмены, `AG:952-978`);
  - `TerminalClean`: `terminal_* ⇒ pendingQuestion = {} ∧ pendingApproval
    = {}`;
  - `TerminalRecorded`: `terminal_done ⇒ turn_end(Completed)`;
    `terminal_error ⇒ assistant_attempt ∨ assistant_message, ∧ turn_end(Error)`;
    `terminal_cancelled ⇒ turn_end(Cancelled)` — **никакого terminal без
    turn_end**;
  - `BusyExclusive`: `busy[s] ⇒ state ≠ idle`; `state=tool_pending ⇒
    pendingApproval` только если политика ask;
  - `QueueFIFO`: порядок `DrainNext` совпадает с порядком `QueueAdd`, нет
    дублей/потерь;
  - `NoConcurrentTurns`: в одной сессии не более одного активного turn;
  - `NoLostResponse`: если turn принят (turn_start записан в journal), он
    не может исчезнуть без terminal-события (это то, что ловит дефект
    `maybe_compact` — при ошибке компакции в журнале нет `turn_end`;
    в модель добавить ветку `CompactionFail` без `end_with_attempt` как
    контрпример до фикса).
- **Liveness (`TurnDeliveryLive.cfg`):**
  - `AcceptedTurnEventuallyTerminal`: при `WF_vars` для провайдера
    (`ModelRespond`/`AttemptTimeout`/`AttemptRetry`) и `Answer`/`Finish`
    каждый `turn_start` рано или поздно приводит к terminal;
  - `PendingQuestionResolved`: `pendingQuestion ≠ {} ~> pendingQuestion =
    {} ∨ terminal_cancelled` (при справедливости пользователя и таймаута);
  - `RetryEventuallyTerminal`: если провайдер всегда отвечает ошибкой,
    после `MaxRetries` попыток наступает `terminal_error` (без
    бесконечного retry-шторма);
  - **Ограничение:** это liveness «в конце концов», а не «за N секунд»;
    TLA не выражает реальное время — для 120 s/180 s нужны timed-тесты
    I3-02. Зафиксировать в комментарии модели и `FR`.
- **Контрпример до фикса:** `CompactionFail` без `end_with_attempt` →
  нарушение `TerminalRecorded`/`NoLostResponse`; `CancelRequested` во
  время `ModelWait` не должен освобождать turn до `AttemptTimeout` —
  модель явно различает `CancelRequested` и `CancelCommit`, чтобы
  задокументировать 117.98 s-дефект (I3-03) и не «доказать» его
  отсутствие.

#### 5.3.2. `MarketInstall.tla` (+ `MarketInstall.cfg`)

- **Смысл:** протокол `/v1/plugins/market/*`: fetch index + cache (включая
  negative), выбор источника, preview, confirm, compatibility, lifecycle
  scripts, install result, UI error/retry.
- **Константы:** `Indexes = {i1}`, `Plugins = {p1}`, `Versions = {v1}`,
  `RuntimeVersion`, `NegativeTtl = 2` (ticks), `CACHE_TTL`, `ScriptsPolicy`.
- **Переменные:** `cache[i] ∈ {empty, ok(index), error(reason)}`;
  `cacheAge[i]`; `selected[i]`; `preview` (какой ровно target показан);
  `confirmed`; `installed`; `scriptsOptIn`; `busy`; `upstreamHealthy[i]`;
  `lastInstallResult ∈ {none, ok, fail}`.
- **Действия:** `Fetch(i)` (empty/expired); `FetchOk(i)` (upstream →
  cache ok); `FetchFail(i)` (**cache error**); `ReadCache(i)` (если
  `cacheAge < TTL` вернуть cached error — текущий баг); `Expire(i)`
  (age≥TTL → empty); `UpstreamRecover(i)`; `Select(i)`; `Preview(p,v)`
  (только listed version → target); `RejectUnconfirmed`; `InstallStart`;
  `CheckCompatible`; `CheckScripts`; `InstallRun`; `InstallOk`;
  `InstallFail`; `Retry`.
- **Инварианты:**
  - `OnlyConfiguredIndex`: install/preview только для `selected` из
    настроенного source;
  - `InstallRequiresPreview`: `InstallRun` возможен только после
    `Preview(p,v)` с тем же exact target (version+spec+commit);
  - `InstallRequiresConfirm`: без `confirmed` → `RejectUnconfirmed`, нет
    `InstallRun`;
  - `NoIncompatibleInstall`: `engines.dsh` несовместим → отказ до
    запуска;
  - `ScriptsOnlyWithOptIn`: `allow_lifecycle_scripts`/approved builds
    только когда пользователь явно подтвердил; по умолчанию npm env
    `npm_config_ignore_scripts=1`;
  - `NoFalseInstalled`: `lastInstallResult=ok` только после
    `InstallOk` (а не HTTP 200 с `{ok:false}` — см. I2-05);
  - `OriginTruthful`: при `cache[i]=error`, `ReadCache` не выдаёт
    `ok`; при `ok` не выдаёт старый/чужой index;
  - **`ErrorNotSticky`** (контрпример к текущему коду): после
    `UpstreamRecover` и истечения TTL (или `Retry`/`refresh=true`)
    следующий запрос обязан получить `ok`, а не закэшированную ошибку;
    в текущем `IDX:601-622` ошибка живёт 300 s → TLC найдёт
    контрпример `FetchFail → ReadCache(error) × N → UpstreamRecover →
    ReadCache(error)` (нарушение `ErrorNotSticky`/`RetryEventuallySucceeds`).
  - `InstallFailureVisible`: `InstallFail` ⇒ UI/HTTP не `ok`;
  - TTL выразить тиками, не реальными секундами; `CACHE_TTL=300`
    зафиксировать в комментарии/константе.
- **Liveness (опционально):** `Preview → (InstallOk ∨ InstallFail)` при
  справедливости установщика; `UpstreamRecover → <> cache ok` при
  `Retry`/истечении TTL.

#### 5.3.3. `SettingsWrite.tla` (+ `SettingsWrite.cfg`)

- **Смысл:** запись Settings (UI/Models/General/Quality) через Host
  document: read → stage → commit с `expected_revision`, 409 conflict,
  общий mirror, два файла `config.yaml` + `config.revision`.
- **Константы:** `Writers = {w1,w2}`, `Entries = {e1,e2}`, `Ops = {set,
  unset}`, `InitialRev = 0`.
- **Переменные:** `config` (map), `revision` (nat), `lock`
  (`free|held(w)`), `draft[w]` (value+baseRev), `mirror[w]` (последний
  принятый snapshot), `crashPoint ∈ {none, afterConfigWrite}`,
  `committed[w]`.
- **Действия:** `Read(w)` (снапшот `{value,base,user,revision,writable}`);
  `Stage(w,op)`; `Commit(w,expectedRev)` (только при `lock=free`, проверка
  `expectedRev=revision`, иначе `RejectStale(w)`); `WriteConfig` (atomic
  rename `write_user_config`, `config/src/lib.rs:840-853`);
  `BumpRevision` (`write_config_revision`, `SET:54-66`); `CrashBetween`
  (после `WriteConfig`, до `BumpRevision`); `Recover` (reload с диска);
  `Reload(w)`; `MirrorEvent(w)` (`settings/document-updated`).
- **Инварианты:**
  - `TypeOK`;
  - `StaleRejected`: `Commit` с `expectedRev ≠ revision` не меняет
    `config`/`revision`, возвращает conflict (409);
  - `RevisionMonotonic`: `revision' ≥ revision`; успешный `Commit`
    увеличивает ровно на 1; `unset`/`set` одного поля не сбрасывают
    другие;
  - `NoLostUpdate`: если `Commit(w,expectedRev)` принят, то он применён к
    последней `config`, а не к устаревшему draft (read-modify-write под
    `settings_lock`, `SET:491-494,522-523`);
  - `MirrorConsistent`: `mirror[w]` после ответа/события равен
    `{config, revision}`; конфликтный клиент не перезаписывает свой draft;
  - `RejectedNoMutation`: `RejectStale`/валидация не меняют файл;
  - **`ConfigRevisionAtomic` / `CrashRecoverable`**: не существует
    наблюдаемого состояния, где `config` уже новый, а `revision` старый
    после `CrashBetween`; при текущей схеме два независимых rename
    (`SET:124-139`, `config/src/lib.rs:840-853`) такое состояние
    достижимо: после crash клиент со старым `expectedRev` может пройти
    проверку и перезаписать новый config (lost update) → TLC должен
    найти контрпример; требование — атомарный документ/журнал/WAL или
    запись revision в тот же atomic file, либо порядок, исключающий
    принятие старого writer'а после recovery.
  - `LockSerializes`: два `Commit` не перекрываются; in-process lock —
    модель абстрагирует; cross-process writers (config_forms имеет
    writer lock, `SET` — нет) вынести в отдельный инвариант/оговорку.
- **Liveness:** успешный commit → mirror обновляется при
  `settings/document-updated`/reconnect (`settings.describe` mirror,
  `A/dsh-client-ui-settings/README.md:58-78`); конфликт → клиент получает
  актуальную revision и может повторить после reload.

### 5.4. Критерии приёмки I4

| ID | Критерий | Как проверить |
|---|---|---|
| **I4-01** | В `formal/` добавлены минимум `TurnDelivery.tla/.cfg` (+ Live), `MarketInstall.tla/.cfg`, `SettingsWrite.tla/.cfg`; все пары включены в `formal/run_tlc.sh` `pairs`; `./formal/run_tlc.sh` → `all models checked`, 0 FAILED, для каждого cfg зафиксирован state count | запустить `./formal/run_tlc.sh`; лог TLC; сверить список |
| **I4-02** | Каждая модель содержит ≥3 содержательных safety-инварианта и (для TurnDelivery) liveness; инварианты не вакуумны: для каждого есть mutation/negative control или контрпример, который падает при удалении guard'а; `TypeOK` не единственный инвариант | код/лог TLC; набор конфигов/mutation-скрипт; просмотр state count > 1 |
| **I4-03** | `TurnDelivery` покрывает: terminal ⇒ нет pending question/approval; terminal всегда имеет `turn_end`; `assistant_message` только после `turn_start`; `tool_use` имеет `tool_result` (включая synthetic cancel); FSM/очередь FIFO/busy exclusivity; liveness «принятый turn рано или поздно terminal» при fairness; явно задокументировано, что время не моделируется | TLC + review модели; тесты-сценарии из §4.5 |
| **I4-04** | `MarketInstall` покрывает: preview exact target, confirm, configured index, compatibility, lifecycle opt-in, install failure visibility, TTL/cache; **до фикса** даёт контрпример negative-cache (`ErrorNotSticky`/`RetryEventuallySucceeds`), **после фикса** проходит | TLC с контрпримером; сравнение с `IDX:601-622`; review |
| **I4-05** | `SettingsWrite` покрывает stale revision (409), no lost update, monotonic revision, rejected no-mutation, mirror consistency; **до фикса** находит crash-window между `config.yaml` и `config.revision` (или документирует его как отдельный finding), после фикса проходит; отчёт TLC приложен | TLC counterexample trace; сверка с `SET:124-139`; unit на settings conflict |
| **I4-06** | Обновлены `docs/formal/README.md` (модели/инварианты/абстракции/ограничение «TLA не про секунды»), `docs/formal/AUDIT.md` (новые F-IDs/результаты/контрпримеры), `docs/testing/test-cases.md` (маппинг действий модели на тесты), `docs/plans/2026-12-21-tla-coverage-audit.md` (пометка о закрытии пробелов); тесты I2/I3 ссылаются на модели | diff документации; `rg` ссылок; повторный `run_tlc.sh` |

---

## 6. Сводная матрица требований I1–I4

| Область | Официальный эталон / факт | Текущее состояние | Обязательные изменения (scope) | Критерии |
|---|---|---|---|---|
| I1 Settings | 5 вкладок, 6 групп, ~15 строк, Models/Account/Agent presets/Remote + 4 Plugins pages, 8 языков, `settings.describe/mutate` | `H:864-994`: General en/ru, Models select/input, Quality JSON, Search JSON; `configForms` заглушки `H:4277-4289` | Вендорить и подключить официальные UI-пакеты; реализовать Remote settings/credentials/models/account/agentPresets/remoteConnection/configForms; перенести Quality/Search JSON; attribution | I1-01…I1-13 |
| I2 Магазин | `IDX:601-622` negative cache 300 s; UI fallback на errored index; install `ok:false` + HTTP 200; log без причины | 3×502 0 ms (`DL:433-435`); репро: 1 upstream hit → 3×502 1/0/2 ms | Не кэшировать ошибку (или TTL ≤1-2 s + refresh), Retry UI, показывать причину, не выбирать сбойный index, честный результат install/ошибка, structured log, тесты fixture | I2-01…I2-07 |
| I3 Задержка | 120 s total timeout × 6 попыток ≈735 s; нет retry-событий; cancel не прерывает `send()`; ошибка компакции без `turn_end` | `LS:91-92` → тишина; репро: +120.56 s retry POST, 0 data SSE; cancel 117.98 s | Отделить/уменьшить/сделать видимым retry-бюджет; `select!` с cancel в `send()`; retry/attempt/progress SSE + UI; `turn_end` на всех error-path; idle/total timeout политика; тесты §4.5 | I3-01…I3-10 |
| I4 TLA | 3 модели / 5 cfg; `run_tlc.sh` manual pairs; `FR`,`FOR` | Нет turn/LLM/SSE/queue/ask_user/settings/market | 3+ новые модели + Live, инварианты/liveness/контрпримеры, pairs, docs, тесты | I4-01…I4-06 |

---

## 7. Attribution официального UI (MIT)

- Пользователь явно разрешил прямое копирование официального UI/пакетов
  DeepSeek Harness 0.3.0-rc.4.
- Лицензия пакетов: **MIT**, `Copyright (c) 2026 DeepSeek`
  (`A/dsh-client-ui-settings/LICENSE:1-20`; аналогично у
  `dsh-client-ui-settings-general`, `-models`, `-account`,
  `-agent-preset`, `-plugin-market`, `dsh-client-remote-connection` и др.
  — в каждом есть `LICENSE`). `package.json`: `version: 0.3.0-rc.4`,
  `license: MIT`, `repository: git+https://github.com/deepseek-ai/deepseek-harness.git`,
  `directory: packages/client/ui-settings` (и т.п.).
- Требование к реализациям I1:
  1. При копировании/вендоринге сохранить MIT-текст и copyright в
     каждом пакете/файле (или единый `LICENSES` + заголовок).
  2. Добавить в `THIRD_PARTY_NOTICES.md` и `.en.md` (и/или в
     `crates/server/assets/vendor/*` registry) строки:
     `@deepseek-ai/dsh-client-ui-settings@0.3.0-rc.4`, …,
     `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-models@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-account@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-agent-preset@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-remote-connection@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-shell|agent-loop|subagent|web-search|session-log@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-plugin-manager@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-plugin-market@0.3.0-rc.4`, с
     `source: deepseek-ai/deepseek-harness`, tag `dsh-v0.3.0-rc.4`, commit
     `22a53e17f6b4c38096bfa655da76c46f2f9887b3`, `license: MIT`.
  3. Если файл модифицирован — пометить «modified for Dark Harness» и
     сохранить оригинальный copyright; не выдавать официальный код за
     собственный.
  4. Не копировать пакеты, у которых нет MIT-файла/разрешения (проверять
     `LICENSE` каждого пакета); этот документ фиксирует только
     перечисленные MIT-пакеты 0.3.0-rc.4.
- Ссылка на эталон — `docs/plans/2026-12-20-dsh-parity-requirements.md:10-16`
  и `docs/plans/2026-12-21-tla-coverage-audit.md`.

---

## 8. Что проверено / чем воспроизвести

- `./formal/run_tlc.sh` → `all models checked` (3 модели, 5 конфигов;
  2026-12-21 12:04Z).
- I2-стенд: временный home `/tmp/dshr-gap-market-14670`, mock upstream
  `127.0.0.1:18091` (HTTP 502), сервер `127.0.0.1:18090`; результаты —
  §3.4; процессы остановлены.
- I3-стенд: временный home `/tmp/dshr-gap-latency-home`, mock upstream
  `127.0.0.1:18093` (hang), сервер `127.0.0.1:18094`; результаты —
  §4.3; процессы остановлены.
- Сырые результаты стендов (на момент отчёта): `/tmp/gap_latency_result.txt`,
  `/tmp/gap_latency_sseA.log`, `/tmp/gap_latency_sseB.log`,
  `/tmp/gap_market_server.log`, `/tmp/gap_market_upstream.log` — не входят
  в репозиторий.
- Изменённые файлы этой задачи: только
  `docs/plans/2026-12-22-gap-requirements.md` и
  `docs/plans/2026-12-22-gap-requirements.en.md`.
