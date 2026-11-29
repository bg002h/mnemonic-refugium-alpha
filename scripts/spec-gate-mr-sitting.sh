#!/usr/bin/env bash
# spec-gate-mr-sitting.sh — machine checks for design/SPEC_mr_sitting.md (W1).
#
# Usage: scripts/spec-gate-mr-sitting.sh [SPEC] [ERRATA]
#   SPEC   default design/SPEC_mr_sitting.md
#   ERRATA default design/SPEC_ERRATA_mr_v0_1.md (only its entries from "## E79" on)
#   RW_REPO env: refugium-wallet checkout for `rw:` cites
#           (default /scratch/code/shibboleth/refugium-wallet)
# Run from the mr repository root. Exit 0 = every check passed; 1 = a miss.
#
# Checks:
#  1. every durable cite FILE@COMMIT:Lnnnn[-mmmm] resolves (git show COMMIT:FILE; range inside the file);
#  2. every §16 quote (Q rows) occurs, whitespace-normalised, inside its cited lines;
#  3. every §17 code symbol (K rows) occurs inside its cited lines (mr master 4e927cc7);
#  4. every Q<n>/K<n> the text names is a row of §16/§17;
#  5. every printed-text id ST-… is defined once in the §15 table and every id the text names is defined;
#  6. every TRACE row of §18.2 has a non-empty expected cell, names are unique, and every ms_… name
#     the text names is a row;
#  7. re-runs design/refugium-os-tools/sitting_vectors.py and compares its output with §9.6's block;
#  8. phase 0 (§14, `create --root-record`): every ST-RR text of §15 is named in §14; every ms_rr_ row
#     is in §14.8's coverage map and every name there is a row; §14.2's fields read and fields
#     parsed-not-read are I2 keys of §5's grammar and, with the hot block's keys, are all of them;
#     every row of §14.6's table says "not printed" or names an ST-RR text; §21 has phase 0's build
#     order paragraph naming items 1a and 16.
#  9. B48 (§14.9, `mr child` asks a failing letter's own passphrase): ST-C-01, ST-C-03 and ST-C-04
#     are named in §14.9; the ms_child_pass_ rows and ms_child_words_end_text agree with §14.8's map;
#     each of ST-RR-15 … ST-RR-18 names its K text, and each span it changes (``` X ``` reads ``` Y ```)
#     occurs in that K's cited lines as often as the row says (once; twice for "one in each form"),
#     with Y not X; each of the four is a §14.6 row naming its K text and its caller's K; §21 has
#     item 19 and the build order names it; §22 marks STOP-5 ruled by B48.
# 10. B49 (§14.10, texts a run cannot tell): ST-C-05 … ST-C-19 are each defined once, each is named once
#     in §14.10's table (one row, the ST id in its last cell, naming its K row), starts with a K text and
#     each span it changes (``` X ``` reads ``` Y ```) occurs, whitespace-normalised, in that K's cited
#     lines as often as the row says (once per span; ST-C-06 and ST-C-15 have two spans), X not Y; every
#     ms_stop7_ row is in §14.8's map and every name there is a row; §21 has item 20 and the build order
#     names it; §22 marks STOP-6 and STOP-7 ruled by B49.
# 11. fold r1, phase-0 loop (review-w1-phase0-r1 I-3, I-4, I-5, I-8): ST-RR-19 is an E text, exit 1, its flags
#     are create.rs flags at 4e927cc7, and is named in §14.4 and §14.7; rows ms_rr_hot_search_refused and
#     ms_rr_remint_grown_passphrase exist, are in §14.8's map and carry their commands; §14.2's tie rule and
#     the tie case are present; §19's G_RS_REHEARSAL_BASE sentence reads "unchanged" and fj3_kits.rs@4e927cc7
#     L355, L388-394, L590-597 are as it says; §21 item 16 names ST-RR-19.
#     Does NOT check: that hot search with a root-made parent really refuses at 4e927cc7 (it cannot run:
#     `--root-record` does not exist there); that the row commands pass.
# 12. B51 (B29 narrowed to the creator's own grown key): the architect's change list (§8.4, §8.5, §10, §5,
#     §11.2 step 3, §12.3, ST-PP-05, row ms_sit_grown_passphrase, STOP-10 stands, STOP-11 ruled, §14.4's
#     note) is present, whitespace-normalised, and the old texts are gone.
#     Does NOT check: that every other mention of a grown seed's passphrase agrees (a reviewer reads them);
#     that the build asks no passphrase for those keys (the rows, at build).
# 13. fold r1, sitting loop (review-w1-sitting-r1 I-1 … I-10, architect Q2): the ruled texts are present
#     (§9.5, §8.3 with Q35-Q37 (checked by check 2 against root.rs@4e927cc7), §13.1-13.3, §2.1, §3.3, §4.3,
#     §7.1, §12.2, §21), ST-PLAN-27, ST-V-07, ST-CL-01 and ST-CL-02 read as ruled, the new rows exist and
#     the old texts are gone; at 4e927cc7 `parse_cli`, `card_out_of_variadics`, `record_order` exist, K10's
#     `spec coins vector` is a 237-flip input with tail 0aaa…, and `prlimit --memlock=8388608 true` exits 0.
#     Does NOT check: that `preamble` and `run_with_input` can be split out of `run`; the mlockall/worker probe (the
#     architect ran it); that any new row's command passes (`mr-sitting` does not exist at 4e927cc7).
# Does NOT check (B49): that the new wording is right (STOP-9, STOP-10); that every shipped text of the
# class was found (grep of mr master 4e927cc7 and of the toolkit manual at 9069ad83); the manual lines of
# §14.10's last paragraph (toolkit repo); the line wrap of a changed procedure sentence.
# Does NOT check (B48): that §14.9's walk matches child.rs beyond the cited symbols; that no existing
# test asserts a whole stderr or the unread stdin of a `mr child` run with a failing letter; the
# toolkit manual lines of §21 item 19.
# Does NOT check: whether a text is well worded or the right decision; whether a TRACE expectation is
# achievable (the build's RED/GREEN does); cites of the coordinator status file (rulings are cited by
# number); rw cites when RW_REPO lacks the commit (reported as a miss).
set -euo pipefail
SPEC="${1:-design/SPEC_mr_sitting.md}"
ERRATA="${2:-design/SPEC_ERRATA_mr_v0_1.md}"
RW_REPO="${RW_REPO:-/scratch/code/shibboleth/refugium-wallet}"
export SPEC ERRATA RW_REPO
python3 -I - <<'PY'
import os, re, subprocess, sys
spec_path, errata_path, rw = os.environ["SPEC"], os.environ["ERRATA"], os.environ["RW_REPO"]
spec = open(spec_path, encoding="utf-8").read()
errata = open(errata_path, encoding="utf-8").read()
i = errata.find("## E79")
errata_tail = errata[i:] if i >= 0 else ""
misses = []
def miss(m):
    misses.append(m); print("MISS:", m)
