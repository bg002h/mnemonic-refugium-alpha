"""Checks for design/SPEC_sitting_kit_day.md; run by scripts/spec-gate-sitting-kit-day.sh (its header says what
this covers and what it does not). stdlib only. usage: python3 -I spec_gate_sitting_kit_day.py SPEC"""
import hashlib
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.environ["GATE_ROOT"]
REPOS = {"C": os.environ["GATE_C"], "me": os.environ["GATE_ME"], "rw": os.environ["GATE_RW"], "": ROOT}
SH = os.environ["GATE_SH"]
REPOS["sh"] = SH  # the SeedHammer fork: K18 item 13's emulator cites
SKIP_PICOTOOL = os.environ.get("SKIP_PICOTOOL") == "1"

# (repo, path, rev, line, text the line must hold)
ANCHORS = [
    ("", "design/SPEC_mr_sitting.md", "a62727247", 444, "## 6. I3: the plate payload"),
    ("", "design/SPEC_mr_sitting.md", "a62727247", 509, "### 8.1 Order"),
    ("", "design/SPEC_mr_sitting.md", "a62727247", 733, "### 11.2 One plate"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 294, "| `Plates password` |"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 581, "Every I3 write"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 594, "**The Payload Digest**"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 1953, "### T19.6"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 2080, "### T19.8"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 1278, "| ST-PW-01 |"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 1286, "| ST-PW-09 |"),
    ("", "crates/mr-codec/src/sitting/sealed.rs", "a62727247", 116, "pub fn plates_key("),
    ("me", "design/SPEC_encrypted_payload_delivery.md", "f7c98cbf", 410, "### 3.1 Empirical validation"),
    ("C", "agent-reports/kit-engrave-arch-sealed-extend.md", "e14f3fe2a", 28, "| | 2of3-heir"),
    ("rw", "design/SPEC_create_6_engrave.md", "1dff02e8", 196, "## E6-10"),
    # draft 2 (Brian's STOP rulings): W1T lines E-KD-8 and E-KD-9 cite, and the emulator facts of K18 item 13
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 881, "### T12.1 Starting it"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 892, "Files, in the folder: `refugium-plan-<plan-id>.txt`"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 908, "### T12.2 What practice changes"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 984, "### T12.5 The practice footer"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 1338, "| ST-PF-11 |"),
    ("", "design/SPEC_w1t_mr_sitting_tui.md", "a62727247", 1348, "| ST-PF-21 |"),
    ("sh", "cmd/emu/main.go", "be00ef885", 1, "//go:build js"),
    ("sh", "cmd/emu/platform.go", "be00ef885", 293, "no flag.Parse() in the package"),
    ("sh", "cmd/emu/platform.go", "be00ef885", 336, "func (p *platform) PayloadReader() seal.Reader {"),
    ("sh", "cmd/emu/platform.go", "be00ef885", 337, "embeddedPayloadReader{data: []byte(sealedTestPayload)}"),
    ("sh", "seal/wire.go", "be00ef885", 26, "Version = 0x01"),
    ("sh", "seal/wire.go", "be00ef885", 134, "if buf[8] != Version {"),
    ("sh", "cmd/emu/plate.go", "be00ef885", 8, "WHAT THE OVERLAY IS."),
]

results = []


def out(ok, name, detail):
    results.append(ok)
    print(("PASS " if ok else "FAIL ") + name + ": " + detail)


def show(repo, rev, path):
    rel = "./" + path if repo == "C" else path  # C is a subfolder of its repository
    r = subprocess.run(["git", "-C", REPOS[repo], "show", f"{rev}:{rel}"], capture_output=True)
    if r.returncode != 0:
        return None
    return r.stdout.decode("utf-8", "replace").split("\n")


def norm(t):
    return " ".join(t.split())


def section(s, head, nxt):
    a = s.index(head)
    b = s.index(nxt, a + 1)
    return s[a:b]


def table_rows(text):
    rows = []
    for line in text.split("\n"):
        if line.startswith("| ") and not line.startswith("|---") and not line.startswith("| Id ") \
                and not line.startswith("| Row ") and not line.startswith("| Use "):
            rows.append([c.strip() for c in line.strip().strip("|").split(" | ")])
    return rows


