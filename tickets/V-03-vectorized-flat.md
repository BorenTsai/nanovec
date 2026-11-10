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
  - **Disassembly.** `scripts/calls.sh` (generalizing `v02-asm.sh`) → `results/V-03/asm_calls.txt`. Per batch there is one virtual call (`Scan::next_batch`), because `Distance` is devirtualized and inlined into `search`. Per row there is one indirect kernel call.
  - **Sanity claim, pending timing:** batch = 1 ≈ volcano (one fewer virtual call per row).

- 2026-11-10 (review fixes): `search` now asserts `query.len() == base.dim`; before, a wrong-length query silently cut rows at the wrong stride. Test `wrong_query_length_panics` covers it, and the same fix and test went into `push.rs`. `flat()` is now an out-of-line plan builder (`#[inline(never)]`, also added to volcano's `flat`), so all engines keep their operator calls virtual and batch size is the only difference: at batch 1, both vectorized and volcano make two virtual calls plus one kernel call per row (`results/V-03/asm_calls.txt`). The distance buffer is sized `batch.min(n)`. The recall line in `run_config` was split. 12/12 tests pass. Still untimed (on battery).
## Review

## Answer / Evidence
