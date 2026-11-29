Verdict: GREEN. 0 Critical, 0 Important, 1 Minor, 1 Nit.

# Whole-diff review r2: mr M5 fold (rows and slot-table presets)

- **Scope:** `git diff fd012a1..m5-rows` in `/home/claude/wt/mr-m5`. That is three commits: `5c1944f` (RED), `c49cf7f` (GREEN) and `cb4d454` (docs). 24 files, +1118/-109.
- **Inputs:**
  - the r1 report, `whole-diff-mr-M5.md`. The copy committed in the worktree is byte-identical to the one in the main repository;
  - the spec at `a3897e5`: §5 (epoch-0 validity), §5a L2487 and L2601, and §3 "Canonical bytes";
  - the fold's changes to FOLLOWUPS, the plan, the errata and TRACE.
- **Method:**
  - I read the whole source diff, `tests/m5_fold.rs`, and the `m4_header.rs`, `m5_rows.rs` and `m5_props.rs` diffs.
  - I wrote and ran my own probe of the evaluator change (item 1) and two mutation probes. All of them ran in a scratch copy made with `git archive`, which I then deleted.
  - I parsed the new and changed vectors with my own Python parser from r1, which is written from the spec.

## Gates (each run once in the worktree; output saved to a file and grepped)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0. **224 passed**, 0 failed, 2 ignored (both from earlier phases) |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| `RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps` | EXIT 0 |
| `ci/repro/vendor-freshness.sh` | OK |
| M5 TRACE rows by exact name | There are 27 distinct `\| M5 \| m5_…` names. Each is defined exactly once in `tests/m5_*.rs`, and each shows `test <name> ... ok` in the log. The new row `m5_row_no_path_slot_recovery` is in `m5_fold.rs` |
| Corpus | The diff adds six M5 vectors and changes two existing M5 vectors (`addwait_partial_root`, `none_s_mismatch`). It changes one M4 vector. The `manifest.json` diff has additions only. No M1-M3 vector, M3 test or `corpus_m3.rs` line changed |
| Cleanup | I deleted `target/`, my scratch copy and my logs. `git status` shows the worktree clean. A stray `/home/claude/wt/f-red.log`, outside the repository, is the implementer's; I left it |

## 1. I1: a slot with no spending path now fails on its own in `Evaluator::from_walk`

**The change.**
- `Evaluator::build(.., strict)` stores `Vec<Result<Shape, Error>>`.
- In lenient mode (`from_walk`), only `NoSpendingPath` is stored per slot. Every other error still returns at once.
- The check for a delta absent for a kind some slot produces now runs over `shapes.iter().flatten()`. That is right, because a slot with no path produces no lock.
- `member()` returns the stored error for that slot, after the existing slot-range, axis and epoch checks. `shapes` is read nowhere else: no path to a `Shape` bypasses `member()`.

**`Evaluator::new` is unchanged.** With `strict = true`, every `apply_row` error returns at once, exactly as the old `?` did. Every shape is then `Ok`, so the flatten loop sees what the old loop saw. `corpus_m3.rs` calls only `new` (lines 892, 926 and 934), and no M3 test or vector changed.

**My probe.** The template is `TWO_ANDOR`, with rows `scale:-1 …`, `off off keep keep` (which empties the first `andor`), `… set-wait:7 …` and `keep keep off keep`. With `from_walk`:
- slots 0, 1, 3 and 4 derive, and are valid on the chains 2s;
- slot 2 gives `NoSpendingPath { slot: 2 }`, `member_valid` is false for it, and so are `last_valid_epoch == None` and `member(1, 2) == NoEpochAxis`;
- `writer_table` and `Evaluator::new` both refuse, with `NoSpendingPath { slot: 2 }`.

With two slots that have no path, `new` names the first, `from_walk` records both, slot 0 derives, and `set_last_valid_epoch` is `Some(0)`.

Nothing is masked: a structural refusal (`OpRefused`, slot 2), or a deadline-function refusal on a later slot, still refuses the table after a slot with no path.

**No other route derives the bad slot.**
- `member_valid`, `last_valid_epoch` and `set_last_valid_epoch` go through `member()`.
- `first_receivable_epoch` does not read `shapes`.
- `row(s)` returns only the row text.

So no member, script or address is ever produced for the bad slot.

**Mutation probes.**
- **(a)** I made the lenient branch also fire in strict mode (`if !strict || true`). `m3_eval_removal_table` and `m5_row_no_path_slot_recovery` failed.
- **(b)** I deleted the slot-refusal check in `writer_table`. `m5_row_no_path_slot_recovery`, `m5_row_no_spending_path_refused` and both corpus tests failed.

Both of the constructor's modes, and the writer's refusal, are therefore pinned by tests.

## 2. n2: the header refuses preset `none` with S ≠ 1

**The rule.** `check_preset_slots` runs both on decode, as the preset id is read (before the own-wallet field), and on encode. It refuses `none` with S ≠ 1 as `PresetSlotMismatch { expected: 1 }`. `classic` still decodes at any S, because its S needs the template.

