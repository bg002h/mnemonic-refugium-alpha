r1-s3: 0C/1I/2M/1N

# Whole-diff review r1, slice S3: mr-batch-2 build (GREEN C, bookkeeping, toolkit #118)

Reviewer: Opus, slice S3 of `coordinator/briefs/batch-2-whole-diff-r1.md`
(coordinator `2e4e9300`). Head `3cbcef9c` (base `c2a004aa`); toolkit PR 118
at `2f776879` (local copy `/scratch/cache/batch2-plan/tk1`, `7ff6fbf6`, the
same tree: `gh pr diff 118` equals `git diff c6563779 HEAD` there).
Mutants ran in my own worktree `/scratch/cache/b2-wd/s3-mut` (removed after,
with its target). Nothing tracked was edited; nothing committed.

**Verdict.** GREEN C implements items 8 and 10 exactly as the frozen spec and
B2-MD1/MD3/MD4 decide; the bookkeeping is accurate; toolkit #118 matches the
built `mr` word for word. The one Important is **pre-existing and against a
settled answer**: `verify`'s parentage check keeps "rerun with `--network …`"
(B2-MD1's `verify` half), and followed literally in a mixed export it loops,
exit 1 each way. The build needs no change for it. It is a frozen-spec text
defect for the architect to route (RULES "Thrash breaker": a must-decide for
the next spec).

## Findings

### I-1 [pre-existing] `verify`'s parentage check: "rerun with `--network main`" fails as printed when the hot device's records span both coin types

- **Where:** `crates/mr-codec/src/hotrecord.rs:259-270` (`check_paths`, the
  `create == false` arm, `plates::coin_remedy`), reached from
  `app/verify/parentage.rs:265`. Spec §5c (d) L18984-18986: "in `create` (not
  in `verify`'s parentage check, which takes no tip and keeps that text)";
  B2-MD1 (architect batch2-r1). The build implements this exactly. The
  defect is in the kept text, which the architect's answer weighed only on
  the tip ("takes no tip"). The mixed export below was not measured there.
- **Scenario** (measured with the built `mr`; fixture
  `jf8_pr64::parentage_fixture(false)`, testnet hot card, the sitting's own
  argv as `jf8_pr64::sitting` builds it: `mr verify <hot card> --network
  testnet --seeds <A,B> --hot-record A/24/0 --hot-key R1 R2 R3 R4 R5
  --hot-parent-passphrase no --first-hot-child A --sibling <cold card>`).
  R1 is the hot child's record at `m/86'/0'/0'` in the mainnet form, and
  R2-R5 are its records at the testnet paths. That is one account exported
  with the device set to mainnet.
  1. Exit 1, `mr: `--hot-key` record 1 is at m/86'/0'/0', a path the record does not use: give the hot child's records at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/0' only: m/86'/0'/0' is this record's path on mainnet: rerun with `--network main``
  2. Followed literally (same argv, `--network main`): exit 1, `mr: `--hot-key` record 2 is at m/84'/1'/0', a path the record does not use: give the hot child's records at m/86'/0'/0', m/84'/0'/0', m/49'/0'/0', m/44'/0'/0', m/270028'/0'/0' only: m/84'/1'/0' is this record's path on a test network: rerun with `--network signet`, `--network testnet` or `--network regtest``.
     Following that rerun brings back step 1, so the two remedies loop.
  3. Control, the line's first remedy (R1 exported again at
     `m/86'/1'/0'`, `--network testnet`): exit 0, `verify: passed for hot
     child 24/0's parentage`.
  4. With all five records at coin 0, the rerun with `--network main` on
     this **testnet** card exits 0 and prints "hot child 24/0 is seed A's
     child: its letter, master fingerprint 10f7771b, hot seat key and four
     accounts match; BIP 86 first address bc1pqymq…" and "verify: passed for
     hot child 24/0's parentage". The parentage it confirms is true on any
     network, so I do not grade this branch. I note it because the pass names
     a mainnet address for a testnet card.
