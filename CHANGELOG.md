# Changelog

## Unreleased

- `mr` refuses a `--seeds` ms1 string at share index `s` of threshold 2 … 9 as the secret share: "seed <n>: this is
  the secret share of a K-of-N ms1 set (threshold '<T>', index 's'); it is the secret itself, not a distributed
  share, and `ms combine` does not take it; combine <T> of the set's distributed shares with `ms combine --to ms1 -`
  (…) and give the result". It sent the holder to `ms combine`, which refuses the secret share; the K-of-N share
  refusal now names the runnable `ms combine --to ms1 -` too (bare `ms combine` exits 64) (erratum E104).
- Every `mr create` and `mr upgrade` run's closing checklist prints the card check before its record item: `mr` cannot tell which seat a holder belongs at, so a re-mint is checked with `mr verify MR1_CARD --digest KIT_DIGEST`, the kit notes' digest, never the run's own, and a first run by its role table against the plan; a `--root` run prints the role-table half (erratum E101).
- `mr create --addendum-to` and `--supersedes` also run the two no-override heir tests over every
  shape of each retired card given with `--card`, after the live cards, whether or not its funds
  have been swept: a seed that alone spends a retired card is refused as an heir's, with the same
  texts (erratum E100).
- `mr lost-or-stolen` prints "EMERGENCY. Whoever holds <what> can spend <shape> <opening> without
  anyone else: … Sweep <shape> now, before it opens to them." when the thief's keys can spend a
  shape at any later height or time, however far away; it printed "Not an emergency today. …
  until <until> (<shape>)." Every EMERGENCY verdict line is now followed by a line of its own,
  "If you do not sweep today, write in your journal why, and when you will." (erratum E103).
- `mr export` prints a `--next` member target the row check refuses on an addendum with shape 0's keys at the
  card seats its mapping names; it put card seat j's key at shape 0's `@j` (another seed's key in the printed
  descriptors), or refused for want of a parent seat the addendum does not use.

## mr [0.1.0-alpha.2] — 2026-11-22

Pre-release; not v0.1.0. Items marked v0.1-blocker in `design/FOLLOWUPS.md`
remain open. Built from master; the facts below come from the merged pull
requests (`git log --first-parent`).

- `mr create --addendum-to` and `--supersedes` run the two no-override heir tests ("would hold every seat", "spends today") over every shape of each live card given, each read through its own card's seat letters; a room successor refuses an heir that lists the parent of a hot child that fills no seat (errata E96, E97).
- `mr upgrade` prints "seat <i>: the md1 declares fingerprint <c> here and nothing in this run checks its key: its holder's check below is the only check" above the "typed, not checked against a seed" line of a keyed seat whose fingerprint nothing checks; the two refusals of the holder's check (`mr verify <card> --seeds -`, `mr verify --seat-lines`) name a wrong card as a cause (erratum E98).
- `mr create --root`'s report counts the hot seat as made by the root that made its parent: "root <n>'s children alone spend shape <k> at once" (erratum E99).
- An ms1 refusal names `ms repair --ms1 -`, which runs as printed, and says how to end the input (Enter, then ctrl+d; ctrl+z then Enter on Windows); it named `ms repair --ms1`, which exits 64.

## mr [0.1.0-alpha.1] — 2026-11-04

Pre-release; not v0.1.0. Items marked v0.1-blocker in `design/FOLLOWUPS.md`
remain open. Built from master; the facts below come from the merged pull
requests (`git log --first-parent`).

- One mr1 card per seed set, with shapes and root mode (fold I build, #75; build readings of spec PR 76, #83).
- Batch 1: address shape summary, shape-0 sweep notices, compromised later shape (#86).
- Fold J: addendum and successor cards (J1, #95), changes after the first card (J2, #98), loss and theft (J3, #100).
- `mr-codec` public API build (#104).
- Tip warning names its unit (days) (#108).
- Batch 2: twelve printed-command and wrong-data fixes (#117).
- W-14 stage 1: derivation and record grammar (#114).
- W-14 stage 2: roles, refuges and timelocks (#123), with typed create results exposed (#124).
- FIXED epochs preserved in spending and rollover advice (#127); the FIXED destination names the shape (#131).
- Batch 3: one Critical and five Important fixes (#122).
- Gift excision (W23) (#140).
- `mr --version` prints the commit it was built from.
