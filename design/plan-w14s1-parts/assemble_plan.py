#!/usr/bin/env python3
"""Assemble design/PLAN_build_w14-stage1.md from the parts (the lead's).

Usage: python3 assemble_plan.py <out plan path>
Reads this folder: head.md, items.md, decisions.md, open.md, tests.md,
step0.md, tail.md, table.json, legends.json, blocks/<X>.md, recheck.sh,
countrow.py, stage1steps.py (for step 1's text only). Every count and
expected line it writes is the lead's measurement (homes.json, the
measure logs) or the replay's (filled in by the lead after it).
"""
import json
import pathlib
import re
import sys

P = pathlib.Path(__file__).parent
PLAN = "design/PLAN_build_w14-stage1.md"


def r(n):
    return (P / n).read_text()


def blocks(x):
    return (P / "blocks" / f"{x}.md").read_text().rstrip("\n") + "\n"


def nblocks(x):
    return len(re.findall(r"^#### Edit ", blocks(x), re.M))


TABLE = json.load(open(P / "table.json"))
LEG = json.load(open(P / "legends.json"))
HOMES = {}
for n, f, h, k in TABLE:
    HOMES.setdefault(h, []).append(n)
ORDER = "WHCPL"
SUMMARY = {"RED": "4301 tests run: 4125 passed, 176 failed, 34 skipped",
           "W": "4301 tests run: 4158 passed, 143 failed, 34 skipped",
           "H": "4301 tests run: 4173 passed, 128 failed, 34 skipped",
           "C": "4301 tests run: 4194 passed, 107 failed, 34 skipped",
           "P": "4301 tests run: 4279 passed, 22 failed, 34 skipped",
           "L": "4301 tests run: 4301 passed, 34 skipped"}
LATER = {"W": 143, "H": 128, "C": 107, "P": 22, "L": 0}
QUOTE_AFTER = "4219 rows with a Quote column: 3596 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed"
RUNS_AFTER = "764 printed-command rows (listed \"printed\"): 163 run a printed command, 600 run nothing printed, 1 name a test not found; 601 misses: 0 new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed \"not printed\"; 0 stale rows entries; advisory check: 793 rows flagged (137 by their quote, 210 by a run note, 404 by a hint, 493 by their test), 0 not listed; 0 unparsed"
QUOTE_BASE = "4215 rows with a Quote column: 3594 quote spec text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new, 214 allowlisted); 0 stale allowlist entries; 0 unparsed"
RUNS_BASE = "762 printed-command rows (listed \"printed\"): 128 run a printed command, 601 run nothing printed, 33 name a test not found; 634 misses: 0 new, 634 allowlisted; 0 stale allowlist entries; 24 rows listed \"not printed\"; 0 stale rows entries; advisory check: 783 rows flagged (137 by their quote, 195 by a run note, 395 by a hint, 464 by their test), 0 not listed; 0 unparsed"
FILES = {"D": 8, "R": 33, "E": 4, "W": 11, "H": 9, "C": 4, "P": 14, "L": 4, "B": 1, "T": 2}

