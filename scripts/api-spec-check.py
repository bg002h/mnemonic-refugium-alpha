#!/usr/bin/env python3
"""Resolves the citations of design/SPEC_mr_codec_api.md against the base.

  python3 scripts/api-spec-check.py --base f8f8b786 --tests <nextest list file>

Checks, at --base (git show, never the working tree):
  - every `<file>.rs` the spec names exists under crates/ (by its path, or
    by its last components under crates/*/src or crates/*/tests);
  - every line number cited after a file (`foo.rs` L12, L30-L41, or
    `foo.rs:item` (L12-L30)) is inside that file, and prints the line;
  - every existing test the spec names (a backticked snake_case name that
    the --tests list holds as a last path segment, or a name the spec says
    is a test) resolves: names in KNOWN_TESTS must be in the list, and the
    new tests (T1-T12, PAR-1 to PAR-9) must not be;
  - the counts the spec gives for moves.tsv match moves.tsv.
`--tests` is the output of `cargo nextest list --workspace` at the base.
Exits 1 on any miss. Stdlib only.
"""

import argparse
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.join(ROOT, "design", "SPEC_mr_codec_api.md")
KNOWN_TESTS = [
    "m13a_fold_r4_single_writer_source_scan", "m13a_fold_r5_single_writer_source_scan",
    "m12_fold_usage_error_closed_list", "m13a_fold_r5_single_writer_scan_bites",
    "fi_root_no_fixture_list_or_feature_in_src", "m11_fold_report_debug_redacted",
    "m13a_fold_r2_ignored_signal_stays_ignored",
    "pr54_sitting_passphrase_with_no_reads_nothing_from_stdin",
    "pr54_sitting_empty_passphrase_value_is_no_passphrase", "seats_lines_skip_hot_seat",
    "shapes_canonical_order", "jf2_n2_remedy_lines_once_on_terminal",
    "pr51_item9_hot_on_names_other_child_text", "pr51_item9_search_passes_over_text",
]
NEW_TESTS = [
    "api_scripted_ask_reads_one_line", "api_scripted_ask_until_empty",
    "api_scripted_ask_until_empty_at_end", "api_scripted_ask_secret_is_ask",
    "api_scripted_heir_file_refused", "api_report_printed_order", "api_outcome_renders_failure",
    "api_create_owner_heir", "api_export_owner_heir", "api_address_owner_heir",
    "api_export_heir_file_refused", "api_parity_create_owner_heir", "api_parity_verify_restore",
    "api_parity_export_restore", "api_parity_address_restore", "api_parity_create_hot_child",
    "api_parity_create_needs_keys", "api_parity_verify_against_empty",
    "api_parity_verify_plates_swapped", "api_parity_verify_wrong_digest",
    "api_verify_digest_upper_case",
]


def git(*a):
    return subprocess.run(["git", "-C", ROOT] + list(a), check=True, capture_output=True,
                          text=True).stdout


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    ap.add_argument("--tests", required=True)
    a = ap.parse_args()
    files = [f for f in git("ls-tree", "-r", "--name-only", a.base).split() if f.endswith(".rs")]
    text = open(SPEC).read()
    bad = []

    def resolve(name):
        # The spec's short names are mr-cli's (its section 1 says so), then
        # its tests', then any one file of that name.
        for p in (name, "crates/mr-cli/src/" + name, "crates/mr-cli/src/create/" + name,
                  "crates/mr-cli/" + name, "crates/mr-cli/tests/" + name):
            if p in files:
                return p
        hits = [f for f in files if f.startswith("crates/") and
                (f.endswith("/src/" + name) or f.endswith("/tests/" + name))]
        return hits[0] if len(hits) == 1 else None

    # A file token, then the line numbers that follow it in the same clause.
    tok = re.compile(r"`?((?:crates/[\w./-]+|[\w-]+(?:/[\w-]+)*)\.rs)(?::[\w]+)?`?")
    cites = 0
    for m in tok.finditer(text):
        name = m.group(1)
        path = resolve(name)
        if path is None:
            if not name.startswith(("app/", "scripts/", "crates/mr-codec/src/app", "crates/mr-codec/src/api",
                                    "crates/mr-codec/tests/api", "crates/mr-cli/tests/api_parity",
                                    "crates/mr-cli/src/terminal", "crates/mr-cli/src/request",
                                    "crates/mr-cli/src/io")) and name not in (
                    "api.rs", "api_parity.rs", "terminal.rs", "request.rs", "io.rs", "mod.rs", "lib_stub.rs",
                    "cli_stub.rs", "<file>.rs", "x.rs", "all.rs", "app/mod.rs"):
                bad.append(f"no such file at the base: {name}")
            continue
        rest = text[m.end():m.end() + 160]
        stop = re.search(r"[;)]|`[\w/-]+\.rs", rest)
        seg = rest[:stop.start()] if stop else rest
        lines = None
        for n in re.findall(r"L(\d+)(?:-L(\d+))?", seg):
            if lines is None:
                lines = git("show", f"{a.base}:{path}").split("\n")
            for x in n:
                if x:
                    cites += 1
                    k = int(x)
                    if not 1 <= k <= len(lines):
                        bad.append(f"{path}: L{k} is past the end ({len(lines)} lines)")
                    else:
                        print(f"{path}:{k}: {lines[k - 1].strip()[:100]}")
    listed = set()
    for l in open(a.tests):
        parts = l.split()
        if len(parts) >= 2:
            listed.add(parts[-1].rsplit("::", 1)[-1])
    for t in KNOWN_TESTS:
        if t not in listed:
            bad.append(f"test not at the base: {t}")
        if t not in text:
            bad.append(f"KNOWN_TESTS lists a test the spec does not name: {t}")
    for t in NEW_TESTS:
        if t in listed:
            bad.append(f"a new test's name is taken at the base: {t}")
        if t not in text:
            bad.append(f"NEW_TESTS lists a test the spec does not name: {t}")
    rows = [l.split("\t") for l in open(os.path.join(ROOT, "design", "mr-codec-api", "moves.tsv"))][1:]
    moved = sum(1 for r in rows if r[5].startswith("app/"))
    stay = sum(1 for r in rows if r[5] == "stay")
    if f"{moved} items move, {stay} stay" not in text:
        bad.append(f"the spec's move counts are not moves.tsv's ({moved} move, {stay} stay)")
    for b in bad:
        print("MISS:", b)
    print(f"api-spec-check: {cites} line citations, {len(KNOWN_TESTS)} tests at the base, "
          f"{len(NEW_TESTS)} new names, {len(bad)} misses")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
