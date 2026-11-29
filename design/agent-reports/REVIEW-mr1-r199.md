# REVIEW-mr1-r199: journeys round 6 spec items, r198 fold (e15d5c41)

Counts: 0 / 3 / 7 / 5

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (status
entry "Journeys round 6 spec items", L4957-5127, and its body edits),
with the r198 fold `git diff HEAD~1 HEAD` checked word by word. Build:
`/home/claude/mr-build`, interim at `528d361c` (GREEN `c7d7a395`).
md-codec: `/home/claude/descriptor-mnemonic/crates/md-codec/src/identity.rs`
L146-191 (an xpub, and a fingerprint, go into `WalletPolicyId` only
where the card carries them: confirmed). Line numbers are HEAD's.

## Per-r198-finding table

| r198 | Verdict | Note |
|---|---|---|
| I-1 `WalletPolicyId` at an unkeyed seat | Fixed | §2 L5582-5586, §4 L7056-7060, §5c L9975-9982, L10035-10039, status, build (1) |
| I-2 stranger-seed vector | Fixed | L9465-9472 |
| I-3 flag reuse | Fixed (recommended option, stricter: no override) | New issues: I-1, I-3, M-6 below |
| M-1 checklist command | Partly fixed | Two of the three named sources do not work: M-1 |
| M-2 checklist order | Fixed | L14859-14861 |
| M-3 §4 "path alone" | Fixed | L7057-7058 |
| M-4 §2 records | Fixed | L5586-5587 "such a seat" |
| M-5 "seat key:" numbering | Fixed | "every other verb", both sites |
| M-6 J4 §5 texts | Fixed | All four quoted texts exist (L9903, L9918, L9933, refusal at L9920s) |
| M-7 §1a note | Fixed | L5433-5437, L5456-5463 |
| M-8 interim | Fixed | Matches `528d361c` `verify.rs` L497 and `seating.rs` `untied` (records included, `member`/`address` warning) |
| M-9 two vectors | Registrability fixed; r21 I1 now states a wrong outcome | I-2 below (the fix r198 proposed was wrong) |
| M-10 bag `mk encode` lines | Fixed for `upgrade` sets | "the creator holds every seed" overreaches, and the status contradicts (13)(b): M-4 |
| N-1 Q48 | Fixed | L18630-18640 |
| N-2 `00000000` reason | Fixed (both sites) | |
| N-3 two texts | Fixed ("in place of the report's filled line") | |
| N-4 nested placeholder | Fixed | |
| N-5 warning clause | Moot (clause removed with the flag reuse) | |

## Lost-text check

Word-sequence diff HEAD~1 → HEAD (`>` markers stripped, difflib over
whitespace tokens): 134 delete/replace opcodes. Each is an r198 edit
or a word moved across a line break by the status reflow. Deletions of
substance, all deliberate: "(as checked 'only as strongly as on a
keyless card', above)" (superseded by the any-stub rule; the sentence
at L5567-5569 that it pointed to stays), the old `--accept-unconfirmed-
seeds` warning text "nothing on this card ties the keys of seats
@<list> …" (the flag no longer covers untied seats), "`plates.rs`
`check_stubs` records which stub each plate matched" (r198 I-1's fix),
"its keyed form" and "the line needs" (reworded). **No text was lost.**
3b709c15 → HEAD~1 was checked by r198; nothing from it was dropped
in this round.

Style: no added line exceeds 74 characters; no gendered pronoun;
backticks and double quotes balance in every changed paragraph.
Ragged lines: N-1.

## Funds-safety walk

- **Address hand-out paths.** `member` and `address` (no
  `--for-spend`) refuse an untied seat with no matching
  `--seat-check`, whatever else is given (L10155-10156, L15806-15810);
  `--accept-unconfirmed-seeds` does not lift it. `export` and
  `member --for-spend` print the line only: right, since both emit
  `"active": false` descriptors (L12477, L16811) and `--for-spend` is
  not for receiving; the heir file is `export`'s. `current` takes no
  keys; `create`'s first addresses are the hot child's BIP 86 ones.
  `upgrade`'s sweep print hands out an `mr address` command that now
  refuses on such a card (safe, but see M-3). No path hands out an
  untied seat's address without a matching value. The one weakness is
  that the refusal itself prints a paste-ready value taken from the
  plate under suspicion (I-3).
