[Русский](TELEMETRY.md) | English

# Telemetry (OpenTelemetry)

Traces and metrics are exported via OTLP/HTTP if an endpoint is set. Logs
remain JSON on stderr; there is no separate OTLP logs channel.

```sh
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318 \
OTEL_SERVICE_NAME=dshr \
RUST_LOG=info \
dshr run "hello"
```

## Variables

- `OTEL_EXPORTER_OTLP_ENDPOINT` — common endpoint (traces + metrics);
- `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` — traces only;
- `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` — metrics only;
- `OTEL_SERVICE_NAME` — service name (default `dshr`);
- `RUST_LOG` — filter.

Endpoints are the only way to enable export: without them the providers are not
created and the instruments remain no-ops. Message contents, prompts and
tool results do not enter attributes.

## Spans

- `agent.turn` — `session_id`, `provider`;
- `tool.execute` — `tool`.

## Metrics

Own metrics (in `crates/telemetry`):

| Metric | Type | Attributes |
|---|---|---|
| `dshr.turns` | counter | `outcome`, `provider` |
| `dshr.turn.duration` | histogram, ms | `outcome`, `provider` |
| `dshr.tool.calls` | counter | `tool`, `error` |
| `dshr.tool.duration` | histogram, ms | `tool`, `error` |

GenAI semantic conventions (OpenTelemetry):

| Metric | Type | Attributes |
|---|---|---|
| `gen_ai.client.token.usage` | histogram, `{token}` | `gen_ai.operation.name=chat`, `gen_ai.provider.name`, `gen_ai.request.model`, `gen_ai.token.type=input\|output` |
| `gen_ai.client.operation.duration` | histogram, s | `gen_ai.operation.name=chat`, `gen_ai.provider.name`, `gen_ai.request.model` |

Metrics do not replace the session journal: `dshr.turns`/`dshr.tool.calls` are
operational counters, not model-visible history.

## Comparison with DeepSeek Harness Desktop

DSH uses **session telemetry** — a separate OTel **logs** stream, not
metrics: every canonical `SessionEvent` goes to the backend as a
`session-log` record with a mandatory redaction strip (`session-telemetry/record`).
Delivery is disabled by default; `FEEDBACK_ONLY` serves only the prefix up to
an explicit feedback event, `FULL` — the permitted full stream. Ledger records
are deduplicated by `(session.id, format_version, seq)`; ops records
(`agent-error`/`shutdown`) go through a separate channel.

dshr deliberately does not send session content: the current layer is only
traces + content-free metrics. If session-log upload is needed, it must be
done as a separate opt-in channel with a redaction waterfall and a feedback gate,
not by extending the existing counters.

## Dashboards and alerts

A ready local stack is [deploy/observability](../deploy/observability/README.en.md):
OTel Collector (`add_metric_suffixes: false`), Prometheus, a Grafana dashboard and
alerts in `deploy/observability/prometheus/alerts.yml`. Metric names in expressions
match the instruments (`dshr_turns`, `dshr_tool_calls`,
`gen_ai_client_token_usage_*`), without automatic `_total`/unit suffixes.

## Limitations

- traces/metrics only, no OTLP logs and no session-log upload;
- no sampling and no separate model/token attributes in spans;
- if the collector is unavailable, export is logged and work is not blocked;
- process metrics are aggregated by the SDK; precision depends on the
  `PeriodicReader` interval (OpenTelemetry SDK default).