cache = {}
def lines_of(rwflag, path, commit):
    key = (rwflag, path, commit)
    if key not in cache:
        repo = rw if rwflag else "."
        r = subprocess.run(["git", "-C", repo, "show", f"{commit}:{path}"], capture_output=True)
        cache[key] = r.stdout.decode("utf-8", "replace").split("\n") if r.returncode == 0 else None
    return cache[key]
def norm(s):
    return " ".join(s.split())
CITE = re.compile(r"(rw:)?([A-Za-z0-9_./-]+\.[a-z]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?")
def span(m):
    rwf, path, commit, a, b = m.group(1), m.group(2), m.group(3), int(m.group(4)), int(m.group(5) or m.group(4))
    ls = lines_of(bool(rwf), path, commit)
    if ls is None:
        miss(f"cite {m.group(0)}: {path} not at {commit}"); return None
    if not (1 <= a <= b <= len(ls)):
        miss(f"cite {m.group(0)}: range outside 1-{len(ls)}"); return None
    return ls[a-1:b]
# 1. cites
n_cites = 0
for src, text in (("spec", spec), ("errata", errata_tail)):
    for m in CITE.finditer(text):
        n_cites += 1
        span(m)
print(f"cites checked: {n_cites}")
# tables
def table_rows(prefix_re):
    out = []
    for ln in spec.split("\n"):
        if re.match(r"^\| " + prefix_re + r" \|", ln):
            cells = [c.strip() for c in ln.strip().strip("|").split(" | ")]
            out.append(cells)
    return out
# 2. quotes
qrows = table_rows(r"Q\d+")
for cells in qrows:
    qid, cite, text = cells[0], cells[1], " | ".join(cells[2:])
    m = CITE.fullmatch(cite)
    if not m:
        miss(f"{qid}: cite not durable: {cite}"); continue
    s = span(m)
    if s is not None and norm(text) not in norm(" ".join(s)):
        miss(f"{qid}: quote not at {cite}: {text[:60]}")
print(f"quotes checked: {len(qrows)}")
# 3. symbols
krows = table_rows(r"K\d+")
for cells in krows:
    kid, cite, sym = cells[0], cells[1], " | ".join(cells[2:])
    m = CITE.fullmatch(cite)
    if not m:
        miss(f"{kid}: cite not durable: {cite}"); continue
    if m.group(3) != "4e927cc7":
        miss(f"{kid}: not cited at mr master 4e927cc7")
    s = span(m)
    if s is not None and sym not in "\n".join(s):
        miss(f"{kid}: symbol {sym!r} not at {cite}")
print(f"symbols checked: {len(krows)}")
# 4. Q/K references
qdef = {c[0] for c in qrows}; kdef = {c[0] for c in krows}
for m in re.finditer(r"(?<![A-Za-z0-9])(?<!RS )(?<!r2 )([QK]\d+)(?![0-9])", spec):
    t = m.group(1)
    if (t[0] == "Q" and t not in qdef) or (t[0] == "K" and t not in kdef):
        miss(f"reference {t} has no row")
# 5. text ids
strows = table_rows(r"ST-[A-Z]+-[0-9A-Za-z]+")
ids = [c[0] for c in strows]
dups = {x for x in ids if ids.count(x) > 1}
for d in sorted(dups):
    miss(f"text id {d} defined more than once")
