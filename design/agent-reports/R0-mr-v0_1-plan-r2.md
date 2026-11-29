Verdict: 0 Critical, 2 Important, 11 Minor, 4 Nit

# R0 r2: `design/IMPLEMENTATION_PLAN_mr_v0_1.md` + `design/TRACE_mr_v0_1.md`

Reviewer: R0 r2 adversarial reviewer (subagent), 2026-09-28.
Inputs: the plan and TRACE at `50d3207` (branch `claude/project-thread-o0042a`);
r1 report; `Q20-ms1-framing-recon.md`; spec `git show 764aba8:design/SPEC_refugium_mr1.md`
(6,280 lines); descriptor-mnemonic `18b4a76` (md-codec 0.48.3); ms-codec
`8fef227` (0.10.0). Spec line numbers below are at `764aba8`.

**Method.** (1) I checked every TRACE quote by script: all 1,011 quotes are
found at the cited line (or its 3-line window), after normalising the table's
`\|` and `\"` escapes. (2) I ran a probe against md-codec's real
`descriptor_route::descriptor_from_text`. It lived in a `--shared` scratch
clone of descriptor-mnemonic with the committed `vendor/`, offline, and nothing
in either repo was modified. The probe covered 35 template shapes with real
testnet keys at `[fp/400'/1'/(32+i)']tpub…/<0;1>/*`, the six presets, Liana,
NUMS, sortedmulti and sortedmulti_a, `sh(wsh)`, `sh(wpkh)`, `pkh`, `wpkh`,
key-only `tr`, `multi_a`, out-of-order `@j`, repeated `@j`, and timelock
mixing. (3) I read the md-codec sources behind D3/D4/D11/§1. (4) I read the
ms-codec sources behind D8. (5) I read ~200 TRACE rows by hand across M1-M12
for their prerequisites. (6) I diffed every `--flag` in spec §1-§10 against
TRACE.

## 1. r1 folds — do they resolve their findings?

| r1 | Resolved? | Note |
|---|---|---|
| I1 line numbers | **Yes** | The plan now cites by section + phrase. The only line refs left are md-codec's (`l.529`, `l.241/246/249`), which are correct at `18b4a76`. TRACE pins `764aba8`, and every quote is verified. But see m9: the branch's own spec file is not that spec. |
| I2 D4 heavy | **Yes, with gaps** | The `descriptor_from_text` route works. The probe accepted every spec-admitted shape tried (§2). Gaps are m1 and m2. |
| I3 Liana unreachable | **Partly** | D11 is feasible (§2). But §1 still lists `derive_address` as "reusable as is", and it silently emits the wrong Liana key (**I1** below). |
| I4 ordering | **Mostly** | M3 → M4 → M5 → M6 → M9 → M10 holds, and the bundle self-reference correctly moved to M7 (`m7_id_bundle_self_ref_refused`). But the new M10a/M10b split has forward dependencies, and TRACE does not carry it (**I2**). Smaller leftovers are m2-m4. |
| I5 Pr provisional | **Yes** | D6 has Q35, D7 is stated, and §4 has the release rule. The placeholder's value is still not named (m10). |
| I6 traceability | **Yes** | 1,011 rows. The flag diff between spec and TRACE is empty apart from two removed/deferred flags (`--accept-keycheck-mismatch`, `--kits-updated`), which are correctly untraced. The M1 flag-coverage test is present. Remaining issue: Kind labels (m5). |
| Minor M1/M2 | Yes | D9 and D10 are marked *default* (but see m8, n1). |
| M3 P0 scope | Yes | `split_unadmitted` only. |
| M4 try-seatings | Yes | K!, with K = 4 by default and raisable. |
| M5 divergent bit, rounds seat ≥ n | Yes | M6, and TRACE `m6_pay_rounds_seat_ge_n_refused`. |
| M6 digest Q1 | Yes | M7, with TRACE rows gated Q1. |
| M7 Q11 order | Yes | D6. |
| M8 vendoring | Partly | D2 says "both git sources", but D8 adds ms-codec as a **third** (m7). |
| M9 P0 process | Yes, but the rationale is stale | The conclusion "patch 0.48.4" is right, but the cited reason does not exist in code (m6). |
| M10 Q20 | Yes | The recon facts are re-verified in §2 (D8). |
| M11 C1 / M12 I1 / M13 manual | Yes | |
| N1-N4 | Yes | |

