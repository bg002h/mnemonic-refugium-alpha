Verdict: NOT GREEN. 0 Critical, 3 Important, 7 Minor, 4 Nit

# Whole-diff review: mr M3 (unit walk, member evaluator, D4 lexer, D11 render_member)

- Scope: `git diff 75bbacd..m3-eval` in `/home/claude/wt/mr-m3`. Three commits: `ea16edd` deps/vendor, `325b213` RED, `1a1aba2` GREEN. Outside vendor/ and the vector JSON, 18 files changed, +7008. vendor/ gained 841 files: proptest 1.11.0, rand 0.9.5, rand_chacha, rand_core, rand_xorshift, ppv-lite86, zerocopy(-derive) 0.8.59, regex-syntax 0.8.11, num-traits, autocfg, bitflags and unarray.
- Measured against: plan §0 D4 and D11, §1, the M3 section and fold maps §7-§12; the 61 `| M3 |` TRACE rows; spec `design/SPEC_refugium_mr1.md` at `a3897e5` (§4 L2074-L2100, §5 L2288-L2390, §5a L2392-L2726, §7 presets L4940-L4960, r34 M-2 L3355-L3375).
- External sources, fetched today from upstream master or develop:
  - bip-0341 and bip-0388 from `bitcoin/bips`.
  - Liana `liana/src/descriptors/analysis.rs` (`unspendable_internal_xpub`, L404-L458).
  - Ledger `app-bitcoin-new` `src/handler/register_wallet.c` (L127-L168) and `src/crypto.h` (`serialized_extended_pubkey_t`).
  - BitBox02 `src/rust/bitbox02-rust/src/hww/api/bitcoin/policies.rs` (`is_our_key` L70-L90, `taproot_is_unspendable_internal_key` L656-L715, the "at least one key is ours" check L397).
  - rust-miniscript at the pinned `ff4732e` from vendor/ (`types/correctness.rs` `cast_dupif`).
  - I could not reach Coldcard, Jade or Keystone sources, so this review makes no claims about them.

## Gates (run in the worktree, `CARGO_TARGET_DIR` inside it, target/ deleted afterwards)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` (one capture, then grepped) | EXIT 0. 114 passed, 2 ignored (M1 flag-coverage and the M2 4.1M sweep, both pre-existing). m3_eval 41, m3_walk 10, m3_render 10, m3_props 1 |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | 0 |
| `cargo fmt --check` | 0 |
| `RUSTDOCFLAGS=-D warnings cargo doc --locked --no-deps` | 0 |
| `ci/repro/vendor-freshness.sh` | OK. md-codec 433 files and miniscript 98 files grounded |
| The 61 M3 TRACE names against the `fn` names in `tests/*.rs` and against the tests that ran | exact match, 61/61, plus the extra `m3_prop_preset_members_sane_and_never_add` |
| RED genuine | I rebuilt `325b213` in a scratch worktree (since removed). m3_eval 0/41, m3_walk 0/10, m3_render 0/10, m3_props 0/1. Every test fails at runtime on a `todo!` stub (`template.rs:93`), not at compile time. RED→GREEN test diff, compared token by token: reformatting plus one strengthening (`m3_eval_vec_time_epochs_0_11` now asserts `e.deadline(Time, 12)` rather than a constant). No assertion was weakened |
| Deps | One `miniscript` entry in Cargo.lock: `git+…rust-miniscript?rev=ff4732e…`, identical to descriptor-mnemonic's Cargo.lock L534, via the workspace `[patch.crates-io]`. proptest is dev-only, with `default-features = false` and `std` (no fork or timeout). Its MSRV is 1.85, the same as the workspace (rustc 1.85.0 here). Every new crate's MSRV is ≤ 1.85. Build scripts: `num-traits` (autocfg probe) and `zerocopy` (rustc version probe) only. Neither uses the network |

## External facts verified

