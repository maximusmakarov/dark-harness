[Русский](SDK.md) | English

# Rust SDK

`dshr-sdk` is a typed HTTP/SSE API client.

```rust
use dshr_sdk::Client;

let client = Client::new("http://127.0.0.1:4317", "token");
let health = client.health().await?;
let session = client.create_session().await?;
client.start_turn(&session.id, "hello").await?;

let mut events = client.events(session.id.clone());
while let Some(event) = events.next().await {
    println!("{:?}", event?);
}
```

Methods: `health`, `list_sessions`, `create_session`, `session`, `start_turn`, `cancel`, `approve`, `events` (SSE stream). Errors — `SdkError` (`Http`, `Status`, `Json`). HTTP timeout — 30 s.
\n\nAPI contract: `GET /openapi.json` (OpenAPI 3.1).\n
