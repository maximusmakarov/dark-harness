#!/bin/sh
# R2 deterministic tool invocation: builds a two-call cassette for `dshr serve --cassette`.
# usage: make_cassette.sh <tool> '<args-json>' <out.json>
python3 - "$1" "$2" "$3" <<'PY'
import json, sys
tool, args, out = sys.argv[1], json.loads(sys.argv[2]), sys.argv[3]
cassette = {"model": "deepseek-flash", "calls": [
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "tool_use_start", "index": 0, "id": "call_r2", "name": tool},
   {"type": "tool_input_delta", "index": 0, "json": json.dumps(args)},
   {"type": "done", "stop_reason": "tool_use"}],
  [{"type": "start", "model": "deepseek-flash"},
   {"type": "text_delta", "text": "R2 done"},
   {"type": "done", "stop_reason": "end_turn"}],
]}
with open(out, "w", encoding="utf-8") as fh:
    json.dump(cassette, fh, ensure_ascii=False)
PY
