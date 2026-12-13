# C-full: спецификация текущего состояния и вопросы для приёмки

**Дата:** 12.12.2026. **Статус:** черновик для ответов владельца.
**Файл для заполнения:** отвечай по номерам в любом месте (можно прямо в этом файле,
блок `Ответ:`), либо пришли ответы списком — я перенесу в спеку и ADR.

---

## 0. Коротко: что уже работает и что забираем

C-lite, C1, C1.1, C2 и фаза C5 (C5.1–C5.7) закрыты. Сейчас:

- Leptos-шелл dshr (`crates/web`) рисует чат, composer, sidebar, queue, настройки.
- Клиентские половины плагинов живут в sandboxed iframe; мост
  (`crates/cordis/src/client/bridge.js`, `page.rs`) даёт `ctx.slots`, `ctx.get`,
  `ctx.effect`, host-state, sessions, configForms, `locale`.
- Module table (`crates/server/assets/runtime/bootstrap.js`) отдаёт плагинам
  `react`, `react-dom`, `react/jsx-runtime`, `@deepseek-ai/dsh-client-store`
  (подмножество) и ручной design-system шим
  (`crates/server/assets/runtime/primitives.js`, 2 823 строки).
- Renderer-семантика C5.1: встроенный рендер — запись слота с
  `CORE_RENDERER_PRIORITY = 0`; плагин затеняет только `priority < 0`; при
  ошибке кадра возвращается builtin.
- Host-сервисы C5.5/C5.6: `pluginManager`, settings store, browser
  `configForms`; живые сессии через SSE.
- Conformance: 11 реальных MIT-плагинов; slot-каталог — 122 слота
  (`crates/cordis/src/client/slot-catalog.json`).

**Главная находка 12.12.2026:** официальный пакет
`@deepseek-ai/dsh-client-ui-primitives` **публикуется на npm под MIT**
(версии до `0.3.0-alpha.1`; пин референса — `0.2.3-alpha.4`). Его собранный
`lib/client.js` — не обычный ESM, а DSH-модуль для `__ModuleLoader__.load`
с ленивыми chunks (`deps`), `react`/`react-dom`/`react/jsx-runtime` и
`@deepseek-ai/dsh-client-store`. Это позволяет **не делать реверс-инжиниринг
дизайн-системы**, а вендорить официальный MIT-пакет и реализовать настоящий
загрузчик модулей (он же нужен реальным DSH-бандлам). Ручной шим остаётся
fallback'ом, пока загрузчик не доказан.

Альтернативные продукты (jcode и т.п.) проверены: jcode — Rust TUI на ratatui,
своего web design-system не даёт; для `@deepseek-ai/dsh-client-ui-*` полезного
источника там нет.

**Прогресс (раунды 360–361):** официальный `client.js` и `assets` вендорены в
`crates/server/assets/vendor/ui-primitives` (MIT, `LICENSE`, checksums);
`vendor-ui-loader.js`/`vendor-ui-activate.js` материализуют entry, ставят его
stylesheets и публикуют модуль как дефолтный
`@deepseek-ai/dsh-client-ui-primitives` (плюс `/vendor`-алиас). Node-smoke:
349 экспортов; `plugin-smoke` **99/99** уже с официальным пакетом по умолчанию,
включая C2/C2.7 (KaTeX, Shiki, footnotes, streaming) и официальный `Button`.
Ручной `primitives.js`/`markdown.js` остаётся только fallback'ом на случай
сбоя активации; C2-проверки переписаны на официальный DOM и viewport-gated
highlighting.

**Ленивые грамматики (раунд 362):** `require.async` загружает недостающие
Shiki-chunks через `/v1/runtime/ui-primitives/client.<lang>.js`, регистрирует
их в vendor-реестре и ждёт `deps`; вендорены `rust`/`python`. Браузерный
probe с ```rust``` подтверждает `pre.shiki` (ленивая грамматика), C2.7
проходит.

Раунд 365: добавлены `html`/`css`/`yaml`/`diff`/`markdown`/`javascript`
(html тянет css+javascript через `deps`); probe с ```html``` подтверждает
`pre.shiki`, C2.7 зелёный. Раунд 370: вендорены **все 59** lazy-грамматик
пакета (3.1 МБ), route отдаёт любую `client.<lang>.js`; probe rust/html
проходят, `plugin-smoke` 98/98.

**Host-state и std hooks (раунд 363):** в кадры теперь уезжают `cwd`/`model`/
`turns` каждой сессии и текущей сессии; реализованы `useWorkspaces` (уникальные
`cwd` из снимка) и `usePanelInfo` (честный `{activePanelId: null}` — панельного
диалога в кадре нет). Hooks-probe рендерит оба значения; `plugin-smoke` 99/99.

**Статус текущей сессии (раунд 364, исправлено в 367):** host-state несёт
`status: idle|busy` для текущей сессии (`unknown` для остальных).
`useSessionStatus` приведён к reference-контракту
`SnapshotSelectorHook<ReadonlyMap<SessionId, SessionStatus>>` (а не строка):
Map с `running/pendingInteraction/completionUnread/completionFailed`, текущая
сессия знает `running`, остальные — `undefined`. Hooks-probe печатает
`status: idle`, `plugin-smoke` 98/98.

