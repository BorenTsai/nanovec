# V-28: the per-tenant flat-vs-graph line at 1M (V-23 follow-up)
Status: todo | Milestone: M3 follow-up | Depends on: V-23

## Question
At 100K, V-23's tenant results were cache-resident: flat won at mean tenant sizes of 24 and 253 rows, a tenant HNSW at 2,184. Where is the line when tenants' rows come from main memory?

## Refined
- V-23's binary as merged, `partitioned sift 1000000 500 tenants`: an untimed smoke first (RSS, wall), then 5 processes via `scripts/bench.sh` (not gated batches of 8), tabulated with `table.py --min-pshare 0.99`.
- The 10–99-row decade stays cache-resident at nq 500 (6.6 MB per pass): label it.

## Predictions (architect, before any code)
- Out of cache, a tenant HNSW's distances cost ~3× more (V-23's tenant graphs at 79 cycles per distance at 100K against 198–227 for the category graphs), and flat blocks stay streamed: the line moves up, to a few thousand rows.

## Acceptance criteria
- [ ] Runs in `results/V-28/` with tables
- [ ] Answer: where the flat-vs-graph line falls at 1M, against the 100K observation