ITEMROWS = [
    ("(1)", "mr-codec `bip85.rs`: `grown`, `grown_probe`, `GROWN_BASE`, `GROWN_WINDOW`, `GrownMiss`, T3g, G18; `chain` and `chain_probe` removed; every caller (`child.rs`, `rootrun.rs`, `root.rs` `base`) and test helper one letter at a time", "1 (D: the skeleton), W", "W"),
    ("(2)", "the four fold J bases re-captured under walk 2b and `stage1rebase.py`; the 21 walk 2b tests rewritten (two retired)", "1 (1.3, R), W", "L"),
    ("(3)", "mr-codec `header.rs`: the horizon's 6 bits (5, then the high bit), the floor-flag refusal removed; \"11 to 63\"; `--horizon` 11 … 63 on `create` and `upgrade`; the doc comments", "H", "H"),
    ("(4)", "the header corpus: the three vectors, `horizon_10`'s text, the manifest (step 1), `corpus_m4.rs` (H); the 7 horizon tests", "1 (R), H", "H"),
    ("(5)", "`t8_line`, `root_rehearsal_line`, `has_no_key_root_tail` name `--letters`; RPI's four sections copied from §5c", "C", "P"),
    ("(6)", "the per-root `--root-letters` on `create` and `mr lost-or-stolen` (`RootLetters`, the parser's two reasons, refusals 1 to 4, the union, AT28 and the successor's rehearsal line per root, part 1b per value, the texts, `fold_j_pages.in`), the API stubs and `api-stub-check.sh`", "1 (D), P", "L"),
    ("(7)", "the later-card line per root on every card of a set with a root, with `--grown none` (`KitCard::later_card_roots`)", "L", "L"),
    ("(8)", "G31's root clause on every later-card run", "L", "L"),
    ("(9)", "`--grown none` on `create` (a later card) and `mr lost-or-stolen`; `CreateRequest::grown`", "1 (D), P", "P"),
    ("(10)", "the toolkit manual's `mr` chapter in lockstep", "T (step 8)", "(toolkit PR)"),
    ("(11)", "TRACE: the 74 W14S1 rows (70 and the plan's 4) GREEN; the 24 stranded rows re-quoted, their 25 entries dropped; the rewritten tests; the two filter rows retired; the W14S1 count row", "1 (E), every GREEN", "L"),
    ("`w14s1-runs-owed`", "the 32 owed run lines: gone at RED, each item closed at its row's home", "1 (E)", "L"),
    ("`api-stub-check-extern-crate-dup`", "the duplicate line dropped (D16)", "P", "P"),
]

STEPDESC = {
    "W": ("walk 2b", "Build impact **(1)**, and with step 1.3's bases item **(2)**: `bip85::grown` and `grown_probe` replace the stub (walk 2b: every letter's search starts at `BASE(coin)`; T3g, G18; D8's two `Error::Bip85` texts); `chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`, `ROOT_WINDOW` and `Error::RootChainExhausted` are removed; `root::base` reads `GROWN_*`; `create`'s root children (`rootrun.rs`) and `mr child` (`child.rs`, every mask letter's child, so the fact \"its fingerprint is this root's child <M>\" reads the whole mask) take one letter at a time; the test helpers move to `grown` (D3); `m9_guard`'s every-variant list loses `RootChainExhausted`."),
    "H": ("the horizon's high bit", "Build impact **(3)** and **(4)**: `header.rs` writes `y & 31` in 5 bits then `y >> 5` in 1 bit (refusing `y > 63`, \"horizon {y} does not fit 6 bits\") and reads both under the field name \"horizon\", the value refused below 11 once both parts are read; the floor-flag refusal goes (`Error::ReservedFlag` and `RESERVED_FLAG_REFUSAL` stay); `HorizonTooSmall` reads \"11 to 63\"; `create` refuses `--horizon` above 63 with §7's text; the `--horizon` help of `create`, `upgrade`, `CreateRequest` and the API stub reads \"11 … 63\"; the doc comments that named the floor flag name the high bit; `corpus_m4.rs` writes the three new vectors and renames the floor vector (D4)."),
    "C": ("every printed `mr child --check` names `--letters`", "Build impact **(5)**: `error::t8_line` and `root_rehearsal_line` take root <n>'s letters (`chain_text::letters_csv` of its mask) and print `--letters <letters>`; their callers (`rootrun.rs`, `kits.rs`) pass them; `has_no_key_root_tail` prints `--letters <L>`; RPI's four sections copied whole from §5c (D6: the header and eight places)."),
    "P": ("the per-root `--root-letters` and `--grown none`", "Build impact **(6)** and **(9)**: `chain_text::parse_root_letters` returns `(Option<usize>, BTreeSet<u8>)` with its two reasons; `chain_text::root_letters` runs refusals 1 to 4; `GrownValue`, `parse_grown`, `GROWN_TWICE`, `GROWN_VALUE`, `GROWN_HELP`; `create --root-letters` and `--grown` and `mr lost-or-stolen`'s, repeatable (`[N:]L,…`, `none`); `rootrun::step1` runs the refusals (D9) and returns `Option<RootLetters>`; `chainrun::prelude` and `ChainRun::root_letters`; AT87c, AT26b, AT28, the successor's rehearsal line, AT21 option (2), part 1b, AT47's root line, AT34, AT87, the gone seat's <why> and AT47's line 10 in their stage-1 texts; `lost.rs` reads the union; the API stubs and `api-stub-check.sh` (D16); `fold_j_pages.in` regenerated from §5e and §5f (D6)."),
    "L": ("the later-card line on every card of a set with a root, and G31", "Build impact **(7)** and **(8)**: `error::later_card_line` takes the roots and their lists and prints §5e's text (`this set has <N> <root|roots>: … `<root values> --grown none`, …`); `kits.rs` prints it in a `--root` run as before and, through `KitCard::later_card_roots`, in a later-card run without `--root -` given `--root-letters`, right after the block table; `chain_text::g31_root_values` printed by `chainrun::prelude` on every later-card run, right after AT26b."),
}
STEPNUM = {"W": 2, "H": 3, "C": 4, "P": 5, "L": 6}
EXTRA = {
    "P": ("python3 -I scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.log 2>&1; echo \"pages exit $?\"\n"
          "sha256sum crates/mr-codec/src/fold_j_pages.in\n"
          ,
          "`pages exit 0`; the SHA-256 `{{PAGESSHA}}  crates/mr-codec/src/fold_j_pages.in`; "),
}


