#![forbid(unsafe_code)]
//! Shared OpenTelemetry metrics for dshr.
//!
//! Instruments resolve the process-global meter provider lazily. Without an
//! installed provider they are no-ops, so libraries can record unconditionally
//! and tests keep working.

use std::sync::OnceLock;
use std::time::Duration;

use opentelemetry::KeyValue;
use opentelemetry::global;
use opentelemetry::metrics::{Counter, Histogram, Meter};

struct Instruments {
    turns: Counter<u64>,
    turn_duration: Histogram<f64>,
    tools: Counter<u64>,
    tool_duration: Histogram<f64>,
    /// OpenTelemetry GenAI semantic conventions.
    token_usage: Histogram<u64>,
    operation_duration: Histogram<f64>,
}

fn instruments() -> &'static Instruments {
    static INSTRUMENTS: OnceLock<Instruments> = OnceLock::new();
    INSTRUMENTS.get_or_init(|| {
        let meter: Meter = global::meter("dshr");
        Instruments {
            turns: meter.u64_counter("dshr.turns").build(),
            turn_duration: meter
                .f64_histogram("dshr.turn.duration")
                .with_unit("ms")
                .build(),
            tools: meter.u64_counter("dshr.tool.calls").build(),
            tool_duration: meter
                .f64_histogram("dshr.tool.duration")
                .with_unit("ms")
                .build(),
            token_usage: meter
                .u64_histogram("gen_ai.client.token.usage")
                .with_unit("{token}")
                .build(),
            operation_duration: meter
                .f64_histogram("gen_ai.client.operation.duration")
                .with_unit("s")
                .build(),
        }
    })
}

/// Record one finished turn.
pub fn record_turn(duration: Duration, outcome: &str, provider: &str) {
    let attributes = [
        KeyValue::new("outcome", outcome.to_owned()),
        KeyValue::new("provider", provider.to_owned()),
    ];
    instruments().turns.add(1, &attributes);
    instruments()
        .turn_duration
        .record(duration.as_secs_f64() * 1000.0, &attributes);
}

/// Record one tool call and its wall-clock duration.
pub fn record_tool(name: &str, duration: Duration, is_error: bool) {
    let attributes = [
        KeyValue::new("tool", name.to_owned()),
        KeyValue::new("error", is_error.to_string()),
    ];
    instruments().tools.add(1, &attributes);
    instruments()
        .tool_duration
        .record(duration.as_secs_f64() * 1000.0, &attributes);
}

/// Record one model call with OpenTelemetry GenAI conventions.
pub fn record_model_call(duration: Duration, provider: &str, model: &str, outcome: &str) {
    let attributes = [
        KeyValue::new("gen_ai.operation.name", "chat"),
        KeyValue::new("gen_ai.provider.name", provider.to_owned()),
        KeyValue::new("gen_ai.request.model", model.to_owned()),
        KeyValue::new("outcome", outcome.to_owned()),
    ];
    instruments()
        .operation_duration
        .record(duration.as_secs_f64(), &attributes);
}

/// Record token usage reported by a model step as `gen_ai.client.token.usage`.
pub fn record_tokens(input: u64, output: u64, provider: &str, model: &str) {
    for (kind, value) in [("input", input), ("output", output)] {
        let attributes = [
            KeyValue::new("gen_ai.operation.name", "chat"),
            KeyValue::new("gen_ai.provider.name", provider.to_owned()),
            KeyValue::new("gen_ai.request.model", model.to_owned()),
            KeyValue::new("gen_ai.token.type", kind),
        ];
        instruments().token_usage.record(value, &attributes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opentelemetry_sdk::metrics::{InMemoryMetricExporter, PeriodicReader, SdkMeterProvider};

    #[test]
    fn records_genai_metrics_with_semconv_names() {
        let exporter = InMemoryMetricExporter::default();
        let reader = PeriodicReader::builder(exporter.clone()).build();
        let provider = SdkMeterProvider::builder().with_reader(reader).build();
        global::set_meter_provider(provider.clone());

        record_turn(Duration::from_millis(12), "completed", "test");
        record_tool("read", Duration::from_millis(3), false);
        record_tokens(10, 2, "test", "test-model");
        record_model_call(Duration::from_millis(5), "test", "test-model", "stop");
        provider.force_flush().expect("flush");

        let metrics = exporter.get_finished_metrics().expect("metrics");
        let names: Vec<String> = metrics
            .iter()
            .flat_map(|resource| resource.scope_metrics())
            .flat_map(|scope| scope.metrics())
            .map(|metric| metric.name().to_owned())
            .collect();
        assert!(
            names.iter().any(|name| name == "gen_ai.client.token.usage"),
            "{names:?}"
        );
        assert!(
            names
                .iter()
                .any(|name| name == "gen_ai.client.operation.duration"),
            "{names:?}"
        );
        assert!(names.iter().any(|name| name == "dshr.turns"), "{names:?}");
        assert!(
            names.iter().any(|name| name == "dshr.tool.calls"),
            "{names:?}"
        );
    }
}
