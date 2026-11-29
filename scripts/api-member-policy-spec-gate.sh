#!/usr/bin/env bash
# scripts/api-member-policy-spec-gate.sh -- checks what design/SPEC_mr_codec_api.md
# section 3.12 (`api::member_policy`) states about the code at its base, and
# runs what it says `mr` prints, against `mr` built from this checkout.
#
# What it does: reads section 3.12 (from its "### 3.12 " heading to the next
# "## " or "### " heading) and checks, printing one PASS/FAIL line each:
#   fixtures   every fenced `fixture-arg: NAME = V` (NAME -> one argument V)
#              and `fixture-stdin: NAME = V` (NAME -> stdin, `|` a newline)
#              parses;
#   cmd rows   every fenced `row:` block: its `cmd: mr …` words, each fixture
#              name replaced, run with no shell and the `stdin:` fixture (or
#              empty stdin); `exit: N` is the exit code; `stdout-has:` /
#              `stderr-has:` is a whole line of that stream (exact);
#              `stderr-is:` lines are the whole of stderr, in order;
#              `stderr-starts:` begins stderr's one line that begins `mr: `; `stdout-is-empty`
#              means no byte on stdout. The seeds prompt line is dropped from
#              stderr first, as crates/mr-cli/tests/seeds_stdin/mod.rs does;
#   value      every `value: V1.…` line equals the text after
#              `policy template: ` / `policy key @i: ` on row cli_value's
#              stdout;
#   quotes     every fenced `quote: PATH:LINE = TEXT`: TEXT is in that line of
#              that file at the base commit (BASE, below);
#   exists     every `exists: PATH :: REGEX`: some line of PATH at BASE
#              matches REGEX; every `absent: PATH :: REGEX`: none does (or
#              PATH does not exist at BASE);
#   fields     the `fields: S - a b = f1 f2 …` line: the `pub` fields of
#              struct S in crates/mr-cli/src/member.rs at BASE, less a b, are
#              f1 f2 … in that order;
#   cites      every `crates/…`, `scripts/…` or `design/…` path with `:N` or
#              `:N-M` in the section names a file with at least that many
#              lines at BASE;
#   bip        every `bip-quote: N = TEXT`: TEXT is in line N of the BIP 388
#              text at $BIP388 (default
#              /scratch/cache/spec-mpol-ext/bip-0388.mediawiki, bitcoin/bips
#              master cfff9719); with no such file each is SKIP (not a
#              failure), and the count line says how many were skipped.
#
# BASE is the section's "Base `origin/master` at **`<sha>`**" commit.
#
# Modes:
#   (default)    all checks; exit 0 iff every check passes.
#   --self-test  plants, each into a copy of the section, and requires the
#                default checks to fail on each: a row's exit code changed;
#                a `stderr-is` line changed; a value's text changed; a quote's
#                text changed; a cite past its file's end; an `exists` regex
#                renamed; a field dropped from the `fields` line; a
#                `bip-quote` text changed (only when $BIP388 exists). Exit 0
#                iff every plant is caught.
#
# What it does NOT cover: the call itself (it does not exist before the
# build; its rows are the build's RED/GREEN, and the equivalence is checked
# here only on `mr`'s side); the shape-1 row (`fi4_shapes.rs`'s card is
# minted at test time from seeds the gate does not hold); the move's rules
# (that the moved text changes only as listed); the TRACE rows' text; that a
# quote's line is the one the prose means (only that the text is on it); a
# cite's content (only that the line exists); stdout/stderr bytes beyond the
# lines checked; the toolkit manual and the rest of CI.
#
# It builds `mr` (`cargo build --locked -p mr-cli`, this checkout's target/)
# unless MR names a binary.
#
# usage: bash scripts/api-member-policy-spec-gate.sh [--self-test] [SPEC]
set -euo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
mode=check
if [ "${1:-}" = --self-test ]; then mode=self; shift; fi
spec=${1:-$root/design/SPEC_mr_codec_api.md}
export PATH="$HOME/.cargo/bin:$PATH"
if [ -z "${MR:-}" ]; then
  (cd "$root" && cargo build --locked -q -p mr-cli)
  MR=$root/target/debug/mr
fi
[ -x "$MR" ] || { echo "gate: no mr binary at $MR"; exit 2; }
bip=${BIP388:-/scratch/cache/spec-mpol-ext/bip-0388.mediawiki}
mkdir -p "$root/target"
script=$(mktemp -d "$root/target/api-member-policy-gate.XXXXXX")
trap 'rm -rf "$script"' EXIT
cat > "$script/gate.py" <<'PY'
import concurrent.futures as cf
import os
import re
import subprocess
import sys

mode, spec, mr, root, bip = sys.argv[1:6]
PROMPT = ("seeds: type each seed's words or its ms1 plate, one seed per line, "
          "seed 1 first, then an empty line to end: \n")


def section_of(text):
    lines = text.split("\n")
    start = next(i for i, l in enumerate(lines) if l.startswith("### 3.12 "))
    end = next(
        (i for i in range(start + 1, len(lines))
         if lines[i].startswith("## ") or lines[i].startswith("### ")),
        len(lines),
    )
    return "\n".join(lines[start:end])


