[Русский](EXTERNAL-REVIEW-2026-12-10-flash.md) | English

# External review of dshr (one-off, independent)

- **Date:** 10.12.2026 · **Slice:** `main` @ `5f5e2c5` (492 commits, one author)
- **Reviewer:** external review agent (flash) · **Nature:** read-only; the only file created is this report

## 1. Method and scope

Read code and documents, did not run the product. Documents: `README.md`, `docs/TECH-DEBT.md`,
`docs/LIMITATIONS.md`, `docs/ARCHITECTURE.md` (selectively), `docs/PARITY.md`, `docs/PLUGINS.md`,
`SECURITY.md`, `docs/adr/009`, `docs/adr/024`, `deny.toml`, `.github/workflows/ci.yml`,
`scripts/check.sh`, `scripts/audit-unwraps.py`, history (`git log --oneline -60`, `--stat` of the last
8 commits, diff `5f5e2c5`).

Code: `crates/server/src/{lib,auth,plugin_web,plugin_proxy,web_assets,fs_api,turn_api,turn_runtime}.rs`,
`crates/web/src/{main.rs,ui/slots.rs,ui/net.rs}`, `crates/cordis/src/client/{page.rs,bridge.js}`,
`crates/sandbox/src/lib.rs`, `crates/cli/src/sandbox_exec/{mod,linux}.rs`, `crates/agent/src/approval.rs`,
`crates/tools/src/{registry.rs,tools/{read,write}.rs}`, `crates/session-jsonl/src/lib.rs`,
`crates/desktop/src/{recovery,lifecycle}.rs`, selectively `browser`, `lsp/tests`, `office`.

Ran only safe things: `python3 scripts/audit-unwraps.py --check` (production=0, test=1013),
`grep`/`wc` counts (275 files / ~180k lines in `crates/*/src`, ~784 test attributes), `git`.

**Deliberately did not do:** `cargo test`, `cargo clippy`, builds, `web-e2e.py`, `plugin-smoke.py`,
network, live OAuth/Chrome/LSP/Office. Therefore runtime behavior is either inferred from code and marked,
or moved to §5.

## 2. Strengths

- **Process.** CI runs fmt, platform branches, `repo-hygiene`, `audit-unwraps`, clippy `-D warnings`,
  nextest on macOS/Ubuntu/Windows, doc tests, separate web (host + wasm32), web-e2e, perf, `cargo-deny`,
  coverage; `scripts/check.sh` repeats the gates locally. For a single-author project this is rare.
- **Fail-closed.** `Sandbox::confine` errors without a backend (`crates/sandbox/src/lib.rs:130-141`), Windows
  is off without `DSHR_WINDOWS_SANDBOX` (`:203-205`), the Landlock helper exits with 125 when "not enforced"
  (`crates/cli/src/sandbox_exec/linux.rs:69-73`), auto-review and the verdict parser refuse on timeout/
  garbage (`crates/server/src/turn_runtime.rs:297-330`), an interrupted approval = "no" (`:253`).
- **The panic audit works** — verified by running: production=0 on 68 files, 1013 test sites separately.
- **Journal:** append-only + `sync_data` per batch, `seq` continuity check, tail repair, summary cache
  with validation by length+mtime (`crates/session-jsonl/src/lib.rs:193-230,505-511,594-607`).
- **Monolith splitting is honest:** `server/lib.rs` 1072, `cli/main.rs` 153, `web/main.rs` 1489,
  `desktop/main.rs` 694 (matches TECH-DEBT W2); diff `5f5e2c5` is a move without behavior loss,
  each refactor rebuilds `dist`.
- **Frame host page escaping:** `escape_script` (`<` → `\u003c`) in JSON/catalog, `js_string`
  via JSON, bundle in base64, refusal on `</script` in the plugin runtime
  (`crates/cordis/src/client/page.rs:98-107,210-214`, `crates/server/src/plugin_web.rs:414-422`).
- **Boundaries are named:** TECH-DEBT W7/W8 fix accepted holes, SECURITY.md — the trust model
  (sidecar/MCP are not a sandbox) and known gaps.
