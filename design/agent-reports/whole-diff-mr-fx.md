r1: 0C/1I/5M/5N

# Whole-diff review: export per-shape epoch ranges (FX), mr #96 + toolkit #108

Reviewer: Opus, 2026-10-16. Diff `0f6ee01e..58d43092` (mr), `origin/master..d477a07d`
(toolkit). Ran on an extracted copy of 58d43092 (`/scratch/code/shibboleth/fx-review`),
with a scratch-only probe test (`zz_review.rs`, never committed) that mints 7 signet cards
plus J1 addenda fixtures and runs 13 export forms and 42 address hand-outs per card. That
came to 406 runs, every one captured to a file. First review of FX. The code is from
d300ea0f (Sonnet, high), applied from the Opus plan; the tests are from 822cd4f5
(Sonnet, extracted from the Opus plan).

**Verdict.** The code is correct on every card kind I ran. The default scan,
`--exhaustive`, `--epochs`, the tip group and the start refusal now cover each shape to
its own end. Every member `address` hands out without an override is inside the default
scan, and `create`'s per-shape "default scan" lines match export at the same tip. One
Important: the TRACE row for the per-shape cap does not test the cap.

## Important

**I-1 [fold, 822cd4f5 / plan]: the per-shape cap and the later-shape scan site can be
reverted with the whole suite green.** TRACE row `fx_export_later_shape_past_shape_0_last_epoch`
quotes L31669 "capped at that shape's own last valid epoch". I ran two separate mutations
against the full suite (`cargo nextest run -p mr-cli`, 2766 tests). Both survive all 2766:
- m13: `export.rs:714` `(lo, hi.min(slast))` → `(lo, hi)` (the cap removed).
- m09: `export.rs:1286`, later shapes back to the pre-fix `(lo, hi.min(slast).max(lo))`.

Both change what the tool prints. m13 turns two-axes `--exhaustive` into `shape 0 (id
9691750c): epochs 0 … 18977; deadlines … to height 998,691,120` plus `skipped: slot 0
at epochs 9489 … 18977 (invalid members)`. m09 adds `skipped: slot 0 at epochs 3
(invalid members)` on swapped `--epochs 3..3`. The row's only run, `--epochs 9489..9489`,
never reaches the cap, because shape 0 drops out at `lo > slast` before the cap applies.
The row claims a rule it does not check: a false PASS.

Fix: add this row to `crates/mr-cli/tests/fx_export_epoch_axis.rs`, with a TRACE row (A,
FX, quote L31669) and the FX count updated. I ran it: it passes on 58d43092 and fails
under m09 and under m13.
```rust
#[test]
fn fx_export_shape_capped_at_own_last_epoch() {
    let o = run("export", two_axes(), &["--epochs", "9486..9492", "--no-child-discovery"]);
    code(&o, 0);
    let t = out(&o);
    for l in [
        "epochs 9486 … 9492 (--epochs)",
        "shape 0 (id 9691750c): epochs 9486 … 9488; deadlines from height 499,844,160 to height 499,949,280",
        "shape 1 (id 3b0fe7d7): epochs 9486 … 9492; deadlines from height 250,552,080 to height 250,709,760",
    ] {
        holds_line(&t, l);
    }
    assert!(!t.lines().any(|l| l.starts_with("skipped: ")), "{t}");
    let o = run("export", swapped(), &["--epochs", "3..3", "--no-child-discovery"]);
    code(&o, 0);
    let t = out(&o);
    holds_line(&t, "shape 1 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0");
    assert!(!t.lines().any(|l| l.starts_with("skipped: ")), "{t}");
}
```

## Q2: mutation table (each site mutated on its own; filter: the FX rows plus `fj1_set_e_hi*`)

| Site | Mutation | Killed by |
|---|---|---|
| :866 tip group | shape 0's axis | `mixed_card_needs_tip` |
| :877 refusal skip | shape 0's axis | `mixed_card_epochs_and_exhaustive_per_shape` |
| :880 refusal last | shape 0's last | `later_shape_past…`, `mixed…epochs…` |
| :1150 / :1151 card axis / last | shape 0's | 2 rows each |
| :1189 default card hi | shape 0's e_hi | `mixed…default_scan…` |
| :1215 card-line deadlines | always | 2 rows |
| :1265 shape 0 pairs | `lo..=hi` | `mixed…epochs…` |
| :1286 later pairs | pre-fix formula | **survives the full suite (I-1)** |
| :2014 history condition | drop `card_has_axis &&` | not by FX; by `fj1_guard…gain_only_j1_lines` and `m12_golden_export_try_seatings` |
| :2023 history arg | `false` | `history_advice…` |
| :2027 nothing-found last | shape 0's | 2 rows |
| :714 cap | drop `.min(slast)` | **survives the full suite (I-1)** |
| :714 start gate | `true.then` | 2 rows |
| :717 default per shape | shape 0's hi | `mixed…default_scan…` |
| :695 `.max()` | `.min()` | 3 rows |
| per-shape `deadline_span(sev…)` | card's evaluator | 3 rows |

