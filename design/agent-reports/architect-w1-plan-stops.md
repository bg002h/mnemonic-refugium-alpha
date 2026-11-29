architect claude-opus-5-5: 6 answered; 0 prior rulings changed
**⚠ 2 Important found in the inputs (I-1 the step-0 transcription scoped "taken" to `hot <L>` only; I-2 §13.3's `fi3_*` selector matches no TRACE row). Both are fixed by the rulings below.**

# Architect: W1 phases 1-3 plan, STOP-1 … STOP-6
Model: Claude Opus 5.5 (claude-opus-5-5), 2026-11-17. Question file `coordinator/briefs/architect-w1-plan-stops.md`; standing brief
`coordinator/briefs/architect-standing.md`. Inputs: mr `plan/w1-sitting` b009e134c (= origin/plan/w1-sitting; origin/master is
6e93ca316 plus one WORDING_REVIEW commit, no code drift), rw W2 spec at c7fa83d, toolkit 9069ad83.

**Run, not reviewed.** Every edit below is applied, verbatim, by `/scratch/cache/arch-w1-stops-fold.py` (each old string asserted
to occur once) to a `git archive` copy of b009e134c, `/scratch/cache/arch-w1-stops`, commit d3a1d982f "fold"; the full diff is
`/scratch/cache/arch-w1-stops.patch` (sha256 6fcb0ed6…, `git apply --check` clean on b009e134c). **The transcription fold applies
that patch** (or runs the script on the worktree), then re-runs both gates. Results on the copy:
- clean b009e134c: plan gate `RESULT: PASS (0 misses; 837 coverage rows; 111 spec rows; 136 plan rows; 17 filters; mode plan)`.
- folded: spec gate `RESULT: PASS (0 misses)`, exit 0; plan gate `RESULT: PASS (0 misses; 856 coverage rows; 112 spec rows; 137 plan rows; 17 filters; mode plan)`, `GATE PASS`.
- plant (folded, then §8.4's new sentence deleted and the plan's new row deleted): spec gate `MISS: fold r1: B51 §8.4: … not found`,
  exit 1; plan gate `MISS: spec row ms_sit_grown_emergency_passphrase is not in the plan's rows table`, `MISS: the mr-sitting FILTER
  counts add to 110, the table has 109 non-family rows`, `GATE FAIL`, exit 1.
- Not run (cannot be): the new test rows themselves; `mr-sitting` and the I1 parser do not exist yet. Their RED runs are the build's.
  `plan-root-e.txt` was checked by hand against §4.3: letters B,D,E,F ascending and each a `grown root 1` key's; seats @0-@3
  distinct; (person, role) pairs distinct (ST-PLAN-19).

## STOP-1, item 16: ruled (a). Condition, role and row are decided here; no question for Brian
Why: E-W2-9 (rw SPEC_w2 L1024-1028) and §W2-23 item 16 (L876-879) give the rule; the role IS named: rw L155-159 "The emergency key's
`person` is `<token>-emergency` … `role` is `creator` for the Creator's seed and the emergency key". The plan's "role is not named"
(PLAN §10 STOP-1) is wrong (Minor M-1). I write the condition generically (`<root person>-emergency`, not the literal
`creator-emergency`) because W1's `person` is any name and E-W2-9 says "the root holder's"; W2's plans give `creator-emergency`.
- Spec §8.4, inserted after "xpubs use it." (before "Any other grown key"): `The root holder's grown emergency key, a grown key whose
  role is `creator` and whose person is its root's `person` followed by `-emergency` (`alice-emergency` for root holder `alice`), is
  asked the same (E-W2-9).`
- Spec §10, after "ST-PP-05 first (B29).": `The root holder's grown emergency key (§8.4): the same (E-W2-9).`
- Spec §14.4 (L824-825): "only to a creator's own grown key (B51, §10)" -> "only to a creator's own grown key or grown emergency key
  (B51, E-W2-9, §10)".
- Spec §18.1, after plan-root.txt's sentence: `` `plan-root-e.txt`: `root 1` (`letters B,D,E,F`, `alice`, `creator`), `key B` (`alice`,
  `creator`, `grown root 1`, `@0`), `key D` (`carol`, `heir`, `grown root 1`, `@2`), `key E` (`alice-emergency`, `creator`, `grown root
  1`, `@1`), `key F` (`bob-emergency`, `creator`, `grown root 1`, `@3`). ``
