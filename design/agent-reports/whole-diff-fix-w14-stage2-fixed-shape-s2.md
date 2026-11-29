s2: 0C/0I/0M/2N

# PR131 (FIXED shape small fix) whole-diff s2: tests that can fail, survivors

Reviewer: Sonnet xhigh, class A slice 2. Target: branch `fix/w14-stage2-fixed-shape`, diff `11b851a6..0269c6f0`.
Question: can each new or changed test (R1-R5, every FIX section 6 change, snapshot lines 60 and 66) fail when the
behaviour it names is wrong? Answer: yes, for all of them. No finding is C, I or M. Two Nits below.

## Method

Own detached worktree at `0269c6f0` (removed afterwards), Rust 1.85.0, `--locked`, no `--release`, CARGO_TARGET_DIR in
the worktree. Control: `cargo nextest run --locked --workspace` on the unmodified head = 4476 run, 4476 passed,
34 skipped (matches Settled). One substitution at a time in `crates/mr-codec/src/handout.rs` (plus one in
`crates/mr-codec/src/app/address.rs`), rebuilt, run on the 364-test selection from FIX section 6
(`w14s2_fixed_`, `fixed_advice_cli_parity`, `jf3_3_`, `pr34_`, `pr3435m`, `fj3_proc`, `fj3_member_`, `fj1_first_card`,
`jf4_22`, `m11_golden`, `jf15_member_forspend`, `m11_member_`, `jf6_`), restored (`git diff --stat` empty after every
probe). Every failure below was read at its panic site; each is the intended assertion, not a compile error.

## Probes (substitution -> tests killed, and where)

| probe | substitution | killed | by |
| --- | --- | --- | --- |
| A | choice line: whole shape clause removed (back to `, and the same spending policy;`) | 6 | `w14s2_fixed_{owner,unknown,gift,birthday}_destination_runs` at `source_choice` (`w14s2_fixed_advice.rs:230`, full-line `assert_eq!` against `choice_line`); `m11_golden_member` (snapshot body line 56 = file line 60); `fj1_first_card_outputs_gain_only_j1_lines` (`fj1_guard.rs:939`) |
| A3 | choice line: only the live-card clause removed | same 6 | same sites (partial removal is caught: comparison is whole-line equality) |
| B | `SweepTo::Current`: `shape, ` dropped | 11 | `jf3_3_owner_recipe_destination_current`, `fj3_member_renumbered_shape_paths`, `fj3_proc_page_heir_chain`, three `pr34_*` (OWNER_DEST), `w14s2_fixed_gift_destination_runs` (:422), `w14s2_fixed_owner_destination_runs` (:896), `m11_golden_member` (snapshot line 62 = file line 66), `fj1_first_card_...`, codec `jf3_3_spend_recipe_destination_texts` (:164) |
| C | `SweepTo::Unknown`: `shape, ` dropped | 7 (+1 artefact) | `jf3_3_plates_only_recipe_destination_both`, `pr34_heir_shape_hot_child_words_set_aside`, `fj3_proc_page_heir_chain`, `w14s2_fixed_unknown_destination_runs` (:1008), both `jf6_s50r1_i1_*`, codec `jf3_3_...` (:164) (the 8th failure, `m11_golden_no_secret_in_snapshots`, is the artefact under Observations) |
| D | `deadline_current_line`: shape clause dropped | 3 | `w14s2_fixed_address_refusal` (:1104), `jf4_22_deadline_refusal_names_mr_current` (:1882), `w14s2_fixed_owner_destination_runs` at the new two-shape `deadline_line` assertion (:969) |
| D2 | deadline: only the live-card tail removed | same 3 | same sites |
| E | join always `"; the"` (back to `.;`) | 14 | all Current/Unknown pins (D1/D2/D3 rules): cli `jf3`, `pr34` x4, `fj3_member`, `fj3_pages`, `w14s2_fixed_{gift,owner,unknown}`, `fj1_first_card_...`, `m11_golden_member` (snapshot line 62), codec `jf3_3_...` |
| E2 | join always `" The"` | 6 | Heir and Compromised pins: `jf3_3_heir_..._own_wallet`, `jf3_3_compromised_..._rule`, `w14s2_fixed_recipient_gift_runs` (:803 `{HEIR};`), `w14s2_fixed_compromised_runs` (:1041), `m11_golden_member`, codec `jf3_3_...` (:164) |
| E3 | join `" the"` (lowercase) | 14 | same set as E |
| E6 | join regresses for `Unknown` only | 5 | `jf3_3_plates_only_...`, `pr34_..._words_set_aside`, `fj3_proc_page_heir_chain`, `w14s2_fixed_unknown_destination_runs` (:1008), codec :164 |
| E7 | join regresses for `Current` only | 11 | `jf3_3_owner_...`, `fj3_member_...`, `fj3_proc_page_heir_chain`, three `pr34_*`, `w14s2_fixed_gift` (:422), `w14s2_fixed_owner` (:896), `m11_golden_member`, `fj1_first_card_...`, codec :164 |
| F | `.;` injected into the tail of step (3) (`refuses the call without one.;)`), join intact | 5 | codec `jf3_3_spend_recipe_destination_texts` at the NEW `!s.contains(".;")` assertion (`jf3_items.rs:165`; `want` at :164 passes), plus `m11_member_for_spend_*` x2, `m11_golden_member`, `fj1_first_card_...` |
| G | `mr address` ignores `--shape` (`app/address.rs:42`) | 1 | `w14s2_fixed_owner_destination_runs` at the new I-2 assertion 3 (`assert_ne!`, :878) |
| G2 | G with the `check_mapped_live_destination` call removed, to isolate R1's block | 1 | R1 block: `assert_eq!(address_text(&followed), *want, "--shape 1, chain 0")` (:939), left shape 0's address, right shape 1's |

