#!/usr/bin/env python3
"""V2 independent probe: final-symlink file shows notSymlink explanation (R1 A-14/F5 fix)."""
import base64, importlib.util, json, pathlib, re, time, urllib.request
ROOT = pathlib.Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
we = importlib.util.module_from_spec(spec); spec.loader.exec_module(we)
smoke = we.load_smoke()
HERE = pathlib.Path(__file__).resolve().parent
hp = re.search(r"http://127\.0\.0\.1:(\d+)", open("/tmp/v13-serve.log", errors="ignore").read()).group(1)
BASE = f"http://127.0.0.1:{hp}"; TOKEN = "v13-probe-token"
AUTH = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}
def api(method, path, body=None):
    r = urllib.request.Request(BASE + path, method=method, headers=AUTH, data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(r, timeout=30) as resp: return json.load(resp)
cwd = "/tmp/v1fixture"
sid = api("POST", "/v1/sessions", {"cwd": cwd})["session"]["id"]
cp = smoke.free_port()
chrome = smoke.start_chrome(smoke.chrome_binary(), cp, pathlib.Path(__import__("tempfile").mkdtemp(prefix="v2-link-")))
dt = smoke.DevTools(smoke.page_target(cp))
def js(e): return we.evaluate(smoke, dt, e)
def wait(e, label, timeout=25): smoke.wait_until(lambda: js(e), timeout=timeout, label=label)
dt.call("Page.navigate", {"url": f"{BASE}/?token={TOKEN}"})
wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'", "shell", 90)
js("document.getElementById('dshr-onboarding-later')?.click(); true"); time.sleep(0.5)
js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true"); time.sleep(0.8)
def openrel(rel):
    a = js("window.__dshrFileSidebar.fileAddressFor(" + json.dumps(sid) + ", " + json.dumps(cwd) + ", " + json.dumps(rel) + ")")
    js("window.__nextShellContext.get('sidebarRight').openResource(" + json.dumps(a) + ", {replaceTab:true}); true")
# sanity: a normal file still renders in the same session
openrel("r2/notes.md"); wait("!!document.querySelector('[data-document-preview=\"markdown\"]')", "normal markdown")
out = {"normal_markdown": True}
# symlink -> notes.md inside the workspace
openrel("r2/link-to-notes.md")
wait("document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-regular-file'", "symlink error")
out["symlink"] = json.loads(js("""JSON.stringify({
  code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
  openFiles: !!document.querySelector('[data-document-open-files]'),
  retry: !!document.querySelector('[data-document-retry]'),
  text: document.querySelector('[data-document-error]')?.textContent || ''})"""))
(HERE / "screens" / "symlink-state.png").write_bytes(base64.b64decode(dt.call("Page.captureScreenshot", {"format": "png"})["data"]))
json.dump(out, open(HERE / "auto" / "symlink-probe.json", "w"), ensure_ascii=False, indent=1)
print(json.dumps(out, ensure_ascii=False, indent=1))
