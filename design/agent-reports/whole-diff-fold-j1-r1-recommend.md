r1 recommend (fold J1 build whole-diff): 12 I re-run, 12 CONFIRMED, 0 not reproduced, 1 dedup (11 fixes). 3 NEEDS YOUR RULING. Two new items found while re-running.

# Whole-diff r1: recommendation (Opus)

Scope: the 12 Importants of the five r1 reports, at code head 69082217. This
is round r1, so no finding comes from an earlier fix commit; all 12 are in
the J1 build commits (Sonnet, high). Scratch: `git archive 69082217` to
`/scratch/code/shibboleth/fj1-r1-recommend`, probe file `crates/mr-cli/tests/zz_rec.rs`
(logs `rec*.log`, `mut_all.log`).

## Re-runs

All 11 survivor mutants went into one build together: a m4, a m16, d F14 and F15
(this is b1 I-3's class), c step-10 off, d M16, M17, M18, M19, M20 and M21.
Full suite: **3937/3937 pass** (3931 + 6 probes). The mutants were live: under
them, Dan's AT5 run printed `seat @3: … xpub text …` with no seat check and
`policy key @1 = seat @1`. SP, OK, SR, SW, the step-10 legs and the Y sibling
leg all showed the mutated behaviour. On clean code (rebuilt, `rec6.log`) the
same probes give the expected outputs, which are quoted below.

| item | status | evidence |
|---|---|---|
| a I-1 | CONFIRMED | m4 survives. Clean SP: shape 0 is AT9, mutated it is AT8 |
| a I-2 | CONFIRMED | m16 survives. Clean OK: "new on this card"/"dropped"; mutated it is "carried over" |
| b1 I-1 | CONFIRMED | recipe "save the JSON" and "(4)" exit 1 with AT10; (4) plus `--card N` exits 0 |
| b1 I-2 | CONFIRMED | the A spend line exits 1 with AT10; plus `--card N` it exits 0. The same on an epoch-axis set (AE) |
| b1 I-3 = d I-1 | CONFIRMED, **dedup** | F14+F15 green; both are the same unpinned STOP 6 Q1 values |
| b2 I-1 | CONFIRMED | 45-mr.md:5269/5273 end at `--seeds `. The full templates are below; each equals the spec text (whitespace-normalised) |
| c I-1 | CONFIRMED | step 10 off: both legs exit 0; clean: exit 1 |
| d I-2 | CONFIRMED | M18: SR prints "preset none"; M19: SW own_wallet None |
| d I-3 | CONFIRMED | M16 survives. By grep: `use mr_codec::chain_text::{…}` at fj1_kits.rs:7; 0 hits for "keeps its hot child"; the helper row fills nothing |
| d I-4 | CONFIRMED | M17 and M21 survive |
| d I-5 | CONFIRMED | M20 survives; on clean code the collision leg exits 1 |

## Fixes (11 after dedup)

Conventions: helpers are from `fj1_common`. Product changes are only in
b1 I-1 and b1 I-2. Each new leg's text is appended to its TRACE row's Rule
cell (not its quote), and `scripts/trace-quote-check.py` must stay green.

### F1 (a I-1) FYI: privacy replacement's report
`fj1_succ.rs::fj1_succ_at77_privacy_replacement`, after `has_line(&m.stdout, …at77…)`:
```rust
let ids = shape_ids(&m);
let at9 = format!("shape 0 (id {}): replaces shape 0 of card {}: sweep its funds", ids[0], n.digest);
let at8 = format!("shape 1 (id {}): carried over, same addresses as card {}", ids[1], n.digest);
has_line(&m.stdout, &at9); has_line(&m.stdout, &at8);
lacks(&m.stdout, &format!("shape 0 (id {}): carried over", ids[0]));
let o = Cmd::new("decode").card(&m).net().flag_card(&n).go();
exit(&o, 0); has_line(&out(&o), &at9); has_line(&out(&o), &at8);
lacks(&out(&o), &format!("shape 0 (id {}): carried over", ids[0]));
```
Measured: ids `1160cd94`, `8ab2d409`; dN `f79525197a3787c2`.
TRACE L6320 append: "; stdout holds "shape 0 (id <idSP0>): replaces shape 0 of card <dN>: sweep its funds" and "shape 1 (id <idSP1>): carried over, same addresses as card <dN>", and no "shape 0 (id <idSP0>): carried over"; `mr decode <SP> --network testnet --card N`: exit 0, the same".

### F2 (a I-2) FYI: no-path-convention room successor's report
`fj1_succ.rs::fj1_succ_no_path_convention_then_runs`, after the `rounds`
assert. The display ids differ (measured OK `00343633`, U `1fa01a6b`), so
the line is "new on this card"; there is no AT9 alternative to choose:
```rust
let (iu, io) = (shape_ids(&u)[0].clone(), shape_ids(&ok)[0].clone());
let new = format!("shape 0 (id {io}): new on this card");
let drop = format!("shape 0 (id {iu}) of card {}: dropped by this card: sweep its funds into a shape of this card", u.digest);
for t in [ok.stdout.clone(), out(&Cmd::new("decode").card(&ok).net().flag_card(&u).go())] {
    has_line(&t, &new); has_line(&t, &drop); lacks(&t, "carried over");
}
```
TRACE L6328 is the row this test carries; append the same lines in prose,
for OK's stdout and for `mr decode OK --network testnet --card U`.

### F3 (b1 I-3 + d I-1) FYI: STOP 6 Q1 values on an addendum
`fj1_add.rs::fj1_add_at5_runs`, right after Dan's first `exit(&o, 0)`. All
four lines are on **stderr**. d I-1's fix wording says the policy-key line is
on stdout; that is wrong.
```rust
let e = err(&o);
let v = |seat: u8| sheet_value(&a, seat).split_once('=').expect("a value").1.to_owned();
has_line(&e, &format!("seat @0: xpub text {}; seat check {}", xpub_of(&rec('B', 0, 0)), v(0)));
has_line(&e, &format!("seat @3: xpub text {}; seat check {}", xpub_of(&rec('G', 3, 0)), v(3)));
has_line(&e, "policy key @0 = seat @0; a signer shows it as Key @0");
has_line(&e, "policy key @1 = seat @3 (your seed); a signer shows it as Key @1");
```
Measured: v(0) `sc:ecc3-97b8-eadd-70c6-1f0e-0776-3e0f-f8bc`, v(3) `sc:064d-4e6e-6d42-40b7-a8d5-8670-5b23-e30a`.
These lines kill F14, F15 and b1's seating.rs:1384 mutant, which changes
both values. TRACE L6306 append the four lines.

### F4 (b1 I-1) FYI, product: the `member --for-spend` recipe carries the chain
`crates/mr-cli/src/member.rs:572-575`. Replace the `set_id`/`checks` loop with:
```rust
for (c, card_checks) in all_checks.iter().enumerate() {
    if (0..c).any(|e| cards[e].digest() == cards[c].digest()) { continue; }
    let set_id = cards[c].set_id().to_hex();
    for (i, (_, value)) in card_checks {
        tail.push(format!("--seat-check {set_id}:@{i}={value}"));
    }
}
let chain: Vec<Vec<String>> = a.chain.card.iter()
    .map(|v| crate::common::canonical_card_strings(std::slice::from_ref(v))).collect();
if !chain.is_empty() {
    tail.push(mr_codec::chain_text::chain_cards(&chain));
}
```
A one-card run is byte-identical: `all_checks` is `[checks]` and `chain` is
empty. Test leg in `fj1_add_at5_runs`, on Dan's run:
- take the stderr line containing "save the JSON (this run printed a policy: the JSON is the descriptor form's): `mr member ";
- `w = span_args(line, "mr member ")`;
- assert that its last two words are `[">", "import.json"]`, then `truncate` them;
- `fill(&w, &[("GIVEN_SEED_1", vec![words('G', 3)])])` gives exit 0;
- the same for the line starting "(4) sign on the signers that registered the member's policy: run `mr member ", without the truncate.

Measured: step (4) with `--card <N>` appended exits 0 at head.
TRACE L6306 append "; both recipe commands of Dan's run, GIVEN_SEED_1 his G words: exit 0".

### F5 (b1 I-2) FYI, product: export spend lines carry the set's other cards
**Decision (task item 4), measured.** Spend lines come from `member
--for-spend`, and its e_hi feeds only `beyond_horizon_verdict`. `--for-spend`
turns that refusal into a warning (`handout.rs` `take(…, skip)`). So stdout
does not depend on which cards are given. On the epoch-axis set NE+AE
(`zz_rec_epoch_ehi`), NE's shape-1 spend line at epochs 3 and 20 gives
byte-identical stdout with and without `--card AE`. Without it, epoch 20
adds a false warning: "e_hi = 5 … `export` at this tip scans epochs 0 … 6".
Export's set-wide e_hi was 32.

`set_evaluator` takes its peers by `chain::set_key`, and e_hi is a max. So
appending every other same-key card gives exactly export's e_hi. **The spec
line is FYI wording** (suggested §5d *`export` on a chain* sentence: "a spend
line of a card whose set has an addendum among the cards given ends with
`--card <strings>` for every other card of that set given, in run order").

Code, at `crates/mr-cli/src/export.rs` just before the `for (k, choice)` loop (~1316):
```rust
let key = mr_codec::chain::set_key(card);
let peers: Vec<usize> = (0..runs.len()).filter(|&j| j != ci
    && mr_codec::chain::set_key(&runs[j].card) == key
    && runs[j].card.digest() != card.digest()
    && (0..j).all(|e| runs[e].card.digest() != runs[j].card.digest())).collect();
let has_addendum = card.header.is_addendum() || peers.iter().any(|&j| runs[j].card.header.is_addendum());
let chain_flag = if has_addendum && !peers.is_empty() {
    format!(" {}", mr_codec::chain_text::chain_cards(&peers.iter()
        .map(|&j| crate::common::canonical_card_strings(&runs[j].strings)).collect::<Vec<_>>()))
} else { String::new() };
```
Then use `let command = spend_command(…) + &chain_flag;`. No `--seat-check`
values are added for other cards: the A line with only `--card N` exits 0
(measured).

Test leg in `fj1_read.rs::fj1_export_chain_lines`: `mr export A --network
testnet --card N --seeds "<B words>" "<G words>" --keys C-plate F-plate` +
tip gives exit 0. For each stdout line starting "spend line of [card ", take
the next line. Replace `EPOCH`→`0`, `SLOT`→`0`, `HEIGHT`/`TIME`→TIP,
`GIVEN_SEED_1`→B words and `GIVEN_SEED_2`→G words as **string** replacements
(the seeds are one comma-joined value). Then `shell_words`, drop "mr", run:
exit 0 each. Measured at head, with the `--card` added by hand: A's line
exit 0, and N's two lines with `--card A` exit 0. A's line must hold
`--card ` + N's value. TRACE L6268 append the same.

### F6 (b2 I-1) FYI: manual AT4/AT5 blocks (toolkit PR #107, a new commit)
In `docs/manual/src/40-cli-reference/45-mr.md`, replace the line at **5269**
with exactly:
```
no address is printed for this card yet. Once every holder has told you that `mr verify --digest <d>` passed at their kit (mailing the card is not enough), take addresses with `mr address <card strings> --network <net> --shape <k> --epoch E --slot S --index I --seeds "KIT_SEEDS" --keys KIT_PLATES "HOT_RECORD" KIT_SEAT_CHECKS --kits-updated <d> --height H --time T <chain cards>`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it), KIT_PLATES this kit's mk1 plates, HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at <hot path>, and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)
```
and the line at **5273** with exactly:
```
to sign for shape <k> with the signer holding seat @<i> (letter <L>), register its policy: `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it), KIT_PLATES this kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--seeds "KIT_SEEDS"` out when no seed is given and `--keys` out when no mk1 plate is given; a seed with a passphrase cannot be given here (`mr member` takes no passphrase yet): leave it out of KIT_SEEDS and, for each seat of shape <k> with its letter, give that seat's mk1 plate in `--keys`, a copy from a kit of this set that holds one or, where none does, the plate `mk encode` mints from the `[fingerprint/path]xpub` record its signer exports at that seat's path: give that record in `--keys` in the plate's place, and `mr member` refuses it, exit 1, and prints that `mk encode` command (one record per run); run it, and give the plate it prints in the record's place; where that seed is the hot child's parent, give for the hot seat the hot child's own ms1 plate in KIT_SEEDS (a kit that lists `hot` holds it) or the hot seat's mk1 plate in `--keys`, copied or minted the same way from the record the hot device exports at the hot seat's path; for another member, ask the creator for its `--epoch` and `--slot`. Registering to sign needs no `--kits-updated`
```
I generated both from `chain_text::at4`/`at5`, substituted the placeholders,
and checked each against the spec's AT4/AT5 text: equal. After the AT5
block, add one paragraph: "`--shape <k>` is printed only on a card with two
or more shapes. The hot-seat parts (`"HOT_RECORD"` and its clause; ", the
hot child's own ms1 plate among them where this kit holds it"; AT5's last
clause from "where that seed is the hot child's parent") are printed only
when shape <k> uses the hot seat. <chain cards> is `--card <strings>` for
each card the `create` run was given."

Re-run the toolkit CI (make audit, doc-flag-lint, doc-gate-guard and their
mutation tests). `PLAN_build_fold-j1.md:9398/9402` hold the same truncation.
`plan-edits.py` is one-shot, so name the plan defect in the fold commit and
do not re-run it. The lint extension b2 suggests goes to FOLLOWUPS as
deferred-minor.

### F7 (c I-1) FYI: step 10's chain-wide check
`fj1_add.rs::fj1_add_chain_checks_on_new_card`, two legs (measured on clean code, exit 1 each):
- `--addendum-to N --no-other-addenda --shapes shapes(&["wsh(multi(2,@0,@1,@2))"]) --keys key('B',0,0) key('C',1,0) key('F',2,0)` + `roles(&N_ROLES)`. stderr has a line starting `format!("mr: shape 0 of card {} and shape 0 of card ", n.digest)` and ending " are the same shape: a chain holds each shape once" (measured second digest `2d99a2ebfcda61e6`).
- `--addendum-to HN --no-other-addenda --shapes shapes(&["wsh(or_d(pk(@0),pk(@2)))"]) --keys key('B',0,0) format!("@2={}", record_at(&x0, 2, 0))` + `roles(&HN_ROLES)`, with `x0` from `hot_children().0`. stderr has a line starting `format!("mr: seat @2, the hot seat, is in shape 1 of card {} and in shape 0 of card ", hn.digest)` and ending ": the hot seat is in one shape of a chain".

Both texts are spec §5d checks 5 and 4, verbatim. TRACE L6316 append both.

### F8 (d I-2) FYI: carried fields, rows table, own-wallet
In `fj1_succ.rs::fj1_succ_carry_over_makes_successor`, add plan line 4634's
two legs as written there:
- the field loop: `k in 0..2`, with `assert_eq!` on `evaluator().axis()`, `table()`, `own_wallet()`, `seats()` and `evaluator().walk().units` (all `PartialEq`, measured);
- the NR/SR leg, with NR from `swap(n_args(&[]), &shapes(&N_BLOCKS), &shapes(&[N_BLOCKS[0], &b1]))` and `b1 = format!("{}\nslots {}", N_BLOCKS[1], crate::root_fixtures::write_shapes_file("keep off\n"))`.

Measured: NR prints "slot table (the `--slots` rows file): 2 slots"; SR
prints "slot table (preset none): 1 slot" and "slot table (the carried
shape's rows): 2 slots"; the tables are equal.

Add an own-wallet leg (M19 needs it; the plan's `own_wallet()` equality is
vacuous on N). NW is NR with block 1 written as
`format!("{}\nslots {}\nown-wallet 1", N_BLOCKS[1], rows)`, and SW is
`create(&s_args(&nw, &s(&["--no-other-addenda"]), "bob=heir:C", &[]))`.
Assert that SW's shape 1 `own_wallet()` equals NW's, and that NW's is
`Some` and non-empty (measured: `Some([Marked { open_consent: false }])`
on both). TRACE L6318 append.

### F9 (d I-3) FYI: fj1_kits.rs to plan 7096-7119
Follow the plan as written:
- Make test-local literal fns/consts from the spec text and drop the `chain_text` import.
- Write the helper row with NH/SH and the full fill.
- Cosigner: "exactly … and no other such line".
- The consecutive `n[k+1]`/`n[k+2]` lines.
- "Exactly one" for AXP.
- The kept-hot leg. Measured command: `--supersedes HN --no-other-addenda --role alice=creator:B,K --role bob=heir:K --replace @1 --word1 @1=<K word1> --keys key('B',0,0) key('K',1,1) @2=<record_of(x0,"m/270028'/1'/2'",NET)>`. It exits 0. Alice's notes hold "no `--hot-child` (seat @2 keeps its hot child", and stdout holds no "`--hot-child B:24`". Under M16, stdout holds it.

Where the plan cannot be written as worded, stop and ask (plan §4.1).

### F10 (d I-4) narrow part FYI; scope NEEDS YOUR RULING
Narrow part, which kills M17 and M21 with spec-literal text (§5d L21064-21066, L21083-21085):
- `fj1_add.rs::fj1_add_parent_retired_then_runs`: the expected line becomes `format!("mr: card {} is retired: successor {} replaces it; give `--addendum-to` the live card {}, and {} with `--card`", n.digest, s.digest, s.digest, n.digest)`.
- `fj1_succ.rs::fj1_succ_contiguity_by_kind`: the room-successor warning becomes `format!("warning: σ_base 2 of card {} is not the chain's next slot 3: its slots overlap card {}'s: two addenda were each made without the other; keep both cards, since either may hold funds", ax.digest, a.digest)`. The carry-over line is the same with `mr: ` and "; a room successor (`--supersedes … --room`) given every card moves both" appended.

Ruling: whether to also add d's all-texts literal test now. 69 `chain_text`
items print a command or flag. Recommendation: no. Do the narrow part, and
file "literal test of every advice-bearing chain_text text against the
spec" in FOLLOWUPS as deferred-minor. Reviewers already compared AT1, AT53,
AT54, AT19 and 26/28 manual blocks against the spec text, and found every
one equal.

### F11 (d I-5) FYI, with one caveat
In `fj1_succ.rs::fj1_succ_sibling_exemption`, add the colliding sibling Y:
`--shapes shapes(&N_BLOCKS) --seat-map B,L,M --keys key('B',0,0) key('L',1,0) key('M',2,0)`,
roles `alice=creator:B`, `bob=heir:L`, `carol=cosigner:M`, plus
`--hot-cold-seed`. S's command with `--sibling N --sibling Y` gives exit 1,
and stderr holds a line starting `format!("mr: this card's seat @0 collides
with set {}'s seat @0 (the same master fingerprint at the same origin
path)", y.set_id)`. Measured idY `27e9fbe8c72e4e4b`.

Assert the prefix only, not the remedy: see N1 below. TRACE L6345 append.

## Out-of-slice candidates (task item 5)

**O1 [Important; NEEDS YOUR RULING]: the creator checklist fails on an addendum.**
- Where: `create.rs:4921` (`seat_check_step`).
- Followed literally ("given a key for every seat"), `mr verify A --network testnet --seeds B --keys <N@1> <N@2> <A@3>` exits 1 with AT10 (measured). The same run with only the used seats, or with `--card N`, exits 0.
- Grade: it fails closed, but a printed command fails as printed, so it stays I.
- Why it needs a ruling: spec L20508 says "the kit texts are unchanged", so the text cannot change without a spec line.
- Recommendation: (A) on an addendum or successor run, append the run's `<chain cards>` (as AT4/AT5 print them) after `--keys "KEY_1" "KEY_2"`. Alternative: (B) on an addendum, write "given a key for every seat a shape of this card uses".

**O2 [Minor]: create's `@j=KEY` usage on an addendum lists unused seats.**
- Unprefixed keys print "`--keys @0=KEY @1=KEY @2=KEY @3=KEY`". Followed literally, the run is refused at `@1` with a text that names the exact remedy (measured).
- Likelihood test: (1) it fails closed; (2) the text is a syntax form with KEY placeholders, not a command the spec or a kit prints; (3) two choices are needed: typing keys without `@j=`, and then supplying keys for the parent's unused seats.
- File in FOLLOWUPS as deferred-minor: on a chain run, list only the seats the run takes keys for.

## Found while re-running (not among the 12; for triage)

**N1 [Important, provisional; NEEDS YOUR RULING]: the sibling-collision remedy fails on a successor run.**
- On S's run with a colliding `--sibling`, the refusal says "bump the colliding seats' rounds (`--round @j=R`, §3)".
- Adding `--round @0=1` gives exit 2: "the argument '--supersedes <mr1>' cannot be used with '--round <r|@j=r>'" (measured, `zz_rec_clean_sibling_round`).
- This is an old text on a path J1 opened.
- Recommendation: on a successor run, name `--replace @<j>` (a new round) as the remedy. Addendum runs are unmeasured.

**N2 [possible Critical, pre-existing, out of J1 scope]: `export` skips later shapes' epochs.**
- On a K≥2 card whose shape 0 has no epoch axis, `export` scans every later shape at epoch 0 only (`export.rs` `Range::Epochless => 0`, the same at base 29d99ab8).
- Measured: NE's shape 1 has `delta-blocks 65536`. `mr address NE --shape 1 --epoch 3 …` exits 0 (handed out), but `mr export NE` prints "epochs 0 … 0 (this card has no epoch axis)" and 4 descriptors.
- The heir's default scan misses funds the owner could take addresses for, which breaks §7's coverage guarantee. Needs its own triage.

## Scratch
`/scratch/code/shibboleth/fj1-r1-recommend` (with `target/`): the hook blocked `rm -rf`. It needs removing by hand.

Counts below: 11 deduped r1 Importants + O1 + N1 = 13 I; N2 = 1 C-candidate; O2 = 1 M.

1 / 13 / 1 / 0
