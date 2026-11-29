# Fold J slice J1, review r2 consensus: architect Fable on I-1 and I-2

Branch `spec/fold-j1`, head `a0044bd0` (the spec is unchanged since r2's
`13a04636`: every spec line number below is current). Read-only; this file
is the only thing written. Every command below was run against
`target/debug/mr` built at this head (`mr 0.1.0-dev (a0044bd0)`) on a
scratch first card N (the TRACE fixture's `N.shapes`, seeds B, C, F), a hot
card HN (`--seat-map B,D,hot --hot-child B:24`, roles `alice=creator:B,D`,
`bob=heir:D`, `hal=helper`, `eve=cosigner:hot`) and a hot card HS whose
parent E fills no seat; the seeds are `root_fixtures::own_seed`'s, generated
by a throwaway binary under `target/` (gitignored). The chain flags (`--card`,
`--addendum-to`) do not exist yet, so chain runs are pinned by the one-card
run of the same verb, the same code path (`seating.rs`, `member.rs`).

**Incidental, not folded here:** the TRACE fixture's N command (L6094-6097)
is refused by today's `create`, exit 1, "seat @0's seed alone spends now,
and the same seed sits in a multi-key quorum at seat @0: … pass
`--hot-cold-seed`" (shape 1's `pk(@0)` beside shape 0's `multi`). Every
`fj1_` row that makes N needs `--hot-cold-seed` in the fixture (or the
fixture's statement that it is passed). One line in the TRACE fixture.

---

## I-1: how AT5 gives a co-signer's keys to `member --for-spend --as policy`

### Pick: option A, `--seeds "KIT_SEEDS" --keys KIT_PLATES`, no rule change

**Why.** `member --for-spend` is a recovery verb: `plates.rs:77-81`
`records_are_keys()` is false for it, and `keys_for_card` (L2422-2430)
returns `RecordNotAKey` for any record there, in every form (`--as policy`
included; the form is not an input of the seating). Measured: `--keys <B
plate> <C plate> "<F's record>"` with `--for-spend --as policy` exits 1,
"mr: record 3: `member --for-spend` takes mk1 plates as keys; a
`[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and
`verify`, and confirms a seed in `member` and `address`: give the seat's
mk1 plate (…)". So SEAT_RECORD and KIT_RECORDS never run, and the r1
consensus's Q3 text rests on a false premise (its own fold said "records
from the signer, passphrase applied" fill the seat; they are refused). The
owner reopened this on 2026-10-13, so Q3's ruling is superseded on that one
point; its negative case (the hot seat must be filled) is kept as a row.

Option A uses what the verb takes today: seeds (`--seeds`, the kit's ms1
plates; `member`'s own usage line reads "member needs the keys: --keys
MK1_PLATES or --seeds SEEDS") and mk1 plates. By §5c's one rule a kit holds
the ms1 plates of its letters and an mk1 plate for every other seat, the hot
seat excepted when it lists the parent or `hot`; §5c L16846-16847 fills the
hot seat from the parent seed ("for the hot seat, the child the bundle entry
names"), and `seating.rs` L2706 derives it (`bip85_child`). So the pair
`--seeds KIT_SEEDS --keys KIT_PLATES` covers every seat of every shape at
every kit kind, which the table below measures. It is also the form every
other kit command already has (AT4's KIT_SEEDS, AT53's and the closing
checklist's `--seeds "THEIR_OWN_SEED"`), with the same passphrase caveat
those texts carry.

**Option B** (a rule that `--for-spend --as policy` takes a record as a
seat's key) reverses §7 L27959-27963 and §2 L10438-10442 for one form,
needs `records_are_keys` to depend on the output form (a new `SeatVerb` or a
flag through `seat::run`), its own Build impact item, and rows for three
boundaries (`--for-spend` without `--as policy` still refuses, `m11_cross.rs:
181-184`; `--as policy` without `--for-spend` confirms only; the new form).
Its only gain over A is the seed with a BIP-39 passphrase, which `member`
cannot apply (`mr-m11-passphrase-prompt`): a temporary gap that the prompt
closes, bought with a permanent rule change. Not worth it.

**Funds safety.** A adds no key source: seeds and plates are what
`member --for-spend` takes today, and a kit's seeds are its ms1 plates,
already there. B would admit, in a recovery verb, a key tied to the card by
nothing (no stub): a wrong record registers a policy the real wallet does
not match, so the signer later refuses the real wallet's PSBTs (a lockout
until re-registered, not a loss; and a signer checks its own seat's key at
registration). Not a funds-loss vector, but it is exactly the "safe route"
rule §7 states, and A leaves it untouched. One observation, secret-handling
class, non-gating (operator ruling 2026-08-27): `member --for-spend --seeds`
echoes the words on stderr ("seed 1 read as English: …"), as it does today
on every `--seeds` run. Already the case for AT4 and AT53.

### Every kit kind, measured

The command, in every cell: `mr member <card strings> --network testnet
[--shape <k>] --epoch 0 --slot 0 --for-spend --as policy --height H --time T
--seeds "KIT_SEEDS" --keys KIT_PLATES <chain cards>`. "Header" is stdout's
first line, as `member.rs:445-457` prints it: the plain form when every
counted seat is the runner's or none is, the "your seed(s)" form otherwise.

| kit kind | fixture, role | AT5 as filled at that kit (the keys part) | exit | header (exact) |
|---|---|---|---|---|
| creator, one seed listed | N, `alice=creator:B`, shape 0 (@0, @1, @2) | `--seeds "<B words>" --keys <C's @1 plate> <F's @2 plate>` | 0 | `policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @0):` |
| creator, every seed | N, `creator:B,C,F` (no mk1 plate: `--keys` left out) | `--seeds "<B>" "<C>" "<F>"` | 0 | `policy (for registration on a signer holding one of seats @0, @1, @2):` |
| co-signer, one seed | N, `carol=cosigner:F` | `--seeds "<F>" --keys <B's @0 plate> <C's @1 plate>` | 0 | `… one of seats @0, @1, @2; your seed: @2):` |
| co-signer, a shape its seed is not in | N, Carol, shape 1 (@0, @1) | no AT5 line is printed for her (AT5 is per seat the shape uses; her notes repeat the lines for the seats her seeds fill) | — | (run anyway: exit 0, `… one of seats @0, @1):`) |
| two seeds of one shape | HN, `alice=creator:B,D`, shape 1 (@0, @1, @2 hot), no mk1 plate | `--seeds "<B>" "<D>"` (`--keys` left out) | 0 | `policy (for registration on a signer holding one of seats @0, @1, @2):` (every seat seeded: @2 from B's child) |
| two seeds and a plate | HS, `alice=creator:B,D,E` with the hot seat's plate instead of E | `--seeds "<B>" "<D>" --keys <hot seat's plate>` | 0 | `… one of seats @0, @1, @2; your seeds: @0, @1):` |
| lists the hot parent <P> | HN, Alice (above): seed B among KIT_SEEDS fills @2 | as the row above | 0 | plain form |
| lists `hot` without <P> (M-5) | HN, `eve=cosigner:hot` (child 24/0's ms1 plate, plates @0, @1) | `--seeds "<the child's words or ms1 plate>" --keys <B's @0 plate> <D's @1 plate>` | 0 | `… one of seats @0, @1, @2; your seed: @2):` |
| lists neither <P> nor `hot` | HN, `bob=heir:D` (plates @0 and @2) | `--seeds "<D>" --keys <B's @0 plate> <hot seat's @2 plate>` | 0 | `… one of seats @0, @1, @2; your seed: @1):` |
| helper, no seed | HN, `hal=helper` (plates @0, @1, @2) | no AT5 line in its notes (not a co-signer; it registers nothing); run anyway: `--keys <three plates>` | 0 | plain form |
| new to this set | A, `dan=cosigner:G`, shape 0 of A (@0, @3) | `--seeds "<G>" --keys <B's @0 plate from the part> --card <N's strings>` | 0 (by the same path as Carol's row) | `policy (for registration on a signer holding one of seats @0, @3; your seed: @3):` |

Negative cells, each refused by today's code, exit 1, naming the way:

| cell | run | stderr (exact start) |
|---|---|---|
| a record given as a key (the old AT5) | `--keys <B> <C> "<F's record>"` | `mr: record 3: \`member --for-spend\` takes mk1 plates as keys; …` |
| a seat with no seed and no plate | Carol without C's plate | `mr: seat @1, letter C: no seed and no plate given: give seat @1's seed with \`--seeds\` or its mk1 plate with \`--keys\`; kits that do not hold seat @1's seed hold its mk1 plate; …` |
| a seed with a passphrase (simulated: another seed of letter B) | Alice with the wrong B | `mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp <x>, not the card's <y>: a wrong seed or a wrong passphrase? (\`verify\`, \`member\` and \`address\` take no passphrase yet: if seed 1 has one, leave it out and give seat @0's mk1 plate with \`--keys\` (kits that do not hold seat @0's seed hold its mk1 plate; …` |
| the hot seat with no key (a kit listing <P> whose child was made with a passphrase, or <P> left out) | HS, `--seeds "<B>" "<D>"` | `mr: seat @2, letter <X>: no seed and no plate given: the hot seat is child 24/1 of seed E: give the hot child's own words, or its parent seed, if it has no passphrase (\`mr\` takes none here), with \`--seeds\`, or the hot seat's mk1 plate with \`--keys\`, which a kit that lists neither seed E nor \`hot\` holds (…` |
| the parent given, its child not the card's (a passphrase on <P>) | HS with another seed of letter E | `mr: seat @2, letter <X>: seed 3 (letter E) was given, but its child 24/1 has fingerprint <x>, not the card's <y>: another seed of letter E in seed 3's place, a passphrase on seed 3, …: give the hot child's own words with \`--seeds\`; …` |

So A leaves no undecided cell: every kit kind either runs as printed (exit
0, the header above) or, where a seed has a passphrase, is refused by
today's text naming the plate from a kit that holds one (the creator's kit
holds every co-signer's seat plate by the one rule; the creator's extra
plate of it under §5c C1 when the creator lists every seed) or the hot
child's own words. The spec text below says so in one clause, so the kit
holder is told before the run, not only by the refusal.

### Exact spec text

**(1) SPEC L20727-20755, AT5.** Replace the whole bullet with:

> - **AT5**, the registration command. `create` for an addendum or a
>   successor prints, on stdout, per shape of the new card and per seat
>   that shape uses (shapes in order, seats ascending; the hot seat
>   skipped, since its key is the hot device's): "to sign for shape <k>
>   with the signer holding seat @<i> (letter <L>), register its policy:
>   `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot
>   0 --for-spend --as policy --height H --time T --seeds "KIT_SEEDS"
>   --keys KIT_PLATES <chain cards>`, KIT_SEEDS this kit's seeds (words or
>   ms1 plates, one quoted value each; at a kit that lists `hot`, the hot
>   child's own ms1 plate among them), KIT_PLATES this kit's mk1 plates
>   (one quoted value each), leaving `--keys` out at a kit that holds no
>   plate; a seed with a passphrase fills no seat here (`member` takes
>   none yet): leave it out and give its seat's mk1 plate from a kit that
>   holds one, as `member`'s refusal then names it; for another member,
>   ask the creator for its `--epoch` and `--slot`. Registering to sign
>   needs no `--kits-updated`" (review r8 M-3: <chain cards> as AT4's;
>   review r1 I-1 and review r2 I-1: KIT_SEEDS, since a kit holds no mk1
>   plate for the seats its seeds fill and `member --for-spend` takes no
>   device record, §7 `member`, §2; the hot seat is filled by seed <P>
>   among KIT_SEEDS at a kit that lists <P>, §5c "for the hot seat, the
>   child the bundle entry names", by the child's own ms1 plate at a kit
>   that lists `hot`, and by its mk1 plate at any other kit, so no record
>   is printed and no path is filled). <chain cards> is AT4's. Each
>   co-signer's kit notes repeat the lines for the seats their seeds fill.

Deleted with it: SEAT_RECORD, its gloss and `<path>`; KIT_RECORDS, its
clause and its print condition (L20747-20753, the consensus Q3 text); the
hot-seat part "(for the hot seat, … <hot path>)" and `<hot path>`'s filling
rule. AT4 (L20703-20719) is not touched (M-5 is Minor and stays deferred;
note that under this reading of KIT_SEEDS, AT4 at a kit that lists `hot`
fills the hot seat from the child's ms1 plate too, measured above on
`member`, the same seating).

**(2) SPEC L9750-9751, Build impact (20).** Old: "(20) AT4's KIT_SEEDS and
HOT_RECORD, AT5's SEAT_RECORD (r1 I-1), and". New: "(20) AT4's KIT_SEEDS
and HOT_RECORD, AT5's KIT_SEEDS (r1 I-1, r2 I-1), and".

**(3) SPEC L9790-9792, Build impact (30).** Old: "(30) AT5's KIT_RECORDS
and when it prints (r1 I-1 residual; mr-codec `kits.rs`,
`create/chainrun.rs`); rows `fj1_add_at5_hot_shape_runs`,
`fj1_add_at5_runs`;". New: "(30) AT5 on a shape that uses the hot seat:
the hot seat filled from KIT_SEEDS (seed <P>, or the child's own ms1 plate)
or from KIT_PLATES, never from a record, with `--keys` left out at a kit
that holds no plate (r1 I-1 residual, consensus Q3 as corrected by r2 I-1;
mr-codec `kits.rs`, `create/chainrun.rs`); rows
`fj1_add_at5_hot_shape_runs`, `fj1_add_at5_runs`;".

**(4) FOLLOWUPS L3133, `mr-fold-j1-build` (20).** "AT5's SEAT_RECORD" →
"AT5's KIT_SEEDS (r2 I-1)". **L3143, (30).** Old: "(review r1 I-1
residual, consensus Q3) AT5's KIT_RECORDS and when it prints (mr-codec
`kits.rs`, `create/chainrun.rs`); rows …". New: "(review r1 I-1 residual,
consensus Q3, corrected by r2 I-1) AT5 on a shape that uses the hot seat:
the hot seat from KIT_SEEDS or KIT_PLATES, never a record (mr-codec
`kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_hot_shape_runs`,
`fj1_add_at5_runs` (re-pinned to `member.rs`'s headers, below):
`owed-to-build`."

**(5) SPEC L22002** ("`--keys MK1_PLATES "SEAT_RECORD_1" …`", §6) is a
`verify` line, unrelated; unchanged.

### TRACE rows

**L6240 `fj1_add_at5_runs`**, new quote `"--for-spend --as policy --height
H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES <chain cards>"` (an fj1_
row: its quote is fixed, no allowlist entry), rule column:

> (run what you print; review r1 I-1, C-1, review r2 I-1) Dan's AT5 line
> (seat @3, letter G) as his new kit fills it: `mr member <A's strings>
> --network testnet --epoch 0 --slot 0 --for-spend --as policy --height H
> --time T --seeds "<G words>" --keys <B's @0 plate, from his sheet's "if
> this kit is new to this set" part> --card <N's strings>`, H and T the
> tip: exit 0, stdout's first line exactly "policy (for registration on a
> signer holding one of seats @0, @3; your seed: @3):" (`member.rs`: @0
> and @3 counted, @3 the runner's); Alice's line (seat @0, letter B) at her
> kit: `… --seeds "<B words>" --keys <G's @3 plate, from A's sheet> --card
> <N's strings>`: exit 0, "policy (for registration on a signer holding one
> of seats @0, @3; your seed: @0):"; Dan's run with `"<G3r0>"` among
> `--keys` in place of `--seeds "<G words>"` (the r1 fold's command):
> exit 1, stderr begins "mr: record 2: `member --for-spend` takes mk1
> plates as keys" (`plates.rs` `RecordNotAKey`, the guard that this text
> prints no record); no AT5 line of A's run prints `SEAT_RECORD`,
> `KIT_RECORDS` or a filled path (the fixture asserts it).

