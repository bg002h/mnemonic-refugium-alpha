# REVIEW-mr1-r243: re-check of the r242 fold (journeys round 7, the other spec items)

Scope: `git diff 24eb6447 d1cd604e -- design/SPEC_refugium_mr1.md`
(fold `d1cd604e` on branch `claude/spec-thread-4-vlz8ap`, on top of
review r242 at `24eb6447`). This review re-checks r242's 14 findings
and reviews adversarially everything the fold changed. It checks
against the build on `origin/claude/project-thread-o0042a` at `5a05b450`
and its errata. Line numbers are at `d1cd604e`.

Tally (C / I / M / N): 0 / 0 / 2 / 4

## Re-check of r242

| r242 | Status | Where |
|---|---|---|
| I-1 `--hot-on` drops kept lines | Resolved | L13437 to L13456: only the words, the load line and the device line go. The record's "not checked" line, the path and index, and "shares child" stay. Build impact (10)(b) now keeps `beside_words`' other lines. One pin is still missing: M-1 below |
| I-2 §7 `create` unconditional | Resolved | L17076 to L17082 |
| M-1 Build impact (2) | Resolved | entry, Build impact (2), with its test |
| M-2 owner choice 1 | Resolved | entry: "its owner choice 1 pending the owner" |
| M-3 letter line under `--hot-on` | Resolved | L13906 to L13918. Verified: with `--hot-on` the record must name the named card's child letter (L14141 to L14142, "`--hot-on` with a record"), in both forms |
| M-4 tried children | Resolved | the note's bracket (L13447 to L13449), L14193 to L14197, §7a L20961 to L20965, Build impact (10)(b) with a test |
| M-5 pinned constant | Resolved | Build impact (6) |
| M-6 `mr units` | Resolved | L19593 to L19595 |
| N-1 to N-6 | Resolved | entry (1); L19523 to L19524; L17342 to L17343; L17329; L20873 to L20876; the §5c Cited-by list is now in line order |

## Verified

- **Citations, scripted.** All 25 ranges in the "wrong keys" entry's
  Cited-by list (L6644 to L6651) were compared with the old ranges at
  `ffaba7a3`. All 25 are identical text. Every L#### in the new entry was
  printed with the line before and after it. Each one starts and ends
  on the text it claims, except L20873 to L20878: N-1 below.
- **`--hot-on` across the whole spec.** The name question appears in
  the label bound (L16443), §5c *Questions on stdin* (L13661 to
  L13665), §7's order of questions (L17513) and §7 `create`
  (L17076 to L17082). All four now say "unless (or without)
  `--hot-on`". §7a (L20961 to L20965) and §9 (L21581 to L21583) read
  the note. L13006 to L13010 has the owner add the sets. L14193 to
  L14197 sends the tried children to the note. No untouched sentence
  still has a `--hot-on` create ask a name, print the words or the
  load line, or write a device line. The one exception is the merge
  print: M-2 below.
- **The `--min-lead` refusal's units** (L19513 to L19537). <M> picks
  the unit: years in tenths from a year up, whole days from a day up,
  else whole hours. <M> is rounded up and <N> down, so floor(N) < M ≤
  ceil(M), and the two never print equal. "none" covers a lead of 0 or
  less. "less than 0.1 years / 1 day / 1 hour" covers a lead above 0
  that rounds to 0. The rule is complete and consistent with the cap
  line's tenths. §7a L20703 to L20704 quotes the same prefix.
- **The author's doubt: "(as built, E51)" for the as-built load line**
  ("child … is already on the device of set <id> (`--hot-on`): this set
  uses that device; load it on no other device", `hotrun.rs` L1010 to
  L1014). The attribution is right in substance. The line came in with
  commit `25d38fb5` ("JF fix-list Minors and Nits GREEN … the --hot-on
  device line"). It is recorded in errata **E51 "fix-list Minors and
  Nits"** (errata L5722), whose bullet at L5903 to L5904 reads "With
  `--hot-on` the device line names the shared device
  (`jfn_hot_on_device_line`)". That test (`jf_items.rs` L4102 to
  L4117) pins the exact text. No erratum quotes the line, and a grep of
  the errata for "already on the device" finds nothing. "E51" alone
  points at a 2,000-line section and calls the line by another name:
  N-2 below.
- **House style.** All 279 added lines are 74 characters or fewer, with
  no gendered pronoun and no list-marker start. Backticks, quotes,
  parentheses and brackets balance in every changed paragraph. The
  tally lines are in the house form.
- J4 §5 point 1 (spec PR 50's ruling) is untouched.

## Minor

**M-1. Build impact (10)(b) does not name the test that pins the line it
replaces.** The fold replaces the as-built `--hot-on` load line with the
new note (L13441 to L13449; the old line quoted at L13442 to L13444). The build's `jf_items.rs`
`jfn_hot_on_device_line` (L4102 to L4117 at `5a05b450`) asserts that
line under `--hot-on` ("is already on the device of set {id}
(`--hot-on`): this set uses that device; load it on no other device").
It would fail, and the Build impact does not list it.
Fix: add to Build impact (10)(b): "the row `jf_items.rs`
`jfn_hot_on_device_line` (L4102 to L4117) re-pinned to the note".

**M-2. The device-merge print is still unconditional in the spec.**
L13460 to L13464 (untouched in substance): "its line (a `--hot-on`
create prints none, above) **replaces** any earlier line for that device
name, and the owner merges …: `create` prints "device <name>: if an
earlier line names this device, copy its children and sets into this
one"". A `--hot-on` run asks no name, so it has none to print, and
Build impact (10)(b) drops this print (`device_merge_print`). The spec
text does not say so.
Fix: "… `create`, unless `--hot-on` is given, prints "device <name>: if
an earlier line …"".

## Nit

**N-1.** Entry, (9) and Cited-by: "§7a, L20873 to L20878". The
parenthesis that starts at L20876 ("`SEED_1`, a seed by its position,
reads like the kits' `SEED_B`, a seed") ends on L20879 ("by its
letter), and"). Write "L20873 to L20879".

**N-2.** L13444 and entry (10)(b): "(as built, E51)". Write "(as built,
errata E51 "fix-list Minors and Nits", its `--hot-on` device-line item,
pinned by `jfn_hot_on_device_line`)". The errata does not quote the
text and calls it "the device line", so "E51" alone does not lead a
reader to it.

**N-3.** L13447 to L13449: "[, and <L>/<len′>/<j>, … to its tried, not
used list]". A device line that has no tried children has no such list
(L14193 to L14194: the list is the line's optional "; tried, not used:"
tail). Write "[, and <L>/<len′>/<j>, … as its tried, not used
children]".

**N-4.** §7a L20961 to L20964: "with the sets of every note "child …
is already on a device: …" that names one of its children, and their
tried children, which a `--hot-on` create asked the owner to add to
it". "their" can be read as the notes' or the sets'. Write "with the
sets, and the tried children, of every note … that names one of its
children".
