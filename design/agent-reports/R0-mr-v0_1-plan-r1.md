Verdict: 0 Critical, 6 Important, 13 Minor, 4 Nit

# R0 r1 — `design/IMPLEMENTATION_PLAN_mr_v0_1.md`

Reviewer: R0 adversarial reviewer (subagent), 2026-09-28.
Inputs: the plan (working tree of `mnemonic-refugium`, branch
`claude/project-thread-o0042a`); the normative spec
`design/SPEC_refugium_mr1.md` at `764aba8` (6280 lines, read via `git show`);
descriptor-mnemonic at `18b4a76` (md-codec 0.48.3, md-cli 0.20.3); BIP-85
text fetched from `bitcoin/bips` master (`bip-0085.mediawiki`).
Spec line numbers below are **at 764aba8** unless marked otherwise.

## What was verified and holds

- **md-codec public surface (plan §1).** Every cited item exists and is public
  (`lib.rs` declares `pub mod` for bch, bch_decode, bitstream, chunk, codex32,
  decode, derive, encode, identity, origin_path, tlv, to_miniscript, varint …):
  `bch.rs:7 GEN_REGULAR`, `bch.rs:63 polymod_run`, `bch.rs:72 hrp_expand`,
  `bch_decode.rs:411 decode_regular_errors(residue_xor_const, len)` (returns
  `None` above 93 symbols or above 4 errors), `encode.rs:198
  encode_payload_unadmitted`, `encode.rs:289-321` grouping helpers,
  `encode.rs:327 encode_md1_string` (calls admitting `encode_payload`),
  `decode.rs:66/73`, `identity.rs:40/76/191`, `derive.rs:92 derive_address`
  (a method inside an impl), `chunk.rs:241 split` (calls `encode_payload`),
  `nums.rs:50 liana_unspendable_xpub`, `to_miniscript.rs:529
  build_liana_internal_key` (private `fn`).
- `tlv.rs`: unknown tags kept in `TlvSection.unknown` (l.38, 284) and
  re-emitted; the reader rolls back ≤ 7 trailing bits as padding and
  `reject_non_zero_pad` (l.324) checks only that they are zero. Plan's claim
  is right, so `mr` must enforce the closed tag set and the 0-4-bit single
  pad itself.
- `compute_md1_encoding_id` (identity.rs:40) already hashes via
  `encode_payload_for_identity` (non-admitting), so an unadmitted `split`
  needs only the payload call swapped.
- md-cli: `mk-codec = "0.5"` from crates.io (Cargo.lock 0.5.0, deps bech32,
  bitcoin, thiserror; no md-codec, so no duplicate md-codec); no ms-codec and
  no bip85 crate in `Cargo.lock`. md-cli has only a `[[bin]]` target (no lib).
