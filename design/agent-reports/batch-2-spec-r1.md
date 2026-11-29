r1: 0C/4I/4M/3N

# mr-batch-2 spec, review r1 (Opus): mr PR #115

Reviewer: Opus, independent adversarial review, brief `coordinator/briefs/batch-2-spec-r1.md`.
Read-only on `spec/batch-2` at `3f2c8c27` (base `3b84e918`). `git diff --stat 3b84e918..3f2c8c27 -- crates/ ci/ Cargo.toml Cargo.lock vendor/` is empty, so every run below measures the base's code.
Probes: a scratch test file in my own detached worktree `/scratch/cache/batch2-r1/wt` (target `/scratch/cache/batch2-r1/target`), built on the repo's fixtures (`fj1_common`, `m13a_common`, `root_fixtures`). Both were removed (`git worktree remove --force`, then `rm -r --`). Nothing tracked was edited and nothing was committed.

Re-run here: `trace-quote-check.py` gives 0 new / 193 allowlisted / 0 stale / 0 unparsed, and `trace-runs-check.py` 0 new / 625 allowlisted / 0 stale / 0 unparsed. The `fold-i-clean-procedures.py --fold-j` regeneration changes only "For a co-signer", in 2 hunks.

## Important

### I-1 [author] AT53's card exception is keyed on a label `mr` does not always print, and B2-MD2's parenthetical contradicts it

**Location.** SPEC §5d AT53, L21947-21951 and L21955-21956, plus the page copy at L22048-22057; §12 B2-MD2; errata E60 item 5; TRACE `p13s_at53_text` and `p13s_at53_after_move_runs`.

**The rule.** "every mr1 card in this kit as `--card` except one a move marked "old …: keep until …" (…; one marked "old set …, replaced by …" is this set's, and is given)". The plates take the same exception.

**Failure (a): a move on new rounds.** This is the move §4 r18 I1 defines ("a new round r for every seat"), and the move it produces leaves no card label.
- Measured: N, then a new set MR with `--round @0=1 @1=1 @2=1`, keys at round 1 and `--sibling N`.
- `create` prints no order of a move. It prints only "set 90ecb16b70a1bf19 given on other origin paths. If you are moving from it, follow the order of a move: engrave, then every kit with `verify --digest` and `verify --keys`, then sweep, then keep its card, its plates and its extra plates until `mr export` on it finds nothing".
- Beside that it prints "…mark the old ones 'old set 90ecb16b70a1bf19' while the old card stays", which marks the kit lines only.
- So N's card carries no "old …: keep until …", and AT53 includes it.
- MRA, an addendum of MR, at Carol's kit:
  - `--card MR` alone: exit 0, "verify: passed".
  - `--card N --card MR`: exit 1, "mr: card f79525197a3787c2 names no card given: it is not a later card of this set; ask the sender".
  - N's plates added to the MR-only run: exit 0. They sit at other paths and are ignored, so the plate half is harmless here.

**Failure (b): a move from a chain.** Following the page `a-new-set-when-letters-run-out` ("one `--sibling` for every card of this set, retired cards included") marks a predecessor twice.
- Measured: N, then S (successor, AT14 labels N "old set 90ecb16b70a1bf19, replaced by 82436f12287f5fb4: …"), then M2 with `--sibling N --sibling S` and new seeds at round 0.
- `create` prints "the order of a move from set 90ecb16b70a1bf19" and "… from set 39bfa5f7e710d3fb". Each step (4) marks its card "old set <id>: keep until `mr export` on it finds nothing".
- N therefore carries both labels. The exception leaves it out, and the parenthetical says it "is this set's, and is given". Given, it fails:
  - M2A at Carol's kit, `--card M2` with her M2 plates @0 and @1, her M2A plate @3 and her values: exit 0.
  - The same plus `--card N`: exit 1, "mr: card f79525197a3787c2 names no card given: …".

