# R0 review, fold I implementation plan, round 2, lens A (spec fidelity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `b5eb410c` (the fold is `git diff 6dae46e8 b5eb410c`).
- **Spec:** `design/SPEC_refugium_mr1.md` (normative).
- **Inputs:** the r1 reports `R0-mr-fold-I-r1-spec.md` (RA) and `R0-mr-fold-I-r1-build.md` (RB).
- **Line numbers:** plan lines are at `b5eb410c`; spec and code lines are at HEAD.
- **Questions:** (1) Does the fold resolve each r1 Critical and Important? (2) Did the fold add a new misreading, gap or contradiction?
- **Reviewer:** independent, read-only. Nothing was built.

**Machine checks run for this review:**
- **A6 counts reproduce.** Rows per phase: FI-1 24, FI-2 23, FI-3 40, FI-4 20, FI-5 6, FI-6 41, FI-7 27, FI-8 17, FI-9 4, FI-10 18, total 220. There are 38 [ptr] rows and 7 guard rows, plus 19 re-quoted or unchanged rows. No row name is duplicated.
- **[ptr] rows per phase:** FI-3 3, FI-6 12, FI-7 11, FI-8 7, FI-10 5.
- **Rows removed by the fold:** the set-id, digest and display-id vector rows, `fi_card_one_shape_*` and `fi_shapes_room_create_16_upgrade_0`. Each is subsumed by `fi_card_identity_matches_independent_script` or by the new FI-1 and FI-4 room rows.
- **Spec texts that end with the pointer.** Each text in the list at L14135–14144 was mapped to at least one [ptr] row. All 19 items are covered:
  - T6, T11m, the disjoint and `--seeds`-in-mask refusals, T20c, T20r: FI-6.
  - T20's `verify` line: FI-8 L677–679 and L689.
  - The heir-plate re-run branch: L684.
  - T8: L685 and L648.
  - The destroy line: L462, L648 and L683.
  - The wipe clause and the no-card print: L481 and L479.
  - The root-plate note: L636, L639 and L771.
  - The gloss, offline-guessing, layout, root rehearsal, later-card and J11 lines, and the re-mint source and mismatch lines: FI-7.
  - The seed rehearsal line and T22's seed form: FI-10.
- **Guard rows.** All 7 were checked against the code (see the answer below).
- **Room checks:**
  - The `m15_offline.rs` `GOLDEN` has exactly 2 rows at epoch 1 (`1:0`). Its `0:1` rows are at c = 2 and do not move.
  - No snapshot holds a member at epoch ≥ 1.
  - The m14 Core cards that hard-code chains 64 and 160 are `Fx` literals (`m14_regtest.rs:47–54`, room 0), so they do not move.
  - Every `RtCard::minted` (`create`) card in m14 derives its addresses through `mr`, so it stays self-consistent.

## r1 finding → resolved?

| r1 finding | Resolved? | Why |
|---|---|---|
| RA-I1 (D3 breaks item (13); history, sibling, verify) | **partly** | `verify` is fixed: shape 0's fields stay on `Header` (D3), and D3a is an owner ruling. For `history.rs` and `sibling.rs`, D3 still says "card-wide seat checks cover all m card seats". The plan's own R1 cites the code that contradicts this, and the decision is still a mid-build "stop and ask", not decided before RED (RA2-I1). |
| RA-I2 (room default after FI-1 pins) | yes | D8 moves room 16 to FI-1. `fi_card_create_k1_writes_shape_table_with_room_16` and `fi_card_upgrade_room_0_writes_no_shape_table` replace the no-table row. All re-pins happen in FI-1. |
| RA-I3 (D2 vs mid-sentence pointers) | yes | D2 puts `POINTER_PENDING("NAME")` in the pointer's position, so the text on both sides is built and tested from day one. The 7b row (L639) and the wipe-clause row (L481) are whole-text [ptr] rows. |
| RA-I4 (shared destroy/T8 texts untested in full) | yes | D7 gives each shared text one constant. The checklist destroy row (L683) is [ptr]. The new FI-7 row L648 covers T8, the destroy line, history-off and the wipe line in the creator's notes. |
| RA-I5 (display id per address, member, block) | yes | D9 records the every-card reading, with spec citations L10125 and L20928–20931. Row L513 tests K = 1 and K = 2, and the K = 1 signer-screen form is in L682. The ripple is only partly listed (RA2-M1, RA2-M2). |
| RA-I6 (RF9-I4 unmapped) | yes | Row L689 is added and listed in §5's F10 group. Its assertions match B6 and spec L20891–20893. |
| RB-C1 (FI-1 re-pins the address golden; room moves addresses unguarded) | yes | Eight address files are frozen. Exactly two `GOLDEN` rows move, re-pinned from the script's index and an independent rust-miniscript derivation. Core rows run at FI-1, where the move now happens. |
| RB-I1 (`verify.rs` must change) | yes | D3 keeps shape 0's fields on `Header`, and the D3a ruling covers `verify`. |
| RB-I2 (refactor unstaged) | yes | FI-1a is a mechanical commit over the 94 literals, and the full suite stays at FI-0's count. |
| RB-I3 (RED cannot compile) | yes | D11 adds stubs in every RED commit. The 6 `Unengraved` literals are updated in FI-8's RED. |
| RB-I4 (D4 not tied to the drift gate) | yes | D4 is rewritten with a JSON file, a comparison row, a `--check` gate (§7 step 8) and a by-name drift-gate exemption. |
| RB-I5 (FI-4 rows depend on later phases) | yes | The phases are reordered so shapes (FI-4) come before `create --root` (FI-6). The label constant and the heir-plate print are built in FI-6. |
| RB-I6 (scan fails on m10a tails) | yes | D10 rules on it, and the scan's coverage is now explicit. See RA2-M5 for the list it chose. |
| RB-I7 (`fh_1` breaks) | yes | `fh_1` is re-quoted in FI-10 (L773). |
| RB-I8 (→FI-10 rows ungated) | yes | `ptr` flips at FI-10 RED, so every [ptr] row must fail and then pass. Two gate rows check `POINTER_ROWS` and the absence of the placeholder. |
| RB-I9 (re-quote timing) | yes | The re-quote and the entry drop land in one commit, and §7 step 6 requires 0 new and 0 stale at every phase. |
| RB-I10 (per-phase gates) | yes | TRACE rows are written per phase, a whole-diff review runs per phase, and the count is checked against TRACE. |

