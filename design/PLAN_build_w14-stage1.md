# Build addendum: W-14 stage 1 (derivation and record grammar)

**What this is.** The plan for building spec §11.1, "Stage 1: derivation
and record grammar" (`design/SPEC_refugium_mr1.md`, its **Build impact**
(1) to (11) and the sections it names: §1a, §3 *Horizon*, §5c *Root mode*
and its procedures, §5e, §5f, §7 `create`, `mr child` and `mr
lost-or-stolen`; errata E59), with every point the spec leaves to the
plan decided here (§3.1). `design/IMPLEMENTATION_PLAN_mr_v0_1.md` is
frozen at M15; by Brian's ruling of 2026-10-11 every later build gets its
own addendum, authored and reviewed on Opus, which the implementer
(Sonnet, xhigh effort) follows with **no judgement of its own**. The spec
is normative: where this plan and the spec disagree, this plan is wrong,
and the implementer stops and asks.

**Status.** Ready for review. Written against the spec PR's frozen head
`96fcc847` (branch `spec/w14-stage1`, mr PR #112: reviewed, frozen, and
not on master by design); every line, row and path cited here is read
there. This plan's PR targets master, lands with the stage 1 build PR and
is never merged alone; its CI is red on the 12 spec-reading tests (§1) by
design. The build starts only after this plan has passed its review at 0
Critical / 0 Important and every `W14S1-PLAN-OPEN` question (§3.2) is
answered.

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made, the questions it leaves
open, the deferred minors and the plan-owned edits; §4 the tests (every
row, its file, the step where it first passes, the one-line mutation it
kills); §5 the steps, each with its commands, expected output and edit
blocks; §6 "Stop and ask"; §7 what the gate does not cover; §8 step 1's
edit blocks (each GREEN step's blocks sit in its step). **Every file
change is an edit block**, applied by `scripts/plan-edits.py` (its
grammar is in its docstring) with the step's letter; a new file is
created by a `touch` line of its step's run block first, a removed file
by a `git rm` line. Three outputs are written by commands, never by hand,
each pinned by its SHA-256: the four re-captured fold J bases (step 1.3,
the spec's own recipe), `fold_j_pages.in` (step 5, the existing
generator) and `fj1_guard.rs`'s two value tables (step 1.3,
`design/w14-tools/stage1rebase.py`). There is no change in prose.

**Reading this plan as its implementer.** Do exactly what each step
says, in order, and nothing else. Every command is given whole; every
expected output is given. When an output differs, or a step is silent
on what to do, **stop and ask** (§6); never choose.

## 1. Scope, base and inputs

- **Items:** spec §11.1 **Build impact** (1) to (11), each a line of
  FOLLOWUPS `w14-stage1-build-impact` (status `owed-to-build`); with them
  FOLLOWUPS `w14s1-runs-owed` (32 owed run lines), `api-stub-check-extern-crate-dup`
  (owed before item (6) closes), and the plan's must-decide
  `w14s1-runs-changed-allowlisted-rows` (decided: §3.1 D11). §2 maps each
  to its step and the GREEN commit that closes it.
- **Base:** `spec/w14-stage1` at `96fcc847` plus this plan's PR (branch
  `plan/w14-stage1`: its plan-owned edits, §3.4, then this plan). The
  build branch `build/w14-stage1` starts from this plan's head after its
  review; the build PR targets master and is never rebased (only the
  coordinator moves its base). Landing (the toolkit manual PR first, then
  the build PR's one merge carrying #112 and this plan) is the
  coordinator's: no step here merges, offers or rebases anything.
- **The base's suite** (measured at `96fcc847`, `cargo nextest run
  --locked --no-fail-fast`): `4229 tests run: 4217 passed, 12 failed, 34
  skipped`. The 12 read the spec's new text while the code still prints
  the old (CI run 40652634372, linux and windows), by design:
  `fh_items::fh_1_help_prints_the_procedure_word_for_word`,
  `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`,
  `fj2_pages::fj2_proc_list_and_help`, `fj2_pages::fj2_proc_page_adding_a_person`,
  `fj2_pages::fj2_proc_page_replacing_a_seat`,
  `fj3_pages::fj3_proc_first_steps_live_card`, `fj3_pages::fj3_proc_list_and_help`,
  `fj3_pages::fj3_proc_page_first_steps`, `fj3_pages::fj3_proc_page_journal_first`,
  `fj3_pages::fj3_proc_page_kept_as_lost`, `fj3_pages::fj3_proc_page_root_stolen`,
  `fj3_pages::fj3_proc_rpi_restoring_when`. Step 1 records them in its one
  captured RED run; steps 4 and 5 (Build impact (5) and (6)) make them
  pass, each run by exact name with the count `12` quoted at step 7.
- **Branch:** `build/w14-stage1`. **Worktree:**
  `/scratch/code/shibboleth/mr-w14s1-build` (never under `/tmp`).
- **Toolkit branch:** `build/mr-w14-stage1-manual` in
  bg002h/mnemonic-toolkit, worktree
  `/scratch/code/shibboleth/mt-w14s1-manual`, from that repo's
  `origin/master` (step 8).
- **New files:** `crates/mr-codec/tests/w14s1_codec.rs`,
  `crates/mr-cli/tests/w14s1_cli.rs`, `crates/mr-cli/tests/w14s1_common/mod.rs`
  (step 1), each test file listed in its crate's `tests/all.rs` by
  `#[path]` (CLAUDE.md; `every_test_file_is_listed`); the header corpus
  files `m4_hdr_vec_horizon_52_high_bit.json`, `m4_hdr_vec_horizon_42_high_bit.json`
  and `m4_hdr_vec_horizon_63.json`, and the steps' checker
  `design/w14-tools/stage1steps.py` (step 1). **Removed files:**
  `crates/mr-codec/tests/vectors/m4_hdr_vec_floor_flag_refused.json` (step
  1). **Re-captured files:** `crates/mr-cli/tests/fj1_base/runs.json`,
  `fj1_base/cards.json`, `fj2_base/runs.json`, `fj3_base/kits.json` (step
  1.3).
- **Wire change: yes**, the horizon's high bit (Build impact (3)), within
  version 0; a card of horizon 31 or less is byte-identical (row
  `w14s1_hdr_cards_unchanged_at_31_or_less`). **Derivation change: yes**,
  walk 2b (Build impact (1)): a root-mode card made before it from a root
  of two or more letters is re-made (spec §5c; no card was made for real,
  RF L97). No dependency change (no `cargo vendor`). One CI file
  change, in this plan's commits: `ci/code-docs-exempt.txt` exempts
  `design/plan-w14s1-parts/` (§3.4); no `.github/` change.
  `ci/toolkit-manual.rev` is bumped by the coordinator after
  the toolkit PR merges (step 9).
- **Flag and text changes:** `create --root-letters` and `mr
  lost-or-stolen --root-letters` repeatable, value name `[N:]L,…`; new
  `--grown <none>` on both; `--horizon` 11 … 63 on `create` and
  `upgrade`; the stage-1 texts of §11.1 items 3 to 6. The toolkit manual's
  `mr` chapter changes in lockstep (Build impact (10); step 8).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask.
- **`MR_REQUIRE_TOOLS=1`** and **`MR_REQUIRE_SHELLS=fish,zsh`** on every
  local gate run, so a missing `mk`/`ms`/`md` tool or shell fails instead
  of skipping (CI's test job sets the second).

## 2. The items and where each is built

The GREEN steps (§5) are, in order: **W** walk 2b (step 2), **H** the
horizon's high bit (step 3), **C** every printed `mr child --check`
names `--letters`, and RPI's four sections (step 4), **P** the per-root
`--root-letters`, `--grown none`, their texts and the J2/J3 pages (step
5), **L** the later-card line on every card of a set with a root, and
G31 (step 6); then **B** bookkeeping and the phase-close gate (step 7),
**T** the toolkit (step 8), the draft PRs and the hand-off (step 9).
Each FOLLOWUPS line is closed by the GREEN commit after which every row
it names passes (the latest §4.3 home of its rows, or the step that
builds the last part it names when that is later); step 7's edits write
that commit's hash into it.

| Item | What | Built in | Closing GREEN |
|---|---|---|---|
| **(1)** | mr-codec `bip85.rs`: `grown`, `grown_probe`, `GROWN_BASE`, `GROWN_WINDOW`, `GrownMiss`, T3g, G18; `chain` and `chain_probe` removed; every caller (`child.rs`, `rootrun.rs`, `root.rs` `base`) and test helper one letter at a time | 1 (D: the skeleton), W | W |
| **(2)** | the four fold J bases re-captured under walk 2b and `stage1rebase.py`; the 21 walk 2b tests rewritten (two retired) | 1 (1.3, R), W | L |
| **(3)** | mr-codec `header.rs`: the horizon's 6 bits (5, then the high bit), the floor-flag refusal removed; "11 to 63"; `--horizon` 11 … 63 on `create` and `upgrade`; the doc comments | H | H |
| **(4)** | the header corpus: the three vectors, `horizon_10`'s text, the manifest (step 1), `corpus_m4.rs` (H); the 7 horizon tests | 1 (R), H | H |
| **(5)** | `t8_line`, `root_rehearsal_line`, `has_no_key_root_tail` name `--letters`; RPI's four sections copied from §5c | C | P |
| **(6)** | the per-root `--root-letters` on `create` and `mr lost-or-stolen` (`RootLetters`, the parser's two reasons, refusals 1 to 4, the union, AT28 (with its one-root clause, errata E59 item 7) and the successor's rehearsal line per root, part 1b per value, the texts, `fold_j_pages.in`), the API stubs and `api-stub-check.sh` | 1 (D), P | L |
| **(7)** | the later-card line per root on every card of a set with a root, with `--grown none` (`KitCard::later_card_roots`) | L | L |
| **(8)** | G31's root clause on every later-card run | L | L |
| **(9)** | `--grown none` on `create` (a later card) and `mr lost-or-stolen`; `CreateRequest::grown` | 1 (D), P | P |
| **(10)** | the toolkit manual's `mr` chapter in lockstep | T (step 8) | (toolkit PR) |
| **(11)** | TRACE: the 74 W14S1 rows (70 and the plan's 4) GREEN; the 24 stranded rows re-quoted, their 25 entries dropped; the rewritten tests; the two filter rows retired; the W14S1 count row | 1 (E), every GREEN | L |
| `w14s1-runs-owed` | the 32 owed run lines: gone at RED, each item closed at its row's home | 1 (E) | L |
| `api-stub-check-extern-crate-dup` | the duplicate line dropped (D16) | P | P |

The command check that every numbered item maps to a step (run by the
author; step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_w14-stage1.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 11 + 1)))
PY
```

Expected: `11 True`.

## 3. Decisions and open questions

### 3.1 Decisions this plan made

Each is "Decided: X" with its consequence. Code-internal and tool
choices are the plan's (architect brief); product choices are §3.2's.

1. **D1, the steps and their order.** Decided: one RED commit (step 1:
   the skeleton D, the re-captured bases, every test R, the TRACE and
   lint-list edits E, the W14S1 count row), then five GREEN steps in this
   order: **W** walk 2b (Build impact (1); the test helpers), **H** the
   horizon's high bit (3), **C** every printed `mr child --check` names
   `--letters` and RPI's four sections (5), **P** the per-root
   `--root-letters`, `--grown none`, their texts and the J2/J3 pages (6),
   (9), **L** the later-card line on every card of a set with a root and
   G31 (7), (8); then **B** bookkeeping and the phase-close gate (step 7),
   **T** the toolkit manual (step 8), the draft PRs (step 9).
   Consequence: walk 2b first, so every later step's fixtures see the
   children they will ship with; the per-root logic (P) before the lines
   that print it per root (L).
2. **D2, the skeleton (edits D1 …, §8).** Decided: step 1 adds, with no
   change to what `mr` does, the API the RED tests compile against:
   `bip85::GROWN_BASE`, `GROWN_WINDOW`, `GrownMiss`, `grown` and
   `grown_probe` (a stub returning `Error::Bip85("walk 2b is not built yet
   (W-14 stage 1 plan, step W)")`), `Error::GrownWindowExhausted` and
   `Error::GrownCoin` (their final texts; `for_root` renumbers the first),
   `chain_text::RootLetters` and `GrownValue` (final), `chain_text::at26b`
   taking `&RootLetters` (the old text, over the union), and
   `CreateRequest::root_letters` as `Vec<(Option<usize>, BTreeSet<u8>)>`
   with `grown: Vec<GrownValue>` (read as one bare value by the
   unchanged readers); `m9_guard`'s every-variant list gains the two
   variants. Measured: the base's suite on D alone is the base's
   (`4229 tests run: 4217 passed, 12 failed, 34 skipped`, the same 12).
   Consequence: no RED row passes by the skeleton (the stub fails every
   walk 2b row); `chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`,
   `ROOT_WINDOW` and `Error::RootChainExhausted` live until step W removes
   them.
3. **D3, the test helpers move to walk 2b at step W, not at RED.**
   Decided: `root_fixtures::child_seed`, `fj2_common::child_of_words` and
   `fx_index`, `fi3_root_child::links`, `fi7_kits::index_of`, and
   `fi10_pointer`'s index loop switch from `bip85::chain` to `grown` in
   step W's edits (Build impact (1)'s "test helpers"; review r2 N1 adds
   `fi3_root_child.rs` to the spec's list). Consequence: at RED every
   fixture still derives fold I's chain children, so a RED failure is the
   row's own, never a fixture's; at W the helpers and `mr` move together.
4. **D4, the header corpus files are RED fixtures.** Decided: step 1
   writes the three new vector files, `m4_hdr_vec_horizon_10_refused.json`'s
   "11 to 63" text and `manifest.json`, and removes
   `m4_hdr_vec_floor_flag_refused.json` (edit blocks, exactly as `mr
   vectors --out` writes them after step H); step H edits only
   `corpus_m4.rs`. Each new vector's `trace_rows` and `note` (review r3
   M1): `m4_hdr_vec_horizon_52_high_bit` rows `m4_hdr_reserved_floor_flag`
   and `w14s1_hdr_horizon_vectors`, note "a horizon of 52: 5 low bits 20,
   then the high bit 1 (W-14 stage 1; before it, the floor-flag vector,
   refused)"; `m4_hdr_vec_horizon_42_high_bit` row `w14s1_hdr_horizon_vectors`,
   note "a horizon of 42: 5 low bits 10, then the high bit 1 (W-14 stage
   1)"; `m4_hdr_vec_horizon_63` likewise, "a horizon of 63: 5 low bits 31,
   then the high bit 1 (W-14 stage 1)"; generation order: the three right
   after the successor-flag vector, then `horizon_10_refused` as today.
   Consequence: `m1_cli::corpus_drift_gate` fails at RED and passes at H.
5. **D5, the re-captured bases and `stage1rebase.py` run at RED (step
   1.3)**, exactly as §11.1 prescribes, each output pinned by its SHA-256
   (the spec's four). Consequence: the four fold J guards fail at RED and
   pass only once every stage-1 text is built (their home is L, §4.3).
6. **D6, RPI's copy (Build impact (5)) is edit blocks**, generated by the
   lead from the copy rule §11.1 states (the four bodies replaced by
   §5c's, RPI's header line made two): 9 changes, the header and the
   eight places §11.1 measured. `fold_j_pages.in` is regenerated by its
   generator at step P (`python3 -I scripts/fold-i-clean-procedures.py
   --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in`;
   review r4 S2 N3), its SHA-256 pinned.
7. **D7, the new identifiers** (review r4 S2 M5; none is printed):
   `KitCard::later_card_roots: Vec<chain_text::RootCardLetters>` (Build
   impact (7)); `chain_text::g31_root_values(Option<&RootLetters>) ->
   String` (8); `chain_text::ROOT_LETTERS_NONE` (the parser's `none`
   reason); refusals 1 to 4: `ROOT_LETTERS_BARE_AND_PER_ROOT`,
   `root_letters_root_twice(n)`, `root_letters_letter_in_two(l, n, m)`,
   `root_letters_root_missing(n, top)`; `GROWN_TWICE`, `GROWN_VALUE`,
   `GROWN_HELP`, `parse_grown`; `ChainCmdHead::root_letters:
   Option<RootLetters>`; `pub type RootCardLetters = (usize, Vec<u8>)`
   (a root and its letters on the new card), returned by
   `chainrun::t21_letters` and `rehearsal_letters` and taken by
   `chain_text::at28` and `successor_rehearsal_line`;
   `error::later_card_line(roots: &[(usize, Vec<u8>)])`;
   `error::t8_line(n, net, letters)` and `root_rehearsal_line(n, net,
   letters)`, `letters` as `chain_text::letters_csv` prints them;
   `at47_root_line` loses its `root_letters` parameter (its text names
   "the command's last `--root-letters` value"); `RootLetters::{union,
   roots, values, flags}`; `lost_text::ROOT_LETTERS_HELP` (`mr
   lost-or-stolen`'s help); `bip85::GrownMiss` (fold I's `ChainMiss`,
   renamed with `chain`); `ChainRun::root_letters`, as Build impact (6)
   names it, beside `RootMade` (the union, as before).
8. **D8, `grown` outside its domain** (review r1 N4): a letter outside 1
   … 15 or a window of 0 is `Error::Bip85("a grown letter is B to P (1
   to 15), and a window at least one index")`; a window passing 2^31 is
   `Error::Bip85("a window of <w> indexes passes 2^31")`. Codec only, never
   printed by `mr`.
9. **D9, the per-root refusals' place in the code.** Decided: Build impact
   (6) as written: `rootrun::step1` runs, after T25, the root-value, label
   and passphrase checks, then (in a `--root -` run without
   `--addendum-to`, today's condition) T16 and the required refusal, then
   (every run) refusals 1 to 4 and the `--grown` repeat, then (today's
   condition again) T2 and the report's first line; it returns
   `Option<RootLetters>`, which `create::run` hands to `chainrun::prelude`.
   `mr lost-or-stolen` runs the same two checks first in `run`, before
   its step 2. Each refusal is its own `Failure::usage` site, so
   `m12_fold_e45::m12_fold_usage_error_closed_list` gains two entries
   (step 1 rewrites it; it is the one test the build changes that §11.1's
   lists do not hold: probe c built no refusal, §11.1's stated limit).
10. **D10, the corpus of unchanged cards** (review r1 M6): row
    `w14s1_hdr_cards_unchanged_at_31_or_less` holds one SHA-256, measured
    at the base, over every corpus file but the four horizon files, the
    floor-flag file, `manifest.json` and the two identity files (sorted by
    name, `name + "\n" + bytes` each); with `corpus_drift_gate` it proves
    `mr vectors` writes those files unchanged.
11. **D11, the 29 allowlisted rows the build changes**
    (`w14s1-runs-changed-allowlisted-rows`, the plan's must-decide).
    Decided per row in §4.4: a row about a whole printed command whose
    test the build rewrites runs that command and drops its `runs nothing
    printed` line (10 rows); a row of partial-command advice, or a text
    row whose command a named companion row runs, keeps its line, the
    reason given (16 rows); a row whose test the build does not edit (the
    J2/J3 page tests that read the spec) keeps its line (3 rows; CLAUDE.md
    binds a PR that writes or changes the row or its test).
12. **D12, the owed run lines go at RED** (review r4 S2 N4: the runs lint
    is static, so a written test makes its "test not found" line stale).
    Decided: step 1 deletes the 32 owed lines of
    `scripts/trace-runs-allowlist.txt` and their comment block, and puts
    `["<row>", "runs nothing printed"]`, under a four-line comment naming
    the class, only for the nine (P) rows the lint cannot judge (§4.4;
    the other two (P) rows, `w14s1_later_card_line_root_run` and
    `w14s1_page_replacing_a_seat_flags`, are judged runs); each
    FOLLOWUPS `w14s1-runs-owed` item closes at its row's home GREEN. Its
    closing check is a command (§5 step 7) that prints the count of
    "test not found: w14s1_" lines and each line the build adds (review
    r4 S2 M2).
13. **D13, the two retired rows** (review r4 S2 M4):
    `fi_chain_letters_filter_d_at_b_successor_index` and
    `fi_mr_child_letters_filter_d_at_b_successor_index` keep their TRACE
    rows, marked: Line `—`, Quote `(walk 2b, W-14 stage 1)`, Rule
    `**RETIRED by W-14 stage 1** (walk 2b shares no counter between
    letters; replaced by `w14s1_child_letters_d_alone_same_d`); was: …`
    (the old Rule); their two quote-allowlist entries go; their tests are
    deleted at RED.
14. **D14, the fixtures' readings.** R3's stdin is
    `fj2_common::roots_stdin(&[FX3.words, FX4.words])` (the roots, then
    the hot device's label once; review r4 S1 M1). "<fixture>'s command
    with `--root-letters` X" replaces the fixture's own values by X,
    except `w14s1_root_letters_union`'s leg "with `2:E,F,J`", which
    replaces R3A's `2:` value only (review r2 M1, r3 M2; the row's Rule
    says so); "with `--grown` X" adds it. Item (30) of `w14s1-runs-owed`
    fills ITEM with `@0` (review r4 S2 M1).
15. **D15, the toolkit manual** (Build impact (10); review r1 M5, r4 S2
    M3): step 8 edits `docs/manual/src/40-cli-reference/45-mr.md` (and
    the toolkit files that quote the same texts) by edit blocks applied
    with `--root <toolkit worktree>`, runs the toolkit's manual CI and
    mr's `manual-mr` lint against the built `mr`, and opens the toolkit
    draft PR; the pin `ci/toolkit-manual.rev` moves only after that PR
    merges (the coordinator's landing, step 9).
16. **D16, `scripts/api-stub-check.sh`** (FOLLOWUPS
    `api-stub-check-extern-crate-dup`, owed before item (6) closes).
    Decided: step P drops the duplicate `extern crate self as mr_codec;`
    from the text the script appends (the FOLLOWUP's fix) and updates
    both stubs (`root_letters`'s type, `grown`), as Build impact (6) says.
    Measured: with that fix the script still exits 101, at the base as on
    the build: `mr-codec` (the lib stub) compiles, and `mr-cli` fails with
    61 errors (E0592, E0034) because the cli stub's `take_request`,
    `request` and `view` duplicate the methods the move (32ecf6bd) put in
    `mr-cli` itself, a defect older than stage 1. Step 7's gate runs the
    script (it compiles the committed `HEAD`, so it runs after the last
    GREEN commit) and checks exactly that: `mr-codec` with the lib stub's
    new fields compiles, and the cli failure is the base's, the same two
    error codes, 46 E0034 and 15 E0592. The
    FOLLOWUP closes with this measurement, and a new entry
    `api-stub-check-cli-stub-duplicates` (owning phase: the next PR that
    changes `scripts/api-stub/` or `design/SPEC_mr_codec_api.md` §11;
    status `open`) carries the cli stub (§3.4).

### 3.2 W14S1-PLAN-OPEN questions

#### W14S1-PLAN-OPEN Q1: AT28 under one `--root-letters` value for a set of two or more roots (spec r1 M7; plan review r2 S1 I-1)

**Spot:** spec §5e says AT28 "never names a run that fails as printed"
(`96fcc847` L22845), but when one `--root-letters` value is given for a
set of two or more roots (the bare list, or a lone `1:` value), `create`
reads it as root 1's and AT28 names root 1 alone with every root's
letters, a command that exits 2 as printed with either root's plate (FX3
and FX4; row `w14s1_at28_root_off_card_not_named`, measured on the
replay's build), while AT28's remedy repeats the run. The build cannot
tell this case apart, since no card records which letters a root made
(O29), and a set made before stage 1 reaches it by copying as printed its
later-card line, which gave one list for every root.

**(a)** A spec erratum built in stage 1 (the reviewer's text: a qualifier
on AT28 and the successor's root rehearsal line when `--root-letters` is
the bare list, and §5e's "never" narrowed to "for the values the
later-card line prints"). **(b)** A ruling that a check refusing the
holder's own miscopied value is not "fails as printed", so r1 M7 stays
Minor and stage 2's spec qualifies "never".

**Answered: A+** (the architect for the owner, 2026-10-28; coordinator
`agent-reports/architect-2026-10-28-w14s1-q1.md`). When the run's
`--root-letters` gives one root (the bare list, or a lone `1:` value),
AT28 opens with a **one-root clause**. The clause tells the holder to
stop and copy the later-card line's values when that line says the set
has two or more roots. This differs from the reviewer's (a) in four ways:

1. The clause comes before the command, not as a trailing parenthesis.
2. It is keyed on "one root", not on "bare list": a lone
   `1:B,C,D,E,F,G,H` fails the same way (measured).
3. The successor's rehearsal line is left unchanged.
4. "never" is scoped to "… by checking no seat", which keeps the plan's
   E-edit quote valid. §5c says to re-make a set of two or more roots
   made before stage 1.

(b) is rejected. Built here: spec errata E59 item 7 (§5e *The move check
T21 on a later card*, §5c *Walk 2b*, §11.1 item 7 and Build impact (6);
this plan's fold r2 commit, §3.4); Edit P52 (`chain_text::AT28_ONE_ROOT`
and `at28`'s `one_root`) and Edit P72 (`create.rs` passes it); the 11
tests whose expected AT28 gains the clause (`k_at28_one_root` and the
three literals of `fj2_root.rs`, §8.2), all home P but
`w14s1_at28_root_off_card_not_named`, which also runs the lone `1:` value
and the clause's advice: that reads R3's later-card line, which step L
builds, so its home is L (§4.3); Edit T33 (the toolkit chapter's AT28).

<!-- W14S1-PLAN-OPEN Q1 ANSWERED: A+ -->

Step 0 counts the answered markers: `1` is expected.

### 3.3 Deferred minors

Every open `deferred-minor` the stage 1 build owns, decided: built here
(with its row or step), closed by a decision, or re-parked with a named
later owner (none left ownerless). The plan's first commit writes these
dispositions into FOLLOWUPS (§3.4); step 7 closes the built ones with
their GREEN commit. Re-graded (RULES, "re-grade deferred minors in touched
text"): this plan's own text changes are §11.1's list and status, TRACE's
*Rows stage 1 changes* paragraph and `stage1probe.py`'s comments and Q1's
erratum (§3.2); the open deferred minors in that text are r1 M2 (AT28's
remedy) and r1 M8 (the pointer the clause uses), and none re-grades to
Critical or Important. The four sections' readings of the minors their
texts carry (AT87c's "leave <L> out" (r1 M1), a swapped root plate's exit
2 (r1 M2), the newest card's pointer (r1 M8)) each fail closed: no wrong
card, binding or address, and no printed command fails as printed (RULES'
likelihood test). r1 M7 did not pass that test: AT28's command under one
value for a set of two or more roots exits 2 as printed (plan review r2
S1 I-1); W14S1-PLAN-OPEN Q1 builds its fix.

| Entry | Item | Disposition |
|---|---|---|
| r1 | M1 | re-parked: the wording review, `design/WORDING_REVIEW.md` W14S1-WI1 |
| r1 | M2 | re-parked: the W-14 stage 3 spec (it changes `mr child`'s exit rule, C'-0) |
| r1 | M4 | built: `w14s1_later_card_line_later_card`, `w14s1_page_kept_as_lost_root_letters`, `w14s1_at47_line10_root_letters`, `w14s1_gone_seat_why_root_letters` run what they print |
| r1 | M5 | built: step 8 (T3g, walk 2b and the RPI texts in the toolkit chapter) |
| r1 | M6 | built: D10, `w14s1_hdr_cards_unchanged_at_31_or_less` |
| r1 | M7 | built: W14S1-PLAN-OPEN Q1 (§3.2), errata E59 item 7; rows `w14s1_at28_root_off_card_not_named`, `w14s1_at28_per_root` |
| r1 | M8 | re-parked: the wording review, W14S1-WI2 |
| r1 | N1, N2 | re-parked: the W-14 stage 2 spec (§3 prose) |
| r1 | N3 | built: `child.rs` grows every mask letter; `w14s1_child_walk2b_indexes` |
| r1 | N4 | built: D8, `w14s1_grown_g18_coin_refused` |
| r1 | N5 | closed: decided, `str::trim` kept |
| r2 | M1 | built: D14, `w14s1_common::with_root_letters` |
| r2 | N1 | built: D3 (`fi3_root_child.rs` at step W) |
| r2 | N2 | built: `w14s1_at47_root_line_last_value` names its fill |
| r2 | N3 | built: `w14s1_hdr_no_floor_refusal`'s Rule says what it checks |
| r2 | N4 | re-parked: the wording review, W14S1-WI3 |
| r3 | M1 | built: D4 |
| r3 | M2 | built: D14, `w14s1_root_letters_union` |
| r3 | N1, N2 | built: step H's doc comments; `GrownValue`'s derives |
| r3 | N3 | built: §3.4 (§11.1's status) |
| r4 | S1 M1, M2, M4, N1, N2 | built: D14 (`r3_stdin`); `w14s1_part1b_per_value` runs R3's command; D7; `contains`; the library legs build their requests |
| r4 | S1 M3, N3 | closed: decided (no failing input exists; the leg is kept as written) |
| r4 | S2 M1 to M5, N3, N4, N5 | built: D14, D12, D15, D13, D7, D6, D12, §3.4 |
| r4 | S2 N1, N2 | closed: as built; 36 line numbers measured by step 8 |
| r4 | S3 M1, N1, N3, N4 | re-parked: the W-14 stage 2 spec (§4, §9, §5e, §7 prose) |
| r4 | S3 N2, N5 | re-parked: the wording review, W14S1-WI4, W14S1-WI5 |
| final | M1 | built: §3.4 (the lists gain `fj3_proc_page_kept_as_lost`: 99 distinct, 96 TRACE rows, list (c) 75) |

### 3.4 The plan-owned edits (this PR's first commit)

Written by `design/plan-w14s1-parts/planowned.py` (each anchor asserted
once), on the base `96fcc847`; the build reads them as part of its base:

- **Fable final M1** (`w14-stage1-spec-final-deferred-minors`), its fix
  text verbatim: spec §11.1's measured paragraph and list (c) gain
  `fj3_proc_page_kept_as_lost` ("99 distinct, 96 of them TRACE rows";
  "(75: 74 by probe `c`, and `fj3_proc_page_kept_as_lost`)"), TRACE's
  *Rows stage 1 changes* the same ("(74 rows)"), and `stage1probe.py`'s
  measured line and "What it does not cover".
- **Review r3 N3**: §11.1's *Status* reads "reviewed (r1 to r4 and the
  final review) and frozen at `96fcc847`; built by
  `design/PLAN_build_w14-stage1.md`".
- **Review r4 S2 N5**: TRACE's "Of these, the 24 rows" names the three of
  the 24 that no probe fails.
- **FOLLOWUPS**: the dispositions of §3.3 (a **Dispositions** line in each
  of the four review entries); `w14-stage1-spec-final-deferred-minors`
  and `w14s1-runs-changed-allowlisted-rows` resolved (D11, §4.4); the new
  entry `api-stub-check-cli-stub-duplicates` (D16).
- **`design/WORDING_REVIEW.md`** Part B gains section "W14S1", the five
  wording issues §3.3 re-parks (W14S1-WI1 to WI5). The build adds no new
  user-visible wording: every text it prints is the spec's (WORDING_REVIEW
  Part A's W14S1-W1 to W47); D8's two `Error::Bip85` texts are codec-only
  and never printed by `mr`.
- **`ci/code-docs-exempt.txt`** (the plan's fold r1 commit, review r1
  S4 I-1): two lines, `# Not run by CI: W-14 stage 1's plan-assembly
  scripts.` and `^design/plan-w14s1-parts/`, as fold J3 exempted
  `design/plan-fold-j3-parts/`. Without them CI's `decide` job fails its
  step "No code names a docs file" (`ci/code-docs-check.sh`) on
  `design/plan-w14s1-parts/planowned.py`, which names
  `design/FOLLOWUPS.md`; no CI step runs that directory. Step 7.2 runs
  the `decide` job's five checks.
- **W14S1-PLAN-OPEN Q1** (the plan's fold r2 commit; §3.2, errata E59
  item 7): spec §5e *The move check T21 on a later card* ("never" scoped
  to "by checking no seat"; the one-root clause; a set made before stage
  1 with two or more roots re-made), §5c *Walk 2b* (that re-make), §11.1
  item 7 and Build impact (6) (`at28`'s `one_root`);
  `design/SPEC_ERRATA_mr_v0_1.md` E59 item 7; TRACE rows
  `w14s1_at28_per_root` and `w14s1_at28_root_off_card_not_named` (Quote
  and Rule; edit E39 carries them as they now read);
  `design/WORDING_REVIEW.md` W14S1-W47 (the clause; its section header
  reads 47 wordings); FOLLOWUPS `w14-stage1-spec-r1-deferred-minors`' M7
  disposition (built), `w14-stage1-build-impact` (6) (the clause; edit
  B1 carries it), `w14-stage1-plan-r1-deferred-minors`' ungraded S3 item
  (graded and answered), and the new entry
  `w14-stage1-plan-r2-deferred-minors` (review r2's Minors and Nits).

Measured after the edits, on the base: `trace-quote-check.py` "0 new, 214
allowlisted; 0 stale allowlist entries; 0 unparsed" and
`trace-runs-check.py` "0 new, 634 allowlisted; 0 stale … 0 not listed; 0
unparsed", both exit 0.

## 4. Tests: how each row is written, and where

### 4.1 One row, one test

- Every row of TRACE's section "W-14, stage 1: derivation and record
  grammar (spec)" is one test named as the row: codec rows in
  `crates/mr-codec/tests/w14s1_codec.rs`, CLI rows in
  `crates/mr-cli/tests/w14s1_cli.rs` (one block per section of the
  plan's authors, each block's helpers prefixed with its letter), the
  fixtures R3, R3A and R3S in `crates/mr-cli/tests/w14s1_common/mod.rs`
  beside `fj2_common`'s RN, RA, RS, RNR and `fj1_common`'s N, A (TRACE
  **Fixtures**).
- Every expected text is the spec's (the row's Quote and Rule, its
  paragraph's `\"` read as `"`, its line breaks joined by one space);
  values the spec does not print (card strings, set ids, an index the
  spec does not give) are computed by the fixtures or measured on the
  lead's build, each with a comment saying how.
- "Run what you print": every row about a command `mr` prints takes the
  command out of the printed text, fills it as the row says, runs it, and
  checks its exit code and output; `scripts/trace-runs-check.py` judges
  each such row a run, but the (P) rows §4.4 names.
- Every existing test the build changes is rewritten at step 1 to pin the
  new value or text (walk 2b's children, the 6-bit horizon, the stage-1
  texts), so it fails at RED and passes at its home step; the two retired
  rows' tests are deleted (§3.1 D13). The 12 spec-reading tests of §1 are
  not edited: they read the spec, and pass once steps C and P put §5c's
  and §5e/§5f's texts into RPI and `fold_j_pages.in`.
- Every row names, in §4.3's Kills column, one one-line mutation of
  `crates/*/src` that makes it fail, measured by the plan's authors on the
  lead's build (applied, the row run alone, FAIL seen, reverted).

### 4.2 Where a row first passes

A row's **home** is the GREEN step after which it passes and keeps
passing (measured: the lead's build was run whole after each of steps W,
H, C, P and L; §4.3's Home column is that measurement, not a reading).
Step 1's RED run fails every row of §4.3 and no other test but those §5
step 1.6 names; each GREEN step's checker
(`design/w14-tools/stage1steps.py`) fails the step if a row homed at or
before it fails, or if any test outside the table fails.

### 4.3 The row table

One line per test the build writes or changes (178): the 176 that fail at RED and the two rewritten tests that pass there by design (step 1.6). **Home** is the GREEN step after which it passes (§4.2); **Kills** names the one-line mutations of §4.5 it fails under (measured on the lead's build).

| Row | File | Home | Kills |
|---|---|---|---|
| `corpus_drift_gate` | `mr-cli/tests/m1_cli.rs` | H | X.11 |
| `fh_1_help_prints_the_procedure_word_for_word` | `mr-cli/tests/fh_items.rs` | C | X.1 |
| `fi_card_canon_1_successor_addendum_floor_refused` | `mr-codec/tests/fi1_layout.rs` | H | A.M8 |
| `fi_chain_abandon_art_full_mask_base_inclusive` | `mr-codec/tests/fi2_root.rs` | W | A.M1, A.M2 |
| `fi_chain_bip85_test_xprv_full_mask_mainnet_signet` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_chain_t3_window_exhausted` | `mr-codec/tests/fi2_root.rs` | W | A.M4 |
| `fi_chain_two_miss_rules_count_toward_window` | `mr-codec/tests/fi2_root.rs` | W | A.M3 |
| `fi_checklist_remake_after_t20_failure_same_strings` | `mr-cli/tests/fi8_checklist.rs` | C | C.A |
| `fi_checklist_t8_line` | `mr-cli/tests/fi8_checklist.rs` | C | C.A |
| `fi_checklist_t8_root_plate_as_ms1_and_words` | `mr-cli/tests/fi8_checklist.rs` | C | C.A |
| `fi_create_root_has_no_key_tail` | `mr-cli/tests/fi6_create_root.rs` | C | C.C |
| `fi_help_prints_the_thirteen_procedures_word_for_word` | `mr-cli/tests/fi10_pointer.rs` | P | X.1, X.2 |
| `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines` | `mr-cli/tests/fi7_kits.rs` | C | C.A |
| `fi_kits_later_card_line` | `mr-cli/tests/fi7_kits.rs` | L | C.L |
| `fi_kits_named_lines_identical_with_and_without_passphrase` | `mr-cli/tests/fi7_kits.rs` | C | C.B |
| `fi_kits_root_rehearsal_line` | `mr-cli/tests/fi7_kits.rs` | C | C.B |
| `fi_mask_reading_b_to_h_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_mask_reading_b_to_p_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_mask_reading_bd_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_root_passphrase_trezor_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_root_source_coins_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_root_source_dice_vector` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_root_source_pills_vector_and_letters_b_to_h` | `mr-codec/tests/fi2_root.rs` | W | A.M1 |
| `fi_verify_one_shape_card_output_byte_unchanged` | `mr-cli/tests/fi4_shapes.rs` | W | A.M1 |
| `fj1_first_card_bytes_unchanged` | `mr-cli/tests/fj1_guard.rs` | W | G.1 |
| `fj1_first_card_outputs_gain_only_j1_lines` | `mr-cli/tests/fj1_guard.rs` | L | G.2 |
| `fj1_hdr_floor_flag_still_refused` | `mr-codec/tests/fj1_wire.rs` | H | A.M7, A.M8 |
| `fj2_at21_option1_runs` | `mr-cli/tests/fj2_root.rs` | P | P.26 |
| `fj2_at21_without_root_letters` | `mr-cli/tests/fj2_root.rs` | L | P.25 |
| `fj2_at22_privacy_replacement_runs` | `mr-cli/tests/fj2_root.rs` | P | P.27 |
| `fj2_child_at27_addendum` | `mr-cli/tests/fj2_t21.rs` | P | K.11 |
| `fj2_flag_root_letters_help` | `mr-cli/tests/fj2_root.rs` | P | P.22 |
| `fj2_flag_root_letters_required_with_new_root` | `mr-cli/tests/fj2_root.rs` | P | P.23 |
| `fj2_flag_root_letters_values` | `mr-cli/tests/fj2_root.rs` | P | P.18 |
| `fj2_flag_root_with_later_card` | `mr-cli/tests/fj2_root.rs` | P | P.24 |
| `fj2_kit_later_card_line_and_at31` | `mr-cli/tests/fj2_t21.rs` | L | K.12 |
| `fj2_newroot_carry_over_runs` | `mr-cli/tests/fj2_root.rs` | C | P.28 |
| `fj2_proc_later_cards_text` | `mr-cli/tests/fj2_pages.rs` | C | K.20 |
| `fj2_proc_list_and_help` | `mr-cli/tests/fj2_pages.rs` | P | X.2, X.3 |
| `fj2_proc_page_adding_a_person` | `mr-cli/tests/fj2_pages.rs` | P | X.2 |
| `fj2_proc_page_replacing_a_seat` | `mr-cli/tests/fj2_pages.rs` | P | X.3 |
| `fj2_root_letters_every_kit_line` | `mr-cli/tests/fj2_root.rs` | P | P.21 |
| `fj2_root_letters_no_seat` | `mr-cli/tests/fj2_root.rs` | P | P.19 |
| `fj2_root_letters_printed_back` | `mr-cli/tests/fj2_root.rs` | P | P.20 |
| `fj2_root_outputs_gain_only_j2_lines` | `mr-cli/tests/fj2_guard.rs` | L | G.3 |
| `fj2_t21_at28_addendum` | `mr-cli/tests/fj2_t21.rs` | P | K.13 |
| `fj2_t21_at28_addendum_runs` | `mr-cli/tests/fj2_t21.rs` | P | K.14 |
| `fj2_t21_at28_privacy_only` | `mr-cli/tests/fj2_t21.rs` | P | K.15 |
| `fj2_t21_at28_successor_runs` | `mr-cli/tests/fj2_t21.rs` | P | K.16 |
| `fj2_t21_hot_seat_only_kept` | `mr-cli/tests/fj2_t21.rs` | P | X.12 |
| `fj2_t21_rehearsal_line_successor` | `mr-cli/tests/fj2_t21.rs` | P | K.17 |
| `fj2_t21_two_roots` | `mr-cli/tests/fj2_t21.rs` | P | K.18 |
| `fj2_t21_unused_root_plate` | `mr-cli/tests/fj2_t21.rs` | P | K.19 |
| `fj3_addendum_alone_gone_seat` | `mr-cli/tests/fj3_los.rs` | P | V.11 |
| `fj3_at47_chain_flags` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_fate_triggers` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_hk_text` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_hn_text` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_hs_text` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_part1b_without_root` | `mr-cli/tests/fj3_at47.rs` | P | S.F |
| `fj3_at47_r_sources` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_room_successor` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at47_root_line` | `mr-cli/tests/fj3_at47.rs` | P | S.D |
| `fj3_at47_root_line_conditions` | `mr-cli/tests/fj3_at47.rs` | P | S.D |
| `fj3_at47_root_line_hot_parent` | `mr-cli/tests/fj3_at47.rs` | P | S.D |
| `fj3_at47_text_carry_over` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_at48_not_gone` | `mr-cli/tests/fj3_at47.rs` | P | S.E |
| `fj3_at66_completed_by_refusals` | `mr-cli/tests/fj3_pages.rs` | L | V.18 |
| `fj3_destroyed_at43` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_destroyed_at43_several_cards` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_destroyed_lines_order` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_destroyed_never` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_destroyed_root_letters_clause` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_destroyed_root_letters_rerun` | `mr-cli/tests/fj3_los.rs` | L | V.12 |
| `fj3_destroyed_successor_line_empty` | `mr-cli/tests/fj3_los.rs` | P | V.12 |
| `fj3_flag_root_letters_values` | `mr-cli/tests/fj3_los.rs` | P | V.13 |
| `fj3_flag_verb_listed` | `mr-cli/tests/fj3_los.rs` | P | V.14 |
| `fj3_kit_outputs_gain_only_j3_lines` | `mr-cli/tests/fj3_kits.rs` | L | G.4 |
| `fj3_od_at43_compromised_older_epoch` | `mr-cli/tests/fj3_at47.rs` | P | S.E |
| `fj3_od_at43_reads_e_s` | `mr-cli/tests/fj3_at47.rs` | P | S.E |
| `fj3_proc_first_steps_live_card` | `mr-cli/tests/fj3_pages.rs` | P | X.4 |
| `fj3_proc_list_and_help` | `mr-cli/tests/fj3_pages.rs` | P | X.4 |
| `fj3_proc_page_first_steps` | `mr-cli/tests/fj3_pages.rs` | P | X.4 |
| `fj3_proc_page_journal_first` | `mr-cli/tests/fj3_pages.rs` | P | X.9 |
| `fj3_proc_page_kept_as_lost` | `mr-cli/tests/fj3_pages.rs` | P | X.8 |
| `fj3_proc_page_root_stolen` | `mr-cli/tests/fj3_pages.rs` | P | X.7 |
| `fj3_proc_rpi_restoring_when` | `mr-cli/tests/fj3_pages.rs` | C | X.10 |
| `fj3_recipe_hot_command` | `mr-cli/tests/fj3_at47.rs` | P | S.C |
| `fj3_refuse_at34` | `mr-cli/tests/fj3_los.rs` | P | V.15 |
| `fj3_refuse_at87` | `mr-cli/tests/fj3_los.rs` | P | V.16 |
| `fj3_refuse_at87_every_card` | `mr-cli/tests/fj3_los.rs` | P | V.17 |
| `fj3_refuse_step7_order` | `mr-cli/tests/fj3_los.rs` | P | V.17 |
| `fx_export_history_advice_names_a_shape_without_axis` | `mr-cli/tests/fx_export_epoch_axis.rs` | W | A.M1 |
| `fx_export_later_shape_past_shape_0_last_epoch` | `mr-cli/tests/fx_export_epoch_axis.rs` | W | A.M1 |
| `fx_export_mixed_card_default_scan_reaches_later_shape_epochs` | `mr-cli/tests/fx_export_epoch_axis.rs` | W | A.M1 |
| `fx_export_mixed_card_epochs_and_exhaustive_per_shape` | `mr-cli/tests/fx_export_epoch_axis.rs` | W | A.M1 |
| `fx_export_shape_capped_at_own_last_epoch` | `mr-cli/tests/fx_export_epoch_axis.rs` | W | A.M1 |
| `m12_fold_usage_error_closed_list` | `mr-cli/tests/m12_fold_e45.rs` | P | P.29 |
| `m13a_create_horizon_lt11_refused` | `mr-cli/tests/m13a_create_core.rs` | H | A.M9 |
| `m3_frozen_list_corpus_gate` | `mr-codec/tests/m3_render.rs` | H | X.11 |
| `m4_hdr_corpus_family` | `mr-codec/tests/m4_header.rs` | H | A.M7 |
| `m4_hdr_corpus_refusal_kinds` | `mr-codec/tests/m4_header.rs` | H | A.M8 |
| `m4_hdr_horizon_field` | `mr-codec/tests/m4_header.rs` | H | A.M6 |
| `m4_hdr_reserved_floor_flag` | `mr-codec/tests/m4_header.rs` | H | A.M7 |
| `w14s1_at21_per_value` | `mr-cli/tests/w14s1_cli.rs` | P | K.8 |
| `w14s1_at26b_values` | `mr-cli/tests/w14s1_cli.rs` | L | K.1 |
| `w14s1_at28_per_root` | `mr-cli/tests/w14s1_cli.rs` | P | K.5 |
| `w14s1_at28_root_off_card_not_named` | `mr-cli/tests/w14s1_cli.rs` | L | K.6 |
| `w14s1_at34_text` | `mr-cli/tests/w14s1_cli.rs` | L | V.3 |
| `w14s1_at47_line10_root_letters` | `mr-cli/tests/w14s1_cli.rs` | P | S.C, S.F |
| `w14s1_at47_root_line_last_value` | `mr-cli/tests/w14s1_cli.rs` | P | S.D |
| `w14s1_at87_text` | `mr-cli/tests/w14s1_cli.rs` | L | V.4 |
| `w14s1_at87c_text` | `mr-cli/tests/w14s1_cli.rs` | L | P.10 |
| `w14s1_child_letters_d_alone_same_d` | `mr-cli/tests/w14s1_cli.rs` | W | A.M1, A.M11 |
| `w14s1_child_walk2b_indexes` | `mr-cli/tests/w14s1_cli.rs` | W | A.M1, A.M11 |
| `w14s1_create_horizon_range` | `mr-cli/tests/w14s1_cli.rs` | H | A.M9 |
| `w14s1_flag_grown_none_create` | `mr-cli/tests/w14s1_cli.rs` | P | P.13 |
| `w14s1_flag_grown_none_lost` | `mr-cli/tests/w14s1_cli.rs` | P | V.6 |
| `w14s1_flag_horizon_help` | `mr-cli/tests/w14s1_cli.rs` | H | A.M10 |
| `w14s1_flag_root_letters_help` | `mr-cli/tests/w14s1_cli.rs` | P | P.11 |
| `w14s1_flag_root_letters_values` | `mr-cli/tests/w14s1_cli.rs` | P | P.1 |
| `w14s1_g31_printed_back` | `mr-cli/tests/w14s1_cli.rs` | L | K.2 |
| `w14s1_gone_seat_why_root_letters` | `mr-cli/tests/w14s1_cli.rs` | L | V.5 |
| `w14s1_grown_abandon_art_every_letter` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1, A.M2 |
| `w14s1_grown_bip85_test_xprv_every_letter` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1, A.M2 |
| `w14s1_grown_every_letter_starts_at_base` | `mr-codec/tests/w14s1_codec.rs` | W | A.M2 |
| `w14s1_grown_g18_coin_refused` | `mr-codec/tests/w14s1_codec.rs` | W | A.M5 |
| `w14s1_grown_misses_spend_index` | `mr-codec/tests/w14s1_codec.rs` | W | A.M3 |
| `w14s1_grown_t3g_window_exhausted` | `mr-codec/tests/w14s1_codec.rs` | W | A.M4 |
| `w14s1_grown_twice_after_root_letters_needed` | `mr-cli/tests/w14s1_cli.rs` | P | P.17 |
| `w14s1_grown_twice_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.15 |
| `w14s1_grown_value_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.14 |
| `w14s1_has_no_key_root_tail_letters` | `mr-cli/tests/w14s1_cli.rs` | C | C.C |
| `w14s1_hdr_cards_unchanged_at_31_or_less` | `mr-codec/tests/w14s1_codec.rs` | H | none in `crates/*/src` (it hashes the committed corpus files): A-F1, a one-byte edit of one of them |
| `w14s1_hdr_horizon_six_bits` | `mr-codec/tests/w14s1_codec.rs` | H | A.M6 |
| `w14s1_hdr_horizon_too_small_after_high_bit` | `mr-codec/tests/w14s1_codec.rs` | H | A.M7 |
| `w14s1_hdr_horizon_vectors` | `mr-codec/tests/w14s1_codec.rs` | H | A.M7 |
| `w14s1_hdr_no_floor_refusal` | `mr-codec/tests/w14s1_codec.rs` | H | A.M7, A.M8 |
| `w14s1_later_card_line_later_card` | `mr-cli/tests/w14s1_cli.rs` | L | K.4 |
| `w14s1_later_card_line_root_run` | `mr-cli/tests/w14s1_cli.rs` | L | K.3 |
| `w14s1_lost_root_letters_refusal_order` | `mr-cli/tests/w14s1_cli.rs` | P | V.2 |
| `w14s1_lost_root_letters_values` | `mr-cli/tests/w14s1_cli.rs` | P | V.1 |
| `w14s1_mask_reading_b_to_h_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_mask_reading_b_to_p_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_mask_reading_bd_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_page_adding_a_person_step_3` | `mr-cli/tests/w14s1_cli.rs` | P | K.9 |
| `w14s1_page_first_steps_root_letters` | `mr-cli/tests/w14s1_cli.rs` | L | V.7 |
| `w14s1_page_journal_setup_flags` | `mr-cli/tests/w14s1_cli.rs` | L | V.10 |
| `w14s1_page_kept_as_lost_root_letters` | `mr-cli/tests/w14s1_cli.rs` | L | V.9 |
| `w14s1_page_replacing_a_seat_flags` | `mr-cli/tests/w14s1_cli.rs` | P | K.10 |
| `w14s1_page_root_plate_stolen_step_1` | `mr-cli/tests/w14s1_cli.rs` | L | V.8 |
| `w14s1_part1b_per_value` | `mr-cli/tests/w14s1_cli.rs` | P | S.B |
| `w14s1_part1b_value_order` | `mr-cli/tests/w14s1_cli.rs` | P | S.A |
| `w14s1_proc_first_sitting_step_3` | `mr-cli/tests/w14s1_cli.rs` | C | C.E |
| `w14s1_proc_first_sitting_step_7` | `mr-cli/tests/w14s1_cli.rs` | C | C.F, C.A |
| `w14s1_proc_refuses_root_step_2_2` | `mr-cli/tests/w14s1_cli.rs` | C | C.G |
| `w14s1_proc_rehearsing_root_step_1` | `mr-cli/tests/w14s1_cli.rs` | C | C.K, C.B |
| `w14s1_proc_restoring_later_cards` | `mr-cli/tests/w14s1_cli.rs` | L | C.J, C.L, C.D |
| `w14s1_proc_restoring_own_letters_only` | `mr-cli/tests/w14s1_cli.rs` | C | C.I |
| `w14s1_proc_restoring_two_root_plates` | `mr-cli/tests/w14s1_cli.rs` | C | C.H, C.B, C.D |
| `w14s1_root_letters_bare_and_per_root_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.4 |
| `w14s1_root_letters_letter_in_two_roots_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.6 |
| `w14s1_root_letters_n_fifteen_taken` | `mr-cli/tests/w14s1_cli.rs` | P | P.16 |
| `w14s1_root_letters_needed_text` | `mr-cli/tests/w14s1_cli.rs` | L | P.12 |
| `w14s1_root_letters_none_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.3 |
| `w14s1_root_letters_refusal_order` | `mr-cli/tests/w14s1_cli.rs` | P | P.8 |
| `w14s1_root_letters_root_twice_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.5 |
| `w14s1_root_letters_skipped_root_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.7 |
| `w14s1_root_letters_union` | `mr-cli/tests/w14s1_cli.rs` | P | P.9 |
| `w14s1_root_letters_value_refused` | `mr-cli/tests/w14s1_cli.rs` | P | P.2 |
| `w14s1_root_passphrase_trezor_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_root_rehearsal_line_names_letters` | `mr-cli/tests/w14s1_cli.rs` | C | C.B, C.D |
| `w14s1_root_source_coins_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_root_source_dice_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_root_source_pills_walk2b` | `mr-codec/tests/w14s1_codec.rs` | W | A.M1 |
| `w14s1_successor_rehearsal_line_per_root` | `mr-cli/tests/w14s1_cli.rs` | P | K.7 |
| `w14s1_t8_letters_rule` | `mr-cli/tests/w14s1_cli.rs` | C | C.D, C.A |
| `w14s1_t8_line_names_letters` | `mr-cli/tests/w14s1_cli.rs` | C | C.A, C.D |

### 4.4 The runs lint: the 29 allowlisted rows the build changes, and the owed lines

Decided (D11): 10 lines dropped, 19 kept. Measured after step 1: `trace-runs-check.py` 0 new, 0 stale.

| Row | Section | Decision |
|---|---|---|
| `fi_checklist_t8_line` | C | dropped: runs its T8 command |
| `fi_create_root_has_no_key_tail` | C | dropped: runs the tail's `mr child --network testnet --letters D` |
| `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines` | C | dropped: runs its T8 command |
| `fi_kits_named_lines_identical_with_and_without_passphrase` | C | dropped: runs the rehearsal line on each card |
| `fi_kits_root_rehearsal_line` | C | dropped: runs the rehearsal line |
| `fj2_at22_privacy_replacement_runs` | P | dropped: runs AT28 taken from the printed line |
| `fj2_root_letters_no_seat` | P | dropped: runs RSA's AT28 command |
| `fj2_proc_later_cards_text` | K | dropped: runs its two `mr procedure` commands |
| `fj2_t21_at28_addendum` | K | dropped: runs AT28's command |
| `fj3_at66_completed_by_refusals` | V | dropped: runs AT66's `mr lost-or-stolen` taken from the page |
| `fj2_at21_without_root_letters` | P | kept: option (2) is partial-command advice (run again with the values); the test follows it, which definition 2 cannot judge |
| `fj2_flag_root_letters_values` | P | kept: a flag row pinning AT21's text; AT21's commands run in `fj2_at21_option1_runs` and `fj2_at21_option2_runs` |
| `fj2_flag_root_with_later_card` | P | kept: a refusal-text row; option (1) runs in `fj2_at21_option1_runs`, option (2) is partial advice |
| `fj2_root_letters_every_kit_line` | P | kept: AT26b is partial advice ("run `create` again with its values") |
| `fj2_root_letters_printed_back` | P | kept: AT26b, as above |
| `fj3_at47_text_carry_over` | S | kept: a text row; its command runs in `fj3_at47_runs_carry_over` |
| `fj3_at47_hk_text` | S | kept: a text row; `fj3_at47_hk_runs` runs it |
| `fj3_at47_hn_text` | S | kept: a text row; `fj3_at47_hn_runs` runs it |
| `fj3_at47_hs_text` | S | kept: a text row; `fj3_at47_hs_runs` runs it |
| `fj3_at47_root_line` | S | kept: a text row; `fj3_at47_root_line_runs` and `w14s1_at47_root_line_last_value` run it |
| `fj3_at47_fate_triggers` | S | kept: which seats and flags AT47's command holds; the forms run in the `*_runs` rows |
| `fj3_at47_r_sources` | S | kept: as `fj3_at47_fate_triggers` |
| `fj3_at47_root_line_conditions` | S | kept: as `fj3_at47_fate_triggers` |
| `fj3_od_at43_reads_e_s` | S | kept: the test runs the printed `mr member` command (exit 0), which definition 2 does not judge a run (known limit) |
| `fj3_od_at43_compromised_older_epoch` | S | kept: as `fj3_od_at43_reads_e_s` |
| `fj3_destroyed_root_letters_rerun` | V | kept: partial-command advice ("run this again adding …"), followed on the row's own command |
| `fj2_proc_list_and_help` | — | kept: the build does not edit its test (it reads the spec) |
| `fj2_proc_page_replacing_a_seat` | — | kept: as above |
| `fj3_proc_list_and_help` | — | kept: as above |

The 32 owed lines of FOLLOWUPS `w14s1-runs-owed` go at step 1 (D12). Nine (P) rows put
`["<row>", "runs nothing printed"]` in place (the lint cannot judge their runs, which take
the advised words from the printed text into the row's own command): `w14s1_at26b_values`,
`w14s1_at34_text`, `w14s1_at87_text`, `w14s1_at87c_text`, `w14s1_g31_printed_back`,
`w14s1_gone_seat_why_root_letters`, `w14s1_later_card_line_later_card`,
`w14s1_proc_restoring_later_cards`, `w14s1_root_letters_needed_text`. Every other owed row is
judged a run. `scripts/trace-runs-rows.txt` gains `w14s1_part1b_value_order` ("printed", the
plan's added row, which runs AT47's command), `fj2_kit_later_card_line_and_at31` ("printed":
its re-quote holds "as printed" and its test runs the line's `mr lost-or-stolen`) and "not
printed" lines for rows whose new text trips the advisory check but which are about no command
`mr` prints (the three output guards, `fj3_at48_not_gone`, `w14s1_root_letters_refusal_order`,
`w14s1_grown_twice_refused`, and the others E's blocks give, each named in its block).

### 4.5 The mutations

Each is one line of `crates/*/src` (`path:line: old -> new`), applied alone on the lead's build, the rows that name it run alone, each seen FAIL, then reverted. Line numbers are the build's final tree's.

**section A (walk 2b, the horizon)**

- **A.M1** `crates/mr-codec/src/bip85.rs:209: for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] { -> ..., 12] {` (26/26 rows killed)
- **A.M2** `crates/mr-codec/src/bip85.rs:218: for index in base..=last { -> for index in base + 1..=last {`
- **A.M3** `crates/mr-codec/src/bip85.rs:221: if injected == Some(GrownMiss::KeyInvalid) { -> if false {`
- **A.M4** `crates/mr-codec/src/bip85.rs:202: .checked_add(window - 1) -> .checked_add(window)`
- **A.M5** `crates/mr-codec/src/bip85.rs:192: if coin > 1 { -> if coin > 2 {`
- **A.M6** `crates/mr-codec/src/header.rs:757: w.write_bits(u64::from(y >> 5), 1); -> w.write_bits(0, 1);`
- **A.M7** `crates/mr-codec/src/header.rs:1266: let y = low + if high { 32 } else { 0 }; -> let y = low;`
- **A.M8** `crates/mr-codec/src/header.rs:1265: let high = read_bit(r, "horizon")?; -> let high = read_bit(r, "horizon")?; if high { return Err(Error::ReservedFlag("floor")); }`
- **A.M9** `crates/mr-codec/src/app/create.rs:2268: Some(y) if y > 63 => { -> Some(y) if y > 64 => {`
- **A.M10** `crates/mr-cli/src/create.rs:242: (11 … 63; 10 is the default, -> (11 … 64; 10 is the default,`
- **A.M11** `crates/mr-cli/src/child.rs:155: .map(|l| grown(&master, c, l)) -> .map(|l| grown(&master, 1 - c, l))`

**section G (the fold J guards)**

- **G.1** walk 2b: `crates/mr-codec/src/bip85.rs:200: let base = GROWN_BASE + GROWN_WINDOW * coin; -> let base = GROWN_BASE + 100 + GROWN_WINDOW * coin;` (fails at `fj1_guard.rs:767`, the bytes comparison). Stage-1 text: none; the row compares card bytes only, which no text change can move
- **G.2** walk 2b: `bip85.rs:200` as above (fails at `fj1_guard.rs:876`, the stdout comparison); text: `crates/mr-codec/src/error.rs:682: every letter of \`--letters\` matches -> every letter of --letters matches` (fails at `fj1_guard.rs:239`, `g_once`)
- **G.3** walk 2b: `bip85.rs:200` (fails at `fj2_guard.rs:88`, the stderr comparison); text: `error.rs:682` (fails at `g_once`)
- **G.4** walk 2b: `bip85.rs:200` (fails at `fj3_kits.rs:427`, the SHA-256 comparison); text: `error.rs:682` (fails at `g_once`)

**section C (`--letters`)**

- **C.A** `crates/mr-codec/src/error.rs:682`: `` `mr child --check --network {net} --letters {letters} MR1_CARD` `` -> `` `mr child --check --network {net} MR1_CARD` `` (T8)
- **C.B** `crates/mr-codec/src/error.rs:780`: the same change in the rehearsal line
- **C.C** `crates/mr-codec/src/error.rs:411`: `` `mr child --network {network} --letters {letter}` `` -> `` `mr child --network {network}` ``
- **C.D** `crates/mr-codec/src/chain_text.rs:1385`: `v.sort_unstable();` -> `v.reverse();` (`letters_csv`)
- **C.E** `crates/mr-codec/src/root_procedures.in:141`: `LETTERS as at step 2,` -> `LETTERS as at step 1,`
- **C.F** `root_procedures.in:165`: ``the `--letters` of the root's T8 line there,`` -> `the letters of the root's T8 line there,`
- **C.G** `root_procedures.in:269`: `(LETTERS as in "The first` -> `(LETTERS as at "The first`
- **C.H** `root_procedures.in:575`: `To tell the plates apart, run` -> `To tell plates apart, run`
- **C.I** `root_procedures.in:572`: ``prints the words of `--letters` alone)`` -> ``… only)``
- **C.J** `root_procedures.in:634`: ``(`--root-letters …` and`` -> ``(`--root-letters` and``
- **C.K** `root_procedures.in:754`: `kit notes' rehearsal line gives for root N,` -> `notes' rehearsal line gives for root N,`
- **C.L** `crates/mr-codec/src/error.rs:846`: `` `{} --grown none` `` -> `` `{}` `` (the later-card line)

**section P (`create`'s parser and refusals)**

- **P.1** mr-cli/src/create.rs:110: `requires = "later_card", ` -> (removed)
- **P.2** mr-codec/src/chain_text.rs:2201: `(1..=15).contains(&v)` -> `(1..=16).contains(&v)`
- **P.3** chain_text.rs:2193: `if list.trim().eq_ignore_ascii_case("none")` -> `if list.eq_ignore_ascii_case("none")`
- **P.4** chain_text.rs:2327: `if bare > 1 || (bare == 1 && values.len() > 1) {` -> `if bare > 1 {`
- **P.5** chain_text.rs:2341: `twice.first()` -> `twice.first().filter(|_| false)`
- **P.6** chain_text.rs:2354: `if let [n, m, ..] = holders[..]` -> `if let [n, m] = holders[..]`
- **P.7** chain_text.rs:2359: `(1..top).find(` -> `(2..top).find(`
- **P.8** mr-codec/src/app/create/rootrun.rs:132: `if first && !a.root_first_card {` -> `if first && !a.root_first_card && a.root_letters.is_empty() {`
- **P.9** chain_text.rs:2273: `m.values().flatten()` -> `m.values().take(1).flatten()`
- **P.10** chain_text.rs:1993: `Copy the values again` -> `Copy the letters again`
- **P.11** chain_text.rs:2170: `prints each root's move check` -> `prints the root's move check`
- **P.12** chain_text.rs:2175: `your old roots made` -> `your old root made`
- **P.13** chain_text.rs:2378: `text.trim().eq_ignore_ascii_case` -> `text.eq_ignore_ascii_case`
- **P.14** chain_text.rs:2387: ``"give `none`, as`` -> `"give none, as`
- **P.15** rootrun.rs:176: `if a.grown.len() > 1 {` -> `if a.grown.len() > 2 {`
- **P.16** chain_text.rs:2201: `(1..=15).contains(&v)` -> `(1..=14).contains(&v)`
- **P.17** rootrun.rs:167: `&& a.root_letters.is_empty() {` -> `&& a.root_letters.is_empty() && a.grown.len() < 2 {`
- **P.18** create.rs:110: `value_name = "[N:]L,…"` -> `value_name = "L,…"`
- **P.19** chain_text.rs:1993 (as w14s1_at87c_text)
- **P.20** chain_text.rs:2009: `` again with its `--root-letters` values as printed`` -> `again with its values as printed`
- **P.21** chain_text.rs:2009 (as above)
- **P.22** chain_text.rs:2170 (as w14s1_flag_root_letters_help)
- **P.23** chain_text.rs:2175 (as w14s1_root_letters_needed_text)
- **P.24** chain_text.rs:1884: `` with the `--root-letters` values of the line`` -> `` with the `--root-letters` letters of the line``
- **P.25** chain_text.rs:1884 (as above)
- **P.26** chain_text.rs:2056: `--letters {} {tail}` -> `--letters {}  {tail}` (two spaces)
- **P.27** chain_text.rs:2056 (as above)
- **P.28** mr-codec/src/error.rs:682: `--network {net} --letters {letters} MR1_CARD` -> `--network {net} MR1_CARD`
- **P.29** rootrun.rs:174: `Err(text) => return Err(Failure::usage(text)),` -> `Err(text) => return Err(Failure::fail(text)),`

**section K (`create`'s per-root texts)**

- **K.1** `crates/mr-codec/src/chain_text.rs:2009: root-made seats {s}; -> root-made seats {s}:`
- **K.2** `crates/mr-codec/src/chain_text.rs:2022: if n == 1 -> if n <= 2`
- **K.3** `crates/mr-codec/src/kits.rs:3278: out.push(error::later_card_line(&roots)); -> // out.push(error::later_card_line(&roots));`
- **K.4** `crates/mr-codec/src/kits.rs:3137: if r.role == Role::Creator && !card.later_card_roots.is_empty() -> if !card.later_card_roots.is_empty()`
- **K.5** `crates/mr-codec/src/chain_text.rs:2061: .join("; ") -> .join(", ")`
- **K.6** `crates/mr-codec/src/app/create/chainrun.rs:2333: .filter(|(_, l)| !l.is_empty()) -> .filter(|(_, _l)| true)`
- **K.7** `crates/mr-codec/src/chain_text.rs:2097: root_commands(roots, network, "MR1_CARD") -> root_commands(roots, network, "MR1_CARD ")`
- **K.8** `crates/mr-codec/src/chain_text.rs:1487: v.push(rl.flags()); -> v.push(rl.values().join(","));`
- **K.9** `crates/mr-codec/src/fold_j_pages.in:90: (`--root-letters …` and `--grown none`) -> (`--root-letters …`)`
- **K.10** `crates/mr-codec/src/fold_j_pages.in:135: (`--root-letters …` and `--grown none`) -> (`--root-letters …`)`
- **K.11** `crates/mr-codec/src/app/create/chainrun.rs:2328: kept_root_letters(&letters, &card.seat_letters) -> letters.clone()`
- **K.12** `crates/mr-codec/src/error.rs:846: as printed: `{} --grown none` -> as printed: `{}`` (also kits.rs:3278 above)
- **K.13** `crates/mr-codec/src/chain_text.rs:2086: take out each root plate below in turn -> take out each root plate in turn`
- **K.14** `crates/mr-codec/src/chain_text.rs:2056: `mr child --check --network {network} --letters -> `mr child --network {network} --check --letters`
- **K.15** `crates/mr-codec/src/chain_text.rs:2097: (as successor_rehearsal_line_per_root)`
- **K.16** `crates/mr-codec/src/app/create/chainrun.rs:2328: (as fj2_child_at27_addendum)`
- **K.17** `crates/mr-codec/src/chain_text.rs:2096: each root plate named here in turn -> each root plate in turn`
- **K.18** `crates/mr-codec/src/chain_text.rs:2061: (as at28_per_root)`
- **K.19** `crates/mr-codec/src/app/create/chainrun.rs:2333: (as at28_root_off_card_not_named)`
- **K.20** `crates/mr-codec/src/root_procedures.in:633: give `create` on each the flags of the line -> … of the lines`

**section S (AT47)**

- **S.C** `crates/mr-codec/src/lost_text.rs:775: prints each root's move check -> prints the root's move check`
- **S.D** `crates/mr-codec/src/chain_text.rs:2506: the command's last `--root-letters` value -> the command's first `--root-letters` value`
- **S.E** `crates/mr-codec/src/lost_text.rs:606: of this set's newest card, as printed -> of this set's cards, as printed`
- **S.F** `crates/mr-codec/src/chain_text.rs:2086: take out each root plate below in turn -> take out each root plate in turn`
- **S.B** `crates/mr-codec/src/chain_text.rs:2297: "{n}:{}", -> "{}",`
- **S.A** `crates/mr-codec/src/chain_text.rs:2294: .iter() -> .iter().rev()`

**section V (`mr lost-or-stolen`'s texts, the J3 pages)**

- **V.1** crates/mr-codec/src/chain_text.rs:2273: `m.values().flatten()` -> `m.values().take(1).flatten()`
- **V.2** crates/mr-cli/src/lost_or_stolen.rs:541: `if a.grown.len() > 1 {` -> `if a.grown.len() > 2 {`
- **V.3** crates/mr-codec/src/lost_text.rs:101: `give the \`--root-letters\` values` -> `give \`--root-letters\` values`
- **V.4** crates/mr-codec/src/lost_text.rs:189: `copy the values again (the` -> `copy the letters again (the`
- **V.5** crates/mr-codec/src/lost_text.rs:606: `run this again adding the \`--root-letters\`` -> `run this again adding \`--root-letters\``
- **V.6** crates/mr-cli/src/lost_or_stolen.rs:51: `value_name = "none"` -> `value_name = "NONE"`
- **V.7** crates/mr-codec/src/fold_j_pages.in:199: `always add the \`--root-letters\` values` -> `always add \`--root-letters\` values`
- **V.8** crates/mr-codec/src/fold_j_pages.in:289: `LETTERS\` being the \`--root-letters\`` -> `LETTERS\` being \`--root-letters\``
- **V.9** crates/mr-codec/src/fold_j_pages.in:345: `(\`--root-letters LETTERS\` being the` -> `(\`--root-letters LETTERS\` being`
- **V.10** crates/mr-codec/src/fold_j_pages.in:398: `"later-card flags FLAGS"` -> `"later-card flags FLAG"`
- **V.11** lost_text.rs:606 (as the gone seat's row)
- **V.12** lost_text.rs:606
- **V.13** crates/mr-cli/src/lost_or_stolen.rs:47: `value_name = "[N:]L,…"` -> `value_name = "L,…"`
- **V.14** lost_or_stolen.rs:47 (as above)
- **V.15** lost_text.rs:101 (as w14s1_at34_text)
- **V.16** lost_text.rs:189 (as w14s1_at87_text)
- **V.17** lost_text.rs:189
- **V.18** lost_text.rs:101

**the lead's** (the rows no section rewrote: the 12 spec-reading tests, the two corpus gates, `fj2_t21_hot_seat_only_kept`)

- **X.1** `crates/mr-codec/src/root_procedures.in`: `   ran: a re-run at this sitting uses the same one` -> `… the same root`
- **X.2** `crates/mr-codec/src/fold_j_pages.in`: "Adding a person (addendum)"'s first line, `at a free` -> `at a fresh`
- **X.3** `fold_j_pages.in`: "Replacing a seat"'s first line, `keeps its number and` -> `keeps its numbers and`
- **X.4** `fold_j_pages.in`: `Something is lost or stolen: move nothing yet.` -> `… move nothing now.`
- **X.7** `fold_j_pages.in`: `(also when it is lost and you treat it as` -> `… you see it as`
- **X.8** `fold_j_pages.in`: `only when you are certain no one has it or` -> `… sure …`
- **X.9** `fold_j_pages.in`: `Pre-print three pages at the front of the journal.` -> `Print three pages …`
- **X.10** `root_procedures.in`: `To tell the plates apart, run` -> `To tell plates apart, run`
- **X.11** `crates/mr-codec/src/corpus_m4.rs`: `m4_hdr_vec_horizon_63`'s `&["w14s1_hdr_horizon_vectors"]` -> `&["w14s1_hdr_horizon_six_bits"]`
- **X.12** `crates/mr-codec/src/app/create.rs:4368`: `if !kept_root.is_empty() {` -> `if true {`

## 5. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1, `export MR_REQUIRE_TOOLS=1` and `export
MR_REQUIRE_SHELLS=fish,zsh`. Run each `sh` block whole, as one call of
a fresh shell (your tool keeps no variable and no working directory
between calls), after these three lines: `cd
/scratch/code/shibboleth/mr-w14s1-build` (not for step 0's first block,
which makes that worktree) and step 0's two `export` lines. No block
reads a variable that another block set: each block sets every variable
it reads. The replay (§7) runs every block so, each in a fresh shell
under `set -u`, and fails on a block that reads a variable it did not
set. Capture each gate run once to a file under
`target/gate/` and grep that file; never run a suite twice for its counts.
"Stop and ask" is §6. Commit messages end with the attribution lines of
your session's system reminder.

**Every GREEN step's run** (steps 2 to 6) is the same commands after its
own edits, with that step's letter as `S` (W, H, C, P or L): its edits
and any extra command the step gives, then

```text
cargo build --locked --all-targets > target/gate/$S-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$S-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$S-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$S-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$S-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$S.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$S.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/plan-w14s1-check.py $S target/gate/$S.log
```

(each step's block spells them out with its letter). The checker
`design/plan-w14s1-check.py` (written by step 1, edit R1) reads §4.3's
table and prints: the rows homed at or before the step that fail (must
be none), the failing tests the table does not hold (must be none), how
many later rows fail, the table's rows that did not run (must be none),
then `step-ok`, or `step-FAIL` (stop and ask). Expected, every step:
`build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`; `nextest exit 100` (exit 0 at step 6, when no row
fails); the Summary line the step gives; the two TRACE checks' lines the
step gives (each ends `0 unparsed` with `0 new` and `0 stale`); the
checker's lines the step gives, ending `step-ok`. Then commit, as the
step says.

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/w14-stage1 ../mr-w14s1-build origin/plan/w14-stage1
cd ../mr-w14s1-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1 MR_REQUIRE_SHELLS=fish,zsh
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_w14-stage1.md && test -f scripts/plan-edits.py && echo inputs-present
grep -c 'W14S1-PLAN-OPEN Q[0-9]* ANSWERED' design/PLAN_build_w14-stage1.md
git merge-base --is-ancestor 96fcc847 HEAD && echo base-ok
/scratch/cache/ci-tools/bin/mk --version
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`;
`1` (each answered question's marker line, §3.2; fewer: stop and
ask); `base-ok`; `mk 0.13.0`.

Then the §2 check (its `11 True`) and the re-check of the main
citations (each `grep -cF` prints `1`):

```sh
python3 - <<'PY2'
import re
plan = open("design/PLAN_build_w14-stage1.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 11 + 1)))
PY2
grep -cF 'pub fn chain(root: &Xpriv, coin: u32, mask: u16) -> Result<Vec<ChainLink>, Error> {' crates/mr-codec/src/bip85.rs
grep -cF '            w.write_bits(0, 1); // the reserved floor flag' crates/mr-codec/src/header.rs
grep -cF 'pub fn t8_line(n: usize, net: &str) -> String {' crates/mr-codec/src/error.rs
grep -cF 'pub fn later_card_line(letters: &str) -> String {' crates/mr-codec/src/error.rs
grep -cF 'pub fn parse_root_letters(text: &str) -> Result<std::collections::BTreeSet<u8>, String> {' crates/mr-codec/src/chain_text.rs
grep -cF '    pub root_letters: Option<std::collections::BTreeSet<u8>>,' crates/mr-codec/src/app/request.rs
grep -cF '    pub successor_rehearsal: Vec<u8>,' crates/mr-codec/src/kits.rs
grep -cF '    let chain = chainrun::prelude(a, network, r)?;' crates/mr-codec/src/app/create.rs
grep -cF '    pub root_letters: Option<BTreeSet<u8>>,' crates/mr-cli/src/lost_or_stolen.rs
grep -cF 'fn fi_help_prints_the_thirteen_procedures_word_for_word() {' crates/mr-cli/tests/fi10_pointer.rs
grep -cF 'FOLD_J_PAGES = [' scripts/fold-i-clean-procedures.py
grep -cF 'fj1_guard.rs: %d values walk 2b' design/w14-tools/stage1rebase.py
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step D --check | tail -1
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step E --check | tail -1
```

Expected: `11 True`; then 12 lines of `1`; then `plan-edits: all 13 edit(s)
of step D apply (--check: nothing written)` and `plan-edits: all 56
edit(s) of step E apply (--check: nothing written)` (every other step's
edits are checked when applied: each step stops on a failure). Then the
baseline, **before** step 1 touches any file:

```sh
cargo nextest run --locked --no-fail-fast > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
grep -E '^ +FAIL \[' target/gate/base.log | sed -E 's/.*\) //' | sort -u
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
```

Expected: `base exit 100`; `4229 tests run: 4217 passed, 12 failed, 34 skipped`; exactly the 12 tests of §1,
one per line (with their crate and binary prefix
`mr-cli::cli_tests `); the two checks' lines
`4215 rows with a Quote column: 3594 quote spec text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new, 214 allowlisted); 0 stale allowlist entries; 0 unparsed` and `762 printed-command rows (listed "printed"): 128 run a printed command, 601 run nothing printed, 33 name a test not found; 634 misses: 0 new, 634 allowlisted; 0 stale allowlist entries; 24 rows listed "not printed"; 0 stale rows entries; advisory check: 784 rows flagged (137 by their quote, 196 by a run note, 396 by a hint, 464 by their test), 0 not listed; 0 unparsed`. Write down N0 and S0 of the summary
(measured: 4229 and 34). Any other output: stop and ask.

### Step 1: RED (the skeleton, the re-captured bases, every row, TRACE)

One commit. It adds the skeleton (letter **D**, §3.1 D2), the four fold
J bases re-captured under walk 2b and `fj1_guard.rs`'s values (1.3), every
W14S1 row's test, every existing test the build rewrites, the shared
fixtures, the header corpus files and the steps' checker (letter **R**),
the TRACE row texts and the lint lists (letter **E**), and TRACE's W14S1
count row (1.5); it changes no behaviour of `mr` (measured: the base's
suite on the skeleton alone is the base's). Its edit blocks are in §8;
apply them only with the commands below, in this order.

**1.1 New files.**

```sh
mkdir -p crates/mr-cli/tests/w14s1_common
touch crates/mr-cli/tests/w14s1_cli.rs crates/mr-cli/tests/w14s1_common/mod.rs crates/mr-codec/tests/w14s1_codec.rs crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_42_high_bit.json crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_52_high_bit.json crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_63.json design/w14-tools/stage1steps.py
```

**1.2 The skeleton** (edits D1 to D13, §8):

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step D
cargo build --locked --all-targets > target/gate/d-build.log 2>&1; echo "build exit $?"
```

Expected: `plan-edits: applied 13 edit(s) of step D to 8 file(s)`; `build exit 0`.

**1.3 The fold J bases under walk 2b** (Build impact (2); §3.1 D5; spec
§11.1's recipe, word for word): each base is captured at its fold J commit
with walk 2b's loop (`stage1probe.py a`), in a scratch clone outside
`/tmp`, then `stage1rebase.py` checks the four SHA-256s and rewrites
`fj1_guard.rs`'s 18 values. The clones' directory must be new.

```sh
B=/scratch/cache/w14s1-build-clones
test ! -e $B && mkdir -p $B && echo clones-dir-new
W=$(pwd)
for x in fj1:4fc748a6 fj2:77f65997 fj3:9f1fdba0; do n=${x%%:*}; c=${x##*:}; git clone -q --shared --no-checkout /scratch/code/shibboleth/mnemonic-refugium $B/$n && git -C $B/$n checkout -q --detach $c && (cd $B/$n && python3 -I $W/design/w14-tools/stage1probe.py a); done
(cd $B/fj1 && FJ1_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj1 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj1_capture_base$/)' > $B/fj1.log 2>&1; echo "fj1 capture exit $?")
(cd $B/fj2 && FJ2_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj2 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj2_capture_base$/)' > $B/fj2.log 2>&1; echo "fj2 capture exit $?")
(cd $B/fj3 && FJ3_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj3 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj3_capture_kit_base$/)' > $B/fj3.log 2>&1; echo "fj3 capture exit $?")
grep -hE '^ +Summary' $B/fj1.log $B/fj2.log $B/fj3.log | sed -E 's/^ +Summary \[ *[0-9.]+s\] //'
cp $B/fj1/crates/mr-cli/tests/fj1_base/runs.json crates/mr-cli/tests/fj1_base/runs.json
cp $B/fj1/crates/mr-cli/tests/fj1_base/cards.json crates/mr-cli/tests/fj1_base/cards.json
cp $B/fj2/crates/mr-cli/tests/fj2_base/runs.json crates/mr-cli/tests/fj2_base/runs.json
cp $B/fj3/crates/mr-cli/tests/fj3_base/kits.json crates/mr-cli/tests/fj3_base/kits.json
sha256sum crates/mr-cli/tests/fj1_base/runs.json crates/mr-cli/tests/fj1_base/cards.json crates/mr-cli/tests/fj2_base/runs.json crates/mr-cli/tests/fj3_base/kits.json
python3 -I design/w14-tools/stage1rebase.py
```

Expected: `clones-dir-new` (if the directory exists: stop and ask); `probe
a applied` three times; `fj1 capture exit 0`, `fj2 capture exit 0`, `fj3
capture exit 0`; `1 test run: 1 passed, 2791 skipped`, `1 test run: 1 passed, 2874 skipped` and `1 test run: 1 passed, 3063 skipped` (fj1, fj2, fj3); the four SHA-256s of spec §11.1, in this order
`6a276545f346866ecbd274c0878a23671429c99fa7464a1af2ded942bd4c4879`,
`df7dda221100d9ae8619ae66eef1353095a2af225ad8cd2534d03df508b83ebe`,
`b7225955f4a0f13de74e0797322843e0927bb84eb9c23f12da5fbc366adc994a`,
`d06519e591799825d3c2ee029ac8778afcc173404543c6cb2e5e428de45d9786`; then
`stage1rebase: 4 bases match; fj1_guard.rs: 18 values walk 2b's`. Never
re-capture after this commit.

**1.4 The tests** (edits R1 to R209, §8: the 74 rows, the
rewritten tests, the two retired tests deleted, `w14s1_common`, both
crates' `all.rs` lines, the header corpus files, the checker):

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step R
git rm -q crates/mr-codec/tests/vectors/m4_hdr_vec_floor_flag_refused.json && echo floor-vector-removed
```

Expected: `plan-edits: applied 209 edit(s) of step R to 33 file(s)`; `floor-vector-removed`.

**1.5 TRACE and the lint lists** (edits E1 to E56, §8: the
re-quoted rows, the rows whose Rule text the build's tests read, the two
retired rows, the four rows the plan adds, the runs and quote lists;
§4.4), then the W14S1 count row (it counts the W14S1 rows of TRACE's own
table by Kind and retires the two filter rows from FI-2 and FI-3):

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step E
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
st = [i for i, l in enumerate(lines) if l.startswith("## W-14, stage 1: derivation and record grammar (spec)")]
en = [i for i, l in enumerate(lines) if l.startswith("## Counts per phase")]
assert len(st) == 1 and len(en) == 1 and st[0] < en[0]
names = ["D", "P", "W", "O", "F", "V", "A"]
add = [0] * 7
for l in lines[st[0]:en[0]]:
    m = re.match(r"^\|.*\| ([A-Z]) \| W14S1 \| (w14s1_[a-z0-9_]+) \|", l)
    if m:
        add[names.index(m.group(1))] += 1
num = lambda x: int(x.strip().strip("*"))
def row_of(tag):
    at = [i for i, l in enumerate(lines) if l.startswith(f"| **{tag}** |")]
    assert len(at) == 1, (tag, at)
    return at[0]
# The two rows retired by W-14 stage 1: FI-2 and FI-3, each one A row.
ret = {"FI-2": "A", "FI-3": "A"}
old = {}
for tag, kind in ret.items():
    i = row_of(tag); c = lines[i].split("|")
    old[tag] = num(c[3])
    k = 4 + names.index(kind)
    assert num(c[k]) >= 1
    c[3] = f" **{num(c[3]) - 1}** "; c[k] = f" {num(c[k]) - 1} "
    lines[i] = "|".join(c)
tot = row_of("Total")
c = lines[tot].split("|")
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]
assert rows == sum(cols), (rows, cols)
sub = [0] * 7
sub[names.index("A")] = 2
new_rows = rows + sum(add) - 2
new_cols = [a + b - d for a, b, d in zip(cols, add, sub)]
old_total = lines[tot]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols):
    c[k] = f" {v} "
lines[tot] = "|".join(c)
row = ("| **W14S1** | W-14 stage 1 build: walk 2b, the horizon's high bit, every printed `mr child --check` naming `--letters`, the per-root `--root-letters`, `--grown none`, the later-card line on every card of a set with a root, G31 | **"
       + str(sum(add)) + "** | " + " | ".join(str(a) for a in add) + " | — | 0 |")
lines.insert(tot, row)
anchor = [i for i, l in enumerate(lines) if l.startswith("**FJ3 re-pinned test files**")]
assert len(anchor) == 1
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add) if a)
para = ("**W-14 stage 1 build** (spec §11.1; plan `design/PLAN_build_w14-stage1.md`; RED `<W14S1-RED>`, last GREEN `<W14S1-GREEN>`) adds "
        f"{sum(add)} rows ({delta}) in a new phase row W14S1: the rows of section \"W-14, stage 1: derivation and record grammar (spec)\", the plan's among them; "
        "it retires 2 rows (`fi_chain_letters_filter_d_at_b_successor_index`, FI-2, A −1; `fi_mr_child_letters_filter_d_at_b_successor_index`, FI-3, A −1): "
        f"FI-2 {old['FI-2']} to **{old['FI-2'] - 1}**, FI-3 {old['FI-3']} to **{old['FI-3'] - 1}**, the Total {rows:,} to **{new_rows:,}**. "
        "It rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: "
        f"{new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
end = next(i for i in range(anchor[0], len(lines)) if lines[i] == "")
lines.insert(end, "")
lines.insert(end + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old_total); print("new:", lines[tot + 1]); print("W14S1:", sum(add), add)
PY
grep -cE '\| W14S1 \| w14s1_[a-z0-9_]+ \|' design/TRACE_mr_v0_1.md
```

Expected: `plan-edits: applied 56 edit(s) of step E to 4 file(s)`; `old: | **Total** |  | **3522** | 123 | 1402 | 144 | 879 | 251 | 229 | 494 | — | 14 |`, `new: | **Total** |  | **3594** | 125 | 1421 | 144 | 909 | 257 | 239 | 499 | — | 14 |` and `W14S1: 74 [2, 19, 0, 30, 6, 10, 7]` (the 70 rows and the plan's 4; the two filter rows retired, FI-2 23 to 22 and FI-3 40 to 39); then `74`.

**1.6 Checks, then the RED run.**

```sh
cargo build --locked --all-targets > target/gate/red-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/red-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/red-rustdoc.log 2>&1; echo "rustdoc exit $?"
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
cat crates/mr-cli/tests/w14s1_cli.rs crates/mr-codec/tests/w14s1_codec.rs | grep -oE '^fn w14s1_[a-z0-9_]+\(\)' | sort | uniq -d
cat crates/mr-cli/tests/w14s1_cli.rs crates/mr-codec/tests/w14s1_codec.rs | grep -cE '^fn w14s1_[a-z0-9_]+\(\)'
cargo nextest run --locked --no-fail-fast > target/gate/red.log 2>&1; echo "red exit $?"
grep -E '^ +Summary' target/gate/red.log
python3 - target/gate/red.log <<'PY'
import re, sys
t = open("design/PLAN_build_w14-stage1.md").read()
t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
t = t[: t.index("\n\n")]
table = set(re.findall(r"^\| `([a-z][a-z0-9_]+)` \|", t, re.M))
name = lambda l: re.sub(r".*\) ", "", l).strip().split("::")[-1]
lines = open(sys.argv[1]).read().splitlines()
fails = {name(l) for l in lines if re.match(r"^ +FAIL \[", l)}
print("table rows:", len(table), "failing:", len(fails))
print("failing tests the table does not hold:", sorted(fails - table) or "none")
print("table rows passing at RED:", sorted(table - fails) or "none")
PY
```

Expected: `build exit 0`; `fmt exit 0`; `clippy exit 0`; `rustdoc exit 0`;
`4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`; `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed`; the `uniq -d` line prints nothing; `74`;
`red exit 100`; `4301 tests run: 4125 passed, 176 failed, 34 skipped` (N0 + 72 run: the 74 rows less the
two retired tests); `table rows: 178 failing: 176`; `failing tests the
table does not hold: none`; `table rows passing at RED:
['fj2_t21_hot_seat_only_kept', 'w14s1_hdr_cards_unchanged_at_31_or_less']`
(the first asserts a line is absent, which the base does not print
either; the second checks files step 1 itself writes: both by design,
§4.3). Any other passing row: stop and ask (its test does not check its
rule).

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/red-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/`
and `design/` (`unexpected: 1`). `target/gate/red-msg.txt` (written with
your file-editing tool, the attribution lines last):

```text
RED: W-14 stage 1 (spec §11.1)

Plan design/PLAN_build_w14-stage1.md, step 1: edits D1-D13 (the
skeleton), the fold J bases re-captured under walk 2b (stage1rebase.py),
edits R1-R209 (every W14S1 row, the rewritten tests, the fixtures,
the corpus files, the checker), edits E1-E56 (TRACE, the lint
lists), the W14S1 count row.

<the Summary line of target/gate/red.log>
table rows passing at RED: the two of §4.3
```

### Step 2: GREEN W, walk 2b (letter W)

#### Items

Build impact **(1)**, and with step 1.3's bases item **(2)**: `bip85::grown` and `grown_probe` replace the stub (walk 2b: every letter's search starts at `BASE(coin)`; T3g, G18; D8's two `Error::Bip85` texts); `chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`, `ROOT_WINDOW` and `Error::RootChainExhausted` are removed; `root::base` reads `GROWN_*`; `create`'s root children (`rootrun.rs`) and `mr child` (`child.rs`, every mask letter's child, so the fact "its fingerprint is this root's child <M>" reads the whole mask) take one letter at a time; the test helpers move to `grown` (D3); `m9_guard`'s every-variant list loses `RootChainExhausted`.

#### Rows homed here

33 tests (§4.3, Home W): `fi_chain_abandon_art_full_mask_base_inclusive`, `fi_chain_bip85_test_xprv_full_mask_mainnet_signet`, `fi_chain_t3_window_exhausted`, `fi_chain_two_miss_rules_count_toward_window`, `fi_mask_reading_b_to_h_vector`, `fi_mask_reading_b_to_p_vector`, `fi_mask_reading_bd_vector`, `fi_root_passphrase_trezor_vector`, `fi_root_source_coins_vector`, `fi_root_source_dice_vector`, `fi_root_source_pills_vector_and_letters_b_to_h`, `fi_verify_one_shape_card_output_byte_unchanged`, `fj1_first_card_bytes_unchanged`, `fx_export_history_advice_names_a_shape_without_axis`, `fx_export_later_shape_past_shape_0_last_epoch`, `fx_export_mixed_card_default_scan_reaches_later_shape_epochs`, `fx_export_mixed_card_epochs_and_exhaustive_per_shape`, `fx_export_shape_capped_at_own_last_epoch`, `w14s1_child_letters_d_alone_same_d`, `w14s1_child_walk2b_indexes`, `w14s1_grown_abandon_art_every_letter`, `w14s1_grown_bip85_test_xprv_every_letter`, `w14s1_grown_every_letter_starts_at_base`, `w14s1_grown_g18_coin_refused`, `w14s1_grown_misses_spend_index`, `w14s1_grown_t3g_window_exhausted`, `w14s1_mask_reading_b_to_h_walk2b`, `w14s1_mask_reading_b_to_p_walk2b`, `w14s1_mask_reading_bd_walk2b`, `w14s1_root_passphrase_trezor_walk2b`, `w14s1_root_source_coins_walk2b`, `w14s1_root_source_dice_walk2b`, `w14s1_root_source_pills_walk2b`.

#### The run

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step W
cargo build --locked --all-targets > target/gate/W-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/W-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/W-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/W-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/W-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/W.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/W.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/w14-tools/stage1steps.py W target/gate/W.log
```

Expected: `plan-edits: applied 22 edit(s) of step W to 11 file(s)`; `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit 100`; `4301 tests run: 4158 passed, 143 failed, 34 skipped`; the two TRACE lines `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` and `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed` (unchanged since step 1); then `rows homed at or before W that fail: none`, `other failing tests: none`, `later rows failing: 143`, `rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/W-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/W-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
GREEN W: W-14 stage 1, walk 2b

Plan design/PLAN_build_w14-stage1.md, step 2: edits W1-W22.

<the Summary line of target/gate/W.log>
<the checker's last line>
```

#### The edits of step 2 (letter W)

#### Edit W1: `crates/mr-cli/src/child.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::{ChainLink, grown};
````

#### Edit W2: `crates/mr-cli/src/child.rs` (replace)

````
    let links = chain(&master, c, mask)?;
````

````
    // Walk 2b, one letter at a time (spec §5c *Walk 2b*; §7 `mr child`):
    // every mask letter's child, so the fact "its fingerprint is this root's
    // child <M>" reads the whole mask.
    let links: Vec<ChainLink> = (1..=15u8)
        .filter(|l| mask & (1 << (15 - l)) != 0)
        .map(|l| grown(&master, c, l))
        .collect::<Result<_, _>>()?;
````

#### Edit W3: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````
    for link in mr_codec::bip85::chain(&x, coin(Network::Main), FX1.mask).expect("chain") {
````

````
    for link in (1..=15u8)
        .filter(|l| FX1.mask & (1 << (15 - l)) != 0)
        .map(|l| mr_codec::bip85::grown(&x, coin(Network::Main), l).expect("walk 2b"))
    {
````

#### Edit W4: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::{ChainLink, grown};
````

#### Edit W5: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
/// A fixture root's chain on `network` with `pass`.
fn links(r: &FixtureRoot, network: Network, pass: &str) -> Vec<ChainLink> {
    let e = read_root(1, r.words).expect("fixture root");
    chain(
        &root_master(&e, pass).expect("master"),
        coin(network),
        r.mask,
    )
    .expect("chain")
````

````
/// A fixture root's children on `network` with `pass`: walk 2b, one per
/// mask letter (spec §5c *Walk 2b*).
fn links(r: &FixtureRoot, network: Network, pass: &str) -> Vec<ChainLink> {
    let e = read_root(1, r.words).expect("fixture root");
    let x = root_master(&e, pass).expect("master");
    (1..=15u8)
        .filter(|l| r.mask & (1 << (15 - l)) != 0)
        .map(|l| grown(&x, coin(network), l).expect("walk 2b"))
        .collect()
````

#### Edit W6: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    mr_codec::bip85::chain(&x, coin(net), r.mask)
        .expect("its chain")
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter")
````

````
    let n = l as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    mr_codec::bip85::grown(&x, coin(net), n)
        .expect("walk 2b")
````

#### Edit W7: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
    let links = mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), mask).expect("its chain");
    let link = links
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter");
````

````
    let n = l as u8 - b'A';
    assert!(mask & (1 << (15 - n)) != 0, "a mask letter");
    let link = mr_codec::bip85::grown(&x, mr_codec::root::coin(NET), n).expect("walk 2b");
````

#### Edit W8: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
    mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), r.mask)
        .expect("its chain")
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter")
````

````
    let n = l as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    mr_codec::bip85::grown(&x, mr_codec::root::coin(NET), n)
        .expect("walk 2b")
````

#### Edit W9: `crates/mr-cli/tests/root_fixtures/mod.rs` (replace)

````
/// Root `r`'s child `letter` on `network`'s chain, the root read with
/// `passphrase`, loaded on a signer with `signer_passphrase`.
````

````
/// Root `r`'s child `letter` on `network` (walk 2b, spec §5c), the root read
/// with `passphrase`, loaded on a signer with `signer_passphrase`.
````

#### Edit W10: `crates/mr-cli/tests/root_fixtures/mod.rs` (replace)

````
    let links =
        mr_codec::bip85::chain(&x, mr_codec::root::coin(network), r.mask).expect("its chain");
    let l = links
        .iter()
        .find(|l| l.letter == letter as u8 - b'A')
        .expect("a mask letter");
````

````
    let n = letter as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    let l = mr_codec::bip85::grown(&x, mr_codec::root::coin(network), n).expect("walk 2b");
````

#### Edit W11: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::grown;
````

#### Edit W12: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    // The chain: each root's children.
    let c = coin(network);
    for r in roots.iter_mut() {
        let master = root_master(&r.entropy, &r.pass)?;
        let links: Vec<ChainLink> =
            chain(&master, c, r.mask).map_err(|e| Failure::from(e.for_root(r.n)))?;
        for l in links {
````

````
    // Walk 2b: each root's children, one mask letter at a time (spec §5c
    // *Walk 2b*).
    let c = coin(network);
    for r in roots.iter_mut() {
        let master = root_master(&r.entropy, &r.pass)?;
        for letter in (1..=15u8).filter(|l| r.mask & (1 << (15 - l)) != 0) {
            let l = grown(&master, c, letter).map_err(|e| Failure::from(e.for_root(r.n)))?;
````

#### Edit W13: `crates/mr-codec/src/bip85.rs` (replace)

````
/// Root mode's chain base (spec §5c *Root mode*, the chain: `BASE(coin) =
/// 270028 + 4096·coin`, *default*): the first index of coin 0's window.
pub const ROOT_CHAIN_BASE: u32 = 270_028;
/// The indexes of one coin's window (`BASE(coin) … BASE(coin) + 4095`).
pub const ROOT_WINDOW: u32 = 4096;

````

````
````

#### Edit W14: `crates/mr-codec/src/bip85.rs` (replace)

````
/// One link of a root's chain: the child for one mask letter.
````

````
/// One root child: the child walk 2b gives for one mask letter.
````

#### Edit W15: `crates/mr-codec/src/bip85.rs` (replace)

````
}

/// A root's chain (spec §5c *Root mode*): one link per letter of `mask`,
/// in order B … P.
pub fn chain(root: &Xpriv, coin: u32, mask: u16) -> Result<Vec<ChainLink>, Error> {
    chain_probe(root, coin, mask, ROOT_WINDOW, &|_| None)
}

/// A miss the chain's loop skips (spec §5c *Root mode*, the chain): an
/// invalid `k` (BIP-32 L81), or a child whose own BIP-39 seed gives an
/// invalid master key (BIP-32 L152).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainMiss {
    /// `k` is not a valid private key.
    KeyInvalid,
    /// The child's master key is invalid.
    MasterInvalid,
}

/// [`chain`] over a window of `window` indexes, with `miss(i)` naming an
/// index whose key or child master is to be read as invalid. Every build
/// calls it with [`ROOT_WINDOW`] and no miss; the probe lets a test reach
/// T3 and the two miss rules, neither of which occurs in practice.
#[doc(hidden)]
pub fn chain_probe(
    root: &Xpriv,
    coin: u32,
    mask: u16,
    window: u32,
    miss: &dyn Fn(u32) -> Option<ChainMiss>,
) -> Result<Vec<ChainLink>, Error> {
    if mask > 0x7fff || window == 0 {
        return Err(Error::Bip85(
            "a letter mask has 15 bits, B to P, and a window at least one index".into(),
        ));
    }
    let base = ROOT_WINDOW
        .checked_mul(coin)
        .and_then(|w| w.checked_add(ROOT_CHAIN_BASE))
        .filter(|b| b.checked_add(window).is_some_and(|e| e <= 1 << 31))
        .ok_or_else(|| Error::Bip85(format!("coin {coin} has no root window")))?;
    let last = base + window - 1;
    // prefix = root / 83696968' / 39' / 0' / 24'. An invalid prefix key
    // refuses the root (T3 class).
    let mut key = root.private_key;
    let mut code = Zeroizing::new(root.chain_code.to_bytes());
    for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] {
        let (k, c) = ckd_hardened(&key, &code, i).ok_or_else(|| {
            Error::Bip85("the root's chain prefix key is invalid (BIP-32)".into())
        })?;
        key.non_secure_erase();
        key = k;
        code = c;
    }
    let mut out = Vec::new();
    let mut i = base;
    for l in 1..=15u8 {
        if mask & (1 << (15 - l)) == 0 {
            continue;
        }
        loop {
            if i > last {
                key.non_secure_erase();
                return Err(Error::RootChainExhausted {
                    root: 1,
                    last,
                    letter: crate::header::letter_char(l),
                });
            }
            let index = i;
            i += 1;
            let injected = miss(index);
            // A miss: k invalid (BIP-32 L81) ...
            if injected == Some(ChainMiss::KeyInvalid) {
                continue;
            }
            let Some((mut k, _)) = ckd_hardened(&key, &code, index) else {
                continue;
            };
            let mut engine = hmac::HmacEngine::<sha512::Hash>::new(HMAC_KEY);
            engine.input(&k.secret_bytes());
            k.non_secure_erase();
            let ent =
                Zeroizing::new(hmac::Hmac::<sha512::Hash>::from_engine(engine).to_byte_array());
            if ent[0] >> 4 != l {
                continue;
            }
            // ... or the child's own BIP-39 seed gives an invalid master
            // key (BIP-32 L152).
            if injected == Some(ChainMiss::MasterInvalid) {
                continue;
            }
            let Ok(child) = Seed::from_entropy(crate::seeds::SeedLanguage::English, &ent[..32], "")
            else {
                continue;
            };
            out.push(ChainLink {
                letter: l,
                index,
                words: child.words_text(),
                fingerprint: child.master_fingerprint(),
            });
            break;
        }
    }
    key.non_secure_erase();
    Ok(out)
````

````
````

#### Edit W16: `crates/mr-codec/src/bip85.rs` (replace)

````
    let _ = (root, coin, letter, window, miss);
    Err(Error::Bip85(
        "walk 2b is not built yet (W-14 stage 1 plan, step W)".into(),
    ))
````

````
    if coin > 1 {
        return Err(Error::GrownCoin(coin));
    }
    if !(1..=15).contains(&letter) || window == 0 {
        return Err(Error::Bip85(
            "a grown letter is B to P (1 to 15), and a window at least one index".into(),
        ));
    }
    let base = GROWN_BASE + GROWN_WINDOW * coin;
    let last = base
        .checked_add(window - 1)
        .filter(|e| *e < 1 << 31)
        .ok_or_else(|| Error::Bip85(format!("a window of {window} indexes passes 2^31")))?;
    // prefix = root / 83696968' / 39' / 0' / 24'. An invalid prefix key
    // refuses the root (T3g's class).
    let mut key = root.private_key;
    let mut code = Zeroizing::new(root.chain_code.to_bytes());
    for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] {
        let (k, c) = ckd_hardened(&key, &code, i).ok_or_else(|| {
            Error::Bip85("the root's grown prefix key is invalid (BIP-32)".into())
        })?;
        key.non_secure_erase();
        key = k;
        code = c;
    }
    // Every letter's search starts at BASE(coin).
    for index in base..=last {
        let injected = miss(index);
        // A miss: k invalid (BIP-32 L81) ...
        if injected == Some(GrownMiss::KeyInvalid) {
            continue;
        }
        let Some((mut k, _)) = ckd_hardened(&key, &code, index) else {
            continue;
        };
        let mut engine = hmac::HmacEngine::<sha512::Hash>::new(HMAC_KEY);
        engine.input(&k.secret_bytes());
        k.non_secure_erase();
        let ent = Zeroizing::new(hmac::Hmac::<sha512::Hash>::from_engine(engine).to_byte_array());
        if ent[0] >> 4 != letter {
            continue;
        }
        // ... or the child's own BIP-39 seed gives an invalid master key
        // (BIP-32 L152).
        if injected == Some(GrownMiss::MasterInvalid) {
            continue;
        }
        let Ok(child) = Seed::from_entropy(crate::seeds::SeedLanguage::English, &ent[..32], "")
        else {
            continue;
        };
        key.non_secure_erase();
        return Ok(ChainLink {
            letter,
            index,
            words: child.words_text(),
            fingerprint: child.master_fingerprint(),
        });
    }
    key.non_secure_erase();
    Err(Error::GrownWindowExhausted {
        root: 1,
        last,
        letter: crate::header::letter_char(letter),
    })
````

#### Edit W17: `crates/mr-codec/src/bip85.rs` (replace)

````
    // Spec §5c, `chain()` unit vector (2): `abandon ×23 art`, mask 0.
    PublishedTail {
        name: "spec chain() vector (2), abandon x23 art",
````

````
    // Spec §5c, walk 2b unit vector (2): `abandon ×23 art`, mask 0.
    PublishedTail {
        name: "spec walk 2b vector (2), abandon x23 art",
````

#### Edit W18: `crates/mr-codec/src/error.rs` (replace)

````
    /// **T3** (spec §5c *Root mode*, the chain): no index of the window
    /// `BASE(coin) … BASE(coin) + 4095` gives the next mask letter.
    #[error("root {root}'s chain passes index {last} without letter {letter}")]
    RootChainExhausted {
        /// The root's position (`create`'s command-line position; 1 for
        /// `mr root` and `mr child`).
        root: usize,
        /// The window's last index, `BASE(coin) + 4095`.
        last: u32,
        /// The letter not found.
        letter: char,
    },

````

````
````

#### Edit W19: `crates/mr-codec/src/error.rs` (replace)

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
                root: n,
                last,
                letter,
            },
````

````
````

#### Edit W20: `crates/mr-codec/src/root.rs` (replace)

````
/// The chain's coin for `network` (spec §5c: "coin 0 mainnet, 1
/// signet/test/regtest").
````

````
/// Walk 2b's coin for `network` (spec §5c *Walk 2b*: coin 0 for mainnet,
/// coin 1 for signet, testnet and regtest).
````

#### Edit W21: `crates/mr-codec/src/root.rs` (replace)

````
    crate::bip85::ROOT_CHAIN_BASE + crate::bip85::ROOT_WINDOW * coin
````

````
    crate::bip85::GROWN_BASE + crate::bip85::GROWN_WINDOW * coin
````

#### Edit W22: `crates/mr-codec/tests/m9_guard.rs` (replace)

````
        Error::RootChainExhausted {
            root: 1,
            last: 274_219,
            letter: 'D',
        },
````

````
````

### Step 3: GREEN H, the horizon's high bit (letter H)

#### Items

Build impact **(3)** and **(4)**: `header.rs` writes `y & 31` in 5 bits then `y >> 5` in 1 bit (refusing `y > 63`, "horizon {y} does not fit 6 bits") and reads both under the field name "horizon", the value refused below 11 once both parts are read; the floor-flag refusal goes (`Error::ReservedFlag` and `RESERVED_FLAG_REFUSAL` stay); `HorizonTooSmall` reads "11 to 63"; `create` refuses `--horizon` above 63 with §7's text; the `--horizon` help of `create`, `upgrade`, `CreateRequest` and the API stub reads "11 … 63"; the doc comments that named the floor flag name the high bit; `corpus_m4.rs` writes the three new vectors and renames the floor vector (D4).

#### Rows homed here

16 tests (§4.3, Home H): `corpus_drift_gate`, `fi_card_canon_1_successor_addendum_floor_refused`, `fj1_hdr_floor_flag_still_refused`, `m13a_create_horizon_lt11_refused`, `m3_frozen_list_corpus_gate`, `m4_hdr_corpus_family`, `m4_hdr_corpus_refusal_kinds`, `m4_hdr_horizon_field`, `m4_hdr_reserved_floor_flag`, `w14s1_create_horizon_range`, `w14s1_flag_horizon_help`, `w14s1_hdr_cards_unchanged_at_31_or_less`, `w14s1_hdr_horizon_six_bits`, `w14s1_hdr_horizon_too_small_after_high_bit`, `w14s1_hdr_horizon_vectors`, `w14s1_hdr_no_floor_refusal`.

#### The run

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step H
cargo build --locked --all-targets > target/gate/H-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/H-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/H-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/H-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/H-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/H.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/H.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/w14-tools/stage1steps.py H target/gate/H.log
```

Expected: `plan-edits: applied 19 edit(s) of step H to 9 file(s)`; `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit 100`; `4301 tests run: 4173 passed, 128 failed, 34 skipped`; the two TRACE lines `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` and `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed` (unchanged since step 1); then `rows homed at or before H that fail: none`, `other failing tests: none`, `later rows failing: 128`, `rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/H-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/H-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
GREEN H: W-14 stage 1, the horizon's high bit

Plan design/PLAN_build_w14-stage1.md, step 3: edits H1-H19.

<the Summary line of target/gate/H.log>
<the checker's last line>
```

#### The edits of step 3 (letter H)

#### Edit H1: `crates/mr-cli/src/create.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H2: `crates/mr-cli/src/upgrade.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H3: `crates/mr-codec/src/app/create.rs` (replace)

````
            Some(y) if y > 31 => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon field holds 11 … 31 years (§3)"
````

````
            Some(y) if y > 63 => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon field holds 11 … 63 years (§3)"
````

#### Edit H4: `crates/mr-codec/src/app/request.rs` (replace)

````
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
    /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

#### Edit H5: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
    // *Shapes*): version, the 8 card flags, the horizon and floor flag,
````

````
    // *Shapes*): version, the 8 card flags, the horizon (5 low bits, then
    // its high bit),
````

#### Edit H6: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
    let mut floor = B::start(V, &[HORIZON, SEAT_LETTER]);
    floor
        .push(20, header::HORIZON_BITS)
````

````
    // W-14 stage 1 (spec §3 *Horizon*): the bit after the 5 low bits is the
    // horizon's high bit, so 20 then 1 is a valid horizon of 52 (before it,
    // fold I's floor-flag vector).
    let mut horizon52 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon52
        .push(20, header::HORIZON_BITS)
        .push(1, 1)
        .shape(&[PRESET])
        .u1_s1_preset0();
    let mut horizon42 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon42
        .push(10, header::HORIZON_BITS)
        .push(1, 1)
        .shape(&[PRESET])
        .u1_s1_preset0();
    let mut horizon63 = B::start(V, &[HORIZON, SEAT_LETTER]);
    horizon63
        .push(31, header::HORIZON_BITS)
````

#### Edit H7: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
            "m4_hdr_vec_floor_flag_refused",
            &["m4_hdr_reserved_floor_flag"],
            "a v1 card with a horizon and the floor flag set",
            floor,
````

````
            "m4_hdr_vec_horizon_52_high_bit",
            &["m4_hdr_reserved_floor_flag", "w14s1_hdr_horizon_vectors"],
            "a horizon of 52: 5 low bits 20, then the high bit 1 (W-14 stage 1; before it, the floor-flag vector, refused)",
            horizon52,
        ),
        raw(
            "m4_hdr_vec_horizon_42_high_bit",
            &["w14s1_hdr_horizon_vectors"],
            "a horizon of 42: 5 low bits 10, then the high bit 1 (W-14 stage 1)",
            horizon42,
        ),
        raw(
            "m4_hdr_vec_horizon_63",
            &["w14s1_hdr_horizon_vectors"],
            "a horizon of 63: 5 low bits 31, then the high bit 1 (W-14 stage 1)",
            horizon63,
````

#### Edit H8: `crates/mr-codec/src/error.rs` (replace)

````
    /// The reserved floor flag is set on a v1 card (spec §3 "Reserved flags
    /// (D)"; fold J, slice J1 defines the successor and addendum flags, so
    /// only the floor flag stays reserved). The displayed text is exactly
    /// the spec's pinned text; the field names the flag (`"floor"`, the bit
    /// after the horizon) and is not displayed.
````

````
    /// A reserved flag set on a v1 card (spec §3 "Reserved flags (D)"). Fold
    /// J, slice J1 defines the successor and addendum flags, and W-14 stage 1
    /// spends fold I's floor flag as the horizon's high bit, so no decode
    /// returns it; it stays for the tests that name it. The displayed text is
    /// exactly the spec's pinned text; the field names the flag and is not
    /// displayed.
````

#### Edit H9: `crates/mr-codec/src/error.rs` (replace)

````
    /// A horizon of 0 … 10 (spec §3: "a value of 0 … 10 is refused (absent
    /// means 10, so a present value must raise it)").
    #[error("a horizon of {0} years is refused: absent means 10, so a written horizon is 11 to 31")]
````

````
    /// A horizon of 0 … 10 (spec §3 *Horizon*: "a value of 0 … 10 is refused,
    /// once both parts are read").
    #[error("a horizon of {0} years is refused: absent means 10, so a written horizon is 11 to 63")]
````

#### Edit H10: `crates/mr-codec/src/header.rs` (replace)

````
//! ([`card_flag`]), the horizon and its floor flag, K − 1 and S_total − 1
````

````
//! ([`card_flag`]), the horizon (its 5 low bits, then its high bit), K − 1 and S_total − 1
````

#### Edit H11: `crates/mr-codec/src/header.rs` (replace)

````
    /// The horizon field (and its reserved floor flag) present.
````

````
    /// The horizon field (its 5 low bits and its high bit) present.
````

#### Edit H12: `crates/mr-codec/src/header.rs` (replace)

````
/// Width of the horizon field (spec §3: "5 bits, whole years, 11 … 31").
````

````
/// Width of the horizon field's low part (spec §3 *Horizon*: "its 5 low bits
/// are written first, as before, then its high bit"; W-14 stage 1): the
/// field is these 5 bits and one high bit, whole years, 11 … 63.
````

#### Edit H13: `crates/mr-codec/src/header.rs` (replace)

````
/// The reserved floor flag is not represented: it is 0 on every card this
/// version reads or writes. The successor and addendum flags are
/// [`Header::link`] (fold J, slice J1, spec §5d).
````

````
/// The horizon's high bit (W-14 stage 1, in the place of fold I's reserved
/// floor flag) is part of [`Header::horizon`]. The successor and addendum
/// flags are [`Header::link`] (fold J, slice J1, spec §5d).
````

#### Edit H14: `crates/mr-codec/src/header.rs` (replace)

````
    /// The horizon in whole years (11 … 31), when flagged.
````

````
    /// The horizon in whole years (11 … 63), when flagged.
````

#### Edit H15: `crates/mr-codec/src/header.rs` (replace)

````
            if y >= 1 << HORIZON_BITS {
                return bad(format!("horizon {y} does not fit {HORIZON_BITS} bits"));
            }
            w.write_bits(u64::from(y), HORIZON_BITS);
            w.write_bits(0, 1); // the reserved floor flag
````

````
            if y > 63 {
                return bad(format!("horizon {y} does not fit 6 bits"));
            }
            // Spec §3 *Horizon* (W-14 stage 1): the 5 low bits, then the
            // high bit.
            w.write_bits(u64::from(y & 31), HORIZON_BITS);
            w.write_bits(u64::from(y >> 5), 1);
````

#### Edit H16: `crates/mr-codec/src/header.rs` (replace)

````
/// own-wallet flag cleared"); their fields (the horizon and floor flag, m
````

````
/// own-wallet flag cleared"); their fields (the horizon with its high bit, m
````

#### Edit H17: `crates/mr-codec/src/header.rs` (replace)

````
        let y = read(r, HORIZON_BITS, "horizon")? as u8;
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
        }
        if read_bit(r, "floor flag")? {
            return Err(Error::ReservedFlag("floor"));
````

````
        // Spec §3 *Horizon* (W-14 stage 1): the 5 low bits, then the high
        // bit, both read as the horizon field; the value is the 5 bits plus
        // 32 × the high bit, refused below 11 once both parts are read.
        let low = read(r, HORIZON_BITS, "horizon")? as u8;
        let high = read_bit(r, "horizon")?;
        let y = low + if high { 32 } else { 0 };
        if y < HORIZON_MIN {
            return Err(Error::HorizonTooSmall(y));
````

#### Edit H18: `crates/mr-codec/src/identity.rs` (replace)

````
//!   field (with its reserved floor flag), m, the seat map, the bundle list
````

````
//!   field (with its high bit), m, the seat map, the bundle list
````

#### Edit H19: `scripts/api-stub/lib_stub.rs` (replace)

````
            /// The heir's default scan horizon in years (11 … 31; 10 is the default,
````

````
            /// The heir's default scan horizon in years (11 … 63; 10 is the default,
````

### Step 4: GREEN C, every printed `mr child --check` names `--letters` (letter C)

#### Items

Build impact **(5)**: `error::t8_line` and `root_rehearsal_line` take root <n>'s letters (`chain_text::letters_csv` of its mask) and print `--letters <letters>`; their callers (`rootrun.rs`, `kits.rs`) pass them; `has_no_key_root_tail` prints `--letters <L>`; RPI's four sections copied whole from §5c (D6: the header and eight places).

#### Rows homed here

21 tests (§4.3, Home C): `fh_1_help_prints_the_procedure_word_for_word`, `fi_checklist_remake_after_t20_failure_same_strings`, `fi_checklist_t8_line`, `fi_checklist_t8_root_plate_as_ms1_and_words`, `fi_create_root_has_no_key_tail`, `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`, `fi_kits_named_lines_identical_with_and_without_passphrase`, `fi_kits_root_rehearsal_line`, `fj2_newroot_carry_over_runs`, `fj2_proc_later_cards_text`, `fj3_proc_rpi_restoring_when`, `w14s1_has_no_key_root_tail_letters`, `w14s1_proc_first_sitting_step_3`, `w14s1_proc_first_sitting_step_7`, `w14s1_proc_refuses_root_step_2_2`, `w14s1_proc_rehearsing_root_step_1`, `w14s1_proc_restoring_own_letters_only`, `w14s1_proc_restoring_two_root_plates`, `w14s1_root_rehearsal_line_names_letters`, `w14s1_t8_letters_rule`, `w14s1_t8_line_names_letters`.

#### The run

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step C
cargo build --locked --all-targets > target/gate/C-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/C-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/C-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/C-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/C-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/C.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/C.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/w14-tools/stage1steps.py C target/gate/C.log
```

Expected: `plan-edits: applied 13 edit(s) of step C to 4 file(s)`; `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit 100`; `4301 tests run: 4194 passed, 107 failed, 34 skipped`; the two TRACE lines `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` and `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed` (unchanged since step 1); then `rows homed at or before C that fail: none`, `other failing tests: none`, `later rows failing: 107`, `rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/C-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/C-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
GREEN C: W-14 stage 1, every printed `mr child --check` names `--letters`

Plan design/PLAN_build_w14-stage1.md, step 4: edits C1-C13.

<the Summary line of target/gate/C.log>
<the checker's last line>
```

#### The edits of step 4 (letter C)

#### Edit C1: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
        out.push(mr_codec::error::t8_line(r.n, &net));
````

````
        out.push(mr_codec::error::t8_line(
            r.n,
            &net,
            &mr_codec::chain_text::letters_csv(&r.letters()),
        ));
````

#### Edit C2: `crates/mr-codec/src/error.rs` (replace)

````
/// `path`.
pub fn has_no_key_root_tail(network: &str, root: usize, letter: char, path: &str) -> String {
    format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network {network}`, root {root} typed at its prompt, prints root {root}'s child {letter}'s words; load them on this seat's signer with no passphrase and export the key at {path}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
````

````
/// `path`: its `mr child` names `--letters <L>` (W-14 stage 1).
pub fn has_no_key_root_tail(network: &str, root: usize, letter: char, path: &str) -> String {
    format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network {network} --letters {letter}`, root {root} typed at its prompt, prints root {root}'s child {letter}'s words; load them on this seat's signer with no passphrase and export the key at {path}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
````

#### Edit C3: `crates/mr-codec/src/error.rs` (replace)

````
/// ended by <the procedure pointer "When a day-0 check fails">; also the
/// kit notes' T8 line.
pub fn t8_line(n: usize, net: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

````
/// `letters` root `n`'s mask letters as `mr child --letters` takes them
/// ("B,D": `chain_text::letters_csv`; W-14 stage 1), ended by <the procedure
/// pointer "When a day-0 check fails">; also the kit notes' T8 line.
pub fn t8_line(n: usize, net: &str, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

#### Edit C4: `crates/mr-codec/src/error.rs` (replace)

````
/// The root rehearsal line of root `n` (spec §7 `create` *Root mode: kits*).
pub fn root_rehearsal_line(n: usize, net: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

````
/// The root rehearsal line of root `n` (spec §7 `create` *Root mode: kits*),
/// `letters` as [`t8_line`]'s (W-14 stage 1).
pub fn root_rehearsal_line(n: usize, net: &str, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

#### Edit C5: `crates/mr-codec/src/kits.rs` (replace)

````
    for x in &card.roots {
        out.push(error::t8_line(x.n, &net));
    }
    for x in &card.roots {
        out.push(error::root_rehearsal_line(x.n, &net));
````

````
    // Each root's T8 line and rehearsal line name its mask letters (spec §7
    // `create` *Root mode: day-0 checks*, *Root mode: kits*; W-14 stage 1).
    let letters = |x: &KitRoot| {
        crate::chain_text::letters_csv(&x.letters.iter().map(|(l, _)| *l).collect::<Vec<u8>>())
    };
    for x in &card.roots {
        out.push(error::t8_line(x.n, &net, &letters(x)));
    }
    for x in &card.roots {
        out.push(error::root_rehearsal_line(x.n, &net, &letters(x)));
````

#### Edit C6: `crates/mr-codec/src/root_procedures.in` (replace)

````
// forgotten passphrase"; plan design/PLAN_build_fold-j3.md step P): do not edit.
````

````
// forgotten passphrase"; plan design/PLAN_build_fold-j3.md step P), then W-14 stage
// 1's four sections copied whole from spec §5c (spec §11.1 Build impact (5)): do not edit.
````

#### Edit C7: `crates/mr-codec/src/root_procedures.in` (replace)

````
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
````

````
3. **Print the children's words.** `mr child --network NET --letters
   LETTERS`, LETTERS as at step 2, the root's words typed at its prompt,
   then the same passphrase. Check that the
````

#### Edit C8: `crates/mr-codec/src/root_procedures.in` (replace)

````
7. **Check the plate.** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
````

````
7. **Check the plate.** `mr child --check --network NET --letters LETTERS
   MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS
   the `--letters` of the root's T8 line there, the plate's ms1 string
````

#### Edit C9: `crates/mr-codec/src/root_procedures.in` (replace)

````
   and run the root check (`mr child --check`) on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
````

````
   and run the root check (`mr child --check`) on each just after engraving it, with that root's LETTERS (its own T8 line); it
   must exit 0, and it prints "this root makes letters …", which must be the letters the
````

#### Edit C10: `crates/mr-codec/src/root_procedures.in` (replace)

````
      `mr child --network NET`, load its words, export again, and run
      `create` again.
````

````
      `mr child --network NET --letters LETTERS` (LETTERS as in "The first
      sitting" step 3), load its words, export again, and run `create`
      again.
````

#### Edit C11: `crates/mr-codec/src/root_procedures.in` (replace)

````
   no heir's words are printed (the chain still walks the whole mask). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
````

````
   no heir's words are printed (`mr child` prints the words of `--letters` alone). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To tell the plates apart, run `mr child --check
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
   `--letters` your notes' rehearsal line gives for the root you want:
   that root's plate exits 0 and prints "this root makes letters …" and
   no words; another root's plate exits 2. A plate whose letters are not the ones your
````

#### Edit C12: `crates/mr-codec/src/root_procedures.in` (replace)

````
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used."####),
````

````
give `create` on each the flags of the line "later cards …" in the kit
notes of this set's newest card, as printed (`--root-letters …` and
`--grown none`). Root-made seeds are then ordinary seeds, given by their
words (steps 1 to 2) or by their keys; wipe as step 5 once the words are
used."####),
````

#### Edit C13: `crates/mr-codec/src/root_procedures.in` (replace)

````
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
````

````
   --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your
   kit notes' rehearsal line gives for root N, typing root N's plate (its
   ms1 string) at its prompt and its passphrase from memory (none if it
   has none).
````

### Step 5: GREEN P, the per-root `--root-letters` and `--grown none` (letter P)

#### Items

Build impact **(6)** and **(9)**: `chain_text::parse_root_letters` returns `(Option<usize>, BTreeSet<u8>)` with its two reasons; `chain_text::root_letters` runs refusals 1 to 4; `GrownValue`, `parse_grown`, `GROWN_TWICE`, `GROWN_VALUE`, `GROWN_HELP`; `create --root-letters` and `--grown` and `mr lost-or-stolen`'s, repeatable (`[N:]L,…`, `none`); `rootrun::step1` runs the refusals (D9) and returns `Option<RootLetters>`; `chainrun::prelude` and `ChainRun::root_letters`; AT87c, AT26b, AT28 (with its one-root clause, errata E59 item 7), the successor's rehearsal line, AT21 option (2), part 1b, AT47's root line, AT34, AT87, the gone seat's <why> and AT47's line 10 in their stage-1 texts; `lost.rs` reads the union; the API stubs and `api-stub-check.sh` (D16); `fold_j_pages.in` regenerated from §5e and §5f (D6).

#### Rows homed here

85 tests (§4.3, Home P): `fi_help_prints_the_thirteen_procedures_word_for_word`, `fj2_at21_option1_runs`, `fj2_at22_privacy_replacement_runs`, `fj2_child_at27_addendum`, `fj2_flag_root_letters_help`, `fj2_flag_root_letters_required_with_new_root`, `fj2_flag_root_letters_values`, `fj2_flag_root_with_later_card`, `fj2_proc_list_and_help`, `fj2_proc_page_adding_a_person`, `fj2_proc_page_replacing_a_seat`, `fj2_root_letters_every_kit_line`, `fj2_root_letters_no_seat`, `fj2_root_letters_printed_back`, `fj2_t21_at28_addendum`, `fj2_t21_at28_addendum_runs`, `fj2_t21_at28_privacy_only`, `fj2_t21_at28_successor_runs`, `fj2_t21_hot_seat_only_kept`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`, `fj3_addendum_alone_gone_seat`, `fj3_at47_chain_flags`, `fj3_at47_fate_triggers`, `fj3_at47_hk_text`, `fj3_at47_hn_text`, `fj3_at47_hs_text`, `fj3_at47_part1b_without_root`, `fj3_at47_r_sources`, `fj3_at47_room_successor`, `fj3_at47_root_line`, `fj3_at47_root_line_conditions`, `fj3_at47_root_line_hot_parent`, `fj3_at47_text_carry_over`, `fj3_at48_not_gone`, `fj3_destroyed_at43`, `fj3_destroyed_at43_several_cards`, `fj3_destroyed_lines_order`, `fj3_destroyed_never`, `fj3_destroyed_root_letters_clause`, `fj3_destroyed_successor_line_empty`, `fj3_flag_root_letters_values`, `fj3_flag_verb_listed`, `fj3_od_at43_compromised_older_epoch`, `fj3_od_at43_reads_e_s`, `fj3_proc_first_steps_live_card`, `fj3_proc_list_and_help`, `fj3_proc_page_first_steps`, `fj3_proc_page_journal_first`, `fj3_proc_page_kept_as_lost`, `fj3_proc_page_root_stolen`, `fj3_recipe_hot_command`, `fj3_refuse_at34`, `fj3_refuse_at87`, `fj3_refuse_at87_every_card`, `fj3_refuse_step7_order`, `m12_fold_usage_error_closed_list`, `w14s1_at21_per_value`, `w14s1_at28_per_root`, `w14s1_at47_line10_root_letters`, `w14s1_at47_root_line_last_value`, `w14s1_flag_grown_none_create`, `w14s1_flag_grown_none_lost`, `w14s1_flag_root_letters_help`, `w14s1_flag_root_letters_values`, `w14s1_grown_twice_after_root_letters_needed`, `w14s1_grown_twice_refused`, `w14s1_grown_value_refused`, `w14s1_lost_root_letters_refusal_order`, `w14s1_lost_root_letters_values`, `w14s1_page_adding_a_person_step_3`, `w14s1_page_replacing_a_seat_flags`, `w14s1_part1b_per_value`, `w14s1_part1b_value_order`, `w14s1_root_letters_bare_and_per_root_refused`, `w14s1_root_letters_letter_in_two_roots_refused`, `w14s1_root_letters_n_fifteen_taken`, `w14s1_root_letters_none_refused`, `w14s1_root_letters_refusal_order`, `w14s1_root_letters_root_twice_refused`, `w14s1_root_letters_skipped_root_refused`, `w14s1_root_letters_union`, `w14s1_root_letters_value_refused`, `w14s1_successor_rehearsal_line_per_root`.

#### The run

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step P
python3 -I scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.log 2>&1; echo "pages exit $?"
sha256sum crates/mr-codec/src/fold_j_pages.in
cargo build --locked --all-targets > target/gate/P-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/P-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/P-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/P-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/P-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/P.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/P.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/w14-tools/stage1steps.py P target/gate/P.log
```

Expected: `plan-edits: applied 72 edit(s) of step P to 14 file(s)`; `pages exit 0`; the SHA-256 `9c5b2bd57de87231be35d2fd60a71c5e32f0f89e3afb4d416dc719567a0e0f9f  crates/mr-codec/src/fold_j_pages.in`; `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit 100`; `4301 tests run: 4278 passed, 23 failed, 34 skipped`; the two TRACE lines `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` and `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed` (unchanged since step 1); then `rows homed at or before P that fail: none`, `other failing tests: none`, `later rows failing: 23`, `rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/P-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/P-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
GREEN P: W-14 stage 1, the per-root `--root-letters` and `--grown none`

Plan design/PLAN_build_w14-stage1.md, step 5: edits P1-P72.

<the Summary line of target/gate/P.log>
<the checker's last line>
```

#### The edits of step 5 (letter P)

#### Edit P1: `crates/mr-cli/src/create.rs` (replace)

````
    // Spec §5e *Root-made seats: `--root-letters`*: letters B … P, each once
    // (the parser's refusal for any other value); only on a later card (the
    // parser's missing-requirement text, deferred minor r1 M5).
    #[arg(long, value_name = "L,…", requires = "later_card", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::chain_text::ROOT_LETTERS_HELP)]
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
    // Spec §5e *Root-made seats: `--root-letters`* (W-14 stage 1):
    // repeatable, one value per flag, the bare list or `<n>:<letters>` (the
    // parser's two reasons for any other value); only on a later card (the
    // parser's missing-requirement text, deferred minor r1 M5).
    #[arg(long, value_name = "[N:]L,…", requires = "later_card", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::chain_text::ROOT_LETTERS_HELP)]
    pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
    // Spec §5e *`--grown none`* (W-14 stage 1): `none` only (the parser's
    // reason for any other value); only on a later card, as `--root-letters`.
    #[arg(long, value_name = "none", requires = "later_card", value_parser = mr_codec::chain_text::parse_grown, help = mr_codec::chain_text::GROWN_HELP)]
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P2: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters,
````

````
            root_letters,
            grown,
````

#### Edit P3: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters: take(root_letters)
                .map(|l| vec![(None, l)])
                .unwrap_or_default(),
            grown: Vec::new(),
````

````
            root_letters: take(root_letters),
            grown: take(grown),
````

#### Edit P4: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    /// The letters this set's roots made, as every line "root … made
    /// letters …" in the kit notes of this set's cards gives them (letters
    /// B to P, comma-separated); needed when `root` is named.
    #[arg(long, value_name = "L,…", value_parser = mr_codec::chain_text::parse_root_letters)]
    pub root_letters: Option<BTreeSet<u8>>,
````

````
    /// `--root-letters` (spec §5f *`--root-letters <value>`*; W-14 stage
    /// 1): repeatable, one value per flag, as `create` takes them; its help
    /// line is `help`'s text.
    #[arg(long, value_name = "[N:]L,…", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::lost_text::ROOT_LETTERS_HELP)]
    pub root_letters: Vec<(Option<usize>, BTreeSet<u8>)>,
    /// `--grown` (spec §5f *`--grown none`*; W-14 stage 1): taken, and it
    /// changes nothing; its help line is `help`'s text.
    #[arg(long, value_name = "none", value_parser = mr_codec::chain_text::parse_grown, help = mr_codec::chain_text::GROWN_HELP)]
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P5: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    /// `--root-letters` (letters 1 … 15).
    pub(crate) root_letters: Option<BTreeSet<u8>>,
````

````
    /// `--root-letters`' values, read together (W-14 stage 1; `None` when
    /// not given): every rule of the triage reads their union, part 1b one
    /// value per value.
    pub(crate) root_letters: Option<mr_codec::chain_text::RootLetters>,
````

#### Edit P6: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    root_letters: Option<&BTreeSet<u8>>,
````

````
    root_letters: Option<&mr_codec::chain_text::RootLetters>,
````

#### Edit P7: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if let Some(rl) = root_letters {
````

````
    if let Some(rl) = root_letters.map(mr_codec::chain_text::RootLetters::union) {
````

#### Edit P8: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
pub fn run(a: &LostOrStolenArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
````

````
pub fn run(a: &LostOrStolenArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Between the parser and step 2 (W-14 stage 1, spec §11.1 Build impact
    // (6)): refusals 1 to 4 of the `--root-letters` values read together,
    // then the repeated `--grown` refusal, each usage (§5f step 1; §5e).
    let root_letters = mr_codec::chain_text::root_letters(&a.root_letters).map_err(usage)?;
    if a.grown.len() > 1 {
        return Err(usage(mr_codec::chain_text::GROWN_TWICE));
    }
````

#### Edit P9: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if root_named && a.root_letters.is_none() {
````

````
    if root_named && root_letters.is_none() {
````

#### Edit P10: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
    if let Some(text) = step7(&cards, &chain, &v, &held, a.root_letters.as_ref()) {
````

````
    if let Some(text) = step7(&cards, &chain, &v, &held, root_letters.as_ref()) {
````

#### Edit P11: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
        root_letters: a.root_letters.as_ref(),
````

````
        root_letters: root_letters.as_ref(),
````

#### Edit P12: `crates/mr-cli/src/lost_or_stolen.rs` (replace)

````
        root_letters: a.root_letters.clone(),
````

````
        root_letters,
````

#### Edit P13: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
    // first copy), in the order given; part 1b the run's `--root-letters`.
````

````
    // first copy), in the order given; part 1b the run's `--root-letters`
    // values, one per value (W-14 stage 1).
````

#### Edit P14: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
        root_letters: run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect()),
````

````
        root_letters: run.root_letters.clone(),
````

#### Edit P15: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````
        let rl: Vec<u8> = run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect())
            .unwrap_or_default();
        let hot_parent = p_seat.filter(|p| list.contains(p)).and(p_new);
        out.push(chain_text::at47_root_line(
            &list, &letters, &map, &rl, hot_parent,
````

````
        let hot_parent = p_seat.filter(|p| list.contains(p)).and(p_new);
        out.push(chain_text::at47_root_line(
            &list, &letters, &map, hot_parent,
````

#### Edit P16: `crates/mr-cli/src/upgrade.rs` (replace)

````
            root_letters: None,
````

````
            root_letters: Vec::new(),
            grown: Vec::new(),
````

#### Edit P17: `crates/mr-codec/src/app/create.rs` (replace)

````
    rootrun::step1(a, network, r)?;
    let chain = chainrun::prelude(a, network, r)?;
````

````
    let root_letters = rootrun::step1(a, network, r)?;
    let chain = chainrun::prelude(a, network, r, root_letters)?;
````

#### Edit P18: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    pub root_made: RootMade,
````

````
    pub root_made: RootMade,
    /// The run's `--root-letters` values, as `rootrun::step1` read them
    /// together (W-14 stage 1; `None` without `--root-letters`): what
    /// AT28, the successor's root rehearsal line, G31 and the later-card
    /// line read per root ([`RootMade::letters`] is their union).
    pub root_letters: Option<chain_text::RootLetters>,
````

#### Edit P19: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    /// `--root-letters`, each letter once (1 … 15, B … P); `None` when the
    /// run was not given it.
````

````
    /// `--root-letters`, the union of its values, each letter once (1 … 15,
    /// B … P); `None` when the run was not given it.
````

#### Edit P20: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
/// when the run gives neither `--addendum-to` nor `--supersedes`.
````

````
/// when the run gives neither `--addendum-to` nor `--supersedes`.
/// `root_letters` the run's `--root-letters` values (`rootrun::step1`).
````

#### Edit P21: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    r: &mut Report,
) -> Result<Option<ChainRun>, Failure> {
````

````
    r: &mut Report,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
````

#### Edit P22: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    let union: Option<BTreeSet<u8>> = (!a.root_letters.is_empty()).then(|| {
        a.root_letters
            .iter()
            .flat_map(|(_, l)| l.iter().copied())
            .collect()
    });
    let root_made = root_made(union.as_ref(), &all, &chain)?;
    if let (Some(ls), true) = (
        &root_made.letters,
        flag == "--supersedes" && !a.root.is_empty(),
    ) {
        r.line(chain_text::at26b(
            &chain_text::RootLetters::One(ls.clone()),
````

````
    let union = root_letters.as_ref().map(chain_text::RootLetters::union);
    let root_made = root_made(union.as_ref(), &all, &chain)?;
    if let (Some(values), true) = (&root_letters, flag == "--supersedes" && !a.root.is_empty()) {
        r.line(chain_text::at26b(
            values,
````

#### Edit P23: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        return successor(a, network, r, cards, all, chain, given, root_made);
    }
    addendum(a, network, r, cards, all, chain, given, root_made)
````

````
        return successor(
            a,
            network,
            r,
            cards,
            all,
            chain,
            given,
            root_made,
            root_letters,
        );
    }
    addendum(
        a,
        network,
        r,
        cards,
        all,
        chain,
        given,
        root_made,
        root_letters,
    )
````

#### Edit P24: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    given: Vec<Given>,
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

````
    given: Vec<Given>,
    root_made: RootMade,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

#### Edit P25: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            return Err(Failure::fail(s7.at21(&root_made, no_room)));
        }
        if let Some(first) = no_room {
            return Err(Failure::fail(s7.at18(first, &root_made)));
````

````
            return Err(Failure::fail(s7.at21(
                &root_made,
                root_letters.as_ref(),
                no_room,
            )));
        }
        if let Some(first) = no_room {
            return Err(Failure::fail(s7.at18(
                first,
                &root_made,
                root_letters.as_ref(),
            )));
````

#### Edit P26: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        hot: None,
        root_made,
    }))
````

````
        hot: None,
        root_made,
        root_letters,
    }))
````

#### Edit P27: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
````

````
    root_made: RootMade,
    root_letters: Option<chain_text::RootLetters>,
) -> Result<Option<ChainRun>, Failure> {
````

#### Edit P28: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
        root_made,
    }))
````

````
        root_made,
        root_letters,
    }))
````

#### Edit P29: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    /// The command head with part 1b: the run's `--root-letters`, when
    /// given (spec §5e *The new-root form*, part 1b).
    fn head(&self, root_made: &RootMade) -> chain_text::ChainCmdHead {
        let mut head = self.head.clone();
        head.root_letters = root_made
            .letters
            .as_ref()
            .map(|l| l.iter().copied().collect());
````

````
    /// The command head with part 1b: the run's `--root-letters` values,
    /// when given (spec §5e *The new-root form*, part 1b; W-14 stage 1).
    fn head(&self, root_letters: Option<&chain_text::RootLetters>) -> chain_text::ChainCmdHead {
        let mut head = self.head.clone();
        head.root_letters = root_letters.cloned();
````

#### Edit P30: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    fn at21(&self, root_made: &RootMade, no_room: Option<chain_text::At18First>) -> String {
````

````
    fn at21(
        &self,
        root_made: &RootMade,
        root_letters: Option<&chain_text::RootLetters>,
        no_room: Option<chain_text::At18First>,
    ) -> String {
````

#### Edit P31: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
                return self.at18(first, root_made);
````

````
                return self.at18(first, root_made, root_letters);
````

#### Edit P32: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            head: self.head(root_made),
            free: self.fresh.clone(),
````

````
            head: self.head(root_letters),
            free: self.fresh.clone(),
````

#### Edit P33: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    fn at18(&self, first: chain_text::At18First, root_made: &RootMade) -> String {
````

````
    fn at18(
        &self,
        first: chain_text::At18First,
        root_made: &RootMade,
        root_letters: Option<&chain_text::RootLetters>,
    ) -> String {
````

#### Edit P34: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            head: self.head(root_made),
````

````
            head: self.head(root_letters),
````

#### Edit P35: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
/// AT28's `<kept root letters>` (spec §5e *The move check T21 on a later
/// card*), or empty when AT28 does not print: the run was given
/// `--root-letters` and the new card `card` keeps a root-made seat other
/// than `@<h>` (on an addendum every root-made seat on the card; on a
/// successor each that AT22's `<kept seats>` counts, [`kept_root_seats`]).
/// The letters are every letter of `--root-letters` that a seat of `card`
/// has ([`kept_root_letters`]), ascending. `@<h>` is the hot seat of the
/// `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(a: &CreateRequest, run: &ChainRun, card: &Card) -> Vec<u8> {
    let Some(letters) = run.root_made.letters.as_ref() else {
````

````
/// AT28's named roots and \<root n's letters\> (spec §5e *The move check
/// T21 on a later card*; W-14 stage 1: one command per root plate), or
/// empty when AT28 does not print: the run was given `--root-letters` and
/// the new card `card` keeps a root-made seat other than `@<h>` (on an
/// addendum every root-made seat on the card; on a successor each that
/// AT22's `<kept seats>` counts, [`kept_root_seats`]). Each root of the
/// run's values ([`chain_text::RootLetters::roots`], the bare list root 1),
/// ascending, with every letter of its value that a seat of `card` has
/// ([`kept_root_letters`]), ascending; a root with none is left out.
/// `@<h>` is the hot seat of the `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(
    a: &CreateRequest,
    run: &ChainRun,
    card: &Card,
) -> Vec<chain_text::RootCardLetters> {
    let Some(values) = run.root_letters.as_ref() else {
````

#### Edit P36: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    kept_root_letters(letters, &card.seat_letters)
        .into_iter()
        .collect()
}

/// The successor's root rehearsal line's `<kept root letters>` (spec §5e
/// *The successor's root rehearsal line*): [`t21_letters`] on a
/// `--supersedes` run without `--root -` (`root_mode` false); empty on an
/// addendum, on a new-root successor (which prints today's first-card line
/// for its new root instead) and when AT28 does not print.
````

````
    values
        .roots()
        .into_iter()
        .map(|(n, letters)| {
            let on_card: Vec<u8> = kept_root_letters(&letters, &card.seat_letters)
                .into_iter()
                .collect();
            (n, on_card)
        })
        .filter(|(_, l)| !l.is_empty())
        .collect()
}

/// The successor's root rehearsal line's roots (spec §5e *The successor's
/// root rehearsal line*; W-14 stage 1): [`t21_letters`] on a `--supersedes`
/// run without `--root -` (`root_mode` false); empty on an addendum, on a
/// new-root successor (which prints today's first-card line for its new
/// root instead) and when AT28 does not print.
````

#### Edit P37: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
) -> Vec<u8> {
````

````
) -> Vec<chain_text::RootCardLetters> {
````

#### Edit P38: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
/// `--root` (every run); without `--addendum-to`, T16; the `--root-letters`
/// refusal (`--supersedes` and `--root` without `--root-letters`); without
/// `--addendum-to`, T2; then, in a `--root` run without `--addendum-to`, the
/// report's first line. An `--addendum-to` run given `--root` fires none of
/// T25, T16 and T2 (spec §5e *Roots on a later card*: AT21 refuses it at
/// step 7). `upgrade` has no `--root` and does not call this.
````

````
/// `--root` (every run); without `--addendum-to`, T16 and the required
/// `--root-letters` refusal (`--supersedes` and `--root` without
/// `--root-letters`); then, on every run, refusals 1 to 4 of the
/// `--root-letters` values read together ([`chain_text::root_letters`]) and
/// the repeated `--grown` refusal (W-14 stage 1, spec §11.1 Build impact
/// (6)); without `--addendum-to`, T2; then, in a `--root` run without
/// `--addendum-to`, the report's first line. An `--addendum-to` run given
/// `--root` fires none of T25, T16 and T2 (spec §5e *Roots on a later card*:
/// AT21 refuses it at step 7). Returns the run's `--root-letters` values for
/// its readers. `upgrade` has no `--root` and does not call this.
///
/// [`chain_text::root_letters`]: mr_codec::chain_text::root_letters
````

#### Edit P39: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
) -> Result<(), Failure> {
    let first = a.addendum_to.is_none() && !a.root.is_empty();
````

````
) -> Result<Option<mr_codec::chain_text::RootLetters>, Failure> {
    let first = a.addendum_to.is_none() && !a.root.is_empty();
````

#### Edit P40: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if !first {
        return Ok(());
    }
    if a.seat_map.is_none() {
````

````
    if first && a.seat_map.is_none() {
````

#### Edit P41: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if a.supersedes.is_some() && a.root_letters.is_empty() {
        return Err(Failure::usage(mr_codec::chain_text::ROOT_LETTERS_NEEDED));
````

````
    if first && a.supersedes.is_some() && a.root_letters.is_empty() {
        return Err(Failure::usage(mr_codec::chain_text::ROOT_LETTERS_NEEDED));
    }
    // Refusals 1 to 4 of the values read together, then the `--grown`
    // repeat, on every run (spec §5e *Root-made seats*, *`--grown none`*).
    let root_letters = match mr_codec::chain_text::root_letters(&a.root_letters) {
        Ok(v) => v,
        Err(text) => return Err(Failure::usage(text)),
    };
    if a.grown.len() > 1 {
        return Err(Failure::usage(mr_codec::chain_text::GROWN_TWICE));
    }
    if !first {
        return Ok(root_letters);
````

#### Edit P42: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    r.line(text::ROOT_MODE_FIRST_LINE);
    Ok(())
}
````

````
    r.line(text::ROOT_MODE_FIRST_LINE);
    Ok(root_letters)
}
````

#### Edit P43: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// "letter \<L\>" for one letter, else "any of letters \<list\>" (spec §5e
/// *The move check T21 on a later card*: "with one letter, "any of letters
/// \<L\>" reads "letter \<L\>"").
fn any_of_letters(letters: &[u8]) -> String {
    let mut v: Vec<u8> = letters.to_vec();
    v.sort_unstable();
    v.dedup();
    if v.len() == 1 {
        format!("letter {}", letter_char(v[0]))
    } else {
        format!("any of letters {}", letters_list(&v))
    }
}

````

````
````

#### Edit P44: `crates/mr-codec/src/chain_text.rs` (replace)

````
    /// Part 1b: the run's `--root-letters`, when given (any order; printed
    /// by [`letters_csv`]).
    pub root_letters: Option<Vec<u8>>,
````

````
    /// Part 1b: the run's `--root-letters` values, when given (one "
    /// --root-letters \<value\>" per value, [`RootLetters::values`]; W-14
    /// stage 1).
    pub root_letters: Option<RootLetters>,
````

#### Edit P45: `crates/mr-codec/src/chain_text.rs` (replace)

````
    /// \<list\>]", after the verb's flag.
````

````
    /// \<value\> …]", after the verb's flag.
````

#### Edit P46: `crates/mr-codec/src/chain_text.rs` (replace)

````
        if let Some(ls) = &self.root_letters {
            v.push(format!("--root-letters {}", letters_csv(ls)));
````

````
        if let Some(rl) = &self.root_letters {
            v.push(rl.flags());
````

#### Edit P47: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// <net>][ --root-letters <list>] …`", in one backtick pair.
````

````
/// <net>][ --root-letters <value> …] …`", in one backtick pair.
````

#### Edit P48: `crates/mr-codec/src/chain_text.rs` (replace)

````
            "{open}a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
````

````
            "{open}a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
````

#### Edit P49: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT87c** (spec §5e *Root-made seats*): `letter` the lowest letter of
/// `--root-letters` that no seat of the chain cards given has; `card_letters`
/// every letter a seat of those cards has.
pub fn at87c(letter: u8, card_letters: &[u8]) -> String {
    let l = letter_char(letter);
    format!(
        "`--root-letters`: letter {l} fills no seat of the cards given (their letters: {}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out",
````

````
/// **AT87c** (spec §5e *Root-made seats*; W-14 stage 1): `letter` the
/// lowest letter of `--root-letters` (the union of its values) that no seat
/// of the chain cards given has; `card_letters` every letter a seat of those
/// cards has.
pub fn at87c(letter: u8, card_letters: &[u8]) -> String {
    let l = letter_char(letter);
    format!(
        "`--root-letters`: letter {l} fills no seat of the cards given (their letters: {}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out",
````

#### Edit P50: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `values` the
/// run's `--root-letters` values (their union printed as part 1b prints
/// it), `seats` every root-made seat, ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
    let list = letters_csv(&values.union().into_iter().collect::<Vec<u8>>());
````

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"; W-14 stage 1):
/// `values` the run's `--root-letters` values (printed as part 1b prints
/// them, joined by " --root-letters "), `seats` every root-made seat,
/// ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
````

#### Edit P51: `crates/mr-codec/src/chain_text.rs` (replace)

````
        "`--root-letters {list}`: root-made seats {s}; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in {list}, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card"
    )
````

````
        "`{}`: root-made seats {s}; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card",
        values.flags()
    )
}

/// **G31**'s root clause (spec §5e *Root-made seats*, "Printed back on every
/// later card"; W-14 stage 1): every `create --addendum-to` or `create
/// --supersedes` run's line, `values` the run's `--root-letters` values
/// (`None` without them). Information: it refuses nothing.
pub fn g31_root_values(values: Option<&RootLetters>) -> String {
    match values {
        Some(v) => {
            let n = v.roots().len();
            let word = if n == 1 { "root" } else { "roots" };
            format!(
                "root values given: `{}`; this set has {n} {word}. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's",
                v.flags()
            )
        }
        None => "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's".to_owned(),
    }
````

#### Edit P52: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT28** (spec §5e *The move check T21 on a later card*): `kept` \<kept
/// root letters\> (non-empty), `new_card` the new card's strings (printed
/// bare), `chain` \<chain cards\>' cards ([`chain_cards`]), `network`
/// printed even when it is main.
pub fn at28(kept: &[u8], network: Network, new_card: &[String], chain: &[Vec<String>]) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network {network} {} {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        any_of_letters(kept),
        new_card.join(" "),
        chain_cards(chain)
    )
}

/// The successor's root rehearsal line (spec §5e): `kept` \<kept root
/// letters\> (non-empty), `network` printed even when it is main. Its
/// quoted "letter \<L\>: replaced on this card" prints as written (C-Q2).
pub fn successor_rehearsal_line(network: Network, kept: &[u8]) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {network} MR1_CARD`, typing in turn each root plate of this set that made {} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {}",
        any_of_letters(kept),
````

````
/// One root's \<root n's letters\> (spec §5e *The move check T21 on a later
/// card*; W-14 stage 1): `(n, letters)`, the letters of root `n`'s
/// `--root-letters` value that a seat of the new card has, non-empty.
pub type RootCardLetters = (usize, Vec<u8>);

/// "with root \<n\>'s plate, `mr child --check --network \<net\> --letters
/// \<root n's letters\> \<tail\>`" for each root, ascending, joined by "; "
/// (AT28's and the successor's rehearsal line's \<root commands\>).
fn root_commands(roots: &[RootCardLetters], network: Network, tail: &str) -> String {
    let mut rs: Vec<&RootCardLetters> = roots.iter().collect();
    rs.sort_by_key(|(n, _)| *n);
    rs.iter()
        .map(|(n, ls)| {
            format!(
                "with root {n}'s plate, `mr child --check --network {network} --letters {} {tail}`",
                letters_csv(ls)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// AT28's one-root clause (spec §5e *The move check T21 on a later card*;
/// W-14 stage 1, errata E59 item 7): printed right after "deposit anything: "
/// when the run's `--root-letters` gives one root (the bare list, or a lone
/// `1:` value).
pub const AT28_ONE_ROOT: &str = "this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise ";

/// **AT28** (spec §5e *The move check T21 on a later card*; W-14 stage 1:
/// one command per root plate): `roots` each named root and its letters on
/// the new card (non-empty), `new_card` the new card's strings (printed
/// bare), `chain` \<chain cards\>' cards ([`chain_cards`]), `network`
/// printed even when it is main; `one_root` the run's `--root-letters` gives
/// one root, and then [`AT28_ONE_ROOT`] follows "deposit anything: ".
pub fn at28(
    roots: &[RootCardLetters],
    one_root: bool,
    network: Network,
    new_card: &[String],
    chain: &[Vec<String>],
) -> String {
    let tail = format!("{} {}", new_card.join(" "), chain_cards(chain));
    let clause = if one_root { AT28_ONE_ROOT } else { "" };
    format!(
        "before you engrave this card or deposit anything: {clause}take out each root plate below in turn and run its command, typing that plate at its prompt: {}; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        root_commands(roots, network, &tail)
    )
}

/// The successor's root rehearsal line (spec §5e; W-14 stage 1: one command
/// per root plate): `roots` as [`at28`]'s, `network` printed even when it is
/// main.
pub fn successor_rehearsal_line(network: Network, roots: &[RootCardLetters]) -> String {
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {}",
        root_commands(roots, network, "MR1_CARD"),
````

#### Edit P53: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// `--root-letters`*), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// The usage refusal of `--supersedes` with `--root -` and no
/// `--root-letters`, exit 2 (spec §5e *Root-made seats: `--root-letters`*,
/// "Required with `--supersedes` and `--root -`").
pub const ROOT_LETTERS_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill";

/// `--root-letters`' value: letters B … P, comma-separated, either case, a
/// letter given twice counted once (spec §5e *Root-made seats:
/// `--root-letters`*); each letter 1 … 15 (B … P). Any other value is the
/// parser's refusal (usage, exit 2), its reason [`ROOT_LETTERS_VALUE`].
pub fn parse_root_letters(text: &str) -> Result<std::collections::BTreeSet<u8>, String> {
    let mut out = std::collections::BTreeSet::new();
    for item in text.split(',') {
````

````
/// `--root-letters`*; W-14 stage 1), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// The usage refusal of `--supersedes` with `--root -` and no
/// `--root-letters`, exit 2 (spec §5e *Root-made seats: `--root-letters`*,
/// "Required with `--supersedes` and `--root -`"; W-14 stage 1).
pub const ROOT_LETTERS_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill";

/// One `--root-letters` value (spec §5e *Root-made seats: `--root-letters`*;
/// W-14 stage 1): the bare list `<L>,<L>…` (`None`) or `<n>:<L>,<L>…`
/// (`Some(n)`), `n` 1 … 15 in decimal digits with no sign, no space and no
/// leading zero; the letters B … P, comma-separated, either case, each item
/// trimmed of spaces, a letter given twice counted once (1 … 15). Any other
/// value is the parser's refusal (usage, exit 2): its reason
/// [`ROOT_LETTERS_NONE`] when the letters part (the whole value, or what
/// follows its first `:`) is `none` in any case, spaces around it ignored,
/// else [`ROOT_LETTERS_VALUE`].
pub fn parse_root_letters(
    text: &str,
) -> Result<(Option<usize>, std::collections::BTreeSet<u8>), String> {
    let (n, list) = match text.split_once(':') {
        Some((n, list)) => (Some(n), list),
        None => (None, text),
    };
    if list.trim().eq_ignore_ascii_case("none") {
        return Err(ROOT_LETTERS_NONE.to_owned());
    }
    let n = match n {
        None => None,
        Some(n) => {
            let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
            match n.parse::<usize>() {
                Ok(v) if digits && !n.starts_with('0') && (1..=15).contains(&v) => Some(v),
                _ => return Err(ROOT_LETTERS_VALUE.to_owned()),
            }
        }
    };
    let mut out = std::collections::BTreeSet::new();
    for item in list.split(',') {
````

#### Edit P54: `crates/mr-codec/src/chain_text.rs` (replace)

````
    Ok(out)
}

/// The reason `mr` prints after "invalid value for '--root-letters `<L,…>`'
/// at position `<k>` (not echoed): " (a new wording, plan step F "New
/// wordings").
pub const ROOT_LETTERS_VALUE: &str = "give root letters B to P, comma-separated";
````

````
    Ok((n, out))
}

/// The reason `mr` prints after "invalid value for '--root-letters
/// `<[N:]L,…>`' at position `<p>` (not echoed): " for any value but `none`
/// (spec §5e *Root-made seats: `--root-letters`*; W-14 stage 1).
pub const ROOT_LETTERS_VALUE: &str = "give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1";

/// The parser's reason for a value whose letters part is `none` (spec §5e
/// *Root-made seats: `--root-letters`*: a root that made no seat, cut from
/// W-14, RF L233 (2)).
pub const ROOT_LETTERS_NONE: &str = "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them";

/// Refusal 1 of the `--root-letters` values read together (spec §5e
/// *Root-made seats*): a bare list given twice, or beside an `<n>:` value.
pub const ROOT_LETTERS_BARE_AND_PER_ROOT: &str = "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both";

/// Refusal 2 (spec §5e *Root-made seats*): `n` the lowest root number given
/// twice.
pub fn root_letters_root_twice(n: usize) -> String {
    format!("`--root-letters`: root {n} is given twice: give one value per root")
}

/// Refusal 3 (spec §5e *Root-made seats*): `letter` the lowest letter in the
/// values of two roots, `n` < `m` the two lowest root numbers whose values
/// hold it.
pub fn root_letters_letter_in_two(letter: u8, n: usize, m: usize) -> String {
    format!(
        "`--root-letters`: letter {} is in the lists of roots {n} and {m}: one letter is one seed",
        letter_char(letter)
    )
}

/// Refusal 4 (spec §5e *Root-made seats*): `n` the lowest root number with
/// no value, `top` the highest number given.
pub fn root_letters_root_missing(n: usize, top: usize) -> String {
    format!("`--root-letters`: root {n} has no value: give one value per root, 1 … {top}")
}
````

#### Edit P55: `crates/mr-codec/src/chain_text.rs` (replace)

````

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
````

````

/// Refusals 1 to 4 of the `--root-letters` values read together (spec §5e
/// *Root-made seats: `--root-letters`*; W-14 stage 1), in that order, the
/// first that applies as `Err` (its text without "mr: "); else `None` for
/// no value, [`RootLetters::One`] for a single bare value and
/// [`RootLetters::PerRoot`] otherwise. `values` in command-line order.
pub fn root_letters(
    values: &[(Option<usize>, std::collections::BTreeSet<u8>)],
) -> Result<Option<RootLetters>, String> {
    use std::collections::{BTreeMap, BTreeSet};
    let bare = values.iter().filter(|(n, _)| n.is_none()).count();
    if bare > 1 || (bare == 1 && values.len() > 1) {
        return Err(ROOT_LETTERS_BARE_AND_PER_ROOT.to_owned());
    }
    if let [(None, l)] = values {
        return Ok(Some(RootLetters::One(l.clone())));
    }
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut twice: BTreeSet<usize> = BTreeSet::new();
    for (n, _) in values {
        let n = n.expect("no bare value beside an <n>: value");
        if !seen.insert(n) {
            twice.insert(n);
        }
    }
    if let Some(n) = twice.first() {
        return Err(root_letters_root_twice(*n));
    }
    let by_root: BTreeMap<usize, BTreeSet<u8>> = values
        .iter()
        .map(|(n, l)| (n.expect("an <n>: value"), l.clone()))
        .collect();
    for letter in 1..=15u8 {
        let holders: Vec<usize> = by_root
            .iter()
            .filter(|(_, l)| l.contains(&letter))
            .map(|(n, _)| *n)
            .collect();
        if let [n, m, ..] = holders[..] {
            return Err(root_letters_letter_in_two(letter, n, m));
        }
    }
    if let Some(&top) = by_root.keys().last() {
        if let Some(n) = (1..top).find(|n| !by_root.contains_key(n)) {
            return Err(root_letters_root_missing(n, top));
        }
    }
    Ok((!by_root.is_empty()).then_some(RootLetters::PerRoot(by_root)))
}

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
````

#### Edit P56: `crates/mr-codec/src/chain_text.rs` (replace)

````
    None,
}

````

````
    None,
}

/// `--grown`'s value parser (spec §5e *`--grown none`*): `none` in any
/// case, spaces around it ignored; any other value is the parser's refusal
/// (usage, exit 2), its reason [`GROWN_VALUE`].
pub fn parse_grown(text: &str) -> Result<GrownValue, String> {
    if text.trim().eq_ignore_ascii_case("none") {
        Ok(GrownValue::None)
    } else {
        Err(GROWN_VALUE.to_owned())
    }
}

/// The reason `mr` prints after "invalid value for '--grown \<none\>' at
/// position `<p>` (not echoed): " (spec §5e *`--grown none`*).
pub const GROWN_VALUE: &str = "give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it";

/// `--grown` given twice or more (spec §5e *`--grown none`*), usage, after
/// the `--root-letters` refusals.
pub const GROWN_TWICE: &str = "`--grown none` names no seed: give it alone";

/// `--grown`'s help, `create --help` and `mr lost-or-stolen --help`, both
/// forms (spec §5e *`--grown none`*), its `\"` read as `"`.
pub const GROWN_HELP: &str = "The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`";

````

#### Edit P57: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// r8 N-2): `seats` \<list\> (ascending), `letters` the letters the step
/// gave them (in seat order), `map` §5e's part 3 \<map\> (`None` for
/// `hot`), `root_letters` part 1b's \<rl\> (any order), `hot_parent`
/// `Some(<P'>)` when `@<p>` is in \<list\>.
````

````
/// r8 N-2; W-14 stage 1: its flags go after the command's last
/// `--root-letters` value): `seats` \<list\> (ascending), `letters` the
/// letters the step gave them (in seat order), `map` §5e's part 3 \<map\>
/// (`None` for `hot`), `hot_parent` `Some(<P'>)` when `@<p>` is in
/// \<list\>.
````

#### Edit P58: `crates/mr-codec/src/chain_text.rs` (replace)

````
    root_letters: &[u8],
````

````
````

#### Edit P59: `crates/mr-codec/src/chain_text.rs` (replace)

````
        "Or, to give seats {list} a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {}, and run the same command with `--root - --root-first-card --seat-map {}` added after `--root-letters {}` (and after `--room 16` when the command has it), KEY and WORD1 of seats {list} then from the new root's children{tail}",
        crate::seeds::and_list(&ls),
        items.join(","),
        letters_csv(root_letters)
````

````
        "Or, to give seats {list} a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {}, and run the same command with `--root - --root-first-card --seat-map {}` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats {list} then from the new root's children{tail}",
        crate::seeds::and_list(&ls),
        items.join(",")
````

#### Edit P60: `crates/mr-codec/src/kits.rs` (replace)

````
    /// The successor's root rehearsal line's `<kept root letters>` (spec
    /// §5e *The successor's root rehearsal line*; fold J slice J2): when not
    /// empty, the line is the last of the notes of each kit whose role is
    /// `creator`. `create` fills it on a `--supersedes` run without `--root
    /// -` given `--root-letters` whose card keeps a root-made seat other than
    /// `@<h>`; empty by default: no line.
    pub successor_rehearsal: Vec<u8>,
````

````
    /// The successor's root rehearsal line's roots, each with \<root n's
    /// letters\> (spec §5e *The successor's root rehearsal line*; fold J
    /// slice J2; W-14 stage 1: one command per root): when not empty, the
    /// line is the last of the notes of each kit whose role is `creator`.
    /// `create` fills it on a `--supersedes` run without `--root -` given
    /// `--root-letters` whose card keeps a root-made seat other than `@<h>`;
    /// empty by default: no line.
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
````

#### Edit P61: `crates/mr-codec/src/lost.rs` (replace)

````
    /// `--root-letters` (letters 1 … 15), `None` when not given.
    pub root_letters: Option<&'a BTreeSet<u8>>,
````

````
    /// `--root-letters`' values, read together (W-14 stage 1; `None` when
    /// not given): every rule here reads their union.
    pub root_letters: Option<&'a crate::chain_text::RootLetters>,
````

#### Edit P62: `crates/mr-codec/src/lost.rs` (replace)

````
    let in_rl = |l: u8| input.root_letters.is_some_and(|r| r.contains(&l));
````

````
    let union: Option<BTreeSet<u8>> = input.root_letters.map(|r| r.union());
    let in_rl = |l: u8| union.as_ref().is_some_and(|r| r.contains(&l));
````

#### Edit P63: `crates/mr-codec/src/lost_text.rs` (replace)

````
/// §5f step 5, AT34: `root` named without `--root-letters`.
pub const AT34: &str = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";
````

````
/// §5f step 5, AT34: `root` named without `--root-letters` (W-14 stage 1).
pub const AT34: &str = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";

/// `mr lost-or-stolen --root-letters`' help, both forms (spec §5f
/// *`--root-letters <value>`*; W-14 stage 1), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters this set's roots made: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named";
````

#### Edit P64: `crates/mr-codec/src/lost_text.rs` (replace)

````
        "`--root-letters`: letter {letter} fills no seat of the cards given (their letters: {letters}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if {letter} is in them, give every card of this set with `--card`, retired cards included"
````

````
        "`--root-letters`: letter {letter} fills no seat of the cards given (their letters: {letters}); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if {letter} is in them, give every card of this set with `--card`, retired cards included"
````

#### Edit P65: `crates/mr-codec/src/lost_text.rs` (replace)

````
        "; if a root made {letter}, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards"
````

````
        "; if a root made {letter}, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed"
````

#### Edit P66: `crates/mr-codec/src/lost_text.rs` (replace)

````
pub const AT47_ROOT_LETTERS_HINT: &str = "if a root made any seed of this set, add `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved";
````

````
pub const AT47_ROOT_LETTERS_HINT: &str = "if a root made any seed of this set, add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved";
````

#### Edit P67: `scripts/api-stub-check.sh` (replace)

````
# B1-1's crate-root line, and the stub's module.
printf '\nextern crate self as mr_codec;\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
````

````
# The stub's module (B1-1's crate-root line `extern crate self as
# mr_codec;` is in lib.rs since 32ecf6bd; FOLLOWUPS
# `api-stub-check-extern-crate-dup`).
printf '\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
````

#### Edit P68: `scripts/api-stub/cli_stub.rs` (replace)

````
        let crate::create::CreateArgs { template, template_preset, shapes, room, addendum_to, supersedes, replace, card, no_other_addenda, no_other_retired_cards, shape_flag_order, root, root_label_set_id, root_first_card, root_letters, epochs, delta_blocks, delta_seconds, height, time, keys, round, sibling, sibling_keys, no_other_cards_on_these_paths, min_lead, accept_deadline, small_delta, accept_stub_mismatch, accept_tip, slots, preset, anchor_height, anchor_time, seat_map, word1, accept_typed_letter, same_seed, lockup_slot, lockup_no_window, reorder_slot, far_slot, open_slot, accept_set_end, accept_anchor, own_wallet, check_all_epochs, role, heir_card, seeds, passphrase, accept_12_word, no_fingerprints, horizon, min_deposit, bundle_card, bundle_account, hot_child, hot, hot_on, hot_record, hot_key, hot_parent_passphrase, hot_parent_fp, retire_child, first_hot_child, compromised, hot_cold_seed, heir_holds_hot_path, card_order, key_owner } = self;
````

````
        let crate::create::CreateArgs { template, template_preset, shapes, room, addendum_to, supersedes, replace, card, no_other_addenda, no_other_retired_cards, shape_flag_order, root, root_label_set_id, root_first_card, root_letters, grown, epochs, delta_blocks, delta_seconds, height, time, keys, round, sibling, sibling_keys, no_other_cards_on_these_paths, min_lead, accept_deadline, small_delta, accept_stub_mismatch, accept_tip, slots, preset, anchor_height, anchor_time, seat_map, word1, accept_typed_letter, same_seed, lockup_slot, lockup_no_window, reorder_slot, far_slot, open_slot, accept_set_end, accept_anchor, own_wallet, check_all_epochs, role, heir_card, seeds, passphrase, accept_12_word, no_fingerprints, horizon, min_deposit, bundle_card, bundle_account, hot_child, hot, hot_on, hot_record, hot_key, hot_parent_passphrase, hot_parent_fp, retire_child, first_hot_child, compromised, hot_cold_seed, heir_holds_hot_path, card_order, key_owner } = self;
````

#### Edit P69: `scripts/api-stub/cli_stub.rs` (replace)

````
            root_letters: take(root_letters),
````

````
            root_letters: take(root_letters),
            grown: take(grown),
````

#### Edit P70: `scripts/api-stub/lib_stub.rs` (replace)

````
            /// The letters of the root-made seats on a later card (`--root-letters`): letters B … P, each once.
            pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
            /// The values of `--root-letters` on a later card, as parsed, one entry
            /// per value in command-line order: `None` for the bare list, `Some(n)`
            /// for `<n>:`, with its letters B … P (1 … 15), each once; empty when
            /// not given (spec §5e *Root-made seats: `--root-letters`*; W-14 stage
            /// 1).
            pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
            /// The values of `--grown` on a later card, one entry per value; empty
            /// when not given (spec §5e *`--grown none`*; W-14 stage 1).
            pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit P71: `scripts/api-stub/lib_stub.rs` (replace)

````
                    root_letters: Default::default(),
````

````
                    root_letters: Default::default(),
                    grown: Default::default(),
````

#### Edit P72: `crates/mr-codec/src/app/create.rs` (replace)

````
            r.line(mr_codec::chain_text::at28(
                &kept_root, network, &strings, &given,
            ));
````

````
            let one_root = ch
                .root_letters
                .as_ref()
                .is_some_and(|v| v.roots().len() == 1);
            r.line(mr_codec::chain_text::at28(
                &kept_root, one_root, network, &strings, &given,
            ));
````

### Step 6: GREEN L, the later-card line on every card of a set with a root, and G31 (letter L)

#### Items

Build impact **(7)** and **(8)**: `error::later_card_line` takes the roots and their lists and prints §5e's text (`this set has <N> <root|roots>: … `<root values> --grown none`, …`); `kits.rs` prints it in a `--root` run as before and, through `KitCard::later_card_roots`, in a later-card run without `--root -` given `--root-letters`, right after the block table; `chain_text::g31_root_values` printed by `chainrun::prelude` on every later-card run, right after AT26b.

#### Rows homed here

23 tests (§4.3, Home L): `fi_kits_later_card_line`, `fj1_first_card_outputs_gain_only_j1_lines`, `fj2_at21_without_root_letters`, `fj2_kit_later_card_line_and_at31`, `fj2_root_outputs_gain_only_j2_lines`, `fj3_at66_completed_by_refusals`, `fj3_destroyed_root_letters_rerun`, `fj3_kit_outputs_gain_only_j3_lines`, `w14s1_at26b_values`, `w14s1_at28_root_off_card_not_named`, `w14s1_at34_text`, `w14s1_at87_text`, `w14s1_at87c_text`, `w14s1_g31_printed_back`, `w14s1_gone_seat_why_root_letters`, `w14s1_later_card_line_later_card`, `w14s1_later_card_line_root_run`, `w14s1_page_first_steps_root_letters`, `w14s1_page_journal_setup_flags`, `w14s1_page_kept_as_lost_root_letters`, `w14s1_page_root_plate_stolen_step_1`, `w14s1_proc_restoring_later_cards`, `w14s1_root_letters_needed_text`.

#### The run

```sh
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step L
cargo build --locked --all-targets > target/gate/L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/L.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/w14-tools/stage1steps.py L target/gate/L.log
```

Expected: `plan-edits: applied 7 edit(s) of step L to 4 file(s)`; `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit 0`; `4301 tests run: 4301 passed, 34 skipped`; the two TRACE lines `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed` and `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed` (unchanged since step 1); then `rows homed at or before L that fail: none`, `other failing tests: none`, `later rows failing: 0`, `rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/L-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/L-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
GREEN L: W-14 stage 1, the later-card line on every card of a set with a root, and G31

Plan design/PLAN_build_w14-stage1.md, step 6: edits L1-L7.

<the Summary line of target/gate/L.log>
<the checker's last line>
```

#### The edits of step 6 (letter L)

#### Edit L1: `crates/mr-codec/src/app/create.rs` (replace)

````
        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);
````

````
        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);
        // Spec §5e *The later-card line on every card* (W-14 stage 1): a
        // later card given `--root-letters` without `--root -`.
        if !root_mode {
            if let Some(v) = ch.root_letters.as_ref() {
                kc.later_card_roots = v
                    .roots()
                    .into_iter()
                    .map(|(n, l)| (n, l.into_iter().collect()))
                    .collect();
            }
        }
````

#### Edit L2: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    }
    if flag == "--supersedes" {
````

````
    }
    // G31's root clause (spec §5e *Root-made seats*, "Printed back on every
    // later card"; W-14 stage 1): every later-card run, after AT26b.
    r.line(chain_text::g31_root_values(root_letters.as_ref()));
    if flag == "--supersedes" {
````

#### Edit L3: `crates/mr-codec/src/error.rs` (replace)

````
/// The later-card line (spec §7 `create` *Root mode: kits*, as fold J
/// slice J2 rewords it, §5e *T12*): `letters` every mask letter of every
/// root of the run, as `chain_text::letters_csv` prints them ("B,D").
pub fn later_card_line(letters: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; give `create` `--root-letters {letters}` on every later card of this set",
        procedure_pointer(Procedure::RestoringFromTheRootPlate)
````

````
/// The later-card line (spec §5e *The later-card line on every card*; §7
/// `create` *Root mode: kits*; W-14 stage 1): `roots` each root's number
/// and its letters (in a `--root` run the roots given, each with its mask
/// letters; in a run without `--root -` the run's `--root-letters` values,
/// one root per value), non-empty. \<root values\> is, with one root,
/// "--root-letters \<list\>", and with two or more one "--root-letters
/// \<n\>:\<list\>" per root, ascending \<n\>, joined by spaces; each
/// \<list\> as `chain_text::letters_csv` prints it ("B,D").
pub fn later_card_line(roots: &[(usize, Vec<u8>)]) -> String {
    let mut rs: Vec<&(usize, Vec<u8>)> = roots.iter().collect();
    rs.sort_by_key(|(n, _)| *n);
    let values: Vec<String> = if rs.len() == 1 {
        vec![format!(
            "--root-letters {}",
            crate::chain_text::letters_csv(&rs[0].1)
        )]
    } else {
        rs.iter()
            .map(|(n, l)| format!("--root-letters {n}:{}", crate::chain_text::letters_csv(l)))
            .collect()
    };
    let word = if rs.len() == 1 { "root" } else { "roots" };
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; this set has {} {word}: give `create` on every later card of this set these flags, as printed: `{} --grown none`, and `mr lost-or-stolen` on this set the same flags",
        procedure_pointer(Procedure::RestoringFromTheRootPlate),
        rs.len(),
        values.join(" ")
````

#### Edit L4: `crates/mr-codec/src/kits.rs` (replace)

````
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
````

````
    pub successor_rehearsal: Vec<crate::chain_text::RootCardLetters>,
    /// The later-card line's roots on a later card (spec §5e *The
    /// later-card line on every card*; W-14 stage 1): in an
    /// `--addendum-to` or `--supersedes` run without `--root -` given
    /// `--root-letters`, each root of its values with its letters (the bare
    /// list, or a lone `1:` value, one root); the line then prints in each
    /// creator kit's notes right after the block table. Empty by default: no
    /// such line (a `--root` run prints its own, [`KitCard::roots`]).
    pub later_card_roots: Vec<crate::chain_text::RootCardLetters>,
````

#### Edit L5: `crates/mr-codec/src/kits.rs` (replace)

````
            successor_rehearsal: Vec::new(),
````

````
            successor_rehearsal: Vec::new(),
            later_card_roots: Vec::new(),
````

#### Edit L6: `crates/mr-codec/src/kits.rs` (replace)

````
    notes.extend(seeds::block_table());
````

````
    notes.extend(seeds::block_table());
    // Spec §5e *The later-card line on every card* (W-14 stage 1): on a
    // later card given `--root-letters` without `--root -`, right after the
    // block table, before the successor's root rehearsal line.
    if r.role == Role::Creator && !card.later_card_roots.is_empty() {
        notes.push(crate::error::later_card_line(&card.later_card_roots));
    }
````

#### Edit L7: `crates/mr-codec/src/kits.rs` (replace)

````
    // The later-card line (spec §7 `create` *Root mode: kits*, fold J
    // slice J2): every mask letter of every root of the run, ascending,
    // comma-separated; then AT31 (spec §5e *T12*).
    let masks: Vec<u8> = card
        .roots
        .iter()
        .flat_map(|x| x.letters.iter().map(|(l, _)| *l))
        .collect();
    out.push(error::later_card_line(&crate::chain_text::letters_csv(
        &masks,
    )));
````

````
    // The later-card line (spec §5e *The later-card line on every card*,
    // W-14 stage 1): each root given, with its mask letters; then AT31
    // (spec §5e *T12*).
    let roots: Vec<(usize, Vec<u8>)> = card
        .roots
        .iter()
        .map(|x| (x.n, x.letters.iter().map(|(l, _)| *l).collect()))
        .collect();
    out.push(error::later_card_line(&roots));
````

### Step 7: bookkeeping and the phase-close gate (letter B)

**7.1 The commits into FOLLOWUPS and TRACE.**

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: W-14 stage 1')")
for L in W H C P L; do eval "G_$L=\$(git rev-parse --short=8 \"\$(git log -1 --format=%H --grep='^GREEN $L: W-14 stage 1')\")"; done
echo "$RED $G_W $G_H $G_C $G_P $G_L"
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step B --subst RED=$RED --subst GW=$G_W --subst GH=$G_H --subst GC=$G_C --subst GP=$G_P --subst GL=$G_L
sed -i "s/<W14S1-RED>/$RED/; s/<W14S1-GREEN>/$G_L/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, last GREEN \`$G_L\`" design/TRACE_mr_v0_1.md
grep -c '<G[WHCPL]>\|<RED>\|<W14S1-' design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
```

Expected: six 8-digit hashes on one line (a missing commit prints an empty
field: stop and ask); `plan-edits: applied 7 edit(s) of step B to 1
file(s)` (FOLLOWUPS: `w14-stage1-build-impact`'s items, each closed by the
GREEN §2 names, (10) closing at landing; `w14s1-runs-owed`'s 32 items, each
closed by its row's home GREEN; `api-stub-check-extern-crate-dup` closed by
P; the four review entries' status lines); `1`; then
`design/FOLLOWUPS.md:1` (the base's one: a J2 review note, FOLLOWUPS
line 3392, quotes `<RED>`) and `design/TRACE_mr_v0_1.md:0` (no
placeholder left). Then the paragraph naming the existing test files the build
re-pins, under TRACE's W14S1 count paragraph:

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: W-14 stage 1')"); test -n "$RED" && echo "RED $RED"
git diff --name-only --diff-filter=M "$RED"^ HEAD -- crates/mr-cli/tests crates/mr-codec/tests | grep -E '\.rs$' > target/gate/repins.txt
cat target/gate/repins.txt
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text()
files = [l.strip() for l in pathlib.Path("target/gate/repins.txt").read_text().splitlines() if l.strip()]
para = "**W14S1 re-pinned test files** (Build impact (2), (4), (5), (6), (11)): the existing test files the W-14 stage 1 build changes, each for a value walk 2b moves, the horizon's high bit or a stage-1 text its tests now pin: " + "; ".join(f"`{f}`" for f in files) + "."
at = s.index("**W-14 stage 1 build**")
end = s.index("\n", at)
p.write_text(s[: end + 1] + "\n" + para + "\n" + s[end + 1 :])
print(para)
PY
```

Expected: first `RED <hash>`, the same 8-digit hash as the first field
of the block above (no such line: stop and ask); then the 27 files, one per line (measured): `crates/mr-cli/tests/all.rs`, `crates/mr-cli/tests/fi10_pointer.rs`, `crates/mr-cli/tests/fi3_root_child.rs`, `crates/mr-cli/tests/fi4_shapes.rs`, `crates/mr-cli/tests/fi6_create_root.rs`, `crates/mr-cli/tests/fi7_kits.rs`, `crates/mr-cli/tests/fi8_checklist.rs`, `crates/mr-cli/tests/fj1_guard.rs`, `crates/mr-cli/tests/fj2_common/mod.rs`, `crates/mr-cli/tests/fj2_guard.rs`, `crates/mr-cli/tests/fj2_pages.rs`, `crates/mr-cli/tests/fj2_root.rs`, `crates/mr-cli/tests/fj2_t21.rs`, `crates/mr-cli/tests/fj3_at47.rs`, `crates/mr-cli/tests/fj3_kits.rs`, `crates/mr-cli/tests/fj3_los.rs`, `crates/mr-cli/tests/fj3_pages.rs`, `crates/mr-cli/tests/fx_export_epoch_axis.rs`, `crates/mr-cli/tests/m12_fold_e45.rs`, `crates/mr-cli/tests/m13a_create_core.rs`, `crates/mr-cli/tests/root_fixtures/mod.rs`, `crates/mr-codec/tests/all.rs`, `crates/mr-codec/tests/fi1_layout.rs`, `crates/mr-codec/tests/fi2_root.rs`, `crates/mr-codec/tests/fj1_wire.rs`, `crates/mr-codec/tests/m4_header.rs`, `crates/mr-codec/tests/m9_guard.rs`, then the paragraph.

**7.2 The phase-close gate** (repo `CLAUDE.md` "Process gates", and CI's
jobs as `.github/workflows/ci.yml` and `trace.yml` run them; RULES "Build
gate = full CI"), each run once, captured:

```sh
cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --workspace --doc --all-features > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --all --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/rustdoc.log 2>&1; echo "rustdoc exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
bash ci/run-decision-test.sh > target/gate/decide-rd.log 2>&1; echo "run-decision-test exit $?"
sha256sum --check --strict ci/shared-ci.sha256 > target/gate/decide-sha.log 2>&1; echo "shared-ci exit $?"
bash ci/code-docs-check.test.sh > target/gate/decide-cdt.log 2>&1; echo "code-docs-test exit $?"
bash ci/code-docs-check.sh > target/gate/decide-cd.log 2>&1; echo "code-docs exit $?"
bash scripts/pr-merge-check.test.sh > target/gate/decide-pm.log 2>&1; echo "merge-check-test exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_runs_check.py > target/gate/runs-tests.log 2>&1; echo "runs-tests exit $?"
python3 scripts/trace-runs-check.py > target/gate/runs.log 2>&1; echo "runs exit $?"
python3 scripts/test_plan_edits.py > target/gate/plan-edits-tests.log 2>&1; echo "plan-edits-tests exit $?"
python3 scripts/fold-j1-identity.py --check > target/gate/identity.log 2>&1; echo "identity exit $?"
python3 scripts/fold-i-identity.py --check > target/gate/identity-i.log 2>&1; echo "identity-i exit $?"
python3 - > target/gate/filters.txt <<'PY'
import re
t = open("design/TRACE_mr_v0_1.md").read()
rows = re.findall(r"\| W14S1 \| (w14s1_[a-z0-9_]+) \|", t)
twelve = ["fh_1_help_prints_the_procedure_word_for_word", "fi_help_prints_the_thirteen_procedures_word_for_word", "fj2_proc_list_and_help", "fj2_proc_page_adding_a_person", "fj2_proc_page_replacing_a_seat", "fj3_proc_first_steps_live_card", "fj3_proc_list_and_help", "fj3_proc_page_first_steps", "fj3_proc_page_journal_first", "fj3_proc_page_kept_as_lost", "fj3_proc_page_root_stolen", "fj3_proc_rpi_restoring_when"]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(rows), len(set(rows)), len(twelve))
print(f(rows))
print(f(twelve))
PY
head -1 target/gate/filters.txt
cargo nextest run --locked -E "$(sed -n 2p target/gate/filters.txt)" > target/gate/rows.log 2>&1; echo "rows exit $?"
cargo nextest run --locked -E "$(sed -n 3p target/gate/filters.txt)" > target/gate/twelve.log 2>&1; echo "twelve exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -hE '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/twelve.log target/gate/regtest.log | sed -E 's/^ +Summary \[ *[0-9.]+s\] //'
grep -E '^test result' target/gate/doc.log | sed -E 's/; finished in .*//' | sort | uniq -c
bash scripts/api-stub-check.sh > target/gate/api-stub.log 2>&1; echo "api-stub exit $?"
grep -c 'could not compile `mr-codec`' target/gate/api-stub.log
grep -oE '^error\[E[0-9]+\]' target/gate/api-stub.log | sort | uniq -c
tail -1 target/gate/vendor.log; tail -1 target/gate/trace.log; tail -1 target/gate/runs.log; cat target/gate/identity.log target/gate/identity-i.log
tail -1 target/gate/trace-tests.log; tail -1 target/gate/runs-tests.log; tail -1 target/gate/plan-edits-tests.log
tail -1 target/gate/decide-rd.log; tail -1 target/gate/decide-cdt.log; tail -1 target/gate/decide-cd.log; tail -1 target/gate/decide-pm.log
grep -c '"test not found: w14s1_' scripts/trace-runs-allowlist.txt
git diff 96fcc847 -- scripts/trace-runs-allowlist.txt | grep '^+\[' | sed 's/, "runs nothing printed"\]//'
```

| Run | Expected |
|---|---|
| the exit lines | `nextest exit 0`, `doc exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `vendor exit 0`, `run-decision-test exit 0`, `shared-ci exit 0`, `code-docs-test exit 0`, `code-docs exit 0`, `merge-check-test exit 0` (CI's `decide` job, its five checks as `.github/workflows/ci.yml` runs them), `trace-tests exit 0`, `trace exit 0`, `runs-tests exit 0`, `runs exit 0`, `plan-edits-tests exit 0`, `identity exit 0`, `identity-i exit 0`; `rows exit 0`, `twelve exit 0`, `regtest exit 0` |
| the filters | `head -1` prints `74 74 12` (TRACE's W14S1 rows, distinct; the 12 of §1) |
| the Summary lines | `4301 tests run: 4301 passed, 34 skipped`; `74 tests run: 74 passed, 4261 skipped` (the W14S1 rows by exact name: 74, as TRACE holds); `12 tests run: 12 passed, 4323 skipped` (the 12 spec-reading tests by exact name: 12); `31 tests run: 31 passed, 0 skipped` (Core v31.1) |
| doc tests | `      1 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` |
| the API stub (D16) | `api-stub exit 101`; `0` (`mr-codec` with the lib stub compiles); `     46 error[E0034]` and `     15 error[E0592]` (the cli stub, the base's failure) |
| the rest | `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.`; `4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`; `764 printed-command rows (listed "printed"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not printed"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 211 by a run note, 405 by a hint, 493 by their test), 0 not listed; 0 unparsed`; `fold-j1-identity: crates/mr-codec/tests/vectors/fold_j1_identity.json matches (6 cards)`; `fold-i-identity: crates/mr-codec/tests/vectors/fold_i_identity.json matches (7 cards)`; `OK`, `OK`, `OK` (the three script test suites) |
| the `decide` job's checks | `run-decision tests: 52 passed, 0 failed`; `code-docs-check.test.sh: 41 passed, 0 failed`; `code-docs check: ok (… files scanned, … docs files)` (the counts move with each file the plan branch adds, such as a review report; measured at fold r1: 411 and 1142); `pr-merge-check tests: 23 passed, 0 failed` |
| `w14s1-runs-owed`'s closing check | `0`; then nine lines, `+["w14s1_at26b_values"`, `+["w14s1_at34_text"`, `+["w14s1_at87_text"`, `+["w14s1_at87c_text"`, `+["w14s1_g31_printed_back"`, `+["w14s1_gone_seat_why_root_letters"`, `+["w14s1_later_card_line_later_card"`, `+["w14s1_proc_restoring_later_cards"`, `+["w14s1_root_letters_needed_text"` |

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it is
gone, do not claim the step, say so in the PR, and stop and ask. The
last two lines are FOLLOWUPS `w14s1-runs-owed`'s closing check (§3.1 D12):
`0`, then the nine (P) rows, one per line. Any other count or exit: stop
and ask.

Write `target/gate/close-msg.txt` (below, its placeholders filled from the
logs, your attribution lines last) with your file-editing tool, then:

```sh
test -s target/gate/close-msg.txt && echo close-msg-written
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/close-msg.txt
```

Expected: `close-msg-written`; only `design/FOLLOWUPS.md` and
`design/TRACE_mr_v0_1.md` staged (`unexpected: 1`); the commit.
`target/gate/close-msg.txt`:

```text
W-14 stage 1: bookkeeping and the phase-close gate

Plan design/PLAN_build_w14-stage1.md, step 7: edits B1-B7 (FOLLOWUPS
closures), TRACE's W14S1 count paragraph and re-pinned files.

nextest: <its Summary line>
W14S1 rows by exact name: <rows.log's Summary> (TRACE holds 74)
the 12 spec-reading tests by exact name: <twelve.log's Summary>
regtest (Core v31.1): <regtest.log's Summary>
doc, fmt, clippy, rustdoc, vendor-freshness, TRACE checks and their
tests, plan-edits tests, identity scripts, the CI decide job's checks:
exit 0
```

#### The edits of step 7 (letter B)

#### Edit B1: `design/FOLLOWUPS.md` (replace)

````
  - **(1)** mr-codec `bip85.rs`: `grown` and `grown_probe` (walk 2b) replace `chain` and `chain_probe`; `GROWN_BASE`, `GROWN_WINDOW`; `Error::GrownWindowExhausted` (T3g) and `Error::GrownCoin` (G18); every caller and test helper one letter at a time: `owed-to-build`.
  - **(2)** the recorded root-mode runs (`fj1_base/runs.json`, `fj1_base/cards.json`, `fj2_base/runs.json`, `fj3_base/kits.json`) re-captured as §11.1 says (each at its fold J commit with probe a, then `design/w14-tools/stage1rebase.py`), and the 21 walk 2b tests of §11.1 rewritten: `owed-to-build`.
  - **(3)** mr-codec `header.rs`: the horizon's 6 bits (5, then the high bit), the floor-flag refusal removed; `HorizonTooSmall`'s "11 to 63"; `create`'s and `upgrade`'s `--horizon` range, refusal and help; the doc comments: `owed-to-build`.
  - **(4)** the header corpus: `m4_hdr_vec_horizon_52_high_bit` (renamed from `m4_hdr_vec_floor_flag_refused`), `m4_hdr_vec_horizon_10_refused`'s text, `m4_hdr_vec_horizon_42_high_bit`, `m4_hdr_vec_horizon_63`; the 7 horizon tests of §11.1: `owed-to-build`.
  - **(5)** `t8_line`, `root_rehearsal_line` and `has_no_key_root_tail` print `--letters`; `root_procedures.in`'s four sections copied in place from §5c (not regenerated by the script): `owed-to-build`.
  - **(6)** the per-root `--root-letters` on `create` and `mr lost-or-stolen` (`RootLetters`, the parser's two reasons, the four refusals, the union, AT28 (with its one-root clause, errata E59 item 7) and the successor's rehearsal line per root, part 1b per value, the reworded texts and `fold_j_pages.in`): `owed-to-build`.
  - **(7)** the later-card line on every card of a set with a root, per root, with `--grown none`: `owed-to-build`.
  - **(8)** G31's root clause on every later-card run: `owed-to-build`.
  - **(9)** `--grown none` on `create` (a later card) and `mr lost-or-stolen`; `CreateRequest::grown`: `owed-to-build`.
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): `owed-to-build`.
  - **(11)** TRACE: the 70 W-14 stage 1 rows GREEN; the 24 allowlisted rows re-quoted and their 25 entries dropped; the tests of *Rows stage 1 changes* rewritten; the two filter rows retired: `owed-to-build`.
- **Owning phase:** the W-14 stage 1 build.
- **Status:** `open` (every item `owed-to-build`).
````

````
  - **(1)** mr-codec `bip85.rs`: `grown` and `grown_probe` (walk 2b) replace `chain` and `chain_probe`; `GROWN_BASE`, `GROWN_WINDOW`; `Error::GrownWindowExhausted` (T3g) and `Error::GrownCoin` (G18); every caller and test helper one letter at a time: `closed` by `<GW>` (GREEN W).
  - **(2)** the recorded root-mode runs (`fj1_base/runs.json`, `fj1_base/cards.json`, `fj2_base/runs.json`, `fj3_base/kits.json`) re-captured as §11.1 says (each at its fold J commit with probe a, then `design/w14-tools/stage1rebase.py`), and the 21 walk 2b tests of §11.1 rewritten: `closed` by `<GL>` (GREEN L).
  - **(3)** mr-codec `header.rs`: the horizon's 6 bits (5, then the high bit), the floor-flag refusal removed; `HorizonTooSmall`'s "11 to 63"; `create`'s and `upgrade`'s `--horizon` range, refusal and help; the doc comments: `closed` by `<GH>` (GREEN H).
  - **(4)** the header corpus: `m4_hdr_vec_horizon_52_high_bit` (renamed from `m4_hdr_vec_floor_flag_refused`), `m4_hdr_vec_horizon_10_refused`'s text, `m4_hdr_vec_horizon_42_high_bit`, `m4_hdr_vec_horizon_63`; the 7 horizon tests of §11.1: `closed` by `<GH>` (GREEN H).
  - **(5)** `t8_line`, `root_rehearsal_line` and `has_no_key_root_tail` print `--letters`; `root_procedures.in`'s four sections copied in place from §5c (not regenerated by the script): `closed` by `<GP>` (GREEN P).
  - **(6)** the per-root `--root-letters` on `create` and `mr lost-or-stolen` (`RootLetters`, the parser's two reasons, the four refusals, the union, AT28 (with its one-root clause, errata E59 item 7) and the successor's rehearsal line per root, part 1b per value, the reworded texts and `fold_j_pages.in`): `closed` by `<GL>` (GREEN L).
  - **(7)** the later-card line on every card of a set with a root, per root, with `--grown none`: `closed` by `<GL>` (GREEN L).
  - **(8)** G31's root clause on every later-card run: `closed` by `<GL>` (GREEN L).
  - **(9)** `--grown none` on `create` (a later card) and `mr lost-or-stolen`; `CreateRequest::grown`: `closed` by `<GP>` (GREEN P).
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): built on the toolkit branch `build/w14-stage1-manual` (plan step 8, its draft PR); it closes when that PR merges (landing, the coordinator's), when `ci/toolkit-manual.rev` moves.
  - **(11)** TRACE: the 70 W-14 stage 1 rows GREEN; the 24 allowlisted rows re-quoted and their 25 entries dropped; the tests of *Rows stage 1 changes* rewritten; the two filter rows retired: `closed` by `<GL>` (GREEN L).
- **Owning phase:** the W-14 stage 1 build.
- **Status:** `closed` but item (10), which closes at landing (RED `<RED>`, last GREEN `<GL>`).
````

#### Edit B2: `design/FOLLOWUPS.md` (replace)

````
  - **(1)** `w14s1_t8_line_names_letters` (R; its run is in TRACE): `owed-to-build`.
  - **(2)** `w14s1_t8_letters_rule` (R; the stage 1 plan writes its run: J4's T8 command, its root's plate on stdin): `owed-to-build`.
  - **(3)** `w14s1_root_rehearsal_line_names_letters` (R; its run is in TRACE): `owed-to-build`.
  - **(4)** `w14s1_has_no_key_root_tail_letters` (R; its run is in TRACE): `owed-to-build`.
  - **(5)** `w14s1_proc_first_sitting_step_3` (R; its run is in TRACE): `owed-to-build`.
  - **(6)** `w14s1_proc_first_sitting_step_7` (R; its run is in TRACE): `owed-to-build`.
  - **(7)** `w14s1_proc_refuses_root_step_2_2` (R; its run is in TRACE): `owed-to-build`.
  - **(8)** `w14s1_proc_restoring_two_root_plates` (R; its run is in TRACE): `owed-to-build`.
  - **(9)** `w14s1_proc_restoring_own_letters_only` (R; its run is in TRACE): `owed-to-build`.
  - **(10)** `w14s1_proc_restoring_later_cards` (P; its run is in TRACE): `owed-to-build`.
  - **(11)** `w14s1_proc_rehearsing_root_step_1` (R; its run is in TRACE): `owed-to-build`.
  - **(12)** `w14s1_at87c_text` (P; the stage 1 plan writes its run: RA's command with RN's later-card values in place of `B,D,J`): `owed-to-build`.
  - **(13)** `w14s1_root_letters_needed_text` (P; the stage 1 plan writes its run: RNR's command with RN's later-card values added): `owed-to-build`.
  - **(14)** `w14s1_at26b_values` (P; the stage 1 plan writes its run: RNR's command with its value from RN's later-card line): `owed-to-build`.
  - **(15)** `w14s1_g31_printed_back` (P; the stage 1 plan writes its run: RA's and R3A's commands with the values of RN's and R3's later-card lines): `owed-to-build`.
  - **(16)** `w14s1_later_card_line_root_run` (P; its run is in TRACE): `owed-to-build`.
  - **(17)** `w14s1_later_card_line_later_card` (P; the stage 1 plan writes its run: review r1 M4's fix: RS's line on an addendum of RS with `--card <RN>`; RA's and R3A's lines on an addendum of each): `owed-to-build`.
  - **(18)** `w14s1_at28_per_root` (R; its run is in TRACE): `owed-to-build`.
  - **(19)** `w14s1_at28_root_off_card_not_named` (R; its run is in TRACE): `owed-to-build`.
  - **(20)** `w14s1_successor_rehearsal_line_per_root` (R; its run is in TRACE): `owed-to-build`.
  - **(21)** `w14s1_part1b_per_value` (R; its run is in TRACE): `owed-to-build`.
  - **(22)** `w14s1_at21_per_value` (R; its run is in TRACE): `owed-to-build`.
  - **(23)** `w14s1_at34_text` (P; the stage 1 plan writes its run: `fj3_refuse_at34`'s run with RN's later-card values added): `owed-to-build`.
  - **(24)** `w14s1_at87_text` (P; the stage 1 plan writes its run: `fj3_refuse_at87`'s run with RN's later-card values in place of its own): `owed-to-build`.
  - **(25)** `w14s1_gone_seat_why_root_letters` (P; its run is in TRACE): `owed-to-build`.
  - **(26)** `w14s1_at47_line10_root_letters` (R; its run is in TRACE): `owed-to-build`.
  - **(27)** `w14s1_at47_root_line_last_value` (R; its run is in TRACE): `owed-to-build`.
  - **(28)** `w14s1_page_adding_a_person_step_3` (R; the stage 1 plan writes its run: the page's stem `mr create --addendum-to` (spec L23055) with RA's other flags and RN's later-card flags): `owed-to-build`.
  - **(29)** `w14s1_page_replacing_a_seat_flags` (P; the stage 1 plan writes its run: RS's command with the flags of RN's later-card line): `owed-to-build`.
  - **(30)** `w14s1_page_first_steps_root_letters` (R; the stage 1 plan writes its run: the page's `mr lost-or-stolen MR1_CARD ITEM …` (spec L24180), filled for RN, with RN's later-card `--root-letters` values added): `owed-to-build`.
  - **(31)** `w14s1_page_root_plate_stolen_step_1` (R; its run is in TRACE): `owed-to-build`.
  - **(32)** `w14s1_page_kept_as_lost_root_letters` (R; the stage 1 plan writes its run: review r1 M4's fix: the paragraph's command (spec L24336) on R3, with R3's later-card values): `owed-to-build`.
- **Closing check (the GREEN):** `grep -c '"test not found: w14s1_' scripts/trace-runs-allowlist.txt` prints 0, and every line the build adds to that file (`git diff <base> -- scripts/trace-runs-allowlist.txt | grep '^+\['`) is a (P) row's `runs nothing printed` line.
- **Also (owning phase: the next PR that changes `scripts/trace-runs-check.py`):** its header's allowlist paragraph and `write_allowlist`'s head text still say the list only shrinks, without the two exceptions `CLAUDE.md` now gives; `--write-allowlist` rewrites the file and drops the owed block's comment.
- **Owning phase:** the W-14 stage 1 build.
- **Status:** `open` (every item `owed-to-build`).
````

````
  - **(1)** `w14s1_t8_line_names_letters` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(2)** `w14s1_t8_letters_rule` (R; the stage 1 plan writes its run: J4's T8 command, its root's plate on stdin): `closed` by `<GC>` (GREEN C).
  - **(3)** `w14s1_root_rehearsal_line_names_letters` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(4)** `w14s1_has_no_key_root_tail_letters` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(5)** `w14s1_proc_first_sitting_step_3` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(6)** `w14s1_proc_first_sitting_step_7` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(7)** `w14s1_proc_refuses_root_step_2_2` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(8)** `w14s1_proc_restoring_two_root_plates` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(9)** `w14s1_proc_restoring_own_letters_only` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(10)** `w14s1_proc_restoring_later_cards` (P; its run is in TRACE): `closed` by `<GL>` (GREEN L).
  - **(11)** `w14s1_proc_rehearsing_root_step_1` (R; its run is in TRACE): `closed` by `<GC>` (GREEN C).
  - **(12)** `w14s1_at87c_text` (P; the stage 1 plan writes its run: RA's command with RN's later-card values in place of `B,D,J`): `closed` by `<GL>` (GREEN L).
  - **(13)** `w14s1_root_letters_needed_text` (P; the stage 1 plan writes its run: RNR's command with RN's later-card values added): `closed` by `<GL>` (GREEN L).
  - **(14)** `w14s1_at26b_values` (P; the stage 1 plan writes its run: RNR's command with its value from RN's later-card line): `closed` by `<GL>` (GREEN L).
  - **(15)** `w14s1_g31_printed_back` (P; the stage 1 plan writes its run: RA's and R3A's commands with the values of RN's and R3's later-card lines): `closed` by `<GL>` (GREEN L).
  - **(16)** `w14s1_later_card_line_root_run` (P; its run is in TRACE): `closed` by `<GL>` (GREEN L).
  - **(17)** `w14s1_later_card_line_later_card` (P; the stage 1 plan writes its run: review r1 M4's fix: RS's line on an addendum of RS with `--card <RN>`; RA's and R3A's lines on an addendum of each): `closed` by `<GL>` (GREEN L).
  - **(18)** `w14s1_at28_per_root` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(19)** `w14s1_at28_root_off_card_not_named` (R; its run is in TRACE): `closed` by `<GL>` (GREEN L).
  - **(20)** `w14s1_successor_rehearsal_line_per_root` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(21)** `w14s1_part1b_per_value` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(22)** `w14s1_at21_per_value` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(23)** `w14s1_at34_text` (P; the stage 1 plan writes its run: `fj3_refuse_at34`'s run with RN's later-card values added): `closed` by `<GL>` (GREEN L).
  - **(24)** `w14s1_at87_text` (P; the stage 1 plan writes its run: `fj3_refuse_at87`'s run with RN's later-card values in place of its own): `closed` by `<GL>` (GREEN L).
  - **(25)** `w14s1_gone_seat_why_root_letters` (P; its run is in TRACE): `closed` by `<GL>` (GREEN L).
  - **(26)** `w14s1_at47_line10_root_letters` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(27)** `w14s1_at47_root_line_last_value` (R; its run is in TRACE): `closed` by `<GP>` (GREEN P).
  - **(28)** `w14s1_page_adding_a_person_step_3` (R; the stage 1 plan writes its run: the page's stem `mr create --addendum-to` (spec L23055) with RA's other flags and RN's later-card flags): `closed` by `<GP>` (GREEN P).
  - **(29)** `w14s1_page_replacing_a_seat_flags` (P; the stage 1 plan writes its run: RS's command with the flags of RN's later-card line): `closed` by `<GP>` (GREEN P).
  - **(30)** `w14s1_page_first_steps_root_letters` (R; the stage 1 plan writes its run: the page's `mr lost-or-stolen MR1_CARD ITEM …` (spec L24180), filled for RN, with RN's later-card `--root-letters` values added): `closed` by `<GL>` (GREEN L).
  - **(31)** `w14s1_page_root_plate_stolen_step_1` (R; its run is in TRACE): `closed` by `<GL>` (GREEN L).
  - **(32)** `w14s1_page_kept_as_lost_root_letters` (R; the stage 1 plan writes its run: review r1 M4's fix: the paragraph's command (spec L24336) on R3, with R3's later-card values): `closed` by `<GL>` (GREEN L).
- **Closing check (the GREEN):** `grep -c '"test not found: w14s1_' scripts/trace-runs-allowlist.txt` prints 0, and every line the build adds to that file (`git diff <base> -- scripts/trace-runs-allowlist.txt | grep '^+\['`) is a (P) row's `runs nothing printed` line.
- **Also (owning phase: the next PR that changes `scripts/trace-runs-check.py`):** its header's allowlist paragraph and `write_allowlist`'s head text still say the list only shrinks, without the two exceptions `CLAUDE.md` now gives; `--write-allowlist` rewrites the file and drops the owed block's comment.
- **Owning phase:** the W-14 stage 1 build.
- **Status:** `closed` (RED `<RED>`: every owed line went, the (P) rows' `runs nothing printed` line in place of nine; last GREEN `<GL>`).
````

#### Edit B3: `design/FOLLOWUPS.md` (replace)

````
- **Status:** deferred-minor.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 re-parked to the wording review (`design/WORDING_REVIEW.md` Part B, W14S1-WI1); M2 re-parked to the W-14 stage 3 spec (it changes `mr child`'s exit rule, C'-0); M4 built (rows `w14s1_later_card_line_later_card`, `w14s1_page_kept_as_lost_root_letters`, `w14s1_at47_line10_root_letters` and `w14s1_gone_seat_why_root_letters` run what they print); M5 built (plan step 8: the toolkit chapter's T3g, walk 2b and RPI texts); M6 built (plan D10, row `w14s1_hdr_cards_unchanged_at_31_or_less`); M7 built (W14S1-PLAN-OPEN Q1: AT28's one-root clause, errata E59 item 7; rows `w14s1_at28_root_off_card_not_named` and `w14s1_at28_per_root`); M8 re-parked to the wording review (W14S1-WI2); N1 and N2 re-parked to the W-14 stage 2 spec (§3 prose); N3 built (`mr child` grows every mask letter; row `w14s1_child_walk2b_indexes`); N4 built (plan D8; row `w14s1_grown_g18_coin_refused`); N5 closed, decided: `str::trim` is kept (a tab or a newline around a letter gives the same letters). The built items close with the build's step 7.
````

````
- **Status:** the built and closed items closed by the W-14 stage 1 build (last GREEN `<GL>`); each re-parked item `deferred-minor` with the owner its disposition names.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 re-parked to the wording review (`design/WORDING_REVIEW.md` Part B, W14S1-WI1); M2 re-parked to the W-14 stage 3 spec (it changes `mr child`'s exit rule, C'-0); M4 built (rows `w14s1_later_card_line_later_card`, `w14s1_page_kept_as_lost_root_letters`, `w14s1_at47_line10_root_letters` and `w14s1_gone_seat_why_root_letters` run what they print); M5 built (plan step 8: the toolkit chapter's T3g, walk 2b and RPI texts); M6 built (plan D10, row `w14s1_hdr_cards_unchanged_at_31_or_less`); M7 built (W14S1-PLAN-OPEN Q1: AT28's one-root clause, errata E59 item 7; rows `w14s1_at28_root_off_card_not_named` and `w14s1_at28_per_root`); M8 re-parked to the wording review (W14S1-WI2); N1 and N2 re-parked to the W-14 stage 2 spec (§3 prose); N3 built (`mr child` grows every mask letter; row `w14s1_child_walk2b_indexes`); N4 built (plan D8; row `w14s1_grown_g18_coin_refused`); N5 closed, decided: `str::trim` is kept (a tab or a newline around a letter gives the same letters). The built items close with the build's step 7.
````

#### Edit B4: `design/FOLLOWUPS.md` (replace)

````
- **Status:** deferred-minor.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 built (plan D14; `w14s1_common::with_root_letters`); N1 built (plan D3: step W moves `fi3_root_child.rs`'s helper to `grown`); N2 built (row `w14s1_at47_root_line_last_value` names its fill); N3 built (row `w14s1_hdr_no_floor_refusal`'s Rule says what it checks); N4 re-parked to the wording review (W14S1-WI3). The built items close with the build's step 7.
````

````
- **Status:** the built and closed items closed by the W-14 stage 1 build (last GREEN `<GL>`); each re-parked item `deferred-minor` with the owner its disposition names.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 built (plan D14; `w14s1_common::with_root_letters`); N1 built (plan D3: step W moves `fi3_root_child.rs`'s helper to `grown`); N2 built (row `w14s1_at47_root_line_last_value` names its fill); N3 built (row `w14s1_hdr_no_floor_refusal`'s Rule says what it checks); N4 re-parked to the wording review (W14S1-WI3). The built items close with the build's step 7.
````

#### Edit B5: `design/FOLLOWUPS.md` (replace)

````
- **Status:** deferred-minor.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 built (plan D4); M2 built (plan D14, row `w14s1_root_letters_union`); N1 built (step H's doc comments); N2 built (`GrownValue` derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`); N3 built (the plan's edit of §11.1 *Status*). The built items close with the build's step 7.
````

````
- **Status:** the built and closed items closed by the W-14 stage 1 build (last GREEN `<GL>`); each re-parked item `deferred-minor` with the owner its disposition names.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** M1 built (plan D4); M2 built (plan D14, row `w14s1_root_letters_union`); N1 built (step H's doc comments); N2 built (`GrownValue` derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`); N3 built (the plan's edit of §11.1 *Status*). The built items close with the build's step 7.
````

#### Edit B6: `design/FOLLOWUPS.md` (replace)

````
- **Status:** deferred-minor.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** S1 M1 built (plan D14, `w14s1_common::r3_stdin`); S1 M2 built (row `w14s1_part1b_per_value` runs R3's command); S1 M3 closed, decided: no input can fail "other than the hot seat" (the hot child's letter is fresh of every seat; a mask letter is a seat's); S1 M4 built (plan D7, `at26b(&RootLetters, &[u8])`); S1 N1 built (`contains`); S1 N2 built (the library legs build their requests); S1 N3 closed, decided: the leg is kept as TRACE writes it (the row's other legs carry its rule); S2 M1 built (plan D14, ITEM `@0`); S2 M2 built (plan D12, step 7's closing-check command); S2 M3 built (plan D15); S2 M4 built (plan D13); S2 M5 built (plan D7); S2 N1 and S2 N2 closed (as built; 36 line numbers measured by step T); S2 N3 built (plan D6); S2 N4 built (plan D12); S2 N5 built (the plan's edit of TRACE *Rows stage 1 changes*); S3 M1, S3 N1, S3 N3 and S3 N4 re-parked to the W-14 stage 2 spec (§4, §9, §5e and §7 prose); S3 N2 and S3 N5 re-parked to the wording review (W14S1-WI4, W14S1-WI5). The built items close with the build's step 7.
````

````
- **Status:** the built and closed items closed by the W-14 stage 1 build (last GREEN `<GL>`); each re-parked item `deferred-minor` with the owner its disposition names.
- **Dispositions (W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28):** S1 M1 built (plan D14, `w14s1_common::r3_stdin`); S1 M2 built (row `w14s1_part1b_per_value` runs R3's command); S1 M3 closed, decided: no input can fail "other than the hot seat" (the hot child's letter is fresh of every seat; a mask letter is a seat's); S1 M4 built (plan D7, `at26b(&RootLetters, &[u8])`); S1 N1 built (`contains`); S1 N2 built (the library legs build their requests); S1 N3 closed, decided: the leg is kept as TRACE writes it (the row's other legs carry its rule); S2 M1 built (plan D14, ITEM `@0`); S2 M2 built (plan D12, step 7's closing-check command); S2 M3 built (plan D15); S2 M4 built (plan D13); S2 M5 built (plan D7); S2 N1 and S2 N2 closed (as built; 36 line numbers measured by step T); S2 N3 built (plan D6); S2 N4 built (plan D12); S2 N5 built (the plan's edit of TRACE *Rows stage 1 changes*); S3 M1, S3 N1, S3 N3 and S3 N4 re-parked to the W-14 stage 2 spec (§4, §9, §5e and §7 prose); S3 N2 and S3 N5 re-parked to the wording review (W14S1-WI4, W14S1-WI5). The built items close with the build's step 7.
````

#### Edit B7: `design/FOLLOWUPS.md` (replace)

````
- **Status:** `owed-to-build`.
````

````
- **Status:** `closed` by `<GP>` (GREEN P: the duplicate line dropped; the script now fails only on the cli stub, `api-stub-check-cli-stub-duplicates`).
````

### Step 8: the toolkit manual (Build impact (10), letter T)

#### Items

- Build impact **(10)**: bg002h/mnemonic-toolkit's `mr` chapter
  (`docs/manual/src/40-cli-reference/45-mr.md`) in lockstep (§3.1 D15):
  every chapter line that quotes a text of §11.1 items 3 to 6 (the 36 line
  numbers `design/w14-tools/rootletters.py --list` prints at `1291015a`,
  each now the stage-1 text where its wording changed); every printed `mr
  child --check` and `mr child --network` naming `--letters` (T8, the root
  rehearsal line, AT28 and the successor's rehearsal line one command per
  root plate, the "has no key" tail); the four root procedures and the six
  stage-1 pages copied word for word as `mr procedure <name>` prints them;
  the later-card line; review r1 M5's item-1 texts (T3g, walk 2b in `mr
  child`'s section, the RPI copies); the `--horizon` rows of `create` and
  `upgrade` ("11 … 63"); `--root-letters <[N:]L,…>` on `create` and `mr
  lost-or-stolen`, and new rows `--grown <none>`, each value name and help
  exactly as `--help` prints them. `docs/manual/tests/cli-subcommands.list`
  is unchanged (no verb added). `ci/doc-flag-lint.test.sh`'s stub help gets
  `mr --help`'s new last line (a fixture; the test passes either way).
- Not quoted (Build impact (10) does not list them, and the chapter quoted
  none before): G31's two texts, refusals 1 to 4, the parsers' reasons, the
  `--grown` repeat and the `--horizon` above-63 refusal; the chapter's
  `--grown none` paragraph and `lost-or-stolen` step 1 name them.
- The edit blocks T1 to T38 below are the toolkit commit the plan's
  author made and checked (every page equal to `mr procedure`, every quote
  segment found in `mr`'s source, every printed remedy past clap's
  `requires` and `conflicts_with`), generated from it by the same tool as
  every other step's.

#### The run

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit rev-parse --short=8 origin/master
```

Expected: `1291015a` (any other hash: go on; the next block's `HEAD is
now at` line then names that hash, and its `plan-edits … --check` line
decides). Then:

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/w14-stage1-manual /scratch/code/shibboleth/mt-w14s1-manual origin/master
cd /scratch/code/shibboleth/mt-w14s1-manual
P=/scratch/code/shibboleth/mr-w14s1-build
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_w14-stage1.md --step T --root . --check | tail -1
MRB=$(cd $P && cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/mr
CLIS=/scratch/cache/w14s1-sec-t-clis/bin
$MRB --version
test -x $CLIS/mk && test -x $CLIS/md && test -x $CLIS/ms && echo pinned-clis-present
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_w14-stage1.md --step T --root .
for v in create upgrade child lost-or-stolen procedure; do diff <($MRB $v --help | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | sed 's/^ *//' | grep -v -- '--help' | sort -u) <(awk -v v="$v" 'BEGIN{h="## `mr " v "`"} index($0,h)==1{f=1;next} /^## /{f=0} f' docs/manual/src/40-cli-reference/45-mr.md | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u) | grep '^<'; done; echo flags-checked
python3 - $MRB docs/manual/src/40-cli-reference/45-mr.md <<'PYEOF'
import difflib, subprocess, sys
mr, man = sys.argv[1], open(sys.argv[2], encoding="utf-8").read().split("\n")
rows = subprocess.run([mr, "procedure"], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
checked = differ = 0
for row in rows:
    name, title = row.split(": ", 1)
    if name == "if-a-seat-s-key-is-in-doubt":
        continue  # prose in the manual, not a copy of the page
    heads = [i for i, l in enumerate(man) if l == "### " + title or (l.startswith("#### ") and l.split(". ", 1)[-1] == title)]
    if len(heads) != 1 or man[heads[0] + 1] != "" or man[heads[0] + 2] != "```text":
        print(f"pages: {name}: {len(heads)} headings with a text block"); differ += 1; continue
    a = heads[0] + 3
    block = man[a:man.index("```", a)]
    page = subprocess.run([mr, "procedure", name], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
    checked += 1
    if block != page:
        differ += 1
        print("\n".join(difflib.unified_diff(block, page, "manual " + name, "mr procedure " + name, lineterm="", n=0)))
print(f"pages: {checked} checked, {differ} differ")
PYEOF
mkdir -p $P/target/gate/manual-mr-tests
cp -R docs/manual/tests/. $P/target/gate/manual-mr-tests/
grep -E '^mr( |$)' docs/manual/tests/cli-subcommands.list > $P/target/gate/manual-mr-tests/cli-subcommands.list
bash docs/manual/tests/lint.sh SRC_DIR=$(pwd)/docs/manual/src TESTS_DIR=$P/target/gate/manual-mr-tests MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN=$MRB > $P/target/gate/manual-mr.log 2>&1; echo "manual-mr exit $?"
grep -c 'MR_BIN unset' $P/target/gate/manual-mr.log
grep -E '^\[lint\]' $P/target/gate/manual-mr.log | tail -1
DOC_GATE_TEST_TMP=$P/target/gate/doc-gate-test bash ci/doc-gate-guard.test.sh > $P/target/gate/manual-guard.log 2>&1; echo "guard-test exit $?"
cargo build --bin mnemonic > $P/target/gate/manual-mnemonic.log 2>&1; echo "mnemonic-build exit $?"
M=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/mnemonic
(cd docs/manual && make audit MNEMONIC_BIN=$M MD_BIN=$CLIS/md MS_BIN=$CLIS/ms MK_BIN=$CLIS/mk MR_BIN=$MRB FIXTURES_DIR=$(pwd)/../../crates/mnemonic-toolkit/tests/fixtures/wallet_import > $P/target/gate/manual-audit.log 2>&1; echo "audit exit $?")
grep -E '^\[lint\]|^\[verify-examples\]|anchor-check' $P/target/gate/manual-audit.log | tail -3
MNEMONIC_BIN=$M MD_BIN=$CLIS/md MS_BIN=$CLIS/ms MK_BIN=$CLIS/mk bash ci/doc-flag-lint.test.sh > $P/target/gate/manual-flaglint.log 2>&1; echo "flag-lint-test exit $?"
tail -1 $P/target/gate/manual-flaglint.log
make -C docs/manual pdf MERMAID_FILTER=skip > $P/target/gate/manual-pdf.log 2>&1; echo "pdf exit $?"
make -C docs/manual html MERMAID_FILTER=skip > $P/target/gate/manual-html.log 2>&1; echo "html exit $?"
git status --short
```

Expected: `HEAD is now at <the hash printed above> …` (measured:
`1291015a`);
`plan-edits: all 38 edit(s) of step T apply (--check: nothing written)`
(any other line: stop and ask, and commit nothing: the chapter moved); a
line `mr 0.1.0-dev (…)` (the build's head, `-dirty` when step 7's gate
built it before the close commit); `pinned-clis-present` (the pinned tag
builds of `mk-cli-v0.13.0`, `descriptor-mnemonic-md-cli-v0.20.3` with
`cli-compiler` and `ms-cli-v0.20.1`, made by the plan's author with `cargo
install --git file:///scratch/code/shibboleth/<repo> --tag <tag> <pkg>
--root /scratch/cache/w14s1-sec-t-clis`; missing: stop and ask);
`plan-edits: applied 38 edit(s) of step T to 2 file(s)`; no line
beginning `<`, then `flags-checked`; `pages: 26 checked, 0 differ`;
`manual-mr exit 0`, `0` (the lint did not skip `mr`) and `[lint] OK`
(mr's `manual-mr` job, as `.github/workflows/ci.yml` runs it);
`guard-test exit 0`; `mnemonic-build exit 0`; `audit exit 0` and its
three lines `[lint] OK`, `[verify-examples] OK (62 transcripts pass)`,
`OK anchor-check: 9 danglers in current run match baseline (no new, no
shrunk)`; `flag-lint-test exit 0` and `15 passed, 0 failed`; `pdf exit
0`; `html exit 0`; `git status --short` lists ` M
ci/doc-flag-lint.test.sh` and ` M docs/manual/src/40-cli-reference/45-mr.md`
and nothing else. Any other result: stop and ask, and commit nothing.

Then write `$P/target/gate/manual-msg.txt` (below, the attribution lines
last) with your file-editing tool and:

```sh
P=/scratch/code/shibboleth/mr-w14s1-build && cd /scratch/code/shibboleth/mt-w14s1-manual && test -s $P/target/gate/manual-msg.txt && git add docs/manual/src/40-cli-reference/45-mr.md ci/doc-flag-lint.test.sh && git status --short && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/w14-stage1-manual && echo manual-pushed
```

Expected: both files as `M `, the commit, then `manual-pushed`.
`$P/target/gate/manual-msg.txt`:

```text
manual(mr): W-14 stage 1 in lockstep (mr spec §11.1 Build impact (10))

In lockstep with bg002h/mnemonic-refugium's W-14 stage 1 build (branch
build/w14-stage1): every printed mr child --check and mr child --network
names --letters (T8, the root rehearsal line, AT28 and the successor's
rehearsal line one command per root plate, the has-no-key tail); the
four root procedures and the six stage-1 pages word for word as mr
procedure prints them; the later-card line per root with --grown none;
T3g and walk 2b; --horizon 11 … 63 on create and upgrade;
--root-letters <[N:]L,…> and --grown <none> on create and
lost-or-stolen; the flag lint's stub help line.
```

#### The edits of step 8 (letter T)

Paths are relative to the toolkit worktree (`--root .` above).

#### Edit T1: `ci/doc-flag-lint.test.sh` (replace)

````
   --check --network NET MR1_CARD` with it: it prints "this root makes
````

````
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
````

````
3. **Print the children's words.** `mr child --network NET --letters
   LETTERS`, LETTERS as at step 2, the root's words typed at its prompt,
   then the same passphrase. Check that the
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
7. **Check the plate.** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
````

````
7. **Check the plate.** `mr child --check --network NET --letters LETTERS
   MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS
   the `--letters` of the root's T8 line there, the plate's ms1 string
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   and run the root check (`mr child --check`) on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
````

````
   and run the root check (`mr child --check`) on each just after engraving it, with that root's LETTERS (its own T8 line); it
   must exit 0, and it prints "this root makes letters …", which must be the letters the
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
      `mr child --network NET`, load its words, export again, and run
      `create` again.
````

````
      `mr child --network NET --letters LETTERS` (LETTERS as in "The first
      sitting" step 3), load its words, export again, and run `create`
      again.
````

#### Edit T6: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   no heir's words are printed (the chain still walks the whole mask). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
````

````
   no heir's words are printed (`mr child` prints the words of `--letters` alone). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To tell the plates apart, run `mr child --check
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
   `--letters` your notes' rehearsal line gives for the root you want:
   that root's plate exits 0 and prints "this root makes letters …" and
   no words; another root's plate exits 2. A plate whose letters are not the ones your
````

#### Edit T7: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used.
````

````
give `create` on each the flags of the line "later cards …" in the kit
notes of this set's newest card, as printed (`--root-letters …` and
`--grown none`). Root-made seeds are then ordinary seeds, given by their
words (steps 1 to 2) or by their keys; wipe as step 5 once the words are
used.
````

#### Edit T8: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
````

````
   --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your
   kit notes' rehearsal line gives for root N, typing root N's plate (its
   ms1 string) at its prompt and its passphrase from memory (none if it
   has none).
````

#### Edit T9: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--root-letters <L,…>` | The letters your set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
````

````
| `--root-letters <[N:]L,…>` | The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
````

#### Edit T10: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
| `--min-deposit <sats>` | The minimum sensible deposit to print, in sat |
````

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
| `--min-deposit <sats>` | The minimum sensible deposit to print, in sat |
````

#### Edit T11: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
the set takes `--root-letters`, and a new root joins the set only on a successor that
````

````
the set takes the flags of the later-card line (`--root-letters …`, one value per root, and
`--grown none`), and a new root joins the set only on a successor that
````

#### Edit T12: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
````

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
````

#### Edit T13: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
derives the whole chain for the network's coin.
````

````
derives each letter's child by walk 2b for the network's coin: every letter's search starts at
the base index, so `--letters D` gives the same D as a run over every mask letter.
````

#### Edit T14: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**`--root-letters`**: the letters the set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, or the journal's setup page.
Its grammar is `create`'s (letters B … P, comma-separated, either case; any other value is
the argument parser's refusal, usage, exit 2). A cold seat is root-made when its letter on
its card is in `--root-letters`; the hot seat is root-made when its parent's letter is,
never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.
````

````
**`--root-letters`** (repeatable, one value per root): the letters the set's roots made, as the line "later cards …" in the kit notes of this set's newest card prints them (one value per root, or the bare list when the set has one root), or the journal's setup page.
Its values, the parser's refusals and the four refusals of the values read together are
`create`'s (usage, exit 2); wherever this verb reads `--root-letters` it reads the union of
the values, so naming `root` still marks every root's letters. A cold seat is root-made when its letter on
its card is in `--root-letters`; the hot seat is root-made when its parent's letter is,
never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.

**`--grown none`**: taken, and it changes nothing, so the later-card line's flags are given
whole; any other value is the argument parser's refusal, and a repeat the usage refusal
`create` prints.
````

#### Edit T15: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters` value, a `--sibling` value that is no mr1 string.
````

````
`--root-letters` or `--grown` value, a `--sibling` value that is no mr1 string. Then, before
step 2, the four refusals of the `--root-letters` values read together and the repeated
`--grown none` refusal, as `create` prints them (usage, exit 2).
````

#### Edit T16: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`root` needs `--root-letters`: copy the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made
````

````
`root` needs `--root-letters`: give the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made
````

#### Edit T17: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
````

````
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the values again (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
````

#### Edit T18: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
; if a root made <L>, its root plate still carries it: run this again adding `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards
````

````
; if a root made <L>, its root plate still carries it: run this again adding the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed
````

#### Edit T19: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
if a root made any seed of this set, add `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved
````

````
if a root made any seed of this set, add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved
````

#### Edit T20: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
off main; `--root-letters <list>` when the run was given `--root-letters`; on a room
````

````
off main; one `--root-letters <value>` per value when the run was given `--root-letters` (the
bare list, or the `<n>:` values in ascending \<n\>, each in capitals, ascending); on a room
````

#### Edit T21: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`; \<rl\> the run's
`--root-letters` list), followed, when `@<p>` is in \<list\>, by the second text:

```text
Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after `--root-letters <rl>` (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children
````

````
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`), followed, when `@<p>` is in
\<list\>, by the second text:

```text
Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children
````

#### Edit T22: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
````

````
| `--root-letters <[N:]L,…>` | The letters this set's roots made: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
````

#### Edit T23: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
person in a role and, if a root made any seed of this set,
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's
move check, which runs before the card is engraved. 4. Follow the order of an addition that `create`
````

````
person in a role and, if a root made any seed of this set, the flags
of the line "later cards …" in the kit notes of this set's newest
card, as printed (`--root-letters …` and `--grown none`): `create`
then prints each root's move check, which runs before the card is
engraved. 4. Follow the order of an addition that `create`
````

#### Edit T24: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's move check, which
runs before the card is engraved. A new root may back the new seeds
````

````
the flags of the line "later cards …" in the kit notes of this set's
newest card, as printed (`--root-letters …` and `--grown none`):
`create` then prints each root's move check, which runs before the
card is engraved. A new root may back the new seeds
````

#### Edit T25: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
always add `--root-letters` with the letters from every such line in
the kit notes of this set's cards (the first card's, and each
successor's made with `--root -`), or from the journal's setup page.
````

````
always add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the
journal's setup page.
````

#### Edit T26: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
OTHER_CARD --held SEATS --network NET --height H --time T`, LETTERS from
every line "root … made letters …" in the kit notes of this set's
cards (the first card's, and each successor's made with `--root -`),
````

````
OTHER_CARD --held SEATS --network NET --height H --time T`, `--root-letters
LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one
`--root-letters` per root),
````

#### Edit T27: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
--card OTHER_CARD --held SEATS --network NET --height H --time T`, and
act now, not when convenient: each seed the root made is now on one
````

````
--card OTHER_CARD --held SEATS --network NET --height H --time T`
(`--root-letters LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), and act now, not when convenient: each seed the root made is now on one
````

#### Edit T28: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
shows its words: yes or no"; and, for a set made with a root, once:
"root made letters LIST", copied from every line "root … made letters
…" in the kit notes of this set's cards.
````

````
shows its words: yes or no"; and, for a set made with a root:
"later-card flags FLAGS", FLAGS the flags of the line "later cards
…" in the kit notes of this set's newest card, copied as printed
(`--root-letters …` and `--grown none`); write it again after a
successor made with `--root -`.
````

#### Edit T29: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root -` is that root's first card. Every later card of a set made with `--root` takes
`--root-letters` with the letters from every line "root … made letters …" in the kit notes
of the set's cards: `create` then prints the root's move check (AT28). `--seat-map` is taken
````

````
`--root -` is that root's first card. Every later card of a set made with `--root` takes the
flags of the line "later cards …" in the kit notes of the set's newest card, as printed
(`--root-letters …`, one value per root, and `--grown none`): `create` then prints each root's
move check (AT28). `--seat-map` is taken
````

#### Edit T30: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**`--root-letters`**: without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the letters back (AT26b, stdout, before any
prompt):

```text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill
```

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
```

```text
`--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card
````

````
**`--root-letters`** (repeatable: the bare list `<L>,<L>…` for a set with one root, or one
`<n>:<L>,<L>…` per root, \<n\> the root's number in the kit notes; the rules below read the
union of the values): without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the values back (AT26b, stdout, before any
prompt; \<values\> the run's values as the successor command prints them, joined by
" --root-letters "):

```text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill
```

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the values again: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If <L> is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
```

```text
`--root-letters <values>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card
````

#### Edit T31: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
--seat-map <map>`), with `--root-letters <list>` after `--network <net>` when the run was
given `--root-letters`:
````

````
--seat-map <map>`), with one `--root-letters <value>` per value of the run after `--network <net>`
when the run was given `--root-letters`:
````

#### Edit T32: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command
````

````
(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, and it prints that successor's command
````

#### Edit T33: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`; with one letter, "any of
letters \<L\>" reads "letter \<L\>"):

```text
before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back
````

````
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root named, ascending \<n\>, joined by "; ", each ``with root <n>'s
plate, `mr child --check --network <net> --letters <root n's letters> <new card strings> <chain cards>` ``,
\<root n's letters\> the letters of root \<n\>'s `--root-letters` value (the bare list is root
1's) that a seat of the new card has, comma-separated; a root with none is not named; when
`--root-letters` gives one root, the bare list or a lone `1:` value, the one-root clause below
follows "deposit anything: "):

```text
before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: <root commands>; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back
```

The one-root clause:

```text
this run read `--root-letters` as one root, so if the line "later cards …" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise
````

#### Edit T34: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`):

```text
rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints "letter <L>: replaced on this card". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer "Rehearsing the root">. Then wipe the offline computer: <the wipe line>
````

````
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root the move check names, as there, each ending in `MR1_CARD` in place
of \<new card strings\> \<chain cards\>):

```text
rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): <root commands>; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer "Rehearsing the root">. Then wipe the offline computer: <the wipe line>
````

#### Edit T35: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**T3, the chain** (a chain that cannot find a mask letter in its window):

> root \<n\>'s chain passes index \<b + 4095\> without letter \<L\>
````

````
**T3g, the grown window** (walk 2b cannot find a mask letter's child in its window):

> root \<n\>'s grown window passes index \<b + 4095\> without letter \<L\>
````

#### Edit T36: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
> `mr` never generates a seed: on the offline computer, `mr child --network <net>`, root \<n\> typed at its prompt, prints root \<n\>'s child \<L\>'s words; load them on this seat's signer with no passphrase and export the key at \<path\>; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)
````

````
> `mr` never generates a seed: on the offline computer, `mr child --network <net> --letters <L>`, root \<n\> typed at its prompt, prints root \<n\>'s child \<L\>'s words; load them on this seat's signer with no passphrase and export the key at \<path\>; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)
````

#### Edit T37: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**The T8 line** (the first card's kit notes; the sitting's report):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; see "When a day-0 check fails" in `mr --help`

**The root rehearsal line** (the first card's kit notes):

> rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing root \<n\>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root \<n\>'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see "Rehearsing the root" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down
````

````
**The T8 line** (the first card's kit notes; the sitting's report; \<letters\> every letter root \<n\> makes, its mask's letters, which are its seats' letters on this card, in capitals, ascending, comma-separated, as `mr child --letters` takes them):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; see "When a day-0 check fails" in `mr --help`

**The root rehearsal line** (the first card's kit notes; \<letters\> as the T8 line's):

> rehearse yearly, on the offline computer: `mr child --check --network <net> --letters <letters> MR1_CARD`, typing root \<n\>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root \<n\>'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see "Rehearsing the root" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down
````

#### Edit T38: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**The later-card line** (the creator's kit notes; \<list\> every mask letter of every root of the run, ascending, comma-separated):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; give `create` `--root-letters <list>` on every later card of this set
````

````
**The later-card line** (once in the creator's kit notes of every card of a set made with a root: in a `--root` run, before AT31; in an `--addendum-to` or `--supersedes` run without `--root -` given `--root-letters`, right after the block table; \<N\> the number of roots, \<root|roots\> "root" when \<N\> is 1, else "roots"; \<root values\> `--root-letters <list>` with one root, else one `--root-letters <n>:<list>` per root, ascending \<n\>, joined by spaces; each \<list\> that root's letters in capitals, ascending, comma-separated: in a `--root` run its mask letters, else the run's value for it):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; this set has \<N\> \<root|roots\>: give `create` on every later card of this set these flags, as printed: `<root values> --grown none`, and `mr lost-or-stolen` on this set the same flags
````

### Step 9: the draft PRs and the hand-off (letter Z)

Run in the build worktree, after step 8 pushed the toolkit branch. First
push the build branch, then the toolkit PR (its body names the refugium
branch), then the refugium PR (its body names the toolkit PR's URL):

```sh
cd /scratch/code/shibboleth/mr-w14s1-build
git push -u origin build/w14-stage1 > target/gate/push.txt 2>&1; echo "push exit $?"
gh -R bg002h/mnemonic-toolkit pr create --draft --base master --head build/w14-stage1-manual --title "manual(mr): W-14 stage 1 in lockstep" --body-file target/gate/manual-pr-body.txt > target/gate/manual-pr.txt 2>&1; echo "manual-pr exit $?"; cat target/gate/manual-pr.txt
```

Expected: `push exit 0`; `manual-pr exit 0` and the toolkit PR's URL.
`target/gate/manual-pr-body.txt` (written with your file-editing tool
before the command): the toolkit commit message of step 8, then the line
"Lockstep with bg002h/mnemonic-refugium branch build/w14-stage1 (its draft
PR follows); merge this first, then that PR's `ci/toolkit-manual.rev` moves
to toolkit master (the coordinator's landing).", then the attribution
lines of your session's system reminder. Then write
`target/gate/pr-body.txt` (below, `<toolkit PR URL>` the URL just
printed, the attribution lines last) and:

```sh
gh pr create --draft --base master --head build/w14-stage1 --title "W-14 stage 1: derivation and record grammar (build)" --body-file target/gate/pr-body.txt > target/gate/pr.txt 2>&1; echo "pr exit $?"; cat target/gate/pr.txt
```

Expected: `pr exit 0` and the refugium PR's URL. `target/gate/pr-body.txt`:

```text
W-14 stage 1 build: spec §11.1 (spec PR #112), Build impact (1) to (11),
plan design/PLAN_build_w14-stage1.md.

Draft: the mandatory whole-diff adversarial review runs on this head
before the PR leaves draft. It carries spec PR #112 and the plan PR; it is
never rebased (only the coordinator moves its base). The toolkit manual's
mr chapter changes in lockstep: <toolkit PR URL> (draft); CI's manual-mr
job stays red here until that PR merges and ci/toolkit-manual.rev moves
to toolkit master (the coordinator's landing). CI files:
ci/code-docs-exempt.txt exempts design/plan-w14s1-parts/ (plan §3.4), and
ci/toolkit-manual.rev moves at landing; no .github/ change; no dependency
change.

Phase-close gate (step 7): <the close commit's gate lines, copied>
```

Then FOLLOWUPS (10) gets the toolkit PR's number, and the status file:

```sh
TPR=$(grep -oE '/pull/[0-9]+' target/gate/manual-pr.txt | grep -oE '[0-9]+')
echo "$TPR"
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step Z --subst TPR=$TPR
git add design/FOLLOWUPS.md && git commit -F target/gate/z-msg.txt && git push && echo pushed
```

Expected: the toolkit PR's number; `plan-edits: applied 1 edit(s) of step
Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
W-14 stage 1: FOLLOWUPS (10) names toolkit PR <TPR>
```

(the attribution lines last). Then set the status file and stop:

```sh
cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-w14s1-build && F=status/mr-w14s1-build.md && printf '%s\n' "# mr-w14s1-build" "Repo / branch / head: mnemonic-refugium / build/w14-stage1 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the landing" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-w14s1-build ready for review" -- $F && git push origin coordinator && echo status-pushed
```

Expected last line: `status-pushed` (any other last line: stop and ask,
§6). This plan scripts no review, offer, merge or landing: the pin
`ci/toolkit-manual.rev` moves only after the toolkit PR merges, a step of
the coordinator's landing.

#### Edit Z1: `design/FOLLOWUPS.md` (replace)

````text
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): built on the toolkit branch `build/w14-stage1-manual` (plan step 8, its draft PR); it closes when that PR merges (landing, the coordinator's), when `ci/toolkit-manual.rev` moves.
````

````text
  - **(10)** the toolkit manual's `mr` chapter in lockstep (stage 1's lines; its doc-flag-lint and mutation test as CI runs them): built on the toolkit branch `build/w14-stage1-manual` (plan step 8, bg002h/mnemonic-toolkit PR <TPR>); it closes when that PR merges (landing, the coordinator's), when `ci/toolkit-manual.rev` moves.
````

## 6. Stop and ask

Stop, write what you ran and what it printed, and ask the coordinator,
when any of these happens; never choose, never "fix" a block by hand:

- a command's output differs from the expected output the step gives
  (an exit code, a count, a Summary line, a SHA-256, a checker line, a
  `plan-edits` line);
- an edit block does not apply (`plan-edits` exits 1): never edit the
  file to make it apply;
- a test fails that its step does not expect, or a row passes at RED
  (step 1.6: its test does not check its rule);
- `cargo clippy --version` is not `clippy 0.1.85 (4d91de4e48 2025-02-17)`;
- the Core binary of step 7 is missing (do not claim the regtest step);
- a step is silent on what to do, or two of its sentences disagree, or
  this plan disagrees with the spec (the spec wins; the plan is wrong);
- anything would make you edit `crates/*/src`, a test, the spec, TRACE or
  FOLLOWUPS other than through this plan's blocks and commands.

## 7. What the gate does not cover

**What the plan's own gate ran.** The replay: every step's `sh` blocks
taken from this file and run verbatim, in order, each block in a fresh
bash of its own as §5 says (from fold r1 on; before it, one shell per
step, which hid review r1 S4 I-2's two blocks), under `set -u`, cwd the
replay worktree, with §5's two `export` lines first and the caller's
environment less every name a block assigns (`NAME=`, `for NAME in`)
(`design/plan-w14s1-parts/replay_plan.py`; a block fails when it exits
non-zero or bash prints `unbound variable`, and the replay then exits
1), on a fresh scratch worktree of
the plan's head (`96fcc847` with the plan-owned edits and this plan),
`CARGO_TARGET_DIR` off `/tmp` (`REPLAY_CARGO_TARGET_DIR`), toolchain 1.85.0
(clippy 0.1.85), `MR_REQUIRE_TOOLS=1`, `MR_REQUIRE_SHELLS=fish,zsh`. Only
these were redirected: step 0's worktree creation, the build worktree's
path, step 1.3's clones directory, the toolkit worktree's branch and
path, every `git push`; step 9 was not run. Every step printed its
expected lines (§5): the base `4229 tests run: 4217 passed, 12 failed, 34
skipped` with exactly the 12; RED `4301 tests run: 4125 passed, 176
failed, 34 skipped`, the table's 178 rows, none passing but the two named;
each GREEN step `step-ok` (W 143, H 128, C 107, P 22 later rows failing,
L 0); step 7's gate green (nextest `4301 tests run: 4301 passed`, the 74
W14S1 rows and the 12 by exact name, regtest Core v31.1 `31 tests run: 31
passed`, CI's `decide` job's five checks); step 8's toolkit checks green. The build, fmt, clippy (`PATH`
with 1.85.0's toolchain first) and rustdoc ran at every step, so every
edit block compiles in place. Before the replay, each block set was
generated from the lead's commit series and checked by applying it
(`gen_edits.py` rebuilds each commit's files from its blocks or stops).

**What the gate does NOT cover.**

- Whether a row checks its rule beyond §4.5's measured mutations. Known
  limits: `w14s1_hdr_cards_unchanged_at_31_or_less` has no `src`
  mutation by design (it hashes committed files); `w14s1_t8_letters_rule`'s
  "other than the hot seat" has no failing input (review r4 S1 M3);
  `w14s1_grown_misses_spend_index`'s last leg cannot fail (r4 S1 N3);
  `bip85.rs`'s `base..=last` -> `base + 1..=last` survives the four fold
  J guards (no fixture letter's first index is the base) and is killed by
  the codec rows (A.M2).
- The steps' prose: the blocks and commands are what ran.
- A variable read that the replay never ran: one on a branch a block did
  not take, or in step 9 (not run; its four blocks were read by eye:
  each sets every variable it reads). `set -u` sees only the reads that
  run.
- CI's macOS and Windows test jobs (not run here; the base's Windows run
  failed only the 12), and the `decide` job's Decide step itself (it
  reads GitHub's event and always exits 0; the five checks after it run
  in 7.2).
- A base other than the plan's head, the toolkit after `1291015a`, and
  pinned CLIs other than the author's tag builds.
- Step 9 (the PRs, the status file) and the coordinator's landing (the
  toolkit merge, `ci/toolkit-manual.rev`).
- The cli half of `scripts/api-stub-check.sh` (D16, a pre-existing
  defect filed as `api-stub-check-cli-stub-duplicates`).
- Printed text the toolkit's lint does not compare (`verify-examples-skips-mr`):
  the chapter's quotes were checked by the step 8 author's own scripts
  (every page equal to `mr procedure`; every quote segment found in `mr`'s
  source), not by a CI job.

## 8. Step 1's edit blocks

### 8.1 The skeleton (letter D)

#### Edit D1: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters: take(root_letters),
````

````
            root_letters: take(root_letters)
                .map(|l| vec![(None, l)])
                .unwrap_or_default(),
            grown: Vec::new(),
````

#### Edit D2: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    let root_made = root_made(a.root_letters.as_ref(), &all, &chain)?;
````

````
    let union: Option<BTreeSet<u8>> = (!a.root_letters.is_empty()).then(|| {
        a.root_letters
            .iter()
            .flat_map(|(_, l)| l.iter().copied())
            .collect()
    });
    let root_made = root_made(union.as_ref(), &all, &chain)?;
````

#### Edit D3: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            &ls.iter().copied().collect::<Vec<u8>>(),
````

````
            &chain_text::RootLetters::One(ls.clone()),
````

#### Edit D4: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if a.supersedes.is_some() && a.root_letters.is_none() {
````

````
    if a.supersedes.is_some() && a.root_letters.is_empty() {
````

#### Edit D5: `crates/mr-codec/src/app/request.rs` (replace)

````
    /// The letters of the root-made seats on a later card (`--root-letters`): letters B … P, each once.
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
    /// The values of `--root-letters` on a later card, as parsed, one entry
    /// per value in command-line order: `None` for the bare list, `Some(n)`
    /// for `<n>:`, with its letters B … P (1 … 15), each once; empty when
    /// not given (spec §5e *Root-made seats: `--root-letters`*; W-14 stage
    /// 1).
    pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
    /// The values of `--grown` on a later card, one entry per value; empty
    /// when not given (spec §5e *`--grown none`*; W-14 stage 1).
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit D6: `crates/mr-codec/src/app/request.rs` (replace)

````
            root_letters: Default::default(),
````

````
            root_letters: Default::default(),
            grown: Default::default(),
````

#### Edit D7: `crates/mr-codec/src/bip85.rs` (replace)

````

/// One link of a root's chain: the child for one mask letter.
````

````

/// Walk 2b's base (spec §5c *Root mode*, *Walk 2b*: `GROWN_BASE = 270028`,
/// mr's purpose number): the first index of coin 0's window.
pub const GROWN_BASE: u32 = 270_028;
/// The indexes of one coin's window (`BASE(coin) … BASE(coin) + 4095`,
/// `BASE(coin) = GROWN_BASE + GROWN_WINDOW·coin`).
pub const GROWN_WINDOW: u32 = 4096;

/// One link of a root's chain: the child for one mask letter.
````

#### Edit D8: `crates/mr-codec/src/bip85.rs` (replace)

````

/// BIP-32's hardened private child `i` of (`key`, `code`), or `None` when
````

````

/// Walk 2b (spec §5c *Root mode*, *Walk 2b*): the root's child for one
/// letter `letter` (1 = B … 15 = P) on `coin`, the first index from
/// `BASE(coin)` whose child has that letter. Every letter's search starts at
/// `BASE(coin)`, so the letters of one root share no counter. G18 for a coin
/// above 1; T3g when no index of the window has the letter.
pub fn grown(root: &Xpriv, coin: u32, letter: u8) -> Result<ChainLink, Error> {
    grown_probe(root, coin, letter, GROWN_WINDOW, &|_| None)
}

/// A miss walk 2b's loop skips (spec §5c *Root mode*, *Walk 2b*): an invalid
/// `k` (BIP-32 L81), or a child whose own BIP-39 seed gives an invalid
/// master key (BIP-32 L152). A miss spends its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrownMiss {
    /// `k` is not a valid private key.
    KeyInvalid,
    /// The child's master key is invalid.
    MasterInvalid,
}

/// [`grown`] over a window of `window` indexes, with `miss(i)` naming an
/// index whose key or child master is to be read as invalid. Every build
/// calls it with [`GROWN_WINDOW`] and no miss; the probe lets a test reach
/// T3g and the two miss rules, neither of which occurs in practice. A letter
/// outside 1 … 15 or a window of 0 is refused (`Error::Bip85`).
#[doc(hidden)]
pub fn grown_probe(
    root: &Xpriv,
    coin: u32,
    letter: u8,
    window: u32,
    miss: &dyn Fn(u32) -> Option<GrownMiss>,
) -> Result<ChainLink, Error> {
    let _ = (root, coin, letter, window, miss);
    Err(Error::Bip85(
        "walk 2b is not built yet (W-14 stage 1 plan, step W)".into(),
    ))
}

/// BIP-32's hardened private child `i` of (`key`, `code`), or `None` when
````

#### Edit D9: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `root_letters`
/// the run's `--root-letters` (printed as part 1b prints it), `seats` every
/// root-made seat, ascending ("none" when empty).
pub fn at26b(root_letters: &[u8], seats: &[u8]) -> String {
    let list = letters_csv(root_letters);
````

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `values` the
/// run's `--root-letters` values (their union printed as part 1b prints
/// it), `seats` every root-made seat, ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
    let list = letters_csv(&values.union().into_iter().collect::<Vec<u8>>());
````

#### Edit D10: `crates/mr-codec/src/chain_text.rs` (replace)

````

// ---- fold J slice J3: AT47 ----
````

````

/// The run's `--root-letters` values, read together (spec §5e *Root-made
/// seats: `--root-letters`*; W-14 stage 1): one bare list (a set with one
/// root, its root 1), or one value per root, by root number (a lone `1:`
/// value is a one-root set's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootLetters {
    /// One bare list.
    One(std::collections::BTreeSet<u8>),
    /// `<n>:` values, by `n`.
    PerRoot(std::collections::BTreeMap<usize, std::collections::BTreeSet<u8>>),
}

impl RootLetters {
    /// Every letter of every value: what fold J's `--root-letters` was, and
    /// what every rule that reads "`--root-letters`" reads (spec §5e).
    pub fn union(&self) -> std::collections::BTreeSet<u8> {
        match self {
            RootLetters::One(l) => l.clone(),
            RootLetters::PerRoot(m) => m.values().flatten().copied().collect(),
        }
    }

    /// Each root and its letters, ascending root number: the bare list is
    /// root 1's (spec §5e: "the bare list's root is root 1").
    pub fn roots(&self) -> Vec<(usize, std::collections::BTreeSet<u8>)> {
        match self {
            RootLetters::One(l) => vec![(1, l.clone())],
            RootLetters::PerRoot(m) => m.iter().map(|(n, l)| (*n, l.clone())).collect(),
        }
    }

    /// Each value as part 1b prints it (spec §5e *The new-root form*, part
    /// 1b): the bare list, or the `<n>:` values in ascending `n`, each as
    /// given (a lone `1:` value keeps its `1:`), its letters as
    /// [`letters_csv`] prints them.
    pub fn values(&self) -> Vec<String> {
        match self {
            RootLetters::One(l) => vec![letters_csv(&l.iter().copied().collect::<Vec<u8>>())],
            RootLetters::PerRoot(m) => m
                .iter()
                .map(|(n, l)| {
                    format!(
                        "{n}:{}",
                        letters_csv(&l.iter().copied().collect::<Vec<u8>>())
                    )
                })
                .collect(),
        }
    }

    /// The values as flags, "--root-letters \<value\>" each, joined by
    /// spaces ("--root-letters 1:B,D --root-letters 2:E"): AT26b's and
    /// G31's \<flags\>.
    pub fn flags(&self) -> String {
        self.values()
            .iter()
            .map(|v| format!("--root-letters {v}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
/// value this stage takes, `none` (W-14 stage 5 adds a grown seed's pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrownValue {
    /// `none`: no seed of this set is grown from another seat's seed.
    None,
}

// ---- fold J slice J3: AT47 ----
````

#### Edit D11: `crates/mr-codec/src/error.rs` (replace)

````

    /// **T4** (spec §5c *Root mode*, the root): a root whose letter is not
````

````

    /// **T3g** (spec §5c *Root mode*, *Walk 2b*): no index of the window
    /// `BASE(coin) … BASE(coin) + 4095` gives the letter.
    #[error("root {root}'s grown window passes index {last} without letter {letter}")]
    GrownWindowExhausted {
        /// The root's position (`create`'s command-line position; 1 for
        /// `mr root` and `mr child`).
        root: usize,
        /// The window's last index, `BASE(coin) + 4095`.
        last: u32,
        /// The letter not found.
        letter: char,
    },

    /// **G18** (spec §5c *Root mode*, *Walk 2b*; codec only: `Network`
    /// gives coin 0 or 1, so no verb meets it): walk 2b on a coin above 1.
    #[error(
        "coin {0} has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only"
    )]
    GrownCoin(u32),

    /// **T4** (spec §5c *Root mode*, the root): a root whose letter is not
````

#### Edit D12: `crates/mr-codec/src/error.rs` (replace)

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
````

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
                root: n,
                last,
                letter,
            },
            Error::GrownWindowExhausted { last, letter, .. } => Error::GrownWindowExhausted {
````

#### Edit D13: `crates/mr-codec/tests/m9_guard.rs` (replace)

````
        },
        Error::RootLetter {
````

````
        },
        Error::GrownWindowExhausted {
            root: 1,
            last: 274_219,
            letter: 'D',
        },
        Error::GrownCoin(2),
        Error::RootLetter {
````

### 8.2 The tests (letter R)

#### Edit R1: `crates/mr-cli/tests/all.rs` (replace)

````
mod root_fixtures;
````

````
mod root_fixtures;
mod w14s1_common;
````

#### Edit R2: `crates/mr-cli/tests/all.rs` (replace)

````
mod version_stamp;
````

````
mod version_stamp;
#[path = "w14s1_cli.rs"]
mod w14s1_cli;
````

#### Edit R3: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
fn fi_mr_child_letters_filter_d_at_b_successor_index() {
    let ls = links(&FX1, Network::Main, "");
    let (b, d) = (link(&ls, 'B'), link(&ls, 'D'));
    assert!(d.index > b.index);
    let o = child_run(&["--letters", "D"], &root_stdin(FX1.words, ""));
    code(&o, 0);
    assert!(err(&o).contains(d.words.as_str()), "{}", err(&o));
    assert!(!err(&o).contains(b.words.as_str()), "{}", err(&o));
    // Against J1's card, D's seat line names its index on the whole chain.
    let o = child_on(j1_card(), &["--letters", "D"], "");
    code(&o, 0);
    assert!(
        out(&o).contains(&format!(
            "seat @1 letter D: child of this root at index {}: matches",
            d.index
        )),
        "{}",
        out(&o)
    );
    assert!(!out(&o).contains("seat @0"), "{}", out(&o));
}

#[test]
````

````
````

#### Edit R4: `crates/mr-cli/tests/fi4_shapes.rs` (replace)

````
/// `7bef1ca8`, copied as a literal, the set id and digest masked.
const VERIFY_J1_STDOUT: &str = r#"set id: <set id>
card digest: <digest>
(0, 0) policy id: e6ccdc6bcc76ddbdb35885782fa5577f
own wallet: none (the card has no own-wallet field)
record 1 → seat @0, sc:1909-8c0b-6ab2-eddb-d9e9-6ce9-601e-d7d5
record 2 → seat @1, sc:7b3f-bf3d-601b-32ee-cf8a-7f3e-69f2-c03e
seat @0: filled by record 1, sc:1909-8c0b-6ab2-eddb-d9e9-6ce9-601e-d7d5 (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @0, or compare this seat check with the seat holder's before any deposit)
seat @1: filled by record 2, sc:7b3f-bf3d-601b-32ee-cf8a-7f3e-69f2-c03e (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @1, or compare this seat check with the seat holder's before any deposit)
````

````
/// `7bef1ca8`, copied as a literal, the set id and digest masked. W-14 stage
/// 1: walk 2b moves FX1's D, so the policy id and both seat checks are the
/// stage 1 code's, measured from this test's own output (the spec prints
/// none of them); every other byte is `7bef1ca8`'s.
const VERIFY_J1_STDOUT: &str = r#"set id: <set id>
card digest: <digest>
(0, 0) policy id: cdffad4f9361bc75c24d33a1bf7a1b22
own wallet: none (the card has no own-wallet field)
record 1 → seat @0, sc:ae90-defc-e8c5-ab96-08b1-993d-43cc-8a29
record 2 → seat @1, sc:9714-c2fd-7ae1-93d3-b524-7871-46dc-edfc
seat @0: filled by record 1, sc:ae90-defc-e8c5-ab96-08b1-993d-43cc-8a29 (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @0, or compare this seat check with the seat holder's before any deposit)
seat @1: filled by record 2, sc:9714-c2fd-7ae1-93d3-b524-7871-46dc-edfc (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @1, or compare this seat check with the seat holder's before any deposit)
````

#### Edit R5: `crates/mr-cli/tests/fi6_create_root.rs` (replace)

````
    // Spec §7 `create`: the "has no key" refusal in a `--root` run has, for
    // a seat whose letter is in a mask, its tail.
````

````
    // Spec §7 `create` *Root mode: keys*: the "has no key" refusal in a
    // `--root` run has, for a seat whose letter is in a mask, its tail, whose
    // `mr child` names `--letters <L>` (W-14 stage 1).
````

#### Edit R6: `crates/mr-cli/tests/fi6_create_root.rs` (replace)

````
        "@1 has no key: give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at {p1}; `mr` never generates a seed: on the offline computer, `mr child --network {net}`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    contains(&o, "err", &format!("mr: {want}"));
````

````
        "@1 has no key: give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at {p1}; `mr` never generates a seed: on the offline computer, `mr child --network {net} --letters D`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    contains(&o, "err", &format!("mr: {want}"));
    // Run what you print (no card), the root typed at its prompt: exit 0,
    // D's words only.
    let e = err(&o);
    let spans: Vec<&str> = e
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .collect();
    assert_eq!(spans.len(), 1, "{e}");
    let mut args = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(args.remove(0), "mr");
    let r = run_with_stdin(&args, &format!("{}\n\n\n\n", FX1.words));
    code(&r, 0);
    let words = |l: char| {
        root_fixtures::child_seed(&FX1, l, Network::Main, "", "")
            .words_text()
            .to_string()
    };
    let all = format!("{}{}", out(&r), err(&r));
    assert!(all.contains(&words('D')), "{all}");
    assert!(!all.contains(&words('B')), "{all}");
````

#### Edit R7: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: kits*: the root rehearsal line.
fn root_rehearsal(n: usize, net: &str, p: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

````
/// Spec §7 `create` *Root mode: kits*: the root rehearsal line, `letters`
/// as T8's for root `n` (W-14 stage 1).
fn root_rehearsal(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

#### Edit R8: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`.
fn t8_line(n: usize, net: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`, `letters`
/// root `n`'s letters as `mr child --letters` takes them (W-14 stage 1).
fn t8_line(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

#### Edit R9: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: kits*: the later-card line, as fold J slice
/// J2 rewords it, \<list\> `list`.
fn later_card_line(p: &str, list: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {p}) or their keys; give `create` `--root-letters {list}` on every later card of this set"
    )
````

````
/// Spec §7 `create` *Root mode: kits*: the later-card line, as W-14 stage
/// 1 gives it (§5e *The later-card line on every card*): `roots` its "<N>
/// <root|roots>", `values` its <root values>.
fn later_card_line(p: &str, roots: &str, values: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {p}) or their keys; this set has {roots}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags"
    )
}

/// The one `mr child …` command of a printed line `line` (the text inside
/// its backtick pair that begins "mr child "), split, `mr` left out, and
/// MR1_CARD filled with `card`: run what you print.
fn printed_child(line: &str, card: &[String]) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .collect();
    assert_eq!(spans.len(), 1, "one `mr child …` in:\n{line}");
    let mut w = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(w.remove(0), "mr", "{line}");
    crate::fj1_common::fill(&w, &[("MR1_CARD", card.to_vec())])
}

/// Root `n`'s plate (its ms1 string) as the run printed it on stderr.
fn root_plate_of(o: &Output, n: usize) -> String {
    let head = format!("root {n}'s plate: engrave this ms1 string:");
    err(o)
        .lines()
        .find_map(|l| l.split_once(&head).map(|(_, x)| x.trim().to_owned()))
        .unwrap_or_else(|| panic!("no {head:?} in:\n{}", err(o)))
}

/// The one note of `notes` that begins `head` and holds `part`, as the run
/// printed it.
#[track_caller]
fn printed_note(notes: &[String], head: &str, part: &str) -> String {
    let v: Vec<&String> = notes
        .iter()
        .filter(|l| l.starts_with(head) && l.contains(part))
        .collect();
    assert_eq!(
        v.len(),
        1,
        "one note {head:?} … {part:?}:\n{}",
        notes.join("\n")
    );
    v[0].clone()
}

/// The T8 note of root `n`, as printed.
fn t8_note(notes: &[String], n: usize) -> String {
    printed_note(
        notes,
        &format!("on the offline computer, with root {n} read from its plate"),
        "",
    )
}

/// The rehearsal note of root `n`, as printed.
fn rehearsal_note(notes: &[String], n: usize) -> String {
    printed_note(
        notes,
        "rehearse yearly, on the offline computer:",
        &format!("typing root {n}'s plate"),
    )
}

/// Runs the printed `mr child --check` of `line` on the run `o`'s card,
/// root `n`'s plate typed at its prompt with passphrase `pass`: exit 0.
#[track_caller]
fn run_check(o: &Output, line: &str, n: usize, pass: &str) {
    let args = printed_child(line, &crate::m13a_common::card_strings(o));
    let r = run_with_stdin(
        &args,
        &format!("{}\n\n{pass}\n{pass}\n", root_plate_of(o, n)),
    );
    code(&r, 0);
````

#### Edit R10: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Spec §7 `create` *Root mode: kits*: the root rehearsal line, ending
    // with the wipe line after its pointer.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &root_rehearsal(1, "main", &rehearsing));
    has_note(&n, &root_rehearsal(1, "main", &rehearsing));
````

````
    // Spec §7 `create` *Root mode: kits*: the root rehearsal line, its
    // `--letters` T8's for that root (W-14 stage 1), ending with the wipe
    // line after its pointer.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let one = root_rehearsal(1, "main", "B,D", &rehearsing);
    assert_text(&n.join("\n"), &one);
    has_note(&n, &one);
````

#### Edit R11: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        assert!(root_rehearsal(1, "main", &rehearsing).contains(w));
    }
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    has_note(&n, &root_rehearsal(1, "main", &rehearsing));
    has_note(&n, &root_rehearsal(2, "main", &rehearsing));
````

````
        assert!(one.contains(w));
    }
    // Run what you print: MR1_CARD the card's strings, root 1's plate at its
    // prompt: exit 0.
    run_check(&o, &rehearsal_note(&n, 1), 1, "");
    // J3b: root 1 FX3 {B, C, D, G, H}, root 2 FX4 {E, F}.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    for (k, letters) in [(1, "B,C,D,G,H"), (2, "E,F")] {
        has_note(&n, &root_rehearsal(k, "main", letters, &rehearsing));
        run_check(&o, &rehearsal_note(&n, k), k, "");
    }
````

#### Edit R12: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        t8_line(1, "main", &day0),
````

````
        t8_line(1, "main", "B,D", &day0),
````

#### Edit R13: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Two roots: one T8 line each.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &t8_line(2, "main", &day0));
    has_note(&n, &t8_line(1, "main", &day0));
    has_note(&n, &t8_line(2, "main", &day0));
````

````
    // Run what you print: the notes' T8 command, root 1's plate: exit 0.
    run_check(&o, &t8_note(&n, 1), 1, "");
    // Two roots: one T8 line each, each with its root's letters.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &t8_line(2, "main", "E,F", &day0));
    for (k, letters) in [(1, "B,C,D,G,H"), (2, "E,F")] {
        has_note(&n, &t8_line(k, "main", letters, &day0));
        run_check(&o, &t8_note(&n, k), k, "");
    }
````

#### Edit R14: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Spec §7 `create` *Root mode: kits* (fold J slice J2): the one
    // later-card line, \<list\> the run's mask letters (J1's FX1 {B, D}:
    // "B,D"), then AT31 (spec §5e *T12*) on the next line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let want = later_card_line(&restore, "B,D");
````

````
    // Spec §7 `create` *Root mode: kits* (W-14 stage 1, §5e *The
    // later-card line on every card*): the one later-card line, one root
    // with its mask letters (J1's FX1 {B, D}: `--root-letters B,D --grown
    // none`), then AT31 (spec §5e *T12*) on the next line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let want = later_card_line(&restore, "1 root", "--root-letters B,D");
````

#### Edit R15: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        root_rehearsal(1, "main", &rehearsing),
````

````
        root_rehearsal(1, "main", "B,D", &rehearsing),
````

#### Edit R16: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    }
    for o in [&bare, &with] {
````

````
    }
    // Run what you print: the rehearsal line's command on each run's card,
    // root 1's plate with the run's passphrase: exit 0 on both.
    run_check(&bare, &rehearsal_note(&nb, 1), 1, "");
    run_check(&with, &rehearsal_note(&nw, 1), 1, "pw");
    for o in [&bare, &with] {
````

#### Edit R17: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`.
fn t8(n: usize, net: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {p}"
````

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`, `letters`
/// root `n`'s letters as `mr child --letters` takes them (W-14 stage 1).
fn t8(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {p}"
````

#### Edit R18: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    // Spec §7 L20944: T8, per root, in the checklist; J1 (one root) and
    // J3b (two roots, one line each in root order).
    let p = ptr("When a day-0 check fails");
    let o = run_main(root_fixtures::j1());
    let c = checklist(&o);
    assert_text(&c.join("\n"), &t8(1, NET, &p));
    assert!(c.contains(&t8(1, NET, &p)), "{c:#?}");
````

````
    // Spec §7 *Root mode: day-0 checks*: T8, per root, in the checklist,
    // naming that root's `--letters` (W-14 stage 1); J1 (one root, FX1 {B,
    // D}) and J3b (two roots, FX3 {B, C, D, G, H} and FX4 {E, F}, one line
    // each in root order).
    let p = ptr("When a day-0 check fails");
    let o = run_main(root_fixtures::j1());
    let c = checklist(&o);
    assert_text(&c.join("\n"), &t8(1, NET, "B,D", &p));
    assert!(c.contains(&t8(1, NET, "B,D", &p)), "{c:#?}");
    // Run what you print: the T8 command, MR1_CARD the card's strings,
    // root 1's plate at its prompt: exit 0.
    let line = &c[at(
        &c,
        "on the offline computer, with root 1 read from its plate",
    )];
    let plate = plate_after(&err(&o), "root 1's plate: engrave this ms1 string:");
    let card_subs = [("MR1_CARD", card_strings(&o))];
    let args = printed_args(line, "mr child --check", &card_subs);
    let r = run_with_stdin(&args, &format!("{plate}\n\n\n\n"));
    code(&r, 0);
````

#### Edit R19: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
        .position(|l| *l == t8(1, NET, &p))
        .expect("T8 of root 1");
    let b = c
        .iter()
        .position(|l| *l == t8(2, NET, &p))
        .expect("T8 of root 2");
    assert!(a < b, "{c:#?}");
    assert_text(&c.join("\n"), &t8(2, NET, &p));
````

````
        .position(|l| *l == t8(1, NET, "B,C,D,G,H", &p))
        .expect("T8 of root 1");
    let b = c
        .iter()
        .position(|l| *l == t8(2, NET, "E,F", &p))
        .expect("T8 of root 2");
    assert!(a < b, "{c:#?}");
    assert_text(&c.join("\n"), &t8(2, NET, "E,F", &p));
    for (k, head) in [
        (1, "root 1's plate: engrave this ms1 string:"),
        (2, "root 2's plate: engrave this ms1 string:"),
    ] {
        let line = &c[at(
            &c,
            &format!("on the offline computer, with root {k} read from its plate"),
        )];
        let plate = plate_after(&err(&o), head);
        let args = printed_args(line, "mr child --check", &[("MR1_CARD", card_strings(&o))]);
        code(&run_with_stdin(&args, &format!("{plate}\n\n\n\n")), 0);
    }
````

#### Edit R20: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    // Spec §7 L20944: T8 as printed, `mr child --check --network <net>
    // MR1_CARD`, the root plate typed at its prompt as its ms1 string (or
    // its words): exit 0.
````

````
    // Spec §7 *Root mode: day-0 checks*: T8 as printed, `mr child --check
    // --network <net> --letters <letters> MR1_CARD` (W-14 stage 1; J1's
    // FX1 {B, D}: `--letters B,D`), the root plate typed at its prompt as
    // its ms1 string (or its words): exit 0.
````

#### Edit R21: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    )];
    let plate = plate_after(&err(&r.o), "root 1's plate: engrave this ms1 string:");
````

````
    )];
    assert_eq!(*line, t8(1, NET, "B,D", &ptr("When a day-0 check fails")));
    let plate = plate_after(&err(&r.o), "root 1's plate: engrave this ms1 string:");
````

#### Edit R22: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
        let o = run_with_stdin(&args, &format!("{typed}\n\n\n\n"));
        code(&o, 0);
````

````
        assert_eq!(
            &args[..5],
            ["child", "--check", "--network", NET, "--letters"]
        );
        assert_eq!(args[5], "B,D");
        let o = run_with_stdin(&args, &format!("{typed}\n\n\n\n"));
        code(&o, 0);
        for l in ['B', 'D'] {
            has(&o, &format!("letter {l}: matched"));
        }
````

#### Edit R23: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    )];
    let plate = plate_after(&err(&o2), "root 1's plate: engrave this ms1 string:");
````

````
    )];
    // T8 names root 1's letters (W-14 stage 1; J1c's FX1 {B, D}).
    assert_eq!(
        *t8_line,
        t8(1, NET, "B,D", &ptr("When a day-0 check fails"))
    );
    let plate = plate_after(&err(&o2), "root 1's plate: engrave this ms1 string:");
````

#### Edit R24: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
    ]
}

/// The six lines the guard allows to differ from the base besides J1's own
````

````
    ]
}

// ---- W-14 stage 1 (spec §11.1 items 3 and 5): the texts it rewords in the
// fold J guards' runs. Each head text is built from the spec's stage-1 text;
// each base text is fold J's, copied from the bases' outputs (re-captured
// under walk 2b, spec §11.1 *Vectors and tests that change*). Used by this
// file, `fj2_guard.rs` and `fj3_kits.rs`.

/// Spec §5c *The procedure pointer*: `<the procedure pointer "NAME">`,
/// printed `see "NAME" in `mr --help``.
pub(crate) fn g_pointer(name: &str) -> String {
    format!("see \"{name}\" in `mr --help`")
}

/// Spec §5c *The history-off line and the wipe line*: the wipe line.
pub(crate) const G_WIPE_LINE: &str = "wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down";

/// T8 for root `n` on network `net` before W-14 stage 1 (no `--letters`),
/// as the bases print it.
pub(crate) fn g_t8_base(n: usize, net: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        g_pointer("When a day-0 check fails")
    )
}

/// T8 for root `n` on `net` at W-14 stage 1 (spec §7 `create` *Root mode:
/// day-0 checks*, T8; errata E59 item 3), `letters` its \<letters\>.
pub(crate) fn g_t8_head(n: usize, net: &str, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        g_pointer("When a day-0 check fails")
    )
}

/// The root rehearsal line for root `n` on `net` before W-14 stage 1, as
/// the bases print it.
pub(crate) fn g_root_rehearsal_base(n: usize, net: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The root rehearsal line for root `n` on `net` at W-14 stage 1 (spec §7
/// `create` *Root mode: kits*), `letters` as T8's.
pub(crate) fn g_root_rehearsal_head(n: usize, net: &str, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The later-card line at W-14 stage 1 (spec §5e *The later-card line on
/// every card*, §7 `create` *Root mode: kits*): `lists` the roots' lists,
/// root 1 first.
pub(crate) fn g_later_card_head(lists: &[&str]) -> String {
    let values = if lists.len() == 1 {
        format!("--root-letters {}", lists[0])
    } else {
        lists
            .iter()
            .enumerate()
            .map(|(i, l)| format!("--root-letters {}:{l}", i + 1))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (n, word) = (lists.len(), if lists.len() == 1 { "root" } else { "roots" });
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; this set has {n} {word}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags",
        g_pointer("Restoring from the root plate")
    )
}

/// The successor's root rehearsal line at W-14 stage 1 (spec §5e *The
/// successor's root rehearsal line*) on `net`: `roots` (root \<n\>, its
/// letters as AT28's), ascending \<n\>.
pub(crate) fn g_successor_rehearsal_head(net: &str, roots: &[(usize, &str)]) -> String {
    let cmds = roots
        .iter()
        .map(|(n, l)| {
            format!(
                "with root {n}'s plate, `mr child --check --network {net} --letters {l} MR1_CARD`"
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {cmds}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The (base, head) pairs of a first-card `--root` run on `net` whose
/// roots' \<letters\> are `lists` (root 1 first): per root, T8 as a kit note
/// (four spaces in) and in the closing checklist (`  - `), and the root
/// rehearsal line (a kit note).
pub(crate) fn g_root_run_pairs(net: &str, lists: &[&str]) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (i, l) in lists.iter().enumerate() {
        let n = i + 1;
        for p in ["    ", "  - "] {
            v.push((
                format!("{p}{}", g_t8_base(n, net)),
                format!("{p}{}", g_t8_head(n, net, l)),
            ));
        }
        v.push((
            format!("    {}", g_root_rehearsal_base(n, net)),
            format!("    {}", g_root_rehearsal_head(n, net, l)),
        ));
    }
    v
}

/// The one index of `lines` equal to `line`; fails (naming `what`) unless
/// `line` is there exactly once.
pub(crate) fn g_once<S: AsRef<str>>(lines: &[S], line: &str, what: &str) -> usize {
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].as_ref() == line)
        .collect();
    assert_eq!(at.len(), 1, "{what}: want exactly one line {line:?}");
    at[0]
}

/// W-14 stage 1: the run's roots' \<letters\> (root 1 first) for each
/// `--root` run of this guard: j1's and j4's root makes B and D, j3's B to H
/// (`root_fixtures` j1, j3, j4: one root each, its mask).
const G_ROOT_RUNS: [(&str, &[&str]); 3] = [
    ("j1/create", &["B,D"]),
    ("j3/create", &["B,C,D,E,F,G,H"]),
    ("j4/create", &["B,D"]),
];

/// The six lines the guard allows to differ from the base besides J1's own
````

#### Edit R25: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
    // and the slot-table line §5a rewords; the exit code is the base's.
````

````
    // and the slot-table line §5a rewords; the exit code is the base's.
    // W-14 stage 1 (spec §11.1 items 3 and 5): in each `--root` run
    // (`G_ROOT_RUNS`), T8 (kit note and closing checklist) and the root
    // rehearsal line name `--letters`, and the later-card line is stage 1's.
````

#### Edit R26: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
                            was.insert(at[0] + 1, at31);
````

````
                            was.insert(at[0] + 1, at31);
                        }
                        // W-14 stage 1 (spec §11.1 items 3 and 5): J2's
                        // later-card line becomes stage 1's, and T8 and the
                        // root rehearsal line name `--letters`, per root;
                        // each base line once in the base, each head line
                        // once in the head.
                        let hl: Vec<&str> = hs.lines().collect();
                        for (run, lists) in G_ROOT_RUNS {
                            if run != name {
                                continue;
                            }
                            let [j2, _] = new_later_card_lines(&lists.join(","));
                            let mut pairs = g_root_run_pairs("testnet", lists);
                            pairs.push((j2, format!("    {}", g_later_card_head(lists))));
                            for (from, to) in pairs {
                                let at = g_once(&was, &from, &format!("{name}: base"));
                                g_once(&hl, &to, &format!("{name}: head"));
                                was[at] = to;
                            }
````

#### Edit R27: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
/// AT28 as TRACE `fj2_t21_at28_addendum` writes it (spec §5e *The move
/// check T21 on a later card*): `letters` its "any of letters B and D" (or
/// "letter B", …), `new` the new card (its strings bare, joined by one
/// space) and `chain` the `--card …` flags after them, as the row gives
/// them.
pub fn at28_text(letters: &str, new: &Made, chain: &str) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {letters} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        new.strings.join(" ")
    )
}

````

````
````

#### Edit R28: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````

/// The successor's root rehearsal line (spec §5e *The successor's root
/// rehearsal line*; TRACE `fj2_t21_rehearsal_line_successor`'s form, its
/// "…" the spec's text): `letters` its "any of letters B and D" (or
/// "letter B"); the procedure pointer and the wipe line as §5c prints them
/// (literals). Rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`,
/// `fj2_t21_unused_root_plate`.
pub fn rehearsal_text(letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made {letters} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down"
    )
}

/// The head every successor rehearsal line opens with (TRACE: "none of
/// this form"; rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`).
pub const REHEARSAL_HEAD: &str = "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate";
````

````
````

#### Edit R29: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
use crate::fj1_common::*;
````

````
use crate::fj1_common::*;
use crate::fj1_guard::{g_later_card_head, g_once, g_root_run_pairs};
````

#### Edit R30: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
    // plate check's `--seeds` and `--keys` (`heir_line_q2`). Nothing else.
````

````
    // plate check's `--seeds` and `--keys` (`heir_line_q2`). W-14 stage 1
    // (spec §11.1 items 3 and 5): the later-card line is stage 1's (one
    // value per root and `--grown none`), and each root's T8 (kit note and
    // closing checklist) and root rehearsal line name its `--letters`.
    // Nothing else.
````

#### Edit R31: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
        bl[old[0]] = new.clone();
````

````
        bl[old[0]] = new;
        // W-14 stage 1 (spec §11.1 items 3 and 5): J2's later-card line
        // becomes stage 1's (one value per root, each root's mask letters),
        // and T8 and the root rehearsal line name each root's `--letters`;
        // each base line once in the base, each head line once in the head.
        let lists: Vec<String> = g
            .roots
            .iter()
            .map(|r| {
                let mut ls: Vec<char> = r.letters.chars().collect();
                ls.sort_unstable();
                ls.iter().map(char::to_string).collect::<Vec<_>>().join(",")
            })
            .collect();
        let lists: Vec<&str> = lists.iter().map(String::as_str).collect();
        let new = format!("{indent}{}", g_later_card_head(&lists));
        let mut pairs = g_root_run_pairs("testnet", &lists);
        pairs.push((bl[old[0]].clone(), new.clone()));
        for (from, to) in pairs {
            let at = g_once(&bl, &from, &format!("{name}: base"));
            g_once(&hl, &to, &format!("{name}: head"));
            bl[at] = to;
        }
````

#### Edit R32: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
            "{name}: stdout differs from the base by more than AT26, the later-card line, AT31 and the heir plate check's `--keys`"
````

````
            "{name}: stdout differs from the base by more than AT26, the later-card line, AT31, the heir plate check's `--keys` and W-14 stage 1's `--letters`"
````

#### Edit R33: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    // cards" paragraph as fold J slice J2 rewords it, word for word as §5c
    // gives it, without its last sentence, "Loss and theft are a later
    // version of `mr`'s.", which fold J slice J3 removes (§5e *Texts J2
    // retires*, §5f *Texts J3 retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used.";
````

````
    // cards" paragraph as W-14 stage 1 rewords it, word for word as §5c
    // gives it; without fold J slice J2's "give `create` `--root-letters`
    // with your root letters on each", and without "Loss and theft are a
    // later version of `mr`'s.", which fold J slice J3 removes (§5e *Texts
    // J2 retires*, §5f *Texts J3 retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` on each the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`). Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used.";
````

#### Edit R34: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    lacks(&help, "**Later cards** follow today's rules");
````

````
    lacks(&help, "**Later cards** follow today's rules");
    lacks(&help, "with your root letters on each");
    // Run what you print: each `mr procedure …` command of the paragraph,
    // taken from `mr --help`: exit 0, the page it names.
    let at = help
        .find("**Later cards** are addenda")
        .expect("the paragraph");
    let para = &help[at..at + LATER_CARDS.len()];
    let cmds: Vec<&str> = para
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr procedure "))
        .collect();
    assert_eq!(cmds.len(), 2, "{para}");
    for (c, title) in cmds.iter().zip(["Adding a person", "Replacing a seat"]) {
        let mut w = shell_words(c);
        assert_eq!(w.remove(0), "mr");
        let o = crate::fj1_common::run(&w);
        exit(&o, 0);
        assert!(out(&o).starts_with(title), "{c}:\n{}", out(&o));
    }
````

#### Edit R35: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        holds(&err(&o), "invalid value for '--root-letters <L,…>'");
````

````
        holds(&err(&o), "invalid value for '--root-letters <[N:]L,…>'");
````

#### Edit R36: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
````

````
            "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
````

#### Edit R37: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
            "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} {chain}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R38: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    );
    // Fable whole-diff fold J create I-1: RS replaced RN, so RSA without
````

````
    );
    // Run what you print (W-14 stage 1): RSA's AT28 command, root 1's plate
    // (FX1) at its prompt: exit 0.
    let o = mr_with(&at28_command(&rsa), &fx_stdin(FX_1));
    exit(&o, 0);
    // Fable whole-diff fold J create I-1: RS replaced RN, so RSA without
````

#### Edit R39: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let at26b = "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
````

````
    let at26b = "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card";
````

#### Edit R40: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            t.matches("--root-letters <L,…> The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill").count(),
````

````
            t.matches("--root-letters <[N:]L,…> The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill").count(),
````

#### Edit R41: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill",
````

````
        "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill",
````

#### Edit R42: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, D, E, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
````

````
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, D, E, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
````

#### Edit R43: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
            "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} --card {}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R44: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    // without `--root-letters`.
````

````
    // without `--root-letters`; that advice followed: exit 1, RBA's AT21.
````

#### Edit R45: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
        )],
    );
````

````
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
        )],
    );
    no_root_prompt(&o);
    // Its option (2) followed (W-14 stage 1): RBAn's command with the
    // `--root-letters` values of RB's later-card line, as printed (its
    // creator kit notes): AT21 in its full form, RBA's.
    let line = rb
        .notes("alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .expect("RB's later-card line");
    let at = line.find("as printed: `").expect("its flags") + "as printed: `".len();
    let end = line[at..].find('`').expect("a closed span") + at;
    let mut a = rban_args(&rb, &[]);
    for w in line[at..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
    {
        if w[0] == "--root-letters" {
            a.extend(["--root-letters".to_owned(), w[1].to_owned()]);
        }
    }
    let o = run_create(&a, &fx_stdin(FX_5));
    exit(&o, 1);
    stderr_is(&o, &[at21_rba_line(&v)]);
````

#### Edit R46: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let at26b = "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
````

````
    let at26b = "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card";
````

#### Edit R47: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
        "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} --card {}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R48: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let o =
        crate::m13a_common::run_with_stdin(&span_args(&at28, "mr child --check"), &fx_stdin(FX_5));
````

````
    // Run what you print: the command out of the printed line, not the
    // test's own text.
    let o = crate::m13a_common::run_with_stdin(
        &span_args(&ls[at - 1], "mr child --check"),
        &fx_stdin(FX_5),
    );
````

#### Edit R49: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    holds(&t8, "`mr child --check --network testnet MR1_CARD`");
````

````
    holds(
        &t8,
        "`mr child --check --network testnet --letters E MR1_CARD`",
    );
````

#### Edit R50: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````

/// The later-card line with \<list\> `list` (spec §7 `create` *Root mode:
/// kits*, as fold J slice J2 rewords it), and AT31 (spec §5e *T12*):
/// literals of the spec, the pointer as `mr` prints it.
fn later_card_and_at31(list: &str) -> [String; 2] {
    [
        format!(
            "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; give `create` `--root-letters {list}` on every later card of this set"
        ),
````

````
use crate::w14s1_cli::{
    K_REHEARSAL_HEAD, k_at28, k_at28_one_root, k_at28_tail, k_child_commands, k_rehearsal,
    k_root_command,
};

/// The later-card line of a one-root set with \<list\> `list` (spec §5e
/// *The later-card line on every card*, W-14 stage 1:
/// `w14s1_cli::k_later_card_line`), and AT31 (spec §5e *T12*): literals of
/// the spec, the pointer as `mr` prints it.
fn later_card_and_at31(list: &str) -> [String; 2] {
    [
        crate::w14s1_cli::k_later_card_line(1, &format!("--root-letters {list}")),
````

#### Edit R51: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // RN: Alice's kit notes (FX1 {B, D}).
    let rn = rn();
    holds_later_card_and_at31(&rn, "alice", "B,D");
````

````
    // TRACE (W-14 stage 1: spec §5e *The later-card line on every card*):
    // RN: Alice's kit notes hold the later-card line for one root,
    // `--root-letters B,D --grown none`, once, then AT31.
    let rn = rn();
    holds_later_card_and_at31(&rn, "alice", "B,D");
    // Run what you print: the line's `mr lost-or-stolen` on RN with its
    // flags (`fj3_refuse_at34`'s run, `root --held @0`, and the tip): exit 0.
    let line = crate::w14s1_cli::k_note(&rn, "alice", crate::w14s1_cli::K_LATER_CARD_HEAD);
    let cmd = crate::w14s1_cli::k_line_los_command(&line, &rn, &["root", "--held", "@0"]);
    exit(&run(&cmd), 0);
````

#### Edit R52: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // addendum …" is exactly AT28 with "any of letters B and D" and
    // `<RA's strings> --card <RN's strings>`.
    let rn = rn();
    let ra = ra(&rn);
    assert_eq!(
        line_before(&ra, ENGRAVE_ADDENDUM),
        at28_text(
            "any of letters B and D",
            &ra,
            &format!("--card {}", printed_value(&rn))
        )
    );
````

````
    // addendum …" is exactly AT28 (W-14 stage 1: one command per root
    // plate) with its one-root clause (RA's bare `--root-letters B,D`;
    // errata E59 item 7), naming root 1 alone: "with root 1's plate, `mr
    // child --check --network testnet --letters B,D <RA's strings> --card
    // <RN's strings>`". Run what you print: that command with root 1's
    // plate, FX1: exit 0.
    let rn = rn();
    let ra = ra(&rn);
    let at28 = line_before(&ra, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28_one_root(&[k_root_command(1, "B,D", &k_at28_tail(&ra, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
````

#### Edit R53: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RA's AT28 command, stdin FX1: exit 0, stdout holds both seat
    // lines (seat @1, unused by RA's shape, takes RN's fingerprint) and
    // "letter B: matched", "letter D: matched".
    let rn = rn();
    let ra = ra(&rn);
    let o = mr_with(&at28_command(&ra), &fx_stdin(FX_1));
````

````
    // TRACE: RA's AT28 command is `mr child --check --network testnet
    // --letters B,D <RA's strings> --card <RN's strings>` (W-14 stage 1:
    // `--letters`); stdin FX1: exit 0, stdout holds both seat lines (seat
    // @1, unused by RA's shape, takes RN's fingerprint) and "letter B:
    // matched", "letter D: matched".
    let rn = rn();
    let ra = ra(&rn);
    let cmd = at28_command(&ra);
    let mut want = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,D",
    ]);
    want.extend(ra.strings.iter().cloned());
    want.extend(["--card".to_owned(), rn.value()]);
    assert_eq!(cmd, want, "RA's AT28 command");
    let o = mr_with(&cmd, &fx_stdin(FX_1));
````

#### Edit R54: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RS: AT28 with "letter B" (D's seat is seed-replaced), `<RS's
    // strings> --card <RN's strings>`, before "1. Engrave this successor …";
    // run with FX1: exit 0, "letter B: matched", "letter D: replaced on this
    // card". RRm: AT28 with "any of letters B and D"; run: exit 0. RBR, J1's
    // A and J1's S: no line beginning "before you engrave this card".
    let rn = rn();
    let chain = format!("--card {}", printed_value(&rn));
    let rs = rs(&rn);
    assert_eq!(
        line_before(&rs, ENGRAVE_SUCCESSOR),
        at28_text("letter B", &rs, &chain)
    );
    let o = mr_with(&at28_command(&rs), &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    has_line(&out(&o), "letter D: replaced on this card");
    let rrm = rrm(&rn);
    assert_eq!(
        line_before(&rrm, ENGRAVE_SUCCESSOR),
        at28_text("any of letters B and D", &rrm, &chain)
    );
    let o = mr_with(&at28_command(&rrm), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    // TRACE: RS: AT28 naming root 1 with `--letters B` (D's seat is
    // seed-replaced, so D is not on the card) and `<RS's strings> --card
    // <RN's strings>`, before "1. Engrave this successor …"; run with FX1:
    // exit 0, "letter B: matched", no "replaced on this card" (AT27 cannot
    // print in it). RRm: AT28 with `--letters B,D`; run: exit 0. RBR, J1's A
    // and J1's S: no line beginning "before you engrave this card".
    let rn = rn();
    let rs = rs(&rn);
    let at28 = line_before(&rs, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28_one_root(&[k_root_command(1, "B", &k_at28_tail(&rs, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    let o = mr_with(&cmds[0], &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    lacks(&out(&o), "replaced on this card");
    let rrm = rrm(&rn);
    let at28 = line_before(&rrm, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28_one_root(&[k_root_command(1, "B,D", &k_at28_tail(&rrm, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
````

#### Edit R55: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // "1. Engrave this successor …", AT28 with "any of letters B and D" and
    // `<RSp's strings> --card <RN's strings>`; that command, stdin FX1: exit
    // 0, "letter B: matched", "letter D: matched"; Alice's kit notes end with
    // the rehearsal line ("… any of letters B and D ("), Bob's has none;
    // run with MR1_CARD = RSp's strings, stdin FX1: exit 0.
````

````
    // "1. Engrave this successor …", AT28 naming root 1 with `--letters
    // B,D` and `<RSp's strings> --card <RN's strings>`; that command, stdin
    // FX1: exit 0, "letter B: matched", "letter D: matched"; Alice's kit
    // notes end with the successor's rehearsal line naming root 1 with
    // `--letters B,D` (then AT72 and AT73), Bob's has none; run with
    // MR1_CARD = RSp's strings, stdin FX1: exit 0.
````

#### Edit R56: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    assert_eq!(
        line_before(&rsp, ENGRAVE_SUCCESSOR),
        at28_text(
            "any of letters B and D",
            &rsp,
            &format!("--card {}", printed_value(&rn))
        )
    );
    let o = mr_with(&at28_command(&rsp), &fx_stdin(FX_1));
````

````
    let at28 = line_before(&rsp, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28_one_root(&[k_root_command(1, "B,D", &k_at28_tail(&rsp, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    let o = mr_with(&cmds[0], &fx_stdin(FX_1));
````

#### Edit R57: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B and D (",
    );
    assert_eq!(last, rehearsal_text("any of letters B and D"));
    assert!(
        !rsp.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rsp.stdout
    );
    let o = mr_with(&rehearsal_command(&last, &rsp), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    assert_eq!(last, k_rehearsal(&[k_root_command(1, "B,D", "MR1_CARD")]));
    assert!(
        !rsp.notes("bob")
            .iter()
            .any(|l| l.starts_with(K_REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rsp.stdout
    );
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 1);
    let cmd = fill(&cmds[0], &[("MR1_CARD", rsp.strings.clone())]);
    exit(&mr_with(&cmd, &fx_stdin(FX_1)), 0);
````

#### Edit R58: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RSA's AT28 command `mr child --check --network testnet <RSA's
    // strings> --card <RS's strings> --card <RN's strings>`, stdin FX1: exit
    // 0, "letter B: matched", "letter D: replaced on this card", not "letter
    // D is on no seat of this card"; without the two `--card`: the same;
    // RA's AT28 command unchanged.
````

````
    // TRACE: RSA's AT28 command is `mr child --check --network testnet
    // --letters B <RSA's strings> --card <RS's strings> --card <RN's
    // strings>` (W-14 stage 1: D is on no seat of RSA, so not in
    // `--letters`); stdin FX1: exit 0, "letter B: matched", no "replaced on
    // this card". The addendum clause: that command without `--letters B`:
    // exit 0, "letter B: matched", "letter D: replaced on this card", not
    // "letter D is on no seat of this card"; without the two `--card` too:
    // the same. RA's AT28 command: "letter D: matched", no "replaced".
````

#### Edit R59: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    let mut bare = s(&["child", "--check", "--network", "testnet"]);
    bare.extend(rsa.strings.iter().cloned());
    let mut want = bare.clone();
````

````
    let mut want = s(&["child", "--check", "--network", "testnet", "--letters", "B"]);
    want.extend(rsa.strings.iter().cloned());
````

#### Edit R60: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    for c in [cmd, bare] {
````

````
    let o = mr_with(&cmd, &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    lacks(&out(&o), "replaced on this card");
    let unfiltered = drop_flag(cmd, "--letters", 1);
    let mut bare = s(&["child", "--check", "--network", "testnet"]);
    bare.extend(rsa.strings.iter().cloned());
    for c in [unfiltered, bare] {
````

#### Edit R61: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RS: Alice's kit notes (creator:B) end with the rehearsal line
    // ("letter B"); Bob's (heir:H) has none; RA's and RBR's kits have none
    // of this form (RBR prints today's first-card line for its root 1); run
    // with MR1_CARD = RS's strings, stdin FX1: exit 0.
````

````
    // TRACE (W-14 stage 1: one command per root plate): RS: Alice's kit
    // notes (creator:B) end with the rehearsal line "rehearse yearly, on
    // the offline computer, each root plate named here in turn, … with root
    // 1's plate, `mr child --check --network testnet --letters B
    // MR1_CARD`; …" (then AT72 and AT73); Bob's (heir:H) has none; RA's and
    // RBR's kits have none of this form (RBR prints today's first-card line
    // for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0.
````

#### Edit R62: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    assert!(
        last.starts_with("rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 "),
        "{last}"
    );
    assert_eq!(last, rehearsal_text("letter B"));
    assert!(
        !rs.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
````

````
    assert_eq!(last, k_rehearsal(&[k_root_command(1, "B", "MR1_CARD")]));
    assert!(
        !rs.notes("bob")
            .iter()
            .any(|l| l.starts_with(K_REHEARSAL_HEAD)),
````

#### Edit R63: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
                .any(|l| l.trim_start().starts_with(REHEARSAL_HEAD)),
````

````
                .any(|l| l.trim_start().starts_with(K_REHEARSAL_HEAD)),
````

#### Edit R64: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing root 1's plate (its ms1 string) at its prompt"
````

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet --letters E,F MR1_CARD`, typing root 1's plate (its ms1 string) at its prompt"
````

#### Edit R65: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    let o = mr_with(&rehearsal_command(&last, &rs), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 1);
    let cmd = fill(&cmds[0], &[("MR1_CARD", rs.strings.clone())]);
    exit(&mr_with(&cmd, &fx_stdin(FX_1)), 0);
````

#### Edit R66: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RJS: AT28 with "any of letters C, D, E, F, G and H" and `<RJS's
    // strings> --card <RJ's strings>`; that command with FX3: exit 0, B
    // replaced, C, D, G, H matched; with FX4: exit 0, E, F matched; Alice's
    // notes end with the rehearsal line ("… any of letters C, D, E, F, G and
    // H ("); run with MR1_CARD RJS's strings, FX3 and FX4: each exit 0.
    let rj = rj();
    let rjs = rjs(&rj);
    let letters = "any of letters C, D, E, F, G and H";
    assert_eq!(
        line_before(&rjs, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    let t = out(&o);
    has_line(&t, "letter B: replaced on this card");
    for l in ["C", "D", "G", "H"] {
        has_line(&t, &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
````

````
    // TRACE (W-14 stage 1): RJS's command with `--root-letters
    // 1:B,C,D,G,H --root-letters 2:E,F` (RJ's later-card line's values) in
    // place of its own: exit 0; AT28 names root 1 with `--letters C,D,G,H`
    // (B's seat is seed-replaced) and root 2 with `--letters E,F`, each
    // `<its strings> --card <RJ's strings>`; (run what you print) root 1's
    // command with FX3: exit 0, C, D, G, H matched, no "replaced on this
    // card"; root 2's with FX4: exit 0, E, F matched; Alice's notes end with
    // the rehearsal line naming both roots (then AT72 and AT73); run each
    // with MR1_CARD its strings and its plate: exit 0.
    let rj = rj();
    let a = crate::w14s1_common::with_root_letters(&rjs_args(&rj, &[]), &["1:B,C,D,G,H", "2:E,F"]);
    let rjs = create_in(&a, "");
    let tail = k_at28_tail(&rjs, &[&rj]);
    let at28 = line_before(&rjs, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[
            k_root_command(1, "C,D,G,H", &tail),
            k_root_command(2, "E,F", &tail),
        ])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 2);
    let o = mr_with(&cmds[0], &fx_stdin(FX_3));
    exit(&o, 0);
    let t = out(&o);
    for l in ["C", "D", "G", "H"] {
        has_line(&t, &format!("letter {l}: matched"));
    }
    lacks(&t, "replaced on this card");
    let o = mr_with(&cmds[1], &fx_stdin(FX_4));
````

#### Edit R67: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    for r in [FX_3, FX_4] {
        let o = mr_with(&rehearsal_command(&last, &rjs), &fx_stdin(r));
        exit(&o, 0);
````

````
    assert_eq!(
        last,
        k_rehearsal(&[
            k_root_command(1, "C,D,G,H", "MR1_CARD"),
            k_root_command(2, "E,F", "MR1_CARD"),
        ])
    );
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 2);
    for (c, r) in cmds.iter().zip([FX_3, FX_4]) {
        let cmd = fill(c, &[("MR1_CARD", rjs.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(r)), 0);
````

#### Edit R68: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RJS2: AT28 with "any of letters B, C, D, G and H" (root 2's
    // plate not named) and `<RJS2's strings> --card <RJ's strings>`; with
    // FX3: exit 0, B, C, D, G, H matched; with FX4: exit 1, E and F replaced,
    // no line ending ": matched", no T23, no "is on no seat of this card";
    // Alice's notes end with the rehearsal line ("… any of letters B, C, D,
    // G and H ("); run with MR1_CARD RJS2's strings, FX3: exit 0.
    let rj = rj();
    let rjs2 = rjs2(&rj);
    let letters = "any of letters B, C, D, G and H";
    assert_eq!(
        line_before(&rjs2, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs2, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs2);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    for l in ["B", "C", "D", "G", "H"] {
        has_line(&out(&o), &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
    exit(&o, 1);
    let t = out(&o);
    has_line(&t, "letter E: replaced on this card");
    has_line(&t, "letter F: replaced on this card");
    assert!(
        !t.lines().any(|l| l.ends_with(": matched")),
        "no letter matched:\n{t}"
    );
    lacks(&all(&o), T23);
    lacks(&all(&o), "is on no seat of this card");
    let notes = rjs2.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B, C, D, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    let o = mr_with(&rehearsal_command(&last, &rjs2), &fx_stdin(FX_3));
    exit(&o, 0);
````

````
    // TRACE (W-14 stage 1): RJS2 (its bare `--root-letters B,C,D,E,F,G,H`),
    // and RJS2's command with `--root-letters 1:B,C,D,G,H --root-letters
    // 2:E,F` in place of it: exit 0; RJS2's AT28 has the one-root clause
    // and the per-root run's has none (errata E59 item 7), each naming root
    // 1 alone, `--letters B,C,D,G,H` (E and F are seed-replaced, so root 2
    // has no letter on the card and is not named), `<its strings> --card
    // <RJ's strings>`; (run
    // what you print) with FX3: exit 0, B, C, D, G, H matched; (why root 2
    // is not named) the same command with `--letters E,F`, stdin FX4: exit
    // 1, "letter E: replaced on this card" and "letter F: replaced on this
    // card", no line ending ": matched", no T23 and no "is on no seat of this
    // card" (AT27); Alice's notes end with the rehearsal line naming root 1
    // alone, `--letters B,C,D,G,H` (then AT72 and AT73); run with MR1_CARD
    // its strings, stdin FX3: exit 0.
    let rj = rj();
    let per_root =
        crate::w14s1_common::with_root_letters(&rjs2_args(&rj, &[]), &["1:B,C,D,G,H", "2:E,F"]);
    for (name, rjs2, one_root) in [
        ("RJS2", rjs2(&rj), true),
        ("RJS2 per root", create_in(&per_root, ""), false),
    ] {
        let at28 = line_before(&rjs2, ENGRAVE_SUCCESSOR);
        let cmds = [k_root_command(1, "B,C,D,G,H", &k_at28_tail(&rjs2, &[&rj]))];
        let want = if one_root {
            k_at28_one_root(&cmds)
        } else {
            k_at28(&cmds)
        };
        assert_eq!(at28, want, "{name}");
        let cmds = k_child_commands(&at28);
        assert_eq!(cmds.len(), 1, "{name}");
        let o = mr_with(&cmds[0], &fx_stdin(FX_3));
        exit(&o, 0);
        for l in ["B", "C", "D", "G", "H"] {
            has_line(&out(&o), &format!("letter {l}: matched"));
        }
        let root2 = swap(cmds[0].clone(), "B,C,D,G,H", "E,F");
        let o = mr_with(&root2, &fx_stdin(FX_4));
        exit(&o, 1);
        let t = out(&o);
        has_line(&t, "letter E: replaced on this card");
        has_line(&t, "letter F: replaced on this card");
        assert!(
            !t.lines().any(|l| l.ends_with(": matched")),
            "{name}: no letter matched:\n{t}"
        );
        lacks(&all(&o), T23);
        lacks(&all(&o), "is on no seat of this card");
        let notes = rjs2.notes("alice");
        // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
        // rehearsal line, last.
        assert_eq!(
            notes[notes.len() - 2..],
            [
                "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
                "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
            ],
            "{name}: Alice's notes end with AT72 and AT73"
        );
        let last = notes[notes.len() - 3].clone();
        assert_eq!(
            last,
            k_rehearsal(&[k_root_command(1, "B,C,D,G,H", "MR1_CARD")]),
            "{name}"
        );
        let cmds = k_child_commands(&last);
        assert_eq!(cmds.len(), 1, "{name}");
        let cmd = fill(&cmds[0], &[("MR1_CARD", rjs2.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(FX_3)), 0);
    }
````

#### Edit R69: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // offline computer: `mr child --check --network testnet MR1_CARD`,
    // typing in turn".
````

````
    // offline computer, each root plate named here in turn" (the
    // successor's root rehearsal line, W-14 stage 1).
````

#### Edit R70: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn"
````

````
            "rehearse yearly, on the offline computer, each root plate named here in turn"
````

#### Edit R71: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````

// ---- section S's rows: AT47, the successor command -------------------------
````

````
use std::process::Output;

// ---- section S's rows: AT47, the successor command -------------------------

/// `fj3_common::s_is_at47_line` with AT47's stage-1 line 10
/// ([`S_LINE10_LIT`]) counted as AT47's (that helper knows the fold J
/// text only).
fn s_w14_is_at47_line(l: &str) -> bool {
    s_is_at47_line(l) || l == S_LINE10_LIT
}

/// `fj3_common::s_after_next` over [`s_w14_is_at47_line`].
fn s_w14_after_next(o: &Output) -> Vec<String> {
    let ls = out_lines(o);
    let at: Vec<usize> = (0..ls.len()).filter(|&k| ls[k] == "next:").collect();
    assert_eq!(at.len(), 1, "one \"next:\" line in:\n{}", out(o));
    ls[at[0] + 1..]
        .iter()
        .take_while(|l| s_w14_is_at47_line(l))
        .cloned()
        .collect()
}

/// `fj3_common::s_block_is` over [`s_w14_after_next`].
fn s_w14_block_is(o: &Output, want: &[String]) {
    assert_eq!(s_w14_after_next(o), want, "AT47's lines in:\n{}", out(o));
}

use crate::w14s1_cli::S_AT47_LINE10 as S_LINE10_LIT;
````

#### Edit R72: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R73: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&n)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&n)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R74: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R75: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // No AT48 (@0 signs shape 1's B path now; step H).
````

````
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
    // No AT48 (@0 signs shape 1's B path now; step H).
````

#### Edit R76: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R77: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

````
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
}
````

#### Edit R78: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R79: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // AT40 names E (step O).
````

````
                printed_value(&hs)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
    // AT40 names E (step O).
````

#### Edit R80: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R81: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned(),
        ],
    );
    lacks(&out(&o), S_HINT_LIT);
````

````
            "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned(),
        ],
    );
    lacks(&out(&o), S_LINE10_LIT);
````

#### Edit R82: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&rn], "@0 --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&rn], "@0 --root-letters B,D --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R83: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    lacks(&out(&o), S_HINT_LIT);
````

````
    lacks(&out(&o), S_LINE10_LIT);
````

#### Edit R84: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        &at28_text("letter D", &made, &format!("--card {}", printed_value(&rn))),
````

````
        &crate::w14s1_cli::s_at28(
            &[(1, "D")],
            &made,
            &format!("--card {}", printed_value(&rn)),
        ),
````

#### Edit R85: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(
        b[0],
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(
        b[0],
````

#### Edit R86: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    s_block_is(
        &o,
        &[
````

````
    );
    s_w14_block_is(
        &o,
        &[
````

#### Edit R87: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&u)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&u)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R88: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for seat @0: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &["no letter is free for seat @0: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

#### Edit R89: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    s_block_is(&o, &[at7]);
````

````
    s_w14_block_is(&o, &[at7]);
````

#### Edit R90: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    s_block_is(
        &o,
````

````
    );
    s_w14_block_is(
        &o,
````

#### Edit R91: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = crate::fj1_common::run(&w);
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = crate::fj1_common::run(&w);
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R92: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

````
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
}
````

#### Edit R93: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R94: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            cmd("--replace @0 --keys @0=KEY --word1 @0=WORD1"),
            S_HINT_LIT.to_owned(),
        ],
````

````
            cmd("--replace @0 --keys @0=KEY --word1 @0=WORD1"),
            S_LINE10_LIT.to_owned(),
        ],
````

#### Edit R95: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
````

````
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
````

#### Edit R96: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                "--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1",
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                "--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1",
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R97: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(
````

#### Edit R98: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(
````

#### Edit R99: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R100: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&hs)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R101: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    );
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R102: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        .collect();
    s_block_is(
        &o,
````

````
        .collect();
    s_w14_block_is(
        &o,
````

#### Edit R103: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'A', "abandon", "avocado"));
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'A', "abandon", "avocado"));
````

#### Edit R104: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
````

````
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
````

#### Edit R105: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        Some(&"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters H and I, and run the same command with `--root - --root-first-card --seat-map H,I,C,E,F,G` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned()),
````

````
        Some(&"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters H and I, and run the same command with `--root - --root-first-card --seat-map H,I,C,E,F,G` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned()),
````

#### Edit R106: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R107: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            S_HINT_LIT.to_owned(),
````

````
            S_LINE10_LIT.to_owned(),
````

#### Edit R108: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &["no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

#### Edit R109: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &[format!(
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[format!(
````

#### Edit R110: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
    assert!(
````

````
    let b = s_w14_after_next(&o);
    assert!(
````

#### Edit R111: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {p} and {l1}, and run the same command with `--root - --root-first-card --seat-map {p},{l1},hot` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent {p} is then the new root's child: `create` derives it; give no seed and no records for it"
````

````
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {p} and {l1}, and run the same command with `--root - --root-first-card --seat-map {p},{l1},hot` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent {p} is then the new root's child: `create` derives it; give no seed and no records for it"
````

#### Edit R112: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
````

````
    let b = s_w14_after_next(&o);
````

#### Edit R113: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    s_block_is(
````

````
    s_w14_block_is(
````

#### Edit R114: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone",
````

````
        "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone",
````

#### Edit R115: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
````

````
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
````

#### Edit R116: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

````
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

#### Edit R117: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
use crate::fj1_common::*;
````

````
use crate::fj1_common::*;
use crate::fj1_guard::{
    g_later_card_head, g_once, g_root_rehearsal_base, g_root_rehearsal_head,
    g_successor_rehearsal_head, g_t8_base, g_t8_head,
};
````

#### Edit R118: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
````

````
}

/// W-14 stage 1: RS's successor root rehearsal line before stage 1 (fold
/// J's), as the base prints it: RS (`fj2_common::rs_args`, `--root-letters
/// B,D`, @1 replaced) keeps RN's root seat B.
const G_RS_REHEARSAL_BASE: &str = "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down";

/// W-14 stage 1 (spec §11.1 items 3 and 5): golden output `name`'s
/// stripped text `text` with stage 1's lines put back to the base's, each
/// head line asserted once. `run/rn` (RN, root 1 making B and D on
/// testnet): T8 and the root rehearsal line name `--letters B,D`, and the
/// later-card line is stage 1's, not J2's. `run/rs` (RS, a later card given
/// `--root-letters B,D`): the later-card line is inserted right after the
/// block table and right before the successor's root rehearsal line, which
/// is stage 1's (root 1's plate, `--letters B`). Every other output as is.
fn g_unstage1(name: &str, text: &str) -> String {
    let mut ls: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let what = format!("{name}: head");
    match name {
        "run/rn" => {
            for (base, head) in [
                (g_t8_base(1, "testnet"), g_t8_head(1, "testnet", "B,D")),
                (
                    g_root_rehearsal_base(1, "testnet"),
                    g_root_rehearsal_head(1, "testnet", "B,D"),
                ),
                (new_later_card_line("B,D"), g_later_card_head(&["B,D"])),
            ] {
                let at = g_once(&ls, &head, &what);
                ls[at] = base;
            }
        }
        "run/rs" => {
            let at = g_once(&ls, &g_later_card_head(&["B,D"]), &what);
            assert!(
                at > 0 && ls[at - 1].starts_with("P: "),
                "{name}: the later-card line right after the block table"
            );
            assert_eq!(
                ls.get(at + 1),
                Some(&g_successor_rehearsal_head("testnet", &[(1, "B")])),
                "{name}: the successor's root rehearsal line right after the later-card line"
            );
            ls.remove(at);
            ls[at] = G_RS_REHEARSAL_BASE.to_owned();
        }
        _ => {}
    }
    ls.join("\n")
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
````

#### Edit R119: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
    // kit's, naming the creator), in that order.
````

````
    // kit's, naming the creator), in that order. W-14 stage 1 (spec §11.1
    // items 3 and 5): `run/rn`'s and `run/rs`'s stage-1 lines are put back
    // to the base's before the hash (`g_unstage1`).
````

#### Edit R120: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
            k_sha(stripped),
````

````
            k_sha(&g_unstage1(name, stripped)),
````

#### Edit R121: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "--root-letters <L,…>",
````

````
        "--root-letters <[N:]L,…>",
````

#### Edit R122: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    holds(&err(&o), "error: invalid value for '--root-letters <L,…>'");
````

````
    holds(
        &err(&o),
        "error: invalid value for '--root-letters <[N:]L,…>'",
    );
````

#### Edit R123: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    let text = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";
````

````
    let text = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";
````

#### Edit R124: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R125: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "`--root-letters`: letter E fills no seat of the cards given (their letters: B, D and {y0}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if E is in them, give every card of this set with `--card`, retired cards included"
````

````
            "`--root-letters`: letter E fills no seat of the cards given (their letters: B, D and {y0}); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if E is in them, give every card of this set with `--card`, retired cards included"
````

#### Edit R126: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B, D, G and J); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B, D, G and J); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R127: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if G is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if G is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R128: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
        ],
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
        ],
````

#### Edit R129: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
````

````
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
````

#### Edit R130: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    // Run what you print: the clause's "adding `--root-letters`", filled
    // with RN's root letters, B,D.
    let line = g_line(&o, "seat @1 (letter D): counted as gone: ");
    let flag = g_words_of(&line, "--root-letters", 0);
    assert_eq!(flag, s(&["--root-letters"]), "the clause's flag");
    let mut again = args.clone();
    again.extend(flag);
    again.push("B,D".to_owned());
````

````
    // Run what you print: the clause names the `--root-letters` values of
    // the line "later cards …" in the kit notes of this set's newest card
    // (RN), as printed; added as RN's creator kit prints them (B,D).
    let line = g_line(&o, "seat @1 (letter D): counted as gone: ");
    holds(
        &line,
        "run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed;",
    );
    let flags = crate::w14s1_cli::v_later_root_letters(&rn);
    assert_eq!(flags, s(&["--root-letters", "B,D"]));
    let mut again = args.clone();
    again.extend(flags);
````

#### Edit R131: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
````

#### Edit R132: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
        ],
````

````
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
        ],
````

#### Edit R133: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
````

#### Edit R134: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone",
````

````
            "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone",
````

#### Edit R135: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

#### Edit R136: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone",
````

````
            "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone",
````

#### Edit R137: `crates/mr-cli/tests/fj3_pages.rs` (replace)

````
    // Run what you print (r1 N3): AT66's partial command on RN, AT33 and
    // AT34 completing it, in step 4's then step 5's order.
    let destroyed = backticked_command(paras[1], "--destroyed");
    assert_eq!(destroyed, "--destroyed root");
    let rn = rn();
    let mut a = rn.strings.clone();
    a.extend(destroyed.split(' ').map(str::to_owned));
    let o = los(&a);
````

````
    // Run what you print (r1 N3): AT66's partial command, `mr
    // lost-or-stolen` with every card in the kit (RN's strings) and
    // `--destroyed root`, both taken from the page, on testnet at the tip;
    // AT33 and AT34 completing it, in step 4's then step 5's order.
    let stem = backticked_command(paras[1], "mr lost-or-stolen");
    assert_eq!(stem, "mr lost-or-stolen");
    let destroyed = backticked_command(paras[1], "--destroyed");
    assert_eq!(destroyed, "--destroyed root");
    let rn = rn();
    let mut a: Vec<String> = shell_words(&stem).into_iter().skip(1).collect();
    a.extend(rn.strings.iter().cloned());
    a.extend(shell_words(&destroyed));
    a.extend(s(&["--network", "testnet"]));
    a.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run(&a);
````

#### Edit R138: `crates/mr-cli/tests/fj3_pages.rs` (replace)

````
    let o = los(&a);
    exit(&o, 2);
    assert_eq!(
        err(&o),
        "mr: `root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made\n"
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // AT34's remedy, `--root-letters B,C,D`, with RN's letters B,D.
    let letters = backticked_command(&err(&o), "--root-letters ");
    assert_eq!(letters, "--root-letters B,C,D");
    a.extend(s(&["--root-letters", "B,D"]));
    let o = los(&a);
````

````
    let o = run(&a);
    exit(&o, 2);
    assert_eq!(
        err(&o),
        "mr: `root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made\n"
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // AT34's remedy: the `--root-letters` values of RN's later-card line
    // (RN is this set's newest card), as printed.
    let letters = crate::w14s1_cli::v_later_root_letters(&rn);
    assert_eq!(letters, s(&["--root-letters", "B,D"]));
    a.extend(letters);
    let o = run(&a);
````

#### Edit R139: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
//! card whose shape 1 ends after shape 0. Signet, FX1's children B and D.
````

````
//! card whose shape 1 ends after shape 0. Signet, FX1's children B and D.
//!
//! The shape ids (`4106fefc`, `543232c7`, `118cb4b1`) and card ids
//! (`da91efef`, `7f7b2c28`) derive from FX1's D, so walk 2b (W-14 stage 1)
//! moved them; the spec prints none of them: each was measured on the stage
//! 1 code from these tests' own `export` output.
````

#### Edit R140: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "member (3, 0): chain 110, receive chain; shape 1 (id 9691750c)",
````

````
        "member (3, 0): chain 110, receive chain; shape 1 (id 4106fefc)",
````

#### Edit R141: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "member (0, 0) [card 384934d3]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 7f0a0b98)",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680 (≈ 2037-05-10); shape 1 (id 9691750c)",
        "member (7, 0) [card 384934d3]: chain 254, change chain 255; @0 any time; @1 from height 1,627,920 (≈ 2040-12-14); shape 1 (id 9691750c)",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "member (0, 0) [card da91efef]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 543232c7)",
        "member (3, 0) [card da91efef]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680 (≈ 2037-05-10); shape 1 (id 4106fefc)",
        "member (7, 0) [card da91efef]: chain 254, change chain 255; @0 any time; @1 from height 1,627,920 (≈ 2040-12-14); shape 1 (id 4106fefc)",
````

#### Edit R142: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0",
        "shape 1 (id 9691750c): epochs 3 … 3; deadlines from height 1,417,680 to height 1,417,680",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680; shape 1 (id 9691750c)",
````

````
        "shape 0 (id 543232c7): not scanned: this shape has no epoch axis, so its only epoch is 0",
        "shape 1 (id 4106fefc): epochs 3 … 3; deadlines from height 1,417,680 to height 1,417,680",
        "member (3, 0) [card da91efef]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680; shape 1 (id 4106fefc)",
````

#### Edit R143: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 5; deadlines from height 1,260,000 to height 1,522,800",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 5; deadlines from height 1,260,000 to height 1,522,800",
````

#### Edit R144: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 9488; deadlines from height 1,260,000 to height 499,949,280",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 9488; deadlines from height 1,260,000 to height 499,949,280",
````

#### Edit R145: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "shape 1 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
````

````
        "shape 0 (id 4106fefc): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "shape 1 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
````

#### Edit R146: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): not scanned: its last valid epoch is 9488",
        "shape 1 (id 3b0fe7d7): epochs 9489 … 9489; deadlines from height 250,630,920 to height 250,630,920",
        "member (9489, 0) [card 19236d1b]: chain 341606, change chain 341607; @0 any time; @1 from height 250,630,920; shape 1 (id 3b0fe7d7)",
````

````
        "shape 0 (id 4106fefc): not scanned: its last valid epoch is 9488",
        "shape 1 (id 118cb4b1): epochs 9489 … 9489; deadlines from height 250,630,920 to height 250,630,920",
        "member (9489, 0) [card 7f7b2c28]: chain 341606, change chain 341607; @0 any time; @1 from height 250,630,920; shape 1 (id 118cb4b1)",
````

#### Edit R147: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): epochs 9486 … 9488; deadlines from height 499,844,160 to height 499,949,280",
        "shape 1 (id 3b0fe7d7): epochs 9486 … 9492; deadlines from height 250,552,080 to height 250,709,760",
````

````
        "shape 0 (id 4106fefc): epochs 9486 … 9488; deadlines from height 499,844,160 to height 499,949,280",
        "shape 1 (id 118cb4b1): epochs 9486 … 9492; deadlines from height 250,552,080 to height 250,709,760",
````

#### Edit R148: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 1 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0",
````

````
        "shape 1 (id 543232c7): not scanned: this shape has no epoch axis, so its only epoch is 0",
````

#### Edit R149: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````
        ("create/rootrun.rs", "--sibling"),
````

````
        ("create/rootrun.rs", "--sibling"),
        // W-14 stage 1 (spec §5e *Root-made seats: `--root-letters`*,
        // refusals 1 to 4 of the values read together,
        // `mr_codec::chain_text::root_letters`): found by the first literal
        // after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
        // W-14 stage 1 (spec §5e *`--grown none`*: "Given twice or more:
        // usage", `mr_codec::chain_text::GROWN_TWICE`): found by the first
        // literal after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
````

#### Edit R150: `crates/mr-cli/tests/m13a_create_core.rs` (replace)

````
    let o = oh().with(&["--horizon", "32"]).run();
    code(&o, 1);
    has(&o, "11 … 31 years");
    // 11 prints the heir's scan.
    let o = oh().with(&["--horizon", "11"]).run();
    ok(&o);
    has(&o, "horizon: 11 years: the heir's default scan covers");
````

````
    // W-14 stage 1: the field holds 11 … 63 (spec §7 `create`, §3
    // *Horizon*), so 32 is taken and 64 is refused.
    let o = oh().with(&["--horizon", "64"]).run();
    code(&o, 1);
    has(
        &o,
        "`--horizon 64`: the horizon field holds 11 … 63 years (§3)",
    );
    // 11 and 32 print the heir's scan.
    for y in ["11", "32"] {
        let o = oh().with(&["--horizon", y]).run();
        ok(&o);
        has(
            &o,
            &format!("horizon: {y} years: the heir's default scan covers"),
        );
    }
````

#### Edit R151: `crates/mr-cli/tests/w14s1_cli.rs` (append)

````
//! W-14 stage 1's CLI rows (TRACE section "W-14, stage 1: derivation and
//! record grammar (spec)"; plan `design/PLAN_build_w14-stage1.md`). Each
//! test is named as its TRACE row; fixtures are `w14s1_common`'s,
//! `fj2_common`'s, `fj1_common`'s and `root_fixtures`'.

#![allow(unused_imports)]

use crate::w14s1_common;

// ---- section A ----

/// Words of every line of `t` that is a 24-word phrase, each with the line
/// after it (the words block `mr child` prints for one letter: the words,
/// then their passphrase line).
fn a_word_blocks(t: &str) -> Vec<String> {
    let ls: Vec<&str> = t.lines().collect();
    ls.iter()
        .enumerate()
        .filter(|(_, l)| {
            let w: Vec<&str> = l.split(' ').collect();
            w.len() == 24 && w.iter().all(|x| x.chars().all(|c| c.is_ascii_lowercase()))
        })
        .map(|(i, l)| format!("{l}\n{}", ls.get(i + 1).copied().unwrap_or("")))
        .collect()
}

/// The first index from `BASE(1)` (testnet) whose BIP-85 24-word child of
/// the root `words` (no passphrase) has `letter`, by a scan of BIP-85 L117
/// (`bip85::bip39_entropy`), not through `grown`.
fn a_testnet_index(words: &str, letter: char) -> u32 {
    let e = mr_codec::root::read_root(1, words).expect("a fixture root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    let l = letter as u8 - b'A';
    (mr_codec::root::base(1)..)
        .find(|&i| {
            mr_codec::seeds::letter_of(&mr_codec::bip85::bip39_entropy(&x, 24, i).unwrap()) == l
        })
        .unwrap()
}

/// The words of the BIP-85 24-word child at `index` of the root `words`.
fn a_child_words(words: &str, index: u32) -> String {
    let e = mr_codec::root::read_root(1, words).expect("a fixture root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    let ent = mr_codec::bip85::bip39_entropy(&x, 24, index).unwrap();
    mr_codec::seeds::Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &ent, "")
        .unwrap()
        .words_text()
        .to_string()
}

/// Whitespace runs made one space.
fn a_squeeze(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn w14s1_child_walk2b_indexes() {
    // TRACE: R3 with FX3, `mr child --check --network testnet --letters
    // B,C,D,G,H MR1_CARD`: exit 0, each seat's line names its walk 2b
    // index; RN with FX1, `--letters B,D`: D at 274131.
    use crate::fj1_common::{exit, has_line, out, s};
    use crate::fj2_common::{FX_1, FX_3, fx_stdin, mr_with, rn};
    let r3 = w14s1_common::r3();
    let mut a = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,C,D,G,H",
    ]);
    a.extend(r3.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_3));
    exit(&o, 0);
    for (seat, l, i) in [
        (0, 'B', 274144),
        (1, 'C', 274195),
        (3, 'D', 274127),
        (5, 'H', 274125),
        (6, 'G', 274138),
    ] {
        // Each index the first from BASE(1) with its letter.
        assert_eq!(a_testnet_index(FX_3.words, l), i, "FX3 {l}");
        has_line(
            &out(&o),
            &format!("seat @{seat} letter {l}: child of this root at index {i}: matches"),
        );
    }
    let rn = rn();
    let mut a = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,D",
    ]);
    a.extend(rn.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_1));
    exit(&o, 0);
    assert_eq!(a_testnet_index(FX_1.words, 'D'), 274131);
    has_line(
        &out(&o),
        "seat @1 letter D: child of this root at index 274131: matches",
    );
}

#[test]
fn w14s1_child_letters_d_alone_same_d() {
    // TRACE: FX1, no card: `mr child --network testnet --letters D` prints
    // exactly the words block that `--letters B,D` prints second, and
    // `--letters B` the one it prints first (spec §5c *Walk 2b*: "so mr
    // child --letters D gives the same D as a run over every mask letter").
    use crate::fj1_common::{err, exit, s};
    use crate::fj2_common::{FX_1, fx_stdin, mr_with};
    let blocks = |letters: &str| {
        let o = mr_with(
            &s(&["child", "--network", "testnet", "--letters", letters]),
            &fx_stdin(FX_1),
        );
        exit(&o, 0);
        a_word_blocks(&err(&o))
    };
    let bd = blocks("B,D");
    assert_eq!(bd.len(), 2, "{bd:?}");
    assert_ne!(bd[0], bd[1]);
    assert_eq!(blocks("D"), vec![bd[1].clone()]);
    assert_eq!(blocks("B"), vec![bd[0].clone()]);
    // D's words are FX1's BIP-85 child at D's first index from BASE(1)
    // (274131), computed here without `grown`.
    let d = a_testnet_index(FX_1.words, 'D');
    assert_eq!(d, 274131);
    assert!(
        bd[1].starts_with(&format!("{}\n", a_child_words(FX_1.words, d))),
        "{}",
        bd[1]
    );
}

#[test]
fn w14s1_create_horizon_range() {
    // TRACE: spec §7 `create` *Horizon*: "the horizon field holds 11 … 63
    // years (§3)".
    use crate::fj1_common::{all, create_output, err, exit, n_args, out};
    use crate::m13a_common::{Cr, OH, minted};
    use crate::m13b_common::{Up, minted_card};
    use mr_codec::Network;
    let oh = || Cr::new(OH).with(&["--delta-blocks", "52560"]);
    let set31 = minted(&oh().with(&["--horizon", "31"]).run(), Network::Testnet).set_id();
    for y in ["32", "63"] {
        let o = oh().with(&["--horizon", y]).run();
        exit(&o, 0);
        assert!(
            out(&o).contains(&format!(
                "horizon: {y} years: the heir's default scan covers"
            )),
            "{}",
            all(&o)
        );
        let c = minted(&o, Network::Testnet);
        assert_eq!(c.header.horizon, Some(y.parse().unwrap()));
        assert_eq!(c.set_id(), set31, "{y}: the set id of `--horizon 31`");
    }
    let range = "mr: `--horizon 64`: the horizon field holds 11 … 63 years (§3)";
    let o = oh().with(&["--horizon", "64"]).run();
    exit(&o, 1);
    assert!(err(&o).contains(range), "{}", err(&o));
    // 10: today's text (`m13a_create_horizon_lt11_refused`'s).
    let o = oh().with(&["--horizon", "10"]).run();
    exit(&o, 1);
    assert!(
        err(&o).contains(
            "the horizon is at least 11 years; 10 is the default and is written by omitting the field"
        ),
        "{}",
        err(&o)
    );
    // N (no epoch axis) with `--horizon 32`.
    let o = create_output(&n_args(&["--horizon", "32"]));
    exit(&o, 1);
    assert!(
        err(&o).contains("mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"),
        "{}",
        err(&o)
    );
    // `upgrade` (`m13b_upgrade_flag_horizon`'s run) with `--horizon 64`.
    let mut u = Up::new(crate::m13b_common::OH);
    u.axis = vec!["--delta-blocks".into(), "52560".into()];
    let ok = u.clone().with(&["--horizon", "12"]).run();
    exit(&ok, 0);
    assert_eq!(minted_card(&ok, Network::Testnet).header.horizon, Some(12));
    let o = u.with(&["--horizon", "64"]).run();
    exit(&o, 1);
    assert!(err(&o).contains(range), "{}", err(&o));
}

#[test]
fn w14s1_flag_horizon_help() {
    // TRACE (flag row): `create --help` and `upgrade --help`, both forms,
    // print §7's help for `--horizon <years>`.
    use crate::fj1_common::{exit, out, run, s};
    let want = "--horizon <years> The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field)";
    for verb in ["create", "upgrade"] {
        for flag in ["--help", "-h"] {
            let o = run(&s(&[verb, flag]));
            exit(&o, 0);
            assert_eq!(
                a_squeeze(&out(&o)).matches(want).count(),
                1,
                "{verb} {flag}:\n{}",
                out(&o)
            );
        }
    }
}

// ---- section C ----
// Every printed `mr child --check` names `--letters`: §7 `create` *Root
// mode: day-0 checks* (T8) and *Root mode: kits* (the rehearsal line), *Root
// mode: keys* (the "has no key" tail), and the four §5c procedures. Expected
// texts are the spec's, its line breaks joined by one space; card strings,
// plates and words are computed by the fixtures.

use crate::fj1_common as c_fj1;
use crate::fj2_common as c_fj2;
use crate::m11_common as c_m11;
use crate::m13a_common as c_m13a;
use crate::root_fixtures as c_rf;
use crate::w14s1_common as c_w14;
use std::process::Output as COutput;

/// Spec §7 `create` *Root mode: day-0 checks*: T8 of root `n` on testnet,
/// `letters` its `--letters` value (the kit notes' T8 line prints the same
/// text).
fn c_t8(n: usize, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network testnet --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        c_rf::ptr("When a day-0 check fails")
    )
}

/// Spec §7 `create` *Root mode: kits*: the root rehearsal line of root `n`
/// on testnet, `letters` as T8's, ended by the wipe line (spec §5c, `mr
/// root`).
fn c_rehearsal(n: usize, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network testnet --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down",
        c_rf::ptr("Rehearsing the root")
    )
}

/// Every backticked text of `t` that begins `start`, its whitespace
/// squeezed (a command a page wraps over lines read as one), each once.
fn c_spans(t: &str, start: &str) -> Vec<String> {
    let mut v: Vec<String> = t
        .split('`')
        .skip(1)
        .step_by(2)
        .map(c_fj2::squeezed)
        .filter(|x| x.starts_with(start))
        .collect();
    v.dedup();
    v
}

/// The one printed command of `t` that begins `start` (asserted one),
/// split as a shell splits it, its leading `mr` left out: run what you
/// print.
fn c_cmd(t: &str, start: &str) -> Vec<String> {
    let v = c_spans(t, start);
    assert_eq!(v.len(), 1, "one `{start}…` in:\n{t}");
    let mut w = c_fj1::shell_words(&v[0]);
    assert_eq!(w.remove(0), "mr", "{t}");
    w
}

/// The value after `flag` in `w`.
fn c_value_of(w: &[String], flag: &str) -> String {
    let at = w
        .iter()
        .position(|x| x == flag)
        .unwrap_or_else(|| panic!("no {flag} in {w:?}"));
    w[at + 1].clone()
}

/// Root `n`'s plate (its ms1 string), as `create` printed it on stderr
/// ("root <n>'s plate: engrave this ms1 string: …").
fn c_plate(m: &c_w14::Made, n: usize) -> String {
    let head = format!("root {n}'s plate: engrave this ms1 string:");
    m.stderr
        .lines()
        .find_map(|l| l.split_once(&head).map(|(_, x)| x.trim().to_owned()))
        .unwrap_or_else(|| panic!("no {head:?} in:\n{}", m.stderr))
}

/// The one line of `ls` that begins `prefix` and holds `part`.
fn c_line(ls: &[String], prefix: &str, part: &str) -> String {
    let v: Vec<&String> = ls
        .iter()
        .filter(|l| l.starts_with(prefix) && l.contains(part))
        .collect();
    assert_eq!(
        v.len(),
        1,
        "one line {prefix:?} … {part:?} in:\n{}",
        ls.join("\n")
    );
    v[0].clone()
}

/// The T8 line of root `n` in `ls` (a checklist or kit notes).
fn c_t8_of(ls: &[String], n: usize) -> String {
    c_line(
        ls,
        &format!("on the offline computer, with root {n} read from its plate"),
        "",
    )
}

/// The rehearsal line of root `n` in `ls` (kit notes).
fn c_rehearsal_of(ls: &[String], n: usize) -> String {
    c_line(
        ls,
        "rehearse yearly, on the offline computer:",
        &format!("typing root {n}'s plate"),
    )
}

/// Runs `mr <args>` with a root typed at its prompt (`root`: its words or
/// its ms1 string; no passphrase).
fn c_run(args: &[String], root: &str) -> COutput {
    c_m13a::run_with_stdin(args, &c_fj2::root_stdin(root))
}

/// The child `l`'s words of root `r` on testnet.
fn c_words(r: &c_rf::FixtureRoot, l: char) -> String {
    c_fj2::fxwords(r, l)
}

/// `mr procedure <name>`'s page.
fn c_page(name: &str) -> String {
    c_fj2::procedure_page(name)
}

/// Asserts the run `o` exits `code`.
#[track_caller]
fn c_exit(o: &COutput, code: i32) {
    assert_eq!(o.status.code(), Some(code), "{}", c_m11::all(o));
}

/// Asserts the run `o` checked each of `letters` ("letter <L>: matched")
/// and printed no words of `root`'s children `letters`.
#[track_caller]
fn c_matched(o: &COutput, root: &c_rf::FixtureRoot, letters: &str) {
    let all = c_m11::all(o);
    for l in letters.split(',') {
        let l = l.chars().next().expect("a letter");
        assert!(all.contains(&format!("letter {l}: matched")), "{l}:\n{all}");
        assert!(!all.contains(&c_words(root, l)), "words of {l}:\n{all}");
    }
}

#[test]
fn w14s1_t8_line_names_letters() {
    // RN: stdout's T8 line (the closing checklist) and the creator kit
    // notes' T8 line.
    let rn = c_fj2::rn();
    let c = c_fj2::checklist_of(&rn.stdout);
    let n = rn.notes("alice");
    for ls in [&c, &n] {
        assert_eq!(c_t8_of(ls, 1), c_t8(1, "B,D"));
    }
    // R3: one T8 line per root, root 1's letters ascending (its seats are
    // @0 B, @1 C, @3 D, @5 H, @6 G), root 2's E,F.
    let r3 = c_w14::r3();
    let c3 = c_fj2::checklist_of(&r3.stdout);
    let n3 = r3.notes("alice");
    for ls in [&c3, &n3] {
        assert_eq!(c_t8_of(ls, 1), c_t8(1, "B,C,D,G,H"));
        assert_eq!(c_t8_of(ls, 2), c_t8(2, "E,F"));
    }
    // Run what you print: each T8 command, MR1_CARD the card's strings, its
    // root's plate typed at its prompt.
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot, &str); 3] = [
        (&rn, 1, &c_rf::FX1, "B,D"),
        (&r3, 1, &c_rf::FX3, "B,C,D,G,H"),
        (&r3, 2, &c_rf::FX4, "E,F"),
    ];
    for (m, k, root, letters) in cases {
        let line = c_t8_of(&c_fj2::checklist_of(&m.stdout), k);
        let w = c_cmd(&line, "mr child --check");
        let args = c_fj1::fill(&w, &[("MR1_CARD", m.strings.clone())]);
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, letters);
    }
    // Root 1's command with root 2's (FX4's) plate: exit 2.
    let line = c_t8_of(&c3, 1);
    let args = c_fj1::fill(
        &c_cmd(&line, "mr child --check"),
        &[("MR1_CARD", r3.strings.clone())],
    );
    let o = c_run(&args, &c_plate(&r3, 2));
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list B"),
        "{}",
        c_m11::all(&o)
    );
}

#[test]
fn w14s1_t8_letters_rule() {
    // J4 (FX1 {B, D}; the hot seat @2 on a shape of its own): T8's
    // `--letters` is B,D: every letter of a card seat other than the hot
    // seat that root 1 makes, each once, in capitals, ascending. (No input
    // makes "other than the hot seat" fail: the hot child's letter is fresh
    // of every seat, and a mask letter is a seat's; review r4 S1 M3.)
    let j4 = c_fj2::create_in(
        &c_fj2::journey_args(c_rf::j4()),
        &c_fj2::fx_stdin(&c_rf::FX1),
    );
    let line = c_t8_of(&c_fj2::checklist_of(&j4.stdout), 1);
    assert_eq!(line, c_t8(1, "B,D"));
    let w = c_cmd(&line, "mr child --check");
    let letters = c_value_of(&w, "--letters");
    let ls: Vec<char> = letters
        .split(',')
        .map(|x| x.parse().expect("one letter"))
        .collect();
    let mut sorted = ls.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(ls, sorted, "ascending, each once: {letters}");
    assert!(ls.iter().all(|l| l.is_ascii_uppercase()), "{letters}");
    // Run what you print: J4's T8 command, its root's plate on stdin.
    let args = c_fj1::fill(&w, &[("MR1_CARD", j4.strings.clone())]);
    let o = c_run(&args, &c_plate(&j4, 1));
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX1, "B,D");
}

#[test]
fn w14s1_root_rehearsal_line_names_letters() {
    // RN's creator kit notes: the rehearsal line names `--letters B,D`;
    // R3's: one line per root with its letters.
    let rn = c_fj2::rn();
    let r3 = c_w14::r3();
    assert_eq!(c_rehearsal_of(&rn.notes("alice"), 1), c_rehearsal(1, "B,D"));
    let n3 = r3.notes("alice");
    assert_eq!(c_rehearsal_of(&n3, 1), c_rehearsal(1, "B,C,D,G,H"));
    assert_eq!(c_rehearsal_of(&n3, 2), c_rehearsal(2, "E,F"));
    // Run what you print: MR1_CARD the card's strings, the root's plate at
    // its prompt: exit 0, no words.
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot, &str); 3] = [
        (&rn, 1, &c_rf::FX1, "B,D"),
        (&r3, 1, &c_rf::FX3, "B,C,D,G,H"),
        (&r3, 2, &c_rf::FX4, "E,F"),
    ];
    for (m, k, root, letters) in cases {
        let line = c_rehearsal_of(&m.notes("alice"), k);
        let args = c_fj1::fill(
            &c_cmd(&line, "mr child --check"),
            &[("MR1_CARD", m.strings.clone())],
        );
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, letters);
    }
}

#[test]
fn w14s1_has_no_key_root_tail_letters() {
    // RN's command without @1's key: exit 1, the "has no key" refusal with
    // its root tail (spec §7 `create` *Root mode: keys*), <path> @1's
    // testnet path at round 0.
    let args: Vec<String> = c_fj2::rn_args()
        .into_iter()
        .filter(|x| !x.starts_with("@1="))
        .collect();
    let o = c_fj2::run_create(&args, &c_fj2::fx_stdin(&c_rf::FX1));
    c_exit(&o, 1);
    let p1 = c_fj1::path(1, 0);
    let tail = format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network testnet --letters D`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    let e = c_m11::err(&o);
    assert!(e.contains(&tail), "{e}");
    // Run what you print (no card), FX1 typed at its prompt: exit 0, D's
    // words only.
    let r = c_run(&c_cmd(&e, "mr child --network"), c_rf::FX1.words);
    c_exit(&r, 0);
    let all = c_m11::all(&r);
    assert!(all.contains(&c_words(&c_rf::FX1, 'D')), "{all}");
    assert!(!all.contains(&c_words(&c_rf::FX1, 'B')), "{all}");
}

#[test]
fn w14s1_proc_first_sitting_step_3() {
    // `mr procedure the-first-sitting` prints step 3 with `--letters`.
    let page = c_page("the-first-sitting");
    assert!(
        c_fj2::squeezed(&page).contains("`mr child --network NET --letters LETTERS`, LETTERS as at step 2, the root's words typed at its prompt, then the same passphrase."),
        "{page}"
    );
    // Run what you print: NET testnet, LETTERS B,D (step 2's for FX1, whose
    // mask is {B, D}), FX1 on stdin: exit 0, B's and D's words.
    let w = c_fj1::fill(
        &c_cmd(&page, "mr child --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", c_fj1::s(&["B,D"])),
        ],
    );
    let o = c_run(&w, c_rf::FX1.words);
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    for l in ['B', 'D'] {
        assert!(all.contains(&c_words(&c_rf::FX1, l)), "{l}:\n{all}");
    }
}

#[test]
fn w14s1_proc_first_sitting_step_7() {
    // The page prints step 7 and its two-root paragraph so.
    let page = c_page("the-first-sitting");
    let sq = c_fj2::squeezed(&page);
    for want in [
        "`mr child --check --network NET --letters LETTERS MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS the `--letters` of the root's T8 line there,",
        "with that root's LETTERS (its own T8 line);",
    ] {
        assert!(sq.contains(want), "{want}\n{page}");
    }
    let w = c_cmd(&page, "mr child --check --network NET");
    // Run what you print: RN's card, LETTERS from RN's T8 line; R3's two
    // roots, each with its own T8 line's LETTERS and plate: exit 0.
    let rn = c_fj2::rn();
    let r3 = c_w14::r3();
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot); 3] = [
        (&rn, 1, &c_rf::FX1),
        (&r3, 1, &c_rf::FX3),
        (&r3, 2, &c_rf::FX4),
    ];
    for (m, k, root) in cases {
        let t8 = c_t8_of(&c_fj2::checklist_of(&m.stdout), k);
        let letters = c_value_of(&c_cmd(&t8, "mr child --check"), "--letters");
        let args = c_fj1::fill(
            &w,
            &[
                ("NET", c_fj1::s(&["testnet"])),
                ("LETTERS", vec![letters.clone()]),
                ("MR1_CARD", m.strings.clone()),
            ],
        );
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, &letters);
    }
}

#[test]
fn w14s1_proc_refuses_root_step_2_2() {
    // `mr procedure when-create-refuses-a-root` prints step 2.2 so.
    let page = c_page("when-create-refuses-a-root");
    assert!(
        c_fj2::squeezed(&page).contains("run `mr child --network NET --letters LETTERS` (LETTERS as in \"The first sitting\" step 3), load its words, export again, and run `create` again."),
        "{page}"
    );
    // Run what you print as step 3's: NET testnet, LETTERS B,D, FX1: exit 0,
    // B's and D's words.
    let w = c_fj1::fill(
        &c_cmd(&page, "mr child --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", c_fj1::s(&["B,D"])),
        ],
    );
    let o = c_run(&w, c_rf::FX1.words);
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    for l in ['B', 'D'] {
        assert!(all.contains(&c_words(&c_rf::FX1, l)), "{l}:\n{all}");
    }
}

#[test]
fn w14s1_proc_restoring_two_root_plates() {
    // `mr procedure restoring-from-the-root-plate` prints it.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("To tell the plates apart, run `mr child --check --network NET --letters LETTERS MR1_CARD` with each, LETTERS the `--letters` your notes' rehearsal line gives for the root you want:"),
        "{page}"
    );
    let w = c_cmd(&page, "mr child --check --network NET");
    // Run what you print on R3: each root's LETTERS from its rehearsal line,
    // with each plate.
    let r3 = c_w14::r3();
    let n3 = r3.notes("alice");
    let run = |k: usize, plate: usize| {
        let letters = c_value_of(
            &c_cmd(&c_rehearsal_of(&n3, k), "mr child --check"),
            "--letters",
        );
        let args = c_fj1::fill(
            &w,
            &[
                ("NET", c_fj1::s(&["testnet"])),
                ("LETTERS", vec![letters]),
                ("MR1_CARD", r3.strings.clone()),
            ],
        );
        c_run(&args, &c_plate(&r3, plate))
    };
    // Root 1's LETTERS (B,C,D,G,H) with FX3: exit 0, no words.
    let o = run(1, 1);
    c_exit(&o, 0);
    assert!(
        c_m11::all(&o).contains("this root makes letters B, C, D, G and H"),
        "{}",
        c_m11::all(&o)
    );
    c_matched(&o, &c_rf::FX3, "B,C,D,G,H");
    // With FX4: exit 2.
    let o = run(1, 2);
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list B"),
        "{}",
        c_m11::all(&o)
    );
    // Root 2's (E,F) with FX4: exit 0; with FX3: exit 2.
    let o = run(2, 2);
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX4, "E,F");
    let o = run(2, 1);
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list E"),
        "{}",
        c_m11::all(&o)
    );
}

#[test]
fn w14s1_proc_restoring_own_letters_only() {
    // The page prints step 2 so.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("YOUR_LETTERS are your own root-made letters only, less every heir's, so no heir's words are printed (`mr child` prints the words of `--letters` alone)."),
        "{page}"
    );
    // RN's J11 line's command, `mr child --network testnet --letters B
    // MR1_CARD`, with FX1's plate: exit 0, B's words, none of D's.
    let rn = c_fj2::rn();
    let j11 = c_line(
        &rn.notes("alice"),
        "if every signer of yours is lost or broken: your restore line is",
        "",
    );
    let w = c_cmd(&j11, "mr child --network");
    assert_eq!(
        w,
        c_fj1::s(&[
            "child",
            "--network",
            "testnet",
            "--letters",
            "B",
            "MR1_CARD"
        ])
    );
    let args = c_fj1::fill(&w, &[("MR1_CARD", rn.strings.clone())]);
    let o = c_run(&args, &c_plate(&rn, 1));
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    assert!(all.contains(&c_words(&c_rf::FX1, 'B')), "{all}");
    assert!(!all.contains(&c_words(&c_rf::FX1, 'D')), "{all}");
}

#[test]
fn w14s1_proc_restoring_later_cards() {
    // The page's "Later cards" paragraph prints so.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("give `create` on each the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`)."),
        "{page}"
    );
    // Run what you print: RA's command with its `--root-letters B,D`
    // replaced by the flags of RN's later-card line (RN's creator kit
    // notes): exit 0, RA's card strings.
    let rn = c_fj2::rn();
    let later = c_line(
        &rn.notes("alice"),
        "later cards are addenda or successors",
        "",
    );
    let flags = c_fj1::shell_words(&c_spans(&later, "--root-letters")[0]);
    assert_eq!(
        flags,
        c_fj1::s(&["--root-letters", "B,D", "--grown", "none"])
    );
    let mut args = c_w14::without_root_letters(&c_fj2::ra_args(&rn, &[]));
    args.extend(flags);
    let o = c_fj2::run_create(&args, "");
    c_exit(&o, 0);
    assert_eq!(
        c_fj1::card_strings_of(&o),
        c_fj2::ra(&rn).strings,
        "RA's card"
    );
}

#[test]
fn w14s1_proc_rehearsing_root_step_1() {
    // `mr procedure rehearsing-the-root` prints step 1 so.
    let page = c_page("rehearsing-the-root");
    assert!(
        c_fj2::squeezed(&page).contains("`mr child --check --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your kit notes' rehearsal line gives for root N, typing root N's plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none)."),
        "{page}"
    );
    // Run what you print: RN's rehearsal line's letters, FX1's plate: exit 0.
    let rn = c_fj2::rn();
    let letters = c_value_of(
        &c_cmd(&c_rehearsal_of(&rn.notes("alice"), 1), "mr child --check"),
        "--letters",
    );
    let args = c_fj1::fill(
        &c_cmd(&page, "mr child --check --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", vec![letters]),
            ("MR1_CARD", rn.strings.clone()),
        ],
    );
    let o = c_run(&args, &c_plate(&rn, 1));
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX1, "B,D");
}

// ---- section P ----
// Spec §5e *Root-made seats: `--root-letters`* and *`--grown none`* (W-14
// stage 1): the parser, the refusals read together, their order, the union
// and the texts. Every expected text is the spec's, `\"` read as `"`.

/// The parser's text for a `--root-letters` value at argv position `p`
/// (spec §5e: "invalid value for '--root-letters <[N:]L,…>' at position
/// <p> (not echoed): <reason>").
fn p_root_letters_parse(p: usize, reason: &str) -> String {
    format!("invalid value for '--root-letters <[N:]L,…>' at position {p} (not echoed): {reason}")
}

/// The spec's <reason> for any value but `none`.
const P_VALUE_REASON: &str = "give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1";

/// The spec's <reason> for a value whose letters part is `none`.
const P_NONE_REASON: &str = "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them";

/// Refusal 1 (spec §5e *Root-made seats*), without "mr: ".
const P_RULE1: &str = "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both";

/// Refusal 2, without "mr: ".
fn p_rule2(n: usize) -> String {
    format!("`--root-letters`: root {n} is given twice: give one value per root")
}

/// Refusal 3, without "mr: ".
fn p_rule3(l: char, n: usize, m: usize) -> String {
    format!(
        "`--root-letters`: letter {l} is in the lists of roots {n} and {m}: one letter is one seed"
    )
}

/// Refusal 4, without "mr: ".
fn p_rule4(n: usize, top: usize) -> String {
    format!("`--root-letters`: root {n} has no value: give one value per root, 1 … {top}")
}

/// `--grown` given twice (spec §5e *`--grown none`*), without "mr: ".
const P_GROWN_TWICE: &str = "`--grown none` names no seed: give it alone";

/// T25 (AT23) for one root on testnet (spec §5e *`--root-first-card`*),
/// without "mr: ", <n> 1 and <network> "testnet".
const P_AT23: &str = "`--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on testnet (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root 1 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)";

/// AT87c (spec §5e *Root-made seats*), with "mr: ".
fn p_at87c(l: char, list: &str) -> String {
    format!(
        "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
    )
}

/// The required-`--root-letters` refusal (spec §5e, "Required with
/// `--supersedes` and `--root -`"), without "mr: ".
const P_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill";

/// `--root-letters`' help, both forms (spec §5e), after its value name.
const P_ROOT_LETTERS_HELP: &str = "--root-letters <[N:]L,…> The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// `--grown`'s help, both forms (spec §5e *`--grown none`*), after its
/// value name.
const P_GROWN_HELP: &str = "--grown <none> The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`";

/// The parser's text for a `--grown` value at argv position `p` (spec §5e
/// *`--grown none`*).
fn p_grown_parse(p: usize) -> String {
    format!(
        "invalid value for '--grown <none>' at position {p} (not echoed): give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it"
    )
}

/// The argv position `mr` names for `args[i]` when `args` runs through
/// `fj2_common::run_create` (argv `mr create <args> …`; `mr` counts the
/// program as 0, so `args[i]` is at `i + 2`: §7 *Input and output*).
fn p_pos(i: usize) -> usize {
    i + 2
}

/// The index in `args` of the value after the `k`-th (0-based) `flag`.
fn p_value_at(args: &[String], flag: &str, k: usize) -> usize {
    args.iter()
        .enumerate()
        .filter(|(_, x)| *x == flag)
        .nth(k)
        .unwrap_or_else(|| panic!("no {flag} #{k} in {args:?}"))
        .0
        + 1
}

/// The `--root-letters` values of `m`'s later-card line (spec §5e *The
/// later-card line on every card*), as printed in its creator kit notes:
/// the backticked flags after "as printed: ", each value after a
/// `--root-letters`.
fn p_later_card_values(m: &crate::fj1_common::Made) -> Vec<String> {
    let line = m
        .notes("alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .unwrap_or_else(|| panic!("no later-card line in:\n{}", m.stdout));
    let at = line.find("as printed: `").expect("the flags span") + "as printed: `".len();
    let end = line[at..].find('`').expect("a closed span") + at;
    let words: Vec<&str> = line[at..end].split_whitespace().collect();
    let vals: Vec<String> = words
        .windows(2)
        .filter(|w| w[0] == "--root-letters")
        .map(|w| w[1].to_owned())
        .collect();
    assert!(!vals.is_empty(), "no --root-letters value in {line:?}");
    vals
}

/// A `--root-letters` value as the parser reads it, for a hand-built
/// `CreateRequest` (a test-side reading of the value: B … P are 1 … 15).
fn p_rl(n: Option<usize>, letters: &str) -> (Option<usize>, std::collections::BTreeSet<u8>) {
    (n, letters.bytes().map(|b| b - b'A').collect())
}

/// R3A's `CreateRequest`, built by hand: each field as R3A's flags give it
/// (`w14s1_common::r3a_args`), the tip `root_fixtures::tip_args("testnet")`.
fn p_r3a_request(r3: &crate::fj1_common::Made) -> mr_codec::api::CreateRequest {
    use crate::fj1_common::key;
    use crate::fj2_common::fxkey;
    use crate::root_fixtures::FX3;
    let mut a = mr_codec::api::CreateRequest::default();
    a.addendum_to = Some(r3.value());
    a.no_other_addenda = true;
    a.shapes = Some(w14s1_common::r3a_shapes().into());
    a.word1 = vec![format!("@7={}", crate::fj1_common::word1('I', 7))];
    a.keys.keys = vec![fxkey(&FX3, 'B', 0, 0), key('I', 7, 0)];
    a.role = [
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]
    .map(str::to_owned)
    .to_vec();
    a.root_letters = vec![p_rl(Some(1), "BCDGH"), p_rl(Some(2), "EF")];
    a.grown = vec![mr_codec::chain_text::GrownValue::None];
    a.no_other_cards_on_these_paths = true;
    p_tip(&mut a);
    a
}

/// RNR's `CreateRequest`, built by hand: each field as RNR's flags give it
/// (`fj2_common::rnr_args`), `--root-first-card` left out.
fn p_rnr_request(rn: &crate::fj1_common::Made) -> mr_codec::api::CreateRequest {
    use crate::fj2_common::{fxkey, fxword1};
    use crate::root_fixtures::FX4;
    let mut a = mr_codec::api::CreateRequest::default();
    a.supersedes = Some(rn.value());
    a.no_other_addenda = true;
    a.root = vec!["-".to_owned()];
    a.root_first_card = false;
    a.root_letters = vec![p_rl(None, "BD")];
    a.seat_map = Some("E,F".to_owned());
    a.replace = vec!["@0".to_owned(), "@1".to_owned()];
    a.word1 = vec![
        format!("@0={}", fxword1(&FX4, 'E')),
        format!("@1={}", fxword1(&FX4, 'F')),
    ];
    a.keys.keys = vec![fxkey(&FX4, 'E', 0, 1), fxkey(&FX4, 'F', 1, 1)];
    a.role = vec!["alice=creator:E,F".to_owned(), "bob=heir:F".to_owned()];
    a.no_other_cards_on_these_paths = true;
    p_tip(&mut a);
    a
}

/// The testnet tip of `root_fixtures::tip_args("testnet")` on `a`.
fn p_tip(a: &mut mr_codec::api::CreateRequest) {
    let t = crate::root_fixtures::tip_args("testnet");
    a.height = Some(t[1].parse().expect("a height"));
    a.time = Some(t[3].parse().expect("a time"));
}

/// Runs `mr_codec::api::create` on `req` (testnet, `ScriptedIo::new("")`),
/// on a thread of `mr_codec::par::STACK_BYTES` as `api_parity.rs` runs the
/// library: its exit code and, for a failure, its message.
fn p_library(req: mr_codec::api::CreateRequest) -> (u8, Option<String>) {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::create(req, mr_codec::api::Network::Testnet, &mut io);
            let msg = o.result.as_ref().err().map(|f| f.message.clone());
            (o.code(), msg)
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Asserts `o` is a step-1 usage refusal: exit 2, stderr exactly "mr: "
/// and `text`, nothing on stdout.
fn p_usage(o: &std::process::Output, text: &str) {
    use crate::fj1_common::{exit, out, stderr_is};
    exit(o, 2);
    stderr_is(o, &[format!("mr: {text}")]);
    assert_eq!(out(o), "", "nothing on stdout");
}

/// Asserts `o` is the parser's refusal: exit 2, stderr holds `text` (after
/// clap's "error: "), nothing on stdout.
fn p_parser(o: &std::process::Output, text: &str) {
    use crate::fj1_common::{err, exit, out};
    exit(o, 2);
    assert_eq!(
        err(o).lines().next(),
        Some(format!("error: {text}").as_str()),
        "stderr:\n{}",
        err(o)
    );
    assert_eq!(out(o), "", "nothing on stdout");
}

#[test]
fn w14s1_flag_root_letters_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `B,D`, `1:B,D`, `b,d`, ` B , D ` and `B,B,D`:
    // exit 0, one card (RA's: the values change no seat of it); R3A's
    // command: exit 0; RN's command with `--root-letters B,D`: exit 2,
    // clap's text naming `--addendum-to` and `--supersedes`.
    let rn = rn();
    let ra = ra(&rn);
    for v in ["B,D", "1:B,D", "b,d", " B , D ", "B,B,D"] {
        let m = create_in(&with_root_letters(&ra_args(&rn, &[]), &[v]), "");
        assert_eq!(m.strings, ra.strings, "{v:?} makes RA's card");
    }
    let r3 = r3();
    let o = create_out(&r3a_args(&r3, &[]), "");
    exit(&o, 0);
    let mut a = rn_args();
    a.extend(s(&["--root-letters", "B,D"]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>",
    );
    no_root_prompt(&o);
}

#[test]
fn w14s1_root_letters_value_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with each of these values: exit 2, the parser's
    // text with <p> the value's position; nothing on stdout.
    let rn = rn();
    for bad in [
        "A", "B,Q", "0:B", "01:B", "16:B", "1:", ":B", "1 :B", "x:B", "1:B:D",
    ] {
        let a = with_root_letters(&ra_args(&rn, &[]), &[bad]);
        let p = p_pos(p_value_at(&a, "--root-letters", 0));
        let o = create_out(&a, "");
        p_parser(&o, &p_root_letters_parse(p, P_VALUE_REASON));
    }
}

#[test]
fn w14s1_root_letters_none_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `none`, `NONE` and ` none `; R3A's with
    // `1:none` in place of its `1:` value and `2:None` in place of its `2:`
    // value: exit 2, the parser's text with the cut's reason in full.
    let rn = rn();
    for bad in ["none", "NONE", " none "] {
        let a = with_root_letters(&ra_args(&rn, &[]), &[bad]);
        let p = p_pos(p_value_at(&a, "--root-letters", 0));
        p_parser(&create_out(&a, ""), &p_root_letters_parse(p, P_NONE_REASON));
    }
    let r3 = r3();
    for (vals, k) in [(["1:none", "2:E,F"], 0), (["1:B,C,D,G,H", "2:None"], 1)] {
        let a = with_root_letters(&r3a_args(&r3, &[]), &vals);
        let p = p_pos(p_value_at(&a, "--root-letters", k));
        p_parser(&create_out(&a, ""), &p_root_letters_parse(p, P_NONE_REASON));
    }
}

#[test]
fn w14s1_root_letters_bare_and_per_root_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `B,C --root-letters B,C`, and with
    // `B,C,D,G,H --root-letters 2:E,F`: exit 2, rule 1's text.
    let r3 = r3();
    for vals in [["B,C", "B,C"], ["B,C,D,G,H", "2:E,F"]] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &vals), "");
        p_usage(&o, P_RULE1);
    }
}

#[test]
fn w14s1_root_letters_root_twice_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B --root-letters 1:C` and with `1:B
    // --root-letters 1:B`: exit 2, rule 2's text for root 1.
    let r3 = r3();
    for vals in [["1:B", "1:C"], ["1:B", "1:B"]] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &vals), "");
        p_usage(&o, &p_rule2(1));
    }
}

#[test]
fn w14s1_root_letters_letter_in_two_roots_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B,C,D,G,H --root-letters 2:E,F,G`: rule
    // 3's text, letter G, roots 1 and 2; with `1:B,E --root-letters 2:E
    // --root-letters 3:C,E`: letter E, roots 1 and 2.
    let r3 = r3();
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "2:E,F,G"]),
        "",
    );
    p_usage(&o, &p_rule3('G', 1, 2));
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,E", "2:E", "3:C,E"]),
        "",
    );
    p_usage(&o, &p_rule3('E', 1, 2));
}

#[test]
fn w14s1_root_letters_skipped_root_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B,C,D,G,H --root-letters 3:E,F`: rule 4,
    // root 2, 1 … 3; with `2:E,F` alone: root 1, 1 … 2.
    let r3 = r3();
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "3:E,F"]),
        "",
    );
    p_usage(&o, &p_rule4(2, 3));
    let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &["2:E,F"]), "");
    p_usage(&o, &p_rule4(1, 2));
}

#[test]
fn w14s1_root_letters_n_fifteen_taken() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // Added (section P, common rule 7: <n>'s range 1 … 15, its top): RA's
    // command with `15:B,D` alone: the parser takes it, and rule 4 refuses
    // it, "root 1 has no value: give one value per root, 1 … 15".
    let rn = rn();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &["15:B,D"]), "");
    p_usage(&o, &p_rule4(1, 15));
}

#[test]
fn w14s1_root_letters_refusal_order() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: the values are checked together, in rule order, the first that
    // applies refusing; T25 comes before them (§5e step 1); and the same
    // through the library (`rootrun::step1`).
    let r3 = r3();
    for (vals, want) in [
        (&["B", "1:C", "1:D"][..], P_RULE1.to_owned()),
        (&["1:B", "1:C", "3:B"][..], p_rule2(1)),
        (&["1:B,C", "2:C", "4:E"][..], p_rule3('C', 1, 2)),
    ] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), vals), "");
        p_usage(&o, &want);
    }
    let rn = rn();
    let a = crate::fj1_common::drop_flag(rnr_args(&rn, &[]), "--root-first-card", 0);
    let o = create_out(&with_root_letters(&a, &["B", "1:C"]), &fx_stdin(FX_4));
    p_usage(&o, P_AT23);
    // The library: R3A's request with two bare values; RNR's without
    // `root_first_card`, with the same two.
    let mut req = p_r3a_request(&r3);
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_RULE1.to_owned())));
    let mut req = p_rnr_request(&rn);
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_AT23.to_owned())));
}

#[test]
fn w14s1_root_letters_union() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: R3A's command with its two values and with the bare union
    // `B,C,D,E,F,G,H`: the same card strings, and each prints AT28 (G31's
    // and AT28's texts aside); R3A's command with its `2:` value replaced by
    // `2:E,F,J`, its `1:` value kept: exit 1, AT87c for J (the union holds
    // J, which no seat of R3 has).
    let r3 = r3();
    let two = r3a(&r3);
    let union = create_in(
        &with_root_letters(&r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]),
        "",
    );
    assert_eq!(union.strings, two.strings, "the union makes R3A's card");
    for m in [&two, &union] {
        assert_eq!(
            m.lines()
                .iter()
                .filter(|l| l.starts_with(AT28_HEAD))
                .count(),
            1,
            "AT28 once in:\n{}",
            m.stdout
        );
    }
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "2:E,F,J"]),
        "",
    );
    exit(&o, 1);
    stderr_is(&o, &[p_at87c('J', "B, C, D, E, F, G and H")]);
}

#[test]
fn w14s1_at87c_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--root-letters B,D,J`: exit 1, AT87c for J
    // exactly. Its advice followed (FOLLOWUPS `w14s1-runs-owed` (12)): RA's
    // command with the `--root-letters` values of RN's later-card line, as
    // printed, in place of `B,D,J`: exit 0.
    let rn = rn();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &["B,D,J"]), "");
    exit(&o, 1);
    stderr_is(&o, &[p_at87c('J', "B and D")]);
    lacks(&out(&o), "card digest:");
    let vals = p_later_card_values(&rn);
    let refs: Vec<&str> = vals.iter().map(String::as_str).collect();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &refs), "");
    exit(&o, 0);
}

#[test]
fn w14s1_flag_root_letters_help() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // TRACE: `create --help` and `-h`: `--root-letters <[N:]L,…>` with
    // §5e's help in full, once.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        assert_eq!(
            squeeze(&out(&o)).matches(P_ROOT_LETTERS_HELP).count(),
            1,
            "create {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_root_letters_needed_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RNR's command without `--root-letters`: exit 2, the text
    // exactly, nothing read from stdin. Its advice followed (FOLLOWUPS
    // `w14s1-runs-owed` (13)): RNR's command with the `--root-letters`
    // values of RN's later-card line, as printed, added: exit 0.
    let rn = rn();
    let bare = without_root_letters(&rnr_args(&rn, &[]));
    let o = create_out(&bare, &fx_stdin(FX_4));
    p_usage(&o, P_NEEDED);
    no_root_prompt(&o);
    let mut a = bare.clone();
    for v in p_later_card_values(&rn) {
        a.extend(["--root-letters".to_owned(), v]);
    }
    let o = create_out(&a, &fx_stdin(FX_4));
    exit(&o, 0);
}

#[test]
fn w14s1_flag_grown_none_create() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown none`, `--grown NONE` and `--grown
    // " none "`: exit 0, stdout equal to RA's without it; RN's command with
    // `--grown none`: exit 2, clap's text naming `--addendum-to` and
    // `--supersedes`; `create --help`, both forms: `--grown <none>` with
    // §5e's help.
    let rn = rn();
    let ra = ra(&rn);
    for v in ["none", "NONE", " none "] {
        let m = create_in(&ra_args(&rn, &["--grown", v]), "");
        assert_eq!(m.stdout, ra.stdout, "--grown {v:?} changes nothing");
    }
    let mut a = rn_args();
    a.extend(s(&["--grown", "none"]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>",
    );
    no_root_prompt(&o);
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        assert_eq!(
            squeeze(&out(&o)).matches(P_GROWN_HELP).count(),
            1,
            "create {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_grown_value_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown K=D`, `--grown x` and `--grown ""`:
    // exit 2, the parser's text with <p> the value's position.
    let rn = rn();
    for bad in ["K=D", "x", ""] {
        let a = ra_args(&rn, &["--grown", bad]);
        let p = p_pos(p_value_at(&a, "--grown", 0));
        p_parser(&create_out(&a, ""), &p_grown_parse(p));
    }
}

#[test]
fn w14s1_grown_twice_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown none --grown none`: exit 2, the
    // repeat's text; with `--root-letters 1:B --root-letters 1:B` as well:
    // rule 2's (the `--root-letters` refusals come first); the library: R3A's
    // request with two `GrownValue::None`: the repeat's text; with two bare
    // values as well: rule 1's; RNR's, `root_first_card` false, with two
    // `GrownValue::None`: T25 (AT23).
    let rn = rn();
    let twice = ra_args(&rn, &["--grown", "none", "--grown", "none"]);
    p_usage(&create_out(&twice, ""), P_GROWN_TWICE);
    let o = create_out(&with_root_letters(&twice, &["1:B", "1:B"]), "");
    p_usage(&o, &p_rule2(1));
    let none2 = || {
        vec![
            mr_codec::chain_text::GrownValue::None,
            mr_codec::chain_text::GrownValue::None,
        ]
    };
    let r3 = r3();
    let mut req = p_r3a_request(&r3);
    req.grown = none2();
    assert_eq!(p_library(req), (2, Some(P_GROWN_TWICE.to_owned())));
    let mut req = p_r3a_request(&r3);
    req.grown = none2();
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_RULE1.to_owned())));
    let mut req = p_rnr_request(&rn);
    req.grown = none2();
    assert_eq!(p_library(req), (2, Some(P_AT23.to_owned())));
}

#[test]
fn w14s1_grown_twice_after_root_letters_needed() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // Added (section P, common rule 7: a stated order): RNR's command
    // without `--root-letters` and with `--grown none --grown none`: exit 2,
    // the required-`--root-letters` text, not the repeat's ("after the
    // `--root-letters` refusals above", spec §5e *`--grown none`*).
    let rn = rn();
    let a = without_root_letters(&rnr_args(&rn, &["--grown", "none", "--grown", "none"]));
    p_usage(&create_out(&a, &fx_stdin(FX_4)), P_NEEDED);
}

// ---- section K ----

/// Section K: the later-card line (spec §5e *The later-card line on every
/// card*) with `roots` roots and \<root values\> `values`, the procedure
/// pointer printed as §5c prints it. Literal of the spec.
pub(crate) fn k_later_card_line(roots: usize, values: &str) -> String {
    let word = if roots == 1 { "root" } else { "roots" };
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; this set has {roots} {word}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags"
    )
}

/// Section K: the head every later-card line opens with.
pub(crate) const K_LATER_CARD_HEAD: &str = "later cards are addenda or successors";

/// Section K: G31 given `--root-letters` (spec §5e *Printed back on every
/// later card*), \<flags\> `flags`, \<N\> `roots`. Literal of the spec.
pub(crate) fn k_g31(flags: &str, roots: usize) -> String {
    let word = if roots == 1 { "root" } else { "roots" };
    format!(
        "root values given: `{flags}`; this set has {roots} {word}. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's"
    )
}

/// Section K: G31 without `--root-letters` (spec §5e *Printed back on
/// every later card*). Literal of the spec.
pub(crate) const K_G31_NONE: &str = "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's";

/// Section K: AT26b (spec §5e *Printed back*), \<values\> `values` (with
/// its `--root-letters`), \<seats\> `seats`. Literal of the spec.
pub(crate) fn k_at26b(values: &str, seats: &str) -> String {
    format!(
        "`{values}`: root-made seats {seats}; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card"
    )
}

/// Section K: one root command of AT28 or of the successor's rehearsal line
/// (spec §5e), root `n`, \<root n's letters\> `letters`, then `tail` (AT28:
/// the new card's strings and \<chain cards\>; the rehearsal line:
/// `MR1_CARD`), on testnet.
pub(crate) fn k_root_command(n: usize, letters: &str, tail: &str) -> String {
    format!(
        "with root {n}'s plate, `mr child --check --network testnet --letters {letters} {tail}`"
    )
}

/// Section K: AT28's tail: `new`'s strings bare, then `--card <value>` for
/// each of `chain` as §5d prints a flag's value.
pub(crate) fn k_at28_tail(
    new: &crate::fj1_common::Made,
    chain: &[&crate::fj1_common::Made],
) -> String {
    let mut t = new.strings.join(" ");
    for c in chain {
        t.push_str(" --card ");
        t.push_str(&crate::fj2_common::printed_value(c));
    }
    t
}

/// Section K: AT28 (spec §5e *The move check T21 on a later card*), its
/// \<root commands\> `cmds` ([`k_root_command`]s). Literal of the spec.
pub(crate) fn k_at28(cmds: &[String]) -> String {
    format!(
        "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: {}; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        cmds.join("; ")
    )
}

/// Section K: AT28 of a run whose `--root-letters` gives one root (the bare
/// list, or a lone `1:` value): [`k_at28`] with the one-root clause right
/// after "deposit anything: " (spec §5e *The move check T21 on a later
/// card*; W-14 stage 1, errata E59 item 7). Literal of the spec.
pub(crate) fn k_at28_one_root(cmds: &[String]) -> String {
    k_at28(cmds).replacen(
        "deposit anything: ",
        "deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise ",
        1,
    )
}

/// Section K: the successor's root rehearsal line (spec §5e), its \<root
/// commands\> `cmds`, the pointer and the wipe line as §5c prints them.
/// Literal of the spec.
pub(crate) fn k_rehearsal(cmds: &[String]) -> String {
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down",
        cmds.join("; ")
    )
}

/// Section K: the head every successor rehearsal line opens with.
pub(crate) const K_REHEARSAL_HEAD: &str =
    "rehearse yearly, on the offline computer, each root plate named here in turn";

/// Section K: the one note of kit `kit` of `m` that begins `head`.
pub(crate) fn k_note(m: &crate::fj1_common::Made, kit: &str, head: &str) -> String {
    let n: Vec<String> = m
        .notes(kit)
        .into_iter()
        .filter(|l| l.starts_with(head))
        .collect();
    assert_eq!(
        n.len(),
        1,
        "kit {kit}: one note beginning {head:?}:\n{}",
        m.stdout
    );
    n[0].clone()
}

/// Section K: kit `kit` of `m` has no note beginning `head`.
pub(crate) fn k_no_note(m: &crate::fj1_common::Made, kit: &str, head: &str) {
    assert!(
        !m.notes(kit).iter().any(|l| l.starts_with(head)),
        "kit {kit}: no note beginning {head:?}:\n{}",
        m.stdout
    );
}

/// Section K (run what you print): the flags a later-card line prints, the
/// backticked span that begins `--root-letters`, split into arguments.
pub(crate) fn k_flags(line: &str) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("--root-letters"))
        .collect();
    assert_eq!(spans.len(), 1, "one flags span in:\n{line}");
    crate::fj1_common::shell_words(spans[0])
}

/// Section K (run what you print): each `mr child …` command of a printed
/// line (AT28 or a rehearsal line), in order, split, `mr` left out.
pub(crate) fn k_child_commands(line: &str) -> Vec<Vec<String>> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .map(|x| {
            let mut w = crate::fj1_common::shell_words(x);
            assert_eq!(w.remove(0), "mr", "{line}");
            w
        })
        .collect()
}

/// Section K (run what you print): the later-card line's `mr lost-or-stolen`
/// on `card` (its strings bare), `items`, then the line's flags, the
/// network and the tip, split, `mr` left out.
pub(crate) fn k_line_los_command(
    line: &str,
    card: &crate::fj1_common::Made,
    items: &[&str],
) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr lost-or-stolen"))
        .collect();
    assert_eq!(spans.len(), 1, "one `mr lost-or-stolen` in:\n{line}");
    let mut w = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(w.remove(0), "mr", "{line}");
    w.extend(card.strings.iter().cloned());
    w.extend(items.iter().map(|x| (*x).to_owned()));
    w.extend(k_flags(line));
    w.extend(["--network".to_owned(), "testnet".to_owned()]);
    w.extend(crate::root_fixtures::tip_args("testnet"));
    w
}

/// Section K: `args` without `--grown` and its value (a fixture that gives
/// `--grown none`, before the later-card line's flags are added).
pub(crate) fn k_without_grown(args: &[String]) -> Vec<String> {
    match args.iter().position(|x| x == "--grown") {
        Some(_) => crate::fj1_common::drop_flag(args.to_vec(), "--grown", 1),
        None => args.to_vec(),
    }
}

/// Section K: `args` with its `--root-letters` (and `--grown`) values
/// replaced by `flags`, the flags of a later-card line.
pub(crate) fn k_with_flags(args: &[String], flags: &[String]) -> Vec<String> {
    let mut a = w14s1_common::without_root_letters(&k_without_grown(args));
    a.extend(flags.iter().cloned());
    a
}

/// Section K: an addendum of RN given RA with `--card` (a second addendum
/// of RN's chain), adding co-signer Jo at @3 with the ordinary seed J,
/// `flags` its root flags (row `w14s1_later_card_line_later_card`).
pub(crate) fn k_ra_addendum_args(
    rn: &crate::fj1_common::Made,
    ra: &crate::fj1_common::Made,
    flags: &[String],
) -> Vec<String> {
    use crate::fj1_common::{key, roles, s, shapes, word1};
    use crate::fj2_common::fxkey;
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rn.value(),
        "--card",
        &ra.value(),
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('J', 3)),
        "--keys",
    ]);
    a.extend([fxkey(&crate::root_fixtures::FX1, 'B', 0, 0), key('J', 3, 0)]);
    a.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "gina=cosigner:G",
        "jo=cosigner:J",
    ]));
    a.extend(flags.iter().cloned());
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

/// Section K: an addendum of R3 given R3A with `--card`, adding co-signer
/// Jo at @8 with the ordinary seed J, `flags` its root flags (row
/// `w14s1_later_card_line_later_card`).
pub(crate) fn k_r3a_addendum_args(
    r3: &crate::fj1_common::Made,
    r3a: &crate::fj1_common::Made,
    flags: &[String],
) -> Vec<String> {
    use crate::fj1_common::{key, roles, s, shapes, word1};
    use crate::fj2_common::fxkey;
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &r3.value(),
        "--card",
        &r3a.value(),
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@8))"]),
        "--word1",
        &format!("@8={}", word1('J', 8)),
        "--keys",
    ]);
    a.extend([fxkey(&crate::root_fixtures::FX3, 'B', 0, 0), key('J', 8, 0)]);
    a.extend(roles(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
        "jo=cosigner:J",
    ]));
    a.extend(flags.iter().cloned());
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

#[test]
fn w14s1_at26b_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use mr_codec::chain_text::{RootLetters, at26b};
    use std::collections::{BTreeMap, BTreeSet};
    let rn = rn();
    // RNR (bare `B,D`): AT26b, its two root-made seats.
    let rnr = rnr(&rn);
    has_line(&rnr.stdout, &k_at26b("--root-letters B,D", "@0 and @1"));
    // An addendum (RA) and a successor without `--root -` (RS): no AT26b.
    for (name, m) in [("RA", ra(&rn)), ("RS", rs(&rn))] {
        assert!(
            !m.lines().iter().any(|l| l.contains("`: root-made seats ")),
            "{name}: no AT26b:\n{}",
            m.stdout
        );
    }
    // RNR with `1:B,D`: the same, printed with its `1:`.
    let a = w14s1_common::with_root_letters(&rnr_args(&rn, &[]), &["1:B,D"]);
    let m = create_in(&a, &fx_stdin(FX_4));
    has_line(&m.stdout, &k_at26b("--root-letters 1:B,D", "@0 and @1"));
    // The codec, two values (letters 1 … 15 are B … P): joined by
    // " --root-letters "; <seats> "none" when empty.
    let v = RootLetters::PerRoot(BTreeMap::from([
        (1, BTreeSet::from([1u8, 3])),
        (2, BTreeSet::from([4u8])),
    ]));
    assert_eq!(
        at26b(&v, &[0, 2]),
        k_at26b("--root-letters 1:B,D --root-letters 2:E", "@0 and @2")
    );
    assert_eq!(
        at26b(&v, &[]),
        k_at26b("--root-letters 1:B,D --root-letters 2:E", "none")
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (14)): RNR's command
    // with its value from RN's later-card line, taken from the line: exit 0,
    // AT26b with that value, RNR's card.
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    assert_eq!(flags, s(&["--root-letters", "B,D", "--grown", "none"]));
    let a = k_with_flags(&rnr_args(&rn, &[]), &flags);
    let o = run_create(&a, &fx_stdin(FX_4));
    exit(&o, 0);
    let m = made_from(&a, &o);
    has_line(&m.stdout, &k_at26b("--root-letters B,D", "@0 and @1"));
    assert_eq!(m.strings, rnr.strings, "RNR's card");
}

#[test]
fn w14s1_g31_printed_back() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let rn = rn();
    // RA (an addendum, bare list): one root.
    let ra = ra(&rn);
    has_line(&ra.stdout, &k_g31("--root-letters B,D", 1));
    // RS (a successor without `--root -`): the same.
    has_line(&rs(&rn).stdout, &k_g31("--root-letters B,D", 1));
    // R3A: two values, two roots.
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    has_line(
        &r3a.stdout,
        &k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
    );
    // R3A with the bare union: one root (the catch for a dropped root).
    let bare =
        w14s1_common::with_root_letters(&w14s1_common::r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]);
    let m = create_in(&bare, "");
    has_line(&m.stdout, &k_g31("--root-letters B,C,D,E,F,G,H", 1));
    // A (an addendum, no root) and J1's S (a successor, no root): the
    // "none" form.
    let n = n();
    has_line(&a(&n).stdout, K_G31_NONE);
    has_line(&s_(&n).stdout, K_G31_NONE);
    // RNR: right after AT26b.
    let rnr = rnr(&rn);
    assert_eq!(
        line_after(&rnr.stdout, &k_at26b("--root-letters B,D", "@0 and @1")),
        k_g31("--root-letters B,D", 1)
    );
    // A first card prints no G31.
    assert!(
        !rn.lines()
            .iter()
            .any(|l| l.starts_with("root values given: ")),
        "RN: no G31:\n{}",
        rn.stdout
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (15)): RA's and R3A's
    // commands with the flags of RN's and R3's later-card lines: exit 0,
    // their cards, G31 echoing those values.
    for (first, args, card, g31) in [
        (&rn, ra_args(&rn, &[]), &ra, k_g31("--root-letters B,D", 1)),
        (
            &r3,
            w14s1_common::r3a_args(&r3, &[]),
            &r3a,
            k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
        ),
    ] {
        let flags = k_flags(&k_note(first, "alice", K_LATER_CARD_HEAD));
        let a = k_with_flags(&args, &flags);
        let o = run_create(&a, "");
        exit(&o, 0);
        let m = made_from(&a, &o);
        has_line(&m.stdout, &g31);
        assert_eq!(m.strings, card.strings);
    }
}

#[test]
fn w14s1_later_card_line_root_run() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // RN, R3 and RNR: the creator's kit notes, the line then AT31.
    let rn = rn();
    let r3 = w14s1_common::r3();
    let rnr = rnr(&rn);
    for (name, m, line) in [
        ("RN", &rn, k_later_card_line(1, "--root-letters B,D")),
        (
            "R3",
            &r3,
            k_later_card_line(2, "--root-letters 1:B,C,D,G,H --root-letters 2:E,F"),
        ),
        ("RNR", &rnr, k_later_card_line(1, "--root-letters E,F")),
    ] {
        assert_eq!(k_note(m, "alice", K_LATER_CARD_HEAD), line, "{name}");
        assert_eq!(
            line_after(&m.notes("alice").join("\n"), &line),
            AT31_TEXT,
            "{name}: AT31 right after it"
        );
    }
    // Only the creator's kit.
    k_no_note(&rn, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3, "carol", K_LATER_CARD_HEAD);
    // Run what you print: R3's flags as R3A's `--root-letters` and
    // `--grown` flags: exit 0, R3A's card.
    let flags = k_flags(&k_note(&r3, "alice", K_LATER_CARD_HEAD));
    let a = k_with_flags(&w14s1_common::r3a_args(&r3, &[]), &flags);
    let o = run_create(&a, "");
    exit(&o, 0);
    assert_eq!(
        made_from(&a, &o).strings,
        w14s1_common::r3a(&r3).strings,
        "R3A's card"
    );
    // RN's flags added to `fj3_refuse_at34`'s run (`mr lost-or-stolen <RN>
    // root --held @0` and the tip), the line's own `mr lost-or-stolen`:
    // exit 0.
    let printed = k_note(&rn, "alice", K_LATER_CARD_HEAD);
    let cmd = k_line_los_command(&printed, &rn, &["root", "--held", "@0"]);
    exit(&crate::fj1_common::run(&cmd), 0);
}

#[test]
fn w14s1_later_card_line_later_card() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    const AT72_HEAD: &str = "Yearly: run `mr export` with every card of this set";
    let rn = rn();
    // RA: the line in the creator's kit notes, right after the block table
    // (its last row, letter P) and before AT72 and AT73.
    let ra = ra(&rn);
    let line = k_later_card_line(1, "--root-letters B,D");
    let notes = ra.notes("alice");
    let at = notes
        .iter()
        .position(|l| *l == line)
        .unwrap_or_else(|| panic!("RA: the later-card line:\n{}", ra.stdout));
    assert!(
        notes[at - 1].starts_with("P: "),
        "RA: after the block table"
    );
    let at72 = notes
        .iter()
        .position(|l| l.starts_with(AT72_HEAD))
        .expect("AT72");
    let at73 = notes
        .iter()
        .position(|l| l.starts_with("alice's journal is kept"))
        .expect("AT73");
    assert!(at < at72 && at72 < at73, "RA: before AT72 and AT73");
    assert_eq!(k_note(&ra, "alice", K_LATER_CARD_HEAD), line);
    // RS: right before the successor's root rehearsal line.
    let rs = rs(&rn);
    let notes = rs.notes("alice");
    assert_eq!(k_note(&rs, "alice", K_LATER_CARD_HEAD), line);
    let at = notes.iter().position(|l| *l == line).expect("RS's line");
    assert!(
        notes[at + 1].starts_with(K_REHEARSAL_HEAD),
        "RS: the rehearsal line next:\n{}",
        rs.stdout
    );
    // R3A: two roots.
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    assert_eq!(
        k_note(&r3a, "alice", K_LATER_CARD_HEAD),
        k_later_card_line(2, "--root-letters 1:B,C,D,G,H --root-letters 2:E,F")
    );
    // A (no `--root-letters`): no line in any kit; the co-signers' and the
    // heirs' kits: none.
    let n = n();
    let a1 = a(&n);
    for kit in ["alice", "bob", "carol", "dan"] {
        k_no_note(&a1, kit, K_LATER_CARD_HEAD);
    }
    k_no_note(&ra, "gina", K_LATER_CARD_HEAD);
    k_no_note(&ra, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3a, "ivy", K_LATER_CARD_HEAD);
    k_no_note(&r3a, "bob", K_LATER_CARD_HEAD);
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (17)): RS's line on
    // an addendum of RS with `--card <RN>` (RSA's command with those
    // flags); RA's and R3A's lines on an addendum of each: exit 0, G31
    // echoing the line's values.
    let flags = k_flags(&k_note(&rs, "alice", K_LATER_CARD_HEAD));
    let a = k_with_flags(&rsa_args(&rs, &rn, &[]), &flags);
    let o = run_create(&a, "");
    exit(&o, 0);
    has_line(&out(&o), &k_g31("--root-letters B,D", 1));
    assert_eq!(
        made_from(&a, &o).strings,
        rsa(&rs, &rn).strings,
        "RSA's card"
    );
    let flags = k_flags(&k_note(&ra, "alice", K_LATER_CARD_HEAD));
    let o = run_create(&k_ra_addendum_args(&rn, &ra, &flags), "");
    exit(&o, 0);
    has_line(&out(&o), &k_g31("--root-letters B,D", 1));
    let flags = k_flags(&k_note(&r3a, "alice", K_LATER_CARD_HEAD));
    let o = run_create(&k_r3a_addendum_args(&r3, &r3a, &flags), "");
    exit(&o, 0);
    has_line(
        &out(&o),
        &k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
    );
}

#[test]
fn w14s1_at28_per_root() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3A: one command per root, right before "1. Engrave this addendum".
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    let tail = k_at28_tail(&r3a, &[&r3]);
    let at28 = line_before(&r3a, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[
            k_root_command(1, "B,C,D,G,H", &tail),
            k_root_command(2, "E,F", &tail),
        ])
    );
    // Run what you print: each command with its plate: exit 0.
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 2);
    for (cmd, root) in cmds.iter().zip([FX_3, FX_4]) {
        let o = mr_with(cmd, &fx_stdin(root));
        exit(&o, 0);
    }
    // RA: the one-root clause, then root 1 alone, `--letters B,D` (RN's
    // later-card line says "this set has 1 root", so the clause's
    // "otherwise" applies).
    let rn = rn();
    let ra = ra(&rn);
    let at28 = line_before(&ra, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28_one_root(&[k_root_command(1, "B,D", &k_at28_tail(&ra, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
}

#[test]
fn w14s1_at28_root_off_card_not_named() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let r3 = w14s1_common::r3();
    // R3S (root 2's E and F replaced): root 1 alone, no one-root clause.
    let r3s = w14s1_common::r3s(&r3);
    let at28 = line_before(&r3s, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,C,D,G,H", &k_at28_tail(&r3s, &[&r3]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_3)), 0);
    // R3A with the bare union, and with the lone `1:B,C,D,E,F,G,H`: AT28
    // opens with the one-root clause, then one command, root 1, every
    // letter, which with FX3 exits 2.
    let bare =
        w14s1_common::with_root_letters(&w14s1_common::r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]);
    let lone =
        w14s1_common::with_root_letters(&w14s1_common::r3a_args(&r3, &[]), &["1:B,C,D,E,F,G,H"]);
    let m = create_in(&bare, "");
    let ml = create_in(&lone, "");
    for (name, m) in [("bare union", &m), ("lone 1:", &ml)] {
        let at28 = line_before(m, ENGRAVE_ADDENDUM);
        assert_eq!(
            at28,
            k_at28_one_root(&[k_root_command(1, "B,C,D,E,F,G,H", &k_at28_tail(m, &[&r3]))]),
            "{name}"
        );
        let cmds = k_child_commands(&at28);
        assert_eq!(cmds.len(), 1, "{name}");
        let o = mr_with(&cmds[0], &fx_stdin(FX_3));
        exit(&o, 2);
        holds(&err(&o), "this root's mask does not list E");
    }
    // Run what you print, the clause: R3's later-card line says "this set
    // has 2 roots", so the run stops there; R3A's command with that line's
    // values in place of the one value: exit 0, the same card strings as
    // the bare-union run, AT28 with no one-root clause and one command per
    // root, each exit 0 with its plate (FX3, FX4).
    let line = k_note(&r3, "alice", K_LATER_CARD_HEAD);
    holds(&line, "this set has 2 roots:");
    let flags = k_flags(&line);
    let values: Vec<&str> = flags
        .windows(2)
        .filter(|w| w[0] == "--root-letters")
        .map(|w| w[1].as_str())
        .collect();
    assert_eq!(values, ["1:B,C,D,G,H", "2:E,F"], "R3's later-card values");
    let fixed = create_in(&w14s1_common::with_root_letters(&bare, &values), "");
    assert_eq!(
        fixed.strings, m.strings,
        "the bare-union run's card strings"
    );
    let tail = k_at28_tail(&fixed, &[&r3]);
    let at28 = line_before(&fixed, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[
            k_root_command(1, "B,C,D,G,H", &tail),
            k_root_command(2, "E,F", &tail),
        ])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 2);
    for (cmd, root) in cmds.iter().zip([FX_3, FX_4]) {
        exit(&mr_with(cmd, &fx_stdin(root)), 0);
    }
}

#[test]
fn w14s1_successor_rehearsal_line_per_root() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3S: root 1 alone; no "replaced on this card" clause; the creator's
    // notes end with it, then AT72 and AT73.
    let r3 = w14s1_common::r3();
    let r3s = w14s1_common::r3s(&r3);
    let rn = rn();
    let rs = rs(&rn);
    for (name, m, letters, root) in [("R3S", &r3s, "B,C,D,G,H", FX_3), ("RS", &rs, "B", FX_1)] {
        let notes = m.notes("alice");
        let line = notes[notes.len() - 3].clone();
        assert_eq!(
            line,
            k_rehearsal(&[k_root_command(1, letters, "MR1_CARD")]),
            "{name}"
        );
        assert!(!line.contains("replaced on this card"), "{name}");
        assert!(notes[notes.len() - 2].starts_with("Yearly: run `mr export`"));
        // Run what you print, MR1_CARD the successor's strings: exit 0.
        let cmds = k_child_commands(&line);
        assert_eq!(cmds.len(), 1, "{name}");
        let cmd = fill(&cmds[0], &[("MR1_CARD", m.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(root)), 0);
    }
    // Only the creator's kit.
    k_no_note(&r3s, "bob", K_REHEARSAL_HEAD);
    k_no_note(&rs, "bob", K_REHEARSAL_HEAD);
}

#[test]
fn w14s1_at21_per_value() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3A's command with `--root -`: AT21, exit 1; option (1)'s command
    // carries one `--root-letters` per value.
    let r3 = w14s1_common::r3();
    let o = run_create(&w14s1_common::r3a_args(&r3, &["--root", "-"]), "");
    exit(&o, 1);
    let words = printed_create(&o, "addendum-to");
    let mut want = s(&["create", "--addendum-to"]);
    want.push(r3.value());
    want.extend(s(&[
        "--no-other-addenda",
        "--network",
        "testnet",
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "…",
    ]));
    assert_eq!(words, want, "option (1)'s command");
    // Run what you print: option (1)'s command, its "…" filled as
    // `fj2_at21_option1_runs` fills it (R3A's `--shapes`, `--keys`,
    // `--word1`, roles and `--grown none`, the tip,
    // `--no-other-cards-on-these-paths`): exit 0, R3A's card.
    let mut rest = s(&["--shapes", &w14s1_common::r3a_shapes(), "--keys"]);
    rest.extend([fxkey(FX_3, 'B', 0, 0), key('I', 7, 0)]);
    rest.extend(s(&["--word1", &format!("@7={}", word1('I', 7))]));
    rest.extend(s(&["--grown", "none"]));
    rest.extend(dots(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]));
    let run = fill_printed(&words, &[], &rest);
    let o = run_words(&run, "");
    exit(&o, 0);
    assert_eq!(made_from(&run, &o).strings, w14s1_common::r3a(&r3).strings);
    // RA's command with `--root -` and without `--root-letters`: option (2)
    // points at the later-card line's values, and nothing follows it.
    let rn = rn();
    let a = drop_flag(ra_args(&rn, &["--root", "-"]), "--root-letters", 1);
    let o = run_create(&a, "");
    exit(&o, 1);
    let e = err(&o);
    let line = e
        .lines()
        .find(|l| l.starts_with("mr: a root makes seeds"))
        .expect("AT21");
    assert!(
        line.ends_with("(2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"),
        "{line}"
    );
}

#[test]
fn w14s1_page_adding_a_person_step_3() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let page = procedure_page("adding-a-person-addendum");
    holds(
        &squeezed(&page),
        "3. Run `mr create --addendum-to` with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, `--no-other-retired-cards` when the live card replaced an earlier card, the new person in a role and, if a root made any seed of this set, the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check, which runs before the card is engraved.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (28)): the page's stem
    // `mr create --addendum-to` with RA's other flags and the flags of RN's
    // later-card line: exit 0, RA's card, AT28 printed.
    let mut run = shell_words(&backticked_command(&page, "mr create --addendum-to"));
    assert_eq!(run.remove(0), "mr");
    let rn = rn();
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    let rest = drop_flag(
        w14s1_common::without_root_letters(&ra_args(&rn, &[])),
        "--addendum-to",
        1,
    );
    run.push(rn.value());
    run.extend(rest);
    run.extend(flags);
    run.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run_words(&run, "");
    exit(&o, 0);
    let m = made_from(&run, &o);
    assert_eq!(m.strings, ra(&rn).strings, "RA's card");
    assert!(
        m.lines().iter().any(|l| l.starts_with(AT28_HEAD)),
        "the move check:\n{}",
        m.stdout
    );
}

#[test]
fn w14s1_page_replacing_a_seat_flags() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let page = procedure_page("replacing-a-seat");
    holds(
        &squeezed(&page),
        "If a root made any seed of this set, give the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check, which runs before the card is engraved.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (29)): RS's command
    // with the flags of RN's later-card line, after the page's stem `mr
    // create --supersedes`: exit 0, RS's card, AT28 printed.
    let mut run = shell_words(&backticked_command(&page, "mr create --supersedes"));
    assert_eq!(run.remove(0), "mr");
    let rn = rn();
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    let rest = drop_flag(
        w14s1_common::without_root_letters(&rs_args(&rn, &[])),
        "--supersedes",
        1,
    );
    run.push(rn.value());
    run.extend(rest);
    run.extend(flags);
    run.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run_words(&run, "");
    exit(&o, 0);
    let m = made_from(&run, &o);
    assert_eq!(m.strings, rs(&rn).strings, "RS's card");
    assert!(
        m.lines().iter().any(|l| l.starts_with(AT28_HEAD)),
        "the move check:\n{}",
        m.stdout
    );
}

// ---- section S ----

/// AT47's line 10, literal (spec §5f *AT47*, line 10; W-14 stage 1, errata
/// E59 item 4), the spec's line breaks joined by one space.
pub const S_AT47_LINE10: &str = "if a root made any seed of this set, add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved";

/// AT28 (spec §5e *The move check T21 on a later card*, W-14 stage 1: one
/// command per root plate) of a run whose `--root-letters` gives one root,
/// so with its one-root clause ([`k_at28_one_root`]; errata E59 item 7):
/// `roots` each named root's <n> and <root n's letters>, ascending <n>;
/// `new` the new card; `chain` <chain cards>.
pub fn s_at28(roots: &[(u8, &str)], new: &crate::fj1_common::Made, chain: &str) -> String {
    let cmds: Vec<String> = roots
        .iter()
        .map(|(n, ls)| {
            format!(
                "with root {n}'s plate, `mr child --check --network testnet --letters {ls} {} {chain}`",
                new.strings.join(" ")
            )
        })
        .collect();
    k_at28_one_root(&cmds)
}

/// The `--root-letters` values of the later-card line in kit `alice`'s
/// notes of `m` (the set's newest card), in the order printed: the words
/// after each `--root-letters` in the line's first backtick pair.
fn s_later_card_root_letters(m: &crate::fj1_common::Made) -> Vec<String> {
    let line = crate::fj1_common::kit_notes(&m.stdout, "alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .expect("the later-card line");
    let flags = line
        .split('`')
        .find(|p| p.starts_with("--root-letters "))
        .expect("its flags' backtick pair")
        .to_owned();
    let w: Vec<&str> = flags.split(' ').collect();
    let mut v = Vec::new();
    for k in 0..w.len() {
        if w[k] == "--root-letters" {
            v.push("--root-letters".to_owned());
            v.push(w[k + 1].to_owned());
        }
    }
    v
}

/// The stdout line right after AT47's command line ("then run this…").
fn s_after_command(o: &std::process::Output) -> String {
    let ls = crate::fj3_common::out_lines(o);
    let at = ls
        .iter()
        .position(|l| l.starts_with("then run this"))
        .expect("AT47's command line");
    ls.get(at + 1).cloned().unwrap_or_default()
}

/// Each seat of AT47's line 3 ("seat @<i>: fresh letter <L>: …"), as
/// (i, L), in the order printed.
fn s_fresh_letters(o: &std::process::Output) -> Vec<(u8, char)> {
    crate::fj3_common::out_lines(o)
        .iter()
        .filter_map(|l| {
            let rest = l.strip_prefix("seat @")?;
            let (i, tail) = rest.split_once(": fresh letter ")?;
            Some((i.parse().ok()?, tail.chars().next()?))
        })
        .collect()
}

#[test]
fn w14s1_part1b_per_value() {
    use crate::fj1_common::{DEVICE, exit, rec, word1};
    use crate::fj2_common::{FX_1, fxkey, rn};
    use crate::fj3_common::{
        arec, aword1, los_on, s_command, s_command_line, s_fill, s_rest, s_run,
    };
    // R3, two roots: part 1b prints one `--root-letters` per value, `<n>:`
    // ascending, after `--network testnet`.
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(" --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F "),
        "part 1b per value:\n{line}"
    );
    // Run what you print, filled as `fj3_at47_part1b_without_root` fills
    // its own: KEY each replaced seat's new seed's record at its AT76 path
    // (round 1; its letter <L> as AT47 prints it, `fj1_common::rec(<L>, i,
    // 1)`), WORD1 that seed's first word, "…" the roles (R3's, its letters
    // renamed: alice creator of every new letter, bob heir of @3's, carol
    // heir of @6's), `--no-other-cards-on-these-paths` and the tip.
    let fresh = s_fresh_letters(&o);
    assert_eq!(
        fresh.len(),
        7,
        "every seat of R3 replaced:\n{}",
        crate::m11_common::out(&o)
    );
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, rec(l, i, 1))).collect();
    let w1s: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, word1(l, usize::from(i))))
        .collect();
    let made = s_run(
        &s_fill(&s_command(&o), &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        DEVICE,
    );
    exit(&made, 0);
    // One root, a lone `1:` value keeps its `1:`.
    let rn = rn();
    let o = los_on(&[&rn], "@0 --root-letters 1:B,D --held @0");
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(" --network testnet --root-letters 1:B,D --replace "),
        "part 1b, a lone 1: value:\n{line}"
    );
    let pre = vec!["--keys".to_owned(), fxkey(FX_1, 'D', 1, 0)];
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(0, arec(0, 1))],
            &[(0, aword1(0))],
            "",
            &s_rest(&pre, &["alice=creator:A", "bob=heir:D"], &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
}

#[test]
fn w14s1_at47_line10_root_letters() {
    use crate::fj1_common::{DEVICE, exit, has_line, made_from, n};
    use crate::fj2_common::{FX_1, fxkey, printed_value, rn};
    use crate::fj3_common::{arec, aword1, los_on, s_command, s_fill, s_rest, s_run};
    // N (no root), `ms1@2 --held @0`: line 10 right after the command line.
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(s_after_command(&o), S_AT47_LINE10);
    // RN, `@0 --held @0` (no `--root-letters`): line 10 the same.
    let rn = rn();
    let o = los_on(&[&rn], "@0 --held @0");
    exit(&o, 0);
    assert_eq!(s_after_command(&o), S_AT47_LINE10);
    // Run what you print: the command with the `--root-letters` values of
    // RN's later-card line (RN is the set's newest card; `--root-letters
    // B,D`) added right after `--no-other-addenda`, filled as
    // `fj3_at47_part1b_without_root` fills its own.
    let values = s_later_card_root_letters(&rn);
    assert_eq!(values, ["--root-letters", "B,D"], "RN's later-card values");
    let mut w = s_command(&o);
    let at = w
        .iter()
        .position(|x| x == "--no-other-addenda")
        .expect("--no-other-addenda");
    w.splice(at + 1..at + 1, values);
    let pre = vec!["--keys".to_owned(), fxkey(FX_1, 'D', 1, 0)];
    let filled = s_fill(
        &w,
        &[(0, arec(0, 1))],
        &[(0, aword1(0))],
        "",
        &s_rest(&pre, &["alice=creator:A", "bob=heir:D"], &[]),
    );
    let ran = s_run(&filled, DEVICE);
    exit(&ran, 0);
    let made = made_from(&filled, &ran);
    has_line(
        &made.stdout,
        &s_at28(
            &[(1, "D")],
            &made,
            &format!("--card {}", printed_value(&rn)),
        ),
    );
}

#[test]
fn w14s1_at47_root_line_last_value() {
    use crate::fj1_common::exit;
    use crate::fj2_common::{backticked, rn, root_stdin, root_with_letters, wrec, wword1};
    use crate::fj3_common::{los_on, out_lines, s_command, s_fill, s_rest, s_run};
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    let line = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Or, to give seats "))
        .expect("the root line");
    assert_eq!(
        line,
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children"
    );
    // Run what you print: the root line's flags added after the command's
    // last `--root-letters` value, filled as `fj3_at47_root_line_runs`
    // fills its root form: KEY and WORD1 of @0 and @1 from
    // `root_with_letters("CE")`'s children C and E at round 1, "…" =
    // `--role alice=creator:C,E --role bob=heir:E`,
    // `--no-other-cards-on-these-paths` and the tip, stdin that root.
    let flags = crate::fj1_common::shell_words(&backticked(&line, "--root - "));
    let mut w = s_command(&o);
    let last = w
        .iter()
        .rposition(|x| x == "--root-letters")
        .expect("--root-letters");
    w.splice(last + 2..last + 2, flags);
    let rw = root_with_letters("CE");
    let made = s_run(
        &s_fill(
            &w,
            &[(0, wrec(&rw, 'C', 0, 1)), (1, wrec(&rw, 'E', 1, 1))],
            &[(0, wword1(&rw, 'C')), (1, wword1(&rw, 'E'))],
            "",
            &s_rest(&[], &["alice=creator:C,E", "bob=heir:E"], &[]),
        ),
        &root_stdin(&rw),
    );
    exit(&made, 0);
    // R3, two values: the flags go after the last one (`2:E,F`); the run
    // with every seat from `root_with_letters` of AT47's letters, KEY and
    // WORD1 from its children at round 1, roles as R3's renamed.
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&o, 0);
    let line = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Or, to give seats "))
        .expect("R3's root line");
    assert!(
        line.contains("` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), "),
        "R3's root line:\n{line}"
    );
    let flags = crate::fj1_common::shell_words(&backticked(&line, "--root - "));
    let mut w = s_command(&o);
    let last = w
        .iter()
        .rposition(|x| x == "--root-letters")
        .expect("--root-letters");
    assert_eq!(w[last + 1], "2:E,F", "the last value");
    w.splice(last + 2..last + 2, flags);
    let fresh = s_fresh_letters(&o);
    let ls: String = fresh.iter().map(|(_, l)| *l).collect();
    let rw = root_with_letters(&ls);
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, wrec(&rw, l, i, 1)))
        .collect();
    let w1s: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, wword1(&rw, l))).collect();
    let made = s_run(
        &s_fill(&w, &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        &root_stdin(&rw),
    );
    exit(&made, 0);
}

#[test]
fn w14s1_part1b_value_order() {
    use crate::fj1_common::{DEVICE, exit, rec, word1};
    use crate::fj3_common::{los_on, s_command, s_command_line, s_fill, s_rest, s_run};
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 2:f,e --root-letters 1:h,G,d,C,b,B",
    );
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(
            " --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace "
        ),
        "part 1b: ascending <n>, capitals, each once, ascending:\n{line}"
    );
    // Run what you print, filled as `w14s1_part1b_per_value` fills R3's
    // command: KEY each replaced seat's new seed's record (round 1), WORD1
    // its first word, the roles renamed, the tip.
    let fresh = s_fresh_letters(&o);
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, rec(l, i, 1))).collect();
    let w1s: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, word1(l, usize::from(i))))
        .collect();
    let made = s_run(
        &s_fill(&s_command(&o), &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        DEVICE,
    );
    exit(&made, 0);
}

// ---- section V ----

/// Section V: the line "later cards …" in the kit notes of `made`'s
/// creator kit (`alice`, every V fixture's creator), the one line that
/// starts "later cards " and holds a backticked `--root-letters` flag (so
/// not AT31, "later cards of this set keep fingerprints …").
pub fn v_later_card_line(made: &crate::fj1_common::Made) -> String {
    let ls: Vec<String> = made
        .notes("alice")
        .into_iter()
        .filter(|l| l.starts_with("later cards ") && l.contains("`--root-letters "))
        .collect();
    assert_eq!(ls.len(), 1, "one later-card line in:\n{}", made.stdout);
    ls[0].clone()
}

/// Section V: the flags the later-card line gives, as printed: the words
/// of its backtick pair that starts `--root-letters ` (the `--root-letters`
/// values, then `--grown none`).
pub fn v_later_card_flags(made: &crate::fj1_common::Made) -> Vec<String> {
    let line = v_later_card_line(made);
    crate::fj1_common::shell_words(&crate::fj2_common::backticked_command(
        &line,
        "--root-letters ",
    ))
}

/// Section V: the later-card line's `--root-letters` values, as printed:
/// [`v_later_card_flags`] without `--grown` and its value.
pub fn v_later_root_letters(made: &crate::fj1_common::Made) -> Vec<String> {
    let f = v_later_card_flags(made);
    let at = f
        .iter()
        .position(|w| w == "--grown")
        .unwrap_or_else(|| panic!("no --grown in {f:?}"));
    let mut v = f.clone();
    v.drain(at..at + 2);
    assert!(
        v.chunks(2)
            .all(|p| p.len() == 2 && p[0] == "--root-letters"),
        "{f:?}"
    );
    v
}

/// Section V: the values alone of [`v_later_root_letters`] (each word after
/// a `--root-letters`).
pub fn v_values(flags: &[String]) -> Vec<String> {
    flags.iter().skip(1).step_by(2).cloned().collect()
}

/// Section V: the argument parser's refusal line for `flag` (its value
/// name included, as `--grown <none>`) at position `p` with `reason`
/// (spec §5e).
pub fn v_parser_line(flag: &str, p: usize, reason: &str) -> String {
    format!("error: invalid value for '{flag}' at position {p} (not echoed): {reason}")
}

/// Section V: the position `mr` gives a value at index `i` of the
/// arguments `fj3_common::los` is given ("lost-or-stolen" is position 1,
/// `mr` itself 0; measured on the final code: RN's `--root-letters B,Q`
/// value after `ms1@2 --held @0` on N's two strings is position 8).
pub fn v_pos(i: usize) -> usize {
    i + 2
}

/// AT34 (spec §5f step 5), as the spec prints it.
pub const V_AT34: &str = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";

#[test]
fn w14s1_lost_root_letters_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let r3 = w14s1_common::r3();
    // One value per root: every seat of both roots is among the thief's
    // keys (AT47's journal line names the compromised seats).
    let per_root = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&per_root, 0);
    lacks(&err(&per_root), "mr: ");
    holds(
        &out(&per_root),
        "seats @0, @1, @2, @3, @4, @5 and @6 compromised;",
    );
    // The disagreeing leg: root 1's value alone (a lone `1:` value) leaves
    // root 2's seats @2 (E) and @4 (F) out.
    let one = los_on(&[&r3], "root --held @0 --root-letters 1:B,C,D,G,H");
    exit(&one, 0);
    holds(&out(&one), "seats @0, @1, @3, @5 and @6 compromised;");
    // The bare union: the same stdout but for AT47's part 1b.
    let bare = los_on(&[&r3], "root --held @0 --root-letters B,C,D,E,F,G,H");
    exit(&bare, 0);
    let (a, b) = (out_lines(&per_root), out_lines(&bare));
    assert_eq!(a.len(), b.len(), "{}\n----\n{}", out(&per_root), out(&bare));
    let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
    assert_eq!(differ.len(), 1, "one line differs: {differ:?}");
    let k = differ[0];
    holds(
        &a[k],
        " --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace ",
    );
    assert_eq!(
        a[k].replace(
            " --root-letters 1:B,C,D,G,H --root-letters 2:E,F ",
            " --root-letters B,C,D,E,F,G,H "
        ),
        b[k]
    );
    // `none`: the argument parser's refusal (§5e), <p> the value's place.
    let v = los_args(&[&r3], "root --held @0 --root-letters none");
    let o = los(&v);
    exit(&o, 2);
    has_line(
        &err(&o),
        &v_parser_line(
            "--root-letters <[N:]L,…>",
            v_pos(v.len() - 1),
            "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them",
        ),
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // §5e's four refusals of the values read together.
    for (vals, text) in [
        (
            "--root-letters B,C,D,G,H --root-letters 2:E,F",
            "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 1:E,F",
            "`--root-letters`: root 1 is given twice: give one value per root",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 2:B,E,F",
            "`--root-letters`: letter B is in the lists of roots 1 and 2: one letter is one seed",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 3:E,F",
            "`--root-letters`: root 2 has no value: give one value per root, 1 … 3",
        ),
    ] {
        v_refused(&los_on(&[&r3], &format!("root --held @0 {vals}")), 2, text);
    }
    // The help, both forms.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["lost-or-stolen", flag]));
        exit(&o, 0);
        let t = squeezed(&out(&o));
        assert_eq!(
            t.matches("--root-letters <[N:]L,…> The letters this set's roots made: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named").count(),
            1,
            "lost-or-stolen {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_lost_root_letters_refusal_order() {
    use crate::fj1_common::*;
    use crate::fj3_common::*;
    let r3 = w14s1_common::r3();
    let both = "`--grown none` names no seed: give it alone";
    // Step 1's value refusals before the repeated `--grown` and before
    // step 2's `--held` refusal.
    let o = los_on(
        &[&r3],
        "root --held x --root-letters B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(
        &o,
        2,
        "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both",
    );
    lacks(&err(&o), both);
    lacks(&err(&o), "`--held x`");
    // The repeated `--grown` before step 2 (`--held x`) and step 4 (AT33).
    let o = los_on(
        &[&r3],
        "root --held x --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(&o, 2, both);
    lacks(&err(&o), "`--held x`");
    let o = los_on(
        &[&r3],
        "root --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(&o, 2, both);
    lacks(&err(&o), "say which seats' seeds you hold now");
}

#[test]
fn w14s1_at34_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "root --held @0");
    v_refused(&los(&args), 2, V_AT34);
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (23)): the run with
    // the `--root-letters` values of RN's later-card line, as printed.
    let mut again = args.clone();
    again.extend(v_later_root_letters(&rn));
    assert_eq!(v_values(&again[args.len()..]), s(&["B,D"]));
    let o = los(&again);
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_at87_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "root --root-letters B,K --held @0");
    v_refused(
        &los(&args),
        1,
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (24)): the values of
    // RN's later-card line in place of the run's own.
    let vals = v_values(&v_later_root_letters(&rn));
    let refs: Vec<&str> = vals.iter().map(String::as_str).collect();
    let o = los(&w14s1_common::with_root_letters(&args, &refs));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_gone_seat_why_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "--destroyed ms1@1 --destroyed signer@1 --held none");
    let o = los(&args);
    g_in_order(
        &o,
        &[
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (25)): that run with
    // RN's later-card values added.
    let mut again = args.clone();
    again.extend(v_later_root_letters(&rn));
    let o = los(&again);
    exit(&o, 0);
    lacks(&out(&o), "counted as gone");
}

#[test]
fn w14s1_flag_grown_none_lost() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let base = los_args(&[&rn], "root --held @0 --root-letters B,D");
    let without = los(&base);
    exit(&without, 0);
    let mut g = base.clone();
    g.extend(s(&["--grown", "none"]));
    let with = los(&g);
    exit(&with, 0);
    assert_eq!(out(&with), out(&without), "`--grown none` changes nothing");
    // Any other value: the argument parser's refusal.
    let mut x = base.clone();
    x.extend(s(&["--grown", "x"]));
    let o = los(&x);
    exit(&o, 2);
    has_line(
        &err(&o),
        &v_parser_line(
            "--grown <none>",
            v_pos(x.len() - 1),
            "give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it",
        ),
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // A repeat: usage.
    let mut r = g.clone();
    r.extend(s(&["--grown", "none"]));
    v_refused(&los(&r), 2, "`--grown none` names no seed: give it alone");
    // The help, both forms.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["lost-or-stolen", flag]));
        exit(&o, 0);
        let t = squeezed(&out(&o));
        assert_eq!(
            t.matches("--grown <none> The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`").count(),
            1,
            "lost-or-stolen {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_page_first_steps_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("something-is-lost-or-stolen-first-steps");
    holds(
        &squeezed(&p),
        "On a set made with a root (its kit notes have a line \"root … made letters …\"), always add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, or copy them from the journal's setup page.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (30)): the page's
    // command filled for RN (ITEM `@0`, never `root`: review r4 S2 M1; no
    // `--card`; SEATS `@1`), with RN's later-card values added.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD ITEM");
    let rn = rn();
    let mut fill = vec![
        ("MR1_CARD", rn.strings.clone()),
        ("ITEM", s(&["@0"])),
        ("SEATS", s(&["@1"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let mut a = p_fill(&cmd, &fill, &["--card"]);
    a.extend(v_later_root_letters(&rn));
    let o = run(&a);
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_root_plate_stolen_step_1() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("the-root-plate-is-stolen");
    holds(
        &squeezed(&p),
        "1. Run `mr lost-or-stolen MR1_CARD root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T`, `--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one `--root-letters` per root), the rest as",
    );
    // Run what you print: R3's strings, no `--card`, SEATS `@0`, NET
    // testnet, the tip, `--root-letters LETTERS` R3's later-card values
    // (one `--root-letters` per root).
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD root");
    let r3 = w14s1_common::r3();
    let rl = v_later_root_letters(&r3);
    assert_eq!(v_values(&rl), s(&["1:B,C,D,G,H", "2:E,F"]));
    let mut fill = vec![
        ("MR1_CARD", r3.strings.clone()),
        ("LETTERS", rl[1..].to_vec()),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_kept_as_lost_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("a-lost-item-kept-as-lost");
    holds(
        &squeezed(&p),
        "The root plate: keep it as lost only if you saw it destroyed. Then run `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T` (`--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), and act now",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (32)): the
    // paragraph's command on R3 with R3's later-card values.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD --destroyed root");
    let r3 = w14s1_common::r3();
    let rl = v_later_root_letters(&r3);
    let mut fill = vec![
        ("MR1_CARD", r3.strings.clone()),
        ("LETTERS", rl[1..].to_vec()),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_journal_setup_flags() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let p = procedure_page("the-journal-first-pages");
    holds(
        &squeezed(&p),
        "and, for a set made with a root: \"later-card flags FLAGS\", FLAGS the flags of the line \"later cards …\" in the kit notes of this set's newest card, copied as printed (`--root-letters …` and `--grown none`); write it again after a successor made with `--root -`.",
    );
    // The page's "(`--root-letters …` and `--grown none`)" is what the
    // line gives: RN's and R3's flags.
    assert_eq!(
        v_later_card_flags(&rn()),
        s(&["--root-letters", "B,D", "--grown", "none"])
    );
    assert_eq!(
        v_later_card_flags(&w14s1_common::r3()),
        s(&[
            "--root-letters",
            "1:B,C,D,G,H",
            "--root-letters",
            "2:E,F",
            "--grown",
            "none"
        ])
    );
}
````

#### Edit R152: `crates/mr-cli/tests/w14s1_common/mod.rs` (append)

````
//! W-14 stage 1's CLI fixtures: TRACE section "W-14, stage 1: derivation
//! and record grammar (spec)", **Fixtures** (plan
//! `design/PLAN_build_w14-stage1.md`, step 1). RN, RA, RS, RNR are
//! `fj2_common`'s, N and A `fj1_common`'s; this module adds R3 (j3b's card
//! from two roots), its addendum R3A and its carry-over successor R3S, and
//! the helpers that replace a fixture's own `--root-letters` values.

#![allow(dead_code)]

pub use crate::fj1_common::Made;
use crate::fj1_common::{key, roles, s, shapes, word1};
use crate::fj2_common::{create_in, fxkey, journey_args, roots_stdin, run_create};
use crate::root_fixtures::{FX3, FX4, j3b};
use std::process::Output;

/// R3's arguments: `fj2_common::journey_args(root_fixtures::j3b())` on
/// testnet (j3b's card, seats @0 B, @1 C, @2 E, @3 D, @4 F, @5 H, @6 G,
/// from root 1 FX3 {B, C, D, G, H} and root 2 FX4 {E, F}).
pub fn r3_args() -> Vec<String> {
    journey_args(j3b())
}

/// R3's stdin: FX3, then FX4, each with no passphrase, then the hot
/// device's label once (`fj2_common::roots_stdin`; plan decision on review
/// r4 S1 M1).
pub fn r3_stdin() -> String {
    roots_stdin(&[FX3.words, FX4.words])
}

/// Fixture R3.
pub fn r3() -> Made {
    create_in(&r3_args(), &r3_stdin())
}

/// R3A's `--shapes` file: one block `template wsh(multi(2,@0,@7))`, `slots
/// none`.
pub fn r3a_shapes() -> String {
    shapes(&["wsh(multi(2,@0,@7))"])
}

/// R3A's arguments on `r3` (an addendum adding co-signer Ivy at @7 with
/// the ordinary seed I), its two `--root-letters` values and `--grown none`
/// as TRACE gives them, `extra` appended.
pub fn r3a_args(r3: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &r3.value(),
        "--no-other-addenda",
        "--shapes",
        &r3a_shapes(),
        "--word1",
        &format!("@7={}", word1('I', 7)),
        "--keys",
    ]);
    a.extend([fxkey(&FX3, 'B', 0, 0), key('I', 7, 0)]);
    a.extend(roles(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]));
    a.extend(s(&[
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "--grown",
        "none",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture R3A.
pub fn r3a(r3: &Made) -> Made {
    create_in(&r3a_args(r3, &[]), "")
}

/// R3S's arguments on `r3` (a carry-over successor replacing root 2's seats
/// @2 (E) and @4 (F) by the ordinary seeds I and J), `extra` appended.
pub fn r3s_args(r3: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &r3.value(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--replace",
        "@4",
        "--word1",
        &format!("@2={}", word1('I', 2)),
        "--word1",
        &format!("@4={}", word1('J', 4)),
        "--keys",
    ]);
    a.extend([
        fxkey(&FX3, 'B', 0, 0),
        fxkey(&FX3, 'C', 1, 0),
        key('I', 2, 1),
        fxkey(&FX3, 'D', 3, 0),
        key('J', 4, 1),
        fxkey(&FX3, 'H', 5, 0),
        fxkey(&FX3, 'G', 6, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:B,C,D,G,H,I,J",
        "bob=heir:D",
        "carol=heir:G",
    ]));
    a.extend(s(&[
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "--grown",
        "none",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture R3S.
pub fn r3s(r3: &Made) -> Made {
    create_in(&r3s_args(r3, &[]), "")
}

/// `args` with every `--root-letters` flag and its value removed and
/// `values` given in their place, in that order, where the first one stood
/// (TRACE: "<fixture>'s command with X" for a `--root-letters` X: X
/// replaces the fixture's own values; plan decision on review r2 M1).
pub fn with_root_letters(args: &[String], values: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut at: Option<usize> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--root-letters" {
            at.get_or_insert(out.len());
            i += 2;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    let at = at.expect("the fixture gives --root-letters");
    let add: Vec<String> = values
        .iter()
        .flat_map(|v| ["--root-letters".to_owned(), (*v).to_owned()])
        .collect();
    out.splice(at..at, add);
    out
}

/// `args` with `--root-letters` and its value removed wherever given.
pub fn without_root_letters(args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--root-letters" {
            i += 2;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    out
}

/// Runs `mr create` with `args` and `stdin` ([`run_create`]), unchecked.
pub fn create_out(args: &[String], stdin: &str) -> Output {
    run_create(args, stdin)
}
````

#### Edit R153: `crates/mr-codec/tests/all.rs` (replace)

````
mod pr52_build;
````

````
mod pr52_build;
#[path = "w14s1_codec.rs"]
mod w14s1_codec;
````

#### Edit R154: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    // refused when the later of its two flags is read.
````

````
    // refused when the later of its two flags is read. Since W-14 stage 1
    // rule 1 refuses only both link flags: the bit after the horizon's 5 low
    // bits, fold I's floor flag, is the horizon's high bit (spec §3
    // *Reserved flags*: "No refusal reads it").
````

#### Edit R155: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    let mut s = t.spec();
    s.horizon = Some(20);
    s.floor = true;
    refused(t.decode_spec(&s), Error::ReservedFlag("floor"));
````

````
    // This first card has no epoch axis, so its header decodes and the
    // payload's horizon rule refuses it, with the bit set as with it clear.
    let mut s = t.spec();
    s.horizon = Some(20);
    let clear = t.decode_spec(&s).unwrap_err();
    s.floor = true;
    let set = t.decode_spec(&s).unwrap_err();
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    assert_eq!(set, clear);
````

#### Edit R156: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
        ),
        (
            Error::ReservedFlag("floor"),
            "malformed: reserved flag set on a v1 card",
````

````
````

#### Edit R157: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
//! FI-2, item (4)): root mode's chain, letter mask, sources, published
````

````
//! FI-2, item (4)): root mode's walk 2b (W-14 stage 1, in place of fold I's
//! chain), letter mask, sources, published
````

#### Edit R158: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
use mr_codec::bip85::{self, ChainLink, PUBLISHED_TEST_TAILS, ROOT_CHAIN_BASE, ROOT_WINDOW};
````

````
use mr_codec::bip85::{self, ChainLink, GROWN_BASE, GROWN_WINDOW, PUBLISHED_TEST_TAILS};
````

#### Edit R159: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
/// `mr_codec::root`), so the chain rows test `chain()` alone.
````

````
/// `mr_codec::root`), so the walk 2b rows test `grown()` alone.
````

#### Edit R160: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        .to_string()
````

````
        .to_string()
}

/// Walk 2b over every letter of `mask`, B first: one `grown()` per letter
/// (spec §5c *Walk 2b*: "walk 2b (above) runs once for each letter whose
/// mask bit is set").
fn grown_mask(x: &Xpriv, coin: u32, mask: u16) -> Vec<ChainLink> {
    (1u8..=15)
        .filter(|l| (mask >> (15 - l)) & 1 == 1)
        .map(|l| bip85::grown(x, coin, l).unwrap())
        .collect()
````

#### Edit R161: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
// ---- the chain -------------------------------------------------------------

#[test]
fn fi_chain_bip85_test_xprv_full_mask_mainnet_signet() {
    // Spec §5c L13498–13505: `chain()` unit vector (1).
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let main = bip85::chain(&x, 0, FULL).unwrap();
    let want_main = [
        270052, 270055, 270056, 270062, 270085, 270091, 270093, 270095, 270128, 270129, 270139,
        270176, 270203, 270228, 270230,
    ];
    let signet = bip85::chain(&x, 1, FULL).unwrap();
    let want_signet = [
        274141, 274174, 274209, 274226, 274228, 274234, 274241, 274248, 274251, 274292, 274297,
        274309, 274328, 274355, 274361,
````

````
// ---- walk 2b ---------------------------------------------------------------

#[test]
fn fi_chain_bip85_test_xprv_full_mask_mainnet_signet() {
    // Spec §5c *Walk 2b*: walk 2b unit vector (1), the BIP-85 test xprv,
    // every letter (W-14 stage 1; formerly `chain()`'s full-mask loop).
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let main = grown_mask(&x, 0, FULL);
    let want_main = [
        270052, 270036, 270034, 270032, 270058, 270030, 270033, 270031, 270038, 270076, 270042,
        270028, 270075, 270029, 270041,
    ];
    let signet = grown_mask(&x, 1, FULL);
    let want_signet = [
        274141, 274132, 274127, 274145, 274131, 274149, 274158, 274155, 274126, 274130, 274129,
        274143, 274150, 274128, 274166,
````

#### Edit R162: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(ROOT_CHAIN_BASE, 270_028);
    assert_eq!(ROOT_WINDOW, 4096);
````

````
    assert_eq!(GROWN_BASE, 270_028);
    assert_eq!(GROWN_WINDOW, 4096);
````

#### Edit R163: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13506–13512: `chain()` unit vector (2); mask 0, so `chain()`
    // only (T4m refuses it as a root).
````

````
    // Spec §5c *Walk 2b*: walk 2b unit vector (2), `abandon ×23 art`; mask
    // 0, so walk 2b only (T4m refuses it as a root).
````

#### Edit R164: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, FULL).unwrap();
````

````
    let main = grown_mask(&x, 0, FULL);
````

#### Edit R165: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(link(&main, 'D'), (270053, "2eaf7563".into()));
    assert_eq!(link(&main, 'P'), (270220, "87657ddf".into()));
    let signet = bip85::chain(&x, 1, FULL).unwrap();
    assert_eq!(link(&signet, 'B'), (274135, "9a34e2e5".into()));
    assert_eq!(link(&signet, 'P'), (274355, "c5eca1f8".into()));
````

````
    assert_eq!(link(&main, 'D'), (270035, "8ad1ba40".into()));
    assert_eq!(link(&main, 'P'), (270081, "b4c665be".into()));
    let signet = grown_mask(&x, 1, FULL);
    assert_eq!(link(&signet, 'B'), (274135, "9a34e2e5".into()));
    assert_eq!(link(&signet, 'P'), (274125, "c4cf0002".into()));
````

#### Edit R166: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13478–13481: an invalid k, or a child whose own seed gives
    // an invalid master key, is a miss; both count toward the window (the
    // index is spent, never retried). Neither occurs in practice (< 2^-127),
    // so the miss is injected through the test probe.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let plain = bip85::chain(&x, 0, mask("B")).unwrap();
    assert_eq!(indexes(&plain), vec![('B', 270052)]);
    for kind in [
        bip85::ChainMiss::KeyInvalid,
        bip85::ChainMiss::MasterInvalid,
    ] {
        let miss = |i: u32| (i == 270052).then_some(kind);
        let moved = bip85::chain_probe(&x, 0, mask("B"), ROOT_WINDOW, &miss).unwrap();
        let next = moved[0].index;
        assert!(next > 270052, "{kind:?}: B moves past the missed index");
        // The missed index is spent: the window that just reaches the next
        // B finds it, one index less refuses T3.
        let w = next - ROOT_CHAIN_BASE + 1;
        assert_eq!(
            bip85::chain_probe(&x, 0, mask("B"), w, &miss).unwrap()[0].index,
            next
        );
        assert!(matches!(
            bip85::chain_probe(&x, 0, mask("B"), w - 1, &miss),
            Err(Error::RootChainExhausted { letter: 'B', .. })
        ));
        // The same index without a miss: B at 270052.
        let none = |_: u32| None;
        assert_eq!(
            bip85::chain_probe(&x, 0, mask("B"), w - 1, &none).unwrap()[0].index,
````

````
    // Spec §5c *Walk 2b*: a miss (k invalid, or the child's own BIP-39 seed
    // gives an invalid master key) "spends its index" (never retried).
    // Neither occurs in practice (< 2^-127), so the miss is injected through
    // the test probe.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let b = letter('B');
    let plain = bip85::grown(&x, 0, b).unwrap();
    assert_eq!(indexes(&[plain]), vec![('B', 270052)]);
    for kind in [
        bip85::GrownMiss::KeyInvalid,
        bip85::GrownMiss::MasterInvalid,
    ] {
        let miss = |i: u32| (i == 270052).then_some(kind);
        let moved = bip85::grown_probe(&x, 0, b, GROWN_WINDOW, &miss).unwrap();
        let next = moved.index;
        assert!(next > 270052, "{kind:?}: B moves past the missed index");
        // The missed index is spent: the window that just reaches the next
        // B finds it, one index less refuses T3g.
        let w = next - GROWN_BASE + 1;
        assert_eq!(bip85::grown_probe(&x, 0, b, w, &miss).unwrap().index, next);
        assert!(matches!(
            bip85::grown_probe(&x, 0, b, w - 1, &miss),
            Err(Error::GrownWindowExhausted { letter: 'B', .. })
        ));
        // The same window without a miss: B at 270052.
        let none = |_: u32| None;
        assert_eq!(
            bip85::grown_probe(&x, 0, b, w - 1, &none).unwrap().index,
````

#### Edit R167: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let other = |i: u32| (i == 270053).then_some(bip85::ChainMiss::MasterInvalid);
    assert_eq!(
        indexes(&bip85::chain_probe(&x, 0, mask("B"), ROOT_WINDOW, &other).unwrap()),
        vec![('B', 270052)]
````

````
    let other = |i: u32| (i == 270053).then_some(bip85::GrownMiss::MasterInvalid);
    assert_eq!(
        bip85::grown_probe(&x, 0, b, GROWN_WINDOW, &other)
            .unwrap()
            .index,
        270052
````

#### Edit R168: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13493: T3, "root <n>'s chain passes index <b+4095> without
    // letter <L>". The full-mask chain of the BIP-85 test key ends at P
    // 270230 = base + 202: a window of 203 indexes holds it, 202 does not.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    assert_eq!(
        bip85::chain_probe(&x, 0, FULL, 203, &none).unwrap().len(),
        15
    );
    let e = bip85::chain_probe(&x, 0, FULL, 202, &none).unwrap_err();
    assert!(matches!(
        e,
        Error::RootChainExhausted {
            root: 1,
            last: 270229,
````

````
    // Spec §5c *Walk 2b*: T3g, "root <n>'s grown window passes index
    // <b+4095> without letter <L>". The BIP-85 test key's P is at 270041 =
    // base + 13: a window of 14 indexes holds it, 13 does not.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    let p = letter('P');
    assert_eq!(
        bip85::grown_probe(&x, 0, p, 14, &none).unwrap().index,
        270041
    );
    let e = bip85::grown_probe(&x, 0, p, 13, &none).unwrap_err();
    assert!(matches!(
        e,
        Error::GrownWindowExhausted {
            root: 1,
            last: 270040,
````

#### Edit R169: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        "root 1's chain passes index 270229 without letter P"
    );
    // Signet's window starts at 274124.
    let e = bip85::chain_probe(&x, 1, FULL, 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's chain passes index 274124 without letter B"
````

````
        "root 1's grown window passes index 270040 without letter P"
    );
    // Signet's window starts at 274124.
    let e = bip85::grown_probe(&x, 1, letter('B'), 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's grown window passes index 274124 without letter B"
````

#### Edit R170: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        "root 3's chain passes index 274124 without letter B"
    );
}

#[test]
fn fi_chain_letters_filter_d_at_b_successor_index() {
    // Spec §5c L13489: "on mask {B, D}, `--letters D` gives D at B's
    // successor index, never D's first index from the base". The zero-tail
    // {B, D} root: B 270081, D 270094.
    let words = format!("anxiety {} actual", ["abandon"; 22].join(" "));
    let x = master(&words, "");
    let links = bip85::chain(&x, 0, mask_of(&entropy_of(&words))).unwrap();
    assert_eq!(indexes(&links), vec![('B', 270081), ('D', 270094)]);
    // D's first index from the base (the chain of mask {D} alone) is
    // another index: the filter is not a search for D alone.
    let d_alone = bip85::chain(&x, 0, mask("D")).unwrap();
    assert_eq!(d_alone.len(), 1);
    assert_ne!(d_alone[0].index, 270094);
    assert!(
        d_alone[0].index < 270081,
        "D's first index from the base precedes B's link"
````

````
        "root 3's grown window passes index 274124 without letter B"
````

#### Edit R171: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13542: mask {B, D} = 0x5000, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B, D} = 0x5000, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R172: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(fp(&x), "e99e4776");
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(
````

````
    assert_eq!(fp(&x), "e99e4776");
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(
````

#### Edit R173: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 270094, "25cc4bda".into())
        ]
    );
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
````

````
            ('D', 270045, "aad17b2f".into())
        ]
    );
    let signet = grown_mask(&x, 1, mask_of(&e));
````

#### Edit R174: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 274154, "5cb89c21".into())
````

````
            ('D', 274126, "a019e1fc".into())
````

#### Edit R175: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13546–13551: mask {B … H} = 0x7f00, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B … H} = 0x7f00, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R176: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(
````

````
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(
````

#### Edit R177: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 270145, "c7dd7c5a".into()),
            ('E', 270149, "aac1cc7e".into()),
            ('F', 270152, "3f9c05b2".into()),
            ('G', 270196, "2eceab76".into()),
            ('H', 270226, "2d7b7d21".into()),
        ]
    );
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
````

````
            ('D', 270034, "0c439bc3".into()),
            ('E', 270043, "a03b7fac".into()),
            ('F', 270038, "5808d2f6".into()),
            ('G', 270031, "89058b16".into()),
            ('H', 270042, "30683f6d".into()),
        ]
    );
    let signet = grown_mask(&x, 1, mask_of(&e));
````

#### Edit R178: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 274150, "49235581".into()),
            ('E', 274163, "c7e627c4".into()),
            ('F', 274172, "7a6e02c7".into()),
            ('G', 274190, "7c0c23b2".into()),
            ('H', 274231, "b1fa3994".into()),
````

````
            ('D', 274128, "73a13099".into()),
            ('E', 274140, "fd0e2aee".into()),
            ('F', 274124, "def5f257".into()),
            ('G', 274148, "23f8adb9".into()),
            ('H', 274170, "3954c284".into()),
````

#### Edit R179: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13552–13554: mask {B … P} = 0x7fff, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B … P} = 0x7fff, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R180: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(main.len(), 15);
    assert_eq!(link(&main, 'B'), (270058, "3d5b4c4b".into()));
    assert_eq!(link(&main, 'P'), (270510, "8d790e2f".into()));
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
    assert_eq!(link(&signet, 'B'), (274131, "9deb8263".into()));
    assert_eq!(link(&signet, 'P'), (274392, "bbc08158".into()));
````

````
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(main.len(), 15);
    assert_eq!(link(&main, 'B'), (270058, "3d5b4c4b".into()));
    assert_eq!(link(&main, 'P'), (270052, "4073cda3".into()));
    let signet = grown_mask(&x, 1, mask_of(&e));
    assert_eq!(link(&signet, 'B'), (274131, "9deb8263".into()));
    assert_eq!(link(&signet, 'P'), (274132, "41468f61".into()));
````

#### Edit R181: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13623–13627.
````

````
    // Spec §5c *Entropy for a root*, `--from coins`; its children walk 2b's
    // (W-14 stage 1).
````

#### Edit R182: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270060, "40e06d27".into()),
            ('D', 270076, "e87d9f4a".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274186, "0cb706c7".into()),
            ('D', 274195, "78c255cb".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270060, "40e06d27".into()),
            ('D', 270032, "42c7e1c0".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274186, "0cb706c7".into()),
            ('D', 274155, "5c29f446".into())
````

#### Edit R183: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13628–13636.
````

````
    // Spec §5c *Entropy for a root*, `--from dice`; its children walk 2b's,
    // equal to fold I's ("no D lies before B's index").
````

#### Edit R184: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270035, "61a31759".into()),
````

````
    assert_eq!(
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270035, "61a31759".into()),
````

#### Edit R185: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274127, "d5576a9e".into()),
````

````
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274127, "d5576a9e".into()),
````

#### Edit R186: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13637–13649.
````

````
    // Spec §5c *Entropy for a root*, `--from pills`; its children walk 2b's
    // (W-14 stage 1).
````

#### Edit R187: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270037, "5c91eaeb".into()),
            ('D', 270041, "e9e5c2ef".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274132, "bb0aa54e".into()),
            ('D', 274142, "72ced497".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270037, "5c91eaeb".into()),
            ('D', 270028, "a916280f".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274132, "bb0aa54e".into()),
            ('D', 274129, "46a4e342".into())
````

#### Edit R188: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e[..])).unwrap();
    assert_eq!(main.len(), 7);
    assert_eq!(link(&main, 'B'), (270043, "8c6cf00c".into()));
    assert_eq!(link(&main, 'H'), (270152, "050250c4".into()));
    let signet = bip85::chain(&x, 1, mask_of(&e[..])).unwrap();
    assert_eq!(link(&signet, 'B'), (274152, "d572f94b".into()));
    assert_eq!(link(&signet, 'H'), (274295, "09756c13".into()));
````

````
    let main = grown_mask(&x, 0, mask_of(&e[..]));
    assert_eq!(main.len(), 7);
    assert_eq!(link(&main, 'B'), (270043, "8c6cf00c".into()));
    assert_eq!(link(&main, 'H'), (270031, "7efcf7b0".into()));
    let signet = grown_mask(&x, 1, mask_of(&e[..]));
    assert_eq!(link(&signet, 'B'), (274152, "d572f94b".into()));
    assert_eq!(link(&signet, 'H'), (274133, "17a6f610".into()));
````

#### Edit R189: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // and `chain()`'s `abandon ×23 art`; plus the five pre-fold letter-A
````

````
    // and walk 2b's `abandon ×23 art`; plus the five pre-fold letter-A
````

#### Edit R190: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L14085: the dice root with passphrase `TREZOR`.
````

````
    // Spec §5c *Passphrases*: the dice root with passphrase `TREZOR`; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R191: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270036, "73577dbe".into()),
            ('D', 270041, "5862ffdd".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274145, "c65831a8".into()),
            ('D', 274185, "e8ee5bce".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270036, "73577dbe".into()),
            ('D', 270028, "7516dd09".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274145, "c65831a8".into()),
            ('D', 274129, "f8de7d15".into())
````

#### Edit R192: `crates/mr-codec/tests/fj1_wire.rs` (replace)

````
    let mut s = f::spec("N");
    s.horizon = Some(20);
    s.floor = true;
    f::refused(
        s.decode(&f::payloads("N")),
        Error::ReservedFlag("floor"),
        "malformed: reserved flag set on a v1 card",
    );
````

````
    // W-14 stage 1 (spec §3 *Reserved flags*): the bit after the horizon's 5
    // low bits, fold I's floor flag, is the horizon's high bit, and no
    // refusal reads it. N (a first card, no epoch axis): its header decodes
    // and the payload's horizon rule refuses it, the bit set as clear.
    let mut s = f::spec("N");
    s.horizon = Some(20);
    let clear = s.decode(&f::payloads("N")).unwrap_err();
    s.floor = true;
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    assert_eq!(s.decode(&f::payloads("N")).unwrap_err(), clear);
    // S and A (each carries a horizon without an axis): 5 low bits 20 and
    // the bit set decode as horizon 52.
    for n in ["S", "A"] {
        let mut s = f::spec(n);
        s.horizon = Some(20);
        s.floor = true;
        assert_eq!(
            s.decode(&f::payloads(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"))
                .header
                .horizon,
            Some(52),
            "{n}"
        );
    }
````

#### Edit R193: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    RESERVED_FLAG_REFUSAL, SeatMap, SeatRound, SlotTable, card_flag, shape_flag,
````

````
    SeatMap, SeatRound, SlotTable, card_flag, shape_flag,
````

#### Edit R194: `crates/mr-codec/tests/m4_header.rs` (replace)

````
/// Spec §3 "the **horizon** (5 bits, whole years, 11 … 31, below), then the
/// reserved floor flag (1 bit, 0, below)".
#[test]
fn m4_hdr_horizon_field() {
    for y in 11u8..=31 {
````

````
/// Spec §3 grammar "horizon 6 bits: 5, then the high bit iff horizon flag"
/// (W-14 stage 1): the 5 low bits, then the high bit, in the place of fold
/// I's floor flag; 11 … 63.
#[test]
fn m4_hdr_horizon_field() {
    for y in 11u8..=63 {
````

#### Edit R195: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        };
        let raw = Raw {
            horizon: Some((u64::from(y), false)),
            ..Raw::default()
        };
````

````
        };
        let raw = Raw {
            horizon: Some((u64::from(y & 31), y >> 5 == 1)),
            ..Raw::default()
        };
````

#### Edit R196: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    // Right after the 8 card flags: 11001, then the floor flag 0.
    let s = hb.to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "110010");
````

````
    // Right after the 8 card flags: 11001, then the high bit 0.
    let s = hb.to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "110010");
    // 52: 5 low bits 20 (10100), then the high bit 1.
    let s = enc(&Header {
        horizon: Some(52),
        ..base()
    })
    .to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "101001");
````

#### Edit R197: `crates/mr-codec/tests/m4_header.rs` (replace)

````
/// Spec §3 decode test vector: "a v1 card with a horizon and the floor flag
/// set, each refused as malformed".
````

````
/// Spec §3 *Reserved flags* (W-14 stage 1): the bit after the horizon's 5
/// low bits, fold I's floor flag, is the horizon's high bit; "No refusal
/// reads it". The former floor-flag vector, 5 low bits 20 with that bit set,
/// is a valid header of horizon 52.
````

#### Edit R198: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    let e = raw.decode().unwrap_err();
    assert_eq!(e, Error::ReservedFlag("floor"));
    // Exactly the spec's pinned text (M4 review m-1).
    assert_eq!(e.to_string(), RESERVED_FLAG_REFUSAL);
    // Before any later field: the card ends right after the floor flag (the
    // horizon field follows the 8 card flags), its pad bits set.
    let mut b = Bits::new();
    b.push(u64::from(VERSION), VB);
    for i in 0..8 {
        b.bit(i == card_flag::HORIZON || i == card_flag::SEAT_LETTER);
    }
    b.push(20, 5).bit(true);
    assert_eq!(dec(&b.symbols_pad(true)), Err(Error::ReservedFlag("floor")));
    // The floor flag is read only after a horizon: without the horizon flag
    // the same bit is one of shape block 0's flags.
````

````
    assert_eq!(
        raw.decode().expect("horizon 52 decodes").header.horizon,
        Some(52)
    );
    // The writer writes those bits for horizon 52.
    pin(
        &Header {
            horizon: Some(52),
            ..base()
        },
        &raw,
    );
    // The bit is read only after a horizon: without the horizon flag the
    // same bit is one of shape block 0's flags.
````

#### Edit R199: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        assert!(v.trace_rows.iter().all(|r| r.starts_with("m4_hdr_")));
````

````
        // M4's rows, and W-14 stage 1's header rows (`w14s1_hdr_`).
        assert!(
            v.trace_rows
                .iter()
                .all(|r| r.starts_with("m4_hdr_") || r.starts_with("w14s1_hdr_")),
            "{}",
            v.name
        );
````

#### Edit R200: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(
        get("m4_hdr_vec_floor_flag_refused")["decode"]["refusal"],
        RESERVED_FLAG_REFUSAL
    );
````

````
    // W-14 stage 1: the floor-flag vector is the horizon-52 vector, and
    // the high bit's two other vectors decode.
    assert!(!vs.iter().any(|v| v.name == "m4_hdr_vec_floor_flag_refused"));
    for (n, y) in [
        ("m4_hdr_vec_horizon_52_high_bit", 52),
        ("m4_hdr_vec_horizon_42_high_bit", 42),
        ("m4_hdr_vec_horizon_63", 63),
    ] {
        assert_eq!(get(n)["decode"]["header"]["horizon"], y, "{n}");
    }
````

#### Edit R201: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        Error::ReservedFlag("successor"),
````

````
````

#### Edit R202: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    flags.sort_unstable();
    assert_eq!(flags, ["floor"]);
````

````
    // W-14 stage 1: no reserved flag is left for the decoder to refuse (the
    // floor flag is the horizon's high bit).
    assert!(flags.is_empty(), "{flags:?}");
````

#### Edit R203: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_10_refused.json` (replace)

````
    "refusal": "a horizon of 10 years is refused: absent means 10, so a written horizon is 11 to 31"
````

````
    "refusal": "a horizon of 10 years is refused: absent means 10, so a written horizon is 11 to 63"
````

#### Edit R204: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_42_high_bit.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 42,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001010101000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_42_high_bit",
  "note": "a horizon of 42: 5 low bits 10, then the high bit 1 (W-14 stage 1)",
  "symbols": "zq4ggyq",
  "trace_rows": [
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R205: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_52_high_bit.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 52,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001101001000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_52_high_bit",
  "note": "a horizon of 52: 5 low bits 20, then the high bit 1 (W-14 stage 1; before it, the floor-flag vector, refused)",
  "symbols": "zq6ggyq",
  "trace_rows": [
    "m4_hdr_reserved_floor_flag",
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R206: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_63.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 63,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001111111000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_63",
  "note": "a horizon of 63: 5 low bits 31, then the high bit 1 (W-14 stage 1)",
  "symbols": "zqlcgyq",
  "trace_rows": [
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R207: `crates/mr-codec/tests/vectors/manifest.json` (replace)

````
      "name": "m4_hdr_vec_floor_flag_refused",
      "trace_rows": [
        "m4_hdr_reserved_floor_flag"
````

````
      "name": "m4_hdr_vec_horizon_52_high_bit",
      "trace_rows": [
        "m4_hdr_reserved_floor_flag",
        "w14s1_hdr_horizon_vectors"
      ],
      "provisional": []
    },
    {
      "name": "m4_hdr_vec_horizon_42_high_bit",
      "trace_rows": [
        "w14s1_hdr_horizon_vectors"
      ],
      "provisional": []
    },
    {
      "name": "m4_hdr_vec_horizon_63",
      "trace_rows": [
        "w14s1_hdr_horizon_vectors"
````

#### Edit R208: `crates/mr-codec/tests/w14s1_codec.rs` (append)

````
//! W-14 stage 1's codec rows (TRACE section "W-14, stage 1: derivation and
//! record grammar (spec)"): walk 2b through `mr_codec::bip85` (spec §5c
//! *Root mode*, *Walk 2b*, and its vectors) and the horizon's high bit
//! through `mr_codec::header` and the corpus (spec §3 *Horizon*, *Reserved
//! flags*). Each test is named as its TRACE row; every vector value is the
//! spec's, as §5c prints it.
//!
//! No root is typed here as words: each is built from its published entropy
//! or draws, so the repo's letter-A scan (`fi2_scan.rs` in the CLI tests)
//! finds no phrase in this file.

use crate::fj1_codec as f;
use crate::m4_common::{MaskRows, Raw, base, dec, enc};

use bitcoin::bip32::Xpriv;
use mr_codec::bip85::{self, ChainLink, GROWN_BASE, GROWN_WINDOW, GrownMiss};
use mr_codec::header::{self, Header, PresetOnly, card_flag};
use mr_codec::layout::VERSION_BITS;
use mr_codec::root::{self, Source};
use mr_codec::seeds::{letter_of, mask_of};
use mr_codec::{Error, Network};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// BIP-85's test master key (bitcoin/bips `bip-0085.mediawiki`, "Test
/// vectors").
const A_BIP85_XPRV: &str = "xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb";

const A_VB: usize = VERSION_BITS as usize;

/// Mask {B, D}.
const A_BD: u16 = 0x5000;
/// Mask {B … H}.
const A_BH: u16 = 0x7f00;
/// Mask {B … P}.
const A_FULL: u16 = 0x7fff;

/// A letter's number, `B` = 1 … `P` = 15.
fn a_letter(c: char) -> u8 {
    c as u8 - b'A'
}

fn a_words(entropy: &[u8]) -> String {
    bip39::Mnemonic::from_entropy(entropy).unwrap().to_string()
}

/// The master key of `entropy`'s 24 words with `passphrase`, built here with
/// the `bip39` crate (not through `mr_codec`).
fn a_master(entropy: &[u8], passphrase: &str) -> Xpriv {
    let m = bip39::Mnemonic::from_entropy(entropy).unwrap();
    Xpriv::new_master(bitcoin::NetworkKind::Main, &m.to_seed(passphrase)).unwrap()
}

fn a_fp(x: &Xpriv) -> String {
    x.fingerprint(&bitcoin::secp256k1::Secp256k1::new())
        .to_string()
}

/// A zero-tail root's entropy: letter A, `mask`, 237 zero bits.
fn a_zero_tail(mask: u16) -> Vec<u8> {
    let mut e = vec![0u8; 32];
    let m = u32::from(mask) << 5; // bits 4–18 of the first 3 bytes
    e[0] = (m >> 16) as u8;
    e[1] = (m >> 8) as u8;
    e[2] = m as u8;
    e
}

/// `(letter, index, fingerprint)` of one child.
fn a_triple(l: &ChainLink) -> (char, u32, String) {
    (
        (b'A' + l.letter) as char,
        l.index,
        l.fingerprint.to_string(),
    )
}

/// Walk 2b over every letter of `mask`, B first, one `grown()` per letter.
fn a_grown_mask(x: &Xpriv, coin: u32, mask: u16) -> Vec<(char, u32, String)> {
    (1u8..=15)
        .filter(|l| (mask >> (15 - l)) & 1 == 1)
        .map(|l| a_triple(&bip85::grown(x, coin, l).unwrap()))
        .collect()
}

/// §5c's "letter index child-fingerprint" list as triples.
fn a_list(s: &str) -> Vec<(char, u32, String)> {
    s.split(", ")
        .map(|t| {
            let p: Vec<&str> = t.split(' ').collect();
            assert_eq!(p.len(), 3, "{t}");
            (
                p[0].chars().next().unwrap(),
                p[1].parse().unwrap(),
                p[2].to_owned(),
            )
        })
        .collect()
}

/// The first index from `from` whose BIP-85 24-word child has `letter`,
/// found by a scan written here from BIP-85 L117 (`bip85::bip39_entropy`,
/// the child's entropy; its letter is the top 4 bits), not by `grown`.
fn a_scan(x: &Xpriv, from: u32, letter: u8) -> u32 {
    (from..)
        .find(|&i| letter_of(&bip85::bip39_entropy(x, 24, i).unwrap()) == letter)
        .unwrap()
}

/// 5-bit symbols of a bit string (its length a multiple of 5).
fn a_symbols(bits: &str) -> Vec<u8> {
    assert_eq!(bits.len() % 5, 0);
    bits.as_bytes()
        .chunks(5)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 2).unwrap())
        .collect()
}

const A_TOO_SMALL: &str = "years is refused: absent means 10, so a written horizon is 11 to 63";

// ---- walk 2b ---------------------------------------------------------------

#[test]
fn w14s1_grown_bip85_test_xprv_every_letter() {
    // Spec §5c *Walk 2b* unit vector (1).
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    assert_eq!(a_fp(&x), "627ef3a6");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270052 0060911c, C 270036 2ed771e8, D 270034 e72fb294, E 270032 8c958bf0, F 270058 03efafa4, G 270030 7250b3cc, H 270033 38ef66be, I 270031 a0d9bb54, J 270038 3c9f2470, K 270076 a75fa7c0, L 270042 283cda80, M 270028 1c09d0e7, N 270075 c67542a6, O 270029 be49944c, P 270041 7b8eaf94"
        )
    );
    // M at the base itself, the inclusive edge.
    assert_eq!(
        bip85::grown(&x, 0, a_letter('M')).unwrap().index,
        GROWN_BASE
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274141 e7eabea9, C 274132 892d4063, D 274127 d0f1d045, E 274145 9b2e46b9, F 274131 f7a4008f, G 274149 fe3a3761, H 274158 86369df5, I 274155 ed4e29e2, J 274126 ce5aaa7e, K 274130 5ce290d9, L 274129 df2625b0, M 274143 0b121375, N 274150 1a241143, O 274128 c9083eff, P 274166 93932358"
        )
    );
}

#[test]
fn w14s1_grown_abandon_art_every_letter() {
    // Spec §5c *Walk 2b* unit vector (2): `abandon ×23 art`, the all-zero
    // entropy (word 24, `art`, its checksum); mask 0.
    let e = vec![0u8; 32];
    assert_eq!(a_words(&e), format!("{} art", ["abandon"; 23].join(" ")));
    assert_eq!(mask_of(&e), 0);
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "5436d724");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270028 df53676e, C 270040 ec4b328e, D 270035 8ad1ba40, E 270045 f3544cdf, F 270031 3e09ad09, G 270041 deff01ef, H 270033 f88023e3, I 270037 755b7b5a, J 270030 48340f78, K 270042 dce1c97a, L 270039 140ef746, M 270034 e1de554e, N 270043 de1b4a46, O 270032 2ebcf2a0, P 270081 b4c665be"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274135 9a34e2e5, C 274131 4381fa74, D 274130 15bca149, E 274149 032d9212, F 274128 bf3a994b, G 274171 3703f98a, H 274132 bb6a5a47, I 274150 3ab465be, J 274126 30fae46a, K 274158 f33d7a23, L 274127 97c4d32b, M 274133 d28eb6d0, N 274134 e2506e9a, O 274151 93dcaa30, P 274125 c4cf0002"
        )
    );
}

#[test]
fn w14s1_grown_every_letter_starts_at_base() {
    // Spec §5c *Walk 2b*: "every letter's search starts at BASE(coin)".
    let x = a_master(&a_zero_tail(A_BD), "");
    let d = a_letter('D');
    // D alone, before any B.
    let alone = bip85::grown(&x, 0, d).unwrap();
    assert_eq!(a_triple(&alone), ('D', 270045, "aad17b2f".into()));
    // B first, then D: the same D.
    let b = bip85::grown(&x, 0, a_letter('B')).unwrap();
    assert_eq!(b.index, 270081);
    let after = bip85::grown(&x, 0, d).unwrap();
    assert_eq!(a_triple(&after), a_triple(&alone));
    assert_eq!(*after.words, *alone.words);
    // The first index from the base whose child has letter D, by a scan
    // that does not call `grown`.
    assert_eq!(a_scan(&x, GROWN_BASE, d), 270045);
    // The zero-tail {B … H} root's F on coin 1: the base itself.
    let x = a_master(&a_zero_tail(A_BH), "");
    let fl = bip85::grown(&x, 1, a_letter('F')).unwrap();
    assert_eq!(fl.index, 274124);
    assert_eq!(fl.index, GROWN_BASE + GROWN_WINDOW);
    assert_eq!(fl.index, root::base(1));
}

#[test]
fn w14s1_grown_misses_spend_index() {
    // Spec §5c *Walk 2b*: "a miss spends its index". The zero-tail {B, D}
    // root, coin 0: D at 270045, B at 270081.
    let x = a_master(&a_zero_tail(A_BD), "");
    let d = a_letter('D');
    let none = |_: u32| None;
    assert_eq!(
        bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &none)
            .unwrap()
            .index,
        270045
    );
    // D's next index with letter D after 270045, by the scan.
    let next = a_scan(&x, 270046, d);
    for kind in [GrownMiss::KeyInvalid, GrownMiss::MasterInvalid] {
        let miss = |i: u32| (i == 270045).then_some(kind);
        assert_eq!(
            bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &miss)
                .unwrap()
                .index,
            next,
            "{kind:?}"
        );
        // A window ending at `next` finds it; one index shorter refuses T3g.
        let w = next - GROWN_BASE + 1;
        assert_eq!(
            bip85::grown_probe(&x, 0, d, w, &miss).unwrap().index,
            next,
            "{kind:?}"
        );
        let e = bip85::grown_probe(&x, 0, d, w - 1, &miss).unwrap_err();
        assert_eq!(
            e,
            Error::GrownWindowExhausted {
                root: 1,
                last: next - 1,
                letter: 'D'
            },
            "{kind:?}"
        );
        // A miss at B's index leaves D where it is.
        let at_b = |i: u32| (i == 270081).then_some(kind);
        assert_eq!(
            bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &at_b)
                .unwrap()
                .index,
            270045,
            "{kind:?}"
        );
    }
}

#[test]
fn w14s1_grown_t3g_window_exhausted() {
    // Spec §5c *Walk 2b*: T3g, "root <n>'s grown window passes index
    // <b+4095> without letter <L>". The BIP-85 test xprv, coin 0: K at
    // 270076 = base + 48 is the last letter found.
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    for l in 1u8..=15 {
        let full = bip85::grown(&x, 0, l).unwrap().index;
        assert_eq!(
            bip85::grown_probe(&x, 0, l, 49, &none).unwrap().index,
            full,
            "window 49, letter {l}"
        );
        let r = bip85::grown_probe(&x, 0, l, 48, &none);
        if l == a_letter('K') {
            let e = r.unwrap_err();
            assert_eq!(
                e,
                Error::GrownWindowExhausted {
                    root: 1,
                    last: 270075,
                    letter: 'K'
                }
            );
            assert_eq!(
                e.to_string(),
                "root 1's grown window passes index 270075 without letter K"
            );
        } else {
            assert_eq!(r.unwrap().index, full, "window 48, letter {l}");
        }
    }
    // Coin 1, a window of 1: B is not at 274124.
    let e = bip85::grown_probe(&x, 1, a_letter('B'), 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's grown window passes index 274124 without letter B"
    );
    assert_eq!(
        e.for_root(2).to_string(),
        "root 2's grown window passes index 274124 without letter B"
    );
}

#[test]
fn w14s1_grown_g18_coin_refused() {
    // Spec §5c *Walk 2b*: G18, "coin <c> has no grown window: mr grows seeds
    // for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only".
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    for c in [2u32, 3] {
        let e = bip85::grown(&x, c, a_letter('B')).unwrap_err();
        assert_eq!(e, Error::GrownCoin(c));
        assert_eq!(
            e.to_string(),
            format!(
                "coin {c} has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only"
            )
        );
        assert_eq!(
            bip85::grown_probe(&x, c, a_letter('B'), GROWN_WINDOW, &none).unwrap_err(),
            Error::GrownCoin(c)
        );
    }
    // `Network` gives coin 0 or 1 only, so no verb meets G18.
    for (n, c) in [
        (Network::Main, 0),
        (Network::Signet, 1),
        (Network::Testnet, 1),
        (Network::Regtest, 1),
    ] {
        assert_eq!(root::coin(n), c, "{n:?}");
    }
    // A letter outside 1 … 15, or a window of 0 (plan decision, review r1
    // N4).
    let bad =
        Error::Bip85("a grown letter is B to P (1 to 15), and a window at least one index".into());
    for l in [0u8, 16] {
        assert_eq!(bip85::grown(&x, 0, l).unwrap_err(), bad, "letter {l}");
        assert_eq!(
            bip85::grown_probe(&x, 1, l, GROWN_WINDOW, &none).unwrap_err(),
            bad,
            "letter {l}"
        );
    }
    assert_eq!(
        bip85::grown_probe(&x, 0, a_letter('B'), 0, &none).unwrap_err(),
        bad
    );
}

#[test]
fn w14s1_mask_reading_bd_walk2b() {
    // Spec §5c *The letter mask*: mask {B, D} = 0x5000, entropy 0a00…00.
    let e = a_zero_tail(A_BD);
    assert_eq!(e[0], 0x0a);
    assert!(e[1..].iter().all(|b| *b == 0));
    assert_eq!(
        a_words(&e),
        format!("anxiety {} actual", ["abandon"; 22].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "e99e4776");
    assert_eq!(
        a_grown_mask(&x, 0, mask_of(&e)),
        a_list("B 270081 c8ebb7a4, D 270045 aad17b2f")
    );
    assert_eq!(
        a_grown_mask(&x, 1, mask_of(&e)),
        a_list("B 274150 f7df795e, D 274126 a019e1fc")
    );
}

#[test]
fn w14s1_mask_reading_b_to_h_walk2b() {
    // Spec §5c *The letter mask*: mask {B … H} = 0x7f00.
    let e = a_zero_tail(A_BH);
    assert_eq!(mask_of(&e), A_BH);
    assert_eq!(
        a_words(&e),
        format!("avocado {} awful", ["abandon"; 22].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "35086045");
    assert_eq!(
        a_grown_mask(&x, 0, A_BH),
        a_list(
            "B 270059 edf4d585, C 270063 3bb9a13d, D 270034 0c439bc3, E 270043 a03b7fac, F 270038 5808d2f6, G 270031 89058b16, H 270042 30683f6d"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BH),
        a_list(
            "B 274125 f3a6e61a, C 274145 d7db3e82, D 274128 73a13099, E 274140 fd0e2aee, F 274124 def5f257, G 274148 23f8adb9, H 274170 3954c284"
        )
    );
}

#[test]
fn w14s1_mask_reading_b_to_p_walk2b() {
    // Spec §5c *The letter mask*: mask {B … P} = 0x7fff.
    let e = a_zero_tail(A_FULL);
    assert_eq!(mask_of(&e), A_FULL);
    assert_eq!(
        a_words(&e),
        format!("avocado yellow {} apart", ["abandon"; 21].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "919d98ca");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270058 3d5b4c4b, C 270039 5a106fc8, D 270041 73d7812a, E 270029 9733e67d, F 270037 3c41afef, G 270033 94f46238, H 270036 1ad1868d, I 270038 6e65f2b5, J 270040 b9b773af, K 270055 b5d452db, L 270034 e5f6defb, M 270028 8316751f, N 270035 3fbd5a1e, O 270032 e62342f5, P 270052 4073cda3"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274131 9deb8263, C 274158 c40b4ca1, D 274128 80f29fb0, E 274159 21a4f1ce, F 274216 421e1cb8, G 274142 5ab647fe, H 274152 0a2152b3, I 274141 3c463182, J 274147 f9bbf996, K 274130 c8b34a61, L 274138 c0b413d1, M 274126 3435835b, N 274140 923514c1, O 274124 fff7a19b, P 274132 41468f61"
        )
    );
}

/// The spec's coins draws: 237 flips, flip i = i mod 2 (T H T H …).
fn a_coins() -> String {
    (0..237)
        .map(|i| if i % 2 == 1 { 'H' } else { 'T' })
        .collect()
}

/// The spec's dice draws: 99 rolls, `123456 ×16` then `123`.
fn a_dice() -> String {
    format!("{}123", "123456".repeat(16))
}

/// The spec's pills draws: the BIP-39 English list's first 22 words.
fn a_pills() -> String {
    mr_codec::seeds::SeedLanguage::English.words()[..22].join(" ")
}

#[test]
fn w14s1_root_source_coins_walk2b() {
    // Spec §5c *Entropy for a root*, `--from coins`, mask {B, D}.
    let e = root::draws_entropy(Source::Coins, &a_coins(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "67db4865");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270060 40e06d27, D 270032 42c7e1c0")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274186 0cb706c7, D 274155 5c29f446")
    );
}

#[test]
fn w14s1_root_source_dice_walk2b() {
    // Spec §5c *Entropy for a root*, `--from dice`, mask {B, D}: "each D as
    // fold I's chain gave it: no D lies before B's index".
    let e = root::draws_entropy(Source::Dice, &a_dice(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "432124d8");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270035 61a31759, D 270052 16d7c917")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274127 d5576a9e, D 274162 07583433")
    );
}

#[test]
fn w14s1_root_source_pills_walk2b() {
    // Spec §5c *Entropy for a root*, `--from pills`: mask {B, D}, then the
    // same 22 draws with `--letters B,C,D,E,F,G,H`.
    let e = root::draws_entropy(Source::Pills, &a_pills(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "7a39df0e");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270037 5c91eaeb, D 270028 a916280f")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274132 bb0aa54e, D 274129 46a4e342")
    );
    let e = root::draws_entropy(Source::Pills, &a_pills(), A_BH).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "128017c0");
    assert_eq!(
        a_grown_mask(&x, 0, A_BH),
        a_list(
            "B 270043 8c6cf00c, C 270051 68fff2c8, D 270041 d1308582, E 270055 5207b522, F 270039 4dce373d, G 270042 cea85f2b, H 270031 7efcf7b0"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BH),
        a_list(
            "B 274152 d572f94b, C 274144 0a307de7, D 274137 4e7eb7f3, E 274136 a05cc44f, F 274127 62241dd4, G 274138 ff780f30, H 274133 17a6f610"
        )
    );
}

#[test]
fn w14s1_root_passphrase_trezor_walk2b() {
    // Spec §5c *Passphrases*: the dice root (mask {B, D}) with `TREZOR`.
    let e = root::draws_entropy(Source::Dice, &a_dice(), A_BD).unwrap();
    let x = root::root_master(&e, "TREZOR").unwrap();
    assert_eq!(a_fp(&x), "a80f1dc9");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270036 73577dbe, D 270028 7516dd09")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274145 c65831a8, D 274129 f8de7d15")
    );
}

// ---- the horizon's high bit ------------------------------------------------

#[test]
fn w14s1_hdr_horizon_six_bits() {
    // Spec §3 *Horizon*: "its 5 low bits are written first, as before, then
    // its high bit".
    for y in 11u8..=63 {
        let h = Header {
            horizon: Some(y),
            ..base()
        };
        let s = enc(&h).to_bit_string();
        // After the version and the 8 card flags.
        let six = &s[A_VB + 8..A_VB + 14];
        assert_eq!(six, format!("{:05b}{}", y & 31, y >> 5), "{y}");
        assert_eq!(
            dec(&enc(&h).to_symbols()).unwrap().header.horizon,
            Some(y),
            "{y}"
        );
        if y <= 31 {
            // Fold I's 6 bits: y in 5 bits, then the floor flag 0.
            assert_eq!(six, format!("{y:05b}0"), "{y}");
        }
    }
    let e = Header {
        horizon: Some(64),
        ..base()
    }
    .encode(&MaskRows)
    .unwrap_err();
    assert_eq!(
        e,
        Error::HeaderEncode("horizon 64 does not fit 6 bits".into())
    );
    assert!(
        e.to_string().contains("horizon 64 does not fit 6 bits"),
        "{e}"
    );
}

#[test]
fn w14s1_hdr_horizon_too_small_after_high_bit() {
    // Spec §3 *Horizon*: "a value of 0 … 10 is refused, once both parts are
    // read".
    for y in [0u64, 10] {
        let raw = Raw {
            horizon: Some((y, false)),
            ..Raw::default()
        };
        let e = raw.decode().unwrap_err();
        assert_eq!(e, Error::HorizonTooSmall(y as u8));
        assert_eq!(e.to_string(), format!("a horizon of {y} {A_TOO_SMALL}"));
        let raw = Raw {
            horizon: Some((y, true)),
            ..Raw::default()
        };
        assert_eq!(
            raw.decode().unwrap().header.horizon,
            Some(y as u8 + 32),
            "{y} with the high bit"
        );
    }
    // Version 0 and only the horizon flag set.
    let head = format!(
        "{}{}",
        "0".repeat(A_VB),
        (0..8)
            .map(|i| if i == card_flag::HORIZON { '1' } else { '0' })
            .collect::<String>()
    );
    // 3 symbols: cut inside the 5 low bits, whatever its 4 bits of them hold.
    for low4 in 0..16u8 {
        let bits = format!("{head}{low4:04b}");
        assert_eq!(bits.len(), 15);
        let e = dec(&a_symbols(&bits)).unwrap_err();
        assert_eq!(e, Error::HeaderTruncated("horizon"), "{bits}");
        assert_eq!(
            e.to_string(),
            "the card header ends inside its horizon field"
        );
    }
    // 4 symbols: 5 low bits 10 and the 4 bits after them 0 (the first of
    // them the high bit, 0): a horizon of 10.
    let bits = format!("{head}010100000");
    assert_eq!(bits.len(), 20);
    let e = dec(&a_symbols(&bits)).unwrap_err();
    assert_eq!(e, Error::HorizonTooSmall(10));
    assert_eq!(e.to_string(), format!("a horizon of 10 {A_TOO_SMALL}"));
}

#[test]
fn w14s1_hdr_no_floor_refusal() {
    // Spec §3 *Reserved flags*: the bit after the horizon's 5 low bits is
    // the horizon's high bit; "No refusal reads it".
    let raw = Raw {
        horizon: Some((20, true)),
        ..Raw::default()
    };
    assert_eq!(raw.decode().unwrap().header.horizon, Some(52));
    // Canonical rule 1 refuses only both link flags: the bit set on a
    // successor and an addendum decodes as horizon 52; on N, a first card
    // with no epoch axis, the header decodes and the payload's horizon rule
    // refuses it, the bit set as clear.
    let mut s = f::spec("N");
    s.horizon = Some(20);
    let clear = s.decode(&f::payloads("N")).unwrap_err();
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    s.floor = true;
    assert_eq!(s.decode(&f::payloads("N")).unwrap_err(), clear);
    for n in ["S", "A"] {
        let mut s = f::spec(n);
        s.horizon = Some(20);
        s.floor = true;
        assert_eq!(
            s.decode(&f::payloads(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"))
                .header
                .horizon,
            Some(52),
            "{n}"
        );
    }
    let mut s = f::spec("S");
    s.addendum_flag = Some(true);
    s.horizon = Some(20);
    s.floor = true;
    f::refused(
        s.decode(&f::payloads("S")),
        Error::SuccessorAndAddendum,
        "malformed: the successor and addendum flags are both set",
    );
    // The horizon is outside the set id's preimage: horizon 52 and horizon
    // 20 give one set id, two digests.
    let card = |high: bool| {
        let mut s = f::spec("S");
        s.horizon = Some(20);
        s.floor = high;
        s.decode(&f::payloads("S")).unwrap()
    };
    let (c20, c52) = (card(false), card(true));
    assert_eq!(c20.header.horizon, Some(20));
    assert_eq!(c52.header.horizon, Some(52));
    assert_eq!(c52.set_id(), c20.set_id());
    assert_ne!(c52.digest(), c20.digest());
}

#[test]
fn w14s1_hdr_horizon_vectors() {
    // Spec §3 *Horizon*: "a valid card of horizon 52 (before W-14 stage 1
    // the floor-flag vector, refused as malformed)"; 42 and 63 decoded; 10
    // refused.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors");
    let read = |n: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{n}.json"))).unwrap())
            .unwrap()
    };
    let decode = |n: &str| {
        let syms: Vec<u8> = read(n)["symbols"]
            .as_str()
            .unwrap()
            .chars()
            .map(|c| mr_codec::codex32::ALPHABET.find(c).unwrap() as u8)
            .collect();
        header::decode(&syms, &PresetOnly)
    };
    for (n, y) in [
        ("m4_hdr_vec_horizon_52_high_bit", 52u8),
        ("m4_hdr_vec_horizon_42_high_bit", 42),
        ("m4_hdr_vec_horizon_63", 63),
    ] {
        assert_eq!(decode(n).unwrap().header.horizon, Some(y), "{n}");
        assert_eq!(read(n)["decode"]["ok"], true, "{n}");
        assert_eq!(read(n)["decode"]["header"]["horizon"], y, "{n}");
    }
    let n = "m4_hdr_vec_horizon_10_refused";
    let e = decode(n).unwrap_err();
    assert_eq!(e, Error::HorizonTooSmall(10));
    let text = format!("a horizon of 10 {A_TOO_SMALL}");
    assert_eq!(e.to_string(), text);
    assert_eq!(read(n)["decode"]["refusal"], text.as_str());
    // The manifest names these four and no floor-flag vector; so does the
    // corpus the build writes.
    let manifest = read("manifest");
    let names: Vec<&str> = manifest["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    let built: Vec<&str> = mr_codec::corpus_m4::vectors()
        .iter()
        .map(|v| v.name)
        .collect();
    for n in [
        "m4_hdr_vec_horizon_52_high_bit",
        "m4_hdr_vec_horizon_42_high_bit",
        "m4_hdr_vec_horizon_63",
        "m4_hdr_vec_horizon_10_refused",
    ] {
        assert!(names.contains(&n), "manifest lacks {n}");
        assert!(built.contains(&n), "corpus_m4 lacks {n}");
    }
    assert!(!names.contains(&"m4_hdr_vec_floor_flag_refused"));
    assert!(!built.contains(&"m4_hdr_vec_floor_flag_refused"));
}

#[test]
fn w14s1_hdr_cards_unchanged_at_31_or_less() {
    // Spec §3 *Horizon*: "a value of 31 or less writes the same 6 bits as
    // before W-14 (high bit 0), so no card made before changes". Every file
    // of the corpus but the four horizon vectors, the floor-flag vector, the
    // manifest and the two identity files (walk 2b's) is byte-identical to
    // its file at the base `96fcc847` (spec PR 112).
    const EXCEPT: [&str; 8] = [
        "m4_hdr_vec_horizon_52_high_bit.json",
        "m4_hdr_vec_horizon_42_high_bit.json",
        "m4_hdr_vec_horizon_63.json",
        "m4_hdr_vec_horizon_10_refused.json",
        "m4_hdr_vec_floor_flag_refused.json",
        "manifest.json",
        "fold_i_identity.json",
        "fold_j1_identity.json",
    ];
    // Measured at the base with `git show 96fcc847:<path>` over every file
    // `git ls-tree --name-only 96fcc847 crates/mr-codec/tests/vectors/`
    // lists but EXCEPT (435 files), sorted by name, each hashed as
    // `name + "\n" + bytes` in turn (plan decision, review r1 M6).
    const BASE: &str = "1cf99298a4d45e3d769c4802db383509488255c52ac04f18676ebfb04d23aadb";
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| !EXCEPT.contains(&n.as_str()))
        .collect();
    names.sort();
    assert_eq!(names.len(), 435);
    let mut h = Sha256::new();
    for n in &names {
        h.update(n.as_bytes());
        h.update(b"\n");
        h.update(std::fs::read(dir.join(n)).unwrap());
    }
    let got = h.finalize().iter().fold(String::new(), |mut t, b| {
        let _ = write!(t, "{b:02x}");
        t
    });
    assert_eq!(got, BASE);
    for n in &EXCEPT[..4] {
        assert!(dir.join(n).is_file(), "{n} is missing");
    }
    assert!(
        !dir.join(EXCEPT[4]).exists(),
        "the floor-flag vector is back"
    );
}
````

#### Edit R209: `design/w14-tools/stage1steps.py` (append)

````
#!/usr/bin/env python3
# W-14 stage 1 build: the GREEN steps' checker (plan
# design/PLAN_build_w14-stage1.md, §5; step 1 writes it).
#
# Usage, from the root of the build's tree, after a step's nextest run:
#   python3 design/w14-tools/stage1steps.py <S> target/gate/<S>.log
# <S> is the step's letter (W, H, C, P or L). It reads the plan's §4.3
# table (one line per test the build writes or changes, its home step) and
# the run's log, and prints, in this order: the rows homed at or before <S>
# that fail; the failing tests the table does not hold; how many rows homed
# after <S> fail; the table's rows that did not run; then "step-ok" when the
# first, second and fourth are "none", else "step-FAIL". A test is matched
# by its function name (the last `::` part of nextest's name).
#
# What it does not cover: whether a row checks its rule (§4.3's Kills
# column, measured by the plan's author, says what each row catches); a
# test that passes by accident at an earlier step than its home is not
# reported (only a failure at or after its home is).
import re
import sys

ORDER = "WHCPL"


def main():
    s, log = sys.argv[1], sys.argv[2]
    if s not in ORDER:
        sys.exit("stage1steps: the step letter is one of " + ", ".join(ORDER))
    t = open("design/PLAN_build_w14-stage1.md", encoding="utf-8").read()
    t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
    t = t[: t.index("\n\n")]
    home = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[A-Za-z0-9_./-]+\.rs` \| ([WHCPL]) \|", t, re.M))
    lines = open(log, encoding="utf-8").read().splitlines()
    name = lambda l: re.sub(r".*\) ", "", l).strip().split("::")[-1]
    fails = {name(l) for l in lines if re.match(r"^ +FAIL \[", l)}
    ran = {name(l) for l in lines if re.match(r"^ +(PASS|FAIL) \[", l)}
    bad_old = sorted(f for f in fails if f in home and ORDER.index(home[f]) <= ORDER.index(s))
    other = sorted(f for f in fails if f not in home)
    later = sorted(f for f in fails if f in home and ORDER.index(home[f]) > ORDER.index(s))
    missing = sorted(r for r in home if r not in ran)
    print("rows homed at or before", s, "that fail:", bad_old or "none")
    print("other failing tests:", other or "none")
    print("later rows failing:", len(later))
    print("rows that did not run:", missing or "none")
    print("step-ok" if not bad_old and not other and not missing else "step-FAIL")


if __name__ == "__main__":
    main()
````

### 8.3 TRACE and the lint lists (letter E)

#### Edit E1: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10053 | horizon 5 bits + floor flag(0) iff horizon flag | (fold I FI-1 re-quote) the 5-bit horizon right after the 8 card flags, then the reserved floor bit | A | M4 | m4_hdr_horizon_field | |
````

````
| §3 *Shapes* | L11110 | "horizon 6 bits: 5, then the high bit iff horizon flag" | (W-14 stage 1 re-quote) the 6-bit horizon right after the 8 card flags, 11 … 63: its 5 low bits, then the high bit (pinned against the spec writer for every value; 25 → 110010, 52 → 101001) | A | M4 | m4_hdr_horizon_field | |
````

#### Edit E2: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10053 | horizon 5 bits + floor flag(0) | (fold I FI-1 re-quote) V: floor flag set refused as malformed; the horizon field follows the 8 card flags (canonical rule 1) | V | M4 | m4_hdr_reserved_floor_flag | |
````

````
| §3 *Shapes* | L11424 | "The bit after the horizon's 5 low bits (present only when the horizon flag is set, so a port does not look for it on a card with no horizon)" | (W-14 stage 1 re-quote) V: the former floor-flag bits, 5 low bits 20 with the bit after them set, decode as horizon 52, and the writer writes those bits for 52; without the horizon flag the same bit is one of shape block 0's flags | V | M4 | m4_hdr_reserved_floor_flag | |
````

#### Edit E3: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 create | L7736 | "`create` and `upgrade` refuse `--horizon` below 11, with no override" | horizon < 11 refused; prints heir scan | P | M13a | m13a_create_horizon_lt11_refused |  |
````

````
| §7 create | L7736 | "`create` and `upgrade` refuse `--horizon` below 11, with no override" | horizon < 11 refused; 11 and 32 print the heir scan; 64 refused "`--horizon 64`: the horizon field holds 11 … 63 years (§3)" (W-14 stage 1) | P | M13a | m13a_create_horizon_lt11_refused |  |
````

#### Edit E4: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L11121-11128 | "1 the successor and addendum flags both set" | (fold J J1 re-quote) canonical rule 1: both flags "malformed: the successor and addendum flags are both set"; the floor flag "malformed: reserved flag set on a v1 card"; the addendum flag without the shape-table flag "malformed: an addendum card without the shape table"; the successor or the addendum flag without the path-convention flag "malformed: a successor card without the path convention" / "malformed: an addendum card without the path convention"; the bundle flag with the addendum flag "malformed: an addendum card with a bundle list"; each when the later of its two flags is read | D | FI-1 | fi_card_canon_1_successor_addendum_floor_refused | |
````

````
| §3 *Shapes* | L11121-11128 | "1 the successor and addendum flags both set" | (fold J J1 re-quote) canonical rule 1: both flags "malformed: the successor and addendum flags are both set"; the bit after the horizon's 5 low bits, fold I's floor flag, refused by no rule since W-14 stage 1 (the horizon's high bit: this first card, with no epoch axis, gets the payload's horizon refusal with it set exactly as with it clear); the addendum flag without the shape-table flag "malformed: an addendum card without the shape table"; the successor or the addendum flag without the path-convention flag "malformed: a successor card without the path convention" / "malformed: an addendum card without the path convention"; the bundle flag with the addendum flag "malformed: an addendum card with a bundle list"; each when the later of its two flags is read | D | FI-1 | fi_card_canon_1_successor_addendum_floor_refused | |
````

#### Edit E5: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L13497-13504 | "the BIP-85 test xprv, full-mask loop, mainnet B 270052" | `chain()` unit vector (1): the BIP-85 test xprv, mask {B … P}, mainnet B 270052 … P 270230 and signet B 274141 … P 274361, each link the BIP-85 24-word child at its index with its letter and fingerprint | V | FI-2 | fi_chain_bip85_test_xprv_full_mask_mainnet_signet | |
| §5c *Root mode* | L13505-13512 | "abandon ×23 art (fp 5436d724), full-mask loop, mainnet B 270028 df53676e (the base itself, the inclusive edge)" | `chain()` unit vector (2): `abandon ×23 art`, mask 0, chained over {B … P}: mainnet B 270028 (the base, inclusive), C 270040, D 270053, P 270220; signet B 274135, P 274355, with fingerprints | V | FI-2 | fi_chain_abandon_art_full_mask_base_inclusive | |
| §5c *Root mode* | L13476-13479 | "both count toward the window" | a miss (invalid k, or an invalid child master) spends its index, never retried: an injected miss at B's index moves B to the next B; the window that just reaches it finds it, one index less refuses T3; a child-master miss at another letter's index changes nothing | A | FI-2 | fi_chain_two_miss_rules_count_toward_window | |
| §5c *Root mode* | L13493-13494 | "root <n>'s chain passes index <b+4095> without letter <L>" | T3: the BIP-85 test key's full-mask chain in a window of 203 indexes passes, 202 refused "root 1's chain passes index 270229 without letter P"; signet window 1 names 274124; `create`'s root <n> renumbered | P | FI-2 | fi_chain_t3_window_exhausted | |
| §5c *Root mode* | L13488-13490 | "on mask {B, D}, --letters D gives D at B's successor index, never D's first index from the base" | the zero-tail {B, D} root: B 270081, D 270094 (after B), and the chain of mask {D} alone finds D at another, earlier index | A | FI-2 | fi_chain_letters_filter_d_at_b_successor_index | |
| §5c *Root mode* | L13520-13531 | "mask bit for letter L (B = 1 … P = 15) is entropy bit 3 + L" | letter A in bits 0–3, the mask in bits 4–18 (B first), the 237 draws in bits 19–255; `mask_of` reads it back; word 1 = mask >> 8 (block A), word 2 = ((mask & 0xFF) << 3) + r, for each single letter and four wider masks | A | FI-2 | fi_mask_bits_word1_word2_layout | |
| §5c *Root mode* | L13543-13545 | "mask {B, D} = 0x5000: entropy 0a00…00, words anxiety abandon ×22 actual, master fp e99e4776" | mask-reading vector {B, D}: words, fp e99e4776, mainnet B 270081 c8ebb7a4, D 270094 25cc4bda; signet B 274150 f7df795e, D 274154 5cb89c21 | V | FI-2 | fi_mask_reading_bd_vector | |
| §5c *Root mode* | L13546-13551 | "Mask {B … H} = 0x7f00: avocado abandon ×22 awful, fp 35086045" | mask-reading vector {B … H}: every link's index and fingerprint, mainnet and signet | V | FI-2 | fi_mask_reading_b_to_h_vector | |
| §5c *Root mode* | L13552-13554 | "Mask {B … P} = 0x7fff: avocado yellow abandon ×21 apart, fp 919d98ca" | mask-reading vector {B … P}: fp 919d98ca, mainnet B 270058 3d5b4c4b … P 270510 8d790e2f, signet B 274131 9deb8263 … P 274392 bbc08158 | V | FI-2 | fi_mask_reading_b_to_p_vector | |
| §5c *Root mode* | L13653 | "root <n> has letter <L>: a root is made with letter A" | T4: a letter-B root as words (root 2) and as its ms1 string refused with its letter; a letter-P root too | P | FI-2 | fi_root_t4_letter_not_a_refused | |
| §5c *Root mode* | L13532-13533 | "root <n> makes no letter: its mask is empty" | T4m: a letter-A root of mask 0 refused; `abandon ×23 art` refused by T4m before the published-tail check; `mr root` with an empty mask | P | FI-2 | fi_root_t4m_empty_mask_refused | |
| §5c *Root mode* | L13623-13627 | "fp 67db4865; mainnet B 270060 40e06d27, D 270076 e87d9f4a" | coins vector: T H T H … under {B, D}: entropy `0a000aaa…aa`, its words, H/T and 1/0 alike, whitespace ignored; fp 67db4865 and its four links | V | FI-2 | fi_root_source_coins_vector | |
| §5c *Root mode* | L13628-13636 | "99 rolls 123456 ×16 then 123" | dice vector: the roll string's SHA-256, entropy, words, fp 432124d8 and its four links; separators ignored | V | FI-2 | fi_root_source_dice_vector | |
| §5c *Root mode* | L13637-13649 | "The same 22 draws with --letters B,C,D,E,F,G,H" | pills vector: entropy, words, fp 7a39df0e and its four links; the same draws under {B … H}: `avocado abandon abandon absurd … beef arm`, fp 128017c0, B and H mainnet and signet | V | FI-2 | fi_root_source_pills_vector_and_letters_b_to_h | |
````

````
| §5c *Root mode* | L14692 | "the BIP-85 test xprv (master fp 627ef3a6; not a letter-A seed: walk 2b only), every letter: mainnet B 270052 0060911c" | walk 2b unit vector (1) (W-14 stage 1): the BIP-85 test xprv, every letter B … P through `grown`: mainnet B 270052 … P 270041 and signet B 274141 … P 274166, each child the BIP-85 24-word child at its index with its letter and fingerprint; `GROWN_BASE` 270028, `GROWN_WINDOW` 4096 | V | FI-2 | fi_chain_bip85_test_xprv_full_mask_mainnet_signet | |
| §5c *Root mode* | L14704 | "abandon ×23 art (fp 5436d724; its mask is 0, so T4m refuses it as a root: walk 2b only), every letter: mainnet B 270028 df53676e (the base itself)" | walk 2b unit vector (2) (W-14 stage 1): `abandon ×23 art`, mask 0, every letter B … P through `grown`: mainnet B 270028 (the base, inclusive), C 270040, D 270035, P 270081; signet B 274135, P 274125, with fingerprints | V | FI-2 | fi_chain_abandon_art_full_mask_base_inclusive | |
| §5c *Root mode* | L14653 | "a miss spends its index" | a miss (invalid k, or an invalid child master) spends its index, never retried: an injected miss at B's index (270052, `grown_probe`, letter B) moves B to the next B; the window that just reaches it finds it, one index less refuses T3g; a child-master miss at another letter's index changes nothing | A | FI-2 | fi_chain_two_miss_rules_count_toward_window | |
| §5c *Root mode* | L14674 | "root <n>'s grown window passes index <b+4095> without letter <L>" | T3g (W-14 stage 1): the BIP-85 test key's P (270041, base + 13) in a window of 14 indexes passes, 13 refused "root 1's grown window passes index 270040 without letter P"; signet window 1 names 274124 for B; `create`'s root <n> renumbered | P | FI-2 | fi_chain_t3_window_exhausted | |
| §5c *Root mode* | — | (walk 2b, W-14 stage 1) | **RETIRED by W-14 stage 1** (walk 2b shares no counter between letters; replaced by `w14s1_child_letters_d_alone_same_d`); was: the zero-tail {B, D} root: B 270081, D 270094 (after B), and the chain of mask {D} alone finds D at another, earlier index | A | FI-2 | fi_chain_letters_filter_d_at_b_successor_index | |
| §5c *Root mode* | L13520-13531 | "mask bit for letter L (B = 1 … P = 15) is entropy bit 3 + L" | letter A in bits 0–3, the mask in bits 4–18 (B first), the 237 draws in bits 19–255; `mask_of` reads it back; word 1 = mask >> 8 (block A), word 2 = ((mask & 0xFF) << 3) + r, for each single letter and four wider masks | A | FI-2 | fi_mask_bits_word1_word2_layout | |
| §5c *Root mode* | L13543-13545 | "mask {B, D} = 0x5000: entropy 0a00…00, words anxiety abandon ×22 actual, master fp e99e4776" | mask-reading vector {B, D}: words, fp e99e4776, its walk 2b children (W-14 stage 1): mainnet B 270081 c8ebb7a4, D 270045 aad17b2f; signet B 274150 f7df795e, D 274126 a019e1fc | V | FI-2 | fi_mask_reading_bd_vector | |
| §5c *Root mode* | L13546-13551 | "Mask {B … H} = 0x7f00: avocado abandon ×22 awful, fp 35086045" | mask-reading vector {B … H}: every child's index and fingerprint under walk 2b (W-14 stage 1), mainnet and signet | V | FI-2 | fi_mask_reading_b_to_h_vector | |
| §5c *Root mode* | L13552-13554 | "Mask {B … P} = 0x7fff: avocado yellow abandon ×21 apart, fp 919d98ca" | mask-reading vector {B … P}: fp 919d98ca, walk 2b (W-14 stage 1): mainnet B 270058 3d5b4c4b … P 270052 4073cda3, signet B 274131 9deb8263 … P 274132 41468f61 | V | FI-2 | fi_mask_reading_b_to_p_vector | |
| §5c *Root mode* | L13653 | "root <n> has letter <L>: a root is made with letter A" | T4: a letter-B root as words (root 2) and as its ms1 string refused with its letter; a letter-P root too | P | FI-2 | fi_root_t4_letter_not_a_refused | |
| §5c *Root mode* | L13532-13533 | "root <n> makes no letter: its mask is empty" | T4m: a letter-A root of mask 0 refused; `abandon ×23 art` refused by T4m before the published-tail check; `mr root` with an empty mask | P | FI-2 | fi_root_t4m_empty_mask_refused | |
| §5c *Root mode* | L14850 | "fp 67db4865; mainnet B 270060 40e06d27, D 270032 42c7e1c0" | coins vector: T H T H … under {B, D}: entropy `0a000aaa…aa`, its words, H/T and 1/0 alike, whitespace ignored; fp 67db4865 and its four walk 2b children (signet D 274155 `5c29f446`) | V | FI-2 | fi_root_source_coins_vector | |
| §5c *Root mode* | L13628-13636 | "99 rolls 123456 ×16 then 123" | dice vector: the roll string's SHA-256, entropy, words, fp 432124d8 and its four links; separators ignored | V | FI-2 | fi_root_source_dice_vector | |
| §5c *Root mode* | L13637-13649 | "The same 22 draws with --letters B,C,D,E,F,G,H" | pills vector: entropy, words, fp 7a39df0e and its four walk 2b children; the same draws under {B … H}: `avocado abandon abandon absurd … beef arm`, fp 128017c0, B and H mainnet and signet (walk 2b, W-14 stage 1) | V | FI-2 | fi_root_source_pills_vector_and_letters_b_to_h | |
````

#### Edit E6: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L14084-14089 | "the dice root above (mask {B, D}) with passphrase TREZOR" | the dice root with `TREZOR`: fp a80f1dc9 (432124d8 without); mainnet B 270036 73577dbe, D 270041 5862ffdd; signet B 274145 c65831a8, D 274185 e8ee5bce | V | FI-2 | fi_root_passphrase_trezor_vector | |
````

````
| §5c *Root mode* | L14084-14089 | "the dice root above (mask {B, D}) with passphrase TREZOR" | the dice root with `TREZOR`: fp a80f1dc9 (432124d8 without); walk 2b (W-14 stage 1): mainnet B 270036 73577dbe, D 270028 7516dd09; signet B 274145 c65831a8, D 274129 f8de7d15 | V | FI-2 | fi_root_passphrase_trezor_vector | |
````

#### Edit E7: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L13488-13490 | "on mask {B, D}, --letters D gives D at B's successor index" | FX1 with `--letters D`: D's words only; on J1's card, seat @1's line names D's index on the whole chain, and seat @0 has no line | A | FI-3 | fi_mr_child_letters_filter_d_at_b_successor_index | |
````

````
| §5c *Root mode* | — | (walk 2b, W-14 stage 1) | **RETIRED by W-14 stage 1** (walk 2b shares no counter between letters; replaced by `w14s1_child_letters_d_alone_same_d`); was: FX1 with `--letters D`: D's words only; on J1's card, seat @1's line names D's index on the whole chain, and seat @0 has no line | A | FI-3 | fi_mr_child_letters_filter_d_at_b_successor_index | |
````

#### Edit E8: `design/TRACE_mr_v0_1.md` (replace)

````
| (plan D3a) | — | (plan D3a) | (guard) `verify --keys` of J1's card (K = 1): stdout equals HEAD's, copied as a literal, the set id and digest masked | O | FI-4 | fi_verify_one_shape_card_output_byte_unchanged | |
````

````
| (plan D3a) | — | (plan D3a) | (guard) `verify --keys` of J1's card (K = 1): stdout equals HEAD's, copied as a literal, the set id and digest masked (W-14 stage 1: the policy id and the two seat checks walk 2b's, measured on the stage 1 code) | O | FI-4 | fi_verify_one_shape_card_output_byte_unchanged | |
````

#### Edit E9: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 `create` | L20706 | "has, for a seat whose letter is in a mask, its tail" | J1 with only @0's key: the "has no key" text with the `mr child` tail and the sitting wipe clause; a seat whose letter is in no mask keeps today's text | O | FI-6 | fi_create_root_has_no_key_tail | |
````

````
| §7 `create` | L20706 | "has, for a seat whose letter is in a mask, its tail" | J1 with only @0's key: the "has no key" text with the `mr child --network <net> --letters D` tail (W-14 stage 1) and the sitting wipe clause; run what you print (no card), the root typed at its prompt: exit 0, D's words only; a seat whose letter is in no mask keeps today's text | O | FI-6 | fi_create_root_has_no_key_tail | |
````

#### Edit E10: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 `create` | L20804 | "rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing root <n>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0" | the root rehearsal line whole per root, its pointer "Rehearsing the root" and then the wipe line | O | FI-7 | fi_kits_root_rehearsal_line | |
| §7 `create` | L20800-20817 | "the T8 line and the **root rehearsal line**" | the creator's notes carry the one-root print, the T8 line per root, the export-with-no-passphrase line, the history-off line (before the first `mr child` line), the wipe line and the destroy line, each from its one constant | O | FI-7 | fi_kits_creator_notes_t8_destroy_history_off_wipe_lines | |
| §7 `create` | L20859 | "with `--letters` filled with **the creator's own letters only** (her role's root-made letters less every heir's" | the J11 line: J1 `--letters B`; J3 `--letters B,C,E,F,H`; none in an heir's kit | O | FI-7 | fi_kits_j11_line_own_letters_only | |
| §7 `create` | L20818 | "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words" | (rewritten by fold J slice J2, §5e) the one later-card line, its pointer "Restoring from the root plate" inside its parenthesis, ending "give `create` `--root-letters <list>` on every later card of this set" with <list> the run's mask letters (J1's FX1 {B, D}: "B,D"), then AT31 on the next line | O | FI-7 | fi_kits_later_card_line | |
````

````
| §7 `create` | L27186 | "rehearse yearly, on the offline computer: `mr child --check --network <net> --letters <letters> MR1_CARD`, typing root <n>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0" | the root rehearsal line whole per root, `--letters` T8's for that root (J1 `B,D`; J3b root 1 `B,C,D,G,H`, root 2 `E,F`), its pointer "Rehearsing the root" and then the wipe line; run what you print: each line's command, MR1_CARD the card's strings, that root's plate at its prompt: exit 0 | O | FI-7 | fi_kits_root_rehearsal_line | |
| §7 `create` | L20800-20817 | "the T8 line and the **root rehearsal line**" | the creator's notes carry the one-root print, the T8 line per root (with that root's `--letters`; run what you print: each T8 command, the card's strings and that root's plate: exit 0), the export-with-no-passphrase line, the history-off line (before the first `mr child` line), the wipe line and the destroy line, each from its one constant | O | FI-7 | fi_kits_creator_notes_t8_destroy_history_off_wipe_lines | |
| §7 `create` | L20859 | "with `--letters` filled with **the creator's own letters only** (her role's root-made letters less every heir's" | the J11 line: J1 `--letters B`; J3 `--letters B,C,E,F,H`; none in an heir's kit | O | FI-7 | fi_kits_j11_line_own_letters_only | |
| §7 `create` | L20818 | "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words" | (rewritten by fold J slice J2 and W-14 stage 1, §5e *The later-card line on every card*) the one later-card line, its pointer "Restoring from the root plate" inside its parenthesis, ending "this set has 1 root: give `create` on every later card of this set these flags, …: `--root-letters B,D --grown none`, and `mr lost-or-stolen` on this set the same flags" (J1's FX1 {B, D}; the test pins the line whole, the spec's text; its flags are run by `w14s1_later_card_line_root_run`), then AT31 on the next line | O | FI-7 | fi_kits_later_card_line | |
````

#### Edit E11: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L14060-14068 | "each line that mentions the root's passphrase (the passphrase line, the layout note, the offline-guessing note, the index line and the root rehearsal line) prints in every `--root` run" | the same fixture root with and without a passphrase: the passphrase line, layout note, offline-guessing note, root-plate note, root rehearsal line and label byte-identical; the index line differs | O | FI-7 | fi_kits_named_lines_identical_with_and_without_passphrase | |
````

````
| §5c *Root mode* | L14060-14068 | "each line that mentions the root's passphrase (the passphrase line, the layout note, the offline-guessing note, the index line and the root rehearsal line) prints in every `--root` run" | the same fixture root with and without a passphrase: the passphrase line, layout note, offline-guessing note, root-plate note, root rehearsal line (`--letters B,D`) and label byte-identical; the index line differs; run what you print: each run's rehearsal command, its card's strings, the root's plate with that run's passphrase: exit 0 | O | FI-7 | fi_kits_named_lines_identical_with_and_without_passphrase | |
````

#### Edit E12: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 `create` *Root mode: day-0 checks* | L20944-20951 | "on the offline computer, with root <n> read from its plate, run `mr child --check --network <net> MR1_CARD` at this sitting" | J1: T8 whole in the checklist; J3b: one line per root, in root order | O | FI-8 | fi_checklist_t8_line | |
````

````
| §7 `create` *Root mode: day-0 checks* | L27344 | "on the offline computer, with root <n> read from its plate, run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting" | J1: T8 whole in the checklist, `--letters B,D`; J3b: one line per root, in root order, `--letters B,C,D,G,H` and `--letters E,F`; run what you print: each T8 command, MR1_CARD the card's strings, its root's plate at its prompt: exit 0 | O | FI-8 | fi_checklist_t8_line | |
````

#### Edit E13: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 `create` *Root mode: day-0 checks* | L20944-20947 | "typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat" | J1, T8 run as printed: the root plate typed as its ms1 string, then as its words, exits 0 | P | FI-8 | fi_checklist_t8_root_plate_as_ms1_and_words | |
| §7 `create` *Root mode: day-0 checks* | L20932-20934 | "for every heir seat whose words this run printed: after the words prefix" | J1, the heir plate check run as printed with Bob's plate string and the bag's key: exit 0, seat @0 and seat @1 filled | P | FI-8 | fi_checklist_j1_heir_plate_check_passes | |
| §7 `create` *Root mode: day-0 checks* | L20953-20965 | "or that run's re-run after a T8 or T20 failure whose card was destroyed before any deposit" | J1c: T20 with seed C's words exits 1 (its signer took a passphrase before its first export); the re-run with a clean record prints the same root plate and heir plate, T8 exits 0 on the kept plate, T20 exits 0 with a `record` line for seat @2 | A | FI-8 | fi_checklist_remake_after_t20_failure_same_strings | |
````

````
| §7 `create` *Root mode: day-0 checks* | L27346 | "typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat" | J1, T8 run as printed (`--letters B,D`): the root plate typed as its ms1 string, then as its words, exits 0 with "letter B: matched" and "letter D: matched" | P | FI-8 | fi_checklist_t8_root_plate_as_ms1_and_words | |
| §7 `create` *Root mode: day-0 checks* | L20932-20934 | "for every heir seat whose words this run printed: after the words prefix" | J1, the heir plate check run as printed with Bob's plate string and the bag's key: exit 0, seat @0 and seat @1 filled | P | FI-8 | fi_checklist_j1_heir_plate_check_passes | |
| §7 `create` *Root mode: day-0 checks* | L20953-20965 | "or that run's re-run after a T8 or T20 failure whose card was destroyed before any deposit" | J1c: T20 with seed C's words exits 1 (its signer took a passphrase before its first export); the re-run with a clean record prints the same root plate and heir plate, T8 (`--letters B,D`) exits 0 on the kept plate, T20 exits 0 with a `record` line for seat @2 | A | FI-8 | fi_checklist_remake_after_t20_failure_same_strings | |
````

#### Edit E14: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10537 | "A card with both flags 0 (a first card) has no link field, so its bytes, set id, digest and display ids are those it had before fold J" | (guard) every card of `scripts/fold-i-identity.py`'s vectors and every M15 `GOLDEN` row's card: bytes, set id, digest and display ids equal HEAD's (literals copied at the J1 build's base) | V | FJ1 | fj1_first_card_bytes_unchanged | |
````

````
| §3 *Shapes* | L10537 | "A card with both flags 0 (a first card) has no link field, so its bytes, set id, digest and display ids are those it had before fold J" | (guard) every card of `scripts/fold-i-identity.py`'s vectors and every M15 `GOLDEN` row's card: bytes, set id, digest and display ids equal HEAD's (literals copied at the J1 build's base; W-14 stage 1: the base re-captured at `4fc748a6` under walk 2b, spec §11.1 *Vectors and tests that change*, and `stage1rebase.py`'s 18 values) | V | FJ1 | fj1_first_card_bytes_unchanged | |
````

#### Edit E15: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10804 | "stays reserved and must be 0" | (codec) N's header with a horizon and the floor flag set: "malformed: reserved flag set on a v1 card"; S and A decode (the successor and addendum flags are no longer reserved) | D | FJ1 | fj1_hdr_floor_flag_still_refused | |
````

````
| §3 *Shapes* | L11428 | "was fold I's reserved floor flag, which had to be 0; since W-14 stage 1 it is the horizon's high bit" | (codec; W-14 stage 1 re-quote) the bit after the horizon's 5 low bits is the horizon's high bit and no refusal reads it: N's header (a first card, no epoch axis) with 5 low bits 20 and the bit set gets the payload's no-epoch-axis refusal exactly as with the bit clear; S and A with it decode as horizon 52 (the successor and addendum flags are no longer reserved) | D | FJ1 | fj1_hdr_floor_flag_still_refused | |
````

#### Edit E16: `design/TRACE_mr_v0_1.md` (replace)

````
| §5d | L9720 | "every existing golden output that a card with room above 0 now changes" | (guard) every M15 `GOLDEN` run and each fold I journey run (J1, J3, J4) on its card: stdout and stderr equal HEAD's but for the lines J1 adds (AT1 or AT2, AT11, AT13, AT53, AT54, the slot-table line), each listed by test name in the build's TRACE notes | O | FJ1 | fj1_first_card_outputs_gain_only_j1_lines | |
````

````
| §5d | L9720 | "every existing golden output that a card with room above 0 now changes" | (guard) every M15 `GOLDEN` run and each fold I journey run (J1, J3, J4) on its card: stdout and stderr equal HEAD's but for the lines J1 adds (AT1 or AT2, AT11, AT13, AT53, AT54, the slot-table line), each listed by test name in the build's TRACE notes; W-14 stage 1 (base re-captured under walk 2b, spec §11.1): in each `--root` run, each root's T8 (kit note and closing checklist) and root rehearsal line with §7's `--letters`, and §5e's later-card line, each an exact base-line to head-line pair found once | O | FJ1 | fj1_first_card_outputs_gain_only_j1_lines | |
````

#### Edit E17: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L21780 | "A letter that no seat of any chain card given to the run has" | (produced by §5e *Root-made seats*, AT87c) RA's command with `--root-letters B,D,K`: exit 1, stderr exactly "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if K is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave K out"; RA's command with `--root-letters B,F` and `--sibling <N's strings>` in place of `--no-other-cards-on-these-paths` (F is a seat's letter only on J1's N, another set): exit 1, the same text with F in place of K; RSA: exit 0, its stdout holds AT28 with `--card <RS's strings> --card <RN's strings>` (D is on RN, retired); RSA without `--card RN`, and the same with `--root-letters B`: exit 1, stderr exactly AT90 "mr: card <dRS> replaced card <dRN>, which is not given: give card <dRN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given" (Fable whole-diff fold J create I-1) | P | FJ2 | fj2_root_letters_no_seat | |
| §5e | L21820 | "a letter left out keeps that seat's old-root seed on this card" | (produced by §5e *Root-made seats*, AT26b) RBR: exit 0, its stdout holds, before any prompt, the line "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card"; RS (no `--root`) and RA: no line of their stdout begins "`--root-letters" | P | FJ2 | fj2_root_letters_printed_back | |
| §5e | L21883 | "If any line \"root … made letters …\" in the kit notes of this set's cards" | (produced by §5e *Root-made seats*, AT26b and AT22, with the kit lines of a new-root successor; review r1 I4) RNR: exit 0, its creator kit notes hold the index line beginning "root 1 made letters E (" (RN's say B and D); RNR's successor with a third root keeping F: `mr create --network testnet --supersedes RNR --card RN --no-other-addenda --no-other-retired-cards --root - --root-first-card --root-letters B,D,E,F --seat-map G,F --replace @0 --word1 @0=<G1 of root_with_letters("G")> --keys @0=<its G0r2> @1=FX4.F1r1 --role alice=creator:G --role bob=heir:F --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("G")`: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all", nothing read from stdin; the same with `--root-letters B,D` (the first card's line alone): its stdout holds, before any prompt, exactly "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card" | P | FJ2 | fj2_root_letters_every_kit_line | |
| §5e | L21780 | "The letters your set's roots made, as every line" | (produced by §5e *Root-made seats*) `mr create --help` and `-h` each hold the `--root-letters` help whole | O | FJ2 | fj2_flag_root_letters_help | |
| §5e | L21780 | "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made" | (produced by §5e *Root-made seats*) RB, `--supersedes RB --no-other-addenda --root - --root-first-card --seat-map E,C,D --replace @0 --word1 @0=FX4.E1 --keys @0=FX4.E0r1 @1=C1r0 @2=D2r0` (roles as RB with `alice=creator:E`): exit 2, stderr holds exactly that text, nothing read from stdin | P | FJ2 | fj2_flag_root_letters_required_with_new_root | |
| §5e | L21746 | "`create --addendum-to` given `--root -` is refused, exit 1, with AT21" | (replaces `fj1_later_card_root_and_seat_map_usage`'s `--root` half) J1's A command with `--root -` and with `--root - --root-first-card`: exit 1, AT21 in its form without `--root-letters` (not T25, not clap's text), nothing read from stdin; its option (2) is the *Without `--root-letters`* form, not *No seat for a new root*; J1's A command with `--root -` and no `--seat-map`: exit 1, AT21, not T16; J1's S command with `--root -`: exit 2, AT23 (T25), nothing read from stdin | P | FJ2 | fj2_flag_root_with_later_card | |
| §5e | L21929 | "a root makes seeds at its first card only, so root <n> cannot back a new seat here" | (produced by §5e *AT21*, after the `--shapes` file is read, its bullets <n>, <free letters>, option (1)'s "…", <seats>, Letters and part 1b, 3, 4, 4a, 6, one backtick pair by §5e item 8, its consent-flag clause by §5e item 9) RBA: exit 1, stderr exactly one line: "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <RB's strings> --no-other-addenda --network testnet --root-letters B …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E and F, then run `mr create --supersedes <RB's strings> --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)"; nothing read from stdin | P | FJ2 | fj2_at21_text | |
| §5e | L21929 | "and run `mr create --addendum-to <card strings> <chain flags> …` without `--root`" | (run what you print, option (1)) AT21's option (1) command (the text inside its one backtick pair), its "…" filled as §5e's option (1) bullet lists it, from RBA (`--shapes RBA.shapes`, `--keys @0=FX5.B0r0 @3=G3r0`, `--word1 @3=G1`, RBA's roles, the tip, `--no-other-cards-on-these-paths`), and nothing else: exit 0, an addendum; it prints AT28 (`fj2_t21_at28_addendum`'s form, with <RBA'> and RB, and "letter B" in place of "any of letters B and D") | O | FJ2 | fj2_at21_option1_runs | |
| §5e | L21899 | "`--root - --root-first-card --seat-map <map>`" | (run what you print, option (2)) RBR (AT21 (2)'s command, the text inside its one backtick pair, KEY, WORD1 and <file> filled, and "…" as §5d and §5e item 9 list it (no consent flag: RBA's run was given none and RB was made with none; RBR needs none, since no seat spends alone in RB's or RBA's shape, and passes at once): the tip, the roles, the sibling answer, the kept seats' keys at round 1): exit 0; AT77 "seat @0: letter E replaces B, round 1: a new seed (seed replacement)"; AT9, in this order, exactly "shape 0 (id <id>): new on this card", "shape 1 (id <id>): new on this card" and "shape 0 (id <id>) of card <dRB>: dropped by this card: sweep its funds into a shape of this card" (RB's Fingerprints TLV and @0's new seed change shape 0's display id: §5d *Reports*, a room successor reports such a shape as dropped and new); `mr decode RBR` gives seats @0 … @3 letters E, C, D, F, rounds 1, 1, 1, 0 | O | FJ2 | fj2_at21_option2_runs | |
| §5e | L21929 | "any other added seat (a co-signer's, or one whose letter the run names nowhere) gets an ordinary seed at its new letter" | (produced by §5e *AT21*, Letters) RBAc: AT21 as `fj2_at21_text` but "make the new root with letters E, then run", "with the new person's seat added as seat @3, filled by an ordinary seed at F" and the same command (part 4a's `--keys @3=KEY --word1 @3=WORD1`, `--seat-map E,C,D,F`); run filled with an ordinary seed F at @3 (`--keys @3=F3r0 --word1 @3=F1`, `--role gina=cosigner:F`) and the root `root_with_letters("E")` (@0's KEY and WORD1 its child E's record at round 1 and first word, <file> RBR.shapes, and "…" as `fj2_at21_option2_runs`'s: the tip, `--role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D` beside gina's, the sibling answer and `--keys @1=C1r1 @2=D2r1`): exit 0 | P | FJ2 | fj2_at21_cosigner_seat_ordinary | |
| §5e | L21929 | "run this command again with `--root-letters <L>,<L>…`" | (produced by §5e *AT21*, Without `--root-letters`) RBAn: exit 1, AT21 whose option (2) reads exactly "(2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command", the line ending there; option (1)'s command without `--root-letters` | P | FJ2 | fj2_at21_without_root_letters | |
````

````
| §5e | L21780 | "A letter that no seat of any chain card given to the run has" | (produced by §5e *Root-made seats*, AT87c) RA's command with `--root-letters B,D,K`: exit 1, stderr exactly "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If K is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave K out"; RA's command with `--root-letters B,F` and `--sibling <N's strings>` in place of `--no-other-cards-on-these-paths` (F is a seat's letter only on J1's N, another set): exit 1, the same text with F in place of K; RSA: exit 0, its stdout holds AT28 with root 1's one command, `--letters B` and `--card <RS's strings> --card <RN's strings>` (D is on RN, retired); (run what you print) that command, taken from the printed line, stdin FX1: exit 0; RSA without `--card RN`, and the same with `--root-letters B`: exit 1, stderr exactly AT90 "mr: card <dRS> replaced card <dRN>, which is not given: give card <dRN> with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given" (Fable whole-diff fold J create I-1) | P | FJ2 | fj2_root_letters_no_seat | |
| §5e | L21820 | "a letter left out keeps that seat's old-root seed on this card" | (produced by §5e *Root-made seats*, AT26b) RBR: exit 0, its stdout holds, before any prompt, the line "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card"; RS (no `--root`) and RA: no line of their stdout begins "`--root-letters" | P | FJ2 | fj2_root_letters_printed_back | |
| §5e | L21883 | "names a letter that is not in its root's value here" | (produced by §5e *Root-made seats*, AT26b and AT22, with the kit lines of a new-root successor; review r1 I4) RNR: exit 0, its creator kit notes hold the index line beginning "root 1 made letters E (" (RN's say B and D); RNR's successor with a third root keeping F: `mr create --network testnet --supersedes RNR --card RN --no-other-addenda --no-other-retired-cards --root - --root-first-card --root-letters B,D,E,F --seat-map G,F --replace @0 --word1 @0=<G1 of root_with_letters("G")> --keys @0=<its G0r2> @1=FX4.F1r1 --role alice=creator:G --role bob=heir:F --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("G")`: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all", nothing read from stdin; the same with `--root-letters B,D` (the first card's line alone): its stdout holds, before any prompt, exactly "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card" | P | FJ2 | fj2_root_letters_every_kit_line | |
| §5e | L21780 | "The letters your set's roots made, on a later card of a set made with `--root`" | (produced by §5e *Root-made seats*) `mr create --help` and `-h` each hold the `--root-letters` help whole, after `--root-letters <[N:]L,…>` | O | FJ2 | fj2_flag_root_letters_help | |
| §5e | L21780 | "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made" | (produced by §5e *Root-made seats*) RB, `--supersedes RB --no-other-addenda --root - --root-first-card --seat-map E,C,D --replace @0 --word1 @0=FX4.E1 --keys @0=FX4.E0r1 @1=C1r0 @2=D2r0` (roles as RB with `alice=creator:E`): exit 2, stderr holds exactly that text, nothing read from stdin | P | FJ2 | fj2_flag_root_letters_required_with_new_root | |
| §5e | L21746 | "`create --addendum-to` given `--root -` is refused, exit 1, with AT21" | (replaces `fj1_later_card_root_and_seat_map_usage`'s `--root` half) J1's A command with `--root -` and with `--root - --root-first-card`: exit 1, AT21 in its form without `--root-letters` (not T25, not clap's text), nothing read from stdin; its option (2) is the *Without `--root-letters`* form, not *No seat for a new root*; J1's A command with `--root -` and no `--seat-map`: exit 1, AT21, not T16; J1's S command with `--root -`: exit 2, AT23 (T25), nothing read from stdin | P | FJ2 | fj2_flag_root_with_later_card | |
| §5e | L21929 | "a root makes seeds at its first card only, so root <n> cannot back a new seat here" | (produced by §5e *AT21*, after the `--shapes` file is read, its bullets <n>, <free letters>, option (1)'s "…", <seats>, Letters and part 1b, 3, 4, 4a, 6, one backtick pair by §5e item 8, its consent-flag clause by §5e item 9) RBA: exit 1, stderr exactly one line: "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <RB's strings> --no-other-addenda --network testnet --root-letters B …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E and F, then run `mr create --supersedes <RB's strings> --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)"; nothing read from stdin | P | FJ2 | fj2_at21_text | |
| §5e | L21929 | "and run `mr create --addendum-to <card strings> <chain flags> …` without `--root`" | (run what you print, option (1)) AT21's option (1) command (the text inside its one backtick pair), its "…" filled as §5e's option (1) bullet lists it, from RBA (`--shapes RBA.shapes`, `--keys @0=FX5.B0r0 @3=G3r0`, `--word1 @3=G1`, RBA's roles, the tip, `--no-other-cards-on-these-paths`), and nothing else: exit 0, an addendum; it prints AT28 with root 1's one command, `mr child --check --network testnet --letters B <RBA'> --card <RB>` (W-14 stage 1: one command per root plate) | O | FJ2 | fj2_at21_option1_runs | |
| §5e | L21899 | "`--root - --root-first-card --seat-map <map>`" | (run what you print, option (2)) RBR (AT21 (2)'s command, the text inside its one backtick pair, KEY, WORD1 and <file> filled, and "…" as §5d and §5e item 9 list it (no consent flag: RBA's run was given none and RB was made with none; RBR needs none, since no seat spends alone in RB's or RBA's shape, and passes at once): the tip, the roles, the sibling answer, the kept seats' keys at round 1): exit 0; AT77 "seat @0: letter E replaces B, round 1: a new seed (seed replacement)"; AT9, in this order, exactly "shape 0 (id <id>): new on this card", "shape 1 (id <id>): new on this card" and "shape 0 (id <id>) of card <dRB>: dropped by this card: sweep its funds into a shape of this card" (RB's Fingerprints TLV and @0's new seed change shape 0's display id: §5d *Reports*, a room successor reports such a shape as dropped and new); `mr decode RBR` gives seats @0 … @3 letters E, C, D, F, rounds 1, 1, 1, 0 | O | FJ2 | fj2_at21_option2_runs | |
| §5e | L21929 | "any other added seat (a co-signer's, or one whose letter the run names nowhere) gets an ordinary seed at its new letter" | (produced by §5e *AT21*, Letters) RBAc: AT21 as `fj2_at21_text` but "make the new root with letters E, then run", "with the new person's seat added as seat @3, filled by an ordinary seed at F" and the same command (part 4a's `--keys @3=KEY --word1 @3=WORD1`, `--seat-map E,C,D,F`); run filled with an ordinary seed F at @3 (`--keys @3=F3r0 --word1 @3=F1`, `--role gina=cosigner:F`) and the root `root_with_letters("E")` (@0's KEY and WORD1 its child E's record at round 1 and first word, <file> RBR.shapes, and "…" as `fj2_at21_option2_runs`'s: the tip, `--role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D` beside gina's, the sibling answer and `--keys @1=C1r1 @2=D2r1`): exit 0 | P | FJ2 | fj2_at21_cosigner_seat_ordinary | |
| §5e | L21929 | "run this command again with the `--root-letters` values of the line" | (produced by §5e *AT21*, Without `--root-letters`) RBAn: exit 1, AT21 whose option (2) reads exactly "(2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command", the line ending there; option (1)'s command without `--root-letters`; that advice followed: RBAn's command with the `--root-letters` values of RB's later-card line (its creator kit notes), as printed: exit 1, AT21 exactly as `fj2_at21_text`'s | P | FJ2 | fj2_at21_without_root_letters | |
````

#### Edit E18: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22152 | "Leave out `--root -` and `--root-first-card`, or replace every seat your old root made" | (run what you print, §5e *AT22*'s empty form; owner 2026-10-14, r1 open Q1 A) `fj2_at22_privacy_replacement`'s command without `--root -` and `--root-first-card`, with the tip and `--no-other-cards-on-these-paths`, empty stdin: exit 0, a carry-over successor of RB; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s text with "letter B" in place of "any of letters B and D" and `<this card's strings> --card <RB's strings>` in place of `<RA's strings> --card <RN's strings>`; (run what you print, AT28) that command, stdin FX5: exit 0, "letter B: matched" | O | FJ2 | fj2_at22_privacy_replacement_runs | |
| §5e | L22144 | "each `--replace` seat but `@<h>` that is a seed replacement" | (produced by §5e *AT22*, <replaced seats> beside a privacy replacement; review r1 C1; owner 2026-10-14, r1 open Q1 A) `mr create --network testnet --supersedes RN --no-other-addenda --root - --root-first-card --root-letters B,D --seat-map E,D --replace @0 --replace @1 --word1 @0=FX4.E1 --word1 @1=FX1.D1 --keys @0=FX4.E0r1 @1=FX1.D1r1 --role alice=creator:E,D --role bob=heir:D --no-other-cards-on-these-paths`, the tip, stdin FX4: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all" (no hot clause: RN has no hot seat); nothing read from stdin; no card made | P | FJ2 | fj2_at22_privacy_beside_seed | |
| §5e | L22144 | "a seat whose letter only a `cosigner` role or no role lists are never in it" | (produced by §5e *AT22*, its empty form, a seed replacement at a co-signer's letter; owner 2026-10-14, r1 open Q1 A) `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,E,D --replace @1 --word1 @1=E1 --keys @0=FX5.B0r0 @1=E1r1 @2=D2r0 --role alice=creator:B --role carol=cosigner:E --role dan=cosigner:D --no-other-cards-on-these-paths`, the tip, stdin `root_with_letters("F")`: exit 1, stderr exactly `fj2_at22_privacy_replacement`'s text (<kept seats> and <all root seats> both "@0"); nothing read from stdin; no card made | P | FJ2 | fj2_at22_cosigner_seed_replacement | |
| §5e | L21746 | "A `--supersedes` run given `--root -` is the first card of each root it is given" | RB, a carry-over successor with a new root for every root-made seat: `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map E,C,D --replace @0 --word1 @0=<E1 of root_with_letters("E")> --keys @0=<its E0r1> @1=C1r0 @2=D2r0 --role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("E")`: exit 0; AT77's seed-replacement form for @0; AT26; the run's T8 line names `mr child --check --network testnet MR1_CARD`; `mr child --check --network testnet <its strings>` with that root: exit 0; (produced by §5e *It is that root's first card*, `verify` lines with <chain cards>) its T20 `verify` line ends with `--card <RB's strings>` inside its backtick pair; (run what you print) that line filled (MR1_CARD its strings, `--seeds` the E words `mr child` prints for `root_with_letters("E")`, `--keys` <its E0r1> and carol's and dan's mk1 plates as RB's kit sheet mints them, its lines "kit mk1 plate for seat @1:" and "kit mk1 plate for seat @2:", the plates of C1r0 and D2r0): exit 0 | O | FJ2 | fj2_newroot_carry_over_runs | |
````

````
| §5e | L22152 | "Leave out `--root -` and `--root-first-card`, or replace every seat your old root made" | (run what you print, §5e *AT22*'s empty form; owner 2026-10-14, r1 open Q1 A) `fj2_at22_privacy_replacement`'s command without `--root -` and `--root-first-card`, with the tip and `--no-other-cards-on-these-paths`, empty stdin: exit 0, a carry-over successor of RB; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 with root 1's one command, `mr child --check --network testnet --letters B <this card's strings> --card <RB's strings>` (W-14 stage 1); (run what you print, AT28) that command, taken from the printed line, stdin FX5: exit 0, "letter B: matched" | O | FJ2 | fj2_at22_privacy_replacement_runs | |
| §5e | L22144 | "each `--replace` seat but `@<h>` that is a seed replacement" | (produced by §5e *AT22*, <replaced seats> beside a privacy replacement; review r1 C1; owner 2026-10-14, r1 open Q1 A) `mr create --network testnet --supersedes RN --no-other-addenda --root - --root-first-card --root-letters B,D --seat-map E,D --replace @0 --replace @1 --word1 @0=FX4.E1 --word1 @1=FX1.D1 --keys @0=FX4.E0r1 @1=FX1.D1r1 --role alice=creator:E,D --role bob=heir:D --no-other-cards-on-these-paths`, the tip, stdin FX4: exit 1, stderr exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all" (no hot clause: RN has no hot seat); nothing read from stdin; no card made | P | FJ2 | fj2_at22_privacy_beside_seed | |
| §5e | L22144 | "a seat whose letter only a `cosigner` role or no role lists are never in it" | (produced by §5e *AT22*, its empty form, a seed replacement at a co-signer's letter; owner 2026-10-14, r1 open Q1 A) `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,E,D --replace @1 --word1 @1=E1 --keys @0=FX5.B0r0 @1=E1r1 @2=D2r0 --role alice=creator:B --role carol=cosigner:E --role dan=cosigner:D --no-other-cards-on-these-paths`, the tip, stdin `root_with_letters("F")`: exit 1, stderr exactly `fj2_at22_privacy_replacement`'s text (<kept seats> and <all root seats> both "@0"); nothing read from stdin; no card made | P | FJ2 | fj2_at22_cosigner_seed_replacement | |
| §5e | L21746 | "A `--supersedes` run given `--root -` is the first card of each root it is given" | RB, a carry-over successor with a new root for every root-made seat: `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map E,C,D --replace @0 --word1 @0=<E1 of root_with_letters("E")> --keys @0=<its E0r1> @1=C1r0 @2=D2r0 --role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("E")`: exit 0; AT77's seed-replacement form for @0; AT26; the run's T8 line names `mr child --check --network testnet --letters E MR1_CARD` (W-14 stage 1); that command, MR1_CARD its strings, with that root: exit 0; (produced by §5e *It is that root's first card*, `verify` lines with <chain cards>) its T20 `verify` line ends with `--card <RB's strings>` inside its backtick pair; (run what you print) that line filled (MR1_CARD its strings, `--seeds` the E words `mr child` prints for `root_with_letters("E")`, `--keys` <its E0r1> and carol's and dan's mk1 plates as RB's kit sheet mints them, its lines "kit mk1 plate for seat @1:" and "kit mk1 plate for seat @2:", the plates of C1r0 and D2r0): exit 0 | O | FJ2 | fj2_newroot_carry_over_runs | |
````

#### Edit E19: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22163 | "before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn" | (produced by §5e *The move check T21 on a later card*; owner 2026-10-14, r1 open Q2 A) RA: exit 0; its stdout's line right before "1. Engrave this addendum …" is exactly "before you engrave this card or deposit anything: with each root plate of this set that made any of letters B and D out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet <RA's strings> --card <RN's strings>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back" | O | FJ2 | fj2_t21_at28_addendum | |
| §5e | L22020 | "It passes under *`mr child --check` on a successor*" | (run what you print) RA's AT28 command, stdin FX1: exit 0, stdout holds "seat @0 letter B: child of this root at index <i>: matches", "seat @1 letter D: child of this root at index <i>: matches", "letter B: matched" and "letter D: matched" (seat @1, unused by RA's shape, takes RN's fingerprint, §5d) | O | FJ2 | fj2_t21_at28_addendum_runs | |
| §5e | L22163 | "on a successor, each that AT22's <kept seats> counts" | (produced by §5e *The move check T21 on a later card*, its trigger; owner 2026-10-14, r1 open Q1's sibling and Q2 A) RS: exit 0, AT28 as `fj2_t21_at28_addendum`'s with "letter B" in place of "any of letters B and D" (D's seat is seed-replaced) and <RS's strings> and `--card <RN's strings>`, before "1. Engrave this successor …"; run with FX1: exit 0, "letter B: matched" and "letter D: replaced on this card". RRm: exit 0, its AT28 with "any of letters B and D"; run: exit 0. RBR, J1's A and J1's S: no line beginning "before you engrave this card" | O | FJ2 | fj2_t21_at28_successor_runs | |
| §5e | L22163 | "the new card keeps a root-made seat other than `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, every root-made seat privacy-replaced; owner 2026-10-14, r1 open Q1's sibling) RSp: exit 0; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" and "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s text with `<RSp's strings> --card <RN's strings>` in place of `<RA's strings> --card <RN's strings>` ("any of letters B and D"); (run what you print) that command, stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form holding "typing in turn each root plate of this set that made any of letters B and D (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); Bob's kit (heir:D) has no such line; run with MR1_CARD = RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_only | |
| §5e | L22509 | "When the only root-made seat the new card keeps is `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*; FOLLOWUPS `mr-fold-j2-build` (10) r1-open `@<h>`, J2-PLAN-OPEN Q3 = A) **RHB**: `mr create --network testnet --shapes RHB.shapes --root - --root-first-card --seat-map hot,C,B --hot-child B:24 --hot @0 --first-hot-child B --keys @1=C1r0 @2=FX5.B2r0 --role alice=creator:B,C --no-other-cards-on-these-paths`, stdin FX5, `RHB.shapes` one block `template wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, `slots none`: exit 0. **RHBR**, its room successor that drops @2 (B, `@<p>`): `mr create --network testnet --supersedes RHB --no-other-addenda --room 16 --shapes RHBR.shapes --keys @1=C1r1 --role alice=creator:B,C --hot-child B:24 --seeds "<FX5.B words>" --root-letters B --no-other-cards-on-these-paths`, `RHBR.shapes` one block `template wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, `slots none`: exit 0; its output holds "seat @2 (letter B): dropped by this card"; stdout holds no line beginning "before you engrave this card" and no line beginning "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn" | O | FJ2 | fj2_t21_hot_seat_only_kept | |
| §5e | L22072 | "prints \"letter <L>: replaced on this card\" in place of T17's" | (produced by §5e *`mr child --check` on a successor*) `mr child --check --network testnet <RS's strings>` (no `--card`), stdin FX1: exit 0; "letter D: replaced on this card", no "letter D is on no seat of this card"; `mr child --check --network testnet <RBR's strings>`, stdin FX5: exit 1, "letter B: replaced on this card", no T23, no other line after it but the procedure-end wipe clause and the check-now line; on a first card T17 is unchanged (`fi_mr_child_t17_letter_on_no_seat` passes as before) | O | FJ2 | fj2_child_at27_successor | |
| §5e | L22072 | "or an addendum (its addendum flag set: an addendum repeats every seat of its parent" | (produced by §5e *`mr child --check` on a successor*, its addendum clause; run what you print, AT28) RSA's AT28 command `mr child --check --network testnet <RSA's strings> --card <RS's strings> --card <RN's strings>`, stdin FX1: exit 0, stdout holds "letter B: matched" and "letter D: replaced on this card", and not "letter D is on no seat of this card"; the same without the two `--card`: the same; RA's AT28 command (`fj2_t21_at28_addendum_runs`) unchanged | O | FJ2 | fj2_child_at27_addendum | |
````

````
| §5e | L22832 | "take out each root plate below in turn and run its command, typing that plate at its prompt" | (produced by §5e *The move check T21 on a later card*; owner 2026-10-14, r1 open Q2 A; W-14 stage 1: one command per root plate) RA: exit 0; its stdout's line right before "1. Engrave this addendum …" is exactly "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B,D <RA's strings> --card <RN's strings>`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back"; (run what you print) that command, taken from the line, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_addendum | |
| §5e | L22020 | "It passes under *`mr child --check` on a successor*" | (run what you print) RA's AT28 command, taken from its stdout, is exactly `mr child --check --network testnet --letters B,D <RA's strings> --card <RN's strings>` (W-14 stage 1: `--letters`); stdin FX1: exit 0, stdout holds "seat @0 letter B: child of this root at index <i>: matches", "seat @1 letter D: child of this root at index <i>: matches", "letter B: matched" and "letter D: matched" (seat @1, unused by RA's shape, takes RN's fingerprint, §5d) | O | FJ2 | fj2_t21_at28_addendum_runs | |
| §5e | L22163 | "on a successor, each that AT22's <kept seats> counts" | (produced by §5e *The move check T21 on a later card*, its trigger; owner 2026-10-14, r1 open Q1's sibling and Q2 A; W-14 stage 1) RS: exit 0, AT28 as `fj2_t21_at28_addendum`'s naming root 1 with `--letters B` (D's seat is seed-replaced, so D is on no seat of RS) and <RS's strings> and `--card <RN's strings>`, before "1. Engrave this successor …"; run with FX1: exit 0, "letter B: matched" and no "replaced on this card" (AT27 cannot print in it). RRm: exit 0, its AT28 naming root 1 with `--letters B,D`; run: exit 0. RBR, J1's A and J1's S: no line beginning "before you engrave this card" | O | FJ2 | fj2_t21_at28_successor_runs | |
| §5e | L22163 | "the new card keeps a root-made seat other than `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, every root-made seat privacy-replaced; owner 2026-10-14, r1 open Q1's sibling; W-14 stage 1) RSp: exit 0; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" and "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 as `fj2_t21_at28_addendum`'s naming root 1 with `--letters B,D` and `<RSp's strings> --card <RN's strings>`; (run what you print) that command, stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form naming root 1 with `--letters B,D` (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*); Bob's kit (heir:D) has no such line; run with MR1_CARD = RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_only | |
| §5e | L22509 | "When the only root-made seat the new card keeps is `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*; FOLLOWUPS `mr-fold-j2-build` (10) r1-open `@<h>`, J2-PLAN-OPEN Q3 = A) **RHB**: `mr create --network testnet --shapes RHB.shapes --root - --root-first-card --seat-map hot,C,B --hot-child B:24 --hot @0 --first-hot-child B --keys @1=C1r0 @2=FX5.B2r0 --role alice=creator:B,C --no-other-cards-on-these-paths`, stdin FX5, `RHB.shapes` one block `template wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, `slots none`: exit 0. **RHBR**, its room successor that drops @2 (B, `@<p>`): `mr create --network testnet --supersedes RHB --no-other-addenda --room 16 --shapes RHBR.shapes --keys @1=C1r1 --role alice=creator:B,C --hot-child B:24 --seeds "<FX5.B words>" --root-letters B --no-other-cards-on-these-paths`, `RHBR.shapes` one block `template wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, `slots none`: exit 0; its output holds "seat @2 (letter B): dropped by this card"; stdout holds no line beginning "before you engrave this card" and no line beginning "rehearse yearly, on the offline computer, each root plate named here in turn" (the successor's root rehearsal line as W-14 stage 1 words it) | O | FJ2 | fj2_t21_hot_seat_only_kept | |
| §5e | L22072 | "prints \"letter <L>: replaced on this card\" in place of T17's" | (produced by §5e *`mr child --check` on a successor*) `mr child --check --network testnet <RS's strings>` (no `--card`), stdin FX1: exit 0; "letter D: replaced on this card", no "letter D is on no seat of this card"; `mr child --check --network testnet <RBR's strings>`, stdin FX5: exit 1, "letter B: replaced on this card", no T23, no other line after it but the procedure-end wipe clause and the check-now line; on a first card T17 is unchanged (`fi_mr_child_t17_letter_on_no_seat` passes as before) | O | FJ2 | fj2_child_at27_successor | |
| §5e | L22072 | "or an addendum (its addendum flag set: an addendum repeats every seat of its parent" | (produced by §5e *`mr child --check` on a successor*, its addendum clause; run what you print, AT28; W-14 stage 1) RSA's AT28 command is `mr child --check --network testnet --letters B <RSA's strings> --card <RS's strings> --card <RN's strings>` (D is on no seat of RSA); stdin FX1: exit 0, stdout holds "letter B: matched" and no "replaced on this card"; that command without `--letters B`: exit 0, stdout holds "letter B: matched" and "letter D: replaced on this card", and not "letter D is on no seat of this card"; without `--letters B` and the two `--card`: the same; RA's AT28 command (`fj2_t21_at28_addendum_runs`): "letter D: matched", no "replaced on this card" | O | FJ2 | fj2_child_at27_addendum | |
````

#### Edit E20: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L22216 | "typing in turn each root plate of this set that made any of letters <kept root letters> (the lines" | (produced by §5e *The successor's root rehearsal line*; owner 2026-10-14, r1 open Q2 A) RS: Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 …" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); Bob's kit (heir:H) has no such line; RA's and RBR's kits have none of this form (RBR prints today's first-card line for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_rehearsal_line_successor | |
| §5e | L22163 | "once per such plate, typing that plate at its prompt; each run must pass" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, two roots both kept; review r1 I3; owner 2026-10-14, r1 open Q2 A) RJS: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters C, D, E, F, G and H" (B's seat is seed-replaced) and `<RJS's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: replaced on this card", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; with stdin FX4: exit 0, "letter E: matched", "letter F: matched"; Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); run with MR1_CARD RJS's strings, once with stdin FX3 and once with stdin FX4: each exit 0 | O | FJ2 | fj2_t21_two_roots | |
| §5e | L22185 | "none of whose letters is among them is not named" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, one root's seats all seed-replaced; owner 2026-10-14, r1 open Q2 A) RJS2: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with "any of letters B, C, D, G and H" (E and F are seed-replaced, so root 2's plate is not named) and `<RJS2's strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; (why root 2 is not named) the same command with stdin FX4: exit 1, stdout holds "letter E: replaced on this card" and "letter F: replaced on this card", no line ending ": matched", no T23 and no "is on no seat of this card" (AT27 unchanged); Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made any of letters B, C, D, G and H (" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*, appends them after every line today's rules print); run with MR1_CARD RJS2's strings, stdin FX3: exit 0 | O | FJ2 | fj2_t21_unused_root_plate | |
| §7 `create` | L24879 | "give `create` `--root-letters <list>` on every later card of this set" | (produced by §7 `create`'s later-card line and §5e *T12*) RN: Alice's kit notes hold the later-card line ending "or their keys; give `create` `--root-letters B,D` on every later card of this set", and the next line is exactly "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass"; RBR's creator kit the same with "E,F"; J1's N's kits neither | O | FJ2 | fj2_kit_later_card_line_and_at31 | |
````

````
| §5e | L22881 | "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt" | (produced by §5e *The successor's root rehearsal line*; owner 2026-10-14, r1 open Q2 A; W-14 stage 1: one command per root plate) RS: Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): with root 1's plate, `mr child --check --network testnet --letters B MR1_CARD`; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: <the wipe line>" (then AT72 and AT73, last: fold J slice J3, §5f *Kit notes*); Bob's kit (heir:H) has no such line; RA's and RBR's kits have none of this form (RBR prints today's first-card line for its root 1, `--letters E,F`); run with MR1_CARD = RS's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_rehearsal_line_successor | |
| §5e | L22834 | "<root commands> one per named root, ascending <n>, joined by" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, two roots both kept; review r1 I3; owner 2026-10-14, r1 open Q2 A; W-14 stage 1) RJS's command with `--root-letters 1:B,C,D,G,H --root-letters 2:E,F` (RJ's later-card line's values) in place of its own: exit 0; its AT28 is `fj2_t21_at28_addendum`'s text with two root commands, "with root 1's plate, `mr child --check --network testnet --letters C,D,G,H <its strings> --card <RJ's strings>`; with root 2's plate, `mr child --check --network testnet --letters E,F <its strings> --card <RJ's strings>`" (B's seat is seed-replaced); (run what you print) root 1's command with stdin FX3: exit 0, "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched", no "replaced on this card"; root 2's with stdin FX4: exit 0, "letter E: matched", "letter F: matched"; Alice's kit notes end with the rehearsal line naming both roots the same way, MR1_CARD in place of the strings and chain (then AT72 and AT73, last); run each with MR1_CARD its strings and its plate (FX3, then FX4): each exit 0 | O | FJ2 | fj2_t21_two_roots | |
| §5e | L22844 | "with its plate would check no seat and exit 1 (AT27), so AT28 never names a run that fails as printed" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, one root's seats all seed-replaced; owner 2026-10-14, r1 open Q2 A; W-14 stage 1) RJS2 (its bare `--root-letters B,C,D,E,F,G,H`), and RJS2's command with `--root-letters 1:B,C,D,G,H --root-letters 2:E,F` in place of it: each exit 0; RJS2's AT28 is `fj2_t21_at28_addendum`'s text and the per-root run's is that text without its one-root clause, each naming root 1 alone, `--letters B,C,D,G,H` (E and F are seed-replaced, so root 2 has no letter on the card and is not named), `<its strings> --card <RJ's strings>`; (run what you print) that command with stdin FX3: exit 0, "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; (why root 2 is not named) the same command with `--letters E,F`, stdin FX4: exit 1, stdout holds "letter E: replaced on this card" and "letter F: replaced on this card", no line ending ": matched", no T23 and no "is on no seat of this card" (AT27 unchanged); Alice's kit notes end with the rehearsal line naming root 1 alone, `--letters B,C,D,G,H` (then AT72 and AT73, last); run with MR1_CARD its strings, stdin FX3: exit 0 | O | FJ2 | fj2_t21_unused_root_plate | |
| §7 `create` | L27208 | "give `create` on every later card of this set these flags, as printed" | (produced by §7 `create`'s later-card line, §5e *The later-card line on every card* (W-14 stage 1), and §5e *T12*) RN: Alice's kit notes hold once the later-card line ending "or their keys; this set has 1 root: give `create` on every later card of this set these flags, as printed: `--root-letters B,D --grown none`, and `mr lost-or-stolen` on this set the same flags", and the next line is exactly "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass"; RBR's creator kit the same with `--root-letters E,F`; J1's N's kits neither; (run what you print) RN's line's `mr lost-or-stolen`, taken from the line, on RN's strings with `root --held @0`, the line's flags and the tip (`fj3_refuse_at34`'s run): exit 0 | O | FJ2 | fj2_kit_later_card_line_and_at31 | |
````

#### Edit E21: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L19738 | "Loss and theft are a later version of `mr`'s." | (§5c procedures as reworded; Build impact (16)) `mr --help`'s "Later cards" paragraph, word for word as §5c, no "Rotation, replacement and loss" | O | FJ2 | fj2_proc_later_cards_text | |
| §5c *Root mode* | L19285 | "--root - --root-first-card --keys @0=… --role … --seat-map … > report.txt" | (produced by §5e *Texts J2 amends*; Build impact (16); review r1 I8) `mr --help`'s "The first sitting", step 5, holds "--root - --root-first-card --keys @0=…", and its worked example holds "--root - --root-first-card --keys"; (run what you print) the worked example's command with `--network testnet`, REC_B FX1.B0r0 and REC_D FX1.D1r0, and the inputs the example does not print (`--preset none`, the tip, `--no-other-cards-on-these-paths`), stdin FX1, `> report.txt` dropped: exit 0; the same without `--root-first-card`: exit 2, AT23 (T25) | O | FJ2 | fj2_proc_first_sitting_text | |
| status, "Fold J, slice J2" | L9900 | "every existing test that runs `create --root -` gains `--root-first-card`" | (guard; Build impact (17)) every golden output of a `--root` run at the J2 build's base differs from HEAD's only by AT26 lines, the reworded later-card line and AT31 (literals copied at the base) | V | FJ2 | fj2_root_outputs_gain_only_j2_lines | |
````

````
| §5c *Root mode* | L20139 | "give `create` on each the flags of the line "later cards …" in the kit notes of this set's newest card, as printed" | (§5c procedures as reworded; Build impact (16); W-14 stage 1) `mr --help`'s "Later cards" paragraph, word for word as §5c ("… give `create` on each the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`). …"), no "Loss and theft are a later version of `mr`'s.", no "Rotation, replacement and loss", no "with your root letters on each"; (run what you print) each of its two `mr procedure …` commands, taken from `mr --help`: exit 0, stdout opening "Adding a person" and "Replacing a seat" | O | FJ2 | fj2_proc_later_cards_text | |
| §5c *Root mode* | L19285 | "--root - --root-first-card --keys @0=… --role … --seat-map … > report.txt" | (produced by §5e *Texts J2 amends*; Build impact (16); review r1 I8) `mr --help`'s "The first sitting", step 5, holds "--root - --root-first-card --keys @0=…", and its worked example holds "--root - --root-first-card --keys"; (run what you print) the worked example's command with `--network testnet`, REC_B FX1.B0r0 and REC_D FX1.D1r0, and the inputs the example does not print (`--preset none`, the tip, `--no-other-cards-on-these-paths`), stdin FX1, `> report.txt` dropped: exit 0; the same without `--root-first-card`: exit 2, AT23 (T25) | O | FJ2 | fj2_proc_first_sitting_text | |
| status, "Fold J, slice J2" | L9900 | "every existing test that runs `create --root -` gains `--root-first-card`" | (guard; Build impact (17)) every golden output of a `--root` run at the J2 build's base differs from HEAD's only by AT26 lines, the reworded later-card line and AT31 (literals copied at the base); W-14 stage 1 (base re-captured under walk 2b, spec §11.1): the later-card line is §5e's (one value per root, each root's mask letters, `--grown none`), and each root's T8 (kit note and closing checklist) and root rehearsal line carry §7's `--letters`, each an exact base-line to head-line pair found once | V | FJ2 | fj2_root_outputs_gain_only_j2_lines | |
````

#### Edit E22: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L22905 | "Its grammar is `create`'s" | N, `ms1@2 --held @0 --root-letters B,Q`: exit 2, clap's invalid-value text; `--root-letters b,c,c` on N is read as B, C (exit 0) | F | FJ3 | fj3_flag_root_letters_values | |
````

````
| §5f | L23414 | "Its values, the parser's refusals and the four refusals of the values read together are `create`'s" | N, `ms1@2 --held @0 --root-letters B,Q`: exit 2, clap's invalid-value text (value name `<[N:]L,…>`); `--root-letters b,c,c` on N is read as B, C (exit 0) | F | FJ3 | fj3_flag_root_letters_values | |
````

#### Edit E23: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L22973 | "`root` needs `--root-letters`: copy the letters from every line" | (AT34) RN, `root --held @0`: exit 2, the text; RN, `--destroyed root --held @0`: exit 2, the same; with `--root-letters B,D` added: exit 0 | P | FJ3 | fj3_refuse_at34 | |
````

````
| §5f | L23543 | "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card" | (AT34) RN, `root --held @0`: exit 2, the text; RN, `--destroyed root --held @0`: exit 2, the same; with `--root-letters B,D` added: exit 0 | P | FJ3 | fj3_refuse_at34 | |
````

#### Edit E24: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L22073 | "letter <L> fills no seat of the cards given (their letters: <list>)" | (AT87) RN, `root --root-letters B,K --held @0`: exit 1, "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the letters again from every line \"root … made letters …\" …"; HS, `hot --root-letters E --held @0`: exit 1, the same form for E | P | FJ3 | fj3_refuse_at87 | |
| §5f | L23249 | "a `--root-letters` letter that no card seat of any card given has" | (plan step V, lesson (a): every card given) N with `--card <A's strings>`, `ms1@2 --held @0 --root-letters G`: exit 0, no "mr: " on stderr (G is A's seat @3); N alone, the same: exit 1, "mr: `--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the letters again from every line \"root … made letters …\" …" | P | FJ3 | fj3_refuse_at87_every_card | |
````

````
| §5f | L22073 | "letter <L> fills no seat of the cards given (their letters: <list>)" | (AT87) RN, `root --root-letters B,K --held @0`: exit 1, "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …), …"; HS, `hot --root-letters E --held @0`: exit 1, the same form for E | P | FJ3 | fj3_refuse_at87 | |
| §5f | L23249 | "a `--root-letters` letter that no card seat of any card given has" | (plan step V, lesson (a): every card given) N with `--card <A's strings>`, `ms1@2 --held @0 --root-letters G`: exit 0, no "mr: " on stderr (G is A's seat @3); N alone, the same: exit 1, "mr: `--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …), …" | P | FJ3 | fj3_refuse_at87_every_card | |
````

#### Edit E25: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23128 | "still spendable now by <letters> (its <path> path)" | (AT43, AT44) N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: no AT38 or AT39; "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)", "shape 1: spendable by C 52560 blocks after each deposit (its C path)", "sweep shape 0 now by its 2 of {B, C, F} path", "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`", and "journal: DATE: the ms1 plate of B and the signer holding B destroyed; seats none left only on signers; seats @0 left with no plate or signer"; AT47 follows with <R> = @0 | O | FJ3 | fj3_destroyed_at43 | |
| §5f | L23135 | "never spendable again: its funds are lost" | N1P, `--destroyed ms1@0 --destroyed signer@0 --held none`: "shape 0: never spendable again: its funds are lost", no sweep line, "then make a successor replacing seats @0", then "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone" | O | FJ3 | fj3_destroyed_never | |
````

````
| §5f | L23128 | "still spendable now by <letters> (its <path> path)" | (AT43, AT44) N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: no AT38 or AT39; "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)", "shape 1: spendable by C 52560 blocks after each deposit (its C path)", "sweep shape 0 now by its 2 of {B, C, F} path", "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`", and "journal: DATE: the ms1 plate of B and the signer holding B destroyed; seats none left only on signers; seats @0 left with no plate or signer"; AT47 follows with <R> = @0 | O | FJ3 | fj3_destroyed_at43 | |
| §5f | L23135 | "never spendable again: its funds are lost" | N1P, `--destroyed ms1@0 --destroyed signer@0 --held none`: "shape 0: never spendable again: its funds are lost", no sweep line, "then make a successor replacing seats @0", then "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone" | O | FJ3 | fj3_destroyed_never | |
````

#### Edit E26: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23255 | "if a root made <L>, its root plate still carries it" | (review r1 I-6) RN, `--destroyed ms1@1 --destroyed signer@1 --held none` (no `--root-letters`): exit 0; the line "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone" | O | FJ3 | fj3_destroyed_root_letters_clause | |
````

````
| §5f | L23255 | "if a root made <L>, its root plate still carries it" | (review r1 I-6) RN, `--destroyed ms1@1 --destroyed signer@1 --held none` (no `--root-letters`): exit 0; the line "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone" | O | FJ3 | fj3_destroyed_root_letters_clause | |
````

#### Edit E27: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23320 | "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word" | (AT47, carry-over) N, `ms1@2 --held @0`: after AT46, the lines "next:", line 2a ("these letters leave out only what the cards given to this run name: …"), "seat @2: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest", "load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words", "seat @2 (letter A): export its key at m/270028'/1'/34'", "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): `mr create --supersedes <N's strings> --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …` (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)", and line 10 ("if a root made any seed of this set, add `--root-letters` …") | O | FJ3 | fj3_at47_text_carry_over | |
````

````
| §5f | L23320 | "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word" | (AT47, carry-over) N, `ms1@2 --held @0`: after AT46, the lines "next:", line 2a ("these letters leave out only what the cards given to this run name: …"), "seat @2: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest", "load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words", "seat @2 (letter A): export its key at m/270028'/1'/34'", "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): `mr create --supersedes <N's strings> --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …` (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)", and line 10 ("if a root made any seed of this set, add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved") | O | FJ3 | fj3_at47_text_carry_over | |
````

#### Edit E28: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23356 | "to give seats <list> a new root's children instead of ordinary seeds" | (AT47, root line) RN, `root --root-letters B,D --held @0`: line 2a, "seat @0: fresh letter C: choose word 1 from C's words (cactus … copper), and dice or pills for the rest", "seat @1: fresh letter E: choose word 1 from E's words (divorce … exit), and dice or pills for the rest", line 5, "seat @0 (letter C): export its key at m/270028'/1'/32'", "seat @1 (letter E): export its key at m/270028'/1'/33'", the command "`mr create --supersedes <RN's strings> --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @1 --keys @1=KEY --word1 @1=WORD1 …`" with the consent clause, then "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children"; no line 10 | O | FJ3 | fj3_at47_root_line | |
| §5f | L23361 | "KEY and WORD1 of seats <list> then from the new root's children" | (run what you print) `fj3_at47_root_line`'s command with KEY = C0r1 and E1r1, WORD1 = C1 and E1, "…" = `--role alice=creator:C,E --role bob=heir:E --no-other-cards-on-these-paths --height H --time T`: exit 0; then the root line's form: `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D`, KEY = R.C0r1 and R.E1r1, WORD1 = R.C1 and R.E1, stdin `root_with_letters("CE")`'s words (the helper takes the letters without commas): exit 0 | P | FJ3 | fj3_at47_root_line_runs | |
| §5f | L23274 | "The step skips A when the root line's conditions (i) and (ii) (below) hold" | RN, `@0 --root-letters B,D --held @0` (no `root`): <R> = @0, the letter is A (line 2a, then "seat @0: fresh letter A: …"), no root line; the command holds `--root-letters B,D`; run with KEY = A0r1, WORD1 = A1 and "…" = `--keys @1=FX1.D1r0 --role alice=creator:A --role bob=heir:D --no-other-cards-on-these-paths --height H --time T`: exit 0 and stdout holds AT28 (the kept root-made seat @1) | P | FJ3 | fj3_at47_part1b_without_root | |
````

````
| §5f | L23356 | "to give seats <list> a new root's children instead of ordinary seeds" | (AT47, root line) RN, `root --root-letters B,D --held @0`: line 2a, "seat @0: fresh letter C: choose word 1 from C's words (cactus … copper), and dice or pills for the rest", "seat @1: fresh letter E: choose word 1 from E's words (divorce … exit), and dice or pills for the rest", line 5, "seat @0 (letter C): export its key at m/270028'/1'/32'", "seat @1 (letter E): export its key at m/270028'/1'/33'", the command "`mr create --supersedes <RN's strings> --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @1 --keys @1=KEY --word1 @1=WORD1 …`" with the consent clause, then "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children"; no line 10 | O | FJ3 | fj3_at47_root_line | |
| §5f | L23361 | "KEY and WORD1 of seats <list> then from the new root's children" | (run what you print) `fj3_at47_root_line`'s command with KEY = C0r1 and E1r1, WORD1 = C1 and E1, "…" = `--role alice=creator:C,E --role bob=heir:E --no-other-cards-on-these-paths --height H --time T`: exit 0; then the root line's form: `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D`, KEY = R.C0r1 and R.E1r1, WORD1 = R.C1 and R.E1, stdin `root_with_letters("CE")`'s words (the helper takes the letters without commas): exit 0 | P | FJ3 | fj3_at47_root_line_runs | |
| §5f | L23274 | "The step skips A when the root line's conditions (i) and (ii) (below) hold" | RN, `@0 --root-letters B,D --held @0` (no `root`): <R> = @0, the letter is A (line 2a, then "seat @0: fresh letter A: …"), no root line; the command holds `--root-letters B,D`; run with KEY = A0r1, WORD1 = A1 and "…" = `--keys @1=FX1.D1r0 --role alice=creator:A --role bob=heir:D --no-other-cards-on-these-paths --height H --time T`: exit 0 and stdout holds AT28 (the kept root-made seat @1: one command, "with root 1's plate, `mr child --check --network testnet --letters D <the new card's strings> --card <RN's strings>`") | P | FJ3 | fj3_at47_part1b_without_root | |
````

#### Edit E29: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23744 | "then, when `@<p>` is in <list>, \"; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it\"" | (plan step S, lesson (a): the root line's hot clause and <map>'s `hot`) RH (root FX1 {B, D}; hot seat @2 a child of B), `root --root-letters B,D --held @1`: <R> = @0, @1 and @2; <P'> and <L1> the two lowest letters but A that RH does not name (B, D and the hot child's are named); a line starts "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of <P'>, seat @0's new seed, never another child of B, "; the command line holds "--replace @2 --hot-child <P'>:24 --first-hot-child <P'> …`"; AT47's last line is "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <P'> and <L1>, and run the same command with `--root - --root-first-card --seat-map <P'>,<L1>,hot` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it"; (run what you print) the command with KEY and WORD1 from `own_seed(<P'>, 0, "")` and `own_seed(<L1>, 1, "")` at round 1 and "…" = `--seeds "<seed <P'>'s words>" --role alice=creator:<P'>,<L1> --role bob=heir:<L1> --no-other-cards-on-these-paths --height H --time T`: exit 0; the root line's form (its backticked flags added after `--root-letters B,D`), KEY and WORD1 from `root_with_letters("<P'><L1>")`'s children at round 1, "…" the roles, the sibling answer and the tip, stdin that root's words: exit 0 | P | FJ3 | fj3_at47_root_line_hot_parent | |
````

````
| §5f | L23744 | "then, when `@<p>` is in <list>, \"; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it\"" | (plan step S, lesson (a): the root line's hot clause and <map>'s `hot`) RH (root FX1 {B, D}; hot seat @2 a child of B), `root --root-letters B,D --held @1`: <R> = @0, @1 and @2; <P'> and <L1> the two lowest letters but A that RH does not name (B, D and the hot child's are named); a line starts "seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of <P'>, seat @0's new seed, never another child of B, "; the command line holds "--replace @2 --hot-child <P'>:24 --first-hot-child <P'> …`"; AT47's last line is "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <P'> and <L1>, and run the same command with `--root - --root-first-card --seat-map <P'>,<L1>,hot` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it"; (run what you print) the command with KEY and WORD1 from `own_seed(<P'>, 0, "")` and `own_seed(<L1>, 1, "")` at round 1 and "…" = `--seeds "<seed <P'>'s words>" --role alice=creator:<P'>,<L1> --role bob=heir:<L1> --no-other-cards-on-these-paths --height H --time T`: exit 0; the root line's form (its backticked flags added after `--root-letters B,D`), KEY and WORD1 from `root_with_letters("<P'><L1>")`'s children at round 1, "…" the roles, the sibling answer and the tip, stdin that root's words: exit 0 | P | FJ3 | fj3_at47_root_line_hot_parent | |
````

#### Edit E30: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23384 | "not in `T_c` and not gone (*Carriers*)" | (Q2 option C′, the "not gone" clause) N, `ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats."; no line holds "C as well"; AT43's lines hold "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone" | O | FJ3 | fj3_at48_not_gone | |
````

````
| §5f | L23384 | "not in `T_c` and not gone (*Carriers*)" | (Q2 option C′, the "not gone" clause) N, `ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats."; no line holds "C as well"; AT43's lines hold "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone" | O | FJ3 | fj3_at48_not_gone | |
````

#### Edit E31: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23180 | "its gone seats its new seats that are gone" | (review r1 I-4; J3-OPEN-R1 Q2 option A) AH alone, `--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "shape 0: never spendable again: its funds are lost" (AH's shape 0, `wsh(multi(2,@0,@3))`); "then make a successor replacing seats @3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone"; AT47 is "next:" then "card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command" and nothing else | O | FJ3 | fj3_addendum_alone_gone_seat | |
| §5f | L23127 | "it is read instead at the members (e_s, s)" | (review r1 I-5; J3-OPEN-R1 Q3 option D, Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first."; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (no `--shape`: OD has one shape), the next line "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; review r2 I-2, I-3), then AT48's line starting "E and S: " and ending "never to a card this run names in its sweep order" (review r3 I-4; (run what you print) `mr procedure a-seed-plate-or-signer-is-stolen` is `fj3_proc_page_seed_stolen`'s run); no line holds "as well" (B is in `T_c`) or "No path of it opens"; the same run with `--height 1051560` (member (1, 0)'s lock equal to the tip, so reached: e_0 = 2): AT48 holds "Its C path opens to you at height 1,104,120"; (run what you print) the AT48 command with S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: with E = 1, exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; with E = 0, exit 0, "path @1: your seeds sign it; open now"; each run's stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend" (review r3 I-4) | O | FJ3 | fj3_od_at48_reads_e_s | |
| §5f | L23155 | "A deposit at another epoch opens at another time" | (review r1 I-5; J3-OPEN-R1 Q4 option A; review r2 I-2, I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: no plain item is given, so shape 0 is not compromised; review r3 I-4; J3-OPEN-R3 Q1, option B), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "sweep shape 0"; no line holds "still spendable now"; AT47 follows with <R> = @0; (run what you print, review r2 I-2) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" | O | FJ3 | fj3_od_at43_reads_e_s | |
````

````
| §5f | L23180 | "its gone seats its new seats that are gone" | (review r1 I-4; J3-OPEN-R1 Q2 option A) AH alone, `--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "shape 0: never spendable again: its funds are lost" (AH's shape 0, `wsh(multi(2,@0,@3))`); "then make a successor replacing seats @3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone"; AT47 is "next:" then "card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command" and nothing else | O | FJ3 | fj3_addendum_alone_gone_seat | |
| §5f | L23127 | "it is read instead at the members (e_s, s)" | (review r1 I-5; J3-OPEN-R1 Q3 option D, Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first."; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (no `--shape`: OD has one shape), the next line "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; review r2 I-2, I-3), then AT48's line starting "E and S: " and ending "never to a card this run names in its sweep order" (review r3 I-4; (run what you print) `mr procedure a-seed-plate-or-signer-is-stolen` is `fj3_proc_page_seed_stolen`'s run); no line holds "as well" (B is in `T_c`) or "No path of it opens"; the same run with `--height 1051560` (member (1, 0)'s lock equal to the tip, so reached: e_0 = 2): AT48 holds "Its C path opens to you at height 1,104,120"; (run what you print) the AT48 command with S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: with E = 1, exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; with E = 0, exit 0, "path @1: your seeds sign it; open now"; each run's stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend" (review r3 I-4) | O | FJ3 | fj3_od_at48_reads_e_s | |
| §5f | L23155 | "A deposit at another epoch opens at another time" | (review r1 I-5; J3-OPEN-R1 Q4 option A; review r2 I-2, I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: no plain item is given, so shape 0 is not compromised; review r3 I-4; J3-OPEN-R3 Q1, option B), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "sweep shape 0"; no line holds "still spendable now"; AT47 follows with <R> = @0; (run what you print, review r2 I-2) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" | O | FJ3 | fj3_od_at43_reads_e_s | |
````

#### Edit E32: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23265 | "run this again adding `--root-letters` with the letters from every" | (run what you print; review r1 I-6; J3-OPEN-R1 Q6 option A) `fj3_destroyed_root_letters_clause`'s command with `--root-letters B,D` appended (RN's root made B and D; D's root plate is not named, so D keeps a plate: *Carriers*): exit 0; no line holds "counted as gone"; "no seat is left without a plate or signer: every shape spends as before"; AT50 "D's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)" (no ", or its own ms1 plate" clause: `ms1@1` is given with `--destroyed`); no AT47 | O | FJ3 | fj3_destroyed_root_letters_rerun | |
````

````
| §5f | L23801 | "run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed" | (run what you print; review r1 I-6; J3-OPEN-R1 Q6 option A) `fj3_destroyed_root_letters_clause`'s command with the `--root-letters` values of RN's later-card line, as its creator kit prints them (`--root-letters B,D`), appended, the clause first read as the spec prints it (RN's root made B and D; D's root plate is not named, so D keeps a plate: *Carriers*): exit 0; no line holds "counted as gone"; "no seat is left without a plate or signer: every shape spends as before"; AT50 "D's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)" (no ", or its own ms1 plate" clause: `ms1@1` is given with `--destroyed`); no AT47 | O | FJ3 | fj3_destroyed_root_letters_rerun | |
````

#### Edit E33: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23493 | "A gone hot seat prints, after the gone card seats' lines" | (plan step G, lesson (b): the shapes in order, the successor line, the counted-as-gone lines ascending with the hot seat's last, AT44, the item lines, AT46) HN, `--destroyed ms1@0 --destroyed signer@0 --destroyed ms1@1 --destroyed signer@1 --destroyed hot --held none`: exit 0; in this order "shape 0: never spendable again: its funds are lost", "shape 1: never spendable again: its funds are lost", "then make a successor replacing seats @0, @1 and @2", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone", the same line for seat @1 (letter D, `--held @1`), "seat @2 (hot): counted as gone: its parent B's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device before it was destroyed, run again without `--destroyed`", "the hot device is gone: the successor's new hot child replaces it (below)", "journal: DATE: the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device destroyed; seats none left only on signers; seats @0, @1 and @2 left with no plate or signer"; N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; `fj3_destroyed_at43`'s lines from "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)" to its AT44 line, in that row's order | O | FJ3 | fj3_destroyed_lines_order | |
| §5f | L23460 | "in the cards' order then shape order" | (plan step G, lesson (a): <shape>'s form on a run given several cards, and the cards' order) HN positional with `--card <AH's strings>`, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; in this order "shape 0 of card <dHN>: spendable by D 52560 blocks after each deposit (its D path)", "shape 1 of card <dHN>: still spendable now by X0 (its X0 path)", "shape 0 of card <dAH>: never spendable again: its funds are lost", "sweep shape 1 of card <dHN> now by its X0 path", "then make a successor replacing seats @0 and @2" (`@2`: B, the hot parent, has no carrier left), "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "shape 0:" or "seat @2 (hot): counted as gone" (`hot` is not destroyed) | O | FJ3 | fj3_destroyed_at43_several_cards | |
| §5f | L23503 | "run again without `--destroyed`" | (run what you print; FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` M-5, its step G part) RN, `--destroyed signer@0 --root-letters B,D --held @0`: AT50's <source> command `mr procedure restoring-from-the-root-plate`, taken from its line and run: exit 0, stdout not empty; N, `--destroyed ms1@2 --held @0`: AT44's re-run, the same command with each `--destroyed` left out (`ms1@2` then plain): exit 0; "seat @0 (letter B): assumed safe, since you did not name it", then "seat @1 (letter C): assumed safe, since you did not name it"; no line starts "`--destroyed`:"; no line holds "F now exists only"; no line starting "journal: DATE: " holds " destroyed;" | O | FJ3 | fj3_destroyed_remedies_run | |
| §5f | L23470 | "that path's keys in the shape summary's words" | (plan step G, lesson (a): <path> for an `and`, a `thresh`, a key and a `multi`, and a `thresh` with a lock; plan decision G-D3) GW, `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0: still spendable now by B and C (its B and C path)", "shape 1: still spendable now by B and C (its 2 of {B, C, F} path)", "shape 2: still spendable now by B and C (its B and 1 of {C, F} path)", "sweep shape 0 now by its B and C path", "sweep shape 1 now by its 2 of {B, C, F} path", "sweep shape 2 now by its B and 1 of {C, F} path", "then make a successor replacing seats @2"; no line starts "shape 3:"; GW, `--destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "shape 0: spendable by F 52560 blocks after each deposit (its F path)", then "shape 3: spendable by B 52560 blocks after each deposit (its 1 of {B, C} path)" | O | FJ3 | fj3_destroyed_at43_path_words | |
| §5f | L23478 | "prints only when <list> is not empty (review r1 I-3)" | (plan step G, lesson (a): AT43's successor line with an empty <list>) N positional with `--card <S's strings>` (N retired; S replaced seat @2), `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0 of card <dN>: still spendable now by B and C (its 2 of {B, C, F} path)", "sweep shape 0 of card <dN> now by its 2 of {B, C, F} path", "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone"; no line starts "then make a successor" (F fills no seat of the live chain, S); no line starts "shape 1 of card <dN>" or "shape 0 of card <dS>" | O | FJ3 | fj3_destroyed_successor_line_empty | |
````

````
| §5f | L23493 | "A gone hot seat prints, after the gone card seats' lines" | (plan step G, lesson (b): the shapes in order, the successor line, the counted-as-gone lines ascending with the hot seat's last, AT44, the item lines, AT46) HN, `--destroyed ms1@0 --destroyed signer@0 --destroyed ms1@1 --destroyed signer@1 --destroyed hot --held none`: exit 0; in this order "shape 0: never spendable again: its funds are lost", "shape 1: never spendable again: its funds are lost", "then make a successor replacing seats @0, @1 and @2", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone", the same line for seat @1 (letter D, `--held @1`), "seat @2 (hot): counted as gone: its parent B's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device before it was destroyed, run again without `--destroyed`", "the hot device is gone: the successor's new hot child replaces it (below)", "journal: DATE: the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device destroyed; seats none left only on signers; seats @0, @1 and @2 left with no plate or signer"; N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; `fj3_destroyed_at43`'s lines from "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)" to its AT44 line, in that row's order | O | FJ3 | fj3_destroyed_lines_order | |
| §5f | L23460 | "in the cards' order then shape order" | (plan step G, lesson (a): <shape>'s form on a run given several cards, and the cards' order) HN positional with `--card <AH's strings>`, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; in this order "shape 0 of card <dHN>: spendable by D 52560 blocks after each deposit (its D path)", "shape 1 of card <dHN>: still spendable now by X0 (its X0 path)", "shape 0 of card <dAH>: never spendable again: its funds are lost", "sweep shape 1 of card <dHN> now by its X0 path", "then make a successor replacing seats @0 and @2" (`@2`: B, the hot parent, has no carrier left), "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "shape 0:" or "seat @2 (hot): counted as gone" (`hot` is not destroyed) | O | FJ3 | fj3_destroyed_at43_several_cards | |
| §5f | L23503 | "run again without `--destroyed`" | (run what you print; FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` M-5, its step G part) RN, `--destroyed signer@0 --root-letters B,D --held @0`: AT50's <source> command `mr procedure restoring-from-the-root-plate`, taken from its line and run: exit 0, stdout not empty; N, `--destroyed ms1@2 --held @0`: AT44's re-run, the same command with each `--destroyed` left out (`ms1@2` then plain): exit 0; "seat @0 (letter B): assumed safe, since you did not name it", then "seat @1 (letter C): assumed safe, since you did not name it"; no line starts "`--destroyed`:"; no line holds "F now exists only"; no line starting "journal: DATE: " holds " destroyed;" | O | FJ3 | fj3_destroyed_remedies_run | |
| §5f | L23470 | "that path's keys in the shape summary's words" | (plan step G, lesson (a): <path> for an `and`, a `thresh`, a key and a `multi`, and a `thresh` with a lock; plan decision G-D3) GW, `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0: still spendable now by B and C (its B and C path)", "shape 1: still spendable now by B and C (its 2 of {B, C, F} path)", "shape 2: still spendable now by B and C (its B and 1 of {C, F} path)", "sweep shape 0 now by its B and C path", "sweep shape 1 now by its 2 of {B, C, F} path", "sweep shape 2 now by its B and 1 of {C, F} path", "then make a successor replacing seats @2"; no line starts "shape 3:"; GW, `--destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "shape 0: spendable by F 52560 blocks after each deposit (its F path)", then "shape 3: spendable by B 52560 blocks after each deposit (its 1 of {B, C} path)" | O | FJ3 | fj3_destroyed_at43_path_words | |
| §5f | L23478 | "prints only when <list> is not empty (review r1 I-3)" | (plan step G, lesson (a): AT43's successor line with an empty <list>) N positional with `--card <S's strings>` (N retired; S replaced seat @2), `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0 of card <dN>: still spendable now by B and C (its 2 of {B, C, F} path)", "sweep shape 0 of card <dN> now by its 2 of {B, C, F} path", "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, …; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone"; no line starts "then make a successor" (F fills no seat of the live chain, S); no line starts "shape 1 of card <dN>" or "shape 0 of card <dS>" | O | FJ3 | fj3_destroyed_successor_line_empty | |
````

#### Edit E34: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c | L20130 | "If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`" | (AT66) `mr procedure a-forgotten-passphrase` opens with AT66 and holds the two routes (AT57 and the journal's page 1 give the same partial command; with two cards, the live card as the card is `fj3_at48_r_empty`'s re-run, review r2 I-1); (run what you print, r1 N3) `mr lost-or-stolen <RN's strings> --destroyed root --network testnet --height H --time T`: exit 2, AT33; with `--held @0`: exit 2, AT34; with `--root-letters B,D`: exit 0 | P | FJ3 | fj3_at66_completed_by_refusals | |
````

````
| §5c | L20130 | "If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`" | (AT66) `mr procedure a-forgotten-passphrase` opens with AT66 and holds the two routes (AT57 and the journal's page 1 give the same partial command; with two cards, the live card as the card is `fj3_at48_r_empty`'s re-run, review r2 I-1); (run what you print, r1 N3) the page's `mr lost-or-stolen` and `--destroyed root`, taken from its text, as `mr lost-or-stolen <RN's strings> --destroyed root --network testnet --height H --time T`: exit 2, AT33; with `--held @0`: exit 2, AT34; with the `--root-letters` values of RN's later-card line (`--root-letters B,D`): exit 0 | P | FJ3 | fj3_at66_completed_by_refusals | |
````

#### Edit E35: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L23648 | "appended after every line today's rules print, in this order" | (guard; Build impact (9)) every golden kit-notes output at the J3 build's base differs from HEAD's only by AT72, AT52 and AT73 lines at its end (literals copied at the base) | V | FJ3 | fj3_kit_outputs_gain_only_j3_lines | |
````

````
| §5f | L23648 | "appended after every line today's rules print, in this order" | (guard; Build impact (9)) every golden kit-notes output at the J3 build's base differs from HEAD's only by AT72, AT52 and AT73 lines at its end (literals copied at the base); W-14 stage 1 (base re-captured under walk 2b, spec §11.1): RN's T8 and root rehearsal line carry `--letters B,D` and its later-card line is §5e's; RS's kit notes gain §5e's later-card line right after the block table, before its successor's root rehearsal line, which is §5e's (`--letters B`); each head line found once and put back to the base's before the hash | V | FJ3 | fj3_kit_outputs_gain_only_j3_lines | |
````

#### Edit E36: `design/TRACE_mr_v0_1.md` (replace)

````
| §5c *Root mode* | L14678 | "coin <c> has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only" | G18: `grown(xprv, 2, B)` and coin 3 refused with that text, <c> filled; `root::coin` of every `Network` variant is 0 or 1 | P | W14S1 | w14s1_grown_g18_coin_refused | |
````

````
| §5c *Root mode* | L14678 | "coin <c> has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only" | G18: `grown(xprv, 2, B)` and coin 3 refused with that text, <c> filled; `root::coin` of every `Network` variant is 0 or 1; `grown` and `grown_probe` with letter 0 or 16, and `grown_probe` with a window of 0: `Error::Bip85("a grown letter is B to P (1 to 15), and a window at least one index")` (plan decision, review r1 N4) | P | W14S1 | w14s1_grown_g18_coin_refused | |
````

#### Edit E37: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Horizon* | L11428 | "No refusal reads it" | 5 low bits 20 with the bit after them set decodes as horizon 52 (formerly `Error::ReservedFlag("floor")`); canonical rule 1 refuses only both link flags; a horizon-52 card's set id equals the same card's with horizon 20 (the field is outside the preimage) and its digest differs | D | W14S1 | w14s1_hdr_no_floor_refusal | |
| §3 *Horizon* | L11436 | "a valid card of horizon 52 (before W-14 stage 1 the floor-flag vector, refused as malformed)" | the corpus: `m4_hdr_vec_horizon_52_high_bit` decodes to horizon 52, `m4_hdr_vec_horizon_42_high_bit` to 42, `m4_hdr_vec_horizon_63` to 63, `m4_hdr_vec_horizon_10_refused` is refused with the "11 to 63" text; the manifest names these four and no `m4_hdr_vec_floor_flag_refused` | V | W14S1 | w14s1_hdr_horizon_vectors | |
| §3 *Horizon* | L11397 | "a value of 31 or less writes the same 6 bits as before W-14 (high bit 0), so no card made before changes" | every corpus vector file but the four above is byte-identical to its file at `0e99b034` (card strings, set ids, digests): the corpus drift gate passes with exactly those four files changed | A | W14S1 | w14s1_hdr_cards_unchanged_at_31_or_less | |
| §7 `mr create` | L27913 | "the horizon field holds 11 … 63 years (§3)" | `m13a_common::Cr::new(m13a_common::OH)` with `--delta-blocks 52560` (`m13a_create_core`'s `oh()`, a first card with an epoch axis) and `--horizon 32`, and with `--horizon 63`: exit 0, "horizon: 32 years: the heir's default scan covers" (63 likewise), the card decoding with that horizon and the same set id as with `--horizon 31`; with `--horizon 64`: exit 1, stderr "mr: `--horizon 64`: the horizon field holds 11 … 63 years (§3)"; with `--horizon 10`: today's text, exit 1; N's command (no epoch axis) with `--horizon 32`: exit 1, stderr "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"; `m13b_upgrade_flag_horizon`'s `upgrade` run (`m13b_common::Up::new(m13b_common::OH)` with `axis` `--delta-blocks 52560`, `m13b_upgrade_guard`'s `oh()`) with `--horizon 64` in place of `12`: exit 1, the same range text | P | W14S1 | w14s1_create_horizon_range | |
| §7 `mr create` | L27914 | "The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field)" | (flag row) `create --help` and `upgrade --help`, both forms, print it for `--horizon <years>` | F | W14S1 | w14s1_flag_horizon_help | |
| §7 `mr child` | L29465 | "derives each letter's child by walk 2b (§5c) for the network's coin" | R3 with FX3, `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD`: exit 0, "seat @0 letter B: child of this root at index 274144: matches", "seat @1 letter C: … index 274195 …", "seat @3 letter D: … index 274127 …", "seat @5 letter H: … index 274125 …", "seat @6 letter G: … index 274138 …"; RN with FX1, `--letters B,D`: "seat @1 letter D: child of this root at index 274131: matches" | O | W14S1 | w14s1_child_walk2b_indexes | |
| §5c *Root mode* | L14664 | "so mr child --letters D gives the same D as a run over every mask letter" | FX1, no card: `mr child --network testnet --letters D` prints exactly the words block that `--letters B,D` prints second, and `--letters B` the one it prints first | A | W14S1 | w14s1_child_letters_d_alone_same_d | |
````

````
| §3 *Horizon* | L11428 | "No refusal reads it" | 5 low bits 20 with the bit after them set decodes as horizon 52 (formerly `Error::ReservedFlag("floor")`); canonical rule 1 refuses only both link flags: the bit set on S and A decodes as horizon 52, on N (a first card, no epoch axis) N gets the payload's no-epoch-axis refusal exactly as with the bit clear, and S with the addendum flag and the bit set is refused "malformed: the successor and addendum flags are both set"; S's card with horizon 52 has the set id of the same card with horizon 20 (the field is outside the preimage) and another digest | D | W14S1 | w14s1_hdr_no_floor_refusal | |
| §3 *Horizon* | L11436 | "a valid card of horizon 52 (before W-14 stage 1 the floor-flag vector, refused as malformed)" | the corpus: `m4_hdr_vec_horizon_52_high_bit` decodes to horizon 52, `m4_hdr_vec_horizon_42_high_bit` to 42, `m4_hdr_vec_horizon_63` to 63, `m4_hdr_vec_horizon_10_refused` is refused with the "11 to 63" text; the manifest names these four and no `m4_hdr_vec_floor_flag_refused` | V | W14S1 | w14s1_hdr_horizon_vectors | |
| §3 *Horizon* | L11397 | "a value of 31 or less writes the same 6 bits as before W-14 (high bit 0), so no card made before changes" | every file of `crates/mr-codec/tests/vectors/` but the four horizon vectors above, `m4_hdr_vec_floor_flag_refused.json`, `manifest.json`, `fold_i_identity.json` and `fold_j1_identity.json` is byte-identical to its file at the base `96fcc847`: one SHA-256 over those 435 files, sorted by name, each hashed as name + "\n" + bytes in turn, measured at the base (`git show 96fcc847:<path>`) and pinned, equals today's; the four horizon vector files exist and the floor-flag file does not (plan decision, review r1 M6) | A | W14S1 | w14s1_hdr_cards_unchanged_at_31_or_less | |
| §7 `mr create` | L27913 | "the horizon field holds 11 … 63 years (§3)" | `m13a_common::Cr::new(m13a_common::OH)` with `--delta-blocks 52560` (`m13a_create_core`'s `oh()`, a first card with an epoch axis) and `--horizon 32`, and with `--horizon 63`: exit 0, "horizon: 32 years: the heir's default scan covers" (63 likewise), the card decoding with that horizon and the same set id as with `--horizon 31`; with `--horizon 64`: exit 1, stderr "mr: `--horizon 64`: the horizon field holds 11 … 63 years (§3)"; with `--horizon 10`: today's text, exit 1; N's command (no epoch axis) with `--horizon 32`: exit 1, stderr "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"; `m13b_upgrade_flag_horizon`'s `upgrade` run (`m13b_common::Up::new(m13b_common::OH)` with `axis` `--delta-blocks 52560`, `m13b_upgrade_guard`'s `oh()`) with `--horizon 64` in place of `12`: exit 1, the same range text | P | W14S1 | w14s1_create_horizon_range | |
| §7 `mr create` | L27914 | "The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field)" | (flag row) `create --help` and `upgrade --help`, both forms, print it for `--horizon <years>` | F | W14S1 | w14s1_flag_horizon_help | |
| §7 `mr child` | L29465 | "derives each letter's child by walk 2b (§5c) for the network's coin" | R3 with FX3, `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD`: exit 0, "seat @0 letter B: child of this root at index 274144: matches", "seat @1 letter C: … index 274195 …", "seat @3 letter D: … index 274127 …", "seat @5 letter H: … index 274125 …", "seat @6 letter G: … index 274138 …"; RN with FX1, `--letters B,D`: "seat @1 letter D: child of this root at index 274131: matches"; each index also the first from BASE(1) with its letter, by a scan with `bip85::bip39_entropy` (not `grown`) | O | W14S1 | w14s1_child_walk2b_indexes | |
| §5c *Root mode* | L14664 | "so mr child --letters D gives the same D as a run over every mask letter" | FX1, no card: `mr child --network testnet --letters D` prints exactly the words block that `--letters B,D` prints second, and `--letters B` the one it prints first; D's words are FX1's BIP-85 24-word child at 274131, its first index from BASE(1) with letter D, found by a scan with `bip85::bip39_entropy` (not `grown`) | A | W14S1 | w14s1_child_letters_d_alone_same_d | |
````

#### Edit E38: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e *Root-made seats* | L22352 | "a root that made no seat is not taken: every root makes at least one seat on its first card" | the cut (RF L233 (2)): RA's command with `none`, `NONE` and ` none `, R3A's with `1:none` and `2:None` in place of a value: exit 2, the parser's form with that reason in full | P | W14S1 | w14s1_root_letters_none_refused | |
````

````
| §5e *Root-made seats* | L22345 | "1 … 15 in decimal digits with no sign, no space and no leading zero" | RA's command with `15:B,D` alone: the parser takes it; exit 2, "mr: `--root-letters`: root 1 has no value: give one value per root, 1 … 15" (rule 4) | P | W14S1 | w14s1_root_letters_n_fifteen_taken | |
| §5e *Root-made seats* | L22352 | "a root that made no seat is not taken: every root makes at least one seat on its first card" | the cut (RF L233 (2)): RA's command with `none`, `NONE` and ` none `, R3A's with `1:none` in place of its `1:` value and with `2:None` in place of its `2:` value: exit 2, the parser's form with that reason in full | P | W14S1 | w14s1_root_letters_none_refused | |
````

#### Edit E39: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e *Root-made seats* | L22382 | "every rule of this spec that reads "--root-letters" or "a letter of --root-letters" reads the union" | R3A's command with its two values and with the bare union `B,C,D,E,F,G,H`: the same card strings and the same AT28 condition (G31's and AT28's texts aside); with `2:E,F,J`: exit 1, AT87c for J | A | W14S1 | w14s1_root_letters_union | |
| §5e *Root-made seats* | L22412 | "Copy the values again: the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed" | RA's command with `--root-letters B,D,J`: exit 1, stderr "mr: `--root-letters`: letter J fills no seat of the cards given (their letters: B and D). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If J is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave J out" | P | W14S1 | w14s1_at87c_text | |
| §5e *Root-made seats* | L22388 | "The letters your set's roots made, on a later card of a set made with --root: the --root-letters values of the line" | (flag row) `create --help`, both forms: `--root-letters <[N:]L,…>` with §5e's help in full | F | W14S1 | w14s1_flag_root_letters_help | |
| §5e *Root-made seats* | L22396 | "--root-letters, the letters your old roots made (the --root-letters values of the line" | RNR's command without `--root-letters`: exit 2, stderr "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill" | P | W14S1 | w14s1_root_letters_needed_text | |
| §5e *Root-made seats* | L22429 | "root-made seats <seats>; every other seat is an ordinary seed to this run. If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here" | RNR (bare `B,D`): stdout "`--root-letters B,D`: root-made seats @0 and @1; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card"; RNR with `1:B,D`: the same with `1:B,D`; `chain_text::at26b` given two values opens "`--root-letters 1:B,D --root-letters 2:E`: root-made seats" | O | W14S1 | w14s1_at26b_values | |
| §5e *Root-made seats* | L22445 | "root values given: <flags>; this set has <N> <root\|roots>" | G31: RA's stdout "root values given: `--root-letters B,D`; this set has 1 root. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's"; R3A's "… `--root-letters 1:B,C,D,G,H --root-letters 2:E,F`; this set has 2 roots. …"; R3A with the bare union: "…; this set has 1 root. …"; A (no root): "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's"; RNR: right after AT26b; every run's exit code as before | O | W14S1 | w14s1_g31_printed_back | |
| §5e *The later-card line on every card* | L22476 | "this set has <N> <root\|roots>: give create on every later card of this set these flags, as printed: <root values> --grown none, and mr lost-or-stolen on this set the same flags" | RN's creator kit notes: "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: <pointer>) or their keys; this set has 1 root: give `create` on every later card of this set these flags, as printed: `--root-letters B,D --grown none`, and `mr lost-or-stolen` on this set the same flags", then AT31; R3's: "this set has 2 roots: … `--root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none`, …"; RNR's: `--root-letters E,F --grown none` (its new root only). Run what you print: R3's flags as R3A's `--root-letters` and `--grown` flags: exit 0, R3A's card; RN's flags added to `fj3_refuse_at34`'s run (`mr lost-or-stolen <RN> root --held @0` and the tip): exit 0 | O | W14S1 | w14s1_later_card_line_root_run | W14S1-MD1 |
| §5e *The later-card line on every card* | L22467 | "in an --addendum-to or --supersedes run without --root - that is given --root-letters, right after the block table" | RA's creator kit notes: the later-card line, `--root-letters B,D --grown none`, 1 root, right after the block table and before AT72, AT52 and AT73; RS's: right before the successor's root rehearsal line; R3A's: two roots; A's (no `--root-letters`): no later-card line; Gina's and Ivy's (co-signers) kits: none | O | W14S1 | w14s1_later_card_line_later_card | W14S1-MD1, W14S1-MD2 |
| §5e *AT28* | L22826 | "take out each root plate below in turn and run its command, typing that plate at its prompt" | R3A's stdout: AT28 "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B,C,D,G,H <R3A's strings> --card <R3's strings>`; with root 2's plate, `mr child --check --network testnet --letters E,F <R3A's strings> --card <R3's strings>`; each run must pass. …"; RA's: the one-root clause, then root 1 alone, `--letters B,D` (RN's later-card line says "this set has 1 root", so the clause's "otherwise" applies). Run what you print: each command with its plate: exit 0 | O | W14S1 | w14s1_at28_per_root | |
| §5e *AT28* | L22837 | "A root whose <root n's letters> is empty is not named … this run read `--root-letters` as one root, so if the line" | R3S (root 2's E and F replaced): AT28 names root 1 alone, `--letters B,C,D,G,H`, with no one-root clause; run it: exit 0. R3A with the bare union `B,C,D,E,F,G,H`, and with the lone `1:B,C,D,E,F,G,H`: AT28 opens "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn", then names one command, root 1, `--letters B,C,D,E,F,G,H`, which with FX3 exits 2 ("this root's mask does not list E"). Run what you print, the clause: R3's later-card line says "this set has 2 roots", so the run stops there; R3A's command with that line's values (`--root-letters 1:B,C,D,G,H --root-letters 2:E,F`) in place of the one value: exit 0, the same card strings as the bare-union run, AT28 with no one-root clause and one command per root, each exit 0 with its plate (FX3, FX4) | O | W14S1 | w14s1_at28_root_off_card_not_named | |
| §5e *The successor's root rehearsal line* | L22875 | "each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory" | R3S's creator kit notes: "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): with root 1's plate, `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD`; each run must exit 0 (it prints no words). …", with no "replaced on this card" clause; RS's: root 1, `--letters B`. Run what you print, MR1_CARD the successor's strings: exit 0 | O | W14S1 | w14s1_successor_rehearsal_line_per_root | |
| §5e *The new-root form of the successor command* | L22613 | "one " --root-letters <value>" per value follows part 1" | `mr lost-or-stolen <R3> root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F` and the tip: AT47's command holds " --root-letters 1:B,C,D,G,H --root-letters 2:E,F" after " --network testnet"; `fj3_at47_part1b_without_root`'s run with `1:B,D` for `B,D`: " --root-letters 1:B,D". Run what you print: that command, filled as `fj3_at47_part1b_without_root` fills its own: exit 0 | O | W14S1 | w14s1_part1b_per_value | |
| §5e *AT21* | L22680 | "one " --root-letters <value>" per value, as part 1 and part 1b do" | R3A's command with `--root -` (AT21, exit 1): option (1)'s command carries " --root-letters 1:B,C,D,G,H --root-letters 2:E,F"; RA's command with `--root -` and without `--root-letters`: option (2) reads "… run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command". Run what you print: option (1)'s command, filled as `fj2_at21_option1_runs` fills it: exit 0 | O | W14S1 | w14s1_at21_per_value | |
| §5f `--root-letters` | L23408 | "Its values, the parser's refusals and the four refusals of the values read together are create's" | `mr lost-or-stolen <R3> root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F` and the tip: exit 0, every seat of both roots among the thief's keys, stdout equal to the same run's with the bare union but for AT47's part 1b; `none` and each of §5e's four cross-value cases: exit 2 with §5e's texts; `mr lost-or-stolen --help`, both forms: `--root-letters <[N:]L,…>` with §5f's help | F | W14S1 | w14s1_lost_root_letters_values | |
| §5f AT34 | L23537 | "root needs --root-letters: give the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as --root-letters B,C,D for one root)" | `fj3_refuse_at34`'s run: exit 2, stderr the full text | P | W14S1 | w14s1_at34_text | |
| §5f AT87 | L23586 | "copy the values again (the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page" | `fj3_refuse_at87`'s run: exit 1, stderr the full text | P | W14S1 | w14s1_at87_text | |
| §5f the gone seat | L23795 | "run this again adding the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed" | `fj3_destroyed_root_letters_clause`'s run (RN, `--destroyed ms1@1 --destroyed signer@1 --held none`, no `--root-letters`): the gone seat's <why> ends so. Run what you print: that run with RN's later-card values (`--root-letters B,D`) added: exit 0, no line holds "counted as gone" (as `fj3_destroyed_root_letters_rerun`) | O | W14S1 | w14s1_gone_seat_why_root_letters | |
| §5f AT47 | L24036 | "if a root made any seed of this set, add the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed, after --no-other-addenda or the last --card" | `fj3_at47_text_carry_over`'s run (N, `ms1@2 --held @0`, no `--root-letters`) and RN, `@0 --held @0` (no `--root-letters`): line 10 prints so. Run what you print: that RN run's command with RN's later-card values (`--root-letters B,D`) added after `--no-other-addenda`, filled as `fj3_at47_part1b_without_root` fills its own: exit 0, stdout holds AT28 | O | W14S1 | w14s1_at47_line10_root_letters | |
| §5f AT47, the root line | L24063 | "added after the command's last --root-letters value" | `fj3_at47_root_line`'s run: the root line reads "… with `--root - --root-first-card --seat-map <map>` added after the command's last `--root-letters` value …". Run what you print: those flags added after AT47's command's last `--root-letters` value, filled as `fj3_at47_root_line` fills it: exit 0 | O | W14S1 | w14s1_at47_root_line_last_value | |
| §5e pages | L23057 | "if a root made any seed of this set, the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (--root-letters … and --grown none): create then prints each root's move check" | `mr procedure adding-a-person-addendum` prints step 3 so | O | W14S1 | w14s1_page_adding_a_person_step_3 | W14S1-MD1 |
| §5e pages | L23099 | "If a root made any seed of this set, give the flags of the line "later cards …" in the kit notes of this set's newest card, as printed" | `mr procedure replacing-a-seat` prints it | O | W14S1 | w14s1_page_replacing_a_seat_flags | W14S1-MD1 |
| §5f pages | L24198 | "always add the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the journal's setup page" | `mr procedure something-is-lost-or-stolen-first-steps` prints it | O | W14S1 | w14s1_page_first_steps_root_letters | |
| §5f pages | L24281 | "--root-letters LETTERS being the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed (one --root-letters per root)" | `mr procedure the-root-plate-is-stolen` prints step 1 so. Run what you print: MR1_CARD R3's strings, `--card OTHER_CARD` left out (R3 has no other card), SEATS `@0`, NET `testnet`, H and T the tip, `--root-letters LETTERS` R3's later-card line's values: exit 0 | O | W14S1 | w14s1_page_root_plate_stolen_step_1 | |
| §5f pages | L24336 | "(--root-letters LETTERS being the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed), and act now" | `mr procedure a-lost-item-kept-as-lost` prints the root plate's paragraph so | O | W14S1 | w14s1_page_kept_as_lost_root_letters | |
| §5f pages | L24391 | "later-card flags FLAGS", FLAGS the flags of the line "later cards …" in the kit notes of this set's newest card, copied as printed" | `mr procedure the-journal-first-pages` prints the setup page's line so | O | W14S1 | w14s1_page_journal_setup_flags | W14S1-MD1 |
| §5e *--grown none* | L22496 | "create --grown <value> is taken only with --addendum-to or --supersedes" | (flag row) RA's command with `--grown none`, `--grown NONE` and `--grown " none "`: exit 0, stdout equal to RA's without it; RN's command with `--grown none`: exit 2, clap's text naming `--addendum-to` and `--supersedes`; `create --help`, both forms: `--grown <none>` with §5e's help | F | W14S1 | w14s1_flag_grown_none_create | W14S1-MD1 |
| §5e *--grown none* | L22504 | "give none, as the line "later cards …" in the kit notes of this set's newest card prints it" | RA's command with `--grown K=D`, `--grown x` and `--grown ""`: exit 2, stderr "invalid value for '--grown <none>' at position <p> (not echoed): give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it" | P | W14S1 | w14s1_grown_value_refused | W14S1-MD1 |
| §5e *--grown none* | L22509 | "--grown none names no seed: give it alone" | RA's command with `--grown none --grown none`: exit 2, "mr: `--grown none` names no seed: give it alone"; with `--root-letters 1:B --root-letters 1:B` as well: §5e's rule 2 text (the `--root-letters` refusals come first); through the library, as `w14s1_root_letters_refusal_order`'s library legs: R3A's `CreateRequest` with `grown` two `GrownValue::None` (`mr_codec::chain_text`): code 2, the message exactly "`--grown none` names no seed: give it alone"; with `root_letters` two bare values as well: rule 1's text; RNR's `CreateRequest`, `root_first_card` false, with two `GrownValue::None`: T25 (AT23)'s text | P | W14S1 | w14s1_grown_twice_refused | W14S1-MD1 |
````

````
| §5e *Root-made seats* | L22382 | "every rule of this spec that reads "--root-letters" or "a letter of --root-letters" reads the union" | R3A's command with its two values and with the bare union `B,C,D,E,F,G,H`: the same card strings and the same AT28 condition (G31's and AT28's texts aside); with its `2:` value replaced by `2:E,F,J`, its `1:` value kept (review r3 M2): exit 1, AT87c for J (the union holds J, which no seat of R3 has) | A | W14S1 | w14s1_root_letters_union | |
| §5e *Root-made seats* | L22412 | "Copy the values again: the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed" | RA's command with `--root-letters B,D,J`: exit 1, stderr "mr: `--root-letters`: letter J fills no seat of the cards given (their letters: B and D). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If J is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave J out" | P | W14S1 | w14s1_at87c_text | |
| §5e *Root-made seats* | L22388 | "The letters your set's roots made, on a later card of a set made with --root: the --root-letters values of the line" | (flag row) `create --help`, both forms: `--root-letters <[N:]L,…>` with §5e's help in full | F | W14S1 | w14s1_flag_root_letters_help | |
| §5e *Root-made seats* | L22396 | "--root-letters, the letters your old roots made (the --root-letters values of the line" | RNR's command without `--root-letters`: exit 2, stderr "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill" | P | W14S1 | w14s1_root_letters_needed_text | |
| §5e *Root-made seats* | L22429 | "root-made seats <seats>; every other seat is an ordinary seed to this run. If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here" | RNR (bare `B,D`): stdout "`--root-letters B,D`: root-made seats @0 and @1; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card"; RNR with `1:B,D`: the same with `1:B,D`; `chain_text::at26b` given two values opens "`--root-letters 1:B,D --root-letters 2:E`: root-made seats"; RA and RS (no `--root -`): no AT26b. Run what you print (FOLLOWUPS `w14s1-runs-owed` (14)): RNR's command with its `--root-letters` value replaced by the flags of RN's later-card line, taken from RN's creator kit notes (`--root-letters B,D --grown none`): exit 0, AT26b with `--root-letters B,D`, RNR's card strings; `chain_text::at26b(&RootLetters::PerRoot({1: {B, D}, 2: {E}}), &[0, 2])` is that text in full with seats "@0 and @2", and with no seat "none" | O | W14S1 | w14s1_at26b_values | |
| §5e *Root-made seats* | L22445 | "root values given: <flags>; this set has <N> <root\|roots>" | G31: RA's stdout "root values given: `--root-letters B,D`; this set has 1 root. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's"; R3A's "… `--root-letters 1:B,C,D,G,H --root-letters 2:E,F`; this set has 2 roots. …"; R3A with the bare union: "…; this set has 1 root. …"; A (no root): "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's"; RNR: right after AT26b; every run's exit code as before; RS: as RA's; J1's S: the "none" form; RN (a first card): no line beginning "root values given: ". Run what you print (FOLLOWUPS `w14s1-runs-owed` (15)): RA's and R3A's commands with their `--root-letters` (and `--grown`) values replaced by the flags of RN's and R3's later-card lines, taken from their creator kit notes: exit 0, RA's and R3A's card strings, G31 echoing those values | O | W14S1 | w14s1_g31_printed_back | |
| §5e *The later-card line on every card* | L22476 | "this set has <N> <root\|roots>: give create on every later card of this set these flags, as printed: <root values> --grown none, and mr lost-or-stolen on this set the same flags" | RN's creator kit notes: "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: <pointer>) or their keys; this set has 1 root: give `create` on every later card of this set these flags, as printed: `--root-letters B,D --grown none`, and `mr lost-or-stolen` on this set the same flags", then AT31; R3's: "this set has 2 roots: … `--root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none`, …"; RNR's: `--root-letters E,F --grown none` (its new root only). Run what you print: R3's flags as R3A's `--root-letters` and `--grown` flags: exit 0, R3A's card; RN's flags added to `fj3_refuse_at34`'s run (`mr lost-or-stolen <RN> root --held @0` and the tip), its `mr lost-or-stolen` taken from RN's line: exit 0 | O | W14S1 | w14s1_later_card_line_root_run | W14S1-MD1 |
| §5e *The later-card line on every card* | L22467 | "in an --addendum-to or --supersedes run without --root - that is given --root-letters, right after the block table" | RA's creator kit notes: the later-card line, `--root-letters B,D --grown none`, 1 root, right after the block table and before AT72, AT52 and AT73; RS's: right before the successor's root rehearsal line; R3A's: two roots; A's (no `--root-letters`): no later-card line; Gina's and Ivy's (co-signers) kits: none; Bob's kits (heirs) of RA and R3A: none. Run what you print (FOLLOWUPS `w14s1-runs-owed` (17)): RSA's command (an addendum of RS with `--card <RN>`) with its `--root-letters` replaced by RS's line's flags: exit 0, G31 "root values given: `--root-letters B,D`; this set has 1 root. …", RSA's card; an addendum of RN with `--card <RA>` adding co-signer Jo at @3 (ordinary seed J, `--shapes wsh(multi(2,@0,@3))`) given RA's line's flags: exit 0, the same G31; an addendum of R3 with `--card <R3A>` adding co-signer Jo at @8 (ordinary seed J, `--shapes wsh(multi(2,@0,@8))`) given R3A's line's flags: exit 0, G31 "… `--root-letters 1:B,C,D,G,H --root-letters 2:E,F`; this set has 2 roots. …" | O | W14S1 | w14s1_later_card_line_later_card | W14S1-MD1, W14S1-MD2 |
| §5e *AT28* | L22826 | "take out each root plate below in turn and run its command, typing that plate at its prompt" | R3A's stdout: AT28 "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B,C,D,G,H <R3A's strings> --card <R3's strings>`; with root 2's plate, `mr child --check --network testnet --letters E,F <R3A's strings> --card <R3's strings>`; each run must pass. …"; RA's: the one-root clause, then root 1 alone, `--letters B,D` (RN's later-card line says "this set has 1 root", so the clause's "otherwise" applies). Run what you print: each command with its plate: exit 0 | O | W14S1 | w14s1_at28_per_root | |
| §5e *AT28* | L22837 | "A root whose <root n's letters> is empty is not named … this run read `--root-letters` as one root, so if the line" | R3S (root 2's E and F replaced): AT28 names root 1 alone, `--letters B,C,D,G,H`, with no one-root clause; run it: exit 0. R3A with the bare union `B,C,D,E,F,G,H`, and with the lone `1:B,C,D,E,F,G,H`: AT28 opens "before you engrave this card or deposit anything: this run read `--root-letters` as one root, so if the line \"later cards …\" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise take out each root plate below in turn", then names one command, root 1, `--letters B,C,D,E,F,G,H`, which with FX3 exits 2 ("this root's mask does not list E"). Run what you print, the clause: R3's later-card line says "this set has 2 roots", so the run stops there; R3A's command with that line's values (`--root-letters 1:B,C,D,G,H --root-letters 2:E,F`) in place of the one value: exit 0, the same card strings as the bare-union run, AT28 with no one-root clause and one command per root, each exit 0 with its plate (FX3, FX4) | O | W14S1 | w14s1_at28_root_off_card_not_named | |
| §5e *The successor's root rehearsal line* | L22875 | "each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory" | R3S's creator kit notes: "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): with root 1's plate, `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD`; each run must exit 0 (it prints no words). …", with no "replaced on this card" clause; RS's: root 1, `--letters B`. Run what you print, MR1_CARD the successor's strings: exit 0 | O | W14S1 | w14s1_successor_rehearsal_line_per_root | |
| §5e *The new-root form of the successor command* | L22613 | "one " --root-letters <value>" per value follows part 1" | `mr lost-or-stolen <R3> root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F` and the tip: exit 0; AT47's command holds " --root-letters 1:B,C,D,G,H --root-letters 2:E,F" after " --network testnet"; `fj3_at47_part1b_without_root`'s run with `1:B,D` for `B,D`: exit 0, the command holds " --root-letters 1:B,D" after " --network testnet". Run what you print (review r4 S1 M2): R3's command, filled as `fj3_at47_part1b_without_root` fills its own: each seat @<i> of <R> (all seven) with KEY `fj1_common::rec(<L>, i, 1)` and WORD1 `fj1_common::word1(<L>, i)`, <L> the letter AT47's line 3 prints for it, and "…" = `--role alice=creator:<every new letter> --role bob=heir:<@3's letter> --role carol=heir:<@6's letter> --no-other-cards-on-these-paths` and the tip, stdin the hot device's label: exit 0; RN's `1:B,D` command, filled exactly as `fj3_at47_part1b_without_root` fills its own (KEY A0r1, WORD1 A1, "…" = `--keys @1=FX1.D1r0 --role alice=creator:A --role bob=heir:D --no-other-cards-on-these-paths` and the tip): exit 0 | O | W14S1 | w14s1_part1b_per_value | |
| §5e *The new-root form of the successor command* | L22613 | "the `<n>:` values in ascending <n>, each as given (a lone `1:` value keeps its `1:`), its letters in capitals, each once, ascending, comma-separated" | `mr lost-or-stolen <R3> root --held @0 --root-letters 2:f,e --root-letters 1:h,G,d,C,b,B` and the tip: exit 0, AT47's command holds " --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace " | O | W14S1 | w14s1_part1b_value_order | |
| §5e *AT21* | L22680 | "one " --root-letters <value>" per value, as part 1 and part 1b do" | R3A's command with `--root -` (AT21, exit 1): option (1)'s command carries " --root-letters 1:B,C,D,G,H --root-letters 2:E,F"; RA's command with `--root -` and without `--root-letters`: option (2) reads "… run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command". Run what you print: option (1)'s command, filled as `fj2_at21_option1_runs` fills it: exit 0 (R3A's `--shapes`, `--keys`, `--word1`, roles and `--grown none`, the tip, `--no-other-cards-on-these-paths`): exit 0, R3A's card strings | O | W14S1 | w14s1_at21_per_value | |
| §5f `--root-letters` | L23408 | "Its values, the parser's refusals and the four refusals of the values read together are create's" | `mr lost-or-stolen <R3> root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F` and the tip: exit 0, every seat of both roots among the thief's keys (AT47's journal line: "seats @0, @1, @2, @3, @4, @5 and @6 compromised"; with root 1's value alone, `--root-letters 1:B,C,D,G,H`, "seats @0, @1, @3, @5 and @6 compromised"), stdout equal to the same run's with the bare union but for AT47's part 1b; `none` and each of §5e's four cross-value cases: exit 2 with §5e's texts; `mr lost-or-stolen --help`, both forms: `--root-letters <[N:]L,…>` with §5f's help | F | W14S1 | w14s1_lost_root_letters_values | |
| §5f step 1 | L23498 | "Then (W-14 stage 1), before step 2: §5e's per-root `--root-letters` refusals 1 to 4 and its repeated `--grown none` refusal" | (order) R3, `root --held x --root-letters B,C,D,G,H --root-letters 2:E,F --grown none --grown none`: exit 2, refusal 1 (§5e) on stderr, neither the `--grown` repeat text nor step 2's `--held x` text; R3, `root --held x --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none`: exit 2, "mr: `--grown none` names no seed: give it alone", no `--held x` text; the same without `--held`: exit 2, the same text, not AT33 | P | W14S1 | w14s1_lost_root_letters_refusal_order | |
| §5f AT34 | L23537 | "root needs --root-letters: give the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as --root-letters B,C,D for one root)" | `fj3_refuse_at34`'s run: exit 2, stderr the full text. Run what you print: that run with the `--root-letters` values of RN's later-card line, as printed (`--root-letters B,D`), added: exit 0, no "mr: " on stderr | P | W14S1 | w14s1_at34_text | |
| §5f AT87 | L23586 | "copy the values again (the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page" | `fj3_refuse_at87`'s run (RN, `root --root-letters B,K --held @0`): exit 1, stderr the full text. Run what you print: that run with the values of RN's later-card line, as printed (`B,D`), in place of its own: exit 0, no "mr: " on stderr | P | W14S1 | w14s1_at87_text | |
| §5f the gone seat | L23795 | "run this again adding the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed" | `fj3_destroyed_root_letters_clause`'s run (RN, `--destroyed ms1@1 --destroyed signer@1 --held none`, no `--root-letters`): the gone seat's <why> ends so. Run what you print: that run with RN's later-card values (`--root-letters B,D`) added: exit 0, no line holds "counted as gone" (as `fj3_destroyed_root_letters_rerun`) | O | W14S1 | w14s1_gone_seat_why_root_letters | |
| §5f AT47 | L24036 | "if a root made any seed of this set, add the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed, after --no-other-addenda or the last --card" | `fj3_at47_text_carry_over`'s run (N, `ms1@2 --held @0`, no `--root-letters`) and RN, `@0 --held @0` (no `--root-letters`): the line right after AT47's command line is line 10, as quoted. Run what you print: that RN run's command with RN's later-card values (the `--root-letters` words of the backtick pair of the line "later cards …" in kit alice's notes of RN, the set's newest card: `--root-letters B,D`) added right after `--no-other-addenda`, filled as `fj3_at47_part1b_without_root` fills its own (KEY A0r1, WORD1 A1, "…" = `--keys @1=FX1.D1r0 --role alice=creator:A --role bob=heir:D --no-other-cards-on-these-paths` and the tip): exit 0, stdout holds AT28 with root 1's command for `--letters D` | O | W14S1 | w14s1_at47_line10_root_letters | |
| §5f AT47, the root line | L24063 | "added after the command's last --root-letters value" | `fj3_at47_root_line`'s run: the root line reads "… with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value …" (the whole line as `fj3_at47_root_line` gives it); R3, `root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F`: its root line holds the same clause and the command's last `--root-letters` value is `2:E,F`. Run what you print, for each: the root line's backticked flags inserted right after the command's last `--root-letters` value; KEY and WORD1 of each seat @<i> of <list> from `fj2_common::root_with_letters(<letters>)`'s child <L> (`wrec(root, <L>, i, 1)`, `wword1(root, <L>)`), <letters> the root line's letters and <L> seat @<i>'s; "…" = the roles (RN: `--role alice=creator:C,E --role bob=heir:E`; R3: `--role alice=creator:<every new letter> --role bob=heir:<@3's letter> --role carol=heir:<@6's letter>`), `--no-other-cards-on-these-paths` and the tip; stdin `root_stdin` of that root: exit 0 | O | W14S1 | w14s1_at47_root_line_last_value | |
| §5e pages | L23057 | "if a root made any seed of this set, the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (--root-letters … and --grown none): create then prints each root's move check" | `mr procedure adding-a-person-addendum` prints step 3 so. Run what you print (FOLLOWUPS `w14s1-runs-owed` (28)): the page's stem `mr create --addendum-to`, taken from the page, then RN's strings, RA's other flags (its `--root-letters` left out), the flags of RN's later-card line and the tip: exit 0, RA's card strings, AT28 printed | O | W14S1 | w14s1_page_adding_a_person_step_3 | W14S1-MD1 |
| §5e pages | L23099 | "If a root made any seed of this set, give the flags of the line "later cards …" in the kit notes of this set's newest card, as printed" | `mr procedure replacing-a-seat` prints it. Run what you print (FOLLOWUPS `w14s1-runs-owed` (29)): the page's stem `mr create --supersedes`, taken from the page, then RN's strings, RS's other flags (its `--root-letters` left out), the flags of RN's later-card line and the tip: exit 0, RS's card strings, AT28 printed | O | W14S1 | w14s1_page_replacing_a_seat_flags | W14S1-MD1 |
| §5f pages | L24198 | "always add the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the journal's setup page" | `mr procedure something-is-lost-or-stolen-first-steps` prints it. Run what you print: the page's `mr lost-or-stolen MR1_CARD ITEM …` filled for RN (MR1_CARD RN's strings, ITEM `@0`, never `root`: a typed word that spells a verb retypes the command for the runs lint's definition 2, review r4 S2 M1; `--card OTHER_CARD` left out; SEATS `@1`; NET `testnet`; H and T the tip), with RN's later-card `--root-letters` values (`--root-letters B,D`) added: exit 0, no "mr: " on stderr | O | W14S1 | w14s1_page_first_steps_root_letters | |
| §5f pages | L24281 | "--root-letters LETTERS being the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed (one --root-letters per root)" | `mr procedure the-root-plate-is-stolen` prints step 1 so. Run what you print: MR1_CARD R3's strings, `--card OTHER_CARD` left out (R3 has no other card), SEATS `@0`, NET `testnet`, H and T the tip, `--root-letters LETTERS` R3's later-card line's values: exit 0 | O | W14S1 | w14s1_page_root_plate_stolen_step_1 | |
| §5f pages | L24336 | "(--root-letters LETTERS being the --root-letters values of the line "later cards …" in the kit notes of this set's newest card, as printed), and act now" | `mr procedure a-lost-item-kept-as-lost` prints the root plate's paragraph so. Run what you print: the paragraph's command on R3 (MR1_CARD R3's strings, `--card OTHER_CARD` left out, SEATS `@0`, NET `testnet`, H and T the tip, `--root-letters LETTERS` R3's later-card line's values, one `--root-letters` per root): exit 0, no "mr: " on stderr | O | W14S1 | w14s1_page_kept_as_lost_root_letters | |
| §5f pages | L24391 | "later-card flags FLAGS", FLAGS the flags of the line "later cards …" in the kit notes of this set's newest card, copied as printed" | `mr procedure the-journal-first-pages` prints the setup page's line so; the later-card line's flags are those words: RN's `--root-letters B,D --grown none`, R3's `--root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none` | O | W14S1 | w14s1_page_journal_setup_flags | W14S1-MD1 |
| §5e *--grown none* | L22496 | "create --grown <value> is taken only with --addendum-to or --supersedes" | (flag row) RA's command with `--grown none`, `--grown NONE` and `--grown " none "`: exit 0, stdout equal to RA's without it; RN's command with `--grown none`: exit 2, clap's text naming `--addendum-to` and `--supersedes`; `create --help`, both forms: `--grown <none>` with §5e's help | F | W14S1 | w14s1_flag_grown_none_create | W14S1-MD1 |
| §5e *--grown none* | L22504 | "give none, as the line "later cards …" in the kit notes of this set's newest card prints it" | RA's command with `--grown K=D`, `--grown x` and `--grown ""`: exit 2, stderr "invalid value for '--grown <none>' at position <p> (not echoed): give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it" | P | W14S1 | w14s1_grown_value_refused | W14S1-MD1 |
| §5e *--grown none* | L22509 | "--grown none names no seed: give it alone" | RA's command with `--grown none --grown none`: exit 2, "mr: `--grown none` names no seed: give it alone"; with `--root-letters 1:B --root-letters 1:B` as well: §5e's rule 2 text (the `--root-letters` refusals come first); through the library, as `w14s1_root_letters_refusal_order`'s library legs: R3A's `CreateRequest` with `grown` two `GrownValue::None` (`mr_codec::chain_text`): code 2, the message exactly "`--grown none` names no seed: give it alone"; with `root_letters` two bare values as well: rule 1's text; RNR's `CreateRequest`, `root_first_card` false, with two `GrownValue::None`: T25 (AT23)'s text | P | W14S1 | w14s1_grown_twice_refused | W14S1-MD1 |
| §5e *--grown none* | L22514 | "after the --root-letters refusals above" | RNR's command without `--root-letters` and with `--grown none --grown none`: exit 2, stderr exactly the required-`--root-letters` text (`w14s1_root_letters_needed_text`'s), not the repeat's | P | W14S1 | w14s1_grown_twice_after_root_letters_needed | |
````

#### Edit E40: `scripts/trace-quote-allowlist.txt` (replace)

````
["fi_chain_abandon_art_full_mask_base_inclusive", "abandon ×23 art (fp 5436d724), full-mask loop, mainnet B 270028 df53676e (the base itself, the inclusive edge)"]
["fi_chain_bip85_test_xprv_full_mask_mainnet_signet", "the BIP-85 test xprv, full-mask loop, mainnet B 270052"]
["fi_chain_letters_filter_d_at_b_successor_index", "on mask {B, D}, --letters D gives D at B's successor index, never D's first index from the base"]
["fi_chain_t3_window_exhausted", "root <n>'s chain passes index <b+4095> without letter <L>"]
["fi_chain_two_miss_rules_count_toward_window", "both count toward the window"]
["fi_checklist_t8_line", "on the offline computer, with root <n> read from its plate, run mr child --check --network <net> MR1_CARD at this sitting"]
["fi_checklist_t8_root_plate_as_ms1_and_words", "typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat"]
["fi_kits_root_rehearsal_line", "rehearse yearly, on the offline computer: mr child --check --network <net> MR1_CARD, typing root <n>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0"]
["fi_mr_child_letters_filter_d_at_b_successor_index", "on mask {B, D}, --letters D gives D at B's successor index"]
["fi_root_source_coins_vector", "fp 67db4865; mainnet B 270060 40e06d27, D 270076 e87d9f4a"]
["fj1_hdr_floor_flag_still_refused", "stays reserved and must be 0"]
["fj2_at21_without_root_letters", "run this command again with --root-letters <L>,<L>"]
["fj2_flag_root_letters_help", "The letters your set's roots made, as every line"]
["fj2_kit_later_card_line_and_at31", "give create --root-letters <list> on every later card of this set"]
["fj2_root_letters_every_kit_line", "\" in the kit notes of this set's cards"]
["fj2_root_letters_every_kit_line", "If any line \"root"]
["fj2_t21_at28_addendum", "before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn"]
["fj2_t21_rehearsal_line_successor", "typing in turn each root plate of this set that made any of letters <kept root letters> (the lines"]
["fj2_t21_two_roots", "once per such plate, typing that plate at its prompt; each run must pass"]
["fj2_t21_unused_root_plate", "none of whose letters is among them is not named"]
["fj3_destroyed_root_letters_rerun", "run this again adding --root-letters with the letters from every"]
["fj3_flag_root_letters_values", "Its grammar is create's"]
["fj3_refuse_at34", "root needs --root-letters: copy the letters from every line"]
````

````
````

#### Edit E41: `scripts/trace-quote-allowlist.txt` (replace)

````
["m4_hdr_horizon_field", "horizon 5 bits + floor flag(0) iff horizon flag"]
["m4_hdr_reserved_floor_flag", "horizon 5 bits + floor flag(0)"]
````

````
````

#### Edit E42: `scripts/trace-runs-allowlist.txt` (replace)

````
["fi_checklist_t8_line", "runs nothing printed"]
["fi_checklist_words_prefix_before_typing_lines", "runs nothing printed"]
["fi_create_root_has_no_key_tail", "runs nothing printed"]
````

````
["fi_checklist_words_prefix_before_typing_lines", "runs nothing printed"]
````

#### Edit E43: `scripts/trace-runs-allowlist.txt` (replace)

````
["fi_kits_creator_notes_t8_destroy_history_off_wipe_lines", "runs nothing printed"]
["fi_kits_j11_line_own_letters_only", "runs nothing printed"]
["fi_kits_key_source_gloss", "runs nothing printed"]
["fi_kits_mk_encode_commands_carry_every_shape_stub", "runs nothing printed"]
["fi_kits_named_lines_identical_with_and_without_passphrase", "runs nothing printed"]
["fi_kits_remint_child_source_and_other_kits_mk1", "runs nothing printed"]
["fi_kits_root_made_plate_line_and_mint_lines_end_with_ctrl_d", "runs nothing printed"]
["fi_kits_root_rehearsal_line", "runs nothing printed"]
````

````
["fi_kits_j11_line_own_letters_only", "runs nothing printed"]
["fi_kits_key_source_gloss", "runs nothing printed"]
["fi_kits_mk_encode_commands_carry_every_shape_stub", "runs nothing printed"]
["fi_kits_remint_child_source_and_other_kits_mk1", "runs nothing printed"]
["fi_kits_root_made_plate_line_and_mint_lines_end_with_ctrl_d", "runs nothing printed"]
````

#### Edit E44: `scripts/trace-runs-allowlist.txt` (replace)

````
["fj2_at22_privacy_replacement_runs", "runs nothing printed"]
````

````
````

#### Edit E45: `scripts/trace-runs-allowlist.txt` (replace)

````
["fj2_proc_later_cards_text", "runs nothing printed"]
````

````
````

#### Edit E46: `scripts/trace-runs-allowlist.txt` (replace)

````
["fj2_root_letters_no_seat", "runs nothing printed"]
["fj2_root_letters_printed_back", "runs nothing printed"]
["fj2_t21_at28_addendum", "runs nothing printed"]
````

````
["fj2_root_letters_printed_back", "runs nothing printed"]
````

#### Edit E47: `scripts/trace-runs-allowlist.txt` (replace)

````
["fj3_at66_completed_by_refusals", "runs nothing printed"]
````

````
````

#### Edit E48: `scripts/trace-runs-allowlist.txt` (replace)

````
# Owed to the W-14 stage 1 build (spec PR 112; FOLLOWUP w14s1-runs-owed):
# each line is a W14S1 printed-command row whose test the build writes.
# The build's GREEN commit drops each line (the test runs the printed
# command), or, only for a row the FOLLOWUP marks (P), partial-command
# advice, puts the row's "runs nothing printed" line in its place. It
# adds no other line. (design/agent-reports/w14-stage1-runs-lint-decision.md)
["w14s1_at21_per_value", "test not found: w14s1_at21_per_value"]
["w14s1_at26b_values", "test not found: w14s1_at26b_values"]
["w14s1_at28_per_root", "test not found: w14s1_at28_per_root"]
["w14s1_at28_root_off_card_not_named", "test not found: w14s1_at28_root_off_card_not_named"]
["w14s1_at34_text", "test not found: w14s1_at34_text"]
["w14s1_at47_line10_root_letters", "test not found: w14s1_at47_line10_root_letters"]
["w14s1_at47_root_line_last_value", "test not found: w14s1_at47_root_line_last_value"]
["w14s1_at87_text", "test not found: w14s1_at87_text"]
["w14s1_at87c_text", "test not found: w14s1_at87c_text"]
["w14s1_g31_printed_back", "test not found: w14s1_g31_printed_back"]
["w14s1_gone_seat_why_root_letters", "test not found: w14s1_gone_seat_why_root_letters"]
["w14s1_has_no_key_root_tail_letters", "test not found: w14s1_has_no_key_root_tail_letters"]
["w14s1_later_card_line_later_card", "test not found: w14s1_later_card_line_later_card"]
["w14s1_later_card_line_root_run", "test not found: w14s1_later_card_line_root_run"]
["w14s1_page_adding_a_person_step_3", "test not found: w14s1_page_adding_a_person_step_3"]
["w14s1_page_first_steps_root_letters", "test not found: w14s1_page_first_steps_root_letters"]
["w14s1_page_kept_as_lost_root_letters", "test not found: w14s1_page_kept_as_lost_root_letters"]
["w14s1_page_replacing_a_seat_flags", "test not found: w14s1_page_replacing_a_seat_flags"]
["w14s1_page_root_plate_stolen_step_1", "test not found: w14s1_page_root_plate_stolen_step_1"]
["w14s1_part1b_per_value", "test not found: w14s1_part1b_per_value"]
["w14s1_proc_first_sitting_step_3", "test not found: w14s1_proc_first_sitting_step_3"]
["w14s1_proc_first_sitting_step_7", "test not found: w14s1_proc_first_sitting_step_7"]
["w14s1_proc_refuses_root_step_2_2", "test not found: w14s1_proc_refuses_root_step_2_2"]
["w14s1_proc_rehearsing_root_step_1", "test not found: w14s1_proc_rehearsing_root_step_1"]
["w14s1_proc_restoring_later_cards", "test not found: w14s1_proc_restoring_later_cards"]
["w14s1_proc_restoring_own_letters_only", "test not found: w14s1_proc_restoring_own_letters_only"]
["w14s1_proc_restoring_two_root_plates", "test not found: w14s1_proc_restoring_two_root_plates"]
["w14s1_root_letters_needed_text", "test not found: w14s1_root_letters_needed_text"]
["w14s1_root_rehearsal_line_names_letters", "test not found: w14s1_root_rehearsal_line_names_letters"]
["w14s1_successor_rehearsal_line_per_root", "test not found: w14s1_successor_rehearsal_line_per_root"]
["w14s1_t8_letters_rule", "test not found: w14s1_t8_letters_rule"]
["w14s1_t8_line_names_letters", "test not found: w14s1_t8_line_names_letters"]
````

````
# W-14 stage 1's partial-command advice rows (FOLLOWUP w14s1-runs-owed, class (P)):
# each test puts the advised words, taken from the printed text, in the row's
# own command and runs it, which definition 2 cannot judge (the build's
# RED commit put each in place of the row's owed "test not found" line).
["w14s1_at26b_values", "runs nothing printed"]
["w14s1_at34_text", "runs nothing printed"]
["w14s1_at87_text", "runs nothing printed"]
["w14s1_at87c_text", "runs nothing printed"]
["w14s1_g31_printed_back", "runs nothing printed"]
["w14s1_gone_seat_why_root_letters", "runs nothing printed"]
["w14s1_later_card_line_later_card", "runs nothing printed"]
["w14s1_proc_restoring_later_cards", "runs nothing printed"]
["w14s1_root_letters_needed_text", "runs nothing printed"]
````

#### Edit E49: `scripts/trace-runs-rows.txt` (replace)

````
["fj1_export_watch_runs_without_gate", "printed"]
````

````
["fj1_export_watch_runs_without_gate", "printed"]
# W-14 stage 1 build, section G: three fold J guard rows, each in its place
# (fj1_..., fj2_root_outputs_..., fj3_kit_outputs_...) compare whole
# outputs with their bases; they run no command an output prints (their
# stage-1 texts hold `mr child --check` lines as expected text only).
["fj1_first_card_outputs_gain_only_j1_lines", "not printed"]
````

#### Edit E50: `scripts/trace-runs-rows.txt` (replace)

````
["fj2_heir_check_two_seats", "printed"]
````

````
["fj2_heir_check_two_seats", "printed"]
["fj2_kit_later_card_line_and_at31", "printed"]
````

#### Edit E51: `scripts/trace-runs-rows.txt` (replace)

````
["fj2_root_letters_printed_back", "printed"]
````

````
["fj2_root_letters_printed_back", "printed"]
["fj2_root_outputs_gain_only_j2_lines", "not printed"]
````

#### Edit E52: `scripts/trace-runs-rows.txt` (replace)

````
["fj3_at48_member_runs", "printed"]
````

````
["fj3_at48_member_runs", "printed"]
["fj3_at48_not_gone", "not printed"]
````

#### Edit E53: `scripts/trace-runs-rows.txt` (replace)

````
["fj3_kit_at72", "printed"]
````

````
["fj3_kit_at72", "printed"]
["fj3_kit_outputs_gain_only_j3_lines", "not printed"]
````

#### Edit E54: `scripts/trace-runs-rows.txt` (replace)

````
["w14s1_gone_seat_why_root_letters", "printed"]
````

````
["w14s1_gone_seat_why_root_letters", "printed"]
# Section P: refusal-order rows; their tests pin AT23, whose
# text names a stem (`mr create --addendum-to`) the row is not about.
["w14s1_grown_twice_refused", "not printed"]
````

#### Edit E55: `scripts/trace-runs-rows.txt` (replace)

````
["w14s1_part1b_per_value", "printed"]
````

````
["w14s1_part1b_per_value", "printed"]
["w14s1_part1b_value_order", "printed"]
````

#### Edit E56: `scripts/trace-runs-rows.txt` (replace)

````
["w14s1_root_letters_needed_text", "printed"]
````

````
["w14s1_root_letters_needed_text", "printed"]
["w14s1_root_letters_refusal_order", "not printed"]
````
