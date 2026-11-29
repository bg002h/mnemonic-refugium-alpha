**⚠ 1 Important (I1: `mask_of_letters` public with an unstated domain, fails open).**

# Whole-diff review: mr#163 W-14 s4 Part A, slice 1 (design/threat + executed advice)

Target: /scratch/cache/w14s4-mr build/w14s4-root, diff 84492d99..93c2b649 (5 commits).
Reviewer: Opus, medium effort. First round (no previous fix commit).

## Findings (appended as found)

### (a) Executed advice: `mr root` (and `mr child`) byte-identity, base 84492d99 vs head 93c2b649

Built `mr` from `git archive` trees of each rev, own target dirs
(`/scratch/cache/whole-diff-w14s4-partA/s1/tgt-{base,head}`), `cargo build --locked -p mr-cli`, toolchain 1.85.0.
Harness `/scratch/cache/whole-diff-w14s4-partA/s1/scripts/diffrun.py` runs each case on both binaries
and compares (exit code, stdout bytes, stderr bytes):

- 20 `--letters` forms (`B,D`, `none`, `C`, `B,C,D`, `P`, all 15, `b,d`, `NONE`, `None`, `B,B`, `D,B`,
  `none,B`, `B,none`, `none,none`, `Q`, `A`, empty, `B,`, `n`, `p,none`) x every source x the spec's
  gate inputs (P, PZ, PV, PO, C, CL, C238, CH, D, D7, D4, short and empty inputs) plus every root fixture
  input (FC237, FD92, FP22, FGP) x 5 passphrase stdins (empty/empty, ab/ab, ab/ac mismatch, EOF, one LF);
  networks signet/mainnet/testnet for `B,D` and `none`; `--help`, missing flags, bad `--from`, repeated
  `--letters`, default network.
- Result: **2234 cases, 0 diffs** (exit 0: 410, exit 1: 872, exit 2: 952, so success, usage and
  refusal paths are all exercised). Spot check at head: `B,D` and `b,d` and `D,B` print fingerprint
  3c69d3d5 (S4-T14) and the S4-T21 line; `None`/`none` the none form; `B,B` "letters B".
- `mr child` imports the moved `mask_letters` and `ask_root_passphrase` (child.rs:22), so it is reached
  too: `/scratch/cache/whole-diff-w14s4-partA/s1/scripts/childrun.py` made roots of input P under six
  masks (plus the A-1 root and a non-A plate) and ran `mr child` with 5 `--letters` forms x 3 passphrase
  stdins x signet/mainnet on both binaries: **240 cases, 0 diffs**.

Verdict (a): no `mr` flag or printed byte changed. No finding.

### (c) Input P as root fixture `FGP`

- The tail is mask-independent (the A-1, A-2, A-5, A-6 roots of P share words 3-23), so `FGP.tail`
  covers every root of P under any mask, exactly as FC237/FD92/FP22 do for theirs.
- `problem()` (fi2_scan.rs:271) admits a fixture-only tail in `crates/*/tests/**` only; in `src`
  string literals, `SPEC_refugium_mr1.md` and TRACE it still fails, and
  `fi_root_no_fixture_list_or_feature_in_src` now adds P's input and tail to its `src` needles and checks
  FGP's tail is not in `PUBLISHED_TEST_TAILS`. So the addition narrows nothing and widens the allow-list
  only for test files, which is where P must live (w14s4_root_texts.rs, root_fixtures/mod.rs).
- Executed: at head, `cargo nextest run --locked -p mr-cli -E 'test(/fi_root_/)'` 12/12 pass. With FGP
  removed from `FIXTURE_INPUTS` and `TEST_FIXTURE_TAILS` (scratch copy), `fi_root_scan_every_letter_a_phrase_is_listed`
  FAILS with "2 unlisted or misplaced: .../root_fixtures/mod.rs and .../mr-codec/tests/w14s4_root_texts.rs:
  pills with tail 137f623e...ec2 is in neither list", so the listed tail is the one the scan computes and
  the entry is necessary. `mr root` still accepts P on signet and mainnet (not in the published list), as
  rows A-1..A-7 require.

Verdict (c): safe; it neither weakens nor widens the published-root scan beyond test files. No finding.

### (b) Design/threat of the new public API

#### I1 (Important): `mask_of_letters` is now public library API with an unstated domain, and it fails open

- **Where:** crates/mr-codec/src/app/root.rs:37-45 (doc line 37; body 38-45); spec S4-1 row
  `mask_of_letters` ("body unchanged") and S4-6/S4-12 (Part B calls it).
