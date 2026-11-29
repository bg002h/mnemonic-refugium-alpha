#!/usr/bin/env python3
"""The J3 plan's plan-owned spec, TRACE and FOLLOWUPS edits (commit 1).

Run from a repo root: python3 planowned.py [--part q|all]. Each edit
asserts its anchor occurs exactly once. Part "q": the three must-decides
(Q1-Q3). Further parts are appended by the lead as sections report.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(".")
SPEC = ROOT / "design/SPEC_refugium_mr1.md"
TRACE = ROOT / "design/TRACE_mr_v0_1.md"
FU = ROOT / "design/FOLLOWUPS.md"


TEXT = {}


def rep(path, old, new, count=1):
    s = TEXT.setdefault(path, path.read_text())
    n = s.count(old)
    assert n == count, f"{path}: {n} occurrences of {old[:80]!r}"
    TEXT[path] = s.replace(old, new)


def rep_in_entry(slug, old, new):
    """Replace `old` (once) inside FOLLOWUPS entry `slug` only."""
    s = TEXT.setdefault(FU, FU.read_text())
    head = f"### `{slug}` "
    assert s.count(head) == 1, f"FOLLOWUPS: entry {slug}: {s.count(head)} headings"
    a = s.index(head)
    b = s.find("\n### ", a + 1)
    b = len(s) if b < 0 else b
    body = s[a:b]
    assert body.count(old) == 1, f"FOLLOWUPS {slug}: {body.count(old)} occurrences of {old[:60]!r}"
    TEXT[FU] = s[:a] + body.replace(old, new) + s[b:]


def part_q():
    # ---- Q1 (mr-fold-j3-r4-renumbered-shape-mapping): r4 I-1's fix (SPEC)
    rep(SPEC,
        "  opening. A set of seats **signs** a path when one of its minimal\n"
        "  signing sets is a subset of it. For the thief's keys `T_c` (the\n",
        "  opening. A set of seats **signs** a path when one of its minimal\n"
        "  signing sets is a subset of it. `member_key_sets` gives each set,\n"
        "  and each path's keys, in the shape's own `@j` (§3 *Shapes*: shape\n"
        "  k ≥ 1 maps its local `@j` to card seats); the triage maps every one\n"
        "  to its card seat, by that shape's mapping, before any comparison\n"
        "  with `T_c`, the gone seats, the surviving seats or <U>, and every\n"
        "  seat, letter and <path> it prints is a card seat's (review r4\n"
        "  I-1). For the thief's keys `T_c` (the\n")
    rep(SPEC,
        "the fewest such seats that, with <U>, sign a path whose opening is now,\n"
        "as `member --for-spend`'s shortfall text gives them: one set's letters\n",
        "the fewest such seats that, with <U>, sign a path whose opening is now,\n"
        "in card seats, in the form `member --for-spend`'s shortfall text uses:\n"
        "one set's letters\n")
    rep(SPEC,
        "> r1 I-5; through `Evaluator::member_key_sets`), the wait and the sweep order, the\n",
        "> r1 I-5; through `Evaluator::member_key_sets`, with each set mapped to\n"
        "> card seats by the shape's mapping (review r4 I-1)), the wait and the sweep order, the\n")
    # ---- Q2 (mr-fold-j3-r4-member-renumbered-paths): Build impact (13), A+
    rep(SPEC,
        "> changes*): their tests change with the J3 build. **Wire change: no.**\n",
        "> changes*): their tests change with the J3 build;\n"
        "> (13) mr-cli `member --for-spend` (`handout::spend_path_lines`,\n"
        "> `share_text`'s shortfall, `handout::single_key_lines_of`, the spend\n"
        "> recipe's per-path lines, and the heir test `handout::heir_shape` /\n"
        "> `handout::heir_shape_hot`, which picks step (3)'s <destination> and\n"
        "> the heir's line, §7a): on a shape k ≥ 1 each key set and seat that\n"
        "> `member_key_sets` gives in the shape's own `@j` is mapped to its card\n"
        "> seat (the shape's mapping, §3 *Shapes*) before it is compared with\n"
        "> the seats the seeds and plates fill (in the heir test, the seeds'\n"
        "> seats and the hot child's seat it sets aside), and every seat these\n"
        "> lines print is a card seat, as their header \"seats in the card's\n"
        "> numbering\" says; the `script:` line, the `member @<j> = card @<i>`\n"
        "> lines, the descriptor and the policy are unchanged (review r4 I-2;\n"
        "> the class FOLLOWUPS `mr-address-compromised-shape-seats` fixed in\n"
        "> `address`; J3 plan must-decide `mr-fold-j3-r4-member-renumbered-paths`,\n"
        "> option A+); row `fj3_member_renumbered_shape_paths`. **Wire change: no.**\n")
    # ---- Q3 (mr-fold-j3-r4-heir-page-destination): Fable's option B
    rep(SPEC,
        "  Run its scans. A late deposit can sit on a retired card: sweep it to\n"
        "  the live card: run `mr member CARD --network NET --shape K --epoch E\n",
        "  Run its scans. A late deposit can sit on a retired card: sweep it off\n"
        "  that card: run `mr member CARD --network NET --shape K --epoch E\n")
    rep(SPEC,
        "  and send it to an address `mr address` gives on the live card, never\n"
        "  to the card that held it (its \\\"migrate on spend\\\" line does not\n"
        "  apply). Retired cards and plates may still hold funds: check before\n",
        "  and send it where that run's step (3) says DESTINATION is: when it\n"
        "  names a wallet of your own (you sign by an heir's path, after the\n"
        "  owner), or offers one \\\"if you are an heir spending after the\n"
        "  owner\\\" (this page's reader is), sweep it there with no change, never\n"
        "  to a card of this set (§7a); when it names only the address `mr\n"
        "  address` gave (you sign on the owner's path, with the other keys),\n"
        "  send it to an address `mr address` gives on the live card, never to\n"
        "  the card that held it (its \\\"migrate on spend\\\" line does not\n"
        "  apply). Retired cards and plates may still hold funds: check before\n")

    # ---- TRACE: fixture RV, rows of Q1 and Q2, the heir page's row (Q3)
    rv = (
        "- RV (review r4 I-1; J3 plan must-decide\n"
        "  `mr-fold-j3-r4-renumbered-shape-mapping`): `mr create --network\n"
        "  testnet --shapes RV.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0\n"
        "  @2=F2r0 --role alice=creator:B --role bob=heir:C --role\n"
        "  carol=cosigner:F --hot-cold-seed --no-other-cards-on-these-paths`\n"
        "  with the tip; `RV.shapes` two blocks: `template\n"
        "  wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`, `slots none`,\n"
        "  `delta-blocks 52560`, and `template\n"
        "  wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`, `slots\n"
        "  none`, `delta-blocks 52560`; the fixture asserts `member … --shape\n"
        "  1` prints \"member @1 = card @2\" and \"member @2 = card @1\" (measured\n"
        "  by the J3 plan: digest `bf51a0595d812e0a`, set id\n"
        "  `bac1e49726d32cad`). <RV's strings> is its strings; RV's @0, @1 and\n"
        "  @2 plates are the plates the `mk encode` commands of its \"kit mk1\n"
        "  plate for seat @0\", \"@1\" and \"@2\" lines print.\n")
    rep(TRACE,
        "  strings and the @2 plate two, each plate given as one quoted value).\n\n**Rows J3 changes**",
        "  strings and the @2 plate two, each plate given as one quoted value).\n" + rv
        + "\n**Rows J3 changes**")
    row_q1 = (
        "| §5f | L23278 | \"A shape's paths are read as `member --for-spend` reads them\" | "
        "(review r4 I-1) RV, `signer@1 --held @0`: exit 0; AT38 \"EMERGENCY. Whoever holds the "
        "signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. "
        "Sweep shape 0 first.\"; the next line \"Whoever holds the signer holding C can also spend "
        "shape 1 now: C alone meets its threshold.\"; \"sweep order: shape 0 and shape 1\"; no AT48 "
        "line for shape 0; AT48 for shape 1 \"you cannot sweep shape 1 now with the seeds you hold. "
        "With F as well (from their holders or the estate), you can sweep it now by its 2 of {B, F} "
        "path.\"; no line holds \"With C\"; (codec) `lost::openings` of RV's shape 1 for card seats "
        "{@1} is now, and for {@0} none | O | FJ3 | fj3_compute_renumbered_shape | |\n")
    row_q2 = (
        "| status, \"Fold J, slice J3\" | L10261 | \"each key set and seat that `member_key_sets` gives "
        "in the shape's own `@j` is mapped to its card seat\" | (review r4 I-2; run what you print) "
        "RV (I-1's fixture), `mr member <RV's strings> --network testnet --shape 1 --epoch 0 --slot 0 "
        "--for-spend --compromised --height H --time T`, then: `--seeds \"<seed B's words>\" --keys "
        "<RV's @1 plate> <RV's @2 plate>`: exit 0, stderr holds \"  path @0, @2: your seeds give 1 of "
        "the 2 signatures it needs; the rest: @2; open now\" and \"  path @1: nothing you gave signs "
        "it: it needs @1; open now\"; `--seeds \"<seed C's words>\" --keys <RV's @0 plate> <RV's @2 "
        "plate>`: exit 0, \"  path @0, @2: nothing you gave signs it: it needs @0, @2; open now\", "
        "\"  path @1: your seeds sign it; open now\" and \"warning: key @1 alone spends now\"; "
        "`--seeds \"<seed F's words>\" --keys <RV's @0 plate> <RV's @1 plate>`: exit 0, no line holds "
        "\"your seeds sign it\" or \"alone spends\"; in all three, no line holds \"the rest: @1\"; "
        "(the heir test, J3 plan must-decide `mr-fold-j3-r4-member-renumbered-paths` option A+) the "
        "same command without `--compromised`: with `--seeds \"<seed C's words>\" --keys <RV's @0 "
        "plate> <RV's @2 plate>`: exit 0, stderr holds \"DESTINATION is an address of a wallet of "
        "your own, never this card's\" and a line starting \"if you are an heir spending after the "
        "owner\"; with `--seeds \"<seed F's words>\" --keys <RV's @0 plate> <RV's @1 plate>`: exit 0, "
        "stderr holds \"DESTINATION is the address `mr address` gave\" and no line starts \"if you "
        "are an heir\" | O | FJ3 | fj3_member_renumbered_shape_paths | |\n")
    rep(TRACE,
        "| P | FJ3 | fj3_recipe_hot_command | |\n",
        "| P | FJ3 | fj3_recipe_hot_command | |\n" + row_q1 + row_q2)
    rep(TRACE,
        "with K = 1 and the H-plate (a plate of S) added to KIT_PLATES, exit 1, stderr starts "
        "\"mr: the mk1 plates are not bound to this card\" | O | FJ3 | fj3_proc_page_heir_chain | |\n",
        "with K = 1 and the H-plate (a plate of S) added to KIT_PLATES, exit 1, stderr starts "
        "\"mr: the mk1 plates are not bound to this card\"; (review r4 I-3; J3 plan must-decide "
        "`mr-fold-j3-r4-heir-page-destination`, option B) the page holds \"sweep it off that card: "
        "run\" and \"or offers one \\\"if you are an heir spending after the owner\\\" (this page's "
        "reader is), sweep it there with no change, never to a card of this set\", and no line holds "
        "\"sweep it to the live card\"; (run what you print) the K = 1 run's stderr holds \"DESTINATION "
        "is an address of a wallet of your own, never this card's\", the K = 0 run's \"DESTINATION is "
        "the address `mr address` gave\", and the page's command on RV (Q1's fixture) with K = 0, "
        "E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height "
        "600000000 --time 1900000000`: exit 0, stderr holds \"DESTINATION is the address `mr "
        "address` gave, or, if you are an heir spending after the owner, an address of a wallet of "
        "your own\" | O | FJ3 | fj3_proc_page_heir_chain | |\n")


def part_f():
    """FOLLOWUPS: the three must-decides decided; Build impact (13)'s line;
    TRACE's Files sentence (plan decision D8)."""
    rep(TRACE,
        "destination rule); codec rows in `crates/mr-codec/tests/fj3_lost.rs`;\n",
        "destination rule); codec rows in `crates/mr-cli/tests/fj3_lost.rs` (they\n"
        "call `mr_codec` directly on cards `mr create` makes: J3 plan decision\n"
        "D8), and `member`'s and the audited readers' rows in\n"
        "`crates/mr-cli/tests/fj3_member.rs`;\n")
    plan = "the J3 plan, branch `plan/fold-j3`, `design/PLAN_build_fold-j3.md` §3.1"
    rep_in_entry(
        "mr-fold-j3-r4-renumbered-shape-mapping",
        "- **Status:** `open`",
        "- **Disposition** (" + plan + " D1; Brian 2026-10-16, \"I agree with your "
        "recommendations\"; `design/agent-reports/plan-fold-j3-mustdecide-opus.md` Q1 A, "
        "`…-mustdecide-fable.md` Q1 B): r4 I-1's fix text verbatim (the *Paths* sentence, "
        "AT48's <letters> \"in card seats\", Build impact (3)'s clause; TRACE fixture RV and row "
        "`fj3_compute_renumbered_shape`), and the Fable architect's plan note: one mapping "
        "helper, `mr_codec::paths::CardSeatMap` through `CardShape::card_seat_map()`, that every "
        "reader of a shape's key sets uses (compare in card seats, evaluate in local seats, "
        "print card seats). RV measured: digest `bf51a0595d812e0a`, set id `bac1e49726d32cad`.\n"
        "- **Status:** `resolved` (the J3 plan, branch `plan/fold-j3`)")
    rep_in_entry(
        "mr-fold-j3-r4-member-renumbered-paths",
        "- **Status:** `open`",
        "- **Disposition** (" + plan + " D2; Brian 2026-10-16; both architects pick A+): Build "
        "impact (13) adopted, extended to the heir test (`handout::heir_shape` / "
        "`heir_shape_hot`, step (3)'s <destination> and the heir line), its `owed-to-build` "
        "line in `mr-fold-j3-build`; TRACE row `fj3_member_renumbered_shape_paths` with the "
        "Fable architect's sentence: the heir test is pinned on plain `--for-spend` runs (with "
        "`--compromised`, `member` skips it: measured, "
        "`design/agent-reports/plan-fold-j3-mustdecide-fable-check.md`).\n"
        "- **Status:** `resolved` (the J3 plan, branch `plan/fold-j3`)")
    rep_in_entry(
        "mr-fold-j3-r4-heir-page-destination",
        "- **Status:** `open`",
        "- **Disposition** (" + plan + " D3; Brian 2026-10-16): the Fable architect's option B: "
        "procedure 7's lead-in reads \"sweep it off that card: run\", and the late deposit goes "
        "where that run's step (3) says DESTINATION is, the both-destinations form to the "
        "heir's own wallet (the page's reader is that heir); TRACE row "
        "`fj3_proc_page_heir_chain` extended with the Fable architect's sentence.\n"
        "- **Status:** `resolved` (the J3 plan, branch `plan/fold-j3`)")
    rep_in_entry(
        "mr-fold-j3-build",
        "  - **Freeze (r4):**",
        "  - **(13)** (added by the J3 plan, must-decide `mr-fold-j3-r4-member-renumbered-paths`, "
        "option A+): mr-cli `member --for-spend` in card seats on a shape k ≥ 1 "
        "(`handout::spend_path_lines`, `share_text`'s shortfall, `handout::single_key_lines_of`, "
        "the spend recipe's per-path lines, and the heir test `handout::heir_shape` / "
        "`heir_shape_hot`), through `CardShape::card_seat_map()`; row "
        "`fj3_member_renumbered_shape_paths`: `owed-to-build`.\n"
        "  - **Freeze (r4):**")


