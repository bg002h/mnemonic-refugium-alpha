# Fix plan: `mr export` scans a later shape by shape 0's epoch axis

Author: Opus plan pass, 2026-10-16. Base for the fix: the J1 build,
`build/fold-j1` at `92148728` (its `export.rs` is byte-identical to
`ed3810cb`; line numbers below are at `92148728`). Lands as its own PR
after J1 merges (owner ruling). Settled input: `export-epoch-scan-factcheck.md`
(`f3e27825`).

**Machine-checked here, on a detached `92148728` in the triage worktree
(nothing committed, worktree restored to `triage/export-epoch-scan`,
`target/` removed):** the defect on J1 (one probe run); the five RED tests
below compile and all five FAIL on J1 for the intended reason; with the
source diff below applied they PASS, and the whole workspace passes
(`cargo nextest run --locked`: 3,936 passed, 34 skipped, 0 failed);
`cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets
--all-features -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc
--locked --workspace --no-deps --document-private-items --all-features`
clean on the pinned 1.85.0 toolchain; `cargo test --locked --workspace
--doc --all-features` ok; the TRACE section below added: `python3
scripts/trace-quote-check.py` 0 new misses, `test_trace_quote_check.py` OK.
Every expected line in the tests was copied from those runs. Not run:
vendor-freshness (no dependency change), regtest (CI), the toolkit manual job.

## 1. Grade: Critical (plus one same-cause Important)

**C-1, Critical.** On a card whose shape 0 has no delta and a later shape
has one, `export` (default scan, `--exhaustive`, and every `--epochs`,
which it refuses) scans the later shape at epoch 0 only, while `mr address
--shape 1 --epoch 3` hands out member (3, 0) without any override and
`create` tells the owner "the heir's default scan … epochs 0 … 7". That is
a wrong result in the recovery path: funds an heir's default scan misses,
against §7 *Recovery*'s coverage guarantee ("every member the owner can fund
from that card without an override is valid and inside the heir's default
scan", r10 I1) and §3 *Shapes* ("its recovery ranges run per shape"). It
does not fail closed, so the likelihood test does not apply; rarity (a mixed
card) does not lower a wrong result.

**I-1, Important (same root cause, found here).** On any card of two or more
shapes, `--epochs` and `--exhaustive` cap every later shape at shape 0's
last valid epoch, the `--epochs` start refusal uses shape 0's last valid
epoch, and the "nothing found" line names "the exhaustive range is epochs 0
… <shape 0's last>". Run on J1: shape 0 Δ = 52,560 (last 9,488), shape 1
Δ = 26,280 (last 18,977): `--exhaustive` prints "epochs 0 … 9488" and stops
shape 1 at (9488, 0) (18,978 members, not 28,467); `--epochs 9489..9489`
exits 1 "epoch 9489 does not exist on this card: its last valid epoch is
9488". Advice lens: `guard.rs:2407` / `current.rs:118` tell an owner who
hands out past the horizon to "tell them to use `--horizon` or
`--exhaustive`"; followed literally, `--exhaustive` misses the funded member.
Conditions: (1) an owner hand-out with `--beyond-horizon`, (2) on a later
shape at an epoch past shape 0's last valid epoch (e.g. a time-kind shape 0
ending in 2038 beside a height-kind shape 1). Not fail-closed, so Important,
not Minor. The default scan is not affected (it already used each later
shape's own e_hi).

## 2. Still present on the J1 build: yes

Mixed signet card (fixture of the tests below; digest 384934d3e8be72c7,
shape ids 7f0a0b98 / 9691750c), on `92148728`:

    mr address … --shape 1 --epoch 3 …  → member (3, 0): chain 110, receive chain; shape 1 (id 9691750c)
    mr export … + tip                    → epochs 0 … 0 (this card has no epoch axis)
                                           member (0, 0) … chain 2, change chain 3; … shape 1 (id 9691750c)   (only shape-1 member)
                                           … the exhaustive range is epochs 0 … 0 (`--exhaustive`) …
    mr export … --exhaustive             → epochs 0 … 0 (this card has no epoch axis)
    mr export … --epochs 3..3            → exit 1, mr: this card has no epoch axis: its only epoch is 0; use --epochs 0..0
    mr export … (no tip)                 → exit 0, epochs 0 … 0

## 3. Every site that reads shape 0 where the spec means per shape

All in `crates/mr-cli/src/export.rs` unless named. The exact change for each
is the diff in step 2 of §5.

| Site (at `92148728`) | Today | Change |
|---|---|---|
| `:823` tip group | shape 0's axis per card | any shape's axis (`card_has_axis`) |
| `:833-838` `--epochs` start refusal | skips a card whose shape 0 has no axis; `last` = shape 0's | skip only a card with no axis on any shape; `last` = `card_last_epoch` (largest over shapes) |
| `:1108-1109` card `axis`, `last` | shape 0's set evaluator | `card_has_axis(card)`, `card_last_epoch(card)`; this also moves the `:1110-1118` "no epoch axis" refusal, the `:1121-1126` clamp warning, the `:1150` clamped text and `Exhaustive`'s `hi` onto the card-wide values |
| `:1137-1139` default `hi` | shape 0's e_hi | the largest per-shape e_hi (`shape_ranges`) |
| `:1157-1160` range line + `deadline_span(card, …)` | one line, shape 0's deadlines | unchanged on a one-shape card or a card with no axis; on a card of two or more shapes with an axis, the card line without deadlines and one line per shape (texts: §4 R-1) |
| `:1165-1173` shape 0's `pairs` | `lo..=hi` | `shape_ranges[0]` (none when the run starts past its last valid epoch) |
| `:1181-1203` later shapes | `Epochless => 0`; `hi.min(slast).max(lo)` (capped by shape 0's last, and scans invalid `lo..=lo` past a shape's end) | `shape_ranges[k]` from one `shape_range` fn: `Epochless` 0 … 0, `Epochs`/`Exhaustive` `lo … min(hi, slast)` or none when `lo > slast`, `Default` the shape's own e_hi via its set evaluator (J1's set-wide e_hi, capped per shape) |
| `:1926` history advice `epochless` | any card whose shape 0 lacks an axis → "every member of this epoch-less card" | "this epoch-less card" only for a card with no axis on any shape; a new part for a card with an axis and a shape without (§4 R-2) |
| `:1932-1943` `nothing_found_lines(last, …)` | shape 0's last | `card_last_epoch` |
| `:2369` `deadline_span(card: &Card, …)` | shape 0's evaluator | takes `&Evaluator` |
| `mr-codec/src/export.rs:658` `history_advice` | `(epochless, marked)` | `(epochless, epochless_shape, marked)` |

