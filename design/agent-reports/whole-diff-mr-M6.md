Verdict: NOT GREEN. 0 Critical, 1 Important, 4 Minor, 3 Nit.

# Whole-diff review: mr M6 (embedded payload, P⁺ and the decode checklist)

- **Scope:** `git diff bfcec65..m6-payload` in `/home/claude/wt/mr-m6`. That is three commits: `4e11c84` (RED), `7176998` (GREEN) and `59d4cd6` (docs). 59 files, +7486/-3.
- **Inputs:**
  - the plan, §0 (D2, D4, D11, D13), §1, §3 M6 (and M7, M8, M9, M10a and M13b for what was deferred), §4, §5 and §6;
  - TRACE (51 `| M6 |` rows), FOLLOWUPS, and errata E20-E23;
  - the spec at `a3897e5`, §3 and §4, plus §5c "Admission" and §7 `upgrade`;
  - md-codec at the vendored rev `be1058f` (0.48.4). I read `header.rs`, `origin_path.rs`, `varint.rs`, `use_site_path.rs`, `tree.rs`, `tlv.rs`, `encode.rs`, `decode.rs`, `identity.rs`, `chunk.rs`, `to_miniscript.rs` and `descriptor_route.rs` directly.
- **Method:**
  - I read all of `card.rs`, the `error.rs`, `corpus.rs` and `lib.rs` diffs, `tests/m6_payload.rs` and `tests/m6_props.rs`, and I skimmed `corpus_m6.rs`.
  - I wrote an independent Python parser from the spec text, BIP 93's `ms32` polymod and md-codec's documented wire format. It recomputes both target residues from their domain strings, and it self-checks against the spec's `mr1qqqq…5saqe93dj7z0t` and `md1qqqq…99yhr8stwnm8h`. With it I:
    - checked 4 vectors bit for bit;
    - parsed the structure of all 48 M6 vectors.
  - I ran 12 mutation probes, and the M6 tests at the RED commit, in a scratch copy made with `tar`, which I then deleted.

## Gates (each run once in the worktree; output captured to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. 282 passed, 0 failed. `m6_payload.rs`: 55 passed; `m6_props.rs`: 2 passed |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK: md-codec `be1058f` has 433 files grounded, miniscript `ff4732e` has 98 |
| M6 TRACE rows by exact name | 51 distinct names in the TRACE M6 column. Every one is a `fn` in `tests/m6_*.rs`, and every one shows `test <name> ... ok` in the log. There are six extra tests: two corpus tests, the legacy-check test, the `encode_card` test and two property tests. This matches TRACE's count of 57 |
| RED run (scratch copy, RED `card.rs` and `corpus_m6.rs`) | `m6_payload`: 0 passed, 55 failed. No test passes vacuously against the stubs |
| Earlier vectors | `git diff --name-status` over `crates/` shows only `A` for the vector files, plus `M` for `manifest.json` (additions only), `corpus.rs`, `error.rs` and `lib.rs`. The M1-M5 vectors are byte-identical |
| Manifest tags | 48 M6 entries. 34 are tagged `Q1,Q11,Q35` and 14 are tagged `Q1,Q11`. Q35 is present exactly on the convention vectors, as `m6_pay_corpus_committed` asserts |
| CRLF | Both text-file reads in the M6 tests (`m6_payload.rs:969` and `:2018`) apply `.replace("\r\n", "\n")` |
| Cleanup | I deleted `target/`, my scratch copy and my logs. `git status` shows the worktree clean |

## Independent hand checks (my parser, not the crate's)

