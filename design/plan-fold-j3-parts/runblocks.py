#!/usr/bin/env python3
"""Each GREEN step's run block, generated from one template and the replay.

Usage: python3 runblocks.py <replay log> <replay worktree>
Writes /scratch/code/shibboleth/mr-j3-parts/run-<X>.md for each step X:
the commands (touch lines, the edits, the step's generator commands, the
eight gate commands, the checker, the commit) and the expected output
measured by the replay (its trial.sh log and target/gate/g<X>.log).
"""
import pathlib
import re
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
ORDER = "MLVOGSHKP"
NUM = {x: i for i, x in enumerate(ORDER, start=2)}
TITLE = {
    "M": "member --for-spend and every other verb in card seats",
    "L": "the codec lost.rs",
    "V": "mr lost-or-stolen, its checks and the triage frame",
    "O": "the verdict and the plain-item lines",
    "G": "the destroyed items, carriers and gone seats",
    "S": "AT47, the successor command",
    "H": "AT48, the older-epoch line and E and S",
    "K": "kit notes, the destination rule and the hot-device recipe's rows",
    "P": "the pages, the root procedures and the help tests",
}
TOUCH = {
    "V": "mkdir -p crates/mr-cli/src/lost_or_stolen\n"
         "touch crates/mr-cli/src/lost_or_stolen.rs crates/mr-cli/src/lost_or_stolen/triage.rs "
         "crates/mr-cli/src/lost_or_stolen/verdict.rs crates/mr-cli/src/lost_or_stolen/gone.rs "
         "crates/mr-cli/src/lost_or_stolen/succ.rs crates/mr-cli/src/lost_or_stolen/sweep.rs\n",
}
VEC = ("m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json "
       "m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json "
       "m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json "
       "m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json "
       "m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json "
       "m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json")
PRE = {
    "K": ("cargo build --locked --all-targets > target/gate/K-build0.log 2>&1; echo \"build exit $?\"\n"
          "mkdir -p target/gate/vectors-K\n"
          "./target/debug/mr vectors --out target/gate/vectors-K > target/gate/vectors-K.log 2>&1; echo \"vectors exit $?\"\n"
          f"for f in {VEC}; do cp \"target/gate/vectors-K/$f\" \"crates/mr-codec/tests/vectors/$f\"; done\n"
          f"(cd crates/mr-codec/tests/vectors && sha256sum {VEC})\n"
          "for f in target/gate/vectors-K/*; do cmp -s \"$f\" \"crates/mr-codec/tests/vectors/${f##*/}\" || echo \"drift ${f##*/}\"; done\n"
          "git status --short crates/mr-codec/tests/vectors | wc -l\n"),
    "P": ("python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.txt; echo \"fold-j exit $?\"\n"
          "sha256sum crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt\n"
          "wc -l crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt\n"),
}
POST = {
    "K": ("bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/K-regtest.log 2>&1; echo \"regtest exit $?\"\n"
          "grep -E '^ +Summary' target/gate/K-regtest.log\n"),
    "P": ("grep -cE '^ +PASS \\[.*(fh_1_help_prints_the_procedure_word_for_word|fi_help_prints_the_thirteen_procedures_word_for_word)$' target/gate/P.log\n"
          "python3 scripts/fold-i-identity.py --check; echo \"fold-i identity exit $?\"\n"
          "python3 scripts/fold-j1-identity.py --check; echo \"fold-j1 identity exit $?\"\n"),
}
GATE = """cargo build --locked --all-targets > target/gate/$L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$L.log
python3 scripts/trace-quote-check.py
python3 - "$S" target/gate/$L.log <<'PY'
import re, sys
order = "MLVOGSHKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j3.md").read()
t = t[t.index("\\n| Row | File | Home | Kills |\\n|---") + 1:]
t = t[: t.index("\\n\\n")]
home = dict(re.findall(r"^\\| `([a-z][a-z0-9_]+)` \\| `[a-z0-9_]+\\.rs` \\| ([A-Z]) \\|", t, re.M))
lines = open(log).read().splitlines()
fails = {re.sub(r".*\\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +FAIL \\[", l)}
ran = {re.sub(r".*\\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +(PASS|FAIL) \\[", l)}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
later = sorted(f for f in fails if f in home and order.index(home[f]) > order.index(s))
missing = sorted(r for r in home if r not in ran)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("later rows failing:", len(later))
print("rows that did not run:", missing or "none")
print("step-ok" if not bad_old and not other and not missing else "step-FAIL")
PY
"""


