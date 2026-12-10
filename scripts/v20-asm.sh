#!/bin/bash
# V-20: disassemble every instance of the four predicate primitives from the filter binary and count branches;
# then check that V-20's scans and V-14's access patterns call the kernel through a pointer.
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
echo "# kernel calls: indirect (blr), direct to a kernel, and kernel ops inlined (fmla/fsub.4s), in V-20's scans and V-14's patterns"
objdump -d --no-show-raw-insn target/release/access > $out/../access_full.dis
cat $out/../filter_full.dis $out/../access_full.dis | awk '/^[0-9a-f]+ <.*>:$/ {name = $2} /^[0-9a-f]+:/ {n[name]++} /\tblr\t/ {b[name]++}
  /\tbl\t.*l2sq_(neon|scalar)/ {c[name]++} /fmla|fsub\.4s/ {v[name]++}
  END {for (f in n) if (f ~ /6filter(11scan_selvec|11scan_bitmap|20scan_selvec_touching)17h|6access(10contiguous|6random|9dependent)17h/)
    printf "%-60s instrs=%-4d blr=%d direct_kernel_calls=%d inlined_kernel_ops=%d\n", f, n[f], b[f], c[f], v[f]}' | sort
rm $out/../filter_full.dis $out/../access_full.dis
