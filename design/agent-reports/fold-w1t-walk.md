**Fold T8/digest: STOP-T8 (option A) and Titles Q3 (digest line) folded, W6 title dependency recorded; no STOP; 2 Minor (1 fixed), 1 Nit. See the last section.**

**⚠ Fold T6/T7/BYO: STOP-T6, STOP-T7 and the BYO warning folded as ruled; one new STOP open (Important): STOP-T8, the practice footers of the `Plates password` screens. See the last section.**

**⚠ Fold STOPs T4/T5: both folded as ruled; two new STOPs open (Important): STOP-T6 (ST-W-01b's "writes them to no file" after a plates file) and STOP-T7 (ST-CL-02's passphrased-seed route also ends "only filled"). See the last section.**

**⚠ Two STOPs open (Important): STOP-T4 (M-3, swap vs "never written to disk") and STOP-T5 (Q10/Q12's record-seat signer check proves no key on mr-gui's cards). Both need Brian's ruling. Everything else is folded.**

# Fold: the W1T wording walk into SPEC_w1t_mr_sitting_tui.md

Author: Claude Opus 5.5 (claude-opus-5-5). Brief: coordinator `briefs/author-w1t-walk-fold.md`. Worktree
`/scratch/cache/wt-mr-w1t-spec`, branch `design/w1t-tui-spec`, head at start e5577517f (checked). Fold commit
6dc4b4167 (spec + FOLLOWUPS); this report is committed alone after it. Not pushed.
Sources: coordinator `status/w1t-wording-walk.md` (Q1-Q14), `agent-reports/architect-w1b-memlock.md` texts 3, 4 and M-3.

## Gate
- Before (e5577517f): `spec-gate-w1t: 115 texts, 81 rows, 17 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.
- After (6dc4b4167): `spec-gate-w1t: 120 texts, 89 rows, 18 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

## What changed, per brief item
1. Hand-back (§T9.3): ST-W-01/01b are now Brian's Q1 text in the future tense. They show on the `Hand-back` screen before any file exists. Enter writes the hand-back and prints ST-HB-W4 (new) or ST-HB-W3. §T7.4's "written again when entered" now happens at that Enter. §T7.3's E2 is now ST-HB-W4/W3 (line mode: ST-HB-W1).
2. Continuous screen (§T9.3, §T10.3): the explanation stays above, then ST-HB-W4 ("Hand-back written: <path>. In mr-gui, look the keys over and press Mint; this screen then finds the wallet by itself."), then the wait lines.
3. Waiting (§T10.3, §T4): ST-W-02 Skip shows only while no file is found (Q5). An accepted file replaces Skip with ST-W-09 (Q7, verbatim), and there is no Skip and no n (Q6). On ST-W-09 only Enter, Ctrl-Q, Ctrl-C, Ctrl-G, PgUp and PgDn act; Esc, s, y and n are dropped. The new key line is ST-T-15. The poll goes on under ST-W-09.
4. Fail (§T10.2): the loud lines are ST-W-08 (a) "ERROR! Seat @<j> does not hold <name>'s key!" or (b), or the new ST-W-11 for a fail that names no seat. Then ST-CL-04 "mr-gui will not take deposits to this wallet." (Q9) and ST-W-07 (Q8, verbatim). The I9 fail is written first. Then the I8 is renamed `<closing-in>.failed`, replacing any earlier `.failed`, and only if its inode is the one read. A failed rename gives ST-W-10 and Enter retries. No "may" in any of these texts.
5. Success (§T9.5): the screen has the ST-END-05 headline in reverse video and ST-END-07 (a)(b)(d)(e). Form (c) is replaced by ST-END-13 (the reason, after Q10), ST-END-14 (Q12's five steps, with the exact fp and `m/<path>` from I8's record line) and ST-END-15 (the KEY footnote with the mk1 form). Then one Next line (ST-END-10) and ST-END-12 "Press Enter to wipe your secrets from memory and end." What survives: ST-END-05, 07, 10 and 12 (rewritten). ST-END-06, 08, 09 and 11 are gone; their `<unchecked>`/`<wait>` fills moved into ST-END-02. A passing TUI run opens `End` at once, with no ST-CL-03 or ST-UI-01 step in between. mr verify's success wording: see STOP-T5.
6. Going back (§T5.3, §T7.3, §T7.4): the lock runs from the hand-back's write until a result or Skip. ST-T-13 is Q14's text verbatim and is drawn over the body, because its 114 characters do not fit the key line. Going back is allowed after a fail, after a pass and after Skip. The new ST-BK-07 (Q11b, verbatim) renames the passed I9 and its I8 to `.replaced-<k>`, before the hand-back is renamed. The undo now covers 3 renames, and ST-BK-06b gained a `<stuck>` fill. ST-BK-04 was reworded per Q11. Erratum §T19.5 reverses STOP-T2/T2b's lock, and §T20 STOP-T2 points to it.
7. Quit: ST-Q-02 stays short. "seeds" became "your secrets", and the fail form now reads "mr-gui will not take deposits to this wallet". ST-END-04 and ST-END-01/02 got the same fail wording.
8. Vocabulary: ST-T-14, ST-W-03/04/05 and ST-W-L1 now say "Refugium wallet"/"Refugium wallet file". "seat" is kept. ST-CI-* are untouched (not walked).
9. W1b: text 4's condition ("memory is locked at that screen") is now in §T9.3. Text 3 (ST-T-12 disappears when the lock holds) is noted in §T9.1 with no text change. M-3 is STOP-T4.
10. W2: §T19.3 gains items 7-11 (W2-a, W2-b, W2-c, which also covers the after-pass rename, W2-d, and the atomic-I8 dependency). Item 4's W2-C-02 is superseded by item 8. FOLLOWUPS has `w1t-walk-mr-checklist-signer-first`, a deferred item owned by an mr text PR after W1T, which waits on STOP-T5.

