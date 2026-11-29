architect w14s3-spec-r1-fold: 4 answered; 0 prior rulings changed

Sources: mnemonic-refugium `spec/w14-stage3` at `7d3f57bb` (spec `design/SPEC_w14_stage3_root.md`, review `design/agent-reports/review-w14s3-spec-r1.md` I-1..I-4); binding: `design/agent-reports/architect-w14s3-spec-stops.md`, coordinator `agent-reports/architect-w14-stage3-mustdecides.md` (Q1 L14-16), `agent-reports/walk-w14-stage3.md`, memory `defer-participant-changes`, `w14-staged`, `minimize-user-work`. Code cites are at `e329ab29` (the spec's base), read with `git show e329ab29:<file>`. Only I-1..I-4 were looked at; Minors and Nits are not mine.

## I-2. Which master mask readers become root-made (design question)
**Answer: three sets, every reader named. All 15 children: the seat→root map and T10's AT25 test. The plate's named letters: the mask warnings, the expected seats (T20), the has-no-key tail's condition, the no-seat and index lines' "its plate names". Root-made: every other reader, `join_seed_set`, `kit_root`/`KitRoot` (plus a new named-letters field), the one-root line, the hot-child plate, `plate_lines`, `prints_words`, T8. AT80's deferred check reads root-made too. It stays where master runs it and gets one keyless exception.** The reviewer's fix text is amended in three places. (1) AT80: the reviewer says it "keeps reading the plate … (it runs before key matching)". That is wrong. The seat→root map needs only the keys and the 15 children (4.3 items 3-4), so it can be built before AT80's slot (`create.rs` L2167-2176, right after the mask checks). Reading the plate falsely refuses a G1 hot parent (the reviewer's M-1). It also lets a plate-named `<P'>` seat with an independent key, excluded from T20 by (a)/(b), pass AT80 with no source for the hot child. Root-made reading refuses exactly when no source exists. The one exception keeps master's one-step remedy: a keyless `@<p>` at a plate-named letter falls through to the has-no-key refusal and its root tail (`create.rs` L2183-2196), which tells the holder how to get the key. That keeps holder steps lowest (`minimize-user-work`). (2) "T5/AT25's `made_by` (`rootrun.rs` L206-210)" is T10's `made_by` (`fn t10` L198, closure L206-209). T5 (L300-345) reads the root itself, not its children. Keeping all 15 there is right: a root's child on another card at any letter is reuse. (3) The fix names `RootRun::children` but not `RootRun::child`. That reader feeds `plate_lines` (L883, "find_map(|r| r.child(s.letter))") and `prints_words` (L917). With 15 children and no restriction, an heir's independent `--seeds` seed at a letter no plate names would get the root child's "engrave this ms1 string" line: a wrong plate. Its heir kit would also get the day-0 words-printed check. Master never reaches this, because children exist only at mask letters and a mask-letter `--seeds` seed that is not the child is refused (L461-477). Under stage 3 it is a C-class wrong result if left implicit, so item 9 names both readers. Everything else in the reviewer's split is confirmed against the code. `join_seed_set` (L627-640) joins every child. `unnamed_seed_check` runs after it (`create.rs` L2556 > L2210) and refuses a seed that fills no seat and whose letter no role names (L1481-1497). So all-15 joining falsely refuses every root run, and plate-named joining refuses ROOT3's E (row `w14s3_gate_create_t11m_warning`). `KitRoot` (`kits.rs` L698-704) has only `n` and `letters`, so the index line's "its plate names letters <list>" needs a new field. The one-root line (L836-844) tests creator letters with `r.lists`, and the hot-child plate (L890) uses `r.lists(*parent)`. Binding fit: Q1 (mustdecides L15-16): "a seat whose key is root n's child at the seat's letter is root-made", and it "counts in `root_made` (… W-REGROW …; T8 letters; the index line; AT26)". Section 2's "The root-made seats feed `root_made` (…)" says the same. No prior ruling changes. Fold: Edits 5, 6.

