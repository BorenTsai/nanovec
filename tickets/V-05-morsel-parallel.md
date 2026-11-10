# V-05: morsel-driven parallel execution
Status: in-progress | Milestone: M1 | Depends on: V-04

## Question
How does a vector scan scale across cores when work is split into small morsels handed out dynamically, compared with a static split?

## Refined
- `src/exec/morsel.rs`: the base vectors are split into morsels (a size parameter). Workers (`std::thread::scope`) claim the next morsel through an `AtomicUsize`, run the push/vectorized pipeline on it, and keep a thread-local top-k. The top-k lists are merged at the end.
- Baseline: a static split into T equal ranges.
- Sweep threads 1, 2, 4, 8 and morsel size, at 100K and 1M. Record P-core vs E-core effects (the M2 has 4P + 4E, so a static split should suffer when E-cores lag).
- Batch many queries per pass vs one query per pass, if that turns out to be the dominant factor; report it.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Scaling curves (QPS vs threads) for morsel vs static, saved in `results/V-05/`
- [ ] Answer explains the scaling limit with evidence: memory bandwidth vs E-core imbalance vs merge cost

## Work log
- 2026-11-10 (untimed; the machine is on battery with Low Power Mode on):
  - **Engine.** `src/exec/morsel.rs`: `search_morsel` (atomic claim) and `search_static` (T equal ranges). Both run V-04's push pipeline per worker and merge thread-local top-k by (distance, id); notes are in `src/exec/NOTES.md`.
  - **Tests.** `parallel_matches_brute_force_with_ties`: ids equal `data::topk` for threads ∈ {1, 2, 3, 8} × size ∈ {1, 7, 64, 1000 (> n = 200)} × k ∈ {1, 10, 200, 500} × auto/NEON, on integer data with many ties. 13/13 tests pass.
  - **Binary.** `src/bin/morsel.rs <n> <nq>`: NEON, threads ∈ {1, 2, 4, 8} × size ∈ {1024, 16384}, morsel vs static, all in one process via `bench::run_config`, with recall@10 asserted to be 1.0. For E-cores, prefix the command with `taskpolicy -c background`.
  - **Disassembly** (`scripts/calls.sh target/release/morsel 6morsel6worker 6morsel5merge` → `results/V-05/asm_calls.txt`). The worker calls `push::flat` and then makes the pipeline's indirect calls; the morsel claim is a single `ldadd`.
  - **Pending:** timing at 100K and 1M on AC: `scripts/gated.sh results/V-05 n<rung> /usr/bin/time -l target/release/morsel <n> <nq>`, plus one E-clamped set.

- 2026-11-10 (V-03/V-04 review): each worker's pipeline is `black_box(push::flat(..))`. `worker` makes the same two-slot vtable calls as `push::search` (`results/V-03/asm_calls.txt`; `results/V-05/asm_calls.txt` removed). All timing binaries are now one, `src/bin/engines.rs <v02|v03|v04|v05> <n> <nq>`. Each group runs its engines in one process; prefix `taskpolicy -c background` for E-cores. Shared setup is in `bench::start`/`bench::end`, and the recall = 1.0 assert is in `bench::run_config`. The `batch.min(n)` clamp now lives inside each `flat()`. `src/bin/morsel.rs` → `engines v05`. **Timing command:** `scripts/gated.sh results/V-05 n<rung> /usr/bin/time -l target/release/engines v05 <n> <nq>`, plus one E-clamped set with `taskpolicy -c background`.
## Review

## Answer / Evidence
