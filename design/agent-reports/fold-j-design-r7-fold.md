# Fold J design note: r7 fold, author report

Branch `spec/fold-j`. Base `040b9166`. Fold commit `7b2eee2a`
(`design/DESIGN_fold_J.md` only). FOLLOWUPS commit `f704ab4b`. Both are
pushed. Sources, unedited: `fold-j-design-r7.md` (r7) and
`fold-j-minors-audit.md` (audit). Owner rulings 2026-10-13, as briefed.

**Stop questions: none.** Every find-string matched exactly once where it
was applied. No two texts conflicted.

## Items folded, by id

**Review r7 (report's fix texts)**
- I-1 (1): part 1 now carries `--network <net>`.
- I-1 (2), "What "…" stands for":
  - the sibling answer;
  - the template's table flags;
  - AT21 (2)'s `--keys @<s>=KEY`.
- I-1 (3): H-K source line, the `--sibling` tail.
- I-2: part 3, <map> letters and <s>.
- I-3 (a): AT21, where the H-R hot line goes.
- I-3 (b): §7.2 conventions, `<fp>` is printed as is.
- I-4: §4.5, the thief's-keys bullet and the `--destroyed` bullet.

**Minors audit (its fix texts, 15 items)**
- r4 M-11 (I-d), steps 1-3, applied before r7 I-1 (2). Step 3 is a
  §7.2 convention line.
  - **Correction (controller review of `7b2eee2a`):** "steps 1-3" was
    wrong. Only step 1 was applied. Steps 2 (§2.1 `--hot`/`--hot-on`
    bullet) and 3 (§7.2 KEY convention) are missing from `7b2eee2a`;
    `fold_r7.py` has no edit for either. A corrective commit is owed.
- r3 M-4 (I-c): AT21, AT9 (second form) and AT14 ("swept or dropped").
- r2 M-D and M-E (I-b), **option B** per the owner:
  - A's texts: the AT76 append and the AT78 "(choose word 1 …)" text;
  - B1: §2.1 "Which replacement `create` read";
  - B2: the "Why `--word1`" span;
  - B3: new row AT88;
  - B4: AT78 "Name each replaced seat's seed …".
- r1 M11 (I-a):
  - step 1, appended to the §4.5 `root` bullet;
  - step 2, new row AT87;
  - step 3, applied after r7 I-4.
- r5 N-3: merged into I-a step 3.
- r5 M-2 and r7 M-1, by the audit's merged text:
  - (1) AT18;
  - (2) §2.1 H-R;
  - (3) AT81's where column and §2.1 "it uses seat `@<h>`".
- r7 M-2: appended to "What "…" stands for".
- r7 N-2: AT47's lead-in.
- r7 N-1, r5 N-1, r6 N-1: Status sentences.
- r6 N-2: FU, r5 entry "Where:" gains §3.2. This is in the FOLLOWUPS
  commit.
- r1 M3, steps (1)-(6): O28 = B, O29 = A and O30 = B recorded in the §7
  intro, in O28, O29 and O30, in §5.1, in §4.5 and in "Commands checked".

**Status**
- New r7 sentence: r7 0C/4I/2M/2N, the minors audit, and the owner
  rulings, option B included.

**FU (`f704ab4b`)**
- The 2 audit annotations:
  - r2 M-C closed by fold r6;
  - r1 M2 "do not fold verbatim", with the audit's reason.
- New entry `mr-fold-j-design-r7-must-decide`:
  - status `deferred-minor`, owning phase J1 spec;
  - the 29 items, each by id with its source entry;
  - "the J1 spec brief must list every item below, and the J1 spec must
    decide every one".
  - r7's own Minors and Nits: all four are among the 15, so none is
    filed there (the entry says so).
- The 11 folded FU items are marked closed in their entries:
  - r1 M3, M11;
  - r2 M-D, M-E;
  - r3 M-4;
  - r4 M-11;
  - r5 M-2, N-1, N-3;
  - r6 N-1, N-2.

## Changed and new AT rows

- **Changed** (marked "Changed by fold r7 (2026-10-13): re-approve"; the
  source column gains the r7 or audit citation): AT9, AT14, AT18, AT21,
  AT47, AT76, AT78, AT81.
- **New** (marked "New in fold r7 (2026-10-13): approve"): AT87, AT88.
- **AT count:** 88 by `^\| AT[0-9]+ \|`, contiguous AT1-AT88.
- **Reached through §2.1 with no row edit**, as r7 I-1 (3) says:
  - AT47's H-K lead and AT80's kept and seatless forms print the new
    H-K source tail;
  - every composed command (AT18, AT21, AT47) takes the new part 1 and
    "…".
  - Not marked.

## Gate (also in `7b2eee2a`'s message)

- `cargo build --locked`: Finished. `mr 0.1.0-dev (040b9166)`.
- Flags in the changed and new rows and in the diff's added lines,
  checked against `mr create --help`:
  - present: `--help --hot-child --hot-parent-fp --keys --network
    --no-other-cards-on-these-paths --preset --retire-child --role
    --room --root --seat-map --seeds --shapes --sibling --slots --word1`;
  - absent, as expected: `--addendum-to --replace --root-first-card
    --supersedes`, and `--destroyed --root-letters`, which belong to
    `mr lost-or-stolen` (exits 2);
  - `--card` is not in the added lines.
- Find-strings: 37 replacements, 1 span (I-b B2), 2 row insertions,
  8 row markers and 1 Status insert. Each matched once.
- No model ids or email added (grep).
- The fold commit touches the DESIGN file only.

## Transcription notes (mechanical choices, for the reviewer)

1. **Matching and wrapping.**
   - Find-strings matched across line wraps: any run of whitespace in a
     find-string matched any run in the file.
   - Where a match spanned wrapped lines, the replacement sits on one
     long line. No paragraph was reflowed.
2. **r7 I-1 (3) anchor.** "when <P> fills a seat of the card;" also ends
   H-R's line. The H-K append was anchored by the following "- H-S:".
3. **r7 M-1.** The audit's merged text (with r5 M-2) was used, not
   r7's own M-1 text. Owner ruling (2) puts r7 M-1 among the audit's 15,
   with the audit's text.
4. **r7 N-2.** "Append to AT47's lead-in" was placed before the
   lead-in's colon, joined by ", ". Result: "…each part when its
   condition holds, each part on its own line, its quoted pieces joined
   as written: "next:"".
5. **AT9's new form** follows AT86's two-form pattern: `"…sweep its
   funds". Or, a shape the successor drops: "…"`.
6. **r1 M3 (2).** "**Ruled** (owner 2026-10-12)." is placed at the end
   of each recommendation paragraph. In O30 it follows the sentence that
   step (3) replaced. O30's "Recommendation: **B**:" runs on with a
   colon, so the end of the paragraph is the only well-formed spot.
7. **r7 I-4 (b).** The fix text's trailing comma is kept verbatim. It
   reads "…each with every other seat its seed fills, (and, when the hot
   parent …".
8. **I-c AT9 and AT14 lines are included.** The audit's table calls them
   "owner-approved additions", and the owner ruled the 15 items with
   their fix texts.
9. **Source-column citations** were added to the changed rows, as
   earlier folds did.
10. **r6 N-2.** §3.2 was inserted into the r5 FU entry's list as
    "§2.1, §3.2,".

## Observations (not stops; no text was given, so nothing changed)

- **§2.4 still says O28 is open.** Line ~1057 reads "the new set is
  open: O28 (§7.3)." r1 M3's steps do not name it.
- **§2.1 hot-seat bullet.** After r5 M-2/r7 M-1 (3), the next sentence
  still reads "When it does not use `@<h>`". "it" now refers back to
  "The file".
- **§3.1 does not say how a privacy replacement names its letter.**
  Line ~1019 is consistent with AT88, but under option B the letter
  needs `--word1 @<i>=` with the seed's own word 1.
