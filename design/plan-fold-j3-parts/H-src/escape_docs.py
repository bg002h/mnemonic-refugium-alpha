#!/usr/bin/env python3
"""Section H scratch: escape < and > outside code spans in /// and //! lines."""
import re
from pathlib import Path

SRC = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
for name in ["lost_text_h.rs", "lost_h.rs", "sweep.rs"]:
    p = SRC / name
    out = []
    for line in p.read_text().split("\n"):
        m = re.match(r"^(\s*//[/!] ?)(.*)$", line)
        if not m:
            out.append(line)
            continue
        head, body = m.groups()
        body = body.replace('\\"', '"')
        parts = body.split("`")
        for i in range(0, len(parts), 2):
            s = parts[i]
            s = re.sub(r"(?<!\\)<", r"\\<", s)
            s = re.sub(r"(?<!\\)>", r"\\>", s)
            parts[i] = s
        out.append(head + "`".join(parts))
    p.write_text("\n".join(out))
    print(name, "done")
