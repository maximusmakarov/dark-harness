#!/usr/bin/env python3
"""V1 R2 BC-10 probe: ask_user question -> POST answer -> tool_result (safe-mode server)."""
import json, os, subprocess, threading, time, urllib.request, pathlib
ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = pathlib.Path(__file__).resolve().parent
HOME = "/tmp/v1-ask-home"
work = "/tmp/v1fixture"
os.makedirs(HOME, exist_ok=True)
cassette = "/tmp/v1-ask-cassette.json"
toolcall = {"question": "Which R2 option?", "options": ["A", "B"]}
json.dump({"model": "deepseek-flash", "calls": [
    [{"type": "start", "model": "deepseek-flash"},
     {"type": "tool_use_start", "index": 0, "id": "call_ask", "name": "ask_user"},
     {"type": "tool_input_delta", "index": 0, "json": json.dumps(toolcall)},
     {"type": "done", "stop_reason": "tool_use"}],
    [{"type": "start", "model": "deepseek-flash"},
     {"type": "text_delta", "text": "Answered."},
     {"type": "done", "stop_reason": "end_turn"}]]}, open(cassette, "w"))
log = open("/tmp/v1-ask-serve.log", "w"); err = open("/tmp/v1-ask-serve.err", "w")
env = dict(os.environ); env["DSH_HOME"] = HOME
proc = subprocess.Popen([str(ROOT / "target/debug/dshr"), "serve", "--home", HOME, "--profile", "default",
                         "--port", "0", "--token", "v1-ask-token", "--cassette", cassette, "--safe-mode"],
                        cwd=work, stdout=log, stderr=err, env=env)
base = None
for _ in range(240):
    text = open("/tmp/v1-ask-serve.log", errors="ignore").read()
    if "listening" in text:
        hp = [w for w in text.split() if "127.0.0.1:" in w][0].strip().split("//")[-1]
        base = "http://" + hp; break
    time.sleep(0.25)
assert base, open("/tmp/v1-ask-serve.err", errors="ignore").read()[-300:]
def req(method, path, body=None):
    r = urllib.request.Request(base + path, method=method, headers={"Authorization": "Bearer v1-ask-token", "Content-Type": "application/json"}, data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(r, timeout=20) as resp: return json.load(resp)
sid = req("POST", "/v1/sessions", {"cwd": work})["session"]["id"]
seen = []
def reader():
    try:
        r = urllib.request.Request(base + f"/v1/sessions/{sid}/events", headers={"Authorization": "Bearer v1-ask-token"})
        with urllib.request.urlopen(r, timeout=30) as resp:
            for raw in resp:
                line = raw.decode("utf-8", "replace").strip()
                if line.startswith("data:"):
                    try: data = json.loads(line[5:].strip())
                    except Exception: continue
                    if data.get("type") in ("question", "tool_end", "done", "error"):
                        seen.append(data)
    except Exception: pass
threading.Thread(target=reader, daemon=True).start(); time.sleep(0.4)
req("POST", f"/v1/sessions/{sid}/turns", {"prompt": "v1 ask", "access": "danger_full", "acknowledge": "full-access"})
q = None
for _ in range(100):
    q = next((e for e in seen if e.get("type") == "question"), None)
    if q: break
    time.sleep(0.1)
assert q, "no question event"
req("POST", f"/v1/sessions/{sid}/questions/{q['id']}", {"answer": "B"})
journal = pathlib.Path(HOME) / "sessions" / sid / "session.v1.jsonl"
row = None
for _ in range(100):
    if journal.exists():
        for line in journal.read_text(encoding="utf-8").splitlines():
            try: rec = json.loads(line)
            except Exception: continue
            if rec.get("type") == "tool_result" and rec.get("name") == "ask_user": row = rec; break
    if row: break
    time.sleep(0.1)
time.sleep(0.5)
res = {"question_event": {k: q.get(k) for k in ("type", "id", "question", "options")},
       "tool_result": None if row is None else {"name": row.get("name"), "is_error": row.get("is_error"), "content": row.get("content")},
       "done_seen": any(e.get("type") == "done" for e in seen)}
json.dump(res, open(OUT / "ask-user.json", "w"), ensure_ascii=False, indent=1)
print(json.dumps(res, ensure_ascii=False)[:500])
proc.terminate(); proc.wait(timeout=5)
