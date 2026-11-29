#!/bin/bash
# Section H scratch: an integration worktree (mr-j3-sec-H2) = c54b294f plus the
# O, G and S drafts at their scratch commits (spliced: shared files are base +
# each section's appended tail) plus section H's RED and GREEN from H-src.
# Measurement only: nothing here is published.
set -eu
B=c54b294f
I=/scratch/code/shibboleth/mr-j3-sec-H2
P=/scratch/code/shibboleth/mr-j3-parts/H-src
O=${O:-$(git -C /scratch/code/shibboleth/mr-j3-sec-O rev-parse HEAD)}
G=${G:-$(git -C /scratch/code/shibboleth/mr-j3-sec-G rev-parse HEAD)}
S=${S:-$(git -C /scratch/code/shibboleth/mr-j3-sec-S rev-parse HEAD)}
echo "O $O  G $G  S $S"
if [ ! -d $I ]; then
  git -C /scratch/code/shibboleth/mr-j3-lead worktree add --detach $I $B >/dev/null
fi
cd $I
git checkout -q $B -- .
git clean -fdq crates
show() { git -C /scratch/code/shibboleth/mr-j3-sec-$1 show $2:$3; }
for f in crates/mr-codec/src/lost_text.rs crates/mr-codec/src/lost.rs crates/mr-codec/src/chain_text.rs; do
  python3 - "$f" "$O" "$G" "$S" <<'PY'
import subprocess, sys
f, o, g, s = sys.argv[1:]
base = open(f).read()
out = base
for sec, c in (("O", o), ("G", g), ("S", s)):
    t = subprocess.run(["git", "-C", f"/scratch/code/shibboleth/mr-j3-sec-{sec}", "show", f"{c}:{f}"],
                       capture_output=True, text=True, check=True).stdout
    assert t.startswith(base), f"{sec} {f}: not a pure append"
    out += t[len(base):]
open(f, "w").write(out)
PY
done
show O $O crates/mr-cli/src/lost_or_stolen/verdict.rs > crates/mr-cli/src/lost_or_stolen/verdict.rs
show G $G crates/mr-cli/src/lost_or_stolen/gone.rs > crates/mr-cli/src/lost_or_stolen/gone.rs
show S $S crates/mr-cli/src/lost_or_stolen/succ.rs > crates/mr-cli/src/lost_or_stolen/succ.rs
python3 $P/mkred.py > $P/red-edits.md
python3 $P/mkedits.py > $P/green-edits.md
python3 scripts/plan-edits.py $P/red-edits.md --step R | tail -1
python3 scripts/plan-edits.py $P/green-edits.md --step H | tail -1
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1
mkdir -p target/gate
cargo nextest run --locked -p mr-cli --test cli_tests -E 'test(/^fj3_at47::/)' --no-fail-fast > target/gate/int.log 2>&1 || true
grep -E "^ +(PASS|FAIL) \[" target/gate/int.log | sed 's/ *\[.*cli_tests / /' | sort -u
grep "Summary\|^error" target/gate/int.log | head
