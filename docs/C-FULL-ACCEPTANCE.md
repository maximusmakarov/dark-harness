# Приёмка C-full

Статус: **частично; исходное ядро C-full проверено, расширенный
owner-scope parity не завершён.** Этот файл фиксирует доказательства и
точные оставшиеся пробелы; он не объявляет работу завершённой.

## Подтверждённые доказательства

- `vendor-ui-smoke.mjs`: 349 экспортов официальных примитивов под React 19.
- `plugin-smoke`: **116/116** (conformance n=11, chain owner-renderer, official ui-chat active in the shell,
  `inputActions.setDraft`/`submit`, Shiki/KaTeX, проверки безопасности).
- `audit-unwraps.py`: production=0; `repo-hygiene.py`: clean;
  `check-runtime-assets.sh`: OK.
- Загрузчик: DSH-совместимый `__ModuleLoader__`, `require.async`, `deps`,
  ленивые Shiki-грамматики; ручного шима примитивов в runtime нет.
- Runtime: официальные `@deepseek-ai/dsh-client-ui-react` (React 19),
  `ui-primitives`, `ui-theme` (CSS + runtime), `ui-slots`, `ui-renderer`,
  `ui-session`, `ui-layout`, `ui-sidebar`, `ui-context-menu`, `ui-shortcuts`,
  `ui-responsive`, `ui-workspace` (probe), `ui-conversation` (probe) — все
  вендорены с LICENSE/checksums и `THIRD_PARTY_NOTICES.md`.
- Разделение runtime: plugin-кадры получают base tier; `/next` — shell tier;
  conversation probe имеет собственный `/probe-runtime.js`.
- Официальные shell-probes: layout + conversation engine монтируются;
  изолированные сервисы workspace и conversation предоставляются.
- Безопасность: Host `X-Frame-Options: DENY`, plugin `frame-ancestors 'self'`,
  `'unsafe-eval'` только за флагом `--allow-unsafe-eval`, same-origin ассеты,
  официальная санитизация MarkdownText.

## Статус ответов владельца (Q1–Q14)

| Q | Ответ | Статус |
|---|---|---|
| Q1 | все `ui-*` | **частично**: большинство design-system/ui-пакетов вендорены и применены; `ui-chat` **активируется** в official shell (state 2), регистрация/рендер view — следующий шаг; `ui-session-status`, полный sidebar/workspace — в ожидании |
| Q2 | визуальный паритет | **частично**: официальные layout/sidebar/theme/conversation; скриншотного gate паритета нет; `ui-chat` отсутствует |
| Q5 | React 19 | **готово** (официальный `ui-react`) |
| Q6 | host-сервисы как в DSH | **частично**: sessions/theme/locale/shortcuts/contextMenus/responsive/workspace/conversation; `connection`/`remote`/`sidebarRight`/`fileDrag`/`sessionStatus` — заглушки |
| Q7 | config/thread parity | **не сделано** |
| Q8 | платформы Tauri 2 | зафиксировано; загрузчик не использует Chromium-only API |
| Q9 | безопасность | готово: XFO/frame-ancestors, opt-in unsafe-eval, same-origin, санитизация |
| Q10 | бюджеты | guardrail зафиксирован; разделение runtime реализовано |
| Q11 | приёмка | plugin-smoke 114/114 + conformance; визуальный smoke не блокирующий |
| Q12 | лицензии | `THIRD_PARTY_NOTICES.md`; MIT-лицензии вендорены |
| Q13 | i18n/темы | light/dark токены готовы; английская локаль |
| Q14 | порядок | A/B готовы; C частично (conversation/workspace probes); E в ожидании |

## Оставшаяся работа (по порядку)

1. `ui-chat` apply: разобрать порядок apply/`connection.state` и
   зарегистрировать chat view; затем sidebar/workspace в официальном shell.
2. `ui-session-status` (нужен клиент API-gateway) и остальные host-сервисы
   (`connection`, `remote`, `sidebarRight`, `fileDrag`).
3. Интеграция sidebar/workspace в официальном shell (inject/scope).
4. Config engine / thread model parity (E).
5. Полный визуальный паритет и опциональный скриншотный gate.

## Как проверять

```bash
cargo test -p dshr-cordis --test bridge
python3 scripts/plugin-smoke.py --binary target/debug/dshr
bash scripts/check-runtime-assets.sh
python3 scripts/audit-unwraps.py --check
python3 scripts/repo-hygiene.py --check
```

## Финальная верификация (раунд 58)

```
plugin-smoke                    114/114
cargo test -p dshr-cordis --test bridge   ok
vendor-ui-smoke.mjs             349 exports, exit 0
test-web-fetch-distill-gate.py  OK
check-runtime-assets.sh         OK
audit-unwraps.py                production=0
repo-hygiene.py                 clean
```

Исходное ядро C-full проверено. Расширенный owner-scope parity
(Q1/Q2/Q6/Q7) остаётся отдельным треком: официальный `ui-chat` apply всё ещё
падает (state 3 при всех удовлетворённых injects), `ui-session-status`
требует клиент API-gateway, sidebar/workspace в shell требует фикса
inject/scope, config/thread parity не начат.

По Q14 ревьювера: резать parity нельзя за счёт загрузчика или SlotMap —
они остаются проверенным фундаментом выше.