- **What:** before this PR the function lived in the `mr` binary crate (mr-cli has no lib target), where
  clap's `PossibleValuesParser` + the upper-casing `.map` guarantee every item is "B".."P" or "none". It is
  now `pub` in mr-codec, which refugium-wallet's mr-gui pins and S4-6/S4-12 tell to call. Its doc says only
  "The 15-bit mask of `letters` (letter B its top bit)". Executed at head (scratch example against
  mr-codec):
  `["b","d"] -> 0x0000` (prints the S4-T22 "names no letter" line), `["None"] -> 0x0004` (letter N),
  `["Nope"] -> 0x0004`, `["BX"] -> 0x4000`, `["A"]`, `["Q"]`, `[""]`, `[] -> 0x0000`,
  `["1"] -> PANIC "attempt to subtract with overflow"` (dev/test profile; it wraps and is skipped where
  overflow checks are off).
- **Concrete failure:** a caller that hands it un-normalised text (lower case, "None", or a letters file
  read without S4-12's check) gets a different mask silently: a different root (the mask is in the
  entropy: P under `["None"]` is not P under none) whose plate names N, or the none mask, with no error.
  This is fail-open, so the likelihood test cannot make it Minor. Part B's spec does guard the one
  planned caller (S4-12: validate the file first, "never mask 0"), so today it takes a Part B bug to
  reach; but S4-1 makes the function public without stating its domain, a spec gap the implementer of any
  caller must rediscover.
- **Fix (no body change, so S4-1's "body unchanged" holds):** replace the doc comment at root.rs:37 with

  ```rust
  /// The 15-bit mask of `letters` (letter B its top bit).
  ///
  /// Each item must be exactly one of "B" … "P" or "none" (mr's `--letters`
  /// parser and mr-gui's letters-file check ensure it); this function does not
  /// check. It reads only an item's first byte: "none", "", "A", "Q" and any
  /// lower-case letter add no bit (so a list of only such items gives mask 0,
  /// the none mask), "None" adds N's bit, "BX" adds B's, and a first byte
  /// below `A` overflows (a panic where overflow checks are on). A letter
  /// named twice is one bit.
  ```

  Run as printed in a scratch copy of the head tree: `env RUSTDOCFLAGS="-D warnings" cargo doc --locked
  -p mr-codec --no-deps --document-private-items` exit 0, `cargo fmt --check -p mr-codec` exit 0; every
  claim in the text is the probe output above. No test is added (doc only), so no RED row. Record the
  doc amendment with Part B's B0 errata (beside PE-2) since S4-1 says the item moves "with its doc
  comment". Whether Part B should instead get a checked parser (`Result<u16, _>` refusing anything but
  "B".."P"/"none") is a product/API point for the architect, not decided here.

#### Other (b) checks, no finding

- S4-1 conformance: all seven items are `pub` in app/root.rs with the S4-1 signatures (`crate::Error` is
  `mr_codec::Error` via `extern crate self as mr_codec`); bodies of `mask_of_letters`/`mask_letters` equal
  base except crate paths; `plate_letters_line` texts equal base L138-L142 and `screen_fingerprint_line`
  equals base L131/L133-L135 (the 2234-case diff confirms); mr-cli's glob re-export keeps `child.rs:22`
  unchanged. S4-2: mr-cli keeps `MASK_LETTERS`, `From`, `RootArgs`, `run`, the prompts and the usage
  refusal. S4-3: the test asserts every listed value (plus `["B","B"]`). S4-4: mr-codec still has no
  `[features]` table (`fi_root_no_fixture_list_or_feature_in_src` passes). S4-5 needs NONE_WARNING,
  TOSS_RULE, T22_ROOT_FORM, the fingerprint line, the G14 line, ENGRAVE and `destroy_line()`: all are now
  public in mr-codec. SPEC_mr_codec_api.md:134-136 names exactly the seven items.
- `screen_fingerprint_line` takes the passphrase as `&str` and returns only the fingerprint line (no
  secret material in its result); its error is `root_master`'s.
- The four gate scripts' `run doc env RUSTDOCFLAGS="-D warnings" cargo doc ...` lines run through
  `run()` (plan-w14s3-gate.sh:43), which execs `"$@"`, so `env` applies the flag as intended.
- TRACE row (TRACE_mr_v0_1.md:7950) follows the W14S3 row convention (L0, kind O).

#### Minors and Nits

- M1 (Minor): crates/mr-codec/src/app/root.rs:56-68 `plate_letters_line` has no stated domain: executed,
  `plate_letters_line(0x8000)` gives "this plate names letters : the letters you PLAN ..." (empty list) and
  `0x8001` names only "P" (bit 15 dropped). Fails closed: `root_from_draws` refuses any mask > 0x7fff
  (root.rs `draws_entropy`), so no root is made with such a mask, and a caller must both bypass that and
  print the line (2 unusual conditions). Fix: add to its doc "`mask` is a root's 15-bit mask (at most
  0x7fff, `root_from_draws`'s domain)".
- No Nits (FGP's doc "rows A-1 to A-7" checked: the other rows that feed `$P`, R-12 and R-13, refuse for
  the passphrase repeat and for usage, so "must accept" is accurate).

Counts from a previous round's fix commit: none (first round).

C / I / M / N: 0 / 1 / 1 / 0
