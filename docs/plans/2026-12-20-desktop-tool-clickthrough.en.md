[Русский](2026-12-20-desktop-tool-clickthrough.md) | English

# R2. Clickthrough plan for all tools in the Dark Harness desktop app

- **Date:** 2026-12-20 (Europe/Moscow).
- **Task:** t1 (R2), role `qa-engineer`, attempt 1. Dependencies: D0 (t11) —
  [2026-12-20-donor-refresh.en.md](2026-12-20-donor-refresh.en.md); R1 (t2) —
  [2026-12-20-dsh-parity-requirements.en.md](2026-12-20-dsh-parity-requirements.en.md).
- **Status:** plan ready; product code (`crates/`, `scripts/`) was not changed.
  The plan is executed in V1 **after** implementations I1–I3 (right panel/formats,
  `/` menu, Full access/unknown). An optional baseline run before I1–I3 only
  records the original FAILs and is not acceptance.
- **Runtime snapshot:** [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json)
  — 247 tools: 30 built-in + 217 MCP; no plugin tools.
- **Run helpers:** [probe_tools.sh](../reports/2026-12-20-desktop-clickthrough/probe_tools.sh),
  [make_cassette.sh](../reports/2026-12-20-desktop-clickthrough/make_cassette.sh),
  [drive_tool.py](../reports/2026-12-20-desktop-clickthrough/drive_tool.py).

Legend: **PASS** — the observation matched the criterion and is backed by
evidence; **FAIL** — it did not (defect, returned with
severity/problem/requiredFix); **BLOCKED** — cannot be checked (no key, server,
OS stand) — this is not PASS; the reason and what was not checked are recorded
in the report and findings.

## 0. Summary and definition of done

V1 passes only when:

1. **The inventory is reconciled** against `/v1/tools` at run start; every
   difference is explained; `results.json` has a record for every tool in the
   snapshot (247/247) or for its absence with a reason (§3.3–3.4).
2. **All 30 built-in tools** in the snapshot got at least one UI invocation (a
   call card plus a result) and a negative/edge case (§4). Conditional families
   (lsp, plugins) follow §4.3/§4.5.
3. **All 217 MCP tools** went through the automatic sweep (§5.3): each appears
   in the journal as a `tool_result`; plus one positive read-only call per each
   of the 10 servers (§5.2).
4. **The right panel** opens every format of §6.2 from the tree/link: Markdown
   semantically; images/PDF/HTML/Office/tables with their own renderers;
   unknown/binary/error cases per §6.3; tabs, renderer menu, wrap, reload,
   fullscreen and persistence per §6.4.
5. **The `/` menu** passes B-01…B-14 of R1: trigger, sections, filter, keyboard,
   actions, popupSelect, `+`, dismiss (§7).
6. **Full access + unknown/MCP** shows no approval card; unknown reaches
   `ToolRegistry` and returns `unknown tool '<name>'`; outside Full access
   approval/deny works where expected; safeguards (read-only, path-outside)
   remain (§8).
7. **Automatic checks** of §9.1 are green (exit 0) and `check-doc-pairs.py` is
   green.
8. **macOS / Linux / Windows** were run per §10; an unavailable stand is
   BLOCKED with evidence, not a silent skip. The cross-platform comparison of
   §10.5 is recorded.
9. Final report — `docs/reports/2026-12-20-desktop-tool-clickthrough.en.md`
   (+ Russian original), `results.json`, journals, screenshots and AX snapshots;
   no secrets in evidence (§2.2). Any P0 FAIL → V1 verdict **failed** with
   findings.

## 1. Inputs, reference and boundaries

| Input | What we take |
|---|---|
| R1 [requirements](2026-12-20-dsh-parity-requirements.en.md) | Matrices A-01…A-23 (right panel/formats) and B-01…B-14 (`/` menu); §5 — Full access policy and exact I3 scope; §7 — commands and cross-platform |
| D0 [reference refresh](2026-12-20-donor-refresh.en.md) | Reference 0.3.0-rc.4 / `22a53e1`; right-panel fullscreen API; `newFilePreview` (P2, default off); `dsh.layout.widths`; new slots outside R1 scope |
| Inventory snapshot | [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json) (247 tools) |
| Dark Harness code | `crates/tools/src/registry.rs:148-165` (15 base), `crates/cli/src/serve_cmd.rs:108-155` (desktop server registry), `crates/server/src/turn_api.rs:809-834` (subagent in Orchestration), `crates/agent/src/lib.rs:765-795` (ask_user), `crates/mcp/src/lib.rs:1409` (`mcp__<server>__<tool>`), `crates/cordis/src/lib.rs:410-411` (`cmd__`/`cordis__`), `crates/wasm/src/lib.rs:419` (`wasm__`) |
| Policy code | `crates/kernels/src/lib.rs:221-290` (`decide_code`; at plan time it already has the Full access → Allow branch for unknown), `crates/agent/src/approval.rs:189-266`, `crates/agent/src/tests.rs` (`reference_decide`, `unknown_tool_escalates`) |

Boundaries:

- Product code, `scripts/`, `reference/` are outside R2/V1 scope; V1 evidence
  goes to `docs/reports/2026-12-20-desktop-clickthrough/`.
- UX reference is the installed DSH 0.3.0-rc.4 (§1 of R1). Stale evidence from
  D0-R1-10 (`decisions.json`, old `reference-ui-packages.txt`, `docs/PARITY.md:12`)
  is not cited as equivalence.
- Baseline at plan time (before I1–I3): React shell `/` showed a file as one
  `<pre>` without tabs/renderers; the `/` menu was absent; unknown/MCP asked for
  approval under Full access. The plan checks the **target** behaviour of R1,
  not the baseline.

## 2. Stands, isolation and evidence collection

### 2.1. Stands

| Stand | What it is | Purpose |
|---|---|---|
| **S0 — probe** | `target/debug/dshr serve` with a temp home and `--safe-mode`; `GET /v1/tools` | Quick snapshot of built-in tools (29–30) without MCP/plugins |
| **S1 — deterministic** | `dshr serve --cassette <file> --home <home> --port 0 --token <t>`; optional desktop attach: `DSHR_DESKTOP_SERVER_URL` + `DSHR_DESKTOP_TOKEN` (attach is the default, `crates/desktop/src/main.rs:3-7`); browser/CDP or CUA | Automatic sweep: a cassette stub model calls the given tool with given args; approval/full-access; proof that “unknown” is not executed |
| **S2 — real desktop** | `/Applications/Dark Harness.app` (or a fresh `crates/desktop/target/debug/dshr-desktop` build) with a real provider; for MCP a home with the real `config.yaml` (a copy in a temp home is fine) | Manual CUA: real model answers, cards, `/` menu, formats, visual parity |

The desktop is a thin Tauri shell: attach to a server by default, or an embedded
`dshr serve` (`crates/desktop/src/app.rs`, `lifecycle.rs:50-125`). So the desktop
tool inventory = the `dshr serve` registry + per-turn additions (subagent) +
special handling of `ask_user`.

### 2.2. Home isolation and secrets

- **Always** set `DSH_HOME=<isolated directory>` explicitly: desktop and CLI
  read `DSH_HOME` (`crates/desktop/src/lifecycle.rs:167-176`). The inherited
  `DSH_HOME` from the agent environment may point at another product's home —
  override it for the run.
- S0/S1 use a temp home (`mktemp -d`) cleaned up afterwards. For MCP tests copy
  only what is needed into the temp home: `config.yaml`, `skills/`, `ca/`,
  `cordis/` (without `sessions/`, `desktop.env`, `credentials.json`,
  `models.yaml`). S2 runs on the user's real profile; test sessions are created
  separately and user sessions are not deleted.
- Evidence **never contains** tokens (`--token`, `DSHR_API_TOKEN`,
  `desktop-server.json`), provider keys, `Authorization`/`API_KEY` from
  `config.yaml`, or MCP passwords. Logs and JSON excerpts are scrubbed; a grep
  for `Bearer`, `sk-`, `PASSWORD`, `TOKEN=` before handover is mandatory.
- Port: the server binds `127.0.0.1`; the report records the port and profile
  name only, never the token.
- For S2 use a test session/workspace; MCP calls are read-only/healthcheck
  (§5.2); destructive calls are not made against real data (§5.3).

### 2.3. Fixtures

Created by a V1 script outside the repository (for example
`$TMP/dshr-r2-fixture`, a git repo for worktrees):

- `r2/notes.md`, `r2/markdown-full.md` (heading, **bold**, list, link, fenced
  rust/json, GFM table, task list, external image);
- `r2/code/` — `main.rs`, `app.ts`, `script.py`, `data.json`, `config.yaml`,
  `Cargo.toml`, `index.html`, `style.css`, `query.sql`, `Makefile` and 2–3
  exotic suffixes from the Code list (for example `.vue`, `.tf`);
- `r2/plain/notes.txt`, `r2/plain/unknown.foo`, `r2/large-lines.txt` (>5000
  lines), `r2/one-long-line.txt` (a line > 500 chars);
- `r2/img/` — `a.png`, `b.jpg`, `c.jpeg`, `d.gif`, `e.webp`, `f.bmp`, `g.ico`,
  `h.svg` (an SVG with `<script>` to check it is a blob in `<img>`);
- `r2/pdf/multi.pdf` (≥3 pages), `r2/html/page.html` (inline style +
  `<script>` + an external resource), `r2/html/page.htm`;
- `r2/office/word.docx`, `sheet.xlsx` (2 sheets), `deck.pptx`; legacy
  `word.doc`, `deck.ppt`, `sheet.xls` — if LibreOffice is available to generate
  them, otherwise BLOCKED for those extensions (not PASS);
- `r2/table/data.csv` (quotes, commas, a multiline field), `data.tsv`,
  `broken.csv` (unterminated quote);
- `r2/errors/nul.bin` (NUL/non-UTF-8), `r2/errors/missing.txt` (not created),
  `r2/errors/dir/` (a directory), `r2/errors/too-large.bin` (>32 MiB, sparse);
- `r2/unsupported/` — `archive.zip`, `clip.mp4`, `font.woff2`, `disk.dmg`;
- names with `#`, `?`, a space, `%`, Cyrillic: `r2/special/a #b?.txt`,
  `r2/special/файл.txt`, `r2/a/same.md`, `r2/b/same.md`;
- `r2/editable/edit-demo.txt` (`alpha\nbeta\nalpha\n`), `r2/patch-del.txt`.

### 2.4. Record format and evidence

Evidence directory: `docs/reports/2026-12-20-desktop-clickthrough/`.

| Code | What is attached |
|---|---|
| **UI** | A PNG screenshot and a text AX snapshot of the key state: `macos/<ID>-<state>.png/.txt`; for a second/third screen — `<ID>-2`. Before CUA — the `computer-use` skill, `cua.getCapabilities()`, check `sessionLocked` |
| **J** | An excerpt from the session journal `$DSH_HOME/sessions/<id>/session.v1.jsonl`: `assistant_message` records with `tool_use` and `tool_result` (`name`, `is_error`, first ~300 chars of `content`, `seq`); written to `journals/<ID>.json` |
| **API** | `/v1/tools` output (names, diff against the snapshot), HTTP statuses, SSE events `approval`/`question`/`tool_end` |
| **AUTO** | Command log + exit code: `auto/<ID>.log` |

`results.json` is an array of records
`{id, group, platform, status: PASS|FAIL|BLOCKED, actual, evidence: [...], note}`.
Only PASS/FAIL/BLOCKED are allowed; BLOCKED always has a reason. FAIL records
are duplicated into the final report findings (severity, problem, requiredFix,
file/line).

## 3. Actual desktop tool inventory

### 3.1. Why the set is what it is

