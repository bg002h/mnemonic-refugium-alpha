r3 s3: 0C/1I/1M/2N

# W-14 stage 2 spec (mr PR #119), review r3 (LAST), slice S3: typed results and bookkeeping

Reviewer: Opus, independent, read-only at `39a4e746` (branch `spec/w14-stage2`, base `dd7cf5c7`).
Scope: API spec §3.7 and `scripts/api-stub/lib_stub.rs`; §11.2 *Tests that change*, *Red by
design*, *Landing*, *Help lines*, Build impact (1)-(14) and their `owed-to-build` lines; item 11;
the FOLLOWUPS dispositions stage 2 owns; the allowlist diffs. I found no C anywhere.

Fold accounting: of this round's 1 I / 1 M / 2 N, fold r2 (`67638bbb`, Opus xhigh, transcribing
architect w14s2-r2) is the source of 1 N (N-1). I-1 is [fold-r1]: the list fold r1 measured with
the author's probe. M-1 and N-2 are [author].

## r2 Importants of this slice, as folded

- **S3 I-1 (`RefugeView::creator` per kit or per refuge): closed.**
  - The stub's `creator` doc reads "the refuge's verdict, the same in every kit's `RefugeView`".
  - `Holds` reads "neither text prints, on stderr or in any kit".
  - §3.7's `creator` row ends "the same in every kit's `RefugeView` …".
  - `w14s2_typed_creator_verdict` adds "each in every `KitView`'s `refuges`".
  - `w14s2_typed_matches_print` reads `creator` from stderr's W-REGROW or W-LOUD line, "`Holds` when it has neither, and equal in every `KitView`".
  - I followed RG1 (dana's kit) and QMSF (bob's kit): each now gives the refuge's verdict.
- **S3 I-2 (`plate_lines` coverage): closed.**
  - The stub's `plate_lines` takes the five forms, with "<name> (<role>)" for a name of two or more roles.
  - `TypedOutcome::other_plate_lines` and `Io::record_other_plate_lines` exist, and `Capture` and `create_typed` fill them.
  - §3.7: the *Status* and *The call* name four methods (this also closes r2 N-1), and the types table and coverage row 8 carry the field.
  - The row compares `closing_checklist` and `other_plate_lines`.
  - Against the code:
    - the region rule matches `create.rs:4349-4377`, where `print_kits`, then `k.prints`, then the root secret lines (stderr only, `Report::take_seed_prints`), then `mk_encode_lines` print, and then `keep_old_extra_plates`, which always prints;
    - later-card chain-key lines use the same "(kit X)" / "(kits X, Y: one plate each)" forms (`chain_text::kits_named`, L678);
    - "kit mk1 plate for seat …" cannot collide with a kit named `mk1`, since the prefix needs ", " or ": ".
  - The region holds one more stdout line: N-1.

## Important

### I-1 [fold-r1] (R) *Tests that change* misses six tests that pin a substring of a text stage 2 changes inside the line: probe t2's " ~S2" suffix cannot fail them

**Class.** R: not holder-visible. It is §11.2's build bookkeeping, and its next edit is the slim
plan's tests-that-change list, as with TRACE row text. No fold is needed.

**Location.** §11.2 *Tests that change*, in three places:
- the preamble's measurement (L35199-35225: "23, 94, 42, 22, …", "175 distinct, in 49 files");
- the t2 paragraph;
- the per-file list (L35275-35323).

**What is wrong.** Probe t2 (`design/w14-tools/stage2probe.py` `probe_t2`) marks each changed
text by appending " ~S2". Most tests assert with `has(&o, …)` / `contains(…)`, a substring
match. A test that pins the old text up to a point the new text changes still contains its
needle under the probe, so it passes there. After the build it fails:
- "names no heir role" becomes "names no heir or gift role";
- "heir bob already has a card mode" becomes "bob already has a card mode";
- "…:SEEDS or NAME=helper" becomes "…|executor|gift:SEEDS, NAME=creator, …";
- "(creator, heir, cosigner or helper)" becomes "(…, executor, gift or helper)".

The probe report lists nine blind spots (`w14-stage2-probe.md` L1030), and this is not one of
them. Fold r1's P1 re-ran the same t2.

