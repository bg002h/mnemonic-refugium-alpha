r1: 0C/1I/3M/0N

# mr-batch-3 spec, review r1 (spec PR 118, `spec/batch-3` at `800bf008`, base `dd7cf5c7`)

Reviewer: Opus, independent, 2026-10-28. Read-only on the worktree. Scope: `git diff dd7cf5c7..HEAD -- design/ scripts/` whole (spec §13 and the sections it names, E61, TRACE "mr-batch-3" (16 rows), FOLLOWUPS, WORDING_REVIEW, the three script lists), against architect `batch3-grade` (1), (3a), (4), (8) and `batch2-wd-r1` (5)-(7).

**Probes.** These ran on a detached scratch worktree at `800bf008` under `/scratch/cache/batch3-r1/`, with probe tests appended to `p13s_items.rs` and `pr54_build.rs`, and target `/scratch/cache/batch-3-spec-target`. The worktree was then removed with `git worktree remove --force` and the directory with `rm -r --`. I rebuilt `debug/mr` from the real worktree afterwards, and `mr --version` again prints `800bf008`. Nothing tracked was edited and nothing was committed.

**Verdict.** The six fixes are faithful to the architect texts. They are decided well enough for Sonnet to build, and the (3a) Critical is closed for any holder who follows the new AT5 text. One Important remains: AT4's last instruction now tells the creator to discard the kept device record that the new route depends on.

## Important

### I-1 [author] AT4's "keep none of these with this kit's seeds" now covers the kept device record, so the kept-record route works only once

- **Location.** Spec §5d AT4, L21674-21675: "…and run this command again until it prints the address; keep none of these with this kit's seeds once the addresses are taken, where H …".
  - This reads together with the new clause at L21656-21664 ("RECORD is instead the device record this kit keeps for that seat, never a new export, and "SEAT=RECORD" is added the same way, with its kept record, for every other seat …").
  - The same text is printed by `chain_text::at4` (Build impact 3).
  - It is pinned by TRACE `b3_at4_kept_record_text`, the span "a seed with a passphrase cannot be given here" … "once the addresses are taken,".
  - It is quoted as WORDING_REVIEW B3-W2.
- **Why it is new.** At `dd7cf5c7`, RECORD was always a new export, at a seat with a declared fingerprint. Item (4) makes RECORD, at a seat not among <FP_SEATS>, *the device record this kit keeps*. The sentence "keep none of these" is pre-existing and the architect's text left it unchanged. Read literally, it now tells the creator to stop keeping exactly that record.
  - The spec says nothing else about it. The only other rule on device records is COn's `--no-fingerprints` note (L17333): "keep the device record of every seat with the creator's kit, and bring it to every `mr address` and `mr verify`".
  - Grep finds no exception anywhere.
- **Failure scenario (measured route).** This is Alice's COnA kit: seed B with a passphrase, seeds C and F, card without fingerprints.
  1. She follows AT4 to the end. `mr verify` with `--keys "@0=<RB>" "@2=<F2r0>"` exits 0. `mr address` exits 1 and prints `mk encode`. With the plate, it exits 0: "address (receive, index 0, shape 0 (id f25a3090)): tb1qw3utdk…".
  2. The line then says to keep none of these with the kit's seeds. Read either way, the result is the same:
     - read as "discard", RB and F2r0 are gone;
     - read as "store away from the seeds", the kit no longer keeps them.
  3. Her next session runs the same AT4 line with "I the next unused index". It now reads "where this kit keeps no record of such a seat, take no address here with that seed". The addendum's shapes that use seat @0 are blocked again, which is exactly item (4)'s Important.
  4. AT5's new clause stops the same way: "take that record only from the device record this kit keeps …; where this kit keeps none, register no policy here with that seed".
  5. The stored check that the batch's Critical fix relies on is lost on the printed instruction. The text decides neither reading, so the holder must choose.
- **Grade I, not M.** The likelihood test's condition (3) fails. Its only unusual condition is `--no-fingerprints`, the architect's own grading of item (4). A passphrase seed, an addendum and a second address session or registration are ordinary. It is a missing case that re-blocks a creator-only set's addendum shapes.
- **Grade I, not C.** No wrong key is offered, because the text forbids a new export.
- **Fix text.** In §5d AT4 and `chain_text::at4`, replace
  "and run this command again until it prints the address; keep none of these with this kit's seeds once the addresses are taken, where H"
  with
  "and run this command again until it prints the address; once the addresses are taken, keep none of these with this kit's seeds except each device record this kit kept before this run: keep it as before, for the next `mr address`, `mr verify` and `mr member` run, where H".
