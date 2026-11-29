Verdict: GREEN. 0 Critical, 0 Important, 1 Minor, 2 Nit.

# Whole-diff review r2: mr M6 fold (embedded payload, P⁺ and the decode checklist)

- **Scope:** `git diff 59d4cd6..m6-payload` in `/home/claude/wt/mr-m6`. That is three commits: `319eed1` (RED), `c9b4be7` (GREEN) and `bf82456` (docs). 13 files, +900/-163.
  - One of those files is the r1 report, committed at RED. It is byte-identical to the copy in the main repository.
- **Inputs:**
  - the r1 report, `whole-diff-mr-M6.md` (0C/1I/4M/3N);
  - the fold's source, tests, vectors, errata E21, FOLLOWUPS, TRACE and plan §13;
  - md-codec at the vendored rev `be1058f` (`lib.rs` re-exports, `to_miniscript.rs`, `identity.rs`).
- **Method:**
  - I read the whole diff.
  - I ran my own probes (a legacy-shape matrix and scan evasions) in a scratch copy made with `tar`, which I then deleted.
  - I checked the new legacy vector bit for bit with an independent Python checksum and bit check.

## Gates (each run once in the worktree; output captured to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. 285 passed, 0 failed, 2 ignored (both from earlier phases). 60 `m6_` tests pass |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK |
| M6 TRACE rows by exact name | There are 51 distinct names. Each is defined exactly once in `tests/m6_*.rs`, and each shows `test <name> ... ok` in the log |
| Vectors | Only `m6_` vector files change: `legacy_check_refused` is replaced by `legacy_check_admitted`, and `refusal_order_seats` is added. The manifest diff renames one entry and adds one. No M1-M5 vector changed |
| RED | The RED commit message records 4 runtime failures: `legacy_check_admitted`, `bits_equal_p`, `total_bits_boundary` and `refusal_order`. The m1 pair, the scan and the oracle passed at RED because they pin behaviour that was correct but untested. That is consistent with the diff |
| Cleanup | I deleted `target/`, my scratch copy and my logs. `git status` shows the worktree clean |

## 1. E21: the legacy `Check(PkK|PkH)` shape is admitted

**The change.**
- `check_no_legacy_check` and `Error::LegacyCheckKey` are removed.
- The P-equality check (`card.rs`, `run.starts_with(&p)` against `encode_payload_unadmitted` of the decoded payload) is unchanged. So every other re-serialisation mismatch is still refused: a non-minimal varint, a non-canonical placeholder order, the md1 version-8 splice, and trailing garbage.
- The removed rule was a separate predicate on a shape that already passed P-equality. Removing it opens no other shape.

**My probe.** 4 templates × {`PkK`, `PkH`} wrapped in `Check` everywhere × {convention, flag clear}, keyed, 14 live combinations. The templates are `OWNER_HEIR`, `OLDER_HEIR`, a `tr` with leaves `pk` and `v:pk`, and `and_v(v:pkh,pk)`.
- Every legacy card decodes, and its descriptor keeps the `Check` tree.
- Member (0, 0) renders the same receive and change descriptors as the bare-key card.
- The policy id of the legacy card differs from the bare card's (n2). It equals the source md1's, because the id is a function of the descriptor and the descriptor round-trips.

**The fold's own test.** `m6_pay_legacy_check_admitted` shows that:
- the (0, 0) md1 is the source md1's string;
- stock `decode_md1_string` or `reassemble` reads it back to the same descriptor;
- the policy id and template id match;
- the render matches the bare card.

**The committed vector.** `m6_pay_vec_legacy_check_admitted`, independently: the flags are `100000100001`, and P is 175 bits carrying a 0x0C → 0x0A tag pair. The `md1_00` string checksums under md1's residue, and its data bits are P followed by a pad of under 5 bits.

**`create` never writes the shape.**
- `m6_pay_create_writes_bare_keys` checks the parser's output for seven templates, keyed and keyless.
- md-codec's `descriptor_route.rs:385-398` collapses `c:pk_k` and `c:pk_h` to bare keys.

**The docs.** E21 is rewritten correctly: admitted, with the false premise withdrawn. `mr-m13b-legacy-check-normalise` is closed invalid with the right reason.

## 2. The P⁺ oracle (r1 m4)

`m6_pay_committed_pplus_oracle` reads `manifest.json` and each Q35 JSON from disk. For each accepted decode it:
- slices the carried bits out of the committed `card` string;
- checks `p_bits` and `pad_bits` against those bits;
- rebuilds P⁺ with `oracle_pplus`, a test-local construction written from the spec's text (the divergent bit, n, `0011` plus three hardened varints per seat, then the carried bits from bit 14 on);
- compares that with `p_plus_bits`;
- reads the (0, 0) md1 string with md-codec's own `codex32::unwrap_string`.

Nothing in `card.rs` or `corpus_m6.rs` is on this path, so it is independent of the generator. It checks ≥ 16 decodes and ≥ 16 md1 strings.

**Minor dependencies:**
- It takes `lh` from the JSON rather than parsing the header itself. Header layout is M4's, and the carried-bits comparison would catch an inconsistent `lh`.
- It uses mr's frozen M2 string layer.

Neither weakens the independence that matters here: of the P⁺ construction and the md1 bits.

## 3. Refusal order and the seats-before-template vector (r1 n1)

