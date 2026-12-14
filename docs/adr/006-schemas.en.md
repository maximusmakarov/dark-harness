[Русский](006-schemas.md) | English

# 006. schemars + jsonschema

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

Tool and config schemas must be generated from types and validated.

## Decision

`schemars` to generate JSON Schema, `jsonschema` to validate arguments; critical fields are checked manually.

## Consequences

A single source of truth; schemas must be kept stable, otherwise the prompt cache breaks.

## Alternatives

- Keep as in DSH Desktop — rejected: different runtime and/or incompatible ABI.
- Defer the decision — rejected: blocks M0/M1.