- **Grade.** The likelihood test fails at (2): a printed rerun fails as
  printed. The architect graded the same "rerun with" class Important for
  ST-C11. It fails closed, exit 1, and names the record each time, and it
  needs one unusual state (a hot-device export split across network
  settings). `create`'s new B2-MD1 text has no such loop, since both of its
  branches re-export every record.
- **Fix text** (spec §5c (d), `verify`'s parentage check; `check_paths`'s
  `create == false` arm gets its own text, and `coin_remedy` stays for its
  other callers). After "this record's path " it reads "on mainnet: export
  the hot child's records again at the paths this line names for them; if
  this card is for mainnet instead, export every `--hot-key` record again on
  mainnet and rerun with `--network main`" (coin 0). For coin 1: "on a test
  network: export the hot child's records again at the paths this line names
  for them; if this card is for a test network instead, export every
  `--hot-key` record again on it and rerun with `--network signet`,
  `--network testnet` or `--network regtest`". This is `create`'s text
  without the keys and the tip, since `verify` takes neither. Routing: a
  must-decide for mr-batch-3's spec (the spec is frozen). No change to #117.
  A CLI row should pin it (see M-1).

### M-1 [build] The B2-MD1 claim "`verify` keeps today's text" is pinned by no test that drives `verify`

- `parentage.rs:265`'s `false` is pinned only through `check_paths(…, false)`
  called directly in `jf8_pr64_codec.rs` and `pr51_build.rs`. TRACE
  `p13s_hot_key_coin_text`'s Rule cell rests the `verify` half on those rows.
- Mutant X4 (`parentage.rs:265` `false` -> `true`) passes the **whole
  suite**: `4336 tests run: 4336 passed, 34 skipped`. Under it, `verify`
  would print "… rerun with `--network main` and a mainnet tip in
  `--height` and `--time`", but `mr verify --help` has no `--height` or
  `--time`.
- The code is correct today: I read it, and the run in I-1 printed
  `coin_remedy`'s text. Graded Minor because no holder sees it today.
- Fix: one CLI row, the I-1 step-1 run, asserting the line exactly and
  `lacks("--height")`.

### M-2 [build] `literal_simplify`'s spec'd difference from `summary_simplify` (an `open` lock kept) is unpinned

- Spec §12 Build impact (10) and §7 *Its words* say a lock that `open` set
  "keeps its value: here it is not a part that needs nothing".
- Mutant X1 adds `summary_simplify`'s first arm
  (`Count::Lock { lock, .. } if lock.origin == LockOrigin::Open =>
  Count::Const(true)`) to `literal_simplify`, at `handout.rs:1429`. It passes
  the **whole suite**: `4336 passed`.
- `p13s_row_path_words` has no `open` lock case, and no row-paths row has a
  row with `open`.
