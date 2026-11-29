# FOLD-e46 — build erratum E46 (M12 `export`) folded into SPEC_refugium_mr1.md

Source: build branch `claude/project-thread-o0042a` (head `2f793a1`),
`design/SPEC_ERRATA_mr_v0_1.md` §E46 (written against `5db27b2`,
completed at the M12 review folds r1–r4), checked against the build's
`crates/mr-cli/src/export.rs`, `crates/mr-codec/src/seating.rs` and test
names (every test named in the status entry exists on that ref). Build
FOLLOWUPS: `mr-spec-errata-e46`, `mr-spec-try-seatings-seed-in-plate-group`.
Base: master `a727fb6`. Not committed.

## Erratum folded

- §7 `--next`: "k ≥ 1" now reads "k ≥ 0 with a target and k ≥ 1
  without" (window 0 of one target is the discovery hit's `--history`
  command). The discovery-hit sentence now gives that command,
  `mr export <the same arguments> --history --next
  0:<letter>/<len>/<i>:<p>:0`, printed beside each discovery account
  (export never sees a scan result); the `--next` paragraph notes the
  child-entry target form also names a discovery account.

## Readings folded (each *default*, E46)

- §7 child discovery ("less the child a child entry already names"):
  skip only the exact (child, purpose, account 0) a child entry scans;
  every other purpose, and account 0 when the entry names another
  account, still scanned. (Agreed default 1.)
