# REVIEW mr1 r92: re-check of the r91 fix round

**Critical / Important / Minor / Nit: 0 / 0 / 0 / 1**

Subject: uncommitted `design/SPEC_refugium_mr1.md` and the "r91 dispositions"
section of `FOLD-e50-e52.md`. Build read from `origin/claude/project-thread-o0042a`
(`crates/mr-cli/src/member.rs`).

## r91 findings verified

| Finding | Verdict | Evidence |
|---|---|---|
| M-1 (step (4) flag order) | Fixed | Spec L12606-12610 prints `--for-spend [the run's --compromised and consent flags] --as policy --height <h> --time <t> [--keys MK1_PLATES] [--seeds SEEDS]`. Build `member.rs` L409-429: `head` = `... --for-spend[ --compromised][consent_flags]`, `--as policy` inserted after, `tail` = tip flags then `--keys`, `--seeds`. Matches. Brackets are explained ("the bracketed flags printed when the run gave them"), and `MK1_PLATES`/`SEEDS` as reader capitals agrees with step (1). Status entry L3189-3193 states the same order and cites r91 M-1. |
| N-1 (status counts) | Fixed in content, see new N-1 | L3058-3059 give r91's `0 / 0 / 1 / 3`. |
| N-2 (default mainnet wording) | Fixed | L9355-9357: "Once Pr is registered, a read with no `--network` is a mainnet read again, neither refused nor read as 'not given'". No longer clashes with L9347-9349 ("the build's default being `main` whatever Pr's state"). |
| N-3 (FIFO "file" text) | Kept; reason acceptable | A FIFO is a file in POSIX terms, the reviewer marked it optional, and one refusal text for both keeps the build's message set small. No change needed. |

## Surroundings checked

Read about 40 lines around each edit (L3050-3066, L3175-3205, L9325-9385,
L12575-12630). No new contradiction: step (4)'s "in the build's order" agrees with
step (1)'s list of rerun flags; the status-entry sentence agrees with step (4);
the L9355 sentence agrees with the refusal text before it and the `--next` stems
sentence after it. Blockquote `>` prefixes are intact on every line of the status
entry in the ranges read.

## New findings

### N-1. "r92 below" is a dangling forward reference (third time)

L3059: "3, all folded; r92 below;". Nothing about r92 is below in the status
entry (grep finds no other r92 in the spec). Same defect as r90 N-1 and r91 N-1.
**Fix:** "r92 pending" until r92 is folded, or drop the clause; once this review
is folded, replace with r92's counts `0 / 0 / 0 / 1` and name this file.
