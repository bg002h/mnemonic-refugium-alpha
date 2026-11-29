#!/usr/bin/env bash
# design/SPEC_mr_codec_api.md section 11: compiles the signature stub
# (scripts/api-stub/lib_stub.rs as `mr_codec::api_stub`) against the current
# HEAD, in a scratch worktree
# under target/ (never /tmp), with `cargo check`, `cargo clippy -D warnings`
# and `cargo doc -D warnings --document-private-items` on CI's toolchain. The stub's own
# header says what it does not check.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
wt="$root/target/api-stub-wt"
if git -C "$root" worktree list --porcelain | grep -qx "worktree $wt"; then
  git -C "$root" worktree remove --force "$wt"
fi
git -C "$root" worktree add --detach "$wt" HEAD >/dev/null
trap 'git -C "$root" worktree remove --force "$wt"' EXIT
cp "$root/scripts/api-stub/lib_stub.rs" "$wt/crates/mr-codec/src/api_stub.rs"
cp "$root/scripts/api-stub/plan.rs" "$wt/crates/mr-codec/src/api_plan_stub.rs"
# The cli half (scripts/api-stub/cli_stub.rs) is not compiled: since the
# API's move (32ecf6bd) its `take_request`, `request` and `view` are methods
# of `mr-cli` itself, which it would duplicate (FOLLOWUPS
# `api-stub-check-cli-stub-duplicates`, retired by W-14 stage 2's spec PR).
# The stub's module (B1-1's crate-root line `extern crate self as
# mr_codec;` is in lib.rs since 32ecf6bd; FOLLOWUPS
# `api-stub-check-extern-crate-dup`).
printf '\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
cd "$wt"
# CI's toolchain (rust-toolchain.toml, 1.85.0), first on PATH: `cargo +1.85.0`
# is not enough, cargo would find a system `cargo-clippy` first.
pinned="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin"
[ -x "$pinned/cargo" ] || { echo "api stub: no pinned toolchain at $pinned" >&2; exit 1; }
export PATH="$pinned:$PATH"
cargo clippy --version | grep -q '^clippy 0\.1\.85 ' || { echo "api stub: clippy is not 0.1.85" >&2; exit 1; }
export CARGO_TARGET_DIR="$root/target/api-stub-pinned"
cargo check --locked -p mr-codec -p mr-cli
cargo clippy --locked -p mr-codec -p mr-cli --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked -p mr-codec -p mr-cli --no-deps --document-private-items
echo "api stub: cargo check, clippy -D warnings and doc -D warnings (1.85.0) passed"
