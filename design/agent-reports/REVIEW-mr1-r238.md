# REVIEW-mr1-r238 — re-check of the r237 fold (7c54e40d)

Reviewed commit: 7c54e40d ("spec: fold review r237").
Base: 09d8143a. Model: Opus (adversarial spec re-check).
Scope: `git diff 09d8143a 7c54e40d -- design/SPEC_refugium_mr1.md`
(+230/-206), read against `design/agent-reports/REVIEW-mr1-r237.md`
(0 / 1 / 2 / 5). Line numbers are in the spec at 7c54e40d.

Tally: 0 / 0 / 2 / 4

## r237 findings: disposition

| r237 | Status | Where |
|---|---|---|
| I-1 inverted condition | resolved: the rule is safe and decidable; its stated reason is wrong (M-1 below) | L15471-L15483, L6559-L6563, L6705-L6712 |
| M-1 "predate" branch | resolved: "otherwise, if ... no seat check for seat @<i> nor for any other seat", reason and test rewritten | L12264-L12268, L12284-L12291, L6715-L6716 |
| M-2 former-form "every verb" | resolved in all five named places; one Build impact line left (N-2) | L12318, L18769-L18770, L18860, L6601-L6602, L6705-L6706 |
| N-1 short lines | the named ones reflowed or left as allowed; two new ones (N-4) | |
| N-2 §5c cite | resolved: L12258 to L12364 is the whole refusal ("An **untied seat**" to "stays).") | L6645 |
| N-3 priced bound | resolved in both places ("2^66 ... evaluations", "about 2^67 compressions", "a hundred to a few hundred GPU-years") | L6515-L6518, L18753-L18756 |
| N-4 entry (1)(b) scope | resolved: "and the kit holds no seed for" | L6449-L6450 |
| N-5 orderings | resolved in §5c; not mirrored in §7 `--seat-check` (M-2) | L12341-L12347 |

## I-1 checked in detail

The §7 condition (L15471-L15476) and its negation are exhaustive: "every
dropped candidate has a value that differs in its key half" fails exactly
when some dropped candidate has every given key half matching, and since
that candidate was dropped, some value of it differs in its wallet half
alone; that case gets "; some seating matches every given key half, so a
key at another seat may be forged: do not deposit until each holder's full
value matches", and no "leave the value out". The entry (L6559-L6563:
"when no dropped candidate differs in a wallet half alone") and Build
impact (L6707-L6712) state the same condition. In r234's forgery (forged
key at a seat with no value, honest value at a given seat), the true
seating matches every given key half, so the clause is withheld whatever
the swapped candidates show. The build can decide it per candidate: it
already computes both halves of each given seat for each candidate
seating; it needs only to keep, per dropped candidate, whether any key
half differed (N-2). `member --for-spend` and single-candidate `export`
keep §5c's per-half texts, whose wallet-half text adds no bypass
(L12312-L12313). No place offers "or leave the value out" where a dropped
candidate differs in its wallet half alone: grep of `leave the value out`
gives L4987 and L6482 (the round-6 entry, superseded), L6545, L6556,
L6561, L6706 (entry), L12313, L12323 (§5c), L15463, L15471 (§7), all
consistent.

## Minor

**M-1. The I-1 reason asserts "a swapped candidate beside it always
differs in a key half", which is false; the Build impact test inherits
the gap.** L15481-L15483 (reason), L6709-L6711 (test).
A candidate differs from the true seating in the keys at the seats its
swap moves. A key half reads only its own seat's key, so a swapped
candidate differs in a key half only where a value was given at a seat
the swap moves. Example: plates A and B undecided between @1 and @2, the
only value given for @0 (a seed's or tied seat). Both candidates match the
key half at @0; the swapped one differs in its wallet half alone. Also a
three-plate group with a value at @1 has swaps that leave @1's plate in
place. The rule is still safe, since such a candidate itself withholds the
clause (conservative), but the reason claims the swapped candidates never
trigger it, and "so the true seating's evidence decides" does not follow
for this case. The test "a swapped candidate beside one that differs in a
wallet half alone" does not say the value sits at a moved seat, so it
could be built with a swap that differs in its wallet half alone too, and
then it would not test what I-1 is about.
Fix: at L15481-L15483 write "..., since a matching 64-bit key half can be
ground; a swapped candidate differs in a key half where a value was given
at a seat the swap moves, and where none was, it too matches every given
key half and withholds the clause, the safe side)". At L6710-L6711 write
"tested with a candidate whose swap moves the plate at a given seat beside
one that differs in a wallet half alone, and with a value given only at a
seat outside the undecided group".

