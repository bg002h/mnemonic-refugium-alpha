r1-s1-3: 0C/1I/4M/5N

# J1 build plan review r1, slice s1-3 (Steps 1, 2, 3; §8.1 L; §8.2 D)

Reviewer: Opus (high), independent. Plan `design/PLAN_build_fold-j1.md` at
`9b9763c3`, lines 1182-3300 and 8847-11694. Read-only here; probes ran in a
throwaway worktree `/scratch/code/shibboleth/scratch-j1-r1-s1-3` (detached at
`9b9763c3`, removed at the end).

## What I ran (run what you print)

Every command of steps 1, 2 and 3 was run as printed, in order, on
`9b9763c3`, toolchain 1.85.0 (`clippy 0.1.85 (4d91de4e48 2025-02-17)`):

| Step | Command | Plan's expected | Measured |
|---|---|---|---|
| 1.1 | touch/mkdir, `plan-edits --step L` | applied 1 edit of step L to 1 file | same |
| 1.2 | the Header-literal script | the 17-path list, `total 20` | identical list, `total 20` |
| 1.3 | `--step D`, `R`, `E`, `U`; identity script | 31 / 43 / 8 / 1 (1 file); "wrote … (6 cards)" | same |
| 1.5 | `FJ1_CAPTURE=1 … fj1_capture_base` | exit 0; cards.json ~3.4 kB, runs.json ~675 kB, 77 runs | exit 0; 3373 B, 674594 B, 77 runs, 12 card keys |
| 1.6 | TRACE count script, `grep -c` | 3054 → 3247; `193` | same; FJ1 type column D 11, P 65, W 5, O 73, F 12, V 2, A 25 = the script's deltas |
| 1.7 | quote check, `identity --check`, nextest | 0 new / 0 stale; matches; `3766 run: 3733 passed, 33 failed`; four non-J1 failures; only `fj1_first_card_bytes_unchanged` passes | same, line for line |
| 2 | `--step W`, `mr vectors`, nextest, step-ok script | 31 edits; only the successor vector changes; `step-ok` | same (`3766 run: 3753 passed, 13 failed`), `step-ok` |
| 3 | `--step C`, nextest, step-ok script | 10 edits; `step-ok` | same (`3753+3 = 3756 passed, 10 failed`: the guard-outputs row and the nine `fj1_proc` rows, all homed later), `step-ok`; mr-codec clippy `-D warnings` exit 0 |

Not run: workspace clippy at RED/W/C (the six implementer-written CLI files
are empty in a probe, so their `use` lines are unused, as 1.7 says), CI
macOS/regtest.

A chain probe at C (a scratch test calling `Chain::read_all`, `read`,
`warnings`, `room_line`, `report` and `at10_applies` on the six identity
cards) gave, for [S,N], [SA,N,A], [R,N], [R,N,A], [N,A2], [N,A,A2], [A],
[A,SA], [A,N], [N,S,R], [S,A], [A,A2]: the kinds, AT8/AT9/dropped lines,
AT1/AT2 room and set id, AT7 on the fork (room line naming <d1> = S),
AT74's gap text on [N,A2], the not-linked text on [A,A2], and AT10's
trigger exactly as spec §5d *Reading a chain*, *The room signal*, *Reports*
and *The stub check across a chain* give them. No discrepancy.

## Critical

None.

## Important

### I-1 [author] Step 3 keeps the section author's superseded design and process, which contradicts step 1 and edit E104

