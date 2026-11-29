# R0: fold I implementation plan, round 3, lens B (buildability and test integrity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `cefdc4cd`. The fold is `git diff b5eb410c cefdc4cd`.
- **Question:** (1) Is each r2 Important (RB2-I1..I5, RA2-I1) and each r1 item marked "partly" (RB-C1, RB-I2, RA-I1, RA-I5) now resolved? (2) Did this fold add a phase that cannot be executed as written, a RED row that needs a later phase, a gate that cannot fail, a false-PASS row, or a wrong path, line, signature or count?
- **Reviewer:** independent R0, read-only. Nothing was built. All evidence comes from greps, scripts and reads at `cefdc4cd`.
- **Line numbers:** plan lines are the plan's own at `cefdc4cd`; code and spec lines are at HEAD.

**NEW findings: Critical 0 / Important 2 / Minor 3 / Nit 2**

## Machine-checked, and holds (not findings)

**A6 as written in the plan** (Kind-letter regex, `\([DPWOFVA]\)`):
- Rows: FI-1 30, FI-2 23, FI-3 40, FI-4 18, FI-5 6, FI-6 41, FI-7 27, FI-8 17, FI-9 4, FI-10 18, total 224.
- [ptr] rows: 38 (FI-3 3, FI-6 12, FI-7 11, FI-8 7, FI-10 5).
- Guard rows: 9 (FI-1 4, FI-4 1, FI-5 1, FI-7 1, FI-8 2).
- Re-quoted plus unchanged names: 19.
- No row name is duplicated.