- **String layer (external fact 4).** Recomputed independently (Python,
  BIP-93 polymod with md-codec's `GEN_REGULAR` and init `0x23181b3`):
  top-65-bits-of-SHA-256 gives md1 `0x0815c07747a3392e7`, mk1
  `0x1062435f91072fa5c`, mr1 `0x085d21404aee15059`; the four §3 vectors
  reproduce exactly (`mr1qqqqqqqqqqqqqqqq5saqe93dj7z0t` valid;
  `…5e7s2tj8lmj64` md residue over "mr"; `…99yhr8stwnm8h` md residue over
  "md"; `mr1qqpqqqqqqqqqqqqq5saqe93dj7z0t` invalid). The plan's D3/M2
  description of the rule and the drift test is correct.
- **BIP-85 (external fact 4).** `bip-0085.mediawiki` l.117: "The derivation
  path format is: `m/83696968'/39'/{language}'/{words}'/{index}'`", English
  = 0' (l.119), so the plan's `m/83696968'/39'/0'/{12,24}'/i'` is right. The
  BIP publishes test vectors, including BIP39-application vectors at
  `m/83696968'/39'/0'/12'/0'` (l.194, entropy `6250b68daf746d12a24d58b4787a714b`),
  `/18'/0'` and `/24'/0'` (l.207, l.220) from the common master
  `xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb`.
  D5 (hand-rolled, pinned by those vectors) is sound.
- Presets: six (three templates × wsh/-tr, spec L4462-4467); spend-cost
  vectors 68.0 / 57.5 / 104.5 / 108.75 (L4804-4806). Plan matches.

## Important

### I1. The plan's spec line numbers are for the wrong spec revision
The plan header says "§n and Lnnnn below refer to that spec at that head
[764aba8]", but every L-number matches the **parent** `46f3575` (pre-C1/I1
fold, 6137 lines), not `764aba8` (+143 lines). Evidence: plan cites §8 at
L5622 and §6 at L3828-4238; at 764aba8 §8 is L5753 and §6 is L3937-4351
(at 46f3575 they are L5622 and L3828). "§5c L2432-3799" → at 764aba8 §5c is
L2486-3925, so the plan's range excludes the C1 owner-heir `creator:A,H`
vector (L3882-3884) that M9 names. "spec L4375: mr derives per member
itself" → L4375 at 764aba8 is the `--network` anchor text; the Liana rule is
L1794-1822. M6's RED rows "L2028-2032, L2115-2121, L2330-2377" land on the
epoch-less text, the removal rules and the unit-order bullet at 764aba8
(the vectors are at L2080-2085, L2169-2175, L2384-2431). "Card digest …
§3 L1555-1640", "String layer L1484-1554", "P⁺ L1313-1417" likewise all
shifted by ~52 lines. Since the plan tells implementers the L-numbers are
authoritative anchors, every phase would open at the wrong text, and the
C1 content (the reason this head was chosen) is partly outside the cited
ranges. **Fix:** re-anchor all L-numbers to 764aba8 (or cite by section +
quoted phrase, which survives folds), and state which revision the spec's
C1+I1 fold is on (764aba8 is not on this branch; `git log --all` does not
reach it locally, though the object exists).

