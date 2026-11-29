r3-s11-13: 0C/0I/0M/0N

# J1 build plan review r3, slice s11-13

This review covers the plan `design/PLAN_build_fold-j1.md` at `c261e5a5` (branch `plan/fold-j1`). The slice is
lines 8232-9422: step 11 (edits B1-B43), step 12 (edits T1-T13, the toolkit manual text) and step 13
(edits M1-M2, the PR bodies). Reviewer: Opus, high. Brief: `coordinator/briefs/plan-fold-j1-r3.md` (hybrid).

**Fold accounting.** None of the r2 folds' findings fall in this slice. The fold diff `d2f92840..c261e5a5` has two
hunks here, both [r2-fold] `a3914662` (Opus high): B19 (line 8553) and B41 (line 8773), each changing
`resolved <GK>` to `resolved <GP>`. The [s2-fold] `9a6b7ff3` and [s2b-fold] `8197f416` have no hunk in the slice.
No C/I/M/N comes from any fold commit.

## (a) Fold review: B19 and B41

- **Correct.** §2's rule (lines 100-104) says an item closes at the later of two steps: the latest §4.3 home of its
  rows, and the step that builds the last part it names (`FOLD_J_PAGES`, so P).
  - B19 is item (20). Its rows `fj1_add_at4_runs` and `fj1_add_at4_chunked_card_runs` are homed at X (§4.3 lines
    1014-1015), and `fj1_kit_at53_runs` at K (line 1084). It names `FOLD_J_PAGES` and the co-signer page's glosses,
    so it closes at P.
  - B41 is X2R O-4. Its row `fj1_kit_at53_sheet_values_confirm_without_fingerprints` is homed at K (line 1113). It
    names "the For a co-signer page's copy", so it also closes at P.
  - Edit P8 and the generator build the page at P (lines 7374-7401).
- **§2 against B, checked by a script.** I parsed §2's 43 rows and B's 42 `resolved <G?>` lines and found
  0 mismatches. The only item missing from B is (17), which closes at the toolkit PR through M1.
  - Every B line that names a page closes at P: (14), (20), (37) and X2R O-4. r5 I-4 names only the spec's section
    title "*Kit notes and pages*", and K is right for it.
- **`--subst` set.** Step 11 passes RED, GW, GS, GH, GV, GX, GK and GP, and each is still used. `<GK>` remains in
  5 lines (B13, B20, B34, B35, B42), and `<GP>` is now in 7.
- **Case table for the changed closing rule.** No cell is undecided.

  | The item names | It closes at |
  |---|---|
  | rows only | the latest home of its rows |
  | rows and a page part | P |
  | a page part only | P |
  | neither | the last step it names |

  The implementer makes no choice here: every B line carries its letter already, and step 11 only substitutes the
  hashes.
- **Advice lens.** The fold changed no advice text in this slice (B19 and B41 are bookkeeping).

## (b) Run what you print, whole slice

I made a scratch worktree off `53113fef`, copied in the branch's `design/` and `scripts/`, and created the new
files. Then I applied the blocks in order: L 1; the step 1.2 Header script (`total 20`); D 31, R 44, E 8, U 1,
W 31, C 10, A 18, S 1, H 9, V 16, K 4 and P 15; and the pages generator (`pages exit 0`).
`cargo build --locked -p mr-cli --bin mr` (toolchain 1.85.0) exits 0. I also made a detached toolkit worktree
at `origin/master`. Both worktrees are now removed.

- **Step 12, run as printed** (my paths in place of `$P` and `$M`; no branch created):
  - `git fetch` and `rev-parse` give `68a4de1e`, the hash the plan expects.
  - `plan-edits --step T`: `applied 13 edit(s) of step T to 2 file(s)`.
  - The flag loop prints no `<` line, then `flags-checked`.
  - `guard-test exit 0`; `mnemonic-build exit 0`.
  - `make audit MR_BIN=…`: `audit exit 0`, `[lint] OK`, and anchor-check OK.
  - `flag-lint-test exit 0` (`12 passed, 0 failed`); `pdf exit 0`.
  - `git status --short` shows exactly the two ` M` files.