**Chain owner-renderer (раунд 366):** e2e-проверка: два `conversation.composer`
кандидата с `select: () => true` (priority -100/-99) монтируют ровно один кадр
— `chain-a`; `chain-b` не монтируется. Fixture требует `host_modules: ["react"]`
(без него registry-кадр не получает React и падает до регистрации).

**Access-hooks (раунд 368):** `useRemoteAccess(action)` и
`useSessionAccess(sessionId, action)` приведены к reference-контрактам
(`(action) => boolean` / `(sessionId, action) => boolean`). dshr — локальный
единственный owner, поэтому remote-доступ `true`, session-доступ `true` для
известной сессии и `false` для неизвестной. Hooks-probe печатает
`remote: true | access: true`; `plugin-smoke` 98/98.

**Resource/retain hooks (раунд 369):** `useResource(address)` отдаёт
reference-состояние `{status:"none", value, failure, reload}` (клиентского
resource-протокола в dshr пока нет), `useSessionRetainInfo` — `undefined` для
id и поддерживает selector-overloads (локального retain-источника нет).
Hooks-probe печатает `resource: none | retain: undefined`; `plugin-smoke`
98/98.

**Официальный runtime вместо шима (раунд 371):** `shared_runtime_body` больше
не включает ручные `primitives.js`/`markdown.js` — в кадре только официальный
пакет (React UMD + bootstrap + vendor loader/client/activate). Файлы
сохранены в дереве как reference/tooling, но не отдаются. `plugin-smoke`
98/98 без шима.

**Design tokens в кадре (раунд 372):** в host-page плагина инлайнятся
`--dsw-*` токены из `crates/web/dist/tokens.css`, `<body>` получает
`data-ds-dark-theme` для тёмной темы; официальные компоненты больше не
рендерятся с неопределёнными custom properties. `plugin-smoke` проверяет
`getComputedStyle(body).getPropertyValue('--dsw-alias-bg-base')`, 98/98.

**Ассеты KaTeX (раунд 373):** CSS официального пакета ссылается на шрифты
через `context.asset`; activation переписывает их в
`/v1/runtime/ui-primitives/assets/…`, route отдаёт 20 woff2, CSP кадра
разрешает `font-src origin`. ui-kit probe проверяет абсолютный `url()` и
`fetch(font).status === 200`; `plugin-smoke` 98/98.

**useContextMenu (раунд 374):** reference-форма `{getTriggerProps}` добавлена;
реестра контекстных меню/попапа для plugin-кадров в dshr нет, поэтому
`getTriggerProps` возвращает переданные handlers (native behavior), а не
падает с `undefined`. Hooks-probe печатает `menu: bound/handlers`;
`plugin-smoke` 98/98. Реальное меню требует shell-сервиса — это отдельный
host-service, а не скрытая заглушка.

**`useTurnData` (раунд 375):** реальный `dsh-genui` читает
`useTurnData("turn-tail")` из props; per-Turn location-data store в dshr пока
нет, поэтому хук отдаёт `undefined` (reference-консьюмеры трактуют это как
отсутствие данных). Видимая ошибка `dsh-genui: useTurnData is not a function`
исчезла; `plugin-smoke` 99/99 с явной проверкой статус-бара.

**`inputActions` (раунд 376):** reference-shape `inputActions` добавлен:
`setDraft`/`submit` идут в shell (`set-draft`/`submit` actions), `insertText`/
`insertQuote` — в compose, остальные — честные no-op/значения. Реальный
`dsh-genui` использует `setDraft`+`submit` в своём tool'е; e2e проверяет, что
`setDraft` пишет черновик в prompt. `plugin-smoke` 100/100.

---

## 1. Спецификация продукта «как сейчас» (для приёмки)

### 1.1. Что такое C-full в этом продукте

C-full — это не «ещё один экран», а три вещи, которые должны работать
одновременно:

1. **Официальная дизайн-система** для клиентских половин плагинов:
   `@deepseek-ai/dsh-client-ui-primitives` (контролы, иконки, Menu/Tooltip/Modal,
   MarkdownText/JsonBlock, карточки terminal/read/diff/search/web) с токенами
   `--dsw-*`, без потери поведения и доступности.
2. **SlotMap/React-контракт**: плагин регистрирует React-компонент в слот,
   получает owner props, std hooks, inject/hooks-компартменты, затеняет
   встроенный рендер по priority, безопасно откатывается при ошибке.
