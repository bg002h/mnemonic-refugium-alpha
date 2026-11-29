## 3. Decisions and open questions

### 3.1 Decisions this plan made

1. **D1: Q1 `mr-fold-j3-r4-renumbered-shape-mapping`, decided** (Brian
   2026-10-16; the Opus architect A, the Fable architect B, both on r4
   I-1's text): r4 I-1's fix text verbatim (the *Paths* sentence, AT48's
   <letters> "in card seats", Build impact (3)'s clause; TRACE fixture
   RV and row `fj3_compute_renumbered_shape`), and the Fable architect's
   plan note: **one** mapping helper, `mr_codec::paths::CardSeatMap`
   through `CardShape::card_seat_map()` (step 1, edit D1, D2), that every
   reader of a shape's key sets uses, by one rule: compare in card seats,
   call the shape's evaluator in its local seats, print card seats. Steps
   M, L and H read through it; no step writes its own mapping. RV measured
   at the base: digest `bf51a0595d812e0a`, set id `bac1e49726d32cad` (r4's).
2. **D2: Q2 `mr-fold-j3-r4-member-renumbered-paths`, decided A+**: Build
   impact (13) adopted with the heir test (`heir_shape` /
   `heir_shape_hot`, step (3)'s <destination>, the heir line); its TRACE
   row with the Fable architect's sentence: the heir pins run on plain
   `--for-spend` (with `--compromised`, `member` skips the heir test:
   measured, `plan-fold-j3-mustdecide-fable-check.md`). Built by step M.
3. **D3: Q3 `mr-fold-j3-r4-heir-page-destination`, decided B** (the Fable
   architect's text): procedure 7's lead-in "sweep it off that card:
   run", and the late deposit goes where that run's step (3) says
   DESTINATION is, the both-destinations form to the heir's own wallet.
   The page's body carries no review tag (the spec text this PR writes
   ends "… does not apply). Retired cards …"; the citation is in TRACE
   and FOLLOWUPS): a tag inside the quoted body would be printed by `mr
   procedure` and `mr --help` (found by step P's author, measured). Built
   by step P; the manual's copy by step T.
4. **D4: the cross-verb audit** (`mr-fold-j3-cross-verb-local-seat-audit`,
   in J3 by Brian's ruling 2026-10-16): step M audited every reader of
   `member_key_sets`, `member_paths`, `member_leaf_paths` and the
   evaluator's seat functions on shapes k ≥ 1 and on an addendum's shape
   0 (its table "The audit", each reader measured or shown right): 24
   wrong readers, each fixed through D1's helper and pinned by a row;
   two no fixture reaches, filed `deferred-minor`
   (`mr-fold-j3-audit-unreached-readers`, Q5 below). The fixes are a new
   Build impact (14) (this PR's spec text) with its `owed-to-build` line.
5. **D5: granularity.** Every file change is an edit block, applied by
   `scripts/plan-edits.py`; a new file is created first by its step's
   `touch` line; the generated files are written by committed
   generators whose output the step pins by sha256:
   `crates/mr-codec/src/fold_j_pages.in` by `scripts/fold-i-clean-procedures.py
   --fold-j` (its changes are step P's edit blocks), and thirteen kit
   vectors under `crates/mr-codec/tests/vectors/` by `mr vectors` (step K,
   after its kit-note edits). There is no change in prose: the implementer writes no test
   and no function body.
6. **D6: seed A relabelled** (TRACE: "a collision fails the fixture: the
   build then changes `own_seed`'s label for that seed, never a row").
   Measured at the base: child 24/0 of `own_seed('A', 0, "")` has letter
   E, HS's hot parent's. `fj3_common::seed_a(i)` builds seed A as
   `own_seed` does from the label "root_fixtures own seed A @<i> (fold J
   slice J3, 0)": <XA> = M, clear of A, B, C, D, E, F, G, H, J and K
   (measured for seats 0 to 3 and the no-seat index). The H-N row's seed
   A, which fills no seat, is seat 0's, so <XA> is one letter in both rows.
7. **D7: `<i>` as the verb reads it**: one to three ASCII digits, no
   leading zero but "0" itself, at most 255 (`lost::Item::parse`); any
   other value is "not an item" (fails closed, the value printed as
   typed).
8. **D8: the codec rows live in mr-cli's `tests/fj3_lost.rs`** (TRACE's
   **Files** named `crates/mr-codec/tests/fj3_lost.rs`): their fixtures
   are cards `mr create` makes, and mr-cli's tests reach `mr_codec`
   directly; this PR's TRACE edit says so.
9. **D9: one RED commit, then nine GREEN commits** in the order M, L, V,
   O, G, S, H, K, P: the `member` mapping first (L and H use its helper
   and its fixed `member`), the computation, the verb and its frame, then
   the triage lines in the frame's order (the verdict and plain-item
   lines, the destroyed lines, AT47, AT48 with the older-epoch line), the
   kit notes and the destination rule, and the pages last (their "run
   what you print" legs run the finished verb).
10. **D10: test files**: TRACE's `fj3_los.rs`, `fj3_at47.rs`,
    `fj3_pages.rs`, `fj3_kits.rs`, `fj3_lost.rs` (D8), and `fj3_member.rs`
    for steps M's rows (TRACE names none for them); fixtures in
    `fj3_common/mod.rs`, declared once in `tests/all.rs`; each section's
    helpers carry its letter as a prefix (`v_`, `o_`, `g_`, `s_`, `h_`,
    `m_`, `k_`, `p_`).
11. **D11: the triage frame** (step V): `lost_or_stolen/triage.rs`
    calls each line group in §5f's order from its own file
    (`verdict.rs` step O, `gone.rs` step G, `succ.rs` step S, `sweep.rs`
    step H); V writes each as a stub that prints nothing, and each later
    step replaces only its own stubs. G's AT43 lines call H's
    `sweep::older_epoch` (it prints the older-epoch line once and "E and
    S" once).
12. **D12: TRACE's count row FJ3** and its paragraph, written by step
    1.4's script from TRACE's own Kind column, as J2's.
13. **D13: every `fj3_*` expectation was measured against the build**:
    each section's author ran its rows and mutations in its own worktree
    (each step's "Machine checks"), and the lead replayed the assembled
    plan from the base (§7).
14. **D14: the J2 build's deferred minors** (`mr-fold-j2-build-r1-deferred-minors`):
    the toolkit items s4 M1, M2, N2 are decided in step T (N3's second
    text by T9, its first stays Minor); the others (T10's legs, the
    `--seat-map` agreement leg, AT29's "kept", T5 over the chain, AT80's
    place, `t21_letters`' guard) touch `create`'s J2 code, which J3
    does not change: they stay with the J2 wording/spec pass.
15. **D15: every printed text is the spec's**, in
    `mr_codec::lost_text` (one section per step) and, for AT47's command
    parts, `mr_codec::chain_text` ("fold J slice J3: AT47"); no row builds
    an expected text with them (§4.1).
16. **D16: rows this plan adds** (the J2 build's lesson (a), (b), (c):
    a rule's every input, every order the spec states, every disagreeing
    leg; and, from the answers' fold, the J3-PLAN-OPEN Q7 and Q8 rows):
    <NADDED> rows, each in this PR's TRACE section "Fold J, slice J3"
    (plan-owned, quoting the spec) and in §4.3, each naming the mutation
    it kills: <ADDEDLIST>.
17. **D17: steps' own decisions within the spec** are listed under each
    step's "Decisions" (V-D1 to V-D13, O-D1 to O-D12, G-D1 to G-D10,
    S-D1 to S-D10, H-D1 to H-D9, P-D1 to P-D12, and M's, L's, K's and
    T's); each is forced by the spec's text or a placement it leaves free,
    and none changes what a row pins. Where a section found the spec
    silent, the point is a §3.2 question, built for its recommendation.
18. **D18: the J3-PLAN-OPEN answers** (§3.2) are folded into the steps
    they change: V (Q2, Q7), S (Q7), M (Q3), H (Q8), K (Q9), T (Q7, Q9,
    and the manual's lockstep copies of Q1, Q2, Q6 and Q8); each step's
    "Candidate J3-PLAN-OPEN questions" now says "Decided" with the
    consequence there, and the plan-owned spec, TRACE, FOLLOWUPS and
    WORDING_REVIEW texts are the fold's first commit (§3.4).
19. **D19: the plan's review r1** (eight slice reports,
    `design/agent-reports/plan-fold-j3-r1-*.md`, 0 C / 8 I; folded at
    the owner's "Opus/Fable decide all"; the fold's record
    `design/agent-reports/plan-fold-j3-r1-fold.md`): each Important is
    folded with its report's fix text, and every new row or leg names the
    one-line mutation it kills, each run in the fold and killed:
    - `front` I-1: AT47's line 2a says "another mr1 card", "each such mr1
      card" and "; an md1 card names no letter: give it to the command
      below only" (plan-owned erratum; S2, the rows' literal, T's copy);
      `fj3_flag_sibling_values` gains an md1 leg. **Decided:** the leg
      pins the refusal the build prints for an md1 value, "a card
      argument is an md1 string (not echoed), not an mr1 string; a card
      is its mr1 strings" (measured), not the report's "a card argument
      is not an mr1 string", which clap prints for other values only;
      consequence: none beyond the leg's text.
    - S I-1: AT47's `need` counts the successor's new hot child when
      `@<h>` is in <R>, and AT17's <what> ends "the hot seat's new
      child" (plan-owned erratum, §5f *Letters*; S1, S3); new row
      `fj3_at47_letters_short_hot_child`. **Decided:** on H-N with no
      letter left, <what> names both "the hot seat's new parent seed and
      the hot seat's new child", as the erratum's "last in <what>" reads;
      consequence: `fj3_at47_letters_short_new_parent` and its TRACE
      text are re-pinned to that line.
    - OG I-1: G3's `at50` takes a seed's lowest seat other than the hot
      seat (G-D7); new row `fj3_at50_hot_seat_below_parent`, fixture HB
      (R500, R503).
    - M I-1: edit M43 maps `create`'s shape-0 slot table and row echo;
      audit line 47; leg 4 of `fj3_create_addendum_shape0_lines`, fixture
      ADD0 (R105). **Decided:** Build impact (14)'s list names them
      (plan-owned erratum) rather than leaning on its general sentence,
      so that the item lists every reader the build maps.
    - M I-2: `fj3_decode_addendum_seat_lines` asserts one origin-path line
      and no "@1 m/270028'/1'/3'" (kills M37 reverted).
    - L I-1: an addendum's hot seat and hot entry are its own base card's
      (`lost::own_base_of`), else its live base card's, in `lost::hot_of`
      and the verb's `hot_card` (plan-owned erratum, §5f *Seats and seeds
      of an ITEM*); the AH leg of `fj3_retired_hot_warning`.
      **Decided:** (a) Q1's sentence for an addendum given with `--card`
      follows the same rule ("its own base card's, else its live base
      card's"), so the two sentences agree; consequence: none printed, as
      Q1 says; (b) the AH leg of `fj3_retired_hot_no_line`, which pinned
      the old reading, is removed (the row keeps its N leg); M20 stays
      killed, by `fj3_retired_hot_warning`, `fj3_refuse_at33_addendum`
      and `fj3_addendum_needs_base`; (c) `fj3_refuse_at33_addendum`'s
      TRACE quote follows the rewritten sentence; (d) the AH leg also
      pins the verdict on HN's shape 1, which step O prints; the row is
      homed S, so it passes there.
    - L I-2: six legs, with the report's runs and lines, in
      `fj3_verdict_at40_forms`, `fj3_held_hot_seat`,
      `fj3_addendum_needs_base`, `fj3_at47_chain_flags`,
      `fj3_hot_gone_three_conditions` and `fj3_destroyed_root`.
      **Decided:** leg 4's AT48 half (one "you cannot sweep shape 0"
      line) goes to `fj3_at48_chain_cards_order`, homed H, since step H
      prints AT48 and `fj3_at47_chain_flags` is homed S (found by the
      fold's first replay: step S's checker failed the row); its
      sweep-order half stays, and the copy mutation fails both rows.
    - `tail` I-1: step 13's status block is scripted (J2's step 10.4 with
      J3's names, the path `…/refugium-coordinator/coordinator/status/`,
      the commit and push to `coordinator`, `status-pushed`), and §6
      names the same path.

    Each behaviour change has its FOLLOWUPS line (`mr-fold-j3-build`),
    closed by step 11's B20 to B24; the manual (T) carries the line 2a,
    letters and *Seats and seeds* changes. The r1 Minors and Nits are
    filed `deferred-minor`, one entry per report.
20. **D20: the plan's review r2** (four slice reports,
    `design/agent-reports/plan-fold-j3-r2-*.md`, 0 C / 3 I; folded at
    the owner's "Opus/Fable decide all"; the fold's record
    `design/agent-reports/plan-fold-j3-r2-fold.md`): each Important is
    folded with its report's fix text, and every new leg names the
    one-line mutation it kills, each run in the fold and killed:
    - HK-tail I-1: AT48's <path> is step G's `lost::path_key_words`
      (H3's `words`); H1's `h_path_words` and `h_parts` are deleted;
      H-D2 is rewritten; `fj3_compute_renumbered_shape` gains the thresh
      leg (`wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, `ms1@1
      --held @0`, "Its 1 of {B, C} path"). **Decided:** (a) the walk is
      step G's (edit G2), not step L's as the report says, so H-D2 and
      the prose name G2; consequence: none (H follows G); (b) the leg
      builds its card inline with `two_seats`' arguments, since
      `two_seats` is private to `fj3_common`; consequence: no edit to
      `fj3_common`; (c) M18 is restated on G2's `multi` arm, since H1's
      is gone; it still fails `fj3_compute_renumbered_shape` and
      `fj3_at48_shortfall` (measured); (d) H's stop question no longer
      lists `h_path_words` and `h_parts`, and its *Not covered* names
      G2's walk.
    - L-V I-1: `fj3_retired_hot_no_line` gains the report's HN leg with
      its kept-hot-seat successor (no `hot` line); it kills M28, so the
      Kills cells (§4.3, V) say so.
    - L-V I-2: `fj3_destroyed_item_lines` gains the report's leg (HN,
      `--destroyed hot --held @0` and `hot --held @0,@1`: no "seat @2
      (hot): assumed safe" line); it kills `named` without `hot`.

    **Decided:** only HK-tail I-1 changes what the build prints, so it
    alone has a FOLLOWUPS line (`mr-fold-j3-build`), closed by step 11's
    B25 (GH); L-V I-1 and I-2 add legs to rows whose lines are already
    owed. The r2 Minors and Nits are filed `deferred-minor`, one entry
    per report.

### 3.2 J3-PLAN-OPEN questions (answered)

Each was built for its recommendation; the answers' fold (2026-10-18,
owner ruling "Opus/Fable decide all": the coordinator's decisions on the
architects' reports `design/agent-reports/plan-fold-j3-open-opus.md` and
`…-open-fable.md`; the fold's record
`design/agent-reports/plan-fold-j3-open-fold.md`) wrote one answer line
under each question (step 0 counts those lines: `9`) and folded every
answer that changes the plan into its steps, each step's "Decided" item
giving the consequence there.

- **Q1** (L-Q1): an addendum given with `--card`: which hot seat and hot entry it takes (§5f gave one only to a positional addendum). Built A: every addendum given takes its live base card's.
  J3-PLAN-OPEN Q1 ANSWERED: A, plus one plan-owned spec sentence (§5f *Seats and seeds of an ITEM*: an addendum given with `--card` takes its live base card's hot seat and hot entry, when that card is given, and none otherwise; `create` refuses every addendum shape on the hot seat, chain-wide rule 8 and check 4, so nothing the verb prints depends on it). No code change, no row (the premise's refusal is J1's `fj1_add_chain_checks_on_new_card`).
- **Q2** (V-Q1): `mk1@<i>` naming a seat the positional card lacks. Built A: not refused.
  J3-PLAN-OPEN Q2 ANSWERED: B: step 7's seat refusal answers an `mk1@<i>` item too, plain or with `--destroyed` (plan-owned erratum, §5f step 7). Step V: one match arm in `step7` (edit V2) and `lost_text::no_such_seat`'s doc (V1); row `fj3_refuse_seat_out_of_range` gains the `mk1@7` legs; FOLLOWUPS `mr-fold-j3-build`'s J3-PLAN-OPEN Q2 line, closed by GREEN V.
- **Q3** (M-Q1): `member`'s `script:` line on a shape k ≥ 1 prints the shape's own `@j`. Built A: unchanged.
  J3-PLAN-OPEN Q3 ANSWERED: B: the `script:` line in card seats, like every other member line (plan-owned erratum, Build impact (13) and (14)). Step M: edit M23 maps every member line; row `fj3_member_renumbered_member_lines` leg 1 pins "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))" (measured); FOLLOWUPS line closed by GREEN M.
- **Q4** (M-Q2): `create`'s "template, in the stored numbering:" on an addendum. Built A: unchanged.
  J3-PLAN-OPEN Q4 ANSWERED: A: unchanged (the label says what it prints, the wire text; nothing reads it). No plan change.
- **Q5** (M-Q3): two readers no fixture reaches (`create`'s same-seed lines and `CostUnsignable` on an addendum's shape 0). Built A: deferred.
  J3-PLAN-OPEN Q5 ANSWERED: A: deferred, `deferred-minor` `mr-fold-j3-audit-unreached-readers` (its **What** now says the first is unreachable while AT15 and chain-wide check 4 hold). No plan change.
- **Q6** (G-Q1): AT50 for a seatless hot parent with no carrier left while the hot seat is not gone. Built A: no line.
  J3-PLAN-OPEN Q6 ANSWERED: A, with a plan-owned erratum to AT50's second form ("the seat gone, its seed with no carrier left …, or named plain: no line"). No code change; leg 2 of `fj3_hot_gone_three_conditions` cites it.
- **Q7 ⚠** (S-Q1; spec aside A2, re-graded Important: a printed command failed as printed): AT47's fresh letter can be one a `--sibling` set uses. Built A.
  J3-PLAN-OPEN Q7 ANSWERED: C+: the verb takes `--sibling <mr1>` (optional, repeatable, one card per value; read at step 3 with "sibling <k>: "; read only for its letters), AT47's letters are fresh of the `--sibling` cards too, and AT47's line 2a (the sibling hint, the Opus architect's text) prints before the first new seed's line when line 3 or 4 prints and no `--sibling` is given (plan-owned errata, §5f *Invocation*, *`--sibling`*, steps 1 and 3, *Letters*, *The lines*, §7's entry). Code from the Fable architect's measured change (steps V and S), line 2a's place and text from the Opus architect's; rows `fj3_flag_sibling_values` (V), `fj3_at47_sibling_letter`, `fj3_at47_sibling_hint` (S), ten AT47 rows' blocks gain line 2a, and `s_is_at47_line` learns it (dropping that kills `fj3_at47_sibling_hint` and eleven more rows, measured); the manual in lockstep (step T); FOLLOWUPS lines closed by GREEN S and by the toolkit PR.
- **Q8** (H-Q1): AT48's <letters> with several alternatives of two or more seats. Built A: §5f's gloss.
  J3-PLAN-OPEN Q8 ANSWERED: A, with a plan-owned erratum (each set's letters joined as a list, the sets of the fewest size in ascending order of their card seats joined by " or "; the contradictory "the form `member` uses" dropped) and the codec row `fj3_at48_letters_alternatives` (step H; at RED it runs against a stub, edit R920, which step H's edit H4 replaces). No behaviour change.
- **Q9 ⚠** (K-Q1; r3 I-4 note with r4 M-3, re-graded Important: a silent wrong card): the destination rule's (b) on a seed theft. Built A.
  J3-PLAN-OPEN Q9 ANSWERED: B+: (b)'s erratum ("(`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)") and the same seed-theft wording in the rule's header ("no key of the lost device or of a compromised seed can spend") and (a) ("no compromised seed (a stolen one, or a child that was ever on the lost device, …) fills any seat"), the Opus architect's texts (plan-owned erratum, §5f *The hot-device recipe per shape*, Build impact (10)). The literals sit in six places: K3 (widened to the header and (a): an edit ID is a letter and a number, so there is no "K3a"), R701, K18, K19 (each widened the same way), R710, and step T's T10 (the manual's header, (a) and (b) blocks); FOLLOWUPS line closed by GREEN K.

### 3.3 Deferred minors

Every open `deferred-minor` line owned by the J3 plan is decided within
the spec (with its row), left Minor (with why), or a question above;
each step's "Deferred minors" gives its own, and this PR's FOLLOWUPS
edits record each disposition. **Re-graded:** ⚠ two re-graded to Important: spec aside A2 (`mr-fold-j3-spec-asides`, Q7) and the r3 I-4 note with r4 M-3 (`mr-fold-j3-spec-r3-deferred-minors`, `mr-fold-j3-spec-r4-deferred-minors`, Q9); both are now decided (Q7 C+, Q9 B+, §3.2), each with its `owed-to-build` line. No other
deferred minor whose text this PR changes is now Critical or Important.
The ungraded design concerns (seat ITEMs bind to the positional card,
r2 and r3; AT50's "assumed safe" on a `root` run, r1) are the owner's,
not this plan's; the destination rule's hot-loss wording on a seed
theft (r3 I-4 note) is decided by Q9's B+ (the header and (a) as well
as (b)).

### 3.4 The plan-owned edits (this PR's first commit)

`design/SPEC_refugium_mr1.md`: Q1's three edits, Build impact (13) and
(14), Q3's procedure 7 text. `design/TRACE_mr_v0_1.md`: fixtures RV (and
the sections' new fixtures), the header's ruled-questions sentence (r1
N-3), the fixture list's S1P and HN1 (r1 M-7), the **Files** sentence
(D8), rows `fj3_compute_renumbered_shape`, `fj3_member_renumbered_shape_paths`,
the extended `fj3_proc_page_heir_chain`, and the <NADDED> added rows.
`design/FOLLOWUPS.md`: the three must-decides and the audit resolved,
`mr-fold-j3-build`'s (13) and (14) lines, each deferred minor's
disposition, the new `mr-fold-j3-audit-unreached-readers`. The quote
check after it: <QUOTECHECK>.

The answers' fold adds (its own first commit, by
`design/plan-fold-j3-parts/open-fold/planowned_open.py`):
`design/SPEC_refugium_mr1.md`: the plan-owned errata of Q1, Q2, Q3
(Build impact (13) and (14)), Q6, Q7 (*Invocation*, *`--sibling`*, steps
1 and 3, *Letters*, AT47's line 2a, Build impact (1), §7's entry), Q8 and
Q9 (*The hot-device recipe per shape*, Build impact (10)).
`design/TRACE_mr_v0_1.md`: the rows `fj3_flag_sibling_values`,
`fj3_at47_sibling_letter`, `fj3_at47_sibling_hint` and
`fj3_at48_letters_alternatives`, fixture SB, and the texts of the rows
the answers change (`fj3_refuse_seat_out_of_range`,
`fj3_member_renumbered_member_lines`, `fj3_hot_gone_three_conditions`,
`fj3_destination_rule_lines` with its quote, `fj3_flag_verb_listed`, and
ten AT47 rows' line 2a). `design/FOLLOWUPS.md`: `mr-fold-j3-build`'s
five J3-PLAN-OPEN lines (Q2, Q3, Q7, Q7's manual, Q9), the dispositions
in `mr-fold-j3-spec-asides`, `…-spec-r3-deferred-minors`,
`…-spec-r4-deferred-minors` and `mr-fold-j3-audit-unreached-readers`, and
the record `mr-fold-j3-plan-open-questions`. `design/WORDING_REVIEW.md`:
J3-W137 to J3-W139.

The review r1 fold adds (in the fold's commit, by
`design/plan-fold-j3-parts/r1-fold/planowned_r1.py`; D19):
`design/SPEC_refugium_mr1.md`: the plan-owned errata of `front` I-1
(AT47's line 2a), S I-1 (*Letters*: the new hot child), L I-1 (*Seats
and seeds of an ITEM*, with Q1's sentence) and M I-1 (Build impact
(14)'s list), and notes in Build impact (2), (3) and (5).
`design/TRACE_mr_v0_1.md`: the rows `fj3_at47_letters_short_hot_child`
and `fj3_at50_hot_seat_below_parent`, fixtures HB and ADD0, and the
texts of the rows the fold changes (`fj3_at47_sibling_hint` with its
quote, `fj3_flag_sibling_values`, `fj3_at47_letters_short_new_parent`,
`fj3_create_addendum_shape0_lines`, `fj3_decode_addendum_seat_lines`,
`fj3_retired_hot_warning`, `fj3_retired_hot_no_line`,
`fj3_refuse_at33_addendum`'s quote, and L I-2's six rows).
`design/FOLLOWUPS.md`: `mr-fold-j3-build`'s five r1 lines and the
audit entry's reader 47; the r1 Minors and Nits (the fold's first
commit, eight `deferred-minor` entries). `design/WORDING_REVIEW.md`:
J3-W138's text and J3-W140.
