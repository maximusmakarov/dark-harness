[Русский](031-browser-cua.md) | English

# 031. Browser/CUA: headless Chrome

- **Status:** Accepted
- **Date:** 2026-11-13

## Context

Navigation, screenshots and actions on pages are needed. Playwright requires Node; writing CDP from scratch is a large amount of work. Chrome is already present on the target machines.

## Decision

1. **`chromiumoxide`** drives headless Chrome over CDP; the browser starts lazily and lives until it is closed.
2. **Tools:** `browser_open`, `browser_screenshot`, `browser_click`, `browser_type`, `browser_eval`, `browser_close`.
3. **Launch:** `--headless=new --no-sandbox --disable-gpu --disable-dev-shm-usage`; the Chrome path comes from `CHROME`/`CHROME_PATH` or standard locations.
4. **Screenshots:** PNG in `.dshr/screenshots` or the specified path; ToolOutcome.files.
5. **Limits:** no coordinate clicks, drag&drop, tabs, file upload or auto-restart; SSRF is not filtered.

## Consequences

- CUA works without Node and without a separate server.
- The Chrome sandbox is disabled for CI/root; the page is untrusted, but the browser process is not.
- Tools require approval; `browser_eval` is arbitrary JS.

## Alternatives

- Playwright — rejected: Node dependency.
- A custom CDP client — deferred: chromiumoxide already covers the protocol.
- WebDriver — rejected: an extra driver.
