# REVIEW-mr1-r198: journeys round 6 spec items, r197 fold (b2e9fb7a)

Counts: 0 / 3 / 8 / 5

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (status
entry "Journeys round 6 spec items", L4957-5103, and its body edits),
with the r197 fold `git diff HEAD~1 HEAD` checked word by word. Source:
`/mnt/project-files/journeys/FIXLIST-r6.md`. Build: `/home/claude/mr-build`
at `df51398`, and the fix-list thread's interim, fetched at `528d361c`
(GREEN `c7d7a395`). md-codec: `/home/claude/descriptor-mnemonic`
`crates/md-codec/src/identity.rs`. Line numbers are HEAD's (b2e9fb7a).

## Per-r197-finding table

| r197 | Verdict | Note |
|---|---|---|
| I-1 `address`/`member` hand out an untied seat | Fixed | Refusal, `sc:` on the line, checklist step. The flag reuse raises I-3; the checklist's command raises M-1 |
| I-2 records in `verify` | Fixed | §5c L9931-9942, §7 `verify` L15337-15340, build (1) |
| I-3 keyed-card extension | Fixed as asked | But the asked-for "`WalletPolicyId` … ties them" premise is false for a partly keyed card: I-1 |
| I-4 typed vs stored numbering | Fixed for `create`, `upgrade`, `verify` | `member`, `address`, `export` unnamed: M-5 |
| I-5 `--accept-tip` and the anchor | Fixed (option b) | Matches spec L13211 and `tip.rs` `check_tip_against` (`TipBelowAnchor`, refused with no override when `enforce`, i.e. mainnet) |
| M-1 `00000000` seat | Fixed | §4 wording now contradicts step (1): M-3 |
| M-2 E56 | Fixed | E56 now exists (`528d361c`); the interim description is wrong: M-8 |
| M-3 canonical strings, `<the cause>` | Fixed | L12526-12530 |
| M-4 J5 N4 scope | Fixed | L7208-7212 and L15334 |
| M-5 xpub beside seed | Fixed in substance | §1a not updated and no note text: M-7 |
| M-6 J4 §5 kit note | Mostly fixed | The texts it "quotes" are not all `verify`'s: M-6 |
| M-7 several-seat form | Fixed | |
| M-8 build impact | Fixed | |
| M-9 manual sentence | Fixed | |
| M-10 Q48 and Q19 | Fixed | |
| M-11 new bag steps | Fixed | Where the `mk encode` lines come from on an `upgrade` set: M-10 |
| N-1 `00000000` reason | Fixed | The reason is slightly too narrow: N-2 |
| N-2 "if it has one" | Fixed (L10582-area, L16239-area, L16311) | |
| N-3 "as built" | Fixed | |
| N-4 ragged lines | Fixed by the reflow | |
| N-5 skip line's stream | Fixed ("on stdout") | |

## Reflow and lost-text check

- I compared word sequences with `>` quote markers removed (difflib over
  whitespace tokens; scratchpad `wd.py`). HEAD~1 → HEAD has 143
  delete/replace opcodes. Each one is an r197 content change, or a word
  that only moved across a line break: "label's", "(§5c,", "that",
  "tail" and "(§7" were deleted and then re-added next to where they
  were. In the reflowed status paragraph, no other word changed apart
  from the r197 edits. The author's claim holds.
