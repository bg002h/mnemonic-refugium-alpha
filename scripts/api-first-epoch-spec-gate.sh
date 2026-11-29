#!/usr/bin/env bash
# scripts/api-first-epoch-spec-gate.sh -- run what design/SPEC_mr_codec_api.md
# section 3.10 (`api::first_receivable_epoch`) prints, against `mr` built
# from this checkout.
#
# What it does: reads section 3.10 (from its "### 3.10 " heading to the next
# "## " or "### " heading) and checks, printing one PASS/FAIL line each:
#   fixtures   every fenced `fixture-words: NAME = V` (NAME -> V's words),
#              `fixture-arg: NAME = V` (NAME -> one argument V) and
#              `file: NAME` ... `end-file` block (NAME -> a file of those
#              lines) parses;
#   cmd rows   every fenced `row:` block: its `cmd: mr …` words, each
#              fixture name replaced, run with no shell and empty stdin;
#              `exit: N` is the exit code; `stdout-has:` / `stderr-has:`
#              is a whole line of that stream (exact); `stdout-words: NAME`
#              means every word of fixture NAME is a word of stdout;
#   value rows every line of the table between `<!-- gate:value-rows -->`
#              and `<!-- /gate:value-rows -->`, through the section's one
#              `template:` line: `mr address` at the Value's epoch exits as
#              printed with the printed member line on stdout, and at the
#              Value − 1 either exits 1 with the printed line, which begins
#              "mr: deadline: ", on stderr, or (an anchor-only card) exits 0
#              with the printed member line on stdout ("—" only when the
#              Value is `Some(0)`);
#   quotes     every fenced `quote: PATH:LINE = TEXT`: TEXT is in that line
#              of that file;
#   cites      every `crates/…`, `scripts/…` or `design/…` path with `:N` or
#              `:N-M` in the section (also the short form `address.rs:N`,
#              `common.rs:N`, read as crates/mr-codec/src/app/…) names a file
#              with at least that many lines.
#
# Modes:
#   (default)    all checks; exit 0 iff every check passes.
#   --self-test  plants, each into a copy of the section: one value row's
#                Value moved up by one, one value row's hand-out at the
#                Value − 1 made a refusal, one cmd row's exit code changed,
#                one quote's text changed, one cite past its file's end;
#                each must make the default checks fail. Exit 0 iff all
#                five are caught.
#
# What it does NOT cover: the call itself (it does not exist before the
# build: the value column is checked through `mr address`, the property the
# section states, not by calling `api::first_receivable_epoch`); the tests'
# and TRACE rows' text; the call's own `None` outcome (only `mr create`'s
# text at the same inputs); the call's skipping of AT6 and AT3 (only
# `mr address`'s refusals on the chain cards); the request's name; that a
# quote's line is the one the prose means (only that the
# text is on it); a cite's content (only that the line exists); the order
# of lines in a stream (presence only); `mr` stdout/stderr bytes beyond the
# lines checked; the toolkit manual, TRACE files and the rest of CI.
#
# It builds `mr` (`cargo build --locked -p mr-cli`, this checkout's
# target/) unless MR names a binary.
#
# usage: bash scripts/api-first-epoch-spec-gate.sh [--self-test] [SPEC]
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
mkdir -p "$root/target"
script=$(mktemp -d "$root/target/api-first-epoch-gate.XXXXXX")
trap 'rm -rf "$script"' EXIT
cat > "$script/gate.py" <<'PY'
import concurrent.futures as cf
import os
import re
import subprocess
import sys
import tempfile

mode, spec, mr, root = sys.argv[1:5]


def section_of(text):
    lines = text.split("\n")
    start = next(i for i, l in enumerate(lines) if l.startswith("### 3.10 "))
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