def blocks(log):
    """Each GREEN step's lines of the trial log, by letter."""
    out, cur = {}, None
    for l in log.splitlines():
        m = re.match(r"^== GREEN ([A-Z])$", l)
        if m:
            cur = m.group(1)
            out[cur] = []
            continue
        if cur:
            out[cur].append(l)
    return out


QUOTE = "<QUOTELINE>"


def main():
    global QUOTE
    QUOTE = sys.argv[3] if len(sys.argv) > 3 else QUOTE
    log = pathlib.Path(sys.argv[1]).read_text()
    w = pathlib.Path(sys.argv[2])
    bs = blocks(log)
    for x in ORDER:
        b = [l for l in bs[x] if not re.search(r": OK \(", l)]
        pe = next(l for l in b if l.startswith("plan-edits: applied"))
        gate_start = next(i for i, l in enumerate(b) if l.startswith("build exit"))
        pre_out = [l for l in b[: gate_start] if not l.startswith("plan-edits")]
        g = b[gate_start:]
        nx = next(l for l in g if l.startswith("nextest exit"))
        summ = next(l.strip() for l in g if "Summary" in l)
        summ = re.sub(r"\[ *[0-9.]+s\] ", "[…] ", summ)
        quote = QUOTE
        ck = [l for l in g if l.startswith(("rows homed", "other failing", "later rows"))]
        n = NUM[x]
        s = f"#### Step {n}'s run\n\n"
        if x in TOUCH:
            s += "First the new files:\n\n```sh\n" + TOUCH[x] + "```\n\n"
        s += ("The edits" + (" and the step's generator" if x in PRE else "") + ":\n\n```sh\n"
              f"python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step {x}\n" + PRE.get(x, "") + "```\n\n")
        s += f"Expected: `{pe}`"
        if pre_out:
            s += ", then exactly these lines (measured):\n\n```text\n" + "\n".join(pre_out) + "\n```\n\n"
        else:
            s += ".\n\n"
        s += f"Then the gate and the step checker:\n\n```sh\nS={x}; L={x}\n" + GATE + POST.get(x, "") + "```\n\n"
        s += ("Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, "
              f"`doctest exit 0`, `{nx}`, then `{summ}` (the time in brackets varies), then `{quote}`, then the checker's\n\n"
              "```text\n" + "\n".join(ck) + "\nrows that did not run: none\nstep-ok\n```\n\n")
        if x in POST:
            post_out = []
            if x == "K":
                post_out = ["regtest exit 0", "<KREGTEST>"]
            if x == "P":
                post_out = ["2", "fold-i identity exit 0", "fold-j1 identity exit 0"]
            s += "and then, from the step's last commands:\n\n```text\n" + "\n".join(post_out) + "\n```\n\n"
        s += ("(all measured by the plan's replay, §7). Any other line: stop and ask (§6). Then write "
              f"`target/gate/{x}-msg.txt` with your file-editing tool:\n\n```text\n"
              f"GREEN {x}: fold J slice J3, {TITLE[x]}\n\n"
              f"Plan design/PLAN_build_fold-j3.md step {n}.\n<Summary line of target/gate/{x}.log>\n"
              "checker: step-ok\n```\n\n"
              "(your session's attribution lines last), and commit:\n\n```sh\n"
              "git add -A crates scripts design\n"
              "git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo \"unexpected: $?\"\n"
              f"git commit -F target/gate/{x}-msg.txt\n```\n\n"
              "Expected: `unexpected: 1` (every change is under `crates/`, `scripts/` or `design/`), then the commit.\n")
        (P / f"run-{x}.md").write_text(s)
        print(x, pe, "|", summ)


if __name__ == "__main__":
    main()
