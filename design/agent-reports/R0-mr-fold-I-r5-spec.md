# R0 review, fold I implementation plan, round 5, lens A (spec fidelity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `d1c72d0d`. The fold is `git diff 6fc4eb9f d1c72d0d -- design/IMPLEMENTATION_PLAN_mr_fold_I.md`.
- **Spec:** `design/SPEC_refugium_mr1.md` (normative). Plan, spec and code lines are at `d1c72d0d`.
- **Inputs:** `R0-mr-fold-I-r4-spec.md` (RA4), `R0-mr-fold-I-r4-build.md` (RB4); plan §11 "R0 r4".
- **Questions:** (1) are RA4-I1, RA4-I2, RB4-I1, RB4-I2 and the r4 "partly" items (RA3-I2, RB3-I1, RB3-I2, RB2-I1) resolved? (2) did the fold add a spec misreading, coverage gap or contradiction?
- **Settled, not reopened:** O2, O3, O5, "Every card" (00:11 UTC), one PR after the pointer phase, every Minor/Nit already in plan §10 or FOLLOWUPS.
- **Reviewer:** independent, read-only. Nothing built.

**Machine checks run:**
- A6 re-run: FI-1 30, FI-2 23, FI-3 40, FI-4 21, FI-5 7, FI-6 41, FI-7 27, FI-8 17, FI-9 4, FI-10 18, total 228; guards 9. Matches §12.
- A10 re-run: output matches the plan's stated result exactly (`corpus_m4.rs`, `corpus_m5.rs` 205/242, `m4_common` `flags` 216 / `bits` 240, 287, the 10 `m4_header` rows, `m4_props` 395, `m7_common` 42/127/138/294, `m7_identity` 968).
- A11 grep: the runnable `mr member|address|current` templates are exactly `member.rs:503`, `export.rs:2654`, `:2774`, `create/uprun.rs:814/817/820`, `create/policy.rs:212`, `handout.rs:1394` (via `current_command`). No other runnable template in mr-cli or mr-codec src; `kits.rs` prints no `mr member|address|current|units` command at all (only `mr export`, which scans every shape, and prose at L2724).
- Only `member.rs` emits JSON (`serde_json` appears in no other mr-cli source). `member`'s stdout forms are exactly L328 (JSON), L330–331, L337–338, L343, L446–449, as (b) lists.
- `member --for-spend`: stdout is the JSON alone and the `member (e, s)` heading is on stderr (`m11_golden__member_oh_for_spend_slot1.snap` L35); recipe steps (1) and (4) are built from `member.rs:503`'s `head` (snap L61, L69), so one `--shape` there reaches both reruns.
- Spec L19157: `--for-spend` refuses `--as md1`; the new row uses `--as md1` without `--for-spend`, which is consistent.
- Spec L10115–10121 checked against the "Old-layout oracles" text: the set-id clears (horizon, bundle, seat=letter, each own-wallet) match; `Raw::bits`' order matches the card grammar L10048–10057 (no field (l) on K = 1, since k = K − 1).

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RA4-I1 (rule (b) prefix breaks machine stdout) | **yes** | D9 (b) (plan L293–306) exempts exactly the machine forms `member.rs` emits (verified above); `--for-spend` names the shape on stderr; row `fi_shapes_machine_output_stays_parseable_on_k2` (L714) parses the JSON and checks `desc` is shape 1's. The reading of L10154 is defensible: the shape is named by the block's heading (stdout, or stderr under `--for-spend`) and the prefix would break `importdescriptors` and md1 copy. See RA5-M3 for the spec-thread note. |
| RA4-I2 (printed reruns lack `--shape`) | **yes** | D9 (a) (L280–291) covers every runnable printer A11 finds; `member.rs:503` feeds both recipe reruns, so `--for-spend` steps (1) and (4) reach shape k's descriptors; row L715 runs each `mr member … --for-spend` and checks shape 1's descriptors. §10 spec-thread note filed (L1205). Residue: RA5-M2 (export spend-line headers), RA5-M4 (excluded prose at `handout.rs:202`). |
| RB4-I1 (old-layout oracles unscoped) | **yes** | `m4_common` `Raw::flags`/`Raw::bits`, `m7_common` `CLEARED_FLAGS`/`scan_header`/`set_id_header`, `corpus_m5.rs` are listed, "from the spec text, never copied"; A10 fixed and reproduces; the net is at GREEN. Residue: RA5-M1 (`digest_of`, `PATH_CONVENTION_FLAG`). |
| RB4-I2 (keyed-seat row needs FI-5) | **yes** | Row moved to FI-5 (L755) with plates minted with shape 1's stub alone (spec L10126–10133); FI-5 Files add `seating.rs` 949, 1091, 2193, 2282, 2365, 4283 and `plates.rs` 1042–1063. |
| RA3-I2 (partly in r4) | **yes** | Via RA4-I1 and RA4-I2. |
| RB3-I1 (partly in r4) | **yes** | Via RB4-I1. |
| RB3-I2 (partly in r4) | **yes** | Via RB4-I2. |
| RB2-I1 (partly in r4) | **yes** | §3a FI-1 row now carries the oracles and consumers; the GREEN net covers any remainder. |