- Spec §18.2 row, after `ms_sit_grown_passphrase`: `| ms_sit_grown_emergency_passphrase | §8.4, §10, E-W2-9 | plan-root-e.txt, `3`,
  the §9.6 root coins, root passphrase empty, key B passphrase `x`, key E passphrase `y` | ST-PP-05 naming seed B before B's prompt and
  seed E before E's, no other ST-PP-05; no passphrase prompt for D or F; I2 key E fingerprint = with `y`; `child E` the same; key F's
  fingerprint and `child F` with no passphrase |`. F (`bob-emergency`, role creator) catches both wrong implementations: "role
  `creator` only" and "any person ending `-emergency`"; D catches "every grown key".
- Spec §20 bullet before §21: `- **B51 widened (rw §W2-25 E-W2-9; Brian 2026-11-17)**: the root holder's grown emergency key (role
  `creator`, person = its root's `person` followed by `-emergency`) is asked its own passphrase, like the Creator's own grown key
  (§8.4, §10); every other exclusion of B51 stands.`
- Spec §21 item 21 (after item 20): `21. The root holder's grown emergency key is asked its own passphrase (rw §W2-23 item 16, §W2-25
  E-W2-9): §8.4, §10, fixture `plan-root-e.txt`, row `ms_sit_grown_emergency_passphrase` (FOLLOWUPS `w1-bi-26`).`
- `scripts/spec-gate-mr-sitting.sh` L379 and L382: the two B51 needles gain the two sentences above at the same places (else the
  gate fails, shown). ST-PP-05's text is unchanged (its `<L>`, `<n>`, `<person>` fills already fit E).
- Plan: rows-table line `| `ms_sit_grown_emergency_passphrase` | RED | mr-sitting sit_roots.rs | S16 | no ST-PP-05 for E | ST-PP-05 for
  every grown `creator` key (person unchecked: F asked); any person ending `-emergency` (F asked); no ST-PP-05 for E |`; S17 reads
  "§10 (B51's one asking condition and E-W2-9's emergency key) … Closes `w1-bi-22` and `w1-bi-26`."; `FILTER mr-sitting 9 0
  test(/^sit_roots::ms_/)`; counts "4761 + 174 + N (134 non-family: 23 codec, 1 mr-cli, 110 mr-sitting", §8 "110", §9 "112";
  `OWNED w1-bi-26` (NOTOWNED line and the "blocked" sentence dropped; mapping "`w1-bi-26` -> S17"); gate L135 `111` -> `112`.
- FOLLOWUPS `w1-bi-26`: "BLOCKED on a ruling … (PLAN_w1_sitting STOP-1). Owning phase: W1 sitting build." -> "plus one test row:
  SPEC_mr_sitting §8.4, §10, §20 (B51 widened), §21 item 21, fixture `plan-root-e.txt`, row `ms_sit_grown_emergency_passphrase`
  (architect-w1-plan-stops STOP-1). Owning phase: W1 sitting build (S16, S17)." Fold: yes (spec, plan, TSV +2 rows, two gates).

## STOP-2, small gaps: each sub-item ruled
- **(a) ST-FILE-04.** §4.1 already makes a key "the grammar" does not list for the block unknown; the `hot` form decides the list.
  Spec §4.2 Values gains the last bullet `- A `hot` block line its form does not take (`hot-parent` under `hot <L>`, `hot-floor` under
  `hot ?`) is ST-FILE-04; one its form requires and lacks is ST-FILE-06.` Plan row `ms_plan_hot_question_grammar` gains: "`plan-hotq.txt`
  with `hot-floor none` after its `hot-parent` line gives ST-FILE-04 `unknown line hot-floor`; `plan-full.txt` with `hot-parent alice
  creator` after its `hot-holder` line gives ST-FILE-04 `unknown line hot-parent`."
- **(b) Both: ST-UI-02, then ST-HOT-09.** §3.7 (L200-201) already rules every y/n question: "other: ST-UI-02 and the question again";
  §8.5's "ST-HOT-09 again" agrees, so no spec change. Plan row `ms_sit_hot_brought_other_answer` reads "`maybe` at ST-HOT-09: ST-UI-02,
  then ST-HOT-09 printed again (§3.7), then `n` goes on." (the "Whether ST-UI-02 …" sentence dropped).
