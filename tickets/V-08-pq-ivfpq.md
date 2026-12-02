# V-08: product quantization (PQ) and IVF-PQ with re-ranking
Status: done | Milestone: M2 | Depends on: V-07

## Question
How much memory can compression save, what recall ceiling does it impose, and what does re-ranking with full vectors cost?

## Refined
- `src/index/pq.rs`: split d into m subspaces, k-means with 256 centroids per subspace (8-bit codes). Search by asymmetric distance (ADC): per query, an m×256 table of sub-distances; a code's distance is m table lookups summed.
- IVF-PQ: encode residuals (vector − its IVF centroid) in V-07's lists.
- Re-rank: take the top R by ADC, recompute exact distances from the base vectors (random reads), return top-k. R ∈ {k, 4k, 16k, 64k}.
- Sweep m ∈ {8, 16, 32} at d=128 (16, 8, 4 dims per subspace), nprobe as V-07. Ladder 10K → 100K → 1M.
- Report: code bytes vs float bytes, recall@10 before and after re-rank, ns per code scanned, re-rank ns per candidate, build time.

## Hypotheses
- Memory 16–64× smaller than f32 (128·4 B → m B per vector).
- PQ alone has a recall ceiling well below 1.0; re-ranking recovers it at a cost of R random reads into the base (DRAM-latency rung, ~114 ns each when cold, T-01).
- ADC scanning is table-lookup bound, not FMA bound, so it will **not** get V-01's SIMD speedup unless codes are laid out for SIMD lookup (e.g. 4-bit fast-scan). Measure first; build fast-scan only if earned.

## M1 carry-over (architect, 2026-11-24)
- Compare in cycles (per distance / per query) alongside ns; single-thread ns is burst (`--min-ghz 3.3`); any QPS used for a capacity claim needs a ≥60 s sustained run (V-12). Multi-thread cells: unfiltered ns + p_share. Build times are sustained, unfiltered.

## Architect notes (2026-11-25, after V-07 and V-14 code)
- **Re-rank baseline.** The "~114 ns, T-01" figure is a dependent pointer chase on this machine (`../experiments/T-01`), not a row read (correction of an earlier note that called it non-local). Re-rank cost per candidate is compared against V-14's random-independent and dependent cells for the same rung, which are local. Re-rank reads are independent (all R ids are known up front), so V-14's random-independent cell is the prediction.
- **Reuse V-07.** Use `Ivf`'s k-means, lists and probe selection, and V-07’s control-cell pattern. The control is PQ with m=d at nlist=1 in the same process: SIFT components are integers 0–255, so 1-dim subspaces with 256 centroids can be exact. Its recall should be 1.0 when k-means finds every value, and its cycles per code give the lookup cost against flat’s 36.
- **Cost denominator.** Report touched = codes scanned + nlist centroids + m×256 table entries per probe (residual tables are per list), each counted in its own column.

## Acceptance criteria
- [x] Test: with m = d (1-dim subspaces) and 256 ≥ distinct values per dim on a tiny integer set, ADC distances are exact
- [x] Recall/memory/QPS table in `results/V-08/`
- [x] Answer: the recall ceiling per m, the re-rank cost per candidate vs V-14's random and dependent cells (row reads, not V-01's streaming cost: re-rank reads are scattered), and when PQ is worth it

