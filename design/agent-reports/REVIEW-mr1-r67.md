# REVIEW-mr1-r67 — re-check of the r66 fold (E47, uncommitted)

Scope: the current `git diff` of `design/SPEC_refugium_mr1.md` against
master `96f7e8a`, compared hunk by hunk with the diff r66 reviewed; the
"r66 fold" section of `design/agent-reports/FOLD-e47.md`; build at
`23b6c35`. Line numbers are the working tree's.

**Counts: 0 Critical, 0 Important, 1 Minor, 1 Nit.**

## Checked and found right

- **I-1** (§5c "Questions on stdin", L6921 ff.): the parenthesis now
  reads "(besides §5c's prompt per seed, r19 M3, a build gap, E45: its
  trigger and answers are §5c's, not fixed here; it is asked with the
  seeds, before every question below, and read with the echo off as
  below, never printed)".
  - No trigger and no meaning for an empty answer is invented.
  - "No answer to the second passphrase or the name …" and "The second
    passphrase is compared …" remove both the double reading and the
    refusal of piped runs.
  - The per-seed prompt's echo is taken from "as below". "On a terminal
    it is read with the echo off" still refers to the second
    passphrase.
  - It agrees with status (k) ("after §5c's prompt per seed … a build
    gap"), with "Order of the run" ("None of these but the seeds' own
    passphrase prompts depends on an answer on stdin"), with E45's note
    and with §5c L5793.
- **m-1**: both r65 m-9 additions in §7 are tagged "(*default*, r65
  m-9, under the ruling)", and status item (d) records them.
- **m-2**: status item (n) and Build impact (11) record the per-group
  advice's narrowing, which matches `seed_count_lines`.
- **m-3**: the mainnet parenthesis is gone from "Order of the run"
  (L8452). FOLD-e47's "Not folded" records the build's plan-D7
  refusal.
- **n-1**: "or a set id's 8-hex-digit prefix (`--compromised`,
  `--hot-on`)" matches `sibling::resolve_id`, whose quote is the
  8-hex prefix.
- **n-2**: now reads "as the allowlist requires".
- **n-3**: §6 now reads "`create` and `upgrade` print the set id and end
  with these lines (for `create`, in its closing checklist, §7 "The
  closing checklist"):". It no longer claims an `upgrade` checklist,
  and every line of the old list is kept.
- **Removed lines**: there are still 24 '-' lines, the same set as at
  r66. The r66 fold changed only added text, so nothing is dropped.
- **Line length**: no added line over 84 characters.
- **Final scan**: no new inconsistency between the E47 entry, the
  owner-ruling entry, §2, §4, §5c, §6, §7 and §9 Q38.

## Critical

None.

## Important

None.

## Minor

### m-1 (r67): the status entry still says only one spec rule was relaxed

L2632-2633: "No reading was tightened against the build; one spec rule
was relaxed to the build's reading, (i) above". Since r66 m-2 a second
spec rule changed to the build's reading: the per-group advice's
scope, recorded in (n) and Build impact (11).

Fix: "two spec rules were changed to the build's reading: (i) above,
and, in (n), the per-group advice's scope".

## Nit

### n-1 (r67): Build impact (11) says "match the build default" and "a build difference" in one breath

L2625-2630. The item says the texts "match the build default", then
calls the per-group advice "a build difference folded as the spec's
*default*". The spec now matches the build, so the second phrase reads
as a remaining difference. Fix: "…; the per-group advice above 16 now
follows the build (the spec printed it unscoped; the build and the
spec print it only with `--hot-child`, `seed_count_lines`; r66 m-2)".
