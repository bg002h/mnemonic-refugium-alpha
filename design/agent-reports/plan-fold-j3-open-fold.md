# J3-PLAN-OPEN answers' fold (Q1 to Q9): record

Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-open-fold.md`.
Branch `plan/fold-j3`: commit 1 `b0a852a6` (the plan-owned spec, TRACE,
FOLLOWUPS and WORDING_REVIEW edits), commit 2 `796797e4` (`plan: J3-PLAN-OPEN
answers' fold (Q1-Q9)`). Plan `design/PLAN_build_fold-j3.md`: 24,502 lines,
267 edit blocks. FJ3 182 → **186**. TRACE Total 3,329 → **3,515** (as the
tool counts it at step 1.4). Replay: **PASS**.

**Method.** I measured every answer's code and rows first, in a dev worktree
of the built-A replay's final tree (`b97cf64d`) with the answers applied:
`4200 tests run: 4200 passed, 34 skipped`; fmt, clippy (1.85.0) and rustdoc
all exit 0. I ran 14 one-line mutations there
(`design/plan-fold-j3-parts/open-fold/mut.py`, with the results in
`mut-results.txt`). Then I ported the changes into the parts, by scripts in
`design/plan-fold-j3-parts/open-fold/` that run in order on the pre-fold
parts: `port_code.py`, `port_h.py`, `port_t.py`, `port_prose_lead.py`,
`port_prose_sections.py`, `port_prose_lead2.py`, `port_prose_stale.py`,
`port_s7.py`, then `refresh_counts.py`, which takes the counts from the
replay. I re-assembled with `assemble.py`. The plan-owned edits are
`open-fold/planowned_open.py`. `blocks_equal.py` confirms that the committed
plan's 267 edit blocks and 47 `sh` blocks equal those of the replayed file.

## Per question

**§3.2.** It is now a list. Each question carries one line `J3-PLAN-OPEN Qn
ANSWERED: …` directly under it, nine lines in all, and step 0 counts `9`
(replayed). Each step's "Candidate J3-PLAN-OPEN questions" heading now reads
"(decided)", and each item says "Decided" with its consequence in that step.

- **Q1 A.** One plan-owned spec sentence in §5f *Seats and seeds of an ITEM*.
  It merges Fable's measured premise (`create` refuses every addendum shape
  on the hot seat, chain-wide rule 8 and check 4) with Opus's wording ("…
  when that card is given, and none otherwise"). No code change and no row.
  L-Q1 is decided, and the manual (T11) gets the same sentence.
- **Q2 B.** A spec erratum to step 7's seat bullet. In V2, `step7` gets the
  arm `Item::Mk1(i) if usize::from(*i) >= n → no_such_seat`, and V1 updates
  the doc. Changed row: `fj3_refuse_seat_out_of_range` gains the legs `mk1@7`
  and `--destroyed mk1@7` (exit 1, the seat refusal, empty stdout). It kills
  the arm dropped; measured, only this row fails. The FOLLOWUPS line is
  closed by GREEN V (new edit B16). Manual: step 7's bullet.
- **Q3 B.** Spec errata to Build impact (13) and (14). M23 now maps every
  member line with `in_card_seats`. Changed row:
  `fj3_member_renumbered_member_lines` leg 1 now reads "shape 1: script:
  wsh(and_v(v:pkh(@1),after(1051560)))" (measured). It kills the `script:`
  line left unmapped; measured, only this row fails. I also updated the row
  table's Kills entry, M's audit row 9 (now WRONG, fixed by M23) and its
  summary. The FOLLOWUPS line is closed by GREEN M (B17).
- **Q4 A.** The answer line only.
- **Q5 A.** The answer line. `mr-fold-j3-audit-unreached-readers` **What**
  gains the "unreachable while AT15 and chain-wide check 4 hold" clause.
- **Q6 A.** A spec erratum to AT50's second form (Opus's text). The TRACE
  text of `fj3_hot_gone_three_conditions` now cites it. The manual's AT50
  lead says the same.