**Measured.** I built probe "t3" on a detached worktree of `39a4e746`, with its own
`CARGO_TARGET_DIR` under my scratch dir. It replaces t2's sites in place with the spec's new
texts:
- the two unknown-role texts;
- the no-creator remedy;
- the no-role refusal;
- the duplicate's text;
- the `--role`, `--heir-card`, `--template-preset` and `--shapes` help;
- the three `--heir-card` refusals and their role lists;
- the re-mint item's "an heir or gift role";
- the move's step (2);
- T6's no-role form;
- the creator's trailing-colon text.

I ran `cargo nextest run --locked --workspace --no-fail-fast` once, captured to a file: 4,336
run, 4,308 passed, 28 failed. 22 of the 28 are the list's t2 tests. **Six are on no list**:
- `jf5_items::jf5_n_heir_card_refusals_list_the_role_names` (L1070, L1076, L1086);
- `m13a_create_kits::m13a_create_role_mandatory` (L73, L83);
- `m13a_fold_r5::m13a_fold_r5_flag_value_positional_form` (L211);
- `m13b_upgrade_kits::m13b_upgrade_flag_role` (L334);
- `pr31_heir_cards::pr31_create_heir_card_refusals_in_order` (L317, L324, L347);
- `pr31_heir_cards::m13b_upgrade_flag_heir_card` (L435).

I read each assertion: each is a `has` substring of the old text, so it fails as built. A grep of
every old fragment over `crates/*/tests` (with function attribution) found the same six and no
seventh. No `m14_regtest` row holds any of the fragments.

**Failure scenario.** The slim-plan builder rewrites the listed 175 tests. Six more go red that
the spec says do not change ("none deleted unless its entry says so", Build impact (13)), and the
builder must stop and ask. Every build run hits this, so the likelihood test's condition (3)
fails. The new values are all decided by the spec, so the fix is bookkeeping only. One leg needs
naming, because the t2 paragraph's "the duplicate's text" would mislead the builder:
- `m13a_create_role_mandatory`'s last leg gives `alice=creator:A,B` and `alice=heir:C`.
- That is a creator's name with another token, not a duplicate.
- By §5c's refusal order it now prints the creator-and-another-token text.
- r2 M-2 notes the same for `m10a_kit_role_grammar`'s vector.

**Fix (exact text).**
- In the list, add (keeping file order):
  - "- `jf5_items`: `jf5_n_heir_card_refusals_list_the_role_names` (t2)."
  - In the `m13a_create_kits` line, before `m13a_create_kitnote_placement_creator_lines`: "`m13a_create_role_mandatory` (t2; its last leg, `alice=creator:A,B` with `alice=heir:C`, takes §5c's creator-and-another-token text, "role alice=heir: alice is the creator, and the creator holds no other role: give alice one `--role` value, `alice=creator:LETTERS` with every seed alice's kit holds, or `alice=creator` when alice holds no seed of this card")".
  - In the `m13a_fold_r5` line, after `m13a_fold_r5_decaying_units_unchanged (b, k)`: "`m13a_fold_r5_flag_value_positional_form` (t2)".
  - "- `m13b_upgrade_kits`: `m13b_upgrade_flag_role` (t2)."
  - "- `pr31_heir_cards`: `m13b_upgrade_flag_heir_card` (t2); `pr31_create_heir_card_refusals_in_order` (t2)."
- In the preamble, after "for `pr39_cheapest_form`'s list of the six templates, from review r1 S3 I1", add: "; and a test that pins a part of a text stage 2 changes inside the line, which t2's suffix marker leaves whole, by t2's sites changed in place to their new texts (review r3 S3 I-1: six tests)". Replace "175 distinct, in 49 files" with "181 distinct, in 52 files".
- Optionally, add to `stage2probe.py` a `t3` probe that changes t2's sites in place, so the plan's gate can re-run it. The site list is above. The probe's `RoleLettersMandatory` line changes text only: the bare creator is still refused.

## Minor