3. **Host-сервисы и данные**: `sessions` (живые), `pluginManager`, `settings`,
   `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/
   `sandboxPolicy`/`directoryPicker`/`configEditor`/`connection` — ровно в том
   объёме, который нужен реальным плагинам.

### 1.2. Архитектура (факты)

| Слой | Где | Состояние |
|---|---|---|
| Leptos-шелл | `crates/web/src` | чат, composer, sidebar, queue, настройки, темы; React-контекст DSH не прокидывается |
| Плагинный кадр | `crates/server/src/plugin_web.rs` | sandboxed iframe, CSP, single-file/asset bundles, host capability |
| Мост | `crates/cordis/src/client/bridge.js`, `page.rs` | `ctx.slots`, `ctx.get`, `ctx.effect`, host-state, sessions, configForms, locale, module table |
| Module table | `bootstrap.js` | React 18.3.1 UMD, ReactDOM, jsx-runtime shim, store-подмножество, ручные примитивы |
| Примитивы | `primitives.js` | порт reference: Tooltip, Menu core, 30+ компонентов/иконок; **частично** submenu, MarkdownText, JsonBlock |
| Slot-каталог | `slot-catalog.json` | 122 слота, 11 conformance-плагинов |
| Host-сервисы | `bridge.js`, `crates/server` | `pluginManager`, settings, configForms, sessions SSE, renderer fallback |
| Данные | `crates/session*`, `crates/server` | JSONL-журнал, usage, turn-история; thread-модели DSH нет |

### 1.3. Что считается «работает» (текущая граница)

- 11 реальных плагинов активируются; простые UI-плагины рисуют слоты.
- Плагины, которым нужен полный design-system (MarkdownText, Menu submenu,
  карточки инструментов) или host-сервисы `llm`/`conversation`/`attachments`,
  деградируют штатно (builtin/заглушка), а не падают.
- C5-метрики: задержка сессий ≤ 1 с (p95) на SSE; settings-UI работает у
  `dsh-plugin-studio`/`dsh-plugin-debugging`; conformance n=11 не регрессирует.

### 1.4. Чего нет (кандидаты в работу)

| # | Гэп | Тип |
|---|---|---|
| G1 | Официальный `ui-primitives` не загружается: `__ModuleLoader__` — заглушка, chunks/deps не поддерживаются | **долг, делаем** |
| G2 | MarkdownText/JsonBlock и полный Menu submenu — частичные | **долг, делаем** |
| G3 | `dsh-client-store` — подмножество, не полный пакет | долг, делаем по потребности |
| G4 | React 18.3.1, а upstream 0.2.3-alpha.4 уже на React 19 (см. upgrade-guide) | решение + долг |
| G5 | SlotMap: ownerProps/cardinality/scope/chain/hoc/framework-hooks — частично | **долг, делаем** |
| G6 | Host-сервисы `llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/`sandboxPolicy`/`directoryPicker`/`configEditor`/`connection` отсутствуют | долг, приоритет по плагинам |
| G7 | Host HTTP-маршруты плагинов — частично (C1) | долг, делаем |
| G8 | Контракты `dsh.client.runtime`/`host_modules` экспериментальны | долг/стабилизация |
| G9 | Версия React закреплена за сервером | решение |
| G10 | Конфигурационный движок DSH (схемы/слои/миграции) | parity, ADR-042 «не долг» |
| G11 | Thread-модель/`sessionProjections` DSH | parity, ADR-042 «не долг» |
| G12 | Модульная таблица шелла (React + design-system примитивы) | внутренний рефакторинг |

---

## 2. Вопросы для критерия приёмки

Отвечай по номерам; для каждого есть рекомендуемый дефолт — если согласен,
напиши «дефолт».

**Q1. Объём дизайн-системы.** Что именно должно быть доступно плагинам:
(а) только `ui-primitives` (рекомендую), (б) `ui-primitives` + `ui-theme`
(токены/шрифты), (в) все `packages/client/ui-*` (десятки feature-пакетов,
включая sidebar/preview/terminal и т.п.)?
`Ответ:`

**Q2. Критерий «работает».** Достаточно ли: все 11 conformance-плагинов
активируются, используют официальные примитивы без деградации, settings-панели
рисуются, builtin-fallback сохраняется? Или нужен **визуальный паритет** с
DSH Desktop (пиксели/анимации/токены) на выбранных экранах?
`Ответ:`

**Q3. Вендоринг официального пакета.** Можно ли положить в репозиторий
`lib/client.js` + chunks + assets из npm (MIT), без source maps, и грузить их
локально? Пакет ~18 МБ с картами, ~9 МБ без карт; можно оставить только нужные
chunks (контролы/markdown/katex) и лениво догружать грамматики Shiki.
(а) вендорить всё (рекомендую), (б) только минимальный набор, (в) качать при
сборке/запуске.
`Ответ:`

**Q4. Настоящий module loader.** Реализовать DSH-совместимый
`__ModuleLoader__` (lazy-CJS, `deps`, chunks, `require.async`, `provides`,
relative requires) — это нужно и для официального пакета, и для реальных
DSH-бандлов. Подтверждаешь? (рекомендую да).
`Ответ:`

**Q5. React 18 или 19.** Официальный пакет 0.2.3-alpha.4 собран под React 19
(в upstream есть upgrade-guide). Варианты: (а) обновить runtime до React 19
(рекомендую, если пакет требует), (б) остаться на 18 и проверить совместимость,
(в) два runtime'а (сложно, не рекомендую).
`Ответ:`

**Q6. Host-сервисы: приоритет.** Какие из
`llm`/`conversation`/`attachments`/`inputTriggers`/`spillStore`/`sandboxPolicy`/
`directoryPicker`/`configEditor`/`connection` обязательны в первой итерации и
для каких плагинов? (рекомендую: сначала те, что нужны 11 плагинам набора;
остальные — по появлению потребителя).
`Ответ:`

**Q7. Конфиг-движок и thread-модель.** ADR-042 помечает их «не долг».
Оставляем текущий документ с ревизией и самостоятельные субагентские сессии
(дефолт), или нужен parity-порт (схемы/слои/миграции; turnOutline/thread
history)?
`Ответ:`

