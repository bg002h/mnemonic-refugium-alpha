# JF8 Part A review r1 fold

Implementer report: the fold of `agent-reports/whole-diff-mr-JF8-A-r1.md`
(C=1 I=0 M=3 N=3), plus the coordinator's two mid-fold additions from spec
thread 4 reviews r248 and r249 (binding; r249 supersedes the first).
Errata E58 "Part A: review r1 fold"; TRACE "JF8 Part A review r1 fold".

## Shas (local, not pushed)

Refugium, worktree `mnemonic-refugium-jf7i`, branch `jf8`, on `a7305fdd`:

| sha | what |
|---|---|
| `102bbacf` | RED: 4 C-1 rows |
| `9b19243c` | GREEN: C-1 (first ruling), M-1 and M-2 rows, N-1 |
| `66bd59a8` | docs: E58, TRACE, FOLLOWUPS |
| `fc82f612` | RED (addition r248): typed-order `--seat-map` row, `--word1` row |
| `0f350a8c` | GREEN (addition r248 + r249): no numbered input decides; tie refusals; 3 vectors |
| `25fbd2c8` | docs (addition): E58, TRACE, FOLLOWUPS |
| this report's commit | the report |

Toolkit, worktree `tk-worktrees/jf7i`, branch `claude/project-thread-o0042a`
(on `cf6284af`): `da6d53e4` (C-1, M-3), `612f9ffd` (r248/r249). `make lint`
with `MR_BIN` = this branch's `mr`: exit 0 after each.

## Gate and Core (final, on `25fbd2c8`)

- `mr-gate` (once): exit 0; fmt, nextest, doctest, clippy, rustdoc, vendor
  all exit 0. nextest **3170 run, 3170 passed, 31 skipped** (was 3162).
- Core rows (`scripts/regtest-spend/run.sh …bitcoind-31.1/bin`): exit 0,
  **31 run, 31 passed**.
- JF8 TRACE rows by exact name (20 OR-ed): **20 run, 20 passed**. TRACE's
  20 JF8 names = the 20 `jf8_r8_*`/`jf8_a_r1_*` test fns (`diff` empty).
  Counts table re-summed by script: JF8 20, Total 2492 (P 888).
- `mr vectors --out DIR` + `diff -r`: three m10a refusal vectors moved
  (text only, rule 3 below), committed in `0f350a8c`; after that, no diff.
  No GS line moved.

## RED evidence

- `102bbacf` (each at its own assertion): all seeds/no map: the lead "a
  given seed names each plate's holder" without the kit cause; heirs-only
  and heidi-only: "which seats heidi at typed @4 as bound: re-mint it at
  m/270028'/1'/3'" (the reviewer's exact text, plus "not `@3=`"); with a
  map: no kit rebind named as wrong (that row's rule was later withdrawn).
- `fc82f612`, run at `66bd59a8`'s code in a scratch copy (own target dir):
  the typed-order map row failed on "`--seat-map` seats letter D at typed
  @4, whose path it is at: bind it `@4=`" (r248's swap). After r249 the
  final forms of all 10 C-1 CLI rows were re-run at `66bd59a8`: 10 fail
  (the re-mint not first, no `verify --digest` step, no tie note, the
  swap); the 2 rows that pin absences/the letter check pass by design.
- Mutants (scratch copy `target/mut-r1`, own `CARGO_TARGET_DIR`):
  `far_delays` site reverted → M-1 row fails (`InvalidMember { epoch: 7,
  slot: 0 }`); `lockup_window` site reverted → M-2 row and `pe_sweep_…`
  fail; `lockup_window` returning no window past E_0 → only the M-2 row
  fails (`pe_sweep_…` survives, confirming the review's M-2).

## C-1: the design as built

A seed proves whose key a plate is, never whose seat; after r248/r249 no
numbered input decides either (`--seat-map` is stored-numbered, `--word1`
typed-numbered, and the same person numbers both and the plates).

1. Every seed-named line names both readings with the holder, re-mint
   first; the kit cause is always in the lead: "…; it is the plate of heidi
   (letter A), whose seed is given, but no seat map ties letter A to a
   seat: if heidi's seat is typed @3 (minted at its own typed number's
   path), re-mint it at m/270028'/1'/4'; if it is typed @4 (`mr`'s kit
   plate, bound by its stored number), bind it `@4=`" (J2 `repro8.sh N1`,
   final binary).
