# REVIEW mr1 r80 (Minor-only re-check of the E49 fold, r79 fixes)

Counts: 0 Critical / 0 Important / 0 Minor / 0 Nit.

Scope: `git diff -- design/SPEC_refugium_mr1.md` on e0fad4c (96 insertions, 10 deletions).

Checks
- m-1, §7a step (2): the lead-achieved sentence now reads "arises on a row whose
  `after()`s move earlier; an unmarked such row is usually found open first (its
  open refusal, below), so in practice it is a marked row with its open-consent
  bit (the build's run)". No fixture-as-consequence claim, no implication that
  only marked rows keep S' = S. Fixed.
- n-1: "Bitcoin Satellite v0.2.4" appears once in the E49 status block (line 2921,
  "v25.0 (as Bitcoin Satellite v0.2.4)"); the only other occurrence (line 10853)
  is pre-existing. Fixed.
- n-2: `export` prerequisites end with "...the repeated passes rely on, r25 N1;
  Core's release notes: 24.0.1 ... #24148, and 25.0 ... #24149)", citations last
  in the parenthetical. Fixed.
- n-3: "from 29.0" is stated as a source fact in §7a "Rehearse before mainnet"
  (tag v29.0, files, PR #22838, v28.0 has neither, release notes silent, build
  asserts from 29.0, only 30.99 and 31.1 run) and in status (d). Consistent.
  PR #22838: a fetch of github.com/bitcoin/bitcoin/pull/22838 returned the
  multipath-descriptors PR ("descriptors: Be able to specify change and
  receiving in a single descriptor string", `<NUM;NUM>`), so the number is
  confirmed as the multipath descriptors PR. The page shown was a stale
  snapshot (status "pending merge"), so I could not confirm the merge or that
  it first shipped in v29.0 from that page; the tag evidence (v28.0 has no
  "multipath", v29.0 does) is in FOLD-e49.md and was not re-run here.
- '-' lines: 10, each read; every one is re-added with its words intact in the
  following '+' lines (re-wrapping only). No content lost.
- Status header reads "reviewed at r79 and r80"; r80 count is TBD, to be filled
  from this report (0/0/0/0). No added line is over 83 columns.

Findings: none.
