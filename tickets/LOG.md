# Work log
- 2026-11-09: PLAN v2 approved. Repository scaffolded. Tickets V-00 to V-06 (M0 + M1) filed.
- 2026-11-09: V-00 implemented; 1M ground truth matches provided at every rank by distance (differences are ties only). In review.
- 2026-11-09: V-00 review fixes (single-threaded GT, tie-aware recall, gt check); 10K/100K GT byte-identical after change; tie-aware 1M recall@1/@100 = 1.0. Back in review.
- 2026-11-09: V-00 round-2 fix: exact tie-aware recall (ids only, l2sq on both sides, no epsilon); 1M recall@1/@100 still 1.0. Back in review.
- 2026-11-09: V-00 done after 3 review rounds (correctness + simplicity PASS). M0 complete. V-01 waits for AC power with Low Power Mode off.
- 2026-11-09: Decision: repo stays local-only (no GitHub remote).
- 2026-11-09: V-01 implemented (scalar/auto/NEON kernels, asm proof, 5-run table on AC, LPM off); SIMD streaming hits ~50 GB/s at d>=128. In review.
- 2026-11-09: V-01 review fixes: ≥100 ms × 5 in-process harness, d=100 added, NEON 4-wide loop kept (6–7% at d=100 in L1), data::l2sq → l2sq_auto (GT sha256 unchanged), scripts merged into bench.sh. Machine contended: only 1 of 15 new processes at full clock. Back in review.
- 2026-11-09: V-01 blocked: clock marker + gate added, but the 1-min load stayed 4.1–8.6 (never < 2.5) for 20 min, so no gated runs. Waiting for a quiet machine.