## Counts of NEW findings

**Critical 0 / Important 0 / Minor 4 / Nit 1**

---

## Minor

### RA5-M1: the `m7_common` oracle list omits `digest_of`, whose preimage the spec changes, and `PATH_CONVENTION_FLAG`

- **Plan:** "Old-layout oracles", L532–536 (the `m7_common` bullet names `CLEARED_FLAGS`, `HeaderScan.flags`, `scan_header`, `set_id_header`); L540–547 ("consumers pass unchanged once the oracles follow").
- **Spec:** L10120–10121, digest `SHA-256("mr1/card" ‖ u32be(Lh) ‖ H ‖ Σ_k (u32be(total_bits_k) ‖ P_k) ‖ pad)`, replacing L11192's `u32be(Lh) ‖ u32be(total_bits) ‖ H ‖ P ‖ pad`.
- **Problem:** `m7_common/mod.rs:266` `digest_of` writes the old preimage (`u32 Lh`, `u32 Lp`, then `pack(H‖P)`), and L45 `PATH_CONVENTION_FLAG = 9` is the old index (new card-flag bit 5). A10's regex matches neither. So `m7_identity.rs:144–152` (`assert_matches_oracle`: digest and digest preimage) and `m8_chunks.rs:190` fail with a correct encoder, and "pass unchanged once the oracles follow" is false for them. The GREEN net catches the failures, and `m7_id_digest` (re-quoted, hand-computed) plus D4's script keep an independent digest check, so no wrong result ships; but the "from the spec text, never copied" rule does not reach the digest oracle.
- **Fix:** add `digest_of` (L266, rewritten from L10120–10121) and `PATH_CONVENTION_FLAG` (L45) to the `m7_common` bullet.

### RA5-M2: export's spend lines become per shape, but their header and the how-to line still select by card only

- **Plan:** D9 (a) L284–285 ("`export.rs:2654` and `:2774` (the spend lines, per shape)"); row L715 checks only that each line carries `--shape 1`.
- **Spec:** L10155 ("`export` scans every shape's members, and its recovery ranges run per shape"); L10125 (the id "beside every … block").
- **Problem:** the header is `spend line of [card d8]` / `[card d8, seating k]` (`export.rs:1218–1222`, codec `export.rs:401`), and `SPEND_LINE_HOW` (codec `export.rs:366`) says "the line after each `spend line of` header of that member's card (and seating)". With one line per shape, a K ≥ 2 card prints K identical headers and the instruction does not say to match the shape. An heir who takes the first (shape 0) line for a shape-1 member imports shape 0's member at (e, s), and step (2)'s `listunspent` finds none of the member's coins.
- **Fix:** the tag gains `shape <k> (id <x>)` on K ≥ 2, `SPEND_LINE_HOW` says "that member's card, shape (and seating)", and row L715 asserts the header names shape 1.

### RA5-M3: rule (b)'s machine-output exemption narrows L10154 and is not filed for the spec thread

- **Plan:** D9 (b) L293–306; §10 L1205 files only the L10041 gap.
- **Spec:** L10153–10154, "`--shape k` (default 0), printed on every line of a K ≥ 2 card".
- **Problem:** the plan's reading (human lines prefixed; JSON, `receive:`/`change:`, md1 strings, `md` lines, policy lines and the address line bare, named by the heading or stderr) is defensible and necessary, but it departs from the literal text, and under CLAUDE.md's "where the plan and the spec disagree, the plan is the defect" the spec should state it.
- **Fix:** add a §10 spec-thread note: L10154 should exempt machine-readable stdout, naming the shape on the block's heading or, under `--for-spend`, on stderr.

### RA5-M4: the prose D9 (a) excludes at `handout.rs:202` sends a shape-k operator to shape 0

- **Plan:** D9 (a) L289–291 ("Prose that names a verb without a runnable command (e.g. `handout.rs:202` …) is out of (a)").
- **Spec:** L10040–10041, L10153 (`--shape` defaults to 0).
- **Problem:** `DEADLINE_SPEND` says "to spend from this member rather than hand it out, run `mr member` with `--for-spend`". Printed by `address --shape 1` on a K ≥ 2 card, the operator follows it without `--shape` and `member` silently gives shape 0's member at (e, s).
- **Fix:** on K ≥ 2 the text says "with `--for-spend` and `--shape <k>`" (add `handout.rs:202` to (a)'s list as a K ≥ 2 variant), and row L715 covers it.

## Nit

### RA5-N1: two of (a)'s listed printers are not what (a) says

- `plates.rs:966–968` is `stub_advice`'s "pass `--accept-stub-mismatch` to `mr member`" prose, which by the plan's own criterion (L289) is out of (a); `create/uprun.rs:814–820` print only for `upgrade`, whose card is always K = 1 (spec `--shapes` is `create`'s, L20567), so (a) never fires there. Harmless; drop them or mark them "no change on K = 1 / prose".
