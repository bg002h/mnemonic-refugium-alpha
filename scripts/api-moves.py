#!/usr/bin/env python3
"""The move table of design/SPEC_mr_codec_api.md (section 6, Appendix P).

Lists every top-level item of each `mr-cli` source file the spec touches,
with its line range at the base commit, and says where it goes: `app/<file>`
(moved into `crates/mr-codec/src/app/<file>`), `stay` (kept in `mr-cli`), or
`-` (a `use` or `mod` line, which the move commits rewrite by rule R-USE).

The STAY sets below are the spec's section 6.2 tables, word for word; the
common.rs set is computed: an item of common.rs moves when a moved item
names it (code or a format string), transitively, unless COMMON_STAY lists
it.

Usage:
  python3 scripts/api-moves.py --base f8f8b786 --write   # writes the TSV
  python3 scripts/api-moves.py --base f8f8b786 --check   # exits 1 on a diff

Needs scripts/api-items built:
  cargo build --offline --locked --manifest-path scripts/api-items/Cargo.toml \
      --target-dir scripts/api-items/target
(it needs `syn` 2.0.119 in the local cargo registry). It
reads the files as they are at --base (git show), never the working tree.
Stdlib only.
"""

import argparse
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ITEMS = os.path.join(ROOT, "scripts", "api-items", "target", "debug", "refugium-api-items")
TSV = os.path.join(ROOT, "design", "mr-codec-api", "moves.tsv")
CLI = "crates/mr-cli/src/"

# Whole files: every item moves.
WHOLE = [
    "create/chainrun.rs", "create/hotrun.rs", "create/kitrun.rs", "create/platelead.rs",
    "create/policy.rs", "create/rootrun.rs", "create/seedrun.rs", "create/shapes.rs",
    "create/sibling.rs", "create/uprun.rs", "verify/parentage.rs", "keys.rs", "vocab.rs",
]
# Split files: every item moves except these (kind, name); an impl block is
# named by its self type, `impl@<start line>` where a file has two.
STAY = {
    "create.rs": {("struct", "CreateArgs"), ("impl", "CreateArgs@351"), ("fn", "shape_flag_order"),
                  ("fn", "parse_hot_record"), ("fn", "parse_hot_key"), ("fn", "parse_hot_parent_fp"),
                  ("fn", "card_order"), ("impl", "DropforCreateArgs")},
    "verify.rs": {("struct", "VerifyArgs"), ("impl", "DropforVerifyArgs"), ("impl", "VerifyArgs"),
                  ("fn", "parse_hot_record"), ("fn", "parse_id"), ("fn", "parse_set_id"),
                  ("fn", "parse_digest")},
    "export.rs": {("struct", "ExportArgs"), ("fn", "parse_child"), ("fn", "parse_epochs"),
                  ("fn", "parse_next"), ("mod", "tests")},
    "address.rs": {("struct", "AddressArgs")},
    "seat.rs": {("struct", "SeedArgs"), ("impl", "std::fmt::DebugforSeedArgs"),
                ("impl", "DropforSeedArgs"), ("fn", "parse_seed_language"), ("struct", "KeyArgs"),
                ("struct", "SeatCheckArgs"), ("fn", "parse_seat_check")},
    "handout.rs": {("struct", "TipArgs"), ("fn", "parse_days"), ("struct", "GuardArgs")},
    "exit_codes.rs": {("mod", "tests")},
}
# export.rs's heir-file code (the OS calls behind `--heir-file`) stays, by name.
EXPORT_HEIR = {
    "HeirKind", "HeirPlan", "heir_plan", "heir_kind_of", "is_socket", "PROC_SELF_FD",
    "PROC_SELF_FDINFO", "fd_access_mode", "anon_pipe_fd", "anon_pipe_inode", "dup_fd",
    "heir_kind_of_dup", "is_fifo", "heir_access", "may_write", "HeirWriteError",
    "From<std::io::Error>forHeirWriteError", "owner", "effective_user", "heir_check",
    "write_heir", "blocking",
}
# root.rs: only this function moves (B2 step 4 gives it the `io` parameter first).
ROOT_MOVES = {("fn", "ask_root_passphrase")}
# common.rs: never moves, whatever names it (clap value parsers, the argv
# helpers, the terminal prompts).
COMMON_STAY = {
    "ChainArgs", "parse_kits_updated", "number", "parse_height", "parse_time", "parse_epoch",
    "parse_slot", "parse_index", "text_not_placeholder", "parse_funded_address",
    "parse_witness_descriptor", "seat_check_positions", "CardString", "RepairString",
    "SiblingCard", "Md1String", "clap::builder::TypedValueParserforRepairString",
    "clap::builder::TypedValueParserforCardString",
    "clap::builder::TypedValueParserforSiblingCard",
    "clap::builder::TypedValueParserforMd1String", "clap_message", "verb_usage",
    "one_value_flag_before", "grammar_names", "REMOVED_FLAGS", "subcommand",
    "card_in_variadic_flag", "arg_position", "value_reason", "ask", "ask_until_empty",
    "ask_secret",
}
# Moved impl blocks that change their self type in the prep commits (B1 step 3).
# Keyed by (file, kind, name): the twin structs of the same name stay.
RENAMED = {
    ("create.rs", "impl", "CreateArgs@335"): "impl CreateRequest",
    ("seat.rs", "impl", "SeatCheckArgs"): "impl SeatCheckRequest",
    ("seat.rs", "impl", "KeyArgs"): "impl KeyRequest",
    ("seat.rs", "impl", "SeedArgs"): "impl SeedView<'_>",
    ("handout.rs", "impl", "TipArgs"): "impl TipRequest",
    ("handout.rs", "impl", "GuardArgs"): "impl GuardRequest",
}
NOTES = {  # keyed by (file, kind, name)
    ("common.rs", "impl", "Report"): "less `fn write`, which B4 makes `ReportWrite::write` in mr-cli",
    ("common.rs", "macro", "thread_local"): "B5: `cfg(test)` becomes `cfg(any(test, debug_assertions))`",
    ("export.rs", "macro", "thread_local"): "B5: `cfg(test)` becomes `cfg(any(test, debug_assertions))`",
    ("export.rs", "fn", "member_skips"): "B5: its `cfg(test)` statement becomes `cfg(any(test, debug_assertions))`",
    ("common.rs", "fn", "read_card_any_network"): "B5: its `cfg(test)` statement becomes `cfg(any(test, debug_assertions))`",
    ("root.rs", "fn", "ask_root_passphrase"): "B2 step 4 gives it `io: &mut dyn Io` first",
}
SUBMODS = {"chainrun", "hotrun", "kitrun", "platelead", "policy", "rootrun", "seedrun",
           "shapes", "sibling", "uprun", "parentage"}


