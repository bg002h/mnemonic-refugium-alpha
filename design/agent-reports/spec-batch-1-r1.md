# Spec batch 1 (PR 81), review round 1

Reviewer: independent adversarial review (Opus, high effort). Scope:
`git diff origin/master...HEAD` on `spec/batch-1` at `fa712a03` (spec
batch-1 entry, §3, §5c, §6 and §7 `address` text, `root_procedures.in`,
the procedures doc, FOLLOWUPS, and `design/PLAN_build_batch-1.md`).

**Base.** The merge base is `69014623`, which is `origin/master` (fetched
during the review), so master has not moved past it. The toolkit's
`origin/master` HAS moved: `4d703bb4` to `0636f149` (PR 101, FOLLOWUPS and
docs only). T1 to T14 still apply there (measured, below).

This is round 1, so every finding is tagged "new in PR 81" or
"pre-existing". None comes from an earlier fix commit.

## Machine-checked (run by this reviewer, not taken from the author)

- `python3 scripts/trace-quote-check.py` on the branch: `3649 rows … 0 new,
  192 allowlisted; 0 stale allowlist entries; 0 unparsed`, exit 0. After
  the plan's step R: `3663 rows … 3043 quote spec text … 0 new`, exit 0.
  Every B1 row's `L…` citation resolves to the quoted spec line.
- `scripts/plan-edits.py` (from `origin/plan/fold-i-readings`) in a
  throwaway detached worktree at `fa712a03`. The `--check` runs for R, G, B
  and C print what step 0 says (G1 FAILs before R, as designed). Step R
  applied 6 edits. RED gave `14 tests run: 2 passed, 12 failed`, with the
  two absence rows passing. Step G applied 9 edits, `cargo fmt --check`
  was clean, and GREEN gave `14 tests run: 14 passed`. The full suite on
  GREEN gave `3727 tests run: 3727 passed, 32 skipped`: the plan's 3724
  plus three throwaway probe tests of mine, since removed. I did not run
  clippy or the doc tests.
- The step 1 TRACE script asserts, as designed, when the readings build's
  `**Spec PR 76 build**` paragraph is absent. That paragraph is the one
  PR 79's plan writes (its edit B10).
- Toolkit: step T on `0636f149` applied 14 edits to 5 files. The self-test
  printed `[root-shaped-test] OK: 16 cases`, the chapter scan exited 0,
  and the whole `tests/lint.sh` ran step `7/7 root-shaped`, which passed.
- Item (3)'s pinned facts, computed:
  - The BIP-39 list's SHA-256 is `2f5eed53…3b24dbda` (2048 lines), from
    both bitcoin/bips `master` `bip-0039/english.txt` and the plan's
    bip39-2.2.2 registry fallback command.
  - Coins: 237 = bits 19 to 255.
  - Dice: 92, since 6^91 < 2^237 ≤ 6^92.
  - Pills: 22 = ⌈237/11⌉.
  - ms1: `ms encode --hex` of 32 bytes gives 75 characters (ms-codec ENTR,
    a 33-byte payload). BIP-93 test vector 4, a plain 256-bit codex32
    secret, is 74 characters (see M6).
- The approved no-hot-seat wording matches verbatim in four places: spec
  §7 `address`, plan §2, edit G9 and the test constant `NO_HOT_PATH_1`.
