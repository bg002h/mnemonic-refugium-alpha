# Fold J, slice J3 spec: author's report

Branch `spec/fold-j3`, base `master` `0d0dea9b` (J1 and J2 merged).
Commits: `aa2e3d04` (spec, TRACE, PROCEDURES line, WORDING_REVIEW, quote
allowlist), `d77f5ab4` (FOLLOWUPS), and the commit that adds this
report. No review has run. Author: Opus, high.

## 1. Scope map (design note → spec)

| design note | spec location |
|---|---|
| §1 slicing row J3; topic rows 5 and 6 | §5f (whole); status entry "Fold J, slice J3" |
| §1 B6 rows mapped to J3: 3259 (theft procedures half), 3265 (stolen root), 3266 (lost root plate) | §5f page "A seed plate or signer is stolen" (procedure 2), "The root plate is stolen" (procedure 3), "A lost item, kept as lost" (procedure 5); *Compromised seeds, seats and shapes*. The finding texts (J4-I4, J5-C2, R4-C1, R5-I4, S6-I3, S7-I1, S7-I2, J7-I3, J8-I2, S8-I1; J6-I6, J7-I4, S8-C1, SF1-C2, SF1-I1, SF2-C1, SF3-I1, SF3-I2; R8-I3, SF1-I7, JF1-I6) are not in the repo or in B6 (B6 §8 holds ids only); per the note, each row is treated as settled by the note's §4, which §5f writes. F3 §3.6 and §3.7 (`/tmp/fold-I-design-F3.md`) were read for the procedures. |
| §4.1 threat table, the rule, "only destroyed", compromised-seed definition | §5f *The threat table*, *The rule*, *Compromised seeds, seats and shapes* |
| §4.2 procedures 1-5, 7 | §5f *`mr procedure`: J3's pages* (seven pages, the journal's first pages being the seventh) |
| §4.2 procedure 6 (root passphrase forgotten) | §5c "A forgotten passphrase", reworded in place (AT66 opening, routes (a)/(b)) |
| §4.3 hot-device recipe per shape (O14), waypoint reused, batch 1 | §7a *Hot device lost or stolen* rewritten in place; §5f *The hot-device recipe per shape*; `destination_rule` (b)/(c) |
| §4.4 lost root passphrase | §5c "A forgotten passphrase" (root paragraph) |
| §4.5 `mr lost-or-stolen` | §5f *`mr lost-or-stolen`*, *What … checks, in order*, *What it computes*, *The triage*, *AT47*, *AT48*; §7 entry `mr lost-or-stolen` |
| §2.1 AT47 parts (R, kind, fate, letters, root line, H-K `--retire-child`) | §5f *AT47* |
| §5 journal, J3 event rows; pre-printed pages | §5f page "The journal: first pages" (J1's page "The journal" unchanged, J2 Q8 A's precedent) |
| §5.1 J3 rows: AT52, AT73, pages, AT57 manual entries, AT66 | §5f *Kit notes* (AT72, AT52, AT73), pages, *The manual*, *A forgotten passphrase* |
| §6 J3 rows (texts to retire) | §5f *Texts J3 retires*; in place in §5c, §7, §7a, §9 Q28; PROCEDURES superseded line |
| §7.2 rows AT33-AT52, AT57, AT60-AT73, AT79, AT86, AT87 | §5f (each named in bold where it prints) |

## 2. Disposition table (FOLLOWUPS items owed to J3)

