# Fold J slice J1, review r2 consensus: Fable on the Opus architect (I-1, I-2)

Branch `spec/fold-j1`, head `2a3aef0a` (the spec, TRACE and FOLLOWUPS are
unchanged since r2's `13a04636`; every line number below is current).
Read-only; this file is the only thing written. Inputs:
`fold-j1-r2-architect-opus.md`, `fold-j1-r2-architect-fable.md`,
`fold-j1-spec-r2.md` (I-1, I-2, M-5), SPEC §5d, `DESIGN_fold_J.md`.
Every command below was run against `target/debug/mr` built at this
head (`cargo build --locked`, finished) on the scratch cards of the Fable
report (N: the TRACE fixture's `N.shapes`, seeds B, C, F; HN:
`--seat-map B,D,hot --hot-child B:24`, roles alice=creator:B,D,
bob=heir:D, hal=helper, eve=cosigner:hot; NP: N with seed B given a
BIP-39 passphrase; HNE: HN with `--role erin=cosigner:D,hot`), the
seeds `root_fixtures::own_seed`'s, generated under `target/` (gitignored).
The chain flags are not built, so chain runs are pinned by the one-card
run of the same verb and code path.

Agreed before this round, not re-argued: I-1 is option A (`--seeds
"KIT_SEEDS" --keys KIT_PLATES`, SEAT_RECORD and KIT_RECORDS deleted, no
rule change); I-2's part lists a copy of each chain card given plus an
mk1 plate per chain key the role does not hold and the main list does
not give, each with an `mk encode` line.

## Marks, one per point

| # | point | mark | decisive case (measured) |
|---|---|---|---|
| 1 | KIT_SEAT_CHECKS in AT5 | **CONCEDE** (keep it) | another set's plate at seat @0's path, `member --for-spend --as policy` with no seat check: **exit 0**, the policy printed with "warning: seat 0 is fingerprint-disputed: the policy is offered for display only" (a card without fingerprints would say nothing); with the kit's `--seat-check` value altered in one digit: **exit 1**, "mr: seat @0: plate 1 has sc:…, not `--seat-check` value 1: its key half differs, so this seat's key is not the one the value was made from …". So the value is what refuses a wrong plate here; Opus's "a mismatch only sets a key aside" is inexact (the key half refuses). AT4 and AT53 already carry the values; a correct kit's exit codes and headers are unchanged (every row below re-run with the values: same results). |
| 2 | AT5p (a refusal as a step) vs today's refusal texts; wait for `mr-m11-passphrase-prompt`? | **MERGE** | both routes work today: (i) seed B's words without its passphrase: exit 1, "seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 8d8cd58a, not the card's bfb4cb20: a wrong seed or a wrong passphrase? (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out and give seat @0's mk1 plate with `--keys` (kits that do not hold seat @0's seed hold its mk1 plate; …)"; (ii) B's record from the passphrase signer among `--keys`: exit 1, "record 1: `member --for-spend` takes mk1 plates as keys; … `mk encode --xpub … --policy-id-stub 9229657a --policy-id-stub 205fd1f3`", that command run under mk prints **the same strings as the kit's @0 plate**, and the rerun with it exits 0, "policy (for registration on a signer holding one of seats @0, @1, @2):". So the gap is decided by one clause in AT5's gloss naming both ways (the plate from a kit that holds one, or minted from the signer's record through the refusal's ready `mk encode`), not by a separate AT5p line: a printed step that *is* a refusal becomes dead text the day the prompt lands, and the clause stays true after it. No waiting: the prompt is a FOLLOWUP, not a gate. The record-then-mint-then-rerun is pinned inside `fj1_add_at5_runs` (Opus's `fj1_add_at5_passphrase_route` folded in; no sixth row). |
| 3 | KIT_SEEDS gloss naming the hot child's own ms1 plate (closes M-5) vs the hot and no-key cells | **MERGE** | the child's ms1 plate given with `--seeds` fills the hot seat in `member --for-spend` (exit 0, "… one of seats @0, @1, @2; your seed: @2):", "seat @2: confirmed by the Fingerprints TLV") **and in `address`** (Eve's kit: child's ms1 plate, B's and D's plates, her two seat-check values: exit 0, the address equal to Alice's run with B's and D's words). So the one phrase closes M-5 on AT4 too; both glosses get it (one wording, not two). Fable's no-key cells are kept and completed with Opus's "leaving `--seeds "KIT_SEEDS"` out at a kit that holds no seed": `--seeds` with no value is clap's "a value is required for '--seeds <seeds>...'", exit 2, and a helper's plates-only run exits 0. M-5 is closed by this fold, not deferred (it is the same gloss I-1 rewrites). The AT4 assertion goes into the existing `fj1_add_at4_runs` row, no new row. |
| 4 | I-2 details | **MERGE** (see each) | **stub order: HOLD Fable** (cards in the order given to the run, the new card last, shapes in order, each stub once): stub order is on the wire (`mk encode --help`: "Stub order is on the wire"; B's plate minted with its two stubs swapped is a different string, measured), and the run's card order is already what AT4's `<chain cards>` prints, so the implementer reads it from argv; Opus's new-card-first has no stated reason. **XPUB source: MERGE** (Opus's "copy seat @<i>'s mk1 plate of card <d> from a kit that holds one, or mint it" line form, with Fable's `mk decode` `xpub:` line named as a source beside the signer's record: `mk decode` prints "xpub:                tpub…", measured). **Executor-mode heir exclusion: CONCEDE** (one clause; SPEC L10115 "an executor-mode heir's kit holds none", `kits.rs:3174`). **Successor step 1: CONCEDE** ("only for its changed seats" contradicts a new kit's plates; L6274's quote stays a substring). **Skip list: CONCEDE** Pubkeys-TLV-keyed keys (E48, §2 L10433-10436: `member` and `address` need a plate only "for every seat the card's Pubkeys TLV does not key"); role-derived keys are the same rule in both reports (AGREED). **Line placement: HOLD Fable** (the sheet names the plates, the `mk encode` commands print once after today's "kit mk1 plate for seat @<i>" lines with "(kits <list>: one plate each)", as today's output is shaped, N's stdout L228-230; Opus repeats the full command in every sheet). **Which keys the run fills: a decided narrowing of both**: the run fills a line from `--keys`, `--hot-key`, a Pubkeys entry, or the new card's hot child; it derives no other key (a retired card's hot child prints XPUB even on a `--seeds` run), so the output does not depend on the hot form. |
| 5 | a `hot` role's sheet lists the new hot child's ms1 plate in its main list | **MERGE** (true by §5c, not pinned; decided in text) | §5c *Kits by role* L15072-15080: a role listing `hot` "holds the child's own ms1 plate, labelled 'hot child <len>/<i> of seed <parent>: …' and no mk1 plate for the hot seat"; measured on a first card: `--role erin=cosigner:D,hot` is accepted and her sheet reads "ms1 plates: seed D, hot child 24/0 of seed B" / "mk1 plates: seat @0". *Kit sheets of a later card* says "today's kit sheets by role (§5c) for the new card, with one change" (plates of changed seats only), and the hot seat of a successor is a changed seat, so the child's ms1 plate is in the main list by the one rule; but the text only says it for "A new seat's seed". One sentence decides it, and the hot row pins it. |
| 6 | the TRACE fixture's N is refused by today's `create` without `--hot-cold-seed` | **AGREED** (verified) | N's command as the fixture writes it: **exit 1**, "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (shape 1's `pk(@0)` beside shape 0's `multi`). With the flag: exit 0. On a card the test does not reach (HN) the flag is a warning only ("`--hot-cold-seed`: … the flag changes nothing", exit 0), so the fix names the cards that carry N's shape set. One line in the fixture preamble, below. |

Two facts the rows below rest on, checked in code and measured:
- The stub of these cards is the **template id** (`plates.rs:1031-1040`: a
  card without a Pubkeys TLV, which every `create` card is, prints its
  template id as the (0, 0) stub; §2 L10300-10311). So a successor's shape
  of the same template as the predecessor's prints the same stub, and
  "each stub once" collapses S's and R's shapes onto N's stubs and HN1's
  onto HN's. The Fable report's "<S0>" and "<HN1s1>" are therefore
  <N0> and <HNs1>; the rows below say so, and the byte-for-byte checks
  gain two cases (Erin's @0 plate on S equals Alice's N-kit @0 plate).
- `member --for-spend` never refuses an untied plate (`seat.rs:893-897`
  guards `Member`/`Address` only) and tolerates a given seed that fills
  no seat (exit 0, "warning: seed 2 (letter G, fp …) fills no seat of this
  card: not checked here"), so a kit's whole KIT_SEEDS and KIT_PLATES can
  be typed as printed at any kit kind.

---

## The merged text (fold verbatim)

### S1. SPEC L20706-20707, AT4's gloss (closes r2 M-5)

Old:
> `mr current`, I the next unused index, KIT_SEEDS this kit's seeds
> (words or ms1 plates, one quoted value each), KIT_PLATES this kit's

New:
> `mr current`, I the next unused index, KIT_SEEDS this kit's seeds
> (words or ms1 plates, one quoted value each; at a kit that lists
> `hot`, the hot child's own ms1 plate among them), KIT_PLATES this kit's

(HOT_RECORD and its print condition stay: in `address` it confirms the
child-filled seat. The parenthetical at the end of AT4, "review r1 I-1:
…", gains ", review r2 M-5: the child's ms1 plate" after "§5c".)

### S2. SPEC L20727-20755, AT5

Old: the whole bullet, from "- **AT5**, the registration command." to
"with the same test run on that kit's role alone." inclusive.

New:
> - **AT5**, the registration command. `create` for an addendum or a
>   successor prints, on stdout, per shape of the new card and per seat
>   that shape uses (shapes in order, seats ascending; the hot seat
>   skipped, since its key is the hot device's): "to sign for shape <k>
>   with the signer holding seat @<i> (letter <L>), register its policy:
>   `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --seeds "KIT_SEEDS"
>   --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`, KIT_SEEDS this kit's
>   seeds (words or ms1 plates, one quoted value each; at a kit that lists
>   `hot`, the hot child's own ms1 plate among them), KIT_PLATES this
>   kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the
>   `--seat-check` arguments this kit's notes give, each with its flag,
>   leaving `--seeds "KIT_SEEDS"` out at a kit that holds no seed and
>   `--keys` out at a kit that holds no mk1 plate; a seed with a
>   passphrase fills no seat here (`member` takes none yet): leave it out
>   and give its seat's mk1 plate instead, copied from a kit that holds
>   one, or minted from the `[fingerprint/path]xpub` record its signer
>   exports at the seat's path (`mr` refuses that record and prints the
>   `mk encode` command that mints the plate); for another member, ask
>   the creator for its `--epoch` and `--slot`. Registering to sign needs
>   no `--kits-updated`" (review r8 M-3: <chain cards> as AT4's; review
>   r1 I-1 and review r2 I-1, consensus: KIT_SEEDS and KIT_SEAT_CHECKS,
>   since a kit holds no mk1 plate for the seats its seeds fill and
>   `member --for-spend` takes no device record as a key, §7 `member`,
>   §2; the hot seat is filled by seed <P> among KIT_SEEDS at a kit that
>   lists <P>, §5c "for the hot seat, the child the bundle entry names",
>   by the child's own ms1 plate at a kit that lists `hot`, and by its
>   mk1 plate at any other kit, so no record is printed and no path is
>   filled; a `--seat-check` value refuses a plate whose key is not the
>   seat's, which `--for-spend` otherwise takes as given; the passphrase
>   route is §7 `member`'s refusal of a record, which prints the ready
>   `mk encode`, until FOLLOWUPS `mr-m11-passphrase-prompt`). <chain
>   cards> is AT4's. Each co-signer's kit notes repeat the lines for the
>   seats their seeds fill.

Deleted with it: SEAT_RECORD, its gloss and `<path>`; KIT_RECORDS, its
clause, its print condition and its hot-seat part; `<hot path>`'s filling
rule; "with the same test run on that kit's role alone". SPEC L21009-21010
(the kit notes line) is unchanged: no AT5p. SPEC L22002 (`verify`'s
`"SEAT_RECORD_1"`) is unrelated and unchanged.

### S3. SPEC L20956-20957, order of a successor, step 1

Old:
> "1. Engrave this successor. Mint plates only for its changed seats, as
>   the kit sheets above list."

New:
> "1. Engrave this successor. Mint plates only for its changed seats,
>   and the plates a kit new to this set needs, as the kit sheets above
>   list."

(TRACE L6274's quote "Mint plates only for its changed seats" stays a
substring; L6273 compares the five lines to the spec, so it follows.)

### S4. SPEC L21094-21103, the "if this kit is new to this set" part

Old: from "each sheet also lists, under the heading" (L21094) to "A
sheet's set id, card digest and `--seat-check` lines are the new
card's." (L21103) inclusive.

New:
> each sheet also lists, under the heading "if this kit is new to this
> set", a copy of every chain card given to the run and an mk1 plate for
> every **chain key** that its role does not hold and that its main list
> does not give. A chain key is a seat's key at its origin path on a card
> given to the run or on the new card (seat @<i>, with that card's letter
> <L> and round <r> for it; cards that give the seat the same path share
> one) such that a shape of that card uses the seat (retired cards
> included: their plates stay in every kit, *The order of a successor*
> step 4) and no card of the chain, given or new, keys it in its Pubkeys
> TLV (the card then carries the xpub, §2). A role holds a chain key when
> it lists the seat's letter at that path (a replaced seed's old letter
> is held by no role), and holds a hot seat's when it lists that card's
> hot parent, or lists `hot` and the key is the new card's hot child; an
> executor-mode heir's sheet, whose kit holds no card and no mk1 plate
> (§5c *Heir card modes*), has no such part. The part is two lines under
> the heading, at today's places for that role (a sealed heir's in the
> bag): "copies of cards <list>", each "<d> (set <set id>)", in the order
> the cards were given to the run (the `--addendum-to` or `--supersedes`
> card, then each `--card`; "a copy of card <d> (set <set id>)" for one),
> and "mk1 plates: <list>", each "seat @<i> (letter <L>, round <r>)",
> ascending seat then round ("mk1 plates: none" when the role needs no
> plate). Each such plate carries the stubs of every shape of every card
> given and of the new card that uses the seat at that path, each stub
> once, in the order the cards were given to the run, the new card's
> last, each card's shapes in order (stub order is on the wire, `mk
> encode --help`). Its mint line, printed once after today's "kit mk1
> plate for seat @<i>" lines, reads "if new to this set, mk1 plate for
> seat @<i> (letter <L>, round <r>): `mk encode --xpub <xpub> <origin>
> --origin-path "<path>" <stubs>` (kits <list>: one plate each)" when the
> run holds the key's xpub, and otherwise "if new to this set, mk1 plate
> for seat @<i> (letter <L>, round <r>): copy seat @<i>'s mk1 plate of
> card <d> from a kit that holds one, or mint it: `mk encode --xpub XPUB
> <origin> --origin-path "<path>" <stubs>`, XPUB the xpub of the
> `[fingerprint/path]xpub` record <source> exports at <path>, or the
> `xpub:` line `mk decode` prints for that plate (kits <list>: one plate
> each)". <path> is the chain key's origin path; <origin> is
> `--origin-fingerprint <fp>`, <fp> the seat's master fingerprint on the
> card that holds the key, or `--privacy-preserving` on a card without
> fingerprints; <stubs> is one `--policy-id-stub <stub>` per stub, in the
> order above; <d> is the first card given, in the run's order, whose
> shape uses the key; <source> is "seed <L>'s signer", or, for a hot
> seat, "hot child <P>/<len>/<j>'s signer (the hot device, or that child
> loaded on a signer from seed <P>'s ms1 plate)", from that card's hot
> entry; <list> is the kits whose part names the plate, in `--role`
> order. The run holds a chain key's xpub when the key was given with
> `--keys` or `--hot-key`, a card given carries it in its Pubkeys TLV, or
> it is the new card's hot child, which the run derives; it derives no
> other key for this (a retired card's hot child prints XPUB even when
> its parent seed was given). A copied plate carries its own card's
> stubs, a minted one the stubs above; both pass the stub check across a
> chain, and where one card's shapes alone use the key the two are the
> same string. A kit that already holds this set's cards and plates sets
> the part aside (review r1 C-1: §5c *Kits by role*'s one rule, since an
> address needs every xpub of the script; review r2 I-2, consensus: the
> chain-key rule, the stub order and the copy-or-mint line, since
> `create` holds only the keys it is given or derives and a retired
> card's shapes keep late deposits, *Heirs*). A new seat's seed gets an
> ms1 plate as any lettered seed does (§5c "Making a lettered seed"), and
> a successor's new hot child gets its own ms1 plate in a kit that lists
> `hot`, labelled as §5c *Kits by role* labels it, with no mk1 plate for
> the hot seat there (review r2 consensus, point 5). A sheet's set id,
> card digest and `--seat-check` lines are the new card's.

### S5. SPEC Build impact, J1 status entry

**L9747-9749, (19).** Old:
> (19) the kit sheets' "if this kit is new to this set" part (r1 C-1;
> mr-codec `kits.rs`, `create/chainrun.rs`); rows
> `fj1_add_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;

New:
> (19) the kit sheets' "if this kit is new to this set" part: chain
> keys over the new card and every chain card given, retired ones
> included, Pubkeys-keyed and role-held keys left out, the stub order,
> a filled `mk encode` line for a key the run holds and a copy-or-mint
> line for any other, no part for an executor-mode heir, the new hot
> child's ms1 plate in a `hot` kit, and the order of a successor's step
> 1 (r1 C-1, r2 I-2 and consensus; mr-codec `kits.rs`,
> `create/chainrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`,
> `fj1_succ_kit_sheet_new_kit_retired_seat`,
> `fj1_hot_kit_sheet_new_kit_old_child`, `fj1_add_at5_runs`;

**L9750-9751, (20).** Old: "(20) AT4's KIT_SEEDS and HOT_RECORD, AT5's
SEAT_RECORD (r1 I-1), and". New: "(20) AT4's and AT5's KIT_SEEDS, with
the hot child's ms1 plate at a `hot` kit, and AT4's HOT_RECORD (r1 I-1,
r2 I-1 and M-5), and". Its row list is unchanged.

**L9790-9792, (30).** Old:
> (30) AT5's KIT_RECORDS and when it prints (r1 I-1 residual; mr-codec
> `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_hot_shape_runs`,
> `fj1_add_at5_runs`;

New:
> (30) AT5's keys, `--seeds "KIT_SEEDS" --keys KIT_PLATES
> KIT_SEAT_CHECKS`, never a record: the hot seat from KIT_SEEDS (seed
> <P>, or the child's own ms1 plate) or KIT_PLATES, `--seeds` left out
> at a kit without a seed and `--keys` at a kit without a plate, and
> the passphrase clause (r1 I-1 residual, consensus Q3 as corrected by
> r2 I-1 and its consensus,
> `design/agent-reports/fold-j1-r2-consensus-fable-on-opus.md`;
> mr-codec `kits.rs`, `create/chainrun.rs`); rows
> `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_runs`;

**L9779, the sentence introducing (28) to (31)** gains, after its report
path: ", (30) re-cut by the r2 consensus".

### S6. FOLLOWUPS `mr-fold-j1-build`

**L3132, (19).** Replace the line with: "  - **(19)** (review r1 C-1;
re-cut by review r2 I-2 and its consensus) the kit sheets' "if this kit
is new to this set" part: chain keys over the new card and every chain
card given, retired ones included, Pubkeys-keyed and role-held keys left
out, the stub order, a filled `mk encode` line for a key the run holds
and a copy-or-mint line for any other, no part for an executor-mode
heir, the new hot child's ms1 plate in a `hot` kit; the order of a
successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`); rows
`fj1_add_kit_sheet_new_kit_part`,
`fj1_succ_kit_sheet_new_kit_retired_seat`,
`fj1_hot_kit_sheet_new_kit_old_child`, `fj1_add_at5_runs`:
`owed-to-build`."

**L3133, (20).** "AT4's KIT_SEEDS and HOT_RECORD and AT5's SEAT_RECORD;"
becomes "AT4's and AT5's KIT_SEEDS (the hot child's ms1 plate at a `hot`
kit, r2 I-1 and M-5) and AT4's HOT_RECORD;". Its rows are unchanged.

**L3143, (30).** Replace the line with: "  - **(30)** (review r1 I-1
residual, consensus Q3; re-cut by review r2 I-1 and its consensus) AT5's
keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS`, never a
record: the hot seat from KIT_SEEDS or KIT_PLATES, `--seeds` and
`--keys` each left out at a kit that has nothing for it, the passphrase
clause (mr-codec `kits.rs`, `create/chainrun.rs`); rows
`fj1_add_at5_hot_shape_runs`, `fj1_add_at5_runs` (re-pinned to
`member.rs`'s headers): `owed-to-build`."

**The r2 deferred-minors entry** (the one the fold creates for r2's
M-1 to M-13 and N-1, N-2): M-5's line reads "M-5: closed by the r2 I-1
fold (AT4's KIT_SEEDS gloss names the hot child's ms1 plate; pinned in
`fj1_add_at4_runs`)", not deferred.

### S7. TRACE, section "Fold J, slice J1"

**Fixtures preamble, L6093-6094.** Old: "every `create` below also
passes `--no-other-cards-on-these-paths` and the tip):". New: "every
`create` below also passes `--no-other-cards-on-these-paths` and the
tip, and N's, S's, SA's, R's and X's pass `--hot-cold-seed` too (shape
1's `pk(@0)` spends alone beside shape 0's quorum: without it today's
`create` refuses N, exit 1, "seat @0's seed alone spends now, and the
same seed sits in a multi-key quorum at seat @0: whoever holds its
device holds that quorum key too; pass `--hot-cold-seed` to accept"; on
a card the test does not reach the flag only warns); `<N0>`, `<N1>`,
`<A0>`, `<HN0>` and `<HNs1>` are the (0, 0) stubs `create` prints for
N's, A's and HN's shapes (its "(0, 0) stub: <s> (shape 0's), …" line),
read by `fj1_common`; these cards carry no Pubkeys TLV, so a stub is the
template id (§2) and S's, SA's, R's and HN1's shapes print N's, A's and
HN's stubs again (the fixture asserts it)):".

**L6237 `fj1_add_at4_runs`.** New quote: `"KIT_SEEDS this kit's seeds
(words or ms1 plates, one quoted value each; at a kit that lists
\`hot\`, the hot child's own ms1 plate among them)"`. Append to its rule
column, before the final ` | O |`: "; Erin's kit (HN1's run with `--role
erin=cosigner:D,hot` added; the fixture asserts its strings equal HN1's,
roles entering no card) fills the first with `--seeds "<D words>" "<X1's
ms1 plate>" --keys <B's @0 plate of HN> "<X1's record at
m/270028'/1'/34'>"`, her seat-check values, `--kits-updated <dHN1>` and
the tip: exit 0, the address Alice's run prints (review r2 M-5)".

**L6240 `fj1_add_at5_runs`.** Replace the row with:

```
| §5d | L20733 | "--for-spend --as policy --height H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>" | (run what you print; review r1 I-1, C-1; review r2 I-1) Dan's AT5 line (seat @3, letter G) as his new kit fills it: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<G words>" --keys <B's @0 plate, from his sheet's "if this kit is new to this set" part> <his kit notes' `--seat-check` values, each with its flag> --card <N's strings>`, H and T the tip: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @3; your seed: @3):" (`member.rs`: @0 and @3 counted, @3 the runner's), no `--kits-updated` asked; Alice's line (seat @0, letter B) at her kit: `… --seeds "<B words>" --keys <G's @3 plate, from A's sheet> <her seat-check values> --card <N's strings>`: exit 0, "policy (for registration on a signer holding one of seats @0, @3; your seed: @0):"; the passphrase route (seed G left out, as for a seed with a passphrase): Dan's run with `"<G3r0>"` among `--keys` in place of `--seeds "<G words>"`: exit 1, stderr holds "record 2: `member --for-spend` takes mk1 plates as keys" and one `mk encode --xpub` command (`plates.rs` `RecordNotAKey`, the guard that this text prints no record); that command run under mk prints the strings of G's @3 plate of A's sheet; the same run with that plate in "<G3r0>"'s place: exit 0, "policy (for registration on a signer holding one of seats @0, @3):"; no AT5 line of A's or SA's run holds "RECORD" or a filled path (the fixture asserts it) | O | FJ1 | fj1_add_at5_runs | |
```

**L6241 `fj1_add_at5_hot_shape_runs`.** Replace the row with:

```
| §5d | L20733 | "the hot seat is filled by seed <P> among KIT_SEEDS at a kit that lists <P>" | (run what you print; review r1 I-1 residual, consensus Q3; review r2 I-1) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run; @0 and @1 kept at round 0, the hot seat @2 at round 1, child 24/1 of B, letter <X1>): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), and no AT5 line of its run holds "RECORD" or a filled path. Alice's kit (creator:B,D, no mk1 plate) fills seat @0's shape-1 line with `--keys` left out: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" "<D words>" <her seat-check values> --card "<HN's strings>"`, H and T the tip: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @1, @2):" (every seat the runner's: @2 from B's child 24/1, `seating.rs` `bip85_child`), stderr holds "seat @2: confirmed by the Fingerprints TLV", no `--kits-updated` asked; the same with `--seeds "<D words>" --keys <B's @0 plate of HN>` (B, the hot parent, left out): exit 1, stderr holds "seat @2, letter <X1>: no seed and no plate given: the hot seat is child 24/1 of seed B: give the hot child's own words, or its parent seed, if it has no passphrase (`mr` takes none here), with `--seeds`, or the hot seat's mk1 plate with `--keys`" (today's text, `seating.rs`). Bob's kit (heir:D: B's @0 plate of HN and HN1's @2 plate) fills seat @1's line: `… --seeds "<D words>" --keys <B's @0 plate> <HN1's @2 plate> <his seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):". Erin's kit (HN1's run with `--role erin=cosigner:D,hot` added; its strings equal HN1's): her notes carry seat @1's line and not seat @0's; as her kit fills it, `… --seeds "<D words>" "<X1's ms1 plate>" --keys <B's @0 plate of HN> <her seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seeds: @1, @2):" | O | FJ1 | fj1_add_at5_hot_shape_runs | |
```

**L6245 `fj1_add_kit_sheet_new_kit_part`.** Replace the row with (file
`fj1_kits.rs`):

```
| §5d | L21094 | "under the heading \"if this kit is new to this set\"" | (review r1 C-1; review r2 I-2) A's kit sheets, the part exactly as the text gives it: Dan's (G) "a copy of card <dN> (set <idN>)" and "mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter F, round 0)"; Alice's (B) seats @1 and @2; Bob's (C) @0 and @2; Carol's (F) @0 and @1, each with the copy. The mint lines, after the "kit mk1 plate for seat @3" line: "if new to this set, mk1 plate for seat @0 (letter B, round 0): `mk encode --xpub <B's xpub at m/270028'/1'/0'> --origin-fingerprint <fpB> --origin-path "m/270028'/1'/0'" --policy-id-stub <N0> --policy-id-stub <N1> --policy-id-stub <A0>` (kits bob, carol, dan: one plate each)"; "if new to this set, mk1 plate for seat @1 (letter C, round 0): copy seat @1's mk1 plate of card <dN> from a kit that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <fpC> --origin-path "m/270028'/1'/1'" --policy-id-stub <N0> --policy-id-stub <N1>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed C's signer exports at m/270028'/1'/1', or the `xpub:` line `mk decode` prints for that plate (kits alice, dan: one plate each)"; seat @2's in the same form (letter F, <fpF>, m/270028'/1'/2', stub <N0> alone, seed F's signer, kits alice, bob, dan). (run what you print) seat @1's command with XPUB the `xpub:` line `mk decode` prints for Alice's N-kit @1 plate, run under mk, prints that plate's strings; seat @2's with Alice's N-kit @2 plate's, the same; Dan's kit so made (G's ms1 plate, the @0 plate, the @1 and @2 plates, N's copy, A) runs AT5 (`fj1_add_at5_runs`) and `mr verify <A's strings> --network testnet --card <N's strings> --seeds "<G words>" --keys <its three plates>`: each exit 0 | O | FJ1 | fj1_add_kit_sheet_new_kit_part | |
```

**New row after L6245** (file `fj1_succ.rs`):

```
| §5d | L21094 | "retired cards included: their plates stay in every kit" | (review r2 I-2 (b)) SE, S's command with `--role erin=heir:C` in place of `--role bob=heir:C` (its strings equal S's): Erin's main list is "mk1 plates: seat @2" (H's, round 1); her part is "a copy of card <dN> (set <idN>)" and "mk1 plates: seat @0 (letter B, round 0), seat @2 (letter F, round 0)", no line for seat @1 and no second seat @2 line; seat @0's mint line filled (B's xpub, <fpB>, m/270028'/1'/0', stubs <N0> then <N1>, S's shapes adding none), seat @2's with `--xpub XPUB`, <fpF>, m/270028'/1'/2', stub <N0> alone and "seed F's signer exports at m/270028'/1'/2'", kits erin alone on both. (run what you print) seat @0's command prints the strings of Alice's N-kit @0 plate; seat @2's with XPUB from `mk decode` of Alice's N-kit @2 plate prints that plate's strings; Erin's kit so made (C's words, the @0 plate, the @2 round-0 plate, H's @2 round-1 plate from her main list, N, SE): `mr export <N's strings> --network testnet --card <SE's strings> --seeds "<C words>" --keys <the three plates>` + tip: exit 0, stdout holds "retired card: <dN> (set <idN>), replaced by <dS>" and every descriptor it prints for card N equals one `mr export <N's strings> --network testnet --seeds "<B words>" "<C words>" "<F words>"` + tip prints | O | FJ1 | fj1_succ_kit_sheet_new_kit_retired_seat | |
```

**New row after it** (file `fj1_hot.rs`):

```
| §5d | L21094 | "or lists `hot` and the key is the new card's hot child" | (review r2 I-2; r2 consensus point 5) HN1's run with `--role hal=helper` and `--role erin=cosigner:D,hot` added (its strings equal HN1's): Erin's main list reads "ms1 plates: seed D, hot child 24/1 of seed B" and "mk1 plates: none", with §5c's label line for the child's plate (the text's "a successor's new hot child gets its own ms1 plate in a kit that lists `hot`"); Hal's and Bob's main lists "mk1 plates: seat @2" (HN1's, at m/270028'/1'/34'); Erin's part: "a copy of card <dHN> (set <idHN>)" and "mk1 plates: seat @0 (letter B, round 0), seat @2 (letter <X0>, round 0)" (she holds @1 by D and HN1's hot seat by `hot`, not HN's child 24/0), Hal's "seat @0 (letter B, round 0), seat @1 (letter D, round 0), seat @2 (letter <X0>, round 0)", Bob's "seat @0 (letter B, round 0), seat @2 (letter <X0>, round 0)", Alice's (creator:B,D) the copy and "mk1 plates: none" (B's plate restores both children). The mint lines: seat @0's filled (B's xpub, <fpB>, stubs <HN0> then <HNs1>, HN1's shapes adding none; kits bob, erin, hal), seat @1's filled (D's; kits hal), seat @2's "if new to this set, mk1 plate for seat @2 (letter <X0>, round 0): copy seat @2's mk1 plate of card <dHN> from a kit that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <fpX0> --origin-path "m/270028'/1'/2'" --policy-id-stub <HNs1>`, XPUB the xpub of the `[fingerprint/path]xpub` record hot child B/24/0's signer (the hot device, or that child loaded on a signer from seed B's ms1 plate) exports at m/270028'/1'/2', or the `xpub:` line `mk decode` prints for that plate (kits bob, erin, hal: one plate each)", XPUB unfilled although seed B was given (the text's "derives no other key"). (run what you print) seat @0's command prints the strings of Bob's HN-kit @0 plate; seat @2's with XPUB from `mk decode` of Bob's HN-kit @2 plate prints that plate's strings | O | FJ1 | fj1_hot_kit_sheet_new_kit_old_child | |
```

