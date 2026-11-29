r2: 0C/0I/1M/0N

# Whole-diff review r2, fold J2 build: the r1 fold (s2 I-1) and the r1 deferral

Reviewer: Opus, effort high. Scope: fold commit `0de1b61a` (row
`fj2_t10_old_root_on_chain_card`, its TRACE row and counts), FOLLOWUPS
entry `mr-fold-j2-build-r1-deferred-minors` (`725594a5`), and spec §5e
*T10* and *Roots on a later card*. I ran the mutations and probes in a
detached worktree at `0de1b61a`
(`/scratch/code/shibboleth/review-j2-r2`, with its own `target/`, now
removed). Nothing in the build worktree changed except this file.

## Verdict

The fold closes s2 I-1 correctly. r1's mutation now fails the new row,
and so do four of my five other mutations. The one that survives (M2
below) fails closed: I measured it. The row exercises the spec's main
case and pins the AT25 text, the set id, exit 1 and "no card made".
The fold is r1's fix text applied byte-for-byte. A script checked
this: the Rust block, its placement, both TRACE blocks, and the TRACE
`-U0` diff all match. The FOLLOWUPS entry lists all 6 M and 5 N
faithfully. Under the likelihood test, none of them is C or I.

## Check 1: can the new row fail?

Each mutation is in `rootrun::t10`. The T10 rows ran by
`-E 'test(/fj2_t10_/)'`, 4 rows (unmutated: 4/4 pass):

