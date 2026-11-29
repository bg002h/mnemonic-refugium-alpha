#!/usr/bin/env bash
# spec-gate-w1t.sh — machine checks for design/SPEC_w1t_mr_sitting_tui.md (W1T, a delta over W1).
#
# Usage: scripts/spec-gate-w1t.sh [SPEC]
#   SPEC   default design/SPEC_w1t_mr_sitting_tui.md
#   BASE   env: the base spec at the delta's base commit (default: git show c4778669f:design/SPEC_mr_sitting.md)
#   RW_REPO env: refugium-wallet checkout for `rw:` and `W2:` cites
#           (default /scratch/code/shibboleth/refugium-wallet)
# Run from the mr repository root. Exit 0 = every check passed; 1 = a miss (each printed as `MISS <check>: …`).
#
# Checks:
#  1. every ST id of §T15.1's table is defined once, and none is also on §T15.2's `Withdrawn:` line;
#  2. every ST id the spec names is defined in §T15.1 or in the base's §15 table;
#  3. every §T15.1 text (the first backquoted span of the Text cell, when 20 characters or more) occurs exactly once
#     in the spec (fills and later spans of a cell are not checked);
#  4. no §T15.1 text holds the word `gloss`, `parentage`, `SEEDS_YOU_HOLD` or `closing checklist` (walk 18);
#  5. §T18's Build impact items are numbered 1, 2, … with no gap or repeat;
#  6. every TRACE row of §T16 is unique, starts `ms_w1t_`, has a non-empty expected cell and is not a base row;
#     every `ms_w1t_` name the spec names is a row;
#  7. §T1 has exactly one line per ruling R1 … R12;
#  8. every durable cite resolves: `FILE@COMMIT:Lnnnn[-mmmm]` (mr), `rw:FILE@COMMIT:…`, and the aliases `Base:L…`,
#     `mr spec:L…`, `W2:L…` (the commits the spec's Sources paragraph names); the range lies inside the file;
#  9. §T12.3's four practice vectors recompute (SHA-256 of `mr-sitting practice 1` ‖ 0x00 ‖ label);
# 10. §T12.6's case block: every seed line's grammar rules (`mismatch` exactly with `passphrase`, `yes` only with
#     `passphrase yes`; `check` exactly with `passphrase`; `method` exactly for root and drawn) and §T12.7's
#     coverage rule (the 51 required tags, computed here from the block as §T12.7 defines them);
# 11. STOP ids (`**STOP-T<n>`) are unique and numbered 1, 2, …
# 12. §T3.3's body rows (step list, divider, body: one `rows 3 to H-F…` form) agree with rows `ms_w1t_layout_80x24`
#     ("rows 3-<last>") and `ms_w1t_scroll_hint` ("taller than <n> rows") at 80 x 24 without the practice footer;
# 13. each line §T3.3 item 5 does not re-wrap has a width computed here (four words 50, ms1 groups 49, ST-D-02 from
#     the base's text, ST-PL-17's longest line) no wider than the body's 52 columns at W = 80;
# 14. row `ms_w1t_glossary_overlay`'s first entries equal §T13.3's rule (word-start match, its spellings) applied
#     to the base's ST-NAME-02 (Seed C, bob, cosigner) and ST-M-01;
# 15. §T12.6's extra seeds' letters (B(`extra 0`) … B(`extra 3`)) recompute.
# It does not check what §T21 lists.
set -euo pipefail
SPEC=${1:-design/SPEC_w1t_mr_sitting_tui.md}
RW_REPO=${RW_REPO:-/scratch/code/shibboleth/refugium-wallet}
export SPEC RW_REPO
exec python3 -I - <<'PY'
import hashlib, os, re, subprocess, sys

spec_path = os.environ["SPEC"]
rw = os.environ["RW_REPO"]
S = open(spec_path, encoding="utf-8").read()
L = S.split("\n")
miss = []
def MISS(check, msg):
    miss.append(f"MISS {check}: {msg}")

def git_show(repo, commit, path):
    r = subprocess.run(["git", "-C", repo, "show", f"{commit}:{path}"], capture_output=True)
    return r.stdout.decode("utf-8", "replace") if r.returncode == 0 else None

BASE_COMMIT = "c4778669f"
base = os.environ.get("BASE") and open(os.environ["BASE"]).read() or git_show(".", BASE_COMMIT, "design/SPEC_mr_sitting.md")
if base is None:
    print("MISS setup: cannot read the base spec"); sys.exit(1)