**Q8. Платформы и браузер.** Web-шелл на macOS/Linux/Windows + desktop
Electron? Нужен ли Safari/Firefox или только Chromium/WebKit (Tauri/Electron)?
Влияет на CSP, module loader, шрифты.
`Ответ:`

**Q9. Безопасность.** Разрешаем ли: `'unsafe-eval'` в plugin-кадрах (для
некоторых бандлов), внешние CDN для шрифтов/grammar chunks, загрузку
untrusted HTML в MarkdownText (сейчас санитизация)? Есть ли запреты, которые
нельзя нарушать?
`Ответ:`

**Q10. Производительность.** Бюджет на первый кадр плагина: время до
`data-dshr-ready`, размер JS/CSS, память. Есть ли жёсткие цифры (например,
≤ 300 мс на M1, ≤ 5 МБ на кадр)?
`Ответ:`

**Q11. Приёмка и блокирующие тесты.** Какой список плагинов/сценариев
считать обязательным (n=11? добавить конкретные)? Какие тесты блокируют
релиз: unit/harness/e2e/browser-probe? Нужен ли визуальный smoke (скриншоты)?
`Ответ:`

**Q12. Лицензии/атрибуция.** Ок ли вендорить MIT-пакеты с сохранением
LICENSE/уведомлений в `dist`/`docs`? Нужны ли сторонние design-system
компоненты (например, из jcode/иных Rust-продуктов) или только официальный
DSH-пакет?
`Ответ:`

**Q13. i18n и темы.** Нужны ли полные ru/en словари и light/dark токены для
плагинных компонентов в первой итерации, или достаточно текущего английского
и тем шелла?
`Ответ:`

**Q14. Сроки/приоритет.** Что важнее в первой итерации: (а) официальные
примитивы + загрузчик, (б) host-сервисы под конкретные плагины, (в) SlotMap
ownerProps/hooks, (г) конфиг/thread parity? Есть ли дедлайн?
`Ответ:`

---

## 3. План работ (после ответов; можно начинать без них)

1. **Инкремент A — loader + официальные примитивы.** Реализовать
   `__ModuleLoader__` (lazy-CJS, deps, chunks, relative, `require.async`,
   `provides`), вендорить `ui-primitives` (MIT), подключить как
   `@deepseek-ai/dsh-client-ui-primitives`, оставить ручной шим fallback'ом.
   DoD: conformance-фикстура импортирует официальный `Button`/`Menu`/
   `MarkdownText` и получает ожидаемый DOM; n=11 не регрессирует.
2. **Инкремент B — SlotMap-полнота.** ownerProps, cardinality/scope/chain/hoc,
   framework-hooks, inject/hooks-компартменты; тесты на реальных плагинах.
3. **Инкремент C — host-сервисы** по приоритету Q6; каждый — с тестом и
   fallback'ом.
4. **Инкремент D — React 19** (если Q5=да): обновить runtime, прогнать
   conformance/e2e, зафиксировать совместимость.
5. **Инкремент E — parity-остатки** (config/thread) только по Q7.

Каждый инкремент: тесты, conformance n=11, отчёт в ROUNDS/TECH-DEBT, без
регрессий CSP/security.

---

## 4. Что можно не решать сейчас

- Полный визуальный паритет всех экранов DSH — только после Q2.
- Все feature-пакеты `ui-*` — только после Q1.
- Конфиг-движок/thread-модель — только если Q7 скажет «нужен parity».
- Внешние Rust-продукты (jcode и др.) как источник design-system — не нужны:
  официальный MIT-пакет найден и является source of truth.

---

## 5. Статус на раунд 17 (перед приёмкой)

### Реализовано и проверено

- **Node smoke под React 19:** `vendor-ui-smoke.mjs` грузит ui-react pack,
  регистрирует inert slots/renderer (юнит-смоук не рендерит), проверяет
  официальные примитивы (349 exports) и завершается явно (scheduler React 19
  держит таймеры). CI-регрессия закрыта.
- **React 19:** официальный `@deepseek-ai/dsh-client-ui-react@0.2.3-alpha.4`
  (MIT) вендорен и предоставляет `react`/`jsx-runtime`/`react-dom`/
  `react-dom/client`; кадр больше не использует React 18 UMD. ui-kit probe
  проверяет `react.version` 19.x. `HOST_RUNTIME_VERSION` — `19.3.1`.
- **Официальный ui-theme:** `design-platform.css` + `base.css`
  (`@deepseek-ai/dsh-client-ui-theme@0.2.3-alpha.4`, MIT) вендорены и
  инлайнятся в plugin-кадры вместо ручного порта токенов; Leptos-шелл
  сохраняет свой `tokens.css`. ui-kit probe проверяет `--dsw-alias-bg-base`.
- **Официальный slot-стек:** Cordis (`@deepseek-ai/cordis@4.2.0-alpha.3`,
  browser bundle), `ui-slots` (`SlotCore`) и `ui-renderer` (`SlotRegistry`) из
  `0.2.3-alpha.4` (MIT) вендорены и доступны в `window.__DSHR_MODULES__`
  (id и `/client`); ui-kit probe проверяет все три API.
