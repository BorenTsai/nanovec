# V-10: throughput under concurrency, and HNSW prefetch (Tracks A3–A4)
Status: review | Milestone: M2 | Depends on: V-07, V-08, V-09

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
- [x] Gated tables in `results/V-10/`, including the ≥ 60 s sustained cells
- [x] Answer: QPS per index and thread count, the limiting resource of each, and whether the ranking changes under load (draft, for review)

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
- 2026-12-03 (architect, recorded here from `tickets/LOG.md`): **first timed runs contaminated.**
  - The planned `bench.sh` commands ran 15:10–19:04 (`results/V-10/n1000000-*`, `sustained-*`, `power_n1000000-*`, `power_sustained-*`) while other agents built and ran untimed work. The LOG notes flat r1 at 1.49 GHz effective on P-cores.
  - `n1000000-ivfpq-r2` ended on battery (`power_n1000000-ivfpq-r2.txt`), so `r2x` replaced it.
  - **Contaminated.** These files and their tables (`table_1000000_<index>[_t1].txt`, `table_sustained_minutes.txt`, `table_sustained_qps.txt`) are committed only for the exclusive-vs-contaminated comparison in the Answer, never as results. Their wall-clock numbers are **NOT REPRESENTATIVE**. The unfiltered tables showed two anomalies:
    - flat p_share 0.163 at T = 4 and 0.128 at T = 8;
    - sustained flat at 95.7–102.9 GB/s (`table_sustained_minutes.txt`), above V-05's ~64 GB/s.
  - New rule: no builds or runs while a timed queue runs. Exclusive re-run queued.
