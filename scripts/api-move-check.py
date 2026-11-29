#!/usr/bin/env python3
"""The pure-move check of design/SPEC_mr_codec_api.md (section 6.3).

  python3 scripts/api-move-check.py <commit>

Passes when <commit> (against its first parent) only moves code from
`crates/mr-cli/src/` into `crates/mr-codec/src/app/` under rules R-USE,
R-PATH, R-VIS, R-DOC, R-LINT and R-MOD:

  1. for each origin file `<f>` (a path under crates/mr-cli/src/), the lines
     removed from `crates/mr-cli/src/<f>` and the lines added to
     `crates/mr-codec/src/app/<f>` are the same SEQUENCE of normalised lines
     (same lines, same order), leaving out the lines rule 2 admits; a line
     moved to another file, dropped, added, changed or reordered fails;
  2. admitted, and so left out of rule 1: on either side a blank line, a
     top-level `use` statement (R-USE; one that spans several lines counts
     as one; an indented `use`, inside an item, is compared under rule 1) and
     a `mod x;` / `pub mod x;` / `pub(crate) mod x;` declaration (R-MOD);
     added to a mr-cli file only `#[allow(unused_imports)]`, the file's own
     `pub use mr_codec::app::<m>::*;` and its R-MOD header (exactly
     "//! `mr`'s part of this module; the rest is `mr_codec::app::<m>`." or
     "//! Moved to `mr_codec::app::<m>`.", `<m>` the file's module path);
     added to `app/mod.rs` only `#![allow(missing_docs)]`,
     `#![allow(clippy::<lint>)]` and `#![allow(rustdoc::<lint>)]` lines
     (R-LINT); every other `//!` line is
     compared under rule 1 (a moved file's module docs move with it, a split
     file's stay in its remnant);
  3. no file outside crates/mr-cli/src/, crates/mr-codec/src/app/ and
     crates/mr-codec/src/lib.rs changes; lib.rs loses no line but blank
     ones and gains only blank lines, `extern crate self as mr_codec;`,
     `#[doc(hidden)]` and `pub mod app;`; no line of an existing app/ file
     is removed;
  4. every path of a top-level `use` added to `app/<f>` is a path of a
     top-level `use` of `crates/mr-cli/src/<f>` at the parent (R-PATH read
     back); every `use` path added to a mr-cli file was removed from that
     file, the file's own `pub use mr_codec::app::<m>::*;` aside; every
     path of a top-level `use` of a mr-cli file the commit changes is still a
     path of a top-level `use` of that file or of `app/<f>` (the origin
     compiled with no unused import, so each path has a user on one side).
     Not checked (the compiler's part): which side a path may leave.

Normalising a line (both sides): trim it; read `crate::app::` as `crate::`
(R-PATH); drop a leading `pub(crate) `, `pub(super) ` or `pub ` (R-VIS);
in a comment line, read [`x`] as `x` (R-DOC).

Prints each problem with its file and exits 1; prints the counts and exits
0 otherwise. Stdlib only. `--self-test` runs its own cases.
"""

import collections
import difflib
import os
import re
import subprocess
import sys
import tempfile

CLI = "crates/mr-cli/src/"
APP = "crates/mr-codec/src/app/"
LIB = "crates/mr-codec/src/lib.rs"
LIB_FREE = {"extern crate self as mr_codec;", "#[doc(hidden)]", "pub mod app;"}
MOD_DECL = re.compile(r"^(pub(\((crate|super)\))? )?mod [a-z_][a-z0-9_]*;$")
USE = re.compile(r"^(pub(\((crate|super)\))? )?use ")


def git(repo, *args):
    return subprocess.run(["git", "-C", repo] + list(args), check=True, capture_output=True,
                          text=True).stdout


def norm(line):
    t = line.strip()
    t = t.replace("crate::app::", "crate::")
    t = re.sub(r"^pub(\((crate|super)\))? ", "", t)
    if t.startswith("//"):
        t = re.sub(r"\[`([^`\]]*)`\]", r"`\1`", t)
    return t


