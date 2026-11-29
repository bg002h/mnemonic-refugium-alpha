r1-s11-13: 0C/5I/7M/3N

# J1 build plan review r1, slice s11-13

Plan `design/PLAN_build_fold-j1.md` at `9b9763c3` (branch `plan/fold-j1`). Slice: lines
7576-8709 (step 11, step 12 with edits T1-T13, step 13 with edits M1-M2) and edits B1-B43.
Reviewer: Opus, high. All findings come from the author commits (`a3897a77`, `e35a06a9`). None
comes from fold `eba86fb9` or fold `ef86f8ab`. This is r1, so there is no previous fix commit.

## What I ran (scratch worktree `/scratch/code/shibboleth/scratch-j1-r1-s11-13` off `9b9763c3`, removed after)

- I applied every edit block in order: L 1, the Header script `total 20`, D 31, R 43, E 8,
  U 1, the identity script (6 cards), W 31, C 10, A 18 (after its `touch`), S 1, H 9, V 16,
  K 4, P 15 (after its `touch`). Then I ran step 1.6's TRACE script (3054 → 3247), then B
  (43, test hashes). Then step 11's `sed`, its `grep -c` (`1`), the re-pins paragraph script
  with a sample `repin-final.txt`, and `trace-quote-check` (0 new, 0 stale).
- Step 11's row-count grep prints `193`. The §4.3 row set equals TRACE's FJ1 row set
  (193 = 193). `fold-j1-identity.py --check` and `fold-i-identity.py --check` both match.
  `test_trace_quote_check.py` prints OK. vendor-freshness passes. The nix bitcoind prints
  `Bitcoin Core daemon version v31.1.0`.
- `cargo build -p mr-cli --bin mr` with every block applied exits 0 (prose bodies are
  `todo!()`).
  - `mr procedure` prints the 17-line list. It matches T12. `mr procedure for-a-co-signer`,
    `for-an-heir` and `the-journal` match T12's three blocks byte for byte. An unknown name
    exits 2 with the T12 text.
  - Step 12's flag loop on the T-applied chapter prints no `<` line.
  - Every T table cell I checked equals the built binary's `--help` text: create's 6 flags,
    upgrade's `--room`, and `--card`/`--kits-updated` on verify, decode, member, address,
    current, child and export.
