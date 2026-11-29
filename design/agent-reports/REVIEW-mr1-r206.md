# REVIEW-mr1-r206: build readings of PRs 45 and 47, Q1 to Q19

Scope: `git diff fc676815 HEAD -- design/SPEC_refugium_mr1.md` (commit
5ac8b7f5), the status entry "Build readings of PRs 45 and 47, Q1 to Q19"
(L5217-L5319) and its edits to §5c, §7 `create`, §7 `verify`, §7 "Input
and output" and the PR 45 status entry. I checked it against the build
at `origin/claude/project-thread-o0042a` (c9bca3e1): the TRACE section
"Spec PR 45/47 build log", `design/agent-reports/whole-diff-mr-pr45-r1.md`,
`crates/mr-cli/src/verify/parentage.rs`, `crates/mr-codec/src/hotrecord.rs`,
`crates/mr-codec/src/history.rs` and `crates/mr-cli/tests/pr45_build.rs`.

Counts: 0 / 2 / 5 / 4

## Where the retired refusal came from (Q1)

The refusal of `--hot-parent-passphrase yes` began as r174 I-4. r175 M-7
then offered two fixes: either the record flags ship with the prompt, or
`create` refuses `yes` until the prompt exists. The second fix was folded
as *default*. The PR 45 status entry says "All *default* except item (5),
which the owner ruled", and item (5) is the sharing form. The
silo memory (`/tmp/claude/memory/team/silo/*`) has no owner ruling on
passphrased parents. So retiring the refusal overrides **no owner
ruling**, and this is not an Important finding on that ground.

## Readings checked

| Q | Claim in the fold | Build / source | Verdict |
|---|---|---|---|
| 1 | Parentage form takes seed L's passphrase; refusal retired; gloss names the flag | parentage.rs takes no passphrase today (build change, Build impact (1)) | Sound end to end at the sitting's steps (1), (2) and (5) and for the second answer of a no-seat parent. The checklist contradicts the new refusal (I-2) |
| 2 | `--hot-record` beside `--digest`/`--set-id` exit 2, already listed | L13693 list | OK |
| 3 | `--keys` value by `@j=`, else the one unbound value at an unshared path | `given_key` | Matches |
| 4 | "…, master fingerprint <fp> and four accounts match; …" | parentage.rs L495 | Matches |
| 5 | Kit-notes line for any parent that fills no seat | `fills_seat` | Matches |
| 6 | Only own-card "no" prints at the sitting | `r.lines(prints)` from `own_card_questions` | Matches; not pinned (I-1) |
| 7 | `upgrade` tails follow `--against` | as built | OK |
| 8 | Check (h) after the own-card questions and before the plan, in the step (3) lead | `check_letter(...).map_err(refused)` | Matches |
| 9 | Two texts, both wrapped in the step (3) lead | parentage.rs L403, L440, both `refused(...)` | Matches verbatim; not pinned (I-1) |
| 10 | "this card has no child entry: …" | parentage.rs L135 | Matches verbatim; not pinned (I-1) |
| 11 | `--against MD1_CARD` only for `upgrade --hot` | as built | OK |
| 12 | Sharing-form "not counted" refusal before the missing-history refusal | history.rs L1181; review r1 agreed | OK |
| 13 | "Retired: no change" | Build reading 13 (V at typed @0) is still built so; review r1 M-2 disagreed | M-2 |
| 14 | M15 vectors = bacon B creator, zebra P heir, signet | Build reading 14 | Matches; the edit to the historical entry is acceptable (N-3) |
| 15 | Library API; no spec text | as built | OK |
| 16 | "newest hot child" line, as built | history.rs L1822 | OK |
| 17 | (d), (e), tried-child texts; (g) "by key"; SIBLING_CARDS omitted | hotrecord.rs L160, L166, L245, L253, L294, L518-523; hotrun.rs | All quotes match verbatim. Only (d) "path the record does not use", (e) and the SIBLING_CARDS omission are pinned (I-1) |
| 18 | "seat @<j>" in record-run texts is a build change under E47 | E47 (L2554, L7224): every `create` line that names a stored seat carries " (typed @j)" when j ≠ i | Correct, and its scope is right: `create` only, with `upgrade` and `verify` unchanged |
| 19 | `--sibling-keys` without `--hot-record` is exit 2 | verify.rs L72 has no `requires`; Build impact (19) names the change and a test | OK |

