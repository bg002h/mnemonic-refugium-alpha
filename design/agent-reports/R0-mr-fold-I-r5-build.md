# R0: fold I implementation plan, round 5, lens B (buildability and test integrity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `d1c72d0d`. The fold is `git diff 6fc4eb9f d1c72d0d`.
- **Question:** (1) Are RB4-I1, RB4-I2, RA4-I1 and RA4-I2 resolved, and the items r4 marked partly resolved (RB3-I1, RB3-I2, RB2-I1, RA3-I2)? (2) Did this fold add a phase that cannot be executed as written, a RED row that needs a later phase, a gate that cannot fail, a false-PASS row, or a wrong path, line, signature or count?
- **Reviewer:** independent R0, read-only. Nothing was built. All evidence comes from greps, scripts and reads at `d1c72d0d`.
- **Line numbers:** plan lines are the plan's own at `d1c72d0d`. Code lines are at HEAD.

**NEW findings: Critical 0 / Important 3 / Minor 3 / Nit 2**

## Machine-checked, and holds (not findings)

- **A6 reproduces §12.** FI-1 30, FI-2 23, FI-3 40, FI-4 21, FI-5 7, FI-6 41, FI-7 27, FI-8 17, FI-9 4, FI-10 18, total 228. There are 38 `[ptr]` rows and 9 guard rows. The re-quoted/unchanged count is 30, and the new `\*\*Old-layout` stop keeps A10b's file names out of it.
- **The fixed A10 reproduces its stated output (L1422):**
  - `corpus_m4.rs`: `<top>` [73], `vectors` [209, 224, 226, 231];
  - `corpus_m5.rs`: `rows_prefix` [205], `vectors` [242];
  - `m4_common/mod.rs`: `flags` [216], `bits` [240, 287];
  - `m4_header.rs`: the 10 re-quoted rows;
  - `m4_props.rs`: `m4_hdr_prop_roundtrip` [395];
  - `m7_common/mod.rs`: `CLEARED_FLAGS` [42], `varint` [127], `scan_header` [138], `set_id_header` [294];
  - `m7_identity.rs`: `m7_id_oracle_sweep` [968].

  There are 38 `m4_*` vectors, 37 of them without an `mr1` string.
- **The oracle cites hold.**
  - `m4_common/mod.rs`: `pub fn flags(&self) -> [bool; 12]` at L216, `pub fn bits` at L237, `force_flags` at L180/L231.
  - `m7_common/mod.rs`: `CLEARED_FLAGS = [4, 7, 8, 11]` at L42, `pub flags: [bool; 12]` at L127, `scan_header` at L134, `[false; 12]` at L138, `set_id_header` at L288, the clear at L294.
  - `corpus_m5.rs`: L205 and L242.
