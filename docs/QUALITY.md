Русский | [English](QUALITY.en.md)

# Качество ответов «из коробки»

Dark Harness — harness, а не модель: качество ответа складывается из выбранной модели, системного промпта и контекста, инструментов, проверки результата и лимитов. Эта страница описывает, что уже включено при установке с нуля (без `config.yaml`) и что нужно добавить со стороны проекта, чтобы harness работал качественно.

## Что уже включено по умолчанию

- **Рабочие правила в системном промпте**: опираться на прочитанные файлы и результаты инструментов, не выдумывать факты/пути/API, прямо говорить о неизвестном, использовать специализированные инструменты вместо bash для файлов, проверять изменения после правок и отчитываться о проверке, строго следовать формату/языку/длине ответа, исправлять причину ошибки инструмента вместо повторения того же вызова, планировать многошаговую работу через `todo`.
- **Режимы (presets)** `plan`, `coding`, `question`, `orchestration` добавляют ролевые инструкции: план с рисками и проверкой, минимальные изменения с верификацией, ответы со ссылками на файлы и честным «нет в workspace», декомпозиция с критериями проверки для субагентов.
- **Рассуждение модели**: для DeepSeek Flash/Pro при незаданном `model.reasoning_effort` используется `high`; явно `off`/`low`/`max` перекрывает, пустая строка `""` — дефолт провайдера. Другие модели без уровней reasoning получают дефолт провайдера. В веб-UI пункт «По умолчанию» выбирает этот дефолт harness (для DeepSeek — `high`).
- **Лимиты и инструменты**: 4096 выходных токенов на запрос (run/tui/serve/acp/schedule), 16 шагов в CLI (serve — 64, чтобы длинные веб-сессии не обрывались; если `agent.max_steps` задан в конфиге, берётся он), `tools.output_limit_chars = 30000` (большие выводы уходят в spill-файл), компакция при 100k токенов, набор встроенных инструментов read/glob/grep/edit/apply_patch/write/bash/todo/ask_user/present/subagent/workflow/team/schedule и песочница. **Эффективные** `agent.*` и `tools.output_limit_chars` читаются из merged-конфига (`defaults → profile → bundles → user → patches`) — одинаково в CLI (`run`/`tui`/`acp`/`schedule`) и в `serve`; ACP применяет `agent.compaction` к сессии, а `serve` перечитывает merged-конфиг на каждом ходу, поэтому правки profile/bundle/user применяются без перезапуска (явные `serve --max-steps/--max-tokens` перекрывают конфиг). В веб-UI и десктопе лимиты и компакция живут в **Settings → Quality** и пишут user-слой `config.yaml`.
- **Навыки и инструкции проекта**: `AGENTS.md` (глобальный `~/.dshr/AGENTS.md` и проектные) и skills из `~/.dshr/skills` / `.dshr/skills` подключаются в промпт автоматически.

## Раздел Quality в Settings

**Settings → Quality** (веб-UI, открывается в десктопе кнопкой **App settings…**) показывает эффективные значения и позволяет менять их без перезапуска:

Скриншоты экрана (1440×900 и 1280×800, тёмная и светлая темы):
[dshr-quality-1440-dark.png](screenshots/ui/dshr-quality-1440-dark.png),
[dshr-quality-1280-light.png](screenshots/ui/dshr-quality-1280-light.png);
вся матрица — в [docs/screenshots/ui/README.md](screenshots/ui/README.md).

- активная модель/маршрут и **reasoning effort** с источником (`set in Models`, `recommended default` или `provider default`);
- `max_steps`, `max_tokens`, `output_limit_chars`, `compaction.threshold_tokens`, `keep_last_turns`, `max_summary_tokens`;
- кнопки **Save** и **Reset to defaults** (сброс удаляет переопределения из user-слоя и возвращает значения profile/bundle или дефолты `serve`);
- список найденных `AGENTS.md` и skills с путями — файлы читаются с диска на каждом ходу, редактируются в вашем редакторе.

Ответы API несут `revision`; **Save/Reset** отправляют прочитанную ревизию (`expected_revision`), а устаревшая получает `409`. UI тогда перечитывает эффективные значения и предлагает сохранить ещё раз — правка из другой вкладки не перетирается молча (Quality и UI General делят одну ревизию `config.yaml`).

Провайдер и модель задаются в одном месте — `config.yaml` (секция `model`): нативное окно десктопа и веб-UI **Models** пишут в один и тот же файл, а `desktop.env` хранит только креденшелы. Старые `DSHR_DESKTOP_PROVIDER/MODEL` из `desktop.env` мигрируются в `config.yaml` при старте.

## Что нужно от пользователя для роста качества

- **Доступ к модели**: `DSH_DEEPSEEK_TOKEN` (аккаунт) или `DEEPSEEK_API_KEY` (API), либо совместимый маршрут; проверьте `dshr doctor`. Без ключа harness не отвечает.
- **`AGENTS.md` в проекте** — самый сильный рычаг: команды сборки/тестов/линта, правила стиля, границы изменений, известные ловушки. Модель увидит его в каждом ходе.
- **Проверяемое окружение**: тесты/линтер/сборка должны реально работать в workspace и в песочнице; для bash сеть по умолчанию закрыта (нужен явный доступ, если задача требует сети).
- **Skills для повторяемых процедур** — рецепты для типовых задач (например, как выпускать релиз или чинить конкретный модуль).
- **Права и approvals**: `workspace-write` по умолчанию; для автономных прогонов — `--danger`/Auto approve осознанно; для плана/вопроса — read-only.
- **Адекватные лимиты**: если задача большая, увеличьте `--max-steps`/`--max-tokens` или `--max-total-tokens`; смотрите `max_steps_reached`/`max_tokens_stop` в live-отчёте.
- **Выбор модели**: Flash — для рутины и массовых задач; для сложного анализа/ревью можно переключиться на `deepseek-v4-pro`, оставив Flash исполнителем.

## Пример настройки

```yaml
model:
  provider: deepseek-account
  name: deepseek-flash
  reasoning_effort: high   # off | low | high | max; не задано = high для DeepSeek
agent:
  max_steps: 16            # не задано = 16 (serve — 32); профиль/bundle тоже учитываются
  max_tokens: 4096         # на запрос
  compaction:
    threshold_tokens: 100000
    keep_last_turns: 2
    max_summary_tokens: 1024
```

Или разово: `dshr run --model deepseek-flash --max-steps 24 --max-tokens 8192 "..."`.

## Как измерить, что качество не упало

Живой eval вызывает реальную модель на 13 задачах (ответ, reasoning, формат, grounding, русский язык, инструменты, многошаговый фикс) и пишет `target/evals/live-report.json`:

```bash
cargo test -p dshr-cli --test evals -- --ignored --nocapture
DSHR_LIVE_ATTEMPTS=3 DSHR_LIVE_REASONING_EFFORT=high cargo test -p dshr-cli --test evals -- --ignored --nocapture
```

Смотрите `success_rate`, `categories`, `failure_counts`, `tool_error_rate`, `consistency`, токены и время ([метрики и переменные](../evals/README.md)). Кассетный набор (`cargo test -p dshr-cli --test evals`) должен оставаться 10/10 — он ловит регрессии harness без сети. Меняя промпт или дефолты, сравнивайте один и тот же набор и держите отдельные задачи, не подогнанные под модель. Тюнинг лимитов под конкретный прогон не заменяет проверку содержания.
