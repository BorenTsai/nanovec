#!/bin/bash
# V-20: disassemble every instance of the four predicate primitives from the filter binary and count branches.
# Counts include each loop's back edge and bounds checks; the .s files show which branch, if any, tests the data.
set -euo pipefail
out=results/V-20/asm; mkdir -p $out
objdump -d --no-show-raw-insn target/release/filter > $out/../filter_full.dis
for f in select_branchy select_branchless bitmap_branchy bitmap_branchless; do
  awk -v s="6filter${#f}${f}17h" '/^[0-9a-f]+ <.*>:$/ {p = index($0, s)} p' $out/../filter_full.dis > $out/$f.s
  printf "%-18s instances=%-2s instrs=%-4s cond_branches(b.cc/cbz/cbnz/tbz/tbnz)=%-3s cond_selects(csel/cset/cinc)=%s\n" $f \
    $(grep -cE '^[0-9a-f]+ <' $out/$f.s) $(grep -cE '^[0-9a-f]+:' $out/$f.s) \
    $(grep -cE '\s(b\.[a-z]{2}|cbn?z|tbn?z)\s' $out/$f.s) $(grep -cE '\s(csel|cset|csetm|csinc|cinc)\s' $out/$f.s)
done
rm $out/../filter_full.dis