**L6241 `fj1_add_at5_hot_shape_runs`**, new quote `"the hot seat is filled
by seed <P> among KIT_SEEDS at a kit that lists <P>"`, rule column:

> (run what you print; review r1 I-1 residual, consensus Q3, review r2
> I-1) HN1 (HN's successor of `fj1_hot_at80_flags_run`, its `--seeds` run;
> @0 and @1 kept at round 0, the hot seat @2 at round 1, child 24/1 of B,
> letter <X1>): its AT5 lines for `--shape 1` (J4_SHAPE_1: @0, @1, @2) are
> exactly two, seat @0 (letter B) and seat @1 (letter D), neither naming
> the hot seat, a record or a path. Alice's kit (creator:B,D, no mk1
> plate) fills seat @0's shape-1 line with `--keys` left out: `mr member
> <HN1's strings> --network testnet --shape 1 --epoch 0 --slot 0
> --for-spend --as policy --height H --time T --seeds "<B words>" "<D
> words>" --card "<HN's strings>"`, H and T the tip: exit 0, stdout's
> first line exactly "policy (for registration on a signer holding one of
> seats @0, @1, @2):" (every seat the runner's: @2 from B's child 24/1,
> `seating.rs` `bip85_child`), stderr holds "seat @2: confirmed by the
> Fingerprints TLV", no `--kits-updated` asked. Bob's kit (heir:D: B's @0
> plate of HN and HN1's @2 plate) fills seat @1's line: `… --seeds "<D
> words>" --keys <B's @0 plate> <HN1's @2 plate> --card "<HN's
> strings>"`: exit 0, "policy (for registration on a signer holding one
> of seats @0, @1, @2; your seed: @1):"; the same without HN1's @2 plate:
> exit 1, stderr holds "seat @2, letter <X1>: no seed and no plate given:
> the hot seat is child 24/1 of seed B: give the hot child's own words, or
> its parent seed, if it has no passphrase (`mr` takes none here), with
> `--seeds`, or the hot seat's mk1 plate with `--keys`" (today's text,
> `seating.rs`). Eve's kit (`--role eve=cosigner:hot` added to HN1's run:
> child 24/1's ms1 plate, plates @0 and @1): her notes carry no AT5 line
> (her seed fills the hot seat, which AT5 skips), and seat @0's line run
> with `--seeds "<child 24/1's words>" --keys <B's @0 plate> <D's @1
> plate>`: exit 0, "… one of seats @0, @1, @2; your seed: @2):".

