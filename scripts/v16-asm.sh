#!/bin/bash
# V-16: disassemble l2sq_u8 and V-01's l2sq_neon from the sq benchmark binary; count loads and NEON arithmetic.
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
rm $out/../sq_full.dis
