# R0 review r1: phase RA (re-anchor to spec `5a12acd`)

Reviewer: independent R0, reviewing for plan correctness. 2026-09-29.
Worktree `/home/claude/wt/mr-ra`, branch `ra-reanchor` at `7f31f56`.
Inputs: `git diff 432b67e..HEAD -- design/` (plan RA and §14, TRACE, errata, FOLLOWUPS);
`git diff a3897e5 5a12acd -- design/SPEC_refugium_mr1.md` (106 hunks, all read); merged code in
`crates/mr-codec/src` (header, card, chunked, layout, eval, rows, guard, paths, hot, kits,
render, seating, identity, cost) and the committed vectors.

**Verdict: NOT GREEN.** 1 Critical, 2 Important, 12 Minor, 8 Nit.

---

## What was checked, and held

- **TRACE mechanics (by script).** 1,258 table rows parsed; 1,257 active, and 1 RETIRED
  (`m11_member_forspend_network_warn`). Every test name is unique. Every active quote is
  present at its cited line in `5a12acd`, with 0 misses. The 12 rows marked `—` match the
  claim. Per-phase counts match the table: M3 90, M4 52, M5 31, M6 56, M7 12, M8 11, M9 91,
  M10a 239, M11 197, M12 109, M13a 177, M13b 86, total 1,257. Kind totals match
  (D 90, P 216, W 48, O 241, F 195, V 163, A 304). The gate counts also match
  (Q1 34, Q11 28, Q35 18, no Q20 or Q25). The added table has 103 rows: M3 9, M4 6, M5 4,
  M6 5, M7 1, M8 1, M9 16, M10a 24, M11 17, M12 4, M13a 13, M13b 3. That gives 66 merged
  and 37 future, as claimed. 16 rows are marked RA (behaviour changes) and 25 RA confirm.
  107 = 66 + 16 + 25. The stage RED lists (A 17, B 16, C 9, D 24) equal the TRACE names
  exactly.
- **Seat check, recomputed independently.** BIP 32 TV1 master from seed
  `000102…0f` by HMAC-SHA512("Bitcoin seed"). The chain code is `873dff81…ed37d508`; the key
  was computed with pure-Python secp256k1 as `0339a360…8ff49c85c2`. The full digest is
  SHA-256(`mr1/sc` ‖ cc ‖ key) = `d3f57d6c628c99c41d6c4ecf…`, so the seat check is
  `sc:d3f5-7d6c-628c-99c4-1d6c`. Key first gives `547d2aa28e47a7ba3276…`; untagged gives
  `61d908f6202a0ef3da28…`. All three match the spec, TRACE and plan §14.
- **Region-rule equivalence claim (stage B).** `paths::span` computes the vertices of
  P = the ≤-closure and refuses iff P is empty or one strict constraint is tight at every
  vertex. That is exact: if each strict g_j is < 0 somewhere on P, the average of those
  points makes every g_j < 0. It therefore equals the spec's vertex-plus-centroid rule. The
  deposit bounds (vertex t-extremes of P, which equals R̄ when R ≠ ∅) also agree.
- **Vectors re-derived.** r36: vertices (T+60,006.4, 600.064), (T+63,000, 600.064) and
  (T+63,000, 630); centroid (T+930,032/15, 228,766/375); margin 374,200/375; "deposit before"
  T+60,006. r37 create variant: vertices incl. (T+816,087.04, 600.064), centroid
  (T+65,282,176/75, 232,516/375), margin 59,936/3. Heir pair: 2400·660 = 1,584,000 >
  1,330,560 passes, 2000·660 = 1,320,000 ≤ 1,330,560 is refused, and 2400·540 = 1,296,000
  shows the old build refused it. Three-seat vector: 50,000 blocks · 540 s = 312.5 days.
  Upgrade vector: deadline 1,325,536, which is 55,536 past the tip. Interior ρ:
  [570.44…, 620.04…), with the closed left end and the strict right end matching the
  region rule.
- **Bundle vectors.** A JSON scan of all 369 vectors finds only four decoded headers with
  2 or more bundle entries. Of these, `m4_hdr_vec_all_fields` and
  `m7_id_vec_setid_excludes_fields` are ascending by kind. `m4_hdr_vec_bundle_two_cards_{lettered,hot}`
  list `3f2a9c41` then `01234567`: these are descending, as claimed. The M7 self-reference
  card `[3ff38eed, f9853c5f]` is already ascending, and the other bundle refusal vectors
  have one entry or fail a per-entry rule first. The claim that only two vectors must be
  rewritten holds. The set id omits the list, so no set id moves; the two digests do.
