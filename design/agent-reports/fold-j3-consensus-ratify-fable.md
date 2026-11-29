# Fold J3: J3-OPEN consensus, step 3, ratification (Fable, high)

Worktree `/scratch/code/shibboleth/mr-fold-j3`, branch `spec/fold-j3`, head
`594cf806`. SPEC and TRACE are unchanged since `c5a71dda` (`git diff --stat
c5a71dda 594cf806` lists only the five consensus reports), so the consensus
text's line numbers hold at this head. Read: `fold-j3-consensus-text.md`
(CT; 9 items, 21 SPEC edits, 22 TRACE edits, B1-B9, K1-K11, F1-F3),
`fold-j3-consensus-positions-fable.md` (FP, mine) and
`fold-j3-consensus-positions-opus.md` (OP). Binary: `cargo build --locked -p
mr-cli` in the worktree, "Finished"; `target/debug/mr --version` gives `mr
0.1.0-dev (594cf806)`. Nothing was edited but this file; nothing committed.

**One question per item**: does the written text carry what step 2 agreed,
and is it correct. Settled points (AGREED and CONCEDE rows of both step-2
reports; `--held` may be given more than once) are not reopened.

**Result: 9 RATIFY, 0 ERRATUM. B1-B9: 9 AGREE, 0 DISSENT.**

## The items

| # | item | call | why |
|---|---|---|---|
| 1 | Q1: `@<h>` speaks for the hot seat only; AT33 gloss | **RATIFY** | SPEC L22893-22901 carries OC's sentence (FP row Q1 took OC's) plus Q5's one-list sentence; the AT33 gloss is FC's wording, as both reports adopt it. Row `fj3_held_hot_seat_not_parent` can fail: on HN with `--destroyed root --root-letters B,D --held @2`, B has no plate left (root plate destroyed, own plate not named), its signer is intact, so it is not gone; `@2` does not count as holding `@0`, so AT50's form 4 (hedged) prints and form 3 ("your signer") must not. |
| 2 | Q2: C′ with the "not gone" clause; the gloss (c1) | **RATIFY** | The When bullet and AT48 are OC L122-183 with FP's concession (c1) and OP's c2 trigger. K1-K4 reproduced (below). `fj3_at48_text`'s HN form follows from `J4_SHAPE_1` = `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))` (`root_fixtures/mod.rs:634`): <U> = {D} opens by its older path, so the first form, and B alone signs a path open now, so "With B as well … sweep all of it now by its B path". `fj3_at48_r_empty`'s "shape 0 of card <dN>" is the several-cards form (SPEC L23079-23080). `fj3_at48_not_gone`: C is gone (ms1@1 and signer@1 destroyed, @1 not held), so no "With C as well" and the "No path" line; its counted-as-gone line uses "adding `--held @1`" since `--held` is `@0`, as B1 words it. `fj3_at48_member_no_plates`'s three cases are K1, K3b and K2 exactly. |
| 3 | Q3: option D, the AT39 note, the joiner | **RATIFY** | The wait, the tie rules, AT38's <spend> and AT39's note are OC L240-283 with OP n2 (the bullet deleted whole, its last line "confirmation (§7a step (1))." included; asserted by script) and n3. Fixtures NA and NS build as printed (F1, F2 below; both refusal variants fire). F3 gives NA shape 0 a 1000-block wait at member (0, 0). Each new row can fail only on D's text: `fj3_verdict_sweep_order_now_first` on NS is the one row that tells the tie from "the shape number" (shape 1 is now, shape 0 is now to old deposits). |
| 4 | Q4: option D with the c5 fix, B1, B4 | **RATIFY** | *Carriers* is FP (a) verbatim; the AT43 line is FP (b) with B1's <rerun>; AT50's forms are FP (c) with the c5 parenthetical "(the creator's kit holds none; a kit other than the creator's whose role lists <L> does)" in both places, which is what OP c5 asked for and what SPEC L15476-15480 says (the root plate stands in for the creator's root-made letters). Form 5 deleted, as FP said. Each row re-derived from the written rules (below, "Rows re-derived"). RN's roles (TRACE L6424-6426: `alice=creator:B,D`, `bob=heir:D`) and N1P's `--seat-map B` (TRACE L6141-6144) give the letters the rows pin. |
| 5 | Q5: one or more values; `none` alone; the echo rule | **RATIFY** | L22847-22849 is OP c6 verbatim; step 2's new order is OC L459-473 with the settled `none` wording (OP c7 → FC) and echo rule (OC L470-471), B7's two clauses added. K8 and K9 reproduced: a `num_args(1..)` flag takes the next value; a one-value flag leaves it to the positionals. No early check pre-empts step 2's `--held` refusal once the positional is never clap-`required` (B8): step 1 is clap's (`--height`, `--time`, a flag with no value), and the rows give both. Every `--held <value>` in the applied SPEC and TRACE that is followed by a positional is one of the new rows or the Q5 examples (grep below). |
| 6 | `--held` given twice: MERGE | **RATIFY** | The crossed point. My step-2 (c2) took EXIT 2 only because OC's step-1 text pinned it; OP c6 then conceded to MERGE on X2. The advice lens decides it: the counted-as-gone line prints a re-run "adding `--held @<i>`", and under EXIT 2 that printed command fails as printed (K7's text). K5 and K6 show the CLI's own variadic flags append; K7 shows the one-value refusal MERGE avoids. Row `fj3_held_repeated_merges` pins both the merge and the one case MERGE does not cover (`--held none --held @0`, the `none` refusal, fail-closed). B′ is listed for Brian. |
| 7 | Q6: an addendum without its base card | **RATIFY** | OP Q6 (a)-(c), which FP §3 conceded whole, with B2 and B3. `parent_set_id` and `n_new` are in the addendum's link fields (SPEC L20309-20311), so the refusal's <parent set id> and the new-seat exemption are computable from the addendum alone; the seat map repeats the parent's seats (L20343-20345), so `signer@2` and `--held @0` pass the seat check and the new bullet must run first, as written. AH is J1's (TRACE L6293: `--addendum-to HN … --keys @0=B0r0 @3=G3r0 … --role dan=cosigner:G`, `AH.shapes` `wsh(multi(2,@0,@3))`): new seat @3, letter G. |
| 8 | Status entry, build-impact lines, marker block, §7 entry | **RATIFY** | Consequential. In the applied SPEC each `<!-- J3-OPEN: Qn -->` appears exactly twice (§5f and the marker block), Q1-Q6. The only remaining "sweep it first." strings are option C's description in the two option lists. §7's exit-code list matches step 2's new order and step 7's new bullet (exit 1). |
| 9 | `fj3_at48_member_runs` passes records (B6) | **RATIFY** | Confirmed on the real `mr` with HN built here (below, "Item 9 on HN"): the row as written exits 1 with the record refusal; the new row's form exits 0 with "path @1: your seeds sign it", bare or bound. HN's `create` prints "kit mk1 plate for seat @0" and "kit mk1 plate for seat @2" lines and "kit bob (heir): mk1 plates: seats @0, @2", so the new row's source of the plates is as printed. Important by the likelihood test: a printed command fails as printed. |

