# Plan: W-14 stage 3, root plates name letters (spec `SPEC_w14_stage3_root.md`)

Slim plan for one implementer (Sonnet, medium) in a git worktree off `master`.
Spec: `design/SPEC_w14_stage3_root.md` (closed at r3, landed by PR 158;
Q1 and Q2's texts added by this plan's PR):
sections 2-4 behaviour and texts, 8.1 (23 rows), 8.2 (tests that change), 9 (25
gate rows), 11 (25 build-impact items), 12 (rulings, settled), errata E70-E77.
This plan decides nothing a holder sees; the two points it could not decide,
Q1 and Q2, the architect decided ("Decided questions").

This plan holds no code. Machine-readable parts sit beside it:
`design/PLAN_w14s3-edits.tsv` (two spec/errata text edits),
`design/PLAN_w14s3-coverage.tsv` (spec sentence to row; 8.2 test, section 11
item and FOLLOWUPS entry to step), and the rows tables below (the gate reads
the step column of every `w14s3_` row from them).

## Scope, landing and stacking

- One build PR on `build/w14s3` in mnemonic-refugium, one PR in
  mnemonic-toolkit for the manual (step M, merged first), then the pin bump in
  the build PR (`ci/toolkit-manual.rev`, step B).
- `mr` gains one flag, `--accept-grown-cosigner` (`create`): the manual
  lockstep changes with it (G5). `crates/mr-cli/tests/synopses.txt` (a §7 copy at `9c0dc44` holding none of create's `--root` flags) and `flag_coverage.rs` do not change; `w14s3_create_g5_g6_root_form` covers the flag. `mr root --letters`
  and `mr child --letters` change help text and domain (G1, G3).
- This plan's PR edits `ci/code-docs-exempt.txt` (two script lines). The build
  PR edits `ci/toolkit-manual.rev` at step B and nothing else under `ci/` or
  `.github/`.
- Worktree not under `/tmp`; `$HOME/.cargo/bin` first in PATH; cargo 1.85.0;
  always `--locked`; `cargo nextest run`, never `--release`, with `-j 8` (full
  width OOMs); capture each run once to a file and grep it. mr-gui mutation
  runs need `MUTATION_GATE_JOBS=2`.

## Steps, in order

Each GREEN step is one commit (the FIX gate builds main plus the diff, so a
fold commit re-runs the head's own nextest). A test edit that is needed to keep
a crate compiling lands in the step whose production change breaks it (named in
the step); every other changed test waits for G8. After each step run
`bash scripts/plan-w14s3-gate.sh green STEP`: it checks that step's rows
(and every earlier step's) pass, every later row still fails, and the
FOLLOWUPS items of steps up to STEP are closed. Existing tests that assert old
texts fail between G1 and G8 by design; the gate does not look at them until G8.

- **P0 preflight.** Read the repo `CLAUDE.md` and `AGENTS.md`. Export
   `CARGO_TARGET_DIR` (a directory under `/scratch` for this worktree), then
   `cargo build --locked --bin mr`. Run `git fetch origin`, `bash scripts/plan-w14s3-gate.sh plan`
   (green) and, with `MR="$CARGO_TARGET_DIR/debug/mr"`, `bash scripts/w14s3-spec-gate.sh`
   (default mode: 21 rows run, 4 NOT RUN) and `--built` (18 FAIL, 3 ok:
   `w14s3_gate_t23_wrong_passphrase`, `w14s3_gate_other_root_plate`,
   `w14s3_gate_create_no_seat_remedy`). Record BASE as `git merge-base HEAD origin/master`.
- **P1 spec delta (one commit, text and FOLLOWUPS only).** Apply both rows of
   `design/PLAN_w14s3-edits.tsv` (T1 spec 3.2 wording, T2 errata E77 cite). Run
   `python3 scripts/plan-w14s3-check.py followups-apply` (it sets the owner line of each
   parked entry per the coverage tsv). Set `**Status:**` to `` `closed` `` in
   `w14s3-spec-r1-m4` and `w14s3-spec-r1-n1`. Then `bash scripts/plan-w14s3-gate.sh p1`.
- **R RED commit.** Add the tests and nothing that makes a RED row pass:
   - `crates/mr-cli/tests/w14s3_cli.rs`: one test per CLI row below (all CLI
     8.1 rows and the four CLI plan rows), each named exactly by its row and running the command the
     spec row or the table prints. Add its `#[path]` line to
     `crates/mr-cli/tests/all.rs` (`every_test_file_is_listed` fails otherwise).
     New signet fixtures come from `mr root` on fixed coin flips, as the spec gate builds them.
   - `crates/mr-codec/tests/w14s3_root.rs`: `w14s3_root_t4m_gone` and
     `w14s3_failure_kind_non_exhaustive` (a source read of
     `crates/mr-codec/src/api/typed.rs`); add its line to `crates/mr-codec/tests/all.rs`.
   - No production change, no stub: every RED row fails at run time on master.
   - TRACE: a section "W-14 stage 3: root plates name letters" in
     `design/TRACE_mr_v0_1.md` with one row per test (27), Quote cells uncited
     in the form `(SPEC_w14_stage3_root.md 3.1 G14)` (a Quote starting with "(" is never
     checked against `SPEC_refugium_mr1.md`). List in `scripts/trace-runs-rows.txt` each new row that `python3 scripts/trace-runs-check.py` flags: "printed" when the row is about a command `mr` prints (its test then runs that command), "not printed" otherwise. List `w14s3_child_no_card_every_letter` "printed": it is partial-command advice (spec section 10: the refusal prints `--letters B,C,D,E,F,G,H,I,J,K,L,M,N,O,P` as a flag, so its test types `child` itself). In this commit, append to `scripts/trace-runs-allowlist.txt` the comment line `# W-14 stage 3's partial-command advice rows (FOLLOWUP w14s3-build-impact item (23), class (P)):` and the line `["w14s3_child_no_card_every_letter", "runs nothing printed"]`. Add no other line to `scripts/trace-runs-allowlist.txt`. Any other "printed" row whose test cannot run its printed command is a STOP.
   - Gate: `bash scripts/plan-w14s3-gate.sh red`. Expected: all 27 rows FAIL exactly once,
     filters match 27 tests, spec gate default still 21 run / 4 NOT RUN, trace checks green.
- **G1 `mr root`** (Build impact 1, 2). `--letters` domain B to P plus `none`
   (`none` last in the possible values), 3.1's help text, the `none` warning
   first on stderr, the `none` with a letter usage refusal (exit 2, before any output),
   G14 lines, T4m removed from `root_from_draws` and `check_root`, `Error::RootMaskEmpty`
   deleted. In this commit: delete `fi_root_t4m_empty_mask_refused` and drop
   `Error::RootMaskEmpty` from `m9_guard` (they would not compile). GREEN: the four G1 rows and the four
   `w14s3_gate_root_*` rows. Closes items (1), (2).
- **G2 G10a** (item 3). `read_root(n: usize, text: &str) -> Result<Zeroizing<[u8; 32]>, Error>`
   keeps its signature; `check_root` loses T4 (it keeps the published-tail refusal), so a letter
   other than A is read. New: `root::plate_letters(n: usize, entropy: &[u8; 32]) -> (u16, Option<String>)`,
   `(mask_of(entropy), None)` for letter A and `(0, Some(g10a_warning(n, letter)))` otherwise (the
   plate then names no letter), and `error::g10a_warning(root: usize, letter: char) -> String`
   (section 3.2's G10a text). `mr child` (root 1, `Sink::stderr()`) and `create --root`'s
   `read_roots` (root n, `io.stderr_line`; `RootRun.mask` is the returned mask) call `plate_letters`
   right after `read_root`, in place of `mask_of`, and print the warning before the passphrase
   prompt; every later step reads a root's plate letters from that mask, never `mask_of` of the
   root's entropy. `Error::RootLetter` and its `for_root` arm are deleted. In this commit: drop
   `Error::RootLetter` from `m9_guard` and rewrite `fi_root_t4_letter_not_a_refused` (they would
   not compile): on words and ms1, letters B and P, `read_root` returns the entropy and
   `plate_letters` returns `(0, Some(<G10a text>))`; letter A gives `(mask_of, None)`; a letter-B
   root with a published tail is still `Error::RootPublished`. GREEN: no row of its own
   (`w14s3_g10a_child_and_create` needs G3's first line and AT20's removal and G4's no-seat refusal;
   it is a G4 row); `fi_root_t4_letter_not_a_refused` passes. Closes item (3).
- **G3 `mr child`** (items 4, 5). `--letters` domain B to P (A is a parse error), AT20 and
   `chain_text::at20` deleted (and `fj2_child_at20_text`, with its TRACE row, the §5e row quoting "this root makes only letters <list>, fixed in its words", and its lines in `scripts/trace-runs-rows.txt` and `scripts/trace-runs-allowlist.txt`), the default walk over every card letter,
   the per-letter table, 3.2's texts, the no-card heading addition and usage refusal, the
   exit rule, 15 children, AT27's new text as a failure, 3.2's `--letters` help. GREEN: the
   nine G3 rows (eight spec rows and `w14s3_plan_help_texts`) and the eight `w14s3_gate_` rows of G3.
   Closes items (4), (5) and FOLLOWUP `w14s3-spec-r1-m6`.
- **G4 `create --root` core** (items 6, 7, 8, 10, 12 and AT80). Mask checks emit 3.3's
   warnings in master's order; every root's 15 children; the seat to root map; expected
   seats and `signer_check`; the no-seat refusal after key matching (plain `Failure`,
   lowest root first); `seat_children`, `root_made`, `seats_lines`, `report_lines`,
   `join_seed_set`, `plate_lines`, `prints_words`, the T8 line and `kit_root` read the
   sets of 4.3 item 9; AT26's list; the has-no-key tail's condition; AT80's check after
   the map. Closes items (6), (7), (8), (10), (12) and FOLLOWUP `w14s3-spec-r1-m1`.
- **G5 guards** (item 9). G1 line, G5 refusal with `--accept-grown-cosigner` and its
   warning, G6, G10b, G11 and the flag's `requires = "root"` (3.3), the flag's help text.
   Closes item (9) and FOLLOWUP `w14s3-spec-r1-m3`.
- **G6 index line and types** (items 11, 13). 3.4's first-card and later-card forms
   (`KitRoot` gains the plate's letters), `FailureKind` `#[non_exhaustive]`. Closes items (11), (13).
- **G7 pages and spec copies** (items 14, 15, 16, 18-22). `root_procedures.in` pages of 3.5 and
   section 11 items 18-22, `fold_j_pages.in`, `lost_text.rs` (AT42's `signer@<i>` form);
   `design/SPEC_refugium_mr1.md` rewritten to the stage-3 texts at every place the old
   texts stood (section 5 sentences, the section 5c pages, section 5f copies, section 7
   `mr root`, `mr child`, `create` Root mode), `design/SPEC_mr_codec_api.md`
   (`non_exhaustive`, `RootMaskEmpty` gone). The kit line is named in both forms
   ("root <n>: ... it has grown letters ..." or "root <n> made letters ...") in item 17,
   20 and 21 texts, spec copy and page in one commit (`fj3_pages.rs` compares them).
   `python3 scripts/plan-w14s3-check.py oldtexts` is green except `S_HINT_LIT`. GREEN:
   `w14s3_proc_pages` and the three `w14s3_gate_proc_*` rows. Closes items (14), (15), (16); items
   (18)-(22) close at B (page here, manual at M). Closes FOLLOWUPS `w14s3-spec-r3-i1`, `-i2`, `-items-20-21-both-forms`.
   Three `design/SPEC_refugium_mr1.md` places outside section 5's list also change (FOLLOWUP
   `w14s3-r3-I5`, closed here; ruling `design/agent-reports/architect-w14s3-r3-I5.md`). Match
   each old text once with whitespace normalised (as `plan-w14s3-check.py` `norm` does) and
   replace it with the new text as one line; each text below runs to the end of its line:
   - (a) §5e. Old: from "**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**). Today's" to "<list> the mask's letters, ascending, joined as a list." New:
     **`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**): deleted by W-14 stage 3 (`design/SPEC_w14_stage3_root.md` S3, 4.2). `mr child` takes any letter B to P in `--letters`. With a card, a named letter is checked by 4.2's table: a letter on no seat reads T17 (AT27 on a later card), a letter whose every seat fails reads "letter <L> (seat @<i>): not a child of this root as read: no words printed", and the run exits 1 unless every named letter matched. A new person still gets an ordinary seed at a free letter, by the "Adding a person (addendum)" page below.
   - (b) §5e. Old:
     (W-14 stage 1, errata E59 item 8: `mr child` refuses a letter its plate's mask does not list, AT20, so one command naming letters of two roots exits 2 with either plate)
     New:
     (W-14 stage 1, errata E59 item 8; since W-14 stage 3 a letter of another root reads "not a child of this root as read", so one command naming letters of two roots exits 1 with either plate)
   - (c) §7 `mr root` **Prints**. Old:
     with "this root makes letters <list>",
     New:
     with G14's line on stdout ("this plate names letters <list>: …" or "this plate names no letter: …", `design/SPEC_w14_stage3_root.md` 3.1),
- **G8 existing tests and re-capture** (items 23, 24, 25). Edit every test of the
    "Tests that change" list below, only in the lines this spec changes; delete `S_HINT_LIT` in
    `crates/mr-cli/tests/fj3_common/mod.rs` (FOLLOWUP `w14s3-spec-r3-n1`); re-expect `fj1_base` and
    `fj2_base` `runs.json` (section 11 item 25) by editing them in place: each base line that a stage-3 text replaces takes its new text, as W-14 stage 2's goldens did (`design/PLAN_build_w14-stage2.md` D5). Never run `fj1_capture_base` or `fj2_capture_base` (on master the first rewrites 101 lines with fold J's own lines, and the second panics "j1: the base run exits 0"). `git diff` of the two files holds only first lines, index lines and mask texts. A test this plan does not name that still fails
    is edited only if each failing assertion checks an old text that section 3 or 11
    replaces or a refusal that 3.3 makes a warning; the build report names each such test and
    its reason; any other failure is a STOP. Closes items (23), (24), (25) and FOLLOWUPS `w14s3-spec-r3-i3`.
- **M toolkit manual PR** (in `mnemonic-toolkit`, merged before this PR). Edit
    `docs/manual/src/40-cli-reference/45-mr.md` as section 11 items 17-22 say (each old text is
    a quoted cite at `21241e0a`), then sweep the chapter for "makes letters" and "mask" and
    list every remaining hit in the report (text changes only where item 17 already rules).
    In `docs/manual`: `make audit` with `MNEMONIC_BIN` (a `cargo build --bin mnemonic` of the
    checkout), `MD_BIN=md MS_BIN=ms MK_BIN=mk` at the versions its `manual.yml` pins, `FIXTURES_DIR` as that
    workflow passes it; at the toolkit root `ci/doc-flag-lint.test.sh` (the mutation test) with the same
    four `*_BIN`; the `manual-mr` lint for `mr --help`.
- **B rev bump and final.** Set `ci/toolkit-manual.rev` to the toolkit PR's merge commit; in
    `w14s3-build-impact` set items (17) to (22) and the entry's status to `closed`. Run
    `bash scripts/plan-w14s3-gate.sh final` with `TOOLKIT_REPO`, `MNEMONIC_BIN` and `PINNED_BIN`
    set, then `coordinator/scripts/mutation-gate.sh <worktree> <BASE>` (its own wait rules).

## Rows (23 spec 8.1 rows and 4 plan rows; the last cell is the step)

Each row is a test named exactly by its row and runs the command the spec row
(8.1, or the section 9 gate row it names) prints. The "wrong build" column
is the wrong implementation the row exists to fail.

| Row | Runs | Wrong build it catches | Step |
|---|---|---|---|
| `w14s3_root_none_warns_first` | `mr root --letters none --from coins`, then `NONE` | prints the history-off line first; prints no warning; leaves a mask line; rejects mask 0 as master's T4m | G1 |
| `w14s3_root_none_with_letter_usage` | `--letters none,B`, `B,none`, and `none,none` (runs as `none`) | exits 0 or 1; prints other lines before the refusal; reads `none,none` as a usage error | G1 |
| `w14s3_root_g14_line` | `mr root --letters B,D` | keeps "this root makes letters"; prints "B, D" in place of "B and D" | G1 |
| `w14s3_root_t4m_gone` | unit: `root_from_draws` with mask 0 and `check_root` on a mask-0 letter-A root | still returns the T4m error | G1 |
| `w14s3_g10a_child_and_create` | `mr child --letters B` with a letter-B plate; `create --root -` with it as root 1 on the CARD1 command | still refuses (T4); asks no passphrase; prints G10a on stdout; first line says "names letters"; the create run exits other than 1 or lacks "(its plate names no letter)" | G4 |
| `w14s3_child_letters_domain` | `mr child --letters A` | accepts A; asks for the root before the parse error; lists mask letters only | G3 |
| `w14s3_child_default_walk` | spec gate `w14s3_gate_default_walk_independent` | walks only the plate's letters; prints words for an unproven seat | G3 |
| `w14s3_child_unnamed_letter_grown` | spec gate `w14s3_gate_child_hint_lines` | omits a hint line or prints an empty-list one | G3 |
| `w14s3_child_letter_outside_plate_with_card` | spec gate `w14s3_gate_child_letter_on_no_seat` | keeps AT20's usage refusal | G3 |
| `w14s3_child_no_card_usage` | spec gate `w14s3_gate_none_nocard_usage` | asks the passphrase before refusing; exit 1 | G3 |
| `w14s3_child_no_card_every_letter` | spec gate `w14s3_gate_none_nocard_every_letter` | runs the printed `--letters B,...,P` and prints fewer than 15 letters | G3 |
| `w14s3_child_exit_rule` | the 4.2 table, one run per cell; a card of letter-A and hot seats only, no `--letters` | exit 0 with a failed letter; a no-fingerprint named letter counts as matched; an empty walk prints no nothing-to-walk text; refuses before the root prompt or the hint lines (the walked set read from the card alone) | G3 |
| `w14s3_child_at27_later_card` | addendum fixture (`fj2` family), `--letters` on a letter no seat has | keeps "replaced on this card"; exit 0 | G3 |
| `w14s3_create_mask_warnings` | each warning of 3.3 in its own `create --root` run | still refuses; prints two warnings for one fact | G4 |
| `w14s3_create_no_seat` | spec gate `w14s3_gate_create_no_seat`; a `none` plate with no root-made seat | keeps master's "makes {list}" text; no root tail; refuses before key matching | G4 |
| `w14s3_create_g1_root_form` | spec gate `w14s3_gate_create_g1` | no G1 line; the seat not root-made in later outputs | G6 |
| `w14s3_create_g5_g6_root_form` | G5, override, G11, G6, `create --help` | G5 not overridable; G11 exit 1; flag missing from help; a no-root run without the parser's missing-requirement text naming `--root` (master: 'unexpected argument'; option (a): G11's text) | G5 |
| `w14s3_create_unnamed_creator_letter` | spec gate `w14s3_gate_create_unnamed_creator_letter` | a per-seat T20 refusal of an independent seed | G6 |
| `w14s3_create_g10b_creator_letter_a` | creator lists a letter-A seed; heir-only variant | G10b missing, twice, or on an heir | G5 |
| `w14s3_index_line_first_card` | spec gates `w14s3_gate_create_first_card`, `w14s3_gate_create_g1` | keeps "root 1 made letters"; "named on the plate" for a G1 letter | G6 |
| `w14s3_index_line_later_card` | addendum with `--root-letters B,D`; a `--supersedes` run with a new root | no line; the plate part present; a line for replaced roots | G6 |
| `w14s3_failure_kind_non_exhaustive` | unit: source read of `typed.rs` | a new variant or missing attribute | G6 |
| `w14s3_proc_pages` | `mr procedure` for the five pages | an old text left on a page | G7 |
| `w14s3_plan_help_texts` | `mr root --help`, `mr child --help` | old help sentences; child help still names the mask | G3 |
| `w14s3_plan_tail_condition` | has-no-key fixture of `fi_create_root_has_no_key_tail`: plate names the letter; names none; a role lists it; two plates name it | tail on a non-named letter; no tail on a named one; tail names root 2 | G4 |
| `w14s3_plan_at80_hot_parent` | supersedes run whose new root grows the hot parent at a letter its plate does not name; a no-key hot parent at an unnamed letter | the false refusal; no refusal for a no-key seat | G4 |
| `w14s3_plan_unseated_child_no_refusal` | plate names B and C, seats take only B | exit 1 with "fills no seat of this card"; the T11m warning missing | G4 |

## Gate rows (run by the spec gate `--built`; the last cell is the step the row first passes)

| Row | Spec gate | Step |
|---|---|---|
| `w14s3_gate_t23_wrong_passphrase` | unchanged on master | P0 |
| `w14s3_gate_other_root_plate` | unchanged on master | P0 |
| `w14s3_gate_create_no_seat_remedy` | unchanged on master | P0 |
| `w14s3_gate_root_g14` | `mr root` G14 | G1 |
| `w14s3_gate_root_none` | `none` run | G1 |
| `w14s3_gate_root_none_with_letter` | usage refusal | G1 |
| `w14s3_gate_root_letter_a` | A parse error | G1 |
| `w14s3_gate_default_walk_independent` | default walk | G3 |
| `w14s3_gate_child_letter_a` | child A parse error | G3 |
| `w14s3_gate_child_nocard_outside_plate` | no card | G3 |
| `w14s3_gate_child_letter_on_no_seat` | AT20 gone | G3 |
| `w14s3_gate_nocard_heading` | heading addition | G3 |
| `w14s3_gate_none_nocard_usage` | needs ROOT5 from G1 | G3 |
| `w14s3_gate_none_nocard_every_letter` | needs ROOT5 | G3 |
| `w14s3_gate_create_t11m_warning` | built index line | G6 |
| `w14s3_gate_create_no_seat` | new refusal | G4 |
| `w14s3_gate_create_unnamed_creator_letter` | built index line | G6 |
| `w14s3_gate_t8_first_card` | T8 from root-made letters | G4 |
| `w14s3_gate_restore_line` | restore line | G4 |
| `w14s3_gate_create_g1` | the G1 line (G5) and the index line (G6) | G6 |
| `w14s3_gate_child_hint_lines` | CARD5: master's create once G3's `mr child --letters C` grows ROOT1's C | G3 |
| `w14s3_gate_create_first_card` | index line | G6 |
| `w14s3_gate_proc_restoring` | page | G7 |
| `w14s3_gate_proc_when_create_refuses` | page | G7 |
| `w14s3_gate_proc_recovery` | page | G7 |

If a gate row cannot pass at its step because a later step is needed, the
implementer moves that row's step in this table in the commit that shows it
and says so in the report; this is a table edit, not a STOP.
A test row (rows table) whose `green` check fails at its step, because it passes earlier or needs a later step, is a STOP: report the row, the step it first passes and why.

Counts the gate checks: spec 8.1 rows 23, plan rows 4, gate rows 25; sets by
step: G1 4, G2 0, G3 9, G4 6, G5 2, G6 5, G7 1 (27 in all).

## Tests that change

- Added: `crates/mr-cli/tests/w14s3_cli.rs`, `crates/mr-codec/tests/w14s3_root.rs`, two
  `#[path]` lines, the TRACE section (27 rows), trace-runs lines where the check flags a row.
- Changed in P1: `design/SPEC_w14_stage3_root.md` (T1), `design/SPEC_ERRATA_mr_v0_1.md` (T2),
  `design/FOLLOWUPS.md` owner lines and two statuses.
- Existing tests change as spec section 8.2 lists them (62 names in the coverage tsv, each with its
  step): all at G8 except `fi_root_t4m_empty_mask_refused` and `m9_guard` (G1; `m9_guard` again
  at G2), `fi_root_t4_letter_not_a_refused` (G2) and
  `fj2_child_at20_text` (G3, deleted with AT20). The rule for an unlisted failing test is G8's.
  Also `fi_create_root_has_no_key_tail` comments say "mask": reword with the lines it changes.

## Decided questions (were STOP; `design/agent-reports/architect-w14s3-plan-stops.md`)

- **Q1: `--accept-grown-cosigner` on a run without `--root`** (FOLLOWUP `w14s3-spec-r1-m3`).
  Spec 3.3 gives G11 for "no co-signer's seat root-made", which is vacuously true without
  `--root`. Options: (a) the literal reading, exit 2 with G11's text; (b) a clap `requires = "root"` with clap's own text, exit 2.
  Ruled (b): the flag is `requires = "root"`; spec 3.3 G11 and 4.3 step 6. Built at G5, row `w14s3_create_g5_g6_root_form`.
- **Q2: an empty walked set** (FOLLOWUP `w14s3-spec-r1-m6`). A card whose seats are all letter A or the hot
  seat, run with no `--letters`: 4.2 prints no line and exits 1. Options: (a) leave it (spec as written);
  (b) add the line "nothing to walk: every seat of this card is letter A or the hot seat; name letters in `--letters`".
  Ruled (b) with a replaced text: spec 3.2's nothing-to-walk refusal, exit 1 (4.2 item 3). Built at G3, row `w14s3_child_exit_rule`.

## Build impact to step map

1, 2: G1. 3: G2. 4, 5: G3. 6, 7, 8, 10, 12: G4. 9: G5. 11, 13: G6. 14, 15, 16: G7.
17: M, closed at B. 18-22: pages G7, manual M, closed at B. 23, 24, 25: G8. Each is `owed-to-build` in
FOLLOWUPS `w14s3-build-impact` and is closed by its step's commit (the gate checks it:
`followups STEP`). The four `owed-to-build` entries: `-r3-i1`, `-r3-i2`, `-items-20-21-both-forms` at G7; `-r3-i3` at G8.

## Minors decision (24 `w14s3-spec-*` entries; the coverage tsv lists each)

- Applied: `-r1-m1` (AT80 check: spec 4.3 item 9 already decides it; row `w14s3_plan_at80_hot_parent`, G4);
  `-r1-m3` (Q1, G5); `-r1-m6` (Q2, G3); `-r1-m4` (T1) and `-r1-n1` (T2) in P1; `-r3-n1` (delete `S_HINT_LIT`, G8). Plus the four owed-to-build entries above.
- Parked to "W-14 stage 3 wording pass (after the build, before release)": `-1`, `-2`, `-r1-m2`, `-r1-m5`, `-r1-n2`,
  `-r2-m1`, `-r2-m2`, `-r3-m1`, `-r3-m2`, `-r3-m3`, `-r3-m4`. Each is a holder-visible page or text addition (or an
  unspecified behaviour of a fail-closed edge) that the closed spec does not give an exact text for; adding
  one would be a spec change, not a build step.
- Parked to the own-root form stage: `-4`, `-r1-m7`. Parked to Fold J (held): `-3`.

## Manual lockstep (toolkit `45-mr.md`)

Step M, per section 11 items 17-22: the `mr root` and `mr child` references (help, domain, G14 and first
lines, walk, table, exit rule, usage list), the create Root mode texts (warnings, G1, G5, G6, G10b, G11, the
no-seat refusal, the tail condition, AT26's list, the index line's three forms, "mask checks warn"), the five
pages, and L3588-3589's parenthesis. `--accept-grown-cosigner` enters the create flag table; the manual's
flag-coverage lint (`ci/doc-flag-lint.test.sh`) must see it. The `mr child` refusals list gains
3.2's nothing-to-walk text, last (it exits 1).

## Gate

`scripts/plan-w14s3-gate.sh plan|p1|red|green STEP|final` (committed; reuses `scripts/w14s3-spec-gate.sh`,
`scripts/trace-quote-check.py`, `scripts/trace-runs-check.py`, `scripts/plan-w14s3-check.py`):

- `plan`: no code fence in this file, the helper's self-test (`scripts/test_plan_w14s3_check.py`), `rows`,
  `steps`, `coverage` (every quote still in the spec, every row and step resolves), `edits pre`,
  `followups P0`, `oldtexts` listed (informational), spec gate default and `--self-test`, trace checks.
- `p1`: `edits post`, `followups P1`, spec gate default.
- `red`: `p1` checks plus compiled counts (the `new` filter matches 27 tests, `spec81` 23, `plan` 4, each name once),
  all 27 rows FAIL exactly once.
- `green STEP`: counts, rows of steps up to STEP pass once, later rows fail once, `specrows` (the spec gate
  `--built` log lists each due gate row `ok`), `followups STEP`.
- `final`: `edits post`, spec gate `--built` exit 0, all 27 rows pass, `oldtexts`, `followups B`, then CI: fmt,
  clippy `-D warnings`, `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8`,
  doctests, `cargo doc`, the trace self-tests, `vendor-freshness`, the `decide` job's steps, and with `TOOLKIT_REPO`
  the `manual-mr` lint, `make audit` and `ci/doc-flag-lint.test.sh`. The mutation gate is separate (step B).

Shown RED once on unmodified master: `final` fails (spec gate `--built` 18 rows, counts match 0 tests,
`edits post`, `oldtexts`, `followups B`); the output is in the author's report.

Does not cover: that a test's assertions are right or that a failing RED row fails for the reason its
"wrong build" cell names; that a gate row's step in the table is the earliest it can pass; that G8's
re-captured `runs.json` diff holds only the stage-3 lines; the text of the pages beyond what `fj3_pages.rs`,
`w14s3_proc_pages` and the three `w14s3_gate_proc_` rows check; the build's code and mutants; the toolkit's
own full CI unless `TOOLKIT_REPO` is set; Windows and macOS CI; the regtest job (no Core); the manual PDF;
independent review.
