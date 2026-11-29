# Whole-diff review: spec PR 34 + PR 35 build (`pr3435-build`)

Reviewer: independent adversarial whole-diff review (read-only).
Scope: `git diff 4b3ab6819 3d7fbd0` (d9404fc, fbbeedc, 8b30158, 87f823a, 3d7fbd0),
the merge `db7056fde` (kits.rs resolution, TRACE counts), toolkit manual
`3e4b300`. Spec: `design/SPEC_refugium_mr1.md` at the worktree head (PR 34
`413a4d935..0d52029c5`, PR 35 `0d52029c5..1f53d2e2`).

Method: read the code and spec diffs. Checked md-codec's vendored
`varint.rs` by hand. Built `mr` in `target32`. Ran probes from a scratch copy
of the tree (`/home/claude/refugium-review/scratch3435/repo`, identical to
HEAD apart from three added `zz_probe*.rs` files) and from a `git archive` of
the base `4b3ab68`. Compared every re-minted vector's `ok` and
refusal/warning/print texts, old against new, with a script. Checked each
PR 34/35 TRACE row's quote against its spec line and its test name against
the source. Ran the PR 34/35 test files (`pr34_journeys_r4`,
`pr35_purpose_number` ×2, `pr34_passphrase_texts`): 38 passed.

**Verdict: RED: 0 C / 1 I / 4 M / 4 N.** The one Important was already
present at the base, so this diff did not introduce it. It is still in
scope: it is the J7 question in the brief, and PR 34's J7 rule now names
the case.

---

## Critical

None.

## Important

### I-1. `upgrade` keeps an md1's declared `00000000` on the card, then prints `mk encode` lines (and a role table) with the seed's fingerprint. A plate minted as printed is refused by the seating rule.

- **Code:** `crates/mr-codec/src/seating.rs:3612-3618`: `create_letters` sets
  `fps[i]` to the seed's master fingerprint whenever a given seed derives the
  seat's key, including a seat whose `00000000` came from the md1.
  `crates/mr-cli/src/create.rs:2593-2606`: `PlateKey.fingerprint` is
  `letters.fingerprints[i]` for every run. On an `upgrade` whose md1
  declares fingerprints, the card instead keeps the md1's
  (`create.rs:1957-1966` `card_fps`; `fps_added` false at `create.rs:2040`).
  The J7 print is correctly suppressed (`create.rs:1935-1947`), but the
  `mk encode` lines and the role table still use the replaced fingerprint.
