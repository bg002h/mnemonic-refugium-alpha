## 4. Tests: how each row is written, and where

### 4.1 One row, one test

Every row of TRACE section "Fold J, slice J3" (<NROWS> rows: the spec's
110, Q1's `fj3_compute_renumbered_shape`, Q2's
`fj3_member_renumbered_shape_paths`, and the <NADDED> rows this plan adds,
§3.1 D16) is one `#[test] fn <row name>()` in the file §4.3 gives it, in
`crates/mr-cli/tests/`, and **no other** `#[test]` in the `fj3_*` files
but the kit guard's `#[ignore]`d capture test (step K): so `cargo
nextest run --locked -E 'test(/(^|::)fj3_/)'` runs exactly the J3 rows
and the capture test, and the count is checked against TRACE. **Every
row is written by this plan as a complete edit block** (§8, letter R):
the implementer writes no test. A row's test does what the row's Rule
column says, in the order it says, and nothing the row does not say:

- **Fixtures.** Cards come from `crate::fj3_common` (edit D5), J2's
  `crate::fj2_common` and J1's `crate::fj1_common`: `rv()`, `na()`,
  `ns()`, `od()`, `om()`, `ay(&n)`, J1's `n()`, `a(&n)`, `ax(&n)`,
  `s_(&n)`, `s_prime(&n)`, `x()`, `n1p()`, `s1p(&n1p)`, `hn()`,
  `hn1(&hn)`, `hs()`, `u()`, `ah(&hn)`, `full_chain()` (TRACE's LX), J2's
  `rn()`, `n0()`; seed A is `fj3_common::seed_a(i)` (decision D6),
  `A<i>r<r>` `arec(i, r)`, `A1` `aword1(i)`, `<seed A's words>`
  `awords(i)`, `<XA>` `xa()`; an ordinary seed's `L<i>r<r>` is
  `rec('L', i, r)`, `L1` `word1('L', i)`; a card's plate for seat i is
  `Made::plate(i)` (TRACE's B-plate, C-plate, F-plate: `n.plate(0)`,
  `n.plate(1)`, `n.plate(2)`); `<idX0>` is `ids(&x)[0]`.
- **A `mr lost-or-stolen` run** is `fj3_common::los(args)` (the
  arguments, then `--network testnet` and the tip, as TRACE's "every `mr
  lost-or-stolen` run below passes `--network testnet --height H --time
  T`"), or `los_raw(args)` when a row leaves out or changes the network
  or the tip; `los_args(&[&card, &other…], "ITEMS")` gives the
  positional card's strings bare, then the items, then `--card <value>`
  for each other card. A card given to a flag is one argument,
  `<card>.value()`; a card given positionally is its strings, one
  argument each. `<dX>` is `x.digest`, `<idX>` `x.set_id`, "<X's
  strings>" `x.strings`; `<date>` is `fj3_common::DATE` (the UTC date of
  T, measured), H and T `fj3_common::H` and `T`.
- **Reading TRACE's verbs**, as J1 plan §4.1: "exit N" `exit(&o, N)`;
  "exactly "T"" for a line `has_line`; "stderr exactly" `stderr_is`;
  "holds"/"contains" `holds`; "no" `lacks`; "a line beginning"; "in this
  order" (line positions compared); clap's texts: a missing argument
  "the following required arguments were not provided", an unknown one
  "unexpected argument", an invalid value "invalid value"; "mr: " opens
  every refusal line on stderr.
- **Every expected text is a literal** copied from the row, its `<x>`
  filled from the fixtures in the test. No row builds an expected text
  by calling the code under test (`mr_codec::lost_text`, `chain_text`,
  `error`, `kits`).
- **Run what you print.** Where a row runs a command a run printed, the
  test takes it from that run's output (the text inside its one backtick
  pair), splits it with `fj1_common::shell_words`, fills its CAPITALS
  and "…" as the row says, and runs that, never a hand-written copy.
- **Every row names the mutation it kills** (§4.3's last column, from
  its step's "Rows homed here"): the one-line change to the code that
  the row fails on (the J2 build's whole-diff lesson (a): a rule's every
  input has its own row or leg).
- **A row that cannot be run as its text says**: stop and ask; never
  adapt the row.

### 4.2 Where a row first passes

Each row has a **home step**: the GREEN step after which it first passes.
After step X's GREEN commit, every row homed at X or earlier passes; a
row homed later may already pass (that is not a failure). At RED (step
1) every row fails (measured: §5 step 1.5). A row homed at or before the
current step that fails only because something a later step builds is
missing: stop and ask (this plan homed it wrongly).

The filter of a step's rows, and of every row homed at or before it, is
printed by this command (it reads §4.3's table from the plan; `S` the
step letter):

```sh
python3 - "$S" <<'PY'
import re, sys
order = "MLVOGSHKP"
s = sys.argv[1]
t = open("design/PLAN_build_fold-j3.md").read()
t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
t = t[: t.index("\n\n")]
rows = re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M)
own = [r for r, h in rows if h == s]
upto = [r for r, h in rows if order.index(h) <= order.index(s)]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(own), len(upto))
print(f(own))
print(f(upto))
PY
```

It prints the two counts, then the step's filter, then the cumulative
filter.

### 4.3 The row table

Each row's test is written by the plan section whose R range in §8
holds it (M R100-R199, L R200-R299, V R300-R399, O R400-R499, G
R500-R599, S R600-R699, K R700-R799, P R800-R899, H R900-R999); the
implementer needs only File and Home. Kills is the one-line mutation
the row fails on.

