# V-12: P-core clock under sustained load (fanless M2 Air)
Status: closed | Milestone: M1 | Depends on: V-01

## Question
Stage 1 lost the 1M rung: 37 of 40 runs drifted from the 830 ns marker to plateaus near 1176, 1280 and 1657 ns. How fast does a core slow down under sustained load, and how long does it take to recover? The answer sets how long a timed process can run and how long to rest between runs.

## Refined
- `src/bin/clock.rs`: keep T threads busy (1 and 8) for S seconds with the marker kernel; thread 0 records the marker every ~0.6 s. Then rest, taking a short probe every 10 s, to trace recovery.
- Start from an idle machine (load < 6, nothing timed in the last 10 min). On AC power with Low Power Mode off.

## Hypotheses
- The plateaus are discrete DVFS steps (830 ns ≈ 3.5 GHz; 1657 ns = 2× slower), entered after tens of seconds of load and held while the chassis is hot.
- 8 busy threads reach the slow plateaus sooner than 1.

## Acceptance criteria
- [ ] Raw traces in `results/V-12/` (1 and 8 threads)
- [ ] Answer: time to the first plateau, the plateau levels, recovery time; the run budget and rest gap for gated runs

## Work log
- 2026-11-13: filed by the architect after stage 1 stopped at the 1M rung (3 of 40 kept)
- 2026-11-13: first trace ran on battery with Low Power Mode on (the laptop was unplugged overnight; the ad-hoc command skipped the AC check). Moved to `results/V-12/not-representative-lpm/`. What it does show: under LPM the marker is pinned at ~1435 ns for 1 thread (flat for 300 s), and is ~1.6–2.5k ns noisy with 8 threads. Fix: `bench.sh` now refuses to start any run off AC / with LPM on. Rerun on AC.
- 2026-11-12: AC rerun via bench.sh (`results/V-12/t1_run1.txt`, `t8_run1.txt`). t1 fully on AC. The charger was unplugged at 11:56:36 (pmset log), near the end of t8's busy phase, so t8 after ~t=240 s is suspect.
- Decision (architect): 1M rungs in m1.sh use nq=20 instead of 100 (≈50 s per process instead of ≈240 s; the slowest cell is still ≥100 ms per rep).

- 2026-11-14 (stream test, implementer):
  - **Binary.** `src/bin/stream.rs <mb> <secs> <k>[,<k>…]` is single-threaded and calls `request_p_cores()`. It streams a buffer of `mb` MB (synthetic d=128 rows; 0.016 gives 31 rows = 15.9 KB) with `l2sq_<k>` and cycles through the kernel list every 5 s window. Per window it prints `ghz` = Δcycles / Δns (`bench::Counters`), `gb_per_s` and `p_share`.
  - **Runs.** Through `scripts/bench.sh results/V-12 stream-<tag> 1 target/release/stream …`, 300 s each with 120 s rest between, in this order: 512 neon (03:32), 512 scalar (03:39), 0.016 neon (03:46), 512 neon,scalar (03:53). All on AC with `lowpowermode 0` (`results/V-12/power_stream-*.txt`).
  - **Summary script.** `scripts/v12-stream-minutes.py` → `results/V-12/stream_minutes.txt` (median GHz and GB/s per minute and kernel).
  - **Caveat.** The 512-scalar, L1 and alternating runs each started 120 s after the previous 300 s run, not from a cold chip.

## Answer / Evidence (partial)
- **One busy thread holds full clock for 5 minutes on AC.** t1 median marker per 15 s window is 832–904 ns throughout 300 s, and 815–835 ns at rest. So single-thread heat alone does not explain stage 1's plateaus.
- **8 busy threads drop the marker to ~1200 ns at once** (t8 windows 0–225 s: 1199–1244 ns), and it recovers to ~830 ns within 10 s of rest. That is the all-core clock, not slow heating.
- Correction (user caught it): the M2 has 4 P + 4 E cores, so 8 busy threads put some on E-cores, possibly the marker's. 830 ns × 3.49/2.42 GHz ≈ 1197 ns, which matches t8 (~1200) and stage 1's 1176 plateau. Working hypothesis (NOT VERIFIED): stage 1 failed because busy apps held the P-cores and the scan thread was moved to an E-core, not because the clock dropped. The 1657 ns level is unexplained. Next: 4 vs 5 threads, with the marker on every thread.
- 2026-11-14: V-04 counters (architect read): at 100K every cell runs at 3.40 GHz effective (cycles/ns) for the whole process. At 1M, 3 of the first 4 processes start at 3.40 and drop to 2.5–3.0 GHz after the first few cells, then stay there; run2 stays at 3.40. New hypothesis (NOT VERIFIED): sustained DRAM streaming (not in-L1 compute, which V-12 t1 showed holds 3.5 GHz for 300 s) heats this fanless SoC enough to lower the P-core clock. If true, the low-clock reps are the workload's own behaviour, not pollution, and `--min-ghz` reports cold-chip numbers. Test after V-06: 1 thread streaming the 1M base for 300 s, effective GHz per 5 s, vs the same in L1.
- 2026-11-14: V-06 per-rep GHz (cycles/ns, `results/V-06/`) refines this. Single-thread **scalar** cells hold 3.40 GHz in every process, at every rung, even right after 4-thread work. Single-thread **NEON** cells that stream DRAM drop to 2.0-2.9 GHz in the same processes (100K d=768: 1.8-2.9; 1M d=128: 2.3-3.1, except run1 at 3.40). 100K d=128 NEON (51 MB, also beyond cache) holds 3.40. So the drop follows what the thread is doing, not just how hot the chip is. Hypotheses (NOT VERIFIED): (a) heat: a warm chip caps only high-power (SIMD + DRAM) work; (b) policy: the power manager lowers the clock for memory-stalled threads. Test: `src/bin/stream.rs` streams a buffer single-threaded for 300 s, switching kernel every 5 s, printing effective GHz and GB/s per window. Runs: neon on 512 MB; scalar on 512 MB; neon on 16 KB (L1); neon,scalar alternating on 512 MB. Under (a) GHz falls over minutes and the alternating scalar windows fall with it; under (b) neon-DRAM is low from the first window and scalar windows stay at 3.40.

