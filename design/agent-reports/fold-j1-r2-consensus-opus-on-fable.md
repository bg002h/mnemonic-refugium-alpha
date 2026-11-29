# Fold J slice J1, review r2 I-1 and I-2: consensus, Opus on Fable

Branch `spec/fold-j1`, head `2a3aef0a`, read-only; this file is the only
thing written. Spec line numbers are at this head (the spec is unchanged
since r2's `13a04636`). `cargo build --locked`: `mr 0.1.0-dev (2a3aef0a)`.
Runs used Fable's fixture generator (`target/debug/scratch-fx`, the
`root_fixtures::own_seed` derivation) and scripts under `target/oof/`
(gitignored). Chain flags (`--card`, `--addendum-to`) are not built, so
chain cells are measured on the one-card run of the same verb and code
path, as both architects did.

| # | point | mark | gist |
|---|---|---|---|
| 1 | KIT_SEAT_CHECKS in AT5 | HOLD (keep) | without it, a no-fingerprint card registers a wrong key, exit 0 |
| 2 | passphrase line | MERGE | AT5p printed once: copy a kit's plate, else the record route |
| 3 | hot child's ms1 plate gloss | MERGE | AT5 gets Opus's clause (hot shapes only); AT4 untouched, M-5 deferred |
| 4 | I-2 details | MERGE | Fable's layout, stub order and Pubkeys; Opus's copy-or-mint, executor and step-1 text |
| 5 | `hot` kit gets the new child's ms1 | AGREED, made explicit | implied by §5c via "today's sheets"; J1 text now says it |
| 6 | fixture N needs `--hot-cold-seed` | AGREED (run) | exit 1 as quoted; add the flag to N, X, S, SA, R |

---

## 1. KIT_SEAT_CHECKS in AT5: HOLD (keep it)

Fable's text drops it. It cannot be dropped without loss, for two reasons:

- **The kit notes already require it.** Every seat-check line `create`
  prints today ends "(give it to every `mr member`, `mr address`, `mr
  verify` and `mr export`; …)" (N's kit sheets, measured). An AT5 line
  without it contradicts the notes beside it.
- **The decisive case: a card without fingerprints.** NP is N's command
  with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter
  @1 --accept-typed-letter @2` (exit 0). Alice's AT5 analog uses seed B'
  (`own_seed('B', 5)`) in place of B. B' stands in for B given without
  its passphrase.

  | run | exit | output |
  |---|---|---|
  | `--seeds "<B'>" --keys <C plate> <F plate>` | **0** | `policy (for registration on a signer holding seat @0):` with B''s xpub at @0, stderr only "seat @0: unconfirmed" |
  | the same + her kit's `--seat-check` values (@1, @2) | **1** | "…not `--seat-check` value 1: the key half matches, but a key differs at another seat …; no value given here names seat @0 (seed 1): a wrong seed or passphrase there, …" |
  | the same with B + her values | 0 | `policy (for registration on a signer holding seat @0):` |

  Without the values, AT5 prints a policy for a key that is not the
  card's, and the run exits 0. On the fingerprinted N, the same wrong
  seed is already refused by the Fingerprints TLV ("seat @0, letter B:
  no given seed has its fingerprint; … a wrong seed or a wrong
  passphrase?"). So the seat checks matter exactly where nothing else
  ties the seat. A later card of a no-fingerprint chain writes no
  Fingerprints TLV (SPEC L21188-21190), so this case reaches AT5.
- On fingerprinted N, adding the values changes no exit code or header.
  Carol: `--seeds F --keys <B> <C> + her values` gives exit 0, `… one of
  seats @0, @1, @2; your seed: @2):`. That matches Opus's note.

A new row pins this: `fj1_add_at5_seat_checks_no_fingerprints`, below.

## 2. Passphrase: MERGE (AT5p printed once, both sources)

Both routes were measured on N, Carol's seat (@2, F) treated as a
passphrase seat, with her seat checks:

- **Record route** (Opus). Step 1, `--keys "<F2r0>" <B> <C> + values`:
  exit 1, "mr: record 1: `member --for-spend` takes mk1 plates as keys;
  … give the seat's mk1 plate (`mk encode` mints it from the record,
  …): `mk encode --xpub … --origin-fingerprint c022b94b --origin-path
  "m/270028'/1'/2'" --policy-id-stub 9229657a`". The refusal's text
  itself directs this route, so using it as a step follows the code's
  own design. That command run under mk printed a plate equal, byte for
  byte, to `create`'s @2 plate (also true for @0, which has two stubs).
  The rerun with that plate gave exit 0, `policy (for registration on a
  signer holding one of seats @0, @1, @2):`.
- **Copy route** (Fable). The kit's own seat plate is in every kit
  that does not list the letter. The same rerun applies, exit 0.
