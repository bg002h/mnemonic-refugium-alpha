# Fold J, slice J1 spec: the owner's rulings on J1-OPEN Q1 to Q8, folded

Branch `spec/fold-j1`, base `96cd85af`, head `49b9ba7a` (pushed).
Commits:
- `6b00d5dc`: spec and TRACE;
- `49b9ba7a`: FOLLOWUPS.

The fold author was the Opus model at high effort. The sources were not
edited: `fold-j1-spec-author.md`, `fold-j1-open-architect-opus.md` and
`fold-j1-open-architect-fable.md`.

Ruling (owner, 2026-10-13, "Accept all"): Q1 A, Q2 A, Q3 B, Q4 A, Q5 A,
Q6 A, Q7 A and Q8 A, plus the architect texts named in the brief.

## Per question

- **Q1 A.** The Fresh-letters bullet is now the Fable text: "no letter is
  free for <what>", where <what> is a seat or "the hot seat's new parent
  seed". Check-order step 9 gains "or, when no letter is fresh at all,
  AT17's first sentence (*Fresh letters*) in its place". The Opus
  predecessor-without-fingerprints text follows AT30 in *What J1's
  `create` refuses until J2*. The Opus J2 note on AT18's 8-shapes form
  is filed in `mr-fold-j2-spec-carried`, not as spec text.
- **Q2 A.** The Opus page "The journal" is added after "For an heir",
  verbatim, with its four paragraphs wrapped. The `mr procedure` list
  edit and the order-steps parenthesis are the Opus texts. The §5c
  `mr --help` sentence (fold J's pages) and status Build impact (14) and
  (17) now say three pages.
- **Q3 B.** The trigger uses the Fable test wording: "The retired test
  is §5c's `--hot-on` rule, read with this run's history inputs: … this
  child included (review r4 M-9)". The AT85 bullet is replaced by the
  Opus text: both forms, <input>, and the lowest-index tie rule.
- **Q4 A.** Marker removed and ruling noted in three places: §3, rule
  1, and the §5d bullet. No other text.
- **Q5 A.** Marker removed and ruling noted. The Opus bullet *An
  addendum's horizon and S_total* is added after the Q4 bullet, and
  step 1's conflict list names it.
- **Q6 A.** The remedy is now "…or `--room` and `--shapes <file>` for a
  room successor (a full move)". The Opus and Fable texts are
  identical.
- **Q7 A.** The Opus forked-chain reading rule is appended after the AT7
  warn sentence, verbatim.
- **Q8 A.** Marker removed and ruling noted. Check 3's reference was
  reworded to "ending as the contiguity check gives for that run". The
  optional AT74 ending was **not folded**, because the Opus text leaves
  its `@<i>` undefined. Its trigger ("both overlapping addenda add a
  seat") also need not mean that the two share one seat. Following the
  brief, it is filed in `mr-fold-j2-spec-carried` as the owner's call.

Every other "J1-OPEN Qn" reference was reworded to name its section:
- the status entry's Open paragraph is now a **Ruled** paragraph;
- Build impact (2), (8), (10), (11), (12), (14) and (17) were updated;
- "The build starts only once this spec is GREEN";
- check-order steps 7, 8 and 9.

## TRACE

**Rows added (6):**
- `fj1_chain_forked_chain_reading` (Q7: the room line in the two decode
  orders);
- `fj1_add_horizon_and_s_total` (Q5);
- `fj1_hot_no_free_letter_for_new_parent` (Q1, Fable form);
- `fj1_later_card_after_card_without_fingerprints` (Q1, Opus text);
- `fj1_hot_at85_child_below_a_retired_child` (Q3: the second form, the
  other length, and the tie rule);
- `fj1_proc_the_journal_page_word_for_word` (Q2).

**Rows changed (6):**
- `fj1_add_no_free_letter_refused`: the quote is now "for <what>";
- `fj1_succ_no_replace_refused`: new text, and each remedy is run;
- `fj1_chain_two_successors_warned_in_recovery_verbs`: pins the export
  live lines and "replaced by <dS> and <dS′>";
- `fj1_proc_list`: 17 lines, adding "the-journal: The journal";
- `fj1_proc_help_appends_pages`: three pages;
- `fj1_hot_at85_then_runs`: line number only.

**Other TRACE changes:**
- The Gate column is cleared on all 13 Q-gated rows.
- The intro sentence now records the ruling.
- FJ1 now has 160 rows (was 154), with no duplicate names.
- The allowlist is unchanged.

## Gate

| check | result |
|---|---|
| `python3 scripts/trace-quote-check.py` | 3836 rows; 192 rows not held (194 pieces: **0 new**, 194 allowlisted); **0 stale**; 0 unparsed; exit 0 |
| `python3 scripts/test_trace_quote_check.py` | Ran 22 tests, OK |
| `cargo build --locked` | Finished, exit 0 |
| `grep -c 'J1-OPEN' design/SPEC_refugium_mr1.md` | 0 |
| model ids or email in the diff | none |

## Stop questions

None is blocking. Each item below was decided by reading the brief.
Override any of them if you read the brief differently.

1. **Q3: one Fable sentence was left out.** The sentence is "AT85's
   <input> names the retiring input as §5c's refusal does." Read
   literally, it conflicts with the Opus AT85 <input> forms. §5c's
   refusal says "named by `--retire-child`" or "of compromised set
   <id′>", while the Opus forms are "`--retire-child <P>/<len'>/<i>`" or
   "set <id>, given with `--compromised`". The brief took Fable's *test
   wording* and Opus's second form. I read the omitted sentence as
   neither of those, so I did not fold it. If it should have counted as
   a conflict, the owner rules.
2. **Q8: the AT74 ending was judged not exact** (`@<i>` is undefined), so
   it is filed rather than folded, as the brief directs.

## Not folded: the brief names none of these

The Fable report has three items that are neither filed nor folded:
- Q2's order-steps pointer "(see `mr procedure the-journal`)";
- Q4's appended sentence "The chain's bundle list therefore changes only
  on a successor";
- Q8's J3 note that the composition rule should print no command when
  the chain fails check 3.

Is the J3 note worth a `mr-fold-j3-spec-carried` line? That is the
coordinator's call.

## For the reviewer

- **Stale but harmless.** The Q4 bullet's sentence "Whatever the owner
  rules on the bundle list, `--hot` and `--hot-on` stay refused" is left
  as written.
- **Forked form lives only in AT7.** The §5d *`export` on a chain*
  paragraph still says "replaced by <d'>". The forked "<list>" form
  lives only in the AT7 bullet, where the Opus text places it.
- **Unverified behaviour in new rows:**
  - In `fj1_hot_at85_child_below_a_retired_child`, the claim that
    `--replace @2` exits 0 next to `--retire-child B/24/3` is not
    verified.
  - `fj1_hot_no_free_letter_for_new_parent` needs an HS chain that names
    all 16 letters.
  - No row covers the `--compromised` (another set) case of the Q3 test.
