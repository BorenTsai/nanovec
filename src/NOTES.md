# src notes

## kernels.rs (V-01)
- **All three versions use fused multiply-add** (`f32::mul_add` / `vfmaq_f32`), so they differ only in vector width and summation order, not in rounding per term.
- **Why the scalar version stays scalar.** Without fast-math, Rust/LLVM must keep the one accumulator's additions in source order, and NEON has no in-order vector reduction. So LLVM cannot vectorize the loop. That is not just assumed: `results/V-01/asm/l2sq_scalar.s` shows one `ldr s / fsub s / fmadd s` per element and zero `.4s` instructions. Each element waits on the previous `fmadd`, so the loop is latency-bound, which is what "no SIMD" costs in practice.
- **Why the auto version vectorizes.** 16 independent partial sums (`[f32; 16]`) are a reordering the source already spells out, so LLVM maps them onto 4 × `float32x4` accumulators (`fsub.4s` + `fmla.4s`). The final 16 → 1 sum stays in source order (scalar `fadd`s), a fixed per-call cost that shows at small d.
- **NEON version.** The same 4 × 4-lane accumulators, plus a 4-wide loop before the scalar tail; the horizontal sum uses `vaddq` + `vaddvq`. The 4-wide loop is kept because, under the clock-marker gate, it measurably helps at d = 100 (GloVe-100's dimension, where a 4-element tail is left). NEON with the loop / without it was 0.90–0.95 for l2sq in L1 in 7 of 8 processes, and 3–7% faster overall (`results/V-01/neon_ab_paired.txt`, `table_ab.txt`, built from `neon_ab.patch`).
- Ground truth and recall use `l2sq_auto`; the old `data::l2sq` was removed. Results are exact on SIFT's integer data whichever kernel is used, and the 10K/100K ground-truth files stayed byte-identical (`results/V-01/gt_sha256_l2sq_auto.txt`).
- **Test tolerance:** `1e-5 · max(|result| or Σ|terms|, 1) · √d`, because only the summation order differs. A second test uses small-integer inputs, where every partial sum is exact, and requires bit-for-bit equality.

## bench.rs: core-type counters (V-13)
- **Source.** `RusageInfoV6` copies `struct rusage_info_v6` field for field from `$(xcrun --show-sdk-path)/usr/include/sys/resource.h` (macOS SDK, Xcode on this machine): `ri_uuid[16]`, then 47 named `uint64_t` fields from `ri_user_time` to `ri_interval_max_neural_footprint`, then `ri_reserved[9]`. A `const` assert pins the size to 16 + 56 × 8 = 464 bytes. It is read with `proc_pid_rusage(getpid(), RUSAGE_INFO_V6 = 6, …)` from `libproc.h`, as raw FFI with no new dependency.
- **What is reported.** `reps()` reads `ri_cycles` / `ri_pcycles` before and after every timed rep. Each cell then prints `p_share` (Δpcycles / Δcycles) and `cycles_per_row` (`run_config`) or `cycles_per_dist` (`kernels` lines), one value per rep.
- **Process-wide counters.** They cover every thread of the process, so for a multi-threaded cell (morsel, static, `clock` with T > 1), p_share is the P-core share of all workers' cycles together, not one thread's placement. For the same reason `clock` prints only each thread's own marker ns plus the process-wide p_share. It prints no cycles per distance, because process cycles divided by one thread's distances is meaningless when T > 1.

## ivf.rs (V-07)
- **Build.** A seeded sample of `min(64·nlist, n)` base rows (partial Fisher-Yates over a `data::splitmix64` stream) trains Lloyd's k-means: seeded init from `nlist` sample rows, a fixed number of iterations, f64 sums, and an empty cluster keeps its previous centroid. Every base row is then assigned to its nearest centroid (lowest index on ties) and copied, by a stable counting sort, into a **reordered contiguous array** (`data`) with an id map (`ids`, ascending within each list). That copy doubles base RAM; `Ivf::bytes()` counts it.
- **Search.** Distances to all `nlist` centroids are taken, then the `nprobe` nearest by (distance, list) are probed. Each probed list is scanned in 1024-row batches, with a distance column from the kernel folded into the shared `push_topk` heap by **original id**, so ties break exactly like `data::topk`. That is why the test can require equal ids at nprobe = nlist.
- **Engine choice.** The scan is the M1 batched pattern (distance column per 1024 rows, then fold) written as a loop, not V-04's boxed push pipeline. That pipeline keys rows by `first_id + i` (contiguous ids), which a reordered list doesn't have. V-04 measured batched pull vs push within 1% in cycles at chunk 1024, so the operator boxes are not what is being tested here.
- **Reported costs.** `ns_per_touched` / `cycles_per_touched` divide whole query time by the vectors touched: list rows scanned (`scanned_per_query`, the mean of Σ probed list lengths, `Ivf::mean_scanned`) plus the nlist centroid distances. Scanned rows and nlist stay separate columns in the label. A same-process control cell (nlist = 1, nprobe = 1 vs `vectorized::search` at batch 1024) checks that the IVF scan loop costs what the M1 winner does per vector.

## access.rs (V-14)
- **Patterns.** `contiguous` and `random` share one loop (`score`): i = 0..n in `batch`-row distance columns, with row `i` (contiguous) or `perm[i]` (random; a precomputed seeded permutation, `data::sample_ids(n, n, 11)`, so addresses are known in advance). That way batch 1 differs only in where the row index comes from. `dependent` picks each next row from the distance just computed. Contiguous and random run one-at-a-time (`batch` = 1) or as 1024-row distance columns; dependent is one-at-a-time by construction. All three return the f64 sum of distances (the `black_box`ed sink), which on integer data is exact and order-independent; that is how the test checks contiguous = random.
- **Deviation from the ticket's formula.** The ticket specifies `next = splitmix64(row ^ dist.to_bits()) % n`. With a fixed query that is a fixed function of `row` alone, so the walk enters a cycle after about √(πn/2) steps: ~1,250 distinct rows at n = 1M, which would sit in cache and defeat the experiment. The test caught this at n = 500, where the walk visited ~30 rows. `next_row` therefore also mixes in the step index (`row ^ dist_bits << 32 ^ step`), which keeps the data dependency (the address still needs the distance) while visiting rows ~uniformly. Accepted by the architect (5daabe1).
- **Control `dependent_l2`.** The same `n`-step walk over only the first 2,048 rows (1 MB at d = 128, 6 MB at d = 768; both fit the 16 MiB P-cluster L2). It measures the hash, the udiv and the kernel call without DRAM misses, so it can be subtracted from the `dependent` cell. Its output line has `rows=2048`.

## pq.rs (V-08)
- **PQ.** `Pq::train` runs `ivf::kmeans` once per subspace (m subspaces of d/m dims, min(256, rows) centroids, 8-bit codes). `table(q)` fills an m×256 ADC table of squared sub-distances, and `adc(table, code)` is m lookups summed.
- **IVF-PQ.** `IvfPq::build` reuses `Ivf::build`, so V-07's centroids, lists, id map and `probes()` all carry over. It encodes each row's residual (v − its list centroid) and then **frees the reordered float copy** (`ivf.data`), so the index holds codes, ids, centroids and codebooks only. At nlist = 1 the centroid is set to zero, which makes it plain PQ over all n codes: that is the m = d control. PQ trains on min(64·256, n) residuals sampled from the list order.
- **Search.** For each probed list, compute the residual query q − c_l and that list's ADC table (m·256 entries per probe), then scan the list's codes into a heap of the best `rerank` (or k) by ADC, keyed (ADC, original id). With `rerank` > 0 the candidates are re-scored exactly from the **base by original id** (independent random reads; all R ids are known up front), and the top k by (distance, id) is returned.
- **Cost denominator.** touched = codes scanned + nlist centroids + m·256·nprobe table entries; each part has its own label column. Re-rank reads are separate: compare the same config at rerank = R vs 0.
- **Peak memory during build.** Base (kept for re-rank) + `Ivf::build`'s reordered copy + codes, until the copy is freed.

## pq.rs: per-query tables (V-17)
- **Distance.** With r̂ = decode(code) and c the list centroid, ‖q − c − r̂‖² = ‖q − c‖² + (‖r̂‖² + 2⟨c, r̂⟩) − 2⟨q, r̂⟩ (the standard IVFADC split; design guidance, not evidence). A code scores `cd + term − 2·adc(table, code)`:
  - `cd` = ‖q − c‖² is the probe's centroid distance from probe selection: `Ivf::probe_dists` returns (distance, list) and `probes` now wraps it, so nothing is recomputed.
  - `term` = ‖r̂‖² + 2⟨c, r̂⟩ (`Pq::term`) is one f32 per row, summed per subspace straight from the codebook rows, so it needs no decode and allocates nothing (V-15 times `insert`). `build` fills `terms` (list order) and `insert` fills `tail_terms` (V-15). `bytes()` counts them (4 B per row); the build line prints `term_bytes`.
  - ⟨q, r̂⟩ is m lookups summed in one m×256 table per query, shared by every probe: `Pq::table` (V-08's function) with `dot_neon` as the kernel.
- **Everything else as V-08.** `search_query_table_with` probes the same lists in the same order, skips tombstoned ids before scoring, keys the heap by (distance, id) and re-ranks through the same `finish` (V-08's re-rank tail, moved unchanged). Ids therefore equal V-08's unless two candidates' distances are within float rounding of each other.
- **Kernels.** The table and the terms always use `dot_neon`; the `kernel` argument still picks the l2sq for probes, V-08's tables and re-rank.
- **Paired cells (`bin/pq.rs`).** Every V-08 cell, label unchanged, is followed by its pair `ivfpq neon tables=per_query ...` with `table_entries` = m·256 and touched = scanned (all scored: no tombstones here) + nlist + m·256. The pair's label ends with `ids_equal`: the fraction of queries whose top-k ids equal V-08's exactly, computed once before timing. It sits after `table_entries` because `v07-speedup.py`'s regex expects `table_entries` right after `scanned_per_query`; that script's optional third argument filters labels (`tables=per_query` or `!tables=per_query`).
- **`pq sift <n> <nq> pairs`** runs only V-17's grid (architect, for gated-run length). It keeps the same-process flat control (so `v07-speedup.py` works) and skips the m = d control build, which V-08 measured and which costs ~584 s per 1M run. Then m 8/16/32 × nprobe 16/64 × rerank 0/160/640 run, each paired, plus the table-only cells. That is 43 cells against 131 without the argument.
- **Table-only cells.** Per build, `table_only l2sq_neon` (V-08's per-probe table kind, its open item) and `table_only dot_neon` (V-17's table) each build one m×256 table per query and nothing else. touched = m·256, so `cycles_per_touched` is cycles per table entry; recall prints 0 because nothing is searched.

## hnsw.rs (V-09)
- **Structure.** Each node gets a level drawn as floor(−ln U · mL), with mL = 1/ln M and a seeded splitmix64 U. Nodes are inserted in row order: greedy descent (ef = 1) above the node's level, then an `efConstruction` beam on each of its layers, heuristic selection of neighbours, and back-links. A back-link that overflows the cap re-selects that node's list with the same heuristic.
- **Adjacency.** Flat fixed-capacity arrays per layer, with no per-node allocation. Layer l keeps `slot[v]` (u32, NONE when v is absent), `len[slot]` (u16) and `nbrs[slot·cap ..]`, where cap is 2M on layer 0 and M above. Vectors stay in the base array, and `Hnsw::bytes()` counts adjacency only.
- **Neighbour selection.** Malkov & Yashunin's Alg. 4 heuristic: take candidates nearest-first and keep one only if it is closer to the new node than to every neighbour already kept. Then **keepPrunedConnections** fills the list up to the cap with the nearest pruned candidates. Without that fill, the first test found an unreachable node at M = 4, so layer-0 connectivity, and therefore the ef ≥ n exactness check, could fail. hnswlib omits the fill by default, so this is a deliberate deviation, accepted by the architect. **M vs cap (paper Alg. 1):** a new node selects M neighbours on every layer, layer 0 included, and keepPruned fills up to M. The 2M cap on layer 0 only bounds back-links: when an existing node's list overflows, `link` re-prunes it to the cap.
- **Counters.** `Stats { hops, dists }` per search. A hop is one expanded node: one greedy step on an upper layer, or one candidate popped on layer 0. **The chain is the hop count**: each expansion pops the best remaining candidate, which depends on the heap state the previous expansion's distances left, so no two expansions can overlap. `dists` counts kernel calls and is the cost denominator (touched).
- **Search state.** Visited marks are an epoch-stamped `Vec<u32>`, one per thread since V-10 (below), so a search allocates only its heaps.

## Write path (V-15)
- **Inserts.**
  - `Ivf::insert` assigns a row to its nearest fixed centroid and appends it to that list's **tail**, a per-list `Vec<f32>` plus ids. Rows stay contiguous within a tail, and the built array is never shifted. Flat is `Ivf` at nlist = 1 (V-07's control).
  - `IvfPq::insert` does the same and also encodes the residual with the fixed codebooks into `tail_codes[l]`.
  - `Hnsw::new(n)` draws every node's level and allocates all adjacency up front. `Hnsw::insert(v)` is the build step (`build` = `new` + insert 0..n in order, so the V-09 graph is unchanged), so later inserts in any order use exactly the build code path. `Hnsw::bytes()` therefore counts the allocated capacity for all n nodes, not just the inserted ones.
- **Deletes are tombstones** held by the caller and passed as `keep(id)` to `search_with` (`search` = `search_with(.., |_| true)`).
  - IVF-Flat still scores dead rows and only drops them before the heap.
  - IVF-PQ skips dead codes before ADC.
  - HNSW still expands dead nodes but never puts them in the result heap, so a beam over many tombstones does more work before it fills.
- **`Hnsw::bytes_used(inserted)`** is the adjacency a graph would allocate for only the inserted nodes, with one slot entry per node per layer. `bytes()` is the preallocated total for all n.
- **Live ground truth.** `data::topk_among(base, live_ids, q, k)` gives the exact top-k over the live set, ordered by (distance, id).
- **`src/bin/fresh.rs`**, run as `fresh sift <n> <nq> <random|drift|holdout>`:
  - **Build** Flat (`Ivf` at nlist 1), IVF-Flat (nlist = √n), IVF-PQ (m 16) and HNSW (M 16, efC 200) on the first n0 rows: half the rung, or the kept clusters in `holdout`.
    - IVF-PQ re-ranks 40 candidates at n ≤ 100K and 160 above (architect, phase 2). At 1M, 40 caps recall at 0.882 (`results/V-08/n1000000-1_run1.txt`), so the 0.95 pick would miss.
    - Flat is skipped above 100K (user decision, phase 2): it is a known linear control and would cost ~0.5 GB and minutes per 1M process.
    - `random`: build on the first half, and stream the second half shuffled (seed 13).
    - `drift`: reorder every row by distance to [1000]^d, build on the nearest half, and stream the rest outward.
    - `holdout` (V-19): `ivf::holdout` runs `ivf::kmeans` on every row (10 clusters, 10 rounds, seed 23) and assigns each row to its nearest centroid.
      - **Held out (B): the 2 smallest clusters** by row count (ties to the lower cluster id). The rows are reordered so the other 8 clusters (A) come first, both parts in rung order.
      - Build on A (n0 = |A|, not n/2) and stream B shuffled (seed 13) over the same 5 steps. The delete phase tombstones 10/30/50% of A.
      - On SIFT 100K, n0 = 85,914, so B is 14,086 rows (14%).
  - **Settings.** Fixed at build by `bench::pick`: the smallest nprobe / ef (ef from `hnsw::EF_SWEEP`) reaching recall 0.95 on the build-time live set. A miss is labelled `_target_missed`.
  - **Query groups (V-19), in every order.** "B queries" have more than K/2 of their exact top-K over all n rows among the streamed rows (ids ≥ n0). All n rows are the live set after insert5.
    - Streamed rows are the held-out clusters in `holdout`, the second half in `random` and the far half in `drift`.
    - Membership is fixed for the run, delete phase included. The `settings` line prints `b_queries` and `rest_queries`.
    - Every cell's label carries `recall10_b` and `recall10_rest`, computed in the untimed tombstone check. `recall10` stays the mean over all queries.
    - Rows and distances per query are split the same way, untimed, next to the all-queries fields (unchanged): IVF rows scanned `scanned_b`/`scanned_rest`, IVF-PQ rows scored `scored_b`/`scored_rest`, HNSW distances `dists_b`/`dists_rest`.
  - **Steps.** Stream 5 × 10%, then tombstone 10/30/50% of the initial rows (seed 17).
    - Each step prints `insert` lines (one-shot per step, not 5 reps), plus `bytes` and `lists` (min/median/max) lines.
    - It then runs one cell per index against ground truth recomputed for the live set.
    - Every cell first asserts, untimed, that no tombstoned id is returned.
  - **Counters per cell.**
    - IVF: `scanned_per_query`.
    - IVF-PQ: `scanned_per_query` (rows iterated) and `scored_per_query` (live rows ADC-scored); touched = scored + nlist + table entries.
    - HNSW: `hops_per_query` and `dists_per_query`.
  - **`control rebuild`** runs after insert5 and after delete50. It rebuilds IVF and IVF-PQ (centroids retrained) and HNSW on the live set, with HNSW inserted in a seeded shuffle (seed 19), since an insert-order rebuild equals the incremental graph by construction. Result ids are mapped back to rung ids.
    - One `control rebuild build_s` line gives each index's rebuild wall seconds, plus `cycles_*` and `p_share_*` like the insert lines (one-shot, `bench::once`). That is the price a periodic rebuild pays to remove the per-query tax, with no assumed clock.
- **`src/bin/buffered.rs`**, run as `buffered sift <n> <nq>`, HNSW only (M 16, efC 200):
  - ef is picked as fresh picks it: `bench::pick` over `EF_SWEEP` on the build half (architect, phase 2). One rule for both binaries keeps the B = 10% reference equal to fresh's insert1 HNSW cell at every rung.
  - The buffered side's graph never changes, so its `mean_stats` (hops and distances) are measured once, before the B loop.
  - Builds on the first half and takes fresh's random stream (seed 13). At B = 1, 2, 5 and 10% of n (nested; rows added incrementally) it measures two variants in one process.
  - **`buffered`:** the half graph plus the B rows in a Flat buffer.
    - The buffer is an `Ivf` at nlist 1, like fresh's Flat: inserts append to its one tail, and its scan breaks ties by id.
    - Each side returns its exact top k, and `topk_among` merges them by exact distance.
    - touched = graph distances + B. Not counted: the buffer's one centroid distance and the ≤ 2k re-scored candidates.
  - **`reference`:** a `clone()` of the half graph with the same B rows inserted.
    - Clone is identical by construction and cheaper than building twice with the same seed.
    - Each step's inserts print as `insert index=reference` (one-shot): the deferred merge cost per row.
  - Recall is against exact ground truth on the live set (first half plus the B rows) at each B.

## sq.rs (V-16)
- **Exactness.** SIFT's components are integers 0–255, so unit-scale u8 stores them exactly; `to_u8` panics on anything else. At d = 128 every squared distance is an integer below 128 × 255² = 8,323,200 < 2^24. So the kernel's u32 sum converts to f32 exactly, and every f32 kernel computes the same value whatever its summation order (V-01's note). Equal distances give equal heaps and equal ids at the same settings. The tests check this on SIFT rows and on synthetic integers with exact ties.
- **Kernel.** `l2sq_u8` does, per 16 bytes: UABD (|a − b|, exact in u8), UMULL/UMULL2 (squares widened to u16, at most 65,025), then UADALP (pairwise sums into u32 lanes). It keeps 4 accumulators over 32 bytes per iteration, V-01's NEON layout, plus a scalar tail.
  - UDOT (`vdotq_u32`) would square and sum in one instruction, but it is unstable on rustc 1.91 (E0658, `stdarch_neon_dotprod`). The widening intrinsics are stable, so no inline asm was needed.
  - Assembly: `scripts/v16-asm.sh` → `results/V-16/asm/`.
- **IVF-SQ8.** `IvfSq8::new` borrows an IVF-Flat (centroids, offsets, ids) and stores its list-ordered rows again as u8. Probes still use the f32 centroids and query, so the probed lists are V-07's. Tails (V-15 inserts) are not carried over.
- **One scan, kernels through pointers.** `ivf::scan<T>` is V-07's batched scan over one block of rows, shared by `Ivf::search_with` and `IvfSq8::search`. Both take their row kernel as an argument (`Kernel`, `Kernel<u8>`), so both call it through a pointer, one `blr` per row. A first version called `l2sq_u8` directly, which LLVM inlined; that pair would have compared call overhead and different code rather than bytes per row (V-16 review). `hnsw_search` takes its kernel the same way. `scripts/v16-asm.sh` checks every search path for indirect calls and for any inlined or directly called kernel.
- **Query conversion is timed.** `IvfSq8::search` and `hnsw_search` take the f32 query and convert it with `to_u8` inside the call: d checks and casts per query, counted in their cells.
- **HNSW-SQ8.** There is one graph, built from the f32 rows as V-09 builds it. `Hnsw::search_rows<T>` takes the rows and a `Kernel<T>`, so the same walk runs over u8 rows. `greedy` and `search_layer` became generic, with the kernel passed in; their loop bodies are unchanged, so V-10's prefetch merges mechanically.
- **`Kernel<T = f32>`** generalizes V-01's alias. `bench::kernel_cell` is generic over T, so the u8 kernel runs in V-01's harness unchanged.
- **Binary (`src/bin/sq.rs`).** In order:
  - Kernel cells with V-01's labels (`bytes_per_dist` 512 vs 128) and the flat control.
  - IVF at nlist = 4√n with nprobe 32/64/128, and HNSW at M 32 (efC 200) with ef 20/40/80: V-07's and V-09's 1M speedup configs. Each f32 cell is followed by its SQ8 pair, labelled with an untimed `ids_equal`.
  - Build lines print `*_rows_mod_128`; M2's cache line is 128 B (`sysctl hw.cachelinesize`), so "one line per u8 row" is checked, not assumed.

## Throughput (V-10)
- **Runner.** `bench::parallel(T, total, until, work)` runs `work(i)` on T scoped workers. Each worker calls `request_p_cores()` and claims i from one `AtomicUsize` (`fetch_add`) until i reaches `total` or the deadline passes. It returns the number of calls. Workers are spawned once per rep (≥ 100 ms) or per 5 s window, not once per query as in V-05.
- **One index, shared read-only.** Flat, IVF-Flat and IVF-PQ keep all per-query state inside the call, so they were already `Sync`. HNSW kept its visited marks in a `RefCell` field, which made `Hnsw` `!Sync`.
  - **Choice: a `thread_local!` `(Vec<u32>, stamp)`.** `search_layer` takes it, replaces it with n zeros if it is shorter than n, and puts it back. No signature changed and no graph is cloned.
  - **Stamps.** They keep counting on a thread across graphs, so stale marks from another graph never equal the current stamp.
  - **Cost.** Each new thread zero-allocates 4n bytes on its first search (4 MB at 1M), once per thread per rep. Estimated well under 1% of a ≥ 100 ms rep; **NOT VERIFIED** (not measured separately).
- **`src/bin/throughput.rs`**, run as `throughput sift <n> <nq> <flat|ivf|ivfpq|hnsw> <t>[,<t>…] [secs]`. One index family per process, built once, then its 1M cells for recall 0.95 and 0.99 (`results/V-07`, `V-08`, `V-09` `speedup.txt`):
  - **flat:** `vectorized::search` at batch 1024 (exact).
  - **ivf:** nlist = 4√n (4000 at 1M), nprobe 64 and 128.
  - **ivfpq:** nlist = √n (1000 at 1M); (m 8, nprobe 64, rerank 640) and (m 16, nprobe 64, rerank 640). That is two builds, one alive at a time.
  - **hnsw:** M 32, efConstruction 200, ef 40 and 80, each with prefetch off and then on. Sustained runs use prefetch on only (architect, 2026-12-02). Hops and distances per query come from `Hnsw::mean_stats`.
  - **Other rungs.** The nlist formulas give V-07/V-08's 100K builds (1265 / 316), while nprobe, rerank and ef stay at their 1M values.
- **Burst cells** (no `secs`). Recall over all nq queries on one thread (`bench::mean_recall`), then for each T `bench::reps` (passes double until ≥ 100 ms, then 5 reps); query i runs row i mod nq.
  - **Per rep:** `qps` (machine-wide), `gb_per_s`, `ghz_per_thread`, `p_share`, and `cycles_per_query`. `cycles_per_query` is summed over all threads; at T = 1 it is comparable with the speedup files' cycles/query.
  - **Tail.** At the end of a rep each worker can idle for up to one query, at most about (T − 1)/Q of the rep for Q queries per rep.
- **`ghz_per_thread`** = process cycles / (wall ns × T). This is V-05's ghz/T: a lower bound on the busy threads' clock (spawn, join and the tail add wall time without cycles), quotable only at p_share = 1.00 and T ≤ 4. The lines carry no `ghz` field, so `table.py --min-ghz` refuses them.
- **`gb_per_s`** is the index data a query reads, cached or not, times QPS:
  - **flat:** n·4d.
  - **IVF-Flat:** scanned·(4d + 4) + nlist·4d.
  - **IVF-PQ:** scanned·(m + 4) + (nlist + rerank)·4d.
  - **HNSW:** dists·4d; adjacency (about hops·2M·4 B) is left out.
- **Sustained** (`secs` given). For each cell and T: sleep 120 s (V-12: enough after 300 s of load), then `secs` of 5 s windows. Each window is one `parallel` call with a deadline.
  - **Line format.** Each window prints V-12's stream format, `t=… kernel=<cell> queries=… qps=… gb_per_s=… ghz=… p_share=…`, so `scripts/v12-stream-minutes.py` gives per-minute medians of GHz and GB/s for each cell.
  - **`kernel`** is the cell's label (with threads and recall) as one token: spaces become `/` and `=` becomes `:`.
  - **`ghz`** is per busy thread, like `ghz_per_thread` in burst lines; at T = 1 it matches V-12's stream `ghz`.
  - **QPS.** That script does not print QPS. Within a cell, GB/s = QPS × a fixed bytes per query, so the GB/s medians scale to QPS by the ratio `qps` / `gb_per_s` on any of the cell's window lines.
  - The lines have no comma lists, so `table.py` skips them.

## HNSW neighbour prefetch (V-10)
- **What.** With `Hnsw::prefetch` on (default off), each expanded node is handled in two steps. This covers every greedy step on the upper layers and every layer-0 pop.
  - First, `prefetch_rows` issues `PRFM PLDL1KEEP` for each 128-byte line of each neighbour's row, visited or not.
  - Then the unchanged V-09 loop scores them. With prefetch off, the only added work is one flag test per hop. Builds never prefetch: `new` starts with it off.
- **Stable Rust.** `core::arch::aarch64::_prefetch` is unstable on rustc 1.91 (E0658, feature `stdarch_aarch64_prefetch`), so the prefetch is stable inline `asm!` (`results/V-10/prefetch_evidence.txt`). Lines are 128 B (`sysctl hw.cachelinesize`). Addresses start at the line holding the row's first byte, so rows that are not aligned are covered too.
- **Checks.** `prefetch_changes_neither_results_nor_work` requires a prefetching `clone()` to return the same ids, hops and distances as the original. The two are searched in turn on one thread's visited marks. The disassembly shows PRFM, with a stride of 0x80, in `greedy`, `search` and `insert` (where `search_layer` is inlined). It also appears in an out-of-line `prefetch_rows`, which only `mean_stats` (the untimed label stats) calls.

## Datasets and metrics (V-11)
- **One kernel per set** (`bench::set_kernel`, carried as `Rung::kernel`): it is the distance for search, ground truth (`gt`) and tie-aware recall alike.
  - SIFT: `l2sq_neon`. Ground truth and recall used `l2sq_auto` before V-11; both are exact on SIFT's integer data, and the rebuilt `gt_10000`/`gt_100000` files are byte-identical (`results/V-11/gt_sift_unchanged.txt`).
  - GloVe-100 (angular): `bench::read_set` normalizes base and query rows on load (`data::normalize`, norm in f64), and the kernel is `neg_dot_neon` = −dot, which on unit vectors ranks by angle. Using the search kernel for ground truth too means a flat scan reproduces the ground truth bit for bit, so `run_config`'s recall = 1.0 assertion holds on float data.
  - `gt glove check` compares our full-set (1,183,514) top-100 with ann-benchmarks' neighbours, tie-aware under −dot in both directions.
  - Only `ivf` and `hnsw` take `glove` (`bench::start_any`); every other binary still searches with `l2sq_neon`, so `bench::start` rejects it.
- **IVF on GloVe** uses −dot in k-means, assignment, probing and the scan. Centroids are plain means (not renormalized), so assignment is by |c|·cos(x, c), not cosine alone; spherical k-means (normalized centroids) is not implemented.
- **`ivf … edge`** (V-11): the same controls, then nlist 8√n and 16√n with nprobe 1…512 (capped at nlist). At n ≥ 1M only 8√n runs (architect, 2026-12-03): 16√n's k-means (~35–47 min, NOT VERIFIED) waits until 8√n clearly beats 4√n at recall ≥ 0.95. **`hnsw … edge`** adds ef 1280 to the sweep. Default grids and output are unchanged.

## filter.rs (V-20)
- **Attributes.** One seeded value per base row.
  - `ts_column` is a permutation of 0..n: row `data::sample_ids(n, n, seed)[t]` gets t, the same generator V-21 uses. So `ts < m` matches exactly m rows.
  - `category_column` is u8 with 16 values, uniform.
  - There is no `tenant` column: no V-20 cell needs one, and a u32 equality test prices like `ts`'s compare.
- **Selectivity.** `window(j, of, n)` is "ts is in the j-th of `of` equal ranges of 0..n", written as one wrapping compare (`ts − start < width`, start = ⌈j·n / of⌉).
  - Window 0 is the ticket's `ts < t`, with t = ⌈n / of⌉. `of` = 2, 10, 100, 1000 gives 50 / 10 / 1 / 0.1%.
  - When `of` divides n, every window matches exactly n / of rows. A test checks every ts value against ⌊t·of / n⌋, and checks the window sizes.
  - `category == 3` is one ~6.25% predicate on a 1-byte column. Predicate lines print the exact `matches`.
- **Predicates** (cell 1), each writing into a caller's buffer:
  - `select_branchy`: `if keep { out[m] = i; m += 1 }`.
  - `select_branchless`: always writes `out[m] = i`, then `m += keep as usize`.
  - `bitmap_branchy`: clears the words, then `if keep { word |= bit }` in memory.
  - `bitmap_branchless`: builds each 64-row word from compares in a register, then stores it.
  - All four are `#[inline(never)]`, so `scripts/v20-asm.sh` can show each instance's loop. That costs one call per column pass. The asm decides whether "branchy" really branches: LLVM may turn a branch into a select.
  - **Asm** (`results/V-20/asm/*.s`, both instances of each), as labelled:
    - `select_branchy` and `bitmap_branchy` branch on the compare (`b.ne` for u8, `b.hs` for u32); the bitmap version then does `ldr`/`orr`/`str`.
    - `select_branchless` always does the `str`, then `cinc`; its only branches are the loop and an `out[m]` bounds check that is never taken.
    - `bitmap_branchless` is auto-vectorized at 16 rows per iteration (`cmeq.16b` for u8, `sub.4s` + `cmhi.4s` for u32, then per-lane `ushl` and `orr`), and its branches test only counters and chunk lengths. So branchless bitmap vs branchless selection vector also differ in SIMD: the selection vector loop is scalar.
  - The columns fit in the 16 MiB L2 (ts: 0.4 MB at 100K, 4 MB at 1M) and are re-read every pass, so these prices are expected to be compute-side, not DRAM (NOT VERIFIED: no cache counters).
- **Layouts.**
  - **contiguous:** `cluster_by` copies the base in key order (ties in id order), as IVF-Flat copies its lists. It returns the rows, the id map and the reordered key. A window is then one block of positions.
  - **scattered:** the base as loaded, with the identity id map. A window's rows are uniform random ids, visited in ascending order, because a predicate's selection vector is sorted. V-14's `random` visited a shuffled order instead.
  - Both layouts read `ids[p]` for every scored row (4 B per row), as IVF-Flat does.
- **Scans** (cells 2–3): exact top-k by (distance, original id) through `push_topk`, so ties break as in `data::topk_among`. Each matching row is one kernel call (no 1024-row distance column; V-14 measured batching at 1.01–1.08×).
  - `scan_selvec` scores the positions in a selection vector.
  - `scan_bitmap` streams positions 0..n, tests one bit per row and scores only set rows. That is n bit tests per query whatever the selectivity, as the ticket specifies; it does not skip zero words.
  - **`scan_selvec_touching`**, a control run on the scattered layout at 50% and 10% only, is `scan_selvec` plus a load (through `black_box`) of the first value of every row skipped before each match.
    - It tests the reviewer's hypothesis (NOT VERIFIED): at 50% the bitmap scan's bit test mispredicts about half the time, and the wrong path's loads touch the skipped rows, which helps the prefetcher.
    - If touching closes the gap to the bitmap scan, that supports the hypothesis.
  - **The kernel is called through a pointer**, as in IVF-Flat's search (V-16's asm summary). Each of the three scans, and V-14's `contiguous`, `random` and `dependent`, calls it with `blr` and has no kernel instruction inlined (second part of `results/V-20/asm_summary.txt`; `access.rs` is unchanged since V-14). The binary passes the kernel through `black_box`.
- **A timed pass is `of` queries, one per window, in a seeded order** (`sample_ids(of, of, 23)`).
  - Every row matches exactly once per pass, so a pass reads the whole base, like V-14's cells. Repeating one window would keep 0.1–1% of the rows in cache (51 KB–5 MB at 1M) and price L2 hits, not DRAM.
  - **The order is shuffled** so that in the contiguous layout, consecutive queries start at unrelated blocks. In window order, a pass would be one unbroken sweep, hiding each query's start-up cost.
  - The selection vectors and bitmaps of all windows are built before timing. The bitmaps take of·n/8 bytes (125 MB at 1M and 0.1%).
- **Per-query costs besides the rows.** Each query allocates its heap and its result. It also pushes about k(1 + H_m − H_k) candidates into the heap when distances arrive in random order: ~33 of the m = 100 rows at 100K and 0.1%, and ~56 of 1,000 at 1M. So at 0.1% the heap is a contributor (how much is NOT VERIFIED).
- **Units.** Predicate lines are per evaluated row (one column value). Scan lines are per matching row, n per pass. Per query = `cycles_per_row` × `matches_per_query` (= n / of).
- **One query** for all cells, as in V-14: which rows a pass scores does not depend on it, only the heap pushes do.
- **`bench::row_cell`** (`label`, rows per pass, pass) is V-14's cell loop moved from `bin/access.rs`; `filter` is its second user. `access`'s output keeps its labels and field names (`results/V-20/access_format_diff.txt`).

## Filtered search (V-21)
- **`src/bin/filtered.rs`**, run as `filtered sift <n> <nq>` (gated at 100K with nq = 500, below). k = 10. It reuses V-07's IVF-Flat (nlist 4√n, seed 7) and V-09's HNSW (M 32, efC 200, seed 7), so the unfiltered indexes are those runs' builds. A same-process flat control (`control vectorized neon batch=1024`) comes first.
- **Attributes** (synthetic, seeded; one value per row):
  - `ts` is V-20's `filter::ts_column(n, 31)`: a seeded permutation of 0..n, so it is uncorrelated with the vectors and any ts range of width m matches exactly m rows.
  - The **category** is the row's list in `Ivf::build(base, 16, 1024-row sample, 10 rounds, seed 23)`: a coarse k-means cluster, so it is correlated with the vectors. V-20's `category` also has 16 values but is random. Only the centroids and lists are kept (`data` is freed). V-20's `category_column` stays random, so V-21 keeps its own correlated category.
- **Query groups.** A query's group is its own category (nearest coarse centroid). Every filter is defined per group.
- **Filters.** Each has exactly m = round(s·n) rows, one ts range from each category's ts-ordered list:
  - **uncorrelated:** the ts window j·m ≤ ts < (j+1)·m with j = g mod n/m (two `partition_point`s per list), so groups get different rows.
    - The first version used `ts < m` for every query (review FAIL, 2026-12-09): small-m cells then re-read the same rows and priced cache hits. Scattered pre-filter at m = 10,000 showed 48.6 cycles/row uncorrelated against 161.6 near and 102.3 far (`results/V-21/smoke_100000_q500_summary.txt`).
    - **Still cached at small m.** 16 groups touch at most 16·m distinct rows, which fit in cache at 100K for small m, so small-m per-row prices stay optimistic there.
  - **near:** whole categories in order of centroid distance from the group's centroid (its own category first), the last one cut at a ts threshold. As a predicate: `category ∈ C or (category = c' and ts < t)`. Below one category's size (~6% here), it is a random subset of the query's own category.
  - **far:** the same, starting from the farthest category, so the query's own category is never included at s ≤ 50%.
  - **Check.** Each `(filter, selectivity)` prints `unfiltered_top10_in_filter`: the share of each query's unfiltered top-10 that its filter keeps. Expect ~s for uncorrelated, well above s for near, ~0 for far.
  - Selectivities with m < k are skipped (only 0.01% at 10K).
- **Each filter is held three ways** (`Filter`), built untimed:
  - `sel`: matching ids, ascending (the scattered layout's selection vector).
  - `pos`: positions in a copy of the base laid out as the categories' ts-ordered lists end to end (`Attrs::layout`: `lists.concat()` and a gather; its id list maps a position to a row id). Category c starts at `coarse.offsets[c]`, so every filter is at most 16 runs there: the contiguous layout. It costs one extra base copy.
  - `bits`: a `Vec<bool>` by id, the `keep` of in- and post-filter (as V-15's tombstones).
- **Strategies.**
  - **pre** (exact): V-20's `filter::scan_selvec`, one row at a time through a selection vector: `pos` with the layout's ids (contiguous), or `sel` with the identity id map (scattered). Contiguous and scattered differ only in the addresses, so these cells run the code V-20 prices.
    - The selection is given, as if from an attribute index: finding the matching rows is not in the timed cost.
    - **For the Answer** (architect, 2026-12-04): add V-20's measured predicate cost per row × n to pre-filter's cycles as an upper bound. A secondary index could bring it near zero, so the true cost lies between the two.
  - **in, IVF:** V-15's `search_with(keep)`. `ivf::scan` scores every probed row and applies `keep` after the kernel, so the filter saves heap pushes, not distances.
    - A variant that skips non-matching rows before scoring them is **not measured** here; V-20 prices that primitive (bitmap test inside a streamed scan).
  - **in, HNSW:** V-15's `keep` search, through `Hnsw::search_rows` with a distance budget (`hnsw_in`). Non-matching nodes are expanded but never returned. While fewer than ef matches have been found, every visited node stays a candidate, so a rare filter turns the search into a graph-wide walk; the cap below stops that.
  - **post, HNSW:** an unfiltered search returning its whole ef-beam, then the filter, keeping the first k matches. If fewer than k match, ef doubles and the search reruns from scratch.
  - **post, IVF:** the filtered rows of the nprobe nearest lists. If fewer than k come back, nprobe doubles (up to nlist) and the search rescans.
    - IVF-Flat scores every probed row either way, so ranking all of them and filtering after returns the same ids at the same scoring cost as `search_with`, which filters before the heap. The architect checked `ivf::scan` and confirmed this.
    - IVF post-filter is therefore in-filter plus retries; the large-heap version would only cost more.
- **Graph cap** (architect, 2026-12-04). Both HNSW strategies stop once a query has computed n/8 distances (`GRAPH_ROW`). A graph distance costs ~8 streamed rows (V-09 ~300 cycles at 100K–1M against V-14's 36), so past n/8 a graph query costs about a flat scan, which pre-filter or flat beats by construction.
  - **Where it cuts.** `search_layer` checks before each layer-0 expansion. A cut search overshoots by at most one expansion (≤ 2M distances), and post-filter passes each attempt only the budget left.
  - **Giving up.** A query that reaches the cap returns no ids, so it counts as a miss in recall. Its cell's label prints `gave_up_per_query`.
- **Sweeps.** IVF nprobe 1, 2, 4, … nlist; HNSW ef 10, 20, … n (for post-filter, the starting value). A sweep stops after the first cell that:
  - reaches recall 0.99 with one attempt per query (a larger setting only costs more);
  - gives up on half or more of its queries (review, 2026-12-09). Recall is then ≤ 0.5, and larger settings only give up more. Only graph cells can give up.
  - costs, **in its first attempt alone**, as much as exact pre-filter over scattered rows or a flat scan: first attempt's touched ≥ min(n, 8m) streamed-row equivalents. An IVF row counts 1; an HNSW distance counts 8 (`GRAPH_ROW`, as for scattered rows).
    - Such a cell is dominated by an exact strategy whatever its retries. Larger starting settings have larger first attempts.
    - First attempt, not total (review, 2026-12-09): post-filter's total falls as the starting setting rises, because there are fewer retries. In the q500 smoke, far 50% IVF post went 65,156 → 41,746 rows, and uncorrelated 10% HNSW post 7,598 → 3,557 distances. A total-cost stop could end a post sweep before its cheapest start.
    - For pre and in-filter, the first attempt is the whole cost.
  - `first_touched_per_query` in every label records the value the rule used.
  - The first rule was "a flat scan's worth" (n). It let 30 min of cells run per 100K process at 1,000 queries, most of them dominated: IVF post-filter from nprobe 1 touched up to 2.7n rows per query, and graph sweeps continued while most queries gave up (`results/V-21/smoke_100000_pre_adoption_summary.txt`, made by `scripts/v21-cells.py`).
- **Labels.**
  - `touched_per_query` is the vectors scored: m for pre; scanned rows + nlist, summed over attempts, for IVF; distances over all attempts for HNSW.
  - `attempts_per_query` is 1 except for post-filter.
  - `gave_up_per_query` is the share of queries that hit the graph cap; it is 0 for pre and IVF.
  - Every cell first asserts, untimed, that every returned id passes its query's filter.
  - Cycles per query = `cycles_per_touched` × `touched_per_query` (`scripts/v21-cheapest.py`). `scripts/v21-cells.py` lists every cell of one run (recall, work, give-ups, median cycles).
- **Finding a query's filter.** `bench` passes each query as `r.queries.row(i)`, so `query_index` recovers i from the slice's offset (a subtraction and a division), and the group's filter is looked up in the timed closure. No `bench` signature changed.
  - It asserts that the slice is a whole row inside the query set, so a slice from anywhere else panics instead of reading another query's filter.
- **`Hnsw::search_rows` takes `budget`** (V-21). Every other caller (`search_with`, `insert`, V-16's `hnsw_search`) passes `usize::MAX`, so their walks are unchanged; one test in `hnsw.rs` checks this.
  - The only addition to the loop is one compare per expansion.
  - **Checked** (`results/V-21/equivalence_10000.txt`): `hnsw sift 10000 1000` matches `results/V-09/table_10000.txt` on 25/25 labels, and `sq` matches V-16's smoke on 13/13. Labels and recall are compared, not ids.

## Partitioned indexes (V-23)
- **`src/bin/partitioned.rs`**, run as `partitioned sift <n> <nq> [categories|tenants]`. k = 10; a same-process flat control (`control vectorized neon batch=1024`) comes first. The optional fourth argument runs one partitioning only (the 1M tenants-only run).
- **Partitions are ranges of V-21's `ts`** (`ts_column(n, 31)`, a seeded permutation), so they are seeded and exactly sized. Row i is in partition j when bounds[j] ≤ ts[i] < bounds[j + 1].
  - **Partitions follow ts, not the vectors** (architect, 2026-12-09). The correlated case, where a partition is a compact cluster (e.g. a product category), is not measured. Its effect on per-partition graphs is **NOT VERIFIED**.
  - **categories:** 16 equal ranges (`equal_bounds`, V-20's `window` boundaries). At m = n/16, V-21's per-group uncorrelated windows (j·m ≤ ts < (j+1)·m) are exactly these 16 categories.
  - **tenants:** V-20's 10,000 values with Zipf (exponent 1) sizes. The bounds are round(n·H_r / H_P), so tenant r has n / ((r + 1)·H_P) ± 1 rows: the largest ≈ n / 9.79, the smallest ≈ n / 97,876 (1 row at 100K, 10 at 1M). Empty ranges are dropped, which happens only below 100K.
  - V-21's correlated categories (k-means clusters, 1,701–11,613 rows at 100K) are not used: the ticket asks for equal sizes, and partitions that follow the vectors would let an unfiltered query skip partitions, which is IVF.
- **Partitioned design** (`Scheme`). Each partition copies its rows, in ascending id order, into one block with an id map. The block is the flat index and also the rows of the partition's own HNSW (M 32, efC 200, seed 7 + partition).
  - A flat block is V-21's pre-filter over the contiguous layout, restricted to one partition.
- **Global design** (`Global`): V-21's two indexes over the base as loaded, V-09's HNSW (M 32, efC 200, seed 7) and V-07's IVF-Flat (nlist 4√n, seed 7), with three strategies:
  - **in-filter, HNSW:** `filter::hnsw_in`, capped at n/8 distances (a capped query gives up and counts as a miss).
  - **in-filter, IVF:** `Ivf::search_with(keep)`; touched = scanned rows + nlist, as in V-21. Added after review: in V-21's post-fix smoke it was the cheapest global strategy at uncorrelated 10%, recall 0.90–0.95 (0.359M cycles; `results/V-21/smoke_100000_q500_windows_cheapest.txt`).
  - **pre-filter:** `scan_selvec` over the query's rows in the base as loaded (scattered), with the identity id map. As in V-21, finding the rows is not timed.
  - **Post-filter is left out** (the ticket names in- and pre-filter). In the same V-21 smoke, HNSW post-filter beat HNSW in-filter at uncorrelated 10% for recall 0.95–0.99 (1.043M vs 1.425M at 0.99). So the global graph baseline may be pessimistic there: **NOT VERIFIED** until V-21's gated tables (that run was disturbed).
  - The global filter is `Scheme::keep`: the row's partition id (a u32 column) and a modulo, where V-21 used a `Vec<bool>`.
- **Query mixes** (`mixes`). Query i searches the k partitions from first[i] (mod P). Partitions are random, so k consecutive ones are any k.
  - **categories:** k = 1, 2, 4, 8, 16, first = (i·k) mod 16. Consecutive queries take disjoint windows, and every 16/k queries cover the base (V-20's rule; review, 2026-12-09).
  - **tenants:** one tenant per query from each size decade of at least K rows (10–99, 100–999, …) holding at least two tenants, then all P tenants (the unfiltered query).
    - A one-tenant decade (the 10,217-row tenant at 100K) would have every query re-read the same rows, so it is dropped (review).
    - Within a decade, tenants come in a seeded order (`sample_ids`), cycled, so a decade with more tenants than queries is sampled across its sizes, not at its top.
    - Tenants under K rows are searched only by the all-tenant query.
  - The tag's `selectivity` and `matches` are means over the queries (tenant sizes vary within a decade). `distinct_rows_per_pass` is the rows one pass over the queries reads, at 512 B each.
  - **Cache residency** (review, 2026-12-09). At 100K, every tenant decade's pass reads at most ~12 MB, under the 16 MiB L2. So 100K tenant comparisons price cache-resident rows and are **not tenant conclusions**; those wait for the 1M tenants-only run.
  - Ground truth is the exact top-10 among the query's rows (`topk_among`); recall is V-21's.
- **Partitioned search and merge** (`Scheme::search`). One heap by (distance, global id) collects every partition's candidates, so ties break as in `topk_among`.
  - A partition with fewer than `graph_min` rows is scanned, one kernel call per row as in `scan_selvec`.
  - Otherwise its graph runs at ef, and its ≤ k results are re-scored from the block (k distances on rows just visited) and pushed into the heap: the top-k merge. This runs for a single partition too.
  - **`part index=flat`** scans every partition.
  - **`part index=hnsw graph_min=G ef=X`** uses the graph of each partition of at least G rows and scans the rest.
    - G = `ef+1` scans the partitions a beam of ef holds whole, where the graph would compute every distance plus the walk.
    - Multi-partition mixes also sweep G = 100 and 1000 (review), where some partition is smaller than G: the flat/graph switch for a query that spans small and large partitions. Categories at 100K (6,250 rows each) only run `ef+1`.
- **Sweeps.** HNSW ef = 10, 20, … (part-hnsw up to the largest partition); IVF nprobe 1, 2, … nlist. Each sweep stops after the first cell that:
  - reaches recall ≥ 0.99;
  - gives up on half or more of its queries (V-21's give-up stop; only global HNSW in-filter gives up);
  - or reaches V-21's dominance limit: min(n, 8m) streamed-row equivalents, where a graph distance counts 8 (`GRAPH_ROW`) and a scanned row 1.
  - Every strategy here makes one attempt, so V-21's first-attempt rule is the same as total cost.
  - Pre-filter and flat are exact, one cell each.
- **Labels** keep V-21's fields, so `scripts/v21-cheapest.py` picks the cheapest cell per strategy and recall target:
  - `touched_per_query`, `attempts_per_query` (always 1 here) and `gave_up_per_query`;
  - added after them: `graph_dists_per_query`, and `rows_per_query` (flat, pre-filter or IVF rows plus re-scored results);
  - in the tag: `partitions_per_query` and `distinct_rows_per_pass`;
  - touched = graph distances + rows, so cycles per query = `cycles_per_touched` × touched.
- **Build, insert and memory.**
  - Both designs build their graphs on the rows with id < cut = n − n/100 (`once`: `build_s`, `build_cycles`, `p_share`). The partitioned build includes copying the rows.
  - Then the last 1% of ids are inserted one at a time, timed (`time_inserts`: `cycles_per_insert`). Graphs insert in position order, so each final graph is `Hnsw::build`'s (a test compares ids, hops and distances). Total build = `build_cycles` + count × `cycles_per_insert`.
  - The global IVF is built in one `once` (its own build line); its inserts are not timed (V-15 prices them).
  - The inserted ids fall on partitions by size, so the tenant price mixes graph sizes: 47% of rows (and of inserts) sit in tenants under 100 rows at 100K (1 − H_102 / H_10000). A flat block's insert would be an append (V-15 prices it). Here every tenant has a graph, so the tenant insert price is an **upper bound**: tenants of ≤ ef rows are scanned flat at search time anyway.
  - `adjacency_bytes` is Σ `Hnsw::bytes` (allocated capacity, as V-09); `row_bytes` is the rows copied, equal to the base, which the partitioned design replaces. One scheme is alive at a time beside the global indexes. Peak RSS comes from `/usr/bin/time -l`.
- **Shared with V-21.** `bench::doubling`, `bench::query_index`, `filter::hnsw_in` (now taking k) and `filter::GRAPH_ROW` moved out of `filtered.rs` for this second user, unchanged otherwise. The thread-local visited array, sized by the global graph, is reused by every partition graph; stamps keep counting across graphs.