- **md-codec facts** (vendored 0.48.4): `is_supported_version` is {4, 8};
  `xpub_from_tlv_bytes` is mainnet, depth 0, parent 0, child 0; `wrap_payload` caps 80
  symbols; `validate.rs` orders first occurrences only; LP4-ext. I also checked that the
  build's varint length test equals equality with `write_varint`: no same-length
  non-minimal encoding exists.
- **RA confirm spot-checks (13, all hold in code):**
  - `m4_hdr_u_field`: `PROVISIONAL_U_ENCODING = Count`.
  - `m4_hdr_nonminimal_varint_refused`: `read_varint_minimal`, used for heights, rounds,
    bundle accounts and row arguments.
  - `m4_hdr_bundle_repeat_refused`: `entries[..i].contains(e)` is field-for-field and runs
    first.
  - `m3_eval_step3_clamp`: `Evaluator::member`'s per-member `valid`.
  - `m5_row_no_spending_path_refused`: `NoSpendingPath` is kept per slot and not strict at
    decode.
  - `m6_pay_distinct_origin_paths`: `Warning::SharedOriginPath`.
  - `m6_pay_bundle_child_two_seats_refused` and `m6_pay_vec_refusal_order`: E20 equals the
    spec's §4 seven layers.
  - `m7_id_bundle_self_ref_refused`: `check_bundle_self_reference` compares kind-0 only.
  - `m9_cost_weight_selfcheck`: `INPUT_BASE_WU` + `max_weight_to_satisfy`, and the thresh
    backstop.
  - `m9_guard_far_lock_shift`: j·Δ at `Rate::Slow`.
  - `m9_guard_delta_duration`: 16,384·540/86,400 = 102.
  - `m9_guard_opening_time`: `paths::correspond` takes the superset fallback for
    `thresh` regrouping.
  - `m9_guard_reorder_exact`: `span`, per the equivalence above.

  Also checked: `index_limit_epoch` = ⌊2²⁸/S⌋ − 1 is already the limit (ENC N2), and `open`
  is refused only on a unit with no lock (`m3_eval_noop_ops_accepted`).
- **External facts, fetched from source, 2026-09-29.**
  - BIP 32: `0x0488B21E` / `0x043587CF`.
  - Core `chainparams.cpp`: main `04 88 B2 1E`; testnet, testnet4, signet and regtest
    `04 35 87 CF`.
  - BIP 388: L195 (disjoint `{M,N}`) and L199 (first-occurrence order).
  - Ledger `register_wallet.c` (develop):
    - L106: the version check, "Wrong network?".
    - L136–155: a key counts as internal only with an origin and the master fingerprint,
      and only when the whole `serialized_extended_pubkey_t` equals the derived one.
    - L159: `EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY`.
  - Ledger `wallet.h`: `MAX_N_KEYS_IN_WALLET_POLICY 15`.
  - BitBox02 `policies.rs` (master): `MAX_KEYS = 20`, `is_our_key` by root fingerprint,
    and "no duplicate or missing xpubs". BitBox02's protobuf xpub carries no version bytes,
    so the network-version point concerns Ledger only.
  - ckcc `constants.py`: `MAX_SIGNERS = 15`, `MAX_TR_SIGNERS = 34`.
  - Core release notes 24.0.1: #24148.

  Every plan §14 fact I could fetch is confirmed.