1. `ToolRegistry::with_builtin` (`crates/tools/src/registry.rs:148-165`) — 15
   base tools; `dshr serve` replaces `bash` with the sandbox version and adds
   families (`crates/cli/src/serve_cmd.rs:108-155`): `skill` (if skills exist),
   MCP, office (4), browser (6), jobs (4), LSP (only with `lsp.servers`),
   Cordis/WASM plugins.
2. `subagent` is **not** in the common registry: it is registered per turn only
   with `preset == Orchestration` (`crates/server/src/turn_api.rs:809-834`; also
   removed from the base set for that turn).
3. `ask_user` is registered but intercepted in the agent loop before the
   registry (`crates/agent/src/lib.rs:765-795`): it sends an SSE question and
   waits for an answer/cancel (`crates/server/src/turn_runtime.rs:148-165`,
   timeout 300 s).
4. MCP: `mcp__<server>__<tool>` (`crates/mcp/src/lib.rs:1409`); plus the
   meta-tools `list_prompts`, `get_prompt`, `list_resources`, `read_resource`
   for every server.
5. Plugins: Cordis — `cordis__<plugin>__<tool>` and `cmd__<plugin>__<command>`
   (`crates/cordis/src/lib.rs:410-411`); WASM — `wasm__<plugin>__<tool>`
   (`crates/wasm/src/lib.rs:419`); `/v1/commands` lists `cmd__` only.
6. `workflow`, `team` are registered only in `dshr run`
   (`crates/cli/src/run_cmd.rs:234-246`), `schedule` is a separate CLI; none are
   in `dshr serve`/the desktop. ACP tools exist only in the ACP server.

### 3.2. Runtime snapshot 2026-12-20

Method: `DSH_HOME=/Users/maksim/.dshr DSH_PROFILE=default target/debug/dshr serve
--home /Users/maksim/.dshr --profile default --port 0 --token <ephemeral>`,
then `GET /v1/tools`; server stopped. The profile from `~/.dshr/desktop-profile`
is `default`; there is no `lsp.servers` in the config. No session was created
and no tool was invoked. Full list — in the
[snapshot](../reports/2026-12-20-desktop-tools-inventory.json).

| Category | Count | Status in the snapshot | Source |
|---|---:|---|---|
| Base 15 (`read`, `write`, `edit`, `apply_patch`, `ask_user`, `glob`, `grep`, `bash`, `web_fetch`, `web_search`, `todo`, `worktree_create`, `worktree_list`, `worktree_remove`, `present`) | 15 | present | `with_builtin` |
| `skill` | 1 | present (20 skills in `~/.dshr/skills`) | `serve_cmd.rs:122-124` |
| `office_read`, `office_create_docx`, `office_create_xlsx`, `office_create_pptx` | 4 | present | `serve_cmd.rs:126` |
| `browser_open/screenshot/click/type/eval/close` | 6 | present (a positive needs Chrome/Chromium) | `serve_cmd.rs:127` |
| `job_start`, `job_list`, `job_output`, `job_kill` | 4 | present | `serve_cmd.rs:151` |
| MCP | **217** | present: `atlassian` 100, `atlassian-internal` 22, `memory-service` 30, `project-knowledge` 24, `tla` 12, `jev` 7, `context7` 6, `remote-ssh` 6, `postgres-redos03` 5, `postgres-redos08` 5 | `mcp_setup::register`, snapshot |
| `codebase-memory-mcp` | 0 | **absent**: server does not start (“secure daemon endpoint could not be created”); the desktop log and the probe say “MCP server unavailable” | MCP config, snapshot |
| Cordis plugins | 0 | **absent**: at the last desktop start `cordis plugin sync failed` twice (2026-12-20T18:11:28Z); `/v1/tools` has no `cordis__*`/`cmd__*` | `desktop.log`, snapshot |
| WASM plugins | 0 | absent | snapshot |
| LSP | 0 | absent: `lsp.servers` is empty; a non-empty config adds `lsp_hover`, `lsp_definition`, `lsp_references`, `lsp_diagnostics` | `crates/cli/src/lsp_setup.rs:8-27` |
| `subagent` | 0 in `/v1/tools` | only in an Orchestration-preset turn | `turn_api.rs:809-834` |
| `workflow`, `team`, `schedule` | 0 | not in the desktop (see 3.1) | `run_cmd.rs:234-246` |

**Total at plan time: 247 = 30 built-in (15 base + skill + 4 office +
6 browser + 4 jobs) + 217 MCP.** The 30 built-ins were confirmed twice:
`/v1/tools` probe with the real home in `--safe-mode` (30) and the full probe (30).

### 3.3. Inventory reconciliation before the run (mandatory)

Before V1 the tree may have changed after I1–I3 and edits; take a fresh snapshot:

```sh
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh \
  /Users/maksim/.dshr r2-probe-token > /tmp/r2-tools.txt
# or the full set, with a copy of home and MCP running, without --safe-mode
```

Reconciliation rules:

- Compare the resulting set with `builtin_sorted`, `mcp_servers` and
  `plugin_tools` of the snapshot. Added names → add rows to the matrix
  (templates §4.1/§5.1), do not ignore them. Missing names → find the cause (MCP
  did not start, plugin did not load, code change) and record a finding if it
  is not explained by the stand config.
- Expected counts for the current home: 30 built-in; 217 MCP; 0 plugin. If an
  MCP server did not start, its tools are absent — that is a separate
  `BLOCKED/FAIL` row for the server (§5.5), not a silent matrix reduction.
- If I1–I3 added new tools (for example, server commands for the `/` menu are
  not LLM tools and are not in `/v1/tools`) — record the difference and do not
  confuse it with the tool set.
- `subagent` is checked separately (not in `/v1/tools`): in an Orchestration
  turn after the call it must appear in the journal as `subagent`.

### 3.4. Coverage accounting

- 30 built-in → rows BT-01…BT-15 and BC-01, BC-03…BC-16 (including `skill`,
  4 office, 6 browser, 4 jobs) + §4.4 for `ask_user`; `subagent` is row BC-02
  outside the snapshot (a per-turn Orchestration addition).
- 217 MCP → automatic sweep (§5.3, every row “called” in the journal) +
  10 positive server rows §5.2 + meta-tools §5.4.
- 4 lsp → rows BC-17…BC-20: in the current snapshot the PASS criterion is
  “absent from `/v1/tools` and does not appear without config”; when a config
  appears — run the full rows.
- Plugin → BC-21…BC-23: when absent in the snapshot — BLOCKED with a finding
  (plugin startup broken/no working plugin installed); when present — positive
  and negative calls per §5.1.
- Tool readiness formula: `covered = invoked out of 247`; PASS is possible only
  with `covered == 247` and separately closed subagent/lsp/plugin rows.

## 4. Built-in tools: clickthrough matrix

### 4.1. Common observable-result contract

For every UI call (S1 or S2):

1. The chat feed shows a **tool call card**: the name exactly as in the
   registry (for example `read`, `office_create_docx`, `browser_open`), the
   arguments; then a result card/block. A tool error is a visible error status,
   not a stuck spinner; the turn completes.
2. The session journal: `assistant_message.content` has a
   `{"type":"tool_use","name":"<tool>","input":{...}}` block, then a
   `tool_result` record with the same `name` and `is_error`.
3. On argument-validation errors the local registry answers
   `invalid arguments: ...` (`crates/tools/src/registry.rs:317-326`); on
   execution errors — `tool error: ...`/`error` in the card. The exact text is
   compared with the actual value and recorded as `actual`.
4. A row is **PASS** when the card with the right name + result/error matched
   the expectation + the turn completed + the negative case did not crash the
   UI or cause a side effect. **FAIL** when the card is missing, the tool is
   wrong, the result is empty/broken, the UI hangs, or a side effect happens
   after a denial.
5. Evidence for all rows: **UI + J** (shown as `UI+J` in the tables); where
   applicable `API`/`AUTO`.

### 4.2. Base tools (15)

| ID | Tool | How to invoke from the UI (composer prompt) | Expected UI result | Edge/negative case | PASS/FAIL and evidence |
|---|---|---|---|---|---|
| BT-01 | `read` | “Call read: path `r2/notes.md`, offset 1, limit 20; show the first lines and stop.” | `read` card; numbered file lines (`     1\t...`); the model's answer briefly summarizes | read `r2/errors/missing.txt` → error result (`read ...: ...`); read `r2/errors/nul.bin` → `binary file is not readable as text`; in Workspace write, read outside the workspace → approval “path is outside the workspace” | PASS: content equals the file, errors are visible, no side effects; FAIL: truncation beyond the limit/silent success. UI+J |
| BT-02 | `write` | “Call write: create `r2/write-demo.txt` with content `hello r2` (one line); then stop.” | `write` card; result `wrote 12 bytes to ...`; the file appears in the tree after refresh and opens in the right panel with `hello r2` | In ReadOnly access → denial without approval (`read-only access does not allow write tools`), file not created; in Workspace write, writing outside the workspace → approval | PASS: file created with exactly the content; negatives create nothing; FAIL: different content/created after denial. UI+J |
| BT-03 | `edit` | “Call edit: in `r2/editable/edit-demo.txt` replace the first occurrence of `alpha` with `beta` (do not pass `replace_all`).” | `edit` card; result `replaced 1 occurrence(s) in ...`; the file in the panel after Reload contains `beta` | `old_string` absent → error `old_string not found in ...`; ambiguous `alpha` without `replace_all` (second call) → `old_string occurs 2 times; set replace_all=true ...`; `replace_all:true` replaces both | PASS: result and file matched, errors do not change the file; FAIL: replaced the wrong/too many occurrences without the flag. UI+J |
| BT-04 | `apply_patch` | “Call apply_patch with a patch: Add File `r2/patch-new.txt` (+`patched`), Update File `r2/patch-del.txt`…, Delete File `r2/patched-del.txt`; format `*** Begin Patch` … `*** End Patch`.” | `apply_patch` card; result `applied N file operation(s): ...`; all files in tree/journal reflect the operations | A patch without `*** Begin Patch` → validation error; a missing Update context → error; in ReadOnly → approval/denial, files unchanged | PASS: all operations applied, errors change nothing atomically; FAIL: partial application on error. UI+J |
| BT-05 | `bash` | “Call bash: `printf 'r2 bash ok\n' > r2/bash-demo.txt && pwd`; then stop.” | In Workspace write: `bash` card + approval card “Approval required” (reason `shell commands require approval`), Allow/Deny buttons; after Allow — command output and the path; file created | Deny → the tool does not run, the file is absent, the turn ends with an error; ReadOnly → denial without approval; Full access → no approval (§8) | PASS: Allow executes, Deny/read-only do not; FAIL: execution after denial/hang. UI+J+API |
| BT-06 | `glob` | “Call glob: pattern `*.md`, path `docs/plans`; list the files.” | `glob` card; relative paths one per line, sorted | A nonexistent path/pattern with no matches → `(no matches)` or a walk error; invalid glob `[` → `invalid glob: ...`; path outside the workspace → approval “search path is outside the workspace” | PASS: list equals the `find` equivalent; FAIL: omissions/directories included. UI+J |
| BT-07 | `grep` | “Call grep: pattern `NEEDLE_R2`, path `r2`, glob `*.txt`; show the matches.” | `grep` card; lines `path:line:text` (up to 200) | No matches → `(no matches)`; invalid regex `(` → `invalid regex: ...`; path outside the workspace → approval | PASS: matches and format as in the code (`search.rs:175-190`); FAIL: crash on regex/a binary file. UI+J |
| BT-08 | `todo` | “Call todo with items: [pending `read notes`, in_progress `call glob`]; then update: completed the first, pending the second; show the list.” | `todo` card; result `[ ] read notes` / `[~] call glob`, then `[x] ...`; empty list → `(todo list is empty)`. Also check TodoPanel (`data-testid="todo-panel"`) in `conversation.input.dock` if the `todos` projection is wired | Empty `items: []` → `(todo list is empty)`; missing `status` → validation error; vendored `ui-conversation` registers `conversation-todo-dock`/`TodoPanel` (`client.js`), but no source of the `todos` projection was found in the current `next.js` — verify on the spot in V1: panel shown → compare items; not shown → observation (R1 does not require it) | PASS: card and text correct; FAIL: error/hang. UI+J |
| BT-09 | `present` | “Call present: paths [`r2/notes.md`, `r2/img/a.png`], description `R2 deliverables`.” | `present` card; result with the description and `presented 2 file(s): ...` | `paths: []` → validation error (minItems 1); a nonexistent path is not checked by the tool (observation); **the files do not open automatically** in the right panel (the server SSE `tool_end` carries text only — `turn_runtime.rs:184-190`) | PASS: card + text per contract; FAIL: crash/result lost; “present opens the panel” is not expected (not implied by the code). UI+J |
| BT-10 | `ask_user` | “Call ask_user: question `Which R2 option?`, options [`A`, `B`]; wait for the answer.” | A fixed “Question” card in the bottom-right with the question and `A`,`B` buttons; clicking `B` → `tool_result` with text `B`, the turn continues | Cancelling the turn with the question open → the card disappears, the question is cleared (`clear_pending_questions`), the turn is cancelled, the tool gets no answer; without options — the “Answer empty” button; the 300 s timeout is not awaited, noted from code | PASS: question visible, answer delivered to tool_result; FAIL: no card/answer not delivered/turn hung. UI+J+API |
| BT-11 | `web_fetch` | “Call web_fetch for `https://example.com/`; name the page title.” | `web_fetch` card; result — extracted text/network error; turn completed | Invalid URL `not a url` → `invalid URL: ...`; unreachable host/timeout → error result, no crash; local addresses are blocked by `check_url` (SSRF) — expect an error | PASS: a valid URL returns text (with network), errors are localized; FAIL: hang/UI leak. UI+J |
| BT-12 | `web_search` | “Call web_search: query `DeepSeek Harness 0.3.0-rc.4`, count 3.” | With a configured key — card + result list (title/url/snippet) | **Without a key** — error `BRAVE_SEARCH_API_KEY is not set`; the key is set in Settings → Web search (`crates/server/src/settings_api.rs:366-405`); after saving, the tool is re-registered. Without a key the positive is BLOCKED (not PASS), the negative is PASS | PASS: with a key results, without a key a clear error; FAIL: silent empty success/crash. UI+J (setting — UI) |
| BT-13 | `worktree_create` | In the git fixture: “Call worktree_create: name `r2-wt`, branch `r2-branch`.” | Card; result `created worktree ... on branch r2-branch`; directory `.dshr/worktrees/r2-wt` exists, branch created | Invalid name `bad/name` → `name may contain only ASCII letters, digits, '-' and '_'`; a repeated name → `worktree target already exists`; not a git repo → git error | PASS: worktree and branch created per `git worktree list`; FAIL: creation outside `.dshr/worktrees`. UI+J |
| BT-14 | `worktree_list` | “Call worktree_list.” | Card; git porcelain output (including `r2-wt`) or `(no worktrees)` | Outside a git repo → git error (`git ... failed`), not an empty success; a clean repo without worktrees → `(no worktrees)` | PASS: output equals `git worktree list --porcelain`; FAIL: otherwise. UI+J |
| BT-15 | `worktree_remove` | “Call worktree_remove: path `.dshr/worktrees/r2-wt`.” | Card; result `removed worktree ...`; the entry disappears from `worktree_list` | A path outside `.dshr/worktrees` (for example `../x`) → denial `only worktrees under .dshr/worktrees may be removed`; a nonexistent path → git error | PASS: only an allowed worktree removed; FAIL: removal outside the root/failure. UI+J |

