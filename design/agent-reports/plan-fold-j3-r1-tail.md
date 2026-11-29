r1-tail: 0C/1I/6M/1N

## Progress
Complete. Checked:
- Own replay of steps 1-12 at `ad0b5ec8` (`/scratch/code/shibboleth/scratch-j3-r1-tail`, gates stripped except build; step 0 run in full first): every plan-edits count as the plan states (D 14, R 90, E 19, M 42, L 2, V 11, O 2, G 3, P 17, B 19, T 19); step 10 `fold-j exit 0` and both hashes `b39cc9e3…a902`, `05dd9865…c941`; step 11's ten hashes, `grep -c` 1, the fifteen re-pin files, the identity, vendor and quote-check lines, `14 186`; step 12 `flags-checked`, `pages: 26 checked, 0 differ`, guard, `audit exit 0`, flag-lint `12 passed, 0 failed`, `pdf exit 0`, the two ` M` files.
- The slice's rows on the built tree: `-E 'test(/fj3_proc|fj3_at66|fj1_proc|fj2_proc|fi_help|fh_1_help/)'`: `34 tests run: 34 passed`.
- Create-input table: `mr lost-or-stolen --help` on the build equals T11's Synopsis (`mr lost-or-stolen [OPTIONS] --height <H> --time <T> [mr1 strings and ITEMs]...`) and Flags table row for row (value names `<mr1>`, `<NETWORK>`, `<ITEM>`, `<L,…>`, `<mr1>`, `<seats>...`, `<H>`, `<T>`; order positional, card, network, destroyed, root-letters, sibling, held, height, time). Every `mr procedure <name>` in `mr --help` (all 27 pages) names a listed page (11 distinct, all ok). The pages' full commands (first steps, root stolen, kept as lost, heir export and member, `ms encode --phrase -`) are each run by a row with a concrete fixture (§8.10).
- T10's four lines equal `handout::destination_rule()`'s first four after step K, byte for byte; the other two unchanged, as T10 says.
- Manual step 1-7 order and texts vs spec §5f (`SPEC:23209-23310`): same order; ITEM table equals the spec's.
- B1-B19's `<G*>` vs the latest §4.3 home of each line's rows (19/19); the refugium CI jobs vs step 11's gate (no cargo features, so `--all-features` adds nothing; macOS uncovered, as §7 says); refugium diff touches no `.github/`, `ci/`, `Cargo.*` or `vendor/` (step 13's PR body is right).
- Rows that only pin text: `fj3_proc_page_seed_stolen`, `fj3_proc_page_copy`, `fj3_proc_page_journal_first` (their pages print no complete command; their `mr procedure` pointers resolve, above), `fj3_proc_list_and_help`, `fj3_proc_replacing_a_seat_clause`.
- Deferred minors in the slice: step 10's list (r1 M-8, M-9, r3 M-3, M-6, A1, A3) and step 12's (J2 s4 M1, M2, N2, N3): none re-grades to C or I.

## Findings

