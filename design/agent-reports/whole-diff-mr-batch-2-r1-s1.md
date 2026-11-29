r1-s1: 0C/0I/3M/0N

# mr-batch-2 whole-diff review r1, slice S1 (Opus xhigh)

Brief: coordinator `briefs/batch-2-whole-diff-r1.md` (`2e4e9300`). Scope: `0f9ba643` (plan-owned r3 I-1..I-3), RED `4fed9fe5` (row construction), GREEN O `0ea5238f` (items 1, 2, 3, 12), GREEN F `fb5f5fe7` (item 4), at build head `3cbcef9c`. Read-only on every repo. Probes and mutants ran in my own detached worktree `/scratch/cache/b2-wd/s1-mut` (target `/scratch/cache/b2-wd/s1-target`), both removed after this report. Probe tests were appended to `p13s_items.rs` there only. They used the repo's fixtures (signet and testnet test seeds).

**Verdict.** The build implements items 1, 2, 3, 4 and 12 faithfully:
- Every changed text equals the spec's, checked mechanically: AT4's format string against §5d L21609-21647 with placeholders mapped (equal), step (2) against L28892-28903, the orders' step 2, and `NOFP_LETTER_NOTE` against L17437-17449.
- Every command they print runs as printed on a concrete fixture.
- All 11 of the plan's killing mutations for this slice fail their rows, each for the mutation's own reason.

There are no Critical or Important findings. Three Minors follow.

## Minor

### M-1 [pre-existing] Item 1's pointer at a creator's kit that holds every seed lands on the minting line, whose `--keys "KEY_1" "KEY_2"` has no leave-out clause

**Where.** Spec §7 `create` *Siblings*, step (2) (L28892-28903), "at a kit that holds a seed, the `mr verify` line the closing checklist below gives its holder". The code prints it faithfully (`sibling.rs:1295`).

**What the creator meets.** At the creator's own kit, the checklist line addressed to the creator is the minting line: "this set is unrecoverable until … `mr verify MR1_CARD --network signet --set-id <id> --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, … KEY_1, KEY_2 and so on the record or plate of each seat". The co-signer line has the clause "leaving `--keys` and THEIR_KIT_MK1_PLATES out when their kit holds no mk1 plate" (`jf8_rp_c11_the_cosigner_line_at_a_kit_holding_no_plate_says_to_leave_keys_out_and_runs`). The minting line has no such clause.

**Measured.** Y_all is Y with `alice=creator:P,G,J`, from X_all with `alice=creator:A,H,I`. Digest d4f03899a3daf80e. The step (2) line is printed as in Y.
- The minting line at alice's kit with `--seeds` P, G and J (ms1), and KEY_1/KEY_2 filled with nothing but `--keys` kept: exit 2, "error: a value is required for '--keys <mk1…|records>...' but none was supplied".
- The same with `--keys` left out: exit 0, "verify: passed".
- The same with the three records re-exported (`@0=rec(P,0)` … as the gloss names): exit 0, "verify: passed".

In Y (alice holds P; her Y plates for @1 and @2), the minting line gives exit 0, "verify: passed, but seats @1, @2 are only filled". With her values added it gives "verify: passed".

**Grade: Minor (likelihood test).**
- It fails closed: clap's exit 2 names `--keys`.
- The command filled as its gloss says (the records) passes.
- It needs two conditions:
  - (a) a creator kit that holds every seed (a creator-only set);
  - (b) the creator fills "the record or plate of each seat" with nothing and keeps the bare flag.

ST-C9 (FOLLOWUPS `mr-jf8-cd-deferred-minors`) named this kit ("the step followed at a creator's kit holding every seed … exit 0"), and the architect's pre1013-sweep S2 row 1 named its empty `--keys` exit 2. No B2 row follows step (2) at a creator's kit.

**Fix (mr-batch-3).** In §6's closing checklist minting line, add ", leaving `--keys` out at a kit that holds every seed", or let step (2) name the creator's line. Add a leg to `p13s_move_step2_cosigner_runs` at alice's Y_all kit.

### M-2 [build] AT4's stop at a `00000000` seat has no row: the `!= 00000000` filter of <FP_SEATS> survives the whole suite

**Where.** `crates/mr-codec/src/app/create/chainrun.rs:1836`, `f.is_some_and(|f| f != bitcoin::bip32::Fingerprint::default())`. Build impact (4) states it, and the spec's "<FP_SEATS> lists the new card's seats whose Fingerprints TLV entry is a fingerprint other than 00000000".

