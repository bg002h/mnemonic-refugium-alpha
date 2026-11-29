architect claude-opus-5-5: 17 answered; 0 prior rulings changed

# Architect: W1 build readings 1-17 (Claude Opus 5.5, claude-opus-5-5), 2026-11-18

Inputs: mr `build/w1-sitting` at f54606c97 (clone `/scratch/cache/arch-w1-clone`, target `/scratch/cache/arch-w1-target`),
`design/agent-reports/build-w1-sitting.md` L19-76, spec `design/SPEC_mr_sitting.md`, plan `design/PLAN_w1_sitting.md`.
Patch: `/scratch/cache/arch-w1-readings.patch` (spec, plan, coverage TSV only). E-SIT-6 … E-SIT-16 are new; E-SIT-1..5 stand.
No Brian ruling and no earlier architect ruling is changed. Nothing here is Brian's alone.

RED rows (scratch tests in the clone, commit `scratch: architect RED rows`, then a scratch fix, `scratch: architect fixes`;
diff `/scratch/cache/arch-w1-scratch-fix.diff`). On f54606c97 (`/scratch/cache/arch-w1-red.txt`):
`4 tests run: 0 passed, 4 failed` -- `ms_net_eof_at_warning_stops` (start screen printed after the EOF), `ms_start_closing_flags_first`
(left `…there already exists: give a new --closing-out path`, right ST-START-09), `ms_sit_start_screen_hotq` (left 101, right 1),
`ms_start_unreadable_inputs` (left `…: cannot be read (Is a directory (os error 21))`, right `…: cannot read the file: Is a directory (os error 21)`).
With the scratch fix, whole `-p mr-sitting` (`/scratch/cache/arch-w1-green.txt`): `25 tests run: 25 passed, 0 skipped` (21 old + 4 new).

## Answers

**17 (QUESTION 1). RULED, E-SIT-6.** Spec text (§15 ST-START-06, appended to its parenthesis): "for a `hot ?` plan, whose
parent's letter is read later, the phone wallet seed as `Phone wallet seed (<person>), from brought seed (<person'>, <role'>)`
with the `hot-parent` line's name and role". Every later ST-NAME-05 (the phone wallet screen, §8.5) keeps `from seed <L>`
with the letter read at §8.1 step 2, which always precedes step 5. Why: the letter is the top 4 bits of words not yet typed
(§8.2 L486); the parent's start-screen name is already ST-NAME-03 (ST-START-06 "a brought key as ST-NAME-03"), so the line
reuses it and no new id is needed. Code: `sit.rs` `start_names`, the `HotParent::Brought { person, role }` arm pushes
`format!("Phone wallet seed ({}), from brought seed ({person}, {role})", h.holder)`. Plan row `ms_sit_start_screen_hotq`
(S10, start.rs): plan-hotq.txt, stdin empty, stderr exactly
`plan 0000003a on signet: this sitting makes or reads, in this order:` / `Brought seed (dave, heir)` /
`Phone wallet seed (dave), from brought seed (dave, heir)` / ST-UI-01 / ST-END-03, exit 1. RED shown (exit 101), GREEN shown.

1. **CONFIRM, E-SIT-7** (fixes the grammar mr-gui writes to). §4.2: `hot-taken <L,…|none>  (letters A-P, comma-separated,
   strictly ascending, no repeats; E-SIT-7)`; ST-FILE-09 rule as built (`plan.rs` L130). No code change.
2. **CONFIRM, E-SIT-8.** §4.1 gains: a bare `<key>` whose grammar line takes a value is ST-FILE-09 with `<key> <value>` the
   line as given (`arg: arg is one word`). Checked on the binary: a bare `person` in plan-c gives
   `mr-sitting: plan bare.txt line 6: person: person is a name of 1 to 64 bytes …`. No code change.
3. **CONFIRM, E-SIT-9.** §6 `ms1`: refused unless it starts `ms1` and holds only ASCII lower-case letters and digits;
   ST-FILE-09 prints `ms1: <rule>` without the value (`payload.rs` L147). No code change.
4. **CONFIRM, E-SIT-10.** §7 gains: I8 and I9 hold one block; a second is ST-FILE-07 at its first line, as I3. No code change.
5. **CONFIRM** (test-only code choice; `fi2_scan.rs` would trip on plain §9.6 strings). No text, no change.
6. **CONFIRM.** §3.1's synopsis already shows `--network <net>` unbracketed for `root` and `child` (optional flags are
   bracketed: `[--check]`); a default of `main` would make mainnet keys on a forgotten flag. `mr_cli::root`/`child` do not read
   `NETWORK_GIVEN` (only `repair.rs` L53, `member.rs` L110), so parity is unaffected. No change.