- **Care with paths/commands:** `workspace_file` canonicalizes and checks `starts_with(root)`
  (`crates/server/src/fs_api.rs:106-118`), assets — 32-hex capability and package boundary, plugin installation
  via `Command::new(current_exe())` without shell.

## 3. Findings

**P0: none found.** Below are 3 × P1 and 17 × P2. P1 is what I would not ship to an external release; for personal
use it may be an accepted risk, but it must be recorded explicitly.

### P1

**F1 · P1 · Plugins/token.** The full server bearer token travels in the `src` of every plugin iframe and is
available to third-party plugin code.
Evidence: `crates/web/src/ui/slots.rs:569,953` substitute `token = encode(&ui.token.get_untracked())`
(this is the API token from `?token=`/localStorage, `crates/web/src/ui/net.rs:47-57`), the server accepts it
(`crates/server/src/plugin_web.rs:252`); nearby is the comment "The frame has no user token and no network
access" (`slots.rs:204-205`) and `docs/PLUGINS.md:993` "the token is only needed to issue it".
Impact: the frame reads `location.search`; in asset mode and for frames with `host_modules` the CSP allows
`connect-src <origin>` (`plugin_web.rs:382-410,475-484`) ⇒ the plugin calls `/v1/*` as the user, bypassing the bridge
(the chain client half → `config-form-mutate` → host half with network — **assumption**).
Recommendation: a one-time route-scoped capability (TTL of minutes) instead of the bearer; remove the token from `src`.

**F2 · P1 · Approvals.** "Path inside the workspace" is checked lexically, so a symlink inside the workspace
bypasses approval for `read`/`write`/`edit`.
Evidence: `crates/agent/src/approval.rs:184-186,229` and `:280-292` (`normalize` folds `..`, does not touch the FS),
tools use `resolve_path` without `canonicalize` (`crates/tools/src/registry.rs:348-355`);
the Seatbelt symlink test (`crates/sandbox/src/lib.rs:496-512`) checks only `bash`.
Impact: `ln -s ~/.ssh ws/l` + `read ws/l/id_rsa` reads `~/.ssh`, `~/.aws`, `credentials.json` **without**
confirmation; likewise writes outside the workspace — the most likely path for prompt injection.
Recommendation: resolve the real path (`canonicalize`/`openat2` + `RESOLVE_BENEATH`) in the policy; test
"symlink outward ⇒ Ask".

**F3 · P1 · Plugin proxy.** The upgrade/WebSocket proxy does not check Origin, unlike the HTTP proxy.
Evidence: `crates/server/src/plugin_proxy.rs:79` (`plugin_upgrade_proxy`) does not call
`plugin_route_origin_allowed` (`:38-46`), while the HTTP path calls it at `:240`.
Impact: cross-site WebSocket hijacking — any page opens
`ws://127.0.0.1:<port>/<plugin-upgrade-path>` and talks to the plugin's host half through the tunnel.
Recommendation: the same origin/loopback check before `http_upgrade`; non-loopback Origin ⇒ 403.

### P2

**F4 · P2 · Plugin proxy.** `Origin: null` is treated as trusted ⇒ a sandbox iframe of any site passes the
check, and responses come with `ACAO: *`.
Evidence: `plugin_proxy.rs:42-44` (`origin == "null" => true`), `:59-63,:374-380`; the whole API is wrapped in
`CorsLayer::permissive()` (`crates/server/src/lib.rs:548`); `docs/PLUGINS.md:274-277` promises 403 to a "foreign site".
Impact: a malicious page via `<iframe sandbox="allow-scripts">` reads plugin routes (balance/usage).
Recommendation: bind routes to a frame capability (like assets); narrow CORS to same-origin/loopback.

**F5 · P2 · Web shell.** The main UI page is served without CSP and `X-Frame-Options`; CSP exists only for frames.
Evidence: `crates/server/src/web_assets.rs:13-24` sets only `Set-Cookie`; the only CSP in the
server is `plugin_web.rs:363`; there is no meta-CSP in `crates/web/dist/index.html`.
Impact: no defense in depth against XSS in the shell (and it keeps the token in localStorage) and no anti-clickjacking.
Recommendation: a strict CSP (`default-src 'self'`), `frame-ancestors 'none'`, `nosniff` on static files.