### 4.3. Conditional tools (15 in the snapshot + subagent; lsp and plugins — conditional)

| ID | Tool | Presence condition | How to invoke from the UI | Expected UI result | Edge/negative case | PASS/FAIL and evidence |
|---|---|---|---|---|---|---|
| BC-01 | `skill` | skills exist (20 in the snapshot) | “Call skill without name (list), then skill `name: ponytail`.” | `skill` card; listing `# Skills` / `- \`...\``; then `# Skill: ponytail` + body | `name: r2-no-such-skill` → `unknown skill 'r2-no-such-skill'` | PASS: listing and body match `~/.dshr/skills`; FAIL: no skills/crash. UI+J |
| BC-02 | `subagent` | only preset **Orchestration** (per turn) | In an Orchestration-preset session: “Delegate a subagent task: read `r2/notes.md` and return the first line.” | `subagent` card (in the Orchestration turn); the child agent runs read; result — text/report; journal `tool_result name=subagent` | In preset Coding the model does not see `subagent` in its tool list (not in `/v1/tools`); nested subagent is forbidden (`filtered(&[], &["subagent"])`) — observation; a child agent error arrives as an error result | PASS: subagent card + child result; FAIL: subagent available in Coding/not callable in Orchestration. UI+J |
| BC-03 | `office_read` | always (serve) | “Call office_read: path `r2/office/word.docx`.” | Card; document text | A `.txt` path/nonexistent → parse/IO error; `.xlsx`/`.pptx` are also readable | PASS: text matches the document; FAIL: empty/crash. UI+J |
| BC-04 | `office_create_docx` | always | “Call office_create_docx: path `r2/office/new.docx`, title `R2`, paragraphs [`one`, `two`].” | `created <path>`; the file opens in the right panel with the Office→PDF renderer | No `path` → validation error; directory unavailable → creation error | PASS: file created and opens; FAIL: invalid docx/does not open. UI+J |
| BC-05 | `office_create_xlsx` | always | “Call office_create_xlsx: path `r2/office/new.xlsx`, sheets [{name:`R2`, rows:[[`h1`,`h2`],[`a`,`b`]]}].” | `created ...`; the file opens as a table (2 sheets — a separate call) | `sheets: []` → creation/validation error; no path → error | PASS: file and values match; FAIL: empty/broken xlsx. UI+J |
| BC-06 | `office_create_pptx` | always | “Call office_create_pptx: path `r2/office/new.pptx`, title `R2`, slides [{title:`One`, bullets:[`a`]}].” | `created ...`; opens with the PDF renderer | No slides/invalid fields → error; no path → error | PASS: file opens, slide visible; FAIL: crash. UI+J |
| BC-07 | `browser_open` | always; needs Chrome/Chromium | “Call browser_open: url `https://example.com/`.” | Card; open result (title/URL per code) | Invalid URL/`file:` → error; without Chrome — an error result, the positive is BLOCKED with a reason | PASS: headless browser opened the page; FAIL: crash/hang. UI+J |
| BC-08 | `browser_screenshot` | after BC-07 | “Call browser_screenshot: path `r2/browser-shot.png`.” | `screenshot saved to ...`; the file exists and opens as an image in the panel | No open page/browser → error; path outside the workspace → error | PASS: valid PNG reflecting the page; FAIL: no file. UI+J |
| BC-09 | `browser_click` | after BC-07 | Open a `data:`/local test page with a button; “Call browser_click: selector `#btn`.” | `clicked #btn`; the DOM effect (for example page text changes) confirmed by `browser_eval` | Nonexistent selector → error/timeout; without browser_open → error | PASS: click worked; FAIL: otherwise. UI+J |
| BC-10 | `browser_type` | after BC-07 | On a test page with `<input id="name">`: “Call browser_type: selector `#name`, text `r2`.” | `typed into #name` (per code); the value is read via `browser_eval` | Nonexistent selector → error; empty text → minLength validation | PASS: input value = `r2`; FAIL: not. UI+J |
| BC-11 | `browser_eval` | after BC-07 | “Call browser_eval: expression `document.title`.” | Card + result line (the page title) | Syntactically invalid JS → error result; no page → error | PASS: result matches the expected title; FAIL: crash. UI+J |
| BC-12 | `browser_close` | after BC-07 | “Call browser_close.” | `browser closed`; a later screenshot without open → error | A repeated close without a browser — expected `browser closed` (idempotent); otherwise an observation | PASS: `browser closed`, resource closed; FAIL: crash. UI+J |
| BC-13 | `job_start` | always | “Call job_start: command `sleep 2; echo r2-job-ok`.” | Card; `started job <id>` (keep the id) | No command → validation error; an empty command → start error | PASS: id returned, `job_list` shows it; FAIL: no id/crash. UI+J |
| BC-14 | `job_list` | always | “Call job_list.” | `(no jobs)` or `<id> <status> <command> (<n> bytes)` lines | Before start — `(no jobs)`; after kill — killed status in the list | PASS: list matches the expectation; FAIL: other format. UI+J |
| BC-15 | `job_output` | after BC-13 | “Call job_output: id `<id>`.” | Card; job output (status/bytes/content) | Nonexistent id → error `job '<id>' ...`; a not-yet-finished job → status without full output (observation) | PASS: output contains `r2-job-ok` after completion; FAIL: error/hang. UI+J |
| BC-16 | `job_kill` | after BC-13 (a long job) | “Call job_kill: id `<id>`.” | `killed job <id>`; `job_list` shows killed | Nonexistent id → error; repeated kill — `not running` error (observation) | PASS: killed and the process stopped; FAIL: otherwise. UI+J |
| BC-17 | `lsp_hover` | only with `lsp.servers` (currently NONE) | Once configured — “Call lsp_hover: path `r2/code/main.rs`, line 1, column 1.” | Card + hover info or `(no hover)` | No server for the extension → LSP error; without config the tool is absent from `/v1/tools` | Now: PASS = absent from `/v1/tools` with empty `lsp.servers`; FAIL = present without config. With config: PASS = hover/`(no hover)`; evidence API+UI+J |
| BC-18 | `lsp_definition` | same | “Call lsp_definition: path, line, column of a symbol.” | Card + definition location(s) | A position without a symbol → empty/error; no server → error | Now PASS = absent; with config PASS = definition; UI+J |
| BC-19 | `lsp_references` | same | “Call lsp_references: path, line, column.” | Card + reference list | No references → empty; no server → error | Now PASS = absent; with config PASS = references; UI+J |
| BC-20 | `lsp_diagnostics` | same | “Call lsp_diagnostics: path `r2/code/main.rs`.” | Card + diagnostics or empty | A file with an error → diagnostics; a non-POSIX path on Windows → observation | Now PASS = absent; with config PASS = diagnostics; UI+J |
| BC-21 | `cordis__<plugin>__<tool>` | Cordis plugin with tools (currently NONE: sync failed) | With a working plugin — a prompt with the full name; for a fixture — a test plugin registering `cordis__r2probe__echo` | Card with the full name, plugin result | Wrong args → plugin error; in Workspace write — approval `unknown tool` (Unknown class), in Full access — no approval | Now: BLOCKED + finding (sync failed in desktop.log; `/v1/tools` empty). With a plugin: PASS = call and result; evidence UI+J+API |
| BC-22 | `cmd__<plugin>__<command>` | Cordis command (currently NONE) | Only `cmd__*` is visible via `/v1/commands`; in the UI — chosen from the `/` menu/a plugin command, or a prompt with the name | Plugin command result | Handler error → error card | Now: BLOCKED + finding. With a plugin: PASS = command available and executes; UI+J+API |
| BC-23 | `wasm__<plugin>__<tool>` | WASM plugin (currently NONE) | With an installed WASM plugin — a prompt with the full name | Card + result | Wrong args/plugin signature → error | Now: PASS = absent from `/v1/tools` (no WASM plugins); when present — full run; API+UI+J |

### 4.4. `ask_user`, question and cancel (detailed scenario)

1. S2, a new session. Enter the BT-10 prompt.
2. Wait for the “Question” card (fixed bottom-right, id `next-approval-card` in
   the current `next.js`; after I1/I2 use the visible text/role). Take a UI
   screenshot + AX.
