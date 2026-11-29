# FIX: `lost-or-stolen` bounded on large cards (AT38's smallest signing set; AT48's `<letters>` walked lazily and cut)

Decision source: coordinator report `agent-reports/xr-grade-mr-2.md` (review pass 2's grades),
job mr-7 (L80-85): s13 I-1, Important, fix (a) `smallest_within` taken as written, greedy
fallback included (§4 L109), and fix (b) `fewest_with`, built here; Q2 (L122-125), taken as
recommended by the coordinator, then ruled in detail by
`agent-reports/architect-xr-lost-bound-q1.md` (rulings 1-3; its numbered texts bind, and it
changes Q2's "more than 8" to "10 or more"). The finding is s13 I-1 of
`agent-reports/xr-2026-11-11-s13-mr-codec-lifecycle-rest.md` (L50-130): on a 32-seat card
(`MAX_SEATS`) `lost-or-stolen` builds every seat subset before testing one, runs out of memory
and prints no verdict (exit 134, empty stdout).

Base: mr origin/master `90607ec5f4a9bb2bf04669d305312ddddeadef47` for the code, the spec and
TRACE (Rust 1.85.0). origin/master is now `0e092783`, which adds only this branch's first
author-report commit (`design/agent-reports/author-xr-lost-bound-fix.md`), so every line number
below holds there too. The toolkit manual is read at mnemonic-toolkit origin/master
`3982c148842dc6be3a48be9f6be1e7d6bc432865`.

Track: small-fix. Two spec clauses change (§5f AT38's tie-break, §5f AT48's `<letters>`). No
flag, type or command is added; `Shortfall`'s fields are unchanged (its `alternatives` now holds
at most `MAX_KEY_SETS` sets, its doc says so). One printed text changes: AT48's
`<letters>` when 10 or more sets of the fewest size sign (section 2.1 quotes each changed line
before and after). AT38 prints differently only past 4,096 candidate sets of the fewest
size, where the base printed nothing (it ran out of memory) or, on a shape whose seats are
renumbered, printed the lowest-seats set where the greedy set differs (section 1.1). mr plus the toolkit manual in lockstep (section 8).
refugium-wallet does not reach `lost-or-stolen` (no `lost::` use in its crates), so no pin entry.

How to build it: on a branch from this document's commit, first merge origin/master (it will
hold `fix/xr-codec-refusals`' build, which lands first: that FIX changes other lines of
`crates/mr-codec/src/lost.rs`, `fills`/`seed_key` near L316-337 and L1078-1095, and §5f *Seats
and seeds of an ITEM*, and adds rows near this FIX's TRACE rows and a `mod` line beside this
FIX's in `crates/mr-cli/tests/all.rs`). Then `git apply` each block's text as written, in
document order: A-spec, A-code, A-tests, A-trace, B-spec, B-code, B-tests, B-trace. Item B's
blocks apply only after item A's (B-code edits two comment lines A-code writes and removes the
`subsets` helper A-code still uses; B-tests extends the file A-tests creates). Test first: with
the two tests blocks alone, section 4's rows are RED as stated; with item A's blocks and
B-tests, item A's rows pass and item B's stay RED; with every block, GREEN. `bash
scripts/xr-lost-bound-fix-gate.sh` checks all of that (section 9); its `built` stage checks the
build branch (each block reverse-applies on HEAD, one at a time in reverse order, then every row). The builder decides nothing: every name, text and row is below.

Applies after `fix/xr-codec-refusals` (measured by hand, not by the gate): in a `git archive
90607ec5` copy, that FIX's twelve blocks (its document at `origin/fix/xr-codec-refusals`
270de712, applied in its order) and then this FIX's eight blocks all apply with `git apply`,
no conflict: "codec-applied", then "ok mine A-spec" … "ok mine B-trace" (`/scratch/cache/mr7-overlap`;
re-run on the r1 fold's eight blocks with the same twelve codec blocks: the same eight "ok mine").

## 1. Item A (Important, s13 I-1 fix (a)): AT38's smallest signing set without every subset

### 1.1 What the holder sees

`mr lost-or-stolen` on a card whose compromised path has more than `MAX_KEY_SETS` (4,096)
minimal signing sets (`Quorum::Groups` or `Quorum::Over`, e.g. `tr(NUMS,multi_a(16,@0…@31))`,
32 seats) now answers. Before: `smallest_within` built every d-subset of the path's keys within
the seats, d = 0, 1, … (`lost.rs` L1212-1227, L1247-1251), so `lost::openings` of 31 surviving
seats did not answer within 60 s, and the verb, under a 6 GB cap, aborted after 169 s with
`memory allocation of 805306368 bytes failed`, exit 134, empty stdout (s13 report L76-78).
After: the fewest seats that sign, m, is read from the tree in one pass; the m-subsets are tried
one at a time in seat order, at most 4,096 of them; past those, the greedy set. AT38's printed
words are unchanged wherever a set is found among the first 4,096 candidates (every card the
suite holds: no existing row changes, section 6). Past them AT38 prints the greedy set (the
spec sentence below), where the base printed nothing. Not only there: on a shape whose card
seats are not its local order the base still answers past 4,096 candidates and can print
another set; `tr(NUMS,thresh(1,multi_a(4,@1…@20),a:and_b(pk(@0),a:multi_a(3,@21…@31))))` as
shape 1 of a 32-seat card (shape 0 `tr(NUMS,multi_a(2,@0…@31))`, `--same-seed`), every seat:
base {@0, @21, @22, @23} in 20 ms, after {@1, @2, @3, @4}. Both sign with 4 seats.

### 1.2 Spec delta

§5f *Loss and theft*, **AT38** (`design/SPEC_refugium_mr1.md` L24291-24293): "of the smallest
minimal signing set within `T_c` of that path (ties: the lowest seat numbers), joined as a list."
becomes "of the smallest minimal signing set within `T_c` of that path (ties: the lowest seat
numbers; on a path of more than 4,096 signing sets, past 4,096 candidate sets of the fewest
size, the set left by dropping seats from the highest while the rest still sign with that
many), joined as a list." (the s13 report's text,
L104-111, as the grade directs).

**Block `A-spec`** (`git apply`):

```diff
diff --git i/design/SPEC_refugium_mr1.md w/design/SPEC_refugium_mr1.md
index 51f77e94..70b702af 100644
--- i/design/SPEC_refugium_mr1.md
+++ w/design/SPEC_refugium_mr1.md
@@ -24290,7 +24290,10 @@ AT46's destroyed form, AT51) the same words. <ids> are display ids, as
      blocks" (a time lock: "older than <d> days") when it is now to old
      deposits. <letters> are the letters (the seat map's; the hot seat's
      child letter) of the smallest minimal signing set within `T_c` of
-     that path (ties: the lowest seat numbers), joined as a list.
+     that path (ties: the lowest seat numbers; on a path of more than
+     4,096 signing sets, past 4,096 candidate sets of the fewest size,
+     the set left by dropping seats from the highest while the rest
+     still sign with that many), joined as a list.
    - Otherwise (**AT39**): "Not an emergency today. Whoever holds <what>
      cannot spend any shape alone until <until> (<shape>)." for the
      first compromised shape on which `T_c` has an opening (the sweep
```

### 1.3 Code delta

The s13 report's patch `/scratch/cache/xr-s13/plants/I-1-fix-lost-smallest-within.diff`, as
written (its `i/`/`w/` prefixes kept; `git apply` reads them): `smallest_within` past the
`Quorum::Sets` arm computes m with `min_signers_within` over the candidates, walks the
m-combinations with a new lexicographic `next_combination`, at most `MAX_KEY_SETS` of them, and
past them drops seats from the highest while `min_signers_within` of the rest stays m. Item B
updates two of its comments (section 2.3).

**Block `A-code`** (`git apply`):

```diff
diff --git i/crates/mr-codec/src/lost.rs w/crates/mr-codec/src/lost.rs
index 07b6cd00..9e45695a 100644
--- i/crates/mr-codec/src/lost.rs
+++ w/crates/mr-codec/src/lost.rs
@@ -1244,11 +1244,56 @@ fn smallest_within(
         return v.iter().find(|x| x.is_subset(seats)).cloned();
     }
     let cand: Vec<u8> = path.keys.intersection(seats).copied().collect();
-    (0..=cand.len()).find_map(|d| {
-        subsets(&cand, d)
-            .into_iter()
-            .find(|x| signs_by_tree(ev, map, s, path, x))
-    })
+    let all: BTreeSet<u8> = cand.iter().copied().collect();
+    // The fewest seats of `cand` that sign, read from the tree in one pass,
+    // so no smaller size is tried and no subset list is built.
+    let m = ev
+        .min_signers_within(s, path, &map.set_to_local(&all))
+        .ok()
+        .flatten()?;
+    // The m-subsets one at a time, in `subsets`' order, at most
+    // MAX_KEY_SETS of them; past that, the greedy smallest set.
+    let mut idx: Vec<usize> = (0..m).collect();
+    for _ in 0..crate::paths::MAX_KEY_SETS {
+        let x: BTreeSet<u8> = idx.iter().map(|&i| cand[i]).collect();
+        if signs_by_tree(ev, map, s, path, &x) {
+            return Some(x);
+        }
+        if !next_combination(&mut idx, cand.len()) {
+            return None;
+        }
+    }
+    let mut x = all;
+    for i in x.clone().into_iter().rev() {
+        x.remove(&i);
+        let still = ev
+            .min_signers_within(s, path, &map.set_to_local(&x))
+            .ok()
+            .flatten()
+            == Some(m);
+        if !still {
+            x.insert(i);
+        }
+    }
+    (x.len() == m).then_some(x)
+}
+
+/// The next `idx.len()`-combination of `0..n` in lexicographic order, in
+/// place; `false` after the last.
+fn next_combination(idx: &mut [usize], n: usize) -> bool {
+    let d = idx.len();
+    let mut i = d;
+    while i > 0 {
+        i -= 1;
+        if idx[i] < n - d + i {
+            idx[i] += 1;
+            for j in i + 1..d {
+                idx[j] = idx[j - 1] + 1;
+            }
+            return true;
+        }
+    }
+    false
 }
 
 /// The fewest seats of `draw` that with `u` sign `path`, every
```

### 1.4 New rows