for c in strows:
    if len(c) < 3 or not c[2]:
        miss(f"text id {c[0]} has no text")
defined = set(ids)
body_refs = set(re.findall(r"ST-[A-Z]+-[0-9A-Za-z]+", spec))
for r in sorted(body_refs - defined):
    miss(f"text id {r} used but not defined in §15")
table_lines = {ln for ln in spec.split("\n") if re.match(r"^\| ST-", ln)}
rest = "\n".join(ln for ln in spec.split("\n") if ln not in table_lines)
unused = sorted(defined - set(re.findall(r"ST-[A-Z]+-[0-9A-Za-z]+", rest)))
print(f"text ids: {len(defined)} defined; not named outside the table (warning only): {', '.join(unused) or 'none'}")
# 6. TRACE rows
trows = table_rows(r"ms_[a-z0-9_]+")
names = [c[0] for c in trows]
for d in sorted({x for x in names if names.count(x) > 1}):
    miss(f"TRACE row {d} twice")
for c in trows:
    if len(c) != 4 or not c[3].strip():
        miss(f"TRACE row {c[0]} has no expected cell")
for r in sorted(set(re.findall(r"\bms_[a-z0-9_]*[a-z0-9]\b", spec)) - set(names)):
    miss(f"TRACE name {r} named but not a row")
print(f"TRACE rows: {len(trows)}")
# 8. phase 0
def section(title_re, text=spec):
    m = re.search(r"^(#+) " + title_re + r".*?$", text, re.M)
    if not m:
        return None
    lvl = len(m.group(1))
    rest = text[m.end():]
    n = re.search(r"^#{1,%d} " % lvl, rest, re.M)
    return rest[: n.start()] if n else rest
p0 = section(r"14\. Phase 0")
if p0 is None:
    miss("phase 0: no '## 14. Phase 0' section")
else:
    rr_defined = sorted(x for x in defined if x.startswith("ST-RR-"))
    for x in rr_defined:
        if x not in p0:
            miss(f"phase 0: text {x} is defined in §15 but not named in §14")
    rr_rows = {n for n in names if n.startswith("ms_rr_")}
    cov = section(r"14\.8 ") or ""
    in_map = set(re.findall(r"`(ms_rr_[a-z0-9_]+)`", cov))
    for r in sorted(rr_rows - in_map - {"ms_rr_handback_reader"}):
        miss(f"phase 0: row {r} is not in §14.8's coverage map")
    for r in sorted(in_map - rr_rows):
        miss(f"phase 0: §14.8 names {r}, which is not a row")
    s5 = section(r"5\. I2")
    m5 = re.search(r"```\n(.*?)```", s5 or "", re.S)
    keys5 = {ln.split()[0] for ln in (m5.group(1) if m5 else "").split("\n") if ln.strip()}
    keys5.discard("refugium-handback")
    s142 = section(r"14\.2 ") or ""
    reads = s142.split("Parsed and not read")[0]
    unread = s142.split("Parsed and not read")[1].split("Refusals")[0] if "Parsed and not read" in s142 else ""
    def toks(t):
        return {x.split()[0].split("@")[0] for x in re.findall(r"`([^`]+)`", t) if x.split()}
    named_read = {k for k in toks(reads)}
    named_unread = {k for k in toks(unread)}
    for k in sorted((named_read | named_unread) - keys5 - {"handback::parse", "mr_codec::sitting::handback::parse", "create", "--hot-record", "--hot-key", "--hot-parent-passphrase", "--hot-parent-fp", "--role"}):
        miss(f"phase 0: §14.2 names field {k!r}, which §5's grammar does not have")
    hot_keys = {"hot", "hot-parent-passphrase", "hot-seat", "hot-key"}
    uncovered = keys5 - named_read - named_unread - hot_keys
    for k in sorted(uncovered):
        miss(f"phase 0: §5's field {k!r} is neither read nor listed as not read in §14.2")
    both = (named_read & named_unread & keys5) - {"verified"}
    for k in sorted(both):
        miss(f"phase 0: §14.2 lists field {k!r} as read and as not read")
    s146 = section(r"14\.6 ") or ""
    t_rows = [ln for ln in s146.split("\n") if ln.startswith("| ") and not ln.startswith("| Shipped") and not ln.startswith("|---")]
    for ln in t_rows:
        cells = [c.strip() for c in ln.strip().strip("|").split(" | ")]
        if len(cells) != 2 or not ("not printed" in cells[1] or re.search(r"ST-RR-\d+", cells[1])):
            miss(f"phase 0: §14.6 row without 'not printed' or an ST-RR text: {ln[:60]}")
    s21 = section(r"21\. Build impact") or ""
    if not re.search(r"\*\*Build order\.\*\* Phase 0 first: items 1a and 16", s21):
        miss("phase 0: §21 has no build-order paragraph naming items 1a and 16")
    print(f"phase 0: {len(rr_defined)} ST-RR texts, {len(rr_rows)} ms_rr rows, §14.6 rows {len(t_rows)}, "
          f"I2 fields read {len(named_read & keys5)}, not read {len(named_unread & keys5)}, hot block {len(hot_keys & keys5)}, §5 fields {len(keys5)}")