### I2. D4 (move md-cli's template parser into md-codec) is heavy, not obviously additive, and probably unnecessary
Facts: `parse_template`/`parse_template_ext` (md-cli `parse/template.rs`
l.2785/2826) return `CliError`, and depend on `parse::keys` (885 lines,
`ParsedKey`, `ScriptCtx`, `MAINNET_XPUB_VERSION`), `parse::reuse` (772 lines,
`Disposition`), the `regex` crate and md-cli's error type; `template.rs` is
3,220 lines, with 58 references from elsewhere in md-cli. Moving it means
moving ~4.9k lines, giving md-codec a new error type (md-codec's own
`compose` module states "the codec's error is a pure wire/decode taxonomy
and stays one", so it would need a `TemplateError` like `ComposeError`),
adding `regex` to md-codec (feature-gated), and mapping every error back to
byte-identical md-cli messages under insta snapshots. "Additive" at the
md-codec API level, but the md-cli side is a large refactor whose "no
behaviour change" rests entirely on the snapshot suite.
Alternatives the plan did not weigh:
- md-codec already has `descriptor_route::descriptor_from_text`
  (descriptor_route.rs:117, public), which builds a canonical md1
  `Descriptor` from a multipath descriptor, **recognises
  `UNSPENDABLE(liana)` and NUMS internal keys** (l.534-537,
  `is_liana_unspendable_key`), and self-checks by round trip. `create`
  always has concrete keys (`--keys @j=…` is mandatory in the §7 synopsis,
  L4408-4410) at the convention paths it builds itself, so `create` can
  substitute `[fp/Pr'/coin'/(32r+i)']xpub/<0;1>/*` for each `@j` and call
  it; `mr units <template>` (keyless) can do the same with synthetic keys,
  as md-cli's own `substitute_synthetic` does. The tree building stays in
  md-codec, so nothing forks; only a small lexer lives in mr.
- `compose`/`template_with_origins` is **not** usable: it lowers a
  spend-path list by fixed rules to its own shapes, and cannot parse the
  spec's fixed preset strings (e.g. `or_d(thresh(2,pk,s:pk,s:pk),…)`).
- compose/mod.rs notes the Go port has no template-text parser and decodes
  md1; the mr Go port needs none either, so the drift argument for sharing
  a parser is weaker than D4 states.
**Fix:** make the `descriptor_from_text` route the default (or justify
rejecting it with a measured gap, e.g. a fragment its walker cannot certify
or `KeyWithoutOrigin` for fingerprint-less plates, which mr can avoid by
supplying the origin itself), and if D4 stays, split it out of P0 into its
own descriptor-mnemonic plan (below, M9) with an explicit list of what moves.

### I3. P0 step 2 (`build_liana_internal_key_at`) does not give mr correct member descriptors, and "reusable as is" overstates `to_miniscript`
`build_liana_internal_key(xpub, chain: Option<u32>)` is private, and its
`chain` is an **index into the two hard-coded alternatives** `[0, 1]`
(to_miniscript.rs:529-560), not a chain number; it is reached only through
the public `to_miniscript_descriptor*` entry points (l.59, 90, 319, 336),
which have no parameter for the member's `<c;c+1>`. An additive
`build_liana_internal_key_at(chain_pair)` therefore changes nothing mr can
call unless P0 also adds a public conversion entry that threads the pair
through; otherwise every `-tr` preset member (e, s) ≠ (0, 0) rendered via
md-codec still carries (0, 0)'s internal key — exactly the silent failure
spec L1814-1822 warns of. Also, md-codec's doc comment (l.520-523) says its
SPEC §2 step 6 **mandates** `<0;1>` for the Liana key "in every port,
independent of the wallet's use-site path", so the "fix" must be an
additive mr-facing function, never a behaviour change, and md's FOLLOWUPS
companion should say so. The spec's own route needs no md change: "`mr`
takes the xpub from `liana_unspendable_xpub` and derives `/c/*` and
`/c+1/*` itself" (L1818-1820). **Fix:** either (a) mr builds the internal
key itself from `liana_unspendable_xpub` and substitutes it into the
rust-miniscript `Tr` it gets from md-codec (M6), or (b) P0 adds a public
`to_miniscript_descriptor_for_chains(d, c, network)`; mark the plan's §1
"`to_miniscript.rs` conversions … reusable as is" with this exception, and
keep the "independent derivation" check of the `<64;65>` vector in mr's own
tests.

### I4. Phase ordering: decode rules and kits depend on later phases
- **M4/M5 need M6's unit walk.** The row decode rules (§4 L1737-1760:
  operation on a missing target, `off` on the root unit, add-wait on a
  `sortedmulti` unit, only-keep on a script-less root unit, to-wait on a
  mixed-kind unit) and "U differs from the walk's unit count" (§3 L1082-1086)
  and "a member of epoch 0 invalid" (§4 L1763-1765) all need the §5a unit
  walk and row evaluation, which the plan places in M6 and calls "pure and
  ungated, can run beside M3-M5". They must precede M4's and M5's decode-rule
  rows, or those rows cannot go GREEN.
- **M3's bundle-list rules need the payload and the hot-seat test.** "A
  child entry whose child letter is a seat's letter when that seat does not
  pass the hot-seat test" (§3 L1231-1236) needs the decoded md1 tree (M5)
  and the hot-seat test (M9); M3 lists "bundle … child rules" as
  header-only.
