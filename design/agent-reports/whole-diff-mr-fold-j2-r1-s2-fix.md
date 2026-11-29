# Fix for whole-diff r1 s2 I-1: row `fj2_t10_old_root_on_chain_card`

Machine-checked in a detached worktree at e3cfae17 (`/scratch/code/shibboleth/review-j2-s2`, its own `target/`, removed afterwards). Apply the three edits below exactly. Nothing else changes.

## Edit 1: `crates/mr-cli/tests/fj2_root.rs` (insert)

Insert the block below directly after the closing `}` of `fn fj2_t10_old_root_on_sibling()` and before `#[test]` `fn fj2_t10_own_keys_not_compared()`. Leave one empty line between that `}` and the block. Every helper it calls already exists (`fj2_common`, `fj1_common`), so no import changes.

```rust
#[test]
fn fj2_t10_old_root_on_chain_card() {
    // TRACE: a successor of RN with RA given as `--card`, the old root FX1
    // given again and `--root-letters G` (false: RA's G is an ordinary
    // seed), `--seat-map B,D,K --replace @2`, stdin FX1: exit 1, AT25 for
    // RN's seat @0 (T10 over the chain cards: whole-diff r1 s2 I-1). The
    // refusal is stderr's one "mr: " line (the root's prompts and
    // fingerprint line come first).
    let rn = rn();
    let ra = ra(&rn);
    let mut a = s(&[
        "--supersedes",
        &rn.value(),
        "--card",
        &ra.value(),
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "G",
        "--seat-map",
        "B,D,K",
        "--replace",
        "@2",
        "--word1",
        &format!("@2={}", word1('K', 2)),
        "--keys",
    ]);
    a.extend([
        fxkey(FX_1, 'B', 0, 0),
        fxkey(FX_1, 'D', 1, 0),
        key('K', 2, 1),
    ]);
    a.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "gina=cosigner:K",
    ]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 1);
    let refusals: Vec<String> = stderr_lines(&o)
        .into_iter()
        .filter(|l| l.starts_with("mr: "))
        .collect();
    assert_eq!(
        refusals,
        [format!(
            "mr: root 1 made seat @0 of set {}: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root",
            rn.set_id
        )],
        "in:\n{}",
        all(&o)
    );
    lacks(&out(&o), "card digest:");
}
```

## Edit 2: `design/TRACE_mr_v0_1.md`, the row (insert)

Insert this as a new line directly after the row ending `| P | FJ2 | fj2_t10_old_root_on_sibling | |` (L6618 at e3cfae17). Its §, Line and Quote columns are copied from that row.

```text
| §5e | L21841 | "root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card" | (produced by §5e *T10*, over the chain cards; whole-diff r1 s2 I-1) a successor of RN with RA given as a chain card and the old root FX1 given again, `--root-letters G` false (RA's G is an ordinary seed): `mr create --supersedes <RN's strings> --card <RA's strings> --root - --root-first-card --root-letters G --seat-map B,D,K --replace @2 --word1 @2=K1 --keys @0=FX1.B0r0 @1=FX1.D1r0 @2=K2r1 --role alice=creator:B,D --role bob=heir:D --role gina=cosigner:K --network testnet --no-other-cards-on-these-paths` and the tip, stdin FX1: exit 1, stderr's one line beginning "mr: " is exactly "mr: root 1 made seat @0 of set <idRN>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root" (the root's prompts and its fingerprint line come before it); no "card digest:" on stdout | P | FJ2 | fj2_t10_old_root_on_chain_card | |
```

## Edit 3: `design/TRACE_mr_v0_1.md`, the counts (keeps "Counts per phase" true)

The coordinator did not ask for this edit. It keeps the counts true (FJ2 74 to 75, P +1). Three changes:

- the FJ2 counts row: `| **74** | 0 | 36 | 0 | 34 | 3 | 1 | 0 | — | 0 |` becomes `| **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |`
- the Total row: `| **Total** |  | **3328** | 123 | 1351 |` becomes `| **Total** |  | **3329** | 123 | 1352 |` (the rest of the row is unchanged)
- directly after the sentence `The columns sum to the Total: 3,328 = D 123 + P 1,351 + W 141 + O 753 + F 241 + V 228 + A 491.` (the end of the paragraph "**Fold J, slice J2 build**"), add one empty line and then this paragraph:

```text
**Fold J, slice J2 build, whole-diff review r1 fold** (report `whole-diff-mr-fold-j2-r1-s2.md`, I-1) adds 1 row (P +1), `fj2_t10_old_root_on_chain_card`, in phase row FJ2 (74 to 75): the Total 3,328 to **3,329**. It retires no row. The columns sum to the Total: 3,329 = D 123 + P 1,352 + W 141 + O 753 + F 241 + V 228 + A 491.
```