def both_sides(raw):
    """Admitted on either side (rule 2): blank, a top-level `use`, `mod x;`.
    An indented `use` (inside an item) is compared under rule 1."""
    t = raw.strip()
    return t == "" or bool(USE.match(raw)) or bool(MOD_DECL.match(t))


def module_of(rel):
    return rel[:-3].replace("/", "::")


def cli_added_ok(rel, raw):
    t = raw.strip()
    m = module_of(rel)
    return t in {"#[allow(unused_imports)]", f"pub use mr_codec::app::{m}::*;",
                 f"//! `mr`'s part of this module; the rest is `mr_codec::app::{m}`.",
                 f"//! Moved to `mr_codec::app::{m}`."}


def app_added_ok(rel, raw):
    t = raw.strip()
    return rel == "mod.rs" and (t == "#![allow(missing_docs)]"
                                or bool(re.match(r"^#!\[allow\((clippy|rustdoc)::[a-z_]+\)\]$", t)))


def hunks(repo, commit):
    """Removed and added lines per file of the commit's diff, in file order."""
    out = git(repo, "show", "--format=", "-U0", "--no-renames", commit)
    removed, added = collections.defaultdict(list), collections.defaultdict(list)
    f = None
    for line in out.splitlines():
        if line.startswith("diff --git"):
            m = re.match(r"diff --git a/(\S+) b/(\S+)", line)
            f = m.group(2) if m else f
            continue
        if line.startswith("+++ ") or line.startswith("--- "):
            p = line[4:]
            if p != "/dev/null":
                f = p[2:] if p[:2] in ("a/", "b/") else p
            continue
        if line.startswith("-"):
            removed[f].append(line[1:])
        elif line.startswith("+"):
            added[f].append(line[1:])
    return removed, added


def fold_uses(lines):
    out, buf = [], None
    for l in lines:
        s = l.strip()
        if buf is not None:
            buf += " " + s
            if s.endswith(";"):
                out.append(buf)
                buf = None
            continue
        if USE.match(s) and not s.endswith(";"):
            buf = l
            continue
        out.append(l)
    if buf is not None:
        out.append(buf)
    return out


def flatten(tree):
    """`a::{b, c::{d as e}, self}` -> ['a::b', 'a::c::d as e', 'a'] (as in api-move-apply.py)."""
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


def use_paths(lines):
    """Paths of the top-level `use` statements among `lines`, `crate::app::` read as `crate::`."""
    out = []
    for l in fold_uses(lines):
        if USE.match(l):
            tree = " ".join(re.match(r"(?:pub(?:\([a-z]+\))? )?use (.*);$", l.strip(), re.S).group(1).split())
            out += [p.replace("crate::app::", "crate::") for p in flatten(tree)]
    return out


