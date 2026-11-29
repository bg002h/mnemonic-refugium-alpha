# Glossary identifiers recon

Brief: coordinator/briefs/glossary-ids.md. Output: `## Identifiers` in
docs/glossary.md. Heads read: mr, ms, toolkit, engrave at origin/master; md,
mk, mt, refugium-wallet at origin/main. Spec cites are normative sections
(L10337 on) plus fold I (L11231-11242). Firmware skipped.

## 1. Grep patterns per repo (all `git -C <repo> grep -n <head>`, crates/*/src, not vendor/)

- mr: `mr1/` (tags), `set_id|SET_ID`, `card_digest|digest`, `display_id`, `sc:|sc-key|sc-wallet`,
  `keycheck|kc:`, `pred_set_id|parent_set_id|pred_digest`, `policy_id_prefix`,
  `fingerprint`, `HRP`. Spec: same words in design/SPEC_refugium_mr1.md.
- md: `Md1EncodingId|WalletPolicyId|WalletDescriptorTemplateId`, `chunk_set_id`,
  `fingerprint`, `md1-encoding-id|wallet-policy-id`.
- mk: `policy_id_stub|POLICY_ID_STUB`, `origin_fingerprint`, `chunk_set_id`, `HRP`;
  BIP mediawiki.
- ms: `HRP|SEPARATOR|THRESHOLD|SHARE_INDEX|TAG_|RESERVED_`, `random_id`, `IdNotLength4`.
- mt: `chunk_set_id|W_SET_ID|txid`, `HRP`; SPEC_mt_v0_1.md `10.13`.
- toolkit: `bundle_binding_stub|chunk_set_id|stub|identifier|fingerprint`.
- refugium-wallet: `set_id|digest|wallet_name|RowId|journal|ceremony`.
- engrave: `chunk_set_id|csid|fmt_chunk_set_id|RecordHashKind`.

## 2. Candidates, keep or drop

Kept (entry written): mr set id, card digest, per-shape display id, chunk-set
id (mr, md, mk, mt), (0, 0) policy id, seat check, bundle-list entry, master
fingerprint, device record, md Md1EncodingId, WalletDescriptorTemplateId,
WalletPolicyId, policy-id-fingerprint, mk policy-id stub, mk origin
fingerprint, ms codex32 identifier, ms share index, mt txid, toolkit
bundle-binding stub, toolkit mk1 chunk-set id derivation, refugium-wallet
watch-wallet name, engrave csid display.

Cross-reference only: seed letter (already in the first glossary block);
header link ids `pred_digest`, `pred_set_id`, `parent_set_id` (inside the set
id and card digest entries); plate stubs (inside md/mk entries).

Retired: `kc:` key check and `mr1/keycheck` (superseded by `sc:`).

Dropped, with reason:
- Purpose number 270028: a derivation constant, not an id.
- HRPs (`mr`, `md`, `mk`, `ms`, `mt`): format prefixes, not identifiers.
- ms threshold digit: a parameter. Listed in one line for completeness.
- refugium-wallet `RowId`: GUI-internal, never printed. One line only.
- engrave `RecordHashKind`: a firmware/record hash, not a constellation id.
- toolkit `MNEMONIC_SLIP39_TEST_IDENTIFIER`: a SLIP-39 test env var.
- toolkit own wallet, bundle or job id: grep found none.
- refugium-wallet journal or ceremony id: grep found none.

## 3. Open questions (not decided)

1. md spec §5 (design/SPEC_v0_13_wallet_policy.md:167-183) says each hash is
   "rendered as a 12-word BIP 39 phrase"; md-cli prints hex
   (format/text.rs:321-352). Which is the glossary's printed form? The entry
   states both.
2. The mr spec has two older passages for the set id and digest preimages
   (L12301-12333, L12351-12400) besides fold I (L11231-11239). The code
   matches fold I. The entries follow fold I; the older passages are cited
   only for their "names a template/set/engraving" sentences.
3. Is `kc:` to be listed as a retired term? The entry lists it.
4. "Policy id" naming is spread: `WalletPolicyId`, "(0, 0) policy id",
   `wallet-policy-id`, `policy-id-fingerprint`, "stub". One name or several?
5. The chunk-set id has five derivations (md: top 20 bits of Md1EncodingId; mk:
   top 20 bits of SHA-256(bytecode); toolkit mk1: stub top 20 bits XOR slot; mr:
   SHA-256("mr1/chunks" ‖ content); mt: top 20 bits of the txid; ms: none).
   Entries are per repo. Is one cross-repo entry wanted?
6. mk BIP says "Policy ID stub", the flag is `--policy-id-stub`, the mr spec
   says "stub". One name?
7. The ms codex32 identifier is a type tag in singles and a random id in shares;
   it is one entry with both roles. Two entries?
8. The mk BIP (L327) documents the toolkit's slot-XOR derivation as differing
   from the BIP formula; whether the BIP or the toolkit is authoritative is a
   product point.
9. The md HRP constant was not found by grep; not cited.
10. Several mr line cites in the changelog region (L2603, L2870, L1086-1135,
    L1169) are superseded text, not normative; they back the fingerprint and
    `kc:` entries only because the normative text does not restate them.

## Checks run

Code cites re-checked against the heads after drafting; four wrong ones found
and fixed (mr-cli address/create/verify print lines, mr-codec kits.rs path, ms
shares/envelope lines, mk BIP lines). Spec quotes are from the earlier read
and were not all re-diffed after the context reset.

Counts: ids found 30, entries written 28, open questions 10. Critical 0, Important 0.
