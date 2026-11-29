**⚠ 2 Important (I-1, I-2): rows that pass under a real fault; code correct in every probe.**
# Review: W1b memlock, mr PR #194 (head ae1f49951, base 2d461b5e)
Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), medium. First review (no prior fix round).

## Probes run (notes)
- Check 1: ran `sit` plan-k at 8 MiB, read /proc/pid/smaps: every rw-p VMA has Locked == Rss (heap, stack, .data/.bss, anon, libc rw). VmLck 1472 kB. No mapping class skipped.
- Check 2 line mode: sweep of ms_w1b_valve_unlocks limit 1.55M-4.5M: valve fires once, ST-HARD-01 once, before the next text ("its letter is K ..."), exit 0. Start-lock failure (<=1.5M): one print, valve never fires (mlockall FUTURE is skipped on error), so no double print observed.
- Check 2 TUI: ran ms_tui_session_end (pty) under W1B_MEMLOCK=3000000: one warning line in the screen body ("check seed C's plate" screen), between the screen text and the next prompt; at 8 MiB none. Works; see M-A for the cases that lose it.
- `root` sweep 1.3M-3.2M: no limit where the valve fires there (lock fails at start <=1.42M, else no valve).
- Check 3: `install_signals_with` (wipe.rs:~476-514): 64 KiB `SIGNALS_STACK`; handlers and `PIPE_W` only after `spawn` is Ok; on Err the write end is closed and the read end drops with the closure; defaults stay. Matches the ruling.
- Check 4: `WORKER_STACK = 1 << 20` in mr-sitting main.rs only; `par::STACK_BYTES` (64 MiB) unchanged; mr-codec diff is two doc lines; the other `STACK_BYTES` users in mr-cli are `mr`'s main and `#[cfg(test)]` helpers.
- Check 6: spec §2.1 and §3.3 step 4, the TRACE flips and four new rows match the architect's texts 1, 2, 6; ST-HARD-01 text unchanged; the walk.rs and rootchild.rs flips are the two the ruling names. No holder-visible text changed beyond the valve's reuse.
- Plants (mine, real code, each reverted): see I-1, I-2 and "Plant table".

## Plant table (each run as `cargo nextest run --locked -p mr-sitting -E 'test(...)'`)
| row | my plant | result |
|---|---|---|
| R1 ms_w1b_lock_holds_8m, R1b ms_w1b_sit_locked_at_start, ms_start_hardening_real | hardening.rs: lock only the `[heap]` line (add `|| !l.contains("[heap]")` to the skip test) | ALL PASS (fault undetected) -> I-1 |
| R1/R1b/R2 | main.rs: delete `mallopt(M_ARENA_MAX,1)` | R2 FAILS (`ms_w1b_valve_unlocks`, closing.rs:575 assertion); R1, R1b pass |
| R2 | valve.rs: retry without `munlockall` | FAIL `memory allocation of 33808 bytes failed` |
| R2 | valve.rs: `take_report` always None | FAIL closing.rs:575 `left == right` (count 0) |
| R2 | net.rs LineUi::say: delete the take_report block | FAIL closing.rs:575 |
| R2 | net.rs LineUi::say: print the report AFTER the text | PASS (fault undetected) -> I-2 |
| TUI | tui.rs Tui::say: delete the take_report block; run `/tui|w1b|closing/` | 26/26 PASS (no row covers the TUI path) -> I-2 |
| R3 | wipe.rs: `spawn(watcher).is_err() && false` (handlers even after failed spawn) | FAIL wipe.rs:715 `signal 2` |
| R3 | wipe.rs: handler loop emptied | FAIL wipe.rs:725 `assert_ne` `signal 2` |

## Findings

### I-1 Important: no row can fail if the lock skips a mapping class (tests: R1, R1b, flips)
Where: `crates/mr-sitting/tests/rootchild.rs:312-365` (R1, R1b), `crates/mr-sitting/src/hardening.rs:96-120`.
The ruling's core claim is "every private writable mapping locked" (check 1). R1 and the two flips only assert "no ST-HARD-01"; R1b only asserts `VmLck > 0`. Plant: lock_writable skips every line but `[heap]`: R1, R1b, ms_start_hardening_real all PASS, while stack, .data/.bss and anon rw-p mappings are unlocked (seeds on the worker stack can swap). Also passes if the loop were replaced by one `mlock2` of the heap. The code today is correct (my smaps probe: every rw-p VMA has Locked == Rss), so this is a test that cannot fail, not a code defect.
Fix text: in `ms_w1b_sit_locked_at_start`, before the `is_hard_01` assert, read `/proc/<pid>/smaps` and assert every VMA whose perms start `rw` and end `p` has `lo` in its `VmFlags:` line (code in `/scratch/cache/rv-w1b-rows.patch`, hunk `rootchild.rs`; paste as `RV-3`). RED run: with the heap-only plant it FAILS listing `unlocked rw-p mappings:` (the binary's .data page, an anon 1 MiB stack, libc's .data); GREEN on head (5 w1b rows pass).

