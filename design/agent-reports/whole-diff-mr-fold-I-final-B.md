# Whole-diff review, fold I final, lens B (code correctness and test integrity)

- Refugium `claude/fold-i-build` at `214ea649` (HEAD moved to `0b660cd4` mid-review; that commit touches only `design/CONTINUITY_fold_I_build.md`). Diff `origin/master...HEAD`, base `11b3cdde`.
- Question: is the build's code correct, and can its tests and gates fail?
- Not re-reported: the plan's rulings, the "Flags sent to Brian" wordings, and the Minors and Nits already filed in FOLLOWUPS `mr-fold-i-deferred-minors` or plan §10.

## Result: C 0 / I 0 / M 4 / N 4

## What was run (measured)

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=target-review cargo nextest run --locked --no-fail-fast` (log `../review-B.log`) | 3699 run: 3698 pass, 1 fail, 32 skipped. The one failure is `version_stamp::audit_a_version_line_matches_this_checkout` (`left: "214ea649"`, `right: "0b660cd4"`): the binary was stamped at 214ea649 and HEAD then moved to a docs-only commit. It is environmental, not a defect. |
| item (13): `git diff origin/master...HEAD -- crates/mr-codec/src/hot.rs crates/mr-cli/src/exit_codes.rs` | empty (0 bytes) |
| `python3 scripts/fold-i-identity.py --check` | "matches (7 cards)", exit 0 |
| `python3 scripts/trace-quote-check.py` | 0 new, 189 allowlisted, 0 stale, 0 unparsed |
| `cargo fmt --check` (1.85.0) | clean |
| every `crates/*/tests/*.rs` listed in its `all.rs` | yes |
| **Bit-flip canonicality probe**: a scratch crate outside the repo, built against `mr-codec`. It used four cards: K=2; K=2 with horizon, written map, rounds, room 16 and per-shape deltas; K=3 with `sortedmulti` and a `tr` tap tree on mapped seats; and K=1 with room 16. Every single-bit flip, and every two-bit flip within 24 bits, was decoded in both the chunked content form (`decode_card_bits`) and the single-symbol form (`decode_card_symbols`). Each accepted mutant was re-encoded (`encode_with_lengths` + `chunked::content` / `assemble`) and compared with the mutant. | ~76,000 mutants decoded and ~9,400 accepted. **0 accepted mutants were non-canonical, and none panicked.** Decode refuses every non-canonical form these mutations reach, including those of rules 2–6 and 8–11. |
| **Independent shape-1 address**: `create --shapes` (shape 0 J1 on @0,@1; shape 1 `wsh(or_d(pk(@0),and_v(v:pkh(@2),older(4320))))`, room 16, chunked into 2 strings), then `mr address --shape k --seeds …`. Compared with a miniscript descriptor that the probe builds by hand from the same seeds at `m/270028'/1'/i'` and `/c/*`, with c = 2·(18·0 + 1 + 0) = 2. | shape 0: `tb1q7sutpp…mmnvgy` = independent. shape 1, chain 2: `tb1q59ppmk…f27s8s` = independent. `export` lists shape 1 at chain 2. |
| `mr root`-made roots printed as ms1 strings, scanned by a probe across the spec, TRACE, `crates/*/tests/**` and `crates/*/src/**` (`read_root` on every ms1 token of 40 characters or more) | 20 tokens, 0 roots; nothing escapes the scan in ms1 form |
| `--shapes` edge cases through the binary (missing key, duplicate shapes, `@40`, `own-wallet 0`, `delta-blocks 0`, unsorted `sortedmulti`, mis-ordered `tr` branches, an anchor without a delta, a missing slots file) and `--shape` values (`2`, `9`, `255`, `256`, `2^32`, `-1`, `abc`) | each refused or canonicalised, no panic (exit 1 or 2; T14 lists the shapes) |

Read and checked against the spec text:
- `header.rs` decode: flag order; rule 2 at the flag and after the S_k; rules 1 and 3; the duplicate-mapping half of rule 4.
- `card.rs`: rule 4 n_k and sortedmulti; rules 5, 6, 8, 9, 10 and 11; the per-shape chunked pad.
- `identity.rs`: the set-id form (u16be lengths), the digest (u32be per shape), B_k.
- `bip85.rs` `chain()`: the hand-rolled CKDpriv, the window `last = base + window − 1`, both miss rules consuming an index, letter `hmac[0] >> 4`, the mask bit `1 << (15 − L)`.
- `root.rs`: the sources; the tail bit layout (3 zero bits ‖ bits 19–255) checked against the spec's coins vector `0a000aaa…`; the published input and tail checks; `mask_of`.
- The CLI's `child.rs`, `root.rs`, `rootrun.rs` (T5, the mask checks, `signer_check`).
- `eval.rs` `with_chain` and the index limit.

All match. The identity script really is independent: it is stdlib-only and re-encodes from the spec's grammar. The codec row compares header bits, set id, digest, display ids, P_k and the chains, so the gate can fail. The `POINTER_ROWS` gate holds: all 38 rows exist, each builds `ptr(` and asserts through `assert_text(`, and none uses `ptr` only in a `lacks`. The m7 oracle and `m4_common::Raw` were rewritten from the spec's grammar, not copied from `header.rs`.

Existing tests that changed (`git diff origin/master...HEAD -- crates/*/tests`), each with a reason that is sound:
- Re-expectations of the regrouped flags and the new field order (m4).
- The digest preimage (m7, with hand-written H bits).
- Room 16 (m13b parity now compares headers bar room plus payload; m15 chain `2·((S+16)e+s)`, independently derived; jf7_s58 30→29 slots; m13a capacity 3,112→3,113).
- The display id on address lines (`has_address` is as weak as the `has(…, "address (receive, index 0): ")` it replaces, no weaker).
- The jf2_7 and m13a seatless-letter needles, narrowed because of the FI-10 rehearsal line (already flagged to the owner).

None was weakened without a reason.

## Findings

### WB-M1 — no test checks a shape k ≥ 1 address against an independent derivation (test gap; the code is right)

- **Where:** `crates/mr-cli/tests/fi4_shapes.rs:484-505` (`address --shape 1`).
- **Evidence:** the row takes `chain` from the build's own `evaluator().member(0,0).chain`, and checks the address only for `!addr.contains(' ')`. `fi_card_create_epoch1_chain_moves_by_room` (`fi1_cards.rs:359`) derives addresses independently, but for shape 0 only. `fold_i_identity.json` pins the chain index of shape 1, not its keys or address.
- **The defect:** a fault in the seating of local `@j` to card-seat keys, or in a shape k ≥ 1's use site, would still pass the suite. I ran that derivation by hand (table above) and the build is correct, so this is coverage only, on the path where a later shape's coins go.
- **Fix:** add one row that derives shape 1's receive and change address 0 with miniscript from the seeds at the mapped card-seat paths and `/<c;c+1>/*`, with c taken from the identity JSON's `(1,0,0)` chain, and asserts `mr address --shape 1` equals it.

### WB-M2 — the identity gate's `--check` half is not in CI

- **Where:** `scripts/fold-i-identity.py`; `.github/` and `ci/` (no reference); plan D4 at `IMPLEMENTATION_PLAN_mr_fold_I.md:239`.
- **Evidence:** `grep -rn fold-i-identity ci .github` returns nothing. The Rust row `fi_card_identity_matches_independent_script` compares the build with the committed JSON only.
- **The defect:** if the JSON is re-pinned by hand to the build's values (the failure this gate exists to catch), CI stays green. Only a local phase-gate run of `--check` notices. The plan put the check in the phase gate, and the build may not edit CI, so this is recorded rather than blocking.
- **Fix:** have the codec row run `python3 scripts/fold-i-identity.py --check` and assert exit 0 (skip with a message when no python3 is present), or add the call to CI's `trace` workflow in a later PR.

### WB-M3 — the independent identity vectors never exercise the fields the set id clears or omits on a K ≥ 2 card

- **Where:** `crates/mr-codec/tests/vectors/fold_i_identity.json` (all 7 cards: `own_wallet` null in all 10 shapes; no horizon, rounds, `rows_bits`, `delta_seconds` or anchors).
- **Evidence:** grepping the JSON for non-null `horizon`, `rounds`, `rows_bits`, `delta_seconds` or `anchor_height` finds none. The m7 oracle (`m7_common::scan_header`) covers clearing and omission independently, but it asserts `k == 1` ("the M7 oracle maps one-shape cards").
- **The defect:** two rules have no independent pin on a card of two or more shapes: "every shape's own-wallet flag cleared … every own-wallet field omitted" (shape k ≥ 1's), and the horizon omission under the new grammar. A writer that kept shape 1's own-wallet flag in B would pass every row. `encode_form(Form::SetId)` is correct today (`s.write(.., card=false)` for every k).
- **Fix:** add an eighth script card, K = 2, with a horizon, rounds, and an own-wallet field on shape 1 (preset `classic`, S ≥ 2), and regenerate.

### WB-M4 — the published-root scan misses coin inputs in two forms that `mr root` accepts

- **Where:** `crates/mr-cli/tests/fi2_scan.rs:160-187`, compared with `crates/mr-codec/src/root.rs:87`.
- **Evidence:** `mr root` accepts any mix of `H`, `T`, `1` and `0` (`!"HT10".contains`). The scan runs the sets `"HT"` and `"10"` separately, so a 237-flip input that mixes them is never a run of 237.
- **A second miss:** a run swallows any following `H` or `T` after whitespace, because only a non-whitespace character outside the set ends it. In prose, flips followed by a word such as `The` or `However` become a run of 238 or more and are not flagged. Dice runs only fail loudly (an extra digit changes the hash, so the run reads as unlisted); coins fail silently.
- **The defect:** an unlisted coin root can be published without the scan failing. The spec requires the scan to fail on every `mr root` input whose tail is not listed.
- **Fix:** scan one combined set `"HT10"` with the same 237 rule, and end a run at a set letter that starts a longer word (a letter followed by a lower-case letter), or flag any run of 237 or more.

### WB-N1 — rule 9's keyless-subtree cases have no row

- **Where:** `crates/mr-codec/tests/fi1_layout.rs:803` tests keyed branch order only.
- **Detail:** two branches of `check_shape_order` are never exercised: "a keyless subtree sorts after one with a key" (`(Some(_), None)` accepted, `(None, Some(_))` refused) and "two keyless subtrees refused". They may not be reachable through md-codec's tap-leaf grammar.
- **Fix:** add a row if a keyless leaf can be encoded; otherwise a one-line comment saying it cannot.

### WB-N2 — `create` writes a K ≥ 2 card as one string when it fits; spec §3 *Shapes* says "multi-shape cards are always chunked"

- **Evidence:** the `--shapes` probe case 6 (`wsh(pk(@0))` + `wsh(sortedmulti(1,@1,@2))`) printed "card length: 87 characters, `mr1` included, in 1 string". It decodes and round-trips, both forms pass the bit-flip probe, and `encode_card_shapes` chooses one string at ≤ 80 symbols.
- **Fix:** none needed if the spec sentence only describes measured lengths (lens A to read it). If it is a rule, force `frame` for K ≥ 2.

### WB-N3 — the `--shapes` number parser removes commas anywhere

- **Where:** `crates/mr-cli/src/create/shapes.rs:126`.
- **Detail:** `v.replace(',', "")` reads `delta-blocks 5,,2560` or `52,560,0` as 525600, without a word. A typo moves a delta tenfold.
- **Fix:** accept commas only as thousands separators (`^\d{1,3}(,\d{3})*$|^\d+$`).

### WB-N4 — `create --shapes` with two equal blocks prints the decoder's "malformed: shapes 0 and 1 are equal"

- **Where:** probe case 2; `crates/mr-codec/src/error.rs:4417` (`EqualShapes`).
- **Detail:** the user typed a shapes file and no card exists, but the refusal reads as if a card were damaged.
- **Fix:** in `create`, map `EqualShapes` to "`--shapes`: blocks <a> and <b> give the same shape".
