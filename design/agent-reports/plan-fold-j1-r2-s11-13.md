r2-s11-13: 0C/2I/5M/1N

# J1 build plan review r2, slice s11-13

Plan `design/PLAN_build_fold-j1.md` at `0cd8c953` (branch `plan/fold-j1`). The slice is lines
8042-9232: step 11 with edits B1-B43, step 12 with edits T1-T13 (the `mr procedure`, Later
cards and Root-mode texts are T12's text), and step 13 with edits M1-M2. Reviewer: Opus,
high.

**Fold accounting.** No finding comes from the r1 fix commit `587108a9`. I-2 comes from
the r1 deferral commit `aea9c1f7` and the r1 STOPs fold `6369afdb` (both Opus high). It
re-grades deferred minor s11-13 M-2. M-2 and M-3 come from text that `587108a9` added
(step 13.2b, Opus high). Everything else is [author] (`e35a06a9`, Opus high).

## What I ran

I used a scratch worktree `/scratch/code/shibboleth/scratch-j1-r2-s11-13` off `0cd8c953`
and a toolkit worktree off `origin/master` `68a4de1e`. I removed both afterwards.

- **Applying the plan.** I applied every block in plan order: L 1, the Header script
  (`total 20`), D 31, R 44, E 8, U 1, the identity script (6 cards), W 31, C 10, A 18,
  S 1, H 9, V 16, K 4, P 15, and the pages generator (`pages exit 0`).
  - `cargo build --locked -p mr-cli --bin mr` exits 0.
  - Step 1.6's TRACE script gives 3054 → 3248.
  - B applies with placeholder hashes (`applied 43 edit(s) of step B`).
  - Step 11's `sed` + `grep -c` prints `1`. The FJ1 row grep prints `194`.
  - The re-pins paragraph script, run on sample input, places its paragraph after the FJ1
    paragraph. `trace-quote-check` then reports 0 new and 0 stale.
  - M applies after B (`applied 2`), and the entry's Status becomes `resolved (…)`.
  - Both identity checks print exactly the Expected lines. The vendor-freshness OK text
    matches `ci/repro/vendor-freshness.sh:130`.
  - The nix bitcoind dir exists.
- **Step 11's filter script.** It prints `10 194`. The §4.3 rows-only test-fn scan finds no
  `fj1_` test other than the 194 rows and `fj1_capture_base`, and no non-row test is added.
  That supports N = N0 + 194 and S = S0 + 1.
- **B letters against §4.3 homes.** A script compared, for every B line, its letter with the
  latest home of the rows it names. All 42 agree. B41 names no row. See I-1 for parts that
  the row rule misses.
- **Step 12, run as printed** (my paths in place of `$P`/`$M`):
  - `plan-edits --step T`: applied 13.
  - The flag loop: no `<` line.
  - `guard-test exit 0`; `mnemonic-build exit 0`.
  - `make audit … MR_BIN=…`: `audit exit 0`, `[lint] OK`, anchor-check OK.
  - `flag-lint-test exit 0`, `12 passed, 0 failed`.
  - `pdf exit 0`.
  - `git status --short` shows exactly the two ` M` files.
- **Manual text against the build.** Every T table cell for `--room`, `--addendum-to`,
  `--supersedes`, `--replace`, `--card`, `--no-other-addenda` and `--kits-updated` equals
  the built binary's `--help` text, across 16 cells and 10 verbs.
  - The 17-line `mr procedure` list matches the binary. So do the three pages, byte for
    byte (1953, 479 and 1537 bytes).
  - The unknown name exits 2 with T12's text.
  - All 28 Later-cards blocks appear in the spec, whitespace-normalized.
- **CI facts.**
  - mr `ci.yml` uses `paths-ignore: design/**` for `pull_request`, which is evaluated on the
    PR's whole diff, so it runs.
  - `gh variable list` on mnemonic-refugium is empty. Master's last CI run shows
    `cargo test (macos) skipped`.
  - `gh` is 2.102.0.

## Important

### I-1 [author; the r1 fold's rule sentence codifies it] (20) and X2R O-4 are marked resolved at GREEN K, but their page parts are built at GREEN P

- **Location.** These lines record the wrong closing step:
  - Edit B19 (`PLAN_build_fold-j1.md:8362-8364`): (20) is written as `resolved <GK>`.
  - Edit B41 (`:8582-8584`): X2R O-4 is written as `resolved <GK>`.
  - §2 table rows (20) ("Built in A, K", closing K) and X2R O-4 (closing K), lines 132
    and 149.
  - §2's rule sentence, lines 100-103.
- **Failure.**
  - (20)'s FOLLOWUPS text covers "AT53's **and the co-signer page's** MR1_CARD gloss; AT53's
    **and the co-signer page's** THEIR_SEEDS gloss (`kits.rs`, `FOLD_J_PAGES`)".
  - X2R O-4 covers "AT53's THEIR_KIT_SEAT_CHECKS, **and the For a co-signer page's copy**".
  - `FOLD_J_PAGES` and the page do not exist until step 10. Step 9 says so itself: "the page
    copy is step P's (`FOLD_J_PAGES`, generated from that spec)" (line 6620). Edit P8 and the
    generator create it.
  - So at the GK commit these two items are not built, yet FOLLOWUPS records them
    `resolved <GK>`. `git checkout <GK>` gives no co-signer page at all.
  - This is the same class as r1 I-1. The r1 fold's rule, "the latest §4.3 home of its rows",
    misses parts an item names but no listed row pins. For (20), `fj1_proc_page_cosigner` is
    not among its rows.
- **Fix (exact).**
  - In B19's and B41's WITH blocks, change `resolved <GK>` (GREEN K of the J1 build, RED
    <RED>) to `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
  - In §2, row (20): set "Built in" to `A, K, P` and "Closing GREEN" to `P`. Row X2R O-4:
    set "Closing GREEN" to `P`.
  - Replace §2's sentence "(the latest §4.3 home of its rows, or the last step named when it
    names none; …)" with "(the later of the latest §4.3 home of its rows and the step that
    builds the last part it names (`FOLD_J_PAGES` and the pages: P), or the last step named
    when it names neither; plan review r1 s11-13 I-1, r2 s11-13 I-1)".
  - `--subst GK` stays used, by B13, B20, B34, B35 and B42.

### I-2 [r1-fold aea9c1f7, r1-stops-fold 6369afdb; re-grades deferred s11-13 M-2] Step 11 closes the J1 build phase but leaves its owned deferred-minor entries open, and their text gives the implementer a judgement to make

- **Location.** Step 11 (lines 8042-8172) has no edit for these FOLLOWUPS entries, all
  owned by the J1 build:
  - `mr-fold-j1-plan-r1-deferred-minors` and `mr-fold-j1-plan-r1-stops-deferred-minors`.
    Their Owning phase reads "the fold J J1 build (its implementer reads them with the plan;
    a line the build makes moot is closed by its GREEN commit), or the next J1 plan round".
  - `mr-fold-j1-spec-r2/r3/r4-deferred-minors`. Their Owning phase reads "fold J J1 build,
    or the next J1 spec round".
- **Failure.**
  - "A line the build makes moot is closed by its GREEN commit" is an undecided point.
    Sonnet would have to judge, line by line across 84+ lines, which ones the build made
    moot, then write closing text in a GREEN commit. No step says how, and §6 makes it
    stop and ask.
  - If it skips them instead, step 11 closes the owning phase with five entries still
    `deferred-minor` and owned by a finished phase. Under the burndown rule
    (`/scratch/code/CLAUDE.md`, "not deferrable past its owning phase") they become overdue
    the moment the close commit lands.
  - r1 deferred this as s11-13 M-2. The r1 fold then added two more such entries with the
    judgement clause, and changed step 11's text without reconciling them.
- **Fix (exact).**
  - Add edits B44-B48 to step 11. Each replaces one entry's `- **Owning phase:** …` line
    with:
    `- **Owning phase:** the J1 build's whole-diff review (the coordinator closes each line the build made moot and moves the rest to the next J1 or J2 spec round); the J1 implementer does not edit this entry.`
  - In the two plan-r1 entries, delete "(its implementer reads them with the plan; a line
    the build makes moot is closed by its GREEN commit)".
  - Change step 11's Expected to `applied 48 edit(s) of step B`.
  - Add "the J1-build-owned deferred-minor entries re-owned to the whole-diff review (B44-B48)"
    to close-msg's second paragraph.