TRACE (§T16): `ms_w1t_locked_after_result` is replaced by `ms_w1t_locked_while_waiting`. 8 rows are new:
`handback_enter_writes`, `found_prompt_keys`, `found_prompt_poll`, `failed_i8_replaced`, `fail_rename_fails`,
`success_record_seat`, `back_after_pass` and `return_after_pass`. 21 existing rows changed (counted from the diff: row names on both - and + lines). §T17 adds a rule: every TUI test that reaches the hand-back types its Enter, and one Enter on ST-W-09. Line mode's answer lists do not change. `ms_sit_closing_ready_fail` now also checks `.failed`. §T18 gains item 18.

Author decisions (not STOPs; for the reviewer) are listed in §T20's "Decided in the walk fold". In short:
- Line mode keeps the base's hand-back step, with no Enter before the write.
- I9 is written before the `.failed` rename.
- A failed run's own lines stay above the loud lines.
- The after-pass cost renames the I8 too.
- ST-END-14 (4) puts the card strings before `--keys`. The walk's form would not work: `--keys` has `num_args = 1..` (crates/mr-cli/src/seat.rs:117), so it would swallow the mr1 strings as keys.
- Row `ms_w1t_success_screen_plate_skipped` used to expect "(their checks were skipped)" for one plate, which contradicts the fill rule. It now expects "(its check was skipped)".

## STOPs (undecided product points; written as open STOP-T4, STOP-T5 in §T20)
- **STOP-T4 (Important).** ST-W-01 says "your secrets are never written to disk" and shows when memory is locked. But I3 (the plates file: words + ms1) lives on tmpfs, and tmpfs pages swap on a host with swap even when process memory is locked (M-3; hwm DESIGN_refugium_os.md:697, checked; the stick has no swap, :112, checked). ST-W-01b's "writes them to no file" is also untrue whenever I3 was written. Options are in §T20: (A) a swap probe, (B) one clause true on every host, (C) accept and record. The texts stand as STOP-T1 ruled until then.
- **STOP-T5 (Important).** mr-gui's cards carry no Pubkeys TLV (§T19.4's finding). So a record or mk1 seat is untied, and `mr verify … --keys "@<j>=record"` ends `verify: passed, but seat @<j> is only filled: nothing on this card ties its key to this wallet; …` (verify.rs:1084-1088; seating.rs:1687-1698; already the expected cell of row `ms_w1t_verify_card_passphrase` (2)). Read in the code, not run. Three things follow:
  - The signer route proves no key match on these cards.
  - Step 5 has no output that means "it matches"; "mr verify's success wording" here is that `only filled` line.
  - The addendum's mk1 caveat is untrue as well.

  Options are in §T20: (A) accept and explain, (B) the fingerprint check alone, (C) mr-gui mints with a chain flag so seats are keyed, (D) `--seeds`. ST-END-14 (5)'s `<pass>` and ST-END-15's `<mk1>` stay open until a ruling.

Critical: 0 · Important: 2 (STOP-T4, STOP-T5) · Minor: 0 · Nit: 0

## Fold STOPs T4/T5 (Claude Opus 5.5, claude-opus-5-5; 2026-11-18; spec commit d23b0aef7)

