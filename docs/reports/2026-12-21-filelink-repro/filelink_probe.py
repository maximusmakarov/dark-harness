#!/usr/bin/env python3
"""R0 repro: single click on an assistant markdown file link in the official
React shell (`/`) must open the referenced file in the right sidebar.

Evidence script only: drives the real `dshr serve` + the official `/` React
shell through headless Chrome/CDP, with a deterministic cassette model reply.
No product code is changed.  Usage:

    python3 docs/reports/2026-12-21-filelink-repro/filelink_probe.py \
        [--binary target/debug/dshr] [--out filelink-probe.json] [--screens]

Writes the JSON evidence next to this script (or at --out) and screenshots
into `screens/` when `--screens` is passed.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.util
import json
import shutil
import subprocess
import tempfile
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TOKEN = "web-e2e-token"  # scripts/web-e2e.py start_serve() passes this token
PROMPT = "probe the file links"


def load_we():
    spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module


def build_fixture(work: Path) -> dict:
    sub = work / "sub"
    sub.mkdir(parents=True, exist_ok=True)
    (work / "notes.md").write_text("# Notes\n\nhello **world**\n", encoding="utf-8")
    (sub / "deep.md").write_text("# Deep\n\nline one\nline two\n", encoding="utf-8")
    (sub / "dir with space.md").write_text("# Space\n\nspace name works\n", encoding="utf-8")
    (sub / "hash#q?.md").write_text("# HashQuestion\n\nhash and question mark\n", encoding="utf-8")
    (sub / "файл.md").write_text("# Кириллица\n\nпривет\n", encoding="utf-8")
    lines = "\n".join(f"line {i}" for i in range(1, 41)) + "\n"
    (sub / "lines.txt").write_text(lines, encoding="utf-8")
    return {
        "relative": "notes.md",
        "nested": "sub/deep.md",
        "absolute": str(sub / "deep.md"),
        "space_encoded": "sub/dir%20with%20space.md",
        "space_angle": "sub/dir with space.md",
        "hash_q": "sub/hash%23q%3F.md",
        "cyrillic": "sub/файл.md",
        "line_colon": "sub/lines.txt:3",
        "line_hash": "sub/lines.txt#L5",
    }


def reply(marker: str, links: list[tuple[str, str]]) -> list[dict]:
    parts = [f"MARKER-{marker}"]
    for label, target in links:
        parts.append(f"[{label}]({target})")
    text = " ".join(parts) + " — done."
    return [
        {"type": "start", "model": "deepseek-flash"},
        {"type": "text_delta", "text": text},
        {"type": "done", "stop_reason": "end_turn"},
    ]


def build_cassette(paths: dict) -> dict:
    calls = []
    calls.append(reply("REL", [("notes", "notes.md")]))
    calls.append(reply("ABS", [("absdeep", paths["absolute"])]))
    calls.append(reply("SPACE", [("spenc", "sub/dir%20with%20space.md")]))
    calls.append(reply("HASH", [("hq", "sub/hash%23q%3F.md")]))
    calls.append(reply("CYR", [("файл", "sub/файл.md")]))
    calls.append(reply("LINE", [("colon3", "sub/lines.txt:3"), ("hash5", "sub/lines.txt#L5")]))
    calls.append(reply("CLOSE", [("closenotes", "notes.md")]))
    calls.append(reply("REL2", [("notes2", "notes.md")]))
    return {"model": "deepseek-flash", "calls": calls}


INSTRUMENT_JS = r"""
(() => {
  if (!window.__flRepro) window.__flRepro = { errors: [], consoleErrors: [], calls: [], clicks: [], fetches: [] };
  if (!window.__flReproListeners) {
    window.__flReproListeners = true;
    window.addEventListener('error', (e) => {
      window.__flRepro.errors.push('error: ' + String((e.error && e.error.stack) || e.message));
    });
    window.addEventListener('unhandledrejection', (e) => {
      window.__flRepro.errors.push('rejection: ' + String((e.reason && e.reason.stack) || e.reason));
    });
    if (typeof window.fetch === 'function' && !window.__flReproFetchWrapped) {
      window.__flReproFetchWrapped = true;
      const origFetch = window.fetch.bind(window);
      window.fetch = function (input, init) {
        try {
          const u = String((input && input.url) || input);
          if (u.indexOf('/v1/workspace/file') >= 0 || u.indexOf('/v1/fs/') >= 0) {
            window.__flRepro.fetches.push(u.slice(0, 240));
          }
        } catch (ignored) {}
        return origFetch(input, init);
      };
    }
    const origError = console.error.bind(console);
    console.error = function () {
      try {
        window.__flRepro.consoleErrors.push(
          Array.from(arguments).map((x) => String((x && x.stack) || x)).join(' ').slice(0, 600));
      } catch (ignored) {}
      return origError.apply(console, arguments);
    };
    document.addEventListener('click', (e) => {
      const t = e.target;
      const button = t && t.closest ? t.closest('button') : null;
      window.__flRepro.clicks.push({
        phase: 'capture',
        tag: (t && t.tagName) || null,
        buttonText: button ? (button.innerText || '').slice(0, 80) : null,
        defaultPrevented: e.defaultPrevented,
      });
    }, true);
    document.addEventListener('click', (e) => {
      const rec = window.__flRepro.clicks[window.__flRepro.clicks.length - 1];
      if (rec && rec.phase === 'capture') rec.defaultPreventedAfter = e.defaultPrevented;
    }, false);
  }
  const ctx = window.__nextShellContext;
  const svc = ctx && ctx.get ? ctx.get('sidebarRight') : null;
  if (svc && typeof svc.openResource === 'function' && !svc.__flReproWrapped) {
    const original = svc.openResource;
    svc.openResource = function (address, options) {
      const rec = { address, options: options || null };
      window.__flRepro.calls.push(rec);
      try {
        const result = original.call(this, address, options);
        rec.result = result;
        return result;
      } catch (error) {
        rec.error = String((error && error.stack) || error);
        throw error;
      }
    };
    svc.__flReproWrapped = true;
  }
  window.__flReproWrapped = !!(svc && svc.__flReproWrapped);
  return true;
})()
"""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default=str(ROOT / "target" / "debug" / "dshr"))
    ap.add_argument("--out", default=str(HERE / "filelink-probe.json"))
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--screens", action="store_true")
    ap.add_argument("--no-reload", action="store_true")
    args = ap.parse_args()

    we = load_we()
    smoke = we.load_smoke()
    chrome_bin = smoke.chrome_binary()
    if not chrome_bin:
        print("SKIP: no chrome")
        return 0
    binary = Path(args.binary).resolve()
    out: dict = {
        "binary": str(binary),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "binary_mtime": time.strftime("%Y-%m-%dT%H:%M:%S%z", time.localtime(binary.stat().st_mtime)),
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip(),
        "scenarios": [],
    }
    root = Path(tempfile.mkdtemp(prefix="dshr-filelink-repro-"))
    home = root / "home"; home.mkdir()
    work = root / "workspace"; work.mkdir()
    paths = build_fixture(work)
    out["workspace"] = str(work)
    out["fixturePaths"] = paths
    cassette_path = home / "cassette.json"
    cassette_path.write_text(json.dumps(build_cassette(paths), ensure_ascii=False), encoding="utf-8")
    (home / "config.yaml").write_text(
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\nui:\n  language: en\n",
        encoding="utf-8",
    )
    screens = HERE / "screens" if args.screens else None
    if screens:
        screens.mkdir(exist_ok=True)

    server = None
    chrome = None
    try:
        server, port = we.start_serve_with_retry(smoke, binary, home, work, cassette_path)
        out["port"] = port
        base = f"http://127.0.0.1:{port}"
        auth = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}

        def api(method: str, path: str, body=None):
            req = urllib.request.Request(base + path, method=method, headers=auth,
                                         data=None if body is None else json.dumps(body).encode())
            with urllib.request.urlopen(req, timeout=30) as resp:
                return json.load(resp)

        chrome_port = smoke.free_port()
        profile = root / "chrome"; profile.mkdir()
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

        def shot(name: str):
            if not screens:
                return
            data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
            (screens / f"{name}.png").write_bytes(base64.b64decode(data))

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
        dt.call("Page.bringToFront")
        js(INSTRUMENT_JS)

        sessions = api("GET", "/v1/sessions").get("sessions") or []
        if not sessions:
            sid = api("POST", "/v1/sessions", {"cwd": str(work)})["session"]["id"]
        else:
            sid = sessions[0]["id"]
        out["session"] = sid
        js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true")
        time.sleep(0.8)

        def composer_send(text: str):
            js("(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()")
            wait("document.activeElement === document.querySelector('[data-composer-input]')", "composer focus", 20)
            dt.call("Input.insertText", {"text": text})
            time.sleep(0.3)
            key("Enter", "Enter", 13)

        def wait_marker(marker: str):
            wait("document.body.innerText.indexOf(" + json.dumps("MARKER-" + marker) + ") >= 0",
                 "reply marker " + marker, 60)
            time.sleep(0.5)

        SNAPSHOT_JS = r"""
        JSON.stringify((() => {
          const tabs = [...document.querySelectorAll('[data-tab-id]')].map((e) => ({
            id: e.getAttribute('data-tab-id') || e.dataset.tabId || '',
            kind: e.getAttribute('data-tab-kind') || e.dataset.tabKind || '',
            text: (e.innerText || '').trim().slice(0, 80),
            selected: e.getAttribute('aria-selected'),
          }));
          const active = document.querySelector('[data-tab-id][aria-selected=true]');
          const preview = document.querySelector('[data-document-preview-root]');
          const right = document.querySelector('[data-sidebar-right]');
          return {
            sidebarPresent: !!right,
            rightbarExpand: !!document.querySelector('[data-rightbar-expand]'),
            sidebarDebug: window.__dshrSidebarDebug ? {
              expanded: window.__dshrSidebarDebug.expanded,
              fullscreen: window.__dshrSidebarDebug.fullscreen,
              viewportWidth: window.__dshrSidebarDebug.viewportWidth,
            } : null,
            tabs,
            activeKind: active ? (active.getAttribute('data-tab-kind') || active.dataset.tabKind || '') : null,
            activeText: active ? (active.innerText || '').trim().slice(0, 120) : null,
            renderer: preview ? (preview.getAttribute('data-document-renderer') || preview.dataset.documentRenderer || '') : null,
            previewText: preview ? (preview.innerText || '').slice(0, 200) : null,
            errorCode: document.querySelector('[data-document-error]')?.getAttribute('data-error-code') || null,
            errorText: (document.querySelector('[data-document-error]')?.innerText || '').slice(0, 160),
            animatedLines: [...document.querySelectorAll('[data-line]')]
              .filter((e) => String(e.getAttribute('style') || '').indexOf('dshr-line-band') >= 0
                          || (e.style && e.style.animationName === 'dshr-line-band'))
              .map((e) => e.getAttribute('data-line')),
            activeElementTag: document.activeElement ? document.activeElement.tagName : null,
            legacyFileViewer: (() => {
              const e = document.querySelector('#next-file-viewer');
              return e ? (e.innerText || '').slice(0, 160) : null;
            })(),
            legacyFileViewerInfo: (() => {
              const e = document.querySelector('#next-file-viewer');
              if (!e) return null;
              const r = e.getBoundingClientRect();
              const cs = getComputedStyle(e);
              const ancestors = [];
              let n = e;
              for (let i = 0; n && i < 8; i += 1, n = n.parentElement) {
                const ar = n.getBoundingClientRect();
                ancestors.push({ tag: n.tagName, cls: String(n.className || '').slice(0, 70),
                  hidden: n.hidden === true, display: getComputedStyle(n).display,
                  visibility: getComputedStyle(n).visibility,
                  w: Math.round(ar.width), h: Math.round(ar.height) });
              }
              return { rect: { w: Math.round(r.width), h: Math.round(r.height), x: Math.round(r.x), y: Math.round(r.y) },
                       display: cs.display, visibility: cs.visibility,
                       offsetParent: e.offsetParent ? e.offsetParent.tagName : null, ancestors };
            })(),
          };
        })())"""

        def snapshot():
            return json.loads(js(SNAPSHOT_JS))

        def fresh_errors():
            return json.loads(js("JSON.stringify({errors: window.__flRepro.errors.splice(0), consoleErrors: window.__flRepro.consoleErrors.splice(0), calls: window.__flRepro.calls.splice(0), clicks: window.__flRepro.clicks.splice(0), fetches: window.__flRepro.fetches.splice(0)})"))

        def click_at(x: float, y: float):
            for typ in ("mousePressed", "mouseReleased"):
                dt.call("Input.dispatchMouseEvent", {
                    "type": typ, "x": x, "y": y, "button": "left", "clickCount": 1,
                })
            time.sleep(0.9)

        def run_scenario(name: str, marker: str, link_text: str, *, before_click=None):
            composer_send(PROMPT)
            wait_marker(marker)
            js("""
            (() => {
              const buttons = [...document.querySelectorAll('button')].filter(
                (b) => String(b.className || '').indexOf('fileLink') >= 0
                  && (b.innerText || '').trim() === %s);
              const target = buttons[buttons.length - 1];
              if (target) target.scrollIntoView({block: 'center'});
              window.__flTarget = target || null;
              return !!target;
            })()
            """ % json.dumps(link_text))
            if before_click:
                before_click()
            info = json.loads(js("""
            JSON.stringify((() => {
              const t = window.__flTarget;
              if (!t) return null;
              const r = t.getBoundingClientRect();
              return { x: r.x + r.width / 2, y: r.y + r.height / 2, w: r.width, h: r.height,
                       title: t.getAttribute('title'), text: (t.innerText || '').trim(),
                       selector: 'button.' + String(t.className || '').trim().split(/\\s+/).join('.'),
                       inViewport: r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth,
                       elementAtPoint: (() => { const e = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return e ? e.tagName + '.' + String(e.className || '').slice(0, 60) : null; })() };
            })())"""))
            rec = {"id": name, "marker": marker, "link": link_text, "linkInfo": info,
                   "before": snapshot()}
            if info and info.get("inViewport"):
                click_at(info["x"], info["y"])
                rec["after"] = snapshot()
                rec["runtime"] = fresh_errors()
                shot("click-" + name)
                click_at(info["x"], info["y"])
                rec["afterRepeat"] = snapshot()
                rec["runtimeRepeat"] = fresh_errors()
            else:
                rec["after"] = snapshot()
                rec["runtime"] = fresh_errors()
                rec["error"] = "link not clickable: " + json.dumps(info)
            out["scenarios"].append(rec)
            return rec

        run_scenario("relative", "REL", "notes")
        run_scenario("absolute", "ABS", "absdeep")
        run_scenario("space-encoded", "SPACE", "spenc")
        run_scenario("hash-question", "HASH", "hq")
        run_scenario("cyrillic", "CYR", "файл")
        run_scenario("line-colon", "LINE", "colon3")
        run_scenario("line-hash", "LINE", "hash5")

        # After closing the right panel via its real close-sidebar button.
        closed_before = snapshot()
        js("document.querySelector('[data-collapse-sidebar]')?.click(); true")
        time.sleep(0.6)
        closed_after = snapshot()
        out["collapse"] = {"before": closed_before, "after": closed_after}
        if closed_after.get("sidebarPresent") is False and closed_before.get("sidebarPresent"):
            run_scenario("after-collapse-relative", "CLOSE", "closenotes")
        else:
            out["collapse"]["note"] = "no collapsible rightbar in this build"

        if not args.no_reload:
            dt.call("Page.reload", {"ignoreCache": True})
            wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
                 "shell after hard reload", 90)
            time.sleep(0.6)
            js(INSTRUMENT_JS)
            rec = run_scenario("after-hard-reload-relative", "REL2", "notes2")
            out["sideBarAfterReloadBeforeClick"] = rec["before"]

        json.dump(out, open(args.out, "w"), ensure_ascii=False, indent=1)
        for s in out["scenarios"]:
            a = s.get("after", {})
            print(f"{s['id']}: sidebar={a.get('sidebarPresent')} active={a.get('activeText')} "
                  f"renderer={a.get('renderer')} err={a.get('errorCode')} "
                  f"calls={len((s.get('runtime') or {}).get('calls', []))}")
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
                shutil.rmtree(root, ignore_errors=True)
            except Exception:
                pass


if __name__ == "__main__":
    raise SystemExit(main())
