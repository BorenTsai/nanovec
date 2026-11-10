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
- **Disassembly** (`results/V-03/asm_calls.txt`, after the V-03 review). `flat()` builds the plan out of line (`#[inline(never)]`, as in volcano), so the operator calls stay virtual. Per batch, `search` calls `Distance::next_batch` through a vtable, and that calls `Scan::next_batch` through a vtable; per row there is one indirect kernel call. At batch = 1 this matches volcano's two virtual calls plus one kernel call per row, so **batch size is the only difference between the engines.**
- **Sanity check, for later timing:** at batch = 1 the call structure is the same as volcano's, so the times should be close. **This is a timing claim and is not measured yet.**

## push.rs (V-04)
- **Shape.** `trait Consumer { fn push(&mut self, chunk: &Batch); fn finish(&mut self) -> Vec<u32> }`. The scan loop in `search` drives, pushing `chunk` rows at a time into a boxed `Distance`, which computes the distance column into its own buffer and pushes into a boxed `TopK`. `finish()` flows down the pipeline at end of input. It reuses V-03's `Batch` and the shared `push_topk`. Chunk 1 is tuple-at-a-time push.
- **Disassembly** (`results/V-04/asm_calls.txt`): `push::flat()` is out of line, like the others. Per chunk, the scan loop calls `Distance::push` through a vtable, and that calls `TopK::push` through a vtable; per row there is one indirect kernel call. This is the mirror image of vectorized pull's two virtual calls per batch, so **push chunk = c vs vectorized batch = c differs only in control-flow direction**. At chunk 1, both also match volcano's two virtual calls per row.