def section(text, start_pat, end_pat):
    m = re.search(start_pat, text, re.M)
    if not m: return ""
    rest = text[m.end():]
    e = re.search(end_pat, rest, re.M)
    return rest[: e.start()] if e else rest

# 1. ids of §T15.1
t151 = section(S, r"^### T15\.1 ", r"^### T15\.2 ")
t152 = section(S, r"^### T15\.2 ", r"^## T16\.")
rows = [l for l in t151.split("\n") if re.match(r"^\| ST-", l)]
ids = {}
texts = {}
for l in rows:
    cells = [c.strip() for c in l.strip().strip("|").split("|")]
    i = cells[0]
    if i in ids: MISS(1, f"{i} defined twice in §T15.1")
    ids[i] = l
    texts[i] = "|".join(cells[2:])
wl = re.findall(r"^Withdrawn: (.*)$", t152, re.M)
if len(wl) != 1: MISS(1, "§T15.2 has no single `Withdrawn:` line")
withdrawn = set(re.findall(r"ST-[A-Z0-9]+(?:-[A-Za-z0-9]+)*", wl[0] if wl else ""))
for w in withdrawn:
    if w in ids: MISS(1, f"{w} is both defined in §T15.1 and withdrawn in §T15.2")
if not ids: MISS(1, "no §T15.1 rows")

# 2. every ST id named is defined here or in base §15
base15 = section(base, r"^## 15\. Printed texts", r"^## 16\. ")
base_ids = set(re.findall(r"^\| (ST-[A-Za-z0-9-]+) \|", base15, re.M))
named = set(re.findall(r"\bST-[A-Z]+(?:-[A-Za-z0-9]+)+", S))
for n in sorted(named):
    n2 = n.rstrip("-")
    if n2 not in ids and n2 not in base_ids and not n2.endswith("-"):
        if re.fullmatch(r"ST-[A-Z]+-…", n2): continue
        MISS(2, f"{n2} is named but defined neither in §T15.1 nor in base §15")

# 3. every long text occurs once
for i, cell in texts.items():
    spans = re.findall(r"(?<!`)`([^`]+)`(?!`)", cell)
    span = spans[0] if spans else ""
    if len(span) >= 20:
        c = S.count(span)
        if c != 1: MISS(3, f"{i}: text occurs {c} times: {span[:60]}…")

# 4. jargon
for i, cell in texts.items():
    for bad in ("gloss", "parentage", "SEEDS_YOU_HOLD", "closing checklist"):
        if re.search(rf"\b{bad}\b", cell): MISS(4, f"{i} holds {bad!r}")

# 5. Build impact numbering
t18 = section(S, r"^## T18\. ", r"^## T19\. ")
nums = [int(m) for m in re.findall(r"^(\d+)\. ", t18, re.M)]
if nums != list(range(1, len(nums) + 1)): MISS(5, f"Build impact items are {nums}")
if not nums: MISS(5, "no Build impact items")

# 6. TRACE rows
t16 = section(S, r"^## T16\. ", r"^## T17\. ")
base_rows = set(re.findall(r"^\| (ms_[a-z0-9_]+) \|", base, re.M))
trows = []
for l in t16.split("\n"):
    m = re.match(r"^\| (ms_[a-z0-9_]+) \|", l)
    if not m: continue
    name = m.group(1)
    cells = [c.strip() for c in l.strip().strip("|").split("|")]
    if not name.startswith("ms_w1t_"): MISS(6, f"{name} does not start ms_w1t_")
    if name in trows: MISS(6, f"{name} twice")
    if name in base_rows: MISS(6, f"{name} is a base row")
    if len(cells) < 4 or not cells[-1]: MISS(6, f"{name} has no expected cell")
    trows.append(name)
for n in set(re.findall(r"\bms_w1t_[a-z0-9_]*[a-z0-9]\b", S)):
    if n not in trows and not any(r.startswith(n) for r in trows):
        MISS(6, f"{n} is named but is no row")
for n in set(re.findall(r"`(ms_w1t_[a-z0-9_]+)\*?`", S)):
    pass

# 7. rulings
t1 = section(S, r"^## T1\. ", r"^## T2\. ")
for k in range(1, 13):
    c = len(re.findall(rf"^- \*\*R{k}\*\* ", t1, re.M))
    if c != 1: MISS(7, f"R{k} has {c} lines in §T1")

