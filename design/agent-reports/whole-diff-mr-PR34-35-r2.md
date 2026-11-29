# Whole-diff review r2: spec PR 34 + PR 35 build (`pr3435-build`)

Reviewer: independent adversarial re-review, round 2 (read-only).
Scope:
- `06392412c`, the I-1 fold.
- `ea2e6375b`, the merge of the JF4 Minors batch P1 (`cea5af4`,
  `0450be8`, `bddaf34`, `bc1812c`).
- The merge resolution, read with `git show --remerge-diff ea2e6375b`.
- What our side gained: `git diff 06392412c ea2e6375b`.
- What the batch lost: `git diff bc1812c68 ea2e6375b`, and the batch
  alone, `git diff 6e2556881 bc1812c68`.

Spec: `design/SPEC_refugium_mr1.md` at the worktree head.

Method:
- Read the I-1 code and its test.
- Read every conflict hunk and its resolution.
- Checked that every JF4 TRACE row's test exists after the merge (49 names,
  none missing).
- Compared the `mr member …` command lines of the four re-pinned
  `m12_golden` export snapshots, ours against the merge. They are byte-equal;
  only the batch's header and HIT/HOW texts moved.
- Checked the merged gate log `/home/claude/refugium-build/logs/pr3435-merge.txt`
  (exit 0; `jf4_2a..c`, `jf4_10..12` and the `pr34_j7_*` rows pass).
- Built `mr` in `target32` and ran probes from a `git archive` copy of HEAD
  plus one probe test file (`/home/claude/refugium-review/scratch3435r2`,
  now deleted).

**Verdict: GREEN: 0 C / 0 I / 1 M / 1 N** (new findings only). r1's
I-1 is fixed. r1's M-1..M-4 and N-1..N-4 are unchanged and stay open by
design.

---

## Critical

None.

## Important

None.

## Minor

### M-5. The kit's passphrase note still decides "the card counts" by the seed's fingerprint on a J7 `upgrade` seat, where the card carries `00000000`. A sealed heir gets the card-and-seat-key note; the spec gives the seat-key note alone.

- **Code:**
  - `crates/mr-cli/src/create.rs:2273` sets `ks.fingerprint =
    letters.fingerprints[i]`, the seed's fingerprint, for every seat. On an
    `upgrade` whose md1 declares `00000000`, the card keeps `00000000`, and
    `printed_fps` / `card_fps` hold it.
  - `crates/mr-codec/src/kits.rs:1881-1884` computes `card_counts = … s.keyed ||
    (card.fingerprints && s.fingerprint != Some(zero))` from that field.
  - So a seat whose card fingerprint is `00000000` and that has no
    Pubkeys entry counts as giving the card's test.
- **Spec:** §1a L3959-3961: "The card counts here only when it carries a
  fingerprint, or a Pubkeys TLV xpub, of a seat the kit's seeds fill
  (r113 M-4)". L3967-3969: a sealed heir's kit "whose card does not count"
  gets "the same with 'seat-key lines' alone". The code's own comment at
  `kits.rs:1878-1879` says "a seat whose fingerprint is 00000000 carries
  none".
- **Reproduced:**
  - Setup: `upgrade` of the OH md1, which declares `00000000` for @1 (unkeyed;
    the record carries `00000000`). Seeds A and B are given. Roles
    `alice=creator:A`, `bob=heir:B`, so bob is sealed by default.
  - The card's TLV holds `00000000` for @1, and the role table and the
    `mk encode` line say `00000000` (I-1 holds).
  - bob's kit prints "this kit's card (in the bag) and seat-key lines let a
    thief of this kit test passphrase guesses offline…". Bob's card carries
    no usable fingerprint and no xpub for @1, so the spec's text is "this
    kit's seat-key lines let a thief…".
  - In an open-mode kit that fills only such a seat, the same test prints
    `PASSPHRASE_TEST_NOTE`, where the spec prints nothing.
- **Re the I-1 commit's claim** that this gives "the more cautious note":
  it is more cautious, but it is not the spec's text, and the spec makes
  this test exact (r113 M-4). Nothing is lost, since the warning is
  stronger, never weaker. The defect was present before `06392412c`, which
  only states the choice. Hence Minor.
