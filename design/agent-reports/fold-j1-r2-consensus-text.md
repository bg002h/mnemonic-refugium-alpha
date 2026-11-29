# Fold J slice J1, review r2 I-1, I-2 and M-5: the consensus text (Opus architect)

Branch `spec/fold-j1`, head `964edb15`, read-only. This file is the only
thing written in the repo. Spec, TRACE and FOLLOWUPS line numbers are at
`964edb15`; they are equal to r2's `13a04636` for the spec. Inputs:
`fold-j1-r2-architect-{opus,fable}.md`,
`fold-j1-r2-consensus-{opus-on-fable,fable-on-opus}.md`,
`fold-j1-spec-r2.md` (I-1, I-2, M-5), SPEC §5d and `DESIGN_fold_J.md`
(its AT5 row, L1775, is extended, not contradicted).

**How the runs were made.** Every run used `target/debug/mr` at this
head. Scripts live in `target/arch/` (gitignored); `*.sh` there holds
each run, and `c_<name>.{out,err}` holds its output. HN-type cards and
seeds come from the critiques' `target/debug/scratch-fx` (the
`root_fixtures::own_seed` derivation). Keyed cards come from a scratch
binary, `target/arch-fx`, built into `target/debug/arch-fx`. It
`#[path]`-includes `crates/mr-cli/tests/m11_common/mod.rs` and prints
`Fx::new(t).keyed(..)`'s strings, plates, seeds and seat checks. The
chain flags (`--card`, `--addendum-to`, `--supersedes`) are not built.
So every chain row below is RED, and each decisive case is a one-card
run of the same verb and the same seating code. The rows that are
runnable today say so.

## The four crossed points

