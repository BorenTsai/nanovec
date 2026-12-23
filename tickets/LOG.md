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
- 2026-11-09: Load gate relaxed 2.5 -> 6; the clock marker is the gate. V-01 unblocked.
- 2026-11-09: V-01 gated re-measurement: main sweep 7 kept / 1 discarded (clock marker), A/B 8/8 kept; NEON 4-wide loop kept (3–7% at d=100); SIMD streaming 43–53 GB/s at d≥100. In review.
- 2026-11-09: V-01 done after 4 review rounds (correctness + simplicity PASS). V-02 started.
- 2026-11-09: V-02 implemented (volcano engine, engine-agnostic harness); 10K/100K gated (8/8, 7/8 kept), recall@10 = 1.0 at all rungs; 1M timing pending (machine on battery + Low Power Mode since 17:43). In review.
- 2026-11-10: V-02 review fixes (push_topk #[inline] so direct and TopK match, MARKER_FLOATS, v01-table.py removed); 10K/100K numbers superseded; re-timing blocked: battery + Low Power Mode.
- 2026-11-10: V-03 started: vectorized engine + tests + disassembly (untimed; on battery).
- 2026-11-10: V-04 started: push engine + tests + disassembly (untimed; on battery).
- 2026-11-10: V-03 review fixes (query-dim assert, out-of-line plan builders so batch size is the only difference, buffer batch.min(n)); same for V-04 push.
- 2026-11-10: V-05 started: morsel + static-split engines, tests, disassembly (untimed; on battery).
- 2026-11-10: V-03/V-04 review fixes: black_box on all plans (inline(never) had not stopped devirtualization; earlier claim corrected), one engines binary with bench::start/end, clamp inside flat().
- 2026-11-09: Code reviews PASS for V-03 fixes, V-04, V-05 and the engines consolidation. All M1 engines are code-complete; timing for V-02..V-05 is pending AC power.
- 2026-11-10: V-06 sweep prep: synthetic generator + test, engines v06, table.py --csv, scripts/m1.sh (est. ~6 h); untimed (on battery).
- 2026-11-11: M1 stage 1 (V-02..V-05 timing) started on AC, Low Power Mode off.
- 2026-11-11: M2 tickets V-07 (IVF-Flat), V-08 (PQ/IVF-PQ), V-09 (HNSW), V-10 (engines on indexes), V-11 (Pareto + GloVe + reference check) filed. V-06 prep simplicity PASS (6 optional cleanups, deferred until timing ends).
- 2026-11-11: V-06 prep correctness FAIL (float synthetic data can trip the exact-recall assert and abort stage 2, plus 4 low findings); fixes queued for after stage 1.
- 2026-11-12: M1 stage 1 stopped at V-02 1M: 10K kept 8/8, 100K 10/32, 1M 3/40. Markers plateau at ~1176/1280/1657 ns in 240 s processes on this fanless Air. gated.sh died under set -e (now prints UNDERKEPT, exits 0).
- 2026-11-12: V-12 filed (clock under sustained load). First trace NOT REPRESENTATIVE (battery + LPM); bench.sh now aborts off AC.
- 2026-11-12: V-06 prep fixes applied by implementer (integer synthetic data, sift|syn arg, prefix guard, stage guard, UNDERKEPT); build/clippy clean, 14 tests pass.
- 2026-11-12: V-06 prep fixes re-review PASS (correctness). Stage-1 V-02 files archived to results/V-02/stage1-thermal/.
- 2026-11-12: V-12 AC trace: 1 thread keeps full clock for 300 s; 8 threads ~1200 ns at once. m1.sh 1M rungs now nq=20. Charger unplugged 11:56 during t8.
- 2026-11-13: V-12 reinterpretation: ~1200 ns ≈ E-core clock (M2 4P+4E), not all-core DVFS. Artifact v4 updated.
- 2026-11-13: V-13 filed (P-core share + cycles per cell via rusage v6), prioritized ahead of resuming stage 1.
- 2026-11-14: V-13 code: rusage v6 counters (p_share, cycles per row/dist) per rep, table.py --min-pshare, per-thread clock markers; validation pending AC.
- 2026-11-14: V-13 review fixes (Counters cut to cycles/pcycles, clock without cycles_per_dist, --min-pshare fails on lines without p_share).
- 2026-11-13: V-13 validation on AC: p_share 1.0 vs 0.0 (P vs background); 4 threads p=1.0 at 881 ns; 5 threads time-sliced p=0.84. Marker stays; p_share + cycles reported. V-04 100K attempt 1 archived (4/31 kept).
- 2026-11-13: stage 1 resumed (same args as m1.sh): V-04 n=100000/1000000, V-05 all rungs, V-05 e100k; log results/m1_stage1b.log
- 2026-11-14: stage 1b: V-04 100K 8/8, 1M 8/8; V-05 10K 8/8, 100K 8/8, 1M 1/40. V-05 1M: start markers ~830, end markers 1000-1120 right after 8-thread cells whose 5 reps are stable (8.0-8.2 ns/row). End marker measured post-load after-effects; bench::end now rests 10 s first. V-05 1M attempt archived, rerun.
- 2026-11-14: V-02..V-04 answers from gated runs (V-04 100K/1M with --min-pshare 0.99); set to in-review.
- 2026-11-14: V-02..V-04 review fixes: table.py --min-ghz + ghz metric (policy --min-pshare 0.99 --min-ghz 3.3 in CLAUDE.md); V-04 recomputed (1M anomaly = clock, push vs pull in cycles); V-02 superseded files deleted; caveats on V-02/V-03.
- 2026-11-14: V-02..V-04 review fixes in af5984b (--min-ghz; V-04 1M keeps 134/720 reps). Architect hold: 1M clock drop may be self-heating from DRAM streaming; V-12 streaming trace queued after V-06.
- 2026-11-14: V-06 sweep done (all cells kept >=7/8, 0 UNDERKEPT). V-12 refined: clock drop is NEON-DRAM-specific; stream test filed.
- 2026-11-14: reviews. Simplicity: V-02..V-04 PASS, V-06 arm PASS, V-13 + m1/gated FAIL (header comments >2 lines). Correctness: V-02..V-04 PASS, V-13 PASS, V-06 data PASS w/ gaps, V-05 1M PASS w/ disclosures. Architect decision: single-thread cells compared in cycles, ns filtered by --min-ghz; morsel cells unfiltered, ns + p_share, cycles never compared to single-thread; spawn+merge baseline added to V-05.
- 2026-11-14: V-12 stream test: 4 × 300 s single-thread runs (512 MB neon/scalar, 16 KB neon, alternating); evidence filled, conclusion left to architect.
- 2026-11-14: V-05 answer drafted (gated tables, T=1 filtered, tiny-n spawn+join+merge baseline 32–77 µs/query, E-clamped qualitative); in review.
- 2026-11-14: V-06 answer drafted for the M1 checkpoint (summary.csv via scripts/v06-summary.py); in review.
- 2026-11-14: V-12 conclusion: after ~20-40 s of sustained NEON the P-core clock is capped by work type (DRAM-NEON 2.3-2.4, L1-NEON 3.0-3.1, scalar 3.40). Low-GHz reps = sustained regime, not pollution. Status in-review.
- 2026-11-14: V-12 conclusion revised per correctness review (trigger = cumulative high-power work incl. multi-core, ns +38% not -28%, rests NOT VERIFIED).
- 2026-11-14: Final M1 fixes: stream.rs auto arm removed; table.py --csv removed; v06-summary helpers (summary.csv unchanged); V-05 policy (no --min-ghz on spawning cells, ghz/T exception); V-06 burst vs sustained, 2-thread ceiling, review bullet moved.
- 2026-11-14: M1 closed: V-02..V-06, V-12, V-13 PASS from both reviewers (final confirmation round). M1 checkpoint with user next.
- 2026-11-24: M2 started. M1 carry-over added to V-07..V-11 (cycles, burst vs sustained, build timing). V-07 in-progress.
- 2026-11-24: V-07 code: IVF-Flat (k-means, reordered contiguous lists), tests, run_config_approx, ivf binary; awaiting code review before timing.
- 2026-11-24: V-14 filed (access-pattern control: contiguous / random independent / dependent; predictions written first). Queued after V-07 timing. M1 ticket status 'closed' -> 'done' per README.
- 2026-11-24: V-07 10K (5/8) and 100K (8/8) gated; 1M blocked (battery).
- 2026-11-25: V-14 code (access patterns, tests); next_row mixes the step index (fixed-map walk would cycle in ~√n rows) — architect to confirm; awaiting review before timing.
2026-11-25 V-14 code committed f073ff8 (untimed); architect accepts step-index mixing in next_row; sent to reviewers
2026-11-25 V-07 1M gated run started (AC, LPM 0)
2026-11-25 V-14 simplicity review: PASS (optional: private next_row, dependent returns f64, start() arg hack, stale NOTES line)
2026-11-25 V-14 correctness review: PASS (low: dependent ALU/hash cost needs cache-resident control; random b=1 call shape; 128 B lines not 64 B)
2026-11-25 V-07 1M gated: kept 6/7, run7 excluded (spanned sleep, ended on battery); Answer written; sent to reviewers
2026-11-25 V-07 final reviews: correctness PASS (2 rewordings applied), simplicity FAIL→fixed (v07-summary.py output saved as summary_<n>.txt and cited); V-07 done
2026-11-25 V-07 simplicity re-review: PASS
2026-11-25 V-08 started (code only; timing waits for AC and V-14 baselines)
- 2026-11-25: V-08 code: PQ + IVF-PQ with re-rank (reuses ivf), 3 tests, pq binary; untimed; m=d control recall 0.975 at 10K (k-means misses rare values) — architect question.
2026-11-25 V-08 code committed 9a6db66 (untimed); m=d control kept as measured; sent to reviewers
2026-11-25 V-08 simplicity review: PASS (optional: drop IvfPq::scanned forwarder, decode test-only, comment at nlist=1 special case, wrap long lines)
2026-11-25 V-08 correctness review: PASS (low: no ADC-only search test at nlist>1; pre-size codes; Answer notes added)
2026-11-25 V-08 follow-ups 19f3ed9 (ADC-only search test nlist>1, pre-sized codes, simplicity nits); code ready, timing waits for AC
2026-11-25 V-09 started (code only)
- 2026-11-25: V-09 code: HNSW (flat per-layer adjacency, heuristic + keepPruned fill, hop/dist counters), 2 tests, hnsw binary; untimed 10K build 0.76/1.38/3.66 s; 1M build projected over the 2 h budget.
2026-11-25 V-09 code committed c47d25e (untimed); keepPrunedConnections accepted; 1M plan pending 100K build times; sent to reviewers
2026-11-25 V-09 simplicity review: FAIL (required: unused pub m field; optional: test-only helpers, Stats derives, single-pass mean, level draw, Cand clone, stale NOTES)
2026-11-25 V-09 correctness review: PASS (medium: new node linked to cap not M; fixed by architect decision). Follow-ups sent to implementer
- 2026-11-25: V-09 review follow-ups: new nodes link M (cap 2M only for back-links), tighter ef>=n distance bound, simplicity fixes; untimed 10K build 0.57/0.80/1.42 s.
2026-11-25 V-09 simplicity re-review: PASS (2b5ed16)
2026-11-25 V-09 correctness re-review: PASS (2b5ed16); stale control comment fixed; V-09 code ready, timing waits for AC
2026-11-30 V-14 100K gated run started (AC, LPM 0; load avg 50 at start, bench.sh waits for <6)
2026-11-30 V-14 gated 100K/1M/d768 done (8/8, 7/8, 7/8); Answer written; sent to reviewers
2026-11-30 V-14 final reviews: correctness PASS, simplicity PASS (wording fixes applied); V-14 done. T-01 corrected to local (../experiments/T-01) in V-08 note
2026-11-30 V-15 filed (write path and freshness: Flat, IVF-Flat, IVF-PQ, HNSW, SPFresh-style IVF, buffered segment), predictions written
- 2026-11-30 15:40 V-08: 100K gated kept 8/8, peak RSS 136–139 MB; tables saved (10K kept 6/8). 1M gated started.
- 2026-11-30 23:30 V-08: 1M gated kept 7/8, RSS 1.19 GB; Answer written, status review.
- 2026-11-30 23:32 V-09: 10K gated started.
- 2026-11-30 V-08: both reviews FAIL (re-rank range, unidentified table/code split, RSS metric, overclaims); Answer revised; split script trimmed.
- 2026-12-01 V-08: correctness PASS, simplicity PASS (second round); done.
- 2026-12-01 V-09: 10K gated kept 8/8, peak RSS ~18.7 MB; 100K gated started.
- 2026-12-01 V-09: 100K gated kept 8/8; user chose 1M with all M × 5 processes; started.
- 2026-12-01 V-09: 1M blocked, machine on battery.
- 2026-12-01 V-09: Answer part 1 (10K, 100K) written; 1M pending AC power.
- 2026-12-01 V-09: part 1 correctness review FAIL (wrong V-07 table, cache claim too strong, chain floor by construction, single-run values); revised.
- 2026-12-01 V-09: Answer part 1 correctness re-review PASS. 1M still waiting for AC.
- 2026-12-01 V-09: 1M started on AC (bench.sh, 5 processes, all M); V-15 implementer paused.
- 2026-12-02 V-09: 1M kept 5/5 (run1 spanned idle sleep, kept: cycles within 4.3%); bench.sh now uses caffeinate -i; Answer part 2 written; status review.
- 2026-12-02 V-09: correctness FAIL (RAM claim compared harness RSS, chain range, unsaved run1 check) and simplicity FAIL (merge parts); Answer merged and corrected: HNSW index is 97–276 MB larger than IVF-Flat's.
- 2026-12-02 V-09: correctness PASS, simplicity PASS; wording nits applied; done.
- 2026-12-02 V-15: merged into main (e0bf3e1) after correctness PASS + simplicity PASS; 100K gated runs (random, drift) started.
- 2026-12-02 01:58 V-15: AC cut for ~15 s (01:58:06 battery → 01:58:19 AC, no sleep, LPM 0 on battery) during drift run 4; run 4 excluded (results/V-15/n100000-drift-power-cut.txt). Random runs (done 01:32) unaffected.
- 2026-12-02 V-15: 100K gated done (random 7/8; drift 6 used: run4 AC cut, run8 slept between runs); caffeinate now covers whole bench/gated scripts; Answer part 1 (100K) written.
- 2026-12-02 V-15: part 1 reviews FAIL/FAIL (thesis, repetition, HNSW verdict is a miss, IVF-PQ cause, payback both orders, sleep evidence, insert-cell rule, bench.sh read the 5-min load); all fixed, summaries unchanged. User chose: buffered segment, then 1M random only.
- 2026-12-02 V-15 phase 2 decisions recorded: buffered.rs (HNSW only, B = 1/2/5/10% of n, reference in-process), fresh times control rebuilds and skips Flat above 100K; 1M random only.
- 2026-12-02 V-15: part 1 correctness PASS (after the ticket:160 figure fix); simplicity fixes applied (caffeinate -i did not stop run8's sleep → -is, NOT VERIFIED; Flat row labelled; naming nits). Simplicity re-check pending.
- 2026-12-02 Plan revised (PLAN.md §12, user-approved): V-10 reframed (throughput under concurrency, HNSW prefetch), V-11 shrunk (reference check, IVF edge, GloVe + high-d), V-16 SQ8, V-17 PQ per-query tables, V-18 counter spike filed; V-15 drift → held-out clusters, SPFresh only if earned; M4 via T-06/T-08 simulators; M5 trimmed; private GitHub remote. IVF-Flat 'doubles RAM' corrected (V-07, blog v12).
- 2026-12-02 V-15: Answer part 1 (100K): correctness PASS, simplicity PASS (two nits applied). Ticket stays in-progress for phase 2 (buffered segment) and 1M random.
- 2026-12-02 V-15 phase 2 built (buffered.rs, rebuild timing, Flat skipped >100K); decisions: PQ rerank 40/160 and buffered ef 40/80 by rung; run order buffered 100K → buffered 1M → fresh 1M ×5.
- 2026-12-02 Process change (user: speed up): parallel implementers in worktrees (V-17 → nanovec-v17, V-10 → nanovec-v10; builds under taskpolicy -b while timing runs); one timing queue run back to back on AC; one review round per stage, nits fixed by the architect under the override rule (CLAUDE.md), only wrong numbers or claims block.
- 2026-12-02 V-15 phase 2 merged into main: correctness PASS; simplicity findings applied and verified by architect (equivalence identical: V-09 hnsw 28 lines, buffered smoke 8 lines) under the one-round policy.
- 2026-12-02 16:4x V-15 timing queue started on AC: buffered 100K gated → buffered 1M gated → fresh 1M random ×5 (bench.sh).
- 2026-12-02 22:0x V-15: timing queue done (buffered 100K 8/8, buffered 1M 6/8, fresh 1M 4/5 with run5 lost to AC; top-up due); caffeinate -is held; Answer part 2 written (fresh 1M provisional).
- 2026-12-02 V-15 part 2: simplicity FAIL (buffer verdict overstated; 1M HNSW insert quoted twice with different sources) fixed by architect; script nits applied (100K summaries unchanged). Correctness review of part 2 pending.
- 2026-12-02 V-15 part 2: correctness FAIL (reference-insert gap was run1-only; HNSW growth one step) fixed by architect after verifying medians; both reviews now satisfied. Fresh 1M stays provisional until the top-up run.
- 2026-12-02 21:5x Queue 2 armed (waits for AC): V-15 1M top-up ×2 (main) → V-17 100K gated + 1M pairs ×5 (nanovec-v17 build) → V-10 1M burst ×5 per index + sustained (nanovec-v10 build). V-10 and V-17 passed review; they merge after their runs.
- 2026-12-03 V-19 filed (held-out-cluster drift, split from V-15 so V-15 can close after its 1M top-up). V-11 started (reference HNSW, IVF sweep edge, GloVe-100; GIST-960 download awaits the user).
- 2026-12-03 User decision: hold off on GIST-960 (V-11 runs GloVe-100 only for now). Queue 2 started on AC at 12:37.
- 2026-12-03 V-18 done and merged: counters readable without sudo (custom Instruments package); page walks ~0.91/row at 1M for random/dependent rows (0.03–0.05 at 100K); their cost share NOT VERIFIED. Review: one round, fixes applied by architect.
- 2026-12-03 V-16 review fixes verified by architect (one shared IVF scan, u8 kernel through a pointer: blr=1 in IvfSq8::search, no inlined kernel ops; V-07 labels 22/22 unchanged). Queue 3 armed: V-16 100K gated + 1M ×5 after queue 2.
- 2026-12-03 13:00 AC lost mid-run: V-15 top-up n1000000-random-2_run1 (12:37–13:08, markers 827/828) excluded for power; queue 2's later steps refused off AC (nothing recorded). Queue 4 armed: one run per bench.sh call, AC wait before each, runs ending off AC redone under a new tag; order V-15 → V-17 → V-10 → V-16.
- 2026-12-03 V-15 done: fresh 1M final on 5 runs (top-up clean in queue 4); numbers moved ≤ ~1%; drift follow-up is V-19.
- 2026-12-03 V-17 merged into main: per-query tables 1.6–1.9× less work at 1M (2.3–2.8× at 100K), ties IVF-Flat at nlist 1000 at 1M, IVF-Flat's best still 1.3–1.8× ahead; table cost measured 9.4 cycles/entry at m = 16. 1M provisional on 3 kept runs; top-ups queued.
- 2026-12-03 V-11 round 1: one-round review FAIL on one sentence + nits, fixed by implementer (47b717a/2d9992a): usearch reference within 1.00–1.11× of our HNSW's distances; GloVe-100 verified (2/100000 differing distances, reverse recall 0.9999). Queue 6 armed for V-11 timed runs (SIFT edge 100K/1M, GloVe ivf/hnsw 100K).
- 2026-12-03 V-19 reviewed (PASS; IVF-PQ cause marked NOT VERIFIED; SPFresh not earned for IVF-Flat) — untimed: IVF-Flat B queries scan 2.23× a rebuild's rows (3.99× after deletes), IVF-PQ B recall −0.087, HNSW holds. Queue 7 armed: V-19 holdout 100K ×8 after queue 6.
- 2026-12-03 Contamination found: V-10's first timed runs (15:10–19:04) overlapped other agents' builds and untimed runs (taskpolicy -b did not isolate them: flat r1 ran at 1.49 GHz effective on P-cores). Cycle-based results are unaffected (V-17 busy vs quiet: −1.5%..+1.2%, median 0.0%), but V-10 measures wall-clock QPS, so it is re-run (queue 8). New rule: while a timed queue runs, agents read, write and review but build and run nothing. V-17 done and merged (final on 5 kept runs).
- 2026-12-03 V-16 done (review PASS): SQ8 2.4–2.5× cheaper HNSW per query at 1M (memory-side gain), IVF 1.6–1.8×; merge waits for an idle machine.
- 2026-12-03 V-11 done (one-round review FAIL on two claims, fixed): our HNSW within 1.00–1.11× of usearch; IVF edge (nlist 8000 at 1M) does not pay; GloVe 100K: IVF-Flat matches or beats HNSW by 7% / 1% / 17% at 0.90/0.95/0.99 (interpolated). Merge waits for an idle machine.
- 2026-12-03 23:5x Integrated V-16, V-10, V-19, V-11 into main (merges resolved as text during timing; build/clippy/tests and 10K equivalence run in a short queue pause: V-07/V-08/V-09/V-16 labels identical; results/merge-2026-12-03/equivalence.txt). V-10 re-run and V-19's remaining runs continue from their worktree builds.
- 2026-12-04 M3 started: V-20 (filter primitives price list) and V-21 (filtered ANN strategies) filed with predictions. Blog updated to v13 (findings 8–9, §6, §7 map rows, B.5 cards V-11/15/16/17/18, status).
- 2026-12-04 12:05 Queue 8 (V-10 re-run) held so V-20/V-21 can build, test and smoke-test on an idle machine after queue 7 (V-19) ends; resumes after that window.
- 2026-12-09 V-19 done: unseen regions cost IVF-Flat work (B queries 2.23x rows, all queries 1.18x cycles), not recall (+0.018 for B); HNSW unaffected; IVF-PQ B queries -0.087 (cause NOT VERIFIED; codebook-only retrain filed as follow-up). 1M skipped by architect exception. Review FAIL -> 7 fixes applied. Repo public since the user's 2026-12-06 scrub; a local git clean filter keeps new outputs scrubbed.
- 2026-12-09 Queue 8 (V-10 exclusive re-run, never started) killed: the macOS /tmp cleaner deleted its script during the pause. Its runs move to a new combined queue (V-20, V-21, then V-10).
- 2026-12-09 22:0x Queue 10 started: V-20 gated 100K/1M (2c31291), V-21 gated 100K nq 500 (7f2e1c9), then V-10 exclusive re-run (639b1dc). V-20 review FAIL x2 -> fixed (permutation ts, seeded window order, Q6 control); V-21 adopted filter.rs.
- 2026-12-09 V-22 (attribute index, D3) and V-23 (partitioned vs global, D4) filed with predictions; they complete M3's Track D after V-20/V-21.
- 2026-12-09 22:41 Queue 10 stopped after V-20 (8/8 kept at 100K and 1M). V-21's timed batch aborted after 4 runs: review found its uncorrelated filter was the same rows for every query (small-m cells priced cache hits); runs set aside under results/V-21/aborted-2026-12-09-same-rows/, never cited. Build window: V-21 fixes, V-22/V-23 builds. V-20 Answer written, in review.
- 2026-12-09 V-20 done and merged: a predicate costs ~1 cycle per table row (branchless bitmap); contiguous matches ~38 cycles (streamed); scattered matches 3.2x streamed at 50% and the random price by <=10% (wrong at 50%); a dense touching control beats the gapped scan at 50% (access pattern, not bytes; mechanism NOT VERIFIED); a column-scan find term (1.2-1.6M at 1M) exceeds a whole HNSW query, so PLAN 12.3's crossover holds only with an attribute index (V-22). Answer review FAIL -> 10 fixes. main: build/clippy clean, 42 tests pass.
- 2026-12-09 23:3x Queue 11 started: V-21 gated 100K nq 500 (eb3e32f, after review fixes: per-group uncorrelated windows, first-attempt and give-up stops); then a build gate for V-23's rebase and fixes; then V-22 100K/1M (141e468; code PASS, Work log fixed), V-23 100K, V-10 exclusive re-run.
- 2026-12-10 04:03 Gate closed after the build window (lost 00:28-03:40 to a usage limit). V-21 100K gated: 7/8 kept; Answer drafted, review FAIL -> 6 text fixes in progress. V-23 rebuilt (55f5cc3) after review fixes; re-review PASS. V-21 1M crossover mode (a123b0a) built and smoked. Queue 11 now: V-22 100K/1M, V-23 100K, V-10; queue 12 after it: V-21 1M (nq 250, ~1.9 h).
- 2026-12-10 07:34 Queue 11 done: V-22 100K 8/8 and 1M 8/8, V-23 100K 8/8, V-10 exclusive re-run 20 burst + 4 sustained runs all on AC. Queue 12 (V-21 1M crossover) running. Analysis delegated: V-22, V-23 implementers draft Answers; a V-10 analyst tabulates the exclusive runs.
- 2026-12-10 09:21 Queue 12 done: V-21 1M crossover 8/8 kept. All M3 timing finished. Analysis resumed after a usage limit (08:40 reset): V-21 1M Answer, V-22 Answer, V-10 analysis, V-23 Answer review.
- 2026-12-10 V-21, V-22, V-23 done and merged to main. Build/clippy clean, 50 tests pass; untimed 10K equivalence identical for ivf/hnsw/pq/sq against V-07/V-08/V-09/V-16 and for filtered/partitioned/filter/attrindex against their branch builds (results/merge-2026-12-10/equivalence.txt). V-10 Answer review fixes in progress (agent hit a usage limit).
- 2026-12-10 V-10 done and merged (exclusive re-run; Answer review FAIL -> 11 fixes). M3 tickets V-20..V-23 done; M2's V-10 closed.
- 2026-12-10 M3 checkpoint: PLAN §13 records M3 status, verdicts on §12.3 (filters prediction missed; throughput held in part) and open items. Blog v17: new chapter 7 (filtering), findings 10-11, map rows, appendix B.6.
- 2026-12-10 User chose M4 (SSD and remote tiers) plus all three M3 loose ends. Filed V-24 (SSD tier), V-25 (remote tier), V-26 (counters follow-up), V-27 (IVF-PQ drift retrain), V-28 (tenants at 1M), each with predictions.
- 2026-12-11 01:1x Queue 13 started: V-28 tenants at 1M, 5 processes via bench.sh (7469126). V-27 done pending review (centroid-only retrain recovers 88% of IVF-PQ's held-out recall loss; codebooks 60%). V-24, V-26 finishing text; builds wait for the next gate.
- 2026-12-11 V-28's 5 timed processes done (queue 13, 01:11-03:36). Gate (queue 14) idle 03:37-11:45 during a usage-limit stop; build window now: V-24 review fixes, V-25 first build, V-26 binaries, V-27 test. V-26 recordings follow.
- 2026-12-22 Resumed after a weekly usage limit (Dec 11-16) and an idle week. Queue 14 killed at its gate (the /tmp cleaner had deleted its script). Queue scripts now live in nanovec/queues/ (git-excluded) so the cleaner cannot remove them.
- 2026-12-22 V-27 done and merged: re-clustering recovers 88% of IVF-PQ's held-out recall loss, codebooks alone 60% (one split, one seed). main: 51 tests; PQ 10K labels identical to V-08 (results/merge-2026-12-22/equivalence.txt).
- 2026-12-22 Queue 15 started (exclusive): V-28 sixth process, V-26 six counter recordings (be7c5a2), V-24 SSD 100K gated + 1M x5 (3130acf; re-review PASS, robustness fixes). V-25 (remote) in code review; its ~6 h of timed runs follow.
- 2026-12-22 V-26 done and merged (no code changes): flat > 64 GB/s not testable with the M2's events; HNSW prefetch stalling at T=4: more page walks ruled out, dropped prefetches not supported, most extra cycles unexplained; V-22 find-alone gap is dispatch bubbles with identical instructions, root cause not testable. Review FAIL -> 5 wording fixes.
- 2026-12-22 19:16 Queue 16 started (exclusive): re-runs lost to the 13:33 and ~15:40 power drops (V-28 r7, V-24 1M ivf r6, V-24 100K hnsw-b gated), then V-25 remote tier (f4249ab; 100K x5 at RTT 1/20/80, 1M x5 at 20 ms; calibration in every process). V-24 and V-26 Answers reviewed and fixed; V-26 merged.