**Measured.** I mutated the filter to `f.is_some()`, so a `00000000` seat would be listed as "where a record's passphrase is checked". The whole workspace suite still passes: `4336 tests run: 4336 passed, 41 skipped`. S2.M5 (`!=` → `==`) is killed, but no fixture has a `00000000` seat, so nothing pins the omission.

**Owner-rule check.** This is the one stop the build adds with no row. The other stop, a card with no fingerprints ("are none"), has `p13s_at4_passphrase_unchecked_runs`. The FOLLOWUPS `mr-batch-2-spec-r2-deferred-minors` Note records this case as the architect's "not covered" one (a passphrase seat at an `upgrade` card's `00000000` seat).

**Grade: Minor.**
- The code is correct today (read).
- Under the regression, the record route at such a seat would still fail closed: the later card's xpub checks a keyed seat, and per §5c a device record with its real fingerprint is refused at an unkeyed `00000000` seat. That last point is the spec's statement; I did not measure it here.
- It needs two unusual conditions: an `upgrade` card that declares `00000000` at a seat, and a passphrase seed at that seat whose holder takes addresses from a later card.

**Fix.** Add a leg to `p13s_at4_passphrase_unchecked_runs`: an addendum of an `upgrade` card whose md1 declares `00000000` at the passphrase seed's seat. Its AT4 <FP_SEATS> must omit that seat (killing mutation `f.is_some()`).

### M-3 [build] Item 3's `<net>` is exercised only on testnet

**Where.** `crates/mr-codec/src/app/create.rs:4400` and `:4410` pass `&network.to_string()` to `order_of_an_addition` and `order_of_a_successor`. Correct as read.

**Measured.** I mutated `:4400` to `"testnet"`. The whole workspace suite still passes: `4336 tests run: 4336 passed, 41 skipped`. Every test that reaches the orders uses fj1's testnet fixtures (`fj1_add`, `fj1_succ`, `p13s_addition_step2_runs`, `p13s_successor_step2_runs`). Item 1's `<net>` is covered on both networks: Y is signet and the m13a rows are testnet.

**Grade: Minor.** It is test strength only. Nothing is wrong today, and a regression would print a testnet `--network` on a signet or mainnet card's step 2.

**Fix.** Add a signet leg to `p13s_addition_step2_runs` (an addendum of a signet card) that pins "`mr verify MR1_CARD --network signet --digest …`" and runs it.

## `0f9ba643`: r3 I-1..I-3, applied and measured

| r3 item | Reviewer's fix | Applied | Measured here |
|---|---|---|---|
| I-1 | AT4 and WORDING B2-W6 "leaving `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below)"; re-quote `p13s_at4_text` and `p13s_at4_seedless_runs`; a PPC RED; Build impact (4) unchanged | Word for word: spec L21619-21621, B2-W6, both TRACE quotes, errata E60 item 4's record. The PPC RED is in `p13s_at4_passphrase_runs` (`--seeds ""` → exit 1, "mr: seed 1 is empty: …", pinned exactly) | The code's AT4 equals the spec mechanically. PPC with `--seeds` left out reaches CO's address. S2.M3 kills `p13s_at4_seedless_runs`, `p13s_at4_text` and `p13s_at4_passphrase_runs` |
| I-2 | *Tests that change* item 4 gains `fj1_add_at4_runs` and `fj1_add_hot_parent_seat_unused`, `lacks(X, "\"HOT_RECORD\" ")` and `lacks(X, "HOT_RECORD the ")` | Word for word (spec L34537-34546). The RED diff edits exactly those two `lacks` in each test | S2.M6 kills both |
| I-3 (b), (c) | `fj1_kit_helper_at53_runs` through `at53_helper`; Build impact (9)'s pointer from `SEAT_KEY_POINTER` | Word for word. `fj1_kits.rs`' `at53_helper` takes both replacements. `upgrade.rs:907` formats `crate::error::SEAT_KEY_POINTER` | — |
| I-3 (a) | A put-back step in the guard, `kits.json` not recaptured | **Not the reviewer's text.** Plan D4 ("as the brief asks"): the recorded hashes are test data, 28 updated, no guard code. The spec's §12 *Tests that change* item 5 and Build impact (5) were rewritten to say so, consistently | **Independently re-measured at `3cbcef9c`.** `c2a004aa`'s `kits.json` was put back and the author's `design/plan-b2-parts/s3_kits_rehash.rs` run with `S3_REHASH_WRITE=1` on the final build. Its `s3_old_at53` is byte-identical to `c2a004aa`'s `chain_text::at53` body (compared mechanically). Result: PASS, "S3 hashes changed 28, unchanged 15, AT53 lines 42", every put-back hash equal to the old one, and the written `kits.json` equal to the committed one (`git diff` empty). So only AT53 changed, and the guard keeps its strength |

