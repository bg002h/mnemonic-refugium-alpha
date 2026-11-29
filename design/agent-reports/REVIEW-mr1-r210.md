# REVIEW-mr1-r210: re-check of the r209 fold (c3501d74, after 08bb987a)

Scope: `git diff 08bb987a c3501d74 -- design/SPEC_refugium_mr1.md` (47
insertions, 35 deletions), the status entry "Build readings of PRs 45
and 47, Q1 to Q19" with its Build impact (L5236-5390), §7 `verify`
(L16066-16125), §5c *Passphrased parents* (L11785-11800), the checklist
gloss (L15262-15274), the per-seed checklist line (L13065-13072), §9
Q44 (L19113-19123) and the N-3 site (L9274-9281).

Counts: 0 / 0 / 0 / 3

No Critical, Important or Minor finding. Both r209 Minor findings and
all four Nits are folded; the three Nits below are residue.

## r209 findings

| r209 | Fold | Verdict |
|---|---|---|
| M-1 | `--hot-key` paths check named as before the prompt in the status entry (L5242-5245) and §7 (L16072-16075); "a `--hot-key` at another path" added to the Build impact test (L5370-5371); "(the prompt above comes next; review r209 M-1)" in step (1) (L16117-16118) | Fixed |
| M-2 | "two empty answers ... mismatch text, one empty answer and one not differ, ... differing-answers text" in the status entry (L5247-5250) and §7 (L16077-16082); test split into "two empty prompt answers" and "one empty and one not" (L5361-5364) | Fixed |
| N-1 | Three ragged lines reflowed (L9418-9421, L11796-11799, L16086-16088) | Fixed in part (N-1 below) |
| N-2 | Reason now "a user is not asked for a secret on a run that a check needing no answer already refuses" in both places | Fixed |
| N-3 | L9276-9277 "`mr`'s read verbs, but `verify`'s parentage form for seed L, take no passphrase until ..." | Fixed in part (N-2 below) |
| N-4 | "and the other refusals before step (1)" in both places | Fixed |

## Agreement across the sites

- Where the prompt runs. The status entry (L5240-5246) and §7
  (L16070-16077) agree: after every refusal before step (1) (`--against`,
  no child entry, other-seed `--passphrase`, the other refusals), after
  step (1)'s `--hot-key` paths check and its none-or-two check on seed L,
  before step (1)'s `--hot-parent-passphrase` and fingerprint checks and
  before step (3). The Build impact test (L5368-5372) lists the same
  pre-prompt refusals, now with the `--hot-key` path. Step (1) (L16113-
  16118) now says the prompt comes next. §5c *Passphrased parents*, the
  checklist gloss and Q44 state no order and contradict none.
- Ask count. Two answers, or a `--passphrase` and one answer on stdin,
  never a third: §7 (L16084-16086, L16122-16125), the status entry
  (L5257-5259), Build impact (1) and its tests (L5365-5367), §5c (L11791-
  11794) and the gloss ("twice ... type it again if `mr` asks") agree.
- Empty answers. Two empty: seed L without a passphrase, refused by the
  `--hot-parent-passphrase` mismatch text, which is reachable because the
  prompt runs only with `yes`; one empty, one not: the differing-answers
  text, which fires first, at the prompt. The status entry, §7 and the
  tests agree, and the default's reason ("an empty answer is a passphrase
  of none, not a missing one") still holds beside them.
- End of input. "at either answer" refused, "seed <L>'s passphrase was
  asked for on stdin, and none was given", in the status entry, §7 and the
  test ("at the first answer and after the first answer").
- Differing-answers text. "seed <L>'s passphrase, typed a second time,
  differs from the first: give it again" is the same in §7 (L16063-16064)
  and the test (L5359-5360); the status entry names it by role.

## Structure check

The status entry is still one blockquote paragraph from "Each reading" to
"No wire change", with (1) to (19) and Build impact (1) to (19) as inline
numbers. The diff has no added or removed blank `>` line. No numbered or
bulleted item was merged into prose, none was split out, and no blank
line was lost. The only line added to the review list (L5398-5400) keeps
the list's inline form. No structural damage found.

## Lost text

Word multisets, removed against added, over the whole diff: the removed
words not added are "is" (4), "never" (2), "anyway);" (2), "an" (3),
"seed)" (2), "verbs" (1), "refusal" (1), "answer," (1) and "parentage",". All come
from the reworded reason (N-2 of r209), the empty-answer sentence and
the reflowed lines. Nothing is lost.

## Style

Every added line is at most 74 characters (the longest is 74, counted in
characters with Python). No gendered pronoun in any added line. Quotes
and backticks balance in each changed paragraph; the odd backtick counts
at L5372-5373 are one code span, "`mr verify`'s card form", split across
a wrap, as before. No added blockquote line starts with a list marker.
Every added *default* gives a reason (the r208 M-2 default's reason was
reworded, the r207/r208 one is unchanged). No structure merged.

## Nit

**N-1. Ragged short lines remain in changed blocks (L16087, L16118,
L9277-9278).**
L16087 "position or its letter, is taken in its place, as" is 51
characters and L16118 "comes next; review r209 M-1), and refuses a" is
45, each ending a line early before a line that cannot take the next
word; L9277 "helper's kit holds an mk1 plate of every seat), and, in"
sits before the 28-character "the creator's kit notes,". The r209 N-1
fix reflowed the three sites it named and left these beside them.
Fix: reflow L16086-16088 and L16117-16119 (and L9277-9278) into full
74-character lines.

**N-2. The N-3 sentence is ambiguous (L9274-9276).**
"`mr`'s read verbs, but `verify`'s parentage form for seed L, take no
passphrase until the build's `--passphrase` lands" parses two ways: the
parenthetical "but ... for seed L" can read as an exception from "take
no passphrase" (intended) or as the form being a read verb that takes
none. Q44 (L19119-19120) states the exception as "the parentage form's
seed L excepted".
Fix: "and `mr`'s read verbs take no passphrase until the build's
`--passphrase` lands, `verify`'s parentage form excepted for seed L
(§7 `verify`), FOLLOWUPS `mr-m11-passphrase-prompt` (review r208 N-3,
r209 N-3)".

**N-3. Build impact (1) states the prompt's place less exactly than the
status entry and §7 (L5340-5342).**
"after the refusals that come before step (1) and after step (1)'s seed
L check" does not say that the prompt comes before step (1)'s
`--hot-parent-passphrase` and fingerprint checks, which is what r209 M-1
made the status entry and §7 say. It is not wrong (the seed L check
follows the paths check) but a builder reading only the Build impact
could put the prompt after the mismatch check.
Fix: after "seed L check" add ", before its `--hot-parent-passphrase`
and fingerprint checks".