PARTS = {"q": [part_q], "f": [part_f]}

# Section parts: each X-planowned.md's ```python blocks, in order, define
# part_<x>; applied after q and f, in the plan's section order.
SECTIONS = "MLVOGSHKP"
_HERE = pathlib.Path(__file__).resolve().parent
for _x in SECTIONS:
    _f = _HERE / f"{_x}-planowned.md"
    if not _f.is_file():
        continue
    _code = re.findall(r"^```python\n(.*?)^```$", _f.read_text(), re.S | re.M)
    if not _code:
        continue
    exec("\n".join(_code), globals())
    PARTS[_x.lower()] = [globals()[f"part_{_x.lower()}"]]

WR = ROOT / "design/WORDING_REVIEW.md"


def part_w():
    """WORDING_REVIEW: the J3 build plan's new wordings (J3-W127 on)."""
    def w(n, title, prints, spec, source, text):
        return (f"#### J3-W{n} — {title}\n\n- Prints: {prints}\n- SPEC: {spec}\n- Source: {source}\n"
                f"- Status: open\n\n> {text}\n\n")
    help_src = "new (J3 plan, step V, decision V-D2; the spec gives no help line)"
    body = "### J3 build plan (J3-W127 to J3-W136)\n\n"
    body += ("Printed wordings the J3 build plan writes that the spec does not give "
             "(`design/PLAN_build_fold-j3.md`, each step's \"New wordings\"), and the heir page's "
             "text as this plan's Q3 decision rewords it in the SPEC.\n\n")
    body += w(127, "`mr lost-or-stolen --help`: the positional values", "`mr lost-or-stolen --help`",
              "§5f *Invocation*", help_src,
              "The card's mr1 strings, in the order of its chunks, and the ITEMs, in any order: root, hot, card, journal, @<i>, ms1@<i>, signer@<i>, mk1@<i> (<i> a card seat number), or the hot seat's parent by its letter as @<L>, ms1@<L> or signer@<L>")
    body += w(128, "`--destroyed`'s help", "`mr lost-or-stolen --help`", "§5f *Invocation*, *The rule*", help_src,
              "An item you know was destroyed (one ITEM per flag; repeat the flag for each). Name an item lost, stolen, compromised or of unknown fate plain, without this flag")
    body += w(129, "`--root-letters`' help (the verb's)", "`mr lost-or-stolen --help`", "§5f *`--root-letters`*", help_src,
              "The letters this set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named")
    body += w(130, "`--held`'s help", "`mr lost-or-stolen --help`", "§5f *`--held`*", help_src,
              "The seats whose seeds you hold now, as a plate or on a signer of yours (@<i>,@<j>, seats of the positional card), or none. Reads every value up to the next flag, and may be repeated")
    body += w(131, "`--height`'s help (the verb's)", "`mr lost-or-stolen --help`", "§5f *The tip*", help_src,
              "The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`); no tip check runs")
    body += w(132, "`--time`'s help (the verb's)", "`mr lost-or-stolen --help`", "§5f *The tip*", help_src,
              "The tip's median time past, unix seconds (`mediantime` in your node's `bitcoin-cli getblockchaininfo`)")
    body += w(133, "AT43's <path> for a path that needs no key", "`mr lost-or-stolen` stdout, AT43 (no fixture reaches it)",
              "§5f AT43 (<path> \"in the shape summary's words\")", "new (J3 plan, step G, decision G-D3)", "no key")
    body += w(134, "AT43's <path> for a collapsed `thresh`", "`mr lost-or-stolen` stdout, AT43 and AT48 <path>",
              "§5f AT43, AT48 (\"B\", \"2 of {B, C, F}\")", "new (J3 plan, step G, decision G-D3)", "1 of {B, C}")
    body += w(135, "AT43's <path> for an `and` with a `multi`", "`mr lost-or-stolen` stdout, AT43 and AT48 <path>",
              "§5f AT43, AT48", "new (J3 plan, step G, decision G-D3)", "B and 1 of {C, F}")
    body += ("#### J3-W136 — page \"An heir finds a chain in the kit\": the late deposit's destination (changed; supersedes J3-W125's last clause)\n\n"
             "- Prints: `mr procedure an-heir-finds-a-chain-in-the-kit`, `mr --help`\n"
             "- SPEC: §5f procedure 7, as this plan's must-decide Q3 (option B) rewords it\n"
             "- Source: J3 plan must-decide `mr-fold-j3-r4-heir-page-destination` (review r4 I-3; the Fable architect's option B; Brian 2026-10-16)\n"
             "- Status: open\n\n"
             "> sweep it off that card: run `mr member CARD … --for-spend --seeds \"YOUR_SEED\" --keys KIT_PLATES …` … and send it where that run's step (3) says DESTINATION is: when it names a wallet of your own (you sign by an heir's path, after the owner), or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set (§7a); when it names only the address `mr address` gave (you sign on the owner's path, with the other keys), send it to an address `mr address` gives on the live card, never to the card that held it (its \"migrate on spend\" line does not apply).\n\n")
    rep(WR, "## Part B. Wording issues from the J1 and J2 review rounds (open)\n",
        body + "## Part B. Wording issues from the J1 and J2 review rounds (open)\n")


PARTS["w"] = [part_w]


if __name__ == "__main__":
    which = sys.argv[sys.argv.index("--part") + 1] if "--part" in sys.argv else "all"
    fns = [f for k, v in PARTS.items() if which in ("all", k) for f in v]
    for f in fns:
        f()
    for path, text in TEXT.items():
        path.write_text(text)
    print(f"planowned: applied {len(fns)} part(s)")
