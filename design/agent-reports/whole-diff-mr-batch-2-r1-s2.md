r1-s2: 0C/1I/2M/1N

# Whole-diff review r1, slice S2: mr-batch-2 build (GREEN N `98099eaa`, GREEN U `10a32fac`)

Reviewer: Opus, slice S2 of `coordinator/briefs/batch-2-whole-diff-r1.md` (coordinator `2e4e9300`).
Head `3cbcef9c`, read-only tree `/scratch/cache/b2-wd/wt`, binary `/scratch/cache/b2-wd/target/debug/mr`.
Mutants in my own worktree `/scratch/cache/b2-wd/s2-mut` (target `s2-target`), both removed at the end.
Evidence kept: `/scratch/cache/b2-wd/s2-mutlogs/` (one nextest log per mutant), `/scratch/cache/b2-wd/s2-tools/`
(`m1.json` and `m2.json` the mutants, `s2mut.py` the runner, `probes.diff` the scratch probe tests,
`s2-probes.log` and `s2-probes-c2.log` their output).

**Verdict.** GREEN N and GREEN U implement items 5, 6, 7, 9 and 11 as the frozen spec (with the plan-owned edits)
writes them. Every text matches the spec, and every printed command or partial command in the slice runs, filled
literally, against the built `mr`, real `md` 0.20.3 and real `mk` 0.13.0. All 12 of the plan's S3 and S4 mutants
fail their named rows.

The one Important is in the spec, not the code (question: does the framing hide a gap?). Item 9 left the
`--funded-address` witness out on the premise that its remedy "already names `--keys`". Past 6 seats that is
false, so a wrong export there still meets only "new md1 card or `create` on a new account": item 9's own harm,
measured.

## Important

### I-1 [pre-existing] Item 9's scope: past 6 seats, the `--funded-address` remedy does not name the key check

- **Where.** Spec §7 `upgrade`, L29241 (item 9's parenthetical): "the `--funded-address` remedy above already names
  `--keys`". Code: `crates/mr-codec/src/upgrade.rs` `check_witness`, the `(None, Witness::Funded { .. })` arm's
  `None if bindings` (L920) and `None` (L924) sub-arms. The code follows the spec, so the spec text is the defect.
- **What.** Only the searched form (6 seats or fewer, L915) says "that `--keys` holds this wallet's keys". The two
  unsearched forms (more than 6 seats) say "check `--keys`' `@i=` bindings, `--funded-address` and `--index`" or
  "check `--funded-address` and `--index`". Each then ends "if they are right, … the fix is a new md1 card or
  `create` on a new account (§4)".
- **Measured** (probe `zz_s2_probe_c`, `probes.diff`). The 7-seat `jf_items::THREE_OF_FIVE_HEIRS` md1, keyless,
  without a Fingerprints TLV (`m13b_common::Up`). Seat @3 gets its holder's seed exported at its path with a stray
  passphrase, written `[00000000/…]` (`record_over`). The witness is `--funded-address` at index 0 of the true
  wallet.
  - Shared paths (`Paths::Shared`): exit 1, "mr: the witness (`--funded-address` at index 0 of the receive chain)
    is not member (0, 0) under the heir's seating rule: witnessed seating not searched (more than 6 seats); the
    rule's seating @0=record 1 … @6=record 7; the rule's seating derives this address at no index 0 to 999 of
    either chain, and other seatings of these keys were not searched (more than 6 seats): check `--keys`' `@i=`
    bindings, `--funded-address` and `--index`; if they are right, `upgrade` works only when the funded seating is
    the one the rule gives: the fix is a new md1 card or `create` on a new account (§4)".
  - Per-seat paths, md1 without fingerprints: exit 1, the same line ending "…: check `--funded-address` and
    `--index`; if they are right, `upgrade` works only … `create` on a new account (§4)".
  - The same wallet and key with `--witness-descriptor` (`W::Auto`): item 9's form, "check that `--keys` holds
    this wallet's keys (an export made without the wallet's passphrase, …)".
  - Control: the right record, either witness: exit 0.
  - The existing row `jf16_upgrade_unsearched_seatings_said` pins the per-seat funded text above verbatim, every
    key a record.
