# FIX: the capacity refusal names `--no-fingerprints` only where the flag run would pass (mr-11, the `upgrade` capacity lever)

Decision source: the architect's report `agent-reports/xr-create-shapes-capacity-lever.md`
(coordinator `agent-reports/architect-xr-create-shapes-capacity-lever.md`; Q1 table, the fix
and the notes). Its ruling: the Important is older code, so it is its own fix after mr#178, not
a fold into it. Brief: `briefs/xr-fix-mr-11-author.md`. The code delta, the new rows and the
spec and TRACE texts below are the architect's three diffs byte for byte
(`/scratch/cache/xr-s14/capacity/{code,rows.rs,texts}.diff`, run by the architect on a tree
that applies to the base); the author added only what sections 4 (rows not built), 6, 7, 9
and 12 say, each run and pasted.

Base: mr `d83ec24cd256a23e2faf711d36a1a348ea6425d2` (origin/master, mr#178 landed); every line
number below is at that commit. Gate: `scripts/xr-capacity-lever-fix-gate.sh` (section 10).
Track: small-fix (a lever condition, a spec sentence and a TRACE row; no flag, type, command
or printed text).

## 0. Items

1. **Important (older code, open on master).** `upgrade`'s capacity refusal ends "... or leave
   out the Fingerprints TLV (4 bytes a seat) with `--no-fingerprints`" for an md1 without the
   Fingerprints TLV whose 16 seats share one origin path; the same run with the flag is refused
   by §4's seating rule ("... drop `--no-fingerprints` ..."). The printed remedy fails as
   printed. The hot `upgrade` variant takes the same branch (one call site, `create.rs`
   `run_numbered`); the fix covers it because `rule` passes the hot key in `inputs`.

## 1. What the holder sees

`mr upgrade <md1 without the TLV> ...` over capacity, 16 seats at one shared origin path, 31
slot-table rows (the architect's probe3, big(16): 2,912 bytes, 32 over; rows 28 and 31 and big
16, 17 and 18 all open):

| run | before | after |
|---|---|---|
| without the flag | "... 32 bytes over the chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic` preset), or leave out the Fingerprints TLV (4 bytes a seat) with `--no-fingerprints`" | "... shrink the slot table (fewer rows or the `classic` preset)" and nothing after it |
| with the flag and every `--accept-typed-letter` | "mr: the heir's seating rule seats record 10 at @0, not record 1: ... drop `--no-fingerprints` so each plate is seated by its fingerprint, or `create` a card on a new account" | unchanged |

Where the flag run would pass, the refusal is unchanged (control: `m13b_upgrade_capacity_refusal_lever`,
`m13a_create_capacity_refusal_print`). No printed text changes: the `#[error]` texts are
untouched; only the condition under which the existing clause is printed changes.

## 2. Spec delta (`design/SPEC_refugium_mr1.md`, §7 `upgrade`, L28492 at the base)

The delta is the second code block of section 3 (the architect's `texts.diff`). Old and new
text of the one sentence, as that diff has them:

old:

```text
unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter) (owner ruling
```

new:

```text
unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter; nor in `upgrade` where the same inputs with the flag would meet §4's seating rule on a card without fingerprints, architect xr-create-shapes-capacity-lever) (owner ruling
```

§9 Q11's record (L33932) is left alone: it is a ruling's record, and this was a tie, so the
smaller spec wins (the architect's note).

## 3. Code delta

Two blocks. The first is the architect's `code.diff`: `seating.rs` gets
`pub fn letters_refuse_no_fingerprints(seats, inputs)` (runs `create_letters` with
`fingerprints: false` and matches `LetterNotComparedNoFingerprints` and
`UpgradeSharedLetterNoFingerprints`; the "no master fingerprint known" refusal's inline copy
now calls it); `create.rs` makes `lever` a lazy closure, `(up ? fps_added : fps_on) &&
no_fp_lever && !letters_refuse_no_fingerprints(&seats, &li) && !rule()`, asked only inside
`map_err` on `CardOverCapacity`; the hand-written `unshown` and `real` go; `by_fp` and
`shared_letter` stay because a later line prints them. The second is the architect's
`texts.diff`: the spec sentence of section 2 and the TRACE row of section 8.

<!-- gate:diff code -->
```diff
diff --git i/crates/mr-codec/src/app/create.rs w/crates/mr-codec/src/app/create.rs
index c86a0689..f68b384c 100644
--- i/crates/mr-codec/src/app/create.rs
+++ w/crates/mr-codec/src/app/create.rs
@@ -3562,9 +3562,11 @@ fn run_numbered(
     card::check_header_flags(&h)?;
 
     // Spec §7 `create`: the capacity refusal comes before any plate or kit
-    // is planned. Its lever: `--no-fingerprints` in `create`; in `upgrade`
-    // only when it adds the Fingerprints TLV and no two of the wallet's
-    // seeds share a letter (§5c, r47 I-1, r48 m1).
+    // is planned. Its lever: `--no-fingerprints` where the card is to carry
+    // the Fingerprints TLV (in `upgrade`, where it adds it), the run takes
+    // the flag (`no_fp_lever`), and the same inputs with the flag would get
+    // past the letters (`create_letters` without fingerprints) and, in
+    // `upgrade`, §4's rule (§5c, r47 I-1, r48 m1).
     let by_fp: Vec<u8> = (0..seats.len())
         .filter(|&i| {
             (0..seats.len()).any(|j| {
@@ -3576,36 +3578,31 @@ fn run_numbered(
         .map(|i| i as u8)
         .collect();
     let shared_letter = !by_fp.is_empty();
-    // Two seats of one letter that no given seed and no two real master
-    // fingerprints show are one seed: without the TLV `create_letters`
-    // refuses them (§5c), so `--no-fingerprints` is no lever there.
-    let real = |k: usize| letters.fingerprints[k].is_some_and(|f| f != Fingerprint::from([0u8; 4]));
-    let unshown = (0..seats.len()).any(|i| {
-        (i + 1..seats.len())
-            .any(|j| letters.letters[i] == letters.letters[j] && !(real(i) && real(j)))
-    });
-    let lever = match up {
-        Some(_) => fps_added && !shared_letter && !unshown,
-        None => {
-            fps_on
-                && !unshown
-                && !root_mode
-                && chain.as_ref().is_none_or(|ch| {
-                    ch.kind == chainrun::Kind::Room
-                        && !ch.cards[0]
-                            .card
-                            .card_seats()
-                            .fingerprints
-                            .iter()
-                            .any(Option::is_some)
-                })
-        }
+    // Asked only on this refusal.
+    let lever = || {
+        (if up.is_some() { fps_added } else { fps_on })
+            && no_fp_lever
+            && !seating::letters_refuse_no_fingerprints(&seats, &li)
+            && !rule()
     };
     let more_ds = more_payloads()?;
     {
         let mut all = vec![d.clone()];
         all.extend(more_ds.iter().cloned());
-        chunked::check_capacity_shapes(&h, &all, network, lever)?;
+        chunked::check_capacity_shapes(&h, &all, network, false).map_err(|e| match e {
+            mr_codec::Error::CardOverCapacity {
+                content_bytes,
+                header_bytes,
+                payload_bytes,
+                ..
+            } => mr_codec::Error::CardOverCapacity {
+                content_bytes,
+                header_bytes,
+                payload_bytes,
+                fingerprints: lever(),
+            },
+            e => e,
+        })?;
     }
     if up.is_none() {
         // `upgrade` embeds P, never the admitting encoder's bytes (spec §3);
diff --git i/crates/mr-codec/src/seating.rs w/crates/mr-codec/src/seating.rs
index 3faf345a..7884970c 100644
--- i/crates/mr-codec/src/seating.rs
+++ w/crates/mr-codec/src/seating.rs
@@ -5480,6 +5480,23 @@ pub fn unverified_keys(fingerprints: bool, record: bool) -> &'static str {
     }
 }
 
+/// Whether [`create_letters`] on these seats and inputs without the
+/// Fingerprints TLV (`--no-fingerprints`) refuses the flag: by the no-TLV
+/// letter refusal at a pair of one letter, or by `upgrade`'s refusal of two
+/// seeds sharing a letter (spec §5c). The "no master fingerprint known"
+/// refusal and §7's capacity refusal name the flag only where this is false.
+pub fn letters_refuse_no_fingerprints(seats: &[CreateSeat], inputs: &LetterInputs) -> bool {
+    let flag = LetterInputs {
+        fingerprints: false,
+        ..inputs.clone()
+    };
+    matches!(
+        create_letters(seats, &flag),
+        Err(Error::LetterNotComparedNoFingerprints { .. }
+            | Error::UpgradeSharedLetterNoFingerprints { .. })
+    )
+}
+
 /// `create`'s and `upgrade`'s letter check (spec §5c "Checking the letters
 /// at `create`", "`upgrade` of a funded wallet whose seeds share a letter",
 /// "Every seat needs a known fingerprint").
@@ -5873,20 +5890,11 @@ pub fn create_letters(seats: &[CreateSeat], inputs: &LetterInputs) -> Result<Cre
         if let Some(i) = (0..n).find(|&i| fps[i].is_none() && !skip(i)) {
             // `--no-fingerprints` is named only where this check, run on the
             // same inputs without fingerprints, would not refuse the flag
-            // (spec §5c): by the no-TLV letter refusal at any pair of one
-            // letter, seat `i`'s included, or by `upgrade`'s refusal of two
-            // seeds sharing a letter. Not reached again: that run has no
-            // fingerprints.
-            let flag = LetterInputs {
-                fingerprints: false,
-                ..inputs.clone()
-            };
-            return Err(match create_letters(seats, &flag) {
-                Err(
-                    Error::LetterNotComparedNoFingerprints { .. }
-                    | Error::UpgradeSharedLetterNoFingerprints { .. },
-                ) => Error::SeatNoFingerprintKnownLetterShared(i as u8),
-                _ => Error::SeatNoFingerprintKnown(i as u8),
+            // (spec §5c). Not reached again: that run has no fingerprints.
+            return Err(if letters_refuse_no_fingerprints(seats, inputs) {
+                Error::SeatNoFingerprintKnownLetterShared(i as u8)
+            } else {
+                Error::SeatNoFingerprintKnown(i as u8)
             });
         }
     }
```

<!-- gate:diff code -->
```diff
diff --git i/design/SPEC_refugium_mr1.md w/design/SPEC_refugium_mr1.md
index 1f2ce6c2..5c40b9a4 100644
--- i/design/SPEC_refugium_mr1.md
+++ w/design/SPEC_refugium_mr1.md
@@ -28489,7 +28489,7 @@ register the `-tr` members
   preset) is the lever the refusal names, since the template and keys
   are fixed (§7 `upgrade`); when the md1 lacked a Fingerprints TLV that
   `upgrade` is adding, the refusal also names `--no-fingerprints`,
-  unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter) (owner ruling 2026-09-29, r47 I-1, r48 m1: this corrects the Q11
+  unless two of the wallet's seeds share a letter (§5c; nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed, which a card without the TLV refuses, §5c, FIX_xr_nofp_one_letter; nor in `upgrade` where the same inputs with the flag would meet §4's seating rule on a card without fingerprints, architect xr-create-shapes-capacity-lever) (owner ruling 2026-09-29, r47 I-1, r48 m1: this corrects the Q11
   fold's reason "since P is fixed", which that TLV makes false, since it
   changes P; naming the flag amends the ruled "slot table only", §9
   Q11). (The Δ a template preset
diff --git i/design/TRACE_mr_v0_1.md w/design/TRACE_mr_v0_1.md
index 4a42f81a..829f9a94 100644
--- i/design/TRACE_mr_v0_1.md
+++ w/design/TRACE_mr_v0_1.md
@@ -6996,6 +6996,7 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5c | L15602 | "a seat with no master fingerprint on a card with the TLV is refused without the `--no-fingerprints` remedy when another seat has its letter" | (FIX_xr_nofp_one_letter r1 I-2) seat @0 seed B's real record and seat @3 the same seed's key as an mk1 plate made `--privacy-preserving` (`--accept-stub-mismatch`, `--accept-typed-letter @0 @3`), with the TLV: exit 1, a stderr line exactly "mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint" | P | XRNL | fj3_nofp_letter_no_fp_plate_no_flag_lever | |
 | §5c | L17679 | "wherever the same inputs with the flag would meet the refusal of two seats of one letter that no given seed and no two real fingerprints show to be one seed" | (FIX_xr_create_shapes, merge review I-2) a first card, shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seed B's key at @0 with its real fingerprint and at @3 as a `00000000` record, no `--seeds`, seat @2 an mk1 plate without origin fingerprint (`--accept-stub-mismatch`, `--accept-typed-letter @0 @3`): exit 1, a stderr line exactly "mr: seat 2: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint"; the same through `upgrade` of an md1 without the TLV (seats @1, @2 of letter C `00000000` records, seat @0 an mk1 plate without origin fingerprint): exit 1, the same line for seat 0 | P | XRNL | fj3_nofp_letter_no_fp_known_lever_withheld_where_letter_refusal_follows, fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_letter_refusal_follows | |
 | §5c | L17679 | "`upgrade`'s refusal of two seeds that share a letter, or §4's seating rule on a card without fingerprints" | (FIX_xr_create_shapes, fold review I-1 and architect xr-create-shapes-lever-class Q1) `upgrade` of an md1 without the TLV, seat @0 an mk1 plate without origin fingerprint: seats @1, @2 two seeds of letter C whose records carry their real fingerprints: exit 1, a stderr line exactly "mr: seat 0: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint"; `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` at one shared path, seat @1 seed `zzq0`'s record, seat @0 seed `zzp0`'s plate, which the rule seats the other way round (with `--no-fingerprints`: exit 1, "the heir's seating rule seats record 2 at @0, not plate 1"): the same line; the same with seat @0 the hot child of `zzp0` and seat @1 the plate, by `--hot-child` and by `--hot-record` (parent seed A, seat @1 seed `zzq2`): the same line for seat 1; control, parent `zzp1`: the line ends ", or pass `--no-fingerprints`" and that run with the flag exits 0 | P | XRNL | fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_shared_letter_refusal_follows, fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_rule_refusal_follows, fj3_nofp_letter_upgrade_hot_no_fp_known_lever_withheld_where_rule_refusal_follows, pr45_upgrade_record_no_fp_known_lever_withheld_where_rule_refusal_follows, fj3_nofp_letter_upgrade_no_fp_known_lever_kept_where_rule_seats_as_bound | |
+| §7 create | L28492 | "nor in `upgrade` where the same inputs with the flag would meet §4's seating rule on a card without fingerprints" | (architect xr-create-shapes-capacity-lever Q2) `upgrade` of an md1 without the TLV, 16 seats at one shared origin path, 16 locks a leaf, 31 `set-wait` rows: with `--no-fingerprints` and every typed-letter consent exit 1, "the heir's seating rule seats record 10 at @0, not record 1"; without it exit 1, the capacity refusal ending "(fewer rows or the `classic` preset)" and no "`--no-fingerprints`"; and the same over-capacity `upgrade` per-seat, seats @1, @2 two seeds of letter B: the flag run refused "seats @1, @2 have different seeds of letter B", the refusal without the flag names no "`--no-fingerprints`" | P | XRNL | m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows, m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows | |
 | §5c | L15586 | "with the TLV the card carries the `00000000`s" | (FIX_xr_nofp_one_letter r1 M-2, `built` stage only: needs mr#172's `lost-or-stolen` fold) the card of the two-seed cell made without `--no-fingerprints` (the TLV declares `00000000` at @0 and @3) with `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0, stdout holds "shape 1: never spendable again" | A | XRNL | fj3_nofp_letter_remedy_card_lost_shape_one | |
 | §5f | L22954 | "On each card given, a `--held` seat stands for its seed" | (review r3 I-2) S positional with `--card <N's strings>`, `ms1@0 --held @2` (S's @2 is H; H fills no seat of N): exit 0; AT48 for N's shape 0 reads "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; no AT48 line for "shape 0 of card <dS>" holds "F" | O | FJ3 | fj3_held_binds_by_seed | |
 | §5f | L23023 | "the hot seat of `c` when `c`'s hot entry names the positional card's hot child" | HN1 (J1's HN1, the `--seeds` run of `fj1_hot_at80_flags_run`: HN's successor with child 24/1) positional with `--card <HN's strings>`, `hot --held @0,@1`: only HN1's shape 1 is compromised; HN's shapes are not (child 24/0 differs) | A | FJ3 | fj3_compute_hot_child_match | |
```

## 4. New rows

The architect's `rows.rs.diff` (`m13b_upgrade_kits.rs`): the RED row
`m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows`; the guard row
`m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows` (passes on the base:
removing `!shared_letter` from the old line passed every test, so it guards the clause the
fix keeps through the helper); the existing `m13b_upgrade_capacity_refusal_lever` is the
control (the flag run passes the rule).

<!-- gate:diff tests -->
```diff
diff --git i/crates/mr-cli/tests/m13b_upgrade_kits.rs w/crates/mr-cli/tests/m13b_upgrade_kits.rs
index 6a9fed72..3f240030 100644
--- i/crates/mr-cli/tests/m13b_upgrade_kits.rs
+++ w/crates/mr-cli/tests/m13b_upgrade_kits.rs
@@ -565,6 +565,68 @@ fn m13b_upgrade_capacity_refusal_lever() {
     lacks(&o, "--no-fingerprints`");
 }
 
+/// `--no-fingerprints` with a typed-letter consent for each of the 16 seats.
+fn nofp_16() -> Vec<String> {
+    let mut v = vec!["--no-fingerprints".to_owned()];
+    for i in 0..16 {
+        v.extend(["--accept-typed-letter".to_owned(), format!("@{i}")]);
+    }
+    v
+}
+
+/// The capacity refusal of an over-capacity `upgrade` that adds the
+/// Fingerprints TLV, whose 16 seats share one origin path: with the flag
+/// §4's rule seats them by canonical order and refuses, so the refusal names
+/// the slot table only (architect xr-create-shapes-capacity-lever Q2).
+#[test]
+fn m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows() {
+    let f = big_rows();
+    let mut u = Up::new(&big(16)).table(&["--slots", &f]);
+    u.paths = Paths::Shared;
+    u.md1_fps = false;
+    let c = nofp_16();
+    let c: Vec<&str> = c.iter().map(String::as_str).collect();
+    let o = u.clone().with(&c).run();
+    code(&o, 1);
+    has(
+        &o,
+        "the heir's seating rule seats record 10 at @0, not record 1",
+    );
+    let o = u.run();
+    code(&o, 1);
+    has(
+        &o,
+        "over the chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic` preset)",
+    );
+    lacks(&o, "--no-fingerprints`");
+}
+
+/// The same refusal where seats @1 and @2 are two seeds of letter B: with
+/// the flag `upgrade` refuses two seeds sharing a letter, so the refusal
+/// names the slot table only (r47 I-1).
+#[test]
+fn m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows() {
+    let f = big_rows();
+    let mut u = Up::new(&big(18)).table(&["--slots", &f]);
+    u.md1_fps = false;
+    u.owners[2] = SeedSpec::tag(1, "zzx0");
+    let c = nofp_16();
+    let c: Vec<&str> = c.iter().map(String::as_str).collect();
+    let o = u.clone().with(&c).run();
+    code(&o, 1);
+    has(
+        &o,
+        "seats @1, @2 have different seeds of letter B: `upgrade` with `--no-fingerprints` cannot seat two seeds that share a letter",
+    );
+    let o = u.run();
+    code(&o, 1);
+    has(
+        &o,
+        "over the chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic` preset)",
+    );
+    lacks(&o, "--no-fingerprints`");
+}
+
 #[test]
 fn m13b_upgrade_create_parity() {
     // An md1 whose paths are the path convention written out, with
```

### 4.1 Two rows the architect did not build: not built here either (open points P-1, P-2)

**(a) The hot `upgrade` variant: not buildable from the existing helpers.** A 16-seat `upgrade`
with `--hot-child` needs three kinds of letter at once: the other 15 seats' letters, the
parent's and the child's, 17 of the 16 letters. Two probes, run on the base with the rows
diff applied (a temporary row, removed):

- `Up::new(&big(16))` with `Paths::Shared`, `md1_fps = false`, `.hot(0, SeedSpec::tag(1,
  "zzp0"))` (the parent shares letter B with seat @1 to leave letter A free for the child):
  the flag run reached the rule ("mr: the heir's seating rule seats record 9 at @1, not record
  1: ..."), but the run without the flag stopped before the capacity check: "mr: seeds of
  letter B are told apart only by fingerprint, and the hot entry names its parent by letter:
  choose a parent whose letter no other seed has".
- the same with `u.owners[15] = u.owners[14].clone()` (15 letters) and parent `tag(0, "zzp0")`:
  both runs stopped at "mr: record 14 and record 15 carry the same key: the same key is given
  twice; drop one" (one seed at two seats of one shared path is one key). Log:
  `/scratch/cache/mr-fix-capacity-hot-probe-samekey.log`.

Unbuilt, and with `Up::hot` the search `(0..).find(...)` has no free letter for a 16-seat
template, so no hot row exists. Missing: a template of 15 seats (or fewer) that is over
capacity with a rows file of that width (`big` and `big_rows` are fixed at 16 seats and 16
units), a new fixture kind, which the brief forbids. Open point P-1 for the reviewer.

**(b) An over-capacity later card after a card with the Fingerprints TLV (AT30): not
buildable from the existing helpers.** A chain run takes its shapes from the cards it absorbs:
a carry-over successor refuses `--slots` ("a carry-over successor takes its shapes and fields
from the cards it absorbs; drop it and every other shape or field flag given, or give `--room
16 --shapes <file>` in place of every one of them but `--horizon` for a room successor");
the chain fixtures (`fj1_common::n`, `a_args`, `s_args`) are 3-seat cards and a card of 3
seats cannot be over 2,880 bytes with at most 256 slots. A first card from `Cr::new(&big(16))`
with 29 rows is accepted (probe: exit 0, 63 strings), so a 16-seat first card is available;
what is missing is the successor: a 16-seat `--room 16 --shapes <file>` file of the big
template, keys at the new round's paths for 16 seats and its roles, tuned so the successor is
over capacity where the first card was not. That is a new fixture kind, which the brief
forbids. Open point P-2. The planted fault is in section 7: dropping the chain term from
`no_fp_lever` fails the root row only, so AT30 has no capacity row (the architect's Q3 plant).

## 5. RED rows

### R1 `m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows` (item 1)

Run on the base with the tests block applied (the gate's `red` stage); it exits non-zero, one
test fails, and the output holds the lines below. The flag run's assertions pass first, so the
failure is the printed "`--no-fingerprints`" in the run without the flag.

<!-- gate:red R1 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows$/)'
```
<!-- gate:expect R1 -->
```text
unexpected "--no-fingerprints`" in:
mr: this card's content is 2,912 bytes (header and pad 1,197 bytes, payload P 1,715 bytes), 32 bytes over the chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic` preset), or leave out the Fingerprints TLV (4 bytes a seat) with `--no-fingerprints`
m13b_upgrade_kits.rs:601:5:
```

GREEN with the code and texts blocks applied: `1 test run: 1 passed` (the gate's `green`
stage, section 10).

### G1 `m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows` (guard row)

Not RED: it passes on the base (the architect's probe4: the flag run is refused "seats @1, @2
have different seeds of letter B" and `shared_letter` already withholds the lever) and must
pass after the fix. The gate runs it on the base and again after the fix.

<!-- gate:guard G1 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows$/)'
```

## 6. Tests that change

None. One run of the whole suite under the fix (code, texts and rows blocks applied to the
base, `cargo nextest run --locked --workspace -j 8 --no-fail-fast`, captured once to
`/scratch/cache/xr-capacity-lever-gate-logs/suite.log`):

```text
     Summary [ 164.776s] 4709 tests run: 4709 passed, 34 skipped
```

No test fails, so no existing row is re-expected: every pre-existing capacity row
(`m13a_create_capacity_refusal_print`, `m13b_upgrade_capacity_refusal_lever`,
`fi_create_root_capacity_omits_no_fingerprints_lever`, the `fj3_nofp_letter_*` rows) passes
unchanged. `cargo fmt --check` exits 0 and `cargo clippy --locked --all-targets -- -D warnings`
exits 0 on the same tree.

## 7. Planted faults

The architect's eight plants (logs `plant-*.log` in `/scratch/cache/xr-s14/capacity/`, each
run on the fixed tree with the rows; filters: the capacity rows and the `fj3_nofp_letter`
rows, 10 tests, or 34 for S1 and S2). The author reran none (the gate says so); the two
rows of section 4.1 add two plants no row catches.

| plant | the edit on the fixed tree | rows that fail (log) |
|---|---|---|
| Q1 | drop `&& !rule()` from `lever` | `m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows` (plant-Q1-no-rule.log: 10 run, 1 failed) |
| Q2 | drop `&& !seating::letters_refuse_no_fingerprints(&seats, &li)` from `lever` | `fj3_nofp_letter_capacity_lever_withheld`, `fj3_nofp_letter_capacity_lever_withheld_real_and_zero`, `m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows` (plant-Q2-no-letters.log: 3 failed) |
| Q3 | drop `&& no_fp_lever` from `lever` | `fi_create_root_capacity_omits_no_fingerprints_lever` only (plant-Q3-no-nofplever.log: 1 failed; AT30 has no capacity row) |
| Q4 | `fps_added` to `true` in `lever` | `m13b_upgrade_capacity_refusal_lever` (plant-Q4-fps-added-true.log: 1 failed) |
| Q5 | `!rule()` to `rule()` | `fi_create_root_capacity_omits_no_fingerprints_lever`, `fj3_nofp_letter_capacity_lever_kept_distinct_letters`, `fj3_nofp_letter_capacity_lever_withheld`, `m13a_create_capacity_refusal_print`, `m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows`, `m13b_upgrade_capacity_refusal_lever` (plant-Q5-rule-true.log: 6 failed) |
| Q6 | `fps_on` to `true` in `lever` | `m13a_create_capacity_refusal_print` (plant-Q6-fps-on-true.log: 1 failed) |
| S1 | the helper `letters_refuse_no_fingerprints` without the `LetterNotComparedNoFingerprints` arm | `fj3_nofp_letter_capacity_lever_withheld`, `fj3_nofp_letter_capacity_lever_withheld_real_and_zero`, `fj3_nofp_letter_no_fp_known_lever_withheld_where_letter_refusal_follows`, `fj3_nofp_letter_no_fp_plate_no_flag_lever`, `fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_letter_refusal_follows` (plant-S1-no-letter-arm.log: 5 failed) |
| S2 | the helper without the `UpgradeSharedLetterNoFingerprints` arm | `fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_shared_letter_refusal_follows`, `m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows` (plant-S2-no-shared-arm.log: 2 failed) |
| P9 (new) | `rule` ignores the hot key in `inputs` (the hot `upgrade` variant, section 4.1 (a)) | `fj3_nofp_letter_upgrade_hot_no_fp_known_lever_withheld_where_rule_refusal_follows` (the one `rule` closure the "no master fingerprint known" refusal shares; review r1: 520 run, 1 failed); no capacity row (P-1, accepted) |
| P10 (new, uncaught) | the chain term of `no_fp_lever` (`ch.kind == Room && first card has no fingerprints`) replaced by `true` | no capacity row: Q3 is the plant for `!no_fp_lever` as a whole and fails the root row only (P-2); the term's AT30 behaviour is covered by the `fj1_later_card_*` rows, not by a capacity row |

## 8. Spec sentence to row coverage map, TRACE row and the trace checks

| spec sentence (§7 `upgrade`, L28492) | row |
|---|---|
| "when the md1 lacked a Fingerprints TLV that `upgrade` is adding, the refusal also names `--no-fingerprints`" | `m13b_upgrade_capacity_refusal_lever` (control), `m13a_create_capacity_refusal_print` (`create`) |
| "unless two of the wallet's seeds share a letter (§5c" | `m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows` (guard; plants Q2, S2) |
| "nor is the flag named, in `create` or `upgrade`, while two seats of one letter are not shown to be one seed" | `fj3_nofp_letter_capacity_lever_withheld`, `fj3_nofp_letter_capacity_lever_withheld_real_and_zero`, `fj3_nofp_letter_capacity_lever_kept_distinct_letters` (plants Q2, S1) |
| NEW "nor in `upgrade` where the same inputs with the flag would meet §4's seating rule on a card without fingerprints" | `m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows` (RED R1); the hot variant: no row (P-1) |
| (§3 *Shapes*) the capacity refusal omits the lever in a `--root` run (T2) | `fi_create_root_capacity_omits_no_fingerprints_lever` (plant Q3) |
| (§3 *Shapes*) the lever is not named on a later card after one with the TLV (AT30) | no capacity row (P-2); `fj1_later_card_*` cover the "no master fingerprint known" line's use of the same expression |

The TRACE row is the second `+` line of the texts block of section 3: `§7 create | L28492 |
"nor in `upgrade` where the same inputs with the flag would meet §4's seating rule on a card
without fingerprints"`, phase `XRNL`, naming both new rows, after the row at L6998. The two
trace checks with the texts applied (the gate's `green` stage):

```text
$ python3 scripts/trace-quote-check.py
4599 rows with a Quote column: 3928 quote spec text, 671 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 scripts/trace-runs-check.py
857 printed-command rows (listed "printed"): 227 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 66 rows listed "not printed"; 0 stale rows entries; advisory check: 897 rows flagged (144 by their quote, 272 by a run note, 480 by a hint, 554 by their test), 0 not listed; 0 unparsed
```

## 9. Toolkit manual delta

No manual delta. At `mnemonic-toolkit` origin/master `7c3c640e68d26212578c218a94b6313471462994`:

```text
$ git show origin/master:docs/manual/src/40-cli-reference/45-mr.md | grep -n 'Fingerprints TLV (4 bytes a seat)\|leave out the Fingerprints TLV'
(no output; exit 1)
```

No printed text changes, and no manual sentence states where the capacity refusal names the
flag (the manual's `--no-fingerprints` lines, L2849 and L4543, state where the flag is refused,
not where a refusal names it, and are unchanged by this fix).

## 10. Gate

`scripts/xr-capacity-lever-fix-gate.sh` (`text`, `red`, `green`, `suite`, `self-test`). It
extracts this document's marked blocks, applies the tests block at the base, runs every RED
row as printed (must exit non-zero, fail one test and print the expected lines) and every guard
row (must pass), applies the code blocks (code, spec, TRACE) and runs them again (all
`1 passed`), then both trace checks; `suite` runs the whole workspace under the fix, `cargo fmt
--check` and clippy; `self-test` shows it red once on a broken expected line.

It does NOT cover: the toolkit manual (none to edit; section 9's grep is pasted, not rerun);
the doc, Windows, macOS, regtest and mutation CI jobs; `cargo test --doc`, rustdoc and vendor
freshness; the whole-diff review; refugium-wallet's pin of mr-codec; whether the wordings are
the right product behaviour; the planted-fault table (the architect's eight plants are pasted
from its logs); a heads stage (the blocks apply on the base of this FIX; the builder merges
origin/master first).

`ci/code-docs-exempt.txt`: no entry needed. `bash ci/code-docs-check.sh` on this branch prints "code-docs check: ok (476 files scanned, 2873 docs files)" with the script and this document in place.

Gate output (one run of `text red green suite`, then `self-test`):

```text
== text: the tests and code blocks apply, in order, at the base
extracted: 1 tests diff blocks, 2 code diff blocks, 1 RED rows, 1 guard rows
text: PASS
== red: tests blocks applied at FIX_BASE, each RED row run as printed
extracted: 1 tests diff blocks, 2 code diff blocks, 1 RED rows, 1 guard rows
-- red red R1: cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows$/)'
        Summary [   1.068s] 1 test run: 0 passed, 1 failed, 3459 skipped
   holds: unexpected "--no-fingerprints`" in:
   holds: mr: this card's content is 2,912 bytes (header and pad 1,197 bytes, payload P 1,715 bytes), 32 bytes over the chunked capacity of 64 × 45 = 2,880 bytes: shrink the slot table (fewer rows or the `classic` preset), or leave out the Fingerprints TLV (4 bytes a seat) with `--no-fingerprints`
   holds: m13b_upgrade_kits.rs:601:5:
-- red guard G1: cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows$/)'
        Summary [   2.213s] 1 test run: 1 passed, 3459 skipped
red: PASS (every RED row red for its stated reason, every guard row green)
== green: code blocks applied, each row run again
-- green red R1: cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows$/)'
        Summary [   1.073s] 1 test run: 1 passed, 3459 skipped
-- green guard G1: cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)m13b_upgrade_capacity_lever_withheld_where_shared_letter_refusal_follows$/)'
        Summary [   2.261s] 1 test run: 1 passed, 3459 skipped
4599 rows with a Quote column: 3928 quote spec text, 671 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
857 printed-command rows (listed "printed"): 227 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 66 rows listed "not printed"; 0 stale rows entries; advisory check: 897 rows flagged (144 by their quote, 272 by a run note, 480 by a hint, 554 by their test), 0 not listed; 0 unparsed
green: PASS
== self-test: a broken expected line must turn the red stage FAIL
FAIL R1: missing: THIS LINE IS NOT PRINTED unexpected "--no-fingerprints`" in:
self-test: PASS (the gate went red on the broken row)
(suite stage, one run on the same blocks: "Summary [ 164.776s] 4709 tests run: 4709 passed, 34 skipped"; fmt exit 0; clippy exit 0)
```

## 11. FOLLOWUPS edits (`design/FOLLOWUPS.md`)

None made here. The lever Minors of mr#178 are already filed. One entry is touched by this
fix and left to the coordinator (open point P-3): `xr-nofp-one-letter-upgrade-lever-row`
(L8405, "dropping `&& !unshown` from that line alone fails no row today") names a line this fix
deletes; after the fix the equivalent fault is plant Q2/S2 (section 7), caught by the
`fj3_nofp_letter_capacity_lever_withheld*` rows and the guard row G1. Whether to mark it
closed by this fix is the coordinator's call.

Build edit (review r1 P-3, M-2): that entry's Status line is set to `resolved 87155a94` with the plant Q2 reason, as the review's report gives it, in the design commit of this build.

## 12. Points not decided here (STOPs, open points)

- **P-1** The hot `upgrade` variant row (section 4.1 (a)) is not built: no 16-seat hot fixture
  exists (17 letters needed) and a 15-seat over-capacity template and rows file are a new
  fixture kind. The reviewer decides whether to commission the fixture or accept the fix's
  covering argument (`rule` passes the hot key in `inputs`).
- **P-2** The AT30 capacity row (section 4.1 (b)) is not built: a 16-seat `--room 16 --shapes`
  successor fixture is missing. Same decision.
- **P-3** The disposition of FOLLOWUPS entry `xr-nofp-one-letter-upgrade-lever-row` (section 11).
- No STOP on the product: the architect's report decides every text, order and edge case this
  FIX prints or applies.

## 13. Not in this FIX

- No printed text changes and no manual delta.
- `create`'s capacity-refusal behaviour is unchanged (the create rows are the controls);
  `create`'s "no master fingerprint known" line keeps its existing call (its inline copy of the
  letter check now calls the new helper, with the same result).
- §9 Q11's record (L33932).
- The `by_fp`/`shared_letter` computation (a later line prints them).
- The two rows of section 4.1 and a fixture for either.
- The mutation gate and any CI job (the build's, per the repo's gate list).
