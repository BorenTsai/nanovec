# PLAN v2: a vector database lab: indexes, execution models, and the properties they require

Status: **APPROVED 2026-11-09**, with the decisions recorded in §11. **Revised 2026-12-02** after M2's index results (§12). It supersedes `../plans/PLAN-v1-kv-store.md` (the key-value / WAL plan); §9 explains what carries over. Working rules are in `CLAUDE.md`.

## 0. Original request

> What I want us to focus on specifically is making the underlying storage object of our cache and database to be vectors. In addition to things like nearest neighbor search between these vectors, I want us to experiment with different vector indices and through data see the performance trade-offs in action. What I mean by this is approximate nearest neighbors or centroid indices, HNSW, and so on and so forth. I also want us to see if we can try to experiment with different execution strategies, namely things like the volcano model versus vectorized execution. I want to see where the limits of traditional vector indices start to break or become limiting, especially based off the execution model. And I want to understand when we should have multiple indices that are built in order to facilitate faster execution, better filtering, full text search, so on and so forth.
>
> The objective of all of this is to not necessarily have a functional database at the end, but to understand what properties a database needs based off of a system's requirements. And to be able to more easily identify core properties that must be present. More easily and in an intuitive way going forward.

## 1. Refined goal

This is a **lab, not a product.** We build the smallest pieces of a vector database needed to run controlled experiments, and every experiment answers one question about a trade-off.

The end deliverable is a **requirements → properties map**: given a system's requirements (data size, recall target, latency budget, filter selectivity, freshness, update rate, storage tier, cost), which properties the database *must* have (index family, data layout, execution model, number and type of indexes, tiering), each backed by a measured curve.

Evidence rule, unchanged from the tickets: every claim comes from code we ran on this Mac, with raw outputs saved. Anything untestable here is marked **NOT VERIFIED**.

### What we build (minimal, instrumented)
- A **columnar vector store**: vectors plus scalar attributes plus text. One layout serves memory, local NVMe and object storage.
- **Indexes we implement ourselves**, so we can expose their internals and run them under both execution models (§3): Flat (brute force), IVF-Flat, IVF-PQ, HNSW. A stretch goal is Vamana/DiskANN-style, which is designed for SSD.
- **Reference libraries** to check that our implementations aren't strawmen: we compare recall and QPS against at least one established implementation (candidates: `usearch`, `hnsw_rs`, faiss bindings). For full-text search, we compare against `tantivy`.
- **Two execution engines** running the same logical query plans (§3).
- **Storage tiers from the earlier work**: memory, NVMe via **foyer**, and object storage behind **Cachey**, using the `BlobStore` trait and `FaultProxy` from plan v1 to imitate remote storage.

### Non-goals
- A query language, a server API, multi-node deployment, or production durability.
- WAL and consistency work, except where it changes index behaviour (§7.5, freshness).

## 2. Datasets (decision needed, §11)

| Candidate | Shape | Size on disk | Why |
|---|---|---|---|
| **SIFT1M** (ANN-benchmarks) | 1M × 128-d f32, ground truth provided | ~0.5 GB | Standard; results comparable to published curves |
| **GloVe-100** (ANN-benchmarks) | 1.2M × 100-d, angular | ~0.5 GB | Different distribution: harder for graph indexes |
| **Text + embeddings** (e.g. a Wikipedia or MS MARCO subset with precomputed 384–768-d embeddings) | 0.5–1M docs | 1.5–3 GB | Needed for full-text and hybrid search and realistic filters |
| **Synthetic** (Gaussian clusters, controlled correlation between attributes and vectors) | Any | Small | Isolates one variable, e.g. "the filter is correlated with the query" |

**Constraint:** only **~14 GiB of disk is free** right now (down from 46 GiB earlier). That rules out 10M-scale 768-d sets (~30 GB). "Data larger than RAM" is therefore imitated with **memory budgets** (a capped foyer memory tier + F_NOCACHE reads), not by actually exceeding 16 GB.

Scalar attributes are generated per vector: `category` (low cardinality), `tenant_id` (high cardinality), `timestamp` (range), `price` (numeric). Their selectivity and correlation with vectors are controlled.

## 3. Execution models

The same logical plan, e.g. `Scan → Filter(attr) → Distance(q) → TopK(k)`, runs on two physical engines.