## I-1. `w14s3_gate_restore_line` cannot pass `--built`
**Answer: the reviewer's fix holds, with one addition.** The fix lets a check name a child fixture (`R1D`), which the gate replaces by that child's words, and it replaces spec L541 `stdout-lacks-part: letter D` by `today-stdout-lacks-part: letter D` and `stderr-lacks-part: R1D`. I add `stdout-lacks-part: R1D`, because the row pins "D's words are not printed" on either stream. `R1D` is a gate fixture (`make_children("R1", "ROOT1", "B,D")`, gate L229), and child words print on stderr (`words_lines(err)`, gate L161-162). Fold: Edits 1-3.

## I-3. The has-no-key root tail can never print
**Answer: the reviewer's fix is right, reworded only so it reads as one sentence.** The refusal fires only for a seat with no key (`create.rs` L2183-2196), and section 2's expected seat is "keyed", so the literal tail is always "`mr` never generates a seed". The new condition is the expected-seat test without "keyed". Exclusions (a)-(c) stay: (a) keeps the tail from offering a co-signer a root child that G5 would then refuse. Two plates: the lower-numbered root, which is master's `find` in command-line order (L2185) and STOP 10's rule. Fold: Edit 4.

## I-4. The no-seat remedy, followed literally on a one-root run, exits 2
**Answer: the reviewer's fix is right. The remedy is pinned by a gate row, not a NOT RUN reason.** "(and, if no `--root -` is left, without `--root-first-card`)" is correct on a two-root run too: one `--root -` remains, and `--root-first-card` stays valid. I add "which needs one" so the holder knows why. The new row `w14s3_gate_create_no_seat_remedy` runs `w14s3_gate_create_no_seat`'s command with both flags dropped, `exit: 0`. §10 lists it and drops the wrong NOT RUN reason. Not run: the same remedy on a `--supersedes` new-root run, because no later-card fixture exists (Fold J held, gate header L39-44). Fold: Edits 7-10.

## Appendix results (run by me)
Copy: `design/agent-reports/arch-w14s3-r1-final/` (`git archive 7d3f57bb` of the spec and `scripts/w14s3-spec-gate.sh`, Appendix A applied). Gate env: `MR=target/debug/mr` ("mr 0.1.0-alpha.1 (e329ab29)"), `SCRATCH=/scratch/cache/arch-w14s3-r1-gate-scratch`, `SPEC=` the copy's spec, script = the copy's gate (it carries Edits 1-2). Logs are in `/scratch/cache/arch-w14s3-r1-gate/`.
- `apply-architect-appendix.py --dry-run`: rc 0, "10 edits would apply, 0 prose". Real apply: rc 0, "10 edits applied". Diff vs `7d3f57bb`: spec +65/-6, gate +4/-0.
- Gate, default mode: rc 0. "cites: 88 resolved-or-checked, 67 quoted, 0 bad"; "printed commands: 7 listed; 0 bad"; "mode today: 21 rows run, 4 NOT RUN (build-owed), 0 not as expected". "ok w14s3_gate_restore_line (exit 0; 1 build-owed checks absent today)" and "ok w14s3_gate_create_no_seat_remedy (exit 0; 0 build-owed checks absent today)".
- Gate, `--self-test`: rc 0, "self-test: 2 of 2 plants caught".
- Plant A (I-1's substitution bites): `stderr-lacks-part: R1D` changed to `R1B` in the copy. rc 1, "FAIL w14s3_gate_restore_line", the check printed with B's words substituted.
- Plant B (I-4's claim, run): the remedy row with `--root-first-card` kept and `--root -` dropped. rc 1, "w14s3_gate_create_no_seat_remedy: exit: 0 (got 2)" and "stderr-lacks-part: required arguments" fails (clap's message). The printed remedy without the amendment exits 2, and with it exits 0.
- Re-apply of the final report to a fresh archive (`/scratch/cache/arch-w14s3-r1-recheck`): "10 edits applied", `diff -rq` against `arch-w14s3-r1-final/` reports nothing.
- Not run: `--built` (needs the stage-3 build); the remedy on a `--supersedes` new-root run (no later-card fixture).

## Essential files
- `design/agent-reports/arch-w14s3-r1-final/design/SPEC_w14_stage3_root.md`: section 2 L93-124, 3.3 L180-226, 4.3 L336-402, §9 rows `w14s3_gate_restore_line` and `w14s3_gate_create_no_seat*`, §10, §11 items 8 and 19.
- `crates/mr-codec/src/app/create/rootrun.rs@e329ab29` L198-209, L445-477, L601-640, L684-695, L760-768, L834-850, L873-918, L945-956.
- `crates/mr-codec/src/app/create.rs@e329ab29` L1481-1497, L2159-2212, L2556, L4483-4486; `crates/mr-codec/src/kits.rs@e329ab29` L698-704, L2314-2318.
- `crates/mr-codec/src/app/create/chainrun.rs@e329ab29` L1482-1494 (`defer_at80`).

## Appendix A: ordered edits

### Edit 1: scripts/w14s3-spec-gate.sh
~~~~text
        if pre and pre != phase and not (phase == "today" and pre == "built"):
            continue
        if k == "exit":
~~~~
~~~~text
        if pre and pre != phase and not (phase == "today" and pre == "built"):
            continue
        if k != "exit":
            v = re.sub(r"\b(R\d[B-P])\b", lambda m: FX.get(m.group(1), m.group(1)), v)
        if k == "exit":
~~~~

### Edit 2: scripts/w14s3-spec-gate.sh
~~~~text
#      `today-` holds only in the default mode, `built-` only with --built.
~~~~
~~~~text
#      `today-` holds only in the default mode, `built-` only with --built.
#      A check's text may name a child fixture (`R1D`); it is replaced by
#      that child's words.
~~~~

### Edit 3: design/SPEC_w14_stage3_root.md
~~~~text
built-stdout-has: seat @1 letter D: child of this root at index 274132: matches
stdout-lacks-part: letter D
~~~~
~~~~text
built-stdout-has: seat @1 letter D: child of this root at index 274132: matches
today-stdout-lacks-part: letter D
stdout-lacks-part: R1D
stderr-lacks-part: R1D
~~~~

### Edit 4: design/SPEC_w14_stage3_root.md
~~~~text
  condition "a seat whose letter is in a mask" reads "an expected seat of
  a root" (section 2).
~~~~
~~~~text
  condition "a seat whose letter is in a mask" reads "a non-hot seat whose
  letter root n's plate names, unless (a), (b) or (c) of section 2
  excludes it": the expected-seat test without "keyed", since the seat has
  no key yet. When two plates name the letter, the tail names the
  lower-numbered root.
~~~~

### Edit 5: design/SPEC_w14_stage3_root.md
~~~~text
   W-REGROW, the seats lines, AT26, the T8, rehearsal and restore lines,
   AT28, the index line).
