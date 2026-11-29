W-14 stage 2 spec fold r1: architect w14s2-r1 F1-F23, T1-T12 and P1 folded; S2 M2-M6 folded; 0 STOPs

# W-14 stage 2 spec (mr PR #119), fold r1 record

Fold commit `25145c4b` on `spec/w14-stage2` (base `b08d6c64`), Opus xhigh, brief coordinator
`briefs/w14-stage2-spec-fold-r1.md`. Inputs: the architect's ruling (coordinator
`agent-reports/architect-2026-10-28-w14s2-r1.md`, persisted 7fb68cba; binding); review r1
`design/agent-reports/w14-stage2-spec-r1-s1.md`, `-s2.md` and `-s3.md` (persisted `b08d6c64`). The
fold was written by scripts (scratch `fold_r1.py`, `fold_r1_p1.py`). The architect's fenced texts
were read straight out of the ruling, and every inline text was checked to occur in its report.
Each anchor had to occur exactly once, or the script stopped. Line numbers below are at
`25145c4b`.

## Per item (spec = `design/SPEC_refugium_mr1.md`)
- **F1** §4 P, L12679: the suggestion line's rule appended. **F2** §5c gift bullet, L16039: "Its kit is an heir's: …" replaced by the general rule and its exceptions.
- **F3** §5c, L16197: the bare-creator sentence after "stage 2 adds no AT4 or AT5 text.". **F4** §5c *Heir card modes*, L16643: the new paragraph "**A kit that holds no mk1 plate**", after the open bullet.
- **F5** §5d AT53, L22437; **F6** §6 *Unengraved sets*, L26285: the clauses inserted where the ruling says.
- **F7** needs line, L16319. **F8** *Refuge names and FIXED*, L27662. **F9** §7 table, the `gift` and `gift-solo` first cells, L28130-28131. **F10** G16, L28145. **F11** the menu sentence, L28159. **F12** *Privacy*, L28214.
- **F13** *Tests that change* preamble, L35180, rewritten from P1 (below). **F14** the tag paragraph's addition, L35231; the list (L35256-35304) is P1's measured union.
- **F15** Build impact (1), (3), (4), (7) and (9). **F16** a new paragraph at the end of E61 (`design/SPEC_ERRATA_mr_v0_1.md` L15055).
- **T1-T12** TRACE: QT and HC appended to the QMS/QMS3/QOHA bullet (L7552), and QSGA's ids (L7534).
  The new or replaced Rule cells are at `w14s2_delta_default` L7647, `w14s2_gift_presets` L7653,
  `w14s2_preset_menu` L7654, T5-T7 L7603-7605, T10 L7613, T8-T9 L7634-7635, the four typed rows
  L7665-7669 and `w14s2_typed_matches_print` L7670. The stage-2 Line cells were re-filled by the
  author's `fill_lines.py` (70 filled, 0 missed).
- **F17** the five rows were added to `scripts/trace-runs-rows.txt` and `trace-runs-allowlist.txt`.
  `w14s2_typed_matches_print` (T12) is classed "not printed", as F17 says.
- **F18** `design/WORDING_REVIEW.md`: the header (60 wordings), W46, and W55-W60 (L2278-2283). **F19** `design/SPEC_mr_codec_api.md` §3.7: Status, the call, three table rows and coverage rows 2, 4 and 8.
- **F20** `scripts/api-stub/lib_stub.rs`: the `Io` method, formatted as its neighbours (L931);
  Capture's field and method (L1237); `capture()`; `create_typed`; and the `TypedOutcome` and
  `KitView` fields.
- **F21-F23** FOLLOWUPS `w14-stage2-build-impact` (1), (3), (4) and (9); `w14-stage2-typed-results`; `w14s2-runs-owed`.
- **S2 M2-M6** (re-graded I in the ruling's "Also"; the reviewer's fix texts, verbatim):
  - M2: QMS reads "Q less `--preset none`" (L7537). This covers QMSF, QMS3, T11 and T12, which run QMS.
  - M3: lines 6 and 7 in `w14s2_shapes_name_refusals` and `w14s2_shapes_fixed` (L7636-7637).
  - M4: `w14s2_carry_over_no_names` (L7646). M5: `w14s2_refuges_block_text` (L7639). M6: `w14s2_band_readers`' decode leg (L7651).