L6239 `fj1_add_at5_text`, L6280 `fj1_succ_at4_at5`, L6303
`fj1_kit_cosigner_at5`: unchanged (they pin counts and placement; none
names a record).

---

## I-2: the kit sheets' "if this kit is new to this set" part

### The rule, in one sentence

The part lists a copy of every card given and an mk1 plate for every
**key of the chain** (a seat at a path, counted once per path, that a shape
of any card given or of the new card uses, retired cards included) that
the kit's role does not hold and its main list does not give; each plate
gets one `mk encode` line, filled from the key the run holds (its `--keys`
value or a given card's Pubkeys entry), else printed with `--xpub XPUB`
and a gloss naming where the xpub is (`mk decode` of that plate in any kit
of this set, the creator's extra plate, or the seat's signer at that
path).

**Why this shape.** (a) A plate is (stubs, fingerprint, path, xpub). On
every key of the chain the run knows the stubs (every card's shapes), the
path and the fingerprint (the Fingerprints TLV of the card that holds the
key); only the xpub may be missing, and only for a key the run was given
no `--keys` for: an addendum's unused parent seat (L20121-20123), a retired
card's replaced seat, a retired hot child. One mechanism, one line form,
one placeholder in the style the section already uses (KEY, WORD1, FP). The
reviewer's "copy of a plate from a kit" is the same plate: an mk1 string is
its (stubs, fp, path, xpub), so a plate minted from the XPUB line with the
stubs below is byte for byte the plate the older kits hold (the row below
asserts it), and `mk decode` prints the xpub as its `xpub:` line
(measured). (b) A retired card's keys are needed: `export` on a chain
scans every card given (L20589-20591), and a new heir's kit can only find
N's shape 0 with F's round-0 key; order step 4 keeps those plates "in
every kit". The reviewer's (b) is right; the rule above covers it without a
second clause, because the key set spans every card given. (c) "A role
holds a key" is §5c's one rule read per path: by letter (a replaced seed's
old letter is nobody's), and for the hot seat by listing the parent (every
child of it) or `hot` (the new card's child only; an old child's plate is
then listed, from XPUB, which a kit listing neither parent nor `hot`
holds, HN's `kit bob: the mk1 plate of hot seat @2`, measured). (d) Stub
order is on the wire (`mk encode --help`), so the text fixes it.

### Exact spec text

**SPEC L21094-21100**, *Kit sheets of a later card*. Old, from "each sheet
also lists, under the heading" to "every xpub of the script)." inclusive.
New:

> each sheet also lists, under the heading "if this kit is new to this
> set", a copy of every card given to the run and an mk1 plate for every
> **key of the chain** that its role does not hold and that its main list
> does not give. A key of the chain is a seat at the path it has on a card
> given to the run or on the new card, counted once per path, such that a
> shape of that card uses the seat (retired cards included: their plates
> stay in every kit, *The order of a successor* step 4). A role holds a
> key when it lists the seat's letter at that path (a replaced seed's old
> letter is held by no role), and holds the hot seat's when it lists the
> child's parent, or lists `hot` and the key is the new card's hot child.
> The sheet's line reads "if this kit is new to this set: mk1 plates:
> <list>; a copy of card <d>" (each plate "@<i> at <path>", the plates in
> ascending seat then path order; "copies of cards <list>" for several
> cards), its plates at today's places for that role (a sealed heir's in
> the bag). Each such plate carries the stubs of every shape of every card
> given and of the new card that uses the seat at that path, each once, in
> the order the cards were given to the run (the `--addendum-to` or
> `--supersedes` card, then each `--card`), the new card's last, each
> card's shapes in order. Its mint line, printed after today's "kit mk1
> plate for seat @<i>" lines, reads "if new to this set, mk1 plate for
> seat @<i> (letter <L>) at <path>: `mk encode --xpub <xpub>
> --origin-fingerprint <fp> --origin-path "<path>" --policy-id-stub <stub>
> …` (kits <list>: one plate each)", <fp> the seat's master fingerprint on
> the card that holds the key (`--privacy-preserving` in its place on a
> card without fingerprints), <xpub> the key the run holds for it (its
> `--keys` value, or a given card's Pubkeys entry); where the run holds
> none (a parent seat no shape of the addendum uses, a retired card's
> replaced seat, a retired hot child), the line prints `--xpub XPUB` and
> ends ", XPUB seat @<i>'s xpub at <path>: `mk decode` of its mk1 plate in
> a kit of this set prints it (the `xpub:` line), as does the creator's
> extra plate of it; or seed <L>'s signer exports it at <path> (a hot
> child: a device restored from its parent's ms1 plate)". A kit that
> already holds this set's plates sets the part aside (review r1 C-1: §5c
> *Kits by role*'s one rule, since an address needs every xpub of the
> script; review r2 I-2: the key rule and the XPUB line).

