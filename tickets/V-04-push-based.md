# V-04: push-based engine
Status: in-review | Milestone: M1 | Depends on: V-03

## Question
Does reversing control flow (the source pushes into the consumers, instead of the root pulling) change anything for vector scans, at row and at batch granularity?

## Refined
- `src/exec/push.rs`: operators implement `fn push(&mut self, rows: &[Row])` (or the batch equivalent), and the scan drives the pipeline. A chunk of 1 = push one row at a time; a chunk of N = push batches. Reuse the Batch type from V-03 rather than inventing a new one.
- Compare against volcano (pull, rows) and vectorized (pull, batches) at matched granularity, so pull vs push is the only difference.

## Acceptance criteria
- [x] recall@10 = 1.0
- [x] Matched-granularity comparison table (pull/push × row/batch) at 100K and 1M
- [x] Answer: when, if ever, push vs pull matters for this plan, and what would make it matter, e.g. pipelines that branch out (that last part is reasoning, labelled as such)

## Work log
- 2026-11-10 (untimed; the machine is on battery with Low Power Mode on):
  - **Engine.** `src/exec/push.rs`: a `Consumer { push(&Batch), finish() }` trait with boxed `Distance → TopK`, driven by the scan loop in `search(base, q, kernel, k, chunk)`. It reuses V-03's `Batch` and the shared `push_topk`; notes are in `src/exec/NOTES.md`.
  - **Tests.** `flat_matches_brute_force_at_any_chunk_size`: ids equal `data::topk` for chunk ∈ {1, 7 (non-divisor), 50, 200, 1000 (> n)} × k ∈ {1, 10, 200, 500} × all three kernels. 10/10 tests pass.
  - **Binary.** `src/bin/pushpull.rs <n> <nq>`, built only from the shared `bench::run_config`, runs volcano (pull, rows) and then, for chunk ∈ {1, 16, 1024, 16384}, vectorized pull and push at the same chunk size, all in one process, for auto and NEON. recall@10 is asserted to be 1.0.
  - **Disassembly** (`scripts/calls.sh target/release/pushpull 4exec4push6search 'TopK…Consumer…4push'` → `results/V-04/asm_calls.txt`). Push and vectorized pull both make one virtual call per chunk and one kernel call per row, so they are the matched pair. Volcano has an extra virtual call per row. **[Wrong: corrected in the 2026-11-10 entry on `black_box`, below.]**
  - **Pending:** timing at 100K and 1M on AC: `scripts/gated.sh results/V-04 n<rung> /usr/bin/time -l target/release/pushpull <n> <nq>`.

- 2026-11-10 (with the V-03 review fixes): `push::search` asserts the query dimension, with a test. `push::flat()` is an out-of-line builder, so the call structure is two virtual calls per chunk plus one kernel call per row, the mirror of vectorized pull (`results/V-04/asm_calls.txt`). **[Wrong: corrected in the 2026-11-10 entry on `black_box`, below.]**
- 2026-11-10 (V-03/V-04 review, `black_box`): the push plan is now `black_box(flat(..))` too. Line by line (`results/V-03/asm_calls.txt`): per chunk, `push::search` makes a vtable call into `Distance::push` (slot 0x18), which makes a vtable call into `TopK::push` (slot 0x18) plus one kernel call per row. `finish` is slot 0x20 and tail-calls down. That is two virtual calls per chunk, the mirror of vectorized's two per batch. All timing binaries are now one, `src/bin/engines.rs <v02|v03|v04|v05> <n> <nq>`. Each group runs its engines in one process; prefix `taskpolicy -c background` for E-cores. Shared setup is in `bench::start`/`bench::end`, and the recall = 1.0 assert is in `bench::run_config`. The `batch.min(n)` clamp now lives inside each `flat()`. `src/bin/pushpull.rs` → `engines v04`. `results/V-04/asm_calls.txt` was removed in favour of the shared file. **Timing command:** `scripts/gated.sh results/V-04 n<rung> /usr/bin/time -l target/release/engines v04 <n> <nq>`.
## Review

