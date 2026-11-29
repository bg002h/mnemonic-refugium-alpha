# REVIEW-mr1-r71 — review of the E48 amendment to build `bfd0721` (uncommitted)

Scope: `git diff 54ecb82` of `design/SPEC_refugium_mr1.md` (working
tree) and the "Amendment (bfd0721)" section of
`design/agent-reports/FOLD-e48.md`. Checked against E48 at `bfd0721`
(diffed against the `ac195bd` text), FOLLOWUPS `mr-spec-errata-e48`
and `mr-spec-upgrade-sweep-at-tip`, and the build source at `bfd0721`:
`create/uprun.rs` (`card_slot_fingerprint`, `with_remedy`,
`rule_on_card`), `mr-codec` `upgrade.rs` (`sweep_00`), `member.rs`,
`address.rs`, `export.rs`, `create.rs:1110` and `create/sibling.rs:178`.
Line numbers are the working tree's.

**Counts: 0 Critical, 1 Important, 1 Minor, 1 Nit.**

## Checked and found right

- **(6) the md1 given back** (§7 L9430-9451): the strict set-aside
  (payload equal, or a keyed copy with **every** seat's key known and
  equal and no declared fingerprint that differs) is word for word
  E48 (6) at `bfd0721`. A partly keyed md1 is left to the collision
  test, with its "one key on two cards" and "cannot tell whether these
  share keys …" texts. This fits the operator's "Upgrade works only
  when it is unambiguous".
- **(18) the bundle count** (§7 L9452-9459, and §7 `create`'s 16-entry
  refusal L8916-8918): it matches E48 (18) and `create.rs:1110` /
  `sibling.rs:178` ("may be the md1" = the same template and origin
  paths). "How `upgrade` runs" already allows `upgrade` its own
  exceptions to E47's order of the run, so nothing contradicts E47's
  "merged and counted".
- **(19) and answer (i)** (§7 "Input and output" L8360-8363, §7
  `export` L9954-9956):
  - `member.rs:80-88` reads the card before the `Failure::usage`
    no-keys test, and `address.rs:60-66` likewise.
  - `export.rs:240-248` refuses with `Failure::fail` after the cards
    are read, only when a card is not fully keyed.
  - "does not decode" is the right word: a seed-word or ms1/mk1/md1
    card value is refused earlier by the value parser, exit 2, as the
    list says.
- **(10) and answer (ii)** (§6 L7862-7865): `sweep_00` at `bfd0721` has
  `LockKind::Height => v <= now, _ => v < now`, which matches the text.
  The sentence keeps every clause of the old one.
- **Remedy texts** match `uprun.rs:250`, `:252` verbatim. The
  run-timing sentence matches `card_slot_fingerprint` and the
  `rule_on_card` doc.
- **Status entry**:
  - The head is `bfd0721` and r70's counts are filled in.
  - (g) and (q) are rewritten, and (u), (v) and (w) are added.
  - Build impact (1)-(10) now say "matches" for (3), (4) and (5), which
    is right at `bfd0721`. FOLLOWUPS `mr-spec-upgrade-sweep-at-tip` is
    "resolved in build".
- **Removed lines.** All 60 against `54ecb82` were read:
  - replaced status lines;
  - the §4 tail;
  - §6's sentence (every clause kept);
  - the E45 and 16-entry lines (split, every word kept);
  - the hot-seat paragraph: the history sentence was replaced, and the
    refusal text kept and extended by the remedy;
  - the md1-given-back paragraph (rewritten, the "another wallet"
    sentence kept);
  - `export`'s refusal line.

  The only content dropped is build history ("Before this reading …",
  "`m13b_upgrade_sweep_trigger_text` changes"). No vector or
  requirement is lost.

## Critical

None.

## Important

### I-1: "the rule is the minted card's" is a general `upgrade` rule, but the fold states it only under the hot seat and does not record that it relaxes the plain `--keys` refusal

§7 `upgrade`, "The hot seat against the md1" / "The hot seat in §4's
rule" (L9392-9420); status (q) (L2742-2752); Build impact (6).

