r2 s3: 0C/2I/2M/3N

# W-14 stage 2 spec (mr PR #119), review r2, slice S3: typed results and bookkeeping

Reviewer: Opus, independent, read-only at `8a433df8` (branch `spec/w14-stage2`, base `dd7cf5c7`).
Scope: API spec §3.7 and `scripts/api-stub/lib_stub.rs`; §11.2 *Tests that change*, *Red by
design*, *Landing*, *Help lines*, Build impact (1)-(14) and their `owed-to-build` lines; item 11;
the FOLLOWUPS dispositions stage 2 owns; the allowlist diffs. I found no C anywhere.

Fold accounting: of this round's 2 I / 2 M / 3 N, fold r1 (`25145c4b`, Opus xhigh) is the source
of 1 I (I-2) and 1 N (N-1). The rest are [author] (`a107f458`..`9e2c8303`, Opus xhigh).

## r1 Importants of this slice, as folded

- **S3 I1 (*Tests that change* incomplete): closed.**
  - I counted the list with a script (L35256-35304): 175 distinct tests in 49 files, tags b 95, d 23, k 42, t2 22, c2 24, p 7. That equals the preamble and the fold record.
  - Every listed test exists at this code (`cargo nextest list --run-ignored all`: 4,370 tests; 0 names missing).
  - Every F14 addition is present, and `jf3_nit_far_heights_are_not_dated` is gone.
  - b 95 = b2's 94 + `jf2_30_pre_genesis_height_one_undated`. The other grep hit, `jf8_export_impossible_tip_no_dates`, already fails b2 through its last `has(.. "(≈ ")`.
  - The ignored rows were measured.
  - I ran the p entries' new values on a mutated tree: probe p, plus F14's four gift entries in `pr39_cheapest_form`'s and `m13a_create_core`'s `PRESETS` and `m13a_common::preset_template`.
    - `pr39_coldcard_presets_and_row_ops`, `m13a_create_flag_template_preset` and `m13a_create_vec_presets_six` pass. Each gift preset mints with `Cr`'s default `alice=creator:<every letter>`, and Coldcard's operators take every gift member.
    - `m13a_create_preset_menu_privacy` fails, as it should: its new value is §7's text.
  - A broader grep for negative "≈" checks found no further b entry. `jf4_items.rs:1853`'s `!first.contains('≈')` is a scan estimate, not a height's date.
  - The other every-preset list, `corpus_m3::PRESETS`, is in `src`. No TRACE rule over it names every preset (see N-3).
- **S3 I2 (privacy note, menu descriptions): closed.**
  - §7 *Privacy* now gives one printed text whatever the run's Δ.
  - *The gift presets* gives the four descriptions and the menu order.
  - `w14s2_preset_menu` and `w14s2_delta_default` pin both.