**On the "7 rows pass at RED by design" claim.** Each guard row is a legitimate regression row that can fail after GREEN:
- `fi_card_version_stays_0…` runs through the new decoder.
- `fi_card_epoch0_addresses_unchanged` catches a wrong base₀ or a wrong S_total read.
- `fi_verify_one_shape_card_output_byte_unchanged` catches the D3a loop changing K = 1 output, with the caveat in RA2-M2.
- `fi_stubs_shape_0_equals_the_md1` holds today through `card.descriptor()`, and the per-shape rework can break it.
- `fi_kits_heir_keeps_the_restore_note` catches the GREEN removal of the root-plate rule leaking to heirs.
- `fi_checklist_non_root_lines_unchanged` and `fi_checklist_non_root_has_no_t23` catch root text leaking into non-root runs.

None of the 7 is a row that cannot fail.

## Counts of NEW findings

**Critical 0 / Important 1 / Minor 5 / Nit 0**

---

## Important

### RA2-I1: R1 is still deferred to a mid-build stop for `history.rs` and `sibling.rs`, and D3 asserts what the cited code contradicts

- **Plan:**
  - D3, L137–139: "`hot.rs`, `history.rs`, `create/sibling.rs` … compile unchanged and stay byte-identical. Card-wide seat checks cover all m card seats (R1)".
  - §9 R1, L955–964: "If one cannot pass without editing those files, the implementer stops and asks".
  - Rows L522–523 (FI-4).
- **Spec:**
  - Item (13) (~L9218) keeps these files unchanged.
  - §3 *Shapes*, L10026–10031: one seat list of m seats, while shape 0 uses only `@0 … @(n₀−1)`.
  - §6 L18348–18352.
- **Problem:** The unchanged code reads seat paths from shape 0's descriptor only:
  - `create/sibling.rs:534` has `let n = paths.len();`, and those paths come from `c.descriptor()`, which D3 makes shape 0's (L518–525).
  - `history.rs:279–296` takes `paths` from `resolved_paths(card.descriptor())` (`card.rs:616`, which yields n₀ entries) but `n = card.seat_letters.len()` (m).
  - Every later read uses `.get(j)` (`history.rs` L382, L398, L427, L474), so a seat that only shape k ≥ 1 uses is skipped silently, not refused.
  - As built, `fi_shapes_sibling_card_with_a_seat_only_shape_1_uses` and `fi_shapes_bundle_card_k2` must fail, which triggers R1's stop at FI-4. Otherwise an implementer passes them by weakening them.
  - RA-I1's fix asked for this decision **before FI-1 RED**. The fold got an owner ruling for `verify.rs` (D3a), but not for the other two files. D3 still states as fact what the evidence quoted in R1 contradicts.
- **Fix:** Put the `history.rs` / `sibling.rs` question to the owner now, alongside D3a, and record the answer in D3 with an erratum follow-up like `mr-verify-per-shape-erratum`. Two options:
  - (a) "per shape / card-wide paths, deviating from item (13)"; or
  - (b) "K ≥ 2 cards refused as `--sibling` / `--bundle-card` until fold J", with rows for the refusal.

  Until then, D3's sentence should say "R1 open", not assert the result.

---

## Minor

### RA2-M1: D9's ripple is incomplete: the FI-8 signer-screen change and parsers of the address line

