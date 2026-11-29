# FIX: mr sweep-1122, two Criticals and one Important

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Brief: coordinator `briefs/fix-doc-mr-sweep-1122.md`.
Base: mr `origin/master` 2c67cebf (Rust 1.85.0). Toolkit manual: `origin/master` 3f47a416. Line numbers are as they
stand there. Texts are matched ignoring line breaks and runs of white space.

Settled grades (not re-graded here):

- C `mr-verify-only-filled-unchecked-export` (mr `design/FOLLOWUPS.md` L5989; the fix text is the architect's,
  coordinator `agent-reports/architect-2026-10-29-w14s2-owed.md` Q1).
- C `b14-j2-heir-lists-base-hot-parent` (Brian 2026-11-22: addenda are under the no-override heir rule, spec
  L19157-19161; coordinator `memory/sweep-owner-rulings-2026-11-22.md`).
- I `xr-s2-m2-forgotten-passphrase-flags` (mr `design/FOLLOWUPS.md` L7531; graded I in the sweep: the printed
  procedure fails as printed).

Small-fix track: no flag, type, verb or command is added. Item 1 adds one clause to a printed line. Item 2 adds no
text: it applies two existing refusals in one more place. Item 3 rewrites one printed paragraph. Out of scope
(settled): seat binding's accepted exposure (spec L13214-13222).

New holder-visible texts are marked **PROPOSED (architect confirms)**. Item 1's clause is the architect's measured
text, not new here. Item 3's paragraph is new and PROPOSED.

Errata numbers: E93 (item 1), E94 (item 2), E95 (item 3), the next free numbers at 2c67cebf
(`design/SPEC_ERRATA_mr_v0_1.md` ends at E92). If master takes an E-number first, renumber upward in order.

## 0. What changes for the holder

1. **`mr verify`'s "only filled" closing line** (exit 0, unchanged) gains a clause in both forms. It names the kept
   device record, never a new export, as the source of a no-fingerprint seat's value. No refusal is added. On a card
   without fingerprints, a holder told to re-export a seat's record could mistype its passphrase. The run then passed
   and handed back that wrong key's own seat check, which ties it ("verify: passed"), and `mr address` then gave an
   address no kept key spends from (the line and its value: section 3, R1; the address: architect 2026-10-29 Q1, pinned by `p13s_at4_passphrase_unchecked_runs`).
2. **`mr create --addendum-to`** refuses an heir role that lists the hot child's parent, exactly as the base card
   does. On master the addendum minted the kits at exit 0, and the heir's kit listed the parent's ms1 plate. There are
   two shapes:
   - the base card has a hot seat (HS): the heir can regrow the hot child, which spends the base card's hot path;
   - the base card has a hot child with no hot seat (NS, a cheap hot wallet only): the heir holds the BIP-85 root of
     that wallet.

   The refusal texts are the two existing ones, exit 1. On an addendum whose base card's hot child's parent fills no
   seat, a role may now list that parent, as the spec already says (§5c role grammar, L16961: "the hot child's
   parent, on an addendum too"). Master refused it there as a seed no seat uses.
3. **`mr procedure a-forgotten-passphrase`** (and the same paragraph in `mr --help`): its `mr lost-or-stolen`
   command is printed whole, with `--root-letters`, `--held`, `--network`, `--height` and `--time`. As printed on
   master it exits 2. Typed as printed, `--height` and `--time` are missing (clap). With those added, AT33 refuses
   for want of `--held`, then AT34 for want of `--root-letters`.

## 1. Item 1: `mr-verify-only-filled-unchecked-export` (C)

### 1.1 Spec delta (`design/SPEC_refugium_mr1.md` §7 `verify`)

- **S1-1, L30668-30669 (singular form).** Old: "the value `mr verify` with that seat's seed prints on its seed line,
  or on its device record's line; for a". New: "the value `mr verify` with that seat's seed prints on its seed line,
  or on its device record's line (where this card declares no master fingerprint for that seat, only the device
  record this kit keeps for it, never a new export: nothing checks a new export's passphrase there, and a wrong one
  gives another key that its own value ties); for a".
- **S1-2, L30678-30679 (plural form).** Old: "the values `mr verify` with those seats' seeds prints on their seed
  lines, or on their device records' lines; for a". New: "the values `mr verify` with those seats' seeds prints on
  their seed lines, or on their device records' lines (where this card declares no master fingerprint for a seat,
  only the device record this kit keeps for it, never a new export: nothing checks a new export's passphrase there,
  and a wrong one gives another key that its own value ties); for a".
- **S1-3, the same paragraph.** After "fails the run with §5c's text (*default*, review r198 I-3)." (unique in the
  spec; the shorter "review r198 I-3)." occurs twice), append: " The parenthesis after "device record's line" (and "device
  records' lines") names the kept record: a value read off a new export ties whatever key that export gives, a wrong
  passphrase's included, where no fingerprint checks it (errata E93; architect 2026-10-29 Q1, measured)."
