r2: 0C/4I/13M/2N

# Fold J slice J1 spec, review r2 (independent, adversarial)

Branch `spec/fold-j1`, head `13a04636`, read-only. Scope: the whole J1 text
(`git diff 8f6c9148..HEAD` of the spec, 2,236 diff lines), the 172 `fj1_`
TRACE rows, and the J1 FOLLOWUPS entries. The real CLI was checked from
`target/debug/mr` at this head (`--help` of every verb J1 prints) and from
the code: `crates/mr-codec/src/plates.rs`, `seating.rs`, `error.rs`,
`kits.rs`; `crates/mr-cli/src/member.rs`, `seat.rs`, `create.rs`. Every
spec line number below is at `13a04636`.

**Verdict.** No Critical. Four Important: AT5's printed command is refused
by `member --for-spend` as the spec and code stand; the kit sheets' "new
kit" part names plates `create` cannot mint and leaves out the plates a
retired card needs; AT53, as printed, fails `verify` at the kit it is
written for; AT12 has an undecided output on a common run.

**Fold accounting** (every fold authored by Opus at high effort):
- r1 fold (`b25574c6` / `6f4942ec`): 0C / 2I (I-1, I-2) / 4M (M-5 to M-8) / 1N (N-2).
  The consensus fold extended I-1 (it added KIT_RECORDS).
- consensus fold (`0460774f` / `0b48da31` / `13a04636`): 0C / 0I / 4M (M-1 to M-4) / 0N.
- pre-existing J1 text (`355f6377`, `6b00d5dc`): 0C / 2I (I-3, I-4) / 5M (M-9 to M-13) / 1N (N-1).

---

## Important

### I-1 [r1-fold, extended by consensus-fold]. AT5 hands `member --for-spend` device records, which it refuses (exit 1); two TRACE rows pin exit 0