| point | decision | decisive case (measured) |
|---|---|---|
| A. passphrase form | **One clause inside AT5 (Fable's form)**, with Opus's content (each seat of the shape with that letter, the hot-parent route) and a fact neither critique stated: "one record per run". No AT5p; the kit-notes line is unchanged. | The in-line clause has **no printing condition of its own**. Its hot-parent sentence uses AT4's existing condition, "shape <k> uses the hot seat". AT5p would add a printed item with two placements: stdout "after the last AT5 line", and each co-signer's notes "then AT5p once". It would also leave a case open: notes with no AT5 line (Carol on A). Measured: with two records in `--keys`, the refusal names only `record 1` and prints one `mk encode` (`c_A1_records.err`). The hot-seat record route works: `--keys <B's @0 plate> "<the hot device's record at m/270028'/1'/2'>"` exits 1 with `record 2: …` and one `mk encode`. That command's plate equals HN's "kit mk1 plate for seat @2" plate byte for byte, and the rerun with it exits 0 (`c_A2_hotrec_only`, `c_A3_rerun`). |
| B. hot child gloss and M-5 | **The clause goes in both AT4 and AT5, with one wording ("…among them where this kit holds it"). Each copy prints only when shape <k> uses the hot seat. M-5 is closed by the I-1 fold.** | HN with `--role erin=cosigner:D,hot --role eve=cosigner:hot` (card strings unchanged), `address --shape 1` and seat checks. **Narrow reading** (the child's ms1 plate is not one of "this kit's seeds"): Erin `--seeds D --keys <B@0> "<HOT_RECORD>"` exits **1**, "mr: seat @2, letter J: no seed and no plate given (record 2 at its path confirms a seat a seed fills, and never supplies its key here): …". Eve, who then holds no seed, gets `--seeds` with no value, which exits **2** (clap). **Broad reading:** Erin `--seeds D "<child ms1>"` and Eve `--seeds "<child ms1>" --keys <B@0> <D@1>` each exit **0**, with Alice's address `tb1q9eyrt…skhmc` (`b.sh`). So AT4 works only under the broad reading. Once AT5's gloss names the child's plate and AT4's does not, a reader of the same placeholder takes the narrow one. The AT4 edit therefore belongs to I-1's fold, not to a separately fixed Minor. |
| C. Pubkeys-keyed plates | **Keep them (list keyed chain keys like any other). Never fill such a line from the Pubkeys entry: it prints the copy-or-mint form unless the key was given with `--keys`.** Both critiques' texts are corrected here. | Card `wsh(multi(2,@0,@1,@2))` keyed at @0, with no seed and no plate for @0. `verify` 0; `address` 0, the same address as with @0's plate; `export` 0; `member --for-spend --as policy` 0. **But** its "policy key @0:" reads `[5bd0c5f2/270028'/1'/0']tpubD6NzVbkrYhZ4X…`: the TLV's key and chain code at **depth 0**. With @0's plate the line reads `…tpubDCeWiDZt…`, the real depth-3 xpub (`c4.sh`). `mk encode --xpub <that depth-0 xpub> --origin-fingerprint 5bd0c5f2 --origin-path "m/270028'/1'/0'" …` exits **1**: "error: xpub origin-path mismatch: xpub depth 0 / child 0 vs origin_path depth 3 / last Some(Hardened { index: 0 })". So a kit without the plate registers a key record that `mk` itself refuses, and an old kit (§5c gives it the plate: `kits.rs:3173-3180`, `mk1_seats` exempts no keyed seat) registers the real one. Skipping would make new kits differ in AT5's output. Filling the line from the entry (the Opus critique's "a Pubkeys entry of a card given") prints a command `mk` refuses. Fully keyed card with C's seed alone: `verify`, `member --for-spend` and `address` each exit 0, the same address (`c3.sh`). |
| D. stub order and the hot row | **Card order of the run, new card last, shapes ascending, each stub once where it first comes.** Eve's (`cosigner:hot`) part on HN1 lists @0, @1 and HN's @2 (round 0). | Rule: on HN1 her main list holds only the new child's ms1 plate. She lists neither B nor D, and `hot` does not hold the older child 24/0. Measured on HN: `kit eve (co-signer): ms1 plates: hot child 24/0 of seed B / mk1 plates: seats @0, @1` (`HN2.out` L237-239). By the same rule, **both critiques' A rows were wrong about seat @1's kit list**. Carol (`cosigner:F`) needs @1, so the list is "kits alice, carol, dan", not "kits alice, dan". Fable's SE row's "kits erin alone on both" is also wrong: Carol (`cosigner:H`) needs @0 and N's @2. Stubs: md-codec's template id excludes origin paths and canonicalizes placeholder order (`vendor/md-codec/src/identity.rs:52-90`). So S's, SA's, R's and HN1's shapes print N's, A's and HN's stubs again, and "each stub once" collapses them. This holds on keyless cards only: a keyed card's stub is its WalletPolicyId (`plates.rs:1031-1050`). |

## Facts settled by the runs (not to be re-derived)

- `member --for-spend` refuses a record as a key, one record per run (`record 1` only), and prints its `mk encode`. That `mk encode`'s plate equals the kit plate, for an ordinary seat (critiques) and for the hot seat (above).
- A `--seat-check` value turns a wrong seed into a refusal on a card without fingerprints. On NP with B′: without the values, exit 0 and "seat @0: unconfirmed". With Alice's @1 and @2 values, exit 1, "…no value given here names seat @0 (seed 1): a wrong seed or passphrase there…" (`target/oof/p1_*`, re-read).
- `create` prints the plate lines in this order (`create/kitrun.rs:394-440`, `kitrun.rs:25`): "<n> kit mk1 plates + <m> extra plates", NEVER_STORE, per-seed `mr verify` lines, "kit mk1 plate for seat @<i>: … (kit <name>)" or "(kits <a>, <b>: one plate each)" in `--role` order, "extra plate for seat @<i>: …", then "if this set replaces another, keep the old set's extra plates…". Every run prints that last line.
- Adding `--role erin=cosigner:D,hot --role eve=cosigner:hot` to HN leaves its card strings unchanged (`cmp`, `hn2.sh`). It warns "seed D is in two kits", exit 0.
- Fixture N without `--hot-cold-seed` exits 1 (both critiques). AP needs no `--accept-typed-letter`, because `--word1 @3=G1` confirms @3 (SPEC L5455).

---

## 1. Spec edits

Old texts are quoted as one string; line breaks are ignored, and the fold
re-wraps.

### (S1) AT4's gloss and print condition (closes r2 M-5). §5d, L20706-20718.

Old: "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each), KIT_PLATES this kit's"
New: "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it), KIT_PLATES this kit's"

Old: "(review r2 M-A: "each with its flag"; review r1 I-1: a kit holds no mk1 plate for the seats its seeds fill, nor, when it lists the hot parent, for the hot seat, §5c). `"HOT_RECORD"` and its clause ("HOT_RECORD the … record the hot device exports at <hot path>, ") are printed only when shape <k> uses the hot seat;"
New: "(review r2 M-A: "each with its flag"; review r1 I-1: a kit holds no mk1 plate for the seats its seeds fill, nor, when it lists the hot parent, for the hot seat, §5c; review r2 I-1 and M-5: a kit that lists `hot` fills the hot seat with the hot child's own ms1 plate, §5c, which HOT_RECORD only confirms, §2). `"HOT_RECORD"`, its clause ("HOT_RECORD the … record the hot device exports at <hot path>, ") and the clause ", the hot child's own ms1 plate among them where this kit holds it" are printed only when shape <k> uses the hot seat;"

### (S2) AT5. §5d, L20727-20755.

Old: the whole bullet, from "- **AT5**, the registration command." to "fill, with the same test run on that kit's role alone." inclusive.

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
>   leaving `--seeds "KIT_SEEDS"` out when no seed is given and `--keys`
>   out when no mk1 plate is given; a seed with a passphrase cannot be
>   given here (`mr member` takes no passphrase yet): leave it out of
>   KIT_SEEDS and, for each seat of shape <k> with its letter, give that
>   seat's mk1 plate in `--keys`, a copy from a kit of this set that holds
>   one or, where none does, the plate `mk encode` mints from the
>   `[fingerprint/path]xpub` record its signer exports at that seat's
>   path: give that record in `--keys` in the plate's place, and `mr
>   member` refuses it, exit 1, and prints that `mk encode` command (one
>   record per run); run it, and give the plate it prints in the record's
>   place; where that seed is the hot child's parent, give for the hot
>   seat the hot child's own ms1 plate in KIT_SEEDS (a kit that lists
>   `hot` holds it) or the hot seat's mk1 plate in `--keys`, copied or
>   minted the same way from the record the hot device exports at the hot
>   seat's path; for another member, ask the creator for its `--epoch` and
>   `--slot`. Registering to sign needs no `--kits-updated`" (review r8
>   M-3: <chain cards> as AT4's; review r1 I-1 and review r2 I-1: `member
>   --for-spend` takes no device record as a key, §7 `member`, §2, so a
>   kit's seeds fill the seats they hold, the hot seat through the card's
>   hot entry from seed <P> or by the hot child's own ms1 plate, §5c, and
>   its mk1 plates every other seat, as in AT4; KIT_SEAT_CHECKS, since the
>   kit notes give each value to every `mr member` and, on a card without
>   fingerprints, a seed given without its passphrase is only unconfirmed
>   in `--for-spend`, which a seat check refuses; the passphrase route is
>   §7's refusal of a record, which prints the ready `mk encode`, until
>   FOLLOWUPS `mr-m11-passphrase-prompt`, and on a card without
>   fingerprints a plate so minted carries no master fingerprint, so the
>   run is refused until that prompt). The clauses ", the hot child's own
>   ms1 plate among them where this kit holds it" and "; where that seed
>   is the hot child's parent, … at the hot seat's path" are printed only
>   when shape <k> uses the hot seat. <chain cards> is AT4's. Each
>   co-signer's kit notes repeat the lines for the seats their seeds fill.

These go with it: SEAT_RECORD, its gloss and `<path>`; KIT_RECORDS, with
its clause, print condition and hot-seat part; AT5's `<hot path>`; and
"with the same test run on that kit's role alone". AT4's `<hot path>`
stays. L21009-21010 (the kit-notes line) is **unchanged**. L22002
(`verify`'s `"SEAT_RECORD_1"`) is unrelated and unchanged.

### (S3) The order of a successor, step 1. §5d, L20956-20957.

Old: "1. Engrave this successor. Mint plates only for its changed seats, as the kit sheets above list."
New: "1. Engrave this successor. Mint plates only for its changed seats, and the plates a kit new to this set needs, as the kit sheets above list."

### (S4) Kit sheets of a later card, the new-kit part. §5d, L21094-21101.

Old: from "each sheet also lists, under the heading "if this kit is new to this set"," to "(§5c "Making a lettered seed")." inclusive. The next sentence, "A sheet's set id, card digest and `--seat-check` lines are the new card's.", stays.

New:
> each sheet also lists, under the heading "if this kit is new to this
> set", a copy of every chain card given to the run and an mk1 plate for
> every **chain key** the kit needs. A chain key is seat @<i>'s key at
> its origin path <path> on the new card or on a chain card given to the
> run, retired cards included (their shapes keep late deposits, *Heirs*,
> and step 4 of the order of a successor keeps their plates in every
> kit), with the letter <L> and round <r> that card gives the seat; cards
> that give seat @<i> the same path share one chain key. A kit needs a
> chain key when a shape of a card that has it uses the seat, the sheet's
> main list does not give its plate, and the kit's role does not hold
> it. A role holds a chain key whose letter it lists; the hot seat's key
> of every card whose hot entry's parent is a seed it lists; and, when it
> lists `hot`, the hot seat's key of every card whose hot entry names the
> new card's hot child (the same parent, length and index), whose own
> ms1 plate that kit holds; an older hot child is not held by `hot`. A
> key a card's Pubkeys TLV carries is listed as any other (its plate
> gives `member --as policy` the key's whole xpub, where the TLV carries
> only its key and chain code, §5c (a0)). The sheet prints two lines
> right after its "mk1 plates:" line, indented as it is: "if this kit is
> new to this set: a copy of card <d> (set <set id>)", or "if this kit is
> new to this set: copies of cards <d> (set <set id>), <d> (set <set
> id>)…" for several, in the order the cards were given to the run (the
> `--addendum-to` or `--supersedes` card, then each `--card`); and "if
> this kit is new to this set: mk1 plates: seat @<i> (letter <L>, round
> <r>), …", ascending by seat, then by round, or "if this kit is new to
> this set: mk1 plates: none". Its plates go where today's sheet puts
> that role's mk1 plates (a sealed heir's in the bag). A sheet whose kit
> holds no card and no mk1 plate by §5c *Heir card modes* (an
> executor-mode heir's) prints neither line. Each such plate carries one
> stub for each shape that uses the seat at that path: the chain cards in
> the order they were given to the run, then the new card, shapes
> ascending within a card, each stub once, where it first comes (shapes
> of one template on a keyless card print one stub, §2). `create` prints
> one line per chain key that some sheet's part lists, ascending by seat,
> then by round, right after its "kit mk1 plate for seat @<i>" lines and
> before its "extra plate for seat @<i>" lines; a run that prints
> neither prints them right before its line "if this set replaces
> another, keep the old set's extra plates…". The line "<n> kit mk1
> plates + <m> extra plates" counts the main lists' plates only. Where
> the run holds that key's xpub at <path> (a `--keys` or `--hot-key`
> value at that path, or, when the run derives the new card's hot child
> from its parent seed in `--seeds`, that child's key at <path>), the
> line reads "if new to this set, mk1 plate for seat @<i> (letter <L>,
> round <r>): `mk encode --xpub <xpub> <origin> --origin-path "<path>"
> <stubs>` (<kits>)". For any other key, the line reads "if new to this
> set, mk1 plate for seat @<i> (letter <L>, round <r>): copy seat @<i>'s
> mk1 plate of card <d> from a kit of this set that holds one, or mint
> it: `mk encode --xpub XPUB <origin> --origin-path "<path>" <stubs>`,
> XPUB the xpub of the `[fingerprint/path]xpub` record <source> exports
> at <path> (<kits>)". The other keys are: a parent seat no shape of an
> addendum uses, a retired card's replaced seat or earlier round, an
> older hot child (even where `--seeds` would derive it), and a seat a
> Pubkeys TLV keys with no `--keys` given for it. <origin> is
> `--origin-fingerprint <fp>`, <fp> the master fingerprint the cards
> carry for that seat at that path, or `--privacy-preserving` where they
> carry none; <stubs> the plate's stubs, each as `--policy-id-stub
> <stub>`; <d> the digest of the first chain card given, in the run's
> order, whose shape uses the key; <source> "seed <L>'s signer", or, for
> a hot seat, "hot child <P>/<len>/<j>'s signer (the hot device, or that
> child loaded on a signer from seed <P>)", from that card's hot entry;
> <kits> "kit <name>" for one kit and "kits <name>, <name>…: one plate
> each" for several, naming the kits whose part lists the plate, in
> `--role` order, as today's lines name them. A copy carries its own
> card's stubs and a minted plate the stubs above; both pass *The stub
> check across a chain*, and where one card's shapes alone use the key
> the two are the same string. A kit that already holds this set's cards
> and plates sets the part aside (review r1 C-1: §5c *Kits by role*'s one
> rule, since an address needs every xpub of the script; review r2 I-2:
> `create` holds only the keys it is given or derives, so another key's
> plate is copied, or minted from its signer's record as §5c re-mints a
> bag's plates, and a retired card's keys are listed since its shapes
> keep late deposits). A new seat's seed, and a replaced seat's new
> seed, gets an ms1 plate as any lettered seed does (§5c "Making a
> lettered seed"); a successor's new hot child's own ms1 plate goes to
> each kit whose role lists `hot`, labelled as §5c *Kits by role* labels
> it, and that kit takes no mk1 plate for the hot seat (review r2 I-1).

### (S5) Build impact, the J1 status entry

- **(19)**, L9747-9749. Old: "(19) the kit sheets' "if this kit is new to this set" part (r1 C-1; mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_add_at5_runs`;"
  New: "(19) the kit sheets' "if this kit is new to this set" part (r1 C-1; r2 I-2: chain keys over the new card and every chain card given, retired ones and Pubkeys-keyed ones included, role-held ones left out; the two part lines; the stub order; one line per chain key after the "kit mk1 plate" lines, filled where the run holds the xpub at that path, copy-or-mint otherwise; the count line unchanged; no part for an executor-mode heir), a successor's new hot child's ms1 plate in a `hot` kit, and the order of a successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`, `create/kitrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_hot_kit_sheet_new_kit_part`, `fj1_kit_sheet_new_kit_keyed`, `fj1_add_at5_runs`;"
- **(20)**, L9750-9755. Old: "(20) AT4's KIT_SEEDS and HOT_RECORD, AT5's SEAT_RECORD (r1 I-1), and"
  New: "(20) AT4's KIT_SEEDS, with the hot child's ms1 plate clause on a shape that uses the hot seat (r1 I-1; r2 M-5, closed with r2 I-1), and HOT_RECORD (r1 I-1), and"
  In its row list, old "`fj1_add_at4_runs`, `fj1_add_at5_runs`," becomes new "`fj1_add_at4_runs`,".
- **(30)**, L9790-9792. Old: "(30) AT5's KIT_RECORDS and when it prints (r1 I-1 residual; mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_runs`;"
  New: "(30) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` and no record, `--seeds` left out when no seed is given and `--keys` when no plate is, the passphrase clause, and the hot child's ms1 plate clause and the passphrase clause's hot-parent sentence on a shape that uses the hot seat only (r1 I-1 residual; r2 I-1; mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at5_seat_checks_no_fingerprints`;"
- **(31)**, L9793-9795, after "row `fj1_later_card_pubkeys`.", insert: " (19), (20) and (30) are as re-cut by the review r2 consensus on I-1, I-2 and M-5 (`design/agent-reports/fold-j1-r2-consensus-text.md`)."

## 2. FOLLOWUPS

`mr-fold-j1-build`:
- **Surfaced** (L3110): append before the closing ")": "; (19), (20) and (30) re-cut by the review r2 consensus, `design/agent-reports/fold-j1-r2-consensus-text.md`".
- **(19)** (L3132): replace the line with "  - **(19)** (review r1 C-1; re-cut by review r2 I-2) the kit sheets' "if this kit is new to this set" part: chain keys over the new card and every chain card given, retired and Pubkeys-keyed ones included, role-held ones left out; the two part lines; the stub order; one line per chain key after the "kit mk1 plate" lines, filled where the run holds the xpub at that path, copy-or-mint otherwise; no part for an executor-mode heir; a successor's new hot child's ms1 plate in a `hot` kit; the order of a successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`, `create/kitrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_hot_kit_sheet_new_kit_part`, `fj1_kit_sheet_new_kit_keyed`, `fj1_add_at5_runs`: `owed-to-build`."
- **(20)** (L3133): "AT4's KIT_SEEDS and HOT_RECORD and AT5's SEAT_RECORD;" becomes "AT4's KIT_SEEDS (with the hot child's ms1 plate clause, r2 M-5) and HOT_RECORD;". Its rows: old "`fj1_add_at4_runs`, `fj1_add_at5_runs`, " becomes new "`fj1_add_at4_runs`, ".
- **(30)** (L3143): replace the line with "  - **(30)** (review r1 I-1 residual, consensus Q3; re-cut by review r2 I-1) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, each of `--seeds` and `--keys` left out when nothing is given for it, the passphrase clause, and the hot clauses on a shape that uses the hot seat (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at5_seat_checks_no_fingerprints`: `owed-to-build`."

The r2 deferred-minors entry (the fold creates it for r2's Minors and
Nits): M-5's line reads "M-5: closed by the r2 I-1 fold (AT4's KIT_SEEDS
names the hot child's own ms1 plate; `fj1_add_at4_runs`)". It also gains
these three lines, which are not folded here:
- "R2C-1: AT4 has no "leaving `--seeds "KIT_SEEDS"` out when no seed is given", as AT5 now has; at a kit holding no seed, `--seeds` with no value is clap's exit 2 (measured)."
- "R2C-2: a sealed heir's bag label ("and <n> mk1 plates") and "the mk1 plates above" do not say whether the new-kit part's plates are counted."
- "R2C-3 (pre-existing, not J1; the owner decides whether to file it on its own): `member --for-spend --as policy` fills a Pubkeys-keyed seat that has no plate or seed with the TLV's key and chain code, serialized at depth 0 under its 3-step origin (`tpubD6NzVbkrYhZ4…`). `mk encode` refuses that pair, "xpub origin-path mismatch", and a signer that checks depth may refuse it too. Today's kits hold a plate for such a seat. Not checked: whether `upgrade`'s own kit mint lines for keyed seats print that form."

## 3. TRACE

### Fixtures (section "Fold J, slice J1", L6087-6140)

- **Preamble**, L6093-6094. Old: "every `create` below also passes `--no-other-cards-on-these-paths` and the tip):". New: "every `create` below also passes `--no-other-cards-on-these-paths` and the tip, and N's, X's, S's, SA's and R's also `--hot-cold-seed` (shape 1's `pk(@0)` spends alone beside shape 0's quorum; without the flag today's card-wide test refuses N, exit 1, "seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept"). `<N0>`, `<N1>`, `<A0>`, `<HN0>` and `<HNs1>` are the (0, 0) stubs `create` prints for N's, A's and HN's shapes, which `fj1_common` reads. A keyless card's stub is its template id (§2), so S's, SA's, R's and HN1's shapes print N's, A's and HN's stubs again (the fixture asserts it):".
- After the **X** bullet (L6124-6126), add:
  - "**NP**: N's command with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1 --accept-typed-letter @2` added (no Fingerprints TLV). **AP**: A's command with `--addendum-to NP` (@3 is confirmed by `--word1`). **B′** is `root_fixtures::own_seed('B', 5, "")`, a seed of letter B that is not B, standing for B given without its passphrase."
  - "**SE**: S's command with `--role erin=heir:C` in place of `--role bob=heir:C` (roles alice, erin, carol, in that order; the fixture asserts its strings equal S's)."
- After the **HS** bullet (L6136), add: "**HNE**: HN's command with `--role erin=cosigner:D,hot --role eve=cosigner:hot` added (roles alice, bob, erin, eve). **HN1E**: HN1's command (`fj1_hot_at80_flags_run`'s `--seeds` run) with the same two roles added. The fixture asserts that each one's strings equal HN's and HN1's. `<X0 ms1>` and `<X1 ms1>` are the ms1 plates of children 24/0 and 24/1 of B (`ms encode --phrase -` of their words). `<X0rec>` is child 24/0's record at m/270028'/1'/2', and `<X1rec>` is child 24/1's at m/270028'/1'/34'."

### Rows

L-numbers in the second column are at `964edb15` (TRACE's are not
checked). Every quote is a substring of (S1)-(S4), so no allowlist entry
is needed: each changed row is an `fj1_` row with its quote fixed here.
The quotes of L6237, L6239, L6244, L6274 and L6303 stay substrings.
Files: `fj1_add.rs` (AT4 and AT5 rows, A's sheet row), `fj1_succ.rs`,
`fj1_hot.rs`, `fj1_kits.rs`.

**L6237 `fj1_add_at4_runs`**: the quote is unchanged. Append to its rule column, before " | O |":
"; (review r2 M-5) at HN1E, Erin's kit (D's ms1 plate, `<X1 ms1>` from HN1E's main list, the @0 plate and HN's round-0 @2 plate from her part) fills the shape-1 AT4 with `--seeds "<D words>" "<X1 ms1>" --keys <the @0 plate> <HN's @2 plate> "<X1rec>"`, her seat-check values, `--kits-updated <dHN1>`, the tip and `--card "<HN's strings>"`: exit 0, the address Alice's run prints; Eve's kit (`<X1 ms1>`, the @0, @1 and HN's @2 plates) the same with `--seeds "<X1 ms1>" --keys <the three plates> "<X1rec>"`: exit 0, the same address; HN1E's shape-1 AT4 holds ", the hot child's own ms1 plate among them where this kit holds it" and its shape-0 AT4 does not. One-card guard, runnable today: at HNE, `mr address <HNE> --network testnet --shape 1 --epoch 0 --slot 0 --index 0` + tip with `--seeds "<D words>" "<X0 ms1>" --keys <B's @0 plate> "<X0rec>"` and Erin's @0 value: exit 0, the address of the same run with `--seeds "<B words>" "<D words>"`; with `"<X0 ms1>"` left out: exit 1, stderr holds "seat @2, letter <X0>: no seed and no plate given"; Eve's `--seeds "<X0 ms1>" --keys <B's @0 plate> <D's @1 plate> "<X0rec>"` with her @0 and @1 values: exit 0, the same address"

**L6239 `fj1_add_at5_text`**: append to its rule column: "; each AT5 line of A's run holds `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` and "a seed with a passphrase cannot be given here", and none holds "RECORD", "hot child" or "where that seed is the hot child's parent""

**L6240 `fj1_add_at5_runs`**: replace with:
```
| §5d | L20727 | "--for-spend --as policy --height H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>" | (run what you print; review r1 I-1, C-1; review r2 I-1) Dan's AT5 line (seat @3, letter G) as his new kit fills it: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<G words>" --keys <the @0 plate A's filled "if new to this set" line for seat @0 prints> <the @1 and @2 plates its copy-or-mint lines' commands print with XPUB C1r0's and F2r0's xpub> <his kit notes' `--seat-check` values, each with its flag> --card <N's strings>`, H and T the tip: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @3; your seed: @3):", no `--kits-updated` asked; Alice's line (seat @0, letter B) at her kit: `… --seeds "<B words>" --keys <C's @1 and F's @2 plates of N> <G's @3 plate of A> <her seat-check values> --card <N's strings>`: exit 0, "policy (for registration on a signer holding one of seats @0, @3; your seed: @0):"; Dan's run with `--keys "<G3r0>" <his three plates>` in place of `--seeds "<G words>" --keys <his three plates>`: exit 1, stderr begins "mr: record 1: `member --for-spend` takes mk1 plates as keys" | O | FJ1 | fj1_add_at5_runs | |
```

**L6241 `fj1_add_at5_hot_shape_runs`**: replace with:
```
| §5d | L20727 | "the hot child's own ms1 plate among them where this kit holds it" | (run what you print; review r1 I-1 residual, consensus Q3; review r2 I-1) HN1E: its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are exactly two, seat @0 (letter B) and seat @1 (letter D), each holding ", the hot child's own ms1 plate among them where this kit holds it" and "where that seed is the hot child's parent"; its lines for `--shape 0` hold neither; no AT5 line holds "RECORD"; Erin's notes hold seat @1's lines only, Eve's none. Alice's kit (creator:B,D, no mk1 plate), seat @0's shape-1 line, `--keys` left out: `mr member <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B words>" "<D words>" <her seat-check values> --card "<HN's strings>"`: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @1, @2):" (B fills @2 through HN1's hot entry); the same with `--seeds "<D words>" --keys <B's @0 plate of HN>`: exit 1, stderr holds "seat @2, letter <X1>: no seed and no plate given". Bob's kit (heir:D: HN1's @2 plate from his main list, the @0 plate and HN's round-0 @2 plate from his part): `… --seeds "<D words>" --keys <the three plates> <his seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):". Erin's kit (D's ms1 plate, `<X1 ms1>`, the @0 plate and HN's round-0 @2 plate): `… --seeds "<D words>" "<X1 ms1>" --keys <the two plates> <her seat-check values> --card "<HN's strings>"`: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seeds: @1, @2):" | O | FJ1 | fj1_add_at5_hot_shape_runs | |
```

**New rows after L6241** (in `fj1_add.rs`):
```
| §5d | L20727 | "a seed with a passphrase cannot be given here" | (run what you print; review r2 I-1) Dan's AT5 line with G left out, as for a seed with a passphrase. Copy route: `mr member <A's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys <G's @3 plate from Alice's A kit> <his @0, @1 and @2 plates> <his seat-check values> --card <N's strings>`: exit 0, stdout's first line exactly "policy (for registration on a signer holding one of seats @0, @3):". Record route: the same with "<G3r0>" in place of G's @3 plate, first among `--keys`: exit 1, stderr begins "mr: record 1: `member --for-spend` takes mk1 plates as keys" and holds exactly one `mk encode --xpub` command; that command, run as printed under mk, prints a plate whose strings equal A's "kit mk1 plate for seat @3" plate; the run with it in "<G3r0>"'s place: exit 0, the same first line. Hot parent, at HN1E, Alice's seat @0 shape-1 line with B left out: `--seeds "<D words>" "<X1 ms1>" --keys <B's @0 plate of HN>` + her values + `--card "<HN's strings>"`: exit 0; `--seeds "<D words>" --keys <B's @0 plate of HN> "<X1rec>"`: exit 1, stderr begins "mr: record 2:" and holds one `mk encode --xpub` command, whose plate equals HN1's "kit mk1 plate for seat @2" plate; the rerun with it: exit 0. One-card guard, runnable today, at HNE: `mr member <HNE> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --as policy` + tip `--seeds "<D words>" --keys "<B0r0>" "<X0rec>"`: exit 1, stderr names "record 1" only and holds exactly one `mk encode --xpub`; `--keys <B's @0 plate> "<X0rec>"`: exit 1, "record 2", its `mk encode` plate equals HNE's "kit mk1 plate for seat @2" plate; the rerun with it: exit 0, "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):" | O | FJ1 | fj1_add_at5_passphrase_route | |
| §5d | L20727 | "KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give" | (run what you print; review r2 I-1) AP's AT5 line for seat @0 at Alice's kit, B′ in B's place: `mr member <AP's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "<B′ words>" --keys <C's @1 and F's @2 plates of NP> <G's @3 plate of AP> <her seat-check values> --card <NP's strings>`: exit 1, stderr holds "a wrong seed or passphrase there"; with B's words: exit 0. One-card guard, runnable today: `mr member <NP's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy` + tip `--seeds "<B′ words>" --keys <NP's @1 and @2 plates>`: exit 0, stderr holds "seat @0: unconfirmed"; the same with Alice's NP values for @1 and @2: exit 1, stderr holds "no value given here names seat @0 (seed 1): a wrong seed or passphrase there"; with B's words and those values: exit 0 | O | FJ1 | fj1_add_at5_seat_checks_no_fingerprints | |
```

**L6245 `fj1_add_kit_sheet_new_kit_part`**: replace with:
```
| §5d | L21094 | "under the heading \"if this kit is new to this set\"" | (review r1 C-1; review r2 I-2) A's kit sheets, right after each "mk1 plates:" line: Dan's (G) "if this kit is new to this set: a copy of card <dN> (set <idN>)" and "if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter F, round 0)"; Alice's (B) the copy and seats @1 and @2; Bob's (C) the copy and seats @0 and @2; Carol's (F) the copy and seats @0 and @1. Right after A's "kit mk1 plate for seat @3" line, exactly three lines: "if new to this set, mk1 plate for seat @0 (letter B, round 0): `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" --policy-id-stub <N0> --policy-id-stub <N1> --policy-id-stub <A0>` (kits bob, carol, dan: one plate each)"; "if new to this set, mk1 plate for seat @1 (letter C, round 0): copy seat @1's mk1 plate of card <dN> from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <C's fp> --origin-path \"m/270028'/1'/1'\" --policy-id-stub <N0> --policy-id-stub <N1>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed C's signer exports at m/270028'/1'/1' (kits alice, carol, dan: one plate each)"; and seat @2's in the same form (letter F, F's fp, m/270028'/1'/2', `--policy-id-stub <N0>` alone, seed F's signer, kits alice, bob, dan). A's "<n> kit mk1 plates + <m> extra plates" line counts @3's plates only. (run what you print) seat @1's (@2's) command with XPUB C1r0's (F2r0's) xpub, run under mk, prints N's "kit mk1 plate for seat @1" (@2) plate, byte for byte; Dan's kit so made (G's ms1 plate, the three plates, cards N and A) runs his AT5 line (`fj1_add_at5_runs`) and `mr verify <A's strings> --network testnet --card <N's strings> --seeds "<G words>" --keys <the three plates>`: each exit 0 | O | FJ1 | fj1_add_kit_sheet_new_kit_part | |
```

