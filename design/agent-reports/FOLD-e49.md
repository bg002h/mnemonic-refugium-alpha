# FOLD-e49: build erratum E49 (M14, §7a on regtest Core) folded into SPEC_refugium_mr1.md

Source: `design/SPEC_ERRATA_mr_v0_1.md` E49 on the build branch
`claude/project-thread-o0042a`, head `45ae7a2`; build FOLLOWUPS
`mr-spec-errata-e49`; `crates/mr-cli/src/decode.rs`
(`fingerprints_line`), `crates/mr-codec/src/handout.rs`,
`crates/mr-cli/tests/m14_regtest.rs`, `m14_common/mod.rs`; the M14
whole-diff review (`whole-diff-mr-M14.md` m-7). Edited on the working
tree over PR 20 (`e0fad4c`, frozen, unmerged); not committed.

New status entry "Build errata E49 fold, reviewed at r79" (counts TBD),
after the E47 amendment entry, readings (a) to (g), all *default*.

## Items

- **(1) seat fingerprints (erratum).** §7 `decode` now prints, after
  the seat map, "seat fingerprints (the Fingerprints TLV): @0 <8 hex>,
  …" by stored seat, "@i none" for a seat the TLV leaves out, "@i none
  (00000000)" for a declared `00000000`, or "seat fingerprints: none
  (the card has no Fingerprints TLV)", the build's text
  (`decode.rs:135-151`). §7a "Hot device lost or stolen" now says `mr
  decode` prints them. Reading (a); matches the build.
- **(2) the longest-lead rerun.** §7a step (2) now says which lead to
  rerun at: L', the lead achieved (years at 365.25 days, rounded down
  to whole days), or the horizon when `current` meets it within e_hi
  (the usual case), and that the lead-achieved case arises on a marked
  row with its consent bit (S' = S). Reading (b); matches the build.
- **(3) "ends within the heir's scan".** §7 `current` now says the
  refusal also arises at an ordinary `--min-lead` on a row whose
  `after()`s move earlier far enough (a negative shift or a to-deadline
  row), as well as for a `--min-lead` past the scan; the condition is
  unchanged. Reading (c); matches the build.
- **(4) Core multipath.** §7a "Rehearse before mainnet" now narrows
  md's "29.4–31.1 unproven": Core v31.1.0 and v30.99 take `<64;65>` in
  `getdescriptorinfo` and `importdescriptors` (the import deriving the
  split chains), Core v25.0 refuses it with "A function is needed
  within P2WSH" (the text the build asserts), descriptor import only,
  not signers (§9 Q4, Q5 stay open). "From Core 29.0 on" is written as
  the build's reading: I checked Core's `doc/release-notes` for 26.0,
  27.0, 28.0 and 29.0 and found no multipath entry, so it is not
  stated as a release-note fact. §9 Q4 gains the same sentence.
  Reading (d); matches the build.
- **(5) "keeps <keys>' path".** §7 `address` now reads "keeps the path
  of <keys> locked or `off`", as the line's first clause words it.
  Reading (e); the build must change (`mr-codec` `handout.rs`,
  `m11_address`), with the toolkit manual in lockstep.
- **(6) `member --for-spend`'s help.** The build's own text; §6
  already says an open slot needs `--open-slot`. Recorded as reading
  (g); no spec change.
- **The Core version text.** The spec has no §14; the claim (v24 for a
  watch-only `wsh()` miniscript wallet, v25 to spend) is the spec's
  existing text (status r25 N1 at L373 and §7 `export`'s prerequisites),
  which the M14 review m-7 corrected the build to. Verified against
  Core's release notes: 24.0.1, "The `wsh()` output descriptor was
  extended with Miniscript support. You can import Miniscript
  descriptors for P2WSH in a watchonly wallet to track coins, but you
  can't spend from them using the Bitcoin Core wallet yet" (#24148);
  25.0, "Descriptor wallets can now spend coins sent to P2WSH
  Miniscript descriptors" (#24149). The `export` prerequisites now cite
  both. Reading (f); no build change.

No reading contradicts an owner ruling (the `00000000` display in (1)
names the bytes, so it decides nothing and hides nothing; ruling (2)
as scoped is about tests, not prints).

## Not folded

- The build's driver, run script, CI job and Core download script
  (`scripts/regtest-spend/`), and FOLLOWUPS `mr-m14-regtest-in-ci`:
  build and CI matters.
- E49 (4)'s run logs and the per-version list beyond 25.0, 30.99 and
  31.1.

## '-' lines

`git diff e0fad4c`: 10, each read. All are in-line insertion points or
line splits with every word kept: `decode`'s seat-map line, `address`'s
two migrating lines ("<keys>' path" replaced by "the path of <keys>",
the one intended text change), `current`'s "ends within the heir's
scan" line, `export`'s Core versions line, §7a step (2)'s rerun line,
the lost-device recipe's two lines, the Rehearse line and §9 Q4's
SPENDTEST line. No vector or requirement was lost. No added line is
over 83 columns.

## r79 fold

Review r79 (0 Critical / 0 Important / 1 Minor / 3 Nit), all folded
with the reviewer's proposed fixes.

- **m-1.** §7a step (2): "The lead-achieved case arises on a row whose
  `after()`s move earlier; an unmarked such row is usually found open
  first (its open refusal, below), so in practice it is a marked row
  with its open-consent bit (the build's run)." The test fixture is no
  longer stated as a consequence, and the text no longer implies that
  only marked rows keep S' = S.
- **n-1.** The status line now says "v25.0 (as Bitcoin Satellite
  v0.2.4)", once.
- **n-2.** `export`'s prerequisites: the release-note citations moved
  to the end of the parenthetical, after "and for the fast block-filter
  rescan the repeated passes rely on, r25 N1".
- **n-3.** "From 29.0" is now a source fact in §7a "Rehearse" and
  status (d): multipath parsing (miniscript included) and the split
  `importdescriptors` first appear at tag v29.0
  (`src/script/descriptor.cpp`, `src/wallet/rpc/backup.cpp`; PR
  #22838), v28.0's have neither, the release notes do not mention it,
  and the build's row asserts it from 29.0 on (only 30.99 and 31.1
  run). Checked: `descriptor.cpp` and `backup.cpp` at tag v28.0 contain
  no "multipath"; at v29.0 they contain 33 and 5 matches
  (`ParseKeyPath`'s `allow_multipath`). The PR number is the
  coordinator's and the reviewer's; its GitHub page could not be read
  from this session.

Status: "reviewed at r79 and r80", r79 filled (0 Critical / 0 Important
/ 1 Minor / 3 Nit, all folded), r80 TBD (a Minor-only re-check).

'-' lines against `e0fad4c`: 10, each read. The set is the one checked
before, except that `export`'s line split moved by one line ("…as run
in §9 Q4, and for the fast" is kept as it was; "block-filter rescan …
and a `tr()`" is now split, every word kept). No vector or requirement
was lost; no added line is over 83 columns.

## r80

r80 (`REVIEW-mr1-r80.md`, a Minor-only re-check): 0 / 0 / 0 / 0.
