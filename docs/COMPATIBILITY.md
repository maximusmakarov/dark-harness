Русский | [English](COMPATIBILITY.en.md)

# Совместимость с DSH

Матрица возможностей текущего среза `dshr` (0.3.0) относительно DSH Desktop/CLI.
Это единственный лист статуса возможностей; техдолг и принятые границы —
[docs/TECH-DEBT.md](TECH-DEBT.md), паритет — [docs/PARITY.md](PARITY.md),
детали плагинов — [docs/PLUGINS.md](PLUGINS.md).

| Область | dshr | Статус |
|---|---|---|
| TUI | ratatui, стрим, tool-карточки, approvals | ✅ |
| Headless | `dshr run`, JSON output, cassettes | ✅ |
| HTTP/SSE + Web UI | axum, bearer, approvals, JSON-RPC, rate-limit, Leptos CSR | ✅ |
| Rust SDK | typed HTTP/SSE client | ✅ |
| ACP v1 | initialize/new/load/resume/close/prompt/cancel, permissions, fs, terminal, image/audio/resource, HTTP/stdio MCP | ✅ |
| Сессии | JSONL, resume, fork/rewind/title/search, LLM-заголовки, FTS5, импорт DSH v4 | ✅ |
| Промпт/AGENTS/skills/compaction | deterministic, discovery, compaction | ✅ |
| Инструменты | read/write/edit/apply_patch/glob/grep/bash/todo/ask_user/present | ✅ |
| MCP | stdio/HTTP tools/resources/prompts/sampling (GET-SSE), elicitation в stdio и HTTP | ✅ |
| Web | `web_fetch` SSRF, Brave search | ✅ |
| Jobs | background, output, kill | ✅ |
| Субагенты/workflows/teams | spawn, DAG, durable board | ✅ |
| Расписания | cron, run-due, daemon, lock | ✅ |
| LSP | hover/definition/references/diagnostics | ✅ |
| Office | docx/xlsx/pptx read/create | ✅ |
| CUA/browser | Chrome navigate/screenshot/click/type/eval | ✅ |
| WASM-плагины | wasmi core + wasmtime component/WIT, fuel, 64 MiB, sha256, Ed25519 при политике подписи | ✅ |
| npm/Cordis-плагины | sidecar (системный Node или runtime pack), host-половина, клиентская половина в sandboxed iframe; официальный design-system и React 19.3.1 вендорены; conformance n=11 | ⚠️ частично |
| Host HTTP-маршруты плагинов | exact/prefix/fallback/upgrade; auth-политика reference (`required`/`anonymous`/`deny`) + per-frame capability (ADR-052) | ✅ |
| OTel | OTLP/HTTP traces и metrics, GenAI semconv | ✅ |
| Песочница | macOS Seatbelt; Linux Landlock ABI v3 + seccomp, fail-closed без ABI v3 | ✅ |
| Windows sandbox | AppContainer по умолчанию, fail-closed при недоступности; CI-шаг блокирующий | ✅ |
| Desktop | Tauri v2 (loopback `dshr serve`) + PWA; macOS `.app`/DMG, Linux tar+deb, Windows zip + NSIS installer | ✅ |
| Дистрибутивы | архивы на 5 таргетов, SHA256SUMS, опциональная Ed25519-подпись, provenance, бинарная формула, bottles в GHCR + tap `homebrew-dshr` | ⚠️ подпись/нотаризация — решение владельца (личное использование) |
| Windows installer | NSIS per-user установщик `dshr-<version>-setup.exe` в релизе; тихая установка/удаление проверяются в CI; Authenticode-подпись при заданных секретах | ✅ |
| i18n | TUI/CLI ru/en; веб-UI — секция Models и часть оболочки; остальное на английском | ⚠️ частично |
| MCP OAuth | client-credentials + refresh токена | ✅ |

Обозначения: ✅ есть, ⚠️ есть с границами/частично, ❌ нет или не поставляется.

Проверка локально установленных DSH-плагинов (15.12.2026, arm64 macOS):
`dshmarket@1.88.1` устанавливается и регистрирует команду `cmd__dshmarket__find-plugin`;
`@nanmicoder/dsh-agent-teams@0.1.34` и локальный `@local/dsh-session-status` требуют
host-сервисы (`sessions`, `connection`, полноценный subagent-контракт), которых в dshr
нет, и пропускаются с предупреждением. Это граница C-full, а не регрессия 0.2.x.


Известные границы 0.2.1: клиентская совместимость Cordis-плагинов неполная
(C-full отложен), часть host-сервисов отсутствует; MCP/sidecar не в песочнице; npm lifecycle-скрипты плагинов не
глушатся; read-scope песочницы — весь диск; `--allow-unsafe-eval` ослабляет CSP
opt-in-кадров; Windows AppContainer по умолчанию; крупные деревья на Windows требуют
`dshr sandbox create`. Подробности — [LIMITATIONS](LIMITATIONS.md) и
[TECH-DEBT](TECH-DEBT.md).