- **S3 M1**: a "Must decide (Important)" line in FOLLOWUPS `w14-stage2-typed-results` (L5824), its first
  sentence quoted, citing the architect's "Also". It is not decided here.
- **Deferred**: new FOLLOWUPS entry `w14-stage2-spec-r1-deferred-minors` (L5853), status `deferred-minor`,
  owning phase "W-14 stage 2 build (re-grade if touched)". It holds 21 Minors and 15 Nits (S1 M-1…M-13 and
  N-1…N-6; S2 M1, M7-M11 and N1-N4; S3 M2, M3 and N1-N5), each title quoted, or its first sentence where it
  has none. It notes that S2 M2-M6 and S3 M1 left the list by the re-grade, and that F13 now carries S3 N5's
  invocation.

## M2 and M6, measured (`mr 0.1.0-dev (b08d6c64-dirty)`; code = `dd7cf5c7`'s, dev profile)
- **M2**: QMS's card (no `name`/`fixed` lines, `bob=cosigner:H`) with Q exits 2: "error: the argument
  '--shapes <file>' cannot be used with '--preset <none|classic>'". Q less `--preset none` exits 0:
  85a1f858a1609aec / b52e3de99162f8a2, shapes c34ab4d0 and 5e0831ee.
- **M6**: QOH's command on signet, then `mr decode … --network signet`, prints "slot 0 at epoch 0: deadline
  height 1,260,000 (≈ 2042-03-25)". On regtest it prints no date. With `--height` it exits 2
  ("unexpected argument '--height' found"). The band from 1,598,918,400 at ×570 s and ×630 s is
  2043-06-05 … 2045-10-27, matching the reviewer's text.

## P1
- **Clones.** One scratch clone of `dd7cf5c7` per probe at `/scratch/cache/w14s2-fold-r1-probe-<p>`, each
  with its own target `/scratch/cache/w14s2-fold-r1-target-<p>`.
- **Command.** `MR_REQUIRE_BITCOIND=1 MR_BITCOIN_BIN=<Core> cargo nextest run --locked --workspace
  --no-fail-fast --run-ignored all`, run once each. <Core> is
  `/nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin` (Bitcoin Core v31.1.0), because
  `/usr/local/bin` is Satellite v0.2.4 and `/usr/bin` is Core v25.
- **Control:** 4,370 run, 4,367 pass, and all 31 `m14_regtest` rows pass. The 3 failures are the
  capture-only rows `fj1_capture_base`, `fj2_capture_base` and `fj3_capture_kit_base`: they assert
  `FJn_CAPTURE=1` before writing anything, and they fail in every run. Step 5 subtracts them.
- **Failures beyond the control:** d 23, b2 94, k 42, t2 22, c2 24, c3 24 (the same set as c2), p 4.
  No `m14_regtest` row fails under any probe. d, k, t2, c2 and c3 equal the old lists exactly.
- **Greps.** Grep 1 finds `jf2_30_pre_genesis_height_one_undated` and `jf8_export_impossible_tip_no_dates`
  (b). Grep 2 finds `m13a_create_core`'s `PRESETS`, read by `m13a_create_flag_template_preset` and
  `m13a_create_vec_presets_six` (p). Its other hits are not p entries: `m13a_common::preset_template` (a
  helper), `m13a_create_vec_preset_weights` (unchanged by F14) and a single preset run.
  - `pr39_cheapest_form`'s list holds the six templates, not names, so the name grep cannot see it.
    `pr39_coldcard_presets_and_row_ops` (p) enters as one of the lists "F14 names the ones known" (step 4).
- **Union:** 175 distinct tests in 49 files; tags b 95, d 23, k 42, t2 22, c2 24, p 7. It holds every F14
  addition and `m13a_create_preset_menu_privacy` (d, p). It does not hold `jf3_nit_far_heights_are_not_dated`.