- **Who supplies values.** Creator with every seed: no untied seat,
  none needed (served). Creator without some seed, co-signer, open
  heir, helper, executor: kit notes. Sealed heir: bag sheet. Executor-
  mode heir: none, but its flow is `verify` then `export` with the
  executor's kit, which carries values for every seat; not broken.
  Every role also gets the value from the refusal, or from
  `verify --keys` per plate, so nobody is locked out.
- **Passphrase test.** sc = SHA-256("mr1/sc" ‖ chain code ‖ key),
  80 bits (L1132-1134): a hash of the seat's account xpub, so with the
  seat's seed it is an offline passphrase test. Kit notes give it only
  for seats the kit holds no seed for, and the kit already holds that
  seat's plate (the xpub) or nothing of its seed; the hot seat is safe
  too (the creator's kit holds no hot-seat plate; an heir never lists
  the parent). The exclusion holds; N-4 asks for the hot-seat wording.

## Important

**I-1. The differing-value refusal quotes an 80-bit value the user
typed, which §7's output allowlist (owner ruling, E47) does not
admit.**

Where: §5c L10162-10165, "seat @<i>: plate <k> has sc:<x>, not the
sc:<y> given with `--seat-check`: …"; §7 L13139-13141.

<y> is the user's text. The allowlist (L13512-13527) quotes typed
text only when it parsed as one of its listed types; a seat check is
not among them, and "Every quoted value has a bound … at most 64 bits
of it" (L13561-13563); 20 hex digits are 80 bits. A user who pastes 20
hex digits of something secret into the slot sees them echoed.

Fix (L10163-10164): "seat @<i>: plate <k> has sc:<x>, not the value
of `--seat-check` <p>: a different key; check the plate against its
label, and the value against the seat holder's", <p> the value's
position, as E47 names values. Alternatively add the seat check to
the allowlist, which needs the owner, since the list is an owner
ruling. Also give the usage error E47's parser form (N-3).

**I-2. The r21 I1 vector now says `verify` passes, but seat H's seed
is unconfirmed, so `verify` fails.**

Where: L9801-9808, "`verify` ends 'verify: passed, but seats @0, @1,
@2 are only filled: …' (review r198 M-9)". Status L4997 cites it.

The card is `--no-fingerprints`; seed H fills seat H; no record or
plate of seat H is given (an heir kit holds no plate of its own
seat). §7 `verify` L15406-15410: "Every seed-supplied seat must be
confirmed … `verify` fails otherwise", "seat @3 is not confirmed: give
its device record or mk1 plate with `--keys`". (r198 M-9 proposed
this sentence; it was wrong.)

Fix: "`verify`, given seat H's device record too, ends 'verify:
passed, but seats @0, @1, @2 are only filled: …' (without it, it fails
'seat @3 is not confirmed: …'; with the kit notes' `--seat-check`
values for seats @0, @1, @2, it ends 'verify: passed')". Build (1)'s
test list already names this vector.

**I-3. The untied-seat refusal prints a ready `--seat-check` argument
taken from the plate under suspicion, and does not point to the kit
notes' value. That undoes the check against a swapped plate that the
flag was added for.**

Where: §5c L10157-10161, "…: compare this seat check with the seat
holder's, then give it as `--seat-check @<i>=sc:<x>`", <x> the
filling plate's seat check; reason L10170-10171 ("catches a plate
swapped later").

A plate swapped after `create` is caught only when the run is given
the kit notes' value. A run without it gets a refusal, and the
refusal prints the swapped plate's own value in pasteable form. The
easy path out of the refusal is to paste it, and that run hands out
an address for the foreign key. The notes already hold the right
value, but the refusal never mentions them.

