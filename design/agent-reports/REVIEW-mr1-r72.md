# REVIEW-mr1-r72 — re-check of the r71 fold (E48 amendment, uncommitted)

Scope: `git diff 54ecb82` of `design/SPEC_refugium_mr1.md` (working
tree), compared hunk by hunk with the diff r71 reviewed; the "r71
fold" section of `design/agent-reports/FOLD-e48.md`; E48 and the build
at `bfd0721` (`create/uprun.rs` `card_slot_fingerprint`,
`with_remedy`, `rule_on_card`). Line numbers are the working tree's.

**Counts: 0 Critical, 0 Important, 0 Minor, 1 Nit.**

## Checked and found right

- **I-1: the minted-card rule is now general.**
  - The *Keys* bullet (§7 `upgrade`) opens with "§4's rule, for every
    seat the md1 does not key (a `--keys` binding and the hot child's
    key alike), is the minted card's (the build's reading, which
    relaxes what `upgrade` refused; *default*, E48)".
  - The bullet then gives:
    - the slot fingerprints (md1's declared, else the key's or seed's,
      none under `--no-fingerprints`);
    - step (1) seating by fingerprint;
    - the refusal only on a card without fingerprints, with the remedy
      after the rule's own text;
    - the `00000000` remedy;
    - the run timing.

    All of it agrees with `card_slot_fingerprint` and `with_remedy`,
    which attach the remedy to every `RuleSeatsDifferently`. The two
    remedy texts are verbatim `uprun.rs:250`, `:252`.
  - The hot-seat paragraph now only routes the child's key through the
    rule "(*Keys*, above)" and keeps its example refusal with "the
    remedy *Keys* gives" and the `create` sentence. Nothing is
    duplicated or lost.
  - §7's refusal list adds "(on the minted card's fingerprints, *Keys*
    below)".
  - Status: (q) ends "the rule being (x)'s", and the new (x) states the
    general rule, the relaxation, the two ways it can still refuse, the
    remedy and the timing. Build impact (11) cites
    `card_slot_fingerprint`, `with_remedy` and `m13b_fold_r2`; (6) no
    longer carries the rule.
- **m-1**: §4's tail, the *Keys* text and status (x) all read "a
  `00000000` fingerprint, declared by the md1 or given by a record no
  seed replaces (§9 Q38)". This matches `card_slot_fingerprint`, which
  leaves a key's `00000000` open for a seed on a card that adds the TLV.
- **n-1**: status (v) ends "E48 (19), as built".
- **Removed lines.** There are 61 against `54ecb82`: the 60 from r71
  plus the refusal-list line and the *Keys* line, each re-read. The
  moved hot-seat sentences reappear in *Keys* with every clause. The
  only change is "declared `00000000`", which is widened as m-1 asked.
  The hot-seat example refusal text is kept. The status lines are
  re-wrapped with their content kept. No vector or requirement is lost.
- **Final scan.** No new inconsistency between the status entry (a)–(x)
  and Build impact (1)–(11), §4, §5c, §6 and §7 (`create`'s 16-entry
  note, "Input and output", `upgrade`'s refusal list, *Keys*, the hot
  seat, the md1 given back, the bundle count, `export`) and §7a. No
  reading contradicts an owner ruling.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

### n-1 (r72): the relaxation is dated to the M13b fold, but the plain `--keys` refusal dates from the build

Status (x) says "this relaxes the refusal the M13b fold gave a
shared-path binding on an md1 without fingerprints". E48 (14) at
`bfd0721`: the fold "refused such upgrades, the plain `--keys` form
(**since the build**) and the hot child's (since the fold) alike". Fix:
"this relaxes the refusal the M13b build gave a shared-path binding on
an md1 without fingerprints (and the M13b fold extended to the hot
child's key)".