def table_md():
    out = ["| Row | File | Home | Kills |", "|---|---|---|---|"]
    for n, f, h, k in TABLE:
        out.append(f"| `{n}` | `{f}` | {h} | {kills(k)} |")
    return "\n".join(out)


def kills(k):
    k = k.replace("|", "\\|")
    # legend ids to <sec>.<id>
    def norm(t):
        t = t.strip()
        m = re.fullmatch(r"([A-Z])-(M?[0-9A-Z]+)", t)
        if m:
            return f"{m.group(1)}.{m.group(2)}"
        m = re.fullmatch(r"([GPKV])([0-9]+)", t)
        if m:
            return f"{m.group(1)}.{m.group(2)}"
        m = re.fullmatch(r"X([0-9]+)", t)
        if m:
            return f"X.{m.group(1)}"
        return t
    if k.startswith("none"):
        return k
    return ", ".join(norm(t) for t in k.split(","))


def legends_md():
    out = []
    names = {"A": "section A (walk 2b, the horizon)", "G": "section G (the fold J guards)", "C": "section C (`--letters`)",
             "P": "section P (`create`'s parser and refusals)", "K": "section K (`create`'s per-root texts)",
             "S": "section S (AT47)", "V": "section V (`mr lost-or-stolen`'s texts, the J3 pages)"}
    for sec, items in LEG.items():
        out.append(f"**{names[sec]}**")
        out.append("")
        for i, t in items:
            if t in ("n/a",) or t.startswith("no src mutation"):
                continue
            ii = i if not re.fullmatch(r"[GPKV][0-9]+", i) else i[1:]
            out.append(f"- **{sec}.{ii}** {t}")
        out.append("")
    out.append("**the lead's** (the rows no section rewrote: the 12 spec-reading tests, the two corpus gates, `fj2_t21_hot_seat_only_kept`)")
    out.append("")
    X = [
        ("X.1", "`crates/mr-codec/src/root_procedures.in`: `   ran: a re-run at this sitting uses the same one` -> `… the same root`"),
        ("X.2", "`crates/mr-codec/src/fold_j_pages.in`: \"Adding a person (addendum)\"'s first line, `at a free` -> `at a fresh`"),
        ("X.3", "`fold_j_pages.in`: \"Replacing a seat\"'s first line, `keeps its number and` -> `keeps its numbers and`"),
        ("X.4", "`fold_j_pages.in`: `Something is lost or stolen: move nothing yet.` -> `… move nothing now.`"),
        ("X.7", "`fold_j_pages.in`: `(also when it is lost and you treat it as` -> `… you see it as`"),
        ("X.8", "`fold_j_pages.in`: `only when you are certain no one has it or` -> `… sure …`"),
        ("X.9", "`fold_j_pages.in`: `Pre-print three pages at the front of the journal.` -> `Print three pages …`"),
        ("X.10", "`root_procedures.in`: `To tell the plates apart, run` -> `To tell plates apart, run`"),
        ("X.11", "`crates/mr-codec/src/corpus_m4.rs`: `m4_hdr_vec_horizon_63`'s `&[\"w14s1_hdr_horizon_vectors\"]` -> `&[\"w14s1_hdr_horizon_six_bits\"]`"),
        ("X.12", "`crates/mr-codec/src/app/create.rs:4368`: `if !kept_root.is_empty() {` -> `if true {`"),
    ]
    for i, t in X:
        out.append(f"- **{i}** {t}")
    return "\n".join(out)


