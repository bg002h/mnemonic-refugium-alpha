# REVIEW-mr1-r107: re-check of the classic warning ruling after r106

Scope: commit `9aafc3ce`, which folds review r106 (0/1/1/1) into the
owner's ruling of 2026-10-04 21:37 UTC ("yes. Warn and explain why the
warning is necessary") on `mr upgrade --preset classic`'s repeat
warning (`git diff 46eecac5 9aafc3ce`), and the whole change
`git diff d4ad6685 9aafc3ce`. The build was read at
`origin/claude/project-thread-o0042a` (`65f45c0b`):
`crates/mr-cli/src/create/policy.rs` `classic_repeat_warning`
(251-293), `crates/mr-cli/src/create.rs` `run`, `run_upgrade`,
`run_mapped`, `run_numbered` (1248-1308) and the warning's call site
(2249-2255), and the tests under `crates/mr-cli/tests/` that name
`classic`. The reason clause was checked against §5, §5a and §5b. Line
numbers are those of the spec at `9aafc3ce`.

Critical / Important / Minor / Nit: 0 / 0 / 1 / 2

## Resolution of r106

| r106 | Resolution at `9aafc3ce` | Verdict |
|------|--------------------------|---------|
| I-1 (`upgrade` already warns) | Status entry 3401-3404 says the build's `upgrade` already prints the warning (one function serves both verbs) and that the E50 to E52 entry's premise was wrong; Build impact 3406-3409 is now only the reason clause, the manual in lockstep, and an `upgrade` test; §5b 5993-5995 says `upgrade` already warns in the build | Resolved, with M-1 below on the owner attribution |
| M-1 (epoch scope, own-wallet marks) | Reason clause reworded at 5984-5987 and 3396-3400 to r106's suggested text: "at every epoch ... at that epoch, on other keys of the same seats ... at that epoch". The optional marks parenthetical was not added | Resolved (marks part was optional; see below) |
| n1 (80-character line) | Reflowed; 5984-5987 are 72, 72, 67 and 71 characters | Resolved |

## Checks that pass

- **I-1's build facts.** At `65f45c0b`, `run` (1248) and `run_upgrade`
  (1254-1261) both call `run_mapped`, which calls `run_numbered`
  (1270, 1308); the warning is emitted inside it at 2249-2255, gated
  only on `a.preset` being `classic`. So "one function serves both
  verbs" (3401-3402) and "which runs one function for both verbs"
  (5994-5995) are right. "today only `create`'s is tested" (3409) is
  right: `jf2_12_classic_without_older_warns_repeats`
  (`jf2_items.rs:1712`) runs `create`; `m13b_upgrade_flag_preset`
  (`m13b_upgrade_guard.rs:333-340`) runs `upgrade --preset classic` but
  asserts only success and S > 1, not the warning.
- **The quote matches the build apart from the reason clause.** The
  format string at `policy.rs:287` equals the quote at 5983-5991 with
  the reason clause removed and <ranges>, <D>, <S>, <time>, <n> for the
  five filled values. The status entry says the reason clause sits
  after the ranges and the rest is the build's text; both are so.
- **The reason clause is true under §5, §5a, §5b.** Member (e, s) is
  row s applied to the template, every lock a function of the row and
  e (§5a), so equal rows give the same miniscript, locks, clamps and
  validity at each epoch; only the chain index `c = 2·(S·e + s)` (§5)
  differs, so the same seats sign with other derived keys and the
  address differs ("looks like a different wallet"). Scoping to "at
  that epoch" removes r106's cross-epoch counterexample.
- **The own-wallet marks gap is acceptable unaddressed.** Marks change
  only how `mr` hands out and migrates a slot (§6), not the scripts or
  who can spend the coins on chain or when, which is what the clause
  claims. r106 offered the parenthetical as optional.
- **"Seats" is user-facing vocabulary.** The build's own outputs name
  seats ("seat 0 (typed @1)", `create.rs:365`; `--no-seat-map`), so the
  clause does not introduce spec-only jargon.
- **The clause answers "why the warning is necessary".** It tells the
  user that a repeated slot buys no different policy, which is the
  mistake the warning guards against (moving funds to slot 5 expecting
  other timing), and the existing heir-scan clause gives the cost.
- **Status entry consistency.** The new entry supersedes the E50 to
  E52 entry's Build impact (4) (3405), whose text at 3213-3216 and the
  later "Still open ... (4)" at 3387-3388 are history and need no edit.
  "No wire change" holds. The placeholders "rNN" and "REVIEWCOUNTS"
  (3391) are intended. No sentence in 3390-3409 or 5976-5995 is broken.
- **No added line exceeds 78 characters.** Over the whole change, the
  longest added spec line is 75 characters. Line 5974 (94 characters)
  is pre-existing and untouched.

## Findings

### M-1 (Minor): §5b no longer credits the owner with `upgrade`'s warning

5991-5995 read "(*default*, E52 R2-12; the reason clause: owner,
2026-10-04 21:37 UTC, "Warn and explain why the warning is necessary",
a build change; `upgrade` already prints the warning in the build,
which runs one function for both verbs, review r106 I-1)". The
owner's "yes" answered whether `upgrade` should warn (3392-3395), so
`upgrade`'s warning is now an owner decision, not a *default*. At
`46eecac5` the parenthetical said "`upgrade`'s warning and the reason
clause: owner"; the fold dropped "`upgrade`'s warning", leaving it
under "*default*, E52 R2-12" and stated only as a build fact. r106's
suggested fix kept it ("`upgrade`'s warning and the reason clause:
owner, ...; the reason clause is a build change, and `upgrade` already
warns in the build").

Fix. At 5992 replace "R2-12; the reason clause: owner, 2026-10-04
21:37 UTC," with "R2-12; `upgrade`'s warning and the reason clause:
owner, 2026-10-04 21:37 UTC,", and at 5993 replace "a build change;
`upgrade`" with "the reason clause a build change; `upgrade`",
reflowing to 78 characters.

### n1 (Nit): "moving funds to it" does not say from where

5986-5987 (and 3399-3400): "so moving funds to it at that epoch
changes nothing about who can spend them or when". The comparison is
with the slot it repeats, but the sentence leaves the source implicit,
and three "epoch"s in one clause make it heavy for a CLI line. Optional
rewording, spec and build together: "so moving funds to it from that
slot at the same epoch changes nothing about who can spend them or
when".

### n2 (Nit): "a test row" in the Build impact

3408: "and a test row that `upgrade --preset classic` prints the
warning". In this spec "row" means a slot-table row, and the sentence
is about that preset's rows. Replace "a test row" with "a test".
