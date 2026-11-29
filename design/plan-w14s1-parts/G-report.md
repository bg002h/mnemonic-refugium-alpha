# W-14 stage 1 build plan, section G: the fold J guards (report)

Branch `sec/w14s1-g` (worktree `/scratch/code/shibboleth/mr-w14s1-sec-g`,
base `af5fc21b`). Commits: `4e2df04a` (tests), `6653c8ea` (TRACE and lint
lists), and this report.

## (a) Rows

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| `fj1_first_card_bytes_unchanged` | `crates/mr-cli/tests/fj1_guard.rs` (base `fj1_base/cards.json`) | rewritten (base re-captured; no code change) | walk 2b: `crates/mr-codec/src/bip85.rs:200: let base = GROWN_BASE + GROWN_WINDOW * coin; -> let base = GROWN_BASE + 100 + GROWN_WINDOW * coin;` (fails at `fj1_guard.rs:767`, the bytes comparison). Stage-1 text: none; the row compares card bytes only, which no text change can move | not listed (not a printed row) |
| `fj1_first_card_outputs_gain_only_j1_lines` | `fj1_guard.rs` (base `fj1_base/runs.json`) | rewritten | walk 2b: `bip85.rs:200` as above (fails at `fj1_guard.rs:876`, the stdout comparison); text: `crates/mr-codec/src/error.rs:682: every letter of \`--letters\` matches -> every letter of --letters matches` (fails at `fj1_guard.rs:239`, `g_once`) | `not printed` (added) |
| `fj2_root_outputs_gain_only_j2_lines` | `fj2_guard.rs` (base `fj2_base/runs.json`) | rewritten | walk 2b: `bip85.rs:200` (fails at `fj2_guard.rs:88`, the stderr comparison); text: `error.rs:682` (fails at `g_once`) | `not printed` (added) |
| `fj3_kit_outputs_gain_only_j3_lines` | `fj3_kits.rs` (base `fj3_base/kits.json`) | rewritten | walk 2b: `bip85.rs:200` (fails at `fj3_kits.rs:427`, the SHA-256 comparison); text: `error.rs:682` (fails at `g_once`) | `not printed` (added) |

What changed in each guard. Each keeps its claim. Stage 1's texts come in
as exact base-line to head-line pairs. Every base line is asserted once in
the base, every head line once in the head (`g_once`). No line is dropped
by a pattern. The shared helpers are `pub(crate)` in `fj1_guard.rs`, each
prefixed `g_`. The head texts are built from the spec's stage-1 texts:

- T8 (§7 `create` *Root mode: day-0 checks*), and the root rehearsal line
  (§7 *Root mode: kits*), each with `--letters`;
- the later-card line (§5e *The later-card line on every card*, §7);
- the successor's root rehearsal line (§5e);
- the procedure pointer and the wipe line (§5c).

The base texts are fold J's, copied from the re-captured bases' outputs.
Per guard:

- fj1: `G_ROOT_RUNS` covers j1, j3 and j4 `create`, one root each:
  - j1 and j4: B,D;
  - j3: B,C,D,E,F,G,H.

  Per root it maps three lines: T8 as a kit note, T8 in the closing
  checklist (`  - `) and the root rehearsal line. It then maps J2's
  later-card line to stage 1's (chained after J2's own map).
- fj2: the same pairs for every guard run's roots, each root's list being
  its `FixtureRoot.letters` sorted. j3b has two roots (B,C,D,G,H and E,F),
  so its later-card line has two `n:` values. J2's later-card line is
  mapped to stage 1's.