- **Spec:** §2 L4179-4181 (J7, PR 34): "never an md1's declared `00000000`,
  which `upgrade` keeps as declared". §4 L5487-5490: "a slot that declares
  `00000000` is satisfied only by a plate that carries `00000000`". The J7
  print itself, L4172-4176: "mint any mk1 plate of this seat with `mk encode
  --origin-fingerprint <fp>`, as the `mk encode` lines printed here do",
  meaning the printed lines carry the fingerprint the card declares.
- **Reproduced:** `zz_probe2.rs` used the `pr34_j7_md1_declared_zero_kept`
  fixture (md1 declares `00000000` for @0, its record carries `00000000`,
  seed 1 given).
  - `upgrade` exits 0. The card's TLV holds `00000000` for @0. The role
    table prints `@0: … fingerprint 472e815c`, and the run prints
    "extra plate for seat @0: `mk encode --xpub tpubDFZD… --origin-fingerprint
    472e815c --origin-path "m/48'/1'/0'/2'" …`".
  - A plate minted that way, given to `mr verify` and `mr member`
    (`--network testnet`), exits 1: "the seating rule fails: plate 1 at seat
    @0's path m/48'/1'/0'/2' carries fingerprint 472e815c, and the card
    declares master fingerprint 00000000 for seat @0, which only a plate
    carrying 00000000 satisfies (§4); give the seat's mk1 plate minted from
    its key record".
  - The same probe gives the same result at the base `4b3ab68`.
- **Failure scenario (mainnet):**
  1. An owner upgrades a funded md1 wallet whose coordinator wrote
     `00000000` for a cold seat, and gives that seat's seed. This is the
     J7 path.
  2. The owner engraves the seat's mk1 plate from the printed `mk encode`
     line and puts it in a sealed heir kit.
  3. At recovery, the heir's `member`, `export` and `verify` refuse that
     plate.
  4. The plate the tool told the owner to engrave cannot fill the seat.
     The remedy needs the key record or the seed, which the kit was built
     to make unnecessary.
- **Fix:** derive `PlateKey.fingerprint` and the role table's fingerprint
  from the fingerprint the card declares. On `upgrade` with md1
  fingerprints, that is `u.md1.fingerprint(i)`, the same source as
  `card_fps`. Add a regression row for an md1 with a declared `00000000`
  and a given seed: the `mk encode` line must carry `00000000`, and a plate
  minted from it must satisfy the card.

## Minor

### M-1. Given the parent seed and the hot child's own words, the run is classed "cannot be told". The spec says the parent counts the child.

- **Code:** `crates/mr-cli/src/member.rs:491-503`. `hot_own` is `Some` when
  any `SeedSeat` line on the hot seat has `child.is_none()`. When the
  parent and the child's own words are both given, the own-words seed
  always yields such a line: it fills the seat, or it gets an
  "agrees with" line from `every_seed_lines`
  (`seating.rs:1568-1590`). So `heir_shape_hot` runs the set-aside test
  and can return `SetAside`.
- **Spec:** §7 `member` L12399-12403: "A run whose hot seat is filled from
  a given parent seed, its own words given or not, counts the hot child: no
  heir role may list the parent … so the run is the owner's or a
  co-signer's."
- **Reproduced:** `zz_probe.rs::probe_parent_and_child_words` on the
  `hot_heir_fx` card at (0, 0), `--for-spend`. Seeds "parent, heir" print the
  owner's destination. Seeds "parent, child words, heir", in either order,
  print both destinations and the set-aside heir line (`EITHER_DEST` +
  `HEIR_SWEEP_HOT_SET_ASIDE`).
- **Scenario:** the owner, holding everything, gets the heir's sweep advice
  and an ambiguous destination where the spec gives one. Nothing is lost,
  but the output contradicts a spec rule, and the R4-14 tests do not cover
  this case.
- **Fix:** set `hot_own` to `None` when a given seed is the hot child's
  parent (a `kids()` parent given). Add the test.

### M-2. The re-mint note drops the seat letters unless `--seat-map` was typed, so a re-mint by the note is refused when the letters came from seeds.

- **Code:** `crates/mr-cli/src/create.rs` `remint_inputs` (`seat_map:
  a.seat_map…`, as given only), and `crates/mr-codec/src/kits.rs`
  `remint_note`. The old note's "the seats (@0 letter A round 0; …)" item
  was removed and nothing replaces it.
- **Spec:** §7 kit notes L11463-11467 lists "the seat map (`--seat-map`)"
  among "the inputs the kit knows". L11480-11482 gives R4-2's reason:
  "without them a re-mint from the note is refused or differs". The kit
  knows the card's letters whether or not `--seat-map` was typed.
- **Reproduced:** `zz_probe3.rs`. A `create` of OH with records carrying
  real fingerprints, letters from `--seeds`, and no `--seat-map` prints a
  note with no letters and no seat map. Its own keys clause says a seed is
  needed only for a seat whose fingerprint came from its seed. Re-running
  the same arguments without `--seeds` fails with "mr: seat @0 has no
  letter: give its seed in `--seeds`, or `--seat-map`, or `--word1
  @0=WORD`" (exit 1).
- **Scenario:** a lost card cannot be re-minted from the kit's note alone,
  which is the case R4-2 was written to close. It is recoverable by giving
  the seeds.
- **Fix:** always print the seat map as `--seat-map` takes it (the card's
  letters by stored or typed seat), or name the seeds as the source of the
  letters. It is a `mr-spec-pr34-35-build-defaults` item (8) for the spec
  thread if the build's reading is kept.

### M-3. The M15 signet rehearsal script still derives keys at `499'`.

- **Code:** `scripts/signet-rehearsal/run.sh:8-9,38,173-187` (`PR=499`, `hwi
  getxpub "m/${PR}h/${COIN}h/${j}h"`, "mr refuses any other"),
  `scripts/signet-rehearsal/README.md:9`,
  `scripts/signet-rehearsal/selftest.sh:44`. Meanwhile
  `crates/mr-cli/tests/m15_offline.rs`, which mirrors `run.sh`, was moved to
  `PURPOSE_NUMBER`.
- **Spec:** PR 35 Build impact (6), L3646-3648: "the M15 rehearsal's signet
  cards and plates re-minted at 270028'".
- **Scenario:** Brian runs the rehearsal with this build, as
  `mr-m15-remint-at-270028` (v0.1-blocker) asks. The script fetches xpubs
  at `m/499h/1h/jh`, and `mr create` refuses them because they are not at
  `m/270028'/1'/j'`. The offline golden has also drifted from the script it
  claims to mirror.
