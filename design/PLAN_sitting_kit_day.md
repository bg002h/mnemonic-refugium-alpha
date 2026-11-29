# Plan: S3, the mr-sitting kit day and writer (spec `SPEC_sitting_kit_day.md`)

Slim plan for one implementer (Sonnet) in a git worktree off `origin/master` merged with the spec branch
(`spec/sitting-kit-day` head 3c9dea18e, closed after three review rounds; this plan's branch holds the merge).
Authors: Claude Sonnet 5.5 (claude-sonnet-5-5). This plan decides nothing a holder sees: every text, refusal, exit
code and expected output is the spec's (K11, K12, K13); the two points it could not decide (the report's
STOP-1 and STOP-2) are ruled in `C:agent-reports/architect-s3-plan-stops.md`.

This plan holds no code (RULES.md "Authors"). Machine-readable parts: the rows tables below (the gate reads them),
`design/PLAN_sitting_kit_day-coverage.tsv` (spec sections and quoted sentences to rows or owners), and
`scripts/plan-gate-sitting-kit-day.sh` with its helper `scripts/plan_gate_sitting_kit_day.py`.

## Scope, crates and landing

- One build PR on `build/sitting-kit-day` in mnemonic-refugium, one PR in `mnemonic-toolkit` for the manual (step M,
  merged first), then the pin bump in the build PR (`ci/toolkit-manual.rev`, step F).
- Crates: **mr_codec::sitting** (`crates/mr-codec/src/sitting/`: new `blob.rs`, `sealed.rs` gains `pack_public` and
  `open_public` and loses `seal`, `open`, `plate_digest`) is touched by G1, G2 and G4. **mr-sitting**
  (`crates/mr-sitting/`) is touched by G3 to G7. `mr-cli`, goldens and `.github/` are not touched (the gate counts 0
  `.snap` files under mr-sitting, K14 "Goldens"). The base spec, the W1T spec and `design/TRACE_mr_sitting.md` are
  touched in each step's RED commit (TRACE rows; the errata of E are already applied).
- Worktree not under `/tmp`; `$HOME/.cargo/bin` first in PATH; check `cargo --version` against the repo pin; always
  `--locked`; `cargo nextest run --locked --build-jobs 6 -j 6`; never `--release`; a private `CARGO_TARGET_DIR` under
  `/scratch`, deleted at the end. Run each suite once to a file and grep it. mr-sitting is a binary crate: its unit
  rows are `#[cfg(test)]` modules (`src/w1t_tests/`).
