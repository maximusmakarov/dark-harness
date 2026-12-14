[Русский](LSP.md) | English

# LSP

LSP servers are connected via config and give the agent navigation and diagnostics.

```yaml
lsp:
  servers:
    - name: rust
      command: rust-analyzer
      extensions: ["rs"]
    - name: typescript
      command: typescript-language-server
      args: ["--stdio"]
      extensions: ["ts", "tsx"]
```

Tools:

| Tool | Arguments | What it does |
|---|---|---|
| `lsp_hover` | `path`, `line`, `column` | hover at a position (1-based) |
| `lsp_definition` | `path`, `line`, `column` | go to definition |
| `lsp_references` | `path`, `line`, `column` | references with `includeDeclaration` |
| `lsp_diagnostics` | `path` | diagnostics after opening the file |

Notes:

- The server starts lazily on the first access to a file with a matching extension.
- The file is opened via `textDocument/didOpen`; changes on disk are picked up by reopening.
- Diagnostics arrive asynchronously (`publishDiagnostics`); the tool waits 300 ms.
- `initialize` declares empty capabilities: completion, rename, code actions are not used yet.
- One server is selected by extension; multiple servers for one extension are not supported.

An example config for testing without a real server — `mock_lsp` in the tests.