### Rows re-derived (item 4), from the written *Carriers*, AT43 and AT50

- `fj3_destroyed_at43` (N, `--destroyed ms1@0 --destroyed signer@0 --held @1`): B's one plate and a signer destroyed, @0 not held, so gone; `--held` is `@1`, so <rerun> is "adding `--held @0`". Line as pinned.
- `fj3_destroyed_never` (N1P, `--held none`): gone; <rerun> "with `--held @0` in place of `--held none`". As pinned.
- `fj3_destroyed_root` (RN, `--destroyed root --root-letters B,D --held @0`): B and D root-made, root plate destroyed, own plates not named, signers intact: neither gone, so "no seat is left …" and no counted-as-gone line; AT50 @0 form 3 (held), @1 form 4 (hedged, Bob's kit holds D's own plate per §5c). As pinned.
- `fj3_destroyed_root_signer_gone` (`--destroyed root --destroyed signer@0 … --held @1`): B gone with the root-made <why>; RN's one shape `J1_TEMPLATE` gives "spendable by D 52560 blocks after each deposit (its D path)"; AT50 @1 form 3. As pinned.
- `fj3_destroyed_rerun_adding_held` and `fj3_destroyed_held_is_carrier`: `@0` in `--held` is a carrier, so nothing is gone. As pinned.
- `fj3_carriers_held_signer` (N1P, `--held @0`): held → carrier; the append after `--held none` is the `none` refusal. As pinned.
- `fj3_at50_source_root_plate` (`--destroyed ms1@0 --destroyed signer@0 --root-letters B,D --held @1`): B's own plate is named with `--destroyed`, so counted and destroyed; the root plate is left, so B has a plate left and is not gone; AT50 form 6 with the ", or its own ms1 plate …" clause left out (B4). As pinned. B5 is right: without `--root-letters`, B's one plate is `ms1@0`, destroyed, and B is gone.

