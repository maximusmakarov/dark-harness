#!/bin/sh
# Lists the live tool registry of a Dark Harness server.
# usage: probe_tools.sh <home> <token> [extra serve args...]
# Starts `dshr serve` in the background, waits for the listening line, queries
# GET /v1/tools and stops the server. No tool is invoked.
set -eu
HOME_DIR=$1; TOKEN=$2; shift 2
BIN=${DSHR_BIN:-target/debug/dshr}
OUT=$(mktemp -t dshr-tools-probe.XXXXXX)
DSH_HOME="$HOME_DIR" "$BIN" serve --home "$HOME_DIR" --profile default \
  --port 0 --token "$TOKEN" "$@" >"$OUT.log" 2>"$OUT.err" &
PID=$!
trap 'kill "$PID" 2>/dev/null || true' EXIT
for i in $(seq 1 240); do grep -q listening "$OUT.log" 2>/dev/null && break; sleep 0.25; done
PORT=$(grep -ho '127\.0\.0\.1:[0-9]*' "$OUT.log" | head -1 | cut -d: -f2)
curl -fsS -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$PORT/v1/tools" >"$OUT.json"
python3 - "$OUT.json" <<'PY'
import json, sys
tools = json.load(open(sys.argv[1], encoding="utf-8"))["tools"]
for tool in sorted(tools, key=lambda item: item["name"]):
    print(tool["name"])
print("total=%d" % len(tools), file=sys.stderr)
PY
rm -f "$OUT.log" "$OUT.err"
