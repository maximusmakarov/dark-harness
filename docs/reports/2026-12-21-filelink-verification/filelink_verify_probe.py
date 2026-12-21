#!/usr/bin/env python3
"""V1 independent verification probe: one real single click on an assistant
markdown file link in the official React shell (`/`) must reveal the file in a
visible right sidebar, inside the 1440x900 viewport.

This script is written for verification (task t3) and does not call the I1
`run_filelink_click_e2e` block or R0's `filelink_probe.py`; it only reuses the
generic stdlib CDP / `dshr serve` helpers from `scripts/web-e2e.py`
(`load_smoke`, `start_serve_with_retry`, `evaluate`).  It drives a throwaway
`dshr serve` with a fresh home/workspace/cassette, sends prompts through the
real composer, and clicks each `button[class*=fileLink]` with a single
`Input.dispatchMouseEvent` mousePressed+mouseReleased (`clickCount: 1`).

Asserts, independently of the I1 test:
  * exactly one trusted click event (detail=1) on a fileLink button;
  * [data-sidebar-right] exists with a non-zero rect inside the viewport and
    computed display/visibility/opacity do not hide it;
  * [data-document-preview-root] has a non-zero rect intersecting the
    viewport, the expected renderer, and text of the referenced file
    (a body marker that only that fixture contains);
  * the active tab is a file tab named after the referenced file, no
    [data-document-error], no window error/unhandledrejection/console.error;
  * sidebarRight.openResource was called exactly once with the Python-computed
    session/file address and returned the active tab id;
  * line links carry params.line, [data-line=N] in the dshr-line-band
    animation and the expected line text;
  * a second single click reuses the same tab (same id, same tab counts);
  * collapse via the real [data-collapse-sidebar] control, then a click on
    [closenotes] re-expands the sidebar and keeps the file tab count;
  * hard reload (ignoreCache) restores the tabs, then [notes2] opens with one
    click.

Usage:
    python3 docs/reports/2026-12-21-filelink-verification/filelink_verify_probe.py \
        --binary target/debug/dshr --out docs/reports/2026-12-21-filelink-verification/verify-probe-main.json \
        [--screens docs/reports/2026-12-21-filelink-verification/screens]

Exit code 0 only when every check passes.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TOKEN = "web-e2e-token"
PROMPT = "verify one single click on file links"


def load_we():
    spec = importlib.util.spec_from_file_location("we_verify", ROOT / "scripts" / "web-e2e.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module


def build_fixture(work: Path) -> dict:
    v = work / "verify"
    nested = v / "nested"
    nested.mkdir(parents=True, exist_ok=True)
    files = {
        "readme": (v / "readme.md", "# Verify README\n\nV1-README-BODY\n"),
        "abs": (nested / "abs.md", "# Abs target\n\nV1-ABS-BODY\n"),
        "space": (nested / "with space.md", "# Space target\n\nV1-SPACE-BODY\n"),
        "hash": (nested / "hash#q?.md", "# Hash target\n\nV1-HASH-BODY\n"),
        "cyr": (nested / "кириллица.md", "# Cyrillic target\n\nV1-CYR-BODY\n"),
        "lines": (nested / "lines.txt", "\n".join(f"V1-line-{i}" for i in range(1, 31)) + "\n"),
        "code": (nested / "code.py", "\n".join(f"def v1_line_{i}(): return {i}" for i in range(1, 31)) + "\n"),
    }
    for path, text in files.values():
        path.write_text(text, encoding="utf-8")
    return {key: path for key, (path, _text) in files.items()}


def reply(marker: str, links: list[tuple[str, str]]) -> list[dict]:
    parts = [f"MARKER-{marker}"] + [f"[{label}]({target})" for label, target in links]
    return [
        {"type": "start", "model": "deepseek-flash"},
        {"type": "text_delta", "text": " ".join(parts) + " — done."},
        {"type": "done", "stop_reason": "end_turn"},
    ]


def build_cassette(files: dict) -> dict:
    calls = [
        reply("REL", [("vrel", "verify/readme.md")]),
        reply("ABS", [("vabs", str(files["abs"].resolve()))]),
        reply("SPACE", [("vspace", "verify/nested/with%20space.md")]),
        reply("HASH", [("vhash", "verify/nested/hash%23q%3F.md")]),
        reply("CYR", [("vcyr", "verify/nested/кириллица.md")]),
        reply("LINE", [("vcolon4", "verify/nested/lines.txt:4"), ("vhash9", "verify/nested/lines.txt#L9")]),
        reply("CODE", [("vcode7", "verify/nested/code.py:7")]),
        reply("CLOSE", [("vclosenotes", "verify/readme.md")]),
        reply("RELOAD", [("vnotes2", "verify/readme.md")]),
    ]
    return {"model": "deepseek-flash", "calls": calls}


INSTRUMENT_JS = r"""
(() => {
  if (!window.__flVerify) window.__flVerify = { errors: [], consoleErrors: [], calls: [], clicks: [], fetches: [] };
  if (!window.__flVerifyListeners) {
    window.__flVerifyListeners = true;
    window.addEventListener('error', (e) => {
      window.__flVerify.errors.push('error: ' + String((e.error && e.error.stack) || e.message));
    });
    window.addEventListener('unhandledrejection', (e) => {
      window.__flVerify.errors.push('rejection: ' + String((e.reason && e.reason.stack) || e.reason));
    });
    const origError = console.error.bind(console);
    console.error = function () {
      try {
        window.__flVerify.consoleErrors.push(
          Array.from(arguments).map((x) => String((x && x.stack) || x)).join(' ').slice(0, 600));
      } catch (ignored) {}
      return origError.apply(console, arguments);
    };
    if (typeof window.fetch === 'function' && !window.__flVerifyFetchWrapped) {
      window.__flVerifyFetchWrapped = true;
      const origFetch = window.fetch.bind(window);
      window.fetch = function (input, init) {
        try {
          const u = String((input && input.url) || input);
          if (u.indexOf('/v1/workspace/file') >= 0) window.__flVerify.fetches.push(u.slice(0, 300));
        } catch (ignored) {}
        return origFetch(input, init);
      };
    }
    document.addEventListener('click', (e) => {
      const t = e.target;
      const b = t && t.closest ? t.closest('button') : null;
      window.__flVerify.lastClick = {
        target: t ? t.tagName : null, targetClass: t ? String(t.className || '').slice(0, 80) : null,
        targetText: t ? (t.innerText || '').trim().slice(0, 40) : null,
        closestButton: b ? (b.innerText || '').trim().slice(0, 40) : null,
        detail: e.detail, isTrusted: e.isTrusted,
      };
      if (b && String(b.className || '').indexOf('fileLink') >= 0) {
        window.__flVerify.clicks.push({
          text: (b.innerText || '').trim(), detail: e.detail, isTrusted: e.isTrusted,
          button: e.button, x: Math.round(e.clientX), y: Math.round(e.clientY),
        });
      }
    }, true);
  }
  const ctx = window.__nextShellContext;
  const svc = ctx && ctx.get ? ctx.get('sidebarRight') : null;
  if (svc && typeof svc.openResource === 'function' && !svc.__flVerifyWrapped) {
    const original = svc.openResource;
    svc.openResource = function (address, options) {
      const rec = { address: address, options: options || null };
      window.__flVerify.calls.push(rec);
      try {
        const result = original.call(this, address, options);
        rec.result = result;
        return result;
      } catch (error) {
        rec.error = String((error && error.stack) || error);
        throw error;
      }
    };
    svc.__flVerifyWrapped = true;
  }
  window.__flVerifyInstrumented = !!(svc && svc.__flVerifyWrapped);
  return true;
})()
"""


SNAPSHOT_JS = r"""
JSON.stringify((() => {
  const rectInfo = (e) => {
    if (!e) return null;
    const r = e.getBoundingClientRect();
    const cs = getComputedStyle(e);
    return {
      x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height),
      right: Math.round(r.right), bottom: Math.round(r.bottom),
      display: cs.display, visibility: cs.visibility, opacity: cs.opacity,
      intersectsViewport: r.width > 0 && r.height > 0 && r.right > 0 && r.left < innerWidth && r.bottom > 0 && r.top < innerHeight,
      shown: r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden'
        && parseFloat(cs.opacity || '1') > 0,
    };
  };
  const right = document.querySelector('[data-sidebar-right]');
  const preview = document.querySelector('[data-document-preview-root]');
  const tabs = [...document.querySelectorAll('[data-tab-id]')];
  const active = document.querySelector('[data-tab-id][aria-selected="true"]');
  const lineEls = [...document.querySelectorAll('[data-line]')];
  return {
    viewport: { w: innerWidth, h: innerHeight },
    sidebarPresent: !!right,
    sidebarRect: rectInfo(right),
    previewPresent: !!preview,
    previewRect: rectInfo(preview),
    renderer: preview ? (preview.getAttribute('data-document-renderer') || preview.dataset.documentRenderer || '') : null,
    previewText: preview ? (preview.innerText || '').slice(0, 800) : null,
    tabCount: tabs.length,
    fileTabCount: tabs.filter((e) => e.getAttribute('data-tab-kind') === 'file').length,
    tabIds: tabs.map((e) => e.getAttribute('data-tab-id')),
    activeId: active ? active.getAttribute('data-tab-id') : null,
    activeKind: active ? active.getAttribute('data-tab-kind') : null,
    activeText: active ? (active.innerText || '').trim().slice(0, 120) : null,
    errorText: (document.querySelector('[data-document-error]')?.innerText || '').slice(0, 200),
    errorCode: document.querySelector('[data-document-error]')?.getAttribute('data-error-code') || null,
    animatedLines: lineEls
      .filter((e) => String(e.getAttribute('style') || '').indexOf('dshr-line-band') >= 0
        || (e.style && e.style.animationName === 'dshr-line-band'))
      .map((e) => e.getAttribute('data-line')),
    lineText: Object.fromEntries(lineEls.map((e) => [
      e.getAttribute('data-line'), ((e.querySelector('[data-code-text]')?.innerText ?? e.innerText) || '').trim().slice(0, 120)])),
    expandButton: !!document.querySelector('[data-rightbar-expand]'),
    debug: window.__dshrSidebarDebug ? { expanded: !!window.__dshrSidebarDebug.expanded } : null,
    bodyHasMarker: (marker) => document.body.innerText.indexOf(marker) >= 0,
  };
})())
"""


def make_state():
    return {"checks": [], "hardFail": False}


def check(state: dict, name: str, ok: bool, detail: object = "") -> bool:
    state["checks"].append({"name": name, "ok": bool(ok), "detail": detail})
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else " :: " + json.dumps(detail, ensure_ascii=False)[:1500]))
    return bool(ok)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default=str(ROOT / "target" / "debug" / "dshr"))
    ap.add_argument("--out", default=str(HERE / "verify-probe.json"))
    ap.add_argument("--screens", default=None)
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--no-reload", action="store_true")
    args = ap.parse_args()

    we = load_we()
    smoke = we.load_smoke()
    chrome_bin = smoke.chrome_binary()
    if not chrome_bin:
        print("SKIP: no chrome")
        return 2
    binary = Path(args.binary).resolve()
    state = make_state()
    out: dict = {
        "probe": "V1 independent verification probe (docs/reports/2026-12-21-filelink-verification)",
        "binary": str(binary),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "binary_mtime": time.strftime("%Y-%m-%dT%H:%M:%S%z", time.localtime(binary.stat().st_mtime)),
        "head": subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip(),
        "gitStatusShort": subprocess.run(["git", "-C", str(ROOT), "status", "--short"], capture_output=True, text=True).stdout.strip(),
        "scenarios": [],
    }
    root = Path(tempfile.mkdtemp(prefix="dshr-filelink-verify-"))
    home = root / "home"; home.mkdir()
    work = root / "workspace"; work.mkdir()
    files = build_fixture(work)
    out["workspace"] = str(work)
    out["fixturePaths"] = {k: str(p) for k, p in files.items()}
    cassette_path = home / "cassette.json"
    cassette_path.write_text(json.dumps(build_cassette(files), ensure_ascii=False), encoding="utf-8")
    (home / "config.yaml").write_text(
        "version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\nui:\n  language: en\n",
        encoding="utf-8",
    )
    screens = Path(args.screens) if args.screens else None
    if screens:
        screens.mkdir(parents=True, exist_ok=True)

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

        def wait_soft(expr: str, timeout: float) -> bool:
            deadline = time.time() + timeout
            while time.time() < deadline:
                try:
                    if js(expr):
                        return True
                except Exception:  # noqa: BLE001 - page may be swapping contexts
                    pass
                time.sleep(0.1)
            return False

        def shot(name: str):
            if not screens:
                return
            data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
            Path(screens, f"{name}.png").write_bytes(base64.b64decode(data))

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
        out["instrumented"] = js("window.__flVerifyInstrumented === true")

        def snapshot() -> dict:
            return json.loads(js(SNAPSHOT_JS))

        def fresh_runtime() -> dict:
            return json.loads(js(
                "JSON.stringify({errors: window.__flVerify.errors.splice(0), "
                "consoleErrors: window.__flVerify.consoleErrors.splice(0), "
                "calls: window.__flVerify.calls.splice(0), clicks: window.__flVerify.clicks.splice(0), "
                "fetches: window.__flVerify.fetches.splice(0)})"
            ))

        def composer_send(text: str):
            js("(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()")
            wait("document.activeElement === document.querySelector('[data-composer-input]')", "composer focus", 20)
            dt.call("Input.insertText", {"text": text})
            time.sleep(0.3)
            key("Enter", "Enter", 13)

        def send_and_wait(marker: str):
            composer_send(PROMPT)
            wait("document.body.innerText.indexOf(" + json.dumps("MARKER-" + marker) + ") >= 0",
                 "reply marker " + marker, 90)
            time.sleep(0.5)

        def find_link(label: str):
            js("(() => { const buttons = [...document.querySelectorAll('button')].filter("
               "(b) => String(b.className || '').indexOf('fileLink') >= 0 && (b.innerText || '').trim() === "
               + json.dumps(label)
               + "); const target = buttons[buttons.length - 1] || null;"
               " if (target) target.scrollIntoView({block: 'center'}); window.__flVerifyTarget = target; return !!target; })()")
            return json.loads(js(
                "JSON.stringify((() => { const t = window.__flVerifyTarget; if (!t) return null;"
                " const r = t.getBoundingClientRect(); const cx = r.x + r.width / 2, cy = r.y + r.height / 2;"
                " const top = document.elementFromPoint(cx, cy);"
                " return { x: cx, y: cy, w: r.width, h: r.height, title: t.getAttribute('title'),"
                " text: (t.innerText || '').trim(),"
                " inViewport: r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth,"
                " hitIsLink: !!(top && (top === t || t.contains(top))), hitTag: top ? top.tagName : null,"
                " hitClass: top ? String(top.className || '').slice(0, 80) : null }; })())"
            ))

        def click_at(x: float, y: float):
            for typ in ("mousePressed", "mouseReleased"):
                dt.call("Input.dispatchMouseEvent", {
                    "type": typ, "x": x, "y": y, "button": "left", "clickCount": 1,
                })

        def click_selector(selector: str) -> dict:
            js("window.__flVerify.lastClick = null; true")
            info = json.loads(js(
                "JSON.stringify((() => { const els = [...document.querySelectorAll(" + json.dumps(selector) + ")];"
                " const t = els[0]; if (!t) return null; t.scrollIntoView({block: 'center'});"
                " const r = t.getBoundingClientRect(); const cx = r.x + r.width / 2, cy = r.y + r.height / 2;"
                " const top = document.elementFromPoint(cx, cy);"
                " let chain = []; let n = top;"
                " for (let i = 0; n && i < 5; i += 1, n = n.parentElement) chain.push(n.tagName + '.' + String(n.className || '').slice(0, 40));"
                " return { x: cx, y: cy, w: r.width, h: r.height, count: els.length,"
                "   rects: els.map((e) => { const b = e.getBoundingClientRect(); return [Math.round(b.x), Math.round(b.y), Math.round(b.width), Math.round(b.height)]; }),"
                "   outer: t.outerHTML.slice(0, 160),"
                "   hit: top ? { tag: top.tagName, cls: String(top.className || '').slice(0, 80), text: (top.innerText || '').trim().slice(0, 60),"
                "     chain: chain, isSelf: !!(top === t || t.contains(top)) } : null,"
                "   scroll: { stripScrollLeft: (document.querySelector('[data-sidebar-right-tabstrip]') || {}).scrollLeft || 0,"
                "     stripScrollWidth: (document.querySelector('[data-sidebar-right-tabstrip]') || {}).scrollWidth || 0,"
                "     winScrollX: window.scrollX, docScrollWidth: document.documentElement.scrollWidth, innerWidth: innerWidth } }; })())"
            ))
            if info:
                click_at(info["x"], info["y"])
                time.sleep(0.5)
            return info or {}

        def visible(s: dict) -> bool:
            sr = s.get("sidebarRect") or {}
            pr = s.get("previewRect") or {}
            return (
                s.get("sidebarPresent") is True and sr.get("shown") is True
                and sr.get("intersectsViewport") is True
                and s.get("previewPresent") is True and pr.get("shown") is True
                and pr.get("intersectsViewport") is True
            )

        def address_for(abs_path: str) -> str:
            encoded_sid = urllib.parse.quote(str(sid), safe="-_.!~*'()")
            encoded_path = urllib.parse.quote(abs_path, safe="/-_.!~*'()")
            return "dsh-resource://file/session/" + encoded_sid + "/" + encoded_path

        def run_scenario(name: str, marker: str, label: str, expected_rel: str,
                         expected_file: str, expected_renderer: str, body_marker: str,
                         expected_line: int | None = None) -> dict:
            send_and_wait(marker)
            wait("[...document.querySelectorAll('button')].some((b) => String(b.className || '').indexOf('fileLink') >= 0"
                 " && (b.innerText || '').trim() === " + json.dumps(label) + ")",
                 "filelink link rendered: " + name)
            info = find_link(label)
            rec: dict = {"id": name, "marker": marker, "label": label, "linkInfo": info}
            out["scenarios"].append(rec)
            if not info or info.get("inViewport") is not True or info.get("hitIsLink") is not True:
                check(state, f"[{name}] file link button is clickable in viewport (hit-test on the link)", False, info)
                rec["before"] = snapshot()
                return rec
            rec["before"] = snapshot()
            click_at(info["x"], info["y"])
            wait_soft(
                "(() => { const r = document.querySelector('[data-sidebar-right]');"
                " const p = document.querySelector('[data-document-preview-root]');"
                " if (!r || !p) return false; const a = r.getBoundingClientRect(), b = p.getBoundingClientRect();"
                " return a.width > 0 && a.height > 0 && b.width > 0 && b.height > 0; })()",
                6.0,
            )
            time.sleep(0.45)
            after = snapshot()
            runtime = fresh_runtime()
            rec["after"] = after
            rec["runtime"] = runtime
            shot("click-" + name)

            sr = after.get("sidebarRect") or {}
            pr = after.get("previewRect") or {}
            calls = runtime.get("calls") or []
            clicks = runtime.get("clicks") or []
            abs_path = os.path.realpath(str(work / expected_rel)) if not os.path.isabs(expected_rel) else os.path.realpath(expected_rel)
            expected_address = address_for(abs_path)

            check(state, f"[{name}] exactly one trusted single click (detail=1) landed on the fileLink button",
                  len(clicks) == 1 and clicks[0].get("detail") == 1 and clicks[0].get("isTrusted") is True
                  and clicks[0].get("text") == label, {"clicks": clicks})
            check(state, f"[{name}] one click reveals visible [data-sidebar-right] inside the 1440x900 viewport",
                  after.get("sidebarPresent") is True and sr.get("shown") is True and sr.get("intersectsViewport") is True,
                  {"sidebarRect": sr, "viewport": after.get("viewport"), "debug": after.get("debug")})
            check(state, f"[{name}] document preview is visible inside the viewport",
                  after.get("previewPresent") is True and pr.get("shown") is True and pr.get("intersectsViewport") is True,
                  {"previewRect": pr})
            check(state, f"[{name}] active file tab is {expected_file} with renderer {expected_renderer}",
                  after.get("activeKind") == "file" and after.get("activeText") == expected_file
                  and after.get("renderer") == expected_renderer and not after.get("errorText"),
                  {"activeKind": after.get("activeKind"), "activeText": after.get("activeText"),
                   "renderer": after.get("renderer"), "errorText": after.get("errorText")})
            check(state, f"[{name}] preview shows the referenced file's contents ({body_marker})",
                  body_marker in (after.get("previewText") or ""), {"previewText": after.get("previewText")})
            check(state, f"[{name}] sidebarRight.openResource called once with the Python-computed address",
                  len(calls) == 1 and calls[0].get("address") == expected_address
                  and calls[0].get("result") == after.get("activeId") and not calls[0].get("error"),
                  {"calls": calls, "expected": expected_address})
            check(state, f"[{name}] no page errors / unhandled rejections / console.error",
                  not runtime.get("errors") and not runtime.get("consoleErrors"),
                  {"errors": runtime.get("errors"), "consoleErrors": runtime.get("consoleErrors")})
            if expected_line is not None:
                line = str(expected_line)
                params = ((calls[0].get("options") if calls else None) or {}).get("params") or {}
                line_text = (after.get("lineText") or {}).get(line, "")
                check(state, f"[{name}] line link targets line {line} (params.line, [data-line={line}], dshr-line-band, text)",
                      str(params.get("line")) == line and line in (after.get("animatedLines") or [])
                      and line_text != "" and (f"line-{line}" in line_text or f"v1_line_{line}" in line_text),
                      {"options": calls[0].get("options") if calls else None,
                       "animatedLines": after.get("animatedLines"), "lineText": line_text})

            # second identical single click: same tab, no duplicate
            again = find_link(label)
            if again and again.get("inViewport") and again.get("hitIsLink"):
                click_at(again["x"], again["y"])
                time.sleep(0.6)
                repeated = snapshot()
                runtime2 = fresh_runtime()
                rec["repeated"] = repeated
                rec["runtimeRepeat"] = runtime2
                check(state, f"[{name}] second single click reuses the same tab without duplicate",
                      len(runtime2.get("clicks") or []) == 1
                      and (runtime2.get("clicks") or [{}])[0].get("detail") == 1
                      and repeated.get("activeId") == after.get("activeId")
                      and repeated.get("activeText") == expected_file
                      and repeated.get("tabCount") == after.get("tabCount")
                      and repeated.get("fileTabCount") == after.get("fileTabCount")
                      and repeated.get("sidebarRect", {}).get("shown") is True
                      and len(runtime2.get("calls") or []) == 1
                      and (runtime2.get("calls") or [{}])[0].get("result") == after.get("activeId")
                      and not runtime2.get("errors") and not runtime2.get("consoleErrors"),
                      {"activeIdAfter": after.get("activeId"), "activeIdRepeat": repeated.get("activeId"),
                       "tabCountAfter": after.get("tabCount"), "tabCountRepeat": repeated.get("tabCount"),
                       "fileTabCountAfter": after.get("fileTabCount"), "fileTabCountRepeat": repeated.get("fileTabCount"),
                       "calls": runtime2.get("calls"), "clicks": runtime2.get("clicks"),
                       "errors": runtime2.get("errors"), "consoleErrors": runtime2.get("consoleErrors")})
            else:
                check(state, f"[{name}] second single click reuses the same tab without duplicate", False,
                      {"again": again})
            return rec

        records: dict[str, dict] = {}
        records["relative"] = run_scenario("relative", "REL", "vrel", "verify/readme.md", "readme.md", "markdown", "V1-README-BODY")
        records["absolute"] = run_scenario("absolute", "ABS", "vabs", str(files["abs"].resolve()), "abs.md", "markdown", "V1-ABS-BODY")
        records["space"] = run_scenario("space-encoded", "SPACE", "vspace", "verify/nested/with space.md", "with space.md", "markdown", "V1-SPACE-BODY")
        records["hash"] = run_scenario("hash-question", "HASH", "vhash", "verify/nested/hash#q?.md", "hash#q?.md", "markdown", "V1-HASH-BODY")
        records["cyrillic"] = run_scenario("cyrillic", "CYR", "vcyr", "verify/nested/кириллица.md", "кириллица.md", "markdown", "V1-CYR-BODY")
        records["line-colon"] = run_scenario("line-colon", "LINE", "vcolon4", "verify/nested/lines.txt", "lines.txt", "text", "V1-line-4", 4)
        records["line-hash"] = run_scenario("line-hash", "LINE", "vhash9", "verify/nested/lines.txt", "lines.txt", "text", "V1-line-9", 9)
        records["line-code"] = run_scenario("line-code", "CODE", "vcode7", "verify/nested/code.py", "code.py", "code", "v1_line_7", 7)

        # collapse via the real control, then click a link again
        before_collapse = snapshot()
        collapse_tabs = before_collapse.get("fileTabCount")
        out["toolbarAndTabStrip"] = json.loads(js(r"""JSON.stringify((() => {
          const tb = document.querySelector('#dshr-official-toolbar');
          const root = document.querySelector('#dshr-official-panels-root');
          const box = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)]; };
          const collapse = document.querySelector('[data-collapse-sidebar]');
          const fullscreen = document.querySelector('[data-fullscreen-toggle]');
          const cr = collapse ? collapse.getBoundingClientRect() : null;
          const top = cr ? document.elementFromPoint(cr.x + cr.width / 2, cr.y + cr.height / 2) : null;
          const info = (e) => e ? { rect: box(e), text: (e.innerText || '').trim().slice(0, 40), id: e.id || null } : null;
          return {
            toolbarPresent: !!tb, toolbarRect: box(tb),
            toolbarButtons: tb ? [...tb.querySelectorAll('button')].map(info) : [],
            panelsRoot: root ? { zIndex: getComputedStyle(root).zIndex, position: getComputedStyle(root).position } : null,
            collapseRect: box(collapse), fullscreenRect: box(fullscreen),
            topElementAtCollapseCenter: top ? { tag: top.tagName, id: top.id || null, text: (top.innerText || '').trim().slice(0, 40) } : null,
            collapseIsTopAtCenter: !!(collapse && top && (top === collapse || collapse.contains(top))),
          };
        })())"""))
        collapse_info = click_selector("[data-collapse-sidebar]")
        wait_soft("!document.querySelector('[data-sidebar-right]')", 4.0)
        time.sleep(0.3)
        collapsed = snapshot()
        out["collapse"] = {"before": before_collapse, "clicked": collapse_info, "after": collapsed,
                           "lastClick": json.loads(js("JSON.stringify(window.__flVerify.lastClick)"))}
        shot("collapsed")
        real_collapse_ok = ((before_collapse.get("sidebarRect") or {}).get("shown") is True and bool(collapse_info)
                            and (collapsed.get("sidebarRect") or {}).get("shown") is not True)
        check(state, "a real mouse click on [data-collapse-sidebar] closes the visible right sidebar",
              real_collapse_ok,
              {"before": before_collapse.get("sidebarRect"), "after": collapsed.get("sidebarRect"),
               "clicked": collapse_info, "lastClick": out["collapse"]["lastClick"],
               "toolbar": out["toolbarAndTabStrip"]})
        if not real_collapse_ok and (collapsed.get("sidebarRect") or {}).get("shown") is True:
            # The click reached something else: record which panel the toolbar
            # button opened, close it, then collapse through the control's own
            # handler so the reopen flow starts from a genuinely collapsed state.
            out["collapse"]["modalAfterClick"] = json.loads(js(
                "JSON.stringify((() => { const c = document.querySelector('#dshr-panel-close');"
                " return c ? { panelClosePresent: true, label: c.getAttribute('aria-label') || '' } : { panelClosePresent: false }; })())"
            ))
            js("(() => { const c = document.querySelector('#dshr-panel-close'); if (c) c.click(); return !!c; })()")
            time.sleep(0.4)
            js_clicked = js("(() => { const b = document.querySelector('[data-collapse-sidebar]'); if (b) b.click(); return !!b; })()")
            time.sleep(0.6)
            after_js = snapshot()
            out["collapse"]["fallbackJsClick"] = {"clicked": js_clicked, "after": after_js}
            check(state, "the [data-collapse-sidebar] handler itself collapses when invoked directly (control is covered by #dshr-official-toolbar)",
                  (after_js.get("sidebarRect") or {}).get("shown") is not True,
                  {"after": after_js.get("sidebarRect")})
        close_rec = run_scenario("after-collapse-relative", "CLOSE", "vclosenotes", "verify/readme.md",
                                 "readme.md", "markdown", "V1-README-BODY")
        reopened = close_rec.get("after") or {}
        out["afterCollapse"] = reopened
        check(state, "a single click on a chat file link re-expands the collapsed sidebar and keeps the file tabs",
              reopened.get("sidebarRect", {}).get("shown") is True
              and reopened.get("sidebarRect", {}).get("intersectsViewport") is True
              and reopened.get("fileTabCount") == collapse_tabs
              and reopened.get("activeText") == "readme.md",
              {"collapseFileTabs": collapse_tabs, "reopened": reopened.get("sidebarRect"),
               "reopenedFileTabs": reopened.get("fileTabCount"), "activeText": reopened.get("activeText")})

        if not args.no_reload:
            before_reload = snapshot()
            reload_tabs = before_reload.get("fileTabCount")
            dt.call("Page.reload", {"ignoreCache": True})
            wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'",
                 "shell after hard reload", 90)
            time.sleep(0.6)
            js("document.getElementById('dshr-onboarding-later')?.click(); true")
            js(INSTRUMENT_JS)
            restored = snapshot()
            out["afterReloadBeforeClick"] = restored
            check(state, "file-link tabs are restored from storage by a hard reload before any click",
                  restored.get("fileTabCount") == reload_tabs and restored.get("sidebarRect", {}).get("shown") is True,
                  {"beforeReloadFileTabs": reload_tabs, "restoredFileTabs": restored.get("fileTabCount"),
                   "sidebarRect": restored.get("sidebarRect")})
            reload_rec = run_scenario("after-hard-reload-relative", "RELOAD", "vnotes2", "verify/readme.md",
                                      "readme.md", "markdown", "V1-README-BODY")
            out["afterReloadClick"] = reload_rec.get("after")
            check(state, "after a hard reload one click on [vnotes2] still opens the visible right sidebar",
                  (reload_rec.get("after") or {}).get("sidebarRect", {}).get("shown") is True,
                  {"sidebarRect": (reload_rec.get("after") or {}).get("sidebarRect")})

        passed = sum(1 for c in state["checks"] if c["ok"])
        out["checks"] = state["checks"]
        out["summary"] = {"passed": passed, "total": len(state["checks"]), "failed": len(state["checks"]) - passed}
        out["ok"] = passed == len(state["checks"])
        Path(args.out).write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
        print(f"verify-probe: {passed}/{len(state['checks'])} checks passed -> {args.out}")
        return 0 if out["ok"] else 1
    except Exception as error:  # noqa: BLE001 - evidence of a probe-level failure
        state["checks"].append({"name": "probe ran without exception", "ok": False, "detail": str(error)})
        out["checks"] = state["checks"]
        out["ok"] = False
        out["summary"] = {"passed": 0, "total": len(state["checks"]), "failed": len(state["checks"])}
        Path(args.out).write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
        print("FAIL probe exception:", error)
        return 1
    finally:
        try:
            if not args.keep:
                if chrome is not None and chrome.poll() is None:
                    chrome.kill()
                if server is not None and server.poll() is None:
                    server.terminate()
                    try:
                        server.wait(timeout=5)
                    except Exception:  # noqa: BLE001
                        server.kill()
                shutil.rmtree(root, ignore_errors=True)
        except Exception:  # noqa: BLE001
            pass


if __name__ == "__main__":
    raise SystemExit(main())
