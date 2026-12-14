[Русский](PROVIDER-VERIFICATION.md) | English

# DeepSeek protocol: verified facts

Verification date: 12.11.2026 · status: **passed** · live endpoint

The document records the DeepSeek wire protocol that `dshr-llm` implements in M1. Keys and tokens do not enter the repository: tests run on cassettes, and the live smoke runs via an environment variable.

---

## 1. Transport and authentication

| Parameter | Value |
|---|---|
| Base URL | `https://api.deepseek.com/anthropic` |
| Protocol | Anthropic Messages (`/v1/messages`) |
| Version header | `anthropic-version: 2023-06-01` |
| Authentication | API key (`Authorization: Bearer` / `x-api-key`) or an account token of the compatible client (`x-dsh-auth-token`) |

Model catalog: `GET https://api.deepseek.com/models` with the same auth.

---

## 2. Verified requests

### 2.1. Model catalog

```http
GET https://api.deepseek.com/models
x-dsh-auth-token: <token>
User-Agent: dshr/0.1
```

Result: `HTTP 200`, 2 models:

```json
{
  "object": "list",
  "data": [
    { "id": "deepseek-flash",  "name": "DeepSeek-V4.1-Flash", "object": "model" },
    { "id": "deepseek-v4-pro", "name": "DeepSeek-V4-Pro",    "object": "model" }
  ]
}
```

The context of both models per the provider's documentation is 1,048,576 tokens.

### 2.2. Regular response

```http
POST https://api.deepseek.com/anthropic/v1/messages
x-dsh-auth-token: <token>
anthropic-version: 2023-06-01
content-type: application/json

{"model":"deepseek-flash","max_tokens":32,
 "messages":[{"role":"user","content":"Reply with the single word: pong"}]}
```

Result: `HTTP 200`, `stop_reason: end_turn`, blocks:

```json
{"content":[
  {"type":"thinking","thinking":""},
  {"type":"text","text":"pong"}
],
 "usage":{"input_tokens":38,"output_tokens":18,
          "cache_creation_input_tokens":0,"cache_read_input_tokens":0,
          "service_tier":"standard"}}
```

Conclusion: this is the **Anthropic Messages API**, not OpenAI Chat Completions. The response contains a `thinking` block, and usage includes cache fields.

### 2.3. Streaming

The same endpoint with `"stream": true`. SSE events arrived (8549 bytes):

```text
message_start (1)
content_block_start (2)
ping (1)
content_block_delta (59)
content_block_stop (2)
message_delta (1)
message_stop (1)
```

The text assembled into `1,2,3`; the blocks are `thinking` and `text`. The parser must ignore `ping` and not treat it as the end of the stream.

### 2.4. Tool call and round-trip

Tool:

```json
{"name":"get_weather","description":"Get current weather for a city",
 "input_schema":{"type":"object","properties":{"city":{"type":"string"}},"required":["city"]}}
```

Request 1 → `stop_reason: tool_use`, blocks `thinking` + `tool_use` (`get_weather`, `{"city":"Paris"}`, an id of length 35).

Request 2 with the history `user → assistant(tool_use) → user(tool_result)` → `HTTP 200`, `stop_reason: end_turn`, text:

> "The weather in Paris right now is 18°C with light rain…"

Conclusion: the full tool_use → tool_result cycle works; `tool_result.content` can be a string.

---

## 3. What this changes in M1

| Was in the plan | Became after verification |
|---|---|
| DeepSeek adapter as OpenAI-compatible | The primary adapter is **Anthropic Messages** (`/anthropic/v1/messages`, `anthropic-version: 2023-06-01`) |
| Only `Authorization: Bearer` | Two authentication modes: API key and account token (`x-dsh-auth-token`) |
| `ContentBlock`: text/image/tool_call/tool_result/reasoning | Add `thinking` (reasoning) as a separate block; `tool_use`/`tool_result` are the native wire names |
| SSE: delta events | Account for `message_start`, `content_block_start/delta/stop`, `message_delta`, `message_stop`, `ping` |
| Usage: prompt/completion | Add `cache_creation_input_tokens`, `cache_read_input_tokens`, `service_tier` |
| Model catalog — static | `GET /models` with the same auth; cache with TTL, fallback to the built-in catalog |

The OpenAI-compatible format transport is still needed for third-party gateways — it is implemented as a second adapter, and does not replace DeepSeek.

---

## 4. Verification conditions

- Verification was performed on the live endpoint on 12.11.2026; the examples above reproduce on compatible access.
- The repository contains no keys or tokens; cassettes contain no authorization headers.
- The live smoke test runs only when an environment variable is present and is not part of CI.

## 5. Account-token check after OAuth (14.12.2026)

- Live browser OAuth (`auth_init` → confirmation in Chrome → loopback callback
  → `auth_exchange`) returned an account token.
- `POST https://api.deepseek.com/anthropic/v1/messages` with `x-dsh-auth-token`
  and model `deepseek-flash` → `HTTP 200` (`thinking` and `text` blocks).
- `dshr run` with the `deepseek-account` provider and that token → `exit 0`, a
  model reply was received.
