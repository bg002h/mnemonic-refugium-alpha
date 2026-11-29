# Spec PR 89 review r3: the two folds (r2 M-1, rustdoc)

Scope: `git diff de66b446 b85a84d6 -- design/PLAN_build_batch-1.md` only:
6073eca7 (r2 M-1, eighth case in edit P17) and b85a84d6 (step J0a, edits
D1/D2, Q2/Q3 backticks, J3 rustdoc gate). Branch
`spec/batch-1-k2-summary`, head 1e48f2eb. Both folds were authored at high
effort. Verdict: **0 Critical, 0 Important.** Neither fold introduces a
blocking defect. Each does what it claims.

## What I checked independently (beyond the author's report)

- **CI citation.** `gh run view 38331236635`: head SHA `fada29c5…`, job
  `cargo doc` failed. The failed log has exactly seven `-->` sites, all in
  `crates/mr-codec/src/handout.rs`: 1354:66, 1355:5, 1355:29, 1355:34,
  1355:40 and 1355:48 (the six placeholders `<k> <x> <e> <s> <path> <path>`,
  which matches "six … five names"), plus 1378:8 (the private link). This
  matches §9.3 (8), J0a's prose and §9.7.
- **"CI's exact command".** `.github/workflows/ci.yml` L154-164 runs
  `RUSTDOCFLAGS: "-D warnings"` with `dtolnay/rust-toolchain@1.85.0` and
  `cargo doc --locked --workspace --no-deps --document-private-items
  --all-features`. That is byte-identical to J0a L3703 and J3 L3861, and
  it uses the plan's toolchain. ci.yml is unchanged between fada29c5 and
  HEAD.
- **Edit ordering.** I extracted `fada29c5` into a scratch tree, then ran
  `plan-edits.py --check` for D, P and Q (all apply, with output lines
  exactly as J0 expects). I then applied D, P and Q **in sequence**:
  `applied 2 … D`, `applied 27 … P`, `applied 4 … Q`. No Q find block
  overlaps D's text, so J0's Q `--check`, which runs before D, is not
  misleading.
- **No placeholder left bare after D+P+Q.** I scanned the `///` lines of
  the resulting `handout.rs` for `<[A-Za-z/]` outside backticks. The only
  hits are pre-existing lines that already pass rustdoc (L358
  `<now|after …>`, and the escaped `\<…\>` at L921, 1322-1323 and 1713).
  Every `"<k> of"` in Q's doc lines is backticked (L1517, 1553, 1564,
  1598-1599). §9.3 (8) says Q2 and Q3 are the edits that carry them, and
  that is correct.
- **D1/D2 meaning.** D1 keeps the same sentence and puts the quoted format
  string in a code span. D2 drops only the link brackets. Rendered
  meaning is unchanged; D1 replaces 7 lines with 7 and D2 replaces 1 with
  1, so no handout.rs line number shifts. `3e9e2be7` exists and is on
  `origin/build/batch-1` (the same kind of fix, in `rootrun.rs`).
- **Can the checks fail?** At J0a, without D, rustdoc exits 101 (this
  matches CI). With `-D warnings`, any rustdoc warning becomes an error
  and a non-zero exit. The `grep -c '^(warning|error)'` is a second
  guard: a local file is uncoloured, so `^error` matches. J3's check is
  the same command, and its table row plus "Any other count or exit: stop
  and ask" gate it before the close commit. Both can fail.
- **Cross-section counts agree.**
  - The §9.2 table has 8 rows.
  - The P17 array is `; 8]`, and its comment says "eight lines … all
    eight".
  - P24 says "eight two-shape cards" and names the eighth card's template
    and seat map.
  - The J1 expected block has 36 lines, and its eighth left/right entries
    match §9.2.
  - The RED commit says "eight cards".
  - nextest stays at 3738, which is right: a case was added but no new
    test function.
  - B1 stays at 20 rows and the Total at 3,051 to 3,054.
  - J5 asks for "five commit hashes (J0a, RED, GREEN, close, FOLLOWUPS)".
    That is right, and J3's `HEAD~1` still names RED because J0a comes
    before it.
  - §9.6 has a new J0a bullet. §9.7's re-run lists "D 2, P 27, Q 4, U 3,
    W 1, V 1".