| Vector | What was checked | Result |
|---|---|---|
| `m6_pay_vec_sortedmulti_bip48_vs_pr` (P⁺, Q35) | See the breakdown below | all match |
| `m6_pay_vec_sortedmulti_round2` | Lh = 43 with the rounds field `[(1, 2)]`, and seat 1's path is `m/499'/c'/65'`. P⁺ and the md1 (0, 0) string are rebuilt as above | match |
| `m6_pay_vec_single_key` (n = 1) | P⁺ has the divergent bit clear and **one shared path** `0011 …`; the pad is 4 bits | match |
| `m6_pay_vec_f217_decode` (chunked) | See the breakdown below | all match |
| `m6_pay_vec_extra_zero_symbol_refused` | The structure is `m6_pay_vec_sortedmulti_bip48_vs_pr` with 7 zero bits after P | matches its refusal |

**`m6_pay_vec_sortedmulti_bip48_vs_pr`**, bit by bit:
- **The string:** the `mr` checksum.
- **The header:** version `000`, and flags 6, 9 and 11 set. U = 1, S − 1 = 0, and preset id 0. Lh = 27, followed by a 3-bit pad.
- **The carried run:**
  - md1 header `0`+`0100`;
  - n − 1 = 2;
  - depth `0000`;
  - `/<0;1>/*`;
  - `wsh(sortedmulti(2,@0,@1,@2))`;
  - no TLVs. P is 58 bits, with a 2-bit pad.
- **P⁺, rebuilt by hand** on main and on signet: the divergent bit set, n, then per seat `0011` followed by `1‖varint(499)`, `1‖varint(coin)` and `1‖varint(i)`, then the carried bits from bit 14 on. This equals `p_plus_bits`.
- **The md1 (0, 0) string:** I checked it under md1's residue and HRP `md`. Its data bits are P⁺ followed by a zero pad of less than 5 bits.

**`m6_pay_vec_f217_decode`**, the chunked vector:
- **The flags:** clear (no path convention); the seat-letter flag is set.
- **The paths:** `m/48'/1'/0'/2'` twice, in divergent form.
- **The TLVs:** 0x01 carries both fingerprints, `deadbeef` and `deadbeef`. 0x02 carries two different keys.
- **P:** 1260 bits, with a pad of 0.
- **The (0, 0) card:** 4 md1 chunk strings. Each one checksums under md1's residue. After their 37-bit chunk headers, their payload bytes concatenate to P followed by zeros.

Every refusal vector's content matches the defect its refusal names. My parser sees each of these:
- a divergent path under the flag;
- tags 0x00, 0x03 and 0x05;
- a hardened wildcard;
- md1 version 12;
- U = 2 over a 1-unit template;
- m = 4 against n = 3;
- a rounds seat 5 with n = 3;
- n = 17 under the flag;
- a written identity map;
- a horizon with no delta;
- an anchor with no delta;
- a delta with no anchor over a template with no `after()`;
- 7 pad bits;
- P = 35,683 bits;
- 17 units;
- `A`/`A` at `48'/1'/0'/2'` and at `…/2'/5`.

**The vectors are correct, although they are self-generated.** See m4.

## Mutation probes (scratch copy, `m6_payload` only)

| Mutation in `card.rs` | Result |
|---|---|
| Remove `check_no_legacy_check` | killed (4 tests) |
| Single pad max 4 → 7 | killed (4) |
| Allow 0x03 under the convention | killed (3) |
| `check_epoch0` does not skip `slot_refusal` | killed (3) |
| Ignore the carried divergent bit | killed (1) |
| Same-letter exception when only one seat has a fingerprint | **survived** (m1) |
| `andor` as a plain union | killed (1) |
| The P⁺ cap check off | killed (1) |
| "Convention written out" check off | killed (3) |
| Rounds-seat check against 32 instead of n | killed (3) |
| P⁺ divergent bit always set (n = 1 case) | killed (4) |
| Anchor-beside-`after()` check off | killed (4) |

## Item-by-item

1. **TDD integrity.**
   - The RED commit already contains the whole implementation behind early returns, and it commits all 48 vector JSONs, which the implementation generated. So the code preceded the tests, as the implementer says (m4).
   - The unit tests are largely independent. `m6_pay_pplus_rebuild` and `m6_pay_carried_equals_pplus_emptied` build P⁺ and P bit by bit from the spec, using md-codec's own readers and writers.
   - The refusal tests assert the error variants the spec calls for.
   - The vector tests assert facts from the spec (paths, coin types, "same bytes on both networks", the stock-md-codec paths).
   - The JSON bit content itself is guarded only by the drift gate. My independent parser confirms it.
2. **Carried bits.**
   - `carried_bits(d, true)` re-serialises with `encode_payload_unadmitted` after emptying the path declaration (shared, depth 0), so md-codec writes the divergent bit clear.
   - The pad rules are right: 0-4 bits for a single string and ≤ 7 chunked, with zero bits enforced. Tests exercise every pad value from 0 to 4.
   - A raw `decode_payload` of the carried run gives `m/48'/0'/0'/2'` (and `84'`, `86'`, and `48'…/1'` for `sh(wsh)`). This matches BIP 48 (script type 2' = P2WSH, 1' = P2SH-P2WSH) and the spec's text.
   - md-codec receives only P⁺ under the convention (`card.rs:403`), and `md1_00` uses the P⁺ descriptor.
3. **TLVs and P⁺.**
   - 0x00, any tag above 0x03, and 0x03 under the convention are all refused (`card.rs:464-475`). md-codec 0.48.4 defines exactly 0x00-0x03 (`tlv.rs:11-19`).
   - P⁺ is rebuilt at `m/499'/coin'/(32r+i)'`: shared when n = 1, divergent when n ≥ 2. "Written out" is refused on the resolved paths, overrides included.
4. **Cross-layer rules.** Each of these matches the spec text:
   - U against the walk;
   - m against n;
   - a rounds seat below n;
   - `/<0;1>/*` (and the override TLV);
   - the `older()` mask `!(0xFFFF | 1<<22)` with a zero value (`tree.rs:224`);
   - `total_bits` on P, then on P⁺;
   - epoch 0 skipping `slot_refusal`;
   - delta and anchor presence per kind;
   - n > 16 under the flag.

   **Timelock mixing on the template only is right.** §4 makes the template rule D. It says a mix a row creates is refused by `create` "(P, §5a)", so deferring member mixing out of decode is what the spec says. The per-path algebra matches rust-miniscript's `combine_threshold` semantics:
   - `and` combines, `or` takes the union, and `andor` = (X ∧ Y) ∪ Z;
   - `thresh` covers every k-subset;
   - taptree leaves and the key path are separate paths.

   md-codec has no `and_n` tag, so nothing falls through.
5. **Refusal order.**
   - E20's order is header → header flags → payload → seats → template (walk, U, mixing) → `resolve` → evaluator → axis and epoch 0. It contains the plan's pinned subsequence: header, U, `resolve`, evaluator.
   - `m6_pay_vec_refusal_order` uses five vectors. Each is refused at step k, and the test proves it also fails at a later step: header before payload, payload before U, U before `resolve`, `resolve` before evaluator, evaluator before the axis. That is a chain of adjacent pairs, which is at least as strong as the plan's single card (n1).
6. **Errata.** E21: see I1. E22 is right. §4 says `upgrade` "only warns *(default)* when two stored `@i` share a resolved origin path", and §5c's same-letter rule is the D rule.

   **The "both fingerprints differ" reading is safe.** `upgrade` gives every seat a fingerprint when it keeps the Fingerprints TLV (§7: it "refuses a seat whose master fingerprint no input gives"), so it never issues a same-letter pair with one entry missing. The reading is untested, though (m1).

   E23 is right.
7. **Deferrals.** The chunked vectors (m2) and the M13b item (I1) are covered below. `mr-m10a-hot-bundle-child-decode` is correctly a blocker: until M10a, decode accepts a card with a child letter on a seat that fails the hot-seat test, which is Kind D.
8. **F-217.** `mint_refusal` (`card.rs:673`) is the only call to `encode_payload` in `src/`. The F-217 (0, 0) card is printed through `split_unadmitted` (4 strings), with the warning.

   **Stock md-codec reads the unadmitted strings.** `m6_pay_vec_f217_decode` shows that stock `chunk::reassemble` reads them back, while stock `chunk::split` refuses the descriptor.
9. **Panic safety.**
   - `card.rs` has no `unwrap` or `expect`. Indexing is guarded: `:128` after the length check, `:178` under `i < bit_len` with private fields, `:432` after `starts_with`, and `:809` after the length check.
   - The casts are bounded (≤ 32, or ≤ 2²⁹ − 1).
   - `path_masks` recursion is bounded by md-codec's `MAX_DECODE_DEPTH = 128`.
   - `thresh` k ≤ 32.
   - The property floors are meaningful: 3,000 cases, ≥ 100 accepted, ≥ half refused, ≥ 12 refusal kinds, ≥ 50 mutated cards that still decode, and ≥ 300/150/150 round-trip classes.
10. **Earlier vectors:** byte-identical (Gates table).
11. **Gates:** all green (Gates table).
12. **Windows:** OK.

## Findings

### Important

**I1. E21 refuses at decode a card that the spec's `upgrade` issues, and its stated reason is false.**
- **Where:**
  - `crates/mr-codec/src/card.rs:448` and `:489-511` (`check_no_legacy_check`);
  - `design/SPEC_ERRATA_mr_v0_1.md:373-390` (E21);
  - `design/FOLLOWUPS.md:108` and `:188-194` (`mr-m13b-legacy-check-normalise`).

**The stated reason is false.** E21 and the FOLLOWUPS resolution say md-codec's "re-serialisation writes the bare form, so a carried `Check(PkK|PkH)` is not P".
- md-codec's decoder keeps `Tag::Check` in the tree (`tree.rs:312`), and `write_node` writes it back verbatim. The unadmitted encoder does not normalise it.
- The committed vector shows this. `m6_pay_vec_legacy_check_refused` is `wsh(or_d(c:pk_k(@0), and_v(v:pk_h(@1), after(1260000))))` with tag 0x0C over 0x0A. It passes the P-equality check (`card.rs:429`) with a 0-bit pad, and it is refused only by the separate `LegacyCheckKey` rule.

So this is a **new decode rule**, not a consequence of "P is canonical".

**Legacy-shape md1 cards exist.** md-codec's own comment (`vendor/md-codec/src/to_miniscript.rs:724-735`) says:
- "the toolkit walker (non-tap context) and pre-v0.30 md-cli cards both emit this `Tag::Check(Tag::PkK/PkH)` wire shape";
- "such cards are already engraved".

**The spec's `upgrade` would carry that shape into an mr1 card.** §7 `upgrade`:
- "The card embeds P, the unadmitted re-serialisation of the decoded md1 payload", which keeps the `Check`;
- it proves member (0, 0) has the "same template id, and the same policy id unless `upgrade` added fingerprints";
- "The template id and the keyless stub are computed over the canonical form, so they are unchanged".

**Failure scenario:**
1. An owner runs `mr upgrade` on a toolkit-made md1 `wsh(or_d(pk(A),and_v(v:pkh(B),after(N))))`.
2. If M13b follows the spec, it embeds the `Check` shape, and every `mr` verb then refuses the owner's own engraved card. That breaks §3's rule that "a decoder never refuses a card that any release of the same version could issue".
3. If M13b follows the new FOLLOWUPS item and normalises instead, the tree bits change. md-codec's `WalletPolicyId` and template id hash the tree bits verbatim (`identity.rs`, `write_node` over `d.tree`), so both ids change.
4. `upgrade`'s own (0, 0) identity check then fails. The mk1 plates minted `--from-md1` from the old card carry stubs of the old id and no longer confirm.
5. The only remaining option is for `upgrade` to refuse such wallets outright, as "fails any §4 admission rule". The errata does not state that consequence.

Because this is a frozen decode rule, it must be settled before v0.1.

**Fix:** take it to the owner as a spec decision, not an interpretation. Either:
- **(a) admit the legacy shape.** Drop `LegacyCheckKey`. The P-equality check already guarantees the carried bits are the unadmitted re-serialisation, and M3's renderer already reads the shape as the bare key. Record that `create` never writes it (`descriptor_from_text` emits bare keys, `descriptor_route.rs:385-398`), so only `upgrade` of an old md1 can; or
- **(b) keep the refusal as a spec change.** Amend §7 `upgrade` to say what happens to legacy-shape md1 wallets (refused, or normalised with a changed template id and policy id and re-minted mk1 plates). Rewrite `mr-m13b-legacy-check-normalise` to match.

In both cases, correct E21's and the FOLLOWUPS resolution's rationale. I recommend (a): it keeps §7's identity guarantees and needs no spec change.

### Minor

**m1. The pinned reading "the same-letter exception needs both fingerprints" is untested.**
- **Where:** `card.rs:830`; errata "Other readings pinned by M6", L489.
- **Failure scenario:** mutating `differ` to `fp(i) != fp(j)` admits a same-letter pair where only one seat has a fingerprint. All tests still pass (probe above). A port could implement either reading and still pass the corpus.
- **Fix:** in `m6_pay_same_letter_paths_refused`, add a case where the Fingerprints TLV covers only one of the two seats, and expect `SameLetterPaths`. Optionally add a vector for it.

**m2. The chunked entry point takes codex32 symbols, but Q11's provisional chunk layout reassembles bytes.**
- **Where:** `card.rs:92-99` and `:705`; FOLLOWUPS `mr-m8-chunked-payload-form` (`design/FOLLOWUPS.md:179-186`).
- `PROVISIONAL_CHUNK_LAYOUT = MdCodecChunkHeader`. md-codec's chunks carry byte slices after a 37-bit header (`chunk.rs:313-337`), so a reassembled combined payload is a whole number of bytes, and generally not a whole number of 5-bit symbols. Its pad is "exactly the padding Q11's layout writes".
- **Failure scenario:** M8, following the FOLLOWUPS text ("call `decode_card_symbols(.., PayloadForm::Chunked, ..)`"), must truncate or extend the reassembled bits to whole symbols. That changes the pad it then checks. Separately, the five M6 chunked vectors carry the single-string (0-4 bit) pad, which a byte-aligned Q11 layout may refuse.
- **Fix:**
  - Amend the FOLLOWUPS item. M8 adds a bit-run entry point (for example `decode_card_bits`, over `header::decode` on bits and `decode_payload_run`) and pins the exact chunked pad.
  - The M6 chunked vectors are regenerated then. They are Q11-tagged, so they may change.
  - Say in the `PayloadForm::Chunked` doc that the symbol form is a stop-gap.

**m3. `encode_card` bypasses the md-codec admission that spec §3 requires `create` to apply, and the M6 source scan would block adding it.**
- **Where:** `card.rs:1018-1041`; `tests/m6_payload.rs:961-1011` (`m6_pay_never_admitting_encoder`); errata L477.
- **Spec §3:** "`create` still mints through the admitting encoder, whose bytes are the same."
- **Failure scenario:** M13a builds `create` on `encode_card` (its doc and `with_convention_paths`'s doc, "what `create` builds before encoding", invite this) and mints an F-217 or F-218 card that md-codec's mint policy would refuse. The scan test also fails any other `src/` function that calls `encode_payload`, so the obvious fix trips M6's test.
- **Fix:**
  - Add a FOLLOWUPS item for M13a: `create` must run md-codec's admission (a public `card::mint_check(&Descriptor) -> Result<(), Error>` wrapping `encode_payload`, allow-listed in the scan) and refuse on it.
  - Add one sentence to `encode_card`'s doc saying it applies no mint policy.

**m4. Process: the code came before the tests, and the vectors' bits have no in-repo oracle.**
- **Where:** `4e11c84` (RED contains the finished implementation and the 48 generated JSONs); `m6_pay_corpus_committed`.
- The implementer disclosed this. Every M6 test failed at RED, and the unit tests use independent constructions. But the vectors' `p_bits`, `p_plus_bits` and `md1_00` fields are checked only against the code that produced them.
- **Failure scenario:** a shared misreading in the corpus builder and the decoder, such as a wrong divergent-bit or depth convention, regenerates consistently and passes the drift gate. My external parser found no such error today.
- **Fix:** point `m6_pay_pplus_rebuild`'s independent bit construction at the committed Q35 vectors, checking `p_bits` → `p_plus_bits` → the md1 data bits from the JSON strings with md-codec's `codex32` unwrap. That makes the vectors' bits checked by something other than their generator. No process change for M6 itself.

### Nit

**n1. Two gaps in the refusal-order test.**
- **Where:** `tests/m6_payload.rs:1883-1890`. Step (2) proves "U fails too" from `unit_walk(&keyless(SORTED3))`, not from the vector's own decoded template.
- No pair pins seats (step 3) against the template (step 4).
- **Fix:** take the walk from the vector's P. Add a pair such as m ≠ n over a template with U ≠ walk.

**n2. The `total_bits` boundary is untested.**
- **Where:** `card.rs:415` and `:422`. The vectors are far over (35,683) or just over for P⁺, so a `>` → `>=` mutation would survive.
- **Fix:** a unit test on a factored `check_total_bits(len)` at 20,480 (accepted) and 20,481 (refused).

**n3. The source scan in `m6_pay_never_admitting_encoder` is textual.**
- **Where:** `tests/m6_payload.rs:971-993`. `use md_codec::encode_payload as e;`, or a call split across lines, would evade it.
- **Fix:** also refuse any `use md_codec::…encode_payload` import or alias outside `card.rs`, or accept this as a best-effort tripwire in its comment.

## Summary

The checklist implements §3 and §4 faithfully:
- P⁺ rebuild;
- the carried bits;
- the pad rules;
- the closed TLV set;
- use-site, `older()`, template timelock mixing, `total_bits` for P and P⁺, and epoch 0 with the `slot_refusal` skip;
- delta and anchor presence;
- the seat, m, n and rounds checks;
- the F-217 unadmitted print;
- an order consistent with the plan.

Four vectors check bit for bit under an independent parser, and all 48 parse to their stated content. 11 of 12 mutations are killed. Every gate is green.

**The one Important finding is E21.** The legacy `Check(pk)` refusal is a new decode rule, justified by a false claim about md-codec's re-serialisation. It conflicts with §7 `upgrade`, which embeds the unadmitted re-serialisation and promises unchanged template and policy ids, for md1 cards md-codec says are already engraved. It needs an owner ruling (recommended: admit) before GREEN.
