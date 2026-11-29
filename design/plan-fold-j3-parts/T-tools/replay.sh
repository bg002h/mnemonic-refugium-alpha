python3 - $P/target/debug/mr docs/manual/src/40-cli-reference/45-mr.md <<'PYEOF'
import difflib, subprocess, sys
mr, man = sys.argv[1], open(sys.argv[2], encoding="utf-8").read().split("\n")
rows = subprocess.run([mr, "procedure"], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
checked = differ = 0
for row in rows:
    name, title = row.split(": ", 1)
    if name == "if-a-seat-s-key-is-in-doubt":
        continue  # prose in the manual, not a copy of the page
    heads = [i for i, l in enumerate(man) if l == "### " + title or (l.startswith("#### ") and l.split(". ", 1)[-1] == title)]
    if len(heads) != 1 or man[heads[0] + 1] != "" or man[heads[0] + 2] != "```text":
        print(f"pages: {name}: {len(heads)} headings with a text block"); differ += 1; continue
    a = heads[0] + 3
    block = man[a:man.index("```", a)]
    page = subprocess.run([mr, "procedure", name], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
    checked += 1
    if block != page:
        differ += 1
        print("\n".join(difflib.unified_diff(block, page, "manual " + name, "mr procedure " + name, lineterm="", n=0)))
print(f"pages: {checked} checked, {differ} differ")
PYEOF