- **Errata E30–E33 are each a real defect or ambiguity.**
  - E30: the own-set-id rule needs `total_bits` and P, so it cannot be header-level. §3 and
    §4 disagree on the two-seats rule.
  - E31: the spec says "within" (closed in the region rule, and "more than 2016 is never
    today") but "under" for the template warning.
  - E32: see m-11.
  - E33: "every printed date and duration … rounded down" contradicts §6's half-up
    readings.

  The recorded defaults are reasonable, with the exceptions in C-1 and m-12. No E-entry
  is marked folded that the spec does not fold: I checked E1–E9, E11–E14, E16–E26 and E28
  against the new text.

---

## Critical

### C-1. RA changes the merged hot/cold one-template test through `opens_soon`, but that test is not traced in RA, has no vector, and gets a tie reading that contradicts the spec

**Where:**
- `crates/mr-codec/src/hot.rs:533` `opens_soon`, which has four callers: `hot.rs:593`
  (`hot_cold_guard`), `hot.rs:648` (per-slot warning), `kits.rs:729` (`spend_slots`) and
  `kits.rs:1090` (heir test).
- TRACE `m10a_hotcold_one_template_test` (L4595 "opening time is under the short-delay
  threshold"), which is not marked.
- Plan RA stage D, "Code", `hot.rs`.
- Errata E31.

**What:** at `a3897e5`, §6's per-side rates (member path at 9 min, threshold at 11) are
what E29 §2 took for `opens_soon`: path at 540 s, threshold 2016·660 s, strict. The hot/cold
guard shares that function. At `5a12acd` the per-side open-test rates are gone.

- Under the spec's one-sided reading (660 s for path and threshold), the hot/cold test
  changes.
- It also changes under a "for some ρ" reading, which I checked is identical for a
  one-sided test: every piece is easiest at ρ = 660 or independent of ρ.
- The change: on the time axis, a block wait of 2,016–2,463 blocks on a single-key path
  was "under the threshold" in the build (v·540 < 1,330,560) and is not under it now.

So a spec change reaches merged code that RA does not list. Stage D will change it anyway,
because it rewrites `opens_soon` for the heir test and the hot-path warning. The result:

- `m10a_hotcold_one_template_test` changes behaviour with no RA mark, no RED assertion and
  no vector.
- The `HotColdSeed` refusal text's "after N days" silently moves from 600 s rounded up to
  540 s rounded down.
- E31's closed tie is applied to a test whose spec text says **"under"** (strict), with no
  erratum covering it.

The stated rule is: a change affecting merged code that RA does not name is Critical.

**Fix:**
1. Mark `m10a_hotcold_one_template_test` **RA (behaviour changes at `5a12acd`)** in TRACE
   and add it to stage D's "Changed" list. Update the counts: 17 changed rows, 108 names.
2. Add a RED vector on the time axis: a single-key path with a time `after()` already past
   and `older(2400)`, in a quorum with the same seed. It is refused today and passes after
   RA. Add a tie vector at `older(2016)`.
3. Decide the tie. Either extend E31 to name the hot/cold test ("under" read as "within",
   and say so in the suggested fold), or give the hot/cold guard its own strict predicate
   and keep E31 as written.
4. Name the `HotColdSeed` message's "after N days" in E33's family.

---

## Important

### I-1. The per-subset `thresh` costing, its 73-WU backstop and the unsignable-subset refusal are normative spec text with no TRACE row

**Where:**
- Spec §7 `create` "Spending cost", L6519–6531 at `5a12acd`: "**With a `thresh`** … costed
  **per satisfying subset** … may not exceed 164 + `max_weight_to_satisfy()` by more than
  one signature (73 WU) … `mr` refuses the member and names that path".
- TRACE §7 create rows L1025–1027. The rule appears only inside
  `m9_cost_weight_selfcheck`'s confirm note.

**What:** these are E28 §2 defaults, folded at `eb21af5` into normative text. They include
a P refusal (an unsignable subset) and a bound shared with the 4,096-path rule. The
tests exist (`m9_cost_thresh_subsets`, `m9_cost_thresh_unsignable_subset`,
`m9_cost_subset_own_leaf`; plan §13 M9 notes), but no row names them. So the RA close
("each by exact name") never checks them, and TRACE's "one rule = one row" is broken for
a refusal.

**Fix:** add three M9 rows to "Added by the RA re-anchor", marked RA confirm:
- `m9_cost_thresh_subsets` (A), quoting L6519 "costed **per satisfying subset**";
- `m9_cost_thresh_backstop` (A, the 73-WU bound; or fold it into the first);
- `m9_cost_thresh_unsignable_subset` (P), quoting "`mr` refuses the member and names that
  path".

Then update the counts: M9 94 or 93, total and plan §3 RA's 107.

### I-2. Stage D writes library behaviour that has no RED row in RA: the `upgrade`-mode rerun at epoch 0 and the admitted-roles report

**Where:** plan RA stage D, "Code", `kits.rs`:
- "`upgrade` mode runs the rerun at epoch 0 where the test without `hot` passes";
- "the kits report which roles it admitted and whether it admitted none".

**What:** the only rows for these are M13b's `m13b_upgrade_heir_holds_hot_path_epoch0`,
and M13a's `m13a_create_print_heir_holds_hot_path_hands` and
`m13a_create_heir_holds_hot_path_not_needed`. RA would ship untested kit-builder logic
until M13a or M13b, which breaks the plan's own TDD rule: "rows first, GREEN in the same
phase". `m10a_kit_hot_rerun_scope` covers only the case where the test without `hot` fires.

**Fix:** pick one of two.
- (a) Add two M10a library rows for RA to write:
  - `m10a_kit_hot_rerun_upgrade_epoch0`: in upgrade mode, at epoch 0 where the test without
    `hot` passes, the rerun refuses without the flag and admits with it. Use the r21 I3
    upgrade inputs at the library level.
  - `m10a_kit_hot_rerun_admitted_report`: the admitted-role list, empty on the three-seat
    `after(1300000)` run with the flag, and not produced on an every-seat refusal.
- (b) Move the `upgrade` mode and the report out of RA and into M13b and M13a.

Adjust the counts either way.

---

## Minor

- **m-1.** The stage C "Vectors" note and TRACE `m3_render_policy_card_only_not_registrable`
  (L1445) misdescribe the current build. `render.rs` `CardKey::key_info` already serialises
  a card-only key with `--network`'s version (`network.to_bitcoin().into()`), but with
  depth = origin length and child = the origin's last component. It does not use
  md-codec's mainnet reconstruction. The real delta is depth and child becoming 0; the
  version does not change.
  - `bip388_policy` already takes `network`, and `Seating::bip388_policy` already passes it
    (`seating.rs:337`).
  - **Fix:** reword the note to "depth/child from the origin → 0/0", and drop "takes the
    network" from stage C and "passes the network" from stage D.
- **m-2.** Stage C does not classify a `Seat` whose `master_fingerprint` is `None` on a
  `--no-fingerprints` card. It is "given a seed or plate", yet it has no origin, so Ledger
  never counts it internal (L136).
  - **Fix:** state that such a seat is not counted toward registrability (as today's
    `exact`), or make the fingerprint mandatory for a seeded or plated `Seat`. Add the case
    to `m3_render_policy_no_fingerprint_card`.
- **m-3.** "seat <i> (letter <L>): not in this member" needs the seat letter, but
  `render::bip388_policy` has no seat map.
  - **Fix:** in stage C, say where the letter comes from: a new `letters` argument, or the
    `Bip388Policy` recording dropped seats and the caller (seating, or M11) formatting the
    text. Then say which row asserts the text.
- **m-4.** The RED for `m6_pay_unknown_md1_version_refused` and
  `m6_pay_vec_md1_version12_refused` cannot fail against md-codec 0.48.4. md-codec already
  refuses 12 as `WireVersionMismatch`, which `card.rs:322/356` maps to `UnknownMd1Version`,
  and TRACE L306 says the outputs are unchanged.
  - **Fix:** name an observable RED. For example, a `card::check_md1_version(&BitRun)` that
    does not exist yet, or an assertion that the refusal comes from `mr`'s layer (a
    distinct error field or variant) before any md-codec call.
- **m-5.** Stage A's writer sort and reader check break existing tests the plan does not
  name.
  - `tests/m4_props.rs` `fix_bundle` generates unsorted lists for round-trip; `m7_props`
    builds lists too.
  - A `BundleOrder` refusal vector cannot come from a sorting writer.
  - **Fix:** say that the property generators sort, or that round-trip compares sorted
    lists. Also add a raw test writer (unsorted) for the order-refusal vector.
- **m-6.** Stage B names `open_regions` but not the two other places the constant threshold
  lives.
  - `early_lines` builds its own member `within` with `lt` (`guard.rs` ≈L2436), which must
    become closed at t + 2016ρ.
  - `window_end(&all, thr)` takes a constant `thr`, which must bound with 2016·660.
  - **Fix:** list both.
- **m-7.** Stages C and D list no "Confirm" rows, although four merged confirm rows are
  theirs: `m3_eval_step3_clamp`, `m3_render_policy_seated_xpubs_exact`,
  `m10a_seat_for_spend_fingerprint_differs_display_only` and
  `m10a_seat_render_seats_carry_dispute`. The last two sit next to stage C's changed
  `for_registration`. **Fix:** name them in each stage.
- **m-8.** ENC N2 made ⌊2²⁸/S⌋ − 1 normative "not whether a member's own chain fits", with
  the S = 3 example: member (89,478,485, 0) fits but does not exist. Row
  `m3_eval_vec_index_limit` is not marked RA confirm and does not assert the example.
  **Fix:** mark it RA confirm, with the S = 3 non-existence assertion.
- **m-9.** `m13a_create_print_move_steps` (TRACE L421) prints §4's move steps. Step (4)'s
  text changed at `5a12acd` ("a replaced seed's ms1 plate included …"), but the row
  carries no `5a12acd` note. **Fix:** add the note (future-phase notes become 10).
- **m-10.** Stage B does not say whether `m9_guard_vec_open_interior_rho` and
  `m9_guard_vec_open_one_rho_not_open` are card-level or decision-level. The spec gives
  them as bare time locks 1,150,000 / 1,200,000 / 1,250,000 s after the deposit, a move of
  50,000–100,000 s that no row operation obviously produces. **Fix:** state that, like the
  r36 vector, they are vectors of the decision function with pieces given directly, or
  name the card and row that realise them.
- **m-11.** E32 is filed as a spec gap, but the spec's model already determines the
  carriage: BIP 388 placeholders are indices, so md1's `n` counts distinct `@i`, and md-codec
  admits a repeated index. The blocker is the build's D4 text route.
  - **Fix:** reclassify E32 as a build limitation, with the spec question narrowed to
    "refusing stays *open*".
  - Consider implementing "admit and warn" in RA stage E now, building the md1 tree
    directly, because CLAUDE.md says "where the plan and the spec disagree, the plan is the
    defect".
  - If it stays held, the phase-close note must say that `m3_lexer_repeated_placeholder_refused`
    passes against a rule the spec no longer states.
- **m-12.** E33 leaves "after 0 days" possible in the hot-path warning and the "key @i alone
  spends" warning, for any delay under 160 blocks at 540 s. The kit note uses hours under a
  day.
  - **Fix:** in E33's default, print hours under a day (as the kit note's M does), or say
  "after 0 days" is intended. Pin it in `m10a_hot_open_slot_warn`.

