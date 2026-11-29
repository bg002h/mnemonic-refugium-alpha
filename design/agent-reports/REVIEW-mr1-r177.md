# REVIEW-mr1-r177 — fold of r176 into Q43 (mint from the public record)

C / I / M / N = 0 / 0 / 4 / 4

Scope: `git diff 08e77e9 HEAD -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4ymwbf`, with the r176 round's change
(`git diff HEAD~2 HEAD`, 07e149f) read line by line. Sites read in
full: status entry L4320-4435; §5c *Minting from the hot child's
public record* L10333-10640 (record, checks (a)-(i), kit notes,
passphrased parents, floor and history, `--hot-on`, tried children,
sharing form, closing sitting, risks (1)-(12)); §5c kit line L9955-9962;
§7 *Input and output* L12230-12260; `create` closing checklist
L13596-13622; `upgrade` synopsis L13684-13700, witness L13740-13770,
*The hot seat against the md1* L13880-13893, *The guardrail's
remedies* L14027-14046; `verify` card form L14065-14230 (`--against`
L14186-14228), `--seat-lines` form L14229-14240, parentage form
L14308-14400; §9 Q43 L17058-17093. External facts: FACTCHECK §2 and
its summary table (L189-200): Coldcard, Krux, Specter DIY and
Passport load a child before exporting its keys; Jade, SeedSigner and
BitBox02 show words only, so (f)'s "every signer checked that exports
a derived child's keys" holds. UI spec §4.1 `hot_child` (L310): the
app has no `upgrade`, so the companion note needs no `--against`.
Build (read only): `verify.rs` (`against` L39, its (0, 0) compare
L370-384 with `against_mixed` L122; `run_seat_lines` L239-258 refuses
`--against` and a card with `Failure::fail`). Every added line is
≤ 74 characters; no gendered pronouns; the new printed texts' quotes
and parentheses balance; placeholders in §7 are capitals (`MD1_CARD`);
"No wire change." holds (`verify` reads the md1 and writes nothing;
the remedies are text).

## Status of r176 findings

- **I-1: fixed** by route (a): the parentage form takes `--against
  <md1>` (synopsis L14311, gloss L14326-14328, usage list
  L12240-12243, Build impact (5)); `upgrade`'s checklist prints it
  (L13603-13605); step (4) refuses j < i only when the md1 keys or
  fingerprints the card's hot seat, and an `upgrade` card with no such
  hot seat is checked as a `create`'s (L14378-14387); §5c L10589-10593,
  status (6) and the tests agree. Two gaps the route leaves: M-3.
- **M-1: partly fixed** (L10390-10409): the guardrail text for a given
  card's seat of the child's letter, `--sibling-keys` compared after
  seating with the hot seat's excluded. This card's own seats are still
  sent the parent text, and the md1's hot seat in `upgrade` is not
  named as excluded: M-1 below.
- **M-2: fixed** (L14352-14355).
- **M-3: fixed** for (h), (i) and the tried child above i (§5c
  L10436-10441, §7 L14043-14046). (f)'s guardrail branch and (g)'s
  compromised refusal still give `create`'s remedies: M-2 below.
- **M-4: fixed** (exit 1 at L12241-12243, L14325-14326, Build impact
  (5)); wording of the usage-list sentence: N-3.
- **N-1: fixed** (L14352). **N-2: fixed** (L9958-9959). **N-3: fixed**
  (L17083-17091, r174 to r176); the r176 additions are not in its list:
  N-2. **N-4: fixed** (L13616-13617). **N-5: fixed** (L10391-10393).
  **N-6: fixed** (L12240-12243, L12547). **N-7: fixed** (L10381-10382;
  step (1) L14329). **N-8: fixed** (L10396-10399; Build impact (4)).

## Minor

**M-1. Check (f) still sends this card's own child-lettered seat to
the parent text, and does not name the md1's hot seat as excluded.**
L10396-10409. (i) The guardrail branch is "a match with a seat whose
letter is the record's child letter, on a given card"; a match on this
card's own seat (a `--keys` record or plate whose `--word1` or
`--seat-map` letter is the child's, or, in `upgrade`, an md1 seat,
which is this card's seat) falls to "these keys are seed <K>'s, not
child <len>/<i> of seed <L>: load the child on the signer before
exporting its keys", with K the child's own letter. The user did load
the child, exports again and gets the same refusal; the real case is
the child on this card's cold seat (§5c's guardrail, "a BIP-85 child
may fill only the hot seat"). (ii) In `upgrade`, (f) reads "the
Fingerprints TLV … of the md1 it reads", and the md1's entry at the
seat `--hot` names equals the record's fingerprint by design (risk
(11) requires it). "But a hot seat's" covers it only if a builder
reads the md1's `@j` as a hot seat, which the md1 itself does not
mark; read literally, every fingerprinted `upgrade` from a record is
refused. Fix: "a match with a seat, on this card or a given card,
whose letter is the record's child letter …"; and "the md1's seat
that `--hot` names excluded" after "of the md1 it reads".

