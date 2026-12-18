[Русский](053-doctor-readiness.md) | English

# 053. `dshr doctor` readiness: `ready`, `validated` and exit codes (D-7)

- **Status:** Accepted
- **Date:** 2026-12-18
- **Affects:** PRODUCT-READINESS-PLAN (D-7, C-1, M1), INSTALL, DEVELOPMENT
- **Context:** `dshr doctor` used to check only the environment and returned
  `status: ok` even without a key, ignoring `credentials.json` and
  `desktop.env`. Task 2 needs an honest "is the provider ready" answer without
  a network call by default and without breaking external scripts that read
  `status` and the offline exit code. D-7 in the plan is the recommended
  decision; it is accepted here so Task 2 can proceed.

## Decision

1. **`status` does not change.** It is `ok` for a valid `config.yaml` and a
   resolvable provider profile (`models.yaml`/catalog), and `error` for a
   configuration error; the `error` field still carries the message.
2. **Offline mode (`dshr doctor`, without `--check`)** sends no network
   requests. `validated: false`. `configured: true` means a valid config plus
   a resolvable credential for the active route (a source was found; the value
   is not tested). `ready: true` means `configured` plus an available sandbox
   backend. Without a key `ready: false`. Credentials resolve in this order:
   process env (including the login env the desktop forwards) →
   `<home>/desktop.env` → `<home>/credentials.json`. The report carries only
   presence and the source name (`env`/`desktop.env`/`credentials.json`), never a value.
3. **`--check` is the explicit live mode.** `validated: true`; it makes one
   time-bounded request (10 s by default, `DSHR_DOCTOR_TIMEOUT_MS`) through
   the normal provider resolution. The result is split into typed `checks[]`
   with `kind` ∈ `auth`/`network`/`model` and `status` ∈ `ok`/`failed`/
   `skipped`. `401/403` → `auth_rejected`; transport error or timeout →
   `network_unreachable`; any other HTTP response or an unusable response →
   `model_unavailable`. HTTP bodies and keys are never copied into the report.
   In this mode `ready` = `configured` + available sandbox + all three checks
   `ok`. Without a key the checks are `skipped` with code `credential_missing`
   and `ready: false`.
4. **Exit codes.** Offline: `0` for `status: ok` (including `ready: false` —
   the historical script behaviour), `1` for `status: error`. With `--check`:
   `0` when every mandatory check is `ok` and `ready`; `1` for a
   configuration/provider-construction error; `2` for needs attention (no
   key, rejected key, unreachable network, unusable model, or an unavailable
   sandbox while `status: ok`).
5. **The other report sections are static.** `sandbox_info` (backend,
   available, network, policy) complements the historical `sandbox` string;
   `plugins` lists configured MCP/Cordis/WASM plugins without starting any;
   `updates` reads the desktop updater state without a network check.
   `issues[]` carries codes and actions for every reason the install is not
   ready.

## Consequences

- Offline `ready: true` does not mean "the key works"; only
  `dshr doctor --check` exercises it (M1).
- External scripts reading `status` or the offline exit code keep working;
  the new fields are additive. `--check` deliberately returns `2` instead of
  `0` when mandatory live checks fail.
- Desktop and CLI share one credential resolver: a key in `desktop.env` is
  now visible to local commands (`run`/`tui`/`serve`) in the same home too.
- Tests: `doctor_reports_credentials_from_env_config_and_desktop_env`,
  `doctor_ready_is_false_without_key`,
  `doctor_ready_offline_means_configured_not_validated`,
  `doctor_check_classifies_rejected_key_and_network`,
  `doctor_check_classifies_model_failure`,
  `doctor_check_ready_reflects_live_result` in `crates/cli/tests/doctor.rs`;
  live checks use a local stub and need no real key or network.

## Alternatives

- Always call the network from `doctor` — rejected: diagnostics must work
  offline and external scripts expect a cheap local command.
- Return exit code `2` when offline `ready: false` — rejected: it changes
  existing scripts; `2` is reserved for an explicit `--check`.
- Treat `configured` as equal to `ready` — rejected: an unavailable sandbox
  makes the install not ready even though the provider is configured.