## Q1: case table (TIP = 1,000,000 / 1,900,000,000, `--no-child-discovery`)

Shape last valid epochs: Δ1y is 9488, Δ6m is 18977, no axis is 0. "a" is the highest
epoch `address` hands out without an override (with an override it is refused, naming
e_hi). In the per-shape columns, "n/s" means the line `not scanned`, and "0" means the
line `epoch 0 only`.

| Card | default (card / per shape) | a per shape | `--exhaustive` | `--epochs 3..3` | `9486..9492` | `18977..18977` | no tip |
|---|---|---|---|---|---|---|---|
| one, no axis | 0…0 (no axis), unchanged | 0 | 0…0 | refused "use --epochs 0..0" | refused | refused | exit 0 |
| one, Δ1y | 0…7, unchanged | 7 | 0…9488 | 3…3 | clamped 9486…9488 + warning | refused at 9488 | refused |
| mixed [none, Δ1y] | 0…7 / 0, 0…7 | –, 7 | 0, 0…9488 | n/s, 3…3 | n/s, 9486…9488 | refused at 9488 | refused |
| swapped [Δ1y, none] | 0…7 / 0…7, 0 | 7, – | 0…9488, 0 | 3…3, n/s | 9486…9488, n/s | refused at 9488 | refused |
| two [Δ1y, Δ6m] | 0…14 / 0…7, 0…14 | 7, 13 | 0…9488, 0…18977 | 3…3 ×2 | 9486…9488, 9486…9492 | n/s (9488), 18977 | refused |
| two_rev | mirror of two | 13, 7 | mirror | mirror | mirror | mirror | refused |
| three [none, Δ6m, Δ1y] | 0…14 / 0, 0…14, 0…7 | –, 13, 7 | 0, 0…18977, 0…9488 | n/s, 3, 3 | n/s, …9492, …9488 | n/s, 18977, n/s | refused |
| NT + `--card` AQ (J1 Q15) | NT 0…46 / 0…46, 0; AQ 0…46 | – | NT 0…9493 | – | – | – | – |
| addendum [none, AQ block] + NT | 0…46 / 0, 0…46 | shape 1: 45 | 0…18987 | – | – | – | – |

- **Every member `address` hands out is inside the default scan.** On every card, each
  shape's e_hi (taken at the tip less 180 days) is at most export's per-shape range.
- **`create` agrees at the same tip.** Mixed shape 1 prints "epochs 0 … 7". Two prints
  "0 … 7" and "0 … 14". Three prints "0 … 14" and "0 … 7". The addendum prints "0 … 46".
- **`--horizon 30`** runs per shape (two: 0…29 and 0…58).
- **The clamp warning and the "exhaustive range is epochs 0 … L" line** both use the card
  maximum (18977, 9488, 18987).

## Q3: advice lens

| Printed text | Followed literally | Result |
|---|---|---|
| tip-group refusal: "give the tip (--height H --time T …), --epochs a..b or --exhaustive" | each of the three on mixed, swapped, two and three | exit 0, per-shape ranges |
| "epoch X does not exist on this card: its last valid epoch is L" | `--epochs L..L` | exit 0 (two: 18977) |
| "use --epochs 0..0" (no axis on any shape) | as printed | exit 0 |
| "the exhaustive range is epochs 0 … L (`--exhaustive`)" | `--exhaustive` | each shape to its own last; two scans 28,467 members |
| guard.rs:2407 / current.rs:118 "tell them to use `--horizon` or `--exhaustive`" | after `address --beyond-horizon --shape 1 --epoch 18977` on two, `--exhaustive` | covers it (shape 1 0…18977); this was I-1 of the plan, now fixed |
| `--history` advice "every member of a shape with no epoch axis" | `--history` with the same args | exit 0 and scans that shape at epoch 0 (default/exhaustive). See N-1 for `--epochs a..b` with a > 0 |
| per-shape lines (R-1) | informational | true in all 406 runs |