## 2. New decisions verified

**D4 (`descriptor_from_text` with substituted keys): holds for every admitted
shape I tried.** These all returned `Ok` and encoded unadmitted:
- all six presets (`owner-heir`, `2of3-heir`, `3of5-2heirs`, each in `wsh` and `-tr`);
- `wsh(sortedmulti)` and `sh(wsh(sortedmulti))`;
- `sh(wsh(or_d…))`, `wpkh`, `pkh`, `sh(wpkh)` and key-only `tr(@0)`;
- `tr(NUMS,multi_a)` and `tr(NUMS,{sortedmulti_a,…})`;
- `tr(@0,{…})` and a five-leaf NUMS tree;
- `or_b`, `thresh` with `sln:older`, `andor`, and `sh(multi)`;
- `UNSPENDABLE(liana)` with the three-leaf §5c example.

Keys at hardened `m/Pr'/coin'/(32r+i)'` with `/<0;1>/*` round-trip. The
out-of-order typed template `or_d(pk(@1),…pkh(@0)…)` comes back with n = 2
and stored numbering by first appearance, which is what md1 and §4 require.
mr's lexer computes the same map itself. The one refusal was
`tr(UNSPENDABLE(liana))` with no leaves (`KeyWithoutOrigin`); the spec refuses
it anyway (P: "has no spending path", L2296). Caveats: m1 (repeated `@j`) and
m2 (the Liana marker is not recognised as text).

**D11 feasibility: yes.** rust-miniscript at `ff4732e` exposes `Tr::new`,
`Descriptor::new_tr`, `Tr::tap_tree()` and the public `DescriptorXKey` /
`DescriptorMultiXKey` fields, so mr can rebuild the `Tr` with its own key.
md-codec's `to_miniscript_descriptor_with_network` does not run
`validate_unspendable_shape`; only the admitting `encode_payload` does
(encode.rs:251). So a member descriptor built with use site `<c;c+1>/*` is
produced without error, and mr then swaps the internal key. See I1 for the
catch.

**D7 vs spec: consistent.** §7 L4362 makes mainnet the default, and §9 Q35
L6111-6113 says "no mainnet card may be engraved" until Pr is numbered.
Refusing `create`/`upgrade` on `main` and naming Q35 matches. §1's "This
cycle's tool is for mainnet and real funds" is overridden for engraving by
Q35. The plan's "v0.1.0 (test networks only)" says so honestly.

**D8 facts: confirmed in source.** ms-codec `8fef227` is version 0.10.0, and:
- `RESERVED_PREFIX 0x00`, `MNEM_PREFIX 0x02`, `PREIMAGE_PREFIX 0x03`;
- `TAG_ENTR "entr"`, and `single_tag` maps `Entr | Mnem` to `ENTR`;
- `InspectKind` is {Entr, Mnem, Preimage, Unknown}, with no master-seed variant.

Two follow-ons are m7.

**D9-D12.**
- D9 is implementable, but it inverts md-cli's convention (m8).
- D10 is right in substance (n1).
- D11 is above.
- D12's claim that the manual lint skips hidden verbs could not be checked: the toolkit repo is not on this machine (m11).

**P0 patch claim.** The version is right, but for a different reason than the
plan gives (m6). md-cli pins `md-codec = { path, version = "=0.48.3" }`
(md-cli Cargo.toml:28), so the re-pin in the same change is required, as P0
says.

## Important

### I1. `derive_address` (and every md-codec descriptor render) silently emits the wrong Liana internal key for `-tr` members ≠ (0, 0); §1 still lists it as "reusable as is"

Plan §1, bullet 1, lists "the `derive_address` method (`derive.rs:92`)" among
the items "public, reusable as is". Bullet 2 carves out only
`build_liana_internal_key`. But `Descriptor::derive_address` calls
`to_miniscript_descriptor_with_network` (derive.rs:130), whose `Tag::Tr` arm
has two faults for Liana:
1. It recomputes the Liana xpub over **the rendered member's own leaves**
   (`collect_leaf_pubkeys(script_tree)`, to_miniscript.rs:441-444).
