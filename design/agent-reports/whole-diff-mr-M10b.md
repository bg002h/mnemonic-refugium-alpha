# Whole-diff adversarial review: phase M10b (the hot-child floor and history)

- **Worktree:** `/home/claude/wt/mr-m10b`, branch `m10b-floor`
- **Diff:** `git diff f3ad978..e6d9490`
  - stage A: `606e4da`, `3ee0dec`
  - stage B: `32d4bf4`, `42808b7`
  - stage C: `5c2f189`, `667c513`, `406e099`
  - rustdoc: `b65d106`
  - docs: `e6d9490`
- **Spec:** `9c0dc44`. The worktree's spec file is byte-identical to `git show 9c0dc44:design/SPEC_refugium_mr1.md`.
- **Plan:** §3 M10 and "M10b build status". TRACE: the 48 `m10b_` rows.
- **Reviewer:** independent reviewer (not the implementer), 2026-09-29

## Verdict

**AMBER: 0 Critical, 1 Important, 2 Minor, 2 Nit.**

Most of the library is correct against §5c. That covers:
- one floor per parent across both lengths, and the history floor;
- the mandatory history input and the `--first-hot-child` attestation;
- `--retire-child` as the fallback, and `--compromised`;
- `--hot-on` only at the history floor;
- the forward cross-card guardrail;
- the kit-note and label texts.

Every spec test vector I traced gives the spec's outcome. There are no M10a regressions and no weakened tests. The only M10a vector change is additions of `first_hot_child`. No secrets. Every gate passes.

**The one Important finding (I-1)** is the reverse cross-card hot/cold guardrail. The spec says it is refused with no override when the given card's `--sibling-keys` identify its hot child. In the library it can only use that card's Fingerprints TLV. A probe shows that a cold seed of the new card that *is* a `--no-fingerprints` sibling's hot child, with that sibling's `--sibling-keys` given, gets only the letter-only "stop" print, not the refusal.

## Gates

Each gate ran once with its output captured. nextest is absent, so the test gate is the CLAUDE.md fallback. All gates exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 800 passed, 0 failed, 2 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK; both git sources grounded |
| The 48 `m10b_` TRACE names | 48 of 48, each exactly once `ok` |

## 1. Correctness against §5c

This section checks `history.rs`, `hot.rs` and `kits.rs` against spec L5760-L6190 and §7a L9090.

### Floors (`history::floors`)

- The floor is the highest index, at either length, over:
  - every given card whose child entry names L and is not disproved;
  - every `--retire-child` of L.
- The history floor takes the same maximum over history inputs only:
  - confirmed cards;
  - the owner's own cards;
  - `--compromised` cards;
  - `--retire-child`.
- An unconfirmed card that is not the owner's raises the floor only (probe 2: floor 5, history floor 2).
- A `--compromised` card's child is retired.

This matches "One floor per parent" and "the history floor … takes over history inputs only" (L5863-L5883).

### Search (`search_above`)

- It takes the first index strictly above the floor, through 15, whose letter is neither the parent's own nor taken.
- It never takes 16 or higher.
- The refusal texts match:
  - the plain text when there is no floor;
  - the spec's floor text below 15;
  - "give another cold seed as parent" only at 15 (the E44 default for the last case).

`hot::hot_child_search` now computes `floors`, which is empty for an empty history, so M10a's search is unchanged.

### The mandatory history input (`plan_hot_child`)

- A missing history input is refused with the spec's text, `--hot-on` included.
- `--first-hot-child` is refused beside any history input for L: a confirmed, owner's-own or `--compromised` card, or a `--retire-child` of L (probe 5).
- An unconfirmed card that is not the owner's does not contradict it and still raises the floor (probe 4, which prints "skipped: at or below set U's hot child 24/3").

### Flags (`check_history_flags`)

- `--retire-child` and `--compromised` without `--hot-child` are refused.
- A `--compromised` card that is not given is refused.
- A `--retire-child` of another parent is printed and ignored, as "is printed as such" asks.
- The `--retire-child` syntax is checked: A … P, 12 or 24, index 0 … 15, no leading zero.

### `--hot-on` only at the floor (`hot_on_plan`)