- In 3b709c15 → HEAD, every deletion of pre-fold text is a deliberate
  rewrite: the status entry's old R6-1 clauses; "(P differs … input
  bits" → "(its strings differ … given md1's"; "does not … rule out" →
  "rules out (the latter, …)" at the Jade line L13782; "(`--horizon`)"
  → "(`--horizon <N>`)"; "seat a plate fills there" → "such a seat";
  "on a keyless card" and "with no Fingerprints TLV either" at L15236;
  "filled, never confirmed," at L15720. **No text was lost.**
- Style: no added line is longer than 74 characters. No added line has a
  gendered pronoun. Backticks and double quotes balance in every
  changed paragraph.

## Important

**I-1. A plate carrying the card's `WalletPolicyId` at an unkeyed seat
is not tied to that seat's key. The exemption for such plates, and the
claim that the `WalletPolicyId` "ties them", are wrong for a partly
keyed card.**

Where: §5c L9934-9936 ("and the key is a record or a plate whose stub
is the template id"), L9988-9991 ("such a card's plates may carry its
`WalletPolicyId`, which ties them, or the template id, which does
not"), §2 L5547-5548, §4 L7022-7023 ("a plate carrying the template id
that the rule seats there"), and status L4963-4969 and L4981-4983.

md-codec `compute_wallet_policy_id` (identity.rs L146-191) hashes the
template tree and one record per `@N`: `presence_byte || path ||
fp? || xpub?`. The xpub goes in only where the card carries it. So a
partly keyed card's `WalletPolicyId` covers its keyed seats' xpubs and
every seat's path, and not the unkeyed seats' keys.

Take another wallet with the same template, the same keyed xpubs at the
same explicit paths, and a different key at the unkeyed seat. Two
wallets that share a co-signer's account xpub fit this, for example a
family's or a service's. That wallet's md1 has the same
`WalletPolicyId`. Its plate for the unkeyed seat passes the stub check
and fills the seat. Under this fold it is "confirmed", so it passes
`verify` bare and is handed out by `member` and `address` without a
refusal. This is R6-1's hole through the other stub form. It needs a
partly keyed `upgrade` card without the Fingerprints TLV, so it is
Important, not Critical.

Fix: drop the stub condition. At a seat that the card neither keys nor
declares a fingerprint other than `00000000`, every plate or record is
untied, whichever stub it carries:
- §5c L9934-9937: "…, and the key is a record or a plate (whichever
  stub it carries: the template id is every keyless card's of the
  template, and a partly keyed card's `WalletPolicyId` hashes no xpub
  of an unkeyed seat, md-codec `identity.rs`)".
- §2 L5547: "the same holds for any plate at an unkeyed seat of a keyed
  card without the Fingerprints TLV".
- §4 L7022: "so a plate the rule seats there fills an untied seat".
- L9986-9991: the clause is left out on an `upgrade` card that keys
  every seat. On one that keys some, it reads "nothing on it ties to
  this wallet an mk1 plate at a seat it does not key: …".
- Build impact (1): "`plates.rs` `check_stubs` records which stub each
  plate matched" is then not needed. Replace it with "seating marks
  every plate or record at an unkeyed seat with no non-zero declared
  fingerprint".

**I-2. The stranger-seed vector now states the wrong outcome.**

Where: L9425-9428. It reads: "Run without A′, `member --for-spend`
succeeds; `verify`, `member` and `address` also need the device
records of seats H and K in `--keys` (`member` and `address`
alternatively `--accept-unconfirmed-seeds`)".

On this `--no-fingerprints` card, seat A is filled by `<A plate>` and no
given seed derives its key, so seat A is untied. Under the fold:
- `member` and `address` refuse seat A even with H's and K's records. A
  record never ties a plate's seat, and in these verbs a record "never
  supplies one".
- `verify` ends "verify: passed, but seat @0 is only filled: …".

So "alternatively" is wrong: the flag is needed whatever is given.

Fix: "… `verify` also needs the device records of seats H and K in
`--keys`, and ends 'verify: passed, but seat @0 is only filled: …'
(seat A's plate is untied, §5c); `member` and `address` need
`--accept-unconfirmed-seeds` (its warning naming seat @0, and seats H
and K unless their records are given)". Add this vector to build
impact (1)'s tests.

**I-3. Reusing `--accept-unconfirmed-seeds` makes that flag
permanent for the creator's kit of a `--no-fingerprints` keyless card.
That removes the per-run refusal of an unconfirmed seed, which Q31 kept
as the default.**

Where: L10088-10100 ("the flag takes both"), §7 `member` L15718-15726,
and Q31 L18296-18302 (closed, owner: refusal is the default).

The creator's kit holds plates for every other seat, and nothing in
`member` or `address` can tie a plate's seat: a record "never supplies
one", and a funded witness exists only after funding. So every
hand-out from that kit must now pass the flag, for good. That flag also
silences "nothing on this card checks these seeds". Before this fold,
the owner could bring device records and keep the refusal for a
mistyped passphrase. Now there is no run without the flag, and the
refusal becomes a warning printed on every run. That is the one per-run
guard against handing out an address that a wrong passphrase derives.
Also, a one-time seat-check comparison is never remembered. A plate
swapped after the first comparison passes every later run under the
same standing flag.

Fix (recommended): let the owner tie a seat by its compared value.
Add `--seat-check @<i>=sc:<20 hex>` to `member` and `address`. A seat
whose filled key has that seat check is tied for the run, and a
different one is refused ("seat @<i>: plate <k> has sc:<x>, not the
sc:<y> given: a different key"). The refusal's remedy then reads
"compare this seat check with the seat holder's, then give it as
`--seat-check @<i>=sc:<…>`, or pass `--accept-unconfirmed-seeds`". The
closing-checklist step adds: "write each compared seat check in the
creator's kit notes". This keeps `--accept-unconfirmed-seeds` for
seeds. The tie is checked on every run. The value is public, as `sc:`
already is under §7's output allowlist.

Minimum alternative: a separate consent, `--accept-untied-seats`, so the
seed refusal is not consented away with it. Record the choice as
*default* with its reason, and add it to build impact (1), the manual
lockstep and Q48.

## Minor

**M-1. The checklist step sends the user to a command that refuses,
and names no source for the holder's own seat check.**

Where: L9993-9996, "(`mr member --as policy` prints it)".

On a card with an untied seat, `member` without the flag refuses before
it prints a policy. A seat holder's own kit holds plates for the other
seats, so its `member --as policy` refuses too, and the refusal names
only the untied seats, not the holder's own seat. `verify --keys`
prints the seat check per plate and exits 0.

Fix: "(`mr verify MR1_CARD --network <net> --keys …` prints each
plate's; the seat holder's own comes from their `mr member --as policy`
with `--accept-unconfirmed-seeds`, or from `mr verify --keys` with their
own plate)". Alternatively, have the untied refusal also print the seat
check of every seat a given seed fills.

**M-2. The new checklist step has no place in §7's ordered closing
checklist.**

Where: L14735-14768, "then one '  - ' line each, in this order". The
order ends with §6's signer-screen line as "the last step before the
first deposit". The new step is not in the list.

Fix: insert it before the signer-screen line: "…; on a card with an
untied seat possible, §5c's seat-check step; and last, §6's
signer-screen line".

**M-3. §4 says "the path alone decides" at a seat that declares
`00000000`, but step (1) of the same rule says such a slot takes only a
plate that carries `00000000`.**

Where: L7020-7023 against L7029-7032.

Fix (L7021): "the path decides (with, at a seat declaring `00000000`,
step (1)'s carried `00000000`)".

**M-4. §2 makes every record in `verify` untied.**

Where: L5549-5551, "and for a record that fills a seat in `verify`,
which carries no stub".

The sentence has no condition, so it also covers a record at a keyed
seat, or at a seat with a declared non-zero fingerprint. §5c's
definition ties both of those.

Fix: "and for a record that fills such a seat in `verify`, which carries
no stub".

**M-5. The "seat key:" refusal's `@<j>` names its numbering only for
`create`, `upgrade` and `verify`.**

Where: L13028-13031. `member`, `address` and `export` also take `--keys`
values and `@i=` bindings in the stored numbering (synopses L15674,
L16017; L12942).

Fix: "…, and in every other verb the line's seat".

**M-6. J4 §5's kit note does not quote `verify`'s texts, though the
status says it does.**

Where: L10001-10003 against status L5034, "quoting `verify`'s texts".

"that no seat uses its letter" is no `verify` text. With a wrong
minted letter, `verify --seeds OWN --keys KIT_PLATES` actually prints
these:
- "seed <n> … fills no seat of this card: not checked here" (L9874),
  warned.
- "no given seed fills a seat of this card or agrees with what fills
  it" (L9889), refused.
- "seed <n> and plate <k> give different keys" when the seed's letter
  is a swapped seat's.

Fix: quote these: "… or of your seed 'fills no seat of this card',
'derives no seat's key' or 'give different keys', or 'no given seed
fills a seat of this card' …".

**M-7. J7 §4(b) cites "§1a's note that says so", but §1a has no such
note, and §1a still says the mk1 part holds by construction.**

Where: L9029-9034 against §1a L5406-5407 ("The mk1 part of the rule
stays and holds by construction (a kit never carries an mk1 plate for a
seat whose seed it holds)") and L5416-5423 (note texts for the card and
the seat-key lines only).

Fix: in §1a, after the seat-key lines, add: "So does the creator's kit
note's `mk encode` line for a seat whose only plate an executor's kit
holds (§5c, journeys r6 J7 §4): it carries that seat's xpub beside its
seed". Give the note text: "this kit's notes carry seat @<i>'s `mk
encode` line beside its seed, which lets a thief of this kit test
passphrase guesses offline: use a strong passphrase and never store it
with the kit".

**M-8. The status describes the interim wrongly.**

Where: L5064-5068.
- "no 'confirmed' or 'passed' there": the interim's closing line reads
  "verify: read, but seat … not confirmed: …" (`verify.rs`,
  `c7d7a395`).
- "records … are not in it": the interim does cover records.
  `seating.rs` `untied` marks any `Filler::Key` seat, and `untied_text`
  prints "record <k>" for `Confirmation::Record`.
- "to be recorded as errata E56": E56 is now recorded (`528d361c`).
- The interim's `member`/`address` warning, "seat @<i> is filled by …
  before you use what this run prints", is not mentioned. This fold
  replaces it with the refusal.

Fix: "the fix-list thread's interim, errata E56 (`528d361c`; 'verify:
read, but … not confirmed', and a warning in `member` and `address`),
covers the keyless card, records included, its texts re-pinned to these
and its warning replaced by the refusal; the keyed and `00000000`
cases, the seat check, the refusal and the checklist are not in it".

**M-9. Two more vectors are silent on, or contradict, the untied
rule.**
- L15890-15897, the `member --as policy` registrability vector on a
  `--no-fingerprints` card: "the same plates with each seat's master
  fingerprint known register". Both seats are filled by plates, so both
  are untied, and `member` refuses without the flag. State "(with
  `--accept-unconfirmed-seeds`: both seats are untied, §5c)". Also
  state which refusal comes first, the untied seat or "no registrable
  policy".
- L9758-9763, the r21 I1 heir-kit vector: `verify` fills A, B and C
  from plates on a `--no-fingerprints` card. Add "and ends 'verify:
  passed, but seats @0, @1, @2 are only filled: …'".

**M-10. The new bag's `mk encode` lines on an `upgrade` set, and where
the creator keeps them.**

Where: L8963-8965 and build (13)(a).

"the `mk encode` lines `create` printed" does not fit an `upgrade` set.
Its plates are minted with `mk encode --from-md1` from the printed
(0, 0) md1 (L5555-5556).

Also, `create` prints the lines to the console, and no kit item is
said to keep them.

Fix: "… minted again from the `mk encode` lines `create` printed (kept
with your kit's notes), or, on an `upgrade` set, from that set's (0, 0)
md1 with `mk encode --from-md1` …". Then say in §7 `create`'s kit notes
that the creator's kit keeps those lines.

## Nit

**N-1.** Q48 (L18539-18541) cites "(§5c, §7 `verify`)" for the
`member`/`address` refusal. Add "§7 `member`". Q48 also scopes the gap to
"a card with neither the Fingerprints TLV nor the Pubkeys TLV". Add "and
at an unkeyed seat of a keyed card without the Fingerprints TLV, or at a
seat declaring `00000000`".

**N-2.** L13026-13027 and L14393-14394: "only a `--no-fingerprints` card's
line gives none". An `upgrade` card that declares `00000000` at a seat
also prints a line with no fingerprint. The conclusion still holds,
since the declared bytes are `00000000`. Write "(only a seat whose card
declares no fingerprint, or `00000000`, gives none, so `00000000` changes
no byte)".

