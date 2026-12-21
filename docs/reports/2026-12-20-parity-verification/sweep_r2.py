#!/usr/bin/env python3
"""V1 R2 automatic tool sweep: one cassette-driven tool call per registered tool.

Usage: sweep_r2.py <tools.json from GET /v1/tools> <home> <workdir> <out.json>
Starts target/debug/dshr serve --cassette, creates one session per tool,
posts one turn with access=danger_full, waits for tool_result in the journal.

Only V1 evidence tooling; no product code. No secret is printed or stored.
"""
import json, os, shutil, signal, subprocess, sys, time, urllib.request, pathlib

TOOLS_JSON, HOME, WORKDIR, OUT = sys.argv[1:5]
OUT = os.path.abspath(OUT); HOME = os.path.abspath(HOME); WORKDIR = os.path.abspath(WORKDIR)
BIN = os.path.abspath(os.environ.get("DSHR_BIN", "target/debug/dshr"))
TOKEN = "v1-sweep-token"
tools = json.load(open(TOOLS_JSON))["tools"]
by_name = {t["name"]: t for t in tools}

# ask_user blocks on a Question event; covered separately (CUA / question flow).
# memory_cleanup has no properties and would really delete duplicate memories
# (L3 side-effect policy: not executed with valid args).
EXCLUDE = {"ask_user", "mcp__memory-service__memory_cleanup"}
# Optional properties typed wrong on purpose: local registry validation rejects
# the call before the MCP server runs; no real mutation is attempted.
INVALID_ARGS = {
    "mcp__memory-service__memory_delete": {"content_hash": 123},
    "mcp__memory-service__memory_distill": {"batch_size": "x"},
    "mcp__project-knowledge__collect_tests": {"contains": 123},
    "mcp__postgres-redos03__query": {"sql": 123},
    "mcp__postgres-redos08__query": {"sql": 123},
    "mcp__tla__tla_run": {"timeout": "x"},
}
TOOL_TIMEOUT = float(os.environ.get("SWEEP_TIMEOUT", "60"))

names = [t["name"] for t in tools]
order = [n for n in names if n not in EXCLUDE]
calls = []
for name in order:
    args = INVALID_ARGS.get(name, {})
    calls.append([
        {"type": "start", "model": "deepseek-flash"},
        {"type": "tool_use_start", "index": 0, "id": "call_r2", "name": name},
        {"type": "tool_input_delta", "index": 0, "json": json.dumps(args)},
        {"type": "done", "stop_reason": "tool_use"},
    ])
    calls.append([
        {"type": "start", "model": "deepseek-flash"},
        {"type": "text_delta", "text": "R2 sweep done"},
        {"type": "done", "stop_reason": "end_turn"},
    ])
cassette_path = os.path.join(os.path.dirname(OUT), "sweep-cassette.json")
with open(cassette_path, "w", encoding="utf-8") as fh:
    json.dump({"model": "deepseek-flash", "calls": calls}, fh)

log_path = os.path.join(os.path.dirname(OUT), "sweep-serve.log")
err_path = os.path.join(os.path.dirname(OUT), "sweep-serve.err")
log = open(log_path, "w")
err = open(err_path, "w")
env = dict(os.environ)
env["DSH_HOME"] = HOME
env["DSH_PROFILE"] = "default"
proc = subprocess.Popen(
    [BIN, "serve", "--home", HOME, "--profile", "default", "--port", "0",
     "--token", TOKEN, "--cassette", cassette_path],
    cwd=WORKDIR, stdout=log, stderr=err, env=env)
base = None
deadline = time.time() + 90
while time.time() < deadline:
    text = open(log_path, errors="ignore").read()
    if "listening" in text:
        hostport = [w for w in text.split() if "127.0.0.1:" in w][0].strip().split("//")[-1]
        base = "http://" + hostport
        break
    if proc.poll() is not None:
        break
    time.sleep(0.25)
if not base:
    print("server did not start", open(err_path, errors="ignore").read()[-2000:])
    proc.kill(); sys.exit(2)


def req(method, path, body=None, timeout=30):
    request = urllib.request.Request(
        base + path, method=method,
        headers={"Authorization": "Bearer " + TOKEN, "Content-Type": "application/json"},
        data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


results = []
started = time.time()
for idx, name in enumerate(order):
    try:
        sid = req("POST", "/v1/sessions", {"cwd": WORKDIR})["session"]["id"]
        req("POST", f"/v1/sessions/{sid}/turns",
            {"prompt": "r2 sweep", "access": "danger_full", "acknowledge": "full-access"})
        journal = pathlib.Path(HOME) / "sessions" / sid / "session.v1.jsonl"
        row = None
        end = time.time() + TOOL_TIMEOUT
        while time.time() < end:
            if journal.exists():
                for line in journal.read_text(encoding="utf-8").splitlines():
                    if not line.strip():
                        continue
                    try:
                        rec = json.loads(line)
                    except Exception:
                        continue
                    if rec.get("type") == "tool_result" and rec.get("name") == name:
                        row = rec
                        break
            if row:
                break
            time.sleep(0.1)
        if row is None:
            try:
                req("POST", f"/v1/sessions/{sid}/cancel")
            except Exception:
                pass
            results.append({"name": name, "status": "TIMEOUT", "is_error": None,
                            "content_prefix": ""})
            print("TIMEOUT", name, flush=True)
        else:
            results.append({
                "name": name, "status": "DONE",
                "is_error": bool(row.get("is_error")),
                "content_prefix": str(row.get("content", ""))[:240],
            })
        try:
            req("DELETE", f"/v1/sessions/{sid}")
        except Exception:
            pass
    except Exception as exc:
        results.append({"name": name, "status": "ERROR", "error": str(exc)[:200]})
        print("ERROR", name, exc, flush=True)
    if (idx + 1) % 25 == 0:
        print("progress", idx + 1, "/", len(order), flush=True)

try:
    proc.send_signal(signal.SIGTERM)
    proc.wait(timeout=5)
except Exception:
    proc.kill()
summary = {
    "tools_total": len(names), "invoked": len(order), "excluded": sorted(EXCLUDE),
    "invalid_args_forced": sorted(INVALID_ARGS),
    "done": sum(1 for r in results if r["status"] == "DONE"),
    "timeouts": [r["name"] for r in results if r["status"] == "TIMEOUT"],
    "errors": [r["name"] for r in results if r["status"] == "ERROR"],
    "is_error_true": sum(1 for r in results if r.get("is_error")),
    "is_error_false": sum(1 for r in results if r.get("status") == "DONE" and not r.get("is_error")),
    "elapsed_seconds": round(time.time() - started, 1),
    "results": results,
}
with open(OUT, "w", encoding="utf-8") as fh:
    json.dump(summary, fh, ensure_ascii=False, indent=1)
print(json.dumps({k: summary[k] for k in summary if k != "results"}, ensure_ascii=False))
