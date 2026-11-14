# V-13: per-cell P-core share and cycles from rusage counters
Status: in-progress (priority: before stage 1 resumes) | Milestone: M1 | Depends on: V-12

## Question
Can every timed cell report exactly how much of it ran on performance cores, and how many CPU cycles it took, so that core placement is measured instead of inferred from the clock marker? The laptop is shared with other work, and that sets the clock speed and core placement for each run.

## Refined
- `bench.rs`: read `proc_pid_rusage(getpid(), RUSAGE_INFO_V6)` before and after each timed rep (raw FFI like `pthread_set_qos_class_self_np`; no new dependency). Per rep, the deltas of `ri_cycles`, `ri_pcycles`, `ri_instructions`, `ri_pinstructions`, `ri_user_time`, `ri_user_ptime`.
- `reps`/`run_config`/`kernel_cell` print two extra lists per cell: `p_share=` (pcycles/cycles) and `cycles_per_row=` (or `cycles_per_dist=`). Process-wide counters, so for multi-threaded cells p_share is the P-core share of all workers' cycles. Say so in `bench.rs` NOTES, not in code comments.
- `table.py`: aggregates the new lists like any other; add a `--min-pshare X` option that drops single reps below X and counts them. The marker gate stays until the validation below says whether p_share can replace it.
- `clock.rs`: print the marker and p_share for **every** busy thread (per-thread values need per-thread time, so here use the marker per thread and process p_share per sample).

## Validation (the experiment; on AC, through bench.sh)
1. Calibration: 1 thread idle machine (expect p_share ≈ 1.0, marker ≈ 830 ns), and the same under `taskpolicy -c background` (expect p_share ≈ 0, marker ≈ 1200 ns). If the counters don't separate these two, stop: the fields don't mean what the header says.
2. 4 vs 5 busy threads (`clock 4 60 30`, `clock 5 60 30`): the V-12 placement hypothesis predicts 4 stay near 830 ns with p_share ≈ 1, and 5 show one thread at ≈1200 ns with p_share ≈ 0.8.
3. Cycles as a clock-independent cost: single-threaded `kernels` `cycles_per_dist` (scalar at d = 768, plus the other kernels) under the default QoS vs `taskpolicy -c background`. If the fmadd latency is the same on both core types, both should be ≈ 4 cycles × 768; measure, don't assume. (`clock` no longer prints cycles; process cycles per one thread's distances is wrong for T > 1.)
4. Re-run one V-02 10K process and check it reports p_share ≈ 1.0 when its markers pass.

## Acceptance criteria
- [x] Unit test: counters are monotonic and p_share is in [0, 1]
- [ ] Raw output for validation 1–4 in `results/V-13/`, with power state
- [ ] Answer: does p_share agree with the marker on every run in validation 1–2; can it replace the marker gate (per rep instead of per process); is cycles_per_row stable across P/E for compute-bound cells and not for streaming ones

## Work log
- 2026-11-14: filed by the architect, at the user's request, as top priority. Code and unit tests can be done on battery; validation needs AC.
- 2026-11-14 (code; on battery, so no validation timing):
  - **FFI.** `src/bench.rs`: `RusageInfoV6`, a field-for-field copy of `rusage_info_v6` from the SDK's `sys/resource.h` (source and size check in `src/NOTES.md`), read by `Counters::now()` through `proc_pid_rusage(getpid(), 6)`. `Counters` holds cycles, pcycles, instructions, pinstructions, user_time and user_ptime, with `since()` and `p_share()`.
  - **Per-cell lists.** `reps()` now records counter deltas per rep. `run_config` appends `p_share=` and `cycles_per_row=`; the V-01 `kernels` lines append `p_share=` and `cycles_per_dist=`. The marker line is unchanged, so the gate parser still works.
  - **`table.py --min-pshare X`** drops single reps whose p_share < X from every list on that line and prints `reps= dropped_below_min_pshare=`. The marker gate is unchanged.
  - **`clock.rs`.** Every busy thread prints its own `thread=i` marker sample, with the process-wide `p_share` of that sample. (`cycles_per_dist` was removed after review.)
  - **Tests.** `counters_are_monotonic_and_p_share_is_a_fraction`. 15/15 tests pass; build and clippy are clean.
  - **Untimed smoke test, NOT REPRESENTATIVE (battery, 88%, Low Power Mode off; output only here, not in results/).** Each run printed 4 samples × 5 reps; per-rep ranges below are over all 20 reps.
    - `target/release/clock 1 3 0`: `ns` 809–874, `p_share` 0.978–1.000 (median 1.000), `cycles_per_dist` 2824–2860.
    - `taskpolicy -c background target/release/clock 1 3 0`: `ns` 2027–3406, `p_share` 0.000 in all 20 reps, `cycles_per_dist` 3067–3155.
    - So the counters separate the two cases cleanly, which is a first hint for validation 1. They also hint, for validation 3, that the dependent-fmadd marker takes ~2.8k cycles on P vs ~3.1k on E per 768-d distance. That is not yet measured on AC.

## Review
- **Correctness: PASS, with 2 low findings.**
  - (a) `clock`'s `cycles_per_dist` divided process-wide cycles by one thread's distances, which is wrong for T > 1. It was removed from `clock`, and validation 3 now uses the single-threaded `kernels` `cycles_per_dist` under default vs `taskpolicy -c background`.
  - (b) `table.py --min-pshare` silently passed through lines without `p_share`. It now exits nonzero, naming the file.
- **Simplicity: FAIL, 1 required fix**, plus cleanups.
  - Required: cut `Counters` to `cycles` and `pcycles`; done, along with the matching NOTES and test entries.
  - Dropped the unused `Default` / `PartialEq` derives.
  - Renamed `counter_fields(cs, work_per_rep, per)`.
  - `table.py` uses `keep = None` and filters only when it is set.
- **Architect:** apply all of the above as one commit, "V-13: review fixes", with build, clippy (all targets) and tests clean, and no timing (on battery).
