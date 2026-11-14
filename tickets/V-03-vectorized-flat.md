# V-03: vectorized (pull, batch at a time) engine + Flat search
Status: in-review | Milestone: M1 | Depends on: V-02

## Question
How much faster is batch-at-a-time pull execution than volcano on the same plan, and why?

## Refined
- `src/exec/vectorized.rs`: `fn next_batch(&mut self) -> Option<Batch>`. A `Batch` is a contiguous block of vectors plus ids, and distances are computed as a column. Batch size is a runtime parameter.
- The same plan and kernels as V-02. Batch size 1 should behave close to volcano; show this as a sanity check.
- Batch-size sweep: 1, 16, 256, 1024, 4096, 16384, 65536. Compare against cache sizes: P-core L1d 128 KiB, L2 ~6 MiB effective (T-01). One SIFT vector is 512 B.

## Acceptance criteria
- [x] recall@10 = 1.0
- [x] Batch-size sweep at 100K and 1M, with the optimum explained using cache sizes
- [x] Speedup over V-02 per rung, split into kernel effect vs execution-model effect

## Work log
- 2026-11-10 (untimed; the machine is on battery with Low Power Mode on):
  - **Engine.** `src/exec/vectorized.rs`: `Scan` and `Distance` as boxed `BatchOperator`s, `Batch { first_id, rows, dist }` with the distance column in an operator-owned buffer, and `search(base, q, kernel, k, batch)`. It reuses `kernels::*` and `volcano::push_topk`; notes are in `src/exec/NOTES.md`.
  - **Tests.** `flat_matches_brute_force_at_any_batch_size`: ids equal `data::topk` for batch ∈ {1, 7 (non-divisor of 200), 50, 200, 1000 (> n)} × k ∈ {1, 10, 200, 500} × all three kernels, on 200 integer-valued points with many ties. 9/9 tests pass.
  - **Harness.** `bench::load_rung` and `bench::run_config` were moved out of `src/bin/volcano.rs` so both binaries share them. The output line format is unchanged.
  - **Binary.** `src/bin/vectorized.rs <n> <nq>` runs volcano and then vectorized at batch ∈ {1, 16, 256, 1024, 4096, 16384, 65536}, all in one process, for auto and NEON. Scalar runs only at batch 1 and 1024. recall@10 is asserted to be 1.0.
  - **Disassembly.** `scripts/calls.sh` (generalizing `v02-asm.sh`) → `results/V-03/asm_calls.txt`. Per batch there is one virtual call (`Scan::next_batch`), because `Distance` is devirtualized and inlined into `search`. Per row there is one indirect kernel call. **[Wrong: corrected in the 2026-11-10 entry on `black_box`, below.]**
  - **Sanity claim, pending timing:** batch = 1 ≈ volcano (one fewer virtual call per row).

- 2026-11-10 (review fixes): `search` now asserts `query.len() == base.dim`; before, a wrong-length query silently cut rows at the wrong stride. Test `wrong_query_length_panics` covers it, and the same fix and test went into `push.rs`. `flat()` is now an out-of-line plan builder (`#[inline(never)]`, also added to volcano's `flat`), so all engines keep their operator calls virtual and batch size is the only difference: at batch 1, both vectorized and volcano make two virtual calls plus one kernel call per row (`results/V-03/asm_calls.txt`). The distance buffer is sized `batch.min(n)`. The recall line in `run_config` was split. 12/12 tests pass. Still untimed (on battery). **[Wrong: corrected in the 2026-11-10 entry on `black_box`, below.]**
- 2026-11-10 (second review, `black_box`): `#[inline(never)]` on `flat()` did **not** prevent devirtualization. LLVM still knew the concrete type and inlined `Distance::next_batch` into `search`, so batch 1 made one virtual call per row against volcano's two. My earlier statements here and in `src/exec/NOTES.md` were wrong: I recorded them without reading the disassembly line by line. The fix is that all engines (volcano, vectorized, push, morsel's per-worker pipeline) now wrap the plan in `std::hint::black_box` (`#[inline(never)]` removed). Line by line, `scripts/calls.sh` now prints each indirect call together with the load of its target (`results/V-03/asm_calls.txt`): vectorized makes two vtable calls per batch (`Distance::next_batch`, then `Scan::next_batch`, each at vtable slot 0x18) plus one kernel call per row (`Distance.kernel` field at +0x38). Volcano makes two vtable calls per row (slot 0x18 each) plus the kernel. All timing binaries are now one, `src/bin/engines.rs <v02|v03|v04|v05> <n> <nq>`. Each group runs its engines in one process; prefix `taskpolicy -c background` for E-cores. Shared setup is in `bench::start`/`bench::end`, and the recall = 1.0 assert is in `bench::run_config`. The `batch.min(n)` clamp now lives inside each `flat()`. `src/bin/vectorized.rs` → `engines v03`. 13/13 tests pass. **Timing command:** `scripts/gated.sh results/V-03 n<rung> /usr/bin/time -l target/release/engines v03 <n> <nq>`.
## Review
- **Gated-answer review (2026-11-14). Correctness: PASS. Simplicity: PASS.**
- **Architect decisions:** add the one-line caveat (marker-gated only, but corroborated in cycles by V-04), show batch columns {1, 16, 1024} only, and delete the table CSVs.

