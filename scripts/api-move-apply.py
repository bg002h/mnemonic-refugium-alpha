#!/usr/bin/env python3
"""Makes C1, the pure-move commit of design/SPEC_mr_codec_api.md (sections 5.5, 6).

  python3 scripts/api-move-apply.py

Run it in the build worktree at the P3 head (B5 committed, a clean tree). It
leaves the move in the working tree, uncommitted; then `git add -A`, commit
`P4 C1: the move`, and run `python3 scripts/api-move-check.py HEAD`.

What it does, in order (each step is a rule of section 6.3):
  1. moves each item design/mr-codec-api/moves.tsv sends to `app/<f>` from
     crates/mr-cli/src/<f> to crates/mr-codec/src/app/<f>, in its order
     (items found by `scripts/api-items` in the current files, matched to the
     table's rows by kind and name, the B1 renames applied; of the items the
     B steps added only common.rs's `Stream`, `Printed` and second
     `impl Report` move); `git mv` for the files that move whole; the
     `create/` and `verify/` submodule `mod` lines go with their parents;
  2. R-USE (first half): each app/<f> starts with a copy of every top-level
     `use` line of crates/mr-cli/src/<f>; the remnant keeps its own;
  3. R-PATH: in all moved text, `crate::X` becomes `crate::app::X` for X one
     of the 13 modules;
  4. R-MOD: app/mod.rs, lib.rs's three lines, and each remnant's header,
     `#[allow(unused_imports)]` and `pub use mr_codec::app::<m>::*;`;
  5. R-USE (second half) and R-VIS, from the compiler: an unresolved import
     (E0432, E0433 in a `use`) of an app file loses that path, an unused
     import (either crate) loses it as rustc suggests, and a moved item,
     method or field that mr-cli cannot reach (E0603, E0624, E0616, E0451,
     or a name the glob re-export skips because it is not `pub`) becomes
     `pub`; repeated until `cargo check --workspace --all-targets` is clean;
  6. R-DOC: each intra-doc link rustdoc reports broken in an app file loses
     its brackets;
  7. R-LINT: each clippy lint that fires in an app file gets an
     `#![allow(clippy::<lint>)]` line in app/mod.rs, and rustdoc's
     `private_intra_doc_links` (a moved doc links an item that is private in a
     library, not in a binary) gets `#![allow(rustdoc::private_intra_doc_links)]`;
  8. `cargo fmt --all`.
It prints every R-VIS, R-DOC and R-LINT edit (the commit message names the
R-LINT lints), and exits 1, naming it, on any diagnostic these rules do not
settle (section 6.3: a STOP). It uses the pinned toolchain (1.85.0).

What it does NOT check: that the result is pure (api-move-check.py does), and
that it behaves the same (the gate and the golden run do).
"""

import json
import os
import re
import subprocess
import sys

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                      check=True).stdout.strip()
PIN = os.path.expanduser("~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin")
ENV = dict(os.environ, PATH=PIN + ":" + os.environ["PATH"])
ITEMS = os.path.join(ROOT, "scripts", "api-items", "target", "debug", "refugium-api-items")
CLI = "crates/mr-cli/src/"
APP = "crates/mr-codec/src/app/"
LIB = "crates/mr-codec/src/lib.rs"
MODS = ["address", "common", "create", "exit_codes", "export", "handout", "io", "keys", "request",
        "root", "seat", "verify", "vocab"]
SPLIT = ["common.rs", "create.rs", "verify.rs", "export.rs", "address.rs", "seat.rs", "handout.rs",
         "exit_codes.rs", "root.rs"]
WHOLE = ["create/chainrun.rs", "create/hotrun.rs", "create/kitrun.rs", "create/platelead.rs",
         "create/policy.rs", "create/rootrun.rs", "create/seedrun.rs", "create/shapes.rs",
         "create/sibling.rs", "create/uprun.rs", "verify/parentage.rs", "keys.rs", "vocab.rs",
         "request.rs", "io.rs"]
REMNANT_WHOLE = ["keys.rs", "vocab.rs", "request.rs", "io.rs"]
# B1 step 3: the moved impl blocks' new self types (moves.tsv names them at the base).
RENAMED = {("create.rs", "CreateArgs@335"): "CreateRequest", ("seat.rs", "SeatCheckArgs"): "SeatCheckRequest",
           ("seat.rs", "KeyArgs"): "KeyRequest", ("seat.rs", "SeedArgs"): "SeedView<'_>",
           ("handout.rs", "TipArgs"): "TipRequest", ("handout.rs", "GuardArgs"): "GuardRequest"}