New file `crates/mr-cli/tests/fj3_lost_bound.rs`, installed in `crates/mr-cli/tests/all.rs`
after `mod fj3_lost;` (sorted). Its cards are the s13 RED file's (`/scratch/cache/xr-s13/red/xr_s13_red.rs`:
`tr(NUMS, …)` made by `mr create`, seat j the seed tagged j % 16, `--same-seed` past 16
seats, `--hot-cold-seed` with a lock). Each row runs its call on its own thread and fails if it
does not answer within 60 s. The s13 rows are renamed to the suite's convention:
`xr_s13_lost_openings_bounded_at_32_seats` is `fj3_lost_bound_openings_32_seats` (it now also
asserts the set: seats @1 … @16); `xr_s13_lost_over_growth_curve`, a diagnostic that always
passed, becomes the bounded 32-seat row `fj3_lost_bound_over_openings_32_seats` (the s13
report's "the 32-seat RED passes again in 0.80 s"); the growth-curve rows are not kept (they
assert nothing). One new row, `fj3_lost_bound_tie_past_cap`, pins the spec sentence's greedy
set: on `tr(NUMS,and_v(v:multi_a(1,@0…@15),multi_a(10,@16…@31)))` no path is `Quorum::Sets`
and the first 4,096 11-seat sets in seat order each hold two or more of @0 … @15 and fewer than
10 of @16 … @31, so none signs, and the greedy set is @0, @16 … @25 (dropping from the lowest
instead gives @15, @22 … @31: section 4, plant P1). On the base this row does not answer
within 60 s; a first try with `multi_a(8, …)` (9-seat sets) answered on the base in 40 s with
the same set, too close to the bound to be a RED, so the row uses 11-seat sets. A second new row, `fj3_lost_bound_tie_past_cap_renumbered`
(review r1 I-1), pins the change section 1.1 states for a renumbered shape: a 32-seat card
`mr create --same-seed` mints from two shapes, shape 0 `tr(NUMS,multi_a(2,@0…@31))` and shape 1
`tr(NUMS,thresh(1,multi_a(4,@1…@20),a:and_b(pk(@0),a:multi_a(3,@21…@31))))` (shape 1's local map
is not the identity: its local @20 is card seat 0); `lost::openings` of shape 1 with every seat
gives {@1, @2, @3, @4} (the greedy set; the base gave {@0, @21, @22, @23}, candidate 4,331 in
seat order, past the 4,096). A third new row, `fj3_lost_bound_tie_past_cap_fewest` (whole-diff
s2 I-1), pins the clause "while the rest still sign with that many": on
`tr(NUMS,thresh(1,multi_a(16,@0…@28),a:multi_a(3,@29…@31)))` (32 seats, `--same-seed`; no path is
`Quorum::Sets`) the signing sets are 16 seats of @0 … @28 or 3 seats of @29 … @31, and the
greedy keeps {@29, @30, @31}; a greedy that drops while the rest merely sign would leave
{@0 … @15}. Measured on the base (section 4, row 13): the base builds every subset and answers
the same {@29, @30, @31} in 1.5 s, so this row is not a RED on the base (it passes there, as row 12
does): it is a kill row for item A's greedy fallback, killed by the plant of section 4 (the
greedy's `== Some(m)` made `.is_some()` and `(x.len() == m).then_some(x)` made `Some(x)`). A fourth and a fifth new row come from the mutation gate's survivors (whole-diff s2 I-2, I-3).
`fj3_lost_bound_walk_later_combination` (I-2) is the renumbered row's shape on 30 seats
(`tr(NUMS,multi_a(2,@0…@29))` and `tr(NUMS,thresh(1,multi_a(4,@1…@20),a:and_b(pk(@0),a:multi_a(3,@21…@29))))`,
`--same-seed`): the first 4-subset in seat order that signs is {@0, @21, @22, @23}, candidate 3,571,
before the 4,096, so `lost::openings` of shape 1 with every seat gives that set and not the greedy's
{@1 … @4}; it pins the walk past its first combination (`next_combination`'s `idx[i] += 1`).
`fj3_lost_bound_internal_key_gone` (I-3) is `tr(@0,pk(@1))`: `Evaluator::min_signers_within` of the key
path answers 1 with @0 only and no answer with @1 only, of the script path 1 with @1 only and no answer
with @0 only; it pins `min_signers_within`'s reading of the key path from the internal key's seat
(`paths.rs`'s `p.key_path && p.leaves.contains(..)`). Measured on the base (section 4, rows 14 and 15):
both PASS there (0.8 s and 0.2 s: the base builds every subset of 30 seats, and the row 15 code is not
item A's), so both are kill rows like row 13, not REDs.

**Block `A-tests`** (`git apply`):

```diff
diff --git i/crates/mr-cli/tests/all.rs w/crates/mr-cli/tests/all.rs
index 2adc304a..f2873118 100644
--- i/crates/mr-cli/tests/all.rs
+++ w/crates/mr-cli/tests/all.rs
@@ -92,6 +92,8 @@ mod fj3_kits;
 mod fj3_los;
 #[path = "fj3_lost.rs"]
 mod fj3_lost;
+#[path = "fj3_lost_bound.rs"]
+mod fj3_lost_bound;
 #[path = "fj3_member.rs"]
 mod fj3_member;
 #[path = "fj3_pages.rs"]
diff --git i/crates/mr-cli/tests/fj3_lost_bound.rs w/crates/mr-cli/tests/fj3_lost_bound.rs
new file mode 100644
index 00000000..1f92129a
--- /dev/null
+++ w/crates/mr-cli/tests/fj3_lost_bound.rs
@@ -0,0 +1,240 @@
+//! FIX_xr_lost_bound (s13 I-1): `lost-or-stolen` on large cards. AT38's
+//! smallest signing set and AT48's \<letters\> walk the seat sets of the
+//! fewest size one at a time instead of building every subset (spec §5f
+//! *AT38*, *AT48*), so a 32-seat (`MAX_SEATS`) card answers; AT48 lists
+//! at most 9 sets and cuts 10 or more to the first 8 and a count. Every
+//! card is `tr(NUMS, …)`, made by `mr create`, seat j the seed tagged
+//! j % 16, with `--same-seed` past 16 seats (a seed at seats j and j + 16).
+
+use crate::m11_common::*;
+use crate::m13a_common as c13;
+use mr_codec::Network;
+use mr_codec::corpus_m10a::SeedSpec;
+use mr_codec::lost::{At, openings};
+use std::collections::BTreeSet;
+use std::time::Duration;
+
+const NUMS: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";
+
+/// The bound every row here gives the verb or the call.
+const BOUND: Duration = Duration::from_secs(60);
+
+/// `tr(NUMS, body)` with `n` seats, made by `mr create`: the card and its
+/// strings.
+fn card(body: &str, n: usize) -> (mr_codec::card::Card, Vec<String>) {
+    let mut c = c13::Cr::new(&format!("tr({NUMS},{body})"));
+    c.owners = (0..n)
+        .map(|j| SeedSpec::tag((j % 16) as u8, c13::TAG))
+        .collect();
+    if n > 16 {
+        c = c.with(&["--same-seed"]);
+    }
+    if body.contains("older(") {
+        c = c.with(&["--hot-cold-seed"]);
+    }
+    let o = c.run();
+    assert_eq!(o.status.code(), Some(0), "create:\n{}", all(&o));
+    (c13::minted(&o, Network::Testnet), c13::card_strings(&o))
+}
+
+/// "@a,…,@(b-1)".
+fn keys(a: usize, b: usize) -> String {
+    (a..b)
+        .map(|i| format!("@{i}"))
+        .collect::<Vec<_>>()
+        .join(",")
+}
+
+fn tip() -> mr_codec::eval::Tip {
+    mr_codec::eval::Tip {
+        height: TIP.0,
+        time: TIP.1,
+    }
+}
+
+/// `f` on its own thread, its answer within [`BOUND`] (else the row fails
+/// with `what`).
+fn within<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
+    let (tx, rx) = std::sync::mpsc::channel();
+    std::thread::spawn(move || {
+        let _ = tx.send(f());
+    });
+    match rx.recv_timeout(BOUND) {
+        Ok(x) => x,
+        Err(_) => panic!("{what} did not answer within 60 s"),
+    }
+}
+
+// ---- the bound (s13 I-1) ---------------------------------------------------
+
+#[test]
+fn fj3_lost_bound_openings_32_seats() {
+    let (card, _) = card(&format!("multi_a(16,{})", keys(0, 32)), 32);
+    let seats: BTreeSet<u8> = (1..32u8).collect();
+    let o = within("lost::openings on a 32-seat multi_a(16) card", move || {
+        openings(&card, 0, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert_eq!(
+        o,
+        Some((1..17u8).collect()),
+        "the lowest 16 surviving seats"
+    );
+}
+
+#[test]
+fn fj3_lost_bound_over_openings_32_seats() {
+    let body = format!(
+        "thresh(2,multi_a(16,{}),a:pk(@31),sln:older(100))",
+        keys(0, 31)
+    );
+    let (card, _) = card(&body, 32);
+    let q = card.evaluator().member_key_sets(0, 0).expect("key sets");
+    assert!(
+        q.iter()
+            .any(|(_, q)| matches!(q, mr_codec::paths::Quorum::Over)),
+        "{q:?}"
+    );
+    let seats: BTreeSet<u8> = (1..32u8).collect();
+    let o = within("lost::openings on a 32-seat Quorum::Over card", move || {
+        openings(&card, 0, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert!(o.is_some(), "the survivors sign a path");
+}
+
+#[test]
+fn fj3_lost_bound_tie_past_cap() {
+    // {1 of @0…@15} and {10 of @16…@31}: more than MAX_KEY_SETS key sets,
+    // and the first 4,096 11-seat sets in seat order hold two or more of
+    // @0…@15, so none signs: the set is the one left by dropping seats from
+    // the highest while the rest still sign with 11.
+    let body = format!(
+        "and_v(v:multi_a(1,{}),multi_a(10,{}))",
+        keys(0, 16),
+        keys(16, 32)
+    );
+    let (card, _) = card(&body, 32);
+    let q = card.evaluator().member_key_sets(0, 0).expect("key sets");
+    assert!(
+        q.iter()
+            .all(|(_, q)| !matches!(q, mr_codec::paths::Quorum::Sets(_))),
+        "{q:?}"
+    );
+    let seats: BTreeSet<u8> = (0..32u8).collect();
+    let o = within("lost::openings past the cap", move || {
+        openings(&card, 0, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert_eq!(o, Some([0u8].into_iter().chain(16..26).collect()));
+}
+
+#[test]
+fn fj3_lost_bound_tie_past_cap_fewest() {
+    // {16 of @0…@28} and {3 of @29…@31}: past the cap, and the 3-seat set is
+    // the fewest: the greedy drops seats from the highest only while the
+    // rest still sign with 3, so it keeps {29, 30, 31} (dropping while the
+    // rest merely sign would leave 16 seats).
+    let body = format!(
+        "thresh(1,multi_a(16,{}),a:multi_a(3,{}))",
+        keys(0, 29),
+        keys(29, 32)
+    );
+    let (card, _) = card(&body, 32);
+    let q = card.evaluator().member_key_sets(0, 0).expect("key sets");
+    assert!(
+        q.iter()
+            .all(|(_, q)| !matches!(q, mr_codec::paths::Quorum::Sets(_))),
+        "{q:?}"
+    );
+    let seats: BTreeSet<u8> = (0..32u8).collect();
+    let o = within("lost::openings past the cap, fewest seats", move || {
+        openings(&card, 0, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert_eq!(o, Some([29u8, 30, 31].into_iter().collect()));
+}
+
+#[test]
+fn fj3_lost_bound_walk_later_combination() {
+    // The renumbered row's shape on 30 seats: {4 of @1…@20} and {@0 with 3
+    // of @21…@29} are more than MAX_KEY_SETS key sets; the first 4-subset in
+    // seat order that signs is {0, 21, 22, 23}, the 3,571st, so the walk
+    // finds it before the cap (past it the greedy would give {1, 2, 3, 4}).
+    let s0 = format!("tr({NUMS},multi_a(2,{}))", keys(0, 30));
+    let s1 = format!(
+        "tr({NUMS},thresh(1,multi_a(4,{}),a:and_b(pk(@0),a:multi_a(3,{}))))",
+        keys(1, 21),
+        keys(21, 30)
+    );
+    let mut c = c13::Cr::new(&s0);
+    c.owners = (0..30)
+        .map(|j| SeedSpec::tag((j % 16) as u8, c13::TAG))
+        .collect();
+    c = c.with(&["--same-seed"]);
+    c.table = Vec::new();
+    let mut a = c.args();
+    a[1] = "--shapes".to_owned();
+    a.insert(2, crate::fj1_common::shapes(&[&s0, &s1]));
+    let o = Command::new(env!("CARGO_BIN_EXE_mr"))
+        .args(&a)
+        .output()
+        .expect("run mr");
+    assert_eq!(o.status.code(), Some(0), "create:\n{}", all(&o));
+    let card = c13::minted(&o, Network::Testnet);
+    let seats: BTreeSet<u8> = (0..30u8).collect();
+    let o = within("lost::openings, a signing set before the cap", move || {
+        openings(&card, 1, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert_eq!(o, Some([0u8, 21, 22, 23].into_iter().collect()));
+}
+
+#[test]
+fn fj3_lost_bound_internal_key_gone() {
+    // tr(@0, pk(@1)): the key path signs with @0 alone, the script path
+    // with @1 alone; without its own key neither signs (AT38's
+    // `min_signers_within` reads the key path from the internal key's seat).
+    let mut c = c13::Cr::new("tr(@0,pk(@1))");
+    c.owners = (0..2).map(|j| SeedSpec::tag(j as u8, c13::TAG)).collect();
+    let o = c.run();
+    assert_eq!(o.status.code(), Some(0), "create:\n{}", all(&o));
+    let card = c13::minted(&o, Network::Testnet);
+    let ev = card.evaluator();
+    let paths = ev.member_paths(0, 0).expect("paths");
+    let key = paths.iter().find(|p| p.key_path).expect("the key path");
+    let script = paths.iter().find(|p| !p.key_path).expect("the script path");
+    let at = |p: &mr_codec::paths::Path, s: &[u8]| {
+        let g: BTreeSet<u8> = s.iter().copied().collect();
+        ev.min_signers_within(0, p, &g).expect("answers")
+    };
+    assert_eq!(at(key, &[1]), None, "the key path without @0");
+    assert_eq!(at(key, &[0]), Some(1));
+    assert_eq!(at(script, &[0]), None, "the script path without @1");
+    assert_eq!(at(script, &[1]), Some(1));
+}
+
+#[test]
+fn fj3_lost_bound_tie_past_cap_renumbered() {
+    let s0 = format!("tr({NUMS},multi_a(2,{}))", keys(0, 32));
+    let s1 = format!(
+        "tr({NUMS},thresh(1,multi_a(4,{}),a:and_b(pk(@0),a:multi_a(3,{}))))",
+        keys(1, 21),
+        keys(21, 32)
+    );
+    let mut c = c13::Cr::new(&s0);
+    c.owners = (0..32)
+        .map(|j| SeedSpec::tag((j % 16) as u8, c13::TAG))
+        .collect();
+    c = c.with(&["--same-seed"]);
+    c.table = Vec::new();
+    let mut a = c.args();
+    a[1] = "--shapes".to_owned();
+    a.insert(2, crate::fj1_common::shapes(&[&s0, &s1]));
+    let o = Command::new(env!("CARGO_BIN_EXE_mr"))
+        .args(&a)
+        .output()
+        .expect("run mr");
+    assert_eq!(o.status.code(), Some(0), "create:\n{}", all(&o));
+    let card = c13::minted(&o, Network::Testnet);
+    let seats: BTreeSet<u8> = (0..32u8).collect();
+    let o = within("lost::openings on a renumbered shape", move || {
+        openings(&card, 1, &seats, At::Zero, tip()).map(|o| o.signers)
+    });
+    assert_eq!(o, Some((1..5u8).collect()));
+}
```

### 1.5 TRACE rows

Four rows after `fj3_verdict_letters_tie` (Phase `XRLB`, section 7). `fj3_verdict_letters_tie`'s
quote loses its last words, which item A's sentence now splits: "the smallest minimal signing
set within `T_c` of that path (ties: the lowest seat numbers), joined as a list" becomes "the
smallest minimal signing set within `T_c` of that path (ties: the lowest seat numbers" (the
quote check's rule: a PR that changes spec text a row quotes fixes the row's quote).

**Block `A-trace`** (`git apply`):

```diff
diff --git i/design/TRACE_mr_v0_1.md w/design/TRACE_mr_v0_1.md
index 6421aae6..9bbb8a6e 100644
--- i/design/TRACE_mr_v0_1.md
+++ w/design/TRACE_mr_v0_1.md
@@ -6928,7 +6928,14 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23067 | "a shape on which `T_c`'s opening is now before one on which it is now to old deposits" | (Q3 option D, the sweep order's tie) NS, `ms1@2 signer@1 --held @0`: "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 1 now without anyone else: C and F together meet its threshold. Sweep shape 1 first.", then "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 0 older than 52560 blocks now: C alone meets its threshold.", then "sweep order: shape 1 and shape 0" | O | FJ3 | fj3_verdict_sweep_order_now_first | |
 | §5f | L23157 | "your hot wallet's seed is a child of <P>: sweep it first; it needs no other key" | (AT40) HN, `hot --held @0,@1`: "EMERGENCY. Whoever holds the hot device can spend shape 1 now without anyone else: <X0> alone meets its threshold. Sweep shape 1 first.", then "your hot wallet's seed is a child of B: sweep it first; it needs no other key", then "sweep order: shape 1"; HN, `signer@0 --held @1`: AT40 prints and "sweep order: shape 0 and shape 1"; HN, `signer@1 --held @0`: no AT40 | O | FJ3 | fj3_verdict_at40 | |
 | §5f | L23022 | "for plain `root`, every root-made seat of `c`" | RN, `root --root-letters B,D --held @0`: "EMERGENCY. Whoever holds the root plate can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first." | O | FJ3 | fj3_verdict_root | |
-| §5f | L23447 | "the smallest minimal signing set within `T_c` of that path (ties: the lowest seat numbers), joined as a list" | (plan step O, lesson (a): <letters>' tie and <what>'s " or " join of three) N, `signer@2 signer@1 signer@0 --held none`: "EMERGENCY. Whoever holds the signer holding F or the signer holding C or the signer holding B can spend shape 0 now without anyone else: B and C together meet its threshold. Sweep shape 0 first.", the next line "Whoever holds the signer holding F or the signer holding C or the signer holding B can also spend shape 1 now: B alone meets its threshold." | O | FJ3 | fj3_verdict_letters_tie | |
+| §5f | L23447 | "the smallest minimal signing set within `T_c` of that path (ties: the lowest seat numbers" | (plan step O, lesson (a): <letters>' tie and <what>'s " or " join of three) N, `signer@2 signer@1 signer@0 --held none`: "EMERGENCY. Whoever holds the signer holding F or the signer holding C or the signer holding B can spend shape 0 now without anyone else: B and C together meet its threshold. Sweep shape 0 first.", the next line "Whoever holds the signer holding F or the signer holding C or the signer holding B can also spend shape 1 now: B alone meets its threshold." | O | FJ3 | fj3_verdict_letters_tie | |
+| §5f | L24292 | "the smallest minimal signing set within `T_c` of that path" | (FIX_xr_lost_bound (a), s13 I-1) `tr(NUMS,multi_a(16,@0…@31))` (32 seats, `--same-seed`), `lost::openings` of seats @1 … @31: answers within 60 s, signers @1 … @16 (before the fix: no answer in 60 s; the CLI ran out of memory, exit 134) | A | XRLB | fj3_lost_bound_openings_32_seats | |
+| §5f | L24292 | "the smallest minimal signing set within `T_c` of that path" | (FIX_xr_lost_bound (a), s13 I-1) `tr(NUMS,thresh(2,multi_a(16,@0…@30),a:pk(@31),sln:older(100)))` (32 seats, `--same-seed --hot-cold-seed`; a path of quorum `Quorum::Over`), `lost::openings` of seats @1 … @31: answers within 60 s with a set | A | XRLB | fj3_lost_bound_over_openings_32_seats | |
+| §5f | L24293 | "past 4,096 candidate sets of the fewest size, the set left by dropping seats from the highest while the rest still sign with that many" | (FIX_xr_lost_bound (a)) `tr(NUMS,and_v(v:multi_a(1,@0…@15),multi_a(10,@16…@31)))` (32 seats, `--same-seed`; no path of quorum `Quorum::Sets`; the first 4,096 11-seat sets in seat order do not sign), `lost::openings` of every seat: within 60 s, signers @0, @16 … @25 (dropping from the lowest would give @15, @22 … @31; before the fix: no answer in 60 s) | A | XRLB | fj3_lost_bound_tie_past_cap | |
+| §5f | L24293 | "past 4,096 candidate sets of the fewest size, the set left by dropping seats from the highest while the rest still sign with that many" | (FIX_xr_lost_bound (a), whole-diff s2 I-1) `tr(NUMS,thresh(1,multi_a(16,@0…@28),a:multi_a(3,@29…@31)))` (32 seats, `--same-seed`; no path of quorum `Quorum::Sets`), `lost::openings` of every seat: within 60 s, signers @29, @30, @31 (the fewest signing set; dropping while the rest merely sign would leave {@0 … @15}; the base gives the same set in 1.5 s: a kill row for the greedy's "with that many", not a RED) | A | XRLB | fj3_lost_bound_tie_past_cap_fewest | |
+| §5f | L24293 | "past 4,096 candidate sets of the fewest size, the set left by dropping seats from the highest while the rest still sign with that many" | (FIX_xr_lost_bound (a), review r1 I-1) a 32-seat card made by `mr create --same-seed` with shape 0 `tr(NUMS,multi_a(2,@0…@31))` and shape 1 `tr(NUMS,thresh(1,multi_a(4,@1…@20),a:and_b(pk(@0),a:multi_a(3,@21…@31))))` (shape 1's card seats are not its local order), `lost::openings` of shape 1 with every seat: signers @1 … @4 (the base answered {@0, @21, @22, @23} in 20 ms: the lowest-seats set is candidate 4,331 in seat order, past the 4,096, so the greedy set is printed) | A | XRLB | fj3_lost_bound_tie_past_cap_renumbered | |
+| §5f | L24316 | "the smallest minimal signing set within `T_c` of that path (ties: the lowest seat numbers; on a path of more than 4,096 signing sets" | (FIX_xr_lost_bound (a), whole-diff s2) a 30-seat card made by `mr create --same-seed` with shape 0 `tr(NUMS,multi_a(2,@0…@29))` and shape 1 `tr(NUMS,thresh(1,multi_a(4,@1…@20),a:and_b(pk(@0),a:multi_a(3,@21…@29))))` (more than 4,096 key sets; the lowest-seats signing set is candidate 3,571 in seat order, before the 4,096), `lost::openings` of shape 1 with every seat: signers @0, @21, @22, @23 (the greedy would give @1 … @4) | A | XRLB | fj3_lost_bound_walk_later_combination | |
+| §6 | L26418 | "A `tr()` key path is a lockless path of its internal key" | (FIX_xr_lost_bound (a), whole-diff s2) `tr(@0,pk(@1))` (2 seats), `Evaluator::min_signers_within` of the key path with seat @1 only: no answer; with @0 only: 1; of the script path with @0 only: no answer; with @1 only: 1 | A | XRLB | fj3_lost_bound_internal_key_gone | |
 | §5f | L23370 | "on the time axis, at time <t> (≈ <date>)" | (plan step O, lesson (a): every opening and until form; plan decision O-D4) each `signer@1 --held @0`: NB, "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000 (shape 0)."; BO, the same with "until height 1,001,000, and 52560 blocks after each deposit (shape 0)."; NT, the same with "until time 1,950,000,000 (≈ 2031-10-17) (shape 0)."; NAB, the line after "EMERGENCY. Whoever holds the signer holding C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first." is "Shape 0 opens to them at height 1,001,000, and 52560 blocks after each deposit."; NR, "EMERGENCY. Whoever holds the signer holding C can spend every deposit to shape 0 older than 4 days now without anyone else: C alone meets its threshold. Sweep shape 0 first." | O | FJ3 | fj3_verdict_opening_forms | |
 | §5f | L23397 | "then the card's order, then the shape number" | (plan step O, lesson (b): the sweep order's tie across cards) HN1 positional with `--card <HN's strings>`, `signer@0 --held @1`: in this order, "EMERGENCY. Whoever holds the signer holding B can spend shape 0 of card <dHN1> now without anyone else: B alone meets its threshold. Sweep shape 0 of card <dHN1> first.", then "Whoever holds the signer holding B can also spend shape 1 of card <dHN1> now: B alone meets its threshold.", the same for shape 0 of card <dHN>, and for shape 1 of card <dHN>; "sweep order: shape 0 of card <dHN1>, shape 1 of card <dHN1>, shape 0 of card <dHN> and shape 1 of card <dHN>" | O | FJ3 | fj3_verdict_sweep_order_ties | |
 | §5f | L23515 | "when the live chain's hot seat is a compromised seat because its parent seed is compromised, or `hot` is named plain" | (plan step O, lesson (a): a letter item, and both triggers at once; plan decision O-D3) HS, `signer@E --held @0`: "your hot wallet's seed is a child of E: sweep it first; it needs no other key"; HN, `hot signer@0 --held @1`: exactly one line starts "your hot wallet's seed", and it is "your hot wallet's seed is a child of B: sweep it first; it needs no other key"; HN, `signer@0 --held @1`: that line right after "Whoever holds the signer holding B can also spend shape 1 now: B alone meets its threshold.", and "sweep order: shape 0 and shape 1" right after it (first among the actions); (J3 plan review r1 L I-2: the plain-`root` trigger) HN, `root --root-letters B --held @1`: exit 0, "your hot wallet's seed is a child of B: sweep it first; it needs no other key" | O | FJ3 | fj3_verdict_at40_forms | |
```

## 2. Item B (Important, s13 I-1 fix (b)): AT48's `<letters>` walked lazily, at most 4,096 sets, cut past 9

### 2.1 What the holder sees

AT48's fourth text, "With <letters> as well (from their holders or the estate), you can sweep
all of it now by its <path> path." ("sweep it now" on the second form), changes in its
`<letters>` only, and only when 10 or more sets of the fewest size sign (architect ruling 1):

1. 9 sets or fewer: every set, as today. Before and after, the same line. A 10-seat
   `tr(NUMS,multi_a(1,@0…@9))` (letters A … J), `ms1@0 --held none`:
   "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or J as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J} path."
2. 10 to 4,095 sets: the first 8, then " or one of <k> other sets of <d> seats", <k> the number
   of the others with thousands separators; one seat per set: " or one of <k> other seats"
   (architect ruling 2). Measured lines (section 4, rows 6-8; "before" is the base's line, run
   with the base code):
   - 11 seats, `tr(NUMS,multi_a(1,@0…@10))`, `ms1@0 --held none` (10 sets of 1 seat).
     Before: "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or J or K as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J, K} path."
     After: "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or one of 2 other seats as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J, K} path."
   - 15 seats, `tr(NUMS,multi_a(5,@0…@14))`, `ms1@0 --held none` (2,002 sets of 5 seats).
     Before: "you cannot sweep shape 0 now with the seeds you hold. With B, C, D, E and F or B, C, D, E and G or … (all 2,002 sets; the line is 40,224 characters) … or K, L, M, N and O as well (from their holders or the estate), you can sweep it now by its 5 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O} path."
     After: "you cannot sweep shape 0 now with the seeds you hold. With B, C, D, E and F or B, C, D, E and G or B, C, D, E and H or B, C, D, E and I or B, C, D, E and J or B, C, D, E and K or B, C, D, E and L or B, C, D, E and M or one of 1,994 other sets of 5 seats as well (from their holders or the estate), you can sweep it now by its 5 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O} path."
   - 16 seats, `tr(NUMS,multi_a(8,@0…@15))` (`Quorum::Groups`), `ms1@0 --held @1,@2,@3,@4,@5,@6` (36 sets of 2 seats).
     Before: "you cannot sweep shape 0 now with the seeds you hold. With H and I or H and J or H and K or H and L or H and M or H and N or H and O or H and P or I and J or … (all 36 sets) … or O and P as well (from their holders or the estate), you can sweep it now by its 8 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path."
     After: "you cannot sweep shape 0 now with the seeds you hold. With H and I or H and J or H and K or H and L or H and M or H and N or H and O or H and P or one of 28 other sets of 2 seats as well (from their holders or the estate), you can sweep it now by its 8 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path."
3. 4,096 sets found (the walk stops there): " or one of at least 4,088 other sets of <d> seats".
   32 seats, `tr(NUMS,multi_a(16,@0…@31))` (`--same-seed`: seats j and j + 16 one seed, so
   `ms1@0` makes @0 and @16 the thief's), `ms1@0 --held none`.
   Before: no line; the verb does not answer within 60 s (row 9; s13 measured exit 134 after
   169 s under the 6 GB cap, empty stdout).
   After: "you cannot sweep shape 0 now with the seeds you hold. With B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and B or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and C or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and D or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and E or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and F or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and G or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and H or B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and I or one of at least 4,088 other sets of 16 seats as well (from their holders or the estate), you can sweep it now by its 16 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path."
   (The letter that repeats, "… P and B", is the second seat of seed B: the s13 "a letter twice
   in a list" Nit, not in this FIX.)

The 4,096 cap is on sets found, not on tests made (the architect's condition): the walk tests
d-subsets in seat order until 4,096 sign or the subsets end, so it never stops with 8 or fewer
found while more exist. With exactly 9 sets all 9 print; k = 1 never prints.

The older-epoch line (§5f *Paths*) compares AT48's line member by member through
`shortfall_at`, which calls the same `fewest_with`; it now compares the cut lines, as it
compares any line.

### 2.2 Spec delta

§5f **AT48**, the `<letters>` paragraph (`design/SPEC_refugium_mr1.md` L24672-24678 at the
base, L24674-24680 after block A-spec): after "joined by " or " (plan-owned erratum,
J3-PLAN-OPEN Q8, option A)." the architect's sentence (ruling 1, verbatim): "When 10 or more
sets of that fewest size sign such a path, only the first 8 print, then " or one of <k> other
sets of <d> seats" (" or one of <k> other seats" when <d> is 1), <d> that fewest size and <k> the
number of the others, with thousands separators; at most 4,096 such sets are found, in that
order, and when 4,096 are, <k> is "at least 4,088"."

**Block `B-spec`** (`git apply`):

```diff
diff --git i/design/SPEC_refugium_mr1.md w/design/SPEC_refugium_mr1.md
index 70b702af..6fd75775 100644
--- i/design/SPEC_refugium_mr1.md
+++ w/design/SPEC_refugium_mr1.md
@@ -24677,7 +24677,12 @@ in card seats: each set's letters joined as a list (§5d's join: "B and
 C", "B, C and F"), and, when several sets of that fewest size sign such
 a path, the sets in ascending order of their card seats (compared seat
 by seat, lowest first) joined by " or " (plan-owned erratum,
-J3-PLAN-OPEN Q8, option A).
+J3-PLAN-OPEN Q8, option A). When 10 or more sets of that fewest size
+sign such a path, only the first 8 print, then " or one of <k> other
+sets of <d> seats" (" or one of <k> other seats" when <d> is 1), <d>
+that fewest size and <k> the number of the others, with thousands
+separators; at most 4,096 such sets are found, in that order, and when
+4,096 are, <k> is "at least 4,088".
 
 After the first line that printed the `mr member` command (the
 older-epoch line included; review r2 I-2), one line:
```

### 2.3 Code delta

- `crates/mr-codec/src/paths.rs`: the counting walk `signs` takes a set `free`: a key of `free`
  signs and counts 0, a `multi`'s k counts k less its keys in `free` (never below 0), the
  taproot internal key likewise. `signing_states` passes the empty set, so every existing caller
  counts as before. New `pub(crate) fn Evaluator::min_extra_signers_within(s, p, g, free)`: the
  fewest seats of `g` outside `free` that, with `free`, sign path `p` (`None` as
  `min_signers_within` gives it, past the same limits).
- `crates/mr-codec/src/lost.rs` `fewest_with`, past the `Quorum::Sets` arm (unchanged; it holds
  at most 4,096 sets already): d is `min_extra_signers_within` over the candidates and `u`, `u`
  free, so no smaller size is tried (with `u` empty it equals AT38's m; with `u` given, the
  rows' `--held @1 … @6` case, `min_signers_within` alone would give 8 where the answer is 2:
  plant P2); then the new `fewest_walk` (review r1 I-2) pushes the d-subsets of the candidates
  that sign with `u`, in seat order, stopping at 4,096 kept: a prefix is kept only while
  `min_extra_signers_within` (the prefix and `u` free, over them and the candidates after the
  prefix) says some d-subset holding it signs, so every prefix tried leads to a set kept. The
  `subsets` helper has no caller left and is removed; item A's two comments that named it say
  "lexicographic order", and `smallest_within`'s doc comment states item A's rule.
  `Shortfall::alternatives`' doc says "at most `MAX_KEY_SETS` of them (the first, in that order)",
  and `lost::shortfall`'s doc (which said "every alternative of that size on that path") says
  "the alternatives of that size on that path, at most [`crate::paths::MAX_KEY_SETS`] of them
  (the first, in order)" (review r1 M-1). `next_combination` stays, for item A.
- `crates/mr-codec/src/lost_text.rs` `h_letters`: 10 or more sets print the first 8 joined as
  today, then " or one of <k> other seats" (sets of one seat) or " or one of <k> other sets of
  <d> seats", <k> `tip::fmt_int(F − 8)`, or "at least 4,088" when F = `MAX_KEY_SETS` (architect:
  "the printer prints "at least" iff `alternatives.len() == MAX_KEY_SETS`"; no new field, no
  sentinel).

**Block `B-code`** (`git apply`):

```diff
diff --git i/crates/mr-codec/src/lost.rs w/crates/mr-codec/src/lost.rs
index 9e45695a..fa705e60 100644
--- i/crates/mr-codec/src/lost.rs
+++ w/crates/mr-codec/src/lost.rs
@@ -1001,7 +1001,8 @@ pub fn shape_seats(card: &Card, k: usize) -> BTreeSet<u8> {
 #[derive(Debug, Clone, PartialEq, Eq)]
 pub struct Shortfall {
     /// Every alternative of that size, card seats, each once, in order
-    /// (by seats); `[{}]` when \<U\> alone signs such a path.
+    /// (by seats), at most [`crate::paths::MAX_KEY_SETS`] of them (the
+    /// first, in that order); `[{}]` when \<U\> alone signs such a path.
     pub alternatives: Vec<BTreeSet<u8>>,
     /// The member's epoch e_s of the path.
     pub epoch: u64,
@@ -1020,10 +1021,10 @@ pub struct Shortfall {
 /// over the paths whose opening is now at the members (e_s, s), s each
 /// slot (spec §5f *Paths*: \<U\>'s "With \<letters\>" clause reads them
 /// there): the path needing the fewest seats of `draw` (ties: the lower
-/// slot, then the path's order in `member_key_sets`), with every
-/// alternative of that size on that path (as `member --for-spend`'s
-/// shortfall lists every nearest set of one path); `None` when no such
-/// path can be signed with `draw`.
+/// slot, then the path's order in `member_key_sets`), with the
+/// alternatives of that size on that path, at most
+/// [`crate::paths::MAX_KEY_SETS`] of them (the first, in order); `None`
+/// when no such path can be signed with `draw`.
 pub fn shortfall(
     card: &Card,
     k: usize,
@@ -1208,30 +1209,15 @@ fn signs_by_tree(
         .is_some()
 }
 
-/// The `d`-subsets of `items` (ascending), in lexicographic order.
-fn subsets(items: &[u8], d: usize) -> Vec<BTreeSet<u8>> {
-    if d == 0 {
-        return vec![BTreeSet::new()];
-    }
-    let mut out = Vec::new();
-    for (i, x) in items.iter().enumerate() {
-        if items.len() - i < d {
-            break;
-        }
-        for mut rest in subsets(&items[i + 1..], d - 1) {
-            rest.insert(*x);
-            out.push(rest);
-        }
-    }
-    out
-}
-
 /// The smallest minimal signing set of `path` within the card seats
 /// `seats` (ties: the lowest seat numbers): the first of its
 /// [`Quorum::Sets`] within `seats` (they are ordered by size, then by
 /// seats); past `MAX_KEY_SETS` ([`Quorum::Groups`], [`Quorum::Over`]),
-/// the first subset of `seats` among the path's keys, by size then seats,
-/// that signs it by the tree. `None` when `seats` do not sign it.
+/// the first subset of `seats` among the path's keys, by seats, of the
+/// fewest seats that sign it by the tree, among the first `MAX_KEY_SETS`
+/// subsets of that size; past those, the set left by dropping seats from
+/// the highest while the rest still sign with that many (spec §5f
+/// *AT38*). `None` when `seats` do not sign it.
 fn smallest_within(
     ev: &crate::eval::Evaluator,
     map: &crate::paths::CardSeatMap,
@@ -1251,7 +1237,7 @@ fn smallest_within(
         .min_signers_within(s, path, &map.set_to_local(&all))
         .ok()
         .flatten()?;
-    // The m-subsets one at a time, in `subsets`' order, at most
+    // The m-subsets one at a time, in lexicographic order, at most
     // MAX_KEY_SETS of them; past that, the greedy smallest set.
     let mut idx: Vec<usize> = (0..m).collect();
     for _ in 0..crate::paths::MAX_KEY_SETS {
@@ -1297,8 +1283,11 @@ fn next_combination(idx: &mut [usize], n: usize) -> bool {
 }
 
 /// The fewest seats of `draw` that with `u` sign `path`, every
-/// alternative of that size (in order); `None` when `u` and `draw`
-/// together do not sign it.
+/// alternative of that size (in order), at most [`MAX_KEY_SETS`] of them
+/// (the first, in that order; spec §5f *AT48*'s \<letters\>); `None` when
+/// `u` and `draw` together do not sign it.
+///
+/// [`MAX_KEY_SETS`]: crate::paths::MAX_KEY_SETS
 fn fewest_with(
     ev: &crate::eval::Evaluator,
     map: &crate::paths::CardSeatMap,
@@ -1323,13 +1312,66 @@ fn fewest_with(
         .filter(|x| !u.contains(x))
         .copied()
         .collect();
-    (0..=cand.len()).find_map(|d| {
-        let alts: Vec<BTreeSet<u8>> = subsets(&cand, d)
-            .into_iter()
-            .filter(|a| signs_by_tree(ev, map, s, path, &a.union(u).copied().collect()))
-            .collect();
-        (!alts.is_empty()).then_some(alts)
-    })
+    let all: BTreeSet<u8> = cand.iter().chain(u.iter()).copied().collect();
+    // The fewest seats of `cand` that with `u` sign, read from the tree in
+    // one pass (the seats of `u` not counted), so no smaller size is tried.
+    let d = ev.min_extra_signers_within(s, path, &map.set_to_local(&all), &map.set_to_local(u))?;
+    // The d-subsets that sign, in lexicographic order, at most MAX_KEY_SETS
+    // of them: a prefix is kept only while some d-subset that holds it
+    // signs (read from the tree, the prefix and `u` free, over it and the
+    // seats after it), so every prefix tried leads to a set kept.
+    let mut alts: Vec<BTreeSet<u8>> = Vec::new();
+    fewest_walk(
+        ev,
+        map,
+        s,
+        path,
+        &cand,
+        u,
+        d,
+        &mut BTreeSet::new(),
+        0,
+        &mut alts,
+        crate::paths::MAX_KEY_SETS,
+    );
+    (!alts.is_empty()).then_some(alts)
+}
+
+/// [`fewest_with`]'s walk: every d-subset of `cand` that holds `pre`, takes
+/// its other seats from `cand[from..]` and signs with `u`, in
+/// lexicographic order, pushed to `alts` until it holds `cap`.
+#[allow(clippy::too_many_arguments)]
+fn fewest_walk(
+    ev: &crate::eval::Evaluator,
+    map: &crate::paths::CardSeatMap,
+    s: usize,
+    path: &Path,
+    cand: &[u8],
+    u: &BTreeSet<u8>,
+    d: usize,
+    pre: &mut BTreeSet<u8>,
+    from: usize,
+    alts: &mut Vec<BTreeSet<u8>>,
+    cap: usize,
+) {
+    if pre.len() == d {
+        alts.push(pre.clone());
+        return;
+    }
+    for i in from..cand.len() {
+        if cand.len() - i < d - pre.len() || alts.len() == cap {
+            return;
+        }
+        pre.insert(cand[i]);
+        let free: BTreeSet<u8> = pre.union(u).copied().collect();
+        let g: BTreeSet<u8> = free.iter().chain(&cand[i + 1..]).copied().collect();
+        let need =
+            ev.min_extra_signers_within(s, path, &map.set_to_local(&g), &map.set_to_local(&free));
+        if need.is_some_and(|x| x <= d - pre.len()) {
+            fewest_walk(ev, map, s, path, cand, u, d, pre, i + 1, alts, cap);
+        }
+        pre.remove(&cand[i]);
+    }
 }
 
 // ---- step G: a path's keys in the shape summary's words (spec §5f AT43's <path>) ----
diff --git i/crates/mr-codec/src/lost_text.rs w/crates/mr-codec/src/lost_text.rs
index 2263c530..85625eaa 100644
--- i/crates/mr-codec/src/lost_text.rs
+++ w/crates/mr-codec/src/lost_text.rs
@@ -9,9 +9,18 @@
 /// path whose opening is now, in card seats": each set's letters joined as
 /// a list (§5d's join), and several sets of that fewest size, in ascending
 /// order of their card seats, joined by " or " (J3-PLAN-OPEN Q8, A;
-/// `letters` the card's seat map).
+/// `letters` the card's seat map); 10 or more sets: the first 8, then " or
+/// one of \<k\> other sets of \<d\> seats" (" or one of \<k\> other
+/// seats" when \<d\> is 1), \<k\> "at least 4,088" when
+/// [`crate::paths::MAX_KEY_SETS`] sets are given.
 pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
-    alternatives
+    let f = alternatives.len();
+    let shown = if f >= 10 {
+        &alternatives[..8]
+    } else {
+        alternatives
+    };
+    let mut text = shown
         .iter()
         .map(|v| {
             let w: Vec<char> = v
@@ -25,7 +34,20 @@ pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]
             crate::seeds::and_list(&w)
         })
         .collect::<Vec<String>>()
-        .join(" or ")
+        .join(" or ");
+    if f >= 10 {
+        let max = crate::paths::MAX_KEY_SETS;
+        let k = if f == max {
+            format!("at least {}", crate::tip::fmt_int((max - 8) as i128))
+        } else {
+            crate::tip::fmt_int((f - 8) as i128)
+        };
+        match alternatives[0].len() {
+            1 => text.push_str(&format!(" or one of {k} other seats")),
+            d => text.push_str(&format!(" or one of {k} other sets of {d} seats")),
+        }
+    }
+    text
 }
 
 // ---- step V: the verb's refusals, the retired-card warnings, AT36, AT37 ----
diff --git i/crates/mr-codec/src/paths.rs w/crates/mr-codec/src/paths.rs
index 5a949492..11e226a5 100644
--- i/crates/mr-codec/src/paths.rs
+++ w/crates/mr-codec/src/paths.rs
@@ -1274,7 +1274,7 @@ pub(crate) fn signing_states(
     held: &BTreeSet<u8>,
     id_limit: u32,
 ) -> Result<Signs, CountingFailure> {
-    signs(tree, path, held, id_limit)
+    signs(tree, path, held, &BTreeSet::new(), id_limit)
 }
 
 impl Evaluator {
@@ -1320,17 +1320,29 @@ fn signs_cross(a: &Signs, b: &Signs) -> Result<Signs, CountingFailure> {
 
 /// The shared counting walk. Bounds apply to every intermediate prefix/count
 /// state, exactly as the earlier unrestricted collapsed walker checks them.
-fn signs(n: &ENode, p: &Path, g: &BTreeSet<u8>, limit: u32) -> Result<Signs, CountingFailure> {
+/// A seat of `free` (within `g`) signs and is not counted.
+fn signs(
+    n: &ENode,
+    p: &Path,
+    g: &BTreeSet<u8>,
+    free: &BTreeSet<u8>,
+    limit: u32,
+) -> Result<Signs, CountingFailure> {
     let on = n.id >= limit || p.leaves.contains(&n.id);
     let one = |locks: BTreeSet<u32>, c: usize| Ok(Signs::from([(locks, c)]));
     let none = || Ok(Signs::new());
-    let rec = |c: &ENode| signs(c, p, g, limit);
+    let rec = |c: &ENode| signs(c, p, g, free, limit);
+    let cost = |i: &u8| usize::from(!free.contains(i));
     match &n.body {
-        EBody::KeyArg { index } if on && g.contains(index) => one(BTreeSet::new(), 1),
+        EBody::KeyArg { index } if on && g.contains(index) => one(BTreeSet::new(), cost(index)),
         EBody::MultiKeys { k, indices }
             if on && indices.iter().filter(|x| g.contains(x)).count() >= usize::from(*k) =>
         {
-            one(BTreeSet::new(), usize::from(*k))
+            let gratis = indices
+                .iter()
+                .filter(|x| g.contains(x) && free.contains(x))
+                .count();
+            one(BTreeSet::new(), usize::from(*k).saturating_sub(gratis))
         }
         EBody::Hash256(_) | EBody::Hash160(_) if on => one(BTreeSet::new(), 0),
         EBody::Lock(_) if on => one(BTreeSet::from([n.id]), 0),
@@ -1348,7 +1360,7 @@ fn signs(n: &ENode, p: &Path, g: &BTreeSet<u8>, limit: u32) -> Result<Signs, Cou
             let mut out = Signs::new();
             if let InternalKey::Slot(i) = internal_key {
                 if p.key_path && p.leaves.contains(&n.id) && g.contains(i) {
-                    out.insert(BTreeSet::new(), 1);
+                    out.insert(BTreeSet::new(), cost(i));
                 }
             }
             if let Some(t) = t {
@@ -1411,6 +1423,23 @@ impl Evaluator {
             Err(CountingFailure::Limit | CountingFailure::UnsupportedTree) => Ok(None),
         }
     }
+
+    /// The fewest seats of `g` outside `free` that, with the seats of
+    /// `free` (within `g`), sign path `p` of slot `s`, read from the tree
+    /// as [`Evaluator::min_signers_within`] reads it (a seat of `free`
+    /// signs and is not counted); `None` when `g` cannot sign it, or past
+    /// the same limits.
+    pub(crate) fn min_extra_signers_within(
+        &self,
+        s: usize,
+        p: &Path,
+        g: &BTreeSet<u8>,
+        free: &BTreeSet<u8>,
+    ) -> Option<usize> {
+        let tree = self.shape_tree(s).ok()?;
+        let counts = signs(tree, p, g, free, self.template_id_limit()).ok()?;
+        counts.get(&lock_nodes(p)).copied()
+    }
 }
 
 /// Every multi fragment of a tree: node id → (k, seats).
```

### 2.4 New rows

In `fj3_lost_bound.rs`: `fj3_lost_bound_shortfall_32_seats` (the s13 row
`xr_s13_lost_shortfall_bounded_at_32_seats`, renamed; it also asserts the 4,096 sets and the
first two in seat order), `fj3_lost_bound_shortfall_sparse_32_seats` (review r1 I-2: the
32-seat card `tr(NUMS,and_v(v:multi_a(1,@0…@15),multi_a(13,@16…@31)))`, `--same-seed`, whose
path has 16·C(16,13) = 8,960 minimal sets so is not `Quorum::Sets`; `shortfall` with the draw
every seat but @0 and @16 has d = 14, and only 15·C(15,13) = 1,575 of the C(30,14) =
145,422,675 14-subsets sign: it asserts 1,575 alternatives, the first {@1, @17 … @29}, within
60 s), `fj3_lost_bound_shortfall_held_key` (review r1 M-3: `and_v(v:pk(@0),multi_a(8,@1…@16))`,
17 seats; `shortfall` with seats {@0, @2 … @7} held and the draw {@8 … @16} gives 36
alternatives, the first {@8, @9}: a held single key on a path past the cap) and five AT48 rows
through the verb, each run killed past 60 s:
`fj3_at48_letters_nine_in_full` (form 1, control: 9 sets in full, PASS on the base),
`fj3_at48_letters_cut_one_seat` (10 sets of one seat), `fj3_at48_letters_cut_thousands`
(2,002 sets, `Quorum::Sets`: "1,994"), `fj3_at48_letters_cut_held_seats` (`Quorum::Groups` with
seats held: the walk with `u` not empty) and `fj3_at48_letters_cut_at_cap` (32 seats: "at least
4,088"). Each asserts AT48's one line exactly.

**Block `B-tests`** (`git apply`):

```diff
diff --git i/crates/mr-cli/tests/fj3_lost_bound.rs w/crates/mr-cli/tests/fj3_lost_bound.rs
index 2e393ed9..a9e7c54c 100644
--- i/crates/mr-cli/tests/fj3_lost_bound.rs
+++ w/crates/mr-cli/tests/fj3_lost_bound.rs
@@ -6,12 +6,14 @@
 //! card is `tr(NUMS, …)`, made by `mr create`, seat j the seed tagged
 //! j % 16, with `--same-seed` past 16 seats (a seed at seats j and j + 16).
 
+use crate::fj3_common::h_at48_lines;
 use crate::m11_common::*;
 use crate::m13a_common as c13;
 use mr_codec::Network;
 use mr_codec::corpus_m10a::SeedSpec;
-use mr_codec::lost::{At, openings};
+use mr_codec::lost::{At, openings, shortfall};
 use std::collections::BTreeSet;
+use std::process::{Command, Output, Stdio};
 use std::time::Duration;
 
 const NUMS: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";
@@ -180,3 +182,149 @@ fn fj3_lost_bound_tie_past_cap_renumbered() {
     });
     assert_eq!(o, Some((1..5u8).collect()));
 }
+
+#[test]
+fn fj3_lost_bound_shortfall_32_seats() {
+    let (card, _) = card(&format!("multi_a(16,{})", keys(0, 32)), 32);
+    let draw: BTreeSet<u8> = (0..32u8).collect();
+    let x = within("lost::shortfall on a 32-seat multi_a(16) card", move || {
+        shortfall(&card, 0, &BTreeSet::new(), &draw, tip())
+    })
+    .expect("the seats sign the multi_a");
+    assert_eq!(x.alternatives.len(), mr_codec::paths::MAX_KEY_SETS);
+    assert_eq!(x.alternatives[0], (0..16u8).collect::<BTreeSet<u8>>());
+    assert_eq!(
+        x.alternatives[1],
+        (0..15u8).chain([16]).collect::<BTreeSet<u8>>(),
+        "in ascending order of their seats"
+    );
+}
+
+#[test]
+fn fj3_lost_bound_shortfall_sparse_32_seats() {
+    let body = format!(
+        "and_v(v:multi_a(1,{}),multi_a(13,{}))",
+        keys(0, 16),
+        keys(16, 32)
+    );
+    let (card, _) = card(&body, 32);
+    let draw: BTreeSet<u8> = (1..32u8).filter(|j| *j != 16).collect();
+    let x = within("lost::shortfall on a sparse 32-seat card", move || {
+        shortfall(&card, 0, &BTreeSet::new(), &draw, tip())
+    })
+    .expect("the seats sign the path");
+    assert_eq!(x.alternatives.len(), 1575);
+    assert_eq!(
+        x.alternatives[0],
+        [1u8].into_iter().chain(17..30).collect::<BTreeSet<u8>>()
+    );
+}
+
+#[test]
+fn fj3_lost_bound_shortfall_held_key() {
+    let body = format!("and_v(v:pk(@0),multi_a(8,{}))", keys(1, 17));
+    let (card, _) = card(&body, 17);
+    let u: BTreeSet<u8> = [0u8, 2, 3, 4, 5, 6, 7].into_iter().collect();
+    let draw: BTreeSet<u8> = (8..17u8).collect();
+    let x = within("lost::shortfall with a held single key", move || {
+        shortfall(&card, 0, &u, &draw, tip())
+    })
+    .expect("the seats sign the path");
+    assert_eq!(x.alternatives.len(), 36, "{:?}", x.alternatives.first());
+    assert_eq!(
+        x.alternatives[0],
+        [8u8, 9].into_iter().collect::<BTreeSet<u8>>()
+    );
+}
+
+/// `mr lost-or-stolen <strings> <items> --network testnet --height H
+/// --time T`, killed past [`BOUND`] (the row then fails).
+fn los_within(strings: &[String], items: &str) -> Output {
+    let mut a: Vec<String> = vec!["lost-or-stolen".to_owned()];
+    a.extend(strings.iter().cloned());
+    a.extend(items.split_whitespace().map(str::to_owned));
+    a.extend(["--network".to_owned(), "testnet".to_owned()]);
+    a.extend(tip_args());
+    let child = Command::new(env!("CARGO_BIN_EXE_mr"))
+        .args(&a)
+        .stdout(Stdio::piped())
+        .stderr(Stdio::piped())
+        .spawn()
+        .expect("run mr");
+    let pid = child.id();
+    let (tx, rx) = std::sync::mpsc::channel();
+    std::thread::spawn(move || {
+        let _ = tx.send(child.wait_with_output());
+    });
+    match rx.recv_timeout(BOUND) {
+        Ok(o) => o.expect("mr's output"),
+        Err(_) => {
+            let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
+            panic!("mr lost-or-stolen did not answer within 60 s")
+        }
+    }
+}
+
+/// AT48's one line of a run (one compromised shape).
+#[track_caller]
+fn at48(o: &Output) -> String {
+    assert_eq!(o.status.code(), Some(0), "{}", all(o));
+    let v = h_at48_lines(o);
+    assert_eq!(v.len(), 1, "{}", all(o));
+    v[0].clone()
+}
+
+// ---- AT48's <letters> -------------------------------------------------------
+
+#[test]
+fn fj3_at48_letters_nine_in_full() {
+    let (_, s) = card(&format!("multi_a(1,{})", keys(0, 10)), 10);
+    assert_eq!(
+        at48(&los_within(&s, "ms1@0 --held none")),
+        "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or J as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J} path."
+    );
+}
+
+#[test]
+fn fj3_at48_letters_cut_one_seat() {
+    let (_, s) = card(&format!("multi_a(1,{})", keys(0, 11)), 11);
+    assert_eq!(
+        at48(&los_within(&s, "ms1@0 --held none")),
+        "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or one of 2 other seats as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J, K} path."
+    );
+}
+
+#[test]
+fn fj3_at48_letters_cut_thousands() {
+    let (_, s) = card(&format!("multi_a(5,{})", keys(0, 15)), 15);
+    assert_eq!(
+        at48(&los_within(&s, "ms1@0 --held none")),
+        "you cannot sweep shape 0 now with the seeds you hold. With B, C, D, E and F or B, C, D, E and G or B, C, D, E and H or B, C, D, E and I or B, C, D, E and J or B, C, D, E and K or B, C, D, E and L or B, C, D, E and M or one of 1,994 other sets of 5 seats as well (from their holders or the estate), you can sweep it now by its 5 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O} path."
+    );
+}
+
+#[test]
+fn fj3_at48_letters_cut_held_seats() {
+    let (_, s) = card(&format!("multi_a(8,{})", keys(0, 16)), 16);
+    assert_eq!(
+        at48(&los_within(&s, "ms1@0 --held @1,@2,@3,@4,@5,@6")),
+        "you cannot sweep shape 0 now with the seeds you hold. With H and I or H and J or H and K or H and L or H and M or H and N or H and O or H and P or one of 28 other sets of 2 seats as well (from their holders or the estate), you can sweep it now by its 8 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path."
+    );
+}
+
+#[test]
+fn fj3_at48_letters_cut_at_cap() {
+    let (_, s) = card(&format!("multi_a(16,{})", keys(0, 32)), 32);
+    let first = "B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and";
+    let sets: Vec<String> = ["B", "C", "D", "E", "F", "G", "H", "I"]
+        .iter()
+        .map(|l| format!("{first} {l}"))
+        .collect();
+    assert_eq!(
+        at48(&los_within(&s, "ms1@0 --held none")),
+        format!(
+            "you cannot sweep shape 0 now with the seeds you hold. With {} or one of at least 4,088 other sets of 16 seats as well (from their holders or the estate), you can sweep it now by its 16 of {{A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P}} path.",
+            sets.join(" or ")
+        )
+    );
+}
```

### 2.5 TRACE rows

Seven rows after `fj3_at48_no_path` (Phase `XRLB`, section 7).

**Block `B-trace`** (`git apply`):

```diff
diff --git i/design/TRACE_mr_v0_1.md w/design/TRACE_mr_v0_1.md
index 9bbb8a6e..3a887841 100644
--- i/design/TRACE_mr_v0_1.md
+++ w/design/TRACE_mr_v0_1.md
@@ -6998,6 +6998,13 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L23390 | "then sweep it with `mr member <c's strings> --network <net>" | (run what you print) `fj3_at48_text`'s command (with `--for-spend --compromised`, review r3 I-4) with E = 0, S = 0, THEIR_SEEDS = "<seed D's words>", KIT_PLATES = HN's mk1 plates for seats @0 and @2, round 0 (the plates the `mk encode` commands of HN's "kit mk1 plate for seat @0" and "@2" lines print; Bob's kit, heir:D, holds both), one quoted value each and no KIT_SEAT_CHECKS: exit 0; its path list names @1's path with "your seeds sign it"; its stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend" (review r3 I-4) | P | FJ3 | fj3_at48_member_runs | |
 | §5f | L23398 | "With <letters> as well (from their holders or the estate)" | N, `ms1@2 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B and C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; N, `ms1@2 --held @0`: "… With C as well …" (F, a thief's key, is never suggested) | O | FJ3 | fj3_at48_shortfall | |
 | §5f | L23404 | "No path of it opens to the seeds you hold: tell the holders of its seats." | N, `ms1@2 --held @2`: "you cannot sweep shape 0 now with the seeds you hold. With B or C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; S1P alone, `ms1@0 --held none` (its one seat @0 is the thief's): "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats." | O | FJ3 | fj3_at48_no_path | |
+| §5f | L24684 | "at most 4,096 such sets are found, in that order" | (FIX_xr_lost_bound (b), s13 I-1) `tr(NUMS,multi_a(16,@0…@31))` (32 seats, `--same-seed`), `lost::shortfall` with no seat held and every seat to draw on: answers within 60 s with 4,096 alternatives, the first {@0 … @15}, the second {@0 … @14, @16} (before the fix: no answer in 60 s) | A | XRLB | fj3_lost_bound_shortfall_32_seats | |
+| §5f | L24684 | "at most 4,096 such sets are found, in that order" | (FIX_xr_lost_bound (b), review r1 I-2) `tr(NUMS,and_v(v:multi_a(1,@0…@15),multi_a(13,@16…@31)))` (32 seats, `--same-seed`; a path past `MAX_KEY_SETS` of which only 1,575 14-seat sets sign), `lost::shortfall` with no seat held and the draw every seat but @0 and @16: answers within 60 s with 1,575 alternatives, the first {@1, @17 … @29} (before the walk of section 2.3: 211 s of thread CPU) | A | XRLB | fj3_lost_bound_shortfall_sparse_32_seats | |
+| §5f | L24680 | "When 10 or more sets of that fewest size sign such a path, only the first 8 print" | (FIX_xr_lost_bound (b), control: 9 sets print in full) `tr(NUMS,multi_a(1,@0…@9))` (letters A … J), `ms1@0 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or J as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J} path." | O | XRLB | fj3_at48_letters_nine_in_full | |
+| §5f | L24682 | "(" or one of <k> other seats" when <d> is 1)" | (FIX_xr_lost_bound (b)) `tr(NUMS,multi_a(1,@0…@10))` (letters A … K), `ms1@0 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B or C or D or E or F or G or H or I or one of 2 other seats as well (from their holders or the estate), you can sweep it now by its 1 of {A, B, C, D, E, F, G, H, I, J, K} path." (before the fix: "… or I or J or K as well …") | O | XRLB | fj3_at48_letters_cut_one_seat | |
+| §5f | L24683 | "<k> the number of the others, with thousands separators" | (FIX_xr_lost_bound (b)) `tr(NUMS,multi_a(5,@0…@14))` (letters A … O; quorum `Quorum::Sets`), `ms1@0 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B, C, D, E and F or B, C, D, E and G or B, C, D, E and H or B, C, D, E and I or B, C, D, E and J or B, C, D, E and K or B, C, D, E and L or B, C, D, E and M or one of 1,994 other sets of 5 seats as well (from their holders or the estate), you can sweep it now by its 5 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O} path." (before the fix: all 2,002 sets) | O | XRLB | fj3_at48_letters_cut_thousands | |
+| §5f | L24675 | "the fewest such seats that, with <U>, sign a path whose opening is now" | (FIX_xr_lost_bound (b), the walk with <U> not empty) `tr(NUMS,multi_a(8,@0…@15))` (letters A … P; quorum `Quorum::Groups`), `ms1@0 --held @1,@2,@3,@4,@5,@6`: "you cannot sweep shape 0 now with the seeds you hold. With H and I or H and J or H and K or H and L or H and M or H and N or H and O or H and P or one of 28 other sets of 2 seats as well (from their holders or the estate), you can sweep it now by its 8 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path." (before the fix: all 36 sets) | O | XRLB | fj3_at48_letters_cut_held_seats | |
+| §5f | L24685 | "when 4,096 are, <k> is "at least 4,088"" | (FIX_xr_lost_bound (b), s13 I-1) `tr(NUMS,multi_a(16,@0…@31))` (32 seats, `--same-seed`: seat j and seat j + 16 one seed, letters A … P twice; `ms1@0` makes @0 and @16 the thief's), `ms1@0 --held none`, within 60 s: "you cannot sweep shape 0 now with the seeds you hold. With <S1> or … or <S8> or one of at least 4,088 other sets of 16 seats as well (from their holders or the estate), you can sweep it now by its 16 of {A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P} path.", <Si> "B, C, D, E, F, G, H, I, J, K, L, M, N, O, P and <X>" for <X> = B, C, D, E, F, G, H, I (before the fix: out of memory, exit 134, no line) | O | XRLB | fj3_at48_letters_cut_at_cap | |
 | §5f | L23248 | "print whether or not <R> is empty" | (Q2 option C′) N positional with `--card <S's strings>` (N retired: S replaced its @2), `ms1@2 --held @0`: exit 0; no "next:" line (<R> is empty: F fills no seat of S, the live chain); "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; (review r1 I-3) AT41 reads "Treat as stolen (recommended): take no address from shapes <idN0> and sweep in the order above; no seat of the live chain uses the ms1 plate of F, so no successor is needed", and AT46's line reads "journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); shapes <idN0> stopped"; (review r2 I-1) its stderr holds "warning: card <dN> is retired: `ms1@2` names its seat @2's seed, F; the live chain's seat @2 is now H: if what you name is H's, run this again with the live card <dS> as the card and this one with `--card`", and no such line for `--held @0` (B on both cards); (run what you print) the printed re-run, S positional with `--card <N's strings>`, `ms1@2 --held @0`: exit 0, no stderr line holds "is retired", and AT41 ends "then make a successor replacing seats @2"; N positional with `--card <S's strings>`, `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0, no line holds "then make a successor", and its stderr holds the warning above with `ms1@2`, then the same with `signer@2` in its place | O | FJ3 | fj3_at48_r_empty | |
 | §5f | L23011 | "`hot` names its hot child <P>/<len>/<j> (letter <X>)" | (review r3 I-1) HN positional with `--card <HN1's strings>` (HN retired: HN1, J1's H-K successor of `fj3_compute_hot_child_match`, holds child 24/1), `hot --held @0,@1`: exit 0; stderr holds "warning: card <dHN> is retired: `hot` names its hot child B/24/0 (letter X0); the live chain's hot child is now B/24/1 (letter X1): if the device held X1, run this again with the live card <dHN1> as the card and this one with `--card`", and no other stderr line holds "is retired" (seats @0 and @1 are B and D on both cards); (run what you print) HN1 positional with `--card <HN's strings>`, `hot --held @0,@1`: exit 0, no stderr line holds "is retired", and AT47's hot line reads "seat @2 is the hot seat: the successor takes the next hot child of B, above index 1, the stolen child's, …"; (J3 plan review r1 L I-1, plan-owned erratum: a retired addendum takes its own base card's hot entry) AH positional with `--card <HN's strings> --card <HN1's strings>`, `hot --held @0`: exit 0; stderr holds "warning: card <dAH> is retired: `hot` names its hot child B/24/0 (letter X0); the live chain's hot child is now B/24/1 (letter X1): if the device held X1, run this again with the live card <dHN1> as the card and this one with `--card`", and exactly one stderr line holds "is retired"; stdout has "EMERGENCY. Whoever holds the hot device can spend shape 1 of card <dHN> now without anyone else: X0 alone meets its threshold. Sweep shape 1 of card <dHN> first." and "sweep order: shape 1 of card <dHN>" | O | FJ3 | fj3_retired_hot_warning | |
 | §5f | L23384 | "not in `T_c` and not gone (*Carriers*)" | (Q2 option C′, the "not gone" clause) N, `ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats."; no line holds "C as well"; AT43's lines hold "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone" | O | FJ3 | fj3_at48_not_gone | |
```

## 4. RED rows

Every row is one test, run by the printed command alone (it matches exactly one test), under
the brief's memory cap (`ulimit -v 6000000`, about 6 GB; build the test binary first without
it: `cargo nextest run --locked -p mr-cli --no-run`, since rustc aborts under the cap). "On the
base" is the base code with the two tests blocks applied (A-tests, B-tests); a FAIL row's output
then holds the text given, which is the stated reason. "With A only" is item A's blocks with
B-tests (A-spec, A-code, A-tests, B-tests): item A's rows pass, item B's give their base result
(fix (b) is needed). "With the FIX" is every block applied: every row passes. `bash
scripts/xr-lost-bound-fix-gate.sh red aonly green` runs this table as printed.

| # | Item | Row (test) | Command | On the base | Base output holds | With A only | With the FIX |
|---|---|---|---|---|---|---|---|
| 1 | A | `fj3_lost_bound_openings_32_seats` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_openings_32_seats$/)'` | FAIL | `lost::openings on a 32-seat multi_a(16) card did not answer within 60 s` | PASS | PASS |
| 2 | A | `fj3_lost_bound_over_openings_32_seats` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_over_openings_32_seats$/)'` | FAIL | `lost::openings on a 32-seat Quorum::Over card did not answer within 60 s` | PASS | PASS |
| 3 | A | `fj3_lost_bound_tie_past_cap` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_tie_past_cap$/)'` | FAIL | `lost::openings past the cap did not answer within 60 s` | PASS | PASS |
| 4 | B | `fj3_lost_bound_shortfall_32_seats` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_shortfall_32_seats$/)'` | FAIL | `lost::shortfall on a 32-seat multi_a(16) card did not answer within 60 s` | FAIL | PASS |
| 5 | B | `fj3_at48_letters_nine_in_full` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_at48_letters_nine_in_full$/)'` | PASS | — | PASS | PASS |
| 6 | B | `fj3_at48_letters_cut_one_seat` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_at48_letters_cut_one_seat$/)'` | FAIL | `or I or J or K as well` | FAIL | PASS |
| 7 | B | `fj3_at48_letters_cut_thousands` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_at48_letters_cut_thousands$/)'` | FAIL | `B, C, D, E and M or B, C, D, E and N` | FAIL | PASS |
| 8 | B | `fj3_at48_letters_cut_held_seats` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_at48_letters_cut_held_seats$/)'` | FAIL | `H and P or I and J` | FAIL | PASS |
| 9 | B | `fj3_at48_letters_cut_at_cap` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_at48_letters_cut_at_cap$/)'` | FAIL | `mr lost-or-stolen did not answer within 60 s` | FAIL | PASS |
| 10 | A | `fj3_lost_bound_tie_past_cap_renumbered` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_tie_past_cap_renumbered$/)'` | FAIL | `left: Some({0, 21, 22, 23})` | PASS | PASS |
| 11 | B | `fj3_lost_bound_shortfall_sparse_32_seats` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_shortfall_sparse_32_seats$/)'` | FAIL | `lost::shortfall on a sparse 32-seat card did not answer within 60 s` | FAIL | PASS |
| 12 | B | `fj3_lost_bound_shortfall_held_key` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_shortfall_held_key$/)'` | PASS | — | PASS | PASS |
| 13 | A | `fj3_lost_bound_tie_past_cap_fewest` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_tie_past_cap_fewest$/)'` | PASS | — | PASS | PASS |
| 14 | A | `fj3_lost_bound_walk_later_combination` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_walk_later_combination$/)'` | PASS | — | PASS | PASS |
| 15 | A | `fj3_lost_bound_internal_key_gone` | `ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 -E 'test(/::fj3_lost_bound_internal_key_gone$/)'` | PASS | — | PASS | PASS |