Checked, no change: `decode.rs:43-45` and `verify.rs:665-667` (any shape
already); `member.rs:674`, `current.rs:170` and `address`'s guards (the
`--shape` evaluator); `create.rs:4873` (any shape); `create/policy.rs:359-373`
and `create.rs:4287-4297` (per shape: they print the "epochs 0 … 7" that
export now matches). Kits print `mr export … --height HEIGHT --time TIME`
always (`kits.rs:2948`, `:2968`, `:3833`), so every printed export command
satisfies the new tip requirement.

Out of scope, file as `deferred-minor` (M-1): on a mixed card `create`
prints, in shape 0's block, "no epoch axis: this card has one epoch, e = 0,
and never ends; …" and "with one slot and no delta this card describes one
wallet, member (0, 0): the mr1 card is that wallet, …" (`create.rs:4206-4216`,
seen in the run), which are false of the card (true of shape 0).

## 4. Spec-silent points, decided

- **Tip on a mixed card: required. FYI.** §7 `export` (L30864): "The tip /
  epoch group is required for a card with an epoch axis, and optional for an
  epoch-less card (§5)"; §5 "No epoch axis" is "A card whose header carries
  no delta"; §5 (L13327) "Each shape has its own deltas"; §7 *Recovery*
  (L31678): "A card whose header carries no delta has no kind, so e_hi = 0
  … `export` needs no tip". A mixed card's header carries shape 1's delta,
  so it has an epoch axis. Refusal text unchanged (in the test).
- **`--epochs a..b` on a mixed card: accepted, per shape. FYI.** The "(any
  other range is refused)" clause belongs to the no-delta card above. The
  start refusal uses "a card's last valid epoch" (L31766), which §5 defines
  as "the largest E_s", over every slot of every shape. Each shape scans
  `a … min(b, its last)`; a shape whose last valid epoch is below `a`
  contributes no member (L31669 "capped at that shape's own last valid
  epoch").
- **`--exhaustive`: every valid epoch of every shape. FYI.** L31756
  "**`--exhaustive`:** every valid epoch", per shape by L11206.
- **"the exhaustive range is epochs 0 … L" and the clamp warning: L = the
  card's last valid epoch (largest over shapes). FYI** (L31693 "names the
  exhaustive range").
- **Default card line: "epochs 0 … <largest per-shape e_hi> (the default
  scan: …)". FYI** (L31666-31670, each shape's default scan to its e_hi).