**N-3.** L9939-9945 and L10089-10093: a refused `member` or `address` run
can print two texts for the same seat, the report's "seat @<i>: filled by
… (… before any deposit)" and the refusal's "seat @<i>: filled by …, but
… then pass …". Say that a refused run prints the refusal's line alone,
or both, in that order.

**N-4.** L4970, L9939: "<plate <k> | record <k>>" nests a placeholder
inside a placeholder. Write "filled by plate <k>" (or "record <k>",
in `verify`).

**N-5.** L10096-10097: "a plate of another wallet on the same template
gives a valid address whose path that wallet's key holds" is hard to
parse. Write "… gives a valid address that the other wallet's key, not
this seat's holder's, signs for".

## Funds-safety walk of the untied-seat rule (summary)

- `verify` cannot pass bare with an untied plate or record in each
  case: a keyless card, an unkeyed seat of a keyed card without the
  TLV, or a `00000000` seat. Exit 0 with "only filled" is consistent with
  the closed failure list. Exception: the `WalletPolicyId` path (I-1).
- `member` and `address` refuse an untied seat. Exception: the
  `WalletPolicyId` path (I-1). The flag coupling weakens the seed guard
  (I-3).
- `export` and `member --for-spend` only print the line. This is right:
  `--for-spend` imports `"active": false` (L12403-12406) and is "not for
  receiving", and `export` is the recovery scan. Blocking recovery on a
  tie no kit can prove would strand funds. Neither verb hands out a
  deposit address.
