**⚠** r2: 0C/1I/2M/0N

# Review r2: W-14 stage 3 spec, fold 7701fd76 (reviewer: Sonnet 5.5)

Scope: `git diff 27132881..7701fd76`. Mr at e329ab29 built in /scratch/cache/rev-w14s3-r1-target. Fold author: Opus architect appendix, script-applied by the controller; all four findings below that touch fold text are tagged [fold 7701fd76]. Previous round's fix commit produced 1I/1M of this round's 1I/2M/0N (the third, M-2, is the fold's too; see tags).

## Run
- Gate default: rc 0, "mode today: 21 rows run, 4 NOT RUN (build-owed), 0 not as expected" (log /scratch/cache/rev-w14s3-r2-gate.log). `--self-test`: 2 of 2 caught.
- I-1 substitution bites: planted `stderr-lacks-part: R1B` in a spec copy -> FAIL on w14s3_gate_restore_line, B's words printed. Child words print on stderr only, so `stdout-lacks-part: R1D` is vacuous but harmless (planted `stdout-lacks-part: R1B` passes, as expected).
- I-4 row `w14s3_gate_create_no_seat_remedy` runs, exit 0. Remedy followed literally: one-root (drop `--root -` and `--root-first-card`): exit 0, run. Two-root: one `--root -` left, `--root-first-card` stays valid (clap `requires = "root"`, create.rs:104). `--supersedes`: `--root-letters` describes the old roots and needs only `later_card` (create.rs:110), so it stays valid after the drop; not run (no later-card fixture, declared).
- I-3 tail cases: keyless seat, plate-named, role lists it -> root tail; cosigner/executor lists it, or no role, or a `--seeds` seed has the letter -> "`mr` never generates a seed"; two plates name it -> lower number (master `find` order, create.rs:2185). All decided, advice correct.
- AT80 cases: @p root-made -> passes; @p keyless and plate-named -> falls to the has-no-key refusal with its tail; @p keyless, not plate-named -> AT80 text; @p keyed non-child -> AT80 text (architect-ruled, refusal order differs from master's T20; still a refusal whose remedy leads to T20; not a defect).
- Reader sweep: every `.lists(`/`.letters()`/`.child(`/`.children`/`kit_root` site in rootrun.rs, create.rs, kits.rs at e329ab29 is in item 9's three sets, except the contradiction in I-1. `signer_check`'s `fact` scan over `r.children` (rootrun.rs:537) now sees 15 children: its text ("seat @i's key is root n's child C's ...") is true for any letter, so no defect.

## Findings

### I-1 [fold 7701fd76] 11.8 still says `signer_check`'s seat list reads the root-made map, then says it is the expected seats

- Location: `design/SPEC_w14_stage3_root.md:858-863` (section 11 item 8): "`seat_children`, `root_made`, `signer_check`'s seat list and `prints_words` read the map, not `RootRun::lists`/`letters`" (pre-fold clause), followed by the fold's added sentence "`signer_check`'s seat list is the expected seats."
- Failure: the same reader is given two decided sets in one item. "The map" is the root-made seats (4.3 item 4: key IS the child), "expected seats" is plate-named keyed seats (section 2). T20c/T20r exist to catch a plate-named seat whose key is NOT the child; a signer_check list built from the map contains only matching seats, so T20 never fires (rows/tests fj2 T20 turn red or, worse, a literal implementer ships both readings). 4.3 item 9 and item 5 say expected; only 11.8's first clause says map. Fails closed (tests red), but it is the exact "one decided set per reader" the fold was meant to deliver.
- Fix (edit the pre-fold clause; no command): in 11.8 replace "`seat_children`, `root_made`,
  `signer_check`'s seat list and `prints_words` read the map" with "`seat_children`, `root_made` and `prints_words` read the map". Keep the sentence "`signer_check`'s seat list is the expected seats."

## Minors
- M-1 [fold 7701fd76] The I-4 remedy (11.19, no-seat remedy) does not say that on a two-root run, dropping root 1's `--root -` renumbers the kept root to "root 1" (prompt, plate label, notes), so the holder types the kept root at "root 1". Wrong seat binding is impossible (keys decide), but the notes number differs from the paper the holder calls root 2. Likelihood: no-seat refusal on root 1 of two. Filing text: add "(the remaining root is then root 1)".
- M-2 [fold 7701fd76] The same remedy, followed literally, still exits 2 when the run also gave `--root-label-set-id` (rootrun.rs:140-144 "`--root-label-set-id` labels a root plate: give it with `--root -`"). It states why, so the holder recovers in one retry. Likelihood: no-seat refusal with that optional flag on a one-root run. Filing text: add "and `--root-label-set-id`" to the parenthesis.

C / I / M / N: 0 / 1 / 2 / 0
