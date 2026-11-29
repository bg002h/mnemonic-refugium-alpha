# Whole-diff review r3: M12 (`mr export`) r2 fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a`, HEAD `66bb25b`.
- **Reviewed:** `git diff f386ff0..66bb25b`, which is the r2 fold. It has 3 commits: RED `d666923`, GREEN `f28df01` and docs `66bb25b`.
- **Prior reviews:** `whole-diff-mr-M12.md` and `whole-diff-mr-M12-r2.md`.
- **Reviewer:** independent adversarial confirmation reviewer (r3), 2026-09-29.
- **Method:**
  - No source file was modified.
  - The probes were one throw-away integration test file, `crates/mr-cli/tests/zz_r3_probe.rs`, built on the `m11_common`/`m12_common` fixtures. It held CLI probes and one library-level probe. It was run, then deleted, so the tree is clean.
  - Probe outputs are in `/home/claude/scratch-r3/` (`probe1.log`, `probe2.log`, `probe-*.txt`).
  - No `--release`, and nothing under `/tmp`.

## Verdict

**RED: 1 Important, 2 Minor, 2 Nit.**

The fold's no-TLV half is right. The r2-I-1 case, the 3-not-81 count, the K bounds, the bindings, the Pubkeys-TLV seats and the r2 minors and nits all check out (see "Confirmed").

The **Fingerprints-TLV half of the whole-fill rule is not implemented as E46 states it** (r3-I-1). Suppose another seed of the letter, whose fingerprint is no seat's, is given too. Then a stray seed's same-fingerprint unplated seat is taken by that seed as an fp candidate first. The stray's whole fill shrinks to its plated seat, and the only emitted "stray" seating is a mixed fill, which E46 itself says "cannot be the real wallet". The correct wallet is never emitted, and the count line says every seating emits.

## Critical

None.

## Important

### r3-I-1: under a Fingerprints TLV, a stray seed's whole fill loses every unplated seat of its fingerprint that `fp_candidates` hands to another seed of the letter; the real wallet is silently not emitted

**Where:** `crates/mr-codec/src/seating.rs`. The run order is `bc()`, then `e()`, then `fp_candidates()`, then `stray_fills()`, set at `:1266-1275`.

1. `bc()` (`:1776-1787`): under TLV, a seat whose only fingerprint-matching seed is a stray stays open.
2. `fp_candidates()` (`:1868-1926`): it then claims that open seat for every letter seed whose fingerprint is no seat's, and inserts it into `candidates`. The stray is excluded, because it is in `in_candidates`.
3. `stray_fills()` (`:1939-1977`): its filter `f.is_some() || !self.out.candidates.contains_key(&j)` (`:1950`) then drops that seat from the stray's group.

This contradicts E46 (`SPEC_ERRATA_mr_v0_1.md:2439-2446`): "with one [a Fingerprints TLV], the seats of its fingerprint".

**Probe.** The card is `HOT` with letters A, B, C, A and a Fingerprints TLV. Seats 0 and 3 both declare seed A's fingerprint `5bd0c5f2`. Inputs: a wrong plate at seat 0 (another seed's key, no fingerprint), the correct plates 1 and 2, and `--seeds <owner A>,<stranger A (dd190b9a)>`. The result:

```
rule: @0=plate 1, @1=plate 2, @2=plate 3, @3=undecided
seatings: 2: 4 descriptors, 4,400 scripts per window, about 61 s
seating 1 of 2: @0=plate 1, @1=plate 2, @2=plate 3, @3=seed 2 (dd190b9a)
seating 2 of 2: @0=seed 1 (5bd0c5f2), @1=plate 2, @2=plate 3, @3=seed 2 (dd190b9a)
warning: seat 3, letter A: no given seed has its fingerprint; seeds 2 are tried there as candidates
```