- **Fix:** set `PR=270028` in `run.sh`, its comments, the README and the
  selftest's fake output. Make `mr-m15-remint-at-270028` name the script
  change, or record that it is done.

### M-4. `export` of a TLV-keyed convention card with no `--network` emits mainnet descriptors built from a test network's xpubs (spec-thread item).

- **Code:** `crates/mr-cli/src/export.rs:751-761`. A fully keyed card needs
  no keys. Only `address` and `member` (without `--for-spend`) call
  `check_tlv_handout`.
- **Spec:** §7 `--network` L10350-10365 limits the refusal to "a hand-out
  (`address`, or `member` without `--for-spend`)" and says it "only stops
  the default from choosing mainnet for it". The code matches the spec. The
  gap is in the spec.
- **Reproduced:** `probe_export_no_network`. A fully keyed signet
  convention card under `export` with no `--network` exits 0 and prints
  "network: main, coin type 0" and
  `wsh(or_d(pk([5bd0c5f2/270028h/0h/0h]xpub6Bem…/0/*),…))`. Those keys
  were derived at coin `1'`, so the origin paths the descriptors claim are
  false.
- **Scenario:** someone imports the export's descriptors into a mainnet
  watch-only wallet, which then hands out `bc1` addresses. Signers given
  the descriptor derive at `0'` and cannot sign. Before PR 35,
  `NetworkNotGiven` covered `export`. The verdict is the spec thread's:
  either extend the rule to `export`, or say why a scan is exempt.

## Nit

- **N-1.** `design/TRACE_mr_v0_1.md` row `pr35_header_purpose_non_minimal_refused`
  cites L4692, but its quote ("header varint). P⁺'s first path component
  is that value, hardened") is at L4695. The `pr35_pplus_rebuilt_at_270028`
  row cites it correctly. Every other PR 34/35 row's quote matches within
  its line, and every row's test exists.
- **N-2.** `crates/mr-codec/src/upgrade.rs:299`: the P-differs print reads
  "the path convention's flag and rounds replace its origin paths (§3)".
  Spec §7 `upgrade` L11840 and §3 L4768 now say "the flag, the purpose
  number and the rounds". The test `pr35_upgrade_convention_written_out_270028`
  pins the old text, as does the manual's paraphrase.
- **N-3.** `crates/mr-cli/tests/pr35_purpose_number.rs`
  `pr35_tlv_handout_vec_explicit_paths_warned` uses an OH fixture with a
  shared path. The spec's vector (L10368-10370) is "the r24 M1 testnet card
  (explicit paths)", the shared-letter BIP 48 card at `m/48'/1'/0'/2'`. The
  behaviour tested is the same.
- **N-4.** `design/IMPLEMENTATION_PLAN_mr_v0_1.md:84` (v0.1.0 row: "tag (test
  networks only) … Q35 vectors may stay provisional (§4)"), `:69` (M6 gate
  "Q35 (P⁺ vectors)") and `:1818` ("Q35 Pr number | open") are stale after
  D6, D7 and D13 were updated.

---

## Checked and found sound

- **Wire format:** the purpose number is written after the bundle list and
  before the rounds field, only under the path-convention flag, and in the
  set id's form too (`header.rs:618-623`, `973-980`). It is read with
  `read_varint_minimal`, which compares the bits consumed to `varint_len(v)`.
  - Against the vendored md-codec `varint.rs`, a length check is complete:
    every non-minimal encoding of a value is strictly longer (a short form
    with surplus L, an extension with a larger L_high, or an extension
    form for v < 2¹⁴). So the spec's "non-minimal refused" holds.
  - 270028 needs 19 bits, so it is written in extension form with L_high
    5: 4 + 4 + 14 + 5 = 27 bits. The vector's `header_bits` contain
    `1111 0101 01111011001100 10000`, as expected.
  - The value check runs after the minimality check, and refuses with the
    exact text "purpose number <v>: this version's cards carry 270028".
  - A card that ends inside the field is refused with "the card header
    ends inside its purpose number field".
- **P⁺:** rebuilt at the card's number (`rebuild_pplus_at`). The vector's
  `p_plus_bits` carry the 27-bit component per seat (+14 bits per seat
  against 499).
- **Old 499 cards:** decoded with the new binary, they are refused at the
  purpose number ("purpose number 0 …", or "… varint is not minimal"), as
  §3 / Status L3633-3636 says. A flag-clear md1 at `499'` keeps its explicit
  paths (`convention_form` checks 270028; test pr35 upgrade).
