# W-14 design §8.8: every count, by its command (r4: builder r3 rows 2.11,
# 2.12, 2.14, 2.15, 6.6 and the per-root `--root-letters` added; r5: the
# role list's other sites (builder r4 row 2.10), "two `--role` values"
# (MD45 (a)) and the j3/j3b journeys the per-plate guardrail re-records
# (MD44 (a), review r1 I7); r6: the later-card runs G30 refuses (builder
# r5 row 6.10, TX5) and the `--heir-card` / "card mode" sites (MD48 (a))).
#
# Usage, from the repository root:
#   python3 -I design/w14-tools/counts.py
# Runs each command with `bash -c` (so GNU grep, never a shell alias) from
# the repository root and prints the §8.8 table rows (What | Command |
# Count | Fate), the command with `|` written `\|` as the table needs. The
# design's §8.8 cells are this output. A command that writes to stderr or
# exits other than 0 or 1 is reported on stderr as ERR.
# What it does not cover: whether a command counts the right thing (each
# row's "What" cell says what it means to count; a reviewer reads them), and
# sites outside this repository (GUI, toolkit manual: rootletters.py).
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..'))
T = 'design/TRACE_mr_v0_1.md'
ROWS = [
    ("Root-mode TRACE rows, FI-2/3/6/7/8/9/10 (data rows; the header row is `| Spec § |`)",
     "for r in 5630,5671 5672,5731 5813,5874 5875,5927 5928,5951 5952,5962 5963,5987; do sed -n ${r}p " + T + " | grep '^| ' | grep -vc '^| Spec § |'; done | paste -sd/",
     "re-quoted; below the changed ones"),
    ("chain vectors (`fi_chain_*`; one is also the filter row below)", "grep '^| ' " + T + " | grep -o 'fi_chain_[a-z0-9_]*' | sort -u | wc -l", "rewritten (walk 2b values, §4.3)"),
    ("mask-reading vectors", "grep '^| ' " + T + " | grep -o 'fi_mask_reading_[a-z0-9_]*' | sort -u | wc -l", "kept as reading vectors (words 1–2); child indexes after the first letter rewritten"),
    ("source vectors", "grep '^| ' " + T + " | grep -oP 'fi_root_source_(coins|dice|pills)_[a-z0-9_]*' | sort -u | wc -l", "D's index rewritten (B's stays)"),
    ("T4m", "grep '^| ' " + T + " | grep -c 'fi_root_t4m_empty_mask_refused'", "deleted; new row: mask 0 accepted"),
    ("mask refusals → warnings", "grep '^| ' " + T + " | grep -oP 'fi_create_root_(t11m_[a-z0-9_]*|disjoint_masks_refused|seeds_letter_in_mask_refused_unless_child)' | sort -u | wc -l", "rewritten as warning rows"),
    ("T6 rows (both mask forms; the root-refusal tail)", "grep '^| ' " + T + " | grep -cP '\\bT6\\b'", "rewritten as warning rows (§8.6, *Which seats are root children*)"),
    ("AT20 rows (`fj2_child_at20_text`, `fi_mr_child_letter_outside_mask_usage`)", "grep '^| ' " + T + " | grep -c 'fj2_child_at20_text\\|fi_mr_child_letter_outside_mask_usage'", "deleted (MD28 (a)); new rows: a letter outside the mask grows"),
    ("successor-index filter rows", "grep '^| ' " + T + " | grep -oP 'fi_(chain|mr_child)_letters_filter_d_at_b_successor_index' | sort -u | wc -l", "deleted (no shared counter)"),
    ("`mr child` default letters", "grep '^| ' " + T + " | grep -c 'fi_mr_child_letters_default_every_mask_letter'", "rewritten (card letters, two levels, C3)"),
    ("rows quoting \"this root makes letters\"", "grep '^| ' " + T + " | grep -c 'this root makes letters'", "re-quoted to G14 (§3.3)"),
    ("AT21 rows", "grep '^| ' " + T + " | grep -cP '\\bAT21\\b'", "deleted (§4.8)"),
    ("T25 / AT26 or AT26b / AT22 rows", "for id in T25 'AT26b?' AT22; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "re-quoted (§4.8); new rows for G21-G24, G27"),
    ("T10 / AT27 rows", "for id in T10 AT27; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "T10: every letter (MD27 (a)); AT27: walked letters (MD27 (d))"),
    ("AT28 / AT29 rows", "for id in AT28 AT29; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "re-quoted (one command per root plate, MD33 (c); AT29's grandchild card, MD36 (a); `--parent -`)"),
    ("rows quoting \"root … made letters\"", "grep '^| ' " + T + " | grep -c 'root … made letters'", "re-quoted to the new index line (§4.6, §4.8)"),
    ("rows quoting \"it makes no other card\"", "grep '^| ' " + T + " | grep -c 'it makes no other card'", "re-quoted (AT26, §4.8)"),
    ("test files quoting \"made letters\"", "grep -rl 'made letters' crates/*/tests --include='*.rs' | wc -l", "texts updated"),
    ("T8 rows quoting \"every letter the plate's mask lists\" / test files", "grep '^| ' " + T + " | grep -c \"every letter the plate's mask lists\"; grep -rl \"every letter the plate's mask lists\" crates/*/tests --include='*.rs' | wc -l", "re-quoted: `--letters`, \"every letter of `--letters`\" (§4.4)"),
    ("rows quoting \"rehearse yearly\" / test files", "grep '^| ' " + T + " | grep -c 'rehearse yearly'; grep -rl 'rehearse yearly' crates/*/tests --include='*.rs' | wc -l", "re-quoted: `--letters` (§4.4; the successor's line per root, §4.8, MD33 (c))"),
    ("rows quoting the root plate's \"first card only\" texts / test files", "grep '^| ' " + T + " | grep -c \"after this first card's sitting\\|first card only (a re-run\\|never give this to\"; grep -rl \"after this first card's sitting\\|first card only (a re-run\\|never give this to\" crates/*/tests --include='*.rs' | wc -l", "re-quoted (§4.8, *The root plate's texts on later cards*)"),
    ("rows quoting the later-card line / test files", "grep '^| ' " + T + " | grep -c 'later cards are addenda or successors'; grep -rl 'later cards are addenda or successors' crates/*/tests --include='*.rs' | wc -l", "re-quoted (§4.8)"),
    ("AT15 / AT16 / AT17 rows", "for id in AT15 AT16 AT17; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "unchanged; new row: AT16's grown form"),
    ("AT41 or AT42 / AT47 rows", "for id in 'AT4[12]' AT47; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "unchanged; new rows: `--grown` in `T_c`, carriers, AT42's grown form, part 1c"),
    ("AT52 / AT72 / AT73 rows", "for id in AT52 AT72 AT73; do grep '^| ' " + T + " | grep -cP \"\\b$id\\b\"; done | paste -sd/", "AT52 re-quoted for `executor` (§2.9); new row: order of the new lines"),
    ("horizon range rows", "grep '^| ' " + T + " | grep -c '31 years\\|11 …\\|… 31\\|horizon_32\\|horizon 32\\|5 bits'", "re-quoted to 11 … 63"),
    ("horizon vector files", "grep -rli horizon crates/mr-codec/tests/vectors | wc -l", "unchanged bytes (MD26 (b)); one decode vector changes meaning (§6.4)"),
    ("floor-flag rows", "grep '^| ' " + T + " | grep -ci 'floor flag'", "re-quoted (the flag is the horizon's high bit)"),
    ("suggested-delta rows (`suggest` / `65,536` or `39,321,600`)", "grep '^| ' " + T + " | grep -c 'suggest'; grep '^| ' " + T + " | grep -c '65,536\\|39,321,600'", "re-quoted"),
    ("test `.rs` files mentioning 65,536", "grep -rl '65,536\\|65536\\|65_536' crates/*/tests --include='*.rs' | wc -l", "updated where the value is the default"),
    ("CLI snapshots mentioning 65,536, of all", "grep -l '65,536\\|65536' crates/mr-cli/tests/snapshots/* | wc -l; ls crates/mr-cli/tests/snapshots | wc -l", "re-recorded"),
    ("Δ-duration rows (\"1 epoch ≈\")", "grep '^| ' " + T + " | grep -c '1 epoch ≈'", "re-quoted to the band (§6.3)"),
    ("printed-date rows", "grep '^| ' " + T + " | grep -c 'opens at\\|≈ 20\\|9 minutes'", "re-quoted to the band"),
    ("CLI snapshots / test `.rs` files holding a \"≈ YYYY-MM-DD\" date", "grep -lP '≈ \\d{4}-\\d\\d-\\d\\d' crates/mr-cli/tests/snapshots/* | wc -l; grep -rlP '≈ \\d{4}-\\d\\d-\\d\\d' crates/*/tests --include='*.rs' | wc -l", "re-recorded / updated"),
    ("test files holding root-window indexes", "grep -rlP '\\b(?!270028\\b)27[0-8],?\\d{3}\\b' crates/*/tests --include='*.rs' | wc -l", "rewritten (`fi2_root.rs` the root one)"),
    ("TRACE rows quoting \"helper\" (§2.2)", "grep '^| ' " + T + " | grep -c 'helper'", "unchanged (`helper` stays, MD10 (a))"),
    ("unknown-role refusal: test `.rs` files / vector files (§2.2; builder r3 row 2.12)", "grep -rl 'cosigner or helper' crates/*/tests --include='*.rs' | wc -l; grep -rl 'cosigner or helper' crates/*/tests/vectors | wc -l", "re-quoted: the six-token list (§2.2)"),
    ("floor-flag refusal: test `.rs` files / vector files (builder r3 row 2.11)", "grep -rl 'ReservedFlag(\"floor\")' crates/*/tests --include='*.rs' | wc -l; grep -rl 'floor_flag\\|floor flag' crates/*/tests/vectors | wc -l", "rewritten: the bit is the horizon's high bit (§6.4); `m4_hdr_vec_floor_flag_refused` (and its manifest entry) becomes a valid header with horizon 52 (`corpus_m4.rs:271-276` writes shape block 0 after the flag; the test's second, truncated header at `m4_header.rs:765-771` stays a refusal)"),
    ("test `.rs` files holding \"11 … 31\" (builder r3 row 2.14)", "grep -rl '11 … 31' crates/*/tests --include='*.rs' | wc -l", "re-quoted: 11 … 63"),
    ("`--root-letters`: TRACE rows / test `.rs` files (MD37 (a); every site §8.11)", "grep '^| ' " + T + " | grep -c -- '--root-letters'; grep -rl -e '--root-letters' -e 'root_letters' crates/*/tests --include='*.rs' | wc -l", "the bare form stays valid, so their commands run unchanged; rows quoting a changed text re-quoted (§8.11); new rows for the per-root form"),
    ("\"the seeds it made\": TRACE rows / test `.rs` files / other test files (snapshots, runs.json) (builder r3 row 2.15)", "grep '^| ' " + T + " | grep -c 'seeds it made'; grep -rl 'seeds it made' crates/*/tests --include='*.rs' | wc -l; grep -rl 'seeds it made' crates/*/tests | grep -vc '\\.rs$'", "re-quoted or re-recorded where they quote the root-plate note or the recipe clause (§4.8)"),
    ("test files quoting the \"has no key\" root tail (builder r3 row 6.6)", "grep -rl 'never generates a seed: on the offline computer' crates/*/tests | wc -l", "re-quoted: `--letters <L>` (§4.4)"),
    ("test files holding the role list `creator|heir|cosigner` (the no-role refusal, the synopsis; builder r4 row 2.10)", "grep -rl 'creator|heir|cosigner' crates/*/tests | wc -l", "re-quoted: the six-token help, refusal and synopsis (§2.2)"),
    ("\"two `--role` values\": test `.rs` files / vector files (MD45 (a))", "grep -rl 'two `--role` values' crates/*/tests --include='*.rs' | wc -l; grep -rl 'two `--role` values' crates/*/tests/vectors | wc -l", "re-quoted: \"for <name> as <role>: list every letter in one value\" (§2.2); new rows: one name, two roles"),
    ("root-mode journeys built on j3 or j3b: `fj2_base/runs.json` entries / test `.rs` files naming `j3()` or `j3b()` / TRACE rows (MD44 (a), I7)", "grep -c '\"j3b\\?\": {' crates/mr-cli/tests/fj2_base/runs.json; grep -rl 'j3()\\|j3b()' crates/mr-cli/tests --include='*.rs' | wc -l; grep '^| ' " + T + " | grep -cP '\\bj3b?\\b'", "re-recorded with `--same-seed`: `multi(2,@0,@1,@2)` over one root's children meets G8 (§2.5)"),
    ("later-card `create` runs that G30 now refuses: test `.rs` files / their lines / TRACE rows (upper bounds; builder r5 row 6.10)",
     "grep -rlE -e '--addendum-to|--supersedes' crates/*/tests --include='*.rs' | wc -l; grep -rhE -e '--addendum-to|--supersedes' crates/*/tests --include='*.rs' | wc -l; grep '^| ' " + T + " | grep -cE -e '--addendum-to|--supersedes'",
     "every `create` run with `--addendum-to` or `--supersedes` gains `--grown none` (or its set's values); TRACE rows that quote a whole later-card command are re-quoted; new rows: G30 and its `none` form"),
    ("`--heir-card` and \"card mode\" (MD48 (a)): spec lines from L10329 / TRACE rows / test `.rs` files naming `--heir-card` / `crates/*/src` lines",
     "awk 'NR>=10329' design/SPEC_refugium_mr1.md | grep -cE -e '--heir-card|card mode'; grep '^| ' " + T + " | grep -cE -e '--heir-card|card mode'; grep -rl -e '--heir-card' crates/*/tests --include='*.rs' | wc -l; grep -rE -e '--heir-card|card mode' crates/*/src | wc -l",
     "the texts that key a card mode on an `heir` role read \"heir or gift\" (§2.2, §8.2, §8.6's row); the rest cross-reference §5c *Heir card modes*, unchanged; new rows: a gift name's mode, one mode for a name with both roles"),
]


def main():
    bad = 0
    for what, cmd, fate in ROWS:
        r = subprocess.run(['bash', '-c', cmd], capture_output=True, text=True, cwd=ROOT)
        if r.returncode not in (0, 1) or r.stderr:
            print('ERR', cmd, r.stderr, file=sys.stderr)
            bad = 1
        val = ' / '.join(x for x in r.stdout.split('\n') if x)
        c = cmd.replace('|', '\\|')
        print(f"| {what} | `{c}` | {val} | {fate} |")
    return bad


if __name__ == '__main__':
    sys.exit(main())
