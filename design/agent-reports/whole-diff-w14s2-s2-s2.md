**⚠ 0 Critical, 2 Important (test gaps: RED/guard text that cannot fail for the fault the plan names). Fix texts below were run as printed.**

# Whole-diff review W14S2 S2, slice s2 (Sonnet, medium): tests-can-fail

Targets: mr `0a49d82f` (branch `build/w14s2-s2`), toolkit `bccabe8b` not touched by this slice. Scratch clone `/scratch/cache/whole-diff-w14s2-s2/s2/repo2` at 0a49d82f, own target dir; target repo unmodified. Harness `/scratch/cache/whole-diff-w14s2-s2/s2/plant.py` (one text plant, `cargo nextest run --locked -E 'test(w14s2s2)'`, revert); plant lists `p1.json`..`p4.json`, outputs in `plants/`, `plantsfull/`. Baseline: 43/43 `w14s2s2` pass.
Previous-round attribution: 0 of these findings come from the last fix commit (0a49d82f); all live in the original RED/GREEN commits. Author model/effort of the build is not recorded in `build-w14s2-s2.md` (no mention), so I cannot state it.

## Result of the plants (about 90 plants (p1 50, p2 19, p3 14 full-suite reruns, p4 5, plus manual); every row below named by a plant that fails it)

All 23 RED rows were seen to fail for the named fault (list a plant to its catching rows):
- order_late_deposit_warns: h one low (no +1), wording plants t1-t3 (opens before / give path / or later); order_upgrade_warns: create-only gating (f1, caught by that row alone); order_inverted_at_tip_warns: no `.max(tip)` (a2); order_tie_names_smallest_i: tie `>=` (a3); order_time_lock_note: note off (a4), note prefix `warning:` (t21), note wording (t4); heir_after_short_warns / heir_after_time_warns: `BLOCK_CAP` for time (a7), blocks for seconds (a8), wording t5-t8, t22 (cap digits "65535"/"39321000" caught).
- boundary_create_line / upgrade_line / tie_smallest_i: line off (b7), upgrade-only off (f2), tie `<=` (a9, caught also by typed row), words t9-t13, t15, t16 (each fails 7 rows); reached_inverted/short/capped: always-band (b4), `≈`/"reached by this run's tip" text (t11, t12); create_line_skips_passed_epochs: no skip (b1, e14); current_no_seats_warns / creator_after: warning off (c1), numbers not `@i` (c6), on stdout (f3), heirs-only j (c8), words t17, t19, t20; current_skips_passed_epochs: no skip (c4); typed row: boundary only when reached (c5), cleared when reached (c2), `>=` reached (e15); plan_order_within_refuge: note after item 3 (manual reorder plant) and note-off; plan_boundary_typed_legs: c5, a9; plan_ending_b_no_boundary: always-full ending (d1), missing backticks (t14); plan_current_no_remedy_form: trailing remedy (c7), words t17-t19; plan_current_warning_place: boundary after older() (f4).
- GREEN guards also fail when planted: tie_not_before (e4), capped_silent (e3), no_after_no_note (a5, e11), heir_after creator/two_people (b8, b9, b11), upgrade_silent (b10).
- Every printed-word plant I made on the §16 lines failed at least one row (t1-t22 except t18, which I re-ran with an exact string in p2: caught).

## Findings

### I-1 (Important): heir_after bounds, order/boundary equal-after ties are pinned by no test