Fix: "seat @<i>: filled by plate <k>, sc:<x>, but nothing on this
card ties this key to this wallet: give the `--seat-check` value your
kit notes give for seat @<i>; if they give none, compare sc:<x> with
the seat holder's first, then give theirs", with no ready
`--seat-check @<i>=sc:<x>` string. The same applies to the
`--no-fingerprints` warning's "which the kit notes give" (L10024),
which is already right.

## Minor

**M-1. Two of the checklist step's three sources for a holder's own
seat check do not work.**

Where: L10057-10060, "a holder reads their own from the `mr member` or
`mr address` refusal their seed's run prints, or from `mr verify
--keys` with a plate of their seat".
- A holder's kit holds no plate of their own seat (§1a's one rule),
  so `verify --keys` "with a plate of their seat" is not available at
  that kit. `verify --seeds` prints no seat check for a seed's seat
  (L15330-15340).
- A run given the kit notes' values, as the notes tell the holder to
  do, is not refused, so it prints no refusal.

`member --as policy` prints every seat's seat check on a passing run
(L15999-16014).

Fix: "a holder reads their own from `mr member MR1_CARD --as policy …`
with their kit notes' `--seat-check` values (it prints every seat's
seat check), or from the refusal a run without them prints".

**M-2. `verify`'s closing line and its reason are stale now that kit
notes carry values.**

Where: L15426-15433, "compare its seat check with its holder's" and
"a kit of such a card, as `create` printed it, has no other check to
pass".

The kit, as printed, now carries `--seat-check` values, and with them
`verify` ends bare "verify: passed".

Fix: the line ends "…; compare its seat check with its holder's, and
give it as your kit notes' `--seat-check`". The reason becomes "exit
0, since the failures above are a closed list and a run without the
notes' values must still pass on a correct kit".

**M-3. `upgrade`'s exact sweep print hands out an `mr address` command
that refuses on a card with an untied seat.**

Where: §6 L12417-12421 ("the `mr address` command for the
destination"), status E48 (m) L2758-2760 ("names `--keys <mk1…>` only
on a card with an unkeyed seat"). This happens in the time-critical
case where the heir path is open now.

Fix: on a card with an untied seat possible, the printed `mr address`
command adds "`--seat-check @<i>=sc:<x>`" for each untied-possible
seat the run's keys give, as the kit notes do. Add it to build (1)
with a test.

**M-4. The broken-bag step overreaches and leaves the new bag sheet
without its values. The status contradicts item (13)(b).**

Where: L8998-9009, status L5044-5047, build (13) L5117-5119.
- "the creator holds every seed" holds only when the creator lists
  every seed (§1a L5166-5167, "normally"). A bag plate of a seat whose
  seed the creator does not hold (a co-signer's) cannot be minted
  "from your seeds". The creator's kit holds that seat's plate.
- On a `--no-fingerprints` card the sealed heir's sheet carries the
  `--seat-check` values (L10041-10043). "a new re-mint sheet" does not
  say the new sheet carries them.
- Status (13)(a), "no `mk encode` line kept in the creator's kit",
  contradicts (13)(b), where the creator's kit notes carry one.

Fix (L9000-9002): "…the mk1 plates minted again from your seeds at an
offline sitting, or, for a seat whose seed your kit does not hold,
from your kit's mk1 plate of it, … a new re-mint sheet (with, on a
card without fingerprints, the seat checks `mr verify --keys` prints
for the new plates)". At L9008: "for the bag's plates of its own
seeds". Status (13)(a): "no `mk encode` line for the bag's plates
kept in the creator's kit".

**M-5. The `--seat-check` rules leave three cases open.**

Where: §7 L13138-13144, §5c L10162-10165, §7 `verify` L15433-15435.
- "a seat past the card's last … is a usage error (exit 2)". The seat
  range is known only once the card is read, and "a slot the card
  lacks" is a refusal that exits 1 (L13389-13391). Say it is checked
  after the card is read, as E48 does for `member`'s no-keys usage
  error (L13386-13389), or make it exit 1.
- The differing text names "plate <k>" only. At a seed-filled seat it
  should read "seed <n>", at a record in `verify` "record <k>", and at
  a keyed seat "the card's xpub". The seed case is a useful
  wrong-passphrase check.
- A value for a seat that nothing fills (`verify`, a missing seat) is
  not covered. Say "at a seat nothing fills, it is refused as
  differing" or "ignored".

**M-6. The kit notes say "give it to every `mr member`", but
`member --for-spend` rejects the flag.**

Where: L10045-10046 against L13144-13145 ("`export` and `member
--for-spend` do not take it"). An heir who follows the note on the
spend path gets exit 2.

Fix (recommended): `export` and `member --for-spend` accept it and
refuse a differing value; they never refuse an untied seat that has
none. Or the note reads "every `mr address` and every `mr member`
without `--for-spend`".

**M-7. Build impact (1) misses tests for several rules, and "every
verb" is too broad.**

Where: L5070-5085. Add tests for:
- the refusal's "seat @<j>: filled by seed <n>, sc:<x>" lines;
- `verify` ending bare "passed" with matching values;
- a differing value at a seed-filled seat;
- an out-of-range seat (M-5);
- `--seat-check` given to `export` and to `member --for-spend`;
- the sweep print (M-3).

"every verb refuses a differing one" → "each verb that takes it
refuses a differing one".

## Nit

**N-1.** Ragged lines in the reflowed status: L4960 "> Each item,
with its decision:" and L5091 "> are not in it; (2)". Join each with
the next line.

**N-2.** The synopses (L15318, L15765, L16112) write `sc:<hex>`, and
§7 L13134 writes `sc:<20 hex>`. Use one form.

**N-3.** The usage error at L13142-13144 lacks E47's parser form
"invalid value for '--seat-check <@I=sc:HEX>' at position <p> (not
echoed): …" (compare `--digest`, L15440-15443).

**N-4.** L10043-10044, "for each seat a plate or record would fill
that the kit holds no seed for". On a card with only some seats
untied-possible, this also covers fingerprinted seats, where the
value is harmless but noise. Write "for each untied-possible seat
…, a hot seat counting as held when the kit holds its parent or its
child".

**N-5.** L5461, "unless the kit's card note above already prints": the
verb has no object. Write "unless the kit's card note above already
prints in its notes".

## One line per finding

- I-1 the differing-value refusal quotes the user's 80-bit `sc:<y>`, outside §7's E47 allowlist (64-bit bound); name it by position.
- I-2 the r21 I1 vector's `verify` cannot pass: seat H's seed is unconfirmed on a `--no-fingerprints` card with no record (r198 M-9's fix was wrong).
- I-3 the untied refusal prints a ready `--seat-check` from the suspect plate and never points to the kit notes' value, undoing the swapped-plate check.
- M-1 the checklist's sources for a holder's own seat check fail (no own plate; no refusal with the notes' values); use `member --as policy`.
- M-2 `verify`'s closing line and "no other check to pass" reason are stale now that kit notes carry values.
- M-3 `upgrade`'s exact sweep `mr address` command lacks `--seat-check` and refuses on such a card.
- M-4 bag re-make: "creator holds every seed" overreaches, the new sheet's values are unstated, and status (13)(a) contradicts (13)(b).
- M-5 `--seat-check` range check vs exit 1 for "a slot the card lacks"; differing text names only plates; unfilled seat unspecified.
- M-6 kit notes say "every `mr member`", but `member --for-spend` rejects the flag (exit 2).
- M-7 build (1) misses tests (seed sc lines, bare pass, seed-seat mismatch, range, for-spend/export rejection, sweep); "every verb" too broad.
- N-1 ragged status lines L4960, L5091.
- N-2 `sc:<hex>` vs `sc:<20 hex>`.
- N-3 the usage error lacks E47's "(not echoed)" parser form.
- N-4 kit-note scope should be untied-possible seats; say how the hot seat counts.
- N-5 "already prints" has no object (L5461).
