# REVIEW mr1 r97: fold of the owner's Q42 lead-command ruling

Scope: uncommitted diff of `design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` (base `origin/master` `da981737`),
folding the owner's 2026-10-04 15:04 UTC decision-card pick "Lead with
sendall" on "Which command should the sweep recipe's step 3 lead
with?". Line numbers are those of the working tree. The spec was not
edited.

Critical / Important / Minor / Nit: 0 / 0 / 1 / 4

## Checks

1. **§7a printed passage (12666-12674).** Says what was ruled: the
   printed step (3) leads in prose with `sendall`, then names
   `walletcreatefundedpsbt` as "the manual alternative" (the card's
   words). Grammatical. Every fact of the old text survives: "the
   simpler no-change sweep", the per-path ready command with `inputs`,
   "the only spend it prints as a command", every UTXO an input,
   `"add_inputs": false`, `"subtractFeeFromOutputs": [0]`, a
   `"fee_rate"`, the lock fields passed explicitly, "Core defaults
   `locktime` to 0". "which of the two should lead is open" is gone.
   The provenance names the owner, the time, §9 Q42 and the build gap.
2. **§9 Q42 (13500-13515)** is closed, in the "(Closed, owner <date>:
   **...**; ...)" form of Q40 and Q41, with both halves bolded, and
   the second half's history accurate (card after the 14:47 fee-rate
   ruling, 15:04 pick, `walletcreatefundedpsbt` following as the
   manual alternative, a build change). The new status entry
   (3282-3295) quotes the card's question and option verbatim, claims
   nothing beyond the pick, and correctly supersedes the 14:47 rulings
   entry's "stays open (*default*: as built)" (3267-3268). **Build
   claim verified**: `git fetch origin claude/project-thread-o0042a`
   gives FETCH_HEAD = `91a1ec2ca01e…`, so `91a1ec2` is the head itself;
   `crates/mr-codec/src/handout.rs` at 822-830 opens "(3) build the
   spend with `walletcreatefundedpsbt`, every UTXO of the member an
   input ..." and only then "`sendall` is a simpler no-change sweep,
   one command per path below". The quoted "(3) build the spend with
   `walletcreatefundedpsbt`" is exact; the claimed build change and
   the manual lockstep are right. (Aside, not this fold's: that prose
   still names no `fee_rate` for `walletcreatefundedpsbt`, the 14:47
   entry's open build change, which this entry correctly does not
   restate.)
3. **No stale "open" text.** Grep for Q42, "which of the two",
   "which command", "leads with", "still open", "stays open": the only
   remaining "open" wording is the 14:47 rulings entry (3267-3268),
   which the new entry names as superseded. The E50 to E52 entry
   (3182-3184, "its fee rate is open (§7a, §9 Q42)"; 3235-3238, Build
   impact (9)) says nothing about which command leads, only the fee
   rate, and the 14:47 entry already supersedes it; no further naming
   is needed. Nothing else says the printed prose leads with
   `walletcreatefundedpsbt` except the new entry's description of the
   build at `91a1ec2`, which is correct.
4. **General vs printed recipe.** See M-1.
5. **Wraps and prefixes.** Every new line is within 72 columns and
   carries `> ` (status entry), two-space (§7a) or four-space (§9)
   indent. Ragged lines and one doubled blank `>` line: N-1, N-2.
   No model names in the diff.

## Findings

### M-1 (Minor) §7a now gives two opposite orders in one bullet, unexplained

12591-12596 (general recipe, step (3)) still leads with "Build the
spend with `walletcreatefundedpsbt`" and mentions `sendall` as "a
simpler no-change sweep" afterwards (12617-12619); 12666-12670, in the
same "Sweep on stock Core" bullet, now says the printed step (3)
leads with `sendall`. The status entry (3288-3289) says the general
recipe "is not the printed one and is unchanged", which is accurate
(the card's context was "the stock-Core sweep recipe that mr prints")
but lives only in the status section, and nothing marks keeping the
general order as the spec thread's own scoping rather than the
owner's. A reader of §7a alone meets two orders a few lines apart
with no reason given. The general order is defensible (its lock-field
sub-bullets are written for `walletcreatefundedpsbt`), so no reorder
is needed. **Fix**: in 12666, add a short clause such as "The printed
step (3), unlike the general recipe above, whose lock-field detail is
written for `walletcreatefundedpsbt`, leads, in prose, with
`sendall`, ..."; and in the status entry write "§7a's general spend
recipe, not the printed one and not asked, keeps its order
(*default*)."

### N-1 (Nit) Doubled blank `>` line before the new entry

3280-3281 are two consecutive `>` lines, the only such pair in the
file; the convention (r96) is one blank `>` line between entries.
**Fix**: delete one.

### N-2 (Nit) Ragged wraps

3290-3295: 59, 60, **23**, 67, 25 columns ("> `sendall`, then names").
12675: 38 columns ("  `sendall` needs Core v24, below this"), left by
the reflow above it. **Fix**: refill 3290-3295 (e.g. "... leads with
`sendall`, then names `walletcreatefundedpsbt`: a build change, with
the toolkit manual `45-mr.md` in lockstep.") and join 12675 with
12676.

### N-3 (Nit) "a build change, status" and stacked parentheticals

12672-12674: "... to 0) (owner, 2026-10-04 15:04 UTC, §9 Q42; a build
change, status, since the build ...)". Two parentheticals abut, and "a
build change, status" is the only use of that form; elsewhere the
spec writes "a build change (status)". **Fix**: e.g. "... since Core
defaults `locktime` to 0; owner, 2026-10-04 15:04 UTC, §9 Q42). The
build at `91a1ec2` still leads with `walletcreatefundedpsbt`: a build
change (status)."

### N-4 (Nit) Build impact's tense

3290-3294: "the printed step (3) prose (... which at `91a1ec2` opens
...) leads with `sendall`" reads as a statement about the build.
**Fix**: "is to lead with `sendall`" or "should lead with". Also,
once folded, give the entry's heading the review record the
preceding entry carries ("reviewed at r97", with counts), if that
convention is kept.
