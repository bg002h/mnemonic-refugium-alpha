# REVIEW-mr1-r184: the parent's fingerprint, r183 fold (Q43)

C / I / M / N = 0 / 1 / 4 / 2

## Scope

The whole fold, `git diff af105f6 HEAD --
design/SPEC_refugium_mr1.md` at b25de4a (branch
`claude/project-thread-4ymwbf`), with the r183 fold
(`git diff HEAD~2 HEAD`) read closely: the status entry (~L4487-4561);
§5c the record (~L10476-10505), checks (a), (e), (f) (~L10506-10552),
*The parent's fingerprint* (~L10609-10677), risks (12), (13)
(~L10852-10864); §7 usage errors (~L12466-12474), `create`
(~L13315-13321, ~L13380-13385), closing checklist (~L13840-13846),
`verify` parentage form step (1) (~L14590-14626); §9 Q43
(~L17404-17410). Read against §5c *Cold seed* (~L10285-10300), the
seat-map refusals (~L7861-7911), "A given seed must fill a seat or
agree" (~L9145-9180), checks (f)-(i), the sharing form, `--hot-on`,
tried children, the sitting (steps (2)-(5)) and the owner rulings on
`00000000` and Q38 (~L2845-2870). Style: added lines all <= 74
chars; no gendered pronouns; backticks even; parentheses and double
quotes balanced per paragraph. "No wire change" holds.

## Status of r183 findings

- **I-1 fixed**: hot seats are left out of (2) and (4) (L10616-10620,
  L10633, L10655), the record and §7 `create` say so (L10484,
  L13318-13320), and both tests are listed. But the M-3 fold's
  ordering sentence re-opens part of it (I-1 below).
- **I-2 fixed** in the thread's direction: a seat of letter L with no
  known fingerprint is warned about, not refused (L10645-10653), Q38
  is not narrowed, and the sitting checks the seat by its key
  (L14612-14626); the dead `upgrade` remedy is gone with the refusal.
  Remaining remedy gaps at the sitting: M-2 below.
- **M-1 fixed** (L10642-10645: "never from this seat").
- **M-2 fixed** (two step-(1) texts, L14600-14612).
- **M-3 fixed for `upgrade`**, over-reaching for `create` (I-1).
- **M-4 fixed**: four refusal texts are now right (the none-known one
  became a warning); tests added. One sitting text untested (N-2).
- **M-5 fixed** (L12470-12471, L13383-13384).
- **N-1, N-2, N-3 fixed** (§2 cited; case rule at L10668-10669;
  FOLLOWUPS entry named, "to gain it").

## Important

**I-1. "`create`'s seat-map refusals … run before these steps"
pre-empts check (h)** (L10620-10623, status L4497-4498, Build impact
(2) "after the existing letter refusals"). `create`'s seat-map
refusals include "seats whose keys have different origin fingerprints
but share a letter" (L7880-7882), and in a record run the hot seat's
fingerprint and letter are the record's. So a record whose child
letter K is a cold seat's letter (1 time in N/16, the usual reason for
tried children), or is L while seed L fills a cold seat, is now
refused by the seat-map text "make a new seed for one of them with a
free letter" before (e), never reaching (h)'s right remedy "make child
<len>/<next> on seed <L>'s signer, and give child <len>/<i> too, as
tried". The user is sent to make a new seed where a new child would
do; the existing (h) tests for "seat @j's" and "seed <L>'s own" (seed
L seated) would now hit the seat-map refusal; and the new test "a
record of letter L refused by check (h), with the field and without"
holds only when seed L fills no seat. r183 M-3 asked only for
`upgrade`'s parent-letter refusal; (2) needs only that seats of letter
L other than a hot seat agree. Fix: "`create`'s seat-map refusal of
two seats of one letter with different fingerprints, among seats that
are not a hot seat, and `upgrade`'s refusal of a parent letter that
two seats share run before these steps; the seat-map refusals that
involve the hot seat's letter stay after (h), which names the remedy";
mirror in the status entry and Build impact (2); say in the (h) test
that the card has no cold seat of letter L.

## Minor

