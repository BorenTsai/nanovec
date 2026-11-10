# exec notes

## volcano.rs (V-02)
- **Textbook shape.** `trait Operator { fn next(&mut self) -> Option<Row> }`, with each operator holding its child as a `Box<dyn Operator>`. The Flat plan is `TopK(Distance(Scan))`. Per base row that costs two virtual `next()` calls (TopK → Distance → Scan), one kernel call through a fn pointer, and a 32-byte `Row` copied up the chain by value.
- **No per-row allocation.** `Row` borrows the vector as `&[f32]` from the base. `Scan` sets `dist = NaN` and `Distance` fills it in. The textbook model doesn't need a heap-allocated row, so none is used.
- **TopK is blocking.** On the first `next()` it drains its child into a k-sized max-heap of `Cand(dist, id, Row)`, ordered by (dist, id) so ties break by lower id like the ground truth. It then emits rows in ascending order.
- **`direct` baseline** (`src/bin/volcano.rs`): the same kernel fn-pointer call and the same `push_topk` heap in a plain `for` loop. Volcano minus direct is the cost of the operator model itself: virtual calls plus `Row` plumbing. Direct minus V-01's raw kernel time is the cost of top-k maintenance.

## vectorized.rs (V-03)
- **Shape.** `trait BatchOperator { fn next_batch(&mut self) -> Option<Batch> }` with boxed operators, as in volcano. `Batch` is `first_id` plus a contiguous `&[f32]` block of rows straight from the base (no copy), plus a `dist` column. Batch size is a runtime argument of `search`.
- **No per-batch allocation.** `Distance` owns a reusable `Vec<f32>`, and the batch it returns borrows it until the next call (a "lending" `next_batch(&mut self) -> Batch<'_, 'a>`), like a vectorized engine's operator-owned vectors.
- **TopK is the sink.** Its output ids aren't contiguous, so it is the loop in `search` that folds each distance column into the same `push_topk` heap that volcano and `direct` use, rather than an operator emitting batches.
- **Disassembly** (`results/V-03/asm_calls.txt`): `Distance::next_batch` is inlined into `search`; LLVM devirtualized the outer box because the plan is built in the same function. What remains per batch is one virtual call (`blr x9`, `Scan::next_batch`); per row there is one indirect kernel call (`blr x8`). In volcano, `flat()` is a separate function, so `TopK → Distance → Scan` stay virtual on every row (`results/V-02/asm_calls.txt` and `scripts/calls.sh target/release/volcano 7volcano6search`).
- **Sanity check, for later timing:** at batch = 1 vectorized does one virtual call and one kernel call per row, against volcano's two virtual calls plus one kernel call, so it should be close to volcano and slightly faster. **That is a timing claim and is not measured yet.**
