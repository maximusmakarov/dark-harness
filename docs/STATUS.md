Русский | [English](STATUS.en.md)

# Текущий статус

**Снимок на 22.12.2026.** Это единственная страница актуального статуса.
Исторические планы, журнал раундов и старые ревью — в
[history/README.md](history/README.md); они не являются текущим состоянием.

## Сводка

- Версия **0.3.0**. Rust-реализация harness для агентного кодинга: CLI/TUI,
  HTTP/SSE Web UI, desktop и ACP; модель приходит извне.
- Функциональный паритет с DSH 0.2.2-rc.3 по основным сценариям закрыт;
  C-full принят в объёме local owner-scope parity. **21.12.2026:** UX-паритет
  с DSH 0.3.0-rc.4 по R1 (правая панель файлов и preview, «/»-меню, Full
  access/unknown/MCP) принят — [отчёт t10](plans/2026-12-20-parity-integration.md).
  Детали: [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md), [PARITY](PARITY.md).
- **21.12.2026:** одиночный клик по файловым ссылкам в чате открывает файл в
  правой панели, закрытие панели не перехватывается fixed-toolbar'ом —
  [отчёт t5](plans/2026-12-21-filelink-integration.md).
- **22.12.2026:** TLA+ покрывает TurnDelivery, MarketInstall и SettingsWrite
  (10 пар, 16 негативных контролей + 20 witnesses, фиксы F10–F13); вкладка
  «Настройки» повторяет официальную оболочку DSH 0.3.0-rc.4; починены магазин
  плагинов (negative cache/Retry/честная установка) и задержки/пропуски ответа
  (бюджет 167.05 s ≤ 180 s, cancel, heartbeat, turn_end на всех путях) —
  [отчёт t11](plans/2026-12-22-final-integration.md).
- Открытых строк кода нет. Остались принятые границы и решения владельца —
  [LIMITATIONS](LIMITATIONS.md), [TECH-DEBT](TECH-DEBT.md).
- Последний подтверждённый зелёный CI для кода — run `50533105292` на
  `ca67ccc`, 10/10 jobs. Docs-only коммиты не меняют этот статус.

## Свежие приёмки

| Дата | Проверка | Результат |
|---|---|---|
| 22.12.2026 | Финальная интеграция (t11 INT): TLA+, Settings как DSH 0.3.0-rc.4, магазин, задержки ответа | **PASS**; TLC 10/10, negative 16+20, cargo 318 passed/0 failed, desktop check exit 0, e2e 490/490, doc pairs 158, vendor clean; `dist/dshr`, `dist/dshr.app`, `target/debug/dshr` пересобраны, `/Applications/Dark Harness.app` установлен — [отчёт](plans/2026-12-22-final-integration.md) |
| 21.12.2026 | Одиночный клик по файловым ссылкам в чате (t5 INT): открытие файла в правой панели, закрытие панели | **PASS**; e2e 392/392, server 213, desktop check, probe installed 9/9, doc pairs 148 — [отчёт](plans/2026-12-21-filelink-integration.md) |
| 21.12.2026 | Паритет с DSH 0.3.0-rc.4 (t10 INT): правая панель и форматы, «/»-меню, Full access | **PASS**; server 213 + kernels 46 + agent 8, e2e 352/352, desktop check — [отчёт](plans/2026-12-20-parity-integration.md) |
| 19.12.2026 | Интерактивный macOS Desktop GUI через CUA | **15/15**; найден и исправлен краш смены языка — [отчёт](reports/macos-gui-2026-12-19.md) |
| 19.12.2026 | B8: Windows Server 2019 x64, non-elevated | **passed**; 18/18 Windows sandbox — [отчёт](reports/b8-native-2026-12-19.md) |
| 12.11–14.12.2026 | живой DeepSeek-провайдер и OAuth | [PROVIDER-VERIFICATION](PROVIDER-VERIFICATION.md), [DESKTOP](DESKTOP.md) |

## Объём macOS GUI

Проверена изолированная debug-сборка `dshr-desktop` в чистом temp `DSH_HOME`:
RU/EN onboarding, Settings, Plugins, Market, access chip, Full access
risk gate + acknowledgment + persistent banner + revert, живое RU↔EN.
Не проверялись модельный chat-ход (ключ не вводился), полный набор команд
tray-меню и DevTools-консоль. Подробности и границы —
[отчёт](reports/macos-gui-2026-12-19.md). Эта проверка закрывает границу
`macOS interactive GUI`, но не заменяет полный live-прогон всех функций desktop.

## Известные границы

- Low G1 (`doctor` stale при чужом per-run ACE) — неблокирующий остаток.
- Принятые границы C-full/compat-hardening, Deferred и решения владельца —
  [TECH-DEBT](TECH-DEBT.md), [LIMITATIONS](LIMITATIONS.md).
- Внешние блокеры и доказательства по подсистемам — [COMPATIBILITY-GAPS](COMPATIBILITY-GAPS.md).

## Куда смотреть

- [README](../README.md) — входная точка и быстрый старт.
- [DESKTOP](DESKTOP.md), [WINDOWS](WINDOWS.md), [INSTALL](INSTALL.md),
  [CONFIG](CONFIG.md) — рабочие руководства.
- [reports/](reports/) — отчёты приёмки и живые прогоны.
- [CHANGELOG](../CHANGELOG.md) — изменения по версиям.
- [history/README.md](history/README.md) — архив планов, раундов и ревью.
