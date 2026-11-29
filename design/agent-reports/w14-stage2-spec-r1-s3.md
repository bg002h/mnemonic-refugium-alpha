r1 s3: 0C/4I/3M/5N

# W-14 stage 2 spec (mr PR #119), review r1, slice S3: typed results and bookkeeping

Reviewer: Opus, independent, read-only at `118141da` (branch `spec/w14-stage2`, base `dd7cf5c7`).
Scope: API spec §3.7 and `scripts/api-stub/lib_stub.rs`; §11.2 *Tests that change*, *Red by
design*, *Landing*, *Help lines*, Build impact (1)-(14) and their `owed-to-build` lines; item 11;
the FOLLOWUPS dispositions stage 2 owns; the allowlist diffs. No C anywhere outside the slice.

All findings are [author] (`a107f458`..`9e2c8303`, Opus xhigh); the fold `18e4d9ad` touched none
of these texts (it re-filled Line cells only, for the rows below).

## Important

### I1 [author]: *Tests that change* is incomplete. At least 13 tests change and are not listed, and one listed test does not change

**Location:** spec §11.2 *Tests that change* (L35080-35160), and its preamble's claim "measured,
never counted by hand".

**What is wrong.** The probe report names its own blind spots (`design/agent-reports/w14-stage2-probe.md`
"Not covered" (1), (4), (7)), but the spec's list does not carry them, and they hide real
changes. Probe b adds a `~band` suffix after each date. So a test whose expected text is built
with `tip::height_date` passes under the probe, because both sides change. A test that matches
the `"(≈ 20"` prefix also passes, because the prefix survives the suffix. The build does
something different. Build impact (8) keeps `tip::height_date`, while sites 1, 2, 3, 12, 16, 17,
18 and 19 drop `≈` for the band forms. I found these by grep, so the list below may not be
complete.

