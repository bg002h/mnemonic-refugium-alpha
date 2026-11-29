r3-s1-3: 0C/0I/1M/1N

# J1 build plan review r3 (LAST, hybrid), slice s1-3 (steps 0-3, plan L1128-3358)

Reviewer: Opus (high), independent. Plan `design/PLAN_build_fold-j1.md` at
`c261e5a5` (branch `plan/fold-j1`). Fold diff read:
`git diff d2f92840..c261e5a5 -- design/ ':!design/agent-reports'`.

## (a) Fold hunks in this slice

Only the r2 fold (a3914662) touches steps 0-3. Its hunks are the fix for my
r2 finding s1-3 I-1 (ruling R6, a card given twice is read once):
- L2260-2266: algorithm item 0 (prose).
- C5 L2583-2588 (`dup`), L2592-2615 (links skip copies), L2639-2644
  (group), L2650/L2663-2667 (retired), L2692-2696 (`live_of`), L2708
  (field).
- C8 L2788-2794 (`report` counts an addendum once).
- C10 L2951-2958 (`addenda_of`), L3003-3005 (AT7), L3028 (AT74).
- Outside the slice, but these hunks need them: D115's `dup` field,
  `live_bases()` skipping copies and `pub fn dup_of` (L10206-10276), and
  the new legs of `fj1_chain_links_and_groups` (L11889-11911).

The S2 (9a6b7ff3) and S2b (8197f416) folds touch nothing in L1128-3358.

**Faithful and Sonnet-proof.** Every code hunk is a verbatim edit block,
so the implementer chooses nothing. Item 0's list of what skips a copy
(AT7, AT74, the chain-wide checks, `live_bases()`, the layout, `report`'s
chain shapes) matches the code one for one. A copy's group, retired state
and `live_of` are its first copy's. `dup[0]` is always `None`, so card 0
is never a copy, and `layout` and `room_line` never see one. A copy has
no link and nothing links to it. It is therefore a union-find singleton
that nothing else roots at, so `group[i] = group[o]` is final. Since
`o < i`, the group order by lowest index is unchanged.

`chain_stubs` does not drop copies. That is harmless:
`CardStubSet::matched_by` is any-match, and `shown` and `for_seats` dedup
(`plates.rs` L964-1000 at `53113fef`). There is no new advice text: item 0
says "No text names it".

### Case table, R6 (measured on the built step C, probe test, removed)

| Cards | Decided by | Measured |
|---|---|---|
| [A, N, A] | row leg | one group, no warning, room 15, next slot 3 (row PASS) |
| [N, N] | row leg | one group, no warning (row PASS) |
| [S, N, S] | row leg | no AT7, live base 0, N retired (row PASS) |
| [N, A, A] | follows from C5/C10 | one group, no warning, room 15, next slot 3, next seat 4 (same as [N, A]) |
| [A, A] (parent not given) | follows | same layout as [A] |
| `report` [S,N,A] vs [S,N,A,A] vs [S,N,N,A,S] | C8 filter + `p` = first copy | the three line lists are identical |
| [N, X, X] (X another set) | not-linked rule | names N: matches the spec |
| [X, X, N] | not-linked rule | names **N**; the spec rule and the pre-fold code name X (M-1) |

## (b) Run what you print (steps 0-3)

Scratch worktree `/scratch/code/shibboleth/scratch-j1-r3-s1-3` off
`53113fef`, with `design/` and `scripts/` from `c261e5a5`, toolchain 1.85.0, `MR_REQUIRE_TOOLS=1`. Removed at the end.

| Command as printed | Plan's expected | Measured |
|---|---|---|
| 1.1 `touch`/`mkdir`, `--step L` | 1 edit | `applied 1 edit(s) of step L to 1 file(s)` |
| 1.2 Header-literal script | `total 20` | `total 20` |
| 1.3 `--step D`/`R`/`E`/`U`, `fold-j1-identity.py` | 31/44/8/1, wrote (6 cards) | same |
| step 2 `--step W` | 31 | 31 edits, 6 files |
| step 2 item 6 `cargo run … vectors --out …`, `git status --short …vectors` | only ` M …m4_hdr_vec_successor_flag_refused.json` | that line (plus `??` for the identity JSON, which RED commits in the real flow) |
| step 3 `--step C` | 10 | 10 edits, 2 files |
| step 3 `cargo nextest run --locked --no-fail-fast` | exit 100 (rows homed later fail) | `3766 tests run: 3755 passed, 11 failed, 34 skipped`, exit 100 |
| step 3 step-ok script (`S=C`) | `step-ok` | `other failing tests: none`. The only "homed at or before C" fail is `fj1_first_card_bytes_unchanged`, which panics "tests/fj1_base/cards.json: No such file". That is a scratch artifact: I skipped step 1.5's capture. The other 10 fails are P-homed `fj1_proc`/`fj1_guard` rows. |

Create-input table: every command of steps 0-3 is unchanged since r2. Its
flags were checked in r2 (`plan-edits.py --step/--check/--root`, the hidden
`vectors --out`, nextest `--run-ignored only`, `-E`, `--no-fail-fast`,
`cargo doc … --all-features`), and the pregate re-ran step 0's greps and
1.6. Not run here, by design: the step 0 baseline, the 1.5 capture, the
1.7 RED run (it needs the implementer-written rows) and the git lines.

No row of steps W or C pins a printed CLI command. Rows that pin text only:
`fj1_chain_wide_checks_texts`'s purpose-number form (Q12).

External facts: none new in this slice's fold.

## Critical

None.

## Important

None.

## Minor

- M-1 [r2-fold, a3914662; Opus high] C10 `not_linked_error` (L2973-2982),
  with C5's copy grouping (L2639-2644). A copy joins its first copy's
  group, so "a group of one card" no longer means "linked to no other
  card". On `mr verify X --card X --card N` (measured: [X, X, N]), the
  refusal names N. The spec rule ("the first card in the order given
  linked to no other card given") names X, and so does [X, N]. The run
  fails closed and the text about N is true. The two conditions: a card
  given twice, and a card of another set. Fix if wanted: count only
  non-copies, `.filter(|g| g.iter().filter(|&&i| self.dup[i].is_none()).count() == 1)`
  and take that group's first index.

## Nit

- N-1 [r2-fold] No row pins C8's "an addendum given twice counts once" in
  `report`. The code is verbatim, and my probe shows identical lines with
  and without a copy.

## Fold accounting

M-1 and N-1 come from the r2 fold a3914662 (Opus high). None come from
9a6b7ff3 or 8197f416. No finding is [pre-r2].

## Outside the slice (Critical only)

None.

C / I / M / N: 0 / 0 / 1 / 1
