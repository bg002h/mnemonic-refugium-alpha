#!/usr/bin/env python3
"""Section G: writes G-src/green-edits.md (edits G1-G3) from the G-src sources."""
import pathlib
d = pathlib.Path(__file__).parent
stub = '''use super::{Out, Run};

/// Step G: AT43 per shape, with the counted-as-gone lines (spec §5f *The
/// triage*, item 5).
pub(crate) fn at43(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT44 and the destroyed item lines (spec §5f *The triage*).
pub(crate) fn at44(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT46's destroyed form (spec §5f *The triage*).
pub(crate) fn at46(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step G: AT50 (spec §5f *The triage*).
pub(crate) fn at50(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
'''
def block(t):
    return "````rust\n" + t + ("" if t.endswith("\n") else "\n") + "````\n"
parts = []
parts.append("#### Edit G1: `crates/mr-codec/src/lost_text.rs` (append)\n\n" + block((d/"lost_text_g.rs").read_text()))
parts.append("#### Edit G2: `crates/mr-codec/src/lost.rs` (append)\n\n" + block((d/"lost_g.rs").read_text()))
parts.append("#### Edit G3: `crates/mr-cli/src/lost_or_stolen/gone.rs` (replace)\n\n" + block(stub) + "\n" + block((d/"gone_g.rs").read_text()))
(d/"green-edits.md").write_text("\n".join(parts))
print("wrote", d/"green-edits.md")
