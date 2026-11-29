Verdict: NOT GREEN. 0 Critical, 1 Important, 3 Minor, 3 Nit

# Whole-diff review r2: the fold of the mr M3 review

- **Scope:**
  - The fold itself: `git diff 1a1aba2..m3-eval` in `/home/claude/wt/mr-m3`. That is `8e1939c` (RED), `7296570` (GREEN) and `60db05f` (docs). 88 files, +2395/-456.
  - The whole M3 diff `75bbacd..m3-eval`, re-checked for anything the fold broke.
- **The first review:** `design/agent-reports/whole-diff-mr-M3.md`, 0C/3I/7M/4N.
- **Measured against:**
  - plan §13, M9, M10a and M11;
  - the TRACE block "Added by the M3 whole-diff review fold";
  - the spec at `a3897e5`, extracted with `git show`;
  - `design/SPEC_ERRATA_mr_v0_1.md`.
- **External sources, fetched today:**
  - `bitcoin/bips` master: bip-0032 and bip-0388.
  - LedgerHQ `app-bitcoin-new` develop: `src/handler/register_wallet.c` L127-L163.
  - BitBoxSwiss `bitbox02-firmware` master: `policies.rs` `is_our_key` L70-L90.
  - md-codec at the pinned rev, from vendor/: `canonicalize.rs` `expand_per_at_n` L434-L494; `to_miniscript.rs` L160-L200 and L722-L742; `descriptor_route.rs` L366-L398.
  - rust-miniscript `ff4732e`, from vendor/: `types/correctness.rs` `cast_dupif` L223-L234.

## Gates

