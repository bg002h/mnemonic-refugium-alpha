r1-tail: 0C/1I/6M/4N

# J2 build plan review r1, slice `tail` (Steps 8-10, plan 7729-9054)

Reviewer: Opus, high. Plan head 787b3b60, base d7447993, toolkit fc420d11.

## Progress
- Done: slice read in full (7729-9054). Scratch build `scratch-j2-r1-tail` (Q, D, R, E, C to P applied from d7447993, fold_j_pages.in by the script, sha256 of P-pages `ba73c002…0a48` as the plan says), `mr` built; scratch toolkit worktree at `fc420d11` with T applied (17 OK, `363 insertions(+), 15 deletions(-)`).
- Run what you print (step 9, as printed, on that `mr`): flag loop prints no `<` and `flags-checked` (mutation: renaming `--root-first-card` in the chapter prints `< --root-first-card`, so the loop can fail); `guard-test exit 0`; `mnemonic-build exit 0`; `audit exit 0`; `flag-lint-test exit 0` (`12 passed, 0 failed`); `pdf exit 0`; `git status --short` only ` M …45-mr.md`. Step 8 regtest (`run.sh` with the nix Core 31.1 path, which exists): exit 0, `31 tests run: 31 passed, 0 skipped` (m14 only; J2 touches no m14 input). Step 8 rows filter on the plan: `9 71`. Step 8 re-pins pipeline on the scratch tree: 13 files, `all.rs` among them; no `.snap` changes.
- T11's three pages and T10's list equal `mr procedure <name>` / `mr procedure` byte for byte; T14's T25 text equals `mr create --network signet --root - --root -` (exit 2); T3's "on main" matches the printed network name; MAN line table re-resolved at `fc420d11`: all seven right.
- B1-B36 closing letters vs the row table's homes (max home over each line's rows; (4) by §3.3's r1 M2 mapping, rows homed A): all right. FOLLOWUPS `mr-fold-j2-build`: 37 lines, 35 closed by B, (18) and (18) r1 by M1/M2, status by B34/M3: complete. Step 8/10 greps and markers: `<FJ2-RED>`/`<FJ2-GREEN>` on one TRACE line; each PR-body marker occurs twice; commit subjects match the `--grep` patterns of steps 1-7.
- Step 10 commands read against gh 2.102.0 and the coordinator `status/README.md` format.
- Left: nothing.

## Create-input table (commands the slice prints)
| Command (step) | Inputs vs the real tool | Result |
|---|---|---|
| `git log --grep` / `rev-parse` hash reads (8, 10.1-10.3) | subjects of steps 1-7 (`RED: fold J slice J2`, `GREEN <L>: fold J slice J2, …`, close subject) | match |
| `plan-edits.py --step B/T/M --subst …` (8, 9, 10.2) | flags `--step --root --subst --check` exist | T applied (17); B/M machine-checked |
| nextest / doc / fmt / clippy / rustdoc / vendor / trace / identity (8) | as the repo CLAUDE.md gate | machine-checked |
| rows filter (8) | python on the row table | `9 71` |
| `scripts/regtest-spend/run.sh <nix Core 31.1>` (8) | path exists, v31.1.0 | exit 0, 31/31 |
| flag loop, guard test, `cargo build --bin mnemonic`, `make audit`, `doc-flag-lint.test.sh`, `make pdf` (9) | env names as the scripts read them | all exit 0 (run) |
| `gh pr create --repo --draft --base --head --assignee --title --body-file`; `gh pr edit <url> --repo --body-file`; `gh pr checks <url> --watch --fail-fast`; `gh pr view <url> --repo --json isDraft,headRefOid --jq` (10) | all flags exist in gh 2.102.0 | see M4 |
| status file printf, `git commit -- $F`, `git push origin coordinator` (10.4) | `coordinator` branch of the coordinator worktree; README's seven-line header | match |
| `--step T --check` (9, toolkit moved) | no `--root`, no worktree yet | M3 |

