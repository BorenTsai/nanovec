# V-10: throughput under concurrency, and HNSW prefetch (Tracks A3–A4)
Status: in-progress | Milestone: M2 | Depends on: V-07, V-08, V-09

## Question
Every M2 number so far is one query on one thread, in a short burst. How many queries per second can each index serve on this machine, what limits each one (memory bandwidth, memory latency or compute), and does the winner change under load? Separately: can HNSW hide its random reads by prefetching a node's neighbours?

## Refined
- **Throughput.** QPS against threads 1, 2, 4, 8, parallel over queries (one index shared read-only, per-thread scratch), for Flat, IVF-Flat, IVF-PQ and HNSW at the 1M configs that reach recall 0.95 and 0.99 (`results/V-07`, `V-08`, `V-09` speedup files). Report QPS, p_share and per-thread GHz; for the scans, machine-wide GB/s.
- **Sustained.** Each cell at its best thread count for ≥ 60 s, with effective GHz per 5 s window (V-12's method).
- **HNSW prefetch.** Issue loads for all neighbours of the expanded node before computing any distance; assert identical results; cycles per distance at 1M against V-09.
- Dropped from the first version (plan revision, 2026-12-02): IVF under volcano (predictable at ≈ 1.33× from V-06 and V-07) and random-vs-streamed reads (done by V-14).

## Hypotheses (architect, before any code)
- IVF-Flat at 1M and recall 0.99 touches ~39.6K vectors (~20 MB per query), so it flattens at 2–4 threads near V-05's ~64 GB/s ceiling: at most ~3,000 QPS machine-wide.
- HNSW is latency-bound (V-14, V-09) and IVF-PQ is compute-bound with 32× fewer bytes per vector, so both keep scaling to 4 P-cores. The index ranking under load can differ from the single-thread one.
- Sustained: NEON scans lose ~28% after 20–40 s (V-12); latency-bound HNSW loses less (weak: power draw not measured).
- Prefetch lowers HNSW's cost per distance by at most V-14's gap between dependent and independent random reads (1.96× at d = 128).

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Acceptance criteria
- [x] Tests: identical results with and without prefetch, and single- vs multi-threaded
- [ ] Gated tables in `results/V-10/`, including the ≥ 60 s sustained cells
- [ ] Answer: QPS per index and thread count, the limiting resource of each, and whether the ranking changes under load

## Work log
- 2026-12-02 (implementer; code and untimed 100K smoke runs only, no timed runs):
  - **Binary.** `src/bin/throughput.rs`, run as `throughput sift <n> <nq> <flat|ivf|ivfpq|hnsw> <t>[,<t>…] [secs]`. Each process builds one index family once, then runs its 1M cells for recall 0.95 and 0.99, taken from the speedup files:
    - Flat: vectorized NEON, batch 1024.
    - IVF-Flat: nlist 4000, nprobe 64 and 128 (one build).
    - IVF-PQ: nlist 1000, nprobe 64, rerank 640, with m 8 and m 16 (two builds).
    - HNSW: M 32, efC 200, ef 40 and 80, each with prefetch off and on (one build).
  - **Running and reporting.**
    - Queries run in parallel over T threads that share the index read-only: `bench::parallel` claims the next query from an atomic counter, and workers are spawned once per rep, not per query.
    - Burst lines give, per rep: `qps`, `gb_per_s`, `ghz_per_thread` (V-05's ghz/T), `p_share` and `cycles_per_query`.
    - `secs` switches to sustained mode: rest 120 s (V-12), then one line per 5 s window with qps, GB/s, ghz_per_thread and p_share.
    - Definitions are in `src/NOTES.md`.
  - **HNSW scratch (choice).** A `thread_local!` visited array replaces the `RefCell` field, so `Hnsw` is `Sync`. No signature changed and no graph is cloned. Each new thread pays one 4n-byte zeroed allocation per rep, estimated at < 1% of a rep (**NOT VERIFIED**).
  - **HNSW prefetch.**
    - **How.** With `Hnsw::prefetch` on (default off), every expansion (greedy steps and layer-0 pops) first issues `PRFM PLDL1KEEP` for each 128-byte line of each neighbour's row. The unchanged V-09 loop then scores them. With prefetch off, the code is V-09's plus one flag test per hop.
    - **Stable Rust.** Stable 1.91 has no aarch64 prefetch intrinsic: `_prefetch` fails with E0658. The prefetch is therefore stable inline `asm!`. `results/V-10/prefetch_evidence.txt` holds the compile error, `hw.cachelinesize` = 128 and the PRFM sites in the disassembly.
    - **Paired cells.** Off/on pairs at every T are in `throughput hnsw`. At T = 1, cycles per distance = cycles_per_query / dists_per_query, compared against V-09.
  - **Tests.** 30/30 pass (`results/V-10/tests.txt`); build and clippy (all targets) are clean (`results/V-10/build_clippy.txt`). New tests:
    - `hnsw::prefetch_changes_neither_results_nor_work`: ids, hops and distances are equal with prefetch off and on.
    - `bench::parallel_runs_each_query_once_with_the_single_thread_results`: Flat, IVF-Flat, IVF-PQ, and HNSW with prefetch off and on, at T ∈ {1, 2, 3, 8}. Every query runs once, and its ids equal the one-thread ids.
  - **Smoke runs at 100K, NOT REPRESENTATIVE** (`results/V-10/smoke-*.txt`). Settings: nq 100, T ∈ {1, 4}, `taskpolicy -b` (E-cores, p_share 0.00), while a timed V-15 queue ran.
    - All four indexes and the sustained path ran.
    - recall@10: Flat 1.000; IVF-Flat 0.993 / 0.998; IVF-PQ 0.998 / 1.000; HNSW 0.994 / 0.999. The 1M settings over-reach at 100K.
    - Peak RSS: Flat 56 MB, IVF-Flat 152 MB, IVF-PQ 133 MB, HNSW 88 MB.
    - **Prefetch on these E-cores.** HNSW T = 1 median cycles/query fell 2.9× at ef 40 (762,882 → 263,339) and 2.7× at ef 80 (1,237,312 → 455,723). That is beyond the 1.96× bound in the hypothesis.
      - Recall is equal with and without prefetch in the smoke file. Equal hops and distances come from the test `prefetch_changes_neither_results_nor_work`, not from this file: its labels printed one stats pass for both settings.
      - E-cores may have less memory-level parallelism than P-cores (**NOT VERIFIED**: not measured here). The P-core value is what the gated run will show.
    - `smoke-hnsw` ran before the label's hops/dists pass moved inside the prefetch loop. That change affects the label only; the timed cells are unchanged.
  - **1M plan estimate, NOT VERIFIED** (projected from V-07/V-08/V-09 1M build times and cycles/query at ~3.4 GHz; not run):

    | process | nq | wall | peak RSS |
    |---|---|---|---|
    | flat | 200 | ~1 min | ~0.55 GB |
    | ivf | 1000 | ~3.5–4.5 min (build 171–228 s) | ~1.2–1.4 GB |
    | ivfpq | 1000 | ~2 min (builds 30 + 42 s) | ~1.1 GB |
    | hnsw | 1000 | ~10.5 min (build 571–597 s) | ~0.8 GB + 4 MB per thread |

    - Burst: one set ≈ 17 min, so 5 runs via `bench.sh` ≈ 1.4 h, or `gated.sh` (at least 8 per index) ≈ 2.2 h.
    - Sustained: one process per index at its best T, 120 s rest plus 60 s per cell, ≈ 45 min, of which HNSW is ~22 min.
    - Total ≈ 2.2–3.0 h. Disk use is negligible.
  - **For the architect:**
    1. nq for Flat: 200 or 1000. The end-of-rep tail is ≤ (T − 1)/Q, about 3.5% at T = 8 with Q = 200, but 1000 makes T = 1 reps 10.7 s, which is sustained territory.
    2. `bench.sh` × 5 or `gated.sh`.
    3. Sustained: T per index, prefetch on only or both, how many processes, and whether to keep the built-in 120 s rest.
    4. `table.py`: these lines have no `ghz` field, so `--min-ghz` refuses them. Filtering T = 1 burst cells would need a change, and the sustained lines need a summary script.
    5. Merge with v15-wip's `hnsw.rs`: the `visited` field is gone, so `derive(Clone)` still applies. `mean_stats` can replace the binary's two `mean` passes.
- **Architect decisions (2026-12-02):**
  1. **nq 1000 for every index**, Flat included: the idle tail is under 1% at 8 threads, consistent with other tickets.
  2. **`bench.sh` × 5 per index**, plus top-ups for marker failures, as in V-09.
  3. **Sustained:** one process per index at 4 threads, HNSW with prefetch on only, 120 s of windows after the built-in 120 s rest. Window lines must parse with `scripts/v12-stream-minutes.py` after a small format change; otherwise add the smallest summary script.
  4. **Filtering (V-05 policy):** multi-thread cells are reported unfiltered (QPS + p_share) and never with `--min-ghz`. T = 1 cells are compared in cycles with `--min-pshare 0.99`. `table.py` must aggregate the lines without `--min-ghz`; any missing field goes on the line, not into a special case in `table.py`.
  5. **Merge `main` now** (V-15 phase 2: `derive(Clone)`, `Hnsw::mean_stats`), keep `Clone` working with the thread-local visited set, use `mean_stats` in the binary, and re-run the tests.
- 2026-12-02 (implementer, after the decisions):
  - **Merge.** `main` merged into `v10-wip`; the only conflict was the end of `src/NOTES.md`, kept as main's V-15 text and then the V-10 sections. `derive(Clone)` works because the visited set is no longer a field.
    - `prefetch_changes_neither_results_nor_work` now compares a prefetching `clone()` with the original, searched in turn on one thread's visited marks.
    - The binary uses `Hnsw::mean_stats` and `bench::mean_recall`.
  - **Sustained format** (decision 3). Each window line now reads `t=… kernel=<cell> queries=… qps=… gb_per_s=… ghz=… p_share=…`.
    - `kernel` is the cell label as one token; `ghz` is per busy thread.
    - `scripts/v12-stream-minutes.py` parses it unchanged. `results/V-10/smoke-sustained-flat-n100000.txt` was re-run in this format (NOT REPRESENTATIVE, E-cores), and the script's output is in `results/V-10/smoke-sustained-minutes.txt`.
    - The script prints GHz and GB/s but not QPS. Within a cell, QPS = GB/s × (`qps` / `gb_per_s` on any of its window lines), because bytes per query are fixed.
    - With `secs`, HNSW runs prefetch-on cells only.
  - **`table.py` check** (decision 4). Unchanged, it aggregates the burst lines (`qps`, `gb_per_s`, `ghz_per_thread`, `p_share`, `cycles_per_query`); `--min-pshare 0.99` filters by rep. No field was missing.
    - These lines carry no `ghz` field, so `--min-ghz` cannot be applied by mistake.
    - `--min-pshare` counts dropped reps over the whole file. To count T = 1 drops only, pass the marker lines plus the `threads=1` lines.
  - **Tests** after the merge: 30/30 lib plus 1/1 in `buffered`; build and clippy are clean (`results/V-10/tests.txt`, `build_clippy.txt`).
  - **Planned commands** (for the architect to run):
    - Burst: `scripts/bench.sh results/V-10 n1000000-<index>-1 5 /usr/bin/time -l target/release/throughput sift 1000000 1000 <index> 1,2,4,8`
    - Sustained: `scripts/bench.sh results/V-10 sustained-<index>-1 1 /usr/bin/time -l target/release/throughput sift 1000000 1000 <index> 4 120`
    - **Lock caveat.** `scripts/bench-lock.sh` sets `LOCK` to `<repo of the script>/.bench.lock`. Runs started from this worktree therefore lock `nanovec-v10/.bench.lock` and do not wait for main's queue; start them only after V-15's queue ends (read from the script, not tested).
  - **Revised 1M estimate under these decisions, NOT VERIFIED** (same basis as above):
    - **Flat at nq 1000** takes ~4 min per process. Its T = 1 cell streams 64 s single-threaded, which crosses V-12's 20–40 s clock drop, so its ns are not burst. T = 1 is compared in cycles anyway.
    - **Burst:** one set ≈ 20–21 min, so × 5 ≈ 1.7 h.
    - **Sustained:** flat ~4.5 min, ivf ~11.5, ivfpq ~9.5, hnsw ~18 (build plus 2 cells), ≈ 44 min.
    - **Total** ≈ 2.4 h plus top-ups. Peak RSS is unchanged: at most ~1.4 GB (IVF-Flat).
- 2026-12-02 (simplicity nits, then correctness PASS wording nits):
  - **`Ivf::mean_scanned`** (beside `scanned`) now provides `scanned_per_query` in `bin/ivf.rs`, `bin/pq.rs` and `throughput.rs`; throughput's local `mean` is gone.
    - V-07/V-08 labels are byte-identical before and after on untimed 10K runs (`ivf` and `pq sift 10000 100`, E-cores, NOT REPRESENTATIVE): 22/22 and 62/62 labels, `diff` empty (`results/V-10/labels_v07_v08_10k.txt`).
  - **`throughput hnsw`** calls `mean_stats` once per ef, above the prefetch loop.
  - **`hnsw.rs`** binds each hop's neighbour slice once and passes it to `prefetch_rows`; the loop bodies are V-09's.
  - **Checks.** Tests 30/30 lib plus 1/1 `buffered`; build and clippy clean (`results/V-10/tests.txt`, `build_clippy.txt`).