def show(base, rel):
    return subprocess.run(["git", "-C", ROOT, "show", f"{base}:{CLI}{rel}"],
                          check=True, capture_output=True, text=True).stdout


def items(base, rel):
    text = show(base, rel)
    with tempfile.NamedTemporaryFile("w", suffix=".rs", delete=False) as f:
        f.write(text)
        path = f.name
    try:
        out = subprocess.run([ITEMS, path], check=True, capture_output=True, text=True).stdout
    finally:
        os.unlink(path)
    rows = []
    for line in out.splitlines():
        kind, name, start, end, _test, ids = line.split("\t")
        rows.append({"file": rel, "kind": kind, "name": name, "start": int(start),
                     "end": int(end), "ids": set(ids.split(",")) if ids else set()})
    # Two impl blocks of one self type are told apart by their start line.
    seen = {}
    for r in rows:
        if r["kind"] == "impl":
            seen.setdefault(r["name"], []).append(r)
    for name, rs in seen.items():
        if len(rs) > 1:
            for r in rs:
                r["name"] = f"{name}@{r['start']}"
    return rows


def plan(base):
    rows = []
    for rel in ["create.rs", "verify.rs", "export.rs", "address.rs", "seat.rs", "handout.rs",
                "exit_codes.rs", "root.rs"] + WHOLE:
        for it in items(base, rel):
            if it["kind"] == "use" or (it["kind"] == "mod" and it["name"] in SUBMODS):
                it["dest"] = "-"
            elif rel == "root.rs":
                it["dest"] = f"app/{rel}" if (it["kind"], it["name"]) in ROOT_MOVES else "stay"
            elif rel in WHOLE:
                it["dest"] = f"app/{rel}"
            else:
                stay = (it["kind"], it["name"]) in STAY.get(rel, set()) or (
                    rel == "export.rs" and it["name"] in EXPORT_HEIR)
                it["dest"] = "stay" if stay else f"app/{rel}"
            rows.append(it)
    com = items(base, "common.rs")
    names = {i["name"] for i in com if i["kind"] != "use"}
    need = set()
    for it in rows:
        if it["dest"].startswith("app/"):
            need |= it["ids"] & names
    changed = True
    while changed:
        changed = False
        for i in com:
            if i["kind"] == "use" or i["name"] in COMMON_STAY:
                continue
            hit = i["name"] in need or (i["kind"] == "impl" and any(i["name"].endswith(x) for x in need))
            if hit:
                new = (i["ids"] & names) - need
                if new:
                    need |= new
                    changed = True
    for i in com:
        if i["kind"] == "use":
            i["dest"] = "-"
        else:
            hit = i["name"] in need or (i["kind"] == "impl" and any(i["name"].endswith(x) for x in need))
            i["dest"] = "app/common.rs" if hit and i["name"] not in COMMON_STAY else "stay"
        rows.append(i)
    lines = ["file\tkind\tname\tstart\tend\tdest\tnote"]
    for r in rows:
        key = (r["file"], r["kind"], r["name"])
        note = RENAMED.get(key, "")
        if note:
            note = "becomes `" + note + "` (B1 step 3)"
        nkey = (r["file"], r["kind"], r["name"])
        if nkey in NOTES:
            note = (note + "; " if note else "") + NOTES[nkey]
        lines.append("\t".join([r["file"], r["kind"], r["name"], str(r["start"]), str(r["end"]),
                                r["dest"], note]))
    return "\n".join(lines) + "\n"


BUILD_ITEMS = ("cargo build --offline --locked --manifest-path scripts/api-items/Cargo.toml "
               "--target-dir scripts/api-items/target")


def main():
    if not os.path.exists(ITEMS):
        print(f"api-moves: {ITEMS} is missing; build it first, in the repository root:\n"
              f"  {BUILD_ITEMS}", file=sys.stderr)
        return 2
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--write", action="store_true")
    g.add_argument("--check", action="store_true")
    a = ap.parse_args()
    text = plan(a.base)
    if a.write:
        os.makedirs(os.path.dirname(TSV), exist_ok=True)
        with open(TSV, "w") as f:
            f.write(text)
        moved = sum(1 for l in text.splitlines()[1:] if "\tapp/" in l)
        stay = sum(1 for l in text.splitlines()[1:] if "\tstay\t" in l)
        print(f"wrote {TSV}: {moved} items move, {stay} stay")
        return 0
    old = open(TSV).read()
    if old != text:
        print("moves.tsv differs from a fresh run", file=sys.stderr)
        return 1
    print("moves.tsv: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