## Work log
- 2026-11-25 (code, untimed; the machine is on battery and V-14 timing goes first on AC):
  - **Index.** `src/pq.rs`: `Pq {train, encode, decode, table}`, `adc`, and `IvfPq {build, search, scanned, bytes}`; notes in `src/NOTES.md`. It reuses `ivf::kmeans`, `ivf::nearest` (now `pub(crate)`), `Ivf::build`, `Ivf::probes` and `Ivf::scanned`, with no new traits. Codes are stored in V-07's list order, and re-ranking reads the base by original id.
  - **Tests.** 22/22 pass; build and clippy (all targets) are clean.
    - `one_dim_subspaces_on_small_integers_are_exact`: m = d on 64 integer rows. ADC equals the exact distance, and ADC-only search equals `data::topk` for k = 1, 10, 64.
    - `adc_equals_exact_distance_to_the_decoded_vector`: m = 4 IVF-PQ; ADC equals l2sq(residual query, decode(code)) within 1e-4 relative.
    - `rerank_with_every_candidate_equals_brute_force`: rerank = n with all lists probed equals `data::topk`.
  - **Binary.** `src/bin/pq.rs`, run as `pq sift <n> <nq>`:
    - A same-process control `vectorized neon batch=1024`, then a control `ivfpq nlist=1 m=128` (m = d) with no re-rank.
    - Then m ∈ {8, 16, 32} at nlist = round(√n), each built once, with nprobe ∈ {1, 4, 16, 64} × rerank ∈ {0, 10, 40, 160, 640} (0 = ADC only).
    - Build lines report `build_s`, index/code/float bytes and markers (sustained, ungated). Cells use `run_config_approx` with touched = scanned + nlist + m·256·nprobe.
  - **Functional smoke run** (unsaved, on battery; recall only, not timing):
    - At 10K the m = d control reaches **recall 0.975, not 1.0**. 1-dim k-means with 256 centroids, initialized from 256 random sample rows, does not place a centroid on every distinct SIFT value: duplicated common values take the slots, so rare values share a centroid. Per the architect's note, 1.0 holds only "when k-means finds every value", and here it doesn't. **For the architect:** keep this as the measured control, or seed 1-dim codebooks from distinct values?
    - Same run: m = 32, nprobe = 16, rerank = 40 → 0.995.
  - **Projected peak RSS at 1M:** ~1.2 GB during the build. That is base 512 MB (kept for re-rank) + `Ivf::build`'s reordered copy 512 MB + codes up to 128 MB (the m = 128 control) + ~40 MB of training samples. After the build, about 0.55–0.65 GB. Check at 100K first (`/usr/bin/time -l`).
  - **Pending:** gated runs 10K → 100K → 1M on AC after V-14: `scripts/gated.sh results/V-08 n<N>- /usr/bin/time -l target/release/pq sift <N> 1000`.
- **Architect decision (2026-11-25): keep the m=d control as measured.** Lloyd's k-means seeded from sample rows doesn't put a centroid on every SIFT value (an unsaved 10K run gave recall 0.975), so the control measures k-means quality as well as lookup cost. Exactness is already covered by the unit test, and seeding the 1-dim codebooks from distinct values would be control-only code. Report the gated recall as measured.
- **For the Answer (architect, from the code review, 2026-11-25):**
  - `cycles_per_touched` mixes three kinds of work (code lookups, table entries, centroids), so quote cycles per query and split it by part by differencing configs. Never quote a single per-unit cost.
  - Report memory both with and without the f32 base: re-ranking needs the base in RAM, so the 16–64× saving is for the index only.
  - Plan for ~1.6 GB peak RSS at 1M (V-07 measured 1.20–1.57 GB against a 1.2 GB projection).
- 2026-11-25 (review follow-ups):
  - New test `adc_search_matches_an_independent_per_list_reference`: nlist = 6, m = 8, rerank = 0, nprobe ∈ {1, 3, 6}. `search()` must equal a reference built from each probed list's own residual table, ranked by (adc, id). 23/23 tests pass; build and clippy are clean.
  - `codes` is pre-sized to n·m.
  - Simplicity: the `IvfPq::scanned` forwarder is gone (the binary calls `idx.ivf.scanned`); `decode` is test-only; the nlist = 1 zeroing has an "m = d control: plain PQ" comment; pq.rs:25 and bin/pq.rs:31 are wrapped. `rerank = 0` stays as is.
- 2026-11-30 (gated runs, AC, `lowpowermode 0`; `scripts/gated.sh results/V-08 n<N>- /usr/bin/time -l target/release/pq sift <N> 1000`):
  - Kept 6/8 at 10K, 8/8 at 100K, 7/8 at 1M (run2 end marker 933 ns). 1M runs took 19–39 min each.
  - Peak RSS (`maximum resident set size`, as in V-07): 148–170 MB at 100K, **1.10–1.22 GB at 1M** (under the 1.6 GB plan).
  - Saved: `table_<n>{,_cycles}.txt`, `summary_<n>.txt`, `speedup.txt` (`v07-speedup.py` now also reads IVF-PQ rows, touched incl. table entries; V-07 output unchanged), `split.txt` (`scripts/v08-split.py`).
  - At 1M the burst filter (`--min-ghz 3.3`) keeps only n=3–4 reps for several cells; every claim below is in cycles.