- **BIP-341 H.** The bip-0341 text reads `lift_x(0x50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0)`. That matches `tree.rs` `NUMS_X_ONLY_HEX`, md-codec `nums.rs`, the test constant `BIP341_H` (prefix `02`, even y from lift_x), and the NUMS bytes in Liana and in BitBox02.
- **Liana's key.** Liana `unspendable_internal_xpub` hashes the pubkey part of every tap-tree key in `tap_tree().iter()` / `iter_pk()` order, per occurrence, into the chain code. It sets `public_key = NUMS`, `depth 0`, `parent_fingerprint 0`, `child 0`, `origin: None`, and derives along `<0;1>/*`. md-codec `liana_unspendable_xpub` and mr's `template_liana_xpub` match this: they use the account-xpub pubkeys from the Pubkeys TLV in md1 pre-order.
  - The per-member derivation `/c+alt/*` on that xpub is spec §4's rule. Liana itself only ever uses `<0;1>`, and the spec says so.
  - BitBox02's `taproot_is_unspendable_internal_key` requires depth 0, parent fingerprint 0, child 0, the NUMS point, and a chain code equal to sha256 of the member policy's leaf pubkeys. So the "provably unspendable" label appears only on members that keep every leaf, as the spec states.
- **Independence of the address checks.** Addresses are cross-checked by code that does not run through the code under test:
  - `independent_liana` builds the xpub by hand from BIP-341 H and sha256.
  - `child_hex` does the BIP-32 CKDpub by hand.
  - `independent_owner_heir_tr_address` hands concrete derived pubkeys to rust-miniscript's `tr()` and takes the address from there.
  - None of these touch md-codec's conversion or mr's key substitution. They share only rust-miniscript's taproot tweak and the `synthetic_key` inputs, which is acceptable.
  - Checked this way: (0,0) and `<64;65>` at indices 0, 1, 7 and 1000; c ≥ 2 at (0,1), (2,1) and (4,0) with receive and change at indices 0 and 3; and the leaf-removed member at `<4;5>`.
- **BIP-388 placeholder order.** bip-0388 L199 says "`@i` never appears for the first time before an occurrence of `@j` for some `j < i`". The Liana key is the first key expression in `tr(…)`, so putting it at `@0` and shifting the card keys up by one is the ordering BIP-388 requires (item 7: correct). Its key information entry being a bare xpub with no origin is allowed by BIP-388, Ledger (it is classified `PUBKEY_TYPE_UNSPENDABLE` by its NUMS pubkey) and BitBox02 (empty root fingerprint).

## Property-test instrumentation (item 8)

I ran a temporary copy of the property with the same strategy and presets, plus counters, for 20,000 cases. The file was removed afterwards and the tree is clean.

- Refused by `Evaluator::new`: 12,262 (61%). Most were operations on a missing target: set-wait with no `older()`, shift or to-wait with no `after()`, `open` on a lockless unit, and every add-deadline-time.
- `member()` errors: 0. Invalid members: 0.
- **Exercised: 7,738 (38.7%). Non-identity rows exercised: 6,471 (32.4%). Insane members: 0.**
- By preset, exercised: owner-heir 42%, owner-heir-tr 44%, 2of3-heir 42%, 2of3-heir-tr 45%, 3of5-2heirs 32%, 3of5-2heirs-tr 30%.

At 512 cases that is about 165 non-trivial members per run, so the property is **not vacuous**. It is narrower than it looks, though:

- add-deadline-time never passes, because axis `H` has no time delta.
- The `!m.valid` early return is never taken.
- The presets never produce the two shapes the spec says the row check refuses.

See Minor m6.

## Deviations 1-9: rulings

1. **Removal inside an `or_d` X, height/time mixing from add-deadline, key-path-only `tr(NUMS|liana)`.** Deferring these refusals is acceptable. The plan and TRACE assign them to later phases:
   - `m9_guard_rowcheck_valid_members` (L2584), `m9_guard_row_creates_mix` (L2070) and `m9_guard_rowcheck_nums_keypath_no_path` (L2591).
   - Recovery skipping is `m11_cli_rowcheck_fail_skip_named`.
   - The evaluator doc says so (`eval.rs:12-15`).

   Nothing in M3 is a verb, but `render_member` does emit an address for such members without error; see I3 and m4. The corpus marks the two insane members through `type_error` / `sanity_error`, but also writes `"valid": true` on them (m5).
