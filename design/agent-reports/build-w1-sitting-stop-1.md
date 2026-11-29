# STOP-B1: W1 build, before S1 (codec RED): three undecided points in I1/I3

Builder: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `build/w1-sitting` at 53f09a75c (plan head; no build commit yet).
Stopped at S1, before any test or skeleton was written, because S1's rows and S2's GREEN cannot be written without
choosing a holder-visible value the spec and plan leave open. Nothing is built; S0 is the only step run (result below).

## Questions (each with the builder's recommendation; none is applied)

### Q1. Which line each ST-PLAN refusal names (spec §4.3 heading: "`line` = the line named")
ST-FILE rows fix their line (the bad line; ST-FILE-06 the block's first line; ST-PLAN-W1 the `key A` block's first line,
plan §1 `key_a_line`). For the ST-PLAN texts nothing says which line of the plan the number is, and the spec §18.2 rows
(`ms_plan_coin_mismatch`, `ms_plan_mask_rules`, `ms_plan_unique_letters_seats_roles`, `ms_plan_hot_*`,
`ms_plan_root_numbering`, `ms_plan_grown_letter_a` ...) name the text only. The number is printed to the holder
(`mr-sitting: plan <path> line <n>: ...`), so it is a product value. Recommended table (the line the text is about):

| id | recommended line |
|---|---|
| ST-PLAN-10 | the offending `seat`, `hot-seat` or `hot-path` line |
| ST-PLAN-11 | the root's `letters` line |
| ST-PLAN-12 | the key's `make grown root <r>` line |
| ST-PLAN-13 | the root's `letters` line |
| ST-PLAN-14 | the key's `make grown root <r>` line |
| ST-PLAN-15 | the first line of the second `key <L>` block (the later one) |
| ST-PLAN-16 | the later `seat` or `hot-seat` line |
| ST-PLAN-17 | the key's `make` line |
| ST-PLAN-18 | the key's `make` line |
| ST-PLAN-19 | the first line of the later `key` block |
| ST-PLAN-20 | the `hot-holder` line |
| ST-PLAN-21 | the `hot <L> <n>` line |
| ST-PLAN-22 | the `hot-parent` line |
| ST-PLAN-23 | the first `hot-path` line out of place (a line count other than 4 or 5: the `hot` block's first line) |
| ST-PLAN-24 | the fifth `hot-path` line |
| ST-PLAN-26 | the out-of-order `root` line |
| ST-PLAN-27 | the key's `make grown root <n>` line |

### Q2. Order of the plan checks and which checks run with the grammar
(a) ST-PLAN-10, -17, -18, -23, -24 are stated in §4.2 (grammar), the rest in §4.3 "after the grammar". Are they raised in
file order together with ST-FILE errors (as each block is read), or after the whole grammar has passed?
Recommended: all ST-FILE errors for the whole file first (file order), then every ST-PLAN check in this order: 10, 17, 18
(file order), 23, 24, then §4.3 items 1 (26, 14), 2 (12, 11, 13, 27), 3 (15, 16, 19), 5 (21, 22, 20); the first one found
is the one reported.
(b) A `hot-path` line whose coin differs from the network (`m/86h/0h/0h` on signet): ST-PLAN-10 or ST-PLAN-23? The plan's
mutant for `ms_plan_coin_mismatch` ("applied to the hot-path lines only") suggests ST-PLAN-10 covers hot-paths too.
Recommended: ST-PLAN-10 for any `seat`, `hot-seat` or `hot-path` path with the wrong coin, checked before ST-PLAN-23.

### Q3. `payload::write` refusing a bad title (plan rows `ms_payload_titles_fit`, `ms_payload_roundtrip`)
Spec §2.2 gives `write(&T) -> Vec<u8>`; the plan's rows say a 19-byte or lower-case title is "refused by `payload::write`".
A `Vec<u8>` cannot refuse. Options: (a) `payload::write(&Payload) -> Result<Vec<u8>, FileError>` for I3 only (the other
three writers stay `Vec<u8>`), refusal = ST-FILE-09 at the title's line (line 5 of a one-block file) with the rule
"title is at most 18 characters, upper case"; (b) a panic. Recommended (a), the Err value's line the `title` line
(1-based, in the file the writer would have made).

## S0 result
See the end of this file (appended when the gate run ended).

S0 (no commit): `bash scripts/plan-w1-sitting-gate.sh` on 53f09a75c: `RESULT: PASS (0 misses; 859 coverage rows; 112 spec
rows; 141 plan rows; 17 filters; mode plan)`, `GATE PASS`. Tools: `unshare -rnm true` exit 0; `prlimit --memlock=8388608
true` exit 0; `script` and `python3` present; host devices besides `lo`: enp10s0, enp111s0, tailscale0, virbr0, vnet0,
vnet1, wlan0; the script-ancestor check prints `no script ancestor`; cargo 1.85.0. Baseline listed count not recorded
(no build ran past S0; the plan's gate counted 4761 at plan time). Not a STOP, applied as the reading when S1 resumes:
the `plan-id`s of the fixtures `plan-k` 0000001a, `plan-kb` 0000001b, `plan-root` 0000002a, `plan-root-e` 0000002b,
`plan-hotq` 0000003a, `plan-none2` 0000004a (FOLLOWUPS `w1-plan-r1-m12`; a coordinator ruling replaces them freely).

## Resume
Answer Q1-Q3 (a table edit of the three recommendations suffices); a fresh agent resumes at S1 on this branch.