- **M9 kits need M10.** The heir-kit refusal ("an heir whose kit spends
  today", §5c L2742-2759) uses §6's open-test threshold at the first
  receivable epoch, and the hot-seat "open at every slot" warning (L3279-3285)
  likewise; M10 comes after M9. The plan's own C1/hot-seat vectors
  (`bob=heir:H,A` refused) cannot pass in M9.
- The milestone table gates M6 on "nothing" while M6's body uses P0's
  unadmitted string and Liana function.
**Fix:** reorder to M2 → M6 (walk + evaluator) → M3/M4 → M5 → M10 → M9, or
move every cross-layer decode rule into one "decode checklist" phase after
M6/M9, and fix the table's gates.

### I5. Pr is a provisional constant too, and D6 does not tag it
Every P⁺, (0, 0) md1 card and policy id, member descriptor, address, mk1
plate path and regtest result depends on Pr through `m/Pr'/coin'/(32r+i)'`
(§3 L1366-1375; "Pr is frozen per version", §9 Q35 L6128-6131). D6 tags
only Q1 and Q11, and the Release row gates on "Q1 + Q11 closed, all
provisional tags gone", so v0.1.0 would ship a corpus the plan calls final
(and the Go port's contract) while every derivation vector still sits on a
placeholder Pr. **Fix:** tag Pr-dependent vectors `"provisional": ["Q35"]`,
state that v0.1.0 ships them provisional (or gate the corpus-final claim on
Q35), state the placeholder's value and its effect on size figures (the
spec's "Pr below 512" costs, L1400-1402), and say what `--network` defaults
to given D7 (spec: mainnet by default, L4365; D7 then refuses `create`
unless the user passes a test network, which the plan should state).

### I6. No verb × flag × rule traceability; several spec'd surfaces are unassigned
The plan's phases are summaries, and the spec is 6,280 lines of numbered
rules. There is no inventory derived from the §7 synopses (L4408-4430,
L4807-4820, L4882, L4949-4955, L4992-4998, L5021-5022, L5044, L5053-5056)
and no gate that fails when a flag has no test (md-cli's manual uses a
`flag-coverage` lint for exactly this). Unassigned or unnamed in any phase:
`--compromised` on `member`/`address` (refusal texts L4973-4980, L5013-5017;
M11 omits it); `--keys-file`; `--change`; `export --card`, `--epochs a..b`,
`--exhaustive`, `--horizon`, `--child` (with its checks, L5074-5080);
`--word1`, `--accept-typed-letter`, `--accept-unconfirmed-seeds`,
`--same-seed`, `--hot-cold-seed`, `--sibling-keys`,
`--no-other-cards-on-these-paths`, `--accept-stub-mismatch`,
`--accept-clamped`, `--small-delta`, `--epochs`/anchor-only cards; §4's
heir-side mk1 seating rule (set-aside plates, fingerprint step, 33-byte
canonical order, L1851-1880) and the `md … --seat` directives (L1929-1934);
the typed→stored `@j` translation and role table (L1824-1838); the same-seed
guardrail (L3170-3200); the §3 F-217 decode vector (L1357-1361); the
wrong-network set-aside message (L4370-4373); §6's template-`older()`
warning, "upgrade and old md1 copies" and "Δ as a duration" bullets.
**Fix:** add a traceability table (spec section/rule → phase → RED row
prefix) and a test that every flag in the §7 synopses has at least one
`cmd_<verb>` row.

## Minor

- **M1. Exit codes.** M1 says "exit codes from §7 (0, 2, 5)", but the spec
  defines exit codes only for `mr repair` (L1583-1584). Every other verb's
  codes are the plan's choice and must be marked *default* (and pinned for
  the Go port).
- **M2. "separators stripped".** Not in the spec's string layer (L1541-1561
  says nothing about display separators); accepting hyphenated input is a
  port-visible choice. Mark it *default* or drop it.
- **M3. P0 step 1 over-scoped.** An unadmitted single string already exists
  as `codex32::wrap_payload(encode_payload_unadmitted(d))` (both public;
  `encode_md1_string` is exactly that with the admitting encoder, encode.rs:327-330),
  and spec L1347 names that route. Only `chunk::split` needs an unadmitted
  twin (swap its l.246 `encode_payload`; the id at l.249 is already
  unadmitted).
- **M4. `--try-seatings ≤ 24`.** The bound is K! with K = 4 by default
  (L5206), and `--try-seatings [K]` raises it (L5056); the plan's fixed 24
  misstates it, and the bound also covers letter-collision and
  seed/plate-disagreement seatings (L3110, L3163).
- **M5. M5 omissions.** The carried-bits rule also clears the md1 header's
  divergent bit (L1308-1310); "a rounds seat not below n", checked after the
  payload (L1437-1438), is in no phase.