Measured (the r1 fold: `bash scripts/xr-lost-bound-fix-gate.sh` on the commit that holds every
block and the table as they stand; the gate runs the table's printed commands, nextest `-j 6`,
machine loaded; `CARGO_BUILD_JOBS=8`):

~~~text
cargo: cargo 1.85.0 (d73d2caf9 2024-12-31)
extracted 8 blocks, 12 RED rows (10 FAIL on the base, 2 PASS)
== apply: item A's blocks alone on the base
ok   A-spec applies alone
ok   A-code applies alone
ok   A-tests applies alone
ok   A-trace applies alone
== apply: in document order
ok   A-spec applied
ok   A-code applied
ok   A-tests applied
ok   A-trace applied
ok   B-spec applied
ok   B-code applied
ok   B-tests applied
ok   B-trace applied
ok   trace-quote-check
ok   trace-runs-check
ok   cargo fmt --all --check
== red: the tests blocks on the base code
ok   red row 1 A fj3_lost_bound_openings_32_seats: FAIL [61.271s] (want FAIL)
ok   red row 2 A fj3_lost_bound_over_openings_32_seats: FAIL [60.684s] (want FAIL)
ok   red row 3 A fj3_lost_bound_tie_past_cap: FAIL [62.111s] (want FAIL)
ok   red row 4 B fj3_lost_bound_shortfall_32_seats: FAIL [63.106s] (want FAIL)
ok   red row 5 B fj3_at48_letters_nine_in_full: PASS [0.288s] (want PASS)
ok   red row 6 B fj3_at48_letters_cut_one_seat: FAIL [0.253s] (want FAIL)
ok   red row 7 B fj3_at48_letters_cut_thousands: FAIL [0.852s] (want FAIL)
ok   red row 8 B fj3_at48_letters_cut_held_seats: FAIL [0.440s] (want FAIL)
ok   red row 9 B fj3_at48_letters_cut_at_cap: FAIL [60.909s] (want FAIL)
ok   red row 10 A fj3_lost_bound_tie_past_cap_renumbered: FAIL [1.429s] (want FAIL)
ok   red row 11 B fj3_lost_bound_shortfall_sparse_32_seats: FAIL [61.611s] (want FAIL)
ok   red row 12 B fj3_lost_bound_shortfall_held_key: PASS [0.626s] (want PASS)
== aonly: item A's code with both tests blocks
ok   aonly row 1 A fj3_lost_bound_openings_32_seats: PASS [1.023s] (want PASS)
ok   aonly row 2 A fj3_lost_bound_over_openings_32_seats: PASS [0.884s] (want PASS)
ok   aonly row 3 A fj3_lost_bound_tie_past_cap: PASS [1.027s] (want PASS)
ok   aonly row 4 B fj3_lost_bound_shortfall_32_seats: FAIL [61.121s] (want FAIL)
ok   aonly row 5 B fj3_at48_letters_nine_in_full: PASS [0.463s] (want PASS)
ok   aonly row 6 B fj3_at48_letters_cut_one_seat: FAIL [0.570s] (want FAIL)
ok   aonly row 7 B fj3_at48_letters_cut_thousands: FAIL [1.446s] (want FAIL)
ok   aonly row 8 B fj3_at48_letters_cut_held_seats: FAIL [0.497s] (want FAIL)
ok   aonly row 9 B fj3_at48_letters_cut_at_cap: FAIL [61.234s] (want FAIL)
ok   aonly row 10 A fj3_lost_bound_tie_past_cap_renumbered: PASS [1.854s] (want PASS)
ok   aonly row 11 B fj3_lost_bound_shortfall_sparse_32_seats: FAIL [62.725s] (want FAIL)
ok   aonly row 12 B fj3_lost_bound_shortfall_held_key: PASS [0.403s] (want PASS)
== green: every block
ok   green row 1 A fj3_lost_bound_openings_32_seats: PASS [5.311s] (want PASS)
ok   green row 2 A fj3_lost_bound_over_openings_32_seats: PASS [3.387s] (want PASS)
ok   green row 3 A fj3_lost_bound_tie_past_cap: PASS [6.240s] (want PASS)
ok   green row 4 B fj3_lost_bound_shortfall_32_seats: PASS [4.291s] (want PASS)
ok   green row 5 B fj3_at48_letters_nine_in_full: PASS [0.382s] (want PASS)
ok   green row 6 B fj3_at48_letters_cut_one_seat: PASS [0.925s] (want PASS)
ok   green row 7 B fj3_at48_letters_cut_thousands: PASS [1.712s] (want PASS)
ok   green row 8 B fj3_at48_letters_cut_held_seats: PASS [0.685s] (want PASS)
ok   green row 9 B fj3_at48_letters_cut_at_cap: PASS [0.935s] (want PASS)
ok   green row 10 A fj3_lost_bound_tie_past_cap_renumbered: PASS [1.164s] (want PASS)
ok   green row 11 B fj3_lost_bound_shortfall_sparse_32_seats: PASS [1.062s] (want PASS)
ok   green row 12 B fj3_lost_bound_shortfall_held_key: PASS [0.587s] (want PASS)
GATE: PASS (apply red aonly green)
~~~

