# Review: Liana-style unspendable internal key admission (target dd3f5da)

Target: commit `dd3f5da6c66953c8cd0a4a574f6d18826fabaf16` in
`mnemonic-refugium`, `design/SPEC_refugium_mr1.md` §4 (the
`UNSPENDABLE(liana)` bullet, admitting the template and deriving it along
each member's `/<c;c+1>/*` instead of refusing it) plus the matching close
of open questions 9/10.

Question: is the new text correct and complete, such that two
implementations derive the same internal key for every member and the key
is unspendable?

**NC / NI / NM / NN = 1 / 0 / 1 / 0**

## LI-1 (Critical) — the cited reference implementation cannot derive the internal key at any chain but `<0;1>`; the new spec text is false against its own citation

Spec text (§4, new bullet):

> md builds it as an xpub whose public key is the BIP-341 NUMS point and
> whose chain code is `sha256` of the leaf keys' compressed pubkeys
> (`md-codec/src/nums.rs`), and derives it along `/<0;1>/*`. For member
> (e, s) it is derived along that member's own chain, `/<c;c+1>/*`,
> exactly like every other key...

Checked against `descriptor-mnemonic/crates/md-codec/src/to_miniscript.rs`
(the module the spec itself cites as "md"'s builder):

- `node_to_descriptor` computes the internal key for
  `InternalKey::LianaUnspendable` by calling
  `build_liana_internal_key(xpub, chain)` where `chain: Option<u32>` is
  the SAME 0/1 "multipath alt selector" used for every other key
  (`to_miniscript.rs:399-403`, doc comment above `node_to_descriptor`,
  lines 388-398: "`chain` picks how its own `<0;1>` derivation renders").
- Inside `build_liana_internal_key` (`to_miniscript.rs:529-560`), the
  candidate derivation paths are **hard-coded literals**:
  ```rust
  let alts = [
      DerivationPath::from(vec![ChildNumber::Normal { index: 0 }]),
      DerivationPath::from(vec![ChildNumber::Normal { index: 1 }]),
  ];
  ```
  `chain` only selects *which of these two fixed alternatives* (index 0
  or index 1) to use — it never reads a member's actual chain value.
  Contrast with a regular key's path, built by `use_site_to_derivation_path`
  (`to_miniscript.rs:369-383`), which reads `alt.value` out of the key's
  own `UseSitePath.multipath` — i.e. the ACTUAL numeric offset (e.g. 64,
  65 for member's `c=64`) is carried in AST data for ordinary keys, but
  `build_liana_internal_key` has no such input at all.
- Consequently, for any member other than (0, 0) — e.g. the spec's own
  worked example `<64;65>` — this function still emits an internal key
  derived at plain child index `0` or `1`, identical to member (0, 0)'s
  key, not at `64`/`65`. A multipath (`chain = None`) render is worse: it
  literally writes `<0;1>` for the internal key while every other key in
  the same descriptor correctly renders `<64;65>`, producing an internally
  inconsistent, wrong-address descriptor.
- `grep -rn "64;65\|64, 65" crates/md-codec` finds no such vector anywhere
  in md-codec; the promised "Test vectors cover the internal key at (0, 0)
  and at `<64;65>`" (spec §4) do not exist there, and given the above, a
  `<64;65>` vector run through this function today would fail (wrong key).

This is not a documentation nit: the crypto generalization the spec
proposes — same NUMS point, same chain code, arbitrary public (unhardened)
child index, unspendability preserved because the tweak is public and the
parent's discrete log is unknown regardless of index — is sound. But the
spec asserts the internal key is derived "exactly like every other key,"
and the one implementation it cites by file path cannot do that: it has no
parameter or code path for any chain value but a literal 0 or 1. An
implementer who trusts the spec's citation and reuses
`build_liana_internal_key`/`node_to_descriptor` as-is will silently derive
member (0, 0)'s internal key for every member, while an implementer who
follows the spec's prose literally (parametrize the alt values by the
member's own `c`) will derive a different, correct key. Two conforming
readings of "the same spec + its own cited source" diverge on the
internal key — and hence the address — for every member but (0, 0). That
is exactly the wrong-result / implementations-diverging class this
review's brief marks Critical, not merely an unimplemented feature: the
spec presents this as settled system behavior ("Closes open questions 9
and 10" ... "Not yet reviewed") rather than as a known gap, and gives no
signal to a future implementer that the cited function needs new
plumbing, not reuse.

Confirmed separately and consistent with spec text: the chain-code input
(`leaf keys' compressed pubkeys`) is the account xpubs' own unmodified
public keys (`descriptor_public_key_compressed_bytes`,
`to_miniscript.rs:496-511`, reading `x.xkey.public_key` directly — BIP-32
CKDpub never touches the parent's own `public_key` field), so the chain
code genuinely is identical for every member, matching §4's claim and §2's
"every member uses the same account xpubs." That part of the new text is
correct.

## LI-2 (Minor) — the replaced bullet drops the section's own D:/P: marker

§4's intro states: "Each rule below is marked D (decode) or P (policy)."
(line 118). Every surrounding bullet (including the one this commit
replaced, which began "- D: A taproot internal key of Liana's derived
unspendable kind...") carries that marker. The new bullet
("- **Liana-style unspendable internal key** (`UNSPENDABLE(liana)`) is
admitted...") carries none. Nothing in `scripts/factcheck` or elsewhere
mechanically parses the marker (checked: no match for the section's D:/P:
convention in `scripts/factcheck/src/main.rs`), so this is a documentation
consistency gap only, not a functional defect. The embedded clause "md1
refuses this internal key on any use site but `<0;1>`" is itself D-class
(it's the same rule as line 120's general use-site-path refusal, scoped to
this key) and should probably say so.

## Other checks (no finding)

- `grep -n "refus" design/SPEC_refugium_mr1.md | grep -i liana` finds only
  the unrelated §7a mention ("md's coordinator table lists Liana as
  refusing `after()` policies") — about the Liana *application*, already
  restated correctly in the new §4 text ("Liana the application refuses
  `after()` policies, so it cannot coordinate a set"). No stale
  "md refuses Liana templates" text remains elsewhere.
- Wire version 8 (`Header::WF_UNSPENDABLE_VERSION`) predates this commit
  and is untouched by it; admission of the template doesn't change what
  forces version 8 (any `LianaUnspendable` node anywhere,
  `to_miniscript.rs:67`/`header.rs:33`) — no update needed.
- `validate_unspendable_shape` (the use-site-path canonical-`<0;1>`
  refusal, `validate.rs:585-611`) is invoked only from `encode.rs:251` —
  i.e. only when *minting/writing an md1 wire card* — never from decode or
  from `to_miniscript.rs`. So decoding the (0, 0) baseline md1 card mr1
  prints (whose own use-site path is exactly `<0;1>`) is never refused,
  and producing a per-member *descriptor* (not an md1 wire card) for a
  member other than (0, 0) is not blocked by this check either — it is
  blocked (silently wrong, per LI-1) by `build_liana_internal_key`
  instead. Nothing in md-codec's decode path refuses an mr1-minted card.
- The D/P split, frozen list (§3: minimums, ladder, locked-branch
  algorithm, epoch-axis formula, last-valid-epoch rule) and the general
  wire-version-8 admission mechanism need no other update from this
  change — none of those items reference the internal-key form.

## Coverage note

This review reads md-codec source as cited by the spec and greps the spec
and `scripts/factcheck` for textual contradictions; it does not run
md-codec's own test suite (no code changes are in scope — the diff under
review is spec-text-only) and does not re-derive Liana's own upstream
recipe from `wizardsardine/liana` (unchanged by this commit; already cited
verbatim in `nums.rs`'s doc comment as reproduced from
`liana/src/descriptors/analysis.rs:398-430`).
