r3: 0C/3I/3M/0N

# mr-batch-2 spec, review r3 (Opus xhigh): mr PR #115

Reviewer: Opus, independent adversarial review, brief `coordinator/briefs/batch-2-spec-r3.md`. Read-only on `spec/batch-2` at `0fa0dc74` (base `3b84e918`), the whole artifact (`git diff 3b84e918..HEAD -- design/ scripts/`).

Probes: a detached worktree `/scratch/cache/batch2-r3/wt` at `0fa0dc74`, built in `/scratch/cache/batch-2-spec-target`. It held one scratch test file on `fj1_common`, `m13a_common` and `root_fixtures` (testnet test seeds; `own_seed(L, i, "pp-test")` for passphrase seeds; the public signet vectors), run through the real `mr`, and ci-tools `md 0.20.3` and `mk 0.13.0`. Two kinds of build simulation were run in the same scratch tree and reverted:
- the spec's new texts patched into `chain_text.rs`, `sibling.rs`, `error.rs`, `uprun.rs`, `create.rs`, `kits.rs`, `hotrecord.rs`, `upgrade.rs` and `handout.rs` (item 2 and item 10 as code);
- each item's simulation then run with the whole workspace suite (`cargo nextest run --locked --workspace`, 4,304 tests) to compare the failing set with §12 *Tests that change*.

The worktree was removed with `git worktree remove --force`, and the scratch with `rm -r -- /scratch/cache/batch2-r3`. Nothing tracked was edited or committed.

