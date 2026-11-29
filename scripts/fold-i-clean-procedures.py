#!/usr/bin/env python3
"""Clean fold I's procedures for the spec (§5c) and `mr --help`.

Input: design/PROCEDURES_refugium_root_mode.md (sections 1-13, the lines
from the "## 1." heading to the line before "## P3 fold log").
Output (stdout): the cleaned block, unindented; the spec copy indents it two
spaces.  A report of every fired rule and every case the rules do not settle
goes to stderr (or to --report FILE).  stdlib only.

Rules (owner ruling O2, 2026-10-07 23:31 UTC, "Clean them"; plan D6):
  R1  drop every "*Pointed to by:*" paragraph (to the next blank line);
  R2  drop every owner timestamp "(owner, DATE TIME UTC)";
  R3  "## N. Name" prints as the bare "Name";
  R4  "§N" prints as that section's name in quotes (N alone);
  R5  a T-number stays only where the text quotes a printed message; in a bare
      parenthesis it goes with the parentheses; elsewhere it becomes its plain
      name (T8 the root check, T20 the `verify` line, T20c the key-check
      refusal, T20r the root-key refusal, T6/T11m the mask refusal, T22 the
      passphrase warning);
  R6  sub-section headings 5.1-5.4 lose their number and T-number;
  R7  step references: "§3 step 8" -> 'step 8 of "The first sitting"', and the
      same for "steps 8 and 9", "from step 2"; "§12's paragraph" -> 'the
      paragraph in "A forgotten passphrase"'; "§5.2" -> its quoted heading;
  R8  journey ids J1/J3/J8 in parentheses are dropped; fold H's procedure is
      "the seat-key procedure above"; "fold J" is "a later version of `mr`".
(Owner ruling 2026-10-08 09:18 UTC, "As proposed", for R5-R8.)
Every other case is listed as UNSETTLED and left as written.

Usage: fold-i-clean-procedures.py [DOC] [--report FILE] [--check-settled]
                                  [--rust FILE]
  --check-settled exits 1 while any UNSETTLED case remains.
  --rust FILE writes the thirteen (name, body) pairs as a Rust array
  expression (crates/mr-codec/src/root_procedures.in, `include!`d by
  `mr_codec::error::ROOT_PROCEDURES`) from the cleaned text, so the held
  constant and the spec copy are one text.

Fold J pages (spec §5d *Kit notes and pages*; plan
`design/PLAN_build_fold-j1.md` step P; spec §5e *`mr procedure`: J2's
pages*, plan `design/PLAN_build_fold-j2.md` step P; spec §5f *`mr
procedure`: J3's pages*, plan `design/PLAN_build_fold-j3.md` step P):

  fold-i-clean-procedures.py --fold-j SPEC FILE

reads the pages "For a co-signer", "For an heir" and "The journal" from
SPEC's §5d (from the line "### 5d." to the line before "### 5e."), then
"Adding a person (addendum)", "Replacing a seat" and "A new set when
letters run out" from SPEC's §5e (from the line "### 5e." to the line
before "### 5f."), then "Something is lost or stolen: first steps", "A
seed plate or signer is stolen", "The root plate is stolen", "A card
copy or an mk1 plate copy is lost or stolen", "A lost item, kept as
lost", "An heir finds a chain in the kit" and "The journal: first pages"
from SPEC's §5f (from the line "### 5f." to the line before "## 6."):
each page is the bullet "- **<title>** (…), body:"
(its heading may run over several lines, from the line that begins
"- **<title>** (" to the first line that ends "body:") and its quoted paragraphs,
each a run of lines from one whose text (indent removed) starts with `"`
to one whose text ends with an unescaped `"`; a paragraph keeps the
spec's own line breaks (as the §5c sections keep their source's), with
its two-space indent and its two outer quote marks removed and every
`\"` read as `"`. A page's body is its paragraphs, separated by one empty
line, with `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (spec §7
*Input and output*: a printed `--seeds` placeholder for seed words is
double-quoted). "Replacing a seat" takes §5f's one rewording of a §5e
page (§5f *What J3 changes in §5c, §5d, §5e, §7 and §7a*, item 2): the
parenthesis that item quotes after "its parenthesis" (matched with each
run of whitespace as any run of whitespace, exactly once in the page) is
replaced by the one it quotes after "reads instead", with the line breaks
§5f gives it (indent removed). It writes the thirteen (title, body) pairs to FILE as a Rust array
expression (crates/mr-codec/src/fold_j_pages.in, `include!`d by
`mr_codec::error::FOLD_J_PAGES`) and prints each page (its title, an
empty line, its body; pages separated by an empty line) on stdout. A
page that is missing, has no paragraph, or holds `"####`, and item 2
or its parenthesis not found exactly once, are each an error (exit 1).
"""
import re
import sys