## Answer / Evidence
### Gated results (AC power, Low Power Mode off)
Command: `scripts/gated.sh results/V-04 n<N>- /usr/bin/time -l target/release/engines v04 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M**. Each process runs volcano, then pull-vectorized and push at the same chunk size, so the pull vs push pairs are **within one process**. Power: `results/V-04/power_n*-1.txt`, AC with `lowpowermode 0`.
- **10K** (2026-11-12): `results/V-04/table_10000.txt` (`python3 -I scripts/table.py …`), from before V-13, so no p_share. Kept 8/8.
- **100K and 1M** (2026-11-13/14, after V-13): `results/V-04/table_{100000,1000000}.txt` (`python3 -I scripts/table.py --min-pshare 0.99 …`). Kept 8/8 at each rung by the marker. Of 720 reps per rung, **9 (100K) and 10 (1M) were dropped for p_share < 0.99** (`min_pshare=0.99 reps=720 dropped_below_min_pshare=9` / `=10`). Every remaining cell has median p_share 1.00.
- **Archive:** the first 100K attempt, under heat, is in `results/V-04/attempt1-underkept/` with 4/31 kept (`python3 -I scripts/table.py results/V-04/attempt1-underkept/n100000-*_run*.txt`) and is not used.
- recall@10 = 1.000000 on every line.

Matched granularity, ns/row medians, pull-vectorized / push (push vs pull):

| rung | kernel | volcano (pull, row) | chunk 1 | chunk 16 | chunk 1024 | chunk 16384 |
|---|---|---|---|---|---|---|
| 10K | auto | 17.67 | 18.20 / 18.44 (+1%) | 12.63 / 12.57 (−0%) | 12.14 / 12.43 (+2%) | 12.40 / 12.50 (+1%) |
| 10K | neon | 15.20 | 17.45 / 15.83 (−9%) | 11.73 / 11.71 (−0%) | 11.44 / 11.44 (0%) | 11.43 / 11.47 (+0%) |
| 100K | auto | 16.44 | 17.63 / 17.15 (−3%) | 12.23 / 12.12 (−1%) | 11.80 / 11.71 (−1%) | 11.92 / 13.03 (+9%) |
| 100K | neon | 15.39 | 16.35 / 14.29 (−13%) | 10.78 / 10.78 (0%) | 11.20 / 10.74 (−4%) | 10.53 / 10.70 (+2%) |
| 1M | auto | 16.33 | 17.93 / 19.49 (+9%) | 14.38 / 14.95 (+4%) | 15.13 / 14.79 (−2%) | 14.15 / 13.86 (−2%) |
| 1M | neon | 16.42 | 18.53 / 16.80 (−9%) | 12.45 / 12.66 (+2%) | 12.46 / 12.41 (−0%) | 12.46 / 12.50 (+0%) |

Key lines (`results/V-04/table_100000.txt`):
```
pull-vectorized neon chunk=1 n=100000 recall10=1.000000 | ns_per_row | n=39 | 16.350 (16.022-22.731)
push neon chunk=1 n=100000 recall10=1.000000 | ns_per_row | n=40 | 14.285 (14.136-19.163)
pull-vectorized neon chunk=1024 n=100000 recall10=1.000000 | ns_per_row | n=40 | 11.201 (10.466-15.974)
push neon chunk=1024 n=100000 recall10=1.000000 | ns_per_row | n=40 | 10.742 (10.426-12.820)
```

**Answers.**
- **At batch granularity (chunk ≥ 16), push vs pull makes no consistent difference.** 17 of the 18 pairs are within ±4% (the exception: 100K auto 16384, +9% for push), and the sign flips from cell to cell.
- **At row granularity (chunk 1), the direction matters by up to ~13%, depending on the kernel, with no general winner.**
  - NEON: push is 9–13% faster than pull-vectorized(1) at every rung (15.83 vs 17.45, 14.29 vs 16.35, 16.80 vs 18.53). At 100K it is also faster than volcano (14.29 vs 15.39), with the same two virtual calls per row (`results/V-03/asm_calls.txt`).
  - Auto: +1%, −3% and +9%.
  - Both engines make the same calls (two virtual calls plus a kernel call per row). The difference is in loop shape and register use around them; that cause is **NOT VERIFIED** (no counters for it).
- **Batching dominates direction.** Going from chunk 1 to chunk 16 saves 4–6 ns/row in both directions, more than any push vs pull difference.
- **1M note.** The 1M batch cells (12.4 ns NEON) are slower than the same configs in V-03's 1M run (11.0–11.2 ns, `results/V-03/table_1000000.txt`), with much wider spreads (e.g. pull-vectorized auto 1024: 11.68–18.15). These are different processes on a different day, so this is a **cross-process caveat**, not an engine effect. p_share was 1.00, so it is not E-core placement. Shared memory bandwidth with other work is a plausible cause but **NOT VERIFIED**. The pull vs push comparison stays valid because the pairs share a process.
- **When push vs pull would matter (reasoning, not measured here).**
  - This plan is a single straight pipeline with one consumer per operator. The calls are the same either way, so only control-flow direction differs, and that is in the noise once batched.
  - Push should start to matter when a pipeline **branches**. With one scan feeding several consumers, for example a vector top-k plus a filter/aggregate, or several queries sharing one scan, push can hand each batch to all consumers while it is hot in cache. Pull needs a buffered or shared iterator, or rescans.
  - It should also matter for **multi-way sources**, such as morsel-driven parallel scans (V-05), where the scheduler, not the root, decides what runs next.
  - **None of these were measured in V-04.**