`crates/mr-codec/src/unlock.rs:94-105` (heir_after), `:~72` and `:~131` (the `ai >= aj` ties). The plan (`PLAN_w14s2_s2.md:142`) says `w14s2s2_heir_after_short_warns` catches "an off-by-one at the 65,535 bound", and `heir_after_time_warns` "bound 65,535"/blocks. Plants that survive all 4,513 tests of the workspace (not just `w14s2s2`; run in `plantsfull/`):
- a6: `n < BLOCK_CAP` -> `n <= BLOCK_CAP` (warns "under 65,535" at exactly 65,535; false text and a spurious warning)
- e1: `n < TIME_CAP` -> `n <= TIME_CAP`
- e2: `n > 0` -> `n >= 0` (warns for an after() that opens at the tip itself)
- e5/e6: `ai >= aj` -> `ai > aj` in `order_warnings` and in `boundary` (two paths with equal after(): wrongly counted as an earlier path, so a warning and a boundary line appear for a tie that spec items 2 and 4 exclude "A_i absent or below A_j")
The only fixtures are n = 52,560 and 30,000,000 (and the o >= cap leg), so the equality edges are never hit. Likelihood: one unusual condition (after() exactly on the bound / equal dates), the output is a wrong printed warning, so not Minor.
Fix: add to `unlock.rs` (pure functions, no fixture needed). Run as printed: unplanted 2 passed; each of the five plants above FAILS (`left: Some((65535, true)) right: None`; `Some((39321000, false))`; `Some((0, true))`; the two tie plants fail `w14s2s2_bound_equal_after_dates`, the second with `left: Some(Pair { value: 490, i: 0, j: 1 })`).
Command: `cargo nextest run --locked -E 'test(/w14s2s2_bound_/)'`. Diff (applies to 0a49d82f, rustfmt-clean): `/scratch/cache/whole-diff-w14s2-s2/s2/fix-unlock-tests.diff`:

```
diff --git i/crates/mr-codec/src/unlock.rs w/crates/mr-codec/src/unlock.rs
index 6a7a80fd..0d4d87fd 100644
--- i/crates/mr-codec/src/unlock.rs
+++ w/crates/mr-codec/src/unlock.rs
@@ -139,3 +139,47 @@ pub fn boundary(f: &[Facts], j_ok: impl Fn(usize) -> bool) -> Option<Pair> {
     }
     best
 }
+
+#[cfg(test)]
+mod w14s2s2_bound_tests {
+    use super::*;
+
+    fn fa(a: i64, o: i64) -> Facts {
+        Facts {
+            a: Some(a),
+            o,
+            ..Facts::default()
+        }
+    }
+
+    #[test]
+    fn w14s2s2_bound_heir_after_edges() {
+        // item 3: n must be under 65,535 blocks / 39,321,000 seconds and above 0.
+        let h = |n: i64| heir_after(&fa(1_000 + n, 0), 1_000, 0);
+        assert_eq!(h(65_534), Some((65_534, true)));
+        assert_eq!(h(65_535), None);
+        assert_eq!(h(1), Some((1, true)));
+        assert_eq!(h(0), None);
+        let t = |n: i64| {
+            heir_after(
+                &Facts {
+                    t: Some(5_000 + n),
+                    ..Facts::default()
+                },
+                0,
+                5_000,
+            )
+        };
+        assert_eq!(t(39_320_999), Some((39_320_999, false)));
+        assert_eq!(t(39_321_000), None);
+        assert_eq!(t(0), None);
+    }
+
+    #[test]
+    fn w14s2s2_bound_equal_after_dates() {
+        // items 2 and 4: a path whose after() equals j's is not an i (A_i < A_j).
+        let f = [fa(500, 10), fa(500, 0)];
+        assert!(order_warnings(&f, 0).is_empty());
+        assert_eq!(boundary(&f, |_| true), None);
+    }
+}
```
Add `w14s2s2_bound_heir_after_edges` and `w14s2s2_bound_equal_after_dates` to the plan's rows and TRACE (rows-in-tests / trace allowlist, which this slice did not run).

### I-2 (Important): `mr current` answering epoch >= 1 is never tested; item 5 wires epoch 0

`crates/mr-codec/src/current.rs:498` (`boundary_part(ev, a.epoch, ...)`). Plant e18 replacing `a.epoch` with `0` survives the full suite (4,513 passed). The spec's own advice tells the holder to "follow `mr current`" from block B' on, i.e. exactly when current answers a later epoch; the only `current` rows run at TIP (epoch 0). Real output at `current CARD_VX --height 369584 --lead 30d` answers "slot 0: epoch 1" and warns "epoch 1 passed its boundary at block 317,025 ... pass `--epoch 2`"; with the plant it prints "epoch 0 passed its boundary at block 264,465", a stale boundary and a wrong epoch beside an answer for epoch 1.
Fix: add this GREEN-then-guard row to `w14s2s2_order.rs` (diff `/scratch/cache/whole-diff-w14s2-s2/s2/fix-e18.diff`), run as printed: unplanted PASS; with the plant FAIL (`stderr lacks "warning: ... epoch 1 passed its boundary at block 317,025 ..." in: warning: ... epoch 0 passed its boundary at block 264,465 ...`):

