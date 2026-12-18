Русский | [English](README.en.md)

# Eval-набор `dshr` (ROADMAP 2.12)

Десять детерминированных задач, которые проверяют не только «агент ответил», но и
фактический результат: вызван нужный инструмент, файл создан/изменён, журнал
консистентен. Модель не вызывается: ответы проигрываются из кассеты, поэтому
набор работает офлайн и в CI.

## Как устроена задача

`evals/tasks/NN-*.json`:

| Поле | Смысл |
|---|---|
| `id`, `title` | Идентификатор и человекочитаемое имя |
| `prompt` | Запрос пользователя (позиционный аргумент `dshr run`) |
| `files` | Файлы, создаваемые в чистом временном workspace до запуска |
| `calls` | Кассета: по одному элементу на каждый запрос к модели (`start` → `tool_use_start` / `text_delta` → `usage` → `done`) |
| `expect.stdout_contains` | Подстроки, обязанные быть в итоговом тексте ответа |
| `expect.files_contain` | Файлы и подстроки, которые обязаны появиться после прогона |
| `expect.files_absent` | Файлы, которых быть не должно |
| `expect.steps_max` / `tool_calls_max` | Жёсткие лимиты шагов агента и вызовов инструментов |
| `expect.tokens_max` | Бюджет «стоимости» задачи (usage из кассеты) |

## Метрики

На каждый прогон пишется `target/evals/report.json` (путь можно переопределить
через `DSHR_EVAL_REPORT`): по задаче — `ok`, `steps`, `tool_calls`, `tokens`,
`elapsed_ms`, причины падения; в `summary` — success rate, суммарные токены и
время. Гейт: **success rate = 100 %**, превышение лимитов шагов/токенов — падение
теста.

## Запуск

```bash
cargo test -p dshr-cli --test evals -- --nocapture
```

Добавление задачи — новый JSON-файл; менять код не нужно. `calls` можно записать
вручную или получить через `dshr run --record <file>`, затем вырезать из него
лишние вызовы.

## Живой eval качества ответов DeepSeek Flash

Кассетный набор выше модель не вызывает: он проверяет harness и ловит регрессии,
но не измеряет качество ответов модели. Для этого есть опциональный live-набор
`evals/live/tasks/*.json`: 13 задач без `calls` — факт из файла, reasoning,
строгий JSON, grounding (факт отсутствует — сказать `unknown`), ответ на русском,
инструменты read/grep/glob/write/edit/apply_patch/bash и многошаговый цикл
исправления. `dshr run --json --model deepseek-flash` вызывает реальный
провайдер, а проверки детерминированные (LLM-judge не используется).

Live-задачи идут через тот же раннер `crates/cli/tests/evals.rs`, но тест помечен
`#[ignore]`: обычный `cargo test` его не запускает (сеть и расход токенов).
Дополнительные поля `expect`: `stdout_not_contains` (ложные факты/запрещённый
текст), `stdout_matches` (regex), `tools_used` (выбранные инструменты),
`tool_errors_max` (ошибки инструментов из журнала). `tokens_max` у live-задач не
задан: реальный input включает системный промпт и схемы инструментов, бюджет
калибруется по первому прогону. `session.auto_title` в temp-home выключен, чтобы
не тратить отдельный LLM-вызов.

Запуск (ключ берётся из окружения или `.env`, как у `dshr`; в temp-home ключи не
пишутся — `DEEPSEEK_API_KEY` выбирает маршрут `deepseek-official`,
`DSH_DEEPSEEK_TOKEN` — `deepseek-account`):

```bash
cargo test -p dshr-cli --test evals -- --ignored --nocapture
```

Переменные: `DSHR_LIVE_ATTEMPTS` (1..=5, по умолчанию 1 — для оценки
стабильности), `DSHR_LIVE_FILTER` (подстрока id задачи), `DSHR_LIVE_TIMEOUT_SECS`
(180), `DSHR_LIVE_REASONING_EFFORT` (`off`/`low`/`high`/`max`; по умолчанию —
`high`, дефолт DeepSeek в harness), `DSHR_LIVE_MIN_SUCCESS_RATE` (если задан, тест падает ниже порога; по
умолчанию только отчёт), `DSHR_LIVE_EVAL_REPORT` (путь отчёта, по умолчанию
`target/evals/live-report.json`).

| Метрика | Смысл |
|---|---|
| `success_rate` | доля попыток, прошедших все проверки задачи (pass@1 по попыткам) |
| `categories` | success rate по типам задач: answer, reasoning, instruction, grounding, language, tool-use, multi-step |
| `failure_counts` | провалы по причинам: `answer` (ответ/инструкции), `grounding` (ложный факт), `artifact` (файлы), `tool-use`, `budget` (лимиты), `provider`, `timeout`, `error` |
| `consistency` | доля задач, пройденных во всех попытках (`consistent_tasks` / `tasks`) |
| `tool_errors` / `tool_error_rate` | ошибки инструментов из журнала (`ToolResult.is_error`) |
| `assistant_attempts` / `retry_rate` | ретраи провайдера (`AssistantAttempt` / (`AssistantMessage` + `AssistantAttempt`)) |
| `steps_avg`, `tool_calls` | эффективность агента |
| `tokens` | input, output, cache_creation, cache_read; `total = input + output` |
| `elapsed_ms` | время стены: total и avg |
| `max_steps_reached`, `max_tokens_stop` | упор в лимит шагов или выходных токенов |

## Покрытие

read, grep, glob, write, edit, apply_patch, bash, todo, subagent, многошаговый
цикл read → edit → bash. Это десять самых частых сценариев harness; каждая задача
несёт собственный бюджет токенов, поэтому рост «стоимости» ловится как регресс.