| item (FU entry) | disposition | where |
|---|---|---|
| r1 M5 (AT50 "unless you hold its plate") | decided | §5f triage 12, AT50 second form |
| r1 N1 (AT48: what the heir cannot do is sweep) | decided, with J3-OPEN Q2 | §5f *AT48* lead |
| r1 N3 (AT68 could carry `--held none`) | decided: no; AT33 completes the command | row `fj3_at66_completed_by_refusals` |
| r4 M-7 (`--held` and a seatless hot parent) | **J3-OPEN Q1** | §5f `--held` bullet |
| r4 N-3 (AT40 names <P>) | decided | §5f triage 6 |
| r5 M-3 (AT86's hot child letter; seat items at @<h>) | decided (r5's fix text; `hot` also names the child's ms1 plate) | §5f checks step 7 |
| r8 I-2 part (4) (AT47's <file> sentence) | decided | §5f *AT47* line 8 |
| r8 I-3 part (4) (AT57, AT66, AT68 "every card in your kit") | decided | *The manual*, §5c AT66, the journal page |
| r8 M-3's AT48 half (<chain cards>) | decided | §5f *AT48* |
| r8 N-1 (§4.5 stray comma) | decided (not carried) | §5f *What it computes* |
| r8 N-2 (root line after <chain flags> and `--network`) | decided (after part 1b, which follows them) | §5f *AT47*, root line |
| J1 open-question fold: no command when check 3 fails | decided | §5f *AT47*, *When no command can be printed* |
| J2-OPEN Q7: restore AT78's `mr lost-or-stolen` clause | decided | §5f *What J3 changes*, item 2 |
| AT47 part 1b; root line's `--root-letters` | decided | §5f *AT47* |
| `mr-fold-j3-successor-consent-flags` (print-time dry run) | stays open: a new `create` mechanism for J2's AT18/AT21, outside R-Q1's J3 scope; AT47 takes option D's clause; owner after the fold J specs | FU annotated |
| j2-open-deferred F2 (AT21 (2) added co-signer seat) | stays open: J2 text and the frozen note's Letters bullet; owner | FU annotated |
| j2-open-deferred F3 (kit lines disagree) | closed for J3's texts ("every line …") | AT34, AT87, AT47 line 10, pages |
| j2-open-deferred ratify nit 1 (AT87c "the line") | closed (J2's text already "every line"; J3's AT87 too) | — |
| j2 r1 M3, N2, design concerns; r2 M6, M7, M10, AT28 remedy; r3 M4, M6; r4 M4 | stay open: each fix changes J2 (or J1) text, which the brief freezes; re-owned to the J2 plan, the wording review, or the owner (r1 M16/r2 M10 as a documented O29 limit; re-mint sheet design concern) | FU annotated per entry |
| j2 r1 M16 / r2 M10 (letter left out of `--root-letters`) | stays open: no input can catch it (O29); owner | FU annotated |
| j2 r2 design concern (consent flags in J3's AT47) | decided (option D's clause) | §5f *AT47* line 8 |
| j2 r3 design concern (part 1b only when given) | decided for AT47 (line 10); open for J2's AT18 | §5f *AT47* line 10 |
| j2 r4 design concern (capacity refusal) | stays open with the consent-flags item; owner | FU annotated |

`grep -n J3 design/FOLLOWUPS.md` hits that name journey round J3 (E51,
E52, journeys rounds) are not the slice and were skipped.

## 3. J3-OPEN questions

**Q1. `--held` and the hot seat's seed** (review r4 M-7). User moment:
Alice's hot parent E fills no seat; her phone is stolen and she holds E
on a signer. `--held` takes seats, so she cannot say she holds E, and the
AT47/AT48 choice cannot see that she can sweep the hot path.
- A: `--held` also takes `@<L>`, the seatless parent's letter.
- **B (recommended, written)**: `--held @<h>` means "I hold the hot
  child's seed (its device, its own ms1 plate, or its parent)"; the
  parent's seat in `--held` counts too. No letters in `--held`.
- C: no form; the hot seat is held only through its parent's seat.

**Q2. Which runner gets AT47 and which AT48** (walk J-A8; review r1 N1).
User moment: Alice (creator, `--held @0`) reports Carol's stolen plate on
a 2-of-3 shape; she cannot sweep shape 0 alone, yet she is the one who
makes the successor. `mr` knows no roles, so the note's "you hold no
seed of the creator's" cannot be computed and can be false.
- A: AT47 only when the held seats sign a path open now of every
  compromised shape; else AT48 alone, with the note's lead. Alice gets
  no successor command.
- B: AT48 only for `--held none`. Bob (heir) gets AT47 though he cannot
  sweep.
- **C (recommended, written)**: AT47 whenever <R> is not empty, then
  AT48's lines for each compromised shape the held seats cannot sweep
  now: "you cannot sweep <shape> now with the seeds you hold." with the
  path that opens to them (and its `mr member … --for-spend` command),
  the letters that would complete a path open now (never the thief's),
  or "No path of it opens to the seeds you hold".

**Q3. Relative locks in the verdict** (AT38, AT39). User moment: Bob's
seed C is stolen; shape 1's C path is `older(52560)`; a deposit made two
years ago is spendable by the thief today, while the note's AT39 says
"Not an emergency today … until 52560 blocks after each deposit".
- A: the note's text alone.
- B: a shape whose earliest opening is relative is an EMERGENCY.
- **C (recommended, written)**: the line goes on "A deposit to <shape>
  older than <n> blocks is open to them now: sweep it first."

No STOP: J3 needed no wire bit, card field or J1 flag. Every input is a
flag of J3's own verb, as the note's §4.5 defines it.

## 4. Decided as consequences (for review; each argued in §5f)

- A shape's verdict reads members (0, s) over every slot: any member may
  hold funds and locks are non-decreasing in e (§5).
- ITEMs resolve on the positional card; a seed "fills" a seat by letter,
  and by fingerprint where both cards carry one; on an addendum the hot
  entry is its base card's.
- Exit 0 for every triage (EMERGENCY included); usage (2) when the
  command line alone shows the fault, 1 when the cards show it.
- No tip check, no `--accept-tip` (the note: "as `member --for-spend`").
- The chain: not-linked refuses (J1's "every verb but `export`"); AT7,
  AT74, chain-wide checks warn (the note's AT74 row lists the verb as
  warning).
- AT36 whenever the chain's room over the cards given is above 0 (the
  note says "a live base card"); AT1/AT2 not printed by this verb.
- AT45's <date> from `--time` (the note's `<x>` convention; WI5).
- Carriers: a root-made seed's own ms1 plate counts unless a seat it
  fills is in `--held` (follows AT50's two forms); AT50 split into an
  ordinary-seed form (WI2) and a signer-gone form.
- Privacy-only runs replace AT41 with a privacy line (the note's AT41
  does not fit them).
- AT47's letters skip A only when the root line's conditions (i) and
  (ii) hold (note §2.1); AT29 never follows AT76 in AT47 (only `upgrade`
  cards lack the convention).
- Kit lines AT72, AT52, AT73 are appended at the end of the notes, in
  that order, on `create` and `upgrade` cards.
- J3's journal events go on the new page "The journal: first pages"; J1's
  page is unchanged (J2-OPEN Q8 A precedent).
- §7a: several sets sharing X each get their own successor and child (a
  successor takes no `--hot-on`, §5d).

## 5. Changed pre-J3 lines (in place; base `0d0dea9b` → head)

- SPEC 14357 (§5c *Root mode* scope sentence): "loss and theft are fold
  J's slice J3" → "loss and theft are `mr lost-or-stolen` and its pages
  (§5f)".
- SPEC 19752 ("Restoring from the root plate", **When**): "a later version
  of `mr`" → "`mr procedure a-seed-plate-or-signer-is-stolen`".
- SPEC 19822-19823 ("Later cards"): last sentence "Loss and theft are a
  later version of `mr`'s." removed.
- SPEC 19984-19991 ("A forgotten passphrase", root paragraph): AT66
  paragraph added before it; "make a new backup before a signer fails.
  New seeds and a new seed set are a later version of `mr`'s …" →
  routes (a)/(b), the retired root plate and the journal.
- SPEC 19997-19998 (seed paragraph): "a move to a new seed set is a later
  version of `mr`'s" → "a successor replacing this seat: `mr procedure
  replacing-a-seat`".
- SPEC 25212-25213 (§7 `create`, J11 line's parenthesis, not printed):
  "a stolen signer is fold J's" → "a stolen signer is §5f's, `mr
  lost-or-stolen`".
- SPEC 30469-30610 (§7a *Hot device lost or stolen*): rewritten per shape
  (compromised shapes; successor step (3); destination (b) the
  successor; (c) on a fresh seed; several sets each a successor).
- SPEC 31191-31192 (§9 Q28): "replacing seats after a loss is fold J's J2
  and J3" → "… is §5e's and §5f's".
- Added (not changed): the status entry (after J2's), §5f (before §6),
  the §7 entry `mr lost-or-stolen` (after `mr procedure`).
- J2 text changed by reference only (§5f *What J3 changes*, item 2: the
  "Replacing a seat" clause), not edited in place.
- `design/PROCEDURES_refugium_root_mode.md`: one dated "Superseded by
  fold J J3" line in its header; body unchanged.

## 6. Build impact (status entry; FOLLOWUPS `mr-fold-j3-build`)

(1) the verb and its parser; (2) checks in order and refusals; (3)
`mr-codec` `lost.rs`; (4) the triage output; (5) `chain::` AT47 and
AT48; (6) `mr procedure`/`--help` seven pages; (7) "Replacing a seat"
clause; (8) RPI regenerated; (9) `kits.rs` AT72/AT52/AT73 and the guard
row; (10) `destination_rule` (b)/(c); (11) the toolkit manual; (12) the
rows J3 changes (incl. the five allowlisted rows).

## 7. TRACE rows (80, section "Fold J, slice J3", phase FJ3)

Flags: `fj3_flag_verb_listed`, `fj3_flag_height_time_required`,
`fj3_flag_destroyed_one_value`, `fj3_flag_no_accept_tip`,
`fj3_flag_tip_line_no_check`, `fj3_flag_root_letters_values`.
Refusals: `fj3_refuse_no_card`, `fj3_refuse_bad_item`, `fj3_refuse_at35`,
`fj3_refuse_both_forms`, `fj3_refuse_no_item`, `fj3_refuse_held_value`,
`fj3_refuse_at33`, `fj3_refuse_at34`, `fj3_refuse_not_linked`,
`fj3_chain_warnings`, `fj3_refuse_seat_out_of_range`, `fj3_refuse_at79`,
`fj3_refuse_hot_seat_item`, `fj3_refuse_at86`, `fj3_refuse_at87`.
Compute: `fj3_compute_openings_epoch0`, `fj3_compute_same_seed_across_cards`,
`fj3_compute_hot_child_match`.
Verdict: `fj3_verdict_at39_no_opening`, `fj3_verdict_at38_one_letter`,
`fj3_verdict_at38_two_items` (Q3), `fj3_verdict_relative_clause` (Q3),
`fj3_verdict_at40`, `fj3_verdict_root`.
Output: `fj3_out_at36`, `fj3_out_at37`, `fj3_out_at41_at42`,
`fj3_out_at42_forms`, `fj3_out_privacy_only`, `fj3_out_at45_at46`,
`fj3_out_at49_at50_at51`.
Destroyed: `fj3_destroyed_at43`, `fj3_destroyed_never`,
`fj3_destroyed_plate_only`, `fj3_destroyed_root`,
`fj3_destroyed_signer_only`, `fj3_destroyed_item_lines`.
AT47 (each printed command run): `fj3_at47_text_carry_over`,
`fj3_at47_runs_carry_over`, `fj3_at47_hk_text`, `fj3_at47_hk_runs`,
`fj3_at47_hs_text`, `fj3_at47_hs_runs`, `fj3_at47_hn_text`,
`fj3_at47_hn_runs`, `fj3_at47_root_line`, `fj3_at47_root_line_runs`,
`fj3_at47_part1b_without_root`, `fj3_at47_room_successor`,
`fj3_at47_letters_short`, `fj3_at47_at7_form`, `fj3_at47_check3_form`.
AT48 (Q2): `fj3_at48_text`, `fj3_at48_member_runs`, `fj3_at48_shortfall`,
`fj3_at48_no_path`; Q1: `fj3_held_hot_seat`.
Pages: `fj3_proc_list_and_help`, `fj3_proc_page_first_steps`,
`fj3_proc_page_seed_stolen`, `fj3_proc_page_root_stolen`,
`fj3_proc_page_copy`, `fj3_proc_page_kept_as_lost`,
`fj3_proc_page_heir_chain`, `fj3_proc_page_journal_first`,
`fj3_proc_replacing_a_seat_clause`, `fj3_at66_completed_by_refusals`,
`fj3_proc_rpi_restoring_when`, `fj3_proc_rpi_forgotten_and_later_cards`.
Kits and recipe: `fj3_kit_at52_at73`, `fj3_kit_at72`,
`fj3_kit_outputs_gain_only_j3_lines`, `fj3_destination_rule_lines`,
`fj3_recipe_hot_command`.

## 8. Checks run

- `python3 scripts/trace-quote-check.py`: "4012 rows with a Quote column:
  3391 quote spec text, 621 cite none; 197 rows with a quote the spec does
  not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist
  entries; 0 unparsed", exit 0. `--write-allowlist` added exactly 5
  entries (`git diff` checked), all rows the §7a rewrite strands:
  `m11_address_compromised_hot_off_row_refused`,
  `m14_regtest_hot_lost_step1_race`, `m14_regtest_hot_lost_step3_new_set`,
  `m14_regtest_hot_lost_step4`,
  `jf6_create_compromised_not_given_names_sibling` (listed in TRACE *Rows
  J3 changes*).
- `python3 scripts/test_trace_quote_check.py`: "Ran 22 tests … OK".
- Every fj3 row's first quote piece located in SPEC by script (Line
  column filled from it): 0 misses. 80 `fj3_` rows, no duplicates.
- `J3-OPEN` markers: SPEC 6 (`<!-- J3-OPEN: Qn -->`, Q1, Q2, Q3 twice
  each; 12 mentions in all); TRACE Gate cells: Q1 ×1, Q2 ×4, Q3 ×2.
- WORDING_REVIEW: 82 J3 wordings, each checked verbatim (normalised)
  against SPEC by script with its line range; 0 misses.
- `cargo build --locked -p mr-cli`: Finished, `mr 0.1.0-dev (0d0dea9b)`.
  Each printed command's flags were checked against today's `--help`:
  `member` (`--network --shape --epoch --slot --for-spend --seeds --keys
  --seat-check --height --time`), `export` (`--card --network --seeds
  --keys --height --time`), `create` (`--keys --word1 --hot-child
  --retire-child --first-hot-child --seat-map --room --shapes --root`)
  all present. Expected absent (J1/J2/J3, unbuilt): `create
  --supersedes`, `--replace`, `--card`, `--no-other-addenda`,
  `--root-letters`, `--root-first-card`, `member --card`, the verbs `mr
  procedure` and `mr lost-or-stolen`. the global `--network` is accepted
  after the verb (today's `member --help` lists it).
- External facts: BIP-85 (bitcoin/bips `bip-0085.mediawiki`, fetched):
  "Derivation paths follow the format m/83696968'/{app_no}'/{index}'",
  each child "derived from the BIP32 master root key using a fully
  hardened derivation path" — so whoever holds a seed derives every
  child. BIP-39 letter ranges recomputed from the vendored `bip39`
  English list (A abandon…avocado, C cactus…copper, E divorce…exit).
- Grep of the diff: no email, model id or secret.

## 9. Asides (FOLLOWUPS `mr-fold-j3-spec-asides`)

- A1: §5c "Restoring from the root plate", step 2, still says "a move to
  a new seed set is fold J's" (also PROCEDURES §6); the note's §6 table
  missed it; not fixed.
- A2: AT47's fresh letter ignores `--sibling` cards (the verb takes
  none); `create` then refuses with AT15 and lists free letters (fails
  closed).
- A3: the note's AT48 lead presumes roles (Q2, WI1).
- Wording issues J3-WI1 to J3-WI6 are in `design/WORDING_REVIEW.md`.

## 10. What a reviewer should focus on

1. The three J3-OPEN questions, and the consequences listed in §4.
2. Funds safety: every destination text (pages 2 and 3, §7a, the printed
   destination rule) excludes any wallet a compromised seed can spend;
   the waypoint is fresh entropy.
3. The thief's-keys and carriers rules against fixtures with a hot seat
   (HN, HS) and a root (RN), and AT47's <R> and letters.
4. The fixture assumptions a build must confirm (stop and ask if wrong):
   letter A accepted for an ordinary seed; X0, Y0, `<XA>` not A; `create`
   without a `creator` role; J1's U, S′, AY, HN1 and LX as J1/J2 define
   them. The J1 and J2 flags are unbuilt, so commands using them were
   checked against J1/J2 spec text, not the binary.

author: Opus, high
