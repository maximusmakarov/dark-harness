[Русский](2026-12-22-gap-requirements.md) | English

# R0. Gap analysis and requirements I1–I4: Settings, plugin market, response latency, TLA+ coverage

- **Date:** 2026-12-22 (Europe/Moscow).
- **Task:** `t1` (R0), role `parity-auditor`, attempt 1
  (`4d7ebe75-4393-42fc-91b6-f6bfaf946ade`).
- **Status:** specification ready; product code (`crates/`, `scripts/`,
  `formal/`) unchanged. Only two documents added:
  `docs/plans/2026-12-22-gap-requirements.md` and `.en.md`.
- **Reference:** installed **DeepSeek Harness 0.3.0-rc.4**, tag
  `dsh-v0.3.0-rc.4`, commit `22a53e17f6b4c38096bfa655da76c46f2f9887b3`
  (confirmed in `docs/plans/2026-12-20-dsh-parity-requirements.md:10-16`).
- **User permission:** direct copying of the official DeepSeek Harness
  0.3.0-rc.4 UI/packages is allowed. Official packages are **MIT**
  (`A/dsh-client-ui-settings/LICENSE:1-20`: “Copyright (c) 2026 DeepSeek”;
  `package.json` → `"license": "MIT"`, `"version": "0.3.0-rc.4"`).
  Attribution conditions are in §7.

Path aliases:

- `A` = `/Applications/DeepSeek Harness.app/Contents/Resources/app.asar/dsh/node_modules/@deepseek-ai`
  (installed 0.3.0-rc.4 packages). For this audit `app.asar` was unpacked
  read-only into `/tmp/dsh-official/`; references below point inside `A`.
- `H` = `crates/server/assets/next/next.js` (Dark Harness React shell, `/`).
- `R` = `crates/server/src/`; `SET` = `crates/server/src/settings_api.rs`;
  `IDX` = `crates/server/src/plugin_index.rs`;
  `T` = `crates/server/src/turn_api.rs`; `TR` = `crates/server/src/turn_runtime.rs`.
- `LLM` = `crates/llm-deepseek/src/lib.rs`; `AG` = `crates/agent/src/lib.rs`;
  `RETRY` = `crates/llm/src/retry.rs`.
- `LS` = `~/.dshr/sessions/ses_01a294a7-4673-7386-8591-9fcb0849c7fe/session.v1.jsonl`
  (lines 1–92 = seq 1–92); `DL` = `~/.dshr/desktop.log`.
- `FOR` = `docs/formal/AUDIT.md`; `FR` = `docs/formal/README.md`.

## 0. Executive summary

| ID | Topic | Gap-audit verdict | Main gap / root cause | Criteria |
|---|---|---|---|---|
| **I1** | Settings as DSH 0.3.0-rc.4 | **FAIL (large gap)** | `H` has no official Settings shell: not a single `settings.section`; instead a hand-made flat panel `General` (only en/ru language), `Models` (provider+model), `Quality` JSON, `Web search` JSON (`H:864-994`). 5 official tabs, 6 General groups, ~15 rows, Models/Account/Agent presets/Remote connection, and 4 Plugins configuration pages are absent. | §2.11, I1-01…I1-13 |
| **I2** | Plugin market | **ROOT CAUSE FOUND AND REPRODUCED** | `fetch_index` caches an **error** for `CACHE_TTL=300s` (`IDX:39,601-622`); the UI ignores the `/indexes` error, still calls `/index`, and has no Retry (`H:657-711`). One transient failure → 5 minutes of 502 with latency 0 ms. Additionally `install` returns HTTP 200 `{ok:false}` while the UI still reports “Installed” (`IDX:2238`, `H:758-766`). | §3.5, I2-01…I2-07 |
| **I3** | Long response latency / missing response | **CONFIRMED; 5+ min window reproduced** | After `tool_result` seq 92 (11:44:34Z) the LLM call entered a silent retry loop: 120 s timeout × (1+5 retries) + backoff ≈ 735 s ≈ 12 min 15 s; no SSE event and no journal record during that time (`LLM:143-235`, `RETRY:32-34`, `T:1201-1229`). `cancel` during `send().await` does not abort the request: in the repro cancellation took effect after **117.98 s**. Separately, a compaction error returns `Err` without `turn_end` (`AG:485-495`). | §4.5, I3-01…I3-10 |
| **I4** | TLA+ coverage | **FAIL (3 protocols of ~12 covered)** | `formal/` contains only `ApprovalGate`, `ClientAssets`, `CordisSupervisor`; there are no models for turn/LLM/SSE/queue, `ask_user`, Settings writes, or the plugin market. Need at minimum `TurnDelivery`, `MarketInstall`, `SettingsWrite` (+ configs, invariants, liveness, TLC plan, counterexamples). | §5.4, I4-01…I4-06 |

---

## 1. Method and boundaries

- Official packages were read from `app.asar` (390 `@deepseek-ai` packages,
  including all `dsh-client-ui-settings*`, `dsh-client-ui-agent-preset`,
  `dsh-client-remote-connection`, `dsh-client-ui-plugin-market`,
  `dsh-client-ui-plugin-manager`, `dsh-settings`,
  `dsh-api-settings-controller`). Package versions are 0.3.0-rc.4.
- Comparison is against the actual `H` and Rust server code as of
  2026-12-21/22, not against `crates/server/assets/vendor/decisions.json`
  (its reference block is stale: 0.2.3-alpha.4).
- Temporary stands ran only with `--home /tmp/...` and a stand token; `~/.dshr`
  was not modified. Secrets from `~/.dshr/config.yaml` are not included.
- TLA run: `./formal/run_tlc.sh` → `all models checked` (2026-12-21,
  repeated 2026-12-21 12:04Z).

---

## 2. I1 — Settings of official DSH 0.3.0-rc.4

### 2.1. Settings shell (official)

| Fact | Source |
|---|---|
| Settings is a modal panel **824 × 800** (bounded by viewport), navigation **212 px**; portal next to `#root` | `A/dsh-client-ui-settings-general/README.md:25` |
| < 768 px: panel fills the viewport, navigation becomes a horizontally scrolling strip, active section fills the rest | `A/dsh-client-ui-settings-general/README.md:27,34` |
| Opening: sidebar-bottom Settings control; Desktop command `Mod+,`, Web `Mod+Alt+,`; `Esc` closes the top dialog and restores focus; `Mod+/` opens the shortcut reference above Settings | `A/dsh-client-ui-settings-general/README.md:32,44` |
| Shell services: `Disconnected/Reconnecting/Connected`, `Service version changed` dialog (Reload / Not now), `settings.launcher`, `settings.notice`, `settings.onboarding` | `A/dsh-client-ui-settings-general/README.md:32,40-44,116-144` |
| Sections are the `settings.section` list slot (`kind: list, scope: root`); rendered through `settings.section.view`; icon is a separate `settings.section.icon` | `A/dsh-client-ui-settings/src/client/contract/slots.ts:77-131`; `A/dsh-client-ui-settings-general/src/client/index.ts:312-325` |
| General rows use `settings.general.group.<id>.item` slots (6 groups: `general`, `display`, `interaction`, `notifications`, `data`, `updates`); registrations carry `id`, `order`, localized `label` | `A/dsh-client-ui-settings-general/README.md:62-68`; `A/dsh-client-ui-settings-general/src/client/index.ts:150-177` |

### 2.2. `settings.section` tabs (complete list in 0.3.0-rc.4)

| # | id | order | Label (en) | Visibility | Functions | Registration / API |
|---|---|---|---|---|---|---|
| 1 | `account` | **-10** | Account | Only with a stored credential; hidden while loading and after sign-out | Login/status, profile and balance, Usage/Top up, More account information, sign-in/cancel/link, sign-out from account menu, Desktop onboarding, quota notice | `A/dsh-client-ui-settings-account/src/client/index.ts:336-343`; README `:33-39,45,62-73`; `account/watch` |
| 2 | `general` | **0** | General | Always | 6 groups and rows from §2.3; Open configuration file; Current version | `A/dsh-client-ui-settings-general/src/client/index.ts:318-325` |
| 3 | `models` | **10** | Models | Always | Providers, API keys, model lists, retry policy, add/delete providers, onboarding | `A/dsh-client-ui-settings-models/src/client/index.ts:143-153`; README `:30-84` |
| 4 | `agent-presets` | **20** | Agent presets | Always (when a roster exists) | Preset roster, default, View configuration, Creator, guides | `A/dsh-client-ui-agent-preset/src/client/index.ts:314-321`; README `:30-44` |
| 5 | `remote-connection` | **25** | Remote connection | **Web only**; the Desktop window does not mount it | Access address + login link, QR login, pairing requests, device management | `A/dsh-client-remote-connection/src/client/index.ts:153-161`; README `:12,25-37,57-91` |

Navigation order is `order`: `account` (-10) → `general` (0) → `models`
(10) → `agent-presets` (20) → `remote-connection` (25). On Desktop
`remote-connection` is absent; on sign-out `account` disappears.

### 2.3. General: groups, rows, fields, actions

