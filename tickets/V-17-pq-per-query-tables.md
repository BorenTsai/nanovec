# V-17: PQ with per-query tables (V-08 follow-up)
Status: todo | Milestone: M2 | Depends on: V-08

## Question
Does IVF-PQ become a speed tool once each probed list stops building its own lookup table? V-08 found per-probe work at m = 16 cost 66K cycles against ~41K to scan the same rows as floats, and V-15's insert path puts one table at ~38K cycles (4,096 entries at ~9.4 cycles).

## Refined
- Residual decomposition (standard IVFADC; design guidance, not evidence): with r̂ the reconstructed residual, ‖q − c − r̂‖² = ‖q − c‖² + (‖r̂‖² + 2⟨c, r̂⟩) − 2⟨q, r̂⟩. The first term is the centroid distance already computed per probe, the second is precomputed once per vector at build (4 B per vector), and ⟨q, r̂⟩ comes from **one m × 256 table per query** shared by every probe.
- Same configs as V-08 at 1M; assert the same top-k as V-08's search up to float rounding (distance ties resolved by id).
- Add V-08's open item: a table-only timing cell, so the table's cost is measured directly.

## Predictions (architect, before any code; arithmetic from V-08 and V-15)
- At m = 16, nprobe 64, rerank 0: removing 64 per-probe tables (~38K cycles each) and adding one per-query table takes V-08's 4.28M cycles per query to ~1.9M.
- With rerank 640 (recall 0.995; re-rank unchanged at ~910 cycles per candidate) that is ~2.5M against IVF-Flat's 2.67M at the same nprobe: **IVF-PQ roughly ties IVF-Flat in RAM**, at 14–40× less index memory.
- The table-only cell lands near V-15's ~9.4 cycles per entry.

## Acceptance criteria
- [ ] Test: identical results to V-08's search at matching settings
- [ ] Gated tables in `results/V-17/`, including the table-only cell
- [ ] Answer: does PQ's verdict ("memory, not speed, in RAM") still hold with per-query tables