RUNS44 = [
    ("fi_checklist_t8_line", "C", "dropped: runs its T8 command"),
    ("fi_create_root_has_no_key_tail", "C", "dropped: runs the tail's `mr child --network testnet --letters D`"),
    ("fi_kits_creator_notes_t8_destroy_history_off_wipe_lines", "C", "dropped: runs its T8 command"),
    ("fi_kits_named_lines_identical_with_and_without_passphrase", "C", "dropped: runs the rehearsal line on each card"),
    ("fi_kits_root_rehearsal_line", "C", "dropped: runs the rehearsal line"),
    ("fj2_at22_privacy_replacement_runs", "P", "dropped: runs AT28 taken from the printed line"),
    ("fj2_root_letters_no_seat", "P", "dropped: runs RSA's AT28 command"),
    ("fj2_proc_later_cards_text", "K", "dropped: runs its two `mr procedure` commands"),
    ("fj2_t21_at28_addendum", "K", "dropped: runs AT28's command"),
    ("fj3_at66_completed_by_refusals", "V", "dropped: runs AT66's `mr lost-or-stolen` taken from the page"),
    ("fj2_at21_without_root_letters", "P", "kept: option (2) is partial-command advice (run again with the values); the test follows it, which definition 2 cannot judge"),
    ("fj2_flag_root_letters_values", "P", "kept: a flag row pinning AT21's text; AT21's commands run in `fj2_at21_option1_runs` and `fj2_at21_option2_runs`"),
    ("fj2_flag_root_with_later_card", "P", "kept: a refusal-text row; option (1) runs in `fj2_at21_option1_runs`, option (2) is partial advice"),
    ("fj2_root_letters_every_kit_line", "P", "kept: AT26b is partial advice (\"run `create` again with its values\")"),
    ("fj2_root_letters_printed_back", "P", "kept: AT26b, as above"),
    ("fj3_at47_text_carry_over", "S", "kept: a text row; its command runs in `fj3_at47_runs_carry_over`"),
    ("fj3_at47_hk_text", "S", "kept: a text row; `fj3_at47_hk_runs` runs it"),
    ("fj3_at47_hn_text", "S", "kept: a text row; `fj3_at47_hn_runs` runs it"),
    ("fj3_at47_hs_text", "S", "kept: a text row; `fj3_at47_hs_runs` runs it"),
    ("fj3_at47_root_line", "S", "kept: a text row; `fj3_at47_root_line_runs` and `w14s1_at47_root_line_last_value` run it"),
    ("fj3_at47_fate_triggers", "S", "kept: which seats and flags AT47's command holds; the forms run in the `*_runs` rows"),
    ("fj3_at47_r_sources", "S", "kept: as `fj3_at47_fate_triggers`"),
    ("fj3_at47_root_line_conditions", "S", "kept: as `fj3_at47_fate_triggers`"),
    ("fj3_od_at43_reads_e_s", "S", "kept: the test runs the printed `mr member` command (exit 0), which definition 2 does not judge a run (known limit)"),
    ("fj3_od_at43_compromised_older_epoch", "S", "kept: as `fj3_od_at43_reads_e_s`"),
    ("fj3_destroyed_root_letters_rerun", "V", "kept: partial-command advice (\"run this again adding …\"), followed on the row's own command"),
    ("fj2_proc_list_and_help", "—", "kept: the build does not edit its test (it reads the spec)"),
    ("fj2_proc_page_replacing_a_seat", "—", "kept: as above"),
    ("fj3_proc_list_and_help", "—", "kept: as above"),
]


