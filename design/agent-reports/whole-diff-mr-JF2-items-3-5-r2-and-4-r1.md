# Whole-diff review: JF2 items R2-3/R2-5 (review r2 of the r1 fold) and R2-4 (round 1)

Reviewer: independent adversarial whole-diff review (Claude Opus 5.5), 2026-10-02.
Scope: `95c34c4..286ba57` on `claude/project-thread-o0042a`:
(A) the fold of `whole-diff-mr-JF2-items-3-5-r1.md` (RED `b96bb58`, GREEN `51f4509`, docs
`85674ca`) plus toolkit `28bf063` (`docs/manual/src/40-cli-reference/45-mr.md`);
(B) FIXLIST-r2 R2-4 (RED `9ee900b`, GREEN `80e7a30`, docs `286ba57`).
Inputs read: FIXLIST-r2 R2-4; the r1 review; errata E52 (r1 fold, R2-4); FOLLOWUPS
`mr-spec-fold-m9-owner-rulings` §2 and `mr-journeys-rerun-fixlist-r2`; spec §7 L9523-9545,
L9666-9675, L8803-8809, L10026-10037; vendored rust-miniscript 13.0.0 (`src/util.rs`,
`src/plan.rs`, `src/descriptor/tr/mod.rs`, `src/descriptor/segwitv0.rs`,
`src/miniscript/types/extra_props.rs`); BIP 341, 342 and 387 (fetched from
github.com/bitcoin/bips master, read, probe copies removed).

**VERDICT: GREEN, 0 Critical / 0 Important / 1 Minor / 3 Nit.**

## Gates (run once, captured)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast` → `target/tmp/jf2b3-r1.txt`:
  **1,903 passed, 0 failed, 30 ignored** (104 test-result blocks). Matches the commit's claim.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- Rows by exact name (`cargo test -- --exact`): library `jf2_4_tap_leaf_signatures_cost_exact`
  1 of 1; CLI `jf2_4_create_tap_multi_a`, `jf2_4_upgrade_tap_multi_a`,
  `jf2_3_upgrade_md1_key_other_path`, `jf2_5_keys_file_bad_string_keeps_plate`,
  `jf2_3_foreign_key_record_names_cause`, `jf2_5_clean_plates_read_by_every_verb` (re-pinned)
  6 of 6: **7 of 7**. Every name is in TRACE verbatim.
- CI: `80e7a30` (run 36988725790) success; `286ba57` (run 36990542451, docs only) in progress at
  review time.
- Snapshots: none changed in the range (no `.snap` in the diff).

## (B) R2-4 — verified against source text

- **Planner side.** `plan.rs:235` `satisfaction_weight = witness_size + scriptsig_size*4`;
  `util.rs:50-51` `witness_size` = sum of item sizes + `varint_len(count)` (the stack count is
  included); `util.rs:26-27` a `SchnorrSigPk`/`SchnorrSigPkHash` is `size + 1` (push), so `mr`'s
  64 (`cost::SCHNORR_SIG`) counts 65; ECDSA is 73 (`util.rs:25`).
- **`max_weight_to_satisfy` side.** `tr/mod.rs:153` "Assumes all Schnorr signatures are 66 bytes,
  including push opcode and sighash suffix"; script path `tr/mod.rs:182`
  `stack_varint_diff = varint_len(elems+1) - varint_len(0)` = 0 below 253 items (stack count left
  out); key-only `tr/mod.rs:163-167` = 0 + 66. `extra_props.rs:211` Schnorr `pk_k` 66;
  `extra_props.rs:333` `multi_a` `(n - k) + 66 * k`. `segwitv0.rs:78` the same stack-count
  difference; ECDSA 73 on both sides. All citations in E52 R2-4 (L139, L116-117, L77, L43, L153,
  L182, L211, L333, segwitv0 L78) are accurate.
- **BIP text.** BIP 341 L139: "This sighash byte is optional. If omitted, the resulting signatures
  are 64 bytes, and a SIGHASH_DEFAULT mode is implied"; L142-143 / BIP 342 L116-117: 64 or 65
  bytes, a 65-byte one with `hash_type` 0x00 invalid. BIP 342 L77 (empty vector per non-signer)
  and BIP 387 L43 (`KEY_1 OP_CHECKSIG … OP_k OP_NUMEQUAL`) match the hand counts.
