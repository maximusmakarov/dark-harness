Русский | [English](README.en.md)

# dshr observability stack

Локальный стек для метрик `dshr`: OTel Collector принимает OTLP/HTTP,
Prometheus скрейпит его, Grafana показывает дашборд и алерты.

```
dshr ──OTLP/HTTP:4318──▶ otel-collector ──:8889──▶ Prometheus ──▶ Grafana
```

## Запуск

```sh
docker compose -f deploy/observability/docker-compose.yml up -d
```

Grafana: <http://localhost:3000> (anonymous admin), дашборд **dshr observability**.
Prometheus: <http://localhost:9090>, алерты — `deploy/observability/prometheus/alerts.yml`.

Запустите `dshr` с endpoint’ом:

```sh
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 dshr run "hello"
```

Метрики появятся после первого turn’а.

## Метрики

| Метрика (Prometheus) | Источник | Назначение |
|---|---|---|
| `dshr_turns{outcome,provider}` | `dshr.turns` | счётчик завершённых turn’ов |
| `dshr_turn_duration_bucket` | `dshr.turn.duration` | p95/гистограмма длительности turn’а, ms |
| `dshr_tool_calls{tool,error}` | `dshr.tool.calls` | вызовы инструментов и ошибки |
| `dshr_tool_duration_bucket` | `dshr.tool.duration` | длительность инструментов, ms |
| `gen_ai_client_token_usage_*{gen_ai_token_type,...}` | GenAI semconv | input/output токены |
| `gen_ai_client_operation_duration_bucket` | GenAI semconv | длительность model-call, s |

## Алерты

| Алерт | Условие |
|---|---|
| `DshrTurnErrorRate` | доля `outcome="error"` > 10% за 5m |
| `DshrToolErrorRate` | доля `error="true"` > 20% за 5m |
| `DshrTurnLatencyP95High` | p95 turn > 30s |
| `DshrModelLatencyP95High` | p95 model call > 30s |
| `DshrTokenBurnHigh` | input-токены > 5M/час |
| `DshrMetricsMissing` | нет `dshr_turns` 15m |

Алерты — operational, не заменяют session telemetry. Содержимое сообщений и
промптов в метрики не попадает.

## Проверка конфигов

```sh
python3 -m json.tool deploy/observability/grafana/dshr-dashboard.json >/dev/null
docker run --rm -v "$PWD/deploy/observability/prometheus:/p" --entrypoint promtool \
  prom/prometheus:v3.0.1 check rules /p/alerts.yml
```