- **ui-layout / ui-session:** `ui-layout` и `ui-session` (оба
  `0.2.3-alpha.4`) вендорены; layout **смонтирован** в `/next` на
  Cordis + официальных `ui-slots`/`ui-renderer`/`ui-session` с официальным
  locale face и минимальными сервисами `sessions`/`remoteAccess`/`theme`/
  `locale`/`shortcuts`/`modules`. Для этого в store-subset добавлен
  `notifySubscribers`, а session-binding отдаёт `{sessionId, session, ctx}`.
  Suite: **103/103** (mount + реальная dshr-сессия в `document.title`).
  `sessions`-сервис для layout строится из реального `/v1/sessions`
  (retainedBy.mainView на первой сессии). Официальный `ui-sidebar` также
  подключён: layout рендерит sidebar с реальными сессиями; добавлен
  `remoteAccess` standard hook. Suite: **105/105**, включая новый
  `inputActions.submit` e2e (кнопка в hooks-фикстуре ставит draft и постит
  submit; shell отправляет turn). Следующий шаг — `ui-chat`: пакет инжектит 12
  сервисов (`slots`,`sessions`,`uiWorkspace`,`uiSession`,`uiConversation`,
  `locale`,`configForms`,`connection`,`remote`,`remote.session`,
  `sidebarRight`,`fileDrag`), поэтому это следующий крупный host-service
  порт.
- **uiWorkspace:** в bridge добавлен сервис `uiWorkspace.openSession(id)` →
  shell action `open-session` (`crates/web/src/main.rs`); unit-тест
  `bridge_harness` проверяет exposed-сервис и posted action. Добавлен
  compatibility-alias `sessions.activate`/`sessions.open` → `openSession`
  (реальный fallback dsh-plugin-notify), тоже покрыт harness-тестом;
  `openSession` теперь возвращает action-promise, чтобы вызывающий мог
  дождаться shell-ack. В
  browser-пробе `open-session` action-result не доходит до frame, а active
  сессия не переключается; shell теперь постит result **до** `open_session`,
  чтобы это не блокировало ack. e2e отложен; unit-тесты bridge зелёные.
- **Shell + sidebar/workspace (попытка 411):** workspace требует
  `recentViewLimit` как observable и доступ к `contextMenus` по inject;
  прямой apply упирается в `contextMenus`, а как plugin цепочка не отдаёт
  `uiWorkspace` (sidebar/conversation pending). Откатано; официальный shell
  остаётся layout+conversation, workspace — отдельным probe. Suite:
  **114/114**.
- **Найдена причина пустого main (419):** `specDynamic('main')` = false —
  layout frame рендерит `data-slot="main"`, но **спека `main` отсутствует** в
  SlotRegistry, поэтому conversation-инъектор `slots.inject('main')` стоит в
  ожидании и не регистрирует `main`/view. Chat-фибра ACTIVE, layout/root
  entries есть. Следующее — почему children layout-root не дают спеку
  `main` (или переобъявить её до conversation), затем chat view.
- **Chat активен, view ещё нет (418):** official shell рендерит layout frame
  (root 1, sidebar/main/rightbar/shell.bottom/shell.overlay), но
  `slots.inject('main', generator)` conversation engine не материализуется —
  `main`, `main.conversation`, `conversation.session`, `conversation.view` = 0.
  Chat-фибра ACTIVE; диагностика снята в тесте. Следующее — разобрать
  inject-API/renderer для `main` (slot registry) и добить chat view.
- **Официальный `ui-chat` активируется (417):** причина падения apply —
  нестабильный `sessions.binding` (новый owner на каждый вызов) → «inactive
  session»; после кэширования binding chat-фибра в изолированном probe и в
  **official shell** — state 2 (ACTIVE). Отдельно: config-namespace split
  (`ui-chat` → chat state, остальные → theme state `{values:{}}`) вернул
  layout root. Suite: **116/116**. Следующее — регистрация/рендер chat view,
  sidebar/workspace, session-status, config/thread parity.
- **Попытка `ui-chat` в изолированном probe (415):** все 12 injects
  удовлетворены, но chat-фибра падает (state 3) без console-ошибок и без
  регистрации `conversation.view`; ошибка apply не всплывает (Cordis/factory).
  Откатано; conversation probe зелёный, suite **114/114**.
- **Попытка `ui-chat` в shell (414):** с реалистичным configForms
  (`value`+`values`) и stubs connection/remote/sidebarRight/fileDrag
  chat-фибра падает (state 3), а layout теряет root-регистрацию
  (`'root' has no registration`) — взаимодействие theme/config/chat;
  откатано, shell снова layout+conversation, suite **114/114**.
- **Официальный shell (раунд 410):** probe-страница монтирует официальный
  `ui-layout` вместе с `ui-conversation` engine (`/conversation-probe?demo=shell`);
  layout + conversation work on the probe runtime. Suite: **114/114**.
  Следующий шаг — добавить официальный sidebar/workspace и `ui-chat`.
- **Официальный `ui-conversation` работает (раунд 409):** с config
  `{busyEnter:"queue", maxConcurrentFileUploads:2}` и полным набором сервисов
  (`sessions`, `fileUpload`, `uiSession` + nested `sessionStatus`,
  `uiWorkspace`, `locale`, `configForms`, `uiResponsive`) apply проходит и
  provides `ctx.uiConversation`. Dedicated probe-рантайм `/probe-runtime.js`
  (zod+conversation) не нагружает кадры и `/next`; suite **113/113**.
  Следующий шаг — интегрировать в layout (заменить/дополнить чат) и
  подключить `ui-chat` (12 сервисов).