- The run exits 0.
- At library level, `factors = [letter A: 1, "seats @0: the rule's fill or a stray seed's": 2]` and `candidates = {0: [seed 1], 3: [seed 2]}`.
- The wallet's own seating is `@0=seed 1, @3=seed 1`: the run with the owner seed and plates 1 and 2 alone emits it, 2 descriptors. It is **not a subset** of the output.
- Seating 2 fills two seats that share one fingerprint with two different seeds. This is exactly the mixed fill the fold forbids.
- The warning is false: seed 1 does have seat 3's fingerprint.
- Controls:
  - Without the stranger, the same run emits the owner's whole fill `@0=seed 1 … @3=seed 1` (subset true).
  - Without the wrong plate, the owner fills both seats.

**Failure scenario.**
- An heir holds a TLV card, a plate at seat 0's path that is not the owner's key, and the owner's seed A.
- To be safe, the heir also passes seed A under the other passphrase they suspect. That is a letter-A seed with an unknown fingerprint.
- `export` prints two seatings, both "emitting", and neither is the wallet. A scan finds nothing, and nothing on stdout says a seating was dropped.
- It needs two input errors: a wrong plate and an extra same-letter seed. So it is Important, not Critical. But it is silent, and it is the TLV half of r2-I-1, which the fold claims closed.

**Coverage gap.** `m12_export_seatings_property_seed_fill_kept` builds every case with `lettered(tpl, letters, false)` (`crates/mr-cli/tests/m12_fold_r2.rs:244`), so it has no Fingerprints TLV. n-r2-6's point about the TLV half stands.

**Fix.**
- A seat whose fingerprint-matching seeds are all strays should belong to the strays' group before `fp_candidates` runs. Two ways:
  - run `stray_fills` first and have `fp_candidates` skip the seats it took;
  - or mark such seats `decided` in `bc()`.
- `fp_candidates` must not claim a seat that a given seed's fingerprint matches (its warning then becomes true).
- Add a TLV case to the property row, and a vector row with the probe above.

## Minor

- **m-r3-1: a stray group can include a seat held by an undecided plate group, and under `--try-seatings` the plate pick overwrites the stray's fill.**
  - `stray_fills` (`seating.rs:1945-1952`) filters on `seats[j]` and `candidates` only. A seat in `self.out.undecided` has neither, so it joins the stray's group.
  - `enumerate` pushes candidate groups first and plate groups after (`:685-760`). In the product, the plate group's `(s, …)` pick then overwrites `seats[s]` and `picked[s]`. The result is a "whole fill" that is not whole: the stray at seat 0, and a plate or `missing` at the undecided seat.
  - The count stays consistent, so the refusal does not fire.
  - Found by code reading. It needs a letter with one seat on a unique path and another on a path shared with an undecided group, which the fixtures cannot build cheaply, so it was not probed.
  - Fix: exclude undecided seats in `stray_fills` (and state what the stray does there), or refuse the combination.
- **m-r3-2: the property row checks only whole fills that emit alone.** `m12_export_seatings_property_seed_fill_kept` `continue`s whenever the seed-alone run is not exit 0 (`m12_fold_r2.rs:275`). That is fine. But together with the fps=false-only grid, the row cannot see r3-I-1. Extend it as described under r3-I-1.

## Nit

- **n-r3-1:** n-r2-1's relabel (`crates/mr-cli/src/current.rs:158-166`) strips only a leading `"slot {s}: "`. A marked row's ending error whose text names its slot mid-sentence would read "wallet at slot s: … slot s …". That is harmless, and no current error text does it.
- **n-r3-2:** n-r2-2's exit-2 audit (`m12_fold_e45.rs:153-166`) catches `exit_codes::USAGE` and `USAGE:`, but not a bare literal `2` passed to an exit constructor. It is acceptable as a guard, but narrower than its comment claims.

## Confirmed (probe evidence)

**1. The r2-I-1 case.** Card `HOT`, no TLV, letters A, B, C, A, plates 0 … 2, a stranger A:

```
seatings: 2: 2 descriptors (1 of the 2 seatings leaves a seat missing and emits nothing), …
seating 1 of 2: @0=plate 1, @1=plate 2, @2=plate 3, @3=missing
seating 2 of 2: @0=seed 1 (39894338), @1=plate 2, @2=plate 3, @3=seed 1 (39894338)
```

Seed A fills seats 0 and 3 together. The TLV variant with the owner's seed only (no stranger) also gives `@0=seed 1 … @3=seed 1`, subset true.

