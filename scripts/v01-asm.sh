#!/bin/bash
# V-01: disassemble each kernel from the benchmark binary and count scalar vs vector FP instructions.
set -euo pipefail
out=results/V-01/asm; mkdir -p $out
objdump -d --no-show-raw-insn target/release/kernels > $out/../kernels_full.dis
for f in l2sq_scalar dot_scalar l2sq_auto dot_auto l2sq_neon dot_neon; do
  awk -v f="$f" '/^[0-9a-f]+ <.*>:$/ {p = index($0, "kernels") && index($0, f "17h")} p' $out/../kernels_full.dis > $out/$f.s
  printf "%-12s instrs=%-4s vector_fp(.4s)=%-3s scalar_fp(s-reg fadd/fsub/fmadd)=%s\n" $f \
    $(grep -cE '^[0-9a-f]+:' $out/$f.s) \
    $(grep -cE 'f(add|sub|mul|mla)\.4s|f(add|sub|mul|mla)\s+v[0-9]+\.4s' $out/$f.s) \
    $(grep -cE 'f(add|sub|madd)\s+s[0-9]+' $out/$f.s)
done
rm $out/../kernels_full.dis