- **R-1. Per-shape range lines. NEEDS YOUR RULING (Brian).** Recommended:
  on a card of two or more shapes with an epoch axis, the card's range line
  keeps its form without "; deadlines …", and is followed by one line per
  shape, in shape order, each also put in the heir file's head:
  - `shape <k> (id <id>): epochs <lo> … <hi>; deadlines from …` (an axis
    shape; the deadline span as today, from that shape),
  - `shape <k> (id <id>): epoch 0 only (this shape has no epoch axis)`,
  - `shape <k> (id <id>): not scanned: this shape has no epoch axis, so its only epoch is 0` (`--epochs` starting past 0),
  - `shape <k> (id <id>): not scanned: its last valid epoch is <L>`.
  A one-shape card, and a card with no axis on any shape, print exactly what
  they print today. This also changes the output of two-axis cards such as
  J4d (no existing test pins it: the whole suite passes) and drops today's
  "skipped: slot s at epochs a (invalid members)" lines for a later shape
  that ends before `a`. Process: recommended as a build reading now, with a
  FOLLOWUPS entry `owed-to-spec` so the spec thread writes these texts into
  §7 `export` (*Recovery*); the alternative is a spec PR first, which delays
  the Critical fix.
- **R-2. `--history` advice on a mixed card. NEEDS YOUR RULING (Brian).**
  L31721 advises `--history` for "every member of an **epoch-less** card (no
  rollover ever bounds its indexes)"; the reason holds for a shape with no
  axis. Recommended: a card with no axis on any shape keeps "every member of
  this epoch-less card"; a run with a card that has an axis and a shape
  without adds the part "every member of a shape with no epoch axis" (after
  the epoch-less part, before "slot 0 …"). Alternative: keep today's line
  (it says "this epoch-less card" beside a range line of epochs 0 … 7).

## 5. Sonnet-proof steps

Do every step in order; on any mismatch with what is written here, STOP and
ask.

**Step 0. Worktree.** After J1 merges:
`git -C /scratch/code/shibboleth/mnemonic-refugium fetch origin`, then
`git -C /scratch/code/shibboleth/mnemonic-refugium worktree add /scratch/code/shibboleth/mr-fix-export-epoch -b fix/export-epoch-axis origin/master`.
Check `git -C /scratch/code/shibboleth/mr-fix-export-epoch diff 92148728 origin/master -- crates/mr-cli/src/export.rs crates/mr-codec/src/export.rs` is empty; if not, STOP and ask
(the diff below is against `92148728`). Gates use the pinned toolchain
first on PATH: `export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH`
(papercuts rows 28, 38, 48: `/usr/bin/cargo` ignores `rust-toolchain.toml`).

**Step 1. RED.** Create `crates/mr-cli/tests/fx_export_epoch_axis.rs` with
exactly the content below, and in `crates/mr-cli/tests/all.rs` insert,
immediately before the line `#[path = "gs_items.rs"]`, the two lines
`#[path = "fx_export_epoch_axis.rs"]` and `mod fx_export_epoch_axis;`.
Run `cargo nextest run --locked -p mr-cli -E 'test(/^fx_export_epoch_axis::/)'`:
5 run, 5 FAIL (on J1: three on an exit code, two on a missing line). Commit
`tests: export per-shape epoch axis RED rows (FX)`.