- **S3 I3 (typed rows against the stub): closed.**
  - (a) Both rows now call `create_typed`.
  - (b) "Signs nothing" is an empty `cells`, and (c) "any time" an empty `opens`.
  - (d) `w14s2_typed_matches_print` ties the fields to the print. The variant coverage it claims holds against the fixtures: erin and frank in QGFH; HC's hot seat; QT's time lock (I measured QT's set id: 2122fba3374957bd, digest 7fe89ca120773666, exit 0); RN's relative lock.
  - That row exposes I-1 below.
- **S3 I4 (coverage of screens 4 and 8): partly closed.**
  - Row 2's `Hot` count is decided.
  - Row 4 names `guard::delta_duration` (public, `guard.rs:2657`).
  - `KitView::lines` and `TypedOutcome::closing_checklist` match the code (`kitrun.rs:273-363`; `app/create.rs:4692-4695`, "closing checklist:" then "  - <item>").
  - `KitView::plate_lines`, as worded, leaves out data that today's GUI shows: I-2.

## Important

### I-1 [author]: `RefugeView::creator` is undecided between "what this kit's block prints" and "the refuge's verdict", and the two readings disagree in every non-creator kit

**Location:**
- stub `api::typed::RefugeView::creator` ("Whether, and how, the creator can spend it");
- `CreatorVerdict::Holds` ("The creator holds a seat of it: neither text prints");
- `RefugeView`'s doc ("One refuge … as the refuges block prints it");
- §3.7 types table, `creator` row ("`CreatorVerdict::Holds` (neither text), …");
- TRACE `w14s2_typed_creator_verdict` (L7667) and `w14s2_typed_matches_print` (L7670).

**What is wrong.** W-REGROW's and W-LOUD's texts print on stderr and in the creator's kit only.
§5c L16252-16254 says "in the creator's kit, its W-REGROW or W-LOUD text", and
`w14s2_wregrow_one_root` says "no other kit holds it". Every kit carries a `RefugeView` for every
refuge. In RG1, dana's refuges block prints neither text, so §3.7's mapping "Holds (neither text)"
gives `Holds` for dana's view. But `Holds`' own doc says "the creator holds a seat of it", which is
false there, and `w14s2_typed_creator_verdict` expects `Regrow { path: 1, … }` "on RG1's" refuge
without naming a kit. `w14s2_typed_matches_print` requires every `KitView` field to equal "the
datum §3.7's types table maps it to, read from the same command's printed output", read kit by
kit.
- A builder who takes the verdict per refuge fails that row for dana's kit, and for every heir's kit and erin's in RG2, and for bob's in QMSF.
- A builder who takes it per kit passes that row, but every non-creator kit then reports `Holds` for a refuge its creator holds no seat of.

**Failure scenario.** The typed-results builder must choose, or stop. Under the per-kit reading,
the GUI reads screen 5's W-REGROW line and W-LOUD box from `RefugeView::creator`. Coverage row 2
already reads `kits[0].refuges`, so screen 5 plausibly reads `kits[0]` too. When the creator role
is not first in `--role` order (for example `--role dana=gift:B --role alice=creator`), that view is
`Holds`: the GUI shows no W-REGROW line, and no "can never spend it" mark, for a gift the creator
cannot take back. That is a wrong "who can spend" datum on the screen the warning exists for.

**Fix (exact text).**
- Stub, `RefugeView::creator`: "/// Whether, and how, the creator can spend it: the refuge's verdict, the same in every kit's `RefugeView` (W-REGROW's and W-LOUD's texts print on stderr and in the creator's kit notes only)."
- `CreatorVerdict::Holds`: "/// The creator holds a seat of it: neither text prints, on stderr or in any kit."
- §3.7 types table, `creator` row: append "; the same in every kit's `RefugeView` (the texts print on stderr and in the creator's kit only)".
- TRACE `w14s2_typed_creator_verdict`: after "`Never` on QMSF's refuge 1", add ", each in every `KitView`'s `refuges`".
- `w14s2_typed_matches_print`: after "read from the same command's printed output by §5c's forms", add "(`RefugeView::creator` from stderr's W-REGROW or W-LOUD line for that refuge, `Holds` when it has neither, and equal in every `KitView`)".

### I-2 [fold-r1]: `KitView::plate_lines` lists three line forms and leaves out the "kit <name>: …" and "for <name>'s kit: …" lines; and no typed field holds the plate lines that name no kit, which today's GUI shows

**Location:**
- stub `KitView::plate_lines`: "(`"kit <name>, …"`, `"… (kit <name>)"`, `"… (kits <names>: …)"`)";
- §3.7 types table, `plate_lines` row;
- coverage row 8 ("each kit's contents, notes and plate lines … | `KitView` (…, `plate_lines`, …)");
- F19 and F20, transcribing the architect's I4 answer.

**What is wrong.** The stdout lines after the kits (`kits.rs:2046-2210`, printed by
`kitrun.rs:365-367`, and `mk_encode_lines`) fall into two groups that the three listed forms do not
cover.

Lines that name a kit in other forms:
- "kit <name>: label the plate \"…\"" (`kits.rs:2068`, `:2111`, `:2121`);
- "kit <name>: label root <n>'s plate \"…\"" (`:2133`; printed on every root run: RG1 and RG2 are in `w14s2_typed_matches_print`);
- "kit <name>: <the two-letter-A note>" (`:2082`);
- "kit <name>: the mk1 plate of hot seat @<i>" (`:4785`);
- G12's other-rows note "kit <name>: <line>" (`:2160`);
- "for <name>'s kit: letter <L>, no passphrase" (`:2073`; for gift kits too since stage 2's item 1).

Lines that name no kit:
- "<k> kit mk1 plates + <e> extra plates" (always printed);
- each extra plate's label, placement and `mk encode` line;
- "seed <L> is in two kits: each copy is a theft target";
- the never-store line;
- the only-creator-kit line;
- the extra plates' "for seed <L>: run `mr verify …`" command.

Today's GUI reads both groups. `refugium-view/src/create/kits.rs` `owners` assigns lines beginning
"kit {k}: " to kit k (L157-158), and `read` keeps the rest as `other_lines`. `extra_plates` reads
the total line, and mr-gui shows "Plates to engrave: <total>" and an "other lines" disclosure
(`mr-gui/src/create_round.rs:1182`, `:1222-1226`). Design note §7.2 row 8 is "step 5", that screen.
So the coverage claim is false for data the GUI shows from `mr` today. Whether "kit <name>: …"
belongs to `plate_lines` is also undecided: the list of three forms reads as exhaustive.

**Failure scenario.** The GUI spec must parse `outcome`'s stdout again for these lines, which is
what typed results were added to stop (the architect's I4 answer: "narrowing the claim would send
the GUI spec straight back to that parser"), or drop the plate total and the extra-plate lines,
and with them a printed `mr verify` command. The typed-results builder meets RG1's "kit alice:
label root 1's plate …" in `w14s2_typed_matches_print` and must decide which kit's `plate_lines`
holds it.

**Fix (exact text).**
- Stub `KitView::plate_lines` doc: "/// The stdout lines printed after the kits that name this kit: each that begins "kit <name>, ", "kit <name>: " or "for <name>'s kit: ", or names it in "(kit <name>)" or "(kits <names>: one plate each)", <name> as the plate lines write it ("<name> (<role>)" for a name of two or more roles), each as printed, in order."
- `TypedOutcome` gains, after `closing_checklist`: "/// The stdout lines printed after the kits that name no kit (the extra plates' lines, "<k> kit mk1 plates + <e> extra plates", "seed <L> is in two kits: …", the never-store line, each extra plate's `mr verify` line), each as printed, in order.\n pub other_plate_lines: Vec<String>,". Fill it in `create_typed` as `closing_checklist` is filled, through the same `Io` method or a fourth one.
- §3.7:
  - the types table's `plate_lines` row takes the doc's forms;
  - add a row "| `TypedOutcome` | `other_plate_lines` | the stdout plate lines after the kits that name no kit, as printed |";
  - coverage row 8's field cell adds "`TypedOutcome::other_plate_lines`";
  - *The call* names the field.
- `w14s2_typed_matches_print`: "each `KitView`'s every field, `closing_checklist` and `other_plate_lines`, equals …".

## Minor

- **M-1 [author]: the *Typed results* rows are placed where their fixtures and their CLI comparison cannot reach.**
  - TRACE L7660 puts them in `crates/mr-codec/tests/api.rs`.
  - Their fixtures live only in mr-cli's tests: X (`p13s_items`), RN/RA (`fj2_common`), RG1/RG2 (`root_fixtures`, `fj2_common`), and HC ("the request of `api_parity::api_parity_create_hot_child`", added by fold r1). The stage-2 *File* paragraph says fixtures are "never copied".
  - Fold r1's `w14s2_typed_failure_kind` compares with "the stderr the CLI prints", and mr-codec's tests have no `mr` binary.
  - Conditions:
    - a test-placement choice, not a product point;
    - it fails closed: it does not compile, or the builder moves the rows;
    - the typed-results PR only.
  - Fix: "Rows in `crates/mr-cli/tests/w14s2_typed.rs` (beside `api_parity`), with `w14s2_cli.rs`'s fixtures".
- **M-2 [author]: `m10a_kit_creator_letters_mandatory` (t2) and its corpus vector have no stated new value for the bare form, and its TRACE row is stranded unseen.**
  - Since stage 2, `parse_role("alice=creator")` succeeds, so the test's `unwrap_err()` leg (`m10a_kits.rs:293`) has no "new text" for t2 to give.
  - `corpus_m10a`'s `m10a_refuse_role_letters_mandatory` (`t3(&["alice=creator"])`, L3377-3379), re-derived as §11.2 says, records the seat-unlisted refusal under a letters-mandatory name and trace row. `m10a_refuse_role_duplicate` (alice creator and heir) likewise records the creator-other-token refusal.
  - Its TRACE row (L738, quote "**creator**: letters mandatory", rule "creator letters mandatory") passes `trace-quote-check.py` only because §11.2 L34990 cites "Q26's "creator: letters mandatory"". I checked this with the script's normalisation: that is the one match. So Build impact (13) never re-quotes it, and its rule stays false.
  - Conditions:
    - every test passes;
    - product behaviour is decided by §5c and `w14s2_role_parse_codec`;
    - bookkeeping only.
  - Fix:
    - in the list, "`m10a_kit_creator_letters_mandatory` (t2; its bare leg asserts `parse_role("alice=creator")` is a creator with no letters, its `alice=creator:` leg takes §5c's creator text)";
    - in Build impact (13), "TRACE L738 re-quoted to §5c's creator bullet; `corpus_m10a`'s `m10a_refuse_role_letters_mandatory` case becomes `t3(&["alice=creator:"])`".

## Nit

- **N-1 [fold-r1]** §3.7 *The call*: "`mr` (`TerminalIo`) keeps both methods' default (nothing)". There are three methods since F19.
- **N-2 [author]** The six *Typed results* rows carry Phase "W14S2", the build's phase. A phase-close gate that counts the phase's TRACE rows by name (CLAUDE.md "Process gates") finds 70 rows for a build that writes 64. Build impact (13) excludes them in prose only. A distinct Phase (for example "W14S2-TR") makes the count mechanical.
- **N-3 [author]** `corpus_m3::PRESETS` ("The six template presets (spec §7 `create`, "Template presets")", `corpus_m3.rs:107-108`) stays six while §7 lists ten. No TRACE rule over it names every preset, so nothing breaks. The doc goes stale, and Build impact (9) does not say whether it gains the gift presets.

## Mandatory checks (slice S3)

1. **Create-input table.** The slice prints no holder command.
   - Builder commands:
     - `mr vectors --out <OUT>` (`--out` exists and is required; §11.2 writes it bare, as the codebase's convention does, and r1 took that as no finding);
     - `python3 -I <this repo>/design/w14-tools/stage2probe.py <probe>`, with `b2`, `p`, `c3` and the others dispatched;
     - `cargo nextest run --locked --workspace --no-fail-fast --run-ignored all`, whose flags all exist;
     - `scripts/regtest-spend/run.sh`, which exists.
   - *Help lines* against `mr create --help` and `mr upgrade --help` (built tree):
     - `--role`, `--heir-card`, `--template-preset`, `--shapes` and `--delta-blocks` exist, and their value names are unchanged: `<name=role:seeds>`, `<name=sealed|executor:helper|open>`, `<name>`, `<file>`, `<N>`.
     - `upgrade`'s `--role` keeps its tail. `upgrade --delta-blocks` has no default and gets no new line (correct).
     - `--accept-creator-cannot-spend` is listed as new.
   - TRACE `w14s2_root_letters_none_reason_first`'s five commands (the plan-r2 S3 M1 disposition): each exits 2 with the row's text, run.
2. **Case table** (typed fields against printed data). Each cell is decided except where noted.

   | Type | Cases | Decided? |
   |---|---|---|
   | `RoleKind` | six roles, `Executor` by `letters` | decided |
   | `CardModeView` | sealed, open, executor | decided |
   | `SeedForm` | `Own`, `Root(Some)`, `Root(None)`, `Hot` | decided |
   | `Opens` | `Band`, `TimeLock`, `AfterEachDeposit`, empty, joined in `<when>`'s order | decided; "a lock the tip has reached … is not named" |
   | `AloneCell` | `Alone`, `With`, `Never`, empty | decided |
   | `PathView` holders | per name (§5c L16105-16107) | decided; "(no role lists it)" gives empty holders |
   | `SeatView::holder` | `(name, role)`, `None` | decided |
   | `FailureKind` | three kinds, `None` otherwise | decided; the unknown block-key refusal is `None` (not a name/`fixed` refusal) |
   | `CreatorVerdict` | per kit or per refuge | **undecided: I-1** |
   | `plate_lines` | "kit <name>: …"; no-kit lines | **undecided: I-2** |
   | `Io::record_kits` timing | — | open as FOLLOWUPS `w14-stage2-typed-results` "Must decide (Important)" (r1 S3 M1, carried by the architect to the typed-results PR; not re-reported) |
3. **Advice lens.** I followed the help lines literally.
   - `bob=executor:H`, `dana=gift:I`, `alice=creator` and `dave=executor` match the `--role` line's forms.
   - `--heir-card`'s `executor:<helper>` works for a helper. An executor without letters is also taken, which the help does not mention; that is not wrong.
   - `--template-preset` names every preset `create` takes.
   - The slice has no other new advice text.
4. **Run what you print.**
   - `w14s2-runs-owed` (15 rows), the 15 "printed" rows of `trace-runs-rows.txt` and the 15 owed lines of `trace-runs-allowlist.txt` are the same set (checked by script).
   - The six typed rows print no command; `w14s2_typed_matches_print` is "not printed".
   - The quote allowlist's 11 new entries are all pre-existing rows this PR strands, with no `w14s2_` row among them. The exception is M-2's row, which is stranded but not caught.
5. **Deferred minors in touched text.**
   - `w14-stage2-spec-r1-deferred-minors` S3 M2 (`KitView::notes`' form): F20 added `lines` beside it. Still Minor: "each line as `create` prints it" reads literally; its secret part is never C/I.
   - S3 M3 (`height_band` at or below the tip): coverage row 4 was rewritten. Still Minor: `mr` never calls it there, and it matters to the GUI only.
   - S3 N5 is fixed by F13.
   - No other open deferred minor's text was touched in this slice. `w14-stage1-build-r1` M1-M3 are carried to stage 3 and unchanged.
   - Item 11's texts are unchanged since r1 verified them.
6. **External protocol facts.**
   - `Opens::Band.block: u32` holds any BIP-65 height (below 500,000,000).
   - `SeedForm::Root.index: u32` holds a BIP-85 index (below 2^31).
   - `AfterEachDeposit` follows §5c's BIP-68 reading (512 s units for time).
   - Nothing else in the slice.

## Verified, no finding

- **FOLLOWUPS dispositions.**
  - `w14-design-r1-deferred-minors`: every stage-2 item and every "unassigned (decide at stage 2's spec)" item is decided or carried, and each decision is in the cited section: create-advice M3, M4, M5, M9 and M10; wire W7; journey N1; trust M3 and A6 to 5a.
  - `w14-stage1-build-r1-deferred-minors`: M1-M3 go to stage 3, M4 to Build impact (12), N1 to item 11.
  - `w14-stage2-pre1013-rows-1-2-4`: each row has its running TRACE row.
  - `w14-stage1-plan-r2/r3-deferred-minors`: S3 M1 by the row above; the rest are moot.
- **Build impact (1)-(14)** each have a `w14-stage2-build-impact` line, and fold r1's (1), (3), (4), (7) and (9) additions are mirrored.
- **`w14-stage2-typed-results`** says "(6 rows)", which matches TRACE.
- **Doctests** (not run by nextest) hold no stage-2 value.
- **`flag_coverage`'s `synopses.txt`** is a stale copy already (it has no `--shapes`, `--root` or `--addendum-to`), so the new flag owes it nothing.
- **Known gaps.** "Typed results are signatures only" is now decided by §3.7 and `w14s2_typed_matches_print`, but for I-1, I-2 and the filed `record_kits` must-decide. The values "named, not given" in this slice's rows (RG1's set id, RN's display id) are read from the run's own print, so the spec determines them.

## Outside the slice (not graded, not counted; for the coordinator)

TRACE `w14s2_gift_root_plate_check_runs` (L7603, fold r1 T5) expects "for dana's kit: letter B, no
passphrase" on stderr. `kits.rs:2073` pushes it to `Kits::prints`, which `kitrun.rs:365-367` prints
on stdout. `fi7_kits::fi_kits_heir_plate_line_no_passphrase` reads the heir form from `out(&o)`, so
as built the row fails on every run. Left to S1's slice.

## Design concern (ungraded)

A W-LOUD-refused `create_typed` returns empty `kits`. So screen 5, which shows the tables beside
W-LOUD's box, needs a second call with `accept_creator_cannot_spend: true`, and keys (r1's keyless
planning-call concern). §3.7 says neither.