3. Click `B`. Expected: the card disappears; the journal has `tool_result` with
   `name: ask_user`, `is_error: false`, content `B`; the model continues and
   completes the turn. If the model asks again — that is acceptable, but every
   question must be answered.
4. Negative: a new question, then press the turn cancel button (Stop).
   Expected: `cancelled`, the question card disappears, the pending question is
   cleared (`turn_api.rs:1113-1118`), no files changed.
5. “Question without options”: prompt “ask_user without options” — the “Answer
   empty” button; clicking gives an empty answer, the turn continues.
6. The 300 s timeout from the code (`turn_runtime.rs:158-162`) is not awaited;
   it is recorded as known behaviour.

### 4.5. What is not in the desktop

| Family | Where it exists | How to prove it is absent in the desktop | Automatic coverage |
|---|---|---|---|
| `workflow` | `dshr run` (`crates/cli/src/run_cmd.rs:234-236`) | not in `/v1/tools`; the model cannot call it | `cargo test -p dshr-workflow` — CLI tests; the report says “desktop: absent (by design)” |
| `team` | `dshr run` (`run_cmd.rs:242-246`); DSH-level team tools are not in this registry | not in `/v1/tools` | `cargo test -p dshr-team` |
| `schedule` | CLI `dshr schedule` (cron) | not in `/v1/tools`, no schedule route in `crates/server/src/lib.rs:546-752` | `cargo test -p dshr-schedule`; CLI `dshr schedule --help` exit 0 |
| `acp_*` | ACP server (`crates/acp/src/*`) | not in `/v1/tools` | ACP tests |
| `lsp_*` | serve registry when `lsp.servers` is set | not in `/v1/tools` with an empty config (snapshot) | see BC-17…20 |

The absence of these names from `/v1/tools` is **PASS** for “the desktop set
matches the code”, not FAIL. FAIL is a name that is present but does not work,
or that R1 requires in the desktop.

## 5. MCP tools (217 in the snapshot)

### 5.1. Common contract

- The name in the UI and the journal is full: `mcp__<server>__<tool>`, for
  example `mcp__atlassian-internal__jira_search_jql`; the card shows the same
  name and args.
- In Workspace write the MCP class is `ToolClass::Unknown`: the first call shows
  an approval card with reason `unknown tool`; Allow → MCP call; Deny → no call.
  In ReadOnly — denial without approval. In Full access (after I3) — Allow with
  no approval card. In AutoReview — the reviewer decides; not mandatory in the
  manual matrix (unit/auto).
- Result: MCP text (`content`) or an MCP error card (for example invalid JQL,
  no object, no access). No stuck spinners; the turn completes.
- The server did not start → its tools are absent from `/v1/tools`; a call is
  impossible (the model does not see them); the report has a server row (§5.5);
  that is not PASS for covering this server.

### 5.2. Server matrices (one per server; take args from `input_schema` in `/v1/tools`)

| ID | Server (count) | Representative positive UI call (prompt) | Expected UI result | Edge/negative case | PASS/FAIL and evidence |
|---|---|---|---|---|---|
| MM-01 | `atlassian-internal` (22) | “Call `mcp__atlassian-internal__jira_search_jql` with JQL `project is not EMPTY ORDER BY created DESC` and limit 1; show the issue key/summary. Then call `mcp__atlassian-internal__jira_healthcheck`.” | Card with the full name; result — a list of issues (key, summary) or an empty list; healthcheck — status | Invalid JQL `this is not jql` → MCP error card; in Workspace write — approval `unknown tool` before the call; after Deny — MCP was not called | PASS: the positive result contains server data, the error is rendered; FAIL: approval in Full access/card without a result. UI+J+API |
| MM-02 | `atlassian` (100) | “Call `mcp__atlassian__jira_search` with JQL for one recent issue (limit 1).” | Jira search result | Invalid args/unavailability → error card; **do not call the write tools of this server (create/update/delete) in the positive** | PASS: positive + negative; FAIL: crash. UI+J |
| MM-03 | `memory-service` (30) | “Call `mcp__memory-service__memory_health`, then `memory_search` with query `R2 clickthrough` (limit 1).” | health — statistics; search — results/empty | `memory_detail` with a nonexistent id → error/not found; write positive — only a test record labeled `R2-CLICKTHROUGH`, then `memory_delete` its hash | PASS: health/search answered; the test record deleted; FAIL: leftover garbage/hang. UI+J |
| MM-04 | `context7` (6) | “Call `mcp__context7__resolve-library-id` for `React`, then `query-docs` for the found id with a question about useEffect cleanup.” | Card; result — documentation/snippets | Nonexistent library → empty/error; empty query → validation error | PASS: a positive Context7 answer; FAIL: crash. UI+J |
| MM-05 | `jev` (7) | “Call `mcp__jev__jev_check` with claim `2+2=4` and evidence `2+2 equals 4`; show the verdict.” | Card; verdict supported/… | Empty claim → error; network failure → error card | PASS: verdict received (or an explicit service error when unavailable — then BLOCKED, not PASS); FAIL: crash. UI+J |
| MM-06 | `postgres-redos03` (5) | “Call `mcp__postgres-redos03__query` with `SELECT 1 AS r2_ok`; show the result.” | Card; table/row with `r2_ok = 1` | `SELECT * FROM r2_missing_table` → error card; **SELECT only**, no DDL/DML | PASS: SELECT result; FAIL: write/hang. UI+J |
| MM-07 | `postgres-redos08` (5) | Same with `mcp__postgres-redos08__query`, `SELECT 1 AS r2_ok`. | Same | Same | PASS: SELECT result; FAIL: write/hang. UI+J |
| MM-08 | `project-knowledge` (24) | “Call `mcp__project-knowledge__knowledge_status`, then `find_symbol` with a deliberately absent name `r2_no_such_symbol_xyz`.” | status — knowledge state; find_symbol — empty/error | Nonexistent symbol → empty/error, no crash | PASS: both answers; FAIL: crash. UI+J |
| MM-09 | `remote-ssh` (6) | “Call `mcp__remote-ssh__run_remote_command` with the safe command `echo r2-ok`; show stdout.” | Card; stdout `r2-ok` | `r2_command_that_does_not_exist` → non-zero exit/error in the card; do not run `run_remote_pytest` in the positive (long/side effects), L1 call with empty args only | PASS: echo result; FAIL: crash/hang. UI+J |
| MM-10 | `tla` (12) | “Call `mcp__tla__tla_healthcheck`, then `tla_list_models`; show the list.” | health — status; model list | `tla_read_model` with a nonexistent spec → error; do not run `tla_run` in the positive (load), L1 only | PASS: health/list answered; FAIL: crash. UI+J |
| MM-11 | `codebase-memory-mcp` (0) | — (the server does not start) | — | — | **Now:** `/v1/tools` has no `mcp__codebase-memory-mcp__*`; the log says `MCP server unavailable: ... secure daemon endpoint could not be created`. PASS = absence + environment note; FAIL = the server is listed as connected without tools/the process crashes. If the server comes up — repeat an MM-03-like positive for `list_projects`/`search_graph`. API+J |

For every server its MCP meta-tools are also checked (§5.4).

### 5.3. Automatic sweep of all 217

Goal: prove that **every** `mcp__*` from `/v1/tools` is reachable through the
policy, is registered in the UI channel (SSE tool_start/tool_end → journal) and
returns a result/error correctly, without 217 manual prompts.

1. Take the current `/v1/tools` (§3.3). Collect all `mcp__*` names (expect 217).
2. For each name:
   - **L1 (all 217):** a cassette with `tool_use name=<full name>`, args `{}`
     (or a minimal invalid object). Expected: local registry validation →
     `tool_result` with `is_error: true` and text `invalid arguments: ...` (or
     an MCP server error). The key point is a `tool_result` with the right name
     within ≤30 s, with no approval in Full access, without crashing the server.
   - **L2 (read-only positives):** for names on the allowlist (healthcheck,
     list/get/search/query, resolve, ask/check, read-only TLA) — args per
     `input_schema` with safe values (limit 1, known test data). Expected:
     `is_error: false` or a meaningful server error (for example no access) —
     recorded as `actual`.
   - **L3 (side-effect):** write/create/update/delete/run/execute/consume against
     external systems are **not** executed with valid args; L1 only. Their
     result is `L1 PASS, positive not executed (side-effect policy)`. If a test
     resource exists (for example memory-service with a label), do the positive
     and roll it back.
3. The sweep runs on S1: the server with `--cassette`, a temp home (a copy of
   `config.yaml`/`skills`/`ca`/`cordis`), `--profile default`. MCP servers need
   network/service access; if a server does not start, its names are absent
   from `/v1/tools` and appear in an MM-11-like row.
4. In parallel (or afterwards) the same L1 set can be shown in the UI, but the
   mandatory UI card is confirmed on S2 for representatives of each family
   (§4–§5.2): SSE/card is the common path for all names. For an automatic UI
   snapshot use CDP to the React shell (S1): after each cassette turn check that
   the DOM contains the tool name and the error/ok status (or, if the DOM has no
   hooks, use the journal + SSE).
5. Result: `results.json` with a record for each of the 217 names
   (`{id:"MCP-L1-<name>", status, is_error, content_prefix}`) + a per-server
   summary. Skipping any name = a coverage FAIL (or BLOCKED with an exact
   reason if the server is absent from `/v1/tools`).

Sweep implementation notes: `make_cassette.sh` takes the tool name and JSON
args; `drive_tool.py` creates a session, posts a turn and waits for
`tool_result` in the journal (see Appendix B, verified on the current
`target/debug/dshr` on 2026-12-20: `glob` → `tool_result` with files; full
access + an unknown name → `invalid arguments: unknown tool '<name>'` with no
approval wait). For 217 names, simply wrap them in a loop over the
`/v1/tools` list.

### 5.4. MCP meta-tools

- Besides their own tools, every connected server has
  `mcp__<server>__list_prompts`, `...__get_prompt`, `...__list_resources`,
  `...__read_resource` in the registry.
- Positive: `list_prompts`/`list_resources` on `memory-service` (or
  `atlassian-internal`), then `get_prompt`/`read_resource` with a valid
  name/URI from the output; if the list is empty — the positive is L1 only and
  an empty result is recorded.
- Negative: `get_prompt` with a nonexistent name, `read_resource` with a
  nonexistent URI → an MCP error card, no crash.
- Check as part of the L1/L2 sweep; do not duplicate each pair in §5.2.

### 5.5. Unavailable servers and negative states

| Situation | Expectation | PASS/FAIL |
|---|---|---|
| `codebase-memory-mcp` does not start | `/v1/tools` has none of its names; the log says `MCP server unavailable`; the model does not see them; a turn works without them | PASS = no phantom names, the server does not crash the harness; FAIL = startup hangs/the whole serve crashes. The report notes the environment (server snapshot error), not a Dark Harness defect |
| An MCP server dies during a call | An error-result card, the turn completes; other tools work | PASS/FAIL as observed; a process crash = FAIL |
| Total MCP network failure | Tool errors, no hang; the UI stays responsive | FAIL if a turn/UI hangs |
| Cordis plugins failed to sync | No `cordis__*`/`cmd__*`; the log says `cordis plugin sync failed`; recorded as BLOCKED/finding for plugin coverage | Coverage FAIL for plugin rows until a working plugin exists |

## 6. Right panel: files of all formats

Basis — R1 §3 (A-01…A-23), §3.5. All checks are CUA on S2 (the real desktop);
`web-e2e` and DOM probes are supplementary (§9). The default source is the file
tree in the right panel; chat links, `@` mentions, `:line` links, a directory,
a command/shortcut are separate rows.

### 6.1. Open sources and tabs

