#!/usr/bin/env python3
"""V1 independent Full access / approval probe (R2 FA-01..FA-09 subset).

Runs one scenario per server start with a deterministic cassette and a thread
that reads the session SSE stream (approval/question events). Evidence output
contains no secrets and trims tool contents.

usage: policy_probe.py <home> <workdir> <out.json>
"""
import json, os, signal, subprocess, sys, threading, time, urllib.request, pathlib

HOME, WORKDIR, OUT = map(os.path.abspath, sys.argv[1:4])
BIN = os.path.abspath(os.environ.get("DSHR_BIN", "target/debug/dshr"))
TOKEN = "v1-policy-token"
TMP = os.path.dirname(OUT)

SCENARIOS = [
    {"id": "FA-01", "desc": "Full access + MCP jira_search_jql: no approval, tool executes",
     "tool": "mcp__atlassian-internal__jira_search_jql",
     "args": {"jql": "project is not EMPTY ORDER BY created DESC", "limit": 1},
     "access": "danger_full", "wait": 25, "expect": "result"},
    {"id": "FA-02", "desc": "Full access + unknown name: policy Allow, registry error",
     "tool": "definitely_unknown_r2_tool", "args": {},
     "access": "danger_full", "wait": 8, "expect": "result"},
    {"id": "FA-06", "desc": "Workspace write + MCP: approval event, no result until resolved",
     "tool": "mcp__atlassian-internal__jira_search_jql",
     "args": {"jql": "project is not EMPTY ORDER BY created DESC", "limit": 1},
     "access": "workspace_write", "wait": 4, "expect": "approval"},
    {"id": "FA-09", "desc": "Read-only access + MCP: denied without approval",
     "tool": "mcp__atlassian-internal__jira_search_jql",
     "args": {"jql": "project is not EMPTY ORDER BY created DESC", "limit": 1},
     "access": "read_only", "wait": 8, "expect": "result"},
    {"id": "FA-03", "desc": "Full access + bash: no approval",
     "tool": "bash", "args": {"command": "echo v1-full-access-ok"},
     "access": "danger_full", "wait": 8, "expect": "result"},
    {"id": "FA-08", "desc": "Workspace write + bash: approval event",
     "tool": "bash", "args": {"command": "echo v1-workspace-write"},
     "access": "workspace_write", "wait": 4, "expect": "approval"},
]


def cassette_for(tool, args):
    return {"model": "deepseek-flash", "calls": [
        [{"type": "start", "model": "deepseek-flash"},
         {"type": "tool_use_start", "index": 0, "id": "call_v1", "name": tool},
         {"type": "tool_input_delta", "index": 0, "json": json.dumps(args)},
         {"type": "done", "stop_reason": "tool_use"}],
        [{"type": "start", "model": "deepseek-flash"},
         {"type": "text_delta", "text": "V1 probe done"},
         {"type": "done", "stop_reason": "end_turn"}],
    ]}