```rust
//! `export`'s recovery ranges per shape (spec §3 *Shapes*, §7 *Recovery*):
//! a card whose shape 0 has no epoch axis and whose shape 1 has one, and a
//! card whose shape 1 ends after shape 0. Signet, FX1's children B and D.

use std::process::Output;
use std::sync::OnceLock;

use mr_codec::Network;

use crate::m11_common::{code, err, mr, out};
use crate::m13a_common::{card_strings, run_with_stdin};
use crate::root_fixtures::{self, FX1, Journey};

const NET: &str = "signet";
const OLDER: &str = "template wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))\nslots none\n";
const AFTER_1Y: &str =
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))\ndelta-blocks 52560\nslots none\n";
const AFTER_6M: &str =
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))\ndelta-blocks 26280\nslots none\n";

/// `create` on signet with `blocks` as the shapes file: the card's strings.
fn mint(blocks: &[&str]) -> Vec<String> {
    let mut j = Journey {
        shapes_file: Some(blocks.join("\n")),
        ..root_fixtures::j1()
    };
    j.keys_from_children(Network::Signet, "");
    let o = run_with_stdin(&j.create_args(NET, false), "");
    code(&o, 0);
    card_strings(&o)
}

/// Shape 0 with no epoch axis, shape 1 with Δ = 52,560 blocks.
fn mixed() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| mint(&[OLDER, AFTER_1Y]))
}

/// Shape 0 with Δ = 52,560 blocks, shape 1 with no epoch axis.
fn swapped() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| mint(&[AFTER_1Y, OLDER]))
}

/// Shape 0 with Δ = 52,560 blocks (last valid epoch 9,488), shape 1 with
/// Δ = 26,280 (last valid epoch 18,977).
fn two_axes() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| mint(&[AFTER_1Y, AFTER_6M]))
}

/// `mr <verb> <card> --network signet --seeds "<B>,<D>" <extra>`.
fn run(verb: &str, card: &[String], extra: &[&str]) -> Output {
    let seeds = format!(
        "{},{}",
        &*root_fixtures::child_seed(&FX1, 'B', Network::Signet, "", "").words_text(),
        &*root_fixtures::child_seed(&FX1, 'D', Network::Signet, "", "").words_text()
    );
    let mut a: Vec<String> = vec![verb.to_owned()];
    a.extend(card.iter().cloned());
    a.extend([
        "--network".to_owned(),
        NET.to_owned(),
        "--seeds".to_owned(),
        seeds,
    ]);
    a.extend(extra.iter().map(|x| (*x).to_owned()));
    mr(&a)
}

const TIP: [&str; 4] = ["--height", "1000000", "--time", "1900000000"];

fn holds_line(text: &str, want: &str) {
    assert!(
        text.lines().any(|l| l == want),
        "no line {want:?} in:\n{text}"
    );
}

#[test]
fn fx_export_mixed_card_default_scan_reaches_later_shape_epochs() {
    // `mr address` hands out shape 1's member (3, 0) on chain 110 ...
    let o = run(
        "address",
        mixed(),
        &[
            &[
                "--shape", "1", "--epoch", "3", "--slot", "0", "--index", "0",
            ][..],
            &TIP[..],
        ]
        .concat(),
    );
    code(&o, 0);
    holds_line(
        &out(&o),
        "member (3, 0): chain 110, receive chain; shape 1 (id 9691750c)",
    );
    // ... and the heir's default scan covers shape 1's epochs 0 … 7.
    let o = run("export", mixed(), &TIP);
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 0 … 7 (the default scan: e_hi at this tip and horizon)",
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "member (0, 0) [card 384934d3]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 7f0a0b98)",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680 (≈ 2037-05-10); shape 1 (id 9691750c)",
        "member (7, 0) [card 384934d3]: chain 254, change chain 255; @0 any time; @1 from height 1,627,920 (≈ 2040-12-14); shape 1 (id 9691750c)",
        "a scan that finds nothing is not proof of absence: the exhaustive range is epochs 0 … 9488 (`--exhaustive`); known causes:",
    ] {
        holds_line(&t, l);
    }
    assert!(t.contains("/110/*"), "{t}");
    assert!(!t.lines().any(|l| l.starts_with("member (8, 0)")), "{t}");
    assert!(
        !t.contains("epochs 0 … 0 (this card has no epoch axis)"),
        "{t}"
    );
    // An epoch past e_hi is refused at hand-out, so the scan covers every
    // member `address` hands out without an override.
    let o = run(
        "address",
        mixed(),
        &[
            &[
                "--shape", "1", "--epoch", "8", "--slot", "0", "--index", "0",
            ][..],
            &TIP[..],
        ]
        .concat(),
    );
    code(&o, 1);
    holds_line(
        &err(&o),
        "mr: epoch 8 is beyond the heir's default scan: e_hi = 7 at the tip less 180 days (horizon 10 years)",
    );
}

#[test]
fn fx_export_mixed_card_needs_tip() {
    let o = run("export", mixed(), &[]);
    code(&o, 1);
    holds_line(
        &err(&o),
        "mr: this card has an epoch axis: give the tip (--height H --time T: `blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`), --epochs a..b or --exhaustive",
    );
}

#[test]
fn fx_export_mixed_card_epochs_and_exhaustive_per_shape() {
    let o = run("export", mixed(), &["--epochs", "3..3"]);
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 3 … 3 (--epochs)",
        "shape 0 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0",
        "shape 1 (id 9691750c): epochs 3 … 3; deadlines from height 1,417,680 to height 1,417,680",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680; shape 1 (id 9691750c)",
    ] {
        holds_line(&t, l);
    }
    assert!(!t.lines().any(|l| l.starts_with("skipped: ")), "{t}");
    let o = run("export", mixed(), &["--epochs", "0..5"]);
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 0 … 5 (--epochs)",
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 5; deadlines from height 1,260,000 to height 1,522,800",
    ] {
        holds_line(&t, l);
    }
    let o = run("export", mixed(), &["--epochs", "9500..9500"]);
    code(&o, 1);
    holds_line(
        &err(&o),
        "mr: epoch 9500 does not exist on this card: its last valid epoch is 9488",
    );
    let o = run("export", mixed(), &["--exhaustive"]);
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 0 … 9488 (--exhaustive: every valid epoch)",
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 9488; deadlines from height 1,260,000 to height 499,949,280",
    ] {
        holds_line(&t, l);
    }
}

#[test]
fn fx_export_history_advice_names_a_shape_without_axis() {
    let want = "run `--history` as well for: every member of a shape with no epoch axis; slot 0 and every marked row (this card marks none); member (0, 0) of a set upgraded from an md1 wallet, whose history may be long; every bundle-list account, the cheap hot wallet included";
    for card in [mixed(), swapped()] {
        let o = run("export", card, &TIP);
        code(&o, 0);
        holds_line(&out(&o), want);
        assert!(!out(&o).contains("this epoch-less card"), "{}", out(&o));
    }
    let o = run("export", swapped(), &TIP);
    let t = out(&o);
    for l in [
        "epochs 0 … 7 (the default scan: e_hi at this tip and horizon)",
        "shape 0 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "shape 1 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
    ] {
        holds_line(&t, l);
    }
}

#[test]
fn fx_export_later_shape_past_shape_0_last_epoch() {
    let o = run(
        "export",
        two_axes(),
        &["--epochs", "9489..9489", "--no-child-discovery"],
    );
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 9489 … 9489 (--epochs)",
        "shape 0 (id 9691750c): not scanned: its last valid epoch is 9488",
        "shape 1 (id 3b0fe7d7): epochs 9489 … 9489; deadlines from height 250,630,920 to height 250,630,920",
        "member (9489, 0) [card 19236d1b]: chain 341606, change chain 341607; @0 any time; @1 from height 250,630,920; shape 1 (id 3b0fe7d7)",
        "a scan that finds nothing is not proof of absence: the exhaustive range is epochs 0 … 18977 (`--exhaustive`); known causes:",
    ] {
        holds_line(&t, l);
    }
}
```

