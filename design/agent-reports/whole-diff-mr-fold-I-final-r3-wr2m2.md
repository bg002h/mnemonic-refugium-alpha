# Whole-diff re-review r3: the WR2-M2 fix (heir-holds-every-seat, per shape)

- **Scope:** `git diff edbbd559 67c4e40f` only (`kits.rs` `KitCard::holds_every_seat`, `heir_tests`, `heir_no_hot_suggestion`; row `fi_final_heir_holds_every_seat_of_one_shape_refused`; design docs).
- **Ruling checked against:** owner 2026-10-08 13:48 UTC, "Per shape". An heir holding every seat of any one shape is refused, exactly as a one-shape card of that shape would be.
- **Method:**
  - `git archive` of both commits into a scratch dir, with the same probe tests appended to `fi_final.rs` in each.
  - Each probe ran with and without `--root`, and wrote the exit code, stdout and stderr to a file. The head and base files were then compared byte for byte.
  - Mutation runs on the head copy, using the full workspace `cargo nextest run`.
  - Built at `opt-level = 2` (no `--release`) into `target-review/{head,base}`. Nothing in the repo was changed except this file.

## Counts

**0 Critical / 0 Important / 2 Minor / 0 Nit**

## The one question: answered yes

**Refuses per the ruling (head exit 1 with "heir bob's kit would hold every seat: the heir never holds every seed").** Every case below was refused both with and without `--root`:

| Case | Base | Head |
|---|---|---|
| K = 3, shape 0 a strict subset of the card. Seat map `D,B,C`; shapes `wsh(and_v(v:pk(@0),older(52560)))`, `wsh(or_d(pk(@1),and_v(v:pk(@2),older(52560))))` and a third shape over all three seats. `bob=heir:D` (and `heir:D,C`); K = 2 variant too | issued | refused |
| K = 3, shape 1 (`b1` = C only); `bob=heir:C` | issued | refused |
| K = 3, shape 2 (`{D,C}`, while shapes 0 and 1 use `{B,D,C}`); `bob=heir:C,D` | issued | refused |
| K = 3, shapes `{B,D}`, `{B,C}`, `{B,E}` over seat map `B,D,C,E`. Heirs `B,D`, `B,C`, `B,E`, and a second heir `bob=heir:B,E` listed after `carol=heir:D` | refused, by the spend-today test | refused, by this rule (it runs first, over every heir) |
| Hot seat present. J4's cast with shapes `[J1, wsh(or_i(and_v(v:pkh(@1),older(52560)),and_v(v:pk(@2),older(52560))))]`; `bob=heir:D,hot` holds every seat of shape 1 | issued with `--heir-holds-hot-path` | refused with and without the flag. Correct: the flag cannot override this rule |
| G variant (shape 1 `or_d(pk(@2),…)`) | hot-rerun refusal | this rule |

**Issued as before (head exit 0, output byte-identical to base):**

- No single shape fully held: heir `D,C,E` (family A), heir `D` and heir `C` (family B), heir `C` (family C).
- Two heirs who only jointly cover shape `{B,E}`: `bob=heir:C`, `carol=heir:E`.
- J4 `bob=heir:D`, and `bob=heir:D,hot` with the flag.
- The refusals that come before this rule are unchanged (`heir bob lists seed B, the hot child's parent`; `seat @2 is the hot seat and appears in shapes 1 and 2`).

**K = 1 is byte-identical to edbbd559.** 16 runs, each with and without `--root`, all SAME (exit code, stdout and stderr):

- j1 `heir:B,D` (refused every-seat), `heir:D` (issued), `heir:B` (refused spend-today);
- j1c `heir:B,C,D`, `heir:C,D`, `heir:D`;
- j2('A'), and j2 with `heir:A,B,D,E`.

This also holds by construction: for K = 1, `views()` is shape 0 alone and its seats are every card seat, so `is_subset` is the same test as `len == n`.

**The new row can fail.** Restoring `heir_tests` to `covered(r).len() == n` makes it FAIL. It does not catch every wrong implementation, though (M1).

**The two "card-wide by design" siblings are not this rule. Confirmed.**

- `build_kits` `every` (`kits.rs:1744`): this decides whether the creator gets extra mk1 plates. It is a recovery-inventory rule for the creator, not a refusal or an heir guardrail. The plates are per card seat.
- `stored_with_covers_every_seat` (`kits.rs:3320`): this gates the "tests seed M's passphrase offline" ending. The seat check it refers to is computed over every card seat's key (`seat_checks_of`), so covering every card seat is the real condition. It is also a passphrase-exposure warning, a secret-handling class that is never C/I.

## Findings

### M1 (Minor): the row cannot detect an implementation that skips shape 0, or checks only the last shape

- **Where:** `crates/mr-cli/tests/fi_final.rs:151-189`, against `crates/mr-codec/src/kits.rs:1118-1121`.
- **Reproduction:** replace `self.views().iter().any(` with `self.views().iter().skip(1).any(` (the natural bug of iterating `more_shapes` instead of `views()`).
  - Observed: the row PASSes, and so does the whole workspace (`3710 tests run: 3710 passed`).
  - The variant `self.views().last().is_some_and(…)` also PASSes the row.
  - Expected: a test fails. Under the skip-shape-0 mutation, the probe "seat map `D,B,C`, shapes [`wsh(and_v(v:pk(@0),older(52560)))`, `wsh(or_d(pk(@1),and_v(v:pk(@2),older(52560))))`], `bob=heir:D`" is issued instead of refused.
- **Why:** the row only exercises shape 1 of a K = 2 card, and its K = 1 guard is satisfied by the card-wide `len == n` clause.
- **Fix:** add the shape-0 strict-subset case above (refused; `bob=heir:C` issued as its control). Add a K = 3 case whose third shape is the one fully held, e.g. shapes [`wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:pk(@2),older(52560)))))`, the same with `v:pk(@1)`, `wsh(and_v(v:pk(@1),and_v(v:pk(@2),older(52560))))`], seat map `B,D,C`, `bob=heir:C,D` refused.

### M2 (Minor): the per-shape change to `heir_no_hot_suggestion` is untested

- **Where:** `crates/mr-codec/src/kits.rs:2289` (`if card.holds_every_seat(&with)`). The errata claim in `SPEC_ERRATA_mr_v0_1.md` says "the `hot` suggestion's … clause runs per shape too".
- **Reproduction:** revert that line to `with.len() == usize::from(card.n())`. The whole workspace still passes (3710/3710, excluding the review probes).
- **Behaviour that is unpinned:** J4's cast (`--hot @2`, hot child B:24) with shapes [J1, `wsh(or_i(and_v(v:pkh(@1),older(52560)),and_v(v:pk(@2),older(52560))))`] and `bob=heir:D` (exit 0 at both commits):
  - At head, the cheap-hot-wallet kit note correctly omits ", or list the hot child in this kit's role (`bob=heir:D,hot`) …".
  - At edbbd559 it offers that suggestion, and following it at head is refused `HeirEverySeat`.
  - The head behaviour is right. Nothing pins it.
- **Fix:** add a row on that fixture. Assert the suggestion clause is absent for `bob=heir:D`, and that `bob=heir:D,hot` is refused with the every-seat text even with `--heir-holds-hot-path`, with and without `--root`.
