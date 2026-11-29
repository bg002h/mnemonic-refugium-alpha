# Build plan: W-14 stage 2 (roles, refuges and timelocks), mr, slim

**What this is.** The build plan for spec §11.2, "Stage 2: roles,
refuges and timelocks" (`design/SPEC_refugium_mr1.md` L34968), its items
1 to 11 and 15, the sections they edit (§4 P; §5c *Kits by role*, *One
person, several roles*, *A refuge the creator holds no seat of*, *The
refuges in the kit notes*, *Heir card modes*, *A kit that holds no mk1
plate*, *Extra plates*, *Role grammar and refusal order*, T6; §5e; §5f
*Kit notes*; §6 *Dates are estimates*, *Δ as a duration*, *Unengraved
sets*; §7 `create`, *Refuge names and FIXED*, *Template presets*, *The
gift presets*, *Privacy*, *Siblings*, `upgrade`), the stage's provisional
erratum (E61 until step 0 renumbers it), and TRACE section "W-14, stage 2:
roles, refuges and timelocks (spec)" above its *Typed results* sub-block.
It is the second **slim** plan (RULES "Amended", 2026-10-28; the first is
mr-batch-3's, `design/PLAN_build_batch-3.md` on `plan/batch-3`): it gives
the step order, the RED rows with their expected output and mutant, the
tests that change, the coverage map and the gate. It carries **no code**:
the builder (Sonnet, xhigh) writes the code with its own judgement and
**stops and asks** on any product point the spec does not decide (§11).
The spec is normative: where this plan and the spec disagree, this plan is
wrong.

**Status.** Written against spec PR #119's frozen head `38410399`
(branch `spec/w14-stage2`, held, never rebased; frozen by rule (L) after
the scoped review) plus this branch's rule (L) bookkeeping commit
`f15d02c1` (architect w14s2-r3's MD-1, w14s2-freeze's MD-3 and MD-4 and
the scoped review's minors, applied byte-exact), on branch
`plan/w14-stage2`. Every spec line, TRACE row, test, path and function
this plan names was resolved there (author report
`design/agent-reports/w14-stage2-plan-author.md`). The build starts after
mr-batch-3's build merges (§12) and this plan's review closes at 0
Critical / 0 Important.

**Not this plan's: typed-results PR.** API spec §3.7
(`design/SPEC_mr_codec_api.md`), `scripts/api-stub/lib_stub.rs` and
TRACE's *Typed results* sub-block (6 rows) are built by their own PR after
this build merges, before the stage 2 GUI plan (§11.2 Build impact (14);
FOLLOWUPS `w14-stage2-typed-results`).

**Notation.** «…» is text copied from the spec or TRACE (the gate, §10
step 12, checks that each occurs there). "…" is text this plan's author
wrote or measured at `f15d02c1` (`mr 0.1.0-dev (f15d02c1)`, whose code is
`dd7cf5c7`'s), or a name. Fixture names (Q, A, H, K0, K1, QOH, QOHG, QGF,
QGFH, QSG, QSGF, QSGA, QMS, QMSF, QMS3, QOHA, QT, HC, X, Y, YD, TS, YE,
YDE, XQ, XG, RN, RA, RG1, RG1E, RG2, RG3, GH, U1) are TRACE's (section
"W-14, stage 2", *Fixtures*, L7503-L7600). A TRACE row's Rule cell is its
whole expected output; this plan quotes the decisive lines. Spec lines
are at `f15d02c1`.

## 1. Scope, base and inputs

- **Items.** §11.2 *Build impact* (1) to (15), each a line of FOLLOWUPS
  `w14-stage2-build-impact` (`owed-to-build`; (11) owes nothing, (14) is
  the typed-results PR's); FOLLOWUPS `w14s2-runs-owed` (17 rows);
  `w14-stage2-spec-r3-must-decides` MD-1 to MD-4 (MD-1, MD-3 (a) and (b),
  MD-4 are in the spec and TRACE since `f15d02c1`; MD-3 (c)'s probe is
  gate step 16); every open `deferred-minor` stage 2 carries, pre-answered
  in §3. §8 maps each to the step that closes it.
- **Base.** Branch `build/w14-stage2`, cut from `origin/master` after
  mr-batch-3's build PR merges, with this branch merged in (step 0);
  worktree `/scratch/code/shibboleth/mr-w14s2-build` (never under `/tmp`);
  target `CARGO_TARGET_DIR=/scratch/cache/w14-stage2-build-target`. Any
  scratch or mutated worktree (a mutant run, a measurement) gets its own
  target dir under `/scratch/cache`, removed after with `rm -r --` on its
  exact path. The build PR targets master and is never rebased.
- **The base's suite** (measured at this plan's head, gate step 2, §10):
  every test passes; none is red by design (§11.2 *Red by design*: none).
- **Toolchain.** As batch 3's plan §1: `/usr/bin/cargo` ignores
  `rust-toolchain.toml` (1.85.0), so every cargo command runs with
  `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH`
  and `cargo clippy --version` prints "clippy 0.1.85 (4d91de4e48
  2025-02-17)"; the gate sets both, and `MR_REQUIRE_TOOLS=1`,
  `MR_REQUIRE_SHELLS=fish,zsh` and `CARGO_TERM_COLOR=never`. Never
  `--release`. Bitcoin Core for the `m14_regtest` rows: the nix Core
  31.1 at `/nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin`
  (gate step 15's default). `/usr/bin/bitcoind` and
  `/usr/local/bin/bitcoind` are both Bitcoin Satellite v0.2.4 on this
  machine (measured: same file size and date), which every Core row
  refuses (papercuts 2026-10-07).
- **No wire change, no dependency change, no CI file change.** A card
  whose inputs keep their Δ keeps its bytes, set id and digest; a preset
  run without `--delta-blocks` makes another card (item 7, tag d).
  `crates/mr-cli/tests/synopses.txt` is not edited: stage 1 left
  `--root-letters` and `--grown` out of it, and `flag_coverage` reads a
  flag there as owing an `m<phase>_<verb>_flag_<flag>` row, which TRACE's
  `w14s2_` names are not.
- **New files.** `crates/mr-cli/tests/w14s2_cli.rs` with its
  `#[path = "w14s2_cli.rs"] mod w14s2_cli;` line in
  `crates/mr-cli/tests/all.rs`, and `crates/mr-codec/tests/w14s2_codec.rs`
  with `#[path = "w14s2_codec.rs"] mod w14s2_codec;` in
  `crates/mr-codec/tests/all.rs` (step 1; `every_test_file_is_listed`
  in each crate). Every new row's test is in one of them (codec rows:
  `w14s2_height_band_codec`, `w14s2_role_parse_codec` and the plan row
  `w14s2_gift_kit_notes_heir_forms_codec`). Their fixtures are functions
  of the file, built with `fj1_common`, `fj2_common`, `root_fixtures`,
  `m13a_common`, `m13b_common` and `p13s_items.rs`' helpers (`s1_x`,
  `s1_y`, `s1_e`, `s1_create`, `s1_keys`, `s1_roles`, `s1_rec`,
  `s1_ms1` and the rest), made `pub(crate)` where private, never copied
  (TRACE *File*). An md1 (U1) is made in process by
  `fh_items::md_encode_in_process`, as `p13s_items.rs`' U is.
- **Test seams.** Every CLI row runs the `mr` binary of this build
  through the existing helpers (`fj1_common::run`, `m11_common::mr`,
  `m13a_common::run_with_stdin` for a root on stdin, `m13b_common::Up::run`);
  every `mk encode` and `md encode` a row runs is computed in process
  (`fj1_common::plate_of`, `fh_items::md_encode_in_process`); every `mr
  child` a row follows is the built `mr`; no row reaches a node, a network
  or an installed `mk` or `md`. Fixtures only as TRACE builds them.

## 2. Decisions this plan makes (process only; none is a product point)

- **D1. Step order.** Items 7 and 8 (Δ and the band) first, then items 1
  and 2 (the tokens and several roles: one parser), item 6 (the refuges
  block and tables), item 4 (the creator-free refuge), item 9 (the gift
  presets), item 3 (`--heir-card` for a gift, the no-mk1-plate forms),
  item 5 (`name` and `fixed`) and item 15 (review r3's fixes), each a
  step (§4). Item 6 precedes item 4 because §5c puts the kit-notes copies
  of W-REGROW and W-LOUD «right after that refuge's alone-spend table»;
  items 4 and 9 precede item 3 because the gift fixtures (QGF, QSG, RG1)
  need a bare creator and a gift preset. Item 10 is no step of its own:
  every step builds its item for `create` and `upgrade` alike (the shared
  role parser and kit builder; `upgrade`'s flag in step 4).
- **D2. A row sits in the first step where everything it asserts on
  exists** (§5's step for each). A row may therefore assert on code an
  earlier step built (step 5's rows on items 1, 2, 4 and 6 through the
  gift fixtures); a row that fails at its RED for a reason outside its
  step's item is fixed in that step's GREEN, and the GREEN message names
  it.
- **D3. The plan's rows** (eleven, §5 "plan" rows: each covers a spec
  sentence no TRACE row asks, five of them deferred minors' own fix
  rows) go into TRACE's "W-14, stage 2" section after its row
  `w14s2_root_letters_none_reason_first`, above *Typed results*, in step
  order, in the RED commit of their step, as batch 3's plan rows did:
  Spec §, Line (the spec line holding the quote), Quote, Kind and Gate as
  §5 gives them, Phase W14S2, the Rule cell this plan's expected output.
  None but `w14s2_wloud_wregrow_mixed_order` and
  `w14s2_gift_later_no_plate_check_runs` is about a printed command
  (listed `["w14s2_wloud_wregrow_mixed_order", "printed"]` in
  `scripts/trace-runs-rows.txt` in RED 4; its test follows the W-REGROW
  command it pins; and `["w14s2_gift_later_no_plate_check_runs",
  "printed"]` there in RED 6, its test running the heir plate check it
  pins); any other plan row `trace-runs-check.py` then
  reports UNLISTED gets the `["<row>", "not printed"]` line the report
  gives in `scripts/trace-runs-rows.txt`, and any other report on a plan
  row is a stop.
- **D4. A new API a RED row calls is added in the RED commit with a
  wrong body**, so the RED compiles and fails only where §5 says:
  `tip::height_band` (returning today's 9-minute `height_date` as both
  edges), the `Role` variants `Executor` and `Gift` (their `token` and
  `text` arms; `parse_role` still refusing both tokens). An exhaustive
  `match` that a new variant reaches gets an arm with today's behaviour
  in the RED. A signature change a test that changes calls moves with
  the signature, as batch 3's D3.
- **D5. Goldens, in their own commit `w14-stage2 golden <n>` between RED
  <n> and GREEN <n>**, so a guard is red until its GREEN proves the code
  prints the golden:
  - the fold J bases (`crates/mr-cli/tests/fj1_base/runs.json`,
    `cards.json`, `fj2_base/runs.json`) and the text snapshots
    (`crates/mr-cli/tests/snapshots/*.snap` and `*.txt`) are edited in
    place, each changed line taking its new text and each new line
    inserted where §5c puts it (Build impact (13)): tag b's dates computed
    by §6's formula outside the code (a `python3 -I -c` of the tip and H,
    never `tip::height_band`); tag k's block and tables from §5c's forms;
    t2's texts from §5c; tag d's values (set ids, strings, addresses,
    figures of a preset card made without `--delta-blocks`) each the value
    today's `mr` prints for the same command with `--delta-blocks 52560`,
    the Δ lines aside;
  - `crates/mr-cli/tests/fj3_base/kits.json`'s hashes are recomputed from
    the GREEN's outputs (the GREEN's code in the working tree, not yet
    committed), each checked as batch 2's D4 did: the output with the
    step's changed lines put back to the base text hashes to the base
    value (a scratch test, not committed); no guard code changes;
  - the committed corpus (`crates/mr-codec/tests/vectors/`) is re-derived
    with `mr vectors --out` from the GREEN's code, its `git diff --stat`
    in the golden commit's message, and every changed vector explained by
    the step's item (at steps 1, 2, 3 and 4 only; a corpus change at any
    other step is a stop).
  A golden commit changes golden files only (`git diff --stat` in its
  message); it is skipped at a step whose tests touch no golden.
