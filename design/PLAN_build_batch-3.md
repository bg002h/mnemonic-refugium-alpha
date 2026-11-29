# Build plan: mr-batch-3 (one Critical and five Importants), slim

**What this is.** The build plan for spec §13, "mr-batch-3: one Critical
and five Importants" (`design/SPEC_refugium_mr1.md`), its items (1),
(3a), (4), (5), (6) and (7), the sections they edit (§4 *Admission*, §5c
(d), §5d *`--seat-check` in a chain run*, AT4 and AT5, §7
`--seat-check`, `--network` *The tip in a rerun* and `upgrade`), errata
E61, and TRACE section "mr-batch-3: one Critical and five Importants
(spec)". It is the first **slim** plan (RULES "Amended", 2026-10-28): it
gives the step order, the RED rows with their expected output, the tests
that change, the coverage map and the gate. It carries **no code**: the
builder (Sonnet, xhigh) writes the code with its own judgement and
**stops and asks** on any product point the spec does not decide (§9).
The spec is normative: where this plan and the spec disagree, this plan
is wrong.

**Status.** Written against spec PR #118's GREEN head `532a6354` (branch
`spec/batch-3`, held, never rebased), on branch `plan/batch-3`. Every
spec line, TRACE row, test, path and function this plan names was
resolved there (author report `design/agent-reports/batch-3-plan-author.md`).
The build starts after this plan's review closes at 0 Critical / 0
Important.

**Notation.** «…» is text copied from the spec or TRACE (the gate,
§8, checks that each occurs there). "…" is text this plan's author
measured at `532a6354` with a throwaway test (fixtures as TRACE builds
them), or a name. Fixture names (CO, COA, COnA, RB, RB′, F2r0, XP0, XP0′,
L, M0, M1, XP2, U5P, U5S, U5F, HP, R(c; c1), XO, XK, XM, COIN0, AX) are
TRACE's (section "mr-batch-3", *Fixtures*). A row's TRACE Rule cell is
its whole expected output; this plan quotes the decisive lines.

## 1. Scope, base and inputs

- **Items.** Spec §13 *Build impact* (1) to (9), each a line of FOLLOWUPS
  `mr-batch-3-build-impact` (`owed-to-build`); FOLLOWUPS
  `mr-batch-3-runs-owed` (16 owed lines); the six item entries
  `mr-batch-3-at5-unchecked-export` (C), `mr-batch-3-at4-kept-record`,
  `mr-batch-3-extra-plate-value-later-card`,
  `mr-batch-3-funded-unsearched-key-check`,
  `mr-batch-3-verify-hot-key-coin-loop`, `mr-batch-3-rerun-names-tip`;
  and spec review r2 M-1 (FOLLOWUPS `mr-batch-3-spec-r2-deferred-minors`),
  pre-answered by rows (step 6c). §7 maps each to the step that closes it.
- **Base.** Branch `build/batch-3` from this plan's head; worktree
  `/scratch/code/shibboleth/mr-b3-build` (never under `/tmp`); target
  `CARGO_TARGET_DIR=/scratch/cache/batch-3-build-target`. Master is
  `dd7cf5c7`, the spec's base; the build PR targets master and is never
  rebased.
- **The base's suite** (measured at this plan's head; the gate's
  nextest step, §8): every test passes, none red by design (spec §13
  *Tests that change*: "Red by design at this PR's head: none").
- **Toolchain.** `/usr/bin/cargo` (Arch) ignores `rust-toolchain.toml`
  (1.85.0; papercuts 2026-10-01): every cargo command runs with
  `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH`,
  and `cargo clippy --version` prints "clippy 0.1.85 (4d91de4e48
  2025-02-17)". The gate sets both, and `MR_REQUIRE_TOOLS=1`,
  `MR_REQUIRE_SHELLS=fish,zsh` and `CARGO_TERM_COLOR=never`. Never
  `--release`.
- **No wire change, no card or set id change, no dependency change, no
  CI file change, no new flag.** No `mr --help` text and no `mr procedure`
  page changes (spec §13 Build impact (8), measured there).
- **New file.** `crates/mr-cli/tests/b3_items.rs`, with its
  `#[path = "b3_items.rs"] mod b3_items;` line in
  `crates/mr-cli/tests/all.rs` (step 1; `every_test_file_is_listed`).
  Every new row's test is in it. Its fixtures come from `fj1_common`,
  `m13a_common`, `m13b_common`, `m11_common` and `root_fixtures` (`use
  crate::…;`). A helper another file keeps private is made `pub(crate)`
  in its file and used, not copied (TRACE *File*): `p13s_items.rs`'
  `s2_pb`, `s2_add_co`, `s2_rb`, `s2_rb_typo` (steps 1 to 3), `s5_x_args`,
  `s5_x_keys`, `s5_coin_paths`, `s5_run` (step 6a); `jf8_pr64.rs`'
  `seed_a`, `child_of`, `oh_hot` where a row needs them beside the
  public `parentage_fixture` and `sitting` (step 5); `pr54_build.rs`'
  `coin0` (step 6b).
- **Test seams.** Every row runs the `mr` binary of this build through
  the existing helpers (`fj1_common::run`, `m11_common::mr`,
  `m13b_common::Up::run`); every `mk encode` a row runs is computed in
  process (`fj1_common::plate_of`); no row reaches a node, a network or
  an installed `mk`. Fixtures only as TRACE builds them, with D1.

## 2. Decisions this plan makes (process only; none is a product point)

- **D1. COIN0's seeds are `SeedSpec::tag(i, m11_common::TAG)`, i 0 to
  2**, the owners of `pr54_build::coin0`'s card (`m11_common::Fx`) and
  of pr54's own `export` run. TRACE's *Fixtures* line says
  `m13b_common::TAG`: a transcription defect. Measured at `532a6354`:
  with `m13b` seeds `mr address <COIN0> --network signet --epoch 0
  --slot 0 --index 0 --height 323000 --time 1793000000` exits 1, "mr:
  seat @0, letter A: no given seed has its fingerprint; seed 1 has this
  letter but fp 472e815c, not the card's 5bd0c5f2: …"; with `m11` seeds
  it exits 0 (shape id cb627467), and on `--network main` with the tip
  972000/1793000000 it prints TRACE's «address (receive, index 0, shape
  0 (id cb627467)): bc1qu3w0hrdanfqqxw76fy45rqhhzyp8vnq6uwf8e76hdp088e9lm9dqh6msc5».
  Step 6b's RED commit corrects TRACE's COIN0 line to `m11_common::TAG`.