**F6 · P2 · Token/secrets.** The token is printed to stdout unconditionally and travels in query strings.
Evidence: `crates/server/src/lib.rs:599` `println!("token: {token}")`; `?token=` in
`slots.rs:569,953`, `ui/net.rs:95` (EventSource), `sidebar.rs:264` and `palette.rs:66` (export).
Impact: the token ends up in journald/CI logs/browser history — effectively a leak of a long-lived bearer.
Recommendation: print only on a TTY (or a 0600 file); for SSE/export/frame — short-lived signed URLs.

**F7 · P2 · Secrets on disk.** `<home>/cordis/host.json` with the internal token is written without permission
restrictions, and write errors are swallowed.
Evidence: `crates/server/src/plugin_web.rs:172-189` — `create_dir_all` + `std::fs::write` without
`mode(0o600)`; for comparison `credentials.json`/`models.yaml`/review-audit — 0600
(`crates/config/src/credentials.rs:194-196`, `models.rs:701-703`, `turn_runtime.rs:386-390`).
Impact: a local user reads the token and goes to `/v1/internal/session-snapshot`; on a write failure
the sidecar silently loses the bridge (empty projections without diagnostics).
Recommendation: file 0600, directory 0700, log errors.

**F8 · P2 · Auth.** Bearer and internal token comparison is not constant-time.
Evidence: `crates/server/src/auth.rs:138-141` (`==`), `:110` (`presented != expected`).
Impact: a theoretical timing attack; low for loopback, but the fix is cheap.
Recommendation: `subtle::ConstantTimeEq` on bytes.

**F9 · P2 · Auth/DoS.** `RateLimit` keeps a bucket for every token seen and does not evict them.
Evidence: `crates/server/src/auth.rs:37-60`, insertion `:49-53`, no eviction/capacity; with no
header the key is `"anonymous"` (`:76-79`), i.e. all anonymous requests share one bucket.
Impact: memory growth on unique headers (even before authorization) and self-blocking of anonymous requests with a 429.
Recommendation: store a hash with TTL, bound the map (LRU), for anonymous use a key by IP.

**F10 · P2 · Journal.** No inter-process lock: two writers (server + CLI/cron) can interleave into a
batch and duplicate `seq`.
Evidence: `crates/session-jsonl/src/lib.rs:193-230` — `O_APPEND` + `write_all`, `seq` is checked
only against in-memory `next_seq()`; there is no `.lock` for sessions anywhere.
Impact: mixed/corrupted events or refusal on the next open.
Recommendation: `<session>/journal.lock` (`try_lock`) per writer, a clear error for the second; a "two processes" test.

**F11 · P2 · Journal.** Reading a session modifies the file: `read_events` truncates the tail on every open.
Evidence: `crates/session-jsonl/src/lib.rs:594-607` — `set_len` + `sync_data` in the read path; a
`set_len` error is returned up, i.e. the session cannot be opened from a read-only medium/another uid.
Impact: a concurrent reader can cut off a writer's not-yet-flushed batch; a read-only archive cannot be read.
Recommendation: repair the tail only when opening for write; for a reader, truncate "in memory".

**F12 · P2 · Approvals/UI.** Waiting for a human has no timeout (unlike a question).
Evidence: `crates/server/src/turn_runtime.rs:239-257` — `answer.await` without `timeout`; `HttpPrompt::ask`
has a 300 s timeout (`:153`).
Impact: a closed tab/sleeping client leaves the turn hanging, `busy` remains true, new turns get 409.
Recommendation: a timeout (e.g. 10 min) ⇒ deny into the journal; a watchdog on `receiver_count()==0`.

**F13 · P2 · Turn events.** When an SSE subscriber lags, turn events are silently lost.
Evidence: `crates/server/src/turn_api.rs:1027-1034` on `Lagged` — `continue`; the session feed honestly
sends `resync` (`crates/server/src/sessions_api.rs:443-445`).
Impact: `tool_start`/`tool_end` do not make it into the transcript; the final text is fixed by `done`
(`crates/web/src/ui/events.rs:273-285`), tool cards are not: the UI diverges from the journal.
Recommendation: send `resync`/"re-read the session" on the turn feed too.

