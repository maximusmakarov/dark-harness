#!/usr/bin/env python3
"""R0 surface probe (evidence helper): which file-link surfaces exist in the
official React shell on current main?

Checks two surfaces the task named in addition to assistant markdown links:
- `@` file mentions in the composer (`ui-reference` is the package that
  registers the `@` trigger source in DSH 0.3.0-rc.4);
- file links inside a tool result (an assistant `tool-call` -> `tool-result`
  node in the transcript).

Evidence only; no product code.  Writes `surface-probe.json` next to this
script.  Usage:

    python3 docs/reports/2026-12-21-filelink-repro/surface_probe.py [--binary ...]
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import shutil
import tempfile
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TOKEN = "web-e2e-token"


def load_we():
    spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default=str(ROOT / "target" / "debug" / "dshr"))
    ap.add_argument("--out", default=str(HERE / "surface-probe.json"))
    ap.add_argument("--keep", action="store_true")
    args = ap.parse_args()
    we = load_we()
    smoke = we.load_smoke()
    chrome_bin = smoke.chrome_binary()
    binary = Path(args.binary).resolve()
    out = {"binary": str(binary), "head": None}
    work = Path(tempfile.mkdtemp(prefix="dshr-filelink-surface-"))
    home = work / "home"; home.mkdir()
    workspace = work / "workspace"; workspace.mkdir()
    (workspace / "notes.md").write_text("# Notes\n\nhello\n", encoding="utf-8")
    (workspace / "tool-target.md").write_text("# Tool target\n\nsee this\n", encoding="utf-8")
    calls = [
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "tool_use_start", "index": 0, "id": "call_surface", "name": "bash"},
            {"type": "tool_input_delta", "index": 0, "json": json.dumps({
                "command": "echo 'see [tool-link](tool-target.md) in output'"})},
            {"type": "done", "stop_reason": "tool_use"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "MARKER-TOOLDONE tool call finished [toolanswer](notes.md)"},
            {"type": "done", "stop_reason": "end_turn"},
        ],
        [
            {"type": "start", "model": "deepseek-flash"},
            {"type": "text_delta", "text": "MARKER-ATDONE plain reply"},
            {"type": "done", "stop_reason": "end_turn"},
        ],
    ]
    cassette = home / "cassette.json"
    cassette.write_text(json.dumps({"model": "deepseek-flash", "calls": calls}), encoding="utf-8")
    (home / "config.yaml").write_text(
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\nui:\n  language: en\n",
        encoding="utf-8",
    )
    server = chrome = None
    try:
        server, port = we.start_serve_with_retry(
            smoke, binary, home, workspace, cassette, extra_args=["--danger"])
        base = f"http://127.0.0.1:{port}"
        auth = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}
        req = urllib.request.Request(base + "/v1/sessions", headers=auth)
        with urllib.request.urlopen(req, timeout=30) as resp:
            data = json.load(resp)
        sessions = data.get("sessions") or []
        sid = sessions[0]["id"] if sessions else None
        out["session"] = sid

        chrome_port = smoke.free_port()
        profile = work / "chrome"; profile.mkdir()
        chrome = smoke.start_chrome_with_retry(chrome_bin, chrome_port, profile)
        dt = smoke.DevTools(smoke.page_target(chrome_port))
        dt.call("Page.enable")
        dt.call("Runtime.enable")
        dt.call("Emulation.setDeviceMetricsOverride",
                {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False})

        def js(expr: str):
            return we.evaluate(smoke, dt, expr)

        def wait(expr: str, label: str, timeout: float = 45.0):
            smoke.wait_until(lambda: js(expr), timeout=timeout, label=label)

        def key(k: str, code: str, vk: int, mods: int = 0):
            for typ in ("keyDown", "keyUp"):
                dt.call("Input.dispatchKeyEvent", {
                    "type": typ, "key": k, "code": code,
                    "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk, "modifiers": mods,
                })
            time.sleep(0.05)

        dt.call("Page.navigate", {"url": f"{base}/?token={TOKEN}"})
        wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
             "official shell ready", 90)
        js("document.getElementById('dshr-onboarding-later')?.click(); true")
        time.sleep(0.5)
        js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true")
        time.sleep(0.8)

        # 1) `@` trigger source: does typing `@` offer file candidates?
        js("(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()")
        wait("document.activeElement === document.querySelector('[data-composer-input]')", "composer focus", 20)
        dt.call("Input.insertText", {"text": "@"})
        time.sleep(1.2)
        out["at_mention"] = json.loads(js("""
        JSON.stringify({
          listboxes: document.querySelectorAll('[role=listbox]').length,
          options: [...document.querySelectorAll('[role=listbox] [role=option]')].map(e => (e.innerText || '').slice(0, 120)),
          popupText: (document.querySelector('[data-composer-overlay]')?.innerText || '').slice(0, 300),
          composerText: (document.querySelector('[data-composer-input]')?.innerText || '').slice(0, 60),
          loadedHasReference: !!(window.__DSHR_MODULES__ && window.__DSHR_MODULES__['@deepseek-ai/dsh-client-ui-reference']),
        })"""))
        # clear draft
        key("a", "KeyA", 65, 4)
        key("Backspace", "Backspace", 8)
        time.sleep(0.3)
        out["at_mention"]["draftAfterClear"] = js("(document.querySelector('[data-composer-input]')?.innerText || '').trim()")

        # 2) Tool call + tool result: send the prompt that consumes the first two calls.
        dt.call("Input.insertText", {"text": "run the tool probe"})
        time.sleep(0.3)
        key("Enter", "Enter", 13)
        wait("document.body.innerText.indexOf('MARKER-TOOLDONE') >= 0", "tool reply marker", 90)
        time.sleep(1.0)
        out["tool_result"] = json.loads(js("""
        JSON.stringify({
          bodyHasToolLinkText: document.body.innerText.indexOf('tool-link') >= 0,
          bodyHasBashText: document.body.innerText.indexOf('bash') >= 0,
          fileLinkButtons: [...document.querySelectorAll('button')].filter(b => String(b.className||'').indexOf('fileLink') >= 0).map(b => (b.innerText || '').trim()),
          toolNodes: [...document.querySelectorAll('[data-chat-flow-kind], [data-chat-node-kind], [data-node-kind]')].map(e => e.getAttribute('data-chat-flow-kind') || e.getAttribute('data-chat-node-kind') || e.getAttribute('data-node-kind')).filter(Boolean),
          flowKinds: [...document.querySelectorAll('[data-chat-flow-kind]')].map(e => e.getAttribute('data-chat-flow-kind')),
          toolText: (document.body.innerText.match(/.{0,60}tool-link.{0,60}/) || [''])[0],
          chatTextSample: (document.body.innerText || '').slice(-800),
        })"""))
        # Click the markdown file link that follows tool calls in the same turn.
        out["post_tool_link"] = json.loads(js("""
        JSON.stringify((() => {
          const b = [...document.querySelectorAll('button')].filter(
            (x) => String(x.className || '').indexOf('fileLink') >= 0
              && (x.innerText || '').trim() === 'toolanswer').pop();
          if (!b) return { found: false };
          b.scrollIntoView({ block: 'center' });
          const r = b.getBoundingClientRect();
          window.__ptTarget = b;
          return { found: true, x: r.x + r.width / 2, y: r.y + r.height / 2,
                   w: r.width, h: r.height, title: b.getAttribute('title'),
                   cls: String(b.className || '') };
        })())"""))
        if out["post_tool_link"].get("found"):
            for typ in ("mousePressed", "mouseReleased"):
                dt.call("Input.dispatchMouseEvent", {
                    "type": typ, "x": out["post_tool_link"]["x"], "y": out["post_tool_link"]["y"],
                    "button": "left", "clickCount": 1,
                })
            time.sleep(1.0)
            out["post_tool_link"]["after"] = json.loads(js("""
            JSON.stringify({
              sidebarPresent: !!document.querySelector('[data-sidebar-right]'),
              activeText: (document.querySelector('[data-tab-id][aria-selected=true]')?.innerText || '').trim().slice(0, 80),
              renderer: document.querySelector('[data-document-preview-root]')?.getAttribute('data-document-renderer') || null,
              errorCode: document.querySelector('[data-document-error]')?.getAttribute('data-error-code') || null,
            })"""))
        out["tool_node_detail"] = json.loads(js("""
        JSON.stringify((() => {
          const n = document.querySelector('[data-chat-flow-kind=tool-call]');
          if (!n) return null;
          return { outer: n.outerHTML.slice(0, 800), text: (n.innerText || '').slice(0, 300),
                   buttons: [...n.querySelectorAll('button')].map(b => (b.innerText || '').slice(0, 60)),
                   hidden: n.hidden === true, display: getComputedStyle(n).display,
                   rect: (() => { const r = n.getBoundingClientRect(); return {w:r.width,h:r.height,top:r.top}; })() };
        })())"""))
        js("(() => { const b = document.querySelector('[data-chat-flow-kind=tool-call] button'); if (b) b.click(); return !!b; })()")
        time.sleep(0.6)
        out["tool_result_after_click"] = json.loads(js("""
        JSON.stringify({
          bodyHasToolLinkText: document.body.innerText.indexOf('tool-link') >= 0,
          bodyHasBashText: document.body.innerText.indexOf('bash') >= 0,
          toolText: (document.body.innerText.match(/.{0,80}tool-link.{0,80}/) || [''])[0],
          toolNodeText: (document.querySelector('[data-chat-flow-kind=tool-call]')?.innerText || '').slice(0, 400),
        })"""))
        json.dump(out, open(args.out, "w"), ensure_ascii=False, indent=1)
        print(json.dumps(out, ensure_ascii=False, indent=1)[:2500])
        return 0
    finally:
        if not args.keep:
            try:
                if chrome is not None and chrome.poll() is None:
                    chrome.kill()
                if server is not None and server.poll() is None:
                    server.terminate()
                    try:
                        server.wait(timeout=5)
                    except Exception:
                        server.kill()
                shutil.rmtree(work, ignore_errors=True)
            except Exception:
                pass


if __name__ == "__main__":
    raise SystemExit(main())
