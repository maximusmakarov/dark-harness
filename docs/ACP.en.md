[Русский](ACP.md) | English

# ACP (Agent Client Protocol)

`dshr acp` — ACP v1 server over stdio JSON-RPC.

```sh
dshr acp --danger
# или
dshr acp --cassette test.json --model deepseek-flash
```

Supported:

| Method | Behavior |
|---|---|
| `initialize` | protocolVersion 1, capabilities, agentInfo |
| `session/new` | creates a session, returns `sessionId` |
| `session/prompt` | starts a turn, streams `session/update`, returns `stopReason` |
| `session/cancel` | cancels the active turn |

Notifications: `agent_message_chunk`, `tool_call`, `tool_call_update`.

Files: if the client declared `clientCapabilities.fs.readTextFile`/`writeTextFile`, the `read`/`write` tools go through `fs/read_text_file`/`fs/write_text_file`; otherwise a local fallback is used.

Terminal: with `clientCapabilities.terminal=true`, the `bash` tool runs `terminal/create` → `wait_for_exit` → `output` → `release`; otherwise a local sandbox.

Sessions: `session/load` is declared (`loadSession: true`) and replays history `user_message_chunk`/`agent_message_chunk`; `cwd` must match the saved one. `session/resume` opens a session without replay; `session/close` cancels the active turn and is idempotent.
Tools execute locally. Under `workspace-write`, dangerous calls (shell, writes outside the workspace) send `session/request_permission` to the client; the client chooses `allow-once`/`reject-once`. No response within 300 s means denial. `--danger` disables prompts.

Images and audio: `image` and `audio` blocks are accepted; a `resource_link` block (required ACP baseline) becomes a text block with name, URI, mime and description; an embedded `resource` is supported (`embeddedContext=true`): text goes as text, a blob as `image`/`audio` by mime. `promptCapabilities.image=true`, `promptCapabilities.audio` matches provider capabilities (enabled for OpenAI-compatible audio models, disabled for DeepSeek/Anthropic wire). An audio block with an unsupported provider is rejected with `-32602` rather than silently dropped.

MCP servers from `session/new`: **HTTP** (`type:http`, `url`, `headers`) and **stdio** (`command`, `args`, `env`) are supported; their tools are available in the turn. The SSE transport is not supported. Capabilities declare `mcpCapabilities.http=true`, `mcpCapabilities.sse=false`.

`session/request_permission` is implemented as a request from the agent to the client; a `selected` response + `optionId=allow-once` allows the call.

Errors are standard JSON-RPC errors; busy session → `-32000`.