- **Vector re-mint:** every changed refusal, warning or print text is
  explained:
  - paths at 270028';
  - set-id prefixes and chunk-set prefixes;
  - chunk byte counts 164→167 and pad lengths;
  - the M10a passphrase lines (PR 34);
  - the long-sleep vector's two inputs.
  One `ok` map changed shape (`m8_chunk_vec_pad_nonzero_bit_refused`: 6→4
  chunk headers, because `pad_case` picks another set), and the vector is
  still refused at its pad. The M7 Lh ≡ 1 (mod 5) vector (Lh 71, a 4-bit
  header pad) and the empty-digest-pad vector (Lh 70 + 58 = 128) still
  test what their names say. The five new §3 vectors are present, refused
  for the stated causes.
- **Leftover 499:** none in `crates/*/src` code paths, error texts or the
  spec. The remaining hits are intended (the 499-refused vector, the
  499'-md1 upgrade test, heights like 499,999,999, and jf2's
  stripped-quote record `[fp/499/1/0]`, which tests the no-hardened-step
  warning and is path-independent), plus the rehearsal scripts (M-3).
- **`m14_regtest.rs` / `m14_common`:** every `mr` call appends `--network
  regtest` (`mr_rt`). There is no hard-coded 499 and no reliance on
  `MainnetUntilPr` or `NetworkNotGiven`. The merge's regtest edits are
  consistent.
- **Network:**
  - `MainnetUntilPr`, `NetworkNotGiven`, `check_*_while` and
    `PR_IS_PROVISIONAL` are gone. A run with no `--network` is a mainnet
    run (probe: `create` with and without it mints the same mainnet card).
  - `check_tlv_handout` runs after `read_card` and before seating, in
    `address` (both branches) and in `member` unless `--for-spend`.
    Explicit-path cards and `given` pass. It exits 1. `--for-spend` is
    exempt per L10351-10352.
  - `NETWORK_GIVEN`'s other two uses ("(the default)" in the coin-type
    warning and `repair`'s printed command) are pre-existing behaviour
    behind a new accessor. No new text depends on it.
- **PR 34:**
  - The consent list matches the spec's closed list, in the spec's order.
    Value flags print one entry per value.
  - `--check-all-epochs` is printed when given. The sibling item is
    printed last.
  - The upgrade variant prints its keys clause, with `upgrade` in place of
    `create` and no rounds.
  - `HEIR_SWEEP_HOT_SET_ASIDE` equals `HEIR_SWEEP` with the spec's
    parenthetical.
  - The passphrase texts match L6767-6771, L11190-11193, L4543 and
    L12973.
  - The J7 print is in stored numbering with the typed seat in brackets.
    It is suppressed with `--no-fingerprints`, on the hot seat, and when
    the md1 declares fingerprints, and the `00000000` warning is not given
    for a replaced seat. On `create`, a replaced fingerprint is always the
    fingerprint of a seed that derives the seat's exact xpub at its path,
    so it is never wrong. I-1 is the `upgrade`-only case.
  - J5's tests pass, as the spec says.
- **Q35 retired:**
  - `layout`: `PROVISIONAL` is empty, `Question` holds only Q11, and
    `PURPOSE_NUMBER` is 270_028.
  - The corpus: tags, the README notice and `CorpusReadme` are gone.
  - CLAUDE.md, plan D6, D7 and D13 are updated (stale rows: N-4).
- **Secrets:** `RemintInputs` holds roles, the seat map, rounds and consent
  flags with their values, all public. `--accept-seed-language` prints
  positions. No passphrase or words reach the note, Debug or errors.
  `m13a_fold_r5.rs` itself is untouched (only its snapshots moved), and
  the new prints go through `Report`.
- **Retired tests** (`jf10_default_network_refuses_*`,
  `check_card_network_while` cases, `m1` mainnet-gate rows) test rules the
  spec retired. Rewritten assertions are not weakened (for example, jf10's
  explicit-path row now asserts the coin-type warning and exit 0).
- **Merge `db7056fde`:** `KitCard` keeps both `remint` and
  `lockup_no_window`. `create.rs` sets both (L2274, L2308). TRACE: Total
  1,782 + 3 = 1,785, and the column sums agree (P 448, W 81, O 380,
  F 202, A 194, plus 99 and 381).
- **Manual `3e4b300`:**
  - It matches the build: the network row and the TLV refusal text, the
    purpose refusal, the example paths at 270028', and the R4-2, R4-14,
    R4-17 and J7 texts.
  - Its re-mint paraphrase lists "the seat map (`--seat-map`)" without
    saying the build prints it only when the run typed `--seat-map`
    (see M-2).
  - It repeats N-2's text.

**Verdict: RED: C 0 / I 1 / M 4 / N 4.**
