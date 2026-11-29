# FIX: mr thief-ever-urgent, any opening of the thief's keys makes the verdict urgent

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-24. Brief: coordinator `briefs/fix-doc-thief-ever-urgent.md`
(small-fix track, `briefs/author-brief-template.md`). Base: mr `origin/build/sec-timelock-mtp-strict` 57e221a65
(mr#229, which changes `lost.rs` and lands first). **The build starts from mr `master` after mr#229 merges**; every
line number below is as it stands at 57e221a65 (the measurements in sections 1 and 5-10 were taken at e05485740, one
commit earlier; it adds two TRACE lines after L7021, so no cited line moves) and moves by nothing else this FIX names. Toolkit manual:
`origin/master` bf73fe90. Texts are matched ignoring line breaks and runs of white space (the gate does the same).

Ruling (binding, Brian 2026-11-24, coordinator `memory/thief-can-ever-spend-is-urgent-2026-11-24.md`, verbatim): "If
a thief could ever at any time spend the coins, moving those coins is urgent. There is no reason to let time pass:
once a vulnerability is discovered, it should be fixed as soon as reasonably possible and waiting requires
justification/acknowledgement". He rejected every time window (1 hour, 1 week, 30 days, "only when open now").
Source finding: coordinator `agent-reports/review-mr229-s1.md` M-1 (its proposed FOLLOWUPS line
`mr-at39-today-under-a-day`, which this FIX replaces).

Erratum number: E103, the next free number at e05485740 (E102 is mr#229's; mr#230 and mr#203 add none). If master
takes E103 first, renumber upward (the gate's strings change with it).

Small-fix track: one repo (mr) plus its toolkit manual lockstep. No flag, verb, exit code, JSON field or public type
changes. One printed text changes (AT39's "until" form is replaced by AT38's later form, below); one `pub fn` in
`mr_codec::lost_text` is renamed and re-signed (`at39_until` -> `at38_later`; its only caller is `verdict.rs`).

## 0. What changes for the holder

`mr lost-or-stolen`, given a plain item, when the thief's keys `T_c` sign some path of a compromised shape alone but
no such path is open at the tip (an absolute lock not yet reached: one second away or ten years away). Before: the
verdict read "Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>)."
After: it reads "EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: <letters> together
meet its threshold. Sweep <shape> now, before it opens to them.", followed by "<Shape> opens to them <opening>." for
each other compromised shape the thief's keys have an opening on (the lines AT38 already prints under its first
form). Measured on the base (section 6): the M-1 fixture one second before its time lock printed "Not an emergency
today"; after, it prints the EMERGENCY line. A run where `T_c` has no opening on any shape is unchanged ("Not an
emergency today. Whoever holds <what> cannot spend any shape alone."). Every EMERGENCY verdict line, AT38's open-now form
included, is now followed by a line of its own, "If you do not sweep today, write in your journal why, and when you will." (Brian's ruling
2026-11-24, "Add a journal line"; D5). Exit 0 throughout, as before.

## 1. Cause (code read at e05485740)

`crates/mr-cli/src/lost_or_stolen/verdict.rs:106-151` `verdict`: when no opening of `T_c` has wait 0
(`Opening::wait_zero`), the `else if let Some(..) = open.first()` arm (lines 142-147) prints
`lost_text::at39_until` (`crates/mr-codec/src/lost_text.rs:369-375`), "Not an emergency today. … until <until>
(<shape>).", whatever the wait. Spec §5f *The triage*, item 4 (`design/SPEC_refugium_mr1.md` L24493-24500) asks for
exactly that. mr#229's E102 moved only the one-second boundary (a time lock equal to `--time` counts as reached for
`T_c`); one second earlier, or any block earlier, the calm text still prints (M-1).

## 2. Decisions (for Brian's FYI; each carries the ruling, none trades funds safety)

- **D1, which form prints.** Any opening of `T_c` on any compromised shape, at any wait, prints an EMERGENCY line;
  AT39 ("Not an emergency today") prints only when `T_c` has no opening on any shape. No threshold or window on the
  wait. Reason: the ruling verbatim ("ever at any time"; every window rejected).
- **D2, the leading word.** The new line starts "EMERGENCY.", the same word as AT38's open-now line, not a second
  word such as "URGENT.". Reason: the ruling makes both cases urgent and rejects grading them by time; one word lets
  the holder (and every existing "no line starts EMERGENCY" assertion) treat them as one class.
- **D3, the new wording.** "EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else:
  <letters> together meet its threshold. Sweep <shape> now, before it opens to them." <opening> is the §5f opening
  ("at height <h>", "at time <t> (≈ <date>)", "at height <h>, and <n> blocks (…) after each deposit", and the time
  axis's mixed forms), the same words AT38's "opens to them" line already prints, so the holder sees when it opens.
  Definite words only (memory `warn-not-refuse-definite-words`): "can spend … at", "Sweep … now". Reason: it is
  AT38's open-now sentence with "now" replaced by the opening and the action moved from "first" to "now, before it
  opens to them", so the action is now in both forms. Each EMERGENCY line is followed by the journal line (D5).
- **D4, the other shapes.** After the new first line, each other compromised shape `T_c` has an opening on prints
  AT38's existing "<Shape> opens to them <opening>." line, in the sweep order (AT39 printed only the first shape).
  The "Whoever holds <what> can also spend <spend> now" line cannot print here (no wait-0 opening exists). Reason:
  under the ruling every such shape is urgent; the holder gets the same list AT38 gives, and the sweep order line
  (unchanged) already lists them all.
- **D5, the acknowledgement ("waiting requires justification/acknowledgement").** Decided by Brian 2026-11-24 ("Add a
  journal line"): every EMERGENCY verdict form, AT38's open-now form and the later form of D3, prints directly after
  its "Sweep <shape> first." / "Sweep <shape> now, before it opens to them." line, as a line of its own, exactly
  "If you do not sweep today, write in your journal why, and when you will." It is a printed line, not a flag and not state: `lost-or-stolen` only reports, `mr`
  keeps no state between runs, and no other verb knows a seat is compromised, so a flag would gate nothing. The line
  prints once per verdict, after the first EMERGENCY line and before AT38's "Whoever holds <what> can also spend" and
  "<Shape> opens to them" lines. AT39's no-opening form does not print it. The existing branches stay as they were:
  AT41 is "Treat as stolen (recommended)", AT42's "If you are certain no one has <what>: …", AT46's journal line
  "treated as stolen (or: not treated as stolen, because REASON)". Reason: the ruling asks for justification and
  acknowledgement of waiting; the line tells the holder to write both down.
- **D6, exit codes.** Unchanged: `lost-or-stolen`'s triage exits 0 for every verdict, AT38's open-now form included
  (exit codes in `mr` mean refusals and usage, `crates/mr-cli/src/exit_codes.rs`). Reason: the ruling is about
  urgency, which the text carries; changing the exit for one verdict form but not AT38's open-now form would be
  inconsistent, and changing both is beyond this ruling.
- **D7, the no-opening text.** AT39's remaining form keeps its words ("Not an emergency today. Whoever holds <what>
  cannot spend any shape alone."). Reason: the brief keeps the control; "today" reads true there (no path opens
  later either). A wording-review line is proposed (section 12), not decided here.
- **D8, the sweep order and AT43/AT48.** Unchanged: the sweep order already puts the least wait first, AT43 and AT48
  read the surviving seats, not `T_c`. Reason: nothing there says "not urgent".

## 3. Surfaces (every place the verdict or its urgency shows)

Found by `git grep -n "Not an emergency"`, `AT39`, `at39`, `thief_openings` at e05485740 (mr), toolkit f37ac2c0,
refugium-wallet `origin/HEAD`, mnemonic-gui `origin/HEAD`.

- mr spec §5f *The triage*, item 4 (S1, S2 below) and errata (E103).
- mr `crates/mr-codec/src/lost_text.rs` (C1) and `crates/mr-cli/src/lost_or_stolen/verdict.rs` (C2, C3).
- mr `CHANGELOG.md` (C4).
- **P1** the `mr procedure` page "A seed plate or signer is stolen", step 2, which still ties EMERGENCY to "spend it now":
  mr `crates/mr-codec/src/fold_j_pages.in:240-241` (C5), its spec copy `design/SPEC_refugium_mr1.md:24979-24980` (S3)
  and the toolkit manual `45-mr.md:6553-6554` (M2).
- mr TRACE (section 6): one new section, one changed row.
- Toolkit manual `docs/manual/src/40-cli-reference/45-mr.md` L5716-5725 (M1, section 7), with `ci/toolkit-manual.rev`
  bumped per the lockstep rule.
- **Not surfaces:** JSON (`lost-or-stolen` prints no JSON; `corpus_m9.rs`'s `verdict_json` is `verify`'s verdict);
  mr-sitting (no lost-or-stolen text); refugium-wallet mr-gui and mnemonic-gui (no hit for the texts, `lost_text`,
  `lost-or-stolen` or "thief"); so **no rw unit is opened**. `design/WORDING_REVIEW.md` L1030 quotes the old text: a
  direct-push record after merge (section 12), not part of the PR. Old FIX docs, plans and agent reports quoting the
  old text are history and are not edited.

## 4. Spec and code delta

### Spec (design/SPEC_refugium_mr1.md)

- **S1** (L24471-24472). OLD: "- When `T_c` has an opening of wait 0 on some compromised shape of some card
  (**AT38**; J3-OPEN Q3, option D): for the first such shape in the sweep order," NEW: "- When `T_c` has an opening
  of wait 0 on some compromised shape of some card (**AT38**; J3-OPEN Q3, option D; any opening of `T_c` is urgent,
  owner ruling 2026-11-24, errata E103): for the first such shape in the sweep order,"
- **S2** (L24493-24500). OLD: "- Otherwise (**AT39**): "Not an emergency today. Whoever holds <what> cannot spend any
  shape alone until <until> (<shape>)." for the first compromised shape on which `T_c` has an opening (the sweep
  order's first), <until> that opening's until form (here always with an absolute part: "height <h>" or "height <h>,
  and <n> blocks after each deposit", or their time-axis forms); or, when `T_c` has no opening on any shape, "Not an
  emergency today. Whoever holds <what> cannot spend any shape alone."" NEW (two bullets): "- When `T_c` has an
  opening on some compromised shape of some card and none of wait 0 (**AT38**, its later form; owner ruling
  2026-11-24, "If a thief could ever at any time spend the coins, moving those coins is urgent"; errata E103): for
  the first compromised shape on which `T_c` has an opening (the sweep order's first), "EMERGENCY. Whoever holds
  <what> can spend <shape> <opening> without anyone else: <letters> together meet its threshold. Sweep <shape> now,
  before it opens to them.", <opening> that opening (here always with an absolute part: "at height <h>" or "at
  height <h>, and <n> blocks after each deposit", or their time-axis forms), one letter "<L> alone meets its
  threshold" in place of "<letters> together meet its threshold", <letters> as above; directly after that line, on a
  line of its own, "If you do not sweep today, write in your journal why, and when you will."; then, for each other
  compromised shape on which `T_c` has an opening, in the sweep order, "<Shape> opens to them <opening>." as above.
  This form prints however far away the opening is: no wait is long enough to leave the coins where they are." and
  "- Otherwise, when `T_c` has no opening on any shape (**AT39**): "Not an emergency today. Whoever holds <what>
  cannot spend any shape alone.""

Both are wrapped at the spec's usual width inside item 4's list (indent: 3 spaces before "-", 5 for continuation
lines). No other spec sentence changes: "<what> is the plain items' words joined by " or " in AT38 and AT39"
(L24454) stays true; §5f's opening and wait definitions (L24401-24433, mr#229's E102 text included) are unchanged.

- **S3** (L24980, the page text in §5f). OLD: "keys spend it now (EMERGENCY) or when they will, and a relative lock"
  NEW: "keys spend it now or when they will (EMERGENCY either way), and a relative lock" (one line of the page text; the
  spec copy keeps its two-space indent; the other lines of the step are unchanged).
- **S4** (L24475-24476, AT38's open-now bullet). OLD: "place of "<letters> together meet its threshold"; for each
  further shape on which `T_c`'s opening has wait 0, in the sweep order," NEW: "place of "<letters> together meet
  its threshold"; directly after that line, on a line of its own, "If you do not sweep today, write in your journal why, and when you will." (errata E103); for each further shape on
  which `T_c`'s opening has wait 0, in the sweep order,".

### Errata (design/SPEC_ERRATA_mr_v0_1.md, appended after E102)

Heading: "## E103 (erratum): any opening of the thief's keys makes the verdict urgent (owner ruling 2026-11-24)".
Body (one paragraph, wrapped at 100): "§5f *The triage*, item 4, the verdict. When the thief's keys `T_c` had an
opening on a compromised shape that was not open at the tip, the verdict printed AT39's "Not an emergency today.
Whoever holds <what> cannot spend any shape alone until <until> (<shape>).", however near the opening was: one second
before a time lock (mr#229 head e05485740, OT at tip time 1,899,999,999, lock 1,900,000,000; review-mr229-s1 M-1), one
block before a height lock, or years before. Owner ruling 2026-11-24: "If a thief could ever at any time spend the
coins, moving those coins is urgent. There is no reason to let time pass: once a vulnerability is discovered, it
should be fixed as soon as reasonably possible and waiting requires justification/acknowledgement"; no time window
applies. Such a run now prints AT38's later form, "EMERGENCY. Whoever holds <what> can spend <shape> <opening> without
anyone else: <letters> together meet its threshold. Sweep <shape> now, before it opens to them.", then, on a line of
its own, "If you do not sweep today, write in your journal why, and when you will.", then "<Shape> opens to them
<opening>." for each other compromised shape the thief's keys have an opening on. AT39 keeps only its form for no
opening on any shape. AT38's open-now form is followed by the same journal line, on a line of its own after "Sweep
<shape> first.". That line is the holder's acknowledgement for waiting (owner ruling 2026-11-24); no flag or state is
added. The procedure page "A seed plate or signer is stolen", step 2, now reads "whether the stolen keys spend it now
or when they will (EMERGENCY either way)". The exit code (0), the flags, the sweep order and every other line are
unchanged."

### Code

- **C1** `crates/mr-codec/src/lost_text.rs:369-375`: replace `pub fn at39_until(what: &str, until: &str, shape:
  &str) -> String` with `pub fn at38_later(what: &str, shape: &str, opening: &str, threshold: &str) -> String`
  returning `format!("EMERGENCY. Whoever holds {what} can spend {shape} {opening} without anyone else: {threshold}.
  Sweep {shape} now, before it opens to them.")` (one line in the source). Its doc comment: "§5f *The triage*, item
  4, AT38's later form (errata E103), for the sweep order's first shape on which `T_c` has an opening when none has
  wait 0 (`opening` from [`opening_text`], `threshold` from [`threshold`])." `at39` (no opening) is unchanged.
- **C2** `crates/mr-cli/src/lost_or_stolen/verdict.rs:142-147`: the `else if let Some(&(c, k, o)) = open.first()`
  arm computes `t = lost_text::threshold(&letters(run, c, o))` and pushes `lost_text::at38_later(&what, &shape(run,
  c, k), &lost_text::opening_text(&o.form), &t)`, then `out.push(lost_text::at38_journal())` (C6).
- **C3** same arm, after C2's two pushes: `for &(c, k, o) in &open[1..] {` push `lost_text::at38_opens(&shape_cap(run, c,
  k), &lost_text::opening_text(&o.form))` (every entry of `open` has wait above 0 in this arm). The module doc
  (line 2) and `verdict`'s doc (lines 104-105) keep "AT38, AT39".
- **C4** `CHANGELOG.md`, `## Unreleased`, a new last bullet: "- `mr lost-or-stolen` prints "EMERGENCY. Whoever holds
  <what> can spend <shape> <opening> without anyone else: … Sweep <shape> now, before it opens to them." when the
  thief's keys can spend a shape at any later height or time, however far away; it printed "Not an emergency today.
  … until <until> (<shape>)." Every EMERGENCY verdict line is now followed by a line of its own, "If you do not sweep
  today, write in your journal why, and when you will." (erratum E103)." (wrapped at 100, continuation lines indented
  2).
- **C6** the journal line (D5). `crates/mr-codec/src/lost_text.rs`, before `at38_also`: `pub fn at38_journal() ->
  String` returning "If you do not sweep today, write in your journal why, and when you will." (doc comment: "§5f *The
  triage*, item 4, AT38's journal line (errata E103; owner ruling 2026-11-24), the line after each EMERGENCY verdict
  line."). `crates/mr-cli/src/lost_or_stolen/verdict.rs`: `out.push(lost_text::at38_journal());` directly after the
  `at38` push in the wait-0 arm (before the `for &(c, k, o) in zero` loop) and directly after C2's push in the later
  arm (before C3's loop); the no-opening arm pushes none.
- **C5** `crates/mr-codec/src/fold_j_pages.in:240-241` (printed by `mr procedure a-seed-plate-or-signer-is-stolen`,
  step 2): the same OLD/NEW as S3: "keys spend it now (EMERGENCY) or when they will, and a relative lock" becomes
  "keys spend it now or when they will (EMERGENCY either way), and a relative lock". The lockstep tests
  `fj3_proc_page_seed_stolen` and `fj3_proc_list_and_help` fail unless C5 and S3 change together.

The gate's `code` stage passed on C1-C3 applied to e05485740 (section 10).

## 5. Rows (new file `crates/mr-cli/tests/teu_verdict.rs`, a `#[path]` line in `tests/all.rs` before `version_stamp`)

The file is committed with this FIX as the sidecar `design/FIX_thief_ever_urgent_rows.rs`, sha256 `c5f8e21fb6711a642bbdcee1ed2c42a2b562b5599c274c9ddcb8741bad5ef7e4`. The build
copies it byte for byte to `crates/mr-cli/tests/teu_verdict.rs` (the gate's `rows` stage checks the copy with `cmp`)
and adds `#[path = "teu_verdict.rs"]` / `mod teu_verdict;` to `tests/all.rs` before `#[path = "version_stamp.rs"]`.
TRACE rows: the Rule cell and the row text here are binding.

Fixtures, all on **signet** (`create … --network signet`; `lost-or-stolen … --network signet --height <h> --time
<t>`); every card is `--seat-map B,C`, records B0r0 and C1r0, roles alice creator B and bob heir C; every run is
`signer@1 --held @0` (`<what>` "the signer holding C"):

- **OT**: `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1900000000))))`, `delta-seconds 31536000`, `--accept-set-end`
  (mr#229's fixture).
- **NB**: `NA_BLOCKS[0]`, `wsh(or_d(pk(@0),and_v(v:pk(@1),after(1001000))))`.
- **FF**: `wsh(or_d(pk(@0),and_v(v:pk(@1),after(1500000))))`, `delta-blocks 52560` (C's path at H + 500,000, about
  9.5 years).
- **BO**: `O_BOTH_BLOCK`, `after(1001000)` and `older(52560)`.
- **FN**: FF's block as shape 0, NB's as shape 1.
- **MM**: `wsh(multi(2,@0,@1))`, `slots none` (no path one seed signs alone).

| Row | Fixture, tip | Expected (exit 0 in every row) | Mutant it catches |
|---|---|---|---|
| `teu_verdict_time_lock_one_second_ahead` | OT, H, T − 1 | "EMERGENCY. Whoever holds the signer holding C can spend shape 0 at time 1,900,000,000 (≈ 2030-03-17) without anyone else: C alone meets its threshold. Sweep shape 0 now, before it opens to them.", next line (once) "If you do not sweep today, write in your journal why, and when you will.", then "sweep order: shape 0"; no "Not an emergency" line | the base itself (M-1, a one-second wait printed calm); also MU4 |
| `teu_verdict_height_lock_tip_plus_one` | NB, 1,000,999, T | the same with "at height 1,001,000" | the base itself; a change made on the time axis only |
| `teu_verdict_far_future_height_lock` | FF, H, T | the same with "at height 1,500,000" | MU1 (a 30-day window: `open.first()` filtered to wait ≤ 4,320 blocks, so a later opening prints AT39) |
| `teu_verdict_both_locks_opening` | BO, H, T | the same with "at height 1,001,000, and 52,560 blocks (328 to 402 days) after each deposit" | MU4 (`until_text` in place of `opening_text` in C2: no "at ") |
| `teu_verdict_further_shapes_open_later` | FN, H, T | first line for shape 1 "at height 1,001,000", next (once) "If you do not sweep today, write in your journal why, and when you will.", next "Shape 0 opens to them at height 1,500,000.", next "sweep order: shape 1 and shape 0"; no "Shape 1 opens to them" line | MU2 (C3 dropped: `&open[..0]`), MU3 (`&open[..]`: the first shape's line twice) |
| `teu_verdict_no_thief_path_stays_calm` | MM, H, T | "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone."; no line starting "EMERGENCY", "write in your journal" or "Shape 0 opens to them" | MU5 (the no-opening arm prints `at38_later`: every run urgent); control, passes on the base |

## 6. RED rows run on the base, and the tests that change (measured)

Run on e05485740 with the sidecar copied to `crates/mr-cli/tests/teu_verdict.rs` and the `all.rs` line added (nothing
else changed): `cargo nextest run --locked -p mr-cli --no-fail-fast -E 'test(/(^|::)teu_verdict_/)'` -> "6 tests
run: 1 passed, 5 failed". The control `teu_verdict_no_thief_path_stays_calm` passes (as it must). Each failing row's
base stdout, the verdict and the line after it (from the assertion's dump):

| Row | Base stdout (tip line, verdict, next) |
|---|---|
| `teu_verdict_time_lock_one_second_ahead` | "tip = 1,000,000, ≈ 2030-03-17; …"; "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until time 1,900,000,000 (≈ 2030-03-17) (shape 0)."; "sweep order: shape 0" |
| `teu_verdict_height_lock_tip_plus_one` | "tip = 1,000,999, …"; "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000 (shape 0)."; "sweep order: shape 0" |
| `teu_verdict_far_future_height_lock` | "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,500,000 (shape 0)."; "sweep order: shape 0" |
| `teu_verdict_both_locks_opening` | "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000, and 52,560 blocks (328 to 402 days) after each deposit (shape 0)."; "sweep order: shape 0" |
| `teu_verdict_further_shapes_open_later` | "Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000 (shape 1)."; "sweep order: shape 1 and shape 0" (no line for shape 0's opening) |

Each fails at its first assertion, the EMERGENCY line occurring 0 times.

**The tests that change.** With C1-C3 applied to e05485740 and no test edited, the full suite (`cargo nextest run
--locked --workspace --no-fail-fast`) gave "5324 tests run: 5323 passed, 1 failed, 35 skipped": the one failure is
`fj3_los::fj3_verdict_opening_forms` ("no line "Not an emergency today. Whoever holds the signer holding C cannot
spend any shape alone until height 1,001,000 (shape 0)."", its NB leg). Rule: rewrite it in the RED commit, its three
`has_line` texts (`crates/mr-cli/tests/fj3_los.rs:1620`, `:1628`, `:1636`) replaced by "EMERGENCY. Whoever holds
{what} can spend shape 0 at height 1,001,000 without anyone else: C alone meets its threshold. Sweep shape 0 now,
before it opens to them." (NB), the same with "at height 1,001,000, and 52,560 blocks (328 to 402 days) after each
deposit" (BO) and with "at time 1,950,000,000 (≈ 2031-10-17)" (NT); its NR leg keeps its verdict in `let first = format!(…)`, asserts `has_line(&out(&o), &first)` and `assert_eq!(o_after(&o, &first), JOURNAL)`; its NAB leg and the NB, BO and NT legs also gain the journal line (below). Its TRACE Rule
cell (L7021) changes to match: OLD "NB, "Not an emergency today. Whoever holds the signer holding C cannot spend any
shape alone until height 1,001,000 (shape 0)."; BO, the same with "until height 1,001,000, and 52,560 blocks (328 to
402 days) after each deposit (shape 0)."; NT, the same with "until time 1,950,000,000 (≈ 2031-10-17) (shape 0).";"
NEW "NB, "EMERGENCY. Whoever holds the signer holding C can spend shape 0 at height 1,001,000 without anyone else: C
alone meets its threshold. Sweep shape 0 now, before it opens to them."; BO, the same with "at height 1,001,000, and
52,560 blocks (328 to 402 days) after each deposit" in place of "at height 1,001,000"; NT, the same with "at time
1,950,000,000 (≈ 2031-10-17)" (errata E103);" (the journal line after each is not in the Rule cell, as the cell quotes only the verdict lines) (its Quote, "on the time axis, at time <t> (≈ <date>)", unchanged).

**The journal line (D5) in the open-now tests (coordinator ruling, option 1).** C6 prints the journal line "If you do not
sweep today, write in your journal why, and when you will." directly after every EMERGENCY verdict line, the open-now
form included. With C1-C6 applied and these six tests unedited, the workspace suite (scratch run) gave "5326 tests run:
5320 passed, 6 failed", the six failures all open-now verdict tests whose "line after" assertion now meets the journal
line. Rule: the six are changed in the RED commit as follows (J is "If you do not sweep today, write in your journal why,
and when you will.", a `const JOURNAL: &str` placed before `fj3_verdict_at38_two_items` in `fj3_los.rs`; the "first"
strings are each test's existing ones, unchanged):
- `fj3_los::fj3_verdict_at38_two_items`: between `has_line(&out(&o), first);` and the `o_after(&o, first)` assertion,
  insert `assert_eq!(o_after(&o, first), JOURNAL);`, and the existing assertion becomes `o_after(&o, JOURNAL)` equals
  "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 1 older than 52,560
  blocks (328 to 402 days) now: C alone meets its threshold." (text unchanged). Order: first, J, that line.
- `fj3_los::fj3_verdict_letters_tie`: the same: `assert_eq!(o_after(&o, &first), JOURNAL);` and then `o_after(&o,
  JOURNAL)` equals "Whoever holds {what} can also spend shape 1 now: B alone meets its threshold." Order: first, J, that line.
- `fj3_los::fj3_verdict_relative_before_absolute`: `assert_eq!(o_after(&o, first), JOURNAL);` and then `o_after(&o,
  JOURNAL)` equals "Shape 0 opens to them at height 1,001,000."; the `in_order` list becomes first, J, "Shape 0 opens to
  them at height 1,001,000.", "sweep order: shape 1 and shape 0". Order: first, J, the opens line, the sweep order.
- `fj3_los::fj3_verdict_sweep_order_now_first`: as at38_two_items, with "…every deposit to shape 0 older than 52,560
  blocks (328 to 402 days) now: C alone meets its threshold." as the line after J. Order: first, J, that line.
- `fj3_los::fj3_verdict_opening_forms`: in addition to the three rewritten texts above, each of the NB, BO and NT legs
  keeps its verdict in `let first = format!(…)`, asserts `has_line(&out(&o), &first)` and `assert_eq!(o_after(&o,
  &first), JOURNAL)`; the NAB leg asserts `o_after(&o, &first)` equals J and then `o_after(&o, JOURNAL)` equals "Shape 0
  opens to them at height 1,001,000, and 52,560 blocks (328 to 402 days) after each deposit." (its old assertion moved
  one line down); the NR leg keeps its verdict in `let first = format!(…)`, asserts `has_line(&out(&o), &first)` and `assert_eq!(o_after(&o, &first), JOURNAL)`.
- `fj3_at47::fj3_compute_renumbered_shape`: after `e` (the verdict line's index), insert `let j = h_at(&o, "If you do not
  sweep today, write in your journal why, and when you will.");` and `assert_eq!(j, e + 1, "{}", out(&o));`, and the
  `also` assertion becomes `assert_eq!(also, e + 2, …)` (its text unchanged). Order: e, J (e + 1), also (e + 2).
Their TRACE Rule cells, if they quote the verdict's next line, are unchanged (checked by `trace-quote-check`).

No other test, golden or vector changes; no test is deleted. Tests that already assert around the verdict and stay
green: `fj3_verdict_at39_no_opening`, `fj3_zero_fp_*`, `sec_tl_los_verdict_time_lock_at_tip`, `fj3_at47`'s and
`fj3_los`'s "no Not an emergency line" assertions.

**TRACE.** A new section "## FIX thief-ever-urgent (errata E103)", placed after the "## FIX sec-timelock-mtp-strict
(errata E102)" section and before "## Phase close notes": one paragraph ("Spec §5f *The triage*, item 4: any opening
of the thief's keys `T_c`, at any height or time, makes the verdict urgent (owner ruling 2026-11-24). Rows in
`crates/mr-cli/tests/teu_verdict.rs`; every card and run on signet, `signer@1 --held @0` unless named; fixtures OT,
NB, FF, BO, FN and MM (FIX doc section 5). Each urgent row also asserts exit 0, the line after the verdict, and no
line starting "Not an emergency". The last row is a control that passes on the base.") and six rows, Kind O, Phase
FIX, Gate empty at RED and "GREEN" at GREEN, with these Quotes (each occurs once in the spec after S2):

| Row | Line | Quote |
|---|---|---|
| `teu_verdict_time_lock_one_second_ahead` | L24501 | "Sweep <shape> now, before it opens to them." |
| `teu_verdict_height_lock_tip_plus_one` | L24507 | "This form prints however far away the opening is" |
| `teu_verdict_far_future_height_lock` | L24508 | "no wait is long enough to leave the coins where they are" |
| `teu_verdict_both_locks_opening` | L24501 | "<opening> that opening (here always with an absolute part" |
| `teu_verdict_further_shapes_open_later` | L24505 | "then, for each other compromised shape on which `T_c` has an opening, in the sweep order," |
| `teu_verdict_no_thief_path_stays_calm` | L24510 | "Otherwise, when `T_c` has no opening on any shape (**AT39**)" |

Each Rule cell is section 5's Expected for that row, fixtures named. The quote checker and the runs checker pass with
the section added (section 10); no allowlist line is added, and no row is listed in `scripts/trace-runs-rows.txt` (the
rows are about verdict text, not a printed command; the runs checker's advisory flags none of them).

## 7. Toolkit manual (lockstep; toolkit PR first, then `ci/toolkit-manual.rev` bumped to toolkit master)

**M1** `docs/manual/src/40-cli-reference/45-mr.md` L5716-5725. OLD: the paragraph "Otherwise **AT39**, for the sweep
order's first shape (\<until\> its opening without "at "), or when the thief's keys have no opening on any shape:"
and its two text blocks. NEW: the paragraph "When the thief's keys have an opening on some compromised shape but
none of wait 0, at any height or time however far away (owner ruling 2026-11-24), **AT38**'s later form instead: the
first line for the sweep order's first shape (\<opening\> as above; one letter: "\<L\> alone meets its threshold"),
then the third line for each other compromised shape the thief's keys have an opening on:", a `text` block
"EMERGENCY. Whoever holds <what> can spend <shape> <opening> without anyone else: <letters> together meet its
threshold. Sweep <shape> now, before it opens to them.", the paragraph "Each of those two EMERGENCY lines (AT38's first
line and its later form) is followed directly by a line of its own:" with a `text` block "If you do not sweep today, write in your journal why, and when you will.", the paragraph "Otherwise, when the thief's keys have no
opening on any shape, **AT39**:", and the existing block "Not an emergency today. Whoever holds <what> cannot spend
any shape alone." (paragraphs wrapped at the chapter's width, about 95). The gate's `manual` stage (`TOOLKIT=<toolkit
worktree>`) failed on toolkit f37ac2c0 and passed with M1 applied (section 10).

**M2** same file, L6553-6554 (the "A seed plate or signer is stolen" page, step 2): OLD "keys spend it now (EMERGENCY)
or when they will, and a relative lock", NEW "keys spend it now or when they will (EMERGENCY either way), and a
relative lock" (same OLD/NEW as C5 and S3). M1 and M2 are both in `/scratch/cache/teu-toolkit-M1.diff`. No flag or
verb changes, so `cli-subcommands.list` is untouched.

## 8. Gate (for the build)

`scripts/thief-ever-urgent-fix-gate.sh` (committed with this FIX). Stages: `pre` (the base: every OLD text once, no
NEW), `spec`, `code`, `rows` (6 run, 6 pass), `changed` (6 run, 6 pass), `trace`, `manual` (by name, with
`TOOLKIT`) and `mutants` (by name, on the GREEN tree: MU1-MU5 of section 5 applied to `verdict.rs` one at a time, each
must fail its named row). No argument runs spec code rows changed trace. It states in its header what it does not cover: the full
suite, the doc tests, clippy, fmt, the doc job, vendor freshness, the Windows, macOS and regtest CI jobs, the
toolkit's own CI and the manual-mr pin job; the mutants of section 5 (run by the builder); whether the new verdict
words read well to a holder (WORDING_REVIEW, after merge); the whole-diff review. The build's phase close is the full
CI of mr and the toolkit as CLAUDE.md lists it, plus this gate.

Build order: RED commit (sidecar copied, `all.rs` line, TRACE section with Gate cells empty, the six tests of section 6
rewritten to the new texts and the journal line; `rows` shows 5 of 6 failing, the control passing; `changed` failing), then GREEN (C1-C6,
S1-S3, E103, TRACE Gate cells "GREEN"; the gate passes).

## 9. Spec-sentence to row coverage

| Spec text (S1/S2) | Row |
|---|---|
| "Sweep <shape> now, before it opens to them." (the new line, time axis, one second) | `teu_verdict_time_lock_one_second_ahead` |
| "This form prints however far away the opening is" (one block) | `teu_verdict_height_lock_tip_plus_one` |
| "no wait is long enough to leave the coins where they are" (years) | `teu_verdict_far_future_height_lock` |
| "<opening> that opening (here always with an absolute part" | `teu_verdict_both_locks_opening`; NB/BO/NT legs of `fj3_verdict_opening_forms` |
| "then, for each other compromised shape on which `T_c` has an opening, in the sweep order," | `teu_verdict_further_shapes_open_later` |
| "one letter "<L> alone meets its threshold" in place of …" | every urgent row (one letter C); the two-letter arm is `threshold`'s, covered by `fj3_verdict_letters_tie` (unchanged) |
| the journal line after the later form ("directly after that line, on a line of its own, "If you do not sweep today, write in your journal why, and when you will.")" | every urgent row (`urgent` asserts it once, right after the verdict line); the control asserts it absent |
| the journal line after AT38's open-now form (S4) | the six changed tests of section 6: `fj3_verdict_at38_two_items`, `fj3_verdict_letters_tie`, `fj3_verdict_relative_before_absolute`, `fj3_verdict_sweep_order_now_first`, `fj3_verdict_opening_forms`, `fj3_compute_renumbered_shape` (each changed to expect it) |
| "Otherwise, when `T_c` has no opening on any shape (**AT39**)" | `teu_verdict_no_thief_path_stays_calm`; `fj3_verdict_at39_no_opening` (unchanged) |
| S1's added clause "any opening of `T_c` is urgent, owner ruling 2026-11-24, errata E103" | citation only, no behaviour (AT38's open-now form is unchanged: `sec_tl_los_verdict_time_lock_at_tip`, `fj3_verdict_opening_forms` NAB/NR legs) |

## 10. Gate measured on e05485740

All measured 2026-11-24 with Rust 1.85.0, `CARGO_TARGET_DIR` off `/tmp`; logs kept under `/scratch/cache/teu-*.log`.

- `pre` on a clean checkout of e05485740: "GATE: PASS (pre)" (20 checks: every OLD text once, every NEW text absent).
- `spec code` on the same clean checkout: "GATE: FAIL", 20 FAIL lines (the gate fails on the base).
- `manual` on toolkit f37ac2c0: "GATE: FAIL" (5 FAIL lines: the old sentence and the until block present, the new
  ones absent); with M1 applied to a scratch copy: "GATE: PASS (manual)".
- With S1, S2, E103, C1-C4, the TRACE section and row, the sidecar and the section 6 rewrite of the six tests
  applied to e05485740 (not committed here; the build writes them): `spec code rows changed trace` -> "rows: 6 tests
  run: 6 passed", "changed: 6 tests run: 6 passed", trace-quote-check "0 new" misses and "0 stale", trace-runs-check
  "0 new" and "0 stale", "GATE: PASS (spec code rows changed trace)".
- `mutants` on that tree: "ok: MU1 (a 30-day window) killed by teu_verdict_far_future_height_lock", "ok: MU2 (C3
  dropped) killed by teu_verdict_further_shapes_open_later", "ok: MU3 (the first shape twice) killed by
  teu_verdict_further_shapes_open_later", "ok: MU4 (until form, no "at ") killed by teu_verdict_both_locks_opening",
  "ok: MU5 (every run urgent) killed by teu_verdict_no_thief_path_stays_calm", "ok: verdict.rs restored", "GATE: PASS
  (mutants)".
- Full suite on C1-C3 before any test edit: "5324 tests run: 5323 passed, 1 failed, 35 skipped" (section 6).
  `cargo fmt --check` on the applied tree: exit 0. Not run here: clippy, the doc job, doc tests, vendor freshness,
  regtest (the build's phase close).

## 11. STOPs

None. Every product point the brief names is decided in section 2 from the ruling; none trades funds safety.

## 12. FOLLOWUPS and records (listed here; none is appended inside the PR)

Proposed FOLLOWUPS lines (format `coordinator/docs/followups-format.md`; for the coordinator's direct push, not
appended in the PR):

    - [mr-thief-ever-urgent] status=open grade=I kind=funds owner=thief-ever-urgent filed=2026-11-24 src=coordinator/agent-reports/review-mr229-s1.md#m-1 :: mr lost-or-stolen prints "Not an emergency today ... until <until> (<shape>)." when the thief's keys have a later opening (one second to years away); owner ruling 2026-11-24 makes any opening urgent; FIX_thief_ever_urgent.md (errata E103) decides AT38's later form.
    - [mr-at39-no-opening-today-word] status=open grade=N kind=ux owner=none filed=2026-11-24 refs=mr-thief-ever-urgent :: After E103, AT39 "Not an emergency today. Whoever holds <what> cannot spend any shape alone." prints only when the thief's keys have no opening at any height or time; the wording review decides whether "today" stays.

The line `mr-at39-today-under-a-day` that review-mr229-s1 proposed is superseded by `mr-thief-ever-urgent` and is not
appended. After the PR merges: one `design/WORDING_REVIEW.md` row (direct push) for the new AT38 later-form text and
a note in that row that the AT39 until-form text quoted at L1030 is replaced by E103 (the old row is not edited).
