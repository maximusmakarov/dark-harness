# Vendored `@deepseek-ai/dsh-client-ui-chat`

- **Package:** `@deepseek-ai/dsh-client-ui-chat`
- **Version:** `0.2.3-alpha.4` (the reference pin)
- **Source:** npm tarball `deepseek-ai-dsh-client-ui-chat-0.2.3-alpha.4.tgz`
  (sha256 `6fb29f9eeaf282cf88826e7c6d1122381838e45c9c198cea82844d8c0a898280`)
- **License:** MIT (see `LICENSE`)
- **Files:** `client.js` (the official chat transcript view).
- **Why vendored:** the official chat surface used by the React shell's
  conversation probe; one of the vendored design-system core packages.
- **Runtime:** materialized lazily by the React shell prototype after the
  official ui-conversation (it injects `conversation`, `sessions`, `slots`,
  `locale` and the design-system primitives).