### I-2 Important: R2 does not pin "before the next text", and the TUI path of the valve has no test
Where: `crates/mr-sitting/tests/closing.rs:553-576`; `crates/mr-sitting/src/tui.rs:309-311`.
The ruling (valve :100-104, base §3.7) requires ST-HARD-01 once, before the next text, in line mode AND the TUI. R2 counts lines starting with the warning only. Plant 1: `LineUi::say` writes the text first and the report after: R2 PASSES. Plant 2: delete the take_report block from `Tui::say`: all 26 tui/w1b/closing rows PASS. The TUI behaviour is correct today (I ran `ms_tui_session_end` under 3 MiB: one warning row, inside the "check seed C's plate" screen, none at 8 MiB), so the builder's flag is a missing case, not a live fault.
Fix text (both in `/scratch/cache/rv-w1b-rows.patch`):
1. closing.rs after the `lock.len()` assert: `let ls: Vec<&str> = r.err.lines().collect(); let at = ls.iter().position(|l| l.starts_with("warning: could not lock")).unwrap(); assert!(ls[at + 1].starts_with("its letter is K (read from its words)"), "{r:?}");`. RED (order plant): FAIL closing.rs; GREEN on head.
2. tests/tui.rs new row `ms_w1b_valve_tui_once` (sets `W1B_MEMLOCK=3000000`, drives `start_c` to the ST-PL-04 screen as `ms_tui_session_end` does, asserts exactly one row contains `warning: could not lock its memory in RAM (`). RED (TUI plant): FAIL `left == right` showing the screen with no warning; GREEN on head. Add a TRACE row for it (and for the order assert) with the new rows.
Both pin the 3 MiB limit's allocation order (brittle to future allocation changes: re-pin then).

### M-A Minor: the valve report is lost when no later `say` follows it
Where: `tui.rs:371` (`Tui::say_final` pushes to `finals` without `take_report`); `main.rs:240-246` (`root`/`child` use no `Ui::say` after `host_checks`).
Reproduction: a valve fire after the TUI's last `say` (e.g. during the wipe on the Ctrl-C stop path, whose text goes through `say_final`), or in `root`/`child` (no `say` after step 6), prints nothing; the holder is told the memory is unlocked never. Not reachable in my sweeps (`root` 1.30-3.2 MiB: the valve never fires; sit: fires mid-session), so it needs the lock limit hit after the last text plus a late large allocation: two unusual conditions, fails toward unlocked-but-silent only for secret handling (ruling 2026-08-27). Fix: call `take_report` in `Tui::say_final` (push to `finals` first) and in `mr_cli::finish`'s caller for `root`/`child`, or note it as accepted.

### M-B Minor: valve race between two allocating threads
Where: `valve.rs:23-33`. Thread 1 wins the compare_exchange and has not yet called `munlockall`; thread 2's failing allocation sees UNLOCKED != 0 and returns null (abort). Needs the limit hit by two threads at once (par sweep workers). Fix: in the losing branch, if UNLOCKED != 0, retry `f()` once more (the unlock is idempotent: call `munlockall()` again then `f()`).

### M-C Minor: valve fires on a genuine OOM with the memory never locked
Where: `valve.rs:19-31`. If the start lock failed (ST-HARD-01 printed at start) and later a real allocation failure occurs, `take_report` prints a second ST-HARD-01 (spec: "once"). Needs lock failure plus real OOM. Fix: record "locked" (a static set by `lock_writable` on success) and fire the valve only while it is set.

### N-A Nit: the SPEC §3.3 step-4 sentence puts the valve text on a line that also keeps "(RS Q5 ...)" in the middle; reads as if the valve belongs to RS Q5. Move the valve sentence before the parenthesis.

## Grading note
Likelihood test: I-1 and I-2 are test-can-pass-under-fault findings in rows the brief names (check 5), so Important; the code behaved correctly in every probe. No Critical.

Fix commits of a previous round: none (first review of this head).

Author: Claude Sonnet 5.5 (claude-sonnet-5-5).

0 / 2 / 3 / 1