| ID | Action | Expectation | PASS/FAIL and evidence |
|---|---|---|---|
| AF-00a | Open the file navigator (a toggle in the preview header / the files page) and click a tree file | The file opens as a tab in the right panel, title = basename, the tab is active | PASS: tab and content; FAIL: wrong tab/panel not visible. UI+API (no J needed for files) |
| AF-00b | Click the same file again | Focus stays on the existing tab; no duplicate | PASS: tab count did not grow; FAIL: duplicate |
| AF-00c | Click a file link in a model answer and an `@` mention | The same file opens in the right panel; `:line` scrolls Code/Plain to the line and highlights it | PASS per R1 A-03/A-20; FAIL: old `<pre>` or line ignored |
| AF-00d | A directory link/“directory handoff” | Goes to the files page with the directory expanded (or an explanation if P2 is deferred) | PASS per the implemented R1 scope; FAIL: garbage plain text of a directory |
| AF-00e | Open two files with the same basename from different directories | Two separate tabs; the titles match, the content differs | PASS; FAIL: one tab replaces the other |
| AF-00f | Switch tabs, close via the chip, close the last one, the guide tab | The active tab switches; closing the last normal tab collapses the column; the guide cannot be closed | PASS per R1 A-04; FAIL: closing breaks the panel/session |
| AF-00g | A narrow window (<768px) and fullscreen (D0 fullscreen API), then widen again | Opening goes fullscreen, the `isFullscreen/enterFullscreen/exitFullscreen` API works; a closed panel does not reopen | PASS; FAIL: does not switch |
| AF-00h | Reload the window with tabs open; switch sessions | Tabs/chosen renderer restored per session (`dsh.sidebar-right.v1.<sessionId>`), widths — `dsh.layout.widths` | PASS per R1 A-06 (P1); FAIL: loss/mixing of sessions |

### 6.2. Format matrix

Evidence for AF-01…AF-14: `UI` (screenshot + AX + the visible renderer; for
Markdown — headings/table present, not a `<pre>`) and `API` (for AF-12 — the
presence/absence of a network read via CDP or DevTools/logs); where applicable
`AUTO` (web-e2e). `J` is not required.

| ID | Format / extensions | Fixture and opening | Expected result | Edge/negative case | PASS/FAIL |
|---|---|---|---|---|---|
| AF-01 | Markdown `.md`, `.markdown` | `r2/markdown-full.md` (and a `.markdown` duplicate) from the tree | **Semantic** Markdown: h1/h2, bold/italic, lists, quote, links, code span, fenced rust/json with highlighting and a copy button, GFM table, task list, external image; viewer menu = Markdown, Code, Plain text; no wrap button | Switch to Plain text → source; back to Markdown; a broken image shows alt; `.md` must not open as a `<pre>` by default | PASS: a rendered document + a 3-item menu; FAIL: `<pre>`/no render. UI+DOM |
| AF-02 | Code (61 languages / 115 suffixes) | `main.rs`, `app.ts`, `script.py`, `data.json`, `config.yaml`, `Cargo.toml`, `query.sql`, `Makefile`, `.vue`, `.tf` | Monospace code view: line numbers, language label, copy button (without numbers), highlighting for known languages; wrap on (aria-pressed) and toggles; viewer menu: Code, Plain text (+Markdown for `.md`) | Unknown suffix `.foo` → Plain text/source; a very long line: wrap on/off; `.json`/`.toml` parse as code | PASS: all fixture suffixes give Code (or an allowed fallback); FAIL: plain for a known language. UI+DOM |
| AF-03 | Plain text | `notes.txt`, `unknown.foo`, `one-long-line.txt` | Plain text with line numbers, wrap on; `.foo` — fallback; `.txt` — viewer menu options | Missing file → not-found (AF-13); NUL/non-UTF-8 → not-text; an empty file → an empty state without a crash | PASS; FAIL: binary garbage shown as text. UI+DOM |
| AF-04 | Images: `png,jpg,jpeg,gif,webp,bmp,ico` | `r2/img/a.png … g.ico` from the tree | `<img>` (blob URL), fit width, does not upscale a small image; no Plain text for binary formats; viewer menu Image only | A broken PNG → error state; a JPEG with EXIF orientation — observation | PASS: all 7 rendered; FAIL: download/plain. UI+DOM |
| AF-05 | SVG `svg` | `r2/img/h.svg` (with `<script>`) | `<img>` with a Blob URL (not in the DOM/iframe); the script does not run; viewer menu: Image, Code, Plain text | The script did not execute (check DOM/console); the SVG is also available as Code | PASS; FAIL: inline SVG/script execution. UI+DOM |
| AF-06 | PDF `pdf` | `r2/pdf/multi.pdf` | PDF.js pages vertically, ≥3 non-empty pages, fit width, scroll; lazy loading | A broken/empty PDF → error+retry; >32 MiB → too-large | PASS: pages visible; FAIL: empty/whole file as text. UI |
| AF-07 | HTML `html`, `htm` | `r2/html/page.html` (+`.htm`) | A sanitized static render: inline style/data-image visible, `<script>` and external resources blocked; viewer menu: HTML, Code, Plain text | `<script>` does not execute; forms/iframes/refresh removed; relative css (P1) — observation | PASS: a rich document without script execution; FAIL: source or execution. UI+DOM |
| AF-08 | Word/PowerPoint `doc,docx,ppt,pptx` | `word.docx`, `deck.pptx`; legacy — if available | Office→PDF: a loading state, then the PDF renderer with scroll/zoom; a clear conversion error | A broken docx → a localized error; no LibreOffice/office-kit → a clear message (not plain); timeout | PASS: a PDF preview; FAIL: plain text/garbage. UI |
| AF-09 | Excel `xlsx`, `xls` | `sheet.xlsx` (2 sheets); `sheet.xls` if available | A table view: sheets/grid/values; no Plain text fallback | A broken xlsx → error; multiple sheets — switching; >16 MiB/250k cells → a limit/message | PASS: a table; FAIL: `<pre>`/crash. UI |
| AF-10 | CSV/TSV `csv`, `tsv` | `data.csv`, `data.tsv` | A delimiter table; quotes/escaping/multiline fields/unequal lengths; the first row is data; viewer menu: Excel, Code (csv), Plain text | `broken.csv` (unterminated quote) → error; leading zeros/dates remain strings | PASS: table and values correct; FAIL: broken fields/no menu. UI+DOM |
| AF-11 | Unknown text `.foo` | `unknown.foo` | Plain text fallback; NUL/non-UTF-8 → not-text | `.key` (text) — plain, not unsupported; `.bin` with NUL → not-text | PASS; FAIL: unsupported for text/plain for binary. UI |
| AF-12 | Known binary containers | `archive.zip`, `clip.mp4`, `font.woff2`, `disk.dmg` | An unsupported empty state: type icon, path, message, slot `sidebar.right.tab.document.unpreviewable`; **no file read** (no request), no viewer menu/Plain text | Verify the file is not read over the network (CDP/logs); a large file must not load | PASS: no read request, state shown; FAIL: read/garbage. UI+API |
| AF-13 | Read errors | `r2/errors/nul.bin` (not-text), `missing.txt` (not-found), `dir/` (not-regular-file), `too-large.bin` >32 MiB (too-large) | Typed localized messages + Retry/Open where due; already loaded content is not wiped by metadata errors | A workspace directory → handoff to files; an `<input>` with NUL → not-text; retry after recovery → Retry | PASS: every error type recognized; FAIL: “Failed: HTTP 500”/hang. UI |
| AF-14 | Paged text / reload / changed / special names | `large-lines.txt` (>5000 lines), `r2/special/*`, `r2/a/same.md` + `r2/b/same.md` | “Load more”/scroll to EOF, an error after content does not erase it; Reload re-reads, changed banner; names with `# ? %` and Cyrillic open; two equal basenames — two tabs | Change the file on disk → banner/Reload; repeat with another line — a new revision; the address `dsh-resource://file/session/<id>/<path>` in DevTools/localStorage | PASS per R1 A-16/A-20/A-23; FAIL: truncation/loss/substitution. UI+DOM |

### 6.3. Preview header, renderer menu, wrap, reload, navigation

| ID (R1) | Action | Expectation | PASS/FAIL and evidence |
|---|---|---|---|
| A-09/A-10 | Open `.md`; press the viewer control (aria-label “Open with” / the current title) | A menu of 3 candidates in the order Markdown, Code, Plain text; the choice changes the body, the chosen renderer stays on the tab | PASS: menu and switching; FAIL: no menu/reset |
| A-11 | On Code/Plain press wrap; look for wrap on Markdown/Image | Wrap starts on; aria-pressed changes; a long line wraps/scrolls; Markdown/Image/PDF/HTML/Office/Excel have no button | PASS; FAIL: wrap on Markdown/no wrap on Code |
| A-10 | Change the file on disk; press Reload; then the changed banner | Reload re-reads only the current tab and keeps the scroll position; a changed banner + “Reload now” on an external change | PASS per the implemented scope (P1 — banner, P0 — Reload); FAIL: Reload does not update |
| A-12 | Tab title and preview header; hover | The tab = basename; the header — a path (directories subdued, tail fade, full path on hover) | PASS (P1 — header); FAIL: no path |
| A-13/A-14 | A large file/office conversion — loading; then an error with content present | A centered indicator/“Rendering document…”, an inline spinner on the next page; a metadata error is a banner, content preserved | PASS; FAIL: blank screen |
| A-21 | Navigator toggle in the header; Escape | The navigator shows/hides, the current file `aria-current`, ancestors expanded; Escape closes (if not captured) | PASS (P1); FAIL: does not open |
| A-22 | Files page/search/`workspace.files` (P2) | If implemented — search/page/command; if deferred — a “deferred P2” note in the report | PASS if implemented; otherwise a recorded deferred, not FAIL |
| A-18 | `newFilePreview` (P2, default off) | If enabled — CodeMirror 6 + Mod+F search; off by default, the setting in General | If not implemented — acceptable (P2), recorded; if enabled — the full scope |

### 6.4. Tabs/closing/persistence — already in AF-00a…AF-00h; no need to duplicate.

## 7. `/` menu and keyboard

### 7.1. Matrix B (R1 B-01…B-14)

All rows are CUA on S2 (React shell `/`); a screenshot of the open menu/popup —
UI. Where I2 added a new e2e check — also AUTO.

