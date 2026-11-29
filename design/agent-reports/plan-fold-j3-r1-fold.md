# J3 build plan review r1 fold: record

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-r1-fold.md`.
Branch `plan/fold-j3`, base master `1ae6382c`. Commits: 1 `344c1651`
(FOLLOWUPS: the r1 Minors and Nits deferred); WIP `54f00ebd`, `74346916`,
`f4785fb2`; 2 `9ef0b5c6` (`plan: J3 review r1 fold (0 C / 8 I)`). Plan
`design/PLAN_build_fold-j3.md`: 24,996 lines, 275 edit blocks. FJ3 186 →
**188**. TRACE Total 3,515 → **3,517** (as step 1.4 counts it). Replay:
**PASS**.

## Method

As the answers' fold did. I replayed the plan as it stood to step 10 in a
dev worktree. There I measured every fix: `4202 tests run: 4202 passed, 34
skipped`, with fmt, clippy and rustdoc at 0 (`r1-fold/dev.diff`). I ran 17
one-line mutations there against every `fj3_` row (`r1-fold/mut.py`,
`mut-extra.py`; the results are in `mut-results.txt`).

Then I ported the changes into the parts, in `design/plan-fold-j3-parts/r1-fold/`:
- `port_text.py`: line 2a's copies, and step 13 and §6;
- `port_blocks.py`: the changed items, at item granularity. I placed
  R503, R627, M43, `g_hb` (R500), `m_add0_rows` (R105) and `own_base_of`
  (L) by hand;
- `port_prose.py`: the prose, kills and rows;
- `port_bookkeeping.py`: B20 to B24, §2's table, D19 and §3.4;
- `fix_leg4.py`;
- `refresh_counts.py` and `port_s7.py`.

`planowned_r1.py` does the plan-owned edits, on top of commit 1.

## Per Important

- **front I-1 (folded).**
  - The edits:
    - Line 2a now reads "…another mr1 card…each such mr1 card… before
      you make any seed; an md1 card names no letter: give it to the
      command below only". It changes in the spec, in S2's
      `AT47_SIBLING_HINT`, in the rows' `S_SIBLING_HINT_LIT` (which
      re-pins every block row), in TRACE's quote, in J3-W138 and in T's
      manual copy.
    - `fj3_flag_sibling_values` gains an md1 leg (`pr41_build.rs`'s public
      md1 string, exit 2).
  - Mutations, both killed:
    - `--sibling` taking md1: only that row fails.
    - The old hint text: 11 AT47 rows fail.
  - **Decided:** the leg pins the refusal the build prints, "a card
    argument is an md1 string (not echoed), not an mr1 string; a card is
    its mr1 strings" (measured). The report's text is what clap prints for
    other values.
- **S I-1 (folded).**
  - The edits:
    - `need` counts the successor's new hot child when `@<h>` is in <R>.
    - The short test is now `pool.len() < need`.
    - `at47_short_what(…, hot_child)` appends "the hot seat's new child".
    - There is a plan-owned *Letters* erratum, with notes in Build
      impact (5), and J3-W140.
    - New row `fj3_at47_letters_short_hot_child`: HS plus `s_hs_chain`,
      `hot --held @0,@1`, AT17 alone.
  - Mutations, both killed:
    - `need` without the hot child.
    - <what> without "the hot seat's new child".
  - **Decided:** on H-N with no letter left, <what> reads "the hot seat's
    new parent seed and the hot seat's new child".
    `fj3_at47_letters_short_new_parent` and its TRACE text are re-pinned.
- **OG I-1 (folded).** G3's `at50` uses the reviewer's filter.
  - New row `fj3_at50_hot_seat_below_parent`, with fixture HB (`hot,D,B`,
    in TRACE). Both of its runs (with and without `hot`) want B's line
    once, right after seat @1's.
  - Mutation, killed: the plan's old filter. Only this row fails.
  - G-D7 now records the fix.
- **M I-1 (folded).**
  - The edits:
    - New edit M43 maps the slot table and row echo of `create`'s shape 0
      through `in_card_seats`.
    - The audit gains line 47, and the FOLLOWUPS audit entry notes
      reader 47.
    - `fj3_create_addendum_shape0_lines` gains leg 4, with fixture ADD0:
      "  drops: @0, @3", "slot 1: off: unit 0 = `multi(2,@0,@3)`", and
      no "drops: @0, @1".
  - Mutations, each killed (only this row fails): the table unmapped, and
    the echo unmapped.
  - **Decided:** Build impact (14)'s list names these lines (plan-owned
    erratum), rather than leaning on the general sentence.
- **M I-2 (folded).** R106 has one origin-path line and lacks
  "@1 m/270028'/1'/3'".
  - Mutation, killed: M37 reverted. Only this row fails.
- **L I-1 (folded).**
  - The edits:
    - New `lost::own_base_of`. `hot_of` and the verb's `hot_card` take the
      own base card, falling back to the live base card.
    - A plan-owned *Seats and seeds of an ITEM* erratum, with notes in
      Build impact (2) and (3), and the manual's copy.
    - `fj3_retired_hot_warning` gains an AH leg: one "is retired: `hot`"
      line, and the verdict and sweep order on HN's shape 1 (J).
  - Mutations, each killed (only this row fails): `hot_of` using the live
    base only, and `hot_card` using the live base only.
  - **Decided:**
    - (a) Q1's `--card` sentence follows the same rule.
    - (b) The AH leg of `fj3_retired_hot_no_line`, which pinned the old
      reading, is removed. M20 is still killed, by `fj3_retired_hot_warning`,
      `fj3_refuse_at33_addendum` and `fj3_addendum_needs_base` (re-run).
    - (c) The TRACE quote of `fj3_refuse_at33_addendum` follows the new
      sentence.
- **L I-2 (folded).** The six legs use the report's runs and lines. Each
  of the six mutations was killed, by its own row only:
  1. AT40 root clause: `fj3_verdict_at40_forms`.
  2. Held `same_child`: `fj3_held_hot_seat`.
  3. `is_retired`: `fj3_addendum_needs_base`.
  4. `copy`: `fj3_at47_chain_flags`, and `fj3_at48_chain_cards_order`
     after the split below.
  5. `-d hot` `same_child`: `fj3_hot_gone_three_conditions`.
  6. `ms1_plate`: `fj3_destroyed_root`.

  **Decided:** leg 4's AT48 half moves to `fj3_at48_chain_cards_order`
  (homed H). Replay 1 found it: step S's checker failed
  `fj3_at47_chain_flags` (homed S), because AT48 is step H's. The
  sweep-order half stays in place.
- **tail I-1 (folded).** Step 13 now ends with J2's status block, using
  J3's names and `…/refugium-coordinator/coordinator/status/`. It commits,
  pushes to `coordinator`, and expects `status-pushed`. §6 names the same
  path.
  - Run as printed against a scratch clone of `coordinator`, with the push
    stubbed: `status-pushed`, and the file's seven lines written.

Each behaviour change has a `mr-fold-j3-build` line, closed by B20 to B24
(GS, GS, GG, GM, GS).

## Decisions beyond the reports (for r2 to check)

All are in plan §3.1 D19:
1. front I-1's measured md1 text.
2. S I-1's H-N <what>, and the re-pin of `fj3_at47_letters_short_new_parent`.
3. M I-1's Build impact (14) list erratum.
4. L I-1 (a) to (c), above.
5. L I-2 leg 4 split by home.

## Minors and Nits

All 40 are filed `deferred-minor` (commit 1), in eight entries, one per
report (`mr-fold-j3-plan-r1-<slice>-deferred-minors`).

## Gate (replay 2; replay 1 is in `r1-fold/replay1.log`)

The worktree is a fresh one of `1ae6382c` with this PR's design files
committed: `/scratch/code/shibboleth/mr-j3-r1fold-replay`, kept for r2.
Every step's `sh` blocks ran verbatim. The log is
`r1-fold/replay2.log`, with per-step logs in `r1-fold/replay2-gate/`.

- **Step 0:** `9` ANSWERED. Base `4012 tests run: 4012 passed, 35 skipped`.
- **Step 1:**
  - D 14, R 92 (18 files), E 19 applied.
  - `kits.json` sha256 `02002d3a…0a56`.
  - Total 3,329 → 3,517, `FJ3: 188 [0, 47, 3, 125, 9, 1, 3]`.
  - 189 `fn fj3_`. RED `4200 tests run: 3999 passed, 201 failed, 36
    skipped`; no J3 row passes.
- **Steps 2 to 10:** each `step-ok`.

  | Step | Edits | Passed |
  |---|---|---|
  | M | 43 | 4014 |
  | L | 2 | 4015 |
  | V | 11 | 4053 |
  | O | 2 | 4083 |
  | G | 3 | 4114 |
  | S | 3 | 4146 |
  | H | 4 | 4164 |
  | K | 20 | 4181 |
  | P | 17 | 4202 |

  K: no vector drift, regtest 31/31. P: pages `b39cc9e3…`, `05dd9865…`.
- **Step 11:** B 24 edits applied.
  - nextest `4202 tests run: 4202 passed, 34 skipped`; `--doc` ok.
  - fmt, clippy (the 1.85.0 PATH) and rustdoc all 0.
  - Quote check `4140 rows … 187 … (189 pieces: 0 new, 189 allowlisted);
    0 stale`; its tests OK.
  - `plan-edits` tests OK; vendor-freshness OK; both identities match.
  - `14 188`; the J3 rows give `188 tests run: 188 passed`.
  - Regtest (bitcoind 31.1) 31/31.
- **Step 12 (toolkit `16ba5bbf`):**
  - T 19 edits applied; `flags-checked`.
  - `pages: 26 checked, 0 differ`.
  - Guard 0, `make audit` 0.
  - doc-flag-lint `12 passed, 0 failed`.
  - pdf 0.
- **Step 13:** not run (it opens PRs). Its new block was dry-run, above.

`blocks_equal.py`: the committed plan's 275 edit and 48 `sh` blocks equal
the replayed file's.

**Replay 2's commits (kept for r2),** in `/scratch/code/shibboleth/mr-j3-r1fold-replay`:

| Step | Commit |
|---|---|
| 0 | `9bd81462` (base + design files) |
| 1 | `63b8d41a` |
| 2 | `4e74fb30` |
| 3 | `de0ae679` |
| 4 | `5c692412` |
| 5 | `fb3156b4` |
| 6 | `ffce5bfb` |
| 7 | `f9c4f8cb` |
| 8 | `99da3b42` |
| 9 | `47ab64ec` |
| 10 | `7f86fa39` |
| 11 | `2dc2f49c` |
| 12 | `2dc2f49c` (refugium); toolkit `/scratch/code/shibboleth/mt-j3-r1fold-replay` `dd6a1c46` |

The built binary is `/scratch/code/shibboleth/mr-j3-r1fold-replay/target/debug/mr`,
built at step 11's head.

## Not covered

- The md1 leg pins clap's refusal, not `create` taking that md1 card.
- HB is one fixture.
- Prose and the manual's prose are not checked.
- CI's macOS job.
- No independent review of this fold has run.

No new Critical or Important found.