- **A10b reproduces** 46/1/1/1/15/3/2/9/1 = 79.
- **A11's first grep reproduces: 34 sites in 15 files.** Every runnable `mr member|address|current|units` template is in D9 (a)'s list (L285–288) and in FI-4's Files (L699):
  - mr-cli `member.rs:503`, `export.rs:2654` and `:2774`, `create/uprun.rs:814`, `:817` and `:820`, `create/policy.rs:212`;
  - mr-codec `handout.rs:1394` (`current_command`, called at `handout.rs:268` and `:1457`).

  A second grep, for verb placeholders (`"mr {`, `` `mr { ``, `"mr "`), finds only `kits.rs:3323` (`mr {verb}` is create/upgrade, plus `mr verify`), which is out of (a). The other 25 sites are prose.
- **RB4-I2's cites hold.**
  - `seating.rs` 949, 1091 and 2365 (`sorted_groups`) and 2193, 2282 and 4283 (`card_stub(s)`).
  - `plates.rs` 1042–1063 is the `StubMismatchVerify`/`StubMismatch` dispatch.
  - A9's seating grep finds no shape-0 read left unassigned: 103, 115, 123 and 134 go through `CardSeats` (FI-1), L1530 is FI-1, and the six reads above are FI-5.
- **The moved keyed-seat row now passes and fails where it should.**
  - At FI-5 RED, a spec-correct plate carrying shape 1's stub alone is refused by `Seater::new`'s shape-0 `card_stubs` (L2282), so the row fails at RED.
  - At FI-5 GREEN it is checked against every shape's stubs. It needs nothing after FI-5.
- **The J4 FI-4 rows do not need FI-5.** `j4` (L1124) inherits J1's `--keys @0=REC_B @1=REC_D`. Those are records, and records skip the stub check (`plates.rs` doc on `check_stubs_on`).
- **§3a "none" = 11 holds.** A9's grep still prints 17, and taking out the 6 `current_*` leaves 11. D9 (c)'s new `units` heading does not move `units_three` or the 4 `m13a_fold_r5__*_units`: all of them run `units` on a **template** (`m11_golden.rs:23`, `m13a_fold_r5.rs:388–394`), not on a card.
- **`current`'s heading rule fires everywhere.** All 6 `current_*` snapshots hold exactly one `tip = ` line.

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RB4-I1 (old-layout oracles) | **partly** | `m4_common`, `m7_common` and `corpus_m5.rs` are scoped, rewritten from the spec text, and A10 is fixed. But the raw-header builder `corpus_m5.rs` depends on, `corpus_m4.rs` `B::start`, and its 26 hand-laid raw vectors are filed as "recomputed", not rewritten (RB5-I1). One listed consumer cannot "pass unchanged" (RB5-M2). |
| RB4-I2 (keyed-seat row needs FI-5) | **yes** | The row moved to FI-5 with spec-correct plates. FI-5's Files carry the six reads and the stub dispatch. |
| RA4-I1 (machine-readable stdout) | **partly** | D9 (b) exempts machine-readable stdout, and row L714 checks JSON, md1 and bare lines. But row L711 still requires every `member` line but the heading to begin `shape 1: `, and `member`'s default form is `--as descriptor` (RB5-I2). |
| RA4-I2 (every printed `mr` command) | **partly** | The rule is widened and the printer list is complete (34/15 reproduced, every runnable site assigned to FI-4). The covering row L715 has no runnable-line criterion and no positive count. It also requires `--shape 1` on every runnable line of `create`'s report and kit sheets, which list both shapes (RB5-I3). `upgrade`'s recipe is unexercised (RB5-M1). |
| RB3-I1 (layout rows and `m4_*` vectors) | **partly** | Same residue as RB5-I1: the 37 `m4_*` vectors are "regenerated" from builders that are still old-layout. |
| RB3-I2 (seating's shape-0 reads) | **yes** | Through RB4-I2. A9's grep shows every read assigned. |
| RB2-I1 (FI-1 ripple classification) | **partly** | Same residue as RB5-I1: `corpus_m4.rs`'s raw builders are not classified as an oracle in §3a or in "Old-layout oracles". |
| RA3-I2 (K ≥ 2 verb lines) | **partly** | The forms are exact. The two rows that pin them contradict each other on `member` (RB5-I2). |

---

## Important

### RB5-I1 — `corpus_m4.rs`'s raw-header builder `B::start` and its 26 hand-laid raw vectors are an old-layout encoder outside the oracle list, and `corpus_m5.rs`'s listed rewrite depends on it

**Plan:**
- L432: "`corpus_m4.rs`, `corpus_m7.rs`, `corpus_m10a.rs` recomputed".
- L1422 (A10 result): "`corpus_m4.rs` (top L73; `vectors` L209, L224, L226, L231: recomputed in FI-1)".
- "Old-layout oracles" L523–551 lists `m4_common`, `m7_common` and `corpus_m5.rs` only.
- §3a FI-1 row (L372).

**Evidence:**
- `corpus_m4.rs:69–77`: `pub(crate) fn start(version, set)` "Version and the twelve flags", which writes `header::FLAG_COUNT` bits right after the version.
- There are 26 `raw(` vectors (`grep -cE '^\s+raw\($'` → 26), built at L209–345 by 27 `B::start`/`B::default` builders. Each lays fields in the old order after the flags, for example `.push(20, HORIZON_BITS).push(1, 1).u1_s1_preset0()` at L223–226: horizon, floor, U, S, preset.
- `corpus_m5.rs:21` imports `B` from `corpus_m4`. Its L205/L242, which the plan lists for rewrite, call `B::start`. So they cannot be laid out in the new grammar until `B::start` is.
- **"Recompute" cannot fix these vectors.**
  - In the new grammar the 6 shape flags sit inside shape block 0, after horizon + floor and K/S_total (plan L526–531). So "version + N flags, then fields" cannot express a new-layout header.
  - Regeneration (`mr vectors --out`) only re-serialises whatever bits the builders produce, and their `decode.refusal` is computed from those same bits.
- **What would catch a mis-laid builder.** `m4_hdr_corpus_refusal_kinds` (`m4_header.rs:1693`) compares the vector's recorded refusal with a decode of its own symbols, which is circular. Beyond that, only kind coverage and `flags == ["floor", "successor"]` stand. A raw vector refused for a different reason than its name says passes, as long as some other vector keeps that kind covered.

**Problem:**
- FI-1 GREEN cannot be executed as written: `corpus_m5.rs`'s listed rewrite needs a builder the plan does not scope.
- The 26 raw refused-encoding vectors, half of the 37 `m4_*` vectors §3a calls "regenerated", are hand-laid oracles of the same class as `Raw::bits`.
- The independence rule (L524–526, "from the spec text, never copied from the new `header.rs`") is not applied to them. `B::start` reads `header::FLAG_COUNT` and the `header::flag::*` indices from the code under test.

**Fix:** Add `corpus_m4.rs` `B::start` (L70–77) and its 26 raw vectors (L209–345) to "Old-layout oracles" and to §3a's FI-1 column, rewritten from L10048–10087 as the others are, and replace "recomputed" at L432 and L1422.

### RB5-I2 — Rows L711 and L714 contradict each other on `member`'s default output, so a correct implementation fails one of them

**Plan:**
- L711, `fi_shapes_shape_flag_on_every_k2_line`: for `address --shape 1`, `member (0, 0)…` and the `address (` line, "and every other line beginning `shape 1: `; the same for `member`, `current` and `units`". This text is unchanged by the fold.
- L714, `fi_shapes_machine_output_stays_parseable_on_k2`: "`--as descriptor`'s `receive:`/`change:` lines … carry no `shape 1: ` prefix".
- D9 (b), L293–306: machine-readable stdout stays bare, including `receive:`/`change:` (L330–331).

**Evidence:**
- `member.rs:21–24`: `enum Form { #[default] Descriptor, … }`.
- `member.rs:50`: `default_value_t = Form::Descriptor`.
- So `mr member --shape 1 <J4> …` with no `--as` prints `receive: …` and `change: …` (`member.rs:330–331`). L711 requires those lines to begin `shape 1: `, while L714 and D9 (b) require them bare.

**Problem:** The two rows conflict, so the FI-4 phase is not executable as written. Whichever way the implementer resolves it, one RED row stays red at GREEN. Or the row gets edited at GREEN, which is unreviewed authorship.

**Fix:** In L711, change "every other line beginning `shape 1: `" to "every other human-readable line (D9 (b)) beginning `shape 1: `", and for `member` name `--as` explicitly, or point to L714 for the machine forms.

### RB5-I3 — Row L715 `fi_shapes_every_printed_mr_command_carries_its_shape` has no runnable-line criterion and no positive count, and its `--shape 1` expectation is wrong for `create`'s report and the kit sheets

**Plan:**
- L715: "for a shape-1 member: every line of `create`'s report, each kit sheet, `member --shape 1 --for-spend`'s recipe, `export`'s spend lines, `address --shape 1`'s and `member --shape 1`'s `mr current` rerun that holds `mr member|address|current|units` as a runnable command carries `--shape 1`; each such `mr member … --for-spend` command, run …, prints shape 1's descriptors".
- D9 (a), L282–291.

**Evidence:**
- **No runnable-line criterion.** The A11 grep finds 25 prose sites that name these verbs. Examples: `export.rs:414` "`mr member` takes no `--child`", `history.rs:1929` "pass `--compromised` to every `mr member` and `mr address`", and `kits.rs:2724`. The row does not say how the test separates a runnable line from prose.
- **No existence assertion.** The quantifier is "every … line that holds …", and nothing asserts that any such line exists. If the matcher selects nothing, the row passes vacuously, so a dropped recipe or a matcher that misses an indented `(3) \`mr member …\`` line both pass. The plan's own rule RB2-M1 (L1195) says rows "need a positive anchor".
- **Kit sheets.** `kits.rs` holds no runnable `mr member|address|current` template: A11 lists only `kits.rs:2724`, which is prose. "each kit sheet" therefore contributes zero lines by construction.
- **`create`'s report** covers every shape. `policy.rs:212`'s `mr current` line is a card-level line, and on a K = 2 card shape 0's lines must carry `--shape 0` (row L711 says "` --shape 0` or ` --shape 1`"). Requiring `--shape 1` on "every line of `create`'s report" fails a correct implementation, or is read as "lines for shape 1", which the row cannot identify.
- **Only the `--for-spend` commands are executed.** The `mr current` reruns (`handout.rs:1394`) and `policy.rs:212` are checked for a substring only. D9 (a)'s promise, "re-running it gives shape k's member", is therefore run for `member --for-spend` alone.

**Problem:** This row is the only coverage RA4-I2's widened rule has. As written it can pass vacuously (a false PASS), and for `create`'s report its literal expectation contradicts L711.

**Fix:** Enumerate the expected runnable lines per source with a count, and assert that each is present: the recipe head ×1, `export`'s spend lines per shape-1 member, the `mr current` rerun ×1 per `address`/`member` run, and `create`'s `mr current` line per shape with `--shape <its k>`. Drop "each kit sheet" or name its line. Also run one `mr current` rerun and check its epoch against shape 1's.

## Minor

### RB5-M1 — `upgrade`'s migration recipe is in D9 (a) and FI-4's Files, but no row exercises it

- **Plan:** L286 and L699 list `create/uprun.rs:814`, `:817` and `:820`. Row L715 runs `create`, `member`, `export`, `address` and `current`, not `upgrade`.
- **Evidence:** Spec L10156–10157 allows `upgrade --room <n>` with `--shapes`, so an upgraded card can have K ≥ 2. `uprun.rs:812–821` prints `mr current {on}`, `mr address {on}` and `mr member {on} … --for-spend`.
- **Problem:** On such a card the default shape 0 is probably the right source, so this is not a wrong result. But rule (a)'s `--shape <k>` on these lines is unpinned.
- **Fix:** Add `upgrade --room 16 --shapes FILE`'s recipe to L715, or state that it is covered by review only.

### RB5-M2 — The GREEN net's "oracle follows" class has no criterion, and one listed consumer cannot pass unchanged

- **Plan:** L540–551: consumers "expected to pass unchanged once the oracles follow … Any assertion edit outside the re-quoted rows is listed in the GREEN commit"; "classified 'oracle follows', 're-quoted (layout)' or FAIL". L510 still says "the FI-1 RED run lists any further `m4_*` failure", which is stale.
- **Evidence:** `m7_identity.rs:968–969`: `for f in m7_common::CLEARED_FLAGS { assert!(!o.h_set[o.scan.flags_at + f]) }`. Once `CLEARED_FLAGS` includes "each shape's own-wallet flag" (L534), at a shape-block offset that varies with horizon and K/S_total, a fixed offset from `flags_at` cannot index it. So `m7_id_oracle_sweep` needs a body edit.
- **Problem:**
  - The net can still fail, through a FAIL classification. But "oracle follows" is self-assigned, and editing a consumer's assertion is allowed as long as it is listed. A consumer that caught a real encoder defect can therefore be "fixed" and listed.
  - "Pass unchanged" is already false for one row.
- **Fix:**
  - Define the classes: "oracle follows" means the row passes after the oracle rewrite with its body untouched.
  - Name `m7_id_oracle_sweep` as an expected body edit.
  - Make any other consumer body edit a FAIL pending review.
  - Delete L510's RED clause.

### RB5-M3 — `m4_props.rs`'s decode fuzz writes 12 raw flag bits with the old successor position, outside the oracle list and invisible to A10

- **Evidence:** `m4_props.rs:61–70` (`symbols()`, source 1 of `m4_hdr_prop_decode_never_panics`): `b.push(flags & !(1 << 6), 12)`, commented "The successor flag (flag 5, value bit 6) clear". The A10 regex does not match it.
- **Problem:** In the new grammar, successor is card flag bit 1 (L515). The row stays green, but source 1 no longer clears successor and no longer matches the layout, so the fuzz is silently weakened.
- **Fix:** Add it to "Old-layout oracles", and add `1 << 6|, 12\)` or a `push\(flags` pattern to A10.

## Nit

### RB5-N1 — Two FI-4/FI-5 cites point at the wrong code

- L744: `plates.rs` "1042–1063 (`check_stubs_on`: a plate passes when any stub it carries is any shape's)". L1042–1063 is the refusal dispatch. The any-stub match is `CardStubs::matched_by` (`plates.rs:882`), used at L1015 and L1029.
- L287–288: `plates.rs:966–968` (`SeatVerb`'s command words) is `stub_advice`, the refusal text "pass `--accept-stub-mismatch` to `mr member`". That is prose under (a)'s own exclusion (L289–290), not a runnable command.

### RB5-N2 — A11's machine-readable list includes two human-readable headings

L1442 and D9 (b) (L293–306) list `member.rs` L337 (`"md1 card:"`) and L446 (`head`, "policy (for display only…)") as machine-readable. Both are headings. Say "L338, L343, L447–449", or state that those headings stay bare too.
