#!/usr/bin/env python3
"""Heap residue check for mr-sitting (FOLLOWUPS w1t-s1..s7, w3-c1-heap-residue, mr211-tui-frame-plain-copies).

What it does
  For each scenario, mode and exit path it runs `mr-sitting practice <case>`
  under gdb (the practice values are published, signet), lets the sitting reach
  the first plate screen, ends it the chosen way, and at the `exit_group`
  syscall (after every destructor and every wipe) reads every writable mapping
  of the process into a dump (the main heap, the worker threads' arenas, the
  stacks). It then searches the dump for the secrets the sitting showed.

Scenarios (--scenario)
  prefill  every prompt is answered by Enter, so the practice pre-fills are
           taken (this runs the wallet check against the stored closing file,
           the closing run's code paths, and the pre-fill machinery).
  typed    the coin flips, the passphrase (twice), the plates password check
           words, the plate's 24 words and the plate passphrase are TYPED, with
           values of the script's own (never a practice value, never in a
           footer), and the wallet check is skipped: this measures the typed-
           answer paths (the input reader, the TUI's input field, the check
           comparisons). TUI mode clears the pre-fill with backspaces first.

Needles (searched in each dump)
  each pair of consecutive words of every seed table and of the plates
  password (space joined, or the table's padded row form `a   2 b`); each ms1
  string (unspaced, and any three consecutive 4-character groups); the plates
  password check answer; in the typed scenario the typed passphrase and the
  typed coin flips (the whole line and each 42-character piece); in the
  prefill scenario the practice coin flips (SHA-256 of the practice value of
  the seed's label, as practice.rs `values::coins`). The secrets are read from
  a first plain line-mode run (no gdb) of the same scenario, so the script
  needs no knowledge of the case's values. gdb rewrites PR_SET_DUMPABLE(4)
  into PR_GET_DUMPABLE(3) (the only change to the process; mlockall is kept)
  so the process can be read.

Exit paths (--exit)
  normal  the run to its end.
  signal  SIGTERM once the first plate screen is up (the watcher thread
          asks the session to stop, the session takes its own stop path, as
          for `stop`; only if it does not finish within 5 s does the
          watcher's stop_on_signal wipe the folder and `_exit(1)`).
  stop    the holder's own stop mid-sitting once the first plate screen is up:
          end of input in line mode, Ctrl-Q then y in the TUI. There is no
          other "emergency" exit in the binary; this is the one that ends a
          sitting with live secrets through the session's own wipe.

Usage
  python3 scripts/sitting-heap-residue.py --bin PATH_TO_MR_SITTING
      [--case one-seed] [--scenario prefill|typed|both]
      [--mode line|tui|both] [--exit normal|signal|stop|all]
      [--work /scratch/cache/sitting-heap-residue]
  Exit 0 = no secret found in any dump; 1 = at least one found (each hit
  kind is printed with a count); 2 = a run itself failed (no dump).

What it does NOT cover
  Only the process's writable mappings at exit_group: not CPU registers, the
  kernel's pty and pipe buffers, the terminal emulator, swap, a core file, or
  pages unmapped earlier (a munmap'd arena is not in the dump). Only practice
  cases (published values). A single word alone is not searched (the BIP-39
  list would hit it), only pairs. The practice passphrase is not a needle in
  the prefill scenario (the practice footers show it by design); typed
  passphrases are. SIGTERM stands for the signal exit (SIGINT and SIGHUP share
  its handler); SIGKILL, a panic and the allocation-failure `_exit` of the
  strict helper are not run. A match proves a copy at exit_group, not which
  code left it: the fix is found by reading the code the match names. A dump
  counts only when gdb wrote its `.done` marker after closing dump.bin; a dump
  without it (gdb killed or crashed mid-dump) reads as NO DUMP, never CLEAN. Needs
  gdb with Python and a tmpfs for XDG_RUNTIME_DIR (/dev/shm).
"""
import argparse
import fcntl
import hashlib
import os
import pty
import re
import select
import shutil
import signal
import struct
import subprocess
import sys
import termios
import time