The whole TRACE diff, `git diff -U0`:

```diff
diff --git i/design/TRACE_mr_v0_1.md w/design/TRACE_mr_v0_1.md
index aa57f9c6..bcdfa18f 100644
--- i/design/TRACE_mr_v0_1.md
+++ w/design/TRACE_mr_v0_1.md
@@ -6618,0 +6619 @@ rewritten by the J2 plan fold), and every golden output Build impact
+| §5e | L21841 | "root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card" | (produced by §5e *T10*, over the chain cards; whole-diff r1 s2 I-1) a successor of RN with RA given as a chain card and the old root FX1 given again, `--root-letters G` false (RA's G is an ordinary seed): `mr create --supersedes <RN's strings> --card <RA's strings> --root - --root-first-card --root-letters G --seat-map B,D,K --replace @2 --word1 @2=K1 --keys @0=FX1.B0r0 @1=FX1.D1r0 @2=K2r1 --role alice=creator:B,D --role bob=heir:D --role gina=cosigner:K --network testnet --no-other-cards-on-these-paths` and the tip, stdin FX1: exit 1, stderr's one line beginning "mr: " is exactly "mr: root 1 made seat @0 of set <idRN>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root" (the root's prompts and its fingerprint line come before it); no "card digest:" on stdout | P | FJ2 | fj2_t10_old_root_on_chain_card | |
@@ -6951,2 +6952,2 @@ and D, tip 1,000,000 / 1,900,000,000).
-| **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **74** | 0 | 36 | 0 | 34 | 3 | 1 | 0 | — | 0 |
-| **Total** |  | **3328** | 123 | 1351 | 141 | 753 | 241 | 228 | 491 | — | 14 |
+| **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |
+| **Total** |  | **3329** | 123 | 1352 | 141 | 753 | 241 | 228 | 491 | — | 14 |
@@ -6977,0 +6979,2 @@ and D, tip 1,000,000 / 1,900,000,000).
+**Fold J, slice J2 build, whole-diff review r1 fold** (report `whole-diff-mr-fold-j2-r1-s2.md`, I-1) adds 1 row (P +1), `fj2_t10_old_root_on_chain_card`, in phase row FJ2 (74 to 75): the Total 3,328 to **3,329**. It retires no row. The columns sum to the Total: 3,329 = D 123 + P 1,352 + W 141 + O 753 + F 241 + V 228 + A 491.
+
```

## Mutation (the new test must fail under it)

```diff
diff --git i/crates/mr-cli/src/create/rootrun.rs w/crates/mr-cli/src/create/rootrun.rs
index 186d9025..892354b6 100644
--- i/crates/mr-cli/src/create/rootrun.rs
+++ w/crates/mr-cli/src/create/rootrun.rs
@@ -185,6 +185,7 @@ pub fn t10(roots: &[RootRun], chain: &[&Given], given: &[Given]) -> Result<(), F
     let cards: Vec<&Given> = chain
         .iter()
         .copied()
+        .filter(|_| false)
         .chain(given.iter().filter(|g| g.flag == "--sibling"))
         .chain(given.iter().filter(|g| g.flag == "--bundle-card"))
         .collect();
```

Under the mutation the new test fails: `FAIL [   0.396s] (1/1) mr-cli::cli_tests fj2_root::fj2_t10_old_root_on_chain_card`, `Summary [   0.399s] 1 test run: 0 passed, 1 failed, 4046 skipped`. The run reaches the guardrails, and its only `mr: ` line is the `--hot-cold-seed` refusal ("mr: seat @0's seed alone spends now, … pass `--hot-cold-seed` to accept"), not AT25. The mutation was reverted before the other checks.

## Checks (at e3cfae17 plus edits 1 to 3, unmutated)

- `cargo nextest run --locked -E 'test(/(^|::)fj2_t10_old_root_on_chain_card$/)'`: `PASS [   0.276s] (1/1) mr-cli::cli_tests fj2_root::fj2_t10_old_root_on_chain_card`; `Summary [   0.279s] 1 test run: 1 passed, 4046 skipped`. PASS
- `cargo nextest run --locked --workspace --no-fail-fast`: `Summary [  84.229s] 4012 tests run: 4012 passed, 35 skipped`. PASS
- `cargo fmt --check`: exit 0, no output. PASS
- `cargo clippy --locked --all-targets -- -D warnings` (toolchain 1.85.0): exit 0, `Finished `dev` profile [optimized + debuginfo] target(s) in 19.65s`. PASS
- `python3 scripts/trace-quote-check.py`: exit 0, `4062 rows with a Quote column: 3441 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed`. PASS

Not run: the phase-close row count by exact name for the 75 FJ2 rows, regtest, rustdoc, `--doc`, vendor-freshness. The fold changes no source, so these should come out as before, but the fold's gate must re-run them.
