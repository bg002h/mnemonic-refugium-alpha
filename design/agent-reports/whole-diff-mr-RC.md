# Whole-diff adversarial review: phase RC

- **Worktree:** `/home/claude/wt/mr-rc-impl`, branch `rc-impl`
- **Diff:** `git diff b906e28..d7ea777` (stage A `b824411` `9e2ce6a` `6a284d1`; stage B `0d9632c` `f84e50b`; spec `802cc92`; stage C `b25b6c8` `fc20993` `df34375`; docs `d7ea777`)
- **Spec:** `9c0dc44` (spec PR 7's head, fetched from `origin/claude/project-thread-4lxmv5`). The worktree's spec file is byte-identical to it: `git diff 9c0dc44 d7ea777 -- design/SPEC_refugium_mr1.md` is empty.
- **Plan:** RC section of `design/IMPLEMENTATION_PLAN_mr_v0_1.md` (line 1220 on, stage C included) and §16
- **Reviewer:** independent reviewer (not the implementer), 2026-09-29

## Verdict

**GREEN: 0 Critical, 0 Important, 2 Minor, 1 Nit.**

The one behaviour change, the deadline tie, is correct on both axes and matches `9c0dc44`. Every build impact of PR 7 at `90ce628` ((1)-(11)) and at `9c0dc44` ((1)-(5)) is either built, pinned by a test, or assigned to a named later-phase row.

My probes confirm the claim that stages B and C need no code:
- E40 σ and quorum-seat order, including templates typed out of first-appearance order;
- the E42 export binding;
- stored numbering in the library prints.

E43's conclusion also holds. Of 48 candidate shapes I tried in rust-miniscript `ff4732e`, none admits two hot-only paths, and a general argument (below) shows none can. The errata's stated reasons are incomplete, though, and one of them is false as worded (m-2).

No test was weakened and no vector drifted. Every gate passes.

## Gates

Each gate ran once with its output captured. nextest is absent, so the test gate is the CLAUDE.md fallback. All gates exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 751 passed, 0 failed, 2 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK; both git sources grounded |
| The 28 names, rebuilt from TRACE's RC sections and markers | 28 of 28, each exactly once `ok` |

The TRACE extraction also found 3 later-phase names, which were excluded:
- `m11_units_vec_or_i_removal_marked`
- `m13a_create_kitnote_placement_creator_lines`
- `m13b_upgrade_sweep_trigger_text`

They carry PR 7's `mr units` marking, creator-kit placement and sweep-message items to M11, M13a and M13b, as the plan says.

## 1. Correctness against `9c0dc44`

### The deadline tie (build item (3), r50 I-1, r51 N-2)

`guard.rs:1498` `deadline_verdict` now uses `v < now` for "already past". A lock with `v == now` falls through to the lead test:
- at lead 0, `v - now < need` is `0 < 0`, which is false, so the lock passes;
- at a positive lead, it is "closer than --min-lead to the tip".

A height lock compares with `tip.height` and a time lock with `tip.time`. `m9_guard_deadline_lock_at_tip` covers:
- both axes;
- a height equal to a time lock's value (still past, the time axis decides);
- the chain from `try_first_receivable_epoch` at lead 0 into the guardrail, on both axes.

`m9_guard_deadline` keeps a one-block-before case as "already past". I grepped `src/` for any other at-or-before-the-tip comparison and found none left.

### Separators (RB r2 leftovers)

These now go through `fmt_int`:
- the lock-up gap (`guard.rs:1286`);
- `fmt_duration`'s day count;
- `card.rs` `PayloadDecode` (already grouped at the base).

`grp` and `chunk_sizes_text` each carry their own doc comment again.

### The refused `or_i` removal (build item (6), r50 I-2)

In `m3_walk_vec_remove_or_i_in_or_d_x_refused`:
- the template is sane;
- the member `wsh(or_d(and_v(v:pk(@1),pk(@2)),pk(@3)))` is refused by `check_member_tree` with "not well-typed: … requires its left child be dissatisfiable";
- rust-miniscript is asserted independently.

The vector's `"row_check": "deferred-M9"` is the M3 corpus convention: 125 of the 125 `row_check` fields across the M3 vectors read the same. `mr units` marking is M11's row.

### The block-cancel vector

It is rebuilt on the spec's inputs: Δ_time 87,000,000, lead 0, tip time 1,787,000,000, epoch 1. The outcome is still "not open", and `set-wait:2016` is still short.

### Stage B, E35 kit notes

- Cases (2) to (5) are pinned:
  - an absolute lock at the tip with `older(5000)` reads "after 31 days";
  - an absolute lock after the tip but earlier than the tip plus the relative lock reads "after 31 days";
  - the `upgrade` (0, 0) lead sentence at epoch 0;
  - the cheap-wallet clause.
- Case (1) is replaced (see §3).
- `m10a_kitnote_placement_order` covers heir, co-signer, helper and creator kits.

### Stage C (E38, E40, E42, r52 M-1 to M-5)

- **E38.** Two vectors, [0, 0] and [1, 0], are refused at `ChunkSizes` with the spec text. Each lists `<got>` in index order and groups `<total>`.
- **E40.** The σ-in-both vector names @0 for both roles. The same-seed `thresh` vector names σ @0 and quorum @1. Both match r52 M-5.
- **E42.** `m10a_seat_export_binding_disputed` checks:
  - step (2) leaves the disputed seat undecided;
  - `Export` and `ForSpend` accept the binding with the fingerprint warning;
  - `Create`, `Upgrade`, `Decode`, `Verify`, `Member` and `Address` refuse it.

## 2. Do stages B and C really need no code?

Yes. I checked the code and ran probes in a scratch copy.

### E40 iteration order (`hot.rs` `hot_cold_guard`)

- **Quorum seat.** The quorum seat is `quorum.iter().find(b != σ && same seed)` over a `BTreeSet`, so it is the lowest other seat of the seed in a quorum, else σ itself. This is r52 M-5.
- **σ.** σ is the first entry of `singles` that has a hit.
  - `singles` is filled while iterating `Count::seats()`, a `BTreeSet`, so it is ascending within an epoch.
  - Across `upgrade`'s two epochs `[0, first]`, a slot-0 value can only grow with e: relative locks are fixed, and anchored absolute locks move later. So every seat that qualifies at `first` already qualified at epoch 0, and the order stays ascending.
- **Probe results** (stored-numbering letters):

| Template (typed) | Letters | Result | Spec |
|---|---|---|---|
| `or_d(multi(2,@2,@1,@0),or_i(and_v(v:pkh(@3),older(144)),and_v(v:pkh(@4),older(100))))` | [1,0,0,0,0] | σ 3, quorum 1 | lowest other seat of the seed in the quorum |
| same | [0,1,0,0,0] | σ 3, quorum 0 | same rule |
| same | [0,0,1,1,1] | σ 3, quorum 2 | same rule |
| `and_v(v:pk(@1),or_d(pk(@0),older(144)))` (typed out of order) | [0,1] | σ 0, quorum 0 | @0 in stored numbering |
| same shape | [1,0] | σ 0, quorum 0 | same |
| `thresh(2,pk(@1),s:pk(@0),sln:older(144))` (typed out of order) | [0,0] | σ 0, quorum 1 | stored order |

### E42 export path

`plates::check_bindings` accepts in `SeatVerb::Export` exactly as in `ForSpend`, and the new row asserts both, plus the six refusing verbs. `seat_keys` leaves a shared-path plate whose fingerprint differs undecided even when step (1) makes it the one key left, as the row shows. This is r52 M-6's "an example, not a condition".

### Stored numbering (r52 M-4)

The library works only in stored numbering; kit code never sees `typed_to_stored`. So every library print that names a seat is already stored:
- `HeirSpendsToday`, and its ascending drop order;
- `HotColdSeed`;
- the kit-note seat lines.

`m10a_kit_prints_stored_numbering` and the typed-order case of `m10a_hotcold_sigma_lowest_seat` pin this, and my probes agree. The typed `@j` beside each seat is not printed. It is deferred to M13a (m-1).

## 3. E43: is there truly no admitted template with two hot-only slot-0 paths?

**The conclusion holds.**

### Probe

I parsed 48 candidate shapes as `wsh()`/`tr()` descriptors with rust-miniscript `ff4732e` (`Descriptor::from_str` plus `sanity_check`). Every shape with two lock-only alternatives under the hot key is refused:

| Shape (under `and_v(v:pk(H), …)` unless shown) | Refused because |
|---|---|
| `or_i(older(100),older(200))` | malleable |
| `or_i(older(100),after(1300000))` | malleable |
| `or_i(dv:older(100),dv:older(200))` | malleable |
| `or_b(dv:older(100),sdv:older(200))` | malleable |
| `or_i(older(100),1)` | malleable |
| `or_d(pk(X),or_i(older(100),older(200)))` | malleable |
| `or_i(older(100),or_d(pk(X),older(200)))` | malleable |
| `or_i(and_v(v:pk(X),older(100)),or_i(older(200),after(1300000)))` | malleable |
| `thresh(2,pk(H),sln:older(100),sln:older(200))` (top level) | keyless path |
| `thresh(2,pk(H),s:pk(X),sln:older(100),sln:older(200))` (top level) | keyless path |
| `or_i(and_v(v:pk(H),older(100)),or_d(pk(X),older(200)))` (top level) | keyless path |
| `or_d(dv:…)`, `andor(dv:…)`, `or_c(dv:…)`, `thresh(k,dv:…)` | do not type (a `dv:` lock is not a unit) |

Every shape that is sane has exactly one hot-only path:
- `or_i(and_v(v:pk(X),older(100)),older(200))`
- `andor(pk(X),older(100),older(200))`
- `or_d(pk(X),older(200))`
- `or_i(and_v(v:pk(X),older(100)),or_d(pk(Y),older(200)))`
- `or_i(or_d(pk(X),older(100)),and_v(v:pk(Y),older(200)))`
- `or_b(dv:older(100),s:pk(X))`
- `or_i(dv:older(100),pk(X))`
- `or_i(1,pk(X))`
- `thresh(3,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200))` (top level)
- `tr(H,{…})` with keyed leaves

### General argument

1. H occurs once, so every hot-only path is a keyless satisfaction of the rest of the tree composed with pk(H).
2. In a non-malleable fragment:
   - every disjunction (`or_b`, `or_c`, `or_d`, `or_i`, `andor`) needs a child that is `s`, meaning every satisfaction of that child needs a signature;
   - `thresh(k)` needs at least n − k subs that are `s`;
   - dissatisfactions never need a signature.
3. By induction, a sane fragment has at most one keyless satisfaction: each disjunction's `s` side contributes none, and a `thresh` has at most one choice of k non-`s` subs.
4. A second hot-only path would therefore need the placeholder twice (refused, §4) or a hash fragment (refused in this release).

The 660-s choice never binds. Replacing case (1) with the three refusals and the 540-s pins is the right call.

## 4. Weakened tests and vector drift

**No weakened tests.** Every removed line is one of these:
- an assertion of the old tie, replaced by the new one plus a one-block-before case that keeps "already past";
- the block-cancel test moved from epoch 0 at Δ 31,536,000 to epoch 1 at the spec's inputs, with the same "not open" outcome and the same `set-wait:2016` short case;
- a pre-E36 comment reworded (R0 r1 n-2).

`corpus_m9.rs` `open_case` gains a lead parameter. Its `handout_consented` now runs at `epochs.first()` instead of 0; every other caller passes an epoch list starting at 0, so no other vector moves.

**Vectors:** 9 added, 1 modified (`m9_guard_vec_open_block_cancel`, planned) and `manifest.json`. That is exactly the plan's list:
- the `or_i` vector;
- three tie vectors;
- the separator fixtures;
- two E38 vectors;
- two E40 vectors.

No other vector changed.

**TRACE.** The docs commit re-locates quotes to `9c0dc44`, with the implementer reporting 0 misses. I ran my own approximate check (a line window with `…` gaps). Its residual misses were all formatting artifacts in the samples I checked: an escaped `\|` in a table cell, a quote broken across a line, and synopsis tokens. I found no stale quote.

## 5. Secrets

None. The diff's hits for "secret" and "token" are TRACE prose ("secrets on no plate", "`hot` role token"). It adds no key material beyond the corpus's public test keys.

## Findings

### Critical

None.

### Important

None.

### Minor

**m-1. The typed `@j` beside each seat (r52 M-4) is deferred to M13a, but no open item or M13a plan line carries it.**

The spec (§4 *Placeholders out of first-appearance order*, and §5c heir role, L4765: "`create` also prints the typed `@j` beside each") requires it in every `create` print that names a seat. Seat-naming prints in the library include:
- `HeirSpendsToday`'s `(@i + …)`;
- `HotColdSeed`'s "seat @a … seat @b";
- the hot-slot warnings;
- the plate lines.

They are fixed `Display` texts built without the typed map. Where the deferral is recorded:
- the stage C prose in the plan;
- the FOLLOWUPS entry `mr-spec-errata-e38-e42`, whose status is `resolved`.

M13a's plan section does not mention it (`awk '/^### M13 /,/^### M14/'` finds no "typed" or r52 line), and no TRACE row names it.

Fix, choosing either:
1. an open FOLLOWUPS item plus a bullet in M13a's section and a TRACE row (e.g. `m13a_create_seat_prints_typed_beside`), stating that the CLI supplies the typed `@j` for every seat-naming refusal and warning; or
2. give the library errors an optional typed map now, so the texts carry "@1 (typed @0)".

**m-2. E43's stated reasons are incomplete, and one is false as worded.**

`design/SPEC_ERRATA_mr_v0_1.md` E43, repeated in the test comment at `tests/m10a_kits.rs` near the added case (1), says "a `thresh` that holds both locks has a keyless path". `wsh(thresh(3,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200)))` holds both locks, is sane (probed), and has no keyless path. It escapes E43 only because both locks sit on the one hot-only path.

The list also leaves out the `or_b`, `andor` and `dv:` routes. The conclusion stands, but the spec thread will read this text.

Fix: replace the three-bullet reason with §3's argument. Sane miniscript gives every disjunction an `s` child and every `thresh` at least n − k `s` subs, so any fragment has at most one keyless satisfaction; with the hot placeholder occurring once, at most one path is signed by the hot seat alone. Quote the `thresh(3,…)` shape as the case that shows why the argument, not a list of shapes, is needed.

### Nit

**n-1. `hot.rs` `hot_cold_guard` takes σ from the insertion order of `singles`.**

Across `upgrade`'s epochs `[0, first]` that order is ascending only because slot-0 values never shrink as e grows (§2). That is true today, but nothing in the code states or enforces it.

Fix: sort `singles` by seat before the refusal loop, or add a comment citing r52 M-5 and the monotonicity.

## Housekeeping

- Probes ran in a scratch copy at `/home/claude/scratch-rc-review/copy`: a miniscript shape probe and a hot/cold stored-numbering probe. No worktree file was edited except this report.
- Builds used the workspace `opt-level = 2` profiles, never `--release`, and nothing was built under `/tmp`.
- `target/` and `/home/claude/scratch-rc-review/` are deleted after this report is written.
- This report is uncommitted.