7. **CONFIRM, E-SIT-11** (fixes printed text). §3.1 gains: a usage error prints clap's rendered error on stderr, exit 2
   (`error: <message>`, empty line, `Usage: mr-sitting <subcommand> …`, empty line, `For more information, try '--help'.`).
   Why not `mr`'s E47 builder: `mr_cli::common::clap_message` (common.rs L518-752) calls `verb_usage`, which reads `mr`'s
   `Cli` and would print `mr`'s usage line for `mr-sitting` (wrong program and flags: a printed command that fails). Seen:
   `mr-sitting root --network signet --letters B --from bogus` prints `error: invalid value 'bogus' for '--from <FROM>'`, so the
   typed value is echoed: secret handling, never gating; FOLLOWUP for the coordinator to file (below). No code change.
8. **REPLACE in part, E-SIT-12.** `root`/`child`: CONFIRM (EOF at ST-UI-01 goes on; at ST-NET-04/05 it is ST-NET-06, exit 1).
   `sit`: the S7 code shares `net::fire`/`logger_check`, so EOF at the start's ST-UI-01 (after ST-NET-01 or ST-LOG-01) goes on,
   prints the start screen and only then stops; §3.7 L203 says "End of input at any prompt is the stop of §3.5". Rule, §3.7 gains:
   in `sit` that ST-UI-01 is the stop too (ST-END-03, exit 1, no start screen); ST-NET-04/05 EOF is a refusal (ST-NET-06,
   exit 1; at a re-test with the wipe and ST-END-03); `verify`, `root`, `child` go on at ST-UI-01. Code: `sit_after_lock` must
   learn of an EOF inside `start::host_checks` (scratch: a wrapping `Ui` that records a `None` answer; `start::Stop::{Refused,
   EndOfInput}`) and return ST-END-03, exit 1. Row `ms_net_eof_at_warning_stops` (S10, net.rs, host netdevs): stderr exactly
   ST-NET-01, ST-UI-01, ST-END-03; exit 1. RED shown, GREEN shown. `verify`'s EOF at ST-V-01 is S23's and not ruled here.
9. **CONFIRM, E-SIT-13.** ST-D-16 `<n>` = 1-based place among the non-whitespace characters, as `mr root`
   (`crates/mr-codec/src/root.rs` L84-85, L96-97: `position(…) + 1` over the whitespace-free input); dice-hand's fill is
   `a digit 1 to 6`. No code change.
10. **CONFIRM, E-SIT-14.** Order ST-D-16, then ST-D-07/ST-D-08, then all-one-digit; no rolls = ST-D-07 with 0 and 0
   (`dice: 0 rolls make 0 of the 237 bits needed: type them again with more rolls`, exit 1). A roll's bits are known only once
   its character is valid, so the character check must come first (unlike `mr root`'s count-first coins order, root.rs L81-85).
11. **CONFIRM.** §3.4 L135-137 already says `/proc/modules` absent counts as none loaded and an unreadable `modules.dep` fails
   (b); not reading `modules.dep` when nothing can be loaded is that rule (`net.rs` L46-60). No change.
12. **CONFIRM** (harmless; removal stays at S23).
13. **REPLACE, E-SIT-15.** New ids (§15): ST-FILE-11 `mr-sitting: <file> <path>: cannot read the file: <os error>`
   (`<file>` `plan`, `hand-back`; exit 2), the wording of `create`'s ST-RR-01 for the same hand-back; ST-CI-01's reason for an
   unreadable I8 is ST-FILE-11's (`cannot read the file: <os error>`). Also the S7 lock text `mr-sitting: the session lock: <e>`
   (sit.rs L103, not in the build report) was invented: ST-START-11 `mr-sitting: the session lock <path> cannot be taken:
   <os error>`, exit 2; §3.2's exit-2 list gains ST-START-11. Code: `read_plan` (sit.rs L28-32), `verify`'s hand-back read
   (sit.rs L203-210), the `LockError::Io` arm (sit.rs L102-104). Row `ms_start_unreadable_inputs` (S10, start.rs): plan a
   folder; verify's hand-back a folder; `refugium-sitting.lock` a folder (the wrapper's user namespace overrides file modes,
   so a mode cannot make it fail). RED shown, GREEN shown.
14. **REPLACE, E-SIT-16.** Order: lock, plan, ST-START-08/09, ST-START-03, -04, -07, network test, logger, mode, start screen.
   Why: 08/09 depend on the plan and the flags only; with no `hot` block, both flags and an existing `--closing-out`, the S7 order
   prints ST-START-07, the holder renames, then gets ST-START-09 (two fixes; 09 first is one). Code: move the `match
   (p.hot.is_some(), a.closing_in.is_some())` block (sit.rs L146-162) to just after `read_plan`. Row
   `ms_start_closing_flags_first` (S10). Also the plan's mutant for `ms_start_file_refusals` ("the hand-back existence test run
   after the plan is read") contradicts §3.3 item 4 ("I1 … `sit` then refuses"); it now reads "after the start screen",
   which the row kills (it expects exit 2 before any prompt).
