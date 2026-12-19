[Русский](UI-PARITY-MATRIX.md) | English

# UI parity with DSH: screen and component matrix

**Stage:** 0 of the [UI-PARITY-PLAN](history/UI-PARITY-PLAN.en.md) plan.
**Visual reference:** installed DeepSeek Harness `0.2.2-rc.5`
(client UI packages are MIT licensed).
**Important:** the upstream parity pin in the repository (`39163dd`) may differ from the installed `rc.5`; for appearance we use the installed UI, for semantics — the reference sources.

## 1. Base geometry and tokens

| Parameter | DSH value | Where |
|---|---|---|
| Sidebar default / min / max | 280 / 264 / 420 px | `dsh-client-ui-layout/src/client/columns.ts` |
| Sidebar collapsed | 56 px | same file |
| Sidebar auto-collapse | < 1024 px | same file |
| Sidebar drawer | < 768 px | same file |
| Center min | 400 px | same file |
| Chat content width | `min(100% − 32px, 920px)` | `ConversationRoot.module.css` |
| Composer max width | `chat + 32px` | same file |
| Composer side clearance | 16 px (8 px narrow) | same file |
| Radius scale | 4 / 8 / 12 / 16 / 20 / 28 px | `dsh-client-ui-theme/src/styles/base.css` |
| Dark theme hook | `body[data-ds-dark-theme]` | `design-platform.css` |
| Fonts | system sans + code stack; Montserrat brand only | `base.css` / `brand-font.css` |

Tokens: official `--dsw-static-*` and `--dsw-alias-*`; the shell uses them
directly, the transitional `--dshr-*` layer is only for legacy classes.

## 2. Screen matrix

| Area | DSH reference | Current dshr | Main gap | Stage |
|---|---|---|---|---|
| App frame | `dsh-client-ui-layout/AppFrame` (grid sidebar/center/rightbar, drag handles) | `header` + `main` + `aside#sessions` + `section#chat` | no grid tracks, rightbar, drag/collapse | 2 |
| Sidebar | `dsh-client-ui-sidebar/SidebarRoot` (brand, new session, sessions, footer) | `aside#sessions` with a list of buttons | no brand, grouping, active state, collapse | 2 |
| Header | `conversation/ConversationHeader` (title/actions) | global `header` with token/connect/theme | wrong structure; controls are in the wrong place | 2 |
| Status bar | `ConversationHeader`/footer status | `#status` in header | no dedicated status | 2 |
| Empty hero | `conversation/skeleton/EmptyHero` | empty `#messages` + composer | no hero | 3 |
| Chat scroller | `chat/ChatView` (`scroll`, column 920, auto-follow) | `#messages` | no auto-follow, column width, turn nav | 3 |
| User message | `chat/MessageItem` + `conversation/UserText` | `.chat-node.message.user > .bubble` | plain text, no actions/layout | 3 |
| Assistant markdown | `chat/AssistantMarkdown` | `.assistant-text` (plain) | no markdown/code/math | 3 |
| Reasoning | `chat/ReasoningRow` | `.reasoning` details | styles/behavior are close, official look needed | 3 |
| Tool process | `chat/TurnProcessNodeView`, `ui-tool` | `.tool-card` with summary/result | no official card/diff/statuses | 3 |
| Stats/usage | `chat/StatsPills`, `TurnUsagePanel`, `TurnNavigator` | none | no components | 3 |
| Turn tail | `chat/TurnTailNodeView` | `.turn-tail` + slots | close, needs styling | 3 |
| Composer | `conversation/InputBar`, `ContextMeter`, editor | `textarea` + row of buttons | no card, toolbar, model picker, auto-resize | 4 |
| Queue dock | `conversation/QueueDock` (`conversation.input.dock`) | `.queue-dock` above the composer (round 192) | no reorder/edit of the queue; the queue is local, not durable | 7 |
| Plan dock | `conversation/TodoPanel` (`conversation.input.dock`) | `.todo-dock` based on the latest `todo` call (round 192) | no separate plan-mode preview | 7 |
| Approval | `ui-approval` | modal/row in the current shell | style/focus/keyboard | 4 |
| Question | `ui-user-questions` | current question UI | style/focus | 4 |
| Settings shell | `ui-settings`/`settings-shell` | `dialog.settings-dialog` | no official overlay/nav/cards | 5 |
| Account | `settings-account` (cloud balance/sign-in) | Account section with local identity: home/workspace/profile/version/license/permission (round 193) | dshr has no cloud account — documented difference, not debt | 7 |
| General | `settings-general` (`ui-theme`) | theme + `ui.language` + credential-onboarding (193) + `ui.enter_to_send` (198) | desktop channel will arrive with the updater (P0.1) | 7 |
| Agent presets | `ui-agent-preset/AgentPresetSection` (rosters, default, composition) | cards for four roles + `ui.default_preset` (round 194) | no user presets or prompt editor | 7 |
| Connection | `settings-general`/`settings-account` | status text | no server/token/status form | 5 |
| Appearance | `ui-theme` | theme moved to General (round 193) | — | 7 |
| Models | `ui-settings-models` | [models.rs](../crates/web/src/models/mod.rs) | functionally close, needs a new shell | 5 |
| Web search | `ui-settings-web-search` | simple form | styling | 5 |
| Plugins | `ui-plugin-manager`/`ui-plugin-market` | Installed: version from manifest, on-demand update check via npm info, Update via `plugin npm update` (round 195) | no marketplace update catalog or auto-check | 7 |
| Onboarding | `ui-settings-account`/welcome | [onboarding.rs](../crates/web/src/onboarding.rs) | styling for the shell | 5 |
| Theme | `ui-theme` | `data-theme` + localStorage | migrate to `data-ds-dark-theme` + compatibility | 1 |
| Icons | `ui-primitives` (204 `Icon*`) | text/emoji | need a Leptos `Icon` with SVG paths | 1 |
| Markdown | upstream `MarkdownText` in plugin frames | plain text in the shell | need Rust rendering in the shell | 3 |
| Plugin slots | `slot-region`/`slot-frame` | already exists | preserve DOM contracts | all |