- **Why Important.** This is the harm the architect graded Important for item 9 (pre1013-sweep §S5,
  `mr-pr70-prescription-m1`): followed, the remedy "sweeps the funds for a key slip", and a new card made from the
  same export "rests on the passphrase-less key".
  - Likelihood test: (1) fails, because the refusal names `--funded-address`, `--index` and the bindings, never the
    key. So it cannot be Minor however rare.
  - Conditions, for the record: an md1 with no fingerprint (or `00000000`) at the slipped seat (as item 9's U
    fixture has), more than 6 seats (the 3-of-5 with two heirs), and a `--funded-address` witness.
  - Not C: `mr` itself makes no card and moves nothing (the architect's reasoning for item 9).
- **Fix text.**
  - Code, `upgrade.rs` L920-928: when `from_keys`, the two unsearched funded forms read:
    - "the rule's seating derives this address at no index 0 to 999 of either chain, and {unsearched}: check
      `--keys`' `@i=` bindings, `--funded-address`, `--index` and that {check_keys without its leading "check
      that "}; if they are right, {NEW_ACCOUNT}". With bindings, in full: "… check `--keys`' `@i=` bindings,
      `--funded-address`, `--index` and that `--keys` holds this wallet's keys (an export made without the
      wallet's passphrase, or with a wrong one, is another key: see "If a seat's key is in doubt" in `mr --help`);
      if they are right, `upgrade` works only when the funded seating is the one the rule gives: the fix is a new
      md1 card or `create` on a new account (§4)".
    - Without bindings: "… and other seatings of these keys were not searched (more than 6 seats): check
      `--funded-address`, `--index` and that `--keys` holds this wallet's keys (an export made without the
      wallet's passphrase, or with a wrong one, is another key: see "If a seat's key is in doubt" in `mr --help`);
      if they are right, …".
    - Otherwise both are unchanged. The pointer is formatted from `error::SEAT_KEY_POINTER`, as D8's is.
  - Spec L29241: replace "the `--funded-address` remedy above already names `--keys`" with "the `--funded-address`
    remedy names `--keys` where seatings were searched; past 6 seats, when some seat's key came from `--keys`, its
    two forms name it too: "…" (the two texts above)".
  - Rows: the probe above, as a text row and a right-key run.
  - The spec is frozen (thrash breaker), so this is a must-decide for the next spec round, or a plan-owned edit if
    the coordinator rules so.

## Minor

### M-1 [build] Two of AT81's unkeepable legs and its `<j>` are pinned by no row

- Measured with my own mutants (`s2-mutlogs/X1…`, `X2…`, `X3…`):
  - Dropping `&& base.card_seats().xpubs[h].is_none()` (`chainrun.rs` L1495) survives the whole suite: `4340 tests
    run: 4340 passed, 34 skipped`.
  - `.is_none_or(|f| f == Fingerprint::default())` → `.is_none()` (the `00000000` leg) also survives the whole
    suite.
  - `i.entry.index` → `0` in the `at81_unkeepable` call (`hotrun.rs` L1567) survives both p13s AT81 rows: HSP's hot
    entry is E/24/0, so `<j>` is never pinned.
- The code matches the spec by reading, so this is test strength only.
- The xpub leg is reachable on a `--no-fingerprints` card with a Pubkeys TLV key at @h. Mutated, such a card would
  be told to make a new child where the kept-child route works.
- The `00000000` leg looks unreachable through `create` or `upgrade`: the hot seat's fingerprint is derived, and an
  md1 declaring another fingerprint for the hot seat is refused.
- Fails closed in every case.
- Fix: add one row on a hot entry with index ≥ 1 (pins `<j>`). Add a control with no fingerprint but a key at @h
  (standard AT81), or record the xpub leg as unreachable.

### M-2 [build] `p13s_help_md_network`'s real-`md` leg is skipped in CI

- The leg runs only where `MR_TEST_MD_BIN` or `/scratch/cache/ci-tools/bin/md` exists. `ci.yml` installs no `md`
  and sets no `MR_REQUIRE_TOOLS`, so in CI "md refuses `mr`'s `main`" is checked only against the test's own model
  (`fh_items::md_encode_in_process`, which hard-codes the network names).
- I ran the real md 0.20.3: `md encode … --network` `mainnet`, `testnet`, `signet` and `regtest` each exit 0;
  `main` exits 2 ("invalid value 'main' for '--network <NETWORK>'"). `md descriptor --network` parses the same
  names. The claim is true today; the row cannot catch an md change in CI. This is the existing `fh_items` pattern.
- Fix: set `MR_REQUIRE_TOOLS` in a CI job that provides `md`, or record the skip in TRACE's Rule cell.

## Nit

### N-1 [build] No row runs AT53's helper form after a move, or the co-signer page's NET form

- `fj1_kit_helper_at53_runs` runs the helper form only on a kit with no move or successor. The page's command is
  the kit note's, with NET in place of `<net>`. Both are the same command shapes whose runs pass (p13s AT53 rows),
  so this is coverage only.

## Mandatory checks

### 1. Create-input table (every command the slice's new or changed text prints)

| Text | Command | Against clap / the tool | Run, filled literally | Result |
|---|---|---|---|---|
| AT53 (kit notes, item 5) | `mr verify NEW_CARD --card MR1_CARD --network <net> --seeds "THEIR_SEEDS" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` | `verify` takes the positional card, repeatable `--card`, `--network`, `--seeds`, `--keys`, `--seat-check`; no conflict | p13s_at53_text, _after_move_runs, _move_marked_lines_runs, _after_successor_then_move_runs; fj1_kit_at53_runs; probe A | exit 0 each |
| AT53 helper form | the same without `--seeds` | as above | fj1_kit_helper_at53_runs | exit 0 |
| Page "For a co-signer" | the same with NET | `mr procedure for-a-co-signer` prints it; regenerating `fold_j_pages.in` by the spec's command leaves no diff | (the kit note's runs) | — |
| AT81 unkeepable (item 11) | `--replace @<h> --hot-child <P>:<len>`, seed `<P>` in `--seeds`, `--sibling` | `create` flags, no conflict with `--supersedes`/`--room` | p13s_at81_unkeepable_runs (HSP, E seatless); probe B (HN `--no-fingerprints`, parent B at @0) | exit 0 both; "seat @2 (hot): child 24/1 of B (letter F) replaces child 24/0 of B (letter J)" |
| Seat-key step 3 (item 6) | `md encode "TEMPLATE" --key @i=XPUB_i --fingerprint @i=FP_i … --network NETWORK` | md 0.20.3: `--network <mainnet\|testnet\|signet\|regtest>` | p13s_help_md_network (mainnet); me, real md, all four names | exit 0; `main` exit 2 |
| (unchanged, NETWORK now glossed) | `md descriptor MD1_STRINGS --network NETWORK` | same value enum | me, on U | parses; `main` exit 2 |
| `upgrade` "has no key" at `00000000` (item 7), plate | `mk encode --xpub X --origin-fingerprint 00000000 --origin-path "m/48'/1'/2'/2'" --policy-id-stub 496ab8f2`, then `--keys "@2=<plate>"` | real mk 0.13.0 accepts `00000000` | me (real mk, built mr) | mk exit 0; upgrade exit 0, set id 3714dd7f2ed4f8b3 |
| same, record | `--keys "@2=[00000000/48'/1'/2'/2']XPUB"` | — | me; and XPUB read off H's real-fingerprint plate with `mk decode` ("or its mk1 plate carries") | exit 0, the same set id |
| Witness remedy (item 9) | no command; the pointer to `mr --help` | the section exists | — | — |

