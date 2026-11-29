# REVIEW-mr1-r175 — fold of r174 into Q43 (mint from the public record)

C / I / M / N = 0 / 1 / 7 / 8

Scope: `git diff 08e77e9 HEAD -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4ymwbf` (a281c58 draft, d269c1d r174 fold),
read in full: status entry L4320-4405; §3 L5195-5222; §5c L9494-9606,
L9629-9944 (floor, history, `--compromised`, `--first-hot-child`,
parent confirmation, hint, one device one child, kit notes) and the
new block L10303-10550; §5c *Questions on stdin* L10100-10127; §7
`create` synopsis L12445-12450, `--keys` L12452-12475, record
paragraph L12984-13006, usage errors L13042-13053, *Hot child* report
L13465-13479, closing checklist L13480-13514, `upgrade` synopsis
L13587-13589, `upgrade` remedies L13919-13936, `upgrade` hot seat
L13665-13690, vector L8507-8530, usage-error list L12142-12160,
`verify` parentage form L14198-14270; §7a step (3) L16184-16210; §9
Q43 L16928-16961, Q44. External facts checked against
FACTCHECK-mr1-q43-bip85.md §1-§3 (BIP 85 path all hardened, HMAC then
PBKDF2 into a new master, signer menus and load support) and RECON.
UI spec §4.6.1, §4.6.4, §4.6.5 and table L310; plan M0d (L1031-1061),
M0e. Build: `mr-codec/src/history.rs` (`hot_on_plan` L842-981,
`creator_notes` L1438-1466), `mr-cli/src/create/uprun.rs`
`hot_seat_check` L437-470, `verify.rs` (no passphrase handling).
Every added line is ≤ 74 characters; no gendered pronouns; brackets
in the three synopses balance; quotes and parentheses in the new
printed texts balance; "No wire change." holds (the sharing form
writes §3's existing 23-bit child entry; `verify` writes nothing).

## Status of r174 findings

- **C-1: fixed.** (g) L10377-10384 applies the online floor only
  without `--hot-on`; *`--hot-on` with a record* L10412-10435 holds i
  at the history floor with §5c's rules; §7 L12992-12994, the status
  entry (3) and `verify` step (4) L14247-14257 agree; the S-then-V
  vector is added (L10429-10435) and in Build impact (6).
- **I-1: fixed.** §5c L9521-9526 names the sharing-form exception; the
  sharing paragraph L10477-10491 admits by entry equality, makes
  history only by the answer, gives the "no" refusal text, and derives
  the letter when seed L is given; §7 L12958-12960 agrees.
- **I-2: fixed.** Step (2) L14221-14237 binds record to entry and
  compares the hot seat key with the Pubkeys TLV key and the given
  plate; the checklist L13495-13512 fills the record's values in,
  quoted, and prints fp and first address, which the pass line
  repeats.
- **I-3: fixed.** (e) L10356-10371 adds the fingerprint (and key)
  cross-check with both texts; risk (4) L10531-10538 now says what
  only the sitting catches. The device-line fingerprint was not added
  (a "consider"; acceptable).
- **I-4: fixed in substance.** Build impact L4394-4397 names
  `mr-m11-passphrase-prompt` as the prerequisite; the companion note
  L4399-4402 says the app's sitting runs the whole form. Residual:
  M-7.
- **M-1: fixed** (L10449-10453). A cross-length gap remains: M-1.
- **M-2: fixed** (L10351-10354, L10440-10456).
- **M-3: fixed** (L10322-10333).
- **M-4: fixed** (L10345-10384, L13042-13047). Residual order gaps:
  N-2.
- **M-5: fixed** (L10338-10341).
- **M-6: fixed** (L13499-13512).
- **M-7: fixed** (L10393-10397).
- **M-8: fixed** ((a) L10473-10475; (b) L9902-9906).
- **N-1: fixed** (L10375). A like case remains in `verify`: N-1.
- **N-2: fixed** (L10405-10407 with L10107).
- **N-3: fixed** (L10436-10438). Residual wording: N-7.
- **N-4: fixed** (L4389-4390).

## Important

**I-1. A record run writes no "newest hot child" kit line, so later
creates lose its history.** §5c L9928-9934: "a `create` whose child
comes from the search prints into the creator's kit notes 'newest hot
child of seed <L> known to this create …'". The record run has "no
search" (§7 L12992; §5c (g) L10377), and the fold never says which
kit-note line it writes. The build keys the line on `from_search`
(`history.rs` `creator_notes` L1449-1458; a non-search plan writes the
"shares child" lines instead), so a faithful mirror writes no newest
line for a record child, or a "shares child" line naming no set. That
line is what §5c's history rule tells the owner to follow when the
card is lost ("seed <L>'s newest hot child is the one with the
highest index among these lines"): without it, a later `create`
given the highest remaining line or its `--retire-child` sits below
i, and its search can take child i again, the record child, on a new
device, and after a theft of that device, the thief's key. Fix: in
the record paragraph (§5c L10386-10388, §7 L12995-13006), say that a
record run without `--hot-on` writes the same "newest hot child" line
as a search child (it is a new child above the floor), and one with
`--hot-on`, either form, the "shares child" line; add to Build impact
(2)/(3) that the plan's `from_search` (or a new flag) is set for a
record child, and a test that a record mint's kit notes carry the
newest line.

## Minor

**M-1. The tried child's letter test also runs at the other length.**
L10449-10453 refuses a tried child above the online floor "whose
letter is free on this card … so its letter did not pass it over".
The search runs only at `--hot-child`'s length, so a child tried at
the other length (a user who tried 12/3, then chose 24 words and took
24/4) was never passed over by its letter, yet is refused with "check
its word 1", which has no remedy. Fix: apply the letter test only to
tried children at `--hot-child`'s length; a tried child of the other
length below i is admitted and listed.

**M-2. The sitting's mismatch text blames the mint for what may be the
sitting's own typo.** Step (2) L14231-14236: "the child was made from
another seed, at another index or with another passphrase than seed
<L>'s given here: before any deposit, make child <len>/<i> again …,
mint again and engrave again". Step (1) checks only that a passphrase
is present, not its value, so a mistyped passphrase or seed word at
the sitting gives the same text, and the remedy (re-derive, re-mint,
re-engrave) repeats the failure. Step (3)'s refusals (L14245-14246)
can fail the same way (a wrong passphrase disproves every card). Fix:
lead with "first check seed <L> and its passphrase as typed here; if
they are right, the child was made …", as §5c's disproof texts do
("seed <n> is not that card's parent, or its passphrase is missing").

**M-3. The parentage form's usage errors and flag combinations are not
given.** L14198-14214 say "a usage error exits 2" but list none.
Unsaid: a repeated `--hot-record` (tried values, "no tried values"),
`--hot-key` or `--hot-parent-passphrase` without `--hot-record`, the
parentage-only flags (`--retire-child`, `--compromised`,
`--first-hot-child`, `--hot-on`) in the card form, `--hot-record`
beside `--digest`, `--set-id` or `--against`, and which `--hot-key`
paths are required or accepted (the four accounts, this card's hot
seat, a `--hot-on` card's hot seat; one at another path?). Fix: one
sentence in the §7 usage-error list (L12142-12160), and the path set
by reference to §5c L10326-10333.

**M-4. `upgrade` from a record is looser than `upgrade` from seed L,
and the sharing form in `upgrade` is unsaid.** A seed-L `upgrade`
takes the search's index and refuses an md1 whose hot key is another
child (L8513-8517; `uprun.rs` `hot_seat_check`; L13919-13921 "no
search can take another"). A record `upgrade` takes the given i, so
an md1 whose child is at i above a free lower j passes online, and
the sitting passes it too ("nothing to do", L14252-14256). Either may
be intended, but the two routes now admit different md1s. Also,
`--hot-on` without `--hot` in `upgrade` (the sharing form) is neither
admitted nor refused. Fix: state for `upgrade` that the record route
admits the md1's child at any i above the floor (and say why seed L's
does not), or make step (4) refuse j < i for an `upgrade` mint; say
whether `upgrade` takes the sharing form.

**M-5. Build impact under-lists the sharing form and the hint.**
Status (4) L4386-4387 gives the sharing form as "the parser admits
`--hot-on` without `--hot`". The form also changes `hot_on_plan` in
seed-L runs (it returns `HotOnNoHotSeat` and `HotOnCannotConfirm` for
a named card with no hot seat, `history.rs` L863-893), needs the
own-card question and its "no" refusal for the named card, and the
new no-hot-seat hint (§5c L9902-9906) changes `hot_on_hints`
(`hot_seat` gate). The tried list changes `device_line`. Fix: name
`hot_on_plan`, `hot_on_hints`, `device_line` and `creator_notes`
(I-1) in Build impact (2), with tests: a seed-L sharing-form card, the
"no" refusal, and the no-hot-seat hint.

**M-6. The parent's own keys given as the record is the likeliest
mistake, and its online catch is unnamed.** On Coldcard and Passport
the child must be loaded as the temporary seed before exporting keys
(FACTCHECK §2: key "0" to switch); exporting without it gives seed
L's xpubs and fingerprint under a correctly typed child word 1. Where
seed L fills a seat here or on a given card, its fingerprint is
known, and the run is refused only by the same-seed or cross-card
guardrail in a text about seats, not about the record; where it fills
no seat, nothing online sees it, and the printed cheap-wallet
addresses are seed L's. Fix: compare the record's fingerprint with
every seat fingerprint and record of this run and of the given cards
before the guardrails, refusing "the record's fingerprint <fp> is
seat @<j>'s (seed <K>): these keys are not a child's: load the child
on the signer before exporting its keys"; add a risk (12) naming the
case and where it is caught (that check; else the device check and
the sitting).

**M-7. No rule for a build whose `verify` lacks the passphrase.**
r174 I-4 asked that, until `mr-m11-passphrase-prompt` ships, a record
run with `--hot-parent-passphrase yes` be refused or say the step
needs that build. The fold names the prerequisite only (L4394-4397),
so a build may ship record runs whose required step it cannot run,
and the app's §4.6.5 fallback (the child's own words) is now refused
by step (1). Fix: say the record flags ship with or after the prompt,
or that `create` refuses `--hot-parent-passphrase yes` until then.

## Nit

**N-1.** L14249-14250: the printed text "(<cause>, as §5c's skip print
names it)" carries a spec note inside `mr`'s output (as r174 N-1 did).
Move "as §5c's skip print names it" after the closing quote.

**N-2.** (b) L10351-10354: the hot value is chosen at `--hot-child`'s
length (L10440), so "and length" and `<len′>` can never differ; (b)
also drops "at `--hot-child`'s length". The order of the "no value at
that length" refusal (L10442-10443) and of the tried-child checks
within (a)-(g) is not said. Fix: "(b) … names `--hot-child`'s letter"
and place both, e.g. after (b).

**N-3.** A record run prints no words, yet §5c L9768 ("Before the
child's words"), L9907-9908 ("Beside the child's words") and §7
L13012-13013 (§1a "before the words") place prints by them; §7
L12996-12997 replaces "its words clause" without naming it. Say
"before / beside the hot-child line" and name "(the words are printed
on stderr)" as the clause replaced.

**N-4.** Risk (5) L10538-10539: "A child tried above i: refused online
when given" is true only at the other length; a same-length value
above i becomes the hot child (L10454-10456). Say so.

**N-5.** §7 L12453-12455 and L12471-12472 ("only the hot seat's key is
derived, from the hot child") are not amended for a record run, where
the hot seat's key is the record's. Add "(or taken from its public
record, §5c)".

**N-6.** Companion note L4397-4399: plan M0d's
`hot_public_record(words, index, hot_seat_path, network)` takes one
path, but a `--hot-on` record run may need the key at the named
card's hot seat path too (L10331-10332). Add it. Also the checklist's
"give seed <L>'s passphrase as `mr` asks" (L13507) prints for
`--hot-parent-passphrase no` too; drop it there.

**N-7.** L10436-10438: "Every signer's BIP-85 menu checked takes the
index as a free entry": BitBox02 offers a quick menu 0-4 before the
keyboard, and Passport pre-fills the next index (FACTCHECK §2). "takes
the index as typed (or pre-filled) digits".

**N-8.** The `create` synopsis writes `<letter>/<12|24>/<i>` (L12446),
the `verify` synopsis `<L>/<12|24>/<i>` (L14198) for the same value.
Use one.
