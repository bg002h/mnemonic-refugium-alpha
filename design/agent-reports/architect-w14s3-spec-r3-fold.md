architect w14s3-spec-r3-fold: 5 answered; 1 prior rulings changed

# Architect: W-14 stage 3 spec r3 (FINAL) fold

Question file: `coordinator/briefs/architect-w14s3-spec-r3-fold.md`. Source:
`design/agent-reports/review-w14s3-spec-r3.md` (0C/3I/4M/1N), head `c6a6e766`,
mr master `e329ab29` (extracted with `git archive` to `/scratch/cache/arch-w14s3-r3/master`),
toolkit manual `21241e0a` (`/scratch/cache/arch-w14s3-r3/45-mr.md`). Round 3 is final:
Appendix A below is the fix, applied and gated (section "Runs").

## Q1. I-1: where the no-seat refusal sends the holder (design question)

**Ruling:** route the no-seat refusal through step 2. Its row reads "3, then 2, then 7;
if none applies, 5, 6 (the no-seat remedy)". Step 2's lead names both refusals and says
where `create` showed the fingerprint. The reviewer's text is adopted with one change: the
new lead quotes the fingerprint line in backticks, not `\"`. The gate row gains a positive
`built-stdout-re` for the new lead as well as the reviewer's `lacks-part`.

**Why.** A root with no expected seat (a `none` plate, or every named letter excluded by
section 2 (a)-(c)) never meets T20c/T20r (4.3 item 5). A passphrase or network slip on such a
root ends in the no-seat refusal (4.3 item 7). Its row today (spec L915) sends the holder to
3, then 7, then 5, 6. Step 7 reloads the same wrong words. Step 6's no-seat bullet destroys
the root paper. So the advice cannot fix the most common slip. Step 2 (manual L818-836) is
the comparison that fixes it, and it works for this refusal: `create` prints "root {root}'s
fingerprint with this passphrase: …; network …, base index …" on stderr as it reads each root
(`rootrun.rs@e329ab29:L273-278`, text `error.rs@e329ab29:L583-587`), before any check runs.
The order 3, 2, 7 runs the checks that need no wipe (a typo, then a fingerprint compare)
before step 7, which wipes a signer. This changes my earlier STOP ruling's table row
(`architect-w14s3-spec-stops.md` L449/L454): the routing gap was there. Fold: Edits 5-7.

## Q2. I-2: three mr texts name a kit line no new kit prints

