# Whole-diff review: JF4 Minors review fold r1, round 2
Range 9465021 (RED) + 48dd273 (GREEN), toolkit manual a1414c3. Verdict: C=0 I=0 M=2 N=3
All of M1..M6, N1..N4 are resolved. The 10 CLI jf4_r1_ rows each FAIL on ae91c65 source (RED commit built in a worktree) and pass at HEAD; the codec N4 row is a guard (passes by design). Full mr-codec (53 binaries) and mr-cli (68 binaries + 18 bin unit tests) suites green at HEAD.
M-a  common.rs card_in_variadic_flag: `--seeds=MR1CARD` / `--keys=MR1CARD` (equals form, which main.rs's hoister treats as variadic) still gets clap's generic "required arguments were not provided: <mr1>"; M4's wording only covers the space form. Exit 2, nothing echoed.
M-b  upgrade.rs read_md1: a damaged string after a single-string md1 card now counts for nothing (M1 fix), so read_md1 reports "several strings that are not one chunk set", hiding the checksum error (M1's class, one case left).
N-a  manual 45-mr.md:82-86 says a fingerprint-less plate is refused in verify/member/address alike; N2's "surplus plate" exception is not mirrored.
N-b  plates.rs has_separated_start branch: a piece "ms1abc,mk1def" inside an mk1 string appends "ms1abc" to the preceding plate (confusing decode error instead of naming the ms1 piece).
N-c  m11_golden_no_secret_in_snapshots failed once with NotFound reading a snapshot during a parallel run (insta temp file race); passes alone. Pre-existing flake.
