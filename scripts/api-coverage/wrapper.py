#!/usr/bin/env python3
# Spec SPEC_mr_codec_api.md, Appendix P (coverage): installed in place of the
# instrumented `mr` binary by run.sh. Tags each `mr` run with the nextest test
# that started it (the nearest ancestor process run as `--exact <name>`),
# sends its coverage profile to a folder of that test, and execs the real
# binary with argv, stdin, stdout, stderr and cwd untouched.
import hashlib
import json
import os
import sys

WORK = "@WORK@"


def test_name():
    pid = os.getppid()
    for _ in range(16):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                args = [a.decode("utf-8", "replace") for a in f.read().split(b"\0") if a]
            with open(f"/proc/{pid}/stat") as f:
                stat = f.read()
        except OSError:
            return None
        if "--exact" in args:
            i = args.index("--exact")
            if i + 1 < len(args):
                return args[i + 1]
        pid = int(stat.rsplit(")", 1)[1].split()[1])
        if pid <= 1:
            return None
    return None


test = test_name() or "?"
tag = hashlib.sha1(test.encode()).hexdigest()[:16]
os.makedirs(f"{WORK}/prof/{tag}", exist_ok=True)
with open(f"{WORK}/runs/{os.getpid()}-{tag}.json", "w") as f:
    json.dump({"test": test, "tag": tag, "argv": sys.argv[1:]}, f)
os.environ["LLVM_PROFILE_FILE"] = f"{WORK}/prof/{tag}/%p-%m.profraw"
os.execv(f"{WORK}/mr.real", [sys.argv[0]] + sys.argv[1:])