- **Попытка `ui-conversation` (раунды 402/404, историческое):** `zod@4.6.6` и
  `ui-conversation@0.2.3-alpha.4` вендорены; при корректном nested
  `uiSession.sessionStatus` (provide после `uiSession`) conversation-фибра
  доходит до **FAILED** (state 3), а не pending — значит injects
  удовлетворены, падает сам apply. Ошибка apply не поймана; тяжёлый
  zod+conversation в shell-runtime дестабилизирует `/next` (ранние
  ui-kit-таймауты). Всё откатано, suite **111/111**. Следующая попытка:
  отдельная probe-страница/рантайм только с zod+conversation, лог ошибки
  apply (console/logger), затем фикс и интеграция.
  **Найденный clue (раунд 404):** apply читает
  `ctx.configForms.developerTools.enabled.getSnapshot()`; в probe-stub
  `configForms` есть только `get`, поэтому apply падает на
  `developerTools` — добавить `developerTools.enabled` (observable) и
  повторить. Также нужны `ctx.slots.inject/registerFactory` и
  `ctx.uiSession.provide` (у официального UiSession есть).
- **Разделение runtime (Q10):** plugin-кадры получают **base tier** (React 19
  + primitives + official slots/renderer), а React-шелл `/next` — тот же base
  плюс feature `ui-*` через `/next-runtime.js`. Кадры больше не парсят
  ~1 МБ `ui-theme` и остальные shell-пакеты; это убирает флаки и снижает
  бюджет кадра. Suite: **111/111**.
- **Официальный `ui-workspace`:** вендорен; изолированный probe применяет
  его с config `{recentViewLimit: 10}` (плагин читает `config.recentViewLimit`)
  и получает `ctx.uiWorkspace`. Suite: **112/112**. Попытка применить его в
  layout-контексте до sidebar не дала `uiWorkspace` в session-scope (sidebar
  UI не подтверждён); откатано. Следующий шаг — снять layout workspace
  fiber/state и выровнять scope, затем заменить stub.
- **Официальный `ui-responsive`:** вендорен/применён в React-шелле
  (inject: `slots`), provides `ctx.uiResponsive` — breakpoint-сервис,
  который нужен `ui-conversation`/`ui-chat`. Suite: **111/111**.
- **Официальный `ui-shortcuts`:** вендорен/применён в React-шелле;
  регистрирует `shell.overlay` (shortcut modal) и
  `settings.general.group.interaction.item`; shortcuts-сервис расширен
  (`catalog/fixedCatalog/config/registerFixed/describeBinding/open/...`).
  Suite: **110/110**.
- **Официальный `ui-theme` runtime:** в React-шелле применён не только CSS,
  но и `ThemeRuntime` из `ui-theme@0.2.3-alpha.4`: provides `ctx.theme`
  (`getTheme`/subscribe/icon sprite), конфиг через `configForms`; layout/
  sidebar используют официальный сервис. Suite: **109/109**.
- **Официальный `ui-context-menu`:** вендорен и применён в React-шелле;
  предоставляет `ctx.contextMenus` (inject: slots/locale/shortcuts), реальный
  контекстный сервис вместо ручного bridge-шим-хука. Проверка suite:
  **109/109**.
- **Официальные токены в React-шелле:** `/next` больше не использует
  shell-порт `tokens.css`, а получает официальные `design-platform.css` +
  `base.css` через `/next-tokens.css`; `<body data-ds-dark-theme>`; проверка
  переключает light/dark и видит разные `--dsw-alias-bg-base`. Suite:
  **108/108**.
- **Рабочий React-шелл:** официальный `ui-layout` + `ui-sidebar` + реальный
  dshr-chat-pane (наш компонент в слоте `main`) на реальных сессиях и
  транскрипте, с **композером**: отправка turn'а через
  `POST /v1/sessions/{id}/turns`, polling транскрипта; suite **107/107**.
  Следующий шаг — заменить pane официальным `ui-chat` (после
  conversation/remote/configForms/sidebarRight/fileDrag).
- **React-шелл prototype (`/next`):** отдельная страница на React 19 +
  официальных `ui-primitives` рисует список сессий, транскрипт и tool-карточки:
  bash → официальный `TerminalBlock`, прочие инструменты → `CodeBlock`;
  официальные `Button`/`MarkdownText`/`TerminalBlock` и токены. Leptos-шелл
  остаётся дефолтным до визуального паритета; prototype проверяется
  `plugin-smoke` (101/101).
- Официальный `@deepseek-ai/dsh-client-ui-primitives@0.2.3-alpha.4` (MIT)
  вендорен, является **дефолтным**; ручные `primitives.js`/`markdown.js` в
  runtime не отдаются, остались reference-файлами.
- DSH-совместимый loader: `__ModuleLoader__`, lazy-CJS chunks, `deps`,
  `require.async`; вендорены все 59 грамматик; KaTeX-шрифты и `--dsw-*`
  токены доезжают в кадр.