def runs44():
    out = ["### 4.4 The runs lint: the 29 allowlisted rows the build changes, and the owed lines", "",
           "Decided (D11): 10 lines dropped, 19 kept. Measured after step 1: `trace-runs-check.py` 0 new, 0 stale.", "",
           "| Row | Section | Decision |", "|---|---|---|"]
    for n, s, d in RUNS44:
        out.append(f"| `{n}` | {s} | {d} |")
    out += ["",
            "The 32 owed lines of FOLLOWUPS `w14s1-runs-owed` go at step 1 (D12). Nine (P) rows put",
            "`[\"<row>\", \"runs nothing printed\"]` in place (the lint cannot judge their runs, which take",
            "the advised words from the printed text into the row's own command): `w14s1_at26b_values`,",
            "`w14s1_at34_text`, `w14s1_at87_text`, `w14s1_at87c_text`, `w14s1_g31_printed_back`,",
            "`w14s1_gone_seat_why_root_letters`, `w14s1_later_card_line_later_card`,",
            "`w14s1_proc_restoring_later_cards`, `w14s1_root_letters_needed_text`. Every other owed row is",
            "judged a run. `scripts/trace-runs-rows.txt` gains `w14s1_part1b_value_order` (\"printed\", the",
            "plan's added row, which runs AT47's command), `fj2_kit_later_card_line_and_at31` (\"printed\":",
            "its re-quote holds \"as printed\" and its test runs the line's `mr lost-or-stolen`) and \"not",
            "printed\" lines for rows whose new text trips the advisory check but which are about no command",
            "`mr` prints (the three output guards, `fj3_at48_not_gone`, `w14s1_root_letters_refusal_order`,",
            "`w14s1_grown_twice_refused`, and the others E's blocks give, each named in its block)."]
    return "\n".join(out)


def green(s):
    num, letter = STEPNUM[s], s
    title, items = STEPDESC[s]
    rows = sorted(HOMES.get(s, []))
    extra_cmd, extra_exp = EXTRA.get(s, ("", ""))
    n = nblocks(s)
    run = (f"python3 scripts/plan-edits.py {PLAN} --step {s}\n" + extra_cmd +
           f"cargo build --locked --all-targets > target/gate/{s}-build.log 2>&1; echo \"build exit $?\"\n"
           f"cargo fmt --check > target/gate/{s}-fmt.log 2>&1; echo \"fmt exit $?\"\n"
           f"cargo clippy --locked --all-targets -- -D warnings > target/gate/{s}-clippy.log 2>&1; echo \"clippy exit $?\"\n"
           f"RUSTDOCFLAGS=\"-D warnings\" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/{s}-rustdoc.log 2>&1; echo \"rustdoc exit $?\"\n"
           f"cargo test --locked --doc > target/gate/{s}-doctest.log 2>&1; echo \"doctest exit $?\"\n"
           f"cargo nextest run --locked --no-fail-fast > target/gate/{s}.log 2>&1; echo \"nextest exit $?\"\n"
           f"grep -E '^ +Summary' target/gate/{s}.log\n"
           f"python3 scripts/trace-quote-check.py | tail -1\n"
           f"python3 scripts/trace-runs-check.py | tail -1\n"
           f"python3 design/w14-tools/stage1steps.py {s} target/gate/{s}.log\n")
    nexit = "0" if s == "L" else "100"
    later = LATER[s]
    exp = (f"Expected: `plan-edits: applied {n} edit(s) of step {s} to {FILES[s]} file(s)`; " + extra_exp +
           f"`build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`; `nextest exit {nexit}`; "
           f"`{SUMMARY[s]}`; the two TRACE lines `{QUOTE_AFTER}` and `{RUNS_AFTER}` (unchanged since step 1); then "
           f"`rows homed at or before {s} that fail: none`, `other failing tests: none`, `later rows failing: {later}`, "
           f"`rows that did not run: none`, `step-ok`. Any other output: stop and ask (§6).")
    commit = (f"git add -A crates scripts design\n"
              f"git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo \"unexpected: $?\"\n"
              f"git commit -F target/gate/{s}-msg.txt\n")
    msg = (f"GREEN {s}: W-14 stage 1, {title}\n\nPlan design/PLAN_build_w14-stage1.md, step {num}: edits {s}1-{s}{n}.\n\n"
           f"<the Summary line of target/gate/{s}.log>\n<the checker's last line>\n")
    return f"""### Step {num}: GREEN {s}, {title} (letter {s})

#### Items

{items}

#### Rows homed here

{len(rows)} tests (§4.3, Home {s}): {", ".join(f"`{x}`" for x in rows)}.

#### The run

```sh
{run}```

{exp} Then:

```sh
{commit}```

`git status --short` lists only staged paths under `crates/`, `scripts/` and
`design/` (`unexpected: 1`). `target/gate/{s}-msg.txt` (written with your
file-editing tool, its two placeholders filled from the logs, the
attribution lines of your session's system reminder last):

```text
{msg}```

#### The edits of step {num} (letter {s})

{blocks(s)}"""