| | **Volcano (tuple at a time)** | **Vectorized (batch at a time)** |
|---|---|---|
| Interface | `fn next(&mut self) -> Option<Row>` | `fn next_batch(&mut self) -> Option<Batch>` (e.g. 1024 rows, columnar) |
| Distance | One vector per call, through dynamic dispatch | A tight loop over a contiguous block; SIMD kernels (NEON on M2) |
| Filters | Per row, with a branch | A **selection vector** or bitmap over the batch; no branch per row |
| What we expect to learn | Overhead per row (virtual calls, branches, no SIMD) | Where batch size stops helping: cache-resident batches (T-01: L1 128 KiB, L2 ~6 MiB measured) |

Optional third model, if time allows: **push-based, morsel-driven parallelism**, to compare how each scales from 1 to 8 cores.

### The core hypothesis to test
**An index is only as fast as the access pattern it forces on the execution engine.**
- **Flat and IVF scans are contiguous.** They read whole partitions, so batching, SIMD and sequential I/O all apply, and vectorized execution should beat volcano by a large factor.
- **HNSW traversal is pointer-chasing.** Each hop visits about M neighbors (16–64), scattered in memory, and the next hop depends on the result. Batches are small and every hop is a dependent random access: ~114 ns in DRAM (T-01), ~107 µs on SSD (T-08), 20–150 ms on remote storage. Vectorization should help far less, and moving to slower tiers should break HNSW first.

The experiments either confirm or refute this, with numbers.

## 4. Indexes under test

| Index | Structure | Expected strength | Expected break point (to measure) |
|---|---|---|---|
| **Flat** | Contiguous scan | 100% recall; vectorizes perfectly; supports filters trivially | Cost grows linearly with N; the latency budget sets a ceiling on N |
| **IVF-Flat** | k-means centroids → posting lists | Few large contiguous reads; fits object-storage range reads (T-06) | Low `nprobe` loses recall on boundary queries; centroids drift as data is inserted |
| **IVF-PQ** | IVF + product-quantized codes; re-rank with full vectors | Memory drops 16–64×; scanning codes is SIMD-friendly | Recall ceiling from quantization; re-ranking needs random reads of full vectors |
| **HNSW** | Layered proximity graph | Best recall/latency **in RAM** | Build time and memory; random access on slower tiers; restrictive filters break connectivity; deletes leave tombstones |
| **Vamana / DiskANN-style** *(stretch)* | Graph on SSD + PQ in RAM | Designed so each hop is one SSD read | Still dependent reads per hop; on remote storage? |

Each index is tested on **recall@10 against QPS** (Pareto curves while sweeping `nprobe`, `ef_search`, PQ `m`), p50/p99 latency, build time, index size, memory, and **bytes and requests per query at each tier.**

## 5. Experiment tracks

Each track becomes tickets in the existing format (question, refined question, experiments, answer, evidence), numbered from **V-01**.

### Track A: execution models (in RAM)
- **A1:** Flat scan, volcano vs vectorized, while sweeping dimension (32–768), batch size (1–64K) and k. Find where per-row overhead dominates and where memory bandwidth does.
- **A2:** IVF probe under both engines.
- **A3:** HNSW search under both engines. How much does batching a hop's ~M neighbors help, and where does it stop helping?
- **A4:** Thread scaling 1→8 for each, and P-cores vs E-cores.

### Track B: index trade-offs (in RAM)
- **B1:** Recall/QPS Pareto curves for every index on SIFT1M and GloVe, compared against the reference library.
- **B2:** Build time, memory, and index size against N (100K → 1M).
- **B3:** Quantization: PQ/SQ recall against memory, and the cost of re-ranking.

### Track C: where indexes break, as storage moves down the tiers
- **C1:** The same indexes with vectors on NVMe (foyer, memory tier capped at 10% / 1% of the data), then on object storage behind Cachey with injected round-trip time of 1 / 20 / 80 ms.
- **C2:** Requests and dependent round trips per query for HNSW vs IVF vs DiskANN-style, tested against the prediction "round trips, not bytes, set latency" (T-11).
- **C3:** Cachey's 16 MiB pages vs exact ranges for IVF posting lists of different sizes (read amplification).

### Track D: filtering, and when to build more indexes
- **D1:** A selectivity sweep from 100% → 0.01% for three strategies:

  | Strategy | How it works |
  |---|---|
  | Post-filter | Run ANN, then drop non-matching results |
  | Pre-filter | Filter first, then brute-force the matches |
  | In-filter | Traversal skips non-matching nodes; filtered HNSW / IVF |

  Measure recall and latency. Find where HNSW's recall collapses, and where pre-filter + Flat wins.