- SlotMap: chain owner-renderer подтверждён e2e; std hooks — `useTheme`,
  `useSession`, `useSessions`, `useHostState`, `useWorkspaces`,
  `usePanelInfo`, `useSessionStatus` (reference Map), `useSessionAccess`,
  `useRemoteAccess`, `useResource` (none-state), `useSessionRetainInfo`,
  `useContextMenu` (native handlers), `useTurnData` (absence), `inputActions`
  (`setDraft`/`submit`/`compose`).
- Реальный `dsh-genui` больше не падает на `useTurnData`; `inputActions.setDraft`
  проверен e2e.
- `plugin-smoke`: **100/100**; conformance n=11; audit/hygiene/clippy зелёные.

### Ждёт решения владельца

- **Q1** — объём design-system (только `ui-primitives` / +`ui-theme` / все `ui-*`).
- **Q2** — критерий «работает» (n=11 + официальные примитивы vs визуальный паритет).
- **Q3** — оставить ли reference-файлы шима или удалить.
- **Q5** — React 18 или 19 (пакет 0.2.3-alpha.4 собран под 19).
- **Q6** — какие host-сервисы обязательны (`llm`/`conversation`/`attachments`/
  `inputActions`-вложения/…); без этого conversation/turn-data и вложения не
  начинаем, чтобы не выдумывать семантику.
- **Q7** — config engine / thread model parity или оставить как есть.
- **Q8–Q14** — платформы, CSP/безопасность, бюджет, блокирующие тесты,
  лицензии, i18n/темы, порядок/сроки.

### Кандидаты после ответов

1. Реальные контекстные меню (shell popup + contributions) вместо native
   handlers.
2. `conversation`/turn-data store и `attachments` (по Q6).
3. `submit` e2e и вложения для `inputActions`.
4. React 19 (по Q5), финальная приёмка (по Q1/Q2).

---

## 6. Ответы владельца (12.12.2026) и принятый объём

- **Q1:** все `@deepseek-ai/dsh-client-ui-*` (не только `ui-primitives`).
- **Q2:** визуальный паритет с DSH Desktop — желаемый критерий.
- **Q5:** **React 19**.
- **Q6:** host-сервисы — как в DSH Desktop (полный набор).
- **Q7:** config engine / thread model — **parity** (порт, не «оставить как есть»).

### Принятый план

1. **React 19 foundation.** Взять официальный `@deepseek-ai/dsh-client-ui-react`
   (публичный npm, MIT) — он предоставляет `react`, `react/jsx-runtime`,
   `react-dom`, `react-dom/client`, `@tanstack/react-virtual` — заменить
   React 18 UMD в кадре.
2. **Официальные ui-* слои.** `ui-theme` (токены/шрифты), `ui-slots`/
   `ui-renderer` (контракт), затем feature-пакеты `ui-*` по мере
   необходимости для визуального паритета.
3. **Host-сервисы как в DSH Desktop:** `llm`, `conversation` (turn-data),
   `attachments`, `inputTriggers`, `spillStore`, `sandboxPolicy`,
   `directoryPicker`, `configEditor`, `connection`.
4. **Config engine / thread model parity.**
5. **Приёмка:** визуальный паритет на согласованных экранах + conformance
   n=11 без регрессий; безопасность (CSP, sandbox, MIT-атрибуция).

Это большой parity-объём; работа ведётся инкрементами с тестами на каждом шаге.

---

## 7. Ответы стороннего ревьювера Q8–Q14 (12.12.2026)

- **Q8 (платформы):** Tauri 2: WebView2 (Chromium) на Windows,
  WKWebView (macOS), WebKitGTK (Linux); Safari/Firefox отдельно не обязательны
  в первой итерации. CSP/module loader не должны требовать API, которых нет в
  WebKitGTK/WKWebView.
- **Q9 (безопасность):** `'unsafe-eval'` — только явный fallback с аудитом и
  предупреждением; никаких внешних CDN — все шрифты/grammar chunks с того же
  origin; untrusted HTML в `MarkdownText` — только с санитизацией, отключать
  нельзя; `frame-ancestors 'none'` и `X-Frame-Options: DENY` для Host, кроме
  явных iframe-маршрутов плагинов.
- **Q10 (производительность):** guardrail-бюджеты: ≤400 мс до
  `data-dshr-ready` (прогретый runtime), ≤5 МБ JS/CSS на кадр (без ленивых
  Shiki-грамматик), ≤25 МБ RSS на plugin-iframe; превышение — предупреждение
  CI, не падение.
- **Q11 (приёмка):** обязательны 11 conformance + dsh-genui +
  dsh-plugin-studio/dsh-plugin-debugging; блокируют релиз: plugin-smoke
  (100/100), unit-тесты loader'а, e2e chain owner-renderer,
  `inputActions.setDraft`, browser-probe Shiki/KaTeX; визуальный smoke —
  желателен, но не блокирующий.
- **Q12 (лицензии):** вендорить MIT с `LICENSE` и
  `THIRD_PARTY_NOTICES.md`; jcode не нужен — официальный `ui-primitives`
  source of truth; собственные компоненты — MIT или Apache-2.0.
- **Q13 (i18n/темы):** достаточно английского и тем шелла; полные ru/en не
  блокируют C-full; light/dark `--dsw-*` обязательны уже сейчас.
