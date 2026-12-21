Русский | [English](2026-12-21-session-loop-auto-title.en.md)

# Разбор «зацикливания» сессии и авто-название (2026-12-21)

## Что показал журнал

Сессия `ses_01a2998d-07aa-732a-bdfc-6751c52f9be3`: **один** `user_message`
(17:02:47Z), один `turn_start`, 50 ответов ассистента, 90 **уникальных**
tool-вызовов (89 bash, 1 browser_open), 51 `llm attempt started` — все
`attempt=1`, без retry и ошибок. Это один длинный agent-turn: каждый
`tool_result` запускает следующий запрос к модели.

`max_steps` тогда был 64: после 50 шагов до жёсткого стопа оставалось 14.
В 20:05:03 локальное приложение `dshr-desktop` было закрыто; `turn_end` не
записан (на следующем запуске reconcile помечает turn interrupted).
Лишних сессий не создано.

## Исправления

1. **`session.auto_title` не срабатывал.** В `turn_api.rs` проверка
   `session.header.title.is_none()` стояла уже после того, как fallback из
   первого prompt записал заголовок. Признак `title_was_missing` теперь
   запоминается до fallback; LLM-заголовок может его заменить. Регрессия:
   `auto_title_replaces_the_first_prompt_fallback_after_the_first_turn`
   (`crates/server/tests/turn_delivery.rs`), перед фиксом тест красный.
   В `~/.dshr/config.yaml` включён `session.auto_title: true`.
2. **Ограничение длинной цепочки.** `dshr serve --max-steps` default 64 → 32
   (`crates/cli/src/serve_cmd.rs`); `--max-steps`/`agent.max_steps`
   переопределяют. Сообщение `turn.max_steps` уже объясняет, что отправить
   следующее сообщение или увеличить лимит.

## Проверка

- `cargo test -p dshr-server -p dshr-cli`: exit 0, 385 passed, 0 failed,
  1 ignored; новый auto-title тест зелёный.
- `web-e2e` на `target/debug/dshr`: 490/490, exit 0.
- Пересобраны `dist/dshr`, `dist/dshr.app`; `/Applications/Dark Harness.app`
  обновлён. `target/debug/dshr` sha256 `f6477a19…`, `dist/dshr` `c60a3aaa…`,
  установленный бинарь `dd860c90…`.
- `check-doc-pairs.py`: 159 pairs, 0 проблем.

Смысл «при выборе сессии автоматически перескакивать на новую сессию» пока не
определён — для него нужно уточнение пользователя.