# 9. B48
s149 = section(r"14\.9 ")
if s149 is None:
    miss("B48: no '### 14.9' section")
else:
    for x in ("ST-C-01", "ST-C-03", "ST-C-04"):
        if x not in s149:
            miss(f"B48: text {x} is not named in §14.9")
    cov = section(r"14\.8 ") or ""
    in_map = set(re.findall(r"`(ms_child_(?:pass_[a-z0-9_]+|words_end_text))`", cov))
    rows_b48 = {n for n in names if n.startswith("ms_child_pass_")} | ({"ms_child_words_end_text"} & set(names))
    for r_ in sorted(rows_b48 - in_map):
        miss(f"B48: row {r_} is not in §14.8's coverage map")
    for r_ in sorted(in_map - rows_b48):
        miss(f"B48: §14.8 names {r_}, which is not a row")
    kspan = {}
    for c in krows:
        m = CITE.fullmatch(c[1])
        kspan[c[0]] = "\n".join(span(m) or []) if m else ""
    s146 = section(r"14\.6 ") or ""
    n_spans = 0
    for c in strows:
        if c[0] not in ("ST-RR-15", "ST-RR-16", "ST-RR-17", "ST-RR-18"):
            continue
        text = " | ".join(c[2:])
        km = re.match(r"(K\d+)'s text", text)
        if not km:
            miss(f"B48: {c[0]} does not start with a K text"); continue
        k = km.group(1)
        pairs = re.findall(r"``` (.+?) ``` reads ``` (.+?) ```", text)
        if not pairs:
            miss(f"B48: {c[0]} names no changed span")
        want = 2 if "one in each form" in text else 1
        for x, y in pairs:
            n_spans += 1
            got = kspan.get(k, "").count(x)
            if got != want:
                miss(f"B48: {c[0]}: span {x[:40]!r} occurs {got} times in {k}'s lines, not {want}")
            if x == y:
                miss(f"B48: {c[0]}: span {x[:40]!r} reads itself")
        rowl = [ln for ln in s146.split("\n") if ln.startswith("| ") and ln.rstrip().endswith("| " + c[0] + " |")]
        if len(rowl) != 1:
            miss(f"B48: {c[0]} is not exactly one row of §14.6's table")
        else:
            ks = re.findall(r"K\d+", rowl[0])
            if k not in ks or len(ks) < 2:
                miss(f"B48: §14.6's {c[0]} row does not name {k} and its caller's K")
    s21 = section(r"21\. Build impact") or ""
    if not re.search(r"^19\. \(phase 0\) `mr child`", s21, re.M):
        miss("B48: §21 has no item 19 (phase 0, `mr child`)")
    if not re.search(r"\*\*Build order\.\*\* Phase 0 first: items 1a and 16, and items? 19", s21):
        miss("B48: §21's build order does not name item 19")
    s22 = section(r"22\. STOPs") or ""
    if not re.search(r"\*\*STOP-5 \([^\n]*\n?[^\n]*\): RULED, B48\*\*", s22):
        miss("B48: §22 does not mark STOP-5 ruled by B48")
    print(f"B48: {len(rows_b48)} rows, {n_spans} changed spans checked")
# 10. B49
s1410 = section(r"14\.10 ")
if s1410 is None:
    miss("B49: no '### 14.10' section")
else:
    ids49 = [f"ST-C-{n:02d}" for n in range(5, 20)]
    byid = {c[0]: c for c in strows}
    n_spans49 = 0
    for x in ids49:
        if x not in byid:
            miss(f"B49: {x} is not defined in §15"); continue
        c = byid[x]
        text = " | ".join(c[2:])
        km = re.match(r"(K\d+)'s text with (one|two) spans? changed", text)
        if not km:
            miss(f"B49: {x} does not start with a K text and its span count"); continue
        k = km.group(1)
        want_n = 1 if km.group(2) == "one" else 2
        pairs = re.findall(r"``` (.+?) ``` reads ``` (.+?) ```", text)
        if len(pairs) != want_n:
            miss(f"B49: {x} says {km.group(2)} span(s) but shows {len(pairs)}")
        for a, b in pairs:
            n_spans49 += 1
            got = norm(kspan.get(k, "")).count(norm(a))
            if got != 1:
                miss(f"B49: {x}: span {a[:40]!r} occurs {got} times in {k}'s lines, not 1")
            if a == b:
                miss(f"B49: {x}: span {a[:40]!r} reads itself")
        tl = [ln for ln in s1410.split("\n") if ln.startswith("| ") and re.search(r"\b" + x + r"\b", ln)]
        if len(tl) != 1:
            miss(f"B49: {x} is not in exactly one row of §14.10's table")
        elif not re.search(r"\(" + k + r"\)", tl[0]) and not re.search(r"\b" + k + r"\b", tl[0]):
            miss(f"B49: §14.10's {x} row does not name {k}")
    cov = section(r"14\.8 ") or ""
    rows49 = {n for n in names if n.startswith("ms_stop7_")}
    in_map49 = set(re.findall(r"`(ms_stop7_[a-z0-9_]+)`", cov))
    for r_ in sorted(rows49 - in_map49):
        miss(f"B49: row {r_} is not in §14.8's coverage map")
    for r_ in sorted(in_map49 - rows49):
        miss(f"B49: §14.8 names {r_}, which is not a row")
    s21 = section(r"21\. Build impact") or ""
    if not re.search(r"^20\. \(phase 0\) the texts a run cannot tell", s21, re.M):
        miss("B49: §21 has no item 20")
    if not re.search(r"Phase 0 first: items 1a and 16, and items 19 and 20", s21):
        miss("B49: §21's build order does not name item 20")
    s22 = section(r"22\. STOPs") or ""
    for n_ in ("6", "7"):
        if not re.search(r"\*\*STOP-" + n_ + r" \([^*]*?RULED, B49\*\*", s22, re.S):
            miss(f"B49: §22 does not mark STOP-{n_} ruled by B49")
    print(f"B49: {len(ids49)} texts, {n_spans49} changed spans, {len(rows49)} rows checked")