2. It derives that xpub along the hard-coded alternatives `[0, 1]`
   (l.533-536), whatever the member's use site.

For member (e, s) with c = 2(S·e+s) ≥ 2, mr gives md-codec use site
`<c;c+1>/*`. Every `@i` then derives at `/c/*`, but the internal key derives
at `/0/*`. On top of that, any member whose row removes a leaf gets a
different chain code, where spec L1802-1803 and L2320-2323 require it to be
computed once, "over the leaf-key occurrences of the template as written".
The address is well-formed and wrong. This is exactly the silent failure spec
L1814-1822 names. The same applies to `to_miniscript_descriptor*`, which
feeds `member --as descriptor`, `--for-spend` JSON and export's
`importdescriptors`/`scantxoutset`.

TRACE's `m3_eval_liana_never_md_codec_builder` forbids only the builder.
`m3_eval_vec_liana_00_64_65` checks the key only. No row pins an **address**,
**descriptor** or **export object** for a `-tr` member ≠ (0, 0), or for a
leaf-removing row.

**Fix:**
- §1: move `derive_address` and `to_miniscript_descriptor*` into the exception
  bullet ("never for a `Tr` with `InternalKey::LianaUnspendable`").
- D11 / M3: mandate one mr function, used by every verb, that renders a member
  and swaps in the internal key computed once from the (0, 0) template's leaf
  pubkeys in occurrence order, on the given network.
- Address derivation goes through that descriptor, not through `derive_address`.
- Add TRACE rows, in M3 and in M11/M12 per verb: the address and descriptor of
  `owner-heir-tr` at (e, s) with c ≥ 2, and of a member whose row switches a
  leaf `off`. Check both against an independent derivation, e.g. Core
  `deriveaddresses` in M14.

### I2. The M10a/M10b split has forward dependencies, and TRACE does not carry the split (or M13a/b), so the per-phase count gate is undefined

The plan puts "the hot-seat test, the BIP-85 child, and the floor and history
rules" in M10b and everything else in M10a. But these rows, which TRACE
assigns to M10 and whose content belongs to M10a, need the hot-seat test or
BIP-85 child derivation:
- `m10_seat_prec_d_hot_child`, `m10_seat_prec_d_drop_warning` and
  `m10_seat_prec_d_candidates_no_tlv`: seating precedence (d), which the plan
  itself lists under M10a's seating bullet;
- `m10_c1_one_per_seat_incl_hot` and `m10_c1_placement_next_different_seed`
  ("hot seat's seed counts as parent");
- `m10_kit_hot_held_via_parent` and `m10_kit_hot_token_label`;
- `m10_kit_vec_r21i3_hot_kit`, `m10_kit_vec_heir_lists_hot_parent_refused` and
  `m10_kit_hot_parent_unlisted_refused`;
- `m10_hot_bundle_child_seat_fails_test_refused` (a decode rule).

The plan's M10 bullet 2 ("BIP-85 (D5); hot-seat structural test …; bundle
child-entry decode rules; the same-seed guardrail") does not say which half it
belongs to.