| Group (order) | Item id (order) | UI (en) | Values / actions | Source |
|---|---|---|---|---|
| Preferences (`general`, 10) | `language` (0) | **Language** | Menu of 8 languages: `English, 中文, 日本語, Español, Français, Deutsch, Русский, Português` (pt/pt-PT); applies immediately, `<html lang>`, saved as `locale.preference` | `A/dsh-client-locale/src/client/index.ts:622-628`; `A/dsh-client-locale/README.md:12,34`; `src/locales/settings.ts:7-36` |
| | `appearance` (10) | **Appearance** | Light / Dark / System | `A/dsh-client-ui-theme/src/client/index.ts:657-665`; `src/client/locales.ts:36-41` |
| | `font-size` (11) | **Font size** (+ More font settings) | Font size of text/code/terminal ±; text description “Only affects conversation content”; Font family text/code/terminal (comma-separated, empty = default); `px` | `A/dsh-client-ui-theme/src/client/index.ts:666-680`; `src/client/locales.ts:42-59` |
| Chat experience (`display`, 20) | `permission` (0) | **Default session permission** | Read Only / Workspace Write / Full access; Full access requires risk confirmation (`Enable Full access?`, checkbox, Cancel/Enable) | `A/dsh-client-ui-permission-presets/src/client/index.ts:169-176`; `src/client/locales.ts:26-36` |
| | `transcript-view` (12) | **Work details**, **When to Collapse Work Details**, **Replies After Collapse** | Work details: Compact/Standard/Detailed/Verbose; Collapse: On completion / On next message; Replies: All replies / Final answer only | `A/dsh-client-ui-chat/src/client/apply.ts:213-230`; `src/client/locale.ts:336-370` |
| | `action-cards` (13) | **Personalized recommendations** | Switch + description/details; “Shows recommendation cards below the answer…”; save error | `A/dsh-client-ui-action-cards/src/client/mount.ts:58-62`; `src/client/locales.ts:7-15` |
| | `developer-tools` (15) | **Show coding view** | Toggle `ui-settings.enabled` (default true); “Shows trajectory, code diffs, and all Agent presets”; save error | `A/dsh-client-ui-settings-general/src/client/index.ts:89-100`; README `:51`; `src/client/locales.ts` (`developerTools.*`) |
| | `performance-usage` (30) | **Performance & usage** | Compact / Detailed | `A/dsh-client-ui-chat/src/client/apply.ts:202-211`; `src/client/locale.ts:336-339` |
| | `new-file-preview` (35) | **Enable new file preview** | Toggle `newFilePreview`, default **false**; when on — CodeMirror 6 + Find in file | `A/dsh-client-ui-sidebar-documentpreview/src/client/source/index.ts:33-36`; README `:72-74` |
| Interaction and shortcuts (`interaction`, 30) | `composer-enter` (0) | **Send behavior while busy** | Queue / Steer; Enter and Send button; Cmd/Ctrl+Enter uses the other behavior; hint | `A/dsh-client-ui-conversation/src/client/apply.ts:198-203`; `src/client/locales.ts` (`settings.enter.*`) |
| | `link-opening` (10) | **Open chat links in** | In-App Sidebar / Default Browser; the sidebar option appears when a `browser` tab exists | `A/dsh-client-ui-chat/src/client/apply.ts:175-188`; `src/client/locale.ts:340-343` |
| | `shortcuts` (20) | **Keyboard shortcuts** | Binding editor: search, record combination, conflict/reserved/unsupported, Remove, Restore default, Restore all defaults (confirm), modified-count, Retry save | `A/dsh-client-ui-shortcuts/src/client/index.ts:42-45`; `src/client/locales.ts:37-68` |
| Data management (`data`, 50) | `session-log-deepseek` (90) | **Upload session log when using the official model API** | Toggle `enabled`; saves immediately; toast on error; only while Host serves namespace `session-log-deepseek` | `A/dsh-client-ui-settings-session-log/src/client/index.ts:27-38`; README `:12` |
| | `deepseek-chat-import` (92) | **Import DeepSeek chats** | `Import` button → dialog: From account / Upload ZIP; `Import into` workspace; one-time note; limit note; progress; imported/omitted/skipped result; errors; account import needs sign-in | `A/dsh-deepseek-chat-import/src/client/mount.ts:149-154`; `src/client/locales.ts:70-118` |
| Notifications (`notifications`, 40) | — | — | Group is empty and hidden until a plugin adds rows | `A/dsh-client-ui-settings-general/README.md:68`; `src/client/GeneralGroup.tsx:23-25` |
| Version and updates (`updates`, 60) | `desktop-update-channel` (100) | **Update channel** | Desktop only (preload channel API): Stable / Development / Nightly (Nightly only when unlocked); switch confirmation; spinner; toast | `A/dsh-client-ui-settings-general/src/client/index.ts:130-133`; README `:116` |
| | `current-version` (101) | **Current version** | “Current version: {version}” at the bottom of General (Web/Desktop); on Desktop 5 clicks open the confirmation that unlocks Nightly | `A/dsh-client-ui-settings-general/src/client/index.ts:107-110`; README `:49` |
| Shell actions | — | **Open configuration file** | Loopback only and only when Host reports `hasDocument`; `settings/openSettingsDocument`; opens the file in the native editor; errors shown | `A/dsh-client-ui-settings-general/README.md:104-106,144` |
| | — | Connection/Service version | Disconnected/Reconnecting/Connected; Service version changed with Reload/Not now | README `:32-38,138-140` |

### 2.4. Models — fields and actions

Source: `A/dsh-client-ui-settings-models/README.md:30-84`, registration
`src/client/index.ts:143-153`.

- **Provider list**: DeepSeek Account first (only when it has models; row
  `Signed in`, no editor), DeepSeek API second, third-party providers in
  directory order. A whole-section provider without a configured key renders
  as an open setup card in first-run posture until closed. An edited row
  becomes the editor card under its own name (Provider ID beside it when
  different), closed with `Cancel`.
- **API key**: primary `API key` field; write-only input; `Show secret` /
  `Hide secret`; a saved key is only a masked preview (8 dots if the provider
  gives none) + `Replace API key`, `Clear API key` (clear staged until
  Apply); `API key missing` red dot / green configured dot;
  `autocomplete="new-password"`; blank key keeps environment/native auth;
  Gemini API requires a key; format errors.
- **Models**: unfolded `Models` section; `Add model`; model row (folded
  “ID + display name”, click/`Model options` unfolds): `id` (required,
  unique), `name`, `contextWindow`, `maxTokens`, **Input types** Text/Image
  (at least one; DeepSeek `inputModalities`, pi-ai `input`), **Reasoning
  levels** (pi-ai only: switch, rows `level` + `API value`, add/delete,
  no empty/duplicate; Gemini only minimal/low/medium/high/xhigh, no editable
  value). Drag-and-drop orders folded rows; `Customized` / `Restore defaults`.
- **Advanced settings** (folded): `baseURL` (profile endpoint placeholder),
  display name and API protocol for a non-catalog pi-ai route.
  **Retry policy**: inherited (default), `Transient errors` / `All errors`;
  `maxRetries`; retryable error codes (schema checkboxes, shown in words,
  e.g. `Rate limited` = `RATE_LIMIT`; codes outside the schema are shown
  verbatim; `Custom error code` + `Add`/Enter, trimmed, no duplicates, at
  least one code); `Backoff`: initial delay, max delay, jitter ratio; empty
  field = inherited; invalid values block Apply and unfold the fold;
  `Reset to default` (unset).
- **Add model provider**: `Third-party model provider` (selection from the
  installed pi-ai catalog) or `Custom model API` (Provider ID, display name,
  API address, protocol OpenAI Chat Completions / OpenAI Responses /
  Anthropic Messages / Gemini API, API key, `Fetch available models`).
  Discovery: `llm/discoverModels`; searchable picker; original model id in
  monospace; `Select all`/`Deselect all` only visible rows; `Update list`;
  copy id/name/contextWindow/maxTokens/input into the draft; row deletion
  only if the user layer alone carries it; delete confirmation names the
  provider. `Apply` / `Create provider`: field validation, red marks, focus
  on first error; `Cancel` rolls back.
- **DeepSeek API card**: endpoint `https://api.deepseek.com/anthropic`
  (Messages), credentials, retry policy, model catalog.
- **First-run**: versioned notice (writes
  `ui-settings-general.welcomeNoticeVersion`) and conditional DeepSeek
  credential step (`credentialOnboarding`, default true; Electron preload
  suppresses the automatic step).
- **Slots**: `settings.models.provider-card` (keyed), `settings.models.footer`
  (list), `settings.models.sign-in` (sign-in choice).

### 2.5. Account

Source: `A/dsh-client-ui-settings-account/README.md:33-73`,
`src/client/index.ts:336-343`, locales.

- The section is **first**; registered only when
  `status === 'credential-stored'` and `account/watch` is allowed; hidden
  while loading/after sign-out.
- Shows: avatar (32 px) and profile name/mask; profile and balance cards
  (recharge funds + bonus credit in separate rows; currencies preserved);
  `Usage`, `Top up`, `More account information` links (Platform usage root;
  native view on Desktop / new tab in Web); read errors with `Retry`;
  `Sign in` dialog: browser authorization (Desktop system browser; Web
  preopened tab with `login_source=web` and theme, or copy-link), waiting,
  error, retry, `Copy sign-in link`, closing cancels the attempt; expired
  session — a one-time toast “Model unavailable. Please sign in…”.
- Sidebar account menu: `Sign out` only with a stored credential,
  confirmation (warns about running account-token tasks), failed sign-out
  keeps the menu for retry; `Feedback` opens the Feishu form with context
  (uid/version/device_info).
- Desktop onboarding (`settings/onboarding` Account steps): welcome →
  credit (recharge) → purpose/process/detail; progress in
  `ui-settings-account`; completion applies `ui-chat.transcriptView`,
  `ui-chat.performanceUsage`, `ui-settings.enabled`; skip rules; API-key
  bypass; overlay Desktop only.
- Account notifications/quota: `AccountQuotaNotice`, `AccountNotices`,
  `settings.notice`, `shell.quota-notice`; Top up/Cancel; toasts.

### 2.6. Agent presets

Source: `A/dsh-client-ui-agent-preset/README.md:30-44,51-58`,
`src/client/index.ts:314-321`.

- Tab `Agent presets` (order 20) shows **built-in** and **custom** preset
  card groups; the current default is highlighted, a card is selected as a
  whole; an empty group except custom is hidden; Creator stays visible.
- Actions: choose default (writes namespace `agent-preset-registry`;
  synchronizes the blank Session on the current new-task surface); `View
  configuration` — read-only YAML of the preset's plugin declarations
  (including `!!js` conditions), Escape closes the viewer and restores focus;
  open guides for shipped presets (read-only dialog); `Creator` — starts a
  new Creator task (`cordis` preset) when it is on the roster and a
  conversation flow exists.
- With `Show coding view` OFF: Standard, Chat, Creator and custom; ON adds
  PTC and Minimal. Turning it off resets a saved PTC/Minimal default to
  Standard; existing sessions do not change.
- API: `agentPresets/list`, `agentPresets/read`, `agentPresets/composed`;
  Host namespace `agent-preset-registry`; refusal → Toast with the reason;
  busy/fixed session does not accept staged selection.

### 2.7. Remote connection (Web only)

Source: `A/dsh-client-remote-connection/README.md:12,25-37,57-91,93+`,
`src/client/index.ts:153-161`.

- Tab `Remote connection` (order 25); not registered on Desktop (the
  Desktop window does not mount it). Requires `connection`,
  `connection.authentication`, `credentials`, `webServer`, `webApp`.
- Cards: shared sign-in guidance; **Access address**: URL (or tokenized
  login link for trusted loopback), `Copy`; wildcard/untrusted — clean URL;
  address prerequisite checks, errors with retry; **QR login**:
  `Create QR code` / regenerating spinner / countdown / expiry banner /
  cancel; QR link contains `?login=qr` and a credential in the fragment,
  single use; credential warnings; **Pairing requests**: list (sourceIp,
  authority), Approve/Deny, full-access warning, error + Retry; **Device
  management**: current device first, name, status
  Online/Waiting for connection/Pairing, last sign-in time, Sign out
  (confirm, toast) and Reload; **Add settings options** —
  `settings.remoteConnection.extensions` (list, order, id), panel
  replacement — `settings.remoteConnection.content`.
