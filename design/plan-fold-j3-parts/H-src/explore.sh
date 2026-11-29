#!/bin/bash
# Scratch: run H-src/explore.rs appended to the original fj3_at47.rs; restores the file after.
set -u
cd /scratch/code/shibboleth/mr-j3-sec-H
F=crates/mr-cli/tests/fj3_at47.rs
cp $F /scratch/code/shibboleth/mr-j3-parts/H-src/fj3_at47.saved
cat /scratch/code/shibboleth/mr-j3-parts/H-src/explore.rs >> $F
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1
cargo nextest run --locked -p mr-cli --test cli_tests -E "test(h_explore)" --no-capture > target/gate/explore.log 2>&1
echo exit $?
cp /scratch/code/shibboleth/mr-j3-parts/H-src/fj3_at47.saved $F
