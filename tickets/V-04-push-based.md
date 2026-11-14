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
- **Correctness: FAIL.** The 1M processes ran at a median of 2.74–2.99 GHz between two passing markers, so the "1M slower" note mistook clock speed for memory bandwidth, and the chunk-1 claims ("+9%", "push faster than volcano at 100K") came from clock-mixed reps.
- **Simplicity: PASS.**
- **Architect decisions:**
  - Add `table.py --min-ghz X` (per-rep effective clock = cycles/ns, the same keep-mask as `--min-pshare`, plus a derived `ghz` metric). Policy for single-threaded cells: `--min-pshare 0.99 --min-ghz 3.3`.
  - Recompute 100K/1M with both filters and show cycles/row. State the 1M anomaly as clock (cycles 35.2–35.7 at both rungs); batched pairs within 1% in cycles; chunk 1: push ≈ volcano and 12% cheaper than pull-vectorized(1) on NEON, about 2.5% on auto.
  - Drop the "+9%" and "push faster than volcano" claims. Cut the unmeasured part to one line pointing to V-05, and put the 10K no-counter note in the table caption.
  - Delete the table CSVs. All done in "V-02..V-04: review fixes".

## Answer / Evidence
### Gated results (AC power, Low Power Mode off)
Command: `scripts/gated.sh results/V-04 n<N>- /usr/bin/time -l target/release/engines v04 sift <N> <nq>`, with nq = 1,000 at 10K and 100K and **nq = 20 at 1M**. Each process runs volcano, then pull-vectorized and push at the same chunk size, so pull vs push pairs share a process. Power: `results/V-04/power_n*-1.txt`, AC with `lowpowermode 0`.

**Filtering.**
- Processes are gated by the clock marker: 8/8 kept at every rung. The archived first 100K attempt (`results/V-04/attempt1-underkept/`) kept 4/31 and is not used.
- At 100K and 1M, single reps are also gated by counters (`python3 -I scripts/table.py --min-pshare 0.99 --min-ghz 3.3 …` → `results/V-04/table_{100000,1000000}.txt`):
  - 100K: of 720 reps, **9 dropped for p_share and 283 for clock below 3.3 GHz** (428 kept).
  - 1M: **10 for p_share and 576 for clock** (134 kept).
  - Kept reps run at a median of 3.40 GHz.
  - In the 1M processes most reps ran at 2.6–3.0 GHz between two passing markers (`table.py --min-pshare 0.99` alone shows a ghz median of 2.6–3.0 for most cells). The marker can't see such a mid-process drop.
- recall@10 = 1.000000 on every line.

Matched granularity. Each cell is median ns/row / median cycles/row (n kept reps). **At 1M, run2 supplies 80 of the 134 kept reps** (per file: 10, 80, 12, 12, 10, 5, 3, 2, from `table.py --min-pshare 0.99 --min-ghz 3.3` on each `n1000000-1_run*.txt`), so the n = 5 cells come from one process. Pull is pull-vectorized at the same chunk. **The 10K row has no counters** (run before V-13), so it shows ns/row, marker-gated only (`results/V-04/table_10000.txt`).

| rung | kernel | volcano (row) | pull c=1 | push c=1 | pull c=16 | push c=16 | pull c=1024 | push c=1024 | pull c=16384 | push c=16384 |
|---|---|---|---|---|---|---|---|---|---|---|
| 10K | auto | 17.67 | 18.20 | 18.44 | 12.63 | 12.57 | 12.14 | 12.43 | 12.40 | 12.50 |
| 10K | neon | 15.20 | 17.45 | 15.83 | 11.73 | 11.71 | 11.44 | 11.44 | 11.43 | 11.47 |
| 100K | auto | 16.37 / 55.6 (34) | 17.59 / 59.8 (24) | 17.12 / 58.2 (25) | 12.19 / 41.5 (24) | 12.10 / 41.2 (25) | 11.74 / 39.9 (25) | 11.70 / 39.8 (25) | 11.68 / 39.7 (22) | 11.68 / 39.7 (19) |
| 100K | neon | 14.05 / 47.8 (20) | 16.08 / 54.7 (20) | 14.19 / 48.2 (25) | 10.69 / 36.4 (24) | 10.69 / 36.3 (23) | 10.49 / 35.7 (20) | 10.48 / 35.7 (25) | 10.46 / 35.6 (24) | 10.47 / 35.6 (24) |
| 1M | auto | 16.25 / 55.2 (35) | 17.62 / 59.9 (23) | 17.22 / 58.5 (9) | 12.32 / 42.0 (5) | 12.17 / 41.3 (5) | 11.71 / 39.9 (5) | 11.67 / 39.7 (5) | 11.74 / 39.9 (5) | 11.67 / 39.7 (5) |
| 1M | neon | 13.96 / 47.5 (5) | 16.32 / 55.6 (5) | 14.32 / 48.6 (5) | 10.71 / 36.4 (5) | 10.65 / 36.2 (5) | 10.44 / 35.5 (5) | 10.42 / 35.5 (5) | — (0 reps ≥ 3.3 GHz) | 10.82 / 36.6 (2) |

Key lines (`results/V-04/table_100000.txt`):
```
pull-volcano neon chunk=row n=100000 recall10=1.000000 | cycles_per_row | n=20 | 47.779 (46.905-52.566)
pull-vectorized neon chunk=1 n=100000 recall10=1.000000 | cycles_per_row | n=20 | 54.679 (54.519-55.631)
push neon chunk=1 n=100000 recall10=1.000000 | cycles_per_row | n=25 | 48.246 (48.021-48.694)
```

**Answers.**
- **The 1M anomaly is clock speed, not memory bandwidth.** Unfiltered, the 1M batch cells looked slower (≈ 12.4 ns NEON). In cycles they match 100K: NEON pull batch-1024 is 35.7 vs 35.5 cycles/row with both filters, and 35.6 vs 35.2 with the p_share filter only. With the 3.3 GHz filter the ns match too (10.49 vs 10.44).
- **At batch granularity (chunk ≥ 16), push vs pull makes no difference.** In cycles every pair is within 1%, except 1M auto chunk 16 (41.3 vs 42.0, 1.6%, n = 5; 41.2 vs 41.5 with the p_share filter only).
- **At chunk 1, push ≈ volcano, and both are cheaper than pull-vectorized(1).**
  - NEON: push is 48.2 / 48.6 cycles/row against volcano's 47.8 / 47.5 (+1–2%) and pull-vectorized(1)'s 54.7 / 55.6. Push is **12% cheaper than pull at chunk 1** (100K: 1 − 48.2/54.7 = 11.8%; 1M: 12.6%).
  - Auto: push is 2.3–2.7% below pull-vectorized(1) (58.2 vs 59.8, 58.5 vs 59.9) but 5–6% above volcano (55.6, 55.2).
  - All three make two virtual calls plus one kernel call per row (`results/V-03/asm_calls.txt`). Why push(1) on NEON costs what volcano does while pull-vectorized(1) costs 12% more is **NOT VERIFIED** (instructions per row weren't recorded).
- **Batching dominates direction.** Chunk 1 → 16 saves 3.5–5.9 ns/row (filtered 100K/1M plus 10K; e.g. push NEON 14.19 → 10.69, pull auto 17.59 → 12.19), far more than any push vs pull difference.
- **When push vs pull would matter** (branching pipelines, shared scans, morsel scheduling) is reasoning, not measured here; see V-05.
