# V-20: the price of a filter, per row (M3, Track D)
Status: todo | Milestone: M3 | Depends on: V-14, V-15

## Question
Before building any filtered index: what does a filter cost per row to evaluate, and what does scanning only the matching rows cost when they sit together versus scattered? V-08's misses came from primitives we had not priced; this prices M3's.

## Refined
- **Attributes** (synthetic, seeded, one column per attribute, row ids as SIFT's): `category` u8 with 16 values, `tenant` u32 with 10,000 values (Zipf-like sizes), `ts` u32 uniform. Selectivity is set by the predicate (e.g. `category == c`, `ts < t`).
- **Cells** (single thread, NEON, SIFT 1M; 100K first):
  1. Predicate over the column alone (branchy and branchless), producing a bitmap (1 bit per row) or a selection vector (matching ids).
  2. Exact scan of the matching rows only, at selectivity 50 / 10 / 1 / 0.1%: rows **contiguous** (layout clustered by the attribute) vs **scattered** (uniform random ids), through the selection vector.
  3. The same scans through a bitmap test per row (skip non-matching rows inside a streamed scan).
- Report cycles per evaluated row (1) and per matching row and per query (2, 3).

## Predictions (architect, before any code)
- A column predicate costs ≲ 1–2 cycles per row (1–4 bytes streamed per row; V-01's bandwidth).
- Contiguous matching rows cost ~36 cycles each (V-14's streamed price) at every selectivity.
- Scattered matching rows approach V-14's random price (~310 cycles) once they are far apart; at 50% selectivity they are still near-streamed (adjacent rows hit the same lines and pages).
- Skipping inside a streamed scan via a bitmap costs the full stream's bandwidth regardless of selectivity until selectivity is low enough that skipped lines are never fetched (hardware prefetch reach; NOT VERIFIED where).

## Acceptance criteria
- [ ] Tests: every filtered scan returns exactly brute force over the matching rows
- [ ] Gated tables in `results/V-20/` (100K, then 1M)
- [ ] Answer: cycles per row for each primitive and layout, and the selectivity at which scattered rows reach the random price
