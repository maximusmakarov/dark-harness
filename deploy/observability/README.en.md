[Русский](README.md) | English

# dshr observability stack

Local stack for `dshr` metrics: OTel Collector receives OTLP/HTTP,
Prometheus scrapes it, Grafana shows the dashboard and alerts.

```
dshr ──OTLP/HTTP:4318──▶ otel-collector ──:8889──▶ Prometheus ──▶ Grafana
```

## Running

```sh
docker compose -f deploy/observability/docker-compose.yml up -d
```

Grafana: <http://localhost:3000> (anonymous admin), dashboard **dshr observability**.
Prometheus: <http://localhost:9090>, alerts — `deploy/observability/prometheus/alerts.yml`.

Run `dshr` with the endpoint:

```sh
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 dshr run "hello"
```

Metrics appear after the first turn.

## Metrics

| Metric (Prometheus) | Source | Purpose |
|---|---|---|
| `dshr_turns{outcome,provider}` | `dshr.turns` | counter of completed turns |
| `dshr_turn_duration_bucket` | `dshr.turn.duration` | p95/histogram of turn duration, ms |
| `dshr_tool_calls{tool,error}` | `dshr.tool.calls` | tool calls and errors |
| `dshr_tool_duration_bucket` | `dshr.tool.duration` | tool duration, ms |
| `gen_ai_client_token_usage_*{gen_ai_token_type,...}` | GenAI semconv | input/output tokens |
| `gen_ai_client_operation_duration_bucket` | GenAI semconv | model call duration, s |

## Alerts

| Alert | Condition |
|---|---|
| `DshrTurnErrorRate` | share of `outcome="error"` > 10% over 5m |
| `DshrToolErrorRate` | share of `error="true"` > 20% over 5m |
| `DshrTurnLatencyP95High` | p95 turn > 30s |
| `DshrModelLatencyP95High` | p95 model call > 30s |
| `DshrTokenBurnHigh` | input tokens > 5M/hour |
| `DshrMetricsMissing` | no `dshr_turns` for 15m |

Alerts are operational and do not replace session telemetry. Message and
prompt content does not go into metrics.

## Checking the configs

```sh
python3 -m json.tool deploy/observability/grafana/dshr-dashboard.json >/dev/null
docker run --rm -v "$PWD/deploy/observability/prometheus:/p" --entrypoint promtool \
  prom/prometheus:v3.0.1 check rules /p/alerts.yml
```
