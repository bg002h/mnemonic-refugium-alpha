# R0: fold I implementation plan, round 4, lens B (buildability and test integrity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `6fc4eb9f`. The fold is `git diff cefdc4cd 6fc4eb9f`.
- **Question:** (1) Are RB3-I1, RB3-I2, RA3-I1, RA3-I2 and RB2-I1 resolved? (2) Did this fold add a phase that cannot be executed as written, a RED row that needs a later phase, a gate that cannot fail, a false-PASS row, or a wrong path, line, signature or count?
- **Reviewer:** independent R0, read-only. Nothing was built. All evidence comes from greps, scripts and reads at `6fc4eb9f`.
- **Line numbers:** plan lines are the plan's own at `6fc4eb9f`. Code and spec lines are at HEAD.

**NEW findings: Critical 0 / Important 2 / Minor 4 / Nit 1**

## Machine-checked, and holds (not findings)

- **A10 reproduces as written.**
  - `m4_header.rs`: 10 rows. `m4_props.rs`: `m4_hdr_prop_roundtrip`. `m4_common`: two hits.
  - 38 `m4_*` vectors, 37 of them without an `mr1` string.
  - Every TRACE line in "Re-quoted (layout)" (L486–495) matches: 338, 339, 343, 355, 368, 369, 370, 442, 705 and 1725. `m4_hdr_prop_roundtrip` has no TRACE row.
  - None of the 11 rows has an allowlist entry, as the plan says.
- **The re-quote expectations match spec L10048–10087.** Successor is card-flag bit 1, rounds bit 6 and seat=letter bit 7. The horizon follows the card flags. delta_seconds and anchor_time are block fields (c) and (e), and U is (f).
- **D3 cites hold.**
  - `SeatingCard::of(card: &Card, network: Network) -> SeatingCard` is at `seating.rs:65`. Its callers are `common.rs:577` and `history.rs:285`.
  - `resolved_paths` is at `card.rs:616`, `convention_path` at `card.rs:253`, and `decode_card_bits` at `card.rs:964`. `untied_possible_seats` is at `seating.rs:745`, and its call at L1530.
  - The shape-0 reads are at L133 (`has_fingerprints`), L170 (`keyed`) and L2705 (`a0`).
  - The `SeatingCard` literals are at `sibling.rs:521`, `corpus_m10a.rs:1482` and `seating.rs:102`. The sibling and m10a sites are in `Result` contexts, so `of_descriptor(&d)?` is usable there.
  - `Card` has private fields, so a stored `seats` field breaks no outside literal.
  - Decode already resolves paths. So making `card_seats()` infallible and computing it at decode adds no new decode failure.
- **The guard rows pass at RED, legitimately.** `card_seats()` lands in FI-1a with `of_descriptor` values. At that point only K = 1 cards exist, and the BIP 48 `upgrade` card can be made with today's `mr upgrade`. FI-1's RED failures are 31 − 4 = 27, and the new row panics at RED on `encode_card_shapes`'s `todo!()`.
- **D9's parser claims hold** (read, not inferred).
  - `m14_common/mod.rs:544–555` takes `rsplit(' ')`, the last token.
  - `m12_export_history.rs:69` uses `split_once("): ")`. On `address (receive, index 0, shape 0 (id x)): a`, the first `"): "` starts at the second `)`, so `.1` is the address.
  - `epoch_of` (`m14_common/mod.rs:716`) strips the prefix `slot {s}: epoch `. That is valid on K = 1, where the heading is a separate line.
  - The 6 `\n`-ended pins are in `m11_current.rs` and `jf_items.rs`.
  - `m15_offline.rs:245` is the exact-prefix site.
  - The 16 sites are in 7 files (7/3/2/1/1/1/1), 14 of them the `index 0` receive form.
  - The only `address (` pins outside the 16 are `lacks(…"address (receive")` and `lacks(…"address (")`, which stay valid.
  - Only `address.rs:246` prints the line. `address_oh` is the only snapshot that holds one.
  - No whole-stdout equality on `current` output: `jf4_items.rs:770`'s `lines().next()` reads a heir file.
