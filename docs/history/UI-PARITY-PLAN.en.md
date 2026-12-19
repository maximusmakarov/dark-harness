[Русский](UI-PARITY-PLAN.md) | English

# UI parity with DeepSeek Harness: option A (Leptos, without a React rewrite)

**Status:** ✅ completed within option A. Phases 0–6 are closed; usage statistics
and the context meter are excluded due to missing data in the API, view-split is partially
moved to `ui/*` and recorded in TECH-DEBT. Functional gaps that were not part of
visual parity are tracked separately — [POST-PARITY](POST-PARITY.en.md) (queue/plan
docks closed in round 192, Settings Account/General — round 193, Agent
presets — round 194, plugin versions/updates — round 195, auto review —
round 196, PDF/text attachments — round 197, Enter-to-send — round
198, desktop updater — round 199).
**Goal:** bring the `dshr` web UI to the visual and behavioural look of
DeepSeek Harness (DSH), keeping the Leptos shell and the current `dshr` API.

This is **not** C-full and not a port of the React client. Below is a plan for a gradual port of
design tokens, shell markup and screens into the existing Leptos shell.

Current snapshot: [matrix](../UI-PARITY-MATRIX.en.md), official `--dsw-*` tokens in
[tokens.css](../../crates/web/tokens.css), AppFrame grid in
[layout.css](../../crates/web/layout.css), baseline screenshot
[dshr-shell-1440-dark.png](../screenshots/ui/dshr-shell-1440-dark.png).

### Progress

| Phase | Status |
|---|---|
| 0. Reference/matrix | 🟡 [matrix](../UI-PARITY-MATRIX.en.md) ✅; DSH reference screenshots are taken manually (a DSH token/window is needed) |
| 1. Tokens/themes/icons | ✅ `tokens.css`, `data-ds-dark-theme`, `ui/icons`, `ui/markdown`, `ui/chat` (data/diff), `ui/layout`; view components are still in `main.rs` — tech debt |
| 2. AppFrame/sidebar/header | ✅ grid 280/56, sidebar, header, collapse, mobile drawer, width drag, date grouping, icons |
| 3. Chat/markdown | ✅ markdown, tool diff, reasoning, auto-follow, hero, turn jump; usage statistics excluded (no usage in the API) |
| 4. Composer/tools/approval | ✅ composer card, Enter/Shift+Enter, model picker, approval/question; context meter excluded (no token usage in the API) |
| 5. Settings | ✅ overlay/nav/cards + Connection/Appearance/Models/Web search/Plugins in the new shell |
| 6. Polishing | ✅ visual-review screenshots, final gates, `dist`; no pixel-gate is introduced (dynamic IDs) |

## 1. Scope

### In scope

- official design tokens: colors, typography, spacing, radii, shadows,
  focus/scrollbar, light/dark;
- shell: layout, sidebar, header, chat, composer, status bar;
- chat: messages, streaming, reasoning, tool cards, diff, approvals,
  questions, errors, usage/stats;
- settings shell and main sections (Connection, Appearance/General, Models,
  Web search, Plugins), where `dshr` has a backend;
- responsive, keyboard shortcuts, a11y, motion;
- visual and e2e checks, screenshots, `dist`.

### Out of scope

- rewriting the UI in React (ADR-040 tier D / C-full);
- the full React context, SlotMap semantics and the 70 DSH client packages;
- copying DSH branding/logos/brand assets
  ([CONTRIBUTING](../../CONTRIBUTING.en.md), rule 5);
- new backend capabilities (attachments, account UI, agent-loop settings
  and the like) if they are not in the `dshr` API;
- pixel-perfect where the backend data model differs; the criterion is
  visual and behavioural matching, not byte-for-byte CSS.

### Deliberate difference

`dshr` remains a Leptos application. The official DSH client is React/Electron.
We port **semantics and visual tokens**, not React components and not
hashed CSS modules.

## 2. Reference and current point

Reference: installed DSH 0.2.2-rc.2 and the reference upstream sources
(`deepseek-harness`, pin `39163dd` for parity and `da0d984` for perf). In the
installed application, the sources of the client packages are available, in particular:

- `@deepseek-ai/dsh-client-ui-theme` — `design-platform.css`, `base.css`,
  `focus.css`, `scrollbar.css`, `onboarding.css`, `shiki.css`;
- `@deepseek-ai/dsh-client-ui-layout` — `AppFrame`;
- `@deepseek-ai/dsh-client-ui-sidebar` — `SidebarRoot`, header controls;
- `@deepseek-ai/dsh-client-ui-chat` — `ChatView`, `MessageItem`,
  `AssistantMarkdown`, `ReasoningRow`, `TurnProcessNodeView`, `StatsPills`,
  `TurnNavigator`, `TurnUsagePanel`;