## Case table (the slice's rules)
| Rule | Case | Decided |
|---|---|---|
| B: each line closes at its rows' latest home | 35 lines | all right (letter = max home; (4) per §3.3 r1 M2) |
| step 8: a GREEN hash missing | empty field | "stop and ask" (plan:7740-7741) |
| step 8: regtest Core gone | nix path missing | "do not claim … stop and ask" (plan:7821-7824) |
| step 9: toolkit master moved | not `fc420d11` | `--check` first, FAIL → stop (M3: root undecided) |
| step 9: F's `value_name` differs | it does (`L,…`) | conditional left to the implementer (M1) |
| step 10: CI red / pending | any non-0 | "stop and ask; the PRs stay draft" (M4: false red possible) |
| manual lockstep: every printed text J2 or Q changes | fold I's heir plate check | **undecided: no T edit (I1)** |

Advice lens: T2, T5, T8, T9 and T17's leads followed literally (`--root-first-card` on a first card; `--root-letters` on every later card; a new root only on a successor replacing every root-made seat): each agrees with the built help and the spec's §5e; only the heir plate check copy (I1) leads a reader to a failing command.

## Findings

- **M1** [author] plan:8327-8331 (T1, *Dependencies of other sections*): step F's `--root-letters` has `value_name = "L,…"` (create.rs:129 after F; `mr create --help` prints `--root-letters <L,…>`), so T1's `<letters>` is wrong and the plan's own conditional ("if step F gives … another value_name, T1's cell takes F's") is already true but left as a hand edit the run (apply, check, commit) never performs. Fails nothing (the lints read flag names). Fix: T1's cell `` `--root-letters <L,…>` `` and drop the conditional.

### I1 [fold-open] Step 9 leaves fold I's heir plate check in the manual in its old, failing form
- **Where:** plan:8228-8247 (Step 9 *Items*), the T edits (T1-T17); toolkit `docs/manual/src/40-cli-reference/45-mr.md` at `fc420d11`, "Root-mode texts", **The heir plate check** (after T applied: lines 6039-6041; at `fc420d11`: grep `<NAME>_BAG_MK1_PLATES"`).
- **What:** J2-PLAN-OPEN Q2 = B changes fold I's line too (spec §7 `create` *Root mode: day-0 checks*, SPEC:26876-26881 after step Q; `error::heir_plate_check` after the build prints `--keys "<NAME>_BAG_MK1_PLATE_1" "<NAME>_BAG_MK1_PLATE_2"` and the gloss on every card, first cards included). No T edit touches the manual's copy, so after step 9 the chapter still shows `--keys "<NAME>_BAG_MK1_PLATES"` and its placeholder gloss "(that bag's mk1 plates)". Measured on a P-built `mr` with T applied in a scratch toolkit worktree: `make audit` exits 0 (no lint compares this block), so nothing catches it. A holder copying the manual's line with a bag of several plates meets exactly the refusal Q2 fixed (`--keys` value 1: … belongs to 3 plates, exit 1): a printed command that fails as printed, and a lockstep miss (repo rule: any printed-text change updates the chapter). The manual message, the manual PR body and FOLLOWUPS (18) also omit it.
- **Fix text:** add **Edit T18** (replace) on `45-mr.md`, old:
  ```
  **The heir plate check** (the closing checklist, one per heir; the placeholders are \<NAME\>\_PLATE (the heir's plate string) and \<NAME\>\_BAG\_MK1\_PLATES (that bag's mk1 plates)):

  > before sealing \<name\>'s bag: `mr verify MR1_CARD --network <net> --set-id <set id> --seeds "<NAME>_PLATE" --keys "<NAME>_BAG_MK1_PLATES"`
  ```
  new:
  ```
  **The heir plate check** (the closing checklist, one per heir; the placeholders are \<NAME\>\_PLATE (the heir's plate string) and \<NAME\>\_BAG\_MK1\_PLATE\_1, \<NAME\>\_BAG\_MK1\_PLATE\_2 and so on (that bag's mk1 plates, one quoted value each)):

  > before sealing \<name\>'s bag: `mr verify MR1_CARD --network <net> --set-id <set id> --seeds "<NAME>_PLATE" --keys "<NAME>_BAG_MK1_PLATE_1" "<NAME>_BAG_MK1_PLATE_2"`, \<NAME\>\_BAG\_MK1\_PLATE\_1, \<NAME\>\_BAG\_MK1\_PLATE\_2 and so on that bag's mk1 plates, one quoted value each
  ```
  then "applied 18 edit(s) of step T" in step 9's expected line and the author's machine-check line; add "fold I's heir plate check (J2 plan Q2)" to step 9's *Items*, `manual-msg.txt` and the manual PR body's **After**. Re-run `make audit` (cspell may want the new placeholder words; they are inside a code span).
