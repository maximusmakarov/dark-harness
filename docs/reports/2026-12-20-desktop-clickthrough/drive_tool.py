import json, pathlib, sys, time, urllib.request
base, token, home, workdir = sys.argv[1:5]
access = sys.argv[5] if len(sys.argv) > 5 else None

def req(method, path, body=None):
    request = urllib.request.Request(
        base + path, method=method,
        headers={"Authorization": "Bearer " + token, "Content-Type": "application/json"},
        data=None if body is None else json.dumps(body).encode())
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)

sid = req("POST", "/v1/sessions", {"cwd": workdir})["session"]["id"]
body = {"prompt": "r2 cassette"}
if access:
    body["access"] = access
if access == "danger_full":
    body["acknowledge"] = "full-access"
req("POST", f"/v1/sessions/{sid}/turns", body)
journal = pathlib.Path(home) / "sessions" / sid / "session.v1.jsonl"
deadline = time.time() + 30
while time.time() < deadline:
    if journal.exists():
        rows = [json.loads(line) for line in journal.read_text(encoding="utf-8").splitlines() if line.strip()]
        results = [row for row in rows if row.get("type") == "tool_result"]
        if results:
            print(json.dumps(results, ensure_ascii=False))
            sys.exit(0)
    time.sleep(0.2)
print("TIMEOUT", journal)
sys.exit(2)