Tests that FAIL after the build and are not listed:
- `m10a_kits::m10a_hot_cold_path_locked_text`: L1684 expects "your cold path opens at {height_date(1_260_000)}". Site 17 (`opens_text`) prints "at block 1,260,000 (estimated between …)".
- `m10a_kits::m10a_kitnote_cheap_wallet_not_restorable` (L1786), `m10a_kitnote_hot_empty_list_form` (L2529, L2617) and `m10a_kitnote_hot_upgrade_00_today` (L2684): each expects "from {height_date(..)} for a deposit at tip", at site 18.
- `m13b_upgrade_guard::m13b_upgrade_sweep_trigger_text`: L155 expects `{SWEEP} from {height_date(edge - 1)}`, at site 19 (`sweep_00`).
- `m9_guard::m9_guard_far_lock_date_by_path`: L3002 runs `line.find("(≈ ").unwrap()` on the far-lock lines. Sites 2 and 3 print no "(≈ ", so the unwrap panics.
- `jf2_items::jf2_s1_decode_dates_deadlines_off_mainnet` (L2562, decode on signet, `contains("(≈ 20")`; site 1), `jf2_s3_current_prints_deadline_and_lead` (L2694; site 12) and `jf2_30_height_at_or_below_tip_reached_not_dated` (L2898, export's "@1 from height 1,260,000 (≈ 20"; site 1). The `jf2_items` file is not in the list at all.

Tests that still PASS after the build but can no longer fail (a false PASS):
- `jf_items::jf8_export_impossible_tip_no_dates`: L1649-1650 asserts `!contains("≈ -")` and `!contains("(≈ ")`. A band printed from an impossible tip would still pass.
- `jf2_items::jf2_30_pre_genesis_height_one_undated`: L2835 asserts `!contains("height 1 (≈")`.
- `jf2_s1_decode_dates_deadlines_off_mainnet`: its testnet and regtest leg (L2569) asserts `!contains("(≈ ")`.
- `pr39_cheapest_form::pr39_coldcard_presets_and_row_ops`: its rule is TRACE L10735, "every preset and its `classic` rows … through Coldcard's operators". Its `PRESETS` is a private copy of 6 strings (L838), so the four gift presets are never run through Coldcard's list.
- `m13a_create_core::m13a_create_vec_presets_six`: its `PRESETS` copy has 6 entries (L103), so the "§7 presets table" test skips the four gift rows.
- `m13a_create_core::m13a_create_preset_default_delta` is listed (b, d). Its second leg, "Given, it is the given value", passes `--delta-blocks 52560`, which becomes the default. The leg is then vacuous: `m13a_create_flag_delta_blocks` uses a typed template, so no other test asserts that a preset takes a given Δ. The new value of that leg is not decided.

Listed, but does not change:
- `jf3_items::jf3_nit_far_heights_are_not_dated` (b) asserts only on `tip::height_date` and `format_date`, which Build impact (8) keeps. It was a probe artefact: probe b suffixed `height_date` itself. A builder told to rewrite it "to the new value its tags give" has no new value to write.

Not measured (stated in the probe report, but not in the spec): the 34 ignored tests, the `m14_regtest` rows among them, which the build's gate runs.

**Failure scenario.** The plan copies the list as "the tests that change". At GREEN the Sonnet
builder meets 9 unlisted failures and stops, or rewrites them on its own judgement. The 6 vacuous
tests stay green and stop guarding their rules, which is the false-PASS class.

**Fix (exact text).** In *Tests that change*:
- add `jf2_items`: `jf2_s1_decode_dates_deadlines_off_mainnet` (b); `jf2_s3_current_prints_deadline_and_lead` (b); `jf2_30_height_at_or_below_tip_reached_not_dated` (b); `jf2_30_pre_genesis_height_one_undated` (b).
- add to `jf_items`: `jf8_export_impossible_tip_no_dates` (b).
- add to `m9_guard`: `m9_guard_far_lock_date_by_path` (b).
- add to `m10a_kits`: `m10a_hot_cold_path_locked_text` (b); `m10a_kitnote_cheap_wallet_not_restorable` (b); `m10a_kitnote_hot_empty_list_form` (b); `m10a_kitnote_hot_upgrade_00_today` (b).
- add to `m13b_upgrade_guard`: `m13b_upgrade_sweep_trigger_text` (b).
- add `pr39_cheapest_form`: `pr39_coldcard_presets_and_row_ops` (p); add to `m13a_create_core`: `m13a_create_vec_presets_six` (p).
- drop `jf3_nit_far_heights_are_not_dated` from `jf3_items`.

Then add these sentences to the tag paragraph: "**b** also covers a test that builds its expected text with `tip::height_date`, or reads a date after "(≈ ": it builds it with `tip::height_band` in its site's form, and a negative check on "(≈ " also checks for "estimated between". **p**: a test that holds its own copy of the preset list gains the four gift presets (6 → 10), with units "0 recipient, 1 executor" (`gift`, `gift-tr`) and "0 recipient" (`gift-solo`, `gift-solo-tr`). `m13a_create_preset_default_delta`'s given-Δ leg gives `--delta-blocks 65536` and expects `Some(65_536)`. The 34 ignored tests were not measured; the gate's regtest run (`scripts/regtest-spend/run.sh`) runs them, and any that fails takes its site's text." Update the counts (at least 160 distinct, in 47 files). Re-measure with a probe b that writes each site's real band form in place of the date, not a suffix marker; that also catches prefix and `height_date`-built pins this grep missed.

### I2 [author]: the preset privacy note's new text, and the four gift presets' menu descriptions, are undecided printed texts

**Location:** spec §7 `create` *Privacy* (L28121-28129); Build impact (7) and (9); TRACE
`w14s2_delta_default` ("the privacy note reads '… plus a multiple of the preset's Δ, …' as §7
gives it"); WORDING_REVIEW W14S2 (no line for either text).

**What is wrong.** `PRESET_PRIVACY` (`app/create.rs:1291`) prints today: "privacy: every preset's
lock is `after(1260000)` plus a multiple of 65,536 (and heir 1's `older(65535)`), so a spend that
reveals the script marks the wallet as a Refugium preset and gives its epoch; for no shared mark,
write the same template with another deadline in place of the preset". §7's prose was never the
printed text (it already differed at the base), and it now reads "(or the gift executor's
`after(1312560)`) plus a multiple of the preset's Δ, 52,560 unless `--delta-blocks` is given
(W-14 stage 2; 65,536 before)". Three readings compete:
- the probe's and design note §6.3's "plus a multiple of 52,560", which is false for the gift executor's lock and for a given `--delta-blocks`;
- TRACE's "the preset's Δ";
- §7's prose copied whole, which would print the spec-history parenthetical.

`preset_menu()` also prints a description for every `TEMPLATE_PRESETS` entry. The `--template-preset`
refusal lists the names. Build impact (9) adds four entries but gives no descriptions and no
order. The table's name column for `gift` includes citations ("(one epoch at the preset's default
Δ; D9, RF L95; MD3 (c), RF L193)").

**Failure scenario.** The listed tests whose new value is this line, `m13a_create_preset_menu_privacy`
(d), `fi1_cards`' `one_shape_runs` tests (d), the 14 lines in `fj1_base/runs.json` and the m13a_fold_r5
snapshots, have no decided value. Sonnet chooses one, or stops. With the probe's text, `gift` and
`--delta-blocks 26280` (`w14s2_gift_preset_lag`) would print a false privacy statement.

**Fix (exact text; the wording is the architect's to confirm).** In §7 *Privacy*: "`create`
prints, beside the preset menu: "privacy: every preset's lock is `after(1260000)` (in a gift
preset, also the executor's `after(1312560)`) plus a multiple of <Δ> (and heir 1's
`older(65535)`), so a spend that reveals the script marks the wallet as a Refugium preset and gives
its epoch; for no shared mark, write the same template with another deadline in place of the
preset", <Δ> the card's `delta_blocks` with thousands separators (52,560 unless `--delta-blocks` is
given)". In Build impact (9): "`TEMPLATE_PRESETS` gains, after `3of5-2heirs-tr`, `gift` and
`gift-tr` ("the recipient after the date, the executor 52,560 blocks later") and `gift-solo` and
`gift-solo-tr` ("the recipient alone after the date"), in that order". Add WORDING_REVIEW lines, and
in `w14s2_delta_default` pin the privacy line exactly, with a `--delta-blocks 26280` leg.

### I3 [author]: the TRACE *Typed results* rows contradict the normative stub, and pin few of its fields to the printed kit

**Location:** TRACE L7641-7652; `scripts/api-stub/lib_stub.rs` `api::typed`; §3.7 ("where this
section and the stub differ, the stub is the text").

**What is wrong.**
- (a) `w14s2_typed_kitview_refuges` and `w14s2_typed_failure_kind` call "`api::create` … returns a `KitView` per kit" and "`api::create` … `FailureKind::CreatorCannotSpend`". The stub's `api::create` returns `Outcome<Option<MintedCard>>` (L1260); only `create_typed` (L1302) returns kits and the kind.
- (b) `w14s2_typed_alone_spend` names `signs_nothing`, which the stub does not have: "signs nothing" is empty `cells`.
- (c) `w14s2_typed_band` expects `AnyTime` for path 1, which the stub does not have either: "any time" is empty `opens`.
- (d) The five rows pin only `RefugeView::seats`/`paths` (QMSF), `alone`/`needs` (X, QOH, TS), `creator` and one `Opens::Band`. Nothing ties these to the printed kit: `SeedForm::Root { index: Some }` (RN), `Root { index: None }` (RA), `SeedForm::Hot`, `Opens::TimeLock`, `Opens::AfterEachDeposit` (RN's "328 days after each deposit"), `revocable_gift` (QOHG), `NeedsLine::from_roots` (RG2), `FailureKind::GiftSpendsToday`, `FailureKind::ShapesLine`, and `KitView`'s `ms1_plates`, `mk1_plates`, `root_plates`, `card_mode`, `notes`, along with multi-role kits (TS).

**Failure scenario.** The typed-results builder cannot write (a) to (c) as given, and must either
change the normative stub or stop. For (d), a mis-mapped field (for example `index: None` given
for a root-made seat of this run) disagrees with the printed kit, and no row fails. The GUI then
shows a wrong "who can spend" or a wrong W-LOUD box.

**Fix (exact text).**
- `w14s2_typed_kitview_refuges`: "`api::create_typed` on QMSF's request returns `TypedOutcome::kits` …".
- `w14s2_typed_failure_kind`: "`api::create_typed` on QMS's request: `failure_kind` = `Some(FailureKind::CreatorCannotSpend { refuges: vec![1] })`, `outcome.code()` 1, `outcome`'s message the CLI prints".
- `w14s2_typed_alone_spend`: "… (`AloneCell::Alone`, `With(names)`, `Never`; empty `cells` for "signs nothing")".
- `w14s2_typed_band`: "… and empty `opens` for path 1 ("any time")".
- Add a row `w14s2_typed_matches_print`: "for each of X, QOH, QOHG, QMSF, TS, RN, RA, RG1, RG2, QGFH plus `--heir-card dana=executor:frank`, and the r21 I3 `--hot` vector, each `KitView` rendered by §5c's texts equals `create`'s printed kit (header, plate lines, notes, refuges block) line for line; `failure_kind` is `GiftSpendsToday { name: "bob" }` for QOH with `bob=gift:A,H`, and `ShapesLine { line: 1, block: 0 }` for `w14s2_shapes_name_refusals`' 41-character name".

### I4 [author]: §3.7's coverage table claims screens 4 and 8, but the types lack data those screens show from mr

**Location:** §3.7 *Coverage of stage 2's GUI screens* (rows "4 Dates and waits" and "8 Kits and the
Refugium page"); stub `KitView`, `TypedOutcome`.

**What is wrong.** The architect's answer (7) requires the table so that "the later GUI spec cannot
reopen the API", and §3.7 says the GUI reads results "as data, not by parsing printed lines". Two
gaps:
- Row 8 maps "each kit's contents" to `KitView` (plates, `card_mode`, `notes`, `refuges`). `KitView` has no field for:
  - the kit block's lines between its header and "  notes:": a later card's new-kit sheet (`Kit::new_kit`, `kitrun.rs:311-326`), the "  md1: …" line, "  sealed in a tamper-evident bag: …", its "bag label" and "sheet in the bag" lines, and "  card: none (… with executor <h>)";
  - the per-plate lines printed after the kits, which name the kit;
  - the closing checklist (§7.2 row 8's "handover checklist"), which stage 2 changes for executors and gift recipients.

  Today's GUI step 5 reads the sealed line, the "card: none" line and the plate lines (refugium-wallet `crates/refugium-view/src/create/kits.rs` L291-293 and its `owners`), and shows mr's closing checklist.
- Row 4 shows the Δ line (§7.2 row 4), whose band ("1 epoch ≈ 347 … 383 days", `guard::delta_duration`) has no field and no named function. Only `tip::height_band` is named.
- Also row 2: the "seeds" count is "the distinct letters of `SeatView::seed`", but `SeedForm::Hot` carries the parent's letter and not the child's, so whether the hot child counts is undecided.

**Failure scenario.** The GUI spec must either parse printed lines again, which typed results were
cut to stop, or reopen the API after the typed-results PR has merged.

**Fix (exact text).** In the stub and §3.7:
- `KitView` gains `lines: Vec<String>` ("every line of the kit's block from the line after its header to the line before "  notes:", as printed") and `plate_lines: Vec<String>` ("the plate lines printed after the kits that name this kit, in order").
- `TypedOutcome` gains `closing_checklist: Vec<String>` ("the closing checklist's lines, as printed").
- Row 4 adds "Δ's band: `mr_codec::guard::delta_duration`".
- Row 2 reads "… the distinct letters of `SeatView::seed` (`Own`, `Root`; for `Hot`, its parent's letter; the hot child is not a seed)".

If the owner prefers to keep these out of typed results, §3.7 should instead say that the GUI reads
them from `Outcome`'s printed report, and name those lines.

## Minor

- **M1 [author]** §3.7 and the stub's `Io::record_kits` say "called once, after the role checks pass and before the report's first line". The report's first line ("template, in the stored numbering: …", `app/create.rs:1773`, step 1) is printed before the roles are parsed (L1810). The only consistent point is the code's "Everything fallible in the report, before its first line" (L3891, before the epoch-axis block at L3936). Name it that way: "before the report's epoch-axis block (`create`'s 'Everything fallible in the report' point)". The tool fails closed: it is a call position, with no printed output.
- **M2 [author]** `KitView::notes` reads "each line as `create` prints it", and its form is undecided in three ways:
  - whether it keeps the four-space indent;
  - whether it is mapped by `nb.line` (create's "(typed @j)" forms);
  - whether a hidden line is the stdout placeholder "(a letter line naming a seed's word 1: printed on stderr)" or the stderr text. That part is secret-handling, so never C or I.

  Separately, `ms1_plates: Vec<char>` for a `hot` role holds the child's letter (by `Ms1Plate::letter`), while the printed plate reads "hot child <len>/<i> of seed <P>", so the GUI cannot tell the two plates apart without `SeatView`. Conditions: a GUI-only display, built later under its own spec. Decide: the text without the indent, mapped, with the placeholder; and add `KitView::hot_child_plate: Option<(char, u8, u32)>`.
- **M3 [author]** `tip::height_band` (Build impact (8)) is offered to the GUI for "any other height" (§3.7, row 4), but its value for H ≤ the tip is undecided. §6's formula then gives <early> later than <late>. Every site keeps its text for a reached height, so `mr` itself fails closed. Decide: "`height_band` of a height at or below the tip returns the tip's date twice" (or `Option`, `None`).

## Nit

- **N1 [author]** *Red by design*: "the 300 tests of the six files that read the spec". `cargo nextest list` at `118141da` gives 297 (fh_items 23, fi10_pointer 23, fi2_scan 3, fj1_proc 9, jf6_items 204, jf8_items 35).
- **N2 [author]** Build impact (5) does not name the `--shapes` help line (*Help lines* and `w14s2_help_lines` do), and its `owed-to-build` line (5) does not either.
- **N3 [author]** `design/SPEC_mr_codec_api.md` L13-15 still calls `cli_stub.rs` "compiled", which the check no longer does.
- **N4 [author]** FOLLOWUPS status lines lag their new disposition lines:
  - `api-stub-check-cli-stub-duplicates` has "Closed (…PR 119)" but Status `open`;
  - `w14-stage2-pre1013-rows-1-2-4` keeps "`open` — must-decide";
  - `w14-stage1-spec-r1-deferred-minors` and `-r4-` have "Decided" lines with an unchanged Status.
- **N5 [author]** *Tests that change* prints the probe as `python3 -I design/w14-tools/stage2probe.py d` run on "copies of `dd7cf5c7`". That path does not exist at `dd7cf5c7`. The script's own usage is `<this repo>/design/w14-tools/stage2probe.py`, run from the clone's root.

## Mandatory checks (slice S3)

1. **Create-input table.** My slice prints no holder command. Builder commands: `mr vectors --out` needs `<OUT>` (`mr vectors --help`: "--out <OUT>"), the codebase's own convention ("rerun `mr vectors --out`" in `m1_cli.rs:112`), so no finding. For the probe path, see N5. Help lines against `mr create --help` and `mr upgrade --help` (built at `118141da`): the six flags exist (or are new, `--accept-creator-cannot-spend`), their value names (`name=role:seeds`, `name=sealed|executor:helper|open`) are unchanged and parse, `upgrade`'s `--role` tail is kept, and `upgrade --delta-blocks` keeps no default (correct).
2. **Case table** (typed fields against printed data):
   - `CreatorVerdict`: Holds / Regrow / Never against seated / W-REGROW / W-LOUD-admitted, complete; refused → kits empty with `CreatorCannotSpend`.
   - `Opens`: Band / TimeLock / AfterEachDeposit / empty, complete for <when>.
   - `AloneCell`: Alone / With / Never / empty, complete.
   - `SeedForm`: Own / Root(Some) / Root(None) / Hot, complete for stage 2.
   - `FailureKind`: three kinds; the other refusals give `None` (decided).
   - Undecided cells: I3 (a) to (c), I4, M2, M3.
3. **Advice lens.** The slice has no new advice text. The help lines were followed literally: the `--role` line's forms match §5c's grammar, `--template-preset` lists the names `create` will take, and `--accept-creator-cannot-spend` matches the architect's (4) text verbatim.
4. **Run what you print.** `w14s2-runs-owed` lists 10 rows, which match the 10 rows listed "printed" in `trace-runs-rows.txt` and the 10 owed allowlist lines exactly. The 6 rows listed "not printed" (help, the name-on-card row, the three band rows, the no-role refusal) print no command. Rows of S1 and S2 are not re-audited here.
5. **Deferred minors in touched text.** Item 11's edits were checked:
   - §3's N1 split (32 … 42 refused as a horizon below 11, 43 … 63 as the reserved flag) matches pre-stage-1 `header.rs` (`6d269480^` L1256-1263: the 5 low bits are refused below 11 before the floor bit is read);
   - N2, S3 M1, S3 N1, S3 N3, S3 N4 and §11.1 item 3 are fixed as their dispositions say, and no printed text changes;
   - still-open `w14-stage1-spec-r4` S3 N2 and S3 N5, and `w14-stage1-build-r1` M1 to M3: re-graded, none now C or I (stage 2 does not edit AT21, AT28, AT29 or AT31; S3 N3's new sentence states S3 N2's two forms as intended).
6. **External protocol facts.** None in the slice.

## Verified, no finding

- *Tests that change*: 148 distinct, 45 files; tag counts d 23, b 71, k 42, t2 22 and c2 24 match the probe report (a script over L35116-35160).
- The FOLLOWUPS entries at `dd7cf5c7` that name stage 2 (8) are each dispositioned; `w14-design-r1-deferred-minors`' stage-2 and unassigned items are all decided or carried.
- Build impact (1)-(14) each have a `w14-stage2-build-impact` line.
- The quote allowlist's 10 new entries are each a row this PR's text strands (the coordinator's 0 stale).
- *Landing* is consistent with the PR 112 ruling's (a), and *Red by design: none* is consistent with the coordinator's 4336/4336.
- The c2 fixtures: `fj1_common::a2_args` (shape `multi(2,@1,@3)`) and `ax_args` (`multi(2,@1,@2)`) are the creator-free builders, and `a_args` is not, so "the shared helper that builds it" is determinable.

## Design concern (ungraded)

The architect's confirm step shows W-LOUD on screen 5, and the table maps screens 2, 4 and 5 to
`create_typed`'s fields. Those screens come before the seed sitting (row 6) that exports the keys,
and `create` requires `--keys`, so the GUI may need a keyless planning call (or placeholder keys)
for which the API spec says nothing.