# 11. fold r1, phase-0 loop (review-w1-phase0-r1.md I-3, I-4, I-5, I-8)
def need(sec, needle, what):
    if needle not in norm(sec):
        miss(f"fold r1: {what}: {needle[:70]!r} not found")
trow = {c[0]: c for c in trows}
byid_r1 = {c[0]: c for c in strows}
s142 = section(r"14\.2 ") or ""; s144 = section(r"14\.4 ") or ""; s147 = section(r"14\.7 ") or ""
s148 = section(r"14\.8 ") or ""; s19 = section(r"19\. Existing") or ""; s21r = section(r"21\. Build impact") or ""
if "ST-RR-19" not in byid_r1:
    miss("fold r1 I-3: ST-RR-19 is not defined in §15")
else:
    t19 = " | ".join(byid_r1["ST-RR-19"][2:])
    cr = subprocess.run(["git", "show", "4e927cc7:crates/mr-cli/src/create.rs"], capture_output=True, text=True).stdout
    for fl in re.findall(r"`(--hot-[a-z-]+)`", t19):
        if "--" + fl.lstrip("-") not in cr and fl.lstrip("-").replace("-", "_") not in cr:
            miss(f"fold r1 I-3: flag {fl} of ST-RR-19 not in create.rs@4e927cc7")
    if byid_r1["ST-RR-19"][1] != "E" or "(exit 1)" not in t19:
        miss("fold r1 I-3: ST-RR-19 is not an E text with exit 1")
need(s144, "hot search (`--hot-child <L>:<len>` without `--hot-record`) where `<L>` has a `child <L>` line in the hand-back | refused after the record check, exit 1, ST-RR-19, no card", "§14.4 hot search row")
need(s147, "ST-RR-06, ST-RR-19,", "§14.7 exit-1 list")
if not re.search(r"`ms_rr_hot_search_refused`", s148) or "ms_rr_hot_search_refused" not in trow:
    miss("fold r1 I-3: ms_rr_hot_search_refused is not a row in §14.8's map")
elif "ST-RR-19" not in " ".join(trow["ms_rr_hot_search_refused"]) or "--hot-child B:24" not in " ".join(trow["ms_rr_hot_search_refused"]):
    miss("fold r1 I-3: ms_rr_hot_search_refused does not run --hot-child B:24 or expect ST-RR-19")
need(s142, "on a tie, the lowest-numbered item below", "§14.2 ST-RR-05 tie rule")
if "ms_rr_record_holds_together" not in trow or "tie case" not in " ".join(trow["ms_rr_record_holds_together"]):
    miss("fold r1 I-4: ms_rr_record_holds_together has no tie case")
need(s19, "is the frozen J3 base's fold-J form of that line", "§19 G_RS_REHEARSAL_BASE")
if "the build finds what that golden stands for" in norm(s19):
    miss("fold r1 I-5: §19 still leaves G_RS_REHEARSAL_BASE to the builder")
fj3 = subprocess.run(["git", "show", "4e927cc7:crates/mr-cli/tests/fj3_kits.rs"], capture_output=True, text=True).stdout.split("\n")
if not fj3[354].startswith("const G_RS_REHEARSAL_BASE"):
    miss("fold r1 I-5: fj3_kits.rs@4e927cc7 L355 is not G_RS_REHEARSAL_BASE")
if not ("g_successor_rehearsal_head" in " ".join(fj3[387:394]) and "G_RS_REHEARSAL_BASE" in " ".join(fj3[387:395])):
    miss("fold r1 I-5: fj3_kits.rs L388-394 do not swap the line as §19 says")
if "sha256" not in " ".join(fj3[589:597]):
    miss("fold r1 I-5: fj3_kits.rs L590-597 do not compare SHA-256")
rm = trow.get("ms_rr_remint_grown_passphrase")
if not rm or "ms_rr_remint_grown_passphrase" not in s148 or not all(x in " ".join(rm) for x in ("ST-RR-17", "ST-RR-18", "ST-C-15", "--passphrase 2=own-pass-D", "--digest")):
    miss("fold r1 I-8: ms_rr_remint_grown_passphrase missing, unmapped or incomplete")
