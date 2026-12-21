# Shared JDK/tla2tools lookup for run_tlc.sh and run_negative.sh.
# shellcheck shell=bash
root="${root:-$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)}"
jar="${TLA2TOOLS_JAR:-}"
if [ -z "$jar" ]; then
  for candidate in \
    "$root/tools/tla2tools.jar" \
    "$HOME/.local/share/tla2tools/tla2tools.jar" \
    "/Users/maksim/Orlan/run-test/tools/tla2tools.jar" \
    "$(command -v tla2tools.jar 2>/dev/null || true)"; do
    if [ -n "$candidate" ] && [ -f "$candidate" ]; then jar="$candidate"; break; fi
  done
fi
if [ -z "$jar" ]; then
  echo "tla2tools.jar not found; set TLA2TOOLS_JAR" >&2
  exit 2
fi
java="${JAVA_HOME:+$JAVA_HOME/bin/java}"
if [ -z "$java" ]; then
  if [ -x /opt/homebrew/opt/openjdk@21/bin/java ]; then
    java=/opt/homebrew/opt/openjdk@21/bin/java
  elif command -v java >/dev/null 2>&1; then
    java=java
  else
    echo "java not found; install a JDK 17+ or set JAVA_HOME" >&2
    exit 2
  fi
fi
