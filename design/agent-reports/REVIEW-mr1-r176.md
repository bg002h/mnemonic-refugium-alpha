# REVIEW-mr1-r176 — fold of r175 into Q43 (mint from the public record)

C / I / M / N = 0 / 1 / 4 / 8

Scope: `git diff 08e77e9 HEAD -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4ymwbf` (a281c58 draft, d269c1d r174 fold,
812c39c r175 fold), with the r175 round's change
(`git diff HEAD~2 HEAD`) read line by line. Sites read in full: status
entry L4320-4420; §5c `--hot-on` rules L9612-9700, history floor and
`--compromised` L9649-9700, mandatory history input L9709-9800, parent
confirmation and hints L9874-9922, one device one child and the
retired list (kit lines) L9923-9960, the vectors to L10070, the new
block L10321-10620; §7 usage-error list L12207-12216, `create`
synopsis L12509-12513, `--keys` L12517-12537, record paragraph
L13050-13077, usage errors L13112-13122, *Hot child* report and
closing checklist L13538-13589, `upgrade` synopsis L13662-13664, hot
seat against the md1 L13848-13870, guardrail remedies L13995-14012;
`verify` card form L14030 and parentage form L14273-14356; §7a step
(3) L16275; §9 Q43 L17014-17046, Q44. External facts: BIP 85's
BIP-39 application path is hardened at every step and its entropy is
HMAC-SHA512 (key "bip-entropy-from-k") of the derived private key,
the words then stretched by BIP 39's PBKDF2 into a new master (BIP 85
text; FACTCHECK §1); signer load-and-export support against FACTCHECK
§2 and its table L190-200 (pinned commits). UI spec §4.1 table
L310-311, §4.6.5 L1901-1929. Build (read only): `history.rs`
(`confirm` L351, `floors` L477, `from_search` L654/824/966,
`hot_on_hints` L714, `hot_on_plan` L842-981 with `HotOnNoHotSeat`,
`HotOnCannotConfirm`, `device_line` L1389, `creator_notes` L1438),
`hot.rs` `hot_entry` L292, `create/uprun.rs` `hot_seat_check`
L437-470, `upgrade.rs` (`hot: Option<String>`), `verify.rs`
(`run_seat_lines` L243-263 refuses a card with `Failure::fail`, no
passphrase handling); build FOLLOWUPS `mr-m11-passphrase-prompt`
(open). Every added line is ≤ 74 characters; no gendered pronouns;
the new printed texts' quotes and parentheses balance; "No wire
change." holds (the sharing form writes §3's existing child entry;
`verify` writes nothing; the kit lines and refusals are text only).

## Status of r175 findings

- **I-1: fixed.** §5c *Its kit notes* L10419-10427 writes the
  "newest hot child" line without `--hot-on` and the "shares child"
  line with it, either form; §7 L13073-13075, status (1), Build impact
  (2) (`creator_notes`, `from_search` or a new flag) and the test list
  agree. Residual wording at §5c L9946: N-2.