### 2. Case tables

**Item 5 (AT53 and the page).** Code text = spec text byte for byte (checked by script, `--seeds "THEIR_SEEDS"`
quoted per K-D1). The 12 snapshots and `fj2_base/runs.json` (13 texts) differ from `c2a004aa` only by the two
clauses: putting the old clauses back gives the base file exactly.

| Kit | Literal fill | Result |
|---|---|---|
| No move | every card | exit 0 (fj1_kit_at53_runs) |
| After a move, card labelled | Y alone, Y plates | exit 0; X given: exit 1 "names no card given"; X plates: exit 1 seating rule |
| After a move on other paths (lines only) | MR alone | exit 0 |
| After a move from a chain | M2 alone | exit 0 |
| After a successor (N "replaced by S") | S and N, every plate of N, S, SA2 | exit 0 for Alice and Carol (probe A: the row gives only N's @1 plate; all of them also pass) |
| Successor, then move | Y alone | exit 0 |
| md1 given | — | exit 2 |
| Move naming only the base card of a set with an addendum | — | r2 M-2, Minor, re-parked |
| Another set's bundle card in the kit | — | r4 M-9 / r1 M-4, Minor |

**Item 6.** One text, `SEAT_KEY_PROCEDURE`, = spec (fh_1 and fi_help read the spec).

**Item 7.**

| md1's fingerprint at the seat | `--seeds` | Text | Row |
|---|---|---|---|
| `00000000` | given | new KEY plus the seeds clause | p13s_upgrade_zero_key_text |
| `00000000` | absent | new KEY plus "`mr` never generates a seed" | jf8_e_pr69_3 |
| real, or no TLV | either | unchanged | — |

**Item 9.**

| Witness | Permutation fits | Searched | Swappable | Key from `--keys` | Text | Row |
|---|---|---|---|---|---|---|
| md1 or descriptor | no | yes | any | yes | form 1 | p13s wrong_key_text (record and plate) |
| md1 or descriptor | no | no | no | yes | form 1 | jf16_upgrade_unsearched_seatings_said |
| md1 or descriptor | no | no | yes | yes | form 2 | p13s wrong_key_text; jf16 …bindings_hint_gated |
| md1 or descriptor | no | any | any | no | unchanged | p13s right_key_runs |
| funded | no | yes | any | any | unchanged (names keys) | — |
| funded | no | no | any | yes | unchanged, no key check | **I-1** |
| any | yes | — | — | — | unchanged | — |

**Item 11.**

| Predecessor at @h | Parent | Text | Row |
|---|---|---|---|
| no TLV, no key | E, fills no seat | unkeepable | p13s_at81_* |
| no TLV, no key | B at @0 | unkeepable | probe B, followed: exit 0 |
| fingerprint at @h | — | standard AT81 | control |
| TLV `00000000` | — | unkeepable | no row (M-1) |
| no fingerprint, a key | — | standard | no row (M-1) |

### 3. Advice lens

Each new text was followed literally and run (table 1):

- AT53 at every kit state above.
- AT81's replace route, seat parent and seatless parent; today's seed route is refused on both (H2b: "cannot be
  confirmed as seed B's/E's").
- KEY's plate form and record form, including XPUB taken from the plate.
- Item 9's remedy, followed with the right key: exit 0.
- The md route under every md network name.

None gives a wrong card, binding or address. I-1 is the case item 9's text does not reach.

### 4. Run what you print

Rows that pin a printed command's text without running it:

- `p13s_upgrade_zero_key_text`, `p13s_at81_unkeepable_text`, `fh_1_help_prints_the_procedure_word_for_word`,
  `fi_help_prints_the_thirteen_procedures_word_for_word`, `jf8_e_pr69_3_…` (KEY's plate form): each has a `_runs`
  row or `p13s_help_md_network` running it.
- `fj1_kit_room_line_at53_at54`, `fj1_kit_upgrade_room_lines`, the 8 `m13a_fold_r5_*`, `gs_create_height31_…`,
  `pe_create_height_table_…`, `fj2_root_outputs_gain_only_j2_lines`, `fj3_kit_outputs_gain_only_j3_lines`: AT53's
  text; run by the p13s AT53 rows.
- No row runs the helper form after a move or the page's NET form (N-1).
- `p13s_upgrade_zero_key_runs` mints with the in-process `mk_codec`, not the `mk` binary (I ran the binary: same
  result).
- `p13s_upgrade_witness_wrong_key_text` and `jf16_upgrade_unsearched_*` print no command.

### 5. Tests can fail

The plan's 12 mutants (`s2-mutlogs/S3.M1` to `S4.M6`), each applied alone and its rows run by exact name. Every
row named in plan §4.3 FAILED:

| Mutant | Rows that failed |
|---|---|
| S3.M1 | all 12 I ran (the p13s AT53 four, three fj1_kits, fj2, fj3, gs, pe, `m13a_fold_r5_golden_create_unchanged`; the other 7 `m13a_fold_r5_*` not run) |
| S3.M2 | the four p13s AT53 rows |
| S3.M3 | fj1_proc_page_cosigner, p13s_at53_text |
| S3.M4, S3.M5, S3.M6 | p13s_at81_unkeepable_text and _runs (each) |
| S4.M1 | fh_1, fi_help, p13s_help_md_network |
| S4.M2 | p13s_upgrade_zero_key_text and _runs, jf8_e_pr69_3 |
| S4.M3 | p13s_upgrade_witness_wrong_key_text |
| S4.M4 | jf16_upgrade_unsearched_seatings_said, p13s wrong_key_text, right_key_runs |
| S4.M5 | jf16_upgrade_unsearched_bindings_hint_gated, p13s wrong_key_text |
| S4.M6 | p13s_upgrade_witness_right_key_runs |

My own mutants:

- X4, `(searched || !bindings)` → `searched`: killed by `jf16_upgrade_unsearched_seatings_said`.
- X1, X2 and X3 survive (M-1).

No other vacuous assertion was found: `p13s_at53_text` compares against `fj1_kits::at53`, a spec literal, never
`chain_text`; AT81's rows use `stderr_is`. The one skip-on-missing is M-2.

### 6. Deferred minors in touched text

- The author's re-grades for my items: none was specific to items 5, 6, 7, 9 or 11. r1 M-2 (Build impact (5)'s
  count) is confirmed: 13 texts, the data edits exact.
- Re-graded here (AT53's text changed):
  - `mr-batch-2-spec-r2-deferred-minors` M-2 (move naming only the base card) stays Minor. The built text is the
    one r2 graded; it fails closed and needs two choices the printed texts advise against.
  - `mr-fold-j1-spec-r4-deferred-minors` r4 M-9 (bundle card) stays Minor. The new card clause still gives an
    unmarked other-set mr1 card, so the outcome is unchanged; batch-2 r1 M-4's conditions hold.
  - r4 N-1, r5 N-2 and r6 N-1 (page wording, helper's record clause) are untouched by the change.
  - `mr-fold-j1-spec-r1-deferred-minors` M-14 (AT81's trigger) is unaffected by the new form.
- None is now C or I.

## Outside batch 2 (ungraded)

- The pages "Something is lost or stolen" and "The journal" say "`mr lost-or-stolen` with every card in your kit".
  After a move the kit holds the old set's cards: whether `lost-or-stolen` refuses them as `verify` does was not
  measured.
