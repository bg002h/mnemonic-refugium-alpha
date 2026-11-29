# Fold J slice J1, r2 I-1 and I-2: architect answer (Opus)

Branch `spec/fold-j1`, head `a0044bd0`, read-only. Spec line numbers are at
that head (equal to r2's `13a04636` for the spec). `cargo build --locked`:
finished; every flag below checked against `target/debug/mr <verb> --help`
and `mk encode --help` at this head (`--card` and `--kits-updated` on
`member`/`address` are J1 flags, not yet built, as in every fj1_ row).

**Picks.**
- **I-1: Option A, completed (call it A+).** AT5 takes `--seeds "KIT_SEEDS"
  --keys KIT_PLATES KIT_SEAT_CHECKS`; SEAT_RECORD and KIT_RECORDS go; the
  KIT_SEEDS gloss (AT4's and AT5's) names the hot child's own ms1 plate
  (closes M-5); one line, AT5p, gives the passphrase route through the
  built record-to-plate refusal. No rule change, no code-rule reversal.
- **I-2: chain keys.** The part lists a copy of each chain card given, then
  one mk1 plate per chain key (seat, letter, round) that any shape of the
  new card or of a card given uses, that no Pubkeys TLV keys, that the main
  list does not give and that the role does not derive. A key the run holds
  gets today's filled `mk encode` line; any other gets "copy … or mint it:
  `mk encode --xpub XPUB …`" with every field but XPUB filled and XPUB's
  source named. A retired card's keys are included.

---

## 1. I-1: how AT5 gives the keys

### Facts checked in code (not re-derivable by review)

| fact | where |
|---|---|
| `member --for-spend` refuses a record as a key (RecordNotAKey), with the ready `mk encode` that mints its plate when the record sits at a seat path | `plates.rs:77-81, 2413-2455`; `error.rs:1816, 4840-4851`; pinned for `export` by `jf8_rp_d8_the_record_offers_mk_encode_run_under_mk_gives_a_plate_the_verb_takes` (`jf8_runprint.rs:1035`), for `member --for-spend` by `m11_cross.rs:181-184` |
| a seed that fills no seat is **not** refused in `member --for-spend` (so a kit's retired seed in KIT_SEEDS is harmless) | `error.rs:2215-2217` (SeedFillsNoSeat: "outside `export` and `member --for-spend`") |
| unconfirmed seeds only warn in `--for-spend`; untied plates never refuse there; a `--seat-check` mismatch sets the key aside (`leave_out`) | `seating.rs:4923-4927`; `seat.rs:884-897` |
| a plate at no seat path of the positional card is set aside, never refused (old-round plates in KIT_PLATES are harmless) | `seating.rs:2417-2424` |
| only the shape's own seats must be filled; a missing one is "seat @<i>, letter <L>: no seed and no plate given…" in every verb | `seating.rs:1407-1450`; `error.rs:4919-4932` |
| the hot seat is filled from <P>'s seed through the card's hot entry, or, without <P>, by the child's own plate given as a seed (its letter) | `seating.rs:84-94`; SPEC L14834-14836; `error.rs` SeatMissing hot text ("give the hot child's own words, or its parent seed … with `--seeds`") |
| an addendum carries no bundle list, and no addendum shape uses the hot seat (chain check 4), so AT5's hot cases arise on successors only, whose own bundle list has the hot entry | SPEC L19927-19935, L20497-20499 |
| header: one holder → "seat @i"; seeds fill some but not all holders → "one of seats …; your seed(s): …"; else "one of seats …" (a seed- or child-filled seat is `Seeded`, so it counts as "yours") | `member.rs:428-460`; `render.rs:843-847`; pinned form `jf3_items.rs:3054` |

### Every kit kind, per option

Fixtures as TRACE's fj1 block. "Erin" is HN1's run with `--role
erin=cosigner:D,hot` added (roles do not enter the card, so its strings are
HN1's). "Hal" is A's run with `--role hal=helper` added. Seat-check values
(`<sc>`) are each kit's notes' values, each with its flag. H, T the tip.

| kit kind | A+ (my pick): what AT5 prints, as that kit fills it | exit / stdout header | Option B (records as keys) |
|---|---|---|---|
| creator, Alice `creator:B` on A, seat @0 | `mr member <A> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" --keys <C@1 of N> <F@2 of N> <G@3 of A> <sc> --card <N>` | 0; `policy (for registration on a signer holding one of seats @0, @3; your seed: @0):` | needs the record of seat @0 from B's signer; header form undecided (no `SeatSource` for a record-supplied seat) |
| co-signer, one seed, new kit: Dan `cosigner:G` on A, seat @3 | `… --seeds "<G words>" --keys <@0 plate> <@1 plate> <@2 plate> <sc> --card <N>` (plates from his part, §2) | 0; `…one of seats @0, @3; your seed: @3):` | G3r0 record + plates; runs only after the rule change |
| co-signer whose seed no shape of the card uses: Carol `cosigner:F` on A | no AT5 line (A's shape uses @0, @3), no AT5p | n/a | same |
| two seeds of one shape, holds <P>: Alice `creator:B,D` on HN1, shape 1, seat @0 | `… --shape 1 … --seeds "<B words>" "<D words>" <sc> --card "<HN>"` (no `--keys`: no plate) | 0; `…one of seats @0, @1, @2):` (B fills @0 and, via HN1's hot entry, @2; D fills @1) | B, D and hot-device records; 3 records |
| role lists <P> only for the hot seat (HS: parent E fills no seat), shape using the hot seat | `--seeds` includes E's words; E fills the hot seat through the hot entry | 0; header as the seats filled | hot-device record |
| role lists `hot` without <P> (M-5): Erin `cosigner:D,hot` on HN1, shape 1, seat @1 | `… --shape 1 … --seeds "<D words>" "<X1's ms1 plate>" --keys <B@0 plate> <HN @2 plate> <sc> --card "<HN>"` | 0; `…one of seats @0, @1, @2; your seeds: @1, @2):` | hot-device record; works after the rule change |
| role lists `hot` only | no AT5 line (the hot seat is skipped) | n/a | same |
| heir `heir:D` (Bob) on HN1, shape 1, seat @1 (printed in `create`'s stdout; his notes carry no AT5, he is no co-signer) | `… --seeds "<D words>" --keys <B@0 of HN> <HN1's @2 plate> <sc> --card "<HN>"` | 0; `…one of seats @0, @1, @2; your seed: @1):` | D record + plates |
| helper, no seed (Hal on A) | no AT5 in a helper's notes; if run from `create`'s stdout: `--seeds` left out (new gloss), `--keys <@0> <@1> <@2> <@3 plates> <sc>` | 0; `…one of seats @0, @3):` | plates only: same |
| kit new to this set | as Dan (above); its plates are §2's part | 0 | needs §2 anyway |
| seed with a passphrase (any kit) | AT5p: seed left out, the seat's record added to `--keys` | 1, `record 1: \`member --for-spend\` takes mk1 plates as keys; …` + `mk encode …`; run it; rerun with the plate: 0, `…one of seats @0, @3):` (Dan) | records from the signer: works after the rule change |
| kit holding a retired seed (a seed no seat of the new card has) | given in KIT_SEEDS; fills no seat | 0 (not refused in `--for-spend`, `error.rs:2215`) | n/a |

**Undecided cells.** Option A as the reviewer wrote it leaves three: a
`hot`-without-<P> kit (is the child's ms1 plate one of "this kit's
seeds"?), a helper (`--seeds` with no value is a clap usage error), and a
passphrase seed (dead end: no seed, no own-seat plate, record refused). A+
decides all three. Option B leaves: the policy source and registrability
of a record-supplied seat, its fingerprint-disputed rule, whether a
seat check is then mandatory, and the re-pin of `m11_cross.rs:181-184`;
and reverses SPEC L10438-10442, L16849, L27959-27963 for one form.

**Funds safety.** A+: no. Every key comes from a seed (confirmed by
fingerprint or seat check) or a stub-bound plate; the passphrase route
goes through the existing refusal whose plate KIT_SEAT_CHECKS ties (a
wrong key is set aside, and the seat then fails "no seed and no plate
given", exit 1). Seeds typed into this run are the ones AT4 and AT53
already take at the same kit (secret-handling class, non-gating by the
2026-08-27 ruling). Option B: yes. A record supplies a key to a policy a
signer registers, with no stub binding and, on a card without Pubkeys,
nothing on the card tying it; a wrong record of another seat is taken by
Ledger and BitBox02 as an external key (SPEC L26913-26930), so the device
would show addresses not of this card. That reverses E48's rule that
every receiving address comes from the card's xpubs, mk1 plates or
confirmed seeds (SPEC L10432-10437).

**Why not the previous consensus's passphrase argument against seeds.**
It held (records reach a passphrase seat), but its route was refused by
the code. AT5p reaches the same seat through the record, turned into a
plate by the refusal that is already built and pinned.

### Spec text (I-1)

**(a) AT5.** Location: §5d *The `--kits-updated` gate*, L20727-20755.

Old: the whole bullet from "- **AT5**, the registration command." to
"fill, with the same test run on that kit's role alone." (L20727-20755,
quoted in full at L20727 of this head).

New:
> - **AT5**, the registration command. `create` for an addendum or a
>   successor prints, on stdout, per shape of the new card and per seat
>   that shape uses (shapes in order, seats ascending; the hot seat
>   skipped, since its key is the hot device's): "to sign for shape <k>
>   with the signer holding seat @<i> (letter <L>), register its policy:
>   `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --seeds "KIT_SEEDS"
>   --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`, KIT_SEEDS this kit's
>   seeds (words or ms1 plates, one quoted value each, the hot child's own
>   ms1 plate among them where this kit holds it), KIT_PLATES this kit's
>   mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the
>   `--seat-check` arguments this kit's notes give, each with its flag,
>   leaving `--seeds "KIT_SEEDS"` out at a kit that holds no seed and
>   `--keys` out at a kit that holds no mk1 plate; for another member, ask
>   the creator for its `--epoch` and `--slot`. Registering to sign needs
>   no `--kits-updated`" (review r8 M-3: <chain cards> as AT4's; review r2
>   I-1: `member --for-spend` takes no record as a key, §7 `export`, so a
>   kit's seeds fill the seats they hold, the hot seat through the hot
>   entry from <P>'s seed or by the hot child's own ms1 plate (§5c), and
>   its mk1 plates every other seat, as in AT4). After the last AT5 line,
>   `create` prints once, on stdout, **AT5p**: "a seed with a passphrase
>   cannot be given to `mr member` yet (`mr` takes no passphrase): leave it
>   out of KIT_SEEDS and, for each seat it fills on this card (the hot seat
>   too, where it is the hot child's parent), add to `--keys` the
>   `[fingerprint/path]xpub` record its signer exports at that seat's
>   origin path, as `mr decode` lists it (for the hot seat, the record the
>   hot device exports there); `mr` refuses the record and prints the `mk
>   encode` command that mints that seat's mk1 plate from it: run that
>   command, and give the plate it prints in the record's place" (review
>   r2 I-1: the record route of §7 `export`'s refusal; FOLLOWUPS
>   `mr-m11-passphrase-prompt`). Each co-signer's kit notes repeat the AT5
>   lines for the seats their seeds fill, then AT5p once.

**(b) AT4's gloss (M-5).** Location: §5d AT4, L20708-20709.
Old: "KIT_SEEDS this kit's seeds
(words or ms1 plates, one quoted value each), KIT_PLATES this kit's"
New: "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value
each, the hot child's own ms1 plate among them where this kit holds it),
KIT_PLATES this kit's"
(HOT_RECORD stays: in `address` it confirms the child-filled seat.)

**(c) Kit notes.** Location: §5d *Kit notes and pages*, L21009-21010.
Old: "Each co-signer's kit notes of an addendum or a successor carry
AT5's lines for the seats its seeds fill (above)."
New: "Each co-signer's kit notes of an addendum or a successor carry
AT5's lines for the seats its seeds fill, then AT5p (above)."

**Build impact.** Location: J1 status entry.
- (20), L9750. Old: "> (20) AT4's KIT_SEEDS and HOT_RECORD, AT5's SEAT_RECORD (r1 I-1), and"
  New: "> (20) AT4's KIT_SEEDS and HOT_RECORD (r1 I-1), and".
  In its row list, old "`fj1_add_at4_runs`, `fj1_add_at5_runs`," new
  "`fj1_add_at4_runs`,".
- (30), L9790-9792. Old: "> (30) AT5's KIT_RECORDS and when it prints (r1 I-1 residual; mr-codec
  > `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_hot_shape_runs`,
  > `fj1_add_at5_runs`;"
  New: "> (30) AT5's keys (`--seeds "KIT_SEEDS" --keys KIT_PLATES
  > KIT_SEAT_CHECKS`, no record), AT5p once after the AT5 lines (in
  > `create`'s stdout and each co-signer's kit notes), and the hot child's
  > own ms1 plate in AT4's and AT5's KIT_SEEDS gloss (r1 I-1 residual;
  > r2 I-1, M-5; mr-codec `kits.rs`, `create/chainrun.rs`); rows
  > `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`,
  > `fj1_add_at5_passphrase_route`, `fj1_add_at4_hot_child_kit_runs`,
  > `fj1_add_at5_text`, `fj1_kit_cosigner_at5`;"
- The sentence introducing (28) to (31) gains: "(30) re-cut by the r2
  consensus (`design/agent-reports/<r2 consensus report>`)".

**FOLLOWUPS `mr-fold-j1-build`.**
- (20), L3133. Old: "AT4's KIT_SEEDS and HOT_RECORD and AT5's SEAT_RECORD;" New: "AT4's KIT_SEEDS and HOT_RECORD;". Old rows "`fj1_add_at4_runs`, `fj1_add_at5_runs`, " new "`fj1_add_at4_runs`, ".
- (30), L3143. Replace with: "  - **(30)** (review r1 I-1 residual, consensus Q3; re-cut by review r2 I-1 and M-5) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, AT5p once after the AT5 lines, the hot child's own ms1 plate in AT4's and AT5's KIT_SEEDS (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at4_hot_child_kit_runs`, `fj1_add_at5_text`, `fj1_kit_cosigner_at5`: `owed-to-build`."
- `mr-fold-j1-spec-r1-deferred-minors`: its "AT4 hot-record note" line is closed by (b) (M-5).

### TRACE (I-1)

Replace L6240 and L6241; change L6239 and L6303; add two rows after L6241.
Each quote occurs in the new text above.

```
| §5d | L20733 | "--for-spend --as policy --height H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>" | (run what you print; review r1 I-1, C-1; review r2 I-1) Dan's AT5 line (seat @3, letter G) as his new kit fills it: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<G words>" --keys <the @0 plate his sheet's "if this kit is new to this set" part prints filled> <the @1 and @2 plates its two copy-or-mint lines' `mk encode` commands print, XPUB C1r0's and F2r0's xpub, run under mk> <his kit notes' `--seat-check` values, each with its flag> --card <N's strings>`, H and T the tip: exit 0, stdout holds "policy (for registration on a signer holding one of seats @0, @3; your seed: @3):", no `--kits-updated` asked; Alice's line (seat @0, letter B), `--seeds "<B words>" --keys <C's @1 and F's @2 plates of N> <G's @3 plate of A> <her seat-check values> --card <N's strings>`: exit 0, stdout holds "policy (for registration on a signer holding one of seats @0, @3; your seed: @0):"; no AT5 line of A's or SA's `create` stdout holds "RECORD" | O | FJ1 | fj1_add_at5_runs | |
| §5d | L20733 | "the hot child's own ms1 plate among them where this kit holds it" | (run what you print; review r1 I-1 residual; review r2 I-1, M-5) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), and no AT5 line holds "RECORD". Alice's kit (creator:B,D, no mk1 plate) fills seat @0's shape-1 line with `--keys` left out: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" "<D words>" <her seat-check values> --card "<HN's strings>"`: exit 0, stdout holds "policy (for registration on a signer holding one of seats @0, @1, @2):"; the same with `--seeds "<D words>" --keys <B's @0 plate of HN>` (B, the hot parent, left out): exit 1, stderr holds "seat @2, letter <X1>: no seed and no plate given". Bob's kit (heir:D: B's @0 plate of HN, HN1's hot-seat @2 plate): `… --shape 1 … --seeds "<D words>" --keys <B's @0 plate> <HN1's @2 plate> <his seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):". Erin's kit (HN1's command with `--role erin=cosigner:D,hot` added; the fixture asserts its strings equal HN1's): `… --shape 1 … --seeds "<D words>" "<X1's ms1 plate>" --keys <the @0 and HN @2 plates her sheet's part gives> <her seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seeds: @1, @2):" | O | FJ1 | fj1_add_at5_hot_shape_runs | |
| §5d | L20733 | "a seed with a passphrase cannot be given to `mr member` yet" | (run what you print; review r2 I-1) Dan's AT5 line followed by AT5p, his seed G left out as for a seed with a passphrase: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys "<G3r0>" <his @0, @1 and @2 plates> <his seat-check values> --card <N's strings>`: exit 1, stderr holds "record 1: `member --for-spend` takes mk1 plates as keys" and one `mk encode --xpub` command; that command run as printed under mk prints a plate; the same run with that plate in "<G3r0>"'s place: exit 0, stdout holds "policy (for registration on a signer holding one of seats @0, @3):" | O | FJ1 | fj1_add_at5_passphrase_route | |
| §5d | L20708 | "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it)" | (run what you print; review r2 M-5) HN1's AT4 for `--shape 1` as Erin's kit (above) fills it: `mr address <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --index 0 --seeds "<D words>" "<X1's ms1 plate>" --keys <the @0 and HN @2 plates her sheet's part gives> "<X1's record at m/270028'/1'/34'>" <her seat-check values> --kits-updated <dHN1> --height H --time T --card "<HN's strings>"`: exit 0, one receive address, equal to the one Alice's run of the same AT4 in `fj1_add_at4_runs` prints | O | FJ1 | fj1_add_at4_hot_child_kit_runs | |
```

L6239 `fj1_add_at5_text`: append to its rule: "; then AT5p exactly once, after the last AT5 line, in A's run and in SA's".
L6303 `fj1_kit_cosigner_at5`: "Dan's notes hold the AT5 line for seat @3" becomes "Dan's notes hold the AT5 line for seat @3, then AT5p once"; "Carol's (F, used by no shape of A) none" becomes "Carol's (F, used by no shape of A) neither".

Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_add_at(5_runs|5_hot_shape_runs|5_passphrase_route|4_hot_child_kit_runs|5_text)$/) | test(/(^|::)fj1_kit_cosigner_at5$/)'`: 6 tests.

Quote check: L6237's quote "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each)" stays a substring of (b). The two replaced rows are fj1_ rows: their quotes are fixed, no allowlist entry.

---

## 2. I-2: the "if this kit is new to this set" part

### The rule

A new kit is made by §5c's one rule applied to every card it is given
(the new card, and a copy of each chain card the run was given, retired
ones included, since `export` scans them for late deposits, *Heirs*). The
unit is a **chain key**: seat @<i> at its origin path on a card (its
letter and round there); two cards that give a seat the same letter and
round share it (an addendum's parent seat, a carry-over successor's kept
seat). The kit needs a plate for a chain key when (1) a shape of the new
card or of a chain card given uses it, (2) no such card keys it in its
Pubkeys TLV (E48: the card then carries the xpub), (3) the main list does
not give it, and (4) the role does not derive it. A role derives: a key
whose letter it lists; a card's hot seat when it lists the parent letter
of that card's hot entry; a hot seat whose child is the new card's hot
child when it lists `hot` (a retired card's other child it does not).

**Who mints each plate.** `create` holds the xpub of every key it was
given (`--keys`, `--hot-key`) or derives (a new or kept hot child), so it
prints that plate's `mk encode` filled, as today. Any other chain key is
one the run was not given: an addendum's parent seats its shapes do not
use, a successor's predecessor's replaced seats and earlier rounds, a room
successor's predecessor's every seat, a replaced hot child. `create`
prints its `mk encode` with every field filled except XPUB, and names
XPUB's source (seed <L>'s signer, or the old hot child's), as §5c's bag
re-mint does (SPEC L15419-15428), or a copy of that card's existing plate
from a kit that holds it. A minted plate carries the stubs of every given
shape that uses the key; a copy carries its own card's. Both pass the
stub check across a chain (L20524-20532), since the kit's commands give
every chain card. Where one card alone uses the key, the two are the
same string (the first TRACE row below asserts it).

**Not needed:** a key the role derives; a key a Pubkeys TLV carries; a
card seat no given shape uses. An executor-mode heir's kit holds no card
and no mk1 plate (§5c, `kits.rs:1789`), so its sheet has no such part.

### Per fixture: what the part lists and who mints it

| run | kit (role) | part's plates | minted by |
|---|---|---|---|
| A | Dan (cosigner:G) | @0 B r0 | A's run, filled (`--keys @0=B0r0`), stubs A0, N0, N1 |
| | | @1 C r0 | copy of N's @1 plate, or the printed `mk encode` with seed C's record at m/270028'/1'/1' (stubs N0, N1) |
| | | @2 F r0 | copy of N's @2 plate, or the printed `mk encode` with seed F's record at m/270028'/1'/2' (stub N0) |
| A | Alice (creator:B) | @1 C r0, @2 F r0 | as Dan's @1, @2 |
| A | Bob (heir:C) | @0 B r0; @2 F r0 | A's run; copy-or-mint (F) |
| A | Carol (cosigner:F) | @0 B r0; @1 C r0 | A's run; copy-or-mint (C) |
| S + `erin=heir:C` | Erin | @0 B r0 (S0, S1, N0, N1 stubs, each once); N's @2 F r0 (I-2b's case) | S's run (`@0=B0r0`); copy of N's @2 plate (Alice's or Bob's N kit), or mint from seed F's record at m/270028'/1'/2' |
| HN1 + `erin=cosigner:D,hot` | Erin | @0 B r0; HN's @2 X0 r0 | HN1's run; copy of HN's @2 plate (Bob's HN kit), or mint from hot child B/24/0's record at m/270028'/1'/2' |
| HN1 | Alice (creator:B,D) | none (B derives HN's and HN1's hot seats through each card's hot entry) | n/a |

### Spec text (I-2)

**(a) The part.** Location: §5d *Kit sheets of a later card*, L21091-21100.

Old:
> Whether a kit held
> this set's cards before the run is not known to `mr` (a card holds no
> roles, and `--role` is typed afresh on every run); so
> each sheet also lists, under the heading "if this kit is new to this
> set", an mk1 plate for every other seat of the chain that its role does
> not hold and that a shape of the live chain uses (as §5c's rule gives
> it, minted with the stubs of every card given whose shapes use the
> seat), and a copy of every card given to the run; a kit that already
> holds this set's plates sets those aside (review r1 C-1: §5c *Kits by
> role*'s one rule, since an address needs every xpub of the script).

New:
> Whether a kit held
> this set's cards before the run is not known to `mr` (a card holds no
> roles, and `--role` is typed afresh on every run); so
> each sheet also lists, under the heading "if this kit is new to this
> set", first "a copy of card <d> (set <set id>)" for each chain card
> given to the run (its `--addendum-to` or `--supersedes` card, then each
> `--card`, in that order), then one line per **chain key** the kit
> needs, in ascending seat order, then ascending round. A chain key is a
> seat's key at its origin path on a card, that is seat @<i> with that
> card's letter <L> and round <r> for it; cards that give a seat the same
> letter and round share one. The kit needs a chain key when a shape of
> the new card or of a chain card given uses it, no such card keys it in
> its Pubkeys TLV, the sheet's main list does not give its plate, and the
> kit's role does not derive it. A role derives a chain key whose letter
> it lists, a card's hot seat when it lists the parent letter of that
> card's hot entry, and a hot seat whose child is the new card's hot
> child when it lists `hot`. A chain key whose xpub the run holds (given
> with `--keys` or `--hot-key`, or a hot child the run derives) prints
> "seat @<i> (letter <L>, round <r>): `mk encode --xpub <xpub> <origin>
> --origin-path "<path>" <stubs>`"; any other prints "seat @<i> (letter
> <L>, round <r>): copy seat @<i>'s mk1 plate of card <d> from a kit that
> holds one, or mint it: `mk encode --xpub XPUB <origin> --origin-path
> "<path>" <stubs>`, XPUB the xpub of the `[fingerprint/path]xpub` record
> <source> exports at <path>". <path> is the chain key's origin path;
> <origin> is `--origin-fingerprint <fp>`, <fp> the fingerprint the cards
> carry for that seat at that key, or `--privacy-preserving` where they
> carry none; <stubs> is one `--policy-id-stub <stub>` for each shape that
> uses the chain key, the new card's shapes first, then each chain card
> given in the run's order, shapes ascending within a card, each stub
> once; <d> is the digest of the first chain card given, in the run's
> order, whose shape uses the chain key; <source> is "seed <L>'s signer",
> or, for a hot seat, "hot child <P>/<len>/<j>'s signer (the hot device,
> or that child loaded on a signer from seed <P>)", from that card's hot
> entry. A kit that already holds this set's cards and plates sets that
> part aside; a sheet whose kit holds no card and no mk1 plate by §5c (an
> executor-mode heir's) has no such part (review r1 C-1: §5c *Kits by
> role*'s one rule, since an address needs every xpub of the script;
> review r2 I-2: `create` holds only the keys it is given or derives, so
> another key's plate is copied or minted from its signer's record, as
> §5c re-mints a bag's plates, and a retired card's keys are listed since
> its shapes keep late deposits, *Heirs*).

**(b) Order of a successor, step 1.** Location: L20956-20957.
Old: "1. Engrave this successor. Mint plates only for its changed seats, as
  the kit sheets above list."
New: "1. Engrave this successor. Mint plates only for its changed seats,
  and the plates a kit new to this set needs, as the kit sheets above
  list."
(The addition's step 1, "mk1 plates as the kit sheets above list",
already covers the part. TRACE L6274's quote "Mint plates only for its
changed seats" stays a substring; L6273 compares the line to the spec.)

**Build impact (19)**, L9747-9749. Old:
> (19) the kit sheets' "if this kit is new to this set" part (r1 C-1;
> mr-codec `kits.rs`, `create/chainrun.rs`); rows
> `fj1_add_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;

New:
> (19) the kit sheets' "if this kit is new to this set" part (r1 C-1;
> r2 I-2: chain keys over the new card and every chain card given,
> retired ones included, a filled `mk encode` line for a key the run
> holds and a copy-or-mint line for any other; mr-codec `kits.rs`,
> `create/chainrun.rs`) and the order of a successor's step 1; rows
> `fj1_add_kit_sheet_new_kit_part`,
> `fj1_succ_kit_sheet_new_kit_retired_seat`,
> `fj1_hot_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;

**FOLLOWUPS `mr-fold-j1-build` (19)**, L3132. Replace with: "  - **(19)** (review r1 C-1; re-cut by review r2 I-2) the kit sheets' "if this kit is new to this set" part: chain keys over the new card and every chain card given, retired ones included, a filled `mk encode` line for a key the run holds, a copy-or-mint line for any other, no part for an executor-mode heir; the order of a successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_hot_kit_sheet_new_kit_part`, `fj1_add_at5_runs`: `owed-to-build`."

