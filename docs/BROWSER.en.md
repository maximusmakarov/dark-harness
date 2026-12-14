[Русский](BROWSER.md) | English

# Browser / CUA

Headless Chrome via `chromiumoxide`.

## Requirement

Chrome/Chromium must be installed. Lookup: `$CHROME`, `$CHROME_PATH`, then the standard macOS/Linux paths (`/Applications/Google Chrome.app/...`, `/usr/bin/google-chrome`, `/usr/bin/chromium`).

## Tools

| Tool | Arguments | Action |
|---|---|---|
| `browser_open` | `url` | navigate to http(s)/data/about |
| `browser_screenshot` | `path?` | PNG of the current page |
| `browser_click` | `selector` | click a CSS selector |
| `browser_type` | `selector`, `text` | click and type text |
| `browser_eval` | `script` | execute JS, return JSON |
| `browser_close` | — | close the browser |

Default screenshots: `.dshr/screenshots/screenshot-<uuid>.png`; the path is returned in `files`.

## Behaviour

- The browser starts lazily on the first call and lives until `browser_close`/process exit.
- Launch: `--headless=new --no-sandbox --disable-gpu --disable-dev-shm-usage`; Chrome sandbox is disabled (needed for CI/root).
- Selectors are CSS; click/type go through the DOM, without a coordinate grid.
- Chrome errors are returned as tool errors; there is no automatic restart.

## Security

- `browser_eval` executes arbitrary JS, `browser_open` accesses the network (including localhost) — the tools require approval.
- There is no SSRF filter: CUA by definition works with arbitrary URLs.
- Screenshots and pages may contain secrets; do not publish them without checking.