Create-input table: every flag the new or changed texts name (`--height`, `--time`,
`--epochs`, `--exhaustive`, `--horizon`, `--history`) exists on `mr export` and parses
as printed. No new flag. Kits (`kits.rs:2948`, `:2968`, `:3833`) and `handout.rs:856`
always pass the tip, so the wider tip requirement strands no printed command.

## Q4: other verbs

`address`, `member`, `current` and `verify` read the `--shape` set evaluator or any
shape, and agree with export (table above). `create` prints per-shape ranges that match.
No C or I. The Minors below cover texts still worded from shape 0 or from the card.

## Q5: manual (#108)

Byte-checked against the runs: the three example lines match `mixed__export_default`
(shape 1 and shape 0) and `two__export_e9489` (shape 0), with a newline inside a code
span rendering as a space. So does the wording of the tip requirement. See M-3 and N-2.

## Minor

- M-1 [fold]: `export.rs:1595`. The "no member…" and q10 lines need `!pairs.is_empty()`
  (shape 0's pairs only). Shape 0 now has no pairs when the start lies past its end, so a
  run whose later shapes' members are all skipped prints no "no member … is scanned …
  keep this card" line. This needs two unusual conditions: (1) `--epochs a..b` that starts
  past shape 0's end, and (2) every later-shape member in that range skipped (row check,
  written form, or a no-path row). Fix: test `shape_pairs.iter().all(Vec::is_empty)`, not
  `pairs`.
- M-2 [pre-existing]: export's skip reporting reads shape 0 only. This covers `rc_skipped`
  (:1114), `card_notes` (:1345), the q10 logic (:1595) and the nothing-found `refused`
  (:2035), all on `ev` (shape 0). A later shape's row-check skips get no `skipped:` line
  and no "keep this card" cause. This needs two unusual conditions: (1) a later shape
  that breaks owner policy, and (2) funds at a member that `address`/`member` refuse.
  File it in FOLLOWUPS.
- M-3 [fold, toolkit d477a07d]: `45-mr.md` says "(in the default scan, up to its own
  e_hi)". On a set with addenda this is the set-wide e_hi capped at the shape's last
  valid epoch (NT shape 0: 46, not its own 23). Reword to "up to its e_hi (on a set with
  an addendum among the cards given, the set-wide e_hi, capped at that shape's last valid
  epoch)".
- M-4 [pre-existing; extend FOLLOWUPS `mr-create-mixed-card-shape0-epochless-lines`]:
  on a mixed card, `create` also prints two shape-0 lines that are false of the card:
  `create/policy.rs:373` "the heir's default scan: epoch 0 only (this card has no epoch
  axis)", and `create.rs:4261` "horizon: 20 years: the heir's default scan covers epochs
  0 … 0" (seen on the addendum [none, AQ]). The second prints for shape 0 with no axis
  check; later shapes check the axis at :4303.
- M-5 [pre-existing]: `mr-codec/src/error.rs:3052`. `address`/`member --shape 0 --epoch 3`
  on a mixed card is refused with "this card has no epoch axis, so only epoch 0 exists".
  It fails closed, but the text is false of the card. Say "this shape" when the card has
  two or more shapes.

## Nit

- N-1: on a mixed card, `--epochs 3..3` prints the advice "every member of a shape with no
  epoch axis", but a `--history` rerun with the same args does not scan that shape (its
  line reads "not scanned").
- N-2: the manual says "a shape with no epoch axis scans epoch 0 only". Under `--epochs
  a..b` with a > 0 it is "not scanned".
- N-3 [pre-existing]: `root_procedures.in:802` writes `mr export --seeds BOB_PLATE --keys …`
  with no card, network or tip, as prose.
- N-4: `shape_range` and the "not scanned: its last valid epoch is {}" line use
  `unwrap_or(0)`. An axis shape with no valid (0, s) would read "last valid epoch is 0";
  I did not reach this through `create`.
- N-5: `set_evaluator(&all, ci, k)` is built twice per shape (`export.rs:1185` and
  `:1275`); reuse the first.

Deferred minors in touched text: the new M-1 FOLLOWUPS entry (create) stays Minor.
Extend its text as M-4 says.

0 C / 1 I / 5 M / 5 N
