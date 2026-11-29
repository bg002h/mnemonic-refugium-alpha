# REVIEW-mr1-r185: the parent's fingerprint, r184 fold (Q43)

C / I / M / N = 0 / 0 / 1 / 3

## Scope

The whole fold, `git diff af105f6 HEAD --
design/SPEC_refugium_mr1.md` at b5378c6 (branch
`claude/project-thread-4ymwbf`), with the r184 fold
(`git diff HEAD~2 HEAD`) read closely: the status entry
(~L4483-4574); §5c the record (~L10485-10498), checks (a)-(i)
(~L10519-10607), *The parent's fingerprint* (~L10622-10696), risks
(12), (13) (~L10873-10883); §7 `create` (~L13330-13404), closing
checklist (~L13857-13878), `verify` parentage form step (1)
(~L14606-14653); §9 Q43 (~L17432-17440). Read against the seat-map
refusals (~L7874-7925), `upgrade`'s shared-parent-letter refusal
(L13366), step (4) and the owner's Q38 ruling. Style: added lines
all <= 74 chars; no gendered pronouns; quotes, backticks and
parentheses balanced in the touched paragraphs; placeholders in
capitals or <angle> form per §7's convention. "No wire change" holds:
the field is never written on the card.

## Status of r184 findings

- **I-1 fixed** (L10633-10640, status L4497-4501, Build impact (2)
  L4537-4540): only the non-hot two-seats-one-letter refusal and
  `upgrade`'s parent-letter refusal precede (e); the hot-letter
  refusals follow (h), which in a record run always fires first (its
  "free on the card" test leaves them nothing). The (h) tests now say
  "no cold seat of letter L" and add a cold-seat-letter child. One
  placement gap left by the narrowing: N-1.
- **M-1 fixed** (L14614-14625, L14632-14633): both the seat
  fingerprint check and the warned-seat key check run whether or not
  the field is given. Knock-on: M-1 below.
- **M-2 fixed**: (a) the `upgrade` tail (L14649-14653); (b) the
  `--against` key source narrowed to an `upgrade` card with a hot seat
  and named in the remedy (L14639-14649). Condition wording: N-3.
- **M-3 fixed** (L14635-14636).
- **M-4 fixed** (Q43, L17434-17439).
- **N-1 fixed** (stderr, "warning:" prefix, `upgrade` wording,
  L10664-10670).
- **N-2 fixed** (Build impact (4), L4561-4565).
- **Author's known leftover confirmed**: status item (4) not updated;
  folded into M-1.

## Minor

**M-1. Step (1)'s use of the field is described three ways**
(§5c L10684-10686; status (4) L4519-4525; Build impact (3)
L4542-4544; §7 L14614-14632). §7 now checks seed L against every
seat of letter L with a known fingerprint, field or not, and compares
seed L with the field only "with `--hot-parent-fp` given and no such
seat"; a field given at the sitting that differs from seed L while
seed L matches the seat passes silently (harmless: the seat, which the
mint matched to the field, is the stronger check). But §5c says step
(1) "refuses a seed L whose master fingerprint is not it", and status
(4) says seed L "must equal it", the re-mint text firing "when a seat
of letter L carries the field's fingerprint" (now: the seat's own
fingerprint), and checks only the seats "the mint warned about" (now
also any whose fingerprint the sitting is not given); none says the
fingerprint check runs without the field. Build impact (3) omits the
no-field check and the `upgrade` tails. Fix: in §5c, "whose step (1)
checks seed L's master fingerprint against every seat of letter L
whose fingerprint is known, with or without the field, and against
the field when no such seat is" (§7 `verify`, parentage form); mirror
in status (4), with "the seat's fingerprint" and "the seats the mint
warned about and any whose fingerprint the sitting is not given";
in Build impact (3) add "with or without the field" and "the
`upgrade` tails". (Or, if a disagreeing field should not pass, add a
refusal for it in §7; the rerun text's "mistyped at the mint" would
then need a "mistyped here" variant.)

## Nits

**N-1.** L10633-10640: the narrowing places only the two-seats-one-
letter refusal (and the hot-letter ones); the other non-hot seat-map
refusal, "equal fingerprint must go with equal letter" (P, L7901-7904),
is now unplaced relative to (e). With seat @1 of letter L and seat @2
of letter K both at fp F and the field F, either P's text or step (4)'s
"seat @2 has letter K but seed L's fingerprint" fires depending on
order; both are right, but tests need one. Say "`create`'s other
seat-map refusals among non-hot seats run before these steps too".

**N-2.** Status test list L4556-4557: "seed L's own keys under `--hot`
refused by check (f)'s field text" holds only when seed L fills no
seat known to the run; with seed L seated at fp F, (f)'s seat
comparison, listed first (L10543-10557), matches seat @j and prints
"… is seat @<j>'s (seed <L>) …". Add "the card having no seat of
letter L", or a second test for the seated case naming the seat text.

**N-3.** L14647-14653: the key-source variant "or its md1 with
`--against`" is chosen for "an `upgrade` card with a hot seat", which
presumes the sitting tells such a card without `--against`; the
"move this md1's funds" tail is chosen only when the card is "given
with `--against`". Run without `--against` (the checklist prints it,
but a user may drop it), an `upgrade` card then gets "choose a parent
…, mint again and engrave again", which cannot be met. Key both on the
same test: "For a card an `upgrade` with `--hot` minted (given with
`--against` or not), …", or, if the card cannot tell, say so and make
the key-source variant also conditional on `--against`.

## Checked and sound

- Check order: (a) syntax/usage errors, (e)(1) `00000000`, (e)(2)
  field required and seat-fingerprint equality, (e)(4) other-letter
  inequality, (f) record vs seats and field, (h) child letter. The
  non-hot two-letter refusal before (e) gives (2) one fingerprint per
  letter L; `upgrade`'s shared-parent-letter refusal leaves at most
  one seat of letter L. A record child letter equal to a cold seat's
  reaches (h)'s new-child remedy.
- Sitting step (1): with the field, a known seat mismatch gets the
  re-mint text, else the field rerun text; without it, the known seat
  check and the key check still run. Dropping the field or `--keys`
  at the sitting never lets another seed at a seat of letter L pass:
  an unknown-fingerprint seat with no key source is refused.
- Funds: two seeds of one letter on this card are refused online when
  the seat's fingerprint is known, else warned and refused at the
  sitting before the first deposit; a field copied from the wrong
  seat is caught by the sitting's seat text. No legitimate mint is
  refused: seed L seated, seed L not seated, `00000000` seats (warned
  only, Q38 kept), the sharing and `--hot-on` forms and `upgrade`
  with the md1's TLV equal to the field all mint.
- Owner's Q38 ruling kept: only the field's `00000000` is refused.
- §5c, §7 `create`, §9 Q43, risks (12)/(13) and the status entry's
  (1)-(3), (5), (6) agree; *default* with reasons at each site;
  exit codes 1/2 as stated; "No wire change." true.