# 8. cites
alias = {
    "Base": (".", BASE_COMMIT, "design/SPEC_mr_sitting.md"),
    "mr spec": (".", BASE_COMMIT, "design/SPEC_refugium_mr1.md"),
    "W2": (rw, "2fede9e", "design/SPEC_w2_mr_gui_sitting.md"),
}
cache = {}
def nlines(repo, commit, path):
    k = (repo, commit, path)
    if k not in cache:
        t = git_show(repo, commit, path)
        cache[k] = None if t is None else len(t.split("\n"))
    return cache[k]
def check_range(what, repo, commit, path, a, b):
    n = nlines(repo, commit, path)
    if n is None: MISS(8, f"{what}: {path}@{commit} not readable"); return
    if not (1 <= a <= b <= n): MISS(8, f"{what}: L{a}-{b} outside {path} ({n} lines)")
for m in re.finditer(r"(rw:)?([A-Za-z0-9_./-]+)@([0-9a-f]{7,40}):L(\d+)(?:-(\d+))?", S):
    repo = rw if m.group(1) else "."
    a = int(m.group(4)); b = int(m.group(5) or a)
    check_range(m.group(0), repo, m.group(3), m.group(2), a, b)
for m in re.finditer(r"(Base|mr spec|W2):L(\d+)(?:-(\d+))?((?:, L\d+(?:-\d+)?)*)", S):
    repo, commit, path = alias[m.group(1)]
    spans = [(m.group(2), m.group(3))] + re.findall(r"L(\d+)(?:-(\d+))?", m.group(4) or "")
    for a, b in spans:
        check_range(m.group(0), repo, commit, path, int(a), int(b or a))

# 9. vectors
t123 = section(S, r"^### T12\.3 ", r"^### T12\.4 ")
vec = re.findall(r"^(root \d+|key [A-P]|brought [a-z]+)\s+([0-9a-f]{64})$", t123, re.M)
if len(vec) != 4: MISS(9, f"{len(vec)} vectors found, 4 expected")
for label, hx in vec:
    got = hashlib.sha256(b"mr-sitting practice 1\x00" + label.encode()).hexdigest()
    if got != hx: MISS(9, f"{label}: {hx} is not {got}")

# 10. case block and coverage
t126 = section(S, r"^### T12\.6 ", r"^### T12\.7 ")
blocks = re.findall(r"```\n(case .*?)```", t126, re.S)
if len(blocks) != 1: MISS(10, f"{len(blocks)} case blocks"); blocks = blocks[:1] or [""]
cases = []
cur = None
for l in blocks[0].split("\n"):
    if not l.strip(): continue
    m = re.match(r"^case (\S+) plan ([0-9a-f]{8}) shape (\S+) hot (B 12|B 24|C 12|C 24|\?|none) hot-plate (yes|no|none)$", l)
    if m:
        cur = {"name": m.group(1), "plan": m.group(2), "shape": m.group(3), "hot": m.group(4), "plate": m.group(5), "seeds": []}
        cases.append(cur); continue
    m = re.match(r"^  (root 1|key [A-P]|brought [a-z]+): (.*)$", l)
    if not m or cur is None: MISS(10, f"case block line not read: {l!r}"); continue
    f = [x.strip() for x in m.group(2).split(",")]
    d = {"label": m.group(1)}
    for x in f:
        k, _, v = x.partition(" ")
        if k in ("grown-creator", "grown-emergency", "grown-other", "drawn"): d["kind"] = k
        else: d[k] = v
    if d["label"] == "root 1": d["kind"] = "root"
    if d["label"].startswith("brought"):
        n, letter = d["words"].split()
        d["kind"] = "brought" + n
    cur["seeds"].append(d)