Self-test (`XR_GATE_BREAK=1 bash scripts/xr-lost-bound-fix-gate.sh red green`, row 5's expected text broken in the extracted B-tests block):

~~~text
cargo: cargo 1.85.0 (d73d2caf9 2024-12-31)
XR_GATE_BREAK: B-tests block's nine-set text broken
extracted 8 blocks, 12 RED rows (10 FAIL on the base, 2 PASS)
== red: the tests blocks on the base code
ok   red row 1 A fj3_lost_bound_openings_32_seats: FAIL [60.750s] (want FAIL)
ok   red row 2 A fj3_lost_bound_over_openings_32_seats: FAIL [60.607s] (want FAIL)
ok   red row 3 A fj3_lost_bound_tie_past_cap: FAIL [60.579s] (want FAIL)
ok   red row 4 B fj3_lost_bound_shortfall_32_seats: FAIL [60.718s] (want FAIL)
FAIL red row 5 B fj3_at48_letters_nine_in_full: FAIL [0.133s] (want PASS) -- failed
ok   red row 6 B fj3_at48_letters_cut_one_seat: FAIL [0.146s] (want FAIL)
ok   red row 7 B fj3_at48_letters_cut_thousands: FAIL [0.486s] (want FAIL)
ok   red row 8 B fj3_at48_letters_cut_held_seats: FAIL [0.197s] (want FAIL)
ok   red row 9 B fj3_at48_letters_cut_at_cap: FAIL [60.428s] (want FAIL)
ok   red row 10 A fj3_lost_bound_tie_past_cap_renumbered: FAIL [0.752s] (want FAIL)
ok   red row 11 B fj3_lost_bound_shortfall_sparse_32_seats: FAIL [61.134s] (want FAIL)
ok   red row 12 B fj3_lost_bound_shortfall_held_key: PASS [0.884s] (want PASS)
== green: every block
ok   green row 1 A fj3_lost_bound_openings_32_seats: PASS [0.594s] (want PASS)
ok   green row 2 A fj3_lost_bound_over_openings_32_seats: PASS [0.435s] (want PASS)
ok   green row 3 A fj3_lost_bound_tie_past_cap: PASS [0.413s] (want PASS)
ok   green row 4 B fj3_lost_bound_shortfall_32_seats: PASS [0.424s] (want PASS)
FAIL green row 5 B fj3_at48_letters_nine_in_full: FAIL [0.127s] (want PASS) -- failed
ok   green row 6 B fj3_at48_letters_cut_one_seat: PASS [0.224s] (want PASS)
ok   green row 7 B fj3_at48_letters_cut_thousands: PASS [0.447s] (want PASS)
ok   green row 8 B fj3_at48_letters_cut_held_seats: PASS [0.203s] (want PASS)
ok   green row 9 B fj3_at48_letters_cut_at_cap: PASS [0.421s] (want PASS)
ok   green row 10 A fj3_lost_bound_tie_past_cap_renumbered: PASS [0.416s] (want PASS)
ok   green row 11 B fj3_lost_bound_shortfall_sparse_32_seats: PASS [0.431s] (want PASS)
ok   green row 12 B fj3_lost_bound_shortfall_held_key: PASS [0.242s] (want PASS)
GATE: FAIL
~~~

Plants (measured by hand in a scratch copy with every block applied, then the plant;
`ulimit -v 6000000; cargo nextest run --locked -p mr-cli -j 6 --no-fail-fast -E
'test(/fj3_lost_bound::/)'`):

- P1 (item A's greedy fallback drops from the lowest: `for i in x.clone().into_iter()` for
  `….rev()` in `smallest_within`): row 3 FAILs, `left: Some({15, 22, 23, 24, 25, 26, 27, 28,
  29, 30, 31})`, `right: Some({0, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25})`, and row 10 FAILs,
  `left: Some({17, 18, 19, 20})`, `right: Some({1, 2, 3, 4})`; `12 tests run: 10 passed, 2
  failed`.
- P2 (item B's d counted with `u`'s seats: `ev.min_signers_within(s, path,
  &map.set_to_local(&all)).ok().flatten()?` for the `min_extra_signers_within` call in
  `fewest_with`): row 8 FAILs, its line lists the eight-seat sets "With H, I, J, K, L, M, N
  and O or … or I, J, K, L, M, N, O and P as well" in place of the 2-seat sets, and row 12
  FAILs, `left: 1`, `right: 36`; `12 tests run: 10 passed, 2 failed`.
- P3 (item B's held single key counted: `1 + 0 * cost(index)` for `cost(index)` in the
  `EBody::KeyArg { index } if on && g.contains(index)` arm of `signs`, `paths.rs`; review r1
  M-3): row 12 FAILs, "the seats sign the path" (`.expect` on `None`); `12 tests run: 11
  passed, 1 failed`.
- Not killed, stated in section 10: item A's cap off by one (`0..MAX_KEY_SETS - 1` in
  `smallest_within`) passes all 12 rows.