- **D2:** Correlated vs uncorrelated filters, i.e. whether the filter matches the query's neighborhood.
- **D3:** Adding a **scalar/bitmap index** (roaring bitmaps) on the attribute: when it pays for itself in query speed, compared with its build and update cost.
- **D4:** **Partitioned indexes** (one per tenant or category) vs one global index with filters: the crossover point in number of partitions and their sizes.

### Track E: full-text and hybrid search
- **E1:** BM25 with an inverted index (our minimal one under both engines, plus tantivy as reference) on the text dataset.
- **E2:** Hybrid search (vector + BM25, fused with Reciprocal Rank Fusion), compared with each alone, for quality and latency. "Quality" here needs labelled queries; if the dataset has none, we measure only agreement between methods and mark relevance **NOT VERIFIED**.
- **E3:** The cost of keeping N indexes per collection. Write amplification and build time for vector + scalar + text indexes, against the query-time gain. This is the measured answer to "when should we have multiple indexes?"

### Track F: freshness and updates (the link back to plan v1)
- **F1:** Insert and delete throughput per index. HNSW insert cost and tombstone degradation; IVF centroid drift and rebuild cost.
- **F2:** A **fresh tail + indexed base** design: new vectors go to a small Flat segment that is brute-forced at query time and merged into the main index in the background. This mirrors the log tail + SST compaction from plan v1. Measure how latency grows with the tail's size, so we can set the merge trigger.

## 6. Deliverable: the requirements → properties map

A published page (same style as "Memory Tiers on an M2") with:
- **A decision map:** requirement inputs → required properties, each linked to the measured curve behind it. Example row:
  *"Data > RAM, on object storage, p99 < 200 ms" → contiguous partitioned index (IVF family), vectorized scan, cache posting lists in foyer, merge range reads; HNSW ruled out because of N dependent round trips per query (C2 numbers).*
- **Break-point table:** for each index, the condition where it stops being the right choice: selectivity, data-to-RAM ratio, tier round-trip time, update rate.
- **A short list of core properties to check first** when looking at any new system's requirements. This is the "identify it intuitively next time" artifact.

## 7. Design details carried into the code

1. **Layout:** vectors stored as contiguous f32 blocks (aligned to 64 B, the false-sharing boundary from T-05; 16 KiB pages from T-05/T-10), with attributes and text in separate columns and the same row IDs. The block size is a parameter in tracks A and C.
2. **Distance kernels:** a scalar baseline, auto-vectorized, and explicit NEON via `core::arch::aarch64`. Their speedup is measured separately from execution-model effects.
3. **Ground truth:** exact top-k by brute force, computed once per dataset and cached.
4. **Measurement:** reuse `tickets/bench-lock.sh`; at least 5 runs; median + p99; P-core QoS recorded.
5. **Freshness:** the tail-segment design in F2 is the vector-database equivalent of the earlier eventual/strong consistency work. A query that must see every acknowledged insert has to scan the tail.

## 8. Milestones

| # | Milestone | Done when |
|---|---|---|
| **M0** | Spikes: download and verify the datasets; foyer on APFS; Cachey on macOS (or OrbStack); choose the reference ANN library | Data checksummed; each component starts; the reference library reproduces published-range recall on SIFT1M |
| **M1** | Columnar store + Flat index + both execution engines + harness (recall, QPS, latency, bytes/requests per tier) | Track A1 answered |
| **M2** | IVF-Flat, IVF-PQ, HNSW under both engines | Tracks A2–A4 and B answered |
| **M3** | Filtering + bitmap index + partitioned indexes | Track D answered |
| **M4** | Tiers: foyer + Cachey + FaultProxy | Track C answered |
| **M5** | Full-text + hybrid search; maintenance cost of multiple indexes | Track E answered |
| **M6** | Updates + fresh-tail design | Track F answered |
| **M7** | Requirements → properties map published | Every row traced to raw output |

Review checkpoints are proposed after **M1** (the execution-model result is the foundation) and **M3**.

