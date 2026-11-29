# R0: fold I implementation plan, round 2, lens B (buildability and test integrity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `b5eb410c`. The fold is `git diff 6dae46e8 b5eb410c`.
- **Question:** (1) Does the fold resolve each round-1 Critical and Important? (2) Did the fold add new defects that block execution or test integrity?
- **Reviewer:** independent R0, read-only. Nothing was built. All evidence comes from greps, scripts and reads at `b5eb410c`.
- **Plan lines** are the plan file's own numbering at `b5eb410c`.

**NEW findings: Critical 0 / Important 5 / Minor 5 / Nit 2**

## Machine-checked, and holds (not findings)

**A6, as run:**
```
FI-1 24  FI-2 23  FI-3 40  FI-4 20  FI-5 6  FI-6 41  FI-7 27  FI-8 17  FI-9 4  FI-10 18  total 220
[ptr] 38   guard 7   re-quoted/unchanged names 19
```
- Every §12 number reproduces.
- [ptr] rows per phase: FI-3 3, FI-6 12, FI-7 11, FI-8 7, FI-10 5.

**A7, as run:** 7 tails.
- 5 in `m10a_refuse_{passphrase_letter,passphrase_twice,seed_count}.json`. The split is 2 + 1 (shared with `passphrase_twice`) + 3 in `seed_count`.
- 2 in the spec.
- This matches §1 L53 and A7 L1096.

**A8, as run:** prints `94` hits over the 16 files listed. The number reproduces, but it does not count what the plan says it counts (RB2-I2).

**D8, the room default and the m15 golden.**
- `m15_offline.rs` `GOLDEN` (L421–482) holds 10 members:
  - e = 1: `owner-heir` `1:0` and `3of5-2heirs` `1:0`.
  - e = 0: the other eight (`0:0`, or `0:1` for the three q13 cases).
- All are made by `create`. With c = 2·(S_total·e + base_k + s) and base₀ = 0, only the e = 1 rows move. **The "exactly two rows" claim holds.**
- The other e ≥ 1 chain pins in the CLI tests are not `create` cards:
  - `jf4_items.rs:214/335`, `m12_export_scan.rs:406`, `pr44_build.rs:299` and `m14_regtest.rs:893/899` all use `Fx` fixtures (Header literal, room 0).
  - So none of them moves.

**D3, compiling.**
- `Header` keeps every field, so `verify.rs` (L601/607/629–631/637/865), `history.rs` and `sibling.rs` still compile.
- The `verify.rs` lines cited in §1 L47 hold at HEAD.

**D4 and the drift gate.**
- The exemption is planned (FI-1 Files L288, D4 L175–177).
- The other tests that walk `tests/vectors` filter by prefix (`m10a_hot.rs:1363`, `m10a_seating.rs:2333`) or look up by name (`m7_identity.rs`, `m10b_vectors.rs`). `Manifest::validate_dir` (`corpus.rs:102`) reads only the manifest.
- So `fold_i_identity.json` disturbs nothing else.
- `--check` can fail: it diffs the script's regenerated JSON against the committed file. The codec row ties the build to that JSON.

**D2 and the gate.**
- `ptr()` flips at FI-10 RED, so every [ptr] row whose expected text is built through `ptr` fails at RED.
- A row that pins the placeholder literally fails after GREEN.
- A row that pins only a pre-pointer prefix still passes at RED, so it shows up as a short RED count. The count's formula has its own defect (RB2-M3).
- Taken together, the gate can fail.

**The 7 guard rows** (L336, 339, 526, 552, 638, 680, 693) are each a legitimate regression row:
- the version is still refused;
- e = 0 addresses do not move;
- K = 1 `verify` is unchanged;
- shape 0 equals the md1;
- the heir keeps the restore note;
- the non-root checklist lines are kept;
- a non-root run has no T23.

