# FIX: three refusals in mr-codec (an heir's `L#fp` on an unshared letter; `00000000` in `lost-or-stolen` and the hot/cold guardrail; the TLV hand-out refusal on every shape)

Decision source: coordinator report `agent-reports/xr-grade-mr.md` (the grading pass over mr's
xhigh review, 2026-11-11): its FIX-xr-1, FIX-xr-2 and FIX-xr-3 (§2), its rulings (§4: s3 OQ-2
"yes", s3 OQ-3 "match", s1-verify "per card") and its runs (§3). This document joins those three
into one build: each is a small refusal fix in mr-codec with a patch the reviewers, verifiers or
the grader ran. The patches below are theirs as written (item A's adds the doc comment the report
gives); the rows are theirs, renamed to the suite's convention, plus the rows the report asks for
(the wrong-fingerprint row, the s3 M-1 row, the `child_on_cold_seat` check) and four per-verb
rows of item C (section 3.4 says why). Review r1 (1 Critical, 2 Important, 3 Minor, 4 Nit) and
the architect's ruling on its Critical are folded: item A's `used` check and two rows (I-2),
item B's `--held` reading and four rows (C-1), and the notes, followups and TRACE texts of the
Minors and Nits; their texts are the review's and the architect's, as written. The places marked **[P]** are wordings or classifications
the report does not give; section 10 lists them for the coordinator.

Base: mr origin/master `e5f1e816c69ce3460037918294f4d2d55fb901ab` (Rust 1.85.0; mr#168 has
merged). Line numbers are in the files as they stand there (master's step from fe4e09b8 changed
tests, `design/TRACE_mr_v0_1.md`, `design/FOLLOWUPS.md` and `scripts/trace-runs-rows.txt` only, so
the spec and source line numbers cited below are unchanged). The toolkit manual is read at mnemonic-toolkit origin/master
`3982c148842dc6be3a48be9f6be1e7d6bc432865`.

Track: small-fix. Three spec clauses change; no flag, type or command is added, and no printed
text is added (the refusals below already exist; they are now reached where they were not). One
printed text differs, in one case (review r1 N-2): item C changes the seat a refusal names on a
card whose shape 0 has a mapping (the local `@j` before, the card seat after), as the spec
says. mr plus the
toolkit manual in lockstep. Funds path: every sentence a holder could rely on has a row (section 5).

How to build it: on a branch from this document's commit, `git apply` each block's text as
written, in document order: A-spec, A-code, A-tests, A-trace, B-spec, B-code, B-tests, B-trace,
C-code, C-tests, C-trace, Z-followups. Test first: with the three tests blocks alone, section 4's
rows are RED as stated; with every block, GREEN. mr#168 (`fix/xr-test-rows`) has merged: blocks
C-trace and Z-followups are written against master's file ends (the `trace-runs-rows.txt` line and
the `xr-codec-refusals-rw-pin` entry go last in their files), and block Z-followups also carries
the edit of `xr-s3-m1-lost-fills-fp-row` (its Status line becomes `` `resolved -- shipped by this
PR` `` and its Owed line gains ' Row `fj3_zero_fp_lost_two_seeds_one_letter` (FIX_xr_codec_refusals
B).' at its end), so every block applies on master as written. Each item's blocks also apply on their own on the
base. `bash scripts/xr-codec-refusals-fix-gate.sh` checks all of that (section 9); its `built`
stage checks the build branch. The builder decides nothing: every name, text and row is below.

## 1. Item A (Critical, s3 C-1): an heir's `L#fp` on an unshared letter (report FIX-xr-1)

### 1.1 What the holder sees

A role letter may name a seed as `L#<8 hex>`. For a letter two seats share with different
fingerprints that form is required; for an unshared letter `create` and `upgrade` took it but
never matched it to the letter's seats. So an heir role written `--role bob=heir:C,B#<seed B's
fingerprint>` on fixture N (B unshared) escaped the heir refusals: the card was minted, exit 0,
bob's kit held every seat of shape 1, and the refuge table said "never" for a path bob can spend
today. After the fix the `L#<8 hex>` form of an unshared letter lists its seed exactly as the bare
letter does: that heir is refused, exit 1, "heir bob's kit would hold every seat: the heir never
holds every seed", no card. A creator role `alice=creator:A,B#<fp>,H` (refused before, "no kit
holds seed B: …", failing closed) is now accepted with the same kit as `alice=creator:A,B,H`. A
fingerprint no seat of the letter has (`bob=heir:H#deadbeef`) stays refused, "role bob lists seed
H#deadbeef, which no seat of this card uses and no bundle entry names; …", and so it stays
where a hot parent (the addendum's `chain_hot` parent), a bundle entry or a `held` entry names the
letter (the `used` check of section 1.3; review r1 I-2). Reached from the `mr` command line only:
the wallet (refugium-wallet `crates/refugium-view/src/create/mod.rs:2889-2895` at 940fe33) writes role letters bare, never `L#fp`. `upgrade` builds its kits with the same
builder, so its `--role` reads the same.

### 1.2 Spec delta

§5c *Kits by role*, the role grammar (`design/SPEC_refugium_mr1.md` L16883): "letters are `A` …
`P` in either case, a shared letter `L#<8 hex>`." becomes "letters are `A` … `P` in either case, a
shared letter `L#<8 hex>`; an unshared letter may also be written `L#<8 hex>`, naming its seats'
own master fingerprint (a fingerprint no seat of that letter has is refused as a seed no seat
uses; a `--hot-child` parent is never written `L#<8 hex>`, below)." (the report's text, with the
parenthesis as review r1 I-2 narrows it: the wrong-fingerprint refusal is the `used` check's, and
a hot-child parent written `L#<8 hex>` is refused by the hot-child run, spec L19042).

**Block `A-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -16880,7 +16880,11 @@ the header cleaner than a must-be-0 flag would. With it goes
   `create`'s positional form (§7 *Input and output*) "`--role` value
   <n>: unknown role (creator, heir, cosigner, executor or helper);
   write `--role NAME=ROLE[:LETTERS]`"; letters
-  are `A` … `P` in either case, a shared letter `L#<8 hex>`. Also
+  are `A` … `P` in either case, a shared letter `L#<8 hex>`; an
+  unshared letter may also be written `L#<8 hex>`, naming its seats' own
+  master fingerprint (a fingerprint no seat of that letter has is refused
+  as a seed no seat uses; a `--hot-child` parent is never written
+  `L#<8 hex>`, below). Also
   refused: a letter listed twice in one role, a helper with letters
   (`helper:` with a trailing colon included), a trailing colon with no
   letters after `creator` (*A refuge the creator holds no seat of*,
```

### 1.3 Code delta

`RoleDecl::lists` (`crates/mr-codec/src/kits.rs:192-198`): the reviewer's patch
(`/scratch/cache/xr-s3/plants/C-1-fix-kits-lists.diff`) and the doc comment the report gives. And
the `used` check in `check_roles` (`crates/mr-codec/src/kits.rs:2557-2568`), as review r1 I-2
gives it (its whole patch, this block's two hunks:
`/scratch/cache/review-fix-xr-codec-refusals/a-code-plus-used.diff`): without it, `lists` would
match every seat of a seated letter for any `L#fp` the `used` check lets through (a hot parent's
letter, a bundle entry's, any letter when a `held` entry exists), and the kit would print a
fingerprint the plate's seed does not have. With it a letter that fills a cold seat, written
`L#fp`, is used only when a seat of that letter has that fingerprint.

**Block `A-code`** (`git apply`):

```diff
diff --git a/crates/mr-codec/src/kits.rs b/crates/mr-codec/src/kits.rs
--- a/crates/mr-codec/src/kits.rs
+++ b/crates/mr-codec/src/kits.rs
@@ -190,10 +190,16 @@ pub struct RoleDecl {
 
 impl RoleDecl {
     /// Whether the role lists `r` (a bare letter matches every seed of that
-    /// letter; `L#fp` only the seed with that fingerprint).
+    /// letter; `L#fp` only the seed with that fingerprint). A seat whose seed
+    /// carries no fingerprint (an unshared letter) is listed by `L` and by
+    /// any `L#fp`; a wrong `L#fp` is refused earlier by the `used` check
+    /// (`ListedLetterUnused`).
     fn lists(&self, r: &SeedRef) -> bool {
         self.seeds().any(|s| {
-            s.letter == r.letter && (s.fingerprint.is_none() || s.fingerprint == r.fingerprint)
+            s.letter == r.letter
+                && (s.fingerprint.is_none()
+                    || r.fingerprint.is_none()
+                    || s.fingerprint == r.fingerprint)
         })
     }
 
@@ -2555,17 +2561,27 @@ fn check_roles(card: &KitCard, roles: &[RoleDecl]) -> Result<(), Error> {
                     seats: seats_text(&seats),
                 });
             }
+            // A letter that fills a cold seat, written `L#fp`, is used only
+            // when a seat of that letter has that fingerprint (spec §5c, the
+            // role grammar): the hot parent, a bundle entry or a `held`
+            // entry never admits a fingerprint no seat of the letter has.
+            let seated = (0..card.n()).any(|i| {
+                card.hot_seat() != Some(i)
+                    && card.chain_hot.and_then(|h| h.seat) != Some(i)
+                    && card.seats[usize::from(i)].letter == s.letter
+            });
             let used = (0..card.n()).any(|i| card.hot_seat() != Some(i) && {
                 let t = card.seat_seed(i);
                 t.letter == s.letter
                     && (s.fingerprint.is_none()
                         || card.seats[usize::from(i)].fingerprint == s.fingerprint)
-            }) || card.hot.is_some_and(|h| h.parent == s.letter)
-                || card.chain_hot.is_some_and(|h| h.parent == s.letter)
-                || card.bundle.iter().any(|e| {
-                    matches!(e, BundleEntry::Account { seed: AccountSeed::Letter { letter, .. }, .. } if *letter == s.letter)
-                });
-            if !used && !held_entry {
+            }) || (!seated
+                && (card.hot.is_some_and(|h| h.parent == s.letter)
+                    || card.chain_hot.is_some_and(|h| h.parent == s.letter)
+                    || card.bundle.iter().any(|e| {
+                        matches!(e, BundleEntry::Account { seed: AccountSeed::Letter { letter, .. }, .. } if *letter == s.letter)
+                    })));
+            if !used && (seated || !held_entry) {
                 // The letters the seats use, each once, in seat order
                 // (errata E52 R2-39).
                 let mut used: Vec<char> = Vec::new();
```

### 1.4 New rows

`crates/mr-codec/tests/m10a_kits.rs` gains `t3fp` (the `t3` card, letters A, B, H, with
Fingerprints aa000001, bb000002, 77000003) and seven rows beside `m10a_kit_shared_letter_needs_fp`,
whose comment "A letter one seed has may be written either way" these rows make true. New file
`crates/mr-cli/tests/fj1_kits_fp.rs` (installed in `crates/mr-cli/tests/all.rs`), two rows on
fixture N (the report's CLI row and its control) and, from review r1 I-2, one on the addendum AH
(`fj1_common`'s `ah_args`). The two I-2 rows, `m10a_kit_fp_spelling_wrong_fp_held_entry_refused`
(`t3fp` with `c.bundle = ["held:84:0"]`) and `fj1_kits_fp_spelling_addendum_wrong_fp_refused`
(AH with `alice=creator:B#deadbeef,D`), are RED on the base (it accepts the first card; for the
second it refuses with "no kit holds seed B", not the wrong-fingerprint text) and stay RED with
`lists` changed and the `used` check as it was (section 4).

**Block `A-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -66,6 +66,8 @@ mod fj1_guard;
 mod fj1_hot;
 #[path = "fj1_kits.rs"]
 mod fj1_kits;
+#[path = "fj1_kits_fp.rs"]
+mod fj1_kits_fp;
 #[path = "fj1_proc.rs"]
 mod fj1_proc;
 #[path = "fj1_read.rs"]
diff --git a/crates/mr-cli/tests/fj1_kits_fp.rs b/crates/mr-cli/tests/fj1_kits_fp.rs
new file mode 100644
--- /dev/null
+++ b/crates/mr-cli/tests/fj1_kits_fp.rs
@@ -0,0 +1,75 @@
+//! FIX_xr_codec_refusals item A: a role letter written `L#<8 hex>` for an
+//! unshared letter lists that seed (spec §5c *Kits by role*, the role
+//! grammar), so the heir refusals read it. Fixture N (TRACE fixture N,
+//! `fj1_common`).
+
+#[allow(unused_imports)]
+use crate::fj1_common::*;
+
+/// N's command with bob's role `bob=heir:C` replaced by `bob_role`.
+fn n_with_bob(bob_role: &str) -> std::process::Output {
+    let args: Vec<String> = n_args(&[])
+        .into_iter()
+        .map(|w| {
+            if w == "bob=heir:C" {
+                bob_role.to_owned()
+            } else {
+                w
+            }
+        })
+        .collect();
+    assert!(args.iter().any(|w| w == bob_role), "bob's role replaced");
+    create_output(&args)
+}
+
+/// Control: heir bob listing seeds C and B, which fill every seat of
+/// shape 1 (`or_d(pk(@0),and_v(v:pk(@1),older(52560)))`), is refused
+/// (owner ruling 2026-10-08, "Per shape"), exit 1, no card.
+#[test]
+fn fj1_kits_fp_spelling_control_bare() {
+    let o = n_with_bob("bob=heir:C,B");
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "heir bob's kit would hold every seat: the heir never holds every seed",
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+/// The same heir with seed B written `B#<fingerprint>` (seat @0's own
+/// fingerprint; B is no shared letter on N) is refused the same way.
+#[test]
+fn fj1_kits_fp_spelling_heir_refused() {
+    let fp_b = fp(&seed('B', 0));
+    let o = n_with_bob(&format!("bob=heir:C,B#{fp_b}"));
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "heir bob's kit would hold every seat: the heir never holds every seed",
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+/// Review r1 I-2: on addendum AH (HN's hot child is child 24/0 of B, B
+/// filling seat @0), the creator's `B#deadbeef` is refused, no card.
+#[test]
+fn fj1_kits_fp_spelling_addendum_wrong_fp_refused() {
+    let hn = hn();
+    let v: Vec<String> = ah_args(&hn, &[])
+        .into_iter()
+        .map(|w| {
+            if w == "alice=creator:B,D" {
+                "alice=creator:B#deadbeef,D".to_owned()
+            } else {
+                w
+            }
+        })
+        .collect();
+    let o = create_output(&v);
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "role alice lists seed B#deadbeef, which no seat of this card uses",
+    );
+    lacks(&out(&o), "card digest:");
+}
diff --git a/crates/mr-codec/tests/m10a_kits.rs b/crates/mr-codec/tests/m10a_kits.rs
--- a/crates/mr-codec/tests/m10a_kits.rs
+++ b/crates/mr-codec/tests/m10a_kits.rs
@@ -403,6 +403,99 @@ fn m10a_kit_shared_letter_needs_fp() {
     assert_eq!(kit(&k, "bob").held, BTreeSet::from([2]));
 }
 
+/// [`t3`] with a Fingerprints TLV entry for every seat: no letter is
+/// shared, A's seed is `aa000001`, B's `bb000002` and H's `77000003`.
+fn t3fp(roles: &[&str]) -> KitCase {
+    let mut c = t3(roles);
+    c.fingerprints = vec![
+        Some("aa000001".into()),
+        Some("bb000002".into()),
+        Some("77000003".into()),
+    ];
+    c
+}
+
+/// Control for the `L#<8 hex>` rows below: on [`t3fp`]'s card, an heir
+/// listing every seed by bare letter is refused.
+#[test]
+fn m10a_kit_fp_spelling_control_bare() {
+    assert_eq!(
+        refusal(&t3fp(&["alice=creator:A,B,H", "bob=heir:A,B,H"])),
+        "heir bob's kit would hold every seat: the heir never holds every seed"
+    );
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A): an unshared letter
+/// written `L#<8 hex>` with its seats' own fingerprint lists that seed, so
+/// an heir listing every seed so is refused as the bare form is.
+#[test]
+fn m10a_kit_fp_spelling_heir_every_seat_refused() {
+    assert_eq!(
+        refusal(&t3fp(&[
+            "alice=creator:A,B,H",
+            "bob=heir:A#aa000001,B#bb000002,H#77000003",
+        ])),
+        "heir bob's kit would hold every seat: the heir never holds every seed"
+    );
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A): `H#<8 hex>` holds
+/// H's seat, as bare `H` does.
+#[test]
+fn m10a_kit_fp_spelling_held() {
+    let bare = run(&t3fp(&["alice=creator:A,B,H", "bob=heir:H"]));
+    assert_eq!(kit(&bare, "bob").held, BTreeSet::from([2]));
+    let k = run(&t3fp(&["alice=creator:A,B,H", "bob=heir:H#77000003"]));
+    assert_eq!(kit(&k, "bob").held, BTreeSet::from([2]));
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A): the creator writing
+/// seat @1's unshared letter `B#<8 hex>` lists seed B (no "no kit holds
+/// seed B" refusal), and its kit holds the seats the bare form's does.
+#[test]
+fn m10a_kit_fp_spelling_creator_seat_listed() {
+    let bare = run(&t3fp(&["alice=creator:A,B,H", "bob=heir:H"]));
+    let k = run(&t3fp(&["alice=creator:A,B#bb000002,H", "bob=heir:H"]));
+    assert_eq!(kit(&k, "alice").held, kit(&bare, "alice").held);
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A): an unshared letter
+/// written with a fingerprint no seat of that letter has is refused as a
+/// seed no seat uses.
+#[test]
+fn m10a_kit_fp_spelling_wrong_fp_refused() {
+    assert_eq!(
+        refusal(&t3fp(&["alice=creator:A,B,H", "bob=heir:H#deadbeef"])),
+        "role bob lists seed H#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters A, B, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)"
+    );
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A, review r1 I-2): a
+/// `held` bundle entry admits a letter no seat uses, never a fingerprint no
+/// seat of a seated letter has.
+#[test]
+fn m10a_kit_fp_spelling_wrong_fp_held_entry_refused() {
+    let mut c = t3fp(&["alice=creator:A,B,H", "bob=heir:H#deadbeef"]);
+    c.bundle = vec!["held:84:0".into()];
+    assert_eq!(
+        refusal(&c),
+        "role bob lists seed H#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters A, B, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)"
+    );
+}
+
+/// Spec §5c *Kits by role* (FIX_xr_codec_refusals A, review r2 M-1): a
+/// bundle entry that names a letter (`H:84:0`) admits no fingerprint no
+/// seat of a seated letter has.
+#[test]
+fn m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused() {
+    let mut c = t3fp(&["alice=creator:A,B,H", "bob=heir:H#deadbeef"]);
+    c.bundle = vec!["H:84:0".into()];
+    assert_eq!(
+        refusal(&c),
+        "role bob lists seed H#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters A, B, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)"
+    );
+}
+
 /// Spec §5c L3075: an heir whose kit would hold every seat is refused,
 /// counting the hot seat as held through its parent or `hot`.
 #[test]
```

### 1.5 TRACE rows

Ten rows (seven, the two of review r1 I-2 and the one of review r2 M-1) after `m10a_kit_shared_letter_needs_fp` (Phase `XRCR`, section 7).

**Block `A-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -720,6 +720,16 @@ verb × flag with no `cmd_<verb>` row.
 | §5c | L4646 | "`upgrade` with `--no-fingerprints` refuses such a wallet" | shared letter + no-fingerprints refused | P | M13b | m13b_upgrade_shared_letter_nofp_refused |  |
 | §5c | L4647 | "seats <list> share letter C and are told apart only by this card's fingerprints: an heir must give every seed of letter C" | upgrade shared-letter print | O | M13b | m13b_upgrade_print_shared_letter |  |
 | §5c | L4651 | "a shared letter must be written `C#<fingerprint>`" | `--role` shared letter needs `C#fp`; bare refused | P | M10a | m10a_kit_shared_letter_needs_fp |  |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) `t3fp`'s card (KIT3, letters A, B, H, Fingerprints aa000001, bb000002, 77000003; no letter shared): `alice=creator:A,B,H`, `bob=heir:A,B,H` refused, exactly "heir bob's kit would hold every seat: the heir never holds every seed" | P | XRCR | m10a_kit_fp_spelling_control_bare | |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same card, `bob=heir:A#aa000001,B#bb000002,H#77000003`: refused with the control's text (before the fix the heir check never saw the seats and the kits were made) | P | XRCR | m10a_kit_fp_spelling_heir_every_seat_refused | |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `bob=heir:H#77000003`: bob's kit holds seat {2}, as `bob=heir:H` does | A | XRCR | m10a_kit_fp_spelling_held | |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `alice=creator:A,B#bb000002,H`, `bob=heir:H`: accepted, alice's kit holds the seats `alice=creator:A,B,H`'s does (before the fix: "no kit holds seed B") | A | XRCR | m10a_kit_fp_spelling_creator_seat_listed | |
+| §5c | L16886 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, s3-verify) the same card, `bob=heir:H#deadbeef`: refused, exactly "role bob lists seed H#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters A, B, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)" | P | XRCR | m10a_kit_fp_spelling_wrong_fp_refused | |
+| §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r1 I-2) the same card with `c.bundle = ["held:84:0"]`, `alice=creator:A,B,H`, `bob=heir:H#deadbeef`: refused with the previous row's text (a `held` bundle entry admits a letter no seat uses, never a fingerprint no seat of a seated letter has) | P | XRCR | m10a_kit_fp_spelling_wrong_fp_held_entry_refused | |
+| §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r2 M-1) the same card with `c.bundle = ["H:84:0"]`, `alice=creator:A,B,H`, `bob=heir:H#deadbeef`: refused with the wrong-fingerprint row's text (a bundle entry that names the letter `H` admits no fingerprint no seat of the seated letter has) | P | XRCR | m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused | |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) fixture N's `create` with bob's role `bob=heir:C,B` (seeds C and B fill every seat of shape 1): exit 1, stderr holds "heir bob's kit would hold every seat: the heir never holds every seed", stdout no "card digest:" | P | XRCR | fj1_kits_fp_spelling_control_bare | |
+| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same command with `bob=heir:C,B#<seed B's fingerprint>`: exit 1, the control's text, no card (before the fix: exit 0, a card minted) | P | XRCR | fj1_kits_fp_spelling_heir_refused | |
+| §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r1 I-2) addendum AH (HN's hot child is child 24/0 of B, B filling seat @0) with alice's role `alice=creator:B#deadbeef,D`: exit 1, stderr holds "role alice lists seed B#deadbeef, which no seat of this card uses", stdout no "card digest:" | P | XRCR | fj1_kits_fp_spelling_addendum_wrong_fp_refused | |
 | §5c | L4655 | "a funded BIP 48 2-of-3 at `m/48'/0'/0'/2'` whose seeds C1 and C2 share letter C" | V: shared-letter upgrade kits and export seating by fp | V | M13b | m13b_upgrade_vec_shared_letter_bip48 |  |
 | §5c | L4665 | "seat map unverified" | create without seeds print | O | M13a | m13a_create_print_seatmap_unverified |  |
 | §5c | L4667 | "seat <i>: letter <L> typed, not checked against a seed" | per-seat typed-letter print | O | M13a | m13a_create_print_letter_typed |  |
```

## 2. Item B (Critical s3 I-1, Important s3-O1): `00000000` decides nothing in `lost-or-stolen` and the hot/cold guardrail (report FIX-xr-2)

### 2.1 What the holder sees

A seat whose key record declares `00000000` (a device that gives no fingerprint; `create` warns
and carries it) was compared as a fingerprint in two of `mr`'s own tests the owner ruled it
decides nothing in (2026-10-01). (1) `lost-or-stolen`: on fixture card ZB (seed B at seats @0 and
@3, seat @3 declaring `00000000`), reporting @0 stolen with `--held @1` printed "Not an emergency
today. Whoever holds seed B cannot spend any shape alone." while the thief can spend shape 1
(`pk(@3)`) now; followed as printed, shape 1 stays unswept and the successor keeps the stolen
seed at @3. After the fix the verdict is the real-fingerprint card's: "EMERGENCY. Whoever holds
seed B can spend shape 1 now", with its sweep. (2) `create`'s hot/cold guardrail: ZB made
without `--hot-cold-seed` was minted, exit 0; after the fix it is refused, exit 1, as the
real-fingerprint card is: "mr: seat @3's seed alone spends now, and the same seed sits in a
multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass
`--hot-cold-seed` to accept". No card's bytes change; only what `mr` reads from them. The BIP-85
children rule (`hot::child_on_cold_seat`, `app/create.rs:3327`) was checked with a row first, as
the report leaves to this FIX: it already refuses a child on a cold seat whose record declares
`00000000` (it compares the key at the seat's path as well, `hot.rs:617-624`), so it is unchanged.

Note (review r1 M-2; the architect confirms it, C-1): with the fix the hot/cold guardrail also
refuses two different seeds of one letter when one of their records declares `00000000` (no
`--hot-cold-seed`: exit 1, "the same seed sits in a multi-key quorum at seat @0"), a text that
states as fact what a `00000000` cannot decide. It fails closed, with `--hot-cold-seed` as the
override: a refusal in `create` is the direction in which one device may hold both keys, so
reading `00000000` as "may be the same" is the worse-case guess. No printed text changes here.

Held direction (review r1 C-1; the architect's ruling C-1 (ii), (iii)): in `--held` a declared
`00000000` decides nothing, so it never makes a seat held: a seat whose record declares `00000000` is held only when `--held` names that seat, and a seed read from such a seat holds no other seat, so two `00000000` seats are two seeds (whole-diff s1 C-1; architect c3 Q1). On the card of row `fj3_zero_fp_lost_destroyed_other_seed_not_held` (shapes
`wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat @3 a different seed of letter B declaring
`00000000`), `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0` prints "shape 1:
never spendable again: its funds are lost" and "then make a successor replacing seats @3", as on
the base. Read as matching in `--held` too (this FIX as first written), it printed "every shape
spends as before", and deposits to shape 1 made as printed are lost. In the opposite case (row
`fj3_zero_fp_lost_destroyed_same_seed_rerun`, fixture ZB: one seed B at @0 and @3, @3 declaring
`00000000`), the same run with `--held @0` prints "you hold seats @0", "seat @3 (letter B): counted
as gone: its ms1 plate and a signer holding it are destroyed", whose line ends "runs this again
adding `--held @3`, and B is not gone", and "then make a successor replacing seats @3", as on the
base. The holder names both seats: with `--held @0,@3` it prints "every shape spends as before".
That costs one rerun and loses no funds. Counting @3 held there would bring back the first case's
loss. With `--held none` (row `fj3_zero_fp_lost_destroyed_other_seed_held_none`), both B seats are
counted gone ("then make a successor replacing seats @0 and @3"), each with its rerun line.

