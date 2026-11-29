#!/usr/bin/env python3
"""The author's replay of the assembled mr-batch-2 plan: every step's sh blocks, verbatim, in order.

Usage: python3 -I replay_plan.py <plan> <replay worktree> <toolkit replay worktree path> <first step> <last step>

Each sh block runs whole in a fresh bash of its own, as plan §5 tells the
implementer (whose tool keeps no variable and no working directory between
calls): cwd the replay worktree, after a prelude of `set -u` and §5's two
`export` lines (plus CARGO_TARGET_DIR, off /tmp: $REPLAY_CARGO_TARGET_DIR,
default /scratch/cache/batch2-plan-target). The environment is the
caller's less every name any block assigns as `NAME=` or `for NAME in`
(PATH kept), so a stray export cannot supply a value a block failed to
set (a name set only through `eval`, as 7.1's G_O, is not seen). A block
FAILS when bash exits non-zero or prints "<name>: unbound variable" (a
read of a variable the block did not set, in the block or in a subshell of
it). Output goes to <worktree>/target/gate/replay-step<N>.log and to
stdout, one "----- block" line per block with its plan line and exit code;
the last line is "replay: <n> blocks run, <k> failed", and the exit code
is 1 when k > 0.

Only these are redirected: step 0's worktree creation (the replay worktree
is made by the caller, at the plan's head), the build worktree's path, the
toolkit worktree's creation and path, every `git push`; step 9 (it opens
PRs and writes the coordinator's status) is not run. The commit message
files the implementer writes with a file-editing tool are written here
with the first line the plan gives.

What it does NOT check: a variable read that never runs (a branch the
block did not take, or step 9's blocks); a command that fails in the
middle of a block whose last command exits 0 (the expected lines of each
step are compared by the reader, not by this script).
"""
import os
import pathlib
import re
import subprocess
import sys

plan_p, W, TK, a, b = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
t = pathlib.Path(plan_p).read_text().split("\n")
steps, cur, inb, buf, start = {}, None, False, [], 0
in4 = False
for i, l in enumerate(t, 1):
    if not inb and l.startswith("````"):
        in4 = not in4 if (l == "````" or not in4) else in4
        continue
    if in4:
        continue
    m = re.match(r"^### Step (\d+):", l)
    if m and not inb:
        cur = int(m.group(1))
        steps.setdefault(cur, [])
        continue
    if re.match(r"^## [0-9]", l) and not inb and not l.startswith("## 5."):
        cur = None
    if l.startswith("```sh") and cur is not None and not inb:
        inb, buf, start = True, [], i
        continue
    if inb and l == "```":
        steps[cur].append((start, "\n".join(buf) + "\n"))
        inb = False
        continue
    if inb:
        buf.append(l)

target = os.environ.get("REPLAY_CARGO_TARGET_DIR", "/scratch/cache/batch2-plan-target")
pre = ("set -u\nexport PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH\n"
       f"export MR_REQUIRE_TOOLS=1 MR_REQUIRE_SHELLS=fish,zsh CARGO_TARGET_DIR={target}\n")
every = "".join(x for bl in steps.values() for _, x in bl)
assigned = set(re.findall(r"(?:^|[\s;&|(])([A-Za-z_][A-Za-z0-9_]*)=", every, re.M)) | set(re.findall(r"\bfor ([A-Za-z_][A-Za-z0-9_]*) in\b", every))
env = {k: v for k, v in os.environ.items() if k == "PATH" or k not in assigned}
unbound = re.compile(r"^bash: line \d+: [A-Za-z_][A-Za-z0-9_]*: unbound variable$", re.M)
msgs = {"red-msg.txt": "RED: mr-batch-2 (spec §12) (author's replay)",
        "close-msg.txt": "mr-batch-2: bookkeeping and the phase-close gate (author's replay)",
        "manual-msg.txt": "manual(mr): mr-batch-2 in lockstep (author's replay)"}
for x in "OFNUC":
    msgs[f"{x}-msg.txt"] = f"GREEN {x}: mr-batch-2 (author's replay)"
gate = pathlib.Path(W) / "target/gate"
gate.mkdir(parents=True, exist_ok=True)
for f, m in msgs.items():
    (gate / f).write_text(m + "\n")


def redirect(body):
    body = body.replace("cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin\n", "")
    body = body.replace("git worktree add -b build/batch-2 ../mr-b2-build origin/plan/batch-2\n", "")
    body = body.replace("cd ../mr-b2-build\n", "")
    body = body.replace("/scratch/code/shibboleth/mr-b2-build", W)
    body = body.replace("worktree add -b build/mr-batch-2-manual /scratch/code/shibboleth/mt-b2-manual", f"worktree add --detach {TK}")
    body = body.replace("/scratch/code/shibboleth/mt-b2-manual", TK)
    return re.sub(r"git push[^\n&;]*", "echo replay-no-push", body)


ran, failed = 0, []
for n in range(a, b + 1):
    if n == 9:
        print("step 9: not run (it opens PRs)")
        continue
    print(f"===== step {n}", flush=True)
    out = []
    for k, (line, block) in enumerate(steps.get(n, []), 1):
        r = subprocess.run(["bash", "-c", pre + redirect(block)], cwd=W, env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        ran += 1
        bad = r.returncode != 0 or unbound.search(r.stdout) is not None
        if bad:
            failed.append(f"{n}.{k} (plan line {line})")
        text = f"----- block {n}.{k} (plan line {line}) rc={r.returncode}{' FAIL' if bad else ''}\n{r.stdout}"
        out.append(text)
        print(text, flush=True)
    (gate / f"replay-step{n}.log").write_text("".join(out))
print(f"replay: {ran} blocks run, {len(failed)} failed" + (": " + ", ".join(failed) if failed else ""))
sys.exit(1 if failed else 0)