def step1():
    return f"""### Step 1: RED (the skeleton, the re-captured bases, every row, TRACE)

One commit. It adds the skeleton (letter **D**, §3.1 D2), the four fold
J bases re-captured under walk 2b and `fj1_guard.rs`'s values (1.3), every
W14S1 row's test, every existing test the build rewrites, the shared
fixtures, the header corpus files and the steps' checker (letter **R**),
the TRACE row texts and the lint lists (letter **E**), and TRACE's W14S1
count row (1.5); it changes no behaviour of `mr` (measured: the base's
suite on the skeleton alone is the base's). Its edit blocks are in §8;
apply them only with the commands below, in this order.

**1.1 New files.**

```sh
mkdir -p crates/mr-cli/tests/w14s1_common
touch crates/mr-cli/tests/w14s1_cli.rs crates/mr-cli/tests/w14s1_common/mod.rs crates/mr-codec/tests/w14s1_codec.rs crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_42_high_bit.json crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_52_high_bit.json crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_63.json design/w14-tools/stage1steps.py
```

**1.2 The skeleton** (edits D1 to D{nblocks("D")}, §8):

```sh
python3 scripts/plan-edits.py {PLAN} --step D
cargo build --locked --all-targets > target/gate/d-build.log 2>&1; echo "build exit $?"
```

Expected: `plan-edits: applied {nblocks("D")} edit(s) of step D to {FILES["D"]} file(s)`; `build exit 0`.

**1.3 The fold J bases under walk 2b** (Build impact (2); §3.1 D5; spec
§11.1's recipe, word for word): each base is captured at its fold J commit
with walk 2b's loop (`stage1probe.py a`), in a scratch clone outside
`/tmp`, then `stage1rebase.py` checks the four SHA-256s and rewrites
`fj1_guard.rs`'s 18 values. The clones' directory must be new.

```sh
B=/scratch/cache/w14s1-build-clones
test ! -e $B && mkdir -p $B && echo clones-dir-new
W=$(pwd)
for x in fj1:4fc748a6 fj2:77f65997 fj3:9f1fdba0; do n=${{x%%:*}}; c=${{x##*:}}; git clone -q --shared --no-checkout /scratch/code/shibboleth/mnemonic-refugium $B/$n && git -C $B/$n checkout -q --detach $c && (cd $B/$n && python3 -I $W/design/w14-tools/stage1probe.py a); done
(cd $B/fj1 && FJ1_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj1 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj1_capture_base$/)' > $B/fj1.log 2>&1; echo "fj1 capture exit $?")
(cd $B/fj2 && FJ2_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj2 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj2_capture_base$/)' > $B/fj2.log 2>&1; echo "fj2 capture exit $?")
(cd $B/fj3 && FJ3_CAPTURE=1 CARGO_TARGET_DIR=$B/target-fj3 cargo nextest run --locked -p mr-cli --run-ignored all -E 'test(/(^|::)fj3_capture_kit_base$/)' > $B/fj3.log 2>&1; echo "fj3 capture exit $?")
grep -hE '^ +Summary' $B/fj1.log $B/fj2.log $B/fj3.log | sed -E 's/^ +Summary \\[ *[0-9.]+s\\] //'
cp $B/fj1/crates/mr-cli/tests/fj1_base/runs.json crates/mr-cli/tests/fj1_base/runs.json
cp $B/fj1/crates/mr-cli/tests/fj1_base/cards.json crates/mr-cli/tests/fj1_base/cards.json
cp $B/fj2/crates/mr-cli/tests/fj2_base/runs.json crates/mr-cli/tests/fj2_base/runs.json
cp $B/fj3/crates/mr-cli/tests/fj3_base/kits.json crates/mr-cli/tests/fj3_base/kits.json
sha256sum crates/mr-cli/tests/fj1_base/runs.json crates/mr-cli/tests/fj1_base/cards.json crates/mr-cli/tests/fj2_base/runs.json crates/mr-cli/tests/fj3_base/kits.json
python3 -I design/w14-tools/stage1rebase.py
```

Expected: `clones-dir-new` (if the directory exists: stop and ask); `probe
a applied` three times; `fj1 capture exit 0`, `fj2 capture exit 0`, `fj3
capture exit 0`; {{{{CAPTURES}}}}; the four SHA-256s of spec §11.1, in this order
`6a276545f346866ecbd274c0878a23671429c99fa7464a1af2ded942bd4c4879`,
`df7dda221100d9ae8619ae66eef1353095a2af225ad8cd2534d03df508b83ebe`,
`b7225955f4a0f13de74e0797322843e0927bb84eb9c23f12da5fbc366adc994a`,
`d06519e591799825d3c2ee029ac8778afcc173404543c6cb2e5e428de45d9786`; then
`stage1rebase: 4 bases match; fj1_guard.rs: 18 values walk 2b's`. Never
re-capture after this commit.

**1.4 The tests** (edits R1 to R{nblocks("R")}, §8: the 74 rows, the
rewritten tests, the two retired tests deleted, `w14s1_common`, both
crates' `all.rs` lines, the header corpus files, the checker):

```sh
python3 scripts/plan-edits.py {PLAN} --step R
git rm -q crates/mr-codec/tests/vectors/m4_hdr_vec_floor_flag_refused.json && echo floor-vector-removed
```

Expected: `plan-edits: applied {nblocks("R")} edit(s) of step R to {FILES["R"]} file(s)`; `floor-vector-removed`.

**1.5 TRACE and the lint lists** (edits E1 to E{nblocks("E")}, §8: the
re-quoted rows, the rows whose Rule text the build's tests read, the two
retired rows, the four rows the plan adds, the runs and quote lists;
§4.4), then the W14S1 count row (it counts the W14S1 rows of TRACE's own
table by Kind and retires the two filter rows from FI-2 and FI-3):

```sh
python3 scripts/plan-edits.py {PLAN} --step E
python3 - <<'PY'
{r("countrow.py").rstrip()}
PY
grep -cE '\\| W14S1 \\| w14s1_[a-z0-9_]+ \\|' design/TRACE_mr_v0_1.md
```

Expected: `plan-edits: applied {nblocks("E")} edit(s) of step E to {FILES["E"]} file(s)`; {{{{COUNTROW}}}}; then `74`.

**1.6 Checks, then the RED run.**

```sh
cargo build --locked --all-targets > target/gate/red-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/red-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/red-rustdoc.log 2>&1; echo "rustdoc exit $?"
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
cat crates/mr-cli/tests/w14s1_cli.rs crates/mr-codec/tests/w14s1_codec.rs | grep -oE '^fn w14s1_[a-z0-9_]+\\(\\)' | sort | uniq -d
cat crates/mr-cli/tests/w14s1_cli.rs crates/mr-codec/tests/w14s1_codec.rs | grep -cE '^fn w14s1_[a-z0-9_]+\\(\\)'
cargo nextest run --locked --no-fail-fast > target/gate/red.log 2>&1; echo "red exit $?"
grep -E '^ +Summary' target/gate/red.log
python3 - target/gate/red.log <<'PY'
import re, sys
t = open("{PLAN}").read()
t = t[t.index("\\n| Row | File | Home | Kills |\\n|---") + 1:]
t = t[: t.index("\\n\\n")]
table = set(re.findall(r"^\\| `([a-z][a-z0-9_]+)` \\|", t, re.M))
name = lambda l: re.sub(r".*\\) ", "", l).strip().split("::")[-1]
lines = open(sys.argv[1]).read().splitlines()
fails = {{name(l) for l in lines if re.match(r"^ +FAIL \\[", l)}}
print("table rows:", len(table), "failing:", len(fails))
print("failing tests the table does not hold:", sorted(fails - table) or "none")
print("table rows passing at RED:", sorted(table - fails) or "none")
PY
```

Expected: `build exit 0`; `fmt exit 0`; `clippy exit 0`; `rustdoc exit 0`;
`{QUOTE_AFTER}`; `{RUNS_AFTER}`; the `uniq -d` line prints nothing; `74`;
`red exit 100`; `{SUMMARY["RED"]}` (N0 + 72 run: the 74 rows less the
two retired tests); `table rows: 178 failing: 176`; `failing tests the
table does not hold: none`; `table rows passing at RED:
['fj2_t21_hot_seat_only_kept', 'w14s1_hdr_cards_unchanged_at_31_or_less']`
(the first asserts a line is absent, which the base does not print
either; the second checks files step 1 itself writes: both by design,
§4.3). Any other passing row: stop and ask (its test does not check its
rule).

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/red-msg.txt
```

`git status --short` lists only staged paths under `crates/`, `scripts/`
and `design/` (`unexpected: 1`). `target/gate/red-msg.txt` (written with
your file-editing tool, the attribution lines last):

```text
RED: W-14 stage 1 (spec §11.1)

Plan design/PLAN_build_w14-stage1.md, step 1: edits D1-D{nblocks("D")} (the
skeleton), the fold J bases re-captured under walk 2b (stage1rebase.py),
edits R1-R{nblocks("R")} (every W14S1 row, the rewritten tests, the fixtures,
the corpus files, the checker), edits E1-E{nblocks("E")} (TRACE, the lint
lists), the W14S1 count row.

<the Summary line of target/gate/red.log>
table rows passing at RED: the two of §4.3
```
"""


