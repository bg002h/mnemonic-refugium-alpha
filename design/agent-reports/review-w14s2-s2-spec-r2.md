**⚠ 1 Important (fold 5 text; fix is one edit)**

# Review r2: W14S2 S2 spec fold 5 (head 9e293c7b), one Sonnet slice

Scope: `git diff c5dfc16b 79d7f4d0`. Read-only; own target dir built, run, removed by exact path.
Machine-run by me: gate normal (36 rows, 38 fixtures, 0 not as expected, built `mr` at head); `create VX TIP INPUTS` (rc 0, "spending path 3: @2 (bob) … 409 days", "path 4: @3 (carol)", earliest epoch 0, default scan epochs 0 … 12); `current CARD_V AT_B`, `CARD_VCR TIP`, `CARD_VX TIP --lead 30d` (older() lines name "path @1/@2/@3", never a path-j-only `after()` path); row counts 17 red, 19 green, 36 rows (match Coverage, Build impact (2)(4), FOLLOWUPS (2)(4)).
Arithmetic by hand, B(e) = B(0) + eΔ with Δ 52,560: V/VL/VEB 371,180 -> 423,740; VS9 316,060 -> 368,620; VC60/VC65/VCR 318,620 -> 371,180; VX 264,465 (330,000 − 65,535), 317,025, 369,585. All match the architect's values; VX tip 323,000 sits between B(1) and B(2) so e' = 2; VX create-line date 2025-10-25 as the architect gave. Advice order check on VX: at epoch 1, path 4 opens 382,560 < path 3's 388,535 (flip); at epoch 2, 435,120 > 388,535 (kept). So `--epoch 2` is right.
Faithfulness: architect Q2 items 1-9 and Q3 all applied as ruled; I1/I3/I4 applied (13 (P) rows = 6 + 1 + 2 + 1 + 3, matches). No wrong epoch, wrong path, or unrunnable printed command found in any row.

## Important

**I-1 (fold 5, from the architect's "replace the ending with `<ending>`", not resolved by the fold). Item 4 template prints a doubled comma, and form (c) a trailing one.**
`SPEC_refugium_mr1.md:37243`: `… spending path <j>'s after() date, <ending>"` and `:37244` "<ending> is one of *Ending*'s three forms". But each form as written in *Ending* (`:~37256-37262`) begins with its own comma: `", so for a coin deposited …"`, and form (c) is "no clause after it". Read literally: (a)/(b) print "after() date, , so for a coin" (and the V example at `:37249`, which has one comma, contradicts the template); (c) prints "after() date, " with a dangling ", ". Forms (b) and (c) are unrowed, so no row catches it; (a) is pinned by rows, so the build would be guided by the rows, but a Sonnet implementer reading the template has to choose (the brief's "implementer must choose" rule).
Fix wording: change `:37243` to `… spending path <j>'s after() date<ending>"` and `:37244` to `<ending> is one of *Ending*'s three forms, each written with its own leading comma, or empty for (c)`.

## Minor
- M-1 (fold 5, wording copied from s2 I1's fix text): Build impact (4) `:~37857` and FOLLOWUPS (4) say each (P) test "puts the printed epoch into the row's own `mr address` command". Only the three advice-run rows have an `mr address` command; the other ten rows' commands are `create`, `upgrade` or `current`. Say "into an `mr address` command it types itself" (s2 I1's own earlier wording, review r1 s2 L15).
- M-2 (fold 5): item 5 says <keys_j> names paths "as `current`'s own lines do". `current` prints keys only for `older()` paths; j is an `after()` path and is never printed by `current` (measured: VCR's @1, V's @3 only through its older() line). The naming is still the same form and the keys are right; reword to "in the form of" or note j may not appear in `current`'s lines.
- M-3 (earlier text, newly reachable): `upgrade` is said to print the line "with the same text and condition (S11: B uses no tip …)" (`:~37251`), yet <e'> now depends on the run's tip. Add "except <e'>, which uses the run's tip".
- M-4 (fold 5): `<keys>` for a multi-key path is not spelled out; point at `keys_text()` (`crates/mr-codec/src/current.rs:516`) when the build starts.

## Nit
- N-1 (fold 5): *Ending* says (c) needs "every later epoch … to be past its boundary at the tip"; the definition also requires > <B>, which holds for every e' > e since B grows by Δ. Harmless.
- N-2 (fold 5): E68 "Fold 4b" paragraph still quotes the old `<e+1>` ending before the appended r1 sentence; per the architect's instruction (keep the record), fine.

## Fold accounting
Fold 5 (Sonnet medium) is the source of I-1 (inherited template wording), M-1 (copied), M-2, M-4, N-1, N-2; M-3 is earlier text. 1 I / 3 M / 2 N from fold 5 text out of 1 / 4 / 2.

C / I / M / N: 0 / 1 / 4 / 2