def main(spec):
    s = open(spec, encoding="utf-8").read()

    # quotes
    bad = []
    q = section(s, "## K16.", "## K17.")
    n = 0
    for row in table_rows(q):
        if len(row) < 3 or not row[0].startswith("Q-"):
            continue
        n += 1
        qid, cite, text = row[0], row[1], " | ".join(row[2:])
        m = re.fullmatch(r"(?:(C|me|rw):)?([^@]+)@([0-9a-f]+):L(\d+)(?:-(\d+))?", cite)
        if not m:
            bad.append(f"{qid} cite unreadable: {cite}")
            continue
        repo, path, rev, a, b = m.group(1) or "", m.group(2), m.group(3), int(m.group(4)), int(m.group(5) or m.group(4))
        lines = show(repo, rev, path)
        if lines is None:
            bad.append(f"{qid} {cite}: not found")
            continue
        if norm(text) not in norm(" ".join(lines[a - 1:b])):
            bad.append(f"{qid} not at {cite}")
    out(not bad and n == 18, "quotes", f"{n} rows" + ("; " + "; ".join(bad) if bad else ""))

    # anchors
    bad = []
    for repo, path, rev, line, want in ANCHORS:
        lines = show(repo, rev, path)
        if lines is None or len(lines) < line or want not in lines[line - 1]:
            bad.append(f"{repo}:{path}@{rev}:L{line} lacks {want!r}")
    out(not bad, "anchors", f"{len(ANCHORS)} lines" + ("; " + "; ".join(bad) if bad else ""))

    # ids
    k11 = section(s, "## K11.", "## K12.")
    ids = [r[0] for r in table_rows(k11) if re.fullmatch(r"ST-[A-Z0-9-]+", r[0])]
    dups = sorted({i for i in ids if ids.count(i) > 1})
    used = set(re.findall(r"ST-(?:SH|KIT)-\d\d", s))
    undefined = sorted(used - set(ids))
    out(not dups and not undefined, "ids",
        f"{len(ids)} K11 ids, {len(used)} ST-SH/ST-KIT used" + (f"; duplicate {dups}" if dups else "")
        + (f"; undefined {undefined}" if undefined else ""))

    # tests
    k14 = section(s, "## K14.", "## K15.")
    k13 = section(s, "## K13.", "## K14.")
    names14 = sorted(set(re.findall(r"`(ms_[a-z0-9_]+)`", k14)) - set(re.findall(r"ms_kit_[a-z0-9_]+", k14)))
    have = subprocess.run(["git", "-C", ROOT, "grep", "-h", "-o", r"fn ms_[a-z0-9_]*", "--", "crates"],
                          capture_output=True, text=True).stdout.split("\n")
    have = {h[3:] for h in have if h}
    missing = [t for t in names14 if t not in have]
    new13 = [r[0] for r in table_rows(k13) if r[0].startswith("ms_kit_")]
    exists = [t for t in new13 if t in have]
    dup13 = sorted({t for t in new13 if new13.count(t) > 1})
    snaps = subprocess.run(["find", os.path.join(ROOT, "crates/mr-sitting"), "-name", "*.snap"],
                           capture_output=True, text=True).stdout.split()
    out(not missing and not exists and not dup13 and not snaps, "tests",
        f"{len(names14)} K14 names exist, {len(new13)} K13 rows new, {len(snaps)} snaps"
        + (f"; missing {missing}" if missing else "") + (f"; already exist {exists}" if exists else "")
        + (f"; duplicate {dup13}" if dup13 else ""))

    # split arithmetic
    def tb(ts):
        return 18 + sum(7 + len(t) for t in ts)
    seed = [f"SEED {chr(65 + i)}" for i in range(16)]
    got = (tb(["SEED A"] * 18), tb(["SEED A"] * 19), tb(seed + ["KEEP; DO NOT LOAD"]),
           tb(seed + ["KEEP; DO NOT LOAD", "HOT SEED A"]), (512 - 5) // 2)
    key = hashlib.pbkdf2_hmac("sha256", b"beef beef beef beef beef beef", bytes.fromhex("feed" * 8), 600000, 32).hex()
    k42 = section(s, "### K4.2", "### K4.3")
    ok = got == (252, 265, 250, 267, 253) and "(250 bytes)" in k42 and "would make 267" in k42 \
        and "may be at most 253" in k42 and key == "1fd820f0f39f26c95fb3f37da90a0d7229211fdab999b398ec993a6bba2e8293"
    out(ok, "split", f"{got}, V2-A key {key[:16]}...")

    # picotool
    if SKIP_PICOTOOL:
        print("SKIP picotool: SKIP_PICOTOOL=1")
    else:
        k52 = section(s, "### K5.2", "## K6.")
        argvs = []
        for row in table_rows(k52):
            for cmd in re.findall(r"`(picotool [^`]+)`", row[1] if len(row) > 1 else ""):
                argvs.append(cmd)
        q7 = re.search(r"\| Q-7 \| [^|]+ \| ([^|]+) \|", s).group(1).strip()
        with tempfile.TemporaryDirectory(dir=os.environ.get("TMPDIR", "/scratch/cache")) as d:
            f = os.path.join(d, "img.bin")
            open(f, "wb").write(b"\xff" * 65536)
            script = []
            for a in argvs + ["picotool " + q7.split("picotool ", 1)[1]]:
                a = a.replace("<RAM folder>/plates", f).replace("<RAM folder>/erase-check", f + ".out") \
                    .replace("<file>", f).replace("payload.bin", f)
                script.append(f'{a} >"{d}/o" 2>&1; echo "RC $? {a}"; tr -s "\\n" " " <"{d}/o"; echo')
            r = subprocess.run(["nix", "develop", "--command", "sh", "-c", "; ".join(script)], cwd=SH,
                               capture_output=True, text=True)
            lines = [x for x in r.stdout.split("\n") if x]
            bad = []
            i = 0
            seen = 0
            while i < len(lines):
                if lines[i].startswith("RC "):
                    rc, cmd = lines[i].split(" ", 2)[1:]
                    first = lines[i + 1] if i + 1 < len(lines) and not lines[i + 1].startswith("RC ") else ""
                    seen += 1
                    if cmd == "picotool version":
                        if rc != "0" or not first.startswith("picotool v2."):
                            bad.append(f"{cmd}: {rc} {first}")
                    elif seen == len(argvs) + 1:  # the last run is Q-7's form, which must be refused
                        if rc != "255" or "unexpected option: -o" not in first:
                            bad.append(f"Q-7 form: {rc} {first}")
                    elif rc != "249" or "No accessible RP-series devices" not in first:
                        bad.append(f"{cmd}: {rc} {first}")
                i += 1
            q7_seen = any(ln.startswith("RC 255 picotool load --verify -t bin -o 0x10D00000 ") for ln in lines)
            out(not bad and seen == len(argvs) + 1 and q7_seen and len(argvs) == 5, "picotool",
                f"{len(argvs)} K5.2 argvs + Q-7 run" + ("; " + "; ".join(bad) if bad else "")
                + ("" if q7_seen else "; Q-7's form did not exit 255"))

    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