Style: every added line is at most 74 characters (counted in characters).
No added text uses a gendered pronoun. No added blockquote line starts
with a list marker. Backticks pair within each paragraph, and some code
spans run across a line break. The new placeholder PASSPHRASE is in
capitals. "No wire change." is present.

## Important

**I-1. Build impact (2)-(17) claims the texts are "already pinned in
`pr45_build.rs`", which is false for most of the new texts (L5306-5307).**
Several texts in `crates/*/tests/` at c9bca3e1 have no test row at all.
In `pr45_build.rs` and in every other test file:
- Q9: "`--hot-on` names child …, not this card's child entry …" and "the
  search passes over child …, whose letter is not free on this card"
  have no row.
- Q10: "this card has no child entry: the parentage form checks the hot
  child a card names" has no row.
- Q17 check (d): "`--hot-key` records <a> and <b> are both at <path>"
  has no row. The "both at" hits are other texts in sibling.rs.
- Q17: "tried child <L′>/<len′>/<j> is not seed <L>'s: …" and "… is the
  hot child <len>/<i>: give each child once" have no row.
- Q17 (g): "… by key: …" has no row. pr45_build.rs L453 pins only "by
  fingerprint".
- Q6: no row checks that the sitting prints no skip, hint or floor
  print.

Only (d)'s "path the record does not use" (L640, L2381), (e)'s
fingerprint text, the Q4 pass line, the Q5 kit line, the Q12 "not
counted" refusal and the SIBLING_CARDS-less gloss (L713) are pinned.

Fix (Build impact): replace "(2) to (17): none, as built, their texts
already pinned in `pr45_build.rs`" with:
"(2) to (17): no behaviour change; tests pinning the adopted texts not
yet pinned: check (d)'s two records at one path, *Tried children*'s
tried child of another seed and the one equal to the hot child, check
(g)'s "by key" refusal (a given card with a hot seat and no Fingerprints
TLV entry there), the no-child-entry refusal, and the sitting printing
no skip or hint print; the two texts of item 9, unreachable from a card
the mint made, in a library or unit test".

**I-2. The parentage form's seed list and the checklist gloss contradict
the new refusal's remedy (L15960-15961, L15171-15172, the refusal at
L15968-15972; the author's doubt).**
- §7 `verify` says the form takes "seed L with every other seed the
  creator's role lists".
- The gloss says "SEEDS_YOU_HOLD seed <L> and every other seed your role
  lists".
- The new refusal says "give a seed that has a passphrase by its seat's
  plate or record in `--keys`, not in `--seeds`".

So a creator whose role lists a co-signer seed with its own passphrase
is told to put that seed in SEEDS_YOU_HOLD. If they then give its
`--passphrase`, they are refused (exit 1). If they leave the passphrase
out, `mr` derives the seed without it, the result matches no seat, and
nothing names the error. The remedy exists only in the refusal text. The
checklist does not give it in advance. (§7 `create`'s per-seed line at
L12978, "leave seed <n> out of `--seeds` in every `mr verify` run
above", does not reach the parentage step either: that step is printed
in "The closing checklist" list, and that line does not name it.)

Fix:
- L15960: "and seed L with every other seed the creator's role lists
  that has no passphrase of its own (one that has is given by its seat's
  plate or record in `--keys`)".
- L15171-15172: "SEEDS_YOU_HOLD seed <L> and every other seed your role
  lists that has no passphrase of its own (give such a seed's seat by its
  plate or record among the KEY values)".

## Minor

**M-1. `--passphrase` on `verify`'s card form and seat-lines form is
unspecified (Build impact (1), L5292-5296; §7 "Input and output",
L13691-13701).**
The build will add `--passphrase` to `verify`'s parser for the
parentage form. The card form's synopsis (L15648) and the seat-lines
form's synopsis (L15865) carry no `--passphrase`, and FOLLOWUPS
`mr-m11-passphrase-prompt` keeps them waiting. Nothing says what
`verify --passphrase …` without `--hot-record` does. A silently ignored
flag would read as "passphrase checked".