## Nit

- **n-1.** TRACE L559 `m6_pay_distinct_origin_paths` has Kind **D**, but decode now only
  warns. Use W for the decode half.
- **n-2.** TRACE L194 `m4_hdr_u_field` keeps gate Q1 while its rule is now normative. Drop
  the gate, or say it is kept for the version field.
- **n-3.** TRACE `m11_verify_keys_plate_lacks_fp` has prose in its Gate column
  (pre-existing), so a script counts 76 gated rows, not 75. Move the prose into Rule.
- **n-4.** TRACE L594's RA note says "the build prints the slot list even when empty". The
  build prints "…spends the cheap hot wallet today" when the list is empty
  (`kits.rs:1163`).
- **n-5.** Stale texts:
  - the plan's status line ("1,126 rows … against `a3897e5`");
  - the `guard.rs:1846` doc comment ("≈ 114 days");
  - the errata file's header rule "each entry names the … line at `a3897e5`", which
    E30–E33 do not follow. Give their lines at `5a12acd`.
- **n-6.** Stage B's "expected: none on the height axis" is not guaranteed. The member-side
  tie becomes closed and the slot-0 side strict on the height axis too, so a path at exactly
  2,016 blocks moves. Say "none unless a vector sits at a 2,016-block tie".
- **n-7.** The TRACE re-anchor log calls the card-only change "mainnet reconstruction"
  (see m-1). Align it with the fixed row text.
- **n-8.** Stage GREEN commits should each run every merged corpus drift gate (M3–M10a),
  not only their own phase's. Stage A's header change and stage B's guard change can reach
  M10a corpora.

---

## Executability summary

- With C-1, I-1 and I-2 fixed, one implementer can run RA test-first from the plan alone.
  - Stages A–D each have named RED rows, a named code delta, and vector-regeneration
    instructions with drift gates.
  - A, B and C are independent. D depends on C. D's `opens_soon` change touches the
    hot/cold guard (C-1).
- Ordering hazards to add to the plan text:
  - m-5: property-test round-trips versus the sort;
  - m-1: stage C and D's seating signature, which needs no change;
  - n-8: cross-phase drift gates.