def parse(sec, tmp):
    fx, rows, quotes, template = {}, [], [], None
    for block in fenced(sec):
        i = 0
        while i < len(block):
            l = block[i]
            if l.startswith("fixture-words: ") or l.startswith("fixture-arg: "):
                kind, rest = l.split(": ", 1)
                name, value = rest.split(" = ", 1)
                fx[name] = value.split() if kind == "fixture-words" else [value]
            elif l.startswith("file: "):
                name = l[6:].strip()
                body = []
                i += 1
                while block[i] != "end-file":
                    body.append(block[i])
                    i += 1
                path = os.path.join(tmp, name)
                with open(path, "w") as f:
                    f.write("\n".join(body) + "\n")
                fx[name] = [path]
            elif l.startswith("row: "):
                row = {"name": l[5:], "checks": []}
                rows.append(row)
            elif l.startswith("cmd: "):
                row["cmd"] = l[5:].split()
            elif l.startswith("exit: "):
                row["exit"] = int(l[6:])
            elif l.split(": ", 1)[0] in ("stdout-has", "stderr-has", "stdout-words"):
                k, v = l.split(": ", 1)
                row["checks"].append((k, v))
            elif l.startswith("quote: "):
                loc, t = l[7:].split(" = ", 1)
                quotes.append((loc, t))
            elif l.startswith("template: "):
                template = l[10:].split()
            i += 1
    m = re.search(r"<!-- gate:value-rows -->\n(.*?)\n<!-- /gate:value-rows -->", sec, re.S)
    vrows = []
    for l in m.group(1).split("\n")[2:]:
        c = [x.strip() for x in l.strip().strip("|").split(" | ")]
        vrows.append(c)
    return fx, rows, quotes, template, vrows


def expand(words, fx):
    out = []
    for w in words:
        out.extend(fx.get(w, [w]))
    return out