### Repository layout (nano style: one crate, flat modules, files are added only when needed)
```
nanovec/
  PLAN.md  CLAUDE.md  README.md
  src/
    data.rs      dataset loading, scale-ladder subsets, ground truth
    kernels.rs   distance kernels: scalar, auto-vectorized, NEON
    exec/        volcano.rs  vectorized.rs  push.rs  morsel.rs
    index/       flat.rs  ivf.rs  pq.rs  hnsw.rs  (later: bitmap.rs, inverted.rs)
    bench.rs     recall / QPS / latency harness
    bin/         one small binary per experiment
  tickets/       V-XX-*.md (one per task) + LOG.md (work log)
  results/       raw outputs per ticket
  scripts/       bench-lock.sh, dataset download
  data/          datasets (git-ignored)
```
Tier code (foyer, Cachey, BlobStore) is added only at M4.

### M1 → M0 adjustment
The foyer and Cachey spikes move from M0 to M4, where they're first needed. M0 becomes: download the datasets and verify their checksums, build the scale-ladder subsets, and compute ground truth.

## 9. What carries over from plan v1
- **Kept:** the `BlobStore` swap point (local S3-compatible server → cloud), `FaultProxy`, the foyer/Cachey roles (Cachey only for immutable objects; foyer never as a durability layer), the evidence rules and the bench lock.
- **Deferred:** the four WAL strategies, the sequencer, and the eventual/session/strong consistency checker. They come back only through Track F, or as a later plan v3 if you want the full write path.

## 10. Risks
- **Our own HNSW may be slower than optimized libraries,** which would bias the conclusions. Mitigation: always plot the reference library next to ours, and draw conclusions from shapes and ratios, not from absolute numbers alone.
- **Disk space:** 14 GiB free. Dataset choices and intermediate files must fit. Each experiment deletes its large files.
- **macOS limits:** no io_uring, no hardware performance counters without sudo, 16 KiB pages. Results get platform labels; Linux and cloud reruns are follow-ups.
- **Scope:** six tracks. The milestones are ordered so that each one finishes a self-contained answer.

## 11. Decisions (agreed 2026-11-09)
1. **Datasets:** SIFT1M and GloVe-100, run **smallest first**. Every experiment climbs a scale ladder of 10K → 100K → 1M vectors, SIFT before GloVe. It moves up a rung only after the smaller rung passes and its memory and disk use have been checked. The text corpus for Track E is chosen at M5.
2. **Implementation:** we write every index and engine ourselves. A reference library is used only as a sanity check on recall, never as a building block.
3. **Vamana/DiskANN-style:** a stretch goal, unless Track C shows it's critical.
4. **Execution models:** four. Volcano, vectorized, push-based, and morsel-driven parallel.
5. **Review checkpoints:** after M1 and after M3.
6. **Disk:** managed by the user. Experiments still delete their large intermediate files.
7. **Publishing:** a blog post as the final write-up. Code stays nanoGPT-simple (see `CLAUDE.md`). It was committed locally only until 2026-12-02, then pushed to GitHub (`BorenTsai/nanovec`) and scrubbed for public release.

## 12. Revision 2026-12-02 (user-approved, after the M2 index results)
The reasoning is in the midpoint review page and the tickets cited below. In RAM the core hypothesis (§3) held for unit prices and lost on totals: HNSW reads rows at ~7× the price of a stream but computes 12–14× fewer distances, so it does 1.7–1.8× less work than IVF-Flat at 1M (V-09). Its real tests are filters (M3) and slower tiers (M4).

### 12.1 Status
| Milestone | State |
|---|---|
| M0, M1 | done (V-00–V-06; V-12 and V-13 added) |
| M2 | V-07, V-08, V-09, V-14 done; V-15 (freshness, pulled forward from M6) at 100K done, buffered segment and 1M random in progress; V-10, V-11 reframed below; V-16–V-18 added |
| M3–M7 | not started |