names = [c["name"] for c in cases]
if len(set(names)) != len(names): MISS(10, "case names repeat")
if len({c["plan"] for c in cases}) != len(cases): MISS(10, "plan-ids repeat")
asks_pp = {"root", "drawn", "brought24", "brought12", "grown-creator", "grown-emergency"}
tags = set()
for c in cases:
    seeds = c["seeds"]
    by = {s["label"]: s for s in seeds}
    for s in seeds:
        K = s.get("kind")
        if K is None: MISS(10, f"{c['name']} {s['label']}: no kind"); continue
        has = "passphrase" in s
        if (K in asks_pp) != has: MISS(10, f"{c['name']} {s['label']}: passphrase line {'missing' if not has else 'not allowed'}")
        if has != ("mismatch" in s) and not (has and s.get("passphrase") == "no" and "mismatch" not in s):
            MISS(10, f"{c['name']} {s['label']}: mismatch line rule")
        if s.get("mismatch") == "yes" and s.get("passphrase") != "yes": MISS(10, f"{c['name']} {s['label']}: mismatch yes without passphrase yes")
        if has != ("check" in s): MISS(10, f"{c['name']} {s['label']}: check exactly with passphrase")
        if (K in ("root", "drawn")) != ("method" in s): MISS(10, f"{c['name']} {s['label']}: method line rule")
        if K.startswith("brought") and "new-plate" not in s: MISS(10, f"{c['name']} {s['label']}: no new-plate")
        if has: tags.add(f"pp:{K}:{s['passphrase']}")
        if "method" in s: tags.add(f"method:{'root' if K == 'root' else 'drawn'}:{s['method']}")
        if s.get("mismatch") == "yes": tags.add(f"mismatch:{K}")
        if s.get("check") == "wrong-passphrase": tags.add(f"check-wrong:{'root' if K == 'root' else 'key'}")
        if "new-plate" in s: tags.add(f"new-plate:{s['new-plate']}")
    root = by.get("root 1")
    for s in seeds:
        if root and s.get("kind") in ("grown-creator", "grown-emergency"):
            tags.add(f"pair:root+{s['kind']}:{root['passphrase']}/{s['passphrase']}")
        if root and s.get("kind") == "grown-other":
            tags.add(f"pair:root+grown-other:{root['passphrase']}")
    h = c["hot"]
    if h == "none": tags.add("hot:none")
    else:
        tags.add("hot:brought" if h == "?" else "hot:letter")
        tags.add(f"hot-plate:{c['plate']}")
        if h == "?":
            parent = [s for s in seeds if s["kind"].startswith("brought")][0]
        else:
            parent = by[f"key {h.split()[0]}"]
        tags.add(f"pair:hot-parent:{parent['kind']}:{parent['passphrase']}")
K6 = ["root", "drawn", "brought24", "brought12", "grown-creator", "grown-emergency"]
req = set()
for K in K6:
    for v in ("yes", "no"): req.add(f"pp:{K}:{v}")
    req.add(f"mismatch:{K}")
for d in "1234":
    req.add(f"method:root:{d}"); req.add(f"method:drawn:{d}")
req |= {"check-wrong:root", "check-wrong:key"}
for g in ("grown-creator", "grown-emergency"):
    for r in ("yes", "no"):
        for gg in ("yes", "no"): req.add(f"pair:root+{g}:{r}/{gg}")
req |= {"pair:root+grown-other:yes", "pair:root+grown-other:no", "hot:none", "hot:letter", "hot:brought",
        "hot-plate:yes", "hot-plate:no", "new-plate:yes", "new-plate:no"}
for K in ("drawn", "grown-creator", "brought24"):
    for v in ("yes", "no"): req.add(f"pair:hot-parent:{K}:{v}")
if len(req) != 51: MISS(10, f"the required set has {len(req)} tags, not 51")
for t in sorted(req - tags): MISS(10, f"required tag not covered: {t}")

# 11. STOPs
st = [int(x) for x in re.findall(r"^- \*\*STOP-T(\d+) ", S, re.M)]
if st != list(range(1, len(st) + 1)): MISS(11, f"STOP ids {st}")

def base_text(sid):
    m = re.search(r"^\| " + re.escape(sid) + r" \| [A-Z] \| `([^`]*)`", base, re.M)
    return m.group(1) if m else None
def row_cells(name):
    for l in t16.split("\n"):
        if l.startswith(f"| {name} |"):
            return [c.strip() for c in l.strip().strip("|").split("|")]
    MISS(12, f"row {name} not found"); return ["", "", "", ""]
t33 = section(S, r"^### T3\.3 ", r"^### T3\.4 ")
W, H = 80, 24
BODY = W - 30  # the right box's inside less a padding column each side (restyle, §T3.5 r2)

# 12. body rows (§T3.3 items 3-5) against the rows that state them (review r1 I-7)
spans = re.findall(r"rows 3 to (H-F(?:-\d+)?)", t33)
if len(spans) < 3 or len(set(spans)) != 1:
    MISS(12, f"§T3.3's step list, divider and body rows disagree or are missing: {spans}")