def check(repo, commit):
    files = git(repo, "show", "--format=", "--name-only", "--no-renames", commit).split()
    problems = [f"file outside the move: {f}" for f in files
                if not (f.startswith(CLI) or f.startswith(APP) or f == LIB)]
    removed, added = hunks(repo, commit)
    gone = collections.defaultdict(list)   # origin rel -> normalised removed lines, in order
    came = collections.defaultdict(list)   # origin rel -> normalised added lines, in order
    for f, ls in removed.items():
        for l in fold_uses(ls):
            if f == LIB:
                if l.strip():
                    problems.append(f"removed from lib.rs: {l.strip()}")
            elif f.startswith(APP):
                problems.append(f"removed from the library: {f}: {l.strip()}")
            elif f.startswith(CLI) and not both_sides(l):
                gone[f[len(CLI):]].append(norm(l))
    for f, ls in added.items():
        for l in fold_uses(ls):
            if f == LIB:
                if l.strip() and l.strip() not in LIB_FREE:
                    problems.append(f"added to lib.rs: {l.strip()}")
            elif f.startswith(CLI):
                if not both_sides(l) and not cli_added_ok(f[len(CLI):], l):
                    problems.append(f"added outside the library: {f}: {l.strip()}")
            elif f.startswith(APP):
                rel = f[len(APP):]
                if not both_sides(l) and not app_added_ok(rel, l):
                    came[rel].append(norm(l))
    for f, ls in added.items():
        if f.startswith(APP):
            rel = f[len(APP):]
            try:
                origin = git(repo, "show", f"{commit}^:{CLI}{rel}").split("\n")
            except subprocess.CalledProcessError:
                origin = []
            ok = set(use_paths(origin))
            problems += [f"use path not in the origin: {f}: {p}" for p in use_paths(ls) if p not in ok]
        elif f.startswith(CLI):
            ok = set(use_paths(removed.get(f, [])))
            m = module_of(f[len(CLI):])
            problems += [f"use path added in mr-cli: {f}: {p}" for p in use_paths(ls)
                         if p not in ok and p != f"mr_codec::app::{m}::*"]
    for f in removed:
        if f.startswith(CLI):
            rel = f[len(CLI):]
            kept = set()
            for g in (f, APP + rel):
                try:
                    kept |= set(use_paths(git(repo, "show", f"{commit}:{g}").split("\n")))
                except subprocess.CalledProcessError:
                    pass
            origin = git(repo, "show", f"{commit}^:{f}").split("\n")
            problems += [f"use path dropped from both {f} and {APP}{rel}: {p}"
                         for p in sorted(set(use_paths(origin)) - kept)]
    n = 0
    for rel in sorted(set(gone) | set(came)):
        a, b = gone.get(rel, []), came.get(rel, [])
        n += len(a)
        if a == b:
            continue
        sm = difflib.SequenceMatcher(None, a, b, autojunk=False)
        for op, i1, i2, j1, j2 in sm.get_opcodes():
            if op == "equal":
                continue
            for t in a[i1:i2]:
                problems.append(f"removed from {CLI}{rel}, not added in order to {APP}{rel}: {t}")
            for t in b[j1:j2]:
                problems.append(f"added to {APP}{rel}, not removed in order from {CLI}{rel}: {t}")
    return problems, n