def req(base, method, path, body=None, timeout=20):
    request = urllib.request.Request(
        base + path, method=method,
        headers={"Authorization": "Bearer " + TOKEN, "Content-Type": "application/json"},
        data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


results = []
for sc in SCENARIOS:
    cassette = os.path.join(TMP, f"policy-{sc['id']}-cassette.json")
    json.dump(cassette_for(sc["tool"], sc["args"]), open(cassette, "w"))
    log_path = os.path.join(TMP, f"policy-{sc['id']}-serve.log")
    err_path = os.path.join(TMP, f"policy-{sc['id']}-serve.err")
    log = open(log_path, "w"); err = open(err_path, "w")
    env = dict(os.environ); env["DSH_HOME"] = HOME; env["DSH_PROFILE"] = "default"
    proc = subprocess.Popen(
        [BIN, "serve", "--home", HOME, "--profile", "default", "--port", "0",
         "--token", TOKEN, "--cassette", cassette],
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
        results.append({"id": sc["id"], "status": "ERROR", "error": "server did not start",
                        "stderr_tail": open(err_path, errors="ignore").read()[-400:]})
        proc.kill(); continue
    try:
        sid = req(base, "POST", "/v1/sessions", {"cwd": WORKDIR})["session"]["id"]
        events = []
        stop = threading.Event()
        def reader():
            try:
                r = urllib.request.Request(base + f"/v1/sessions/{sid}/events",
                                           headers={"Authorization": "Bearer " + TOKEN})
                with urllib.request.urlopen(r, timeout=sc["wait"] + 5) as resp:
                    etype = None
                    for raw in resp:
                        if stop.is_set():
                            break
                        line = raw.decode("utf-8", "replace").rstrip("\n")
                        if line.startswith("event:"):
                            etype = line[6:].strip()
                        elif line.startswith("data:"):
                            try:
                                data = json.loads(line[5:].strip())
                            except Exception:
                                continue
                            t = data.get("type") or etype or ""
                            if t in ("approval", "question", "tool_start", "tool_end",
                                     "done", "cancelled", "error"):
                                keep = {k: data.get(k) for k in
                                        ("type", "id", "tool", "name", "ok", "reason", "summary") if k in data}
                                events.append(keep)
            except Exception:
                pass
        th = threading.Thread(target=reader, daemon=True); th.start()
        time.sleep(0.3)
        body = {"prompt": "v1 policy probe"}
        if sc["access"]:
            body["access"] = sc["access"]
        if sc["access"] == "danger_full":
            body["acknowledge"] = "full-access"
        try:
            req(base, "POST", f"/v1/sessions/{sid}/turns", body)
        except urllib.error.HTTPError as exc:
            results.append({"id": sc["id"], "status": "HTTP_ERROR", "http": exc.code})
            stop.set(); proc.terminate(); proc.wait(timeout=5); continue
        journal = pathlib.Path(HOME) / "sessions" / sid / "session.v1.jsonl"
        got = None
        end = time.time() + sc["wait"]
        while time.time() < end:
            if journal.exists():
                for line in journal.read_text(encoding="utf-8").splitlines():
                    if not line.strip():
                        continue
                    try:
                        rec = json.loads(line)
                    except Exception:
                        continue
                    if rec.get("type") == "tool_result" and rec.get("name") == sc["tool"]:
                        got = rec
                        break
            if got:
                break
            time.sleep(0.1)
        cancelled = False
        if got is None:
            try:
                req(base, "POST", f"/v1/sessions/{sid}/cancel"); cancelled = True
            except Exception:
                pass
        time.sleep(0.5)
        stop.set()
        approvals = [e for e in events if e.get("type") == "approval"]
        questions = [e for e in events if e.get("type") == "question"]
        if got is not None:
            content = str(got.get("content", ""))
            results.append({
                "id": sc["id"], "desc": sc["desc"], "access": sc["access"], "tool": sc["tool"],
                "status": "RESULT", "is_error": bool(got.get("is_error")),
                "content_len": len(content),
                "content_prefix": content[:180] if (got.get("is_error") and
                    ("unknown tool" in content or "read-only" in content or "denied" in content)) else "",
                "approval_events": len(approvals), "question_events": len(questions),
                "events": events[:20], "cancelled_after": cancelled,
            })
        else:
            results.append({
                "id": sc["id"], "desc": sc["desc"], "access": sc["access"], "tool": sc["tool"],
                "status": "NO_RESULT_WAITING", "is_error": None,
                "approval_events": len(approvals), "question_events": len(questions),
                "events": events[:20], "cancelled_after": cancelled,
            })
    except Exception as exc:
        results.append({"id": sc["id"], "status": "ERROR", "error": str(exc)[:300]})
    finally:
        try:
            proc.send_signal(signal.SIGTERM); proc.wait(timeout=5)
        except Exception:
            proc.kill()
    print(sc["id"], results[-1].get("status"), "approvals=", results[-1].get("approval_events"), flush=True)

json.dump(results, open(OUT, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