- §5c r22 M2 paragraph (seed/plate disagreement) and §7's seating count
  (old "the seed's seating beside the plate's on each seat where a seed
  and a plate disagree"): the seed is offered only as a whole fill of its
  letter (with a Fingerprints TLV, of its fingerprint's seats), never
  mixed seat by seat; 1 + strays per set of seats; binding ends it;
  Pubkeys-TLV and undecided-group seats excepted; the r3 extension (a
  TLV seat whose fingerprint a given seed has is never another seed's
  candidate). Vector noted: letters A, B, C, A, plates at all four
  seats, 2 strays of letter A, 3 seatings not 9 (corrected at r63 m-2).
  (Agreed default 2.)
- New, the build's open question: under `--try-seatings`, a given seed
  (never a derived child) that could fill a seat an undecided plate group
  holds is also offered there, one extra labelled candidate seating per
  seed per group; the group's other seats take the plates left by §4
  step (3)'s canonical order; the group's factor = plate seatings + those
  seeds, under K!. Checked against §5c: the "a seat left to candidates is
  filled by none of them" sentence now says explicitly that no seed fills
  a seat an undecided plate group holds in the ordinary seating (whole
  fills included), with this labelled candidate as the one exception. The
  hot-seat sentence ((d) not filling a hot seat in an undecided group) is
  unchanged and consistent (children are never offered). Build impact
  (6): differs.
- §7 `--try-seatings`: without the flag a card with an undecided plate
  group emits nothing and says why; seed candidates scanned without it.
- §7 count: K! counts candidate seatings flag or not, applied before
  enumeration, only over emitted members (a card/target with none is
  never refused); every counted seating emitted; missing-seat seatings
  emit nothing and the count says so; count printed on every card first;
  single decided seating unlabelled.
- §7 `--next`: k ≤ 2,147,482, last window prints no next command,
  partial window unreachable; repeats with one k, each a target, union;
  other repeats refused; entry target emits no member; member target off
  card refused; next-window commands keep targets.
- §7 `--heir-file`: tip line; no `mr export` commands; discovery count
  and hit texts; window-0 quick calls under `--history`; undecided reason;
  refused with a `--next` target; privacy line on `--heir-file` runs
  (stderr); write failure a refusal.
- §7: h-form descriptors; `--card` one card per value; `--child` n past
  the given seeds refused; batches (1,000 / 10,000 / 1,000 descriptors).
- Status block only (texts, no rule change): count line, K! refusal
  suffix, undecided message, seating labels, rule:/bound: lines,
  `--child` texts, kind-2 entry lines and labels, 16-seed cap text,
  discovery count and hit lines, `--next` repeat text, target and heir
  file refusals, last-window text; exits per E45 (refusals 1, k bound 2).

Status block: new entry "Build errata E46 fold" (not re-reviewed) after
the hot/cold "keep the flag" ruling, with a 10-item **Build impact** list
(8 match, 2 differ: (6) seed in undecided plate group, (10) mistyped
passphrase vector stand-in).

## Not folded

- No `--passphrase` yet: the build's mistyped-passphrase vector uses
  another seed of letter A as a stand-in. A build gap
  (`mr-m11-passphrase-prompt`); §5c's vector and the prompt stay.
- `clap` `bin_name` pinned to `mr`: implementation detail, no spec text.

No reading contradicted an owner ruling. Closest: the Q8 heir-file
ruling's "Every run prints" the privacy line, read as every run given
`--heir-file` (the line speaks of "this file"): an interpretation, not a
change; flag for review if the owner meant literally every run.

## Notes for review

- The new seed-in-group candidate fills the group's non-seed seats by
  canonical order over the plates left, to keep it at one seating per
  seed per group; a wrong canonical pick there leaves that candidate
  wrong. Alternative (seed × each plate seating of the rest) multiplies
  the count; not chosen.
- `git diff` '-' lines: 14, all intentional edits (no reflow losses); no
  added line over 82 columns.

## r63 fold

Review: `design/agent-reports/REVIEW-mr1-r63.md` (0 Critical /
1 Important / 5 Minor / 5 Nit), all folded, the review's wording used
except where noted. Checked first against the build ref (`2f793a1`):
`seating.rs` `stray_fills` (strays grouped by identical seat set, factor
1 + strays, undecided and Pubkeys-TLV seats excluded), `enumerate` and
`count_with` (no seed offered in an undecided group), `open()`;
`m12_export_stray_seed_whole_fill_count` (letters A, B, C, A, two strays
of A: 3, so a per-seat reading gives 9, not 81); `mr-cli` `export.rs`
(`--history` keeps discovery accounts only when a target narrows,
`history_calls` prints the Core import at k = 0 only, the privacy line
after a successful write); `mr-codec` `export.rs` (`MAX_WINDOW` applied
to k in both modes, `HISTORY_WINDOW` 20: 2,147,482 × 20 + 19 =
42,949,659); the m-r4-1 card in `whole-diff-mr-M12-r4.md` (A, B, A;
wrong plate at seat 0; b1 and foreign c2 at the shared path; seed A:
the build emits 4 seatings, wallet absent).

- **I-1** adopted: §5c's group paragraph now has the seed fix only its
  own seats of the group, drop any group plate equal to a key it
  derives there, and the group's remaining seats take every seating of
  the remaining plates (g!/(g − k)! over what is left; duplicate scripts
  counted once); factor = plate seatings + per seed its remaining-plate
  seatings; guarantee narrowed to "provided the group's other seats'
  keys are among its plates". Vector: m-r4-1, 2 × (2 + 2) = 8 (stray
  factor at @0 is 2; the group has 2 plate seatings and, seed A at @2,
  2 seatings of {b1, c2} at @1), wallet among them. §7 count, status
  (c) and Build impact (6) updated (still "differs"; the (6) vector
  now describes the m-r4-1 card correctly, seed A not seed B, and
  names the count 8); "(… the wallet emitted among 8 seatings)".
- **m-1** §5c: "Seeds whose whole fills cover the same seats … one
  factor of 1 + their number; the factors of different such seat sets
  multiply"; §7 count matching.
- **m-2** §7 vector replaced (A, B, C, A; 3 seatings, not the 9 a
  per-seat reading gives); this report's vector line corrected above.
- **m-3** §7 discovery: "`--history` leaves them out unless a `--next`
  target names one"; `--next`: "`--history`: the address-index window,
  and at k = 0 also the Core rescan of the targeted descriptors". Status
  (e) says the same.
- **m-4** §5c: the overscan sentence (a seed's group seating meets the
  rule's fill of its other seats; scanned and counted, cannot be the
  wallet) and "(never a derived child; a given seed merged with one
  counts as given)", the reviewer's first option: the heir gave that
  seed, so offering it only overscans.