- APIs: `remoteConnection/pairingRequests`, `remoteConnection/decidePairing`,
  owner `loginUrl()`; cookies/QR exchange; `pollIntervalMs=1000`,
  `ticketLifetimeMs=120000`, `cookieMaxAgeDays=30` (defaults; README:25-35).

### 2.8. Plugins configuration pages (not Settings tabs)

Official **Plugins** page (`dsh-client-ui-plugin-manager` +
`dsh-client-ui-plugin-market`) has Installed/Discover tabs; official
built-in configuration pages live in the **Built-in plugin settings** group
in order: `Subagent`, `Web search and fetch`, `Agent loop`, `Shell`
(`A/dsh-client-ui-plugin-manager/README.md:28`). They register into
`plugins.item` through `ctx.configForms.whileServed(...)`, not into
`settings.section`.

| Package / page | Fields / actions (en) | Namespace / registration |
|---|---|---|
| `dsh-client-ui-settings-shell` — **Shell** | `Command timeout (ms)` (hint: how long one command may run before it is terminated); `Output cap per stream (bytes)` (hint: spills to temp file); `Overridden` badge + `Reset to default`; `Save`, `Saving…`, `readOnly`, `unavailable`, `invalidNumber`; empty field = reset; writes only on Save; draft lost on leave | `shell` (bash/pwsh); `src/client/index.ts:50-58`; README `:12,28`; locales `:13-27` |
| `dsh-client-ui-settings-agent-loop` — **Agent loop** | `Parallel tool calls` (upper bound of parallel-safe calls per step); `Overridden`, `Reset to default`, Save, validation | `agent-loop` (`maxParallel`); `src/client/index.ts:47-55`; README `:12,28`; locales `:12-24` |
| `dsh-client-ui-settings-subagent` — **Subagent** | `Limits`: `Maximum recursion depth` (integer ≥0), `Subagent parallelism limit` (integer ≥1) + info popovers; `Model selection`: `Default Subagent model` (`Same as parent agent`), `Allow agents to choose models for Subagents` toggle, `Models agents may choose` (multi-select), `Saved but currently unavailable`, `Loading models…`, Retry, conflict; one `Save` writes both namespaces; independent refusals; `Overridden`/`Reset` | `subagent`, `subagent-model-selection`; `src/client/index.ts:85-93`; README `:12,28-35`; locales `:26-65` |
| `dsh-client-ui-settings-web-search` — **Web search and fetch** | `Web search provider` and `Web fetch provider` menus (Automatic, DeepSeek Search API, DeepSeek server-side search, Direct fetch, DeepSeek Fetch API, plugin providers, `(not loaded)`); description under menu; guide link; `Results per search` 1–50 (default 10); `Maximum searches per request` (positive int, default 5); `Billing`: Automatic / Signed-in DeepSeek account / DeepSeek API key (+ hints); legacy `API key` and `Base URL` for `web-search-deepseek`; `Overridden`/`Reset to default`; Save; providers Retry | `web`, `web-search-deepseek`, `web-deepseek-api`; `src/client/index.ts:72-79`; README `:12,28-39`; locales `:21-65` |
| `dsh-client-ui-settings-session-log` — General→Data row | `Upload session log when using the official model API` toggle (see §2.3) | `session-log-deepseek`; `src/client/index.ts:27-38` |

### 2.9. Current Dark Harness state: what actually exists

| Fact | Lines |
|---|---|
| The React shell loads 14 official UI packages: slots, renderer, theme, shortcuts, responsive, session, layout, context-menu, sidebar, workspace, conversation, chat, input-trigger, commands. **No** `ui-settings`, `ui-settings-general`, `ui-settings-models`, `ui-settings-account`, `ui-agent-preset`, `remote-connection`, `ui-plugin-manager`, `ui-plugin-market` | `H:4188-4206` |
| `OfficialPanels` draws a hand-made flat panel; toolbar `Settings` / `Plugins` / `Market` (`H:835-862`); `settings` = `#dshr-settings-panel` | `H:328-330,384-441,864-994` |
| `loadSettings` calls 4 endpoints: `GET /v1/config/ui`, `/v1/config/model`, `/v1/config/quality`, `/v1/config/search` | `H:483-518` |
| **General**: only `<select id=dshr-settings-language>` with `en`, `ru`; `saveLanguage` → `POST /v1/config/ui`; the UI does not even show `credential_onboarding`, `default_preset`, `enter_to_send` that the server accepts | `H:876-906,520-559`; `SET:410-530` |
| **Models**: line `Active: provider / model`, `<select id=dshr-settings-provider>` from `model.routes` (6 static routes), `<input id=dshr-settings-model>`, `Save model` → `POST /v1/config/model` `{provider, model}` | `H:907-969,561-592`; `SET:19-26,190-309` |
| **Quality**: `<pre id=dshr-settings-quality>` with `JSON.stringify(settings.quality)`; not an official DSH tab — a hand-made section | `H:970-981`; `SET:562-828` |
| **Web search**: `<pre id=dshr-settings-search>` with JSON; no official Web search and fetch page | `H:982-993`; `SET:313-408` |
| **Plugins**: flat list of installed plugins with Enable/Disable toggle (`#dshr-plugins-panel`); no Installed/Discover, Official group, configuration pages | `H:995-1079` |
| **Market**: hand-made `#dshr-market-panel` (search, select index, preview, confirm install) | `H:1080-1240,657-775` |
| `configForms` in the shell is a stub: `get("ui-chat")` → `chatConfigState`, `get("ui-theme")` → `themeConfigState` with empty `values:{}` and `mutate/set/unset → Promise.resolve(true)`; other namespaces → `emptyConfigState`; `developerTools.enabled` — `nextObservable(true)` | `H:4275-4295` |
| `/v1/config-forms/{entry}` exists only for plugin-host frames: reads/writes `{value,revision}` JSON per entry (`cordis/config-forms/<entry>.json`) | `R/config_forms.rs:16-23,117-...`; `R/lib.rs:674-678`; `H:5795-5830` |
| Official `settings.describe/update/replace/mutate`, `credentials.describe/set/unset`, `models.catalog`, `settings/openSettingsDocument` are not implemented in `H` (no `remote.settings`, `remote.credentials`, `remote.models`) | `A/dsh-api-settings-controller/README.md`; grep of `H` |
| Already present but not wired to the panel: `/v1/config/providers`, `/v1/config/providers/{id}/check`, `/events`, `/discover`, `/welcome`, `HEAD/PUT/DELETE /v1/config/providers/{id}`, `/v1/credentials/describe`, `/v1/credentials/{reference}` | `R/lib.rs:564-592` |
| Panel languages: own `PANEL_MESSAGES` only `en`/`ru` (`H:1776-1870`); official 8 locales are not loaded | `H:1328-1370,1776-1870` |

### 2.10. I1 gap matrix (official → current)

| Area | Official 0.3.0-rc.4 | Current Dark Harness | Gap / requirement |
|---|---|---|---|
| Settings shell | Modal 824×800, 212 px nav, 5 `settings.section`, mobile strip <768, Esc/Mod+,/sidebar | Hand-made panel without navigation; toolbar `H:835-862` | **P0.** Vendor/wire `ui-settings` + `ui-settings-general`; register shell slots; match geometry/keyboard |
| General / Preferences | Language (8 languages), Appearance (3), Font size + fonts | Only Language en/ru (`H:876-906`) | **P0.** All 3 rows + 8 locales + real `configForms` |
| General / Chat experience | permission, transcript-view (3 sub-options), action-cards, developer-tools, performance-usage, new-file-preview | None | **P0.** Full list; wire `ui-settings.enabled` to `Show coding view`; `newFilePreview` default false |
| General / Interaction | composer-enter, link-opening, shortcuts | None | **P0.** Including binding editor and Restore defaults |
| General / Data | session-log toggle, Import DeepSeek chats | None | **P0.** Toggle; import dialog; namespace availability as in reference |
| General / Notifications | Empty until a plugin adds rows | None | **P0.** Reserved slot; empty and hidden |
| General / Updates | Update channel (desktop), Current version, Nightly unlock, Open configuration file | None | **P0** Web: Current version + Open config file (loopback); **P0** Desktop: channel + unlock |
| Models | Full editor (see §2.4) | provider select (6 routes) + model input + Save (`H:907-969`) | **P0.** Vendor `ui-settings-models` and wire to credentials/providers API; keep existing `provider/model` editing as a compatible path |
| Account | Tab, profile, balance, sign-in/out, onboarding, quota | None | **P0.** Needs account Remote/Host (`account/watch` and operations) + vendoring; with no service the section must be hidden as in reference |
| Agent presets | Roster, default, View config, guides, Creator | None (Rust has only internal `TurnPreset` coding/plan/question/orchestration) | **P0.** Need `agentPresets/list/read/composed` + namespace `agent-preset-registry`; map to existing presets |
| Remote connection | Web-only: access link, QR, pairing, devices | None | **P0** for Web build; do not show on Desktop. Need `remoteConnection/*` Host API |
| Plugins config pages | Shell, Agent loop, Subagent, Web search and fetch; order Subagent→Web search→Agent loop→Shell | None; Plugins is a flat list | **P0.** Vendor `ui-settings-shell`, `-agent-loop`, `-subagent`, `-web-search`; wire to `configForms`/`plugins.item`; pages only while namespace is served |
| i18n | 8 languages (`en, zh, ja, es, fr, de, ru, pt`), live switch | 2 languages (`en, ru`), own strings | **P0.** Official package dictionaries + switch without reload; `<html lang>` |
| Data/API | `settings.describe/update/replace/mutate`, `credentials.describe/set/unset`, `models.catalog`, `settings/openSettingsDocument`; `configForms.get(ns)` → `{value,base,user,revision,writable}` with revision fence and shared mirror; `settings/document-updated` | `/v1/config/*` + stub `configForms` (`H:4277-4289`); no single mirror; `POST /v1/config/model|search` without revision fence (`SET:235-309,366-408`) | **P0.** Implement a unified settings layer/Remote adapter with revision fence, 409 conflict, redaction; UI must not write around it |
| Custom sections | Official Settings has no `Quality`/`Web search JSON` | `H:970-993` — JSON `<pre>` | **P0.** Remove JSON placeholders from official tabs; move `Quality` (DSH-specific) to a separate DSH page/section outside `settings.section`; Web search — official Plugins page |
| Licenses | MIT, Copyright (c) 2026 DeepSeek | Official packages are not reflected in vendored attribution in this scope | **P0.** Attribution per §7 |

