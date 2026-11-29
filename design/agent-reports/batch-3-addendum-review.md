addendum: 0C/0I/0M/1N

# mr-batch-3 build addendum, short review (plan PR #120)

Reviewer: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-addendum-review.md`.
Worktree `/scratch/code/shibboleth/mr-plan-batch-3`, branch `plan/batch-3`, head `33d73bdd`.
Scope: `git diff 32fd43c6..33d73bdd`: plan §5 steps 6b and 6c, plan §3's new row, FOLLOWUPS `mr-batch-3-plan-r3-deferred-minors`, and `design/PLAN_build_batch-3-addendum.md`.

**The answer.** Yes, the addendum closes r3 I-1, and both changed checks run as printed:
- Step 6c's (ii) controls assert their absence on stderr only, and so does step 6b's pr54 `export` leg.
- That stderr-only absence holds today and holds after the build.
- A wrong build that prints the tip clause on stderr fails it. I measured this with a mutant.
- The whole-output reading fails on the correct head in both legs. So 6b's leg needed the same scope that r3 gave 6c.

The 6b scope note agrees with TRACE's Rule cell read as written. It carries one wording risk, graded Nit (N-1).

**Fold accounting.** The fix commit is `33d73bdd` (Opus, in the coordinator session; the commit does not record the effort). N-1 is about text in that commit. No finding is about earlier text.

## Measured

**Setup.**
- The installed `mr` reports `mr 0.1.0-dev (dd7cf5c7)`.
- `git diff --stat dd7cf5c7 33d73bdd -- crates/ Cargo.lock vendor/` is empty, so the installed `mr` is the head's code.
- I dumped the fixtures with a probe test in a scratch worktree at `33d73bdd`, with its own target:
  - COIN0: `pr54_build::coin0("wsh(multi(2,@0,@1,@2))")` (digest `6761350e`).
  - pr54's second card: `coin0("wsh(multi(1,@0,@1,@2))")` (digest `1cdd91e0`).
  - The seeds: `SeedSpec::tag(i, m11_common::TAG)`, i 0 to 2 (D1).

The bare warning W is "warning: this card's origin paths carry coin type 0' (mainnet), but --network is signet: the card is read on signet, as given; if the wallet is on mainnet, rerun with `--network main`". Each stream was captured to its own file.

| Run (`mr export <COIN0> --network signet --seeds <seeds>` plus) | exit | stdout "--height" | stderr "--height" | stderr, whole |
|---|---|---|---|---|
| 6c (i): `--height 323000 --time 1793000000` | 0 | 1 | 0 | 1 line: W (the RED, as printed) |
| 6c (ii): `--epochs 0..0` in place of the tip | 0 | 1 | 0 | 1 line: W |
| 6c (ii): neither | 0 | 1 | 0 | 1 line: W |
| pr54, two cards: `--card <B> --epochs 0..0` | 0 | 2 | 0 | 2 lines: "warning: card 1 [6761350e]: …" and "warning: card 2 [1cdd91e0]: …", each W's text, each ending "rerun with `--network main`" |
| pr54, one card: `--epochs 0..0` | 0 | 1 | 0 | 1 line: W, untagged |
| 6c (i)'s rerun: `--network main --height 972000 --time 1793000000` (no `--network signet`) | 0 | 1 | 0 | no "origin paths carry coin type"; stdout L2 "network: main, coin type 0" |
| `mr verify <COIN0> --network signet` | 0 | 0 | 0 | 1 line: W |

**Where the stdout hits come from.**
- Every stdout hit is the heir file's line, `mr member <COIN0's strings> --network signet --for-spend --epoch EPOCH --slot SLOT --height HEIGHT --time TIME --seeds "GIVEN_SEED_1,GIVEN_SEED_2,GIVEN_SEED_3"`. The two-card run has one per card. The line comes from `crates/mr-codec/src/app/export.rs:2426`, as the addendum cites.
- In the batch-3 spec diff (`git diff dd7cf5c7 532a6354 -- design/SPEC_refugium_mr1.md`), no added or removed line mentions `HEIGHT`, the spend line or the heir file. So the line holds after the build, as the addendum says.

**Narrowing to stderr loses no detection.** In the (ii) runs and the pr54 runs, stdout holds "origin paths carry coin type" 0 times, "rerun with" 0 times and "mainnet tip" 0 times. In these runs, stdout has no site that a tip form could reach.

### The assertions as a builder writes them, on the head and on a mutant

I wrote six probe tests with the house helpers (`m11_common::{mr, args, err, code, lacks}`). They ran on a build of the head, then on a mutant. Both ran with the scratch target, and the tests were then removed.

| Assertion | head | mutant |
|---|---|---|
| 6c (ii), both runs: exit 0, `!err(&o).contains("--height")` (stderr only) | PASS | FAIL |
| 6c (ii), both runs: W once on stderr, as a whole line | PASS | FAIL |
| 6c (ii), both runs: whole-output `lacks(&o, "--height")` | FAIL (r3 I-1, reproduced) | FAIL |
| pr54, both runs: exit 0, stderr-only absence | PASS | FAIL |
| pr54, both runs: the tagged lines (two cards) or untagged line (one card) once each, ending "rerun with `--network main`" | PASS | FAIL |
| pr54, both runs: whole-output `lacks(&o, "--height")` | FAIL | FAIL |