Fix: add `--passphrase` to the parentage form's flag errors on the
usage-error list ("…, `--sibling-keys`, `--passphrase` (build readings
of PRs 45 and 47, items 1 and 19), …") until the card form takes it. In
Build impact (1), add "`requires = "hot_record"` on `--passphrase`
(test: `--passphrase` without `--hot-record`, exit 2)".

**M-2. "(13) Retired: no change." gives no reason, and the build still
differs from the spec's vector (L5269).**
Build reading 13 (TRACE, PR 45/47 log) says V of the §5c `--hot-on`
record vector is built at typed @0, round 1. The spec (L11832) says
`--hot @1`, and the build's review r1 M-2 disagreed with the reading.
`pr45_hot_on_record_vector_s_then_v` at c9bca3e1 still builds V with
`oh_hot_seeds` (hot @0).

Fix: "(13) Retired by the build thread: the vector's V is built with
`--hot @1` as written (review r1 M-2); no spec change". Add to Build
impact: "(13) `pr45_hot_on_record_vector_s_then_v` builds V with `--hot
@1`". If v2 retired the reading for another reason, give that reason
instead.

**M-3. §9 Q43's "Folded" list still names the retired refusal
(L18961-18962).**
It reads "the refusal of a passphrased parent while `verify` takes no
passphrase". Fix: "seed L's passphrase at the sitting (the mint's
refusal of a passphrased parent retired, build readings of PRs 45 and
47, item 1)".

**M-4. The new gloss sends the passphrase to the command line, which
the spec's own secrecy rule steers away from (L15176-15180; §7 "Input
and output", L13830-13833: "the passphrase prompt (§5c), read from the
terminal, keeps a passphrase out of [the argv]").**
The reason given is a build gap ("the per-seed prompt of §5c is a build
gap"), but `mr` prints this gloss into every record-run checklist, and
the gloss stays after the prompt lands.

Fix, either one:
- (a) Build impact (1) gives the parentage form a prompt for seed L's
  passphrase (one secret, echo off, as the no-seat second answer already
  reads stdin). The gloss then reads "; give seed <L>'s passphrase when
  `mr` asks, or with `--passphrase <L>=PASSPHRASE`, PASSPHRASE its
  passphrase".
- (b) Add to the gloss's *default* the clause "(a passphrase on the
  command line stays in the shell's history: §7 *Input and output*)".
  Then file a FOLLOWUP to restore "as `mr` asks" when the prompt lands.

**M-5. Which passphrases "the terminal prompt" asks for at the sitting
is unstated (L15962, L5229-5230).**
§5c's prompt is "a prompt per seed" (L9752). The parentage form takes
seed L's passphrase only. Fix: "or the terminal prompt, which in this
form asks for seed L's passphrase only".

## Nit

**N-1. Check (e)'s refusal text is spliced into the sentence, so "not
`00000000`" comes after its parenthesis (L11615-11619).**
Fix: "(e) One fingerprint across every `--hot-key` record, not
`00000000`, else "`--hot-key` records 1 and <k> carry …" (*default*,
the build's text, item 17); then …".

**N-2. Three *default* and "as built" adoptions in §7 give no reason.**
- L15182, the SIBLING_CARDS omission: "(*default*, as built: a
  placeholder that names nothing is left out)".
- L15985, item 3: "(*default*, as built: the seat's own binding, else
  the only value at a path no other seat shares)".
- L16124, item 5: "(as built, item 5: a seed L that fills no seat is
  checked by nothing on the card, whatever its letter)".

**N-3. Q14 edits the PR 45 status entry (L4417-4419).**
This is acceptable: it adds a clarification and cites its source. To
match the spec's erratum convention, consider "(erratum, build readings
of PRs 45 and 47, item 14: the M15 rehearsal's seeds …)".

**N-4. Build impact (1) should require one change for the dropped mint
refusal and `verify`'s `--passphrase` (L5292-5297).**
A build that drops the refusal before the sitting can take the
passphrase would mint a card whose required step cannot run. This was
r175 M-7's original concern. Fix: add "both in one change, so that no
build mints `yes` without a sitting that takes it".