### TRACE (I-2)

Replace L6245; add two rows after it (files: `fj1_kits.rs` for the first
two, `fj1_hot.rs` for the third).

```
| §5d | L21094 | "under the heading \"if this kit is new to this set\"" | (review r1 C-1; review r2 I-2) A's kit sheets, each part exactly as the text gives it: Dan's (G) "a copy of card <dN> (set <idN>)", then "seat @0 (letter B, round 0): `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" --policy-id-stub <A's shape-0 stub> --policy-id-stub <N's shape-0 stub> --policy-id-stub <N's shape-1 stub>`", then "seat @1 (letter C, round 0): copy seat @1's mk1 plate of card <dN> from a kit that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <C's fp> --origin-path \"m/270028'/1'/1'\" --policy-id-stub <N's shape-0 stub> --policy-id-stub <N's shape-1 stub>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed C's signer exports at m/270028'/1'/1'", then seat @2's line in the same form (letter F, F's fp, m/270028'/1'/2', N's shape-0 stub only, seed F's signer); Alice's (B): the copy, then @1's and @2's copy-or-mint lines; Bob's (C): the copy, @0's filled line, @2's copy-or-mint line; Carol's (F): the copy, @0's filled line, @1's copy-or-mint line. (run what you print) Each copy-or-mint command run under mk with XPUB C1r0's (F2r0's) xpub prints, byte for byte, the @1 (@2) plate N's own run printed for Alice's kit; Dan's kit so made (G's ms1 plate, the three plates, cards N and A) runs his AT5 line (`fj1_add_at5_runs`) and `mr verify <A's strings> --network testnet --card <N's strings> --seeds "<G words>" --keys <the three plates>`: each exit 0 | O | FJ1 | fj1_add_kit_sheet_new_kit_part | |
| §5d | L21094 | "a retired card's keys are listed since its shapes keep late deposits" | (run what you print; review r2 I-2) S's command with `--role erin=heir:C` added: Erin's sheet's main list holds seat @2's plate (letter H, round 1); its part holds exactly "a copy of card <dN> (set <idN>)", then "seat @0 (letter B, round 0): `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" <one --policy-id-stub for each stub of S's shapes 0 and 1, then N's shapes 0 and 1, each once>`", then "seat @2 (letter F, round 0): copy seat @2's mk1 plate of card <dN> from a kit that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <F's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <N's shape-0 stub>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed F's signer exports at m/270028'/1'/2'", and no line for seat @1. Erin's kit so made (C's words, the @0 plate, the @2 round-1 plate, the @2 round-0 plate minted with F2r0's xpub, cards N and S): `mr export <N's strings> --network testnet --card <S's strings> --seeds "<C words>" --keys <the three plates>` + tip: exit 0, stdout holds "retired card: <dN> (set <idN>), replaced by <dS>", and every descriptor it prints for card N equals one that `mr export <N's strings> --network testnet --seeds "<B words>" "<C words>" "<F words>"` + tip prints | O | FJ1 | fj1_succ_kit_sheet_new_kit_retired_seat | |
| §5d | L21094 | "and a hot seat whose child is the new card's hot child when it lists `hot`" | (review r2 I-2) HN1's command with `--role erin=cosigner:D,hot` added: Erin's part holds exactly "a copy of card <dHN> (set <idHN>)", then seat @0's filled line (B0r0's xpub, m/270028'/1'/0', the stubs of HN1's shapes then HN's that use @0, each once), then "seat @2 (letter <X0>, round 0): copy seat @2's mk1 plate of card <dHN> from a kit that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <X0's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <HN's shape-1 stub>`, XPUB the xpub of the `[fingerprint/path]xpub` record hot child B/24/0's signer (the hot device, or that child loaded on a signer from seed B) exports at m/270028'/1'/2'", and no line for seat @1 or for HN1's seat @2; Alice's (creator:B,D) part holds the copy of card HN and no plate line; Bob's (heir:D) part: the copy, seat @0's filled line, and HN's seat @2 copy-or-mint line | O | FJ1 | fj1_hot_kit_sheet_new_kit_part | |
```

Run: `cargo nextest run --locked -E 'test(/(^|::)fj1_(add_kit_sheet_new_kit_part|succ_kit_sheet_new_kit_retired_seat|hot_kit_sheet_new_kit_part)$/)'`: 3 tests.

---

## Points not decided here (one line each)

- That a `hot` role's sheet lists a successor's new hot child's ms1 plate in its main list (Erin's X1) follows from "today's kit sheets by role … for changed seats", but no J1 row pins it; the I-1 and I-2 rows above assume it.
- KIT_SEAT_CHECKS in AT5 is my addition, not the reviewer's; it changes no exit code in the rows above (for `--for-spend` a mismatch only sets a key aside), so it can be dropped without touching anything else.
- AT5p uses a refusal as a step (one rerun per passphrase seat); whether the owner prefers that or waits for `mr-m11-passphrase-prompt` is a wording and UX call, not a correctness one.
- The <stubs> order (new card first, then the run's card order, shapes ascending) is my choice; the first I-2 row's byte-for-byte check holds only if N's own sheet orders its stubs by shape, which the build confirms.