need(s21r, "texts ST-RR-01 … ST-RR-14 and ST-RR-19", "§21 item 16")
print("fold r1 (phase-0 loop): ST-RR-19, tie rule, G_RS_REHEARSAL_BASE sentence, re-mint row checked")
# 12. B51 narrowing of B29 (architect-w1-b29-cluster.md Q1 "What changes under (b3)")
s8 = section(r"8\. `sit`") or ""; s10 = section(r"10\. Passphrases") or ""; s5 = section(r"5\. I2") or ""
s112 = section(r"11\.2 ") or ""; s123 = section(r"12\.3 ") or ""; s22b = section(r"22\. STOPs") or ""
b51 = [
 (s8, "A grown key whose role is `creator` and whose person is its root's `person`: ST-PP-05, then its passphrase (§10); its fingerprint and xpubs use it. The root holder's grown emergency key, a grown key whose role is `creator` and whose person is its root's `person` followed by `-emergency` (`alice-emergency` for root holder `alice`), is asked the same (E-W2-9). Any other grown key is asked no passphrase and has none (B29 as narrowed by B51).", "§8.4"),
 (s8, "Found: ST-HOT-04. The phone wallet seed is asked no passphrase and has none (B51).", "§8.5"),
 (s10, "but the seeds the second bullet exempts", "§10 first bullet"),
 (s10, "A grown seed whose role is `creator` and whose person is its root's `person`: ST-PP-05 first (B29). The root holder's grown emergency key (§8.4): the same (E-W2-9). Every other grown seed and the phone wallet seed: no passphrase is asked (none) (B51).", "§10 second bullet"),
 (s5, "the child's master fingerprint (the child has no passphrase, §8.5)", "§5 hot-key"),
 (s112, "for each of its grown keys that §10 asks a passphrase", "§11.2 step 3"),
 (s123, "Hot: the child gives `hot-key`'s fingerprint", "§12.3 hot"),
 (s22b, "STOP-11 (B29 × B44; the parentage check derives the hot child bare): RULED, B51**", "§22 STOP-11"),
 (s22b, "Stands as written under B51", "§22 STOP-10"),
 (section(r"14\.4 ") or "", "so a hand-back it writes never holds an heir's, co-signer's or executor's grown seed with one", "§14.4"),
]
for sec, needle, what in b51:
    need(sec, needle, "B51 " + what)
for old in ("with the child's own passphrase", "its own passphrase (§10, with ST-PP-05 first)", "or seed <P>", "Hot: the child with its passphrase"):
    if old in spec:
        miss(f"B51: old text still present: {old!r}")
rg = trow.get("ms_sit_grown_passphrase")
if not rg or "key B passphrase `x`" not in rg[2] or "no passphrase prompt for D or for the phone wallet seed" not in rg[3]:
    miss("B51: ms_sit_grown_passphrase is not on key B with no prompt for D or the phone wallet seed")
print("B51: §8.4, §8.5, §10, §5, §11.2, §12.3, ST-PP-05, row ms_sit_grown_passphrase, STOP-10/11, §14.4 checked")
# 13. fold r1, sitting loop (review-w1-sitting-r1.md I-1 … I-10; architect Q2)
s3 = section(r"3\. Subcommands") or ""; s4 = section(r"4\. I1") or ""; s7 = section(r"7\. I8") or ""
s9 = section(r"9\. Entropy") or ""; s12 = section(r"12\. `verify`") or ""; s13 = section(r"13\. `root`") or ""; s2 = section(r"2\. Package") or ""
s8x = section(r"8\.3 ") or ""; s122 = section(r"12\.2 ") or ""; s21s = section(r"21\. Build impact") or ""
for sec, needle, what in [
 (s9, "entropy bits 19-255 in `PUBLISHED_TEST_TAILS` (K10): ST-D-17.", "I-1 §9.5"),
 (s21s, "2. (withdrawn: `bip85::PUBLISHED_TEST_SEEDS`", "I-1 §21 item 2"),
 (s8x, "For a root the draws screens are `mr root`'s prompts", "I-2 §8.3"),
 (s8x, "quote rows Q35-Q37", "I-2 §8.3"),
 (s8x, "ST-D-09, ST-D-11, ST-D-12, ST-D-13a-c and ST-D-14 are a drawn seed's only", "I-2 §8.3"),
 (s13, "`mr-sitting root` has its own `From` enum (`coins|dice|pills|dice-hand`)", "I-3 §13.1"),
 (s13, "calls `run_with_input` with `Coins` and that string", "I-3 §13.1 (B52)"),
 (s21s, "`root::preamble` and `root::run_with_input` are split out of `run`, before its prompt and after its read", "I-3 §21 item 3 (B52)"),
 (s2, "`parse_cli` and `card_out_of_variadics` moved from `main.rs` as `pub fn`", "I-4 §2.1"),
 (s7, "`mr_cli::parse_cli` (the full `Cli`, argv pre-processing and `record_order` included; a `--network` other than the plan's is ST-CI-02 (`network`); a verb other than `verify` cannot occur)", "I-4 §7.1"),
 (s122, "then `hot` when the hot child's letter is A", "I-6 §12.2"),
 (s2, "`main` spawns the worker first, and §3.3's step 4 (hardening) runs on the worker, after the spawn", "I-7 §2.1"),
 (s3, "**Hardening**, on the worker, after the spawn", "I-7 §3.3"),
 (s13, "the suite removes ST-HARD-01 lines from `mr-sitting`'s stderr", "I-7 §13.3"),
 (s3, "7. `sit` and `verify` only: **Mode** (§3.7)", "I-8 §3.3"),
 (s13, "`root` and `child` never use the TUI and print no ST-START-05", "I-8 §13"),
 (s4, "a `grown root <n>` key's letter is B-P (ST-PLAN-27, exit 2)", "I-10 §4.3"),
]:
    need(sec, needle, "sitting " + what)
