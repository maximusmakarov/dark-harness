# Vendored `@deepseek-ai/dsh-client-ui-chat`

- **Package:** `@deepseek-ai/dsh-client-ui-chat`
- **Version:** `0.3.0-rc.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-chat-0.3.0-rc.4.tgz`
  (sha256 `16e06d877a53351c64ca5b9d2af967c37becbccae9e937ce7168ae5fd2aa323d`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official chat transcript view).
- **Why vendored:** the official chat surface used by the React shell's
  conversation probe; one of the vendored design-system core packages.
- **Runtime:** materialized lazily by the React shell prototype after the
  official ui-conversation (it injects `conversation`, `sessions`, `slots`,
  `locale` and the design-system primitives).
