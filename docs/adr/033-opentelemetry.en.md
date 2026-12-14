[Русский](033-opentelemetry.md) | English

# 033. OpenTelemetry: OTLP/HTTP traces

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

Observability is needed in distributed scenarios (server, workflows, teams), but the CLI must not require a collector.

## Decision

1. **Opt-in:** OTLP is enabled only with `OTEL_EXPORTER_OTLP_ENDPOINT`/`..._TRACES_ENDPOINT`.
2. **OTLP/HTTP + protobuf** via `opentelemetry-otlp`; batch exporter.
3. **tracing layer:** `tracing-opentelemetry` + JSON fmt to stderr.
4. **Spans:** `agent.turn` (`session_id`, `provider`) and `tool.execute` (`tool`).
5. **Shutdown:** `SdkTracerProvider::shutdown()` after the command.
6. **Boundaries:** traces only; metrics, OTel logs, sampling and token attributes are not included.

## Consequences

- Without the env, CLI behavior and dependencies do not change (network is not touched).
- Attributes do not contain prompts/secrets.
- If the collector is unavailable, export errors do not break the command.

## Alternatives

- OTLP/gRPC — deferred: HTTP is simpler for a local collector.
- A custom JSON trace — rejected: OTel is compatible with Jaeger/Tempo.