ANSI = re.compile(rb"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b[()][A-B0-9]|\x1b[=>]")
MARKER = "Payload"  # the first plate screen (the seed's words are up)
TIMEOUT = 480
TYPED_PASS = "heapres typed passphrase"


def typed_flips(n=252):
    h = hashlib.sha256(b"sitting-heap-residue typed flips").digest()
    return "".join("H" if (h[k // 8] >> (7 - k % 8)) & 1 else "T" for k in range(n))


def parse_tables(text):
    """Numbered word tables in `text`: list of word lists."""
    groups, cur = [], []
    for line in text.splitlines():
        if re.fullmatch(r"(?:\s*\d{1,2} +[a-z]+)+\s*", line):
            for n, w in re.findall(r"(\d{1,2}) +([a-z]+)", line):
                if int(n) == 1 and cur:
                    groups.append(cur)
                    cur = []
                cur.append(w)
        elif cur:
            groups.append(cur)
            cur = []
    if cur:
        groups.append(cur)
    return groups


def parse_secrets(text):
    groups = parse_tables(text)
    seeds = [g for g in groups if len(g) in (12, 15, 18, 21, 24)]
    password = [g for g in groups if len(g) == 6]
    ms1, lines, i = [], text.splitlines(), 0
    while i < len(lines):
        if lines[i].startswith("ms10 ") or lines[i].startswith("ms1 "):
            s, j = lines[i], i + 1
            while j < len(lines) and lines[j] and re.fullmatch(r"[0-9a-z ]+", lines[j]):
                s += " " + lines[j]
                j += 1
            ms1.append(s)
            i = j
        else:
            i += 1
    return {
        "seeds": seeds,
        "password": password[:1],
        "ms1": ms1,
        "labels": ["key " + c for c in sorted(set(re.findall(r"^Seed ([A-P]) \(", text, re.M)))],
    }


def coin_chunks(labels, n=252):
    out = []
    for label in labels:
        h = hashlib.sha256(b"mr-sitting practice 1\0" + label.encode()).digest()
        s = "".join("H" if (h[k // 8] >> (7 - k % 8)) & 1 else "T" for k in range(n))
        out.append((label, s))
    return out


def needles(sec, scenario):
    r = []

    def pair_rx(a, b):
        return re.compile(re.escape(a.encode()) + rb"(?: +\d{1,2})? +" + re.escape(b.encode()))

    for si, words in enumerate(sec["seeds"]):
        for k in range(len(words) - 1):
            r.append(("seed-words", f"seed table {si + 1} words {k + 1}-{k + 2}", pair_rx(words[k], words[k + 1])))
    for words in sec["password"]:
        for k in range(len(words) - 1):
            r.append(("plates-password", f"words {k + 1}-{k + 2}", pair_rx(words[k], words[k + 1])))
        r.append(("plates-password", "check answer (words 1 and 5)", re.compile(re.escape((words[0] + " " + words[4]).encode()))))
    for s in sec["ms1"]:
        flat = s.replace(" ", "")
        r.append(("ms1", flat[:14] + "...", re.compile(re.escape(flat.encode()))))
        groups = s.split()
        for k in range(len(groups) - 2):
            g = " ".join(groups[k:k + 3])
            r.append(("ms1", g, re.compile(re.escape(g.encode()))))
    if scenario == "typed":
        r.append(("passphrase", TYPED_PASS, re.compile(re.escape(TYPED_PASS.encode()))))
        f = typed_flips()
        r.append(("coin-flips", "typed line", re.compile(re.escape(f.encode()))))
        for k in range(0, 252, 42):
            r.append(("coin-flips", f"typed flips {k}-{k + 42}", re.compile(re.escape(f[k:k + 42].encode()))))
    else:
        for label, s in coin_chunks(sec["labels"]):
            for k in range(0, 252, 42):
                r.append(("coin-flips", f"label {label!r} flips {k}-{k + 42}", re.compile(re.escape(s[k:k + 42].encode()))))
    return r


class Rule:
    def __init__(self, name, rx, produce):
        self.name, self.rx, self.produce = name, re.compile(rx), produce


def typed_rules(known):
    """The typed scenario's answers, in the order the prompts come."""

    def flips(ctx, m):
        return [typed_flips(), ""]

    def passphrase(ctx, m):
        return [TYPED_PASS]

    def pwcheck(ctx, m):
        a, b = int(m.group(1)), int(m.group(2))
        words = known.get("password") or (parse_secrets(ctx)["password"] or [[]])[0]
        return [words[a - 1] + " " + words[b - 1]]

    def platewords(ctx, m):
        words = known.get("seed") or (parse_secrets(ctx)["seeds"] or [[]])[-1]
        return [" ".join(words), ""]

    def skip(ctx, m):
        return ["skip"]

    return [
        Rule("coin flips", r"type your \d+ coin flips", flips),
        Rule("passphrase", r"passphrase\. Only .{0,80}? types it", passphrase),
        Rule("passphrase again", r"the same passphrase again", passphrase),
        Rule("password check", r"check: type word (\d+) and word (\d+) of the plates password", pwcheck),
        Rule("plate words", r"check seed [A-P]'s plate", platewords),
        Rule("plate passphrase", r"its passphrase, as .{0,40}? types it to sign", passphrase),
        Rule("wallet check", r"wallet check, before any deposit", skip),
    ]


GDB = """set pagination off
set confirm off
handle SIGTERM SIGHUP SIGINT SIGWINCH SIGPIPE nostop noprint pass
catch syscall prctl
catch syscall exit_group
{tty}
python
import gdb
gdb.execute({run!r})
first = True
while True:
    nr = int(gdb.parse_and_eval('$orig_rax'))
    if first:
        open({pidfile!r}, 'w').write(str(gdb.selected_inferior().pid))
        first = False
    if nr == 157:
        if int(gdb.parse_and_eval('$rdi')) == 4:
            gdb.execute('set $rdi = 3')
        gdb.execute('continue')
        continue
    if nr == 231:
        break
    gdb.execute('continue')
inf = gdb.selected_inferior()
code = int(gdb.parse_and_eval('$rdi'))
open({codefile!r}, 'w').write(str(code))
maps = open('/proc/%d/maps' % inf.pid).read().splitlines()
out = open({dump!r}, 'wb')
for m in maps:
    a, perm = m.split()[0], m.split()[1]
    if 'w' not in perm:
        continue
    lo, hi = [int(x, 16) for x in a.split('-')]
    for p in range(lo, hi, 4096):
        try:
            out.write(bytes(inf.read_memory(p, 4096)))
        except Exception:
            out.write(b'\\0' * 4096)
out.close()
open({donefile!r}, 'w').write('ok')
end
kill
quit
"""


def clean(b):
    return ANSI.sub(b"", b).decode("utf-8", "replace")


def drive(mode, how, feed, read_new, pidfn, rules):
    """The answer loop: after 0.3 s of no new output, answer the next rule
    whose prompt is in the output since the last answer, else press Enter.
    `feed(text)` sends a typed line (`<STOP>` and `<CLEAR>` are commands);
    `read_new()` is all output so far (None when the process is over).
    Returns whether the exit action (for signal and stop) was taken."""
    start = time.time()
    last = time.time()
    seen_len = 0
    mark = 0
    acted = False
    rules = list(rules)
    while time.time() - start < TIMEOUT:
        time.sleep(0.15)
        raw = read_new()
        if raw is None:
            return acted
        if len(raw) != seen_len:
            seen_len = len(raw)
            last = time.time()
        pid = pidfn()
        if pid is None:
            continue
        text = clean(raw)
        if how != "normal" and not acted and MARKER in text:
            time.sleep(0.5)
            acted = True
            if how == "signal":
                os.kill(pid, signal.SIGTERM)
            else:
                feed("<STOP>")
            return acted
        if time.time() - last < 0.3:
            continue
        sent = False
        if rules:
            m = rules[0].rx.search(text[mark:])
            if m:
                rule = rules.pop(0)
                for line in rule.produce(text, m):
                    if mode == "tui" and line:
                        feed("<CLEAR>")
                    feed(line)
                    time.sleep(0.1)
                sent = True
        if not sent:
            feed("")
        # The mark is the output as it stood when the answer was chosen: a
        # prompt printed while the answer went in is still to be answered.
        mark = len(text)
        last = time.time()
    return acted


def plain_run(binary, case, scenario, work):
    """The first run: line mode, no gdb. Returns the stderr text."""
    d = os.path.join(work, f"secrets-{scenario}")
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(os.path.join(d, "out"))
    rt = "/dev/shm/sitres-%d-secrets-%s" % (os.getpid(), scenario)
    shutil.rmtree(rt, ignore_errors=True)
    os.makedirs(rt, mode=0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    errfile = os.path.join(d, "err.txt")
    p = subprocess.Popen(
        [binary, "practice", case, "--dir", os.path.join(d, "out")],
        stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=open(errfile, "wb"), env=env,
    )
    fd = p.stdin.fileno()

    def feed(t):
        try:
            os.write(fd, (t + "\n").encode())
        except OSError:
            pass

    def read_new():
        if p.poll() is not None:
            return None
        try:
            return open(errfile, "rb").read()
        except FileNotFoundError:
            return b""

    rules = typed_rules({}) if scenario == "typed" else []
    drive("line", "normal", feed, read_new, lambda: p.pid, rules)
    try:
        p.wait(timeout=20)
    except subprocess.TimeoutExpired:
        p.kill()
    shutil.rmtree(rt, ignore_errors=True)
    return open(errfile, "rb").read().decode("utf-8", "replace")


def run_one(binary, case, scenario, mode, how, work, known):
    tag = f"{scenario}-{mode}-{how}"
    d = os.path.join(work, tag)
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(os.path.join(d, "out"))
    rt = "/dev/shm/sitres-%d-%s" % (os.getpid(), tag)
    shutil.rmtree(rt, ignore_errors=True)
    os.makedirs(rt, mode=0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, TERM="xterm-256color")
    pidfile, codefile, dump = (os.path.join(d, n) for n in ("pid", "code", "dump.bin"))
    errfile = os.path.join(d, "err.txt")
    fifo = os.path.join(d, "stdin.fifo")
    outdir = os.path.join(d, "out")
    master = None
    if mode == "tui":
        master, slave = pty.openpty()
        fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        tty = "set inferior-tty " + os.ttyname(slave)
        run_py = f"run practice {case} --dir {outdir}"
        fdw = master
    else:
        os.mkfifo(fifo)
        tty = ""
        run_py = f"run practice {case} --dir {outdir} < {fifo} 2> {errfile}"
        fdw = os.open(fifo, os.O_RDWR | os.O_NONBLOCK)
    cmds = os.path.join(d, "gdbcmds")
    open(cmds, "w").write(GDB.format(tty=tty, run=run_py, pidfile=pidfile, codefile=codefile, dump=dump, donefile=dump + '.done'))
    gdb = subprocess.Popen(
        ["gdb", "-q", "-nx", "--batch", "-x", cmds, binary],
        stdout=open(os.path.join(d, "gdb.log"), "wb"), stderr=subprocess.STDOUT, env=env, stdin=subprocess.DEVNULL,
    )
    buf = {"tui": b""}
    state = {"fd": fdw}

    def feed(t):
        if state["fd"] is None:
            return
        try:
            if t == "<STOP>":
                if mode == "tui":
                    os.write(master, b"\x11")
                    time.sleep(0.5)
                    os.write(master, b"y")
                else:
                    os.close(state["fd"])
                    state["fd"] = None
            elif t == "<CLEAR>":
                os.write(master, b"\x7f" * 400)
            elif mode == "tui":
                os.write(master, t.encode() + b"\r")
            else:
                os.write(state["fd"], (t + "\n").encode())
        except OSError:
            pass

    def read_new():
        if gdb.poll() is not None:
            return None
        if mode == "tui":
            r, _, _ = select.select([master], [], [], 0)
            while r:
                try:
                    b = os.read(master, 65536)
                except OSError:
                    break
                if not b:
                    break
                buf["tui"] += b
                r, _, _ = select.select([master], [], [], 0)
            return buf["tui"]
        try:
            return open(errfile, "rb").read()
        except FileNotFoundError:
            return b""

    def pidfn():
        if os.path.exists(pidfile):
            try:
                return int(open(pidfile).read())
            except ValueError:
                return None
        return None

    rules = typed_rules(known) if scenario == "typed" else []
    acted = drive(mode, how, feed, read_new, pidfn, rules)
    if mode == "tui":
        open(os.path.join(d, "tui.txt"), "w").write(clean(buf["tui"]))
    t0 = time.time()
    while gdb.poll() is None and time.time() - t0 < 120:
        read_new()
        time.sleep(0.2)
    if gdb.poll() is None:
        gdb.kill()
    gdb.wait()
    shutil.rmtree(rt, ignore_errors=True)
    code = open(codefile).read() if os.path.exists(codefile) else "?"
    return d, dump, code, acted or how == "normal"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--case", default="one-seed")
    ap.add_argument("--scenario", default="both", choices=["prefill", "typed", "both"])
    ap.add_argument("--mode", default="both", choices=["line", "tui", "both"])
    ap.add_argument("--exit", default="all", choices=["normal", "signal", "stop", "all"])
    ap.add_argument("--work", default="/scratch/cache/sitting-heap-residue")
    a = ap.parse_args()
    binary = os.path.abspath(a.bin)
    if a.work.startswith("/tmp"):
        print("work dir must not be under /tmp", file=sys.stderr)
        return 2
    os.makedirs(a.work, exist_ok=True)
    scenarios = ["prefill", "typed"] if a.scenario == "both" else [a.scenario]
    modes = ["line", "tui"] if a.mode == "both" else [a.mode]
    hows = ["normal", "signal", "stop"] if a.exit == "all" else [a.exit]
    bad = broken = 0
    for scenario in scenarios:
        sec = parse_secrets(plain_run(binary, a.case, scenario, a.work))
        nl = needles(sec, scenario)
        print(
            "[%s] secrets read from the plain run: %d seed tables (%s words), %d plates password, %d ms1; %d needles"
            % (scenario, len(sec["seeds"]), "/".join(str(len(s)) for s in sec["seeds"]), len(sec["password"]), len(sec["ms1"]), len(nl))
        )
        if not sec["seeds"] or not sec["password"]:
            print("no seed table or plates password in the plain run: cannot search", file=sys.stderr)
            return 2
        known = {"password": sec["password"][0], "seed": sec["seeds"][-1]}
        for mode in modes:
            for how in hows:
                d, dump, code, acted = run_one(binary, a.case, scenario, mode, how, a.work, known)
                if not os.path.exists(dump + '.done') or not acted:
                    print(f"[{scenario}] {mode:4} {how:6}: NO DUMP (exit code {code}, acted {acted}); see {d}/gdb.log")
                    broken += 1
                    continue
                data = open(dump, "rb").read()
                hits = {}
                for kind, label, rx in nl:
                    n = len(rx.findall(data))
                    if n:
                        hits.setdefault(kind, []).append((label, n))
                total = sum(n for v in hits.values() for _, n in v)
                print(f"[{scenario}] {mode:4} {how:6}: {'CLEAN' if not hits else 'FOUND'} (exit code {code}, dump {len(data)} bytes, {total} hits)")
                for kind, v in sorted(hits.items()):
                    print(f"      {kind}: {len(v)} distinct, {sum(n for _, n in v)} hits; e.g. {v[0][0]} x{v[0][1]}")
                bad += bool(hits)
    if broken:
        return 2
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