- Impact under the mutant: the row-paths line drops an `open` lock (its
  kind's minimum, e.g. "less than 1 hour after each deposit confirms"). The
  code is correct today, so Minor.
- Fix: a seventh `p13s_row_path_words` case, e.g. `And([Key(0),
  Lock{origin: Open, …}])`, expecting "B <the lock's words>".

### N-1 [pre-existing] TRACE: B2-MD4 is carried by no row's Gate column

TRACE's section preamble says rows resting on a must-decide carry it,
"B2-MD1 to B2-MD4". The Gate column holds B2-MD1 ×4, B2-MD2 ×4 and B2-MD3
×2, and no row holds B2-MD4. `p13s_create_coin_lead_text` and `_runs` pin
B2-MD4's "this line names for it" with an empty Gate cell, the same at
`c2a004aa` (spec PR 115's text).

## Create-input table (commands the slice's new or changed text prints)

| Printed | Verb | Flags and values against the built `mr`'s clap | Result |
|---|---|---|---|
| coin-0 lead: `--network main` + mainnet tip in `--height`/`--time` | `mr create` | `--network <NETWORK>` main/mainnet/signet/testnet/regtest (default main); `--height <H>`, `--time <T>` exist; no conflicts | runs (row, exit 0) |
| coin-1 lead: `--network signet|testnet|regtest` + that tip | `mr create` | as above | runs (row, exit 0) |
| "export each key again at the seat's path this line names" | `mr create` | paths taken from "not at this seat's path <p>" | runs (row, both coins) |
| hot-key coin 0: export records at the named paths / `--hot-key`, `--network main`, `--height`, `--time` | `mr create` | all exist | runs (rows HK, HK5, second branch) |
| hot-key coin 1: `--network signet|testnet|regtest` + tip | `mr create` | all exist | runs (row HK1) |
| `verify`'s kept "rerun with `--network …`" | `mr verify` | exists; no `--height`/`--time` (so the create text must not reach it, M-1) | loops in a mixed export (I-1) |
| toolkit: `md encode … --network NETWORK`, NETWORK `mainnet|testnet|signet|regtest`; `md descriptor … --network NETWORK` | `md` 0.20.3 | `[possible values: mainnet, testnet, signet, regtest]`; `--network main` -> `error: invalid value 'main'` | names match |
| toolkit: `mk encode --origin-fingerprint 00000000` | `mk` | `--origin-fingerprint <ORIGIN_FINGERPRINT>` exists | ok |
| toolkit AT4: `mr address … --shape --epoch --slot --index --seeds --keys --seat-check --kits-updated --height --time --card` | `mr address` | every flag present in `--help` | ok |

## Case tables

**Item 8, `create`'s key-path refusal** (spec §4 L13213-13240, §5c (d) L18970-18998)

| Case | Code's output | Spec |
|---|---|---|
| every off-path key at the other coin type, keys at coin 0 | `create_coin_lead(Some(0))`; keys' lines without their hint; pointer | §4 coin-0 lead |
| same, keys at coin 1 (incl. a forgotten `--network`, default main) | `create_coin_lead(Some(1))` | §4 coin-1 lead |
| `coin_lead` source | `coin_of(&k.path)` of the off keys (X2 mutant `coin_of(&want)` killed by 7 rows) | r2 N-1 built |
| some keys seated, others at the other coin type | per-key `coin_odd_remedy` (+ `coin_rerun_alternative`), unchanged | §4 "keeps its own hint"; architect pre1013-sweep Row 8 ("the per-key hint … unchanged") |
| mixed causes, none seated | per-key bare "rerun with …", no lead | §4, unchanged (as above) |
| every off key at its own typed number's path | the plate lead, unchanged | §4 |
| `--hot-key` record at the other coin type, `create` | `hot_key_coin_remedy(coin_of(record))` | §5c (d), B2-MD1 (a) |
| same, `verify` parentage | `coin_remedy` | §5c (d), see I-1 and M-1 |
| record at a path that neither coin requires | plain text | §5c (d) |
| two records at one path | "both at" first | §5c (d) |
| lead text through `without_rerun` | untouched (the new texts hold no `coin_remedy` substring) | §7 `--network` |

**Item 10, `row_path_words`** (spec §7 *Its words* L31141-31176). The six
TRACE values pass, and a probe of the edge cases gave:

| Path (letters A-D) | Words | Spec |
|---|---|---|
| `D and ((1 and 1 of {A,B}) or C)` | `D and (1 of {A, B} or C)` | simplified first |
| `D and ((1 and A) or C)` | `D and (A or C)` | as above |
| `thresh(2, A, 1, 1)` | `anyone` | "needs nothing" |
| `thresh(3, A, B, 1)` | `2 of {A, B}` | k − m |
| `or(0, A)` | `nobody or A` | as the summary (batch 1 r1 M-1, Minor, unchanged) |
| `and(A, 0)` | `A and nobody` | `0` kept |
| `multi(1, A)` | `1 of {A}` | not "one key" by `Count`; true, not wrong data |

`literal_simplify` is `summary_simplify` minus its first arm, recursing into
itself, as Build impact (10) requires, and every rewrite preserves the
script's meaning. `count_words` and `shape_summary_paths` are unchanged.
`row_path_words`' only caller is `address --compromised`.

## Advice lens and "run what you print"

- Each new lead and hot-key branch is run by its row with the flags and
  paths taken out of the printed line (`s5_spans`, `s5_named_seat_paths`,
  `s5_named_hot_paths`). I confirmed this by reading the code and by the
  mutants: S5.M2 and S5.M3 change a printed flag clause, and the runs fail.
  The 32 B2 rows by exact name gave `32 tests run: 32 passed, 4338 skipped`,
  as the bookkeeping commit says.
- Rows that pin text without running it: `jf5_5_…`, `jf6_r6_3_…_keeps_the_lead`
  and `jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so`. The
  `p13s_*_runs` rows run the same texts. Nothing in the slice is pinned only.
- `verify`'s kept text, followed: I-1.

## Tests can fail (mutants, one at a time, rows by exact name, 19 rows: the slice's 8 B2 rows and the 11 existing tests items 8/10 touch or keep)

| Mutant | Failing rows (measured) |
|---|---|
| S5.M1 `create_coin_lead` `Some(0)`->`Some(7)` | jf5_5, coin_lead_text, coin_lead_runs, hot_key_coin1_runs |
| S5.M2 "a mainnet tip in"->"a tip in" | jf5_5, coin_lead_text, coin_lead_runs |
| S5.M3 drop "and that" (coin-1 tip) | jf5_5, jf6_r6_3, coin_lead_text, coin_lead_runs |
| S5.M4 `hot_key_coin_remedy` `Some(0)`->`Some(7)` | jf8_pr64_14_a_record…, hot_key_coin_text, hot_key_coin_runs |
| S5.M5 "again on it and rerun"->"again and rerun" | hot_key_coin1_text, hot_key_coin1_runs |
| S5.M6 `hotrun.rs:830` `true`->`false` | jf8_pr64_14_a_record…, hot_key_coin{,1}_{text,runs} |
| S5.M7 `coin_of(&r.path)`->`Some(1)` | jf8_pr64_14_a_record…, jf8_pr64_codec mainnet row, hot_key_coin_{text,runs} |
| S5.M8 `create_coin_lead(Some(1))` | jf5_5, coin_lead_text, coin_lead_runs, hot_key_coin1_runs |
| S4.M7 `literal_simplify` `k - m`->`k` | p13s_row_path_words, p13s_row_paths_literal_one |
| X2 (own) lead coin from `want` | 7 rows |
| X3 (own) `row_path_words` unsimplified | p13s_row_path_words, p13s_row_paths_literal_one |
| X4 (own) `parentage.rs:265` `true` | **none, whole suite 4336 passed** (M-1) |
| X1 (own) open-lock arm in `literal_simplify` | **none, whole suite 4336 passed** (M-2) |

Each plan mutant fails exactly the rows the plan's Kills column names. Every
run was reverted and the tree was clean after each. I found no vacuous
assertions in the slice's rows, and none of them skips when an input is
missing.

**B2 count row.** No gate checks it. Setting its P cell from 13 to 12
leaves `trace-quote-check.py` and `trace-runs-check.py` both at exit 0, and
no test or CI script reads "Counts per phase", as with every earlier phase
row. An independent count of TRACE's B2 rows gives P 13, O 18, A 1 = 32, 32
distinct tests and 32 B2-tagged rows in the file. The phase table's 45 rows
sum to 3,629 = D 125 + P 1,434 + W 144 + O 930 + F 257 + V 239 + A 500,
which is the Total row. Correct.

## Bookkeeping `3cbcef9c`

- FOLLOWUPS `mr-pre1013-sweep-importants` items (1)-(12) and
  `mr-batch-2-build-impact` (1)-(12) and (14) are closed by the right GREEN
  hashes; (13) stays open until landing. r262 M-6 and edits-r M-4 are closed
  with true claims; the §5c clause text is in the spec, line-wrapped.
- `mr-batch-2-runs-owed`: all 29 owed lines left at **RED** `4fed9fe5`, not
  at each GREEN. That is plan D3, and it was forced: the runs check fails a
  stale entry once the test exists. The closure lines name each row's home
  GREEN, where its run passes, which matches D3. Closing check:
  `grep -c '"test not found: p13s_'` = 0, and the build adds exactly the 13
  (P) rows' `runs nothing printed` lines (plus comments). Both TRACE checks
  pass: 0 new, 0 stale.
- TRACE's build paragraph hashes and counts are correct. The "B2 re-pinned
  test files" list (16) equals the existing `.rs` test files the build
  changed. Data files (`runs.json`, `kits.json`, snapshots) are left out,
  as W14S1's list does. No test function was deleted (only `p13s_items.rs`
  +31 and `b2_row_paths.rs` +1 changed count).

## Toolkit #118 (item 13)

- The lint as CI's `manual-mr` job runs it (the mr lines of
  `cli-subcommands.list`, `MR_BIN` the built `mr`, run from `docs/manual`)
  exits 0: markdownlint 0 errors, cspell 43 files 0 issues, lychee 0 errors,
  flag-coverage, glossary, index and root-shaped all OK.