2. **`c:andor(pk,pk_k,pk_k)` refused at parse.** Correct as a fact: md1 always Check-wraps a key and `descriptor_route.rs:374` refuses a bare `pk_k`, so the spec's vector (§5a L2690) cannot be carried by md1 at all. This is a spec erratum and it is not recorded anywhere (m7).
3. **A1/N1 units.** Correct. `or_i` is a split, so the walk can only make its children units.
   - A1's unit is `j:and_v(v:pk(A),after(900000))`: e, not u.
   - N1's unit is `dv:after(900000)`: rust-miniscript `cast_dupif` sets `unit: false` in every context at `ff4732e`, so it is e and not u. Both take the and_v form, as the spec says.
   - The spec's phrase "the unit `or_i(…)`" is loose wording (m7).
4. **"c:" position uses `pkh`.** Acceptable. In md1 a `c:` can only be `pk` (c:pk_k) or `pkh` (c:pk_h), since a bare K fragment is not carriable. `pkh` is B, u, e and takes the and_n form. The `v:c:` case descends through `v:` and stops at `c:`, which is correct.
5. **Descent through `n:`/`v:` for an andor Y.** Correct. The spec lists the pair under the and_v form and says "Only in the and_v form does the insertion point then descend".
6. **Parent fingerprint 0 in xpub strings.** The spec does not say what xpub string a member descriptor must carry. §5c r34 M-2 (L3366) acknowledges that the TLV carries only the key and chain code, and md-codec fills parent fp = 0 on purpose (`to_miniscript.rs:194`). For Core descriptors and addresses this is harmless. **For BIP-388 policies it breaks registration on Ledger and BitBox02** (I1).
7. **Liana key at `@0` in the policy.** Correct (see above).
8. **Property test.** Not vacuous; numbers above; narrower than claimed (m6).
9. **Defaults.** Acceptable, with these exceptions:
   - Op/Row text `name[:±arg]` and error texts are fine.
   - Synthetic keys `[j+1;32]` at `m/Pr'/coin'/j'` stay distinct even when `j as u8` wraps, because `j'` is in the path. But `@j` with j ≥ 2³¹ panics (m2).
   - The lexer accepting `@j`, `@j/**` and `@j/<0;1>/*`, and refusing other use sites, leading zeros and `#`, is fine.

## Findings

### Critical

None.

### Important

**I1: BIP-388 key information carries parent fingerprint 0, so Ledger and BitBox02 cannot recognise their own key and refuse to register the policy.** `crates/mr-codec/src/render.rs:398-448` (`key_info`, `parent_fingerprint: Fingerprint::default()` at L426).

- **What the signers check:**
  - Ledger `register_wallet.c` L151 decides whether a key is internal with `memcmp(&key_info.ext_pubkey, &pubkey_derived, sizeof(pubkey_derived))`. `serialized_extended_pubkey_t` (`crypto.h`) includes `depth`, `parent_fingerprint[4]` and `child_number`. With zero internal keys it refuses with `EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY` (L158-L163).
  - BitBox02 `is_our_key` (L70-L90) compares `Xpub::serialize(None)`, which includes the parent fingerprint, and requires at least one of our keys (L397).
