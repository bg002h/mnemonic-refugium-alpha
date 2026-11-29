# REVIEW-mr1-r104: re-check of the r103 Minors

Scope: commit `cfc5796d`, which folds review r103's three Minors and two
Nits into `design/SPEC_refugium_mr1.md` (`git diff 6b2f80d8 cfc5796d`).
Each fix was checked against the build at `f4076278`
(`crates/mr-cli/src/member.rs`, `crates/mr-cli/src/create/uprun.rs`,
`crates/mr-cli/src/create.rs`, `crates/mr-codec/src/guard.rs`,
`crates/mr-codec/src/seating.rs`, `design/FOLLOWUPS.md`). Each touched
paragraph was read in full, and the spec was searched for other
statements of the migrate-on-spend advice or the heir line that do not
except `--compromised`. Line numbers are those of the spec at `cfc5796d`.

Critical / Important / Minor / Nit: 0 / 0 / 1 / 1

## Resolution of r103's findings

| r103 | Status at `cfc5796d` | Notes |
|---|---|---|
| M-1 | Partly resolved | The three edits (11655-11658, 13139-13140, 13314-13315) are right and read correctly. The same `member` paragraph still states the advice without the exception (new M-1), and the new "below" at 13315 points the wrong way (new n1). |
| M-2 | Resolved | 3384 now reads "Build impact (4), (5), (6) and (9)", which matches `design/FOLLOWUPS.md:905` ("(4) ..., (5), (6) ... and (9)'s `member --for-spend` tip check"). Item (5) at 3216-3217 is the sweep `mr current` line, as r103 said. |
| M-3 | Resolved | 11140-11142 now say a record proves no plate, and so does an md1-keyed seat given no key, which takes the md1's xpub as a record. This matches `uprun.rs:249-266` (`given.unwrap_or_else(... KeySource::Record ...)`) and the `is_plate() && fingerprint.is_some()` test over `cold_inputs` at `create.rs:2398-2402`. A key bound to an md1-keyed seat is the seat's input, so it can be a plate, as the fix implies. The hot seat clause matches `None` in `cold_inputs`. |
| n1 | Resolved | 4968-4970 now list a time above 2,147,483,647, a time below 500,000,000 ("the smallest `after()` time"), a height at 500,000,000 or above, and a height below 1. This matches the four branches of `epoch0_cause` (`guard.rs:731-741`) word for word. |
| n2 | Resolved | 6332 now quotes `--seeds "THEIR_SEED"`, as `seating.rs:3804` prints it. |

## Checks that pass

- **The heir-line edit at 11655-11658 is correct.** In the build,
  `member --for-spend --compromised` sets `shape = None` and prints
  `destination_rule()` in place of `MIGRATE_ON_SPEND` and `HEIR_SWEEP`
  (`member.rs:482-510`). The new clause "or with `--compromised` (which
  prints the destination rule instead, below) gets none" matches that.
  The destination rule is defined below, at 11860 and in §7a.
- **13139-13140 reads correctly.** "that advice, printed on every run of
  a card with an epoch axis but a `--compromised` one" is a complete
  sentence. Its "below" is right, because the destination rule at 13223
  follows.
- **The other statements of the advice are covered.** The mentions at
  262 (the Q27 summary), 749, 9121 (epoch-less card), 10823-10824
  (`create`'s output list), 10975 (`create`'s checklist), 11860-11861
  (which already says "in place of"), and 13138 need no exception, or
  already carry it.
- **"Every run" statements that are not about the advice or the heir
  line** (3037, 7482, 9784, 10735, 10886, 11682, 11870, 12837, 12859,
  13525) were checked and are unaffected.

## New findings

**M-1 (11643-11645): the same `member` paragraph still says
`--for-spend` prints the advice with no `--compromised` exception.** The
sentence reads "With `--for-spend` it prints the migrate-on-spend advice
(§7a, §9 Q27; not on an epoch-less card, E53 N3 nits), and, on a run with
the heir's shape, one line after it". The r103 fix added the exception
to the heir line's list (11655-11658) and to 13139 and 13314, but not to
this first mention, which is the one a port reads first. With
`--compromised` the build prints the destination rule instead
(`member.rs:499-510`), and 11860-11861 says so. The sentence therefore
contradicts the build and 11860 in the same §7 `member` entry.
Fix: write "With `--for-spend` it prints the migrate-on-spend advice
(§7a, §9 Q27; not on an epoch-less card, E53 N3 nits, and not with
`--compromised`, which prints the destination rule instead, below), and,
on a run with the heir's shape, ...".

## Nit

**n1 (13315): "the destination rule below" points the wrong way.** The
edit says that `member --for-spend` prints the advice "except with
`--compromised`, which prints the destination rule below in its place".
In this §7a section the destination rule is the paragraph "**Destination**
(r27 I-1)" at 13223, which is above 13315. The "below" at 13139
(13223 follows 13139) is right; this one is not. Fix: write "the
destination rule above" or "the destination rule (r27 I-1)".
