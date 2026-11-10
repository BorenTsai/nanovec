# V-03: vectorized (pull, batch at a time) engine + Flat search
Status: in-progress | Milestone: M1 | Depends on: V-02

## Question
How much faster is batch-at-a-time pull execution than volcano on the same plan, and why?

## Refined
- `src/exec/vectorized.rs`: `fn next_batch(&mut self) -> Option<Batch>`. A `Batch` is a contiguous block of vectors plus ids, and distances are computed as a column. Batch size is a runtime parameter.
- The same plan and kernels as V-02. Batch size 1 should behave close to volcano; show this as a sanity check.
- Batch-size sweep: 1, 16, 256, 1024, 4096, 16384, 65536. Compare against cache sizes: P-core L1d 128 KiB, L2 ~6 MiB effective (T-01). One SIFT vector is 512 B.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Batch-size sweep at 100K and 1M, with the optimum explained using cache sizes
- [ ] Speedup over V-02 per rung, split into kernel effect vs execution-model effect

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

## Answer / Evidence
