# Batch 1, review r1 I-1: design advice (the shape summary's needs-nothing parts)

Adviser: Opus, high effort. Advice only: no code, spec or plan edited.
Inputs: `whole-diff-mr-batch-1-r1.md` (I-1, M-1), `crates/mr-codec/src/handout.rs`
`shape_summary_paths` / `summary_words` (at `9dddbc8c`), `paths.rs` `count_node`,
spec §7 `address` (`SPEC_refugium_mr1.md:25440-25466`), plan §2 item (1).

## Recommendation in brief

- **Rule:** take the paths apart first, then *simplify each path* before
  putting it into words. A part that needs nothing (a `1`, a lock `open` set, or
  an `and`/`or`/`thresh` that this makes trivially met) becomes `1`. `and` forms
  drop `1` parts. A `thresh(k, …)` with m `1` parts becomes `thresh(k − m, …)`
  over the rest, or `1` when m ≥ k. A one-part `and`/`thresh` becomes that part.
  An `or` with a `1` part becomes `1`. `0` is left alone, because M-1 stays
  deferred.
- **Mechanism:** one pure `Count -> Count` pass (`summary_simplify`) between the
  flattening and `summary_path`. Do not add render-time special cases.
- **Route:** keep item (1) in batch 1. A one-paragraph spec PR (Opus authors it
  and Opus reviews it to 0C/0I) comes first. Then the Sonnet code fold goes on
  `build/batch-1` (PR #86), and r2 follows.

## 1. Is the reviewer's rule correct and complete?

**Semantics: correct.** The counting tree (`count_node`, spec §6) models
"there exists a satisfaction". In it, `and_v`/`and_b` are `And`;
`or_b/c/d/i` and the tap tree are `Or`; `andor(X,Y,Z)` is `Or[And[X,Y], Z]`;
`thresh` is `Thresh`; `l:`/`u:` show up as an `or_i` with a `0`
(measured: `sln:older` reads `(nobody or …)`); and `s: v: n: a: c: d: j:`
pass through. Over that model, the reviewer's needs-nothing recursion is exact
boolean algebra:

- an `and` is met when all its parts are met;
- an `or` is met when any part is met;
- a `thresh` is met when k parts are met.

It adds no modelling assumption of its own. Miniscript's type rules make the
elided dissatisfactions safe:

- `andor`'s X and `or_b/c/d`'s left side must be `d`/`du`.
- Every `thresh` sub must be `d`.
- `1` and `older`/`after` are not `d`, so a needs-nothing part can only stand
  where the model's reading of it is sound (`sln:older(1)` is dissatisfied by
  its `0` branch).

The summary is tip-independent, so the test must be "origin is `Open`",
never "wait is 0". The reviewer's rule already reads that way.

**Complete: not quite.** It has five gaps, each of which a Sonnet implementer
would have to choose:

1. **Paths before simplifying (the top level).** The rule does not say this.
   Take a top-level `wsh(or_d(pk(@0),older(N)))` at an `open` row. If it were
   simplified as a whole, it would collapse to one path, "anyone now", and drop
   "A now". That breaks the "every path" ruling. Decide it: flatten the
   top-level alternatives as today, then simplify each path. A path that
   simplifies to `1` reads "anyone now", as today, and the other paths stay.
   (This is already today's output, `A now; anyone now`. Pin it, so the new pass
   cannot regress it.)
2. **One part left.** `thresh(2, pk(A), <open>)` becomes `thresh(1, [A])`. Under
   the reviewer's text this reads "1 of A now". Decide it: a `thresh` or `and`
   left with one part *is* that part, so it reads "A now".
3. **The all-keys `thresh` form after subtraction.** The reviewer expects
   `"1 of (A, B) now"`. Once the open part is removed, though, the `thresh`'s
   parts are all keys, and the spec's own form for that is `<k> of <L>, <L>`
   without parentheses. A render-time subtraction checks the *original* subs and
   so prints the parentheses. A script's own `thresh(1,pk(A),s:pk(B))` would then
   read differently from the simplified one. Decide it: `"1 of A, B now"`.
