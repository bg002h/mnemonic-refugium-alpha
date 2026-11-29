#!/usr/bin/env python3
"""Section H scratch: copy the rustfmt'd rows and helpers back into H-src."""
import re
from pathlib import Path

WT = Path("/scratch/code/shibboleth/mr-j3-sec-H")
SRC = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
orig = (SRC / "fj3_at47.orig").read_text()
t = (WT / "crates/mr-cli/tests/fj3_at47.rs").read_text()
assert t.startswith(orig.rstrip("\n")), "fj3_at47.rs prefix changed"
body = t[len(orig.rstrip("\n")):]
chunks = re.split(r"(?=^#\[test\]\nfn )", body, flags=re.M)
out = []
for c in chunks:
    m = re.match(r"#\[test\]\nfn (\w+)\(", c)
    if not m:
        assert c.strip() == "", repr(c[:80])
        continue
    out.append(f"//@ROW {m.group(1)}\n{c.rstrip()}\n\n")
(SRC / "rows.rs").write_text("".join(out).rstrip("\n") + "\n")
h = (WT / "crates/mr-cli/tests/fj3_common/mod.rs").read_text()
i = h.index("\n// ---- section H's helpers")
(SRC / "helpers.rs").write_text(h[i:])
print(len(out), "rows synced")
