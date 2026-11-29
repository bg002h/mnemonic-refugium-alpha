# Whole-diff adversarial review: spec PR 41/42 builds and the PR 40 review's Minors fold, r1

- Branch `pr39-build`, worktree `/home/claude/refugium-pr3435`.
- Diff `git diff 8de635876 HEAD`: RED `4b216ce69`, GREEN `3560e9022`.
- Spec: `design/SPEC_refugium_mr1.md`. It is unchanged between `3727e4b` and HEAD (`git diff --stat` is empty), so the line numbers below are the spec's at `3727e4b`.
- Toolkit manual: `mnemonic-toolkit` `7e1dfc5`, `docs/manual/src/40-cli-reference/45-mr.md`.
- Reviewer: independent whole-diff reviewer. Read-only, except for one mutation in a scratch copy, since deleted.

## Verdict

**GREEN: 0 Critical, 0 Important, 3 Minor, 6 Nit.**

## What was checked

### Amend

`git rev-parse 3560e9022^{tree} 972aa3c72^{tree}` gives `e642d3aff…` for both. The amend changed only the commit message; the tree is the one the gate ran on.

### Spec PR 41

**(1) The slot line (spec L6597-6609; status entry L3901-3911).**
- Text: `Error::WrittenFormInvalidSlot` (`error.rs:2822-2833`) is word for word "internal error (a bug): the written form of every valid member of slot {slot} fails its type or sanity check; please report it".
- `create` and `upgrade`: `check_written` (`eval.rs:1545-1550`) returns it. A strict build propagates it as `Failure::fail` (exit 1), printed after "mr: ". It is not a P refusal.
- `export` and `--try-seatings`: the error is recorded as `slot_refusal`. The run prints "note: …" once per card (`export.rs` `card_notes`), skips every member of the slot (`count_members`, `member_descs`), names the slot on stdout ("skipped: slot s: no members (…)"), and derives the other slots.
- `verify`: prints the note and exits 1, with no "verify: passed" (`verify.rs:317-319`, `457-459`).
- `member` (with or without `--for-spend`) and `address`: `Evaluator::member` turns the slot error into the per-member line for the epoch asked for (`eval.rs:737-749`). They print no note (`member.rs:116-123`).
- All of this is tested in-process: `pr41_*` in `main.rs`.

**(2) Checks once per slot (L6590-6597).**
- `checked_passes` and `check_written` run once per slot, at each kind's minimum.
- The script limits stay with `row_check` at 0 and E_s.
- The docs now say "the script limits aside".
- `pr41_type_sanity_value_free` is a property row over the rows corpus.

**(3) The device-record placeholder (L7293, L10545, L10575; §7 L11262-11274).**
- `THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` appears in exactly the three places: `seating.rs:3987`, `guard.rs:2602` and `guard.rs:2724`.
- No `THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` is left anywhere in `crates/`.

**(4) The units/decode mark (L6609-6617, §7 `units` L13661-13663).**
- `describe::INTERNAL_ERROR_MARK` is word for word "internal error (a bug): its written form fails its type or sanity check; please report it".
- The probe is a one-operation row with each lock at its kind's minimum, built strict: `op_mark_lowered`, which also maps `WrittenFormInvalidSlot`.
- The exit code is unchanged.
- `verify` exits 1 when it skips a slot.

### Spec PR 42