4. **An `or` whose other part is a real lock.** Take
   `A and (after height 1,260,000 or <open after>)`. Today this prints
   `A and (after height 1,260,000)`: also stronger than the script, and also
   I-1. The reviewer's rule covers it ("an `or` with one such part"). Pin it,
   since it is the sneakiest case: it looks well formed.
5. **`0` (M-1).** The reviewer's expected row couples to M-1 ("with M-1's fix").
   A `0` never makes the line *stronger* than the script ("2 of (A, B, nobody)"
   is exactly as strong as the script), so M-1 is presentation only. Under the
   minors rule it stays deferred. Simplification therefore touches `1`s and open
   locks only. The payoff: **no existing pinned row changes**. The model below
   confirms that `A and nobody now`, `(A or B) now`, `A now; anyone now` and the
   `(nobody or 52,560 …)` reading are unchanged. When M-1 is scheduled, the same
   pass extends cleanly, as follows. An `or` drops `0` parts and is `0` when
   none is left. An `and` with a `0` part is `0`. A `thresh` drops `0` parts with
   k unchanged and is `0` when fewer than k are left. A path that is `0` is
   dropped like the unspendable key, and the line reads "nobody" when no path is
   left. That M-1 change re-pins `A and nobody now`.

**Simplify-first beats render-time cases.** Three render-time patches (an `Or`
arm that checks `needs_nothing`, a `Thresh` arm that subtracts, and a separate
`summary_needs_nothing`) leave four functions to stay consistent over mixed
trees. Gap 3 is exactly such an inconsistency. A pass that runs first gives an
invariant you can test: *after `summary_simplify`, a path is `Const(true)`, or it
holds no `Const(true)` and no `Open` lock anywhere*. With that invariant,
`summary_words`, `summary_has_lock` and `summary_has_signer` need no change at
all.

## 2. Alternatives

| Option | Gain | Cost | Verdict |
|---|---|---|---|
| **Simplify (recommended)** | The line states the real minimum condition: who must be present. It needs no new vocabulary, and no existing row changes. | The line no longer shows that the row removed a requirement. The same run's stderr already says so (`key @0 alone spends after less than 1 hour`). | Take it. |
| Render the open part explicitly (`B and (C or no wait) now`, `2 of (B, C, met)`) | Keeps the script's structure visible. | The reader must do the boolean reduction, and getting that wrong is exactly the failure I-1 found. It needs new words ("no wait"/"met") with spec, plan and manual text for each. The line's claim is "spending paths", not "script shape". | Reject. |
| Drop the line for shapes with an `open` row | No wrong text. | Breaks the owner's ruling (every printing run prints the line). It loses the line exactly where exposure is highest, and it needs a new "when absent" rule. | Reject. |

## 3. Route

**Fold into PR #86. Do not pull item (1) out.** Item (1) is correct and pinned
apart from this rule. The fix is one spec paragraph plus about 30 lines of code
and some rows. Pulling it out would mean:

- reverting the GREEN code and TRACE rows;
- re-planning;
- re-building later.

That is more churn, and it buys nothing: the defect exists only in new code.
The only case for pulling it out is if the spec ruling stalls.

Order:

1. **Spec PR** on `spec/batch-1-i1`. Opus authors it, and an Opus review
   scoped to this paragraph runs to 0C/0I. It changes §7 `address`
   (§4 below) and adds plan §2 addendum lines. Merge it. Recent spec text
   reached master only through spec branches (every spec commit since fold I),
   so this keeps that pattern. The cheaper alternative is to put the same commit
   on `build/batch-1`, which saves a merge but breaks the pattern. That is the
   owner's call.
2. **Code fold** on `build/batch-1` (Sonnet, high), after merging master. RED
   rows first, then GREEN. Add errata entry "Batch 1 build: review r1 I-1" and
   TRACE rows for the new tests. Add a FOLLOWUPS `owed-to-build` line closed by
   the GREEN.
3. **r2 whole-diff** on the final head.

This is one build PR, consistent with the fold I readings precedent (r1 fold
`a797191c` on the same branch). PR #86 has not been offered for merge, so
adding commits is allowed.

## 4. Normative text (spec §7 `address`)