**Step 2. GREEN.** Apply exactly this diff (save it as a file and
`git apply` it; it applies to `92148728`):

```diff
diff --git i/crates/mr-cli/src/export.rs w/crates/mr-cli/src/export.rs
index 59969f87..efd7075f 100644
--- i/crates/mr-cli/src/export.rs
+++ w/crates/mr-cli/src/export.rs
@@ -676,6 +676,49 @@ enum Range {
     Epochless,
 }
 
+/// Whether any shape of `card` has an epoch axis (spec §3 *Shapes*: each
+/// shape has its own deltas; §7 `export`: the tip / epoch group is required
+/// for a card with an epoch axis).
+fn card_has_axis(card: &Card) -> bool {
+    (0..card.shape_count()).any(|k| {
+        card.shape(k)
+            .is_ok_and(|sh| sh.evaluator().axis().has_axis())
+    })
+}
+
+/// The card's last valid epoch: the largest of its shapes' (spec §5: the
+/// largest E_s).
+fn card_last_epoch(card: &Card) -> u64 {
+    (0..card.shape_count())
+        .filter_map(|k| card.shape(k).ok())
+        .map(|sh| sh.evaluator().set_last_valid_epoch().unwrap_or(0))
+        .max()
+        .unwrap_or(0)
+}
+
+/// Shape `sev`'s epochs in this run (spec §3 *Shapes*, §7 *Recovery*: the
+/// recovery ranges run per shape): the run's `lo … hi` to the shape's own
+/// last valid epoch, and in the default scan the shape's own e_hi (on a set
+/// with addenda, the set-wide e_hi capped at the shape's last valid epoch).
+/// `None` when the run's start lies past the shape's last valid epoch.
+fn shape_range(
+    range: &Range,
+    sev: &mr_codec::eval::Evaluator,
+    lo: u64,
+    hi: u64,
+    tip: Option<Tip>,
+) -> Option<(u64, u64)> {
+    let slast = sev.set_last_valid_epoch().unwrap_or(0);
+    match range {
+        Range::Epochless => Some((0, 0)),
+        Range::Epochs | Range::Exhaustive => (lo <= slast).then(|| (lo, hi.min(slast))),
+        Range::Default { horizon, .. } => Some((
+            0,
+            guard::e_hi(sev, tip.expect("the tip group was checked"), *horizon),
+        )),
+    }
+}
+
 /// One descriptor of the run.
 #[derive(Clone)]
 struct Desc {
@@ -820,7 +863,7 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
     if tip.is_none()
         && a.epochs.is_none()
         && !a.exhaustive
-        && runs.iter().any(|c| c.card.evaluator().axis().has_axis())
+        && runs.iter().any(|c| card_has_axis(&c.card))
     {
         return Err(Failure::fail(
             "this card has an epoch axis: give the tip (--height H --time T: `blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`), --epochs a..b or --exhaustive",
@@ -831,11 +874,10 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
     // review r1-M-3), every card checked before the first is printed.
     if let Some((x, _)) = a.epochs {
         for c in &runs {
-            let ev = c.card.evaluator();
-            if !ev.axis().has_axis() {
+            if !card_has_axis(&c.card) {
                 continue;
             }
-            let last = ev.set_last_valid_epoch().unwrap_or(0);
+            let last = card_last_epoch(&c.card);
             if x > last {
                 let which = if runs.len() == 1 {
                     "this card".to_owned()
@@ -1105,8 +1147,8 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
         // n-r2-3): every line `seat` printed.
         let rule_lines: Vec<String> = r.out[rule_from..].to_vec();
         // The range.
-        let axis = ev.axis().has_axis();
-        let last = ev.set_last_valid_epoch().unwrap_or(0);
+        let axis = card_has_axis(card);
+        let last = card_last_epoch(card);
         let (range, lo, hi) = if !axis {
             if let Some((x, y)) = a.epochs {
                 if (x, y) != (0, 0) {
@@ -1138,6 +1180,21 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
             let hi = guard::e_hi(ev, t, horizon);
             (Range::Default { horizon, source }, 0, hi)
         };
+        let mut shape_ranges: Vec<Option<(u64, u64)>> = Vec::new();
+        for k in 0..card.shape_count() {
+            let sev = mr_codec::chain::set_evaluator(&all, ci, k)?;
+            shape_ranges.push(shape_range(&range, &sev, lo, hi, tip));
+        }
+        let hi = match range {
+            Range::Default { .. } => shape_ranges
+                .iter()
+                .flatten()
+                .map(|x| x.1)
+                .max()
+                .unwrap_or(0),
+            _ => hi,
+        };
+        let per_shape = axis && card.shape_count() > 1;
         if let Range::Default { horizon, source } = &range {
             let h = format!(
                 "horizon: {horizon} year{} ({source})",
@@ -1155,11 +1212,43 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
             Range::Epochless => "this card has no epoch axis",
         };
         let mut line = format!("epochs {lo} … {hi} ({how})");
-        if let Some(d) = deadline_span(card, lo, hi, date_tip) {
-            line.push_str(&format!("; {d}"));
+        if !per_shape {
+            if let Some(d) = deadline_span(card.evaluator(), lo, hi, date_tip) {
+                line.push_str(&format!("; {d}"));
+            }
         }
         head.push(line.clone());
         r.line(line);
+        if per_shape {
+            for (k, sr) in shape_ranges.iter().enumerate() {
+                let shape = card.shape(k)?;
+                let sev = shape.evaluator();
+                let label = shape.label();
+                let l = match (sev.axis().has_axis(), *sr) {
+                    (false, Some(_)) => {
+                        format!("{label}: epoch 0 only (this shape has no epoch axis)")
+                    }
+                    (false, None) => {
+                        format!(
+                            "{label}: not scanned: this shape has no epoch axis, so its only epoch is 0"
+                        )
+                    }
+                    (true, None) => format!(
+                        "{label}: not scanned: its last valid epoch is {}",
+                        sev.set_last_valid_epoch().unwrap_or(0)
+                    ),
+                    (true, Some((slo, shi))) => {
+                        let mut l = format!("{label}: epochs {slo} … {shi}");
+                        if let Some(d) = deadline_span(sev, slo, shi, date_tip) {
+                            l.push_str(&format!("; {d}"));
+                        }
+                        l
+                    }
+                };
+                head.push(l.clone());
+                r.line(l);
+            }
+        }
 
         // The members: every one of the range, or the targets' on this
         // card (none for an entry-only run).
@@ -1173,24 +1262,19 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
                 .map(|&(_, e, s)| (vec![e], vec![s]))
                 .collect()
         } else {
-            vec![((lo..=hi).collect(), (0..ev.slot_count()).collect())]
+            shape_ranges[0]
+                .map(|(slo, shi)| ((slo..=shi).collect(), (0..ev.slot_count()).collect()))
+                .into_iter()
+                .collect()
         };
         // Every shape's members (spec §3 *Shapes*: `export` scans every
-        // shape's members, and its recovery ranges run per shape): a later
-        // shape's range is shape 0's, to its own last valid epoch and, in
-        // the default scan, its own e_hi.
+        // shape's members, and its recovery ranges run per shape): each
+        // shape's range is `shape_ranges[k]`.
         let mut shape_pairs: Vec<Vec<(Vec<u64>, Vec<usize>)>> = vec![pairs.clone()];
-        for k in 1..card.shape_count() {
+        for (k, &sr) in shape_ranges.iter().enumerate().skip(1) {
             let sev_set = mr_codec::chain::set_evaluator(&all, ci, k)?;
             let sev = &sev_set;
             let slast = sev.set_last_valid_epoch().unwrap_or(0);
-            let shi = match &range {
-                Range::Epochless => 0,
-                Range::Epochs | Range::Exhaustive => hi.min(slast).max(lo),
-                Range::Default { horizon, .. } => {
-                    guard::e_hi(sev, tip.expect("the tip group was checked"), *horizon)
-                }
-            };
             shape_pairs.push(if narrowed {
                 member_targets
                     .iter()
@@ -1199,7 +1283,9 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
                     .map(|&(_, e, s)| (vec![e], vec![s]))
                     .collect()
             } else {
-                vec![((lo..=shi).collect(), (0..sev.slot_count()).collect())]
+                sr.map(|(slo, shi)| ((slo..=shi).collect(), (0..sev.slot_count()).collect()))
+                    .into_iter()
+                    .collect()
             });
         }
         let members: u64 = shape_pairs
@@ -1923,14 +2009,22 @@ pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failu
                 .collect::<Vec<_>>()
         })
         .collect();
-    let epochless = runs.iter().any(|c| !c.card.evaluator().axis().has_axis());
+    let epochless = runs.iter().any(|c| !card_has_axis(&c.card));
+    let epochless_shape = runs.iter().any(|c| {
+        card_has_axis(&c.card)
+            && (0..c.card.shape_count()).any(|k| {
+                c.card
+                    .shape(k)
+                    .is_ok_and(|sh| !sh.evaluator().axis().has_axis())
+            })
+    });
     // A `--history` run has run it already (journey r4 J7 N-2).
     if !a.history {
-        r.line(ex::history_advice(epochless, &marked));
+        r.line(ex::history_advice(epochless, epochless_shape, &marked));
     }
     for c in &runs {
         let ev = c.card.evaluator();
-        let last = ev.set_last_valid_epoch().unwrap_or(0);
+        let last = card_last_epoch(&c.card);
         let hot = crate::common::seating_card(&c.card, network).hot.is_some();
         // A card any of whose rows the row check refuses never finds
         // nothing, whatever the run's `--epochs` (spec PR 44 (2)).
@@ -2366,8 +2460,12 @@ fn next_targets(v: &[Next]) -> Result<(u64, Vec<Target>), Failure> {
 }
 
 /// The deadlines of epochs `lo` and `hi`, per kind with a deadline function.
-fn deadline_span(card: &Card, lo: u64, hi: u64, tip: Option<Tip>) -> Option<String> {
-    let ev = card.evaluator();
+fn deadline_span(
+    ev: &mr_codec::eval::Evaluator,
+    lo: u64,
+    hi: u64,
+    tip: Option<Tip>,
+) -> Option<String> {
     let mut parts = Vec::new();
     for k in [AbsKind::Height, AbsKind::Time] {
         let (Some(a), Some(b)) = (ev.deadline(k, lo), ev.deadline(k, hi)) else {
diff --git i/crates/mr-codec/src/export.rs w/crates/mr-codec/src/export.rs
index 723d03dc..bd142810 100644
--- i/crates/mr-codec/src/export.rs
+++ w/crates/mr-codec/src/export.rs
@@ -655,11 +655,14 @@ pub fn nothing_found_lines(
 /// The `--history` advice of "Index windows" (spec §7), beside the quick-scan
 /// calls on every run: `epochless` for an epoch-less card, `marked` the
 /// marked rows.
-pub fn history_advice(epochless: bool, marked: &[usize]) -> String {
+pub fn history_advice(epochless: bool, epochless_shape: bool, marked: &[usize]) -> String {
     let mut parts = Vec::new();
     if epochless {
         parts.push("every member of this epoch-less card".to_owned());
     }
+    if epochless_shape {
+        parts.push("every member of a shape with no epoch axis".to_owned());
+    }
     parts.push(if marked.is_empty() {
         "slot 0 and every marked row (this card marks none)".to_owned()
     } else {
```