Brief: coordinator `briefs/fold-w1t-t4-t5.md`. Rulings: coordinator `status/w1t-wording-walk.md` "Fold STOPs". Fact-check: coordinator `agent-reports/factcheck-coldcard-registration.md`.

- **STOP-T4, ruled (A), folded.** §T9.3 gains "The swap probe": run each time the `Hand-back` screen is entered (with the lock test), its choice held for that screen and the `Wallet check` screen; reads `/proc/swaps` whole; no active swap = read OK, first line starts `Filename`, no later non-blank line; anything else (open/read error, missing or other header, any listed device, zram included) = swap active. "A plates file was written" = this session created `plates.tmp` at least once, whatever the write's outcome; no RAM folder = none. Nothing printed; path and read are a unit-test seam. ST-W-01 / ST-W-01b note cells carry the new condition. Row `ms_w1t_wait_text_lock` leg 1 gets a header-only `/proc/swaps`; new row `ms_w1t_wait_text_swap` (6 legs: swap+I3, read error+I3, empty file+I3 -> ST-W-01b; no RAM folder with swap or read error -> ST-W-01; failed I3 writes + swap -> ST-W-01b; text kept on `Wallet check`). §T18 item 8 names the probe and the row. §T20 STOP-T4 marked ruled.
- **STOP-T5, ruled (E), folded within the fact-check's limits.** ST-END-14 now has four steps: (1) load words (+ passphrase) on the Coldcard; (2) main screen shows `<fp>` (either case), another means wrong words or passphrase; (3) from mr-gui, register this Refugium wallet with Skip Checks off (it turns every check off); registered only if the key the Coldcard makes at `m/<path>` is in the wallet, else refused, examples `"my key not included"`, `"My key … missing in descriptor."`, `"… wrong pubkey"`; (4) no deposit until registered. ST-END-15 is the limit: proves only that the wallet holds that key; not the other seats' keys, nor that it is seat `@<j>`. KEY footnote and mk1 caveat gone. `mr verify --keys` dropped, not kept as a well-formedness check: the success screen shows only after this sitting's wallet check read the card and passed. ST-END-14's note cites the fact-check file:lines. §T9.5 item 3 fills (`<fp>`, `<path>`, `<j>`; `<pub>`, `<net>`, `<mr1 strings>` gone) and its wrapped-command sentence removed; row `ms_w1t_success_record_seat` (four steps; no `mr verify` or `KEY` on screen); §T18, §T19.3 item 10, "Decided in the walk fold" paragraph, §T21 (Coldcard behaviour and `/proc/swaps` format not checked by the gate); FOLLOWUPS `w1t-walk-mr-checklist-signer-first` no longer waits on STOP-T5. Card shape checked: W1T cards are `wsh(sortedmulti(...))` only (§T12.6), so no STOP on non-sortedmulti.
- **Decided in this fold, for the reviewer (not STOPs by the brief's test):** "from mr-gui" in step (3) (mr-gui is the only registrar in v1: rw `SPEC_ui_refugium_wallet.md` §4.3, Coldcard only, by USB, microSD or Virtual Disk file; ST-END-10 already sends her to mr-gui); "Coldcard" in steps (1)-(4) and ST-END-15 while ST-END-13 (Brian's Q10 text) keeps "signer"; refusal examples elided with `…` where the fill's rendering is UNVERIFIED (Edge's `<XFP>` is the device's own fingerprint, so it cannot be filled with `<fp>`); "(in either case)" after `<fp>` (the main screen's letter case is not in the fact-check); the probe's treatment of a failed I3 write and of an empty `/proc/swaps` (both conservative: ST-W-01b).
- **New STOP-T6 (Important, open; in §T20).** STOP-T4's ruling still shows ST-W-01b ("this program writes them to no file") when swap is active and a plates file was written, and STOP-T1's when the lock failed; in every case where I3 was written that clause is untrue. The ruling did not reword it. Options in §T20: (A) accept, (B) a third text naming the plates file, (C) reword ST-W-01b.
- **New STOP-T7 (Important, open; in §T20).** ST-CL-02 (after a Skip) sends a passphrased seed's seat to its holder's signer key record, and §T19.3 item 6 has mr-gui carry `mr create`'s `--keys` lines for it; on mr-gui's cards that run ends `only filled` as STOP-T5's finding states (read in the spec, not run). Ruling (E) covers the record/mk1 seat on the success screen only; whether this route changes too is unruled.

Gate: `spec-gate-w1t: 120 texts, 90 rows, 18 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`; `trace-quote-check.py`: 0 new, 0 stale.

Critical: 0 · Important: 2 (STOP-T6, STOP-T7, open) · Minor: 0 · Nit: 0