## Mandatory checks

### 1. Create-input table

Every command the slice's code prints, checked against the built `mr` (`--help` of `verify`, `address` and `create`). The batch adds no flag.

| Item | Command | Flags exist | Run as printed |
|---|---|---|---|
| 1 | `mr verify MR1_CARD --network <net> --digest <digest>` | ✓ | exit 0 (`p13s_move_step2_text`) |
| 1 | pointer → checklist co-signer line | ✓ | exit 0, Bob (`p13s_move_step2_cosigner_runs`) |
| 1 | pointer → checklist passphrase-holder line `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS` | ✓ | probe Ypp (bob's G with `pp-test`): exit 0, "verify: passed, but seat @1 is only filled"; a record with `pp-tset` gives exit 1, "the seating rule fails: record 3 … carries fingerprint a6bb8d80, but the card declares 400070f1" |
| 1 | pointer → sealed heir's `--seat-lines` line (a move with `carol=sealed`) | ✓ | probe: exit 0, "seed 1 → seat @2 (agrees with its seat-key line)", "verify: passed for the seeds these lines name" |
| 1 | pointer → creator's minting line | ✓ | M-1 |
| 1 | seedless `mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` | ✓ | exit 0, Dave (`p13s_move_step2_helper_runs`) |
| 2 | the clause only; Carol's checklist `mr verify --network signet --seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` | ✓ | exit 0 (`p13s_seatmap_closed_heir_runs`) |
| 3 | `mr verify MR1_CARD --network <net> --digest <d>` (addition, successor) | ✓ | exit 0 (`p13s_addition_step2_runs`, `p13s_successor_step2_runs`) |
| 4 | `mr address … [--seeds] --keys … ["SEAT=RECORD"] KIT_SEAT_CHECKS --seat-check SEAT=sc:X --kits-updated --height --time <chain cards>`; clause `mr verify <card> --network <net> <chain cards>` + `--seeds`/`--keys` | ✓ (a bare `@0=sc:X` is accepted in a run of two cards) | the row's nine legs; CO, SH and HNQ1 re-checked through the mutants |
| 4 | the `mk encode` printed by `address`'s refusal | real `mk` (`~/.cargo/bin/mk`) | probe at CO: real `mk` exit 0, the same plate as `fj1_common::plate_of` |
| 12 | `create … --seat-map … --role …` (re-mint in order) | ✓ | exit 0, NPF/APF (`p13s_nofp_note_remint_chain_runs`) |

### 2. Case table

| Item | Case | Output | Spec |
|---|---|---|---|
| 1 | co-signer kit with a seed | checklist line, exit 0 | L28894-28896 |
| 1 | passphrase-holder kit | record line, exit 0; a wrong passphrase is refused by the declared fp | idem; §6 |
| 1 | sealed-heir kit on a move | `--seat-lines` line, exit 0 | idem |
| 1 | creator kit (holds a seed and plates) | minting line, exit 0 ("only filled" without values; with them, "passed") | idem |
| 1 | creator kit holding every seed | minting line: exit 2 with a bare `--keys`; exit 0 with records or `--keys` left out | **M-1** |
| 1 | helper or executor kit | seedless form, exit 0 | L28896-28898 |
| 1 | old set's plates given too | exit 1, "the seating rule fails" (RED pin) | "new card's plates only" |
| 1 | `upgrade` card's `00000000` seat on a move | not measured; the architect cites the checklist lines and `jf8_rp_c11_*` | ST-C9 |
| 2 | open holder + 1 / 2 / 3 closed heirs | singular / plural / `--role` order | L15657-15668 |
| 2 | only closed heirs hold the seed | seat-line command, no clause (E4) | L15651-15656 |
| 2 | no closed heir | unchanged | — |
| 2 | no-fp card ("; on this card a wrong letter …") or `00000000` gloss | clause appended after both (code order, `create.rs:3874-3888`) | "after every other part of it" |
| 2 | `upgrade` | the same loop (`run_numbered` serves `upgrade`) | §5c |
| 3 | addition, successor | `--network <run's net>`; runs exit 0 | L21925-21960 |
| 4 | kit with no seed | `--seeds` out, exit 0 (AHE) | I-1 |
| 4 | only passphrase seeds | `--seeds` out, exit 0 (PPC); `--seeds ""` exit 1 (RED) | I-1 |
| 4 | declared seat | record route; RB′ refused (de385011 ≠ 1b2d827a) | FP_SEATS |
| 4 | hot seat, parent with passphrase, no hot ms1 | record at the hot seat; child 24/4 refused (06fe1496 ≠ 4646f254); shape 0 with no "HOT_RECORD" | idem |
| 4 | card without fingerprints | "are none"; stop row | stop |
| 4 | `00000000` seat on a card with fingerprints | omitted from <FP_SEATS> → stop; **no row** | **M-2** |
| 4 | seat no shape uses | stop, as built | r3 M-2 (deferred) |
| 12 | first and later card | the note once in each (NPW, APW) | L17437-17457 |

The addendum's anchor is genuinely stored ahead of time. `create --addendum-to` CO with RB′ at @0 is refused with exit 1: "mr: malformed: seat @0's Fingerprints entry differs between shape 0 of card 7efe56fbbb11dd61 and shape 0 of card fbc1bd1251648cfb". So <FP_SEATS>' fingerprints are the parent's, never this run's export.

### 3. Advice lens

Each new or changed text was followed literally, with the results above:
- Item 1: every kit type (M-1 is the one weak fill).
- Item 2: the creator relays the clause. Carol's kit notes hold her "seat key:" lines but no command. The command is on the checklist line for closed heirs, which the row runs.
- Item 3: run as printed.
- Item 4: route and stop. The real `mk` was run on the printed `mk encode`.
- Item 12: the re-mint in order. The row also corrects carol's `--role` on the later card, as the note's "with the right letter … in its holder's `--role`" says. Keeping the old `--role` fails closed: "role carol lists seed H, which no seat of this card uses".

### 4. Run what you print

These rows pin a printed command's text and do not run it in that row. Each has a sibling that runs it, except the last:
- `p13s_nofp_note_text` (run by `…_remint_chain_runs`);
- `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values`, `jf9_verify_commands_name_card`, `m13a_create_print_order_of_move`, `pr42_sibling_order_step2_bare` and `pr37_create_order_of_move_kit_lines` (run by `p13s_move_step2_*`);
- `jf6_s50_14_nofp_kit_note_on_a_wrong_letter`;
- `fj1_add_at4_text`, `fj1_succ_at4_at5`, `fj1_add_order_of_an_addition` and `fj1_succ_order_and_at14`. These four compute their expected text from the library, so they are vacuous for text but pin the `fp_seats` and `net` wiring for testnet. S's own AT4 command is not run; HNQ1's successor AT4 is.
- E4's seat-line command in `p13s_seatmap_closed_heir_text` (pre-existing text) is pinned and not run there.

### 5. Tests can fail

Each mutation was applied alone in my worktree, then the rows were run by exact name (`-E 'test(/(^|::)(rows)$/)'`), captured once and reverted. Logs are in `/scratch/cache/b2-wd/mut-*.log`.

| Mutation (plan §4.5) | Rows: result |
|---|---|
| S2.M5 `chainrun.rs:1836` `!=`→`==` | `p13s_at4_text` FAIL, `p13s_at4_passphrase_runs` FAIL |
| S2.M2 `"none"`→`"no seat"` | `p13s_at4_passphrase_unchecked_runs` FAIL |
| S2.M3 "KIT_SEEDS is empty"→"no seed is given" | `p13s_at4_seedless_runs`, `p13s_at4_text`, `p13s_at4_passphrase_runs` FAIL |
| S2.M6 `None => ("\"HOT_RECORD\" ", …)` | `fj1_add_at4_runs`, `fj1_add_hot_parent_seat_unused` FAIL |
| S2.M4 clause's `{chain}` dropped | `p13s_at4_passphrase_runs` FAIL (SH step (1) exit 1, a run), `p13s_at4_text` FAIL |
| S1.M5 heirs sorted | `p13s_seatmap_closed_heir_text` FAIL ("carol, erin and fay") |
| S1.M6 `seating.rs:5934` `if true` | `p13s_seatmap_closed_heir_text` FAIL (E4) |
| S1.M2 "checklist below"→"checklist" | `p13s_move_step2_cosigner_runs`, `p13s_move_step2_text` FAIL |
| S1.M3 seedless form loses THEIR_KIT_SEAT_CHECKS | `p13s_move_step2_helper_runs`, `jf8_rp_c11_…_holding_every_plate_passes` FAIL |
| S1.M7 addition's span → `mr verify --digest {d}` | `p13s_addition_step2_runs` FAIL (the run, exit 2) |
| S5.M9 NOFP note loses "and in its holder's `--role`" | `p13s_nofp_note_text`, `p13s_nofp_note_remint_chain_runs`, `jf6_s50_14_…` FAIL |
| own: `kits.rs:3712` closed filter → `\|_\| true` | `p13s_seatmap_closed_heir_text`, `…_runs` FAIL |
| own: `chainrun.rs:1836` → `f.is_some()` | whole suite 4336 passed: **M-2** |
| own: `create.rs:4400` → `"testnet"` | whole suite 4336 passed: **M-3** |

Further checks:
- I found no vacuous assertion in the S1, S2 or S5 (item 12) blocks.
- No row in the slice skips on a missing tool: `jf8_b_advice::follow` always mints in process and only cross-checks with `mk` when present, and `fj1_common::plate_of` is in process.
- The PPC RED pins the exact refusal.
- D15's `kits.rs` open-holder guard is unkilled as the plan says. That is consistent with `seating.rs:5934`, which S1.M6 pins.

### 6. Deferred minors in touched text

- I agree with the author's re-grades:
  - `mr-fold-j1-spec-r2-deferred-minors` N-2 (several seeds in one quoted value) stays Minor.
  - r4 M-3 (a replaced seed in KIT_SEEDS) stays Minor; its text is stale.
- Re-graded, each still Minor:
  - `mr-jf8-cd-deferred-minors` ST-C10. Measured as stated: the passphrase holder's run ends "verify: passed, but seat @1 is only filled".
  - `mr-jf8-cd-deferred-minors` ST-C13. Item 2's clause appends after the `--keys` clause and changes nothing in it.
  - `mr-fold-j1-spec-r1-deferred-minors` M-8 (text-only pins; `fj1_succ_at4_at5` now passes `&[0, 1, 2]`, still text-only).
  - `mr-batch-2-spec-r3-deferred-minors` M-1, M-2 and M-3. Each still fails closed. M-3's avoidable stop is consistent with the owner rule (the stop is the safe side).
- `mr-batch-2-spec-r2-deferred-minors`' ungraded Note (the `00000000` seat) is now measured as M-2.
- None is now C or I.

## Owner rule (Brian 2026-10-28): every passphrase route this slice adds

| Route | Stored value checked | Stop | Row |
|---|---|---|---|
| AT4 record route, seat in <FP_SEATS> | the card's declared master fingerprint, set from the parent (the addendum refuses RB′, above) | — | `p13s_at4_passphrase_runs` (RB′ and child 24/4 refused) |
| AT4, card without fingerprints | none | stop | `p13s_at4_passphrase_unchecked_runs` |
| AT4, a `00000000` seat on a card with fingerprints | none | stop | **none (M-2)** |
| Item 1 → checklist passphrase line | the declared fingerprint (probe Ypp: `pp-tset` refused) | — | `jf8_rp_c11_the_passphrase_holders_checklist_line_…` (pre-existing) |
| Item 2 → closed heir's `--seat-lines` | the seat-key line's xpub and fingerprint | (no passphrase input: fails closed) | `p13s_seatmap_closed_heir_runs` |
| Item 12 re-mint | set id, plates and seat checks "stay the same", and a holder's old values refuse a different key | — | `p13s_nofp_note_remint_chain_runs` |

No route in the slice gives an address or a card from an unchecked passphrase.

## Does the framing hide a C-class gap?

Not in this slice. Two places I checked:
- The one-question framing (printed commands, wrong card, binding or address) could miss a check that *passes* when it should not. In this slice, the passes-with-a-caveat runs (CO's "verify: passed, but seat @0 is only filled") are r3 M-1, already deferred.
- The AT4 anchor could be self-referential: a later card that declares the fingerprint of the same wrong export. It is not: the addendum's `create` refuses a record whose fingerprint differs from the parent's (measured above).

## Not covered

- Step (2) at a `00000000` seat of an `upgrade` card on a move (ST-C9's fourth kit) was not measured.
- Hot-seat cases of item 2's clause.
- A kit that lists `hot` in AT4 (r3 marked it ✓; no B2 row).
- The toolkit, items 5 to 11 and the bookkeeping (other slices).

## Design concern (ungraded)

- Reasoned, not measured: on a card without fingerprints, a creator-only passphrase holder's step-(2) check would pass with a caveat whatever the passphrase, since no kit value ties the holder's own seat. No address follows from it, but the kit check would prove nothing there. This is pre-existing (§6's record line).