- **M-1: fixed** (L10496-10503: the letter test only at
  `--hot-child`'s length; the other length listed, untested).
- **M-2: fixed** for steps (2) and (3) (L14310-14314, L14324-14327).
  A residual cause the step (2) text does not name: M-2 below.
- **M-3: fixed** (L12210-12216; path set at L14284-14286). One
  contradiction introduced with `--seat-lines`: M-4 below.
- **M-4: fixed in substance, not implementable as written.** The
  sharing form is refused in `upgrade` (L10549-10551, L13119-13121);
  step (4)'s `upgrade` branch (L14336-14342) needs an input `verify`
  does not have: I-1 below.
- **M-5: fixed** (Build impact (2) names `hot_on_plan`,
  `hot_on_hints`, `device_line`, `creator_notes`; tests added).
- **M-6: fixed** as check (f) L10377-10389 and risk (12)
  L10607-10610. Its text and inputs: M-1 below.
- **M-7: fixed** (L10427-10435, L13072-13073; Build impact test). Its
  place in the (a)-(i) order is unsaid: N-7.
- **N-1: fixed** (L14331-14332).
- **N-2: fixed** (L10369-10374).
- **N-3: fixed** (§7 L13060-13063 places every §5c and §1a print
  "before or beside that line").
- **N-4: fixed** (L10593-10596).
- **N-5: fixed** (L12518-12519, L12536-12537); see N-6 for the double
  parenthesis it leaves.
- **N-6: fixed** (companion note L4405-4408; checklist L13580-13581).
- **N-7: fixed** (L10483-10485).
- **N-8: fixed** in both synopses (`<letter>`); §5c and the checklist
  keep `<L>`, which are `mr`-filled values, acceptable.

## Important

**I-1. `verify` cannot tell an `upgrade` mint, so step (4)'s
`upgrade` branch cannot be built, and it is wrong for an `upgrade`
with no hot seat.** L14336-14342: "for an `upgrade` mint it refuses
instead … 'with seed <L>, `upgrade` would take child <len>/<j>, not the
md1's hot child <len>/<i>: …'". Nothing in the parentage form says the
card was minted by `upgrade`: the card carries no such mark (an
`upgrade` card's P is the md1's re-serialisation, §3 L5401, but is
not flagged), the checklist command `create`/`upgrade` prints
(L13570-13575) passes no md1, and the new usage-error list makes
`--hot-record` beside `--against <md1>` a usage error (L12213-12214),
the one flag that could carry it. A builder must invent a marker or
apply one rule to both verbs: either way something other than the
spec ships, and a `create` mint refused as an `upgrade` one would send
a funded user to "move its funds" needlessly. Second, `upgrade` takes
`--hot-child` without `--hot` (synopsis L13662; build `hot:
Option<String>`): that card's child is a new cheap-wallet child from
the search, as `create`'s, and a seed-L `upgrade` would take j and pass
(no md1 hot key exists to compare, `hot_seat_check` keys on the md1's
seat). The reason given, "no md1 hot key but child j passes", holds
only with `--hot`. Fix: (a) give the parentage form the md1 by `--against
<md1>` (lift that usage error for `--hot-record`, or add a dedicated
flag), have `upgrade`'s closing checklist print it, and say step (4)
refuses j < i only when it is given and `--hot` named a hot seat the
md1 keys or fingerprints; or (b) drop the branch and let both verbs
print "nothing to do" (the md1's child i is already live on its
device; indexes j … i − 1 are used up either way), amending the M-4
note at L10549-10551 and status (6). Add the chosen route to Build
impact (5) and a test.

## Minor

**M-1. Check (f) refuses the hot/cold guardrail's case with the wrong
remedy, and its `--sibling-keys` input is ambiguous.** L10381-10386: a
match of the record's fingerprint with "every seat fingerprint this
run knows but a hot seat's" is refused "these keys are not a child's:
load the child on the signer before exporting its keys". A match with
a given card's cold seat whose letter is the record's child letter is
risk (7), the child filling another card's seat (§5c L9617-9621,
"refused with no override when a fingerprint … decides"): the user did
load the child, reloads, and gets the same refusal, never the
guardrail's text ("a BIP-85 child may fill only the hot seat; make a
new child"). Separately, "each `--sibling-keys` record" is listed
unqualified, but a `--sibling-keys` record is bound to a seat only by
seating; in vector S/V (L10469-10475) S's `--sibling-keys` include the
child's key at S's hot seat, so a builder reading the list literally
refuses V. Fix: refuse with the parent text only where the matched
seat's letter is L or the seat is this card's; where its letter is the
record's child letter, refuse in the hot/cold guardrail's text with
"make a new child above the floor on seed <L>'s signer"; and say
`--sibling-keys` records are compared after seating, the hot seat's
excluded.