### 2.11. I1 acceptance criteria

All checks run on a temporary home (`--home /tmp/...`) without modifying
`~/.dshr`. Formulations are checkable via DOM/e2e and HTTP; “official”
labels come from the locale files of the 0.3.0-rc.4 packages.

| ID | Criterion | How to verify |
|---|---|---|
| **I1-01** | Settings opens from the sidebar and by command; modal 824×800 (≤viewport), nav 212 px; <768 px — fullscreen + horizontal strip; `Esc` closes, focus returns to trigger; `Mod+/` does not break it | e2e/Playwright: open/close, measure rect, check `aria`/focus; screenshot comparison |
| **I1-02** | Navigation contains exactly the official 5 sections in order `account`(-10), `general`(0), `models`(10), `agent-presets`(20), `remote-connection`(25); `account` hidden without credential and appears first after sign-in; `remote-connection` absent in the Desktop window | DOM query of nav (visible names), signed-out/in scenarios, Desktop and Web |
| **I1-03** | All rows of §2.3 are present with official labels/values: `language`, `appearance`, `font-size`, `permission`, `transcript-view`, `action-cards`, `developer-tools`, `performance-usage`, `new-file-preview`, `composer-enter`, `link-opening`, `shortcuts`, `session-log-deepseek`, `deepseek-chat-import`, `desktop-update-channel`, `current-version` (visibility conditions as in reference) | e2e: for each id find the control by accessible name; change value; close/reopen Settings; reload; value persisted and came from Host snapshot |
| **I1-04** | Language offers 8 languages; switching immediately changes labels (including the open panel), `<html lang>`, survives reload; missing translation falls back to en | e2e: run all 8 values, check `document.documentElement.lang` and 2–3 labels; reload |
| **I1-05** | Models: provider order (Account, DeepSeek API, third-party); full key never reaches DOM/logs/responses (only masked preview); Show/Hide, Replace, Clear (staged), Apply/Cancel, field errors; Add provider (both modes), model rows (id/name/contextWindow/maxTokens/Text/Image/reasoning levels), drag order, Delete with confirm, Restore defaults; Retry policy (inherited/transient/all, max retries, codes, Backoff) persists through settings mutate and survives reload; `Fetch available models` works against a fixture endpoint | e2e + HTTP log: assert no full key in body/logs; screenshots/selectors; regression: `GET /v1/config/model` keeps old semantics |
| **I1-06** | Account: without an account service the section is not registered; with it — first after sign-in, avatar/name/balance/recharge bonus/Usage/Top up/More info; sign-in dialog (copy-link, cancel, retry); sign-out with confirm from menu; section disappears after sign-out | e2e with mock account Remote (or real loopback sign-in if available): signed-out/loading/signed-in/error states; assert section absent without capability |
| **I1-07** | Agent presets: built-in/custom groups, default badge, changing default writes `agent-preset-registry` and changes the blank-session picker; `View configuration` opens read-only YAML, Esc closes and restores focus; Creator starts a `cordis` task; with `Show coding view` OFF PTC/Minimal are hidden and reset | e2e: card clicks, YAML dialog check, Host settings check; developer-tools toggle |
| **I1-08** | Remote connection (Web only): Access address + Copy; Create QR → QR/Countdown/Expiry/Cancel; pairing request Approve/Deny; devices list + Sign out/Reload; Desktop window does not show the section | e2e with mock `remoteConnection/*`: QR create/cancel/expire, approve/deny, sign-out; assert absence on Desktop |
| **I1-09** | Plugins page: Installed/Discover tabs; Built-in plugin settings in order Subagent, Web search and fetch, Agent loop, Shell; each page shows its fields/values/Override/Save/Reset from §2.8; page hidden if namespace is not served; Session-log toggle in General→Data | e2e: open each page, change value, Save, reload, check Host config; negative: namespace not served → no page |
| **I1-10** | Settings has no `<pre>` with Quality/Web-search JSON and no replacement of official tabs; `Quality` (if needed by DSH) is available separately and does not occupy `settings.section`; `Web search and fetch` is the official Plugins page; Brave/legacy config if needed is reachable there or on a separate DSH page | grep/DOM: no `JSON.stringify` inside `#dshr-settings-panel`; nav has 5 official ids; e2e Web search page |
| **I1-11** | `configForms.get(ns)` returns a real snapshot `{value, base, user, revision, writable}`; reads/writes go through the single Host document; stale `expected_revision` → 409/`settings/conflict`, draft preserved; after `settings/document-updated`/reconnect UI syncs; `writable=false` blocks writes | HTTP contract tests + e2e: two clients/tabs, concurrent write, conflict; reload; read-only home |
| **I1-12** | i18n: all official strings from 8 locales available (including ru); language chosen in Settings applies to official packages and DSH pages without reload; no raw keys | e2e text scan for `settings.*`/`common.*` keys; 8-language matrix; ru smoke |
| **I1-13** | Attribution: copied official files keep the MIT header/reference to the original; `THIRD_PARTY_NOTICES.md/.en.md` (and/or vendored registry) list `@deepseek-ai/<pkg>@0.3.0-rc.4`, repo `deepseek-ai/deepseek-harness`, commit/tag, path, MIT license; modifications noted (if any) | check notices and diff; package `LICENSE:1-20`; build does not strip notices |

---

## 3. I2 — Plugin market: 502 analysis

### 3.1. Observation from `~/.dshr/desktop.log`

```
433: {"timestamp":"2026-12-21T11:12:42.083982Z","level":"ERROR","fields":{"message":"response failed","classification":"Status code: 502 Bad Gateway","latency":"0 ms"},"target":"tower_http::trace::on_failure"}
434: {"timestamp":"2026-12-21T11:12:51.724964Z", ... "502 Bad Gateway","latency":"0 ms"}
435: {"timestamp":"2026-12-21T11:12:53.906317Z", ... "502 Bad Gateway","latency":"0 ms"}
```

Three 502s in 11.8 s, all with latency **0 ms**. Server of that run listened
on port 57448 (`DL:395-432`, start `1797851184`); the next run started
11:41:23 on port 54320 (`DL:436-473`). The log has no request path or error
reason — `tower_http::trace::on_failure` logs only classification/latency.

### 3.2. Affected routes and UI

| Route | Behaviour | Code |
|---|---|---|
| `GET /v1/plugins/market/indexes` | Always HTTP 200; for each source calls `fetch_index(url,false)` and puts `{url,error,code,message,…}` into the array element. This call is the first to poison the cache on failure; it is not the 502 in desktop.log | `IDX:1664-1741`; route `R/lib.rs:596-599` |
| `GET /v1/plugins/market/index?url=…` | `fetch_index` Err → `502` `{"error":…}` (raw string, no `code/message_key`) | `IDX:1816-1849`; `R/lib.rs:599-601` |
| `POST /v1/plugins/market/preview` | `listed_market_target` → `fetch_index` Err → `502` | `IDX:2077-2103,2132-2141`; `R/lib.rs:601-605` |
| `POST /v1/plugins/market/install` | same; before `confirm`/compatibility checks | `IDX:2187-2216`; `R/lib.rs:605-608` |

UI (React shell):
- `loadMarket(query,url)` (`H:657-711`): `GET /indexes` → picks the first
  `index.url && !index.error`; if none — **still** takes `indexes[0].url`
  (`H:665-670`) and calls `GET /index?url=…`; any non-2xx goes into generic
  `market.error` (`H:703-710`); no Retry/refresh button, `refresh` is never
  sent.
- `openPanel("market")` (`H:777-782`) calls `loadMarket`; the index select
  is at `H:1090-1100`; preview/confirm at `H:713-775`.
- `confirmInstall` (`H:743-775`) **ignores `result.ok`** after
  `POST /install`, immediately sets `notice: "Installed …"` and calls
  `loadMarket`.
- `desktop.log` has no path or error text; it is impossible to tell from
  the log which route returned 502.

### 3.3. Root cause (confirmed)

1. **Negative caching.** For `refresh=false`, `fetch_index(url, refresh)`
   looks at `cache().get(url)` with `CACHE_TTL = 300 s` (`IDX:39`) and stores
   **`Err` too** (`IDX:613-622`; `CacheEntry.result: Result<Value,String>`).
   Any first-fetch failure (network/DNS/TLS/20 s timeout/5xx CDN) becomes
   five minutes of “instant 502” on `/index|/preview|/install`, without
   contacting the source again. `refresh=true` can bypass the cache
   (`IDX:601-612`), but the UI never sends it.
2. **The UI selects a known-bad index.** With a non-empty error array,
   `loadMarket` takes `indexes[0].url` and calls `/index` again; the
   `/indexes` error (HTTP 200 with `error` per element) is not shown as the
   cause and has no Retry. The user sees a generic error, not “index
   unavailable, retry”.
3. **Aggravating factors.** The default index
   `https://cdn.dsh.so/market/index.json` is 13.7 MiB (`curl` 2026-12-21
   12:03Z: HTTP 200, `content-length: 13721034`); the HTTP client timeout is
   20 s (`IDX:315-327`), `Accept: application/json`, `redirect: none`; a
   transient failure easily lands in item 1. `list_indexes` fetches every
   source sequentially with no parallelism and no short-TTL error cache.
4. **False install success.** `install_from_index` returns
   `Ok(Json({"ok": output.status.success(), "output": …}))` even on non-zero
   npm exit (`IDX:2229-2255`, especially `:2238`); `confirmInstall` ignores
   `ok` (`H:758-766`) and shows “Installed”, then `loadMarket` may hit 502
   again. This is a separate I2 defect.
5. **Observability.** 502 responses do not log route/URL/reason;
   `desktop.log:433-435` has neither path nor `error` text. Cannot tell a
   network failure from a timeout/5xx without reproducing.

What exactly failed on the first request at 11:12 **cannot be recovered
from the log** (no reason). Verified: cdn.dsh.so currently answers 200 /
13.7 MiB; the 0 ms / 5 min mechanism reproduces against a local upstream
regardless of the original failure cause. Hypotheses for the first failure:
transient network/DNS/TLS, 20 s timeout on 13.7 MiB, 5xx/CDN. All produce
the same symptom through the negative cache.

### 3.4. Reproduction on a temporary home (without `~/.dshr`)

Stand: `target/debug/dshr` (build 2026-12-21 14:19),
`--home /tmp/dshr-gap-market-14670 --safe-mode --port 18090 --token gap-token`;
a local Python server on `127.0.0.1:18091` answers
`502 {"error":"synthetic upstream 502"}` to `GET /index.json`. Temporary
home `config.yaml`:
`plugins.market_indexes: [http://127.0.0.1:18091/index.json]`,
`allow_insecure_market_indexes: true`.