**M-2. The new former-form ordering (r237 N-5) is stated in §5c only,
and its subject is ambiguous where it matters.** L12341-L12347 (§5c),
L15490-L15493 (§7 `--seat-check`), L15791-L15792 (§7 refusals list).
§7 `--seat-check`, the flag's normative entry, still says a prefix two
given cards share "is refused once the cards are read (exit 1), ... give
the full set id", with no exception for a former-form value; an
implementer reading §7 alone orders them the other way. In §5c, "a
former-form value whose set id prefix matches any given card names that
card" has no single "that card" in exactly the case the sentence is about
(two given cards share the prefix). And the reason "refusing is the safe
side" does not separate the two outcomes: both are refusals with exit 1;
only "the former-form text names the remedy" is a reason.
Fix: in §5c write "a former-form value whose set id prefix matches one or
more given cards is refused with the former-form text, before the refusal
of a prefix two given cards share (*default*, review r237 N-5: both
refuse, exit 1, and the former-form text names the remedy, a re-print,
which the full set id alone would not fix)". In §7 after "give the full
set id" (L15492) add "; a former-form value is refused with §5c's
former-form text first (§5c)".

## Nits

**N-1. The withheld text's label and summaries.** L15473-L15476 calls the
whole quoted text "§5c's wallet-half sentence", but only its tail ("do not
deposit until each holder's full value matches") is §5c's; "some seating
matches every given key half, so a key at another seat may be forged" is
new. The entry (L6561-L6562) and Build impact (L6709-L6710) give only that
tail, so a test written from Build impact would not check the forged-key
words. Also "some candidate's values differ in their wallet halves alone"
(L15473) reads as "all its values differ"; the reason's "a candidate whose
given key halves all match" (L15479) is the exact form. Fix: L15473 "when
some candidate's given key halves all match, by ..."; L15476 "ending as
§5c's wallet-half text does"; at L6562 and L6709 quote "a key at another
seat may be forged: do not deposit until each holder's full value
matches".

**N-2. Build impact (2) still has the unqualified former-form refusal and
no per-candidate bookkeeping.** L6678-L6679 "refusing one of 20 with the
former-form text" lacks r237 M-2's "naming a given card (one naming no
card given warned of and ignored)"; L6679-L6683 has `export.rs` refusing
"with the candidate-free text when there were several" without the two
endings or the need to keep, per dropped candidate, whether a key half
differed. Fix: add both there.

**N-3. The `member` cite ends one line late.** L6648 "`member` (L18684 to
L18861)": the old end L18836 ("values, are refused with §5c's former-form
text. The fully keyed") maps to L18860; L18861 starts the next test
("fully keyed `wsh(multi(2,@0,@1,@2))` ..."). Every other endpoint checked
lands on its old text shifted by the fold's growth (+7 before §5c, +8 to
+17 in §5c, +22 in §7 to L18731, +24 after). Fix: L18860.

**N-4. Two new short lines mid-paragraph.** L12322 (35 characters, "the
new value", in `export` and") and L15485 (53, "it, so refusing whenever
some candidate differs would"). No meaning changes; reflow if the
paragraph is touched again.

## Independent checks

- **Lost text.** Bag-of-words diff per hunk: every removed word is
  restored or replaced on purpose. Removed: the r236 M-2 test ("a kit
  whose seeds fill every seat ... not given the re-print branch"),
  replaced by the clause-order test r237 M-1 asked for; "unless every
  candidate differs in its wallet half alone" and its reason, replaced by
  the I-1 text; "over preimages of several blocks", replaced by the
  compression count. The 40-line entry reflow (L6436-L6475) and the
  32-line one (L6702-L6738) only add the intended words.
- **M-1 wording.** "otherwise, if the kit notes give no seat check for
  seat @<i> nor for any other seat of set <id>, they predate seat checks"
  and "if they give none for this seat only" partition the no-line-for-@i
  case. "otherwise" follows the own-seed clause, and since journeys r7 the
  notes give a value for every seat the card does not key and the kit
  holds no seed for, so a post-r7 kit lacks a line for @i only if @i is
  its own seed's, which "otherwise" excludes; the clause is now true when
  reached. This is sharper than r237's suggested "no seat of the card is
  your own seed's", which would have suppressed it for a kit holding a
  seed elsewhere.
- **M-2 grep.** `former`, `20 hex`, `every verb refuses`: L8777 and L9386
  concern other refusals; §7 L15498-L15501 already said "of a given card".
  Only L6678 is left (N-2).
- **Cites.** New review cites (r237 I-1 at L6563, L6712, L15476; r237 M-1
  at L12286, L6716; r237 N-5 at L12344, L12346) sit beside their text.
  All 21 "Cited by" ranges after the round-6 ones checked endpoint by
  endpoint at 7c54e40d; only N-3.
- **Style.** No added line exceeds 74 characters (counted in characters;
  five lines are 75 bytes because of "§"). No added line starts with a
  list marker or has a gendered pronoun; no miniscript changed.
  Backticks, double quotes and parentheses balance in the entry, the §5c
  bullet, §7 `--seat-check` and §7 `member` as before the fold. Each new
  *default* gives its reason (L12284-L12291, L12343-L12347,
  L15476-L15483).