## 5. Spec-sentence to row coverage map

| Spec sentence (after the FIX) | Rows (section 4 #) |
|---|---|
| §5f AT38: "<letters> are the letters … of the smallest minimal signing set within `T_c` of that path", on a path past `MAX_KEY_SETS` (`Quorum::Groups`, `Quorum::Over`), 32 seats (A) | 1, 2 |
| §5f AT38: "(ties: the lowest seat numbers; …)" below the cap (unchanged; A keeps it) | 1 (seats @1 … @16); `fj3_verdict_letters_tie` (unchanged, passes in section 6's run) |
| §5f AT38: "on a path of more than 4,096 signing sets, past 4,096 candidate sets of the fewest size, the set left by dropping seats from the highest while the rest still sign with that many" (A) | 3, 10, 13, 14 (and plant P1) |
| §6: "A `tr()` key path is a lockless path of its internal key" (`min_signers_within` of AT38; A) | 15 |
| §5f AT48: "<letters> are the fewest such seats that, with <U>, sign a path whose opening is now" on a path past `MAX_KEY_SETS`, <U> empty and not (B) | 4, 8, 9, 11, 12 (and plants P2, P3) |
| §5f AT48: "the sets in ascending order of their card seats (compared seat by seat, lowest first) joined by " or "" (unchanged; the walk keeps it) | 4 (first two sets), 5, 6, 7, 8, 9, 11 (first set) |
| §5f AT48: "When 10 or more sets of that fewest size sign such a path, only the first 8 print" (B; 9 print in full) | 5 (9: in full), 6 (10), 7, 8, 9 |
| §5f AT48: "then " or one of <k> other sets of <d> seats"" (B) | 7, 8, 9 |
| §5f AT48: "(" or one of <k> other seats" when <d> is 1)" (B) | 6 |
| §5f AT48: "<k> the number of the others, with thousands separators" (B) | 6 (2), 7 (1,994), 8 (28) |
| §5f AT48: "at most 4,096 such sets are found, in that order" (B) | 4 (4,096 sets, first two in order), 11 (1,575 sets, the first in order, within 60 s) |
| §5f AT48: "and when 4,096 are, <k> is "at least 4,088"" (B) | 9 |

## 6. Tests that change

None. Found by running the whole suite with every block applied (scratch tree: the base plus the
eight blocks; `cargo fmt --all --check` and `cargo clippy --locked --all-targets -- -D warnings`
are clean on it), no memory cap:

~~~text
$ cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8
Summary [ 833.836s] 4570 tests run: 4570 passed (3 slow), 34 skipped
~~~

That is the base suite (4,558 tests at 90607ec5) plus the twelve new rows of that run (whole-diff s2 adds three more, `fj3_lost_bound_tie_past_cap_fewest`, `fj3_lost_bound_walk_later_combination` and `fj3_lost_bound_internal_key_gone`, section 4 rows 13 to 15, not in this run); no existing test fails,
so none changes (the grade's "No existing row changes, since none reaches 4,096 sets" holds, and
no existing AT48 row lists 10 or more sets). On the same tree `RUSTDOCFLAGS="-D warnings" cargo
doc --locked --workspace --no-deps --document-private-items --all-features` exits 0 and `cargo
test --locked --doc` passes (3 doc tests). Every block is the final form (the suite run is the
r1 fold's, not the first draft's).

## 7. TRACE

Fourteen new rows in `design/TRACE_mr_v0_1.md` (blocks A-trace, B-trace), Phase `XRLB` (this FIX's
label, as `XRCR` is `fix/xr-codec-refusals`'), each named as its test, placed beside the rows
they extend; block A-trace also shortens one existing row's quote (section 1.5). Line numbers
are the spec's after both spec blocks. `python3 scripts/trace-quote-check.py`: 0 new misses,
0 stale; `python3 scripts/trace-runs-check.py`: 0 new, 0 not listed (the rows quote no command
`mr` prints, so `scripts/trace-runs-rows.txt` does not change). The "Counts per phase" table is
not extended (no phase after W14S2PLAN is in it).

## 8. Toolkit manual delta (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md` at origin/master 3982c148; not applied by this FIX's build)

One toolkit PR in lockstep with two hunks (architect ruling 3), merged before this FIX's mr PR
is offered for merge. Printed text changes (AT48), so the mr build PR also bumps
`ci/toolkit-manual.rev` (one line, today `3753b5c7bf90bcdb5354dbd18a7612cde087406a`) to toolkit
master at or after that PR's merge commit (CLAUDE.md, *Process gates*). Texts are matched
ignoring line breaks; the architect gives both, verbatim.

1. (A) L5626-5627, *The triage*. Old: "\<letters\> are the letters of the smallest minimal
   signing set within the seats that line counts (ties: the lowest seat numbers), joined as a
   list, and". New: "\<letters\> are the letters of the smallest minimal signing set within
   the seats that line counts (ties: the lowest seat numbers; on a path of more than 4,096
   signing sets, past 4,096 candidate sets of the fewest size, the set left by dropping seats
   from the highest while the rest still sign with that many), joined as a list, and".
2. (B) L6045-6047, the AT48 paragraph. Old: "fourth ("sweep it now" on the second form),
   \<letters\> the fewest such seats, each set's letters joined as a list and several sets of
   that size, in ascending order of their card seats, joined by " or "; or, on the second form
   when neither clause printed, the fifth." New: "fourth ("sweep it now" on the second form),
   \<letters\> the fewest such seats, each set's letters joined as a list and several sets of
   that size, in ascending order of their card seats, joined by " or " (10 or more such sets:
   the first 8, then " or one of \<k\> other sets of \<d\> seats", or " or one of \<k\> other
   seats" when \<d\> is 1, \<k\> "at least 4,088" when 4,096 such sets are found); or, on the
   second form when neither clause printed, the fifth."

The AT48 text blocks (L6052-6070) hold `<letters>` as a placeholder and do not change. No flag
changes, so `cli-subcommands.list` does not change.

## 9. FOLLOWUPS edits and the gate

s13 I-1 has no FOLLOWUPS entry (the grade fixes it here), and no
`owed-to-build` line names it. Two `deferred-minor` entries are new (below). One entry is touched in part, not resolved:
`mr-fold-j3-build-r1-s1-deferred-minors` M-2 ("the past-`MAX_KEY_SETS` branch
(`handout::path_verdict`'s tree arm, `lost::signs_by_tree`) is pinned nowhere"): rows 1-3 and
10 now reach `lost::signs_by_tree` past the cap (item B's `fewest_with` no longer calls it:
it reads the tree through `min_extra_signers_within`); the `handout` half stays owed, so the entry is
left as it stands (section 10).

The builder appends these two entries, as printed, at the end of `design/FOLLOWUPS.md` in the
build's GREEN commit (they are not a block: the gate does not extract them).

### `xr-lost-bound-at38-exact-lowest-seats`

- **Status:** `deferred-minor`
- **Owning phase:** ownerless (Minor batch)
- **Source:** coordinator `agent-reports/review-fix-xr-lost-bound-r1.md` I-1 alternative
- **Tier:** mr (mr-codec)
- **Owed:** with the pruned walk of item B (`fewest_walk`), the exact lowest-seats set of AT38 costs at most m·n tree reads, which would make AT38 print the base's set on a renumbered shape too (the greedy fallback prints another, equally signing set there: section 1.1). Scratch tree: `/scratch/cache/review-fix-xr-lost-bound/pruned`.

### `xr-lost-bound-letters-tail-counts-seats`

- **Status:** `deferred-minor`
- **Owning phase:** ownerless (Minor batch)
- **Source:** coordinator `agent-reports/review-fix-xr-lost-bound-r1.md` N-1
- **Tier:** mr (text)
- **Owed:** on a `--same-seed` card the cut tail of AT48's `<letters>` counts seats, not seeds ("one of 9 other seats" on the 3-of-20 card, where three of the nine share letters B, C, D with sets already shown). It is the s13 "letter twice" Nit, now also in the count.

The gate is `scripts/xr-lost-bound-fix-gate.sh` (committed with this document; its header says
what it does not cover). `bash scripts/xr-lost-bound-fix-gate.sh` runs `apply red aonly green`
on a clean checkout of this document's commit; `built` runs on the build branch. The build's own
gate is the repo's phase close (CLAUDE.md, *Process gates*): the whole suite, doc tests, fmt,
clippy, rustdoc with `-D warnings`, vendor freshness, the two TRACE checks, and section 4's rows
by exact name (15 rows, `-E 'test(/fj3_lost_bound::/)'` matches exactly 15).

## 10. Not in this FIX, and the points for the coordinator

- What bounds item B's walk (the open point of this section, ruled by review r1 I-2; the
  architect's condition stands: it caps the sets found, not the tests). `fewest_walk` keeps a
  prefix only while `min_extra_signers_within` says some d-subset holding it signs, so every
  prefix tried leads to a set kept: at most 4,096·d·n tree reads (at most 4,096·32·32), whatever
  the card. The earlier walk (every d-subset tested one at a time, at most 4,096 kept) did not
  answer on `tr(NUMS,and_v(v:multi_a(1,@0…@15),multi_a(13,@16…@31)))`, 32 seats, `--same-seed`
  (row 11): d = 14, only 1,575 of the C(30,14) = 145,422,675 14-subsets sign, it tested them
  all and answered 1,575 sets after 1,839 s wall, 211 s of thread CPU, memory flat; the verb
  (`mr lost-or-stolen <card> ms1@0 --held none`) was killed by `timeout 120` with no AT48 line.
  With `fewest_walk` the same call answers in 0.62 s of CPU and the verb exits 0 in 0.05 s; the
  28-seat form of the card (`multi_a(1,@0…@13)`, `multi_a(11,@14…@27)`, 4,096 found) took 23.8 s
  of CPU before and 0.54 s after. Item A's walk is capped at 4,096 tests by its greedy fallback;
  item B has no fallback, by the ruling.
- Item A's 4,096-candidate boundary is not pinned by a row (review r1 M-2): the plant
  `0..MAX_KEY_SETS - 1` in `smallest_within` passes every row, and the greedy set equals the
  lowest-seats set on every identity-map card tried, so only a renumbered shape could show it.
- `min_extra_signers_within` returns `None` past the counting limits (`MAX_PATHS` lock-set
  states), as `min_signers_within` does for item A; `fewest_with` then reports no path on that
  member, as the base does whenever `signs_by_tree` meets the same limit.
- The repeated letter in a set on a `--same-seed` card ("… P and B", section 2.1 form 3) is s13's
  outside Nit "a letter twice in a list" (grade §1 L57), not changed here.
- `mr-fold-j3-build-r1-s1-deferred-minors` M-2's `handout::path_verdict` half (section 9).
- s13 I-2 (walk wrapper descent) and the other s13 Minors and Nits: other jobs (grade §2).
- `spec/w14s5a-mr` (`lost-or-stolen --grown`, `T_c`) rebases onto this FIX (grade L85).

