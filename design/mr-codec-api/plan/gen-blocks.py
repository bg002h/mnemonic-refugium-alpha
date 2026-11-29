#!/usr/bin/env python3
"""Writes the edit blocks of design/PLAN_build_mr-codec-api.md from a replay's commits.

  python3 design/mr-codec-api/plan/gen-blocks.py <replay repo> <out dir>

For each step (letter, commit, path filter) it turns `git diff <commit>^ <commit>`
into `scripts/plan-edits.py` blocks: one `replace` per changed run of lines,
its FIND grown by whole context lines (from the file as the earlier blocks of
the step leave it) until it occurs exactly once (`str.count`, as plan-edits
counts); a new file is one `append` (the step's run block `touch`es it first).
Writes <out>/<letter>.md (the blocks), <out>/<letter>.touch (new paths) and
<out>/<letter>.status (`git status --short | sort` once the step's edits, and
for A those of T, are applied).

SPEC_FIXES are the places where the replay is stale against the spec, which
is normative: each is applied to the replay's file before its blocks are
made, and must match exactly once.

What it does not cover: whether the blocks are right (the plan replay applies
them and runs the gate on each commit); deleted or renamed files (no step but
C1 has any, and C1 is made by its script).
"""
import difflib
import os
import subprocess
import sys

TESTS_P5 = ("crates/mr-codec/tests/api.rs", "crates/mr-codec/tests/all.rs")
STEPS = [  # letter, commit, label, path filter (None = all)
    ("S", "9d8321b7", "P2", None),
    ("R", "907ca9b0", "B1", None),
    ("I", "14a593f3", "B2", None),
    ("V", "c7dc9319", "B3", None),
    ("O", "a755717d", "B4", None),
    ("H", "9cde38fd", "B5", None),
    ("T", "b8c03622", "P5 RED", lambda p: p in TESTS_P5),
    ("A", "b8c03622", "P5 GREEN", lambda p: p not in TESTS_P5),
    ("Y", "f764dcfe", "P6", None),
]

ADDR = 'const ADDR: &str = "tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n";\n'
DESC0 = ("wsh(or_d(pk([9a6a2580/270028h/1h/0h]tpubDC2Q4xK4XH72JKVBAK3TByTBZaHs6VMAtazc5UGtnz8zz3RfFngGQx7NYUd1"
         "Tvu373KsA469TZntaq858s3xiL2VTps6cT78Z8GXaPXYXNR/0/*),and_v(v:pkh([5d388376/270028h/1h/1h]tpubDC2Q4xK4X"
         "H72K2DzzKR2Doj973o13cDUp8PDy7iJtmdnHkSERXiYW2SEAhJ3nT3znNqThDPrijiWgEa7G44FXYE5zEpGfuopv4ZYaJfRU4N/0/"
         "*),after(1260000))))#pgrskta0")
LABEL0 = ("member (0, 0) [card 688c769b]: chain 0, change chain 1; @0 any time; @1 from height "
          "1,260,000 (\u2248 2042-10-04); shape 0 (id bba93cf8)")
PROMPT = ('name of the device that will hold child 24/0 of seed B (a free label such as '
          '\\"Alice\'s phone\\", never on the card): \\n')