~~~~
~~~~text
   W-REGROW, the seats lines, AT26, the T8, rehearsal and restore lines,
   AT28, the index line).
9. **Which letters each master reader of a root takes.** Master reads a
   root's mask through `RootRun::lists`, `RootRun::letters`,
   `RootRun::child`, `RootRun::children` and `KitRoot::letters`. With 15
   children (item 3), each reader takes one of these sets:
   - **All 15 children**: the seat→root map (item 4), and T10's AT25 test
     (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L206-209` "find(|r| r.children.iter().any(|c| c.seed.master_fingerprint() == f))").
   - **The letters its plate names**: the mask warnings (3.3; the `--seeds`
     form compares a seed with root n's child only at a letter the plate
     names, `crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L468` "if let Some(c) = r.child(s.letter()) {"),
     the expected seats (section 2; `signer_check`, item 5), the
     has-no-key root tail's condition (3.3), the no-seat refusal's list
     and the index line's "its plate names letters <list>".
   - **The root-made seats and letters** (item 4): every other reader.
     `seat_children`; `root_made`; `seats_lines` and `report_lines` (the
     seats root n made); the one-root line, which prints when every letter
     a `creator` role lists is root-made
     (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L836` "With one root: every seed of the creator's comes from it.");
     `join_seed_set`, which joins each root's root-made children only, so
     a child that no seat takes never meets the unnamed-seed refusal
     (`crates/mr-codec/src/app/create.rs@e329ab29:L1481-1497` "fills no seat of this card, and no bundle entry or role names letter");
     `plate_lines`, which prints an heir's child plate only at a root-made
     letter (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L883` "find_map(|r| r.child(s.letter))")
     and the hot child's plate only when the hot parent's letter is
     root-made (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L890` "if roots.iter().any(|r| r.lists(*parent))");
     `prints_words` (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L917` "roots.iter().any(|r| r.child(letter).is_some())");
     the T8 line (`checklist_lines`); and `kit_root`. `KitRoot::letters`
     holds the root-made letters with their indexes, and `KitRoot` gains
     the letters its plate names, for the index line. The heir check
     lines' words-printed set
     (`crates/mr-codec/src/app/create.rs@e329ab29:L4483-4486` "x.kit_root().letters.into_iter()")
     and the extra plate's "(root n's child)"
     (`crates/mr-codec/src/kits.rs@e329ab29:L2318` "r.letters.iter().any(|(l, _)| *l == x.seed.letter)")
     follow from it.
   - **AT80's deferred check**
     (`crates/mr-codec/src/app/create.rs@e329ab29:L2172` "if !roots.iter().any(|r| r.lists(q)) {")
     stays where master runs it. The seat→root map is built right after
     item 3, before the check. The check refuses unless the hot parent's
     seat `@<p>` is root-made, or `@<p>` has no key and a root's plate
     names its letter `<P'>`; in that case the has-no-key refusal, with
     its root tail, refuses next.
~~~~

### Edit 6: design/SPEC_w14_stage3_root.md
~~~~text
   (`crates/mr-codec/src/kits.rs@e329ab29:L3383-3388` "out.push(error::root_index_line(x.n, &x.letters));") take root-made letters.
~~~~
~~~~text
   (`crates/mr-codec/src/kits.rs@e329ab29:L3383-3388` "out.push(error::root_index_line(x.n, &x.letters));") take root-made letters.
   `signer_check`'s seat list is the expected seats. Every other mask
   reader is as 4.3 item 9 sorts it: `join_seed_set`, `kit_root` and
   `KitRoot`'s new named-letters field, the one-root line, `plate_lines`,
   `seats_lines`, `report_lines`, `checklist_lines`, the heir check lines'
   words-printed set, T10's `made_by` and AT80's deferred check.
~~~~

### Edit 7: design/SPEC_w14_stage3_root.md
~~~~text
row: w14s3_gate_create_g1
~~~~
~~~~text
row: w14s3_gate_create_no_seat_remedy
today: run
note: the no-seat remedy followed as printed on a one-root run: row w14s3_gate_create_no_seat without `--root -` and `--root-first-card`
cmd: mr create wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560)))) --network signet --height 1000000 --time 1900000000 --keys @0=KEYS4.0 --keys @1=KEYS4.1 --seeds R2B,R2D --role alice=creator:B,D --role bob=heir:D --seat-map B,D --preset none --no-other-cards-on-these-paths
exit: 0
stderr-lacks-part: required arguments
```

```text
row: w14s3_gate_create_g1
~~~~

