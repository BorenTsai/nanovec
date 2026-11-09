# V-05: morsel-driven parallel execution
Status: todo | Milestone: M1 | Depends on: V-04

## Question
How does a vector scan scale across cores when work is split into small morsels handed out dynamically, compared with a static split?

## Refined
- `src/exec/morsel.rs`: the base vectors are split into morsels (a size parameter). Workers (`std::thread::scope`) claim the next morsel through an `AtomicUsize`, run the push/vectorized pipeline on it, and keep a thread-local top-k. The top-k lists are merged at the end.
- Baseline: a static split into T equal ranges.
- Sweep threads 1, 2, 4, 8 and morsel size, at 100K and 1M. Record P-core vs E-core effects (the M2 has 4P + 4E, so a static split should suffer when E-cores lag).
- Batch many queries per pass vs one query per pass, if that turns out to be the dominant factor; report it.

## Acceptance criteria
- [ ] recall@10 = 1.0
- [ ] Scaling curves (QPS vs threads) for morsel vs static, saved in `results/V-05/`
- [ ] Answer explains the scaling limit with evidence: memory bandwidth vs E-core imbalance vs merge cost

## Work log

## Review

## Answer / Evidence