SPEC_FIXES = {
    ("Y", "crates/mr-cli/tests/api_parity.rs"): [
        # Spec 8.2 PAR-3 expects "the descriptors of T9": T9's five checks (34;
        # 17 with `change` false; the first is section 8.3's, with its label and
        # `change` false; the second has label "" and `change` true). The replay
        # checked only the two counts and the first descriptor's two ends.
        (ADDR, ADDR + f'const DESC0: &str = "{DESC0}";\n'),
        ('    assert!(\n'
         '        d[0].descriptor\n'
         '            .starts_with("wsh(or_d(pk([9a6a2580/270028h/1h/0h]")\n'
         '    );\n'
         '    assert!(d[0].descriptor.ends_with("#pgrskta0"));\n',
         '    assert_eq!(d[0].descriptor, DESC0);\n'
         '    assert_eq!(\n'
         '        d[0].label,\n'
         f'        "{LABEL0}"\n'
         '    );\n'
         '    assert!(!d[0].change);\n'
         '    assert_eq!(d[1].label, "");\n'
         '    assert!(d[1].change);\n'),
        # Spec 8.2 PAR-5 expects `io.stderr()` to BE the prompt line. `parity`
        # asserts `mr`'s stderr == `io.stderr()` + `outcome.stderr()`, so this
        # equality pins it; the replay checked only that `mr`'s stderr starts so.
        ('    assert_eq!(o.code(), 0);\n'
         '    let m = o.result.unwrap().1.unwrap();\n',
         '    assert_eq!(o.code(), 0);\n'
         "    // `parity` asserted that `mr`'s stderr is `io.stderr()` then\n"
         '    // `outcome.stderr()`: this pins `io.stderr()` as the prompt alone.\n'
         '    assert_eq!(\n'
         '        err,\n'
         '        format!(\n'
         f'            "{PROMPT}{{}}",\n'
         '            o.stderr().as_str()\n'
         '        )\n'
         '    );\n'
         '    let m = o.result.unwrap().1.unwrap();\n'),
        (f'    assert!(err.starts_with("{PROMPT}"));\n', ''),
    ],
}


def git(repo, *a):
    return subprocess.run(["git", "-C", repo, *a], check=True, capture_output=True, text=True).stdout


def show(repo, rev, path):
    r = subprocess.run(["git", "-C", repo, "show", f"{rev}:{path}"], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def fence(lines):
    body = "".join(lines)
    assert "\n````" not in "\n" + body, "a block line starts with four backticks"
    return "````rust\n" + body + "````\n"


def blocks_for(path, old, new, letter, n):
    out = []
    if old is None:
        n += 1
        out.append(f"#### Edit {letter}{n}: `{path}` (append)\n\n" + fence(new.splitlines(True)) + "\n")
        return out, n
    cur = old.splitlines(True)
    newl = new.splitlines(True)
    ops = [o for o in difflib.SequenceMatcher(None, cur, newl, autojunk=False).get_opcodes() if o[0] != "equal"]
    off = 0
    for _, a1, a2, b1, b2 in ops:
        a1o, a2o = a1 + off, a2 + off
        repl = newl[b1:b2]
        c = 1
        while True:
            s, e = max(0, a1o - c), min(len(cur), a2o + c)
            find = "".join(cur[s:e])
            if find and "".join(cur).count(find) == 1:
                break
            if s == 0 and e == len(cur):
                raise SystemExit(f"{path}: no unique context")
            c += 1
        n += 1
        out.append(f"#### Edit {letter}{n}: `{path}` (replace)\n\n" + fence(cur[s:e]) + "\n"
                   + fence(cur[s:a1o] + repl + cur[a2o:e]) + "\n")
        cur = cur[:a1o] + repl + cur[a2o:]
        off += (b2 - b1) - (a2 - a1)
    assert "".join(cur) == new, path
    return out, n


def main():
    repo, outdir = sys.argv[1], sys.argv[2]
    os.makedirs(outdir, exist_ok=True)
    prev = set()
    for letter, rev, label, filt in STEPS:
        text, touch, n = [], [], 0
        status = set(prev) if letter == "A" else set()
        for line in git(repo, "diff", "--name-status", f"{rev}^", rev).splitlines():
            st, path = line.split("\t")[0], line.split("\t")[-1]
            if filt and not filt(path):
                continue
            assert st in ("M", "A"), line
            new = show(repo, rev, path)
            for a, b in SPEC_FIXES.get((letter, path), []):
                assert new.count(a) == 1, (letter, path, a[:70])
                new = new.replace(a, b)
            b, n = blocks_for(path, show(repo, f"{rev}^", path) if st == "M" else None, new, letter, n)
            text += b
            if st == "A":
                touch.append(path)
            status.add(("?? " if st == "A" else " M ") + path)
        open(f"{outdir}/{letter}.md", "w").write("".join(text))
        open(f"{outdir}/{letter}.touch", "w").write("".join(p + "\n" for p in touch))
        open(f"{outdir}/{letter}.status", "w").write("".join(s + "\n" for s in sorted(status)))
        prev = status
        print(f"{letter} ({label}, {rev}): {n} edit(s), {len(touch)} new file(s)")


if __name__ == "__main__":
    main()