**Fold accounting.**
- Fold r2 (`dfea595c`, Opus xhigh, transcribing the Opus architect's batch2-r2 text) authored 1 I (I-2) and 3 M (M-1, M-2, M-3).
- The author commits (`16c24107`..`e353ec81`, Opus xhigh) authored 2 I (I-1, I-3). Folds r1 and r2 kept both unchanged.
- Fold r1 (`99510426`) authored none.

## Important

### I-1 [author] AT4's `--seeds` clause keeps `--seeds "KIT_SEEDS"` at a kit whose every seed has a passphrase, and KIT_SEEDS is then empty

**Location.** SPEC §5d AT4, L21620-21621: "leaving `--seeds "KIT_SEEDS"` out when this kit holds no seed". The same text is in WORDING B2-W6 and in the TRACE quotes of `p13s_at4_text` and `p13s_at4_seedless_runs`. The next clause (L21622-21623) says "a seed with a passphrase cannot be given here …: leave it out of KIT_SEEDS". Both clauses are the architect's S4 text, which the author transcribed.

**Failure, measured.** PPC (TRACE's own leg): `alice=creator:B`, with B under `--passphrase 1=pp-test`; PPCA is its addendum.
- Alice's kit holds a seed, B, so the `--seeds` clause keeps `--seeds "KIT_SEEDS"`. The passphrase clause then empties KIT_SEEDS.
- AT4 filled literally (`--seeds ""`, then her two PPC plates, "@0=RB" and her three values) gives exit 1: "mr: seed 1 is empty: a stray comma? remove it, or give the seed's words". The clause's own `mr verify`, "with this command's `--seeds`", gives the same exit 1.
- The refusal's remedy, "give the seed's words", leads to seed B, which `address` refuses: "no given seed has its fingerprint … a wrong seed or a wrong passphrase?".
- `--seeds` with no value gives exit 2: "error: a value is required for '--seeds <seeds>...' but none was supplied".
- The same holds at the architect's PP: its only creator seed, A, has a passphrase (set id 793a036f56d01325, fp 0f395a67, re-measured).

The TRACE PPC leg passes only because it writes "`--seeds` left out", which the spec text does not say. The checklist's passphrase line and AT5 already handle this case:
- the checklist line gives the holder a form with no `--seeds`;
- AT5 says "leaving `--seeds "KIT_SEEDS"` out when no seed is given".

**Grade.** I. The tool fails closed, but the printed command, filled by its own rules, fails as printed (likelihood (2)). Only one ordinary condition is needed: a creator whose seeds all have a passphrase.

**Fix.** In §5d AT4 (L21620-21621) and WORDING B2-W6, replace "leaving `--seeds "KIT_SEEDS"` out when this kit holds no seed" with:

> leaving `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below)

Then:
- re-quote TRACE `p13s_at4_text` and `p13s_at4_seedless_runs`;
- add a RED to `p13s_at4_passphrase_runs`' PPC leg: today's fill, `--seeds ""`, gives exit 1, "mr: seed 1 is empty: a stray comma? remove it, or give the seed's words";
- Build impact (4) is unchanged, since `at4` prints the spec text.

### I-2 [fold r2] *Tests that change* misses two tests that fail once the passphrase clause prints on every AT4 line

**Location.** SPEC §12 *Tests that change*, Item 4 (L34530-34535): "`fj1_add_at4_text` and … `fj1_succ_at4_at5` …; nothing else changed". Fold r2 placed the clause "printed whole on every AT4 line, with or without a hot seat" (L21677-21679). That clause holds "(for the hot seat in place of "HOT_RECORD")".

**Failure, measured.** The clause was patched into `chain_text::at4`, and the whole CLI suite (3,067 tests) was run. Five tests fail: the three red by design, plus these two, neither of which §12 lists:
- `fj1_add`'s `fj1_add_at4_runs`. At L683 its `lacks(&l0, "HOT_RECORD")` is on HN1's shape-0 line, a shape without the hot seat.
- `fj1_add`'s `fj1_add_hot_parent_seat_unused`. At L847, `lacks(&at4_line(&ah, None), "HOT_RECORD")`.

Both fail at `fj1_common/mod.rs:894` (`lacks`). Sonnet meets two red tests that the spec says do not change, and must decide how to edit them.

**Fix.** In §12 *Tests that change*, Item 4, replace "; nothing else changed." with:

> ; and `fj1_add`'s `fj1_add_at4_runs` and `fj1_add_hot_parent_seat_unused`, whose `lacks(…, "HOT_RECORD")` on a line of a shape without the hot seat (HN1's shape 0; AH) meets the passphrase clause's "in place of "HOT_RECORD"": each such `lacks(X, "HOT_RECORD")` becomes `lacks(X, "\"HOT_RECORD\" ")` and `lacks(X, "HOT_RECORD the ")` (the command's placeholder and its clause, which that line does not print); nothing else changed.

This was measured: with the clause printed and those two edits, all 35 `fj1_add` tests pass.

Alternative: print "(for the hot seat in place of "HOT_RECORD")" only where the line prints "HOT_RECORD". That changes text the architect fixed, so the test edit is preferred.

### I-3 [author] *Tests that change* misses three more tests (items 5 and 9), one of them a hash guard that Build impact (5) says does not change

**Location.**
- SPEC §12 *Tests that change*, Item 5 (L34536-34546).
- Build impact (5) (L34630-34645): "no guard or snapshot test's code changes".
- Item 9 (L34562-34569) and Build impact (9) (L34668-34672).

**Failure, measured.** Each item's text was simulated alone and with the others, then the whole workspace suite was run (4,304 tests). Every other failure is a listed test. These three are not listed:

(a) **`fj3_kits`' `fj3_kit_outputs_gain_only_j3_lines`** fails with item 5 alone: "run/n: differs from the base by more than the J3 lines that end its kits' notes" (SHA-256 030ce3e1… ≠ a90132c1…).
- Its base, `tests/fj3_base/kits.json`, holds a SHA-256 of each golden kit-notes output, not their text. So it cannot be "edited in place" as Build impact (5) does for `runs.json` and the snapshots.
- The fix is a recapture (`FJ3_CAPTURE`, `fj3_capture_kit_base`, as W-14 stage 1's §11.1 did) or a put-back step in the guard's code (as its `g_unstage1` does).
- Build impact (5) forbids the second option ("no guard or snapshot test's code changes") and is silent on the first.
- Items 1 and 12 alone leave this test passing.

(b) **`fj1_kits`' `fj1_kit_helper_at53_runs`** fails with item 5 alone: `assert_eq!(at53s, vec![at53_helper("testnet")])`.
- `at53_helper` (fj1_kits.rs L108) is the file's second AT53 literal, the helper form.
- §12 names only the file's `at53` helper.

(c) **`fi10_pointer`'s `fi_every_printed_pointer_names_a_section`** fails with item 9 when the new remedy writes its pointer as a literal: "`procedure_pointer` and `SEAT_KEY_POINTER` only", left 4, right 2.
- The test counts the source lines holding "in `mr --help`".
- Item 9's text holds 'see "If a seat's key is in doubt" in `mr --help`', which is `error::SEAT_KEY_POINTER` (error.rs L13) word for word.
- Build impact (9) says only "the remedy is §7 `upgrade`'s new text".

**Grade.** I: three undecided points that Sonnet meets as red tests the spec says do not change. One, (a), is a guard whose only code fix Build impact (5) rules out.

**Fix.**

In §12 *Tests that change*, Item 5, after "`fj1_kit_upgrade_room_lines` (through the file's own `at53` helper, which takes the new text)", add:

> and `fj1_kit_helper_at53_runs` (through the file's `at53_helper`, which takes the same two replacements); `fj3_kits`' `fj3_kit_outputs_gain_only_j3_lines`, whose base `tests/fj3_base/kits.json` holds hashes: before the hash, each AT53 line of an output is put back to the base's text (the text `chain_text::at53` printed at `3b84e918`, helper form included), as `g_unstage1` puts back stage 1's lines; `kits.json` is not recaptured

In Build impact (5), replace "and no guard or snapshot test's code changes" with:

> and no guard or snapshot test's code changes but `fj3_kit_outputs_gain_only_j3_lines`' put-back step (*Tests that change*)

In Build impact (9), after "the remedy is §7 `upgrade`'s new text", add:

> , its pointer formatted from `error::SEAT_KEY_POINTER`, never written as a literal (`fi_every_printed_pointer_names_a_section` counts the sources that write "in `mr --help`")

## Minor

- **M-1 [fold r2] (fold r2 note (a)) "which must say "verify: passed"" against verify's caveat.**
  - Measured in CO, CO2 and HNQ1. The run exits 0 and says "verify: passed, but seat @0 is only filled: nothing on this card ties its key to this wallet; compare its seat check with its holder's, and give your kit notes' `--seat-check` value for it, … or on its device record's line …".
  - The output does say "verify: passed", and its own advice (the value on the device record's line) is the clause's next step. Nothing fails as printed.
  - A holder can still read "nothing on this card ties its key" against the clause's "where a record's passphrase is checked" as "the passphrase was not checked", and stop. That fails closed, with no wrong result.
  - Fix, if wanted: "which must exit 0 with a line beginning "verify: passed" (its ", but seat … is only filled: …" is expected here: the card checks the record's fingerprint, and the value this run prints ties its key)".
- **M-2 [fold r2] "if it is not among them, take no address here with that seed" at a seat that no shape of the new card uses.**
  - Measured: CC is N with B, C and F and `--passphrase 2=pp-test` on C (seat @1). CCA is its addendum `wsh(multi(2,@0,@2))`, whose Fingerprints TLV is `[8d8cd58a, none, c022b94b]`, so <FP_SEATS> is "@0 and @2".
  - Read literally, the clause stops for C at @1, though shape 0 needs no C.
  - The natural reading takes the address without C: AT4 with `--seeds "<B>" "<F>"` gives exit 0, `tb1qwq3ttc…57zs`.
  - Giving the @1 record anyway is refused: "mr: `@1=record 1` differs from the seating rule, which seats nothing there: …", exit 1.
  - It fails closed in every reading, and no printed command fails. It is ordinary, so it is Minor under the usual grades, not under the likelihood clause.
  - Fix, if wanted: "for each seat with that seed's letter that a shape of this card uses".
- **M-3 [fold r2] The stop on a card without fingerprints is avoidable (owner rule (ii)).** Measured below. The stop fails closed with a named reason, as the owner's rule allows, and no printed command fails, so it is graded Minor.
  - A stored value exists in the creator's own kit on every such card, so a route could replace the stop.
  - It matters most in a creator-only set, where nobody can take an address on that card until the route exists.
  - A passphrase prompt alone (`mr-m11-passphrase-prompt`) checks nothing on such a card.

## Fold r2's notes, graded

- **(a)** M-1.
- **(b) Not a finding.** Re-measured, HNQ1 shape 0's step (1) without the hot record gives exit 1, "mr: seat @2, letter N: no seed and no plate given: the hot seat is child 24/3 of seed B: …", with no "(record 2 at its path confirms …)" because no record 2 is given. TRACE quotes the measured text, and the measured value wins.
- **(c) Faithful to the architect's "Rules for the build".**
  - The NPP/APP removal leaves no reference; only the row's history mention "former APP … legs" remains.
  - The placement "printed whole on every AT4 line" is right, but *Tests that change* was not updated for it (I-2).

## Owner rule (Brian 2026-10-28)

**(i) Every route in the artifact that takes a passphrase seed, or a record or plate made from one:**

| Route | Stored value it checks against | Measured |
|---|---|---|
| AT4 clause, seat in <FP_SEATS> (item 4) | the card's declared master fingerprint, checked in the clause's `mr verify` | RB′ is refused, "record 1 … carries fingerprint de385011, but the card declares 1b2d827a", exit 1; a wrong hot child's record is refused, "06fe1496 … declares 4646f254", exit 1. CO, CO2 and HNQ1 shapes 0 and 1 re-run as printed, each reaching TRACE's address, and the real `mk` runs each printed `mk encode` (exit 0). |
| AT4 clause, seat not in <FP_SEATS> | none on the card, so it stops with a named reason | stop (M-2, M-3) |
| Item 1, step (2) pointer to the checklist's passphrase line | the record's fingerprint against the declared one (with fingerprints). Without fingerprints, `verify` says "only filled" or "not confirmed", and no address is made (pre-existing line). | PP's line, "its holder runs `mr verify MR1_CARD … --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" …`", has no `--seeds` |
| Item 2, closed heir | the seat-key lines kept from `create`. `verify --seat-lines` takes no passphrase, so it fails closed. | n/a |
| Item 5, AT53 | kit plates, values and declared fingerprints. `verify` only, no address. | n/a |
| Item 7, KEY at a `00000000` seat | the required witness (§7 `upgrade`: "A witness is required … for any md1 with a seat its Pubkeys TLV does not key") | n/a |
| Item 9 | the witness | n/a |
| Item 11, a new hot child of seed <P> | nothing stored. `create` asks for the parent's passphrase a second time where nothing on the card checks it (pre-existing). | "mr: seed E's passphrase, typed a second time, differs from the one given: nothing on the card would catch it, and the hot child depends on it; give the passphrase again" |
| Item 12, re-mint | the kept records; the set id is unchanged | architect S7 |

No route in the artifact gives an address or a card from an unchecked passphrase. The no-fingerprint seat stops.

**(ii) Yes: such a value exists.** Measured on COn = CO + `--no-fingerprints` (set id 81424ee4d48435b5, digest 9e73e208e741e0d2) and COnA:
- **Kept device records.** COn's and COnA's stdout print "nothing on the card confirms seats @0, @1, @2: keep the device record of every seat with the creator's kit, and bring it to every `mr address` and `mr verify`, …". OHn prints the same for "seats @0, @2". That record was checked against seed plus passphrase when `create` took it.
- **Extra plate's label value.** COn's creator-only kit holds "extra plate, set 81424ee4d48435b5, seat @0, seed B, sc:0025-f3cf-7481-facb-aceb-dc08-1f97-9330". In OHn, Bob's kit holds the same `81424ee4d48435b5:@0=sc:0025-…`, while Alice's kit holds only @1's value.
- **The check works.**
  - The clause's `mr verify <COnA> --network testnet --card <COn> --seeds "<C>" "<F>" --keys "@0=<RB>" "@2=<F2r0>" --seat-check 81424ee4d48435b5:@0=sc:0025-…` gives exit 0, "record 1 → seat @0, sc:152b-f288-07eb-111a-2a23-ff71-4218-a928". The route then gives exit 1 with the `mk encode`, and finally exit 0, "address (receive, index 0, shape 0 (id f25a3090)): tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw".
  - With RB′ the same `verify` gives exit 1: "mr: seat @0: record 1 has sc:14d5-d4ba-234f-df5e-2b63-3955-45b6-3cd9, not `--seat-check` value 1: its key half differs, …".
  - Without the kept @2 record, that `verify` gives exit 1: "mr: seat @2 is not confirmed: …".
- **The route.** In place of the stop:
  > give as RECORD the device record this kit keeps for that seat, never a new export; or check a new export by giving that `mr verify` the seat's earlier value (`<set id>:@<i>=sc:…`, from an extra plate's label), together with the kept records of this kit's other seats.

  The stop itself is graded M-3.

## Mandatory checks

**1. Create-input table.** Flags were checked against `mr <verb> --help` at this build, `md 0.20.3` and `mk 0.13.0`. The batch adds no flag. "✓" means every flag exists and a run was measured.

| Item | Command printed or pointed to | Flags | Runs as printed? |
|---|---|---|---|
| 1 | `mr verify MR1_CARD --network --digest`; checklist lines; `mr verify MR1_CARD --network --keys …` | ✓ | ✓ (r2; Y's lines re-measured) |
| 2 | clause only; seat-key line `mr verify --network --seeds --seat-lines` | ✓ | ✓ |
| 3 | `mr verify MR1_CARD --network --digest` | ✓ | ✓ |
| 4 | `mr address <card> --network [--shape] --epoch --slot --index [--seeds] --keys … --seat-check [SET:]@I=sc:X --kits-updated --height --time --card …`; clause `mr verify <card> --network --card … --seeds --keys "@i=REC"`; the `mk encode` it prints | ✓ (a bare `@0=sc:X` is accepted in a run of two cards) | no: I-1, empty KIT_SEEDS; otherwise ✓ (CO, CO2, HNQ1 s0/s1) |
| 5 | `mr verify NEW_CARD --card … --network --seeds --keys …` | ✓ | ✓ (r1/r2 rows) |
| 6 | `md encode "TEMPLATE" --key --fingerprint … --network NETWORK` | ✓ md takes `mainnet\|testnet\|signet\|regtest` (default mainnet) | ✓; `main` is refused, exit 2 (re-measured) |
| 7 | `--keys @2=KEY`; `mk encode --origin-fingerprint 00000000 --policy-id-stub …` | ✓ | ✓ (probe c / r2) |
| 8 | `mr create … --network main\|signet\|testnet\|regtest --height --time` | ✓ | ✓ |
| 9, 10 | none (advice / words) | n/a | n/a |
| 11 | `mr create --supersedes … --replace @h --hot-child P:len --seeds … [--sibling …]` | ✓ | ✓ (r2) |
| 12 | re-mint with `--seat-map`, `--role` | ✓ | ✓ (r2) |

**2. Case table.** "✗" marks a finding.

| Item | Cases and their decided output |
|---|---|
| 1 | seed kit → its checklist line (creator, co-signer or open heir; closed heir: "each heir whose card is sealed or with an executor runs … `--seat-lines`", re-measured on N; passphrase holder: its line without `--seeds`) ✓. No-seed kit → seedless form ✓. Old plates out ✓. |
| 2 | open holder only → no clause; plus one closed heir → singular; plus two or more → plural, role order (simulated: "heirs carol and erin, whose cards are sealed or with an executor, check this seat instead …"); closed heirs only → seat-line form ✓ |
| 3 | addition ✓, successor ✓, <net> ✓ |
| 4 | no seed → `--seeds` out ✓<br>only passphrase seeds → ✗ I-1<br>declared seat → record route ✓<br>undeclared seat that a shape uses → stop ✓ (M-3)<br>undeclared seat that no shape uses → ambiguous stop (M-2)<br>hot parent without the hot ms1 plate → the hot seat's record, in both shapes ✓<br>kit holds `hot` → no record ✓<br>a line without a hot seat names "HOT_RECORD" → ✗ I-2 (tests) |
| 5 | current card ✓; move-marked lines ✓; "replaced by D" given or left out ✓; md1 never ✓ |
| 6 | NETWORK names ✓ (simulated: `fh_1_help_prints_the_procedure_word_for_word` passes with the spec's four lines) |
| 7 | zero plate ✓, zero record ✓, real fingerprint refused ✓ |
| 8 | coin 0 and coin 1 leads ✓; B2-MD1 `create`/`verify` split ✓ |
| 9 | key from `--keys`, searched → form 1, otherwise form 2; every key the md1's → unchanged ✓; pointer source ✗ I-3(c) |
| 10 | `literal_simplify` simulated: LB gives "path 1: 1 of {B, D}" (set id 250c031eef25829f); every existing row-paths pin is unchanged (whole suite) ✓ |
| 11 | no fingerprint or key at the hot seat → unkeepable; otherwise AT81 ✓ (`base = &all[0]` in `successor`) |
| 12 | one note for first and later cards ✓ |

**3. Advice lens.**
- Each new text was followed literally in the cases above.
- AT4's literal fill fails at a passphrase-only kit (I-1), and its stop over-reaches (M-2).
- Kits made before this batch carry the old AT53 and NOFP texts. v0.1 is unshipped, and the page is regenerated: `fold-i-clean-procedures.py --fold-j` changes the "For a co-signer" page only, in two hunks, with plain quotes (measured).

**4. Run what you print.**
- These rows pin text only, and each has a runs sibling:
  - `p13s_move_step2_text`, `p13s_seatmap_closed_heir_text`, `p13s_at4_text`, `p13s_at53_text`;
  - `p13s_upgrade_zero_key_text`, `p13s_create_coin_lead_text`, `p13s_hot_key_coin_text`, `p13s_hot_key_coin1_text`;
  - `p13s_at81_unkeepable_text`, `p13s_nofp_note_text`, `p13s_upgrade_witness_wrong_key_text` (which prints no command).
- Bookkeeping checked by script: TRACE has 32 B2 rows. `trace-runs-rows.txt` lists 29 "printed" and 2 "not printed". The 29 owed allowlist lines equal the 29 printed rows, which equal `mr-batch-2-runs-owed` (1)-(29).
- The literal-fill gap is I-1: the PPC leg leaves out `--seeds`, which the text does not say.
- Values re-measured: X, Y, YD, E, E2 and PP set ids and digests, and A's, SA's and S's <FP_SEATS> (`[0,3]`, `[0,1,2,3]`, `[0,1,2]`), all equal to the spec's.

**5. Deferred minors in touched text.** None is now C or I.
- `mr-batch-2-spec-r1-deferred-minors` and `-r2-`: fold r2 changed none of their cited text.
- `mr-fold-j1-spec-r2-deferred-minors` N-2 (`--seeds "KIT_SEEDS"` holding several values in one pair of quotes) is next to the text fold r2 changed. It stays Minor; the empty case is I-1.
- `mr-fold-j1-spec-r4-deferred-minors` r4 M-3 (a replaced seed in KIT_SEEDS) is refused with a working remedy, and the clause's `verify` inherits that. It stays Minor.
- `mr-fold-j1-r2-m1-o1-sentence`: fold r2's appended "in the passphrase clause's `mr verify` …" does not change the O1 sentence's truth. It stays Minor.

**6. External facts.**
- md 0.20.3 `--network` takes `mainnet, testnet, signet, regtest`, default `mainnet`; `main` is refused, exit 2.
- mk 0.13.0 `--origin-fingerprint` is exclusive with `--privacy-preserving`, and `--policy-id-stub` is repeatable.
- Core `getblockchaininfo` `blocks` and `mediantime` are as cited.
- The BIP-85 child 24/3 is as `create` prints it.
- All checked.

## Design concerns (ungraded)

- `mr-m11-passphrase-prompt` should take its check from the kept device record or seat value on a card without fingerprints, since a prompt alone proves nothing there.
- AT5 (unchanged here) mints a plate from a fresh export with no stored check on such a card.