| ID | UI action | Expectation | PASS/FAIL and evidence |
|---|---|---|---|
| B-01 | Type `/` in an empty composer; then `hello/world`; `https://x`; `x/`; `/` after a space | `/` at the start/after a space/punctuation opens the menu; after a letter and in a URL — not; query updates; Esc closes; a repeat after dismiss does not open until a new query | PASS as observed; FAIL: menu after a letter/URL or does not open. UI |
| B-02 | Look at the empty query | Two sections: Add — File, Goal, Plan, Feedback; Commands — Compact, Permission, Model, Export; exactly this order; unlisted host commands — after Export | PASS: screenshot + AX; FAIL: different order/no sections. UI+DOM |
| B-03 | Check the en and ru locales (switch the language in Settings) | en: File/Goal/Plan/Feedback/Compact/Permission/Model/Export with descriptions per R1 §4.2; ru: `Файл`/`Цель`/`План`/`Обратная связь`/`Компактный`/`Разрешение`/`Модель`/`Экспорт`; an alias in ru; icons on the left | PASS: texts and icons; FAIL: a missing translation. UI |
| B-04 | Type `/mod`, `/per`, `/ex`, `/zzz`; in the middle of a line after text | `/mod`→Model, `/per`→Permission, `/ex`→Export (prefix-first), `/zzz`→empty; no section headings; an inline position hides input commands; description does not match | PASS; FAIL: filter by description/extra sections. UI |
| B-05 | Menu keyboard: ↓/↑, Enter, Tab, Esc, Shift+Tab, IME (if available), mouse click | Highlight moves over rows; Enter selects only when ready, otherwise a no-op; Tab selects; Esc/Shift+Tab close without a choice and without changing the draft; a click is mousedown, focus stays in the composer; a click outside closes | PASS: all sub-items; FAIL: any selection via Esc/Shift+Tab/focus loss. UI |
| B-06 | AX/DOM of the open menu | listbox, option, `aria-activedescendant` = the active row id, aria-label, section headings; focus in the composer contenteditable | PASS: check the AX snapshot; FAIL: no roles. UI |
| B-07 | `/compact`+Enter; `/permission ` + space; `/goal`+Enter; `/plan`+Enter; `/feedback` bare; `/feedback text`+Enter | Host commands execute, they do not go out as a user message; `/permission ` → claim; `/goal`/`/plan` bare → claim/usage, not a prompt; `/feedback` bare → dialog; `/feedback text` → host | PASS: the history has no user message with the command line; FAIL: sent as a prompt. UI+J |
| B-08 | `/model` → pick a model; `/permission` → pick a preset; `/file` → file picker; `/feedback` → dialog | PopupSelect opens; the choice applies the model/preset; the draft is cleared; `/file` opens the file picker; `/feedback` — a dialog | PASS for each; FAIL: garbage in the draft/not applied. UI+J |
| B-09 | In popupSelect: ArrowUp/Down, Enter/Tab, Shift+Tab/Esc, search, ArrowLeft/Right | Search auto-focuses; filters locally; the current value is the starting highlight; Enter/Tab accept; Esc/Shift+Tab close and return focus; empty/error/loading — statuses | PASS; FAIL: focus is not returned. UI |
| B-10 | After picking `/model`; a handler error; an attachment + `/compact` | The trigger span is consumed (the draft is empty); on error the draft/attachments are kept; commands without attachment support refuse | PASS; FAIL: `/model` remains in the draft. UI |
| B-11 | Click the composer `+` button | The same menu opens (Add+Commands); the catalog is data-driven (from the API/equivalent) | PASS; FAIL: `+` opens something else/nothing. UI |
| B-12 | Dismiss: Esc, click outside, restore the caret; change the query | After Esc/click outside the menu is closed and does not reopen for the same token; a new query opens it | PASS; FAIL: spontaneous reopening. UI |
| B-13 | Repeat the menu in en/ru and on another OS (section 10); IME | Keys come from `event.key`; ru/en tokens of host commands; IME pass | PASS: the same on macOS/Linux/Windows (where checked); FAIL: platform dependence. UI+AUTO |
| B-14 | An unlisted command/unknown command (mock/catalog) | Unlisted after Export; an unknown one does not break the menu; a contribution collision is an error, not a crash | PASS (if P1 is implemented); FAIL: hardcoded 8 rows without new commands |

### 7.2. Keyboard scenario (run in sequence in one session)

1. New session, empty composer. Type `/` → screenshot (the menu with two
   sections). AX: the active row is the first (`File`).
2. `↓` ×3 → `Feedback` active; `↑` → `Plan`; `Enter` → picks Plan. Expected:
   the `/` token is consumed, a Plan claim is created (the draft has `/plan `
   and a hint), the line is NOT sent as a message.
3. Clear the draft (`Esc` if needed). Type `/mo` → only Model; `Tab` → the
   model popupSelect opens (drill), search auto-focused; `Esc` → closed, focus
   returned to the composer, the draft unchanged.
4. Type `/per` → Permission; `Enter` → the preset popupSelect; `Esc`.
5. Type `/zzz` → an empty menu; `Esc`.
6. Type `hello /mo` (inline) → the menu opens (after a space); rows with a hint
   are hidden; `Esc` → closed.
7. Type `https://example.com/a/b` → the menu does not open; `hello/world` — does
   not open.
8. Click `+` → the menu; click `File` (mousedown) → the file picker opens;
   cancel (Esc) — the draft is empty, focus in the composer.
9. Pick `/compact` via the keyboard → a host command; the history has no
   `/compact` user message; a notice/command result appears.
10. `/export` → the session log ZIP downloads; verify a request/download
    happened and it is not a chat message (in a throwaway session).
11. For `/goal`, `/plan`, `/feedback` — per matrix B-07; for destructive effects
    use a throwaway session/a test goal.

## 8. Full access, approval/deny, unknown and MCP

### 8.1. Policy and expectations (after I3)

| ID | Access mode / input | Tool | Policy expectation (`decide_code` → `ApprovalPolicy::decide`) | Observable UI | PASS/FAIL and evidence |
|---|---|---|---|---|---|
| FA-01 | Full access (`danger_full`) | `mcp__atlassian-internal__jira_search_jql` | `Unknown` → Allow (Full access) | **No** approval card; immediately a tool card + MCP result | PASS: no `approval` in SSE/UI, a tool_result exists; FAIL: “Approval required”/hang. UI+J+API |
| FA-02 | Full access | an unknown name (cassette `definitely_unknown_r2_tool`) | Allow by policy → registry: `unknown tool '<name>'` | No approval; an error card `invalid arguments: unknown tool '...'`; turn completed | PASS: an error without waiting; FAIL: approval/the scenario executed. AUTO (S1) + J |
| FA-03 | Full access | bash `echo ...` | `TOOL_BASH` → Allow | No approval; command result | PASS; FAIL: approval. UI+J |
| FA-04 | Full access | a registered plugin tool (if it appears) | `Unknown` → Allow | No approval; plugin result | PASS (with a plugin); otherwise BLOCKED/see BC-21 |
| FA-05 | Full access | `read` of a path outside the workspace | `TOOL_READ` + outside → `OUTCOME_ASK_OUTSIDE` (the safeguard remains) | Approval “path is outside the workspace” | PASS: the card is present (do not confuse with MCP); FAIL: the safeguard disappeared |
| FA-06 | Workspace write | `mcp__atlassian-internal__jira_search_jql` | `Unknown` → Ask `unknown tool` | “Approval required” with the tool name; Allow → MCP call; Deny → no call, an error result, the turn completes | PASS: both branches; FAIL: a call without a card/Allow does not execute. UI+J |
| FA-07 | Workspace write | `definitely_unknown_r2_tool` (cassette) | Ask `unknown tool` → Allow → registry error; Deny → no call | The same approval card; after Allow — `unknown tool '...'`; after Deny — no registry call | PASS; AUTO proxy: without an approval answer there is no `tool_result` for 3 s → POST /cancel. J+API |
| FA-08 | Workspace write | `bash` | Ask `shell commands require approval` | An approval card; Deny → the file is not created; Allow → executed | PASS; FAIL: execution without Allow. UI+J |
| FA-09 | ReadOnly access | `write`/`bash`/MCP/unknown | `OUTCOME_DENY_READ_ONLY` (for non-allowlist) | Denial without an approval card; an error result with “read-only access does not allow ...”; no side effects | PASS; FAIL: an approval card/execution. UI+J |
| FA-10 | AutoReview | MCP/unknown | Ask → reviewer (experimental) | The reviewer decides; the UI may not show a card | Policy auto-tests; manual — observation, not mandatory |
| FA-11 | Full access + preset Plan/Question | MCP/bash | `full_access` zeroes preset_denies → Allow | The Full access banner is active, the Plan preset is shown; MCP without approval | PASS per R1 §5.5/A-? (P1 observation) |
| FA-12 | Reload / a new session after Full access | — | The session access is kept/shown in the access-chip and banner; an audit record | After reload (same session) — Full access and the banner; `security-audit.jsonl` has `to: danger_full`, `acknowledge: full-access` | PASS per the existing e2e (web-e2e lines 4335-4386, 5945-6252); FAIL: a silent reset |

### 8.2. CUA scenarios (S2, one throwaway session per scenario)

1. **Open access.** Access chip → “Full access” → the consequences dialog:
   confirm **disabled** until the acknowledgement checkbox; tick it → confirm;
   expect the “Full access” chip and the persistent banner “Full access is
   active for this session: … approvals are skipped.” Screenshot+AX; check
   `~/.dshr/security-audit.jsonl` (the last record — danger_full +
   acknowledge). Already covered by web-e2e; in V1 repeat in the real desktop.
2. **Bash under Workspace write.** Switch the chip back to “Workspace write”
   (new session). Prompt BT-05 → an approval card; press **Deny** → the file
   `r2/bash-demo.txt` is not created, an error result; repeat → **Allow** →
   the file is created. Record both UI states and the journal.
3. **Full access.** Enable Full access in a clean session (step 1). Prompt
   `bash`: `printf 'fa ok\n' > r2/full-access-demo.txt` → a tool call card
   immediately, **no** approval; the file exists.
4. **MCP under Full access.** Prompt MM-01 (`jira_search_jql`). Wait for the
   result: no approval appears; a tool_result with MCP data/an error. Repeat
   with `mcp__memory-service__memory_health` if Jira is unavailable.
5. **MCP under Workspace write.** Switch access back to Workspace write (same
   or a new session). Prompt MM-01 → “Approval required” (reason `unknown
   tool`) → Deny → an error/no call; repeat → Allow → the MCP result.
6. **Cancel an approval.** Prompt bash; when the card appears — press
   Stop/cancel the turn. Expected: cancelled, the card gone, no side effect.
7. **Unknown name** — S1/cassette only (unreachable with a real model: the
   model does not see unknown names in the tool list). Record in the report:
   “unknown was checked automatically, not by CUA”.
8. **Audit and persistence.** `security-audit.jsonl` — permission change
   records; the session journal has no `approval` events shown to the user
   under Full access.

### 8.3. Automatic evidence

- `cargo test -p dshr-kernels -p dshr-agent` — the `decide_code` and
  `ApprovalPolicy` matrix (new tests from R1 §5.4: DangerFull+Unknown → Allow,
  WorkspaceWrite+Unknown → Ask, same for MCP, read-only/preset safeguards).
  Expect exit 0; in the log — test names `kernel_matches_the_original_policy_matrix`,
  `unknown_tool_escalates*`, `mcp...`.
- S1 cassette recipe (verified 2026-12-20 on `target/debug/dshr`):
  `make_cassette.sh definitely_unknown_r2_tool '{}'` + `drive_tool.py … danger_full`
  → within ≤2 s a `tool_result`: `invalid arguments: unknown tool
  'definitely_unknown_r2_tool'`, `is_error: true` — no approval. The same call
  with `--cassette` in Workspace write must not produce a `tool_result` without
  an approval answer (3 s timeout → cancel) — an automatic “waiting for
  approval” signal.
- `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` —
  existing approval/full access checks (labels “approval dialog is shown for
  bash”, “legacy Full access sends…”, “persistent session banner …”).
  **Important:** the current web-e2e mostly drives `/legacy` (see
  `web-e2e.py:1089-1092`); new React-shell `/` checks for Full access/unknown/MCP
  must be added by I1–I3, or V1 records their absence as an automation gap and
  closes it with CUA (§9.3).

## 9. Automatic and manual checks

### 9.1. Automatic commands (V1, from the repository root)

