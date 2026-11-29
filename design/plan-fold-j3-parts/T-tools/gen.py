#!/usr/bin/env python3
"""Expand T-green.src.md into T-green.md (section T's region), stdlib only.

Markers in the source:
  {{Q:FIRST|LAST}}       the spec text quoted from `"FIRST` to `LAST"` in §5f's
                         joined lines (each line stripped, joined by one space),
                         `\\"` read as `"`; FIRST must open exactly one quote
                         (an unescaped `"` right before it) unless #N picks one:
  {{Q#N:FIRST|LAST}}     the N-th (1-based) quote opening with FIRST;
  {{Q5d:FIRST|LAST}}     the same over §5d's lines (also Q5d#N);
  {{QE:...}}             as Q, the text then escaped for markdown prose
                         (every <x> outside a code span written \\<x\\>);
  {{PAGE:TITLE}}         the page TITLE from pages.txt (title, empty line, body);
  {{FILE:NAME}}          the file NAME in this directory, verbatim.
Usage: gen.py SPEC SRC OUT
Prints each quote's first 60 characters and the count of markers expanded.
"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec_path, src_path, out_path = sys.argv[1:4]
lines = open(spec_path, encoding="utf-8").read().split("\n")


def section(head, end):
    s = next(i for i, l in enumerate(lines) if l.startswith(head))
    e = next(i for i, l in enumerate(lines) if i > s and l.startswith(end))
    return " ".join(l.strip() for l in lines[s:e])


JOINED = {"5f": section("### 5f. ", "## 6. "), "5d": section("### 5d. ", "### 5e. ")}


def quote(sec, n, first, last):
    t = JOINED[sec]
    opens = [m.start() for m in re.finditer(r'(?<!\\)"' + re.escape(first), t)]
    if n is None:
        if len(opens) != 1:
            sys.exit(f"gen: {first!r} opens {len(opens)} quotes in §{sec}")
        n = 1
    if n > len(opens):
        sys.exit(f"gen: {first!r} opens {len(opens)} quotes in §{sec}, not {n}")
    a = opens[n - 1] + 1
    # the closing quote: the first unescaped `"` at or after the end of LAST
    j = t.find(last + '"', a)
    if j == -1:
        sys.exit(f"gen: no close {last!r} after {first!r}")
    body = t[a:j + len(last)]
    # an unescaped quote inside means LAST was not this quote's end
    if re.search(r'(?<!\\)"', body):
        sys.exit(f"gen: quote {first!r}…{last!r} spans a closing quote")
    return body.replace('\\"', '"')


def esc(text):
    out, code = [], False
    for part in re.split(r"(`)", text):
        if part == "`":
            code = not code
            out.append(part)
        elif code:
            out.append(part)
        else:
            out.append(re.sub(r"<([^<>\s][^<>]*)>", r"\\<\1\\>", part))
    return "".join(out)


pages_txt = (HERE / "pages.txt").read_text(encoding="utf-8").rstrip("\n").split("\n")


def page(title):
    starts = [i for i, l in enumerate(pages_txt)
              if l == title and (i == 0 or pages_txt[i - 1] == "") and pages_txt[i + 1] == ""]
    if len(starts) != 1:
        sys.exit(f"gen: page {title!r}: {len(starts)} starts")
    i = starts[0] + 2
    # the page ends before the next page's title: an empty line, a title line, an empty line
    titles = {"For a co-signer", "For an heir", "The journal", "Adding a person (addendum)",
              "Replacing a seat", "A new set when letters run out",
              "Something is lost or stolen: first steps", "A seed plate or signer is stolen",
              "The root plate is stolen", "A card copy or an mk1 plate copy is lost or stolen",
              "A lost item, kept as lost", "An heir finds a chain in the kit",
              "The journal: first pages"}
    j = i
    while j < len(pages_txt) and not (pages_txt[j] in titles and pages_txt[j - 1] == "" and j + 1 < len(pages_txt) and pages_txt[j + 1] == ""):
        j += 1
    body = pages_txt[starts[0]:j]
    while body and body[-1] == "":
        body.pop()
    return "\n".join(body)


def clean(text):
    """Drop the spec's process citations from prose copied into the manual (S and TABLE
    markers only; a printed text keeps every word)."""
    text = re.sub(r" \(O\d+(?:, O\d+)*\)", "", text)
    text = re.sub(r" \((?:owner, )?walk [^()]*\)", "", text)
    text = re.sub(r" \(§\d+[a-z]?(?: \*[^*]+\*)?\)", "", text)
    text = re.sub(r", §\d+[a-z]? \*[^*]+\*\)", ")", text)
    text = re.sub(r" \(AT\d+\)", "", text)
    text = text.replace("(*A forgotten passphrase*, §5c)", '("A forgotten passphrase" above)')
    return text


count = 0


def repl(m):
    global count
    count += 1
    kind, arg = m.group(1), m.group(2)
    if kind == "PAGE":
        return page(arg)
    if kind == "FILE":
        return (HERE / arg).read_text(encoding="utf-8").rstrip("\n")
    if kind == "S":
        # §5f's joined text from START to the first END after it, inclusive, escaped for
        # prose; START must occur once
        first, last = arg.split("|", 1)
        t = JOINED["5f"]
        if t.count(first) != 1:
            sys.exit(f"gen: S {first!r} occurs {t.count(first)} times")
        a = t.index(first)
        j = t.index(last, a + max(0, len(first) - len(last)))
        return clean(esc(t[a:j + len(last)].replace('\\"', '"')))
    if kind == "L5C":
        # §5c's lines, two-space indent removed, from the one line equal to FIRST to the
        # first line after it equal to LAST
        first, last = arg.split("|", 1)
        s = next(i for i, l in enumerate(lines) if l.startswith("### 5c. "))
        e = next(i for i, l in enumerate(lines) if l.startswith("### 5d. "))
        de = [l[2:] if l.startswith("  ") else l for l in lines[s:e]]
        h = [i for i, l in enumerate(de) if l == first]
        if len(h) != 1:
            sys.exit(f"gen: §5c line {first!r}: {len(h)} matches")
        j = next(i for i in range(h[0], len(de)) if de[i] == last)
        return "\n".join(de[h[0]:j + 1])
    if kind == "TABLE":
        # the spec table whose header line (indent removed) starts with ARG, in §5f
        s = next(i for i, l in enumerate(lines) if l.startswith("### 5f. "))
        h = [i for i in range(s, len(lines)) if lines[i].strip().startswith(arg)]
        if len(h) < 1:
            sys.exit(f"gen: no table {arg!r}")
        i, rows = h[0], []
        while lines[i].strip().startswith("|"):
            rows.append(clean(esc(lines[i].strip())))
            i += 1
        return "\n".join(rows)
    km = re.fullmatch(r"Q(E)?(5d)?(?:#(\d+))?", kind)
    if not km:
        sys.exit(f"gen: bad marker {kind}")
    first, last = arg.split("|", 1)
    q = quote(km.group(2) or "5f", int(km.group(3)) if km.group(3) else None, first, last)
    print("  " + q[:60])
    return esc(q) if km.group(1) else q


src = open(src_path, encoding="utf-8").read()
out = re.sub(r"\{\{([A-Z0-9#a-z]+):(.+?)\}\}", repl, src, flags=re.S)
if "{{" in out:
    sys.exit("gen: an unexpanded marker remains")
open(out_path, "w", encoding="utf-8").write(out)
print(f"gen: {count} markers expanded")
