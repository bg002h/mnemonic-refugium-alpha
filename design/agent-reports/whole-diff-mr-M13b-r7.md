# Whole-diff review r7: M13b `mr upgrade`, the r6 fold (`73ea402..04e2ce8`, toolkit `ae5f3a2`)

## Verdict: RED

**1 Important, 0 Critical.** There are also 3 Minor and 3 Nit findings.

The fold fixes r6 I-1, I-2, m-1, m-2, n-1 and n-2 as reported:
- Every r6 probe now refuses or passes as it should.
- Every fix except one fails a row when it is reverted or mutated (21 mutations, table below).
- The one without a row is the follow-up `f47ad59`. It is correct, and without it the library does drop a no-override refusal, so it needs a row (m-1).

The Important finding is the implementer's own Q5, confirmed by probe:
- A given `mr1` card that carries its keys in its **Pubkeys TLV** has no real fingerprints.
- A hot child on one of its cold seats is **issued**, with only the letter-only warning.
- Passing that same key as `--sibling-keys` gets the run refused.

This finding is older than the fold. It is the same class as r6 I-1: the build holds the evidence for a no-override refusal and issues the card anyway.

## Critical

None.

## Important

### I-1 (r7): the hot/cold guardrail ignores a given `mr1` card's own Pubkeys TLV keys

**Where.**
- `crates/mr-cli/src/create/hotrun.rs` L76: `HistoryCard::from_card(c, &g.sibling_keys)`.
  - `g.sibling_keys` (`sibling.rs` L473-L475) holds only `--sibling-keys` keys identified with their seats.
  - The card's own TLV keys (`g.tlv`, which `g.xpubs` does include for the collision test) never reach the history reader.
- `crates/mr-codec/src/history.rs` L201-L243: `from_card` reads `d.tlv.fingerprints` but not `d.tlv.pubkeys`.
- As a result, all three history readers treat a TLV-keyed seat without a real fingerprint as unknown:
  - `seat_holds` (L919-L930), the forward order;
  - `child_xpub` (L1178-L1179), the reverse order;
  - `confirm` (L323-L335).

**Probe.** The file was untracked and has been removed. Copies: `/home/claude/scratch-m13b-r7/zz_probe_r7.rs` (the CLI one) and `zz_probe_r7_codec.rs`; output in `probe_cli.txt`.
- The sibling: an `mr1` 2-of-3 on `m/48'/1'/0'/2'`, minted by `upgrade` from an md1 keyed for every seat, with `--no-fingerprints`. It prints "this card carries every xpub: no extra plate". Its seat @2 is child 24/0 of A (letter C).
- The run: `create` with the owner-heir preset, `--hot @0 --hot-child A:24 --first-hot-child A`.

| Given as | `--sibling-keys` | Result |
|---|---|---|
| `--sibling` | none | **exit 0, card issued**; only "warning: the hot child's letter C fills set 6f0a…'s seat @2: if that seat's seed is this child's words, stop" |
| `--bundle-card` | none | **exit 0, card issued**, the same warning |
| `--sibling` | seat @2's key, unbound (identified via the TLV) | exit 1: "hot child 24/0 of seed A fills set 6f0a…'s seat @2: a BIP-85 child may fill only the hot seat" |

**Why it matters.**
- §5c: "a hot child **never fills a cold seat**… refuses, with no override". The r30 M-3 changelog says it refuses "whenever a fingerprint (TLV, `--sibling-keys`) or derivation shows the match".
- Here the card itself carries seat @2's key, and the hot child derives it at that path. Nothing the user could add is missing, yet the card is issued.
- Spec-literally, §5c L6139-L6150 names only the Fingerprints TLV and `--sibling-keys`, and prescribes the print when "neither a fingerprint nor a `--sibling-keys` xpub decides". But:
  - the build already treats a Pubkeys TLV key as the seat's own key, both in the collision test and in `--sibling-keys` placement, where a key equal to the TLV key is identified;
  - r6 I-1 (keys in hand, card issued) was graded Important on the same grounds.
- The collision test catches this only when the new hot seat's path equals the sibling seat's path.
- The same cause has two further effects, both from the code; the forward probe demonstrates the class:
  - **Reverse order:** when the given card's hot seat is TLV-keyed without a real fingerprint, a seed of this card that is its hot child gets only the letter-only print.
  - **`confirm`:** it reports such a hot parent "unconfirmed … pass its `--sibling-keys` to confirm", and `--hot-on` of it is refused (`HotOnCannotConfirm`), though the card carries the hot seat's key. Both are fail-safe.

**Fix, with rows.**
- Have `HistoryCard::from_card` take each seat's xpub as the identified `--sibling-keys` key, else the card's Pubkeys TLV key: `d.tlv.pubkeys`, or `g.sibling_keys[i].or(g.tlv[i])` at the call site. A TLV key is identified with its seat by construction.
- Rows to add:
  - the probe's `--sibling` and `--bundle-card` forms refused;
  - the reverse order, with the hot seat TLV-keyed, refused;
  - `confirm` Confirmed by a TLV-keyed hot seat, and `--hot-on` honoured.