- **Failure scenario:** the heir runs `member --as policy` (M11, built on this function) for any account key at depth ≥ 1. That key's real parent fingerprint is never 0. The heir registers the policy on a Ledger or BitBox02 that holds one of the keys, and registration is refused: the device finds no key of its own. The spec claims the opposite (§7 presets L4948-L4951: "so Ledger and BitBox02 can register the `-tr` members").
- **The limitation behind it:** the card alone cannot supply the parent fingerprint. It needs the parent pubkey, which md1 does not carry. The seated key from a seed or an mk1 plate does have it.
- **Suggested fix:** do one of the following.
  - (a) Let `bip388_policy` (and optionally `render_member`) take the seated full `Xpub` per card `@i` (seating (a0) confirms key and chain code against the TLV), and fall back to the TLV form only for an unseated key, with a printed warning that a signer will not recognise that key as its own.
  - (b) If this belongs to M10a/M11, add a tracked FOLLOWUP and a TRACE row there (for example `m11_member_policy_signer_exact_xpubs`: each key info string equals the serialised xpub the seed derives at that path, parent fingerprint included). Mark D11 and the policy doc comment as provisional until then. Either way, pin the Ledger and BitBox02 comparison in the test comment.

**I2: `bip388_policy` ignores the OriginPathOverrides TLV, so the policy's key origin (and the xpub's depth and child) disagree with the member's own descriptor.** `crates/mr-codec/src/render.rs:405-409`: `key_info` reads only `d.path_decl.paths`.

- **Why it applies:** spec §3 L1608-L1614 admits OriginPathOverrides (0x03) on any card without the path-convention flag. md-codec applies it (`canonicalize.rs:450` `expand_per_at_n`), and `renumber_member` even remaps it (L270-L278).
- **Confirmed with a scratch probe (since removed).** An `@1` override to `84'/1'/7'` gives:
  - `render_member`: `pk([8dfc9b34/84'/1'/7']tpubDC2Q…RaYyo/0/*)`
  - `bip388_policy` key: `[8dfc9b34/499'/1'/1']tpubDC2Q…Teoovw`. The origin is wrong, and so are the xpub string's depth and child number.
- **Failure scenario:** a signer registering this policy looks the key up at the wrong path. It fails to find it as internal, or it signs PSBTs with the wrong bip32 derivation. The descriptor route and the policy route of the same member also differ, which contradicts D11's "addresses, descriptors, policies and export objects are all derived from that result".
- **Suggested fix:** build the key information vector from md-codec's `expand_per_at_n(&d)`, which is what the descriptor route uses, or apply the override lookup the same way. Better still, derive the key strings from `render_member`'s `DescriptorPublicKey`s so that the two routes cannot drift. Add a test with an override.

**I3: `render_member` (the single route per D11) renders an invalid member without error, and the member's md1 tree can flip a lock's kind.**

- **Where:** `crates/mr-codec/src/render.rs:132-194`, which never reads `member.valid`, and `crates/mr-codec/src/tree.rs:277-280` (`to_md1` writes an out-of-range value as-is, or saturates to `u32::MAX`).
- **Confirmed with a scratch probe.** Template `after(499990000)` with a height and a time delta; member (1, 0) has `valid == false`. `render_member` returned `wsh(or_d(pk(…/2/*),and_v(v:pk(…/2/*),after(500042560))))` and address `tb1qasdgq6…87085` with no error.
- **Failure scenario:** consensus reads `after(500042560)` as a Unix time in 1985. The heir path of a member that should not exist becomes spendable at once. This is exactly the "kind comes from the lock, never from the number" hazard of §5a (L2446), reintroduced at the rendering boundary.
- **Why it matters that this function has no guard:** the spec says recovery verbs skip an invalid member and hand-out verbs refuse it (§5 L2329; M11 row). Plan D11 makes `render_member` the one route every verb takes, so it is where a guard costs three lines and cannot be forgotten. `bip388_policy` and `member_md1` have the same gap.
- **Suggested fix:** return a new `Error::InvalidMember { epoch, slot }` from `render_member`, `bip388_policy` and `member_md1` when `!member.valid`. Have `to_md1` refuse (rather than write or saturate) a value outside its kind's range. Add a TRACE-named test that an invalid member cannot be rendered.

### Minor

