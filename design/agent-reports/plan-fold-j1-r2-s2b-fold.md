# J1 build plan: extra plates on an addendum go to new seats only

Fold author. Base `cbdbb6bf`, fold `8197f416`. Input: owner ruling
2026-10-15 settling the STOP in `plan-fold-j1-r2-s2-fold.md`. Code at
`53113fef`. **Folded; no STOP; FJ1 194 and Total 3248 unchanged.**

## The edit

- **A-4 item 6.** `KitCard` gains `pub addendum_seats:
  Option<BTreeSet<u8>>`, and `KitCard::new` sets it to `None`. The
  `run_numbered` addendum block (the block that sets `chain_hot`) sets it
  first, to `Some(run.changed.clone())`. On an addendum `changed` is
  `next_seat..m`, the new seats, which equal `LaterKits.main_seats` (A-3,
  A-5). I added this self-contained field because A-5 never says where
  `later` is built, nor whether it is `Some` on every chain run. Keying
  the filter on `later` would have left the implementer to choose that.
- **A-5, new bullet "Extra plates on an addendum".** In `build_kits`
  (`kits.rs:1747-1782`):
  - `plated` holds the seats in `addendum_seats`, or all `0..n` when it is
    `None`.
  - `keyed` is taken over `plated`, and so is the plate loop. Each plate's
    place still scans every seat (`(1..n)`).
  - `EVERY_XPUB` tests `keyed.len() == plated.len()`, and `unkeyed` is
    taken over `plated`.
    - `every` is unchanged. Elsewhere `addendum_seats` is `None`: no change.

## Every other reader of extra plates (all follow `extras`; none recomputes the seats)

| Reader | Effect on an addendum |
|---|---|
| label and placement lines (kits.rs:1983-1994) | New seats only |
| count line (:1996-2003), `Kits::total_line` (:1456) | Counts the new seats |
| `SEED_` lines (:2009), creator `EXTRA_PLATES_NOTE` (:2768) | Seeds and places of the new seats' plates |
| `executor_only_plates` (:3219) | A parent seat now has no extra plate. `mk1_seats` gives it no holder, so no line is printed |
| no-`mr` sheet `SECOND_CARD_COPY` (:2970) | Printed when any new seat has a plate |
| `stored_with_covers_every_seat` (:3346) | Fewer plates are stored with seed M, so the ending is printed less often (never wrongly) |
| `Kits::survivable` (:1498) | Corpus and tests only. No production caller |
| mr-cli `kitrun::mk_encode_lines` (kitrun.rs:428) | One `mk encode` line per new seat. This removes the keyless parent-seat commands, the original defect |
| `keep_old_extra_plates(!extras.is_empty())` (create.rs:3946) | Follows |
| closing checklist extra seeds (create.rs:4056) | Follows |

## Pin (existing row, no new TRACE row)

`fj1_hot_at17_new_child_seated_parent`'s extra-plates leg (HN's first
addendum, 7 seats, new seats @3-@6) now also asserts:

- lines beginning "extra plate for seat @4: `mk encode --xpub " (and the
  same for @5 and @6);
- a line ending " + 4 extra plates";
- no line beginning "extra plate for seat @0: " (nor @1 or @2);
- no line beginning "extra mk1 plate for seat @0 (" (nor @1 or @2).

Without the filter the count is 7 (`keyed` is set only by `upgrade`,
create.rs:3341).

## Gate

Scratch worktree off `53113fef`, all snippets applied, 1.85.0 (removed).

```
cargo build --locked --all-targets: exit 0
rustfmt --check kits.rs: exit 0; create.rs block rustfmt-identical (wrapped in a fn)
cargo clippy --locked -p mr-codec --all-targets -- -D warnings: exit 0
nextest kits|m10a|fi_final: 277 run, 277 passed (276 existing + scratch probe:
  addendum_seats {2} -> extras [2] and " + 1 extra plate"; {2} keyed -> EVERY_XPUB;
  {1,2} keyed [1] -> "...xpubs of seat @1: extra plates for seat @2 only"; None -> [0,1,2])
plan code blocks verbatim in the formatted kits.rs
trace-quote-check: 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed; exit 0
test_trace_quote_check.py OK; test_plan_edits.py OK
edit blocks HEAD vs fold byte-identical (A18 B43 C10 D31 E8 H9 K4 L1 M2 P15 R44 S1 T13
  U1 V16 W31) -> applied TRACE identical: FJ1 194, Total 3248
```

Not covered: the leg itself (`--addendum-to` is unbuilt).
## Minors noticed (not folded)
- Minor: on an addendum `EVERY_XPUB` means every new seat is keyed; no
  create run sets `keyed` today, so it cannot print there yet.
- Nit: A-4 item 6's lead still describes only `chain_hot`, not both fields.

0 / 0 / 1 / 1
