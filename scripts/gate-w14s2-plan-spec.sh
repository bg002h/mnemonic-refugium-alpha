#!/usr/bin/env bash
# Specification-only gate. No new public-plan implementation is exercised.
# Checks signature compilation, existing-primitives fixture preflight and
# deliberate failures. Does not prove graph/closure, new-route DP bounds,
# actual parity, consent, GUI behavior or independent review acceptance.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
python3 scripts/w14s2-plan/check.py --self-test
python3 scripts/trace-quote-check.py
python3 scripts/trace-runs-check.py
bash ci/code-docs-check.sh
git diff --check
base=5b9a17bb42f2037449ef0e4026f1dddfebf86aca
git diff --quiet "$base" -- crates Cargo.toml Cargo.lock vendor rust-toolchain.toml .github
wt="$root/target/w14s2-plan-spec-wt"
if git worktree list --porcelain | rg -F -x "worktree $wt" >/dev/null; then
    echo "spec gate: scratch worktree already exists; inspect it before retrying" >&2
    exit 1
fi
git worktree add --detach "$wt" HEAD >/dev/null
trap 'git -C "$root" worktree remove --force "$wt"' EXIT
cp scripts/api-stub/lib_stub.rs "$wt/crates/mr-codec/src/api_stub.rs"
cp scripts/api-stub/plan.rs "$wt/crates/mr-codec/src/api_plan_stub.rs"
cp scripts/w14s2-plan/oracle.rs "$wt/crates/mr-codec/src/w14_plan_oracle.rs"
cp scripts/w14s2-plan/fixtures.json "$wt/crates/mr-codec/src/w14_plan_fixtures.json"
printf '\n#[doc(hidden)]\n#[allow(missing_docs)]\npub mod api_stub;\n#[cfg(test)]\nmod w14_plan_oracle;\n' >> "$wt/crates/mr-codec/src/lib.rs"
pinned="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin"
[ -x "$pinned/cargo" ] || { echo 'pinned Rust1.85 toolchain missing' >&2; exit 1; }
export PATH="$pinned:$PATH"
export CARGO_TARGET_DIR="$root/target/w14s2-plan-spec-pinned"
cd "$wt"
cargo check --locked -p mr-codec -p mr-cli
cargo clippy --locked -p mr-codec -p mr-cli --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings' cargo doc --locked -p mr-codec -p mr-cli --no-deps --document-private-items
cargo test --locked -p mr-codec --lib w14_plan_preflight -- --list > "$root/target/w14-plan-preflight-list.txt"
python3 - "$root/target/w14-plan-preflight-list.txt" <<'PY'
from pathlib import Path
import sys
lines=Path(sys.argv[1]).read_text().splitlines()
found={x.removesuffix(': test') for x in lines if x.endswith(': test')}
expected={'w14_plan_oracle::w14_plan_preflight_'+x for x in ['signature','catalogue','mapping','timing','limits','review_fixtures']}
assert found == expected, (found, expected)
print('discovered exactly six existing-primitives/signature/fixture-shape preflight tests')
PY
cargo test --locked -p mr-codec --lib w14_plan_preflight -- --nocapture
# A wrong hand-specified quorum must produce a behavioral assertion failure.
python3 - <<'PY'
from pathlib import Path
import json
p=Path('crates/mr-codec/src/w14_plan_fixtures.json')
d=json.loads(p.read_text()); d['catalogue'][0]['quorums'][0]=2
p.write_text(json.dumps(d))
PY
if cargo test --locked -p mr-codec --lib w14_plan_oracle::w14_plan_preflight_catalogue -- --exact > "$root/target/w14-plan-wrong-fixture.log" 2>&1; then
    echo 'spec gate: changed fixture falsely passed' >&2; exit 1
fi
rg -q 'assertion.*failed' "$root/target/w14-plan-wrong-fixture.log"
rg -q '0 passed; 1 failed' "$root/target/w14-plan-wrong-fixture.log"
cp "$root/scripts/w14s2-plan/fixtures.json" crates/mr-codec/src/w14_plan_fixtures.json
mkdir -p crates/mr-codec/examples
negative=crates/mr-codec/examples/w14_plan_bad_signature.rs
cat > "$negative" <<'RS'
fn main() {
    let req = mr_codec::api::CreateRequest::default();
    let _ = mr_codec::api_stub::api::analyze_create_plan(&req, mr_codec::Network::Signet);
}
RS
if cargo check --locked -p mr-codec --example w14_plan_bad_signature > "$root/target/w14-plan-secret-signature.log" 2>&1; then
    echo 'spec gate: secret-bearing request falsely accepted' >&2; exit 1
fi
rg -q 'error\[E0308\]' "$root/target/w14-plan-secret-signature.log"
rg -q 'PlanRequest' "$root/target/w14-plan-secret-signature.log"
cat > "$negative" <<'RS'
fn bad(req: &mr_codec::api_stub::api::plan::PlanRequest) {
    let _ = mr_codec::api_stub::api::analyze_create_plan(req);
}
fn main() {}
RS
if cargo check --locked -p mr-codec --example w14_plan_bad_signature > "$root/target/w14-plan-network-signature.log" 2>&1; then
    echo 'spec gate: missing network falsely accepted' >&2; exit 1
fi
rg -q 'error\[E0061\]' "$root/target/w14-plan-network-signature.log"
echo 'PASS: 18 rows, 10 catalogue entries, six existing-primitives/fixture-shape probes, seven static negatives, one wrong-fixture assertion, two compile-fail calls.'
echo 'Not covered: new API runtime, group graph/closure, renewed DP proof, actual-create parity, GUI/consent or independent review.'
