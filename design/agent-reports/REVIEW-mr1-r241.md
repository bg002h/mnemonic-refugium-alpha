# REVIEW-mr1-r241: re-check of the r240 fold (journeys round 7, the other spec items)

Scope: `git diff 2ad75923 032ab579` (fold `032ab579` on branch
`claude/spec-thread-4-vlz8ap`): `design/SPEC_refugium_mr1.md` and the new
`design/FOLLOWUPS.md` entry `mr-r7-spec-thread-items`.
This review re-checks r240's 17 findings and reviews adversarially
everything the fold changed. It checks against the build at `5a05b450`
(`origin/claude/project-thread-o0042a`) and against mk-cli 0.12.1 from
crates.io (`src/cmd/encode.rs`, `src/cmd/mod.rs`). Line numbers are at
`032ab579`.

Tally (C / I / M / N): 0 / 2 / 2 / 2

## Re-check of r240

| r240 | Status | Where |
|---|---|---|
| I-1 sheet xpubs in the bag | Resolved | L17225 to L17229 and L17263 to L17277 now print XPUB, pointing outside the bag. The printed lost-bag text now disagrees with the new reason: M-2 below |
| I-2 `--hot-on` device line | Mostly resolved | L13388 to L13401, L13405, L13606, L16382, L17447, §7a L20885 to L20888, §9 L21504 to L21506. One untouched sentence still contradicts it: I-2 below |
| I-3 default and tail | Resolved | L19447 to L19466 |
| M-1 units | Resolved, with a rounding gap | M-1 below |
| M-2 J4 N2 reason | Resolved | L12589 to L12592 |
| M-3 route command | Resolved, but its new reason is false | I-1 below |
| M-4 stale bag | Resolved | L18520 to L18525 |
| M-5 `@I=sc:X` | Resolved | L11262. L12390 and L15039 print filled values, so keeping them lowercase is right |
| M-6 sealed bag, hot seat | Resolved | L11252 to L11255, L11283 to L11289 |
| M-7 R7-18 | Resolved | L9356 to L9364; FOLLOWUPS `mr-r7-spec-thread-items` |
| N-1 to N-3, N-5 to N-7 | Resolved | |
| N-4 tally line form | Partly | N-2 below |

## Verified

- **(a) flags.** mk-cli 0.12.1 `EncodeArgs` has `--xpub`,
  `--origin-fingerprint`, `--origin-path`, `--policy-id-stub`, `--from-md1`
  and `--privacy-preserving` (`encode.rs` L18 to L40). So the new route
  `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH"
  --policy-id-stub STUB` and its `--privacy-preserving` alternative are
  spelled right. They match the kit-plate lines (§7 *Kit plates*).
  `--origin-path` goes through `DerivationPath::from_str` (`mod.rs` L50).
- **(d) citations, scripted.** Every L#### in the new entry was printed
  with the line before and after it, and each points at the text it
  claims. The "wrong keys" entry's 21 ranges were compared line by line
  with the same ranges at `d381f541`: 20 are identical, and §5c L12540 to
  L12652 differs only by this fold's own rewording of L12589 to L12592.
- Build impact: `kits.rs` L2442 (the `--from-md1` format string),
  `hotrun.rs` `beside_words` L959 and `words` L1022, `history.rs`
  `device_line_tried` L1798 (called from `creator_notes` L1862). All
  match.
- House style: all 307 added lines are 74 characters or fewer, with no
  gendered pronoun and no list-marker start. Backticks, quotes,
  parentheses and brackets balance in every changed paragraph. The
  FOLLOWUPS entry has the file's fields.

## Important

