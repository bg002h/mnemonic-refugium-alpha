fable-fix r2: 0C/0I/0M/0N

# Fold J Fable fix 2 (fix-r1 I-1), fold-only review r2

Reviewer: Opus, medium. Scope: mr `git diff d1eda94e 2a6a7e8a` (head
`d56da55d`, branch `reports/fold-j-fable`), toolkit `git diff 897a1ce5
e753c849`. Probes ran from a throwaway `crates/mr-cli/tests/zz_probe.rs`
listed in `all.rs`, run with `cargo nextest run --locked -p mr-cli
--no-capture -E 'test(/zz_probe$/)'`; the file and the `all.rs` line were
removed afterwards and nothing of them is committed.

Answer: fix 2 closes fix-r1 I-1. AT47 now prints no command when a
predecessor of the live base card is missing. Its text names the right
cards, and following it literally gives a command that runs exit 0. On
every shape probed, none of the other printers produces a command that
fails as printed. No finding came from fix 2.

## What the fix does

`succ.rs` `at47` walks the predecessor links from the live base card. It
uses the same loop and the same `Chain::link_of` as `create`'s step 4b
(`chainrun.rs` L550-569), and the walk runs over the same card set that
the printed command passes as `--supersedes` plus `--card`. So whenever
AT47 prints a command, `create`'s step 4b walk on that command passes,
and whenever step 4b would refuse, AT47 prints the no-command text
instead. The check comes after AT7, check 3 and addendum-alone, which
matches the spec's list order. The codec text, the spec §5f sentence,
the §5d composition-rule sentence and the manual's third text block are
the same string.

## Probe table

Fixtures are `fj1_common`'s N, A (addendum of N, @3 G) and SA (a
carry-over successor of N given `--card A`). ASA is new: `--addendum-to
SA --card N --card A --no-other-addenda --no-other-retired-cards`, adding
@4 with I. It ran exit 0. Every `lost-or-stolen` item list was `ms1@2
--held @0`.

| # | Cards given | Result |
| --- | --- | --- |
| 1 | HN1 alone, then HN1 + HN (settled row `fjf_at47_retired_missing`) | text for <dHN1>, <dHN>; then a command with `--card <HN>`, which ran filled with exit 0. PASS |
| 2 | SA alone (an addendum sits between: N, A, SA) | exit 0; "next:" then exactly `card 5a0f4d608707cc29 replaced card f79525197a3787c2, which is not given: give card f79525197a3787c2, each addendum of it and every other card of this set with `--card`, and run again for the successor's command`; no `mr create`. It names N, the missing card, and "each addendum of it" covers A. PASS |
| 3 | SA + A (N missing) | same text, naming N. PASS |
| 4 | SA + N + A (the advice followed literally) | command with `--card N --card A --no-other-addenda --no-other-retired-cards`; filled (`@2=A2r2`, word 1 A, `--keys @0=B0r0 @1=C1r0 @3=G3r0`, roles B/C/A/G, tip) it ran exit 0 with "seat @2: letter A replaces H, round 2: a new seed (seed replacement)", card digest 9a4406279c80dd7b. PASS |
| 5 | SA + N (A, a retired addendum, missing) | command printed with `--no-other-retired-cards` (a false attestation: fix-r1 Q1 residual, from before fix 2, not graded). Filled, it ran exit 0 with the same digest 9a4406279c80dd7b as probe 4, because SA carries A's seats, so no letter was lost. Not from fix 2 |
| 6 | A positional + SA (N missing) | no AT47 (R is empty); a stderr warning tells the user to run again with SA as the card, which leads to probe 3. PASS |
| 7 | ASA alone | exit 1, the addendum-without-base refusal. Unchanged by fix 2 |
| 8 | ASA + SA, and SA + ASA (N, A missing) | exit 0; the new text naming SA and N. The walk starts at the live base card SA, not at the positional addendum. PASS |
| 9 | ASA + SA + N + A | command with three `--card` and `--no-other-retired-cards`, and no `--no-other-addenda` because ASA is an addendum of SA; filled (`@4=I4r0` added, role erin=cosigner:I) it ran exit 0. PASS |

## Other printers (the attempt to break one)

- `create` step 7 (`chainrun.rs` L1905-1917: the re-mint note, the kit's
  re-mint inputs, AT18 and AT21) sets `no_other_retired_cards` from
  `all[0]`. That code runs only after step 4b has passed on the same
  cards, so it copies an attestation the run has already checked. It
  cannot print the flag without its retired cards, except for the
  user-typed residual noted in fix-r1 Q1.
- AT6's `create` remedy (`chain_text.rs` L302) prints the flag on a
  condition: "once every retired card of its chain is given". Followed
  with a predecessor still missing, it ends at AT90, which names the
  card and fails closed.
- `upgrade.rs` L266 sets the flag to `false`. That is correct, because
  `upgrade` never takes `--supersedes`.
- The `fold_j_pages.in` L86 kit page says the same thing conditionally.

None of these is a printer that fix 2 touched, and none of them broke.

## Findings

None. No finding came from fix 2's diff. The open residual (a retired
addendum left out, so `--no-other-retired-cards` attests falsely) is
fix-r1 Q1. It predates fix 2 and remains ungraded. In probe 5 its
literal outcome was harmless.
