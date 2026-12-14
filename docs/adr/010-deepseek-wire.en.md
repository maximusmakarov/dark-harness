[Русский](010-deepseek-wire.md) | English

# 010. DeepSeek official — Anthropic Messages

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

A live check on 12.11.2026 showed: `POST https://api.deepseek.com/anthropic/v1/messages`, auth `x-dsh-auth-token` (account) or API key; responses contain `thinking`.

## Decision

The main DeepSeek adapter implements the Anthropic Messages wire and two auth modes; the OpenAI-compatible adapter is separate, for RouterAI/gateways.

## Consequences

Exact provider conformance; requires an Anthropic-compatible transport, not only OpenAI.

## Alternatives

- Keep as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
