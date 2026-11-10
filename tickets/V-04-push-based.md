# V-04: push-based engine
Status: in-progress | Milestone: M1 | Depends on: V-03

## Question
Does reversing control flow (the source pushes into the consumers, instead of the root pulling) change anything for vector scans, at row and at batch granularity?

## Refined
- `src/exec/push.rs`: operators implement `fn push(&mut self, rows: &[Row])` (or the batch equivalent), and the scan drives the pipeline. A chunk of 1 = push one row at a time; a chunk of N = push batches. Reuse the Batch type from V-03 rather than inventing a new one.
- Compare against volcano (pull, rows) and vectorized (pull, batches) at matched granularity, so pull vs push is the only difference.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Matched-granularity comparison table (pull/push × row/batch) at 100K and 1M
- [ ] Answer: when, if ever, push vs pull matters for this plan, and what would make it matter, e.g. pipelines that branch out (that last part is reasoning, labelled as such)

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