### 12.2 Changes
1. **V-10 reframed:** throughput under concurrency per index (QPS vs threads, sustained ≥ 60 s) and HNSW neighbour prefetch. Dropped: IVF under volcano (predictable at ≈ 1.33× from V-06 and V-07) and random-vs-streamed reads (done by V-14).
2. **V-11 shrunk:** reference HNSW check, the IVF sweep past V-07's edge, GloVe-100 and one high-dimensional set. Pareto curves come from existing sweeps.
3. **New tickets:** V-16 (SQ8: compression with SIMD-native arithmetic), V-17 (PQ with per-query tables, plus a table-only timing cell), V-18 (hardware counters without sudo, a time-boxed spike).
4. **V-15:** buffered segment, then 1M in random order only (user decision). A held-out-cluster drift test replaces the weak one-point drift; SPFresh-style rebalancing is built only if that test shows a real cost.
5. **M3** follows M2. Price the filter primitives (bitmap tests, scans over scattered rows) before building filtered indexes: V-08's misses came from primitives we had not priced.
6. **M4** reuses the sibling lab's simulators (T-06's range server with injected round trips, T-08's `F_NOCACHE` page pool) instead of integrating foyer and Cachey; those come in only if a Track C question needs them.
7. **M5** is trimmed to what answers "when do multiple indexes pay": a minimal BM25 inverted index (E1, no quality claims) and E3. Hybrid relevance (E2) needs labelled queries; without them it reports latency and agreement only, relevance **NOT VERIFIED**.
8. **M6** is largely covered by V-15 (F1 and F2). Concurrent writers stay **NOT VERIFIED** unless a ticket earns them.
9. **Publishing:** GitHub repo (`BorenTsai/nanovec`), scrubbed for public release.
10. **Measurement:** whole batches hold `caffeinate -is` (`-i` alone let the Mac sleep, V-15), and `bench.sh` waits on the 1-minute load.

### 12.3 Predictions on file (arithmetic from measured unit prices; to be tested, never edited after a run)
- **Throughput (V-10):** IVF-Flat at 1M and recall 0.99 reads ~20 MB per query, so it flattens at 2–4 threads near the ~64 GB/s ceiling (V-05): at most ~3,000 QPS machine-wide. HNSW (latency-bound) and IVF-PQ (compute-bound, 32× fewer bytes) keep scaling to 4 P-cores, so the ranking under load can differ from single-thread.
- **Filters (M3):** HNSW at 1M and recall 0.99 costs ~0.95M cycles per query. Pre-filtering and scanning the matching rows wins below ~2.7% selectivity if the matching rows are contiguous (~35 cycles per row), but only below ~0.3% if they are scattered (~310 cycles per row, V-14). Laying data out by attribute moves the crossover ~9×.
- **Tiers (M4):** a graph beats a scan only while its distance-count advantage (~13×) exceeds the price ratio of its reads to a streamed row. RAM: ~7×, so the graph wins. SSD: ~600× (107 µs per random read, T-08, against ~0.17 µs per streamed 512 B vector), so IVF should win unless the graph's reads are cached or issued in parallel. Remote: HNSW makes ~90 dependent round trips per query at recall 0.99 (~1.8 s at 20 ms), IVF with a cached manifest 1–2. IVF-PQ with full vectors on SSD (re-ranking with ~160 parallel reads) is the likely SSD winner.

### 12.4 Corrections
- "IVF-Flat doubles RAM" (V-07, blog) conflated the build's peak RSS with the index: the finished index is 516–518 MB for a 512 MB base. Corrected 2026-12-02.


## 13. M3 checkpoint (2026-12-10)
### 13.1 Status
M2 is done (V-10 closed on an exclusive-machine re-run). M3 is done: V-20 (filter primitives), V-21 (post/pre/in-filter, 100K and 1M), V-22 (attribute index), V-23 (partitioned vs global, 100K). All merged; `results/merge-2026-12-10/equivalence.txt`.

### 13.2 Verdicts on §12.3
- **Throughput (V-10):** held for IVF-Flat (3,097–3,145 QPS at recall 0.99, bandwidth-bound) and IVF-PQ (keeps scaling). HNSW without prefetch keeps scaling; with prefetch it stops at 4 threads (mechanism NOT VERIFIED). Under sustained load HNSW + prefetch serves 17.2K QPS at recall 0.993, 5.6× IVF-Flat.
- **Filters (M3): missed.** The prediction held the graph's cost fixed at ~0.95M. Filtered HNSW costs 2.9× unfiltered at 3% and 7.2× at 1%, so the measured 1M crossovers sit higher: ~5–6% (rows stored together) and ~1.5% (scattered), both interpolated within measured brackets (3–10%, 1–3%). It also left out finding the matches: a column scan costs 1.2–1.6M per query at 1M, so pre-filtering needs an attribute index (V-22) to keep those crossovers.
- **Tiers (M4):** untested.

### 13.3 Open items for the checkpoint (not scheduled)
- V-23 tenant line at 1M (tenants-only run, ~3 h): 100K tenant results are cache-resident.
- Counters (V-18 package) for three NOT VERIFIED mechanisms: V-10 flat above the bandwidth ceiling and prefetch saturation; V-22 find-alone costing more than inside pre-filter.
- V-19 IVF-PQ under held-out drift: codebook-only retrain at 100K (untimed).