R5 (G2/H2 forms substitutions) was not re-run: Settled. R1's other assertions (descriptor origins, `/2/*` `/3/*`, the
four printed addresses, `assert_ne!` of the two address pairs) pass on the base too by design; G/G2 show the
address-bearing ones do fail when the behaviour they document (`--shape` honoured) is wrong.

## Section 6 coverage

Every row of FIX section 6 has a live kill: A/B/C/D/E/F above cover rules A, B, C, D1, D2, D3 and the `.;` assertion (R4),
and E6/E7 isolate the Unknown and Current pins, so `jf3` (cli) OWNER_DEST/EITHER_DEST, `pr34` OWNER_DEST/EITHER_DEST,
`fj3_pages` lines 407 and 456 and `fj3_member` line 74 each fail on their own variant. Snapshot line 60 dies under A/A3,
line 66 under B/E/E2/E7. The R1 two-shape block dies under D (deadline_line) and G2 (shape honoured). The negative
`!contains("DESTINATION is {OWNER}")` in the unknown test (now without the joiner) cannot match UNKNOWN text by
construction and is unreachable-first; it is the architect's ruling and not a defect. No loop iterates an empty
collection (`wanted1`/`wanted0` are `[String; 2]`, `refusals` has two entries, `verb` list has two). No assertion checks a
value just constructed. `address_text` asserts exit 0 and unwraps, so no refused run passes an `assert_ne!`.

## Findings

### Nits

**N-1** `crates/mr-cli/tests/fj1_guard.rs`: two of this diff's edits sit in dead branches and cannot fail. (a) `was()`
lines 92-96, the deadline line (rule C), maps lines beginning `to hand out a member of this slot, take its epoch from `;
`fj1_base/runs.json` holds 0 such lines (`grep -c` = 0). Probe D (deadline shape clause removed) leaves
`fj1_first_card_outputs_gain_only_j1_lines` green. (b) The second map tuple (`UNKNOWN`, old text
`DESTINATION is the address `mr address` gave, or, if you are an heir ... (§7a); the`) matches 0 base lines (`grep -c` = 0);
probe C (Unknown `shape, ` dropped) leaves that test green. The first tuple is live (killed by A, B, E, E7). Both
branches were dead before the FIX, and the behaviours they edit are killed elsewhere (D: three tests; C: seven), so no
rule is unprotected; the edits are consistency only. Not fixed.

**N-2** `w14s2_fixed_advice.rs:902` (fold r1 I-2 assertion 1, `err(&retired).lines().any(|l| l == choice_line(0, 0))`)
duplicates `source_choice(&retired, 0)` on line 901, which already asserts the retired run's single `destination choice:`
line equals `choice_line(0, 0)`. It can never be the first to fail, so it adds no kill power; the FIX text's claim that it
fails on `11b851a6` is true only because `source_choice` fails first. Not fixed (different from filed r2 M-1, which is about
assertion 3).

### Observations (not findings)

- `m11_golden_no_secret_in_snapshots` failed in probes C and D2 with `NotFound` at `m11_golden.rs:423`: it races with
  insta deleting a leftover `.snap.new` (left by a probe in which `m11_golden_member` had failed). A probe artefact; it does
  not occur on a clean tree (control run green).
- Survivors: none. Mutation gate's 4 pass-1 misses are covered by pass 2 (Settled); no new survivor found by the
  substitutions above.

## Re-grade of touched deferred minors

None of the open `deferred-minor` items quoted under the three `w14-stage2-fixed-shape-fix*` FOLLOWUPS entries has text
changed by this build diff; none re-grades to C or I on this slice's evidence.
