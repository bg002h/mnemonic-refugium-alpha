r4-s1: 0C/1I/4M/3N

# W-14 stage 1 spec, review r4, slice S1: every W14S1 row's run

Reviewer: slice S1 (Sonnet, high). Head `9aa1940c` (`spec/w14-stage1`), read-only; the worktree is
unchanged (`git status` clean for tracked files).

**Method.** (a) `cargo build --locked -p mr-cli` at the head
(`CARGO_TARGET_DIR=/scratch/cache/w14s1-r4-s1-target`; `mr --version` = `mr 0.1.0-dev (9aa1940c)`), the
CLI commands of the rows run on it. (b) A scratch COPY of the tree
(`/scratch/cache/w14s1-r4-s1/copy`, never committed) with probe tests (`tests/s1probe.rs`,
`tests/s1hdr.rs`) that call the real fixtures (`rn`, `ra`, `rs`, `rnr`, `rj`=R3, `rh`=J4, R3A and R3S
built from the TRACE text) and dump outputs to `/scratch/cache/w14s1-r4-s1/out/`. (c) In the copy only,
a minimal simulation of the two codec changes (header: 5 low bits then the high bit, `--horizon` range
to 63; `bip85::chain_probe`: every letter's search restarts at BASE) to run the build-only rows that
depend on them. (d) `python3 -I design/w14-tools/stage1vectors.py --python` for every §5c vector and a
Python walk 2b of FX1, FX3, FX4 (`/scratch/cache/w14s1-r4-s1/fx.py`) for the fixture indexes. Vector
independence is S3's; I only compared the rows' numbers with that output.

**Count.** 70 W14S1 rows (TRACE L7185-L7254), 70 unique names; 36 listed in
`scripts/trace-runs-rows.txt` (32 "printed", 4 "not printed"), and the 32 printed ones each hold an owed
line in `scripts/trace-runs-allowlist.txt` L615-L646 and a `w14s1-runs-owed` item (1)-(32).

**Absent at the head by design (stage 1 build outputs, not findings):** `bip85::grown`, `grown_probe`,
`GROWN_BASE/GROWN_WINDOW`, `Error::GrownWindowExhausted`, `Error::GrownCoin`, `chain_text::GrownValue`,
`RootLetters`, `chain_text::root_letters`, the `--grown` flag, the repeatable `[N:]L,…` `--root-letters`,
vectors `m4_hdr_vec_horizon_{42_high_bit,52_high_bit,63}`, `w14s1_codec.rs`, `w14s1_cli.rs`,
`w14s1_common/`. Everything else the rows name exists (citations below).

## Citations (existing things, `crates/` prefix dropped)
- `mr-cli/tests/fj2_common/mod.rs`: `fx_stdin` L79, `roots_stdin` L69, `journey_args` L191, `rn_args` L209,
  `rn` L215, `ra_args` L238, `rs_args` L273, `rnr_args` L476, `rj_args/rj_stdin/rj` L700/705/710, `rsa_args` L340,
  `rh` L814, `rjs2_args` L759, `set_value` L1099, `printed_create` L1118, `fill_printed` L1126, `at28_command`
  L1451, `rehearsal_command` L1486, `at28_text` L1427; `mr-cli/tests/root_fixtures/mod.rs`: FX1-FX4 L52-79,
  `j3b` L597, `j4` L642, `tip_args` L665; `fj1_common/mod.rs`: `n_args` L343, `a_args` L397;
  `fj3_common/mod.rs`: `los` L29, `los_on` L59.
- `mr-cli/tests/fj3_los.rs`: `fj3_refuse_at34` L333, `fj3_refuse_at87` L475, `fj3_destroyed_root_letters_clause`
  L2107, `..._rerun` L2313; `fj3_at47.rs`: `..._text_carry_over` L14, `..._root_line` L290, `..._root_line_runs` L317,
  `..._part1b_without_root` L367; `fj2_root.rs`: `fj2_at21_option1_runs` L518; `m13a_create_core.rs`: `oh` L21,
  `m13a_create_horizon_lt11_refused` L757; `m13b_upgrade_guard.rs`: `oh` L21, `m13b_upgrade_flag_horizon` L399;
  `m13a_common` `OH` L20, `Cr` L34; `m13b_common` `OH` L25, `Up` L112; `api_parity.rs` `parity` L73.
- `mr-codec/src`: `bip85.rs` `bip39_entropy` L83, `chain` L160, `chain_probe` L180; `root.rs` `coin` L263, `base`
  L268; `error.rs` `has_no_key_root_tail` L409, `t8_line` L679, `root_rehearsal_line` L776, `HorizonTooSmall` L3428,
  `HeaderTruncated` L3397, `HeaderEncode` L3527, `for_root` L4746; `chain_text.rs` `at26b` L2013,
  `parse_root_letters` L2138, `at20` L2068; `header.rs` encode L745-753, decode L1256-1263; `app/create.rs`
  `--horizon` arms L2262-2281, `run` L1494-1507; `app/create/rootrun.rs` `step1` L120; `app/request.rs`
  `CreateRequest` L12, `Default` L200; `api.rs` `create` L160; `app/io.rs` `ScriptedIo` L74/`new` L84;
  `corpus_m4.rs` floor vector L271/L497, horizon-10 vector L276/L503. `mr-cli/src/child.rs` L119-131, L197.
- All ten procedure names in rows 27-33 and 61-66 are in `mr procedure` on the built `mr`.

## Table (Y = run can produce the pin; B = build-only, with the part that is; N = cannot)
| # | row | named things exist | run produces pin | notes |
|---|---|---|---|---|
| 1 | grown_bip85_test_xprv_every_letter | y; `grown` new | B (`grown`) | 30 values = stage1vectors run 1 (M 270028 `1c09d0e7`; signet B 274141, P 274166) |
| 2 | grown_abandon_art_every_letter | y; `grown` new | B (`grown`) | values equal (B 270028 `df53676e`, P 274125 `c4cf0002`) |
| 3 | grown_every_letter_starts_at_base | y (`bip39_entropy`); `grown` new | B | D 270045 `aad17b2f`, {B..H} F coin 1 274124: equal |
| 4 | grown_misses_spend_index | y; `grown_probe` new | B | indexes consistent; B-index clause vacuous (N3) |
| 5 | grown_t3g_window_exhausted | y (`for_root`); error new | B | K 270076 is the max index, N 270075: window 49 finds all, 48 refuses K "…270075…K"; coin 1 window 1 refuses B at 274124: arithmetic checked |
| 6 | grown_g18_coin_refused | y (`root::coin`); `GrownCoin` new | B | |
| 7 | mask_reading_bd_walk2b | y | B | B 270081 `c8ebb7a4`, D 270045 `aad17b2f`, signet 274150/274126: equal |
| 8 | mask_reading_b_to_h_walk2b | y | B | fp `35086045`, 14 children equal |
| 9 | mask_reading_b_to_p_walk2b | y | B | fp `919d98ca`, 30 children equal |
| 10 | root_source_coins_walk2b | y | B | equal |
| 11 | root_source_dice_walk2b | y | B | D 270052 / 274162 equal to fold I's (`fi2_root.rs` L604/L611) |
| 12 | root_source_pills_walk2b | y | B | {B,D} and {B..H} (14) equal |
| 13 | root_passphrase_trezor_walk2b | y | B | `a80f1dc9`, 4 children equal |
| 14 | hdr_horizon_six_bits | y | B (header) | simulated: 5 low bits then high bit; 64 refused (full text "cannot write the header: horizon 64 does not fit 6 bits", N1) |
| 15 | hdr_horizon_too_small_after_high_bit | y | clauses 1-2 B; **clause 3 N** | see I1 |
| 16 | hdr_no_floor_refusal | y | B | simulated: `--horizon 31/32/63` give one set id (`ebc472716a8bd4ff`), 3 digests |
| 17 | hdr_horizon_vectors | y (`corpus_m4.rs`); 3 vectors new | B | |
| 18 | hdr_cards_unchanged_at_31_or_less | y | B | change set is not "exactly four" (ungraded note) |
| 19 | create_horizon_range | y (`Cr`, `Up`, `oh`, N) | B (range arms) | simulated: 32 and 63 exit 0 "horizon: 32 years: the heir's default scan covers", same set id as 31; 64 exit 1 "…11 … 63 years (§3)"; 10 today's text; N + 32 exit 1 no-axis text; upgrade 64 exit 1 same range text |
| 20 | flag_horizon_help | y (`create.rs` L237, `upgrade.rs` L182) | B (text) | |
| 21 | child_walk2b_indexes | y | B (walk 2b) | simulated: R3/FX3 B 274144, C 274195, D 274127, H 274125, G 274138; RN/FX1 D 274131; line format and seat order as today |
| 22 | child_letters_d_alone_same_d | y | B (walk 2b) | simulated: `--letters D` block = second block of `--letters B,D` |
| 23 | t8_line_names_letters | y | B (text); commands Y | today with `--letters`: R3 root 1 FX3 exit 0 "letter X: matched"; root 1 with FX4 exit 2 "mask does not list B" |
| 24 | t8_letters_rule | y (`rh`) | Y (B for text) | J4 T8 command + FX1 exit 0; hot-seat clause vacuous (M3) |
| 25 | root_rehearsal_line_names_letters | y | B (text); Y | R3 per-root commands exit 0 |
| 26 | has_no_key_root_tail_letters | y | B (text); Y | `mr child --network testnet --letters D`, FX1: exit 0, D's words only |
| 27 | proc_first_sitting_step_3 | y | B (text); Y | `--letters B,D` no card, FX1 exit 0, two blocks |
| 28 | proc_first_sitting_step_7 | y | B (text); Y | RN `B,D`, R3 `B,C,D,G,H`/FX3 and `E,F`/FX4 exit 0 |
| 29 | proc_refuses_root_step_2_2 | y | B (text); Y | as 27 |
| 30 | proc_restoring_two_root_plates | y | B (text); Y | FX3 root 1 exit 0 "this root makes letters B, C, D, G and H", no words; FX4 exit 2 "…not list B"; E,F/FX4 exit 0, /FX3 exit 2 "…not list E" |
| 31 | proc_restoring_own_letters_only | y (J11 line, RN notes) | B (text); Y | `--letters B MR1_CARD`, FX1 exit 0, B's words only |
| 32 | proc_restoring_later_cards | y (`ra_args`, `set_value`) | B | `--grown` new; RA's card unchanged by the flag per spec |
| 33 | proc_rehearsing_root_step_1 | y | B (text); Y | |
| 34 | flag_root_letters_values | y | B (`[N:]` grammar, repeat); first-card leg Y | `RN + --root-letters B,D` exit 2 "…required arguments were not provided: <--addendum-to <mr1>\|--supersedes <mr1>>" |
| 35 | root_letters_value_refused | y | B | clap form "invalid value for '--root-letters <L,…>' at position N (not echoed)" exists today; value name changes |
| 36 | root_letters_none_refused | y | B | |
| 37 | root_letters_bare_and_per_root_refused | y | B | |
| 38 | root_letters_root_twice_refused | y | B | |
| 39 | root_letters_letter_in_two_roots_refused | y | B | |
| 40 | root_letters_skipped_root_refused | y | B | |
| 41 | root_letters_refusal_order | y (`rootrun::step1`, `api::create`, `CreateRequest::default`, `ScriptedIo`) | B | order agrees with §5e step 1; library legs feasible (`step1` is `run`'s first call, create.rs L1505); `parity` helper is private (N2) |
| 42 | root_letters_union | y (R3A, R3S run today with the union) | B (per-root) | R3A with union exit 0 today; `2:E,F,J` AT87c reachable |
| 43 | at87c_text | y | B (text) | RA + `B,D,J` today: "(their letters: B and D)" |
| 44 | flag_root_letters_help | y | B (text) | |
| 45 | root_letters_needed_text | y | B (text) | RNR without the flag exit 2 today |
| 46 | at26b_values | y (`at26b` L2013) | B | two-value call: new signature undecided (M4) |
| 47 | g31_printed_back | y (RA, R3A, A, RNR) | B | |
| 48 | later_card_line_root_run | y (`fj3_refuse_at34`) | B | |
| 49 | later_card_line_later_card | y | B | RS/RA notes have the block table, then (RS) the rehearsal line, AT72, AT73: placement possible |
| 50 | at28_per_root | y | B (text); Y | R3A AT28 commands + `--letters`: root 1 FX3 exit 0, root 2 FX4 exit 0; RA exit 0 |
| 51 | at28_root_off_card_not_named | y | B (text); Y | R3S `--letters B,C,D,G,H`+`--card R3` exit 0; R3A union `--letters B..H`/FX3 exit 2 "…not list E" |
| 52 | successor_rehearsal_line_per_root | y | B (text); Y | R3S root 1 and RS `--letters B` exit 0 |
| 53 | part1b_per_value | y | B | printed two-value R3 command is not the one run (M2) |
| 54 | at21_per_value | y | B | R3A + `--root -` exit 1 AT21 today; RA + `--root -` w/o letters exit 1, option (2) "without" form |
| 55 | lost_root_letters_values | y | B | R3 `root --held @0` exit 0 today, all 7 seats compromised |
| 56 | at34_text | y | B (text) | |
| 57 | at87_text | y | B (text) | |
| 58 | gone_seat_why_root_letters | y | B (text); Y | `fj3_destroyed_root_letters_rerun` pattern exit 0 |
| 59 | at47_line10_root_letters | y | B (text); Y | line 10 prints today for N and RN; re-run with the flag exit 0 + AT28 |
| 60 | at47_root_line_last_value | y | B (text); Y | `fj3_at47_root_line_runs` pattern |
| 61 | page_adding_a_person_step_3 | y | B (text) | planned run in FOLLOWUP (28) |
| 62 | page_replacing_a_seat_flags | y | B (text) | FOLLOWUP (29) |
| 63 | page_first_steps_root_letters | y | B (text) | FOLLOWUP (30) |
| 64 | page_root_plate_stolen_step_1 | y | B (text); Y | R3 `root --held @0` + two values (union today) exit 0 |
| 65 | page_kept_as_lost_root_letters | y | B (text); Y | R3 `--destroyed root --held @0` + values exit 0 today |
| 66 | page_journal_setup_flags | y | B (text) | "not printed" (journal line) |
| 67 | flag_grown_none_create | `--grown` new | B | |
| 68 | grown_value_refused | | B | `--grown ""`: position lookup works for an empty value (`arg_position`, common.rs L411) |
| 69 | grown_twice_refused | | B | |
| 70 | flag_grown_none_lost | | B | |

**Item 4 (printed rows).** All 32 have a planned run that takes the printed text, not a retyped
command: 20 in TRACE, 12 in the `w14s1-runs-owed` items ((2), (12)-(15), (17), (23), (24), (28)-(30),
(32)); the plan-written ones name fixtures that exist (`rsa` for (17), `fj3_refuse_at34/87`, `rh` for
(2)). One gap in the runs-lint sense: row 53 (M2).

## Findings

### I1 [spec] Row 15 `w14s1_hdr_horizon_too_small_after_high_bit`, third clause: no input can produce the pin
Location: TRACE L7199 ("a header that ends after the 5 low bits (10, then 20): refused 'the card header
ends inside its horizon field'") and the spec sentence it pins (§3 *Horizon*, L11401-L11404: "a header that
ends after the 5 low bits is refused as "the card header ends inside its horizon field", whatever they
hold, the high bit being the field's").

Failure scenario. A header is read from whole 5-bit symbols (`header::decode_inner`, header.rs L1178-1188;
`card::decode_card_bits` "read from the run zero-filled to a symbol boundary", card.rs L1329+). The
version (3 bits) and the 8 card flags come first, so the 5 low bits end at bit 16; any stream that
holds them is at least 4 symbols (20 bits) and so always holds bit 17, the high bit. A header cannot
end between the two parts. Measured in the scratch copy with the stage 1 header change (5 low bits then
the high bit, field name "horizon"), `m4_common::Bits`, version + flags with the horizon flag, then the
5 low bits, 4 symbols:

| input | result |
|---|---|
| low 10, fill 0 | "a horizon of 10 years is refused…11 to 63" (the fill is the high bit 0) |
| low 10, fill 1 | "ends inside its shape flags field" (horizon 42 valid, the next field cut) |
| low 20, either fill | "ends inside its shape flags field" |
| 3 symbols (any low bits) | "ends inside its horizon field" (the 5 low bits themselves are cut: the old behaviour) |

The row's "(10, then 20) ... ends inside its horizon field" is thus unproducible; a Sonnet implementer
writes the test, sees "a horizon of 10 years" or "shape flags", and has to stop. The same sentence in the
spec describes a rule with no reachable case. (Builds that follow Build impact (3) literally name the
second read "horizon high bit", which no input reaches either; r1 M3 only questioned that name.)

Exact fix. Spec §3, replace "a header that ends after the 5 low bits is refused as "the card header ends
inside its horizon field", whatever they hold, the high bit being the field's" with: "a header cut inside
the field's 5 low bits is refused as "the card header ends inside its horizon field", as before; no
header ends between the two parts (a header is read from whole 5-bit symbols and its 5 low bits end at bit
16, so the high bit is always there, a zero-filled one reading as 0)". TRACE row 15, replace the third
clause with: "a 3-symbol header with the horizon flag set (cut inside the 5 low bits): refused "the card
header ends inside its horizon field"; a 4-symbol header whose 5 low bits are 10, zero-filled: refused
"a horizon of 10 years is refused: …" (the fill is the high bit 0)". Build impact (3): read both parts
under the field name "horizon" (this also closes r1 M3).

### Minor (likelihood test: fails closed, no printed command fails as printed, and each needs the conditions listed)
- **M1** Rows 21, 23, 25, 28, 30, 42, 50-52, 54, 55, 64 [spec]: R3's stdin is "FX3 then FX4", while the
  block defines "every root on stdin as `fj2_common::fx_stdin` gives it"; two `fx_stdin` calls put the
  device label between the roots (measured: exit 1, "root 2 is not a 24-word English root"). The right helper exists: `fj2_common::rj_stdin()`
  (L705), and R3 is the existing `rj()` (L710). Fix text: "R3 is `fj2_common::rj()`; its stdin is
  `fj2_common::rj_stdin()`". Conditions: a literal reader of the stdin sentence, a failure the first RED
  run shows.
- **M2** Row 53 [spec, fold r1]: the run is `fj3_at47_part1b_without_root`'s one-root variant (`1:B,D`);
  R3's printed two-value AT47 command (the row's subject) is never run. Conditions: a two-root set, a stolen
  root plate, and a two-value command that breaks only in `create`'s successor path (the two values do run
  in rows 48 and 55).
- **M3** Row 24 [spec]: J4's hot seat letter is I (`rh` output "letter I"), not in the root mask {B, D}, so
  "other than the hot seat" cannot change `--letters B,D`: the clause has no failing input in the row.
- **M4** Row 46 [spec]: "`chain_text::at26b` given two values" has no decided signature (today
  `at26b(root_letters: &[u8], seats: &[u8])`, chain_text.rs L2013; Build impact (6) lists its text but not
  its parameters). Fix text: "`at26b(values: &[(Option<usize>, BTreeSet<u8>)], seats: &[u8])`, `values`
  printed as part 1b prints them".

### Nit
- **N1** Row 14: the pinned message is the tail of "cannot write the header: horizon 64 does not fit 6
  bits" (error.rs L3527); say "contains".
- **N2** Rows 41 and 69: "as `api_parity.rs` calls the library" points at a private helper (`parity`,
  api_parity.rs L73, big-stack thread, `mr_codec::par::STACK_BYTES`); a refusal at step 1 needs no big
  stack, so a plain `std::thread::Builder` call suffices; the row could say so.
- **N3** Row 4 last clause: with a single-letter `grown_probe`, "a miss at B's index (270081) leaves D at
  270045" is vacuous (D's search stops at 270045 before 270081); it cannot fail.

## Ungraded, outside S1
- Row 18 says "exactly those four files changed"; the change set is three added, one modified
  (`m4_hdr_vec_horizon_10_refused`), one deleted (`m4_hdr_vec_floor_flag_refused`) and `manifest.json`; the
  mechanism is r1 M6 (deferred, row text unchanged by folds r1-r3).
- Deferred minors re-graded in text the folds touched: none is now C or I; r1 M3 (the high bit's field
  name) is closed by I1's fix.