**Stubs in RED (D11)** make each crate's single test binary compile. `Unengraved` has no `Default` (`guard.rs:2877`), and FI-8 names its literals.

**fh_1** keeps passing through FI-10 commits 1 and 2:
- The sections go before `### 5d`, after the bullet that holds the `  The texts that end with <the seat-key pointer>` end marker.
- So `fh_items.rs:529–546` extracts the same block.

**The allowlist entries exist:** L109, L115, L142, L191. `trace-quote-check.py` reports `0 new, 193 allowlisted; 0 stale`.

## Round-1 finding → resolved?

| r1 finding | Resolved? | Why |
|---|---|---|
| RB-C1 | partly | The m15 golden is right: only the 2 e = 1 rows move, from the script's index, and the Core rows run at FI-1. But the replacement rule "the 8 address-holding files must not change" is false against the spec (RB2-I1). FI-4's D9 changes the line format the Core rows parse, and they do not run then (RB2-I4). |
| RB-I1 | yes | Shape 0's fields stay on `Header`. The `verify.rs` change is the owner's ruling (D3a). |
| RB-I2 | partly | FI-1a was added, but its "94 literals in 16 files" scope is wrong (RB2-I2). |
| RB-I3 | yes | D11 puts stubs in every RED commit, and FI-8 names the `Unengraved` literals. The count is slightly off (RB2-I2). |
| RB-I4 | yes | `fold_i_identity.json`, the codec comparison row, `--check` in §7 step 8, and the exemption in FI-1's files. |
| RB-I5 | yes | The phases are reordered. FI-6's J3/J3b/heir-plate/T24 rows now follow FI-4's shapes and FI-6's own constants and kit print. |
| RB-I6 | yes | D10, with the scan's coverage stated (L427). A7 reproduces. |
| RB-I7 | yes | `fh_1` is re-quoted in FI-10 (L773), after commit 1's RED/GREEN. |
| RB-I8 | yes | `ptr`, `assert_text`, `POINTER_ROWS`, the two gate rows, and the RED flip. The count formula is defective (RB2-M3). |
| RB-I9 | yes | Each re-quote and its entry drop land in one commit, with 0 new / 0 stale at every phase. FI-11's expected total is off by one (RB2-M4). |
| RB-I10 | yes | TRACE rows are written per phase and counted against `\| FI-n \|`; there is a whole-diff review per phase. |
| RA-I1 | partly | `verify` is settled by ruling. For `sibling.rs` and `history.rs`, the decision is still deferred to an FI-4 "stop and ask", and the code shows it will trigger. The FI-1 `verify` R1 row also needs FI-5 seating (RB2-I3). |
| RA-I2 | yes | The room default is in FI-1 (D8). Its ripple is mis-scoped (RB2-I1). |
| RA-I3 | yes | The `POINTER_PENDING` placeholder sits in position, so both sides of the pointer are built and tested. |
| RA-I4 | yes | D7's shared constants, the new FI-7 row, and the FI-8 destroy-line row marked [ptr]. |
| RA-I5 | partly | D9 and its row are added. The ripple lists snapshots only: the test sources, the Core rows (RB2-I4) and FI-8's checklist line (RB2-M5) are missing. |
| RA-I6 | yes | `fi_checklist_t20_j8_…` is in FI-8 and §5 F10. |

---

## Important

### RB2-I1 — FI-1 requires address-holding files that must change by spec to stay unchanged, and leaves 10 set-id snapshots out of its re-pin

**Plan:**
- §1 L51.
- FI-1 "Addresses" L301–303: "The 8 address-holding files other than `m15_offline.rs` must not change … any drift in them is a FAIL".
- FI-1 GREEN L359–361: re-pin "the 18 CLI snapshots that hold an `mr1` string".

**Evidence, the spec:** L10140–10142 says "every card's bytes, set id and digest change, a one-shape card's included (its flags are regrouped)".

**Evidence, the three address snapshots.** Counts per file:

| File | `mr1` strings | `set id`/`digest` lines |
|---|---|---|
| `cli_tests__m11_golden__address_oh.snap` | 0 | 2 |
| `cli_tests__m12_golden__export_oh_history.snap` | 1 | 2 |
| `cli_tests__m12_golden__export_r21_seeds.snap` | 1 | 2 |

- The last two are in A5's 18 `mr1` snapshots. FI-1 GREEN re-pins them, and L301–303 forbids them to change. The plan contradicts itself.
- Command: `comm -23 <(grep -liE 'set id|digest' snapshots/* | sort) <(grep -lE '\bmr1[02-9ac-hj-np-z]{20,}' snapshots/* | sort)`. It finds **10** snapshots that print a set id or digest but no `mr1` string, so they are not in the 18:
  - `m11_golden__{address_oh, address_open_refused, decode_oh_shift, member_hot_reminder, member_oh_descriptor, member_oh_policy, verify_oh_seeds}`;
  - `m12_golden__export_kfact_refused`;
  - `gs__decode_marked_out.txt`, `gs__verify_marked_out.txt`.
- These are `Fx` cards (`gs_items.rs:12–14`, `m11_common::Fx`). Their ids move with the flag regrouping at room 0.

**Problem:**
- FI-1 cannot close as written: correct GREEN code fails the plan's own FAIL rule.
- The implementer will either break the rule or re-pin 10 files the plan never scoped. Whole-file re-pins are where an address drift would hide.
- RB-C1's round-1 fix said "files"; the guarantee that matters is per address line.

**Fix:**
- Restate the rule per line: in those files, no `address`, `receive:`/`change:` descriptor or `tb1…` line changes, while `set id` and `card digest` lines are re-pinned.
- Add the 10 snapshots to FI-1's re-pin list, ids only.
- `fi_card_epoch0_addresses_unchanged` (L339) already checks addresses by value. Make it parse address lines, not compare snapshot files.

### RB2-I2 — FI-1a's "94 `Header` literals in 16 files" is a grep count, not a literal count; 2 of the hits are `md_codec::Header`

**Plan:** §1 L46, FI-1a L262–263 ("Add `more_shapes: Vec::new(), room: 0` to the 94 `Header` literals in the 16 files A8 lists"), A8 L1102–1104. FI-8 L670 says `Unengraved` has "its 6 literals in 5 files".

**Evidence:** a Python classifier over A8's 94 hits. For each hit it checks for a preceding `->` (return type) and for `md_codec::`. For a literal, it scans the braces for a top-level `..` update.
```
Counter({'update ..': 62, 'fn-return': 16, 'full literal': 14, 'md_codec::Header': 2})
14 full literals in 13 files
```
- The **2** `md_codec::Header` hits are a different struct: `card.rs:448`, `m6_payload.rs:266`.
- The **16** return types include `-> Header {` at `corpus_m4.rs:109`, `m4_header.rs:39/72/79` and `header.rs:420`.
- The **62** `Header { …, ..base() }` updates compile unchanged.
- Only **14** literals need the new fields: `corpus_m4.rs` 2, and 1 each in `create.rs`, `corpus_m5.rs`, `corpus_m6.rs`, `header.rs:999`, `m11_common/mod.rs`, `m13b_upgrade.rs`, `m4_header.rs`, `m4_props.rs`, `m5_fold.rs`, `m5_props.rs`, `m5_rows.rs` and `m4_common/mod.rs`.
- `Unengraved {`: the 6 hits are 5 literals plus one signature (`m9_guard.rs:781`, `fn unengraved(…) -> Unengraved {`).
- FI-1a also never says it adds the two fields, or a `ShapeHeader` stub, to `struct Header` itself. Without them, no literal edit compiles.

**Problem:** This is a misleading count of the edit's scope. Followed literally, adding the fields to the two `md_codec::Header` literals breaks the build (no such field). "94 literals" also inflates the mechanical diff a reviewer must check for "no assertion changes".

