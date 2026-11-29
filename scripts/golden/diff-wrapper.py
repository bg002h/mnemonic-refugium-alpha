#!/usr/bin/env python3
# design/SPEC_mr_codec_api.md section 7 (the golden corpus, P1): installed by
# run.sh in place of the `mr` binary the tests run. Each `mr` run of a test is
# run twice, by the BASELINE binary (built from the base commit) and by the
# CANDIDATE (this checkout's), with the same argv, cwd, environment and stdin
# bytes; their exit codes, stdout, stderr and any `--heir-file` they write are
# compared, the comparison is logged, and the candidate's output is what the
# test sees. A run is not compared (it execs the candidate as it is, and is
# logged with the reason) when: stdin is not a pipe, a file or /dev/null, or
# stdout or stderr is not a pipe or a file (a terminal, /dev/full, a closed
# descriptor: the test is about that stream); its `--heir-file` exists and is
# not a readable regular file (a FIFO, a socket, a folder, /proc/self/fd/N: a
# second write would reach its reader twice, or the test is about the path);
# it is `--version` or `-V` (its line names the commit it was built from); or
# its test is one of conf.json's "not_compared_tests" (a test about how much
# of stdin `mr` reads, which a wrapper that reads it all cannot keep).
import hashlib
import json
import os
import stat
import subprocess
import sys

WORK = "@WORK@"
with open(os.path.join(WORK, "conf.json")) as f:
    CONF = json.load(f)
argv = sys.argv[1:]


def test_name():
    pid = os.getppid()
    for _ in range(16):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                args = [a.decode("utf-8", "replace") for a in f.read().split(b"\0") if a]
            with open(f"/proc/{pid}/stat") as f:
                stat = f.read()
        except OSError:
            return "?"
        if "--exact" in args:
            i = args.index("--exact")
            if i + 1 < len(args):
                return args[i + 1]
        pid = int(stat.rsplit(")", 1)[1].split()[1])
        if pid <= 1:
            return "?"
    return "?"


def log(rec):
    rec["test"] = test_name()
    rec["argv"] = argv
    rec["cwd"] = os.getcwd()
    body = json.dumps(rec, sort_keys=True)
    name = hashlib.sha256(f"{os.getpid()} {body}".encode()).hexdigest()[:24]
    with open(os.path.join(WORK, "log", name + ".json"), "w") as f:
        f.write(body)


def heir_path():
    for k, a in enumerate(argv):
        if a == "--heir-file" and k + 1 < len(argv):
            return argv[k + 1]
        if a.startswith("--heir-file="):
            return a[len("--heir-file="):]
    return None


def kind(fd):
    try:
        st = os.fstat(fd)
    except OSError:
        return "closed"
    if stat.S_ISFIFO(st.st_mode):
        return "pipe"
    if stat.S_ISREG(st.st_mode):
        return "file"
    if stat.S_ISCHR(st.st_mode) and os.path.samestat(st, os.stat("/dev/null")):
        return "null"
    return "other"


def not_compared(why):
    log({"kind": "not compared", "why": why})
    os.execv(CONF["candidate"], [sys.argv[0]] + argv)


heir = heir_path()
if test_name() in CONF.get("not_compared_tests", []):
    not_compared("listed test")
if kind(0) not in ("pipe", "file", "null") or kind(1) not in ("pipe", "file") or kind(2) not in ("pipe", "file"):
    not_compared(f"stdin {kind(0)}, stdout {kind(1)}, stderr {kind(2)}")
if "--version" in argv or "-V" in argv:
    not_compared("version stamp")
if heir is not None and (heir.startswith(("/proc/", "/dev/")) or (
        os.path.lexists(heir) and not (os.path.isfile(heir) and os.access(heir, os.R_OK)))):
    not_compared("heir file not a readable regular file")

stdin = sys.stdin.buffer.read()


def state(p):
    if p is None:
        return None
    try:
        with open(p, "rb") as f:
            return (f.read(), os.stat(p).st_mode)
    except FileNotFoundError:
        return "missing"


def restore(p, s):
    if p is None:
        return
    if s == "missing":
        if os.path.lexists(p):
            os.remove(p)
    elif isinstance(s, tuple):
        with open(p, "wb") as f:
            f.write(s[0])
        os.chmod(p, s[1])


def run(binary):
    p = subprocess.run([binary] + argv, input=stdin, capture_output=True)
    return p.returncode, p.stdout, p.stderr, state(heir)


before = state(heir)
base = run(CONF["baseline"])
if base[3] != before:
    restore(heir, before)
cand = run(CONF["candidate"])
same = base == cand
digest = lambda r: hashlib.sha256(repr(r).encode()).hexdigest()
rec = {"kind": "compared", "same": same, "code": cand[0], "digest": digest(cand)}
if not same:
    for tag, r in (("baseline", base), ("candidate", cand)):
        rec[tag] = {"code": r[0], "stdout": r[1].decode("utf-8", "replace"),
                    "stderr": r[2].decode("utf-8", "replace"), "heir": repr(r[3])[:2000]}
log(rec)
code, out, err = cand[0], cand[1], cand[2]
try:
    sys.stdout.buffer.write(out)
    sys.stdout.buffer.flush()
except BrokenPipeError:
    pass
try:
    sys.stderr.buffer.write(err)
    sys.stderr.buffer.flush()
except BrokenPipeError:
    pass
if code < 0:
    os.kill(os.getpid(), -code)
os._exit(code)
