#!/usr/bin/env bash
# scripts/w14s3-spec-gate.sh -- the gate of design/SPEC_w14_stage3_root.md
# (W-14 stage 3: root plates name letters).
#
# What it does:
#   1. Cites. Every `FILE@COMMIT:Lnnnn` or `FILE@COMMIT:Lnnnn-mmmm` in the
#      spec must resolve: FILE exists at COMMIT and has those lines. FILE
#      under docs/manual/ is read from the toolkit repo ($TOOLKIT), every
#      other FILE from this repo. A cite followed (after an optional closing
#      backtick and one space) by a double-quoted text is a quoted cite: the
#      text, whitespace collapsed and with `\"` read as `"`, must occur in
#      the cited lines joined by spaces, whitespace collapsed.
#   2. Printed commands. Every backticked `mr …` command in spec section 3
#      (the exact texts) must be a first-column entry of the section 10
#      table, and every `row <name>` that table names must be a row of
#      section 9.
#   3. Rows. Builds the signet sitting in $SCRATCH (roots from fixed
#      sha256-derived coin flips, children, keys, cards; signet test seeds
#      only), then runs each section-9 row's `cmd:` with its `stdin:` against
#      $MR (no shell) and checks `exit:`, `<stream>-has:` (a whole line,
#      exact), `<stream>-lacks-part:` (no line holds the text) and
#      `<stream>-re:` (some whole line matches the regex). A check prefixed
#      `today-` holds only in the default mode, `built-` only with --built.
#      A check's text may name a child fixture (`R1D`); it is replaced by
#      that child's words.
#
# Modes:
#   (default)   today, on master's mr: rows marked `today: run` run; their
#               unprefixed and `today-` checks must PASS and each of their
#               `built-` checks must FAIL (the build-owed text is absent
#               today). Rows marked `today: build-owed` are listed NOT RUN.
#               Exit 0 iff every expectation holds.
#   --built     after the stage-3 build: every row runs and every unprefixed
#               and `built-` check must PASS. Run on master's mr it is RED.
#   --self-test plants a wrong line into a copy of the spec's first row and
#               a wrong cite, and checks the default mode then fails; exit 0
#               iff both plants are caught.
#
# What it does NOT cover: the Rust test rows of section 8 (their texts are
# run by the build's tests); the GUI; the toolkit manual's final text after
# the lockstep PR (section 11 gives it; `manual-mr` CI lints it then); the
# procedure pages (`mr procedure …`) except through the commands they print;
# a later card (successor or addendum: Fold J is held, so no row builds
# one); the commands section 10 marks NOT RUN, each with its reason; any
# behaviour beyond section 12's rulings that no row exercises.
#
# Env: MR (default ./target/debug/mr, built at this tree's HEAD), TOOLKIT
# (default /scratch/code/shibboleth/mnemonic-toolkit), SCRATCH (default
# /scratch/cache/w14s3-gate-scratch; never under /tmp), MNEMONIC (default
# `mnemonic` on PATH: the toolkit CLI, for xpubs), SPEC (default
# design/SPEC_w14_stage3_root.md).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
export MR="${MR:-$PWD/target/debug/mr}"
export TOOLKIT="${TOOLKIT:-/scratch/code/shibboleth/mnemonic-toolkit}"
export SCRATCH="${SCRATCH:-/scratch/cache/w14s3-gate-scratch}"
export MNEMONIC="${MNEMONIC:-mnemonic}"
export SPEC="${SPEC:-design/SPEC_w14_stage3_root.md}"
case "$SCRATCH" in /tmp/*) echo "gate: SCRATCH must not be under /tmp" >&2; exit 2;; esac
[ -x "$MR" ] || { echo "gate: no mr binary at $MR" >&2; exit 2; }
exec python3 -I - "$@" <<'PY'
import hashlib, os, re, subprocess, sys

MR, TOOLKIT, SCRATCH = os.environ["MR"], os.environ["TOOLKIT"], os.environ["SCRATCH"]
MNEMONIC, SPEC = os.environ["MNEMONIC"], os.environ["SPEC"]
args = sys.argv[1:]
mode = "built" if "--built" in args else "today"
self_test = "--self-test" in args

def sections(text):
    out, cur = {}, None
    for line in text.split("\n"):
        m = re.match(r"^## (\d+)\. ", line)
        if m:
            cur = int(m.group(1)); out[cur] = []
        elif line.startswith("## "):
            cur = None
        if cur is not None:
            out[cur].append(line)
    return {k: "\n".join(v) for k, v in out.items()}

def norm(s):
    return " ".join(s.split())

CITE = re.compile(r"([A-Za-z0-9_./-]+\.[A-Za-z0-9]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?`?(?: \"((?:[^\"\\]|\\.)*)\")?")
_cache = {}
def show(commit, path):
    repo = TOOLKIT if path.startswith("docs/manual/") else "."
    key = (repo, commit, path)
    if key not in _cache:
        p = subprocess.run(["git", "-C", repo, "show", f"{commit}:{path}"], capture_output=True, text=True)
        _cache[key] = p.stdout.split("\n") if p.returncode == 0 else None
    return _cache[key]

def check_cites(text):
    bad, n, q = [], 0, 0
    for m in CITE.finditer(text):
        path, commit, a, b, quote = m.group(1), m.group(2), int(m.group(3)), m.group(4), m.group(5)
        b = int(b) if b else a
        n += 1
        lines = show(commit, path)
        if lines is None:
            bad.append(f"cite {m.group(0)[:80]}: {path} not at {commit}"); continue
        if not (1 <= a <= b <= len(lines)):
            bad.append(f"cite {path}@{commit}:L{a}-{b}: file has {len(lines)} lines"); continue
        if quote is not None:
            q += 1
            want = norm(quote.replace('\\"', '"'))
            have = norm(" ".join(lines[a - 1:b]))
            if want not in have:
                bad.append(f"quoted cite {path}@{commit}:L{a}-{b}: text not found: {want[:90]}")
    return n, q, bad

def check_printed(secs):
    bad = []
    table = secs.get(10, "")
    listed = set()
    rows_named = []
    for line in table.split("\n"):
        if line.startswith("| `mr "):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            listed.add(cells[0].strip("`"))
            m = re.match(r"row (\S+)", cells[-1])
            if m:
                rows_named.append(m.group(1).strip("`"))
    printed = set(re.findall(r"`(mr [^`]+)`", secs.get(3, "")))
    for c in sorted(printed - listed):
        bad.append(f"printed command not in the section 10 table: {c}")
    return listed, rows_named, bad

def parse_rows(sec):
    rows = []
    for block in re.findall(r"```text\n(.*?)```", sec, re.S):
        lines = block.rstrip("\n").split("\n")
        if not lines or not lines[0].startswith("row: "):
            continue
        r = {"name": lines[0][5:].strip(), "checks": []}
        for l in lines[1:]:
            k, _, v = l.partition(": ")
            if k in ("today", "cmd", "stdin", "note"):
                r[k] = v
            elif re.match(r"^(today-|built-)?(exit|stdout-has|stderr-has|stdout-lacks-part|stderr-lacks-part|stdout-re|stderr-re)$", k):
                r["checks"].append((k, v))
            elif l.strip():
                raise SystemExit(f"gate: row {r['name']}: unknown line {l!r}")
        rows.append(r)
    return rows

# ---- the signet sitting -------------------------------------------------
def flips(k):
    bits = ""
    j = 0
    while len(bits) < 237:
        h = hashlib.sha256(f"w14s3 spec gate signet root {k}".encode() + bytes([j])).digest()
        bits += "".join(f"{x:08b}" for x in h); j += 1
    return " ".join("H" if c == "1" else "T" for c in bits[:237])

def run(argv, stdin=""):
    p = subprocess.run(argv, input=stdin, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr

FX = {}
def words_lines(err):
    return [l for l in err.split("\n") if len(l.split()) == 24 and all(w.isalpha() for w in l.split())]

def make_root(name, k, letters):
    rc, out, err = run([MR, "root", "--network", "signet", "--letters", letters, "--from", "coins"], flips(k) + "\n\n\n\n")
    w = words_lines(err)
    if rc != 0 or len(w) != 1:
        return f"fixture {name}: mr root --letters {letters} exit {rc}: {err.strip().splitlines()[-1:]}"
    FX[name] = w[0]
    FX["FLIPS" + name[4:]] = flips(k)

def make_children(prefix, root, letters):
    rc, out, err = run([MR, "child", "--network", "signet", "--letters", letters], FX[root] + "\n\n\n\n")
    w = words_lines(err)
    ls = letters.split(",")
    if rc != 0 or len(w) != len(ls):
        return f"fixture {prefix}: mr child exit {rc}"
    for l, x in zip(ls, w):
        FX[f"{prefix}{l}"] = x

def key(words, seat):
    rc, out, err = run([MNEMONIC, "convert", "--from", "phrase=-", "--to", "xpub,fingerprint",
                        "--network", "signet", "--path", f"m/270028'/1'/{seat}'"], words + "\n")
    if rc != 0:
        raise SystemExit(f"gate: mnemonic convert failed: {err.strip()}")
    xpub = fp = None
    for l in out.split("\n"):
        if l.startswith("xpub: "):
            xpub = l[6:].strip()
        elif l.startswith("fingerprint: "):
            fp = l[13:].strip()
    if not (xpub and fp):
        raise SystemExit(f"gate: cannot read mnemonic convert output: {out!r}")
    return f"[{fp}/270028'/1'/{seat}']{xpub}"

def create(name, template, keys, roles, seat_map, root_stdin, extra=()):
    argv = [MR, "create", template, "--network", "signet", "--height", "1000000", "--time", "1900000000",
            "--root", "-", "--root-first-card"]
    for i, k in enumerate(keys):
        argv += ["--keys", f"@{i}={k}"]
    for r in roles:
        argv += ["--role", r]
    argv += ["--seat-map", seat_map, "--preset", "none", "--no-other-cards-on-these-paths", *extra]
    rc, out, err = run(argv, root_stdin)
    if rc != 0:
        return f"fixture {name}: mr create exit {rc}: {err.strip().splitlines()[-1:]}"
    card = [l.strip() for l in out.split("\n") if l.startswith("  mr1")]
    if not card:
        return f"fixture {name}: no card strings"
    FX[name] = " ".join(card)

J1 = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))"
J2 = "wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older(52560))))"
INDEPENDENT_C = "cactus " * 23 + "bitter"   # signet test seed, letter C

def sitting():
    """Fixtures runnable on master, then (mode built) the build-owed ones.
    Returns the names that could not be made."""
    os.makedirs(SCRATCH, exist_ok=True)
    missing = []
    def step(name, f):
        e = f()
        if e:
            missing.append(name)
    step("ROOT1", lambda: make_root("ROOT1", 1, "B,D"))
    step("ROOT2", lambda: make_root("ROOT2", 2, "B,D"))
    step("ROOT3", lambda: make_root("ROOT3", 3, "B,D,E"))
    step("ROOT4", lambda: make_root("ROOT4", 4, "E"))
    step("ROOT1kids", lambda: make_children("R1", "ROOT1", "B,D"))
    step("ROOT2kids", lambda: make_children("R2", "ROOT2", "B,D"))
    step("ROOT3kids", lambda: make_children("R3", "ROOT3", "B,D"))
    rs = lambda r: FX[r] + "\n\n\n\n"
    if "ROOT1kids" not in missing:
        FX["KEYS1"] = [key(FX["R1B"], 0), key(FX["R1D"], 1)]
        step("CARD1", lambda: create("CARD1", J1, FX["KEYS1"], ["alice=creator:B,D", "bob=heir:D"], "B,D", rs("ROOT1")))
        FX["KEYS2"] = [key(FX["R1B"], 0), key(INDEPENDENT_C, 1), key(FX["R1D"], 2)]
        step("CARD2", lambda: create("CARD2", J2, FX["KEYS2"], ["alice=creator:B,C,D", "bob=heir:D"], "B,C,D", rs("ROOT1")))
    if "ROOT3kids" not in missing:
        FX["KEYS3"] = [key(FX["R3B"], 0), key(FX["R3D"], 1)]
    if "ROOT2kids" not in missing:
        FX["KEYS4"] = [key(FX["R2B"], 0), key(FX["R2D"], 1)]
    if mode == "built":
        step("ROOT5", lambda: make_root("ROOT5", 5, "none"))
        step("ROOT1C", lambda: make_children("R1", "ROOT1", "C"))
        if "ROOT1C" not in missing:
            FX["KEYS5"] = [key(FX["R1B"], 0), key(FX["R1C"], 1), key(FX["R1D"], 2)]
            step("CARD5", lambda: create("CARD5", J2, FX["KEYS5"], ["alice=creator:B,D", "bob=heir:C"], "B,C,D", rs("ROOT1")))
    return missing

def expand_cmd(cmd):
    out = []
    for w in cmd.split():
        if w in FX and isinstance(FX[w], str) and w.startswith("CARD"):
            out += FX[w].split()
        elif w.startswith("@") and "=" in w and w.split("=", 1)[1].startswith("KEYS"):
            seat, ref = w.split("=", 1)
            name, i = ref.split(".")
            out.append(f"{seat}={FX[name][int(i)]}")
        elif w == "{empty}":
            out.append("")
        else:
            w = re.sub(r"\b(R\d[B-P])\b", lambda m: FX.get(m.group(1), m.group(1)), w)
            out.append(w.replace("{sp}", " "))
    if out[0] != "mr":
        raise SystemExit(f"gate: cmd does not start with mr: {cmd}")
    return [MR] + out[1:]

def expand_stdin(s):
    def sub(m):
        t = m.group(0)
        return FX[t] if t in FX else t
    s = re.sub(r"\b(ROOT\d|FLIPS\d|R\d[B-P])\b", sub, s)
    return s.replace("{nl}", "\n")

def needs(r):
    return set(re.findall(r"\b(ROOT\d|FLIPS\d|R\d[B-P]|CARD\d|KEYS\d)\b", r.get("cmd", "") + " " + r.get("stdin", "")))

def check(r, rc, out, err, phase):
    """phase: 'today' or 'built'. Returns (fails_of_base, fails_of_owed, passes_of_owed)."""
    base_fail, owed = [], []
    streams = {"stdout": out.split("\n"), "stderr": err.split("\n")}
    for k, v in r["checks"]:
        pre = ""
        if k.startswith("today-"):
            pre, k = "today", k[6:]
        elif k.startswith("built-"):
            pre, k = "built", k[6:]
        if pre and pre != phase and not (phase == "today" and pre == "built"):
            continue
        if k != "exit":
            v = re.sub(r"\b(R\d[B-P])\b", lambda m: FX.get(m.group(1), m.group(1)), v)
        if k == "exit":
            ok = str(rc) == v.strip()
        else:
            s, kind = k.split("-", 1)
            lines = streams[s]
            if kind == "has":
                ok = v in lines
            elif kind == "lacks-part":
                ok = not any(v in l for l in lines)
            else:
                ok = any(re.fullmatch(v, l) for l in lines)
        if phase == "today" and pre == "built":
            owed.append((k, v, ok))
        elif not ok:
            base_fail.append(f"{k}: {v[:110]}" + (f" (got {rc})" if k == "exit" else ""))
    return base_fail, owed

def main(spec_text):
    secs = sections(spec_text)
    bad = []
    n, q, cb = check_cites(spec_text)
    bad += cb
    print(f"cites: {n} resolved-or-checked, {q} quoted, {len(cb)} bad")
    listed, rows_named, pb = check_printed(secs)
    rows = parse_rows(secs.get(9, ""))
    names = {r["name"] for r in rows}
    for x in rows_named:
        if x not in names:
            pb.append(f"section 10 names row {x}, which section 9 lacks")
    bad += pb
    print(f"printed commands: {len(listed)} listed; {len(pb)} bad")
    missing = sitting()
    if missing:
        print("fixtures not made: " + ", ".join(missing))
    ran = notrun = 0
    for r in rows:
        if mode == "today" and r.get("today") != "run":
            notrun += 1
            print(f"NOT RUN (build-owed): {r['name']}")
            continue
        lack = [x for x in needs(r) if x not in FX]
        if lack:
            bad.append(f"{r['name']}: fixtures missing: {', '.join(sorted(lack))}")
            continue
        argv = expand_cmd(r["cmd"])
        rc, out, err = run(argv, expand_stdin(r.get("stdin", "")))
        ran += 1
        if os.environ.get("GATE_DUMP"):
            with open(os.path.join(SCRATCH, f"dump-{r['name']}.txt"), "w") as f:
                f.write(f"exit {rc}\n--- stdout\n{out}\n--- stderr\n{err}\n")
        base_fail, owed = check(r, rc, out, err, mode)
        for f in base_fail:
            bad.append(f"{r['name']}: {f}")
        for k, v, ok in owed:
            if ok:
                bad.append(f"{r['name']}: build-owed check already holds today: {k}: {v[:90]}")
        status = "FAIL" if base_fail or any(ok for _, _, ok in owed) else "ok"
        print(f"{status:4} {r['name']} (exit {rc}; {len(owed)} build-owed checks absent today)" if mode == "today" else f"{status:4} {r['name']} (exit {rc})")
    print(f"mode {mode}: {ran} rows run, {notrun} NOT RUN (build-owed), {len(bad)} not as expected")
    for b in bad:
        print("  " + b)
    return 0 if not bad else 1

spec_text = open(SPEC, encoding="utf-8").read()
if self_test:
    caught = 0
    planted = re.sub(r"(```text\nrow: [^\n]+\n(?:[^\n]*\n)*?)(stdout-has: )", r"\1\2PLANTED LINE\n\2", spec_text, count=1)
    print("plant 1 (a wrong expected line):"); caught += main(planted) != 0
    planted = spec_text.replace("@e329ab29:L", "@e329ab29:L99999", 1)
    print("plant 2 (a wrong cite):"); caught += main(planted) != 0
    print(f"self-test: {caught} of 2 plants caught")
    sys.exit(0 if caught == 2 else 1)
sys.exit(main(spec_text))
PY