**2. Count equals emitted.** With 4 plated seats and 2 strays (no TLV), each run below gives `seatings: 3`, 3 labelled seatings, 6 descriptors, and @0/@3 always one fill:

| `--try-seatings` | Result |
|---|---|
| none | 3 seatings |
| (bare) | 3 seatings |
| `3` | 3 seatings |
| `6` | 3 seatings |
| `1` | exit 1, "3 seatings exceed the bound 1! = 1" |
| `2` | exit 1, "… 2! = 2" |

A stray B added beside one stray A and the owner A gives 4 (= 2 × 2), all labelled. `enumerate`'s refusal (`seating.rs:763-771`) is now a plain `Err` in every build, and the m-r2-4 row pins it.

**3. Bindings and Pubkeys-TLV seats.**

| Run | Result |
|---|---|
| `@0=<plate 1>` with a stray A | `seatings: 1` (the group's whole fills and factor removed) |
| `@3=<plate 4>` | `seatings: 1` |
| `@1=<plate 2>` (outside the group) | still `seatings: 2`, the stray's whole fill kept |
| Plates 0 … 2 with `@0=` bound | `bound: … @3=missing`, `seatings: 1: 0 descriptors (1 of the 1 seatings leaves a seat missing …)`. Consistent |
| Seat 3 keyed by the Pubkeys TLV, no Fingerprints TLV | a0 sets the stray aside ("the card carries its xpub and seed 1 derives another"), `seatings: 1` |
| Seat 3 keyed by the Pubkeys TLV, with Fingerprints TLV | 2 seatings, and seat 3 is `the card's xpub` in both |

In every case, seat 3 is never displaced.

**4. The r2 minors and nits.**

| Item | Status |
|---|---|
| m-r2-1 | The count line counts emitting seatings and names the silent ones, with the right singular and plural |
| m-r2-2 | One text for two k and for a targetless repeat |
| m-r2-3 | `LAST_WINDOW` replaces both continuations. `next_line` tests `k > MAX_WINDOW` on the k+1 it is given, and `gap_continuation` tests `k >= MAX_WINDOW`: consistent. The heir-mode `replace` uses the same function |
| m-r2-4 | Folded |
| n-r2-1 | Folded |
| n-r2-2 | Folded (recursive scan and exit-2 names; see n-r3-2) |
| n-r2-3 | Folded: `rule_lines` copies every line `seat()` printed (only `rule:` and `bound:`) |
| n-r2-4 | Folded: the discovery count line and the hit text without the command |
| n-r2-5 | Recorded in E46 |
| n-r2-6 | Partial (TLV missing, see r3-I-1) |

The E46 and FOLLOWUPS text matches the behaviour, apart from r3-I-1's TLV clause.

**5. Secrets.**
- I ran with `--seeds` (a stray and the owner, as ms1), plain, with `--history`, and with `--try-seatings 1`. I also forced a K-bound refusal with 5 strays.
- No output (stdout or stderr) contained either seed's ms1 string or its first 20 characters, `xprv` or `tprv`.
- The new texts carry only positions, fingerprints and plate labels: the stray labels `seed n (fp)`, `stray_what`, the count-line suffix, `LAST_WINDOW`, the relabelled current refusal and the heir-file lines.
- The stem prints `<seed n>` placeholders.
- `Candidate` holds xpubs only. No new `Debug` derive holds secret material.

## Gates

Each gate ran once, with its output captured to `/home/claude/scratch-r3/*.log`. nextest is not installed, so the test gate is the CLAUDE.md fallback.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: **1,176 passed**, 0 failed, 1 ignored. This matches the fold's log |
| `cargo test --locked --doc` | exit 0, 1 passed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0, "OK" |
| M12 TRACE rows | **132 names**, all unique (109 build, 15 fold, 8 r2) |

**How the 132 were checked.** The names are extracted from every `| M12 |` row, taking the field after the phase, so the escaped-`|` quotes are handled. For each name:
- `fn <name>(` is defined exactly once under `crates/`;
- the captured workspace log has exactly one `test <name> ... ok`.

That gives **132 of 132**, with no row ignored, missing or duplicated.
