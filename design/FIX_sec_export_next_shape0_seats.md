# FIX: sec-export-next-shape0-seats (`export` fills a refused `--next` target from shape 0's mapping)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Track: small-fix. Class: wrong descriptors printed for a
recovery by hand (no funds move; graded I). No new flag, type, command, public API, printed text or spec sentence;
one exit code changes (a run that refused, exit 1, now completes, exit 0), as the spec already decides.

Base: mr origin/master `9956e5923d493232f282e869a71eb7850c9eded3` (Rust 1.85.0). Line numbers are at that base.
Gate: `scripts/sec-export-next-shape0-seats-fix-gate.sh` (committed with this document; its header says what it does
not cover). Rows: the sidecar `design/FIX_sec_export_next_shape0_seats_rows.rs`.

## 1. What this closes

- Coordinator security sweep unit `export-next-shape0-seats` (`reports/security-sweep/grade/routing.md`), graded row
  `xr-s16-u1-addendum-next-descriptors` (I) in `agent-reports/grade-security-sweep-mr-2.md`.
- mr FOLLOWUPS `xr-s16-u1-addendum-next-descriptors` (`design/FOLLOWUPS.md:8245-8251`), all of it but its last
  sentence (the `spend_header_for` child-note check, `crates/mr-codec/src/export.rs:400-415`), which this FIX does not touch: it is
  re-filed as its own line (section 9).

## 2. The defect

Spec §3 *Shapes* (L11086-11090): "shape 0 uses exactly `@0 … @(n₀−1)` … Only an addendum writes shape 0's mapping
(§5d)"; §5d (L21222-21223): "Shape 0 of an addendum carries an explicit mapping … because it need not use seats
0 … n₀ − 1". So on an addendum shape 0's own `@j` sits at card seat `mapping[j]` (`CardShape::seats`,
`crates/mr-codec/src/card.rs:1141-1150`).

`export`'s loop over the `--next` member targets the row check refuses (`crates/mr-codec/src/app/export.rs:852-950`)
fills each seating's descriptor at `:896-898` with `Enumerated::filled_descriptor(card.descriptor(),
&seating.letters)`, which keys `@j` from card seat j for every card seat (`crates/mr-codec/src/seating.rs:617-620`).
The scanned members' descriptors (`member_descs`, `export.rs:2486-2488`) already use
`filled_shape_descriptor(shape.descriptor(), letters, &shape.seats())`. `card.descriptor()` is shape 0's payload and
the loop's evaluator is shape 0's (`set_evaluator(&all, ci, 0)`, `:460`), so only shape 0's mapping is in play. It is
the only `filled_descriptor` caller under `crates/mr-codec/src/app`.

On an addendum (this release writes them: `crates/mr-codec/src/app/create/chainrun.rs:885-888, 964`), with a
`--next` target on a row the row check refuses (a card of another release), the holder sees, on base:

- given the seeds of shape 0's seats only (an addendum's parent seats in no shape of it are "never missing",
  `seating.rs:603-613`): the whole run refuses, exit 1, `mr: seat @1, letter C: no seed and no plate given: …` (seat
  @1 is a parent seat the addendum does not use);
- given every card seat's seed: exit 0, and the printed "receive"/"change" pair carries card seat 1's key at shape
  0's `@1`, under card seat 3's origin path (`[b5120337/270028h/1h/3h]…` in the RED below): a descriptor that holds no
  coin, offered "for a recovery by hand with other tools".

## 3. Rule (spec delta)

None. The spec already decides the result: §3 *Shapes* and §5d place shape 0's `@j` at card seat `mapping[j]`, and
§7 `export` *Members the row check refuses* (L33182-33190) prints "the member's split-chain pair" under the head it
gives; the build impact note (14) of the J3 spec PR (L10289-10300) already holds every verb to the shape's mapping.
No errata entry. The holder-visible lines (the head, "  receive: …", "  change: …", the missing-seat heads) keep
their texts; only the keys in the pair, and the exit status of the first case above, change.

Decided edge cases:
- A seating that leaves a seat missing still prints the per-seating missing-seat head (`export.rs:883-893`, before
  the fill): `Enumerated::missing` already skips an addendum's unused parent seats, so the new fill never meets an
  empty seat it needs (its `SeatMissing` refusal stays unreachable here, as in `member_descs`).
- A non-addendum card: `shape(0).seats()` is `0 … n₀ − 1`. Where the card seats are exactly shape 0's (one shape,
  or later shapes adding no seat) the fill is the one before and the output is unchanged (the existing `pr44_*` and
  `pr48_*` target rows are the control; section 7). Where later shapes add seats, the fill no longer hands those
  seats' keys to shape 0's payload as extra `@j` entries; the author did not run that case at base (no row pins it;
  the new fill is `member_descs`'s, which the scanned members of such cards already use).
- Shapes k ≥ 1: not reached by this loop (its targets are shape 0's, `export.rs:637-650`); unchanged.

## 4. Code delta (`crates/mr-codec/src/app/export.rs:896-898`, one call)

Replace the call

    choice.seats.filled_descriptor(card.descriptor(), &seating.letters)?

by

    choice.seats.filled_shape_descriptor(card.descriptor(), &seating.letters, &card.shape(0)?.seats())?

(rustfmt splits it over five lines; the gate's `green` stage counts the NEW call with white space collapsed). Update
the comment above the loop (`:852-857`) to add, after "while the target is emitted under some seating;": "its
descriptors are filled as `member_descs` fills a member's, shape 0's own `@j` at its card seat;". No other source
file changes. mr-gui (refugium-wallet) takes the fix with its next mr-codec pin bump; no mr-gui code change.

## 5. Rows (new file `crates/mr-cli/tests/sec_export_shape0.rs`, a `#[path]` pair in `tests/all.rs`)