**Ruling:** adopt the fix, with two corrections.
(a) The new texts name **both** forms: "root <n>: … it has grown letters …" or "root <n>
made letters …". Each of these texts is a test of whether the set was made with a root. A kit
made before the build keeps the old line (the line is in the kit's notes, not on the card).
A test that names only the new form gives the reviewer's failure in reverse on an old set:
`--root-letters` is left out and a root-made seed is treated as having an ms1 plate. The
design note (`DESIGN_w14_refugium_roles_seeds.md` L2889) shows that earlier kits' printed
lines must keep working in later stages.
(b) Each text also has a copy in the normative spec. `fj3_pages.rs` compares the pages with
`SPEC_refugium_mr1.md` (`p_spec_page`). So the mr text, the spec copy (§5f, L24413-24415,
L24767-24768, L24900-24901) and the manual copy change in one commit. The reviewer did not
name the spec copies, and item 15 does not cover §5f. Without them the build breaks
`fj3_pages` and STOPs.
Checked on master: `lost_text.rs` L398 and `fold_j_pages.in` L206-207, L346-347 are the
only `src` hits for this kit line. `error.rs` L676 is the line itself (item 11), and
`root_procedures.in` L718 is item 21. The L3588 bullet is adopted as written. Fold: Edit 4.

## Q3. I-3: 8.2's test list, and what replaces the `tail_refusals` fixtures

**Ruling:** adopt the path fix (`crates/mr-codec/tests/fi2_root.rs`: L465, L502 on master).
Correct the additions as follows:
- **`tail_refusals`** (`fi10_pointer.rs@e329ab29:L218-260`) has 8 runs, not the 2 the
  reviewer named. Five of them stop being root-tail refusals after the build:
  - "t6" and "t6 only letter": a co-signer's seat keyed by the root's child (`keys_for`
    gives a mask-letter seat that root's child), now G5, whose lines end with `override:` and
    no tail;
  - "t11m general", "disjoint masks" and "seeds in mask": warnings (3.3).

  The decision is that `tail_refusals` keeps three runs. "t11m no seat" becomes "no seat".
  FX5 names B and seats C, D take own seeds, so FX5 grows no seat: this is the no-seat
  refusal, which ends with the tail and holds none of the test's remedy words. "t20c" and
  "t20r" stay. `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words` asserts 3 runs
  (L622, `assert_eq!(runs.len(), 8)`). No new fixture: the `none` form of the no-seat
  refusal is already row `w14s3_create_no_seat`.
- **`POINTER_ROWS`** (`root_fixtures/mod.rs@e329ab29:L186-189`): missed by the reviewer.
  `fi_pointer_rows_all_assert_the_full_pointer` (`fi10_pointer.rs` L540-560) requires each
  listed fn to call `ptr(` and `assert_text(`, and asserts 38 rows. Three listed fns become
  warning tests that print no pointer: `..._t6_both_forms_end_with_tail`,
  `..._disjoint_masks_refused` and `..._seeds_letter_in_mask_refused_unless_child`. They
  leave the list, so the count becomes 35 and the FI-6 count becomes 9 (12 counted on
  master). The t11m fn stays, because its no-seat form keeps the tail. The fn names are kept,
  so TRACE and `trace-runs-rows.txt` are untouched.
- The reviewer's `root_fixtures` `j3c` bullet is dropped. The fixtures do not break; only
  their readers do, and those readers are already listed (`fi6`) or covered by the
  `tail_refusals` bullet.
- **Completeness.** I mapped every master test line holding a changed text or fixture to its
  fn (script `/scratch/cache/arch-w14s3-r3/bin/fnhits.py`, 76 hits in
  `/scratch/cache/arch-w14s3-r3/fnhits.txt`). The search used the T4/T4m/T6/T11m/disjoint/
  seed-not-child fns and texts, "mask lists", "mask does not list", "this root makes
  letters", "made letters", "replaced on this card", `RootMaskEmpty`, `at20(`, the `J3c`
  cases, `tail_refusals`, `journey_outputs`, plus the I-2 texts. Besides the reviewer's list
  it found only `POINTER_ROWS`. The other new hits are comments (`fi8_checklist.rs` L275,
  `fi2_root.rs` L234/L462), frozen base texts (`fj1_guard` `g_t8_base`, `fj3_kits`
  `G_RS_REHEARSAL_BASE`: T8 text unchanged, 3.4) or a base64 snapshot false match.
  Behaviour-only breaks (no shared text) cannot be listed without the build. So the
  "any other test … is a STOP" sentence becomes a rule: an unlisted test changes only when
  each failing assertion checks an old text that section 3 or 11 replaces, or a refusal that
  3.3 makes a warning, and the build report names it. Anything else stays a STOP.

Fold: Edits 1-3.

## Q4. FOLLOWUPS `owed-to-build` per text Important

These are three new entries, `w14s3-spec-r3-i1`, `w14s3-spec-r3-i2` and
`w14s3-spec-r3-i3`, rather than appended item lines. Each is self-contained, with its RED
row (each fixes expected output or tests). Full text in Step T.

## Q5. Minors and Nit filed `deferred-minor`

`w14s3-spec-r3-m1` … `-m4` and `w14s3-spec-r3-n1` are filed in the r2 entries' exact form
(`### \`slug\``, Status, Owning phase, Source, Owed), with the reviewer's text. Inner quotes
are written as single quotes so that no `\"` escapes are needed. Grades are agreed: each
fails closed or costs extra reloads only. Step T.

## Open (not decided here)

- Items 20 and 21 (restoring page, Recovery without mr) name only the new index-line
  form. They read a value; they do not test whether a root exists. A holder of a pre-build
  kit finds "root N made letters L (… index I …)" next to them. The reviewer raised this as
  an ungraded design concern, and the brief keeps the rest of the spec out of scope, so it
  is not folded. It is the same one-phrase fix as Q2 (a) if the controller wants it.

## Runs

Copy: `design/agent-reports/arch-w14s3-r3-final/`. It is a `git archive c6a6e766` of the
spec, `design/FOLLOWUPS.md` and `scripts/w14s3-spec-gate.sh`, with Appendix A applied. Gate
run from the worktree with `SPEC=` the copy's spec, `MR=target/debug/mr`
("mr 0.1.0-alpha.1 (e329ab29)") and `SCRATCH=/scratch/cache/arch-w14s3-r3/gate-scratch`.
Logs: `/scratch/cache/arch-w14s3-r3/logs/`.
- `apply-architect-appendix.py --dry-run`: rc 0, "7 edits would apply, 0 prose" (Step T not simulated). Real apply: rc 0, "step T", "7 edits applied". Diff vs `c6a6e766`: spec 39 changed lines, FOLLOWUPS +59 lines, 8 `w14s3-spec-r3-*` headings (3 owed-to-build, 5 deferred-minor); the gate script is unchanged (`cmp`).
- Gate, default mode: rc 0. "cites: 95 resolved-or-checked, 77 quoted, 0 bad" (HEAD: 88/67; all 10 new quoted cites resolve); "printed commands: 7 listed; 0 bad"; "mode today: 21 rows run, 4 NOT RUN (build-owed), 0 not as expected"; "ok w14s3_gate_proc_when_create_refuses (exit 0; 5 build-owed checks absent today)" (HEAD 3: the changed has-row, plus the new lacks-part and re, all absent on master).
- Gate, `--self-test` (same SPEC): rc 0, "self-test: 2 of 2 plants caught".
- `ci/code-docs-check.sh` (worktree at `c6a6e766`; the appendix touches only .md files, which it does not scan): rc 0, "code-docs check: ok (459 files scanned, 2818 docs files)".
- Plant A (new cites are checked): the L24900-24901 quote changed to "your kit note line": rc 1, "cites: … 1 bad", "text not found".
- Plant B (the new step-2 check is real): its `built-stdout-re` made `today-stdout-re`: rc 1, "FAIL w14s3_gate_proc_when_create_refuses", the regex not found on master's page. The regex `re.fullmatch`es (gate L304) the intended new first line of step 2 (checked with python).
- Re-apply of this final report to a fresh `git archive c6a6e766` (`/scratch/cache/arch-w14s3-r3/recheck`): "7 edits applied"; `diff -rq` against `arch-w14s3-r3-final/` reports nothing.
- Not run: `--built` (it needs the stage-3 build); cargo tests (no code changes; the 8.2 list is static, from `fnhits.txt`).

## Essential files
- `design/agent-reports/arch-w14s3-r3-final/design/SPEC_w14_stage3_root.md`: §8.2 (L472-510), row `w14s3_gate_proc_when_create_refuses`, §11 items 17 and 19.
- `crates/mr-cli/tests/fi10_pointer.rs@e329ab29` L218-280, L540-560, L612-646, L742-790; `crates/mr-cli/tests/root_fixtures/mod.rs@e329ab29` L176-200, L329-372.
- `crates/mr-codec/src/lost_text.rs@e329ab29` L395-399; `crates/mr-codec/src/fold_j_pages.in@e329ab29` L204-208, L344-348; `design/SPEC_refugium_mr1.md@e329ab29` L24410-24416, L24764-24770, L24898-24903.
- `crates/mr-codec/src/app/create/rootrun.rs@e329ab29` L255-280; toolkit `45-mr.md@21241e0a` L818-836, L878-890.

## Appendix A: ordered edits

### Edit 1: design/SPEC_w14_stage3_root.md
~~~~text
Each changes only in the lines this spec changes; any other test that
fails after the build is a STOP.
~~~~
~~~~text
Each changes only in the lines this spec changes. A test this list does
not name that fails after the build changes the same way only when each
assertion it fails checks an old text that section 3 or 11 replaces, or a
refusal that section 3.3 makes a warning; the build's report names each
such test and its reason. Any other test that fails after the build is a
STOP.
~~~~

### Edit 2: design/SPEC_w14_stage3_root.md
~~~~text
- `crates/mr-cli/tests/fi2_root.rs`: `fi_root_t4_letter_not_a_refused` (G10a), `fi_root_t4m_empty_mask_refused` (deleted; replaced by `w14s3_root_t4m_gone`).
~~~~
~~~~text
- `crates/mr-codec/tests/fi2_root.rs`: `fi_root_t4_letter_not_a_refused` (G10a), `fi_root_t4m_empty_mask_refused` (deleted; replaced by `w14s3_root_t4m_gone`).
~~~~

### Edit 3: design/SPEC_w14_stage3_root.md
~~~~text
- `crates/mr-cli/tests/fj2_guard.rs`: `fj2_root_outputs_gain_only_j2_lines`.
~~~~
~~~~text
- `crates/mr-cli/tests/fj2_guard.rs`: `fj2_root_outputs_gain_only_j2_lines`.
- `crates/mr-cli/tests/fi7_kits.rs`: the helper `index_line` (3.4's first-card form), so `fi_kits_index_line` and
  `fi_kits_named_lines_identical_with_and_without_passphrase`; `fi_kits_passphrase_line`,
  `fi_kits_named_lines_identical_with_and_without_passphrase` and `fi_kits_no_passphrase_in_any_kit_output` find the
  index line by its start, now `root <n>:`.
- `crates/mr-cli/tests/fi10_pointer.rs`: `tail_refusals` keeps three runs: "t11m no seat", renamed "no seat" (FX5
  names B and no seat is grown from it: the no-seat refusal, which ends with the root-refusal tail), "t20c" and
  "t20r"; it drops "t6", "t6 only letter", "t11m general", "disjoint masks" and "seeds in mask" (3.3 makes their
  refusals warnings, and a run that still refuses ends without the tail). So `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words`
  (8 runs become 3) and `fi_t23_kept_verbatim_and_after_the_mr_child_clause`, which iterate it, and, through
  `journey_outputs`, `fi_every_printed_pointer_names_a_section`, `fi_no_text_holds_the_pointer_placeholder` and
  `fi_shortened_texts_hold_no_branch_words`. `fi_no_mr_sheet_holds_no_ids_or_card_values` finds the index line by
  its start, now `root 1:`. `fi_pointer_rows_all_assert_the_full_pointer` asserts 35 rows ("FI-6 9"; next item).
- `crates/mr-cli/tests/root_fixtures/mod.rs`: `POINTER_ROWS` drops `fi_create_root_t6_both_forms_end_with_tail`,
  `fi_create_root_disjoint_masks_refused` and `fi_create_root_seeds_letter_in_mask_refused_unless_child` (their
  refusals are warnings now and print no pointer); `fi_create_root_t11m_general_and_no_seat_forms` stays (its
  no-seat form ends with the tail and its pointer).
- `crates/mr-cli/tests/fj3_common/mod.rs`: `o_signer_form` (section 11 item 17's AT42 text), so `fj3_los.rs`
  `fj3_out_at42_forms` and `fj3_out_at42_item_kinds`.
- `crates/mr-cli/tests/w14s1_cli.rs`: `w14s1_page_first_steps_root_letters` (section 11 item 17's first-steps text).
~~~~

### Edit 4: design/SPEC_w14_stage3_root.md
~~~~text
    - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L3588`, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L5824`, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6452`, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6620` "made letters …" → "it has grown letters …".
~~~~
~~~~text
    - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L3588-3589` "(a seat whose letter is in the mask of a root given with `--root -`, or in a `--root-letters` value on a later card)" → "(a seat grown from a root given with `--root -`, whether or not its plate names the seat's letter, or a seat whose letter is in a `--root-letters` value on a later card)".
    - The kit line that three mr texts name as the mark of a set made with a root, `"root <n> made letters …"` (`"root … made letters …"` on the pages), becomes `"root <n>: … it has grown letters …" or "root <n> made letters …"` (`"root …: … it has grown letters …" or "root … made letters …"` on the pages; the old form stays because kits made before the build keep it), in mr, the normative spec and the manual alike, in one commit (`fj3_pages.rs` compares each page with the spec's copy): AT42's `signer@<i>` form, `crates/mr-codec/src/lost_text.rs@e329ab29:L398` "if a root made {letter} (your kit notes' line", `design/SPEC_refugium_mr1.md@e329ab29:L24413` "if a root made <L> (your kit", `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L5824` "if a root made <L> (your kit notes' line"; the page "Something is lost or stolen: first steps", `crates/mr-codec/src/fold_j_pages.in@e329ab29:L206-207` "On a set made with a root (its kit notes have a line", `design/SPEC_refugium_mr1.md@e329ab29:L24767-24768` "On a set made with a root (its kit notes have a line", `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6451-6452` "On a set made with a root (its kit notes have a line"; the page "A lost item, kept as lost", `crates/mr-codec/src/fold_j_pages.in@e329ab29:L346-347` "for a seed a root made (your kit notes' line", `design/SPEC_refugium_mr1.md@e329ab29:L24900-24901` "for a seed a root made (your kit notes' line", `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6619-6620` "for a seed a root made (your kit notes' line".
~~~~

### Edit 5: design/SPEC_w14_stage3_root.md
~~~~text
built-stdout-has: | The no-seat refusal ("no seat of this card is grown from root N") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |
~~~~
~~~~text
built-stdout-has: | The no-seat refusal ("no seat of this card is grown from root N") | 3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy) |
built-stdout-lacks-part: The root-key refusal only
built-stdout-re: \s*2\. \*\*The root-key refusal and the no-seat refusal only: the root and the network\.\*\* .*
~~~~

### Edit 6: design/SPEC_w14_stage3_root.md
~~~~text
destroy this root's paper and its draw record (it was never engraved)."
~~~~
~~~~text
destroy this root's paper and its draw record (it was never engraved)."
    - step 2 lead, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L818-819` "The root-key refusal only: the root and the network." → "2. **The root-key refusal and the no-seat refusal only: the root and the network.** `create` showed this run's root fingerprint, network and base index as it read each root, on the line that starts `root N's fingerprint with this passphrase:`; the root-key refusal shows them again."
~~~~

### Edit 7: design/SPEC_w14_stage3_root.md
~~~~text
| 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |", and the G5 row "| The grown co-signer refusal (\"is co-signer …'s, and it is grown from root N\") | 3; if the seat map is right, 5, then give that co-signer a seed of their own |" (STOP 9).
~~~~
~~~~text
| 3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy) |", and the G5 row "| The grown co-signer refusal (\"is co-signer …'s, and it is grown from root N\") | 3; if the seat map is right, 5, then give that co-signer a seed of their own |" (STOP 9).
~~~~

### Step T: append the r3 FOLLOWUPS entries to design/FOLLOWUPS.md
~~~~sh
sed 's/^@@@ /### /' >> design/FOLLOWUPS.md <<'EOF'

@@@ `w14s3-spec-r3-i1`

- **Status:** `owed-to-build`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding I-1; ruling `design/agent-reports/architect-w14s3-spec-r3-fold.md` Q1
- **Owed:** spec section 11 item 19: step 2's lead of "When create refuses a root" names the no-seat refusal and says where `create` showed the root fingerprint, network and base index (the line that starts `root N's fingerprint with this passphrase:`); the no-seat row reads "3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy)", in `root_procedures.in` and the manual alike.
- **RED row:** `bash scripts/w14s3-spec-gate.sh --built`, row `w14s3_gate_proc_when_create_refuses` (its `built-stdout-has`, `built-stdout-lacks-part: The root-key refusal only` and `built-stdout-re` step-2 checks fail on master's `mr`; the default mode shows them absent), GREEN when the page is rewritten.

@@@ `w14s3-spec-r3-i2`

- **Status:** `owed-to-build`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding I-2; ruling `design/agent-reports/architect-w14s3-spec-r3-fold.md` Q2
- **Owed:** spec section 11 item 17: AT42's `signer@<i>` form (`lost_text.rs`), the pages "Something is lost or stolen: first steps" and "A lost item, kept as lost" (`fold_j_pages.in`), their `SPEC_refugium_mr1.md` §5f copies and their manual copies name the kit line in both forms, 'root <n>: … it has grown letters …' or 'root <n> made letters …', in one commit; and the manual's L3588-3589 regrow-set parenthesis.
- **RED row:** `fj3_out_at42_forms`, `fj3_out_at42_item_kinds` (through `fj3_common` `o_signer_form`) and `w14s1_page_first_steps_root_letters`, changed to the new texts and seen to fail on master's code, GREEN with the text change.

@@@ `w14s3-spec-r3-i3`

- **Status:** `owed-to-build`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding I-3; ruling `design/agent-reports/architect-w14s3-spec-r3-fold.md` Q3
- **Owed:** spec section 8.2: the path `crates/mr-codec/tests/fi2_root.rs`; the fi7_kits, fi10_pointer, root_fixtures, fj3_common and w14s1 tests it now names; `tail_refusals` keeps the runs "no seat", "t20c" and "t20r" (3 runs); `POINTER_ROWS` drops the t6 both-forms, disjoint-mask and seeds-in-mask fns (38 rows become 35); an unlisted failing test changes only under 8.2's rule (an old text section 3 or 11 replaces, or a refusal 3.3 makes a warning) and is named in the build report.
- **RED row:** `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words` and `fi_pointer_rows_all_assert_the_full_pointer`, with the new counts (3, 35), seen to fail on master's tests, GREEN with the build; each other test 8.2 names, changed to its new text, seen to fail on master's code.

@@@ `w14s3-spec-r3-m1`

- **Status:** `deferred-minor`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding M-1
- **Owed:** M-1 [fold 7701fd76] 11.19 step 6 bullet 1 'mr root --letters … without the letter at fault', followed on a one-letter plate, leaves an empty list: `mr root --letters` exits 2 ("error: a value is required for '--letters <L,…>' but none was supplied"); the built clap list shows `none`, so the holder recovers. Fails closed. Likelihood: a one-letter plate and the key-check or root-key refusal at that letter (someone else's seed at the seat). Filing text: say 'or `--letters none` if no letter is left'.

@@@ `w14s3-spec-r3-m2`

- **Status:** `deferred-minor`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding M-2
- **Owed:** M-2 [fold 7701fd76] 11.20's two-plate test (its first line 'this plate names letters …' is what that line says the plate names) has nothing to compare with when only a later card's notes are at hand (3.4's later-card form has no plate part), and reads oddly for a `none` plate ('this plate names no letter'); exit 0 against exit 1 still tells the plates apart. Fails closed. Likelihood: two root plates, and only a later card's notes or a `none` plate.

@@@ `w14s3-spec-r3-m3`

- **Status:** `deferred-minor`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding M-3
- **Owed:** M-3 [author] G5 with two grown co-signer seats: one refusal (the first seat) or one per seat is not said; the override covers all, and a re-run names the next. Fails closed. Likelihood: two co-signers, both seats grown from a root. Filing text: G5 prints one refusal per such seat, ascending.

@@@ `w14s3-spec-r3-m4`

- **Status:** `deferred-minor`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding M-4
- **Owed:** M-4 [fold 00504711] G5's row '3; if the seat map is right, 5, then give that co-signer a seed of their own' sends the holder to step 5, which wipes every signer loaded with this root's children, the holder's own correctly loaded ones included; extra reloads, nothing lost (the paper root is kept). Likelihood: a co-signer's seat grown by mistake with the seat map right. Filing text: 'wipe that co-signer's signer only'.

@@@ `w14s3-spec-r3-n1`

- **Status:** `deferred-minor`
- **Owning phase:** W-14 stage 3 build
- **Source:** `design/agent-reports/review-w14s3-spec-r3.md`, finding N-1
- **Owed:** N-1 [author] `crates/mr-cli/tests/fj3_common/mod.rs:1074` `S_HINT_LIT` (unused) still quotes 'root … made letters …'; delete it or update it with the r3 I-2 change.
EOF
~~~~

Counts: 5 answered (I-1 ruled, I-2 and I-3 corrected, 3 owed-to-build entries, 4M+1N filed); 1 prior ruling changed; 7 edits + 1 step; new findings of mine: 0C/0I (two gaps in the reviewer fix texts corrected inside I-2 and I-3).