- **Q7 C+.** Fable's measured code:
  - V2: the clap arg `sibling: Vec<String>`, `value_name = "mr1"`,
    `CardString{mr1_only}`.
  - V2: `Run::siblings`, and the step-3 read with "sibling <k>: ".
  - S3: `used` chains `run.siblings`.
  - S2: `AT47_SIBLING_HINT`.
  - The hint is AT47's **line 2a, before the first seat line**, printed when
    line 3 or 4 prints and no `--sibling` is given. It uses Opus's text
    verbatim.

  Spec errata cover *Invocation*, a `--sibling` bullet (Fable's), steps 1 and
  3, *Letters* (with AT17's in-use list), line 2a, Build impact (1) and §7's
  entry.
  - **Predicate.** `s_is_at47_line` learns line 2a's start (`STARTS` goes to
    11). With the hint first, dropping that edit makes AT47's block end at
    line 2a. Measured, that fails 12 rows, `fj3_at47_sibling_hint` among
    them, and that row's Kills column names the mutation.
  - **Changed rows.** The exact blocks of 10 rows gain line 2a: text_carry_over,
    hs_text, hn_text, root_line, part1b_without_root, room_successor,
    r_sources (two blocks), root_line_conditions (two blocks plus two index
    legs), chain_flags, and fate_triggers' H-N leg. Their TRACE texts say so,
    and `fj3_flag_verb_listed` gains `--sibling <mr1>`.
  - **New rows.** Opus's `fj3_at47_sibling_letters` legs (i) to (iv) are
    folded into Fable's three rows, one row per input:
    - `fj3_flag_sibling_values` (V, F; legs (iv)). It kills a missing
      `value_parser` and a dropped "sibling <k>: " prefix.
    - `fj3_at47_sibling_letter` (S, P; legs (i) and (ii); run what you print,
      exit 0 with SB, AT15 without). It kills `used` read from the chain's
      cards alone.
    - `fj3_at47_sibling_hint` (S, O; leg (iii), plus the chain card given as
      `--sibling`, and HN `hot`). It kills the hint printed always, never or
      after line 5, and the predicate edit dropped.

    All of these were measured.
  - **Other.** TRACE fixture SB; WORDING_REVIEW J3-W137 (help) and J3-W138
    (line 2a).
  - **FOLLOWUPS.** Two lines: the verb's, closed by GREEN S (B18), and the
    manual's, closed by the toolkit PR (new Z2).
  - **Manual (T).** A `--sibling <mr1>` flag row, which is clap's value name
    (it passed the flag loop); the paragraph; steps 1 and 3; letters; line
    2a with its text block. The toolkit commit message and the PR body name
    `--sibling`.
- **Q8 A.** A spec erratum to AT48's <letters> (Opus's text). New codec row
  `fj3_at48_letters_alternatives`, homed H. Two calls must give "C and D or C
  and F" and "B, C and D or B, C and F". It kills a changed " or " joiner;
  measured, this row and `fj3_at48_no_path` fail. So that the row compiles
  and fails at RED, R920 appends a stub `h_letters` (the R201 precedent). H1
  no longer appends `h_letters`, and the new edit H4 replaces the stub. I
  updated the manual's AT48 lead.