The file is committed with this FIX as the sidecar `design/FIX_sec_export_next_shape0_seats_rows.rs`, sha256
`d95cb263dcab74fbba91341717ea23cfc0f51e74e450b8179779720053ca49a6`. The build copies it byte for byte to
`crates/mr-cli/tests/sec_export_shape0.rs` (the gate's `green` stage checks the copy with `cmp`) and adds
`#[path = "sec_export_shape0.rs"]` / `mod sec_export_shape0;` to `tests/all.rs` after `mod sw1122c_items;`.

Fixtures, all on **signet**:

- **N**: fj1's fixture N with `--network signet` (`n_args`; seats B, C, F; K = 2; S_total 18).
- **ADD** (hand-written; this release's `create` refuses its row): an addendum of N (σ_base 2, n_new 1, m 4, seat map
  B, C, F, G), one shape, shape 0 `wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1950000000),older(144)))))` with
  mapping `[0, 3]`, the Fingerprints TLV of B and G, epoch axis Δh 52,560, Δt 15,778,800, anchor height 900,000; slot
  1 the row `keep to-deadline:0` (m11_cross's mixing row: timelock mixing at every epoch). Digest prefix `c984428a`.
- **Oracle**: member (0, 0) of ADD, which `export` prints through `member_descs` (`--next 0:c984428a:0/0`, seeds B@0,
  G@3): its receive descriptor's keys, `[8d8cd58a/270028h/1h/0h]tpubDC2Q4xK4XH72GJow…` (B) then
  `[2a3ed0c9/270028h/1h/3h]tpubDC2Q4xK4XH72QA79…` (G). The row asserts the oracle's fingerprints and paths first.

| Row | Command (beside N's strings, `--card <ADD>`, `--network signet`, the fixture tip) | Base output (RED, as run) | After the fix |
|---|---|---|---|
| `sec_export_next_shape0_seats_shape_seeds` | `mr export --seeds <B@0> <G@3> --next 0:c984428a:0/1` | FAIL at `sec_export_shape0.rs:189:5`, `left: Some(1)` `right: Some(0)`; stderr ends `mr: seat @1, letter C: no seed and no plate given: give seat @1's seed with \`--seeds\` or its mk1 plate with \`--keys\`; … (seat @2 (letter F) is missing too)` | exit 0; stdout holds the head and pair below; each line's keys equal the oracle's |
| `sec_export_next_shape0_seats_every_seed` | `mr export --seeds <B@0> <C@1> <F@2> <G@3> --next 0:c984428a:0/1` | FAIL at `sec_export_shape0.rs:210:9`: `left: ["[8d8cd58a/270028h/1h/0h]tpubDC2Q4xK4XH72GJow…", "[b5120337/270028h/1h/3h]tpubDC2Q4xK4XH72RCQj…"]` `right: [… "[2a3ed0c9/270028h/1h/3h]tpubDC2Q4xK4XH72QA79…"]` (C's key at G's place) | exit 0; the same head and pair as the first row |

Expected stdout after the fix (both rows; seen with the trial patch of section 4, not committed):

    member (0, 1) [card c984428a] is skipped (owner policy, which `create` refuses: the row creates timelock mixing on a path (a height and a time after(), or a block and a time older(); BIP 379)); its descriptors, for a recovery by hand with other tools:
      receive: wsh(or_d(pk([8d8cd58a/270028h/1h/0h]tpubDC2Q4xK4XH72GJowD4aqmp7XH2veN5Wg9VReAgPN4n4MjgxG9uwCahiSEASH3ZnyKm3Za58x5uoFvDXGPxYR92e4DH2GXS2YYTm73cQUgHK/6/*),and_v(v:pkh([2a3ed0c9/270028h/1h/3h]tpubDC2Q4xK4XH72QA79JG8c7wo5CBwAUMjDvETjV4RPUysb8RkVWwSwyPCJF4p7HYPybmRes1zASqtMDQpYNgAijgAQaDKZdy7ZVfNqm72b3Zt/6/*),and_v(v:after(1950000000),after(900000)))))#03r78lmk
      change: wsh(or_d(pk([8d8cd58a/270028h/1h/0h]tpubDC2Q4xK4XH72GJowD4aqmp7XH2veN5Wg9VReAgPN4n4MjgxG9uwCahiSEASH3ZnyKm3Za58x5uoFvDXGPxYR92e4DH2GXS2YYTm73cQUgHK/7/*),and_v(v:pkh([2a3ed0c9/270028h/1h/3h]tpubDC2Q4xK4XH72QA79JG8c7wo5CBwAUMjDvETjV4RPUysb8RkVWwSwyPCJF4p7HYPybmRes1zASqtMDQpYNgAijgAQaDKZdy7ZVfNqm72b3Zt/7/*),and_v(v:after(1950000000),after(900000)))))#vtj0wg8d

The rows assert the keys against the oracle, not the checksummed strings (a later change of the member's chain or
lock values would otherwise strand them).

Mutants the rows kill (the gate runs the second):
- the base call (`filled_descriptor`, card seat j at `@j` over every card seat): both rows fail (above);
- `filled_shape_descriptor(card.descriptor(), &seating.letters, &(0..card.descriptor().n).collect())` (shape 0's `@j`
  read as card seat j, the plausible half-fix): both rows fail at the same points.

Run by exact name: `cargo nextest run --locked -p mr-cli -E
'test(/^sec_export_shape0::(sec_export_next_shape0_seats_shape_seeds|sec_export_next_shape0_seats_every_seed)$/)'`:
2 tests run.

## 6. TRACE (new section, before `## Phase close notes`)

The build adds, verbatim (the gate's `green` stage checks the head and both row names; `trace-quote-check.py` and
`trace-runs-check.py` pass on it: checked by the author on the trial tree, 0 new misses):

    ## FIX sec-export-next-shape0-seats

    Spec §3 *Shapes*, §7 `export` *Members the row check refuses*: a refused `--next` target's descriptors on an addendum read shape 0's `@j` at card seat `mapping[j]`. Rows in `crates/mr-cli/tests/sec_export_shape0.rs` (signet; the addendum hand-written, its slot 1 a row `create` refuses).

    | Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
    |---|---|---|---|---|---|---|---|
    | §7 | L33182 | "A member's descriptors are printed only for a `--next` member target the row check refuses, per seating" | N on signet, its addendum (shape 0 `@0`, `@1` at card seats 0, 3; slot 1 timelock mixing), seeds B@0 and G@3 only, `--next 0:<d8>:0/1`: exit 0; under the head "member (0, 1) [card <d8>] is skipped (owner policy, which `create` refuses: <mixing cause>); its descriptors, for a recovery by hand with other tools:" the receive and change lines' keys are exactly member (0, 0)'s (B's at `/270028h/1h/0h`, G's at `/270028h/1h/3h`) | O | FIX | sec_export_next_shape0_seats_shape_seeds | GREEN |
    | §3 | L11089 | "Only an addendum writes shape 0's mapping" | the same run with every card seat's seed (B@0, C@1, F@2, G@3): exit 0; the same head; the receive and change lines' keys are exactly member (0, 0)'s, never C's key at shape 0's `@1` | O | FIX | sec_export_next_shape0_seats_every_seed | GREEN |

Neither row is about a command `mr` prints: no `scripts/trace-runs-rows.txt` entry, no allowlist entry.

## 7. Tests that change

None but the two new rows. The author ran the whole workspace suite once on the trial tree (base plus section 4's
call, the rows, the TRACE section and the CHANGELOG bullet; `cargo nextest run --locked --workspace`, private target
dir): "5315 tests run: 5315 passed, 35 skipped", no failure, no snapshot change. The refused-target rows on
one-shape cards, whose fill is unchanged, stay as they are and are this FIX's control:
`pr44_export_target_descriptor_lines` (`crates/mr-cli/tests/pr44_build.rs`), `pr48_export_p2sh_skip_line_and_heads`
(`crates/mr-cli/tests/pr48_build.rs:144`), `pr44_target_head_texts` (`crates/mr-codec/tests/pr44_build.rs:336`).

## 8. Holder-visible texts, manual, CHANGELOG

- No new or changed text: no WORDING_REVIEW row.
- No `mr` flag or printed-text change: no toolkit manual change (`45-mr.md`), no `ci/toolkit-manual.rev` bump.
- CHANGELOG, `## Unreleased`, a bullet after the last one there (the gate's `green` stage checks its first words):
  "- `mr export` prints a `--next` member target the row check refuses on an addendum with shape 0's keys at the
  card seats its mapping names; it put card seat j's key at shape 0's `@j` (another seed's key in the printed
  descriptors), or refused for want of a parent seat the addendum does not use."

## 9. FOLLOWUPS (no line in the PR; direct-pushed after the merge)

After the merge, a direct push appends (the old item is in the old format, so the close is a new-format line with the
old slug as id; `<merge-sha>` is the merge commit's sha):

    - [xr-s16-u1-addendum-next-descriptors] status=closed@<merge-sha> grade=I kind=funds owner=none filed=2026-11-11 src=design/FIX_sec_export_next_shape0_seats.md refs=xr-s16-u1-spend-header-child-note :: export fills a refused --next target's descriptors from shape 0's mapping (rows sec_export_next_shape0_seats_*); the spend_header_for child-note check moved to its own line (2026-11-23: FIX sec-export-next-shape0-seats).
    - [xr-s16-u1-spend-header-child-note] status=open grade=M kind=funds owner=none filed=2026-11-23 src=design/FOLLOWUPS.md#xr-s16-u1-addendum-next-descriptors :: Check whether spend_header_for's child note ("drop the seed it names", crates/mr-codec/src/export.rs:414), followed through `mr member`, leaves the hot seat empty (split from xr-s16-u1-addendum-next-descriptors; untouched by FIX sec-export-next-shape0-seats).

## 10. Gate

`scripts/sec-export-next-shape0-seats-fix-gate.sh` (no argument: `anchors`, `red`, `mutant`; the builder runs
`green` on the build tree; `self-test` shows `green` failing on the unbuilt base). Author's runs: section 11.

## 11. Author's runs

Every gate stage, on the author's tree (base, the sidecar, this document and the gate; `green` on the trial tree of
section 7, its code change not committed):

    anchors: PASS (OLD call once, the only app/ caller; TRACE section and rows file free at 9956e5923d493232f282e869a71eb7850c9eded3)
    red: PASS (2 run, 2 fail at 9956e5923d493232f282e869a71eb7850c9eded3, each at its expected point)
    mutant: PASS (identity seats over shape 0's n: 2 run, 2 fail)
    green: PASS (2 run, 2 pass; NEW call; TRACE, CHANGELOG; quote and runs checks)
    self-test: PASS (green fails on the unbuilt base: 8 failed checks)

On the trial tree also: `cargo fmt --all --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0,
no warning; the full suite as in section 7. Not run by the author: rustdoc, doc tests, vendor freshness, the
regtest job, Windows and macOS (the builder's phase close).