- **Follow-on edits for the fold:**
  - §13 item (4) gains the case "the kept records stay kept";
  - `b3_at4_kept_record_text` pins "except each device record this kit kept before this run";
  - B3-W2 is updated;
  - *Tests that change*: `S2_AT4`, and the four `fj3_base/kits.json` hashes re-measured on the new text (their values in §13 are the old simulation's).

## Minor

- **M-1 [author] `b3_at4_kept_record_runs` does not run the route the text prints, and the text gives no `--seat-check` for a seat with no shape.**
  - The clause adds "SEAT=RECORD" "for every other seat not among them that this kit's seeds fill". At COnA that is @1 (seed C) as well as @2 (seed F), but the row gives only "@0=<RB>" and "@2=<F2r0>".
  - Measured with the literal route, `--keys "@0=<RB>" "@1=<K1>" "@2=<F2r0>"`, where K1 is `key('C', 1, 0)`, the record CO's `create` was given:
    - `mr verify` exits 0 and prints "record 2 → seat @1" with no `sc:`; its last line is "verify: passed, but seat @0 is only filled: …";
    - `mr address` with the @0 and @2 values exits 1 and prints @0's `mk encode`;
    - with the plate it exits 0, same address tb1qw3utdk….
  - "add `--seat-check SEAT=sc:X` for each such seat, X from that run's "record K → seat SEAT, sc:X" line" has no X for @1. Skipping it works.
  - This fails safe, and no printed command fails.
  - Fix text:
    - add "@1=<K1>" to the row's steps (1) to (3);
    - in AT4, after "line", add "(none for a seat whose line prints no seat check)".
- **M-2 [author] Run what you print: three item-(7) texts are pinned but their reruns are never followed to a pass.**
  - Text (b) in `address` and `member` (CO's odd form in `b3_rerun_tip_read_text`) has only a RED leg in `_read_runs`.
  - Text (d) in `member` has no GREEN leg: `b3_rerun_tip_coin_warning_runs` runs `address` and `current` only. Its quote is the `member --for-spend` sentence, which that row never runs.
  - Text (a) has no GREEN anywhere. It prints only beside another refusal (XK), so its rerun alone cannot pass.
  - No failure is known. Every flag exists (create-input table), and the like reruns pass in `create` (XO) and `address` (XM).
  - Fix text: add `member`'s COIN0 rerun (`--network main`, tip 972000/1793000000, exit 0) to `b3_rerun_tip_coin_warning_runs`, and requote that row to the (d) text.
- **M-3 [author] The (3a) fix does not reach kit notes printed before the build.**
  - AT5 lines already in kit notes keep the former route, a new export at any seat. `mr member` is unchanged (§13 item (3a)).
  - So following such a line with a mistyped passphrase still gives exit 0 and the wrong policy key: the Critical's reproduction, which is unchanged after the build.
  - Neither §13 nor E61 says those lines are stale.
  - Conditions, all needed:
    1. a kit printed by a pre-build `mr` (v0.1 is unshipped, so only signet test kits);
    2. a later card without fingerprints;
    3. a passphrase seed;
    4. a mistyped new export.
  - Fix text: in §13 item (3a) and E61 item 2, add "AT5 lines printed before this build are replaced by §5d's text: follow §5d, not a kit's older copy."

## Mandatory checks

### 1. Create-input table

The flags were read from `--help` of the built `mr` (`800bf008`) and `mk 0.13.0`. A "yes" means the flag exists today. No printed command lacks a required input, every flag exists, and the batch adds no flag.

| Printed command (where) | Flags it prints | Required by the verb | Exist |
|---|---|---|---|
| AT4 `mr address` (§5d) | `--network`, `--shape` (two or more shapes), `--epoch`, `--slot`, `--index`, `--seeds`, `--keys`, `--seat-check`, `--kits-updated`, `--height`, `--time`, `--card` | `--epoch`, `--slot`, `--index`, `--height`, `--time`, mr1 | yes, all |
| AT4 `mr verify` (§5d) | `--network`, `--card`, `--seeds`, `--keys` | none | yes; takes no tip |
| AT4 `--seat-check SEAT=sc:X` | a value without a set id, which names the positional card | – | yes (measured exit 0) |
| `mk encode` (printed by `address` and `member`) | `--xpub`, `--privacy-preserving`, `--origin-path`, `--policy-id-stub` (`--origin-fingerprint` on a seat with a fingerprint) | – | yes (mk 0.13.0) |
| AT5 `mr member` (§5d) | `--network`, `--shape`, `--epoch 0`, `--slot 0`, `--for-spend`, `--as policy`, `--height`, `--time`, `--seeds`, `--keys`, `--seat-check`, `--card` | `--epoch`, `--slot`, `--height`, `--time`, mr1 | yes (`--kits-updated` is not printed; it conflicts with `--for-spend`) |
| Item (5) remedy | advice only ("check `--keys`' `@i=` bindings, `--funded-address`, `--index` and that `--keys` holds…") | – | flags exist on `upgrade` |
| Item (6) `verify` rerun | `--network main` or signet, testnet, regtest; re-export `--hot-key` | – | yes; `verify` has no `--height`, so the bare form is right |
| Item (7) (a)-(d) reruns in `create`, `upgrade`, `address`, `member`, `current` | `--network` plus `--height` and `--time` | `current` also needs `--lead` (kept from the run) | yes, on all five |
| Item (7) bare forms in `verify`, `export`, `lost-or-stolen` | `--network` | – | yes. `export --epochs` refuses `--height` (exit 2), so bare is right there |

### 2. Case table

Every cell is decided; none is left for Sonnet.

- **Item (1)** (§13 (i)-(iv), §5d L21563, §7 L26503, both scoped to `verify`, `member` and `address`):
  - a value of C matching both halves at C's seat @i, where P's seat @i has the same number, letter and path and the same xpub: it ties. The seat line is "filled by plate <k>, tied by `--seat-check`", and the last line is "verify: passed".
  - another number, letter, path or key: no tie, today's refusal.
  - a key half or wallet half that differs: refused by its half before P's untied refusal.
  - a value naming no card given: warning, checks nothing.
  - an addendum: ties. A successor re-mints its extra plates, and a replaced seat takes a new letter, so there is no tie there.
  - `export`: unchanged.
  - `member --for-spend`: today exit 0 with the untied seat line on stderr (measured at COA); after the build, the tied line.
- **Item (3a)** (AT5):
  - passphrase seat among <FP_SEATS> (COA "@0 and @2"): today's export route, checked by fingerprint.
  - not among them, kit keeps the record (COnA "none"): the kept record, then a plate with the right key (tpubDCnNZtA1…).
  - not among them, a copy of the plate exists: the copy route, which comes first in the text.
  - not among them, none: "register no policy here".
  - the seat's own signer: cannot register until the prompt.
  - hot seat not among them: the same clause, printed whole, which fails closed.
- **Item (4)** (§13 list): among them, a new export; not among them with kept records, those records for every seat the kit fills (measured with @1 included, M-1); not among them without a record, the stop. **The kept record after the run is undecided: I-1.**
- **Item (5):** "bindings" and "no bindings" forms when `from_keys`; today's text otherwise. This matches `upgrade.rs` L920-L928.
- **Item (6):** `Some(0)` gives the mainnet text and every other value the test-network text. One call site, `hotrecord.rs:269`.
- **Item (7):**
  - five tip verbs, three bare verbs, the TLV refusal unchanged.
  - every call site was grepped: `coin_remedy` (seat.rs:786, seating.rs:4630, plates.rs:1651, create.rs:1166), `coin_rerun_alternative` (its 4 sites), `network_note` (seat.rs:616, seating.rs:3381), `Warning::CoinType` (`common::read_card`).
  - no other "rerun with `--network`" text exists outside these and the coin lead and `--hot-key` text, which already name the tip.
  - `upgrade` reaches `uprun::seat_keys`, not create's per-key hint, so "prints none of (a) to (c)" holds.

### 3. Advice lens

- **AT5 with a mistyped passphrase at COnA.** <FP_SEATS> is "none", so the clause sends the holder only to the kept RB, or to a copy of the plate. A new export, the only way to reach RB′'s key tpubDDaabg…, is forbidden. No wrong policy key can be offered by following the text.
  - Exceptions: a kit holding a pre-build copy of AT5 (M-3), and a kit that discarded its records after AT4 (I-1), where the run stops rather than going wrong.
- **AT4 at COnA**, walked step by step and measured: it passes, with I-1 at the last step and M-1.
- **Kits made before the batch:**
  - AT4's old line stops, which is safe;
  - AT5's old line keeps the Critical (M-3);
  - item (1) makes old extra-plate labels work.
- **Items (5), (6) and (7):** each remedy, followed, leads to a passing run in the rows (`_runs`), apart from M-2's gaps.

### 4. Run what you print

- **Rows that only pin text**, each paired with a `_runs` row that runs the command: `b3_at5_unchecked_text`, `b3_at4_kept_record_text`, `b3_verify_hot_key_coin_text`, `b3_rerun_tip_create_text`, `b3_rerun_tip_read_text`, `b3_rerun_tip_coin_warning_text`.
- **"Not printed":** `b3_upgrade_funded_unsearched_key_text` (advice only).
- **Gaps:** M-1 and M-2.
- Item (1)'s GREEN values are the architect's simulation. I did not re-simulate them: the code is the build's. Today's RED lines for item (1) match my probe: `member` hand-out exits 1 with the untied line, and `verify` ends "verify: passed, but seat @0 is only filled: …".

### 5. Deferred minors in touched text

None is now C or I.

- **`mr-batch-2-spec-r3-deferred-minors`:**
  - **M-1** is now reached on every kept-record run (measured last line "verify: passed, but seat @0 is only filled: …"). It stays M: the line begins "verify: passed", and the caveat's fallback, "the value `mr verify` … prints … on its device record's line", is the value AT4's next step adds.
  - **M-2** stays M. The architect reads the stop as blocking only shapes that use the seat, and here no shape does. On a card without fingerprints the new text takes the kept record instead, which is harmless (measured at COnA's @1).
- **`mr-batch-2-build-r1-deferred-minors`:**
  - **S1 M-2** (the `!= 00000000` filter is untested) now also feeds AT5 (Build impact 2). It stays M: a `00000000` seat listed by mistake would send the holder to a new export, which the seating rule refuses on its fingerprint. This is reasoned, not measured.
  - **S3 M-1** is closed by `b3_verify_hot_key_coin_runs`, which drives `verify`: confirmed.
- **Also checked, unaltered:** `mr-fold-j1-spec-r4` r4 M-3, `mr-fold-j1-build-stop9-x4-docstring-export-reason`, `mr-fold-j1-build-stop9-chain-checks-before-seating`, `mr-fh-r1-coin-only-pointer`, `mr-batch-3-grade-deferred-minors`.

### 6. External facts

- **BIP-39 / BIP-32:** a passphrase changes the seed, so the master key changes, and so does its fingerprint (the first 4 bytes of the master public key's HASH160). "Another key" is correct.
- **SLIP-44:** coin type 0′ is mainnet and 1′ is every test network.
- **BIP-44/49/84/86:** the purpose paths m/44′, m/49′, m/84′, m/86′ are correct.
- **Core:** `getblockchaininfo`'s `blocks` and `mediantime` are correct.
- **BIP-388:** a signer finds its own key by `[fingerprint/path]` origin, so a policy key without a master fingerprint cannot be registered as that signer's key. This is consistent with AT5's "that seat's own signer cannot register".
- **mk1:** the `mk encode` flags exist in mk 0.13.0.

## Measurements re-run for this review

- **COnA AT4 route.** Measured both without @1 (P2) and with @1 (P1). The outputs are quoted in I-1 and M-1. The address is identical to TRACE's.
- **CO and COA `member`.** The hand-out form, `--for-spend` and `--as policy`:
  - CO with XP0 and L: "seat @0: filled by plate 1, tied by `--seat-check`", exit 0;
  - COA chain run: hand-out exits 1 with the untied line, `--for-spend` exits 0 with the untied seat line, `verify` exits 0 and ends "verify: passed, but seat @0 is only filled".
- **COIN0 `export`.** On signet and on main, each with tip 323000: exit 0. On main it warns "tip height 323,000 is below this release's anchor height 840,000, which is impossible for a current tip". The range "epochs 0 … 0" is the same in all three runs, since the card has no epoch axis.
- **Code re-checks:** the toolkit at `origin/master` is `eddc20f7`, as Build impact (8) says. `fold_j_pages.in` and `root_procedures.in` hold none of the changed texts.

## Design concerns (ungraded, one line each)

- B3-MD1 (a) keeps `export` bare: its bare rerun with the run's own tip exits 0 with an "impossible tip" warning, and the default scan's e_hi comes from that tip (COIN0 has no epoch axis, so this was not measured on an axis card).
- <FP_SEATS> reads only the new card's Fingerprints TLV, so a seat the chain's parent card fingerprints, or that the card keys by xpub, is told "nothing checks a new export's passphrase" (over-restrictive, fails closed; not measured).