- Then state the Pubkeys TLV route in E47 and the manual. Log it for the spec thread: §5c's route list omits the Pubkeys TLV.

## Minor

### m-1 (r7): `f47ad59` is correct but has no row, and without it the library drops a no-override refusal

- Reverting `get_or_insert` back to `holds[o] = Some(o == k)` (mutation F3) fails no test.
- **Library probe** (`zz_r7_f47_fp_both_named`):
  - the card's hot seat is @0 and cold seat @1, both declaring the hot child's fingerprint;
  - both seats are filled undistinguished;
  - `--hot-on` names the card.
- **With `f47ad59`:** `Err("hot child 24/0 of seed A fills set G's seat @1: …")`.
- **Without it:** `Ok([])`, so the cold seat's refusal is dropped.

**Reachability.**
- The case needs an `mr1` whose hot seat and a cold seat declare one fingerprint while carrying different letters. `mr` never mints that: the in-card hot rule refuses it, and equal seeds would give equal letters, leaving `hot_seat()` `None`.
- The CLI route therefore needs a hand-made card, but cards are untrusted input.

**Fix.** Add the probe as a row. It fails at F3 and passes at `f47ad59`.

### m-2 (r7): two I-2 `real()` sites have no row

- **Z4:** `seat_fp = seat.fingerprint.or_else(…)`, which drops `real()` on this card's seat in the reverse order (`history.rs` L1193). A seat recorded `[00000000/…]` of the child's letter would then read as "not the child" (Some(false)), silently dropping the letter-only print. Nothing covers this.
- **Z7:** `letter_reuse`'s this-card side (`sibling.rs` L945-L946), with `real(s.fingerprint)` / `real(s.seat.fingerprint)` reverted. Nothing covers this either; it only affects warnings.
- Both fixes are right. Add a row each: a record-only seat carrying `00000000` in the reverse guard, and the same in letter reuse.

### m-3 (r7): "§9 Q38" is a dangling citation

The spec at `bb1c05b` (and on every branch in the repo) has §9 Q1-Q37 only; there is no Q38.

The citation first appeared in E48 (14) and FOLLOWUPS `mr-spec-errata-e48` (`d1f82bd`). This fold spreads it to:
- E47 (`SPEC_ERRATA_mr_v0_1.md` L2709);
- `sibling.rs` L115;
- `history.rs` L269;
- `crates/mr-codec/tests/m13b_fold_r6.rs` L7.

The rule it means to cite is spec L2900 (E29, "*default*"), which says the opposite for records: "carries that fingerprint, not none". Cite E29 and name the reading as the build's (as E47's new sentence already does), or have the spec thread open a real Q38.

## Nit

- **n-1.** `filled_forward`'s `--hot-on` fallback (`history.rs` L966) picks the hot seat even when its real fingerprint says the child is not there (`holds[hot] == Some(false)`). The other seats of the group are then set "no", and the guard returns `Ok` (probe `zz_r7_named_hot_fp_false`: guard `Ok([])`, `confirm` Disproved). It is safe only because `hotrun::plan` (`create.rs` L1293) runs `hot_on_plan` before the guard (L1496), and that refuses `HotOnParentMismatch`. Either add `.filter(|h| holds[*h] != Some(false))`, or say the dependency in the doc comment.
- **n-2.** F5 (dropping the hot-seat letter filter, L979) survives. It only changes which text refuses, `HotChildSeatUndecided` versus `HotChildOnSiblingSeat(s)`, so no refusal depends on it. A row pinning the text for a group holding the hot seat plus a cold seat of the child's letter would lock it.
- **n-3.** The `keys.len() == open.len()` filter on `matching` (`sibling.rs` L384) is redundant: `keys < open` is refused just above, and `keys > open` has no perfect matching. Mutation P2 is equivalent. Keep it as a guard or drop it; either way, not a defect.

## r6 findings: status

