# REVIEW-mr1-r209: re-check of the r208 fold (633bce60, after 72732ea8)

Scope: `git diff 72732ea8 633bce60 -- design/SPEC_refugium_mr1.md` (154
insertions, 125 deletions), the status entry "Build readings of PRs 45
and 47, Q1 to Q19" with its Build impact (L5225-5391), §7 `verify`
(L16040-16135), the checklist gloss (L15258-15266), the per-seed
checklist line (L13055-13060), §5c *Passphrased parents* (L11775-11783),
§9 Q44 (L19101-19111) and the three N-3/N-4 sites (L9267-9270,
L9404-9411, L11780-11783).

Counts: 0 / 0 / 2 / 4

No Critical and no Important finding.

## r208 findings

| r208 | Fold | Verdict |
|---|---|---|
| M-1 | Status entry "an erratum to the printed text (review r208 M-1)"; Build impact (1) names `create.rs` and a test; "the per-seed checklist line" added to the manual list | Fixed |
| M-2 | Prompt after the refusals before step (1) and after step (1)'s seed L check, in the status entry (L5239-5245), §7 (L16062-16068) and Build impact (L5341-5343, tests L5361-5366) | Fixed in part: wording and one omission (M-1 below) |
| M-3 | "end of input at either answer" in all three places; test "at the first answer and after the first answer" | Fixed; the empty-answer sentence beside it is loose (M-2 below) |
| N-1 | Reasons added for the empty answer and the pipe, and for "before any prompt" | Fixed (overclaim, N-2 below) |
| N-2 | Test "a no-seat parent given by the prompt asked exactly twice" | Fixed |
| N-3 | L9386 became "`mr verify`'s card form" and L9249 "`mr`'s read verbs" | Fixed at L9404; L9267 is loose (N-3 below) |
| N-4 | §5c L11780-11781: "the prompt's second answer serving (§7 `verify`)" | Fixed |

The M-2 order itself holds together. Step (1)'s check "none or two"
needs only seed L's letter, which comes from its words, not from its
passphrase, so it can run before the prompt. The prompt then supplies
the passphrase that step (1)'s `--hot-parent-passphrase` mismatch check
and the fingerprint checks need, so the check after the prompt reads the
passphrase as given. Ask count agrees in §7 (two answers, or a
`--passphrase` and one answer, never a third), the status entry, Build
impact (tests: "exactly twice", "never a third") and §5c. The gloss
(L15258-15266, "twice", "type it again if `mr` asks") does not state an
order and does not contradict one. Q44 (L19101-19111) states no order,
count or empty-answer rule, and contradicts none; it needs no change.

## Structure check

At 72732ea8 the status entry was one blockquote paragraph from "Each
reading" to "No wire change" (L5224-5376 there), with (1) to (19) and
Build impact (1) to (19) as inline numbers, not as list items; the only
blank `>` lines were before the entry and before "Design from the
2026-09-26 brainstorm". At 633bce60 the same holds (L5224-5391). The
diff has no removed or added blank `>` line (0 counted). No numbered or
bulleted item was merged into running prose and no blank line was lost.
No structural damage found. The first hunk (old L5239-5324) rewrapped
the whole run through "(19)" and "**Build impact** (branch", all of it
prose; the Build impact's old rewrapped parts are L5333-5391 in the new
text.

## Lost text

Compared as word multisets, removed against added, per changed hunk:
the removed words that are not added are only punctuation variants and
reworded clauses ("stdin before step (1), and so before step (3)'s
own-card questions" became the new order clause; "`mr` takes no
passphrase" became "`mr`'s read verbs take no passphrase"; "the card
form" wording at L9404). Nothing is lost.

## Style

Every added line is at most 74 characters (counted in characters with
Python); L5399-5400 are over 74 but were not touched. No gendered
pronoun in any added line. Quotes and backticks balance in each changed
paragraph (the two lines with an odd backtick count, L5360-5361, are one
code span, "`mr verify`'s card form", split across a wrap, as the spec
does elsewhere). No added blockquote line starts with a list marker.
PASSPHRASE is capital. Every added *default* gives a reason.

## Minor

**M-1. "so before step (1)'s other checks" is wrong, and the pre-prompt
list omits the `--hot-key` paths refusal (L16066; L5242-5243;
L5362-5365; L16103-16105).**
Step (1) begins "it checks the `--hot-key` paths", then finds seed L,
then the mismatch check. The prompt comes after the seed L check, so the
paths check, which is a step (1) refusal, runs before it, not after. The
lead's list of refusals before the prompt, the Build impact test ("a run
refused before the prompt (by `--against`, no child entry, another
seed's `--passphrase`, or seed L given none or twice)") and the status
entry name every pre-prompt refusal but this one. Step (1) itself, read
alone, shows the mismatch check directly after the seed L check, with no
mention that the prompt falls between.
Fix: in §7 and the status entry write "so before step (1)'s
`--hot-parent-passphrase` and fingerprint checks and step (3)'s
own-card questions"; add "a `--hot-key` at another path" to the list
(§7, status entry, test); in step (1), after "refusing none or two,
\"...\"", add "(the prompt above comes next)".

**M-2. The empty-answer rule is true only when both answers are empty
(L16068-16070; L5244-5246; L5357-5358).**
"An empty answer, a line with nothing on it, is seed L without a
passphrase, refused by step (1)'s mismatch text". If only one of the two
answers is empty the answers differ, and the differing-answers text
fires first, at the prompt. The test "an empty prompt answer refused
(the `--hot-parent-passphrase yes` mismatch text)" does not say which.
Fix: "two empty answers are seed L without a passphrase, refused by
step (1)'s mismatch text; one empty answer and one not differ, refused by
the differing-answers text", and the test "two empty prompt answers
refused (mismatch text), one empty and one not refused (differing
answers)".

## Nit

**N-1. Three ragged short lines left by the rewrap (L16075, L9410,
L11782).**
"missing one); §5c's `--passphrase <n>=…`, <n>" (46 characters),
"as the card's fingerprint" (25) and "passphrase. So `create` and" (28) each
end a changed paragraph run early. Fix: reflow each into the following
line, keeping every line at most 74 characters.

**N-2. The reason overclaims (L5243-5244; L16067-16068).**
"a user is never asked for a secret on a run that is refused anyway" is
false: step (1)'s mismatch check and steps (2) to (4) still refuse after
the prompt. Fix: "a user is not asked for a secret on a run that a
check needing no answer already refuses".

**N-3. L9267 says "`mr`'s read verbs take no passphrase until the
build's `--passphrase` lands" while `verify`'s parentage form, a read
verb, takes one (Q44 L19107-19108 says "the parentage form's seed L
excepted").**
Fix: "`mr`'s read verbs, but `verify`'s parentage form for seed L, take no
passphrase until the build's `--passphrase` lands".

**N-4. The pre-prompt list is open-ended where it reads exhaustive
(L16063-16065; L5240-5242).**
`--seat-lines` beside the parentage form is a refusal (exit 1, L16088)
and the history-input refusals come before step (1) too; neither is
named, and the parenthesis reads as the full list. Fix: "(`--against`'s
check, the no-child-entry refusal, a `--passphrase` for another seed,
and the other refusals before step (1))", or add "for example".