- Checked programmatically, each quoted text equals the code's:
  - the coin-0 and coin-1 leads;
  - the closed heirs' one-heir and two-heir clauses;
  - the NOFP note;
  - `upgrade`'s KEY (filled `48'/1'/1'/2'`);
  - the move's step (2) (`{v}` filled);
  - item 9's two remedies (`NEW_ACCOUNT` and `unsearched`);
  - item 6's four lines;
  - AT4's whole template, with every placeholder substituted, equal to
    `chain_text::at4`'s format.
- No old text is left: "who mints the card again", "KEY its mk1 plate or
  the record", "every card in your/this kit as", AT4's old `--keys` clause
  and the old step (2) span each have 0 hits. The remaining "test network:
  rerun with …" hits are `verify`/plate set-aside texts, which are unchanged.
- The chapter quotes neither the `--hot-key` coin text nor the row-paths
  line, so items 8 (B2-MD1) and 10 need no edit there, and AT81 is not
  quoted either.
- No added line holds a backslash. The added `<…>` are inside code spans or
  `text` fences.
- Value names: `main` for `mr` and `mainnet` for `md`, as each `--help`
  prints them.

## Deferred minors in touched text

- `mr-spec-batch-1-k2-r1-deferred-minors` N-5 (doubled parentheses with a
  literal `1` in the row-paths line) is **now resolved by this build**. The
  probe gives "D and (1 of {A, B} or C)" and "D and (A or C)". It can be
  marked closed by `484ad878`.
