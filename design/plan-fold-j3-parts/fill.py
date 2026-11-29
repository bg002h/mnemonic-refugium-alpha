"""The lead's placeholder values (imported by assemble.py)."""
import pathlib, re
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
ITEMTABLE = """| Item | What | Built in | Closing GREEN |
|---|---|---|---|
| **(1)** | the verb `mr lost-or-stolen`, `main.rs`'s verb list and about line, its argument parser | V | G |
| **(2)** | its checks in order, steps 1 to 7, every refusal and exit code, the `--held` and addendum refusals' order, the retired-card warnings and their `hot` line | V | H |
| **(3)** | the codec `lost.rs`: `T_c`, the seeds of an ITEM and of a held seat, carriers and gone seats, the openings, the wait, the sweep order, the live chain's seats, in card seats (Q1) | L | H |
| **(4)** | the triage's lines: the tip line, AT36, AT37 (V); AT38, AT39, AT40, the sweep order, AT41, AT42, the privacy form, AT45, AT46's plain line, AT49, AT51 (O); AT43, the counted-as-gone lines, AT44, the destroyed item lines, AT46's destroyed line, AT50 (G) | V, O, G | H |
| **(5)** | `chain::`'s AT47 (S); AT48, the older-epoch line, "E and S" (H) | S, H | H |
| **(6)** | `mr procedure` and `mr --help`: J3's seven pages, the 27-line list, the help test | P | P |
| **(7)** | "Replacing a seat"'s first paragraph's clause | P | P |
| **(8)** | RPI regenerated from §5c's reworded texts | P | P |
| **(9)** | AT72, AT52 and AT73 in `create`'s and `upgrade`'s kit notes; the golden re-pins; the guard row | K | K |
| **(10)** | `handout::destination_rule`'s (b) and (c) lines | K | K |
| **(11)** | the toolkit manual's `mr` chapter in lockstep | T (step 12) | (toolkit PR) |
| **(12)** | the rows J3 changes (the page rows, the kit re-pins, the destination rule's rows, §7a's five stranded rows) | M, K, P | P |
| **(13)** | `member --for-spend` in card seats on a shape k ≥ 1, the heir test included (Q2) | M | M |
| **(14)** | every other reader of a shape's key sets in card seats (the audit, D4) | M | M |
| **Un-ignore** | `fh_1_help_prints_the_procedure_word_for_word` and `fi_help_prints_the_thirteen_procedures_word_for_word` | P | P |
| **J3-PLAN-OPEN Q2** | step 7 refuses an `mk1@<i>` naming no card seat | V | V |
| **J3-PLAN-OPEN Q3** | `member`'s `script:` line in card seats | M | M |
| **J3-PLAN-OPEN Q7** | `--sibling` on the verb, AT47's letters fresh of it, AT47's line 2a | V, S | S |
| **J3-PLAN-OPEN Q7, the manual** | the toolkit manual's `--sibling` | T (step 12) | (toolkit PR) |
| **J3-PLAN-OPEN Q9** | the destination rule's header, (a) and (b) | K | K |
| **J3 plan review r1 `front` I-1** | AT47's line 2a: its mr1 and md1 clauses; the md1 leg of `fj3_flag_sibling_values` | S, V | S |
| **J3 plan review r1 S I-1** | AT47's letters count the successor's new hot child; AT17's "the hot seat's new child" | S | S |
| **J3 plan review r1 OG I-1** | AT50's seed line at its lowest seat other than the hot seat | G | G |
| **J3 plan review r1 M I-1** | `create`'s slot table and row echo of an addendum's shape 0 in card seats | M | M |
| **J3 plan review r1 L I-1** | an addendum's hot seat and hot entry its own base card's, else its live base card's | L, V | S |
| **J3 plan review r2 HK-tail I-1** | AT48's <path> by G2's `lost::path_key_words`, AT43's walk | H | H |"""
def added():
    rows = re.findall(r"^\| `([a-z][a-z0-9_]+)` \|", (P / "rows.md").read_text(), re.M)
    trace = (P / "trace110.txt").read_text().split()
    return [r for r in rows if r.startswith("fj3_") and r not in trace and r not in ("fj3_compute_renumbered_shape", "fj3_member_renumbered_shape_paths")]
def values():
    ad = added()
    z = (P / "lead-Z1.txt").read_text()
    return {
        "NITEMS": "14",
        "NEWFILES": "`crates/mr-cli/tests/fj3_base/kits.json` (step 1.3's capture).",
        "ITEMTABLE": ITEMTABLE,
        "NADDED": str(len(ad)),
        "ADDEDLIST": ", ".join(f"`{a}`" for a in ad),
        "NROWS": str(110 + 2 + len(ad)),
        "NQ": "9",
        "CITECHECKS": (P / "cites.sh").read_text().rstrip("\n"),
        "NCITES": "thirteen",
        "MKDIRS": " crates/mr-cli/tests/fj3_base",
        "CAPTURE_SUMMARY": "the kit guard's base capture (`fj3_base/kits.json`), ",
        "CAPTURE_MSG": "the kit guard's base capture (fj3_base/kits.json), ",
        "CAPTURE_STEP": (P / "capture-step.md").read_text().rstrip("\n"),
        "NFN": "189",
        "BSUBST": "--subst GM=$G_M --subst GV=$G_V --subst GG=$G_G --subst GS=$G_S --subst GH=$G_H --subst GK=$G_K --subst GP=$G_P",
        "NB": "25",
        "KREGTEST": "31 tests run: 31 passed, 0 skipped",
        "Z1FIND": z,
        "Z1WITH": z[: -len("`owed-to-build`.")] + "`resolved` (bg002h/mnemonic-toolkit PR <TPR>).",
        "QUOTECHECK": "`4140 rows with a Quote column: 3519 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed` (step 1's E blocks then make it 187 / 189)",
    }
