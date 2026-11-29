# R0 review, fold I implementation plan, round 4, lens A (spec fidelity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `6fc4eb9f`. The fold is `git diff cefdc4cd 6fc4eb9f`.
- **Spec:** `design/SPEC_refugium_mr1.md` (normative).
- **Inputs:** `R0-mr-fold-I-r3-spec.md` (RA3) and `R0-mr-fold-I-r3-build.md` (RB3). Plan §11 maps them.
- **Line numbers:** plan lines are at `6fc4eb9f`. Spec and code lines are at the same HEAD.
- **Questions:** (1) Are RA3-I1, RA3-I2, RB3-I1, RB3-I2 and RB2-I1 resolved? (2) Did the fold add a new misreading, coverage gap or contradiction? The focus is D9 (a)/(b)/(c), the K = 1 card-seat view, and the 11 re-quoted header rows.
- **Settled, not reopened:** O2, O3, O5, D3a and the owner's "Every card" ruling (00:11 UTC).
- **Reviewer:** independent, read-only. Nothing was built.

**Machine checks run for this review:**
- **A10 (re-run).** It reproduces exactly:
  - `m4_header.rs`: the 10 named rows.
  - `m4_props.rs`: `m4_hdr_prop_roundtrip`.
  - `m4_common/mod.rs`: `default`.
  - The TRACE lines of the 10 `m4_header` rows are L338, L339, L343, L355, L368, L369, L370, L442, L705 and L1725, which match plan L235–243. `m4_hdr_prop_roundtrip` has no TRACE row, as the plan says.
- **The 11 rows' new expectations, checked against the spec grammar (L10048–10072).**
  - The 8 card flags are in the order horizon(0), successor(1), addendum(2), shape-table(3), bundle(4), path-convention(5), rounds(6), seat=letter(7).
  - The horizon field and the floor flag come right after the card flags.
  - delta_seconds and anchor_time are shape-block fields (c) and (e). U is field (f).
  - Rule 1 refuses successor, addendum and floor.
  - Every new expectation agrees with this.
- **Address-prefix sites.** The plan's grep finds 17 sites in 8 files: 16 sites in 7 files, plus `m15_offline.rs`. `m11_address.rs:530` is the only `starts_with`. Under D9 (c), `split_once("): ")` at `m12_export_history.rs:69` matches at the second `)` of `(id <x>))`, which is correct.
- **`SeatingCard` reads.** At `seating.rs:37–180` and L745–757, every shape-0 read is `paths`, `fingerprint`, `has_fingerprints`, `keyed_xpub`, `keyed` or `untied_possible_seats`. D3 now routes each one through `CardSeats`. `Card`'s fields are private (`card.rs:754–768`), so storing `CardSeats` at decode has no literal sites outside `card.rs`.
- **Output forms.** I read them from the snapshots:
  - `member --for-spend` (`m11_golden__member_oh_for_spend_slot1.snap`) prints only pretty-printed JSON on stdout (`member.rs:323–328`).
  - Two of the 6 `current_*` snapshots (`time_ended`, `lead_unmet`) print no `slot` line.
  - The address trailer is on stderr (`m11_golden__address_oh.snap`).
