# REVIEW-mr1-r183: the parent's fingerprint in record runs (Q43)

C / I / M / N = 0 / 2 / 5 / 3

## Scope

`git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at 3da54f2 (branch
`claude/project-thread-4ymwbf`): the status entry "Record runs check
the parent's fingerprint, §9 Q43" (~L4482-4532); §5c *Minting from
the hot child's public record*, the record (~L10454-10476), checks
(a), (e), (f) (~L10477-10523), the new *The parent's fingerprint*
(~L10580-10633), risks (12) and (13) (~L10810-10817); §7 usage
errors (~L12422), `create` synopsis and *From the public record*
(~L12725, ~L13267-13274), `create`/`upgrade` usage errors
(~L13331-13336), the closing checklist (~L13795-13797), `upgrade`
synopsis (~L13890), `verify` parentage form (~L14515, ~L14546-14553);
§9 Q43 (~L17332-17337). Read against the rest of Q43 (record, checks
(a)-(i), floor and history, `--hot-on`, sharing form, sitting, risks
(1)-(12)), §1a/§2 letter and `00000000` rules (~L4880-4930,
~L5060-5110), the owner rulings on `00000000` and Q38 (~L2845-2870),
§5c *Cold seed* (~L10260-10275), the seat-map refusals (~L7860-7900)
and §7 `upgrade` *Keys* (~L14040-14075). Style: added lines all
<= 74 chars, no gendered pronouns, backticks even, parentheses and
double quotes balanced per hunk. "No wire change" holds: the field
is never written on the card.

## Important

**I-1. The hot seat is not excluded from (2) and (4), so both
pre-empt the right refusals** (L10591-10621). At check (e) the record's
letter is already this card's hot-seat letter (the record "replaces
one read of the derived child: its letter (seat map, …)", L10466).
(a) When the record's child has letter L (1 time in 16, the usual
reason for tried children), the hot seat is "a seat of letter L":
(2) demands the field, then refuses the hot seat's fingerprint (the
record's) as "another seed of letter L … choose a parent whose letter
no other seed has", before check (h) can give its right remedy "make
child <len>/<next> on seed <L>'s signer". Existing (h) test vectors
for "seed <L>'s own" letter in record runs would now hit (e) instead.
(b) When the record is seed L's own keys (risk (12)), the hot seat
(letter K) carries the field's fingerprint, so (4) refuses it as "one
seed has one letter: check seat @<j>'s letter (`--seat-map` or
`--word1`)", and the fold's new check-(f) text ("the record's
fingerprint <fp> is seed <L>'s own …: load the child on the signer")
is reachable only in the sharing form, which has no hot seat. Fix:
in (2) and (4) read "a seat … but a hot seat", as check (f) does
("every master fingerprint this run knows but a hot seat's"), for
this card's hot seat and every given card's; add tests: a record of
letter L refused by (h) with or without the field, and seed L's own
keys under `--hot` refused by (f)'s field text.

**I-2. The "no fingerprint known" refusal narrows Q38 and has a
dead remedy in `upgrade`** (L10600-10611). (a) Owner ruling Q38
(~L2862-2867): a key record whose fingerprint is `00000000` is
"warned about … never refusing it for that". Here such a record at a
seat of letter L is "known as none" and refused. Refusing is
defensible in a record run (nothing else can tell the seeds apart
before engraving), but it is a new refusal of a Q38 record and must
say so and offer a route that still mints. (b) In `upgrade` the
remedy "give its key with its master fingerprint in `--keys @<j>=`"
cannot be met when the md1 declares `00000000` at that seat: the
binding check compares a declared `00000000` as any fingerprint
("its fingerprint is the one the md1 declares, if any", ~L14070;
§2 ~L5092-5096), so a key with the real fingerprint is refused, and
the md1 cannot change. The same holds where the md1 keys the seat in
its Pubkeys TLV and declares no fingerprint, if `upgrade` takes no
`--keys` for a seat the md1 keys (§7 *Keys* takes `--keys` for
"every other seat"), and for a seat left to the seating witness
whose key the user does not hold. Fix: end the refusal with the seed
route, "…, or give seed <L> in `--seeds` in place of `--hot-record`",
in `upgrade` saying only that when the md1 declares `00000000` or
keys the seat itself; note in the status entry that record runs
refuse a Q38 `00000000` record at a seat of letter L (*default*,
narrowing Q38 for this route only, the seed route unchanged), so the
owner sees it.

## Minor

**M-1. The other-fingerprint text invites copying the seat's value
into the field** (L10603-10607). It prints <fp′> beside "check
`--hot-parent-fp`", and a user who believes the seat is seed L's
will paste <fp′>; the run then passes online and only the sitting
refuses, after engraving, the case the fold exists to prevent. Fix:
"… or read `--hot-parent-fp` again from seed <L>'s signer (never
from this seat), and check the passphrase".

**M-2. The sitting's step (1) remedy forces a needless re-mint**
(L14546-14552). The field is not on the card. When the card has no
seat of letter L, a mismatch is only a mistyped field, and "before
any deposit, mint again with seed <L>'s" sends the user to re-engrave
an identical card. Fix: with no seat of letter L, "… rerun this
check with `--hot-parent-fp <fp′>` or without it"; with one, keep
the refusal, since the mint's (2) then passed another seed's seat
(seating with seed L also refuses it).

**M-3. Order against `upgrade`'s existing letter refusal is unset**
(L10588, L10264-10275). `upgrade` already refuses `--hot-child <L>`
when two seats of letter L have different fingerprints or a role
lists `L#…`, "after the parent lookup". In a record run both that
and (2)'s other-fingerprint refusal can fire on one card. Fix: say
which runs first (that one, as it names the cause without the field)
and that (2) then sees one fingerprint for every seat of letter L.

