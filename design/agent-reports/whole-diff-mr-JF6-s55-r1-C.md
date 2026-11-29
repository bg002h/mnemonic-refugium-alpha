C=0 I=0 M=3 N=2

Scope: spec PR 55 item (d), the round lead. I read the code and did not run the binary. The tests the spec asks for exist and match the spec text. I checked the build line by line against the spec (e0f7b16, §4 *Missing and misplaced keys* and journeys-r6 item 4).

## Critical
None.

## Important
None.

## Minor
M-1 — crates/mr-codec/src/seating.rs:3787-3797 (`round_lead`): the same key can be named twice in <keys>.
- `keys` is filled seat by seat from the notes, with no dedupe.
- If two missing seats share an origin path (spec: possible on cards `upgrade` issued, §4 / Q31), one plate at another round of that path gets a round note under both seats. That gives "plate 1 and plate 1 are round 0's, and this card's seats @0 and @1 …".
- The spec says <keys> are "those keys' labels", so each key should appear once.
- Fix: skip a `ki` that is already in `keys`. Optionally add a row on an upgrade card with a shared path. Rare case, and the wording stays correct apart from the repeat.

M-2 — No test covers the lead in `verify` or `member --for-spend`. All the new jf6_s55_4 rows run only `member` and `address`.
- `verify` raises the error inside the seating code (`hands_out`). It is the only verb where `records_are_keys()` is true, so the "records" and "keys" kinds are never tested end to end.
- `member --for-spend` (SeatVerb::ForSpend) reaches the lead by another route: `Seating::round_lead` is saved in the non-hands_out branch (seating.rs:3978), then read back in `Seating::filled_descriptor` (seating.rs:1275, called from member.rs:266).
- From reading, both routes look correct. In particular, `seat.rs:524-534` refuses undecided or candidate seats for for-spend before `filled_descriptor` runs. Without that, `filled_descriptor` would count those seats as missing even though the lead's seat set leaves them out.
- The spec's test list does not require these rows. Suggest one `verify` row with only records ("records") and one with mixed keys ("keys"), plus one `member --for-spend` row with two round-0 plates.

M-3 — The coupling in M-2 is fragile. `filled_descriptor` builds its missing list as `seats[j].is_none()` (seating.rs:1252-1255). The lead was computed on `Seating::missing()`, which leaves out candidate and undecided seats (seating.rs:1198-1206).
- Today only seat.rs:524's for-spend refusal keeps the two sets the same.
- If a future verb reaches `filled_descriptor` with an undecided seat, the lead would print beside a "missing too" seat that has no round note. The spec says no lead in that case.
- Fix: in `filled_descriptor`, use `round_lead` only when the computed `missing` equals the set the lead was built from. Or store those seats with the lead.

## Nit
N-1 — crates/mr-cli/src/seat.rs:482-508: the other-coin override replaces the whole SeatMissing text.
- Case: the first missing seat has both a key at its path under the other coin and a round-0 key, and another seat has a round-0 key.
- The computed lead is dropped, and so are the other seats' "missing too" list and notes. This was already so before PR 55; the lead now joins what is lost.
- Ignore it, or keep `lead` and `also` in that branch.

N-2 — The build's recorded reading (a seat with a round note plus a note of another kind still counts, and only its round keys are named) has no test, as errata E56 item 3 admits.
- I judge it consistent with the spec. "Every one of them has a note on a key at its own seat index in another round" asks only that each seat has one such note, and "those keys" refers to the round-noted keys.
- It is also safe: the other kinds (the seat's fingerprint at another path, a pre-release 499', the other coin) all end by asking for this set's key too, or name the network. None contradicts "give this set's plates of those seats".
- A row with one mixed seat would pin the reading.

## Verified
- When the lead appears: at least two missing seats with the hot seat left out; every one of them has a note on a key at its own seat index in another round (one without makes it empty); exactly one (key round, seat round) pair across them. So mixed key rounds or mixed seat rounds (from `--round @j=R`) give no lead.
- Round numbers are `x/32` and `y/32` from the same `earlier` arm as the notes. "A later set" (key round above the seat's) gives a correct lead too.
- The hot seat is never among the lead's seats and its keys are never named. A missing hot seat that comes first still gets the lead before its own sentence, matching the spec's "before the first seat's sentence".
- <seats> follow seat order, each once (`missing` ascends). A seat given both a plate and a record is named once, with both labels in <keys>. Labels are per input ("plate 1, record 2"), so a key given as both a plate and a record is not merged wrongly.
- <keys> follow the notes' order: notes come seat by seat in `missing` order, then by key index, which is the same order the first-seat and "missing too" notes print in.
- Kind: always "plates" when `!records_are_keys()` (member, address, for-spend; spec "member"). Otherwise "plates" / "records" / "keys".
- No lead where the spec says none: one seat; another kind of note only; a seat with no note; `upgrade`, `export` and `create` warnings. `Enumerated` and the export seatings carry an empty `round_lead`.
- Seat maps where seat ≠ letter, out-of-order maps, or one seed in several seats do not matter: the lead names seat indices only.
- Nothing leaks: the lead holds only labels, round numbers and `@i`. No seat-check value, xpub or seed material.
- The `Box<str>` change for `mint`, `hot` and `lead`: both constructors are converted (`Box::default()`, `.into()`). `seat_missing_text` takes `&str` by deref. The text is unchanged except for the `{round_lead}` prefix. Errata E56 records the 128 → 160 byte reason.
- Manual 45-mr.md (toolkit f692e18f): the lead paragraph matches the binary's format and conditions. Its example string matches the build's text and the test literal.
- The spec's own list of item-4 tests matches the six jf6_s55_4 CLI rows plus the codec row `jf6_s55_4_lib_lead_comes_before_the_first_seat`.

Scratch files removed; no edits made.
