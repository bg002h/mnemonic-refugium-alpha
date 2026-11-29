#!/usr/bin/env python3
"""The lead's replay of the assembled plan: every step's sh blocks, verbatim, in order.

Usage: python3 replay-plan.py <plan> <replay worktree> <toolkit replay worktree path> <first step> <last step>
Each step runs in one bash (its blocks in order), cwd the replay worktree,
output to <worktree>/target/gate/replay-step<N>.log and to stdout. Only
these lines are redirected to scratch: step 0's worktree creation, every
`git push`, the build and toolkit branch names and paths. The commit
message files the implementer writes with a file-editing tool are written
here with the first line the plan's text gives them.
"""
import pathlib
import re
import subprocess
import sys

plan_p, W, TK, a, b = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
t = pathlib.Path(plan_p).read_text().split("\n")
steps, cur, inb, buf = {}, None, False, []
in4 = False
for l in t:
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
        inb, buf = True, []
        continue
    if inb and l == "```":
        steps[cur].append("\n".join(buf) + "\n")
        inb = False
        continue
    if inb:
        buf.append(l)

TITLE = {"M": "member", "L": "lost.rs", "V": "the verb", "O": "the verdict", "G": "gone seats",
         "S": "AT47", "H": "AT48", "K": "kits", "P": "pages"}
pre = ("set -u\nexport PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH\n"
       "export MR_REQUIRE_TOOLS=1 CARGO_BUILD_JOBS=20\nmkdir -p target/gate\n")
msgs = {"red-msg.txt": "RED: fold J slice J3 (spec \"Fold J, slice J3\") (lead's replay)",
        "close-msg.txt": "fold J slice J3: bookkeeping and phase-close gate (lead's replay)",
        "manual-msg.txt": "manual: mr chapter, refugium fold J slice J3 (lead's replay)"}
for x, ti in TITLE.items():
    msgs[f"{x}-msg.txt"] = f"GREEN {x}: fold J slice J3, {ti} (lead's replay)"
gate = pathlib.Path(W) / "target/gate"
gate.mkdir(parents=True, exist_ok=True)
for f, m in msgs.items():
    (gate / f).write_text(m + "\n")
for n in range(a, b + 1):
    if n == 13:
        print("step 13: not run (it opens PRs)")
        continue
    body = "".join(steps.get(n, []))
    body = body.replace("cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin\n", "")
    body = body.replace("git worktree add -b build/fold-j3 ../mr-fold-j3-build origin/master\n", "")
    body = body.replace("cd ../mr-fold-j3-build\n", "")
    body = body.replace("/scratch/code/shibboleth/mr-fold-j3-build", W)
    body = body.replace("worktree add -b build/mr-fold-j3-manual ../mt-mr-fold-j3-manual", f"worktree add --detach {TK}")
    body = body.replace("/scratch/code/shibboleth/mt-mr-fold-j3-manual", TK)
    body = re.sub(r"git push[^\n&;]*", "echo replay-no-push", body)
    log = gate / f"replay-step{n}.log"
    print(f"===== step {n}", flush=True)
    r = subprocess.run(["bash", "-c", pre + body], cwd=W, capture_output=True, text=True)
    log.write_text(r.stdout + r.stderr)
    print(r.stdout + r.stderr, flush=True)