def run(argv):
    p = subprocess.run([mr] + argv, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    return p.returncode, p.stdout.split("\n"), p.stderr.split("\n")


def quoted(cell):
    m = re.match(r'exit (\d+), "(.*)"$', cell)
    return (int(m.group(1)), m.group(2)) if m else None


def checks(text, tmp):
    sec = section_of(text)
    res = []
    try:
        fx, rows, quotes, template, vrows = parse(sec, tmp)
        res.append(("fixtures parse", True, f"{len(fx)} fixtures"))
    except Exception as e:  # noqa: BLE001
        return [("fixtures parse", False, repr(e))]
    jobs = []
    for r in rows:
        def job(r=r):
            code, out, err = run(expand(r["cmd"][1:], fx))
            bad = []
            if r["cmd"][0] != "mr":
                bad.append("cmd does not start with mr")
            if code != r.get("exit"):
                bad.append(f"exit {code} != {r.get('exit')}")
            words = set(" ".join(out).split())
            for k, v in r["checks"]:
                if k == "stdout-has" and v not in out:
                    bad.append(f"stdout lacks {v!r}")
                if k == "stderr-has" and v not in err:
                    bad.append(f"stderr lacks {v!r}")
                if k == "stdout-words" and not set(fx[v]) <= words:
                    bad.append(f"stdout lacks the words of {v}")
            return (f"row {r['name']}", not bad, "; ".join(bad))
        jobs.append(job)
    for c in vrows:
        def job(c=c):
            name, card, shape, h, t, ml, value, at, below = c
            bad = []
            mv = re.fullmatch(r"`Some\((\d+)\)`", value)
            if not mv or card not in "ABCNT" or len(card) != 1:
                return (f"value {name} {card} {h}", False, f"cannot read {value!r}/{card!r}")
            e = int(mv.group(1))
            sub = {"E": None, "H": h, "T": t}
            def argv(epoch):
                out = []
                for w in template[1:]:
                    if w.startswith("CARD_"):
                        out.extend(fx[card + w[4:]])
                    elif w == "E":
                        out.append(str(epoch))
                    elif w in sub:
                        out.append(sub[w])
                    elif w == "[--shape":
                        if shape != "`None`":
                            out += ["--shape", re.fullmatch(r"`Some\((\d+)\)`", shape).group(1)]
                    elif w == "[--min-lead":
                        if ml != "30 (default)":
                            out += ["--min-lead", ml]
                    elif w in ("K]", "L]"):
                        pass
                    else:
                        out.append(w)
                return out
            qa = quoted(at)
            code, out, err = run(argv(e))
            if not qa or code != qa[0] or qa[1] not in out:
                bad.append(f"at {e}: exit {code}, expected {at}")
            if below == "—":
                if e != 0:
                    bad.append("— but the value is not 0")
            else:
                qb = quoted(below)
                code, out, err = run(argv(e - 1))
                if e == 0 or not qb or code != qb[0]:
                    bad.append(f"at {e - 1}: exit {code}, expected {below}")
                elif qb[0] == 0 and qb[1] not in out:
                    bad.append(f"at {e - 1}: stdout lacks {qb[1]!r}")
                elif qb[0] != 0 and (qb[1] not in err or not qb[1].startswith("mr: deadline: ")):
                    bad.append(f"at {e - 1}: exit {code}, expected {below}")
            return (f"value {name} {card} shape={shape} h={h} min_lead={ml}", not bad, "; ".join(bad))
        jobs.append(job)
    with cf.ThreadPoolExecutor(max_workers=16) as ex:
        res.extend(ex.map(lambda j: j(), jobs))
    for loc, t in quotes:
        path, line = loc.rsplit(":", 1)
        try:
            src = open(os.path.join(root, path), encoding="utf-8").read().split("\n")
            ok = t in src[int(line) - 1]
        except (OSError, IndexError, ValueError):
            ok = False
        res.append((f"quote {loc}", ok, "" if ok else "text not on that line"))
    short = {"address.rs": "crates/mr-codec/src/app/address.rs",
             "common.rs": "crates/mr-codec/src/app/common.rs"}
    for m in re.finditer(r"(?<![\w/.-])((?:crates|scripts|design)/[\w./-]+?|address\.rs|common\.rs):(\d+)(?:-(\d+))?", sec):
        path = short.get(m.group(1), m.group(1))
        last = int(m.group(3) or m.group(2))
        try:
            n = len(open(os.path.join(root, path), encoding="utf-8").read().split("\n"))
            ok = last <= n
        except OSError:
            ok = False
        res.append((f"cite {m.group(0)}", ok, "" if ok else "no such line"))
    return res


def verdict(text, quiet=False):
    with tempfile.TemporaryDirectory(dir=os.path.join(root, "target")) as tmp:
        res = checks(text, tmp)
    bad = [r for r in res if not r[1]]
    if not quiet:
        for name, ok, why in res:
            print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {why}"))
        print(f"GATE: {'PASS' if not bad else 'FAIL'} ({len(res) - len(bad)} of {len(res)} checks pass)")
    return not bad


text = open(spec, encoding="utf-8").read()
if mode == "check":
    sys.exit(0 if verdict(text) else 1)


def plant(old_re, new, count=1):
    sec = section_of(text)
    m = re.search(old_re, sec)
    assert m, old_re
    return text.replace(sec, sec[: m.start()] + m.expand(new) + sec[m.end():], 1)


plants = {
    "value moved up": plant(r"(\| `api_first_epoch_late_start_sweep` \| C \| `Some\(0\)` \| \d+ \| \d+ \| [^|]+ \| )`Some\((\d)\)`", r"\1`Some(3)`"),
    "hand-out below made a refusal": plant(r"(\| `api_first_epoch_anchor_only` \| N \| `None` \| 335681 \| [^\n]*\| )exit 0, (\"member \(0, 0\))", r"\1exit 1, \2"),
    "exit changed": plant(r"(row: api_first_epoch_shape_past_last\ncmd: [^\n]*\n)exit: 2", r"\1exit: 1"),
    "quote changed": plant(r"(quote: crates/mr-codec/src/tip\.rs:94 = )\"tip = ", r"\1\"tip: "),
    "cite past end": plant(r"`crates/mr-codec/src/api\.rs:218`", r"`crates/mr-codec/src/api.rs:999999`"),
}
caught = 0
for name, t in plants.items():
    ok = not verdict(t, quiet=True)
    caught += ok
    print(("CAUGHT " if ok else "MISSED ") + name)
print(f"SELF-TEST: {'PASS' if caught == len(plants) else 'FAIL'} ({caught} of {len(plants)} plants caught)")
sys.exit(0 if caught == len(plants) else 1)
PY
python3 -I "$script/gate.py" "$mode" "$spec" "$MR" "$root"