### Edit 8: design/SPEC_w14_stage3_root.md
~~~~text
| `mr procedure …` | section 3.5's heading (the pages) | row `w14s3_gate_proc_restoring` |
~~~~
~~~~text
| `mr procedure …` | section 3.5's heading (the pages) | row `w14s3_gate_proc_restoring` |
| `mr create …` without this root's `--root -` and, with none left, without `--root-first-card` | when create refuses a root, the no-seat remedy (section 11 item 19) | row `w14s3_gate_create_no_seat_remedy` |
~~~~

### Edit 9: design/SPEC_w14_stage3_root.md
~~~~text
them); the no-seat remedy's `create` without `--root -` (master's form,
run by every non-root create test).
~~~~
~~~~text
them).
~~~~

### Edit 10: design/SPEC_w14_stage3_root.md
~~~~text
    - its second bullet, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L862-869` "**The only-letter remedy**" → "- **The no-seat remedy** (the no-seat refusal), when no seat of yours is meant to hold this root's child: every seat has a seed of its own, so run `create` again without this root's `--root -`, and destroy this root's paper and its draw record (it was never engraved)."
~~~~
~~~~text
    - its second bullet, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L862-869` "**The only-letter remedy**" → "- **The no-seat remedy** (the no-seat refusal), when no seat of yours is meant to hold this root's child: every seat has a seed of its own, so run `create` again without this root's `--root -` (and, if no `--root -` is left, without `--root-first-card`, which needs one), and destroy this root's paper and its draw record (it was never engraved)."
~~~~

C / I / M / N: 0 / 0 / 0 / 0 (rulings only; I-2 answered with amendments to the reviewer fix, I-1 extended by one check, I-3 reworded, I-4 pinned by a gate row)