- **The arithmetic.** Per Schnorr signature the planner is 1 byte lighter; it counts the stack
  count byte the other leaves out. So planner − mw = 1 − k on a tap leaf, key path 0 (66 = 66).
  `sighash_bytes` adds 65 − size (= 1) per Schnorr placeholder; `counted` = mw + 1 on every tap
  leaf and key path, within `self_check`'s 1 WU. ECDSA placeholders add 0: segwit-v0 (and sh-wsh)
  accounting is untouched, and `wsh(multi)` stays at 164 + mw + 1 (the row asserts it).
- **Hand recounts (independent).**
  - `multi_a(3, 5 keys)`, one leaf: script 5 × (33 + 1) + `OP_3` + `NUMEQUAL` = 172 (173 with
    length); witness 1 (count) + 3 × 65 + 2 × 1 (empty) + 173 + 34 (control block 33 + length)
    = 405; **164 + 405 = 569 WU** ✓. mw = 3 × 66 + 2 + 173 + 34 = 407; 569 + 3 = 164 + 407 + 1 ✓.
  - `multi_a(8, 15 keys)`: script 15 × 34 + 2 = 512, length varint 3 → 515; witness 1 + 8 × 65 +
    7 + 515 + 34 = 1,077; **164 + 1,077 = 1,241 WU** ✓ (310.25 vB; with a sibling leaf the
    control block is 65 + 1, +32 → 1,273 = 318.25 vB, the CLI row's figure ✓).
  - Also checked: three-`pk` leaf 497, J2's two leaves 601 (150.25 vB), `wsh(multi(3,5))` 559 and
    `wsh(multi(8,15))` 1,266 — all ✓.
- **Self-check scope.** `counted` maxes `w + s` over every subset rather than `largest` over
  paths; every path weight is a max over its matching subsets, so the set is the same, and mw is a
  max over leaves in its own convention, so comparing maxes in one convention is right. The check
  is still exact (±1), not widened. No regression for key-only `tr` (66 → 67 vs 66, within 1).
- **`thresh` backstop (`mr-spec-fold-m9-owner-rulings` §2).** Unchanged: the `has_thresh` branch
  still passes the printed `largest` to `thresh_backstop`, and the planner's lighter Schnorr count
  only moves it further under the one-sided bound. The ruling's default ("keep the exact
  self-check for members with no `thresh`") holds; the change of convention is filed for the spec
  thread (E52 R2-4).
- **Printed figure.** Unchanged (64-byte signatures). See N-1 for the explicit-sighash case; it is
  not an Important: BIP 341's default is 64 bytes, and the gap is 1 WU (0.25 vB) per signature.

## (A) The r1 fold — verified

- **M-1.** `LetterInputs::md1_keyed` is filled in `create.rs:1720-1728` by stored index with
  `u.md1.keyed_xpub(i)` — the same indexing as `u.md1.fingerprint(i as u8)` a few lines above
  (`create.rs:1685-1692`), and `create_letters` (`seating.rs:2870`) looks it up by the same
  stored index `i`. Only `upgrade` sets it. The md1-keyed text names no `--keys @j=` (row asserts
  its absence) and prints only seed position, letter, fp, typed seat, path (E47/E50 allowlist).
  Spec citations: §7 `upgrade` L9670-9673 quoted accurately ("A seat the md1's Pubkeys TLV keys
  takes that xpub … `upgrade` keeps the md1's keys"); L8805-8808 accurate.
- **`m9_guard` `every_error`** has both `SeedKeyOtherPath` forms (`md1_key: false` and `true`,
  `m9_guard.rs:4724-4739`); `m10a_letter_from_seeds_at_path` updated with `md1_key: false`.
- **N-1 grouping (`keys.rs:95-164`), walked by case:**
  - single-string plate, clean or correctable: header `Single` → starts; `total = 1` → closed.
  - plate with last string beyond correction: chunk 0 readable gives `total_chunks`; closed at
    that count; the next plate's chunk 0 starts a new key ✓ (row covers string 2 of 2).
  - chunk 0 itself damaged: header `None`; starts only because the previous key is closed;
    stays open (total unknown) until a readable later chunk declares the count ✓ (row: 1 of 2).
  - `@i=` lines and `[` records always start a key; `plate_open` strips the binding first; a
    malformed binding (`@x=`) closes the key, and that key's own usage error is reported first.
  - interleaved plates (B0 between A0 and A1): B0 starts (chunk 0); A1 is glued to B, which is
    refused (not silent); B1 starts a new key. Refused either way.
  - CRLF normalised (`replace("\r\n", "\n")`), stray `\r` removed by `trim`; blank and `#` lines
    skipped; upper-case strings read by `decode_string`.
  - residual merge: see N-2 (needs three adjacent strings beyond correction).
  No clean plate can be silently merged or split: a split needs a readable chunk-0/single header
  in a continuation position (only a duplicated or mis-corrected string, which `read_key` then
  refuses because it needed a correction), and a merge only absorbs strings into a key that is
  then refused.
- **N-2.** The clean-plate row now asserts exit 0 for six runs and exit 1 with the seating text
  for `upgrade`.
- **N-3.** `plates.rs:299-317`: depth 0, parent 0, child 0 under a non-empty path is refused with
  the foreign-key text; only parsed values (`path_shown`) are echoed (E47). Spec §7 `member`
  L10031-10035 accurate (depth 0 at L10033, the TRACE line). A master xpub labelled with a path
  falls there too, and the remedy fits.
- **Exit codes**: all new refusals assert exit 1 in their rows.

## Critical

None.

## Important

None.

## Minor

**M-1. The manual's record row now says a shell-stripped record is refused "the same way" as the
foreign key, which it is not.** Toolkit `28bf063`, `docs/manual/src/40-cli-reference/45-mr.md`
L60: the new foreign-key clause was inserted before ``…, so a record whose `'`s a shell stripped
(an even number typed unquoted) is refused the same way, with the shell hint``. That "so … the
same way" followed the off-path text (``the device exported another path; export the key at …``)
and still means it: a stripped record keeps its depth and differs in child number, so
`plates.rs:322` gives the off-path text, never the foreign-key one (which needs depth 0, parent 0,
child 0). Read now, the manual tells a user whose shell stripped `'`s to expect the foreign-key
refusal. Fix: move the foreign-key sentence after the shell-stripped clause (or end it with its
own "; " and restore "so … the same way" right after the off-path example). Text only.

## Nit

**N-1. The printed spending cost assumes the default sighash; the spec/erratum could say so.**
`cost.rs:305-308` (`SCHNORR_SIG = 64`). A signer that appends an explicit sighash byte (e.g.
`SIGHASH_ALL` = 0x01, a valid 65-byte signature, BIP 341 L143) makes each taproot signature 1 WU
heavier: 3-of-5 by 0.75 vB, 16-of-31 by 4 vB per input, under-estimating a fee budget by well
under 1 %. E52 R2-4's "what signers produce" is right for BIP 341's default. Suggest the spec-thread
fold of §7 L9533 states the assumption ("default sighash, 64-byte Schnorr signatures") so a user
budgeting at the margin knows the figure is the default-sighash weight.

**N-2. `--keys-file`: three adjacent strings beyond correction can still merge two plates.**
`keys.rs:122-164`. A plate whose every string is beyond correction has no readable header, so it
stays open (total unknown) and a following plate's damaged chunk 0 is appended
(A0✗ A1✗ B0✗ B1 → one key, "string 1 of 4"). Refused either way, only the count misleads; the
manual's "named within its own plate" is then not literally true. No action needed beyond,
optionally, a clause in the manual ("when a plate's strings are readable").

**N-3. `sighash_bytes`' doc says "ECDSA signatures are 73 bytes on both sides".** `cost.rs:324`.
True for the planner's placeholder size and miniscript's `max_sig_bytes`, but a real ECDSA
signature is 71-73 bytes with its push; the comment is about conventions, so "73 in both
conventions" would be exact. Cosmetic.

## Verdict

GREEN: 0 Critical / 0 Important / 1 Minor / 3 Nit. The R2-4 fix is the correct one (the
planner's figure is right; the comparison now speaks `max_weight_to_satisfy()`'s convention,
exact, segwit-v0 and the `thresh` backstop untouched), and the r1 fold closes M-1 and N-1..N-3 as
described. 1,903 passed, 0 failed, 30 ignored.