- Where the new rows live (each row's test function carries its row name exactly):
  `crates/mr-codec/tests/sitting.rs` (G1, G2 rows); `crates/mr-sitting/tests/kit.rs` (new; line-mode and subcommand
  rows driving the binary with the fake picotool; add it to `tests/all.rs`); `crates/mr-sitting/src/w1t_tests/kit.rs`
  (new, `mod kit;` in `w1t_tests/mod.rs`; TUI frame rows and the in-process practice rows, which K13 calls "unit,
  `crates/mr-sitting/src/`").

## Steps, in order

Each step is a RED commit (its rows, its K14 rewrites, its TRACE rows; every row seen to fail) then a GREEN commit
(the production change; its rows and every earlier step's rows pass). The K14 rule applies: a changed test is
rewritten in the RED commit of the step that changes the behaviour it pins, deleted only in the commit that removes
the code it tested and only where a named new row replaces it. After the RED commit run
`bash scripts/plan-gate-sitting-kit-day.sh red N`; after the GREEN commit `bash scripts/plan-gate-sitting-kit-day.sh green N`.

- **P0 preflight.** Read `CLAUDE.md` and `AGENTS.md`. `git fetch origin`; this plan's branch is the base. Run
  `bash scripts/plan-gate-sitting-kit-day.sh plan` (green) and `bash scripts/spec-gate-sitting-kit-day.sh` and
  `--red` (the spec gate; `--red` needs `CARGO_TARGET_DIR`). Check that the FOLLOWUPS lines `kitday-bi-1` to
  `kitday-bi-13`, all but `kitday-bi-8` (withdrawn), are in `design/FOLLOWUPS.md` as `owed-to-build`:
  `python3 /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/followups-query.py --repo mnemonic-refugium --id 'kitday-bi-*' --status owed-to-build`
  prints 12 lines (`matched 12` on stderr); any other count is a STOP (the coordinator direct-pushes them first). A
  build PR adds no new FOLLOWUPS lines; it closes these in its GREEN commits.
- **G1 `sitting::blob`** (mr_codec::sitting; K4.4, K4.2, K4.3; item 1). RED commit: the K4.4 signatures as stubs with
  `todo!()` bodies (`REGION_LEN`, `SealPlate`, `seal`, `open`, `split`, `titles_block_len`, `region_image`, `Opened`,
  `BlobError` with only the variants the rows and plan legs name: `Budget { records: usize, block_len: usize }`, `Titles`, `Version`, `PwForm`; `TitlesError` as S1b section 14.4
  gives it), then the five rows; every RED row fails by a `not yet implemented` panic. The rows' literals come from
  S1b section 14.9 (`me:design/SPEC_encrypted_payload_delivery.md@f7c98cbf`, lines 2584-2611), pasted into the test as
  data with the cite in a comment. GREEN: `blob.rs` complete (the remaining `BlobError` variants follow S1b's
  Display strings, which `ms_kit_blob_open_refusals` asserts; their Rust names are the builder's and no row or leg names
  them). Waits on: S1b (mnemonic-engrave) spec text only, present; ME's `seal_v2_vectors.json` is a later re-pin, not
  waited for (K18 item 1 "or with the literals alone").
- **G2 `sealed::pack_public` and `open_public`** (item 2, first half). RED: `ms_kit_public_pack_vectors` with stubs
  of the two functions. Vectors S-A, S-G, S-I and S-J of `me:crates/me-cli/testdata/sysw_vectors.json` copied into
  `crates/mr-codec/tests/fixtures/` with the ME commit named in a comment (S1/S2's vector file; present at
  mnemonic-engrave master; P0 records the commit). GREEN: both functions; `seal`, `open` and `plate_digest` stay until
  G4 (mr-sitting still uses them).
- **G3 picotool runner, fake picotool, three subcommands** (mr-sitting; K5, K9, K12, K12a, K9.4; items 4, 5). RED:
  `fixtures/fake-picotool/picotool` (K12a, POSIX sh, executable) and the harness helper that puts it first on `PATH`
  for every `sit` and subcommand run; the six G3 rows (each fails: `error: unrecognized subcommand 'kit-write'`, exit
  2, where the row expects 0, 1 or the K11 text). GREEN: the runner (K5.1 finding, the K5.2 argv table and nothing
  else), `kit-write`, `kit-wipe`, `erase-sealed`, K9.4's help lines; `README.md` "Install / update" gains K18 item 9's first paragraph. No `sit`
  change.
- **G4 `sit`: Plates password moved, Steel plates row, erase, stops** (mr-sitting; K3, K4.1, K6, K7.1 to K7.5, K7.7,
  K8, with K7.5's `<escape>` fill printed but the escape phrase refused until G5; items 2 (second half), 3 (sit part), 4 (use)). RED: the G4 rows and the G4 K14 rewrites
  (Groups B and C marked G4, the TRACE rows); `tests/fixtures/plan-split.txt` for the plan row. GREEN: the I3 write
  moves to the Steel row (K4.3, a fresh iv at each write); ST-PL-01 and ST-PL-01b at the paper step with no I3 write;
  `Plates password` after `Wallet check`; ST-T-20 gains `Steel plates`; ST-SH-01 to 20 (not 21, 22); ST-Q-02,
  ST-END-04 and ST-END-02's `<device>` and `<pw>` parts (`<left>` empty until G5); `seal`, `open`, `plate_digest`
  and `payload`'s disk write are removed with the Group A rows (each deleted only because its named replacement row
  is green). **In G4 practice keeps today's row order, today's ST-PW-01 and ST-PW-09 texts, and gets no `Steel plates` row (a guard on `practice`, removed
  at G6): the practice rows of K14 (Groups B and C marked G6) stay unchanged and green through G4 and G5.** The guard is exactly three things: the two rows unlisted in
  practice; practice's `Plates password` row at today's place (before the plates); and one practice-only constant
  each holding today's ST-PW-01 and ST-PW-09 texts beside K11's, picked when the session is a practice (both
  constants deleted at G6). The paper step is shared and not guarded: from G4 it writes no I3 in practice either
  (the write and `seal_plate` go with `seal`), shows no ST-PL-21, and its words screen chooses ST-PL-01 or ST-PL-01b
  by K7.1's condition without the guard, so a practice (which has its RAM folder) shows K11's ST-PL-01, the text
  K7.8 gives it from G6, and G6 changes nothing at the paper step. No holder runs G4 or G5 (one build PR); the
  G6-marked practice rows assert no I3 file, no ST-PL-01 or ST-PL-21 text and no ST-W-01c, so they stay green
  (measured on a plant of this shape, `C:agent-reports/architect-s3-plan-r2.md`).
- **G5 going back, owed plates, the escape** (K7.6, K7.9, K8's custody clauses; item 3 continued). RED: the six G5
  rows. GREEN: ST-SH-21's overlay and the erase first, owed and current plates, `!` after a change, ST-SH-22 and the
  escape phrase, ST-END-02's `<left>`, ST-SH-19's `<left>` part.
- **G6 practice against the emulator file** (K7.8 and the practice sides of K7.2, K7.3, K7.5, K7.6, K7.9; item 3
  last; the item 13 dependency). RED: the seven practice rows and the G6 K14 rewrites (practice e2e, e2e_tui,
  prefill_line_mode, footer_texts, plates_password, dirs). GREEN: the guard of G4 removed (its two practice constants with it; the paper step does not change); the emulator page server
  (127.0.0.1, port 8270 then an OS port, three files read whole from `/usr/share/mr-sitting/emulator/`, K7.8's
  exact responses); the emulator file in the RAM folder, wiped as the plates file is; ST-SH-30 to 38, ST-PF-11 and
  ST-PF-28; `README.md` "Install / update" gains K18 item 9's second paragraph (the emulator files). Tests use the unit seam (folder and first port), never `/usr/share`. Waits on: the seedhammer fork's
  item 13 (a) to (e) for the release of this step's behaviour: the PR does not merge until the coordinator says the
  emulator build is released (the step's tests do not need it).
- **G7 glossary** (item 6). RED: `ms_w1t_glossary_all` (22 entries) and `ms_w1t_glossary_one` re-expected, and
  `fixtures/glossary-entries.txt` gaining ST-G-E22 and ST-G-E15's new text. GREEN: `glossary.rs`. The indices
  `ms_w1t_glossary_one` uses (15, 12) stay if `bootsel` follows `practice` (W1T section T13.2); the builder checks.
- **E errata** (K15: E-KD-1 to E-KD-7 and E-KD-9; E-KD-8 is withdrawn): already applied on this plan's branch by
  67952df2d, in the form the architect ruled for STOP-2 (`C:agent-reports/architect-s3-plan-stops.md`). The build
  makes no commit for E. At P0 and again before F: `grep -c 'Erratum E-KD-' design/SPEC_mr_sitting.md
  design/SPEC_w1t_mr_sitting_tui.md` prints `design/SPEC_mr_sitting.md:3` and `design/SPEC_w1t_mr_sitting_tui.md:7`;
  `bash scripts/spec-gate-mr-sitting.sh` ends `RESULT: PASS (0 misses)`; `bash scripts/spec-gate-w1t.sh` shows no
  miss but the three ST-END-16 … 18 misses.
- **M toolkit manual PR** (`mnemonic-toolkit`, merged before the build PR; item 7). `docs/manual/src/40-cli-reference/46-mr-sitting.md`
  as K18 item 7 lists (three subcommands, the changed `sit` texts, ST-PL-21 removed, practice's steel step, the
  served address, ST-SH-37). In `docs/manual`: `make audit` with the `*_BIN` variables as the toolkit's `manual.yml`
  pins them; at the toolkit root `MNEMONIC_BIN=target/debug/mnemonic MD_BIN=md MS_BIN=ms MK_BIN=mk bash ci/doc-flag-lint.test.sh` (the mutation self-test; the same four variables as `make audit`). Waits on: G3 (the flag
  texts) and G6 (practice's texts) being final.
- **F final.** Set `ci/toolkit-manual.rev` to the toolkit PR's merge commit; close `kitday-bi-*` lines by the
  commits above and `w6-plates-device-path`, `w6-plates-title-device` (item 12); run
  `bash scripts/plan-gate-sitting-kit-day.sh final`, then `bash /scratch/code/shibboleth/refugium-coordinator/coordinator/scripts/mutation-gate.sh <worktree> <BASE>`
  (BASE = `git merge-base HEAD origin/master`; its own wait rules). Hardware row H-S3 (item 11) is Brian's, after F,
  and waits on the device side of S1/S2 (the SeedHammer reading MNEMBLOB v2) and the picotool of W3.

## Cross-repo dependencies (not this plan's work)

| Input | Repo | First step that needs it | Wait |
|---|---|---|---|
| S1b MNEMBLOB v2 spec, section 14 literals (V2-A, V2-B, N-letter, N-hot-letter, offsets) | mnemonic-engrave `f7c98cbf` | G1 | none: spec text present |
| ME `seal_v2_vectors.json` (re-pin of the G1 rows) | mnemonic-engrave (architect phase P2) | after G1 | none: optional |
| S2 plate-pack vectors `sysw_vectors.json` (S-A, S-G, S-I, S-J) | mnemonic-engrave master | G2 | none: file present; P0 records its commit |
| S4 kit payload plan (`create-6-engrave`, grammar E6-5, digest E6-6, E6-10 item 6) | refugium-wallet `1dff02e8` | G3 | none: the rows write their own fixture; mr-gui's side and K15a's sentence change are the coordinator's |
| SeedHammer emulator `cmd/emu` gains (a) to (e) | seedhammer fork | G6 merge, F | G6's behaviour is not released before it; its tests do not wait |
| W3 stick image: picotool 2.0+, udev rule, emulator files in `/usr/share/mr-sitting/emulator/` | W3 | hardware row H-S3 | none for the build; README line until W3 |
| ME FOLLOWUPS line for S1 section 5.6's argv order (item 10) | mnemonic-engrave | none | not this build's |

## Rows (K13: 38 spec rows and 1 plan row; the last cell is the step)

TRACE rows: the Rule cell of each spec row (`SPEC_sitting_kit_day.md` K13, "Expected") and its plan legs (below) are
binding and are the expected output; this table adds only where the test lives, the step, how the row fails at its RED commit and the
wrong build the spec names. Each row's RED commit also adds its TRACE row to `design/TRACE_mr_sitting.md` in the
four columns of that file (Row, Covers, Run, Expected) copied from K13, with the row's plan legs appended to its
Expected cell (Covers unchanged).

| Row | Where | RED at its step (first failing line) | Wrong build it catches (K13 "Catches") | Step |
|---|---|---|---|---|
| `ms_kit_blob_vectors` | codec tests | panic `not yet implemented` in `blob::seal` | titles record not last; hex upper case; iterations not 600,000 | G1 |
| `ms_kit_blob_refuses_what_open_refuses` | codec tests | panic in `blob::seal`; the `Titles(Letter ..)` value is never returned | a writer that emits what the device refuses | G1 |
| `ms_kit_blob_open_refusals` | codec tests | panic in `blob::open` | a KDF before the count check (the 200 ms bound) | G1 |
| `ms_kit_split` | codec tests | panic in `blob::split` | a split by record count only | G1 |
| `ms_kit_region_image` | codec tests | panic in `blob::region_image` | zero padding | G1 |
| `ms_kit_public_pack_vectors` | codec tests | panic in `sealed::pack_public` | a sealed-flag header on an unsealed pack | G2 |
| `ms_kit_write_ok` | `tests/kit.rs` | exit 2, `unrecognized subcommand 'kit-write'` (expected exit 0 and ST-KIT-06) | the image unpadded; a file left behind | G3 |
| `ms_kit_write_refusals` | `tests/kit.rs` | exit 2 `unrecognized subcommand` text where ST-KIT-02 with its line and reason is expected | a reader that skips a check (one mutant per reason r1 to r13) | G3 |
| `ms_kit_write_device_failure` | `tests/kit.rs` | exit 2 where exit 1 and ST-KIT-07 `written` is expected | (none named) | G3 |
| `ms_kit_wipe` | `tests/kit.rs` | exit 2 `unrecognized subcommand 'kit-wipe'` | a constant fill | G3 |
| `ms_kit_erase_sealed` | `tests/kit.rs` | exit 2 `unrecognized subcommand 'erase-sealed'` | (none named) | G3 |
| `ms_kit_help` | `tests/kit.rs` | `--help` lacks the three subcommands and the K9.4 lines | (none named) | G3 |
| `ms_kit_order_steel_after_wallet_check` | `tests/kit.rs` | stderr order differs: ST-PW-01 precedes ST-PL-01 (today's order), no ST-SH-01 | the old order; a missing erase | G4 |
| `ms_kit_no_payload_at_paper_step` | `tests/kit.rs` | a `plates` entry is in the RAM folder while the words screen shows | an I3 write left at the paper step | G4 |
| `ms_kit_payload_holds_the_steel_set` | `w1t_tests/kit.rs` | the steel-set function does not exist (stub in the RED commit: its name is the builder's) | plan order in place of steel order | G4 |
| `ms_kit_readback` | `tests/kit.rs` | no ST-SH-08 prompt | a compare by string, not entropy; words accepted from paper | G4 |
| `ms_kit_readback_skip` | `tests/kit.rs` | no ST-SH-13 | a skip that also skips the erase | G4 |
| `ms_kit_decline_before_write` | `tests/kit.rs` | no ST-SH-03 | a decline that still writes or erases | G4 |
| `ms_kit_write_failure` | `tests/kit.rs` | no ST-SH-07; the fake log lacks call 3 | a retry that re-uses the iv with new content; a failed write treated as nothing on the device | G4 |
| `ms_kit_picotool_unusable` | `tests/kit.rs` | no ST-SH-20 on the Start screen | a version test by substring `2.` | G4 |
| `ms_kit_erase_not_blank` | `tests/kit.rs` | no ST-SH-18 | trusting picotool's exit 0 alone | G4 |
| `ms_kit_erase_failure` | `tests/kit.rs` | no ST-SH-17 | an erase failure that ends the row | G4 |
| `ms_kit_stop_names_erase_sealed` | `tests/kit.rs` | ST-END-04 lacks the `<device>` clause | a stop text that drops the device clause or its custody clause | G4 |
| `ms_kit_stop_after_erase_no_device_clause` | `tests/kit.rs` | ST-END-04 text differs (no steel row exists to reach ST-SH-19) | a clause keyed on "a write ever ran" | G4 |
| `ms_kit_quit_names_custody` | `w1t_tests/kit.rs` | the quit overlay lacks the `<device>` text | a quit question that drops the device clause or its custody clause | G4 |
| `ms_kit_ram_none_no_steel` | `tests/kit.rs` | ST-PL-01b shows today's text | steel rows without a RAM folder | G4 |
| `ms_kit_plan_two_payloads` | `tests/kit.rs` | no ST-SH-01 (no Steel plates row before G4's GREEN); no ST-SH-14 | one payload for a set the K4.2 limits split; an erase between payloads | G4 |
| `ms_kit_back_erases_first` | `w1t_tests/kit.rs` | Enter on `Seed C` opens its screen with no overlay | a lock in place of the overlay; going back with no erase; a going back that marks the row done | G5 |
| `ms_kit_back_change_recut` | `w1t_tests/kit.rs` | no owed-plates narrowing: ST-SH-01 names both plates | re-cutting a plate whose steel copy is current; keeping a plate whose seed changed | G5 |
| `ms_kit_stuck_escape_end` | `tests/kit.rs` | the phrase `leave the payload on the SeedHammer` after ST-SH-17 gives ST-SH-15 again; no ST-SH-22 | a holder trapped at ST-SH-15; an escape offered before any try; an End that drops the device clause or the custody clause | G5 |
| `ms_kit_stuck_escape_back` | `w1t_tests/kit.rs` | the phrase after the failed try gives ST-SH-15 again; no ST-SH-22 | an escape that cannot reach End; an overlay asking to erase a device left holding the payload | G5 |
| `ms_kit_change_marks_steel` | `w1t_tests/kit.rs` | `Steel plates` is not marked `!` after a change | re-cutting every plate; a passphrase change marking steel | G5 |
| `ms_kit_practice_emulator` | `w1t_tests/kit.rs` | no `Steel plates` row in practice; no ST-SH-30 | a practice that runs picotool; a practice with no `Steel plates` row; a pre-filled read-back; an emulator file left behind | G6 |
| `ms_kit_practice_emulator_file_errors` | `w1t_tests/kit.rs` | no ST-SH-31 | a practice write failure treated as success | G6 |
| `ms_kit_practice_emulator_served` | `w1t_tests/kit.rs` | connect to the seam port refused (nothing listens) | a hard-coded port; a wasm served without `application/wasm`; a server that serves the practice folder or walks `..` | G6 |
| `ms_kit_practice_emulator_port_busy` | `w1t_tests/kit.rs` | connect to the port ST-SH-30 names refused | a busy port 8270 taken for no server; a refusal where another port serves | G6 |
| `ms_kit_practice_emulator_server_stops` | `w1t_tests/kit.rs` | `GET /` gets no 200 | a server left listening after the practice ends | G6 |
| `ms_kit_practice_emulator_not_served` | `w1t_tests/kit.rs` | no ST-SH-37; Enter goes on to a write | a missing emulator that stops the practice; a server started with a file missing; an Enter that writes a file no emulator can load | G6 |
| `ms_kit_practice_emulator_wiped` | `w1t_tests/kit.rs` | leg 1 finds no emulator file to wipe (leg 2 passes on today's wipe, K13) | an emulator file left on disk or in the practice folder; an unlink with no overwrite; a stop that skips the emulator file | G6 |

## Plan legs (10)

A case the spec already decides, on a sentence a K13 row covers, that the row's Expected cell does not pin. Each is a
leg of that row, never a row of its own; the RED commit that writes the row's test appends it to the row's TRACE
Expected cell.

- `ms_kit_blob_open_refusals` plan leg 1: `blob::open` of V2-A with offset 8 = 1; expected `BlobError::Version(1)`,
  Display `unsupported format version 1` (K4.4: "a `version` 1 blob is `BlobError::Version(1)`"); RED: panic
  `not yet implemented`; catches an `open` that accepts a v1 blob.
- `ms_kit_blob_refuses_what_open_refuses` plan leg 1: `blob::seal` with V2-A's inputs and `pw_form` 5, then 13;
  expected `BlobError::PwForm(5)` and `BlobError::PwForm(13)`, Display `password form byte must be 0 or 6 to 12, got 5`
  and `got 13`, nothing returned (K4.4); RED: panic; catches a `seal` that writes a form byte it refuses to open.
- `ms_kit_blob_refuses_what_open_refuses` plan leg 2: `blob::seal` with V2-A's key, salt, iv and `pw_form`, and 14
  plates each titled `HOT SEED A` holding V2-A's first ms1; expected `BlobError::Budget { records: 14, block_len: 256 }`,
  Display `14 seed records with a 256-byte titles block do not fit one payload (at most 23 and 253)`, nothing
  returned (K4.4; K4.2's cost, 18 + 14 × 17 = 256); RED: panic; catches a `seal` that writes a titles record the
  device refuses (517 bytes, over S1b §14.3's 512).
- `ms_kit_public_pack_vectors` plan leg 1: `open_public` of each vector's blob padded with `0xFF` to 65,536 bytes;
  expected the same records (K4.4: "reads a padded image too"); RED: panic; catches an `open_public` that rejects
  the padding of a region image.
- `ms_kit_decline_before_write` plan leg 1: a second run as the row's, but `x` at ST-SH-02 before `none`; expected:
  ST-SH-04 `press Enter, or type none`, then ST-SH-02 again with the same `<none>` fill, then the row's own expected
  output from `none` on; the fake log still holds only the Start screen's `version` (K7.2 step 1: "anything else: ST-SH-04, then ST-SH-02 again"); RED:
  no ST-SH-02; catches an answer other than empty or `none` taken as Enter (a write the holder did not ask for).
- `ms_kit_decline_before_write` plan leg 2: line mode, `plan-k.txt`, the brought words and the `n` run of base row
  `ms_sit_brought_plate_choice` (ST-PL-12 `n`, its check from the backup), `skip` at ST-W-L1, the password answers of
  `ms_w1t_line_plates_password`, an empty line at each later prompt; expected: no ST-SH-01; ST-SH-19 `steel plates: no
  plate of this sitting goes to the SeedHammer`, then ST-END-01; no ST-SH-02 or ST-SH-15; the fake log holds only the
  Start screen's `version`; exit 0 (K7.2: an empty steel set; ST-SH-01 is not shown); RED: no ST-SH-19; catches a row
  that writes or erases for an empty steel set.
- `ms_kit_write_failure` plan leg 1: a second run as the row's, but at the second ST-SH-02 `none`, then `y` at ST-SH-03,
  an empty line at ST-SH-15 and at ST-UI-01, Enter at the end; expected: ST-SH-03 holding `"SEED C"`; ST-SH-15 ending
  `; the sitting cannot end before this is done`; ST-SH-16; ST-SH-19 `steel plates: no steel copy: "SEED C"`; ST-END-02
  holding `(4) destroy the paper with the plates password`; exit 0; the fake log's calls 4 to 6 are `version`, `erase
  -r 0x10E00000 0x10E10000`, `save -r 0x10E00000 0x10E10000 <ram>/erase-check -t bin` (K7.2 step 1 `y` "goes to K7.5
  when the device may hold the payload", step 4 "From the moment this starts"); RED: no ST-SH-07; catches a failed
  load treated as nothing on the device (the row ended with no erase).
- `ms_kit_stuck_escape_end` plan leg 1: a second run as the row's, but `none` and then `skip` typed at the first
  ST-SH-15 before the row's answers; expected: after each, ST-SH-15 again ending `; the sitting cannot end before this
  is done`, with no ST-SH-03, ST-SH-13 or ST-SH-19 between; the fake log holds calls 1 to 3 only until the row's first
  empty line at ST-SH-15; then the row's own expected output (K7.5: "There is no `none` and no skip here"); RED: fails
  with its row (the phrase gives ST-SH-15 again; no ST-SH-22); the leg's own check may already hold after G4; catches
  an ST-SH-15 that reads `none` or `skip` as ST-SH-02 or ST-SH-08 does (the row ends with the payload on the device).
- `ms_kit_change_marks_steel` plan leg 1: a second run as the row's (Test seams), but only `Seed D`'s passphrase
  changed; expected: `Steel plates` keeps its done mark (no `!`), and entering it shows ST-SH-19 again and ST-UI-01,
  with no `load` or `erase` in the fake log (K7.6: "A passphrase change does not"; "Entered again when done: ST-SH-19
  again and ST-UI-01; nothing is written"); RED: fails with its row; the leg's own check may already hold after G4;
  catches a passphrase change that marks `Steel plates` `!`.
- `ms_kit_erase_sealed` plan leg 1: after each of its five runs the `XDG_RUNTIME_DIR` folder holds no entry whose name
  starts `refugium-device-` (K9: "unlinked before the exit whatever the result"); RED: exit 2 unrecognised
  subcommand; catches a file left behind on a failed erase.

## Plan row (1)

`ms_kit_plan_two_payloads` (K4.2, K7.4, ST-SH-01's plural form, ST-SH-14; `tests/kit.rs`; G4). K4.2's own example
(16 `SEED` plates, one root, a phone wallet seed) cannot be a sitting: a card's seeds take the 16 letters A to P and
the phone wallet seed's letter must be one no other seed of the card has (base ST-HOT-04). The fixture gives the
same split with two roots. Run: line mode, `plan-split.txt`: root 1 `letters B,C,D,E,F,G,H,I`, root 2 `letters
J,K,L,M,N,O,P`, key A `make draws` (role creator), keys B to I `make grown root 1` and keys J to P `make grown root 2`
(no role creator among them), no `hot` block; steel set `SEED A` … `SEED P`, then the two `KEEP; DO NOT LOAD` plates
(K4.2: payload 1 = 17 plates, 250 bytes; payload 2 = root 2's plate, 42 bytes). The draws and passphrases as the
builder's fixture answers; `skip` at ST-W-L1; the password answers of `ms_w1t_line_plates_password`; an empty line at
ST-SH-02; at each ST-SH-08 `skip`, then `y` at ST-SH-13; an empty line at ST-SH-02 of payload 2, at ST-SH-15 and at
ST-UI-01; Enter at the end. Expected: ST-SH-01 holding `from 2 sealed payloads, one after another`; ST-SH-02 starting
`payload 1 of 2:`; ST-SH-06 starting `payload 1 of 2 is written`; 17 ST-SH-08; ST-SH-14 `payload 1 of 2 is done;
payload 2 holds "KEEP; DO NOT LOAD".`; ST-SH-02 starting `payload 2 of 2:` and ending `, or type none to cut no more
steel plates (mr-sitting then erases the SeedHammer)`; ST-SH-06 starting `payload 2 of 2 is written`; one ST-SH-08;
ST-SH-15; ST-SH-16; ST-SH-19 `steel plates: no steel copy: ` and the 18 titles; exit 0; the fake log in order
`version`, `version`, `load …`, `version`, `load …`, `version`, `erase -r 0x10E00000 0x10E10000`, `save …` (no `erase`
between the two `load` calls). RED: no ST-SH-01 (no Steel plates row before G4's GREEN); no ST-SH-14. Catches: one
payload for a set the K4.2 limits split; an erase between payloads.

## Tests that change (K14; 42 existing tests, each with its rule and step)

Rules: A deleted in the commit that removes the code it tests, only because a named replacement is green; B and C
rewritten in the RED commit of the step; D: none (K14's former Group D tests are in C, rewritten at G4, or at G6 for practice). "RED" says whether the
rewritten test must fail at its RED commit: `fail` is required; `report` means the new expectation may hold
already (K14 says its text is unchanged) and the builder reports the RED outcome in the PR description.

| Test | Rule | Step | RED | Replaced by or change |
|---|---|---|---|---|
| `ms_payload_one_block` | A | G4 | n/a | `ms_kit_no_payload_at_paper_step`, `ms_kit_payload_holds_the_steel_set` |
| `ms_w1t_plates_sealed_vectors` | A | G4 | n/a | `ms_kit_blob_vectors` |
| `ms_w1t_plates_sealed_open` | A | G4 | n/a | `ms_kit_blob_open_refusals` |
| `ms_w1t_plates_digest_vectors` | A | G4 | n/a | none (ST-PL-21 withdrawn) |
| `ms_w1t_plates_digest_line` | A | G4 | n/a | none |
| `ms_w1t_line_plates_digest` | A | G4 | n/a | none |
| `ms_w1t_plates_file_sealed` | A | G4 | n/a | `ms_kit_write_failure` |
| `ms_sit_engrave_no_resends` | B | G4 | fail | `n` at ST-PL-02 shows the words again; no plates file |
| `ms_sit_brought_12_yes` | B | G4 | fail | the Steel payload holds a 16-byte ms1 for `SEED M` |
| `ms_sit_brought_plate_choice` | B | G4 | fail | `y`: steel set holds `SEED K`; `n`: not |
| `ms_sit_plates_write_failure` | B | G4 | fail | the failing write is the Steel row's: ST-HARD-03 then ST-SH-02 |
| `ms_w1t_plates_rng_fail` | B | G4 | fail | the iv failure is at K7.2 step 3 |
| `ms_w1t_plates_password_back` | B | G4 | fail | region `10E00000.bin` opens with PW6 by `blob::open` |
| `ms_w1t_practice_plates_password` | B | G6 | fail | the emulator file opens with PW6 by `blob::open`; its ST-PW-01 anchor is K11's head `plates password. The SeedHammer cuts` (practice keeps today's text until G6) |
| `ms_w1t_practice_dirs` | B | G6 | report | one more leg: a folder holding `refugium-emulator-70000007.bin` (`abc`) (the new leg holds today: `start_case` refuses only the four practice file names) |
| `ms_w1t_wait_text_lock` | B | G4 | fail | ST-W-01 or ST-W-01b where ST-W-01c was; one new leg after a Steel write |
| `ms_w1t_wait_text_swap` | B | G4 | fail | as `ms_w1t_wait_text_lock` |
| `ms_ram_none_warns` | B | G4 | fail | ST-PL-01b is K11's text |
| `ms_hard_wipe_failure_text` | B | G4 | report | its `plates` file is a region image |
| `ms_sit_transcript_drawn` | C | G4 | fail | ST-PL-01 K11's text; ST-PW and ST-SH texts before ST-END-01 |
| `ms_sit_transcript_hot` | C | G4 | fail | as `ms_sit_transcript_drawn` |
| `ms_sit_transcript_root` | C | G4 | fail | as `ms_sit_transcript_drawn` |
| `ms_walk_root_plate_screen` | C | G4 | fail | ST-PL-01 K11's text |
| `ms_tui_dice_hand_bits_toggle` | C | G4 | fail | ST-PL-01 K11's text |
| `ms_w1t_line_plates_password` | C | G4 | fail | "before ST-PL-01" becomes "after ST-W-L1's answer" |
| `ms_w1t_line_plates_password_eof` | C | G4 | fail | end of input after the hand-back is ST-END-04 |
| `ms_w1t_step_marks` | C | G4 | fail | the two rows stand after `Wallet check`, before `End` |
| `ms_sit_stop_at_end_prompt` | C | G4 | report | unchanged text; no write runs in that row |
| `ms_sit_root_fp_screen_only` | C | G4 | report | the region image holds no fingerprint bytes in clear |
| `ms_w1t_practice_e2e` | C | G6 | fail | practice runs both rows; the case's ms1 typed at each ST-SH-08 |
| `ms_w1t_practice_e2e_tui` | C | G6 | fail | as `ms_w1t_practice_e2e` |
| `ms_w1t_practice_prefill_line_mode` | C | G6 | fail | `brought-phone-2` input: empty lines and the ms1 strings |
| `ms_w1t_practice_footer_texts` | C | G6 | fail | ST-PF-11 K11's text; ST-PF-28 on every Steel screen |
| `ms_w1t_plates_check` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_plates_count` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_plates_source_coins` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_plates_source_os` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_plates_source_pills` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_plates_password_no_ram` | C | G4 | report | its ST-PW-01 anchor is K11's head `plates password. The SeedHammer cuts`; with no RAM folder the row is still not listed (K6, K7.1) |
| `ms_w1t_practice_plates_footers` | C | G6 | fail | ST-PW-01 is K11's text; the row stands at its K3 place in practice (K7.8) |
| `ms_w1t_back_words_shown_confirm` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |
| `ms_w1t_x_bk03_brought_plate` | C | G4 | fail | ST-PW-01 is K11's text; the password answers follow ST-W-L1's answer (K3) |

Also changed with them: `crates/mr-sitting/tests/fixtures/glossary-entries.txt` and `ms_w1t_glossary_all`,
`ms_w1t_glossary_one` (G7, K18 item 6; not in K14's list). New fixtures: `plan-split.txt` (the plan row's, above: 16 keys A to P and two
roots, no `hot` block), `kit-two-cards.txt` (K13 `ms_kit_write_ok`).

Also changed, not in K14 by name (K14's last Group C sentence): each test that waits on today's ST-PW-01, ST-PW-09,
ST-PL-01 or ST-PL-21 text, or answers the `Plates password` prompts before the plate prompts, is rewritten in the RED
commit of the step that changes what it waits on (G4 for `sit`, G6 for practice); only that anchor or its walk
changes, and none is deleted. Known now: `ms_w1t_layout_80x24`, `ms_w1t_handback_enter_writes`,
`ms_w1t_x_step_labels` (the step list gains `Plates password` and `Steel plates` after `Wallet check`),
`ms_sit_plates_tmp_link_removed` (its `plates.tmp` link planted before the Steel row's write),
`ms_sit_wipe_on_sigterm` (waits for ST-PL-01, K11's text, not ST-PL-21; the RAM folder exists with no `plates`
entry), `ms_walk_tui_plate_pass_hidden`, `ms_walk_tui_plate_refusal_visible`, `ms_tui_root_dice_hand_bits`
(`to_plate_pass` without `plates_row`), with their TRACE rows (`design/TRACE_mr_sitting.md` `ms_w1t_layout_80x24`,
and the W1T spec row at section T21 `ms_w1t_layout_80x24` as a K15 note line). The shared walks
(`common::c_answers`, `common::PLATES`, `common::c_tail`, `common::to_plate_screen`, `common::ST_PL_01_C`,
`w1t_line.rs` `to_pw` and `ST_PW_01`, `w1t_tests` `script_of` (`Draw::Standard`), `PW_01` and `PLATES_ANSWERS`
after `enter_until(PW_01, ..)`, `plates.rs` `to_row`, `wait.rs` `to_hb_with`, `w1t_pty.rs` `to_plate_screen`,
`sit_brought.rs` `plate_tail`, `tui.rs` `plates_row` and `to_plate_pass`) take K11's ST-PW-01 head
`plates password. The SeedHammer cuts` and K11's ST-PL-01 and move the plates answers after the wallet check's
answer in G4's RED commit; every test that only walks through them changes with them (a practice test keeps its
own today's-text anchor until G6). G4's RED commit message lists by name every test it changes that the Tests
table does not hold; `green G4`'s unfiltered suite run fails on any it missed.

## K18 build impact to step map (each a FOLLOWUPS `owed-to-build` line; ids proposed in the report)

| Item | Owed id | Closed by | Check |
|---|---|---|---|
| 1 | `kitday-bi-1` | G1 | the five G1 rows pass; V2-A and V2-B sha256 literals match |
| 2 | `kitday-bi-2` | G4 | `ms_kit_public_pack_vectors` passes; `sealed.rs` holds no `pub fn seal`, `pub fn open` or `pub fn plate_digest` |
| 3 | `kitday-bi-3` | G6 | every G4, G5, G6 row passes; the Group A to C tests as above; `ms_kit_plan_two_payloads` |
| 4 | `kitday-bi-4` | G4 | `ms_kit_order_steel_after_wallet_check` and `ms_kit_picotool_unusable` (fake log, argv) |
| 5 | `kitday-bi-5` | G3 | the six G3 rows pass |
| 6 | `kitday-bi-6` | G7 | `ms_w1t_glossary_all` (22 entries) and `ms_w1t_glossary_one` pass |
| 7 | `kitday-bi-7` | M | toolkit `make audit` and `ci/doc-flag-lint.test.sh` green; the pin bump at F |
| 8 | none | withdrawn | nothing built: K18 item 8 is withdrawn (STOP-1 as ruled); the row's test runs the printed command |
| 9 | `kitday-bi-9` | W3 | not this build's; closed by the W3 stick build (the README paragraphs until W3 are G3's and G6's) |
| 10 | `kitday-bi-10` | ME | not this build's; closed by the ME FOLLOWUPS line |
| 11 | `kitday-bi-11` | H-S3 | hardware, after F: Brian's |
| 12 | `kitday-bi-12` | F | `w6-plates-device-path` and `w6-plates-title-device` closed |
| 13 | `kitday-bi-13` | fork | not this build's; G6's merge waits on it |

## Test seams

- The fake picotool (K12a) is put first on `PATH` for every `sit` and subcommand run of the binary by the harness
  helper G3 adds. The in-process rows (`src/w1t_tests/`) never read the process `PATH`: the runner takes the program
  it spawns and the extra environment it passes (the `FAKE_PICOTOOL_*` variables) from a unit seam in
  `crates/mr-sitting/src/` (not a flag, as W1T section T9.2's RNG seam), and the `Driver` sets that seam to the fake's
  absolute path for every run. The seam's default is the bare name `picotool` looked up on `PATH` (one unit assert in
  `ms_kit_back_erases_first`). A binary run that tests the absence of picotool (`ms_kit_picotool_unusable` leg 1,
  `ms_kit_erase_sealed`'s no-picotool case) uses a `PATH` that is one empty folder of the test's, never the inherited
  `PATH` with the fake's folder removed. Nothing reaches a real board: no row runs the real `picotool`. The fake also keeps a copy of the file argument of every `load` call, a failed call too and before FAKE_PICOTOOL_FAIL is applied, as `$FAKE_PICOTOOL_DIR/load-<call number>.bin` (K12a's log and regions are unchanged, and no row's assertion on them changes); `ms_kit_write_failure` compares bytes 32-43 and 16-31 of `load-3.bin` and the next `load-<n>.bin`, and `ms_kit_back_erases_first` the iv of its two `load` copies.
- The iv draw uses W1T's RNG seam (`getrandom::fill` test seam, section T9.2) where a row needs fixed bytes; the
  rows that compare ivs (`ms_kit_write_failure`, `ms_kit_back_erases_first`) use the real draw.
- The practice server's folder and first port are a unit seam inside `crates/mr-sitting/src/` (not a flag, K7.8);
  the unit rows hold the seam, the binary's defaults (`/usr/share/mr-sitting/emulator/`, port 8270) are one unit
  assert in `ms_kit_practice_emulator_served`. `ms_kit_practice_emulator_wiped` leg 2 and
  `ms_w1t_practice_dirs` drive the binary with `XDG_RUNTIME_DIR` a test tmpfs folder.
- The RAM folder is a test tmpfs through `XDG_RUNTIME_DIR` as the base rows do; the hand-back and plan fixtures are
  the base's (`plan-c.txt`, `plan-root.txt`, `plan-full.txt`). `ms_kit_readback`'s two-plate run uses `plan-root.txt`
  (its steel set, `SEED D` and `KEEP; DO NOT LOAD`, is K13 `ms_kit_back_change_recut`'s).
- `ms_kit_change_marks_steel` runs on `plan-full.txt` (TUI frame) with the answers of base row
  `ms_sit_transcript_hot` (empty passphrases) to the `Steel plates` row's end; its K13 change is `Seed C`'s random
  bits (`y` at ST-BK-01) together with a new passphrase for `Seed D` (key D, `make grown root 1`), so "naming only
  `"SEED C"`" also checks that a plate whose passphrase alone changed is not named; its plan leg 1 changes only
  `Seed D`'s passphrase.

## Gate

`scripts/plan-gate-sitting-kit-day.sh plan | --self-test | red N | green N | final` (committed; reuses
`scripts/spec-gate-sitting-kit-day.sh` and `scripts/trace-quote-check.py`):

- `plan`: no code fence in this file; every K13 row name of the spec is in the Rows table with a step; every
  `ms_kit_` row of the table names a K13 row or the one plan row (`ms_kit_plan_two_payloads`, owed id `kitday-bi-3`);
  every K14 name of the spec is in the Tests table with a rule and step (42) and none else is; every K18 item 1 to 13
  is in the map; the spec's K11 ids map to rows through the coverage tsv (each id the spec's K13 or K14 text pins
  has a listed row; the others are listed `unpinned`); every quoted sentence of the tsv occurs in the spec and every
  row it names exists; the counts in this file's "Counts" line equal the computed ones; the spec gate default.
- `--self-test`: plants one defect each into a copy (a row deleted from the table, a row renamed, a K14 name dropped,
  a K18 item dropped, a quote changed, a count changed, a code fence added); each must fail.
- `red N`: the rows and K14 rewrites with `fail` of step N (nextest filter built from the tables) all FAIL, at least
  one test per row name matched, each name matched once; every row of an earlier step passes.
- `green N`: the rows of steps up to N pass, each name matched once; K14 Group A names of steps up to N match 0
  tests; then the unfiltered `-p mr-codec -p mr-sitting` suite passes (a test the step breaks that
  no table names fails here, not at `final`); for N 4 the sealed.rs removal check and for N 7 the glossary count (22).
- `final`: `green 7`, the errata check (`trace-quote-check.py`), then CI's own commands as `.github/workflows/ci.yml`
  has them: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`,
  `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`, `cargo test --locked
  --workspace --doc --all-features`, `cargo doc --locked --workspace --no-deps --document-private-items
  --all-features`, the parity suite (`-p mr-sitting -E 'test(/^parity::/)'`, needs `unshare -rnm`), the trace scripts and their self-tests; with `TOOLKIT_REPO` set, `make audit` and
  `ci/doc-flag-lint.test.sh`. The mutation gate is separate (step F).

Counts the gate checks: spec K13 rows 38, plan rows 1 (39 in the Rows table); K14 tests 42 (A 7, B 12, C 23, D 0);
K18 items 13; K11 ids 58 (withdrawn 1; pinned by a spec row or K14 test 50; unpinned by the spec 7, of which the plan pins 4: ST-SH-14, ST-T-20, ST-G-E15, ST-G-E22, and 3 stay unpinned: ST-KIT-04, ST-KIT-12, ST-KIT-13); plan legs 10; steps G1 5 rows, G2 1, G3 6, G4 15, G5 5, G6 7 (G7 0).

Does not cover: that the build's code is right or that any RED row fails for the reason its cell names (the build's
`red N` shows the failure, the mutation gate the rest); that a row's step is the earliest it can pass; the wrong-build
mutants of the Rows table (not run: no code exists; the build's mutation gate and the builder's own mutants in the PR
description); that a TUI or practice row's expected text is what the screen prints (the build writes the tests from
K13); the device (no board; hardware row H-S3); the emulator itself (item 13); the toolkit's full CI unless
`TOOLKIT_REPO` is set; Windows and macOS CI; the regtest job (no Core); prose and wording (WORDING_REVIEW);
independent review.