- Toolkit: T1-T13 apply (`--check`) to `68a4de1e`, which is still `origin/master`.
- CI's `cargo doc` job is `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace
  --no-deps --document-private-items`. I ran it on toolchain 1.85.0 with every block
  applied: exit 101, 98 errors (see I-3).
- Each B line's GREEN letter compared with the §4.3 homes of the rows it names, and with
  §2's Closing GREEN column (see I-1).

## Important

### I-1 [author] Twelve B lines record a closing GREEN commit at which their own rows still fail, and B34/B36 also contradict §2

- **Location.** `design/PLAN_build_fold-j1.md`: edits B2, B5, B8, B10, B11, B18, B20, B22,
  B29, B30, B34, B36, B38 (lines 7700-8062), §2's table (lines 103-148), and step 11's
  `--subst` list (line 7582).
- **Failure.** Each B line writes `resolved <G?>` "(GREEN ? of the J1 build)" for a
  Build impact item, and names that item's rows. The plan's rule (§4.2) is that a row first
  passes after its home step. For these lines the named rows are homed later than the
  closing commit, so at that commit they fail. The resulting FOLLOWUPS record is false: a
  future `git checkout <hash>` plus the line's rows does not reproduce "resolved".
  Measured from §4.3:
  - (2) closes at C, but 8 `fj1_chain_*` rows are homed at V and
    `fj1_chain_contiguity_warned_in_recovery_verbs` at X.
  - (5) closes at V, but `fj1_gate_missing_refused` and `fj1_gate_wrong_value_refused` are X.
  - (8) closes at V, but `fj1_export_watch_runs_without_gate` is X.
  - (10) closes at A, but 13 rows are X and 4 are S, among them `fj1_add_at4_runs` and
    `fj1_later_card_pubkeys`.
  - (11) closes at S, but `fj1_succ_kit_sheet_new_kit_retired_seat` is X.
  - (19) closes at H, but its four rows are X.
  - (21) closes at X, but `fj1_kit_at53_runs` is K.
  - (23) and (31) close at S, but `fj1_later_card_pubkeys` is X.
  - (30) closes at A, but `fj1_add_at5_text` is S and four rows are X.
  - (35) closes at X, but `fj1_kit_addendum_check_line_names_parent` is K, and §2 also says K.
  - (37) closes at X, but `fj1_kit_at53_record_where_sheet_gives_no_value` is K and
    `fj1_proc_page_cosigner` is P, and §2 says P. The co-signer page does not exist until
    GREEN P.
  - r4 I-2 closes at S, but `fj1_decode_kind_from_rounds` is V.
  - (36): B35 says K, which is right by its rows, but §2 says X.
- **Fix (exact).**
  - Set each B line's letter to the latest home of the rows it names:
    (2) X, (5) X, (8) X, (10) X, (11) X, (19) X, (21) K, (23) X, (30) X, (31) X, (35) K,
    (37) P, r4 I-2 V. Change both `<G?>` and the "GREEN ? of the J1 build" word.
  - Write the same letters into §2's Closing GREEN column, plus (36) K.
  - Replace §2's sentence "Each FOLLOWUPS line is closed by the GREEN commit of the last step
    named" with: "Each FOLLOWUPS line is closed by the GREEN commit after which every row it
    names passes (the latest §4.3 home of its rows, or the last step named when it names
    none)".
  - With these letters no B block uses `<GC>` or `<GA>`. `plan-edits.py` exits 2 on an
    unused `--subst` key, so delete `--subst GC=$G_C --subst GA=$G_A` from line 7582.

### I-2 [author] Step 11's expected re-pins output is wrong, so every build stops here

- **Location.** Line 7611: "Expected: `repin exit 0` and the paragraph, its first item
  `repin-check: OK`."
- **Failure.** `fold-j1-repin-check.py` first prints one line per changed golden file
  (P.6 says each create snapshot gains AT1, AT53, AT54 and the slot line). It then prints the
  `review (not checked here): …` lines. `repin-check: OK` is its last line, and the
  `repins.txt` lines are appended after it.
  - I ran the paragraph script with sample output. It gave
    `…: crates/mr-cli/tests/snapshots/x.snap: AT1/AT2 +1, AT53 +1; review (not checked here): …; repin-check: OK; m12_fold_usage_error_closed_list: ….`
  - So the first item is never `repin-check: OK`. §6 item 1 then forces a stop-and-ask on
    every correct build.
- **Fix (exact).** Replace the sentence with: "Expected: `repin exit 0` and the paragraph:
  first one item per changed golden file and per `review (not checked here)` file, then
  `repin-check: OK`, then the lines of `target/gate/repins.txt`, if any."

### I-3 [author] The phase-close gate leaves out CI jobs, and CI's `cargo doc` job fails on the plan's own blocks

- **Location.**
  - Step 11's gate (lines 7617-7651).
  - Step 12's lint lines (8135-8138).
  - Step 13, which creates the draft PRs and hands off "ready for review" without waiting
    for CI.
- **Failure.** RULES "Build gate = full CI" requires every CI job of every repo the PR
  touches to pass, locally or as green CI on the head, before the build is offered.
  - **mr `ci.yml` job `doc`.** It runs `RUSTDOCFLAGS="-D warnings" cargo doc --locked
    --workspace --no-deps --document-private-items`. Step 11 never runs it.
    - On toolchain 1.85.0 with every block applied it exits 101 with 98 errors: 93 in
      `crates/mr-codec/src/chain_text.rs` (D116, R41-R44) and 5 in `chain.rs` (D115/C-edits).
    - All of them are `unclosed HTML tag` errors from doc comments that write `<pred digest>`,
      `<i>`, `<r>`, `<P>`, `<len>` and similar without escaping. Example: `chain.rs:19`
      reads `/// "card <pred digest>" or "set <parent set id>".`
    - So the build's CI is red, and the gate cannot see it.
  - **mr's macOS job.** It cannot run locally, and no step waits for it.
  - **The toolkit's `manual.yml`.** It runs `make audit` (lint + verify-examples +
    anchor-check), `ci/doc-gate-guard.test.sh` and `make pdf`. Step 12 runs only
    `make lint` and `ci/doc-flag-lint.test.sh`.