else:
    k = int(spans[0][4:] or 0) if spans[0] != "H-F" else 0
    last = H - 1 - k  # F = 1 at 80 x 24 without the practice footer
    n = last - 3 + 1
    if f"rows 3-{last}" not in " ".join(row_cells("ms_w1t_layout_80x24")):
        MISS(12, f"ms_w1t_layout_80x24 does not state the divider on rows 3-{last} (§T3.3: rows 3 to {spans[0]})")
    if f"taller than {n} rows" not in " ".join(row_cells("ms_w1t_scroll_hint")):
        MISS(12, f"ms_w1t_scroll_hint does not state a body taller than {n} rows (§T3.3)")

# 13. lines §T3.3 item 5 does not re-wrap fit the body at W = 80 (review r1 I-7)
m = re.search(r"Lines the base\s+lays out \(([^)]*)\) are not re-wrapped", t33)
WIDTH = {
    # base E-SIT-17 / session.rs say_words: `{:>2} {w:<8}` four to a line, two spaces between; 8 = the longest
    # BIP-39 English word
    "the words in four columns": 4 * (2 + 1 + 8) + 3 * 2,
    # E-SIT-59: groups of 4, at most 10 to a line, one space between
    "the ms1 groups": 10 * 4 + 9,
    # base ST-D-02 at N = 252 with ten one-digit rolls
    "ST-D-02": len((base_text("ST-D-02") or "").split(" (")[0].replace("<b>", "252").replace("<N>", "252")
                   .replace("<the up to 10 most recent rolls, oldest first, space-separated>", " ".join("6" * 10))),
    # base ST-PL-17's longest line (§9.2)
    "ST-PL-17": len("word 24: " + "0" * 11 + " from rolls 120 (2nd bit)-126 and the checksum"),
}
if not m: MISS(13, "§T3.3 item 5's list of lines not re-wrapped not found")
else:
    for e in [x.strip() for x in re.split(r",\s*", m.group(1))]:
        e = re.sub(r"\s+", " ", e)
        if e not in WIDTH: MISS(13, f"no width known for a not re-wrapped line: {e!r}"); continue
        if WIDTH[e] > BODY: MISS(13, f"{e} is {WIDTH[e]} columns, wider than the body's {BODY} at W = 80")

# 14. the glossary overlay's first entries for ms_w1t_glossary_overlay, by §T13.3's rule (review r1 I-8)
t133 = section(S, r"^### T13\.3 ", r"^## T14\. ")
terms = [t for t in re.findall(r"`([a-z0-9-]+)`", section(S, r"^### T13\.2 ", r"^### T13\.3 ").split(", in that order")[0])]
spell = dict(re.findall(r"`([a-z0-9-]+)` as \"([^\"]+)\"", t133))
body = ((base_text("ST-NAME-02") or "").replace("<L>", "C").replace("<person>", "bob").replace("<role>", "cosigner")
        + "\n" + (base_text("ST-M-01") or "")).casefold()
first = [t for t in terms
         if re.search(r"(?<![a-z0-9-])" + re.escape(spell.get(t, t).casefold()), body)]
cell = row_cells("ms_w1t_glossary_overlay")[-1]
mm = re.search(r"the first entries ((?:`[a-z0-9-]+`(?:, )?)+)", cell)
said = re.findall(r"`([a-z0-9-]+)`", mm.group(1)) if mm else []
if said != first: MISS(14, f"ms_w1t_glossary_overlay lists {said}; §T13.3's rule gives {first}")

# 15. the extra seeds' letters of §T12.6's Cards rule (review r1 I-3)
cm = re.search(r"B\(`extra\s+0`\) … B\(`extra 3`\) give ([A-P](?:, [A-P])*)", S)
got = [chr(65 + (hashlib.sha256(b"mr-sitting practice 1\x00" + f"extra {j}".encode()).digest()[0] >> 4))
       for j in range(4)]
if not cm or cm.group(1).split(", ") != got: MISS(15, f"extra seeds' letters: spec {cm and cm.group(1)}, computed {got}")

for m_ in miss: print(m_)
print(f"spec-gate-w1t: {len(ids)} texts, {len(trows)} rows, {len(nums)} build items, {len(cases)} practice cases, "
      f"{len(tags & req)}/{len(req)} required tags; {len(miss)} miss(es)")
sys.exit(1 if miss else 0)
PY