- **Where:** SPEC L20727-20755 (AT5: "`--for-spend --as policy --height H
  --time T --keys KIT_PLATES "SEAT_RECORD" KIT_RECORDS <chain cards>`";
  SEAT_RECORD from `b25574c6`, KIT_RECORDS from `0460774f`); TRACE L6240
  `fj1_add_at5_runs`, L6241 `fj1_add_at5_hot_shape_runs`; SPEC L21009-21010
  (each co-signer's kit notes repeat AT5).
- **The rule J1 runs into:** SPEC L27959-27963: "`member --for-spend` and
  `export` take [plates], never a device record, which both refuse";
  L10438-10442 and L16849: in `member` and `address` "a record never
  supplies a key". Code: `plates.rs:2422-2430` (`keys_for_card`): a record
  in a verb with `records_are_keys() == false` that is not plain
  `Member`/`Address` returns `Error::RecordNotAKey`, and `ForSpend` is such
  a verb (`plates.rs:77-81`). Test `m11_cross.rs:181-184` pins it:
  `member --for-spend --keys <record>` exits 1. J1 never changes this rule:
  no Build impact item names it, and (20) and (30) only add the
  placeholders.
- **Failure:** Every AT5 line prints `"SEAT_RECORD"`. A co-signer who
  follows it, for example Dan on A
  (`… --for-spend --as policy … --keys <B@0 plate> <C@1 plate> <F@2 plate> "<G3r0>" --card <N>`),
  gets "record 4: `member --for-spend` takes mk1 plates as keys; …",
  exit 1. So no co-signer can register any later card's policy the way the
  kit notes say. TRACE L6240 and L6241 expect exit 0 for exactly these
  runs. They pass only if the build silently drops the existing refusal,
  which the spec still requires. An implementer must choose between the
  spec rule and the row.
- **Fix (recommended, no rule change):** in AT5 replace
  `--keys KIT_PLATES "SEAT_RECORD" KIT_RECORDS` with
  `--seeds "KIT_SEEDS" --keys KIT_PLATES`, and the glosses with "KIT_SEEDS
  this kit's seeds (words or ms1 plates, one quoted value each), seat @<i>'s
  seed among them; KIT_PLATES this kit's mk1 plates (one quoted value
  each), leaving `--keys` out at a kit that holds no plate". Delete
  KIT_RECORDS and its print condition (L20747-20753). A kit that lists <P>
  fills the hot seat from <P>'s seed through the hot entry: §5c, and SPEC
  L16846-16847 "for the hot seat, the child the bundle entry names". Re-pin
  L6240 and L6241 to `--seeds` runs, each exit 0. The header is the one
  `member.rs:449-454` prints when the given seeds fill some of the holders
  ("…; your seed: @3)" for Dan). Build impact (20) and (30), and FOLLOWUPS
  `mr-fold-j1-build` (20) and (30), change to match.
  **Alternative (owner's call):** rule that `member --for-spend --as policy`
  takes a record as a seat's key. That reverses L27959-27963, §2 L10438-10442
  and `RecordNotAKey` for one form, and needs its own Build impact item and
  rows.
- **Related, Minor (M-5):** AT4's `"HOT_RECORD"` (L20703-20719) is only a
  confirmer in `address` (L10438-10442). It works when <P>'s seed is in
  KIT_SEEDS. At a kit whose role lists `hot` without <P>, it leaves the
  hot seat unfilled.

### I-2 [r1-fold]. The "if this kit is new to this set" part lists plates `create --addendum-to` cannot mint, and omits the plates a new kit needs for a retired card

- **Where:** SPEC L21092-21100 (*Kit sheets of a later card*, the C-1 fold
  text); L20121-20123 (*Keys on a chain run*: "`create --addendum-to` takes a
  key for every seat its shapes use"); TRACE L6245
  `fj1_add_kit_sheet_new_kit_part`.
- **Failure (a), undecided output:** for A, the part must give Dan's kit
  "@0, @1 and @2" plates (TRACE L6245). A's run has keys for @0 and @3
  only (fixture `--keys @0=B0r0 @3=G3r0`, as *Keys on a chain run*
  requires). N carries no Pubkeys TLV. So `create` has no xpub for @1 or
  @2, and a plate cannot be minted without one: `create` prints filled
  `mk encode --xpub <xpub> … --policy-id-stub …` lines
  (`kits.rs:3036-3043`). The spec does not say what the sheet prints for
  such a seat. An implementer must choose between demanding extra
  `--keys` (which contradicts L20122 and the no-key texts), printing a
  placeholder `XPUB` with no stated source, or leaving the plate out.
- **Failure (b), missing case:** for a successor, the part lists plates
  only for seats "that a shape of the live chain uses". It never lists a
  retired card's replaced seats. Take a kit created at S, say a new heir
  (`--role erin=heir:C`). It gets copies of N and S and the plates for @0
  and @1, but no plate for N's @2 (seed F, round 0). N's shape 0
  (`multi(2,@0,@1,@2)`) then cannot be derived at that kit. `mr export N
  --card S` there cannot seat @2. Late deposits to N, which J1 says
  `export` finds (L20589-20591 *Heirs*; AT53 "late deposits can still
  arrive on it"; order step 4 L20969-20973 "Keep … their plates … in every
  kit"), are unreachable from that kit. `create --supersedes` has no key
  for F at round 0 either.
- **Fix (one sentence, after "a copy of every card given to the run" at
  L21099):** "A seat that no shape of the new card uses keeps the plate the
  cards given already had minted for it (its stubs are their shapes'): the
  part names it 'a copy of seat @<i>'s mk1 plate (letter <L>, set <set
  id>) from a kit that holds it', and `create` prints no `mk encode` line
  for it; the part also names, for each retired card given, a copy of its
  mk1 plate for each seat whose key at that card's path no live card uses
  (a replaced seed's, or an earlier round's), the same way, since that
  card's shapes keep late deposits (*Heirs*)."
  TRACE: L6245 to expect copy lines for Dan's @1 and @2. A new row: S's run
  with `--role erin=heir:C` added names a copy of N's @2 plate. At erin's
  kit so made (seed C, the plates and copies), `mr export N --network
  testnet --card S …` exits 0 and derives N's shape 0 member (0, 0).

### I-3 [pre-existing]. AT53 and the co-signer page run `verify` on the new card with "this kit's mk1 plates", before the new card's plates are in the kit, so `verify` refuses the new seat

- **Where:** SPEC L20988-20999 (AT53: "1. Run `mr verify NEW_CARD … --keys
  THEIR_KIT_MK1_PLATES …`, … THEIR_KIT_MK1_PLATES this kit's mk1 plates
  … 2. Put it in this kit"); L21033-21044 (the co-signer page, "your kit's
  mk1 plates"); TRACE L6300 `fj1_kit_at53_runs` ("THEIR_KIT_MK1_PLATES …
  her kit's").
- **Failure:** `verify` refuses a seat with no key. `seating.rs:2480-2485`
  (`hands_out` includes `Verify`) and `seating.rs:4835-4847` raise
  `SeatMissing`, pinned by `m11_verify.rs:418-421`, "seat @2, letter C: no
  seed and no plate given", exit 1. J1 keeps that check on the positional
  card (L20628-20632). At step 1 the kit holds only the older cards'
  plates. Two cases:
  - Carol (F) gets A. `mr verify A --card N --seeds "<F>" --keys <B@0>
    <C@1>` has no key for @3 (G, used by A's shape). The result is "seat
    @3, letter G: no seed and no plate given", exit 1.
  - Carol gets S. There is no key for S's @2 (H, round 1), so the run
    refuses the same way.

  That covers every addendum that adds a used seat and every successor
  with a changed seat, which is every successor. The plates came in the
  same envelope (order step 2, L20947 and L20958), but the printed text
  does not say to give them. TRACE L6300's "her kit's" leaves the build to
  guess which plates it means. Only N's plates make the row's exit 0
  impossible. L6243 (`fj1_add_order_commands_run`) includes G's plate,
  following the creator's order, not AT53.
- **Fix:** in AT53 (L20994-20995) and the co-signer page (L21039-21040),
  replace the gloss with "THEIR_KIT_MK1_PLATES this kit's mk1 plates and
  those that came with the new card (one quoted value each)". TRACE L6300:
  name H's @2 plate of S among THEIR_KIT_MK1_PLATES, and add the addendum
  case (Carol, NEW_CARD A, with G's @3 plate: exit 0; without it: exit 1,
  "seat @3, letter G: no seed and no plate given").

### I-4 [pre-existing]. AT12's live line has no decided output when the card the seed fills is an addendum whose shapes do not use the seat

- **Where:** SPEC L20613-20622 (AT12: "for each live card on which it fills
  the seat, 'seat @<i> (letter <L>): still live on card <d live>, in shapes
  <list>', <list> that card's shapes that use the seat ('in shape <k>' when
  one does, as AT11's forms read)"); L20600-20603 (AT11 counts an
  addendum's unused parent seat as filled: "sits in no shape of this
  card").
- **Failure:** at Carol's kit, `mr verify A --network testnet --card N
  --seeds "<F words>" --keys <B> <C> <G>` (TRACE L6243, the order's own
  command) fills @2 on N (live, shape 0) and on A (live, and A's shapes do
  not use @2). AT12 must print a line for A with an empty <list>. Possible
  outputs include "still live on card <dA>, in shapes " (empty),
  "…, in no shape of this card" (borrowing AT11's zero form), and no line.
  Each is a reading of the text. The same case arises in L6200
  (`fj1_verify_at11_addendum_parent_seats`, @1 and @2) and in L6245's
  verify. No row pins the AT12 lines of these runs, so whichever reading
  the build picks, the tests stay green.
- **Fix (L20619):** "for each live card on which it fills the seat and
  some shape of that card uses it, 'seat @<i> … in shapes <list>' (a live
  card whose shapes do not use the seat, such as an addendum's parent
  seat, gets no line here; AT11 reports it on the positional card)". TRACE
  L6243: Carol's run prints exactly "seat @2 (letter F): still live on card
  <dN>, in shape 0" and no AT12 line naming <dA>.

---

## Minor (one line each)

- M-1 [consensus-fold] SPEC L20552-20556: the kind reader for `export` given a successor and an absorbed addendum but not the predecessor. "Every card seat that both … have" is vacuous, so the successor reads as a room successor and export's carried-shape line drops silently. Say that `export` reads no kind and prints no carried-shape line when the `pred_digest` card is not given.
- M-2 [consensus-fold] SPEC L21191-21195: a later card of a partly keyed `upgrade` card. "The Pubkeys entry of every seat that shape uses: a kept seat's as the chain has it" is undecided for a parent seat the chain does not key. Writing one fails chain check 6 at step 10. Say "none, where the chain has none".
- M-3 [consensus-fold] SPEC L21200-21201 vs L21169-21171: the Pubkeys-mismatch refusal and AT89's kept-seat fingerprint refusal both fire "right after a seat's key is read". Their order is unstated when a key fails both.
- M-4 [consensus-fold] TRACE L6259 `fj1_succ_no_path_convention_then_runs`: "`--replace @0 …`" leaves the first command's flags to the implementer. The remedy run adds `--shapes`, which the text does not name (deferred M-9), and does not say whether `--replace @0` and its `--word1` stay.
- M-5 [r1-fold] SPEC L20703-20719: AT4's `"HOT_RECORD"` only confirms in `address` (L10438-10442). At a kit whose role lists `hot` without <P>, AT4 is unrunnable. This is consensus note 1, re-graded: it stays Minor.
- M-6 [r1-fold] SPEC L20232-20234: the kept-hot-child warning is suppressed by any `--retire-child` or `--compromised`, including one naming another parent's child or a child below <j>. Key the suppression to an input that retires <P>/<len>/<j>.
- M-7 [r1-fold] SPEC L20328-20332, L20196-20201: the path AT85 → "add `--replace @<h>`" never shows H-K's "give every card of another set that holds a child of <P> as `--sibling`". The new child may take an index that an ungiven set's card holds.
- M-8 [r1-fold] SPEC L19848-19851 vs §7 L23491-23500: one double-quoted multi-string value is stated as accepted only for `--card`. For `--supersedes` and `--addendum-to` it is implied by the printing rule; state it there.
- M-9 [pre-existing] SPEC L19995, L20020-20021, L20322, L20464-20465: "`--room`" is printed without its value in Q6's remedy, the carry-over flags remedy, AT84 and AT74's "(`--supersedes … --room`)". As printed, `--room --shapes f` is a clap usage error. Print "`--room 16`".
- M-10 [pre-existing] SPEC L20623-20626: AT12's "your seed still spends card <d old>'s funds" prints for a plate as well (an heir's round-0 plate verifying a room successor). Say "your seed or plate".
- M-11 [pre-existing] SPEC L20436-20440 vs L20673-20676: on a retired later card's hand-out, AT6 and AT3 both refuse with exit 1, and their order is unstated.
- M-12 [pre-existing] TRACE L6284, L6290, L6291: "`--word1 @0=J1 @0=J0r1`" and "`--word1 @1=K1 @1=K1r1`" are shorthand for a `--keys` entry. Written as shell words, they are a second `--word1` value.
- M-13 [pre-existing] Q2 residual, re-graded: one seed at two seats of an explicit card, one seat's path in the other's convention form. A room successor can give one seat the key the other seat had. That is a reused key with no loss, so it stays Minor.

## Nits

- N-1 [pre-existing] SPEC L9693-9694, Build impact (8): `network.rs:136` is `crates/mr-codec/src/network.rs`, not mr-cli.
- N-2 [r1-fold] SPEC L20704-20707: `--seeds "KIT_SEEDS"` wraps a several-value placeholder in one pair of quotes, while its gloss says "one quoted value each".

---

## Mandatory check 1: create-input and flag table

Real flags are from `mr <verb> --help` at this head. "New" means declared
by J1: §7 synopses at L23443-23444, L25952, L26690, L26737, L27250 and
L27452, plus Build impact (4), (5), (10), (11) and (14).

| printed text | real flags used | J1-new flags | problem |
|---|---|---|---|
| AT4 `mr address <card strings> --network --shape --epoch --slot --index --seeds --keys … --seat-check … --height --time` | all real | `--kits-updated`, `--card` | HOT_RECORD only confirms (M-5) |
| AT5 `mr member … --shape --epoch 0 --slot 0 --for-spend --as policy --height --time --keys` | all real | `--card` | **records refused by `--for-spend` (I-1)** |
| AT53 and co-signer page `mr verify NEW_CARD --card --network --seeds --keys … --seat-check …` | all real | `--card` | plates gloss (I-3) |
| AT3 and orders `mr verify --digest <d>` | real | — | no `<mr1>`: usage error (deferred M-1) |
| AT3 `mr member … --for-spend --as policy`; `mr export … --card` | real | — | — |
| AT6 remedy `--kits-updated <d'>` | — | `--kits-updated` | runs (L6188) |
| AT10, AT12, AT74, addenda answer: `--card`, `--no-other-addenda` | — | both | — |
| AT6 `create` forms `--supersedes`, `--addendum-to`, `--card` | — | all three | — |
| H-K/H-S/H-N/H-R `--hot-child X:len`, `--first-hot-child`, `--retire-child`, `--seeds`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase yes\|no`, `--hot-parent-fp` | all real | `--replace` | `<fp>` printed raw by design |
| AT88 `--word1 @<i>=WORD1`, `--seeds` | real | — | — |
| Q6, carry-over flags, AT84, AT74, no-convention remedies: `--room`, `--shapes <file>` | real | — | `--room` with no value (M-9) |
| kept-hot-child warning `--retire-child <P>/<len>/<j>`, `--compromised <id>` | real | — | — |
| Pubkeys mismatch "give that seat no `--keys`" | real | — | — |
| `mr procedure [<name>]` | — | verb | — |
| `mr child --check … --card` | real | `--card` | — |

No printed flag is neither real nor declared. `create` prints no whole
`create` command in J1 (L20809-20812). Placeholder parsing: AT4, AT5 and
AT53 put the card's strings first as positionals and `<chain cards>`
last, so the multi-valued `--keys` and `--seeds` end at the next flag.
None of them binds to `[template]`.

## Mandatory check 2: case table

D = decided (the line quoted or cited); U = undecided (finding).

| rule | case | outcome |
|---|---|---|
| addendum | σ_base computed; a card not given (gap) or made without another (overlap) | D L19887-19892; AT74 L20453-20481 |
| addendum | new seat letter fresh, used, none free | D AT15 L20770, AT17 L20792-20803 |
| addendum | hot, bundle, horizon and room flags | D L19932-19945 (clap) |
| addendum | of a card without the path convention | D: room 0 (L20345-20346), so AT18's first sentence (L21180-21183); consensus note 2 is decided |
| addendum | keys for unused parent seats; new-kit plates for them | U (I-2a) |
| carry-over | no `--replace` | D L19991-19996 |
| carry-over | shape and field flags; positional template or preset | D L20014-20021, L20000-20005 |
| carry-over | kept seat with another seed's key | D AT89 L20043-20052 (Fingerprints TLV); keyless: keys come from kits |
| room | without `--shapes`; with a template | D L20010-20013, L20001-20005 |
| room | drops a lower seat or the top seat | D AT89 L20032-20042 |
| room | card-wide fields; bundle flags | D L19983-19990 |
| kind reader | carry-over; room; no path convention; all seats replaced | D L20550-20580 |
| kind reader | predecessor not given (`export`) | U, minor (M-1) |
| rounds | computed; convention form path; other path | D L20053-20073 |
| privacy replacement | same letter; fingerprint differs | D L20085-20093 (AT15) |
| hot seat | replaced (H-K, H-S, H-N); kept by carry-over; kept by room; not in the room file | D L20157-20252 |
| kept-hot-child warning | no retire input | D L20232-20244 |
| kept-hot-child warning | retire input of another parent | D as written, but weak (M-6) |
| lost or stolen | `@<h>` in `--replace`; `--compromised` on carry-over keeping the hot seat | D L20186-20195; refused by §5c "without `--hot-child`" (L17498-17499), then AT84 |
| retired child | AT85 two forms, lowest index | D L20324-20337 |
| forked chain | refuse or warn per verb; room line; export list | D L20418-20435 |
| forked chain | addendum linked through two successors | U (deferred M-15) |
| no fingerprints | addendum or carry-over; room; `--no-fingerprints` on an fp chain | D L21183-21191 |
| Pubkeys TLV | fully keyed parent; key differs | D L21191-21206 |
| Pubkeys TLV | partly keyed parent | U, minor (M-2) |
| KIT_RECORDS | when printed | D L20747-20753, but the command is refused (I-1) |
| AT12 | seat filled on a live card with no shape using it | U (I-4) |
| AT53 | which plates | U (I-3) |
| journal | page text, list, name rule | D L21011-21082 |

## Mandatory check 3: advice lens (literal walks)

- AT5, followed literally: refused (I-1).
- AT53 at step 1: refused (I-3).
- The kept-hot-child warning: `--retire-child B/24/0` leads to AT85's
  first form, then `--replace @2`, then exit 0. `--compromised <idHN>`
  takes the same path (I-10 allows the chain card). This is decided. The
  sibling sentence is lost on this path (M-7).
- AT6's create remedy, followed, moves the round of `--replace` seats by
  one. AT76 then names the new path, so the run converges in two steps.
- Q6 and the no-convention remedy: `--room` with no value (M-9). Without
  `--shapes` (deferred M-9), followed by the room-without-shapes text, the
  run converges.
- AT74 overlap, AT10, AT12, AT15/AT16, AT80 to AT84, AT88, AT89 and the
  Pubkeys mismatch each lead to a runnable next command.

## Mandatory check 4: run what you print

Runs that fail against the spec or code as written:
- L6240 and L6241 (I-1).
- L6300, depending on the plates chosen (I-3).

Rows that only pin text for a printed command:
- `fj1_succ_at4_at5` (L6280)
- `fj1_succ_order_and_at14` (the order's `verify` commands)
- `fj1_succ_room_without_shapes_usage` (its remedy)
- `fj1_succ_carry_over_shape_flags_usage` (its remedy)
- `fj1_succ_room_line_before_at76` (its "drop" remedy)
- `fj1_later_card_no_fingerprints_refused` (AT30's remedy is not rerun)
- `fj1_later_card_pubkeys` (SK's remedy is not rerun)
- `fj1_succ_privacy_fingerprint_refused` and `fj1_hot_at15_seatless_used_letter` (AT15's remedy is not rerun)
- `fj1_hot_at80_seatless_then_runs` (the H-N LETTER branch)
- `fj1_kit_cosigner_at5` (the AT5 lines in kit notes)
- `fj1_add_kit_sheets_new_seats_only` (the mint lines)

Pins checked against today's code:
- Matching: the role refusal (`error.rs:2656`), "no seed and no plate
  given" (`seat.rs:826`), the `--seat-check` no-card warning
  (`seatcheck.rs:225`), the `--compromised` not-given text
  (`error.rs:1284`), the slot-table line (`policy.rs:283`), and the
  `member` policy headers (`member.rs:447-456`, but the runs are refused,
  I-1).
- Not matching: the chain-run no-key form (deferred M-17).

## Mandatory check 5: deferred minors in touched text

| item | touched by | re-grade |
|---|---|---|
| M-8 (text-only pins) | b25574c6 (AT4/AT5 text) | AT5's failure is I-1; the rest stays M |
| M-9 (`--room` without `--shapes`) | 0460774f re-pinned L6259 | stays M (see M-4) |
| M-17 (no-key form) | 0460774f (choice 6 leaves Pubkeys seats out) | stays M |
| M-1 (`mr verify --digest`) | AT4 rewritten in b25574c6 | not worse; stays M |
| M-5, M-6, M-7 (TRACE files, counts, fixtures) | new rows in both folds | same class; stays M |
| Consensus note 1 (AT4 hot record) | b25574c6 | stays M (M-5) |
| Consensus note 2 (addendum of a no-convention card) | — | decided by room 0 and AT18; can be closed |
| Q2 residual | 0460774f | stays M (M-13) |
| M-2, M-3, M-4, M-10 to M-16, M-18, N-1, N-2 | not touched | stay deferred |

None of them is now C or I in its own right.

## Mandatory check 6: external facts

- BIP-39 English letter ranges: recomputed from `vendor/bip39`. TRACE L6227's
  list (A abandon…avocado … P useless…zoo) is exact.
- Bitcoin Core `importdescriptors` `active` ("Set this descriptor to be the
  active descriptor for the corresponding output type/externality",
  default false), and `getnewaddress` / `getrawchangeaddress` drawing only
  from active descriptors: correct. `export` already writes
  `"active": false` (`mr-codec/src/export.rs:95`).
- BIP-32 hardened `(32·r + i)'`: correct.
- J1 makes no new codex32, BIP-85 or BIP-388 claim.

## Design concern (ungraded)

AT5's purpose (registration) could use the seeds a co-signer's kit already
holds, as the fix for I-1 does. Whether `--as policy` should ever take a
device record is an owner question, separate from J1's wording.

0 / 4 / 13 / 2
