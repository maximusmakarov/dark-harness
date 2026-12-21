//! Internal LLM bridge for Cordis sidecars (`ctx.llm.stream`).
//!
//! The host owns the provider and its credentials. This endpoint accepts a
//! DSH-shaped message list, converts text/thinking/image/tool-history blocks
//! to the dshr request and streams NDJSON chunks. Tool definitions are
//! converted to dshr `ToolDef`; unknown blocks and unsupported roles are
//! rejected with 400: a silent lossy conversion would be worse for a plugin
//! than a clear error.

use std::collections::HashMap;

use axum::Json;
use axum::body::Body;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::Response;
use dshr_llm::{ContentBlock, Message, Request, Role, StopReason, StreamChunk, ToolDef};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::{AppState, auth};

pub(crate) async fn stream(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Response, StatusCode> {
    auth::internal_token_matches(&state, &headers)?;
    let request = request_from_body(&state, &body)?;
    let provider = state.provider();
    let chunks = provider
        .stream(request, CancellationToken::new())
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let mut ids: HashMap<u32, String> = HashMap::new();
    let stream = chunks.map(move |item| {
        let value = match item {
            Ok(chunk) => map_chunk(chunk, &mut ids),
            Err(error) => json!({"type": "error", "message": error.to_string()}),
        };
        Ok::<Bytes, std::convert::Infallible>(Bytes::from(format!("{value}\n")))
    });
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/x-ndjson")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

fn request_from_body(state: &AppState, body: &Value) -> Result<Request, StatusCode> {
    let tools = match body.get("tools") {
        Some(Value::Array(tools)) => tools
            .iter()
            .map(tool_from_value)
            .collect::<Result<Vec<_>, _>>()?,
        Some(Value::Null) | None => Vec::new(),
        _ => return Err(StatusCode::BAD_REQUEST),
    };
    let messages = body
        .get("messages")
        .and_then(Value::as_array)
        .ok_or(StatusCode::BAD_REQUEST)?;
    let mut converted = Vec::with_capacity(messages.len());
    for message in messages {
        let role = match message.get("role").and_then(Value::as_str) {
            Some("assistant") => Role::Assistant,
            Some("user") => Role::User,
            Some("system" | "developer") => Role::System,
            Some("tool") => Role::Tool,
            _ => return Err(StatusCode::BAD_REQUEST),
        };
        let blocks = message
            .get("content")
            .and_then(Value::as_array)
            .ok_or(StatusCode::BAD_REQUEST)?;
        let mut content = Vec::with_capacity(blocks.len());
        for block in blocks {
            let kind = block.get("type").and_then(Value::as_str).unwrap_or("");
            match kind {
                "text" => content.push(ContentBlock::text(
                    block.get("text").and_then(Value::as_str).unwrap_or(""),
                )),
                "thinking" => content.push(ContentBlock::Thinking {
                    text: block
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                }),
                "image" => {
                    let media_type = block
                        .get("mediaType")
                        .or_else(|| block.get("media_type"))
                        .and_then(Value::as_str)
                        .ok_or(StatusCode::BAD_REQUEST)?;
                    let data = block
                        .get("data")
                        .and_then(Value::as_str)
                        .ok_or(StatusCode::BAD_REQUEST)?;
                    content.push(ContentBlock::Image {
                        media_type: media_type.to_owned(),
                        data: data.to_owned(),
                    });
                }
                "tool-call" => {
                    let id = block
                        .get("id")
                        .and_then(Value::as_str)
                        .ok_or(StatusCode::BAD_REQUEST)?;
                    let name = block
                        .get("name")
                        .and_then(Value::as_str)
                        .ok_or(StatusCode::BAD_REQUEST)?;
                    let input = match block.get("arguments") {
                        Some(Value::String(raw)) => {
                            serde_json::from_str(raw).map_err(|_| StatusCode::BAD_REQUEST)?
                        }
                        Some(value) if value.is_object() => value.clone(),
                        _ => return Err(StatusCode::BAD_REQUEST),
                    };
                    content.push(ContentBlock::ToolUse {
                        id: id.to_owned(),
                        name: name.to_owned(),
                        input,
                    });
                }
                "tool-result" => {
                    let call_id = block
                        .get("callId")
                        .or_else(|| block.get("tool_use_id"))
                        .and_then(Value::as_str)
                        .ok_or(StatusCode::BAD_REQUEST)?;
                    let text = match block.get("content") {
                        Some(Value::String(text)) => text.clone(),
                        Some(Value::Array(parts)) => parts
                            .iter()
                            .filter_map(|part| part.get("text").and_then(Value::as_str))
                            .collect::<Vec<_>>()
                            .join(""),
                        _ => String::new(),
                    };
                    content.push(ContentBlock::ToolResult {
                        tool_use_id: call_id.to_owned(),
                        content: text,
                        is_error: block
                            .get("isError")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    });
                }
                _ => return Err(StatusCode::BAD_REQUEST),
            }
        }
        converted.push(Message { role, content });
    }
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .map_or_else(|| state.provider().model().to_owned(), str::to_owned);
    let max_tokens = body
        .get("maxTokens")
        .or_else(|| body.get("max_tokens"))
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or_else(|| crate::settings_api::effective_quality(state).max_tokens);
    Ok(Request {
        model,
        system: body
            .get("system")
            .and_then(Value::as_str)
            .map(str::to_owned),
        messages: converted,
        max_tokens,
        temperature: body
            .get("temperature")
            .and_then(Value::as_f64)
            .map(|value| value as f32),
        tools,
        stop_sequences: Vec::new(),
        ..Request::default()
    })
}

fn tool_from_value(value: &Value) -> Result<ToolDef, StatusCode> {
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or(StatusCode::BAD_REQUEST)?;
    let description = value
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let input_schema = if let Some(schema) = value.get("inputSchema") {
        schema.clone()
    } else if let Some(parameters) = value.get("parameters") {
        parameters_to_schema(parameters)
    } else {
        json!({"type": "object"})
    };
    if !input_schema.is_object() {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(ToolDef {
        name: name.to_owned(),
        description,
        input_schema,
    })
}

/// DSH tools describe arguments as a map of field -> spec; dshr adapters need
/// a JSON Schema object.
fn parameters_to_schema(parameters: &Value) -> Value {
    let Some(map) = parameters.as_object() else {
        return json!({"type": "object"});
    };
    if map.get("type").and_then(Value::as_str) == Some("object") && map.contains_key("properties") {
        return parameters.clone();
    }
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();
    for (name, spec) in map {
        let Some(spec) = spec.as_object() else {
            continue;
        };
        let mut field = spec.clone();
        if field.get("required").and_then(Value::as_bool) == Some(true) {
            required.push(name.clone());
        }
        field.remove("required");
        properties.insert(name.clone(), Value::Object(field));
    }
    let mut schema = serde_json::Map::new();
    schema.insert("type".to_owned(), json!("object"));
    schema.insert("properties".to_owned(), Value::Object(properties));
    if !required.is_empty() {
        schema.insert("required".to_owned(), json!(required));
    }
    Value::Object(schema)
}

fn map_chunk(chunk: StreamChunk, ids: &mut HashMap<u32, String>) -> Value {
    match chunk {
        StreamChunk::Start { model } => json!({"type": "start", "model": model}),
        StreamChunk::TextDelta { text } => {
            json!({"type": "text-delta", "index": 0, "text": text})
        }
        StreamChunk::ThinkingDelta { text } => {
            json!({"type": "thinking-delta", "index": 0, "text": text})
        }
        StreamChunk::ToolUseStart { index, id, name } => {
            ids.insert(index, id.clone());
            json!({
                "type": "tool-call-delta",
                "index": index,
                "id": id,
                "name": name,
                "argumentsDelta": "",
            })
        }
        StreamChunk::ToolInputDelta { index, json: delta } => {
            let id = ids.get(&index).cloned().unwrap_or_default();
            json!({
                "type": "tool-call-delta",
                "index": index,
                "id": id,
                "argumentsDelta": delta,
            })
        }
        StreamChunk::Usage { usage } => json!({
            "type": "usage",
            "inputTokens": usage.input_tokens,
            "outputTokens": usage.output_tokens,
            "cacheCreationInputTokens": usage.cache_creation_input_tokens,
            "cacheReadInputTokens": usage.cache_read_input_tokens,
        }),
        StreamChunk::Done { stop_reason } => json!({
            "type": "finish",
            "reason": {"kind": match stop_reason {
                StopReason::EndTurn | StopReason::StopSequence | StopReason::Other(_) => "stop",
                StopReason::ToolUse => "tool-calls",
                StopReason::MaxTokens => "max-tokens",
            }},
        }),
    }
}