- **Plan:** D9, L217–222; FI-4 ripple, L501–503; FI-8 row L682 (the K = 1 form "shape 0 (id …)"); §7 step 9, L929–933 (Core rows at FI-1 and FI-11 only).
- **Spec:** L10125–10126 and L20926–20931.
- **Problem:**
  - Under D9's every-card reading, today's checklist line `SIGNER_CHECK` (`create.rs:3463`, "before the first deposit, register the policy on a signer and check the first `mr address` on its screen") becomes the per-shape form on every `create`. That re-pins 12 snapshots and 2 test sources (`grep -l "register the policy on a signer"`). FI-8 lists no ripple.
  - D9 does not fix where the display id goes on the `address (…): <addr>` line. Three test parsers take the line's last token: `m14_common/mod.rs:544–555` `address_of`, `m11_address.rs` and `m12_export_history.rs`. If the id is appended at the end of the line, those parsers break.
  - The m14 parser feeds the owner-run Core rows, which do not run at FI-4 or FI-8.
- **Fix:**
  - State the address line's form under D9, for example the id before the address, or on its own line.
  - List FI-8's 12 + 2 re-pins.
  - Either run the Core rows at FI-4 close, or state that the `address` line's last token stays the address.

### RA2-M2: `verify`'s "(0, 0) policy id" line falls between D9 and D3a

- **Plan:** D3a, L140–150 (the four items made per shape; "On a K = 1 card the output is byte-unchanged"); D9; guard row L526.
- **Spec:** L10125 ("beside every … member"); §6 L18349.
- **Problem:**
  - `verify` prints "(0, 0) policy id: …" (snapshot `cli_tests__m11_golden__verify_oh_seeds.snap`). That line names a member.
  - Under D9's every-card reading, a reader may add "shape 0 (id …)" to it, which breaks the byte-unchanged guard.
  - On K ≥ 2, D3a does not say whether the line is printed per shape.
- **Fix:** State in D3a whether the policy-id line is per shape and whether D9 applies to it. Keep the guard consistent with that answer.

### RA2-M3: D6's cleaning rule does not cover sub-section references, step references or sub-section headings

- **Plan:** D6, L184–197 (each `§N` becomes the section's name in quotes; sub-sections 5.1–5.4 keep their own heading lines).
- **Spec:** the O2 ruling ("§N → the section's name in quotes … headings bare names"); L14113–14116.
- **Problem:** In `PROCEDURES_refugium_root_mode.md` L103–1007, the cross-references include forms the rule does not map:
  - one `§5.2` (L405);
  - step references: `§3 step 8` (×2), `§3 steps 8 and 9`, `§3 from step 2` and `§9 step 2`.

  The sub-section headings ("5.1 T20, a `verify` line, fails", "5.2 T8, the root check, fails") carry numbers and T-numbers that quote no printed message.

  The implementer would be inventing normative spec text, which `mr --help` and the manual then copy word for word.
- **Fix:** Extend D6 with the form for each:
  - sub-section references, for example `"When a day-0 check fails", T8`;
  - step references, for example `"The first sitting", step 8`;
  - sub-section headings (bare name; T-number kept or not).

### RA2-M4: FI-10's expected RED count double-counts its own [ptr] rows

- **Plan:** L739–740 ("the rows below, plus `fh_1`, plus every [ptr] row (A6)"); §12, L1011–1014.
- **Problem:** Five of FI-10's 18 rows are themselves [ptr] rows (L759, L765, L767, L768, L771). Read literally, the expected count is 18 + 1 + 38 = 57. The correct count is 18 + 1 + 33 = 52, less any FI-10 guard rows (there are none).
- **Fix:** Write the count as "FI-10's rows + `fh_1` + the 33 [ptr] rows of FI-3…FI-8 = 52".

### RA2-M5: D10 widens `PUBLISHED_TEST_TAILS` beyond the spec's definition without recording a deviation

- **Plan:** D10, L223–225; FI-2 L369–370.
- **Spec:** L13590–13596. `PUBLISHED_TEST_TAILS` "lists … every root a user could copy: every root vector printed in the spec, quoted in TRACE, or shown as an example in the toolkit manual". L13599–13602: the scan accepts a tail in either list. L13603–13608: `TEST_FIXTURE_TAILS` holds tails "used only in test sources and snapshots and shown in no spec or manual text".
- **Problem:**
  - The m10a tails are not roots and appear in none of those three sources. They are used only in test sources, which is `TEST_FIXTURE_TAILS`' description, apart from "fresh draws".
  - Shipping them in the binary's list is harmless: it is a stricter refusal of roots only.
  - But it is a departure from a normative list's stated content, made by a controller ruling. The plan's header (L7–9) excepts only owner rulings.
- **Fix:** Do one of these:
  - record D10 as a deviation, with an erratum follow-up, so the spec's definition gains "and pre-fold letter-A test seeds in this repo's corpus";
  - or list the tails in `TEST_FIXTURE_TAILS` with the comment RB-I6 option (a) gave.