| # | Command | Expectation | Evidence |
|---|---|---|---|
| A-1 | `cargo test -p dshr-tools -p dshr-kernels -p dshr-agent -p dshr-server` | exit 0; policy/registry/agent/server green | `auto/cargo-core.log` |
| A-2 | `cargo test -p dshr-office -p dshr-browser -p dshr-jobs -p dshr-skills -p dshr-mcp -p dshr-lsp -p dshr-cordis -p dshr-wasm -p dshr-workflow -p dshr-team -p dshr-schedule` | exit 0; tool families | `auto/cargo-families.log` |
| A-3 | `cargo check --manifest-path crates/desktop/Cargo.toml --locked` | exit 0 | `auto/cargo-desktop-check.log` |
| A-4 | `DSHR_REQUIRE_LIVE=1 python3 scripts/web-e2e.py --binary target/debug/dshr` | exit 0; no skip (DSHR_REQUIRE_LIVE=1) | `auto/web-e2e.log` |
| A-5 | `python3 scripts/check-doc-pairs.py` | exit 0; `doc pairs: N pairs checked` | `auto/doc-pairs.log` |
| A-6 | `DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh /Users/maksim/.dshr r2-probe-token` | exit 0; 30 builtin + 217 MCP (current home) | `auto/tools-before.txt` |
| A-7 | `sh docs/reports/2026-12-20-desktop-clickthrough/make_cassette.sh <tool> '<args>' <file>` + `drive_tool.py …` for 30 built-in and all 217 MCP (L1, §5.3) | exit 0 each; 247 `tool_result` records; summary | `auto/sweep/*.json`, `auto/sweep-summary.json` |
| A-8 | S1 unknown-full-access recipe (§8.3) | exit 0; error `unknown tool '...'`; in Workspace write — no tool_result for 3 s | `auto/unknown-full-access.json` |
| A-9 | Windows: `pwsh -File scripts/windows-gui-smoke.ps1 -ReportPath <out>` in the VM | exit 0; `passed=true` | `auto/windows-gui-smoke.json` |
| A-10 | Linux: the same cargo commands and `web-e2e.py` in Lima (and/or an API sweep on the Linux binary) | exit 0 (if Chrome/network are available; otherwise BLOCKED with a reason) | `auto/linux-*.log` |

Additionally (if possible): `cargo test --workspace` — full regression;
`cargo build --manifest-path crates/desktop/Cargo.toml --locked` — a desktop
build; `cargo test -p dshr-server --test http` — HTTP routes; `git diff --stat`
— V1 adds no product changes.

### 9.2. Manual CUA checks (what automation does not cover)

- Real model answers (S2): 15 base + 16 conditional (including `subagent` in
  Orchestration) + 10 MCP representatives + `ask_user` — with a visual tool
  card and result.
- Right panel and formats: visual rendering (not `<pre>`), tabs, renderer menu,
  wrap, reload, fullscreen, persistence, errors (AF-01…AF-14, AF-00a…h).
- `/` menu: sections, ru/en texts, filter, keyboard, popupSelect, `+`, dismiss
  (B-01…B-14; screenshots + AX).
- Approval/Full access: Allow/Deny cards, no approval under Full access, the
  banner, audit, cancel.
- Platform differences of keyboard/paths: macOS — CUA; Windows — VNC/CDP
  smoke; Linux — if a GUI stand exists, otherwise a documented BLOCKED.

### 9.3. Stop rules

1. Any P0 FAIL (A/B of R1, §4–§8) → V1 **failed**, findings with severity; it
   cannot be offset by PASSes of other rows.
2. Never mark PASS from code/source reading instead of observation; PASS only
   from an actual UI/API/log observation.
3. BLOCKED is not PASS; it stays in the report with a reason and states what
   was not checked (for example “MCP positive blocked: Jira 401”).
4. If an automatic command fails, first classify: product defect → FAIL/finding;
   stand problem → BLOCKED + what to fix in the stand. A silent skip is worse
   than FAIL.
5. If a new e2e check for `/` is missing, record it as an automation gap; the
   manual CUA is still mandatory for P0, and the report does not call
   hand-checked items “automatic coverage”.

## 10. macOS / Linux / Windows run

### 10.1. Platform matrix

| Platform | Stand | Automated | Manual | Evidence |
|---|---|---|---|---|
| **macOS** (host) | S2: `/Applications/Dark Harness.app` (record sha256 + version) and/or `target/debug/dshr-desktop`; S1: `target/debug/dshr` | A-1…A-8, A-10; web-e2e; cassette sweep; `/v1/tools` | The entire CUA matrix of §4–§8 on S2 | `macos/*.png/.txt`, `journals/`, `auto/` |
| **Windows 11 x64** | QEMU VM `.vm` (guest `dshr`/`dshr`, ssh 127.0.0.1:2222, VNC 5901; `.vm/run-vm.sh`, `.vm/ssh.exp`); build the current tree `x86_64-pc-windows-gnu` / `pwsh scripts/windows-gui-smoke.ps1` | A-1…A-7 in the VM (as far as cargo/binaries are available), `windows-gui-smoke.ps1` (CDP + WebView2), API sweep on `dshr.exe` | Via VNC/`click.py`/`input.py`: the Full access chip, `/` menu (Ctrl keys), open 2–3 formats (md/png/pdf/xlsx), approval Deny/Allow; if a VNC run is impossible — BLOCKED | `windows/report.json`, VM screenshots, `auto/windows-gui-smoke.json` |
| **Linux x86_64** | Lima VM `anneal` (Ubuntu 24.04, kernel 7.0; `limactl start anneal`, `limactl shell anneal`); binary `target/x86_64-unknown-linux-gnu/debug/dshr` (rebuild from the current tree); GUI — only with WebKitGTK/a display | A-1…A-7 with Linux binaries; API/cassette sweep; web-e2e if Chrome is in the VM | Linux GUI desktop — if a display/WebKitGTK exists, CUA is not reachable from macOS; proxy — CDP/web-e2e + API; otherwise BLOCKED (not PASS) | `linux/*.log`, `auto/linux-*.json` |

### 10.2. macOS (main stand, CUA available)

1. Record: `sw_vers`, `uname -m`, the version/`sha256` of the app and of
   `target/debug/dshr`, `git rev-parse HEAD`, `git status --short` (V1 must not
   change product code).
2. Build/rebuild `cargo build -p dshr-cli --bin dshr` and
   `cargo build --manifest-path crates/desktop/Cargo.toml` (or use the installed
   `/Applications/Dark Harness.app`); record which artifact is tested.
3. Start S1 (cassette) in a temp home, run A-6…A-8 and the sweep.
4. Start S2: `DSH_HOME=~/.dshr DSHR_DESKTOP_LOCAL=1` (or attach to S1 via
   `DSHR_DESKTOP_SERVER_URL`/`DSHR_DESKTOP_TOKEN`) — **do not** rely on the
   inherited `DSH_HOME`; check the window, input, `cua.getCapabilities()`,
   `sessionLocked=false`. CUA actions — with minimal disruption, after
   activating the app.
5. Run §8 (Full access/approval) → §7 (`/` menu) → §6 (formats/panel) →
   §4–§5 (tools). After each stage — `results.json`.
6. Collect evidence, grep for secrets, write the report.

### 10.3. Windows

1. Start the VM (`.vm/start-swtpm.sh` + `.vm/run-vm.sh`; check VNC/ssh).
2. Build/copy current artifacts: `dshr.exe` (target `x86_64-pc-windows-gnu`,
   from the current tree: `cargo zigbuild -p dshr-cli --bin dshr --target
   x86_64-pc-windows-gnu --release`, or a build in the VM) and
   `dshr-desktop.exe` + `dshr.exe` next to it (a Windows Tauri build in the VM/CI
   `windows-2025`). Record `sha256sum` in the VM.
3. Automation: in the VM `pwsh -NoProfile -ExecutionPolicy Bypass -File
   scripts\windows-gui-smoke.ps1 -ServerExe … -DesktopExe … -ReportPath
   <out>`. Expect `passed: true` (CDP to WebView2). Copy the report to
   `docs/reports/2026-12-20-desktop-clickthrough/windows/`.
4. API/cassette sweep on `dshr.exe` in the VM: the same `probe_tools.sh`
   (PowerShell or curl.exe/python) and `drive_tool.py` (Python may be absent in
   the VM — then curl.exe and JSON parsing; or copy the helper scripts). Expect:
   30 builtin; MCP depends on the VM network (may be BLOCKED for servers).
5. Manual GUI minimum via VNC + `.vm/click.py`/`.vm/input.py`: Full access
   (chip, dialog, banner), approval Deny/Allow for bash, `/` menu (Ctrl
   combinations; on Windows `primary` = Ctrl), open `markdown-full.md`, `a.png`,
   `multi.pdf`, `sheet.xlsx`, “unsupported zip”. Screenshots — `windows/*.png`.
   If VNC input does not work (slow QEMU TCG/focus) — BLOCKED with evidence.
6. Record differences: `C:\…` paths, drive letters in file addresses, shortcuts,
   separators in the tree.

### 10.4. Linux

1. `limactl start anneal` (if stopped), `limactl list`.
2. Copy/rebuild `dshr` from the current tree for Linux (`cargo zigbuild -p
   dshr-cli --bin dshr --target x86_64-unknown-linux-gnu` or a build in Lima);
   check `dshr doctor --json` (sandbox: landlock) and `--version`.
3. Automation in Lima: cargo tests (if the toolchain is there), `probe_tools.sh`
   (curl+python3), cassette sweep; `scripts/web-e2e.py` — if Chrome exists
   (`DSHR_REQUIRE_LIVE=1`); otherwise record which AUTO did not run — BLOCKED.
4. GUI: install the Tauri dependencies (`libwebkit2gtk-4.1-dev`,
   `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf`) and build the
   desktop; run under Xvfb/a display. CUA from macOS cannot reach the Lima GUI:
   use `web-e2e`/CDP or Xvfb screenshots; do not promise a full CUA matrix on
   Linux — state the stand limitation.
5. Minimum for Linux parity: tool registry, formats via the server/web-e2e
   (Markdown/PNG/PDF/xlsx), `/` menu via web-e2e (if the new check exists),
   Full access/unknown via cassette on the Linux binary. Everything not run is
   BLOCKED with a reason.

### 10.5. Cross-OS comparison

- The same `results.json` format and IDs on all platforms; only `platform`
  differs.
- Compare: the tool set `(names)` — must match up to the MCP servers available
  on the VM network; P0 results; error texts that are platform-specific (paths)
  are not FAIL if the meaning is preserved.
- Record the differences as a “macOS / Windows / Linux: PASS/FAIL/BLOCKED” table
  in the final report.

## 11. V1 execution order

1. **Preflight (15 min).** Load the `computer-use` skill; read R1/D0; record
   `git rev-parse HEAD`, `git status --short`, binary sha256; create the evidence
   directory; check `cua.getCapabilities()`.
2. **Build and auto baseline (20–40 min).** `cargo build` of the debug binary
   and the desktop; A-1…A-5 (record exit codes); create fixtures (§2.3); A-6/A-7
   (inventory + sweep).
3. **Auto policy (10 min).** A-8; confirm the new I3 tests are in the
   `cargo test -p dshr-kernels -p dshr-agent` output; existing web-e2e.
4. **CUA macOS: Full access (20 min).** §8.2: access chip, audit, bash
   deny/allow, Full access, MCP without approval, Workspace write MCP approval,
   cancel.
5. **CUA macOS: `/` menu (30 min).** §7.2 in full; screenshots of the sections
   and popupSelect; ru/en.
6. **CUA macOS: files/panel (40–60 min).** §6.2 all rows AF-01…AF-14 +
   AF-00a…h; plus A-10…A-23 from §6.3 that are implemented.
7. **CUA macOS: tools (30–60 min).** BT-01…BT-15, BC-01…BC-16, BC-21…BC-23 (if
   the plugin works), one MCP representative MM-01…MM-10 each; `subagent` in
   Orchestration. S1 cards for “unknown” are not CUA.
8. **Windows and Linux (20–40 min each + build).** §10.3/§10.4; if unavailable
   — BLOCKED and findings.
9. **Summary (20 min).** `results.json`; findings (FAIL/BLOCKED); final report
   RU + EN; `check-doc-pairs.py`; secret grep; final V1 status and a message to
   the captain with source_task_id/source_attempt_id.

V1 final report (section template): stand conditions; inventory and diff; a
summary PASS/FAIL/BLOCKED table by group (BT/BC/MM/AF/B/FA/A); findings
(severity/problem/requiredFix/file:line); a cross-platform table; what was not
checked and why; evidence links.

## 12. Risks and limitations