- **Q14 (порядок):** A (загрузчик + официальные примитивы) → B (SlotMap
  ownerProps/hooks) → C (host-сервисы по потребителям из 11 плагинов) →
  E (config/thread parity); без жёсткого дедлайна; резать parity, а не
  загрузчик/SlotMap.

### Текущее соответствие и действия

- **Q8:** лоадер использует только script-теги/`__ModuleLoader__`, без
  Chromium-only `import()`; CSP ограничивает источники.
- **Q9:** на Host-страницах добавлен `X-Frame-Options: DENY`; plugin-кадры
  сохраняют `frame-ancestors 'self'`; `'unsafe-eval'` — только по флагу
  `--allow-unsafe-eval`; KaTeX/Shiki/грамматики отдаются с того же origin;
  санитизация — официальный `MarkdownText`.
- **Q10:** бюджеты зафиксированы как guardrail (без блокирующего CI).
- **Q11:** `plugin-smoke` — 101/101 (prototype-проверка восстановлена);
  chain/inputActions/Shiki/KaTeX уже в suite.
- **Q12:** добавлен `THIRD_PARTY_NOTICES.md` со всеми вендоренными
  MIT-пакетами и ссылками на LICENSE.
- **Q13:** light/dark токены уже инлайнятся; локаль — английская.
- **Q14:** следующий порядок — C (host-сервисы по потребителям), затем E;
  загрузчик и SlotMap не режем.


---

## 8. Статус на раунд 32 (acceptance checkpoint)

### Достигнуто (проверено)

- **Загрузчик:** DSH-совместимый `__ModuleLoader__`, `require.async`, `deps`,
  lazy Shiki-грамматики, официальный `ui-react` (React 19),
  `ui-primitives`, `ui-theme`, Cordis + `ui-slots`/`ui-renderer`/`ui-session`/
  `ui-layout`/`ui-sidebar` — вендорены (MIT) с checksums и
  `THIRD_PARTY_NOTICES.md`.
- **Slot-компоненты получают `ctx`:** bridge передаёт plugin-context в
  slot-props (`props.ctx`) — это контракт, который используют реальные
  плагины (dsh-remote: `props.ctx.get('sidebarRight')`); раньше `ctx` был
  доступен только в registry-frame, не в slot-iframe.
- **SlotMap/host-сервисы:** owner-renderer chain, `inputActions.setDraft` и
  `inputActions.submit` e2e, `use*` hooks (theme/session/status/workspace/
  panel/access/turn/menu/resource/retain/inputActions), `uiWorkspace`
  (unit-тест bridge), sessions/locale/configForms/store.
- **React-шелл:** `/next?demo=layout` — официальный layout + sidebar +
  рабочий dshr чат с композером (реальные сессии/turn'ы);
  `/conversation-probe?demo=shell` — полный официальный стек
  (`ui-layout`/`ui-sidebar`/`ui-workspace`/`ui-conversation`/`ui-chat`):
  официальный chat view и composer рендерятся, sidebar листает реальные
  сессии из `/v1/sessions` и реальный durable-транскрипт (text/reasoning/
  tool-call/tool-result; без live-стриминга и images/system, раунд 423).
- **Безопасность:** `X-Frame-Options: DENY` для Host, `frame-ancestors` для
  plugin-iframe, `unsafe-eval` только по флагу, same-origin ассеты,
  санитизация официального MarkdownText.
- **Приёмка:** `plugin-smoke` **145/145**; conformance n=11; chain/inputActions/
  Shiki/KaTeX/security и official chat view без регрессий; audit
  `production=0`, hygiene clean.

### Открытые пробелы (не блокируют текущий suite, блокируют Q1/Q2 parity)

1. **Live transcript:** durable-транскрипт уже проецируется в DSH-shaped
   события; нужны live-стриминг (`assistant/live-chunk`), images/system/
   request-события, пагинация истории; переключение сессий уже работает.
   Отправка turn'ов и файловых вложений через composer уже работает;
  остаются system-события и пагинация истории (user images рендерятся через собственный slot-entry); live-стриминг
  подключён через SSE.
2. **Frame-level e2e `uiWorkspace.openSession`:** unit-тест проходит, но
   shell action не переключает активную сессию в browser-пробе (sidebar
   active не меняется); нужно разобрать маршрут action → `open_session`.
3. **Полные host-сервисы DSH Desktop:** `attachments`, `inputTriggers`,
   `spillStore`, `sandboxPolicy`, `directoryPicker`, `configEditor`,
   `connection`, реальные context menus; `ui-session-status` обновляет `running`
   из `/v1/sessions` polling'ом, `completionUnread`/`completionFailed`/`pendingInteraction` — из turns/`failed`/`pending`, все четыре поля SessionStatus живые, `remote.$host` уже отдаёт home/workspace из `/v1/health`,
   `connection.state` и `sidebarRight` живые, `fileDrag` — prepare/start с File для drag-out.
4. **Config engine / thread model parity.**
5. **Все feature `ui-*` и визуальный паритет** с DSH Desktop.

### Следующий порядок

A/B закрыты; далее C (host-сервисы по потребителям, начиная с
`uiConversation`/`remote`) и только затем E (config/thread). Parity режем
последним, загрузчик/SlotMap не режем.