- **Manual text against the build:**
  - All 16 T table cells (`--room`, `--addendum-to`, `--supersedes`, `--replace`, `--card`, `--no-other-addenda`,
    `--kits-updated`, across 10 verbs) appear word for word in the built binary's `--help`.
  - `mr procedure` exits 0, and its list equals T12's list.
  - Each of the three pages, printed by `mr procedure <name>` (exit 0), equals its T12 block.
  - `mr procedure nope` exits 2 with exactly T12's unknown-name text.
  - I regenerated the pages from the spec at `d2f92840` and at `c261e5a5`: the output is byte-identical. The
    spec's r2 hunks (the no-path-convention text, the carry-over text, AT84) are outside the pages, and the slice
    quotes none of them.
- **The fold and step 12.** The fold diff changes no clap `#[arg]`, help text or doc comment. Its only `///`
  hunks are `KitCard` fields. So no step 12 input moved.
- **Step 11:**
  - The rows filter script prints `10 194`.
  - The edit blocks add one test that is not a row, `fj1_capture_base`. They delete none: R24 removes only one
    array entry from `m13a_create_removed_flags_rejected`. Together these support `N = N0 + 194` and `S = S0 + 1`.
  - All nine `GREEN <L>: fold J slice J1` subjects and the `RED: fold J slice J1` subject (line 1423) match step
    11's and step 13's `--grep` patterns.
  - The nix bitcoind path exists. The FOLLOWUPS edits that the fold made (the Owning-phase lines, the M-9 notes,
    two new entries) touch no FIND text of B or M. The pregate's apply of B 43 and M 2 confirms this.
- **Step 13:**
  - `gh` is 2.102.0, and every flag used exists: `pr create` (`--draft`, `--base`, `--head`, `--assignee`,
    `--body-file`, `--repo`), `pr checks` (`--watch`, `--fail-fast`), and `pr view` (`--json`, `--jq`).
  - The `sed` range `/^Phase-close gate/,/^regtest/` matches close-msg's first and last gate lines.
  - The "nine GREEN commits W to P" count is right: W, C, A, S, H, V, X, K, P.
  - Not run: the `gh pr create`, `pr edit` and `pr checks` calls and the pushes, which act on GitHub. Their
    inputs and flags were checked as above.

**Create-input table.**

| Command | Result |
|---|---|
| `plan-edits --step B` with 8 `--subst` | Every key is used; the 43 FINDs are unique (pregate). |
| Step 11 `sed` / `grep -c` | `1` (pregate). |
| Step 11 rows filter | `10 194`. |
| `run.sh <nix dir>` | The path exists. |
| Step 12 `worktree add`, env vars, `make audit`, the guard and flag-lint tests, `make pdf` | All ran and exited 0. |
| `gh pr create/edit/view/checks` | All flags exist on gh 2.102.0. |
| `plan-edits --step M` with 4 `--subst` | Applies after B (pregate). |

The slice holds no TRACE row, so no row pins a printed command here.

**Earlier findings the fold touched, all already deferred.** I re-graded them but do not re-report them:

- r2 M-4: B41 still says "No row pins the failing case … the build adds it", although §2 now names the row. The
  r2 fold edited B41 but left this text. It stays Minor: it is bookkeeping prose and gives no wrong result.
- r1 M-4: T12's AT4 and AT5 blocks stop at `--seeds `. This is unchanged and stays Minor.
- r2 M-5 and r2 N-1: unchanged.

## Design note (ungraded)

The manual's "Later cards" section does not carry the later-card refusal texts that the r2 fold reworded:
`no_path_convention`, `carry_over_flag` and AT84. It did not carry their older wording either. Whether
Build impact (17) should cover them is a scope question for (17), not a lockstep defect.

0 / 0 / 0 / 0