**Where.** `design/PLAN_build_fold-j1.md:2381` (row table: "see below
(shared with P's base capture)"), `:2387-2401` (the
`fj1_first_card_bytes_unchanged` paragraph), `:2405-2420` ("The step's
edit blocks"), `:2456-2457` ("Not covered": "designed, not built (it needs
P's capture step and `m15_offline.rs` changes)"), `:2470-2478` and
`:2487-2488` ("Machine checks": "Step R … applied 21 edit(s) of step R",
"D122-D131 … applied 10 edit(s) of step R", counts of 3755 tests).

**What is wrong.** The text describes a design and an application order
that the plan no longer uses:
- `fj1_first_card_bytes_unchanged` is said to compare
  `crates/mr-cli/tests/fj1_common/base_first_cards.txt` (tab-separated
  lines), written by an `#[ignore]`d `fj1_capture_first_cards`, from a new
  `pub(crate) fn golden_cards()` added to `m15_offline.rs`. The plan as
  built (step 1.5, edit E104) captures with `fj1_capture_base` into
  `crates/mr-cli/tests/fj1_base/cards.json`, the guard cards are E104's
  `guard_cards()` (eight M15 cards plus fold I's J1, J3, J4), and the row is
  written in full at RED (step 1.4: "Edits D and E write … the CLI rows of
  `fj1_guard.rs` … in full"). There is no `golden_cards` and no
  `base_first_cards.txt` anywhere else in the plan.
- "Applied in this order … Step R, before D101: the lead's skeleton …
  exactly as `add_link_fields.py` + `r1_with.txt` + `fix_literals.py` write
  it" names three scripts the plan does not contain; step 1 uses edit L1
  and the inline Header-literal script, and the D blocks are letter D, not
  R.

**Failure.** Step 3 is the step the implementer is on when it reads
"Rows homed here". It is told, in the imperative ("The literals are
captured once at step R … into `…/base_first_cards.txt` … a new
`pub(crate) fn golden_cards()` in `m15_offline.rs` runs the same eight
`Card::create` calls"), to build a second capture mechanism for a row that
step 1 already wrote and that already passes. Sonnet must choose between
two designs (or stop and ask); if it follows step 3, it adds dead code
(`golden_cards` unused: clippy `-D warnings` fails) and an unused fixture
file. Likewise "Applied in this order" names inputs that do not exist.

**Fix (exact text).**
- Replace `:2381`'s cell "see below (shared with P's base capture)" with
  "written in full at RED by edit E104 (step 1.4); passes at RED and must
  keep passing".
- Replace `:2387-2401` with: "`fj1_first_card_bytes_unchanged` (guard,
  edit E104, written at RED): it remakes each guard card of E104's
  `guard_cards()` at HEAD and compares its bytes, set id, digest and
  display ids with `crates/mr-cli/tests/fj1_base/cards.json`, which
  `fj1_capture_base` wrote at step 1.5, and `fold_i_identity.json`'s
  SHA-256 with the same file's `fold_i_identity_sha256`. Step 3 changes
  nothing for it."
- Replace `:2405-2420` with: "Step 1 applies L1, the Header-literal
  script, D101-D131 and the identity script (step 1.1-1.3); step 2 applies
  W1-W31 and runs the `mr vectors` command of *What to build* 6; this step
  applies C1-C10. Nothing else."
- Delete the `fj1_first_card_bytes_unchanged` bullet of "Not covered"
  (`:2456-2457`), and head "Machine checks" with "(the section author's
  pre-merge run, kept as a record; its letters and counts predate step 1's
  final letters L, D, E and are not expected output)".

## Minor

- M-1 [author] `:2157`, `:3263`: steps 2 and 3 run `cargo nextest run
  --locked --no-fail-fast` without `MR_REQUIRE_TOOLS=1`, against §1
  ("every local gate run of this plan sets `MR_REQUIRE_TOOLS=1`") and D10;
  step 0 exports it, but in a fresh shell an existing `mk` leg silently
  skips at W and C (fails closed later at the close gate). Prefix both
  with `MR_REQUIRE_TOOLS=1` as 1.7 does.
- M-2 [author] `:2706-2716` (C7 `hot_seat`): takes the first seat whose
  letter is the child letter; `history.rs:237` `HistoryCard::hot_seat` and
  `card.rs` `check_shape_hot_seat` take a hot seat only when exactly one
  seat has it. Conditions: a base card with the hot child's letter on two
  seats (1) that decodes (2); outcome is at worst a chain check 4 refusal
  (fails closed). Use the same `[s]`-only rule.
- M-3 [fold-Q1-15] `mr-fold-j1-plan-decided-gaps` Q11 (check 2 = m_base +
  Σ n_new) and Q12 (check 7's purpose number pinned via `chain_text::repeats`
  only), new deferred-minor text in this PR whose code is step C: re-graded,
  both stay Minor (Q11 fails closed, counting overlapping addenda twice
  only on a chain that check 3 refuses anyway; Q12 is unreachable on
  version 0).
- M-4 [author] `:2436-2437` (author choice) and C10 `findings`: AT74's x <
  y on the first addendum names the base card in "its slots overlap card
  <base>'s: two addenda were each made without the other", which is untrue
  of that case. Conditions: a hand-made addendum with σ_base below the
  base's Σ S_k (1; `create` never writes it) read by a warning verb (2).
  Fails closed (refuses or warns). Owed to the next J1 spec round.

## Nits

- N-1 `:1274`: `--step "$Q1"` needs `Q1=U` set first; print `--step U`.
- N-2 `:1398-1399`: the RED message template's `R1-R<n>` and `E101-E112`
  (the E edits are E101-E106, E111, E112); print `R1-R43` and
  `E101-E106, E111, E112`, and `U1` for Q1's.
- N-3 `:1484-1490`: "encode_form refuses, in this order, … then the
  existing checks"; the existing `ShapeCapacity` check runs before W8's.
- N-4 `:1549-1554`: the hand-off lists `verify.rs` L167 (`presence`, local
  positions of one descriptor, harmless) and says "The lead routes each to
  its step"; no step routes that one. Drop it or say it needs no change.
- N-5 `:11618-11662` (D122-D126): TRACE line cites (L11036-11037 is a code
  fence line at this head); TRACE line numbers are not checked.

## Mandatory checks, in brief

1. **Create-input table.** Every command of steps 1-3 ran as printed (table
   above). `plan-edits.py --step L|D|R|E|U|W|C`, `fold-j1-identity.py
   [--check]`, `trace-quote-check.py`, `cargo run -p mr-cli -- vectors
   --out <dir>`, `cargo nextest run --locked [--run-ignored only] [-E
   'test(/…$/)'] [--no-fail-fast]`, the step-ok script (its row-table parse
   reads 193 rows, the same 193 as §4.3) and the git lines: every flag
   exists and every required input is given. Only `$Q1` needs a variable
   (N-1).
2. **Case table** (decode, spec §3 *Shapes* canonical rules 1, 2, 5 on
   later cards; all decided in W1-W25 and pinned by a row):
   | Input | Decided output |
   |---|---|
   | flags 1 and 2 | `SuccessorAndAddendum` at bit 2 (W10), also on a card cut at bit 2 (`fj1_hdr_both_flags_refused`) |
   | flag 2, no shape table | `AddendumWithoutShapeTable` at bit 3 |
   | flag 2 and bundle flag | `AddendumWithBundle` at bit 4 |
   | flag 1 or 2, no convention | rule 1's text at bit 5, before rule 2's `ShapeTableWithoutConvention` |
   | successor flag, card ends after it | `HeaderTruncated("flags")` |
   | σ_base 0 | `SigmaBaseZero` when read (W11) |
   | S_total < σ_base + Σ S_k | `AddendumSlotsBeyondTotal{t, σ_base, σ_last}`, no K = 1 clause (W13) |
   | n_new > m, m written | `AddendumNewSeats` when m is read (W14) |
   | n_new > m, seat = letter | the same, in `card_seat_letters` (W24) |
   | a mapped seat ≥ written m | existing `CardSeatOutOfRange` (before W24) |
   | written m > 1 + highest mapped seat | `CardSeatUnused(m − 1)` (W24) |
   | unused new seat | `CardSeatUnused(s)`, over m − n_new … m − 1 only |
   | m > 16 | refused under seat = letter only (existing `SeatLetterFlagTooManyCardSeats`) |
   | addendum shape 0, rules 4 and 9 | applied (W21) |
   | floor flag | `ReservedFlag("floor")`, unchanged |
   Chain (spec §5d): links, groups, not-linked naming, retired/live, AT7,
   AT74 (both forms, per base given), checks 1-7 with first failure only,
   the room and next slot/seat, AT1/AT2, the kind and AT8/AT9 forms, AT10's
   trigger: each decided in C5-C10 and matched against the spec text
   bullet by bullet; the only cells the spec leaves open are decided as
   author choices (first-given tie-breaks, AT74 x < y on the first
   addendum, M-4) and fail closed.
3. **Advice lens.** The not-linked texts, AT7, AT74 (gap and overlap), the
   check 3 room-successor ending, AT1, AT2 and AT10 are the spec's texts
   verbatim (a script split each `chain_text` format string on its
   placeholders and found every literal piece in the spec; the two AT74
   functions join the spec's two quoted halves). Followed literally, each
   remedy is runnable (`--card`, `--sibling`) except AT74's
   "`--supersedes … --room`", a template with an ellipsis copied from the
   frozen spec (deferred M-9, text unchanged here). AT2 on a retired
   addendum names the retired parent's set id (deferred r1 M-3, as the
   spec writes it; unchanged).
4. **Rows that only pin text:** `fj1_chain_wide_checks_texts`'s
   purpose-number form (through `chain_text::repeats`, Q12). No row of
   steps W or C pins a printed CLI command; the guard row runs `create` and
   six verbs (E104, not this slice's text).
5. **Deferred minors in touched text:** see M-3; r1 M-3, M-4, M-15 and r4
   M-5 (cited in step 3) are not changed by this PR and stay deferred.
6. **External facts:** nextest flags as used exist in 0.9.140 (ran). The
   grammar, link widths (64, 64 / 64, 8, 5), field order (after the horizon
   and floor flag, in both encode forms; `SET_ID_CLEARED_FLAGS` is horizon,
   bundle, seat-letter only) and the identity preimages are project-defined
   and match spec §3 *Shapes* and *Identity*.

## Outside the slice (Critical only)

None found.

## Design concern (ungraded)

- The step-ok script counts only `FAIL [` lines; a non-J1 test that dies by
  signal (`SIGSEGV [`) or times out would not be listed, and the expected
  `nextest exit 100` does not distinguish it.

C / I / M / N: 0 / 1 / 4 / 5