**New row after it** (`fj1_succ.rs`):
```
| §5d | L21094 | "retired cards included" | (run what you print; review r2 I-2) SE: Erin's (heir:C) main list "mk1 plates: seat @2" (H, round 1); her part "if this kit is new to this set: a copy of card <dN> (set <idN>)" and "if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @2 (letter F, round 0)"; Alice's (B) part seats @1 and @2 (round 0); Carol's (H) seats @0, @1 and @2 (round 0). Right after SE's "kit mk1 plate for seat @2" line, exactly three lines: seat @0's filled, `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path \"m/270028'/1'/0'\" --policy-id-stub <N0> --policy-id-stub <N1>` (kits erin, carol: one plate each); seat @1's filled with C1r0's xpub, m/270028'/1'/1', the same two stubs (kits alice, carol: one plate each); and "if new to this set, mk1 plate for seat @2 (letter F, round 0): copy seat @2's mk1 plate of card <dN> from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <F's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <N0>`, XPUB the xpub of the `[fingerprint/path]xpub` record seed F's signer exports at m/270028'/1'/2' (kits alice, erin, carol: one plate each)"; no line for seat @2 at m/270028'/1'/34'. (run what you print) seat @0's command prints N's "kit mk1 plate for seat @0" plate, byte for byte; seat @2's with XPUB F2r0's xpub prints N's @2 plate, byte for byte; Erin's kit so made (C's words, the two round-0 plates, the round-1 @2 plate, cards N and SE): `mr export <N's strings> --network testnet --card <SE's strings> --seeds "<C words>" --keys <the three plates>` + tip: exit 0, stdout holds "retired card: <dN> (set <idN>), replaced by <dS>", and every descriptor it prints for card N equals one `mr export <N's strings> --network testnet --seeds "<B words>" "<C words>" "<F words>"` + tip prints. One-card guard, runnable today: `mr export <N's strings> --network testnet --seeds "<C words>" --keys <N's @0 plate> <the @2 plate minted from the copy-or-mint command with F2r0's xpub>` + tip: exit 0, its descriptors equal the three-seed run's | O | FJ1 | fj1_succ_kit_sheet_new_kit_retired_seat | |
```