NAMES = [
    "The offline computer", "Choosing a root passphrase", "The first sitting",
    "When create refuses a root", "When a day-0 check fails",
    "Where each item is stored", "Restoring from the root plate",
    "Re-minting a lost card", "Recovery without mr", "Rehearsing the root",
    "Rehearsing a seed's passphrase", "A forgotten passphrase",
    "An heir spending",
]
DOC = "design/PROCEDURES_refugium_root_mode.md"


FOLD_J_PAGES = [
    ("5d", "For a co-signer"), ("5d", "For an heir"), ("5d", "The journal"),
    ("5e", "Adding a person (addendum)"), ("5e", "Replacing a seat"),
    ("5e", "A new set when letters run out"),
    ("5f", "Something is lost or stolen: first steps"),
    ("5f", "A seed plate or signer is stolen"), ("5f", "The root plate is stolen"),
    ("5f", "A card copy or an mk1 plate copy is lost or stolen"),
    ("5f", "A lost item, kept as lost"), ("5f", "An heir finds a chain in the kit"),
    ("5f", "The journal: first pages"),
]
# Each section's lines run from its heading to the line before the next's.
SECTION_END = {"5d": "### 5e. ", "5e": "### 5f. ", "5f": "## 6. "}
# Spec §5f *What J3 changes in §5c, §5d, §5e, §7 and §7a*, item 2: the one
# §5e page J3 rewords, and the item's first line.
J3_REWORDED = "Replacing a seat"
J3_ITEM_2 = '2. §5e, page "Replacing a seat", first paragraph: its parenthesis'


def j3_item_2(lines):
    """(old, new) of §5f *What J3 changes*, item 2: the parenthesis it
    quotes after "its parenthesis" and the one after "reads instead", each
    with the item's line breaks (indent removed); None when the item or
    either quote is not found exactly once."""
    at = [i for i, l in enumerate(lines) if l.startswith(J3_ITEM_2)]
    if len(at) != 1:
        return None
    end = next((i for i in range(at[0] + 1, len(lines)) if lines[i].startswith("3. ")), None)
    if end is None:
        return None
    text = "\n".join(l.strip() for l in lines[at[0]:end])
    m = re.findall(r'its parenthesis\s+"(\(.*?\))" reads instead\s+"(\(.*?\))" \(design note AT78',
                   text, re.S)
    return m[0] if len(m) == 1 else None