### I-1 [author] Step 13's status file: wrong path, no command, no commit or push (Haiku must decide)
- **Where:** `design/PLAN_build_fold-j3.md:14123-14127` (step 13's last paragraph).
- **What:** "set the status file `status/mr-fold-j3-build.md` of the coordinator worktree to "ready for review" ... (its format: `status/README.md` there), and stop." The coordinator worktree `/scratch/code/shibboleth/refugium-coordinator` has no `status/`; the file lives at `/scratch/code/shibboleth/refugium-coordinator/coordinator/status/` (README, `mr-fold-j2-build.md` there; branch `coordinator`). The plan gives no command, no field values beyond the State, and does not say to commit and push it to `coordinator`. J2's plan scripted it whole (`PLAN_build_fold-j2.md:9238`: `cd .../refugium-coordinator/coordinator && git pull -q && ... printf ... > $F && grep -q '^State: ready for review$' $F && git add $F && git commit ... && git push origin coordinator && echo status-pushed`).
- **Failure:** a Haiku implementer writes `/scratch/code/shibboleth/refugium-coordinator/status/mr-fold-j3-build.md` (a new untracked dir), or picks the fields, the commit and the push itself; the coordinator, which reads only `coordinator/status/`, never sees "ready for review". The same path is in §6 (`:14152-14154`), the stop-and-ask channel (front's slice; same defect).
- **Fix text:** replace `:14123-14127` with J2's block, J3's names: "Then set the status file and stop:" followed by
  ```sh
  cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-fold-j3-build && F=status/mr-fold-j3-build.md && printf '%s\n' "# mr-fold-j3-build" "Repo / branch / head: mnemonic-refugium / build/fold-j3 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/pr.txt) (draft); toolkit manual: $(grep -oE 'https://[^ ]+/pull/[0-9]+' $W/target/gate/manual-pr.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-fold-j3-build ready for review" -- $F && git push origin coordinator && echo status-pushed
  ```
  "Expected: `status-pushed`." and in §6 write the path as `/scratch/code/shibboleth/refugium-coordinator/coordinator/status/mr-fold-j3-build.md`.

### Minors and Nits (one line each)
- M-1 [author] `:14096-14147` (Z1, Z2): FOLLOWUPS (11) and the Q7 manual line set `resolved` at the toolkit PR's *draft*, while step 12 (`:12298`) says "(11), closed by the toolkit PR's merge" and precedent (`mr-batch-1` (3), `:2303`) keeps the line open until it merges; J2's r1-tail M2 again. Fails nothing.
- M-2 [author] `:12402`, `:12508`: "run the `--step T --check` line below first, from the new worktree" names a line that does not exist (the block runs `--step T --root .` without `--check`, right after `worktree add`); fails closed (plan-edits exits 1 on a moved FIND). J2's r1-tail M3 again.
- M-3 [author] `:14107-14116`: `target/gate/z-msg.txt` is described after the block that commits with it; a literal run commits nothing (`git commit -F` of a missing file fails; fails closed). Say "write `target/gate/z-msg.txt` (below) first".
- M-4 [author] `:12395-12470`: step 12 runs `make audit`, the guard and flag-lint tests and `make pdf`, but T19 touches `docs/manual/tests/`, which `ci/doc-gate-paths.py --rev origin/master docs/manual-gui` lists (`docs/manual/tests/`), so the toolkit PR's `manual-gui` CI gate (make lint, verify-examples, pdf) also runs and no step runs or checks it; step 13 sets "ready for review" without checking either PR's CI (RULES "Build gate = full CI"). Likely green (that book pins its own CLIs).
- M-5 [author] `:23926-23957` (`fj3_at66_completed_by_refusals`): "AT66's partial command ... AT33 and AT34 completing it" runs through `los`, which adds `--network testnet` and the tip (`:14628-14634`); a literal run of AT66 (also AT57's entries and the journal's page 1, which give no tip either) first meets clap's "the following required arguments were not provided: --height <H> --time <T>" (measured on the build, exit 2), which names no source for H and T (only `--help` does). Fails closed; the row should say it starts from the tip.
- M-6 [pre-existing spec text, frozen] `SPEC:24073-24074`, heir page: "(`member` refuses a plate of another card)" holds only for a plate at one of this card's seat paths (RV's @0 plate, exit 1); a plate of another card of the chain at a path no seat has is set aside with a warning and the run goes on (E800, measured). Fails safe; for the wording review.
- N-1 [author] `:11979-11992`: the "FJ3 re-pinned test files" paragraph lists `crates/mr-cli/tests/all.rs` (a module list, not a re-pinned test), by `git diff --stat`; J2's r1-tail N4 again (`--name-only`, drop `all.rs`).

## Out of slice
None Critical.

Design note (ungraded): step 13 adds the Z commit to the refugium PR after opening it as a draft; it is draft, so the PR rule holds, but the close commit's gate then no longer sits on the PR head.