- **m-5** §7: "every seating counted is enumerated, the rule's own
  among them (labelled as below), and one that leaves a seat missing
  emits no descriptor". Deviation: the reviewer's "enumerated and
  labelled" dropped "and labelled" because the same paragraph keeps a
  single decided seating unlabelled. Status (d) aligned.
- **n-1** the Q8 sentence edited in place ("Every run given
  `--heir-file` prints on stderr, once the file is written, …"); the
  gloss sentence dropped.
- **n-2** §5c "in the ordinary seating" → "in the rule's seating or any
  candidate seating"; the group paragraph's closing "ordinary seating"
  → "rule's seating" (so the term appears nowhere).
- **n-3** Build impact (9): "`mr-codec` `export.rs` `h_form`".
- **n-4** §7 count: "(with a Fingerprints TLV, of its fingerprint's)".
- **n-5** §7 `--next`: "The same bound applies under `--history`, whose
  windows of 20 then stop at index 42,949,659"; status (e) "in either
  mode".

Status heading now "Build errata E46 fold, reviewed at r63" with r63's
counts and report, all folded, the r63 fold not re-reviewed. The
"Notes for review" first bullet above is superseded by I-1.

`git diff` '-' lines: 17, each a line rewritten by the fold, none a
reflow loss (r63's two new ones: §7's `--next` "address-index window)"
line and the Q8 privacy line); no added line over 80 columns (three
pre-existing long tails were split at the insertion, not reflowed).

## r64 fold

`REVIEW-mr1-r64.md` (0 Critical / 0 Important / 4 Minor / 1 Nit), all
folded with the report's suggested wording; the rule unchanged.

- **m-1** §5c vector "a `multi` card of letters A, B, A, …"; Build
  impact (6) "the review's m-r4-1 card: `multi`, letters A, B, A, …".
- **m-2** §5c overscan sentence replaced by the suggested one ("meets
  every fill of that seed's other seats; those that give such a seat to
  anything but that seed (a plate, another seed) cannot be the wallet
  but are scanned and counted").
- **m-3** §7 product sentence: "(under `--try-seatings`, plus its given
  seeds' seatings, §5c, *default*, E46)" after "k slots"; the list's
  ", and, under `--try-seatings`, each given seed offered in an
  undecided plate group (…)" removed (the product carries it).
- **m-4** §5c, after "provided the group's other seats' keys are among
  its plates": the report's parenthesis (seeds of one group offered one
  at a time, never together; a wallet two given seeds share in one
  group whose plates lack both their keys is not emitted, *default*,
  E46). Also recorded as Build impact (11) in the status entry, as a
  follow-up (keep, or offer each seed with every other offered seed
  once a count bound argument exists). The rule is not changed.
- **n-1** §5c hot-seat sentence: "(a given seed excepted under
  `--try-seatings`, below)" after "decide it".

Status heading now "Build errata E46 fold, reviewed at r63 and r64",
with r64's counts and report added to the review list. One edit beyond
the list: "the r63 fold not re-reviewed" became "the r64 fold not
re-reviewed", since r64 is that re-review. The m-r4-1 line of (6) was
rewrapped to stay within 80 columns.

`git diff` '-' lines: 20 (17 before this fold; the new ones are the
§5c "the group's seatings decide it …" line, the §7 "slots (every
choice …" line, and a third rewritten line in the same hunks), each a
line rewritten with its text kept in the '+' lines, none a reflow loss;
no added line over 80 columns.