**Grade.** The tool fails closed, but a printed command fails as printed, so likelihood (2) fails and the grade is I. Each path is ordinary: (a) is §4's own move, and (b) is the letters-run-out page, whose sets have successors by construction.

**Fix.** Key the exception on the kit lines, which both move prints mark. In §5d AT53, replace "except one a move marked \"old …: keep until …\" (a set this one replaced; §4's order of a move keeps it; one marked \"old set …, replaced by …\" is this set's, and is given)" with:

> except each card whose set id and digest lines in this kit a move marked 'old set <set id>' (§4: a set this one replaced, whatever label the card itself carries; a card whose lines only a successor marked, "old set …, replaced by …", is this set's, and is given)

Replace "THEIR_KIT_MK1_PLATES this kit's mk1 plates, except those a move marked \"old …: keep until …\"," with "THEIR_KIT_MK1_PLATES this kit's mk1 plates, except those kept with such a card,". Make the same two edits on the page. Re-word B2-MD2 and E60 item 5 to match.

Add two runs to `p13s_at53_after_move_runs`. Both were measured above:
- MR → MRA at Carol's kit: `--card MR` gives exit 0. RED: `--card N --card MR` gives exit 1, "names no card given".
- N → S → M2 (`--sibling N --sibling S`) → M2A at Carol's kit: `--card M2` gives exit 0. RED: plus `--card N` gives exit 1.

### I-2 [author] AT4's passphrase clause names a source that does not exist in an owner and sealed-heir set, and leaves out the helper's kit that does hold the plate

**Location.** SPEC §5d AT4, L21617-21620: "both copied from the kit of a co-signer or an open heir that does not hold that seed". It is also in E60 item 4 and TRACE `p13s_at4_passphrase_runs`. This is the architect's S4 row 4 text verbatim; the architect measured PP only, which has a co-signer and an open heir.

**Failure.** Measured on an owner and heir set: `alice=creator:B` with `--passphrase 1=pp-test` and `bob=heir:C` sealed, then its addendum OHA.
- @0's plate and value are only in Bob's sealed kit: bag "mk1 plates: seat @0", and the bag sheet's `562e13a6600b28c9:@0=…`. Alice's kit holds neither, and no co-signer or open heir exists. The clause gives AT4's reader, the creator, nothing to copy.
- Every literal fill is refused, exit 1:
  - `--seeds B`: "seat @0, letter B: no given seed has its fingerprint; … not the card's 1b2d827a".
  - The device record `@0=[1b2d827a/…]`: "seat @0, letter B: no seed and no plate given (record 1 at its path confirms a seat a seed fills, and never supplies its key here)".
- With `dave=helper` and `--heir-card bob=executor:dave`, Dave's kit holds @0's plate and value, but the clause leaves helpers out.

**What runs (measured).**
- The plate minted from OHA's own "if new to this set, mk1 plate for seat @0" line, plus Bob's bag-sheet value from OHA's print, plus Alice's @1 plate and values, plus `--card OH`: exit 0, `tb1quu27lddy362zh5v9ztk7slsd74x9ftahaurf49vw9rhuk53aa03s7whfh2`.
- With Dave's @0 plate and value: exit 0, the same address.

**Grade.** The command cannot be filled as printed, so it fails as printed: I. The conditions are ordinary: a passphrase on the creator's seed (ordinary per the architect), the owner-heir topology (a preset) and an addendum.

**Fix.** Replace "both copied from the kit of a co-signer or an open heir that does not hold that seed," with:

> both copied from another kit that holds them and not that seed (a co-signer's, an open heir's, a helper's or an executor's) or, where only sealed or executor-mode heirs' kits hold them, from this run's print: the plate the "mk1 plate for seat @<i>" line mints and the value that heir's bag sheet gives,

Add two rows to `p13s_at4_passphrase_runs`, with the outputs measured above: owner and sealed heir (exit 0, that address), and owner, executor heir and helper (exit 0).

### I-3 [author] B2-MD1's `create` form prints a rerun that fails whenever it is printed, and its coin-1 form has no row

**Location.** SPEC §5c (d), L18984-18995; §12 B2-MD1; TRACE `p13s_hot_key_coin_text` and `p13s_hot_key_coin_runs`.

**Failure.** The key-path check runs before check (d). Measured on the HK builder (owner-heir, `--hot @0`):
- Every key at coin 0 on a testnet run (the `--keys @1` record and all five `--hot-key` records) gives exit 1 with the coin lead "every key is at its seat's path on mainnet: …". The hot-key text never prints.
- So the hot-key text prints only when every `--keys` key is at the run's coin (HK: exit 1, the record-1 text).
- Its first branch, "if this card is for mainnet, rerun with `--network main` and a mainnet tip in `--height` and `--time`", followed on HK's records with tip 900000/1749571767, gives exit 1: "mr: every key is at its seat's path on a test network: rerun with … seat @1: record 1 is at m/270028'/1'/33', not at this seat's path m/270028'/0'/33'; …".
- The branch therefore fails as printed in every state that prints it. Probe c's 5b' saw the same loop, and the author's report notes it.
- What runs: every key exported again at coin 0, with `--network main` and the mainnet tip, gives exit 0 (set id b8fbd1a37af18f36).
- The coin-1 form prints on a mainnet run with the hot-key records at coin 1 and @1 at coin 0 (measured: exit 1, today's text). No row pins or runs it.

**Fix.** In §5c (d), make `create`'s part after "this record's path" read:

> on mainnet: export this record again at <path′>, since this run's other keys are at their paths on <the run's network>; if this card is for mainnet, export every key again on mainnet and rerun with `--network main` and a mainnet tip in `--height` and `--time`

Give the coin-1 form the same shape. Update B2-MD1 (a) and B2-W13/W14 to match.

Rows:
- `p13s_hot_key_coin_runs` also runs the second branch: HK with every key at coin 0 (`record_of(…, Network::Main)`), `--network main`, mainnet tip, exit 0.
- Add `p13s_hot_key_coin1_text`: the HK builder on `--network main` with the mainnet tip, `--keys @1` at m/270028'/0'/33' and the five hot-key records at coin 1; exit 1 with the new coin-1 form. Its runs: the record exported again at <path′> gives exit 0; all keys at coin 1 on testnet gives exit 0 (measured).

### I-4 [author] Build points left for Sonnet to decide: B2-MD1's mechanism, two unlisted tests that pin item 1's old text, and item 10's codec checks

**(a) B2-MD1's mechanism is open.** Build impact (8) and *Tests that change* (L34454) say "if the build gives `hotrecord`'s check a parameter". `hotrecord::check_paths` is called from `app/create/hotrun.rs:830`, `app/verify/parentage.rs:265`, `mr-codec/tests/pr51_build.rs:82` (`pr51_check_d_two_records_one_path_refused`) and three rows of `jf8_pr64_codec.rs` (L252, L265, L280: `…_testnet_record_on_a_mainnet_run_is_named_so`, `…_mainnet_record_on_a_test_network_run_names_mainnet`, `…_a_path_no_network_uses_keeps_the_plain_text`). The spec names "two" of these rows and not pr51's.

Fix: "`hotrecord::check_paths` gains a last parameter `create: bool`. `app/create/hotrun.rs` passes `true` and `app/verify/parentage.rs` passes `false`. *Tests that change*, item 8: `jf8_pr64_codec.rs`' three `jf8_pr64_14_*` rows and `pr51_build.rs`' `pr51_check_d_two_records_one_path_refused` pass `false`, with the call changed only."

**(b) Two tests that pin item 1's old step (2) are unlisted.** Both `has` "and run `mr verify MR1_CARD --network testnet --digest {digest}` and `mr verify MR1_CARD --network testnet --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at each kit, …", which the new step no longer prints:
- `jf8_pr64.rs`' `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values` (L2121). Its TRACE quote is in this PR's allowlist.
- `jf_items.rs`' `jf9_verify_commands_name_card` (L3002).

Fix: add both to *Tests that change* item 1, "the `has` text rewritten to the new step (2) from "and at each kit run" to "the kit's new notes give", <net> testnet and <digest> filled".

**(c) Item 10's codec checks have no home and no API.** TRACE `p13s_row_paths_literal_one` asks "codec: a path `thresh(2, A, 1)` reads "A alone", `or(1, A)` reads "anyone", `0` reads "nobody"". Every row is in the CLI file, but `row_paths_line` takes an `Evaluator`, and `count_words` and the new `literal_simplify` are private. No valid template yields `or(1, A)` or `0` as a path. A top-level `or` is flattened into two paths, so the `or(1, A)` case is also ambiguous.

Fix:
- Build impact (10): "`handout.rs` gains `pub fn row_path_words(c: crate::paths::Count, letters: &[u8], tip: Tip) -> String`, for one path: `literal_simplify`, then "<L> alone" for a `Count::Key`, "anyone" for `Count::Const(true)`, otherwise `count_words`. `row_paths_line` calls it per path."
- TRACE: the codec checks go in a new `crates/mr-codec/tests/b2_row_paths.rs`, on hand-built Counts as `b1_summary.rs` does:
  - `Thresh{k: 2, subs: [Key(0), Const(true)]}` reads "B alone";
  - `And([Or([Const(true), Key(1)]), Key(0)])` reads "B alone";
  - `Or([Const(true), Key(0)])` reads "anyone";
  - `Const(false)` reads "nobody".
  - Letters are B and D.

**Grade.** Each is an undecided point an implementer must decide (brief: I). Each fails closed: the suite or the compiler stops the build.

## Minor

- **M-1 [author] Build impact (6), L34535-34536: "five changed lines" is wrong.** §5c step 3's hunk replaces two lines with four (`-19456,2 +19519,4`). Fix: "replaces the two lines from "TEMPLATE the template" to "without `m/`" with the spec's four (L19519-L19522)". The word-for-word test catches any slip.
- **M-2 [author] Build impact (5), L34527: "9 in `runs.json`" counts file lines, not AT53 texts.** `fj2_base/runs.json` holds AT53 13 times in 9 stdout strings: `j2c` and `rb` 3 each, the rest 1. Fix: "13 in `runs.json` (in 9 runs' stdout; `j2c` and `rb` hold 3 each), every occurrence replaced". `fj2_root_outputs_gain_only_j2_lines` catches a replace-once.
- **M-3 [author] TRACE `p13s_seatmap_closed_heir_runs`: wrong source for Carol's command.** It takes her command from "the seat-key check her kit notes give". Measured on E and its testnet twin: her kit notes print only "seat key: …" lines and no command. The command is the closing checklist's line "each heir whose card is sealed or with an executor runs `mr verify --network <net> --seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` at their kit". Fix: take it from that line, with THEIR_KIT_SEAT_LINES a file of her kit's "seat key:" lines. The row already writes the command out, so this fails closed.
- **M-4 [pre-existing] Noticed (i), r4 M-9's original case, graded.** A kit holding another set's mr1 card that no move left (for example a `--bundle-card` history card) still meets AT53's not-linked refusal. It is Minor under the likelihood test:
  - It fails closed (exit 1, the refusal names the card, "ask the sender").
  - It needs (a) a run given another set's card as history and (b) the holder storing that card in this set's kit. No printed text tells a holder to do that: the re-mint note asks only to write the inputs down.
  - The move-left card, the case printed texts do produce, is I-1.

## Nit

- **N-1 [pre-existing] Noticed (ii), measured here.** N, then S; Alice's kit; `verify S --card N --seeds B` with S's @2 plate, N's @1 plate, N's replaced F @2 plate and her values: exit 0, no warning.
  - It is not silent: stdout adds "seat @2 (letter F): replaced on card 82436f12287f5fb4; your seed still spends card f79525197a3787c2's funds until they are swept: keep it". The plate's absence removes that line, and also removes the "checks nothing" warnings for N's @2 value.
  - No wrong binding, since the plate is the old card's own key. Without S's @2 plate the run is refused, exit 1, "seat @2, letter H: no seed and no plate given". Another wallet's @2 plate is refused by the value.
  - Only the wording "your seed" for a plate is off.
- **N-2 [author] TRACE `p13s_seatmap_closed_heir_text`: the control "X (no closed heir) prints no such clause" is vacuous.** X is made with `--seeds` and prints no "seat map unverified" line at all. E's seat 1 and seat 2 lines are the real controls.
- **N-3 [author] FOLLOWUPS bookkeeping.** `mr-r262-deferred-minors` M-6 is resolved by item 2's text (its suggested antecedent is the new text). `mr-fold-j1-plan-r1-deferred-minors` edits-r M-4 (AT81 on HSP offers both refused routes) is item 11. Neither line is marked.

## Mandatory checks

**1. Create-input table.** Flags were checked against `mr <verb> --help` at the build, `md 0.20.3` and `mk` (ci-tools). The batch adds no flag. Every required input is present: `address` needs `<mr1> --epoch --slot --index --height --time` and AT4 gives all of them.

| Text | Command | Flags (all exist today) | Result |
|---|---|---|---|
| 1, 3 | `mr verify MR1_CARD --network <net> --digest <d>` | `[mr1]…`, `--network`, `--digest` | runs (probe a, probe b) |
| 1 (pointer) | checklist: creator `… --set-id --seeds --keys`; co-signer `… --seeds --keys`; closed heir `mr verify --network --seeds --seat-lines`; executor `… --keys` | all exist; `--seat-lines` takes a file or the text | runs (measured: creator exit 0 "passed, but … only filled"; co-signer exit 0) |
| 1 | `mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` | ✓ | runs at a helper (probe a) |
| 2 | unchanged command plus a pointer | ✓ | ✓ |
| 4 | `mr address <card> --network --shape --epoch E --slot S --index I [--seeds] [--keys] KIT_SEAT_CHECKS --kits-updated <d> --height H --time T --card …` | ✓; `address` has no `--passphrase` (true) | runs; I-2's case does not |
| 5 | `mr verify NEW_CARD --card MR1_CARD --network --seeds --keys …` | ✓ | runs; I-1's two cases do not |
| 6 | `md encode "TEMPLATE" --key --fingerprint --network NETWORK`; `md descriptor … --network NETWORK` | md accepts `mainnet\|testnet\|signet\|regtest` (help: `[possible values: …]`, default mainnet); `main` gives exit 2 | ✓ |
| 7 | `mr upgrade … --keys @2=KEY`; plate via `mk encode --origin-fingerprint 00000000` | ✓ (mk also has `--from-md1`) | ✓ (probe c) |
| 8 | rerun `mr create … --network main\|signet\|testnet\|regtest --height --time` | ✓ | the coin lead runs; the B2-MD1 first branch does not (I-3) |
| 11 | `mr create --supersedes … --replace @h --hot-child P:len --seeds … [--sibling …]` | ✓ | ✓ (probe b) |
| 12 | re-mint with `--seat-map` and `--role`; later cards `--addendum-to` / `--supersedes` the new cards | ✓ | ✓ (probe b) |

**2. Case table.** An ✗ is a finding.

| Item | Cases and output |
|---|---|
| 1 | seed kit → checklist line: creator ✓, co-signer or open heir ✓, sealed or executor heir (seat-lines) ✓; no-seed kit (executor, helper) → seedless form ✓; old set's plates out ✓ |
| 2 | open holder only → no clause ✓; open holder plus one closed heir → singular ✓; plus two or more → plural, `--role` order ✓; closed heirs only → seat-lines form, no clause ✓; after "; on this card …" and the 00000000 gloss ✓ |
| 3 | addition ✓, successor ✓, `<net>` the run's ✓ |
| 4 | no seed → `--seeds` out ✓; no plate and no record → `--keys` out ✓; passphrase seed with a co-signer or open heir ✓; owner and sealed heirs only ✗ (I-2); helper or executor holds them ✗ (I-2) |
| 5 | current card ✓; successor's predecessor ✓ (B2-MD2, probe b run 8); same-path move ✓; new-rounds move ✗ (I-1a); chain then move ✗ (I-1b); md1 never ✓ |
| 6 | the four md names ✓ |
| 7 | zero plate ✓, zero record ✓, real-fingerprint plate refused ✓ |
| 8 | coin 0 and coin 1 leads ✓; mixed keys → per-key hint unchanged ✓; B2-MD1 coin 0 ✗ and coin 1 ✗ (I-3) |
| 9 | `record `/`plate ` label: searched or no-swap → form 1, unsearched → form 2 ✓; md1 or hot keys only → unchanged ✓; Funded unchanged ✓ |
| 10 | Key → "alone", Const(true) → "anyone", Const(false) → "nobody", `open` lock kept ✓; how it is tested ✗ (I-4c) |
| 11 | fingerprint None or 00000000 and no key → unkeepable; real fingerprint or a key → AT81 ✓ |
| 12 | one text for the first and later cards ✓ |

**3. Advice lens.** Each new text was followed literally in every case it reaches; the failures are I-1, I-2 and I-3. Kits made before this batch print the old texts. v0.1 is unshipped and test seeds are signet only, so no funded kit holds them, and `mr procedure for-a-co-signer` is regenerated.

**4. Run what you print.** Rows that only pin a text: `p13s_seatmap_closed_heir_text`, `p13s_at53_text`, `p13s_upgrade_zero_key_text`, `p13s_create_coin_lead_text`, `p13s_hot_key_coin_text`, `p13s_at81_unkeepable_text`, `p13s_nofp_note_text` and `p13s_upgrade_witness_wrong_key_text`.
- Each has a paired runs row, and `mr-batch-2-runs-owed` covers all 24 printed rows.
- `p13s_upgrade_witness_wrong_key_text` prints no command and is correctly unlisted.
- Unrun printed commands: B2-MD1's rerun branch and its coin-1 form (I-3).

**5. Deferred minors in touched text.** None of these is now C or I:
- r4 M-3, AT4's KIT_SEEDS with a replaced seed. Re-measured: Carol's S fill with seeds H and the replaced F, `--card N`, gives exit 0.
- r6 M-3 (AT10 fails closed); r5 N-2 (unchanged); `mr-jf8-cd-deferred-minors` ST-C13 and R8-9.
- r275 Notes 3, 4 and 7; r276 Notes 4 and 5; r277 Notes 1, 5 (fixed since) and 6. The NETWORK gloss changes none of them, and each fails closed.
- r262 M-6 is resolved (N-3).

**6. External facts.**
- md 0.20.3's network names: mainnet, testnet, signet, regtest.
- `mk encode --origin-fingerprint`.
- `[00000000/<path>]XPUB` accepted by `upgrade` (probe c).
- Core's `blocks` and `mediantime` (unchanged text).
- All checked.

## The author's flagged decisions

| Decision | Grade |
|---|---|
| Numbering | The only reading (S7 fixes 11 and 12). |
| LB, YA, SA2 | Forced by measurement and fully specified. |
| Alice's "verify: passed" | Correct per probe a. |
| AT53 outputs edited in place | Decided, but the count is wrong (M-2). |
| The four new names | Decided. |
| Tests that change | Incomplete (I-4b, I-4a). |
| New texts not run | Three of them fail when run (I-1, I-2, I-3). |

## Design note (ungraded)

AT5 (`mr member … --seeds "KIT_SEEDS"`) at the kit of a passphrase seed has the same gap as AT4 before this batch, and the architect put it out of scope. It would want the same clause in the next batch.