**(1) The no-card refusal (L11222-11237).**
- `clap_message` now matches `<md1` (upgrade's positional is `<md1 card>`).
- `pr42_upgrade_card_first_value_no_card` covers `--keys`, `--seeds` and `--sibling-keys` in both the space and `=` spellings. It checks exit 2, the exact text, and that the value is not echoed.
- No "only value" comments remain.

**(3) `--sibling-keys` named (status entry L3969-3971).**
- `keys::read` relabels "not in `--keys`" to the flag's own name.
- Covered by `pr42_sibling_keys_card_named`.

**(4) `THEIR_KIT_PLATES` printed bare.**
- `seating.rs:3983` and `create/sibling.rs:1128`, matching L7290 and L12422.

**(5) The `--accept-unconfirmed-seeds` warning (L8611-8617).**
- `seating.rs:3419` matches word for word.
- The one difference is `--seeds "THESE_SEEDS"`, quoted. That is correct under §7's rule that a `--seeds` placeholder is double-quoted (L11255-11262).

**The other numbered placeholders.**
- The "unrecoverable until" line (`guard.rs:2594-2598`) and the extra-plate lines (`EXTRA_PLATE_VALUES`/`EXTRA_PLATE_NOTE`, used in guard and kits) match L10532-10536 and L10558-10562.
- The flag-only hint "add `--keys RECORDS_OR_PLATES`" (`verify.rs:434`) keeps its word, as the spec requires.

### Snapshots

- The 172 +/- lines are 86 changed lines.
- After normalizing the two substitutions, the before and after sets are byte-identical (`cmp` reports SAME). The 86 are:
  - 75 lines: `--keys "THEIR_KIT_PLATES"` becomes `--keys THEIR_KIT_PLATES`;
  - 11 lines: `--keys "THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD"` becomes `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`.

### TRACE

- 20 new rows: 14 for PR 41, 5 for PR 42, 1 for the Minors fold.
- Each row name is exactly one `fn` in `crates/` and exactly one TRACE row.
- Every phase row's columns sum to its Rows.
- The column totals are 1880 / 99 / 459 / 91 / 425 / 202 / 205 / 399, matching the Total row.
- The per-phase deltas match the rows' Kind and Phase. For example, O +16 = M3 1 + M5 1 + M9 3 + M10a 2 + M11 4 + M12 3 + M13a 2.
- All 17 quoted line cites were grep-verified at their cited lines (L6580, 6581, 6590, 6599, 6601, 6603, 6604, 6607, 6611, 7290, 7293, 8614, 10545, 10575, 11235, 11236, 12422). L3901 opens the PR 41 status entry and L3937 opens the PR 42 entry.

### Gate log

`pr4142-gate.txt` contains:
- 2,477 `ok` lines;
- `test result` sums of 2,477 passed, 0 failed, 31 ignored;
- clean fmt, clippy, doc and vendor logs, and the selftest at 83/83.

nextest is not installed here, so `cargo test` is the allowed fallback (CLAUDE.md).

### The `cfg(test)` hook

`common::TEST_LOWERING` and its use in `read_card_any_network` are `#[cfg(test)]` in `mr-cli`. `mr-cli` is a binary-only crate (`[[bin]] mr`, no `lib.rs`), so integration tests in `tests/` run the built binary, which never has the hook. The release `mr` binary therefore has no way to swap the lowering.

`Card::with_lowering` is `#[doc(hidden)] pub` and is compiled unconditionally in `mr-codec`. It adds no capability the library lacked: `Evaluator::from_walk_lowered` and `describe::op_mark_lowered` were already `#[doc(hidden)] pub`. No verb calls it (Nit n-5).

### Secrets

- The new tests use public test seeds (`m13a`), a public card and a public md1.
- The `--sibling-keys` and `upgrade` refusal tests assert that the value is not echoed.
- The rust-miniscript `reason` is kept for Debug and is never printed. It holds typing-value script text with placeholder keys.

## Critical

None.

## Important

None.

## Minor

**m-1. m-3's member-level skip in `export`'s derivation loop has no test: a mutation survives.**
- Where: `crates/mr-cli/src/export.rs:2203-2206`, the `|| skipped_member(&skips, e, s)` filter in `member_descs`.
- Spec: L6578-6581, "a recovery verb treats it as a member failing the row check (it derives the others and names it …)". The TRACE row `pr41m_export_member_level_skips_member_only` (Minors log) claims m-3 as built.
- What the test covers: it calls `skipped_lines` and `count_members` directly. The in-process tests (`pr41_run`) only ever produce a slot-wide failure, because the faulty lowering fails the once-per-slot check. Nothing drives `member_descs` with a non-empty member-level skip list.
- Mutation: in a scratch copy, `|| skipped_member(&skips, e, s)` was replaced by `|| false`. Then `cargo test -p mr-cli --bin mr` reported 26 passed, 0 failed. The other `mr-cli` tests cannot reach a faulty lowering.
- Failure scenario: a regression drops the filter. `export` then prints "skipped: member (E_s, s): …" on stdout and still emits that member's descriptor, so the skip line contradicts the output and the counted member total is off by one. A real lowering cannot reach this today (spec L6595-6597: "the written form is never larger"), so it is Minor.
- Fix (either):
  - add a lowering that passes the once-per-slot check but fails `check_member_tree` at E_s, for example one that inflates the script only past a given lock value, and assert that member (E_s, s) is absent from `export`'s output while (0, s) is present; or
  - record in TRACE that the derivation-loop filter is covered only by inspection.

**m-2. The manual's card-in-`--keys`/`--seeds` refusal quote is text `mr` does not print, in the very sentence `7e1dfc5` edited.**
- Where: `45-mr.md`, the `--keys` section (around new line 76): "a card given under `--seeds` or `--keys` is named (``…this value is a card: give it as the command's card``; under `--sibling-keys`, ``… a card is given as the verb's card, not in `--sibling-keys` ``)".
- What `mr` prints:
  - `plates.rs:451`: "this value is an mr1 or md1 card string: a card is given as the verb's card, not in `--keys`";
  - `seeds.rs:1091-1094`: "an mr1 or md1 card string" / "a card is given as the verb's card, not in `--seeds`".
- The `--keys`/`--seeds` quote predates this diff. The new `--sibling-keys` quote beside it shows the real form, so the sentence now gives two different texts for one refusal.
- Spec: §7 L11231-11237 and the manual mirror invariant (CLAUDE.md: the manual mirrors the printed text).
- Failure scenario: a user who greps the manual for the refusal `mr` printed finds nothing. A reader of the manual expects a different text for `--keys` than for `--sibling-keys`.
- Fix: quote ``… a card is given as the verb's card, not in `--keys` `` (and `--seeds`) the way the new `--sibling-keys` clause does.

**m-3. Other `--sibling-keys` refusals still name `--keys` (open question 6).**
- Where: `crates/mr-codec/src/plates.rs:456`: "this value looks like {what}: seeds go in `--seeds`, and `--keys` takes mk1 plates or `[fingerprint/path]xpub` records". This reaches a `--sibling-keys` user unchanged, because `keys.rs:409-415` rewrites only "not in `--keys`".
- The plate-continuation refusal (`plates.rs:546`, "in `--keys`, in one quoted value …") and the record hints (`plates.rs:158`, `182`, example `--keys "@0=…"`) do the same.
- Spec: the status entry L3969-3971 asks only that "a card string as `--sibling-keys`' first value [be] refused naming `--sibling-keys`". The build meets that requirement exactly.
- Failure scenario: seed words given as `--sibling-keys` are refused as "`--sibling-keys` value 1: … `--keys` takes mk1 plates …". The label is right, but the remedy names the wrong flag.
- Fix: pass the flag name into `plates::one`'s messages (the string `replace` in `keys.rs` is brittle in any case), or file a FOLLOWUP.

## Nit

**n-1. Open question 1: `decode` prints the slot note.**
- `decode.rs:23-28`.
- Spec PR 41 (L6603-6607) lists `export`, `--try-seatings` and `verify` for the note. Its next sentence (L6609-6610, "A check run per member names its epoch … in every verb but `units`") implies that `decode` does print written-form findings.
- An extra stderr note with exit 0 harms nothing, and the manual documents it.
- Suggest a one-word spec follow-up that names `decode` as well.
- The manual's "`export` …, `verify` and `decode` skip every member of that slot" is loose: `decode` derives no members.

**n-2. Open question 2: `member --for-spend` prints no note for a different failing slot.**
- This matches spec L6601-6603: `member` and `address` print only the line for the member asked for.
- It is also consistent with n-2 of the PR 40 review. No change needed.

**n-3. Open question 3: several cards print notes without a card number.**
- This is the spec's text, which has no card number.
- The stdout "skipped: slot s" line sits under its card header, so stdout is unambiguous.
- No change needed. A spec follow-up could add "card N" if users report confusion.

**n-4. Open question 4: `verify` exits 1 for a member-level written-form finding as well as a slot-wide one (`verify.rs:317`).**
- Spec L6606-6607 and status (4) require exit 1 only for a skipped slot.
- For a member-level finding, the spec only says recovery "derives the others and names it" (L6580-6581). Exiting 1 on an implementation error is the conservative reading and does not contradict the spec.
- This matters only once something can reach it (m-1).

**n-5. Open question 5: a checked-form failure is still named by its epoch.**
- `checked_passes` (`eval.rs:1533-1537`) only gates lowering and is never a reported finding.
- Checked-form failures reach the user through the per-member row check (`recovery_finding`), which spec L6609-6610 says names its epoch. So the spec's slot-named checked-form case does not arise in this build, as the TRACE log says.
- Pre-existing and outside this diff: `export` derives, rather than skips, a member that fails the owner-policy row check, while spec L6519-6521 says recovery "names the one it skipped". The policy warning says the same. This may be worth a FOLLOWUP check.

**n-6. Other observations: open question 7, `Card::with_lowering`, invalid epochs, `current`.**
- **Open question 7 (the m-4 corner).** The spec adopted the build's reading at L6593-6597. It needs no further action.
- **`Card::with_lowering`** (`card.rs:812-823`) could sit behind a `test-hooks` cargo feature with its siblings `from_walk_lowered` and `op_mark_lowered`, so a downstream crate (the toolkit) cannot build a `Card` with a non-production lowering by accident. This pattern predates the diff and no verb calls it.
- **An invalid epoch of a failing slot.** `mr member --epoch E --slot s`, with E past E_s on a slot-wide failing slot, reports "the written form of the member at epoch E … fails" rather than an invalid member. The shape check precedes validity in `Evaluator::member` (`eval.rs:734-749`). The spec's "every valid member" wording makes this a misnomer. The behavior predates the diff (PR 40).
- **`current`.** `current` on such a slot exits 1 with the slot line (`current.rs:230`). The spec does not mention `current`, and the slot line is the right text for it.

## Open questions, verdicts in short

| # | Question | Verdict |
|---|---|---|
| 1 | `decode` prints the slot note | acceptable (n-1) |
| 2 | `--for-spend` prints no note for another slot | correct (n-2) |
| 3 | notes print without a card number | the spec's text (n-3) |
| 4 | `verify` exits 1 on a member-level finding | conservative, acceptable (n-4) |
| 5 | checked-form failures named by epoch | consistent with L6609-6610 (n-5) |
| 6 | other `--sibling-keys` refusals say `--keys` | Minor m-3 |
| 7 | the m-4 corner | ruled by spec L6593-6597 (n-6) |

**m-3's skip of one member only.**
- No path silently drops a funded member. A slot-wide failure skips the slot, as the spec requires, and names it on stdout and stderr.
- A member-level failure skips exactly (e, s) and names it, but that skip in the derivation loop is untested (m-1).

**n-3's dedupe.**
- The dedupe is keyed by slot index (a `BTreeSet<usize>`), one note per slot per card, so it cannot hide another slot's note.
- With `--next` targets, only the targeted slots' notes print. This is correct, because untargeted slots are not derived.