Result (2026-12-21 12:03:44Z):

| Request | HTTP | curl time | What happened |
|---|---:|---:|---|
| `GET /v1/plugins/market/indexes` | 200 | 5.0 ms | one upstream hit; element `error: "...answered HTTP 502"`; the error was cached |
| `GET /v1/plugins/market/index?url=…` (1st) | 502 | 2.6 ms | from cache, upstream untouched |
| `GET /v1/plugins/market/index?url=…` (2nd) | 502 | 1.3 ms | from cache |
| `POST /v1/plugins/market/preview` | 502 | 3.4 ms | from cache, before body validation |
| **Total upstream hits** | | | **1** (`GET /index.json`) |

Stand server log (same format as `desktop.log`):

```
... 12:03:44.779Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"1 ms"
... 12:03:44.788Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"0 ms"
... 12:03:44.798Z ERROR response failed ... "Status code: 502 Bad Gateway","latency":"2 ms"
```

This verbatim repeats `desktop.log:433-435` (three 502s, latency 0 ms, no new
upstream requests). The stand was stopped after collecting logs; the
temporary home stayed only in `/tmp`.

### 3.5. I2 acceptance criteria

All checks use a temporary home and a local fixture index; no external
network is needed (except a separate default-index smoke test).

| ID | Criterion | How to verify |
|---|---|---|
| **I2-01** | **Index errors do not stick for 300 s.** After a fetch failure and upstream recovery (fixture: 1st response 502, 2nd — 200 with valid index.json), the next `GET /index` (or UI `Retry`) gets 200 and the plugin list; recovery ≤ 2 s from Retry. Allowed implementations: do not cache `Err`; bounded negative TTL (≤ 1–2 s) + `refresh=true`; single-flight with forced retry. Test: mock upstream counts hits; after recovery hits increases | HTTP test + unit on `fetch_index` (Err not reused beyond TTL); e2e UI Retry |
| **I2-02** | **UI shows reason and Retry.** On `GET /index`/`/indexes` failure the Market/Discover panel shows a localized message with URL (redacted) and reason, and a `Retry` button; click makes a new upstream request; on success — the list; no endless “loading” or “0 plugins” without explanation. If `/indexes` returned only error elements, UI does not pretend the index is valid | e2e: fixture 502 → message + Retry; switch upstream to 200 → Retry → plugin cards; screenshot/text |
| **I2-03** | **List/search/index selection work.** A valid format-1 fixture index (several plugins, versions, categories/labels/sort) is served by `/index`: `total`, `plugins`, `nextOffset`, `metadata`; UI shows cards and search/filters (or official Discover); switching between two indexes persists | e2e + HTTP contract `IDX:1816-1980` |
| **I2-04** | **Preview + confirm install.** `POST /preview` returns the exact target: `name`, `version`, `spec`, `npm_spec`, `source`, `compatibility`, `requires_confirmation:true`, `lifecycle_scripts.blocked_by_default:true`; `POST /install` without `confirm:true` → 400; incompatible `engines.dsh` → 400; `official_block_reason` → 400; foreign/unknown index URL → 404/400; plain-http without opt-in → 400. After `confirm:true` with a fixture (local npm package or `git+file://`) installation really creates the profile record/bundle, the plugin appears in `/v1/plugins/installed`/`status` and loads; a repeat install does not break the profile | e2e with local npm/git fixture; check profile files + `/v1/plugins/installed`; handshake |
| **I2-05** | **Install failure is not masked.** If the install command exits nonzero/fails/times out, the server returns a non-2xx (or `{ok:false, output, code}`), UI shows the message/output and **not** “Installed”; index state/list stay consistent. `install` timeout 180 s → 504 with a localized message; the install process does not keep running after timeout | fixture npm exits 1 → HTTP/UI check; e2e/unit on `confirmInstall`; assert no “Installed” |
| **I2-06** | **Observability.** Every market 502/504 is logged with route, redacted URL, reason, `cache hit/miss`, duration and upstream attempt; three consecutive errors do not look like 0 ms without an attempt. Stand `desktop.log` has `cache=hit` for 2nd/3rd error and `cache=miss` for the first | grep e2e logs; unit on log format |
| **I2-07** | **Timeout/network do not become a 5-minute block.** A slow (>20 s) or unreachable index yields a clear `timeout`/`could not fetch` error with Retry; after network recovery Retry succeeds immediately. Smoke on a clean home with default `https://cdn.dsh.so/market/index.json`: either the list loads or an error+Retry is shown (never a “forever” 502) | slow fixture (sleep 21 s) + Retry; manual 13.7 MiB smoke; record timings |

---

## 4. I3 — Response latency and missing assistant_message

### 4.1. Observation from session `ses_01a294a7-4673-7386-8591-9fcb0849c7fe`

- Second turn: `turn_start` seq 34, `2026-12-21T11:41:59.369667Z`
  (`LS:34`), `user_message` seq 35, same timestamp.
- Up to seq 92 — 34 `assistant_message`, tool_use/tool_result; measured
  `latency_ms` of all assistant_message: 1–5.8 s (max 5773 ms).
- `assistant_message` seq 91, `11:44:33.014523Z` (tool_use `bash`);
  `tool_result` seq 92, `2026-12-21T11:44:34.267759Z` (`LS:91-92`).
- After seq 92 the file has **no** `assistant_message`, `assistant_attempt`
  or `turn_end`; size 358136 bytes, mtime `11:44:34.267888Z`; `summary.json`:
  `events:92, last_seq:92, turns:2, failed:false` — the last turn is not
  finished. The file did not change by 12:00Z (observation “>5 minutes”).
- `DL:436-473`: server started 11:41:23Z on port 54320; no later error/stop
  records. At 12:02Z nothing listened on 54320 (`lsof`/`ps`), i.e. the
  app/server was closed before retry exhaustion; that is why the journal has
  no terminal error either.
- `desktop.log` does not log LLM requests/retries, so the upstream failure
  cause is invisible; by code, it is the `send_with_retry` window.
- Official `ui-chat` can close an interrupted turn on process restart:
  `message.failure.interrupted` — “The DSH process exited before this turn
  finished … the turn was closed when DSH restarted. Unfinished tool calls
  have unknown outcomes.” (`A/dsh-client-ui-chat/src/client/locale.ts:429-431`).
  A search for `interrupted`/`process exited before this turn` in
  `crates/server/src`, `crates/agent/src`, `crates/session*/src` finds
  nothing: an unfinished turn after restart remains without a terminal
  record (`summary.failed=false`, `last_seq=92` in the observed session).

### 4.2. Code: why silence can exceed 5 minutes

1. `DeepSeekProvider::new` builds `reqwest::Client` with
   `.timeout(Duration::from_secs(120))` (`LLM:143-147`). This is the
   **total** request timeout including body reads (reqwest 0.12
   `TotalTimeoutBody`, `body::response`), not an idle timeout.
2. `stream()` calls `send_with_retry(&url,&body,&cancel).await?`
   (`LLM:265-277`), then reads `bytes_stream()` (`LLM:280-313`).
3. `send_with_retry` (`LLM:193-235`):
   - `authorize(...).send().await` — **without `tokio::select!` on
     `cancel`**;
   - `Ok(response)` non-success → retry if `plan.should_retry(code)` and
     `plan.has_attempts_left(attempt)`; delay = `plan.delay(attempt,
     retry_after)`;
   - `Err(err)` → retry by `failure_code` (`is_timeout → TIMEOUT`, else
     `TRANSPORT`), same delay; when exhausted → `LlmError::Transport`;
   - `sleep_or_cancel` **respects** cancel only between attempts
     (`LLM:336-341`).
4. `RetryPlan::default`: `max_retries: 5` (= 6 attempts), initial delay
   500 ms, exponential ×2, max delay 10 s, 10% jitter, retryable codes:
   `EMPTY_RESPONSE, RATE_LIMIT, SERVER, TIMEOUT, TRANSPORT`
   (`RETRY:24-34,125-133,189-195`).
   **Worst-case silence to first error:** 6 × 120 s + (0.5+1+2+4+8) s
   (±10%) ≈ **735 s ≈ 12 min 15 s**. After 5 minutes you are still inside
   attempt 3; there is no UI/journal event during that time.
5. `Agent::run_turn_impl`: after `append_batch(step_events)` with
   `tool_result`, the loop advances to the next step; `maybe_compact`
   (normally a no-op, `AG:485-495`; `crates/compaction/src/lib.rs:89-93`:
   2 turns ≤ keep_last 2 → false), then
   `provider.stream(request,cancel).await` (`AG:507-527`); the
   `assistant_message` is not written until the **full** response arrives
   (`AG:529-575`). Text deltas go only through `observer.on_text` →
   `ServerEvent::Text` (`AG:532-538`, `TR:71-140`); during `send()`/retry
   there are neither deltas nor retry events.
6. `ServerEvent` has no “retry/attempt” type (`TR:75-139`), and the SSE
   handler only forwards broadcast events and `KeepAlive::default()`
   (`T:1201-1229`; keepalive = `:` comments every ~15 s, not `data:`). The
   React shell handles only `text`, `tool_start`, `tool_end`, `approval`,
   `question`, `done/cancelled/error/resync` (`H:4482-4545`). Official
   `ui-chat` has `message.retry.active/scheduled/countdown/failure` strings
   (`A/dsh-client-ui-chat/src/client/locale.ts:416-430`), but the Rust agent
   never emits them → both UX and event contract diverge.
7. A timeout after response headers is **not retried**: a
   `bytes_stream` read error (`LLM:298-301`) leaves `stream` as
   `LlmError::Transport`; `AG:540-547` writes `assistant_attempt` +
   `turn_end(Error)` and returns `AgentError::Llm`. Thus a request that is
   already streaming >120 s is cut at 120 s **without** retry, while a
   request that never returns headers may stay silent for ~12 min — an
   asymmetry.

### 4.3. Reproducible scenario (actual run 12:05–12:07Z)

Stand (temporary home, `~/.dshr` untouched):

1. Mock upstream `127.0.0.1:18093`: `POST /v1/messages` reads the body,
   writes a timestamp to a log and **never sends headers** (sleep 600);
2. `target/debug/dshr --home /tmp/dshr-gap-latency-home --profile default
   --safe-mode serve --port 18094 --token gap-token --no-tools` with
   `DEEPSEEK_API_KEY=gap-test-key DEEPSEEK_BASE_URL=http://127.0.0.1:18093`;
   `config.yaml`: `model.provider=deepseek, model.name=deepseek-flash,
   reasoning_effort=high`;