**The mutant.** In `crates/mr-codec/src/card.rs`, `Warning::CoinType`'s coin-0 rerun text "`--network main`" became "`--network main` and a mainnet tip in `--height` and `--time`". That puts the tip clause on stderr in every run, which is "export always tip".

**Its streams.**
- stderr "--height": 1 in each 6c (ii) run, and 2 in pr54's two-card run.
- stdout: unchanged.

**What it shows.**
- The stderr-only absence test fails on its own: "stderr holds --height: warning: this card's … rerun with `--network main` and a mainnet tip in `--height` and `--time`".
- So the narrowed assertion still fails a false PASS. The (ii) row's whole-line check fails the mutant independently.

### The rest of the changed text

- **The addendum's "Other absence assertions, checked".** I searched the plan for `no "--height"`, `lacking "--height"` and `without "--height"`, across line wraps. It finds L552 (step 5, HP), L581 (6b, XM's `verify`), L595 (6b, the new text), L641 (`bare_verbs`), L668 (6c, the new text) and L700 (`export_mixed`). That is exactly the set the addendum names.
- **The addendum's `verify` claim.**
  - Measured on COIN0: `verify` prints 0 "--height" in either stream.
  - `crates/mr-codec/src/app/verify.rs` and `app/verify/` hold 0 "--height" texts.
  - The one tip-form text in `plates.rs`, `hot_key_coin_remedy`, is `create`'s; its doc says `verify` keeps `coin_remedy`.
- **FOLLOWUPS and §3.**
  - The FOLLOWUPS entry quotes r3 M-1's title exactly, and its counts and persist sha match r3.
  - The §3 row matches the FOLLOWUPS entry.
- **Gate.** Steps 11 and 12 read the plan, so the addendum must pass them again. I ran `GATE_STEPS=1,9,11,12` at `33d73bdd` in a clean scratch worktree, with its own target and log dir:
  - PASS 1.
  - PASS 9: 0 new, 191 allowlisted.
  - PASS 11: 146 entries.
  - PASS 12: 17 TRACE B3 rows; 87 «…» quotes, 87 found.
  - "RESULT: PASS", rc 0. These match r3's counts.

## Nit

### N-1 [addendum] 6b's stderr scope is stated in the plan, not in TRACE's binding Rule cell

- **Location.** Plan §5 step 6b, `b3_rerun_tip_coin_warning_text`, L594-597. Against TRACE L7573's Rule: "`mr verify <COIN0> --network signet` and `mr export` (`pr54_export_coin_type_warning_tagged_per_card`'s run): today's warning, ending "rerun with `--network main`", lacking "--height"".
- **Whether it confuses a builder.**
  - Read as written, TRACE's two participles modify "today's warning". So the absence is the warning line's, which is what the plan now says. The two texts agree.
  - The risk is a builder who builds this TRACE row from TRACE alone. The plan's §5 preamble makes a TRACE row's Rule cell binding, and the house `lacks` checks both streams.
  - That builder's assertion fails at GREEN 6b. I measured this on the head: the whole-output assertion fails on pr54's runs.
  - Under §9 bullet 1 they look at the plan's row. That row names TRACE's phrase and gives the reading.
  - No gate reads a Rule cell's absence wording. `trace-runs-check.py` reads Test cells and the tests' code; the quote checks read «…» and Quote cells.
  - So it cannot produce a wrong build or a false PASS. At worst it costs one rerun.
- **Why Nit, not Minor.** It fails closed. No printed command fails as printed. The plan's own sentence on that row pre-answers it, so it costs a builder something only if they skip that sentence.
- **Fix text (optional; RULES: FOLLOWUPS, not this build).** When TRACE L7573 is next edited, the Rule's export leg could read "today's warning, ending "rerun with `--network main`", lacking "--height" on stderr (stdout holds it in the heir file's line)". RED 6b already edits TRACE's COIN0 line (D1), but the plan does not authorise this edit, so it stays a follow-up.

## Concerns (ungraded)

- No scope creep: the addendum answers r3 I-1 and files r3 M-1, and does nothing else.

## Scratch

- I made the scratch worktree with `git worktree add --detach` at `33d73bdd`, under `/scratch/cache/batch3-addendum-review/`. It held the probe tests, a `pub(crate)` on `pr54_build::coin0` and the mutant.
- I restored it to a clean head before the gate run. Then I removed it (`git worktree remove`), and removed its target and logs (`rm -r --`).
- I did not use `/scratch/cache/batch-3-plan-target`.
- I edited nothing tracked in `/scratch/code/shibboleth/mr-plan-batch-3` (`git status --short` is empty apart from this report). This report is uncommitted.