- `@deepseek-ai/dsh-client-ui-conversation` — `ConversationRoot`,
  `ConversationHeader`, `InputBar`, `ContextMeter`, `QueueDock`, composer
  editor;
- `@deepseek-ai/dsh-client-ui-settings-shell` and `settings-*` — settings cards
  and rows;
- `@deepseek-ai/dsh-client-ui-primitives` — already ported to
  [primitives.js](../../crates/server/assets/runtime/primitives.js).

Current state of `dshr`:

- [style.css](../../crates/web/style.css) — a minimal hand-made theme
  (13 KB), not official tokens;
- [main.rs](../../crates/web/src/main.rs) — Leptos shell: `header`, `aside`,
  `#chat`, `textarea`-composer, `dialog`-settings; without the official layout;
- [models.rs](../../crates/web/src/models/mod.rs) — the Models section is already close to
  the official one, but lives inside a simple dialog;
- official primitives/icons and markdown are already available in the runtime for plugin frames,
  but the shell does not use them;
- desktop Settings already uses the official CSS classes (see
  [DESKTOP.md](../DESKTOP.en.md)), the web-shell does not.

## 3. Implementation principles

1. **One token layer.** All colors/sizes/radii/shadows are CSS variables
   `--dshr-*` (mapped to `--dsw-alias-*`), not literals per component.
2. **Semantic classes.** Do not copy DSH's hashed CSS-modules;
   transfer the structure and rules into readable classes (`app-shell`,
   `sidebar`, `chat-message`, `composer`…).
3. **Preserve contracts.** Do not break `data-region`, `data-provider`, `SlotRegion`
   slots, `data-turn`, e2e selectors and Cordis frames.
4. **Incrementally.** Each stage ends with green tests and a rebuilt
   `dist`; the shell is not rewritten in a single PR.
5. **No branding.** The logo/name is the current `dshr`; official fonts and
   assets — only if the license allows, otherwise a system stack.
6. **No new heavy dependencies.** CSS and ported primitives; no
   npm packages in the web crate.

## 4. Stages

Estimates are ideal developer-days for one developer; review buffer is not included.

### Stage 0. Reference and parity map (1–2 d)

- Record the DSH/upstream version and the screens in scope.
- Take reference screenshots at 1440×900 and 1280×800, light/dark: empty screen,
  active chat, streaming, reasoning, tool card, diff, approval, question,
  settings (each section), sidebar collapsed.
- Build the table "screen → DSH component → current Leptos component →
  difference".
- Resolve the legal question about CSS/fonts/icons; branding is out of scope.

**Gate:** screenshots and the table in `docs/`; the screen list is agreed.

### Stage 1. Tokens, typography, themes (2–3 d)

- Replace `crates/web/style.css` with layers: tokens → reset → typography →
  layout primitives → components.
- Move `design-platform.css`/`base.css`/`focus.css`/`scrollbar.css`
  into semantic rules; light/dark themes via `data-theme`.
- Connect a system font (or the official one if the license allows).
- Check `prefers-reduced-motion`, focus-visible, scrollbar.

**Gate:** tokens in one place, light/dark screenshots, web tests green.

### Stage 2. Shell: layout, sidebar, header, status (3–5 d)

- `AppFrame`-layout: sidebar + main + composer dock + status.
- Sidebar: logo/title, sessions with grouping and active state,
  footer; keep `sidebar.top`, `sidebar.session.action`, `sidebar.footer`.
- Header: title/status, model, actions; move "API token" from the header to
  Connection settings (or keep dev mode, but style it).
- Empty state/hero.
- Responsive: sidebar collapse, narrow windows.

**Gate:** e2e (`web-e2e`) passes; shell screenshots; slots in place.

### Stage 3. Chat: transcript and streaming (5–7 d)

- `ChatView`: grouping by turn, user/assistant, streaming cursor,
  autoscroll and a "down" button.
- `AssistantMarkdown`: upstream markdown (or `markdown.js`) with code blocks,
  copy, math, footnotes, shiki.
- `ReasoningRow`, `TurnProcessNodeView`, `StatsPills`, `TurnUsagePanel`,
  `TurnNavigator`.
- States: running/empty/error/cancelled/compaction.
- Keep `data-turn` and `conversation.chat.node` slots.

**Gate:** chat/stream e2e; message screenshots; markdown fixtures.

### Stage 4. Tools, approvals, composer (4–6 d)

- Tool cards: bash/read/write/edit/apply_patch/glob/grep, diff preview,
  collapsed/expanded, exit/status.
- Approval card + question card: official modal/row, focus, keyboard.
- Composer: official InputBar (textarea/contenteditable), Enter/Shift+Enter,
  Stop, queue dock, context meter, slash commands, model picker.
- Keep `composer.actions`/`composer.chain`.