- **D2. The rows this plan adds** (eight, §5 "plan" rows: two pre-answer
  r2 M-1, six cover a spec sentence no TRACE row asks) go into TRACE's
  B3 section, after its 17 rows in step order, in the RED commit of
  their step, as the batch-2 and W-14 stage-1 plans' rows did: Spec §,
  Line (the spec line holding the quote), Quote, Kind, Phase B3 and Gate
  as §5 gives them, the Rule cell this plan's expected output. Each gets
  its `scripts/trace-runs-rows.txt` line with the class §5 gives. The
  four "printed" plan rows (`b3_rerun_tip_test_network_forms_text`,
  `b3_rerun_tip_bare_verbs_text`, `b3_rerun_tip_export_coin_warning_text`,
  `b3_rerun_tip_export_mixed_text`) follow partial-command advice, class
  (P) as `mr-batch-3-runs-owed` defines it (its items (17) to (20)):
  where `trace-runs-check.py` reports such a row "runs nothing printed",
  its RED commit adds `["<row>", "runs nothing printed"]` to
  `scripts/trace-runs-allowlist.txt`, in the B3 block, in name order
  (`CLAUDE.md`'s third exception). No plan row adds any other allowlist
  line.
- **D3. A test that changes only by a signature moves with the
  signature.** The RED commit makes the signature change with today's
  output (the new parameter unused), so the RED compiles and fails only
  where §4 says; the GREEN uses it. This covers `fj1_add_at5_text` and
  `fj1_succ_at4_at5` (step 1) and, only if the build changes a signature
  they call, `jf10_coin_type_warns_not_refuses`,
  `m10a_seat_set_aside_print` and `jf10_check_card_network_cases` (step
  6, each passing its no-tip value, its expected text unchanged).
- **D4. Commit shape per step:** `mr-batch-3 RED <n>: …` (the step's
  rows, the tests that change, the step's TRACE and list edits); for
  step 1 only, `mr-batch-3 golden 1: …` (D5); then `mr-batch-3 GREEN
  <n>: …` (the code, and each FOLLOWUPS line the step closes set to
  `closed (GREEN <n>)`). The RED commit drops each new row's owed
  "test not found" line from `scripts/trace-runs-allowlist.txt` (the
  test exists from then on, so the line would be stale) and, only for a
  row `mr-batch-3-runs-owed` marks (P) that the check then flags,
  puts its `runs nothing printed` line in its place, or, for D2's four
  plan rows (runs-owed (17) to (20)), which have no owed line, adds it.
  Step 8 writes every
  GREEN's sha into FOLLOWUPS.
- **D5. The fj3 golden** (`crates/mr-cli/tests/fj3_base/kits.json`):
  its own commit between RED 1 and GREEN 1, writing the four new hashes
  spec §13 gives (copied from the spec, not recaptured), so
  `fj3_kit_outputs_gain_only_j3_lines` is red until GREEN 1 and then
  proves the code prints the spec's AT5 text. `git diff --stat` of that
  commit: one file, 4 insertions, 4 deletions.
- **D6. Item (7) in three steps** by verb group (6a `create`, 6b
  `address`, `member` every form and `current`, 6c `export` given
  `--height`), so each step's rows assert only on what exists by then.
  Build impact (6) closes at GREEN 6c.

## 3. Pre-answered for the builder (do not stop on these)

Each open `deferred-minor` item batch 3 carries is **not this build**,
except where a step rewrites its text: there the builder prints that
text as the spec gives it and does nothing more for the item.

| Entry | Item | Here |
|---|---|---|
| `mr-batch-3-grade-deferred-minors` | (2) AT4's gap in `member` | step 1 rewrites AT5: as the spec gives it |
| | Also, `render.rs:494` "give its seed" | not this build |
| `mr-batch-3-spec-r1-deferred-minors` | M-1 (`b3_at4_kept_record_runs` without @1) | step 2 rewrites AT4: as the spec gives it; the row as TRACE gives it |
| | M-2 (item-(7) reruns not followed) | step 6 rewrites the texts: as the spec gives them; no row beyond §5's |
| | M-3 (kits printed before the build) | step 1 rewrites AT5: as the spec gives it |
| `mr-batch-3-spec-r2-deferred-minors` | M-1 | pre-answered: rows `b3_rerun_tip_export_coin_warning_text` and `b3_rerun_tip_export_mixed_text` (step 6c) |
| | M-2 (secret handling, never gating) | step 2 rewrites AT4: as the spec gives it |
| | N-1 (`p13s_at4_text`'s TRACE span) | not this build |
| `mr-batch-3-plan-r1-deferred-minors` | M-1 to M-6, N-1 to N-3 | not this build |
| `mr-batch-3-plan-r2-deferred-minors` | M-1 to M-3, N-1 to N-4 | not this build |
| `mr-batch-3-plan-r3-deferred-minors` | M-1 | not this build |
| `mr-batch-2-build-r1-deferred-minors` | S1 M-1, S1 M-3, S2 M-1, S2 M-2, S2 N-1, S3 M-2, S3 N-1 | not this build |
| | S1 M-2 (the `00000000` filter, no row) | step 1 passes the same list to `at5`: unchanged, as the spec gives it |
| | S3 M-1 | closed by `b3_verify_hot_key_coin_runs` (GREEN 5 marks it) |
| `mr-batch-2-spec-r3-deferred-minors` | M-1, M-2 | step 2 rewrites AT4: as the spec gives it |
| | M-3 (regraded I) | is item (4): closed with `mr-batch-3-at4-kept-record` (GREEN 2) |

## 4. Steps

Every step: write the RED commit and run the gate (§8) once; the
step's new rows fail for the reason given (paste each failing
assertion's first line), every other test passes except the step's
tests that change, which fail as listed. Then the GREEN: every test
passes, and for each of the step's rows the builder applies its mutant
(§5) to the code, runs that row by exact name (`cargo nextest run
--locked -E 'test(/(^|::)<row>$/)'`), shows it FAIL, and reverts; the
GREEN commit message carries the gate's summary line and one line per
mutant. The gate exits 3 ("only owed items outstanding") after GREENs
1 to 6b, and 0 after GREEN 6c, after step 7's run and after step 8:
once RED 6c has written the last rows and dropped the last owed lines,
nothing is owed (gate steps 3 and 10 are its only OWED steps).

### Step 0: worktree, base, re-check

- `git worktree add -b build/batch-3 /scratch/code/shibboleth/mr-b3-build
  <plan head>`; `git fetch origin`; `git merge-base --is-ancestor
  origin/master HEAD` exits 0 (master `dd7cf5c7`), else stop (the
  coordinator merges master in).
- The spec has not moved: `git diff 532a6354 HEAD --
  design/SPEC_refugium_mr1.md` is empty; the md-codec rev in
  `Cargo.lock` is `6cf6599ab71eb37adef836641095fb3c8756784f`; toolkit
  `origin/master` is `eddc20f789714011b667c0cba9b7673f455650f7` (else
  record the new sha for step 7).
- Run the gate once: exit 3, nextest all passed, step 3 OWED (every
  new row MISSING) and step 10 OWED (the 16 owed `"test not found: b3_`
  lines and the 2 B3 quote-allowlist entries), every other step PASS.

### Step 1: item (3a), AT5's passphrase route (the Critical; Build impact (2))

- **RED 1.** Create `b3_items.rs` and its `all.rs` line. Rows
  `b3_at5_unchecked_text` (FAILS: today's lines lack «; the seats whose
  master fingerprint this card declares are») and `b3_at5_unchecked_runs`
  (PASSES at RED: it pins the unchanged route the new text prints).
  `chain_text::at5` gains its last parameter `fp_seats: &[u8]`, unused
  (D3); `app/create/chainrun.rs` passes the list it passes to `at4`.
  Tests that change: `fj1_add_at5_text` (its two `at5(…)` calls gain
  `&[0, 3]` (A) and `&[0, 1, 2, 3]` (SA)), `fj1_succ_at4_at5` (its
  `at5(…)` call gains `&[0, 1, 2]`); both pass at RED and GREEN (they
  compare the CLI with the library).
- **golden 1** (D5). `fj3_base/kits.json`: `run/a`, `run/ah`, `run/s`,
  `run/s0` take spec §13's new hashes (b632f93a…, 6ba34380…, d487f9fa…,
  73bf2c0b…, written in full from §13). `fj3_kit_outputs_gain_only_j3_lines`
  fails until GREEN 1.
- **GREEN 1.** `at5` prints §5d AT5's clause, <FP_SEATS> formatted as
  `at4` formats it, on every AT5 line. Closes Build impact (2),
  `mr-batch-3-at5-unchecked-export`, runs-owed (3), (4).

### Step 2: item (4), AT4's kept-record route (Build impact (3))

- **RED 2.** Rows `b3_at4_kept_record_text` (FAILS: COnA's line holds
  «if it is not among them, take no address here with that seed») and
  `b3_at4_kept_record_runs` (FAILS: its `mr verify` span begins after
  «for the hot seat, add "SEAT=RECORD"», which today's line lacks), plan
  row `b3_at4_at5_hot_seat_text` (FAILS: AT4's hot-seat lines hold
  today's clause).
  Tests that change: `p13s_at4_text` (`S2_AT4` takes §5d AT4's new
  passphrase clause, its last instruction included; FAILS at RED);
  `s2_verify_words`' anchor «otherwise add "SEAT=RECORD"» becomes «for
  the hot seat, add "SEAT=RECORD"», so `p13s_at4_passphrase_runs` and
  `p13s_at4_passphrase_unchecked_runs` FAIL at RED and pass at GREEN,
  unedited otherwise. TRACE: `p13s_at4_passphrase_unchecked_runs`'
  Quote becomes «take no address here with that seed» (Line: the spec
  line holding it); drop its entry from `scripts/trace-quote-allowlist.txt`.
- **GREEN 2.** `chain_text::at4` prints §5d AT4's passphrase clause; its
  signature is unchanged. Closes Build impact (3),
  `mr-batch-3-at4-kept-record` (and `mr-batch-2-spec-r3-deferred-minors`
  M-3 with it), runs-owed (5), (6).

### Step 3: item (1), a label's value ties the same chain key (Build impact (1))

- **RED 3.** Rows `b3_extra_plate_later_card_runs` (FAILS),
  `b3_extra_plate_later_card_guards` (FAILS: (d) and (e) through
  `address` give the untied line), plan rows
  `b3_extra_plate_later_card_for_spend_runs` (FAILS) and
  `b3_extra_plate_later_card_export_unchanged` (PASSES: a control).
- **GREEN 3.** mr-codec `app/seat.rs` computes, from the values naming
  another card given (`other_cards_checks`), the seats each ties (seat
  number, letter, origin path, xpub); `address`, `member` (every form)
  and `verify` apply them to the positional seating before its untied
  refusal or `verify`'s closing line; `address` (`app/address.rs`) and
  `member` (`crates/mr-cli/src/member.rs`) call `other_cards_checks`
  before `seat::run`. `export` unchanged. No printed text changes.
  Closes Build impact (1), `mr-batch-3-extra-plate-value-later-card`,
  runs-owed (1), (2).

### Step 4: item (5), `upgrade`'s unsearched funded remedies (Build impact (4))

- **RED 4.** Rows `b3_upgrade_funded_unsearched_key_text` (FAILS),
  `b3_upgrade_funded_unsearched_key_runs` (PASSES: controls), plan row
  `b3_upgrade_funded_unsearched_md1_keys_text` (PASSES: control). Tests
  that change: `jf16_upgrade_unsearched_seatings_said` (its first funded
  `has` becomes §13's «the rule's seating derives this address at no
  index 0 to 999 of either chain, and other seatings of these keys were
  not searched (more than 6 seats): check `--funded-address`, `--index`
  and that `--keys` holds this wallet's keys» … text, whole as §13 gives
  it; its `lacks` unchanged) and `jf16_upgrade_unsearched_bindings_hint_gated`
  (its funded `has` becomes §13's text from «other seatings of these
  keys were not searched (more than 6 seats): check `--keys`' `@i=`
  bindings, `--funded-address`, `--index` and that `--keys` holds this
  wallet's keys»); both FAIL at RED.
- **GREEN 4.** `upgrade.rs` `check_witness`, the `(None,
  Witness::Funded { .. })` arm's `None if bindings` and `None` sub-arms:
  when `from_keys`, §13 item (5)'s two texts, <k> being `check_keys`
  without its leading "check ", the pointer from
  `error::SEAT_KEY_POINTER`; without `from_keys`, today's. Closes Build
  impact (4), `mr-batch-3-funded-unsearched-key-check`, runs-owed (7).

### Step 5: item (6), `verify`'s parentage text at the other coin type (Build impact (5))

- **RED 5.** Rows `b3_verify_hot_key_coin_text` (FAILS) and
  `b3_verify_hot_key_coin_runs` (FAILS: the row requires the printed
  line to hold «export the hot child's records again at the paths this
  line names for them» before it follows either branch). Tests that
  change (codec): `jf8_pr64_14_a_testnet_record_on_a_mainnet_run_is_named_so`
  (its expected error becomes §13's text, from «`--hot-key` record 1 is
  at m/86'/1'/0', a path the record does not use» to «rerun with
  `--network signet`, `--network testnet` or `--network regtest`») and
  `jf8_pr64_14_a_mainnet_record_on_a_test_network_run_names_mainnet` (its
  `ends_with` becomes §13's text from «only: m/86'/0'/0' is this
  record's path on mainnet» to «rerun with `--network main`»); both FAIL
  at RED. TRACE: `p13s_hot_key_coin_runs`' Quote becomes «in `create`
  the part after "this record's path" reads» (Line: the spec line
  holding it), its quote-allowlist entry dropped;
  `p13s_hot_key_coin_text`'s Rule clause «`verify`'s parentage check
  keeps …» (spec §13 Build impact (9)), to the end of the cell, becomes
  "`verify`'s parentage check: `b3_verify_hot_key_coin_text` (mr-batch-3
  item (6))".
- **GREEN 5.** `plates.rs` gains `pub fn verify_hot_key_coin_remedy(coin:
  Option<u32>) -> &'static str` (§5c (d)'s `verify` texts after "this
  record's path "; `Some(0)` the mainnet text, every other value the
  test-network text); `hotrecord::check_paths` uses it when `create` is
  false; `hot_key_coin_remedy` and `coin_remedy` keep their other
  callers. Controls unchanged: `jf8_pr64_14_a_path_no_network_uses_keeps_the_plain_text`,
  `pr51_check_d_two_records_one_path_refused`,
  `jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so`
  (`create`'s). Closes Build impact (5), `mr-batch-3-verify-hot-key-coin-loop`,
  `mr-batch-2-build-r1-deferred-minors` S3 M-1, runs-owed (8), (9).

### Step 6a: item (7) in `create` (Build impact (6), part)

- **RED 6a.** Rows `b3_rerun_tip_create_text` (FAILS) and
  `b3_rerun_tip_create_runs` (FAILS: it takes `--height` and `--time`
  from the printed line, which today's lacks). Test that changes:
  `jf6_m_ab_n1_create_names_both_remedies_when_the_network_is_in_doubt`
  (its `has` becomes §13's «it is this seat's path on mainnet, while the
  other keys are on a test network: {KEEP_NETWORK}; or, if this wallet is
  on mainnet, rerun with `--network main` and a mainnet tip in
  `--height` and `--time`, and export the other keys again there»;
  FAILS at RED).
- **GREEN 6a.** `create`'s per-key hint and odd-key hint give texts (a)
  and (b) in the tip form. How the verb's form reaches `coin_remedy` and
  `coin_rerun_alternative` is the build's.

### Step 6b: item (7) in `address`, `member` (every form) and `current`

- **RED 6b.** D1's TRACE fix. Rows `b3_rerun_tip_read_text`,
  `b3_rerun_tip_read_runs`, `b3_rerun_tip_coin_warning_text`,
  `b3_rerun_tip_coin_warning_runs` (each FAILS: the tip verbs print the
  bare forms; the `_runs` rows cannot take a tip from the printed line),
  plan row `b3_rerun_tip_test_network_forms_text` (FAILS) and plan row
  `b3_rerun_tip_bare_verbs_text` (PASSES: a control).
- **GREEN 6b.** Texts (a) to (d) (`coin_remedy`, `coin_rerun_alternative`,
  `network_note`, `card.rs` `Warning::CoinType`) in the tip form in
  `address`, `member` (every form, `--for-spend` included), `current`
  (and `upgrade`, wherever it prints one); `without_rerun` strips both
  forms of (a) to "on mainnet" or "on a test network"; `is_rerun_note`
  matches (c)'s tip form; the bare forms stay in `verify`,
  `lost-or-stolen`, `decode` and every other verb; the TLV refusal
  (`Error::TlvHandoutNetworkNotGiven`) unchanged (controls
  `pr35_tlv_handout_vec_partly_keyed_refused`,
  `pr35_tlv_handout_vec_fully_keyed_refused`,
  `pr35_tlv_handout_vec_fully_keyed_signet_handed_out`).

### Step 6c: item (7) in `export` given `--height` (B3-MD1 (c); r2 M-1)

- **RED 6c.** Rows `b3_rerun_tip_export_runs` (FAILS (i)), plan rows
  `b3_rerun_tip_export_coin_warning_text` and
  `b3_rerun_tip_export_mixed_text` (each FAILS (i)). Test that changes:
  `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout`
  (its `RERUN_TEST`, in the stderr warning and in the stdout seat line,
  gains « and that network's tip in `--height` and `--time`»: 9a's own
  two expectations change, the shared `pub const RERUN_TEST` stays as it
  is, since `jf8_e_pr67.rs` reads it; FAILS at RED). Controls unchanged: `pr54_export_coin_type_warning_tagged_per_card`,
  `jf6_m_ab_n1_verify_names_both_remedies_when_the_network_is_in_doubt`.
- **GREEN 6c.** `export` prints the tip forms when its run is given
  `--height` (and `--time`), the bare forms otherwise (`--epochs`, or no
  tip on a card with no epoch axis). Closes Build impact (6) and (7),
  `mr-batch-3-rerun-names-tip`, `mr-batch-3-spec-r2-deferred-minors`
  M-1, runs-owed (10) to (20).

### Step 7: the toolkit manual's `mr` chapter (Build impact (8))

In `bg002h/mnemonic-toolkit`, branch `build/mr-batch-3-manual` from
`origin/master` (`eddc20f7`, step 0), worktree
`/scratch/code/shibboleth/mt-b3-manual`. In
`docs/manual/src/40-cli-reference/45-mr.md` (line numbers at
`eddc20f7`), each changed text quoted exactly as the spec gives it:

| Where | Change |
|---|---|
| L6597-L6607, **What `create` prints for a later card** | AT4's text block (L6600) and AT5's (L6604) take §5d's texts; the paragraph after them (L6607) says the AT5 clause from "; the seats whose master fingerprint this card declares are" to "until `mr` takes passphrases" is printed on every AT5 line, <FP_SEATS> as AT4's (items (3a), (4)) |
| L4129-L4138, `mr create`'s coin-type paragraph | "it is this seat's path on a test network: rerun with …" and its mainnet twin take text (a)'s tip form (item (7)) |
| L4378-L4392, `mr upgrade`'s witness remedies | the unsearched funded remedies past 6 seats name the key check as §7 `upgrade` gives them (item (5)) |
| L40, *Conventions*, the Network row | its quoted reruns (the run's line (c), a seat's (a), the other remedy (b), the coin-type warning (d)) say that `create`, `upgrade`, `address`, `member`, `current`, and `export` given `--height`, print the tip forms, and `verify`, `lost-or-stolen`, `decode` and `export` without `--height` the bare ones (item (7), B3-MD1 (c)) |
| L4899, `mr export`, the coin-type warning | quoted to "…" today; if extended, `export`'s tip form with `--height` |
| every other line | grep the chapter for each old text §13 changes; change each hit |

Then run the toolkit's `manual` workflow as CI does: `make -C
docs/manual audit …` and `bash ci/doc-flag-lint.test.sh` (its
mutation test), or green CI on the toolkit PR head (RULES "Build gate
= full CI"); and this repo's gate with `TOOLKIT_LINT_REV=<toolkit
branch head>` (§8 step 14). Open the toolkit PR as a draft. Build impact
(8) closes when that PR merges and `ci/toolkit-manual.rev` moves (the
landing's, §10).

### Step 8: bookkeeping and the phase close (Build impact (9))

- TRACE's *Counts per phase*: a phase row **B3** ("mr-batch-3 build:
  AT5's and AT4's passphrase routes, a label's value tying the same
  chain key, `upgrade`'s unsearched funded remedies, `verify`'s parentage
  text at the other coin type, the tip in a rerun"), **25** rows: D 0, P
  6, W 5, O 14, F 0, V 0, A 0, gated "—", 0; the Total row 3,629 to
  **3,654** (P 1,440, W 149, O 944); and the paragraph "**mr-batch-3
  build** (spec §13; plan `design/PLAN_build_batch-3.md`; RED `<RED 1>`,
  last GREEN `<GREEN 6c>`) adds 25 rows (P +6, W +5, O +14) in a new
  phase row B3: … the Total 3,629 to **3,654**. …", shaped as batch 2's.
- FOLLOWUPS: each `closed (GREEN <n>)` gets its sha; Build impact (9)
  `closed`; runs-owed's closing check: `grep -c '"test not found: b3_'
  scripts/trace-runs-allowlist.txt` prints 0, and each line `git diff
  <plan head> -- scripts/trace-runs-allowlist.txt | grep '^+\['` prints
  is `["<row>", "runs nothing printed"]` for a (P) item of
  `mr-batch-3-runs-owed`, (17) to (20) included.
- The gate exits 0 (§8). Commit `mr-batch-3: bookkeeping and the
  phase-close gate`, the gate's summary in its message. Then the
  coordinator's whole-diff review.

## 5. The rows

Each new row: fixture and command, expected output, its state at the
RED commit, and the mutant (a plausible wrong implementation) it must
catch. TRACE rows: the Rule cell at the line given is binding; plan
rows: the text here is binding and becomes the TRACE Rule (D2).

**Step 1**
- `b3_at5_unchecked_text` (TRACE L7561). COnA's two AT5 lines each hold
  the clause from «; the seats whose master fingerprint this card
  declares are none; at a seat not among them nothing checks a new
  export's passphrase» to «until `mr` takes passphrases; for another
  member» whole, once, right after «give the plate it prints in the
  record's place»; COA's two hold it with «are @0 and @2;»; each line is
  otherwise today's, byte for byte. Mutant: `chainrun.rs` passes every
  seat of the card, not those with a declared fingerprint (COA would
  print "@0, @1 and @2"; measured, COA's `card_seats().fingerprints` is
  "[Some(1b2d827a), None, Some(c022b94b)]").
- `b3_at5_unchecked_runs` (TRACE L7562). COnA's seat @2 AT5 command,
  KIT_PLATES "@0=<RB>": exit 1, «mk encode --xpub tpubDCnNZtA1GoJkgADUpHPpeazBYpftbNpte4wJUF9WSnLNQVuqjENzbFtrMfxCgEyNXtKQ7VbsXhXa7rcz4p1rwBW4WsQKDS5NdwVTZvYphLN --privacy-preserving --origin-path "m/270028'/1'/0'" --policy-id-stub a235ee75»;
  its plate: exit 0, «policy (for registration on a signer holding seat
  @2):», «policy key @0: tpubDCnNZtA1GoJkgADUpHPpeazBYpftbNpte4wJUF9WSnLNQVuqjENzbFtrMfxCgEyNXtKQ7VbsXhXa7rcz4p1rwBW4WsQKDS5NdwVTZvYphLN»,
  stderr «seat 0: plate 1 carries no master fingerprint: a signer
  holding it cannot register this policy; give its seed»; RB′'s leg as
  TRACE. Mutant: `member` refuses a plate with no master fingerprint at
  a seat the card declares none for (a code "fix" the spec does not
  make): the kept record's plate exits 1.

**Step 2**
- `b3_at4_kept_record_text` (TRACE L7563). COnA's AT4 line holds the
  clause from «a seed with a passphrase cannot be given here» to «`mr
  member` run,» whole, <FP_SEATS> "none", holding «RECORD is instead the
  device record this kit keeps for that seat, never a new export» and
  «except each device record this kit kept before this run», lacking
  «if it is not among them» and «keep none of these with this kit's
  seeds once»; COA's with "are @0 and @2". Mutant: item (4) without
  review r1 I-1 (the last instruction kept as today's).
- `b3_at4_kept_record_runs` (TRACE L7564). (1) `mr verify` with
  `--keys "@0=<RB>" "@2=<F2r0>"`: exit 0, «record 1 → seat @0,
  sc:152b-f288-07eb-111a-2a23-ff71-4218-a928», «record 2 → seat @2,
  sc:d37f-8abc-bee9-bf43-2f8f-21ea-3595-ddc4»; (2) `mr address`: exit 1,
  «mr: seat @0, letter B: no seed and no plate given (record 1 at its
  path confirms a seat a seed fills, and never supplies its key
  here)»; (3) with the minted plate: exit 0, «address (receive, index
  0, shape 0 (id f25a3090)): tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw»;
  RED leg «mr: seat @2 is not confirmed: give its device record,
  exported at m/270028'/1'/2', or mk1 plate with `--keys`, or your kit
  notes' `--seat-check` values». Mutant: `mr address` takes the kept
  record as the seat's key: step (2) exits 0 with no `mk encode`.
- **plan** `b3_at4_at5_hot_seat_text` (O; §5d AT5; Quote «is printed
  whole on every AT5 line, with or without a hot seat»; not printed).
  HNQ1 (`p13s_items.rs`' `s2_hnq(Some(&s2_hnq(None, rs)), rs)`, `rs`
  `alice=creator:B,D` `bob=heir:D`; set id ed2581feca3fa839, its shape 1
  using the hot seat; measured). Its two AT4 lines each hold the clause
  from «a seed with a passphrase cannot be given here» to «`mr member`
  run,» whole, as COnA's does, with <FP_SEATS> "@0, @1 and @2". Its two
  shape-1 AT5 lines (seats @0 and @1) hold the AT5 clause, with "are @0,
  @1 and @2;", whole, once, right after "exports at the hot seat's
  path", and its two shape-0 lines right after «give the plate it prints
  in the record's place». RED (measured): the AT4 lines hold «if it is
  not among them, take no address here with that seed». Mutant: the
  clauses printed only on lines of a shape without the hot seat, or the
  AT5 clause put before the hot-parent clause.

**Step 3**
- `b3_extra_plate_later_card_runs` (TRACE L7559). (a) «address
  (receive, index 0, shape 0 (id 2b996327)): tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw»;
  (b), (c) «seat @0: filled by plate 1, tied by `--seat-check`», (c)'s
  last line "verify: passed". RED: (a), (b) «mr: seat @0: filled by plate
  1, but nothing on this card ties this key to this wallet»; (c) «verify:
  passed, but seat @0 is only filled: ». Mutant: the ties applied in
  `verify` only: (a) and (b) exit 1.
- `b3_extra_plate_later_card_guards` (TRACE L7560). (d) «mr: seat @0:
  plate 1 has sc:793b-8bc2-d522-8580-f597-49fd-46ef-6c32, not
  `--seat-check` value 1: its key half differs, »; (e) «mr: seat @0: this
  run's keys give sc:1151-04f8-2aa8-6c82-89b0-12da-f715-2b42, not
  `--seat-check` value 1: the key half matches, but a key differs at
  another seat, »; (f) «warning: `--seat-check` value 1 names no card
  given here, so it checks nothing», then «mr: seat @0's plate carries
  no stub of this addendum's shapes: it was minted for the parent card;
  give the parent card with `--card`». Mutant: the tie computation
  skips a value that differs instead of refusing it by its half: (d)
  and (e) print the untied line.
- **plan** `b3_extra_plate_later_card_for_spend_runs` (O; §5d
  *`--seat-check` in a chain run*; Quote «`member` prints its output,
  exit 0, with "seat @<i>: filled by plate <k>, tied by
  `--seat-check`"»; not printed). `mr member <COA> --network testnet
  --epoch 0 --slot 0 --for-spend --seeds "<C>" "<F>" --keys "<XP0>"
  --seat-check L --card <CO> --height 1000000 --time 1900000000`: exit 0,
  its output (stdout and stderr) holding the line «seat @0: filled by
  plate 1, tied by `--seat-check`» and lacking "nothing on this card ties
  this key". RED (measured): exit 0, stderr's line "seat @0: filled by plate 1,
  sc:8ecd-fa30-d158-b4e6-a101-c0ec-a25e-9213 (nothing on this card ties
  this key to this wallet: …". Mutant: the ties applied in `member`'s
  hand-out path only.
- **plan** `b3_extra_plate_later_card_export_unchanged` (O; §13 item
  (1); Quote «`export` is unchanged»; not printed). `mr export <COA>
  --network testnet --seeds "<C>" "<F>" --keys "<XP0>" --seat-check L
  --card <CO> --height 1000000 --time 1900000000`: exit 0 (today and
  after, measured); stdout's seat @0 line after "card 1: set id
  e10cd16a10e650a3, card digest 215dbd4dca37b663" begins "seat @0:
  filled by plate 1, sc:8ecd-fa30-d158-b4e6-a101-c0ec-a25e-9213 (nothing
  on this card ties this key to this wallet:", and after "card 2: set
  id a8d0b1af514afae4, card digest 7efe56fbbb11dd61" reads «seat @0:
  filled by plate 1, tied by `--seat-check`». Mutant: the ties applied
  in a seating step `export` shares: card 1's line reads "tied by".

**Step 4**
- `b3_upgrade_funded_unsearched_key_text` (TRACE L7565; "not printed").
  U5P and U5F: exit 1, stderr's line exactly TRACE's, holding «check
  `--funded-address`, `--index` and that `--keys` holds this wallet's
  keys (an export made without the wallet's passphrase, or with a wrong
  one, is another key: see "If a seat's key is in doubt" in `mr
  --help`); if they are right, `upgrade` works only when the funded
  seating is the one the rule gives»; U5S the same with «check `--keys`'
  `@i=` bindings, `--funded-address`, `--index` and that `--keys` holds
  this wallet's keys». RED: «check `--funded-address` and `--index`; if
  they are right». Mutant: only the `None` sub-arm gains <k> (U5S keeps
  today's).
- `b3_upgrade_funded_unsearched_key_runs` (TRACE L7566). Each leg's
  control: exit 0. Mutant: the key check built as a refusal of a record
  at a seat the md1 declares no fingerprint for: U5P's control exits 1.
- **plan** `b3_upgrade_funded_unsearched_md1_keys_text` (P; §13 item
  (5); Quote «Every seat's key the md1's or the hot child's: today's two
  texts»; not printed). U5K = `m13b_common::Up::new(jf_items::THREE_OF_FIVE_HEIRS).fully_keyed()`
  with `witness_perm = (0..7).rev()` and `witness = W::Funded { index: 5,
  change: false }`; U5KS = U5K with `paths = Paths::Shared`: each exit
  1, stderr's line exactly (measured, today and after) "mr: the witness
  (`--funded-address` at index 5 of the receive chain) is not member (0,
  0) under the heir's seating rule: witnessed seating not searched (more
  than 6 seats); the rule's seating @0=the md1 card's xpub @1=the md1
  card's xpub @2=the md1 card's xpub @3=the md1 card's xpub @4=the md1
  card's xpub @5=the md1 card's xpub @6=the md1 card's xpub; the rule's
  seating derives this address at no index 0 to 999 of either chain, and
  other seatings of these keys were not searched (more than 6 seats):
  check `--funded-address` and `--index`; if they are right, `upgrade`
  works only when the funded seating is the one the rule gives: the fix
  is a new md1 card or `create` on a new account (§4)", lacking "that
  `--keys` holds". Mutant: <k> added whatever `from_keys`.

**Step 5**
- `b3_verify_hot_key_coin_text` (TRACE L7567). HP, `--network testnet`,
  R(1; 0): exit 1, exactly «mr: `--hot-key` record 1 is at m/86'/0'/0',
  a path the record does not use: give the hot child's records at
  m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/0'
  only: m/86'/0'/0' is this record's path on mainnet: export the hot
  child's records again at the paths this line names for them; if this
  card is for mainnet instead, export every `--hot-key` record again on
  mainnet and rerun with `--network main`», lacking "--height"; the
  `--network main`, R(0; 1) twin as TRACE. RED: ends «is this record's
  path on mainnet: rerun with `--network main`». Mutant: `check_paths`
  with `create` false uses `hot_key_coin_remedy` (`create`'s text, which
  names a tip).
- `b3_verify_hot_key_coin_runs` (TRACE L7568). Every branch followed:
  exit 0, «verify: passed for hot child 24/0's parentage». Mutant: the
  second branch keeps today's bare rerun (no re-export): followed as
  printed (records as given, `--network main`) it exits 1, the loop.

**Step 6a**
- `b3_rerun_tip_create_text` (TRACE L7569). XO and XK: exit 1, the lines
  exactly TRACE's, XO's holding «or, if this wallet is on mainnet, rerun
  with `--network main` and a mainnet tip in `--height` and `--time`, and
  export the other keys again there», XK's «it is this seat's path on
  mainnet: rerun with `--network main` and a mainnet tip in `--height`
  and `--time`; seat @1». Mutant: the tip reaches `coin_remedy` but not
  `coin_rerun_alternative`: XO's line keeps the bare second remedy.
- `b3_rerun_tip_create_runs` (TRACE L7570). Followed with the flag and
  tip taken from the printed line: exit 0, set id «228fcfb56eafb25c».
  RED legs «mr: tip height 323,000 is below this release's anchor
  height 840,000, which is impossible for a current tip». Mutant: the
  clause names `--height` only: the row cannot take `--time`.

**Step 6b**
- `b3_rerun_tip_read_text` (TRACE L7571; B3-MD1). XM read on signet:
  `address`, `member`, `member --for-spend` each exit 1, «warning: these
  plates are for mainnet; rerun with `--network main` and a mainnet tip
  in `--height` and `--time`»; `verify`: «warning: these plates are for
  mainnet; rerun with `--network main`», lacking "--height"; CO's odd
  form (M0 M1 XP2) as TRACE. Mutant: the tip form in `member`'s
  hand-out path but not `--for-spend`.
- `b3_rerun_tip_read_runs` (TRACE L7572; B3-MD1). Followed with
  `--network main` and 972000/1793000000 from the line: `address` «address
  (receive, index 0, shape 0 (id 0242cc0f)): bc1qsq5x8ryk89pu2flws3zxdad3c6njyw4fczrpmwfqa5ts9gq36v3q767nws»,
  `member` and `member --for-spend` exit 0. Mutant: the tip form in
  `address` only: `member`'s leg cannot take a tip.
- `b3_rerun_tip_coin_warning_text` (TRACE L7573; B3-MD1). COIN0 (D1):
  `address`, `member`, `current` exit 0, «warning: this card's origin
  paths carry coin type 0' (mainnet), but --network is signet: the card
  is read on signet, as given; if the wallet is on mainnet, rerun with
  `--network main` and a mainnet tip in `--height` and `--time`»;
  `verify` and pr54's `export` keep the bare warning (pr54's `export`
  leg: TRACE's "lacking "--height"" is the warning line's, not stdout's,
  so on stderr only; its stdout holds the heir file's line, with
  "--height", once per card; build addendum, plan r3 I-1). Mutant: `current`
  keeps the bare warning (B3-MD1's option (b)).
- `b3_rerun_tip_coin_warning_runs` (TRACE L7574; B3-MD1). Followed:
  `address` «address (receive, index 0, shape 0 (id cb627467)):
  bc1qu3w0hrdanfqqxw76fy45rqhhzyp8vnq6uwf8e76hdp088e9lm9dqh6msc5»,
  `current` exit 0. Mutant: as `_text`'s.
- **plan** `b3_rerun_tip_test_network_forms_text` (W; §7 `--network`;
  Quote «if the wallet is on signet, testnet or regtest, rerun with
  `--network signet`, `--network testnet` or `--network regtest` and that
  network's tip in `--height` and `--time`»; printed). The test-network
  forms of (b) and (d). (b): `m11_common::Fx::new(m12_common::MULTI)`'s
  card, `--keys` its testnet plates 0 and 1 and the `Network::Main`
  twin's plate 2 (as `jf6_m_ab_n1_verify_names_both_remedies_when_the_network_is_in_doubt`'s
  second leg): `mr address <card> --network main --epoch 0 --slot 0
  --index 0 --keys … --height 972000 --time 1793000000`: exit 1, stderr
  holding the line "warning: these plates are for a test network, while
  the other keys are on mainnet: keep `--network` as it is, and export
  them again at the seat's path on mainnet" followed by «; or, if this
  wallet is on a test network, rerun with `--network signet`, `--network
  testnet` or `--network regtest` and that network's tip in `--height`
  and `--time`, and export the other keys again there», and no
  "`--network regtest` and export"; RED (measured): the bare "…
  `--network regtest` and export the other keys again there". (d):
  COIN1, `pr54_build::coin0`'s card built with the shared path
  `m/48'/1'/0'/2'` and its strings encoded for `Network::Main`, D1's
  seeds: `mr address <COIN1> --network main --epoch 0 --slot 0 --index 0
  --seeds <seeds> --height 972000 --time 1793000000`: exit 0, stderr
  holding the line "warning: this card's origin paths carry coin type 1'
  (signet, testnet and regtest), but --network is main: the card is read
  on main, as given; " followed by the quote above; RED (measured): the
  line ends "rerun with `--network signet`, `--network testnet` or
  `--network regtest`". Run what you print: (d)'s rerun followed,
  `--network signet` and the signet tip 323000/1793000000: exit 0,
  "address (receive, index 0, shape 0 (id c8d90eed)): tb1qqsvvtxfa9kv62ujghc0ynz0wjheum5y9c7qfw067gm6egdnqp57qd5kx9p"
  (measured). Mutant: a test-network form copied from the mainnet one
  ("and a mainnet tip in …").
- **plan** `b3_rerun_tip_bare_verbs_text` (W; §7 `--network`; Quote
  «`lost-or-stolen`, which runs no tip check and dates its labels by
  `--time` alone»; Gate B3-MD1; printed). COIN0 (D1): `mr lost-or-stolen
  <COIN0> @0 --held @1,@2 --network signet --height 323000 --time
  1793000000` and `mr decode <COIN0> --network signet`: each exit 0,
  stderr holding, as a whole line, «warning: this card's origin paths
  carry coin type 0' (mainnet), but --network is signet: the card is
  read on signet, as given; if the wallet is on mainnet, rerun with
  `--network main`», and no "--height". Run what you print: the
  `lost-or-stolen` warning's rerun, its flag taken from the line, with
  the run's own tip: exit 0 (measured, today and after). Mutant: the tip
  form chosen by "the run is given `--height`" (`lost-or-stolen`'s
  leg), or in every verb (`decode`'s).

**Step 6c**
- `b3_rerun_tip_export_runs` (TRACE L7575; B3-MD1). (i) «warning: these
  plates are for mainnet; rerun with `--network main` and a mainnet tip
  in `--height` and `--time`», followed: «epochs 0 … 4 (the default scan:
  e_hi at this tip and horizon); deadlines from height 1,260,000 (≈
  2031-08-08) to height 1,522,144 (≈ 2036-02-02)»; (ii) with `--epochs
  0..0`: «warning: these plates are for mainnet; rerun with `--network
  main`», followed: «epochs 0 … 0 (--epochs); deadlines from height
  1,260,000 to height 1,260,000». Mutants: `export` always bare ((i)
  fails); `export` always tip ((ii) fails).
- **plan** `b3_rerun_tip_export_coin_warning_text` (W; §7 `--network`;
  Quote «and in `export` when its run is given `--height` and
  `--time`»; Gate B3-MD1; printed). COIN0 (D1), the three seeds: (i) `mr
  export <COIN0> --network signet --seeds <seeds> --height 323000 --time
  1793000000`: exit 0, stderr holding, as a whole line, «warning: this
  card's origin paths carry coin type 0' (mainnet), but --network is
  signet: the card is read on signet, as given; if the wallet is on
  mainnet, rerun with `--network main` and a mainnet tip in `--height`
  and `--time`» (one card: untagged); RED (measured): exit 0, the line
  ends "rerun with `--network main`". (ii) Controls, today and after: the
  same run with `--epochs 0..0` in place of the tip, and with neither:
  exit 0, the bare whole line, no "--height" on stderr only (build
  addendum, plan r3 I-1: stdout holds "--height" once in each of the
  three COIN0 `export` runs, today and after, in the heir file's line
  `mr member <COIN0> --network signet --for-spend --epoch EPOCH --slot
  SLOT --height HEIGHT --time TIME --seeds
  "GIVEN_SEED_1,GIVEN_SEED_2,GIVEN_SEED_3"`; measured at `97fa375d` and
  `32fd43c6`). Run what you print: (i)'s
  rerun, `--network main`, `--height 972000` and `--time 1793000000`
  taken from the line: exit 0 (measured), stdout "network: main, coin
  type 0", stderr without "origin paths carry coin type". Mutant: the
  tip form reaches `export`'s seating texts but not the card's
  `Warning::CoinType`: (i) keeps the bare line.
- **plan** `b3_rerun_tip_export_mixed_text` (W; §7 `--network`; Quote
  «the second remedy of a mixed-network text»; Gate B3-MD1; printed).
  CO's odd form: (i) `mr export <CO> --network testnet --keys "<M0>"
  "<M1>" "<XP2>" --height 1000000 --time 1900000000`: exit 1, stderr's
  last line «mr: nothing to export: no descriptor of the given cards,
  their seatings or bundle entries derives from the keys and seeds given
  (each card's missing seats are named above)», stderr holding the line
  «warning: these plates are for mainnet, while the other keys are on a
  test network: keep `--network` as it is, and export them again at the
  seat's path on a test network; or, if this wallet is on mainnet, rerun
  with `--network main` and a mainnet tip in `--height` and `--time`, and
  export the other keys again there»; stdout and stderr together hold
  «rerun with `--network main` and a mainnet tip in `--height` and
  `--time`, and export the other keys again there» 7 times (5 on stderr:
  that warning, the two "warning: plate <k> at …" lines, the two
  "warning: card 1: seat @<i> … is missing" lines; 2 on stdout: the two
  "card 1: seat @<i> … is missing" lines) and "rerun with `--network
  main` and export" 0 times. RED (measured): those 7 read "rerun with
  `--network main` and export the other keys again there". (ii)
  Controls, today and after: the same without the tip, and with
  `--epochs 0..0` (CO has no epoch axis): exit 1, the 7 bare, no
  "--height". Run what you print: (i)'s second remedy followed, every
  key exported again on mainnet (M2: XP2's command with seed F's
  mainnet xpub at `m/270028'/0'/2'` and that `--origin-path`, as M0 is
  made), with the flag and tip taken from the line (`--network main
  --height 972000 --time 1793000000`): exit 0 (measured), stdout holding
  "member (0, 0) [card 7efe56fb]: chain 0, change chain 1; 2 of @0, @1,
  @2 any time; shape 0 (id 58417149)". Mutant: the tip form reaches
  `network_note` but not the seat notes and refusals
  (`coin_rerun_alternative`'s sites in `seating.rs`): the count is short.

### The gate's row list

Every row the gate runs by exact name (`-E 'test(/(^|::)<row>$/)'`),
with its expected match count. "new" rows are MISSING until their RED
commit.

<!-- gate-rows-begin -->
| Row | Step | Kind | Count |
|---|---|---|---|
| `b3_at5_unchecked_text` | 1 | new | 1 |
| `b3_at5_unchecked_runs` | 1 | new | 1 |
| `b3_at4_kept_record_text` | 2 | new | 1 |
| `b3_at4_kept_record_runs` | 2 | new | 1 |
| `b3_at4_at5_hot_seat_text` | 2 | new | 1 |
| `b3_extra_plate_later_card_runs` | 3 | new | 1 |
| `b3_extra_plate_later_card_guards` | 3 | new | 1 |
| `b3_extra_plate_later_card_for_spend_runs` | 3 | new | 1 |
| `b3_extra_plate_later_card_export_unchanged` | 3 | new | 1 |
| `b3_upgrade_funded_unsearched_key_text` | 4 | new | 1 |
| `b3_upgrade_funded_unsearched_key_runs` | 4 | new | 1 |
| `b3_upgrade_funded_unsearched_md1_keys_text` | 4 | new | 1 |
| `b3_verify_hot_key_coin_text` | 5 | new | 1 |
| `b3_verify_hot_key_coin_runs` | 5 | new | 1 |
| `b3_rerun_tip_create_text` | 6a | new | 1 |
| `b3_rerun_tip_create_runs` | 6a | new | 1 |
| `b3_rerun_tip_read_text` | 6b | new | 1 |
| `b3_rerun_tip_read_runs` | 6b | new | 1 |
| `b3_rerun_tip_coin_warning_text` | 6b | new | 1 |
| `b3_rerun_tip_coin_warning_runs` | 6b | new | 1 |
| `b3_rerun_tip_test_network_forms_text` | 6b | new | 1 |
| `b3_rerun_tip_bare_verbs_text` | 6b | new | 1 |
| `b3_rerun_tip_export_runs` | 6c | new | 1 |
| `b3_rerun_tip_export_coin_warning_text` | 6c | new | 1 |
| `b3_rerun_tip_export_mixed_text` | 6c | new | 1 |
| `fj1_add_at5_text` | 1 | changes | 1 |
| `fj1_succ_at4_at5` | 1 | changes | 1 |
| `fj3_kit_outputs_gain_only_j3_lines` | 1 | changes | 1 |
| `every_test_file_is_listed` | 1 | control | 2 |
| `p13s_at4_text` | 2 | changes | 1 |
| `p13s_at4_passphrase_runs` | 2 | changes | 1 |
| `p13s_at4_passphrase_unchecked_runs` | 2 | changes | 1 |
| `jf16_upgrade_unsearched_seatings_said` | 4 | changes | 1 |
| `jf16_upgrade_unsearched_bindings_hint_gated` | 4 | changes | 1 |
| `jf8_pr64_14_a_testnet_record_on_a_mainnet_run_is_named_so` | 5 | changes | 1 |
| `jf8_pr64_14_a_mainnet_record_on_a_test_network_run_names_mainnet` | 5 | changes | 1 |
| `jf8_pr64_14_a_path_no_network_uses_keeps_the_plain_text` | 5 | control | 1 |
| `pr51_check_d_two_records_one_path_refused` | 5 | control | 1 |
| `jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so` | 5 | control | 1 |
| `p13s_hot_key_coin_text` | 5 | control | 1 |
| `p13s_hot_key_coin_runs` | 5 | control | 1 |
| `jf6_m_ab_n1_create_names_both_remedies_when_the_network_is_in_doubt` | 6a | changes | 1 |
| `jf10_coin_type_warns_not_refuses` | 6b | control | 1 |
| `m10a_seat_set_aside_print` | 6b | control | 1 |
| `jf10_check_card_network_cases` | 6b | control | 1 |
| `pr35_tlv_handout_vec_partly_keyed_refused` | 6b | control | 1 |
| `pr35_tlv_handout_vec_fully_keyed_refused` | 6b | control | 1 |
| `pr35_tlv_handout_vec_fully_keyed_signet_handed_out` | 6b | control | 1 |
| `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` | 6c | changes | 1 |
| `jf6_m_ab_n1_verify_names_both_remedies_when_the_network_is_in_doubt` | 6c | control | 1 |
| `pr54_export_coin_type_warning_tagged_per_card` | 6c | control | 1 |
<!-- gate-rows-end -->

## 6. Coverage map

`design/PLAN_build_batch-3-coverage.tsv` (tab-separated: the spec
quote, its section, and a row, "covered by <row>", "step <n>: <what>"
for an obligation no test checks, or "not this plan's: <owner>") maps
every normative sentence of §13 and of each hunk spec PR #118 edits
(`git diff dd7cf5c7..532a6354 -- design/SPEC_refugium_mr1.md`). The gate
checks every quote against the spec and every row and step name
against this plan.

## 7. Build impact and FOLLOWUPS, by the step that closes them

| §13 Build impact | Step |
|---|---|
| (1) item (1), the ties, `other_cards_checks` before `seat::run` | GREEN 3 |
| (2) item (3a), `at5`'s `fp_seats` and AT5's clause | GREEN 1 |
| (3) item (4), `at4`'s passphrase clause | GREEN 2 |
| (4) item (5), `check_witness`'s unsearched funded sub-arms | GREEN 4 |
| (5) item (6), `verify_hot_key_coin_remedy` | GREEN 5 |
| (6) item (7), the tip forms (B3-MD1 (c)) | GREEN 6a, 6b; closed 6c |
| (7) *Tests that change* rewritten, none deleted | the steps' REDs and golden 1; closed GREEN 6c |
| (8) the toolkit manual's `mr` chapter | step 7; closed at the landing (toolkit PR merged, `ci/toolkit-manual.rev` moved) |
| (9) TRACE: 17 rows GREEN, 2 re-quoted, `p13s_hot_key_coin_text`'s rule, owed lines | REDs 2, 5 and each row's; closed step 8 |

Item entries: `mr-batch-3-at5-unchecked-export` GREEN 1;
`mr-batch-3-at4-kept-record` GREEN 2; `mr-batch-3-extra-plate-value-later-card`
GREEN 3; `mr-batch-3-funded-unsearched-key-check` GREEN 4;
`mr-batch-3-verify-hot-key-coin-loop` GREEN 5; `mr-batch-3-rerun-names-tip`
GREEN 6c; `mr-batch-3-runs-owed` (1) to (20) at their rows' GREENs;
`mr-batch-3-spec-r2-deferred-minors` M-1 GREEN 6c.

## 8. The gate

`bash scripts/plan-gate-batch-3.sh` (env `CARGO_TARGET_DIR`, default
`/scratch/cache/batch-3-build-target`; `GATE_LOG_DIR`, default
`$CARGO_TARGET_DIR/plan-gate-batch-3`; `TOOLKIT_REPO`, default
`/scratch/code/shibboleth/mnemonic-toolkit`; `TOOLKIT_LINT_REV` to lint
another toolkit commit than the pin). Steps, each PASS / FAIL / OWED:
(1) toolchain; (2) `cargo nextest run --locked --workspace --all-targets
--all-features --no-fail-fast`, captured once, grepped; (3) §5's rows,
one nextest run of their exact names, captured once: each row's PASS
count against its Count, MISSING when absent (OWED); (4) `cargo test
--locked --workspace --doc --all-features`; (5) `cargo fmt --all
--check`; (6) `cargo clippy --locked --workspace --all-targets
--all-features -- -D warnings`; (7) `RUSTDOCFLAGS="-D warnings" cargo
doc --locked --workspace --no-deps --document-private-items
--all-features`; (8) `bash ci/repro/vendor-freshness.sh`; (9) the trace
job: `test_trace_quote_check.py`, `trace-quote-check.py`,
`test_trace_runs_check.py`, `trace-runs-check.py`; (10) the B3 owed
lines left in `scripts/trace-runs-allowlist.txt` and the 2 B3 entries in
`scripts/trace-quote-allowlist.txt` (OWED until steps 2, 5 and each
row's RED); (11) the coverage map; (12) the plan: every TRACE B3 row
is in §5's list, every «…» quote of this plan occurs in the spec or
TRACE; (13) the CI `decide` job's checks; (14) the toolkit manual lint
of the `mr` chapter as CI's `manual-mr` job runs it; (15) the regtest
rows (`scripts/regtest-spend/run.sh`, Core from `ci/regtest/get-core.sh`).
Exit 0: all PASS; 3: only OWED; 1: any FAIL. The script prints what it
does not cover.

## 9. Stop and ask (never choose)

- A measured output differs from TRACE or this plan (D1 aside), or a
  fixture does not build as TRACE says.
- A test outside §5's list fails after a GREEN, or one of §5's fails
  for another reason than the one given.
- A text the build must print is not in the spec.
- `golden 1`'s diff is not exactly the four hashes.
- `trace-runs-check.py` flags an (R) row as running nothing printed,
  or asks for an allowlist line other than a (P) row's `runs nothing
  printed` line (`mr-batch-3-runs-owed`'s (P) items, (17) to (20) being
  D2's four plan rows).
- A mutant passes its row and no assertion built from the spec's or
  TRACE's text makes it fail.
- The toolkit chapter has a hit for an old text that §13 does not
  decide the new text of.

**Must-decide:** none. Every product point is decided in the spec
(B3-MD1 decided (c) by the architect, batch3-md1).

## 10. Landing

Spec PR #118 stays held (draft, never rebased). This plan's PR is from
`plan/batch-3`, base `spec/batch-3`. The build branch `build/batch-3`
starts from this plan's head after its review; the build PR targets
master. The toolkit PR (`build/mr-batch-3-manual`) merges first; then
`ci/toolkit-manual.rev` moves to that merge commit in its own commit on
`build/batch-3`; then the build PR's one green merge carries #118, this
plan's PR and the build, as #112 and #115 landed (steps of
`coordinator/briefs/w14-stage1-landing.md`). Never rebase; nothing here
merges or offers a PR for merge.

## 11. What the gate does not cover

- That a row's test asserts what its TRACE Rule cell says: a reviewer
  reads the tests against TRACE; the mutants (§4) are run by hand.
- The tests' own pass at the RED commit for the stated reason: the
  builder pastes each failing line.
- CI's Windows and macOS jobs (CI runs them on the build PR's head).
- The toolkit's own `manual` workflow (`make audit`, the flag lint's
  mutation test, the PDF and HTML builds): step 7 runs it or its CI.
- Printed text in the toolkit chapter: its lint checks flags only.
- `create` and `upgrade` printing text (d), `member --for-spend`'s (d),
  (a)'s rerun followed to a pass (spec review r1 M-2, deferred), and
  (c)'s "for another network" form: no row.
