Verdict: GREEN. 0 Critical, 0 Important, 1 Minor, 1 Nit

# Whole-diff review r3: the r2 fold of the mr M3 review

- **Scope:** `git diff 60db05f..m3-eval` in `/home/claude/wt/mr-m3`. That is three commits, `947aa1e` (RED), `9382223` (GREEN) and `d8e2b55` (docs): 11 files, +821/-188.
- **Findings under review:** `whole-diff-mr-M3-r2.md` (0C/1I/3M/3N).
- **External facts used:** carried over from r2 and re-used here.
  - BIP-32 L126 and L132-L134 (fetched from `bitcoin/bips` master).
  - Ledger `register_wallet.c` L137-L138 and L151-L163.
  - BitBox02 `is_our_key` L76-L86.
  - md-codec `expand_per_at_n` at the pinned rev.

## Gates

Every gate ran once in the worktree, and its output was saved to a file and grepped. Afterwards I deleted `target/`, the probe file and the scratch RED worktree, and the tree is clean.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0: 133 passed, 0 failed, 2 ignored (the same two as before). m3_fold now has 19 tests |
| clippy `-D warnings`, `cargo fmt --check`, `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | 0, 0, 0 |
| `ci/repro/vendor-freshness.sh` | OK (md-codec 433 and miniscript 98 files grounded) |
| M3 TRACE rows by exact name | 81 rows and 81 distinct names; all 81 ran and passed, and no M3 test lacks a row. Counts check: M3 is D1 + P13 + V11 + A56 = 81, and the total is 1,126 |
| New TRACE quotes | Each quote is at the cited line of `a3897e5`: L3587 (§5c) "on **every** card, unless given `--no-fingerprints`"; L2679 "(template → ordered unit list → per-row"; L4950; L3367; L1653 |
| RED genuine | At `947aa1e`, m3_fold compiles and the five new tests fail (14 pass, 5 fail). Between RED and GREEN only two `&p.map()` → `p.map()` borrow tidies changed in the tests; no assertion was weakened |
| Corpus | The diff touches no vector file. I regenerated with `mr vectors --out` and ran `diff -r` against `crates/mr-codec/tests/vectors/`: all 83 files are **identical** |

## r2 findings

| r2 finding | Fixed? | Evidence (own probe unless noted) |
|---|---|---|
| I-1: `--no-fingerprints` card reported registrable | Fixed | Presets owner-heir, owner-heir-tr and 3of5-2heirs, with the Fingerprints TLV removed. (1) A seat with no master fingerprint gives `registrable == false`, `for_registration()` returns `NotRegistrable`, and every used card key is listed. (2) With the correct seat fingerprint, `for_registration()` gives, per key, exactly `[seedfp/499'/1'/j']xpub`; I derived these independently from `Xpriv::new_master`. (3) On a card that has fingerprints, a wrong seat fingerprint is refused (`SeatedXpubMismatch`) and the correct one is accepted. (4) A depth-1 override (`5'`), with the card's fingerprints either absent or present: the correct seat gives `[mfp/5']x1`; a wrong parent fingerprint in the xpub is refused; a wrong seat fingerprint is refused, because at depth 1 it is the xpub's parent fingerprint; with no seat fingerprint the policy is registrable only if the card has fingerprints |
| m-1: `registrable` was only advisory | Fixed | All fields of `Bip388Policy` are private. The text and keys are reachable only through `for_registration()` (which refuses) and `display_only()`. The corpus writer uses `for_registration` and, when it refuses, writes a refusal plus a `display_only` object labelled as such |
| m-2: empty-origin seat unchecked | Fixed | The seat must be in BIP-32 master form: depth 0, child 0, parent fingerprint 0. This matches BIP-32 L132-L134, and a separate test changes one field at a time |
| m-3: seat for a dropped key unchecked | Fixed | Every `Some` seat is checked against `expand_per_at_n(template)[i]` before the policy is built. Probe: another seed's xpub at the dropped card `@0` is refused |
| n-1: `synthetic_key` panics | Fixed | Returns `Result`; `PlaceholderSyntax` for 32 and for `u32::MAX` |
| n-2: TRACE quote span | Fixed | Now quotes L2679 alone |
| n-3: E3 citation | Fixed | Now cites L2512-L2513 |

## The `Seat` / `for_registration` / `display_only` API

- **Other routes to a signer:**
  - Inside `mr-codec`, no other function returns a policy's text or keys; `Bip388Policy` does derive `Debug`, which prints them.
  - `mr-cli` does not call `bip388_policy` yet.
  - The remaining output that carries fingerprint-0 xpubs is `render_member`'s descriptors. r1 accepted that and it is documented as "derivation-correct, not for registration". It is not a BIP-388 policy, but a user could still import such a descriptor into a signer. M11/M12 should keep that output labelled, as the plan already says for `member --as policy`.
- **Nothing from r1 is weakened:**
  - Seats are now checked more widely: every seat, and against the card's full keys rather than the renumbered member's.
  - The depth, child and network checks are unchanged, and my r2 refusal cases still refuse.
  - Origins still come from md-codec's `expand_per_at_n`.
  - The I3 and m4 guards are untouched.

## Findings

### Critical

None.

### Important

None.

### Minor

**m-A: On a `--no-fingerprints` card, a seat's master fingerprint is unchecked at depth 2 or more.**

- **Where:** `crates/mr-codec/src/render.rs:438` (`Seat::master_fingerprint`) and `key_info` L668.
- **Probe:** on each of the three no-fingerprint presets, I gave the correct seated xpub with the master fingerprint `09090909`. The result was `Ok(registrable == true)`, with `[09090909/499'/1'/j']xpub` in `for_registration()` output.
- **Why it cannot be checked:** at depth 2 or more, the xpub alone cannot confirm the master fingerprint (BIP-32 carries only the parent's).
- **Consequence:** a wrong value makes that signer fail to recognise its own key. It then refuses to register, or it cannot sign as that cosigner. No funds are at risk, but `registrable` would be wrong.
- **Fix:**
  - Say in the doc of `Seat::master_fingerprint` that at depth 2 or more it is trusted, not checked.
  - Require M10a to take it only from the seed (computed) or from the mk1 plate's origin, never from a typed value.
  - Optionally, add an M10a TRACE row that asserts the seat fingerprint is derived from the seed.

### Nit

**n-A: `bip388_policy` now resolves origins against the whole template, not the member's tree.**

- **Where:** `render.rs:526`.
- **What differs:**
  - It needs every card key to be keyed, which it documents ("Needs a fully keyed template").
  - md-codec's `MissingExplicitOrigin` check (`canonical_origin(&d.tree)`) now runs on the template's tree rather than the member's.
- **When it matters:** only on a card with an empty baseline path could the policy route and `render_member` disagree, one refusing where the other accepts. mr never writes such a card: every key has an explicit `m/Pr'/coin'/…` origin.
- **Fix:** mention it in the doc comment, or leave it as it is.
