# nanovec working rules

nanovec is a small lab for measuring vector-database trade-offs: indexes, execution models, filtering and storage tiers. The goal is understanding, not a product. The plan is in `PLAN.md`.

## Code
1. **Complexity is earned.** If a simpler solution answers the question, use it. Add an abstraction (trait, generic, module) only once a second real use needs it.
2. **nanoGPT style.** One crate, flat modules, short files, few dependencies. A new dependency needs a one-line justification in its ticket.
3. **Comments and doc comments are at most 2 lines.** Anything longer goes in a `NOTES.md` in the same folder. Don't write comments that restate the code.
4. **No dead code, no speculative options, no unused config.** Delete rather than comment out.
5. Readable beats clever. Optimize only what a ticket measures, and keep the slow, obvious version next to the fast one when comparing them is the point of the experiment.
6. `cargo build --release` has no warnings; `cargo clippy` is clean; tests cover correctness (for example exact top-k equals brute force), not line coverage.

## Evidence
1. Every claim in a ticket or the blog post points to a command we ran and its saved raw output under `results/V-XX/`. Docs, papers and memory may guide the design but are never evidence. Anything untestable here is marked **NOT VERIFIED (reason)**.
2. Timing: `--release`, at least 5 runs, report median + p99 (or min/max). Wrap timed runs in `scripts/bench-lock.sh`. Record the run's QoS (P- or E-cores) when it matters.
   Each timed cell runs for **≥100 ms** and is repeated **≥5 times in the same process** as well as across processes. Report the median and spread. A result that disappears in a different harness is an artifact, not a finding.
   Timed runs require **AC power with Low Power Mode off**, and `scripts/bench.sh` waits for a 1-minute load average below 6 before each run (a coarse filter; the clock marker below is the real gate).
   QoS doesn't guarantee P-cores. Every timed process prints a clock marker (a scalar dependent-FMA loop). Runs whose marker is >10% off the P-core reference are discarded and counted in the ticket, never averaged in. Save `pmset -g batt` and `pmset -g | grep lowpowermode` with the results. Numbers taken otherwise are labelled NOT REPRESENTATIVE.
   The marker gates the process; counters gate each rep. Engines are compared in **cycles per row** (clock-independent). Single-thread ns is "burst": tabulate with `scripts/table.py --min-pshare 0.99 --min-ghz 3.3` (idle P-core 3.50 GHz, `results/V-13`) and count the dropped reps. Never apply `--min-ghz` to cells that spawn threads per query (spawn wait has no cycles), and never quote their summed ghz.
   Sustained high-power work (SIMD + DRAM, or many cores) caps the clock after ~20–40 s (`results/V-12/stream-*`); quote sustained throughput only from an explicit ≥60 s run.
3. **Scale ladder:** 10K → 100K → 1M vectors, SIFT1M before GloVe-100. Move up a rung only once the smaller one is correct and its peak RSS and disk use have been checked against the machine (16 GB RAM, already swapping; disk is limited). Never jump straight to 1M.
4. Recall is always measured against exact ground truth for the same subset.

## Tickets and log
- Every task has a ticket, `tickets/V-XX-short-name.md`, written before any work starts. The format is in `tickets/README.md`.
- `tickets/LOG.md` is the append-only work log: one dated line per meaningful event (started, review verdict, merged, blocked).
- One ticket = one commit, or a short series of commits, with a message beginning `V-XX:`.

## Roles
- **Architect** (the main session, with the user): writes and refines tickets, sets acceptance criteria, makes the final call.
- **Implementer** (staff-level, scrappy): works one ticket at a time, keeps the diff small, runs the experiments, fills in the ticket's Work log and Evidence.
- **Reviewers** (critical; correctness first, then simplicity): review each ticket's diff and results. A ticket closes only when every reviewer returns PASS, or the architect overrides with a written reason in the ticket.