## Minor

- M-1 [author] Step 11's gate block (lines 8085-8119) never re-exports §1's 1.85.0 `PATH`
  and never prints `cargo clippy --version`. Yet `close-msg.txt` records "toolchain 1.85.0,
  clippy 0.1.85". On 13764k a fresh shell's `cargo` is Arch 1.98.1 (measured: `cargo
  1.98.1`, `clippy 0.1.98`), and shell state does not persist between Bash calls. Two
  conditions are needed: the implementer misses §1's general rule, and the 1.98 run still
  passes. Fix: start the block with §1's `export PATH=…` and `cargo clippy --version`,
  Expected `clippy 0.1.85 (4d91de4e48 2025-02-17)`.
- M-2 [r1-fold 587108a9] Step 13.2b runs `gh pr checks <mr PR> --watch --fail-fast` seconds
  after 13.2's M push. If GitHub has not yet registered a check for the new head, gh reports
  "no checks reported" and exits non-zero. That is a false stop, which fails closed. Fix:
  first loop `until gh pr checks "$URL" >/dev/null 2>&1 || [ $? -eq 8 ]; do sleep 10; done`.
- M-3 [r1-fold 587108a9] 2b says it covers the macOS job ("cannot run here"), but `ci.yml`
  `test-macos` runs only when `inputs.runners == 'github' || vars.MAC_RUNNER == 'true'`. The
  repo has no variables, so on the PR the job is skipped, and `gh pr checks` exits 0 with
  it skipped. Fix: in 2b's Expected and the mr PR body, say "macOS: skipped (no
  MAC_RUNNER)". Alternatively, stop and ask.
- M-4 [author] B41's resolved text still says "No row pins the failing case … the build
  adds it". The row now exists (`fj1_kit_at53_sheet_values_confirm_without_fingerprints`,
  §4.3 line 1111). The resolved line should name it.
- M-5 [author] Step 12's "any other: run `--step T --check` first" prints no command. It
  gives no `--root`, and the worktree does not exist yet. The next block's apply is atomic
  and fails closed, so the clause is redundant: delete it, or print
  `python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-j1.md --step T --check --root /scratch/code/shibboleth/mt-mr-fold-j1-manual`
  after `worktree add`.

## Nit

- N-1 [r1-fold 587108a9] The manual PR body's fixed **How** (line 9230) still claims only
  `make lint` and the flag-lint test. Step 12 and `manual-msg.txt` now run `make audit`,
  the guard self-test and `make pdf`.

## Mandatory checks

**Create-input table.**

| Command | Result |
|---|---|
| Step 11 `plan-edits --step B` | 8 substs, each used. |
| Step 11 `sed`/`grep -c` | Prints `1`. |
| `fold-j1-repin-check.py BASE` | Interface matches. |
| Step 11 filter heredoc | Prints `10 194`. |
| `run.sh <nix dir>` | Path exists; its first line `== Bitcoin Core daemon version …` is the run.sh echo. |
| Step 12 `worktree add` | Path is relative to `-C`, so it lands at `/scratch/code/shibboleth/mt-mr-fold-j1-manual`. |
| Step 12 env vars and targets | `DOC_GATE_TEST_TMP`, `make audit` vars, `MERMAID_FILTER`, and the flag-lint test's four `*_BIN` all exist; all run and exit 0. |
| `gh pr create/edit/view/checks` | Flags exist on gh 2.102.0. `pr checks` takes a URL. |
| Step 13 marker pairs | Each occurs exactly twice. |

Failing as printed: none. M-2 is a timing risk.

**Case tables.**

- Closing-letter rule: I-1.
- Missing GREEN commit: an empty field, then `plan-edits` exits 2 on an empty VALUE. That is
  decided: stop.
- Toolkit `origin/master` moved: M-5.
- Nix Core gone: decided (stop and ask).
- Page names: an unknown name exits 2 with its text, no name prints the list. Both are built
  and match.

**Advice lens.**

- The unknown-name remedy "run `mr procedure` for the list" runs: exit 0, the list.
- AT19's advice (`--room 0` on `create`; `upgrade --room` refused without the convention) is
  spec text, and the built help equals it.
- AT1's, AT3's and AT6's remedies, as printed in T12, name runnable verbs and flags. The
  `--kits-updated` conflict with `--for-spend` is consistent with AT3's "member
  --for-spend … needs no `--kits-updated`".
- No printed advice in the slice gives a wrong card, binding or command.

**Run what you print.** The slice holds no TRACE row. The texts it copies (pages, list,
help cells) were run against the build and are equal.

**Deferred minors in touched text** (r1 s11-13, step 11-13 text changed by `587108a9`):

| Item | Re-grade |
|---|---|
| M-2 | Raised to I-2. |
| N-2 | Closed by r1 I-4, agreed. |
| M-1 (= front M-3) | Stays Minor. |
| M-3 | Stays Minor; now also covered by `make audit MR_BIN`. |
| M-4 to M-7 | Stay Minor. |
| N-1, N-3 | Stay Nit. |

**External facts.**

- `importdescriptors` with `"active": false` imports a descriptor that the wallet watches
  and never uses for new addresses, matching the export text.
- Core v31.1 is at the nix path, and run.sh's floor is v26 for `tr()`.
- GitHub `pull_request` path filters use the PR's three-dot diff, so the M commit still
  triggers `ci.yml`.

0 / 2 / 5 / 1
