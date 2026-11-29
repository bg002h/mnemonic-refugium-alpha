#!/usr/bin/env python3
"""J3 plan review r1 fold: the one-line mutations, each run against every
fj3_ row (and the rewritten tests) in the dev tree. Usage: mut.py [name filter...]
Results appended to r1-fold/mut-results.txt."""
import pathlib, subprocess, sys, os
W = "/scratch/code/shibboleth/mr-j3-r1-dev"
RES = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts/r1-fold/mut-results.txt")
env = dict(os.environ)
env["PATH"] = os.path.expanduser("~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:~/.cargo/bin:") + env["PATH"]
env["MR_REQUIRE_TOOLS"] = "1"
L = "crates/mr-codec/src/lost.rs"
V = "crates/mr-cli/src/lost_or_stolen.rs"
M = [
    ("L-I1 hot_of live base only", L, "        own_base_of(cards, c).or_else(|| chain.live_base_of(c))?", "        chain.live_base_of(c)?"),
    ("L-I1 hot_card live base only", V, "        mr_codec::lost::own_base_of(cards, 0).or(base)", "        base"),
]
EXTRA = [l for l in (pathlib.Path(__file__).parent / "mut-extra.py").read_text().split("\n")] if (pathlib.Path(__file__).parent / "mut-extra.py").exists() else []
if EXTRA:
    exec("\n".join(EXTRA))
sel = sys.argv[1:]
FILTER = "test(/(^|::)(fj3_|fj1_first_card_outputs_gain_only_j1_lines)/)"
for name, f, old, new in M:
    if sel and not any(x in name for x in sel):
        continue
    p = pathlib.Path(W) / f
    s = p.read_text()
    if s.count(old) != 1:
        print(name, "ANCHOR", s.count(old), flush=True)
        continue
    p.write_text(s.replace(old, new, 1))
    try:
        r = subprocess.run(["cargo", "nextest", "run", "--locked", "--no-fail-fast", "-E", FILTER],
                           cwd=W, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        fails = sorted({l.split("::")[-1].strip() for l in out.splitlines() if l.strip().startswith("FAIL [")})
        summ = [l.strip() for l in out.splitlines() if l.strip().startswith("Summary")]
        line = f"{name}: {summ[-1] if summ else 'NO SUMMARY ' + out[-800:]}; fail {fails}"
        print(line, flush=True)
        with RES.open("a") as fh:
            fh.write(line + "\n")
    finally:
        p.write_text(s)