# Items the B steps added that move (section 6.1); every other added item stays.
NEW_MOVES = {("common.rs", "enum", "Stream"), ("common.rs", "struct", "Printed")}
EXTRA = {("common.rs", "impl", "Report"): 1}  # B4's second `impl Report` (printed)
RPATH = re.compile(r"\bcrate::(%s)\b" % "|".join(MODS))


def sh(*a, **k):
    return subprocess.run(list(a), cwd=ROOT, env=ENV, check=True, capture_output=True, text=True, **k).stdout


def rd(p):
    return open(os.path.join(ROOT, p)).read()


def wr(p, t):
    os.makedirs(os.path.dirname(os.path.join(ROOT, p)), exist_ok=True)
    open(os.path.join(ROOT, p), "w").write(t)


def items(path):
    out = subprocess.run([ITEMS, os.path.join(ROOT, path)], check=True, capture_output=True,
                         text=True).stdout
    rows = []
    for l in out.splitlines():
        kind, name, s, e, _t, _ids = l.split("\t")
        rows.append((kind, name, int(s), int(e)))
    return rows


def plan():
    base = [l.rstrip("\n").split("\t") for l in open(os.path.join(ROOT, "design/mr-codec-api/moves.tsv"))][1:]
    dest = {}
    want = {}
    for f, kind, name, s, e, d, _n in base:
        if f not in SPLIT or kind == "use" or d == "-":
            continue
        n = RENAMED.get((f, name), re.sub(r"@\d+$", "", name))
        key = (f, kind, n)
        assert dest.get(key, d) == d, ("one key, two destinations", key)
        dest[key] = d
        if d.startswith("app/"):
            want[key] = want.get(key, 0) + 1
    return dest, want


def split_file(f, dest, want):
    lines = rd(CLI + f).split("\n")
    rows = items(CLI + f)
    moved, uses, mods = [], [], []
    found = {}
    for kind, name, s, e in rows:
        if kind == "use":
            uses.append("\n".join(lines[s - 1:e]))
            continue
        if kind == "mod" and f in ("create.rs", "verify.rs") and lines[s - 1].rstrip().endswith(";"):
            mods.append((s, e))
            continue
        key = (f, kind, name)
        d = dest.get(key)
        if d is None:
            d = f"app/{f}" if key in NEW_MOVES else "stay"
        if d.startswith("app/"):
            moved.append((s, e))
            found[key] = found.get(key, 0) + 1
    for key, n in want.items():
        if key[0] == f:
            assert found.get(key, 0) == n + EXTRA.get(key, 0), ("item count", key, found.get(key), n)
    gone = set()
    for s, e in moved + mods:
        gone.update(range(s, e + 1))
    app = [RPATH.sub(r"crate::app::\1", u) for u in uses]
    body = []
    for s, e in moved + [m for m in mods]:
        pass
    order = sorted(mods + moved)
    for s, e in order:
        body.append(RPATH.sub(r"crate::app::\1", "\n".join(lines[s - 1:e])))
    app_text = "\n".join(app) + "\n\n" + "\n\n".join(body) + "\n"
    keep = [l for i, l in enumerate(lines, 1) if i not in gone]
    # The remnant: its `//!` lines, the R-MOD header and re-export, the rest.
    k = 0
    while k < len(keep) and keep[k].startswith("//!"):
        k += 1
    m = f[:-3]
    head = keep[:k] + [f"//! `mr`'s part of this module; the rest is `mr_codec::app::{m}`.", "",
                       "#[allow(unused_imports)]", f"pub use mr_codec::app::{m}::*;"]
    rem = "\n".join(head + keep[k:])
    rem = re.sub(r"\n{3,}", "\n\n", rem)
    wr(APP + f, app_text)
    wr(CLI + f, rem)
    return len(moved)


def move_whole():
    for f in WHOLE:
        os.makedirs(os.path.dirname(os.path.join(ROOT, APP + f)), exist_ok=True)
        sh("git", "mv", CLI + f, APP + f)
        wr(APP + f, RPATH.sub(r"crate::app::\1", rd(APP + f)))
    for f in REMNANT_WHOLE:
        m = f[:-3]
        wr(CLI + f, f"//! Moved to `mr_codec::app::{m}`.\n\n#[allow(unused_imports)]\npub use mr_codec::app::{m}::*;\n")


def scaffold():
    wr(APP + "mod.rs", "#![allow(missing_docs)]\n\n" + "".join(f"pub mod {m};\n" for m in MODS))
    t = rd(LIB)
    ls = t.split("\n")
    k = 0
    while ls[k].startswith("//!"):
        k += 1
    ls.insert(k, "\nextern crate self as mr_codec;")
    i = ls.index("pub mod bch;")
    ls[i:i] = ["#[doc(hidden)]", "pub mod app;"]
    wr(LIB, "\n".join(ls))