- fj3: the base is a SHA-256, so `g_unstage1` puts the head's stage-1 lines
  back to the base's before hashing.
  - `run/rn`: T8, the rehearsal line and the later-card line (stage 1 back
    to J2's).
  - `run/rs`, a later card given `--root-letters B,D`, with @1 (D)
    replaced: the inserted later-card line is asserted right after the
    block table (`P: `) and right before the successor's root rehearsal
    line, then removed. The rehearsal line (`--letters B`, AT28's letters)
    is mapped back to the fold J text (`G_RS_REHEARSAL_BASE`).

  No other golden output changes.

No guard run prints G31 into what its guard compares, so no G31 line is
mapped:

- fj1 and fj2 run first cards only;
- fj3 compares only kits' notes, and G31 is printed outside them.

Measured: the base-diff of all three guards, at head against the
re-captured bases, holds no line beyond the ones mapped above.

Two mutations did not test these rows (measured, not used):

- `bip85.rs:218 for index in base..=last -> base + 1..=last` survives all
  four guards: no fixture letter's first match is at BASE itself.
- `bip85.rs:231 ent[0] >> 4 -> ent[1] >> 4` fails all four, but in fixture
  setup (`create` refuses on the mask checks), not in the guards'
  comparisons.

## (b) STOPs

None. Every stage-1 line the code prints in these runs equals the spec's
text: T8, the root rehearsal line, the later-card line and the successor's
root rehearsal line.

## (c) TRACE row-text changes

All four are in the Rule cell; each Quote is unchanged (its spec text still
holds). Why: each test now also checks stage 1's base (re-captured) or
stage 1's lines, which the old cell did not say.

- `fj1_first_card_bytes_unchanged`, appended: "; W-14 stage 1: the base
  re-captured at `4fc748a6` under walk 2b, spec §11.1 *Vectors and tests
  that change*, and `stage1rebase.py`'s 18 values".
- `fj1_first_card_outputs_gain_only_j1_lines`, appended: "; W-14 stage 1
  (base re-captured under walk 2b, spec §11.1): in each `--root` run, each
  root's T8 (kit note and closing checklist) and root rehearsal line with
  §7's `--letters`, and §5e's later-card line, each an exact base-line to
  head-line pair found once".
- `fj2_root_outputs_gain_only_j2_lines`, appended: "; W-14 stage 1 (base
  re-captured under walk 2b, spec §11.1): the later-card line is §5e's (one
  value per root, each root's mask letters, `--grown none`), and each
  root's T8 (kit note and closing checklist) and root rehearsal line carry
  §7's `--letters`, each an exact base-line to head-line pair found once".
- `fj3_kit_outputs_gain_only_j3_lines`, appended: "; W-14 stage 1 (base
  re-captured under walk 2b, spec §11.1): RN's T8 and root rehearsal line
  carry `--letters B,D` and its later-card line is §5e's; RS's kit notes
  gain §5e's later-card line right after the block table, before its
  successor's root rehearsal line, which is §5e's (`--letters B`); each
  head line found once and put back to the base's before the hash".

`scripts/trace-runs-rows.txt` gains three `not printed` entries, each in
its sorted place, with a four-line comment:

- `fj1_first_card_outputs_gain_only_j1_lines`
- `fj2_root_outputs_gain_only_j2_lines`
- `fj3_kit_outputs_gain_only_j3_lines`

Without them `trace-runs-check.py` exits 1 with three UNLISTED rows. The
lint flags each "by its test": the tests now hold `mr child --check` texts
as expected text. These rows compare whole outputs and run no printed
command. This list is the rows list, not the allowlist. Neither the quote
allowlist nor the runs allowlist held any of my rows, so neither changed.

## (d) Added rows

None. Rule 7 found no uncovered input, order or disagreeing leg in the
guards' scope.

## (e) FOLLOWUPS deferred minors naming my rows or texts

None. `w14-stage1-spec-r1..r4-deferred-minors` name no guard row and no
base.

## (f) Allowlisted "runs nothing printed" rows

None of my rows holds an entry in `scripts/trace-runs-allowlist.txt` or in
FOLLOWUPS `w14s1-runs-changed-allowlisted-rows`.

## (g) Commands and results