- **Fix (exact).**
  1. Add to step 11's gate, after the clippy line:
     `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items > target/gate/rustdoc.log 2>&1; echo "rustdoc exit $?"`.
     Add the row "rustdoc | exit 0" to its table and `rustdoc -D warnings: clean` to
     close-msg.txt. Add the same line to steps 2-10's run blocks.
  2. In every doc comment of the D, C, A, H and R blocks that write `chain.rs` and
     `chain_text.rs`, escape each placeholder as the repo already does in `history.rs`
     (`\<i\>`), or put it in backticks. Then re-run the doc command and get exit 0.
  3. In step 12, replace `make lint …` with `make audit MR_BIN=$P/target/debug/mr MNEMONIC_BIN=$(command -v mnemonic) MK_BIN=… MS_BIN=… MD_BIN=…`.
     Add `bash ci/doc-gate-guard.test.sh` and `make -C docs/manual pdf MERMAID_FILTER=skip`,
     each with its expected `exit 0`.
  4. Insert between 13.2 and 13.3:
     `gh pr checks "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --watch --fail-fast; echo "mr-ci exit $?"`
     and the same command for the toolkit PR. Expected for each: `exit 0`. Any other result:
     stop and ask.

### I-4 [author] The phase-close gate runs the J1 rows by prefix, not by exact name, so a misnamed test passes

- **Location.** Line 7628 (`cargo nextest run --locked -E 'test(/(^|::)fj1_/)'`) and the table
  row "the J1 rows" at line 7645. Also §4.2 (line 890): `$OWN` and `$UPTO` are defined but
  no step uses them.
- **Failure.**
  - The repo's process gate (CLAUDE.md "Phase close") runs the phase's TRACE rows by exact
    name, `-E 'test(/(^|::)<row>$/)'`, and quotes the matched count against TRACE.
  - The prefix filter matches any `fj1_` test. Suppose the implementer writes a row as
    `fj1_add_at4_run` instead of `fj1_add_at4_runs`, or writes one extra helper test and
    drops one row. The count is still 193, so the gate passes while a TRACE row has no test.
  - Step 10's run check reads only FAIL lines, so a missing row is invisible there as well.
  - The close commit then records "J1 rows by name", which is a false claim.
- **Fix (exact).** Replace line 7628 with:
  `F=$(S=P; python3 - "$S" <<'PY' … PY | sed -n 3p)` (§4.2's script, verbatim, its third
  line being the cumulative filter), then
  `cargo nextest run --locked -E "$F" > target/gate/rows.log 2>&1; echo "rows exit $?"`.
  Set the expected row to: exit 0, `193 tests run: 193 passed` (then nextest's skipped count
  of the filtered-out tests).

### I-5 [author] The commit blocks of steps 11 and 12 read message files the plan describes only afterwards, and step 12 commits and pushes before its checks can be read

- **Location.** Lines 7653-7680 (step 11) and lines 8127-8167 (step 12).
- **Failure (step 11).** The commit block runs `git commit -F target/gate/close-msg.txt`.
  The file's content is given only after the block, and nothing says to write it first. Run
  as printed, the commit fails ("could not read log file") and the following
  `git push -u origin build/fold-j1` pushes the branch without the close commit. That is a
  printed command that fails as printed.
- **Failure (step 12).** It is worse: one block applies T, runs the flag check, `make lint`
  and the flag-lint test, then runs `git add`, `git commit -F $P/target/gate/manual-msg.txt`
  and `git push`.
  - The Expected lines (the hash, `lint exit 0`, no `<` lines) can be read only after the
    commit and push have already happened.
  - A failing lint is still committed and pushed, under a message that says
    "make lint MR_BIN=<the build's mr>: OK; ci/doc-flag-lint.test.sh: OK". That is a gate
    record claiming a pass that did not happen.
  - If `manual-msg.txt` has not been written yet, the commit fails and the push publishes a
    branch equal to `origin/master`.
- **Fix (exact).**
  - Step 11: before the commit block, insert "Write `target/gate/close-msg.txt` (the text
    below, its placeholders filled from the logs, your attribution lines last) with your
    file-editing tool, then run:".
  - Step 12: split the block in two.
    - Block 1 ends at `tail -2 $P/target/gate/manual-flaglint.log`.
    - Then: "Check every Expected line below; any other result: stop and ask. Write
      `$P/target/gate/manual-msg.txt` (the text below, your attribution lines last) with
      your file-editing tool."
    - Block 2: `cd /scratch/code/shibboleth/mt-mr-fold-j1-manual && git add docs/manual/src/40-cli-reference/45-mr.md docs/manual/tests/cli-subcommands.list && git status --short && git commit -F /scratch/code/shibboleth/mr-fold-j1-build/target/gate/manual-msg.txt && git push -u origin build/mr-fold-j1-manual`.
  - Move "the hash `68a4de1e` (any other: run `--step T --check` first; a FAIL: stop and
    ask)" into its own first block, before `worktree add`.

## Minor

