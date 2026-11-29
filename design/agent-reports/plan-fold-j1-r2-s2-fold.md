# J1 build plan: the r2 STOP 2 fold (chain_hot reaches seat_seed)

Fold author's report. Branch `plan/fold-j1`, base `4c965374`, fold commit
`9a6b7ff3`. Input: owner ruling 2026-10-15 accepting STOP 2 of
`plan-fold-j1-r2-fold.md` (L86-89). Code read at `53113fef`
(`crates/mr-codec/src/kits.rs`; `seat_seed` has no caller outside it).

**Outcome.** The edit is in `seat_seed`, not at `every`: the extra plates
also read `seat_seed` for each plate's seed (:1752) and place (:1757), so a
fix at `every` alone would print the hot seat's plate as "seed J". No
caller changes wrongly. One pre-existing gap is now reachable in three H
fixtures (STOP, below). Counts unchanged (FJ1 194, Total 3248).

## The edit (A-4 item 6)

- `KitCard::seat_seed` (`kits.rs:1084-1089` replaced): the first test
  reads `self.hot.or(self.chain_hot).filter(|h| h.seat == Some(i))`, and the
  doc comment says so. `hot` and `chain_hot` are never both `Some`.
- The item's lead, the field's doc comment and the closing stop-and-ask
  sentence now name `seat_seed` as the fourth reader.
- Change (2)'s note "`ListedLetterUnused`'s printed letter list is
  unchanged" was made false by this edit. It now says the list gives the
  parent's letter at the hot seat.
- A paragraph lists every caller (table below).

## Callers of `seat_seed` (kits.rs at 53113fef) on an addendum of a hot card

| Caller | Effect of the change |
|---|---|
| `build_kits` :1744 `every` | The target. The hot seat's seed becomes the parent, which the creator may list, so `every` can now be true. |
| `build_kits` :1752 plate seed, :1757 place | The hot seat's plate says "seed <parent>". Places are computed over the parent, as on the base card. |
| `covered` :1131 | A role listing the parent holds the hot seat (spec §5d: "the hot seat's key of every card whose hot entry's parent is a seed it lists"). Before, no role held it. Reaches `mk1_seats` (filtered to `main_seats` by A-5, so no change), seat-check values (fewer lines; the seat is unused, so there is no value either way), sheets, and `heir_tests`. |
| `Kits::survivable` :1470 | Losing the parent loses the hot seat, as on the base card. Called only by corpus and tests. |
| `stored_with_covers_every_seat` :3345 | The hot seat counts as the parent's, as on the base card. |
| `check_roles` :2149 `used` | The parent counts as used (already true through change (2), so this adds nothing). |
| `check_roles` :2162 `ListedLetterUnused` list | Shows the parent's letter at the hot seat. Before, it showed J, a letter whose listing `RoleChildLetter` refuses (wrong advice). The base card leaves the hot seat out. Following the new text is accepted. |
| `check_roles` :2202 seat loop | Still skipped by change (3). |
| `hot_parent_warnings` :4365, `no_cold_owner_key` :4408 | Return early when `card.hot` is `None`. Unchanged. |

Parity check: `RoleDecl::lists` with `SeedRef::letter(parent)` (no
fingerprint) is the test the base card already uses at `every`.

## Pinning leg (no new row)

`fj1_hot_at17_new_child_seated_parent` (plan table, home H) gains an
extra-plates leg on HN's first addendum (seats @0 B, @1 D, @2 J, new seats
@3 A, @4 C, @5 E, @6 F; alice lists B, D and the four new letters). Its
`Made.stdout` holds this line exactly:

"extra mk1 plate for seat @3 (seed A): store it with the creator's copy of
seed C's ms1 plate, never with seed A's; if seed A's ms1 plate or its
passphrase is lost, the other seeds find every address only with this
plate"

It also holds a line beginning "extra plate for seat @3: `mk encode --xpub
". Derivation:
- Place: `(1..7).map(seat_seed((3+d)%7))` first differs at @4 = C, so the
  place is `WithSeed(C)`.