**New row** (`fj1_hot.rs`):
```
| §5d | L21094 | "a successor's new hot child's own ms1 plate goes to each kit whose role lists `hot`" | (review r2 I-1, I-2) HN1E: Erin's (cosigner:D,hot) and Eve's (cosigner:hot) main lists hold "ms1 plates: … hot child 24/1 of seed B" with §5c's label line and "mk1 plates: none", and "kit erin: child 24/1's own ms1 plate for hot seat @2" and "kit eve: child 24/1's own ms1 plate for hot seat @2"; Bob's (heir:D) main list holds HN1's @2 mk1 plate ("kit mk1 plate for seat @2: … (kit bob)"). Parts, each with "if this kit is new to this set: a copy of card <dHN> (set <idHN>)": Alice's (creator:B,D) "mk1 plates: none"; Bob's "seat @0 (letter B, round 0), seat @2 (letter <X0>, round 0)"; Erin's the same as Bob's; Eve's "seat @0 (letter B, round 0), seat @1 (letter D, round 0), seat @2 (letter <X0>, round 0)" (she holds HN1's hot seat by `hot`, not HN's child 24/0, and neither B nor D). The lines right after HN1E's "kit mk1 plate" lines: seat @0's filled (B0r0's xpub, m/270028'/1'/0', `--policy-id-stub <HN0> --policy-id-stub <HNs1>`, kits bob, erin, eve: one plate each); seat @1's filled (D1r0's xpub, m/270028'/1'/1', the same two stubs, kit eve); "if new to this set, mk1 plate for seat @2 (letter <X0>, round 0): copy seat @2's mk1 plate of card <dHN> from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB --origin-fingerprint <X0's fp> --origin-path \"m/270028'/1'/2'\" --policy-id-stub <HNs1>`, XPUB the xpub of the `[fingerprint/path]xpub` record hot child B/24/0's signer (the hot device, or that child loaded on a signer from seed B) exports at m/270028'/1'/2' (kits bob, erin, eve: one plate each)", in the copy-or-mint form although seed B is in the run's `--seeds`. (run what you print) seat @0's and @1's commands print HN's "kit mk1 plate for seat @0" and "@1" plates, byte for byte; seat @2's with XPUB `<X0rec>`'s xpub prints HN's "kit mk1 plate for seat @2" plate, byte for byte | O | FJ1 | fj1_hot_kit_sheet_new_kit_part | |
```

**New row** (`fj1_kits.rs`):
```
| §5d | L21094 | "A key a card's Pubkeys TLV carries is listed as any other" | (run what you print; review r2 I-2) AK (`fj1_later_card_pubkeys`, A's command with `--addendum-to UK`): each sheet's part lists the same seats as A's (`fj1_add_kit_sheet_new_kit_part`) with UK's digest and set id in place of N's; seat @0's line is filled (`@0=B0r0` given) and seats @1 and @2 print the copy-or-mint form, each with UK's shape-0 stub (and AK's on @0), none filled from UK's Pubkeys TLV; AK's command with `--keys @3=G3r0` alone: seat @0's line in the copy-or-mint form too. One-card guard, runnable today, on UK with C's words alone: `mr verify <UK's strings> --network testnet --seeds "<C words>"`: exit 0, stderr holds "seat @0: confirmed by the Pubkeys TLV"; `mr address <UK's strings> --network testnet --epoch 0 --slot 0 --index 0 --seeds "<C words>"` + tip: exit 0, the address of the same run with B's, C's and F's words; `mr member <UK's strings> --network testnet --epoch 0 --slot 0 --for-spend --as policy --seeds "<C words>"` + tip: exit 0, and its "policy key @0:" line's xpub is not B0r0's; `mk encode --xpub <that xpub> --origin-fingerprint <B's fp> --origin-path "m/270028'/1'/0'" --policy-id-stub <UK's shape-0 stub>`: exit 1, stderr begins "error: xpub origin-path mismatch: xpub depth 0"; the member run with the plate `mk encode --xpub <B0r0's xpub> --origin-fingerprint <B's fp> --origin-path "m/270028'/1'/0'" --policy-id-stub <UK's shape-0 stub>` prints added to `--keys`: exit 0, its "policy key @0:" line holds B0r0's xpub | A | FJ1 | fj1_kit_sheet_new_kit_keyed | |
```