### 2.2 Spec delta

(a) §5f *Seats and seeds of an ITEM* (L23891-23893): after "the same fingerprint" add "(a declared
`00000000` is no fingerprint here, owner ruling 2026-10-01; it decides nothing, so it never makes
a seat held: for the runner's seats and for whether a seed is held (*Carriers*), a declared
`00000000` is compared as written, and a seat among the runner's seats is never counted gone)" (the architect's clause, C-1; block D-spec, section 11.2, replaces its "a declared `00000000` is compared as written" with architect c3 Q1's text; it reads the ruling as the worse case in each direction: what a
thief reaches matches over an undecided seat, what you hold does not). (b) The ruling's scope list
(L10992-10995): after "the cross-card-impossible print" add "`lost-or-stolen`'s seat test (§5f)";
the list's "and" stays before its last member, so a comma joins the two (**[P]**, punctuation
only). The hot/cold guardrail is already in that list, so code (2) needs no spec text.

**Block `B-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -10991,8 +10991,9 @@ seat, whose key `create` derives from the hot child (r121 M2). **A fingerprint
 01:17**, beside E29): in `mr`'s own cross-card and history tests it
 identifies no seat and is not compared: `--sibling-keys` placement,
 the collision test, the hot/cold guardrail, parent confirmation and
-`--hot-on`, the letter-reuse warnings, the cross-card-impossible print
-and `upgrade`'s hot-seat check read a declared or carried `00000000`
+`--hot-on`, the letter-reuse warnings, the cross-card-impossible print,
+`lost-or-stolen`'s seat test (§5f) and `upgrade`'s hot-seat check read a
+declared or carried `00000000`
 as no fingerprint (§5c, §7 `create` and `upgrade`). §4's seating rule
 is md's own test, which an heir's tools run, and compares a declared
 `00000000` as it compares any fingerprint: a slot that declares it is
@@ -23896,7 +23897,12 @@ urge. It works from any kit (owner, walk J-A8).
   entry for the seat, its master fingerprint. On each card given, that
   seed **fills** every card seat with the same letter, and, where both
   that card and the positional card give the two seats fingerprints, the
-  same fingerprint; and the hot seat of each card whose hot entry names
+  same fingerprint (a declared `00000000` is no fingerprint here, owner
+  ruling 2026-10-01; it decides nothing, so it never makes a seat held:
+  for the runner's seats and for whether a seed is held (*Carriers*), a
+  declared `00000000` is compared as written, and a seat among the
+  runner's seats is never counted gone); and the hot seat of each card
+  whose hot entry names
   that letter as its parent. A letter ITEM names the positional card's
   hot entry's parent, which fills no seat. To name a seed only a retired
   card carries (a replaced seat's), give that card positionally. When
```

### 2.3 Code delta

(1) `SeedKey::fills` (`crates/mr-codec/src/lost.rs:316-337`): the reviewer's patch
(`/scratch/cache/xr-s3/plants/I-1-fix-lost-fills.diff`) reads a declared `00000000` as no
fingerprint when a seed is matched to a seat; and, from review r1 C-1 as the architect rules it,
the `--held` reading in `analyse` (`lost.rs:443-444`, `:493-498`, `:569-577`; the `lost.rs` result
over the first FIX, as built: `/scratch/cache/arch-xr-codec-c1/arch-lost-over-fix.diff`): `fills`
is `fills_when(card, hot, false)`; a private `holds` is `fills_when(.., true)`, the base
comparison (a declared `00000000` compared as written; block D-code, section 11.3, replaces `holds` so that a declared `00000000` never makes a seat held, architect c3 Q1); `runner` (the seats `--held` holds) and a
seed's `held` call `holds`; the `gone` filter adds `&& !runner[c].contains(j)`, so a seat you hold
is never counted gone. `seed_key` is not changed (the key keeps the declared `00000000`; `fills`
ignores it through `known`). `holds` is private: mr-codec's public API does not change. (2) The hot/cold
guardrail's call in `run_numbered` (`crates/mr-codec/src/app/create.rs:3369-3383`): the grader's
patch (`/scratch/cache/xr-grade-mr/fix-hotcold-zero-fp.diff`), a copy of `seat_keys` whose
`00000000` fingerprints read as none, passed to `hot::hot_cold_guard` and
`guard::hot_cold_guard_card` only. `seat_keys` itself is unchanged: it also feeds the same-seed
guardrail (`same_seed_guard`, L3293, L3310), which the ruling's list does not name and W-14 5a's
E80 is about to edit, and `hot::child_on_cold_seat` (L3327), which row 14 shows already right.

**Block `B-code`** (`git apply`):

```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -3370,8 +3370,17 @@ fn run_numbered(
     // another seat, the hot internal key, and `--hot-cold-seed`'s test), and
     // the per-slot hot-path warnings.
     // `--hot-cold-seed` stays card-wide (spec §6 *Per shape*).
+    // Owner ruling 2026-10-01: a declared `00000000` decides nothing in the
+    // hot/cold guardrail; it is read as no fingerprint.
+    let hc_keys: Vec<SeatKey> = seat_keys
+        .iter()
+        .map(|k| SeatKey {
+            fingerprint: k.fingerprint.filter(|f| *f != Fingerprint::from([0u8; 4])),
+            ..k.clone()
+        })
+        .collect();
     let hot_cold_lines = if more.is_empty() && shape0_seats.len() == seat_keys.len() {
-        hot::hot_cold_guard(&ev, &seat_keys, hot_seat, a.hot_cold_seed, &ctx)?
+        hot::hot_cold_guard(&ev, &hc_keys, hot_seat, a.hot_cold_seed, &ctx)?
     } else {
         let mut all: Vec<(&Evaluator, Vec<u8>)> = vec![(&ev, shape0_seats.clone())];
         all.extend(
@@ -3379,7 +3388,7 @@ fn run_numbered(
                 .zip(&more_evs)
                 .map(|(x, e)| (e, x.mapping.clone())),
         );
-        guard::hot_cold_guard_card(&all, &seat_keys, hot_seat, a.hot_cold_seed, &ctx)?
+        guard::hot_cold_guard_card(&all, &hc_keys, hot_seat, a.hot_cold_seed, &ctx)?
     };
     // A consent the template did not need is said, not taken in silence
     // (journey r4 J4 N4).
diff --git a/crates/mr-codec/src/lost.rs b/crates/mr-codec/src/lost.rs
--- a/crates/mr-codec/src/lost.rs
+++ b/crates/mr-codec/src/lost.rs
@@ -315,10 +315,30 @@ impl SeedKey {
     /// seat when `hot`, its hot seat and entry, names this letter as the
     /// parent.
     pub fn fills(&self, card: &Card, hot: Option<&Hot>) -> BTreeSet<u8> {
+        self.fills_when(card, hot, false)
+    }
+
+    /// The seats `--held` counts as held through this seed: those of
+    /// [`Self::fills`] whose fingerprint test a declared `00000000` does not
+    /// decide (it is compared as written, so it keeps a seat apart from a
+    /// real fingerprint): a seat is never counted held on a `00000000`.
+    fn holds(&self, card: &Card, hot: Option<&Hot>) -> BTreeSet<u8> {
+        self.fills_when(card, hot, true)
+    }
+
+    fn fills_when(&self, card: &Card, hot: Option<&Hot>, strict: bool) -> BTreeSet<u8> {
         let fps = &card.card_seats().fingerprints;
+        // A declared `00000000` decides nothing (owner ruling 2026-10-01).
+        let known = |f: Option<Fingerprint>| {
+            if strict {
+                f
+            } else {
+                f.filter(|f| *f != Fingerprint::default())
+            }
+        };
         let mut out: BTreeSet<u8> = BTreeSet::new();
         for (j, l) in card.seat_letters.iter().enumerate() {
-            let fp_ok = match (self.fp, fps.get(j).copied().flatten()) {
+            let fp_ok = match (known(self.fp), known(fps.get(j).copied().flatten())) {
                 (Some(a), Some(b)) => a == b,
                 _ => true,
             };
@@ -441,7 +461,7 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
                         }
                     }
                 } else if let Some(k) = seed_key(pos, SeatRef::Seat(i)) {
-                    out.extend(k.fills(&cards[c], hot[c].as_ref()));
+                    out.extend(k.holds(&cards[c], hot[c].as_ref()));
                 }
             }
             out
@@ -499,9 +519,11 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
                 .any(|it| matches!(it, Item::Signer(_)) && names(it, &key));
             let held = (0..n).any(|c| {
                 let hs = hot[c].map(|h| h.seat);
-                fills[c]
-                    .iter()
-                    .any(|j| Some(*j) != hs && runner[c].contains(j))
+                !copy[c]
+                    && key
+                        .holds(&cards[c], hot[c].as_ref())
+                        .iter()
+                        .any(|j| Some(*j) != hs && runner[c].contains(j))
             });
             SeedAnalysis {
                 key,
@@ -571,7 +593,7 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
                 s.fills[c]
                     .iter()
                     .copied()
-                    .filter(|j| Some(*j) != h.map(|h| h.seat)),
+                    .filter(|j| Some(*j) != h.map(|h| h.seat) && !runner[c].contains(j)),
             );
         }
         if let Some(h) = h {
```

### 2.4 New rows

