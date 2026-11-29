# Spec PR 89: fold of review r2 M-1 (author report)

Branch `spec/batch-1-k2-summary`, `de66b446` to `6073eca7` (pushed). PR 89 is
still a draft with no auto-merge armed. Owner ruling (2026-10-13): "Fold m1."
Only M-1 is folded. M-2, M-3 and the Nits are untouched.

## What changed (design/PLAN_build_batch-1.md only)

- Edit P17, `b1_address_compromised_row_paths_braces`: an eighth case,
  `("wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))", "off keep\n", "B,D,hot,E,F", "path 1: 2 of {B, (D and E), F}")`.
  The array is now `[…; 8]`, and the comment says eight lines.
- §9.2 row-paths table: a new line. Before is `path 1: 2 of (B, D E, F)`,
  measured at RED. After is `path 1: 2 of {B, (D and E), F}`.
- §9.4 step J1: the eighth entry is added to the RED `left:`/`right:` lists.
- P24's TRACE description says "eight two-shape cards …" and quotes the new
  card, with its seat map, its before value and "spec PR 89 review r2 M-1".
- Two more "seven" counts became false once the eighth case was added, so I
  changed them to "eight": the §9.2 intro ("eight two-shape cards made by …")
  and the J1 RED commit message ("eight cards, one list"). Nothing else
  changed.
- Not changed: §9.3 (3)'s guard paragraph. It names the row-paths row's
  fourth line as the pin for the compound-member rule, and that is still true.
  It does not mention the new `and`-member pin or the r2 mutant. That is left
  for r3 to judge.

## Proof (a scratch merge of this fold into `build/batch-1` `fada29c5`, steps P and Q applied; toolchain 1.85.0, clippy 0.1.85)

The scratch worktree was `/scratch/code/shibboleth/mr-spec-batch-1-k2-m1gate`,
which is not under /tmp. It has been removed. The merged tree is
`165ce40d`, the same tree as the commit `6073eca7`.

- **RED** (step P only): `10 tests run: 0 passed, 10 failed`; the ten rows
  FAIL. The 36 `row`/`left:`/`right:` lines equal step J1's expected list
  exactly (36 = 36, machine-compared). The new eighth `left:` entry is
  `path 1: 2 of (B, D E, F)`.
- **Mutant** (r2's: `count_words` `Count::Thresh` parts `Within::List` ->
  `Within::And`, handout.rs L1316): B1 rows `20 tests run: 19 passed, 1
  failed`. Only `b1_address_compromised_row_paths_braces` fails, and only
  its eighth line differs: got
  `this row leaves these paths: path 1: 2 of {B, D and E, F}; funds here pass to whoever can satisfy one of them`.
- **Real code**: the eighth line prints `path 1: 2 of {B, (D and E), F}`, and
  the row passes.
- **Gate**:
  - nextest: `3738 tests run: 3738 passed, 31 skipped`
  - rows by exact name: `20 tests run: 20 passed, 3749 skipped`, out of 20
    B1 rows in TRACE (a match)
  - `cargo test --doc`: ok
  - fmt: clean
  - clippy `-D warnings`: clean
  - vendor-freshness: OK
  - trace-quote-check:
    `3676 rows … 3055 quote spec text … 0 new, 189 allowlisted; 0 stale … 0 unparsed`;
    its tests: OK. On this branch alone: `3656 rows … 0 new … 0 stale`.
  - regtest: `31 tests run: 31 passed, 0 skipped`, run with Core v31.1.0 from
    the plan's J3 path
    (`/nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin`).
    `/scratch/cache` has no bitcoind (it holds only `ci-tools` and
    `sccache`).

## Open question: rustdoc is red, but not because of M-1

`RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
--document-private-items --all-features` is CI's `doc` job. On the scratch
merge it exits 101.

- **The base is already red.** `fada29c5` alone fails with 9 errors. CI run
  38331236635 on that head shows the `cargo doc` job as `failure`. The errors:
  - handout.rs L1354 and L1355: `shape <k> (id <x>) … (<e>, <s>): <path>`,
    read as unclosed HTML tags;
  - L1378: an intra-doc link from public `shape_summary_paths` to the private
    `summary_simplify`.
- **§9 edit Q adds 7 errors.** Its doc comments use `"<k> of"` and `<m>`
  unescaped, at merged handout.rs L1517, 1552, 1564, 1598 and 1599 (three on
  L1599).
- **The plan's gates miss it.** The J3 phase-close gate does not run rustdoc,
  so a build that follows the plan exactly ends with CI's doc job still red,
  and with more errors than before.
- **Whose fix is it?** It is outside M-1, so I did not fold it. The base part
  belongs to build PR 86. The Q part is in this PR's plan text: the fix is to
  escape `\<k\>` and `\<m\>`, or backtick them, in Q's doc comments, and to
  add rustdoc to J3. Which PR takes each part is for the controller and owner
  to decide.

C / I / M / N: n/a (author fold report, not a review)
