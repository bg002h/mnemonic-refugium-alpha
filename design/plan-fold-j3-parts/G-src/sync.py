#!/usr/bin/env python3
"""Section G: copies the formatted step-G parts of the worktree back into G-src."""
import pathlib, sys
w = pathlib.Path(sys.argv[1])
d = pathlib.Path(__file__).parent
def tail(p, marker):
    t = (w/p).read_text()
    i = t.index(marker)
    return t[i:]
(d/"lost_text_g.rs").write_text("\n" + tail("crates/mr-codec/src/lost_text.rs", "// ---- step G:"))
(d/"lost_g.rs").write_text("\n" + tail("crates/mr-codec/src/lost.rs", "// ---- step G:"))
(d/"gone_g.rs").write_text(tail("crates/mr-cli/src/lost_or_stolen/gone.rs", "use std::collections::BTreeSet;"))
print("synced")