New file `crates/mr-cli/tests/fj3_zero_fp.rs` (installed in `crates/mr-cli/tests/all.rs`), nine
rows: the report's `lost-or-stolen` row and its control, the hot/cold row (it asserts the refusal
text, not only exit 1, as the report asks), the `child_on_cold_seat` check, s3 M-1's row, and the
four `--destroyed` rows of review r1 C-1 as the architect ruled them (the file as run:
`/scratch/cache/arch-xr-codec-c1/fj3_zero_fp.final.rs`): `fj3_zero_fp_lost_destroyed_other_seed_not_held`
(the review's row: the C-1 card, `--held @0`, shape 1 lost, "then make a successor replacing seats
@3"), `..._other_seed_keep_path` (`two_seat_args`'s shapes, @3 another seed: shape 1 left to its C
path, @3 counted as gone), `..._same_seed_rerun` (the opposite case: one seed B at @0 and @3, @3
declaring `00000000`; `--held @0` counts @3 gone and its line says to add `--held @3`; run so,
nothing is gone) and `..._other_seed_held_none` (`--held none`: both B seats counted gone, each
with its rerun line). The first three pass on the base and are RED on the first FIX (section 4);
the fourth is RED on the base. The
M-1 row needs an `upgrade`-made card, since `create` refuses two seeds of one letter ("seat @1 and
seat @3 are two different seeds with letter C: …"): it uses `m13b_upgrade_vec_shared_letter_bip48`'s
card. It passes on the base and fails under the reviewer's plant P5
(`/scratch/cache/xr-s3/plants/P5-lost-fills-fp-compare.diff`, `fills` ignoring the fingerprint):
"no line \"Not an emergency today. Whoever holds seed C cannot spend any shape alone.\"".

**Block `B-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -98,6 +98,8 @@ mod fj3_lost;
 mod fj3_member;
 #[path = "fj3_pages.rs"]
 mod fj3_pages;
+#[path = "fj3_zero_fp.rs"]
+mod fj3_zero_fp;
 #[path = "fjf_create.rs"]
 mod fjf_create;
 #[path = "fjf_lost.rs"]
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
new file mode 100644
--- /dev/null
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -0,0 +1,323 @@
+//! FIX_xr_codec_refusals item B: a declared `00000000` decides nothing
+//! (owner ruling 2026-10-01, spec §5f *Seats and seeds of an ITEM*): in
+//! `lost-or-stolen`'s seat test and in `create`'s hot/cold guardrail it is
+//! read as no fingerprint.
+
+#[allow(unused_imports)]
+use crate::fj1_common::*;
+#[allow(unused_imports)]
+use crate::fj2_common::*;
+#[allow(unused_imports)]
+use crate::fj3_common::*;
+
+/// One card, seed B (seat @0's seed) filling seats @0 and @3: shape 0
+/// `wsh(multi(2,@0,@1,@2))`, shape 1 `wsh(or_d(pk(@3),and_v(v:pk(@1),
+/// older(52560))))`, seat map B,C,F,B. Seat @3's record is seed B's key at
+/// seat @3's path, its fingerprint written `fp3` (seed B's real one, or
+/// `00000000`, which create warns about and carries, §9 Q38).
+fn two_seat_args(zero_at3: bool, extra: &[&str]) -> Vec<String> {
+    let b = seed('B', 0);
+    let r3 = record_at(&b, 3, 0);
+    let r3 = if zero_at3 { zero_fp(&r3) } else { r3 };
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&[
+            "wsh(multi(2,@0,@1,@2))",
+            "wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))",
+        ]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    // With `00000000` at @3, create reads @0 and @3 as a shared letter and
+    // asks for `B#FINGERPRINT` ("role alice lists letter B, which seats @0,
+    // @3 share with different fingerprints"): alice's role writes it so.
+    let alice = if zero_at3 {
+        format!("alice=creator:B#{},B#00000000", fp(&b))
+    } else {
+        "alice=creator:B".to_owned()
+    };
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.push("--hot-cold-seed".to_owned());
+    a.extend(s(extra));
+    a
+}
+
+/// Control: seat @3 with seed B's real fingerprint. `@0` (seed B) stolen:
+/// shape 1's `pk(@3)` spends with B alone, so the verdict is AT38.
+#[test]
+fn fj3_zero_fp_lost_control_real_fp() {
+    let c = create(&two_seat_args(false, &[]));
+    let o = los_on(&[&c], "@0 --held @1");
+    exit(&o, 0);
+    holds(
+        &out(&o),
+        "EMERGENCY. Whoever holds seed B can spend shape 1 now",
+    );
+}
+
+/// Seat @3 declares `00000000`. `00000000` decides nothing (owner ruling
+/// 2026-10-01: "it identifies no seat and is not compared in `mr`'s
+/// cross-card and history tests"; §5f *Seats and seeds of an ITEM*), so
+/// seed B still fills seat @3 and the verdict is still AT38. Before the
+/// fix `SeedKey::fills` compared `00000000` with seat @0's real
+/// fingerprint, dropped seat @3 from `T_c`, and printed AT39 ("Not an
+/// emergency today. Whoever holds seed B cannot spend any shape alone.").
+#[test]
+fn fj3_zero_fp_lost_not_compared() {
+    // Seat @3's letter is typed (its record carries no fingerprint to check
+    // it by): create asks for `--accept-typed-letter @3`.
+    let c = create(&two_seat_args(true, &["--accept-typed-letter", "@3"]));
+    let o = los_on(&[&c], "@0 --held @1");
+    exit(&o, 0);
+    let t = out(&o);
+    lacks(&t, "Not an emergency today.");
+    holds(&t, "EMERGENCY. Whoever holds seed B can spend shape 1 now");
+}
+
+/// The hot/cold guardrail (`create`, spec §5c; owner ruling 2026-10-01
+/// names "the hot/cold guardrail" among the tests that read `00000000` as
+/// no fingerprint): with seat @3's record written `00000000`, seats @0 and
+/// @3 are still read as one seed (seed B), so the run without
+/// `--hot-cold-seed` is refused as the control (seed B's real fingerprint)
+/// is, exit 1, no card.
+#[test]
+fn fj3_zero_fp_hot_cold_guard() {
+    let strip = |a: Vec<String>| -> Vec<String> {
+        a.into_iter().filter(|w| w != "--hot-cold-seed").collect()
+    };
+    for o in [
+        create_output(&strip(two_seat_args(false, &[]))),
+        create_output(&strip(two_seat_args(
+            true,
+            &["--accept-typed-letter", "@3"],
+        ))),
+    ] {
+        exit(&o, 1);
+        has_line(
+            &err(&o),
+            "mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept",
+        );
+        lacks(&out(&o), "card digest:");
+    }
+}
+
+/// Fixture N's command with seat @2's key replaced by child 24/0 of seed B
+/// (seat @0's seed) at seat @2's path, its record's fingerprint written
+/// `00000000` when `zero`, and seed B given by `--seeds`.
+fn child_at2_args(zero: bool) -> Vec<String> {
+    let b = seed('B', 0);
+    let child = b
+        .bip85_child(mr_codec::header::ChildLength::Words24, 0)
+        .expect("child 24/0");
+    let r2 = record_at(&child, 2, 0);
+    let r2 = if zero { zero_fp(&r2) } else { r2 };
+    let k2 = key('F', 2, 0);
+    let mut a: Vec<String> = n_args(&[])
+        .into_iter()
+        .map(|w| if w == k2 { format!("@2={r2}") } else { w })
+        .collect();
+    a.extend(s(&["--seeds", &words('B', 0)]));
+    if zero {
+        a.extend(s(&["--accept-typed-letter", "@2"]));
+    }
+    a
+}
+
+/// The BIP-85 children rule (`hot::child_on_cold_seat`) with seat @2's
+/// record declaring `00000000`: refused as with the child's real
+/// fingerprint (the key is compared, the `00000000` matches no child).
+#[test]
+fn fj3_zero_fp_child_on_cold_seat() {
+    for zero in [false, true] {
+        let o = create_output(&child_at2_args(zero));
+        exit(&o, 1);
+        holds(
+            &err(&o),
+            "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat",
+        );
+        lacks(&out(&o), "card digest:");
+    }
+}
+
+/// `m13b_upgrade_vec_shared_letter_bip48`'s card (spec §7 `upgrade`, "a
+/// funded wallet whose seeds share a letter"): `wsh(multi(2,@0,@1,@2))`,
+/// seat map A, C, C, seed C1 at seat @1 and seed C2 at seat @2, told apart
+/// by the card's fingerprints.
+fn two_c_card() -> Vec<String> {
+    let mut u = crate::m13b_common::Up::new(crate::m13b_common::MULTI);
+    u.owners = vec![
+        mr_codec::corpus_m10a::SeedSpec::tag(0, crate::m13b_common::TAG),
+        mr_codec::corpus_m10a::SeedSpec::tag(2, "m13b-c1"),
+        mr_codec::corpus_m10a::SeedSpec::tag(2, "m13b-c2"),
+    ];
+    u.paths = crate::m13b_common::Paths::Shared;
+    let fp = |i: u8| u.seed(i).master_fingerprint();
+    u.roles = Some(vec![
+        format!("alice=creator:A,C#{}", fp(1)),
+        format!("bob=cosigner:C#{}", fp(2)),
+    ]);
+    let o = u.run();
+    exit(&o, 0);
+    crate::m13a_common::card_strings(&o)
+}
+
+/// Spec §5f *Seats and seeds of an ITEM*: "where both that card and the
+/// positional card give the two seats fingerprints, the same fingerprint".
+/// Seat @1 (seed C1) stolen: C1 does not fill seat @2 (seed C2), so seat @2
+/// is no compromised seat and the thief holds one seat of a 2-of-3.
+#[test]
+fn fj3_zero_fp_lost_two_seeds_one_letter() {
+    let mut a = two_c_card();
+    a.extend(s(&["@1", "--held", "@0"]));
+    let o = los(&a);
+    exit(&o, 0);
+    let t = out(&o);
+    has_line(
+        &t,
+        "Not an emergency today. Whoever holds seed C cannot spend any shape alone.",
+    );
+    holds(&t, "COMPROMISED SEAT @1 (letter C) ");
+    lacks(&t, "COMPROMISED SEAT @2");
+    holds(&t, "then make a successor replacing seats @1\n");
+    has_line(
+        &t,
+        "seat @2 (letter C): assumed safe, since you did not name it",
+    );
+}
+
+/// Review r1 C-1: seat @3 is a different seed of letter B whose record
+/// declares `00000000`; `--held @0` never holds it, so with its plate and
+/// signer destroyed shape 1 (`multi(2,@1,@3)`) is reported lost.
+#[test]
+fn fj3_zero_fp_lost_destroyed_other_seed_not_held() {
+    let b0 = seed('B', 0);
+    let r3 = zero_fp(&record_at(&seed('B', 3), 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1,@2))", "wsh(multi(2,@1,@3))"]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    let alice = format!("alice=creator:B#{},B#00000000", fp(&b0));
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.extend(s(&["--accept-typed-letter", "@3"]));
+    let c = create(&a);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    lacks(&t, "every shape spends as before");
+    holds(&t, "shape 1: never spendable again: its funds are lost");
+    holds(&t, "then make a successor replacing seats @3\n");
+}
+
+/// Architect C-1 (ii): `two_seat_args`'s shapes with seat @3 a DIFFERENT
+/// seed of letter B (seed('B', 3)) whose record declares `00000000`.
+/// `--held @0` does not hold @3, so with @3's plate and signer destroyed
+/// shape 1 (`pk(@3)` or C after 52560) is left to its C path.
+#[test]
+fn fj3_zero_fp_lost_destroyed_other_seed_keep_path() {
+    let b0 = seed('B', 0);
+    let r3 = zero_fp(&record_at(&seed('B', 3), 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&[
+            "wsh(multi(2,@0,@1,@2))",
+            "wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))",
+        ]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    let alice = format!("alice=creator:B#{},B#00000000", fp(&b0));
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.extend(s(&["--hot-cold-seed", "--accept-typed-letter", "@3"]));
+    let c = create(&a);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    println!("{t}");
+    lacks(&t, "every shape spends as before");
+    holds(&t, "seat @3 (letter B): counted as gone: ");
+    holds(&t, "then make a successor replacing seats @3\n");
+}
+
+/// Architect C-1, the opposite case: ONE seed B at @0 and @3, @3's record
+/// declaring `00000000` (fixture ZB). `--held @0` alone does not hold @3
+/// (a declared `00000000` decides nothing, so it never counts a seat held):
+/// @3 is counted as gone and its line tells the holder to add `--held @3`;
+/// run so, nothing is gone.
+#[test]
+fn fj3_zero_fp_lost_destroyed_same_seed_rerun() {
+    let c = create(&two_seat_args(true, &["--accept-typed-letter", "@3"]));
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    println!("{t}");
+    lacks(&t, "every shape spends as before");
+    holds(
+        &t,
+        "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed",
+    );
+    holds(&t, "runs this again adding `--held @3`, and B is not gone");
+    holds(&t, "you hold seats @0\n");
+    holds(&t, "then make a successor replacing seats @3\n");
+    lacks(&t, "seat @0 (letter B): counted as gone");
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0,@3");
+    exit(&o, 0);
+    let t = out(&o);
+    println!("{t}");
+    holds(&t, "every shape spends as before");
+    lacks(&t, "counted as gone");
+}
+
+/// Architect C-1 (iii): the C-1 card with `--held none`: the undecided
+/// seed of @3 may be @0's, so both B seats are counted gone (worst case),
+/// each with its rerun line.
+#[test]
+fn fj3_zero_fp_lost_destroyed_other_seed_held_none() {
+    let b0 = seed('B', 0);
+    let r3 = zero_fp(&record_at(&seed('B', 3), 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1,@2))", "wsh(multi(2,@1,@3))"]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    let alice = format!("alice=creator:B#{},B#00000000", fp(&b0));
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.extend(s(&["--accept-typed-letter", "@3"]));
+    let c = create(&a);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held none");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "then make a successor replacing seats @0 and @3\n");
+    holds(&t, "seat @0 (letter B): counted as gone: ");
+    holds(&t, "seat @3 (letter B): counted as gone: ");
+}
```

### 2.5 TRACE rows

Nine rows (five, and one for each of the four `--destroyed` rows, each quoting the new §5f clause) after `fj3_compute_same_seed_across_cards` (Phase `XRCR`, section 7).

**Block `B-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -6927,6 +6927,15 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23065 | "When the positional card is an addendum, which carries no bundle list (§5d), its hot seat and hot entry are its own base card's (the base card given whose set id is its `parent_set_id`), else its live base card's, when that card is given" | (plan step V, decision V-D6: AT33 on an addendum) AH with `--card <HN's strings>`, `mk1@0` (no `--held`): exit 2, "mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter D, @2 hot (its device, its own ms1 plate, or its parent seed) and @3 letter G), or `--held none`"; AH alone, the same: the list "@0 letter B, @1 letter D, @2 letter <X0> and @3 letter G" | P | FJ3 | fj3_refuse_at33_addendum | |
 | §5f | L23044 | "at **every member (0, s), s each slot of the shape**" | (codec) `lost::openings` of N's shape 1 for {@1} equals the earliest over `member_key_sets(0, s)` for every s of the shape, and for {@0} is now; for N's shape 0 and {@2} there is none | A | FJ3 | fj3_compute_openings_epoch0 | |
 | §5f | L22880 | "On each card given, that seed **fills** every card seat with the same letter" | S positional with `--card <N's strings>`, `ms1@0 --held @1`: `T` holds @0 on both cards; the sweep order line is "sweep order: shape 1 of card <dS>, shape 1 of card <dN>, shape 0 of card <dS> and shape 0 of card <dN>" (B alone spends each card's shape 1 now and neither shape 0, so the shapes 1 come first, each tie by the card's order); S with `--card N`, `ms1@2 --held @0` (seed H): only S's shape 0 is compromised (N's @2 is F) | A | FJ3 | fj3_compute_same_seed_across_cards | |
+| §5f | L23899 | "a declared `00000000` is no fingerprint here, owner ruling 2026-10-01" | (FIX_xr_codec_refusals B, control) fixture card ZB (shape 0 `wsh(multi(2,@0,@1,@2))`, shape 1 `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat map B,C,F,B, seat @3 seed B's key with seed B's real fingerprint): `lost-or-stolen @0 --held @1`, exit 0, stdout holds "EMERGENCY. Whoever holds seed B can spend shape 1 now" | A | XRCR | fj3_zero_fp_lost_control_real_fp | |
+| §5f | L23899 | "a declared `00000000` is no fingerprint here, owner ruling 2026-10-01" | (FIX_xr_codec_refusals B, s3 I-1) ZB with seat @3's record written `00000000` (`--accept-typed-letter @3`): the same run, exit 0, stdout holds the control's EMERGENCY line and no "Not an emergency today." | A | XRCR | fj3_zero_fp_lost_not_compared | |
+| §5f | L23898 | "that card and the positional card give the two seats fingerprints, the same fingerprint" | (FIX_xr_codec_refusals B, s3 M-1) `upgrade`'s shared-letter card (`m13b_upgrade_vec_shared_letter_bip48`: seat map A, C, C, seeds C1 at @1 and C2 at @2): `lost-or-stolen @1 --held @0`, exit 0, a stdout line exactly "Not an emergency today. Whoever holds seed C cannot spend any shape alone.", "COMPROMISED SEAT @1 (letter C) " and no "COMPROMISED SEAT @2", "then make a successor replacing seats @1" ending its line, a line exactly "seat @2 (letter C): assumed safe, since you did not name it" | A | XRCR | fj3_zero_fp_lost_two_seeds_one_letter | |
+| §5f | L23901 | "it decides nothing, so it never makes a seat held" | (FIX_xr_codec_refusals B, review r1 C-1) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seat @0 seed B and seat @3 a different seed of letter B whose record declares `00000000` (`--accept-typed-letter @3`): `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "shape 1: never spendable again: its funds are lost" and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_not_held | |
+| §5f | L23902 | "for the runner's seats and for whether a seed is held (*Carriers*), a declared `00000000` is compared as written" | (FIX_xr_codec_refusals B, architect C-1 (ii)) fixture card ZB's shapes (shape 0 `wsh(multi(2,@0,@1,@2))`, seat map B,C,F,B) but shape 1 `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat @3 a different seed of letter B declaring `00000000` (`--hot-cold-seed --accept-typed-letter @3`): the same run, exit 0, stdout holds "seat @3 (letter B): counted as gone: " and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_keep_path | |
+| §5f | L23903 | "a seat among the runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1, the opposite case) fixture card ZB (one seed B at @0 and @3, seat @3 declaring `00000000`, `--accept-typed-letter @3`): the same run with `--held @0`: exit 0, stdout holds "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed", "runs this again adding `--held @3`, and B is not gone", "you hold seats @0" and "then make a successor replacing seats @3" each ending its line, no "seat @0 (letter B): counted as gone" and no "every shape spends as before"; with `--held @0,@3`: "every shape spends as before" and no "counted as gone" | A | XRCR | fj3_zero_fp_lost_destroyed_same_seed_rerun | |
+| §5f | L23904 | "runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1 (iii)) the first card of this group (a different seed of letter B at @3 declaring `00000000`) with `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds "then make a successor replacing seats @0 and @3" ending its line and both "seat @0 (letter B): counted as gone: " and "seat @3 (letter B): counted as gone: " | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_held_none | |
+| §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals B, s3-O1) ZB's `create` without `--hot-cold-seed`, seat @3's fingerprint real and then `00000000` (`--accept-typed-letter @3`): each exit 1, a stderr line exactly "mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard | |
+| §5c | L18054 | "or whose xpub at the seat's origin, belongs to a" | (FIX_xr_codec_refusals B, the fold's check of `hot::child_on_cold_seat`) fixture N's `create` with seat @2's key child 24/0 of seed B at @2's path, `--seeds <seed B>`, its record's fingerprint the child's and then `00000000` (`--accept-typed-letter @2`): each exit 1, stderr holds "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat", no "card digest:" | P | XRCR | fj3_zero_fp_child_on_cold_seat | |
 | §5f | L22954 | "On each card given, a `--held` seat stands for its seed" | (review r3 I-2) S positional with `--card <N's strings>`, `ms1@0 --held @2` (S's @2 is H; H fills no seat of N): exit 0; AT48 for N's shape 0 reads "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; no AT48 line for "shape 0 of card <dS>" holds "F" | O | FJ3 | fj3_held_binds_by_seed | |
 | §5f | L23023 | "the hot seat of `c` when `c`'s hot entry names the positional card's hot child" | HN1 (J1's HN1, the `--seeds` run of `fj1_hot_at80_flags_run`: HN's successor with child 24/1) positional with `--card <HN's strings>`, `hot --held @0,@1`: only HN1's shape 1 is compromised; HN's shapes are not (child 24/0 differs) | A | FJ3 | fj3_compute_hot_child_match | |
 | §5f | L23112 | "Not an emergency today. Whoever holds <what> cannot spend any shape alone." | (AT39) N, `ms1@2 --held @0`: stdout holds, in order, "tip = …", AT36, "you hold seats @0", "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.", "sweep order: shape 0" | O | FJ3 | fj3_verdict_at39_no_opening | |
```

## 3. Item C (Important, s1 I-1): the TLV hand-out refusal reads every shape (report FIX-xr-3)

### 3.1 What the holder sees

On a signet path-convention card of two shapes whose later shape keys a seat by its Pubkeys TLV,
`mr address --shape 1` with no `--network` printed a mainnet (`bc1`) address, exit 0: the hand-out
refusal read shape 0's Pubkeys TLV only. So did `address --shape 0`, `member`, `member
--for-spend` and `export` on that card (each exit 0, measured: rows 22-25). After the fix every
shape's TLV is read, so on that card every one of them with no `--network` is refused, exit 1,
nothing on stdout: "this card keys seats @2 by xpub, and neither the card nor its xpubs record a
network: rerun with the network its kit notes name (`--network main`, `--network signet`,
`--network testnet` or `--network regtest`)". The refusal is per card (report §4). With `--network
signet` the card is handed out as before (`tb1`). The funds a `bc1` address received were still
spendable (report R-G2: Important).

### 3.2 Spec delta

None. §7 `--network` (L26942-26956) already says a hand-out (`address`, or `member` without
`--for-spend`), a `member --for-spend` or an `export` "that fills a seat from the Pubkeys TLV is
refused on a card with the path-convention flag".

### 3.3 Code delta

`network::check_tlv_handout` (`crates/mr-codec/src/network.rs:146-163`): the reviewer's patch
(`/scratch/cache/xr-s1/fix/I-1.diff`): every shape's Pubkeys TLV, each entry's local `@j` named by
its card seat.

**Block `C-code`** (`git apply`):

```diff
diff --git a/crates/mr-codec/src/network.rs b/crates/mr-codec/src/network.rs
--- a/crates/mr-codec/src/network.rs
+++ b/crates/mr-codec/src/network.rs
@@ -147,13 +147,20 @@ pub fn check_tlv_handout(card: &crate::card::Card, given: bool) -> Result<(), Er
     if given || !card.header.path_convention {
         return Ok(());
     }
-    let d = card.descriptor();
-    let mut seats: Vec<u8> = d
-        .tlv
-        .pubkeys
-        .as_ref()
-        .map(|p| p.iter().map(|(i, _)| *i).filter(|&i| i < d.n).collect())
-        .unwrap_or_default();
+    // Every shape's Pubkeys TLV (spec §3 *Shapes*: each shape carries its
+    // own), each entry's local `@j` named by its card seat.
+    let mut seats: Vec<u8> = Vec::new();
+    for k in 0..card.shape_count() {
+        let shape = card.shape(k)?;
+        let (d, map) = (shape.descriptor(), shape.seats());
+        if let Some(p) = d.tlv.pubkeys.as_ref() {
+            seats.extend(
+                p.iter()
+                    .filter(|(j, _)| *j < d.n)
+                    .filter_map(|(j, _)| map.get(usize::from(*j)).copied()),
+            );
+        }
+    }
     seats.sort_unstable();
     seats.dedup();
     if seats.is_empty() {
```

### 3.4 New rows

New files `crates/mr-codec/tests/pr35_tlv_shapes.rs` (the report's library row) and
`crates/mr-cli/tests/pr35_tlv_shapes.rs` (the report's CLI refusal row and its `--network signet
--accept-tip` control, and four rows of mine: the per-card ruling's `address --shape 0`, and
`member`, `member --for-spend` and `export`, which the spec sentence names and which call the one
function the fix changes; each of the four is RED on the base, exit 0), each installed in its
crate's `tests/all.rs`.

**Block `C-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -282,6 +282,8 @@ mod pr32_guard_horizon;
 mod pr34_journeys_r4;
 #[path = "pr35_purpose_number.rs"]
 mod pr35_purpose_number;
+#[path = "pr35_tlv_shapes.rs"]
+mod pr35_tlv_shapes;
 #[path = "pr37_build_readings.rs"]
 mod pr37_build_readings;
 #[path = "pr38_kit_notes.rs"]
diff --git a/crates/mr-cli/tests/pr35_tlv_shapes.rs b/crates/mr-cli/tests/pr35_tlv_shapes.rs
new file mode 100644
--- /dev/null
+++ b/crates/mr-cli/tests/pr35_tlv_shapes.rs
@@ -0,0 +1,193 @@
+//! FIX_xr_codec_refusals item C: the TLV hand-out refusal (spec §7
+//! `--network`, "a seat from the Pubkeys TLV … on a card with the
+//! path-convention flag") reads every shape's Pubkeys TLV, not shape 0's
+//! alone. Signet test seeds `SeedSpec::tag(0..3, "owner")`.
+use crate::m11_common::*;
+use md_codec::Descriptor;
+use mr_codec::corpus_m6 as c6;
+use mr_codec::corpus_m10a::SeedSpec;
+use mr_codec::eval::EpochAxis;
+use mr_codec::header::{Header, SeatMap, ShapeHeader, SlotTable};
+use mr_codec::rows::Preset;
+use mr_codec::{Network, card, chunked};
+
+const N: Network = Network::Signet;
+const J1: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))";
+const WAIT: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(4320))))";
+
+fn units(d: &Descriptor) -> u8 {
+    mr_codec::walk::unit_walk(d).unwrap().units.len() as u8
+}
+
+/// Signet convention card of two shapes: shape 0 on @0,@1 (no Pubkeys TLV),
+/// shape 1 on @0,@2 with card seat @2 keyed by shape 1's Pubkeys TLV.
+fn card_and_seeds() -> (Vec<String>, Vec<SeedSpec>) {
+    let h = std::thread::Builder::new()
+        .stack_size(mr_codec::par::STACK_BYTES)
+        .spawn(|| {
+            let specs: Vec<SeedSpec> = (0u8..3).map(|l| SeedSpec::tag(l, "owner")).collect();
+            let seeds: Vec<_> = specs.iter().map(|s| s.seed().unwrap()).collect();
+            let fp = |s: usize| seeds[s].master_fingerprint().to_bytes();
+            let shape = |local: &str, seats: &[u8], keyed: Option<u8>| -> Descriptor {
+                let mut d = c6::keyless(local);
+                d.tlv.fingerprints = Some(
+                    seats
+                        .iter()
+                        .enumerate()
+                        .map(|(j, &s)| (j as u8, fp(usize::from(s))))
+                        .collect(),
+                );
+                d = card::with_convention_seat_paths(&d, seats, None, N).unwrap();
+                if let Some(j) = keyed {
+                    let s = seats[usize::from(j)];
+                    let path =
+                        mr_codec::hot::derivation_path(&card::convention_path(s, 0, N).unwrap());
+                    let x = seeds[usize::from(s)].xpub_at(&path, N).unwrap();
+                    let mut b = [0u8; 65];
+                    b[..32].copy_from_slice(x.chain_code.as_bytes());
+                    b[32..].copy_from_slice(&x.public_key.serialize());
+                    d.tlv.pubkeys = Some(vec![(j, b)]);
+                }
+                d
+            };
+            let d0 = shape(J1, &[0, 1], None);
+            let d1 = shape(WAIT, &[0, 2], Some(1));
+            let hd = Header {
+                axis: EpochAxis::none(),
+                horizon: None,
+                units: units(&d0),
+                slots: 1,
+                table: SlotTable::Preset(Preset::None.id()),
+                own_wallet: None,
+                seat_map: SeatMap::Identity,
+                bundle: None,
+                path_convention: true,
+                rounds: None,
+                more_shapes: vec![ShapeHeader {
+                    axis: EpochAxis::none(),
+                    units: units(&d1),
+                    slots: 1,
+                    table: SlotTable::Preset(Preset::None.id()),
+                    own_wallet: None,
+                    n: d1.n,
+                    mapping: vec![0, 2],
+                }],
+                room: 0,
+                link: None,
+                shape0_mapping: None,
+            };
+            (
+                chunked::encode_card_shapes(&hd, &[d0, d1], N).unwrap(),
+                specs,
+            )
+        })
+        .unwrap();
+    h.join().unwrap()
+}
+
+fn addr(card: &[String], seeds: &[SeedSpec], shape: &str, rest: &[&str]) -> std::process::Output {
+    let s = seeds_arg(&[&seeds[0], &seeds[1]]);
+    let mut a = vec![
+        "--shape",
+        shape,
+        "--epoch",
+        "0",
+        "--slot",
+        "0",
+        "--index",
+        "0",
+        "--height",
+        "900000",
+        "--time",
+        "1749571767",
+        "--seeds",
+        &s,
+    ];
+    a.extend_from_slice(rest);
+    mr(&args("address", card, &a))
+}
+
+/// Shape 1's seat @2, keyed by shape 1's Pubkeys TLV, with no `--network`:
+/// refused, exit 1, nothing on stdout.
+#[test]
+fn pr35_tlv_handout_later_shape_address_refused() {
+    let (card, seeds) = card_and_seeds();
+    let o = addr(&card, &seeds, "1", &[]);
+    code(&o, 1);
+    assert_eq!(out(&o), "");
+    has(
+        &o,
+        "this card keys seats @2 by xpub, and neither the card nor its xpubs record a network: rerun with the network its kit notes name (`--network main`, `--network signet`, `--network testnet` or `--network regtest`)",
+    );
+}
+
+/// Control: with `--network signet` the same card's shape 1 is handed out
+/// (a `tb1` address), exit 0.
+#[test]
+fn pr35_tlv_handout_later_shape_signet_handed_out() {
+    let (card, seeds) = card_and_seeds();
+    let o = addr(&card, &seeds, "1", &["--network", "signet", "--accept-tip"]);
+    code(&o, 0);
+    has(&o, "tb1");
+}
+
+/// `mr <verb>` on `card` with seeds A and B, the tip, no `--network`, and
+/// `rest`.
+fn verb_run(
+    verb: &str,
+    card: &[String],
+    seeds: &[SeedSpec],
+    rest: &[&str],
+) -> std::process::Output {
+    let s = seeds_arg(&[&seeds[0], &seeds[1]]);
+    let mut a = vec!["--height", "900000", "--time", "1749571767", "--seeds", &s];
+    a.extend_from_slice(rest);
+    mr(&args(verb, card, &a))
+}
+
+/// Asserts `mr <verb>` on the two-shape card with `rest` and no `--network`
+/// is refused with the TLV hand-out text naming seat @2, exit 1, nothing on
+/// stdout.
+fn refused(verb: &str, rest: &[&str]) {
+    let (card, seeds) = card_and_seeds();
+    let o = verb_run(verb, &card, &seeds, rest);
+    code(&o, 1);
+    assert_eq!(out(&o), "");
+    has(
+        &o,
+        "this card keys seats @2 by xpub, and neither the card nor its xpubs record a network: rerun with the network its kit notes name (`--network main`, `--network signet`, `--network testnet` or `--network regtest`)",
+    );
+}
+
+/// The refusal is per card (spec §7 `--network`, "on a card"): `address
+/// --shape 0` on the same card is refused too.
+#[test]
+fn pr35_tlv_handout_later_shape_shape0_refused() {
+    refused(
+        "address",
+        &[
+            "--shape", "0", "--epoch", "0", "--slot", "0", "--index", "0",
+        ],
+    );
+}
+
+/// `member` without `--for-spend` on the same card, no `--network`: refused.
+#[test]
+fn pr35_tlv_handout_later_shape_member_refused() {
+    refused("member", &["--shape", "1", "--epoch", "0", "--slot", "0"]);
+}
+
+/// `member --for-spend` on the same card, no `--network`: refused.
+#[test]
+fn pr35_tlv_handout_later_shape_for_spend_refused() {
+    refused(
+        "member",
+        &["--shape", "1", "--epoch", "0", "--slot", "0", "--for-spend"],
+    );
+}
+
+/// `export` on the same card, no `--network`: refused.
+#[test]
+fn pr35_tlv_handout_later_shape_export_refused() {
+    refused("export", &[]);
+}
diff --git a/crates/mr-codec/tests/all.rs b/crates/mr-codec/tests/all.rs
--- a/crates/mr-codec/tests/all.rs
+++ b/crates/mr-codec/tests/all.rs
@@ -148,6 +148,8 @@ mod pr32_guard_horizon;
 mod pr34_passphrase_texts;
 #[path = "pr35_purpose_number.rs"]
 mod pr35_purpose_number;
+#[path = "pr35_tlv_shapes.rs"]
+mod pr35_tlv_shapes;
 #[path = "pr37_seatkey.rs"]
 mod pr37_seatkey;
 #[path = "pr39_cheapest_form.rs"]
diff --git a/crates/mr-codec/tests/pr35_tlv_shapes.rs b/crates/mr-codec/tests/pr35_tlv_shapes.rs
new file mode 100644
--- /dev/null
+++ b/crates/mr-codec/tests/pr35_tlv_shapes.rs
@@ -0,0 +1,88 @@
+//! FIX_xr_codec_refusals item C: `network::check_tlv_handout` reads every
+//! shape's Pubkeys TLV (spec §7 `--network`; spec §3 *Shapes*: each shape
+//! carries its own), each entry's local `@j` named by its card seat.
+
+use md_codec::Descriptor;
+use mr_codec::card::{self, Card};
+use mr_codec::chunked;
+use mr_codec::corpus_m6 as c6;
+use mr_codec::eval::EpochAxis;
+use mr_codec::header::{Header, SeatMap, ShapeHeader, SlotTable};
+use mr_codec::rows::Preset;
+use mr_codec::{Error, Network};
+
+const T: Network = Network::Signet;
+const J1: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))";
+const WAIT: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(4320))))";
+
+fn units(d: &Descriptor) -> u8 {
+    mr_codec::walk::unit_walk(d).expect("walk").units.len() as u8
+}
+
+/// `local` keyless at card seats `seats`, with Pubkeys TLV entries `keyed`
+/// (local seat, chain code ‖ key).
+fn shape_d(local: &str, seats: &[u8], keyed: &[(u8, [u8; 65])]) -> Descriptor {
+    let mut d = c6::keyless(local);
+    if !keyed.is_empty() {
+        d.tlv.pubkeys = Some(keyed.to_vec());
+    }
+    card::with_convention_seat_paths(&d, seats, None, T).expect("seat paths")
+}
+
+fn shape_h(d: &Descriptor, mapping: &[u8]) -> ShapeHeader {
+    ShapeHeader {
+        axis: EpochAxis::none(),
+        units: units(d),
+        slots: 1,
+        table: SlotTable::Preset(Preset::None.id()),
+        own_wallet: None,
+        n: d.n,
+        mapping: mapping.to_vec(),
+    }
+}
+
+/// A signet path-convention card of two shapes: shape 0 on card seats @0,
+/// @1 with no Pubkeys TLV; shape 1 on card seats @0, @2, its seat @2 (used
+/// by shape 1 alone) keyed by its Pubkeys TLV.
+fn two_shape_card() -> Card {
+    let key = c6::keyed(J1).tlv.pubkeys.expect("keyed")[0].1;
+    let d0 = shape_d(J1, &[0, 1], &[]);
+    let d1 = shape_d(WAIT, &[0, 2], &[(1, key)]);
+    let h = Header {
+        axis: EpochAxis::none(),
+        horizon: None,
+        units: units(&d0),
+        slots: 1,
+        table: SlotTable::Preset(Preset::None.id()),
+        own_wallet: None,
+        seat_map: SeatMap::Identity,
+        bundle: None,
+        path_convention: true,
+        rounds: None,
+        more_shapes: vec![shape_h(&d1, &[0, 2])],
+        room: 0,
+        link: None,
+        shape0_mapping: None,
+    };
+    let strings = chunked::encode_card_shapes(&h, &[d0, d1], T).expect("the card writes");
+    chunked::decode_strings(&strings, T).expect("the card decodes")
+}
+
+/// Spec §7 `--network` (L26942-26954): a hand-out "that fills a seat from
+/// the Pubkeys TLV is refused on a card with the path-convention flag,
+/// whatever its keys, when `--network` was not given". Shape 1's seat @2
+/// is filled from its TLV entry, so the card must be refused.
+#[test]
+fn pr35_tlv_handout_later_shape_refused() {
+    let card = two_shape_card();
+    assert!(card.header.path_convention);
+    assert!(
+        card.shape(1).unwrap().descriptor().tlv.pubkeys.is_some(),
+        "shape 1 keys card seat @2 by its Pubkeys TLV"
+    );
+    let r = mr_codec::network::check_tlv_handout(&card, false);
+    assert!(
+        matches!(r, Err(Error::TlvHandoutNetworkNotGiven { ref seats }) if seats == &vec![2]),
+        "a TLV-keyed seat of shape 1 must be refused with no --network: got {r:?}"
+    );
+}
```

### 3.5 TRACE rows

Seven rows after `pr35_tlv_handout_vec_fully_keyed_signet_handed_out` (Phase `XRCR`, section 7),
row 20's line in `scripts/trace-runs-rows.txt` (section 7), and the correction of that last
existing row's sentence "`member --for-spend` with no `--network` is not refused by the rule"
(review r1 M-3: the test's own doc and spec PR 39 say it is refused, and the new row 24 below
says so): it now reads "`member --for-spend` with `--network signet` is handed out (with no
`--network` it is refused, `pr39_member_for_spend_tlv_no_network_refused`)".

**Block `C-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -11316,7 +11316,14 @@ the upgrade harness's `Paths` variants).
 | §9 Q35 | L3643 | "(4) the error texts' example paths at 270028" | (spec PR 35) the off-path, wrong-network-plate and convention texts name `m/270028'/…`, never 499' | O | M6 | pr35_error_text_paths_270028 |  |
 | §7 | L10352 | "or `member` without `--for-spend`) that fills a seat from the Pubkeys" | (spec PR 35 vector) a fully keyed signet convention card: `address` and `member` with no `--network` refused, exit 1, "this card keys seats @0, @1 by xpub, and neither the card nor its xpubs record a network: …" | P | M11 | pr35_tlv_handout_vec_fully_keyed_refused |  |
 | §7 | L10352 | "or `member` without `--for-spend`) that fills a seat from the Pubkeys" | (spec PR 35 vector) one seat keyed by the TLV, one by a seed: refused naming "@0" | P | M11 | pr35_tlv_handout_vec_partly_keyed_refused |  |
