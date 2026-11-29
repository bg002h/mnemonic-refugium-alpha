#!/usr/bin/env python3
"""Compare RPI (crates/mr-codec/src/root_procedures.in) with the spec's §5c
copy, section by section, as fi_help_prints_the_thirteen_procedures_word_for_word
reads it. Usage: rpi_vs_spec.py <repo> [--emit FILE]  (--emit writes the RPI
the spec's §5c gives, in the `--rust` format)."""
import difflib, re, sys
repo = sys.argv[1]
NAMES = ["The offline computer", "Choosing a root passphrase", "The first sitting",
    "When create refuses a root", "When a day-0 check fails",
    "Where each item is stored", "Restoring from the root plate",
    "Re-minting a lost card", "Recovery without mr", "Rehearsing the root",
    "Rehearsing a seed's passphrase", "A forgotten passphrase", "An heir spending"]
lines = open(f"{repo}/design/SPEC_refugium_mr1.md", encoding="utf-8").read().splitlines()
s = lines.index("  If a seat's key is in doubt")
e = next(k for k in range(s, len(lines)) if lines[k].startswith("  The texts that end with <the seat-key pointer>"))
block = [l[2:] if l.startswith("  ") else l for l in lines[s:e]]
while block and not block[-1].strip(): block.pop()
at, f = [], 0
for n in NAMES:
    k = next(k for k in range(f, len(block)) if block[k] == n); at.append(k); f = k + 1
rpi = open(f"{repo}/crates/mr-codec/src/root_procedures.in", encoding="utf-8").read()
ent = re.findall(r'    \("([^"]+)", r####"(.*?)"####\),\n', rpi, re.S)
assert [n for n, _ in ent] == NAMES, [n for n, _ in ent]
specb, nd = [], 0
for i, n in enumerate(NAMES):
    end = at[i + 1] if i + 1 < len(at) else len(block)
    sec = block[at[i]:end]
    while sec and not sec[-1].strip(): sec.pop()
    assert sec[1] == ""
    body = "\n".join(sec[2:]); specb.append(body)
    if body != ent[i][1]:
        nd += 1
        print(f"== section {i+1} {n}: differs")
        sys.stdout.writelines(difflib.unified_diff(ent[i][1].splitlines(True), body.splitlines(True), "rpi", "spec", n=0))
        print()
print(f"{nd} sections differ")
if "--emit" in sys.argv:
    out = sys.argv[sys.argv.index("--emit") + 1]
    open(out, "w", encoding="utf-8").write(rpi.split("\n[\n")[0] + "\n[\n" + "".join(f'    ("{n}", r####"{b}"####),\n' for n, b in zip(NAMES, specb)) + "]\n")