**M-1. Step (1)'s seat checks read as conditional on the field**
(L14595-14626). "With `--hot-parent-fp` given, it refuses … Otherwise
… Then, for each seat of letter L …": the warned-seat key check can be
read as inside the field's scope. The mint always had the field when
such a seat exists, but the sitting's syntax makes it optional, and a
user who drops it from the printed command would skip the only check
that catches another seed at a warned seat while seed L fills another
seat (the card form passes then: seed L fills a seat). Fix: "Whether
or not `--hot-parent-fp` is given, for each seat …"; and, for the same
reason, compare seed L's fingerprint with every known fingerprint of a
seat of letter L but a hot seat even without the field (refused in the
first text, without "`--hot-parent-fp <fp>`, which").

**M-2. The sitting's new texts lack the `upgrade` and `--against`
routes** (L14605-14626). (a) For a card an `upgrade` with `--hot`
minted, "choose a parent whose letter no other seed has, mint again
and engrave again" (both the field-carried text and the key-mismatch
text) cannot be met: the md1's hot entry keeps its parent letter, as
§5c's online tail says ("this md1 cannot be upgraded from this record:
move its funds with `create`", L10670-10673); add that tail when
`--against` is given. (b) "seat @<j> has letter <L> and no fingerprint:
give its plate or record in `--keys`" omits `--against MD1_CARD`,
which the paragraph itself lists as a key source (L14617-14618); and
`--against` is refused beside a card with no hot seat (step (4),
r178 N-2), so for an `upgrade` card without `--hot` the md1's key is
not a source at all: drop "or for an `upgrade` card the md1's given
with `--against`" to "or, for an `upgrade` card with a hot seat, the
md1's given with `--against`" and name it in the remedy.

**M-3. "the seats the mint warned about" is not the set checked**
(L14614). Seats whose fingerprint "the card's Fingerprints TLV and the
given `--keys` leave unknown" include, on a `--no-fingerprints` card
given no `--keys` at the sitting, seats the mint knew and compared.
Checking them by key is safe, but each is refused "… and no
fingerprint: give its plate or record" when the card has no Pubkeys
TLV either. Fix: drop the parenthesis, or say "(the seats the mint
warned about, and any whose fingerprint this sitting is not given)".

**M-4. Q43's summary still says such a seat is "refused before
engraving"** (L17406-17409): "required when the card has a seat of
letter L, so that a seat of that letter filled by another seed is
refused before engraving". Since the fold, a seat whose fingerprint is
not known is warned about and checked at the sitting, and a hot seat
is left out. Fix: "… a seat of letter L but a hot seat, so that one
filled by another seed is refused before engraving when its
fingerprint is known, and otherwise warned about and checked by its
key at the sitting (Q38 kept)".

## Nits

**N-1.** L10645-10650: the new warning has no "warning:" prefix,
which §5c's other stderr warnings carry ("warning: the terminal's echo
…", L10281); say where it prints and prefix it. In `upgrade`, "mint
with seed <L> in `--seeds`" reads "upgrade with seed <L> …".

**N-2.** Build impact (4) (L4545-4556) lists "the sitting's two
field-mismatch texts" and the warned seat refused and passed, but not
the sitting's "seat @<j> has letter <L> and no fingerprint: give its
plate or record" refusal, nor the online warning in `upgrade` for a
seat the md1 declares no fingerprint; add both.

## Checked and sound

- The motivating clash with a known fingerprint is refused online in
  `create`, `upgrade`, `--hot-on` with `--hot` and the sharing form; a
  field copied from the seat is caught at the sitting by the
  field-carried text, and dropped from the sitting it is still caught
  by `create`'s seat-map refusal at the mint (seed L seated) or the
  card form's "must fill a seat" rule (seed L not seated).
- A warned seat is caught at the sitting before the first deposit by
  seed L's key at its path; the warning's "mint with seed <L>"
  remedy is true (`create` refuses seed L of a seat's letter that
  derives no seat's key, L7891-7896).
- No legitimate mint is refused by the fold beyond I-1's wrong
  remedy: seed L seated, seed L not seated, `00000000` seats and the
  sharing form all mint.
- Q38 is not narrowed; the field (not a key record) is still refused
  at `00000000`, matching check (e).
- Exit codes: every new refusal exits 1, usage errors 2, the warning
  none; *default* with reasons at each site; placeholders as §7's
  convention; "No wire change" true.