- **M-1 [author] (T)** `FailureKind::ShapesLine`'s scope is undecided for the file's two twice-in-a-block refusals.
  - The stub and §3.7 say "a `--shapes` `name` or `fixed` refusal".
  - §7 *Refuge names and FIXED* gives `name` and `fixed` given twice in one block the file's generic "`name` is given twice in the block" / "`fixed` is given twice in the block" (`shapes.rs:125`, the same `at_line` form).
  - So whether those runs return `Some(ShapesLine { … })` or `None` is the typed-results builder's choice. No `w14s2_typed_*` row reaches it.
  - Conditions:
    1. a hand-written `--shapes` file that repeats `name` or `fixed` in a block (the GUI writes one line per key);
    2. a `create_typed` caller, which is the GUI only.
  - It fails closed: the outcome is the refusal either way.
  - Fix: "`ShapesLine`: a refusal of a `name` or `fixed` line (§7 *Refuge names and FIXED*'s texts and a second `name` or `fixed` line in one block); `None` for any other `--shapes` refusal".

## Nit

- **N-1 [fold-r2]** The doc of `TypedOutcome::other_plate_lines` lists the region's no-kit lines in a parenthesis that reads as complete, but omits "`--heir-holds-hot-path` hands the hot path to heir <name>".
  - That line is printed on stdout inside the region, after `k.prints` and before `mk_encode_lines` (`kitrun.rs:376-381`), so the complement rule puts it there.
  - The definition decides it, but the list could add "the `--heir-holds-hot-path` hand-over lines".
- **N-2 [author]** FOLLOWUPS `w14-stage2-typed-results` **What** lists `api::typed`'s types without `RoleKind` and `CardModeView`, which the stub has. Its "as `scripts/api-stub/lib_stub.rs` gives them" covers them.

## Mandatory checks (slice S3)

1. **Create-input table.** The slice prints no holder command.
   - Builder commands:
     - `mr vectors --out <OUT>` (built tree: `--out` exists and is required; `--network` is optional);
     - `python3 -I <this repo>/design/w14-tools/stage2probe.py <probe>`, which dispatches `d`, `b2`, `k`, `t2`, `c2`, `c3` and `p`;
     - `MR_REQUIRE_BITCOIND=1 MR_BITCOIN_BIN=<dir> cargo nextest run --locked --workspace --no-fail-fast --run-ignored all`, whose flags all exist.
   - *Help lines* against `mr create --help` and `mr upgrade --help` (built tree):
     - the old forms the spec replaces are exactly today's;
     - the value names are unchanged;
     - `upgrade --delta-blocks` has no default and gets no line;
     - `--accept-creator-cannot-spend` is new on both verbs.