Insert after "…an unspendable `tr()` internal key giving no path ("nobody" when
no path is left)." and before "**A path in words:**":

> **Each path is simplified first** (batch 1 build review r1 I-1), after the
> paths are taken apart, so that simplifying one path never removes or merges
> another. A part *needs nothing* when it is a `1`, a lock that `open` set, an
> `and` form whose parts all need nothing, an `or` form any of whose parts
> needs nothing, or a `thresh(k, …)` with k or more parts that need nothing.
> Simplifying, from the innermost parts out:
>
> - a part that needs nothing becomes a `1`;
> - an `and` form drops its `1` parts;
> - a `thresh(k, …)` with m `1` parts, m < k, drops them and becomes a
>   `thresh(k − m, …)` of its other parts;
> - an `and` form or `thresh` left with one part is that part;
> - a `0` is left as it is.
>
> The words below are those of the simplified path. So a path that needs
> nothing reads "anyone now", and no part within a path holds a `1` or a lock
> that `open` set. For example, at a row that opens its lock, with seats B and
> C: `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))` reads "B now", and
> `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` reads "1 of B, C now".

The existing clauses "a `1` is nothing" and "a lock that `open` set is left
out" stay unchanged, even though they become unreachable below a path's root.
Removing them is churn, and it would strand TRACE quotes.

**Plan §2 addendum** (Sonnet-proof code shape, `handout.rs`):

```rust
/// Spec §7 `address` (batch 1 r1 I-1): one path with every part that needs
/// nothing taken out; `Count::Const(true)` when the path needs nothing.
fn summary_simplify(c: Count) -> Count {
    match c {
        Count::Lock { lock, .. } if lock.origin == LockOrigin::Open => Count::Const(true),
        Count::And(subs) => {
            let mut rest: Vec<Count> = subs.into_iter().map(summary_simplify)
                .filter(|x| !matches!(x, Count::Const(true))).collect();
            match rest.len() {
                0 => Count::Const(true),
                1 => rest.remove(0),
                _ => Count::And(rest),
            }
        }
        Count::Or(subs) => {
            let subs: Vec<Count> = subs.into_iter().map(summary_simplify).collect();
            if subs.iter().any(|x| matches!(x, Count::Const(true))) {
                Count::Const(true)
            } else {
                Count::Or(subs)
            }
        }
        Count::Thresh { k, subs } => {
            let subs: Vec<Count> = subs.into_iter().map(summary_simplify).collect();
            let m = subs.iter().filter(|x| matches!(x, Count::Const(true))).count();
            if m >= k {
                return Count::Const(true);
            }
            let mut rest: Vec<Count> = subs.into_iter()
                .filter(|x| !matches!(x, Count::Const(true))).collect();
            if rest.len() == 1 { rest.remove(0) } else { Count::Thresh { k: k - m, subs: rest } }
        }
        other => other, // Key, Multi, Const, Hash, a lock `open` did not set
    }
}
```

- **Call site:** in `shape_summary_paths`, map each flattened alternative
  through `summary_simplify` *before* the `Const(false)` filter and
  `summary_path`. Flattening stays unchanged, and so do `summary_words`,
  `summary_has_lock`, `summary_has_signer` and `row_paths_line`.
- **No new error case:** miniscript guarantees 1 ≤ k ≤ n. So when m < k, the
  remaining parts are at least k − m ≥ 1, and `rest.len() == 1` implies
  k − m = 1.
- **Doc comment:** the plan table's `Lock` origin `Open` and `Const(true)` rows
  stay. Add the line "(reached only as a whole path, after
  `summary_simplify`)".

## 5. Test rows

These are codec rows in `crates/mr-codec/tests/b1_summary.rs`, using its `is`,
`key`, `lock`, `lock_of`, `and`, `or` helpers. Letters are A, B, C for seats
@0, @1, @2. `OPEN` is `lock_of(Blocks, 1, LockOrigin::Open)`, and `OPEN_H` is
`lock_of(Height, 1, LockOrigin::Open)`. Proposed row name:
`b1_summary_open_part_simplified`. Each expected line was checked against a
Python model of `shape_summary_paths`. That model reproduces r1's two measured
outputs (`A and (B) now` and `2 of (A, B, (nobody)) now`) as today's readings.
The "today" column is the model's run of the current code. The RED run is the
real check.