- No offline ending: seat @0 is B, not C, and no extra plate at @0 is
  stored with C under any reading.
- Without the change, `every` is false (@2 is J) and the run prints no
  extra plate.

The leg asserts nothing about seats @0-@2 (see the STOP). It says "stop and
ask" if A's helper does not return each addendum's `Made`. AH cannot carry
the leg: its creator does not list G, so `every` is false either way.

## Gate

The scratch worktree was off `53113fef`, with the chain_hot field, the
`KitCard::new` line and the new `seat_seed` applied, using toolchain 1.85.0
(the worktree has been removed).

```
cargo build --locked --all-targets: exit 0
cargo fmt --check: exit 0
cargo clippy --locked -p mr-codec --all-targets -- -D warnings: exit 0
nextest -p mr-codec -E 'test(/kits/) | test(/m10a/) | test(/fi_final/)': 276 run, 276 passed
both plan code blocks (field, seat_seed) verbatim in the formatted kits.rs
trace-quote-check: 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed; exit 0
test_trace_quote_check.py OK; test_plan_edits.py OK
plan-edits.py parse, HEAD vs fold: A18 B43 C10 D31 E8 H9 K4 L1 M2 P15 R44 S1 T13 U1 V16 W31,
  block bodies byte-identical -> applied TRACE identical: FJ1 194, Total 3248
```

Not covered: the leg itself, which needs `--addendum-to` (not yet built).

## STOP — needs a decision (Important under the "implementer must choose" rule; pre-existing)

**Which seats get extra plates on an addendum is undecided, and the
unused parent seats have no key to put on one.**

When `every` holds, `build_kits` makes an extra plate for every unkeyed
seat, 0..n. On an addendum, a parent seat that no shape uses takes no key
(A-4 step 2). `kitrun::mk_encode_lines` builds each plate's command as
`cmd(x.seat)` → `keys[seat]`, which needs that seat's key. Meanwhile
`build_kits` (:1994) still prints a placement line for the plate.

Step 2's "a consumer that indexes a key by seat skips a seat with no key"
would therefore leave a placement line with no plate to mint, unless the
implementer stops and asks.

The spec's own reading:
- §5d L22645: "extra plates for new seats follow §5c C1's placement".
- A kept seat's plate already exists from the parent card.

No addendum row reached this case before (A's creator lists only B, X's
chain creator lists only K, AH's creator does not list G). With this fold
it is reached in the HS and HN chain fixtures of three H rows (every parent
seat unused). Any real addendum whose creator lists every seed reaches it
with or without this fold.

Options:
- **(a), recommended.** On a chain run, filter the extra plates to
  `later.main_seats`, as `mk1_seats` is filtered. Also decide whether
  `every` covers every seat or only the main seats.
- **(b)** Keep every unkeyed seat, and skip keyless ones in both
  `build_kits` and `mk_encode_lines`.

The leg holds under both (a) and (b).

## Observations (not folded; no fresh audit)

- **Possibly Important, for r3 (from the r2 narrow fix).** On an addendum,
  `check_roles` has no `HotParentHeir` or `HotParentUnlisted` counterpart:
  both are gated on `card.hot`, and change (3) skips the hot seat.
  - An heir listing the base card's hot parent is not refused, though its
    kit then holds the parent's ms1 plate, and with it the base card's hot
    path. The base card refuses this.
  - A seatless parent that no role lists (HS's E) passes.
- Minor: change (2) is now redundant with `seat_seed`, except that it
  ignores a listed fingerprint. Harmless; left in place.
- Minor: `ListedLetterUnused`'s list on an addendum differs from the base
  card's (it shows the parent where the base omits the hot seat). It is
  correct advice either way.
- Nit: `shared_letters` does not skip the chain_hot seat (`hot_seat()` is
  `None`). This has no effect while J sits on one seat only.

0 / 1 / 2 / 1