if s13.count("`root` and `child` never use the TUI and print no ST-START-05") != 2:
    miss("sitting I-8: §13.1 and §13.2 do not each carry the TUI sentence")
for oldt in ("PUBLISHED_TEST_SEEDS[0]", "from plate SEED <L>, type later", "run again with --root <n> or --key A to say which"):
    if oldt in spec: miss(f"sitting: old text still present: {oldt!r}")
if len(re.findall(r"PUBLISHED_TEST_SEEDS", spec)) != 1:
    miss("sitting I-1: PUBLISHED_TEST_SEEDS must remain only in §21 item 2 (withdrawn)")
for i_, key_ in (("ST-PLAN-27", "key A cannot grow from a root: a root's children are B to P"),
                 ("ST-V-07", "the one that exits 0 is this plate's"),
                 ("ST-CL-01", "Or type the word later to end the sitting now: you then run this check yourself before any deposit, typing seed <L>'s words from <from>:"),
                 ("ST-CL-02", "Where that command says SEEDS_YOU_HOLD, type seed <L>'s words and the words of every other seed of <person>'s that has no passphrase of its own; <source>")):
    if i_ not in byid_r1 or key_ not in " | ".join(byid_r1[i_][2:]):
        miss(f"sitting: {i_} does not read as ruled")
for f_ in ("(a) `seed <L>'s words are on plate SEED <L>`", "(b) `seed <L> has no plate of its own: regrow its words from root <n>'s plate with mr-sitting child --network <net> --letters <L> first`", "(c) `seed <L>'s words are on its own backup`"):
    if f_ not in " | ".join(byid_r1["ST-CL-02"][2:]): miss(f"sitting I-5: ST-CL-02 lacks {f_[:40]!r}")
if "--hot" not in s3: miss("sitting I-9: §3.1 has no --hot selector")
for nm_ in ("ms_plan_grown_letter_a", "ms_start_hardening_real", "ms_closing_i8_parse", "ms_sit_closing_later_no_plate",
            "ms_verify_hot_letter_a", "ms_root_dice_hand_equals_coins"):
    if nm_ not in trow: miss(f"sitting: row {nm_} missing")
if "run again with one of --root 1, --root 2;" not in " ".join(trow.get("ms_verify_ambiguous", [""])): miss("sitting I-9: ms_verify_ambiguous not as ruled")
if "237 flips of K10's `spec coins vector` input" not in " ".join(trow.get("ms_sit_published_drawn", [""])): miss("sitting I-1: ms_sit_published_drawn not as ruled")
# facts at mr master 4e927cc7
mm = subprocess.run(["git", "show", "4e927cc7:crates/mr-cli/src/main.rs"], capture_output=True, text=True).stdout
for sym in ("fn parse_cli", "fn card_out_of_variadics"):
    if sym not in mm: miss(f"sitting I-4: {sym} not in main.rs@4e927cc7")
if "fn record_order" not in subprocess.run(["git", "show", "4e927cc7:crates/mr-cli/src/verify.rs"], capture_output=True, text=True).stdout:
    miss("sitting I-4: record_order not in verify.rs@4e927cc7")
bs = subprocess.run(["git", "show", "4e927cc7:crates/mr-codec/src/bip85.rs"], capture_output=True, text=True).stdout
cm = re.search(r'name: "spec coins vector",\s*tail: "([0-9a-f]+)",\s*input: Some\(\(\s*Source::Coins,\s*"([HT]+)"', bs)
if not cm or len(cm.group(2)) != 237 or not cm.group(1).startswith("0aaa"):
    miss("sitting I-1: K10's `spec coins vector` is not a 237-flip coins input with tail 0aaa…")
rs_ = subprocess.run(["git", "show", "4e927cc7:crates/mr-cli/src/root.rs"], capture_output=True, text=True).stdout
if "DICE_MIN" in spec: pass
if subprocess.run(["prlimit", "--memlock=8388608", "true"]).returncode != 0:
    miss("sitting I-7: `prlimit --memlock=8388608 true` does not exit 0 on this host")
print("fold r1 (sitting loop): I-1 … I-10 texts, ST-PLAN-27/ST-V-07/ST-CL-01/02, rows, shipped facts checked")
# 14. B52 (§13.1 split of `run`; row ms_root_dice_hand_letters_none_mixed): both names are in the spec.
for nm_ in ("mr_cli::root::preamble", "ms_root_dice_hand_letters_none_mixed"):
    if nm_ not in spec: miss(f"B52: {nm_} not in the spec")