- **Model stochasticity (S2).** The model may not call the target tool or may
  call another one; the criterion is the target tool in the journal. One retry/
  rephrase is allowed, and both facts are recorded. The main channel for a
  strict “the tool is callable” proof is the S1 cassette (model-independent);
  S2 proves the real model/UI shows it.
- **MCP dependencies.** Jira/Confluence/Postgres/ssh/context7/jev/tla need
  network and access; some may be unavailable in a VM/on Linux. A blocked
  positive → BLOCKED, the L1 call (validation/error) exists; do not report it as
  a positive PASS.
- **Destructive MCP tools.** Do not call with valid args against real data;
  L1 only; write tests — on a test record with cleanup (memory-service) or not
  at all.
- **`codebase-memory-mcp` and Cordis.** In the snapshot they do not start/sync —
  plugin coverage is BLOCKED; without a working plugin, plugin tools cannot be
  PASS. The cause is in the environment (daemon endpoint) or in the installed
  plugins, not necessarily in Dark Harness code — state findings as observed.
- **No web_search key.** The positive is impossible; record BLOCKED, the
  negative (`BRAVE_SEARCH_API_KEY is not set`) — PASS.
- **Office legacy `.doc/.ppt/.xls`** may not be generatable without LibreOffice;
  do not mark untested extensions PASS.
- **Linux/Windows GUI stands.** CUA is available on macOS only; Windows — QEMU
  VNC/CDP, Linux — Xvfb/web-e2e. Record the limitations as BLOCKED; do not pass
  a server/headless run off as a native GUI check.
- **Stale UI selectors.** After I1/I2 the React shell changes (vendored 0.3.0-rc.4
  packages); the plan uses visible texts/roles, not only old CSS classes. For
  DOM auto-probes, verify selectors on the spot.
- **Time.** The 217-tool sweep is automated; manual CUA — 30+10 representatives,
  not all 217, otherwise the run does not fit a reasonable time.
- **Evidence security.** Tokens/keys/MCP passwords never get into the report;
  before handover — a grep check and log scrubbing.

## Appendix A. Full MCP tool list (snapshot)

Source: [2026-12-20-desktop-tools-inventory.json](../reports/2026-12-20-desktop-tools-inventory.json)
(names without the `mcp__<server>__` prefix). The same names must appear in
`results.json` after the sweep (217 records).

```
atlassian (100): confluence_add_comment confluence_add_inline_comment confluence_add_label confluence_check_content_permissions confluence_copy_page confluence_create_page confluence_create_page_from_template confluence_delete_attachment confluence_delete_page confluence_download_attachment confluence_download_content_attachments confluence_get_attachments confluence_get_comments confluence_get_inline_comments confluence_get_labels confluence_get_page confluence_get_page_children confluence_get_page_diff confluence_get_page_history confluence_get_page_images confluence_get_page_restrictions confluence_get_page_template confluence_get_page_views confluence_get_space_page_tree confluence_get_space_permissions confluence_list_page_templates confluence_move_page confluence_reply_to_comment confluence_search confluence_search_user confluence_set_page_restrictions confluence_update_page confluence_update_page_section confluence_upload_attachment confluence_upload_attachments get_prompt jira_add_comment jira_add_issues_to_sprint jira_add_watcher jira_add_worklog jira_assign_issue jira_batch_create_issues jira_batch_create_versions jira_create_customer_request jira_create_issue jira_create_issue_link jira_create_remote_issue_link jira_create_sprint jira_create_version jira_delete_issue jira_download_attachments jira_edit_comment jira_get_agile_boards jira_get_all_projects jira_get_board_issues jira_get_create_fields jira_get_cross_project_dependencies jira_get_field_options jira_get_issue jira_get_issue_dates jira_get_issue_development_info jira_get_issue_images jira_get_issue_proforma_forms jira_get_issue_sla jira_get_issue_watchers jira_get_issues_development_info jira_get_link_types jira_get_proforma_form_details jira_get_project_components jira_get_project_epic_hierarchy jira_get_project_fields jira_get_project_issue_types jira_get_project_issues jira_get_project_versions jira_get_queue_issues jira_get_request_type_fields jira_get_request_types jira_get_service_desk_for_project jira_get_service_desk_queues jira_get_sprint_issues jira_get_sprints_from_board jira_get_transitions jira_get_user_profile jira_get_worklog jira_link_to_epic jira_move_issues_to_backlog jira_remove_issue_link jira_remove_watcher jira_search jira_search_assignable_users jira_search_fields jira_search_projects jira_transition_issue jira_update_issue jira_update_proforma_form_answers jira_update_sprint jira_update_version list_prompts list_resources read_resource
atlassian-internal (22): bitbucket_get_pull_request bitbucket_healthcheck bitbucket_list_projects bitbucket_list_pull_requests bitbucket_list_repos confluence_get_page confluence_get_page_children confluence_healthcheck confluence_list_spaces confluence_search_cql confluence_search_text confluence_update_page get_prompt jira_get_issue jira_get_issue_comments jira_healthcheck jira_list_components jira_list_projects jira_search_jql list_prompts list_resources read_resource
context7 (6): get_prompt list_prompts list_resources query-docs read_resource resolve-library-id
jev (7): get_prompt jev_ask jev_check jev_rank list_prompts list_resources read_resource
memory-service (30): commit_session_legacy get_bootstrap_profile get_onboarding_guide get_prompt get_quarantined_memories list_prompts list_resources memory_cleanup memory_conflicts memory_consolidate memory_delete memory_detail memory_distill memory_explore memory_graph memory_health memory_list memory_quality memory_resolve memory_search memory_stats memory_store memory_store_session memory_update mistake_note_add mistake_note_delete mistake_note_search mistake_note_update read_resource unquarantine_memory
postgres-redos03 (5): get_prompt list_prompts list_resources query read_resource
postgres-redos08 (5): get_prompt list_prompts list_resources query read_resource
project-knowledge (24): collect_tests dag_impact dag_node doc find_symbol get_prompt get_symbol glossary java_class java_search jira_issue jira_search knowledge_status lesson list_prompts list_resources project_map read_resource registry_entry runs_summary schema_table schema_tables search tla_model
remote-ssh (6): get_prompt list_prompts list_resources read_resource run_remote_command run_remote_pytest
tla (12): get_prompt list_prompts list_resources read_resource tla_healthcheck tla_last_results tla_list_counterexamples tla_list_models tla_read_model tla_run tla_run_counterexample tla_validate_configs
```

## Appendix B. Cassette, tool invocation and probe

The helper files already live in `docs/reports/2026-12-20-desktop-clickthrough/`
(they are V1 evidence tools, not product code).

`make_cassette.sh` — a deterministic model calling the given tool:

```sh
#!/bin/sh
# usage: make_cassette.sh <tool> '<args-json>' <out.json>
python3 - "$1" "$2" "$3" <<'PY'
import json, sys
tool, args, out = sys.argv[1], json.loads(sys.argv[2]), sys.argv[3]
cassette = {"model": "deepseek-flash", "calls": [
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "tool_use_start", "index": 0, "id": "call_r2", "name": tool},
   {"type": "tool_input_delta", "index": 0, "json": json.dumps(args)},
   {"type": "done", "stop_reason": "tool_use"}],
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "text_delta", "text": "R2 done"},
   {"type": "done", "stop_reason": "end_turn"}],
]}
with open(out, "w", encoding="utf-8") as fh:
    json.dump(cassette, fh, ensure_ascii=False)
PY
```

`drive_tool.py` — create a session, post a turn, wait for `tool_result` in the
journal and print it:

```python
import json, pathlib, sys, time, urllib.request
base, token, home, workdir = sys.argv[1:5]
access = sys.argv[5] if len(sys.argv) > 5 else None

def req(method, path, body=None):
    request = urllib.request.Request(
        base + path, method=method,
        headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"},
        data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)

sid = req("POST", "/v1/sessions", {"cwd": workdir})["session"]["id"]
body = {"prompt": "r2 cassette"}
if access:
    body["access"] = access
if access == "danger_full":
    body["acknowledge"] = "full-access"
req("POST", f"/v1/sessions/{sid}/turns", body)
journal = pathlib.Path(home) / "sessions" / sid / "session.v1.jsonl"
deadline = time.time() + 30
while time.time() < deadline:
    if journal.exists():
        rows = [json.loads(line) for line in journal.read_text(encoding="utf-8").splitlines() if line.strip()]
        results = [row for row in rows if row.get("type") == "tool_result"]
        if results:
            print(json.dumps(results, ensure_ascii=False))
            sys.exit(0)
    time.sleep(0.2)
print("TIMEOUT", journal)
sys.exit(2)
```

Run (S1; temp home; safe-mode for built-ins; for MCP drop `--safe-mode` and put
`config.yaml`/`skills`/`ca`/`cordis` into `$TMP/home`):

```sh
TMP=$(mktemp -d /tmp/dshr-r2.XXXXXX)
sh docs/reports/2026-12-20-desktop-clickthrough/make_cassette.sh \
  glob '{"pattern":"*.md","path":"docs/plans"}' "$TMP/cassette.json"
DSH_HOME="$TMP/home" target/debug/dshr serve --home "$TMP/home" --profile default \
  --port 0 --token r2-token --safe-mode --cassette "$TMP/cassette.json" \
  >"$TMP/serve.log" 2>"$TMP/serve.err" &
SERVE_PID=$!
for i in $(seq 1 80); do grep -q listening "$TMP/serve.log" && break; sleep 0.25; done
PORT=$(grep -ho '127\.0\.0\.1:[0-9]*' "$TMP/serve.log" | head -1 | cut -d: -f2)
python3 docs/reports/2026-12-20-desktop-clickthrough/drive_tool.py \
  "http://127.0.0.1:$PORT" r2-token "$TMP/home" "$PWD" danger_full
kill "$SERVE_PID"; rm -rf "$TMP"
```

Verified 2026-12-20 on the current `target/debug/dshr` (log: [preflight-2026-12-20.txt](../reports/2026-12-20-desktop-clickthrough/preflight-2026-12-20.txt)):

- `glob` via the cassette → a `tool_result` with `name: glob`, `is_error: false`,
  a list of `docs/plans/*.md` (exit 0);
- `definitely_unknown_r2_tool` with `danger_full` → a `tool_result`
  `invalid arguments: unknown tool 'definitely_unknown_r2_tool'`,
  `is_error: true`, with no approval wait (exit 0). This confirms FA-02/§8.3
  and the sweep recipe are executable.

`probe_tools.sh <home> <token> [serve args]` — a `/v1/tools` snapshot:

```sh
DSHR_BIN=target/debug/dshr sh docs/reports/2026-12-20-desktop-clickthrough/probe_tools.sh \
  /tmp/dshr-r2-home r2-probe-token --safe-mode | tail -5
```

## Appendix C. ID summary and R1 traceability

| Group | Number of IDs | Covers R1 |
|---|---|---|
| BT-01…BT-15 | 15 | base tool tools (not in A/B) |
| BC-01…BC-23 | 23 | conditional/plugin; A-xx not duplicated |
| MM-01…MM-11 | 11 | MCP servers, including `mcp__atlassian-internal__jira_search_jql` |
| AF-00a…h, AF-01…AF-14 | 22 | A-01…A-23 (right panel/formats) |
| B-01…B-14 | 14 | B-01…B-14 (`/` menu) |
| FA-01…FA-12 | 12 | §5 of R1 (Full access/unknown/MCP/approval) |
| A-1…A-10 | 10 | §7.2 of R1 (commands) + inventory/reconciliation |

Total: 15 + 23 + 11 + 22 + 14 + 12 + 10 = 107 IDs; plus 217 machine
MCP-L1 records and 30/217 coverage counters. Every ID must have a record in
`results.json` (PASS/FAIL/BLOCKED) or be explicitly marked as informational
(for example A-22/A-18 with a deferred P2 — “deferred P2”).
