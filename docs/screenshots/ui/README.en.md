[Русский](README.md) | English

# UI screenshot baselines

`dshr-shell-1440-dark.png` — baseline after Phase 1/2 (DSH tokens, AppFrame grid, sidebar, icons). Captured at 1440×900 with an empty session, dark theme.

`dshr-shell-1440-light.png` — the same shell in the light theme.

`dshr-chat-1440-dark.png` — Phase 3 start: markdown response (heading, bold, inline code, list), composer card, turn meta in the header.

`dshr-settings-1440-dark.png` — DSH-style settings shell: 800×800, 188px rail, section icons, header-close.

`dshr-settings-builtin-plugins-1440-dark.png` — Built-in plugins section with toggles for installed plugins.

`dshr-settings-models-1440-dark.png` — Models inside the new overlay.

`dshr-plugins-1440-dark.png` — DSH-style Plugins page: Discover/Installed/Built-in tabs, cards, search, and switches.

Reference DSH screenshots are captured manually per the checklist [UI-PARITY-MATRIX](../../UI-PARITY-MATRIX.en.md) and placed alongside with the `dsh-` prefix. In CI they are not compared pixel-by-pixel with dshr; after each stage a new dshr baseline is recorded and geometry/tokens are checked in `scripts/web-e2e.py`.

`dshr-slash-modes-1440-dark.png` — slash menu of Plan/Coding/Question/Orchestration modes with roles, permissions, and the active chip in the composer.

`dshr-access-levels-1440-dark.png` — access dropdown: Read only, Workspace write, Full access (disabled without --danger), Auto review EXP.

`dshr-desktop-1280-dark.png` — Tauri desktop on macOS: the same shell, mode/access chips, and DSH settings; window 1280×860.

`dshr-full-access-confirm-1440-dark.png` — risk gate before enabling Full access: warning, mandatory checkbox, and disabled confirm.

`official-shell-1280-dark.png` — C-full official shell (`/conversation-probe?demo=shell`): official `ui-layout`/`ui-sidebar`/`ui-conversation`/`ui-chat` — brand, New Session, header, and composer; data — in-memory demo session (round 421).
