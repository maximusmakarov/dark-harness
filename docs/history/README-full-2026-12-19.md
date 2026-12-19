Русский | [English](README-full-2026-12-19.en.md)

# Dark Harness — независимая Rust-реализация концепции DeepSeek Harness

> Архивированная полная версия README на 19.12.2026. Актуальная входная точка — [../../README.md](../../README.md), текущий статус — [../STATUS.md](../STATUS.md).

**Статус (19.12.2026):** версия 0.3.0 + полный паритет (full-parity-hardening t2–t18); M0–M7 закрыты, паритет с DSH 0.2.2-rc.3 по основным сценариям; Cordis-плагины работают через sidecar и шим (conformance n=11 — цель ADR-013 §6 8–12), client runtime закрыт в объёме local owner-scope parity (все 24 feature ui-пакета вендорены, официальный React-shell — штатный на `/` и в desktop), desktop-оболочка самодостаточна; свободная матрица — [docs/FULL-PARITY-PLAN.md](FULL-PARITY-PLAN.md), разрывы, доказательства и внешние блокеры — [docs/COMPATIBILITY-GAPS.md](../COMPATIBILITY-GAPS.md), итоговый отчёт — [docs/reports/full-parity-final-2026-12-18.md](../reports/full-parity-final-2026-12-18.md). Документация двуязычная: русские `*.md` и английские `*.en.md` рядом, переключатель — в начале каждого файла. Что открыто и почему — [docs/TECH-DEBT.md](../TECH-DEBT.md); паритет по подсистемам — [docs/PARITY.md](../PARITY.md).
**Проект:** Dark Harness (публичное имя с 15.12.2026). CLI/бинарь `dshr`, крейты `dshr-*`, переменные `DSHR_*` и `~/.dshr` сохранены как исторические технические идентификаторы — см. [ATTRIBUTION](../ATTRIBUTION.md) и [LIMITATIONS §6](../LIMITATIONS.md#6-юридические-и-брендовые-ограничения).
**Референс:** текущий аудит — DeepSeek Harness `0.2.3-alpha.4`
[`deepseek-harness@da0d984`](../../reference/REFERENCE.md) (`apps/desktop`,
`packages/client/*`, `packages/session/*`, `benchmarks/*`); матрица паритета в
[PARITY](../PARITY.md) заморожена на `0.2.2-rc.3`/`39163dd`, а perf-аудит —
[PERF-PLAN](PERF-PLAN.md). Community
[`anywhere-labs/dsh-desktop@233b76c`](../../reference/REFERENCE.md) (MIT)
**Проверено:** живой DeepSeek-провайдер — [docs/PROVIDER-VERIFICATION.md](../PROVIDER-VERIFICATION.md) (12.11.2026)
**Репозиторий:** https://github.com/maximusmakarov/dark-harness
**Происхождение:** Dark Harness исторически вырос как идейный клон (clean-room переосмысление) DeepSeek Harness; см. [docs/ATTRIBUTION.md](../ATTRIBUTION.md).

---

## 1. Статус

M0–M6 (ядро) завершены; M7 — workflows, agent teams, worktrees, schedules, LSP. Песочница: macOS Seatbelt и Linux Landlock + seccomp; Windows — AppContainer по умолчанию, fail-closed при недоступности.

- **Ядро:** workspace `core`/`config`/`cli`, слои конфигурации, `dshr doctor`, CI на macOS/Ubuntu/Windows, ADR-000…052.
- **LLM:** DeepSeek Anthropic Messages и OpenAI-совместимый адаптеры, SSE-декодер, retry/backoff, отмена, кассеты и replay, живой smoke.
- **Сессии:** append-only JSONL, восстановление после оборванного хвоста, `derive_messages()`, resume, fork/rewind/title/search; опциональный FTS5-индекс.
- **Контекст:** детерминированный промпт, `AGENTS.md`, skills, compaction с событием журнала.
- **Инструменты:** реестр, схемы, `read`/`write`/`edit`/`apply_patch`/`glob`/`grep`/`bash` (persistent shell)/`todo`/`ask_user`/`present`, web, worktrees, LSP, Office, browser/CUA.
- **Агент:** цикл turn/step, approvals, отмена, лимит шагов, субагенты, общий бюджет токенов, allowlist инструментов.
- **Внешние:** MCP stdio/HTTP с tools, resources, prompts и stdio-sampling; `web_fetch`/`web_search`, фоновые jobs.
- **Автономность:** YAML-workflows, agent teams с доской задач, durable cron-расписания с lock.
- **Песочница:** macOS Seatbelt, Linux Landlock + seccomp; Windows — AppContainer по умолчанию, fail-closed при недоступности.
- **Интерфейсы:** TUI, HTTP/SSE + Web UI, ACP v1 stdio.

Тесты: nextest-набор workspace на macOS/Ubuntu/Windows, отдельные desktop и web-тесты, web-e2e/plugin-smoke/approval-e2e и perf-бюджеты — всё в CI (main — 19.12.2026); живой tool-loop DeepSeek проверен 12.11.2026.

**Где сейчас.** Desktop повторяет модель официального приложения: встроенный
`dshr serve` (attach — опция), браузерный **Sign in with DeepSeek** (OAuth PKCE),
Settings в веб-UI, провайдер и модель из `config.yaml`; детали —
[docs/DESKTOP.md](../DESKTOP.md). Cordis-плагины — sidecar-рантайм, клиентские
половины в слотах, conformance **n=11**; контракт — [docs/PLUGINS.md](../PLUGINS.md).
C-full закрыт в объёме local owner-scope parity (раунды 106–114, t8 16.12.2026, t2–t4 17.12.2026: 38 официальных ui-пакетов — 14 ядра и 24 feature, React 19.3.1, контракт 1.2, shell-context, SlotMap/owner-renderer/store-seats, официальный React-shell по умолчанию на `/` и в desktop (Leptos — fallback `/legacy`), conformance n=11); решения и границы — [ADR-042](../adr/042-c-full-phase.md) и [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.md).
Актуальные скриншоты UI (Settings, Connection, Quality, Market, Plugins) и
матрица 1440×900/1280×800 dark/light — [docs/screenshots/ui/README.md](../screenshots/ui/README.md).
Открытых строк кода нет; B8 закрыт native-приёмочным прогоном на Windows Server 2019 x64 (VMware, non-elevated; [отчёт](../reports/b8-native-2026-12-19.md)). Интерактивная macOS GUI проверена через CUA 19.12.2026 (15/15; [отчёт](../reports/macos-gui-2026-12-19.md)). Windows Authenticode не планируется (SignPath Foundation отклонил заявку 16.12.2026; личное использование, без подписи), Apple Developer ID не планируется (личное использование/ad-hoc), дифференциальные обновления desktop — решение владельца; Windows GUI-smoke, федеративные отзывы и специализированные ОС-стенды закрыты 17.12.2026; опциональный пайплайн Windows Authenticode остаётся при появлении секретов;
Windows-песочница закрыта раундами 342–346 (AppContainer, dedicated workspace,
app-local VC runtime) — [docs/TECH-DEBT.md](../TECH-DEBT.md).

---

## 2. Что именно мы строим

DSH — это **не модель**, а обвязка вокруг модели: цикл «запрос → инструменты → ответ», журнал сессии как источник контекста, система плагинов, песочница, approvals, субагенты, MCP, TUI/Web/Desktop-интерфейсы. Модель приходит извне (DeepSeek API, OpenAI-совместимый endpoint, локальный инференс).

`dshr` — самостоятельная **улучшенная** реализация того же класса продукта: не порт DSH Desktop, а Rust-native переосмысление его концепции (подробно — [docs/IMPROVEMENTS.md](../IMPROVEMENTS.md)).

Ключевые отличия от референса:

- **Один статический бинарь** вместо Electron + Node + pnpm; нет обязательного GUI.
- **TUI и headless — равноправные поверхности**, Web/Desktop — опция.
- **WASM-плагины** с capability-моделью для недоверенного и переносимого кода.
- **Совместимость с npm/Cordis-плагинами DSH** ([ADR-013](../adr/013-cordis-compat.md)): настоящий `cordis` в sidecar-рантайме, capability-шина для `fs`/`net`/`exec`, hot reload, собственный npm-резолвер с CAS/lock и lifecycle-политикой; клиентская половина — 38 официальных вендоренных ui-пакетов (14 ядра + все 24 feature; React 19.3.1), контракт `1.2` (`/v1/health.client_contract`), shell-context v1, каталог DSH (122 слота с kind/scope/standard-kit плюс legacy `panel`/`message.action`), SlotMap/owner-renderer/store-seats; оставшиеся 29 reference-пакетов — решения владельца (28 equivalent-in-shell, 1 external-boundary AB-2), `/` и desktop — официальный React-shell (t4), Leptos — fallback `/legacy`. Контракт, сервисы и conformance — [docs/PLUGINS.md](../PLUGINS.md).
- **Нативная песочница** и event-sourced журнал — часть ядра, а не обёртки.

```text
┌──────────────────────────────────────────────────────────────┐
│  CLI / TUI (ratatui)        HTTP+WS API        Web UI (T2)   │
├──────────────────────────────────────────────────────────────┤
│  Agent loop: turn → step → tool calls → turn end             │
│  ├─ System prompt assembly      ├─ Compaction / skills       │
│  ├─ Tool registry + approvals   ├─ Subagents / jobs          │
├──────────────────────────────────────────────────────────────┤
│  Session log (append-only, event-sourced, JSONL + SQLite)    │
├──────────────────────────────────────────────────────────────┤
│  Seams: LLM · FS · Shell · Sandbox · MCP · Plugins (WASM/Cordis) │
└──────────────────────────────────────────────────────────────┘
```

Ключевой принцип DSH, который мы наследуем: **«model-visible means logged»** — всё, что видит модель, должно восстанавливаться из журнала сессии. Это даёт resume, fork, replay, аудит и тестируемость.

---

## 3. Три уровня объёма (тиры)

| Тир | Что входит | Результат | Оценка |
|---|---|---|---|
| **T1 — MVP** | LLM-адаптеры (DeepSeek + OpenAI-совместимые), агентный цикл, инструменты fs/shell/search, журнал сессий, resume, compaction, skills, субагенты, jobs, web-инструменты, approvals, TUI, headless-режим, MCP-клиент | Полноценный локальный coding-агент, пригодный для ежедневной работы | 4–6 мес |
| **T2 — v1** | Песочница (macOS/Linux), плагины (WASM + Cordis-совместимость), MCP-сервер, LLM Anthropic/Gemini, HTTP/WS API, Web UI, SDK | Продукт, сравнимый с DSH по основным сценариям | 7–11 мес (всего) |
| **T3 — паритет + улучшения** | Workflows, расписания, agent teams, worktrees, LSP, Office, CUA/browser, телеметрия, desktop-оболочка (Tauri), ACP, мост UI-плагинов | Паритет по большинству подсистем DSH 0.2.x плюс целевые улучшения (размер, старт, TUI, WASM) | 13–21 мес (всего) |

Рекомендация: **идти по T1 → T2**, T3 — по мере необходимости. Полный паритет «всё сразу» — главный риск проекта (см. R1).

---

## 4. Документы плана

| Документ | Что внутри | Когда читать |
|---|---|---|
| [docs/PLAN.md](PLAN.md) | Стратегия: принципы, scope, фазы M0–M7 (включая M5b — совместимость Cordis), критерии выхода, план спринтов, метрики, риски | Перед стартом и на каждом этапе |
| [docs/ARCHITECTURE.md](../ARCHITECTURE.md) | Целевая архитектура: workspace крейтов, ключевые трейты, поток turn/step, хранение, плагины, маппинг DSH → Rust, ADR | Перед написанием кода |
| [docs/ROADMAP.md](ROADMAP.md) | Декомпозиция по задачам с DoD и оценками | Для планирования спринтов |
| [docs/IMPROVEMENTS.md](../IMPROVEMENTS.md) | Чем улучшенная реализация отличается от DSH Desktop: 10 улучшений, целевые метрики, компромиссы | Перед выбором scope |
| [docs/PROVIDER-VERIFICATION.md](../PROVIDER-VERIFICATION.md) | Живая проверка DeepSeek: Anthropic Messages wire, auth, streaming, tool round-trip | Перед M1 |
| [docs/API.md](../API.md) | HTTP API, SSE, JSON-RPC, Web UI | Для интеграций и SDK |
| [docs/WORKFLOWS.md](../WORKFLOWS.md) | YAML-DAG шагов, шаблоны, запуск | Для мультиагентных сценариев |
| [docs/TEAMS.md](../TEAMS.md) | Доска задач, claim, зависимости, воркеры | Для параллельных команд |
| [docs/SCHEDULES.md](../SCHEDULES.md) | Cron, run-due, daemon, автономные сессии | Для регулярных задач |
| [docs/MCP.md](../MCP.md) | stdio/HTTP MCP, resources, plugin add | Для внешних инструментов |
| [docs/OFFICE.md](../OFFICE.md) | docx/xlsx/pptx чтение и создание | Для документов |
| [docs/BROWSER.md](../BROWSER.md) | Chrome/CUA: навигация, скриншоты, действия | Для браузера |
| [docs/SEARCH.md](../SEARCH.md) | Гейт, benchmark, FTS5, reindex | Для поиска |
| [docs/PLUGINS.md](../PLUGINS.md) | WASM ABI, манифесты, sidecar, клиентская половина (слоты/регионы, мост) | Для расширений |
| [docs/TELEMETRY.md](../TELEMETRY.md) | OTLP/HTTP, env, спаны | Для наблюдаемости |
| [docs/ACP.md](../ACP.md) | ACP v1: сессии, prompt, cancel, permissions | Для редакторов |
| [docs/COMPATIBILITY.md](../COMPATIBILITY.md) | Матрица возможностей и пробелов | Для оценки паритета |
| [docs/DEVELOPMENT.md](../DEVELOPMENT.md) | Команды, CI, тесты | Для разработки |
| [docs/SERVER.md](../SERVER.md) | Auth, rate-limit, API | Для сервера |
| [docs/SDK.md](../SDK.md) | Rust SDK: сессии, turn, SSE | Для интеграций |
| [docs/INSTALL.md](../INSTALL.md) | Готовые бинарники, Homebrew, systemd/launchd, Docker | Для установки |
| [docs/WINDOWS.md](../WINDOWS.md) | NSIS-установщик Windows: установка, проверка, сборка из исходников | Для пользователей Windows |
| [docs/RELEASE.md](../RELEASE.md) | Архивы, SHA256SUMS, Ed25519-подпись, provenance | Для релизов |
| [docs/CONFIG.md](../CONFIG.md) | Слои и `ui.language` | Для настройки |
| [docs/QUALITY.md](../QUALITY.md) | Качество ответов из коробки: дефолты, что нужно от проекта, как мерить | Перед настройкой и тюнингом |
| [docs/DESKTOP.md](../DESKTOP.md) | Tauri, трей, профили, PWA, диагностика | Для desktop |
| [docs/PARITY.md](../PARITY.md) | Матрица паритета с DSH Desktop | Для планирования паритета |
| [docs/LSP.md](../LSP.md) | Конфиг LSP, инструменты, ограничения | Для навигации по коду |
| [docs/formal/](../formal/README.md) | TLA+ модели и Anneal/Lean-верификация решающего ядра approvals | Перед изменением протоколов/политики |
| [docs/TECH-DEBT.md](../TECH-DEBT.md) | Реестр техдолга и приоритеты | Для планирования |
| [docs/LIMITATIONS.md](../LIMITATIONS.md) | Честные ограничения: что могу, чего не могу, что нужно от пользователя | Перед принятием решения |
| [docs/adr/](../adr/README.md) | Architecture Decision Records 001–051 | При изменении контрактов |

---

## 5. Оценки верхнего уровня

Оценки в **идеальных инженерных днях** (1 день = 6–8 часов чистой работы), календарь = ИД / 3,5 в неделю + 15 % буфер (≈60–75 % загрузки с агентной поддержкой).

| Этап | Содержание | Идеальные дни | Календарь |
|---|---|---|---|
| M0 | Каркас: workspace, CI, конфиг, CLI, логи | 3–5 | 1–1,5 нед |
| M1 | LLM-слой, headless-чат, журнал сессий, replay | 10–16 | 3–4 нед |
| M2 | Инструменты, агентный цикл, approvals, TUI | 15–20 | 4–6 нед |
| M3 | Промпт, resume/fork, поиск, compaction, skills | 10–15 | 3–4 нед |
| M4 | MCP, web, jobs, субагенты | 10–15 | 3–4 нед |
| **T1 итого** | | **48–70** | **4–6 мес** |
| M5 | Песочница, плагины, композиция конфигов | 15–25 | 4–7 нед |
| M5b | Совместимость npm/Cordis (runtime pack, шим, conformance) | 12–18 | 3–5 нед |
| M6 | Server API, Web UI, SDK | 15–25 | 4–7 нед |
| **T2 итого** | | **90–138** | **7–11 мес** |
| M7 | Паритет: workflows, расписания, teams, LSP, CUA, desktop | 84–145 | 7–11 мес |

Погрешность оценок: **±50 %** до завершения M1, дальше ±25 %.

---

## 6. Критерии успеха

1. **Ежедневная пригодность:** агент проходит сценарий «прочитай задачу → найди код → измени → прогони тесты → покажи diff» без ручного вмешательства, с approvals на записи.
2. **Детерминизм:** любой прогон воспроизводится из кассеты (записанного потока LLM) байт-в-байт на уровне журнала сессии.
3. **Безопасность:** ни одна запись/команда не выполняется без политики; sandbox escape suite зелёный на документированном уровне enforcement; секреты не попадают в логи.
4. **Расширяемость:** новый инструмент — один крейт + регистрация, без правки ядра; новый провайдер — один адаптер.
5. **Производительность:** время до первого токена < 1 с поверх провайдера; оверхед harness на turn < 50 мс (p95), кроме вызовов модели.

---

## 7. Глоссарий

| Термин | Значение |
|---|---|
| **Turn** | Один пользовательский ход: от входа до момента, когда агенту больше нечего делать. |
| **Step** | Один запрос к модели + все инструменты, вызванные в нём. Turn = 0..N шагов. |
| **Seam (шов)** | Заменяемая способность: объявление интерфейса + провайдер + потребитель. |
| **Session log** | Append-only журнал событий сессии — источник контекста для модели. |
| **Approval** | Одноразовое подтверждение пользователем опасного действия. |
| **Profile / bundle** | Композиция плагинов: профиль — именованный набор, бандл — поставляемый набор строк конфигурации. |
| **Skill** | Каталог с `SKILL.md`, подгружаемый в контекст по требованию. |
| **Reasoning effort (уровень)** | Локальное имя бюджета рассуждения (`off`…`max`), которое выбирает пользователь; хранится как `model.reasoning_effort` в `config.yaml`. |
| **Provider default** | Пустой уровень: ключ убирается, запрос уходит без reasoning-параметра — решает провайдер модели. |
| **Wire value (значение провайдера)** | То, что стоит справа от уровня в `models.yaml` (`reasoning_efforts.<level>`), например `high` или `max`; именно оно уходит в запрос, без ремапа. |
| **Offered levels** | Объявленные моделью уровни: только они показываются в селекторе и валидируются API; нет метаданных — нет контрола. |

---

## 8. Быстрый старт

```sh
cargo build
./target/debug/dshr --version
./target/debug/dshr doctor
./target/debug/dshr config show --schema

# живой прогон: нужен DSH_DEEPSEEK_TOKEN или DEEPSEEK_API_KEY
./target/debug/dshr run "Explain the repository layout"

# с инструментами и авто-approval (осторожно: разрешает bash)
./target/debug/dshr run --danger "Create hello.txt and read it back"

# интерактивный TUI
./target/debug/dshr tui
./target/debug/dshr prompt

# workflow и team из .dshr/workflows / .dshr/teams
./target/debug/dshr run --danger "use workflow review with input '.'"
./target/debug/dshr run --danger "use team release"

# расписания
./target/debug/dshr schedule add --name nightly --cron "0 0 2 * * *" --prompt "Run nightly checks"
./target/debug/dshr schedule run-due

# сервер + Web UI
./target/debug/dshr serve --port 55678
# открыть http://127.0.0.1:55678 — loopback-сессия авторизуется cookie автоматически

# плагины (MCP)
./target/debug/dshr plugin add fs --command npx --arg -y --arg @modelcontextprotocol/server-filesystem --arg .
./target/debug/dshr plugin list

# сессии
./target/debug/dshr sessions fork <id> --at 5
./target/debug/dshr sessions rewind <id> --turn 1
./target/debug/dshr sessions search "hello" --json

# офлайн-прогон по кассете
./target/debug/dshr run --cassette cassette.json "hi"

# dedicated workspace для OS-песочницы (Windows AppContainer):
# git-клон или копия без target/node_modules, исходный репозиторий не трогается
./target/debug/dshr sandbox create ~/src/project
./target/debug/dshr sandbox list

# сессии
./target/debug/dshr sessions list
./target/debug/dshr sessions show <session-id>
./target/debug/dshr sessions export <session-id> --format markdown
```

Дерево:

```text
crates/core           ids, DshrError, redaction
crates/config         слои defaults < profile < user < patch
crates/llm            Message/StreamChunk/SSE/assembler/provider trait
crates/llm-deepseek   Anthropic Messages (DeepSeek)
crates/llm-openai     OpenAI-compatible (RouterAI и др.)
crates/llm-mock       cassette replay + mock SSE server
crates/session        события, derive_messages, проекции
crates/session-jsonl  append-only JSONL, repair, export
crates/tools          registry + read/write/edit/glob/grep/bash/todo/present
crates/agent          turn/step loop, approvals, observers
crates/prompt         секции промпта, AGENTS.md, детерминизм
crates/skills         discovery, каталог, skill tool
crates/compaction     оценка токенов и суммаризация
crates/mcp            MCP stdio-клиент и адаптеры инструментов
crates/jobs           фоновые процессы и job_* инструменты
crates/sandbox        политика, Seatbelt и Landlock
crates/server         HTTP/SSE API, JSON-RPC и встроенный UI
crates/workflow       YAML-DAG шагов через субагентов
crates/team           общая доска задач и конкурентные воркеры
crates/schedule       durable cron-расписания
crates/search         FTS5-индекс сессий
crates/wasm           WASM-плагины
crates/acp            ACP v1 stdio-сервер
crates/i18n           TUI ru/en
crates/sdk            типизированный HTTP/SSE клиент
crates/office         docx/xlsx/pptx
crates/browser        headless Chrome CUA
crates/lsp            LSP-клиент и инструменты навигации
crates/tui            ratatui terminal UI
crates/web            Leptos CSR web UI — fallback `/legacy` (trunk); official React shell assets — crates/server/assets/next
crates/desktop        Tauri v2 desktop shell over dshr serve
crates/cordis         JS/npm plugin sidecar (Cordis prototype)
crates/cli            run, tui, prompt, sessions, doctor, config show
.github/workflows     fmt, clippy, nextest, deny, coverage
docs/adr              001–047
```

## 9. Что дальше

Текущий пост-паритетный backlog (P0/P1) — [POST-PARITY](POST-PARITY.md):
settings Account/General (✅ раунды 193, 198) / Agent presets (✅ раунд 194), версии/обновления
плагинов (✅ раунд 195), queue/plan docks (✅ раунд 192), auto review
(✅ раунд 196), PDF/произвольные вложения (✅ раунд 197), desktop updater (✅ раунд 199).
macOS-подпись и нотаризация включаются секретами; без них `.app` собирается с ad-hoc-подписью.

После паритета (раунды 200–215): очередь follow-up'ов персистится и
исполняется **сервером** (переживает reload/рестарт, порядок и элементы
редактируются), поиск/переименование/удаление сессий, экспорт транскрипта в
Markdown, копирование сообщения, палитра `Cmd/Ctrl+K`, черновики composer'а и
вставка файлов из буфера. Host-сервисы `llm` (NDJSON-стрим), read-only `conversation`,
`sessionPersistence`/`sessionQuery`, `jobs`, `agentPresets`,
`agentDefaultModel`, `pluginPackages`, `workspaceRegistry` реализованы;
`credentials`/`approval` остаются fail-closed, client-side сервисы
(`attachments`/`inputTriggers`/`directoryPicker`/`connection`) sidecar не
эмулирует.

Закрыто в раунде 116: первый релиз `v0.1.0` и GHCR-tap — бутылки в GHCR, tap
`maximusmakarov/homebrew-dshr`, `brew fetch` проверен
([RELEASE §Tap](../RELEASE.md#tap)).

**Осталось (решения владельца / принятые границы, не открытый долг):**
1. Cordis-совместимость: runtime pack, собственный pnpm-совместимый резолвер/CAS/lock, lifecycle-политика (только opt-in), native addons opt-in, мутирующий `configEditor` (слои/ревизии/миграции), thread/projections и client runtime (C-full в объёме local owner-scope parity; 38 официальных ui-пакетов, официальный React-shell по умолчанию) закрыты — conformance n=11 ([CONFORMANCE](../CONFORMANCE.md)); принятые границы — pnpm-менеджер upstream (CLI-эквивалент), per-agent skills, client-only сервисы (`attachments`/`inputTriggers`/`directoryPicker`/`connection`), 29 reference-пакетов с решениями владельца, golden-diff — ручной; официального индекса DeepSeek нет, HTTP/lifecycle только opt-in, подпись B1/B2 не планируется — [docs/COMPATIBILITY-GAPS.md](../COMPATIBILITY-GAPS.md), [docs/FULL-PARITY-PLAN.md](FULL-PARITY-PLAN.md) и [docs/TECH-DEBT.md](../TECH-DEBT.md).
2. Desktop: трей и автообновление ✅ раунд 199 (бандл `.app` собирается); NSIS-установщик для Windows собирается в релизе и описан в [docs/WINDOWS.md](../WINDOWS.md); Windows-сборки подписываются Authenticode при заданных секретах; дифференциальные обновления отложены владельцем.
3. Windows: AppContainer закрыт и проверен на реальной Windows 11 VM (раунды 342–346); прямой запуск на очень большом дереве остаётся документированной границей — поддерживаемый путь `dshr sandbox create`.
4. `web_fetch`-дистилляция — гипотеза с гейтом в Deferred, не долг: переоткрывать только по `scripts/web-fetch-distill-gate.py` на реальном трафике.

Открытых строк кода в [TECH-DEBT](../TECH-DEBT.md) нет; внешних блокеров нет — решения B1/B2 и закрытия B3/B4/B7 в [COMPATIBILITY-GAPS](../COMPATIBILITY-GAPS.md).

Критерии выхода — [docs/PLAN.md §5](PLAN.md#5-фазы), задачи — [docs/ROADMAP.md](ROADMAP.md).
