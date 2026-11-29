# R0 — fold I implementation plan, round 1, lens B (buildability and test integrity)

- Artifact: `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `e9e4153a` (branch `claude/fold-i-build`; the worktree HEAD is now `a2cb281c`, which adds only `design/agent-reports/fold-I-B6-journeys.md` changes).
- Question: can one implementer execute this plan phase by phase, TDD, against the real code at HEAD, with every phase gate meaningful?
- Reviewer: independent R0, read-only (nothing built; all evidence comes from greps and scripts run against the tree).
- **Counts: 1 Critical, 10 Important, 4 Minor, 2 Nit.**

## What was machine-checked and holds (not findings)

- **Line map.** Every cited code line resolves to the named item at HEAD: §1's line map, FI-1…FI-10 "Files" and the signatures quoted as existing. This covers `header.rs` 55/386/468/666/688/781/830–836, `identity.rs` 151/179/192, `card.rs` 253/427/754/884/922/964/1348, `upgrade.rs` 282/410/520, `eval.rs` 380/756/811 (sole chain-formula site; `grep MAX_CHAIN\|2 \* (` finds no other), `seeds.rs` 409 `read_ms1` and 1408, `chunked.rs:633` `encode_card_strings`, `bip85.rs` 43/64, `seating.rs` 1936/5243/5252/5290/5791, `plates.rs` 858/920/987/1586/2386, `guard.rs` 1006/1259/1425/1644/2283/2879/2956, `kits.rs` 45/590/1193/1520/1636/2190/2518/2998/3039/3126/3862, `handout.rs` 1097/1195, `error.rs` 13/18/26/104/4053, `main.rs` 46/81 (`UnitsArgs`)/99–121, `create.rs` 60/652/676/890/1164/1583/2336/3330, `common.rs` 2109/2135, `out.rs:89` and `exit_codes.rs` (`SUCCESS`/`FAILURE`/`USAGE` = 0/1/2).
- **Dependencies.** `ms_codec::encode`, `Tag::ENTR` and `Payload::Entr` exist (vendored `tag.rs:16`, `payload.rs:44`). The word list is reachable from mr-cli tests via `SeedLanguage::words()` (`seeds.rs:187`).
- **Re-quoted and regression rows.** All 20 resolve to the cited file and TRACE line (e.g. `pr43_…` at TRACE L8139, `m11_fold_address_trailer_every_run` in `m13b_fold_r3.rs`).
- **A5 reproduces.** 46 / 12 (10 `m13a_fold_r5__*`) / 2 / 18 / 438 / 127 / 11 / 2360 / 1083. `trace-quote-check.py` reports 193 allowlisted, 0 new, 0 stale.
- **Canonical rule 7.** Its absence is correct: the spec has "7 (none …)" at L10099.
- **R1 is plausible.** `verify.rs:643` counts seats from `card.seat_letters`, and seating goes through the library's `SeatingCard::of` (`seating.rs:65`).

**A6 output** (run on the plan):
```
FI-1 23
FI-2 23
FI-3 40
FI-4 41
FI-5 14
FI-6 6
FI-7 26
FI-8 16
FI-9 4
FI-10 16
---
8        (grep -c "^- Re-quoted\|^- Unchanged")
```
No row-shaped line escapes A6's pattern: `awk '/^- `/'` minus the A6 match prints nothing, and no row name is duplicated. The §4 per-item counts agree, e.g. FI-7: 26 − 3 = 23.

---

## Critical

### RB-C1 — FI-1 re-pins the address golden in the one phase where no address may move, and room's real address change (FI-5) has no guard

- **Plan:** L200–201 says "the 11 sources with a literal `mr1` string re-pinned (`m15_offline.rs` golden included)". L710–713 runs the Core rows "at FI-1 close … and at FI-11". FI-5 (L377–408) lists no address re-pin.
- **Evidence, m15_offline:**
  - `m15_offline.rs` is **not** among A5's 11 `mr1`-literal sources. The `grep -lE '"mr1…'` list is jf5_items, codec jf3_items, m13a_fold_r6, jf6_items, m2_string, m6_payload, jf_items, m8_chunks, `main.rs`, `corpus.rs`, `corpus_m6.rs`.
  - Its `GOLDEN` (`m15_offline.rs:421`) pins **addresses**, receive and change 0, for members `0:0` and `1:0`, checked by `assert_eq!(got, want, "pinned rehearsal addresses")` at L649.
- **Evidence, the spec:**
  - L10140–10142: "Unchanged: … the payload P per shape, the seat path formula …".
  - The chain is `c = 2·(S_total·e + σ)` (L10031). For K = 1 with no room it equals today's `2·(S·e+s)` (`eval.rs:811`).
  - L10034–10035: "`create` reserves 16 by default". That arrives with `--room` in FI-5, and it changes every e ≥ 1 member of every `create`-made card, `1:0` included.
- **Other address pins:** `grep -rlE '\b(tb1|bc1|bcrt1)[qp]…{38,}' crates/*/tests` finds 9 files: 1 test source, 3 snapshots and 5 corpus vectors.
- **Problem:**
  - FI-1 must leave every address byte-identical. Re-pinning the golden there turns the only address-stability guard into a gate that cannot fail: an FI-1 defect that moves a one-shape card's addresses (wrong `base_k`, `S_total` read as `S_0 + room`, or an off-by-one in the regrouped flags feeding the evaluator) would be accepted as a "re-pin".
  - The legitimate change comes in FI-5, where the plan neither expects it nor scopes the ripple, and the Core spend rows don't run at FI-5 close. This is a false PASS on a funds-moving defect.
- **Fix:**
  - FI-1: state that the 9 address-holding files, m15's `GOLDEN` included, must not change, and any drift in them is a FAIL. Remove "(`m15_offline.rs` golden included)".
  - FI-5: add the re-pin of e ≥ 1 addresses on `create`-made cards, each new expected chain index computed independently as `2·((S+16)·e + s)` and quoted in the commit. Keep `upgrade`'s room = 0 cards unchanged as a guard.
  - Run `scripts/regtest-spend/run.sh` at FI-5 close too.

---

## Important

### RB-I1 — D3 forces an edit to `verify.rs`, an item-(13) "unchanged" file

- **Plan:** L89–95 (D3) moves `axis`, `units`, `slots`, `table` and `own_wallet` out of `Header` into `ShapeHeader`, and claims "so the 5 item-(13) files compile unchanged". L589 then gates on `git diff --stat … verify.rs` printing nothing.
- **Evidence:** `grep -nE '\bh\.(table|own_wallet)' crates/mr-cli/src/verify.rs` finds:
  - `verify.rs:601` `let h = &card.header;`
  - `:607` `guard::policy_warnings(ev, &h.table)`
  - `:637` `own_wallet_line(h.own_wallet.as_deref())`
  - `:865` `if let Some(marks) = &h.own_wallet`

  These are field accesses, not methods, so no accessor on `Card` can satisfy them. hot.rs, history.rs and sibling.rs touch only `header.bundle`, which stays.
- **Problem:** FI-1 cannot compile without editing `verify.rs`, so the item-(13) check in FI-11 fails, or the implementer hits R1's "stop and ask" for a reason R1 does not describe.
- **Fix:** Pick one and state it in D3:
  - (a) `Header` keeps shape 0's per-shape fields in place and gains `more_shapes: Vec<ShapeHeader>` for k ≥ 1, plus `s_total`.
  - (b) Record that item (13) excludes `verify.rs`, and get owner sign-off.

  Option (a) also shrinks RB-I2.

### RB-I2 — The D3 refactor has no staging, and FI-1's file list omits about 100 test constructions it breaks

- **Plan:** L146–160 (FI-1 Files) lists src files and corpus vectors only. L126–128 says RED is "committed failing" and then GREEN follows.
- **Evidence:** `grep -rnE 'Header \{'` counts struct literals per file: `m4_header.rs` 52, `corpus_m4.rs` 11, `header.rs` 6, `m7_identity.rs` 4, `corpus_m8.rs` 4, `chunked.rs` 4, plus about 15 more files. Field reads of the moving fields (`header.`/`h.` + `axis|units|slots|table|own_wallet`) appear in 27 files, among them `m13a_create_core.rs` 14, `m4_props.rs` 9, `m5_rows.rs` 8, `m13b_upgrade_guard.rs` 8, `decode.rs`, `member.rs`, `export.rs`, `address.rs`, `current.rs` and `create.rs`.
- **Problem:**
  - Moving the fields breaks both crates' single test binaries until every site is edited.
  - The RED commit cannot then show "every other row passes" (FI-0's baseline), and the refactor's own regressions are hidden inside the RED/GREEN noise.
- **Fix:** Add an FI-1a step: a behaviour-preserving refactor commit, K = 1 only, that introduces `ShapeHeader` / `CardShape` and rewrites the existing sites. It closes with the full suite at FI-0's count (3459 pass) and zero corpus or snapshot drift. FI-1's RED rows follow it. List the touched test files.

### RB-I3 — RED rows that call not-yet-existing library API cannot be "proved failing" in a one-binary test crate

- **Plan:** L126–129: "RED is proved failing by running the rows by exact name (count of failures quoted)". New API is called from RED rows in FI-1 (`ShapeHeader`, `shape_display_id`, `encode_card_shapes`, `set_id_shapes`, `Card::shape`), FI-2 (`bip85::chain`, `root::*`, `mask_of`) and FI-6 (per-shape stubs). FI-8's codec `fi8_unengraved.rs` uses new `Unengraved` fields.
- **Evidence:**
  - `crates/*/tests/all.rs` builds one binary per crate (66 and 105 `#[path]` mods), so one unresolved name makes the whole `codec_tests` binary fail to compile and zero tests run.
  - Fold H's RED (`df5e9288`) was CLI-text only and compiled.
  - `Unengraved` (`guard.rs:2877`) derives no `Default`, and 5 test literals break when fields are added (`m9_guard.rs` ×2, `jf_items.rs`, `pr41_build.rs`, `jf4_items.rs`), including the rows FI-8 calls "Unchanged" (L503).
- **Problem:** The RED evidence (a failure count) cannot be produced. An implementer will either skip it or write GREEN code first.
- **Fix:**
  - Specify per phase that RED first adds the proposed signatures as stubs (`todo!()` / `unimplemented!()`, or returning a sentinel error) so the binary compiles. The RED count is then the rows that fail by panic or assertion.
  - Name the existing test files that need mechanical edits (struct literals) in RED, and say those edits change no assertion.

### RB-I4 — D4's "the corpus drift gate then compares the build with those literals" is false at HEAD

- **Plan:** L99–105 (D4), and L198–199: "corpus regenerated (`mr vectors --out`) and checked equal to D4's literals".
- **Evidence:**
  - `corpus_drift_gate` (`crates/mr-cli/tests/m1_cli.rs:73–108`) runs `mr vectors --out` into a temp dir and compares it file for file with the committed `tests/vectors`. It never reads a script's output or any literal.
  - §7 never runs `scripts/fold-i-identity.py`.
  - The script needs `P_k` bits, a shape-block encoder and a rows/preset table encoder. The plan does not say where `P_k` comes from or which header forms it supports.
- **Problem:**
  - Only the 3 FI-1 (V) rows that embed the script's literals are independent.
  - The "checked equal to D4's literals" step for the 127 regenerated vector files has no mechanism. Regenerating and committing makes the drift gate pass by construction, which is exactly what D4 says must not happen.
  - Nothing ties the committed script to the literals afterwards, so an edit to either drifts silently.
- **Fix:**
  - Scope D4 to named vectors: e.g. a K = 1 preset-table card, a K = 2 card and a K = 3 card, giving set id, digest and each display id.
  - Inputs: `P_k` hex taken from md-codec's encoder (unchanged by fold I) and the header field values, written in the script.
  - Add a codec row that reads those vectors' corpus files and asserts the D4 literals.
  - Add `python3 scripts/fold-i-identity.py --check` (it recomputes and diffs against the literals in the test source) to §7.
  - Reword D4 so it no longer credits the drift gate.

### RB-I5 — FI-4's RED rows depend on FI-5 (shapes) and FI-7 (kit lines, label constant)

- **Plan:**
  - FI-4 rows L336 `fi_create_root_prompts_and_stdin_order` ("two roots": only J3b has two roots).
  - L350 `…_t20c_cases` (J3c).
  - L352 `…_t20c_fact_line_byte_identical_three_causes` (J3 map typo).
  - L368 `…_report_per_shape_and_one_root_lines` (per shape).
  - §6 L687: `j3` is "three shapes over seven seats", which needs `--shapes`, built in FI-5 (L382).
  - L363 `fi_create_root_heir_plate_string_on_stderr` ("kit bob, ms1 plate of D: engrave this ms1 string").
  - L372 `…_t24_on_stderr_quotes_default_label`, whose label constant the plan builds in FI-7 (L436–438).
- **Evidence:** The "kit <name>, ms1 plate of <L>: …" lines are built in `mr_codec::kits::build_kits`'s prints (`kits.rs:1636–1662`, the `ms encode` mint line). FI-7 (L431) is where the plan changes them. The spec ties both rows to L13676.
- **Problem:** These FI-4 rows cannot go GREEN in FI-4, or FI-4's GREEN must quietly build FI-5's `--shapes` and FI-7's kit lines.
- **Fix:** Move the J3/J3b/J3c/per-shape rows to FI-5's end, or to a short FI-5b, "root runs over shapes". Move the heir-plate row to FI-7 (its kit line) and keep FI-4's stderr root-plate row. Either create the default-label constant in FI-4 and state that FI-7 reuses it, or move T24 to FI-7. An alternative is reordering to FI-5 before FI-4.

### RB-I6 — FI-2's scan row fails on the corpus already committed at HEAD

- **Plan:** L254 `fi_root_scan_every_letter_a_phrase_is_listed` scans "spec, TRACE, `crates/*/tests/**`, `src` literals". L227–231 restricts fixtures to fresh draws.
- **Evidence:** The command was a stdlib Python scan of `crates/*/tests/**`, `crates/*/src/**/*.rs`, the spec and TRACE, for 24 consecutive BIP-39 words with a valid checksum and word 1 index < 128 (letter A). It found 6 distinct tails:
  - 4 in corpus vectors: `m10a_refuse_passphrase_letter.json` (2), `m10a_refuse_passphrase_twice.json`, `m10a_refuse_seed_count.json` (2). These are letter-A seeds from `corpus_m10a.rs` `test_entropy(0, …)`.
  - 2 in the spec: the zero tail and one source root.

  The m10a tails are in neither list the spec allows: not published roots, not fresh fixture draws.
- **Problem:**
  - At FI-2 the scan goes red on HEAD's own corpus, and the plan gives no disposition.
  - The tempting fixes weaken the scan (excluding `vectors/`) or misuse `TEST_FIXTURE_TAILS`.
- **Fix:** Rule in the plan which of these it is: (a) list these m10a tails in `TEST_FIXTURE_TAILS` with a comment "pre-fold letter-A test seeds, not roots" (they are used only in test sources, so this is spec-compatible), or (b) re-derive the m10a letter-A seeds and re-pin those vectors. Also make the scan's coverage of `tests/vectors/*.json` explicit.

### RB-I7 — FI-10 lists `fh_1` as "unchanged", but D6's help layout makes it fail

- **Plan:** L570: "Unchanged, run as regressions: `fh_1_help_prints_the_procedure_word_for_word`". L634: "(unchanged row)". L115–117 and L539–540: `after_help` becomes fold H's procedure **then** the thirteen sections.
- **Evidence:** `crates/mr-cli/tests/fh_items.rs:546`:
  ```rust
  assert!(help.trim_end().ends_with(want.trim_end()), "{help}");
  ```
  This requires fold H's block to be the **end** of `mr --help`.
- **Problem:** FI-10's GREEN fails a row the plan says stays unchanged, so FI-10 cannot close as written. Note that FI-10 commit 1's RED/GREEN for (12a) is still sound, because the sections arrive later.
- **Fix:** In FI-10's RED, amend `fh_1` to assert fold H's block is immediately followed by the first section heading (or by the end of help when there are no sections). Re-quote it in TRACE, and move it from "Unchanged" to "Re-quoted (expectation)".

### RB-I8 — The 21 "→FI-10" prefix rows have no gate proving they were tightened

- **Plan:** L77–88 (D2) and L569: "Amended to their whole text (row names unchanged): every →FI-10 row of FI-3, FI-4, FI-7, FI-8".
- **Evidence:** `awk '/^### FI-/{p=$2} /^- `…` \(.*→FI-10/{n[p]++}'` gives FI-3 3, FI-4 6, FI-7 9, FI-8 3, so 21 rows. FI-10's exact-name gate count (A6) is 16 and excludes them. The RED failure count also excludes them.
- **Problem:**
  - A `contains`/`starts_with` row keeps passing after the pointer is appended. If any of the 21 is not amended, FI-10 closes green and that row pins only the prefix forever, a gate that cannot fail on the pointer.
  - `fi_root_refusal_tail_byte_for_byte…` covers only the refusal-tail texts (T6, T11m, disjoint, `--seeds`-in-mask, T20c, T20r). It does not cover the destroy line, wipe clause, no-card print, kit notes, re-mint lines, T8 or the heir re-run branch.
- **Fix:**
  - In FI-10's RED commit, amend all 21 to whole-text (`==` or `ends_with` of the full text with pointer). The RED evidence must show 16 + 21 = 37 failing.
  - FI-10's exact-name run must match 37, and an A6 variant counting `→FI-10` rows goes in Appendix A.
  - Optionally, add one FI-10 row that greps the test sources: no `→FI-10` row name may appear in a function using only `contains` on its text.

### RB-I9 — Re-quote timing contradicts the trace-quote gate, which fails on stale entries every run

- **Plan:**
  - L195 (FI-1), L404 (FI-5) and L520 (FI-9) say "allowlist entry dropped" in those phases.
  - L580–582 (FI-11) says "Drop the three allowlist entries" and "the re-quoted rows fixed in place" in FI-11.
  - L704–705 (§7 step 6): "0 new misses; in FI-11, 0 stale entries after the three drops".
- **Evidence:** `scripts/trace-quote-check.py:329–358` computes `stale` and exits non-zero when `new or stale or unparsed` (not `--report-only`). The three entries are at allowlist L109, L142 and L191.
- **Problem:** The TRACE quote fix and the entry drop must land in the same commit:
  - Drop in FI-1 with TRACE fixed only in FI-11 → a new miss, and FI-1's gate is red.
  - Fix the TRACE quote in FI-1 and drop in FI-11 → a stale entry, and FI-1's gate is red.

  §7's "stale only in FI-11" misreads the script.
- **Fix:** Each phase that re-quotes a row fixes its TRACE quote **and** drops its allowlist entry in the same commit. FI-11 then only verifies "193 − 3 allowlisted, 0 new, 0 stale". Correct §7 step 6 to "0 new, 0 stale" at every phase.

### RB-I10 — §7's per-phase close gate departs from CLAUDE.md in three places without saying so

- **Plan:** L574–582 (TRACE rows written only in FI-11), L591–596 (whole-diff review only in FI-11), L706–713 (exact-name count quoted "against the phase's row count (A6)"; Core rows only at FI-1 and FI-11).
- **Evidence:** CLAUDE.md "Process gates":
  - "A phase's RED rows are its TRACE rows".
  - "the phase's TRACE rows run by exact name … with the matched count quoted against TRACE in the phase-close commit".
  - "After each phase: a mandatory whole-diff adversarial review (`agent-reports/whole-diff-mr-<phase>.md`)".
  - "From M14 on, the gate also runs the `#[ignore]`d Bitcoin Core rows".
- **Problem:**
  - FI-1…FI-10 close with no TRACE rows, so the trace-quote check never sees the new rows' quotes until FI-11, and the count is checked against the plan rather than TRACE.
  - Ten phases close with no whole-diff review: FI-1 (wire and identity) and FI-2 (root derivation) are the riskiest to batch.
  - Core rows skip FI-5 (see RB-C1).
- **Fix:**
  - Write each phase's TRACE rows in its RED commit, with Phase `FI-n`, and count against TRACE by `grep -c '| FI-n |'`. FI-11 step 1 then becomes the section header and re-quote check only.
  - Either add a per-phase whole-diff review (`whole-diff-mr-FI-n.md`), or record D8 "one whole-diff review at FI-11, by owner ruling" and get the ruling.
  - Add FI-5 to step 8.

---

## Minor

### RB-M1 — Some RED rows pass before GREEN by design; the RED failure count must say so

- **Plan:** L190 `fi_card_version_stays_0_other_values_refused` ("`header.rs:830–836` unchanged"), L489 `fi_checklist_non_root_lines_unchanged`, likely L424 `fi_stubs_shape_0_equals_the_md1` (K = 1 today) and L449 `fi_kits_heir_keeps_the_restore_note`.
- **Evidence:** `header.rs:830–836` already refuses `version != 0`.
- **Problem:** A "count of failures quoted" (L128) will be short of A6's count with no stated reason, which invites either padding the test to fail or ignoring the shortfall.
- **Fix:** Mark such rows `(guard: passes at RED)` and state the expected RED failure count per phase as A6 minus guards.

### RB-M2 — A6's second command counts lines, not rows

- **Plan:** L787–789: "counted separately by `grep -c "^- Re-quoted\|^- Unchanged"`".
- **Evidence:** It prints 8 (lines). The rows on those lines total 19: 15 re-quoted (FI-1 7, FI-4 1, FI-5 3, FI-7 1, FI-8 1, FI-9 2) and 4 unchanged (FI-8 2, FI-10 2).
- **Fix:** Count the backticked row names on those lines per phase, e.g. `awk` with `gsub(/`[a-z0-9_]+`/,"")` returning the match count. Exclude the file names and `` `mr1` `` this would otherwise pick up.

### RB-M3 — FI-3's card-dependent `mr child` rows need a card before `create --root` exists

- **Plan:** L303–308 (per-seat lines, `--check`, T17, T23, nothing-to-check, no-card) in FI-3. §6 L675–679: `Journey::create_args` for J1 includes `--root -` (L684), which works only from FI-4.
- **Problem:** The plan does not say how FI-3's rows obtain a card with seat letters and child fingerprints.
- **Fix:** State that FI-3 builds its cards with plain `create --seat-map B,D --keys …` from `Journey::keys_from_children`, so no `--root` is needed. Or have `create_args` take a `root_mode: bool`.

### RB-M4 — The scan rows' synthetic inputs and the spec's compressed phrases are unspecified

- **Plan:** L251, L254–255.
- **Problem:**
  - (a) `fi_root_scan_flags_an_unlisted_or_misplaced_tail`'s "unlisted phrase in a test source" must be built at runtime or fed to the scanner as an in-memory input. A literal phrase in a test file would make the real scan (L254) fail on it.
  - (b) The spec writes its zero-tail and mask roots compressed ("`anxiety abandon ×22 actual`", "`avocado yellow abandon ×21 apart`"). A 24-consecutive-word scanner misses these, so `fi_root_published_list_holds_every_spec_root` needs ×N expansion and raw-input (coins, dice, pills) recognition.
- **Fix:** Say both in FI-2.

---

## Nit

### RB-N1 — §6's "B6 L…" citations name no file, and the journeys file changed after the plan

- **Plan:** §6 L685–693 ("B6 L371–380", "B6 L86, L269–272", …). Header items 2 and O1 (L22–25, L735–737) say B6 §5 "is not on this machine".
- **Evidence:** `a2cb281c` (after the plan's commit) rewrote `design/agent-reports/fold-I-B6-journeys.md` (+107/−139).
- **Fix:** Name the file, re-anchor the lines at `a2cb281c`, and update O1: the journeys can now be checked against it.

### RB-N2 — §1 overstates what mr-codec depends on

- **Plan:** L41: "`bip39`, `hmac`, `sha2` vendored".
- **Evidence:** `hmac` and `sha2` are mr-codec **dev**-dependencies only. `bip85.rs:21` uses `bitcoin::hashes::{hmac, sha512}`.
- **Fix:** Say "via `bitcoin::hashes`". This has no effect on the build.
