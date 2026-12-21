#!/usr/bin/env python3
"""V1 independent probe: special-character file addresses + duplicate basenames (R1 A-01/A-02)."""
import importlib.util, json, re, subprocess, tempfile, time, urllib.request, base64
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("we", ROOT / "scripts" / "web-e2e.py")
we = importlib.util.module_from_spec(spec); spec.loader.exec_module(we)
smoke = we.load_smoke()
HERE = Path(__file__).resolve().parent; OUT = HERE / "screens"; OUT.mkdir(exist_ok=True)
ps = subprocess.check_output(["ps", "ax", "-o", "command="], text=True)
line = [l for l in ps.splitlines() if "--home /tmp/v1cua-home" in l and " serve " in l and "--token" in l][0]
port = re.search(r"--port (\d+)", line).group(1); TOKEN = re.search(r"--token (\S+)", line).group(1)
BASE = f"http://127.0.0.1:{port}"
r = urllib.request.Request(BASE + "/v1/sessions", method="POST", headers={"Authorization": f"Bearer {TOKEN}", "Content-Type": "application/json"}, data=json.dumps({"cwd": "/tmp/v1fixture"}).encode())
sid = json.load(urllib.request.urlopen(r, timeout=30))["session"]["id"]
cp = smoke.free_port(); prof = Path(tempfile.mkdtemp(prefix="v1-special-"))
chrome = smoke.start_chrome(smoke.chrome_binary(), cp, prof); dt = smoke.DevTools(smoke.page_target(cp))
def js(e): return we.evaluate(smoke, dt, e)
def wait(e, t=20): smoke.wait_until(lambda: js(e), timeout=t, label=e[:50])
def shot(n):
    (OUT / f"{n}.png").write_bytes(base64.b64decode(dt.call("Page.captureScreenshot", {"format": "png"})["data"]))
dt.call("Page.navigate", {"url": f"{BASE}/?token={TOKEN}"})
wait("document.getElementById('next-official-shell')?.dataset.nextShell === 'ready'", 90)
js("document.getElementById('dshr-onboarding-later')?.click(); true"); time.sleep(0.5)
js("window.__nextShellContext.get('uiWorkspace').openSession(" + json.dumps(sid) + "); true"); time.sleep(0.8)
out = {"session": sid, "addresses": {}, "tabs": {}}
def addr(rel): return js("window.__dshrFileSidebar.fileAddressFor(" + json.dumps(sid) + ", " + json.dumps("/tmp/v1fixture") + ", " + json.dumps(rel) + ")")
def openrel(rel, replace=True):
    a = addr(rel); opt = ", {replaceTab:true}" if replace else ""
    js("window.__nextShellContext.get('sidebarRight').openResource(" + json.dumps(a) + opt + "); true"); return a
for key, rel, sel in [("special", "r2/special/a #b?.txt", '[data-document-preview="text"]'),
                      ("cyrillic", "r2/special/файл.txt", '[data-document-preview="text"]')]:
    a = openrel(rel); out["addresses"][key] = a; wait("!!document.querySelector(" + json.dumps(sel) + ")", 20); time.sleep(0.6)
    shot("special-" + key)
    out["tabs"][key] = js("JSON.stringify([...document.querySelectorAll('[data-tab-id]')].map(e => e.innerText.trim()))")
# two files with the same basename in different directories -> two tabs
a1 = openrel("r2/a/same.md", replace=False); wait("!!document.querySelector('[data-document-preview=\"markdown\"]')", 20); time.sleep(0.5)
a2 = openrel("r2/b/same.md", replace=False); time.sleep(1.0)
out["addresses"]["same_a"] = a1; out["addresses"]["same_b"] = a2
out["same_basename_tabs"] = js("JSON.stringify([...document.querySelectorAll('[data-tab-id]')].map(e => e.innerText.trim()))")
out["same_basename_body"] = js("(document.querySelector('[data-markdown-body]')?.innerText || '').slice(0,80)")
shot("special-same-basename-b")
# directory address -> not-regular-file state or handoff
a3 = openrel("r2"); out["addresses"]["directory"] = a3; time.sleep(1.2)
out["directory_state"] = js("JSON.stringify({error:document.querySelector('[data-document-error]')?.dataset.errorCode||null, text:(document.querySelector('[data-document-preview-root]')?.innerText||'').slice(0,160), filesPage:!!document.querySelector('[data-sidebar-files-page], [data-files-page]')})")
shot("special-directory")
print(json.dumps(out, ensure_ascii=False, indent=1))
json.dump(out, open(HERE / "special-paths.json", "w"), ensure_ascii=False, indent=1)