`--hot-on` is refused, each with no override, when:
- the card is not given, is compromised, or has no hot seat;
- its hot seat fails the hot-seat test;
- its child's letter or length differs from the request;
- its child is disproved ("seed <L> is not the parent …");
- it cannot be confirmed (owner's own does not admit it, r30 N-6; probe 9);
- two `--hot-on` cards name different children;
- the child's letter is not free on the new card (the text names what takes it);
- another history input names a higher index, or the same index at the other length (probe 7);
- a retired child sits at that index or above it, at either length (probe 3: `--retire-child A/12/2` refuses `--hot-on` of 24/2).

It then takes the child at the history floor; a `debug_assert` pins that.

### `--compromised`

- A compromised card is a history input whether or not its parent is confirmed, and its child is retired.
- It cannot be named by `--hot-on`, and it suppresses its own hint.
- The kit notes carry "set <id> is compromised: never pass `--hot-on <id>`".
- A compromised card naming another parent changes nothing in the search.

### A child never lands on a cold seat

- **Forward direction** (`cross_card_guard`): a new hot child that fills a given card's cold seat is refused (`HotChildOnSiblingSeat`), decided by master fingerprint or by `--sibling-keys` xpub derived at that seat's path.
- **The given card's hot seat:** refused with "name it with `--hot-on <id′>` too" unless that card is named.
- **Letter only:** prints.
- **Reverse direction, `--sibling-keys`:** incomplete (I-1).

### Prints and kit notes

Against the spec text, word for word:
- the device line and the merge print;
- the first-child line;
- "newest hot child … known to this create" (search only) versus "shares child … not a history record" (`--hot-on` only);
- the compromised line;
- the §7a COMPROMISED label;
- the floor-skip print in its three forms;
- the `--hot-on` hint;
- the disproof print.

TRACE assigns the remaining on-screen prints to M13a rows, for example:
- the `--hot-on` "is used as the floor" print;
- the unconfirmed-parent answer;
- "load child … on a device";
- the reservation print;
- the retired-children print.

### Spec vectors

The test for each asserts the spec's outcomes, and I checked them against L6086-L6190:
- two thefts;
- r28 I-1;
- r27 I-2 (floor 5 takes 24/6, V refused as newer);
- the length switch (12/6, then 24/7);
- r29 I-1 stale (W given V alone takes 24/1);
- r30 M-2 cheap-only;
- the reverse vector;
- r29 M-3 first ceremony.

## 2. M10a regressions

None.
- `hot_child_search` gives the same result on an empty history.
- `KitCard.history_notes` defaults to empty and is inserted only in the creator's kit, after the parent-fingerprint line and before the other-row, cannot-restore, extra-plate and consent lines. That is outside the ordered run of spec PR 7's placement rule, so no ordered pair is split.
- All 800 tests pass, including every M10a row and the corpus drift gates.

## 3. The E44 readings

| Reading | Judgement |
|---|---|
| Default texts (floor-15 exhaustion, `--first-hot-child` contradicted or other parent, flags without `--hot-child`, cards not given, `--retire-child` syntax, the `--hot-on` refusals the spec names without words) | Right. Each is in the spec's voice and none contradicts a spec text. |
| A `--retire-child` of another parent is printed, not refused | Right: "is printed as such". |
| Disproof wins over `--compromised` | Right. A disproved entry is another seed's child, and "a `--compromised` card whose child entry names another parent … changes nothing in the search". |
| The skip print names the first card at the floor in given order, then a `--retire-child` | Acceptable. The spec lists the forms by source and does not order ties. |
| The `--hot-on` hint only when both cards have a hot seat | Right: "keep set <id>'s live hot device on this set" presumes both. See m-1 for a gap in the hint's condition. |
| "its hot device" when the device name is unknown | Acceptable (the library has no name). |
| The COMPROMISED label is a text function | Right (`mr` keeps no state). |
| Kit-note placement "after the hot-child parent line and before the privacy line" | The behaviour conforms (above), but the wording is imprecise (n-2). |
| "Reverse-order detection by derivation is M10a's `child_on_cold_seat`" | True for the "with the parent given, by derivation" route only. It leaves out the spec's "--sibling-keys" source for the child's fingerprint (I-1). |

## 4. The five other hot-child vectors

Leaving them unchanged is correct for the library. `KitCase.first_hot_child` is recorded and never read ("The kits do not read it"), and §5c L5961-L5964 makes `--first-hot-child <parent>` implicit in every `--hot-child` vector "unless it says otherwise" (r42 M-4).

The follow-up's list is incomplete, though (m-2).

## 5. Secrets

None.
- The diff adds no words, xprv/tprv or passphrases.
- `HotChildPlan.seed` holds child words, but `Seed`'s `Debug` is redacted (`seeds.rs:479`) and scrubbed on drop.
- The vectors carry letters, indexes, set ids and public data only.

## 6. Weakened tests and vector drift

- **No removed test lines.** `git diff … -- tests` has no `-` lines outside file headers.
- **M10a vectors:** the five changed ones gain only `"first_hot_child"` lines, additions only. They are:
  - `m10a_guard_vec_hot_child_in_2of3`
  - `m10a_hot_vec_no_cold_owner_key`
  - `m10a_hot_vec_r20i1_index_search`
  - `m10a_kit_vec_heir_lists_hot_parent_refused`
  - `m10a_kit_vec_r21i3_hot_kit`
- **New vectors:** eight `m10b_` vectors, and the manifest gains eight entries.
- `m10b_corpus_committed` pins byte equality with the generator.

## Probes

The probes ran in a scratch copy, as a test appended to `tests/m10b_hoton.rs`:

| # | Case | Result | Spec |
|---|---|---|---|
| 1 | Reverse guard: this card's cold seat @0 is child A/24/0 (its fingerprint known). Given card S carries that child at its hot seat, with no Fingerprints TLV and S's `--sibling-keys` xpub at the hot seat. | `Ok([letter-only "stop" print])` | Refuse, no override: "seed K is set S's hot child 24/0 …" (the child's fingerprint "from that card's Fingerprints TLV or `--sibling-keys`", L5692-L5694). **Deviation, I-1.** |
| 2 | `--hot-on T` (24/2, confirmed) beside unconfirmed non-owner U (24/5) | passes; floor 5, history floor 2 | Right (r30 M-4) |
| 3 | `--hot-on T` (24/2) with `--retire-child A/12/2` | `HotOnRetired` | Right ("this child included", any length at the index) |
| 4 | `--first-hot-child A` beside unconfirmed U (24/3) | passes, takes 24/4 above floor 3 | Right |
| 5 | `--first-hot-child A` beside `--compromised` unconfirmed U | `FirstHotChildContradicted` | Right (a compromised card is the owner's own) |
| 6 | Two confirmed history cards at index 2, T 24/2 and V 12/2, search | two hints printed: "pass `--hot-on T`" and "pass `--hot-on V`" | Each hint leads to a refusal (probe 7). **m-1.** |
| 7 | `--hot-on T` with V 12/2 given | `HotOnSharesIndex` | Right |
| 8 | `--retire-child A/12/6` alone, 24-word request | takes 24/7; "at or below child 12/6 named by `--retire-child`" | Right (length switch) |
| 9 | `--hot-on T`, T unconfirmed but owner's own | `HotOnCannotConfirm` | Right (r30 N-6) |

## Findings

### Critical

None.

### Important

**I-1. The reverse cross-card guardrail cannot use a given card's `--sibling-keys`, so it downgrades a no-override refusal to a print.**

The spec (§5c L5689-L5698) says the test "runs the other way": `create` "refuses, with no override, a seed of this card whose master fingerprint matches that child (the child's fingerprint from that card's Fingerprints TLV or `--sibling-keys`, or, with the parent given, by derivation)". Only "when no fingerprint is available and only the letter matches" does it print.

The code falls short in three places:
- `history::cross_card_guard` (reverse half, around `history.rs:900-935`) reads the child's fingerprint only from `card.fingerprints[hot_seat]`.
- `HistoryCard::from_card` (`history.rs:168`) fills `fingerprints` from the TLV alone. Its `sibling_keys: &[Option<Xpub>]` carry no master fingerprint. Yet the field's doc (`history.rs:120-121`) says "from the card's Fingerprints TLV or its `--sibling-keys`".
- The reverse half has no xpub route, unlike the forward half (`seat_holds`). `SeatKey` carries no seed, so the library cannot derive this card's cold seeds at the given card's hot-seat path.

Probe 1 shows the result: the letter-only print where the spec refuses. E44 says only that derivation from a given parent is M10a's, which is a different route. The FOLLOWUPS entry `mr-m13a-history-wiring` tells M13a to build cards with `HistoryCard::from_card` "with `--sibling-keys`", which would lose the fingerprint.

`m10b_hotcold_reverse_refused` (TRACE: "reverse order refused (fp or derivation)") tests the TLV route only.

**Fix**, choosing one or both:
1. Give `cross_card_guard` this card's seeds by stored seat (e.g. `&[Option<&Seed>]`). For each given card with a hot seat whose `--sibling-keys` xpub and path are known, derive each cold seed at that path, compare as `seat_holds` does, and refuse with `SeedIsSiblingHotChild` on a match.
2. Let `from_card` take the per-seat master fingerprints that `--sibling-keys` key expressions carry (`[fp/…]xpub`), so the TLV-less child fingerprint is filled.

Either way:
- add probe 1 as a test case of `m10b_hotcold_reverse_refused`, expecting the refusal;
- correct the field doc;
- record the route in E44 and in `mr-m13a-history-wiring`.

### Minor

**m-1. The `--hot-on` hint can advise a `--hot-on` that is then refused.**

`hot_on_hints` (`history.rs:601-626`) prints a hint for every history-input card with a hot seat at the history floor. When two history inputs sit at that index at different lengths (T 24/2 and V 12/2), both hints print (probe 6). Yet `--hot-on` on either is refused with "shares index 2" (probe 7).

The spec's condition is "when that set's child is **the one** at the history floor" (L6028-L6032). With two different children there, neither is.

This is an edge case: two children at one index arise only from an owner re-issuing. Fix: skip the hint when any other history input at the history floor names a different child, and add probe 6 to `m10b_hoton_hint_print`.

**m-2. The FOLLOWUPS list of vectors whose CLI forms need `--first-hot-child` is incomplete.**

`mr-m13a-history-wiring` names five. A scan of the M10a vectors finds at least 13 others that carry a hot seat or `--hot-child` and record no `first_hot_child`:
- `m10a_hot_vec_parent_own_letter`
- `m10a_kit_vec_hot_branch_after1300000`
- `m10a_kit_vec_or_i_older5000`
- `m10a_kit_vec_owner_heir_hot_every_seat`
- `m10a_refuse_hot_child_parent_missing`
- `m10a_refuse_hot_flag_seat_fails_test`
- `m10a_refuse_hot_needs_hot_child`
- `m10a_refuse_hot_parent_heir`
- `m10a_refuse_hot_parent_heir_no_hot_seat`
- `m10a_refuse_hot_parent_unlisted`
- `m10a_refuse_hot_placeholder_unknown`
- `m10a_refuse_role_child_letter`
- `m10a_refuse_seat_candidates`

Leaving them unchanged is right, since the spec makes the input implicit (§4 above). But a list invites M13a to miss the rest.

Fix: state the rule in the entry instead of a list: the CLI replay passes `--first-hot-child <parent>` to every vector with `--hot-child` unless the vector says otherwise, or unless its refusal precedes the history check. Name the order M13a uses for that.

### Nit

- **n-1.** The `HistoryCard.fingerprints` doc (`history.rs:120-121`) claims a `--sibling-keys` source that `from_card` does not provide. Correct it together with I-1.
- **n-2.** E44's "Kit notes" bullet says the notes sit "after the hot-child parent line and before the privacy line". In fact they come before the other-row, cannot-restore, extra-plate and hand-out consent lines too. Say "after the parent-fingerprint line, before every line spec PR 7's placement rule orders". That is what makes the placement conform.

## Housekeeping

- Probes ran in a scratch copy at `/home/claude/scratch-m10b-review/copy`. No worktree file was edited except this report.
- Builds used the workspace `opt-level = 2` profiles, never `--release`, and nothing was built under `/tmp`.
- `target/` and `/home/claude/scratch-m10b-review/` are deleted after this report is written.
- This report is uncommitted.
