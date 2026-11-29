# Confirmation review (r3): the M10a fold of r2's findings

- **Reviewer:** the CD reviewer, the same one who wrote r2.
- **Diff:** `git diff 69b9cde..m10a-seats` in `/home/claude/wt/mr-m10a`. The fold is four commits:

  | Commit | Content |
  |---|---|
  | `8441780` | reports |
  | `e48a677` | RED |
  | `c25be8a` | GREEN |
  | `ef6d74a` | docs |

- **Judged against:** the spec at `a3897e5`. Any fold decision that contradicts the new head `eb21af5` is noted.

## Counts and verdict

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 1 | 2 | 0 |

**NOT GREEN.** Every r2 finding is fixed as described. But the r2-m-1 fix introduced a regression, r3-I-1: on a card without fingerprints, a recovery run can report a cold seat as missing when its own seed was given.

## Gates

Each gate ran once, with output captured to files and `CARGO_TARGET_DIR` inside the worktree. The target directory, the logs and the probe copy are deleted.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0: **624 passed, 0 failed, 2 ignored** (pre-existing). With the doc test this is the docs' "625 (624 plus the doctest)" |
| clippy `-D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| rustdoc `-D warnings` | EXIT 0 |
| `cargo test --doc` | 1 passed |
| vendor-freshness | OK |
| M10a TRACE rows by exact name | **212 of 212 pass** (seeds 41, hot 24, seating 70, kits 77) |

`cargo-nextest` is not installed, so the TRACE rows ran with `cargo test --exact`.

## The r2 findings

**r2-I-1: `member --for-spend` refused a plate whose fingerprint differs from the card's. FIXED.**
- `PlateFingerprintDiffers` is gone. `export` and `for-spend` now:
  - seat the plate by its origin path;
  - print the loud warning;
  - use the card's fingerprint;
  - record the seat in `Seating::fingerprint_disputed`.
- `for-spend` also warns "not registrable: the policy is offered for display only".
- This matches `a3897e5` §4 ("a missing or different declared fingerprint as a loud warning") and §5c ("recovery never blocks on a fingerprint"). `eb21af5` keeps both texts. Nothing in `eb21af5` contradicts the display-only treatment: its §7 network text (L5420-5432) is unrelated.

The new display-only path:
- `Bip388Policy::for_registration` checks `card_only` first, then `disputed` (`NotRegistrableFingerprint`).
- `display_only` still works.
- `registrable()` is recomputed in `with_disputed`.
- `with_disputed` marks only card keys that the member uses (`PolicyKey::Card(s)` in `map`), and it can only add seats.
- I built a policy through `Seating::bip388_policy` from a `for-spend` seating whose seat 2 is disputed: `registrable() == false`, and `for_registration` returns `NotRegistrableFingerprint { seats: [2] }`.
- The error text does not claim that the plate is not the seat's key.
- **Can a caller still register a disputed seat?** Yes, but only through the lower-level API. See r3-m-1.

**r2-m-1: step (d) filled a hot seat that sat in an undecided plate group. FIXED, with a regression.**
- My r2 probe now gives the expected result. The card is shared-path, hot, keyed `@0`, without fingerprints, in `export`, with the parent seed and plates `@1`, `@2` and `@3`.
  - `@3` is not seated.
  - The warning "seat 3: left to the undecided plates at m/48'/1'/0'/2': child 24/0 of seed 1 is not seated" is printed.
  - The count is 6: one group of 3 plates over 3 seats.
- The regression is r3-I-1 below.

**r2-m-2: the `SeedMergeLetters` text. FIXED.**
- It now reads "give only one of them, or read the typed words in the other input's list with `--seed-language <n>=<lang>` (a 0x02 plate's list is fixed)".
- The vector `m10a_refuse_seeds_merge_letters` is updated to match.

**r2-n-1: the duplicate E29 bullet. FIXED.** The two bullets are merged.

**r2-n-2: the overclaiming error text. FIXED.** It went away with the error.

**Owner decisions:** CD m-5 is now spec-conformant, so no deviation needs confirming. Which fingerprint the seat keeps (the card's) is recorded in E29 as a reading.

## Findings

### Important

**r3-I-1. The fold's (d) skip hides the hot parent from (c), so the parent's own cold seat goes missing.**

- **Where:** `crates/mr-codec/src/seating.rs:1072` (`self.in_candidates.insert(kid.source)`) together with `:1218` (`bc()` without fingerprints, which filters out `in_candidates` seeds).
- **What happens:**
  - When the hot seat is in an undecided plate group, (d) now puts each kid's *source*, the parent seed, into `in_candidates`. The intent is to keep the parent out of the extra seeds.
  - But on a card without fingerprints, `bc()` drops every `in_candidates` seed from `would_fill`.
  - So the parent seed no longer fills its own lettered cold seat by (c).
- **Probe** (scratch copy, independent of the committed tests):
  - Template: `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144))))`, hot `@3` = child 24/0 of A13.
  - Divergent origins: `@0` (the parent's own seat, letter A) at `m/48'/1'/0'/1'`, and `@1`, `@2`, `@3` sharing `m/48'/1'/0'/2'`.
  - No Fingerprints TLV. Input: `--seeds A13` and the plates of `@1`, `@2` and `@3`.

  | Verb | Result |
  |---|---|
  | `export` | seats `[None, None, None, None]`, `missing() == [0]`, warning "seat 0, letter A: missing", count 6 |
  | `member --for-spend` | the same |

  - Seat `@0` should be filled by the given seed A13 by (c): it is that seed's own letter and path.
  - Before this fold (r2), (d) filled `@3` and put the parent in `used`, so (c) filled `@0`.
  - With the Fingerprints TLV the same card is correct (`@0` = seed 1), because the fingerprint branch of `bc()` does not filter `in_candidates`.
- **Impact:**
  - Every address needs every seat's key. So `export` derives nothing for that card, and `member --for-spend` has no member.
  - The heir holds the seed, and recovery fails silently apart from the "missing" line.
  - The configuration is narrow: no fingerprints, a hot seat sharing its origin with cold seats (an upgraded md1), and the parent's seat on another origin. But it is a regression the fold introduced, on the recovery path.
- **Fix:**
  - Do not use `in_candidates` for the kin. Record them in `used`, as the pre-fold code did for a kept child, or in a separate set that only `finish()`'s extra-seed test reads.
  - Add the probe above as a row: `@0` must be `seed 1` in `export`, with and without fingerprints.

### Minor

**r3-m-1. The plain `render::bip388_policy` over `Seating::render_seats()` still registers a disputed seat.**

- **Where:** `seating.rs:326` (`render_seats`, public), and `render::bip388_policy`, public, which knows nothing about disputes.
- **Probe:** the `for-spend` seating above, disputed at seat 2.
  - `render::bip388_policy(&full, &m, T, &s.render_seats())` gives `registrable() == true`, and `for_registration()` returns `Ok`.
  - `Seating::bip388_policy` correctly refuses.
- **Why it is only Minor:** no caller in the workspace builds a policy from a `Seating` today; M11 wires `member --as policy`. The FOLLOWUPS entry `mr-m11-m13-seeds-kits-wiring` now tells M11 to use `Seating::bip388_policy`. But the old route is still public and was the previously documented one, so the dispute rests on convention.
- **Fix, any of:**
  - carry the dispute in `render::Seat` (for example a `disputed: bool` that `bip388_policy` folds into `disputed`), so that every route sees it;
  - make `render_seats` `pub(crate)`;
  - pin `m11_member_policy_signer_exact_xpubs` to a disputed seating as well.

**r3-m-2. (a0) takes a keyed seat's plate fingerprint silently even when it differs from the card's.** This predates this fold; it is the (a0) sibling of r2-I-1.

- **Where:** `seating.rs:786` (`if key.fingerprint.is_some() { fill.master_fingerprint = key.fingerprint; }`).
- **Probe:** the card is `wsh(multi(2,@0,@1,@2))` with `@0` keyed and fingerprints on. The input is seeds B and C, plus a plate for `@0` with the **same key** but origin fingerprint `deadbeef`, where the card says `d4f2f9fd`.
  - In `verify`, `member`, `export` and `for-spend` alike, seating succeeds with no warning and no dispute, and seat 0's master fingerprint becomes `deadbeef`.
  - Every policy build then fails: `SeatedXpubMismatch` ("master fingerprint deadbeef, but the card's is d4f2f9fd"). Not even `display_only` can be reached.
- **Effects:**
  - `for-spend` loses its policy output where r2-I-1 now asks for a warning plus a display-only policy.
  - `verify` passes a plate whose origin fingerprint the card contradicts. Step (1) of the §4 rule would not let it satisfy the slot.
  - The workaround is to drop the plate.
- **Fix:** handle it as (a) now does.
  - In the recovery verbs: warn, keep the card's fingerprint, and add the seat to `fingerprint_disputed`.
  - In `verify`, `member` and `address`: refuse it as a plate that does not satisfy the seat, or at least warn.
  - Add a row for the keyed-seat case.

## Regression sweep of the rest of the diff

- **`corpus_m10a`:**
  - the refusal vector `m10a_refuse_plate_fingerprint_differs` is replaced by the replay vector `m10a_seat_vec_plate_fingerprint_differs`, which covers `for-spend` and `export` and is tagged Q35 (it prints convention paths);
  - the manifest is updated;
  - no earlier vector changed.
- **`error.rs`:** the removed variant has no remaining references (the build is clean). The `NotRegistrableFingerprint` text holds no key material.
- **`render.rs`:**
  - `for_registration` used to check `self.registrable`; it now checks `card_only` and `disputed` directly, and `registrable` agrees with both.
  - `bip388_policy` initialises `disputed` as empty, so every M3 policy test is unchanged. They pass in the 624.
- **The new tests are not weaker than the old refusal test:**
  - `m10a_seat_plate_fingerprint_differs` asserts the filler, the card's fingerprint, the exact warning, the disputed set and no missing seats, for both verbs;
  - `m10a_seat_for_spend_fingerprint_differs_display_only` covers the policy side;
  - the two new stage C rows and one stage A row pin (d) and the merge text.
