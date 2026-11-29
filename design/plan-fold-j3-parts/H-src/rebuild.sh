#!/bin/bash
# Section H scratch loop: reset my four files to the base, apply RED then GREEN
# from H-src, rustfmt, copy the formatted text back into H-src, then clippy.
set -u
cd /scratch/code/shibboleth/mr-j3-sec-H
P=/scratch/code/shibboleth/mr-j3-parts/H-src
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1
git checkout -q c54b294f -- crates/mr-cli/tests/fj3_at47.rs crates/mr-cli/tests/fj3_common/mod.rs crates/mr-cli/src/lost_or_stolen/sweep.rs crates/mr-codec/src/lost.rs crates/mr-codec/src/lost_text.rs
python3 $P/mkred.py > $P/red-edits.md
python3 $P/mkedits.py > $P/green-edits.md
python3 scripts/plan-edits.py $P/red-edits.md --step R | tail -1 || exit 1
python3 scripts/plan-edits.py $P/green-edits.md --step H | tail -1 || exit 1
cargo fmt
python3 $P/syncred.py
python3 $P/sync.py
git status --short
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1
echo "clippy exit $?"
grep -E "^(warning|error)" -A14 target/gate/clippy.log | head -60