## 3. Reference screenshots (manual checklist)

Take them in the installed DSH (or in its `dsh web` with a valid token) at
1440×900 and 1280×800, light/dark:

- [ ] empty screen / hero, sidebar expanded;
- [ ] sidebar collapsed (rail 56 px);
- [ ] active chat with user + assistant + tool card;
- [ ] streaming assistant (cursor/status);
- [ ] reasoning row open/closed;
- [ ] tool card collapsed/expanded + diff;
- [ ] approval dialog;
- [ ] question card;
- [ ] turn usage/stats;
- [ ] settings: Connection / Appearance / Models / Web search / Plugins;
- [ ] onboarding welcome + credential;
- [ ] narrow window 900 px and 700 px (auto-collapse/drawer).

Screenshots go into `docs/screenshots/ui/` (not into `dist`). CI does not
compare them pixel-by-pixel with DSH; for dshr, own baseline screenshots are
recorded after each stage, and geometry/tokens are checked in web-e2e.

## 4. Contracts that must not be broken

- `data-region` on every `SlotRegion` (plugins and e2e).
- `data-provider` on Models rows/editors.
- `data-turn`, `data-chat-flow-key`, `data-renderer-state/token`.
- `.models-row`, `.models-editor-card`, `.models-*`, `.onboarding-modal`,
  `.settings-nav`, `.tool-card`, `.message`.
- `SlotRegion` for `settings.models.provider-card` keyed by route.
- The order of `shell.leading`/`sidebar.*`/`conversation.header`/`chat.*`/`composer.*`/`settings.*`.
- `dshr` API: unchanged.

## 5. Sources in the installed DSH

Paths inside `app.asar` (for reading, not for copying branding):

- `dsh/node_modules/@deepseek-ai/dsh-client-ui-theme/src/styles/*.css`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-layout/src/client/AppFrame.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-sidebar/src/client/SidebarRoot.*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-chat/src/client/chat/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-conversation/src/client/skeleton/*`
- `dsh/node_modules/@deepseek-ai/dsh-client-ui-settings-*`

The official client's CSS modules are not copied as-is: they are tied to
React markup and hashed classes. We port tokens and semantics.