- **(c) No W1 change.** W1's row uses its own `own-pass-B` (PLAN L383-386); the line is unused. I could not recover the passphrase
  (my secp256k1 check reproduces SEED B's fp 863fd901 bare; 36 likely strings, none gives 22cd8186). Plan L386's parenthesis ends
  "this row does not use it." The coordinator files in rw `design/FOLLOWUPS.md`: `## w2-vectors-own-passphrases` / `- Tier: W2 build` /
  `- Status: open` / `- Owning phase: W2 build` / `- Source: design/fixtures/w2-hot-vectors.txt L56-57; architect-w1-plan-stops STOP-2 (c)`
  / `- Owed: the lines `B-with-passphrase fp=22cd8186 …` and `C5 with own passphrase fp=64d25c90 …` do not record the passphrases they
  were made with: record each in the comment header, or drop both lines. W1 copies the file byte for byte (sha256 pinned in
  PLAN_w1_sitting §8): a change re-pins that line.`
- **(d) ST-FILE-07** (tie with ST-FILE-08, whose text names roots and keys and so cannot fit I3; the shipped I2 reader uses 08 for a
  second `hot`, handback.rs L536-537). Spec §6 after "never appended.": `A reader refuses a second block with ST-FILE-07 (`unknown block
  <word>`, line = its first line).` Plan row `ms_payload_roundtrip` gains "a file holding the `plate key C` block twice gives ST-FILE-07
  `unknown block plate` at the second block's first line."
- **(e) Important I-2.** §13.3's "TRACE rows `fi3_*`" names no row: TRACE holds no `fi3_` row name (`grep -o` over TRACE: only the file
  name `fi3_root_child`); the FI-3 rows are `fi_mr_root_*` / `fi_mr_child_*` (TRACE L5703, 44 `fi_mr_` hits). Spec §13.3 after "with
  `--card` chains.": `The refusal rows are the TRACE rows whose test is in `crates/mr-cli/tests/fi3_root_child.rs` (rows `fi_mr_*`; no row
  is named `fi3_*`) or `crates/mr-cli/tests/w14s3_cli.rs`, runs `mr root` or `mr child`, and asserts a non-zero exit code; each case runs
  that row's refused runs.` Plan S26's parenthesis reads "(one TRACE row name per line, selected by §13.3's refusal-row rule, each under a
  comment line giving its refused command and exit code)". My mechanical scan (test fn in TRACE, calls root/child, a non-zero `code`/`exit`
  assertion) gives 27, for the build to confirm or correct with a reason each in its report: fi_mr_root_{coins_236_237_238, dice_91_92,
  pills_21_22_23, pills_non_list_word_by_position_not_echoed, empty_stdin_refused, all_equal_inputs_refused,
  published_input_refused_mainnet_signet, refused_count_asks_no_passphrase, t22_root_form_after_nonempty_passphrase_only, exit_codes},
  fi_mr_child_{prompts_on_stderr_after_root_checks, root_or_passphrase_as_argument_refused, root_form_words_and_ms1_accepted,
  refused_root_asks_no_passphrase, published_tail_refused_mainnet_signet, letter_outside_mask_usage, per_seat_lines,
  check_prints_no_words_and_needs_a_card, t17_letter_on_no_seat, no_seat_matched_exit_1_t23, nothing_to_check_without_fingerprints,
  t22_root_form}, w14s3_{root_none_with_letter_usage, child_letters_domain, g10a_child_and_create, child_exit_rule, child_at27_later_card}.
- **(f) Add items 18 and 21; fix the build order.** §21's "items 1b-15 and 17-18" names an item 1b that does not exist, item 17
  (W1-R, which §13.4 puts after the W1 build) and an item 18 that is absent. Build order -> `Then the `mr-sitting` phases, items 1, 3-12,
  14, 15, 18 and 21, in the order the W1 plan sets; item 13 waits for mr's first release archive and item 17 is W1-R (§13.4).` New item
  `18. A brought parent's phone wallet seed is brought (rw §W2-23 item 18, §W2-25 E-W2-10, E-W2-11; Brian 2026-11-17): §4.2's `hot ?` form
  without `hot-floor-by-letter`, §5's `hot` bullet, §8.5's `hot ?` path, ST-HOT-03 and ST-HOT-06 … ST-HOT-09, fixtures `plan-hotq.txt` and
  `w2-hot-vectors.txt`, rows `ms_sit_hot_brought_*` (FOLLOWUPS `w1-bi-25`).` FOLLOWUPS `w1-spec-r1s-n1` status -> "(deferred-minor;
  resolved by the architect-w1-plan-stops fold: §21 gains items 18 and 21 and its build order names items 1, 3-12, 14, 15, 18 and 21)".
