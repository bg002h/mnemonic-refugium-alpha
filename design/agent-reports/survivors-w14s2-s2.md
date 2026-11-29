**⚠ 3 Important (three survivors are real, each prints a wrong or unrunnable `--epoch <e'>` advice); 1 equivalent; the timeout is a real hang that counts as caught**

# Grade of the W14S2 S2 mutation survivors (head 8353c42d, mr#152)

Reviewer Sonnet 5.5, medium. Scratch copy `/scratch/cache/w14s2-s2-grade` (removed at the end); all mutants applied there by `sed`, one at a time, then reverted. Previous-round attribution: none of these findings is from a fix commit (the survivors are in the build's own code; r1's I-2 test `w14s2s2_current_later_epoch_boundary` only covers tip < B(2), not tip = B(e')).

The fix tests are in `/scratch/cache/w14s2-s2-survivor-tests.patch` (appended to `crates/mr-cli/tests/w14s2s2_order.rs`, 3 tests, text below). Run with `PATH=$HOME/.cargo/bin:$PATH cargo nextest run --locked -E 'test(<name>)'`.

## Summary table

| # | Mutant | Verdict | Grade | Killed by |
|---|---|---|---|---|
| 1 | current.rs:691:71 `> -> >=` | real | Important | `w14s2s2_current_tip_at_later_boundary` |
| 2 | refuges.rs:942:13 `< -> <=` | real | Important | `w14s2s2_boundary_create_line_ending_c_at_e_hi` |
| 3 | refuges.rs:958:47 `> -> >=` (tip) | real | Important | `w14s2s2_boundary_create_line_tip_at_later_boundary` |
| 4 | refuges.rs:958:32 `> -> >=` (b) | equivalent | Nit | no test can |
| 5 | refuges.rs:943:11 `+= -> *=` | real infinite loop, caught | none | any `create` row at E = 0 |

All three new tests PASS unmutated:
```
PASS w14s2s2_order::w14s2s2_current_tip_at_later_boundary
PASS w14s2s2_order::w14s2s2_boundary_create_line_tip_at_later_boundary
PASS w14s2s2_order::w14s2s2_boundary_create_line_ending_c_at_e_hi
Summary 3 tests run: 3 passed, 4550 skipped
```

## I-1 `current.rs:691:71` (`n.value > q.tip.height` in `boundary_part`'s e' search)

Spec §16 item 5 (SPEC_refugium_mr1.md:37306-37309): e' is "the smallest epoch ... whose boundary the tip has not reached (tip < B_s(e'))". The code's own line 678 (`b.value > q.tip.height` returns) treats B == tip as reached; the mutant treats the same equality as not reached for e'. At tip = B(e') the mutant names an epoch whose boundary the coin already passes, so the advice "to keep path @2 first, pass `--epoch e'`" is wrong (the deposit opens path @3 first). Item 5 rows exist (TRACE `w14s2s2_current_*`), the equality edge has none. Grade Important (removes spec-rule behaviour, wrong card-order advice).

Reachable: CARD_VX (B(0)=264,465, B(1)=317,025, B(2)=369,585), `--height 369585`: epoch 1 answered, B(2) == tip. Unmutated prints `--epoch 3`; mutant prints `--epoch 2`.

Fix test (name per TRACE row naming `w14s2s2_current_*`; add a TRACE row):
```rust
#[test]
fn w14s2s2_current_tip_at_later_boundary() {
    // The tip is exactly epoch 2's boundary B(2) = 369,585: "tip < B(e')"
    // fails, so e' = 2 is skipped and the line names epoch 3.
    let r =
        run(r##"current CARD_VX --network signet --height 369585 --time 1821908000 --lead 30d"##);
    r.exit(0);
    r.stdout_has(r##"slot 0: epoch 1"##);
    r.stderr_has(r##"warning: if path @3 is an heir's: at slot 0, epoch 1 passed its boundary at block 317,025: a coin deposited now opens path @2 no earlier than path @3's after() date; to keep path @2 first, pass `--epoch 3` to `mr address`"##);
}
```
Mutant run (691 `n.value >= q.tip.height`): `FAIL w14s2s2_current_tip_at_later_boundary`; the other two PASS (Summary 2 passed, 1 failed).

## I-2 `refuges.rs:942:13` (`while e < top` -> `<=`)

Spec §16 item 4 *Ending* (:37248-37252, :37264-37265): e' is "up to slot 0's last valid epoch and e_hi at the run's tip ... `address` refuses an epoch past e_hi"; form (c) is "when no <e'> exists". The mutant lets the loop test e = top + 1, one epoch past e_hi. When top = e_hi < last valid epoch (and always when E = e_hi), `member_paths(top+1, 0)` is valid (refuses only past the last valid epoch, paths.rs:872-879 doc, `member_paths_checks`), so the line prints form (a)/(b) naming an epoch that `mr address` refuses (guard.rs:2521-2525 `if e <= hi`): an unrunnable command in the advice. Grade Important. The spec notes form (c) is "unrowed", which is why nothing kills it.

Reachable (no new fixture needed beyond an inline template): slot 0's anchor is the template's smallest after(); with after(3000000) the anchor exceeds tip + 10 years + 28,800 (guard.rs:2460-2465 gives first_beyond 0), so the run prints "epoch 0 only" and e_hi = 0 = E. Unmutated: line ends at `after() date` (form c). Mutant: e = 1, B(1) > b and > tip, so it prints `--epoch 1 ... before block ...`.