**M-4. Build impact undercounts** (L4512-4528). "its four refusal
texts" is five (`00000000`, field missing, other fingerprint, none
known, other letter), besides (f)'s text and `verify`'s. Tests lack:
I-1's two cases; (4)'s given-card variant ("set <id>'s seat @<j>
…"); a seat whose record carries `00000000` (I-2); the sharing form
with a seat of letter L; a run with no seat of letter L passing
without the field; `upgrade` passing when the md1's TLV entry equals
the field; the usage errors (malformed, repeated, without
`--hot-record`) in `create`, `upgrade` and `verify`.

**M-5. "Repeated" is missing from the usage-error lists**
(L13334-13336, L12422). §5c (a) and the status entry make a repeated
`--hot-parent-fp` a usage error; §7 `create`/`upgrade` list only "a
malformed … `--hot-parent-fp` value", and §7's closed list names only
its absence of `--hot-record` for `verify`. Fix: add "or a repeated
`--hot-parent-fp`" in both, and state that `verify` takes the same
syntax (a malformed or repeated value, exit 2).

## Nits

**N-1.** L10590 "(§3: a `00000000` decides nothing)" and L10602
"known as none (§3)": the ruling lives in §2 (~L5084-5096, cited as
§2 elsewhere). Read "§2".

**N-2.** "eight hex digits" (L10480): say whether case matters and
how `mr` prints the value in its texts and the sitting command
(lower case, as the Fingerprints TLV prints, would do).

**N-3.** L4529-4531: the companion note names no FOLLOWUPS entry in
`refugium-wallet` (Q43's own cites `mr-gui-m0e-hot-child-public-
record`); name it, or the entry to add, so the UI thread finds it.

## Checked and sound

- The motivating clash (parent fills no seat, another seed fills a
  seat of letter L) is refused before engraving in `create`, `upgrade`,
  `--hot-on` with `--hot` and the sharing form; given cards' seats of
  letter L are rightly left out.
- Seed L filling a seat of this card passes with the field; the
  creator listing every seed is unaffected; the seat-letter flag is
  covered by "by its seat map or the seat-letter flag".
- A given seed of letter L cannot fill a seat in a record run ("a run
  giving both is refused"), so the omission of `--seeds` from (2)'s
  sources is harmless.
- Refusing a `00000000` field matches check (e)'s refusal of a
  `00000000` `--hot-key` record; the field is not a key record, so Q38
  is not touched by (1) (only by (2), I-2).
- Exit codes are given for every new refusal; *default* is stated with
  its reason at each site.