**I-1. "`mk encode` refuses `--privacy-preserving` beside `--from-md1`"
is false. Because of it, the spec withholds a route that works and
files a follow-up for a gap that does not exist.**
L11295 to L11297 (§5c), entry L6785 to L6786, FOLLOWUPS L1171 ("give a
route for an `upgrade` set whose md1 carries no fingerprints, since `mk
encode` refuses …").
In mk-cli 0.12.1, `encode.rs` `run` refuses only `--privacy-preserving`
beside `--origin-fingerprint` (L67 to L71). `--from-md1` merely adds a
stub (L77 to L79). `(None, true)` then gives no fingerprint (L86 to
L91). No clap `conflicts_with` ties the two flags, and nothing else in
`src/` mentions them together. So `mk encode --xpub XPUB --origin-path
"PATH" --privacy-preserving --from-md1 MD1` mints a plate with no
fingerprint and the md1's stub, which is what an md1 without
fingerprints needs.
This is an external-tool fact, which CLAUDE.md requires to be checked
against the source.
Fix: in the `upgrade` clause (L11256 to L11259) print
`--privacy-preserving` in place of `--origin-fingerprint FP` when the md1
declares no fingerprint for the seat. `upgrade` holds the md1, so it can
print only the form that applies, as the route above it does. Reword the
reason at L11293 to L11297 and L6783 to L6786. Remove "and give a route
… beside `--from-md1`" from the FOLLOWUPS entry, or restate it as a
build change (`bag_step`, L2442, prints the right flag).

**I-2. One untouched sentence still has `create` writing the shared
sets on the device line.** L12961 to L12963: "`create` prints the sets
sharing the hot device into the kit notes, on that device's line (one
device, one child, below), since no card names the other sets its hot
device serves." Sets share a device only through `--hot-on`, and under
`--hot-on` `create` now prints no device line (L13388 to L13392,
L13405). So the sentence now contradicts §5c, §7a L20885 to L20888 and
§9 L21504 to L21506.
Fix: "the owner adds the sets sharing the hot device to that device's
line in the kit notes, as the note a `--hot-on` `create` prints asks
(one device, one child, below), since no card names the other sets its
hot device serves".

## Minor

**M-1. The unit rule can print equal numbers in a refusal that says one
is short of the other, and it can mix units.** L19451 to L19456.
<M> and <N> are both rounded down: to tenths in years, or to whole days.
So `--min-lead 3700` (10.13 years) against an e_hi lead of 3,690 days
(10.10 years) prints "`--min-lead` 10.1 years (the longest is 10.1
years)". The same happens with days for a time lead such as 30.5 days
against 30.2 days.
Also, "("N hours" under a day …)" applies to <N> alone, so `--min-lead`
30 days against a lead of 5 hours prints "30 days (the longest is 5
hours)". That breaks "both in one unit".
Fix: round <N> down and <M> up, or print both at the next finer unit
when they would print equal. Let the hours and under-an-hour forms
follow the larger of the two, or state that <N> alone may drop to hours.

**M-2. The lost-bag step's printed text now disagrees with the reason
the fold gives.** L11245 to L11247 print "if the seal is broken or the
bag is lost, whoever opened or holds it can see every address and
balance of this set". The new reason (L17268 to L17272; entry L6795 to
L6797) says "a bag found without its kit still finds no address where
the card does not key those seats". Both cannot stand unqualified.
Fix: keep the printed warning, which is cautious on purpose, and add
to the reason at L17268 to L17272: "the lost-bag step still says to
treat a lost bag as exposure, since `mr` cannot tell whether the finder
also holds the kit".

## Nit

**N-1.** L13393 to L13395 (and the entry at L6879 to L6880): "add set
<id> to the device line … that lists child <len>/<i> of seed <L>" is in
the singular. A child can be on more than one line: a synced device's or
a backup's (§7a L20888 to L20890, §9 L21510 to L21512), or after an owner
kept two lines. Say "to each device line … that lists child …", which
also matches §7a's "every note … that names one of its children".

**N-2.** L6951 to L6952: the review tally lines are still not in the
house form (r240 N-4). Write "Reviews
`design/agent-reports/REVIEW-mr1-r240.md`: 0 / 3 / 7 / 7, and
`design/agent-reports/REVIEW-mr1-r241.md`: …, folded.", as at L6757.