## Fold T6/T7/BYO (Claude Opus 5.5, claude-opus-5-5; 2026-11-18; spec commit 52e5333ea)

Brief: coordinator `briefs/fold-w1t-t6-t7-byo.md`. Start head 49774398f = origin/design/w1t-tui-spec (checked, clean).
Rulings: coordinator `status/w1t-wording-walk.md` from "Ruling 2026-11-18 (Brian, typed): bring-your-own-seed warning".
Designs: coordinator `agent-reports/architect-plates-encryption-r2.md` (r2), `architect-plates-encryption.md` (r1, where
r2 keeps it), `architect-byo-seed-warning.md` (Deliverable 2 only).

Machine checks run: r2's values recomputed by an independent Python script (stdlib + `cryptography` AESGCM, BIP-39
list SHA-256 2f5eed53…dbda): B(`key C`) and B(`plates`); the 6- and 12-word passwords and check positions (1, 5), (4, 11);
the 66 coins, 33 rolls, 27 and 53 hashed digits and their words; `<about>` and `m` for N = 66 … 132 (and 142/151, 92/98
for the base's N); the 241-byte 100k container (byte-equal to r2's hex), the 600k SHA-256 `79c4fd37…506d` and bytes 12-15
`000927c0`, the 290-byte R vector SHA-256 `2d78a174…9168`: all equal r2. Every new §T15.1 text checked to be r2's / r1's /
BYO's text verbatim (ST-START-12 plus the one addendum sentence), and each rewritten base text to be the base text with
only the stated substitution. BYO rows' line numbers read from plan.rs (block refusals at the block's first line, seat
refusals at the seat line) and plan-c-rec.txt (lines 11-13).

- **STOP-T6 (plates r2), folded.** §T5.1 row `Plates password` (iff a usable RAM folder and a `Plate …` row). §T9.2 the
  row's steps 1-7 (count 6-12, Enter = 6; source 0-4, Enter = 0; N = 11n-bit draw, no checksum; words on a secret
  screen; two-word check at hash-fixed positions, wrong -> words again, same positions; seal key PBKDF2 600,000 with a
  16-byte salt; going back -> ST-PW-10 then the same words), fresh iv per I3 write, iv/salt failure = E-SIT-21 path, RNG
  seam. §T7.1 re-entry rules. §T9.3/§T10.3/§T18 item 8: ST-W-01c when ST-W-01 is not and a plates file was written;
  ST-W-01b now only when memory is unlocked and no plates file. §T12.2-§T12.3 practice values from B(`plates`). §T14 line
  mode. §T15.1: ST-PW-01 … ST-PW-11, ST-W-01c, ST-PL-01 (form (b)), ST-D-01, ST-D-09 … ST-D-12 (fills `<about>`, `<m>`,
  `<N>`), label `Plates password`. §T16: 16 new rows (r2 rows 1-16), `ms_w1t_wait_text_lock`/`_swap` changed (r1 rows 10,
  11: legs 7-8, ST-W-01c), `ms_w1t_layout_80x24` and `ms_w1t_step_marks` gain the row; "the plates answers" defined
  (Enter, `3`, the 66 plates flips, empty, Enter, `huge holiday`, TUI Enter). §T17 tests that change. §T18 item 19
  (19a/19b/19c). §T19.6 the erratum (file bytes, reader, re-implement decision, 600,000, the N-bit draws, base §6/§11.2
  notes, unchanged texts, W6). §T20 STOP-T6 ruled. §T21. FOLLOWUPS `w1t-stop-t6-plates-sealed` (owed-to-build),
  `w6-plates-device-path` and `w6-plates-title-device` (STOP-R2-3, citing the pending
  `agent-reports/architect-sysw-payload-titles.md`).
- **STOP-T7, folded.** ST-CL-02's parenthesis: the holder loads the seed with its passphrase on their Coldcard, checks the
  main-screen fingerprint, then, from mr-gui, registers the wallet with Skip Checks off. §T19.3 item 6 rewritten to item
  10's signer route; the `--keys` run (guard.rs `passphrase_seed_lines`) is no longer carried. Row
  `ms_w1t_skip_passphrased` expects the new words and no `key record`/`--keys`. §T20 STOP-T7 ruled.