- **Stale counts.** I grepped §9 and its U/W edit blocks for
  `seven|eight|cards|commit`. The remaining "seven" phrases all refer to
  the seven earlier *tests* (L3490, 3807, U1 L4995/5001), so they are
  correct. The spec carries no card count.
- **The eighth case's coverage claim.** Under the r2 mutant (Thresh members
  as `Within::And`) the `and` member loses its parentheses. Under the
  mutant that uses `Within::Or`, the `and` member keeps them (And within
  Or), but the fourth line's `or` member loses its own. So the fourth and
  eighth lines together now pin `count_words`' choice of `Within` for
  Thresh members in both directions.
- **Advice lens.** Neither fold adds or changes any user-facing advice
  text: D1, D2, Q2 and Q3 change developer doc comments only. Nothing to
  follow.

## Critical

None.

## Important

None.

## Minor

- **M-1 (from b85a84d6).** `design/PLAN_build_batch-1.md` L3700-3708: the
  J0a block runs the rustdoc gate and then commits in the same block, with
  `git add` and `git commit -F target/gate/k2-rustdoc-msg.txt`. The commit
  message hard-codes `… --all-features: exit 0` (L3724).
  - **Failure.** Suppose the master merge brings a new bare `<word>`, so
    rustdoc exits 101. A literal run of the block still makes the commit,
    and its message certifies an exit 0 that did not happen. Only then
    does "Any other result: stop and ask" trigger. The commit is local and
    nothing is pushed, so this fails safe, but it leaves a false gate
    claim in history for Brian to unwind.
  - **Contrast.** J1, J2 and J3 each split check from commit.
  - **Fix.** Split J0a like J1. Block 1 is the plan-edits, fmt, cargo doc
    and grep lines. Then the "Expected" paragraph. Then: "Write
    `target/gate/k2-rustdoc-msg.txt` as below, then run:" followed by
    block 2 (`git add …`, `git status --short`, `git commit -F …`).
- **M-2 (from 6073eca7).** L3595-3606: §9.3 (3) "Guards" was not updated
  for the new case.
  - It still lists the compound-member pins as "codec rows 10, 14, 15 and
    17, the row-paths row's fourth line and
    `b1_address_shape_summary_open_thresh`". The eighth line is also such
    a pin (an `and` member).
  - It does not record the eighth line's own guard, the r2 M-1 mutant
    (`count_words`' `Thresh` parts as `Within::And`, which fails only the
    eighth line with `path 1: 2 of {B, D and E, F}`). That guard appears
    only in §9.7's re-run bullet (L5198-5200).
  - **Fix.** Append to §9.3 (3): "the row-paths row's eighth line
    (`2 of {B, (D and E), F}`) pins an `and` member on the row-paths line;
    measured, it alone fails under review r2 M-1's mutation (`count_words`'
    `Thresh` parts as `Within::And`: `2 of {B, D and E, F}`)". Then add
    "and eighth" after "fourth" in the compound-member sentence.
- **M-3 (pre-existing, same class as M-1, out of scope).** In the J4
  toolkit block (L3921-3938), `root-shaped.sh`, markdownlint, cspell and
  lychee run in the same block as `git commit` and
  `git push origin build/mr-batch-1-manual`. A lint failure is pushed
  before it can be judged. The fix is the same as M-1: split the block.

## Nit

- **N-1 (from b85a84d6).** L5143-5144: §9.7's 2026-10-12 bullet still
  reads "the five `--check` runs as §9.4 says (P 27, …)", but §9.4 now
  has six. Reword it to "as §9.4 then said".
- **N-2 (from b85a84d6).** Q3's rewrap (edit block around L4923) leaves
  one doc line at 84 columns: `handout.rs` L1565 after D+P+Q, "/// braces
  instead, and an `and` within an `and` or an `or` within an `or` reads
  one". It is the only `///` line over 80 in the file. Move "reads one"
  to the next line.

0 / 0 / 3 / 2