- **Where each fails.**
  - Fable's route has no source when every role lists the letter and
    the creator does not list every seed. Then no kit holds that seat's
    plate and no extra plate is minted (§5c *Kits by role*, *Extra
    plates*). That case is rare, but reachable.
  - Opus's route needs no other kit.
  - On a card without fingerprints, both fail the same way, with an
    honest refusal. Measured: with every own seat given by a plate,
    "seat 0: plate 1 carries no master fingerprint: a signer holding it
    cannot register this policy; give its seed", exit 1. That is the
    open `mr-m11-passphrase-prompt` gap, not J1's.
- **Placement.** Opus prints AT5p once, after the last AT5 line. Fable
  repeats its clause inside every AT5 line, which makes each line longer.
  This report keeps AT5p once, with the copy first (the shortest step)
  and the record route as the fallback. The hot-parent sentence follows
  today's refusal texts (child's own words or ms1 plate, or the hot
  seat's mk1 plate).
- **Do not wait for `mr-m11-passphrase-prompt`.** J1 must decide the
  passphrase cell now, and the text cites the FOLLOWUP. The prompt's own
  PR then drops AT5p.

## 3. Hot child's ms1 plate in KIT_SEEDS: MERGE

- **Measured on HN** (Fable's run plus a role `erin=cosigner:D,hot`,
  whose card strings equal HN's).
  - **`hot` kit.** Erin's kit holds "ms1 plates: seed D, hot child 24/0
    of seed B; mk1 plates: seat @0". `member --shape 1 --for-spend --as
    policy --seeds "<D>" "<child's ms1 plate>" --keys <B@0>` gives
    exit 0, `… one of seats @0, @1, @2; your seeds: @1, @2):`.
  - **`<P>` plus `hot`.** A role `creator:B,D,hot` is accepted by
    `create` (its kit holds ms1 B, D and the child). `--seeds B D
    <child words or ms1>` gives exit 0 and no conflict. So "where this
    kit holds it" and Fable's "at a kit that lists `hot`" are equal in
    effect on today's sheets.
  - **Wording.** Opus's "where this kit holds it" is chosen: the reader
    of a printed line does not know the role.
  - **When printed.** The clause is printed only when shape <k> uses the
    hot seat, as AT4's HOT_RECORD clause is. This keeps every non-hot
    AT5 line short.
- **AT4 (M-5): concede to Fable.** M-5 is a Minor. Under the standing
  rule, Minors go to FOLLOWUPS and are not fixed in the same PR. It is
  also a reading gap, not a dead end. Measured: `address --shape 1
  --seeds "<D>" "<child's ms1 plate>" --keys <B@0> --seat-check <erin's
  @0 value>` gives exit 0, and the same address as Alice's `--seeds B
  D` run (`tb1q9eyrt…skhmc`). So AT4 stays as it is. Opus's (b) and
  `fj1_add_at4_hot_child_kit_runs` are dropped, and M-5 stays deferred
  in r2's deferred-minor entry with the note "AT5's KIT_SEEDS gloss
  (r2 I-1) is the model fix".
- **Fable's hot and no-key cells agree** with Opus's: a `hot`-only or
  helper kit gets no AT5 line in its notes, and a kit with no seed
  leaves `--seeds` out. Opus's "leaving `--seeds "KIT_SEEDS"` out at a
  kit that holds no seed" is kept, because `--seeds` with no value is a
  clap usage error (measured exit 2: "a value is required for
  '--seeds <seeds>...'").

## 4. I-2 details: MERGE

| sub-point | mark | decisive case |
|---|---|---|
| line layout | CONCEDE (Fable) | Today's `create` prints each plate's `mk encode` once, with its kits: "kit mk1 plate for seat @0: `…` (kits bob, carol: one plate each)", or "(kit bob)" (N, HN, measured). Opus's per-sheet lines would print C's @1 command three times on A's run. So: one part line per sheet, and one mint line per chain key after today's lines. Kit lists are in `--role` order (HN, roles alice, bob, hal, eve: "(kits bob, hal, eve: one plate each)"). |
| stub order | CONCEDE (Fable: the run's card order, new card last) | Order changes the plate string (measured: swapping N's two stubs in its @0 `mk encode` gives a different mk1 string). A's run mints a new kit's @0 plate (B r0, used by N and A). A later run A2 (`--addendum-to N --card A`) prints a copy-or-mint line for the same key. Under Fable's order both give N0, N1, A0, so the strings are identical. Under Opus's order A gives A0, N0, N1 and A2 gives N0, N1, A0: one key, two strings. |
| XPUB source | MERGE | "Copy … from a kit of this set that holds one" first (Opus). A copy passes *The stub check across a chain* (L20524-20532: any stub of any card given), so Fable's `mk decode` re-mint detour is not needed. Then "or mint it" from the signer's record, with Opus's explicit hot source ("hot child <P>/<len>/<j>'s signer (the hot device, or that child loaded on a signer from seed <P>)"). |
| what "the run holds" means | decided here (neither said) | HN1's run has seed B in `--seeds` and so could derive the retired child 24/0. Both rows nevertheless expect the XPUB form for it. Decided: the run holds `--keys` and `--hot-key` values, the new card's hot child, and Pubkeys entries of cards given, and nothing else, "even where `--seeds` would derive it". |
| executor-mode heir | keep (Opus) | `kits.rs:3173-3176` `mk1_seats` returns none for an executor-mode heir. §5c L15541-15543: "no card and no mk1 plate". Fable's text would give that sheet a part. |
| sealed heir's plates | keep (Fable) | "at today's places for that role (a sealed heir's in the bag)". Opus says nothing about where they go. |
| successor step 1 | keep (Opus) | Step 1 as written ("Mint plates only for its changed seats") forbids minting I-2b's N @2 F r0 plate, which the part requires. Both TRACE quotes survive: L6274's quote stays a substring, and L6273 compares the line to the spec. |
| skip: Pubkeys-keyed keys | CONCEDE (Fable: keep them, filled from the entry) | §5c's one rule gives a kit "one mk1 plate for every other seat", and `kits.rs:3177-3178` does not exempt keyed seats. Opus's skip would make the part differ from the main list's rule. |
| skip: role-derived keys | AGREED | A privacy replacement is the same seed at a new round (L20087-20090), so "lists the letter" is sound for every round of that seed. |

**An error in Fable's hot row** (`fj1_hot_kit_sheet_new_kit_old_child`).
It says Eve (`cosigner:hot`) gets "no @0 or @1 line beyond her main
list". On HN1, the main list gives only the changed hot seat, which Eve
holds as `hot`. Measured on HN: Eve's kit holds "mk1 plates: seats @0,
@1". So on HN1 her part must list @0 and @1. Opus's Erin
(`cosigner:D,hot`) row is used instead, recut to the merged layout.

## 5. Does a `hot` kit's main list carry the new hot child's ms1 plate? AGREED, made explicit

- **What implies it.** *Kit sheets of a later card* prints "today's kit
  sheets by role (§5c) for the new card", limited to new or changed
  seats. Today, a `hot` kit holds "the child's own ms1 plate … and no
  mk1 plate for the hot seat". Measured: "kit erin: child 24/0's own
  ms1 plate for hot seat @2". HN1's hot seat is a changed seat, so the
  `hot` kit's sheet carries child 24/1's ms1 plate.
- **What already pins the analog.** TRACE L6274 pins the same reading
  for a replaced seat ("H's ms1 plate in Carol's kit").
- **Why it still needs text.** J1's text names only "a new seat's
  seed". The I-2 text below adds a replaced seat's new seed and the new
  hot child.
- **Row.** `fj1_hot_kit_sheet_new_kit_part` pins it.

## 6. TRACE fixture N: AGREED, run

The fixture's N command as written (seeds as `own_seed`, the tip) gives
exit 1: "mr: seat @0's seed alone spends now, and the same seed sits in a
multi-key quorum at seat @0: whoever holds its device holds that quorum
key too; pass `--hot-cold-seed` to accept".

- **With `--hot-cold-seed`:** exit 0, plus the stderr warning
  "warning: `--hot-cold-seed`: seat @0's seed alone spends now, …".
- **Where it is unneeded** (a card whose only shape is
  `multi(2,@0,@1)`): exit 0 and "warning: `--hot-cold-seed`: no seed
  sits both at a seat that alone spends within the short-delay threshold
  and in a multi-key quorum; the flag changes nothing".
- **Which commands need it.** The test is card-wide (SPEC L21220-21221).
  N, X (N's command), S and SA (shape 1 carried, `pk(@0)`, beside shape
  0's quorum) and R (N.shapes) all carry the pair. A, A2, AX, HN and HS
  do not.
- **Is it allowed on a chain run?** `--hot-cold-seed` is not in J1's
  list of flags refused with `--supersedes` (L20013-20021).

---

## Final merged text (fold verbatim)

### Spec

**(S1) AT5.** §5d, L20727-20755. Old: the whole bullet from "- **AT5**,
the registration command." through "fill, with the same test run on that
kit's role alone." New:

> - **AT5**, the registration command. `create` for an addendum or a
>   successor prints, on stdout, per shape of the new card and per seat
>   that shape uses (shapes in order, seats ascending; the hot seat
>   skipped, since its key is the hot device's): "to sign for shape <k>
>   with the signer holding seat @<i> (letter <L>), register its policy:
>   `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --seeds "KIT_SEEDS"
>   --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`, KIT_SEEDS this kit's
>   seeds (words or ms1 plates, one quoted value each, the hot child's
>   own ms1 plate among them where this kit holds it), KIT_PLATES this
>   kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the
>   `--seat-check` arguments this kit's notes give, each with its flag,
>   leaving `--seeds "KIT_SEEDS"` out at a kit that holds no seed and
>   `--keys` out at a kit that holds no mk1 plate; for another member,
>   ask the creator for its `--epoch` and `--slot`. Registering to sign
>   needs no `--kits-updated`". The clause ", the hot child's own ms1
>   plate among them where this kit holds it" is printed only when shape
>   <k> uses the hot seat. <chain cards> is AT4's (review r8 M-3; review
>   r2 I-1: `member --for-spend` takes no device record as a key, §7
>   `export`, so a kit's seeds fill the seats they hold, the hot seat
>   through the card's hot entry from seed <P> or by the hot child's own
>   ms1 plate, §5c, and its mk1 plates every other seat, as in AT4; and
>   KIT_SEAT_CHECKS, since the kit notes give each value to every `mr
>   member`, and on a card without fingerprints a seed given without its
>   passphrase is only unconfirmed in `--for-spend`, which a seat check
>   refuses). After the last AT5 line, `create` prints once, on stdout,
>   **AT5p**: "a seed with a passphrase cannot be given to `mr member`
>   yet: leave it out of KIT_SEEDS and add to `--keys` the mk1 plate of
>   each seat it fills on this card: a copy of that seat's plate from a
>   kit of this set that holds one, or, where none does, the plate `mk
>   encode` mints from the `[fingerprint/path]xpub` record its signer
>   exports at that seat's path: give that record in `--keys` once, and
>   `mr member` refuses it and prints that `mk encode` command; run it and
>   give the plate it prints in the record's place. Where that seed is
>   the hot child's parent, give the hot child's own words or ms1 plate
>   in KIT_SEEDS, or the hot seat's mk1 plate in `--keys`" (review r2
>   I-1: the record route of §7 `export`'s refusal, until FOLLOWUPS
>   `mr-m11-passphrase-prompt`; on a card without fingerprints the run is
>   then refused, a plate carrying no master fingerprint, until that
>   prompt). Each co-signer's kit notes repeat the AT5 lines for the
>   seats their seeds fill, then AT5p once.

Deleted with it: SEAT_RECORD and its gloss, KIT_RECORDS with its clause
and print condition, and AT5's `<path>` and `<hot path>`. AT4
(L20703-20726) is unchanged; its `<hot path>` stays.

**(S2) Kit notes.** §5d, L21009-21010. Old: "Each co-signer's kit notes
of an addendum or a successor carry AT5's lines for the seats its seeds
fill (above)." New: "Each co-signer's kit notes of an addendum or a
successor carry AT5's lines for the seats its seeds fill, then AT5p once
(above)."

**(S3) Kit sheets of a later card.** §5d, L21094-21101. Old: from "each
sheet also lists, under the heading" through "(§5c "Making a lettered
seed")." inclusive. New:

> each sheet also lists, under the heading "if this kit is new to this
> set", a copy of every card given to the run and an mk1 plate for every
> **chain key** the kit needs. A chain key is seat @<i>'s key at its
> origin path <path> on the new card or on a card given to the run,
> retired cards included (their shapes keep late deposits, *Heirs*, and
> step 4 of the order of a successor keeps their plates in every kit),
> with the letter <L> that card gives the seat; cards that give a seat
> the same path share one chain key. A kit needs a chain key when a
> shape of a card that has it uses the seat, the sheet's main list does
> not give its plate, and the kit's role does not hold it. A role holds
> a chain key whose letter it lists, the hot seat's key of every card
> whose hot entry's parent is a seed it lists, and, when it lists `hot`,
> the new card's hot seat's key (an older card's hot child is not held
> by `hot`). The part reads "if this kit is new to this set: mk1 plates:
> <plates>; a copy of card <d>", <plates> each "@<i> at <path>",
> ascending by seat, then by path, and "copies of cards <d>, <d>…" for
> several cards, in the order they were given to the run (the
> `--addendum-to` or `--supersedes` card, then each `--card`); with no
> plate it reads "if this kit is new to this set: a copy of card <d>".
> Its plates go where today's sheet puts that role's mk1 plates (a
> sealed heir's in the bag). A sheet whose kit holds no card and no mk1
> plate by §5c *Heir card modes* (an executor-mode heir's) has no such
> part. Each such plate carries one `--policy-id-stub` for each shape
> that uses the seat at that path: the cards in the order they were
> given to the run, then the new card, shapes ascending within a card, a
> stub a later card repeats (a carried shape's) given once. After
> today's "kit mk1 plate for seat @<i>" lines, `create` prints one line
> per chain key that some sheet's part lists, ascending by seat, then by
> path. Where the run holds that key's xpub (a `--keys` or `--hot-key`
> value, the new card's hot child, or a Pubkeys entry of a card given),
> the line reads "if new to this set, mk1 plate for seat @<i> (letter
> <L>) at <path>: `mk encode --xpub <xpub> <origin> --origin-path
> "<path>" <stubs>` (kits <list>: one plate each)"; for any other key (a
> parent seat no shape of an addendum uses, a retired card's replaced
> seat or earlier round, an older hot child), even where `--seeds` would
> derive it, it reads "if new to this set, mk1 plate for seat @<i>
> (letter <L>) at <path>: copy seat @<i>'s mk1 plate at <path> from a
> kit of this set that holds one, or mint it: `mk encode --xpub XPUB
> <origin> --origin-path "<path>" <stubs>`, XPUB the xpub of the
> `[fingerprint/path]xpub` record <source> exports at <path> (kits
> <list>: one plate each)". With one kit, "(kits <list>: one plate
> each)" reads "(kit <name>)", as today's lines do. <origin> is
> `--origin-fingerprint <fp>`, <fp> the master fingerprint the cards
> carry for that seat at that path, or `--privacy-preserving` where they
> carry none; <stubs> the plate's stubs, each as `--policy-id-stub
> <stub>`; <source> "seed <L>'s signer", or, for a hot seat, "hot child
> <P>/<len>/<j>'s signer (the hot device, or that child loaded on a
> signer from seed <P>)", from that card's hot entry; <list> the kits
> whose part lists the plate, in `--role` order. A kit that already
> holds this set's cards and plates sets the part aside (review r1 C-1:
> §5c *Kits by role*'s one rule, since an address needs every xpub of
> the script; review r2 I-2: `create` holds only the keys it is given or
> derives, so another key's plate is copied, or minted from its signer's
> record as §5c re-mints a bag's plates, and a copy and a mint both pass
> *The stub check across a chain*). A new seat's seed, and a replaced
> seat's new seed, gets an ms1 plate as any lettered seed does (§5c
> "Making a lettered seed"); a successor's new hot child's own ms1 plate
> goes to each kit whose role lists `hot`, as §5c *Kits by role* gives
> it, and that kit takes no mk1 plate for the hot seat (review r2 I-1).

**(S4) Order of a successor, step 1.** §5d, L20956-20957. Old: "1.
Engrave this successor. Mint plates only for its changed seats, as the
kit sheets above list." New: "1. Engrave this successor. Mint plates only
for its changed seats, and the plates a kit new to this set needs, as the
kit sheets above list."

**(S5) Build impact.** J1 status entry.
- **(19)**, L9747-9749. Old: "> (19) the kit sheets' "if this kit is new
  to this set" part (r1 C-1; / > mr-codec `kits.rs`, `create/chainrun.rs`);
  rows / > `fj1_add_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;". New:
  "> (19) the kit sheets' "if this kit is new to this set" part (r1 C-1;
  r2 I-2: chain keys over the new card and every card given, retired ones
  included; the stub order; one mint line per chain key after today's,
  filled where the run holds the xpub, a copy-or-mint line with XPUB
  otherwise; none for an executor-mode heir), the order of a successor's
  step 1, and a successor's new hot child's ms1 plate in a `hot` kit (r2
  I-1, I-2; mr-codec `kits.rs`, `create/chainrun.rs`); rows
  `fj1_add_kit_sheet_new_kit_part`,
  `fj1_succ_kit_sheet_new_kit_retired_seat`,
  `fj1_hot_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;".
- **(20)**, L9750. Old: "(20) AT4's KIT_SEEDS and HOT_RECORD, AT5's
  SEAT_RECORD (r1 I-1), and". New: "(20) AT4's KIT_SEEDS and HOT_RECORD
  (r1 I-1), and". Its row list: old "`fj1_add_at4_runs`,
  `fj1_add_at5_runs`," new "`fj1_add_at4_runs`,".
- **(30)**, L9790-9792. Old: "> (30) AT5's KIT_RECORDS and when it
  prints (r1 I-1 residual; mr-codec / > `kits.rs`, `create/chainrun.rs`);
  rows `fj1_add_at5_hot_shape_runs`, / > `fj1_add_at5_runs`;". New: "> (30)
  AT5's keys, `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` and
  no record, with the hot child's ms1 plate clause on a shape that uses
  the hot seat, and AT5p once after the AT5 lines, in `create`'s stdout
  and each co-signer's kit notes (r1 I-1 residual; r2 I-1; mr-codec
  `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`,
  `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`,
  `fj1_add_at5_passphrase_route`,
  `fj1_add_at5_seat_checks_no_fingerprints`, `fj1_kit_cosigner_at5`;".
- The sentence introducing (28) to (31) gains, after its report path:
  "; (19), (20) and (30) re-cut by the review r2 consensus
  (`design/agent-reports/fold-j1-r2-consensus-opus-on-fable.md`)".

### FOLLOWUPS `mr-fold-j1-build`

- **(19)**, L3132. Replace the line with: "  - **(19)** (review r1 C-1;
  re-cut by review r2 I-1, I-2) the kit sheets' "if this kit is new to
  this set" part: chain keys over the new card and every card given,
  retired ones included, the stub order, one mint line per chain key
  (filled where the run holds the xpub, copy-or-mint with XPUB
  otherwise), no part for an executor-mode heir; the order of a
  successor's step 1; a successor's new hot child's ms1 plate in a `hot`
  kit (mr-codec `kits.rs`, `create/chainrun.rs`); rows
  `fj1_add_kit_sheet_new_kit_part`,
  `fj1_succ_kit_sheet_new_kit_retired_seat`,
  `fj1_hot_kit_sheet_new_kit_part`, `fj1_add_at5_runs`: `owed-to-build`."
- **(20)**, L3133. Old "AT4's KIT_SEEDS and HOT_RECORD and AT5's
  SEAT_RECORD;" new "AT4's KIT_SEEDS and HOT_RECORD;". Old rows
  "`fj1_add_at4_runs`, `fj1_add_at5_runs`, " new "`fj1_add_at4_runs`, ".
- **(30)**, L3143. Replace the line with: "  - **(30)** (review r1 I-1
  residual, consensus Q3; re-cut by review r2 I-1) AT5's keys `--seeds
  "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, the hot
  child's ms1 plate clause on a shape that uses the hot seat, AT5p once
  after the AT5 lines (mr-codec `kits.rs`, `create/chainrun.rs`); rows
  `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`,
  `fj1_add_at5_passphrase_route`,
  `fj1_add_at5_seat_checks_no_fingerprints`, `fj1_kit_cosigner_at5`:
  `owed-to-build`."