**Six M4 tests changed.** They are `flag_bit11_position`, `s_field`, `ownwallet_layout`, `ownwallet_no_marks_refused`, `rows_form_needs_codec` (its `slots_gt32` loop) and `symbols_and_truncation`. Each needs S > 1 on a preset card, and each change only swaps the preset stand-in from `none` to `classic`:
- a `table: classic()` beside S > 1; or
- `preset: Some(CLASSIC)` in the raw builder.

No assertion, expected refusal or other field changed. `m4_hdr_s_field` still pins S = 1 with `none`, and pins each of S = 2 … 32 with `classic`, for both the struct and the raw bits. The rows-form M4 tests (such as the all-flags header) are unaffected.

**The M4 vector.** `m4_hdr_vec_ownwallet_no_marks_refused` differs in exactly one bit: index 26, the low bit of the 2-bit preset id at 25-26, which goes from `00` to `01`. The length stays 29. One symbol changes (`q` to `g`), and the refusal text is unchanged. The own-wallet marks it exercises sit at the same bits.

**The M5 vector.** `m5_row_vec_none_s_mismatch_refused` is now raw bits. My parser reads it as preset 0 with S = 2, and the crate refuses it at the header.

## 3. New vectors, the sign of a zero argument, and the M6 refusal order

**The five missing-target vectors, plus the partial-root split.** My parser decodes each one to the row intended:

| Vector | Row decoded | Refusal on the template |
|---|---|---|
| `set_wait_no_older` | `keep set-wait:10` | "set-wait on a unit with no older()" |
| `to_deadline_no_older` | `keep to-deadline:0` | "to-deadline on a unit with no older()" |
| `shift_no_after` | `shift:+1 keep` | "shift on a unit with no after()" |
| `to_wait_no_after` | `to-wait:1 keep` | "to-wait on a unit with no after()" |
| `addwait_on_older` | `keep add-wait:5 keep keep` on `TWO_ANDOR` | "add-wait on a unit that has an older()" |
| `addwait_partial_root` | an add-wait on `ROOT_LOCKS`'s root | the partial-root text |
| `add_deadline_partial_root` | an add-deadline on `ROOT_LOCKS`'s root | the partial-root text |

Each refusal matches the rule's text in §5a. Every missing-target sub-rule of §5a now has a vector.

**The zero-argument convention.** It is documented on `Display for Op`. `m5_row_zero_argument_text` pins it: zero prints bare, anything else prints its sign, and `+0` and `-0` do not parse. The every-opcode vector carries `to-deadline:0`.

**The M6 refusal order.** It is pinned in three places, all consistent: the plan's M6 section, FOLLOWUPS `mr-m6-rows-resolve`, and the new V row `m6_pay_vec_refusal_order`. The order is header, then U against the walk, then `resolve`, then the evaluator. The TRACE counts were updated (M5 27, M6 50, total 1,128).

## 4. The r1 findings

| r1 | Status |
|---|---|
| I1 | Fixed in code (§1 above). `mr-no-path-row-recovery` is resolved at `c49cf7f`, and E18 is rewritten |
| m1 | `mr-proptest-persistence-integration-tests` is closed as invalid, with the correct explanation, and the `m5_props.rs` comment is corrected |
| m2 | E17 and E18 now propose clarifying spec folds (§5a L2415, L2487) |
| m3 | The order is pinned (§3 above) |
| n1 | The add-wait and add-deadline partial-root vectors both exist and are tested |
| n2 | Fixed (§2 above) |
| n3 | Fixed: five vectors plus `m5_row_missing_target_vectors` |
| n4 | Documented and tested |

## Findings

### Minor

**m1. An M6 check that uses `member_valid` for epoch-0 validity would bring I1 back.**
`eval.rs:594-608`; `design/FOLLOWUPS.md` (`mr-m6-rows-resolve`).

For a slot with no spending path, `member_valid(0, s)` is false and `last_valid_epoch(s)` is `None`. Those are the same signals as a member that is really invalid at epoch 0, which spec §5 and §4 make a D refusal ("A decoder refuses a card with an invalid member at epoch 0").

**Failure scenario.** M6 implements the epoch-0 rule as "refuse if any `!member_valid(0, s)`", which is the obvious use of the API. A card carrying a row with no spending path is then refused as a whole again, and the heir derives nothing. FOLLOWUPS does say that "M6 decode must accept such a card", but it does not name this trap.

**Fix.**
- Add a sentence to `mr-m6-rows-resolve`, or to the plan's M6 section: the epoch-0 validity check skips slots where `slot_refusal(s).is_some()`.
- Give M6's RED list a case in which that card decodes, runs through the whole checklist, and slot 0 derives.
- Optionally, note the conflation in the docs of `member_valid` and `last_valid_epoch`.

### Nit

- **n1.** `header.rs` `check_preset_slots`: the refusal reuses `PresetSlotMismatch`, whose text reads "preset none has S = 1 **on this template**; the card says S = 2". At the header no template is involved, and `none`'s S is 1 on every template. The text is pinned in `m5_row_vec_none_s_mismatch_refused.json`, so the Go port will copy it. Consider "preset none has S = 1; the card says S = 2" for this case, or drop "on this template" from the variant.