- **Core rows at FI-4** (§7 step 9, L1081–1086). `m14_regtest.rs` reads `member (1, 0): chain 64,` by substring and addresses via `address_of`. Both survive D9 (c).

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RB3-I1 (`m4_*` layout rows and vectors) | **partly** | The 11 rows are named, re-anchored and given expectations, and §3a lists `m4_header.rs`, `m4_props.rs` and the 37 vectors. But the two test-side **oracles** that encode the old 12-flag layout are not scoped. About 90 functions in 9 files depend on them, and A10 misreads one oracle and does not scan the other. The plan's net for further failures runs at RED, where nothing can fail yet. See RB4-I1. |
| RB3-I2 (seating's other shape-0 reads) | **partly** | `has_fingerprints`, `keyed()` and L1530 now go through `CardSeats` (cites verified). But the new row needs the per-shape stub check, which the plan defers to FI-5, and FI-5's Files do not carry the deferred lines. See RB4-I2. |
| RA3-I1 (`CardSeats` on non-convention K = 1) | **yes** | K = 1 is `of_descriptor` over shape 0, and K ≥ 2 uses the convention. D4 card 2 is the BIP 48 `upgrade` card, and both guard rows include it (L464, L475). |
| RA3-I2 (K ≥ 2 verb lines) | **yes** | D9 (a), (b) and (c) give exact forms with the address kept as the last token. `fi_shapes_shape_flag_on_every_k2_line` and `fi_shapes_display_id_on_a_one_shape_card` state their expected text. The parser and pin list is verified above. |
| RB2-I1 (FI-1 ripple, complete classification) | **partly** | Same residue as RB4-I1: §3a's FI-1 column still omits the files that hold or consume the old-layout oracles. |

---

## Important

### RB4-I1 — Two test oracles hard-code the old 12-flag layout. Neither is scoped, about 90 functions in 9 files depend on them, and the plan's net for unlisted failures runs at RED, where none can fail

**Plan:**
- "Re-quoted (layout)" L484–495. It closes with "`m4_common/mod.rs` `default` (L184) follows" and says "the FI-1 RED run lists any further `m4_*` failure in its commit".
- §3a FI-1 row, L345.
- GREEN L503: "Re-pin every file in §3a's FI-1 column for those values only".
- A10, L1324–1339. Its stated result is "`m4_common/mod.rs`: the `default` helper".

**Evidence:**
- **Oracle 1: `m4_common::Raw`.**
  - `pub fn flags(&self) -> [bool; 12]` (`m4_common/mod.rs:216`) lists the old 12 flags by position.
  - `pub fn bits` (L237) writes version, 12 flags, axis, horizon + floor, then U and S. That is the old field order.
  - `pin` (L370) asserts that encoder bits equal `raw.bits()`. `refused` (L384) decodes `raw.bits()`.
  - A10's two `m4_common` hits (L240, L287) are inside `Raw::bits`, not `default`. A10's `\s*fn` regex skips `pub fn`, so `cur` stays at `default` (L184), which holds no layout. `Raw::flags` produces no hit at all.
- **Oracle 2: `m7_common::scan_header` and `set_id_header`.** This is the independent set-id and digest oracle.
  - `m7_common/mod.rs:42`: `pub const CLEARED_FLAGS: [usize; 4] = [4, 7, 8, 11]`.
  - L127: `pub flags: [bool; 12]`.
  - L138: `let mut f = [false; 12]`.
  - L288/294: the set-id form clears these old positions.
  - A10 does not scan `m7_common`. Its regex matches `SET_ID_CLEARED_FLAGS`, not `CLEARED_FLAGS`.
- **Consumers.** Functions that call `pin`, `refused`, `Raw {`, `raw_rows`, `header_bits`, `oracle(` or `scan_header`, counted by a Python scan:

  | File | Functions |
  |---|---|
  | `m4_header.rs` | 46 |
  | `m5_rows.rs` | 15 |
  | `m4_props.rs` | 1 |
  | `m5_fold.rs` | 1 |
  | `m5_props.rs` | 1 |
  | `m7_identity.rs` | 12, including `m7_id_oracle_sweep`, which iterates `CLEARED_FLAGS` at L968 |
  | `m7_props.rs` | 2 |
  | `m8_chunks.rs` | 11 (`header_bits` L134 builds a `Raw` and feeds `m7_common::oracle` via `assert_ids_match_oracle` L185) |
  | `m8_props.rs` | 1 |

  The 11 rows already listed are among these.
- **A third builder.** mr-codec `corpus_m5.rs` builds raw-header vectors with `B::start(V, &[header::flag::SEAT_LETTER])` (L205, L242: version, 12 flags, then U). Its refusal outcomes are computed at generation (`corpus.rs:358`). FI-1's Files list `corpus_m4.rs`, `corpus_m7.rs` and `corpus_m10a.rs` as "recomputed", but not `corpus_m5.rs`, which appears only as a FI-1a literal site.
  - If `flag::SEAT_LETTER` survives as 7, this compiles. The vectors then encode misaligned bits, and only `m5_row_corpus_refusal_kinds`' kind coverage stands between that and a silent change in what each vector refuses.
- **The net runs at RED.** At FI-1 RED the encoder and decoder are unchanged: only `todo!()` stubs are added, per D11. Every existing `m4_*`, `m5_*`, `m7_*` and `m8_*` row therefore passes at RED, so "the FI-1 RED run lists any further failure" cannot list anything. These rows fail first at GREEN, where L503 bounds the edits to §3a's column, and that column holds none of `m4_common`, `m7_common`, `m5_*`, `m7_*`, `m8_*` or `corpus_m5.rs`.

**Problem:**
- FI-1 GREEN cannot close as written. Correct encoder code fails about 90 functions through the two oracles, and the plan neither scopes rewriting them nor permits editing their files.
- Rewriting the oracles is real work, not "`default` follows". Each is an independent spec-text encoder or parser, and each must be rewritten from L10048–10087, not copied from the new `header.rs`. Otherwise the m4, m7 and m8 identity rows stop being independent checks.
- This is the RB2-I1/RB3-I1 class again: §3a claims a complete classification, and A10, offered as the check of that claim, misses both oracles.

**Fix:**
1. Add to FI-1 Files and §3a's FI-1 column:
   - `m4_common/mod.rs` `Raw::flags` (L216) and `Raw::bits` (L237), rewritten to the card grammar: 8 card flags, horizon + floor, K/S_total, and shape block 0's 6 shape flags and fields (b)–(i). `force_flags` indices follow.
   - `m7_common/mod.rs` `CLEARED_FLAGS` (L42), `HeaderScan.flags` (L127), `scan_header` (L134) and `set_id_header` (L288), rewritten from the spec text, independent of `header.rs`.
   - `corpus_m5.rs` L205/L242 (`rows_prefix`, `none_s2`).
   - The consumer files `m5_rows.rs`, `m5_props.rs`, `m5_fold.rs`, `m7_identity.rs`, `m7_props.rs`, `m8_chunks.rs` and `m8_props.rs`, marked "pass unchanged once the oracles follow; any other edit is listed".
2. Fix A10:
   - match `^\s*(pub )?fn`;
   - scan `crates/mr-codec/tests/*_common/mod.rs` and `crates/mr-codec/src/corpus_m*.rs`;
   - add `CLEARED_FLAGS|\[bool; 12\]|\[false; 12\]|B::start` to the regex;
   - state the true attribution (`Raw::flags`/`Raw::bits`, not `default`).
3. Move the net to where it can fire. Make it GREEN's first full-suite run: every pre-existing row that fails is listed in the GREEN commit and classified (oracle follows / re-quoted / FAIL).

### RB4-I2 — The new FI-1 row `fi_card_seating_keyed_seat_only_in_shape_1_pubkeys_tlv` needs FI-5's per-shape stub check, and FI-5's Files do not carry the reads D3 defers to it

**Plan:**
- Row L465: "a plate at @2 with another xpub is refused as a shape-0 keyed seat's would be (same text, seat @2); the matching plate is seated by step (a0)".
- D3 L176–177: "`sorted_groups` (L949, L1091, L2365) and the stub reads (L2193, L2282, L4283) become per shape in FI-5".
- FI-5 Files L682: "`seating.rs`: 1936, 5243, 5407–5433, 5791".

**Spec:** L10126–10133: shape k's stub is the template id of P⁺_k, and "a seat's mk1 plate is minted with the distinct stubs of the shapes that use the seat". So a correct plate for seat @2, used only by shape 1, carries shape 1's stub alone. That stub "matches no md1" (L10134), so it is not shape 0's.

**Evidence:**
- Before seating reaches `a0`, `Seater::new` takes `plates::card_stubs(&card.descriptor)` (`seating.rs:2282`), shape 0's stub, and runs `plates::check_stubs_on` (L2326–2331).
- For a plate whose stubs do not match, `check_stubs_on` returns `Error::StubMismatchVerify` under `verify` (`plates.rs:1042–1047`). Under create, upgrade, member, address and for-spend it returns `Error::StubMismatch` (L1049–1063), unless `--accept-stub-mismatch` or a witness is given.
- So at FI-1 GREEN a spec-correct plate at @2 is refused with the stub-mismatch text in both halves of the row. The refusal is never the keyed-seat text, and the plate is never seated by `a0`.
- The row passes at FI-1 only if the test mints @2's plate with shape 0's stub, which is a non-spec plate, or passes `--accept-stub-mismatch`. The row names neither, and no verb.
- None of L949, L1091, L2193, L2282, L2365 or L4283 is in FI-5's Files (L682). `fi_stubs_check_passes_any_stub_of_any_shape` is FI-5's row for the check, but the deferred lines have no owning file entry.

**Problem:**
- This is a RED row that needs a later phase. Built with correct plates, it fails FI-1 GREEN.
- Built so that it passes at FI-1, it fixes a non-spec plate as the expectation.
- The FI-5 deferral D3 relies on is not carried into FI-5's Files.

**Fix:** Either option works:
- Use **records** in FI-1's row (`verify --keys`, where records are keys and bypass the stub check). Move the plate half to FI-5 as a row there, with @2's plate minted with shape 1's stub.
- Or move the whole row to FI-5.

Either way, add L949, L1091, L2193, L2282, L2365 and L4283 to FI-5's `seating.rs` Files.

## Minor

### RB4-M1 — §3a's "none" count is 11, not 9

- **Plan:** L350, "the **9** that hold none of these values (… `units` and stderr-only snapshots)".
- **Evidence:** A9's own "none" command still prints 17. Taking out the 6 `current_*` that now move at FI-4 leaves 11:
  - `address_hot_compromised` and `address_hot_off_retired`: refusals with a `tip =` stdout line and no `member`/`address` line;
  - `units_three`;
  - `gs__create_height31_err`, `gs__decode_marked_err` and `gs__verify_marked_err`;
  - the 4 `m13a_fold_r5__*_units`;
  - `pe__create_height8_err`.
- None of them moves, so there is no false FAIL. The count and A9's "→ 17" are stale.
- **Fix:** Say 11, and update A9's "none" line to exclude `current` (or state 17 − 6).

### RB4-M2 — The D9 file list misses `units.rs` and most of the command-line printers

- **Plan:** L643, "`units` (`main.rs`) … and the command lines `create` and the kit sheets print (mr-codec `kits.rs`)".
- **Evidence:**
  - `main.rs` holds only `UnitsArgs` (L81) and dispatch (L138). The output is `crates/mr-cli/src/units.rs`.
  - `mr member|address|current` command lines are formatted in mr-codec `handout.rs` (9), `export.rs` (2), `plates.rs` (3), `guard.rs`, `history.rs` and `kits.rs` (1 each, prose).
  - They are also formatted in mr-cli `create/uprun.rs` (3), `create/seedrun.rs` (2), `export.rs` (3), `member.rs` (2), `create/policy.rs`, `create/sibling.rs` and `create.rs`.
- The row is defined by output, so it catches a missed site, and this is not blocking.
- **Fix:** Name `units.rs` and the printers, or say "every site `grep -rnE 'mr (address|member|current)\b'` finds".

### RB4-M3 — FI-1's guard `fi_card_epoch0_addresses_unchanged` parses lines that FI-4's D9 (c) rewrites, and FI-4's ripple list does not include it

- **Plan:** L463 (the guard "parses the address and chain values out of the outputs"); FI-4's ripple (L300, L346, L644–646: "the 16 address-prefix sites … and `m15_offline.rs:245`").
- **Problem:** If the guard parses with the HEAD prefix `address (receive, index 0): `, it fails at FI-4 and needs an edit FI-4 does not list.
- **Fix:** Say the guard takes the last token of the `address (` line, as `address_of` does. Or add `fi1_cards.rs` to FI-4's ripple.

### RB4-M4 — The K = 1 `card_seats` guard compares a function with its own definition

- **Plan:** L464, "`card_seats()` equals `CardSeats::of_descriptor(card.descriptor())`". D3 L150–155 defines the K = 1 case as exactly that.
- **Problem:** The row can fail only on a K-dispatch error. That is RA3-I1's failure mode, so the row is worth keeping. It cannot detect `of_descriptor` itself differing from today's `paths()`/`fingerprint()`/`keyed_xpub()`/`untied_possible_seats()`. Its independence rests on the sibling/history byte guard (L475) and the existing suite.
- **Fix:** Also assert the four fields against values computed directly from the descriptor with HEAD's functions: `resolved_paths`, the TLV, and `untied_possible_seats`. Or state in the row that it is a dispatch guard only.

## Nit

### RB4-N1 — Stale wording on D9's reach

- §7 step 9 (L1084–1085) says FI-4 runs the Core rows because "D9 changes the `member` lines `m14_regtest.rs` reads". D9 (c) now also rewrites the `address` lines, which `address_of` still parses.
- D9 (L299–302) lists `m11_address.rs:530`'s `starts_with` beside "the 16 address-prefix sites", but it is one of the 16.