- No other verb hands out an address from seat keys: `current` takes no
  keys, and `create`'s "first addresses" are the hot child's single-sig
  ones.

## One line per finding

- I-1 a partly keyed card's `WalletPolicyId` hashes no unkeyed seat's xpub (md-codec identity.rs), so a foreign plate carrying it at an unkeyed seat is "confirmed": make every plate there untied.
- I-2 the stranger-seed vector (L9425) still says records suffice for `member`/`address` and `verify` passes bare; seat A's plate is untied.
- I-3 reusing `--accept-unconfirmed-seeds` makes it permanent in a `--no-fingerprints` creator kit, dropping Q31's per-run seed refusal; add `--seat-check @i=sc:…` (or a separate flag).
- M-1 the checklist's `mr member --as policy` refuses on such a card; point to `verify --keys`, and give the holder's own seat check a source.
- M-2 the seat-check step has no place in §7's ordered closing checklist.
- M-3 §4 "the path alone decides" contradicts step (1) at a `00000000` seat.
- M-4 §2 makes every record in `verify` untied; "such a seat".
- M-5 the "seat key:" `@<j>` rule omits `member`, `address`, `export`.
- M-6 J4 §5's kit note does not quote `verify`'s real texts.
- M-7 J7 §4(b) cites a §1a note that does not exist; §1a's "by construction" is now false.
- M-8 the status misdescribes the interim (it covers records, prints "not confirmed", E56 recorded at 528d361c, warning not mentioned).
- M-9 the registrability vector (L15890) and the r21 I1 vector (L9758) ignore the untied rule.
- M-10 the new bag's `mk encode` lines on an `upgrade` set and where they are kept.
- N-1 Q48 should cite §7 `member` and the keyed/`00000000` cases.
- N-2 the `00000000` reason is slightly too narrow (an `upgrade` card's `00000000` seat).
- N-3 say which of the two untied texts a refused run prints.
- N-4 nested placeholder "<plate <k> | record <k>>".
- N-5 the flag's warning clause "whose path that wallet's key holds" is unclear.
