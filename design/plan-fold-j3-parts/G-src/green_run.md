#### Step 6's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step G
```

Expected: `plan-edits: applied 3 edit(s) of step G to 3 file(s)`. Then
run:

```sh
cargo build --locked --all-targets > target/gate/G-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/G-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/G-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/G-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/G.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/G.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step G, over target/gate/G.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after G fail),
`trace-quote exit 0`, and the checker's last line `step-ok`. Measured by
this section's author on `c54b294f` + G's R500 to R502 + G1 to G3
(sections O, S, H, K and P absent, so the rows that need step O's lines
fail there) and on that state with step O's draft under it: see
*Machine checks*. The lead fills the assembled counts. Any `step-FAIL`:
fix this step's code; a failure this step's text does not explain: stop
and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN G: fold J slice J3, the destroyed items, carriers and gone seats" -m "Plan design/PLAN_build_fold-j3.md step 6. $(grep -E '^ +Summary' target/gate/G.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).