**M-2. The sitting's mismatch text omits the parent's-keys cause it
can see.** Step (2) L14310-14316. When the record is seed L's own keys
(risk (12)), the letter matches (word 1 was typed from the child) and
the first part that differs is "master fingerprint"; `verify` holds
seed L and can see the record's fingerprint equals seed L's own. The
printed remedy ("make child <len>/<i> again on seed <L>'s signer, mint
again") lets the user export the parent's keys again. Fix: when the
record's fingerprint is seed L's (with the given passphrase), print in
its place "the record's keys are seed <L>'s own, not its child's: load
child <len>/<i> on the signer before exporting its keys, then mint
again and engrave again".

**M-3. The record route's online texts in `upgrade` give `create`'s
remedies.** (h) L10404-10407 ("make child <len>/<next> on seed <L>'s
signer"), (i) L10410-10413 ("make the child at an index above <f>")
and the tried child above i (L10495-10496, "make the hot child at an
index above <j>") are impossible in `upgrade` with `--hot`, which keeps
the md1's child (L10549-10550). §7 `upgrade` *The guardrail's
remedies* (L13995-14012) replaces `create`'s remedies for seed-L runs
but was not extended. Fix: in `upgrade` with `--hot`, end these with
"`upgrade` keeps the md1's hot child, so this md1 cannot be upgraded
from this record: move its funds with `create`", as L14001-14004 do.

**M-4. `--seat-lines` beside the parentage form: exit 1 or exit 2.**
L14290 says it "is refused as beside a card", which the build does
with `Failure::fail` (exit 1, `verify.rs` L249-258: "`--seat-lines`
reads no card: …"); the new usage-error list L12213-12214 makes
`--hot-record` beside `--seat-lines` a usage error (exit 2). Fix: drop
`--seat-lines` from L12214, or say at L14290 that it is a usage error
there.

## Nit

**N-1.** L14314: `engrave again", (r175 M-2), <part>`: stray comma;
read `engrave again" (r175 M-2), <part>`.

**N-2.** §5c L9946-9947 still reads "a `create` whose child comes from
the search prints … 'newest hot child …'"; add "or from a record run
without `--hot-on` (below)" so the two sites read as one rule.

**N-3.** §9 Q43 L17043 cites only r174; the status entry cites r175
too. Add "and r175", and in the fold list check (f), the passphrase
refusal while `verify` takes none, the kit lines and `upgrade` taking
no sharing form.

**N-4.** Checklist L13584-13585: "the tried values and word 1 left
out, as the parentage form takes neither"; the parentage form takes
word 1 optionally (`[=<word>]`, L14273-14274). Read "takes no tried
value and needs no word 1".

**N-5.** (f) L10378: "on Coldcard and Passport a derived child must be
loaded … before its keys are exported": per FACTCHECK §2's table
(L195-197) Krux ("Load?") and Specter DIY ("Use now") also export a
child's keys only once loaded. Say "on every signer checked that
exports a child's keys (FACTCHECK §2)".

**N-6.** L12215-12216 leave "without" alone on a line, and L12519
gives two adjacent parentheses "(§5c, r175 N-5) (a key given …)".
Reflow; merge as "(§5c, r175 N-5; a key given for it must be …)".

**N-7.** The passphrase refusal (L10427-10435) and the `--hot-key`
path check in `verify` (L14284-14286) have no place in their stated
orders ((a)-(i); steps (1)-(5)). Put the first after (a) and the
second in step (1) or before it.

**N-8.** (f)'s list (L10381-10384) omits the fingerprints of other
seeds given in `--seeds`, and whether the md1 `upgrade` reads counts
as "a given card" (its cold seats' TLV entries should count). Name
both; the first is also caught by the same-seed guardrail, so this is
wording. Build impact (4) "the parser admits `--hot-on` without
`--hot`" should add "in `create`; `upgrade`'s parser refuses it".