-| §7 | L10352 | "or `member` without `--for-spend`) that fills a seat from the Pubkeys" | (spec PR 35 vector) with `--network signet` handed out (tb1); `member --for-spend` with no `--network` is not refused by the rule | P | M11 | pr35_tlv_handout_vec_fully_keyed_signet_handed_out |  |
+| §7 | L10352 | "or `member` without `--for-spend`) that fills a seat from the Pubkeys" | (spec PR 35 vector) with `--network signet` handed out (tb1); `member --for-spend` with `--network signet` is handed out (with no `--network` it is refused, `pr39_member_for_spend_tlv_no_network_refused`) | P | M11 | pr35_tlv_handout_vec_fully_keyed_signet_handed_out |  |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C, s1 I-1, library) a signet path-convention card of two shapes, shape 0 on card seats @0, @1 with no Pubkeys TLV, shape 1 on @0, @2 with card seat @2 keyed by shape 1's Pubkeys TLV: `network::check_tlv_handout(card, false)` is `TlvHandoutNetworkNotGiven { seats: [2] }` | P | XRCR | pr35_tlv_handout_later_shape_refused | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C, s1 I-1) that card (with Fingerprints): `address --shape 1` at (0, 0) with seeds A and B and no `--network`: exit 1, stdout empty, output holds "this card keys seats @2 by xpub, and neither the card nor its xpubs record a network: rerun with the network its kit notes name (`--network main`, `--network signet`, `--network testnet` or `--network regtest`)" (before the fix: exit 0, a `bc1` address) | P | XRCR | pr35_tlv_handout_later_shape_address_refused | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C, control) the same with `--network signet --accept-tip`: exit 0, output holds "tb1" | P | XRCR | pr35_tlv_handout_later_shape_signet_handed_out | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C, per card) the two-shape card: `address --shape 0` at (0, 0), seeds A and B, no `--network`: exit 1, stdout empty, output holds row `pr35_tlv_handout_later_shape_address_refused`'s text (before the fix: exit 0) | P | XRCR | pr35_tlv_handout_later_shape_shape0_refused | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C) the same card: `member --shape 1` at (0, 0), seeds A and B, no `--network`: exit 1, stdout empty, the same text (before the fix: exit 0) | P | XRCR | pr35_tlv_handout_later_shape_member_refused | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C) the same card: `member --shape 1 --for-spend` at (0, 0), seeds A and B, no `--network`: exit 1, stdout empty, the same text (before the fix: exit 0) | P | XRCR | pr35_tlv_handout_later_shape_for_spend_refused | |
+| §7 | L26954 | "a seat from the Pubkeys TLV is refused on a card with the path-convention flag" | (FIX_xr_codec_refusals C) the same card: `export`, seeds A and B, the tip, no `--network`: exit 1, stdout empty, the same text (before the fix: exit 0) | P | XRCR | pr35_tlv_handout_later_shape_export_refused | |
 | §7 | L10359 | "with explicit paths is not refused" | (spec PR 35 vector) a testnet card with explicit paths and a TLV seat: warned (coin type 1') and handed out on mainnet (bc1) | W | M11 | pr35_tlv_handout_vec_explicit_paths_warned |  |
 | §7 | L10330 | "a card read with no `--network` is a mainnet read" | (spec PR 35) `decode` with no `--network` exits 0 for a main and a signet card, no "no --network given" | P | M11 | pr35_read_no_network_is_mainnet |  |
 | §7 | L10329 | "change to `main`, status). `create` and `upgrade` mint mainnet cards" | (spec PR 35) `create --network main` mints at `m/270028'/0'/k'`; with `--network` left out the same card | P | M13a | pr35_create_mainnet_mints |  |
diff --git a/scripts/trace-runs-rows.txt b/scripts/trace-runs-rows.txt
--- a/scripts/trace-runs-rows.txt
+++ b/scripts/trace-runs-rows.txt
@@ -971,3 +971,5 @@
 ["w14s3_child_no_card_every_letter", "printed"]
 ["fj3_member_md1_command_of_a_later_shape_seats_its_own_card_seats", "printed"]
 ["fj3_member_forspend_recipe_command_runs_as_printed_on_a_chain_run", "printed"]
+# FIX_xr_codec_refusals C: the TLV hand-out refusal names `--network` values, not a command mr prints.
+["pr35_tlv_handout_later_shape_address_refused", "not printed"]
```

## 4. RED rows

Every row is one test, run by the printed command alone (it matches exactly one test). "On the
base" is the base code with the three tests blocks applied (A-tests, B-tests, C-tests); a FAIL
row's output then holds the text given, which is the stated reason. "With the FIX" is every block
applied: every row passes. `bash scripts/xr-codec-refusals-fix-gate.sh red green` runs this table
as printed.

| # | Item | Row (test) | Command | On the base | Base output holds | With the FIX |
|---|---|---|---|---|---|---|
| 1 | A | `m10a_kit_fp_spelling_control_bare` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_control_bare$/)'` | PASS | — | PASS |
| 2 | A | `m10a_kit_fp_spelling_heir_every_seat_refused` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_heir_every_seat_refused$/)'` | FAIL | `H#77000003"] accepted` | PASS |
| 3 | A | `m10a_kit_fp_spelling_held` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_held$/)'` | FAIL | `left: {}` | PASS |
| 4 | A | `m10a_kit_fp_spelling_creator_seat_listed` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_creator_seat_listed$/)'` | FAIL | `no kit holds seed B: add it to the role that keeps it` | PASS |
| 5 | A | `m10a_kit_fp_spelling_wrong_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_wrong_fp_refused$/)'` | PASS | — | PASS |
| 6 | A | `fj1_kits_fp_spelling_control_bare` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_control_bare$/)'` | PASS | — | PASS |
| 7 | A | `fj1_kits_fp_spelling_heir_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_heir_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 8 | A | `m10a_kit_fp_spelling_wrong_fp_held_entry_refused` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_wrong_fp_held_entry_refused$/)'` | FAIL | `H#deadbeef"] accepted` | PASS |
| 9 | A | `fj1_kits_fp_spelling_addendum_wrong_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_addendum_wrong_fp_refused$/)'` | FAIL | `no "role alice lists seed B#deadbeef, which no seat of this card uses" in` | PASS |
| 10 | B | `fj3_zero_fp_lost_control_real_fp` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_control_real_fp$/)'` | PASS | — | PASS |
| 11 | B | `fj3_zero_fp_lost_not_compared` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_not_compared$/)'` | FAIL | `"Not an emergency today." found in` | PASS |
| 12 | B | `fj3_zero_fp_lost_two_seeds_one_letter` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_two_seeds_one_letter$/)'` | PASS | — | PASS |
| 13 | B | `fj3_zero_fp_hot_cold_guard` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_hot_cold_guard$/)'` | FAIL | `left: Some(0)` | PASS |
| 14 | B | `fj3_zero_fp_child_on_cold_seat` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_child_on_cold_seat$/)'` | PASS | — | PASS |
| 15 | B | `fj3_zero_fp_lost_destroyed_other_seed_not_held` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_destroyed_other_seed_not_held$/)'` | PASS | — | PASS |
| 16 | B | `fj3_zero_fp_lost_destroyed_other_seed_keep_path` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_destroyed_other_seed_keep_path$/)'` | PASS | — | PASS |
| 17 | B | `fj3_zero_fp_lost_destroyed_same_seed_rerun` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_destroyed_same_seed_rerun$/)'` | PASS | — | PASS |
| 18 | B | `fj3_zero_fp_lost_destroyed_other_seed_held_none` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_destroyed_other_seed_held_none$/)'` | FAIL | `no "then make a successor replacing seats @0 and @3\n" in:` | PASS |
| 19 | C | `pr35_tlv_handout_later_shape_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_refused$/)'` | FAIL | `must be refused with no --network: got Ok(())` | PASS |
| 20 | C | `pr35_tlv_handout_later_shape_address_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_address_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 21 | C | `pr35_tlv_handout_later_shape_signet_handed_out` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_signet_handed_out$/)'` | PASS | — | PASS |
| 22 | C | `pr35_tlv_handout_later_shape_shape0_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_shape0_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 23 | C | `pr35_tlv_handout_later_shape_member_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_member_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 24 | C | `pr35_tlv_handout_later_shape_for_spend_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_for_spend_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 25 | C | `pr35_tlv_handout_later_shape_export_refused` | `cargo nextest run --locked --workspace -E 'test(/::pr35_tlv_handout_later_shape_export_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 26 | A | `m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused` | `cargo nextest run --locked --workspace -E 'test(/::m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused$/)'` | FAIL | `H#deadbeef"] accepted` | PASS |
| 27 | D | `fj3_zero_fp_lost_both_zero_other_seed_not_held` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_both_zero_other_seed_not_held$/)'` | FAIL | `no "shape 1: never spendable again: its funds are lost" in:` | PASS |
| 28 | D | `fj3_zero_fp_lost_both_zero_other_seed_not_held_rev` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_both_zero_other_seed_not_held_rev$/)'` | FAIL | `no "then make a successor replacing seats @0\n" in:` | PASS |
| 29 | D | `fj3_zero_fp_lost_both_zero_same_seed_rerun` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_both_zero_same_seed_rerun$/)'` | FAIL | `no "seat @3 (letter B): counted as gone: " in:` | PASS |
| 30 | D | `fj1_kits_fp_spelling_addendum_hot_parent_bare` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_addendum_hot_parent_bare$/)'` | PASS | — | PASS |
| 31 | D | `fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 32 | D | `fj1_kits_fp_spelling_addendum_hot_parent_right_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_addendum_hot_parent_right_fp_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 33 | D | `fj1_kits_fp_spelling_bundle_letter_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_bundle_letter_fp_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 34 | D | `fj1_kits_fp_spelling_held_letter_fp_refused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_held_letter_fp_refused$/)'` | FAIL | `left: Some(0)` | PASS |
| 35 | D | `fj3_zero_fp_lost_gone_line_names_seat` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_gone_line_names_seat$/)'` | FAIL | `no "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B` | PASS |
| 36 | D | `fj3_zero_fp_lost_gone_line_letter_form` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_gone_line_letter_form$/)'` | PASS | — | PASS |
| 37 | E | `fj3_zero_fp_hot_cold_guard_one_shape` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_hot_cold_guard_one_shape$/)'` | FAIL | `left: Some(0)` | PASS |
| 38 | E | `fj3_zero_fp_two_zeros_two_letters` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_two_zeros_two_letters$/)'` | FAIL | `mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @1` | PASS |
| 39 | G | `fj1_kits_fp_spelling_unused_letter_fp_refused_as_unused` | `cargo nextest run --locked --workspace -E 'test(/::fj1_kits_fp_spelling_unused_letter_fp_refused_as_unused$/)'` | PASS | — | PASS |
| 40 | G | `fj3_zero_fp_lost_both_zero_other_card_not_held` | `cargo nextest run --locked --workspace -E 'test(/::fj3_zero_fp_lost_both_zero_other_card_not_held$/)'` | FAIL | `no "then make a successor replacing seats @0 and @3\n" in:` | PASS |

Totals on the base for rows 1-26: 16 FAIL, 10 PASS; rows 27-38 (section 11) add 10 FAIL (27-29, 31-35, 37, 38) and 2 PASS (30, 36); rows 39-40 (section 11.9) add 1 FAIL (40) and 1 PASS (39), 27 FAIL and 13 PASS in all. The report's expectations hold: item A's codec rows 1-5
are the report's "4 tests run: 1 passed, 3 failed" plus the wrong-fingerprint row 5, which passes
on the base too; item A's CLI row 7 fails on exit 0; item C's report rows 19-21 are its "3 tests
run: 1 passed, 2 failed".

