# Whole-diff re-check: spec PR 34/35 minors fold (eec99c3e5, 5db3b403d, 476b5ddc3, a69787545; toolkit 56a65a6)

Scope: r1 M-1, M-2, M-3, N-1..N-4 (`whole-diff-mr-PR34-35.md`, 5d14d6632) and r2 M-5, N-5
(`whole-diff-mr-PR34-35-r2.md`, 5c2165d67). Spec: `design/SPEC_refugium_mr1.md` (normative).
Method: read the four commits and the manual commit; ran the three new tests and the two edited
upgrade-text tests plus the rewritten `pr35_tlv_handout_vec_explicit_paths_warned` (all pass); recomputed
the TRACE table by hand. The would-fail-without-the-fix check is by reasoning from the code (a
temporary revert of the sources was not permitted in this session; the tree is clean).

## Verdict

**GREEN: 0 Critical / 0 Important / 0 Minor / 1 Nit** (new). All nine findings are fixed and match the spec.

## Per-finding status

- **r1 M-1 (member.rs:491-508): fixed.** `hot_own` is `Some` only when a given seed fills the hot seat
  with no `child` line and none with a `child` line. A given parent (child line present) now yields
  `None`, so the set-aside test never runs: the owner's run, one destination, no heir line. Spec §7
  `member` (L12399-12403, "filled from a given parent seed, its own words given or not, counts the hot
  child") is matched. The child's own words alone still give `Some` (R4-14 behaviour kept); the parent
  alone still gives `None`. Test `pr3435m_heir_shape_parent_and_child_words_counts_child` covers both
  orders of parent / child words / heir seed. Without the fix the child-words line has
  `child.is_none()` so `hot_own` is `Some`, `heir_shape_hot` can return `SetAside`, and the test's
  `lacks(EITHER_DEST)` / `lacks(heir line)` fail. Sound.
- **r1 M-2 (create.rs:2886-2962, kits.rs): fixed.** `remint_inputs` takes `letters.letters` and always
  sets `seat_map` (typed text, else the letters joined by commas, one per stored seat), which is the
  form `--seat-map` takes (`seat_map()` at create.rs:591, "one letter per stored seat"). Spec §7 kit
  notes L11465 lists the seat map among the inputs the kit knows. Applies to `upgrade` too (upgrade.rs
  takes `--seat-map`). Seat letters are public values; no secret reaches the note.
  `pr3435m_remint_note_seat_map_from_seeds` checks the note text and then re-runs `create` from the
  note's inputs with no seeds and compares the card strings, so it fails without the fix (no seat map
  in the note; the re-run is refused "seat @0 has no letter"). Sound.
- **r2 M-5 (kits.rs:469-477, 1887-1891; create.rs:2273-2278): fixed.** `KitSeat::card_fingerprint` carries
  the fingerprint the card declares (`card_fps[i]`), and `card_counts` reads
  `card_fingerprint.or(fingerprint)`. For the J7 `upgrade` seat declared `00000000`, the card counts no
  longer, so a sealed heir gets `SEAT_KEY_PASSPHRASE_NOTE` alone (spec §1a L3959-3969). The seat-key
  lines and seed references still use the seed's fingerprint. Test
  `pr3435m_sealed_heir_zero_declared_seat_key_note_only` asserts the TLV holds `00000000` for @1, the
  seat-key note is present and the card-and-seat-key text is absent; without the fix `card_counts` is
  true via the seed's non-zero fingerprint and the test fails. Sound.
- **r1 N-2: fixed.** `upgrade.rs:334-336` and both pinning tests (`m13b_upgrade_convention_conversion_print`,
  `pr35_upgrade_convention_written_out_270028`) read "flag, purpose number and rounds", as spec §7
  `upgrade` / §3 say.
- **r1 N-3: fixed.** `pr35_tlv_handout_vec_explicit_paths_warned` now builds the r24 M1 card
  (`wsh(multi(2,@0,@1,@2))`, shared-letter BIP 48 card, A / C1 / C2, `@0`/`@1` keyed, `--seeds C1,C2`).
  Passes.
- **r1 M-3: fixed.** `run.sh` (`PR=270028`, header comment, stage comment), README and `selftest.sh` fake
  output are at 270028; the only `499` left under `scripts/` is the historical regtest logs
  (`regtest-spend/*.log`), which are dated records, not live. FOLLOWUPS `mr-m15-remint-at-270028` names
  the script change and stays `open (for Brian)`.
- **r1 N-1: fixed.** TRACE row `pr35_header_purpose_non_minimal_refused` now cites L4695.
- **r1 N-4: fixed.** Plan M6 gate, v0.1.0 row and the Q35 open-questions row read closed at 270028.
  Dropping "(test networks only)" matches the spec: spec PR 35 retires `MainnetUntilPr` and the mainnet
  hand-out gate (spec ~L3612-3621), so a mainnet card is no longer refused for a provisional Pr; the
  restriction is gone.
- **r2 N-5: fixed.** FOLLOWUPS `mr-journeys-rerun-fixlist-r4` now records spec PR 34's note as superseding
  R4-2 (a)-(c) and (d) as resolved by `mr {verb}` in the note; the cited test
  `pr34_remint_note_upgrade_variant` exists (pr34_journeys_r4.rs:171).
- **Toolkit 56a65a6: matches.** `45-mr.md` plate example at `m/270028'/1'/32'`; the re-mint note's seat
  map clause ("the letters the run seated when none was typed"); the hot-child sentence "which counts
  the child, its own words given or not". No flag change, so no flag-coverage impact.
- **TRACE minors log: arithmetic correct.** Recomputed from the Counts table: Rows sum 1,789 (M11 267,
  M13a 345, M13b 194, each row's D+P+W+O+F+V+A equals its Rows); O column sums to 384; 1,786 + 3 = 1,789,
  O 381 + 3 = 384. The three log rows' names match real functions:
  `pr3435m_heir_shape_parent_and_child_words_counts_child` (pr34_journeys_r4.rs:304),
  `pr3435m_remint_note_seat_map_from_seeds` (:105), `pr3435m_sealed_heir_zero_declared_seat_key_note_only`
  (:511). Spec line cites in the new rows (L12400, L11465, L3959) match the spec text.

## New findings

### Critical
None.

### Important
None.

### Minor
None.

### Nit
- **N-6.** `crates/mr-cli/src/create.rs:1956-1962` / `kits.rs:1890`: `card_fingerprint` is `None` for a seat
  whose md1 has a Fingerprints TLV that omits that seat, so `card_fingerprint.or(fingerprint)` falls back
  to the seed's non-zero fingerprint and the card is counted although it carries none for the seat. This
  gives the more cautious note (never weaker), only on a sparse-TLV md1, and I did not reproduce it; the
  field's doc comment ("`None`: the card's is `fingerprint`") states the fallback. Not a regression
  (the pre-fold behaviour was the same). Optional: store `Some(zero)`-like "none declared" distinctly, or
  leave as is.

No secret (seed, word, entropy, xpriv, passphrase) appears in any added Debug output, error, snapshot or
vector: the new note text carries seat letters and public flags only; the new tests print no secret.