3. Create a session, open SSE `GET /v1/sessions/{id}/events?token=gap-token`,
   send `POST /v1/sessions/{id}/turns {"prompt":"ping"}`;
4. After 3 s — session B: same turn, 2 s later
   `POST /v1/sessions/{B}/cancel`;
5. Wait 122 s and collect journal/SSE/mock log.

Observation:

| What | Result |
|---|---|
| Mock POST from session A | offset **+0.02 s** from start |
| Mock POST from session B | offset +3.07 s |
| Mock POST A (retry #1) | offset **+120.56 s** — 120 s timeout + ~0.5 s jitter backoff |
| SSE A (`/events`, 127 s) | **0 `data:` lines**, only 8 keepalive comments `:` (24 bytes); no text, error, or attempt |
| Journal A | only `session_created`, `turn_start`, `user_message`; no assistant_message/attempt/turn_end; summary `events=3` |
| B: cancel → SSE `cancelled`/turn_end | `POST /cancel` returned `{"cancelled":true}` immediately, but `turn_end(cancelled)` was written only **+117.98 s** after cancel (B turn_end timestamp = B start + 120.02 s); SSE B received `data: {"type":"cancelled",...}` only then; no retry POST from B |
| B: `/v1/sessions/{B}/queue`/busy | B stays `busy=true` all this time; a new `/turns` → 409 until terminal |

Conclusion: **five minutes of silence after `tool_result` is not a “lost
answer” but the code-specified window of 120 s timeout + retries in which
there is not a single event.** After attempts are exhausted
(`end_with_attempt`, `AG:859-880`) `assistant_attempt` + `turn_end(Error)`
and SSE `error` should appear, but the observed server was closed earlier
(at ~12:00Z the file is unchanged and the port is not listening); the exact
close time is absent from the logs.

### 4.4. Other I3 defects (must be fixed)

1. **Cancel does not interrupt in-flight `send()`** — `send_with_retry` does
   not race `send()` with `cancel.cancelled()`; `select!` exists only in
   `sleep_or_cancel` and stream reading. In the repro cancel waited 117.98 s.
   While the request hangs, `runtime.busy=true` (`T:686-692`) → new turn gets
   409, queue does not start (`T:907-912`), the UI Stop button looks dead.
2. **Compaction error writes no `turn_end`.** `maybe_compact(...).await
   .map_err(|e| AgentError::Llm(e.to_string()))?` (`AG:485-495`) exits
   `run_turn_impl` without `end_with_attempt`; spawn (`T:859-913`) sends SSE
   `error` only in the `Err(error)` branch, but the journal gets no terminal
   event. With a compaction threshold below actual context and a failing
   summarizer, the response is lost forever (journal has
   `tool_result`/`assistant_message` without `turn_end`). Likewise an
   `Err(error)` from `policy.check` (`AG:821-824`) returns without
   `turn_end`. `TurnDelivery` must catch this.
3. **No retry/attempt progress events.** `ServerEvent` (`TR:75-139`) has no
   `retry`, `attempt`, `stream_idle`, `done` progress; the frontend does not
   know a request is retrying. Official DSH shows `Retrying model request` /
   `Waiting to retry model request` with `{retry}/{maximum}`, countdown and
   `failure` (`A/dsh-client-ui-chat/src/client/locale.ts:416-430`).
4. **Total 120 s timeout on the stream** cuts long answers and does not
   reuse retry (see §4.2 item 7). Decide: per-chunk idle timeout or total
   with explicit status/retry; tests must pin it.
5. **`assistant_attempt`/`turn_end` are not written while retrying** — fine
   for an in-flight request, but UI/journal need a heartbeat or retry event,
   otherwise “working” is indistinguishable from “hung”.
6. **Logs contain no LLM events** (`desktop.log` — only MCP/start/`tower_http`
   errors); cannot tell from the log whether a timeout/retry happened. Need
   structured logging of attempt/retry/terminal with session id, no secrets.
7. **No reconciliation of interrupted turns on restart.** Official
   `ui-chat` shows `message.failure.interrupted` and closes a turn when the
   DSH process exited before it finished (`locale.ts:429-431`); Rust has no
   such code. After restart/kill the session remains with a hanging turn
   without `turn_end`/`assistant_attempt`; UI/`summary` do not report the
   interruption.

### 4.5. I3 acceptance criteria

| ID | Criterion | How to verify |
|---|---|---|
| **I3-01** | **No silence >5 s during a turn.** From turn acceptance to terminal (assistant text/tool/error/cancel) an SSE semantic progress event arrives every ≤2 s: `text`/`tool_start`/`tool_end`/`retry`/`heartbeat` (with `attempt`, `max`, `deadline`). UI shows state (including retry status with `{retry}/{maximum}`, countdown, failure reason) instead of an empty “Deep diving”. | mock upstream stall: SSE log must contain `retry`/progress ≤2 s after attempt start; e2e screenshot/text; manual scenario §4.3 |
| **I3-02** | **Bounded wait budget.** With default retry policy and a hung provider, first visible `retry` ≤2 s, attempt transitions are events; total time to terminal `error` ≤ **180 s** (or another explicitly documented/configurable limit ≤180 s), not 735 s. If `max_retries` is raised in Models, UI shows the larger budget; with retries disabled, error ≤125 s. | same stand: measure `t_terminal - t_start`; retry config via Settings; unit on budget calculation |
| **I3-03** | **Immediate Stop.** `POST /v1/sessions/{id}/cancel` during hung `send()`/backoff → SSE `cancelled` and `turn_end(cancelled)` ≤ **1 s** (≤2 s allowed on CI), `busy=false`, queue can start; HTTP cancel response does not replace actual cancellation. | repro §4.3: cancel after 2 s; measure time to `turn_end`/SSE; currently 117.98 s — FAIL |
| **I3-04** | **Every terminal is written to the journal.** After retry exhaustion, stream error, `maybe_compact` error, policy error, cancel or `max_steps`, `session.v1.jsonl` has `turn_end` (and `assistant_attempt` for an error without assistant_message); `summary.failed`/status consistent; SSE gets `error`/`cancelled`/`done`; after terminal `busy=false` and next `/turns` → 200. No path “SSE error without turn_end”. | unit/integration: mock failure on each path; inspect JSONL; e2e: next turn accepted after error/retry-exhausted |
| **I3-05** | **Retry transparency.** `ServerEvent` + React shell support retry events (attempt/max/delay/failure; no secrets/response bodies), UI shows official `message.retry.*` strings; cancel during backoff → `cancelled`; `Retry-After` respected and visible. | unit SSE contract; e2e mock 429/503 with Retry-After → countdown shown; cancel |
| **I3-06** | **Streaming and timeout.** After headers, a response taking longer than 120 s is not silently cut: either idle timeout counts only the pause between chunks, or total timeout emits an explicit `error/retry` event and retries per policy. Mock: `message_start`, pause >120 s, `message_stop`; and mock: pause in the middle → SSE status/error ≤2 s after timeout, partial text not lost without a message. | mock SSE server (Python), two scenarios; measure; inspect journal |
| **I3-07** | **Queue.** While turn A hangs/retries, `POST /turns` for a second message → 409 (or queue via `/queue`); UI puts it in the persisted queue; after A terminal (done/error/cancelled) queue starts FIFO exactly once, `ServerEvent::TurnStarted`/`Queue` consistent, turn B gets terminal; cancelling A neither loses nor duplicates B. | integration: mock stall → cancel/error → check queue.json + journal/SSE order |
| **I3-08** | **No busy leak.** After any terminal (including compaction/policy error) `runtime.busy=false`, `cancel=None`; new turn accepted; `summary`/`last_seq` updated. | integration on every error path; `POST /turns` after error |
| **I3-10** | **An interrupted turn is closed on restart.** If the process exited before terminal, after the next open/start of the Host the turn gets a visible terminal: `assistant_attempt` + `turn_end(Error)` (or an `interrupted` record), UI shows a localized message in the spirit of `message.failure.interrupted` (unfinished tool calls have unknown outcome), `summary.failed`/status consistent; resending does not create a second active turn. | integration: kill the server during a mock-stall turn, restart on the same home, open the session; check JSONL/summary/UI; currently `LS` after seq 92 has no terminal |
| **I3-09** | **Regression scenario from the session.** Reproduce a turn with ≥50 tool_result (or the session file) + stalled provider: after `tool_result` UI is silent no more than 2 s; if the provider answers, assistant_message appears; if not — visible error ≤180 s and turn_end; no “hung” `summary.failed=false` without terminal. | e2e on temporary home; compare with `LS:91-92`; timing report |

---

## 5. I4 — TLA+: inventory and new models

### 5.1. Baseline

- `formal/` has 3 models / 5 configs: `ApprovalGate.tla`
  (`ApprovalGate.cfg`, `ApprovalGateLive.cfg`), `ClientAssets.tla`
  (`ClientAssets.cfg`), `CordisSupervisor.tla` (`CordisSupervisor.cfg`,
  `CordisSupervisorLiveness.cfg`). `./formal/run_tlc.sh` (2026-12-21 12:04Z)
  → `all models checked` (`FR:50-56,88-93`; `FOR:48-56`).
- Existing models cover only approval-gate, client-asset capability
  tickets and the Cordis sidecar lifecycle (`FOR:111-125`).
  `docs/plans/2026-12-21-tla-coverage-audit.md` records: turn loop, LLM,
  SSE, queue, `ask_user` and waiting for an answer are **outside TLA**.

### 5.2. Inventory of harness functional protocols

| Protocol | Implementation (source) | TLA today | Not covered / new model |
|---|---|---|---|
| Approval gate (pending/approved/denied/executed, cancel) | `crates/agent` (`AG:734-838`), `ApprovalGate.tla` | ✅ `ApprovalGate` (safety), `ApprovalGateLive` (liveness) | no `ask_user`; question/answer and 300 s timeout absent — `TurnDelivery` |
| Client-asset capability tickets | `crates/server` (asset serving), `ClientAssets.tla` | ✅ `ClientAssets` | ok |
| Cordis sidecar lifecycle / reload / generations | `crates/cordis`, `CordisSupervisor.tla` | ✅ `CordisSupervisor` (+liveness) | ok; real timings not modelled |
| `ask_user` / Question gate (pending question, answer, timeout 300 s, cancel) | `TR:142-186` (`HttpPrompt::ask`), `AG:765-793`; `T:1112-1118,1179-1198` | ❌ (Rust tests only) | **TurnDelivery**: `AskUser/Answer/Cancel`; terminal ⇒ no pending question; answer liveness under fairness |
| Turn loop: user → LLM → tool_use → tool_result → next step → final | `AG:453-845` (`run_turn_impl`), `T:585-916` | ❌ | **TurnDelivery**: turn stages, terminal, `assistant_attempt`, no silent/lost turn |
| LLM retry/timeout/cancel | `LLM:143-147,193-235,265-341`; `RETRY:32-34,125-195` | ❌ | **TurnDelivery** (attempt/timeout/retry/cancel) + timed tests; optional separate `AttemptBudget` |
| SSE broadcast delivery / lag / resync | `TR:45-46,71-140`; `T:1201-1229`; `H:4482-4545` | ❌ | **TurnDelivery** (live event vs persisted journal); `SSEReplay` future (at-least-once/duplicates/lag) |
| Persisted follow-up queue / busy flag / drain | `T:292-470,686-692,907-912`; `session .../queue.json` | ❌ | **TurnDelivery** (`QueueAdd/Drain`, FIFO, no concurrent turn) |
| Session journal append / resume / summary | `crates/session-jsonl`, `session.v1.jsonl`, `summary.json` | ❌ (persistence tests) | **TurnDelivery** (terminal record); `SessionPersistence` future |
| Settings writes / revision fence / shared mirror | `SET:119-139,477-530,735-828`; `R/config_forms.rs:117-...`; `H:4277-4289`; `config.revision` | ❌ | **SettingsWrite** (stale reject, no lost update, atomic visibility, conflict) |
| Market index fetch/cache/preview/confirm/install | `IDX:39,315-352,601-622,1816-1980,2024-2256`; `H:657-775` | ❌ | **MarketInstall** (negative cache, TTL, preview target/confirm, compatibility, lifecycle opt-in, install result) |
| Plugin install/toggle/update/remove/reload | `R/plugin_registry.rs`, `R/plugin_control.rs`, `R/plugin_proxy.rs`; `CordisSupervisor` covers reload only | ⚠️ partial | **MarketInstall** for install; `PluginLifecycle` future for toggle/remove/update |
| Workspace file access/session scope/limits | `fs_api.rs`, `workspace-files/*` (`R/lib.rs:707-720`) | ❌ | `WorkspaceAccess` future (path/session confinement; 64 KiB / 32 MiB limits) |
| MCP startup/timeout/fallback | `mcp_setup`, `desktop.log` WARN | ❌ | `McpStartup` future (timeouts, connected/unavailable, no tool leak) |
| Account / credentials / token lifecycle | account Remote, `api-settings-controller`, credentials | ❌ | `AccountLifecycle` future; `SettingsWrite` covers settings writes only |
| Model provider config reload / apply | `models_api::apply_settings` (`SET:295-308`) | ❌ | `SettingsWrite` + `ModelApply` future |

### 5.3. New TLA models and invariants (minimum)

All three models are separate `.tla` + `.cfg` files in `formal/`; pairs must
be added to the manual `pairs` array in `formal/run_tlc.sh:35-41` and to
`FR:50-56` / `FOR:48-56`.

#### 5.3.1. `TurnDelivery.tla` (+ `TurnDelivery.cfg`, `TurnDeliveryLive.cfg`)

- **Purpose:** relate the persisted turn (`user_message`/`turn_start` →
  `assistant_message`/`tool_use`/`tool_result`/`assistant_attempt` →
  `turn_end`), live SSE delivery, `ask_user`/approval and the queue. No
  cryptography/network/real seconds; timings are I3 tests.
- **Constants:** `Sessions = {s1}`, `Prompts = {p1,p2}`, `Tools = {ask_user,
  bash, read}`, `MaxRetries = 5` (or `Attempts`), `MaxSteps`.
- **Variables:** `state[s] ∈ {idle, model_wait, streaming, tool_pending,
  awaiting_question, terminal_done, terminal_error, terminal_cancelled}`;
  `busy[s]`; `journal[s]` (sequence/set of event tags);
  `pendingQuestion[s]`, `pendingApproval[s]`; `queue[s]` (sequence);
  `attempt[s]`; `cancelRequested[s]`; `liveEvents[s]`.
- **Actions:** `UserSend(s,p)` (idle → model_wait, writes turn_start +
  user_message, busy'=true); `QueueAdd(s,p)`; `ModelAttemptStart(s)`;
  `ModelRespondText(s)`; `ModelRespondToolUse(s,t)`; `ToolStart(s,t)`;
  `ToolResult(s,t)`; `Continue(s)` (→ model_wait); `AskUser(s)` (→
  awaiting_question + pendingQuestion); `Answer(s)` (→ tool_result +
  Continue); `CancelRequested(s)`; `AttemptTimeout(s)`; `AttemptRetry(s)`
  (attempt < MaxRetries, backoff, same turn); `AttemptFail(s)` (terminal
  error + assistant_attempt + turn_end); `Finish(s)` (terminal done +
  assistant_message + turn_end); `CancelCommit(s)` (synthetic tool_results
  for all open tool_use + turn_end Cancelled; clears
  pendingQuestion/pendingApproval); `DrainNext(s)` (terminal → next from
  queue); `DeliverEvent(e)` / `LoseEvent(e)` (SSE may lose/delay a live
  event; persisted journal is the source of truth).
- **Safety invariants:**
  - `TypeOK`;
  - `AssistantOnlyAfterStart`: `assistant_message`/`tool_use` only after
    `turn_start`+`user_message`;
  - `ToolUseMatched`: in a terminal state (except error before execution?)
    every `tool_use` has exactly one `tool_result` (including the synthetic
    `turn cancelled before a tool result` for cancel, `AG:952-978`);
  - `TerminalClean`: `terminal_* ⇒ pendingQuestion = {} ∧ pendingApproval = {}`;
  - `TerminalRecorded`: `terminal_done ⇒ turn_end(Completed)`;
    `terminal_error ⇒ assistant_attempt ∨ assistant_message ∧ turn_end(Error)`;
    `terminal_cancelled ⇒ turn_end(Cancelled)` — **no terminal without
    turn_end**;
  - `BusyExclusive`: `busy[s] ⇒ state ≠ idle`; `state=tool_pending ⇒
    pendingApproval` only under ask policy;
  - `QueueFIFO`: `DrainNext` order equals `QueueAdd` order, no duplicates/loss;
  - `NoConcurrentTurns`: at most one active turn per session;
  - `NoLostResponse`: once a turn is accepted (turn_start in journal), it
    cannot disappear without a terminal event (this catches the
    `maybe_compact` defect — on compaction error no `turn_end`; add a
    `CompactionFail` branch without `end_with_attempt` as a counterexample
    before the fix).
- **Liveness (`TurnDeliveryLive.cfg`):**
  - `AcceptedTurnEventuallyTerminal`: under `WF_vars` for provider
    (`ModelRespond`/`AttemptTimeout`/`AttemptRetry`) and `Answer`/`Finish`,
    every `turn_start` eventually reaches a terminal;
  - `PendingQuestionResolved`: `pendingQuestion ≠ {} ~> pendingQuestion =
    {} ∨ terminal_cancelled` (under fairness of user and timeout);
  - `RetryEventuallyTerminal`: if the provider always answers with an error,
    after `MaxRetries` attempts `terminal_error` occurs (no infinite retry
    storm);
  - **Limitation:** this is “eventually”, not “within N seconds”; TLA cannot
    express real time — 120 s/180 s need I3-02 timed tests. Record this in
    the model comment and `FR`.
- **Counterexample before the fix:** `CompactionFail` without
  `end_with_attempt` → violates `TerminalRecorded`/`NoLostResponse`;
  `CancelRequested` during `ModelWait` must not release the turn before
  `AttemptTimeout` — the model explicitly distinguishes `CancelRequested`
  from `CancelCommit` to document the 117.98 s defect (I3-03) and not
  “prove” it absent.

#### 5.3.2. `MarketInstall.tla` (+ `MarketInstall.cfg`)

- **Purpose:** `/v1/plugins/market/*` protocol: index fetch + cache
  (including negative), source selection, preview, confirm, compatibility,
  lifecycle scripts, install result, UI error/retry.
- **Constants:** `Indexes = {i1}`, `Plugins = {p1}`, `Versions = {v1}`,
  `RuntimeVersion`, `NegativeTtl = 2` (ticks), `CACHE_TTL`, `ScriptsPolicy`.
- **Variables:** `cache[i] ∈ {empty, ok(index), error(reason)}`;
  `cacheAge[i]`; `selected[i]`; `preview` (the exact target shown);
  `confirmed`; `installed`; `scriptsOptIn`; `busy`; `upstreamHealthy[i]`;
  `lastInstallResult ∈ {none, ok, fail}`.
- **Actions:** `Fetch(i)` (empty/expired); `FetchOk(i)` (upstream → cache
  ok); `FetchFail(i)` (**cache error**); `ReadCache(i)` (if `cacheAge < TTL`
  return cached error — the current bug); `Expire(i)` (age≥TTL → empty);
  `UpstreamRecover(i)`; `Select(i)`; `Preview(p,v)` (listed version only →
  target); `RejectUnconfirmed`; `InstallStart`; `CheckCompatible`;
  `CheckScripts`; `InstallRun`; `InstallOk`; `InstallFail`; `Retry`.
- **Invariants:**
  - `OnlyConfiguredIndex`: install/preview only for `selected` from a
    configured source;
  - `InstallRequiresPreview`: `InstallRun` only after `Preview(p,v)` for the
    same exact target (version+spec+commit);
  - `InstallRequiresConfirm`: without `confirmed` → `RejectUnconfirmed`, no
    `InstallRun`;
  - `NoIncompatibleInstall`: incompatible `engines.dsh` → refusal before run;
  - `ScriptsOnlyWithOptIn`: `allow_lifecycle_scripts`/approved builds only
    with explicit confirmation; default npm env `npm_config_ignore_scripts=1`;
  - `NoFalseInstalled`: `lastInstallResult=ok` only after `InstallOk`, not
    on HTTP 200 with `{ok:false}` (see I2-05);
  - `OriginTruthful`: with `cache[i]=error`, `ReadCache` never returns
    `ok`; with `ok`, never an old/foreign index;
  - **`ErrorNotSticky`** (counterexample to current code): after
    `UpstreamRecover` and TTL expiry (or `Retry`/`refresh=true`) the next
    request must get `ok`, not the cached error; in current `IDX:601-622`
    the error lives 300 s → TLC finds `FetchFail → ReadCache(error) × N →
    UpstreamRecover → ReadCache(error)` (violating
    `ErrorNotSticky`/`RetryEventuallySucceeds`).
  - `InstallFailureVisible`: `InstallFail` ⇒ UI/HTTP not `ok`;
  - express TTL in ticks, not real seconds; note `CACHE_TTL=300` in a
    comment/constant.
- **Liveness (optional):** `Preview → (InstallOk ∨ InstallFail)` under
  installer fairness; `UpstreamRecover → <> cache ok` under
  `Retry`/TTL expiry.

#### 5.3.3. `SettingsWrite.tla` (+ `SettingsWrite.cfg`)

- **Purpose:** Settings write (UI/Models/General/Quality) through the Host
  document: read → stage → commit with `expected_revision`, 409 conflict,
  shared mirror, two files `config.yaml` + `config.revision`.
- **Constants:** `Writers = {w1,w2}`, `Entries = {e1,e2}`, `Ops = {set,
  unset}`, `InitialRev = 0`.
- **Variables:** `config` (map), `revision` (nat), `lock`
  (`free|held(w)`), `draft[w]` (value+baseRev), `mirror[w]` (last accepted
  snapshot), `crashPoint ∈ {none, afterConfigWrite}`, `committed[w]`.
- **Actions:** `Read(w)` (snapshot `{value,base,user,revision,writable}`);
  `Stage(w,op)`; `Commit(w,expectedRev)` (only if `lock=free`, check
  `expectedRev=revision`, else `RejectStale(w)`); `WriteConfig` (atomic
  rename `write_user_config`, `config/src/lib.rs:840-853`);
  `BumpRevision` (`write_config_revision`, `SET:54-66`); `CrashBetween`
  (after `WriteConfig`, before `BumpRevision`); `Recover` (reload from
  disk); `Reload(w)`; `MirrorEvent(w)` (`settings/document-updated`).
- **Invariants:**
  - `TypeOK`;
  - `StaleRejected`: `Commit` with `expectedRev ≠ revision` changes neither
    `config` nor `revision`, returns conflict (409);
  - `RevisionMonotonic`: `revision' ≥ revision`; a successful `Commit`
    increments exactly by 1; `set`/`unset` of one field does not reset
    others;
  - `NoLostUpdate`: if `Commit(w,expectedRev)` is accepted, it applies to
    the latest `config`, not a stale draft (read-modify-write under
    `settings_lock`, `SET:491-494,522-523`);
  - `MirrorConsistent`: `mirror[w]` after response/event equals
    `{config, revision}`; a conflicting client does not overwrite its draft;
  - `RejectedNoMutation`: `RejectStale`/validation do not change files;
  - **`ConfigRevisionAtomic` / `CrashRecoverable`**: no observable state
    where `config` is new but `revision` is old after `CrashBetween`; with
    the current two independent renames (`SET:124-139`,
    `config/src/lib.rs:840-853`) such a state is reachable: after crash a
    client with old `expectedRev` can pass the check and overwrite the new
    config (lost update) → TLC must find a counterexample; requirement —
    atomic document/journal/WAL, or revision in the same atomic file, or an
    order that excludes accepting an old writer after recovery.
  - `LockSerializes`: two `Commit`s do not overlap; the in-process lock is
    an abstraction; cross-process writers (`config_forms` has a writer
    lock, `SET` does not) are a separate invariant/caveat.
- **Liveness:** successful commit → mirror updates on
  `settings/document-updated`/reconnect (`settings.describe` mirror,
  `A/dsh-client-ui-settings/README.md:58-78`); conflict → client gets the
  current revision and may retry after reload.

### 5.4. I4 acceptance criteria

| ID | Criterion | How to verify |
|---|---|---|
| **I4-01** | At minimum `TurnDelivery.tla/.cfg` (+ Live), `MarketInstall.tla/.cfg`, `SettingsWrite.tla/.cfg` added in `formal/`; all pairs included in `pairs` of `formal/run_tlc.sh`; `./formal/run_tlc.sh` → `all models checked`, 0 FAILED, state count recorded for each cfg | run `./formal/run_tlc.sh`; TLC log; compare list |
| **I4-02** | Each model has ≥3 meaningful safety invariants and (for TurnDelivery) liveness; invariants are non-vacuous: each has a mutation/negative control or counterexample that fails when its guard is removed; `TypeOK` is not the only invariant | code/TLC log; set of configs/mutation script; state count > 1 |
| **I4-03** | `TurnDelivery` covers: terminal ⇒ no pending question/approval; terminal always has `turn_end`; `assistant_message` only after `turn_start`; `tool_use` has `tool_result` (including synthetic cancel); FSM/queue FIFO/busy exclusivity; liveness “accepted turn eventually terminal” under fairness; explicitly document that time is not modelled | TLC + model review; test scenarios from §4.5 |
| **I4-04** | `MarketInstall` covers: preview exact target, confirm, configured index, compatibility, lifecycle opt-in, install failure visibility, TTL/cache; **before the fix** yields a negative-cache counterexample (`ErrorNotSticky`/`RetryEventuallySucceeds`), **after the fix** passes | TLC with counterexample; compare with `IDX:601-622`; review |
| **I4-05** | `SettingsWrite` covers stale revision (409), no lost update, monotonic revision, rejected no-mutation, mirror consistency; **before the fix** finds the crash window between `config.yaml` and `config.revision` (or records it as a separate finding), after the fix passes; TLC report attached | TLC counterexample trace; compare with `SET:124-139`; unit on settings conflict |
| **I4-06** | Updated `docs/formal/README.md` (models/invariants/abstractions/“TLA is not about seconds” limitation), `docs/formal/AUDIT.md` (new F-IDs/results/counterexamples), `docs/testing/test-cases.md` (model action → test mapping), `docs/plans/2026-12-21-tla-coverage-audit.md` (closure note); I2/I3 tests reference the models | doc diff; `rg` references; re-run `run_tlc.sh` |

---

## 6. I1–I4 requirements summary matrix

| Area | Official reference / fact | Current state | Mandatory changes (scope) | Criteria |
|---|---|---|---|---|
| I1 Settings | 5 tabs, 6 groups, ~15 rows, Models/Account/Agent presets/Remote + 4 Plugins pages, 8 languages, `settings.describe/mutate` | `H:864-994`: General en/ru, Models select/input, Quality JSON, Search JSON; `configForms` stubs `H:4277-4289` | Vendor and wire official UI packages; implement Remote settings/credentials/models/account/agentPresets/remoteConnection/configForms; move Quality/Search JSON; attribution | I1-01…I1-13 |
| I2 Market | `IDX:601-622` negative cache 300 s; UI falls back to errored index; install `ok:false` + HTTP 200; log without reason | 3×502 0 ms (`DL:433-435`); repro: 1 upstream hit → 3×502 1/0/2 ms | Do not cache error (or TTL ≤1-2 s + refresh), Retry UI, show reason, do not select a failed index, honest install result/error, structured log, fixture tests | I2-01…I2-07 |
| I3 Latency | 120 s total timeout × 6 attempts ≈735 s; no retry events; cancel does not interrupt `send()`; compaction error without `turn_end` | `LS:91-92` → silence; repro: +120.56 s retry POST, 0 data SSE; cancel 117.98 s | Separate/reduce/make visible the retry budget; `select!` with cancel in `send()`; retry/attempt/progress SSE + UI; `turn_end` on all error paths; idle/total timeout policy; tests §4.5 | I3-01…I3-10 |
| I4 TLA | 3 models / 5 cfg; manual `run_tlc.sh` pairs; `FR`, `FOR` | No turn/LLM/SSE/queue/ask_user/settings/market | 3+ new models + Live, invariants/liveness/counterexamples, pairs, docs, tests | I4-01…I4-06 |

---

## 7. Attribution of the official UI (MIT)

- The user explicitly allowed direct copying of the official DeepSeek
  Harness 0.3.0-rc.4 UI/packages.
- Package license: **MIT**, `Copyright (c) 2026 DeepSeek`
  (`A/dsh-client-ui-settings/LICENSE:1-20`; likewise
  `dsh-client-ui-settings-general`, `-models`, `-account`,
  `-agent-preset`, `-plugin-market`, `dsh-client-remote-connection`, etc.
  — each has `LICENSE`). `package.json`: `version: 0.3.0-rc.4`,
  `license: MIT`, `repository: git+https://github.com/deepseek-ai/deepseek-harness.git`,
  `directory: packages/client/ui-settings` (etc.).
- I1 implementation requirements:
  1. When copying/vendoring, keep the MIT text and copyright in every
     package/file (or a single `LICENSES` + header).
  2. Add to `THIRD_PARTY_NOTICES.md` and `.en.md` (and/or the
     `crates/server/assets/vendor/*` registry):
     `@deepseek-ai/dsh-client-ui-settings@0.3.0-rc.4`, …,
     `@deepseek-ai/dsh-client-ui-settings-general@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-models@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-account@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-agent-preset@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-remote-connection@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-settings-shell|agent-loop|subagent|web-search|session-log@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-plugin-manager@0.3.0-rc.4`,
     `@deepseek-ai/dsh-client-ui-plugin-market@0.3.0-rc.4`, with
     `source: deepseek-ai/deepseek-harness`, tag `dsh-v0.3.0-rc.4`, commit
     `22a53e17f6b4c38096bfa655da76c46f2f9887b3`, `license: MIT`.
  3. If a file is modified, mark it “modified for Dark Harness” and keep the
     original copyright; do not present official code as its own.
  4. Do not copy packages without an MIT file/permission (check each
     package's `LICENSE`); this document fixes only the listed MIT packages
     of 0.3.0-rc.4.
- Reference baseline — `docs/plans/2026-12-20-dsh-parity-requirements.md:10-16`
  and `docs/plans/2026-12-21-tla-coverage-audit.md`.

---

## 8. Verified / how to reproduce

- `./formal/run_tlc.sh` → `all models checked` (3 models, 5 configs;
  2026-12-21 12:04Z).
- I2 stand: temporary home `/tmp/dshr-gap-market-14670`, mock upstream
  `127.0.0.1:18091` (HTTP 502), server `127.0.0.1:18090`; results — §3.4;
  processes stopped.
- I3 stand: temporary home `/tmp/dshr-gap-latency-home`, mock upstream
  `127.0.0.1:18093` (hang), server `127.0.0.1:18094`; results — §4.3;
  processes stopped.
- Raw stand outputs (at report time): `/tmp/gap_latency_result.txt`,
  `/tmp/gap_latency_sseA.log`, `/tmp/gap_latency_sseB.log`,
  `/tmp/gap_market_server.log`, `/tmp/gap_market_upstream.log` — not part of
  the repository.
- Files changed by this task: only
  `docs/plans/2026-12-22-gap-requirements.md` and
  `docs/plans/2026-12-22-gap-requirements.en.md`.