2. **Case table** (typed fields against the printed data). Each cell is decided except where noted.

   | Type / field | Cases | Decided? |
   |---|---|---|
   | `KitView::name`, `role` | six roles; `Executor { letters }`; a name of two roles gives two kits, `name` bare | decided |
   | `ms1_plates` | a role listing `hot` | open as r1 S3 M2 (deferred; text untouched since) |
   | `lines` | between the header and "  notes:" | decided; matches `kitrun.rs:273-343` |
   | `plate_lines` / `other_plate_lines` | five forms; two-role names; later-card chain-key lines; refused run (no region) | decided (N-1) |
   | `closing_checklist` | items as printed ("  - …"); none | decided |
   | `PathView::who` | one seat; every seat; any m; required + r; else (XG's two groups) | decided (§5c L16262-16281) |
   | `PathView::seats` holders | per name; "no role lists it" gives empty | decided |
   | `Opens` | band; time lock; relative; reached lock; none ("any time") | decided; a band past 9999 gives both strings "after the year 9999" |
   | `SeatView` | one row per (seat, holder); unlisted hot seat gives `None` | decided |
   | `AloneRow` / `NeedsLine` | signs nothing (empty cells); alone; with; never; held and from_roots | decided |
   | `CreatorVerdict` | creator seated; W-REGROW (one or two roots); W-LOUD admitted; each kit | decided (r2 I-1 closed) |
   | `FailureKind` | W-LOUD; G12; `name`/`fixed` refusals; unknown key and every other refusal give `None` | decided but for M-1 |
   | `Io::record_kits` timing | — | open as FOLLOWUPS `w14-stage2-typed-results` "Must decide (Important)" (not re-reported) |
3. **Advice lens.** I followed the help lines literally.
   - `bob=gift:H`, `alice=creator`, `dave=executor`, `carol=helper`, and `bob=heir:D` with `bob=gift:K`, each match the `--role` line and §5c.
   - `--heir-card dana=executor:frank` with `frank=executor` matches §5c open point (f).
   - `--template-preset` names every preset §7 lists.
   - `--shapes` names `name` and `fixed`.
   - `--accept-creator-cannot-spend`'s line states W-LOUD's case.
   - No other advice text is in this slice.
4. **Run what you print.**
   - `w14s2-runs-owed`, the "printed" `w14s2_` entries of `trace-runs-rows.txt` and the owed lines of `trace-runs-allowlist.txt` are the same 15 rows, each once in TRACE (checked by script).
   - The six *Typed results* rows print no command.
   - Fold r2's new rows `w14s2_gift_hot_child_note` and `w14s2_refuges_block_who_forms` pin note texts, not commands.
5. **Deferred minors in touched text.**
   - Fold r2 touched §3.7, the stub's `KitView`, `RefugeView` and `TypedOutcome` docs, and the typed rows.
   - r1 S3 M2 (`notes` form; `ms1_plates` for `hot`) and r1 S3 M3 (`height_band` at or below the tip): their texts are unchanged. Both stay M.
   - r2 S3 M-1 (the typed rows' file): the placement sentence is unchanged. It stays M.
   - r2 S3 M-2 (`m10a_kit_creator_letters_mandatory`): unchanged, and I-1's fix names the same class for `m13a_create_role_mandatory`. It stays M.
   - r2 S3 N-2 and N-3 stay N.
   - None is now C or I.
6. **External protocol facts.**
   - `Opens::Band.block: u32` holds any BIP-65 height.
   - `SeedForm::Root.index: u32` holds any BIP-85 index (< 2^31).
   - `AfterEachDeposit` follows §5c's BIP-68 reading (v · 512 s).
   - Nothing else is in this slice.

## Verified, no finding

- **Strand check of the quote allowlist.** I scripted it with `trace-quote-check.py`'s own normalisation: rows outside stage 2 whose base match lay in text this PR deleted, yet still match at head.
  - 13 rows qualify.
  - 11 are reflows or the old text kept beside the new ("before it, …").
  - One is `m10a_kit_creator_letters_mandatory` (r2 M-2, deferred).
  - One is `jf5_n_heir_card_refusals_list_the_role_names`: its quote "names no heir role" now matches only §5c's "before it" record, and its test is I-1's.
  - The 11 new allowlist entries are rows this PR strands, and none is a `w14s2_` row.
- **Item 11.**
  - §3's reserved-flag reading checked against a pre-stage-1 decoder (`2924b526` `header.rs:1256-1263`): horizon < 11 is refused before the floor flag, so 32 … 42 is refused as below 11 and 43 … 63 as the reserved flag.
  - §11.1 item 3's pointer exception matches whole-diff r1 N1's two procedures.
- **Build impact (1)-(14)** and FOLLOWUPS `w14-stage2-build-impact` (1)-(14) agree, fold r2's (1) and (6) additions included. `paths::Quorum` exists (`paths.rs:1126`).
- **FOLLOWUPS dispositions.** Every item stage 2 owns is decided or carried, with its reason:
  - `w14-design-r1-deferred-minors`, both its stage-2 items and its "unassigned (decide at stage 2's spec)" items;
  - `w14-stage1-build-r1` (M1-M3 to stage 3, M4 to Build impact (12), N1 to item 11);
  - `w14-stage2-pre1013-rows-1-2-4` (each row's TRACE row exists, once);
  - `w14-stage1-plan-r2/r3`;
  - `w14-s2-helper-gui-label`;
  - `api-stub-check-cli-stub-duplicates`.
- ***Tests that change*, the rest.**
  - The list holds 175 distinct names in 49 files, with tags d 23, b 95, k 42, t2 22, c2 24, p 7. That equals the preamble's measurement.
  - The c2 tests all build with `fj1_common` (p13s_items included).
  - Only the in-place probe of I-1 changes the count.
- ***Red by design*, *Landing*.** Consistent with the coordinator's run at fold r2 and with spec PR 112's landing ruling. The spec-copied pages (`root_procedures.in`, `fold_j_pages.in`) hold no stage-2 text.
- **mr-gui.** It links mr-codec at a pinned git rev (refugium-wallet `Cargo.toml` L45), so the stage-2 build does not change today's GUI.

## Design concern (ungraded)

Every *Tests that change* measurement since the author's has used suffix markers for texts. A
gate that re-runs an in-place probe of the changed texts, as the plan's step, would make the
list's completeness a command.
