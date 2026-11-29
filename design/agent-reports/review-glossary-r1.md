**⚠ 2 Important, 0 Critical: see I1 and I2. Fix texts below are wording only (no command or RED row to run).**

# Review: docs/glossary.md r1 (head 2895f18a, PR #136)

Reviewer: Sonnet 5.5 (class D, one round). Spec cites checked against
`design/SPEC_refugium_mr1.md` at origin/master 71fa9dcb by line range; code cites
checked at each repo's origin head (md, mk, mt, refugium-wallet `main`; ms,
toolkit, engrave, mr `master`). Settled items (seven-term block, whole-set terms,
wire example, address table, the three open naming points) were not re-derived.

## Important

### I1. seat map: "Two seats with one letter are one seed (L15501-15503)" drops the spec's exception
Glossary lines 131-132. The spec text is at L15503-15506 and says two seats with one
letter are one seed "except on a card `upgrade` issued for a funded wallet whose seeds
share a letter, where the card's fingerprints tell them apart (r20 M6, r21 I2)".
Failure: a reader concludes that on such an upgrade card two seats sharing a letter
derive the same key, and merges or skips one of two different seeds.
Fix text, replace the sentence with:
"Two seats with one letter are one seed, except on a card `upgrade` issued for a funded
wallet whose seeds share a letter; there the card's fingerprints tell the seats apart
(L15503-15506)."

### I2. "(0, 0) stub" and the "stub" naming bullet: wrong identity on a keyless card
Glossary lines 45-46 ("the **(0, 0) stub** its first four bytes [of the (0, 0) policy
id], one per shape") and the first bullet of "Naming points open" ("its first 4 bytes
are ... mk's `--policy-id-stub` and mr's 'stub'").
Spec L10860-10870, L11028-11040, L11250-11262 and `crates/mr-codec/src/plates.rs`
(`card_stub` / `CardStubs`) make the printed stub form-aware: the first 4 bytes of the
`WalletPolicyId` on a keyed shape, but of md's `WalletDescriptorTemplateId` on a keyless
shape (a keyed card also accepts the template id). The glossary's own mk1 and toolkit
entries say this (lines 363-366, 399-402), so the mr entry contradicts them. The
`WalletPolicyId` of a keyless template is a different value from its template id.
Failure: a holder who mints plates from the first 4 bytes of the printed
`(0, 0) policy id` on a keyless card gets a wrong stub and the stub check fails.
Fix text, entry: replace "the **(0, 0) stub** its first four bytes, one per shape" with
"the **(0, 0) stub** the form-aware 4-byte stub `create`, `upgrade` and `decode` print:
the first 4 bytes of the (0, 0) policy id on a keyed shape, the first 4 bytes of md's
template id on a keyless shape (L10860-10870, L11250-11262), one per shape".
Fix text, open-points bullet: replace "its first 4 bytes are" with "its first 4 bytes
on a keyed card (of the template id on a keyless one) are".

## Minor
- M1 shape mapping (line 137): cite L27796-27797 is the `--shapes` flag text and does not say create renumbers or writes the mapping; use L11226-11230 (rules 4 and 9, "writes its mapping", "renumbers units ... numbers local `@j`").
- M2 seat map (line 131): letter-check quote is at L15740, not L15741-15742.
- M3 seat (line ~): "m <= 32 seats (L11082-11083)": text is at L11083-11084.
- M4 card: "one set id and one digest" is at L11085, not within L11082-11084.
- M5 card digest and (0, 0) policy id: "SPEC:L12351 region"; the "identity of an engraving" text is at L12352-12355.
- M6 hot seat: "carrying the child's own letter, which no other seat has" is at L15506-15509, not L15503-15506.
- M7 `kc:` / seat check / Retired: "named removed" cites L31496-31525 (correct for the seat check text, whose removal of `mr1/keycheck` is at ~L31494-31497); the changelog `kc:` text is at L1086/1119/1135/1169, which is cited separately and is OK.
- M8 (0, 0) entry: "Every shape has its own (0, 0)" conflicts with the spec, where (0, 0) is shape 0's md1 (L11086-11087; `decode` prints shape 0's); suggest "Only shape 0's md1 is named (0, 0); each shape has its own stub."
- M9 md WalletDescriptorTemplateId: identity.rs:60 is the struct line; the "Excludes ..." quote sits just above it (~56).

## Per-entry result
- Spec cites (all quotes in the sections for wallet set, refuge, bundle, root plate, extra plate, member, room, hot seat, epoch, letter, owner, kit, role, seat map, identity map, root and walk 2b, chunk-set id, (0, 0) policy id, set id, seat check, `kc:`): OK except as listed (I1, M1-M8).
- mr code cites (header.rs, layout.rs, identity.rs, chunked.rs, card.rs, decode.rs, member.rs, kits.rs, render.rs, app/common.rs): OK.
- md entries (chunk-set id, Md1EncodingId, WalletDescriptorTemplateId, WalletPolicyId, policy-id-fingerprint, 12-word BIP 39 note): OK (M9).
- mk entries (chunk-set id, origin fingerprint, policy-id stub): cites OK (chunk.rs:45-54, key_card.rs:26-42, consts.rs:60/63, BIP L317-329/426-433, cmd/mod.rs); claims OK.
- ms entries (identifier, share index, threshold): OK (envelope.rs:20-21, consts.rs:23/36/48/71/80, shares.rs:28/37-50).
- mt entries (chunk-set id, txid): OK (header.rs:31, consts.rs:45, SPEC_mt L511/515-520, main.rs:101-104).
- toolkit entries (bundle-binding stub, mk1 chunk-set id derivation): OK (bundle.rs:1266-1272, synthesize.rs:77-94).
- refugium-wallet and engrave entries: OK (texts.rs, run.rs:30-34, create/mod.rs:127, manifest.rs:100, csid_warn.rs:28).
- Wrong claim: I1 (seat map), I2 ((0, 0) stub; open-points bullet). Others OK.

57 / 0 / 2 / 9
