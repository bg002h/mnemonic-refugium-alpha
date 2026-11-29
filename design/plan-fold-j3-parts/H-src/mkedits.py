#!/usr/bin/env python3
"""Section H: build the GREEN edit blocks from H-src (scratch tool)."""
import sys
from pathlib import Path

SRC = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
WT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("/scratch/code/shibboleth/mr-j3-sec-H")
F = "````"


def block(text, lang="rust"):
    if not text.endswith("\n"):
        text += "\n"
    return f"{F}{lang}\n{text}{F}\n"


def edits():
    out = []
    lt = (SRC / "lost_text_h.rs").read_text()
    out.append(("H1", "crates/mr-codec/src/lost_text.rs", "append", [lt]))
    lh = (SRC / "lost_h.rs").read_text()
    out.append(("H2", "crates/mr-codec/src/lost.rs", "append", [lh]))
    stub = """use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*).
pub(crate) fn at48(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change).
#[allow(dead_code)]
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    let _ = (run, out, card, shape);
}
"""
    out.append(("H3", "crates/mr-cli/src/lost_or_stolen/sweep.rs", "replace",
                [stub, (SRC / "sweep.rs").read_text()]))
    return out


def render(es):
    s = []
    for eid, path, op, blocks in es:
        s.append(f"#### Edit {eid}: `{path}` ({op})\n")
        for b in blocks:
            s.append(block(b))
        s.append("\n")
    return "".join(s)


if __name__ == "__main__":
    print(render(edits()), end="")