L20121-20123 (*Keys on a chain run*) and the no-key texts are unchanged:
the run still takes no key for a seat its shapes do not use.

**SPEC L9747-9749, Build impact (19).** Old: "(19) the kit sheets' "if
this kit is new to this set" part (r1 C-1; mr-codec `kits.rs`,
`create/chainrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`,
`fj1_add_at5_runs`;". New: "(19) the kit sheets' "if this kit is new to
this set" part: the key-of-the-chain rule, the held test per path, the
stub order and the mint line with `--xpub XPUB` where the run holds no key
(r1 C-1, r2 I-2; mr-codec `kits.rs`, `create/chainrun.rs`); rows
`fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`,
`fj1_hot_kit_sheet_new_kit_old_child`, `fj1_add_at5_runs`;".

**FOLLOWUPS L3132, (19).** The same: "(review r1 C-1, r2 I-2) the kit
sheets' "if this kit is new to this set" part: the key-of-the-chain rule,
the stub order, the mint line with `--xpub XPUB` where the run holds no key
(mr-codec `kits.rs`, `create/chainrun.rs`); rows
`fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`,
`fj1_hot_kit_sheet_new_kit_old_child`, `fj1_add_at5_runs`:
`owed-to-build`."

### TRACE rows

Stubs below: <N0>, <N1>, <A0>, <S0>, <HN1s1> are the (0, 0) stubs `create`
prints for those shapes ("(0, 0) stub: <s> (shape k's)"); S's shape 1 is
carried, so its stub is <N1> and is printed once.

