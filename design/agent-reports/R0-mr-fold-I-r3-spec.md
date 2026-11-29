# R0 review, fold I implementation plan, round 3, lens A (spec fidelity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `cefdc4cd`. The fold is `git diff b5eb410c cefdc4cd`.
- **Spec:** `design/SPEC_refugium_mr1.md` (normative).
- **Inputs:** the r2 reports `R0-mr-fold-I-r2-spec.md` (RA2) and `R0-mr-fold-I-r2-build.md` (RB2).
- **Line numbers:** plan lines are at `cefdc4cd`. Spec and code lines are at the same HEAD.
- **Questions:** (1) Is each r2 Important resolved, and is each r1 item that r2 marked partly resolved now resolved? (2) Did the fold add a new misreading, gap or contradiction? This includes D9 against spec L10041, L10125 and L10154, and the O5 implementation.
- **Reviewer:** independent, read-only. Nothing was built.

**Machine checks run for this review:**
- **A8 classifier (re-run).** It reproduces exactly:
  - `Header`: 14 full literals in 13 files, 62 `..` updates, 16 return types, 2 `md_codec`, 2 declarations.
  - `SeatingCard`: 3 full literals.
  - `Unengraved`: 5 full literals.
- **A9 sets (re-run).** They reproduce:
  - FI-1 snapshots: 28 (18 + RB2-I1's 10).
  - `member (e, s)` snapshots: 23.
  - Signer-line snapshots: 12, plus `jf6_items.rs` and `m13a_create_close.rs`.
  - Line pinners or parsers: 29 test sources.
  - Snapshots in total: 46.
- **Substring pins on `member (` lines.** A grep for `"member \(` in the tests, excluding `contains`/`has`/`starts_with`, finds only these:
  - substring `has` pins, which still pass if a suffix is appended;
  - error-text lines, which are not D9 heading lines.
- **m15 chains.** Before the room, `owner-heir` and `3of5-2heirs` use `--preset classic` (`m15_offline.rs:505–566`), and their epoch-1 chains are 34 and 36. With 16 slots of room, they become 66 and 68, which matches D4.
- **Seating fields in `sibling.rs`.** `sibling.rs` reads only `paths()`, `fingerprint()` and `keyed_xpub()` from its `SeatingCard` (L533–536). Replacing the literal with `SeatingCard::of` therefore changes no output through `hot`, `named` or `network_given`.

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RA2-I1 (`history.rs` and `sibling.rs` deferred to a mid-build stop) | **yes** | O5 is ruled and recorded in D3 (L144–167), §9 and the item (13) check (L1052–1055). The rows are in FI-1 (L425–430), with exit codes and text. R1 is gone. The implementation has a new defect: see RA3-I1. |
| RB2-I1 (address files that must change, and 10 snapshots left out) | **yes** | The rule is now per line (FI-1 "Addresses"). §3a's FI-1 column has 28 snapshots, which reproduces. `fi_card_epoch0_addresses_unchanged` parses values and does not compare files. |
| RB2-I2 (the 94-literal count) | **yes** | FI-1a adds the fields to `struct Header` and names the 14 literals. A8 is now a classifier, and it reproduces. |
| RB2-I3 (R1 rows, and `verify`'s row needing seating) | **yes** | The `seating.rs` 37–125 lines are in FI-1's files. Each O5 row states its exit code and text. There is a one-shape guard row. |
| RB2-I4 (D9 placement, parsers, Core rows) | **yes** for what it raised | The id goes at the end of the `member` line. `address` lines are byte-unchanged, so `address_of` and the `m15_offline.rs:245` prefix stay valid. The ripples are in §3a, and the Core rows run at FI-4. The K ≥ 2 side is a new gap (RA3-I2). |
| RB2-I5 (no independent chain source for the m15 cards) | **yes** | D4 now has seven cards, including the two m15 cards with chains 66 and 68. The K = 2 card is J4. L317 hard-codes the room in the test. |
| RB-C1 | **yes** | Through RB2-I1 and RB2-I5 (above). |
| RB-I2 | **yes** | Through RB2-I2. |
| RA-I1 | **yes** (decided before RED) | O5 extends the item (13) deviation to `sibling.rs` and `history.rs`. The erratum follow-up covers all three files (§7 FI-11 step 3). See RA3-I1 for a defect in the `CardSeats` definition. |
| RA-I5 | **yes** for K = 1; **partly** for K ≥ 2 | On K = 1, D9 meets L10125 under a defensible reading of "beside" (see RA3-M1). On K ≥ 2, the new byte-unchanged rule for `address` lines conflicts with one reading of L10154 (RA3-I2). |

## Counts of NEW findings

**Critical 0 / Important 2 / Minor 1 / Nit 0**

---

## Important

### RA3-I1: `CardSeats` derives every seat's path from the convention, so it is wrong on K = 1 cards without the path convention, and the plan's "K = 1 equals today" claim is false under its own definition

**Plan:** D3, L144–155:
- "Each seat's path is `card::convention_path(seat: u8, round: u32, network: Network)` … (`card.rs:253`; every K ≥ 2 card has the path convention, L10036)".
- "For K = 1 it equals today's shape-0 values (row `fi_card_card_seats_equal_shape_0_on_one_shape_cards`)".
- After L156, `SeatingCard`'s `paths()`, `fingerprint(i)` and `keyed_xpub(i)` read `CardSeats`.
- `history.rs` takes paths from `card.card_seats()?` (L165).

**Spec:** L10701–10703, *Cards without the convention*: "Only `upgrade` writes a card with the flag clear: an md1 wallet whose keys sit at other paths (BIP 48 accounts, say) keeps its explicit paths in P, and has no purpose number and no rounds field." L10036 says "Shapes need the path convention", which constrains only K ≥ 2.

**Problem:**
- The justification the plan cites covers K ≥ 2 only, but the definition is stated for every card. The tests already include cards with the flag clear (`path_convention: false` in `m13b_upgrade.rs`, `m4_*` and `m5_*`).
- On such a card (K = 1, explicit BIP 48 paths), `convention_path` returns `m/270028'/c'/i'`, not the card's paths. Three things break:
  - `verify`, which seats through `SeatingCard::of` (`seating.rs:65`);
  - `create --sibling`, which refuses every correct key as "which is no seat's origin path";
  - `history.rs`'s hot search, which compares keys at the wrong paths.
- That is a wrong result on every upgraded non-convention card.
- The two guard rows (L422, L430) name no non-convention card, so they can pass on convention cards while the regression ships. The existing suite may catch it, but only as a red GREEN after the plan has been followed literally.

**Fix:** Define `card_seats()` per case, and name a non-convention card in both guard rows.
- K = 1: shape 0's `resolved_paths` and TLV, which are today's values. This is `CardSeats::of_descriptor(shape 0)`, which the plan already names for the md1 branch.
- K ≥ 2: the convention (which the card must have).
- In `fi_card_card_seats_equal_shape_0_on_one_shape_cards` and `fi_card_sibling_and_history_one_shape_output_unchanged`, include an `upgrade` card made from a BIP 48 md1 (flag clear).

### RA3-I2: D9 makes `address` lines byte-unchanged on every card, which conflicts with one reading of L10154 on K ≥ 2 cards

**Plan:** D9, L254–266. "`address (receive|change, index i): <addr>` lines are **byte-unchanged**", with no K limit. The id goes on the `member` line only. The row `fi_shapes_shape_flag_on_every_k2_line` (L600) cites L10040 and L10154 but states no expected form.

**Spec:** There are two texts, and they can be read two ways:
- L10040–10041 (*Shapes*): "Every `member`, `address` or `current` line `create` or a kit sheet prints on a K ≥ 2 card carries its `--shape k`". This means command lines that `create` and kit sheets print.
- L10153–10155 (*Verbs*): "`member`, `address`, `current` and `units` take `--shape k` (default 0), printed on every line of a K ≥ 2 card". Item (2)'s build note, L9097, repeats it: "`--shape k`, printed on every K ≥ 2 line". This reads naturally as the shape being printed on these verbs' own output lines.

**Problem:**
- Under the *Verbs* reading, a K ≥ 2 `address --shape 1` run's address line must carry the shape. D9 now guarantees that it does not.
- `current`'s output has no `member` line: its lines are `slot s: epoch e` (`current.rs:207–210`). So D9's placement gives `current` and `units` no shape on K ≥ 2 at all.
- The fold added the unconditional byte-unchanged rule. The row that should decide the question has no stated form, so a GREEN implementer can satisfy either reading, and the reviewer cannot tell which one the plan meant.
- The constraint that motivated D9 (the parsers in `m14_common` and `m15_offline`) applies only to K = 1 cards. No existing parser sees a K ≥ 2 line, so it does not force the K ≥ 2 form.

**Fix:**
- State in D9 which reading of L10154 the plan takes.
- If it is the *Verbs* reading:
  - limit "byte-unchanged" to K = 1;
  - give the K ≥ 2 form of the `address`, `current` and `units` lines, for example with `shape k` inside the parenthesis, so the address stays the last token.
- If it is the *Shapes* (command-line) reading, say so, and give `fi_shapes_shape_flag_on_every_k2_line` its expected lines from `create` and kit sheets.
- Either way, give the row its expected text.

---

## Minor

### RA3-M1: D9 says the id sits on the `member` line "directly above" the address. It does not, so the claim that this is "beside" rests on a false description

**Plan:** D9, L259–262: "the id sits on the block's `member` line directly above (that is 'beside')".

**Evidence:** In `cli_tests__m11_golden__address_oh.snap`, two lines sit between the `member (0, 0): chain 0, receive chain` line and the `address (receive, index 0): …` line: `deadline: …` and `minimum sensible deposit ≈ …`. The `member` line is the block's heading, not the line directly above the address.

**Spec:** L10125, "printed 'shape k (id 3f2a9c01)' beside every address, member and block".

**Problem:** Reading "beside" as "in the block's heading" is defensible for K = 1. The plan should state that reading as it is, not describe a layout that does not exist. A reviewer who checks the claim against output will find it false.

**Fix:** Say "on the block's `member` heading line, which every address line follows within its block".