**m1: Evaluator panics on a zero delta.** `crates/mr-codec/src/eval.rs:538`: `((target - a) + d - 1) / d` divides by zero when `delta_height` or `delta_time` is `Some(0)`. Confirmed by a probe: it panics inside `first_receivable_epoch`. M4's decoder refuses delta 0 (`m4_hdr_delta_zero_refused`), but `EpochAxis` is a public input and `Evaluator::from_walk` (L312) accepts it. **Fix:** refuse a zero delta in `from_walk` (reuse the M4 error).

**m2: Lexer panics on a placeholder `@j` with j ≥ 2³¹.** `crates/mr-codec/src/template.rs:88-93, 115`: the lexer accepts any j that fits in u32, then `synthetic_key` hits `from_hardened_idx(j).expect("j < 2^31")`. Confirmed: `wsh(pk(@2147483648))` panics. The input is user text (keyless `units <template>`, M11). **Fix:** refuse j above some bound in `lex` (the md1 key count caps it far lower anyway), with a `PlaceholderSyntax` error.

**m3: The source-scan guard covers only mr-codec's own `src/`.** `crates/mr-codec/tests/m3_render.rs:223-257`.
- It is robust against aliases and re-exports: any `use …to_miniscript_descriptor… as x`, any `md_codec::to_miniscript_descriptor*` crate-root re-export and any `derive_address(es)` contains the scanned substring.
- It does not scan `crates/mr-cli/src`, which is where M11-M13 verbs will live. A verb there calling `md_codec::to_miniscript_descriptor_with_network` or `Descriptor::derive_address` directly would pass the gate.
- It filters only `//` line comments (a `/* */` block would be a false positive, which is harmless).
- **Fix:** walk `crates/*/src` recursively from the workspace root, and allow the call only inside `render.rs`'s `render_member`.

**m4: A key-path-only `tr()` with an unspendable internal key renders to an address.** `crates/mr-codec/src/eval.rs` `apply_removals` / `prune_taptree` returns the shape, and `render_member` renders it: a probe gave `tr(tpubD6NzVbkrYhZ4XHbvJqruczt3iSPYVEdEcNiJAvnTjiGAFTH1wqpKQQdzAqdEabCoe4kgDD9LUtgVAnYRVgBBduMyp5EREAdDNEPAxaVaAhv/2/*)` and a `tb1p…` address. Funds sent there are burned. The refusal is correctly tracked in M9 (`m9_guard_rowcheck_nums_keypath_no_path`), and scanning such a member is harmless. But a hand-out through the single route should not be able to produce it. **Fix:** refuse in `render_member` when the member is `tr(NUMS|UNSPENDABLE(liana))` with no tree, or at least document it on the function and add an M11 hand-out TRACE row that asserts the refusal.

**m5: The corpus's `"valid"` field is ambiguous for the Go port.** In `corpus_m3.rs` and the vectors, `"valid": true` means "every absolute lock is in range" (`Member::valid`). It appears on members that the spec's row check refuses:
- `m3_walk_vec_remove_in_or_d_x` `[keep off keep]` carries a `type_error`;
- `m3_walk_vec_add_deadline_mixing` carries a `sanity_error`;
- `m3_walk_vec_scriptless_tr` `[keep]` is an all-keep row on a script-less root, which the spec refuses (L2415).

The spec asks the vectors for "per-row member script, or the expected refusal" (L2679), and a port reading `valid` would accept these. **Fix:** rename the field `locks_in_range`, and add a `row_check` field (`"pass"`, or `"refused (M9): …"` / `"refused (M5): …"`) so each vector states the spec's verdict explicitly.

**m6: The property test is narrower than its doc claims.** `crates/mr-codec/tests/m3_props.rs:66-114`.
- Measured: 38.7% of cases are exercised and 32.4% are non-identity, which is fine.
- add-deadline-time is never accepted, because `H` has no time delta.
- The invalid-member path is never reached.
- Refused rows are silently skipped, so a regression that starts refusing everything would still pass.

**Fix:** use an axis with both deltas and anchors (and `e` up to where time locks leave their range). Assert a minimum accepted fraction or count per run, for example with `prop_assume!` plus a `ProptestConfig::max_global_rejects` bound, or a counter checked after the run.

