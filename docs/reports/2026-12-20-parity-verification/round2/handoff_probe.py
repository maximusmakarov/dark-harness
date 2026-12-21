#!/usr/bin/env python3
"""V1 round 2 independent probe of the F1 fix: directory handoff + outside-workspace.
Uses the official React shell served by target/debug/dshr (isolated /tmp/v1cua-home,
safe-mode) via headless Chrome/CDP. No product code."""
import base64, importlib.util, json, pathlib, re, time, urllib.request
ROOT = pathlib.Path(__file__).resolve().parents[4]
spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
we = importlib.util.module_from_spec(spec); spec.loader.exec_module(we)
smoke = we.load_smoke()
HERE = pathlib.Path(__file__).resolve().parent
SCREENS = HERE.parent / "screens"; SCREENS.mkdir(exist_ok=True)
text = open("/tmp/v13-serve.log", errors="ignore").read()
hp = re.search(r"http://127\.0\.0\.1:(\d+)", text).group(1)
BASE = f"http://127.0.0.1:{hp}"; TOKEN = "v13-probe-token"
AUTH = {"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}
def api(method, path, body=None):
    r = urllib.request.Request(BASE + path, method=method, headers=AUTH,
                               data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(r, timeout=30) as resp: return json.load(resp)
cwd = "/tmp/v1fixture"
sid = api("POST", "/v1/sessions", {"cwd": cwd})["session"]["id"]
cp = smoke.free_port()
import tempfile
chrome = smoke.start_chrome(smoke.chrome_binary(), cp, pathlib.Path(tempfile.mkdtemp(prefix="v13-handoff-")))
dt = smoke.DevTools(smoke.page_target(cp))
def js(e): return we.evaluate(smoke, dt, e)
def wait(e, label, timeout=25):
    smoke.wait_until(lambda: js(e), timeout=timeout, label=label)
def shot(name):
    (SCREENS / f"{name}.png").write_bytes(base64.b64decode(dt.call("Page.captureScreenshot", {"format": "png"})["data"]))
dt.call("Page.navigate", {"url": f"{BASE}/?token={TOKEN}"})
wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'", "shell ready", 90)
js("document.getElementById('dshr-onboarding-later')?.click(); true"); time.sleep(0.5)
js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true"); time.sleep(0.8)
def addr(rel):
    return js("window.__dshrFileSidebar.fileAddressFor(" + json.dumps(sid) + ", " + json.dumps(cwd) + ", " + json.dumps(rel) + ")")
def openrel(rel):
    js("window.__nextShellContext.get('sidebarRight').openResource(" + json.dumps(addr(rel)) + ", {replaceTab:true}); true")
out = {"session": sid}
# 1) directory inside the session workspace
openrel("r2")
wait("document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/not-regular-file'", "dir error")
out["directory_state"] = json.loads(js("""JSON.stringify({
  code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
  openFiles: !!document.querySelector('[data-document-open-files]'),
  retry: !!document.querySelector('[data-document-retry]'),
  text: document.querySelector('[data-document-error]')?.textContent || ''})"""))
shot("round2-directory-state")
if out["directory_state"]["openFiles"]:
    js("document.querySelector('[data-document-open-files]').click(); true")
    wait("!!document.querySelector('[data-files-page] [data-files-root]')", "files page")
    wait("[...document.querySelectorAll('[data-files-page] [data-tree-entry]')].some(e => e.dataset.treeEntry.split('/').pop() === 'notes.md')", "rooted tree")
    out["handoff_state"] = json.loads(js("""JSON.stringify({
      root: document.querySelector('[data-files-root]')?.title || '',
      activeKind: document.querySelector('[data-tab-id][aria-selected=true]')?.dataset.tabKind || '',
      entries: [...document.querySelectorAll('[data-files-page] [data-tree-entry]')].map(e => e.dataset.treeEntry.split('/').pop())})"""))
    shot("round2-files-page-after-handoff")
# 2) directory outside the session workspace
openrel("/tmp/v1-outside-r2")
wait("document.querySelector('[data-document-error]')?.dataset.errorCode === 'workspace-file/outside-workspace'", "outside error")
out["outside_state"] = json.loads(js("""JSON.stringify({
  code: document.querySelector('[data-document-error]')?.dataset.errorCode || '',
  openFiles: !!document.querySelector('[data-document-open-files]'),
  retry: !!document.querySelector('[data-document-retry]'),
  text: (document.querySelector('[data-document-error]')?.textContent || '').slice(0,120)})"""))
shot("round2-outside-workspace")
json.dump(out, open(HERE / "handoff-probe.json", "w"), ensure_ascii=False, indent=1)
print(json.dumps(out, ensure_ascii=False, indent=1))