- **S1-4, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E92 (the file's last).**
  Heading: "## E93 (erratum): `verify`'s only-filled line names the kept device record".
  Body: "§7 `verify`, the "only filled" closing line, both forms. On a card that declares no master fingerprint for a
  seat, the line offered "the value `mr verify` with that seat's seed prints … on its device record's line" with no
  word on which record. A new export made with a mistyped passphrase gives another key, and the value printed from it
  ties that key, so the run given it ends "verify: passed", and `mr address` with it gives an address no kept key
  spends from (exit 0 throughout; architect 2026-10-29 Q1, measured at a0866aa3, re-run at 2c67cebf). Both forms gain
  "(where this card declares no master fingerprint for that seat, only the device record this kit keeps for it, never
  a new export: nothing checks a new export's passphrase there, and a wrong one gives another key that its own value
  ties)" ("for a seat" in the plural). No refusal is added: `mr` cannot tell a kept record from a new export, and a
  kit that keeps none leaves the seat untied, which `member` and `address` refuse. Item (3a) of §13 (AT5) is the same
  rule on another route."

### 1.2 Code delta

`crates/mr-codec/src/app/verify.rs` `closing_line` (L1097-1112). L1100, singular: after "or on its device record's
line", insert the singular parenthesis of S1-1 (it sits before "; {HEIR_FALLBACK}"). L1104, plural: after "or on
their device records' lines", insert the plural parenthesis of S1-2. `HEIR_FALLBACK` is unchanged. Nothing else
changes.

### 1.3 The committed row `p13s_at4_passphrase_unchecked_runs` does not change (decided)

It stays byte-unchanged, test and TRACE row (TRACE L7549), for three reasons:

1. Its RB′ `mr verify` run gives `--keys "@0=RB′"` alone. That run exits 1 ("seat @2 is not confirmed …") before any
   closing line, so the clause never reaches it.