- **Q9 B+.** A spec erratum in §5f *The hot-device recipe per shape* (header,
  (a), (b); Opus's texts), and Build impact (10) notes it. The literals are in
  six places:
  - K3, widened to header through (c);
  - R701;
  - K18 and K19, each widened the same way;
  - R710;
  - T10, the manual's header, (a), (b) and (c) blocks.

  K20's re-pins paragraph says "header, (a), (b) and (c)", and K-D11 is
  rewritten. Changed row: `fj3_destination_rule_lines`, its quote and text.
  Reverting any one of the three literals kills it; measured, only this row
  fails. FOLLOWUPS: the r3 I-4 note and r4 M-3 dispositions, and the build
  line, closed by GREEN K (B19). WORDING_REVIEW J3-W139.

**Bookkeeping.**
- BSUBST adds GV and GS, and B goes from 15 to 19 edits. B15's status text
  now excludes the Q7 manual line, and Z has 2 edits.
- §2's table gains five J3-PLAN-OPEN rows. The §2 check still prints
  `14 True`.
- I added the FOLLOWUPS record `mr-fold-j3-plan-open-questions`, status
  `resolved`.
- §3.1 gets D16 and a new D18, and §3.3 and §3.4 are updated.

## Deviations from the brief

- **"K3a".** An edit ID is a letter and digits, and `plan-edits` silently
  ignores any other heading. So the header and (a) are in K3 itself, widened.
  The four lines are contiguous. K18 and K19 are widened the same way.
- **Q8.** The stub and H4 are needed so that the row compiles at RED. The
  brief did not foresee this.
- **Beyond Q7 and Q9.** The manual also gets lockstep copies of Q1, Q2, Q6
  and Q8. I updated the stale built-A prose in V, S, M, H and K.

## Replay and gate

The replay ran on a fresh scratch worktree of master `1ae6382c` with this
branch's design files, using `replay-plan.py` (every step's `sh` blocks,
verbatim). Log: `design/plan-fold-j3-parts/open-fold/replay2.log`; an
identical first run is `replay1.log`.

- **Step 0.** The ANSWERED count is `9`; the base gives `4012 tests run: 4012
  passed, 35 skipped`.
- **Step 1.** D 14, R 90 (18 files) and E 19 applied. `kits.json` is 8,716
  bytes, sha256 `02002d3a…`. `FJ3: 186 [0, 47, 3, 123, 9, 1, 3]`, and the
  Total goes to 3,515. The count is 187 `fn fj3_`. RED gives `4198 tests run:
  3999 passed, 199 failed, 36 skipped`, and no J3 row passes.
- **GREEN steps.** Every one printed `step-ok`, with build, fmt, clippy,
  rustdoc and doctest all at exit 0:

  | Step | Edits | Passed |
  |---|---|---|
  | M | 42 | 4014 |
  | L | 2 | 4015 |
  | V | 11 | 4054 |
  | O | 2 | 4084 |
  | G | 3 | 4114 |
  | S | 3 | 4145 |
  | H | 4 | 4162 |
  | K | 20 (the vector hashes are unchanged; regtest 31/31) | 4179 |
  | P | 17 (pages `b39cc9e3…`, `05dd9865…`) | `4200 tests run: 4200 passed, 34 skipped` |

- **Step 11.** B 19 edits applied, then the final gate:
  - nextest 4200/4200; `--doc`, fmt, clippy and rustdoc all 0;
  - vendor-freshness OK;
  - the quote check: `4138 rows … 187 rows … (189 pieces: 0 new, 189
    allowlisted); 0 stale allowlist entries`, with its tests OK;
  - `plan-edits` tests OK, and both identity scripts match;
  - `head -1` prints `14 186`; the J3 rows give `186 tests run: 186 passed`;
  - TRACE holds 186 FJ3 rows;
  - regtest with Core v31.1.0: 31/31.
- **Step 12 (toolkit `16ba5bbf`).** T 19 edits applied:
  - `flags-checked`;
  - `pages: 26 checked, 0 differ`;
  - the guard test 0;
  - `make audit` 0;
  - doc-flag-lint `12 passed, 0 failed`;
  - the PDF builds (exit 0).
- **Step 13.** Not run. Z's two edits apply under `--check` after step 11.

The plan-owned quote check is `4138 rows … 192 … (194 pieces: 0 new, 194
allowlisted); 0 stale`.

## What the gate does not cover

- **No CLI fixture reaches:**
  - Q1, which is unobservable;
  - Q8's `fewest_with` order of the sets;
  - AT17's in-use list counting the `--sibling` letters.
- Prose and placement:
  - the steps' prose and the manual's prose;
  - the "2a" numbering, which renders as part of item 2 in Markdown.
- Other options and bases:
  - the answers' other options;
  - CI's macOS job;
  - a base later than `1ae6382c`;
  - the toolkit after `16ba5bbf`.
- Review: no independent review of this fold has run.

No new Critical or Important found.