Unchanged rows: L6239 `fj1_add_at5_text`, L6244
`fj1_add_kit_sheets_new_seats_only`, L6273 `fj1_succ_order_and_at14`,
L6274 `fj1_succ_kit_sheets_changed_seats_only`, L6280
`fj1_succ_at4_at5`, L6303 `fj1_kit_cosigner_at5` (they pin counts and
placement; none names a record or AT5p). No allowlist entry: every
changed row is an `fj1_` row with its quote fixed here, and each quote
above is a substring of the new text in S1 to S4 (the fold runs `python3
scripts/trace-quote-check.py` as the gate).

Gate for the fold's phase-close filter:
`cargo nextest run --locked -E 'test(/(^|::)fj1_(add_at4_runs|add_at5_runs|add_at5_hot_shape_runs|add_kit_sheet_new_kit_part|succ_kit_sheet_new_kit_retired_seat|hot_kit_sheet_new_kit_old_child)$/)'`:
6 tests (when the J1 build exists; today the `fj1_` files are not in
`tests/`).

---

## Evidence (each run exact, today's binary)

| run | exit | first stdout line, or the `mr:` line |
|---|---|---|
| N's fixture command without `--hot-cold-seed` | 1 | mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept |
| HN's command with `--hot-cold-seed` (test not reached) | 0 | warning: `--hot-cold-seed`: no seed sits both at a seat that alone spends within the short-delay threshold and in a multi-key quorum; the flag changes nothing |
| N, `--for-spend --as policy --keys <B> <C> "<F's record>"` | 1 | mr: record 3: `member --for-spend` takes mk1 plates as keys; … `mk encode --xpub tpubDD9… --origin-fingerprint c022b94b --origin-path "m/270028'/1'/2'" --policy-id-stub 9229657a` |
| that `mk encode`, then the rerun with its plate | 0 | the minted strings equal N's kit @2 plate; policy (for registration on a signer holding one of seats @0, @1, @2): |
| B's record (seat @0, in both shapes), with or without `--shape 1` | 1 | its `mk encode` carries `--policy-id-stub 9229657a --policy-id-stub 205fd1f3` (the seat's stubs, not the shape's) |
| NP, Alice's B words without the passphrase | 1 | mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 8d8cd58a, not the card's bfb4cb20: a wrong seed or a wrong passphrase? (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out and give seat @0's mk1 plate with `--keys` (kits that do not hold seat @0's seed hold its mk1 plate; …)) |
| NP, B's passphrase-signer record among `--keys` | 1 | mr: record 1: `member --for-spend` takes mk1 plates as keys; … (its `mk encode` mints NP's kit @0 plate, byte for byte) |
| NP, the rerun with that plate; with Alice's `--seat-check` value too | 0; 0 | policy (for registration on a signer holding one of seats @0, @1, @2): |
| NP, the same with the seat-check value altered in one digit | 1 | mr: seat @0: plate 1 has sc:00e4-5973-…, not `--seat-check` value 1: its key half differs, so this seat's key is not the one the value was made from, or the value is another seat's or another card's … |
| N, NP's @0 plate (another set's, same path) with F's words and C's plate, no seat check | 0 | policy printed; warning: seat 0 is fingerprint-disputed: the policy is offered for display only |
| HN, Alice: B and D words, no `--keys` | 0 | policy (for registration on a signer holding one of seats @0, @1, @2): (stderr: seat @2: confirmed by the Fingerprints TLV) |
| HN, Bob: D words, B's and the hot seat's plates | 0 | …; your seed: @1): |
| HN, Bob without the hot seat's plate | 1 | mr: seat @2, letter J: no seed and no plate given: the hot seat is child 24/0 of seed B: give the hot child's own words, or its parent seed, if it has no passphrase (`mr` takes none here), with `--seeds`, or the hot seat's mk1 plate with `--keys`, which a kit that lists neither seed B nor `hot` holds … |
| HN, Eve: the child's words; the child's ms1 plate; each with B's and D's plates | 0; 0 | …; your seed: @2): (both) |
| HN, Erin (D,hot): D words and the child's ms1 plate, B's plate | 0 | …; your seeds: @1, @2): |
| HN, Hal: three plates, no `--seeds` | 0 | policy (for registration on a signer holding one of seats @0, @1, @2): |
| HN, `--seeds` with no value | 2 | error: a value is required for '--seeds <seeds>...' but none was supplied |
| HN `address --shape 1`, Eve: child's ms1 plate, B's and D's plates, her two seat-check values | 0 | the address equals Alice's `address` with B's and D's words |
| N, F's words and G's words (G fills no seat), B's and C's plates | 0 | …; your seed: @2): (stderr: warning: seed 2 (letter G, fp …) fills no seat of this card: not checked here) |
| HN's `create` with `--role erin=cosigner:D,hot` | 0 | kit erin: "ms1 plates: seed D, hot child 24/0 of seed B", "mk1 plates: seat @0", "kit erin: child 24/0's own ms1 plate for hot seat @2" |
| `mk decode <B's plate>` | 0 | "xpub:                tpubDCSyV8…", "policy_id_stubs:     9229657a, 205fd1f3" |
| `mk encode` for B with the two stubs swapped | 0 | a different string (mk1qpph0az… vs mk1qpnujkz…); `mk encode --help`: "Stub order is on the wire" |

Secret-handling observation, non-gating (ruling 2026-08-27): every
`--seeds` run echoes the words on stderr ("seed 1 read as English: …"),
as AT4 and AT53 already do at the same kit.
