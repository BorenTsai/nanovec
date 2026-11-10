# exec notes

## volcano.rs (V-02)
- **Textbook shape.** `trait Operator { fn next(&mut self) -> Option<Row> }`, with each operator holding its child as a `Box<dyn Operator>`. The Flat plan is `TopK(Distance(Scan))`. Per base row that costs two virtual `next()` calls (TopK → Distance → Scan), one kernel call through a fn pointer, and a 32-byte `Row` copied up the chain by value.
- **No per-row allocation.** `Row` borrows the vector as `&[f32]` from the base. `Scan` sets `dist = NaN` and `Distance` fills it in. The textbook model doesn't need a heap-allocated row, so none is used.
- **TopK is blocking.** On the first `next()` it drains its child into a k-sized max-heap of `Cand(dist, id, Row)`, ordered by (dist, id) so ties break by lower id like the ground truth. It then emits rows in ascending order.
- **`direct` baseline** (`src/bin/volcano.rs`): the same kernel fn-pointer call and the same `push_topk` heap in a plain `for` loop. Volcano minus direct is the cost of the operator model itself: virtual calls plus `Row` plumbing. Direct minus V-01's raw kernel time is the cost of top-k maintenance.