def fold_j(spec, out):
    """The fold J pages of SPEC's §5d, §5e and §5f, written to OUT (see
    the module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    item_2 = j3_item_2(lines)
    if item_2 is None:
        sys.stderr.write("fold-j: §5f *What J3 changes*, item 2: its two parentheses not found\n")
        return 1
    pairs, shown = [], []
    for part, title in FOLD_J_PAGES:
        s = next(i for i, l in enumerate(lines) if l.startswith(f"### {part}. "))
        e = next(i for i, l in enumerate(lines) if l.startswith(SECTION_END[part]))
        sec = lines[s:e]
        head = f"- **{title}** ("
        at = [i for i, l in enumerate(sec) if l.startswith(head)]
        if len(at) != 1:
            sys.stderr.write(f"fold-j: page {title!r}: {len(at)} heading lines\n")
            return 1
        j = at[0]
        while j < len(sec) and not sec[j].endswith("body:"):
            j += 1
        if j == len(sec) or j - at[0] > 3:
            sys.stderr.write(f"fold-j: page {title!r}: no \"body:\" ending its heading\n")
            return 1
        paras, cur, i = [], None, j + 1
        while i < len(sec):
            t = sec[i].strip()
            if cur is None:
                if not t.startswith('"'):
                    break
                cur = [t[1:]]
            else:
                cur.append(t)
            last = cur[-1]
            if last.endswith('"') and not last.endswith('\\"'):
                cur[-1] = last[:-1]
                paras.append("\n".join(x.replace('\\"', '"') for x in cur))
                cur = None
            i += 1
        if cur is not None or not paras:
            sys.stderr.write(f"fold-j: page {title!r}: no closed paragraph\n")
            return 1
        # Spec §7 *Input and output* (E53 M-k): a printed `--seeds`
        # placeholder for seed words is double-quoted.
        body = "\n\n".join(paras).replace("--seeds THEIR_SEEDS", '--seeds "THEIR_SEEDS"')
        if title == J3_REWORDED:
            old, new = item_2
            pat = r"\s+".join(re.escape(w) for w in old.split())
            if len(re.findall(pat, body)) != 1:
                sys.stderr.write(f"fold-j: page {title!r}: §5f item 2's parenthesis not found once\n")
                return 1
            body = re.sub(pat, lambda _: new, body)
        if '"####' in body:
            sys.stderr.write(f"fold-j: page {title!r} holds \"####\n")
            return 1
        pairs.append(f'    ("{title}", r####"{body}"####),\n')
        shown.append(f"{title}\n\n{body}")
    open(out, "w", encoding="utf-8").write(
        "// Generated by scripts/fold-i-clean-procedures.py --fold-j; do not edit.\n[\n"
        + "".join(pairs) + "]\n")
    sys.stdout.write("\n\n".join(shown) + "\n")
    return 0


def main(argv):
    if len(argv) == 4 and argv[1] == "--fold-j":
        return fold_j(argv[2], argv[3])
    path, rep, check, rust = DOC, None, False, None
    a = list(argv[1:])
    while a:
        x = a.pop(0)
        if x == "--report":
            rep = a.pop(0)
        elif x == "--check-settled":
            check = True
        elif x == "--rust":
            rust = a.pop(0)
        else:
            path = x
    lines = open(path, encoding="utf-8").read().split("\n")
    s = lines.index("## 1. The offline computer")
    e = next(i for i, l in enumerate(lines) if l.startswith("## P3 fold log"))
    src = lines[s:e]
    while src and (not src[-1].strip() or src[-1] == "---"):
        src.pop()
    fired, unsettled, out, rew = [], [], [], []
    # R8, fold H's procedure, whose quoted name the doc wraps over two lines
    # (the line count stays; the report's L numbers stay the doc's)
    src = re.sub(r"fold H's \"If a seat's key\n  is in doubt\"",
                 "the seat-key procedure above\n ", "\n".join(src)).split("\n")
    SUB = {
        "### 5.1 T20, a `verify` line, fails": "### A `verify` line fails",
        "### 5.2 T8, the root check, fails": "### The root check fails",
        "### 5.3 An heir's plate check fails, or its string is gone":
            "### An heir's plate check fails, or its string is gone",
        "### 5.4 The signer-screen lines": "### The signer-screen lines",
    }
    TN = {
        "T8": "the root check (`mr child --check`)", "T20": "the `verify` line",
        "T20c": "the key-check refusal", "T20r": "the root-key refusal",
        "T6": "the mask refusal", "T11m": "the mask refusal",
        "T22": "the passphrase warning",
    }
    i = 0
    cur = None
    para = ""  # text of the current paragraph before this line (quote parity)
    prev = ""  # last non-blank line before this one
    blank_before = True

    def cap_at(line, pos):
        """True when a replacement at line[pos:] starts a sentence."""
        before = line[:pos].rstrip(" (*|")
        before = re.sub(r"^(\d+\.|-|\|)\s*", "", before) if re.fullmatch(
            r"(\d+\.|-|\|)\s*[ (*]*", line[:pos]) else before
        if before == "":
            if re.match(r"\s*(\d+\.|-|\|)\s", line) or blank_before:
                return True
            return not prev or prev.rstrip()[-1:] in ".?!"
        return before[-1] in ".?!"

    def subst(line, m, text):
        return line[:m.start()] + text + line[m.end():]

    while i < len(src):
        l, ln = src[i], s + 1 + i
        if l.startswith("*Pointed to by:*"):
            j = i
            while src[j].strip():
                j += 1
            fired.append(f"R1 L{ln}-{s + j}: dropped the Pointed to by paragraph of section {cur}: "
                         + " ".join(x.strip() for x in src[i:j])[:90] + "...")
            i = j + 1  # also drops the blank line after it
            continue
        m = re.match(r"## (\d+)\. (.*)$", l)
        if m:
            k = int(m.group(1))
            assert NAMES[k - 1] == m.group(2), (k, m.group(2))
            cur = k
            fired.append(f"R3 L{ln}: heading '{l}' -> '{NAMES[k-1]}'")
            out.append(NAMES[k - 1])
            para, prev, blank_before = "", NAMES[k - 1], False
            i += 1
            continue
        orig = l
        if l in SUB:
            l = SUB[l]
            fired.append(f"R6 L{ln}: sub-section heading '{orig}' -> '{l}'")
        m2 = re.search(r" \(owner, \d{4}-\d\d-\d\d \d\d:\d\d UTC\)", l)
        if m2:
            fired.append(f"R2 L{ln}: dropped '{m2.group(0).strip()}'")
            l = l.replace(m2.group(0), "")
        # step references and section references
        l = re.sub(r"§(\d+) (steps? \d+(?: and \d+)?)",
                   lambda m: f'{m.group(2)} of "{NAMES[int(m.group(1)) - 1]}"', l)
        l = re.sub(r"§(\d+) (from step \d+)",
                   lambda m: f'{m.group(2)} of "{NAMES[int(m.group(1)) - 1]}"', l)
        l = re.sub(r"§(\d+)'s paragraph",
                   lambda m: f'the paragraph in "{NAMES[int(m.group(1)) - 1]}"', l)
        l = l.replace("§5.2", '"The root check fails"')
        l = re.sub(r"§(\d+)\b(?!\.\d)", lambda m: f'"{NAMES[int(m.group(1)) - 1]}"', l)
        if "§" in l:
            unsettled.append(f"U2 L{ln}: unhandled section reference: {l.strip()}")
        # journey ids
        l = re.sub(r" \((?:Carol, )?J\d+\)",
                   lambda m: " (Carol)" if "Carol" in m.group(0) else "", l)
        l = l.replace("Worked example (J1)", "Worked example") if "(J1)" in l else l
        l = l.replace("fold H's \"If a seat's key is in doubt\"", "the seat-key procedure above")
        l = re.sub(r"fold J", "a later version of `mr`", l)
        for t in re.finditer(r"\b(?:J\d+[a-z]?|fold [A-Z])\b", l):
            unsettled.append(f"U5 L{ln}: '{t.group(0)}' left as written ({l.strip()[:60]})")
        # T-numbers: a bare parenthesis goes; a quoted message keeps; the rest become names
        l = re.sub(r"\s*\(T\d+[a-z]?\)", "", l)
        pos = 0
        while True:
            mt = re.compile(r"\bT\d+[a-z]?\b").search(l, pos)
            if not mt:
                break
            if (para + "\n" + l[:mt.start()]).count('"') % 2 == 1:
                fired.append(f"R5 L{ln}: '{mt.group(0)}' kept (inside a quoted message)")
                pos = mt.end()
                continue
            if mt.group(0) not in TN:
                unsettled.append(f"U4 L{ln}: no plain name for '{mt.group(0)}'")
                pos = mt.end()
                continue
            text = TN[mt.group(0)]
            if cap_at(l, mt.start()):
                text = text[0].upper() + text[1:]
            l = subst(l, mt, text)
            pos = mt.start() + len(text)
        # capitalise a "the paragraph in" / "step N of" / "the seat-key" starting a sentence
        for ph in ("the paragraph in", "the seat-key procedure above", "a later version of `mr`"):
            k = l.find(ph)
            if k >= 0 and cap_at(l, k):
                l = l[:k] + ph[0].upper() + ph[1:] + l[k + len(ph):]
        if l != orig:
            rew.append(f"L{ln}:\n    - {orig}\n    + {l}")
        out.append(l)
        if l.strip():
            para += "\n" + l
            prev, blank_before = l, False
        else:
            para, blank_before = "", True
        i += 1
    # blank line after each bare heading is already in the source
    text = "\n".join(out).rstrip("\n") + "\n"
    sys.stdout.write(text)
    if rust:
        lines = text.rstrip("\n").split("\n")
        at = [lines.index(n) for n in NAMES]
        assert at == sorted(at)
        pairs = []
        for k, n in enumerate(NAMES):
            end = at[k + 1] if k < 12 else len(lines)
            body = "\n".join(lines[at[k] + 2:end]).rstrip("\n")
            assert lines[at[k] + 1] == ""
            assert '"####' not in body
            pairs.append(f'    ("{n}", r####"{body}"####),\n')
        open(rust, "w", encoding="utf-8").write(
            "// Generated by scripts/fold-i-clean-procedures.py --rust; do not edit.\n[\n"
            + "".join(pairs) + "]\n")
    report = ["FIRED:"] + fired + ["REWRITTEN (before -> after):"] + rew + ["UNSETTLED:"] + unsettled
    report.append(f"{len(fired)} rule firings, {len(unsettled)} unsettled")
    text = "\n".join(report) + "\n"
    if rep:
        open(rep, "w", encoding="utf-8").write(text)
    else:
        sys.stderr.write(text)
    return 1 if check and unsettled else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
