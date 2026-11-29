# REVIEW-mr1-r232 — Sonnet re-check of the r231 fold (4c7ee21f)

Scope: `git diff e2640761 4c7ee21f` (design/SPEC_refugium_mr1.md +119/-111
over 9 hunks, design/FOLLOWUPS.md 2 lines): the fold of r231's 3 Minors
and 6 Nits (`agent-reports/REVIEW-mr1-r231.md`) into the §4 entry "Build
readings of PR 55" and the body passages it cites. Build checked: master
`ca8a7c42` (`crates/mr-cli/src/create/sibling.rs`,
`crates/mr-cli/src/repair.rs`, `crates/mr-cli/src/exit_codes.rs`,
`crates/mr-codec/src/kits.rs`). Line numbers are the spec at `4c7ee21f`
unless a file is named.

Tally: 0 / 0 / 1 / 4

## r231 findings

- **M-1: resolved.** `design/FOLLOWUPS.md` L829 gains "; ruled 2026-10-06
  05:39 UTC, Brian, decision card, "Keep 1": exit 1 (spec §7 *Input and
  output*, build readings of PR 55, item 6)", the fix verbatim; L831's "by
  default" is now "(owner ruling, build readings of PR 55, item 6)". Both
  edits sit on master's text and change nothing else. See N-4 for the
  bold phrase left standing. The build-thread note (errata E56 choice 39's
  "Brian decides; if exit 2 wins, …", errata L11023 to L11025, and
  "Spec-thread items: … the exit-code list (choice 39) if exit 2 is
  chosen", L11042 to L11043) is unchanged, as this fold's scope excludes
  the errata — carried forward for the build thread.
- **M-2: resolved.** The item 6 erratum now reads "(L5971 to L5973) is
  settled, and its "by default" and *default* (L5965 to L5966) read as
  the owner's ruling" (L6345 to L6347); L5965 holds "exit 1, by default"
  and L5966 "(*default*, as built, E56 choice 39", so the cite is exact,
  and L5965 to L5966 is added to the "Cited by § and line" list (L6351).
- **M-3: resolved.** Both markers now read "(*default*, not yet built: one
  text in every verb, …": §3 `repair` L7825 and entry L6307. Checked
  against the build: `repair.rs` L27 to L29 adds a tail only where
  `matches!(e, Error::Uncorrectable)`, so neither the over-93 nor the
  under-13 tail exists in `repair` at `ca8a7c42` — "not yet built" is
  right. See N-2 and N-3 for two side effects of the rewrap.
- **N-1: resolved.** "the creator's executor-only-plate lines (§5c), and
  §1a's note on them, which need them, are absent" (L8236 to L8237) and
  the entry's "(§5c) and §1a's note on them are absent" (L6326 to L6327).
  The build agrees: `kits.rs` L2278 to L2282 pushes
  `executor_plates_note` only `if !seats.is_empty()`, and `seats` comes
  from `executor_only_plates`, which returns none with no `mk encode`
  input.
- **N-2: resolved.** "the two suffixes in that order when both apply
  (L896 to L929)" (entry L6282 to L6283) and, at §5c, the same with the
  worked form "as "md1 <prefix> at <path> (the <flag> value <k>)"" (L10814
  to L10815). The build cite is right: `sibling.rs` L896 to L908 is the
  `dup` loop that writes `format!("{} at {}", …)` (L905), and L924 to L929
  the `same` loop that appends `" (the {} value {k})"` (L927) to the name
  the first loop already rewrote, so the order is forced and both apply to
  r231's three-md1 case.
- **N-3: resolved.** "E56 "Spec PR 55 build", "Review r2 fold"'s re-check
  M-2" (L6319) and, at the other site, "E56 "Spec PR 55 build", "Review r2
  fold", r2-A M-1" (L6376 to L6377). Both were fixed, as r231 asked.
- **N-4: partly resolved.** The §4 lead's marker block is rewrapped and
  the two stubs r231 named are gone (old L8687 60 and L8689 58 are now
  L8694 69, L8695 65, L8696 66), but the rewrap puts a new one at
  **L8698, 58 characters** — see N-1 below.
- **N-5: resolved.** "any note there that exit 2 is still open **is to be
  removed** (bg002h/mnemonic-toolkit, …" (L6404 to L6405), and every
  "05:39" in the spec now carries UTC: L6225, L6341, L15218 — those are
  the only three occurrences, and FOLLOWUPS L829's new clause gives UTC
  too.
- **N-6: resolved.** "journeys r3 J5 N-4" at both sites (entry L6280, §5c
  L10812).

## What else was verified and holds

- **Every line cite in the entry lands** at `4c7ee21f`; 24 checked, all
  the ranges this diff touched among them. The markers: L7815 (§3
  `repair`'s "(*default*, as built, errata E56"), L8137, L8147, L8155,
  L8175 (§3 *Card length*'s line, runs, digest-line ending and checksum
  pointer, each on its "(*default*, as built"), L8693 (§4's round lead).
  The erratum cites: L5965 to L5966, L5971 to L5973, L6004 ("compare them
  with <N>,"), L6023 ("each with a note on a key at its own seat index"),
  L6024 ("<keys> are round <x>'s"), L6089 to L6091 (the exit-2 branch),
  L3790 to L3794 (the mr1 every-kit clause), L10785 ("an md1's kit has
  none"). The "Cited by § and line" list: L7815 to L7827 (exactly the
  reworded `repair` sentence), L8175 to L8214, L8220 to L8245 (opens on
  "Test vectors (FOLLOWUPS"), L8673 to L8682 and L8701 to L8708, L10785
  and L10807 to L10820, L15217 to L15224. Every old cite shifted by the
  right amount: +7 up to the §5c hunk and +8 after it, matching the
  hunks' deltas (0, +1, +2, +3, +1, 0, 0, 0, +1, 0 = +8, the file's
  20867 → 20875).
- **Build cites added are correct.** `sibling.rs` L896 to L929 as above;
  `kits.rs` L674 is `pub card_length: Option<String>` and L2501
  `pub fn card_length_words<S: AsRef<str>>(strings: &[S])`, so "which
  takes strings" holds; `kits.rs` L2388 `executor_plates_note` is §1a's
  note. The new Build impact clause's "exit 2" is right:
  `repair.rs` L36 returns `exit_codes::REPAIR_FAILED`, which is 2
  (`exit_codes.rs` L20), and §3 L7805 to L7806 and §7 L15225 give
  `repair` 0, 5 and 2.
- **Word-level diff loses no other text.** Every deletion is a rewrap or
  one of the superseded strings: the old line cites, "05:39" without UTC,
  "(*default*:" without "not yet built", "journeys J5 N-4", "goes", the
  two `Reviews:` tallies. Two wordings did change and are below (M-1,
  N-3). Quotes and backticks balance in each hunk: the double-quote count
  moves 0, 0, +4, +4, 0, 0, 0, 0, +2, 0 and backticks 0, 0, 0, +4, +2, 0,
  0, 0, 0, 0 — every delta even, each one accounted for by the new quoted
  heading, quoted text or code span; no added line has an odd backtick
  count.
- **Style on changed lines.** No spec line over 74 characters (the two
  long added lines are FOLLOWUPS bullets, that file's own one-line
  format). No gendered pronoun; no line starting with a list marker;
  every added *default* gives a reason (L6283, L6307, L6314, L6328,
  L7825, L8238, L8693, L10815), and item 6 is correctly no longer a
  *default* (L15218 "owner ruling"). Of the nine short added spec lines,
  eight are forced by the next token or are the paragraph's end: L6292
  (next is a 45-character identifier), L6326 ("executor-only-plate" would
  make 77), L6337 ("`--hot-child`," 76), L6338 ("`--bundle-account`," 75),
  L6355 (a 30-character path), L6385 (a 30-character path), L6388 and
  L6389 (22- and 25-character code spans), L6408 (paragraph end; L6406 to
  L6408 are short by design, keeping each tally on one line, per
  `4c7ee21f`'s own message). The ninth is N-1.
- FOLLOWUPS is otherwise untouched; `git status` is clean and nothing is
  committed beyond the two commits under review.

## Minor

**M-1. "CLI" is dropped from §3's "where CLI rows pin the real one"**
(L8245). The sentence now reads "a placeholder `mk encode` line would pin
a creator's line that no run prints, where rows pin the real one" — but
the whole contrast is between the *codec vector*, which would hold the
placeholder, and the *CLI* rows that pin the real line, and the entry's
own copy of the sentence still says "where CLI rows pin the real one"
(L6336), so body and entry no longer match where r230 I-1 set them to.
The loss is a width artefact: inserting "and §1a's note on them," (N-1's
fix) cost 23 characters and the block was held to 8 lines, where " CLI"
would make L8245 75. Fix: let the block take a ninth line — rewrapping
L8238 to L8245 at 74 with "CLI" restored gives eight lines of 69 to 74
and "one)." as the ninth, which is the paragraph's end and so allowed.

## Nit

**N-1. The §4 rewrap moves r231's ragged stub rather than removing it**
(L8698, 58 characters, against 65 to 74 on L8691 to L8697 and L8699 to
L8704). It is not forced: the next token is the code span `--round @j=R`,
14 characters, so L8698 would be 73 with it. Reflowing L8695 to L8701 at
74 — keeping the quoted heading "Spec PR 55 build" whole on L8694, as
r231 allowed — fits the same seven lines at 71 to 73 with the slack at
the block's end; moving one or two words across L8696 to L8699 is enough
to get every line over 62.

**N-2. §3 `repair` and the entry now paraphrase each other differently**
(L7826 to L7827 "and true in `repair` too, since `repair` refuses such a
string before correcting" against entry L6308 to L6309 "and true in
`repair`, which refuses such a string before it corrects anything"). The
entry is meant to quote the body's reason, as the other items do. The
shortening paid for "not yet built" on L7825. Fix: restore "before it
corrects anything" in §3 and rewrap L7821 to L7827 (it reaches 74 in the
same seven lines), or shorten the entry's copy to match.

**N-3. The new Build impact clause restates verbs already listed**
(L6383 to L6385: "in `repair`, the 97-character and 15-character strings
refused with the same tails as in the other verbs, "`mr repair` cannot
correct it" included in the first, exit 2"). L6372 already gives the
97-character string "in `decode`, `verify`, `units` and `repair`" and
L6378 the 15-character one "in `decode` and `repair`", so a reader meets
`repair` twice. What the clause actually adds is the exit code and the
repair-side tail. Fix: fold those two facts into the existing clauses —
"… and `repair`, exit 2 there, with "`mr repair` cannot correct it"" at
L6372 and "exit 2 in `repair`" at L6378 — and drop L6383 to L6385.

**N-4. FOLLOWUPS L829 still opens "OWNER CHOICE R6-9, pending Brian"** in
bold, with the ruling appended at the end of a 1,217-character bullet.
r231's fix was to append, and the fold did exactly that, so this is not a
missed fix; but the bold phrase is what a skimmer reads, and it now
contradicts the same line. Fix (optional, docs only): make it
"**OWNER CHOICE R6-9, ruled: E56 choice 39**".

## Not findings

- The §5c worked form (L10815) gives "md1 <prefix> at <path> (the <flag>
  value <k>)" with one <path>, where the first suffix is
  "at <path>[, <path>…]". It is an example of the order, and the general
  form is two lines above; keeping both lists in it would not fit.
- The entry's "§4 (L8673 to L8682, …)" opens mid-sentence, on "own seat
  index in another round (a note of another kind beside it". That is
  item 3's clause, which is what the cite names; r231 accepted the same
  shape for L15217.
- FOLLOWUPS L848's "`None` by default" and L1028's "*default*" are other
  entries, untouched and out of this fold's scope.
- The toolkit manual `45-mr.md` was not checked (not checked out), as the
  entry itself says at L6405.

## Disposition (spec thread)

- M-1: folded; "CLI rows" restored on the same line (now "a creator's
  line no run prints, where CLI rows pin the real one").
- N-4: folded; the bullet's opener now reads "R6-9 an owner choice,
  ruled Keep 1 (E56 choice 39)".
- N-1, N-2, N-3: kept. Each fix moves or adds lines and shifts the
  entry's cites for a cosmetic gain; the texts are correct as they stand.