**L6245 `fj1_add_kit_sheet_new_kit_part`**, quote unchanged ("under the
heading \"if this kit is new to this set\""), rule column:

> (review r1 C-1, review r2 I-2) A's kit sheets: Dan's (G) holds "if this
> kit is new to this set: mk1 plates: @0 at m/270028'/1'/0', @1 at
> m/270028'/1'/1', @2 at m/270028'/1'/2'; a copy of card <dN>"; Alice's
> (B) @1 and @2; Bob's (C) @0 and @2; Carol's (F) @0 and @1, each with the
> copy. The mint lines, after the "kit mk1 plate for seat @3" line: "if
> new to this set, mk1 plate for seat @0 (letter B) at m/270028'/1'/0':
> `mk encode --xpub <B's xpub there> --origin-fingerprint <fpB>
> --origin-path "m/270028'/1'/0'" --policy-id-stub <N0> --policy-id-stub
> <N1> --policy-id-stub <A0>` (kits bob, carol, dan: one plate each)";
> seat @1's with `--xpub XPUB`, <fpC>, stubs <N0> <N1>, kits alice, dan,
> and the XPUB clause ending "or seed C's signer exports it at
> m/270028'/1'/1' (a hot child: …)"; seat @2's with `--xpub XPUB`, <fpF>,
> stub <N0> alone, kits alice, bob, dan. (run what you print) seat @1's
> line with XPUB the `xpub:` line `mk decode` prints for Alice's N-kit @1
> plate mints a plate whose strings equal that plate's (same stubs, in
> N's order); Dan's kit so made (G's ms1 plate, the @0 plate, the @1 and
> @2 plates, N's copy) runs AT5 (`fj1_add_at5_runs`) and `mr verify A
> --network testnet --card N --seeds "<G words>" --keys <its three
> plates>`: each exit 0.

**New row `fj1_succ_kit_sheet_new_kit_retired_seat`** (file
`fj1_succ.rs`), §5d, the quote "retired cards included: their plates stay
in every kit", rule column:

> (review r2 I-2 (b)) SE, S's command with `--role erin=heir:C` in place
> of `--role bob=heir:C`: erin's main list is "mk1 plates: seat @2" (H's,
> stub <S0>); her part is "if this kit is new to this set: mk1 plates: @0
> at m/270028'/1'/0', @2 at m/270028'/1'/2'; a copy of card <dN>", with
> seat @0's mint line filled (B's xpub, <fpB>, stubs <N0> <N1> <S0>, in
> that order) and seat @2's at m/270028'/1'/2' with `--xpub XPUB`, <fpF>
> and stub <N0> alone (N's shape 0, retired); nothing lists @2 at
> m/270028'/1'/34' twice. (run what you print) that XPUB line, XPUB from
> `mk decode` of Alice's N-kit @2 plate, mints that plate's strings; `mr
> export N --network testnet --card SE --seeds "<C words>" --keys <the @0
> plate> <F's @2 plate> <H's @2 plate>` + tip: exit 0, stdout holds
> "retired card: <dN> (set <idN>), replaced by <dSE>" and its main call
> holds a descriptor carrying `[<fpF>/270028h/1h/2h]` (N's shape 0 at F's
> round-0 key, found from the new kit).

**New row `fj1_hot_kit_sheet_new_kit_old_child`** (file `fj1_hot.rs`),
§5d, the quote "or lists `hot` and the key is the new card's hot child",
rule column:

> (review r2 I-2) HN1's run with `--role hal=helper` and `--role
> eve=cosigner:hot` added: hal's main list has @2 at m/270028'/1'/34'
> (child 24/1, filled: the run derived it); hal's part lists "@0 at
> m/270028'/1'/0', @1 at m/270028'/1'/1', @2 at m/270028'/1'/2'; a copy of
> card <dHN>", seat @2's line at m/270028'/1'/2' with `--xpub XPUB`,
> <fpX0> (HN's Fingerprints entry for @2) and stub <HNs1> alone, its XPUB
> clause ending "(a hot child: a device restored from its parent's ms1
> plate)"; eve's part lists the same @2 at m/270028'/1'/2' line (she holds
> child 24/1, not 24/0) and no @0 or @1 line beyond her main list; Alice's
> (creator:B,D) part lists nothing but the copy (B's plate restores both
> children). (run) hal's @2 line, XPUB from `mk decode` of Bob's HN-kit @2
> plate, mints that plate's strings.

L6244 `fj1_add_kit_sheets_new_seats_only` (the main list) is unchanged.

---

## Not decided (none), and two notes for the owner

- Nothing in I-1 or I-2 is left to the implementer. The passphrase cell is
  decided by reference to today's refusal texts, which the rows above pin.
- The TRACE fixture's N needs `--hot-cold-seed` (top of this report).
- M-5 (AT4's HOT_RECORD at a kit that lists `hot` without <P>) is closed by
  the same reading if the owner wants it: KIT_SEEDS at such a kit holds the
  child's ms1 plate, which fills the hot seat in `address` as it does in
  `member` (the same seating, measured on `member`). Minor; left deferred.