15. **CONFIRM.** ST-START-06's "one ST-NAME line per root, key and phone wallet seed in §8.1 order" lists each key once;
   §8.1 step 2 is brought keys first, then roots (3), then keys in plan order (4). No change.
16. **CONFIRM.** §3.7 L203 already says so; TRACE `ms_sit_start_screen_names` expects ST-END-03, exit 1. No change.

## What the patch changes

Spec: §3.1 (E-SIT-11), §3.2 exit-2 list (ST-START-11), §3.3 item 4 (E-SIT-15/16), §3.5 Lock (ST-START-11), §3.7 (E-SIT-12),
§4.1 (E-SIT-8), §4.2 `hot-taken` (E-SIT-7), §6 `ms1` (E-SIT-9), §7.2 (E-SIT-10), §13.1 (E-SIT-13/14), §15 ST-START-06,
ST-START-11, ST-FILE-11, ST-D-16, ST-CI-01, §20 E-SIT-6 … E-SIT-16. Plan: 4 rows at S10 (table and definitions), the
`ms_start_file_refusals` mutant, FILTER `start::ms_` 9 -> 12 and `net::ms_` 5 -> 6. TSV: the step-4 quote re-cut, 8 new rows.
The builder folds the code at S10/S11 (rows RED at S10, GREEN at S11) and writes the TRACE rows for the four plan rows.

## Gates (run in the clone)
- `git apply --check /scratch/cache/arch-w1-readings.patch` on a fresh checkout of f54606c97: OK (it also applies to the
  builder's current head 014376cea, S10 RED, so the four rows join S10 as an addendum before S11 GREEN).
- `bash scripts/plan-w1-sitting-gate.sh`: f54606c97 `RESULT: FAIL (8 misses; 867 coverage rows; 112 spec rows; 141 plan rows;
  17 filters; mode plan)`; patched `RESULT: FAIL (8 misses; 874 coverage rows; 112 spec rows; 145 plan rows; 17 filters; mode plan)`.
  The sorted MISS lists are identical (`diff` empty): the 5 FILTER now-counts past S2 and OWNED w1-bi-01/-03/-10 resolved.
  No new miss. `bash scripts/spec-gate-mr-sitting.sh`: `RESULT: PASS (0 misses)` (new ids defined once, no undefined id).
- Not covered: the gate does not check that the spec's new sentences have TSV rows (6 confirm-only errata have none, below).

## FYI Brian (holder-visible wording ruled tonight)
- Start screen, `hot ?` plan: `Phone wallet seed (dave), from brought seed (dave, heir)` (E-SIT-6).
- `mr-sitting: plan <path>: cannot read the file: <os error>` / `hand-back` (ST-FILE-11); `mr-sitting: the session lock <path>
  cannot be taken: <os error>` (ST-START-11).
- `mr-sitting`'s usage errors are clap's own text (E-SIT-11); the closing-flag refusals now come before the path refusals (E-SIT-16);
  end of input at the start's "press Enter to go on" stops `sit` at once (E-SIT-12).

## For the coordinator to file (FOLLOWUPS; not in the patch)
- Secret handling (never gates): `mr-sitting`'s clap errors echo the typed value, unlike `mr`'s E47 allowlist. Repro:
  `mr-sitting root --network signet --letters B --from bogus` -> `error: invalid value 'bogus' for '--from <FROM>'`. Fix later
  by giving `clap_message` the program's `Command` (its `verb_usage` reads `mr`'s `Cli`).
- Minor: E-SIT-7, -8, -9, -10, -13, -14 confirm built behaviour that no row pins (no REG row tests the `hot-taken` order, a bare
  `arg`, a second I8 block, or dice-hand's empty input); the whole-diff review should check them or a later phase adds REG rows.
- Observed, not asked: ST-NET-01's `<names>` are joined with `, ` (`enp10s0, enp111s0, …`); "comma-separated" covers it. CONFIRM.

## Essential files
- design/SPEC_mr_sitting.md L80-122 (§3.1-§3.3), L159-170 (§3.5), L197-205 (§3.7), L240-248 (§4.2 hot block), L1056-1070 (§15 NAME/START), L1641-1666 (§20)
- design/PLAN_w1_sitting.md L106-115 (S6-S11 steps), L237-272 (rows S6-S10), L424-440 (row definitions end), L699-723 (FILTERs)
- crates/mr-sitting/src/sit.rs L26-72, L90-200; crates/mr-sitting/src/start.rs L1-40; crates/mr-sitting/src/net.rs L150-210
- /scratch/cache/arch-w1-scratch-fix.diff (the scratch GREEN change)

Counts: 17 answered (12 CONFIRM, 1 CONFIRM in part plus REPLACE in part [8], 2 REPLACE [13, 14], 1 ruled new [17]; 15, 16 no text); 11 errata (E-SIT-6 … E-SIT-16); 4 plan rows; 0 Critical, 0 Important; 0 prior rulings changed.