### Stream test (2026-11-14): evidence only; the architect writes the conclusion
From `results/V-12/stream_minutes.txt` (median effective GHz per minute; min–max over that minute's 5 s windows) and the raw `results/V-12/stream-*_run1.txt`:

| run | min 0 | min 1 | min 2 | min 3 | min 4 |
|---|---|---|---|---|---|
| 512 MB neon | 2.65 (2.04–3.40) | 2.42 (2.31–2.63) | 2.38 | 2.35 | 2.32 (2.20–2.36) |
| 512 MB scalar | 3.40 (3.35–3.50) | 3.40 | 3.40 | 3.40 | 3.40 (3.35–3.40) |
| 16 KB (L1) neon | 3.39 (2.89–3.40) | 3.02 | 3.06 | 3.09 | 3.07 (2.91–3.25) |
| 512 MB alternating: neon windows | 3.38 (2.79–3.40) | 2.69 | 2.74 | 2.66 | 2.63 |
| 512 MB alternating: scalar windows | 3.40 (3.38–3.40) | 3.27 | 3.28 | 3.27 | 3.25 |

Observations:
- **512 MB neon is not low from the first window; it falls after ~20 s.** Windows at t = 5, 10, 15 and 20 s run at 3.40, 3.38, 3.37 and 3.39 GHz (51.7–52.3 GB/s). Then t = 25 s: 3.12, t = 30: 2.44, t = 35: 2.11, t = 40: 2.04 GHz. From minute 1 it holds 2.3–2.4 GHz at 37–39 GB/s (`stream-512neon_run1.txt`).
- **512 MB scalar holds 3.40 GHz for all 5 minutes** (per-window min 3.34) at 5.6–5.8 GB/s.
- **16 KB neon (in L1, no DRAM traffic) also drops, later and less.** It holds 3.40 until t = 35 s, falls to 2.89–2.92 at t = 45–50 s, and settles at 3.0–3.1 GHz (54–56 GB/s from L1).
- **Alternating neon/scalar on 512 MB:** in minute 0 both run at about 3.40 (the first neon window below 3.3 is t = 45 s, at 3.23). From minute 1 the **neon windows run at 2.6–2.7 GHz and the scalar windows at 3.25–3.28**. So the scalar windows don't stay at 3.40, but they sit only ~4% below it, while the neon windows sit ~20% below. The neon windows here are higher than in the pure-neon run (2.6–2.7 vs 2.3–2.4).
- p_share ≥ 0.98 in every window of every run (raw files), so these are P-core clock changes, not E-core placement.

### Conclusion (architect, 2026-11-14; revised after correctness review)
- **Neither hypothesis alone.** The drop is not instant (so not (b)), and it does not hit all work equally (so not one heat cap). In the stream test (`results/V-12/stream-*_run1.txt`), after **~20–40 s of sustained single-thread NEON work** the P-core clock is capped, and the cap depends on the current work:
  - NEON streaming DRAM settles at **2.3–2.4 GHz**: 52 → 37–39 GB/s, so throughput −28% and ns/row about +38%.
  - NEON in L1 settles at **3.0–3.1 GHz**.
  - Scalar streaming DRAM holds **3.40 GHz** for 5 min.
  - Alternating: neon windows 2.6–2.7, scalar windows 3.25–3.28, so the cap is shared state.
- Reading (NOT VERIFIED: power and temperature need `powermetrics`, which needs sudo): a slow-acting power/thermal limit set by recent power draw. High-power work (SIMD + DRAM, or many cores) reaches it; single-thread scalar work does not.
- **The low-GHz reps in V-04/V-06 are sustained-regime behaviour, not other programs.** In V-06 they appear after a process's earlier high-power work, which is not always NEON. In `n100000-syn-d768-1_run1.txt` the first NEON cell is already at 2.87 → 2.30 GHz after <2 s of NEON; before it ran ~3 min of single-thread scalar cells at 3.40 GHz, then ~16 s of morsel4 and ~11 s of morsel8 scalar on 4–8 cores. So the trigger is cumulative high-power work in the process (NEON or multi-core), not NEON time alone.
- **Run budget:** a NEON cell measures the full-clock ("burst") regime only on a rested chip, with no sustained high-power work before it in the same process. Sustained throughput must be measured explicitly over ≥60 s; the stream test is that measurement for a 1-thread scan.
- **Policy:**
  - Engines are compared in cycles per row (clock-independent).
  - Single-thread ns is reported as "burst" (`--min-ghz 3.3`), with V-12's sustained figure alongside.
  - `--min-ghz` is invalid for cells that spawn threads per query: spawn/join wait adds wall time with no counted cycles (V-05 review: 10K T=1 effective 3.05–3.19 GHz).
  - Rests: after a 300 s run, 120 s was enough (later runs' first windows at 3.38–3.50 GHz). The 10 s end-marker rest is NOT VERIFIED as sufficient beyond the V-05 1M rerun passing with it.
- **Database property:** on fanless hardware, sustained throughput is below burst, and SIMD scans pay the most (−28% here). Benchmark for ≥1 minute before quoting sustained QPS.