- **Fix:** give `KitSeat` the fingerprint the card declares (from
  `card_fps`) for the `card_counts` test. Keep the seed's fingerprint for
  the seat-key lines and seed references (see below, those are right). Add
  a row: J7 `upgrade` with a sealed heir filling only the `00000000` seat
  must print `SEAT_KEY_PASSPHRASE_NOTE`.

## Nit

- **N-5.** `design/FOLLOWUPS.md:779` still lists "R4-2 (d)" as open. It
  says "(upgrade kits say `mr create`)" (errata E54). Spec PR 34's
  `remint_note` prints "`mr {verb}` is deterministic", and a probe of an
  `upgrade` kit reads "`mr upgrade` is deterministic". The merge did not
  update the entry. The same line calls R4-2 (a)(b)(c) "resolved on the
  build branch" without the supersession that errata E54's merge paragraph
  records.

---

## Questions in the brief

### 1. I-1 fold (`06392412c`): sound

- `card_fps` is now built for every run:
  - on an upgrade whose md1 declares fingerprints, the md1's;
  - else none under `--no-fingerprints`;
  - else the seat's own.
- `printed_fps = card_fps.or(letters.fingerprints)` feeds the role table
  (and its `--keys` records) and `PlateKey`.
- Probe, the r1 scenario (md1 `00000000` at @0, seed given):
  - The role table says `fingerprint 00000000`.
  - The `extra plate for seat @0` line says `--origin-fingerprint 00000000`,
    and so does the kit-carried `kit mk1 plate for seat @1` in the sealed
    variant.
  - A plate minted as printed passes `verify` and `member`, as the new row
    `pr34_j7_md1_declared_zero_plate_as_printed` also shows.
- Plates that do not match the card are refused, and the refusal names the
  remedy:
  - A plate carrying the seed's fingerprint is refused: "…carries
    fingerprint 472e815c, and the card declares master fingerprint 00000000
    for seat @0, which only a plate carrying 00000000 satisfies (§4)…".
  - A fingerprint-less plate gets the same §4 text in `member`, and
    "carries no origin fingerprint … re-mint it with its origin
    fingerprint" in `verify`.
- The `create` J7 path is unchanged and consistent:
  - The card declares the seed's `f422b5bc`, and the printed line carries it.
  - A seed-fp plate passes both verbs.
  - A `00000000` plate is refused with "re-mint it with `mk encode
    --origin-fingerprint f422b5bc`".
  - A fingerprint-less plate gets R4-10's same remedy in `member`.

**Seat-key lines keep the seed's fingerprint: correct, not a defect.**
- §5c L7080-7083: ", fingerprint <fp> when `create` knows the seed's
  fingerprint and the card carries fingerprints".
- §7 `verify --seat-lines` L12279-12289 uses the line's fingerprint to pick
  among same-letter seeds, and fails "on a fingerprint the line gives that
  no seed of its letter has".
- Probe: bob's line is "seat key: seat @1 (letter B): … fingerprint
  bb5fc9ca", the seed's. `mr verify --network testnet --seeds <B>
  --seat-lines <that line>` exits 0.
- Had the line carried the card's `00000000`, the check would have failed
  for a correct seed.
- It cannot wrongly pass: the xpub is still derived and compared, and
  `--seat-lines` reads no card by design (L12294-12296).
- The kit's seed references (`L#fp`) identify seeds, so the seed's
  fingerprint is right there too.
- Only the passphrase-note test (M-5) uses the field in a place where the
  card's value is wanted.

### 2. Merge `ea2e6375b`: sound

