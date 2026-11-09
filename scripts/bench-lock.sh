#!/bin/bash
# Serialize timed benchmarks on this machine. Usage: scripts/bench-lock.sh <cmd...>
LOCK="$(cd "$(dirname "$0")/.." && pwd)/.bench.lock"  # repo-local: TMPDIR differs per agent
waited=0
until mkdir "$LOCK" 2>/dev/null; do
  if [ $(( $(date +%s) - $(stat -f %m "$LOCK" 2>/dev/null || date +%s) )) -gt 600 ]; then rmdir "$LOCK" 2>/dev/null; fi
  sleep 1; waited=$((waited+1))
done
trap 'rmdir "$LOCK" 2>/dev/null' EXIT INT TERM
echo "[bench-lock] acquired after ${waited}s" >&2
"$@"