def self_test():
    with tempfile.TemporaryDirectory(dir=os.path.join(os.path.dirname(os.path.dirname(
            os.path.abspath(__file__))), "target")) as d:
        def w(p, t):
            os.makedirs(os.path.dirname(os.path.join(d, p)), exist_ok=True)
            open(os.path.join(d, p), "w").write(t)

        def commit(msg):
            git(d, "add", "-A")
            git(d, "commit", "-qm", msg)

        def sub(path, old, new):
            full = os.path.join(d, path)
            t = open(full).read()
            assert old in t, (path, old)
            open(full, "w").write(t.replace(old, new, 1))

        def case(name, edit, want):
            """Apply `edit` on top of the pure move, squash, check, restore."""
            edit()
            commit("edit")
            git(d, "reset", "-q", "--soft", "HEAD~2")
            git(d, "commit", "-qm", "move and " + name)
            p, _ = check(d, "HEAD")
            assert any(want in x for x in p), (name, p)
            git(d, "reset", "-q", "--hard", "pure")

        git(d, "init", "-q")
        git(d, "config", "user.email", "t@example.invalid")
        git(d, "config", "user.name", "t")
        w(CLI + "keys.rs", "//! The keys (spec §3).\nuse crate::common::Failure;\n\n/// See [`read`].\n"
          "pub(crate) fn read() -> u8 {\n    crate::common::x()\n}\n\nfn two() -> u8 {\n    1\n}\n")
        w(CLI + "seat.rs", "//! Seats.\nuse crate::keys::read;\n\npub struct SeatArgs;\n\n"
          "pub fn a() -> u8 {\n    let x = 1;\n    let y = 2;\n    x + y\n}\n")
        w(CLI + "create/shapes.rs", "//! Shapes (E12).\npub fn s() -> u8 {\n    7\n}\n")
        w(LIB, "//! The library.\npub mod card;\npub use card::Card;\n")
        commit("base")
        # The pure move: keys.rs whole (remnant), seat.rs split, create/shapes.rs
        # whole with no remnant (its folder goes).
        w(CLI + "keys.rs", "//! Moved to `mr_codec::app::keys`.\n#[allow(unused_imports)]\n"
          "pub use mr_codec::app::keys::*;\n")
        w(APP + "keys.rs", "//! The keys (spec §3).\nuse crate::app::common::Failure;\n\n/// See `read`.\n"
          "pub fn read() -> u8 {\n    crate::app::common::x()\n}\n\nfn two() -> u8 {\n    1\n}\n")
        w(CLI + "seat.rs", "//! Seats.\n//! `mr`'s part of this module; the rest is `mr_codec::app::seat`.\n"
          "#[allow(unused_imports)]\npub use mr_codec::app::seat::*;\n\npub struct SeatArgs;\n")
        w(APP + "seat.rs", "use crate::app::keys::read;\n\npub fn a() -> u8 {\n    let x = 1;\n"
          "    let y = 2;\n    x + y\n}\n")
        os.remove(os.path.join(d, CLI + "create/shapes.rs"))
        w(APP + "create/shapes.rs", "//! Shapes (E12).\npub fn s() -> u8 {\n    7\n}\n")
        w(APP + "mod.rs", "#![allow(missing_docs)]\n#![allow(clippy::new_without_default)]\npub mod keys;\n")
        w(LIB, "//! The library.\nextern crate self as mr_codec;\npub mod card;\npub use card::Card;\n"
          "#[doc(hidden)]\npub mod app;\n")
        commit("move")
        git(d, "tag", "pure")
        p, n = check(d, "HEAD")
        assert p == [] and n == 17, (p, n)

        case("a changed line", lambda: sub(APP + "keys.rs", "x()\n", "x() + 1\n"), "x() + 1")
        case("a swapped line pair", lambda: sub(APP + "seat.rs", "let x = 1;\n    let y = 2;",
                                                "let y = 2;\n    let x = 1;"), "not added in order")
        case("an edited //! line of a moved file",
             lambda: sub(APP + "keys.rs", "(spec §3)", "(spec §4)"), "spec §4")
        case("a //! line dropped from a moved file",
             lambda: sub(APP + "create/shapes.rs", "//! Shapes (E12).\n", ""), "Shapes (E12)")
        case("a //! line copied into a split file's app/",
             lambda: sub(APP + "seat.rs", "use crate", "//! Seats.\nuse crate"), "//! Seats.")
        case("a deleted lib.rs line", lambda: sub(LIB, "pub use card::Card;\n", ""), "removed from lib.rs")
        case("an added line in the library", lambda: sub(APP + "seat.rs", "    x + y\n",
                                                         "    let z = 0;\n    x + y\n"), "let z = 0;")
        case("an added line in mr-cli", lambda: sub(CLI + "seat.rs", "pub struct SeatArgs;\n",
                                                    "pub struct SeatArgs;\npub fn b() {}\n"),
             "added outside the library")
        case("a deleted line", lambda: sub(APP + "keys.rs", "    1\n", ""), "not added in order")
        case("a line moved to another app file",
             lambda: (sub(APP + "keys.rs", "fn two() -> u8 {\n    1\n}\n", ""),
                      sub(APP + "seat.rs", "pub fn a()", "fn two() -> u8 {\n    1\n}\n\npub fn a()")),
             "not added in order")
        case("a file outside the move", lambda: w("README.md", "x\n"), "file outside the move: README.md")
        case("a remnant header with another text",
             lambda: sub(CLI + "keys.rs", "Moved to", "Now in"), "added outside the library")
        case("an added use line in the library",
             lambda: sub(APP + "seat.rs", "use crate", "use std::collections::HashSet as BTreeSet;\nuse crate"),
             "use path not in the origin")
        case("a deleted use line", lambda: sub(APP + "seat.rs", "use crate::app::keys::read;\n", ""),
             "use path dropped from both")
        case("an added function-local use",
             lambda: sub(APP + "keys.rs", "    crate::app::common::x()", "    use std::io::Read;\n    crate::app::common::x()"),
             "not removed in order")
    print("api-move-check self-test: ok (1 pass case, 15 fail cases)")


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    repo = git(os.getcwd(), "rev-parse", "--show-toplevel").strip()
    problems, n = check(repo, sys.argv[1])
    for p in problems:
        print(p)
    if problems:
        print(f"api-move-check: FAIL ({len(problems)} problems)")
        return 1
    print(f"api-move-check: ok ({n} lines moved, in order)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