- **Conflicts:** `kits.rs` (×4 hunks), `m10a_refuse_seating_rule_surplus.json`,
  the three `m12_golden` export snapshots, ten `m13a_fold_r5__*` and
  `pe__create_height8_out`.
  - Each takes ours for the re-mint note.
  - `kits.rs`: `KitCard::preset` is dropped and `create.rs`'s `kc.preset`
    line removed. `RemintInputs::slot_preset` covers (c), on `upgrade` too.
  - The m10a vector has the batch's R4-10 text at `m/270028'/1'/1'`.
  - The `m13a`/`pe` snapshots equal `06392412c` exactly (no diff).
  - The four `m12_golden` export snapshots take the batch's header form
    (`spend line of [card …]: … the command is the next line` plus the bare
    command) with our 270028 card ids. The command lines are byte-equal to
    ours.
  - Every snapshot change is explained.
  - No conflict markers remain in the tree.
- **What the batch lost:** only the R4-2 (a)(b)(c) note text and `preset`
  plumbing in `kits.rs` and `create.rs` (its whole change to those two
  files). The other `-` lines against the batch's tip are PR 34's own
  passphrase-text and re-mint changes. Every other batch file (`seating.rs`,
  `plates.rs`, `error.rs`, `seat.rs`, `uprun.rs`, `export.rs`, `member.rs`,
  `keys.rs`, `main.rs`, `seeds.rs`, `upgrade.rs`, `repair.rs`, `common.rs`,
  `m9_guard.rs`) merged cleanly and is kept whole.
- **R4-2 (b), the "seats (@0 letter A round 0; …)" item:** the batch carried
  it, and dropping it leaves r1 M-2 exactly as it was. The merge did not
  make M-2 worse, and did not fix it either.
- **What PR 34/35 lost:** nothing found. The I-1 code, `remint_note`, the
  `jf4_2*` expectations (rewritten to the spec text), the PR 34 passphrase
  texts and PR 35's purpose-number paths survive.
  - The batch's export spend line still prints `--network <net>` always
    (`export.rs` `spend_command`), so PR 35's mainnet default does not leak
    into it.
  - `jf4_3` and `jf4_5` use `PURPOSE_NUMBER`. No 499 path appears in any
    snapshot.

**R4-10, R4-11, R4-12 against J7 and I-1: no conflict.**
- **R4-10** (`plates.rs` `PlateSeating`):
  - The hint fires only when a seat at the path declares a fingerprint
    other than `00000000` (`.filter(|f| Some(*f) != zero)`).
  - On `create`'s J7 seat the card declares the seed's fingerprint, so the
    hint names it, which agrees with the J7 print.
  - On `upgrade`'s kept `00000000` the §4 "only a plate carrying 00000000"
    refusal speaks instead (probed above).
- **R4-9's `mistyped_by_seed`** skips `declared == zero` too, matching §4
  ("a declared `00000000` decides nothing").
- **R4-11** (`check_satisfies_in`, `KeyedSeatOtherSeat`) matches a key's
  fingerprint against another seat's declared one at the same path. It is
  independent of how the fingerprint got onto the card.
- **R4-12** runs only when `!self.fps` (a `--no-fingerprints` card), where
  the J7 replacement and its print are suppressed, so the two never meet.

---

## Status of r1 findings

| r1 | Status | Evidence |
|---|---|---|
| I-1 | **Fixed** (`06392412c`) | `create.rs:1956-1974` `card_fps`/`printed_fps` feed `role_table` (L2328) and `PlateKey` (L2607); row `pr34_j7_md1_declared_zero_plate_as_printed` passes; probe reproduces the r1 scenario as passing |
| M-1 | Open, unchanged | `member.rs:491-503` `hot_own` as in r1; the merge's `member.rs` edits do not touch it |
| M-2 | Open, unchanged | `create.rs:2940` `seat_map: a.seat_map…` (as given only); the merge kept ours, which drops the batch's seats list |
| M-3 | Open, unchanged | `scripts/signet-rehearsal/run.sh:8-9,38,173`, `README.md:9`, `selftest.sh:44` still at 499 |
| M-4 | Open, unchanged | `check_tlv_handout` called only in `address.rs:69,86` and `member.rs:95`; not `export` |
| N-1 | Open, unchanged | TRACE L4636 row `pr35_header_purpose_non_minimal_refused` still cites L4692 |
| N-2 | Open, unchanged | `upgrade.rs:334` "the path convention's flag and rounds replace its origin paths (§3)" (line moved from 299 by the merge's additions) |
| N-3 | Open, unchanged | `pr35_purpose_number.rs:97-100` OH fixture, `shared_path = true` |
| N-4 | Open, unchanged | `IMPLEMENTATION_PLAN_mr_v0_1.md:69, 84, 1818` still name Q35 as open/provisional |

**Verdict: GREEN: C 0 / I 0 / M 1 / N 1.**
