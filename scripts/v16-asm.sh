#!/bin/bash
# V-16: disassemble l2sq_u8 and V-01's l2sq_neon from the sq binary and count their instructions; then check that
# every search path calls its row kernel through a pointer (blr), with no direct call and no inlined kernel.
set -euo pipefail
out=results/V-16/asm; mkdir -p $out
objdump -d --no-show-raw-insn target/release/sq > $out/../sq_full.dis
for sym in 2sq7l2sq_u8 7kernels9l2sq_neon; do
  f=${sym#*[0-9][a-z]*[0-9]}
  awk -v s="$sym" '/^[0-9a-f]+ <.*>:$/ {p = index($0, s "17h")} p' $out/../sq_full.dis > $out/$f.s
  printf "%-10s instrs=%-4s q_loads(ldr/ldp q)=%-3s uabd=%-2s umull/umull2=%-2s uadalp=%-2s fsub.4s=%-2s fmla.4s=%s\n" $f \
    $(grep -cE '^[0-9a-f]+:' $out/$f.s) $(grep -cE '\s(ldr|ldp)\s+q' $out/$f.s) $(grep -c 'uabd\.16b' $out/$f.s) \
    $(grep -cE 'umull2?\.8h' $out/$f.s) $(grep -c 'uadalp\.4s' $out/$f.s) $(grep -c 'fsub\.4s' $out/$f.s) $(grep -c 'fmla\.4s' $out/$f.s)
done
echo "# search paths: indirect calls (blr), direct calls to a kernel, kernel instructions inlined (uabd/fmla)"
awk '/^[0-9a-f]+ <.*>:$/ {name = $2} /^[0-9a-f]+:/ {n[name]++} /blr/ {b[name]++} /\tbl\t.*l2sq_(u8|neon)/ {c[name]++}
     /uabd|fmla/ {v[name]++}
     END {for (f in n) if (f ~ /3Ivf6search17h|IvfSq86search|11search_rows|4Hnsw6search17h|4Hnsw6greedy|11hnsw_search/)
       printf "%-28s instrs=%-5d blr=%-2d direct_kernel_calls=%d inlined_kernel_ops=%d\n", f, n[f], b[f], c[f], v[f]}' \
  $out/../sq_full.dis | perl -pe 's{<__ZN7nanovec(\w+?)17h[0-9a-f]+E>:}{my ($s, @p) = ($1); push @p, substr($s, 0, $1, "") while $s =~ s/^(\d+)//; join "::", @p}e' | sort
awk '/^[0-9a-f]+ <.*>:$/ {name = $2} /\tbl\t.*11search_rows/ && name ~ /11hnsw_search/ {print "# sq::hnsw_search calls Hnsw::search_rows (the u8 instance)"}' $out/../sq_full.dis
rm $out/../sq_full.dis