| # | Count | Expected | Today |
|---|---|---|---|
| 1 | `and[key(0), or[key(1), OPEN]]` | `A now` | `A and (B) now` |
| 2 | `Thresh{2, [key(0), key(1), or[Const(false), OPEN]]}` (the `sln:` idiom) | `1 of A, B now` | `2 of (A, B, (nobody)) now` |
| 3 | `Thresh{3, [key(0), key(1), key(2), OPEN]}` | `2 of A, B, C now` | `3 of (A, B, C) now` |
| 4 | `Thresh{2, [key(0), Const(true), Const(true)]}` | `anyone now` | `2 of (A) now` |
| 5 | `Thresh{2, [key(0), OPEN]}` (one part left) | `A now` | `2 of (A) now` |
| 6 | `Thresh{2, [key(0), OPEN, lock(Height, 1_260_000)]}` | `1 of (A, after height 1,260,000)` | `2 of (A, after height 1,260,000)` |
| 7 | `and[key(0), or[lock(Height, 1_260_000), OPEN_H]]` | `A now` | `A and (after height 1,260,000)` |
| 8 | `and[key(2), or[key(0), Thresh{2, [key(1), OPEN, Const(true)]}]]` (nested) | `C now` | `C and (A or 2 of (B)) now` |
| 9 | `or[key(0), OPEN]` at top level (paths before simplifying) | `A now; anyone now` | same |
| 10 | `and[key(0), or[key(1), Const(false)]]` (`0` untouched, M-1 deferred) | `A and (B or nobody) now` | same |
| 11 | `and[or[key(0), key(1)], OPEN]` (no re-flattening into paths) | `(A or B) now` | same |

Rows 9 to 11 pass today. They are regression guards for gaps 1 and 5 and for
the no-re-flatten decision. The RED commit must show rows 1 to 8 failing.

**CLI rows** (`crates/mr-cli/tests/b1_items.rs`). Build each card with
`hot_card(shape0, shape1, rows, seat_map, &[])`, as r1's probe did. Use shape 1
as given here, `address --shape 1 --epoch 0 --slot 1 --index 0 --open-slot`,
and expected letters taken from the decoded card the way
`b1_address_shape_summary_card_seats` takes them (L0, L1 = the letters of
shape 1's @0, @1).

- `b1_address_shape_summary_open_or`:
  `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))`, rows `keep open`. Stdout
  holds `shape 1 (<label>) spending paths at (0, 1): <L0> now`.
- `b1_address_shape_summary_open_thresh`:
  `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))`, rows `open`. At slot 1:
  `… spending paths at (0, 1): 1 of <L0>, <L1> now`. At slot 0, without
  `--open-slot`, the line is unchanged:
  `… (0, 0): 2 of (<L0>, <L1>, (nobody or 52,560 blocks after each deposit confirms))`.

If a probe card's `hot_card` arguments do not reproduce r1's
`B and (C) now` before the fix, stop and ask. Do not pick another fixture.

## Points of disagreement with the reviewer

1. The expected text `"1 of (A, B) now"` should be `"1 of A, B now"`, the
   all-keys `thresh` form applied to the simplified `thresh` (gap 3).
2. Use a normalise-first pass, not `summary_needs_nothing` plus `Or`/`Thresh`
   arm patches. The render-time version is what produces disagreement 1.
3. The rule must say that paths are taken apart before simplifying (gap 1), and
   that a one-part `thresh` or `and` is that part (gap 2).
4. Do not couple I-1 to M-1: `0` stays as it is, and M-1 stays deferred.
   Simplifying only `1`s keeps every existing pinned row byte-identical.

**Sibling, outside this question (pre-existing, not batch 1):**
`count_words` (the retired text's "this row leaves these paths" line) also
renders `Const(true)` as empty inside `Or`/`Thresh`. So a literal `1` in a
`thresh` (for example `sl:1`) could read as a stronger condition there too.
Open locks print their values there, so `open` does not reach it. Worth one
FOLLOWUPS line for the r2 reviewer to size.