**§12 is right, and the controller's variant over-counts.** The controller's regex `` /^- `[a-z0-9_]+` \(/ `` also matches the nine re-quoted bullets whose next token is `(L…)` or `(TRACE …`, none of which is a new row:
- FI-1, six: `m7_id_setid_preimage` (L434), `m7_id_digest`, `m4_hdr_slots_gt32_refused`, `m3_eval_s_range`, `m3_eval_branch_formula`, `m7_id_setid_preimage_no_pad`.
- FI-4, two: `m11_fold_address_trailer_every_run`, `m11_decode_print_implied_map`.
- FI-9, one: `jf4_16_…`.

That accounts for 36 − 30, 20 − 18 and 5 − 4. No gate's expected count is wrong as a result:
- §7 step 7 counts against `grep -c '| FI-n |'` in TRACE, not against §12.
- FI-10's RED count is 18 + `fh_1` + 33 = 52, which matches the per-phase [ptr] split.
- Expected RED failures (rows − guards) use the right inputs. RB3-M3 notes one caveat.

**A8** reproduces exactly:
- `Header`: 14 full literals in 13 files (the 14 named at L330–335), 62 `..` updates, 16 fn returns, 2 `md_codec` literals, 2 declarations.
- `SeatingCard`: 3 full literals (`sibling.rs:521`, `corpus_m10a.rs:1482`, `seating.rs:102`).
- `Unengraved`: 5 full literals in 5 files.
- No `Header{` without a space, no aliased import, and no `Self {` inside `impl Header` or `impl SeatingCard` escapes the classifier.

**A9** reproduces every number:
- Snapshots: FI-1 28; FI-4 23 + 2; FI-8 12; FI-9 12 + 2; none 17; 46 in all.
- Sources: FI-8 2; FI-9 5 + 1; `[card` 4; 16-hex 17; FI-4 29; e ≥ 1 chain pins 4.
- The 17 "none" snapshots hold no hex token at all.
- Every snapshot that holds a seat-check value `sc:` (a function of the set id, `render.rs:590`) is already among FI-1's 28.
- The two test sources that hold an `sc:` literal outside FI-1's sets are synthetic format values: `jf7_spec59.rs:501`, and `m10a_kits.rs:1133`, which uses `KIT_SET_ID`.
- Searching for chain values in descriptor form (`<c;c+1>`) finds only `m15_offline.rs` (a comment, L191) and `Fx`, `m3` or `m14` `Fx` sites.
- No other test hard-codes `2 * (S * e + s)`. `m15_offline.rs:317` is the only one.

**The m15 cards in D4.**
- Spec L10032 gives `c = 2·(S_total·e + σ)`, and L10034–10035 makes `create`'s room 16.
- `owner-heir` is made with `--preset classic`, so `slots` = 17 (`m15_offline.rs:191–198`). That gives S_total 33 and (1, 0) at 2·33 = **66**, was 34.
- `3of5-2heirs` is made with `classic --reorder-slot`, so `slots` = 18. That gives (1, 0) at 2·34 = **68**, was 36.
- Every m15 card is made by `create` (L150, L673, L716). So L317's new `2 * ((self.slots + 16) * e + s)` is right for all of them, and the `0:1` rows stay at c = 2.
- §1's m15 line cites hold: L421, L430, L454, L512–517, L554–565, L649.

**D9's placement against the parsers holds.**
- `m14_common/mod.rs:552` takes `.rsplit(' ')` of the `address (` line. `m15_offline.rs:245` strips the exact prefix.
- With address lines byte-unchanged, both stay valid.
- Every `member (` pin in `crates/mr-cli/tests` is one of: a substring, a `starts_with` (`m12_export_fold.rs:422`, `m12_export_scan.rs:512/522`, `pr44_build.rs:370/407`), or `contains`/`has`.
- No literal spans a member line's end (a Python scan for `member (…\n` finds none).
- No `lacks`/`!contains` mentions "shape" or "(id". No test splits a member line on `;`.
- So a `; shape <k> (id <x>)` suffix at the end keeps all 29 sources valid.

**O5 rows in FI-1.**
- `verify` seats through `common::seating_card` → `SeatingCard::of`, then reads `sc.paths()`, `sc.fingerprint`, `sc.keyed_xpub` and `card.seat_letters.len()` (`verify.rs:682–684`, L792).
- `sibling.rs` reads only `paths`, `fingerprint` and `keyed_xpub` (L533–536). Replacing its literal with `SeatingCard::of` is therefore neutral, even though `of` sets `hot`, `named` and `network_given: true`.
- `history.rs` is mr-codec's (`crates/mr-codec/src/history.rs:279–296`), as FI-1's Files say.
- The rows' texts match the code: `KeyInput::label()` is "record N" (`plates.rs:119–125`), and "→ seat @i" is at `seat.rs:200–201`.

**Other cited lines hold:** `convention_path` (`card.rs:253`, returns `Result<OriginPath, Error>`), `eval.rs:380/756/811`, `verify.rs:600/601/607/629/631/637/865/866`, `create.rs:2470/3463`, `header.rs:385–386`, `m1_cli.rs:96–106`.

**trace-quote-check:** `0 new, 193 allowlisted; 0 stale`. The four entries FI-1/4/9 drop are at allowlist L109, L115, L142 and L191, so 189 at FI-11 is right.

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RB2-I1 (FI-1 ripple and address rule) | **partly** | The address rule is now per line, ids are re-pinned per §3a, and the guard parses values. But §3a's FI-1 column omits the existing header-layout rows and the `m4_*` header vectors that FI-1's flag regrouping moves (RB3-I1). FI-4's column omits the two `decode` snapshots (RB3-M1). |
| RB2-I2 (FI-1a scope) | yes | The fields are added to `struct Header`, and the 14 literals in 13 files are named. A8 classifies (reproduced). `Unengraved` has 5 literals in 5 files. |
| RB2-I3 (R1 rows vs unchanged files; verify row needs seating) | yes | O5 is ruled. `CardSeats` is in FI-1; `seating.rs` 37–125, `history.rs` and `sibling.rs` are in FI-1's Files; each row states its exit and text. A completeness gap remains in seating's other shape-0 reads (RB3-I2). |
| RA2-I1 (R1 deferred mid-build) | yes | Decided before RED (O5), recorded in D3, and the erratum covers three files. |
| RB2-I4 (D9 ripple, Core rows) | yes | The placement keeps both parsers valid (verified). The 29 sources are listed, and the Core rows run at FI-4. Two `decode` snapshots are missing from the column (RB3-M1, Minor). |
| RB2-I5 (independent index for the m15 cards) | yes | Both m15 cards are in D4, with 66 and 68 verified against L10032. L317 is rewritten with the room written in the test. J4 is the K = 2 card. D4's own counts are inconsistent (RB3-M2). |
| RB-C1 (r1, partly) | yes | Exactly two `GOLDEN` rows move (verified), from the script's index plus the test's own rust-miniscript derivation. The address rule is per line. Core rows run at FI-1, FI-4 and FI-11. |
| RB-I2 (r1, partly) | yes | Same as RB2-I2. |
| RA-I1 (r1, partly) | yes | Same as RA2-I1. See RB3-I2 for what `CardSeats` does not yet reach. |
| RA-I5 (r1, partly) | yes | D9 fixes the placement. The FI-4 and FI-8 ripples are in §3a, and FI-8 lists the 12 + 2. |

---

## Important

### RB3-I1 — FI-1's flag regrouping breaks the existing header-layout rows and moves the `m4_*` header vectors, and neither the re-quote list nor §3a names them, so FI-1 GREEN cannot close as written

**Plan:**
- FI-1 Files L343 ("flags at 55–113, regrouped into 8 card flags and 6 shape flags").
- FI-1 Re-quoted L432–439, which names `m4_hdr_slots_gt32_refused` only from `m4_header`.
- §3a L299–303 and L307 ("Nothing that prints a value the spec changes is called unchanged"). The FI-1 column lists only id, `mr1`, `[card`, 16-hex and m15 sources, plus "the 127 corpus vectors with an `mr1` string".
- FI-1 GREEN L447–448 ("Re-pin every file in §3a's FI-1 column for those values only").

**Spec:**
- L10044–10046: fold I's grammar "replaces the flag list and field order of *Header fields* below".
- L10050–10051: the card flags are 8 bits (horizon, successor, addendum, shape-table, bundle, path-convention, rounds, seat=letter).
- L10071–10072: each shape block starts with the 6 shape flags. The horizon field moves ahead of the shape block.
- So on every card, K = 1 room 0 included, seat=letter becomes card-flag bit 7, and `delta_blocks` no longer starts at VB + 12.

**Evidence: `m4_header.rs` pins the old layout.**
- `m4_hdr_flag_bit11_position` (L190–193) asserts `flag::ROUNDS == 10`, `flag::SEAT_LETTER == 11` and `header::FLAG_COUNT == 12`, and checks `&s[VB + 12..VB + 17]` (L205).
- `awk` over the file finds these six rows hard-coding old offsets or constants:
  - `m4_hdr_flag_bit11_position`
  - `m4_hdr_horizon_field` (L340, horizon at `VB + 12`)
  - `m4_hdr_time_fields_u32` (L588–589)
  - `m4_hdr_reserved_successor_flag` (L694)
  - `m4_hdr_writer_reserved_zero` (L750)
  - `m4_hdr_vec_u_raw_16_0_17`
- `m4_hdr_field_order` (L133) pins the old field order.
- `m4_hdr_reserved_floor_flag` (L715) enumerates the old 12 flags.
- These rows' TRACE rows are L335, L338, L339, L343, L355, L368, L369, L370 and L1725. For example, L339 is "flag bit 11 counting from 0", which quotes the superseded text at spec L10160–10175.
- `grep -c` finds none of these nine names in the plan.

**Evidence: the vectors.**
- 37 of the 38 `m4_*` vectors hold no `mr1` string. For example, `m4_hdr_vec_all_fields.json` holds header fields, `bundle_list_bits` and `set_id_prefix`.
- Their header bits move with the regrouping, but they are outside §3a's "127 with an `mr1` string".

**Note:** the spec's own Build impact list of rows to re-quote (L9221: "the identity and layout rows (L493, L498, L568, L580, L581, L1292, L1755)") omits these rows as well. The plan inherited the gap.

**Problem:**
- Correct GREEN code fails these rows. The plan bounds GREEN's edits to §3a's FI-1 column, which does not hold `m4_header.rs`; that file appears only as a FI-1a literal site, under "No assertion changes".
- The implementer must either break the rule or rewrite assertions in rows the plan never scoped.
- The TRACE rows keep quoting text that `trace-quote-check` still finds, because the old section is still in the spec, while they describe a dead layout. So the quote gate stays green on rows whose rule no longer holds.
- This is RB2-I1's own class: §3a claims complete classification, and the claim is false.

**Fix:**
- Add the header-layout rows to FI-1's Re-quoted list, re-anchored to L10044–10094: at least the nine above, and whatever else the FI-1 RED run shows failing in `m4_header.rs`, listed in the RED commit.
- Add `m4_header.rs` and the `m4_*` header vectors to §3a's FI-1 column, with "header bits" in the "What moves" cell.
- Say in FI-1 GREEN that these rows' assertions are rewritten to the new grammar.
- File the spec's L9221 omission as an erratum or follow-up for the spec thread.

### RB3-I2 — `CardSeats` reaches only `paths`, `fingerprint` and `keyed_xpub`; seating's Pubkeys-TLV step and its untied-seat list still read shape 0, so O5 "Check every seat" is unmet for keyed seats, and no row can catch it

**Plan:**
- D3 L156–158 ("`paths()`, `fingerprint(i)` and `keyed_xpub(i)` read it").
- FI-1 Files L359–361 (`seating.rs` 37–125 only).
- O5 rows L425–431, which use records and fingerprints only.

**Evidence: four reads still go through shape 0's descriptor, outside L37–125 or outside D3's three accessors.**
- `SeatingCard::keyed()` (`seating.rs:170–180`) collects seat indices from `self.descriptor.tlv.pubkeys`. Seating step (a0), "each seat the Pubkeys TLV keys" (L2704–2706), iterates `self.card.keyed()`, and that is where a seat is filled from, and confirmed by, the card's own xpub.
- `untied_possible_seats(&card.descriptor)` (L1530, in `undecided_plate_lines`) takes `n = resolved_paths(d)?.len()` (L746), which is n₀.
- `has_fingerprints()` (L133–139) reads shape 0's Fingerprints TLV.
- FI-5's seating lines (1936, 5243, 5407–5433, 5791) include none of these.

**Problem:**
- Take a K ≥ 2 card whose seat ≥ n₀ is keyed only in shape k ≥ 1's Pubkeys TLV.
- (a0) never fills or confirms that seat from the card's xpub, so a plate there is not checked against the card's key the way a shape-0 seat's plate is.
- Its untied status is never listed (L1530).
- The ruled guarantee covers these seats. The O5 rows build their K = 3 card with records and fingerprints, so every one of them passes whether or not this is fixed.

**Fix:**
- In D3, route `keyed()` (from `seats.xpubs`), `has_fingerprints()` and the L1530 call through `CardSeats`. Either put L133–180 and L1530 in FI-1's Files, or move them to FI-5 explicitly.
- Add a row: a K = 3 card from `encode_card_shapes` whose seat @2 (used only by shape 1) has a Pubkeys TLV entry.
  - A plate at @2 with a different xpub is refused.
  - The matching plate prints the "seat 2: the card's xpub" confirmation.

## Minor

### RB3-M1 — §3a's FI-4 column omits the two `decode` snapshots that D9's K = 1 shape heading changes

- **Plan:** D9 L263 ("`decode` prints one `shape <k> (id <x>)` heading per shape block", on every card); §3a FI-4 row L308 (23 snapshots with a `member (e, s)` line, plus 2).
- **Evidence:**
  - `cli_tests__m11_golden__decode_oh_shift.snap` and `gs__decode_marked_out.txt` hold no `member (e, s)` line (`grep -c` gives 0), so they are not among the 23. They are only in FI-1's 28.
  - D9 changes them at FI-4.
  - FI-4's FAIL rule (L589–591) permits "the `decode` shape headings", so there is no false FAIL. But the classification is incomplete, and `m11_decode.rs`/`gs_items.rs` are not in FI-4's sources either.
- **Fix:** Add the two snapshots, plus the sources that pin `decode` output, to FI-4's column, for the heading only.

### RB3-M2 — D4's card count is inconsistent: "five named cards", "seven cards", six listed

- **Plan:** D4 L189–190 ("the header field values of five named cards"), L193–197 ("The seven cards: …"), row L417 ("the seven cards").
- **Evidence:** The list holds six items: `upgrade` K = 1 room 0; `create` K = 1 room 16 "(J1, K = 1)"; J4; J3; `owner-heir`; `3of5-2heirs`. The r2 text listed J1 separately (`git diff` L89), and the fold folded it into a parenthesis.
- **Problem:** The `fi_card_identity_matches_independent_script` row compares "the seven cards", so the implementer must guess the seventh.
- **Fix:** Name seven cards, or say six, and change "five named cards" to match.

### RB3-M3 — The `card_seats` plumbing is under-specified: fallible vs infallible, `of_descriptor` has no signature, and the FI-1a vs RED placement decides the guard's RED status

- **Plan:** D3 L145 (`card_seats(&self) -> Result<CardSeats, Error>`), L156 ("filled by `of`"), L164 (`CardSeats::of_descriptor(&d)?`); FI-1a L327–329; FI-1 Signatures L370–378; guard L422.
- **Evidence:**
  - `SeatingCard::of` returns `SeatingCard`, not a `Result` (`seating.rs:65`). Its callers take a value: `common.rs:577`, `history.rs:285`.
  - `CardSeats::of_descriptor` appears nowhere in D3's or FI-1's signatures.
  - FI-1a adds `CardSeats` and the field, but does not say whether `card_seats()` lands there with real shape-0 values or in RED as a `todo!()` stub (D11).
- **Problem:** If it lands as a stub, the guard `fi_card_card_seats_equal_shape_0_on_one_shape_cards` panics at RED, and FI-1's expected RED failures (30 − 4 = 26) are off by one.
- **Fix:**
  - State `of`'s new signature, or how it handles the error.
  - Add `CardSeats::of_descriptor(d: &Descriptor) -> Result<CardSeats, Error>` to FI-1's Signatures.
  - Say that `card_seats()` lands in FI-1a with shape-0 values.

## Nit

### RB3-N1 — §1 L58's "10 other sites" is 14

`grep -rnF 'address (receive, index 0): '` over `crates/mr-cli/tests` finds 14 sites besides `m15_offline.rs:245`. This is harmless, since address lines stay byte-unchanged.

### RB3-N2 — D9's "directly above" is loose

In `cli_tests__m11_golden__address_oh.snap`, the `member (0, 0)` line (L9) is three lines above the `address (` line (L12), with `deadline` and `minimum sensible deposit` in between. "Above, in the same block" is accurate.