Fix test (`w14s2s2_boundary_*` prefix; add a TRACE row for form (c), now rowed end to end):
```rust
#[test]
fn w14s2s2_boundary_create_line_ending_c_at_e_hi() {
    // after(3000000) is far past tip + horizon: e_hi = 0, so no epoch above
    // E = 0 is offered (`address` refuses an epoch past e_hi): form (c).
    let r = run(
        r##"create wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),or_i(and_v(v:pkh(@2),older(65535)),and_v(v:pkh(@3),after(3000000)))))) TIP INPUTS --accept-anchor --accept-late-unlock"##,
    );
    r.exit(0);
    r.stdout_has(r##"      epoch move: from block 2,934,465 (estimated between 2073-12-26 and 2078-12-14), a coin deposited in epoch 0 opens spending path 3 no earlier than spending path 4's after() date"##);
}
```
Mutant run (942 `while e <= top`): `FAIL w14s2s2_boundary_create_line_ending_c_at_e_hi`; the other two PASS.

## I-3 `refuges.rs:958:47` (`n.value > card.ctx.tip.height` -> `>=`)

Spec §16 item 4 *Ending*: B_0(e') "above both <B> and the run's tip". At B(e') == tip the mutant picks e' although the tip has reached its boundary: the line says "pass `--epoch e'` ... before block B'" with B' already reached (past), the same wrong advice as I-1 on the `create` line. Important. Reachable: VX at tip height 317,025 (= B(1)); unmutated names `--epoch 2 ... before block 369,585`, mutant `--epoch 1 ... before block 317,025`.

Fix test (`w14s2s2_boundary_*`):
```rust
#[test]
fn w14s2s2_boundary_create_line_tip_at_later_boundary() {
    // The tip is exactly epoch 1's boundary B(1) = 317,025: item 4's e' must
    // have a boundary above the tip, so e' = 2.
    let r = run(r##"create VX --network signet --height 317025 --time 1793000000 INPUTS"##);
    r.exit(0);
    r.stdout_has(r##"      epoch move: from block 264,465 (≈ 2025-12-01, reached by this run's tip), a coin deposited in epoch 0 opens spending path 3 no earlier than spending path 4's after() date, so for a coin deposited from then on pass `--epoch 2` to `mr address` before block 369,585, and from block 369,585 on follow `mr current`"##);
}
```
Mutant run (958 `n.value >= card.ctx.tip.height`): `FAIL w14s2s2_boundary_create_line_tip_at_later_boundary`; the other two PASS.

## 958:32 (`n.value > b` -> `>=`): EQUIVALENT (Nit)

It differs only when B_0(e') == b for some e' > E. `b` is the heir-masked boundary at E and `later_epoch` recomputes with the same mask (`heir[j]`, length guarded at :950). `unlock::boundary` (unlock.rs:123-141) returns min over pairs of A_j - O_i, where pair qualification (`fi.o > 0`, `ai < aj`) reads only the presence and order of height afters and O, and `Facts.a` is the path's max height `after()` (unlock.rs:30-37). Every height `after()` value at epoch e is `h + (e + shift) * Δ_h` (eval.rs:1334-1337, `after_value`; `Open` is not present in slot 0, whose row is the identity, eval.rs:736-737), and `member_paths` refuses an out-of-range value (paths.rs:931-934) so no clamping enters `Facts`. So each A moves by exactly (e' - E)·Δ_h, O does not move, the qualifying pairs and the minimising pair are the same, and B_0(e') = b + (e' - E)·Δ_h. Δ_h is non-zero: the evaluator refuses a zero delta (eval.rs:578 `DeltaZero`) and refuses a height `after()` with no height delta (eval.rs:649-657 `DeltaMissing`, so `unwrap_or(0)` at :1335 is unreachable for a height after). Hence B_0(e') > b strictly for every e' > E, and `>` and `>=` agree. Proven by the code above; mutant run: all 3 new tests PASS with it applied (no test can fail). Optional: the `n.value > b` guard is dead code given §5; keep it as the spec's wording (spec says "above both"), or drop it with a comment. Nit.

## 943:11 (`e += 1` -> `e *= 2`): real hang, counts as caught, hides nothing

With E = 0 (every `create` fixture) `e` stays 0 and the body re-runs `member_paths(0, 0)`, `boundary` returns B(0) == b so `n.value > b` is false and the loop is `while 0 < top` forever. Run with the mutant applied: `w14s2s2_boundary_create_line`, `_skips_passed_epochs` and my `_tip_at_later_boundary` each `SLOW [> 60.000s]` until SIGTERM (Summary: 1 passed, 3 failed; the passing one is the e_hi = 0 row whose loop never enters). So a test fails by never finishing, and the 1500 s gate timeout is only that hang's price. It is not a slow test over a survivor. For E >= 1 the mutant would double and terminate, but no row has E >= 1 (the `create` kit block's E is 0 on every fixture): Minor, filed below. No change needed for the gate; consider counting TIMEOUT as caught explicitly in the gate summary.

## Minors / Nits

- M-1: no `create`/`upgrade` row has E >= 1 in `later_epoch`, so loop-variable mutants that terminate for E >= 1 are only caught by the hang at E = 0 (`upgrade ... --index N` rows at a later E would cover it).
- N-1: `n.value > b` at refuges.rs:958 is provably always true (above); comment or drop.
- N-2: the three new tests need TRACE rows (`scripts/trace-runs-check.py` reads `crates/*/tests/`): rows `w14s2s2_current_tip_at_later_boundary` (§16 item 5), `w14s2s2_boundary_create_line_tip_at_later_boundary` and `w14s2s2_boundary_create_line_ending_c_at_e_hi` (§16 item 4 Ending); also update the TRACE sentence "Forms (b) and (c) are unrowed" in the spec and the row counts (36 spec rows, plus plan rows) when they land.

Not run: the full mutation gate over the patch (controller's step); the whole nextest suite (only the three rows plus the `w14s2s2_boundary_create_line*` family under the hang mutant).

C / I / M / N: 0 / 3 / 1 / 2
