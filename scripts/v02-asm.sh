#!/bin/bash
# V-02: list the calls made by `direct` and `TopK::next` in the volcano binary (is the top-k heap inlined in both?).
set -euo pipefail
objdump -d --no-show-raw-insn target/release/volcano > results/V-02/volcano.dis
for f in volcano6direct 'TopK$u20$as$u20$nanovec..exec..volcano..Operator$GT$4next'; do
  echo "== $f"
  awk -v f="$f" '/^[0-9a-f]+ <.*>:$/ {p = index($0, f) > 0} p' results/V-02/volcano.dis | grep -E '[[:space:]]blr?[[:space:]]' | sed -E 's/^ *[0-9a-f]+:[[:space:]]+//; s/0x[0-9a-f]+ //' | sort | uniq -c
done
rm results/V-02/volcano.dis