- **M6. Digest vectors depend on Q1.** M7 calls the digest "frozen", but its
  RED rows (Lh ≡ 1 mod 5; Lh + total_bits ≡ 0 mod 8) depend on the Q1
  header layout, so they must carry the Q1 provisional tag.
- **M7. D6 "one-module change".** Q11 leaves "the rest of a row's layout"
  open (L5850-5856); a different field order is a parser change, not a
  constant. Say so.
- **M8. D2 vendoring.** Git sources carry no registry checksum; md-cli's own
  Cargo.toml comment (F-354) says `vendor-freshness.sh` must hand-ground every
  git source. mr has two (md-codec and the miniscript patch); the M1 vendor
  job must ground both.
- **M9. P0 process.** A descriptor-mnemonic change goes through that repo's
  process (CLAUDE.md: plan in its `design/IMPLEMENTATION_PLAN_*`, R0,
  mandatory whole-diff review, FOLLOWUPS companions citing each other). P0
  should be its own plan there, cited here. Also, a minor bump churns the
  vector corpus SHA (`GENERATOR_FAMILY` embeds MAJOR.MINOR,
  RELEASE_PROCESS.md l.55-57), and md-cli pins `md-codec = "=0.48.3"`, so
  md-cli must be released too. An additive release could be 0.48.4.
- **M10. Q20 can be closed by recon now.** Confirming the ms1 framing
  (§1a L856-867) needs only reading ms-codec's source, not the owner; D8
  can close it before M9 instead of deferring ms1 input.
- **M11. C1 details.** M9 omits that the hot seat's seed counts as its
  parent's for placement (L2782-2786), the creator kit note ("give that
  seat's extra plate … to `--keys`", L2796-2797) and the changed §4 print
  "your kit gains no mk1 plate: … and replace every extra plate"
  (L1970-1978). The vectors would catch the first; the prints need golden
  rows.
- **M12. I1 outside M14.** The I1 ruling is also printed text (the
  migrate-on-spend advice of `member --for-spend`, L5716-5717; §7a steps
  L5477-5494). Add golden rows in M11, not only the M14 regtest.
- **M13. Toolkit manual.** "Out of v0.1" contradicts "written alongside
  M11-M13 per the manual-mirror rule". Pick one.

## Nit

- **N1.** "§8 L5622 says so verbatim": §8 (L5753-5758) says only "new repo …
  depending on md-codec"; the mr-codec/mr-cli split is the plan's choice.
- **N2.** `mr vectors --out DIR` is a verb the spec does not define. Fine as
  a developer verb, but hide it or document it, since the manual's
  flag-coverage lint would otherwise flag it.
- **N3.** `decode_regular_errors` returns positions in its own indexing;
  M2 should pin the mapping to "0-indexed after `mr1`" (L1576-1580) with the
  position-2 vector, which the plan does list.
- **N4.** §1's "`derive.rs:92 derive_address`" is a method inside an impl,
  not a free function.

## Answers to the brief

1. **Coverage:** wire format, decode rules, derivation, guardrails, kits,
   C1 and I1 are all touched, but not traceably (I6); ordering prevents
   several decode rules and kit rules from closing in their phase (I4).
2. **md-codec claims:** the file:line facts are correct. D3 is sound. D4 is
   feasible but costly and probably unnecessary: `descriptor_from_text` plus
   synthetic or real keys covers `create` and `units` (I2). P0 is additive at
   md-codec's API level, but the Liana piece does not reach mr's call path
   (I3), and the D4 move risks md-cli behaviour.
3. **Ordering and gates:** Q1/Q11 are identified correctly, and D6 is sound
   in principle, but Pr (Q35) is a third provisional input (I5) and M3-M5/M9
   depend on later phases (I4).
4. **External facts:** the BIP-85 path and vectors and the BCH residue rule,
   constants and vectors all verified against the source text and by
   recomputation.
5. **Contradictions with the spec:** the stale revision anchors (I1); the
   `--try-seatings` bound (M4); exit codes and separators the spec does not
   define (M1, M2). No normative contradiction in wire semantics was found.
