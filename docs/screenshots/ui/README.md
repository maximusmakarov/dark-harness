Русский | [English](README.en.md)

# UI screenshot baselines

## Актуальная матрица (16.12.2026)

Снято `python3 scripts/web-e2e.py --screenshots <dir>` (детерминированный
loopback-индекс маркета, английский UI из `ui.language: en`). Для каждого
экрана — 1440×900 и 1280×800, тёмная и светлая темы:

- `dshr-settings-{1440,1280}-{dark,light}.png` — Settings → **General**:
  тема, язык (`ui.language`), credential onboarding, Enter-to-send,
  desktop update.
- `dshr-connection-{1440,1280}-{dark,light}.png` — Settings → **Connection**:
  server summary, project folder, credentials и режим сервера.
- `dshr-quality-{1440,1280}-{dark,light}.png` — Settings → **Quality**:
  эффективная модель/reasoning effort, лимиты `agent.*`, компакция,
  найденные `AGENTS.md` и skills, Save / Reset to defaults.
- `dshr-market-{1440,1280}-{dark,light}.png` — Plugins → **Market**: источник
  индекса, поиск, фильтры категорий и меток, сортировка, постраничный вывод,
  выбор версии и предупреждение об http-индексе.
- `dshr-market-confirm-1440-dark.png` — диалог подтверждения установки из
  Market: пакет, версия, источник, спецификация, реестр, коммит,
  предупреждение о lifecycle-скриптах и opt-in checkbox.

Матрица пересобирается вместе с `web-e2e`; в CI скриншоты не сравниваются
пиксельно, но `web-e2e` проверяет геометрию/состояния, а `check-doc-pairs` —
наличие пары RU/EN.

## Более ранние baseline-ы

`dshr-shell-1440-dark.png` — baseline после Phase 1/2 (DSH-токены,
AppFrame-сетка, sidebar, icons). Снято при 1440×900 с пустой сессией, тёмная
тема.

`dshr-shell-1440-light.png` — та же оболочка в светлой теме.

`dshr-chat-1440-dark.png` — Phase 3 start: markdown-ответ (heading, bold,
inline code, list), composer-карточка, turn-мета в шапке.

`dshr-settings-builtin-plugins-1440-dark.png` — Built-in plugins section с
тумблерами установленных плагинов и сгенерированной страницей настроек
плагина.

`dshr-settings-models-1440-dark.png` — Models внутри нового overlay.

`dshr-plugins-1440-dark.png` — DSH-style Plugins page: Discover/Installed/
Built-in tabs, карточки, поиск и переключатели.

Эталонные скриншоты DSH снимаются вручную по чек-листу
[UI-PARITY-MATRIX](../../UI-PARITY-MATRIX.md) и кладутся рядом с префиксом
`dsh-`. В CI они не сравниваются с dshr пиксельно; после каждого этапа
фиксируется новый dshr-baseline и проверяются геометрия/токены в
`scripts/web-e2e.py`.

`dshr-slash-modes-1440-dark.png` — slash-меню режимов Plan/Coding/Question/
Orchestration с ролями, правами и активным chip в composer.

`dshr-access-levels-1440-dark.png` — access dropdown: Read only, Workspace
write, Full access (disabled without --danger), Auto review EXP.

`dshr-desktop-1280-dark.png` — Tauri desktop на macOS: тот же shell, mode/
access chips и DSH-настройки; окно 1280×860.

`dshr-full-access-confirm-1440-dark.png` — risk gate перед включением Full
access: предупреждение, обязательный checkbox и disabled confirm.

`official-shell-1280-dark.png` — C-full official shell
(`/conversation-probe?demo=shell`): официальные `ui-layout`/`ui-sidebar`/
`ui-conversation`/`ui-chat` — brand, New Session, header и composer;
данные — in-memory demo-сессия (раунд 421).

## Бренд

С 20.12.2026 знак и иконки Dark Harness — Rust Edition: оранжевая шестерня с H.
См. [презентационный лист](../../../branding/dark-harness/00-presentation.png) и
[branding/dark-harness](../../../branding/dark-harness/README.md). Скриншоты,
снятые ранее, могут показывать прежний знак как исторический baseline.
