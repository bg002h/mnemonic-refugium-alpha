# Whole-diff review r2: Refugium batch 1

Reviewer: Opus, high effort, independent; adversarial whole-diff review,
round 2. The fold under review (RED 3744f231, GREEN b025acbf, close
c96682c4, FOLLOWUPS 8435d3f9, toolkit 0e458541) was authored by Sonnet at
high effort.

- bg002h/mnemonic-refugium PR #86, `origin/master...build/batch-1`, head
  7b86f789 (origin/master includes spec PR #88 at 50e6d9c1), worktree
  `/scratch/code/shibboleth/mr-batch-1-build`.
- bg002h/mnemonic-toolkit PR #106, base `master`, head 0e458541, worktree
  `/scratch/code/shibboleth/mt-mr-batch-1-manual`.

**The question, answered: yes.** The final head matches spec §7 `address`
("Each path is simplified first") and plan §8. Round 1's I-1 holds closed:
under the line's own grammar, `summary_simplify` never leaves a part that
needs nothing inside an `or`, a `thresh` or an `and`, for every `Count`
variant `from_tree` can produce. The fold's tests fail on 11 of 12
mutations of `summary_simplify`. The one survivor is the gap that spec
PR 88 review r1 already filed as M-1 (deferred). No Critical, no Important.

## What I ran (evidence)

All logs are under `target/gate/r2-*.log`. Every probe was a temporary
test, removed with `git checkout -- crates/` afterwards; the tree is clean
apart from this report. Toolchain 1.85.0, `cargo nextest run --locked`, no
`--release`.

### Code against spec

I read `summary_simplify` (`crates/mr-codec/src/handout.rs:1416-1464`)
clause by clause against spec `SPEC_refugium_mr1.md:25478-25507` and plan
§8.1's table. The two match:

- An `open` lock becomes `1`.
- An `and` drops its `1` parts: none left gives `1`, one left gives that
  part.
- An `or` with a `1` part becomes `1`; a `0` part is kept.
- A `thresh` becomes `1` when m ≥ k. Otherwise it becomes k − m over the
  rest, or that part alone when one is left.
- Simplification runs after the top-level split and before the
  `Const(false)` filter.
- `Count` (`paths.rs:423`) has no other variant: `Key`, `Multi`, `Hash`
  and a non-open `Lock` pass through unchanged.
- `count_node` (`paths.rs:657`) builds `Thresh` only from miniscript
  `thresh`/`Variable` (1 ≤ k ≤ n), so `rest.len() == 1` implies
  k − m = 1, as the doc comment says.

### Mutations

Each mutation is of `summary_simplify` or its call site. Each run used all
17 B1 rows by exact name (`target/gate/r2-mut-<name>.log`), and the file
was restored after each run.

| Mutation | Result |
|---|---|
| identity (call removed) | FAIL: codec row (rows 1-8, 12, 13) + `…_open_or` + `…_open_thresh` |
| simplify after the `0` filter | FAIL: row 12 |
| open-lock arm off | FAIL: 3 rows |
| `or`: `any` → `all` | FAIL: 3 rows (rows 1, 2, 7, 8) |
| `or` does not recurse | FAIL: 3 rows |
| `and` does not recurse | FAIL: codec + `…_open_or` |
| `and` one-left not collapsed | FAIL: row 12 |
| `thresh` does not recurse | FAIL: codec + `…_open_thresh` |
| `thresh` `m >= k` → `m > k` | FAIL: rows 4, 8 |
| `thresh` k not reduced | FAIL: codec + `…_open_thresh` |
| `thresh` one-left not collapsed | FAIL: rows 5, 13 |
| **`and` none-left → `And([])`, not `1`** | **PASS 17/17 (survives)**; see Known item K-1 |

### CLI probes

Each probe built a two-shape card with `hot_card(J4_SHAPE_1, …,
"B,D,hot", --hot-cold-seed)` and ran `address --shape 1` at slots 0 and 1
(`--open-slot` at slot 1).

- `wsh(and_v(v:pk(@0),or_d(pk(@1),and_v(v:older(52560),older(4320)))))`,
  row `keep open`. Slot 0 reads `B and (D or 52,560 blocks … and 4,320
  blocks …)`; slot 1 reads `B now`. Correct: B alone spends.
- `wsh(andor(pk(@0),older(52560),pk(@1)))`, row `open keep`. Slot 1
  reads `B now; D now`. Correct.
- `wsh(or_d(pk(@2),thresh(2,pk(@0),s:pk(@1),sln:1)))`, row `off keep`.
  The summary at slot 0 reads `I now; 1 of B, D now`, which is correct:
  the fold also handles a literal `1`. See M-1 for the same card's
  `--compromised` line.
- A plain three-shape card (`mint`, four seats, no rows):
  `wsh(and_v(v:multi(1,@0,@1),pk(@2)))` reads `1 of B, C and E now`, and
  `wsh(and_v(v:pk(@3),or_d(multi(2,@0,@1),pk(@2))))` reads
  `D and (2 of B, C or E) now`. See Known item K-2.

### Bookkeeping

- TRACE: B1 has 17 rows (O 12). The Total column sum is 112 + 1,248 +
  136 + 642 + 226 + 225 + 462 = 3,051, as stated. The three new rows'
  spec line ranges (L25479-25480, L25488-25489, L25499-25500) hold their
  quotes.
- The RED commit only appends; no earlier B1 row changed. This matches
  the ERRATA's "no earlier B1 row changes".
- The FOLLOWUPS `mr-batch-1-i1` (1) and (2) resolutions cite the right
  commits.

### Advice lens

The changed printed text is the summary line only; the fold adds no hint,
command or refusal. I followed it literally on every probe above, and none
yields a wrong card or seat binding. It prints no command. The toolkit
paragraph (0e458541) mirrors the spec examples.

## Critical

None.

## Important

None.

## Minor

- **M-1** (pre-existing, before batch 1; this sizes FOLLOWUPS
  `mr-count-words-literal-one`, which asked review r2 to measure it).
  - **Where:** `handout.rs:1286-1311` (`count_words`), via
    `row_paths_line`.
  - **Measured:** `create` accepts the template
    `wsh(or_d(pk(@2),thresh(2,pk(@0),s:pk(@1),sln:1)))` with row
    `off keep`. `address --shape 1 --slot 1 --compromised` then prints
    `this row leaves these paths: path 1: 2 of (B, D, (nobody)); funds
    here pass to whoever can satisfy one of them`. In fact B or D alone
    spends, and the same card's summary at slot 0 says `1 of B, D now`.
  - **Severity:** Minor. It needs a degenerate template (an always-true
    part inside a `thresh` or an `or`). It sits on a refusal path, and no
    batch 1 text changed it.
  - **Fix:** apply `summary_simplify`'s rule to `row_paths_line`'s
    alternatives before `count_words`. That needs a spec ruling, since the
    row-paths text is spec-quoted. Alternatively, have `create` refuse a
    literal `1` inside a `thresh` or an `or`.
  - **Next step:** update that FOLLOWUPS entry with this repro.

## Known items re-confirmed (already filed as spec PR 88 review r1 Minors; not counted)

- **K-1** = PR 88 r1 M-1 (filed `mr-spec-batch-1-i1-r1-deferred-minors`).
  This is the surviving mutant above, and its gap is in RED 3744f231, as
  plan §8.2 specified.
  - Measured under the mutant: `and[key(0), or[key(1), and[<open>,
    <open>]]]` prints `A and (B) now`, I-1's exact text.
  - The shape is reachable: the `and_v(v:older(52560),older(4320))` card
    above, row `keep open`, is accepted by `create`.
  - The code as built is correct.
  - Fix as filed: codec row 14, expecting `A now`.
- **K-2** = PR 88 r1 M-3 (pre-existing in batch 1's words rule; the fold
  adds instances, as filed).
  - **New measurement:** it is reachable on a plain card with no `open`
    row and no fold involvement: `1 of B, C and E now` and
    `D and (2 of B, C or E) now`.
  - **The misreading goes both ways:** the first, read as "1 of B, C, E",
    says B alone spends where E is required. That is weaker than the
    script, which the PR 88 report did not note.
  - The manual's new "so the line never names more than the script needs"
    (`45-mr.md:2426`) holds only under the line's grammar.
  - The owner may wish to re-size this item. The filed fix, parenthesizing
    a `<k> of …` part within an `and`, `or` or `thresh`, covers both
    directions.
- **K-3** = PR 88 r1 M-2. The fold changes the add-wait reading
  `and_v(v:L,1)` from "A and <lock>" to "A <lock>". The new reading is
  correct and no row pins it.
- **K-4** = PR 88 r1 N-3. The K1 manual wording "where it needs 2 of B, D
  and the opened lock" also parses as "(2 of B, D) and the lock". It is in
  0e458541 as the plan gave it.

## Nits

None new.

## Fold accounting

- From the fold commits (3744f231, b025acbf, c96682c4, 8435d3f9, toolkit
  0e458541; Sonnet, high effort): 0 C, 0 I, 0 M, 0 N new. K-1, K-3 and
  K-4 live in those commits but were filed before the fold, against plan
  §8 itself.
- Pre-existing: M-1 (before batch 1) and K-2 (batch 1 item (1)'s words
  rule).

0 / 0 / 1 / 0
