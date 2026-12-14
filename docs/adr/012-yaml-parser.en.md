[Русский](012-yaml-parser.md) | English

# 012. YAML parser: serde-saphyr

- **Status:** Accepted
- **Date:** 2026-11-12

## Context

`serde_yaml_ng` pulls in `unsafe-libyaml`, which has no maintainer: RUSTSEC-2024-0449 (unmaintained). `cargo deny` blocks the build, and replacing the parser at the M0 stage is cheaper than doing it later.

## Decision

We use `serde-saphyr` 2.1: a safe Rust parser with direct deserialization into `serde_json::Value`, serialization support and precise errors. YAML remains the configuration format, JSON is the internal representation for layer merging.

## Consequences

- Cleaner supply chain: no `unsafe-libyaml` and no `serde_yaml`.
- The project MSRV is raised to 1.89 (required by `serde-saphyr`).
- The `config show` output format is covered by tests; a parser change requires a golden test.

## Alternatives

- `serde_yaml_ng` + ignore RUSTSEC-2024-0449 — rejected: hides unmaintained unsafe code.
- `yaml-rust2` + manual conversion to JSON — rejected: more code for the same result.