**Fix:**
- FI-1a: "add `more_shapes: Vec<ShapeHeader>` and `room: u16` to `Header`, with a minimal `ShapeHeader`, then add them to the 14 full `mr_codec` `Header` literals in 13 files; the 62 `..` updates and the 2 `md_codec::Header` literals are untouched".
- Make A8 print that classification.
- FI-8: "5 literals in 5 files".

### RB2-I3 — With D3's shape-0 `descriptor()`, the R1 rows cannot pass while `sibling.rs`/`history.rs` stay byte-unchanged, and FI-1's `verify` R1 row needs FI-5's seating

**Plan:**
- D3 L132–139 (`Card` keeps `descriptor()` as shape 0's; `hot.rs`, `history.rs`, `create/sibling.rs` and `exit_codes.rs` stay byte-identical; "Card-wide seat checks cover all m card seats (R1)").
- FI-1 row L342 `fi_card_verify_checks_a_seat_only_shape_1_uses`.
- FI-4 rows L522–523.
- R1 L955–964 ("If one cannot pass … stops and asks").

**Evidence, from the spec:** shape 0 uses exactly `@0 … @(n₀−1)` (L10028–10030), so a seat only shape 1 uses is a card seat ≥ n₀.

**Evidence, `sibling.rs`:**
- L517: `let d = c.descriptor().clone();`.
- L521–530 is a **struct literal** `SeatingCard { descriptor: d.clone(), letters: …, … }`.
- L533–534: `let paths = sc.paths()?; let n = paths.len();`. `SeatingCard::paths` (`seating.rs:114`) resolves `self.descriptor` only, so n = n₀.
- Every seat search is `(0..n).filter(|&j| paths[j] == key.path)` (L248, L309, L328, L378), so a key at a seat ≥ n₀ is refused: "… which is no seat's origin path on {label}" (L250).

**Evidence, `SeatingCard`:**
- It derives `Debug, Clone` only (`seating.rs:37`), not `Default`.
- So widening seating by adding a field breaks `sibling.rs`'s literal, and `sibling.rs` must change.
- The only route that leaves `sibling.rs` alone is a `Card::descriptor()` that is not shape 0's, which D3 rules out.

**Evidence, `history.rs:280–296`:** `d = card.descriptor()` (n₀ paths) while `n = card.seat_letters.len()` (m). The fingerprints are looked up by card-seat index `i` in shape 0's TLV.

**Evidence, `verify`:** it seats through `common::seating_card` → `SeatingCard::of` (`seating.rs:65`, `descriptor: card.descriptor().clone()`, L103). FI-1's Files list neither `seating.rs` nor `verify.rs`. D3a builds `verify` in FI-4, and seating is FI-5's file list.

**Problem:**
- The R1 "stop and ask" in FI-4 is near-certain to trigger, after FI-1 has frozen D3. Round 1 (RA-I1) asked for this to be decided before FI-1 RED.
- FI-1's `verify` R1 row is a RED row that needs FI-5 (seating), so FI-1 cannot go GREEN as scoped.
- None of the three R1 rows states its expected outcome: accept, or refuse with which text. So "proves it" cannot be judged.

**Fix:**
- Take the owner question now, before FI-1. Either (a) the item-(13) deviation extends to `sibling.rs` and `history.rs` (card-wide seating, the way D3a does it for `verify.rs`), or (b) a K ≥ 2 card is refused as `--sibling`/`--bundle-card`, with stated text.
- Move `fi_card_verify_checks_a_seat_only_shape_1_uses` to FI-5, or put `seating.rs` 65–125 in FI-1's Files.
- Give each R1 row its expected exit code and text.

### RB2-I4 — D9 rewrites every `member`/`address` line in FI-4, but its ripple lists snapshots only, and the Core rows that parse those lines do not run at FI-4

**Plan:**
- D9 L217–222.
- FI-4 L500–503 ("Ripple: the 23 snapshots … any drift beyond the display-id and 'to this shape' text is a FAIL").
- §7 step 9 L929–933 (Core rows only at FI-1 and FI-11: "No other phase moves an address").

**Evidence, test sources:**
- `grep -lE '"member \(|member \(\{|starts_with\("address \(|"address \(' crates/mr-cli/tests/*.rs crates/mr-cli/tests/*/*.rs | wc -l` gives **29** test sources that pin or parse those lines. These include `m11_member.rs`, `m11_address.rs`, `jf4_items.rs`, `m12_export_*.rs`, `pr44_build.rs`, `m15_offline.rs` and `m14_common/mod.rs`.
- `m14_common/mod.rs:544–555` `address_of` takes the **last space-separated token** of the line starting `address (`.
- `m14_regtest.rs:893/899` pins `"member (1, 0): chain 64,"`.
- `m15_offline.rs:245` strips the prefix `address ({kind}, index {index}): ` and keeps the rest as the address.

**Evidence, the spec:** L10125 prints "shape k (id …)" "beside every address, member and block". D9 applies this to K = 1.

**Problem:**
- If the id sits after the address, `address_of` returns `3f2a9c01)`, and every `#[ignore]`d Core row breaks.
- FI-4 closes green without running them. The break surfaces only at FI-11's owner run, as a defect two phases old.
- The FI-4 FAIL rule covers snapshots, not test sources. So the 29 sources get edited with no stated bound, and some are address checks.

**Fix:**
- Fix D9's placement against the spec's line forms. Either keep the id out of the address token's position, or state where it goes.
- List the test sources in the FI-4 ripple, with the same rule: only the display-id text may change.
- Add FI-4 to §7 step 9's Core-row phases.

### RB2-I5 — The FI-1 GOLDEN re-pin has no stated independent source for the m15 cards' chain index

**Plan:**
- D4 L163–167: five cards — `upgrade` K = 1 room 0, `create` K = 1 room 16, "J1, K = 2", J3 K = 3. They output "the chain index of each (card, shape, e, s) that FI-1 pins".
- FI-1 L304–313: the two GOLDEN rows are re-pinned "only from the script's chain index".

**Evidence:**
- The two moving members are `owner-heir` (1, 0) and `3of5-2heirs` (1, 0). Their S comes from each m15 card's own `create` flags (`m15_offline.rs:103`, `slots`).
- Neither m15 card is one of the script's five named cards. So the script, as specified, emits no index for them.
- J1 is one template (§6 L902; journeys L13–31), not K = 2. The K = 2 journey is J4 (L909). With J1 at K = 1, D4's set holds no K = 2 card at all.

**Problem:**
- FI-1's only independent oracle for the one funds-moving change does not cover the members it is cited for.
- The implementer must improvise the index, plausibly from `mr member` output, which is the non-independence D4 exists to prevent.
- Separately, `m15_offline.rs:317` asserts `let chain = 2 * (self.slots * e + s);` against the template. That assertion fails for the two rows at FI-1, and the plan does not mention it. The tempting fix is to read the chain from `mr`'s output.

**Fix:**
- Add the two m15 cards' (S, e = 1, s = 0) to the script's inputs, or name which script card stands for each.
- Make L317's formula `2 * ((self.slots + 16) * e + s)` for `create` cards, written in the test.
- Correct "J1, K = 2" to J4 (or to the intended K = 2 card).

## Minor

### RB2-M1 — The guard list misses at least one row that passes at RED by design, and several negative-only rows can pass vacuously

- **Plan:** L249, L429, §12 L1012–1014 (expected RED failures = rows − guards).
- **Evidence:**
  - `fi_root_no_fixture_list_or_feature_in_src` (FI-2) asserts an absence that already holds at RED, so it is a guard but is not marked.
  - These rows assert only an absence: `fi_create_root_stdout_holds_no_secret_or_root_fingerprint`, `fi_mr_root_prints_no_ms1_string`, `fi_mr_child_stdout_holds_no_words`, `fi_kits_no_passphrase_in_any_kit_output`. At RED, the verb or flag does not exist: clap prints a usage error to stderr and stdout is empty, so they pass unless they also assert a positive anchor.
- **Fix:** Mark the FI-2 row (guard). Require every "holds no X" row to also assert exit 0 and one positive line.

### RB2-M2 — The drift-gate exemption cites only the name comparison

- **Plan:** D4 L175–177, L288 (`m1_cli.rs:96–100`).
- **Evidence:** `m1_cli.rs:101–106` zips `generated` and `committed` by position.
- **Problem:** Filtering only the name list leaves a misaligned zip. It fails loudly, so this is no false pass.
- **Fix:** Filter `committed` once, before both comparisons.

### RB2-M3 — FI-10's RED count formula double-counts

- **Plan:** L739–740, L1013–1014.
- **Evidence:** 5 of the 38 [ptr] rows are FI-10's own rows: L759, L765, L767, L768, L771. "The rows below (18) plus `fh_1` plus every [ptr] row" gives 57; the distinct count is 18 + 1 + 33 = 52.
- **Problem:** A wrong expected number invites accepting a mismatch, and the mismatch is the signal that catches a prefix-only [ptr] row.
- **Fix:** State 52 (or the union).

### RB2-M4 — FI-11's "190 allowlisted" ignores a fourth re-quoted row's entry

- **Plan:** L781, L530.
- **Evidence:**
  - `scripts/trace-quote-allowlist.txt:115` is `["m11_fold_address_trailer_every_run", "Every run prints \"before the first deposit to this set"]`.
  - `grep -n "Every run prints" design/SPEC_refugium_mr1.md` finds nothing.
  - FI-4 re-quotes the row. §3 L238–239 drops its entry in the same commit, so the total after FI-11 is 193 − 4 = 189.
- **Fix:** Name the entry drop at L530 and expect 189. Or say this re-quote changes only the expectation.

### RB2-M5 — FI-8's K = 1 signer-screen form rewrites a checklist line held by 12 snapshots, with no ripple listed

- **Plan:**
  - FI-8 L682 (the K = 1 form "shape 0 (id …)") and D9 L217–222.
  - FI-4 L502 says snapshots are "Re-pinned once, here".
  - Guard L680 `fi_checklist_non_root_lines_unchanged`.
- **Evidence:**
  - Spec L20926–20931: "before the first deposit to shape <k> (id <x>) …"; "(K = 1: shape 0)".
  - `grep -l "register the policy on a signer" crates/mr-cli/tests/snapshots/*` finds 12. The same text appears in `m13a_create_close.rs` and `jf6_items.rs`.
- **Problem:**
  - Every non-root `create` checklist changes in FI-8.
  - The guard's scope (L19356, item 9a's unrecoverable line) is not stated, so it may be written over the whole non-root checklist and fail at GREEN.
- **Fix:** List the FI-8 ripple with its allowed diff. Scope the guard to the 9a lines.

## Nit

### RB2-N1 — §12's re-quoted/unchanged split is wrong

- **Plan:** L1014–1015.
- **Evidence:** A6's last command prints 19 names: 16 re-quoted (`fh_1` is re-quoted at L773) and 3 unchanged (L697, L775).
- **Fix:** Say 16 re-quoted, 3 unchanged.

### RB2-N2 — FI-10's `ROOT_PROCEDURES` stub cannot be `todo!()`

- **Plan:** L737, D11 L227.
- **Problem:** `ROOT_PROCEDURES` is a `const [(&str, &str); 13]`, and a const cannot have a `todo!()` body.
- **Fix:** Say its RED stub holds 13 empty pairs.