## Answer / Evidence
### Gated results (2026-11-12, AC power, Low Power Mode off)
Commands: `scripts/gated.sh results/V-03 n<N>- /usr/bin/time -l target/release/engines v03 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M**. Each process runs volcano and then vectorized at every batch size, so volcano vs vectorized is **paired within a process**. Tables: `results/V-03/table_{10000,100000,1000000}.txt` (+ `.csv`). Power: `power_n*-1.txt`, AC with `lowpowermode 0`.

**Kept / attempted:** 10K 8/8, 100K 6/8, 1M 5/8. recall@10 = 1.000000 on every line.

**Caveat:** marker-gated only, with no per-rep counters, so a mid-process clock drop can't be excluded. The main ratios are corroborated in cycles by V-04 (`results/V-04/table_{100000,1000000}.txt`): volcano NEON 47.5–48.1 vs batch-1024 35.2–35.7 cycles/row is ≈1.35×, and batch 1 is 14–17% above volcano (54.7 vs 47.8, 55.6 vs 47.5).

ns/row, medians (n = 5 reps × kept processes). Batch columns {1, 16, 1024}; all batch sizes are in `results/V-03/table_*.txt`.

| kernel | engine | 10K | 100K | 1M |
|---|---|---|---|---|
| scalar | volcano | 99.70 | 97.52 | 96.86 |
| scalar | vectorized b=1 / b=1024 | 99.42 / 92.99 | 98.61 / 92.23 | 98.47 / 92.34 |
| auto | volcano | 17.18 | 16.40 | 17.13 |
| auto | vectorized b=1 / 16 / 1024 | 17.93 / 12.23 / 11.75 | 17.61 / 12.31 / 12.01 | 17.68 / 12.31 / 11.86 |
| neon | volcano | 14.70 | 14.84 | 14.84 |
| neon | vectorized b=1 / 16 / 1024 | 16.35 / 10.67 / 10.38 | 17.09 / 11.84 / 11.31 | 16.99 / 11.30 / 11.22 |

Key lines (`results/V-03/table_100000.txt`):
```
volcano neon batch=row n=100000 recall10=1.000000 | ns_per_row | n=30 | 14.844 (14.426-17.429)
vectorized neon batch=1 n=100000 recall10=1.000000 | ns_per_row | n=30 | 17.087 (16.601-20.946)
vectorized neon batch=1024 n=100000 recall10=1.000000 | ns_per_row | n=30 | 11.313 (11.013-12.401)
```

**Answers.**
- **Sanity check "batch 1 ≈ volcano": partly confirmed.** The two make the same calls per row (two virtual calls plus one kernel call; `results/V-03/asm_calls.txt`).
  - Scalar: equal within 1.7% (99.42 vs 99.70, 98.61 vs 97.52, 98.47 vs 96.86).
  - SIMD kernels: batch 1 is **slower than volcano**. Auto is 3–7% slower (17.93 vs 17.18, 17.61 vs 16.40, 17.68 vs 17.13); NEON is 11–15% slower (16.35 vs 14.70, 17.09 vs 14.84, 16.99 vs 14.84).
  - So per row, the batch machinery costs more than volcano's `Row` copy: a `Batch` struct, the distance-buffer `clear`/`extend`, and the `first_id + i` fold. The cause is **NOT VERIFIED**; that is my reading of the code.
- **Speedup over volcano** (same process; best batch vs volcano):
  - NEON 14.70 → 10.33 (1.42×) at 10K, 14.84 → 11.24 (1.32×) at 100K, 14.84 → 11.02 (1.35×) at 1M.
  - Auto 17.18 → 11.62 (1.48×), 16.40 → 12.01 (1.37×), 17.13 → 11.83 (1.45×).
  - Scalar volcano → batch 1024: 1.05–1.07× (99.70 → 92.99, 97.52 → 92.23, 96.86 → 92.34).
  - PLAN §3's "vectorized should beat volcano by a large factor" is **refuted for this plan**. The gain is 1.3–1.5×, because volcano's overhead (~4–6 ns/row, V-02) sits on top of a ~10 ns/row kernel that is already near the memory ceiling.
- **Kernel effect vs execution-model effect** (100K, same process): scalar → NEON under volcano is 97.52 → 14.84 (**6.6×, kernel**). Volcano → vectorized b=1024 with NEON is 14.84 → 11.31 (**1.31×, model**). Combined: 97.52 → 11.31 (8.6×). The 1M split is the same within a few percent: 6.5× kernel, 1.35× model at the best batch.
- **Optimum batch size and caches: the "cache-size optimum" hypothesis is refuted.**
  - Almost all of the gain comes by batch 16 (8 KiB of rows): NEON at 100K goes from 17.09 (b=1) to 11.84 (b=16).
  - From 256 (128 KiB, the P-core L1d) to 65536 (32 MiB, beyond the ~6 MiB effective L2 measured in T-01) times stay flat: NEON at 100K is 11.24–11.32 for every b ≥ 256 (1M: 11.02–11.22; 10K: 10.33–10.41).
  - No cliff appears at the L1d or L2 size because the rows are read once, sequentially (the prefetcher streams them; nothing is re-read from cache). The distance column (4 B/row, 256 KiB at b = 65536) is written and read once per batch.
  - What batching amortizes is the per-call overhead, and that is gone by b ≈ 256.
- **Against V-02's plain loop (cross-process caveat: different processes and runs, same day):** V-02 `direct` NEON is 10.00 / 10.37 / 10.68 ns (`results/V-02/table_*.txt`) against vectorized NEON's best of 10.33 / 11.24 / 11.02. Vectorized gets within 3–8% of the plain loop. At 100K/1M (≈ 45–46 GB/s) it is near V-01's ~50 GB/s streaming ceiling (V-01 ticket; also cross-process).
