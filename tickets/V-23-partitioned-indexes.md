# V-23: one index per partition vs one global index with filters (M3, Track D4)
Status: todo | Milestone: M3 | Depends on: V-21, V-22

## Question
If most queries filter on a tenant or category, should the database keep one small index per partition instead of one global index searched with a filter? Where is the crossover in the number and size of partitions?

## Refined
- SIFT 100K, then 1M. Partitions: V-21's 16 `category` values (equal sizes), then V-20's Zipf-sized `tenant` (many small partitions).
- **Global:** V-21's best strategy per selectivity (in-filter HNSW, or pre-filter scan).
- **Partitioned:** one HNSW (M 32) or one flat block per partition, whichever is cheaper at the partition's size.
- **Queries:** a single-partition filter; a filter over k of P partitions (k = 1, 2, 4, …); no filter at all, which searches every partition and merges.
- Report cycles per query at recall 0.9 / 0.95 / 0.99, build cycles, memory, and the insert cost per row.

## Predictions (architect, before any code)
- A single-partition query on a per-partition HNSW costs about an unfiltered HNSW at the partition's size: 3–5× cheaper than global in-filter at 6.25% (V-21 untimed: in-filter at 10% takes 2,465 distances at 100K). Build total is no larger.
- Queries over k partitions cost about k× one partition, so an unfiltered query on 16 partitions costs ~10–16× the global index's: partitioning loses once queries routinely span more than ~3–5 partitions.
- Small tenants: below a few thousand rows, a contiguous flat block beats a per-tenant HNSW at recall 0.99 (V-09 at 10K is only 6.8× Flat). So a Zipf-sized tenant set needs both kinds (NOT VERIFIED: where the line falls).

## Acceptance criteria
- [ ] Tests: partitioned search with exhaustive settings equals brute force over the partition's rows
- [ ] Gated tables in `results/V-23/`
- [ ] Answer: when to partition, by query mix (partitions per query) and partition size