- **Printed `mr` command lines outside `create` and the kit sheets.** The code prints them at:
  - `member.rs:503` (the spend recipe's rerun);
  - `export.rs:2654` and `export.rs:2774` (the spend lines);
  - `handout.rs:1394` (the `mr current` rerun).

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RA3-I1 (`CardSeats` from the convention on K = 1) | **yes** | D3 (plan L150–176) splits the cases. K = 1 is `of_descriptor` over shape 0: `resolved_paths`, the Fingerprints and Pubkeys TLVs, and `untied_possible_seats`. These are today's `SeatingCard` values (`seating.rs:114–180`), with or without the convention. K ≥ 2 uses the convention (L10036). D4 card 2 is the BIP 48 `upgrade` card, and both guard rows (L461, L471) now name it. |
| RA3-I2 (D9 vs L10154 on K ≥ 2) | **partly** | The plan now states a reading in three rules, (a), (b) and (c), and gives the expected forms. The forms meet L10125 and the "Every card" ruling: the id is in the address parenthesis, at the end of the member heading, and in the `current` and `decode` headings. They do not contradict the stderr trailer "to this shape" (L16391, L20930). But rule (b)'s prefix breaks `member`'s machine output on K ≥ 2 (RA4-I1). Rule (a), scoped to `create` and the kit sheets, leaves out the `mr` reruns that other verbs print (RA4-I2). |
| RB3-I1 (header-layout rows and `m4_*` vectors) | **yes** | FI-1 "Re-quoted (layout)" (L233–244) lists the 11 rows, which A10 reproduces. Their expectations match L10048–10072. §3a's FI-1 row adds `m4_header.rs`, `m4_props.rs` and the 37 vectors. There is a §10 note for the spec thread (L9221) and a PR-body note (FI-11 step 5). |
| RB3-I2 (`keyed`, `has_fingerprints` and the untied list on shape 0) | **yes** | D3 routes all three through `CardSeats` (L168–175). Rule 11 makes the union of the shapes' untied seats well defined. `sorted_groups` and the stubs move to FI-5. Row `fi_card_seating_keyed_seat_only_in_shape_1_pubkeys_tlv` exercises step (a0) on a seat that only shape 1 keys. |
| RB2-I1 (partly in r3) | **yes** | Through RB3-I1, and through RB3-M1 (§3a FI-4 now names the `decode` and `current` snapshots). |

## Counts of NEW findings

**Critical 0 / Important 2 / Minor 2 / Nit 0**

---

## Important

### RA4-I1: Rule (b) prefixes `shape <k>: ` to every stdout line of `member` on K ≥ 2, which corrupts `--for-spend`'s `importdescriptors` JSON, and the row requires it

**Plan:**
- D9 (b), L280–283: "every stdout line of `member`, `address`, `current` and `units` on a K ≥ 2 card names its shape: a line that does not already carry `shape <k> (id <x>)` (c) begins `shape <k>: `".
- Row `fi_shapes_shape_flag_on_every_k2_line` (L655) asserts the same for `member`.

**Spec:**
- L19153–19155: `member --for-spend` "with `--as descriptor` emits `importdescriptors` JSON".
- §7a step (3), L25728–25731, and *Sweep on stock Core*, L25780–25786: the operator imports "`mr member --for-spend --as descriptor`'s JSON with `importdescriptors`".
- The printed step (1), L25839–25840 and L25856: "`mr member … --as descriptor … > import.json`", then "`tr -d '\n' < import.json | bitcoin-cli … importdescriptors`".

**Evidence:** `member.rs:323–328` pushes `serde_json::to_string_pretty` into stdout. The snapshot `m11_golden__member_oh_for_spend_slot1.snap` shows that stdout is the JSON array alone.

**Problem:**
- On a K ≥ 2 card, `member --shape 1 --for-spend` under rule (b) prints `shape 1: [`, `shape 1:   {` and so on. That is not JSON, so Core rejects the import.
- The recovery sweep for any shape's member on a multi-shape card is then blocked at its first step. This is an unmet spec guarantee on the spend path.
- The same rule puts a prefix in front of `--as md1`'s indented md1 strings (`member.rs:336`; L12079, "emits exactly the member's md1 payload"). The operator copies those strings into `md descriptor`.
- L10154 says "printed on every line", but that does not require prefixing the bytes of a machine format. Rule (b) is the plan's reading, and its row makes the defect mandatory.

**Fix:**
- Exempt machine-format stdout from rule (b): the `--for-spend` JSON and the md1 strings.
- Name the shape for those outputs elsewhere. For example:
  - a stderr line `shape <k> (id <x>)`, which works for the JSON too, since JSON has no comment syntax.
- Restate the row so that, on J4, `member --shape 1 --for-spend` stdout parses as JSON and its `desc` values are shape 1's.

### RA4-I2: Rule (a) gives `--shape k` only to command lines that `create` and the kit sheets print, so the `mr member` and `mr current` reruns that `member`, `export` and `address` print on a K ≥ 2 card resolve to shape 0

**Plan:**
- D9 (a), L277–279: "on a K ≥ 2 card, every `mr member|address|current …` line that `create` or a kit sheet prints carries ` --shape <k>`".
- The FI-4 files (L643) name only `create` and `kits.rs` for (a).
- No row covers any other printed `mr` line.

**Spec:**
- L10041 states the minimum.
- §7a's printed step (1), L25839–25840, is "the `mr member … --as descriptor … > import.json` rerun that gives the JSON". Its step (4) rerun is at L25866.
- L10155: "`export` scans every shape's members". Its spend lines must therefore name the member they scanned.

**Evidence (code that prints `mr` lines, none in D9 (a)):**
- `member.rs:503`: the recipe head `mr member <card> --network … --epoch {e} --slot {s} --for-spend…`.
- `export.rs:2654` and `export.rs:2774`: the spend lines `mr member <card> … --for-spend --epoch EPOCH --slot SLOT …`.
- `handout.rs:1394`: `` `mr current … --slot {slot}{tail}` `` from `address` and `member`.

**Problem:**
- On a K ≥ 2 card, `member --shape 1 … --for-spend` prints a recipe whose rerun has no `--shape`. The rerun then exports shape 0's member at (e, s), not shape 1's.
- `export`'s spend line for a shape-1 member does the same.
- Core imports the wrong descriptors. Step (2)'s `listunspent` finds none of the member's coins, or it finds shape 0's coins at the same (e, s). The printed recovery recipe gives a wrong result.
- The `mr current` rerun reports shape 0's epoch for a shape-1 address.
- Rule (b)'s `shape 1: ` prefix on the recipe's stdout lines (where they are on stdout) does not repair the command itself.

**Fix:**
- Widen (a) to every `mr member|address|current|units` command line that any verb prints on a K ≥ 2 card. That covers the recipe head, `export`'s spend lines (per shape) and the `current` rerun.
- Add `member.rs`, `export.rs` 2654 and 2774, and `handout.rs` 1394 to FI-4's (a) files.
- Extend `fi_shapes_shape_flag_on_every_k2_line` to J4's `member --shape 1 --for-spend` recipe and to J4 `export`'s spend lines for a shape-1 member.
- If the spec's L10041 wording is to stay narrower, file the gap for the spec thread in §10, as the plan did for L9221.

---

## Minor

### RA4-M1: `current`'s heading has no position in outputs without a `slot <s>: epoch <e>` line, but §3a counts all 6 `current_*` snapshots as moving

**Plan:**
- D9 (c), L293–295: `current` prints the heading "before its first `slot <s>: epoch <e>` line".
- §3a FI-4 (L346): "the **6** `current_*`".

**Evidence:**
- `current_time_ended` and `current_time_lead_unmet` print only the `tip = …` line on stdout, with no `slot` line.
- `current_mix_2038`'s first slot line is `slot 0: every time lock …`, not `slot <s>: epoch <e>`.

**Fix:** Place the heading by a rule that always applies, for example right after the `tip = …` line. Then the 6 snapshots do all move, and the K ≥ 2 row has a fixed line to find.

### RA4-M2: Rules (b) and (c) contradict each other in wording, and (c) still leaves blocks without a display id

**Plan:** D9 (c)'s `current` bullet (L293–295) says the `slot` lines "stay byte-unchanged". On K ≥ 2, rule (b) prefixes them with `shape <k>: `. "Byte-unchanged" should say "on K = 1".

**Gaps in (c):**
- (c) gives no form for `units` output, which describes a shape's units. On any card it prints no id; on K ≥ 2 it prints only (b)'s bare `shape <k>: `.
- `member --for-spend` prints no id anywhere (see RA4-I1).
- L10125 says "beside every … block" under the "Every card" ruling.

**Fix:** State in (c) which outputs count as blocks. For example, add a `units` heading `shape <k> (id <x>)` on a card argument, and give the `--for-spend` id line on stderr. Alternatively, record that `units` is out of (c)'s scope and say why.