- 2026-12-10 (analyst; text tables only, nothing built or run):
  - **Exclusive re-run** (queue 11, 05:08–07:34, binary 639b1dc): 20 burst processes (`excl-n1000000-<index>-r{1..5}`) and 4 sustained processes (`excl-sustained-<index>-r1`). Every `power_excl-*.txt` shows AC power and `lowpowermode 0` at start and end; the 1-minute load at start was 3.08–5.94. The `.log` files are empty; output and `time -l` are in the `_run1.txt` files.
  - **Tables** (the exact command is each file's first line):
    - `table_excl_1000000_<index>.txt`: all T, unfiltered (multi-thread policy).
    - `table_excl_1000000_<index>_t1.txt`: T = 1 only (marker and `threads=1` lines via `grep`), `--min-pshare 0.99`. Its `/dev/fd/13`–`17` are r1–r5 in argument order.
    - `table_excl_sustained_minutes.txt`: `v12-stream-minutes.py` (GHz, GB/s per minute), plus the marker gate.
    - `table_excl_sustained_qps.txt`: per-minute QPS and min p_share. The script is embedded.
    - The same `_t1`, `sustained_minutes` and `sustained_qps` tables for the contaminated runs, without the `excl` prefix.
    - `compare_excl_vs_contaminated.txt`: per-cell medians side by side, with the script embedded.
  - **Gate:** 20/20 burst and 4/4 sustained processes kept; markers 808–870 ns, all within 10% of 830. Contaminated: 20/20 and 4/4 kept.
  - **Dropped T = 1 reps** (p_share < 0.99): 8 of 225 in the exclusive runs (flat 0/25, IVF-Flat 0/50, IVF-PQ 2/50, HNSW 6/100); 20 of 225 in the contaminated runs (5/25, 7/50, 8/50, 0/100).
  - **Peak RSS:** flat 0.52 GB, IVF-Flat 1.17–1.22 GB, IVF-PQ 1.12–1.21 GB, HNSW 0.82–0.86 GB.
  - **Wall time per burst process:** 213–228 s, 186–187 s, 96 s and 583–586 s. HNSW builds took 554–557 s.
  - **Not in the files:** the contaminated runs' commit (the branch head was 639b1dc, but the run files print no commit).
- **Architect decisions (2026-12-10):**
  1. The two **NOT VERIFIED** mechanisms stand: flat above 64 GB/s, and prefetch saturating at T = 4. The follow-up is filed for the M3 checkpoint, not run now.
  2. The contaminated run files stay committed, labelled as above.
  3. Home paths in tracked result files are the placeholder that the repo's scrub filter writes on commit. Raw output is left as is.

## Answer / Evidence
Draft for review. All numbers are from the exclusive re-run unless marked contaminated.
- QPS is the median over 25 reps (5 per process × 5 processes).
- T ≥ 2 is unfiltered and shows p_share; T = 1 cycles are taken at p_share ≥ 0.99.
- **Sustained** means 4 threads, after a 120 s rest: the median of the 5 s windows from 60 to 120 s of load (minute 1 in `table_excl_sustained_qps.txt`).
- GHz is per-thread process cycles over wall time. It is a lower bound, quoted only at T ≤ 4 with p_share ≥ 0.96.

| cell (recall@10) | T = 1 | T = 2 | T = 4 | T = 8 [p_share] | GB/s at T = 4 | sustained |
|---|---|---|---|---|---|---|
| Flat (1.000) | 91.0 | 123 | 173 | 137 [0.50] | 88.5 | 181 |
| IVF-Flat nprobe 64 (0.969) | 3,364 | 5,218 | 6,024 | 5,982 [0.56] | 69.3 | 5,951 |
| IVF-Flat nprobe 128 (0.992) | 1,870 | 2,748 | 3,097 | 3,145 [0.58] | 63.3 | 3,092 |
| IVF-PQ m 8 (0.980) | 1,204 | 2,266 | 4,255 | 5,906 [0.56] | 7.1 | 3,684 |
| IVF-PQ m 16 (0.995) | 711 | 1,350 | 2,500 | 3,383 [0.57] | 5.6 | 2,208 |
| HNSW ef 40 (0.975) | 6,180 | 11,362 | 20,186 | 26,000 [0.60] | 17.5 | — |
| HNSW ef 40 + prefetch | 13,287 | 21,863 | 30,290 | 32,818 [0.59] | 26.2 | 30,306 |
| HNSW ef 80 (0.993) | 3,567 | 6,553 | 11,680 | 15,060 [0.59] | 16.6 | — |
| HNSW ef 80 + prefetch | 7,420 | 12,381 | 17,079 | 18,279 [0.60] | 24.2 | 17,216 |

- **p_share.** The median p_share is 0.996–1.000 in every T ≤ 4 cell.
- **Matches with earlier tickets.** T = 1 cycles per query match the speedup files:
  - Flat: 35.87M (V-07/08/09: 35.06–36.21M).
  - IVF-Flat: 1.012M / 1.819M (V-07: 1.014M / 1.799M).
  - IVF-PQ: 2.827M / 4.784M (V-08: 2.896M / 4.860M).
  - HNSW without prefetch: 325.6 / 343.7 cycles per distance (V-09 `table_1000000_cycles.txt`: 325.4 / 343.4).
- **GB/s** counts the bytes a query reads, cached or not (`src/NOTES.md`). It is not DRAM traffic.

**Scaling and limits** (speedup over T = 1 at T = 2 / 4 / 8):
- **Flat:** 1.35 / 1.90 / 1.50. It peaks at T = 4; at T = 8 (p_share 0.50) QPS is lower than at T = 4. What limits it is **NOT VERIFIED** (see anomaly 2). It does not behave like a bandwidth wall.
- **IVF-Flat:** 1.55 / 1.79 / 1.78 (nprobe 64) and 1.47 / 1.66 / 1.68 (nprobe 128). It saturates at T = 4 on memory bandwidth.
  - Counting list bytes only (scanned × 516 B, without the 2 MB centroid table), every IVF-Flat cell at T ≥ 4 reads 56.2–57.8 GB/s, burst and sustained, at both nprobes.
  - In the sustained run the clock fell 12–14% from minute 0 to minute 1, while QPS fell only 0.1–0.8%.
  - That the cap is DRAM and not another shared level is **NOT VERIFIED** (no bandwidth counters). That the centroids are served from cache is **NOT VERIFIED**.
- **IVF-PQ:** 1.88 / 3.54 / 4.91 (m 8) and 1.90 / 3.51 / 4.76 (m 16). It is compute-bound and does not saturate by T = 8.
  - Cycles per query hold within 1% from T = 1 to T = 4 (2.83M → 2.81M; 4.78M → 4.77M).
  - The shortfall from 4× matches the per-thread clock: 3.40 → 2.99 GHz, a factor of 0.88.
  - Sustained QPS follows the clock (−7.5% / −7.8% QPS against −7.9% / −8.0% GHz).
- **HNSW without prefetch:** 1.84 / 3.27 / 4.21 (both ef). It keeps scaling, with cycles per query +15% at T = 4 (550.8K → 633.4K).
- **HNSW with prefetch:** 1.65 / 2.28 / 2.47 (ef 40) and 1.67 / 2.30 / 2.46 (ef 80). It nearly stops at T = 4, where cycles per query rise 64% (256.3K → 421.4K) and 62% (458.7K → 745.0K).
  - It still serves the most QPS at every T, but its lead over no-prefetch shrinks: 2.15 / 1.92 / 1.50 / 1.26× at T = 1 / 2 / 4 / 8 (ef 40) and 2.08 → 1.21× (ef 80).
  - The shared resource it hits is **NOT VERIFIED**. GB/s omits the prefetched rows of already-visited neighbours and the adjacency reads, and there are no miss counters.

**Predictions:**
- **IVF-Flat flattens at 2–4 threads near 64 GB/s, at most ~3,000 QPS: held, 3% over the QPS bound.**
  - At recall 0.992 it reads 20.4 MB per query.
  - It reaches 3,097 QPS at T = 4 and 3,145 at T = 8 (burst), and 3,092 sustained, at 63.2–64.3 GB/s.
- **HNSW and IVF-PQ keep scaling to 4 P-cores: held for IVF-PQ and for HNSW without prefetch; missed for HNSW with prefetch** (2.3× at T = 4, above).
- **The ranking can change under load: held only at T = 8, and only between the IVF variants.**
  - HNSW > IVF-Flat > IVF-PQ > Flat at T = 1, 2 and 4, and sustained, at both recall tiers.
  - At T = 8, IVF-PQ m 16 passes IVF-Flat nprobe 128: 3,383 vs 3,145 QPS, and the rep ranges (3,290–3,452 vs 3,088–3,170) do not overlap.
  - IVF-PQ m 8 ties IVF-Flat nprobe 64 (5,906 vs 5,982; the ranges overlap).
  - The E-cores add compute, which IVF-PQ uses, but no bandwidth, which IVF-Flat needs.
  - Recall is close but not equal within a tier (0.969–0.980; 0.992–0.995).
- **Sustained, NEON scans lose ~28%, HNSW less: missed for the scans; held for HNSW.**
  - Sustained against burst T = 4:
    - Flat +4.5%;
    - IVF-Flat −1.2% / −0.2%;
    - IVF-PQ −13.4% / −11.7%;
    - HNSW with prefetch +0.1% / +0.8%.
  - Within the sustained run, minute 0 → 1:
    - **Scans:** the per-thread clock falls 8–14% (minute 1: 2.46–2.71 GHz). QPS falls with it where the work is cycle-bound (IVF-PQ −7.5% / −7.8%, Flat −9.1%) but not where it waits on memory (IVF-Flat ≤ −0.8%).
    - **HNSW:** the clock falls 2% / 6% (3.13 / 3.01 GHz) and QPS ≤ 0.9%.
  - V-12's −28% was one thread streaming DRAM. At 4 threads, IVF-Flat is capped by bandwidth, so a lower clock costs it nothing.
  - Flat's T = 4 burst cell is not burst: it follows at least ~95 s of T = 1 and T = 2 load in the same process, and its clock (2.37 GHz) is already below sustained minute 1 (2.46).
- **Prefetch lowers HNSW's cost per distance by at most 1.96×: missed (exceeded).**
  - At T = 1 and p_share ≥ 0.99, cycles per distance fall 325.6 → 151.6 (2.15×) at ef 40 and 343.7 → 164.7 (2.09×) at ef 80.
  - The bound assumed HNSW without prefetch sat between V-14's random-independent and dependent prices. It sits at the random-independent price (309–323 cycles per row at 1M; V-09), and prefetch roughly halves even that.
  - Candidate mechanism: one prefetch puts a node's whole neighbourhood (up to 64 rows of 4 lines) in flight at once, more misses than out-of-order execution overlaps in V-14's random loop. **NOT VERIFIED** (no miss or MLP counters).
  - Results are identical with and without prefetch: the test `prefetch_changes_neither_results_nor_work`, and equal recall labels.

**Anomalies:**
1. **Flat's low p_share: not reproduced at T = 4 (it was contamination); partly reproduced at T = 8.**
   - **T = 4.**
     - Exclusive: p_share 0.958–0.999 in all 5 runs.
     - Contaminated: 0.10–0.17 in r1–r4, with QPS 54–87 (except r3's first rep: 0.59 and 112).
     - In contaminated r5, p_share was 0.98–1.00 and QPS 138–152, near the exclusive 142–193.
   - **T = 8.**
     - Runs r2, r4 and r5: p_share 0.44–0.59 and QPS 135–142, like the other indexes (0.56–0.60).
     - Runs r1 and r3: 0.24–0.42, with QPS falling rep by rep (130 → 110 and 130 → 116).
     - The same two runs already had a falling clock in their T = 4 cell (2.01 → 1.81 and 2.21 → 1.79 GHz over 5 reps), while r2, r4 and r5 held 2.35–2.58.
     - Candidate: P-cores slowing under long flat load, which raises the E-cores' share of cycles. **NOT VERIFIED** (per-core clocks not measured).
2. **Flat above V-05's 64 GB/s: reproduced.**
   - Burst T = 4: 88.5 GB/s (72.7–98.7).
   - Sustained: 101.7 GB/s in minute 0 and 92.5 in minute 1, against 102.9 / 96.6 contaminated.
   - **The two experiments split the work differently.** V-05 split one query's rows across threads. Here each thread scans all 1M rows for its own query, in the same order. The two agree at T = 1 (46.6 vs ~47.9 GB/s) and T = 2 (63.1 vs ~63) and part at T = 4 (88.5 vs 64).
   - **Flat at T = 4 follows the clock; IVF-Flat does not.**
     - Sustained: cycles per query (GHz × 4 / QPS) stay at 54.5–54.8M while the clock drops 9.6% and QPS 9.1%.
     - Burst r3: the clock fell 19% (2.21 → 1.79 GHz) over 5 reps and QPS 18% (173 → 142).
     - A DRAM-bandwidth wall would hold QPS steady as the clock fell, as it does for IVF-Flat.
   - **Candidate:** threads scanning the same rows close together share lines through the shared L2 or system cache, so DRAM traffic is below the bytes read. **NOT VERIFIED** (no DRAM or cache counters).
   - **Alternative not excluded:** V-05's ~64 GB/s is not the DRAM limit; V-05 already marks that NOT VERIFIED.
   - Either way, flat's 88–102 GB/s is bytes read, not a machine bandwidth figure.

**Follow-up (architect, 2026-12-10):** count L2/SLC traffic and prefetches with V-18's Instruments package to test both NOT VERIFIED mechanisms (flat above 64 GB/s; prefetch saturating at T = 4). Filed for the M3 checkpoint, not run now.

**Exclusive vs contaminated** (`compare_excl_vs_contaminated.txt`; the contaminated runs serve only this comparison):
- **Cycles at T = 1 (p_share ≥ 0.99) agreed, as expected:** 9 cells, median |Δ| 0.5%, max 3.3%. The max is HNSW with prefetch, lower in the exclusive runs.
- **Wall-clock QPS also agreed, except flat's:**
  - T = 1 (filtered): median 0.8%, max 3.7%.
  - T = 2 / 4 for IVF-Flat, IVF-PQ and HNSW: median 1.9%, max 4.8%.
  - T = 8: median 2.6%, max 5.4%.
  - Sustained minute 1: within 0.2–4.2%; exclusive was lower in all 7 cells (one run each).
- **Flat disagreed in both QPS and cycles:**
  - QPS +41% / +115% / +71% at T = 2 / 4 / 8.
  - Cycles per query +12% / −40% / +25%. Multi-thread cycles per query sums all threads, including E-core threads and stalls, so it is not clock-independent.
  - Unfiltered flat T = 1 QPS differed by +9.3% at equal cycles (+0.2%); the p_share filter dropped those reps (5 of 25).
  - Flat ran first (15:10–15:44), in the window the LOG names.
- **Conclusion:** "cycles agree, QPS doesn't" held for flat T = 1 only. Elsewhere the contamination moved both by at most ~5%, and in flat's multi-thread cells it moved both a lot. The contaminated numbers are superseded.

**In one line:** under load, HNSW with prefetch serves the most queries: 30.3K QPS sustained at recall 0.975 and 17.2K at 0.993 on 4 threads. IVF-Flat hits a bandwidth wall at ~57 GB/s of list reads (6.0K / 3.1K QPS). IVF-PQ is the only index whose sustained QPS falls with the clock, and it passes IVF-Flat only when E-cores join at T = 8.