def diags(*args):
    p = subprocess.run(["cargo"] + list(args) + ["--message-format=json"], cwd=ROOT, env=ENV,
                       capture_output=True, text=True)
    out = []
    for l in p.stdout.splitlines():
        try:
            m = json.loads(l)
        except ValueError:
            continue
        if m.get("reason") == "compiler-message":
            out.append(m["message"])
    return out


def edit_bytes(path, edits):
    raw = open(os.path.join(ROOT, path), "rb").read()
    for s, e, new in sorted(set(edits), key=lambda x: -x[0]):
        raw = raw[:s] + new.encode() + raw[e:]
    open(os.path.join(ROOT, path), "wb").write(raw)


VIS = re.compile(r"^(\s*)(pub\((crate|super)\) |)(?=(async |unsafe |const |static |fn |struct |enum |type |trait |mod |[a-z_][a-z0-9_]*\s*:))")


def make_pub(path, line_no, why, log):
    ls = rd(path).split("\n")
    l = ls[line_no - 1]
    if re.match(r"^\s*pub ", l):
        return False
    m = VIS.match(l)
    if not m:
        raise SystemExit(f"api-move-apply: STOP: cannot make {path}:{line_no} pub: {l.strip()}")
    ls[line_no - 1] = m.group(1) + "pub " + l[m.end():]
    wr(path, "\n".join(ls))
    log.append(f"R-VIS {path}:{line_no} ({why}): {ls[line_no - 1].strip()}")
    return True


def def_index():
    """name -> [(path, line)] of every definition in the app tree (any depth)."""
    idx = {}
    pat = re.compile(r"^\s*(pub(\([a-z]+\))? )?(async |unsafe )?(fn|struct|enum|const|static|type|trait|mod) ([A-Za-z_][A-Za-z0-9_]*)")
    for d, _, fs in os.walk(os.path.join(ROOT, APP)):
        for f in fs:
            p = os.path.relpath(os.path.join(d, f), ROOT)
            for i, l in enumerate(rd(p).split("\n"), 1):
                m = pat.match(l)
                if m:
                    idx.setdefault(m.group(5), []).append((p, i))
    return idx


def compile_loop(log):
    for _ in range(40):
        ds = diags("check", "--locked", "--workspace", "--all-targets")
        errs = [d for d in ds if d["level"] == "error"]
        warns = [d for d in ds if d["level"] == "warning"]
        byfile = {}
        progress = False
        idx = None
        done_use = set()
        mark = len(log)
        for d in errs + warns:
            code = (d.get("code") or {}).get("code")
            prim = [s for s in d["spans"] if s["is_primary"]]
            if not prim:
                continue
            sp = prim[0]
            f = sp["file_name"]
            if code == "unused_imports":
                for c in d["children"]:
                    for s in c["spans"]:
                        if s.get("suggested_replacement") is not None:
                            byfile.setdefault(s["file_name"], []).append(
                                (s["byte_start"], s["byte_end"], s["suggested_replacement"]))
                continue
            if code in ("E0432", "E0433") and use_stmt(f, sp["line_start"]) is not None:
                if f.startswith(CLI):
                    hit = False
                    for path in re.findall(r"`(crate::[A-Za-z0-9_:]+)`", d["message"]):
                        for p, i in resolve(path):
                            hit |= make_pub(p, i, f"{code} {path}", log)
                    if hit:
                        progress = True
                        continue
                if f not in done_use:
                    done_use.add(f)
                    progress |= fix_use(f, sp["line_start"], log)
                continue
            if code in ("E0603", "E0624"):
                notes = [s for c in d["children"] for s in c["spans"] if s["file_name"].startswith(APP)]
                notes += [s for s in d["spans"] if not s["is_primary"] and s["file_name"].startswith(APP)]
                for s in notes:
                    progress |= make_pub(s["file_name"], s["line_start"], code, log)
                continue
            if code in ("E0616", "E0451", "E0425", "E0412", "E0433", "E0422", "E0423", "E0531", "E0532",
                        "E0599", "E0405", "E0574") and f.startswith(CLI):
                names = re.findall(r"`([A-Za-z_][A-Za-z0-9_]*)`", d["message"])
                if code in ("E0616", "E0451"):
                    names = names[:1]
                idx = idx or def_index()
                hit = False
                for n in names[:1]:
                    for p, i in idx.get(n, []):
                        hit |= make_pub(p, i, f"{code} {n}", log)
                    if code in ("E0616", "E0451", "E0599"):
                        for p, i in field_or_method(n):
                            hit |= make_pub(p, i, f"{code} {n}", log)
                progress |= hit
                continue
        touched = done_use | {l.split(" ")[1].split(":")[0] for l in log[mark:] if l.startswith("R-VIS")}
        for f, es in byfile.items():
            if f in touched:
                continue  # its offsets are stale this round; the next check reports them again
            edit_bytes(f, es)
            progress = True
        if not errs and not [w for w in warns if (w.get("code") or {}).get("code") == "unused_imports"]:
            return warns
        if not progress:
            for d in errs:
                print(d["rendered"])
            raise SystemExit("api-move-apply: STOP: compile errors rules R-USE and R-VIS do not settle")
    raise SystemExit("api-move-apply: STOP: no fixed point")


