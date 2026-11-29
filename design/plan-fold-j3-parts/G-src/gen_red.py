#!/usr/bin/env python3
"""Section G: syncs the formatted RED parts from the worktree (argv[1]) into
G-src and writes G-red.md (head + R500-R502)."""
import pathlib, sys
w = pathlib.Path(sys.argv[1]); d = pathlib.Path(__file__).parent
common = (w/"crates/mr-cli/tests/fj3_common/mod.rs").read_text()
los = (w/"crates/mr-cli/tests/fj3_los.rs").read_text()
r500 = "\n" + common[common.index("// ---- section G's helpers"):]
a = los.index("// ---- section G's rows: the destroyed")
b = los.index("// ---- section G's rows homed at step S")
r501 = "\n" + los[a:b].rstrip("\n") + "\n"
r502 = "\n" + los[b:]
for n, t in (("red_r500.rs", r500), ("red_r501.rs", r501), ("red_r502.rs", r502)):
    (d/n).write_text(t)
def block(t): return "````rust\n" + t + "````\n"
out = (d/"red_head.md").read_text()
out += "#### Edit R500: `crates/mr-cli/tests/fj3_common/mod.rs` (append)\n\n" + block(r500) + "\n"
out += "#### Edit R501: `crates/mr-cli/tests/fj3_los.rs` (append)\n\n" + block(r501) + "\n"
out += "#### Edit R502: `crates/mr-cli/tests/fj3_los.rs` (append)\n\n" + block(r502)
(d.parent/"G-red.md").write_text(out)
print("wrote G-red.md")