**M-2. (f)'s guardrail branch and (g)'s compromised refusal give
`create`'s remedy in `upgrade` with `--hot`.** L10403-10404 "make a
new child above the floor on seed <L>'s signer" and L10419-10421 "this
is the thief's key: make a new child above the floor". In `upgrade`
with `--hot` the md1's hot child is kept (L10437-10438), so neither
remedy is possible; for (g) the md1's live wallet holds a thief's key,
so the remedy that protects funds is to move them now. The r176 M-3
fold lists only (h), (i) and the tried child. Fix: extend L10436-10441
and §7 L14043-14046 to "(f)'s guardrail branch, (g)'s compromised
refusal, (h), (i) and the tried child above i", the guardrail branch
taking §7 *The guardrail's remedies*' text ("move that card's funds
and give it up, or move this md1's funds with `create` …") and (g)
"`upgrade` keeps the md1's hot child, which is the thief's key: move
this md1's funds with `create` now".

**M-3. Step (4)'s `upgrade` branch: the md1 is not checked against
the card, and a witness-only md1 passes where the seed route
refuses.** L14326-14328, L14378-14387. (i) The form says the md1 is
"the md1 it upgraded, which step (4) reads", but not whether
`--against`'s own check (member (0, 0) against the md1, L14186-14228;
the build runs it at `verify.rs` L370-384) runs here. Without it, a
wrong md1 (another wallet's, or one given beside a `create` card) can
switch the branch either way: a `create` card refused "move its funds
with `create`", or an `upgrade` card passed. (ii) The branch keys on
"the md1 keys or declares a fingerprint for" the hot seat, mirroring
*The hot seat against the md1* (L13880-13893); but an md1 that does
neither leaves the hot seat "to the witness" (L13893), and the seed
route's child j then fails the witness (L13740-13770) while child i
passed it, so the record route passes "nothing to do" where `upgrade`
from seed L refuses, against the *default*'s stated reason "the record
and seed routes admit the same md1s". No funds are harmed (child i is
the md1's funded child, confirmed by the witness and the sitting), but
a builder cannot meet the stated rule. Fix: say the form runs
`--against`'s (0, 0) check first, in its texts, before step (1); and
either key the branch on "an `upgrade` with `--hot`", carried by
printing `--against MD1_CARD` only from an `upgrade` with `--hot`
(L13603) and refusing for any `--against` card with a hot seat, or
keep the present test and drop "the record and seed routes admit the
same md1s" for a witness-only hot seat, naming the case.

**M-4. `upgrade`'s md1 hot-seat refusal gives the seed route's advice
on the record route.** Risk (11) L10630-10632 points to §7 *The hot
seat against the md1*, whose texts (L13882-13889) end "(check
`--hot-child`, the history inputs and seed <L>'s passphrase)". From a
record no seed L is given and the history inputs do not choose the
child: the cause is the record (another child's words, another index,
the parent's keys, a wrong passphrase on the signer). Fix: from a
record, end those texts "(check that `--hot-record` and `--hot-key`
are of the child the md1's wallet holds, made on seed <L>'s signer
with its passphrase)".

## Nit

**N-1.** L10405-10407: the given-seed variant "… is seed <n>'s …"
leaves "these keys are seed <K>'s" with no K. Read "these keys are seed
<n>'s" there.

**N-2.** §9 Q43's fold list (L17080-17091) and its "§7 `create`'s
flags and parentage step" omit r176's additions: `verify`'s
`--against` for `upgrade` mints, `upgrade`'s record remedies and the
parent's-keys text at the sitting. Add them.

**N-3.** L12240-12243 puts an exit-1 refusal ("`--seat-lines` beside
it is refused, exit 1") inside the closed list of exit-2 usage errors,
and "it" may read as `--against`. Read "`--against` is taken there
…; `--seat-lines` beside `--hot-record` is a refusal (exit 1), not a
usage error".

**N-4.** L13604-13605: "MD1_CARD … first in the gloss" puts it before
"MR1_CARD this card", the reverse of the command's order. Read "after
'MR1_CARD this card; '".