- 2026-11-30 (review follow-up, re-fit at 1M, rerank = 0, per-entry table cost forced to 7 / 9 / 11 cycles): per-code cost m=8 19.9 / 16.2 / 12.4, m=16 34.4 / 26.8 / 19.3, m=32 60.6 / 45.5 / 30.4; max fit error 1.7–4.1% at 7 or 11 vs 0.1–0.7% at 9; cells' min–max spread 1.5–4.0% (`split.txt`, forced lines; spreads from `table_1000000_cycles.txt`).

- 2026-12-02 (note after close; the Answer is unchanged): V-15's insert path gives an independent per-entry table cost. Encoding one residual at m = 16 computes the same 4,096 sub-distances as one ADC table and costs 9.36–9.45 cycles each (`tickets/V-15-write-path-freshness.md`, work log), consistent with this ticket's m = 16 free fit (9.15 at 1M) rather than its forced 7 or 11. This ticket's own data still does not identify the split.

## Answer (2026-11-30, revised after review)
All in cycles per query, from `results/V-08/{speedup,split}.txt` and `summary_<n>.txt`. nlist = 1000 at 1M, 316 at 100K.

**Recall ceiling without re-rank** (nprobe = 64, where more probes stop helping):

| m (bytes/vector) | 100K | 1M |
|---|---|---|
| 8 | 0.448 | 0.361 |
| 16 | 0.624 | 0.551 |
| 32 | 0.754 | 0.707 |

PQ alone can't rank SIFT's top 10; every cell at recall ≥ 0.9 re-ranks. The drop from 100K to 1M also mixes in the probed fraction (64 of 316 lists vs 64 of 1000).

**Cost per code.**
- Control: plain PQ with m = d (nlist = 1) costs 262 cycles per code at 1M, against 35 for the same process's NEON float scan. Its recall is 0.968, not 1.0, because k-means leaves some rare SIFT values without a centroid (the architect kept this control rather than seeding codebooks from distinct values).
- Sweep: per-probe cost (that probe's codes plus its m×256 table) is 36K / 66K / 122K cycles at m = 8 / 16 / 32 for ~1,070 codes (nprobe 16 → 64). V-07 scans a float code in ~38 cycles, so those codes would cost ~41K.
- **How per-probe cost splits between table and codes is NOT identified.** Both grow with nprobe. At 1M, forcing the per-entry cost to 7 or 11 cycles still fits with 1.7–4.1% max error, about the cells' own 1.5–4.0% min–max spread (`split.txt`); at 100K the free fit gives an implausible 73 cycles per code at m = 32, so 100K is left out of the per-code estimate.
- No scalar-vs-SIMD ADC cell was run; fast-scan is not built.

**Re-rank:** 829–1,161 cycles per candidate at 1M (rerank 160–640, nprobe ≥ 16). The prediction was V-14's random-independent cell (309–323 cycles NEON at 1M): **missed by 2.6–3.8×**. It is also above V-14's dependent cell (616), so the excess is not the reads alone. The difference includes keeping a size-R heap over every scanned code; the split is not measured.

**Against IVF-Flat (V-07), speedup vs Flat** (each ticket's own Flat control, 36.2M vs 35.2M cycles, 3% apart):

| recall | IVF-Flat | IVF-PQ |
|---|---|---|
| ≥ 0.90 | 61.8× | 30.1× |
| ≥ 0.95 | 35.7× | 12.1× |
| ≥ 0.99 | 20.1× | 7.2× |

V-07's best cells use nlist = 4000 (1265 at 100K). At the same nlist = 1000 and nprobe = 64 (69.7K codes), both reach recall 0.995: IVF-Flat 2.67M cycles, IVF-PQ (m = 16, rerank 640) 4.86M. At 100K: 19.5× vs 4.5× at ≥ 0.95 (same nlist caveat). At 10K IVF-PQ is slower than Flat (0.6–0.8×).

**Memory.** Index alone at 1M: 12.7 / 20.7 / 36.7 MB (m = 8 / 16 / 32) against 512 MB of floats, 14–40× smaller. With the base kept for re-rank: 525–549 MB, more than IVF-Flat's 516.5 MB.

**When PQ is worth it.** In RAM, with this implementation (one residual table per probed list), never on cycles: at equal recall it costs 1.8× IVF-Flat or more. One table per query (precomputed residual terms) is NOT VERIFIED and could change the per-probe cost. PQ's case is memory: the index stays resident and the f32 base goes to SSD for re-rank. That is M4; the SSD re-rank cost is NOT VERIFIED here.

**Open (not blocking):** a direct table-only cell would identify the table/code split; add it when V-08 is next rebuilt (V-15 rebuild check).
