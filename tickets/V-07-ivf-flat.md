# V-07: IVF-Flat index (k-means partitions, contiguous posting lists)
Status: in-progress | Milestone: M2 | Depends on: V-06

## Question
How much exact-scan work does partitioning remove, and what recall does it cost? This is the first "scan-shaped" approximate index.

## Refined
- `src/index/ivf.rs`: k-means (Lloyd's, seeded init, fixed iteration count; trained on a sample when n is large, sample size recorded). Assign every base vector to its nearest centroid.
- **Layout decision under test:** posting lists stored as **reordered contiguous copies** of the vectors (plus an id map), so a probe is one sequential block. That doubles RAM while the base is also loaded; record it.
- Search: distances to all centroids → take `nprobe` nearest → scan those lists with the kernel and engine picked at M1 → top-k.
- Sweep: nlist ∈ {√n/4, √n, 4√n} (rounded), nprobe ∈ {1, 2, 4, 8, 16, 32, 64, 128} (capped at nlist). Ladder 10K → 100K → 1M SIFT.
- Per config report: recall@10 (tie-aware, `bench::recall_at_k`), QPS, p50/p99, vectors scanned per query, list-size distribution (min/median/max), build time, index bytes.
- Harness: `run_config` asserts recall 1.0, so add an approximate variant that reports recall instead (one function; don't fork the harness).

## M1 carry-over (architect, 2026-11-24)
- List scans use the M1 winner: single-thread push/vectorized, NEON, batch 1024 (V-03/V-04/V-06). No volcano here; that's V-10.
- Report **cycles per scanned vector** next to ns (CLAUDE.md Evidence). Single-thread ns via `table.py --min-pshare 0.99 --min-ghz 3.3` = burst. Centroid distances count as scanned vectors in a separate column.
- nq: keep every timed cell ≥100 ms; fast configs at low nprobe need more passes, not fewer queries. Ground truth exists for 1,000 queries per rung, so use all of them.
- k-means training and list building are not timed cells: report build time once per (rung, nlist), unfiltered, with the clock marker before and after, labelled sustained.
- RAM at 1M: base 512 MB + reordered copy 512 MB. Check peak RSS at 100K first and record it (`/usr/bin/time -l`).
- Training sample: at most 64·nlist and at most n vectors; 10 Lloyd iterations unless the reviewer asks for more. Record both values.

## Hypotheses (from the lesson, Chapter 8)
- Scanned vectors per query ≈ n·nprobe/nlist, and ns per scanned vector stays near the M1 flat-scan cost (~36 cycles, ~10.5 ns burst per vector at d=128; V-06), because lists are contiguous.
- Recall loss comes from queries near partition boundaries; it falls as nprobe grows. List-size skew (k-means imbalance) sets the p99.

## Acceptance criteria
- [x] Test: with nprobe = nlist, results equal brute force (ids, ties broken like `data::topk`)
- [x] Test: k-means on hand-made clusters recovers them
- [ ] Recall/QPS table per (rung, nlist, nprobe) in `results/V-07/`, gated runs
- [ ] Answer: ns per scanned vector vs V-01; recall vs nprobe; where IVF beats Flat (Flat from V-06) at recall ≥ 0.9, 0.95, 0.99

## Work log
- 2026-11-24 (code, untimed; for code review before any timing):
  - **Index.** `src/ivf.rs`: `kmeans` and `Ivf::{build, probes, search, list_len, bytes}`; notes in `src/NOTES.md`. `data::splitmix64` was factored out of `data::synthetic`; synthetic output is unchanged, since it is the same stream and the same `>> 57`.
  - **Tests.**
    - `all_lists_probed_equals_brute_force`: 300 integer points with many ties, nlist ∈ {1, 3, 17}, k ∈ {1, 10, 300}. Ids equal `data::topk` and the scan covers all 300.
    - `kmeans_recovers_hand_made_clusters`: 4 blobs at the corners of a 1000-side square, radius ≤ 4. Each centroid lands within 5 of a distinct corner.
    - 17/17 tests pass; build and clippy (all targets) are clean.
  - **Harness.** `bench::run_config` and the new `bench::run_config_approx(label, r, k, scanned, search)` share one private `measure`. The exact variant asserts recall = 1.0; the approximate one returns recall and prints `ns_per_scanned` / `cycles_per_scanned`. The exact line format is unchanged. `table.py` derives `ghz` for `cycles_per_scanned` too.
  - **Binary.** `src/bin/ivf.rs <n> <nq>`: SIFT, NEON, k = 10. nlist ∈ {√n/4, √n, 4√n} rounded, with sample = min(64·nlist, n) and 10 iterations, seed 7. Each build prints `build_s`, `index_bytes`, list min/median/max, and the clock marker before and after; that line is not a timed cell and is reported as sustained. Then nprobe ∈ {1, 2, …, 128} ≤ nlist, each a `run_config_approx` cell.
- 2026-11-24 (code-review fixes):
  - `table.py` skips `build ` lines (build_s is never pooled); `scripts/v07-build.py` summarizes them per nlist.
  - The cost denominator is now **touched = list rows scanned + nlist centroid distances** (`ns_per_touched` / `cycles_per_touched`), with `scanned_per_query` and `nlist` as separate label columns.
  - `Ivf::scanned()` is the only place scanned rows are counted (`search` returns ids only).
  - `centroids_per_query` was dropped, and the binary now takes `ivf sift <n> <nq>` like `engines`.
  - **Control cell in the same process:** `control vectorized neon batch=1024` (cycles/row) vs `control ivf neon nlist=1 nprobe=1` (cycles/touched, n + 1). The bounds-checked id load stays: an unsafe `get_unchecked` variant made no difference in an unsaved 10K smoke run (35.6–35.7 cycles/touched both ways, against 35.3–35.4 cycles/row for vectorized). The gated control cells below are the evidence.
  - **Declined (architect):** replacing `probes()` with `data::topk`, because it would lose the kernel choice for up to 4,000 centroid distances per query.
  - 17/17 tests pass; build and clippy (all targets) are clean.
- 2026-11-24 (gated timing, binary built at efa1171, 16:32:09):
  - **Source vs binary.** All 10K and 100K runs started after that build. A later source-only edit (moving `sample_ids` from `ivf.rs` to `data.rs` for V-14) was **not rebuilt**, so these runs measured efa1171 exactly. The V-14 code is uncommitted and stays out of the V-07 binary until V-07 timing is done.
  - **10K:** `scripts/gated.sh results/V-07 n10000- /usr/bin/time -l target/release/ivf sift 10000 1000`, kept 5/8 (3 end markers at 1,055–1,403 ns). Power: AC, `lowpowermode 0`.
    - Tables: `table_10000.txt` (`--min-pshare 0.99 --min-ghz 3.3`, burst ns: 446 of 550 reps kept) and `table_10000_cycles.txt` (`--min-pshare 0.99`, cycles). Build: `build_10000.txt`.
    - Control: vectorized 35.33 vs IVF nlist = 1 35.60 cycles per row/touched (+0.8%).
  - **100K:** same command with 100000, kept 8/8, AC. Peak RSS 155–172 MB (`maximum resident set size` in `n100000-1_run*.txt`), for a 51 MB base + 51 MB copy.
    - The clock filter drops 811 of 1,000 reps, so ns comes from few reps; compare in cycles (`table_100000_cycles.txt`). Burst ns: `table_100000.txt`.
    - Control: vectorized 36.92 vs IVF nlist = 1 35.80 cycles (−3%).
    - Build (`build_100000.txt`, sustained, ungated): nlist 79 / 316 / 1265 take 0.12 / 1.49 / 17.3 s median.
  - **Projected 1M RSS:** ~1.2 GB (512 MB base + 512 MB copy + 131 MB training sample at nlist 4000). Fine for 16 GB.
  - **1M: blocked.** At 21:28 `bench.sh` refused to start because the machine is on battery (`stopping n1000000-1 before run 1`); the empty power file was deleted. To run on AC: `scripts/gated.sh results/V-07 n1000000- /usr/bin/time -l target/release/ivf sift 1000000 1000`.
