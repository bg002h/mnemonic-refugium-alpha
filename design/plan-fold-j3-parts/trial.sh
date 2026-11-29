#!/usr/bin/env bash
# Lead's trial replay from section files (not the assembled plan): $1 worktree, $2 sections order (e.g. MLVOGSHKP)
set -u
W=$1; ORDER=$2; P=/scratch/code/shibboleth/mr-j3-parts
cd "$W"
pe() { python3 scripts/plan-edits.py "$@" | tail -1; }
git checkout -q cea58b14 -- design && python3 $P/planowned.py
mkdir -p crates/mr-cli/tests/fj3_common crates/mr-cli/tests/fj3_base crates/mr-cli/src/lost_or_stolen
touch crates/mr-codec/src/lost.rs crates/mr-codec/src/lost_text.rs crates/mr-cli/tests/fj3_common/mod.rs crates/mr-cli/tests/{fj3_at47,fj3_kits,fj3_los,fj3_lost,fj3_member,fj3_pages}.rs
echo "== D"; pe $P/lead-d.md --step D
for x in $(echo $ORDER | grep -o .); do
  grep -q '^#### Edit R' $P/$x-red.md 2>/dev/null && { echo "== R $x"; pe $P/$x-red.md --step R; }
  grep -q '^#### Edit E' $P/$x-red.md 2>/dev/null && { echo "== E $x"; pe $P/$x-red.md --step E; }
done
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH MR_REQUIRE_TOOLS=1
mkdir -p target/gate
FJ3_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj3_capture_kit_base$/)' > target/gate/capture-fj3.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj3_base/; sha256sum crates/mr-cli/tests/fj3_base/kits.json
git add -A >/dev/null; git -c user.name=bg -c user.email=noreply@example.invalid commit -qm "trial RED"
bash $P/gate.sh "$W" RED red
for x in $(echo $ORDER | grep -o .); do
  echo "== GREEN $x"
  [ "$x" = V ] && touch crates/mr-cli/src/lost_or_stolen.rs crates/mr-cli/src/lost_or_stolen/{triage,verdict,gone,succ,sweep}.rs
  pe $P/$x-green.md --step $x
  [ -f $P/$x-pre.sh ] && bash $P/$x-pre.sh
  bash $P/gate.sh "$W" $x g$x
  git add -A >/dev/null; git -c user.name=bg -c user.email=noreply@example.invalid commit -qm "trial GREEN $x"
done
