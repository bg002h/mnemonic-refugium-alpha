# REVIEW mr1 r154 (re-check of the uncommitted diff to design/SPEC_refugium_mr1.md)

**C / I / M / N: 0 / 0 / 0 / 2**

## Prior findings (r153)

- **M-1 (Build impact (2) must name the root add-wait and `thresh`-child
  vectors as lowering-pass unit tests): fixed.** Status entry Build impact
  (2), ~L3890, now reads "the composite, the root add-wait vector and the
  `thresh`-child vector as unit tests of the lowering pass (not
  template-and-row vectors), and any order-free lowering test kept to
  members a row makes". The §5a Vectors paragraph labels both vectors
  consistently ("a lowering-pass unit test no row makes", with r152 I-2 and
  r151 I-1 as the reasons). The r151 I-1 citation matches that review's
  finding. The "all folded" parenthetical agrees.
- **N-1 ("word for word" vs "note: " in place of "mr: "): fixed in the
  status entry.** Build impact (3) reads "the assertion text word for word
  in `member` and `address`, and in recovery with "note: " in place of
  "mr: "". Reading (3) says the same.

## Other checks

Consistent between status entry and §5a: warning wording and "one per
constant in pre-order", the unit/root-unit/"outside every branch" cases,
the assertion text, stderr and exit 1, leaves-up lowering, and the written-X
reading for the `and_n` and `and_v` sites. Review counts agree with the
reports' headers (r152 0/2/1/1 and r153 0/0/1/1 verified; r150 and r151
header counts not re-derived, since their files carry no totals line). No
unbalanced backticks or quotes found. Status-entry lines are 76 columns or
fewer; the §5a lines are wrapped at about 72.

## N-1: "after "note: "" misdescribes the recovery prefix in §5a

**Location:** §5a, "Cheapest form of an added lock", end of the failure
sentence: "printing the same line on stderr as a note, without the "mr: "
prefix and after "note: "".

**Problem:** "after "note: "" reads as if the text follows an unspecified
"note: " that sits elsewhere. The status entry says it plainly ("note: " in
place of "mr: "). The two phrasings describe the same thing but differ, and
this is the text the build matches.

**Fix:** "printing the same line on stderr with "note: " in place of "mr: "".

## N-2: two loose phrases in the bare-constant warning paragraph, §5a "No bare `0` or `1`"

**Location:** the same paragraph, "whether or not a root unit holds locks
there, since that unit holds only locks (the unit wording is the build's
*default*, adopted; the no-branch case reworded, r150 I-2)".

**Problem:**
- "there" has no clear referent (the template, or the place outside every
  branch).
- "the no-branch case reworded" is ambiguous, because "no-branch" also
  names the branchless template just described. What was reworded is the
  old "at the root, outside every unit" phrase for a constant inside no
  branch of a template with branches.

**Fix:** "whether or not the template's root unit holds locks, since that
unit holds only locks (the unit wording is the build's *default*, adopted;
the "outside every branch" wording replaces the earlier "at the root",
r150 I-2)".