**F14 · P2 · Auto-review.** The `auto_review` gate is an LLM to which the tool input is passed verbatim.
Evidence: `crates/server/src/turn_runtime.rs:263-287` (system prompt "allow/deny"),
`:288-296` (`Input JSON` is inserted into the prompt — text controlled by the model/files); refusal on
timeout/parsing exists (`:297-330`).
Impact: indirect prompt injection can bias the reviewer toward `allow` for a destructive command;
there is no deterministic policy for `rm -rf`/force-push.
Recommendation: a deny-list of destructive classes outside the LLM; the LLM can only narrow (allow→ask).

**F15 · P2 · Sandbox.** Both backends allow reading the whole `/`; the guarantee is integrity only. Linux hard-pins
Landlock `ABI::V1`.
Evidence: `crates/sandbox/src/lib.rs:343` — `(allow file-read*)`;
`crates/cli/src/sandbox_exec/linux.rs:38` — `path_beneath_rules(["/"], read)`, `:27` — `ABI::V1`.
Impact: `read-only`/`workspace-write` do not prevent reading `~/.ssh`, `.env`, `credentials.json` from the shell;
on newer kernels V1 loses ABI v2/v3 classes. The claim "`truncate()` outside the workspace is not limited" is an
**assumption** (a Linux host is needed).
Recommendation: document the read-scope explicitly; `ABI::new_current()`; an escape test on `truncate`.

**F16 · P2 · Quality gate.** The `unwrap` audit is muted by a comment and does not cover other panics.
Evidence: `scripts/audit-unwraps.py:39` — a line with `unwrap-audit: allow` is not counted;
`:23,28-29` — a `test-file` marker in the first 3 lines excludes the file from production; the pattern counts only
`.unwrap/.expect/panic!/unreachable!` (`:22-24`), but not `assert!`, indexing, `unwrap_unchecked`.
Impact: "production=0" is true for the current tree, but is bypassed by one line without justification; panics
via indexing/`assert!` are invisible to the gate.
Recommendation: gate the number of `allow` (a list with reasons), forbid `test-file` outside `*tests*.rs`,
search for `assert!`/indexing in dangerous modules.

**F17 · P2 · Gates/tests.** "Live" integrations skip themselves, and CI does not distinguish skip from pass.
Evidence: `scripts/web-e2e.py:266-268` (no Chrome ⇒ exit 0), `scripts/plugin-smoke.py:1123-1128`
(no node/Chrome ⇒ exit 0), `crates/browser/src/lib.rs:694-696`, `crates/lsp/tests/real_server.rs:18-24`
(no `rust-analyzer` ⇒ skip), even the Seatbelt escape (`crates/sandbox/src/lib.rs:459,481,497`);
`.github/workflows/ci.yml` has no Chrome/`rust-analyzer` installation.
Impact: green CI does not prove that e2e/browser/LSP/escape actually ran; W5 is closed "by test count",
not by a guarantee of execution.
Recommendation: in CI `DSHR_REQUIRE_LIVE=1` (skip ⇒ fail) and explicit installation of `rust-analyzer`/Chrome.