```
#[test]
fn w14s2s2_current_later_epoch_boundary() {
    let r = run(r##"current CARD_VX --network signet --height 369584 --time 1821908000 --lead 30d"##);
    r.exit(0);
    r.stdout_has(r##"slot 0: epoch 1"##);
    r.stderr_has(r##"warning: if path @3 is an heir's: at slot 0, epoch 1 passed its boundary at block 317,025: a coin deposited now opens path @2 no earlier than path @3's after() date; to keep path @2 first, pass `--epoch 2` to `mr address`"##);
}
```
Command: `cargo nextest run --locked -E 'test(w14s2s2_current_later_epoch_boundary)'`. (It needs a trace-rows entry, "printed", since it prints an `--epoch` command.)

## Minors (one line each)

- M-1 `kits/refuges.rs` later_epoch no-boundary branch (`epoch: e`, b2) and `later_epoch` using the all-paths j filter (b6, `|_| true` for `|j| heir[j]`) survive the full suite; the spec itself says forms (b)/(c) are unrowed (`SPEC:37263`), only the renderer is unit tested; the e2e wiring of form (b) is not.
- M-2 equality legs: reached-at-tip `b.value <= tip.height` (b3 `<`, e12 `+1`) and `current`'s `n.value > q.tip.height` (e16) survive the full suite; no fixture has B == tip; effect is a band instead of "reached" at one height.
- M-3 `later_epoch`'s `n.value > b` clause (e13) is never decisive (epoch boundaries only rise in every fixture).
- M-4 e17 (`verb != Create` vs `verb == Upgrade`) is equivalent, only two verbs reach `order_lines`.
- M-5 e9 (`max`->`min` of several height after() locks on one path) is caught only by `m11_golden_no_secret_in_snapshots`, not by any `w14s2s2` row; the item 2-4 rows have no path with two height after() locks.

## Not-covered items the brief asked for

- d14c61f0's re-expected `.rs`/data changes vs e7bd96e7 (`git diff e7bd96e7..0a49d82f`): only `fj1_guard.rs` (adds `s2_line`, filter `!j1_line(l) && !s2_line(l)`), `fj3_kits.rs` (adds `g_unstage_s2`, applied before `g_unstage1`), a doc comment in `m13a_fold_r5.rs`, one stderr line in `m13a_fold_r5__3of5_create.txt` (`warning: refuge 0: spending path 3 opens before spending path 2 ...`) and two `epoch move:` notes in `m10a_kit_vec_or_i_older5000.json`. No non-§16 line added, removed or changed in any of them. `s2_line` matches by prefix/two infixes, so the guards do not pin the §16 line's tail (the exact snapshot/vector tests do; plants P4/P6 below).
- Guard strip plants (run with `cargo nextest run --locked -E 'test(/fj3_kit_outputs_gain_only|fj1_first_card_outputs_gain|m13a_fold_r5|m10a_kit_vec_or_i_older5000/)'`; unplanted 3 + 23 pass):
  - P1 snapshot kit-note line 145 `any time` -> `any times`: `fj3_kit_outputs_gain_only_j3_lines` FAILS ("differs from the base by more than the J3 lines"), and `m13a_fold_r5_golden_create_unchanged` FAILS.
  - P2 snapshot stdout line 48 changed: fj3 guard FAILS.
  - P3 vector `31 days` -> `32 days`: fj3 guard AND `m10a_kit_vec_or_i_older5000` FAIL.
  - P4 vector §16 line tail altered (`--epoch 9`): fj3 guard passes (prefix strip, as designed), `m10a_kit_vec_or_i_older5000` FAILS.
  - P5 vector §16 line deleted: fj3 guard passes, `m10a_kit_vec_or_i_older5000` FAILS.
  - P6 snapshot §16 stderr line tail altered: `m13a_fold_r5_golden_create_unchanged` FAILS (fj3/fj1 guards ignore stderr, as designed).
  So the strip does not mask a non-§16 change; the §16 lines are pinned by the exact tests.
- BEYOND_HORIZON-first leg of S22: not exercised (no fixture; gate says so).

0 C / 2 I / 5 M / 0 N
