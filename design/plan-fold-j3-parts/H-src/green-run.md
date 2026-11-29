#### Step 8's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step H
```

Expected: `plan-edits: applied 3 edit(s) of step H to 3 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/H-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/H-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/H-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/H-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/H.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/H.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step H, over target/gate/H.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed at K and P fail),
`trace-quote exit 0`, and the checker's last line `step-ok` (every row homed
at M, L, V, O, G, S and H passes, among them section H's 19). The lead fills
the assembled counts. Measured by this section's author on the integration
worktree (*Machine checks*). Any `step-FAIL`: fix this step's code; a
failure this step's text does not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN H: fold J slice J3, AT48, the older-epoch line and E and S" -m "Plan design/PLAN_build_fold-j3.md step 8. $(grep -E '^ +Summary' target/gate/H.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