| Mut | Change | `fj2_t10_old_root_on_chain_card` | Other T10 rows |
|---|---|---|---|
| M1 (r1's) | `.filter(\|_\| false)` on the chain cards | **FAIL**: its only `mr: ` line is the `--hot-cold-seed` refusal | pass |
| M2 | `.take(1)`: `--card` cards dropped, `--supersedes` kept | pass | pass |
| M3 | `.skip(1)`: `--supersedes` dropped, `--card` kept | **FAIL**: names `set d4a42d5bc1500b2c` (RA), not `d2598dfe59bb59b9` (RN) | pass |
| M4 | AT25's seat `i + 1` | **FAIL** | `_on_sibling` FAIL |
| M5 | `made_by` skips the root's first child | **FAIL** | `_on_sibling` FAIL |
| M6 | each card's seats read in descending order | **FAIL** | `_on_sibling` FAIL |

M3 shows that the set-id assertion does real work. RA is an addendum,
so its set id differs from RN's. The row therefore also pins "the
`--supersedes` card before each `--card`" in T10's first-match order.

## Check 2: the main case and exact assertions

The run supersedes RN and gives the old root FX1 again. RN's set is
given, as both `--supersedes` and RA's chain, which is the spec's
case: "the old root given again on a set whose cards are given".
`--root-letters G` (false) and `--replace @2` get the run past AT87c
and AT22. RA supplies the G seat that AT87c needs, so RA is
load-bearing.

The assertions are:
- `exit(&o, 1)`;
- `assert_eq!` on every stderr line that starts with `mr: `, which must
  be exactly `[AT25 with rn.set_id]`;
- `lacks(&out(&o), "card digest:")`.

The TRACE row's command and the test's arguments match. `run_create`
adds `--network testnet`, `--no-other-cards-on-these-paths` and the
tip. `K1` is TRACE's `L1` (first word) notation, which is
`word1('K', 2)`.

## Check 3: the TRACE row and counts (scripted)

- The new row has 9 pipes, the same as `fj2_t10_old_root_on_sibling`.
  The §, Line and Quote columns are copied from that row, the class is
  P and the phase is FJ2, and the test name appears in exactly one row.
  The quote is AT25's spec text, and trace-quote-check passes (settled).
- Counts: all 41 phase rows sum to their Rows column. The column sums
  are 3329 / 123 / 1352 / 141 / 753 / 241 / 228 / 491, which equals the
  Total row. FJ2 is 75 = P 37 + O 34 + F 3 + V 1. The body holds 75
  FJ2 rows with the same split. The new paragraph's arithmetic
  (3,329 = 123 + 1,352 + 141 + 753 + 241 + 228 + 491) is right.

## Minor

**M-1 [fold] T10's `--card` leg is not pinned apart from the
`--supersedes` card.** M2 (drop `--card` cards, keep `--supersedes`)
survives the full suite: `cargo nextest run --locked --workspace
--no-fail-fast` gives `4012 tests run: 4012 passed, 35 skipped`.

The row cannot separate the two cards. RN, the `--supersedes` card,
matches first at @0, and RA's own @0 match comes after it.

A `--card`-only match needs a retired card that holds the old root's
seats while the live card does not. I measured that case under M2 and
unmutated: RNR (RN's new-root successor, FX4 {E, F}) superseded with
`--card RN`, `--root -` FX1 again, `--root-letters E,F`, `--seat-map
B,D`, `--replace @0 @1`. Both builds exit 1 with the same AT15 text:
"mr: seed letter B at seat @0 is already used by card
17d21a0d0a444b68 given to this run …". FX1's mask is only {B, D}: the
fixture panics "a mask letter" for G. So once the retired card is
given, every seat the old root can fill is a used letter, and AT15
refuses the run with or without T10.

Under the likelihood test this is Minor. The tool fails closed, no
printed command fails, and the path needs a code regression, a false
`--root-first-card`, and a chain whose live card no longer holds that
root's seats.

Fix, if wanted: an RNR-based row asserting AT25 for `set <idRN>`. Note
that it reaches AT25 only if T10 runs before AT15. At head AT15 runs
first, so such a row would first need the spec's order of the two
refusals decided. File it with the J3 row gaps.

## FOLLOWUPS `mr-fold-j2-build-r1-deferred-minors`

**Faithfulness:** the entry gives s1 0/0/0/0, s2 2M/1N, s3 2M/1N and
s4 2M/3N, which is 6 M and 5 N, the same as `bc8ef2a1`'s header. Every
id is listed and each paraphrase matches its report:
- s2: M-1, M-2, N-1, plus the note on first-match order;
- s3: M1, M2, N1;
- s4: M1, M2, N1, N2, N3.

The three "Design line / Design concern (ungraded)" notes are not
listed. They are ungraded, so the entry does not need them, and the
reports keep them. The "Why deferred" line says "every one fails closed
or is a missing pin on code". s4's M1, M2, N2 and N3 are manual-text
defects, so that reason does not quite fit them. This changes nothing.

**Re-grade (likelihood test):**
- **s2 M-1** (`--sibling-keys` leg): the code is correct. A regression
  needs a false attestation and a sibling card with no Fingerprints TLV
  given through `--sibling-keys`. It stays M, as r1 graded it next to
  I-1.
- **s2 M-2** (`--seat-map` vs `--word1`): under the mutation the card
  is still the one the seeds give, so the result is not wrong. M.
- **s3 M1** (AT29 "kept"): under the mutation, the advised `mr child`
  refuses with AT20, which fails closed. At head nothing wrong prints.
  M.
- **s3 M2** (T5 over the chain cards): under the mutation the run still
  refuses later, at "has no key" or T5's key leg. M.
- **s4 M1 and M2** (manual value name; backslashes in a code span): the
  documentation differs from clap and from the printed text, but no
  printed command fails as printed, and `<L,…>` and `<list>` are
  placeholders. M.
- **s2 N-1, s3 N1, s4 N1, N2, N3:** stay Nits. They are orders read as
  correct, a defensive guard, and manual wording.

None is now C or I. The fold changed none of their text.

## Process note (ungraded)

`0de1b61a` carries `Co-Authored-By: Claude Haiku 5.5`. RULES.md's model
rule runs implementation on Sonnet at high effort. The change itself is
r1's Opus-written fix text, applied byte-for-byte (checked above), so
the code is not affected. Fold accounting should still name the
applier's model and effort.