## BEYOND B1-B9

| B | call | note |
|---|---|---|
| B1 | **AGREE** | "with `--held @<i>`" is ambiguous between replace and append; the append to `--held none` is exit 2. Both forms are run by rows. |
| B2 | **AGREE** | OP's AT79 rewording would let `hot` through on A given with N (an addendum whose base card has no hot seat): the new bullet passes (base card given) and AT79 would not fire. `fj3_refuse_at79`'s new case pins it. |
| B3 | **AGREE** | The refusal fires on chains with no hot seat too. |
| B4 | **AGREE** | Same latent-pointer class as (c6), fixed the same way; pinned. |
| B5 | **AGREE** | Verified from *Carriers*: see `fj3_at50_source_root_plate` above. |
| B6 | **AGREE** | Machine-confirmed on HN (below). |
| B7 | **AGREE** | "either case" matches the positional split (SPEC L22840); a second `none` is refused. |
| B8 | **AGREE** | Without it clap's missing-argument text pre-empts step 2's `--held` refusal on the exact slip Q5 exists for (T16 class). |
| B9 | **AGREE** | Each new row can fail on its rule; NA and NS build as printed. S1P does exist (TRACE L6145-6149), so moving `fj3_carriers_held_signer` to N1P is a fixture-list choice, not a correction of a missing fixture. |

## Machine checks (run here; commands and outputs quoted)

Scratchpad `…/scratchpad/k`; the repo was not written. Fixture N′ is the
checker's (`/scratch/code/shibboleth/mr-check-scratch/fx/N.sh`, digest
`dfff4792e30fd574`; its shape 1 uses `pkh(@1)` where TRACE's N uses
`pk(@1)`, TRACE L6104-6106). Tip `--height 1000000 --time 1900000000`.
Words, records and plates elided. Base command: `mr member <N′> --network
testnet --shape 1 --epoch 0 --slot 0 --for-spend --height 1000000 --time
1900000000` plus:

- K1 `--seeds "<B>" "<C>" "<F>"`: exit 0; stderr "path @0: your seeds sign it; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms".
- K2 `--seeds "<C>" "<F>"`: exit 1; "warning: seat @0, letter B: missing", "mr: seat @0, letter B: no seed and no plate given: give seat @0's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @0's seed hold its mk1 plate; …".
- K3 `--seeds "<C>" "<F>" --keys "@0=<B plate>"`: exit 0; "path @0: nothing you gave signs it: it needs @0; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms". K3b (the plate bare): exit 0, the same lines. Plates minted with `mk encode --xpub … --origin-fingerprint … --origin-path "m/270028'/1'/<i>'" --policy-id-stub 9229657a --policy-id-stub 3b7d256c` (the stubs K3c's refusal prints), all three strings in one quoted value (one string alone is refused: "string 3 of a 3-string mk1 plate, given without the plate's other strings").
- K3c `--seeds "<C>" --keys "@0=<B record>" "@2=<F record>"`: exit 1; "mr: record 1: `member --for-spend` takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and `verify`, and confirms a seed in `member` and `address`: give the seat's mk1 plate (`mk encode` mints it from the record, …)".
- K4 `--seeds "<B>" "<C>" "<F>" --keys`: exit 2; "error: a value is required for '--keys <mk1…|records>...' but none was supplied".
- K5 `--seeds "<B>" --seeds "<C>" "<F>"`: exit 0; three "read as English" lines; the same two path lines as K1.
- K6 `--seeds "<C>" --keys "@0=<B plate>" --keys "@2=<F plate>"`: exit 0, K3's path lines. K6b (one `--keys`, both plates): exit 0.
- K7 `--epoch 0` twice: exit 2; "error: the argument '--epoch <E>' cannot be used multiple times".
- K8 `--seeds "<C>" --keys "@0=<record>" "@2=<record>" @1`: exit 2; "mr: `--keys` value 3: a binding is `@i=KEY`".
- K9 `… --epoch 0 @2 --slot 0 …`: exit 2; "error: a card argument is not an mr1 string (not echoed); a card is its mr1 strings, and epoch and slot are named flags (--epoch E --slot S)".
- K10 `mr create --help | grep -c -i -- addendum`: 0.
- K11 `mr lost-or-stolen --help`: exit 2; "error: unrecognized subcommand at position 1 (not echoed)".
- F1 NA as the fixture bullet prints it (`NA.shapes` two blocks, block 0 with `delta-blocks 52560`; `--seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths`, the tip): exit 0, "card digest: df430a0f69c9a83c". Without `--no-other-cards-on-these-paths`: exit 1, "mr: the sibling question is mandatory: …". Without `delta-blocks 52560`: exit 1, "mr: a height after() needs its delta, and the header carries none: give `--delta-blocks N`".
- F2 NS with TRACE's N blocks in the other order (block 0 `wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))`, block 1 `wsh(multi(2,@0,@1,@2))`; `--seat-map B,C,F … --hot-cold-seed --no-other-cards-on-these-paths`): exit 0, "card digest: e385733f8639efa4" (CT's digest). With N′'s `pkh(@1)` block: exit 0, digest a7a9de93437c74fa. The fixture text names N's blocks, so CT's digest is the fixture's.
- F3 `mr member <NA> --network testnet --shape 0 --epoch 0 --slot 0 --for-spend <tip> --seeds "<C>" --keys "@0=<NA's B plate>"` (the plate minted by NA's own "kit mk1 plate for seat @0" line): exit 0; "locks: after(1001000)", "path @1: your seeds sign it; opens 2030-03-23 (6 days)".

**Item 9 on HN** (HN built here as TRACE L6156-6161 gives it: `mr create --network testnet --shapes HN.shapes --seat-map B,D,hot --hot-child B:24 --hot @2 --first-hot-child B --seeds "<B words>" --keys @0=B0r0 @1=D1r0 --role alice=creator:B,D --role bob=heir:D --no-other-cards-on-these-paths <tip>`, `HN.shapes` `J1_TEMPLATE` and `J4_SHAPE_1`; `create` asks the hot device's name on stdin; exit 0, digest 8c0ee14407a62551; its output holds "kit bob (heir): mk1 plates: seats @0, @2" and the lines "kit mk1 plate for seat @0: `mk encode …`" and "kit mk1 plate for seat @2: `mk encode …`"). Base `mr member <HN> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend <tip> --seeds "<D words>"` plus:
- the old row's KIT_PLATES, `--keys "@0=<B0r0>" "@2=<X0rec>"`: exit 1; "mr: record 1: `member --for-spend` takes mk1 plates as keys; …" (K3c's text).
- the new row's, `--keys "<@0 plate>" "<@2 plate>"` (the plates those two lines mint, one quoted value each, no KIT_SEAT_CHECKS): exit 0; "path @0: nothing you gave signs it: it needs @0; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms", "path @2: nothing you gave signs it: it needs @2; open now". Bound (`@0=`, `@2=`): exit 0, the same.
- no `--keys`: exit 1; "mr: seat @0, letter B: no seed and no plate given: …" (the gloss's "leave `--keys` out when THEIR_SEEDS fill every seat" is right to keep them here).
- `--seeds "<B>" "<D>"`, no `--keys`: exit 0; paths @0, @1, @2 all "your seeds sign it".

**Text checks.**
- Every CT "Replaces" range asserted against SPEC and TRACE at `594cf806` by script (`apply.py` in the scratchpad): 21 SPEC edits, 22 TRACE edits, 0 mismatches, 16 new rows; applied to scratch copies only.
- `python3 scripts/trace-quote-check.py --spec <applied> --trace <applied>`: "4028 rows with a Quote column: 3407 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed". Baseline at head: 4012 rows, the same 199 allowlisted pieces. No allowlist entry needed.
- Applied SPEC: `<!-- J3-OPEN: Qn -->` twice each for Q1-Q6; no "Old deposits", "takes one value.", "never print when <R> is empty" or "is not counted (above)" left; "(*What it computes*)" resolves to the heading at L23082.
- Applied TRACE: no row pins the deleted Q3 clause, a relative-only "opens to them"/"until" form, or AT50's deleted form 5. `--held <value>` followed by a positional occurs only in the new Q5 rows (`--held @0 @1`, `--held @0 ms1@2`, `--held @0 <N's strings>`, `--held none @0`, `--held none none`); in SPEC only in the Q5 examples (L22878, L22932 applied).

**Not machine-checkable** (and why): every `mr lost-or-stolen` output, refusal and re-run (K11); the Q6 rows (K10). Those rows were re-derived from the written rules above.

## Notes (no change asked)

- CT's K3 line says "`--keys "@0=<B plate>"`"; the plate must be all three strings in one value, as the gloss's "one quoted value each" says. CT's K3 was run that way (exit 0 matches).
- HN's `create` reads the hot device's name from stdin; a test that builds HN pipes it (J1's rows already do).

author: Fable, high