Also, the TRACE Phase column still says `M10` and `M13` (202 and 220 rows), and
all prefixes are `m10_` / `m13_`. The §3 gate ("matched count … against the
phase's TRACE row count") therefore cannot be computed for M10a, M10b, M13a
or M13b. TRACE's closing paragraph still says the plan "should consider
splitting".

**Fix:**
- Move the hot-seat structural test and BIP-85 derivation (both pure and small)
  into M10a. M10b keeps floor, history, retire and compromised (the Q25-note
  machinery).
- Re-tag the TRACE Phase column as M10a/M10b and M13a/M13b.
- Give each half a distinct prefix (e.g. `m10a_`/`m10b_`), or a nextest filter
  expression per half.

## Minor

- **m1. D4 splits a repeated `@j` into separate placeholders.** The probe:
  `tr(NUMS,{multi_a(2,@0,@1),and_v(v:pk(@0),older(52560))})` and
  `wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@0),older(52560))))` both come back
  with **n = 3** (`@0` and `@2` carrying one key). `KeyRegistry` registers
  every occurrence, and the round-trip self-check cannot see it, because the
  duplicates render identically. rust-miniscript's `Descriptor::from_str` at
  `ff4732e` accepted both, including repeated keys in `wsh`.
  - In `create`, the admitting encoder (spec L1343,
    `m13_create_mints_admitting`) refuses late with F-218's text in
    *occurrence* numbering ("@0 and @2 carry the same key"). That text matches
    neither the typed nor the stored numbering.
  - In keyless `units <template>`, it silently prints a 3-key template.
  - The same probe showed `from_str` also accepts a height + time `after()` on
    one `wsh` path. So D4 performs no sanity or mixing checks; `create` relies
    entirely on the M6/M9 checks run on its own mint.
  - Under the spec's fixed `/<0;1>/*` use site, a repeated `@j` is a repeated
    key ("Duplicate keys are refused (BIP 388)", L1870).
  - **Fix:** the lexer refuses a repeated `@j` up front, in typed numbering. Add
    a TRACE row, and state in D4 that D4 certifies shape only.
- **m2. D4 "already recognises `UNSPENDABLE(liana)`" is loose, and the lexer
  has no phase.** `descriptor_from_text` recognises the *derived xpub*, by full
  byte equality including the network version (descriptor_route.rs:283-311).
  The marker text does not parse at all. The lexer must therefore compute
  `liana_unspendable_xpub(leaf pubkeys in occurrence order, network)` and write
  `<xpub>/<0;1>/*`. The probe did exactly this, and all Liana shapes passed.
  Also, M3's RED rows (each preset's unit list, the walk corpus, property tests
  over the preset templates) and M5 need template text → `Descriptor` before
  M11/M13, where D4 is first used. Assign the lexer to M3 (or M1).
- **m3. The `mr vectors` generator (D12) and the corpus drift gate have no
  phase,** yet `m3_frozen_list_corpus_gate` (M3) and every phase's vector rows
  depend on them. Put the generator skeleton in M1, and add a verb per phase.
- **m4. Smaller TRACE forward references.**
  - `m4_hdr_vec_card_string_set` ("one valid single-string `mr1` card", L1604)
    needs the payload (M6).
  - `m2_str_vec_valid16`'s "payload layer refuses it" half needs M4/M6.
  - Plan M6 lists the F-217 vector ("prints the (0, 0) md1 with a warning") as
    M6 RED, while TRACE has `m11_decode_vec_f217` (printing is CLI). Split each
    into a codec half and a print half, or move it.
- **m5. The TRACE Kind `D` is misapplied to about 35 verb-level refusals.**
  TRACE defines D as "the card is undecodable; every verb refuses; frozen".
  Rows such as these are verb or seating refusals, not decode rules:
  - `m10_seat_duplicate_keys_refused` (L1870, a seating failure);
  - `m11_address_compromised_refused`;
  - `m11_member…` "`--compromised` without for-spend refused";
  - `m12_…` "no matching entry refused" and "refused without `--seeds`";
  - the `verify` failure rows;
  - `m12_export_17th_seed_refused`.

  A port reading the corpus's Kind would make cards undecodable. Relabel them P
  (or add a Kind R for a verb refusal).
- **m6. P0's rationale does not exist in code.**
  - `GENERATOR_FAMILY` is referenced only in `design/RELEASE_PROCESS.md`
    l.55-57 and old design docs. There are no hits under `crates/`.
  - RELEASE_PROCESS.md is itself stale: its first section still mandates the
    retired path-dictionary lockstep.
  - "Patch 0.48.4" is still right, because Cargo treats `0.y.z`'s z as the
    compatible-addition slot, and md-cli's exact pin forces the re-pin anyway.
  - Restate the reason, and note the stale doc as an md FOLLOWUP.
- **m7. D8 follow-ons.**
  - (a) ms-codec is a third git source. D2/M1's vendor-freshness job must
    ground three sources, not "both". Alternatively, depend on crates.io
    **0.9.0**: the recon found the same decode surface (Entr/Mnem/Preimage),
    which avoids a git source.
  - (b) D8(a)'s default "accept `0x02` Mnem and derive the phrase in the plate's
    language" needs `bip39` with `all-languages`. The vendored bip39 defaults to
    `["std"]`, English only, and md-codec and md-cli use the default. The
    `0…9` language-byte → `bip39::Language` mapping is also port-visible and
    should be pinned.
  - (c) Accepting `0x02` goes beyond the spec's literal §1a text ("behind a
    `0x00` prefix byte … 17, 21, 25, 29 or 33 bytes", L856-858). Keep those
    rows gated Q20 and unshipped until the spec thread rules, rather than
    defaulting them in.
