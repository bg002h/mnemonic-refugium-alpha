#!/usr/bin/env bash
# Section G: replay RED then GREEN from c54b294f in the G worktree, gate each.
set -u
W=/scratch/code/shibboleth/mr-j3-sec-G; P=/scratch/code/shibboleth/mr-j3-parts
cd "$W"
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1
git checkout -q --detach c54b294f && git status --short | head -3
mkdir -p target/gate
python3 scripts/plan-edits.py $P/G-red.md --step R
cargo build --locked --all-targets > target/gate/G-red-build.log 2>&1; echo "red build exit $?"
cargo fmt --check > target/gate/G-red-fmt.log 2>&1; echo "red fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/G-red-clippy.log 2>&1; echo "red clippy exit $?"
cargo nextest run --locked --no-fail-fast -E 'test(/fj3_(destroyed|carriers|at50|at46|hot_|held_hot_seat_not|addendum_alone)/)' > target/gate/G-red-rows.log 2>&1; echo "red rows exit $?"
grep -E '^ +Summary' target/gate/G-red-rows.log
git add -A crates && git commit -qm "scratch G replay: RED" && git log --oneline -1
python3 scripts/plan-edits.py $P/G-green.md --step G
cargo build --locked --all-targets > target/gate/G-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/G-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/G-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/G-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/G-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/G.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/G.log
python3 scripts/trace-quote-check.py | sed 's/.*; 192/192/'; 
python3 $P/sec-check.py G target/gate/G.log G
git add -A crates && git commit -qm "scratch G replay: GREEN G" && git log --oneline -1