- **BYO (mr-sitting deliverable) + addendum, folded.** §T19.7 I1 `record-seed` blocks (grammar, rules, `Plan.records`,
  ST-FILE-08's plan form, fixture plan-c-rec.txt). §T9.1 ST-START-12 after ST-START-06's names, before its ST-UI-01;
  line mode same (base §3.3 step 8). ST-START-12 = BYO's text with the addendum as its third sentence: "Filling a seat
  from a key record is less well tested and is not recommended." §T12.6 practice shapes gain `record-seed extra<j>`
  blocks. §T18 item 20 (20a codec, 20b sitting). 7 rows, renamed `ms_w1t_start_*` / `ms_w1t_plan_record_seed_*` (the gate
  requires the `ms_w1t_` prefix). The W2 (mr-gui) warning and its addendum are not in this fold (rw#137 item 21): its
  owner adds the same sentence to W2-K-03.
- **Decided in this fold, for the reviewer** (listed in §T20's new paragraph): check tokens in the order asked; re-entry
  before ST-PW-09 shows the same words; P kept until the KDF runs after a failed salt draw (r2 dropped P before the KDF its
  retry needs); seam rows run in process, binary rows answer with coins; ST-D rewrites restated in §T15.1; the addendum's
  words and place; BYO row renames; ST-END-14 step (3) left as is (STOP-B1 gates "Made elsewhere" on step 9, so it is true
  at release; BYO M-1's naming of step 9 is for the wording walk).

### Lesson 178: every text, row and route resting on a fact these rulings change

Greps (spec, FOLLOWUPS, design/, toolkit-facing texts): `plates file`, `refugium-plates`, `I3`, `engraving machine`,
`no file`, `ST-W-01`, `--keys`, `key record`, `2,000,000`, `typed password`, `P1`, `P2`, `22 draws`, `252 coin`, `98`.
- ST-W-01 (spec §T15.1, §T9.3): unchanged; still true (locked and no swap, or no plates file).
- ST-W-01b (§T15.1, §T9.3, §T10.3, rows): its clause was untrue whenever I3 was written -> ST-W-01c takes those cases;
  ST-W-01b's condition narrowed; rows `ms_w1t_wait_text_lock`, `_swap` changed.
- ST-PL-01 (base text, "An engraving machine can read…"): rewritten (form (b)); its test constants in §T17.
- ST-RAM-01, ST-PL-01b, ST-HARD-02, ST-HARD-03, ST-START-01, ST-Q-01, ST-Q-02, ST-END-02/03/04 (say only wiped/deleted/
  written of the plates file): unchanged, listed in §T19.6.
- ST-G-E15 (glossary `plates-file`: "a copy of the plate being made … kept only in RAM"): unchanged, true of the sealed
  copy (listed in §T19.6).
- ST-D-01/09/10/11/12, TOSS_RULE, pills refusals (fixed 22/98/252): generalised to `<n>`/`<m>`/`<N>`; seed uses unchanged.
- ST-CL-02 and §T19.3 item 6 (`--keys` route): rewritten (STOP-T7).
- §T10.1 `record` lines "a valid `--keys` value", §T12.6 card minting `--keys`, rows minting test cards with `--keys`:
  format/test plumbing, not the proof route; unchanged.
- §T20 STOP-T4/T5 history ("ST-W-01b … untrue", "`mr verify --keys`"): history, kept; STOP-T6/T7 now record the rulings.
- `mr create`'s own checklist (`guard.rs` `passphrase_seed_lines`, `--keys THEIR_DEVICE_RECORD` for mr's cards): outside
  W1T and STOP-T7's ruling (which is about mr-gui's list); mr-gui no longer carries those lines (item 6). Not changed.
- ST-END-14 (3) "from mr-gui, register": true under STOP-B1's gate; unchanged (see above).
- Base tests and TRACE rows reading I3 or ST-PL-01 (`ms_payload_one_block`, `ms_sit_engrave_no_resends`,
  `ms_sit_brought_12_yes`, `ms_sit_brought_plate_choice`, `ms_sit_root_fp_screen_only`, `ms_walk_root_plate_screen`, the
  ST-PL-01 constants): listed in §T17 with their change; `design/TRACE_mr_sitting.md`'s `ms_payload_one_block` row
  changes with the build (§T18 item 14).
- `ms_plan_block_rules` (ST-FILE-08 plan form, twice): §T17. Hand-back-form tests unchanged.
- `design/DESIGN_refugium_os.md` §2.13 (I3 as plain `refugium-plates 1` with `label` lines): already superseded by base
  §6 before this fold (its grammar differs: `label`, several blocks); the spec is normative; not edited.
- `design/PLAN_w1_sitting.md` and its coverage TSV (W1's I3 plain): the built W1 plan, historical; not edited.
- `design/SPEC_ERRATA_mr_v0_1.md` L15703 ("mr-sitting writes these titles into the plates file"): still true (R1).
- `2,000,000`, `typed password`, P1, P2: no hit in the spec outside §T19.6's ruling history (P1/P2 moot).
- Practice footers (§T12.5, ST-PF-*) for the new row's screens: no true existing text and none decided -> **STOP-T8**.

### STOPs
- **STOP-T8 (Important, open; in §T20).** §T12.5 needs one ST-PF footer per screen; the `Plates password` screens are no
  seed's, and ST-PF-21 ("Nothing is filled in"), ST-PF-11 ("engrave or keep none of them") and ST-PF-02/03 (a seed's
  random bits) are each untrue there. Options: (A) new ST-PF texts and a `<case tags>` phrase; (B) ST-PF-21 reworded;
  (C) one new text for the whole row. Until ruled, only that footer waits (§T18 item 19b).

Gate: before (49774398f) `spec-gate-w1t: 120 texts, 90 rows, 18 build items, 7 practice cases, 51/51 required tags; 0
miss(es)`; after (52e5333ea) `spec-gate-w1t: 140 texts, 113 rows, 20 build items, 7 practice cases, 51/51 required tags;
0 miss(es)`; `trace-quote-check.py`: 0 new, 0 stale.

Critical: 0 · Important: 1 (STOP-T8, open) · Minor: 0 · Nit: 0

## Fold T8/digest (Claude Opus 5.5, claude-opus-5-5; 2026-11-18; spec commit 83873e602)

Brief: coordinator `briefs/fold-w1t-t8-digest.md`. Start head 9d4e9a345 = origin/design/w1t-tui-spec (checked, clean).
Rulings: coordinator `status/w1t-wording-walk.md` from "SeedHammer plate titles Q1-Q4" to the end (Q1-Q4; STOP-T8 = A).
Design: coordinator `agent-reports/architect-sysw-payload-titles.md` §3 (:127-145), probe 6 (:64-70), option A item 6
(:174-176), and its Q3 options (b) text. Lessons 164 and 178 applied (below).

### Items

- **STOP-T8 (option A), folded.** §T15.1 gains ST-PF-22 (count, ST-PW-01), ST-PF-23 (source, ST-PW-03/04), ST-PF-24 (a
  hand source's draws; fills `<what>`/`<does>`: coins `<N> coin flips`, either dice `<k> dice rolls`, pills `<n> pill
  words`), ST-PF-25 (the words, ST-PW-06, also after ST-PW-08), ST-PF-26 (the check, ST-PW-07/08/09), ST-PF-27
  (ST-PW-10's screen). Each in §T12.5's three parts. Each true of its screen: ST-PF-25 says the holder keeps the paper
  until the session ends (ST-PW-06), not "engrave"; ST-PF-24 names no coin flips for pills (the password's pill draw has
  none). ST-PF-21's mapping cell now excludes the row's screens; §T12.5 gives the row's `<case tags>`;
  `ms_w1t_practice_footer_texts` gains the four screens `full-1` reaches; new row `ms_w1t_practice_plates_footers` (a
  `one-seed` practice run that changes the source to coins and goes back, so ST-PF-24 and ST-PF-27 are reached); §T18
  item 19b now builds the footers; §T20 heading and entry say ruled.
- **Titles Q3 digest line, folded.** ST-PL-21 `Payload Digest for the engraving machine: <DIGEST>` (the ruling's words).
  §T9.2: directly after ST-PL-01 after each successful I3 write, never with ST-PL-01b, again after each re-write
  (ST-PL-02 `n`, ST-PL-09 `e`), the same digest every time (R1 only); TUI wraps by §T3.3 item 5 (80 columns: `Payload
  Digest for the engraving machine: 910e 0c53` / `eca4 876b 816d b27f 09ed bb59`); line mode on stderr after ST-PL-01
  (§T14); practice too. §T19.8 (new, after §T19.7; §T19.4 is the other library-only change): mr-codec
  `sitting::sealed::public_data_hash`, `format_hash`, `plate_digest`, a port of me 8829885
  `crates/me-cli/src/sysw/pubhash.rs` L16-45 (read at that commit). §T18 item 21 (21a codec, 21b sitting, 21c manual).
  Rows `ms_w1t_plates_digest_vectors`, `ms_w1t_plates_digest_line`, `ms_w1t_line_plates_digest`; changed
  `ms_w1t_plates_rng_fail` (no ST-PL-21 on a failed write). §T17: no existing test changes (read below). FOLLOWUPS
  `w1t-q3-plates-digest-line` (owed-to-build, closed by item 21's GREEN).
- **Titles Q1/Q3 W6 dependency, folded.** §T19.6's W6 paragraph records option A, Q1, Q2 (provisional, Brian's words)
  and says every W1T text, row or note about the title a machine cuts from the plates file holds only with W6 firmware;
  on today's firmware the machine cuts `ENTR`. ST-PL-01's note cell says the same. The digest-screen clause now says the
  screen is today's firmware's and only its Refugium text (Q4) is W6's. Q2/Q4: no W1T text contradicts them.
- **Also fixed:** §T12.2 item 3 said "ST-PF-10 says not to engrave them"; ST-PF-10 is the `hot ?` footer, the words
  screens' is ST-PF-11 (a slip from an earlier fold, Minor, fixed).

### Author choices (for the reviewer)

1. ST-PF-22 … ST-PF-27's words (the ruling gives them to the author).
2. `<case tags>` = `plates password` alone on all six screens: no seed kind phrase (none is true) and no answer phrase
   (the row's answers are the same in every case).
3. ST-PF-24 is its own text, not ST-PF-03 with new fills: ST-PF-03's pills fill names coin flips, and an equal text
   would fail gate check 3.
4. ST-PF-25's parenthesis "(the published one, unless this run's draws were changed)", so it stays true in a changed run
   (ST-PF-11 has no such clause; not changed here).
5. ST-PF-26 covers ST-PW-08 and ST-PW-09 too (they show on the check screen).
6. The id ST-PL-21 (next free ST-PL id).
7. ST-PL-21's place: directly after ST-PL-01. Read from the ruling ("after the plates file is written") and option (b)
   ("a separate line shown only after the plates file is written"); ST-PL-01 is the line that announces that write.
8. §T19.8's API adds `plate_digest(&Payload)` so mr-sitting builds no R1 of its own; SHA-256 via
   `bitcoin::hashes::sha256` (mr-codec has sha2 only as a dev-dependency).
9. ST-PL-01's printed text unchanged. The plates file reaches a machine only through W6 firmware, which must also load it
   (§T19.6). So "engrave them on steel, under the title" is true with W6 firmware and, engraved by hand, without it.
   The W6 condition goes in the spec note, not the holder text.
10. §T19.8 numbered after §T19.7 rather than renumbering §T19.5-§T19.7.

### Vectors, recomputed (independent Python, stdlib hashlib; not digest.py)

Script `pubdigest.py` (scratch): `sha256(b"MNEMSYSW/pub/v1" + b"\x00" + bytes([sealed, len(records)]) +
"\n".join(records).encode()).digest()[:16]`, grouped 4 hex.

```
$ python3 -I pubdigest.py file K.hex          # K = the 241-byte hex of row ms_w1t_plates_sealed_vectors
R1 H = 'refugium-plates 1\nnetwork signet\n\nplate key C\ntitle SEED C\n' sealed True
910e 0c53 eca4 876b 816d b27f 09ed bb59
$ python3 -I pubdigest.py file R.hex          # R = the architect's V32 hex (zz_title_probe_test.go TestZZRootRule)
R1 H = 'refugium-plates 1\nnetwork signet\n\nplate root 1\ntitle KEEP; DO NOT LOAD\n' sealed True
691d 5326 cf64 9e86 73f1 1264 7758 c879
$ python3 -I pubdigest.py H 'refugium-plates 1\nnetwork signet\n\nplate key C\ntitle SEED C\n'
910e 0c53 eca4 876b 816d b27f 09ed bb59
$ python3 -I pubdigest.py H 'refugium-plates 1\nnetwork signet\n\nplate root 1\ntitle KEEP; DO NOT LOAD\n'
691d 5326 cf64 9e86 73f1 1264 7758 c879
$ sysw_pack.py 600000 07×16 09×12 PW6 <K's R1> M16 > k600.hex; sha256 of its bytes; pubdigest.py file k600.hex
79c4fd3721e949b6d463b96ccb9c853f61984e2b6892d5d44b55c2ad289e506d   (= the spec's 600k SHA-256)
910e 0c53 eca4 876b 816d b27f 09ed bb59
K unsealed (sealed byte 0): 4481 2205 3e4d d163 dbaa bcec ad90 8b5c
```

Also: K.hex is 241 bytes (rebuilt at 100,000 by `sysw_pack.py`, byte-equal); R.hex is 290 bytes with SHA-256
`2d78a174…9168` (= the spec's R). `textwrap.wrap(ST-PL-21 with K's digest, 53)` = the two lines in row
`ms_w1t_plates_digest_line`. ST-PF-22 … ST-PF-27 with their longest fills (`132 coin flips`, positions 11 and 12) are at
most 219 characters, 3 rows at 80 columns (`footers2.py`, read from the spec).

### Lesson 178: every text, row and route resting on these facts

Greps of the spec (`plates file` 48 lines, `ST-PF-` 44, `any other screen` 1, `title` 24, `engrav` 21, `digest` 30,
`ST-PL-01` 31), FOLLOWUPS (`digest`), base tests (`ST_PL_01`, `make plate`) and the toolkit manual (no mr-sitting page
yet). Hits and dispositions:
- Plates file write: ST-PL-01 (ST-PL-21 after it; note gains W6), ST-PL-01b (no ST-PL-21; unchanged), ST-W-01c,
  ST-W-01/01b conditions, ST-G-E15, ST-END-02/03/04, ST-Q-01/02, ST-HARD-02/03, ST-RAM-01: none says what follows the
  write on the plate screen. Unchanged. Rows: `ms_w1t_plates_rng_fail` changed; `ms_w1t_plates_file_sealed` and
  `ms_w1t_line_plates_password` stop before or do not list what follows ST-PL-01. Unchanged.
- Base tests matching ST-PL-01 (`sit_core.rs` :223 :631 :777 :912-918, `walk.rs` `ms_walk_root_plate_screen`, `tui.rs`
  :92 :326-359 :470, `start.rs` :362, `sit_roots.rs` :114-118 :285 :435, `sit_hot.rs` :231 :271): order or presence only
  (`in_order`, `pos`, forward scan, `has`). None changes (§T17).
- Title on steel: ST-PL-01 (note: W6 only); §T19.6 W6 paragraph (rewritten); STOP-T6 entry's STOP-R2-3 ("a device
  change, as a follow-up": consistent, unchanged); ST-G-E14 ("engraved on steel under the plate's title") and ST-G-E04
  ("its plate, titled KEEP; DO NOT LOAD") define a plate however it is made, promise no machine behaviour, and are
  unchanged. Base ST-PL-01b and ST-V-02 are base texts, outside the ruling's "W1T texts". They do not rest on W6:
  option A covers only the payload route (Titles option A item 3), so a machine fed a typed ms1 cuts the id with or
  without W6. Unchanged; noted as a Minor for the coordinator below.
- Practice footer table: §T12.2 item 3 (id slip fixed), §T12.5, §T3.3 item 6 (5-row limit: new footers 3 rows), §T1 R11,
  ST-PF-19's "ST-PF-21 in its place" (changed runs, `Wallet check` only: unaffected), `ms_w1t_practice_footer_texts`
  (changed). No other row lists ST-PF ids.
- ST-PF-21's "any other screen": now excludes the row's six screens. ST-PW-11's screen is the source screen
  (ST-PF-23), and it cannot occur in practice (source 0 reads B(`plates`)).
- Digest/device screen: FOLLOWUPS `w6-plates-device-path` ("mr prints that digest, or the holder skips the screen") is
  append-only. The new `w1t-q3-plates-digest-line` records the answer.

### Lesson 164: gate artefacts the new rows need

§T16 rows (4 new, 2 changed; gate check 6 passes); §T18 item 21 (check 5: 1-21); §T15.1 ids (check 1-3: 147 texts);
FOLLOWUPS owed-to-build line; `design/TRACE_mr_sitting.md` takes §T16's rows at build (item 14, unchanged); none is a
printed-command row (`scripts/trace-runs-rows.txt` / allowlist untouched); no count is pinned outside the gate's own
summary; no new files.

### Findings

- Minor (coordinator): base ST-PL-01b ("engrave them on steel, from this screen, under the title") and ST-V-02 ("its
  title must read") ask for a title that a SeedHammer fed a typed ms1 does not cut, even with W6 (Titles option A item
  3). This existed before these rulings and is not a W1T text, so it is not a STOP here. Its fix (if any) is undecided.
- Nit (coordinator): FOLLOWUPS `w6-plates-title-device` still calls the deep dive "(pending)". It is append-only; the
  ruled option A could be recorded in an addendum line.
- Minor, fixed: §T12.2 item 3's ST-PF-10 -> ST-PF-11.

STOPs: none.

Gate: before (9d4e9a345) `spec-gate-w1t: 140 texts, 113 rows, 20 build items, 7 practice cases, 51/51 required tags; 0
miss(es)`; after (83873e602) `spec-gate-w1t: 147 texts, 117 rows, 21 build items, 7 practice cases, 51/51 required tags;
0 miss(es)`; `trace-quote-check.py`: 0 new, 0 stale.

Critical: 0 · Important: 0 · Minor: 2 (1 fixed) · Nit: 1
