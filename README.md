Русский | [English](README.en.md)

# Dark Harness — независимая Rust-реализация концепции DeepSeek Harness

**Текущий статус — [docs/STATUS.md](docs/STATUS.md).** Версия 0.3.0:
функциональный паритет с DSH 0.2.2-rc.3 закрыт, native B8 и интерактивный
macOS GUI пройдены 19.12.2026, последний подтверждённый CI main зелёный.

Dark Harness — локальный harness для агентного кодинга на Rust. Он не модель:
провайдер подключается извне (DeepSeek API, OpenAI-совместимый endpoint или
локальный инференс). Бинарь — `dshr`; исторические идентификаторы `dshr-*`,
`DSHR_*` и `~/.dshr` сохранены. Это независимая реализация концепции
DeepSeek Harness, а не его порт — см. [IMPROVEMENTS](docs/IMPROVEMENTS.md) и
[ATTRIBUTION](docs/ATTRIBUTION.md).

## Возможности

- Агентный цикл turn/step, approvals, субагенты, общий бюджет токенов.
- Журнал сессий: resume, fork, rewind, поиск, экспорт и компакция.
- Инструменты: файлы, shell, web, MCP, LSP, Office, browser/CUA, worktrees.
- Песочница: macOS Seatbelt, Linux Landlock + seccomp, Windows AppContainer.
- Cordis sidecar, WASM-плагины, npm-резолвер, official bundles и market.
- Workflows, agent teams, durable schedules, HTTP/SSE API, ACP v1, SDK.
- TUI/CLI, Web UI с официальным React-shell и desktop-оболочка Tauri.
- Двуязычный интерфейс ru/en; документация — парные `*.md` и `*.en.md`.

## Быстрый старт

```sh
cargo build
./target/debug/dshr --version
./target/debug/dshr doctor

# живой прогон: нужен DSH_DEEPSEEK_TOKEN или DEEPSEEK_API_KEY
./target/debug/dshr run "Explain the repository layout"

./target/debug/dshr tui
./target/debug/dshr serve --port 55678
```

Установка и сборка — [docs/INSTALL.md](docs/INSTALL.md) и
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). Desktop:
[docs/DESKTOP.md](docs/DESKTOP.md), Windows: [docs/WINDOWS.md](docs/WINDOWS.md).

## Документация

- [docs/STATUS.md](docs/STATUS.md) — текущий статус и свежие доказательства.
- [docs/LIMITATIONS.md](docs/LIMITATIONS.md) — границы применимости и риски.
- [docs/COMPATIBILITY-GAPS.md](docs/COMPATIBILITY-GAPS.md) — разрывы и доказательства паритета.
- [docs/TECH-DEBT.md](docs/TECH-DEBT.md) — открытые границы и решения владельца.
- [docs/reports/](docs/reports/) — отчёты приёмки; [docs/adr/](docs/adr/README.md) — ADR.
- [docs/history/README.md](docs/history/README.md) — архив планов, раундов и старых ревью.
- [CHANGELOG.md](CHANGELOG.md) — изменения по версиям.
- [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md), [LICENSE](LICENSE).

## Проверка

`cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`
и Python-гейты из [DEVELOPMENT.md](docs/DEVELOPMENT.md); матрица CI — в
[.github/workflows/ci.yml](.github/workflows/ci.yml). Последние приёмочные
отчёты — в [docs/reports/](docs/reports/), история проверок — в
[CHANGELOG.md](CHANGELOG.md).

## Происхождение и лицензия

Проект вырос как независимое переосмысление DeepSeek Harness; подробности —
[ATTRIBUTION](docs/ATTRIBUTION.md). Код распространяется по [MIT](LICENSE);
лицензии сторонних компонентов — [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