- **M2** [author] plan:8946-8976 (step 10.2) and M1-M3: FOLLOWUPS (18) and (18) r1 are set `resolved <TKSHA>` when the toolkit PR is opened as a draft, while step 9's *Items* say "closed by the toolkit PR's merge" and the repo precedent (`mr-batch-1` toolkit line, FOLLOWUPS:2303) keeps `owed-to-build` until merge; a toolkit review fold makes TKSHA stale. Fix: M1/M2 read "`built <TKSHA>` (bg002h/mnemonic-toolkit PR <TKPR>; `resolved` when it merges)", or say the coordinator re-pins at merge.
- **M3** [author] plan:8270 (step 9): "any other: run `--step T --check` first" names no `--root`, and the toolkit worktree it needs is only added by the next block (the local checkout is stale, 905cb905). Fails closed (the apply itself reports a missing old text). Fix: "run `git -C … worktree add …` (below), then `python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-j2.md --step T --check --root /scratch/code/shibboleth/mt-mr-fold-j2-manual`; a FAIL: stop and ask".
- **M4** [author] plan:9010-9014 (step 2b): `gh pr checks <url> --watch --fail-fast` runs seconds after step 10.2's push of the M commit; before any check is registered on the new head gh can exit non-zero ("no checks reported"), a spurious stop-and-ask. Fails closed. Fix: before each, `until [ "$(gh pr view <url> --json statusCheckRollup --jq '.statusCheckRollup|length')" -gt 0 ]; do sleep 10; done;`.
- **M5** [author] T edits: the chapter's `mr child` paragraph (MAN:5002 after T, "``letter <L> is on no seat of this card`` (T17)") is not given AT27's successor/addendum form; only "Root-mode texts" gets it (T12). Doc incomplete, no printed command fails. Fix: append "(on a successor or an addendum, ``letter <L>: replaced on this card``, AT27)" after "(T17)".
- **M6** [pre-existing] FOLLOWUPS closure: 14 open `deferred-minor` entries owned by "the next J1 or J2 build phase" (`mr-fold-j1-r1-literal-chain-text-test`, `mr-fold-j1-r1-create-keys-usage-unused-seats`, `mr-fold-j1-r2-m1`…`m4`, `m6`, `n1`, `n2`, `i1`, `mr-fold-j1-r3-m2`, `m3`, `n1`, `n2`) are neither built nor re-owned by the plan (§3.3 lists only J2 entries; step 8 closes only `mr-fold-j2-build`), so after the J2 build they are overdue with no owner. Fix: a §3.3 table "Lines owned by the next J1 or J2 build phase", each re-owned (e.g. → the J3 build) or decided.
- **N1** [author] plan:8959-8960: "as in 13.1" should be "as in 10.1".
- **N2** [author] plan:8970-8975: the M commit's `-m` one-liner has no attribution; the note "(Add … with a second `-m`.)" asks Sonnet to edit the printed command. Put the second `-m` in the command.
- **N3** [author] plan:9052 (manual PR body): "`make lint MR_BIN=…` passes" while step 9 runs `make audit` (a superset). Say `make audit`.
- **N4** [author] plan:7751-7752: the re-pins list takes `crates/mr-cli/tests/all.rs` (only `#[path]` lines added) as a re-pinned test file; `git diff --stat` also truncates long paths (use `--name-only`). Fix: `git diff --name-only "$RED"^ HEAD -- … | grep -vE 'fj2_|/all\.rs$' | grep -E '\.rs$'`.

## Out of slice
None.

## Design concern (ungraded)
The chapter's text blocks are copies no lint compares with `mr`'s output (FOLLOWUPS `mr-fold-j1-r1-manual-lint-later-card-blocks`); I1 is that gap biting. A script that diffs each fenced/quoted text in "Root-mode texts" and the fold J sections against the codec's strings would catch the next one.
