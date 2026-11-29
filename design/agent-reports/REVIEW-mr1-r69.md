# REVIEW-mr1-r69 — re-check of the r68 fold (E48, uncommitted)

Scope: the current `git diff` of `design/SPEC_refugium_mr1.md` against
`8db2fe2`, compared hunk by hunk with the diff r68 reviewed; the "r68
fold" section of `design/agent-reports/FOLD-e48.md`; build `ac195bd`
(`crates/mr-cli/src/export.rs`, `create/uprun.rs`,
`crates/mr-codec/src/upgrade.rs`). Line numbers are the working tree's.

**Counts: 0 Critical, 1 Important, 1 Minor, 0 Nit.**

## Checked and found right

- **I-1: mainnet wording.**
  - §5c r24 M1 now says "(as the build runs it: the build refuses
    mainnet minting while Pr is unregistered, plan D7, §9 Q35; the
    spec states no such refusal)".
  - r21 I2 keeps `m/48'/0'/0'/2'` and notes that the build runs it on
    testnet at `m/48'/1'/0'/2'` (`m13b_upgrade_kits.rs:28`).
  - §7's "and the build refuses to mint one" is attributed to the
    build.

  The spec no longer states a mainnet refusal of its own, which agrees
  with the E47 fold's r66 m-3 withdrawal. The added sentence in the §7
  vectors paragraph has a separate problem: see I-1 (r69).
- **m-3: `export` on fully keyed cards.** I checked the spec and
  `export.rs` for anything that needs a seed or plate when every card
  is fully keyed:
  - **Seating:** precedence (a0) fills every seat from the Pubkeys
    TLV.
  - **Seed-only parts:** bundle accounts and child discovery run only
    `if let Some(set) = &seeds` (`export.rs:450-464`), the path every
    `--keys`-only run already takes.
  - **Entry targets:** `--next` entry targets with no seeds are refused
    by the existing "no bundle entry … for the given seeds" (L472-477).
  - **Other options:** `--child` names a given seed and so needs
    `--seeds` anyway; `--try-seatings`, `--history` and `--heir-file`
    do not depend on seeds.

  The only obstacle is the up-front refusal at `export.rs:207-211`
  ("export needs the keys: …"). Build impact (4) names it as the build
  change. The synopsis group is now optional, and the refusal is kept
  for a card with an unkeyed seat. No other spec text says `export`
  needs keys (searched).
- **m-5: the E36 tie rule.** It is kept with a reason (§6 L7833-7839):
  "the guardrail tests the lead the user asked for, … under
  `--min-lead 0` a lock at the tip is the user's choice, while the
  sweep message only reports what is spendable now". It also states
  the consequence: a deposit to such a member is spendable in the next
  block. The reason is coherent and is recorded in status (l).
- **m-1**: the r39 I-1 vector now names its card (a Fingerprints TLV
  and no Pubkeys TLV), its witness (the wallet's descriptor) and where
  it is refused ("before the proof by the declared fingerprint"). This
  matches `m13b_common` defaults and `uprun.rs:310`.
- **m-2**: §2 is scoped to unkeyed seats, and the card's own xpubs are
  now among the derivation sources.
- **m-4**: Build impact (3) now says `sweep_00` has `v < now` on both
  axes and must use `v <= now` for heights, which matches
  `upgrade.rs:559`.
- **m-6**: "(the mandatory history input, §7; the refusal comes before
  the history check)" agrees with E48 (15)'s placement.
- **n-1 … n-4**: each is applied, and the synopses parse.
- **Removed lines.** There are 36: 32 start with one '-', and 4 are
  synopsis lines starting "- `mr". I read each against the new text:
  - The r68-fold additions are the §2 rewrite, the r21 I2 and r39 I-1
    vector heads, the E41 vectors paragraph, the `upgrade`
    `--bundle-card` line, the member, address and export synopses, and
    `export`'s "strings; … the output begins" (split into two
    sentences with every word kept).
  - Every word of the old text survives, or it is replaced as intended
    (the synopsis groups made optional). No vector or requirement is
    lost.
  - The added lines over 84 columns are the synopsis lines, in the
    synopsis style.
- **Final scan.** No other new inconsistency found between the status
  entry, §2, §4, §5c, §6, §7 `member`/`address`/`export`/`upgrade` and
  §7a.

## Critical

None.

## Important

### I-1 (r69): "a vector's network changes no outcome but its paths' coin type" is false, and the next sentence says so

L8248-8250, the sentence added from my r68 I-1 fix (my wording, and
wrong): "The build runs every `create` and `upgrade` vector off mainnet
(plan D7); a vector's network changes no outcome but its paths' coin
type (E48)." The same paragraph, three lines on (L8252-8255 and
L8269-8271), says `--network` also selects:
- the address format;
- the extended-key serialisation (`xpub`/`tpub`, which `--as policy`
  prints and Ledger checks, r36 M-2);
- the tip anchor;
- and that "off mainnet the height/time check only warns".

So a vector whose outcome is a mainnet tip-check refusal becomes a
warning off mainnet. Every printed address and `--as policy` key
differs too. A reader told that the network changes nothing else will
take the build's testnet results as the mainnet vectors' results, or
the reverse.

Fix: "The build runs every `create` and `upgrade` vector off mainnet
(plan D7). A vector's network changes its paths' coin type, its
addresses and extended-key versions, its tip anchor, and a mainnet
tip-check refusal into a warning (below); its seating, verdicts and
refusals otherwise stay the same (E48)." Mirror the wording in the
status entry, item (p).

## Minor

### m-1 (r69): `export`'s refusal with no keys or seeds has no stated exit code, and it differs from `member`'s and `address`'s

L9876-9877, "a run with a card that has an unkeyed seat and neither
is refused (*default*, E48)". For `member` and `address` the same
condition is in E45's closed list, a usage error with exit 2 (L8317).
`export`'s is not in the list, and the build exits 1 (`export.rs:208`,
`Failure::fail`). A port that reads the two sentences as parallel will
make `export`'s exit 2.

Fix: either "…is refused (exit 1: unlike `member` and `address`, not
in E45's closed list; *default*, E48)", or add `export` to the closed
list's item ("`member`, `address` or `export` given no keys or seeds on
a card with a seat its Pubkeys TLV does not key") and add to Build
impact (4) that `export` must then exit 2.