def main():
    out_path = pathlib.Path(sys.argv[1])
    items = "\n".join(f"| **{a}** | {b} | {c} | {d} |" if a.startswith("(") else f"| {a} | {b} | {c} | {d} |" for a, b, c, d in ITEMROWS)
    parts = []
    parts.append(r("head.md"))
    parts.append(r("items.md").replace("{{ITEMROWS}}", items))
    parts.append(r("decisions.md"))
    parts.append(r("open.md"))
    t = r("tests.md")
    t += "\n### 4.3 The row table\n\nOne line per test the build writes or changes (178): the 176 that fail at RED and the two rewritten tests that pass there by design (step 1.6). **Home** is the GREEN step after which it passes (§4.2); **Kills** names the one-line mutations of §4.5 it fails under (measured on the lead's build).\n\n"
    t += table_md() + "\n\n" + runs44() + "\n\n### 4.5 The mutations\n\nEach is one line of `crates/*/src` (`path:line: old -> new`), applied alone on the lead's build, the rows that name it run alone, each seen FAIL, then reverted. Line numbers are the build's final tree's.\n\n" + legends_md() + "\n"
    parts.append(t)
    rc = r("recheck.sh").rstrip("\n")
    s0 = r("step0.md").replace("{{RECHECK}}", rc).replace("{{NRECHECK}}", str(len(rc.split("\n"))))
    s0 = s0.replace("{{ND}}", str(nblocks("D"))).replace("{{NE}}", str(nblocks("E"))).replace("{{NOPEN}}", "0")
    s0 = s0.replace("{{BASESUMMARY}}", "4229 tests run: 4217 passed, 12 failed, 34 skipped").replace("{{BASEQUOTE}}", QUOTE_BASE).replace("{{BASERUNS}}", RUNS_BASE)
    parts.append(s0)
    parts.append(step1())
    for s in ORDER:
        parts.append(green(s))
    parts.append(r("step7.md").replace("{{BBLOCKS}}", blocks("B")))
    parts.append(r("step8.md").replace("{{TBLOCKS}}", blocks("T")).replace("{{NT}}", str(nblocks("T"))))
    parts.append(r("step9.md"))
    parts.append(r("tail.md"))
    parts.append("## 8. Step 1's edit blocks\n\n### 8.1 The skeleton (letter D)\n\n" + blocks("D") + "\n### 8.2 The tests (letter R)\n\n" + blocks("R") + "\n### 8.3 TRACE and the lint lists (letter E)\n\n" + blocks("E"))
    text = "\n".join(p.rstrip("\n") + "\n" for p in parts)
    fp = P / "fill.json"
    if fp.exists():
        for k, v in json.load(open(fp)).items():
            text = text.replace("{{" + k + "}}", v)
    out_path.write_text(text)
    left = sorted(set(re.findall(r"\{\{[A-Z0-9]+\}\}", text)))
    print(f"assemble: {len(text.splitlines())} lines; placeholders left: {left}")


if __name__ == "__main__":
    main()