Re-capture: the plan's RED step repeats these. Each clone was made with
`git clone --shared --no-checkout
/scratch/code/shibboleth/mnemonic-refugium
/scratch/cache/w14s1-sec-g-clones/<fjN>`, then `git -C <dir> checkout
--detach <commit>`. In each clone, `python3 -I
/scratch/code/shibboleth/mr-w14s1-sec-g/design/w14-tools/stage1probe.py a`
printed `probe a applied`. Then:

- `4fc748a6`: `FJ1_CAPTURE=1
  CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-g-clones/target-fj1 cargo
  nextest run --locked -p mr-cli --run-ignored all -E
  'test(/(^|::)fj1_capture_base$/)'` printed `1 test run: 1 passed, 2791
  skipped`.
- `77f65997`: `FJ2_CAPTURE=1 …target-fj2 … 'test(/(^|::)fj2_capture_base$/)'`
  printed `1 test run: 1 passed, 2874 skipped`.
- `9f1fdba0`: `FJ3_CAPTURE=1 …target-fj3 …
  'test(/(^|::)fj3_capture_kit_base$/)'` printed `1 test run: 1 passed,
  3063 skipped`.

SHA-256 of the captured files, each equal to spec §11.1's:

| file | SHA-256 |
|---|---|
| `fj1_base/runs.json` | `6a276545…4879` |
| `fj1_base/cards.json` | `df7dda22…3ebe` |
| `fj2_base/runs.json` | `b7225955…994a` |
| `fj3_base/kits.json` | `d06519e5…9786` |

Each file was copied unchanged to the same path in the worktree.

From the worktree root:

```
python3 -I design/w14-tools/stage1rebase.py
stage1rebase: 4 bases match; fj1_guard.rs: 18 values walk 2b's
```

Guards on the final branch, with toolchain 1.85.0,
`CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-g-target` and
`MR_REQUIRE_TOOLS=1`:

```
cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(fj1_first_card_bytes_unchanged|fj1_first_card_outputs_gain_only_j1_lines|fj2_root_outputs_gain_only_j2_lines|fj3_kit_outputs_gain_only_j3_lines)$/)'
4 tests run: 4 passed, 3069 skipped
```

Before the guard rewrite, with the bases already re-captured and
rebased, the same command gave `4 tests run: 1 passed, 3 failed`. Only
`fj1_first_card_bytes_unchanged` passed.

Mutations: each was applied, the four rows were run, the file was
restored with `git checkout --`, and `git status` was clean after.

| mutation | result |
|---|---|
| `bip85.rs:200` | `4 tests run: 0 passed, 4 failed` |
| `error.rs:682` | `4 tests run: 1 passed, 3 failed` (the bytes row passes, as expected) |

Lints:

```
python3 scripts/trace-runs-check.py   (exit 0)
… 634 misses: 0 new, 634 allowlisted; 0 stale allowlist entries; 27 rows listed "not printed"; 0 stale rows entries; … 0 not listed; 0 unparsed
python3 scripts/trace-quote-check.py  (exit 0)
… 214 pieces: 0 new, 214 allowlisted); 0 stale allowlist entries; 0 unparsed
```

Format and lint:

- `cargo fmt --check`: clean.
- `cargo clippy --locked -p mr-cli --all-targets -- -D warnings`: exit 0.
- Workspace-wide `cargo clippy --locked --all-targets -- -D warnings`:
  exit 101. Its 37 errors are all in
  `crates/mr-codec/tests/fi2_root.rs`, which still names the removed
  `ROOT_CHAIN_BASE`, `ROOT_WINDOW` and `ChainMiss` at `af5fc21b`. That file
  is outside this section; another section rewrites it.

The bases' diff, the head and base dumps, and the mutation logs are under
`/scratch/cache/w14s1-sec-g-gate/`, and the clones under
`/scratch/cache/w14s1-sec-g-clones/`. The clones hold debug-only edits (a
probe a patch and a dump line) and are not part of the branch.
