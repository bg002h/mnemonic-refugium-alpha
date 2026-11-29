r3-rp-1: 0C/0I/4M/0N

# Plan fold J3 r3, slice rp-1 (run what you print): §1-§5, Steps 0-4 (1-5774), §8.1-§8.4 (14481-17538)

Reviewer: Opus, medium. Plan `4733f4e4` (read-only). Binary: the kept replay
`/scratch/code/shibboleth/mr-j3-r2fold-replay/target/debug/mr`. Probes: a scratch
worktree of step 11 (`137b7896`), one throw-away test `zz_rp1_probe` appended to
`fj3_los.rs`, run alone by nextest (1/1 passed), worktree removed.
Checks done: 1 (create-input table) and 4 (run what you print), as the brief
assigns `rp-*`.

## Progress
- Done: every printed command and remedy of steps 0-4 and §8.1-§8.4; §3.4 / §4 /
  §5 prose against their blocks; `mr lost-or-stolen --help` against V2 and the
  "New wordings"; §4.2's filter command (S = M, L, V: 15, 1, 38 rows, matching
  each step's *Rows homed here*); the quote-check line at commits fc604a2b,
  83693c7b, 48bead17, 1980ba0c, e2637faa (git archive, stdlib script).
- Not re-run (coordinator machine-checked, per brief): every `sh` block,
  counts, step-ok.

## Create-input table (commands this slice prints or makes the holder run)

| Command / remedy (source) | Flags against the real verb at V (`--help`, V2) | Run by a row? | Measured |
|---|---|---|---|
| `mr lost-or-stolen MR1_CARD … ITEM …` + `--card` (NO_CARD, V1) | positional, `--card <mr1>` (one card per value) | yes, `fj3_refuse_remedies_run` (from the output, shell_words) | exit 0 |
| `--held @0,@2` / `--held none`, items before `--held` (held_value) | `--held <seats>...` num_args 1.. | yes, same row; `fj3_out_at37` (`none`) | exit 0 |
| `--held @<i>,@<j>` / `--held none` (AT33) | same | yes, `fj3_refuse_at33` (`--held @0`) | exit 0 |
| `--root-letters B,C,D` (AT34) | `--root-letters <L,…>` | yes, `fj3_refuse_at34` (`B,D`, hand-filled, not read from a kit note) | exit 0 |
| `ms1@<i>` / `signer@<i>` with `--destroyed` (AT35) | `--destroyed <ITEM>` | yes, spans from output | exit 0 |
| AT86 cold-seat forms, hot-child `hot`, hot_seat_item `hot`, AT79 `signer@<i>`, seat-refusal list | items | yes, `fj3_refuse_remedies_run` | exit 0 |
| AT86 no-seat "… or the hot device as `hot`" | item | no | on N: `hot` meets AT79, exit 1 (plan's own "Found while building" Minor) |
| AT87 "give every card … with `--card`, retired included" | `--card` | yes, `fj3_refuse_at87_every_card` | exit 0 |
| retired_seat "live card … as the card, this one with `--card`" | positional + `--card` | yes, `fj3_retired_seat_warning` (hand-built order, digest pinned) | exit 0, no warning |
| retired_hot, HN positional | same | yes, `fj3_retired_hot_warning` leg 2 | exit 0 |
| retired_hot, AH positional (live HN1) | same | **no** (text only) | probe: `[hn1, ah, hn] hot --held @0` and `[hn1, ah]` exit 0, no warning, verdict on HN1's shape 1, F |
| addendum_alone "give the base card … with `--card`, run again" | `--card` | only for `hot` (and `mk1@2` alone) | probe with `--card <HN>`: `signer@2` → hot_seat_item exit 1; `@J` → AT86 hot-child exit 1; `--destroyed signer@0` exit 0 |
| AT36 "give every card with `--card`" | `--card` | no (n0 leg only shows the line absent at room 0) | probe: N with `--card <A>` (every card) still prints AT36 (room > 0) |
| HELD_NONE_ALONE, NO_ITEM, not_an_item, both_forms | forms only | text only; each form runs elsewhere | — |
| `mr lost-or-stolen --help` (V2, "New wordings") | 7 flags + `--network` | `fj3_flag_*` rows | matches V2 and the help texts exactly |
| §2 item check, Step 0 greps, 1.3 capture, 1.4 TRACE script, gate blocks | — | coordinator replay | not re-run |

§8.2 (member/address/decode/current/export/create rows) prints no new command:
step M changes only `@<i>` numbers, and no command in those verbs' output
carries a seat number (checked: `handout.rs` `RecipeCall`, `current_command`,
`DEADLINE_SPEND` take card, network, epoch, slot, shape only). §8.3 is codec
only.

## Findings

### Critical / Important
None.

### Minor
- M-1 [author]: plan:823 (§5 "Every GREEN step's run") expects the quote check
  `192 rows … (194 pieces: 0 new, 194 allowlisted)` "or the line the step
  gives, when it rewrites quoted rows", and its block pipes through `sed
  's/.*; 192/192/'`. After step 1's E blocks every GREEN step prints 187 / 189
  (measured at 83693c7b, 48bead17, 1980ba0c, e2637faa; §3.4:430 says so too).
  The steps' own blocks drop the `sed` and give 187 / 189, so a literal reader
  meets two expectations. Fails closed (stop and ask), no command fails.
  Fix: "the quote check's `187 rows … (189 pieces: 0 new, 189 allowlisted)`"
  and drop the `| sed …` from §5's template block.
- M-2 [r1-fold]: `fj3_retired_hot_warning` (R302, plan:17462-17483) pins the
  addendum-positional `hot` warning's text but never runs its remedy (HN1
  positional, AH with `--card`). Probe: it runs, exit 0, no warning. Text-only
  pin of a printed remedy; it works today.
- M-3 [author]: `fj3_addendum_needs_base` (R302, plan:17360-17432) runs the
  addendum refusal's remedy only for `hot`. For `signer@2` and `@<x0>` the
  re-run with `--card <HN>` meets a second refusal (hot_seat_item,
  AT86 hot-child; each exit 1, each naming `hot`, which then exits 0). Fails
  closed. Conditions: an addendum given alone, and the hot seat named by a seat
  ITEM or the child's letter (itself refused). The order is the frozen spec's
  (J3-OPEN Q6, V-D5), so this is a text-only pin, not a re-decision.
- M-4 [author]: `fj3_out_at36` (R301, plan:16845) does not run AT36's remedy.
  Following it (N with `--card <A>`, every card of the set) still prints AT36,
  because the line keys on room > 0, not on missing cards. Spec wording
  ("may have addenda"), so no wrong result; listed as a pin that does not run.

## Outside the slice (Critical only)
None found.

## Design concern (ungraded)
- AT36 cannot be cleared by doing what it says while the set has room for
  more addenda. A holder who has given every card sees it on every run.
  For the spec's wording review.