print("B52: mr_cli::root::preamble and ms_root_dice_hand_letters_none_mixed checked")
# 15. fold r2, transcription (review-w1-sitting-r2 S I-1, review-w1-phase0-r2 P I-1): the shared exit path and
#     panic hook are named in the spec, and row ms_root_dice_hand_letters_none_mixed gives its refusal as
#     `mr: `--letters none`` with exit 2.
for nm_ in ("mr_cli::finish", "mr_cli::install_panic_hook"):
    if nm_ not in spec: miss(f"fold r2: {nm_} not in the spec")
_hl = " ".join(trow.get("ms_root_dice_hand_letters_none_mixed", []))
if "mr: `--letters none`" not in _hl or "exit 2" not in _hl:
    miss("fold r2: ms_root_dice_hand_letters_none_mixed does not give `mr: `--letters none`` with exit 2")
print("fold r2: mr_cli::finish, mr_cli::install_panic_hook and row ms_root_dice_hand_letters_none_mixed checked")
# 16. fold r3, transcription (review-w1-sitting-r3 S I-1): §11.2 step 3 gives a grown key §10 gives no passphrase
#     and the phone wallet seed no passphrase prompt; rows ms_sit_plate_wrong_passphrase (key B, the creator's own
#     grown key) and ms_verify_grown_mismatch (key B's passphrase `x`) say so.
if "a grown key §10 gives none and the phone wallet seed: no passphrase prompt" not in spec:
    miss("fold r3: §11.2 step 3 lacks 'a grown key §10 gives none and the phone wallet seed: no passphrase prompt'")
_wp = " ".join(trow.get("ms_sit_plate_wrong_passphrase", []))
if "Seed B (alice, creator)" not in _wp or "D passphrase" in _wp:
    miss("fold r3: ms_sit_plate_wrong_passphrase does not name Seed B (alice, creator) without 'D passphrase'")
_gm16 = " ".join(trow.get("ms_verify_grown_mismatch", []))
if "key B passphrase `x`" not in _gm16:
    miss("fold r3: ms_verify_grown_mismatch lacks key B passphrase `x`")
print("fold r3: §11.2 step 3, ms_sit_plate_wrong_passphrase and ms_verify_grown_mismatch checked")
# 17. plan-stops (architect-w1-phase0-plan-stops STOPs 1-5): the §21 item 16 ST-RR-14 synopsis note, the §5 `<index>`/`<i>`
#     value rules and ST-C-04's `<i>` name the texts the fold gives.
for _ps in (
    "clap's `mr create [OPTIONS] [template]`",
    "decimal 0 … 2^31-1, no leading zero",
    "the first checked seat of `<L>`, in card order",
):
    if _ps not in spec: miss(f"plan-stops: spec lacks {_ps!r}")
print("plan-stops: §21 item 16, §5 value rules and ST-C-04 <i> checked")
# 18. W1 walk fold (Brian's walk 2026-11-18, divergences 1-15, 17, 18; architect-w1-walk): errata E-SIT-47 … E-SIT-59
#     exist; the walk's new ids are §15 rows; the old texts the walk replaced are gone from the spec.
#     Does NOT check: that the new wording reads right (Brian's walk resumes after the navigation build); that the
#     build prints them (the walk rows, at build).
for e_ in range(47, 60):
    if f"**E-SIT-{e_} (" not in spec: miss(f"walk: E-SIT-{e_} missing")
for i_ in ("ST-HARD-03", "ST-BR-11", "ST-BR-12", "ST-PP-07", "ST-PP-08", "ST-PP-09", "ST-GR-01", "ST-PL-18", "ST-PL-19", "ST-PL-20"):
    if i_ not in byid_r1: miss(f"walk: {i_} is no §15 row")
for oldt in ("give --closing-in <file> and --closing-out <file>`", "did plate <TITLE> engrave correctly?", "as its gloss says",
             "its <24 or 12> words or its ms1 string, then an empty line:`", "phone wallet seed: child <i> of seed <L>",
             "the passphrase this seed already uses, or nothing if it has none. It is not shown:`",
             "1 dice, hand-checkable (selected); 2 dice, hashed;", "every plate is checked or skipped and the hand-back is written.",
             "ST-HARD-01 with `<what>` `write the plates"):
    if oldt in spec: miss(f"walk: old text still present: {oldt[:50]!r}")
print("walk fold: E-SIT-47 … E-SIT-59, the new ids, old texts gone checked")
# 7. vectors
r = subprocess.run([sys.executable, "-I", "design/refugium-os-tools/sitting_vectors.py"], capture_output=True, text=True)
m = re.search(r"### 9\.6 .*?\n```\n(.*?)```", spec, re.S)
if r.returncode != 0 or not m or m.group(1) != r.stdout:
    miss("§9.6 block differs from sitting_vectors.py output")
else:
    print("vectors: §9.6 equals sitting_vectors.py output")
print(f"RESULT: {'FAIL' if misses else 'PASS'} ({len(misses)} misses)")
sys.exit(1 if misses else 0)
PY