- **It is general in E48 and in the build.** E48 (14) at `bfd0721` says
  the M13b fold "ran the rule with the md1's fingerprints and refused
  such upgrades, **the plain `--keys` form (since the build)** and the
  hot child's (since the fold) alike". In the build the minted card's
  fingerprints (`card_slot_fingerprint`) feed every §4 rule check of
  `upgrade`, and `with_remedy` attaches the remedy to every
  `RuleSeatsDifferently` refusal, not only the hot child's.
- **So it relaxes a refusal outside the hot seat.** An ordinary
  `upgrade` of an md1 without fingerprints and with two unkeyed seats
  at one origin path, bound by `--keys` otherwise than canonical order,
  used to be refused. Now it is issued: the card adds the Fingerprints
  TLV, and step (1) seats each re-minted plate by its own fingerprint.
  This changes what `upgrade` refuses in the common, non-hot case.
- **Where the spec says it.** Only in a sub-paragraph headed "The hot
  seat in §4's rule". The general places don't give the reason:
  - §7's refusal list says "whose given `@i=` bindings differ from what
    §4's seating rule would give";
  - the *Keys* bullet says "every other seat's key comes from
    `--keys` … under §4's rule";
  - §4's new tail ("and there only on a card without fingerprints …")
    states the consequence without the reason.

  A reader checking plain bindings would run §4's rule with the md1's
  own (absent) fingerprints and refuse. Status (q) and Build impact (6)
  present it as part of the hot-seat reading, and nothing records the
  relaxation.

Fix:
1. Move the sentences from "**The rule is the minted card's**" through
   "…so a seed that gives a seat's fingerprint is counted" out of the
   hot-seat paragraph into the *Keys* bullet. Open it with "§4's rule,
   for every seat the md1 does not key (a `--keys` binding and the hot
   child's key alike), is the minted card's: …", and keep both remedy
   texts there.
2. Leave in the hot-seat paragraph only "the child's key goes through
   the rule with the others (*Keys*, above), the child's key named "the
   hot child's key"".
3. In §7's refusal list, after "differ from what §4's seating rule
   would give", add "(on the minted card's fingerprints, *Keys* below)".
4. In status, split the rule out of (q) into its own reading: "(x) §4's
   rule in `upgrade` runs on the minted card's fingerprints, for every
   unkeyed seat, a plain `--keys` binding included, so with
   fingerprints each plate is seated by its own; this relaxes the
   refusal the M13b fold gave a shared-path binding on an md1 without
   fingerprints; the refusal arises only on a `--no-fingerprints` card
   or through a declared `00000000`, naming its remedy".
5. Add a Build impact line: "(x): matches the build since its review r2
   fold (`card_slot_fingerprint`, `with_remedy`; `m13b_fold_r2`)".

## Minor

### m-1: §4's new tail omits the other way the refusal arises

L4396-4398: "…and there only on a card without fingerprints
(`--no-fingerprints`) or through a declared `00000000`". In the build
(`card_slot_fingerprint`), a key's `00000000` fingerprint on a card
that *adds* the TLV is also left open until the letters. If no seed
then gives the real fingerprint, the slot declares `00000000` too. E48
covers this only as "where only a declared `00000000` could reach it".
"Declared" reads as the md1's own TLV, so this case, a record whose
fingerprint is `00000000` (§9 Q38), is not covered. Fix: "…or through a
`00000000` fingerprint, declared by the md1 or given by a record no
seed replaces (§9 Q38)". Mirror it in the new *Keys* text of I-1.

## Nit

### n-1: the FOLD report says "(19) … Already said by the fold", but the E45 ordering was new

`FOLD-e48.md` "Amendment": (19) is folded as already present, while
the member/address "read the card first" ordering is folded as answer
(i). That is fine, but the status (v) text does not say that E48 (19)
builds it (`member.rs:80-88`: `read_card` before the no-keys
`Failure::usage`). Optional: add "(E48 (19), as built)" to
(v).