- M-1 [author] §3.3 grades r6 M-1, r1 M-5, r1 M-6 and r2 M-1 as **closed**, but no edit
  (B, M, or a FOLLOWUPS edit in this PR) records them closed in their FOLLOWUPS entries.
  Step 11 is the bookkeeping step. Fails closed: bookkeeping only.
- M-2 [author] The `mr-fold-j1-spec-r2/r3/r4-deferred-minors` entries are owned by "fold J
  J1 build, or the next J1 spec round". Step 11 closes the J1 build phase without
  re-parking them (CLAUDE.md "Follow-up burndown … reconcile").
- M-3 [author] Step 12's flag loop passes vacuously if `$P/target/debug/mr` is missing or
  lacks a verb: empty help means no `<` line, and `flags-checked` still prints. `make lint`'s
  `MR_BIN` check covers this case, hence Minor. Prefix the loop with
  `test -x $P/target/debug/mr &&`.
- M-4 [author] T12 "Later cards" says "The texts below are printed word for word", but the
  AT4 and AT5 blocks stop mid-command at `--seeds ` (lines 8571 and 8575).
- M-5 [author] T11 deletes the manual's existing `export --card` prose: a card that cannot
  be read is named by its place ("card 2: …"), and a value may be typed in groups. Both
  behaviours remain after J1.
- M-6 [author] The manual's exit-code table (exit 2, "the spec's closed list") gains none of
  J1's post-parse usage errors: an unknown `mr procedure` name, `--replace` errors, a
  carry-over successor's `--shapes`, and a malformed `--kits-updated`.
- M-7 [author] The manual's `mr export` worked example is a first card, so room 16 by
  default. It omits the AT1 and AT13 lines J1 now prints, and step 12 does not touch it.

## Nit

- N-1 [author] Attribution: step 13.2's M commit needs its printed command edited ("a second
  `-m`"). 13.4's status commit and step 12's `manual-msg.txt` do not mention attribution
  lines at all.
- N-2 [author] The `rows.log` Summary reads `193 tests run: 193 passed, <n> skipped`, because
  nextest counts filtered-out tests as skipped. The Expected cell shows no skipped tail.
- N-3 [author] T12's page-name rule leaves out "no `-` at either end", which `page_name` and
  its doc include. No title is affected.

## Mandatory checks, in brief

- **Create-input table (slice commands).**
  - Step 11: `plan-edits --step B` with ten `--subst` keys, each used (after I-1's fix, drop
    GC and GA). The `sed` and `grep -c` print `1`. `fold-j1-repin-check.py BASE` is right.
    The gate commands all exist, and the regtest dir is right (v31.1.0).
  - Step 12: `worktree add` paths are free. `plan-edits --step T --root .` applies to
    `68a4de1e`. `make lint` takes MR/MK/MS/MD_BIN, and MNEMONIC_BIN defaults to cargo run.
    `doc-flag-lint.test.sh` needs MNEMONIC/MD/MS/MK_BIN, all given.
  - Step 13: the `gh pr create/edit/view` flags exist (`isDraft`, `headRefOid`). Each marker
    pair occurs exactly twice. `plan-edits --step M` substs are all used.
  - Failing as printed: the commit lines (I-5).
- **Case tables.**
  - Closing-letter rule: I-1.
  - Page names: an apostrophe gives `seat-s`, a digit gives `day-0`, an unknown name exits 2
    with its text, no name gives the list, two names give clap's error. All are decided and
    built.
  - Re-pins paragraph order: I-2.
- **Advice lens.**
  - The unknown-name remedy "run `mr procedure` for the list" runs (exit 0, the list).
  - The manual's later-card texts are verbatim from the spec. All 28 blocks were found in
    the spec text.
  - The pages equal the generator's output and the built binary's.
  - No printed advice in the slice gives a wrong card, binding or command.
- **Run what you print.** The slice holds no TRACE row. The procedure texts it copies were
  run against the built binary (equal).
- **Deferred minors in touched text (slice).**
  - r4 N-1 and r5 N-2 cover the co-signer page copy, which D1 changed and T12 copies. Both
    stay Nit; neither is now C or I.
  - r6 M-1, N-1 and N-2: graded in §3.3, agreed.
- **External facts.** Core `importdescriptors` with `"active": false` imports a descriptor
  the wallet watches and never uses for `getnewaddress`, which matches the export text. The
  regtest minimum, v26 for `tr()`, is as `run.sh` states. `bitcoind -version` gives the
  expected first line.

0 / 5 / 7 / 3