- **Left the list** (old probe b only), seven tests: `fj3_address_renumbered_guard_texts`,
  `fj3_create_addendum_shape0_lines`, `m13a_create_flag_accept_anchor`,
  `m13b_upgrade_flag_accept_anchor`, `m9_guard_open_verdict_every_row`,
  `m9_guard_ownwallet_open_refused` and `pr32_guard_marked_open_full_range`. Each pins a height the tip has
  reached (anchor 990,000 below tip 1,000,000; openings at the tip), read from old b's failure output; §11.2
  keeps today's text for such a height, so the build does not change these tests. b2 implements that rule.

## Gate output (fold commit's tree; the same as in its message)
- `trace-quote-check.py`: exit 0; 200 pieces, 0 new, 200 allowlisted, 0 stale. One entry added:
  `m13a_create_preset_menu_privacy` (L1861), whose quote "create prints this beside the preset menu" F12
  strands. `test_trace_quote_check.py`: exit 0 (22 tests).
- `trace-runs-check.py`: exit 0; 629 misses, 0 new, 0 stale, 41 rows "not printed", 0 not listed.
  `test_trace_runs_check.py`: exit 0.
- `api-stub-check.sh`: exit 0 (check, clippy and doc with -D warnings, 1.85.0).
- `counts.py` and `rootletters.py`: exit 0. `sites.py`: exit 1, with 236 lines uncovered (235 at
  `b08d6c64`; it exits 1 on master too).
- `cargo nextest run --locked`: 4,336 run, 4,336 pass, 34 skipped, 0 failures. The six spec-reading files'
  297 tests all pass, so *Red by design* stays "none".
- Transcription check (one command): exit 0. Every item's new text occurs exactly once at each site (48
  item/file rows; prose whitespace-normalised, code and lists exact). `git diff --name-only
  b08d6c64..25145c4b` lists 11 files, none outside the items.

## Rulings and the spec
No owner ruling changes (the architect: 0 prior rulings changed). Per item:
- **Frozen spec text, each covered by F16's E61 paragraph:**
  - F1 (E61 item 7, §4 P's suggestion rule) and F2 (item 1: frozen heir texts read for a gift role).
  - F3, F5 and F6 (item 4: AT53, §6's first line and the seat-check step at a bare creator; F5 and F6 insert into frozen text).
  - F4 (item 3: frozen bag label, recovery command and heir plate check, no-plate form).
  - F12 (item 7: the frozen *Privacy* paragraph).
- **No frozen spec text affected** (this PR's own text): F7, F8, F9, F10 and F11 (F10 and F11 still named
  in E61 item 9), F13-F15, F16 (E61 itself), F17-F23, T1-T12 and S2 M2-M6.

## Readings (routine; no product effect)
- `w14s2_gift_presets` is classed "not printed" in `trace-runs-rows.txt`, although the architect's F17 named
  only T4, T7 and T12. The runs check flagged the row once T3 rewrote its rule; its commands are fixture runs,
  and G16 is a warning that prints no command, so it is "not printed" by the check's own definition.
- F21's "append" goes before each item's ": `owed-to-build`", inside its description.
- T1's QT and HC are appended inline to the QMS/QMS3/QOHA bullet, as written (no new bullet).
- S2 M4's `<L′>` is transcribed verbatim. It is the row's "fresh letter", as the finding names it.
- Spec, errata and API prose is re-wrapped at 72 over the touched lines only, as fold-md did.

## STOPs
None. Every anchor occurred exactly once, and no change contradicted spec text that neither report names.

## Not covered
- No reviewer re-read the folded texts. The checks prove placement and verbatim transcription, not meaning.
- b2's patches are a probe of the 20 sites, not their build. A site's real band text, and its "after the year 9999" forms, are the build's.
- The control's 3 capture-only failures mean step 3's "must pass every test" holds for 4,367 of 4,370. The 3 are subtracted.
- Removed after the runs: the eight probe clones and target dirs, and the detached worktree used to count `sites.py` at `b08d6c64`.