- **m8. D9 inverts the sibling convention.** md-cli exits 2 on a clap usage
  error (clap's default) and on `BadArg`, and 1 on every other error
  (md-cli main.rs:894-904). D9 makes usage 1 and refusal/error 2, while D1
  says mr "mirrors md-cli". Either match md-cli or say why not; both are
  port-visible.
- **m9. The branch carries the wrong spec file.** On this branch,
  `design/SPEC_refugium_mr1.md` is 702 lines (last touched at `8859307`).
  `764aba8` is not an ancestor of HEAD. A phase implementer working in a
  worktree off this branch would open a stale spec that the plan does not
  cite. Add a banner or pointer, or rebase onto the PR #1 head before any
  dispatch (plan §6 step 2 covers the TRACE, not the file).
- **m10. The Pr placeholder value is not named.** §4 says only "a value below
  512". r1 I5 asked for the value: every Q35-tagged vector's bytes depend on
  it. Name it in D6 (e.g. `PROVISIONAL_PR = …`).
- **m11. The D12 claim is unverified.** "the manual's flag-coverage lint skips
  hidden verbs" could not be checked here: `mnemonic-toolkit` is not on this
  machine. Verify it in the toolkit repo before M11, or add `vectors` to the
  lint's allowlist there.

## Nit

- **n1.** D10 says "md1's rule". md-codec has two: `codex32.rs:160` strips
  whitespace and `-`, while `encode.rs:290 is_display_separator` also strips
  `,`. Say which one mr copies.
- **n2.** In the milestone table, M14 and M15 "Need M13". Say M13a (create) or
  M13b, now that M13 is split.
- **n3.** TRACE's "Counts per phase" closing paragraph still proposes the split
  the plan has already made (see I2).
- **n4.** M9's printed texts include the set id and card digest
  (`m9_guard_unengraved_text`), so M9 "Needs" should include M7 (or the texts
  take them as inputs; say so).

## Answers to the brief

1. **r1 folds.** All six Importants are addressed. I1, I2, I5 and I6 are
   resolved. I3 is only partly resolved: D11 is right, but `derive_address`
   still leaks the bug (new I1). I4 is resolved for the reorder the plan made,
   but the later M10 split reintroduces the same class of problem (new I2).
2. **New decisions.**
   - D4 accepts every admitted shape tested and keeps first-appearance `@i`
     order. It mis-handles a repeated `@j` and does no sanity checking (m1),
     and its Liana handling is correct only if the lexer computes the xpub (m2).
   - D7 matches §9 Q35. D8's facts are confirmed, with m7's follow-ons.
   - D9 conflicts with the sibling convention (m8). D10 and D12 are fine apart
     from n1 and m11.
   - D11 is feasible via `Tr::new`.
   - P0's version is right, but its reason is not (m6).
3. **Ordering.** The M3 walk precedes M4 and M5. M6 collects the cross-layer
   rules. M9 precedes M10. The remaining forward dependencies are the M10a→M10b
   split (I2), the lexer and generator phases (m2, m3), and a few TRACE rows
   (m4).
4. **TRACE.**
   - All 1,011 quotes are verified at their cited lines.
   - I checked ~200 rows by hand for prerequisites. Phase assignments hold
     except for I2 and m4.
   - Every spec flag is traced.
   - Spot checks of §5c (seat map, 12-word, C1, seating), §6 (all M9 rows) and
     §7 export (discovery, the hot-wallet restore, `--history` advice,
     `--exhaustive` Core imports) found no untraced normative sentence.
   - The Kind labels need fixing (m5).
5. **Contradictions with the spec.**
   - D8(a) extends §1a's literal framing (m7c).
   - §1's "reusable as is" contradicts spec L1814-1822 through `derive_address`
     (I1).
   - No wire-semantics contradiction was found.