- `mr-batch-1-r1-deferred-minors` M-1 (`sln:older`, "nobody or …"): the text
  is unchanged and the spec example keeps it. Stays Minor.
- `mr-fh-r1-coin-only-pointer`: the lead text changed and the pointer is
  still printed, harmlessly. Stays Minor.
- k2-r1 N-7, k2-r2 M-2/N-1/N-7 and batch-1 r3 N-2: the row-paths words are
  unchanged for those shapes. Unchanged grades.
- batch-2 spec r2 N-1: built and pinned (mutant X2 is killed).
- The author's re-grades (r1 M-2, fold-j1 r2 N-2, r4 M-3) are outside S3.
- None of these is now C or I.

## Outside batch 2 (settled, not counted)

- `create`'s per-key "rerun with `--network …`" in a mixed refusal and
  `coin_rerun_alternative` still carry no tip clause. They are the same
  class as ST-C11: followed with the old tip they meet the tip refusal,
  exit 1.
- By the likelihood test (2) this would be Important. I do not count it:
  the architect kept it explicitly (pre1013-sweep Row 8, "the per-key hint …
  unchanged") with ST-C11's tip measurement in hand.
- This differs from I-1, which is a failure the B2-MD1 answer did not
  measure. The controller may file it for mr-batch-3.