- **(g) Important I-1 + stale prose.** The step-0 delta (f29e37731) moved "Taken = …" into the new `hot <L>` bullet; before, it served
  both forms. On the `hot ?` path ST-HOT-08's "taken" is then undefined, and an implementation that checks only the parent's letter
  accepts a child on another card seed's letter (`create` refuses it later, so a refused card, not a wrong one). Spec §8.5 new bullet
  after the `hot <L>` bullet: `- On the `hot ?` path, "taken" (ST-HOT-08) is the same set: `hot-taken` ∪ every plan key's letter ∪ every
  read letter.` Plan leg 10: "`ms_sit_hot_brought_letter_taken` leg 1 (§8.5 "taken" on the `hot ?` path): with `plan-hotq.txt`'s
  `hot-taken none` replaced by `hot-taken D` (a copy the test writes), `C5WORDS` (child 24/5, letter D) at ST-HOT-06 gives ST-HOT-08. RED at
  S18. Mutant: ST-HOT-08 only for the parent's letter." §4.4's closing "`hot ?` with `hot-parent` and `hot-floor-by-letter` (B42, AW 8)."
  -> "`hot ?` with `hot-parent` (AW 8; a brought parent's phone wallet seed is brought, §8.5)."
- **(h) The six minors, each the author's recommendation, written into the spec** (sentences appended where named):
  m2 §3.1 after "ST-START-09).": `Either of the two without the other is clap's `requires` error (exit 2), before any file is read.`
  (Run: clap 4.6.7 probe `/scratch/cache/arch-clap-probe`, `requires` both ways: `error: the following required arguments were not
  provided:` / `  --closing-out <CLOSING_OUT>`, exit 2; both given exit 0.) Plan row `ms_cli_args_and_version` gains "`sit --plan
  plan-full.txt --hand-back <new path> --closing-in <file>` exits 2, stderr's first line `error: the following required arguments were
  not provided:` and a later line naming `--closing-out`".
  m5 §3.4 after "`kernel/net/bluetooth/`.": `A `modules.dep` path names its module by its last component up to `.ko` (`.ko`, `.ko.gz`,
  `.ko.xz`, `.ko.zst` stripped); `-` and `_` compare equal.`
  m7 §9.1 after "ST-D-16 by position.": `A root's coins are upper-cased before `root_from_draws` (K3); `mr-sitting root` passes them as
  typed, as `mr root` does (§13.3).` (K3 accepts only `HT10`, root.rs L84-85; parity keeps `root` byte-equal to `mr root`.)
  m8 §9.3 after "prompt ST-D-09.": `Whitespace, line ends included, is removed before hashing, as K3 does for a root.` (root.rs L90-91.)
  m11 §12.1 after "ST-HB-02 (exit 2).": `With more than one differing, ST-HB-02 names the first of `plan-id`, `plan-sha256`, `network`.`
  m16 §3.4 after "(ST-NET-06, the wipe of §3.5, exit 1).": `Every re-test comes before §8.1 step 7, so that stop ends with ST-END-03.`
  (§8.6: secret screens are §11's plates, ST-PL-13, ST-HOT-05, all before step 7.)
  Each new sentence gets a coverage-TSV row (in the patch). Fold: yes for (a), (b), (d)-(h); (c) is an rw line only.

## STOP-3, non-Linux: (a), the author's text, exit 2
Why: (b) needs a `.github/` change and leaves `cargo build --workspace` broken off Linux. Exit 2, not 1: §3.2 puts start refusals
about the environment before any secret at 2 (ST-START-02, a held lock, L103, L162); mr's manual gives 1 to "refused or failed" (45-mr.md
L57), but `mr-sitting` has its own closed scheme. Text: a tie, so the author's (no rewrite). Not holder-visible (the stick is Linux).
- Spec §2.1 new bullet after the crate bullet: `- Linux only (M13): on any other target the crate compiles to a `main` that prints
  ST-START-10 on stderr and exits 2, reading no argument and no file; every other item of `src/` and `tests/all.rs` is
  `#[cfg(target_os = "linux")]` (CI's `test-windows` and `test-macos` build the workspace).`
- Spec §15 after ST-START-09: `| ST-START-10 | E | `mr-sitting: this program runs on Linux only (it is made for the mr-sitting-stick)` |`
  (§3.2's table is unchanged: the stub runs no subcommand.) Plan S4: "non-Linux targets compile §2.1's stub (ST-START-10, exit 2; no row:
  CI's `test-windows` and `test-macos` build it)." No test row (no Linux run can reach it). Manual: S30's page lists ST-START-10.

## STOP-4, `.github/`: S29 authorised; `w1-bi-13` is not this build's
- RULES "Builds and tests" allows a CI change inside a normally reviewed PR when its description says so. The build brief carries,
  verbatim: "`.github/`: S29 adds one job to `.github/workflows/ci.yml`, the §13.3 parity job (first step `unshare -rnm true`, failing
  the job if it fails; then `cargo nextest run --locked -p mr-sitting -E 'test(/^parity::/)'`). No other `.github/` file or job changes;
  the PR description says so. Runner sysctls are Brian's alone: if `unshare -rnm true` fails on a runner, STOP and report." (The gate's
  `--built` allow-list already admits only `workflows/ci.yml`. Local check here: `unshare -rnm true` exit 0.)
- `w1-bi-13`: mr has no release workflow (`.github/workflows` = `ci.yml`, `trace.yml`) and the toolkit's `release.yml` ships no mr
  binary, so there is no archive to extend. FOLLOWUPS `w1-bi-13` "Owning phase: W1 build." -> "Owning phase: mr's first release archive
  (none exists: mr's `.github/workflows` holds `ci.yml` and `trace.yml`, and the toolkit's `release.yml` ships no mr binary); not the W1
  build (architect-w1-plan-stops STOP-4)." Spec §21 item 13 gains "mr has no release workflow yet (`.github/workflows` holds `ci.yml` and
  `trace.yml`); the change that adds mr's release archive ships both binaries (FOLLOWUPS `w1-bi-13`)." TSV owner -> "not this plan's:
  mr's first release archive (STOP-4; w1-bi-13)". (Minor M-2: the plan said "the coordinator files the release-workflow change after the
  merge", a workflow that does not exist.) Fold: yes.

## STOP-5, base and PR: as recommended
Cut after the fold lands: `git switch --no-track -c build/w1-sitting origin/plan/w1-sitting`; one PR to master, merged, never rebased
(phase 0's ruling). `BASE` stays 6e93ca316 (master adds only `design/WORDING_REVIEW.md` since). Fold: no.

## STOP-6, confirmations: (a)-(d) confirmed as written
(a) S3 needs no RED row: no output changes, and `--built` checks `mr_cli`'s surface. (b) The placement rule stands. (c) `46-mr-sitting.md`
follows 41-45; the lint stays unextended (`lint.sh` L135 `crate_of` knows five binaries; mr's `manual-mr` job builds `--bin mr` only).
The build files in mr FOLLOWUPS: "- `w1-toolkit-lint-mr-sitting` (open): the toolkit manual lint (`docs/manual/tests/lint.sh` `crate_of`,
`cli-subcommands.list`) and mr's `manual-mr` CI job check `mr` only, so no tool checks `46-mr-sitting.md`'s flags; extend both to
`mr-sitting`. Companion: mnemonic-toolkit. Surfaced: architect-w1-plan-stops STOP-6 (c). Owning phase: after the W1 build merges."
(d) The matrix names and inputs (PLAN L398-406) settle `w1-spec-r1s-m15`. Fold: plan §10 gains, under its heading, "All six ruled:
`design/agent-reports/architect-w1-plan-stops.md` (Claude Opus 5.5, claude-opus-5-5); the text below is the question record."

## For Brian
None. Every item is a mechanism or a text no holder reaches on the intended path. The one holder-visible effect, E's screens reading
`creator-emergency` (ST-PP-05 "creator-emergency must keep it", ST-NAME-04), follows from his W2 STOP-5 (a) ruling (I1 persons are
role tokens). It is not a new question.

## Essential files
- `/scratch/cache/arch-w1-stops.patch` (all 483 lines: the fold); `/scratch/cache/arch-w1-stops-fold.py` L1-163
- `design/SPEC_mr_sitting.md` L79-84, L123-154, L490-508, L589-596, L697-707, L1643-1694
- `design/PLAN_w1_sitting.md` L112-140, L340-386, L487-535, L607-660
- rw `design/SPEC_w2_mr_gui_sitting.md` L150-160, L870-880, L1020-1028

Counts: 0 Critical, 2 Important (I-1, I-2; fixed by the STOP-2 (g) and (e) rulings), 2 Minor (M-1 the plan's "role is not named";
M-2 the release workflow that does not exist), 0 Nit; 6 STOPs ruled, 0 for Brian.