**Unchanged rows**: L6244 `fj1_add_kit_sheets_new_seats_only`, L6273
`fj1_succ_order_and_at14`, L6274 `fj1_succ_kit_sheets_changed_seats_only`,
L6280 `fj1_succ_at4_at5` and L6303 `fj1_kit_cosigner_at5`. They pin
counts and placement and name no record, and with no AT5p the
kit-notes line does not change.

**Gate filter for these rows** (once the J1 build exists):
`cargo nextest run --locked -E 'test(/(^|::)fj1_(add_at4_runs|add_at5_text|add_at5_runs|add_at5_hot_shape_runs|add_at5_passphrase_route|add_at5_seat_checks_no_fingerprints|add_kit_sheet_new_kit_part|succ_kit_sheet_new_kit_retired_seat|hot_kit_sheet_new_kit_part|kit_sheet_new_kit_keyed)$/)'`: 10 tests.
Before that, check the quotes with `python3 scripts/trace-quote-check.py`.

## 4. M-5 disposition

**Closed by the r2 I-1 fold.** AT4's KIT_SEEDS gloss gets the same clause
as AT5's, under the same hot-seat print condition (S1), and
`fj1_add_at4_runs` pins it, with a one-card guard runnable today. This is
not a separately fixed Minor. I-1's fold defines what KIT_SEEDS holds
for both AT4 and AT5, and leaving AT4's gloss unchanged would make the
fold itself steer AT4's readers to the narrow reading. That reading
exits 1 (Erin) or 2 (Eve) as measured above. HOT_RECORD stays as AT4's
confirmer.

## 5. Corrections to the inputs, for the record

- Both critiques' A row: seat @1's kits are "alice, carol, dan" (Carol, `cosigner:F`, needs @1), not "alice, dan".
- Fable's critique, SE row: "kits erin alone on both" is wrong. @0's kits are erin and carol, @2's are alice, erin and carol, and seat @1's filled line (alice, carol) is missing.
- Fable's critique, hot row: Eve's part lists @0, @1 and HN's @2 (D).
- Opus's critique (S3), "a Pubkeys entry of a card given" as an xpub the run holds: the entry is depth 0, and `mk encode` refuses it with a 3-step origin (C). Fable's critique: dropping keyed keys leaves a new kit registering that depth-0 key (C).
- Neither critique said that `member --for-spend` names only the first record per run (A).

## Not decided here

None of A to D. Three residuals, R2C-1 to R2C-3, go to the r2
deferred-minors entry (§2). R2C-3 is pre-existing and outside J1.
