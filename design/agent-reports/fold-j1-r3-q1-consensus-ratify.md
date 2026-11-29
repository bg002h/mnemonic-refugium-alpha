# Fold J1 r3, J1-OPEN-R3 Q1: ratification of the consensus text (Fable)

Worktree `mr-fold-j1`, branch `spec/fold-j1`, head `53611758` (the commit
that adds `fold-j1-r3-q1-consensus-text.md`). Read-only except this file;
nothing committed. Option A not reopened; nothing outside the consensus
text reviewed. Line numbers are head's unless marked "after edit".

## Verdict per point

| # | Point | Verdict |
| --- | --- | --- |
| 1 | AT10 clause matches §2's surplus-plate test and the chain-wide stub check where it cites them | **ACCEPT** |
| 2 | Trigger decision grounded; `verify A --card S` with N's plates exits 0 | **ACCEPT** |
| 3 | R5 fixture and its `create` command runnable | **OBJECT** (one fixture assertion is false by the spec; the row's outcome is unchanged) |
| 4 | Every pinned exit and stderr line in both rows is produced by a cited spec line | **ACCEPT** |
| 5 | Partial closure of FU `mr-fold-j1-spec-r1-deferred-minors` M-13 | **ACCEPT** |

Scratch gate re-run from head in my own scratchpad: counts equal the
writer's exactly (section "Gate outputs").

## 1. ACCEPT: the clause's citations

- "at the same origin path" is §2's exact phrase (L10520-10522: "set aside
  before seating, when another plate at the same origin path carries the
  card's stub"). "passes" in the clause is the chain form's passing
  (L20555-20556: "passes a plate when it carries any stub of any shape of
  any card given"), which is the right test in a chain run, as the writer
  says in item 5.
- "fails the stub check" is the complement of L20555-20556; "the stubs of
  the shapes that use them" is L20552-20554 and L10754-10755 verbatim.
- "§4's set-aside, "no seat of this card"" quotes §4 L12271-12272 ("plate
  at <path>: no seat of this card") exactly; the code at
  `seating.rs:2416-2424` filters those plates out before the stub check,
  as the clause says.
- "the base card whose set id is the addendum's `parent_set_id`" is the
  Links rule's wording (L20403-20404).
- "Every other rule of §2's stub check stands" and "New seats' plates are
  minted with the stubs of the shapes that use them" are the old clause's
  sentences, kept word for word (the scratch `old_clause.txt` occurs once
  in head's spec and is the text the writer names).

## 2. ACCEPT: the trigger is grounded

- Without N, A can be linked only to a successor whose `pred_set_id` is
  N's set id (L20403-20406); any other `--card` meets the not-linked
  refusal first (L20411-20420). So "the parent's successor" is the only
  non-parent case, as the writer says.
- `verify A --card S` with N's plates: S is made by `--supersedes N
  --replace @2` with no `--shapes` (TRACE L6116-6120), so its shapes are
  N's templates; the stub is "md's template id of P⁺_k" (L10752-10753),
  "computed from the template alone (not the origin paths, Fingerprints
  TLV or Pubkeys TLV)" (L10328-10330), so S's stubs are <N0> and <N1>
  (the fixture asserts it, TRACE L6101-6103). N's @0 and @1 plates carry
  <N0> and <N1>; N's @2 plate carries <N0> (shape 0 alone uses @2). Each
  carries a stub of a shape of a card given, so each passes
  (L20555-20556); G's @3 plate carries <A0>, A's own. Exit 0 follows.
- Checked that nothing else refuses that run: S is the live base card
  and A is retired (L20424-20429: A's `parent_set_id` is "a given
  successor's `pred_set_id`"); the contiguity check orders only the live
  base card's addenda and those of retired base cards *given*
  (L20466-20469), and N is not given; the chain-wide checks run over the
  live chain, S alone (L20512-20513); AT6 applies to `member`/`address`
  hand-out and `create` only (L20456-20466), not `verify`. A key for every
  card seat of A is given.
- The clause's "With the parent card given, a plate that fails the stub
  check meets §2's stub check, not AT10" agrees with row
  `fj1_stub_plate_passes_across_chain` ("X's @0 plate is still refused as
  today", TRACE L6231).

## 3. OBJECT: R5's fixture assertion is false by the spec

**The defect.** The row says "the fixture asserts that neither (0, 0) stub
`create` prints for R5's shapes is <N0>, <N1> or <A0>". By the spec, R5's
two stubs are each <A0>:

- §3 L10729-10731: `create` "numbers local `@j` by first occurrence as
  md1 requires". So R5's block 1 `wsh(multi(2,@1,@2))` is stored as
  local `wsh(multi(2,@0,@1))` with mapping [1, 2]; R5's block 0 is
  `wsh(multi(2,@0,@1))` with mapping [0, 1]; A's `wsh(multi(2,@0,@3))`
  is local `wsh(multi(2,@0,@1))` with mapping [0, 3].
- §2 L10328-10330: the template id "is computed from the template alone
  (not the origin paths, Fingerprints TLV or Pubkeys TLV)"; L10752-10753:
  shape k's stub is that template id of P⁺_k.
- The build agrees: `CardStubSet::of_shapes` (`plates.rs:939-950`) takes
  each shape's own `Descriptor` (`card.rs:1103-1107`: "its own `@j`") and
  keeps `seats` beside it; `card_stubs` (`plates.rs:1035-1048`) hashes
  the descriptor's template.

So a Sonnet implementer writing that assertion gets a failing fixture and
must stop. R5 itself is legal: canonical rule 10 compares B_k
(L10722: "two shapes with equal B_k"), and B_k carries "the mapping as
n_k 5-bit card seats" (L10740-10742), so [0, 1] and [1, 2] differ;
L10754-10755 ("the distinct stubs of the shapes that use the seat")
already allows two shapes with one stub.

**The row's outcome is unchanged.** With `--card R5` and no N, the stubs
of the cards given are {<A0>}; N's plates carry <N0> and <N1> only, so
all three fail and AT10 names @0; G's @3 plate carries <A0> and passes.
The `--card S` run and the `--card R5 --card N` rerun do not depend on
R5's stubs' relation to <A0>.

**Erratum (exact replacement, in the second TRACE row of the consensus
text's §3).** Replace

```
the fixture asserts that neither (0, 0) stub `create` prints for R5's shapes is <N0>, <N1> or <A0>.
```

with

```
the fixture asserts that neither (0, 0) stub `create` prints for R5's shapes is <N0> or <N1>, and asserts nothing about <A0> (R5's two templates and A's are one 2-of-2 once §3 numbers local `@j` by first occurrence, so the three shapes print one stub; what the row needs is that N's plates carry no stub of A's or R5's).
```

**The rest of point 3 holds.** Every flag of R5's `create` either exists
in today's `mr create --help` (`--network`, `--room` ("`create`'s default
16"), `--shapes` (with `slots`), `--keys` taking `@j=` records, `--role`,
`--no-other-cards-on-these-paths`, `--height`/`--time` for the tip) or is
a J1 flag the spec defines and the build owes (`--supersedes`,
`--no-other-addenda`: §7 L21240-21268; FOLLOWUPS L3116-3118). Today's
clap has none of `--supersedes`, `--addendum-to`, `--no-other-addenda`,
`--replace` (`grep -rn` over `crates/mr-cli/src` hits only a reserved
name at `common.rs:2108`), so R5's command is runnable exactly to the
degree R's and R4's are. Required inputs match R's form (TRACE
L6124-6126): roles as N, no `--seat-map` (a successor keeps the letters),
records at round 1 for a room successor, no `--hot-cold-seed` (neither R5
template has a single-key path). A room successor "has fresh room
(`--room`, default 16)" (L19987-19989), so S_total 18 (2 + 16) needs no
match with N's; `--no-other-addenda` is required at step 4 (L21258-21262)
and given.

## 4. ACCEPT: pinned exits and stderr lines

Row `fj1_stub_at10_then_runs`: exit 1 and the one-line text are the new
clause (after edit L20562-20569); "seat @0" is its "<i> the lowest card
seat"; the reverse-order run is its "whatever order the plates are given
in"; "exactly one line beginning "mr: "" is safe because `verify` prints
AT1/AT2 on stdout (L20385-20386) and `verify` refuses rather than warns on
every chain check (L20450-20453, L20505-20509, L20510-20514); the `--card
N` rerun's exit 0 is L20555-20556 (the same run as row
`fj1_stub_plate_passes_across_chain`).

Row `fj1_stub_at10_card_not_parent`: the `--card R5` run is the clause's
"`--card` with only other cards of the chain, such as the parent's
successor" (A links to R5 by L20404-20406); its exit 1 and text are the
clause's; the `--card R5 --card N` rerun's exit 0: N retired (R5 names it
by `pred_digest`) and A retired, the contiguity check passes A at σ_base
2 = Σ S_k of N (L20466-20470), the chain-wide checks run over R5 alone,
and every plate passes by N's or A's stubs (L20555-20556); the `--card S`
run's exit 0 is section 2 above.

## 5. ACCEPT: M-13's partial closure

FOLLOWUPS L3179 M-13 has two halves. The first ("AT10 fires when the
stubs 'are all another card's', which `mr` cannot know") is closed by
the clause's "when a plate at a seat's path fails the stub check", a test
`mr` runs. The second ("`export`'s AT10 policy unstated") is untouched:
the clause still says "A run on an addendum … is refused, exit 1", while
§2 L10382 makes a stub mismatch "a loud warning in `export`" and
L20506-20509 has `export` and `member --for-spend` never block on the
chain. The writer says so and decides nothing. Re-graded in the touched
text: it stays **Minor** (an implementer meets an undecided point and
stops, per the project rule; no wrong result is prescribed).

## Gate outputs

Fresh copy of `design/` and `scripts/` from head `53611758` (`git
archive`) in my scratchpad; the writer's `edit/apply.py` and its text
files applied to it. First, the scratch edit files against the report:
`new_clause.txt`, `new_bi.txt` and `new_rows.txt` are byte-identical to
the report's three code blocks (Python comparison); `old_clause.txt` and
`old_bi.txt` each occur exactly once in head's spec.

Baseline (head, unedited):
```
$ python3 -I scripts/trace-quote-check.py
3855 rows with a Quote column: 3234 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/TRACE_mr_v0_1.md design/SPEC_refugium_mr1.md
design/TRACE_mr_v0_1.md:1
design/SPEC_refugium_mr1.md:0
```

After `apply.py`:
```
$ python3 -I /scratch/code/shibboleth/scratch-at10/edit/apply.py . /scratch/code/shibboleth/scratch-at10/edit
applied
$ python3 -I scripts/trace-quote-check.py
3856 rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/TRACE_mr_v0_1.md design/SPEC_refugium_mr1.md
design/TRACE_mr_v0_1.md:0
design/SPEC_refugium_mr1.md:0
$ diff <worktree>/scripts/trace-quote-allowlist.txt scripts/trace-quote-allowlist.txt
allowlist unchanged
$ grep -n "without its parent card" design/SPEC_refugium_mr1.md
20562:  plates must still seat). A run on an addendum without its parent card
$ grep -n "fj1_stub_at10" design/TRACE_mr_v0_1.md | cut -c1-40
6232:| §5d | L20389 | "seat @<i>'s plate
6233:| §5d | L20562 | "without its paren
$ diff -q design/SPEC_refugium_mr1.md /scratch/code/shibboleth/scratch-at10/design/SPEC_refugium_mr1.md; diff -q design/TRACE_mr_v0_1.md /scratch/code/shibboleth/scratch-at10/design/TRACE_mr_v0_1.md
(no output: my edited copies equal the writer's scratch copies)
```

The writer's numbers are reproduced: 0 new misses, 0 stale entries,
J1-OPEN 0/0, allowlist unchanged, the one new row's quote found. The
erratum above changes no Quote column, so it leaves these counts as they
are.

Also run: `cargo run --locked -q -p mr-cli -- create --help` (flag list
used in section 3).

Not machine-checked (no build exists for J1): the three `verify` runs'
exit codes and the R5 `create`, as the writer says; they follow from the
spec lines cited above.

## Residual, graded

- **Important: 0. Critical: 0.**
- **M-1** (pre-existing, re-graded, stays Minor): M-13's second half,
  `export`/`member --for-spend` under AT10's "refused, exit 1" against §2
  L10382 and L20506-20509. Not this text's to decide.
- **N-1**: the report's section 5 cites "L20556-20557" for the pass rule;
  in head it is L20555-20556. The checker ignores line numbers; no text
  change needed.
- **N-2**: the first row's line column stays "L20389" (pre-existing; the
  clause is at L20562 after edit). The checker ignores it. The fold may
  set it to L20564 while touching the row; nothing depends on it.
- **N-3**: the fold should edit FOLLOWUPS L3179 so M-13 records which
  half closed, e.g. append " (first half closed by the r3 Q1 fold: the
  trigger is now 'fails the stub check'; the `export` half stays open)".
  The consensus text names the closure but gives no FOLLOWUPS line.