I ran every gate myself in the worktree with `target/` inside it. `target/`, the probe file and a scratch RED worktree (under `/home/claude/wt`) were deleted afterwards, and `git status` is clean.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` (one capture, then grepped) | EXIT 0. 128 passed, 0 failed, 2 ignored (M1 flag-coverage and the M2 4.1M sweep, both pre-existing). m3_fold 14, m3_eval 41, m3_render 10, m3_walk 10, m3_props 1 |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | 0 |
| `cargo fmt --check` | 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | 0 |
| `ci/repro/vendor-freshness.sh` | OK. md-codec 433 files and miniscript 98 files grounded |
| TRACE M3 rows by exact name | 76 rows, 76 distinct names, 76/76 ran and passed. There are no M3 test functions without a row. Counts check: M3 = D1 + P9 + V11 + A55 = 76; M11 181 (V 9); total 1,121 |
| RED genuine | Built `8e1939c` in a scratch worktree. m3_fold failed 14/14, and m3_props failed (the floor assertion at L201). The m3_render source scan passes on RED because its strengthening is in the test itself. Checked separately: I planted `crates/mr-cli/src/verbs/plant.rs` calling `to_miniscript_descriptor_with_network` on GREEN and the scan failed on it. Between RED and GREEN, `m3_props` gained a wider strategy (add-deadline-time weight 3 and half the epochs in 0..12) and a count print. That strengthens the test; nothing was weakened |
| Property floors, 40 runs | minima: exercised 175/514 (34%, floor 20%), non-identity 147 (floor 10%), add-deadline-time 19 (floor 5), invalid 11 (floor 1). The RNG is unseeded, but the margins make a flake implausible |

## Each first-review finding

| Finding | Fixed? | Evidence |
|---|---|---|
| I1 parent fp 0 in policy key info | **Fixed for cards with fingerprints. A gap remains** (Important I-1 below) | Own probe on five presets: owner-heir, owner-heir-tr, 2of3-heir, 3of5-2heirs and 3of5-2heirs-tr. I derived each seated xpub independently (`Xpriv::new_master([j+1;32])` → `m/499'/1'/j'`, not via `synthetic_key`). Every card key string equals `[masterfp/499'/1'/j']` plus that xpub; the 78-byte `encode()` is equal and `registrable` is true. The Liana key is `@0` with no origin. Refused (`SeatedXpubMismatch`): right key with a wrong chain code (1 bit flipped); a wrong child (9', and unhardened 0); depth 4; a mainnet version; another key. Depth-1 card (override `5'`, Pubkeys TLV replaced with the seed's depth-1 xpub): the right parent fp (= master fp, BIP-32) is accepted and carried exactly; a wrong parent fp is refused |
| I2 overrides ignored | Fixed | Origins now come from `expand_per_at_n`, the resolution md-codec's descriptor route uses (`to_miniscript.rs:95`), so the two routes cannot drift. The new test compares an override card (84'/1'/7') field by field and requires a seated xpub at the override's child. My own probe on a Divergent-path card with a dropped key: `render_member`, `bip388_policy` and `member_md1` all carry `/499'/1'/103'` for the surviving key |
| I3 invalid member renders | Fixed | Own probe, height crossing (`after(499990000)`, e = 1 → 500,042,560) and time crossing (`after(1800000000)`, e = 12 → 2,178,432,000). `render_member`, `bip388_policy` (seated and card-only), `member_md1` and `renumber_member` all return `InvalidMember`, while e − 1 renders. `Member::tree` is now private and `Option`, so no caller can take a flipped tree. The script text is `after(<out of range: height 500042560>)`, which is not miniscript. `to_md1` and `Renderer::render` refuse out-of-range values with `LockOutOfRange` and do not saturate. The validity predicate (`collect_after_locks`) and the writer predicate (`AbsKind::in_range` after the clamp) are the same, so a member marked valid cannot fail in `to_md1` |
| m1 zero delta | Fixed | `DeltaZero` at construction |
| m2 `@j ≥ 2³¹` | Fixed | `MAX_KEYS = 32` matches spec §3 L1653 ("`@i` (0 … 31, since m ≤ 32") and L2922 ("m entries with m ≤ 32"). md-codec's own comment says n ≤ 32. BIP-388 KIs are dense from `@0`, so a typed j ≥ 32 cannot name one of at most 32 keys |
| m3 scan misses mr-cli | Fixed | Planted violation caught (see Gates) |
| m4 key-path-only `tr(NUMS\|liana)` | Fixed | Own probe covered `tr(UNSPENDABLE(liana),{…})` with two and with three leaves (nested) and `tr(NUMS,{…})`, at e = 0 and 3. All four routes, `renumber_member` included (which the fold's test does not call), return `UnspendableKeyPathOnly`. `tr(@0,…)` with every leaf off still renders. No other public emitter exists: `RenderedMember` is only built by `render_member`, and mr-cli has no call |
| m5 corpus `valid` | Fixed | See the corpus section |
| m6 property narrow | Fixed | Floors above |
| m7 errata | Fixed | See the errata section |
| n1 andor typing | Fixed | `type_of(..)?` propagates. The legacy collapse is below |
| n2 `deadline()` | Fixed | `checked_mul` / `checked_add` |
| n3 op text | Fixed | One spelling per value. Side effect: `set-wait:-5` used to parse and is now refused at parse. That is correct, since the argument is unsigned |
| n4 duplicate keys | Fixed | Compared by 33-byte pubkey, which matches BIP-388 L193 ("public keys … must be pairwise distinct") |

## The two additions beyond the brief

- **Legacy `Check(PkK|PkH)`.** This matches md-codec at the pinned rev.
  - `to_miniscript.rs:722-742` returns the bare key's miniscript when the only child of `Check` is `PkK`/`PkH` over a `KeyArg`. mr's `is_bare_key` tests exactly that predicate.
  - It cannot change a non-legacy card: md-codec's parser (`descriptor_route.rs:385-398`) turns `Check(PkK)` / `Check(PkH)` into the bare tag and never emits the wrapped shape, and a bare `pk_k` is refused (L374).
  - So the arm only fires on the wire shape that previously failed to type, and the ENode tree still round-trips it unchanged to md-codec, which collapses it the same way.
  - The wrapper-letter loop stops at the collapsed node, so `Verify(Check(PkK))` renders `v:pk(@i)`.
- **Network/depth/child comparison (E6).**
  - It is correct per BIP-32 L132-L134. Depth is the level and the child number is the last index. The parent fingerprint is "the fingerprint of the parent's key (0x00000000 if master key)", and a key's fingerprint is the first 32 bits of its identifier (L126). At depth 1 the parent is the master, whose fingerprint is what a key origin carries, so the depth-1 check is right.
  - At depth ≥ 2 the parent fp cannot be derived from the card, so it is not checked. That is right: a seed-derived seat always has the true value.
  - A correct seated xpub is never refused for any path length ≥ 1, as long as the card's fingerprint entry is the seed's master fingerprint.
  - Depth 0 (empty origin) is not handled; see m-2.

## I1 design questions

- **Is `registrable` hard to misuse?** No. `template`, `keys` and `registrable` are plain public fields, so a caller can print `p.keys` without reading the bool. The only guard is doc text plus the M11 row. See m-1.
- **Indexing `seated` by the card's `@i` when the Liana key is `@0`.** Correct. `seated.get(usize::from(*card))` uses the card's stored index from `order` (`PolicyKey::Card(i)`). The Liana key is pushed separately and never looks at `seated`. The probe's `-tr` presets confirm that each shifted key carries its own seat's xpub.

## Corpus regeneration (1a1aba2 → m3-eval)

I parsed every changed vector as JSON, old against new, and classified every differing path:

| Field class | Count | Explanation |
|---|---|---|
| `members[]` / `rows[]` `-valid` → `+locks_in_range` | 31 + 85 | Pure rename. The old `valid` equals the new `locks_in_range` in all 116 |
| `+row_check: "deferred-M9"` | 31 + 85 | New field (m5) |
| `policy.+registrable` | 7 | New field, all `true` (synthetic seats) |
| `policy.keys` | 17 changed strings | I decoded each old and new xpub (base58 → 78 bytes). The only differing field is the parent fp: old `00000000`, new the real one. Version, depth, child, chain code, pubkey and origin are all identical |
| manifest | +2 entries | `m3_render_vec_invalid_member`, `m3_render_vec_keypath_only_unspendable`. No other manifest change |
| new files | 2 | The two above. Member (1, 0) and member (0, 1) carry refusals for render, policy and md1 |

No existing script, address, md1 bit string, chain or lock value changed.

## Errata file against `a3897e5`

Every line cited checks out:

- E1 L2685, and md-codec `descriptor_route.rs` L374.
- E2 L2697-L2699 and L2638, and rust-miniscript `cast_dupif` `unit: false` at L234.
- E3 L2689 and L2512.
- E4 L2508-L2515.
- E5 L4949-L4950, and BIP-388 L199.
- E6 L3363-L3367 and L4950. The quoted "(a0) … not compared" text is at L3365-L3366.
- The "other readings": L2323-L2330, L2447, L2489, L1653.

Every vector and test the file names exists. The TRACE quotes of the fold are verbatim at their lines, except one that spans two lines (n-2).

## Findings

### Critical

None.

### Important

**I-1: A `--no-fingerprints` card gets `registrable == true` for a policy no signer can register.**

- **Where:** `crates/mr-codec/src/render.rs`, in `bip388_policy` L472-L473 (`card_only` is pushed only when `seat.is_none()`) and in `key_info` L515 and L573 (with `k.fingerprint == None` the key information is the bare xpub, with no origin).
- **Why the signers refuse:**
  - Ledger `register_wallet.c` L137-L138 treats a key as internal only `if (key_info.has_key_origin && read_u32_be(key_info.master_key_fingerprint,0) == master_key_fingerprint)`. It refuses with `EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY` (L163) when none is.
  - BitBox02 `is_our_key` (L76-L81) matches only on `root_fingerprint == our_root_fingerprint`.
- **Where this comes from in the spec:** L140-L141 says the Fingerprints TLV is written by default and `--no-fingerprints` opts out. So a card with no Fingerprints TLV is a spec-sanctioned card.
- **Probe:** a card with no fingerprint entry for the key, given the correct seated xpub, produced `Ok(["tpubD8Ky…smk", …])`: a bare xpub with no origin. `card_only` stays empty, so `registrable` is true.
- **Failure scenario:** the heir of a `--no-fingerprints` card seats every seed and runs `member --as policy`. M11 sees `registrable == true` and offers the policy. Both Ledger and BitBox02 find no internal key and refuse. That is the exact failure I1 was about, now with the tool asserting the opposite.
- **Fix:** make `registrable` also require an origin for every used card key.
  - The simplest form: push to `card_only` (or to a separate `no_origin` list) when `k.fingerprint.is_none()`.
  - Better: take the seat's master fingerprint along with its xpub, since a seed knows it and an mk1 plate carries its origin fingerprint. Then emit `[seatfp/origin]xpub` for a fingerprint-less card.
- **Tests:** add a TRACE-named test with a card that has no Fingerprints TLV, and extend `m11_member_policy_signer_exact_xpubs` to a `--no-fingerprints` card.

### Minor

**m-1: `registrable` is advisory only.** `render.rs:365-383`, `Bip388Policy`.

- `template` and `keys` are `pub`, so M11, M12 or a Go-port reader of the corpus can emit a non-registrable policy without ever reading the flag.
- The only protection is doc prose and the M11 TRACE row.
- **Fix:** make the fields private.
  - Expose `fn for_registration(&self) -> Result<(&str, &[String]), Error>`, which refuses and names the card-only keys when not registrable.
  - Expose a separately named `fn display(&self)` for inspection output.
  - Then misuse becomes a compile-visible choice.

**m-2: A seated xpub on an empty-origin key is not checked for depth, child or parent fp.** `render.rs:527` and `render.rs:542` (only `if let Some(last) = path.last()` and `path.len() == 1`).

- **When it is reachable:** `expand_per_at_n` returns an empty origin when the baseline path is empty and the wrapper has a canonical origin (`canonicalize.rs:471-480`).
- **What happens then:** a depth-3 seat is carried as `[fp]tpub…(depth 3)`, a key information entry that contradicts itself.
- **Is it reachable for mr's own cards?** Not today, since every key sits at `m/Pr'/coin'/…`. It is reachable through the public API.
- **Fix:** for an empty path, require the BIP-32 master form (L133-L134): depth 0, child 0, parent fp 0. Or refuse a seat on an empty-origin key.

**m-3: A seated xpub for a key the member drops is never validated.**

- The probe put another seed's xpub at dropped card `@0`. The result was `Ok((true, …))`.
- It is never emitted, so no policy is wrong. But a wrong plate or seed passes silently through this API. (a0) seating in M10a is supposed to catch it first.
- **Fix:** validate every `Some` entry against its card key before building the policy, or document that `seated` must already be confirmed by (a0).

### Nit

- **n-1:** `template.rs:123`. `synthetic_key` is `pub` and now `assert!`s `j < 32`. Before, it wrapped silently; now it panics on public input. Return `Result`, or document the panic in the doc comment under a `# Panics` section.
- **n-2:** `TRACE_mr_v0_1.md`, the fold row `m3_corpus_member_fields_unambiguous`. It cites L2679 for "per-row member script, or the expected refusal", but the quote runs across L2679-L2680. The TRACE footer says every quote was checked "at its line". Cite L2680, or quote "(template → ordered unit list → per-row".
- **n-3:** `SPEC_ERRATA_mr_v0_1.md` E3 cites §5a L2512 for "through the wrappers `n:` and `v:` only, never through `c:`", which continues onto L2513. Say L2512-L2513.

## Whole-M3 re-check

The fold broke nothing I could find:

- The typing-error propagation in `survivor_node` refused no existing vector, since the corpus diff is rename-only.
- The lexer bound refuses no corpus template.
- The rewrites, walk and Liana handling produce byte-identical scripts, addresses and md1 across all 74 prior vectors.
- `Member` construction is closed to other crates (private `tree`), so the `valid ⇔ tree.is_some()` invariant holds.

Two pre-existing points are outside the fold. M6 handles both:

- `renumber_member` does not remap `use_site_path_overrides`.
- `render_member` would honour one if it were present.

M6's closed-TLV rule (§3 L1608-L1612) refuses tag 0x00 at decode.