2. What it pins (RB′'s value, then `mr address` exit 0 with tb1qautymj…) is still true after the fix. The fix is a
   text that tells the holder not to take that route. It adds no check that stops the route. The row is the
   measured why of the new text (the architect's "RB′ steps 1-3 pinned as its why-leg").
3. Changing it would assert a stop that the fix, by design, does not add.

The two new rows below pin the clause and the kept-record route.

### 1.4 Rows (new file `crates/mr-cli/tests/sw1122_items.rs`, a `#[path]` line in `tests/all.rs`)

Fixtures: COn, COnA, RB, RB′, F2r0, <C>, <F> as TRACE `p13s_at4_passphrase_unchecked_runs` (the helpers
`b3_items::co_pair(true)`, `p13s_items::s2_rb`, `s2_rb_typo`, `fj1_common::rec('F', 2, 0)`, `words`, made
`pub(crate)` where needed and used, not copied). The command is the passphrase clause's `mr verify` of COnA's AT4 line
(`b3_items::clause_verify`), seeds on stdin by `--seeds -`. Testnet, the fj1 tip.

- **`sw1122_verify_only_filled_kept_record_text`** (Kind P, RED). The text has two legs:
  - Singular: `--seeds -` (stdin "<C>", "<F>") `--keys "@0=RB′" "@2=F2r0"`. Exit 0. Stdout holds "record 1 → seat
    @0, sc:3156-9505-1841-b4b6-a181-48d1-39bc-0ec0". Its last line begins "verify: passed, but seat @0 is only
    filled:" and holds, once, "or on its device record's line (where this card declares no master fingerprint for
    that seat, only the device record this kit keeps for it, never a new export: nothing checks a new export's
    passphrase there, and a wrong one gives another key that its own value ties); for a sealed or executor-mode
    heir's seat".
  - Plural: stdin "<C>" only, the same `--keys`. Exit 0. The last line begins "verify: passed, but seats @0, @2 are
    only filled:" and holds, once, "or on their device records' lines (where this card declares no master
    fingerprint for a seat, only the device record this kit keeps for it, never a new export: nothing checks a new
    export's passphrase there, and a wrong one gives another key that its own value ties); for a sealed or
    executor-mode heir's seat".

  Mutant caught: the clause in one form only, or "for that seat" in both.
- **`sw1122_verify_only_filled_kept_record_runs`** (Kind O, passes at RED). It runs the kept-record route the clause
  prints:
  - `--seeds -` (stdin "<C>", "<F>") `--keys "@0=RB" "@2=F2r0"`. Exit 0, and stdout holds "record 1 → seat @0,
    sc:152b-f288-07eb-111a-2a23-ff71-4218-a928".
  - The same run with `--seat-check @0=sc:152b-f288-07eb-111a-2a23-ff71-4218-a928`. Exit 0, "seat @0: filled by
    record 1, tied by `--seat-check`", and the last line is exactly "verify: passed".

  Mutant caught: a fix that refuses the kept record too (a new refusal on every no-fingerprint record seat).

TRACE: a new section "## FIX sweep-1122 (errata E93, E94, E95)" after "## FIX seeds argv (errata E92)" (L14710),
before "## Phase close notes". It has one header line ("Spec §5c, §5f and §7 (errata E93-E95). Rows in
`crates/mr-cli/tests/sw1122_items.rs`.") and the table header of the E92 section. Each row of sections 1.4, 2.5 and
3.5 is one table line, Phase "E93", "E94" or "E95". Its Quote is the spec text the row cites, which must occur in the
spec after the delta (`trace-quote-check.py`). Its Rule (short) is the row's text above.

- `sw1122_verify_only_filled_kept_record_text`: §7 `verify`, quote "only the device record this kit keeps for it,
  never a new export".
- `sw1122_verify_only_filled_kept_record_runs`: the same quote.

Both are "printed" rows in `scripts/trace-runs-rows.txt`: they run the AT4 line's printed `mr verify`.

### 1.5 Tests that change (text pins of the closing line; names unchanged)

These are the twelve the architect measured. Re-measured here with the fix applied to 2c67cebf (section 6):

- `jf6_items`, helpers `closing_one` and `closing_many`:
  - `jf6_s50_1_verify_one_untied_seat_closing_singular`
  - `jf6_s50_1_extra_plate_rehearsal_passes_but`
  - `jf6_s50_1_vec_stranger_seed`
  - `jf6_s50_1_zero_fingerprint_seat_is_filled`
  - `jf6_s50_1_verify_foreign_record_line_and_note`
  - `jf6_s50_1_vec_r21_i1`
  - `jf6_s50_1_verify_foreign_plate_is_filled_and_passes_but`
  - `jf6_s50_1_policy_stub_plate_at_unkeyed_seat_is_filled`
- `jf7_importants`, helper `closing_one`:
  - `jf7_i_1_other_family_plate_with_card_fingerprint_is_untied`
  - `jf7_i_1_record_with_card_fingerprint_wrong_xpub_is_untied_in_verify`
  - `jf7_i_1_laundered_plate_is_filled_not_confirmed_by_verify`
- `fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged`: its expected text at L1318 (the plural form; the architect cited L1308 at a0866aa3).

Rule: the three helpers take the new text, and the fi4 expected text gains the plural parenthesis. No TRACE Quote
cell holds the changed words, so the quote allowlist needs no entry.

### 1.6 Toolkit manual (`docs/manual/src/40-cli-reference/45-mr.md` at 3f47a416)

- **M1-1, L1551-1553.** Old: "verify` with that seat's seed prints on its seed line, or on its device record's line;
  for a sealed". New: "verify` with that seat's seed prints on its seed line, or on its device record's line (where
  this card declares no master fingerprint for that seat, only the device record this kit keeps for it, never a new
  export: nothing checks a new export's passphrase there, and a wrong one gives another key that its own value
  ties); for a sealed".
- **M1-2, L1561-1562.** Old: "their seed lines, or on their device records' lines; …)``). A seat whose". New: "their
  seed lines, or on their device records' lines (where this card declares no master fingerprint for a seat, only the
  device record this kit keeps for it, never a new export: nothing checks a new export's passphrase there, and a wrong
  one gives another key that its own value ties); …)``). A seat whose".

## 2. Item 2: `b14-j2-heir-lists-base-hot-parent` (C)

### 2.1 Every reader of the hot entry in the heir and hot-parent checks (`crates/mr-codec/src/kits.rs` at 2c67cebf)

On an addendum, `KitCard::hot` is `None`. The chain's hot entry reaches the kit builder only through
`KitCard::chain_hot`, which `create` sets at `crates/mr-codec/src/app/create.rs:3973-3982`, **and only when the live
base card's hot child fills a hot seat** (`if let (Some(e), Some(h)) = (base.child, base.hot_seat())`). Each reader:

| # | Where | What it decides | On an addendum today | Same defect? |
|---|---|---|---|---|
| 1 | `check_roles` L2643-2649 | heir lists the hot parent: `HotParentHeir`, no override | reads `card.hot` only: never fires | **YES: fix (F1)** |
| 2 | `create.rs` L3973 (the source of `chain_hot`) | the chain's hot entry on an addendum | absent when the base card's hot child has no hot seat (NS), so reader 1 fixed alone misses NS | **YES: fix (F2)** |
| 3 | `check_roles` L2594-2595 (`named`) | a letter that fills no cold seat but is the hot parent may be listed | reads `card.hot` and `chain_hot`; with F2 it also names an NS base's parent, as spec L16961 says | follows F2 (row R2-4) |
| 4 | `check_roles` L2476-2480, L2537-2541 (`Listed::Hot`) | a role listing `hot` | refuses `hot` on every addendum (J1 STOP 2) | no: fails closed |
| 5 | `check_roles` L2545 (`card.hot.or(card.chain_hot)`) | a role listing the hot child's own letter | already reads both | no |
| 6 | `check_roles` L2660-2664 (`HotParentUnlisted`) | some role must list the hot parent | `card.hot` only: not required on an addendum | no: a completeness refusal, not an exposure. The addendum's seat check (L2650-2658) also skips the chain's hot seat. Listed, not changed |
| 7 | `heir_tests` L2775-2780 (`held_of`), L2833-2848 (`hot` rerun) | the hot seat counted as held when an heir lists the parent or `hot` | `card.hot_seat()` is `None`: the chain's hot seat maps to its parent through `seat_seed` (L1376) | no: with F1 an heir that lists the parent is refused before `heir_tests`, and `hot` is refused on an addendum (reader 4) |
| 8 | `heir_no_hot_suggestion` L2738 | the "list `hot`" suggestion | `None` on an addendum | no: the suggestion names `hot`, which an addendum refuses |
| 9 | `hot_parent_warnings` L5117 | "co-signer <name> holds seed <L>, the hot child's parent, …" and "seed <L> is a single-sig cold key and a BIP-85 root …" | `card.hot` only: never printed on an addendum (measured: `carol=cosigner:E` on HS's addendum, exit 0, no warning) | no: a missing warning, not an admitted refusal. Listed (section 7, proposed FOLLOWUPS line) |
| 10 | `kit_notes` L3186, L3196, L3342; `cannot_restore` L4987-5049; `hot_plate_lines` L5068; `no_cold_owner_key` L5167; `seat_key_lines` L4286; `remint_note` L4525, L4557; `hot_slots` L2017; `hot_phrase` L2864 | rendering of the run's own hot child | `None` on an addendum | no: rendering, not a check. With F1 and F2 no kit is minted for the refused case |
| 11 | `check_hot_parent_roles` L2691 (called by `create/hotrun.rs:408`) | the base card's own hot-child run | not reached on an addendum (`--hot-child` conflicts with `--addendum-to`) | no: reader 1 covers the addendum |

The executor role is not heir-kind (`Role::is_heir_kind`, L131-133: `Heir` only). A base card admits a hot parent
that an executor lists (`design/FIX_hot_parent_heir.md`, 2026-11-19: "a parent listed by creator, cosigner or
executor mints"), and so does its addendum (measured, R2-1's executor leg). That is consistent, not this defect.

### 2.2 Spec delta (`design/SPEC_refugium_mr1.md`)

- **S2-1, §5c L19157-19161.** After "…which holds the cheap hot wallet today (§1a)"." (before "An heir meant to hold
  the hot child lists `hot` instead"), insert: "On an addendum (`create --addendum-to`) the hot child is the chain's,
  whose hot entry is the live base card's (§5d *An addendum's bundle list and hot flags*), and `create` refuses the
  same way, with no override, an heir role that lists its parent: with the first reason when that card's hot child
  fills a hot seat, with the second when it does not (owner ruling 2026-11-22; errata E94)."
- **S2-2, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E93.**
  Heading: "## E94 (erratum): an addendum refuses an heir that lists the hot child's parent (owner ruling 2026-11-22)".
  Body: "§5c, the no-override heir rule (r22 I2, r23 N6). `create` refused an heir role listing the hot child's parent
  only in the run that makes the hot child. An addendum, whose hot entry is the live base card's (§5d), checked
  neither form. Where the base card's hot child fills a hot seat, the kit builder read only the run's own hot entry.
  Where it fills none, the addendum carried no hot entry at all. So `create --addendum-to` with an heir role listing
  that parent exited 0 and the heir's kit listed the parent's ms1 plate, from which the heir regrows the hot child
  (sweep 1122, b14-j2; Fable 2026-11-22 run). The owner ruled addenda under the rule (2026-11-22, grade Critical). An
  addendum now refuses it with the base card's texts, exit 1: "heir <name> lists seed <L>, the hot child's parent:
  that heir would hold the hot path through the parent" when the base card's hot child fills a hot seat, and "heir
  <name> lists seed <L>, the hot child's parent: seed <L> would be a BIP-85 root in an heir's kit, which holds the
  cheap hot wallet today (§1a)" when it fills none. With it, an addendum names that parent as the role grammar
  already says (§5c, "the hot child's parent, on an addendum too"). A role other than an heir may now list a parent
  that fills no seat when the base card's hot child has no hot seat. That was refused as a seed no seat uses."

No other spec text changes. The two refusal texts are unchanged (§5c L19159-19161; `kits.rs:2670-2683`).

### 2.3 Code delta

- **F1, `crates/mr-codec/src/kits.rs` L2643.** `if let Some(h) = card.hot {` becomes `if let Some(h) =
  card.hot.or(card.chain_hot) {` (the heir-lists-parent check only; L2660 stays `card.hot`). The reason is chosen by
  `h.seat.is_some()`, as today.
- **F2, `crates/mr-codec/src/app/create.rs` L3973-3975.** `chain_hot` is set whenever the live base card has a hot
  entry: `if let Some(e) = base.child {`, with `seat: base.hot_seat(),` in place of `seat: Some(h),`. Every other
  field is as today.
- **F3, `kits.rs` L912-916, the doc of `KitCard::chain_hot`.** It now reads: "On an addendum (fold J, slice J1): the
  live base card's hot entry, its seat that card's hot seat (`None` when that card's hot child fills no seat).
  `kits::check_roles` reads it in four tests (the heir-lists-parent refusal among them, errata E94) and
  `KitCard::seat_seed` maps its seat to its parent; `None` on every other card."

Every other reader of `chain_hot` is safe with `seat: None`: `seat_seed` L1376, L2545, L2588 and L2652 each compare
`h.seat` with a seat and so match nothing.

### 2.4 Order on an addendum

The refusal comes where `check_roles` runs it today for a base card's kit build. That is after the role grammar and
the listed-letter checks (L2534-2640), before the unlisted-seat check (L2650) and the heir tests. On a base card the
same refusal also fires earlier, in the hot-child run (`hotrun.rs:408`). No other order changes.

### 2.5 Rows (in `sw1122_items.rs`; fixtures HS of `fj1_common::hs`, `add_seats_args`; NS below)

**NS** (new fixture, testnet, the fj1 tip) is `create` with:

- `--shapes` J1's template `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` (`slots none`);
- `--seat-map B,D --hot-child D:24 --first-hot-child D` and no `--hot`;
- `--seeds -` (stdin <D> = `words('D', 1)`) and `--keys` B's and D's round-0 keys;
- `--role alice=creator:B,D`.

The addendum NSA keeps B at @0 and adds F at @2 (`add_seats_args(&ns, &[], ('B', 0), &[('F', 2)], roles)`). **NS2**
is NS with `--hot-child E:24 --first-hot-child E`, stdin <E> (`words('E', NO_SEAT)`), and `--role
alice=creator:B,D,E` (a parent that fills no seat).

- **`sw1122_addendum_heir_lists_hot_parent_hot_seat`** (P, RED). Base HS with `--role alice=creator:B,D,E --role
  bob=heir:D,E` exits 1 with "mr: heir bob lists seed E, the hot child's parent: that heir would hold the hot path
  through the parent". This is the control and passes at RED. HS's addendum adds F at @3, keeping B at @0
  (`add_seats_args(&hs, &[], ('B', 0), &[('F', 3)], …)`). Each of these exits 1 with stderr's last line exactly that
  text:
  - `--role alice=creator:B,D,F --role bob=heir:D,E`;
  - `--role alice=creator:B,D,E,F --role bob=heir:D,E`.

  At RED both exit 0, and kit bob prints "if this kit is new to this set: ms1 plates: seed D, seed E". Control, at RED
  and GREEN: `--role alice=creator:B,D,E,F --role bob=heir:D` exits 0. Executor leg (passes at RED and GREEN):
  `--role alice=creator:B,D,E,F --role bob=executor:D,E` exits 0. Mutant caught: F1 reverted.
- **`sw1122_addendum_heir_lists_hot_parent_no_hot_seat`** (P, RED). Base NS with `--role bob=heir:D` added exits 1
  with "mr: heir bob lists seed D, the hot child's parent: seed D would be a BIP-85 root in an heir's kit, which holds
  the cheap hot wallet today (§1a)". This is the control and passes at RED. NSA with `--role alice=creator:B,D,F
  --role bob=heir:D` exits 1 with stderr's last line exactly that text. At RED it exits 0, and kit bob prints "if this
  kit is new to this set: ms1 plates: seed D". Control: NSA with `--role alice=creator:B,D,F` exits 0. Mutant caught:
  F2 reverted (F1 alone leaves this leg at exit 0).
- **`sw1122_addendum_hot_parent_unlisted_still_mints`** (P, GREEN). An addendum none of whose roles lists the hot
  parent E still exits 0: `HotParentUnlisted` reads `card.hot` only (2.1 reader 6; review-mr220-s2 I1). Not a gate
  row: it pins a non-change, so it has no TRACE row.
- **`sw1122_addendum_names_seatless_hot_parent`** (O). NS2's addendum (keep B at @0, add F at @2) with `--role
  alice=creator:B,D,E,F` exits 0. With `--role alice=creator:B,D,F --role bob=heir:E` it exits 1 with "mr: heir bob
  lists seed E, the hot child's parent: seed E would be a BIP-85 root in an heir's kit, which holds the cheap hot
  wallet today (§1a)". At RED (section 3, R2-4) both legs exit 1 with "mr: role … lists seed E, which no seat of this
  card uses and no bundle entry names; …", so the row fails. Mutant caught: the parent left unnamed on an addendum
  (L2595's `chain_hot` arm removed: the creator leg exits 1 again).

TRACE quotes: §5c "and `create` refuses the same way, with no override, an heir role that lists its parent" for the
first two rows. The third row quotes §5c L16961, "the hot child's parent, on an addendum too". None of the three is a
"printed" row: `create`'s arguments are the test's, not a printed command.

### 2.6 Tests that change

None. With F1 and F2 applied to 2c67cebf the full suite fails no test for item 2 (section 5). No existing test makes
an addendum of a card whose hot child has no hot seat, or one whose roles list the hot parent as heir.

### 2.7 Toolkit manual

None. `45-mr.md` at 3f47a416 quotes neither refusal text (grep "would hold the hot path through", "BIP-85 root in an
heir": 0), and no flag changes.

## 3. RED rows run on master 2c67cebf

Run as scratch tests that were never committed, appended to `b3_items.rs`, `fj1_add.rs` and `fj3_pages.rs` in this
worktree. Logs: `/scratch/cache/fix-doc-1122-red1.log`, `/scratch/cache/fix-doc-1122-red2.log` (not committed).
Testnet fixtures, the fj1 tip `--height 1000000 --time 1900000000`, except R3 (signet).

- **R1 (item 1).** COnA, `mr verify <COnA> --network testnet --card <COn> --seeds - --keys "@0=RB′" "@2=F2r0"`
  (stdin <C>, <F>) exits 0 with "record 1 → seat @0, sc:3156-9505-1841-b4b6-a181-48d1-39bc-0ec0". The last line is
  "verify: passed, but seat @0 is only filled: … or on its device record's line; for a sealed or executor-mode
  heir's seat, …", with no parenthesis. The scratch assertion of S1-1's text FAILED. Plural, stdin <C> only: exit 0,
  last line "verify: passed, but seats @0, @2 are only filled: … or on their device records' lines; for a sealed …";
  the parenthesis count is 0. Kept-record control (`@0=RB`): exit 0, "record 1 → seat @0,
  sc:152b-f288-07eb-111a-2a23-ff71-4218-a928".
- **R2-1 (item 2, hot seat).** HS's addendum (F at @3) with `alice=creator:B,D,F`, `bob=heir:D,E` exits 0. So does
  the same with `alice=creator:B,D,E,F`. Kit bob: "if this kit is new to this set: ms1 plates: seed D, seed E". Base
  HS with `bob=heir:D,E`: exit 1, "mr: heir bob lists seed E, the hot child's parent: that heir would hold the hot
  path through the parent". Executor leg `bob=executor:D,E` on the addendum: exit 0.
- **R2-2 (item 2, no hot seat).** NS with `bob=heir:D` exits 1, "mr: heir bob lists seed D, the hot child's parent:
  seed D would be a BIP-85 root in an heir's kit, which holds the cheap hot wallet today (§1a)". NS without the heir
  exits 0 and prints "warning: seed D is a single-sig cold key and a BIP-85 root: §1a advises against it". NSA with
  `alice=creator:B,D,F`, `bob=heir:D` exits 0, kit bob "if this kit is new to this set: ms1 plates: seed D".
- **R2-3 (item 2, the co-signer warning, reader 9).** HS's addendum with `alice=creator:B,D,F`,
  `carol=cosigner:E`, `bob=heir:D` exits 0 with no "co-signer carol holds seed E" line.
- **R2-4 (item 2, NS2, log `/scratch/cache/fix-doc-1122-red3.log`).** NS2 exits 0. Its addendum (B at @0, F at @2)
  with `alice=creator:B,D,E,F` exits 1: "mr: role alice lists seed E, which no seat of this card uses and no bundle
  entry names; the seats of this card use letters B, D, F: a seed's letter is the block its word 1 falls in (`letter
  X: word 1 …`)". That text is false there, because the chain's bundle list names E. With `alice=creator:B,D,F`,
  `bob=heir:E` it exits 1 with the same refusal for bob. With `alice=creator:B,D,F` it exits 0.
- **GREEN, simulated.** All three code deltas and the spec delta were applied to 2c67cebf as a scratch change and
  then reverted (`/scratch/cache/fix-doc-1122-scratch.patch`, log `/scratch/cache/fix-doc-1122-sim2.log`):
  - R1's scratch assertion passes in both forms.
  - R2-1's two heir cases exit 1 with the hot-path text.
  - R2-2's NSA heir exits 1 with the BIP-85 text.
  - R2-4: the creator listing E exits 0, and the heir listing E exits 1 with "mr: heir bob lists seed E, the hot
    child's parent: seed E would be a BIP-85 root in an heir's kit, which holds the cheap hot wallet today (§1a)".
  - Every control is unchanged.
- **R3 (item 3, signet).** RN on signet (`root_fixtures::j1()` with `keys_from_children(Network::Signet, "")`,
  `create_args("signet", true)`, `--root-first-card`, FX1's root on stdin):
  - Today's page, typed as printed, `mr lost-or-stolen <RN> --destroyed root`: exit 2, clap's "error: the following
    required arguments were not provided: --height <H> --time <T>".
  - With `--network signet --height 1000000 --time 1900000000`: exit 2, "mr: say which seats' seeds you hold now, as
    a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B and @1 letter D), or `--held
    none`".
  - Section 4's PROPOSED command, filled (`mr lost-or-stolen <RN> --destroyed root --root-letters B,D --held @0,@1
    --network signet --height 1000000 --time 1900000000`, LETTERS from RN's later-card line): exit 0. Stdout holds
    "you hold seats @0 and @1", "no seat is left without a plate or signer: every shape spends as before" and
    "journal: DATE: the root plate destroyed; seats @0 and @1 left only on signers".

## 4. Item 3: `xr-s2-m2-forgotten-passphrase-flags` (I)

The paragraph is AT66. It opens `mr procedure a-forgotten-passphrase` and the same page in `mr --help`. Its command
names `mr lost-or-stolen` and `--destroyed root` and nothing else. The verb requires `--height` and `--time` (clap,
exit 2). Step 4 refuses a run without `--held` (AT33, `lost_or_stolen.rs:565-568`). Step 5 refuses `root` without
`--root-letters` (AT34, L569-577). Every refusal exits 2.

### 4.1 The new paragraph: **PROPOSED (architect confirms)**

The command is the one the root-plate-destroyed page already prints (`fold_j_pages.in` L353-355), with the same
`--root-letters` gloss. The rest is glossed by pointing to the first-steps page, as the root item's page does (L297-301).
Exact lines, as `mr procedure a-forgotten-passphrase` prints its first body paragraph:

```text
The root's passphrase covers every seed this root makes, together.
Forget it and the root plate backs none of them; your signers still
spend. If it is forgotten, run `mr lost-or-stolen MR1_CARD --destroyed
root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET
--height H --time T`, with every card in your kit (the live card as
MR1_CARD, each other with `--card OTHER_CARD`), `--root-letters LETTERS`
being the `--root-letters` values of the line "later cards …" in the kit
notes of this set's newest card, as printed, the rest as `mr procedure
something-is-lost-or-stolen-first-steps` says: a root without its
passphrase backs nothing, like a burned one.
```

The line breaks are binding. `fj3_proc_rpi_forgotten_and_later_cards` compares the printed page byte for byte with
the spec's §5c body, de-indented by two spaces.

### 4.2 Spec delta

- **S3-1, §5c page "A forgotten passphrase", L20793-20798.** The body's first paragraph becomes the ten lines of 4.1,
  each indented by two spaces as today. The first two lines are unchanged.
- **S3-2, §5f *A forgotten passphrase*, L25135-25141 (AT66's quote).** From "The root's passphrase covers every seed"
  to "like a burned one" (before the closing `",`), the quote becomes 4.1's text without its final period. Line
  breaks are free there; no test reads them byte for byte.
- **S3-3, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E94.**
  Heading: "## E95 (erratum): the forgotten-passphrase page prints its whole `mr lost-or-stolen` command".
  Body: "§5c page "A forgotten passphrase" (AT66) and its quote in §5f. AT66 printed `mr lost-or-stolen` "with every
  card in your kit … and `--destroyed root`", relying on the refusals to complete it. Typed as printed, the command
  exits 2 for want of `--height` and `--time`; given those, AT33 then AT34 refuse it (xr-2026-11-11 s2 M-2, graded
  Important in sweep 1122: the printed procedure fails as printed). AT66 now prints the command whole, as the page for
  a destroyed root plate does: `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD
  --held SEATS --network NET --height H --time T`, with `--root-letters`' gloss and the rest as the first-steps page
  says. Row `fj3_at66_completed_by_refusals` becomes `fj3_at66_runs_as_printed`."

AT57 (§5f L25124-25129) and the journal's page 1 (`fold_j_pages.in` L400-404) do not change. Their `mr
lost-or-stolen` names no item. They are pointers: AT57 sends the holder to the first-steps page, which prints the
whole command, and page 1 is a pre-printed note that ends "Call HELPER". AT66 differs because it names the item
(`--destroyed root`), so a holder reads it as the whole command.

### 4.3 Code delta

`crates/mr-codec/src/root_procedures.in` L776-779 (from "spend. If it is forgotten" to "burned one.") become the
third to tenth lines of 4.1. L774-775 are unchanged.

### 4.4 Row and the tests that change

- **`fj3_at66_completed_by_refusals` is replaced by `fj3_at66_runs_as_printed`** (`crates/mr-cli/tests/fj3_pages.rs`,
  Kind P, RED). Its TRACE line (L7131) is deleted, and the new row goes into the sweep-1122 section (Phase E95). In
  `scripts/trace-runs-rows.txt`, L246's name becomes `fj3_at66_runs_as_printed` (still "printed"). Its TRACE Quote
  is §5c's "run `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD --held SEATS
  --network NET --height H --time T`". The row:
  - The page's paragraph 1 (squeezed) equals 4.1's text joined by single spaces.
  - Run what you print, on signet: R3's signet RN. The `mr lost-or-stolen …` command is taken from the page's
    backticks. MR1_CARD is RN's strings, bare. `--card OTHER_CARD` is left out (RN's kit holds no other card).
    LETTERS is RN's later-card line values (`w14s1_cli::v_later_root_letters`, "B,D"). SEATS is `@0,@1`, NET is
    signet, and H and T are 1000000 and 1900000000.
  - It exits 0, with stdout lines "you hold seats @0 and @1" and "journal: DATE: the root plate destroyed; seats @0
    and @1 left only on signers".

  At RED the paragraph's text differs, and the page's command, run as printed, exits 2 (R3). Mutant caught: the page
  reverted to the partial command, or any one of the four flag pairs dropped from it.
- **Unchanged, pass once S3-1 lands** (they compare the printed page with the spec; measured: they fail with the
  code delta alone and pass with S3-1):
  - `fj3_pages::fj3_proc_rpi_forgotten_and_later_cards`
  - `fh_items::fh_1_help_prints_the_procedure_word_for_word`
  - `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`
  - `w1p0_stop7_texts::ms_stop7_procedures_text`

  The builder lands S3-1 and the code delta in one commit.

### 4.5 Toolkit manual (`45-mr.md` at 3f47a416)

- **M3-1, L541** (the one-line `text` block under "**A forgotten root passphrase**"). From "If it is forgotten, run"
  to "like a burned one" it becomes 4.1's text on one line, without the final period (as today).
- **M3-2, L1400-1405** (procedure 12's block). The paragraph becomes 4.1's ten lines exactly.

## 5. Tests that change (measured)

All three code deltas were applied to 2c67cebf, and `cargo nextest run --locked --workspace --no-fail-fast` was run
(log `/scratch/cache/fix-doc-1122-sim.log`): 5238 run, 5221 passed, 17 failed, 35 skipped. The 17 failures:

- the 12 closing-line pins of section 1.5 (item 1);
- `fj3_at66_completed_by_refusals` (item 3, replaced, section 4.4);
- the 4 spec-compare tests of section 4.4. With S3-1 also applied they pass (log `/scratch/cache/fix-doc-1122-sim2.log`:
  the 335 tests of those seven files plus the scratch rows, 13 failed: the 12 and `fj3_at66_completed_by_refusals`).

Item 2 changes no test. No golden or vector changes. The quote allowlist gains no entry: no TRACE Quote cell holds a
changed text except row L7131's, which this FIX deletes.

## 6. Gate (for the build)

The repo's phase-close list (CLAUDE.md "Process gates"):

- `cargo nextest run --locked`;
- `cargo test --locked --doc`;
- `cargo fmt --check`;
- `cargo clippy --locked --all-targets -- -D warnings`;
- the doc job;
- `bash ci/repro/vendor-freshness.sh`;
- `python3 scripts/trace-quote-check.py`.

Then `bash scripts/sweep-1122-fix-gate.sh` (committed with this FIX). Its stages:

- `spec`: the spec texts, E93-E95, the TRACE section and the printed rows;
- `code`: the code texts;
- `rows`: the six new rows plus the unchanged `p13s_at4_passphrase_unchecked_runs`, by exact name; 7 must run and pass;
- `trace`: the quote and runs checks;
- `manual-pre` and `manual-post` with `TOOLKIT_MANUAL=<45-mr.md>`.

Measured at 2c67cebf:

- `pre` PASS (22 checks);
- `manual-pre` PASS on toolkit 3f47a416;
- `spec code` FAIL (27 FAIL lines: RED shown);
- `rows` FAIL (1 of 7 run);
- `spec code` on the scratch-applied tree: every simulated text ok. Only S1-3, E93-E95, the TRACE section and
  `trace-runs-rows.txt` FAIL, which the simulation did not write.

The script states what it does not cover, in its header:

- the full suite, doc tests, clippy, fmt, the doc job and vendor freshness;
- the Windows, macOS and regtest CI jobs;
- the toolkit's own CI and the `ci/toolkit-manual.rev` bump;
- the mutants named in the rows;
- the whole-diff review;
- whether the PROPOSED texts are right;
- section 8's finding.

Mutants the builder runs, each against its row (the row must fail):

- item 1's clause in the singular only (`sw1122_verify_only_filled_kept_record_text`);
- F1 reverted (`sw1122_addendum_heir_lists_hot_parent_hot_seat`);
- F2 reverted (`sw1122_addendum_heir_lists_hot_parent_no_hot_seat`, with `…_hot_seat` passing);
- L2595's `chain_hot` arm removed (`sw1122_addendum_names_seatless_hot_parent`);
- AT66 reverted (`fj3_at66_runs_as_printed`).

Toolkit lockstep (CLAUDE.md): the toolkit PR holding M1-1, M1-2, M3-1 and M3-2 merges first, then this PR sets
`ci/toolkit-manual.rev` to toolkit master.

## 7. Spec-sentence to row coverage

| Spec sentence (after the delta) | Row |
|---|---|
| §7 `verify`, singular: "or on its device record's line (where this card declares no master fingerprint for that seat, …)" (S1-1) | `sw1122_verify_only_filled_kept_record_text` (singular leg) |
| §7 `verify`, plural: "… for a seat, …" (S1-2) | `sw1122_verify_only_filled_kept_record_text` (plural leg) |
| "only the device record this kit keeps for it" (the route the clause prints) | `sw1122_verify_only_filled_kept_record_runs` |
| S1-3 (the citation sentence) | not a printed text; covered by the text row |
| S2-1, the first reason on an addendum | `sw1122_addendum_heir_lists_hot_parent_hot_seat` |
| S2-1, the second reason on an addendum | `sw1122_addendum_heir_lists_hot_parent_no_hot_seat`, `sw1122_addendum_names_seatless_hot_parent` (heir leg) |
| §5c L16961 "the hot child's parent, on an addendum too" (now true for a seatless hot child) | `sw1122_addendum_names_seatless_hot_parent` (creator leg) |
| S3-1, the page's paragraph and its command | `fj3_at66_runs_as_printed`; byte form: `fj3_proc_rpi_forgotten_and_later_cards` |
| S3-2, §5f's quote of AT66 | covered by `fj3_at66_runs_as_printed` (same text) |

## 8. Not this FIX: a finding outside the brief (reported, not fixed)

An addendum's heir tests run over the addendum's own shapes only. Measured at 2c67cebf (scratch, log
`/scratch/cache/fix-doc-1122-red2.log`):

- NS with `bob=heir:B` exits 1: "mr: heir bob's kit spends today: its seeds satisfy a path of slot 0 that is open for
  a deposit at the tip at epoch 0 (@0): the heir never holds a path that spends today (…)". B alone spends NS's
  `pk(@0)`.
- NS's addendum (keep B at @0, add F at @2) with `alice=creator:B,D,F`, `bob=heir:B` exits 0, and kit bob prints "if
  this kit is new to this set: ms1 plates: seed B". So does an addendum that keeps D at @1 and does not use B.

The heir's kit then holds a seed that spends the live base card today, the "no override" spend-today rule (§5c,
r39 M-1) bypassed through an addendum. This is the shape Brian ruled Critical for b14-j2 on 2026-11-22. It is not a
reader of the hot entry, so it is outside this brief. The fix (running the heir tests over every live shape of the
chain) is a design point, not a one-line change. It needs its own grade and FIX. Proposed id
`sw1122-addendum-heir-spends-base-today` (the author's report gives the FOLLOWUPS line).

## 9. STOPs

None. Every point the brief leaves open is decided above:

- p13s unchanged (1.3);
- the S2-1 sentence and the reuse of both texts (2.2);
- the reader list (2.1);
- F2's widening and its seatless-parent consequence (2.3, 2.5);
- the AT66 text, PROPOSED (4.1);
- the row rename (4.4);
- E-numbers (header).

Section 8 is reported for routing. It is not a STOP of this FIX.

## 10. FOLLOWUPS

This PR appends no FOLLOWUPS line. The status lines that close the three items, and the proposed lines for reader 9
and section 8, are given verbatim in the author's report (coordinator `agent-reports/fix-doc-mr-sweep-1122.md`). They
are direct-pushed after the build merges, with the GREEN commit's sha.