def use_stmt(f, line):
    """(start, end) character offsets of the `use` statement holding 1-based `line`, or None."""
    t = rd(f)
    ls = t.split("\n")
    i = line - 1
    while i >= 0:
        if re.match(r"^\s*(pub(\([a-z]+\))? )?use ", ls[i]):
            break
        if i < line - 1 and ls[i].rstrip().endswith(";"):
            return None
        i -= 1
    if i < 0:
        return None
    st = sum(len(x) + 1 for x in ls[:i])
    en = t.index(";", st) + 1
    if t.count("\n", st, en) < line - 1 - i:
        return None
    return st, en


def flatten(tree):
    """`a::{b, c::{d as e}, self}` -> ['a::b', 'a::c::d as e', 'a']."""
    toks = re.findall(r"::|[{},*]|\bas\b|[A-Za-z_][A-Za-z0-9_]*|'_", tree)
    pos = [0]

    def peek():
        return toks[pos[0]] if pos[0] < len(toks) else None

    def take():
        pos[0] += 1
        return toks[pos[0] - 1]

    def one(prefix):
        path = list(prefix)
        while True:
            tok = peek()
            if tok == "{":
                take()
                out = []
                while peek() != "}":
                    out += one(path)
                    if peek() == ",":
                        take()
                take()
                return out
            if tok == "*":
                take()
                return ["::".join(path + ["*"])]
            name = take()
            if name == "self":
                name = None
            else:
                path.append(name)
            if peek() == "::":
                take()
                continue
            if peek() == "as":
                take()
                return ["::".join(path) + " as " + take()]
            return ["::".join(path)]
    return one([])


def fix_use(f, line, log):
    """An unresolved path at `line` of `f`: a grouped `use` is split into one
    statement per path (the next round drops the bad one); a single one goes."""
    se = use_stmt(f, line)
    if se is None:
        return False
    t = rd(f)
    st, en = se
    stmt = t[st:en]
    m = re.match(r"(\s*)((?:pub(?:\([a-z]+\))? )?)use (.*);$", stmt, re.S)
    ind, vis, tree = m.group(1), m.group(2), " ".join(m.group(3).split())
    if "{" in tree:
        paths = flatten(tree)
        new = "\n".join(f"{ind}{vis}use {p};" for p in paths)
        wr(f, t[:st] + new + t[en:])
        return True
    tail = 1 if t[en:en + 1] == "\n" else 0
    wr(f, t[:st] + t[en + tail:])
    log.append(f"R-USE {f}: dropped `{tree}`")
    return True


def resolve(path):
    """`crate::create::uprun::UpgradeRaw` -> the app-tree lines that declare each
    segment after the module (`mod uprun;` in app/create.rs, then the item)."""
    segs = path.split("::")
    if len(segs) < 3 or segs[0] != "crate" or segs[1] not in MODS:
        return []
    f = APP + segs[1] + ".rs"
    out = []
    for k, seg in enumerate(segs[2:]):
        ls = rd(f).split("\n")
        decl = [i for i, l in enumerate(ls, 1) if re.match(r"^(pub(\([a-z]+\))? )?mod %s;$" % seg, l)]
        if decl:
            out.append((f, decl[0]))
            f = f[:-3] + "/" + seg + ".rs"
            continue
        item = [i for i, l in enumerate(ls, 1)
                if re.match(r"^(pub(\([a-z]+\))? )?(fn|struct|enum|const|static|type|trait) %s\b" % seg, l)]
        out += [(f, i) for i in item[:1]]
        break
    return out


def field_or_method(name):
    out = []
    pat = re.compile(r"^\s+(pub\((crate|super)\) )?(fn %s\b|%s\s*:)" % (name, name))
    for d, _, fs in os.walk(os.path.join(ROOT, APP)):
        for f in fs:
            p = os.path.relpath(os.path.join(d, f), ROOT)
            for i, l in enumerate(rd(p).split("\n"), 1):
                if pat.match(l):
                    out.append((p, i))
    return out