- **The new vector.** `m6_pay_vec_refusal_order_seats` is refused with `SeatCountMismatch { m: 4, n: 3 }`. The test proves U also fails: the header's U = 2, and the walk taken from the vector's own payload (`vector_payload` → `oracle_pplus` → md-codec) has 1 unit. So step 3 (seats) is pinned before step 4 (template).
- **Steps 2 and 3** now take their walks from the vector's own P, not from a fixed template.
- **The chain:** header, payload, seats, U, `resolve`, evaluator, axis. Each adjacent pair is now pinned.

## 4. The 20,480-bit boundary (r1 n2)

- `card::check_total_bits` is the single gate, and it is used for both P and P⁺.
- `m6_pay_total_bits_boundary` asserts 20,480 and 0 are accepted and 20,481 is refused, for both P and P⁺. A `>` → `>=` mutation is now killed.

## 5. The allow-list and alias scan (r1 m3, n3)

**How it works now.**
- It scans at the identifier level, over every workspace crate's `src/`.
- Line comments are dropped.
- The allow-list is `mint_refusal` plus `mint_check`, reserved for M13a.
- It refuses `md_codec as …` and `md_codec::*` / `chunk::*` globs.
- It treats `split` as admitting when it follows `chunk`.

The m3 fold also adds a doc sentence on `encode_card` and FOLLOWUPS `mr-m13a-create-mints-admitting`, whose TRACE row `m13a_create_mints_admitting` exists.

**It has one real gap** (m1 below). Probes in the scratch copy:

| Plant in `card.rs` | Scan |
|---|---|
| `fn zz(d) { md_codec::split(d) }` | **passes** (m1) |
| `fn zz(d) { use md_codec::split as sp; sp(d) }` | **passes** (m1) |
| `use md_codec::encode_payload as zz_enc;` inside `mint_refusal` | passes (n1) |
| the same, plus `use md_codec::*;` in another fn | fails, correctly (the glob) |

## 6. Every r1 finding

| r1 | Fold | Verdict |
|---|---|---|
| I1 E21 | admitted; rule, error and vector replaced; E21 and FOLLOWUPS rewritten | fixed, verified by probe |
| m1 one-fingerprint reading | pair added to `m6_pay_same_letter_paths_refused` (the fingerprint for seat 1 removed; `SameLetterPaths` asserted) | fixed. The r1 mutation `fp(i) != fp(j)` is now killed by construction |
| m2 chunked entry takes symbols | stop-gap doc on `PayloadForm::Chunked`; FOLLOWUPS names a bit-level M8 entry and the five vectors to regenerate | fixed |
| m3 `encode_card` applies no mint policy | doc, FOLLOWUPS item, and `mint_check` allow-listed | fixed |
| m4 no oracle | `m6_pay_committed_pplus_oracle` | fixed (§2) |
| n1 order gaps | own-P walks, seats vector | fixed (§3) |
| n2 boundary | `check_total_bits`, boundary test | fixed (§4) |
| n3 textual scan | identifier-level scan | fixed, with the gaps below |

## Findings

### Minor

**m1. The admitting-encoder scan misses md-codec's root re-export of `split`.**
- **Where:** `tests/m6_payload.rs`, `m6_pay_never_admitting_encoder`, where `split` counts only when it follows `chunk`. md-codec re-exports `chunk::split` at its root (`vendor/md-codec/src/lib.rs:53-56`).
- **Failure scenario:** `md_codec::split(d)`, or `use md_codec::split as sp; sp(d)`, in any `src/` fn mints through the admitting chunk encoder. The scan passes (probed). The errata claims the scan catches aliases.
- **Fix:**
  - Treat `split` as admitting when it follows `chunk` or `md_codec`, or when it appears in a `use md_codec::{…}` list.
  - Add `md_codec::split(d)` and `use md_codec::split as s;` to the planted cases.

### Nit

**n1. The planted-text self-check re-implements the scan's predicate instead of running the scan.**
- **Where:** `tests/m6_payload.rs`, the `for planted in [...]` loop.
- **The problem:** the loop re-implements the matching instead of calling the scan, so the scan's attribution and allow-list are never exercised on planted text.
- **Consequence:** a `use md_codec::encode_payload as x;` placed inside an allowed fn is attributed to that fn and permitted, although the scan rejects `as` renames (probed).
- **Fix:**
  - Factor the scan into `fn scan(name, text) -> Vec<Hit>` and run it on the planted cases.
  - Refuse an `as` rename of an admitting identifier even inside an allowed fn.

**n2. E21 does not say that the legacy and bare encodings of one wallet are two cards.**
- **Where:** `design/SPEC_ERRATA_mr_v0_1.md`, E21.
- **The probe:** for every combination, the legacy card's policy id differs from the bare-key card's, although members render identically. With M7, their set ids will differ too.
- **Why it is harmless:** md1 already has the same duality, `create` writes only bare keys, and each source md1 maps to exactly one card.
- **Fix:** one sentence in E21. Optionally a note for M7's sibling check that the duality exists only on `upgrade` cards.

## Summary

The I1 reversal is correct and complete. Legacy-shape cards decode, render as the bare form, and keep their source md1's (0, 0) card and ids. `create` writes only bare keys, and P-equality still refuses every other non-canonical encoding.

The oracle is genuinely independent of the generator. The refusal-order chain is now pinned pair by pair, the 20,480-bit boundary is tested, and every r1 finding is folded. All gates are green, and all 51 M6 TRACE rows pass by exact name.

The remaining Minor finding is a gap in the admitting-encoder scan, which is a tripwire rather than a decode rule. It does not block GREEN.