- Probes on the GREEN binary:
  - `create` refuses a hot seat that sits inside a multi ("fails the
    hot-seat test (rule 3)"). Together with the spec's "the hot seat is in
    exactly one shape", item (5)'s two-way split is complete: every shape
    either holds the hot path or has no hot seat at all.
  - `member --compromised`'s text (`COMPROMISED_MEMBER`) makes no hot-path
    claim, so it needs no item-(5) twin.
  - The readings plan (PR 79) has no edit that overlaps this PR's row. Its
    §6 asked for exactly this row.

## Critical

None.

## Important

### I1 (new in PR 81): step 0's "earlier builds merged" check cannot fail, and it names the wrong create-speed build

`design/PLAN_build_batch-1.md:17` names the create-speed build as
`design/PLAN_mr_guard_sweep_speed.md`. That plan was built and merged long
ago: FOLLOWUPS `mr-guard-sweep-speed` (1) and (2) were "resolved
`07587e8`", as PR 60. The coordinator's queued create-speed build is
`design/PLAN_build_create-speed.md`, which is not yet written
(`coordinator/status/mr-create-speed-build.md`).

Step 0 (`:365-369`) confirms both builds with `gh pr list --state merged
--search "fold I readings build"` and `--search "create speed"`, and says
to stop if either has not merged. Run today, before either build exists,
the searches return:

- `--search "create speed"`: PR 60 "mr: faster create and decode", MERGED
  2026-10-06;
- `--search "fold I readings build"`: PR 76, "spec: build readings of fold
  I", the spec PR, not its build, MERGED.

**Failure:** an implementer following step 0 literally sees merged PRs and
proceeds whether or not either build has merged. Two consequences:

- The readings build's absence is caught later, by the step 1 TRACE
  script's assert, after the worktree is made.
- The create-speed build's absence is caught by nothing. The plan's own
  precondition (Brian's batch rule; §1 "Base") then fails silently, and
  every "re-check before build" grep runs against the wrong base.

This is a gate that reports a pass it never checked.

**Fix wording:**

1. At `:16-17` and in §1 "Base", replace the citation with "the
   create-speed build (`design/PLAN_build_create-speed.md`, coordinator
   status `mr-create-speed-build`)".
2. Replace the two `gh` searches with checks that can fail:
   - `grep -c '^\*\*Spec PR 76 build\*\*' design/TRACE_mr_v0_1.md`,
     expected `1`;
   - `grep -c 'fi_create_root_t6_no_role_form' design/TRACE_mr_v0_1.md`,
     expected `1`;
   - for the create-speed build, a marker that exists only once it has
     merged: `test -f design/PLAN_build_create-speed.md` together with its
     TRACE phase row, or its FOLLOWUPS line reading `resolved`. If that
     build's identifiers are not fixed yet, say so and make the check
     "stop and ask" unconditionally.

### I2 (new in PR 81): step 0's baseline is red by construction, so the plan cannot be executed as written

`design/PLAN_build_batch-1.md:392` `touch`es the empty files
`crates/mr-codec/tests/b1_summary.rs` and `crates/mr-cli/tests/b1_items.rs`.
`:397` then runs the baseline `cargo nextest run --locked`, which is
expected to exit 0 (`:412`). Both crates' `every_test_file_is_listed`
(`tests/all.rs`) read `tests/` at run time, and the files are not in
`all.rs` until step R.

**Measured** at `fa712a03` with exactly those two `touch`es, running
`-E 'test(/every_test_file_is_listed/)'`:

- `exit 100`;
- `mr-codec … not listed in tests/all.rs: ["b1_summary.rs"]`;
- `mr-cli … not listed in tests/all.rs: ["b1_items.rs"]`.

**Failure:** step 0 always hits §6's "a red baseline: stop and ask". The
implementer cannot proceed without a choice the plan does not make. The
N0 and S0 the plan derives from that run would also count two failures.

**Fix wording:** in step 0, move the baseline lines (`:397-398`) to just
after `grep -c '^| \*\*Total\*\* |' …` (`:391`), before the `touch`.
State that the baseline runs before the two files exist, and keep the
`touch` and the three `--check` lines after it, unchanged. The §7
"Gate coverage" note should say the baseline was run in that order.

### I3 (new in PR 81): the root-shaped lint misses the four-letter-prefix form, which `mr` reads as a root

Spec §5c (`SPEC_refugium_mr1.md:13815-13825`), plan §2 item (3)
(`PLAN_build_batch-1.md:222-232`) and the scanner rule W (`:2217-2223`)
count only full BIP-39 words. Yet `mr` reads a root in another typed form:

- `seeds::match_word` (`crates/mr-codec/src/seeds.rs:504-521`) also
  accepts a word's unique four-letter prefix (`if s.chars().count() == 4 {
  return ix.prefix.get(…) }`).
- `root::words_entropy` (`root.rs:205-213`) uses that matcher for a root's
  24 words, in `mr child` and `create --root -`.
- `draws_entropy` (`root.rs:110-114`) uses it for pill draws.

**Measured:** `mr root --letters B --from pills --network testnet`
accepted 22 four-letter prefixes, of which only 6 are list words, and
printed a root fingerprint. So a manual example written in the four-letter
form engravers commonly use ("aban abil …") passes rule W.

**Failure:** spec item (3) claims the lint "refuses any root-shaped text",
but this form passes it. The scanner's "NOT covered" list (`:2236-2240`)
does not name the gap: the gate hides its own blind spot.

**Fix wording** (no change to the ruled thresholds):

- **Spec `:13819-13821`:** after "a run of 22 or more words of the BIP-39
  English list", add "(a word, or its unique four-letter prefix, as `mr`
  reads both)".
- **T12, BEGIN block:** also load the prefix of each word,
  `pfx[substr(w, 1, 4)] = 1`.
- **T12, the W test:** count a token when
  `(t[i] in ok) || (length(t[i]) == 4 && (t[i] in pfx))`.
- **T12, comment:** the W comment says the same.
- **T13:** add the case `expect words-22-prefixes W "$(rep 'abil ' 22)"`,
  making the self-test 17 cases. Update every "16 cases" in step 4, §2
  item (3), T14 and §7 to 17.

Measured with that rule on the current chapter: the longest run is still
8 of 22, so the headroom is unchanged.

## Minor (each new in PR 81 unless marked)

- **M1** `PLAN_build_batch-1.md:311-313`: decision 4 still says the
  `--compromised` branch is "left for batch 2", contrary to ruling (11)
  and item (5). Drop the clause, or say "item (5) fixes that branch the
  same way".
- **M2** `PLAN_build_batch-1.md:467`: RED's expected reasons say "the five
  other `b1_address_*` rows `want one summary line in:`", but four do
  (presets, card_seats, member_values, default_shape; measured). A correct
  RED would trigger "any other … reason: stop and ask". Change it to
  "four".
- **M3** `PLAN_build_batch-1.md:1458` (edit R6): the TRACE heading says
  "(items (1), (2))", but the section holds item (5)'s three rows. Make it
  "(items (1), (2), (5))" and name `--compromised`.
- **M4** `PLAN_build_batch-1.md:2041-2042` (T2): "the line is in the block
  of every shape that has an epoch axis" is not what the build prints.
  Measured on GREEN: a K = 2 card with an axis-less shape 0
  (`wsh(multi(2,@0,@1,@2))`) and `--horizon 12` prints, in shape 0's
  block, "horizon: 12 years: … epochs 0 … 0 (2 descriptors, about 61 s)".
  Say "in shape 0's block, and in each later shape's block that has an
  epoch axis".
- **M5** `SPEC_refugium_mr1.md:13815`: "The toolkit manual shows no root"
  is broader than the lint, which scans `45-mr.md` only. Run on other
  chapters, the scanner flags 12-word BIP-39 vectors placed back to back
  (`32-multisig-2of3.md:72`, `66-test-seeds.md:45`, …). Make it "The
  toolkit manual's `mr` chapter shows no root".
- **M6** `SPEC_refugium_mr1.md:13823-13825` and the T12 M comment: "an ms1
  string of a 32-byte secret" includes BIP-93's plain 74-character form
  (test vector 4), which rule M passes. `mr` refuses that form
  (`root.rs:161-171` takes only ms-codec's English entropy plate), so no
  copyable root is missed; only the wording overclaims. Say "a root's ms1
  string (ms-codec's 32-byte English entropy form, 75 characters)".
- **M7** `FOLLOWUPS.md:2335`: the umbrella entry `mr-batch-1` has Tier
  `v0.1-nice-to-have`, while its item (5) (`mr-address-compromised-shape-seats`,
  `:2346`) is `v0.1-blocker`. Make it `v0.1-blocker` (item (5)).
- **M8** spec §7 `address` *Shape summary* (`:25450-25452`): "a key is its
  seat's letter (the seat map's, by card seat)" does not say what the hot
  seat prints, since the seat map's entry for it is `hot`. Measured on
  GREEN, card L shape 1: "D now; B 52,560 blocks after each deposit
  confirms; I now", where `I` is the child letter the card records. No row
  pins it. Add "(the hot seat by the child letter the card records)" and
  one hot-card summary assertion.

## Nit

- **N1** `PLAN_build_batch-1.md:404-410`: `--step G --check` prints `G1 …
  FAIL` first, in plan order, not after G2 to G9 as the text lists them.
- **N2** `PLAN_build_batch-1.md:691`: `git commit -m "batch 1: FOLLOWUPS
  (3), (4) …"` carries no attribution trailers, unlike the other commit
  messages, which say "the trailers the session's own".
- **N3** `PLAN_build_batch-1.md:61, 2003`: the toolkit base `4d703bb4` is
  now `0636f149`; all T edits still apply (measured).
- **N4** §7: the scanner was proven under gawk only. The awk it uses is
  POSIX (`tolower`, `split` with a regex, `match`, `getline <`), and the
  self-test runs first, so a different CI awk fails loudly rather than
  silently.

0 / 3 / 8 / 4