- **D6. Commit shape per step:** `w14-stage2 RED <n>: …` (the step's
  rows, the tests that change at that step, the step's TRACE re-quotes and
  list edits, D4's stubs), `w14-stage2 golden <n>: …` (D5), then
  `w14-stage2 GREEN <n>: …` (the code, and each FOLLOWUPS line the step
  closes set to `closed (GREEN <n>)`). A test that changes at several steps
  (§6) is edited in each of their REDs, each time to the value that step
  gives it. The RED commit that writes a row's test drops its owed `"test
  not found"` line from `scripts/trace-runs-allowlist.txt` (§9). Step 10
  writes every GREEN's sha into FOLLOWUPS.
- **D7. Compile-only edits are not tests that change.** A test that only
  builds a `guard::Unengraved { … }` literal (mr-cli
  `fi8_checklist::unengraved`, mr-codec `m9_guard::unengraved`,
  `pr41_build::pr41_placeholder_unengraved_cosigner`, mr-codec
  `jf_items::jf9_unengraved_verify_lines_name_card`) gains each field a
  step adds with the value that keeps its text (MD-3 (b)); a test whose
  `match` on `Role` gains an arm likewise. Their expected texts do not
  change; `jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each`
  is the exception MD-3 names (a one-seed card, tag r3, step 8).
- **D8. The plan's re-quotes.** Each of spec PR 119's 11 entries in
  `scripts/trace-quote-allowlist.txt` is dropped by the RED commit of the
  step that owns its text, its TRACE row's Quote cell taking the new quote
  §4 gives (verified to occur at `f15d02c1` under the checker's
  normalisation) and its Line cell the spec line holding it.

## 3. Pre-answered for the builder (do not stop on these)

Each open `deferred-minor` item stage 2 carries is **not this build**,
except where a step rewrites its text: there the builder prints that text
as the spec gives it and does nothing more for the item.

| Entry | Item | Here |
|---|---|---|
| `w14-stage2-spec-r1-deferred-minors` | S1 M-1 (a mixed card's stderr order) | step 4: decided, MD-P1 (§11): plan row `w14s2_wloud_wregrow_mixed_order` |
| | S1 M-2 (S(creator) on a new-root successor) | step 4: §5e calls a new-root successor «that root's first card», so S(creator) takes its seats by the first-card clause (the mask of a root given with `--root -`) |
| | S1 M-3 (no W-REGROW row on a successor), M-6 (AT21, `root_fills`), M-10, M-11, M-12, N-1, N-2, N-4, N-5, N-6 | not this build |
| | S1 M-4 (G16 beside W-REGROW) | step 5 prints G16 as the spec gives it |
| | S1 M-5 (G12's `--seat-map` tail) | step 2 prints the tail as §5c gives it ("gift <name>'s"; the rest the heir's): plan row `w14s2_gift_spends_today_seat_map_tail` |
| | S1 M-7 (an executor with letters in a kind-keyed text that prints the role word) | step 2: the co-signer's text as written |
| | S1 M-8 (AT52 in a name's own other kit) | step 2: AT52 as §5f gives it |
| | S1 M-9 (two bags of one name: `<NAME>_PLATES`) | step 6: the line names the kit «"<name> (<role>)"»; `<NAME>` stays the name's capitals (no new placeholder) |
| | S1 M-13 (the names list's order) | step 6: as TRACE `w14s2_heir_card_gift_modes` gives it («each name once, in `--role` order») |
| | S1 N-3 (the duplicate's <role> for a co-signer) | step 2: decided, MD-P2 (§11): the token; plan row `w14s2_role_multi_duplicate_cosigner_token` |
| | S2 M1 (the reorder hand-out refusal line) | not a site of the table: its date stays (Build impact (8): `tip::height_date` stays for any reader the table does not name) |
| | S2 M7 (§6's other-height form) | the site table governs (§6 «The sites and their new texts are §11.2's *The date band, site by site*»; architect w14s2-r3 on r3 S2 M-5) |
| | S2 M8, M9, M11, N1, N3, N4 | not this build |
| | S2 M10 (an alone-spend cell with no value) | not reachable in stage 2 (every seat is held: §5c refuses a seat and a hot parent no role lists); a run that reaches one is a stop |
| | S2 N2 (site 9 is `set_end_warning`) | step 1: site 9 as the table gives it |
| | S3 M2, M3, N1-N5 | not this build (typed-results PR; N5 is spec text) |
| `w14-stage2-spec-r2-deferred-minors` | S1 M-1 (the bag-serial line at a bare creator), M-2 (AT72 at a bare creator), M-3 (T20), M-4 (the cheap hot wallet note), M-5 (the no-kit-holds-seed remedy), N-1 | not this build |
| | S1 M-6 (T10's `upgrade` leg, the executor note's commands not run) | not this build |
| | S2 M-1 (the suggestion line reads shape 0) | step 1: `off_suggestion` as built (§4 P: «as built, `off_suggestion`») |
| | S2 M-2 (`w14s2_carry_over_no_names`' command lacks inputs) | step 7: the row's command takes the reviewer's fix (§5) |
| | S2 M-3 (the privacy note's second mark), N-1, N-2 | not this build; step 5 prints §7's privacy text |
| | S3 M-1, M-2 (`m10a_kit_creator_letters_mandatory`), N-2, N-3 | M-2: step 4, §6 note 3; the rest not this build (typed-results PR) |
| `w14-stage2-spec-r3-deferred-minors` | S1 M-1 (three texts no row pins) | plan row `w14s2_gift_kit_notes_heir_forms_codec` (two texts, step 2); the third, «(the run declares no heir or gift role)», is `jf5_n_heir_card_refusals_list_the_role_names`' new value (step 6) |
| | S1 M-2 (an executor without letters' hot child note) | plan row `w14s2_executor_hot_child_note` (step 2) |
| | S1 M-3, S2 M-1, S2 M-2 | decided for the builder by the architect (that entry's *Decided for the builder*): steps 4, 7 and 5 follow it |
| | S1 N-1 ("<name> (<role>)" for a co-signer) | steps 2 and 6: the kit's own role as its header prints it (`Role::text`, «`kit carol (executor):`»'s form: "co-signer") |
| | S2 M-3 (three refuges-block forms no row reaches), M-5, N-1, N-2 | not this build; step 3 prints the forms as §5c gives them |
| | S3 M-1, N-1, N-2 | not this build (typed-results PR) |
| | scoped M-1 (the words prefix before an extras item without `--seeds`) | step 8: decided for the builder (architect w14s2-freeze): no prefix before such an item |
| | scoped M-2 | closed by MD-3 (b) (spec text since `f15d02c1`) |
| | scoped N-1 | not this build |
| `w14-stage1-build-r1-deferred-minors` | M1, M2, M3 (carried to stage 3) | not this build |
| | M4 (the toolkit chapter's stage 1 gaps) | step 9 (Build impact (12)) |
| | N1 | item 11: no code |
| `w14-design-r1-deferred-minors` (stage 2's items) | create-advice M3, M4, M5 (its stage-2 part), M9 (stage 2's commands), M10; wire W7; journey N1 | decided by the spec: built by steps 2, 3, 5 and 6 as §11.2 *Deferred items this stage owns* says |
| | create-advice M5's `--grown`/`--no-plate` part; trust M3; A6 | not this build (stage 5a) |
| `w14-stage1-plan-r2-deferred-minors` | S3 M1 (the `none` reason's precedence) | row `w14s2_root_letters_none_reason_first` (step 1, a pin) |
| | the other items | moot (whole-diff r1 §6) |
| `w14-stage1-plan-r3-deferred-minors` | every item | moot (plan text) |
| `w14-stage2-plan-r1-deferred-minors` | every item but S1 M-6 (S1 M-1 to M-5, N-1, N-2; S2 M-1 to M-6, N-1 to N-3) | not this build |
| | S1 M-6 (step 0 does not re-measure §11.2's list) | closed by plan fold r2 (r2 S1 I-2): step 0's re-measure and §6's batch-3 list |
| `w14-stage2-plan-r2-deferred-minors` | every item (S1 M-1, M-2, N-1; S2 M-1, M-2, N-1 to N-3) | not this build |

## 4. Steps

Every step: write the RED commit and run the gate (§10) once; the step's
new rows fail for the reason §5 gives (paste each failing assertion's
first line), and every other test passes except the step's tests that
change (§6), which fail. Then golden <n> (D5) where the step's tests
touch a golden, then the GREEN: every test passes, and for each of the
step's rows the builder applies its mutant (§5) to the code, runs that
row by exact name (`cargo nextest run --locked -E
'test(/(^|::)<row>$/)'`), shows it FAIL, and reverts; the GREEN commit
message carries the gate's summary line and one line per mutant. The gate
exits 3 ("only owed items outstanding") after GREENs 1 to 3. From GREEN
4, which adds `--accept-creator-cannot-spend` to `mr create` and `mr
upgrade`, step 14 FAILs against the pinned chapter by design until step 9
(as CI's `manual-mr` job is red on the build PR until the landing, §11.2
*Landing*). After GREENs 4 to 8 the gate exits 1 with step 14 its only
FAIL. That step's log `toolkit-lint.log` then holds exactly two lines
beginning "[lint] FAIL: ", "flag --accept-creator-cannot-spend for `mr
create` is not documented in its section of 45-mr.md" and the same for
`mr upgrade` (then its last line "[lint] FAILED"); any other FAIL is a
stop. Every other step reads as before: 3 OWED and 10 OWED after GREENs
4 to 7, nothing OWED after GREEN 8. Step 9's run and step 10's run set
`TOOLKIT_LINT_REV=<toolkit branch head>` and exit 0. Gate steps 3 and 10
are the only OWED steps; step 16 is SKIP once crates/ moves.

### Step 0: worktree, merge, renumber, re-check

- `git fetch origin`; mr-batch-3's build PR has merged (`git log
  origin/master` shows it), else stop. `git worktree add -b
  build/w14-stage2 /scratch/code/shibboleth/mr-w14s2-build origin/master`.
- `git merge-tree --write-tree origin/master origin/plan/w14-stage2`
  first. Measured with `origin/master` = `a0866aa3` (batch 3's merge)
  and this plan's head, it conflicts in 7 files, each in one block:
  `design/FOLLOWUPS.md`, `design/SPEC_ERRATA_mr_v0_1.md` (both "## E61"
  sections), `design/SPEC_refugium_mr1.md` (the two preamble pointers),
  `design/TRACE_mr_v0_1.md` (the two spec sections),
  `design/WORDING_REVIEW.md`, `scripts/trace-runs-allowlist.txt` and
  `scripts/trace-runs-rows.txt`. (Against `8b05791f`, batch 3's GREEN
  2, it also conflicted in `scripts/trace-quote-allowlist.txt`; that
  file now merges clean, its 11 new entries among master's in name
  order.)
- Merge with `git -c rerere.enabled=false -c merge.conflictStyle=diff3
  merge --no-ff origin/plan/w14-stage2` (never rebase; the diff3 style
  is part of the command, because git's default style moves a line both
  sides share, such as a separator, out of the block). Resolve each
  block by deleting its four marker lines (`<<<<<<< HEAD`,
  `||||||| <sha>`, `=======` and `>>>>>>> origin/plan/w14-stage2`) and
  nothing else, so that master's side stays and this branch's side
  follows it, each byte-unchanged. Six of the seven blocks hold no
  merge-base line (both sides appended at one place). The exception is
  `design/FOLLOWUPS.md`. Its block holds one merge-base line,
  "- **Tier:** `v0.1-blocker` (if graded Important)" (the last line of
  `mr-batch-3-extra-plate-value-later-card` before batch 3 closed that
  entry in place), and this branch's side opens with the same line.
  Delete that line in both places, so that master's last entry
  (`mr-batch-3-toolkit-pdf-fix-deferred-minors`) keeps its own
  "- **Status:** `deferred-minor`" and "- **Tier:** `v0.1-nice-to-have`",
  and this branch's entries follow it from the blank line before
  "### `w14-stage2-build-impact`". Then `git add` the seven files. A
  conflict of any other shape, or in any other file, is a stop. Two
  checks, both of which must hold. First, `diff <(git diff -U0
  origin/master | grep '^[-+]' | grep -v '^\(+++\|---\) ' | sort)
  <(git diff -U0 $(git merge-base origin/master origin/plan/w14-stage2)
  origin/plan/w14-stage2 | grep '^[-+]' | grep -v '^\(+++\|---\) ' |
  sort)` prints nothing: the merged tree differs from master by exactly
  this branch's own changes, so nothing is dropped or doubled and
  master's statuses and tiers are kept. Second, `git diff origin/master
  -- design/FOLLOWUPS.md | grep '^-' | grep -v '^--- '` prints one line,
  "-- **Owning phase:** W-14 stage 2 spec." (this branch's own rewrite
  in `w14-stage1-build-r1-deferred-minors`).
- **Renumber the provisional erratum** (§11.2 *Landing*): N is one more
  than the highest `## E<n>` heading of `design/SPEC_ERRATA_mr_v0_1.md`
  on `origin/master`: N = 62 (batch 3's E61 is the highest on
  `a0866aa3`). In `design/SPEC_refugium_mr1.md`,
  `design/SPEC_ERRATA_mr_v0_1.md` and `design/FOLLOWUPS.md` only, every
  line that `git diff origin/master -- <file>` adds (the working tree:
  the merge resolved, not yet committed) and that holds "E61" has "E61"
  replaced by "E<N>" (one mechanical `sed` over those line numbers;
  TRACE, WORDING_REVIEW and the API spec name none): 26, 1 and 4 lines
  (measured on the merge at `a0866aa3`, and at this plan's head by `git
  diff dd7cf5c7 HEAD -- <file> | grep '^+' | grep -c E61`), and master's
  own E61 count in each file (13, 1 and 2) unchanged; any other count is
  a stop. `python3 -I scripts/trace-quote-check.py` and
  `trace-runs-check.py` exit 0. Commit `w14-stage2: merge master;
  renumber the stage's erratum E61 to E<N>`.
- The spec has not moved: `git diff origin/plan/w14-stage2 HEAD --
  design/SPEC_refugium_mr1.md` shows only master's batch 3 hunks and the
  renumbered lines; md-codec in `Cargo.lock` is rev
  `6cf6599ab71eb37adef836641095fb3c8756784f`; toolkit `origin/master`
  (`eddc20f789714011b667c0cba9b7673f455650f7` at this plan's head, or
  batch 3's manual merge) recorded for step 9.
- Run the gate once: exit 3; nextest all passed; step 3 OWED (every new
  row MISSING, every test that changes PASS); step 10 OWED (17 owed
  `"test not found: w14s2_` lines, 11 quote entries); step 16 SKIP
  (crates/ holds batch 3's code); every other step PASS.
- **Re-measure §11.2's list on the merge** (it was measured at
  `dd7cf5c7`, before batch 3): probes `d`, `b2`, `k`, `t2`, `c2` and `p`
  of `design/w14-tools/stage2probe.py`, each in its own detached
  worktree of step 0's commit (`git worktree add --detach <dir> HEAD`,
  under `/scratch/cache`, never `/tmp`) and its own `CARGO_TARGET_DIR`:
  from the worktree's root `python3 -I design/w14-tools/stage2probe.py
  <probe>`, then the gate's step 2 command, captured to a log. The
  control is the gate's step 2 log just above (0 failures). A test that
  fails under a probe but not in the control, and is in neither §6's
  table nor the batch-3 list under it, is a stop before RED 1.
  Measured on `a0866aa3` (failures beyond the control): d 24, b2 95, k
  42, t2 22, c2 24, p 4. Each is §6's tests of that tag (a probe cannot
  see `jf2_30_pre_genesis_height_one_undated` under b2, the spec's six
  in-line needles under t2 or the three grep-found preset lists under p)
  plus, under d and b2, `b3_items::b3_rerun_tip_export_runs`, the only
  test beyond §6's table. A probe's failing names:
  `grep -E '^\s+FAIL \[' <log> | sed -E 's/.*\) //; s/^mr-[a-z]*::[a-z_]* //' | sort -u`.

### Step 1: items 7 and 8, the default Δ and the date band (Build impact (7), (8))

- **RED 1.** Create both new test files and their `all.rs` lines. Rows
  `w14s2_height_band_codec`, `w14s2_delta_band`, `w14s2_band_create`,
  `w14s2_band_readers`, `w14s2_band_other_sites` (each FAILS) and
  `w14s2_root_letters_none_reason_first` (PASSES: a pin). D4's
  `tip::height_band` stub. Tests that change: §6's 106 at step 1 (every
  test tagged b or d) and `b3_rerun_tip_export_runs` (§6, batch 3's),
  with notes 1 and 5. Re-quotes (D8):
  `m13a_create_preset_default_delta` «writes its template and, unless
  `--delta-blocks` is given, `delta_blocks` = 52,560**» (L28127),
  `m13a_create_suggest_delta_default` «suggest 52,560 blocks (or
  31,536,000 s, 365 days) as the default» (L12676),
  `m9_guard_dates_9min` «A date of a block height is printed as a
  **band**» (L26107), and item 11's `w14s1_hdr_horizon_vectors` «a valid
  header of horizon 52 (before W-14 stage 1 the floor-flag vector, refused
  as malformed)» (L11448).
- **golden 1.** The fold J bases, the snapshots and the corpus, their b
  and d lines (D5).
- **GREEN 1.** `guard.rs` `SUGGESTED_DELTA_BLOCKS` 52,560 and
  `SUGGESTED_DELTA_SECONDS` 31,536,000; the suggestion text
  (`app/create/policy.rs`); the `--delta-blocks` help (`crates/mr-cli/src/create.rs`,
  `app/request.rs`); the preset's default Δ; every doc comment naming
  65,536 as the default; the vector generators' own 65,536 inputs
  unchanged. `tip::height_band(height, tip) -> (String, String)` (§6) and
  each of the 20 sites of *The date band, site by site* (L35118) in its
  new form, a height the tip has reached keeping its text;
  `guard::delta_duration`'s band; the preset's Δ line's text. `tip::height_date`
  and `DATE_SECONDS_PER_BLOCK` stay. `PRESET_PRIVACY` is step 5's (it
  names the gift presets). Closes Build impact (8); (7) but its
  `PRESET_PRIVACY`.

### Step 2: items 1 and 2, the tokens `executor` and `gift`, one person in several roles (Build impact (1), (2))

- **RED 2.** Rows `w14s2_role_unknown_text`, `w14s2_role_no_role_refusal`,
  `w14s2_role_gift_spends_today`, `w14s2_gift_hot_child_note`,
  `w14s2_role_gift_hot_refused`, `w14s2_role_gift_hot_parent`,
  `w14s2_role_multi_duplicate`, `w14s2_move_step2_executor_runs`, plan
  rows `w14s2_gift_kit_notes_heir_forms_codec`,
  `w14s2_executor_hot_child_note`, `w14s2_gift_spends_today_seat_map_tail`,
  `w14s2_executor_no_heir_checks` and
  `w14s2_role_multi_duplicate_cosigner_token` (each FAILS). D4's `Role` variants.
  Tests that change: §6's 16 at step 2 (notes 2, 4, 5). Re-quotes (D8):
  `fi_create_root_t6_no_role_form` «is in no role, and root <n>'s mask
  lists <L>: a root makes only the creator's, the heirs' and the gift
  recipients' seeds» (L15235), `m10a_kit_helper_all_mk1` «**helper** (a
  lawyer, say; an `executor` without letters has the same kit, below): no
  letters» (L16019), `m13a_create_flag_role`
  "`--role (<name>=creator|heir|cosigner|executor|gift:<seeds> | <name>=creator | <name>=executor | <name>=helper) …`"
  (L27529-L27530), `p13s_move_step2_helper_runs` «or, at a kit that holds
  none (a helper's, or an executor's without letters), `mr verify MR1_CARD
  --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`»
  (L29467-L29469).
- **golden 2.** The corpus (the m10a refusal vectors, note 5).
- **GREEN 2.** Build impact (1) and (2) as §11.2 gives them: `kits.rs`
  `Role` gains `Executor` and `Gift`; `parse_role` and
  `app::create::role_why` take both tokens and print the six-token texts
  and the gift and executor trailing-colon texts (the creator's is step
  4's); an executor without letters read as a helper and one with letters
  as a co-signer by every kind-keyed reader (AT52, the closing checklist,
  `sibling.rs` `order_of_move`, T6 in `rootrun.rs`); every heir reader
  reads a gift role as §5c's gift bullet says, but for its exceptions;
  G12 and its `upgrade` epoch-0 form; `hot` and the hot parent in a gift
  role; the gift's and the letterless executor's cheap hot wallet note;
  the `--role` help (`create.rs`, `upgrade.rs`, `app/request.rs`'s doc)
  and the no-role refusal (`app/create.rs`); the duplicate per (name,
  role) and the creator-and-another-token refusal before it; one kit per
  (name, role); "<name> (<role>)" in every kit-naming text. Closes Build
  impact (1) and (2).

### Step 3: item 6, the refuges block and tables (Build impact (6))

- **RED 3.** Rows `w14s2_refuges_block_text`, `w14s2_refuges_block_who_forms`,
  `w14s2_iat_table`, `w14s2_alone_spend_table`,
  `w14s2_alone_spend_needs_line`, `w14s2_role_multi_kits` (FAILS on its
  alone-spend clause only), plan row `w14s2_refuges_block_time_lock` (each
  FAILS). Tests that change: §6's 42 at step 3 (every test tagged k).
- **golden 3.** The fold J bases, the snapshots and the corpus (tag k).
- **GREEN 3.** `kits.rs`: the refuges block in every kit, before AT72,
  AT52 and AT73, and per refuge the @i table, the alone-spend table and
  their "needs <m> keys" lines, also on `create`'s and `upgrade`'s stdout
  right after the role table; S(p); spending paths from the shape's
  `member_paths(E, 0)`; <m> by §6's counting reading (`paths.rs`); each
  path's <who> from `paths::Quorum`'s reading; G17. Names and `fixed`
  are step 7's (no name exists yet); the W-REGROW and W-LOUD lines step
  4's. Closes Build impact (6) but its <q> and `fixed` line (GREEN 7).

### Step 4: item 4, a refuge the creator holds no seat of (Build impact (4); (10)'s flag)

- **RED 4.** Rows `w14s2_role_trailing_colons`, `w14s2_role_no_creator_text`,
  `w14s2_role_parse_codec`, `w14s2_wregrow_two_roots`,
  `w14s2_wregrow_two_roots_runs`, `w14s2_wregrow_addendum`,
  `w14s2_wloud_order`, `w14s2_at4_creator_other_refuge_runs`,
  `w14s2_wloud_upgrade`, `w14s2_upgrade_flag_accept_creator_cannot_spend`,
  `w14s2_stdout_tables`, plan row `w14s2_wloud_wregrow_mixed_order` (each
  FAILS; that row's "printed" line goes in `scripts/trace-runs-rows.txt`
  here). Tests that change: §6's 30 at step
  4 (the 24 tagged c2: `fj1_common`'s and `p13s_items.rs`' shared helpers
  that build those runs gain `--accept-creator-cannot-spend`, their
  re-mint items the flag; notes 3, 5).
- **golden 4.** The corpus (the m10a refusal vectors, note 5).
- **GREEN 4.** The bare `<name>=creator` (a creator with no letters); the
  creator's trailing-colon text and the no-creator remedy (`error.rs`);
  S(creator), W-REGROW and W-LOUD as the last role check of `create` and
  `upgrade`, on stderr and in the creator's kit notes right after that
  refuge's alone-spend table and its "needs" lines; the bare flag
  `--accept-creator-cannot-spend` on `crates/mr-cli/src/create.rs`,
  `upgrade.rs` and `CreateRequest`, its help (§11.2 *Help lines*), the
  unneeded-flag warning (after every refuge's W-REGROW line: architect
  w14s2-r3), the flag in the re-mint consent list (when a refuge needed
  it); a creator role with no letters: its kit, AT53's helper form, the
  seat-check step without `--seeds`, off `--root` the closing checklist's
  first line without `--seeds` (§5c). The refuge texts print as one
  block after every other role check (G16's lines, step 5, right before
  it: architect w14s2-r3). Without `--accept-creator-cannot-spend`, when
  any refuge is W-LOUD: every W-REGROW line, in refuge order, then
  W-LOUD's three refusal lines, last (exit 1). With the flag: one line
  per refuge the creator holds no seat of, in refuge order, its W-REGROW
  line or its W-LOUD warning, whichever it has. The unneeded-flag warning
  (no refuge W-LOUD) follows the block's last W-REGROW line (architect
  w14s2-r3). Closes Build impact (4) and (10)'s flag.

### Step 5: item 9, the gift presets and the privacy note (Build impact (9); (7)'s `PRESET_PRIVACY`)

- **RED 5.** Rows `w14s2_preset_menu`, `w14s2_delta_default`,
  `w14s2_gift_preset_lag`, `w14s2_role_executor_kits`, `w14s2_at52_executor`,
  `w14s2_role_gift_no_every_seat`, `w14s2_gift_later_plate_check_runs`,
  `w14s2_role_creator_other_token`, `w14s2_closing_checklist_new_roles`,
  `w14s2_closing_checklist_runs`, `w14s2_t6_new_tokens`,
  `w14s2_create_flag_accept_creator_cannot_spend`, `w14s2_wregrow_one_root`,
  `w14s2_wregrow_one_root_runs`, `w14s2_wloud_flag_unneeded`,
  `w14s2_bare_creator_kit`, `w14s2_at4_bare_creator_runs`,
  `w14s2_at53_bare_creator_runs`, `w14s2_closing_first_line_bare_creator_runs`,
  `w14s2_g17_revocable` (each FAILS: their fixtures need a gift preset).
  Tests that change: §6's 7 at step 5 (every test tagged p; note 6).
  Re-quote (D8): `m13a_create_preset_menu_privacy` «`create` prints, on a
  preset run and in the unknown-preset refusal after the menu, one text
  whatever the run's Δ» (L28247).
- **golden 5.** The fold J bases and the snapshots of preset runs (the
  privacy line).
- **GREEN 5.** `app/create.rs` `TEMPLATE_PRESETS` gains `gift`, `gift-tr`,
  `gift-solo`, `gift-solo-tr` (6 → 10), after `3of5-2heirs-tr`, in that
  order, with §7's strings and table values; the `--template-preset`
  help; G16 at a `gift-solo` or `gift-solo-tr` preset, `--shapes` blocks
  included, once per such refuge after every role check, right before the
  refuge texts (architect w14s2-r3, r3 S2 M-2); the menu's descriptions;
  `PRESET_PRIVACY` (§7 *Privacy*'s text). Closes Build impact (9) and
  (7).

### Step 6: item 3, `--heir-card` for a gift role and a kit with no mk1 plate (Build impact (3))

- **RED 6.** Rows `w14s2_heir_card_gift_modes`, `w14s2_role_gift_kit`,
  `w14s2_gift_root_plate_check_runs`, `w14s2_heir_card_executor_target`,
  `w14s2_gift_every_seat_recovery_runs`, `w14s2_gift_upgrade_md1_copy`,
  plan rows `w14s2_role_multi_bag_lines` and
  `w14s2_gift_later_no_plate_check_runs` (each FAILS; the latter's
  "printed" line, `["w14s2_gift_later_no_plate_check_runs", "printed"]`,
  goes in `scripts/trace-runs-rows.txt` here: its test lands in this
  commit, so it takes no owed line). Tests that change:
  §6's 9 at step 6. Re-quote (D8): `pr43_remint_heir_card_modes` «modes
  (`--heir-card`, each value the run was given; an heir or gift role not
  named is sealed)» (L29062-L29063).
- **golden 6.** The fold J bases and snapshots (the re-mint item), and
  `fj3_base/kits.json`'s hashes.
- **GREEN 6.** `kits::heir_card_modes` reads `Heir` or `Gift`, one mode
  per name for every such kit of it, the executor target a helper or an
  executor without letters, §5c's five refusal texts; the bag label and
  the executor's note name the kit's role; the re-mint item's «an heir or
  gift role not named is sealed»; the `--heir-card` help; a kit that holds
  no mk1 plate prints the bag label, the open note's `mr export` and the
  heir plate check in §5c's no-plate forms. Closes Build impact (3), and
  (10) (item 3 is the last of items 1 to 4, 6 and 8 to reach `upgrade`).

### Step 7: item 5, `name` and `fixed` (Build impact (5); (6)'s names)

- **RED 7.** Rows `w14s2_shapes_fixed`, `w14s2_shapes_name_refusals`,
  `w14s2_shapes_name_not_on_card`, `w14s2_wloud_refused`,
  `w14s2_wloud_flag`, `w14s2_refuges_block_multi`,
  `w14s2_carry_over_no_names`, `w14s2_gift_presets`, `w14s2_help_lines`,
  plan rows `w14s2_wloud_flag_two_refuges` and
  `w14s2_shapes_name_unicode_length` (each FAILS: `name` is not a block
  key today). No test changes. Re-quote (D8):
  `fi_shapes_file_template_or_preset_blocks` «`--shapes <file>` (one block
  per shape: `template` in card seats or `preset`, `slots`, `epochs`,
  `delta-*`, `anchor-*`, `own-wallet`, and since W-14 stage 2 `name` and
  `fixed`» (L27638-L27640).
- **GREEN 7.** `app/create/shapes.rs`: the keys `name` and `fixed` (`KEYS`
  gains both), their refusals in the file's form; `ShapeSpec` gains the
  name and the FIXED mark, which reach the kit builder and the refuge
  texts (the block's <q> and `fixed` line, W-REGROW, W-LOUD, G16, the
  stdout tables' headings: architect w14s2-r3 on r3 S2 M-1); nothing
  reaches the card. The `--shapes` help. Closes Build impact (5), and (6).

### Step 8: item 15, review r3's two fixes (Build impact (15))

- **RED 8.** Rows `w14s2_extra_plate_check_one_seed_runs` (FAILS),
  `w14s2_extra_plate_check_addendum_keeps_seeds_runs` (PASSES at RED: it
  pins today's form on an addendum) and `w14s2_preset_delta_line_shapes_block`
  (FAILS). Test that changes: `jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each`
  (note 7).
- **GREEN 8.** `guard::Unengraved` gains the field that carries MD-3 (b)'s
  reading (every seat's `kits::KitCard::seat_seed` the same, the hot
  seat's its parent's; never `extra_plate_seeds`), set by `create`; D7's
  four literals gain it; `guard.rs`' extras item and `kits.rs`' «for seed
  <L>» line leave `--seeds` and its value out on such a card, with no
  words prefix before the item (scoped M-1, architect w14s2-freeze); the
  preset's Δ line (`app/create.rs`) only when the preset wrote the run's
  Δ. Closes Build impact (15).

### Step 9: the toolkit manual's `mr` chapter (Build impact (12))

In `bg002h/mnemonic-toolkit`, branch `build/mr-w14-stage2-manual` from
`origin/master` (step 0's sha), worktree
`/scratch/code/shibboleth/mt-w14s2-manual`. In
`docs/manual/src/40-cli-reference/45-mr.md`, each changed text quoted
exactly as the spec gives it, every hit found by grepping the chapter for
each old text §11.2 changes (hits at `eddc20f7`, line numbers there; the
builder re-greps at step 0's sha):

| Old text (grep) | Hits at `eddc20f7` | New |
|---|---|---|
| `cosigner:<seeds>`, "one per participant" | L2831, L4274 | the `--role` help rows of `create` and `upgrade` (*Help lines*) |
| `--heir-card` | L2832, L3032-L3033, L3769, L4068, L4070, L4275, L4306 | the help row; the five refusals; «an heir or gift role not named is sealed» (L3034) |
| `owner-heir, 2of3-heir` | L2708, L2784 | the `--template-preset` help; the gift presets, their table rows, descriptions and G16 |
| `anchor-time, own-wallet` | L3519 | the block keys with `name` and `fixed`; *Refuge names and FIXED*'s refusals |
| "cosigner or helper" | L3243 | the six-token reason |
| "an executor's or a helper's" | L4051 | the move's step (2)'s parenthesis |
| "the creator's and the heirs' seeds" | L6699, L7121 | T6's no-role form |
| `65,536` | L2799 | Δ 52,560 / 31,536,000 s; the preset's Δ line; the suggestion line; the privacy note |
| "≈ 20" (a height's date) | L2558, L2659, L3473, L4638, L4766-L4767, L4999 | each site's band form; Δ's band in its examples |
| (new) | — | the role grammar's tokens and texts, the seatless-creator texts and `--accept-creator-cannot-spend` (create and upgrade), the refuges block and tables, and stage 1's gaps (whole-diff r1 M4: G31, refusals 1 to 4 of the values read together, the `none` reason, `--grown none`'s reason and repeat text) |

Then run the toolkit's `manual` workflow as CI does (`make -C
docs/manual audit …` and `bash ci/doc-flag-lint.test.sh`, its mutation
test), or green CI on the toolkit PR head (RULES "Build gate = full CI");
and this repository's gate with `TOOLKIT_LINT_REV=<toolkit branch head>`
(§10 step 14). Open the toolkit PR as a draft. Build impact (12) closes
when that PR merges and `ci/toolkit-manual.rev` moves (the landing's,
§12).

### Step 10: bookkeeping and the phase close (Build impact (13))

- TRACE's *Counts per phase*: a phase row **W14S2** ("W-14 stage 2 build:
  roles, refuges and timelocks"), **80** rows (69 TRACE, 11 plan), its
  Kind counts by script from the section; the Total row raised by 80; and
  the paragraph "**W-14 stage 2 build** (spec §11.2; plan
  `design/PLAN_build_w14-stage2.md`; RED `<RED 1>`, last GREEN `<GREEN
  8>`) adds 80 rows …", shaped as batch 3's (counts by script, never by
  hand).
- FOLLOWUPS: each `closed (GREEN <n>)` gets its sha; Build impact (13)
  `closed`; (12) left to the landing; `w14s2-runs-owed` closed by its
  check: `grep -c '"test not found: w14s2_'
  scripts/trace-runs-allowlist.txt` prints 0, and `git diff <step 0's
  merge commit> HEAD -- scripts/trace-runs-allowlist.txt | grep '^+\['`
  prints nothing (no line this build added; batch 3's lines are in the
  base).
- The gate, run with `TOOLKIT_LINT_REV=<toolkit branch head>` (step 9),
  exits 0 (§10). Commit `w14-stage2: bookkeeping and the
  phase-close gate`, the gate's summary in its message. Then the
  coordinator's whole-diff review.

## 5. The rows

Each row: its TRACE line, fixture and command (the Rule cell's, or the
plan's), the decisive expected output, its state at the RED commit, and
the mutant (a plausible wrong implementation) it must catch. TRACE rows:
the Rule cell at the line given is binding; plan rows: the text here is
binding and becomes the TRACE Rule (D3).

**Step 1**
- `w14s2_height_band_codec` (L7663; A; codec). «`mr_codec::tip::height_band(1_000_000, Tip { height: 973_352, time: 1_793_000_000 })` is ("2027-04-20", "2027-05-08")»,
  1,260,000 «("2031-12-30", "2032-07-16")», 2,812,952 «("2060-01-17",
  "2063-07-18")», and «"after the year 9999"» for an edge past it. RED:
  D4's stub gives "2027-04-10" twice (today's 9-minute date, §11.2's
  example). Mutant: the early edge
  at 540 s (`DATE_SECONDS_PER_BLOCK`) and the late at 630 s.
- `w14s2_delta_band` (L7662). «1 epoch ≈ 108 … 119 days» for 16,384
  blocks on X's signet run, and «"1 epoch ≈ 347 … 383 days (heights), ≈
  365.0 days (times)"». RED: "1 epoch ≈ 102.4 days" (§6's old example).
  Mutant: the days truncated, not rounded half up (346.75 → 346).
- `w14s2_band_create` (L7664). QOH: «"slot 0: the @1 path is estimated to
  open between 2031-12-30 and 2032-07-16 (block 1,260,000)"», «deadline:
  height 1,260,000 (estimated between 2031-12-30 and 2032-07-16)», the
  kit line «@1 from height 1,260,000 (estimated between 2031-12-30 and
  2032-07-16)», «"estimated after the year 9999"», and unchanged «"slot
  0: the @0 path opens at height 973,352 (≈ 2026-10-26)"». RED: the lines
  read "(≈ 2031-09-21)". Mutant: a height the tip has reached printed as
  a band (the @0 line).
- `w14s2_band_readers` (L7665). `mr current <QOH> …`: «deadline height
  1,260,000 (estimated between 2031-12-30 and 2032-07-16); lead achieved»;
  the signet decode «(estimated between 2043-06-05 and 2045-10-27)»; QOH's
  regtest decode no date. RED: "(≈ …)". Mutant: `current.rs`' site 12
  left on `tip::height_when` (sites changed in `guard.rs` and
  `describe.rs` only).
- `w14s2_band_other_sites` (L7666). «path 2: B after block 1,260,000
  (estimated between 2034-11-27 and 2035-05-26)»; codec `sweep_00`'s
  «"from block <H> (estimated between <e> and <l>)"». RED: «path 2: B
  after 2034-08-28». Mutant: `handout.rs` `lock_words` (site 15) left
  unchanged.
- `w14s2_root_letters_none_reason_first` (L7670; P). Each of the five
  values: exit 2, «a root that made no seat is not taken». PASSES at RED
  (a pin). Mutant: the parser reads <n> before `none` (`x:None` then gets
  the bad-<n> reason).

**Step 2**
- `w14s2_role_unknown_text` (L7602). «"mr: `--role` value 3: unknown role
  (creator, heir, cosigner, executor, gift or helper); write `--role
  NAME=ROLE[:LETTERS]`"». RED: «(creator, heir, cosigner or helper)».
  Mutant: `kits::parse_role`'s list updated, `app::create::role_why`'s
  positional form not.
- `w14s2_role_no_role_refusal` (L7606). «NAME=creator|heir|cosigner|executor|gift:SEEDS,
  NAME=creator, NAME=executor or NAME=helper» after "mr: create needs a
  --role per participant: ", and U1's `upgrade` the same with "upgrade
  needs". RED: "…:SEEDS or NAME=helper". Mutant: the bare forms left out
  ("…|gift:SEEDS or NAME=helper").
- `w14s2_role_gift_spends_today` (L7610). «"mr: gift bob's kit spends
  today: its seeds satisfy a path of slot 0 that is open for a deposit at
  the tip at epoch 0 (@0): a gift's spending paths open at its date"»;
  the heir controls as TRACE. RED: the gift token refused. Mutant: the
  gift put under the every-seat refusal (`bob=gift:A,H` then prints «mr:
  heir bob's kit would hold every seat: the heir never holds every
  seed»).
- `w14s2_gift_hot_child_note` (L7615). bob's (gift) note «keep in it only
  what you accept losing; the creator restores it from seed A», and no
  line holding «`bob=gift:H,hot`»; the heir control as TRACE. RED: the
  token refused. Mutant: the gift's note keeps the heir's «or list the
  hot child in this kit's role» clause.
- `w14s2_role_gift_hot_refused` (L7618). «"mr: role carol=gift lists
  `hot`: a gift recipient's kit holds no hot child"». RED: the token
  refused. Mutant: the check made after `hot`'s `--hot-child` test (the
  "`hot` without `--hot-child`" text first).
- `w14s2_role_gift_hot_parent` (L7619). «"mr: gift bob lists seed E, the
  hot child's parent: that gift recipient would hold the hot path through
  the parent"». Mutant: the heir's reason ("that heir would hold …").
- `w14s2_role_multi_duplicate` (L7621). «"mr: two `--role` values for bob
  as heir: list every letter in one value"». RED: the gift token refused.
  Mutant: the duplicate keyed on the name alone (TS itself refused).
- `w14s2_move_step2_executor_runs` (L7628). YE's step (2) with «(a
  helper's, or an executor's without letters)»; bob's YE kit runs the
  line beginning «each co-signer, each executor with letters,», exit 0,
  "verify: passed"; dave's YDE kit runs the seedless command, exit 0. RED:
  the token refused. Mutant: the closing checklist reads an executor with
  letters as a helper (no such line to fill).
- **plan** `w14s2_gift_kit_notes_heir_forms_codec` (O; §5c *Kits by role*,
  L16074; Quote «`upgrade`'s epoch-0 form reads "gift <name>: the gift's
  kit spends the funds at (0, 0) today: sweep them, §6"»; not printed;
  r3 S1 M-1). Codec, `m10a_kits.rs`' `KitCase`: (i)
  `m10a_kitnote_heir_spends_today`'s first case with "bob=gift:H" in
  place of "bob=heir:H": bob's notes hold "as of tip 900,000, this kit
  spends deposits at slots 1, 3 today" («the other rows' note is the
  heir's»); (ii) `m10a_kit_heir_spends_today_refused`'s `upgrade` case
  (`KIT_OWNER_HEIR`, verb `upgrade`, tip 1,300,000) with "bob=gift:H":
  its warnings hold "gift bob: the gift's kit spends the funds at (0, 0)
  today: sweep them, §6" and none holds "heir bob". RED: `parse_role`
  refuses "bob=gift:H". Mutant: the epoch-0 warning keeps the heir's
  words for a gift.
- **plan** `w14s2_executor_hot_child_note` (O; §7 `create`, L28659;
  Quote «and so does the note of an executor without letters»; not
  printed; r3 S1 M-2's fix). QOH plus `--hot-child A:24 --first-hot-child
  A` (the device's name on stdin, as `w14s2_gift_hot_child_note`) and
  `--role dave=executor`: exit 0; dave's kit notes hold the cheap hot
  wallet line «the cheap hot wallet A/24/0:86:0 has no heir path and is
  not restorable from this kit: keep in it only what you accept losing;
  the creator restores it from seed A (with no passphrase, as it was
  given when this card was made) at child 24/0» and no line holding
  "`dave=executor:hot`". RED: the token refused. Mutant: an executor
  without letters read as a co-signer in this note (the clause naming
  "`dave=executor:hot`").
- **plan** `w14s2_gift_spends_today_seat_map_tail` (P; §5c *Kits by role*,
  L16073; Quote «followed by the heir text's `--seat-map` tail with "gift
  <name>'s" in place of "heir <name>'s"»; not printed; r1 S1 M-5's text
  as written). `jf6_items::jf6_s50_4_heir_spends_today_names_the_seat_map`'s
  first run (mr-cli; `m13a_common::Cr::new(m13a_common::OH)`, jf6's `c13`,
  `--delta-blocks 52560`, the letters B, A) with `--role bob=gift:B` in place of `bob=heir:B`: exit 1,
  its output holding "a gift's spending paths open at its date (seat @0
  has letter B, gift bob's, by `--seat-map B,A`: if the letters are in the
  wrong order, fix `--seat-map`; if not, give the heir no path that spends
  today)". RED: the token refused. Mutant: the tail keeps "heir bob's".
- **plan** `w14s2_executor_no_heir_checks` (P; §5c *Kits by role*,
  L16029; Quote «It takes none of the heir's checks.»; not printed). QOH
  with `--role bob=executor:A,H` in place of `--role bob=heir:H`: exit 0,
  set id 991a8997f190336a (roles are not on the card), stdout holding the
  line "kit bob (executor):"; control, `--role bob=heir:A,H`: exit 1,
  «mr: heir bob's kit would hold every seat: the heir never holds every
  seed». RED: the token refused. Mutant: an executor with letters given
  the heir's checks (refused as the control is).
- **plan** `w14s2_role_multi_duplicate_cosigner_token` (P; §5c *One
  person, several roles*, L16091; Quote «Two values for one name and one
  token are refused»; not printed; MD-P2). X plus `--role
  bob=cosigner:H`: exit 1, stderr's last line exactly "mr: two `--role`
  values for bob as cosigner: list every letter in one value"; X plus
  `--role bob=co-signer:H`: exit 1, the same line. RED: "mr: two
  `--role` values for bob: one per participant" on both legs. Mutant:
  <role> from `Role::text` or as typed ("as co-signer").

**Step 3**
- `w14s2_refuges_block_text` (L7651). X: every kit's notes hold, in order
  and right before the first of AT72, AT52 and AT73, «"this card holds 1
  refuge: each refuge is a separate wallet with its own addresses; the
  spending paths listed under a refuge are alternatives inside that one
  wallet"», the refuge line, «"  spending path 1: 2 of @0 (alice), @1
  (bob) and @2 (carol), any time"», then the tables. RED: no block.
  Mutant: the block appended after AT73 (the notes' last line).
- `w14s2_refuges_block_who_forms` (L7653). XQ «"  spending path 1: @0
  (alice) with 2 of @1 (bob), @2 (carol) and @3 (dave), any time"», no
  line holding «3 of @0»; XG «at least 2 of them as its script requires
  (the alone-spend table below gives who signs it with whom), any time»;
  RA «"  spending path 1: @0 (alice) and @2 (gina) together, any time"».
  Mutant: <m> read as the quorum over every seat of the path ("3 of @0
  …" for XQ).
- `w14s2_iat_table` (L7654). X's heading «"  who holds each key of refuge
  0:"» and rows as TRACE; RN's «(grown from root 1, index 274,147)»; RA's
  «(grown from root 1 on an earlier card)» and no row for @1. Mutant: one
  row per seat of the card, not of the shape (RA's @1 printed).
- `w14s2_alone_spend_table` (L7655). X's heading «"  who can spend refuge
  0 alone, counting every seed a person holds or can regrow from a plate
  they hold (epoch 0):"» and rows; QOH's and RN's rows («alone, 328 days
  after each deposit»); X plus `--role dave=helper`'s «signs nothing».
  Mutant: "with <names>" taking the last such set in `--role` order (X's
  alice row then reads "with carol, any time").
- `w14s2_alone_spend_needs_line` (L7656). TS «"  spending path 1 of refuge
  0 needs 2 keys, yet bob alone can spend it: bob holds seeds H and I"»;
  RG2 «alice holds root 1's plate, which regrows seed C; alice holds root
  2's plate, which regrows seed E». Mutant: <reason> read from every seat
  of S(p) on the path, not a minimal Q (RG2's then names B).
- `w14s2_role_multi_kits` (L7620). TS: «"kit bob (heir):"» and «"kit bob
  (gift):"», the plate lines as TRACE, alice's «"kit alice"», one
  alone-spend row for bob. RED (the kits exist since GREEN 2): the
  alone-spend clause fails. Mutant: the table one row per (name, role).
- **plan** `w14s2_refuges_block_time_lock` (O; §5c *The refuges in the
  kit notes*, L16287; Quote «its latest time lock above the tip's time,
  "from <YYYY-MM-DD> (time lock)"»; not printed). QT: exit 0, set id
  2122fba3374957bd; every kit's block holds "  spending path 1: @0
  (alice) alone, any time" and "  spending path 2: @1 (bob) alone, from
  2030-03-17 (time lock)". RED: no block. Mutant: a time lock dated as a
  height (the band form) or not named.

**Step 4**
- `w14s2_role_trailing_colons` (L7604). X with `alice=creator:`: «"mr:
  role alice=creator: a trailing `:` with no letters: write
  `alice=creator:LETTERS` for the seeds alice's kit holds, or
  `alice=creator` when alice holds no seed of this card"»; the gift and
  executor legs (passing since GREEN 2) as TRACE. RED: the creator leg
  prints the letters-mandatory text. Mutant: `creator:` taken as the bare
  form (exit 0).
- `w14s2_role_no_creator_text` (L7605). «"mr: no role is the creator: add
  `--role NAME=creator:LETTERS`, or `--role NAME=creator` when the creator
  holds no seed of this card"». RED: today's text ends at
  "`--role NAME=creator:LETTERS`". Mutant: the remedy's bare form
  written "`--role NAME=creator:`" (the trailing colon the grammar
  refuses).
- `w14s2_role_parse_codec` (L7603). «on "alice=creator" `Creator` with no
  letters»; the executor and gift legs as TRACE; «unknown role `boss`».
  RED: the bare creator errs. Mutant: the bare `creator` parsed as
  `Helper` (the letterless role the parser knew).
- `w14s2_wregrow_two_roots` (L7635) and `w14s2_wregrow_two_roots_runs`
  (L7636). RG2's stderr «spending path 1 (F,H) on the offline computer:
  `mr child --network testnet --letters H MR1_CARD`», «and `mr child
  --network testnet --letters F MR1_CARD` with root 2's plate»; the runs
  as TRACE («seat @5 letter H: child of this root at index 274125:
  matches», «seat @4 letter F: child of this root at index 274152:
  matches»). The text row's test also follows both commands (§9). RED: no
  W-REGROW. Mutant: one command naming every letter of the path
  (`--letters F,H` with root 1's plate: refused, exit 2).
- `w14s2_wregrow_addendum` (L7637). RG3: W-REGROW with «"spending path 1
  (D)"», alice's kit notes hold its text; followed, «"seat @1 letter D:
  child of this root at index 274131: matches"»; without
  `--root-letters`, W-LOUD's refusal. Mutant: S(creator) on a later card
  without the `--root-letters` seats (the main leg then refused).
- `w14s2_wloud_order` (L7642). Exit 1, the G12 text last, no W-LOUD line.
  Mutant: the creator-free check run before the role refusals.
- `w14s2_at4_creator_other_refuge_runs` (L7645). QOHA's AT4 line for
  alice's kit (shape 0), `--seeds` kept, followed: exit 0, one address
  line; `--seeds` left out: «"seat @0, letter A: no seed and no plate
  given"». Mutant: AT4 printed in its seedless form for a creator kit on
  its creator-free refuge (followed, exit 1).
- `w14s2_wloud_upgrade` (L7641). U1's `upgrade`: «"mr: refuge 0 has no
  seat of creator alice's, and no spending path of it has only seeds alice
  can regrow from a plate in alice's kit: …"» with the why and override
  lines; with the flag, exit 0, the warning once, alice's kit «the card
  and seat @0's mk1 plate and no ms1 plate». Mutant: the check made in
  `create` only (U1 taken without the flag).
- `w14s2_upgrade_flag_accept_creator_cannot_spend` (L7632; F). Taken,
  exit 0. RED: clap's unknown-argument refusal, exit 2. Mutant: the flag
  on `create` only.
- `w14s2_stdout_tables` (L7657). QOH's stdout: the tables «right after the
  role table's last row», before «"from now on, in the stored numbering,
  …"»; U1's `upgrade` plus the flag the same. Mutant: the stdout tables
  printed after the kits.
- **plan** `w14s2_wloud_wregrow_mixed_order` (P; §5c *A refuge the
  creator holds no seat of*, L16128; Quote «Exactly one of two texts then
  prints for that refuge, never neither»; printed; MD-P1). **RGM**: RG3's
  command (roles `alice=creator:B`, `bob=gift:D`; `--root-letters B,D`)
  with its `--shapes` file's block replaced by three, each `slots none`
  and `delta-blocks 52560`: (0) `template
  wsh(and_v(v:pk(@2),after(1260000)))`, (1) RG3's block, (2) `template
  wsh(and_v(v:pk(@2),after(1312560)))`; plus RA's new seat @2: `--word1
  @2=<word1('G', 2)>`, `key('G', 2, 0)` after RG3's key in `--keys`,
  `--role gina=cosigner:G` after bob's.
  - No flag: exit 1, no card on stdout, stderr's last four lines exactly:
    1. "warning: refuge 1 has no seat of creator alice's: alice cannot
       spend it with a seed of their own, but can by regrowing the seeds
       of its spending path 1 (D) on the offline computer: `mr child
       --network testnet --letters D MR1_CARD`, typing root 1's plate at
       its prompt and its passphrase from memory (none if it has none),
       prints their words and exits 0, and refuses, printing no words, on
       a wrong plate or passphrase"
    2. "mr: refuge 0 has no seat of creator alice's, and no spending path
       of it has only seeds alice can regrow from a plate in alice's kit:
       once it is funded, alice can never spend it or take it back
       (refuges 2 too)"
    3. "why: a refuge its creator can never spend is a gift that cannot
       be undone"
    4. "override: --accept-creator-cannot-spend"
  - With the flag: exit 0. stderr holds the three lines below, once each,
    consecutive and in this order:
    1. "warning: refuge 0: creator alice can never spend it or take it
       back (--accept-creator-cannot-spend): no seat of it is alice's,
       and no spending path of it has only seeds alice can regrow"
    2. the W-REGROW line above
    3. "warning: refuge 2: creator alice can never spend it or take it
       back (--accept-creator-cannot-spend): no seat of it is alice's,
       and no spending path of it has only seeds alice can regrow"

    No line holds "the flag changes nothing".

  Followed (`w14s2_wregrow_addendum`'s helper): the W-REGROW command,
  MR1_CARD this run's strings, `fj2_common::fx_stdin(&FX1)`: exit 0,
  «seat @1 letter D: child of this root at index 274131: matches». RED:
  the no-flag leg exits 0 with no refuge text; the flag leg gets clap's
  unknown-argument refusal, exit 2. Mutants: the texts grouped by kind
  (with the flag, refuges 0, 2, 1 or 1, 0, 2; without it, the refusal
  before the W-REGROW line); the W-REGROW line withheld from a refused
  run.

**Step 5**
- `w14s2_preset_menu` (L7668). Exit 1, stderr's last line exactly
  TRACE's, «gift (the recipient after the date, the executor 52,560 blocks
  later)». RED: the six presets and «plus a multiple of 65,536 (and heir
  1's `older(65535)`)». Mutant: the gift presets in the order `gift`,
  `gift-solo`, `gift-tr`, `gift-solo-tr`.
- `w14s2_delta_default` (L7660). QOH: set id 991a8997f190336a, «"Δ =
  52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from
  the preset"», no "the suggested delta is"; `--delta-blocks 65536`:
  «"the suggested delta is 52,560 blocks (or 31,536,000 s)"»; the re-mint
  item's «`--delta-blocks 52560`»; stdout's second line the privacy text;
  QGF with `--delta-blocks 26280` the same line. RED (Δ, its band, the
  suggestion line and the re-mint item are GREEN 1's, so those legs
  pass): stdout's second line is today's privacy note «plus a multiple
  of 65,536 (and heir 1's `older(65535)`)» and QGF's command is refused
  (no preset `gift`). Mutant:
  `SUGGESTED_DELTA_SECONDS` left at 39,321,600 ("(or 39,321,600 s)").
- `w14s2_gift_preset_lag` (L7669). Path 2 «(block 1,312,560)», 52,560
  blocks after path 1. Mutant: the executor's lock moved by
  `--delta-blocks` (block 1,286,280).
- `w14s2_role_executor_kits` (L7607). QGFH: «"kit erin (executor):"»
  (ms1 seed H, mk1 @0), «"kit frank (executor):"» (no ms1, mk1 @0 and
  @1). Mutant: an executor with letters given a helper's kit.
- `w14s2_at52_executor` (L7608). erin's AT52 once, «"If any plate or
  signer of yours is lost or stolen, tell alice the same day, even if you
  rarely sign."»; none in frank's and dana's. Mutant: AT52 keyed on
  `Role::Cosigner` alone.
- `w14s2_role_gift_no_every_seat` (L7611). QSGF exit 0; the heir control
  as TRACE. Mutant: the gift under the every-seat refusal.
- `w14s2_gift_later_plate_check_runs` (L7613). QSGA's «"before sealing
  erin's bag: `mr verify MR1_CARD --network regtest --set-id
  73254c2c98416e7d --seeds \"ERIN_PLATES\"»… line once, none for dana;
  followed, «verify: passed». Mutant: the later-card heir plate check
  reads `heir` roles only (no erin line).
- `w14s2_role_creator_other_token` (L7622). «"mr: role alice=cosigner:
  alice is the creator, and the creator holds no other role: give alice
  one `--role` value, `alice=creator:LETTERS` with every seed alice's kit
  holds, or `alice=creator` when alice holds no seed of this card"» and
  the `alice=executor` leg. Mutant: no such refusal (the X leg then makes
  a card, exit 0).
- `w14s2_closing_checklist_new_roles` (L7626) and
  `w14s2_closing_checklist_runs` (L7627). QGF: «each co-signer, each
  executor with letters, and each heir and gift recipient whose card is
  open, runs»…, the sealed line, «"gift recipient dana's cardless
  `--seat-lines` run prints no seat check: …"»; X's lines today's;
  followed at erin's and dana's kits, exit 0. The text row's test also
  runs both lines (§9). Mutant: the opening kept as X's (no executor
  clause); for `_runs`, erin's line printed seedless (filled, its last
  line "verify: passed, but …").
- `w14s2_t6_new_tokens` (L7629). RG1E: «a root makes no executor's
  seed»; RG1 no T6 line; the no-role form «a root makes only the
  creator's, the heirs' and the gift recipients' seeds». Mutant: an
  executor's seat given the no-role form.
- `w14s2_create_flag_accept_creator_cannot_spend` (L7631; F). QSGF exit
  0; given twice, exit 2. Mutant: the flag declared as a counter (taken
  twice).
- `w14s2_wregrow_one_root` (L7633) and `w14s2_wregrow_one_root_runs`
  (L7634). RG1's stderr W-REGROW once, «`mr child --network testnet
  --letters B MR1_CARD`»; alice's kit notes the same without «warning: »
  right after refuge 0's alone-spend table; no other kit; G16 too.
  Followed: «letter B (seat @0): not a child of this root as read: no
  words printed» on "oops", "matches" with the plate. The text row's test
  also follows the command (§9). Mutant: the kit-notes copy in every kit;
  for `_runs`, the command without `--network` (followed, no "matches").
- `w14s2_wloud_flag_unneeded` (L7640). «the flag changes nothing», the
  re-mint items without the flag, RG1 plus the flag the same warning.
  Mutant: the unneeded flag refused.
- `w14s2_bare_creator_kit` (L7643). QSGF and RG1: alice's kit no ms1
  plate, seat @0's mk1 plate (RG1 also root 1's plate). Mutant: a bare
  creator given every seed's ms1 plate.
- `w14s2_at4_bare_creator_runs` (L7644). QSGA's AT4 line for alice,
  `--seeds` left out as its seedless clause says, followed: exit 0.
  Mutant: AT4's seedless clause keyed on `Role::Helper` (none at alice's
  line).
- `w14s2_at53_bare_creator_runs` (L7646). «"When a newer card for this
  set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network
  regtest --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`,»… with no
  THEIR_SEEDS; followed, «verify: passed». Mutant: AT53's helper form
  keyed on `Role::Helper`.
- `w14s2_closing_first_line_bare_creator_runs` (L7647). QGF's first line
  exactly TRACE's, «`mr verify MR1_CARD --network regtest --set-id
  93948954d41b850e --keys \"KEY_1\" \"KEY_2\"` passes»; followed, «verify:
  passed, but seats @0, @1 are only filled»; QOH's keeps «--seeds
  \"SEEDS_YOU_HOLD\"». Mutant: the first line keeps `--seeds
  "SEEDS_YOU_HOLD"` (filled empty, exit 1).
- `w14s2_g17_revocable` (L7658). QOHG: «"  the giver can spend this refuge
  at any time, also after the gift date: a spending condition never
  expires"»; QOH and QGF none. Mutant: G17 on any refuge with a lockless
  creator path (QOH then prints it).

**Step 6**
- `w14s2_heir_card_gift_modes` (L7623). TS plus `--heir-card bob=open`:
  neither bob kit has a bag; «"mr: `--heir-card` value 2: bob already has
  a card mode"»; «names no heir or gift role (heir or gift roles: bob)».
  Mutant: modes per (name, role) (bob's gift kit keeps its bag).
- `w14s2_role_gift_kit` (L7609). QGF: «"sealed: the mr1 card of set
  93948954d41b850e (digest 41b5a225627f2f92) and 1 mk1 plate, for gift
  recipient dana: open it only to recover this set's funds"»; every kit's
  «"the heir card modes (no `--heir-card`: an heir or gift role not named
  is sealed)"»; QOH's bag «"for heir bob"». Mutant: the bag label keeps
  "for heir dana".
- `w14s2_gift_root_plate_check_runs` (L7612). RG1: «"for dana's kit:
  letter B, no passphrase"»; the no-mk1-plate check «before sealing
  dana's bag: `mr verify MR1_CARD --network testnet --set-id <RG1's set
  id> --seeds \"DANA_PLATES\"`»…; followed, «verify: passed». Mutant: the
  check keeps `--keys` and its BAG_MK1 placeholders on a kit with no mk1
  plate (followed, a bare `--keys`, exit 2).
- `w14s2_heir_card_executor_target` (L7624). frank's note «"executor for
  gift recipient dana, whose kit holds seeds and no card: their recovery
  starts with this kit: …"»; erin refused «(helper roles and executor
  roles without letters: frank)»; QGF «(the run declares no helper role
  and no executor role without letters)». Mutant: any executor taken as
  the target (erin: exit 0).
- `w14s2_gift_every_seat_recovery_runs` (L7625). QSGF's label «"sealed:
  the mr1 card of set 5842e27a293e9313 (digest 941f11a60e10e61c), for gift
  recipient dana: open it only to recover this set's funds;"» and its
  `mr export` without `--keys`; followed, exit 0; the open forms and
  U1's label as TRACE. Mutant: the label keeps `--keys
  THEIR_KIT_MK1_PLATES` (followed empty, exit 2).
- `w14s2_gift_upgrade_md1_copy` (L7614). U1 plus the flag: «"gift
  recipient dana's card is sealed: take the md1 copy and any mk1 plate
  loose in that gift recipient's kit into your keeping at once;»…; the
  executor form; no line beginning «heir dana». Mutant: the heir's words
  ("heir dana's card is sealed").
- **plan** `w14s2_role_multi_bag_lines` (O; §5c *One person, several
  roles*, L16103; Quote «the bag lines of *Heir card modes*»; not
  printed). TS: exit 0; its two bag labels begin "sealed: the mr1 card of
  set 228fcfb56eafb25c (digest 6b22cefade83128f) and 2 mk1 plates, for
  heir bob (heir): open it only to recover this set's funds" and "sealed:
  the mr1 card of set 228fcfb56eafb25c (digest 6b22cefade83128f) and 2 mk1
  plates, for gift recipient bob (gift): open it only to recover this
  set's funds"; every kit's re-mint item holds «an heir or gift role not
  named is sealed». RED: the re-mint items read «an heir role not named is
  sealed» (the labels may already hold GREEN 2's "<name> (<role>)" and
  gift words). Mutant: the bag labels written with the bare name ("for
  heir bob:").
- **plan** `w14s2_gift_later_no_plate_check_runs` (O; §5c *A kit that
  holds no mk1 plate*, L16670; Quote «the heir plate check, in a `--root
  -` run and on a later card, leaves out `--keys`»; printed; review r1 S2
  I-2). QSGA's command with `--role dana=gift:A,H` in place of `--role
  dana=gift:A --role erin=gift:H` (dana's kit then holds both seats of
  the addendum card, so no mk1 plate; seed H is new on it): exit 0, set
  id 73254c2c98416e7d. Its closing checklist holds once "before sealing
  dana's bag: `mr verify MR1_CARD --network regtest --set-id
  73254c2c98416e7d --seeds \"DANA_PLATES\" <chain cards>`, DANA_PLATES
  that bag's ms1 plates, comma-separated inside the one pair of quotes,
  or one pair of quotes each" (<chain cards> as AT4 prints them for
  QSGA), and no line holds "DANA_BAG_MK1_PLATE". Run what you print: fill
  MR1_CARD with QSGA's strings, DANA_PLATES with seeds A's and H's words,
  and <chain cards> with QSGF's strings as AT4 gives them: exit 0,
  stdout's last line "verify: passed" (this form measured on QSGA's card
  at the plan's base: exit 0). RED: the line keeps `--keys
  \"DANA_BAG_MK1_PLATE_1\" \"DANA_BAG_MK1_PLATE_2\"` and its gloss.
  Mutant: the no-plate form built in `rootrun.rs` `checklist_lines`
  only, with `chainrun.rs` `heir_check_lines` unchanged.

**Step 7**
- `w14s2_shapes_fixed` (L7649). «"mr: `--shapes` line 7 (block 1): `fixed`
  takes no value: write the line `fixed` alone"», the twice text, the key
  list «template, preset, slots, epochs, delta-blocks, delta-seconds,
  anchor-height, anchor-time, own-wallet, name, fixed». Mutant: `fixed`
  parsed as `epochs` is (a value ignored).
- `w14s2_shapes_name_refusals` (L7648). The refusals as TRACE («has 41
  characters: a name has 1 … 40», «refuge name holds a control character:
  use letters, digits, spaces and punctuation», «is also block 0's»); 40
  × "x" exits 0 and the block holds its refuge line. Mutant: the bound
  off by one (40 refused).
- `w14s2_shapes_name_not_on_card` (L7650). QMSF's strings, set id and
  digest as without the lines (85a1f858a1609aec, b52e3de99162f8a2);
  decode no name; T14 (MD-1's leg) «stderr's last three lines exactly "mr:
  this card has 2 shapes: give `--shape` 0 … 1"». Mutant: the name hashed
  into the shape (another set id).
- `w14s2_wloud_refused` (L7638). QMS's three lines exactly TRACE's
  («"mr: refuge 1 \"Bob's gift\" has no seat of creator alice's»…); QMS3
  «(refuges 2 too)»; QSG «"mr: refuge 0 has no seat of creator alice's,
  …"». Mutant: <q> not reaching W-LOUD.
- `w14s2_wloud_flag` (L7639). QMSF: «"warning: refuge 1 \"Bob's gift\":
  creator alice can never spend it or take it back
  (--accept-creator-cannot-spend): no seat of it is alice's, and no
  spending path of it has only seeds alice can regrow"» once; alice's
  kit right after refuge 1's alone-spend table; the re-mint items list
  the flag. Mutant: the flag left out of the re-mint consent list.
- `w14s2_refuges_block_multi` (L7652). QMSF's block as TRACE, «"refuge 0
  \"Family\" (shape 0, id c34ab4d0): 2 spending paths"», «"  refuge 1 is
  fixed: its coins stay where they are; no migration"», no «"shape <k>:
  "» tag. Mutant: the per-shape "shape <k>: " tag kept on the block's
  lines.
- `w14s2_carry_over_no_names` (L7659). The successor: `--supersedes
  <QMSF> --replace @1` with Q's network and tip, `--no-other-addenda`,
  `--no-other-cards-on-these-paths`, `--keys` K0 and the new seat's key
  at its computed round (r2 S2 M-2's fix), bob's new seed by `--word1`,
  the roles and the flag, as TRACE; its block «refuge 0 (shape 0, id …)»,
  no name, no "is fixed". Mutant: <q> printed as ` ""` for a refuge
  without a name.
- `w14s2_gift_presets` (L7667). The preset lines as TRACE; G16 «"warning:
  refuge 0 \"Dana's gift\" is a single-key gift with no executor path: if
  dana's seed is lost before the date, nobody can spend it"» (the named
  block) and the `alice=creator:A` leg's «(dana: the first role in
  `--role` order that lists A and is not the creator)». Mutant: <recipient>
  the first role listing the seat (alice).
- `w14s2_help_lines` (L7630). Every *Help lines* line in `mr create
  --help` once, exactly; `mr upgrade --help` its three. Mutant: `upgrade
  --help` without the flag's line.
- **plan** `w14s2_wloud_flag_two_refuges` (W; §5c *A refuge the creator
  holds no seat of*, L16173; Quote «One flag admits every refuge that
  needs it»; not printed). QMS3 plus `--accept-creator-cannot-spend`:
  exit 0; stderr holds, once each and in this order, «warning: refuge 1
  \"Bob's gift\": creator alice can never spend it or take it back
  (--accept-creator-cannot-spend): no seat of it is alice's, and no
  spending path of it has only seeds alice can regrow» and "warning:
  refuge 2: creator alice can never spend it or take it back
  (--accept-creator-cannot-spend): no seat of it is alice's, and no
  spending path of it has only seeds alice can regrow". RED: QMS3's file
  refused at its `name` line (not a block key). Mutant: one warning for
  the run (the lowest refuge's).
- **plan** `w14s2_shapes_name_unicode_length` (P; §7 `create` *Refuge
  names and FIXED*, L27666; Quote «(Unicode scalar values)»; not
  printed). QMSF's command with block 0's name line `name` and 40 × "é":
  exit 0, every kit's block holding the line 'refuge 0 "é…é" (shape 0, id
  c34ab4d0): 2 spending paths' (40 × "é"); with 41 × "é": exit 1,
  "mr: `--shapes` line 1 (block 0): refuge name \"é…é\" has 41
  characters: a name has 1 … 40" (41 × "é"). RED: `name` is not a block
  key. Mutant: the length counted in bytes (40 × "é" refused, 80 bytes).

**Step 8**
- `w14s2_extra_plate_check_one_seed_runs` (L7616). «"for seed A: run `mr
  verify MR1_CARD --network regtest --keys \"EXTRA_PLATE_1\"
  \"EXTRA_PLATE_2\"` before storing them»… and the item, no `--seeds
  \"\"`, no «EVERY_SEED_BUT_A»; followed, «plate 1 → seat @0,
  sc:ee76-5188-c145-ada8-951a-8b77-b6a0-af01». RED: today's `--seeds ""`
  (filled, «"mr: seed 1 is empty: a stray comma? remove it, or give the
  seed's words"»). Mutant: today's form kept.
- `w14s2_extra_plate_check_addendum_keeps_seeds_runs` (L7617). The
  addendum ffb140c066effe1e keeps both `--seeds` forms; followed,
  «plate 1 → seat @1, sc:109a-d0cb-1d0b-d98e-e7c1-a82f-54eb-1225»;
  without `--seeds`, «"mr: seat @0, letter A: no seed and no plate
  given"». PASSES at RED. Mutant: P3's reading, `extra_plate_seeds.len()
  == 1` (followed, exit 1).
- `w14s2_preset_delta_line_shapes_block` (L7661). Set id
  a618a346a564a519, «"delta: 26,280 blocks"», no line beginning «Δ = ».
  RED: the line «Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5
  minutes per block, from the preset» is printed (since GREEN 1; before
  step 1, «"Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from
  the preset"»). Mutant: the Δ line's condition unchanged.

### The gate's row list

Every row the gate runs by exact name (`-E 'test(/(^|::)<row>$/)'`),
with its expected match count (measured with `cargo nextest list` at this
plan's head: each "changes" and "control" name matches once but
`every_test_file_is_listed`, once per crate). "new" rows are MISSING
until their RED commit; a "changes" row fails from its first RED to that
step's GREEN.

<!-- gate-rows-begin -->
| Row | Step | Kind | Count |
|---|---|---|---|
| `w14s2_height_band_codec` | 1 | new | 1 |
| `w14s2_delta_band` | 1 | new | 1 |
| `w14s2_band_create` | 1 | new | 1 |
| `w14s2_band_readers` | 1 | new | 1 |
| `w14s2_band_other_sites` | 1 | new | 1 |
| `w14s2_root_letters_none_reason_first` | 1 | new | 1 |
| `w14s2_role_unknown_text` | 2 | new | 1 |
| `w14s2_role_no_role_refusal` | 2 | new | 1 |
| `w14s2_role_gift_spends_today` | 2 | new | 1 |
| `w14s2_gift_hot_child_note` | 2 | new | 1 |
| `w14s2_role_gift_hot_refused` | 2 | new | 1 |
| `w14s2_role_gift_hot_parent` | 2 | new | 1 |
| `w14s2_role_multi_duplicate` | 2 | new | 1 |
| `w14s2_role_multi_duplicate_cosigner_token` | 2 | new | 1 |
| `w14s2_move_step2_executor_runs` | 2 | new | 1 |
| `w14s2_gift_kit_notes_heir_forms_codec` | 2 | new | 1 |
| `w14s2_executor_hot_child_note` | 2 | new | 1 |
| `w14s2_gift_spends_today_seat_map_tail` | 2 | new | 1 |
| `w14s2_executor_no_heir_checks` | 2 | new | 1 |
| `w14s2_refuges_block_text` | 3 | new | 1 |
| `w14s2_refuges_block_who_forms` | 3 | new | 1 |
| `w14s2_iat_table` | 3 | new | 1 |
| `w14s2_alone_spend_table` | 3 | new | 1 |
| `w14s2_alone_spend_over_cap` | 3 | new | 1 |
| `w14s2_alone_spend_needs_line` | 3 | new | 1 |
| `w14s2_role_multi_kits` | 3 | new | 1 |
| `w14s2_refuges_block_time_lock` | 3 | new | 1 |
| `w14s2_role_trailing_colons` | 4 | new | 1 |
| `w14s2_role_no_creator_text` | 4 | new | 1 |
| `w14s2_role_parse_codec` | 4 | new | 1 |
| `w14s2_wregrow_two_roots` | 4 | new | 1 |
| `w14s2_wregrow_two_roots_runs` | 4 | new | 1 |
| `w14s2_wregrow_addendum` | 4 | new | 1 |
| `w14s2_wloud_order` | 4 | new | 1 |
| `w14s2_wloud_wregrow_mixed_order` | 4 | new | 1 |
| `w14s2_at4_creator_other_refuge_runs` | 4 | new | 1 |
| `w14s2_wloud_upgrade` | 4 | new | 1 |
| `w14s2_upgrade_flag_accept_creator_cannot_spend` | 4 | new | 1 |
| `w14s2_stdout_tables` | 4 | new | 1 |
| `w14s2_preset_menu` | 5 | new | 1 |
| `w14s2_delta_default` | 5 | new | 1 |
| `w14s2_gift_preset_lag` | 5 | new | 1 |
| `w14s2_role_executor_kits` | 5 | new | 1 |
| `w14s2_at52_executor` | 5 | new | 1 |
| `w14s2_role_gift_no_every_seat` | 5 | new | 1 |
| `w14s2_gift_later_plate_check_runs` | 5 | new | 1 |
| `w14s2_role_creator_other_token` | 5 | new | 1 |
| `w14s2_closing_checklist_new_roles` | 5 | new | 1 |
| `w14s2_closing_checklist_runs` | 5 | new | 1 |
| `w14s2_t6_new_tokens` | 5 | new | 1 |
| `w14s2_create_flag_accept_creator_cannot_spend` | 5 | new | 1 |
| `w14s2_wregrow_one_root` | 5 | new | 1 |
| `w14s2_wregrow_one_root_runs` | 5 | new | 1 |
| `w14s2_wloud_flag_unneeded` | 5 | new | 1 |
| `w14s2_bare_creator_kit` | 5 | new | 1 |
| `w14s2_at4_bare_creator_runs` | 5 | new | 1 |
| `w14s2_at53_bare_creator_runs` | 5 | new | 1 |
| `w14s2_closing_first_line_bare_creator_runs` | 5 | new | 1 |
| `w14s2_g17_revocable` | 5 | new | 1 |
| `w14s2_heir_card_gift_modes` | 6 | new | 1 |
| `w14s2_role_gift_kit` | 6 | new | 1 |
| `w14s2_gift_root_plate_check_runs` | 6 | new | 1 |
| `w14s2_heir_card_executor_target` | 6 | new | 1 |
| `w14s2_gift_every_seat_recovery_runs` | 6 | new | 1 |
| `w14s2_gift_upgrade_md1_copy` | 6 | new | 1 |
| `w14s2_role_multi_bag_lines` | 6 | new | 1 |
| `w14s2_gift_later_no_plate_check_runs` | 6 | new | 1 |
| `w14s2_shapes_fixed` | 7 | new | 1 |
| `w14s2_shapes_name_refusals` | 7 | new | 1 |
| `w14s2_shapes_name_not_on_card` | 7 | new | 1 |
| `w14s2_wloud_refused` | 7 | new | 1 |
| `w14s2_wloud_flag` | 7 | new | 1 |
| `w14s2_refuges_block_multi` | 7 | new | 1 |
| `w14s2_carry_over_no_names` | 7 | new | 1 |
| `w14s2_gift_presets` | 7 | new | 1 |
| `w14s2_help_lines` | 7 | new | 1 |
| `w14s2_wloud_flag_two_refuges` | 7 | new | 1 |
| `w14s2_shapes_name_unicode_length` | 7 | new | 1 |
| `w14s2_extra_plate_check_one_seed_runs` | 8 | new | 1 |
| `w14s2_extra_plate_check_addendum_keeps_seeds_runs` | 8 | new | 1 |
| `w14s2_preset_delta_line_shapes_block` | 8 | new | 1 |
| `api_create_owner_heir` | 1 | changes | 1 |
| `api_export_owner_heir` | 1 | changes | 1 |
| `api_parity_create_hot_child` | 1 | changes | 1 |
| `api_parity_create_owner_heir` | 1 | changes | 1 |
| `api_parity_export_restore` | 1 | changes | 1 |
| `b1_address_shape_summary_member_values` | 1 | changes | 1 |
| `fi_card_create_epoch1_chain_moves_by_room` | 1 | changes | 1 |
| `fi_card_epoch0_addresses_unchanged` | 1 | changes | 1 |
| `fi_card_sibling_and_history_one_shape_output_unchanged` | 1, 5 | changes | 1 |
| `fi_create_root_t6_no_role_form` | 2 | changes | 1 |
| `fj1_add_eight_shapes_refused` | 4 | changes | 1 |
| `fj1_add_hot_and_bundle_flags_usage` | 4 | changes | 1 |
| `fj1_add_makes_addendum` | 4 | changes | 1 |
| `fj1_add_parent_is_addendum_then_runs` | 4 | changes | 1 |
| `fj1_add_sibling_exemption` | 4 | changes | 1 |
| `fj1_first_card_bytes_unchanged` | 1 | changes | 1 |
| `fj1_first_card_outputs_gain_only_j1_lines` | 1, 3, 5, 6 | changes | 1 |
| `fj1_kit_addendum_check_line_names_parent` | 4 | changes | 1 |
| `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | 4 | changes | 1 |
| `fj1_at11_unused_parent_seat_seed` | 4 | changes | 1 |
| `fj1_chain_contiguity_gap_refused_then_runs` | 4 | changes | 1 |
| `fj1_chain_contiguity_overlap_refused` | 4 | changes | 1 |
| `fj1_chain_contiguity_warned_in_recovery_verbs` | 4 | changes | 1 |
| `fj1_chain_room_is_the_chains` | 4 | changes | 1 |
| `fj1_child_check_chain_checks_first` | 4 | changes | 1 |
| `fj1_child_flag_card` | 4 | changes | 1 |
| `fj1_decode_link_line_addendum` | 4 | changes | 1 |
| `fj1_stub_at10_card_not_parent` | 4 | changes | 1 |
| `fj1_x2_unused_parent_seats_need_no_key` | 4 | changes | 1 |
| `fj1_succ_contiguity_by_kind` | 4 | changes | 1 |
| `fj1_succ_overlap_with_new_seats_refused` | 4 | changes | 1 |
| `fj2_root_outputs_gain_only_j2_lines` | 1, 3, 6 | changes | 1 |
| `fj2_t21_at28_privacy_only` | 3 | changes | 1 |
| `fj2_t21_rehearsal_line_successor` | 3 | changes | 1 |
| `fj2_t21_two_roots` | 3 | changes | 1 |
| `fj2_t21_unused_root_plate` | 3 | changes | 1 |
| `fj3_at47_check3_form` | 4 | changes | 1 |
| `fj3_at48_older_epoch_once` | 1 | changes | 1 |
| `fj3_at48_time_and_both_forms` | 1 | changes | 1 |
| `fj3_od_at43_compromised_older_epoch` | 1 | changes | 1 |
| `fj3_od_at43_older_epoch_above_e_s` | 1 | changes | 1 |
| `fj3_od_at43_reads_e_s` | 1 | changes | 1 |
| `fj3_od_at48_reads_e_s` | 1 | changes | 1 |
| `fj3_od_e_s_past_slot_end` | 1 | changes | 1 |
| `fj3_om_at43_not_compromised_older_epoch` | 1 | changes | 1 |
| `fj3_kit_at52_at73` | 3 | changes | 1 |
| `fj3_kit_at52_creator_named` | 3 | changes | 1 |
| `fj3_kit_at52_heir_list` | 3 | changes | 1 |
| `fj3_kit_at52_no_heir` | 3 | changes | 1 |
| `fj3_kit_at72` | 3, 4 | changes | 1 |
| `fj3_kit_at72_later_card_room0` | 3 | changes | 1 |
| `fj3_kit_at72_upgrade` | 3 | changes | 1 |
| `fj3_kit_at73_every_kit` | 3 | changes | 1 |
| `fj3_kit_outputs_gain_only_j3_lines` | 1, 3, 6 | changes | 1 |
| `fj3_chain_warnings` | 4 | changes | 1 |
| `fj3_destroyed_at43_time_forms` | 1 | changes | 1 |
| `fj3_flag_card_one_value` | 4 | changes | 1 |
| `fj3_refuse_steps_order` | 4 | changes | 1 |
| `fj3_address_renumbered_member_lines` | 1 | changes | 1 |
| `fj3_member_renumbered_guard_texts` | 1 | changes | 1 |
| `fj3_member_renumbered_member_lines` | 1 | changes | 1 |
| `fx_export_history_advice_names_a_shape_without_axis` | 1 | changes | 1 |
| `fx_export_mixed_card_default_scan_reaches_later_shape_epochs` | 1 | changes | 1 |
| `gs_create_height31_output_unchanged` | 1, 3 | changes | 1 |
| `gs_decode_marked_card_output_unchanged` | 1 | changes | 1 |
| `jf2_30_height_at_or_below_tip_reached_not_dated` | 1 | changes | 1 |
| `jf2_30_pre_genesis_height_one_undated` | 1 | changes | 1 |
| `jf2_31_member_prints_each_deadline_once` | 1 | changes | 1 |
| `jf2_49_for_spend_wait_in_days` | 1 | changes | 1 |
| `jf2_s1_decode_dates_deadlines_off_mainnet` | 1 | changes | 1 |
| `jf2_s3_current_prints_deadline_and_lead` | 1 | changes | 1 |
| `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip` | 1 | changes | 1 |
| `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` | 8 | changes | 1 |
| `jf5_n_heir_card_refusals_list_the_role_names` | 6 | changes | 1 |
| `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values` | 2 | changes | 1 |
| `jf15_member_forspend_partial_signer_named` | 1 | changes | 1 |
| `jf15_member_forspend_paths_by_given` | 1 | changes | 1 |
| `jf8_export_impossible_tip_no_dates` | 1 | changes | 1 |
| `jf9_verify_commands_name_card` | 2 | changes | 1 |
| `jfm_create_relative_opening_said` | 1 | changes | 1 |
| `m10a_c1_vec_creator_ABH` | 3 | changes | 1 |
| `m10a_c1_vec_creator_only_2of3` | 3 | changes | 1 |
| `m10a_c1_vec_partial_keyed` | 3 | changes | 1 |
| `m10a_hot_cold_path_locked_text` | 1 | changes | 1 |
| `m10a_hot_vec_no_cold_owner_key` | 3 | changes | 1 |
| `m10a_hot_vec_parent_own_letter` | 3 | changes | 1 |
| `m10a_kit_creator_letters_mandatory` | 4 | changes | 1 |
| `m10a_kit_no_creator_refused` | 4 | changes | 1 |
| `m10a_kit_role_grammar` | 2 | changes | 1 |
| `m10a_kit_vec_card_length` | 3 | changes | 1 |
| `m10a_kit_vec_heir_older2400_passes` | 3 | changes | 1 |
| `m10a_kit_vec_hot_branch_after1300000` | 1, 3 | changes | 1 |
| `m10a_kit_vec_or_i_older5000` | 3 | changes | 1 |
| `m10a_kit_vec_owner_heir_hot_every_seat` | 3 | changes | 1 |
| `m10a_kit_vec_r21i3_hot_kit` | 3 | changes | 1 |
| `m10a_kit_vec_roles_basic` | 3 | changes | 1 |
| `m10a_kitnote_cheap_wallet_not_restorable` | 1 | changes | 1 |
| `m10a_kitnote_hot_empty_list_form` | 1 | changes | 1 |
| `m10a_kitnote_hot_upgrade_00_today` | 1 | changes | 1 |
| `m10a_kitnote_placement_order` | 3 | changes | 1 |
| `m10a_kits_refusal_vectors_replay` | 2, 4 | changes | 1 |
| `m10a_corpus_committed` | 1, 2, 3, 4 | changes | 1 |
| `m11_address_compromised_row_paths` | 1 | changes | 1 |
| `m11_decode_output_fields` | 1 | changes | 1 |
| `m11_golden_address` | 1 | changes | 1 |
| `m11_golden_current` | 1 | changes | 1 |
| `m11_golden_decode_units` | 1 | changes | 1 |
| `m11_golden_member` | 1 | changes | 1 |
| `m11_member_lockup_retest` | 1 | changes | 1 |
| `m11_member_output_fields` | 1 | changes | 1 |
| `m11_member_print_migration_deadline` | 1 | changes | 1 |
| `m11_member_print_path_opens` | 1 | changes | 1 |
| `m12_golden_export_oh_history` | 1 | changes | 1 |
| `m12_golden_export_oh_plates` | 1 | changes | 1 |
| `m12_golden_export_r21_seeds` | 1 | changes | 1 |
| `m13a_create_flag_delta_blocks` | 1 | changes | 1 |
| `m13a_create_flag_template_preset` | 5 | changes | 1 |
| `m13a_create_preset_default_delta` | 1 | changes | 1 |
| `m13a_create_vec_presets_six` | 5 | changes | 1 |
| `m13a_create_flag_accept_deadline` | 1 | changes | 1 |
| `m13a_create_flag_far_slot` | 1 | changes | 1 |
| `m13a_create_flag_lockup_slot` | 1 | changes | 1 |
| `m13a_create_preset_menu_privacy` | 1, 5 | changes | 1 |
| `m13a_create_print_last_valid_epoch` | 1 | changes | 1 |
| `m13a_create_suggest_delta_default` | 1 | changes | 1 |
| `m13a_create_flag_role` | 2 | changes | 1 |
| `m13a_create_kitnote_placement_creator_lines` | 3 | changes | 1 |
| `m13a_create_role_mandatory` | 2 | changes | 1 |
| `m13a_create_print_order_of_move` | 2 | changes | 1 |
| `pr42_sibling_order_step2_bare` | 2 | changes | 1 |
| `m13a_fold_r5_block_table_not_masked` | 1, 3 | changes | 1 |
| `m13a_fold_r5_decaying_units_unchanged` | 1, 3 | changes | 1 |
| `m13a_fold_r5_flag_value_positional_form` | 2 | changes | 1 |
| `m13a_fold_r5_golden_create_unchanged` | 1, 3, 5 | changes | 1 |
| `m13a_fold_r5_nums_template_unchanged` | 1, 3 | changes | 1 |
| `m13a_fold_r5_older12_template_unchanged` | 1, 3 | changes | 1 |
| `m13a_fold_r5_role_beside_phrase_word` | 1, 3 | changes | 1 |
| `m13a_fold_r5_stress_template_unchanged` | 1, 3 | changes | 1 |
| `m13a_fold_r5_word1_block_line_kept` | 1, 3 | changes | 1 |
| `m13a_fold_set_end_epoch_separator` | 1 | changes | 1 |
| `m13b_upgrade_flag_delta` | 1 | changes | 1 |
| `m13b_upgrade_print_00_deadlines_sweep` | 1 | changes | 1 |
| `m13b_upgrade_sweep_trigger_text` | 1 | changes | 1 |
| `m13b_upgrade_flag_role` | 2 | changes | 1 |
| `m15_offline_presets_and_q13` | 1 | changes | 1 |
| `corpus_drift_gate` | 1, 2, 3, 4 | changes | 1 |
| `m9_corpus_committed` | 1 | changes | 1 |
| `m9_guard_anchor_range_vs_tip` | 1 | changes | 1 |
| `m9_guard_consented_print_scope` | 1 | changes | 1 |
| `m9_guard_dates_9min` | 1 | changes | 1 |
| `m9_guard_deadline` | 1 | changes | 1 |
| `m9_guard_delta_duration` | 1 | changes | 1 |
| `m9_guard_far_lock_date_by_path` | 1 | changes | 1 |
| `m9_guard_far_lock_prints` | 1 | changes | 1 |
| `m9_guard_lockup` | 1 | changes | 1 |
| `m9_guard_min_delta` | 1 | changes | 1 |
| `m9_guard_ownwallet_whole_range` | 1 | changes | 1 |
| `m9_guard_readings_prints` | 1 | changes | 1 |
| `m9_guard_readings_set_end` | 1 | changes | 1 |
| `m9_guard_reorder` | 1 | changes | 1 |
| `m9_guard_set_end` | 1 | changes | 1 |
| `m9_guard_set_end_override_print` | 1 | changes | 1 |
| `m9_guard_set_end_warn` | 1 | changes | 1 |
| `m9_guard_vec_ownwallet_narrow_interval` | 1 | changes | 1 |
| `p13s_at53_after_move_runs` | 4 | changes | 1 |
| `p13s_move_step2_cosigner_runs` | 2 | changes | 1 |
| `p13s_move_step2_helper_runs` | 2 | changes | 1 |
| `p13s_move_step2_text` | 2 | changes | 1 |
| `pe_create_height_table_output_unchanged` | 1, 3 | changes | 1 |
| `m13b_upgrade_flag_heir_card` | 6 | changes | 1 |
| `pr31_create_heir_card_refusals_in_order` | 6 | changes | 1 |
| `pr31_kits_heir_card_modes_order` | 6 | changes | 1 |
| `m13a_create_flag_check_all_epochs` | 1 | changes | 1 |
| `m13b_upgrade_flag_check_all_epochs` | 1 | changes | 1 |
| `pr32_create_capped_line_and_range` | 1 | changes | 1 |
| `pr32_guard_capped_sweep_line_and_range` | 1 | changes | 1 |
| `pr32_handout_refuses_past_cap` | 1 | changes | 1 |
| `pr34_remint_note_upgrade_variant` | 6 | changes | 1 |
| `pr39_coldcard_presets_and_row_ops` | 5 | changes | 1 |
| `pr43_remint_heir_card_modes` | 6 | changes | 1 |
| `pr49_far_lock_refusal_leads_with_far_path` | 1 | changes | 1 |
| `w14s1_successor_rehearsal_line_per_root` | 3 | changes | 1 |
| `every_test_file_is_listed` | 1 | control | 2 |
| `pr41_placeholder_unengraved_cosigner` | 8 | control | 1 |
| `jf9_unengraved_verify_lines_name_card` | 8 | control | 1 |
<!-- gate-rows-end -->

## 6. Tests that change

§11.2's list (L35212), 182 tests in 53 files, each placed in the RED
commit of every step that changes its output (D6), at the value its tags
give (§11.2's tag rules, L35244-L35295): **d** a preset run without
`--delta-blocks` makes a card of Δ 52,560 (the build's run's values;
D5); **b** each date of a height in its site's form, Δ's duration its
band; **k** the refuges block and tables where §5c puts them; **t2** the
new text named; **c2** the run gains `--accept-creator-cannot-spend` (in
the shared helper), its stderr W-LOUD's warning, its creator kit's notes
that line, its re-mint items the flag; **p** the gift presets in a
preset list, §7's privacy text; **r3** the extras check of a one-seed
card without `--seeds`. A tag gives its step: d and b step 1, k step 3,
c2 step 4, p step 5, r3 step 8; t2 the step of its text (column 5). The
gate (§10 step 12) checks that this table equals §11.2's list and that
each test's steps hold its tags' steps. None is deleted.

Notes:
1. `m13a_create_preset_default_delta`'s given-Δ leg gives `--delta-blocks
   65536` and expects `Some(65_536)` and no "from the preset" line;
   `m13a_create_suggest_delta_default`'s first leg expects «"the suggested
   delta is 52,560 blocks (or 31,536,000 s)"», its `oh()` leg becomes
   «`lacks(&o, "the suggested delta is")`», its preset leg unchanged
   (§11.2 L35285-L35290).
2. `m13a_create_role_mandatory`: the no-role leg "create needs a --role
   per participant: NAME=creator|heir|cosigner|executor|gift:SEEDS,
   NAME=creator, NAME=executor or NAME=helper" (§11.2's «<verb> needs a
   --role per participant» with "create"), read by its `has` without
   "mr: "; its last leg (`alice=creator:A,B` with `alice=heir:C`)
   «"role alice=heir: alice is the creator, and the creator holds no other
   role: give alice one `--role` value, `alice=creator:LETTERS` with every
   seed alice's kit holds, or `alice=creator` when alice holds no seed of
   this card"» (§11.2 L35330).
3. `m10a_kit_creator_letters_mandatory`: "alice=creator" parses as a
   creator with no letters (row `w14s2_role_parse_codec`'s reading, §5c's
   creator bullet), "alice=creator:" gives the trailing-colon text «role
   <name>=creator: a trailing `:` with no letters» filled for alice; its
   `run` leg unchanged. Its corpus vector `m10a_refuse_role_letters_mandatory`
   (case `alice=creator` on a card of seeds A, B and H) is re-derived and
   holds the refusal the build gives for that case (no role then lists A,
   B or H; a case no longer refused is a stop) (r2 S3 M-2).
4. `m10a_kit_role_grammar`: the six-token reason «unknown role `<role>`
   (creator, heir, cosigner, executor, gift or helper)»; its
   `alice=creator:A,B,H` with `alice=heir:H` case takes the
   creator-and-another-token text as note 2's, for alice=heir.
5. The corpus tests (`m1_cli::corpus_drift_gate`,
   `m9_cost::m9_corpus_committed`, `m10a_seeds::m10a_corpus_committed`) and
   `m10a_kits_refusal_vectors_replay` pass once the committed corpus is
   re-derived (D5) at the steps given, the `m10a_refuse_role_*` vectors
   with it.
6. `pr39_cheapest_form`'s `PRESETS` and `m13a_create_core`'s `PRESETS`
   (read by `m13a_create_flag_template_preset` and
   `m13a_create_vec_presets_six`) gain the four gift presets after
   `3of5-2heirs-tr`, in §7's order, with §7's table values (units 2, «0
   recipient, 1 executor» for `gift` and `gift-tr`; 1, «0 recipient» for
   `gift-solo` and `gift-solo-tr`); `m13a_common::preset_template` gains
   their templates; the golden lists of `fi1_cards`, `m15_offline` and
   `m13a_create_vec_preset_weights` are unchanged.
7. `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each`: its
   `Unengraved` literal (`extra_plate_seeds: vec!['A']`) is a one-seed card
   (MD-3 (b)); its line becomes "run `mr verify MR1_CARD --network testnet
   --keys \"EXTRA_PLATE_1\" \"EXTRA_PLATE_2\"` before storing them …",
   as fold r3's probe printed it.

<!-- tests-begin -->
| Test | File | Tags | Steps | New value |
|---|---|---|---|---|
| `api_create_owner_heir` | `api` | d | 1 | as its tags give |
| `api_export_owner_heir` | `api` | b | 1 | as its tags give |
| `api_parity_create_hot_child` | `api_parity` | d | 1 | as its tags give |
| `api_parity_create_owner_heir` | `api_parity` | d | 1 | as its tags give |
| `api_parity_export_restore` | `api_parity` | b | 1 | as its tags give |
| `b1_address_shape_summary_member_values` | `b1_items` | d | 1 | as its tags give |
| `fi_card_create_epoch1_chain_moves_by_room` | `fi1_cards` | d | 1 | as its tags give |
| `fi_card_epoch0_addresses_unchanged` | `fi1_cards` | b | 1 | as its tags give |
| `fi_card_sibling_and_history_one_shape_output_unchanged` | `fi1_cards` | d,p | 1, 5 | as its tags give |
| `fi_create_root_t6_no_role_form` | `fi6_create_root` | t2 | 2 | t2: T6's no-role form |
| `fj1_add_eight_shapes_refused` | `fj1_add` | c2 | 4 | as its tags give |
| `fj1_add_hot_and_bundle_flags_usage` | `fj1_add` | c2 | 4 | as its tags give |
| `fj1_add_makes_addendum` | `fj1_add` | c2 | 4 | as its tags give |
| `fj1_add_parent_is_addendum_then_runs` | `fj1_add` | c2 | 4 | as its tags give |
| `fj1_add_sibling_exemption` | `fj1_add` | c2 | 4 | as its tags give |
| `fj1_first_card_bytes_unchanged` | `fj1_guard` | d | 1 | as its tags give |
| `fj1_first_card_outputs_gain_only_j1_lines` | `fj1_guard` | b,d,k,p,t2 | 1, 3, 5, 6 | t2: the re-mint item's heir card modes |
| `fj1_kit_addendum_check_line_names_parent` | `fj1_kits` | c2 | 4 | as its tags give |
| `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | `fj1_kits` | c2 | 4 | as its tags give |
| `fj1_at11_unused_parent_seat_seed` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_chain_contiguity_gap_refused_then_runs` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_chain_contiguity_overlap_refused` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_chain_contiguity_warned_in_recovery_verbs` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_chain_room_is_the_chains` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_child_check_chain_checks_first` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_child_flag_card` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_decode_link_line_addendum` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_stub_at10_card_not_parent` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_x2_unused_parent_seats_need_no_key` | `fj1_read` | c2 | 4 | as its tags give |
| `fj1_succ_contiguity_by_kind` | `fj1_succ` | c2 | 4 | as its tags give |
| `fj1_succ_overlap_with_new_seats_refused` | `fj1_succ` | c2 | 4 | as its tags give |
| `fj2_root_outputs_gain_only_j2_lines` | `fj2_guard` | b,d,k,t2 | 1, 3, 6 | t2: the re-mint item's heir card modes |
| `fj2_t21_at28_privacy_only` | `fj2_t21` | k | 3 | as its tags give |
| `fj2_t21_rehearsal_line_successor` | `fj2_t21` | k | 3 | as its tags give |
| `fj2_t21_two_roots` | `fj2_t21` | k | 3 | as its tags give |
| `fj2_t21_unused_root_plate` | `fj2_t21` | k | 3 | as its tags give |
| `fj3_at47_check3_form` | `fj3_at47` | c2 | 4 | as its tags give |
| `fj3_at48_older_epoch_once` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_at48_time_and_both_forms` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_od_at43_compromised_older_epoch` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_od_at43_older_epoch_above_e_s` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_od_at43_reads_e_s` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_od_at48_reads_e_s` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_od_e_s_past_slot_end` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_om_at43_not_compromised_older_epoch` | `fj3_at47` | b | 1 | as its tags give |
| `fj3_kit_at52_at73` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at52_creator_named` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at52_heir_list` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at52_no_heir` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at72` | `fj3_kits` | k,t2 | 3, 4 | t2: the no-creator remedy |
| `fj3_kit_at72_later_card_room0` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at72_upgrade` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_at73_every_kit` | `fj3_kits` | k | 3 | as its tags give |
| `fj3_kit_outputs_gain_only_j3_lines` | `fj3_kits` | b,k,t2 | 1, 3, 6 | t2: the re-mint item's heir card modes |
| `fj3_chain_warnings` | `fj3_los` | c2 | 4 | as its tags give |
| `fj3_destroyed_at43_time_forms` | `fj3_los` | b | 1 | as its tags give |
| `fj3_flag_card_one_value` | `fj3_los` | c2 | 4 | as its tags give |
| `fj3_refuse_steps_order` | `fj3_los` | c2 | 4 | as its tags give |
| `fj3_address_renumbered_member_lines` | `fj3_member` | b | 1 | as its tags give |
| `fj3_member_renumbered_guard_texts` | `fj3_member` | b | 1 | as its tags give |
| `fj3_member_renumbered_member_lines` | `fj3_member` | b | 1 | as its tags give |
| `fx_export_history_advice_names_a_shape_without_axis` | `fx_export_epoch_axis` | b | 1 | as its tags give |
| `fx_export_mixed_card_default_scan_reaches_later_shape_epochs` | `fx_export_epoch_axis` | b | 1 | as its tags give |
| `gs_create_height31_output_unchanged` | `gs_items` | b,d,k | 1, 3 | as its tags give |
| `gs_decode_marked_card_output_unchanged` | `gs_items` | b | 1 | as its tags give |
| `jf2_30_height_at_or_below_tip_reached_not_dated` | `jf2_items` | b | 1 | as its tags give |
| `jf2_30_pre_genesis_height_one_undated` | `jf2_items` | b | 1 | as its tags give |
| `jf2_31_member_prints_each_deadline_once` | `jf2_items` | b | 1 | as its tags give |
| `jf2_49_for_spend_wait_in_days` | `jf2_items` | b | 1 | as its tags give |
| `jf2_s1_decode_dates_deadlines_off_mainnet` | `jf2_items` | b | 1 | as its tags give |
| `jf2_s3_current_prints_deadline_and_lead` | `jf2_items` | b | 1 | as its tags give |
| `jf3_r1_kit_note_reorder_only_warns_until_it_has_changed_at_the_tip` | `jf3_items` | d | 1 | as its tags give |
| `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` | `jf4_items` | r3 | 8 | note 7 |
| `jf5_n_heir_card_refusals_list_the_role_names` | `jf5_items` | t2 | 6 | t2: the `--heir-card` refusals |
| `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values` | `jf8_pr64` | t2 | 2 | t2: the move's step (2) |
| `jf15_member_forspend_partial_signer_named` | `jf_items` | b | 1 | as its tags give |
| `jf15_member_forspend_paths_by_given` | `jf_items` | b | 1 | as its tags give |
| `jf8_export_impossible_tip_no_dates` | `jf_items` | b | 1 | as its tags give |
| `jf9_verify_commands_name_card` | `jf_items` | t2 | 2 | t2: the move's step (2) |
| `jfm_create_relative_opening_said` | `jf_items` | b | 1 | as its tags give |
| `m10a_c1_vec_creator_ABH` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_c1_vec_creator_only_2of3` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_c1_vec_partial_keyed` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_hot_cold_path_locked_text` | `m10a_kits` | b | 1 | as its tags give |
| `m10a_hot_vec_no_cold_owner_key` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_hot_vec_parent_own_letter` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_creator_letters_mandatory` | `m10a_kits` | t2 | 4 | t2: note 3 |
| `m10a_kit_no_creator_refused` | `m10a_kits` | t2 | 4 | t2: the no-creator remedy |
| `m10a_kit_role_grammar` | `m10a_kits` | t2 | 2 | t2: note 4 |
| `m10a_kit_vec_card_length` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_vec_heir_older2400_passes` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_vec_hot_branch_after1300000` | `m10a_kits` | b,k | 1, 3 | as its tags give |
| `m10a_kit_vec_or_i_older5000` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_vec_owner_heir_hot_every_seat` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_vec_r21i3_hot_kit` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kit_vec_roles_basic` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kitnote_cheap_wallet_not_restorable` | `m10a_kits` | b | 1 | as its tags give |
| `m10a_kitnote_hot_empty_list_form` | `m10a_kits` | b | 1 | as its tags give |
| `m10a_kitnote_hot_upgrade_00_today` | `m10a_kits` | b | 1 | as its tags give |
| `m10a_kitnote_placement_order` | `m10a_kits` | k | 3 | as its tags give |
| `m10a_kits_refusal_vectors_replay` | `m10a_kits` | t2 | 2, 4 | t2: the m10a refusal vectors re-derived (note 5) |
| `m10a_corpus_committed` | `m10a_seeds` | b,k,t2 | 1, 2, 3, 4 | t2: the corpus re-derived (note 5) |
| `m11_address_compromised_row_paths` | `m11_address` | b | 1 | as its tags give |
| `m11_decode_output_fields` | `m11_decode` | b | 1 | as its tags give |
| `m11_golden_address` | `m11_golden` | b | 1 | as its tags give |
| `m11_golden_current` | `m11_golden` | b | 1 | as its tags give |
| `m11_golden_decode_units` | `m11_golden` | b | 1 | as its tags give |
| `m11_golden_member` | `m11_golden` | b | 1 | as its tags give |
| `m11_member_lockup_retest` | `m11_member` | b | 1 | as its tags give |
| `m11_member_output_fields` | `m11_member` | b | 1 | as its tags give |
| `m11_member_print_migration_deadline` | `m11_member` | b | 1 | as its tags give |
| `m11_member_print_path_opens` | `m11_member` | b | 1 | as its tags give |
| `m12_golden_export_oh_history` | `m12_golden` | b | 1 | as its tags give |
| `m12_golden_export_oh_plates` | `m12_golden` | b | 1 | as its tags give |
| `m12_golden_export_r21_seeds` | `m12_golden` | b | 1 | as its tags give |
| `m13a_create_flag_delta_blocks` | `m13a_create_core` | b | 1 | as its tags give |
| `m13a_create_flag_template_preset` | `m13a_create_core` | p | 5 | note 6 |
| `m13a_create_preset_default_delta` | `m13a_create_core` | b,d | 1 | note 1 |
| `m13a_create_vec_presets_six` | `m13a_create_core` | p | 5 | note 6 |
| `m13a_create_flag_accept_deadline` | `m13a_create_guard` | b | 1 | as its tags give |
| `m13a_create_flag_far_slot` | `m13a_create_guard` | b | 1 | as its tags give |
| `m13a_create_flag_lockup_slot` | `m13a_create_guard` | b | 1 | as its tags give |
| `m13a_create_preset_menu_privacy` | `m13a_create_guard` | d,p | 1, 5 | as its tags give |
| `m13a_create_print_last_valid_epoch` | `m13a_create_guard` | b | 1 | as its tags give |
| `m13a_create_suggest_delta_default` | `m13a_create_guard` | d | 1 | note 1 |
| `m13a_create_flag_role` | `m13a_create_kits` | t2 | 2 | t2: the six-token reason |
| `m13a_create_kitnote_placement_creator_lines` | `m13a_create_kits` | k | 3 | as its tags give |
| `m13a_create_role_mandatory` | `m13a_create_kits` | t2 | 2 | t2: note 2 |
| `m13a_create_print_order_of_move` | `m13a_create_sibling` | t2 | 2 | t2: the move's step (2) |
| `pr42_sibling_order_step2_bare` | `m13a_create_sibling` | t2 | 2 | t2: the move's step (2) |
| `m13a_fold_r5_block_table_not_masked` | `m13a_fold_r5` | b,d,k | 1, 3 | as its tags give |
| `m13a_fold_r5_decaying_units_unchanged` | `m13a_fold_r5` | b,k | 1, 3 | as its tags give |
| `m13a_fold_r5_flag_value_positional_form` | `m13a_fold_r5` | t2 | 2 | t2: the six-token reason, positional |
| `m13a_fold_r5_golden_create_unchanged` | `m13a_fold_r5` | b,d,k,p | 1, 3, 5 | as its tags give |
| `m13a_fold_r5_nums_template_unchanged` | `m13a_fold_r5` | b,k | 1, 3 | as its tags give |
| `m13a_fold_r5_older12_template_unchanged` | `m13a_fold_r5` | b,k | 1, 3 | as its tags give |
| `m13a_fold_r5_role_beside_phrase_word` | `m13a_fold_r5` | b,d,k | 1, 3 | as its tags give |
| `m13a_fold_r5_stress_template_unchanged` | `m13a_fold_r5` | b,k | 1, 3 | as its tags give |
| `m13a_fold_r5_word1_block_line_kept` | `m13a_fold_r5` | b,d,k | 1, 3 | as its tags give |
| `m13a_fold_set_end_epoch_separator` | `m13a_fold_review` | b | 1 | as its tags give |
| `m13b_upgrade_flag_delta` | `m13b_upgrade_guard` | b | 1 | as its tags give |
| `m13b_upgrade_print_00_deadlines_sweep` | `m13b_upgrade_guard` | b | 1 | as its tags give |
| `m13b_upgrade_sweep_trigger_text` | `m13b_upgrade_guard` | b | 1 | as its tags give |
| `m13b_upgrade_flag_role` | `m13b_upgrade_kits` | t2 | 2 | t2: the no-role refusal (`upgrade needs`) |
| `m15_offline_presets_and_q13` | `m15_offline` | d | 1 | as its tags give |
| `corpus_drift_gate` | `m1_cli` | b,d,k,t2 | 1, 2, 3, 4 | t2: the corpus re-derived (note 5) |
| `m9_corpus_committed` | `m9_cost` | b,d | 1 | the corpus re-derived (note 5) |
| `m9_guard_anchor_range_vs_tip` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_consented_print_scope` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_dates_9min` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_deadline` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_delta_duration` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_far_lock_date_by_path` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_far_lock_prints` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_lockup` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_min_delta` | `m9_guard` | b,d | 1 | as its tags give |
| `m9_guard_ownwallet_whole_range` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_readings_prints` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_readings_set_end` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_reorder` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_set_end` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_set_end_override_print` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_set_end_warn` | `m9_guard` | b | 1 | as its tags give |
| `m9_guard_vec_ownwallet_narrow_interval` | `m9_guard` | b | 1 | as its tags give |
| `p13s_at53_after_move_runs` | `p13s_items` | c2 | 4 | as its tags give |
| `p13s_move_step2_cosigner_runs` | `p13s_items` | t2 | 2 | t2: the move's step (2) |
| `p13s_move_step2_helper_runs` | `p13s_items` | t2 | 2 | t2: the move's step (2) |
| `p13s_move_step2_text` | `p13s_items` | t2 | 2 | t2: the move's step (2) |
| `pe_create_height_table_output_unchanged` | `pe_items` | b,d,k | 1, 3 | as its tags give |
| `m13b_upgrade_flag_heir_card` | `pr31_heir_cards` | t2 | 6 | t2: the `--heir-card` refusals |
| `pr31_create_heir_card_refusals_in_order` | `pr31_heir_cards` | t2 | 6 | t2: the `--heir-card` refusals |
| `pr31_kits_heir_card_modes_order` | `pr31_seatkey` | t2 | 6 | t2: the `--heir-card` refusals |
| `m13a_create_flag_check_all_epochs` | `pr32_guard_horizon` | b | 1 | as its tags give |
| `m13b_upgrade_flag_check_all_epochs` | `pr32_guard_horizon` | b | 1 | as its tags give |
| `pr32_create_capped_line_and_range` | `pr32_guard_horizon` | b | 1 | as its tags give |
| `pr32_guard_capped_sweep_line_and_range` | `pr32_guard_horizon` | b | 1 | as its tags give |
| `pr32_handout_refuses_past_cap` | `pr32_guard_horizon` | b | 1 | as its tags give |
| `pr34_remint_note_upgrade_variant` | `pr34_journeys_r4` | t2 | 6 | t2: the re-mint item's heir card modes |
| `pr39_coldcard_presets_and_row_ops` | `pr39_cheapest_form` | p | 5 | note 6 |
| `pr43_remint_heir_card_modes` | `pr43_journeys_r5` | t2 | 6 | t2: the re-mint item's heir card modes |
| `pr49_far_lock_refusal_leads_with_far_path` | `pr49_build` | b | 1 | as its tags give |
| `w14s1_successor_rehearsal_line_per_root` | `w14s1_cli` | k | 3 | as its tags give |
<!-- tests-end -->

**Batch 3's tests that stage 2 changes** (measured on step 0's merge at
`a0866aa3`, whose crates/ are batch 3's build head `1450a152`'s, by
stage2probe.py d, b2, k, t2, c2 and p against the gate's step 2 run; not
in §11.2's list, which was measured at `dd7cf5c7`, before batch 3):
`b3_items::b3_rerun_tip_export_runs` (d, b), step 1. Fixture AX's set id,
digest and export line take the values `mr` prints for AX's command with
`--delta-blocks 52560` (measured at base: set id `ebc472716a8bd4ff`,
digest `fc518cffeb2ddfee`; the run at AX's tip prints "epochs 0 … 5" and
deadlines from height 1,260,000 to height 1,522,800, the run at the
signet tip "epochs 0 … 0" and height 1,260,000 at both ends, each date
there still the 9-minute "≈" form). Each deadline's date takes site 1's
band form, computed as D5 says. In RED 1, batch 3's TRACE row of the
same name takes the same values in its Rule cell.

## 7. Coverage map

`design/PLAN_build_w14-stage2-coverage.tsv` (tab-separated: the spec
quote, its section, and a row, "covered by <row or test>", "step <n>:
<what>" for an obligation no test checks, or "not this plan's: <owner>")
maps every normative sentence of §11.2 and of each hunk spec PR #119 and
this branch's bookkeeping edit (`git diff dd7cf5c7..f15d02c1 --
design/SPEC_refugium_mr1.md`). The gate checks every quote against the
spec (and that none holds "E61"), every row and test name against this
plan, and every step against §4.

## 8. Build impact and FOLLOWUPS, by the step that closes them

| §11.2 Build impact | Step |
|---|---|
| (1) the tokens `executor` and `gift` | GREEN 2 |
| (2) one person, several roles | GREEN 2 |
| (3) `--heir-card` for a gift role; the no-mk1-plate forms | GREEN 6 |
| (4) a refuge the creator holds no seat of; the flag | GREEN 4 |
| (5) `--shapes` `name` and `fixed` | GREEN 7 |
| (6) the refuges block and tables | GREEN 3; closed GREEN 7 (its <q> and `fixed` line) |
| (7) the default Δ and its texts | GREEN 1; closed GREEN 5 (`PRESET_PRIVACY`) |
| (8) the date band and Δ's band | GREEN 1 |
| (9) the gift presets and G16 | GREEN 5 |
| (10) `upgrade` through the shared parser and kit builder | every step (D1); its flag GREEN 4; closed GREEN 6 |
| (11) item 11: nothing to build | — (RED 1 re-quotes `w14s1_hdr_horizon_vectors`) |
| (12) the toolkit manual's `mr` chapter | step 9; closed at the landing (toolkit PR merged, `ci/toolkit-manual.rev` moved) |
| (13) TRACE rows GREEN, re-quotes, owed lines, tests that change, the fold J bases | the REDs, goldens and GREENs; closed step 10 |
| (14) the typed results | not this plan's: typed-results PR |
| (15) review r3's two fixes | GREEN 8 |

Item entries: `w14s2-runs-owed` (1) to (17) at their rows' REDs (§9);
`w14-stage2-spec-r3-must-decides` MD-1 to MD-4 (in the spec since
`f15d02c1`; their rows GREEN at steps 7 and 8); MD-P1 and MD-P2 (§11;
decided, architect w14s2-plan-md; their rows GREEN at steps 4 and 2).

## 9. Runs allowlist

`w14s2-runs-owed`'s 17 rows (the 16 the spec listed and MD-3's
`w14s2_extra_plate_check_addendum_keeps_seeds_runs`) are all class (R): a
whole printed command (`mr verify`, `mr child`, `mr address`, `mr
export`), which the row's test takes from the printed text, fills and
runs; a text row (`w14s2_closing_checklist_new_roles`,
`w14s2_wregrow_one_root`, `w14s2_wregrow_two_roots`) runs the same
command as its `_runs` row (one helper). So the RED commit that writes
each row's test drops its owed line, and no row takes a `["<row>", "runs
nothing printed"]` line: repo CLAUDE.md's exceptions (as amended on
`plan/batch-3`, `433ad0f9`, which lands with batch 3 before this build)
give that line only to a row the FOLLOWUP marks partial-command advice
(P), and none of these is (P). Of §5's plan rows only
`w14s2_wloud_wregrow_mixed_order` and
`w14s2_gift_later_no_plate_check_runs` are about a printed command (D3):
listed "printed" in RED 4 and RED 6 and following their commands from
those REDs, they take no allowlist line. FOLLOWUPS `w14s2-runs-owed` is edited in this plan's PR to
say so (its *Classes* line). A row `trace-runs-check.py` flags as running
nothing printed is a stop.

## 10. The gate

`bash scripts/plan-gate-w14-stage2.sh` (env `CARGO_TARGET_DIR`, default
`/scratch/cache/w14-stage2-build-target`; `GATE_LOG_DIR`, default
`$CARGO_TARGET_DIR/plan-gate-w14-stage2`; `TOOLKIT_REPO`, default
`/scratch/code/shibboleth/mnemonic-toolkit`; `TOOLKIT_LINT_REV` to lint
another toolkit commit than the pin; `MR_BITCOIN_BIN`, default the nix
Core 31.1). Steps, each PASS / FAIL / OWED / SKIP: (1) toolchain; (2)
`cargo nextest run --locked --workspace --all-targets --all-features
--no-fail-fast`, captured once, grepped; (3) §5's rows, one nextest run
of their exact names, captured once: each row's PASS count against its
Count, MISSING when absent (OWED); (4) `cargo test --locked --workspace
--doc --all-features`; (5) `cargo fmt --all --check`; (6) `cargo clippy
--locked --workspace --all-targets --all-features -- -D warnings`; (7)
`RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
--document-private-items --all-features`; (8) `bash
ci/repro/vendor-freshness.sh`; (9) the trace job:
`test_trace_quote_check.py`, `trace-quote-check.py`,
`test_trace_runs_check.py`, `trace-runs-check.py`; (10) the owed lines
left in `scripts/trace-runs-allowlist.txt` and spec PR 119's 11 entries
in `scripts/trace-quote-allowlist.txt` (OWED until the REDs drop them);
(11) the coverage map; (12) the plan: every TRACE W14S2 row above *Typed
results* is in §5's list, every «…» quote of this plan occurs in the spec
or TRACE, §6's table equals §11.2's list with each test's steps its
tags'; (13) the CI `decide` job's checks; (14) the toolkit manual lint of
the `mr` chapter as CI's `manual-mr` job runs it; (15) the regtest rows
(`scripts/regtest-spend/run.sh`, Core checked to be Bitcoin Core); (16)
probe P3 (architect w14s2-freeze, MD-3 (c)): while crates/ is
`dd7cf5c7`'s, a patched worktree's suite against step 2's, PASS when only
the jf4 test fails beyond it; SKIP once crates/ moves. Exit 0: all PASS
or SKIP; 3: only OWED; 1: any FAIL. The script prints what it does not
cover.

## 11. Stop and ask (never choose)

- A measured output differs from TRACE or this plan, or a fixture does
  not build as TRACE says.
- A test outside §6's step list fails after a GREEN, or one of §5's rows
  fails at its RED for another reason than the one given (D2's case
  aside, named in the GREEN).
- A text the build must print is not in the spec.
- A golden commit's diff touches a file outside D5's, or a corpus change
  comes at a step other than 1, 2, 3 or 4.
- `trace-runs-check.py` flags a row as running nothing printed, or asks
  for an allowlist line (§9).
- A mutant passes its row and no assertion built from the spec's or
  TRACE's text makes it fail.
- The toolkit chapter has a hit for an old text §11.2 does not decide the
  new text of.
- Step 0's merge has a conflict of another shape, or the renumber's
  counts differ.

**Decided** (architect w14s2-plan-md, coordinator
`agent-reports/architect-2026-10-29-w14s2-plan-md.md`; no spec text
changes, no erratum): MD-P1 (a), GREEN 4's order (§4 step 4), row
`w14s2_wloud_wregrow_mixed_order`; MD-P2 (a), the token `cosigner`
whatever spelling was typed (the spec's reading of "one token"), row
`w14s2_role_multi_duplicate_cosigner_token`.

## 12. Order and landing

mr-batch-3 builds and merges **first** (architect batch3-grade (8)).
Spec PR #119 stays held (draft, never rebased). This plan's PR is from
`plan/w14-stage2`, base `spec/w14-stage2`. The build branch
`build/w14-stage2` is cut from `origin/master` after batch 3's merge,
with `plan/w14-stage2` merged in (`git merge-tree` first; never rebase),
and its first step renumbers the stage's provisional E61 and re-runs the
quote check (step 0). The toolkit PR (`build/mr-w14-stage2-manual`)
merges first; then `ci/toolkit-manual.rev` moves to that merge commit in
its own commit on `build/w14-stage2`; then the build PR's one green merge
carries #119, this plan's PR and the build, as #112 and #115 landed
(`coordinator/briefs/w14-stage1-landing.md`). Nothing here merges or
offers a PR for merge.

## 13. What the gate does not cover

- That a row's test asserts what its TRACE Rule cell says: a reviewer
  reads the tests against TRACE; the mutants (§5) are run by hand at each
  GREEN.
- The tests' failing at the RED commit for the stated reason: the
  builder pastes each failing line.
- That a golden commit's values are the spec's (D5's computations and
  the fj3 put-back check, by hand).
- CI's Windows and macOS jobs (CI runs them on the build PR's head).
- The toolkit's own `manual` workflow (`make audit`, the flag lint's
  mutation test, the PDF and HTML builds): step 9 runs it or its CI.
- Printed text in the toolkit chapter: its lint checks flags only.
- The API stub (`scripts/api-stub-check.sh`): the typed-results PR's.
- Probe P3 once the build has changed crates/ (step 16 then SKIPs; the
  build's own suite is the measurement).
- Spec sentences mapped "step <n>: …" in the coverage map: obligations
  no test checks (a reviewer reads the step's diff for each).