def doc_loop(log):
    for _ in range(10):
        ds = diags("doc", "--locked", "--workspace", "--no-deps", "--document-private-items")
        priv_ = [d for d in ds if d["level"] in ("warning", "error")
                 and (d.get("code") or {}).get("code") == "rustdoc::private_intra_doc_links"
                 and [s for s in d["spans"] if s["is_primary"]][0]["file_name"].startswith(APP)]
        if priv_:
            m = rd(APP + "mod.rs")
            line = "#![allow(rustdoc::private_intra_doc_links)]\n"
            if line not in m:
                wr(APP + "mod.rs", m.replace("#![allow(missing_docs)]\n", "#![allow(missing_docs)]\n" + line, 1))
                log.append("R-LINT rustdoc::private_intra_doc_links (%d links)" % len(priv_))
                continue
        hits = [d for d in ds if d["level"] in ("warning", "error")
                and (d.get("code") or {}).get("code") == "rustdoc::broken_intra_doc_links"]
        if not hits:
            other = [d for d in ds if d["level"] in ("warning", "error")]
            return other
        for d in hits:
            sp = [s for s in d["spans"] if s["is_primary"]][0]
            f = sp["file_name"]
            if not f.startswith(APP):
                print(d["rendered"])
                raise SystemExit("api-move-apply: STOP: a broken doc link outside the app tree")
            ls = rd(f).split("\n")
            l = ls[sp["line_start"] - 1]
            link = re.search(r"`([^`]*)`", d["message"]).group(1)
            new = l.replace(f"[`{link}`]", f"`{link}`")
            if new == l:
                print(d["rendered"])
                raise SystemExit(f"api-move-apply: STOP: R-DOC cannot unlink {link} at {f}:{sp['line_start']}")
            ls[sp["line_start"] - 1] = new
            wr(f, "\n".join(ls))
            log.append(f"R-DOC {f}:{sp['line_start']}: [`{link}`] -> `{link}`")
    raise SystemExit("api-move-apply: STOP: R-DOC no fixed point")


def lint_loop(log):
    ds = diags("clippy", "--locked", "--workspace", "--all-targets", "--all-features")
    lints = set()
    for d in ds:
        if d["level"] not in ("warning", "error"):
            continue
        code = (d.get("code") or {}).get("code") or ""
        prim = [s for s in d["spans"] if s["is_primary"]]
        if code.startswith("clippy::") and prim and prim[0]["file_name"].startswith(APP):
            lints.add(code)
        elif d["level"] == "warning" or d["level"] == "error":
            if "warnings emitted" in d["message"] or "warning emitted" in d["message"]:
                continue
            print(d["rendered"])
            raise SystemExit("api-move-apply: STOP: a diagnostic R-LINT does not settle")
    if lints:
        t = rd(APP + "mod.rs")
        extra = "".join(f"#![allow({l})]\n" for l in sorted(lints))
        wr(APP + "mod.rs", t.replace("#![allow(missing_docs)]\n", "#![allow(missing_docs)]\n" + extra, 1))
        for l in sorted(lints):
            log.append(f"R-LINT {l}")


def main():
    if not os.path.exists(ITEMS):
        print("api-move-apply: build scripts/api-items first (section 5.1 step 2)", file=sys.stderr)
        return 2
    if sh("git", "status", "--porcelain").strip():
        print("api-move-apply: the tree is not clean", file=sys.stderr)
        return 2
    dest, want = plan()
    n = 0
    for f in SPLIT:
        n += split_file(f, dest, want)
    move_whole()
    scaffold()
    log = []
    left = compile_loop(log)
    for d in left:
        print(d["rendered"])
    if left:
        raise SystemExit("api-move-apply: STOP: warnings rules R-USE and R-VIS do not settle")
    other = doc_loop(log)
    for d in other:
        if "generated" in d["message"]:
            continue
        print(d["rendered"])
        raise SystemExit("api-move-apply: STOP: a rustdoc diagnostic R-DOC does not settle")
    lint_loop(log)
    sh("cargo", "fmt", "--all")
    for l in log:
        print(l)
    print(f"api-move-apply: moved {n} items of the split files and {len(WHOLE)} whole files; "
          f"{sum(l.startswith('R-VIS') for l in log)} R-VIS, {sum(l.startswith('R-DOC') for l in log)} R-DOC, "
          f"{sum(l.startswith('R-LINT') for l in log)} R-LINT")
    return 0


if __name__ == "__main__":
    sys.exit(main())