**F18 · P2 · Documentation.** Drift and self-contradictions in key files.
Evidence: `docs/LIMITATIONS.md:44` "`registerFallback`/`registerUpgrade` are not supported in the sidecar"
versus `:55` "`registerFallback` is closed in C1.5, `registerUpgrade` — since C4.2" and `:52` "`registerUpgrade` …
remains explicitly unsupported"; also "no SSE/WebSocket/streaming on dshr's own API" while
`GET /v1/sessions/events` (`sessions_api.rs:398-446`) and `/v1/config/providers/events` are alive;
`LIMITATIONS.md:52,55` "`dsh-skills-manager` crashes and awaits triage" versus `docs/TECH-DEBT.md:85` "not
reproducible"; `LIMITATIONS.md:75` reference "0.2.2-rc.2", while README says `0.2.3-alpha.4`, PARITY says `0.2.2-rc.3`;
`README.md:18` "Sandbox works … and Windows" versus `README.md:28` and `SECURITY.md` (Windows fail-closed);
`README.md:20` "ADR-001…041" versus "ADR 001–051" in the same table (51 ADRs actually);
`README.md:31`/`docs/PARITY.md:169` "658 (+2 ignored)" versus 666 `#[test]`/`#[tokio::test]` in workspace crates
and 4 `#[ignore]`; `docs/TECH-DEBT.md:148` "440/440 commits" versus 492.
Impact: LIMITATIONS stops being a source of truth — a single file has opposite answers.
Recommendation: rewrite §2.4 of LIMITATIONS as "current state", sync versions/counters from
one source, verify the reference version matches across all docs.

**F19 · P2 · Desktop/recovery.** The profile name is inserted into inline JS without escaping, although the error and
plugin names are escaped.
Evidence: `crates/desktop/src/recovery.rs:94` — `onclick="…invoke('recovery_action',{action:'profile:{profile}'})"`;
`profile` is an arbitrary directory name from `crates/desktop/src/lifecycle.rs:182-195`; compare `escape_html`
for the error (`recovery.rs:118,153-159`) and the charset filter for plugins (`:102-106`).
Impact: a directory `profiles/x'); <js> //` yields JS execution in the Tauri webview with `__TAURI__.core.invoke`.
Needs local access to `<home>/profiles` — hence P2.
Recommendation: escape the name (JSON string/HTML escape), validate `list_profiles` via
`valid_profile_name`.

**F20 · P2 · Server/memory.** The runtime map per session is not evicted except when the session is deleted.
Evidence: `crates/server/src/lib.rs:141` (`runtimes: HashMap<String, Arc<Runtime>>`), `:243`
(`forget_runtime` only on delete), `Runtime::new` holds a `broadcast::channel(512)`
(`turn_runtime.rs:54-69`).
Impact: a long-lived server accumulates a `Runtime` (and channel buffers) for every session ever opened.
Recommendation: LRU/TTL on the runtime (evict when `busy=false` and no approvals).

## 4. Quick wins (up to a day each)

1. **Remove the bearer from `iframe src`** (F1): a capability on `/v1/plugins/{name}/host` + editing
   `slots.rs:569,953`; test "the plugin does not see the server token".
2. **Origin check in `plugin_upgrade_proxy`** (F3): call `plugin_route_origin_allowed` before `http_upgrade`.
3. **Path canonicalization in approval** (F2): `canonicalize`/refusal on a symlink component + two tests.
4. **Secrets in logs/on disk** (F6, F7): `println!` only on a TTY; `host.json` — 0600 + log the error.
5. **CI: skip ⇒ fail** (F17): `DSHR_REQUIRE_LIVE=1` for e2e/smoke and `rustup component add rust-analyzer`.
6. **RateLimit: TTL and size limit** (F9): 5–10 lines + test "many different Authorization values do not grow the map".

## 5. What remained unverified

- **Windows/Linux at runtime.** AppContainer and Landlock/seccomp were not run; the conclusion about `truncate()`
  under `ABI::V1` comes from Landlock's design, not reproduction.
- **Live DeepSeek OAuth** (a human clicks "Allow") — did not verify either from the docs or in the project itself.
- **Real docx/xlsx** and Linux/Windows escape cases — in the owner's Deferred list; I did not check.
- **The fleet of real plugins in asset mode.** How broad F1 is depends on how many halves have
  relative imports; the mechanism was checked, not the set (no network).
- **`dist` vs sources.** Did not build Wasm, did not recompute SRI hashes in `index.html`.
- **Perf budgets and formal models.** `crates/perf`, `formal/`, Anneal/Lean were not run — accepted on
  faith from the documents.
- **macOS Seatbelt.** The profile was read, `sandbox-exec` was not executed; "read-only reads the whole disk" comes from
  the profile text (`file-read*`).
- **W1 (bus factor).** This report is a one-time reading, not a second maintainer; risk W1 is not closed by it.
