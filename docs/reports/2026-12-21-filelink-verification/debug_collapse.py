#!/usr/bin/env python3
"""Ad-hoc diagnostic (V1): why does a real mouse click on [data-collapse-sidebar]
not close the sidebar after 7 file tabs are open?  Records the tab-strip layout,
elementFromPoint at the control's centre, the click that was delivered, and
whether a programmatic .click() collapses it.  Evidence only; no product code.
"""
from __future__ import annotations

import base64
import importlib.util
import json
import shutil
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]

spec = importlib.util.spec_from_file_location("flv", HERE / "filelink_verify_probe.py")
flv = importlib.util.module_from_spec(spec)
spec.loader.exec_module(flv)
we = flv.load_we()
smoke = we.load_smoke()
chrome_bin = smoke.chrome_binary()
TOKEN = flv.TOKEN

root = Path(tempfile.mkdtemp(prefix="dshr-collapse-debug-"))
home = root / "home"; home.mkdir()
work = root / "workspace"; work.mkdir()
(v := work / "verify").mkdir(parents=True)
names = ["a", "b", "c", "d", "e", "f", "g"]
for n in names:
    (v / f"{n}.md").write_text(f"# {n}\n\nBODY-{n}\n", encoding="utf-8")
calls = [flv.reply(f"R{i}", [(f"link{i}", f"verify/{n}.md")]) for i, n in enumerate(names)]
(home / "cassette.json").write_text(json.dumps({"model": "deepseek-flash", "calls": calls}), encoding="utf-8")
(home / "config.yaml").write_text("version: 1\nmodel:\n  provider: deepseek-account\n  name: deepseek-flash\nui:\n  language: en\n", encoding="utf-8")

