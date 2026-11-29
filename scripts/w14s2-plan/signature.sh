#!/usr/bin/env bash
# External signature clients; no analyzer call is executed.
# Usage: bash scripts/w14s2-plan/signature.sh stub|runtime
# Owns only its fresh scratch worktree; keeps all output and its own target.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
mode=${1:-}
case "$mode" in stub|runtime) ;; *) echo 'usage: signature.sh stub|runtime' >&2; exit 2;; esac
pinned="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin"
[ -x "$pinned/cargo" ] || { echo 'Rust1.85 missing' >&2; exit 1; }
export PATH="$pinned:$PATH"
export CARGO_TERM_COLOR=never
wt="$root/target/w14s2-plan-client-wt-$mode"
[ ! -e "$wt" ] || { echo "client scratch already exists: $wt" >&2; exit 1; }
if git worktree list --porcelain | rg -F -x "worktree $wt" >/dev/null; then
    echo "client scratch registration already exists: $wt" >&2; exit 1
fi
out=${GATE_CLIENT_LOG_DIR:-$root/target/w14s2-plan-clients-$mode-$(date -u +%Y%m%dT%H%M%SZ)}
mkdir -p "$out"
# Capture tracked runtime edits too; reject new files omitted from the index.
# This lets the gate validate a response before its acceptance commit.
if [ "$mode" = runtime ]; then
    python3 - <<'PY'
import subprocess
paths=subprocess.check_output(['git','ls-files','--others','--exclude-standard','--','crates'],text=True)
assert not paths.strip(), 'untracked runtime source cannot be left out of signature probe'
PY
    git rev-parse HEAD > "$out/runtime-base.txt"
    git diff HEAD --binary -- crates Cargo.toml Cargo.lock vendor rust-toolchain.toml > "$out/runtime.patch"
fi
git worktree add --detach "$wt" HEAD > "$out/worktree.log" 2>&1
trap 'git -C "$root" worktree remove --force "$wt"' EXIT
if [ "$mode" = runtime ] && [ -s "$out/runtime.patch" ]; then
    git -C "$wt" apply --binary < "$out/runtime.patch"
fi
if [ "$mode" = stub ]; then
    cp scripts/api-stub/lib_stub.rs "$wt/crates/mr-codec/src/api_stub.rs"
    cp scripts/api-stub/plan.rs "$wt/crates/mr-codec/src/api_plan_stub.rs"
    printf '\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n' >> "$wt/crates/mr-codec/src/lib.rs"
fi
export CARGO_TARGET_DIR="$root/target/w14s2-plan-client-target-$mode"
mkdir -p "$wt/crates/mr-codec/examples"
example="$wt/crates/mr-codec/examples/w14_plan_contract_client.rs"
python3 -I scripts/w14s2-plan/clients.py --mode "$mode" > "$example"
cp "$example" "$out/positive.rs"
(cd "$wt" && cargo check --locked -p mr-codec --example w14_plan_contract_client) > "$out/positive.log" 2>&1
for kind in CreateRequest Card Walk Path network; do
    python3 -I scripts/w14s2-plan/clients.py --mode "$mode" --negative "$kind" > "$example"
    cp "$example" "$out/negative-$kind.rs"
    if (cd "$wt" && cargo check --locked -p mr-codec --example w14_plan_contract_client) > "$out/negative-$kind.log" 2>&1; then
        echo "FAIL: $kind client unexpectedly compiled" >&2; exit 1
    fi
    if [ "$kind" = network ]; then error=E0061; else error=E0308; fi
    rg -q "error\[$error\]" "$out/negative-$kind.log"
    rg -q 'analyze_create_plan' "$out/negative-$kind.log"
done
printf 'PASS: %s external clients,44schema items,1positive,5intended compile failures; no analyzer invoked. Logs: %s\n' "$mode" "$out"
