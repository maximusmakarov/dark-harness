Русский | [English](TELEMETRY.en.md)

# Телеметрия (OpenTelemetry)

Трейсы и метрики экспортируются по OTLP/HTTP, если задан endpoint. Логи
остаются JSON в stderr; отдельного OTLP logs-канала нет.

```sh
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 \
OTEL_SERVICE_NAME=dshr \
RUST_LOG=info \
dshr run "hello"
```

## Переменные

- `OTEL_EXPORTER_OTLP_ENDPOINT` — общий endpoint (traces + metrics);
- `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` — только traces;
- `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` — только metrics;
- `OTEL_SERVICE_NAME` — имя сервиса (по умолчанию `dshr`);
- `RUST_LOG` — фильтр.

Endpoint’ы — единственный способ включить экспорт: без них провайдеры не
создаются, инструменты остаются no-op. Содержимое сообщений, промптов и
tool-результатов в атрибуты не попадает.

## Спаны

- `agent.turn` — `session_id`, `provider`;
- `tool.execute` — `tool`.

## Метрики

Собственные (в `crates/telemetry`):

| Метрика | Тип | Атрибуты |
|---|---|---|
| `dshr.turns` | counter | `outcome`, `provider` |
| `dshr.turn.duration` | histogram, ms | `outcome`, `provider` |
| `dshr.tool.calls` | counter | `tool`, `error` |
| `dshr.tool.duration` | histogram, ms | `tool`, `error` |

GenAI semantic conventions (OpenTelemetry):

| Метрика | Тип | Атрибуты |
|---|---|---|
| `gen_ai.client.token.usage` | histogram, `{token}` | `gen_ai.operation.name=chat`, `gen_ai.provider.name`, `gen_ai.request.model`, `gen_ai.token.type=input\|output` |
| `gen_ai.client.operation.duration` | histogram, s | `gen_ai.operation.name=chat`, `gen_ai.provider.name`, `gen_ai.request.model` |

Метрики не заменяют журнал сессии: `dshr.turns`/`dshr.tool.calls` — это
операционные счётчики, а не model-visible история.

## Сравнение с DeepSeek Harness Desktop

DSH использует **session telemetry** — отдельный поток OTel **logs**, а не
метрики: каждый canonical `SessionEvent` уходит в backend как запись
`session-log` с обязательной полосой redaction (`session-telemetry/record`).
Доставка по умолчанию выключена; `FEEDBACK_ONLY` отдаёт только префикс до
явного feedback-события, `FULL` — разрешённый полный поток. Записи ledger
дедуплицируются по `(session.id, format_version, seq)`; ops-записи
(`agent-error`/`shutdown`) идут отдельным каналом.

dshr сознательно не отправляет содержимое сессий: текущий слой — только
traces + content-free metrics. Если понадобится session-log upload, его нужно
делать как отдельный opt-in канал с redaction waterfall и feedback-гейтом,
а не расширять существующие счётчики.

## Дашборды и алерты

Готовый локальный стек — [deploy/observability](../deploy/observability/README.md):
OTel Collector (`add_metric_suffixes: false`), Prometheus, Grafana-дашборд и
алерты `deploy/observability/prometheus/alerts.yml`. Имена метрик в выражениях
совпадают с инструментами (`dshr_turns`, `dshr_tool_calls`,
`gen_ai_client_token_usage_*`), без автоматических `_total`/unit-суффиксов.

## Ограничения

- только traces/metrics, без OTLP logs и без session-log upload;
- нет семплирования и отдельных атрибутов модели/токенов в спанах;
- при недоступном коллекторе экспорт логируется, работа не блокируется;
- метрики процесса агрегируются SDK; точность зависит от интервала
  `PeriodicReader` (по умолчанию OTel SDK).