What each RED row's failure is: rows 2 and 3 accept a role the heir refusal or the kit must read
(bob's kit holds `{}` for `H#77000003`); row 4 refuses the creator's `B#bb000002` with "no kit
holds seed B"; row 7's `create` exits 0 and mints a card; row 11 prints "Not an emergency today.";
row 13's `00000000` card is minted, exit 0; rows 8 and 26 accept `bob=heir:H#deadbeef` beside a `held`
entry and beside a letter entry (`H:84:0`) respectively, and row 9 refuses alice's `B#deadbeef` on the addendum with "no kit holds seed B" in place of
the wrong-fingerprint text; row 18 (`--held none`, the C-1 card) names only seat
@3 in its successor, where the fix names both B seats (@3's undecided seed may be @0's); row 19's
`check_tlv_handout` returns `Ok(())`; rows 20 and 22-25 exit 0 (a mainnet address of shape 1 and of
shape 0, a member, a spending member, an export, each from a signet card with no `--network`).

Rows 15, 16, 17 and 39 pass on the base by design: the base reports the funds lost (or the path
kept, or refuses the unused letter as unused) and the rows guard that. They are RED on the state of this FIX that would break it, so each
is a regression row, not a decoration (measured in a scratch copy, with the document's other
blocks applied; the gate's `red` stage runs the base only). Rows 8 and 9 are RED on the base and
stay RED with `lists` changed and the `used` check as it was:

| Row | State of the tree (the document's other blocks applied) | Output holds |
|---|---|---|
| 8 `m10a_kit_fp_spelling_wrong_fp_held_entry_refused` | block A-code's `lists` change alone, the `used` check as on the base (the first FIX) | `H#deadbeef"] accepted` |
| 9 `fj1_kits_fp_spelling_addendum_wrong_fp_refused` | the same | `left: Some(0)` (exit 0, a card minted) |
| 15 `fj3_zero_fp_lost_destroyed_other_seed_not_held` | block B-code's `lost.rs` as first written (`fills` ignores `00000000` in `--held` too) | `"every shape spends as before" found in:` |
| 16 `fj3_zero_fp_lost_destroyed_other_seed_keep_path` | the same | `"every shape spends as before" found in:` |
| 17 `fj3_zero_fp_lost_destroyed_same_seed_rerun` | the same | `"every shape spends as before" found in:` |
| 39 `fj1_kits_fp_spelling_unused_letter_fp_refused_as_unused` | the build head before block G-code (499b6fff: blocks A-spec to F-followups, the c3 Q2 refusal on every letter that fills no cold seat) | `no "role alice lists seed D#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, F" in:` |
| 40 `fj3_zero_fp_lost_both_zero_other_card_not_held` | every block, with the reviewer's plant P2 in `lost.rs` (`holds`: `(positional || !positional) &&` for `positional &&`); on the base it fails too (the base prints "every shape spends as before") | `no "then make a successor replacing seats @0 and @3\n" in:` |

The architect's three plants, each a one-line change to the final `lost.rs`: 3 of the 9 `fj3_zero_fp`
rows fail (15, 16, 17), the other six pass:

| Plant | Rows red | Output holds |
|---|---|---|
| the `gone` filter without `&& !runner[c].contains(j)` | 15, 16, 17 | `no "then make a successor replacing seats @3\n" in:` |
| a seed's `held` calling `fills` for `holds` | 15, 16, 17 | `"every shape spends as before" found in:` |
| `runner` calling `fills` for `holds` | 15, 16, 17 | `"every shape spends as before" found in:` |

The three plants the architect names (a `lost.rs` of the final result with one change each: the
`gone` filter without `&& !runner[c].contains(j)`; `held` calling `fills` for `holds`; `runner`
calling `fills` for `holds`) each turn the same three rows red (15, 16, 17) and leave the other
six `fj3_zero_fp` rows green (measured below).

Measured by the gate at this document's commit (`red` and `green` stages):

~~~text
ok   red row  1 A m10a_kit_fp_spelling_control_bare: PASS (want PASS)
ok   red row  2 A m10a_kit_fp_spelling_heir_every_seat_refused: FAIL (want FAIL)
ok   red row  3 A m10a_kit_fp_spelling_held: FAIL (want FAIL)
ok   red row  4 A m10a_kit_fp_spelling_creator_seat_listed: FAIL (want FAIL)
ok   red row  5 A m10a_kit_fp_spelling_wrong_fp_refused: PASS (want PASS)
ok   red row  6 A fj1_kits_fp_spelling_control_bare: PASS (want PASS)
ok   red row  7 A fj1_kits_fp_spelling_heir_refused: FAIL (want FAIL)
ok   red row  8 A m10a_kit_fp_spelling_wrong_fp_held_entry_refused: FAIL (want FAIL)
ok   red row  9 A fj1_kits_fp_spelling_addendum_wrong_fp_refused: FAIL (want FAIL)
ok   red row 10 B fj3_zero_fp_lost_control_real_fp: PASS (want PASS)
ok   red row 11 B fj3_zero_fp_lost_not_compared: FAIL (want FAIL)
ok   red row 12 B fj3_zero_fp_lost_two_seeds_one_letter: PASS (want PASS)
ok   red row 13 B fj3_zero_fp_hot_cold_guard: FAIL (want FAIL)
ok   red row 14 B fj3_zero_fp_child_on_cold_seat: PASS (want PASS)
ok   red row 15 B fj3_zero_fp_lost_destroyed_other_seed_not_held: PASS (want PASS)
ok   red row 16 B fj3_zero_fp_lost_destroyed_other_seed_keep_path: PASS (want PASS)
ok   red row 17 B fj3_zero_fp_lost_destroyed_same_seed_rerun: PASS (want PASS)
ok   red row 18 B fj3_zero_fp_lost_destroyed_other_seed_held_none: FAIL (want FAIL)
ok   red row 19 C pr35_tlv_handout_later_shape_refused: FAIL (want FAIL)
ok   red row 20 C pr35_tlv_handout_later_shape_address_refused: FAIL (want FAIL)
ok   red row 21 C pr35_tlv_handout_later_shape_signet_handed_out: PASS (want PASS)
ok   red row 22 C pr35_tlv_handout_later_shape_shape0_refused: FAIL (want FAIL)
ok   red row 23 C pr35_tlv_handout_later_shape_member_refused: FAIL (want FAIL)
ok   red row 24 C pr35_tlv_handout_later_shape_for_spend_refused: FAIL (want FAIL)
ok   red row 25 C pr35_tlv_handout_later_shape_export_refused: FAIL (want FAIL)
ok   red row 26 A m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused: FAIL (want FAIL)
ok   green row  1 A m10a_kit_fp_spelling_control_bare: PASS (want PASS)
ok   green row  2 A m10a_kit_fp_spelling_heir_every_seat_refused: PASS (want PASS)
ok   green row  3 A m10a_kit_fp_spelling_held: PASS (want PASS)
ok   green row  4 A m10a_kit_fp_spelling_creator_seat_listed: PASS (want PASS)
ok   green row  5 A m10a_kit_fp_spelling_wrong_fp_refused: PASS (want PASS)
ok   green row  6 A fj1_kits_fp_spelling_control_bare: PASS (want PASS)
ok   green row  7 A fj1_kits_fp_spelling_heir_refused: PASS (want PASS)
ok   green row  8 A m10a_kit_fp_spelling_wrong_fp_held_entry_refused: PASS (want PASS)
ok   green row  9 A fj1_kits_fp_spelling_addendum_wrong_fp_refused: PASS (want PASS)
ok   green row 10 B fj3_zero_fp_lost_control_real_fp: PASS (want PASS)
ok   green row 11 B fj3_zero_fp_lost_not_compared: PASS (want PASS)
ok   green row 12 B fj3_zero_fp_lost_two_seeds_one_letter: PASS (want PASS)
ok   green row 13 B fj3_zero_fp_hot_cold_guard: PASS (want PASS)
ok   green row 14 B fj3_zero_fp_child_on_cold_seat: PASS (want PASS)
ok   green row 15 B fj3_zero_fp_lost_destroyed_other_seed_not_held: PASS (want PASS)
ok   green row 16 B fj3_zero_fp_lost_destroyed_other_seed_keep_path: PASS (want PASS)
ok   green row 17 B fj3_zero_fp_lost_destroyed_same_seed_rerun: PASS (want PASS)
ok   green row 18 B fj3_zero_fp_lost_destroyed_other_seed_held_none: PASS (want PASS)
ok   green row 19 C pr35_tlv_handout_later_shape_refused: PASS (want PASS)
ok   green row 20 C pr35_tlv_handout_later_shape_address_refused: PASS (want PASS)
ok   green row 21 C pr35_tlv_handout_later_shape_signet_handed_out: PASS (want PASS)
ok   green row 22 C pr35_tlv_handout_later_shape_shape0_refused: PASS (want PASS)
ok   green row 23 C pr35_tlv_handout_later_shape_member_refused: PASS (want PASS)
ok   green row 24 C pr35_tlv_handout_later_shape_for_spend_refused: PASS (want PASS)
ok   green row 25 C pr35_tlv_handout_later_shape_export_refused: PASS (want PASS)
ok   green row 26 A m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused: PASS (want PASS)
GATE: PASS (apply red green)
~~~

## 5. Spec-sentence to row coverage map

| Spec sentence (after the FIX) | Rows (section 4 #) |
|---|---|
| §5c grammar: "an unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" (A) | 1 (control), 2, 3, 4, 6 (control), 7 |
| §5c grammar: "(a fingerprint no seat of that letter has is refused as a seed no seat uses; …)" (A; the `used` check, review r1 I-2) | 5, 8, 9, 26 (see Q1, section 10) |
| §5c grammar: "a `--hot-child` parent is never written `L#<8 hex>`" (A; the hot-child run's refusal, unchanged: review r1 ran it on HN and HS, exit 1) | no row in this FIX |
| §5c *Kits by role*: "an heir whose kit would hold every seat is refused", now through `L#fp` (A) | 2, 7 |
| §5f *Seats and seeds*: "the same fingerprint (a declared `00000000` is no fingerprint here, owner ruling 2026-10-01 …)" (B) | 10 (control), 11 |
| §5f *Seats and seeds*: "… it decides nothing, so it never makes a seat held: for the runner's seats and for whether a seed is held (*Carriers*), a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given, so two seats whose records declare `00000000` are two seeds there; and a seat among the runner's seats is never counted gone" (B; review r1 C-1, the architect's clause as c3 Q1 rewrote it) | 15, 16, 17, 18, 27, 28, 29 |
| §5f *Seats and seeds*: "where both that card and the positional card give the two seats fingerprints, the same fingerprint" (unchanged; s3 M-1) | 12 |
| Ruling scope list: "`lost-or-stolen`'s seat test (§5f)" (B) | 11, 15, 16, 17, 18 |
| Ruling scope list: "the hot/cold guardrail" reads `00000000` as no fingerprint (unchanged; s3-O1) | 13 |
| §5c children rule: "a cold seat whose key's origin fingerprint, or whose xpub at the seat's origin, belongs to a child" (unchanged; the check the report leaves to this FIX) | 14 |
| §7 `--network`: a hand-out (`address`, or `member` without `--for-spend`), a `member --for-spend` or an `export` "that fills a seat from the Pubkeys TLV is refused on a card with the path-convention flag, … exit 1, before any seat is filled" (unchanged; C) | 19, 20, 21 (control), 22, 23, 24, 25 |
| §5c grammar (after section 11): "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare: \"role <name> lists seed <L>#<fp>, but seed <L> fills no seat of this card, …\"" (D; architect c3 Q2) | 30 (control), 31, 32, 33, 34 |
| §5c refusal order: "a bare shared letter, a fingerprint on a letter that fills no seat but that the hot entry, a bundle entry or a `held` entry names, then an unused letter" (D; G, architect c5 Q1) | 31, 32, 33, 34, 39 |
| §5c grammar: "a letter none of these names, written `L#<8 hex>` too, is refused as a seed no seat uses" (G, architect c5 Q1) | 39 |
| §5f *Seats and seeds*: "a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given, so two seats whose records declare `00000000` are two seeds there" (D; architect c3 Q1) | 27, 28, 29, 40 (and 15, 16, 17, 18 above) |
| §5f item 5: "the line names the seat instead: \"seat @<i> (letter <L>): counted as gone: <why>; whoever still holds seat @<i>'s own seed, … and seat @<i> is not gone (seat <others> also has letter <L> but may hold another seed: …)\"" (D; architect c3 Q3) | 35, 36 (control: the letter form stays), 17 (its expected text) |
| §5c: the hot/cold guardrail reads `00000000` as no fingerprint on a ONE-shape card too (E; s2 I-1), and two seats of two letters whose records declare `00000000` are two seeds (E; s2 I-2) | 37, 38 |

## 6. Tests that change

None. Found by running the whole suite with every block applied (the build tree is the base plus
the twelve blocks; clippy `-D warnings` and `cargo fmt --all --check` are clean on it):

~~~text
$ cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8
     Summary [ 358.075s] 4584 tests run: 4584 passed, 34 skipped
~~~

That is the base suite (4558 at e5f1e816, which holds mr#168's rows) plus the twenty-six new
rows; no existing test fails, so none changes. The gate's `each` stage also passed: each item's
code and tests blocks alone make its own rows pass (`GATE: PASS (each)`).

After the fold (section 11) the same run finds four existing tests that change: see section
11.5 (block D-update): `fj3_zero_fp_lost_destroyed_same_seed_rerun`, the `m9_guard` fixture for
`ListedFingerprintNoSeat`, the kits refusal-kind list of `m10a_kits_refusal_vectors_replay`
(with its new vector), and the `STAGE2` list of `w14s1_hdr_cards_unchanged_at_31_or_less`. Block E-update removes three `println!` lines from rows 16 and 17.
Item G (section 11.9) changes one existing file and no test's text: the vector
`m10a_refuse_listed_fingerprint_no_seat.json` (block G-update) gains the bundle entry its corpus
entry now gives; `m10a_kits_refusal_vectors_replay`, `corpus_drift_gate`, `m3_frozen_list_corpus_gate`
and `w14s1_hdr_cards_unchanged_at_31_or_less` pass with it unchanged.

## 7. TRACE

Twenty-six new rows in `design/TRACE_mr_v0_1.md` (blocks A-trace, B-trace, C-trace), Phase
`XRCR` (**[P]**, the label), each named as its test, placed beside the rows they extend so each
item's block applies alone; block C-trace also corrects one existing row's sentence (section
3.5, M-3). `python3 scripts/trace-quote-check.py`: 0 new misses.
`python3 scripts/trace-runs-check.py` flags row 20 (its Rule quotes the refusal's "rerun with …
`--network …`"); block C-trace lists it "not printed" in `scripts/trace-runs-rows.txt`, since the
refusal names flag values, no command `mr` prints, as for the unlisted `pr35_tlv_handout_vec_*`
rows that quote the same refusal (**[P]**). The "Counts per phase" table is not extended (no
phase after W14S2PLAN is in it).

After the fold: ten more rows (27-36, block D-trace, section 11.6) and two (37, 38, block E-trace),
and block D-trace re-quotes seven existing rows. Then two (39, 40, block G-trace, section 11.9).
Both checks: 0 new.

## 8. Toolkit manual delta (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md` at origin/master 3982c148; not applied by this FIX's build)

A toolkit PR in lockstep, merged with or before this FIX's mr PR. No flag and no printed text
changes, so `ci/toolkit-manual.rev` is not bumped. Texts are matched ignoring line breaks.

1. (A) L3519, *Role tokens*. Old: "`A` … `P` in either case, a shared letter `L#<8 hex>`. A
   `cosigner` and an `heir`". New: "`A` … `P` in either case, a shared letter `L#<8 hex>`; an
   unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint (a
   fingerprint no seat of that letter has is refused as a seed no seat uses; a `--hot-child`
   parent is never written `L#<8 hex>`, below). A `cosigner` and an `heir`" (the spec clause,
   verbatim).
2. (A) L4507, the `--role` row of `mr upgrade`'s flag table (`## mr upgrade`, heading at L4421). Old: "(a shared letter's seeds as
   `<letter>#<fingerprint>`)". New (**[P]**): "(a shared letter's seeds as
   `<letter>#<fingerprint>`; an unshared letter's seed as `<letter>` or
   `<letter>#<fingerprint>`)".
3. (B) `mr lost-or-stolen`, which restates §5f's seat test (the brief's check: it does), and its
   `--held` paragraph (review r1 C-1; wording: architect c2).
   (a) L5425-5428, the seat ITEM. Old: "(and, where both cards give fingerprints, the same
   fingerprint)". New (**[P]**): "(and, where both cards give fingerprints, the same fingerprint;
   a declared `00000000` is no fingerprint here, but in `--held` it never makes a seat held, below)" (architect c4 Q1).
   (b) L5443-5445, `--held`. Old: "On each card given, a held seat stands for its seed, so a held
   seat number whose letter differs on another card does not hold that card's seat." New
   (**[P]**): "On each card given, a held seat stands for its seed, so a held seat number whose
   letter differs on another card does not hold that card's seat. A declared `00000000` decides nothing, so here it never makes a seat held: a seat whose record declares `00000000` is held only when `--held` names it, and a held seat whose record declares it holds no other seat. If you hold one seed at two seats and either record declares `00000000`, name both seats in `--held`."

4. (D, architect c3 Q2) L3520-3522, *Role tokens*: the item 1 sentence now reads, in place of its
   "(a fingerprint no seat of that letter has ... below)." ending: "unshared letter that fills a cold
   seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint (a fingerprint no
   seat of that letter has is refused as a seed no seat uses; a `--hot-child` parent is never
   written `L#<8 hex>`, below). A letter that fills no cold seat (the hot child's parent, a bundle
   entry's letter, a seed a `held` entry covers) is written bare: ``role <name> lists seed <L>#<fp>,
   but seed <L> fills no seat of this card, so no seat's fingerprint can confirm it: write `<L>`,
   the letter alone``."
5. (D, architect c3 Q1) the `--held` paragraph (item 3 (b)): its last two sentences read: "A declared
   `00000000` decides nothing, so here it never makes a seat held: a seat whose record declares
   `00000000` is held only when `--held` names it, and a held seat whose record declares it holds
   no other seat. If you hold one seed at two seats and either record declares `00000000`, name both
   seats in `--held`." Item 3 (a)'s pointer reads "but in `--held` it never makes a seat held, below" (architect c4 Q1).
6. (D, architect c3 Q3) the counted-as-gone lines of `mr lost-or-stolen` (L5720-5748), after the
   block "adding `--held @<i>`": "When another seat of the positional card has letter \<L\> and
   `--held @<i>` would not hold it (their records declare different fingerprints, or either declares
   `00000000`), the line names the seat instead:" and the printed block "seat @<i> (letter <L>):
   counted as gone: <why>; whoever still holds seat @<i>'s own seed, on a signer or its own ms1
   plate, runs this again <rerun>, and seat @<i> is not gone (seat <others> also has letter <L> but
   may hold another seed: holding that one does not count)". Then (architect c4 Q2): "\<others\> is every other seat of letter \<L\> that `--held @<i>` would not hold, ascending, joined as a list ("@\<j\>", "@\<j\> and @\<k\>", "@\<j\>, @\<k\> and @\<m\>"); with two or more, the line reads "seats \<others\> also have" in place of "seat \<others\> also has":" and the printed block "(seats @<j>, @<k> and @<m> also have letter <L> but may hold another seed: holding that one does not count)".
7. (G, architect c5 Q1) *Role tokens*, after item 4's sentence ending "the letter alone``.": "A
   letter nothing on the card names, written `L#<8 hex>` too, is refused as a seed no seat uses."

Nothing else in 45-mr.md restates these clauses: a grep of `L#<8 hex>`, `<letter>#<fingerprint>`,
"shared letter's seeds" and "same fingerprint" at 3982c148 finds only L3519, L4507 and L5428 (the
other `--role` row, L2839, has no seed-spelling note). L2918-2928 already say the cross-card
checks read `00000000` as no fingerprint; L40's refusal text is unchanged (C).

## 9. FOLLOWUPS edits and the gate

Block Z-followups edits one entry of `design/FOLLOWUPS.md` and appends three. The edit:
`xr-s3-m1-lost-fills-fp-row` (mr#168's entry, now on master) is resolved by this PR (its Status
line, and its Owed line gains the row). The entries: two `deferred-minor` ones, owning phase
"ownerless (Minor batch)", `hot-parent-own-fp-remedy-text` (review r1 M-1) and
`lost-held-none-gone-line-states-fact` (the architect's M-A), and last the refugium-wallet pin
bump that carries B and C to mr-gui (A is unreachable from mr-gui).

**Block `Z-followups`** (`git apply`):

```diff
diff --git a/design/FOLLOWUPS.md b/design/FOLLOWUPS.md
--- a/design/FOLLOWUPS.md
+++ b/design/FOLLOWUPS.md
@@ -7505,11 +7505,11 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 
 ### `xr-s3-m1-lost-fills-fp-row`
 
-- **Status:** `deferred-minor`
+- **Status:** `resolved -- shipped by this PR`
 - **Owning phase:** FIX-xr-2 (recommended leg), else ownerless (Minor batch)
 - **Source:** coordinator `agent-reports/xr-2026-11-11-s3-mr-codec-errors-kits-lifecycle.md@3e194d54` M-1; earlier filed as unobservable in this file's J3 entry ("N-2: … `SeedKey::fills`' fingerprint test … survive every row; each unobservable on reachable inputs")
 - **Tier:** mr (tests)
-- **Owed:** the §5f clause "where both … give the two seats fingerprints, the same fingerprint" (`crates/mr-codec/src/lost.rs:321-324`) has no row. Plant P5 (`/scratch/cache/xr-s3/plants/P5-lost-fills-fp-compare.diff`) survives 326 lost-or-stolen rows. It is reachable: an `upgrade` keeps two seeds of one letter with the Fingerprints TLV (spec L15612-15640). Add an fj3_los row with such a card: report one seat, and assert the other seed's seat is in neither "COMPROMISED SEAT" nor the successor's "replacing seats". The grade is held at Minor until that row runs. If the planted run prints a wrong verdict, re-grade it Important (R-G1 of `agent-reports/xr-grade-mr.md`).
+- **Owed:** the §5f clause "where both … give the two seats fingerprints, the same fingerprint" (`crates/mr-codec/src/lost.rs:321-324`) has no row. Plant P5 (`/scratch/cache/xr-s3/plants/P5-lost-fills-fp-compare.diff`) survives 326 lost-or-stolen rows. It is reachable: an `upgrade` keeps two seeds of one letter with the Fingerprints TLV (spec L15612-15640). Add an fj3_los row with such a card: report one seat, and assert the other seed's seat is in neither "COMPROMISED SEAT" nor the successor's "replacing seats". The grade is held at Minor until that row runs. If the planted run prints a wrong verdict, re-grade it Important (R-G1 of `agent-reports/xr-grade-mr.md`). Row `fj3_zero_fp_lost_two_seeds_one_letter` (FIX_xr_codec_refusals B).
 
 ### `xr-s3-m2-kits-zero-fp-shared-letter`
 
@@ -7622,3 +7622,27 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 - **Source:** coordinator `agent-reports/xr-2026-11-11-s6-mr-cli.md@bd0622d4` N-8
 - **Tier:** mr (build)
 - **Owed:** `crates/mr-cli/build.rs:57-81` reruns on `crates/*/src`, the Cargo files and the git refs, but not `vendor/`, while its `-dirty` test reads the whole tree. A build from an edited vendored crate keeps a clean stamp until a watched path changes, and a docs-only edit marks clean sources `-dirty`. Watch `vendor/` and test only the paths the binary is built from.
+
+### `hot-parent-own-fp-remedy-text`
+
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/review-fix-xr-codec-refusals-r1.md` M-1
+- **Tier:** mr (printed text)
+- **Owed:** `hotrun::parent_checks` (`crates/mr-codec/src/app/create/hotrun.rs:398-404`) refuses a hot parent written `L#<its own fp>` with "seeds of letter B are told apart only by fingerprint, … choose a parent whose letter no other seed has" (run on fixture HN). The `L#<8 hex>` clause of FIX_xr_codec_refusals A now invites that spelling, and the remedy, followed, swaps the parent seed for nothing (it fails closed). Give the refusal a remedy: write the parent bare, `B`.
+
+### `lost-held-none-gone-line-states-fact`
+
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/architect-xr-codec-refusals-c1.md` M-A
+- **Tier:** mr (printed text)
+- **Owed:** with `--held none` on the card of row `fj3_zero_fp_lost_destroyed_other_seed_held_none` (seat @3 a different seed of letter B whose record declares `00000000`), `lost-or-stolen` prints for @0 "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed", which states as fact what only @3's undecided seed implies. It fails safe, and the line itself carries the remedy (`adding --held @0`). No printed text changes in FIX_xr_codec_refusals.
+
+### `xr-codec-refusals-rw-pin`
+
+- **Status:** `open`
+- **Owning phase:** refugium-wallet's next mr-codec pin bump
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/xr-grade-mr.md` §6
+- **Tier:** rw (pin)
+- **Owed:** refugium-wallet pins mr-codec at rev 32dab049 (`Cargo.toml:44`, origin/main 940fe33), so this FIX's items B (`lost-or-stolen`'s seat test and `create`'s hot/cold guardrail read a declared `00000000` as no fingerprint) and C (the TLV hand-out refusal reads every shape) reach mr-gui only when the pin moves to this FIX's merge or later. Item A is reached from `mr` only: mr-gui writes role letters bare (`crates/refugium-view/src/create/mod.rs:2889-2895` at 940fe33). No rw source names `RoleDecl::lists`, `SeedKey`, `hot_cold_guard` or `check_tlv_handout` (grep of origin/main 940fe33), so the bump needs no rw code change for these.
```

mr#168 has merged, so `xr-s3-m1-lost-fills-fp-row` is in `design/FOLLOWUPS.md` and the block
carries its edit: the Status line becomes `` `resolved -- shipped by this PR` `` and the Owed
line gains, at its end, ' Row `fj3_zero_fp_lost_two_seeds_one_letter` (FIX_xr_codec_refusals B).'
The block (like C-trace) is written against master's file ends: nothing else is edited by hand.

**The gate.** `scripts/xr-codec-refusals-fix-gate.sh` (committed with this document; exempt in
`ci/code-docs-exempt.txt`, as the other FIX gates are) extracts the blocks and section 4's table
and runs: `apply` (each item's blocks alone on the base; all of them in order; trace-quote-check,
trace-runs-check and `cargo fmt --all --check` on the result), `red` (section 4 on the base
code), `green` (section 4 with every block), `each` (each item's code and tests blocks alone: its
rows pass) and, on the build branch, `built`. It states what it does not cover: the rest of CI,
the toolkit manual, the mutation gate, the whole-diff review, the wallet's pin bump and whether
prose is right. The build's own gate is mr's full CI (fmt, clippy, rustdoc, doc tests, the whole
nextest suite, trace and vendor checks, code-docs-check), the toolkit PR's CI for section 8 (with
its doc-flag-lint mutation self-test), and the mutation gate on the build head. The report (§2)
adds the s1 reviewer to the build's whole-diff review: funds-path class B code.

## 10. Not in this FIX, and the points for the coordinator

Not in this FIX: s1 N-1 (`check_card_network`, shape 0's paths only) and s1-O1 (`fully_keyed`,
shape 0's seats only), the report's optional legs of C (each needs a row of its own); s3 OQ-1
(`shared_letters` keeps reading `00000000` as a fingerprint, report §4) and s3 M-2; the same-seed
guardrail's reading of `00000000` (W-14 5a's E80 edits it, report §2); the refugium-wallet pin
bump (Z-followups); FIX-xr-4 and FIX-xr-5.

Not in the fold (section 11): the architect's C-A (a card minted with `--no-fingerprints` from two
`[00000000/...]` records of two seeds of one letter gets "every shape spends as before" from
`lost-or-stolen`; `create` must refuse it) has its own FIX (mr-9); the signet `mr address` with no
`--network` (the spec's stated default, architect c3).

Points the report does not decide (**[P]** above):

- P1. Manual L4507's new wording (section 8 item 2) and L5428's (item 3).
- P2. B-spec's comma (section 2.2).
- P3. No errata entry: the clauses state the owner's 2026-10-01 ruling and the grammar the code
  already admits (report §4), as `FIX_w14s2_s2b.md` changed spec text without one.
- P4. The TRACE Phase label `XRCR`, and row 20's "not printed" listing (section 7).
- Q1 (was the author's STOP; resolved by review r1 I-2 and folded). A hot-child parent that fills
  no seat, written `L#<8 hex>` with any fingerprint, was accepted by the `used` check
  (`kits.rs:2557-2563`) on the base and with the first FIX, so A's clause "(a fingerprint no seat of
  that letter has is refused as a seed no seat uses)" and the code disagreed there. The review ran
  it: on the `mr` command line the hot-child run (`hotrun::parent_checks`, spec L19042) refuses
  such a parent written `L#<any>` before the `used` check matters, so the `card.hot` case is
  codec-only and harmless; the reachable defect was the seated `chain_hot`, bundle and `held`
  cases, which `lists` newly matched. Decided: the clause is narrowed (A-spec, section 1.2, section 8
  item 1) and the `used` check refuses a fingerprint no seat of a seated letter has (block
  A-code). The wording of that refusal's remedy for a parent written with its own fingerprint is
  a followup (`hot-parent-own-fp-remedy-text`).

## 11. Fold of the whole-diff review (slices 1 and 2) and the architect's c3 rulings (items D and E)

Sources: coordinator reports `whole-diff-xr-codec-refusals-s1.md` (C-1, I-1, I-2 and its Minors
and Nits), `whole-diff-xr-codec-refusals-s2.md` (I-1, I-2, Minors, Nit) and
`architect-xr-codec-refusals-c3.md` (Q1, Q2, Q3), whose texts and diffs win over the review's.
Item D is the architect's three answers (Q1 `--held` through a `00000000`, Q2 `L#fp` on a letter
that fills no cold seat, Q3 the counted-as-gone line on a letter with two seeds); item E is slice 2's
two missing rows. Blocks D-* and E-* are applied after Z-followups, in the order listed in
`scripts/xr-codec-refusals-fix-gate.sh`; each is the difference between the tree before and after
that step of the fold, so they apply only in that order (the gate's `apply` stage does not try them
alone). Item G (section 11.9) is the architect's c5 answers to the scoped re-review of this fold;
its blocks G-* follow F-followups.

### 11.1 What the holder sees

Q1 (whole-diff s1 C-1). In `lost-or-stolen`, a declared `00000000` decides nothing, so it never
makes a seat held: a seat whose record declares `00000000` is held only when `--held` names that
seat of the positional card, and a seed read from such a seat holds no other seat on any card
given, so two seats whose records declare `00000000` are two seeds there. The card of rows 27-29
(two seeds of letter B at @0 and @3, both records `00000000`): `--destroyed ms1@3 --destroyed
signer@3 --held @0` now says shape 1 is lost and replaces @3, where the head said "every shape
spends as before". One seed at both seats, both `00000000`: `--held @0` counts @3 gone and prints
its rerun line; rerunning with `--held @0,@3` prints "every shape spends as before" (the card
cannot be told apart from the two-seed card; architect c3 Q1).

Q2 (whole-diff s1 I-1). `L#<8 hex>` on a letter that fills no cold seat (the hot child's parent,
on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is refused whether the
fingerprint is right or wrong and whether or not seeds are given, exit 1, in `create` and
`upgrade`'s kits before the unused-letter check (as section 11.9 narrows it: only when the card
names the letter; a letter nothing on the card names is refused as unused, architect c5 Q1):

~~~text
role <name> lists seed <L>#<fp>, but seed <L> fills no seat of this card, so no seat's fingerprint can confirm it: write `<L>`, the letter alone
~~~

Q3 (whole-diff s1 I-2). The counted-as-gone line names the seat, not the letter, when another
card seat of the positional card has letter <L> and `--held @<i>` would not hold it (their
records declare different fingerprints, or either declares `00000000`):

~~~text
seat @3 (letter B): counted as gone: <why>; whoever still holds seat @3's own seed, on a signer or its own ms1 plate, runs this again <rerun>, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)
~~~

with "seat @j also has" for one other seat and "seats @j and @k also have" for several. These are
the architect's texts as written (`agent-reports/architect-xr-codec-refusals-c3.md`).

### 11.2 Spec delta

Block D-spec: four hunks of `design/SPEC_refugium_mr1.md`, each the architect's old/new text
(rewrapped to the file's line width): the §5f seat-test clause (Q1), the §5c role grammar and the
refusal order (Q2), and the counted-as-gone line's seat form after `else "adding \`--held
@<i>\`".` (Q3).

**Block `D-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -16881,11 +16881,15 @@ the header cleaner than a must-be-0 flag would. With it goes
   `create`'s positional form (§7 *Input and output*) "`--role` value
   <n>: unknown role (creator, heir, cosigner, executor or helper);
   write `--role NAME=ROLE[:LETTERS]`"; letters
-  are `A` … `P` in either case, a shared letter `L#<8 hex>`; an
-  unshared letter may also be written `L#<8 hex>`, naming its seats' own
-  master fingerprint (a fingerprint no seat of that letter has is refused
-  as a seed no seat uses; a `--hot-child` parent is never written
-  `L#<8 hex>`, below). Also
+  are `A` … `P` in either case, a shared letter `L#<8 hex>`; an unshared
+  letter that fills a cold seat may also be written `L#<8 hex>`, naming
+  its seats' own master fingerprint (a fingerprint no seat of that
+  letter has is refused as a seed no seat uses; a `--hot-child` parent
+  is never written `L#<8 hex>`, below); a letter that fills no cold seat
+  (the hot child's parent, on an addendum too, a bundle entry's letter,
+  a seed a `held` entry covers) is written bare: "role <name> lists seed
+  <L>#<fp>, but seed <L> fills no seat of this card, so no seat's
+  fingerprint can confirm it: write `<L>`, the letter alone". Also
   refused: a letter listed twice in one role, a helper with letters
   (`helper:` with a trailing colon included), a trailing colon with no
   letters after `creator` (*A refuge the creator holds no seat of*,
@@ -16897,8 +16901,9 @@ the header cleaner than a must-be-0 flag would. With it goes
   role token, a creator's name with another token, and two creators.
   The refusals run in this order: a duplicate or missing creator, a
   creator's name with another token, then one name and token given
-  twice (W-14 stage 2); per role, the child's own
-  letter, a bare shared letter, then an unused letter; an heir
+  twice (W-14 stage 2); per role, the child's own letter, a bare shared
+  letter, a fingerprint on a letter that fills no seat, then an unused
+  letter; an heir
   listing the hot child's parent; a seat no role lists; a hot parent no role
   lists; an heir that holds every seat, over every heir role, then an
   heir that spends today, over **every** heir role in
@@ -23902,8 +23907,11 @@ urge. It works from any kit (owner, walk J-A8).
   same fingerprint (a declared `00000000` is no fingerprint here, owner
   ruling 2026-10-01; it decides nothing, so it never makes a seat held:
   for the runner's seats and for whether a seed is held (*Carriers*), a
-  declared `00000000` is compared as written, and a seat among the
-  runner's seats is never counted gone); and the hot seat of each card
+  seat whose record declares `00000000` is held only when `--held` names
+  that seat of the positional card, and a seed read from such a seat
+  holds no other seat on any card given, so two seats whose records
+  declare `00000000` are two seeds there; and a seat among the runner's
+  seats is never counted gone); and the hot seat of each card
   whose hot entry names
   that letter as its parent. A letter ITEM names the positional card's
   hot entry's parent, which fills no seat. To name a seed only a retired
@@ -24345,7 +24353,16 @@ AT46's destroyed form, AT51) the same words. <ids> are display ids, as
    followed by "; if a root made <L>, its root plate still carries it:
    run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed"
    (review r1 I-6; W-14 stage 1, errata E59 item 4); <rerun> "with `--held @<i>` in place of `--held none`"
-   when this run's `--held` is `none`, else "adding `--held @<i>`". A
+   when this run's `--held` is `none`, else "adding `--held @<i>`". When
+   another card seat of the positional card has letter <L> and `--held
+   @<i>` would not hold it (*Seats and seeds of an ITEM*: the two seats'
+   records declare different fingerprints, or either declares
+   `00000000`), the line names the seat instead: "seat @<i> (letter
+   <L>): counted as gone: <why>; whoever still holds seat @<i>'s own
+   seed, on a signer or its own ms1 plate, runs this again <rerun>, and
+   seat @<i> is not gone (seat <others> also has letter <L> but may hold
+   another seed: holding that one does not count)", <others> those seats
+   ("@<j>"; for several, "seats @<j> and @<k> also have"). A
    gone hot seat prints, after the gone card seats' lines: "seat @<h>
    (hot): counted as gone: its parent <P>'s plates and a signer holding
    it, and the hot device, are destroyed; whoever still holds the hot
```

### 11.3 Code delta

Block D-code is the architect's three diffs for the sources (`q1-held.diff`, `q2-fp-no-seat.diff`,
`q3-gone-line.diff`: `SeedKey::zero_seat`, `holds` with the `positional` flag, the
`ListedFingerprintNoSeat` refusal and its check before `used`, `seats_apart` and
`lost_text::counted_as_gone_seat`), with two doc comments (slice 1 N-2: `holds` and the new field;
as in `q1-held.diff`). One departure from the diff, a doc-comment slip: `q3-gone-line.diff` puts the
new `seats_apart` between `seats_text` and its doc line `/// Seats as "@0, @1 and @2", ascending.`;
the block keeps that line on `seats_text`.

**Block `D-code`** (`git apply`):

```diff
diff --git a/crates/mr-cli/src/lost_or_stolen/gone.rs b/crates/mr-cli/src/lost_or_stolen/gone.rs
--- a/crates/mr-cli/src/lost_or_stolen/gone.rs
+++ b/crates/mr-cli/src/lost_or_stolen/gone.rs
@@ -77,7 +77,19 @@ pub(crate) fn at43(run: &Run, out: &mut Out) {
             why.push_str(&lost_text::gone_why_root_letters(l));
         }
         let rerun = lost_text::gone_rerun(held_none, &format!("@{i}"));
-        out.push(lost_text::counted_as_gone(i, l, &why, &rerun));
+        let apart = seats_apart(&run.cards[0], i, hot.map(|h| h.0));
+        if apart.is_empty() {
+            out.push(lost_text::counted_as_gone(i, l, &why, &rerun));
+        } else {
+            out.push(lost_text::counted_as_gone_seat(
+                i,
+                l,
+                &why,
+                &rerun,
+                &seats_text(&apart),
+                apart.len() > 1,
+            ));
+        }
     }
     if let Some((h, parent)) = hot {
         if pos.gone.contains(&h) {
@@ -247,6 +259,29 @@ fn shape_name(run: &Run, c: usize, k: usize) -> String {
     }
 }
 
+/// The other card seats of the positional card `pos` with seat @`i`'s
+/// letter that `--held @<i>` does not hold (spec §5f *Seats and seeds of an
+/// ITEM* and item 5, the counted-as-gone line's seat form): the two seats'
+/// records declare different fingerprints, or either declares `00000000`.
+/// The hot seat `hot` is never one.
+fn seats_apart(pos: &Card, i: u8, hot: Option<u8>) -> BTreeSet<u8> {
+    let fps = &pos.card_seats().fingerprints;
+    let fp = |j: u8| fps.get(usize::from(j)).copied().flatten();
+    let zero = Some(bitcoin::bip32::Fingerprint::default());
+    let Some(&l) = pos.seat_letters.get(usize::from(i)) else {
+        return BTreeSet::new();
+    };
+    let a = fp(i);
+    (0..pos.seat_letters.len())
+        .filter_map(|j| u8::try_from(j).ok())
+        .filter(|&j| j != i && Some(j) != hot && pos.seat_letters[usize::from(j)] == l)
+        .filter(|&j| {
+            let b = fp(j);
+            a == zero || b == zero || matches!((a, b), (Some(x), Some(y)) if x != y)
+        })
+        .collect()
+}
+
 /// Seats as "@0, @1 and @2", ascending.
 fn seats_text(seats: &BTreeSet<u8>) -> String {
     let v: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
diff --git a/crates/mr-codec/src/error.rs b/crates/mr-codec/src/error.rs
--- a/crates/mr-codec/src/error.rs
+++ b/crates/mr-codec/src/error.rs
@@ -2909,6 +2909,21 @@ pub enum Error {
         /// The letters the card's seats use ("A, B, C"; errata E52 R2-39).
         used: String,
     },
+    /// A role letter written `L#<8 hex>` whose letter fills no cold seat
+    /// (the hot child's parent, a bundle entry's letter, a seed a `held`
+    /// entry covers): such a letter is written bare (spec §5c, the role
+    /// grammar).
+    #[error(
+        "role {name} lists seed {seed}, but seed {letter} fills no seat of this card, so no seat's fingerprint can confirm it: write `{letter}`, the letter alone"
+    )]
+    ListedFingerprintNoSeat {
+        /// The participant.
+        name: String,
+        /// `L#FINGERPRINT`.
+        seed: String,
+        /// Its letter.
+        letter: char,
+    },
     /// A seat whose seed no role lists (spec §5c L3215).
     #[error(
         "no kit holds seed {0}: add it to the role that keeps it, as `--role NAME=heir:{0}` for an heir's seed, `--role NAME=cosigner:{0}` for a co-signer's, or `creator:{0}` for the creator's kit"
diff --git a/crates/mr-codec/src/kits.rs b/crates/mr-codec/src/kits.rs
--- a/crates/mr-codec/src/kits.rs
+++ b/crates/mr-codec/src/kits.rs
@@ -2570,6 +2570,17 @@ fn check_roles(card: &KitCard, roles: &[RoleDecl]) -> Result<(), Error> {
                     && card.chain_hot.and_then(|h| h.seat) != Some(i)
                     && card.seats[usize::from(i)].letter == s.letter
             });
+            // A letter that fills no cold seat (the hot child's parent, on an
+            // addendum too, a bundle entry's letter, a seed a `held` entry
+            // covers) is written bare: no seat's fingerprint confirms
+            // `L#<8 hex>` on it (spec §5c, the role grammar).
+            if !seated && s.fingerprint.is_some() {
+                return Err(Error::ListedFingerprintNoSeat {
+                    name: r.name.clone(),
+                    seed: s.to_string(),
+                    letter: letter_char(s.letter),
+                });
+            }
             let used = (0..card.n()).any(|i| card.hot_seat() != Some(i) && {
                 let t = card.seat_seed(i);
                 t.letter == s.letter
diff --git a/crates/mr-codec/src/lost.rs b/crates/mr-codec/src/lost.rs
--- a/crates/mr-codec/src/lost.rs
+++ b/crates/mr-codec/src/lost.rs
@@ -306,6 +306,11 @@ pub struct SeedKey {
     pub letter: u8,
     /// Its master fingerprint, where the positional card gives one.
     pub fp: Option<Fingerprint>,
+    /// The positional card's seat it was read from, where that seat's
+    /// record declares `00000000`: such a seed is told apart from every
+    /// other seat's, so two seats declaring `00000000` are two seeds (a
+    /// `00000000` decides nothing, owner ruling 2026-10-01).
+    pub zero_seat: Option<u8>,
 }
 
 impl SeedKey {
@@ -318,11 +323,29 @@ impl SeedKey {
         self.fills_when(card, hot, false)
     }
 
-    /// The seats `--held` counts as held through this seed: those of
-    /// [`Self::fills`] whose fingerprint test a declared `00000000` does not
-    /// decide (it is compared as written, so it keeps a seat apart from a
-    /// real fingerprint): a seat is never counted held on a `00000000`.
-    fn holds(&self, card: &Card, hot: Option<&Hot>) -> BTreeSet<u8> {
+    /// The seats `--held` counts as held through this seed (spec §5f
+    /// *Seats and seeds of an ITEM*): a declared `00000000` never makes a
+    /// seat held. A seed read from a seat whose record declares it
+    /// ([`Self::zero_seat`]) holds that seat on the positional card
+    /// (`positional`) and no other seat, but for the hot seat whose entry
+    /// names its letter as the parent; any other seed holds the seats of
+    /// [`Self::fills`] whose record does not declare `00000000`, the
+    /// fingerprints compared as written.
+    fn holds(&self, card: &Card, hot: Option<&Hot>, positional: bool) -> BTreeSet<u8> {
+        if let Some(i) = self.zero_seat {
+            // A seed read from a `00000000` seat holds that seat only, on
+            // the positional card (and the hot seat through its parent).
+            let mut out = BTreeSet::new();
+            if positional && card.seat_letters.get(usize::from(i)) == Some(&self.letter) {
+                out.insert(i);
+            }
+            if let Some(h) = hot {
+                if h.entry.parent == self.letter {
+                    out.insert(h.seat);
+                }
+            }
+            return out;
+        }
         self.fills_when(card, hot, true)
     }
 
@@ -338,9 +361,14 @@ impl SeedKey {
         };
         let mut out: BTreeSet<u8> = BTreeSet::new();
         for (j, l) in card.seat_letters.iter().enumerate() {
-            let fp_ok = match (known(self.fp), known(fps.get(j).copied().flatten())) {
-                (Some(a), Some(b)) => a == b,
-                _ => true,
+            let seat_fp = fps.get(j).copied().flatten();
+            let fp_ok = if strict && seat_fp == Some(Fingerprint::default()) {
+                false
+            } else {
+                match (known(self.fp), known(seat_fp)) {
+                    (Some(a), Some(b)) => a == b,
+                    _ => true,
+                }
             };
             if *l == self.letter && fp_ok {
                 if let Ok(j) = u8::try_from(j) {
@@ -461,7 +489,7 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
                         }
                     }
                 } else if let Some(k) = seed_key(pos, SeatRef::Seat(i)) {
-                    out.extend(k.holds(&cards[c], hot[c].as_ref()));
+                    out.extend(k.holds(&cards[c], hot[c].as_ref(), c == 0));
                 }
             }
             out
@@ -486,6 +514,7 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
             keys.push(SeedKey {
                 letter: h.entry.parent,
                 fp: None,
+                zero_seat: None,
             });
         }
     }
@@ -521,7 +550,7 @@ pub fn analyse(input: &Input<'_>) -> Analysis {
                 let hs = hot[c].map(|h| h.seat);
                 !copy[c]
                     && key
-                        .holds(&cards[c], hot[c].as_ref())
+                        .holds(&cards[c], hot[c].as_ref(), c == 0)
                         .iter()
                         .any(|j| Some(*j) != hs && runner[c].contains(j))
             });
@@ -1107,10 +1136,19 @@ pub fn seed_key(card: &Card, r: SeatRef) -> Option<SeedKey> {
                 .get(usize::from(i))
                 .copied()
                 .flatten(),
+            zero_seat: card
+                .card_seats()
+                .fingerprints
+                .get(usize::from(i))
+                .copied()
+                .flatten()
+                .filter(|f| *f == Fingerprint::default())
+                .map(|_| i),
         }),
         SeatRef::Letter(l) => Some(SeedKey {
             letter: l,
             fp: None,
+            zero_seat: None,
         }),
     }
 }
diff --git a/crates/mr-codec/src/lost_text.rs b/crates/mr-codec/src/lost_text.rs
--- a/crates/mr-codec/src/lost_text.rs
+++ b/crates/mr-codec/src/lost_text.rs
@@ -629,6 +629,33 @@ pub fn counted_as_gone(i: u8, letter: char, why: &str, rerun: &str) -> String {
     )
 }
 
+/// §5f item 5, the counted-as-gone line's seat form (whole-diff s1 I-2),
+/// printed in place of [`counted_as_gone`] when another card seat of the
+/// positional card has letter \<L\> and `--held @<i>` would not hold it:
+/// "seat @\<i\> (letter \<L\>): counted as gone: \<why\>; whoever still
+/// holds seat @\<i\>'s own seed, on a signer or its own ms1 plate, runs
+/// this again \<rerun\>, and seat @\<i\> is not gone (\<others\> also
+/// \<has\> letter \<L\> but may hold another seed: holding that one does
+/// not count)", `others` "@\<j\>" or "@\<j\> and @\<k\>" (one seat: "seat
+/// @\<j\> also has", several: "seats … also have").
+pub fn counted_as_gone_seat(
+    i: u8,
+    letter: char,
+    why: &str,
+    rerun: &str,
+    others: &str,
+    several: bool,
+) -> String {
+    let (seats, has) = if several {
+        ("seats", "have")
+    } else {
+        ("seat", "has")
+    };
+    format!(
+        "seat @{i} (letter {letter}): counted as gone: {why}; whoever still holds seat @{i}'s own seed, on a signer or its own ms1 plate, runs this again {rerun}, and seat @{i} is not gone ({seats} {others} also {has} letter {letter} but may hold another seed: holding that one does not count)"
+    )
+}
+
 /// §5f item 5 (review r1 I-1): a gone hot seat, "seat @\<h\> (hot): counted
 /// as gone: its parent \<P\>'s plates and a signer holding it, and the hot
 /// device, are destroyed; whoever still holds the hot child's own ms1 plate
diff --git a/crates/mr-codec/src/corpus_m10a.rs b/crates/mr-codec/src/corpus_m10a.rs
--- a/crates/mr-codec/src/corpus_m10a.rs
+++ b/crates/mr-codec/src/corpus_m10a.rs
@@ -3404,6 +3404,11 @@ fn kit_vectors() -> Result<Vec<M10aVector>, Error> {
             "m10a_kit_listed_letter_unused_refused",
             t3(&["alice=creator:A,B,H,D"]),
         ),
+        (
+            "m10a_refuse_listed_fingerprint_no_seat",
+            "fj1_kits_fp_spelling_bundle_letter_fp_refused",
+            t3(&["alice=creator:A,B,H,D#deadbeef"]),
+        ),
         (
             "m10a_refuse_seat_unlisted",
             "m10a_kit_seat_unlisted_refused",
```

### 11.4 New rows (item D)

Ten rows (eight RED on the base, two controls): rows 27-36 of section 4. Q1's three and Q3's two
append to `crates/mr-cli/tests/fj3_zero_fp.rs`, Q2's five to `crates/mr-cli/tests/fj1_kits_fp.rs`
(the files as run by the architect: `/scratch/cache/arch-xr-codec-c3/q{1,2,3}-rows.rs`).

**Block `D-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj1_kits_fp.rs b/crates/mr-cli/tests/fj1_kits_fp.rs
--- a/crates/mr-cli/tests/fj1_kits_fp.rs
+++ b/crates/mr-cli/tests/fj1_kits_fp.rs
@@ -73,3 +73,115 @@ fn fj1_kits_fp_spelling_addendum_wrong_fp_refused() {
     );
     lacks(&out(&o), "card digest:");
 }
+
+/// N's command with alice's role `alice=creator:B` replaced by `alice_role`
+/// and `extra` appended.
+fn n_with_alice(alice_role: &str, extra: &[&str]) -> std::process::Output {
+    let args: Vec<String> = n_args(extra)
+        .into_iter()
+        .map(|w| {
+            if w == "alice=creator:B" {
+                alice_role.to_owned()
+            } else {
+                w
+            }
+        })
+        .collect();
+    assert!(
+        args.iter().any(|w| w == alice_role),
+        "alice's role replaced"
+    );
+    create_output(&args)
+}
+
+/// AH's command on fixture HS (whose hot parent E fills no seat; HS's hot
+/// child takes letter G, so the new seat @3 is seed H), alice's role
+/// `alice_role`.
+fn ahs_output(hs: &Made, alice_role: &str) -> std::process::Output {
+    let mut v = s(&[
+        "--addendum-to",
+        &hs.value(),
+        "--no-other-addenda",
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@3))"]),
+        "--word1",
+        &format!("@3={}", word1('H', 3)),
+        "--keys",
+    ]);
+    v.extend([key('B', 0, 0), key('H', 3, 0)]);
+    v.extend(roles(&[alice_role, "bob=heir:D", "dan=cosigner:H"]));
+    create_output(&v)
+}
+
+/// Architect c3 Q2 (whole-diff s1 I-1), control: on HS's addendum the
+/// creator lists the hot parent E bare: minted.
+#[test]
+fn fj1_kits_fp_spelling_addendum_hot_parent_bare() {
+    let hs = hs();
+    let o = ahs_output(&hs, "alice=creator:B,D,E");
+    exit(&o, 0);
+    holds(&out(&o), "card digest:");
+}
+
+/// Architect c3 Q2: on HS's addendum, the hot parent E (no seat) written
+/// `E#deadbeef` is refused, no card.
+#[test]
+fn fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused() {
+    let hs = hs();
+    let o = ahs_output(&hs, "alice=creator:B,D,E#deadbeef");
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone",
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+/// Architect c3 Q2: E's own fingerprint is refused the same way (a letter
+/// that fills no cold seat is written bare, as on the hot-child card).
+#[test]
+fn fj1_kits_fp_spelling_addendum_hot_parent_right_fp_refused() {
+    let hs = hs();
+    let e = fp(&seed('E', NO_SEAT));
+    let o = ahs_output(&hs, &format!("alice=creator:B,D,E#{e}"));
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        &format!(
+            "role alice lists seed E#{e}, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone"
+        ),
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+/// Architect c3 Q2: N with a bundle entry of letter E (no seat), the
+/// creator listing `E#deadbeef`: refused, no card.
+#[test]
+fn fj1_kits_fp_spelling_bundle_letter_fp_refused() {
+    let o = n_with_alice(
+        "alice=creator:B,E#deadbeef",
+        &["--bundle-account", "E:84:0"],
+    );
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone",
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+/// Architect c3 Q2: N with a `held` entry, the creator listing `K#deadbeef`
+/// (K fills no seat): refused, no card.
+#[test]
+fn fj1_kits_fp_spelling_held_letter_fp_refused() {
+    let o = n_with_alice(
+        "alice=creator:B,K#deadbeef",
+        &["--bundle-account", "held:84:0"],
+    );
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "role alice lists seed K#deadbeef, but seed K fills no seat of this card, so no seat's fingerprint can confirm it: write `K`, the letter alone",
+    );
+    lacks(&out(&o), "card digest:");
+}
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
--- a/crates/mr-cli/tests/fj3_zero_fp.rs
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -321,3 +321,140 @@ fn fj3_zero_fp_lost_destroyed_other_seed_held_none() {
     holds(&t, "seat @0 (letter B): counted as gone: ");
     holds(&t, "seat @3 (letter B): counted as gone: ");
 }
+
+/// Architect c3 Q1 (whole-diff s1 C-1): seats @0 and @3 of letter B, both
+/// records declaring `00000000`; `b3` is seat @3's seed (`seed('B', 3)`, a
+/// different seed, or `seed('B', 0)`, the same one). Shapes
+/// `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`.
+fn both_zero_card(same: bool) -> Made {
+    let b0 = seed('B', 0);
+    let b3 = if same { seed('B', 0) } else { seed('B', 3) };
+    let r0 = zero_fp(&record_at(&b0, 0, 0));
+    let r3 = zero_fp(&record_at(&b3, 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1,@2))", "wsh(multi(2,@1,@3))"]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        format!("@0={r0}"),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    a.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:F",
+    ]));
+    a.extend(s(&[
+        "--accept-typed-letter",
+        "@0",
+        "--accept-typed-letter",
+        "@3",
+    ]));
+    create(&a)
+}
+
+/// Whole-diff s1 C-1: two different seeds of letter B, both records
+/// `00000000`. `--held @0` never holds seat @3 through a `00000000`
+/// (architect c1 (ii), c3 Q1): @3's seed has no carrier left, so shape 1
+/// (`multi(2,@1,@3)`) is lost and @3 is replaced.
+#[test]
+fn fj3_zero_fp_lost_both_zero_other_seed_not_held() {
+    let c = both_zero_card(false);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "you hold seats @0\n");
+    holds(&t, "shape 1: never spendable again: its funds are lost");
+    holds(&t, "then make a successor replacing seats @3\n");
+    lacks(&t, "every shape spends as before");
+}
+
+/// Architect c3 Q1, the other direction: the same card, seat @0's plate and
+/// signer destroyed, `--held @3`: @3 does not hold @0, so @0 is gone and
+/// shape 0 is left to C and F.
+#[test]
+fn fj3_zero_fp_lost_both_zero_other_seed_not_held_rev() {
+    let c = both_zero_card(false);
+    let o = los_on(&[&c], "--destroyed ms1@0 --destroyed signer@0 --held @3");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "you hold seats @3\n");
+    holds(&t, "then make a successor replacing seats @0\n");
+    lacks(&t, "every shape spends as before");
+}
+
+/// Architect c3 Q1: ONE seed B at @0 and @3, both records `00000000` (the
+/// card cannot tell it from the card above). `--held @0` counts @3 gone
+/// with its rerun line; run so with `--held @0,@3`, nothing is gone.
+#[test]
+fn fj3_zero_fp_lost_both_zero_same_seed_rerun() {
+    let c = both_zero_card(true);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "seat @3 (letter B): counted as gone: ");
+    holds(&t, "then make a successor replacing seats @3\n");
+    lacks(&t, "every shape spends as before");
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0,@3");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "you hold seats @0 and @3\n");
+    holds(&t, "every shape spends as before");
+    lacks(&t, "counted as gone");
+}
+
+/// Architect c3 Q3 (whole-diff s1 I-2): seat @0 seed B with its real
+/// fingerprint, seat @3 a different seed of letter B declaring `00000000`.
+/// @3 is gone; its counted-as-gone line names seat @3's own seed, not
+/// letter B, and says seat @0's seed of letter B does not count.
+#[test]
+fn fj3_zero_fp_lost_gone_line_names_seat() {
+    let b0 = seed('B', 0);
+    let r3 = zero_fp(&record_at(&seed('B', 3), 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@1,@2))", "wsh(multi(2,@1,@3))"]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    let alice = format!("alice=creator:B#{},B#00000000", fp(&b0));
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    a.extend(s(&["--accept-typed-letter", "@3"]));
+    let c = create(&a);
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(
+        &t,
+        "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds seat @3's own seed, on a signer or its own ms1 plate, runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)\n",
+    );
+    lacks(&t, "whoever still holds B,");
+}
+
+/// Architect c3 Q3, control: one seed B at @0 and @3 with its real
+/// fingerprint at both: `--held @0` holds @3, and with `--held none` the
+/// counted-as-gone lines keep the letter form.
+#[test]
+fn fj3_zero_fp_lost_gone_line_letter_form() {
+    let c = create(&two_seat_args(false, &[]));
+    let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held none");
+    exit(&o, 0);
+    let t = out(&o);
+    holds(
+        &t,
+        "whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @3` in place of `--held none`, and B is not gone\n",
+    );
+    lacks(&t, "own seed");
+}
```

### 11.5 Tests that change

Found by running the suite with every block applied (section 6's run, repeated for the fold):
four existing tests change, in block D-update: `fj3_zero_fp_lost_destroyed_same_seed_rerun`
(its expected "runs this again adding `--held @3`, and B is not gone" becomes "runs this again
adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed:
holding that one does not count)\n"), the `every_error` fixture of
`m9_guard_separators_error_display` (a fixture for `ListedFingerprintNoSeat`, which that audit
requires), and `m10a_kits_refusal_vectors_replay` (the kind joins its "every kits refusal kind is
vectored" list, with the vector `m10a_refuse_listed_fingerprint_no_seat.json` and its manifest
entry, tracing to row `fj1_kits_fp_spelling_bundle_letter_fp_refused`). The vector is the
corpus generator's (an entry in `crates/mr-codec/src/corpus_m10a.rs`, block D-code; the file and
`manifest.json` as `mr vectors --out` writes them), so two more existing tests change with it, found
by the suite run: `w14s1_hdr_cards_unchanged_at_31_or_less` (the new file, a kits refusal vector
holding no card string and no header bits, joins its `STAGE2` list, 21 to 22 names, so its 414
base files and their hash stay as measured) and, unchanged in text, `m1_cli::corpus_drift_gate` and
`m3_render::m3_frozen_list_corpus_gate` (both pass once the generator holds the vector).

**Block `D-update`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
--- a/crates/mr-cli/tests/fj3_zero_fp.rs
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -278,7 +278,10 @@ fn fj3_zero_fp_lost_destroyed_same_seed_rerun() {
         &t,
         "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed",
     );
-    holds(&t, "runs this again adding `--held @3`, and B is not gone");
+    holds(
+        &t,
+        "runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)\n",
+    );
     holds(&t, "you hold seats @0\n");
     holds(&t, "then make a successor replacing seats @3\n");
     lacks(&t, "seat @0 (letter B): counted as gone");
diff --git a/crates/mr-codec/tests/m10a_kits.rs b/crates/mr-codec/tests/m10a_kits.rs
--- a/crates/mr-codec/tests/m10a_kits.rs
+++ b/crates/mr-codec/tests/m10a_kits.rs
@@ -1094,6 +1094,7 @@ fn m10a_kits_refusal_vectors_replay() {
         "RoleChildLetter",
         "RoleSharedLetterBare",
         "ListedLetterUnused",
+        "ListedFingerprintNoSeat",
         "SeatUnlisted",
         "HotParentUnlisted",
         "NoCreator",
diff --git a/crates/mr-codec/tests/m9_guard.rs b/crates/mr-codec/tests/m9_guard.rs
--- a/crates/mr-codec/tests/m9_guard.rs
+++ b/crates/mr-codec/tests/m9_guard.rs
@@ -5305,6 +5305,11 @@ fn every_error() -> Vec<Error> {
             seed: s("D"),
             used: s("A, B"),
         },
+        Error::ListedFingerprintNoSeat {
+            name: s("bob"),
+            seed: s("E#deadbeef"),
+            letter: 'E',
+        },
         Error::SeatUnlisted(s("A")),
         Error::HotParentUnlisted('A'),
         Error::NoCreator,
diff --git a/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json b/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json
new file mode 100644
--- /dev/null
+++ b/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json
@@ -0,0 +1,29 @@
+{
+  "case": {
+    "bundle": [],
+    "card_fingerprints": true,
+    "digest": "9c41aa00bb11cc22",
+    "fingerprints": [],
+    "hot": null,
+    "keyed": [],
+    "letters": [
+      "A",
+      "B",
+      "H"
+    ],
+    "roles": [
+      "alice=creator:A,B,H,D#deadbeef"
+    ],
+    "rows": [],
+    "set_id": "5e7a1d0c0ffee000",
+    "template": "wsh(multi(2,@0,@1,@2))",
+    "tip_height": 900000,
+    "verb": "create"
+  },
+  "kind": "kits",
+  "name": "m10a_refuse_listed_fingerprint_no_seat",
+  "refusal": "role alice lists seed D#deadbeef, but seed D fills no seat of this card, so no seat's fingerprint can confirm it: write `D`, the letter alone",
+  "trace_rows": [
+    "fj1_kits_fp_spelling_bundle_letter_fp_refused"
+  ]
+}
diff --git a/crates/mr-codec/tests/vectors/manifest.json b/crates/mr-codec/tests/vectors/manifest.json
--- a/crates/mr-codec/tests/vectors/manifest.json
+++ b/crates/mr-codec/tests/vectors/manifest.json
@@ -2983,6 +2983,13 @@
       ],
       "provisional": []
     },
+    {
+      "name": "m10a_refuse_listed_fingerprint_no_seat",
+      "trace_rows": [
+        "fj1_kits_fp_spelling_bundle_letter_fp_refused"
+      ],
+      "provisional": []
+    },
     {
       "name": "m10a_refuse_seat_unlisted",
       "trace_rows": [
diff --git a/crates/mr-codec/tests/w14s1_codec.rs b/crates/mr-codec/tests/w14s1_codec.rs
--- a/crates/mr-codec/tests/w14s1_codec.rs
+++ b/crates/mr-codec/tests/w14s1_codec.rs
@@ -739,7 +739,7 @@ fn w14s1_hdr_cards_unchanged_at_31_or_less() {
     // block): sorted by name; each is a refusal, guard or kit-note vector and
     // holds no card string and no header bits (checked below). Step 1's five,
     // then each later golden commit's (architect w14s2-stop1).
-    const STAGE2: [&str; 21] = [
+    const STAGE2: [&str; 22] = [
         "m10a_c1_vec_creator_ABH.json",
         "m10a_c1_vec_creator_only_2of3.json",
         "m10a_c1_vec_partial_keyed.json",
@@ -753,6 +753,7 @@ fn w14s1_hdr_cards_unchanged_at_31_or_less() {
         "m10a_kit_vec_owner_heir_hot_every_seat.json",
         "m10a_kit_vec_r21i3_hot_kit.json",
         "m10a_kit_vec_roles_basic.json",
+        "m10a_refuse_listed_fingerprint_no_seat.json",
         "m10a_refuse_no_creator.json",
         "m10a_refuse_role_duplicate.json",
         "m10a_refuse_role_grammar.json",
```

### 11.6 TRACE rows

Ten rows, one per new row of section 4 (27-36), Phase `XRCR`, each quoting the new spec sentence it
pins, after `fj3_zero_fp_lost_destroyed_other_seed_held_none`; block D-trace also re-quotes the
seven existing rows whose quotes the new spec text replaces (six `L#fp` rows now quote "unshared
letter that fills a cold seat may also be written", the keep-path row the new §5f clause) and gives
`fj3_zero_fp_lost_destroyed_same_seed_rerun` the new piece of the rerun line.
`python3 scripts/trace-quote-check.py`: 0 new misses. `python3 scripts/trace-runs-check.py`: 0 new.

**Block `D-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -720,15 +720,15 @@ verb × flag with no `cmd_<verb>` row.
 | §5c | L4646 | "`upgrade` with `--no-fingerprints` refuses such a wallet" | shared letter + no-fingerprints refused | P | M13b | m13b_upgrade_shared_letter_nofp_refused |  |
 | §5c | L4647 | "seats <list> share letter C and are told apart only by this card's fingerprints: an heir must give every seed of letter C" | upgrade shared-letter print | O | M13b | m13b_upgrade_print_shared_letter |  |
 | §5c | L4651 | "a shared letter must be written `C#<fingerprint>`" | `--role` shared letter needs `C#fp`; bare refused | P | M10a | m10a_kit_shared_letter_needs_fp |  |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) `t3fp`'s card (KIT3, letters A, B, H, Fingerprints aa000001, bb000002, 77000003; no letter shared): `alice=creator:A,B,H`, `bob=heir:A,B,H` refused, exactly "heir bob's kit would hold every seat: the heir never holds every seed" | P | XRCR | m10a_kit_fp_spelling_control_bare | |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same card, `bob=heir:A#aa000001,B#bb000002,H#77000003`: refused with the control's text (before the fix the heir check never saw the seats and the kits were made) | P | XRCR | m10a_kit_fp_spelling_heir_every_seat_refused | |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `bob=heir:H#77000003`: bob's kit holds seat {2}, as `bob=heir:H` does | A | XRCR | m10a_kit_fp_spelling_held | |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `alice=creator:A,B#bb000002,H`, `bob=heir:H`: accepted, alice's kit holds the seats `alice=creator:A,B,H`'s does (before the fix: "no kit holds seed B") | A | XRCR | m10a_kit_fp_spelling_creator_seat_listed | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) `t3fp`'s card (KIT3, letters A, B, H, Fingerprints aa000001, bb000002, 77000003; no letter shared): `alice=creator:A,B,H`, `bob=heir:A,B,H` refused, exactly "heir bob's kit would hold every seat: the heir never holds every seed" | P | XRCR | m10a_kit_fp_spelling_control_bare | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same card, `bob=heir:A#aa000001,B#bb000002,H#77000003`: refused with the control's text (before the fix the heir check never saw the seats and the kits were made) | P | XRCR | m10a_kit_fp_spelling_heir_every_seat_refused | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `bob=heir:H#77000003`: bob's kit holds seat {2}, as `bob=heir:H` does | A | XRCR | m10a_kit_fp_spelling_held | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A) the same card, `alice=creator:A,B#bb000002,H`, `bob=heir:H`: accepted, alice's kit holds the seats `alice=creator:A,B,H`'s does (before the fix: "no kit holds seed B") | A | XRCR | m10a_kit_fp_spelling_creator_seat_listed | |
 | §5c | L16886 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, s3-verify) the same card, `bob=heir:H#deadbeef`: refused, exactly "role bob lists seed H#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters A, B, H: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)" | P | XRCR | m10a_kit_fp_spelling_wrong_fp_refused | |
 | §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r1 I-2) the same card with `c.bundle = ["held:84:0"]`, `alice=creator:A,B,H`, `bob=heir:H#deadbeef`: refused with the previous row's text (a `held` bundle entry admits a letter no seat uses, never a fingerprint no seat of a seated letter has) | P | XRCR | m10a_kit_fp_spelling_wrong_fp_held_entry_refused | |
 | §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r2 M-1) the same card with `c.bundle = ["H:84:0"]`, `alice=creator:A,B,H`, `bob=heir:H#deadbeef`: refused with the wrong-fingerprint row's text (a bundle entry that names the letter `H` admits no fingerprint no seat of the seated letter has) | P | XRCR | m10a_kit_fp_spelling_wrong_fp_letter_bundle_refused | |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) fixture N's `create` with bob's role `bob=heir:C,B` (seeds C and B fill every seat of shape 1): exit 1, stderr holds "heir bob's kit would hold every seat: the heir never holds every seed", stdout no "card digest:" | P | XRCR | fj1_kits_fp_spelling_control_bare | |
-| §5c | L16885 | "unshared letter may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same command with `bob=heir:C,B#<seed B's fingerprint>`: exit 1, the control's text, no card (before the fix: exit 0, a card minted) | P | XRCR | fj1_kits_fp_spelling_heir_refused | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, control) fixture N's `create` with bob's role `bob=heir:C,B` (seeds C and B fill every seat of shape 1): exit 1, stderr holds "heir bob's kit would hold every seat: the heir never holds every seed", stdout no "card digest:" | P | XRCR | fj1_kits_fp_spelling_control_bare | |
+| §5c | L16885 | "unshared letter that fills a cold seat may also be written `L#<8 hex>`, naming its seats' own master fingerprint" | (FIX_xr_codec_refusals A, s3 C-1) the same command with `bob=heir:C,B#<seed B's fingerprint>`: exit 1, the control's text, no card (before the fix: exit 0, a card minted) | P | XRCR | fj1_kits_fp_spelling_heir_refused | |
 | §5c | L16885 | "a fingerprint no seat of that letter has is refused as a seed no seat uses" | (FIX_xr_codec_refusals A, review r1 I-2) addendum AH (HN's hot child is child 24/0 of B, B filling seat @0) with alice's role `alice=creator:B#deadbeef,D`: exit 1, stderr holds "role alice lists seed B#deadbeef, which no seat of this card uses", stdout no "card digest:" | P | XRCR | fj1_kits_fp_spelling_addendum_wrong_fp_refused | |
 | §5c | L4655 | "a funded BIP 48 2-of-3 at `m/48'/0'/0'/2'` whose seeds C1 and C2 share letter C" | V: shared-letter upgrade kits and export seating by fp | V | M13b | m13b_upgrade_vec_shared_letter_bip48 |  |
 | §5c | L4665 | "seat map unverified" | create without seeds print | O | M13a | m13a_create_print_seatmap_unverified |  |
@@ -6932,9 +6932,19 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23899 | "a declared `00000000` is no fingerprint here, owner ruling 2026-10-01" | (FIX_xr_codec_refusals B, s3 I-1) ZB with seat @3's record written `00000000` (`--accept-typed-letter @3`): the same run, exit 0, stdout holds the control's EMERGENCY line and no "Not an emergency today." | A | XRCR | fj3_zero_fp_lost_not_compared | |
 | §5f | L23898 | "that card and the positional card give the two seats fingerprints, the same fingerprint" | (FIX_xr_codec_refusals B, s3 M-1) `upgrade`'s shared-letter card (`m13b_upgrade_vec_shared_letter_bip48`: seat map A, C, C, seeds C1 at @1 and C2 at @2): `lost-or-stolen @1 --held @0`, exit 0, a stdout line exactly "Not an emergency today. Whoever holds seed C cannot spend any shape alone.", "COMPROMISED SEAT @1 (letter C) " and no "COMPROMISED SEAT @2", "then make a successor replacing seats @1" ending its line, a line exactly "seat @2 (letter C): assumed safe, since you did not name it" | A | XRCR | fj3_zero_fp_lost_two_seeds_one_letter | |
 | §5f | L23901 | "it decides nothing, so it never makes a seat held" | (FIX_xr_codec_refusals B, review r1 C-1) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seat @0 seed B and seat @3 a different seed of letter B whose record declares `00000000` (`--accept-typed-letter @3`): `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "shape 1: never spendable again: its funds are lost" and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_not_held | |
-| §5f | L23902 | "for the runner's seats and for whether a seed is held (*Carriers*), a declared `00000000` is compared as written" | (FIX_xr_codec_refusals B, architect C-1 (ii)) fixture card ZB's shapes (shape 0 `wsh(multi(2,@0,@1,@2))`, seat map B,C,F,B) but shape 1 `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat @3 a different seed of letter B declaring `00000000` (`--hot-cold-seed --accept-typed-letter @3`): the same run, exit 0, stdout holds "seat @3 (letter B): counted as gone: " and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_keep_path | |
-| §5f | L23903 | "a seat among the runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1, the opposite case) fixture card ZB (one seed B at @0 and @3, seat @3 declaring `00000000`, `--accept-typed-letter @3`): the same run with `--held @0`: exit 0, stdout holds "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed", "runs this again adding `--held @3`, and B is not gone", "you hold seats @0" and "then make a successor replacing seats @3" each ending its line, no "seat @0 (letter B): counted as gone" and no "every shape spends as before"; with `--held @0,@3`: "every shape spends as before" and no "counted as gone" | A | XRCR | fj3_zero_fp_lost_destroyed_same_seed_rerun | |
+| §5f | L23902 | "for the runner's seats and for whether a seed is held (*Carriers*), a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card" | (FIX_xr_codec_refusals B, architect C-1 (ii)) fixture card ZB's shapes (shape 0 `wsh(multi(2,@0,@1,@2))`, seat map B,C,F,B) but shape 1 `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat @3 a different seed of letter B declaring `00000000` (`--hot-cold-seed --accept-typed-letter @3`): the same run, exit 0, stdout holds "seat @3 (letter B): counted as gone: " and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_keep_path | |
+| §5f | L23903 | "a seat among the runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1, the opposite case) fixture card ZB (one seed B at @0 and @3, seat @3 declaring `00000000`, `--accept-typed-letter @3`): the same run with `--held @0`: exit 0, stdout holds "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed", "runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)" ending its line, "you hold seats @0" and "then make a successor replacing seats @3" each ending its line, no "seat @0 (letter B): counted as gone" and no "every shape spends as before"; with `--held @0,@3`: "every shape spends as before" and no "counted as gone" | A | XRCR | fj3_zero_fp_lost_destroyed_same_seed_rerun | |
 | §5f | L23904 | "runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1 (iii)) the first card of this group (a different seed of letter B at @3 declaring `00000000`) with `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds "then make a successor replacing seats @0 and @3" ending its line and both "seat @0 (letter B): counted as gone: " and "seat @3 (letter B): counted as gone: " | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_held_none | |
+| §5f | L23909 | "a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given" | (FIX_xr_codec_refusals D, whole-diff s1 C-1; architect c3 Q1) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seats @0 and @3 each a seed of letter B whose record declares `00000000` (`--accept-typed-letter @0` and `@3`), two different seeds: `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "you hold seats @0" and "then make a successor replacing seats @3" each ending its line and "shape 1: never spendable again: its funds are lost", and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_both_zero_other_seed_not_held | |
+| §5f | L23909 | "a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given" | (FIX_xr_codec_refusals D, architect c3 Q1, the other direction) the same card, two different seeds: `--destroyed ms1@0 --destroyed signer@0 --held @3`, exit 0, stdout holds "you hold seats @3" and "then make a successor replacing seats @0" each ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_both_zero_other_seed_not_held_rev | |
+| §5f | L23912 | "so two seats whose records declare `00000000` are two seeds there" | (FIX_xr_codec_refusals D, architect c3 Q1) the same card with ONE seed B at @0 and @3 (it cannot be told from two seeds): `--destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "seat @3 (letter B): counted as gone: " and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before"; with `--held @0,@3`: "you hold seats @0 and @3" ending its line, "every shape spends as before" and no "counted as gone" | A | XRCR | fj3_zero_fp_lost_both_zero_same_seed_rerun | |
+| §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, whole-diff s1 I-1; architect c3 Q2, control) HS's addendum AH (the hot child's parent E fills no seat) with alice's role `alice=creator:B,D,E`: exit 0, stdout holds "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_bare | |
+| §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) AH with `alice=creator:B,D,E#deadbeef`: exit 1, stderr holds "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused | |
+| §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) AH with alice's role `alice=creator:B,D,E#<seed E's own fingerprint>`: exit 1, stderr holds "role alice lists seed E#<seed E's fingerprint>, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_right_fp_refused | |
+| §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) fixture N's `create` with `--bundle-account E:84:0` and `alice=creator:B,E#deadbeef`: exit 1, stderr holds "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_bundle_letter_fp_refused | |
+| §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) fixture N's `create` with `--bundle-account held:84:0` and `alice=creator:B,K#deadbeef`: exit 1, stderr holds "role alice lists seed K#deadbeef, but seed K fills no seat of this card, so no seat's fingerprint can confirm it: write `K`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_held_letter_fp_refused | |
+| §5f | L24360 | "the line names the seat instead" | (FIX_xr_codec_refusals D, whole-diff s1 I-2; architect c3 Q3) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seat @0 seed B with its real fingerprint and seat @3 a different seed of letter B declaring `00000000` (`--accept-typed-letter @3`): `--destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds, ending its line, "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; … whoever still holds seat @3's own seed, on a signer or its own ms1 plate, runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)" and no "whoever still holds B," | A | XRCR | fj3_zero_fp_lost_gone_line_names_seat | |
+| §5f | L24355 | "with `--held @<i>` in place of `--held none`" | (FIX_xr_codec_refusals D, architect c3 Q3, control) fixture ZB's card (one seed B at @0 and @3, real fingerprints), `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds, ending its line, "whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @3` in place of `--held none`, and B is not gone" and no "own seed" | A | XRCR | fj3_zero_fp_lost_gone_line_letter_form | |
 | §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals B, s3-O1) ZB's `create` without `--hot-cold-seed`, seat @3's fingerprint real and then `00000000` (`--accept-typed-letter @3`): each exit 1, a stderr line exactly "mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard | |
 | §5c | L18054 | "or whose xpub at the seat's origin, belongs to a" | (FIX_xr_codec_refusals B, the fold's check of `hot::child_on_cold_seat`) fixture N's `create` with seat @2's key child 24/0 of seed B at @2's path, `--seeds <seed B>`, its record's fingerprint the child's and then `00000000` (`--accept-typed-letter @2`): each exit 1, stderr holds "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat", no "card digest:" | P | XRCR | fj3_zero_fp_child_on_cold_seat | |
 | §5f | L22954 | "On each card given, a `--held` seat stands for its seed" | (review r3 I-2) S positional with `--card <N's strings>`, `ms1@0 --held @2` (S's @2 is H; H fills no seat of N): exit 0; AT48 for N's shape 0 reads "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; no AT48 line for "shape 0 of card <dS>" holds "F" | O | FJ3 | fj3_held_binds_by_seed | |
```

### 11.7 Item E: slice 2's two rows (whole-diff s2 I-1, I-2)

Two rows appended to `crates/mr-cli/tests/fj3_zero_fp.rs` (rows 37 and 38 of section 4), as the
review's fix texts give them (`fj3_zero_fp_hot_cold_guard_one_shape`, `fj3_zero_fp_two_zeros_two_letters`).
I-1: the single-shape `hot_cold_guard` call in `create.rs` was pinned by no row (plant C1, the raw
`seat_keys` back into `hot::hot_cold_guard(&ev, &hc_keys, ...)`, passed all 26 rows); a one-shape
card whose quorum seat and solo seat are one seed, the quorum seat's record real or `00000000`,
is refused without `--hot-cold-seed`. I-2: survivor `create.rs:3378:54` (`!=` to `==` in the
`00000000` filter) was a gap; two seats of two letters whose records both declare `00000000` are
two seeds, and `create` mints the card. Run on the build head: both pass; row 37 fails under plant
C1 (`left: Some(1)`, the card is created), row 38 fails under the survivor's mutant diff (stderr
"mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @1 ..."
and exit 1). M-2: the three `println!("{t}")` left in rows 16 and 17 (one in row 16, two in row 17;
the review counted two) are removed.

**Block `E-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
--- a/crates/mr-cli/tests/fj3_zero_fp.rs
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -461,3 +461,87 @@ fn fj3_zero_fp_lost_gone_line_letter_form() {
     );
     lacks(&t, "own seed");
 }
+
+/// One-shape card: a quorum seat @3 of seed B (record real, or `00000000`)
+/// and the solo seat @0 of the same seed.
+fn one_shape_args(zero_at3: bool) -> Vec<String> {
+    let b = seed('B', 0);
+    let r3 = record_at(&b, 3, 0);
+    let r3 = if zero_at3 { zero_fp(&r3) } else { r3 };
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&["wsh(or_d(pk(@0),multi(2,@1,@2,@3)))"]),
+        "--seat-map",
+        "B,C,F,B",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        key('C', 1, 0),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    let alice = if zero_at3 {
+        format!("alice=creator:B#{},B#00000000", fp(&b))
+    } else {
+        "alice=creator:B".to_owned()
+    };
+    a.extend(roles(&[alice.as_str(), "bob=heir:C", "carol=cosigner:F"]));
+    if zero_at3 {
+        a.extend(s(&["--accept-typed-letter", "@3"]));
+    }
+    a
+}
+
+/// Whole-diff s2 I-1: the single-shape `hot_cold_guard` call reads a
+/// `00000000` as no fingerprint too: a one-shape card whose solo seat @0
+/// and quorum seat @3 are one seed is refused, the record real or
+/// `00000000`.
+#[test]
+fn fj3_zero_fp_hot_cold_guard_one_shape() {
+    for zero in [false, true] {
+        let o = create_output(&one_shape_args(zero));
+        exit(&o, 1);
+        holds(&err(&o), "pass `--hot-cold-seed` to accept");
+        lacks(&out(&o), "card digest:");
+    }
+}
+
+/// Whole-diff s2 I-2: two seats of two letters, both records `00000000`,
+/// are two seeds (the letters decide): the guardrail does not refuse.
+#[test]
+fn fj3_zero_fp_two_zeros_two_letters() {
+    let r1 = zero_fp(&record_at(&seed('C', 1), 1, 0));
+    let r3 = zero_fp(&record_at(&seed('D', 3), 3, 0));
+    let mut a = s(&[
+        "--shapes",
+        &shapes(&[
+            "wsh(multi(2,@0,@1,@2))",
+            "wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))",
+        ]),
+        "--seat-map",
+        "B,C,F,D",
+        "--keys",
+    ]);
+    a.extend([
+        key('B', 0, 0),
+        format!("@1={r1}"),
+        key('F', 2, 0),
+        format!("@3={r3}"),
+    ]);
+    a.extend(roles(&[
+        "alice=creator:B",
+        "bob=heir:C",
+        "carol=cosigner:F",
+        "dave=cosigner:D",
+    ]));
+    a.extend(s(&[
+        "--accept-typed-letter",
+        "@1",
+        "--accept-typed-letter",
+        "@3",
+    ]));
+    let o = create_output(&a);
+    exit(&o, 0);
+    holds(&out(&o), "card digest:");
+}
```

**Block `E-update`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
--- a/crates/mr-cli/tests/fj3_zero_fp.rs
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -255,7 +255,6 @@ fn fj3_zero_fp_lost_destroyed_other_seed_keep_path() {
     let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
     exit(&o, 0);
     let t = out(&o);
-    println!("{t}");
     lacks(&t, "every shape spends as before");
     holds(&t, "seat @3 (letter B): counted as gone: ");
     holds(&t, "then make a successor replacing seats @3\n");
@@ -272,7 +271,6 @@ fn fj3_zero_fp_lost_destroyed_same_seed_rerun() {
     let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0");
     exit(&o, 0);
     let t = out(&o);
-    println!("{t}");
     lacks(&t, "every shape spends as before");
     holds(
         &t,
@@ -288,7 +286,6 @@ fn fj3_zero_fp_lost_destroyed_same_seed_rerun() {
     let o = los_on(&[&c], "--destroyed ms1@3 --destroyed signer@3 --held @0,@3");
     exit(&o, 0);
     let t = out(&o);
-    println!("{t}");
     holds(&t, "every shape spends as before");
     lacks(&t, "counted as gone");
 }
```

**Block `E-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -6946,6 +6946,8 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L24360 | "the line names the seat instead" | (FIX_xr_codec_refusals D, whole-diff s1 I-2; architect c3 Q3) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seat @0 seed B with its real fingerprint and seat @3 a different seed of letter B declaring `00000000` (`--accept-typed-letter @3`): `--destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds, ending its line, "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; … whoever still holds seat @3's own seed, on a signer or its own ms1 plate, runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)" and no "whoever still holds B," | A | XRCR | fj3_zero_fp_lost_gone_line_names_seat | |
 | §5f | L24355 | "with `--held @<i>` in place of `--held none`" | (FIX_xr_codec_refusals D, architect c3 Q3, control) fixture ZB's card (one seed B at @0 and @3, real fingerprints), `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds, ending its line, "whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @3` in place of `--held none`, and B is not gone" and no "own seed" | A | XRCR | fj3_zero_fp_lost_gone_line_letter_form | |
 | §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals B, s3-O1) ZB's `create` without `--hot-cold-seed`, seat @3's fingerprint real and then `00000000` (`--accept-typed-letter @3`): each exit 1, a stderr line exactly "mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard | |
+| §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals E, whole-diff s2 I-1) a ONE-shape card `wsh(or_d(pk(@0),multi(2,@1,@2,@3)))`, seat map B,C,F,B, seats @0 and @3 one seed B, seat @3's record real and then `00000000` (`--accept-typed-letter @3`): `create` without `--hot-cold-seed`, each exit 1, a stderr line holding "pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard_one_shape | |
+| §5c | L10991 | "it identifies no seat and is not compared" | (FIX_xr_codec_refusals E, whole-diff s2 I-2) `create` with shapes `wsh(multi(2,@0,@1,@2))` and `wsh(or_d(pk(@3),and_v(v:pk(@1),older(52560))))`, seat map B,C,F,D, seat @1 (seed C) and seat @3 (seed D) both records `00000000` (`--accept-typed-letter @1` and `@3`): exit 0, stdout holds "card digest:" (two letters, two seeds: no hot/cold refusal) | P | XRCR | fj3_zero_fp_two_zeros_two_letters | |
 | §5c | L18054 | "or whose xpub at the seat's origin, belongs to a" | (FIX_xr_codec_refusals B, the fold's check of `hot::child_on_cold_seat`) fixture N's `create` with seat @2's key child 24/0 of seed B at @2's path, `--seeds <seed B>`, its record's fingerprint the child's and then `00000000` (`--accept-typed-letter @2`): each exit 1, stderr holds "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat", no "card digest:" | P | XRCR | fj3_zero_fp_child_on_cold_seat | |
 | §5f | L22954 | "On each card given, a `--held` seat stands for its seed" | (review r3 I-2) S positional with `--card <N's strings>`, `ms1@0 --held @2` (S's @2 is H; H fills no seat of N): exit 0; AT48 for N's shape 0 reads "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; no AT48 line for "shape 0 of card <dS>" holds "F" | O | FJ3 | fj3_held_binds_by_seed | |
 | §5f | L23023 | "the hot seat of `c` when `c`'s hot entry names the positional card's hot child" | HN1 (J1's HN1, the `--seeds` run of `fj1_hot_at80_flags_run`: HN's successor with child 24/1) positional with `--card <HN's strings>`, `hot --held @0,@1`: only HN1's shape 1 is compromised; HN's shapes are not (child 24/0 differs) | A | FJ3 | fj3_compute_hot_child_match | |
```

### 11.8 FOLLOWUPS (block F-followups)

Four `deferred-minor` entries, owning phase "ownerless (Minor batch)": whole-diff s1 M-1
(`l-fp-unshared-kit-notes-compare-seedref`, secret handling, with the reviewer's reproduction),
s1 N-1 (`tlv-handout-refusal-seats-list-format`), s2 M-1 (`slice2-m1-check-roles-used-arms-unpinned`,
worded for the code after the Q2 diff, with the measured mutants) and s2 N-1
(`code-docs-exempt-gate-script-lines`). The architect's C-A (a `--no-fingerprints` card from two
`[00000000/...]` records of two seeds of one letter) is not filed here: it has its own FIX (mr-9).

**Block `F-followups`** (`git apply`):

```diff
diff --git a/design/FOLLOWUPS.md b/design/FOLLOWUPS.md
--- a/design/FOLLOWUPS.md
+++ b/design/FOLLOWUPS.md
@@ -7815,3 +7815,31 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 - **Source:** coordinator `agent-reports/review-xr-current-chain-fold-s2-scoped.md` M-4
 - **Tier:** mr (docs)
 - **Owed:** `design/FIX_xr_current_chain.md` section 10's pasted gate transcript predates the s2 fold: it shows R1-R6 only, 4456 rows, 851 printed-command rows and 4555 tests, while the head has R10, 4460, 852 and 4559 (section 6 says 4559). Re-paste it from a run on the head.
+
+### `l-fp-unshared-kit-notes-compare-seedref`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s1.md` M-1
+- **Tier:** mr (secret handling; never gates)
+- **Owed:** `L#fp` on an unshared letter that fills a cold seat is accepted (FIX_xr_codec_refusals A), but the kit's copy-count warning and the extra-plate verify line still compare role seeds by `SeedRef` equality (`crates/mr-codec/src/kits.rs:2299-2314`, `t == s`; `kits.rs:2352-2356`, `*s != l`). Reproduction (the reviewer's seeds, card seat map B, C, F): `--role alice=creator:B#100e80aa,C,F#45116593 --role bob=heir:C --role carol=cosigner:F` against `--role alice=creator:B,C,F ...`: the card strings and the kit seats are identical, but the `L#fp` run (a) drops "seed F is in two kits: each copy is a theft target" (alice's `F#…` and carol's `F` compare as different seeds) and (b) prints, for seed B's extra plate, `mr verify MR1_CARD --network testnet --seeds "SEED_B#100e80aa,SEED_C,SEED_F#45116593" …` where the bare run prints `--seeds "SEED_C,SEED_F"`: the command for seed B's extra plate names seed B itself, against the NEVER_STORE line printed just above it. The verify still fails on a wrong record (the card's declared fingerprint catches it), so the check is not made vacuous; what is lost is a theft-target warning and the plate separation. Fix: after `check_roles` passes, rewrite each role's `Listed::Seed` of a letter not in `card.shared_letters()` to `SeedRef::letter(l)` (the bare form), so every later equality reads the bare letter; the re-mint line keeps the argv as typed.
+
+### `tlv-handout-refusal-seats-list-format`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s1.md` N-1
+- **Tier:** mr (printed text)
+- **Owed:** the TLV hand-out refusal (`Error::TlvHandoutNetworkNotGiven`, `crates/mr-codec/src/error.rs:1022-1031`) lists several seats as "seats @1, @2"; the rest of `mr` writes "seats @1 and @2" (for example "make a successor replacing seats @0 and @3"). The text pre-exists; item C (FIX_xr_codec_refusals) newly reaches it with two seats (probe `c-both-*-nonet`). Make it "@1 and @2" (and "@1, @2 and @3" for three), with the spec sentence, the toolkit manual and the rows that quote it.
+
+### `slice2-m1-check-roles-used-arms-unpinned`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s2.md` M-1
+- **Tier:** mr (tests)
+- **Owed:** `check_roles`'s `used` check (`crates/mr-codec/src/kits.rs`, as it stands after the Q2 diff of FIX_xr_codec_refusals section 11) is pinned by no test in three places: the hot-parent arm (`card.hot.is_some_and(|h| h.parent == s.letter)`, kits.rs:2590, col 55 the `==`), the chain-hot arm (kits.rs:2591, col 21 the `||`, col 64 the `==`), and the `chain_hot` clause of `seated` (kits.rs:2570, `&& card.chain_hot.and_then(|h| h.seat) != Some(i)`). Since the Q2 refusal (`!seated && s.fingerprint.is_some()`, kits.rs:2577-2583) runs first, these arms are reached only by a bare letter that fills no cold seat, and in every configuration the test harness builds the hot parent is admitted by another arm. The mutants of the whole-diff s2 survivors `kits.rs:2579:55`, `2580:21` and `2580:64` (bcb69496) still have a line to land on: the same three expressions, at kits.rs:2590:55, 2591:21 and 2591:64 (the Q2 hunk adds 11 lines above them). Measured at 10a259cf with `cargo nextest run --locked -p mr-codec -p mr-cli -E 'test(/kit|fj1|addendum|m10a|m9|jf|hot/)'`: the base run, each of those three mutants (`==` to `!=`, `||` to `&&`, `==` to `!=`) and the plant that drops the `chain_hot` clause of `seated` all give `2154 tests run: 2154 passed`. The Q2 rows (`fj1_kits_fp_spelling_addendum_hot_parent_*`) reach the hot-parent letter only through the new refusal, never through `used`. If the arms and the clause are dead, remove them; if live, a row that reaches each (a bare hot-parent letter admitted by that arm alone, and a role listing the hot child's own letter with a fingerprint on an addendum) is owed.
+
+### `code-docs-exempt-gate-script-lines`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s2.md` N-1
+- **Tier:** mr (docs)
+- **Owed:** `ci/code-docs-exempt.txt` gained three lines for `scripts/xr-codec-refusals-fix-gate.sh` that the FIX's blocks do not carry (the FIX names them only in prose, at its section 10); the diff of the tree against the FIX's blocks is otherwise nil. Either carry the three lines in a block (so the gate's `built` stage covers them) or drop the exemption with the gate script when the FIX is archived.
```

### 11.9 Item G: the scoped fold review's two Importants (architect c5)

Sources: coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` (I-1, I-2, its
Minors M-1 to M-3 and Nits N-1 to N-3) and `architect-xr-codec-refusals-c5.md` (Q1 to Q4), whose
texts win over the review's. Blocks G-* follow F-followups, in the gate's order.

I-1 (architect c5 Q1). The c3 Q2 refusal fired for every letter that fills no cold seat, so a letter
nothing on the card names, written `L#<8 hex>`, was told to write the letter alone, and the bare
letter was then refused as unused. Now the c3 text is printed only when the card names the letter
(the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry
covers), where the bare letter is admitted; a letter nothing on the card names is refused as
unused, as before the fold. Fixture N (seats B, C, F) with `alice=creator:B,D#deadbeef`:

~~~text
role alice lists seed D#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, F: a seed's letter is the block its word 1 falls in (`letter X: word 1 …`)
~~~

Code (block G-code): `check_roles` computes `named` once (the hot parent, the chain-hot parent, a
bundle letter entry); `ListedFingerprintNoSeat` needs `!seated && s.fingerprint.is_some() && (named
|| held_entry)`, and the `used` check reuses `named`. The vector `m10a_refuse_listed_fingerprint_no_seat.json`
(block G-update, as `mr vectors --out` writes it from the corpus entry in block G-code) gains the
bundle entry `D:84:0` that its trace row `fj1_kits_fp_spelling_bundle_letter_fp_refused` describes;
its refusal text is unchanged. Spec (block G-spec): the §5c grammar sentence and the refusal order.
The toolkit manual: section 8 item 7. Row 39 (block G-tests) fails on the build head before block
G-code (499b6fff): `no "role alice lists seed D#deadbeef, which no seat of this card uses and no
bundle entry names; the seats of this card use letters B, C, F" in:`; it passes on the base.

I-2 (architect c5 Q2). Row 40, `fj3_zero_fp_lost_both_zero_other_card_not_held` (block G-tests), pins
§5f "a seed read from such a seat holds no other seat on any card given" with a second card: the
two-seed card of rows 27-29 and its addendum whose seat @0 also declares `00000000`. It fails on the
base ("every shape spends as before"), passes on the head and fails under the reviewer's plant P2 (`holds` in `lost.rs` with `(positional || !positional) &&`
for `positional &&`): `no "then make a successor replacing seats @0 and @3\n" in:`.

FOLLOWUPS (block G-followups): six `deferred-minor` entries, owning phase "ownerless (Minor
batch)", one each for the review's M-1 to M-3 and N-1 to N-3, and the `slice2-m1-check-roles-used-arms-unpinned`
entry re-measured for the code after block G-code (the chain-hot arm is now pinned; the hot-parent
arm and the `chain_hot` clause of `seated` are not).

**Block `G-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -16889,7 +16889,9 @@ the header cleaner than a must-be-0 flag would. With it goes
   (the hot child's parent, on an addendum too, a bundle entry's letter,
   a seed a `held` entry covers) is written bare: "role <name> lists seed
   <L>#<fp>, but seed <L> fills no seat of this card, so no seat's
-  fingerprint can confirm it: write `<L>`, the letter alone". Also
+  fingerprint can confirm it: write `<L>`, the letter alone"; a letter
+  none of these names, written `L#<8 hex>` too, is refused as a seed no
+  seat uses. Also
   refused: a letter listed twice in one role, a helper with letters
   (`helper:` with a trailing colon included), a trailing colon with no
   letters after `creator` (*A refuge the creator holds no seat of*,
@@ -16902,8 +16904,9 @@ the header cleaner than a must-be-0 flag would. With it goes
   The refusals run in this order: a duplicate or missing creator, a
   creator's name with another token, then one name and token given
   twice (W-14 stage 2); per role, the child's own letter, a bare shared
-  letter, a fingerprint on a letter that fills no seat, then an unused
-  letter; an heir
+  letter, a fingerprint on a letter that fills no seat but that the hot
+  entry, a bundle entry or a `held` entry names, then an unused letter;
+  an heir
   listing the hot child's parent; a seat no role lists; a hot parent no role
   lists; an heir that holds every seat, over every heir role, then an
   heir that spends today, over **every** heir role in
```

**Block `G-code`** (`git apply`):

```diff
diff --git a/crates/mr-codec/src/corpus_m10a.rs b/crates/mr-codec/src/corpus_m10a.rs
--- a/crates/mr-codec/src/corpus_m10a.rs
+++ b/crates/mr-codec/src/corpus_m10a.rs
@@ -3407,7 +3407,11 @@ fn kit_vectors() -> Result<Vec<M10aVector>, Error> {
         (
             "m10a_refuse_listed_fingerprint_no_seat",
             "fj1_kits_fp_spelling_bundle_letter_fp_refused",
-            t3(&["alice=creator:A,B,H,D#deadbeef"]),
+            {
+                let mut k = t3(&["alice=creator:A,B,H,D#deadbeef"]);
+                k.bundle.push("D:84:0".into());
+                k
+            },
         ),
         (
             "m10a_refuse_seat_unlisted",
diff --git a/crates/mr-codec/src/error.rs b/crates/mr-codec/src/error.rs
--- a/crates/mr-codec/src/error.rs
+++ b/crates/mr-codec/src/error.rs
@@ -2910,9 +2910,10 @@ pub enum Error {
         used: String,
     },
     /// A role letter written `L#<8 hex>` whose letter fills no cold seat
-    /// (the hot child's parent, a bundle entry's letter, a seed a `held`
-    /// entry covers): such a letter is written bare (spec §5c, the role
-    /// grammar).
+    /// but that the card names (the hot child's parent, a bundle entry's
+    /// letter, a seed a `held` entry covers): such a letter is written bare
+    /// (spec §5c, the role grammar). A letter nothing on the card names is
+    /// [`Self::ListedLetterUnused`].
     #[error(
         "role {name} lists seed {seed}, but seed {letter} fills no seat of this card, so no seat's fingerprint can confirm it: write `{letter}`, the letter alone"
     )]
diff --git a/crates/mr-codec/src/kits.rs b/crates/mr-codec/src/kits.rs
--- a/crates/mr-codec/src/kits.rs
+++ b/crates/mr-codec/src/kits.rs
@@ -2570,28 +2570,36 @@ fn check_roles(card: &KitCard, roles: &[RoleDecl]) -> Result<(), Error> {
                     && card.chain_hot.and_then(|h| h.seat) != Some(i)
                     && card.seats[usize::from(i)].letter == s.letter
             });
-            // A letter that fills no cold seat (the hot child's parent, on an
-            // addendum too, a bundle entry's letter, a seed a `held` entry
-            // covers) is written bare: no seat's fingerprint confirms
-            // `L#<8 hex>` on it (spec §5c, the role grammar).
-            if !seated && s.fingerprint.is_some() {
+            // The hot child's parent (on an addendum too) and a bundle
+            // entry's letter are named by the card though they may fill no
+            // cold seat.
+            let named = card.hot.is_some_and(|h| h.parent == s.letter)
+                || card.chain_hot.is_some_and(|h| h.parent == s.letter)
+                || card.bundle.iter().any(|e| {
+                    matches!(e, BundleEntry::Account { seed: AccountSeed::Letter { letter, .. }, .. } if *letter == s.letter)
+                });
+            // A letter that fills no cold seat but that the card names (the
+            // hot child's parent, on an addendum too, a bundle entry's
+            // letter, a seed a `held` entry covers) is written bare: no
+            // seat's fingerprint confirms `L#<8 hex>` on it (spec §5c, the
+            // role grammar). A letter nothing on the card names falls through
+            // to the unused-letter refusal below, which lists the letters the
+            // seats use.
+            if !seated && s.fingerprint.is_some() && (named || held_entry) {
                 return Err(Error::ListedFingerprintNoSeat {
                     name: r.name.clone(),
                     seed: s.to_string(),
                     letter: letter_char(s.letter),
                 });
             }
-            let used = (0..card.n()).any(|i| card.hot_seat() != Some(i) && {
-                let t = card.seat_seed(i);
-                t.letter == s.letter
-                    && (s.fingerprint.is_none()
-                        || card.seats[usize::from(i)].fingerprint == s.fingerprint)
-            }) || (!seated
-                && (card.hot.is_some_and(|h| h.parent == s.letter)
-                    || card.chain_hot.is_some_and(|h| h.parent == s.letter)
-                    || card.bundle.iter().any(|e| {
-                        matches!(e, BundleEntry::Account { seed: AccountSeed::Letter { letter, .. }, .. } if *letter == s.letter)
-                    })));
+            let used = (0..card.n()).any(|i| {
+                card.hot_seat() != Some(i) && {
+                    let t = card.seat_seed(i);
+                    t.letter == s.letter
+                        && (s.fingerprint.is_none()
+                            || card.seats[usize::from(i)].fingerprint == s.fingerprint)
+                }
+            }) || (!seated && named);
             if !used && (seated || !held_entry) {
                 // The letters the seats use, each once, in seat order
                 // (errata E52 R2-39).
```

**Block `G-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj1_kits_fp.rs b/crates/mr-cli/tests/fj1_kits_fp.rs
--- a/crates/mr-cli/tests/fj1_kits_fp.rs
+++ b/crates/mr-cli/tests/fj1_kits_fp.rs
@@ -185,3 +185,19 @@ fn fj1_kits_fp_spelling_held_letter_fp_refused() {
     );
     lacks(&out(&o), "card digest:");
 }
+
+/// Architect c5 Q1 (scoped fold review I-1): N with the creator listing
+/// `D#deadbeef`, a letter nothing on the card names (no seat, no hot entry,
+/// no bundle entry, no `held` entry): refused as unused, with the letters the
+/// seats use, and never told to write `D` alone; no card.
+#[test]
+fn fj1_kits_fp_spelling_unused_letter_fp_refused_as_unused() {
+    let o = n_with_alice("alice=creator:B,D#deadbeef", &[]);
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "role alice lists seed D#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, F",
+    );
+    lacks(&err(&o), "write `D`, the letter alone");
+    lacks(&out(&o), "card digest:");
+}
diff --git a/crates/mr-cli/tests/fj3_zero_fp.rs b/crates/mr-cli/tests/fj3_zero_fp.rs
--- a/crates/mr-cli/tests/fj3_zero_fp.rs
+++ b/crates/mr-cli/tests/fj3_zero_fp.rs
@@ -542,3 +542,42 @@ fn fj3_zero_fp_two_zeros_two_letters() {
     exit(&o, 0);
     holds(&out(&o), "card digest:");
 }
+
+/// Architect c5 Q2 (scoped fold review I-2), c3 Q1 "holds no other seat on
+/// any card given": with an addendum of the both-zero card whose seat @0 also
+/// declares `00000000`, `--held @0` does not hold the addendum's seat @0, so
+/// the destroyed seed of @3 (letter B) counts it gone too.
+#[test]
+fn fj3_zero_fp_lost_both_zero_other_card_not_held() {
+    let c = both_zero_card(false);
+    let b0 = seed('B', 0);
+    let mut v = s(&[
+        "--addendum-to",
+        &c.value(),
+        "--no-other-addenda",
+        "--shapes",
+        &shapes(&["wsh(multi(2,@0,@4))"]),
+        "--word1",
+        &format!("@4={}", word1('G', 4)),
+        "--keys",
+    ]);
+    v.extend([
+        format!("@0={}", zero_fp(&record_at(&b0, 0, 0))),
+        key('G', 4, 0),
+    ]);
+    v.extend(roles(&[
+        "alice=creator:B,G",
+        "bob=heir:C",
+        "carol=cosigner:F",
+    ]));
+    v.extend(s(&["--accept-typed-letter", "@0"]));
+    let a = create(&v);
+    let o = los_on(
+        &[&c, &a],
+        "--destroyed ms1@3 --destroyed signer@3 --held @0",
+    );
+    exit(&o, 0);
+    let t = out(&o);
+    holds(&t, "you hold seats @0\n");
+    holds(&t, "then make a successor replacing seats @0 and @3\n");
+}
```

**Block `G-update`** (`git apply`):

```diff
diff --git a/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json b/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json
--- a/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json
+++ b/crates/mr-codec/tests/vectors/m10a_refuse_listed_fingerprint_no_seat.json
@@ -1,6 +1,8 @@
 {
   "case": {
-    "bundle": [],
+    "bundle": [
+      "D:84:0"
+    ],
     "card_fingerprints": true,
     "digest": "9c41aa00bb11cc22",
     "fingerprints": [],
```

**Block `G-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -6937,12 +6937,14 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23904 | "runner's seats is never counted gone" | (FIX_xr_codec_refusals B, architect C-1 (iii)) the first card of this group (a different seed of letter B at @3 declaring `00000000`) with `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds "then make a successor replacing seats @0 and @3" ending its line and both "seat @0 (letter B): counted as gone: " and "seat @3 (letter B): counted as gone: " | A | XRCR | fj3_zero_fp_lost_destroyed_other_seed_held_none | |
 | §5f | L23909 | "a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given" | (FIX_xr_codec_refusals D, whole-diff s1 C-1; architect c3 Q1) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seats @0 and @3 each a seed of letter B whose record declares `00000000` (`--accept-typed-letter @0` and `@3`), two different seeds: `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "you hold seats @0" and "then make a successor replacing seats @3" each ending its line and "shape 1: never spendable again: its funds are lost", and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_both_zero_other_seed_not_held | |
 | §5f | L23909 | "a seat whose record declares `00000000` is held only when `--held` names that seat of the positional card, and a seed read from such a seat holds no other seat on any card given" | (FIX_xr_codec_refusals D, architect c3 Q1, the other direction) the same card, two different seeds: `--destroyed ms1@0 --destroyed signer@0 --held @3`, exit 0, stdout holds "you hold seats @3" and "then make a successor replacing seats @0" each ending its line, and no "every shape spends as before" | A | XRCR | fj3_zero_fp_lost_both_zero_other_seed_not_held_rev | |
+| §5f | L23914 | "a seed read from such a seat holds no other seat on any card given" | (FIX_xr_codec_refusals G, scoped fold review I-2; architect c5 Q2) the two-seed card of the rows above (seats @0 and @3, letter B, both records `00000000`) and its addendum of shape `wsh(multi(2,@0,@4))` whose seat @0 is seat @0's seed with its record declaring `00000000` (`--accept-typed-letter @0`), both cards given: `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "you hold seats @0" and "then make a successor replacing seats @0 and @3" each ending its line (the addendum's seat @0 is not held) | A | XRCR | fj3_zero_fp_lost_both_zero_other_card_not_held | |
 | §5f | L23912 | "so two seats whose records declare `00000000` are two seeds there" | (FIX_xr_codec_refusals D, architect c3 Q1) the same card with ONE seed B at @0 and @3 (it cannot be told from two seeds): `--destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds "seat @3 (letter B): counted as gone: " and "then make a successor replacing seats @3" ending its line, and no "every shape spends as before"; with `--held @0,@3`: "you hold seats @0 and @3" ending its line, "every shape spends as before" and no "counted as gone" | A | XRCR | fj3_zero_fp_lost_both_zero_same_seed_rerun | |
 | §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, whole-diff s1 I-1; architect c3 Q2, control) HS's addendum AH (the hot child's parent E fills no seat) with alice's role `alice=creator:B,D,E`: exit 0, stdout holds "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_bare | |
 | §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) AH with `alice=creator:B,D,E#deadbeef`: exit 1, stderr holds "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused | |
 | §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) AH with alice's role `alice=creator:B,D,E#<seed E's own fingerprint>`: exit 1, stderr holds "role alice lists seed E#<seed E's fingerprint>, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_addendum_hot_parent_right_fp_refused | |
 | §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) fixture N's `create` with `--bundle-account E:84:0` and `alice=creator:B,E#deadbeef`: exit 1, stderr holds "role alice lists seed E#deadbeef, but seed E fills no seat of this card, so no seat's fingerprint can confirm it: write `E`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_bundle_letter_fp_refused | |
 | §5c | L16888 | "a letter that fills no cold seat (the hot child's parent, on an addendum too, a bundle entry's letter, a seed a `held` entry covers) is written bare" | (FIX_xr_codec_refusals D, architect c3 Q2) fixture N's `create` with `--bundle-account held:84:0` and `alice=creator:B,K#deadbeef`: exit 1, stderr holds "role alice lists seed K#deadbeef, but seed K fills no seat of this card, so no seat's fingerprint can confirm it: write `K`, the letter alone", and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_held_letter_fp_refused | |
+| §5c | L16892 | "a letter none of these names, written `L#<8 hex>` too, is refused as a seed no seat uses" | (FIX_xr_codec_refusals G, scoped fold review I-1; architect c5 Q1) fixture N's `create` with `alice=creator:B,D#deadbeef` (D: no seat, no hot entry, no bundle entry, no `held` entry): exit 1, stderr holds "role alice lists seed D#deadbeef, which no seat of this card uses and no bundle entry names; the seats of this card use letters B, C, F", no "write `D`, the letter alone" and no "card digest:" | A | XRCR | fj1_kits_fp_spelling_unused_letter_fp_refused_as_unused | |
 | §5f | L24360 | "the line names the seat instead" | (FIX_xr_codec_refusals D, whole-diff s1 I-2; architect c3 Q3) a card of shapes `wsh(multi(2,@0,@1,@2))` and `wsh(multi(2,@1,@3))`, seat map B,C,F,B, seat @0 seed B with its real fingerprint and seat @3 a different seed of letter B declaring `00000000` (`--accept-typed-letter @3`): `--destroyed ms1@3 --destroyed signer@3 --held @0`, exit 0, stdout holds, ending its line, "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; … whoever still holds seat @3's own seed, on a signer or its own ms1 plate, runs this again adding `--held @3`, and seat @3 is not gone (seat @0 also has letter B but may hold another seed: holding that one does not count)" and no "whoever still holds B," | A | XRCR | fj3_zero_fp_lost_gone_line_names_seat | |
 | §5f | L24355 | "with `--held @<i>` in place of `--held none`" | (FIX_xr_codec_refusals D, architect c3 Q3, control) fixture ZB's card (one seed B at @0 and @3, real fingerprints), `--destroyed ms1@3 --destroyed signer@3 --held none`: exit 0, stdout holds, ending its line, "whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @3` in place of `--held none`, and B is not gone" and no "own seed" | A | XRCR | fj3_zero_fp_lost_gone_line_letter_form | |
 | §5c | L10993 | "the hot/cold guardrail, parent confirmation" | (FIX_xr_codec_refusals B, s3-O1) ZB's `create` without `--hot-cold-seed`, seat @3's fingerprint real and then `00000000` (`--accept-typed-letter @3`): each exit 1, a stderr line exactly "mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept", no "card digest:" | P | XRCR | fj3_zero_fp_hot_cold_guard | |
```

**Block `G-followups`** (`git apply`):

```diff
diff --git a/design/FOLLOWUPS.md b/design/FOLLOWUPS.md
--- a/design/FOLLOWUPS.md
+++ b/design/FOLLOWUPS.md
@@ -7835,7 +7835,7 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 - **Owning phase:** ownerless (Minor batch)
 - **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s2.md` M-1
 - **Tier:** mr (tests)
-- **Owed:** `check_roles`'s `used` check (`crates/mr-codec/src/kits.rs`, as it stands after the Q2 diff of FIX_xr_codec_refusals section 11) is pinned by no test in three places: the hot-parent arm (`card.hot.is_some_and(|h| h.parent == s.letter)`, kits.rs:2590, col 55 the `==`), the chain-hot arm (kits.rs:2591, col 21 the `||`, col 64 the `==`), and the `chain_hot` clause of `seated` (kits.rs:2570, `&& card.chain_hot.and_then(|h| h.seat) != Some(i)`). Since the Q2 refusal (`!seated && s.fingerprint.is_some()`, kits.rs:2577-2583) runs first, these arms are reached only by a bare letter that fills no cold seat, and in every configuration the test harness builds the hot parent is admitted by another arm. The mutants of the whole-diff s2 survivors `kits.rs:2579:55`, `2580:21` and `2580:64` (bcb69496) still have a line to land on: the same three expressions, at kits.rs:2590:55, 2591:21 and 2591:64 (the Q2 hunk adds 11 lines above them). Measured at 10a259cf with `cargo nextest run --locked -p mr-codec -p mr-cli -E 'test(/kit|fj1|addendum|m10a|m9|jf|hot/)'`: the base run, each of those three mutants (`==` to `!=`, `||` to `&&`, `==` to `!=`) and the plant that drops the `chain_hot` clause of `seated` all give `2154 tests run: 2154 passed`. The Q2 rows (`fj1_kits_fp_spelling_addendum_hot_parent_*`) reach the hot-parent letter only through the new refusal, never through `used`. If the arms and the clause are dead, remove them; if live, a row that reaches each (a bare hot-parent letter admitted by that arm alone, and a role listing the hot child's own letter with a fingerprint on an addendum) is owed.
+- **Owed:** `check_roles`'s `named` and `seated` (`crates/mr-codec/src/kits.rs`, as they stand after block G-code of FIX_xr_codec_refusals section 11.9, architect c5 Q1) are pinned by no test in two places: the hot-parent arm of `named` (`card.hot.is_some_and(|h| h.parent == s.letter)`, kits.rs:2576, the `==`) and the `chain_hot` clause of `seated` (kits.rs:2570, `&& card.chain_hot.and_then(|h| h.seat) != Some(i)`). Block G-code moved the three arms of the whole-diff s2 survivors (`kits.rs:2579:55`, `2580:21` and `2580:64` at bcb69496) into `named`, which now also decides the `ListedFingerprintNoSeat` refusal, so the chain-hot arm is pinned: its `||` to `&&` and its `==` to `!=` each fail `fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused` and `..._right_fp_refused` (`2155 tests run: 2153 passed, 2 failed`). Measured on 499b6fff plus the c5 texts with `cargo nextest run --locked -p mr-codec -p mr-cli -E 'test(/kit|fj1|addendum|m10a|m9|jf|hot/)'`: the base run, the hot-parent arm's `==` to `!=` and the plant that drops the `chain_hot` clause of `seated` each give `2155 tests run: 2155 passed`. The hot-parent arm is reached only on a card with a `--hot-child`, where the hot-child run refuses `L#…` on the parent first, so only a bare parent that fills no cold seat reaches it. If the arm and the clause are dead, remove them; if live, a row that reaches each (a bare hot-parent letter that fills no cold seat, admitted by that arm alone, and a role listing the hot child's own letter with a fingerprint on an addendum) is owed.
 
 ### `code-docs-exempt-gate-script-lines`
 - **Status:** `deferred-minor`
@@ -7843,3 +7843,45 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 - **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-s2.md` N-1
 - **Tier:** mr (docs)
 - **Owed:** `ci/code-docs-exempt.txt` gained three lines for `scripts/xr-codec-refusals-fix-gate.sh` that the FIX's blocks do not carry (the FIX names them only in prose, at its section 10); the diff of the tree against the FIX's blocks is otherwise nil. Either carry the three lines in a block (so the gate's `built` stage covers them) or drop the exemption with the gate script when the FIX is archived.
+
+### `lost-zero-fp-other-card-held-seat-counted-gone`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` M-1; architect c5 Q3
+- **Tier:** mr (printed text)
+- **Owed:** a card and its addendum whose seat @0 both declare `00000000`: `lost-or-stolen --destroyed ms1@3 --destroyed signer@3 --held @0` (both cards given) says the addendum's shape 0 is "never spendable again: its funds are lost" and replaces @0, though the runner holds that seed. As ruled (spec §5f: "a seed read from such a seat holds no other seat on any card given"; row `fj3_zero_fp_lost_both_zero_other_card_not_held` pins it), `--held` names seats of the positional card only, so no `--held` value can say so, and no counted-as-gone line names the addendum's seat. It fails closed (a successor replaces a seat that is not gone; no card is wrong). Owed: a counted-as-gone line for such a seat of another card given, naming what the runner can do (the reviewer's probes `adzlos-*`), with its spec sentence, toolkit manual text and row.
+
+### `lost-fills-when-strict-zero-unpinned`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` M-2
+- **Tier:** mr (tests)
+- **Owed:** the strict `00000000` test in `fills_when` (`crates/mr-codec/src/lost.rs`, `if strict && seat_fp == Some(Fingerprint::default())`, lost.rs:364 at 499b6fff) is pinned by no test: the reviewer's plant P10 passes every test that runs `lost-or-stolen` (filter B, 347 passed). It is reached only by a key with no fingerprint (a positional card without the TLV, or the seatless hot parent's key) against a `00000000` seat of another card. Owed: a row that reaches it (RED under P10), or a ruling, with cited lines, that the test is equivalent to the non-strict path there.
+
+### `xr-gate-each-stage-items-a-b-c`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` M-3
+- **Tier:** mr (scripts)
+- **Owed:** `scripts/xr-codec-refusals-fix-gate.sh`'s header says the `each` stage runs "per item", but the stage runs items A, B and C only (`for it in A B C`); items D, E and G have no `each` run (their blocks are differences of successive states and do not apply alone). Say so in the header's `each` line and in FIX section 11.
+
+### `w14s1-stage2-comment-stale`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` N-1
+- **Tier:** mr (tests, comment)
+- **Owed:** the comment over `STAGE2` in `w14s1_hdr_cards_unchanged_at_31_or_less` (`crates/mr-codec/tests/w14s1_codec.rs:737-741` at 499b6fff) says the list holds "the files W-14 stage 2's golden commits re-derive"; it now also holds `m10a_refuse_listed_fingerprint_no_seat.json`, a kits refusal vector added after that base by FIX_xr_codec_refusals. Reword it to name both.
+
+### `xr-fix-11-7-plant-c1-left-text`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` N-2
+- **Tier:** mr (docs)
+- **Owed:** FIX_xr_codec_refusals section 11.7 and the fold report's Step 3 (`design/agent-reports/fold-xr-codec-refusals-s1s2.md`) say row 37 (`fj3_zero_fp_hot_cold_guard_one_shape`) fails under plant C1 with "`left: Some(1)`"; the run's log (`/scratch/cache/xr-codec-refusals-fold2-logs/s2-plantC1.log:329`) has `left: Some(0)`. Correct both to the logged text.
+
+### `gone-seats-apart-real-fp-arm-unpinned`
+- **Status:** `deferred-minor`
+- **Owning phase:** ownerless (Minor batch)
+- **Source:** `design/FIX_xr_codec_refusals.md`; coordinator `agent-reports/whole-diff-xr-codec-refusals-fold-scoped.md` N-3
+- **Tier:** mr (code)
+- **Owed:** `seats_apart`'s "different real fingerprints" arm (`crates/mr-cli/src/lost_or_stolen/gone.rs:280`, `matches!((a, b), (Some(x), Some(y)) if x != y)`) is reached by no card `mr create` makes (create refuses two seeds of one letter with real fingerprints), so the reviewer's plant P6 survives. Harmless; either drop the arm with a comment naming the create refusal that makes it unreachable, or keep it with a `#[cfg(test)]` row on a hand-built card.
```