def fenced(sec):
    out, cur, inside = [], [], False
    for l in sec.split("\n"):
        if l.startswith("```"):
            if inside:
                out.append(cur)
                cur = []
            inside = not inside
            continue
        if inside:
            cur.append(l)
    return out


def at_base(base, path):
    p = subprocess.run(["git", "-C", root, "show", f"{base}:{path}"],
                       capture_output=True, text=True)
    return p.stdout.split("\n") if p.returncode == 0 else None


def parse(sec):
    fx, stdin, rows, quotes, exists, values, bipq, fields = {}, {}, [], [], [], [], [], None
    row = None
    for block in fenced(sec):
        for l in block:
            if l.startswith("fixture-arg: "):
                name, value = l[13:].split(" = ", 1)
                fx[name] = value
            elif l.startswith("fixture-stdin: "):
                name, value = l[15:].split(" = ", 1)
                stdin[name] = value.replace("|", "\n") + "\n"
            elif l.startswith("row: "):
                row = {"name": l[5:], "checks": [], "stdin": None}
                rows.append(row)
            elif l.startswith("cmd: "):
                row["cmd"] = l[5:].split()
            elif l.startswith("stdin: "):
                row["stdin"] = l[7:].strip()
            elif l.startswith("exit: "):
                row["exit"] = int(l[6:])
            elif l == "stdout-is-empty":
                row["checks"].append(("stdout-is-empty", ""))
            elif l.split(": ", 1)[0] in ("stdout-has", "stderr-has", "stderr-is", "stderr-starts"):
                k, v = l.split(": ", 1)
                row["checks"].append((k, v))
            elif l.startswith("quote: "):
                loc, t = l[7:].split(" = ", 1)
                quotes.append((loc, t))
            elif l.startswith("exists: ") or l.startswith("absent: "):
                kind, rest = l.split(": ", 1)
                path, rx = rest.split(" :: ", 1)
                exists.append((kind, path, rx))
            elif l.startswith("value: "):
                k, v = l[7:].split(" = ", 1)
                values.append((k, v))
            elif l.startswith("bip-quote: "):
                n, t = l[11:].split(" = ", 1)
                bipq.append((int(n), t))
            elif l.startswith("fields: "):
                fields = l[8:]
    return fx, stdin, rows, quotes, exists, values, bipq, fields


def run(argv, stdin_text):
    p = subprocess.run([mr] + argv, input=stdin_text or "", capture_output=True, text=True)
    err = p.stderr.replace(PROMPT, "", 1)
    return p.returncode, p.stdout, err


def lines(s):
    return s[:-1].split("\n") if s.endswith("\n") else (s.split("\n") if s else [])


