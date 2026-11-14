# V-13: per-cell P-core share and cycles from rusage counters
Status: todo (priority: before stage 1 resumes) | Milestone: M1 | Depends on: V-12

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
3. Cycles as a clock-independent cost: cycles_per_dist for the scalar marker on P vs E (both should be ≈ 4 cycles × 768 if the fmadd latency is the same on both core types; measure, don't assume).
4. Re-run one V-02 10K process and check it reports p_share ≈ 1.0 when its markers pass.

## Acceptance criteria
- [ ] Unit test: counters are monotonic and p_share is in [0, 1]
- [ ] Raw output for validation 1–4 in `results/V-13/`, with power state
- [ ] Answer: does p_share agree with the marker on every run in validation 1–2; can it replace the marker gate (per rep instead of per process); is cycles_per_row stable across P/E for compute-bound cells and not for streaming ones

## Work log
- 2026-11-14: filed by the architect, at the user's request, as top priority. Code and unit tests can be done on battery; validation needs AC.
