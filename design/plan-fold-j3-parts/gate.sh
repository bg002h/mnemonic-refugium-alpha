#!/usr/bin/env bash
# Lead's gate run for one step: $1 worktree, $2 checker step letter (or RED), $3 label.
set -u
W=$1; S=$2; L=$3
cd "$W"
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1 CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-20}
mkdir -p target/gate
cargo build --locked --all-targets > target/gate/$L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$L.log
python3 scripts/trace-quote-check.py | sed 's/.*; 192/192/'
if [ "$S" != RED ]; then python3 /scratch/code/shibboleth/mr-j3-parts/sec-check.py "$S" target/gate/$L.log; fi
