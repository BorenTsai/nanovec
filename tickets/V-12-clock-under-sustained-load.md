# V-12: P-core clock under sustained load (fanless M2 Air)
Status: in-progress | Milestone: M1 | Depends on: V-01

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

## Answer / Evidence (partial)
- **One busy thread holds full clock for 5 minutes on AC.** t1 median marker per 15 s window is 832–904 ns throughout 300 s, and 815–835 ns at rest. So single-thread heat alone does not explain stage 1's plateaus.
- **8 busy threads drop the marker to ~1200 ns at once** (t8 windows 0–225 s: 1199–1244 ns), and it recovers to ~830 ns within 10 s of rest. That is the all-core clock, not slow heating.
- Correction (user caught it): the M2 has 4 P + 4 E cores, so 8 busy threads put some on E-cores, possibly the marker's. 830 ns × 3.49/2.42 GHz ≈ 1197 ns, which matches t8 (~1200) and stage 1's 1176 plateau. Working hypothesis (NOT VERIFIED): stage 1 failed because busy apps held the P-cores and the scan thread was moved to an E-core, not because the clock dropped. The 1657 ns level is unexplained. Next: 4 vs 5 threads, with the marker on every thread.
- 2026-11-14: V-04 counters (architect read): at 100K every cell runs at 3.40 GHz effective (cycles/ns) for the whole process. At 1M, 3 of the first 4 processes start at 3.40 and drop to 2.5–3.0 GHz after the first few cells, then stay there; run2 stays at 3.40. New hypothesis (NOT VERIFIED): sustained DRAM streaming (not in-L1 compute, which V-12 t1 showed holds 3.5 GHz for 300 s) heats this fanless SoC enough to lower the P-core clock. If true, the low-clock reps are the workload's own behaviour, not pollution, and `--min-ghz` reports cold-chip numbers. Test after V-06: 1 thread streaming the 1M base for 300 s, effective GHz per 5 s, vs the same in L1.
- 2026-11-14: V-06 per-rep GHz (cycles/ns, `results/V-06/`) refines this. Single-thread **scalar** cells hold 3.40 GHz in every process, at every rung, even right after 4-thread work. Single-thread **NEON** cells that stream DRAM drop to 2.0-2.9 GHz in the same processes (100K d=768: 1.8-2.9; 1M d=128: 2.3-3.1, except run1 at 3.40). 100K d=128 NEON (51 MB, also beyond cache) holds 3.40. So the drop follows what the thread is doing, not just how hot the chip is. Hypotheses (NOT VERIFIED): (a) heat: a warm chip caps only high-power (SIMD + DRAM) work; (b) policy: the power manager lowers the clock for memory-stalled threads. Test: `src/bin/stream.rs` streams a buffer single-threaded for 300 s, switching kernel every 5 s, printing effective GHz and GB/s per window. Runs: neon on 512 MB; scalar on 512 MB; neon on 16 KB (L1); neon,scalar alternating on 512 MB. Under (a) GHz falls over minutes and the alternating scalar windows fall with it; under (b) neon-DRAM is low from the first window and scalar windows stay at 3.40.