| Finding | Status | Evidence (mutation of the source; tree restored after each; outputs in `/home/claude/scratch-m13b-r7/mut/`) |
|---|---|---|
| r6 I-1: hot child on unbound-filled `mr1` seats, both orders and bound (`create`, `upgrade`) | **Fixed** | F1 (no `filled_forward`) fails 4 rows; F9 (no candidates at the call site) fails 3; F4 (no letter narrowing) fails 3. Probe: `--bundle-card` unbound, both orders, exit 1 with the seat @2 text |
| r6 I-1: hot seat sharing the path → undecidable; `--hot-on` | **Fixed** | F2 (no `--hot-on` fallback) fails `…_guard_filled_hot_seat_undecidable`; F8 (no `HotOnCannotConfirmUnbound`) and T1 (the own-card remedy) fail `m13a_create_unconfirmed_filled_hot_seat_text` |
| r6 I-1: reverse order, `confirm` | **Fixed** | F6 fails `…_guard_reverse_filled_hot_seat`; F7 fails `…_confirm_filled_hot_seat` |
| r6 I-1 residue: TLV-keyed seats (the implementer's Q5) | **Open → I-1 (r7)** | probe above |
| r6 I-2: collision test, four columns and the `mr1` same letter | **Fixed** | Z5 (no `real()` in `collision_check`) fails 4 rows; Z10 (the old `continue` guard) fails 3 |
| r6 I-2: history readers and letter-reuse sweep | **Fixed; two sites without a row → m-2 (r7)** | Z1 fails 2 rows; Z2, Z3, Z6, Z8 and Z9 fail 1 each; **Z4 and Z7 survive** |
| r6 m-1: the fill's open seats and the no-matching text | **Fixed** | P1 (open = every open seat) fails both m-1 rows |
| r6 m-2, n-2: docs | **Fixed** | E47, E48 (6) and the manual state the four-step rule, `00000000` as none, and the restated collision test (checked against code) |
| r6 n-1: rule D pass-1 row | **Fixed** | `m13b_fold_r6_fingerprint_seat_tlv_keyed_refused` (a coverage row, green at RED as logged) |
| `f47ad59` follow-up | **Correct, no row → m-1 (r7)** | F3 fails nothing; the library probe shows the dropped refusal |

## For the spec thread (the implementer's questions)

- **`00000000` versus E29.**
  - The build reads a declared `00000000` as §5c/§7's "no fingerprint" in placement, the collision test and the history readers. E29 keeps governing what a minted card declares.
  - This is a sound, fail-safe reading, since it only ever adds the letter test or the undecidable refusal. The one exception is an equal `00000000` pair, where a false collision becomes the letter test; that is correct.
  - It needs a ruling, because spec L2900 literally says such a record "carries that fingerprint, not none". Fix the Q38 citation (m-3).
- **Letters narrowing refusals.**
  - In `filled_forward`, letters only choose which seat or seats the refusal names. Every branch in which the child derives a candidate key and no fingerprint or `--hot-on` decides ends in `Err`, so letters never turn a refusal into an issue.
  - In the reverse order, another letter than the child's gives "no". That is sound, because a seed's letter is computed from the seed.
  - Pure spec choice.
- **The reused cold seed refused as undecidable.**
  - This case is a seed of this card with the given card's hot child letter that derives one of the keys filling its hot seat's path.
  - With trustworthy letters it could only be the hot seat, and the ideal would be `SeedIsSiblingHotChild`.
  - The undecidable refusal is stricter but also refuses, and names the remedy (`@i=`). Acceptable as a fail-safe reading.
- **§5c's route list omits the Pubkeys TLV** (I-1 above). The spec should add it to the forward, reverse and parent-confirmation routes.

## Adversarial checks on the whole fold

- **Allowlist.** The four new variants quote:
  - the set id (hex from the card), seat lists built from `usize`;
  - `u8`/`u32` word counts and indexes;
  - letters as `char`.

  The new `create` refusal quotes `KeyInput::label` (kind plus position) and `plates::show_path`. The remedy strings are constants. No fingerprint, key text or secret appears. Everything goes through `Failure::from` → `public_text` (a default arm) → the `out.rs` sink. The fold adds no `print`/`write`/`exit` in `crates/mr-cli/src`.
- **Exit codes.** Every new refusal is exit 1 (`Failure::fail`). The closed exit-2 list is unchanged.
- **Fixtures.** The four new variants each have an `every_error` fixture in `m9_guard.rs`; `m9_guard_separators_error_display` checks fixtures against the declared variants, and it passes.
- **Windows line endings.** The new rows use single-line needles through `has`/`lacks`, and `m13a_common::lines` normalises `\r\n`. Fine.
- **TRACE recount by independent parse** (8-cell rows, escaped pipes honoured, RETIRED rows excluded):
  - Total **1,555** (D 95, P 350, W 62, O 297, F 196, V 192, A 363), matching the Counts table.
  - M13a 289 (P 109, O 93, F 53, W 15, A 14, V 5); M13b 143 (P 38, A 23, O 20, F 53, V 6, W 3).
  - No row name is duplicated.
  - By exact name against the captured run: M13b 143/143, M13a 289/289, M12 140/140, M11 229/229.
- **E47, E48 (6), FOLLOWUPS and the manual** (`45-mr.md`, `ae5f3a2`) agree with each other and with the code, except:
  - the Pubkeys TLV omission (I-1), stated nowhere;
  - the Q38 citation (m-3).

## Gates

Each was captured once under `/home/claude/scratch-m13b-r7/`; nextest is not installed.
- `cargo test --locked --workspace --no-fail-fast`: **1,622 passed, 0 failed, 1 ignored** (`workspace.txt`).
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean (run after the probe files were removed).
- `bash ci/repro/vendor-freshness.sh`: OK.
- Mutation runs: `mut/summary.txt` and `mut/*.txt`. Probes: `probe_cli.txt`, `probe_codec.txt`, `probe_codec_f3.txt`.
- `git status` is clean: the untracked probe files and their build artifacts were removed, and nothing was committed or pushed.
- **Disk:** free space went from 6.8 GB to 4.3 GB, mostly clippy artifacts and rebuilt test binaries. Earlier reviewers' `zz_probe_r4`-`r6` binaries are still in `target/debug/deps`.
- The test binaries on disk were last built under mutation T1, so the next test run will rebuild them; the source is clean.