Run the five rows again: 5 PASS. Commit `export: recovery ranges per shape
(tip, --epochs, --exhaustive, range lines, history advice) (FX GREEN)`.

**Step 3. TRACE.** In `design/TRACE_mr_v0_1.md`, insert this section
immediately before the line `## Counts per phase` (blank line after it):

## Export per-shape epoch axis fix (after J1)

A build defect, no spec change: `export` took the range from shape 0
alone, so on a card whose shape 0 has no epoch axis every later shape was
scanned at epoch 0 only, and on any card shape 0's last valid epoch capped
every later shape under `--epochs` and `--exhaustive`. Report
`agent-reports/export-epoch-scan-fix-plan.md`. Phase **FX**; CLI rows in
`crates/mr-cli/tests/fx_export_epoch_axis.rs` (signet, FX1's children B
and D, tip 1,000,000 / 1,900,000,000).

| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §3 *Shapes* | L11206 | "`export` scans every shape's members, and its recovery ranges run per shape" | a card of shape 0 with no delta and shape 1 with Δ = 52,560: `mr address --shape 1 --epoch 3` is chain 110; `mr export` + tip prints "epochs 0 … 7 (the default scan: e_hi at this tip and horizon)", one range line per shape, members (3, 0) and (7, 0) of shape 1 and no member (8, 0); `address --epoch 8` is refused past e_hi = 7 | A | FX | fx_export_mixed_card_default_scan_reaches_later_shape_epochs | |
| §7 `export` | L30864 | "tip / epoch group is required for a card with an epoch axis" | the same card (its shape 1 carries a delta, §5 "Each shape has its own deltas"): `export` with no tip, `--epochs` or `--exhaustive` exits 1 with the tip-group refusal | P | FX | fx_export_mixed_card_needs_tip | |
| §7 *Recovery* | L31766 | "whose start lies past a card's last valid epoch" | the same card: `--epochs 3..3` scans shape 1's (3, 0) and names shape 0 not scanned, with no "skipped:" line; `--epochs 0..5` runs per shape; `--epochs 9500..9500` is refused at the card's last valid epoch 9488 (shape 1's); `--exhaustive` prints "epochs 0 … 9488" and shape 0 at epoch 0 only | A | FX | fx_export_mixed_card_epochs_and_exhaustive_per_shape | |
| §7 *Recovery* | L31721 | "every member of an epoch-less card (no rollover ever bounds its indexes)" | (build reading, owner ruling) on a card with an epoch axis and a shape without one (shape 0 or shape 1), the `--history` advice names "every member of a shape with no epoch axis" and not "this epoch-less card" | O | FX | fx_export_history_advice_names_a_shape_without_axis | |
| §7 *Recovery* | L31669 | "capped at that shape's own last valid epoch" | a card of shape 0 with Δ = 52,560 (last valid epoch 9,488) and shape 1 with Δ = 26,280 (18,977): `--epochs 9489..9489` scans shape 1's (9489, 0), names shape 0 not scanned, and the exhaustive range is epochs 0 … 18977 | A | FX | fx_export_later_shape_past_shape_0_last_epoch | |


In the `## Counts per phase` table add, after the `**FJ1**` row (and after
any later phase row J1 or J2 added), the row
`| **FX** | export per-shape epoch axis (build defect after J1) | **5** | 0 | 1 | 0 | 1 | 0 | 0 | 3 | — | 0 |`,
and in the `**Total**` row add 5 to Rows, 1 to P, 1 to O and 3 to A.
Run `python3 scripts/trace-quote-check.py` (0 new misses; add no allowlist
entry) and `python3 scripts/test_trace_quote_check.py`.

**Step 4. FOLLOWUPS** (`design/FOLLOWUPS.md`, the entry format in use):
`mr-export-epoch-axis-per-shape` (C-1 and I-1, this report; status
`resolved` by the GREEN commit, its hash in the entry);
`mr-export-epoch-axis-range-lines-owed-to-spec` (R-1 and R-2 texts as built,
for the spec thread; status `owed-to-spec`; only if Brian rules "build
reading"); `mr-create-mixed-card-shape0-epochless-lines` (M-1 above; status
`deferred-minor`, owning phase: the next build PR that touches `create`'s
report).

**Step 5. Toolkit manual** (`mnemonic-toolkit`
`docs/manual/src/40-cli-reference/45-mr.md`, in its own PR, on master after
the J1 manual PR merges). In the `mr export` paragraph that begins "A card
with an epoch axis needs one of the tip", replace its first sentence's
"A card with an epoch axis needs" by "A card with an epoch axis (on a card
of several shapes, any shape with a delta) needs", and insert after the
sentence that ends "and refuses any other range." this sentence:
"The range runs per shape: each shape scans the run's epochs up to its own
last valid epoch (in the default scan, up to its own e_hi), so a shape with
no epoch axis scans epoch 0 only; on a card of several shapes with an epoch
axis the range line, without its deadlines, is followed by one line per
shape, such as ``shape 1 (id 9691750c): epochs 0 … 7; deadlines from height
1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)``, ``shape 0 (id
7f0a0b98): epoch 0 only (this shape has no epoch axis)`` or ``shape 0 (id
9691750c): not scanned: its last valid epoch is 9488``." (If R-1 is ruled
otherwise, use the ruled texts.) The manual's history-advice sentence prints
``run `--history` as well for: …`` and needs no change.

**Step 6. Gate** (capture each run once to a file and grep it):
`cargo nextest run --locked`; `cargo test --locked --workspace --doc --all-features`;
`cargo fmt --all --check`; `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`;
`RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features`;
`bash ci/repro/vendor-freshness.sh`; `python3 scripts/trace-quote-check.py`;
`python3 scripts/test_trace_quote_check.py`; the FX rows by exact name
`cargo nextest run --locked -E 'test(/(^|::)fx_export_(mixed_card_default_scan_reaches_later_shape_epochs|mixed_card_needs_tip|mixed_card_epochs_and_exhaustive_per_shape|history_advice_names_a_shape_without_axis|later_shape_past_shape_0_last_epoch)$/)'`
with the matched count 5 quoted against TRACE in the commit; the `regtest`
job green in CI on the PR head; the toolkit `manual` workflow green on the
toolkit PR head. Then the mandatory whole-diff adversarial review
(`design/agent-reports/whole-diff-mr-fx.md`) before the PR leaves draft.

C / I / M / N: 1 / 1 / 1 / 0