server = None
chrome = None
out: dict = {}
try:
    server, port = we.start_serve_with_retry(smoke, Path(ROOT / "target/debug/dshr"), home, work, home / "cassette.json")
    base = f"http://127.0.0.1:{port}"
    auth = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}

    def api(method, path, body=None):
        req = urllib.request.Request(base + path, method=method, headers=auth,
                                     data=None if body is None else json.dumps(body).encode())
        with urllib.request.urlopen(req, timeout=30) as resp:
            return json.load(resp)

    chrome_port = smoke.free_port()
    profile = root / "chrome"; profile.mkdir()
    chrome = smoke.start_chrome_with_retry(chrome_bin, chrome_port, profile)
    dt = smoke.DevTools(smoke.page_target(chrome_port))
    dt.call("Page.enable"); dt.call("Runtime.enable")
    dt.call("Emulation.setDeviceMetricsOverride", {"width": 1440, "height": 900, "deviceScaleFactor": 1, "mobile": False})

    def js(expr):
        return we.evaluate(smoke, dt, expr)

    def wait(expr, label, timeout=60):
        smoke.wait_until(lambda: js(expr), timeout=timeout, label=label)

    def key(k, code, vk):
        for typ in ("keyDown", "keyUp"):
            dt.call("Input.dispatchKeyEvent", {"type": typ, "key": k, "code": code,
                                               "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk})
        time.sleep(0.05)

    def click_at(x, y):
        for typ in ("mousePressed", "mouseReleased"):
            dt.call("Input.dispatchMouseEvent", {"type": typ, "x": x, "y": y, "button": "left", "clickCount": 1})
        time.sleep(0.6)

    dt.call("Page.navigate", {"url": f"{base}/?token={TOKEN}"})
    wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'", "ready", 90)
    js("document.getElementById('dshr-onboarding-later')?.click(); true")
    time.sleep(0.5)
    dt.call("Page.bringToFront")
    js(flv.INSTRUMENT_JS)
    sessions = api("GET", "/v1/sessions").get("sessions") or []
    sid = sessions[0]["id"] if sessions else api("POST", "/v1/sessions", {"cwd": str(work)})["session"]["id"]
    js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true")
    time.sleep(0.8)

    def snapshot():
        return json.loads(js(flv.SNAPSHOT_JS))

    out["beforeAnyClick"] = snapshot()

    for i, n in enumerate(names):
        js("(() => { const i = document.querySelector('[data-composer-input]'); if (i) i.focus(); return true; })()")
        wait("document.activeElement === document.querySelector('[data-composer-input]')", "focus", 20)
        dt.call("Input.insertText", {"text": "open file links"})
        time.sleep(0.25)
        key("Enter", "Enter", 13)
        wait("document.body.innerText.indexOf(" + json.dumps(f"MARKER-R{i}") + ") >= 0", f"marker R{i}", 90)
        time.sleep(0.4)
        info = json.loads(js(
            "JSON.stringify((() => { const b = [...document.querySelectorAll('button')].filter((x) => "
            "String(x.className || '').indexOf('fileLink') >= 0 && (x.innerText || '').trim() === "
            + json.dumps(f"link{i}") + ").pop(); if (!b) return null; b.scrollIntoView({block:'center'});"
            " const r = b.getBoundingClientRect(); return {x: r.x + r.width/2, y: r.y + r.height/2}; })())"
        ))
        if not info:
            out["dead"] = f"link{i} not found"; break
        click_at(info["x"], info["y"])
        s = snapshot()
        print(f"after link{i}: sidebar={s.get('sidebarRect', {}).get('w')} tabs={s.get('fileTabCount')}", flush=True)

    STRIP_JS = r"""
    JSON.stringify((() => {
      const strip = document.querySelector('[data-sidebar-right-tabstrip]');
      const btns = [...document.querySelectorAll('[data-collapse-sidebar], [data-fullscreen-toggle], [data-add-tab]')];
      const box = (e) => { const r = e.getBoundingClientRect(); return [Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)]; };
      const sr = strip ? strip.getBoundingClientRect() : null;
      return {
        strip: strip ? { rect: box(strip), scrollWidth: strip.scrollWidth, clientWidth: strip.clientWidth, overflow: getComputedStyle(strip).overflow, scrollLeft: strip.scrollLeft } : null,
        controls: btns.map((e) => ({ attr: e.getAttribute('data-collapse-sidebar') ? 'collapse' : e.getAttribute('data-fullscreen-toggle') ? 'fullscreen' : 'add', rect: box(e), text: (e.innerText || '').trim().slice(0, 20) })),
        tabs: [...document.querySelectorAll('[data-tab-id], [data-tab-chip]')].slice(0, 30).map((e) => ({ kind: e.getAttribute('data-tab-kind'), id: e.getAttribute('data-tab-id'), rect: box(e) })),
        allCollapse: document.querySelectorAll('[data-collapse-sidebar]').length,
        innerWidth: innerWidth,
      };
    })())"""

    out["stripBeforeCollapse"] = json.loads(js(STRIP_JS))
    print("strip:", json.dumps(out["stripBeforeCollapse"])[:1500], flush=True)

    js("window.__flVerify.lastClick = null; true")
    coll = json.loads(js(
        "JSON.stringify((() => { const t = document.querySelector('[data-collapse-sidebar]'); if (!t) return null;"
        " t.scrollIntoView({block:'center'});"
        " const r = t.getBoundingClientRect(); const cx = r.x + r.width / 2, cy = r.y + r.height / 2;"
        " const top = document.elementFromPoint(cx, cy);"
        " let chain = []; let n = top;"
        " for (let i = 0; n && i < 6; i += 1, n = n.parentElement) chain.push(n.tagName + '.' + String(n.className || '').slice(0, 50));"
        " return { x: cx, y: cy, w: r.width, h: r.height, outer: t.outerHTML.slice(0, 300),"
        "   hit: top ? { tag: top.tagName, cls: String(top.className || '').slice(0, 90), text: (top.innerText || '').trim().slice(0, 60), chain } : null,"
        "   collapseHitsTarget: !!(top && (top === t || t.contains(top))),"
        "   stripScrollLeft: (document.querySelector('[data-sidebar-right-tabstrip]') || {}).scrollLeft || 0 }; })())"
    ))
    out["collapseClickBefore"] = coll
    print("collapse click target:", json.dumps(coll)[:1200], flush=True)
    if coll:
        click_at(coll["x"], coll["y"])
    out["collapseAfterRealClick"] = snapshot()
    out["lastClickAfterRealClick"] = json.loads(js("JSON.stringify(window.__flVerify.lastClick)"))
    out["stripAfterRealClick"] = json.loads(js(STRIP_JS))
    data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
    (HERE / "screens" / "debug-collapse-after-real-click.png").write_bytes(base64.b64decode(data))
    print("after real click: lastClick=", json.dumps(out["lastClickAfterRealClick"]),
          "sidebarShown=", out["collapseAfterRealClick"].get("sidebarRect", {}).get("shown"), flush=True)

    if out["collapseAfterRealClick"].get("sidebarRect", {}).get("shown") is True:
        js("(() => { const b = document.querySelector('[data-collapse-sidebar]'); if (b) b.click(); return !!b; })()")
        time.sleep(0.8)
        out["collapseAfterJsClick"] = snapshot()
        data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
        (HERE / "screens" / "debug-collapse-after-js-click.png").write_bytes(base64.b64decode(data))
        print("after JS .click(): shown=", out["collapseAfterJsClick"].get("sidebarRect", {}).get("shown"), flush=True)
        # close any modal via Escape, then re-check
        key("Escape", "Escape", 27)
        time.sleep(0.4)
        out["afterEscape"] = snapshot()
        out["modalPresentAfterEscape"] = js("!!document.querySelector('[role=dialog], [data-modal], .dshr-modal')")
        print("after Escape: shown=", out["afterEscape"].get("sidebarRect", {}).get("shown"), flush=True)

    (HERE / "debug-collapse.json").write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
finally:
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