- r2's deferred-minor entry: M-5's line gains "(AT5's KIT_SEEDS gloss,
  r2 I-1, is the model fix; AT4 runs at a `hot` kit when the child's ms1
  plate is given in KIT_SEEDS, measured)".

### TRACE

**Fixture (point 6)**, L6093-6094 (the sentence ends at L6094).
- Old: "every `create` below also passes
  `--no-other-cards-on-these-paths` and the tip):". New: "every `create`
  below also passes `--no-other-cards-on-these-paths` and the tip, and
  N, X, S, SA and R also `--hot-cold-seed` (their shape 1 spends with
  seat @0 alone while seat @0 sits in shape 0's quorum: without it
  today's card-wide test refuses, exit 1)):".
- After the **X** bullet (L6124-6126), add: "- **NP**: N's command with
  `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1
  --accept-typed-letter @2` added (no Fingerprints TLV). **AP**: A's
  command with `--addendum-to NP`. B′ is `root_fixtures::own_seed('B',
  5, "")`, a stand-in for seed B given without its passphrase."

**L6239 `fj1_add_at5_text`.** Append to its rule column: "; after the
last AT5 line, AT5p exactly once, in A's run and in SA's; no AT5 line of
A's run holds "hot child"".

**L6240 and L6241: replace. Add three rows after L6241.** Each quote
occurs in (S1).

```
| §5d | L20733 | "--for-spend --as policy --height H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>" | (run what you print; review r1 I-1, C-1; review r2 I-1) Dan's AT5 line (seat @3, letter G) as his new kit fills it: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<G words>" --keys <the @0 plate A's "if new to this set" line for seat @0 prints filled> <the @1 and @2 plates of its copy-or-mint lines (`fj1_add_kit_sheet_new_kit_part`)> <his kit notes' `--seat-check` values, each with its flag> --card <N's strings>`, H and T the tip: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @3; your seed: @3):", no `--kits-updated` asked; Alice's line (seat @0, letter B) at her kit: `… --seeds "<B words>" --keys <C's @1 and F's @2 plates of N> <G's @3 plate of A> <her seat-check values> --card <N's strings>`: exit 0, "policy (for registration on a signer holding one of seats @0, @3; your seed: @0):"; Dan's run with `--keys "<G3r0>" <his three plates>` in place of `--seeds "<G words>" --keys <his three plates>`: exit 1, stderr begins "mr: record 1: `member --for-spend` takes mk1 plates as keys"; no AT5 line of A's or SA's run holds "RECORD" | O | FJ1 | fj1_add_at5_runs | |
| §5d | L20737 | "the hot child's own ms1 plate among them where this kit holds it" | (run what you print; review r1 I-1 residual, consensus Q3; review r2 I-1) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run; @0 and @1 kept at round 0, the hot seat @2 at round 1, child 24/1 of B, letter <X1>) with `--role erin=cosigner:D,hot` added (the fixture asserts its strings equal HN1's): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), each holding ", the hot child's own ms1 plate among them where this kit holds it"; its AT5 lines for `--shape 0` hold no "hot child"; no AT5 line holds "RECORD". Alice's kit (creator:B,D, no mk1 plate), seat @0's shape-1 line: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" "<D words>" <her seat-check values> --card "<HN's strings>"`: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @1, @2):" (B fills @2 through HN1's hot entry); the same with `--seeds "<D words>" --keys <B's @0 plate of HN>` (B left out): exit 1, stderr holds "seat @2, letter <X1>: no seed and no plate given". Bob's kit (heir:D: B's @0 plate of HN, HN1's hot-seat @2 plate): `… --seeds "<D words>" --keys <B's @0 plate> <HN1's @2 plate> <his seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):"; without HN1's @2 plate: exit 1, "seat @2, letter <X1>: no seed and no plate given". Erin's kit (D's ms1 plate, child 24/1's ms1 plate from HN1's main list, the @0 plate and HN's round-0 @2 plate from her part): `… --seeds "<D words>" "<child 24/1's ms1 plate>" --keys <the @0 plate> <HN's @2 plate> <her seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seeds: @1, @2):" | O | FJ1 | fj1_add_at5_hot_shape_runs | |
| §5d | L20745 | "a seed with a passphrase cannot be given to `mr member` yet" | (run what you print; review r2 I-1) A's run prints AT5p exactly once, after its last AT5 line. Dan's AT5 line with G left out as for a seed with a passphrase, copy route: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys <G's @3 plate from Alice's A kit> <his @0, @1 and @2 plates> <his seat-check values> --card <N's strings>`: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @3):"; record route: the same with "<G3r0>" in place of G's @3 plate, first among `--keys`: exit 1, stderr begins "mr: record 1: `member --for-spend` takes mk1 plates as keys" and holds one `mk encode --xpub` command; that command run as printed under mk prints a plate whose strings equal A's "kit mk1 plate for seat @3" plate; the run with it in "<G3r0>"'s place: exit 0, the same first line | O | FJ1 | fj1_add_at5_passphrase_route | |
| §5d | L20738 | "KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give" | (run what you print; review r2 I-1) AP's AT5 line for seat @0 at Alice's kit, with B′ in B's place (a seed given without its passphrase): `mr member <AP's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B′ words>" --keys <C's @1 and F's @2 plates of NP> <G's @3 plate of AP> <her seat-check values> --card <NP's strings>`: exit 1, stderr holds "a wrong seed or passphrase there"; with B's words: exit 0. One-card guard, runnable today: `mr member <NP's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy` + tip `--seeds "<B′ words>" --keys <NP's @1 and @2 plates>`: exit 0, stderr holds "seat @0: unconfirmed"; the same with Alice's NP seat-check values (@1, @2): exit 1, stderr holds "no value given here names seat @0 (seed 1): a wrong seed or passphrase there" | O | FJ1 | fj1_add_at5_seat_checks_no_fingerprints | |
```

**L6303 `fj1_kit_cosigner_at5`.** Rule column, old: "Dan's notes hold
the AT5 line for seat @3; Carol's (F, used by no shape of A) none; N's
kits hold no AT5 line". New: "Dan's notes hold the AT5 line for seat @3,
then AT5p once; Carol's (F, used by no shape of A) neither; N's kits hold
no AT5 line and no AT5p".

**L6245: replace. Add two rows after it.** Files: `fj1_kits.rs`,
`fj1_succ.rs` and `fj1_hot.rs`. <N0>, <N1>, <A0>, <S0> are the (0, 0)
stubs `create` prints ("(0, 0) stub: <s> (shape k's)"). Each quote
occurs in (S3).

```
| §5d | L21094 | "under the heading \"if this kit is new to this set\"" | (review r1 C-1; review r2 I-2) A's kit sheets: Dan's (G) holds "if this kit is new to this set: mk1 plates: @0 at m/270028'/1'/0', @1 at m/270028'/1'/1', @2 at m/270028'/1'/2'; a copy of card <dN>"; Alice's (B) the same with @1 and @2 only; Bob's (C) @0 and @2; Carol's (F) @0 and @1. After A's "kit mk1 plate for seat @3" line, exactly three lines: "if new to this set, mk1 plate for seat @0 (letter B) at m/270028'/1'/0': `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" --policy-id-stub <N0> --policy-id-stub <N1> --policy-id-stub <A0>` (kits bob, carol, dan: one plate each)"; "if new to this set, mk1 plate for seat @1 (letter C) at m/270028'/1'/1': copy seat @1's mk1 plate at m/270028'/1'/1' from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <C's fp> --origin-path \"m/270028'/1'/1'\" --policy-id-stub <N0> --policy-id-stub <N1>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed C's signer exports at m/270028'/1'/1' (kits alice, dan: one plate each)"; seat @2's in the same form (letter F, F's fp, m/270028'/1'/2', `--policy-id-stub <N0>` alone, seed F's signer, kits alice, bob, dan). (run what you print) seat @1's (@2's) `mk encode` with XPUB C1r0's (F2r0's) xpub, run under mk, prints the @1 (@2) plate N's run printed, byte for byte; Dan's kit so made (G's ms1 plate, the three plates, cards N and A) runs his AT5 line (`fj1_add_at5_runs`) and `mr verify <A's strings> --network testnet --card <N's strings> --seeds "<G words>" --keys <the three plates>`: each exit 0 | O | FJ1 | fj1_add_kit_sheet_new_kit_part | |
| §5d | L21096 | "retired cards included" | (run what you print; review r2 I-2) SE, S's command with `--role erin=heir:C` in place of `--role bob=heir:C` (strings equal S's): Erin's main list is "mk1 plates: seat @2" (H, round 1); her part is exactly "if this kit is new to this set: mk1 plates: @0 at m/270028'/1'/0', @2 at m/270028'/1'/2'; a copy of card <dN>"; the lines after SE's "kit mk1 plate for seat @2" line hold "if new to this set, mk1 plate for seat @0 (letter B) at m/270028'/1'/0': `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" <one --policy-id-stub per stub of N's shapes 0 and 1, then S's shapes 0 and 1, each once>` (kits erin, carol: one plate each)" and "if new to this set, mk1 plate for seat @2 (letter F) at m/270028'/1'/2': copy seat @2's mk1 plate at m/270028'/1'/2' from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <F's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <N0>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed F's signer exports at m/270028'/1'/2' (kits alice, erin, carol: one plate each)", and no line for seat @2 at m/270028'/1'/34'. Erin's kit so made (C's words, the @0 plate, the round-1 @2 plate, the round-0 @2 plate minted with F2r0's xpub, cards N and S): `mr export <N's strings> --network testnet --card <S's strings> --seeds "<C words>" --keys <the three plates>` + tip: exit 0, stdout holds "retired card: <dN> (set <idN>), replaced by <dS>" and a descriptor carrying `[<F's fp>/270028h/1h/2h]` | O | FJ1 | fj1_succ_kit_sheet_new_kit_retired_seat | |
| §5d | L21102 | "a successor's new hot child's own ms1 plate goes to each kit whose role lists `hot`" | (review r2 I-1, I-2) HN1's command with `--role erin=cosigner:D,hot` added: Erin's main list holds "kit erin: child 24/1's own ms1 plate for hot seat @2" and no mk1 plate; her part is exactly "if this kit is new to this set: mk1 plates: @0 at m/270028'/1'/0', @2 at m/270028'/1'/2'; a copy of card <dHN>"; Bob's (heir:D) main list holds HN1's hot-seat @2 mk1 plate and his part the same two plates and the copy; Alice's (creator:B,D) part is exactly "if this kit is new to this set: a copy of card <dHN>". The lines after HN1's "kit mk1 plate" lines hold seat @0's filled line (B0r0's xpub, m/270028'/1'/0', one --policy-id-stub per stub of HN's shapes 0 and 1, then HN1's shapes 0 and 1, each once, kits bob, erin) and "if new to this set, mk1 plate for seat @2 (letter <X0>) at m/270028'/1'/2': copy seat @2's mk1 plate at m/270028'/1'/2' from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <X0's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <HN's shape-1 stub>`, XPUB the xpub of the `[fingerprint/path]xpub` record hot child B/24/0's signer (the hot device, or that child loaded on a signer from seed B) exports at m/270028'/1'/2' (kits bob, erin: one plate each)" (seed B is in the run's `--seeds`, and the line is still the copy-or-mint form); no line for seat @1 | O | FJ1 | fj1_hot_kit_sheet_new_kit_part | |
```

Run: `cargo nextest run --locked -E
'test(/(^|::)fj1_(add_at5_text|add_at5_runs|add_at5_hot_shape_runs|add_at5_passphrase_route|add_at5_seat_checks_no_fingerprints|kit_cosigner_at5|add_kit_sheet_new_kit_part|succ_kit_sheet_new_kit_retired_seat|hot_kit_sheet_new_kit_part)$/)'`:
9 tests.

Quote check:
- L6237's quote ("KIT_SEEDS this kit's seeds (words or ms1 plates, one
  quoted value each)") stays a substring of AT4 and of (S1).
- L6244's quote ("a sheet lists only the plates of the new card's
  **new seats**") and L6274's ("Mint plates only for its changed
  seats") stay substrings.
- The rows replaced or added are fj1_ rows, so no allowlist entry is
  needed.

## Residuals (Minor, for r2's deferred-minor entry; not folded)

- A sealed heir's bag label counts its plates ("and 2 mk1 plates").
  Whether the count includes the part's plates when the kit is new is
  not stated.
- AT5p and AT4 at a no-fingerprint card's passphrase seat both end in
  today's "carries no master fingerprint … give its seed" refusal, which
  waits on `mr-m11-passphrase-prompt` (already open).