**m7: Spec errata and interpretations are not recorded anywhere.** The diff does not touch `design/`. Items 1-3 and 6 (the spec's unencodable `c:andor(pk(A),pk_k(B),pk_k(C))` vector, the "unit `or_i(…)`" wording for A1/N1, and the parent-fingerprint limit) live only in the implementer's report. **Fix:** add FOLLOWUPS entries, or spec-erratum notes against PR #1, so that the spec owner and the Go port see them.

### Nit

- **n1:** `crates/mr-codec/src/eval.rs:1116`. The andor survivor rule uses `type_of(&c[1], ctx).map(|t| t.b).unwrap_or(false)`, which swallows a typing error and silently picks `and_v(v:X,Y)`. mr's renderer writes the legacy `Tag::Check(Tag::PkK)` wire shape (which md-codec's decoder accepts, `to_miniscript.rs:724-742`) as `c:pk(…)`, which does not type-check. So an andor whose Y has that shape would take the wrong rewrite. Propagate the error, and have the renderer collapse `Check(PkK|PkH)` the way md-codec does, unless M6 refuses that wire shape (then say so).
- **n2:** `Evaluator::deadline` (`eval.rs:419-423`) is public and computes `(e as i64) * d` unchecked. An `e` above 2⁶³ or so wraps, or overflows in debug. Clamp to the index limit, or use `checked_mul`.
- **n3:** `Op::from_str` (`eval.rs`) accepts leading zeros and `+0` (`shift:007`, `to-deadline:+0`). That is harmless in memory, but if M11 exposes this syntax, pin or refuse it for the port.
- **n4:** `Keys::Given` with the same key under two typed `@j` would let md-codec merge them into one placeholder. `typed_to_stored` then maps both to it, silently. Refuse duplicate given keys in the lexer; BIP-388 requires distinct keys, and `m10a_seat_duplicate_keys_refused` catches it only later.

## What was checked and found right

- **The walk.** Splits are `or_b/c/d/i` and `andor` (pair and Z). Every TapTree is flattened, and a one-leaf tree is a split. Conjunctions and wrappers are descended; `thresh` and multi are opaque. Lock ownership is exact (tested). Order is pre-order with the root unit last. The root-unit cases and the 16-unit cap match §5a.
- **Evaluation.**
  - Ops are applied in unit order; `off` runs last, innermost first, on the rewritten tree, with post-order splits and the constant `0` counted as removed.
  - The cascade goes to the nearest enclosing alternative, pair or leaf.
  - The removal table covers `or_b` wrapper drop, `or_c` `v:X`, andor B-Y versus `and_v`, and tap sibling move-up.
  - The add-wait and add-deadline rewrites follow the or_d-X / or_c-X / B-u-e and_n / and_v order, descend only through `n:`/`v:`, and treat `or_b`'s second child below `a:`/`s:`.
  - `e` maps to rust-miniscript `Dissat::Unique`.
  - Step 2 values use i64 with the kind taken from the lock. Step 3 clamps at the minimum. Validity is per member and per kind. E_s and the first receivable epoch agree with a brute-force check. The index limit ⌊2²⁸/S⌋−1 gives chain `<536870910;536870911>`, which md-codec encodes, and it refuses 2²⁹.
- **D4.** A repeated `@j` is refused. The Liana xpub is computed from the given keys and verified by md-codec's round trip. The marker position is checked structurally.
- **D11.** md-codec's conversion is called exactly once, inside `render_member`. The internal key is replaced by the template-as-written xpub derived at `/c+alt/*`. `member --as md1` is refused for Liana members other than (0, 0). Dropped-key renumbering and the printed map are correct, and the TLVs are remapped.
- **Untrusted card input.** md-codec's decoder fixes the arity per tag (`tree.rs:311-330`), so the indexing and `expect`s in the walk, evaluator and renderer rest on invariants the decoder or `check_op` establish. The panics I found (m1, m2) come from a public-API or user-text input, not from card bytes.