2. A `--seat-map`/`--word1` tie is shown in both numberings and marks its
   reading ("; as `--seat-map` reads"); no rebind is named as wrong.
3. `SeatMapDisagreesSeed` and `Word1Disagrees` name both numberings and
   both causes (tie in the other numbering, or the binding); the map re-read
   in stored order is offered when every seed agrees with it. No word is
   printed.
4. The re-mint remedy says to check the new card with `mr verify --digest`
   against the kit notes' "card digest" line.
5. `--seat-map`/`--word1` are parsed after the seeds, before the plate
   refusal. Record off-path refusals (no seeds used) keep their place.

Option (a) over (b): after r248 a map settles nothing, so (b) would demand
an input that cannot decide; the readings are conditions on the creator's
own intent, and the digest check catches a wrong pick. Texts: all in
`create/platelead.rs` `text`, `seating::map_mistake`,
`seating::word1_causes`; exact wording to be re-pinned with the round 8
spec PR.

**End-to-end proof** (rows follow the printed text mechanically, both
readings, for each case; outcome must be the honest card, a refusal, or a
card that `mr verify --digest <honest digest>` refuses):
- kit plates, all seeds, no map: kit reading → honest card; re-mint →
  swapped card, `verify --digest` refuses;
- holder plates, typed-order map: re-mint → seat-map refusal offering
  `--seat-map C,I,E,J,A`-style stored map → honest card; map's reading →
  swap, `verify --digest` refuses;
- kit plates, `--word1` numbered by stored seat: kit reading → `--word1`
  refusal naming both causes; with typed `--word1` → honest card; marked
  re-mint → swap, `verify --digest` refuses;
- partial seeds (heirs only, heidi only): kit reading → honest card; right
  map (guard): re-mint → honest, rebind → refused.

## Finding → change

| finding | change |
|---|---|
| C-1 | as above; rows `jf8_a_r1_seeded_kit_plates_without_seat_map_never_prescribe_the_swap`, `…_heirs_seeds_only_…`, `…_heidis_seed_only_…`, `…_seat_map_tie_shows_both_numberings_and_keeps_both_readings`, `…_typed_order_seat_map_…`, `…_word1_in_stored_numbering_…`; 6 R8-1 rows re-pinned (4 renamed, listed in E58); `m10a_word1_vs_seatmap_refused`, `m13a_fold_typed_word1` and 3 vectors re-pinned; E58 "limit" corrected to a defect; FOLLOWUPS "resolved too early" |
| M-1 | `jf8_a_r1_far_delays_past_slot_0_compare_with_its_reference_paths`; E58 and FOLLOWUPS reach claims corrected |
| M-2 | `jf8_a_r1_lockup_window_verdict_past_slot_0_names_its_epochs` (Refuse, "epochs 0-1902", E_0 1,302); TRACE notes `pe_sweep_…` (name kept) pins only `Ok` |
| M-3 | manual and E58: no "refused by name"; after r249 no rebind is named as wrong at all |
| N-1 | `map_elsewhere` text fixed in `9b19243c`; that function was later replaced by the tie reading "re-mint it at P and bind it `@k=`" |
| N-2 | not built: the role table format is pinned by ~10 snapshots, GS goldens and the manual; FOLLOWUPS entry |
| N-3 | already a spec-thread item; untouched |

## Not done / notes

- RED `fc82f612` holds `jf8_a_r1_word1_seats_seed_named_plates_outright`
  for the superseded "`--word1` decides" rule; it was replaced (renamed and
  rewritten) in `0f350a8c`.
- No independent review of this fold has run.
