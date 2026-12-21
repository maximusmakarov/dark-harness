#!/usr/bin/env python3
"""V1 CDP evidence: the official React shell served by the isolated desktop server.
The desktop window and this page share the same dshr serve process and token.
Screenshots + DOM readings for formats, right-panel renderers, and the slash menu.
No product code; evidence goes to ./screens and ./ui-shots.json."""
import importlib.util, json, re, subprocess, sys, time, urllib.request, base64
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
we = importlib.util.module_from_spec(spec); spec.loader.exec_module(we)
smoke = we.load_smoke()
HERE = Path(__file__).resolve().parent
OUT = HERE / "screens"; OUT.mkdir(exist_ok=True)
ps = subprocess.check_output(["ps", "ax", "-o", "command="], text=True)
lines = [l for l in ps.splitlines() if "--home /tmp/v1cua-home" in l and " serve " in l and "--token" in l]
assert lines, "isolated desktop server not found"
port = re.search(r"--port (\d+)", lines[0]).group(1)
TOKEN = re.search(r"--token (\S+)", lines[0]).group(1)
BASE = f"http://127.0.0.1:{port}"
AUTH = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}

def api(method, path, body=None):
    r = urllib.request.Request(BASE + path, method=method, headers=AUTH,
                               data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(r, timeout=30) as resp:
        return json.load(resp)

cwd = "/tmp/v1fixture"
sid = api("POST", "/v1/sessions", {"cwd": cwd})["session"]["id"]
chrome_port = smoke.free_port()
import tempfile
profile = Path(tempfile.mkdtemp(prefix="v1-ui-shots-"))
chrome = smoke.start_chrome(smoke.chrome_binary(), chrome_port, profile)
dt = smoke.DevTools(smoke.page_target(chrome_port))

def js(expr): return we.evaluate(smoke, dt, expr)
def wait(expr, label=None, timeout=45):
    smoke.wait_until(lambda: js(expr), timeout=timeout, label=label or expr[:60])
def shot(name):
    data = dt.call("Page.captureScreenshot", {"format": "png"})["data"]
    (OUT / f"{name}.png").write_bytes(base64.b64decode(data))
def key(k, code, vk, mods=0):
    for t in ("keyDown", "keyUp"):
        dt.call("Input.dispatchKeyEvent", {"type": t, "key": k, "code": code,
                "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk, "modifiers": mods})
    time.sleep(0.06)

records = []
dt.call("Page.navigate", {"url": f"{BASE}/?token={TOKEN}"})
wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'", "shell ready", 90)
js("document.getElementById('dshr-onboarding-later')?.click(); true")
time.sleep(0.6)
js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true")
time.sleep(1.0)
shot("00-session-open")
records.append({"id": "session-open", "body_prefix": js("document.body.innerText.slice(0,200)")})

FIXTURES = [
    ("format-markdown", "r2/markdown-full.md", "markdown",
     "!!document.querySelector('[data-document-preview=\"markdown\"] [data-markdown-body] h1')"),
    ("format-code", "r2/notes.md", None, "!!document.querySelector('[data-document-preview-root]')"),
    ("format-text", "notes.txt", "text",
     "!!document.querySelector('[data-document-preview=\"text\"] [data-code-view] [data-line]')"),
    ("format-image", "r2/img/icon.png", "image",
     "!!document.querySelector('[data-document-preview-root]')"),
    ("format-csv", "r2/data.csv", None, "!!document.querySelector('[data-document-preview-root]')"),
    ("format-html", "r2/page.html", "html",
     "!!document.querySelector('[data-document-preview-root]')"),
    ("format-docx", "r2/office/word.docx", None, "!!document.querySelector('[data-document-preview-root]')"),
    ("format-xlsx", "r2/office/sheet.xlsx", None, "!!document.querySelector('[data-document-preview-root]')"),
    ("format-pdf", "r2/sample.pdf", "pdf", "!!document.querySelector('[data-document-preview-root]')"),
    ("format-unsupported", "r2/archive.zip", None, "!!document.querySelector('[data-document-unsupported]')"),
]
for name, rel, expect, cond in FIXTURES:
    addr = js("window.__dshrFileSidebar.fileAddressFor(" + json.dumps(sid) + ", " +
              json.dumps(cwd) + ", " + json.dumps(rel) + ")")
    js("window.__nextShellContext.get('sidebarRight').openResource(" + json.dumps(addr) + ", {replaceTab:true}); true")
    try:
        wait(cond, name, 20)
    except Exception as exc:
        print("WAIT FAILED", name, str(exc)[:120], flush=True)
    time.sleep(0.8)
    shot(name)
    info = js("JSON.stringify({renderer:document.querySelector('[data-document-preview-root]')?.dataset.documentRenderer||null, unsupported:!!document.querySelector('[data-document-unsupported]'), text:(document.querySelector('[data-document-preview-root]')?.innerText||'').slice(0,140)})")
    try: info = json.loads(info)
    except Exception: pass
    records.append({"id": name, "file": rel, "expected_renderer": expect, "dom": info})
    print(name, info, flush=True)

# slash menu: open, read sections, filter, Escape
js("(() => { const i=document.querySelector('[data-composer-input]'); if(i) i.focus(); return true; })()")
wait("document.activeElement === document.querySelector('[data-composer-input]')", "composer focus", 15)
dt.call("Input.insertText", {"text": "/"})
wait("!!document.querySelector('[role=listbox] [role=option]')", "slash menu", 15)
time.sleep(0.4)
MENU = """JSON.stringify((() => {
  const list = document.querySelector('[role=listbox]:not(.m00Doa_viewport)');
  if (!list) return null;
  return { rows: [...list.querySelectorAll('[role=option]')].map(o => o.innerText.split('\\n')),
           headings: [...list.querySelectorAll('[role=presentation]')].map(e => e.textContent),
           active: list.getAttribute('aria-activedescendant'),
           focus: document.activeElement?.getAttribute('data-composer-input') };
})())"""
menu1 = json.loads(js(MENU)); shot("01-slash-menu-open")
print("menu", json.dumps(menu1, ensure_ascii=False)[:500], flush=True)
dt.call("Input.insertText", {"text": "mod"}); time.sleep(0.5)
menu2 = json.loads(js(MENU)); shot("02-slash-filter-mod")
print("menu mod", json.dumps(menu2, ensure_ascii=False)[:300], flush=True)
key("Escape", "Escape", 27); time.sleep(0.4)
alt = js("!!document.querySelector('[role=listbox] [role=option]')")
focused = js("document.activeElement === document.querySelector('[data-composer-input]')")
records.append({"id": "slash-menu", "open": menu1, "filtered_mod": menu2,
                "after_escape_menu_open": alt, "focus_after_escape": focused})
json.dump({"session": sid, "records": records}, open(HERE / "ui-shots.json", "w"), ensure_ascii=False, indent=1)
print("DONE", flush=True)
