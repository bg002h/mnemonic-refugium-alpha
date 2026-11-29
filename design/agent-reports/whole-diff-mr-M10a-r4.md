# Whole-diff confirmation review r4: M10a (fold of r3)

- **Branch:** `m10a-seats`, worktree `/home/claude/wt/mr-m10a`.
- **Range:** `ef6d74a..b8d1fbd`, which is `df114e5` (reports), `d22c689` (RED), `ed187d2` (GREEN) and `b8d1fbd` (docs).
- **Spec baseline:** `a3897e5`, with every cited passage checked against `eb21af5`. The text is identical at both revisions (L2126-2160 at `a3897e5` corresponds to L2413-2447 at `eb21af5`).
- **Reviewer:** adversarial whole-diff reviewer, with no code edits.

## Verdict: GREEN (0 Critical, 0 Important, 1 Minor, 1 Nit)

All three r3 findings are fixed. The fold introduced no regressions that I could find. The Minor and the Nit are gaps next to the fold that were already there before it; neither blocks M10a.

## Gates (each run once, output captured, then deleted)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. 627 passed, 0 failed, 2 ignored. |
| `cargo test --locked --workspace --doc` | EXIT 0. 1 passed. |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --all --check` | EXIT 0 |
| `RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --no-deps` | EXIT 0 |
| `bash ci/repro/vendor-freshness.sh` | EXIT 0. md-codec has 433 files grounded and miniscript 98. |
| M10a TRACE rows, run by exact name (`-- --exact`) | EXIT 0. **215/215** matched and passed. The table has 215 rows with no duplicate names, and none is missing from the run. |

The claimed total of 628 tests is right: 627 tests plus 1 doctest. It is the r3 count of 624 plus the 3 new rows. `cargo-nextest` is not installed on this machine, so the gates ran under `cargo test` as the CLAUDE.md fallback allows. All targets were built in `target-r4/` inside the worktree.

## r3 findings: how each was verified

### r3-I-1 (hot parent loses its own seat): FIXED

- **The change.** In `d()`, the undecided-group branch now inserts `kid.source` into a new set, `kin`, rather than into `in_candidates`. `kin` is read in exactly one place, the extra-seed test in `finish()` (`seating.rs:1400-1403`). I grepped every read of `in_candidates`: `bc()` (no-fps filter, `:1242`), `fp_candidates()` (`:1334`) and `finish()`. None of them reads `kin`. So `bc()`, `e()` and `fp_candidates()` treat a kin parent like any other live seed, which is what spec §5c L3351 needs ("each seat `@i` takes the seed of its letter").
- **Where `kin` should not count.** I checked whether a kin parent could leak into `fp_candidates()` on a fingerprinted card. A parent that has its own seat has a fingerprint that is a seat's fingerprint, so the `!seat_fps.contains` filter excludes it. A parent with no seat has a letter that names no seat, so no open seat matches it. Undecided groups exist only in the recovery verbs, so `kin` is empty in every other verb.
- **New row.** `m10a_seat_hot_parent_fills_own_seat_divergent` is my r3 probe: export and for-spend, with and without fingerprints. It asserts that `@0` is seed 1, nothing is missing, and there are no extra seeds.
- **Extra probes** (run in a scratch copy, results below):
  - **P1.** The divergent hot card with the parent plus an unrelated seed `d` (letter 3, no seat), in all four verb and fps combinations. `@0` is seed 1 and `extra_seeds` is `{2}`, so the unrelated seed is still reported and the kin parent is not.
  - **P2.** The same card with the parent plus a second A seed (`a2`):
    - export, no fps: `@0` becomes a two-way letter-A candidate, and the count is 12 (2 × 6 for the group).
    - for-spend, no fps: refused with `SharedLetterNoFingerprints`.
    - with fps: the fingerprint picks the parent, and `a2` is an extra seed.

    These are the §5c colliding-letter outcomes. Under the r2 fold the parent was wrongly shielded, which made `a2` the letter seed. The new behaviour is the correct one.

### r3-m-1 (policy bypass through `render_seats`): FIXED

- **The change.** `render::Seat` gains `pub disputed: bool`. `Seating::seat()` sets it from `fingerprint_disputed`. `render::bip388_policy` collects `disputed` in the same `order` loop that fills `card_only`, so only card keys the member uses count. It sets `registrable = card_only.is_empty() && disputed.is_empty()`. `with_disputed` is removed and `Seating::bip388_policy` is now a plain forward.
- **Every constructor and caller of `render::Seat`** (grepped across the workspace, including `mr-cli`):
  - `Seating::seat` (`seating.rs:320`) sets the flag from `fingerprint_disputed`.
  - `corpus_m3::seated_synthetic` (`:854`) sets `false`. Correct, since synthetic seats come from no plate.
  - The 6 literals in `tests/m3_fold.rs` all set `disputed: false`.
- **Every caller of `bip388_policy`:**
  - `corpus_m3.rs:807` passes synthetic seats (no dispute).
  - `tests/m3_render.rs` passes `&[]` in 5 places.
  - `tests/m10a_seating.rs` uses `render_seats()` and `Seating::bip388_policy`.
  - `mr-cli` has no caller yet.

  No route over a `Seating` can drop the flag any more.
- **New row.** `m10a_seat_render_seats_carry_dispute` is my r3 bypass probe. The plain `render::bip388_policy` over `render_seats()` gives `registrable() == false`, `disputed() == [2]`, and `for_registration()` returns `NotRegistrableFingerprint { seats: [2] }`. The result is equal to `Seating::bip388_policy`.

### r3-m-2 (keyed-seat plate fingerprint): FIXED, and the refusal matches the spec

- **The change.** (a0) now keeps the card's fingerprint (`seat_fp.or(key.fingerprint)`, used for both `xpub_gap` and the fill) and calls the shared `fingerprint_differs`. That helper does two things:
  - In a recovery verb (`Export`, `ForSpend`, which is `SeatVerb::is_recovery`) it warns, adds the for-spend "not registrable" line, and inserts the seat into `fingerprint_disputed`.
  - Anywhere else it returns `SeatingRule { … conflicting fingerprint }`.

  (a) calls the same helper. In a non-recovery verb (a) cannot reach the refusal branch, because `plates::seat_keys` fills only slots a key `satisfies`, and that includes the fingerprint check. Such a plate is surplus and `strict.check` fails first, as E29 says.
- **Why the departure from the brief is correct.** The brief asked for a warning in every verb. The spec requires a refusal outside the recovery verbs:
  - §4 L2129-2131: a key *satisfies* a slot only if "the key's plate carries that same fingerprint".
  - L2145-2149: "After (3) the rule **fails** unless every slot is filled by a key that satisfies it … conflicting fingerprint".
  - L2157-2160: only "the recovery verbs (`export`, `--try-seatings`, `member --for-spend`) treat a missing or different declared fingerprint as a loud warning".
  - §5c (a0) L3358-3359: "A given mk1 plate that the §4 rule places at that seat must carry the same key".
  - L2123-2127: `member` and `address` refuse a binding "whose key does not satisfy its slot".

  `eb21af5` keeps this text unchanged (L2413-2447). So `verify`, `member` and `address` are right to refuse, and the recovery verbs are right to warn. E29 §3 records this.
- **New row.** `m10a_seat_a0_plate_fingerprint_differs` is my r3 probe. It checks that export and for-spend warn, keep the card's fingerprint, record the seat as disputed and produce a display-only policy, and that verify, member and address give the exact `SeatingRule` text. The keyed seat in `keyed0` sits on the card's shared path, so this also covers the shared-path branch of (a0) (`same` rather than `unique`).
- **Extra probe P3** (the same card in the verbs the new row does not cover):
  - `Create`, `Upgrade` and `Decode` refuse with the same `SeatingRule`. For `create` and `upgrade` this is what the spec requires ("refuse when the rule would seat any key differently").
  - `Export` and `ForSpend` give `disputed = {0}` and `seat(0).disputed == true`.

## New findings

### Minor

**r4-m-1. A plate at a keyed seat that has no fingerprint, on a card that declares one, is seated silently in every verb.**

- **Where.** `fingerprint_differs` returns `Ok` when the plate's fingerprint is `None` (the `let (Some(pf), Some(cf)) … else { return Ok(()) }` guard). The (a0) loop then seats the plate at the keyed seat.
- **Probe P4** (`keyed0(_, true)`, `plate(0)` with `fingerprint = None`):
  - `Verify`: `Ok`, no warning, not disputed.
  - `Export`: `Ok`, no warning, not disputed.
- **Why this is a gap.** Spec §4 L2129-2131 says a fingerprint-free plate does not satisfy a slot that declares one. L2151-2156 say "md's test fails a declared fingerprint against a fingerprint-free plate … `verify --keys` fails on a plate that lacks one". L2159 says the recovery verbs treat "a **missing** or different declared fingerprint as a loud warning".
- **How (a) differs.** At an unkeyed seat, (a) already does the right thing:
  - non-recovery: the plate is surplus, so the rule fails;
  - recovery: `seat_keys` warns "carries no fingerprint … seated by origin path only".

  (a0) does neither. So the "(a0) and (a) share one path" claim covers the *different* fingerprint but not the *missing* one.
- **Severity.** The seat's key is still the card's own Pubkeys-TLV key, and fingerprints never change a script, so this cannot mis-seat a key or derive a wrong address. The gap was there before the fold, not introduced by it. `m11_verify_keys_plate_lacks_fp` (TRACE L385) is the M11 gate for the `verify` half.
- **Suggestion.** Have `fingerprint_differs` (or a sibling function) also handle `(None, Some(cf))`: refuse outside the recovery verbs, and give the loud warning inside them (no dispute is needed, since there is no second fingerprint). Alternatively, carry the (a0) keyed-seat case into `m11_verify_keys_plate_lacks_fp` and its member/address siblings, with a FOLLOWUPS pointer.

### Nit

**r4-n-1. E29 §3 omits `decode`.** It lists "`verify`, `member`, `address`, and the writers" as the verbs that refuse. `decode` (a non-recovery `SeatVerb`) also refuses a conflicting fingerprint (probe P3). That is consistent with how (a) already treated a surplus plate in `decode`, but the errata list should name it. It matters because spec §4 L1984 uses "recovery verb" in a different sense (admission warnings) and there does include `decode` and `verify`.

## Docs

- E29 §3, TRACE (3 rows, M10a 215, total 1,155 with the kind counts updated: P +1, W +1, A +1), the plan's "M10a r3 confirmation fold" table and FOLLOWUPS `mr-m11-m13-seeds-kits-wiring` all match the code.
- The TRACE quotes I checked against `a3897e5`:
  - L3351 "and each seat `@i` takes the seed of its letter"
  - L2158 "recovery verbs (`export`, `--try-seatings`, `member --for-spend`) treat"
  - L2131 "the key's plate carries that same"

  All three are accurate. No vector changed.

## Probe hygiene

- The probes ran in a scratch copy at `/home/claude/wt/mr-m10a-r4-probe`, as `tests/r4_probe.rs` (P1-P4), all passing with their results printed.
- The copy, `target-r4/` and `r4-logs/` were deleted afterwards. No code was edited, and this report is uncommitted.
