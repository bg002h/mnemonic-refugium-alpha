# REVIEW-mr1-r228 — build readings of PR 54 (a0ae68f4)

Scope: `git diff e0f7b16e a0ae68f4` on `design/SPEC_refugium_mr1.md`.
The diff is one new §4 status entry, "Build readings of PR 54"
(L6161 to L6211). Checked against build `9cfcc8d6` on
`claude/project-thread-o0042a`, read with `git show` in
`/home/claude/mr-build`. The two pinned rows were run in a scratch
worktree, which was removed afterwards.

Tally: 0 / 0 / 0 / 3

## Verified

- Commits. `9212ca7` (PR 51/52 Minors fold, "E42 singular text row"),
  `366822d9` (RED), `fd55c670` (GREEN) and `86a73398` (review r1 fold)
  exist, and each is an ancestor of `9cfcc8d6`. `9212ca7` adds
  `pr52_export_no_seating_head_one_undecided_seat` to
  `crates/mr-cli/tests/pr48_build.rs`. The test's banner cites "review
  whole-diff-mr-pr51 r1 M-2", which matches the entry's "its review r1
  M-2".
- `mr-cli/tests/pr48_build.rs` L377 is
  `fn pr52_export_no_seating_head_one_undecided_seat`. The construction
  matches the entry:
  - `fx.shared_path = true`.
  - Fingerprints are declared.
  - Plates 0 and 2 are the true plates.
  - The plate for seat @1 is `plate_of(1, tag "pr52-disputed")`.
  - The run uses `--next 0:1/1` without `--try-seatings`.
  - The assertions are: the head ends "no seating fills it (seat @1
    undecided)", `lacks "missing)"` and `lacks "seats @"`.
- `mr-cli/tests/pr54_build.rs`:
  - `fn coin0` is at L36 to L53.
  - `fn pr54_export_coin_type_warning_tagged_per_card` is at L72.
  - The lines are the same at `366822d9`, `fd55c670` and `9cfcc8d6`.
  - `coin0` sets `fx.shared_path = true`, then overwrites
    `d.path_decl.paths` with `Shared(m/48'/0'/0'/2')`, then encodes. This
    matches "given the shared origin path ... before it is encoded".
- Fixture coin type 1'. `m11_common/mod.rs` `Fx.shared_path` is passed
  to `SeatCase.shared_path`, at L217. `corpus_m10a.rs` `SeatCase::card`
  (L1444 to L1452) hard-codes `Shared([48', 1', 0', 2'])`. The doc
  comments at m11_common L142 and corpus_m10a L1402 say
  `m/48'/1'/0'/2'`. `with_convention_paths` is used only for `rounds`
  (m11_common L226), so it does not touch the shared path. The claim
  holds: coin 1' on signet meets no coin-type warning.
- Both rows pass at `9cfcc8d6`. The command was `cargo test --locked -p
  mr-cli`, run once per test binary. Each run reported "1 passed".
- TRACE at `9cfcc8d6`:
  - "Spec PR 54 build log" is at L5206.
  - The "Spec doubts" list has exactly two items, "none blocks the
    build". Both are folded, as (1) and (2).
  - The log's other readings are items 1, 3, 5's spend line and 6's
    gloss, and the review r1 fold is M-1, N-1, N-2 and N-3. None of
    them asks for spec text, as the entry says.
  - "Spec PR 51/52 build log" reading 8 says "Attempted in the Minors
    fold (review r1 M-2): it is reachable". Its row (TRACE L5422) cites
    "§4 status | L5439". That line holds the same text at `9d820cd`,
    `ccbdfd60`, `9cfcc8d6` and `a0ae68f4`.
- Toolkit `48c14d9`. The TRACE review r1 fold N-2 cites it. The entry
  says the toolkit was not checked out and not read. GitHub access to
  `bg002h/mnemonic-toolkit` is not enabled in this session either, so
  this review did not verify it. The entry discloses that correctly, so
  this is not a finding.
- Spec line cites at `a0ae68f4`:
  - L5439 to L5442: the PR 52 entry's "Q9's singular form is tried
    first ... only if that cannot reach it". Exact.
  - L5787 to L5790: the PR 51/52 entry's item (2). Exact.
  - L19028 to L19032: §7 `export`'s undecided forms, with "(seat @<i>
    undecided)" at L19031. Exact.
  - The entry header lands at L5766.
  - Every quote (item (2), PR 52 item (4), Build impact (4)'s test) is
    verbatim.
  - §7 lies after the insertion, so "at this fold" numbering is right.
- Whole-spec sweep for "undecided", "E42", "library text",
  "library-text", "has not tried", "fallback", "singular", "plural" and
  "unreach":
  - Only the erratum'd item (2) (L5787 to L5790) calls the form untried.
  - PR 52 item (4) (L5439) and Build impact (2) (L5890 to L5894) are
    conditional, and the entry addresses both.
  - PR 48's (9) (L4775, "three forms above, with tests for each") is
    consistent.
  - §4 E42 (L8270, L2040 to L2046: "not seated by elimination") agrees
    with the entry's description.
  - No spec passage carries the PR 48/49 build log's superseded
    "only the plural form is reachable".
- Style, checked by script over L6161 to L6211:
  - Every line is at most 74 characters.
  - There are no gendered pronouns.
  - Straight double quotes (28) and backticks (56) are balanced.
  - The entry has no `*default*`.
  - No line starts with a list marker.
  - The diff only adds lines: merged entries are untouched.

## Findings

### Nit

**N-1** L6201 to L6202 (the "Cited by § and line" list): the ranges
start mid-item.
- "L5891 to L5894" leaves out L5890, where Build impact item "(2) try"
  begins.
- "L5897 to L5901" starts after L5896, where "(4) `export.rs`" begins.
  The quoted test text is at L5898 to L5899.

Fix: "L5890 to L5894, L5896 to L5901".

**N-2** L6190 to L6199 (item (2)): the entry calls this an "Erratum to
the same entry's Build impact (4)". The quoted test text, "two cards
whose origin paths carry coin type 0', read with `--network signet`",
is not wrong. The build meets it as written by building such cards.
The doubt concerns the fixture, not the spec. Calling it an erratum
suggests the merged text was in error.

Fix: call it a reading, for example "A reading of the same entry's
Build impact (4), its text unchanged: ...". Or keep "Erratum" if the
house usage covers test-plan precisions.

**N-3** L6170 to L6172: a quote nests a quote in straight double quotes:
`"the build has not tried ... the singular "no seating fills it"
form"`. The marks are balanced, but where each quote ends is ambiguous
to a reader.

Fix: write the outer quote as a reference instead, for example "its
item (2), which says the build has not tried §4's E42 construction for
the singular "no seating fills it" form, left as written, ...".

No Critical, Important or Minor findings. The factual claims, the
file:line cites, the commit cites and the coin-type fixture claim all
check out against `9cfcc8d6`.

## Disposition (spec thread)

All three Nits folded: N-1 ranges widened to L5890 and L5896; N-2 item
(2) is now "a reading of the same entry's Build impact (4), whose text
stands"; N-3 the nested quote is described, not quoted. The §7 cite
moved to L19031 to L19035 for the three added lines.
