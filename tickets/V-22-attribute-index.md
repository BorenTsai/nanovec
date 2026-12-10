# V-22: an attribute index: when does it pay for itself? (M3, Track D3)
Status: todo | Milestone: M3 | Depends on: V-20, V-21

## Question
Pre-filtering first has to find the matching rows. V-20 prices a full column scan at ~1 cycle per row, which at 1M rows is about as much as an entire unfiltered HNSW query (~0.95M cycles, V-09). When does an index on the attribute pay for its build, memory and update cost?

## Refined
- **Candidates**, simplest first; roaring bitmaps only if plain structures lose on memory in a measured cell:
  1. Column scan: V-20's predicate, the baseline.
  2. Posting lists: a sorted `Vec<u32>` of ids per `category` value; a `ts` range answered by binary search over the rows sorted by `ts`.
  3. One plain bitmap per `category` value (n/8 bytes each).
- **Cells:**
  - cycles to produce the selection vector, per query, at V-21's selectivities;
  - build cycles and memory;
  - insert cost, as an append to a posting list or a bit set;
  - end-to-end pre-filter (find + `scan_selvec`) against V-21's best graph strategy at the same selectivity.

## Predictions (architect, before any code; arithmetic from V-20's untimed smoke)
- Finding the matches costs: column scan ~n cycles; posting list ~1–2 cycles per match; bitmap ~n/64 word tests plus ~1 per match.
- With a column scan, match finding dominates pre-filter below s ≈ 1/36 ≈ 2.8%, where s·n·36 < n (contiguous rows at ~36 cycles). A posting list removes that term and moves pre-filter's crossover with the graph strategies to a higher selectivity (NOT VERIFIED: needs V-21's 1M crossover first).
- Memory at 1M: posting lists 4 MB per attribute; 16 bitmaps 2 MB. Both are under 1% of the 512 MB base, so memory will not decide; update cost (append vs set bit) will be noise next to HNSW's ~0.4 ms insert (V-15).

## Acceptance criteria
- [ ] Tests: each index returns exactly the predicate's matches
- [ ] Gated tables in `results/V-22/` (100K, then 1M)
- [ ] Answer: the selectivity below which an attribute index is required, and its build/memory/update price