def checks(text):
    sec = section_of(text)
    res = []
    m = re.search(r"Base `origin/master` at\s+\*\*`([0-9a-f]{7,40})`\*\*", sec)
    if not m:
        return [("base sha", False, "no Base line")]
    base = m.group(1)
    res.append(("base sha", True, base))
    try:
        fx, stdin, rows, quotes, exists, values, bipq, fields = parse(sec)
        res.append(("fixtures parse", True, f"{len(fx) + len(stdin)} fixtures"))
    except Exception as e:  # noqa: BLE001
        return res + [("fixtures parse", False, repr(e))]
    outs = {}

    def job(r):
        argv = [fx.get(w, w) for w in r["cmd"][1:]]
        code, out, err = run(argv, stdin.get(r["stdin"]) if r["stdin"] else None)
        outs[r["name"]] = out
        bad = []
        if r["cmd"][0] != "mr":
            bad.append("cmd does not start with mr")
        if code != r.get("exit"):
            bad.append(f"exit {code} != {r.get('exit')}")
        ol, el = lines(out), lines(err)
        want_is = [v for k, v in r["checks"] if k == "stderr-is"]
        for k, v in r["checks"]:
            if k == "stdout-has" and v not in ol:
                bad.append(f"stdout lacks {v!r}")
            if k == "stderr-has" and v not in el:
                bad.append(f"stderr lacks {v!r}")
            mr_lines = [x for x in el if x.startswith("mr: ")]
            if k == "stderr-starts" and not (len(mr_lines) == 1 and mr_lines[0].startswith(v)):
                bad.append(f"stderr's one `mr: ` line does not begin {v!r}")
            if k == "stdout-is-empty" and out != "":
                bad.append("stdout not empty")
        if want_is and el != want_is:
            bad.append(f"stderr is not the {len(want_is)} stderr-is lines: {el!r}")
        return (f"row {r['name']}", not bad, "; ".join(bad))

    with cf.ThreadPoolExecutor(max_workers=12) as ex:
        res.extend(ex.map(job, rows))
    out = lines(outs.get("cli_value", ""))
    for k, v in values:
        if k == "V1.desc_template":
            ok = f"policy template: {v}" in out
        else:
            mi = re.fullmatch(r"V1\.keys_info\[(\d+)\]", k)
            ok = bool(mi) and f"policy key @{mi.group(1)}: {v}" in out
        res.append((f"value {k}", ok, "" if ok else "not on cli_value's stdout"))
    cache = {}

    def src(path):
        if path not in cache:
            cache[path] = at_base(base, path)
        return cache[path]

    for loc, t in quotes:
        path, line = loc.rsplit(":", 1)
        s = src(path)
        ok = s is not None and line.isdigit() and 0 < int(line) <= len(s) and t in s[int(line) - 1]
        res.append((f"quote {loc}", ok, "" if ok else "text not on that line at base"))
    for kind, path, rx in exists:
        s = src(path)
        hit = s is not None and any(re.search(rx, l) for l in s)
        ok = hit if kind == "exists" else not hit
        res.append((f"{kind} {path} :: {rx}", ok, "" if ok else ("no match" if kind == "exists" else "matched")))
    if fields is None:
        res.append(("fields", False, "no fields: line"))
    else:
        mf = re.fullmatch(r"(\w+) - ([\w ]+) = ([\w ]+)", fields)
        s = src("crates/mr-cli/src/member.rs") or []
        got, inside = [], False
        if mf:
            for l in s:
                if l.startswith(f"pub struct {mf.group(1)} {{"):
                    inside = True
                    continue
                if inside and l.startswith("}"):
                    break
                fm = re.match(r"    pub (\w+):", l) if inside else None
                if fm:
                    got.append(fm.group(1))
        less = mf.group(2).split() if mf else []
        want = mf.group(3).split() if mf else None
        kept = [f for f in got if f not in less]
        ok = bool(mf) and kept == want and all(x in got for x in less)
        res.append((f"fields {mf.group(1) if mf else '?'} ({len(got)} at base)", ok,
                    "" if ok else f"base less {less}: {kept}"))
    for m in re.finditer(r"(?<![\w/.-])((?:crates|scripts|design)/[\w./-]+?):(\d+)(?:-(\d+))?(?![\w])", sec):
        if m.group(0) in {q[0] for q in quotes}:
            continue
        s = src(m.group(1))
        last = int(m.group(3) or m.group(2))
        ok = s is not None and last <= len(s) - (1 if s and s[-1] == "" else 0)
        res.append((f"cite {m.group(0)}", ok, "" if ok else "no such line at base"))
    skipped = 0
    if bipq:
        try:
            b = open(bip, encoding="utf-8").read().split("\n")
        except OSError:
            b = None
        for n, t in bipq:
            if b is None:
                skipped += 1
                print(f"SKIP bip-quote L{n}: no BIP 388 text at {bip}")
                continue
            ok = 0 < n <= len(b) and t in b[n - 1]
            res.append((f"bip-quote L{n}", ok, "" if ok else "text not on that line"))
    return res, skipped


def verdict(text, quiet=False):
    got = checks(text)
    res, skipped = got if isinstance(got, tuple) else (got, 0)
    bad = [r for r in res if not r[1]]
    if not quiet:
        for name, ok, why in res:
            print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {why}"))
        print(f"GATE: {'PASS' if not bad else 'FAIL'} ({len(res) - len(bad)} of {len(res)} checks pass; {skipped} skipped)")
    return not bad


text = open(spec, encoding="utf-8").read()
if mode == "check":
    sys.exit(0 if verdict(text) else 1)


def plant(old_re, new):
    sec = section_of(text)
    m = re.search(old_re, sec)
    assert m, old_re
    return text.replace(sec, sec[: m.start()] + m.expand(new) + sec[m.end():], 1)


plants = {
    "exit changed": plant(r"(row: cli_needs_keys\ncmd: [^\n]*\n)exit: 2", r"\1exit: 1"),
    "stderr-is line changed": plant(r"stderr-is: override: --accept-deadline", "stderr-is: override: --accept-deadlines"),
    "value changed": plant(r"(value: V1\.desc_template = wsh\(or_d\(pk\(@0/<0;1>/\*\),and_v\(v:pkh\(@1/<0;1>/\*\),after\()1260000", r"\g<1>1260001"),
    "quote changed": plant(r"(quote: crates/mr-cli/src/member\.rs:572 = )output\.push", r"\1output.extend"),
    "cite past end": plant(r"`crates/mr-codec/src/render\.rs:405`", "`crates/mr-codec/src/render.rs:999999`"),
    "exists renamed": plant(r"(exists: crates/mr-codec/src/api\.rs :: \^pub fn )record_plates", r"\1record_plate"),
    "field dropped": plant(r"(= card epoch shape slot keys seeds tip guards) accept_stub_mismatch", r"\1"),
}
if os.path.exists(bip):
    plants["bip-quote changed"] = plant(r"(bip-quote: 180 = containing an extended public key), and", r"\1; and")
caught = 0
for name, planted in plants.items():
    ok = verdict(planted, quiet=True)
    print(("CAUGHT " if not ok else "MISSED ") + name)
    caught += not ok
print(f"SELF-TEST: {'PASS' if caught == len(plants) else 'FAIL'} ({caught} of {len(plants)} plants caught)")
sys.exit(0 if caught == len(plants) else 1)
PY
python3 "$script/gate.py" "$mode" "$spec" "$MR" "$root" "$bip"