**Gate:** approval/diff/tool e2e; keyboard scenarios; a11y focus.

### Stage 5. Settings shell (3–5 d)

- Official settings dialog/panel: navigation, cards, rows, fields,
  toggles.
- Sections: Connection, Appearance/General, Models (move into the new shell),
  Web search, Plugins; only those actually supported by the backend.
- Keep `settings.models.*` slots and the current revision-fence form behavior.

**Gate:** all settings-e2e; screenshots of each section; Models does not regress.

### Stage 6. Polishing and acceptance (3–5 d)

- Motion/transitions, skeleton/loading, empty/error states.
- Keyboard shortcuts, focus trap, ARIA, contrast.
- Visual regression: extend `scripts/web-e2e.py` with screenshots
  (`Page.captureScreenshot`) and checks of key DOM boxes.
- Rebuild `dist`, update `docs/screenshots`, `DESKTOP.md`/`PARITY.md`.
- Full gates: web tests, e2e, `scripts/check.sh quick`, manual smoke.

**Gate:** screenshots match the reference within the agreed tolerance; all tests
and gates are green; `dist` is updated.

## 5. Estimate

| Stage | Days |
|---|---:|
| 0. Reference and map | 1–2 |
| 1. Tokens and themes | 2–3 |
| 2. Shell | 3–5 |
| 3. Chat | 5–7 |
| 4. Tools/composer | 4–6 |
| 5. Settings | 3–5 |
| 6. Polishing/acceptance | 3–5 |
| **Total** | **21–33** |

Without stages 0 and 6, "visual shell only" is about 2–3 weeks; the full
scope — 4–6 weeks. This is an estimate, not a commitment; after stage 0 it is refined.

## 6. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Official CSS is tied to React markup/hashes | transfer semantics into our own classes; compare with screenshots, do not copy modules |
| Shell refactoring breaks Cordis slots and e2e | do not change `data-region`/selectors; e2e after each stage |
| Composer: caret/focus/IME in Leptos | a separate spike of contenteditable vs textarea; keyboard tests |
| Large scope of 70 packages | scope only shell + chat + settings; do not touch plugin screens |
| License/branding | do not copy brand assets; legal check of CSS/fonts at stage 0 |
| Performance | CSS/JS budget, no heavy fonts, markdown lazily |
| "Infinite parity" | a fixed list of screens and a visual diff tolerance |

## 7. Checks

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --manifest-path crates/web/Cargo.toml`
- `python3 scripts/web-e2e.py` (with the new screenshot checks)
- `CARGO_INCREMENTAL=0 cargo check --manifest-path crates/web/Cargo.toml --target wasm32-unknown-unknown`
- `trunk build --release` → `crates/web/dist`
- `scripts/check.sh quick`
- manual smoke: `dshr serve` + main screens in Chrome, light/dark, narrow window.

## 8. First slice (can be done right away)

1. Take DSH reference screenshots and record the version.
2. Split `style.css` into `tokens.css` + `base.css` + `components.css`
   (Trunk supports multiple `rel=css`).
3. Move `design-platform.css`/`base.css`/`focus.css` into semantic
   variables and connect light/dark.
4. Re-layout `header`/`aside`/`main`/`form` into `AppFrame`-layout without changing
   the API and slots.
5. Run e2e and take "before/after" screenshots; record the visual
   baseline.

After that, the actual cost of stages 3–5 will become visible, and the plan can be refined.

## 13. Result and boundaries

Closed:

- Phase 0: [matrix](../UI-PARITY-MATRIX.en.md), DSH reference `0.2.2-rc.5`, manual
  screenshot checklist, dshr baselines.
- Phase 1: official `--dsw-*` tokens, light/dark, `ui/icons`,
  `ui/markdown`, `ui/chat` (projection/diff), `ui/layout`.
- Phase 2: AppFrame grid 280/56, sidebar, header, collapse, mobile drawer,
  width drag 264–420, date grouping of sessions, icons.
- Phase 3: markdown rendering, tool diff, reasoning, auto-follow, empty hero,
  turn jump; usage panel excluded (no usage in `SessionResponse`).
- Phase 4: composer card, Enter/Shift+Enter, model picker, approval/question;
  context meter/queue excluded (no token usage in the API).
- Phase 5: settings overlay/nav/cards, Connection/Appearance/Models/Web search/
  Plugins.
- Phase 6: visual-review screenshots, baselines, `dist`, final gates.

Deliberate limitations:

- the full React shell/C-full was not done — this is option A;
- view components (`ChatNodeRow`, composer, settings, plugin panels) are still in
  `main.rs`; extraction into `ui/*` is TECH-DEBT P3;
- a pixel diff with DSH is not a gate: dynamic IDs/time; comparison is manual by
  baseline screenshots;
- the `dshr` API was not changed, so stats/context meter are unavailable.
