architect w14s3-spec-stops: 11 answered; 1 prior ruling changed

Sources: mnemonic-refugium `spec/w14-stage3` at `ce8d1a54` (spec `design/SPEC_w14_stage3_root.md`, author report `design/agent-reports/author-w14-stage3-spec.md` §STOPs, note `design/DESIGN_w14_refugium_roles_seeds.md`); coordinator `agent-reports/architect-w14-stage3-mustdecides.md` (Q1-Q5), `agent-reports/walk-w14-stage3.md`, memory `defer-participant-changes`, `w14-staged`, `minimize-user-work`. Code cites are at `e329ab29` (the spec's base, identical paths in `ce8d1a54`). Only the STOPs were reviewed; review r1 follows.

## STOP 1. The "together" expected set (MD11 (a)) on a first card
**Answer: (b), per root only; the together set is not built in stage 3.** This changes the note's MD11 (a) together clause for stage 3 (C-class), and keeps the binding Q1 text, "the expected set per root (MD11 (a))" (mustdecides L10).
Why. The note's together set (note L1120-1123) is "a letter a `creator` role lists that no `--seeds` seed has … and that no root's plate names", and T20c/T20r refuse such a seat "the text naming root 1". The spec's own fixture CARD2 is exactly that seat: `alice=creator:B,C,D`, ROOT1 names B,D, and C is an independent seed given by `--keys` alone (`scripts/w14s3-spec-gate.sh` L237-238). Master mints it: the default gate run builds CARD2 and its rows pass (`/scratch/cache/w14s3-gate-scratch/default3.log`). MD44 (a) makes this the standard shape: a creator's second seat in one quorum is an independent seed (note L393). Under (a), B and D match, so C gets T20c, "seat @1 (letter C) is root 1's child C, but the key given is not its key" (`error.rs` L515-520). That sentence is false. Step 4 of "When create refuses a root" then routes "anyone's own seed, not one of this root's children" to steps 5 and 6, "it is the root that must change" (`root_procedures.in` L281-287). So the holder wipes signers and destroys a good root, and the new root fails the same way. The printed remedy cannot work, so this is C-class.
Master also allows a creator's seed with its own passphrase to be given only by its `--keys` record (spec L26270). Under (a) that seed is refused, and no tested route lets it through.
The gap (a) would close: a root child at an unnamed letter, loaded with a passphrase, is minted as an independent seed. It is not silent. The closing checklist's `verify` line takes "SEEDS_YOU_HOLD every word set `mr child` printed for this card" and "Deposit nothing until it passes" (`error.rs` L726), so the mismatch fails before any deposit. The gap is filed as FOLLOWUPS `w14s3-spec-4` (deferred-minor, own-root stage).
Changes: spec §2, §1a row, §12, new gate row `w14s3_gate_create_unnamed_creator_letter`, §8.1 row, FOLLOWUPS. Fold: Appendix A.

## STOP 2. `--letters` given, an unnamed walked letter
**Answer: as recommended.** A matched or unfingerprinted letter prints nothing. A mixed letter prints the failure line and the run exits 1.
Why. The per-seat lines and the first hint line already report matched letters. Printing words for a letter the holder did not name is what Q3 avoids (mustdecides L75). The binding exit rule already fails a mixed letter: "no letter matched one seat and failed another" (mustdecides L63). The line explains that exit. Changes: PROVISIONAL dropped in the 4.2 table. Fold: Appendix A.

## STOP 3. T23's condition
**Answer: over all walked seats.** Master keeps T23 over every checked seat: `any_fail && !any_match` (`child.rs` L269-275). Its text, "this root made no seat of this card", is true only when no walked seat matches. A narrower set would print the wrong-passphrase sentence while another letter's match proves the passphrase right. Fold: Appendix A.

## STOP 4. A `--letters` letter whose only seat is the hot seat
**Answer changed: the hot seat is checked as any seat `--letters` names.** Its per-seat line prints, then the table row for its result. With a fingerprint that row is "every seat fails". Exit 1.
Why. The hot seat carries a letter ("the hot seat's letter is then the one the search takes", spec L15223). So T17's "letter <L> is on no seat of this card" would contradict the card. Master's per-seat loop skips no seat whose letter is selected (`child.rs` L186-188). The ruling therefore needs no new text and no hot-seat special case. The default walk still leaves out the hot seat (§2). The exit code (1) is the same as under the recommendation. Fold: Appendix A (4.2 table row, §12).

## STOP 5. AT26's "; it makes no other card"
**Answer: keep.** Master's text is unchanged (`rootrun.rs` L849), and the statement stays true while AT21 stands (mustdecides L20). A §1a row records that the tail goes with the own-root form (note §4.5's last bullet). Fold: Appendix A.

## STOP 6. Line orders (a)-(f)
**Answer: as recommended, all six.** (c) asks for no passphrase before a refusal that the plate alone decides. That matches master's refused-root-asks-no-passphrase order (`fi_create_root_refused_root_asks_no_passphrase`) and saves the holder a typing step. In (f), the warning's "check `--seat-map` and the roles" is the right first step for a no-seat refusal, and the refusal that follows has the final word. Suppressing the warning would need deferred warnings for no gain. Fold: Appendix A (placement notes keep their STOP 6 letter).

## STOP 7. G10b
**Answer changed: root runs only, once per letter-A seed that a `creator` role lists (never the hot seat), beside master's stdout letter-A line.**
Why. G10b says "its plate's label says \"seed A (your own seed, not a root)\"", but `create` gives that label only in a creator's kit of a root run: `k.role == Role::Creator` (`kits.rs` L2260-2270), and spec L15121-15123 says "when the creator lists it". For an heir's letter-A seed the sentence would be false. Every run is ruled out for the same reason. Master's line (`error.rs` L616-620) stays because it is on stdout, so `> report.txt` keeps it, while G10b goes to stderr. A new §8.1 row pins both cases. Fold: Appendix A (§3.3, §8.1, §12, E71).

## STOP 8. Entry for a named letter grown on the first card
**Answer: "(index <i>, named on the plate)".** The note sets the entries apart by naming: its earlier-card entry exists only for "<L> not named" (note L1176-1180). Q1 lists exactly the two first-card entries (mustdecides L11). Fold: Appendix A.

## STOP 9. A when-create-refuses row for G5
**Answer: add the drafted row, and delete step 4's whole sentence "No refusal asks a co-signer to change a seed (…)".** The author deleted only its parenthesis (spec §11 item 19). The new row asks "give that co-signer a seed of their own", so the sentence would be false. Manual `45-mr.md@21241e0a` L844-845. Fold: Appendix A (item 19's two bullets).

## STOP 10. A seat two plates name, whose key is neither's child
**Answer: expected of the lower-numbered root.** The seat is refused either way. The two-roots warning printed earlier says which letter is shared (§3.3), and one deterministic refusal is smaller than two. Fold: Appendix A.

## STOP 11. `--accept-grown-cosigner` and G11
**Answer: (a), add both in stage 3.** Q1 added G5 in its `root <n>` form (mustdecides L17), and G5 as ruled is an overridable refusal whose third line names the flag (note L548; D4 and MD18 (b), note L186, L395). Under (b), G5 would have to drop its override line, which is a different text from the one ruled. Keeping the line without the flag would print a flag that does not exist. Stage 5a reuses the flag. The help text, which no source gave: "Accept a co-signer's seat grown from a root (whoever holds that root's plate signs for the co-signer too)." It follows the style of `create`'s other `--accept-*` help (`create.rs` L152, L161). Fold: Appendix A (§3.3, §7, §8.1 and §11 item 9, E75, FOLLOWUPS (9)).

## Appendix results (run by me)
Copy: `/scratch/cache/w14s3-stops-copy` (a `git clone --shared` of the worktree, detached at `ce8d1a54`). Gate env: `MR=/scratch/cache/wt-mr-w14s3-spec/target/debug/mr` (built at `e329ab29`), `SCRATCH=/scratch/cache/w14s3-stops-gate-scratch`.
- `apply-architect-appendix.py --dry-run`: rc 0, 33 Edits "would apply", Step T "not simulated". Real apply: rc 0, "step T", "33 edits applied". Diff: 4 files, +110/-85.
- `grep -c PROVISIONAL design/SPEC_w14_stage3_root.md` on the copy: 0 (the gate script has none either).
- Gate, default mode: rc 0, "mode today: 20 rows run, 4 NOT RUN (build-owed), 0 not as expected". The new row passes today: "ok w14s3_gate_create_unnamed_creator_letter (exit 0; 1 build-owed checks absent today)".
- Gate, `--self-test`: rc 0, "self-test: 2 of 2 plants caught".
- Gate, `--built` (not asked, for the record): rc 1, "mode built: 20 rows run, 0 NOT RUN (build-owed), 39 not as expected". That is the expected RED before the build.
- Tooling note (filed nowhere, outside my edit scope): `apply-architect-appendix.py` splits sections at any line that starts with `### `. So a FOLLOWUPS entry heading cannot sit in an append fence. The FOLLOWUPS append is therefore a `### Step T` shell block.

## Notes for review r1 (not ruled)
- §9 holds an empty ```` ```text ```` block between `w14s3_gate_root_g14` and the next row (spec L473-474 at `ce8d1a54`).
- A root-hot card (w14s2 `w14s2_plan_root_hot`) could make T8 or the rehearsal line name a hot parent letter that sits on no cold seat. Q3's gate obligation (mustdecides L66) should be checked for that case.

## Essential files
- mnemonic-refugium `ce8d1a54` `design/SPEC_w14_stage3_root.md` L99-111, L140-216, L282-352, L384-420, L450-475, L640-700, L786-840, L863-915
- `design/DESIGN_w14_refugium_roles_seeds.md` L540-556, L1116-1159, L1169-1191
- `crates/mr-cli/src/child.rs` L180-282; `crates/mr-codec/src/error.rs` L498-560, L610-626, L720-730; `crates/mr-codec/src/kits.rs` L2257-2272; `crates/mr-codec/src/root_procedures.in` L228-300
- `scripts/w14s3-spec-gate.sh` L180-250; coordinator `agent-reports/architect-w14-stage3-mustdecides.md` L5-35, L61-75

Prior ruling changed: MD11 (a)'s together clause, not built in stage 3 (counts at the end of the file).

## Appendix A: ordered edits

Generated from the tree at `ce8d1a54`; old texts are whole lines read from the files. Apply with
`apply-architect-appendix.py <this report> <repo root>`.

### Edit 1: design/SPEC_w14_stage3_root.md

old:
~~~~text
rows against `mr` built at the base). Rows and texts that rest on an open
STOP (section 12) are marked **PROVISIONAL**: they state the STOP's
recommendation, not a decision.
~~~~

new:
~~~~text
rows against `mr` built at the base). Section 12 records the architect's
rulings on the author's STOPs (`design/agent-reports/architect-w14s3-spec-stops.md`).
~~~~

### Edit 2: design/SPEC_w14_stage3_root.md

old:
~~~~text
| G14's "later" clause | restored with the own-root form (E73) |
~~~~

new:
~~~~text
| G14's "later" clause | restored with the own-root form (E73) |
| AT26's tail "; it makes no other card" | dropped with the own-root form (section 12, STOP 5) |
| MD11 (a)'s "expected of the run's roots together" set (note §4.5) | not built in stage 3 (section 12, STOP 1); FOLLOWUPS `w14s3-spec-4` |
~~~~

### Edit 3: design/SPEC_w14_stage3_root.md

old:
~~~~text
- **Expected seat of root n** (MD11 (a), per root; the together form is
  STOP 1): a non-hot keyed seat whose letter root n's plate names, unless
  (a) a `cosigner` or `executor` role lists the letter, (b) no role lists
  the letter, or (c) a `--seeds` seed has the letter. Exclusions (a)-(c)
  are the seats the mask warnings (section 3.3) speak of; a seat warned
  about is never refused for the same fact. T20c/T20r check the expected
  seats only.
~~~~

new:
~~~~text
- **Expected seat of root n** (MD11 (a), per root only; the note's
  "together" set is not built, section 12 STOP 1): a non-hot keyed seat whose letter root n's plate names, unless
  (a) a `cosigner` or `executor` role lists the letter, (b) no role lists
  the letter, or (c) a `--seeds` seed has the letter. Exclusions (a)-(c)
  are the seats the mask warnings (section 3.3) speak of; a seat warned
  about is never refused for the same fact. T20c/T20r check the expected
  seats only. A keyed seat whose letter no plate names and whose key no
  root's child is, is an independent seed, whoever lists it (CARD2's seat
  C, row `w14s3_gate_create_unnamed_creator_letter`).
~~~~

### Edit 4: design/SPEC_w14_stage3_root.md

old:
~~~~text
  right after the "not checked against any card: …" heading; PROVISIONAL,
  STOP 6):
~~~~

new:
~~~~text
  right after the "not checked against any card: …" heading; STOP 6 (d)):
~~~~

### Edit 5: design/SPEC_w14_stage3_root.md

old:
~~~~text
- **No-card usage refusal** (exit 2; PROVISIONAL placement, STOP 6):
~~~~

new:
~~~~text
- **No-card usage refusal** (exit 2; placed as section 4.2 says, STOP 6 (c)):
~~~~

### Edit 6: design/SPEC_w14_stage3_root.md

old:
~~~~text
  only when its list is not empty; PROVISIONAL placement, STOP 6):
~~~~

new:
~~~~text
  only when its list is not empty; STOP 6 (a)):
~~~~

### Edit 7: design/SPEC_w14_stage3_root.md

old:
~~~~text
  root; PROVISIONAL placement, STOP 6):
~~~~

new:
~~~~text
  root; right before "root <n> makes seats …", STOP 6 (b)):
~~~~

### Edit 8: design/SPEC_w14_stage3_root.md

old:
~~~~text
  the override flag is STOP 11):
~~~~

new:
~~~~text
  the override flag `--accept-grown-cosigner`, STOP 11, whose `create`
  help reads "Accept a co-signer's seat grown from a root (whoever holds
  that root's plate signs for the co-signer too)."):
~~~~

### Edit 9: design/SPEC_w14_stage3_root.md

old:
~~~~text
- **G10b** (stderr warning; PROVISIONAL, STOP 7): "warning: seed <n> (letter A) fills seat @<i>: letter A is the letter roots have by convention; its plate's label says \"seed A (your own seed, not a root)\""
- **AT26** (stdout; PROVISIONAL, STOP 5; master
~~~~

new:
~~~~text
- **G10b** (stderr warning, root runs only; once per letter-A seed that
  a `creator` role lists, never the hot seat; master's stdout letter-A
  line, `crates/mr-codec/src/error.rs@e329ab29:L616-620` "has letter A, like root {root}",
  still prints beside it; only a creator's kit labels the plate so; STOP 7): "warning: seed <n> (letter A) fills seat @<i>: letter A is the letter roots have by convention; its plate's label says \"seed A (your own seed, not a root)\""
- **AT26** (stdout; text unchanged, STOP 5; master
~~~~

### Edit 10: design/SPEC_w14_stage3_root.md

old:
~~~~text
    (PROVISIONAL, STOP 8);
~~~~

new:
~~~~text
    (STOP 8);
~~~~

### Edit 11: design/SPEC_w14_stage3_root.md

old:
~~~~text
  root <n> from its `<n>:` and a bare list as root 1; PROVISIONAL
  placement right before the later-card line, STOP 6):
~~~~

new:
~~~~text
  root <n> from its `<n>:` and a bare list as root 1; right before the
  later-card line, STOP 6 (e)):
~~~~

### Edit 12: design/SPEC_w14_stage3_root.md

old:
~~~~text
here, before the passphrase prompt** (PROVISIONAL, STOP 6); the
~~~~

new:
~~~~text
here, before the passphrase prompt** (STOP 6 (c)); the
~~~~

### Edit 13: design/SPEC_w14_stage3_root.md

old:
~~~~text
| matched | its words, or "letter <L>: matched" with `--check` | the same | nothing (PROVISIONAL, STOP 2) |
~~~~

new:
~~~~text
| matched | its words, or "letter <L>: matched" with `--check` | the same | nothing (STOP 2) |
~~~~

### Edit 14: design/SPEC_w14_stage3_root.md

old:
~~~~text
| one seat matches, another fails | the failure line | the failure line | the failure line (PROVISIONAL, STOP 2) |
~~~~

new:
~~~~text
| one seat matches, another fails | the failure line | the failure line | the failure line (STOP 2) |
~~~~

### Edit 15: design/SPEC_w14_stage3_root.md

old:
~~~~text
| no seat carries a fingerprint | its words under the "not checked against this card (no fingerprint) …" heading (no words with `--check`) | "letter <L>: no fingerprint on this card: not checked, no words printed; name it in `--letters` to print its words unchecked" | nothing (PROVISIONAL, STOP 2) |
~~~~

new:
~~~~text
| no seat carries a fingerprint | its words under the "not checked against this card (no fingerprint) …" heading (no words with `--check`) | "letter <L>: no fingerprint on this card: not checked, no words printed; name it in `--letters` to print its words unchecked" | nothing (STOP 2) |
~~~~

### Edit 16: design/SPEC_w14_stage3_root.md

old:
~~~~text
| only on the hot seat | T17 or AT27, as on no seat (PROVISIONAL, STOP 4) | — | — |
~~~~

new:
~~~~text
| only on the hot seat | the hot seat is checked as any seat whose letter `--letters` names (master's walk skips no seat): its per-seat line, then this table's row for its result; a hot child is no root's child, so with a fingerprint it is "every seat fails" (STOP 4) | — | — |
~~~~

### Edit 17: design/SPEC_w14_stage3_root.md

old:
~~~~text
   T23 (some walked seat fails and none matches; PROVISIONAL, STOP 3;
   exit 1).
~~~~

new:
~~~~text
   T23 (some walked seat fails and none matches, STOP 3; exit 1).
~~~~

### Edit 18: design/SPEC_w14_stage3_root.md

old:
~~~~text
   PROVISIONAL (STOP 10): of the lower-numbered root.
~~~~

new:
~~~~text
   of the lower-numbered root (STOP 10).
~~~~

### Edit 19: design/SPEC_w14_stage3_root.md

old:
~~~~text
wire or card-format change; no new command. One new flag only if STOP 11
is answered yes (`--accept-grown-cosigner`). `fj1_base` and `fj2_base`
~~~~

new:
~~~~text
wire or card-format change; no new command. One new flag,
`--accept-grown-cosigner` (STOP 11). `fj1_base` and `fj2_base`
~~~~

### Edit 20: design/SPEC_w14_stage3_root.md

old:
~~~~text
| `w14s3_create_g5_g6_root_form` | CLI | PROVISIONAL (STOP 11): G5 refused (exit 1, why and override lines); with the override, the warning and exit 0; G11 exit 2; G6 warning exit 0. |
~~~~

new:
~~~~text
| `w14s3_create_g5_g6_root_form` | CLI | G5 refused (exit 1, why and override lines); with the override, the warning and exit 0; G11 exit 2; G6 warning exit 0; `create --help` lists `--accept-grown-cosigner` with 3.3's help text. |
| `w14s3_create_unnamed_creator_letter` | CLI | section 9 `w14s3_gate_create_unnamed_creator_letter` (STOP 1: per-root expected sets only). |
| `w14s3_create_g10b_creator_letter_a` | CLI | a root run whose `creator` role lists a letter-A seed: stderr holds G10b once and stdout master's letter-A line; a letter-A seed only an `heir` lists: master's line, no G10b (STOP 7). |
~~~~

### Edit 21: design/SPEC_w14_stage3_root.md

old:
~~~~text
note: PROVISIONAL (STOP 6, placement before the passphrase prompt)
~~~~

new:
~~~~text
note: STOP 6 (c), placement before the passphrase prompt
~~~~

### Edit 22: design/SPEC_w14_stage3_root.md

old:
~~~~text
note: PROVISIONAL (STOP 5 keeps the AT26 tail; STOP 8 the entry form)
~~~~

new:
~~~~text
note: STOP 5 keeps the AT26 tail; STOP 8 the entry form
~~~~

### Edit 23: design/SPEC_w14_stage3_root.md

old:
~~~~text
note: PROVISIONAL (STOP 6 (f): the T11m warning prints before the refusal)
~~~~

new:
~~~~text
note: STOP 6 (f), the T11m warning prints before the refusal
~~~~

### Edit 24: design/SPEC_w14_stage3_root.md

old:
~~~~text
```text
row: w14s3_gate_child_hint_lines
~~~~

new:
~~~~text
```text
row: w14s3_gate_create_unnamed_creator_letter
today: run
note: STOP 1, per-root expected sets only: the creator's own seed C, given by `--keys` alone at a letter no plate names, is minted as an independent seed
cmd: mr create wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older(52560)))) --network signet --height 1000000 --time 1900000000 --root - --root-first-card --keys @0=KEYS2.0 --keys @1=KEYS2.1 --keys @2=KEYS2.2 --role alice=creator:B,C,D --role bob=heir:D --seat-map B,C,D --preset none --no-other-cards-on-these-paths
stdin: ROOT1{nl}{nl}{nl}{nl}
exit: 0
stdout-has: root 1 has now made letters B and D; it makes no other card
stdout-lacks-part: grown from root 1 at BIP-85 index
built-stdout-re:     root 1: its plate names letters B and D; it has grown letters B \(index 274127, named on the plate\), D \(index 274132, named on the plate\) \(BIP-85 BIP-39 application, .*
```

```text
row: w14s3_gate_child_hint_lines
~~~~

### Edit 25: design/SPEC_w14_stage3_root.md

old:
~~~~text
9. G1, G5, G6, G10b (and, per STOP 11, G11 and `--accept-grown-cosigner`).
10. AT26 (STOP 5) from root-made letters (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L849`).
~~~~

new:
~~~~text
9. G1, G5, G6, G10b, G11 and the flag `--accept-grown-cosigner` with 3.3's help text.
10. AT26, text unchanged (STOP 5), from root-made letters (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29:L849`).
~~~~

### Edit 26: design/SPEC_w14_stage3_root.md

old:
~~~~text
    - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L7511-7513` AT26 (STOP 5).
~~~~

new:
~~~~text
    - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L7511-7513` AT26: text unchanged (STOP 5); its list is the root's root-made letters.
~~~~

### Edit 27: design/SPEC_w14_stage3_root.md

old:
~~~~text
    - step 4, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L844-845` "(the mask refusal: a root makes no co-signer's seed)" → deleted (the sentence ends "change a seed.").
~~~~

new:
~~~~text
    - step 4, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L844-845` "No refusal asks a co-signer to change a seed (the mask refusal: a root makes no co-signer's seed)" → deleted whole (STOP 9: G5's row asks for a co-signer's own seed); the bullet ends "it is the root that must change.".
~~~~

### Edit 28: design/SPEC_w14_stage3_root.md

old:
~~~~text
    - the table, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L878-883` "| The mask refusal (" → its six rows replaced by the one row "| The no-seat refusal (\"no seat of this card is grown from root N\") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |" (and, per STOP 9, a G5 row).
~~~~

new:
~~~~text
    - the table, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L878-883` "| The mask refusal (" → its six rows replaced by the one row "| The no-seat refusal (\"no seat of this card is grown from root N\") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |", and the G5 row "| The grown co-signer refusal (\"is co-signer …'s, and it is grown from root N\") | 3; if the seat map is right, 5, then give that co-signer a seed of their own |" (STOP 9).
~~~~

### Edit 29: design/SPEC_w14_stage3_root.md

old:
~~~~text
## 12. STOPs (undecided product points)

Each needs a ruling before the build; rows and texts marked PROVISIONAL
carry the recommendation.

1. **The expected set "together" (MD11 (a)) on a first card.** The note
   also makes "expected of the run's roots together" a creator's letter
   that no `--seeds` seed has and no plate names. Options: (a) include it
   (a creator's independent seed at an unnamed letter given by `--keys`
   alone is then refused by T20r naming root 1, which master accepts;
   the refusal would point to `--seeds`); (b) per root only; (c) a
   warning. Recommendation: (a), since without it a root child exported
   with a passphrase at an unnamed letter is minted as an independent
   seed with no regrow line. Rows avoid the case (`--seeds` given).
2. **`--letters` given, an unnamed walked letter that matched, has no
   fingerprint, or is mixed.** Recommendation: matched and unfingerprinted
   print nothing (their per-seat lines say it); mixed prints the failure
   line and exits 1 (the exit rule already fails it).
3. **T23's condition.** Recommendation: over all walked seats (some
   fails, none matches).
4. **A `--letters` letter whose only seat is the hot seat.**
   Recommendation: as on no seat (T17 or AT27, exit 1).
5. **AT26's "; it makes no other card".** Recommendation: keep it while
   the own-root form is deferred (it is true until then).
6. **Line orders.** Recommendation: (a) the hint lines after the
   per-letter lines; (b) the G1 lines right before "root <n> makes seats
   …"; (c) the no-card usage refusal right after the root is read, before
   the passphrase; (d) the heading addition as its own line right after
   the heading; (e) the later-card index line right before the later-card
   line; (f) the T11m warning prints even when the same root then meets
   the no-seat refusal.
7. **G10b.** Options: in root runs, besides master's stdout letter-A line
   (`crates/mr-codec/src/error.rs@e329ab29:L616-620` "has letter A, like root {root}"); in its place; or in every
   run. Recommendation: root runs, besides master's line.
8. **A named letter grown on the first card**: both "named on the plate"
   and "added <date>" fit. Recommendation: "named on the plate".
9. **A when-create-refuses row for G5.** Recommendation: add "| The grown
   co-signer refusal (\"is co-signer …'s, and it is grown from root N\") |
   3; if the seat map is right, 5, then give that co-signer a seed of
   their own |".
10. **A seat whose letter two plates name and whose key is neither's
    child**: expected of which root (the refusal names it)?
    Recommendation: the lower-numbered.
11. **`--accept-grown-cosigner` and G11 in stage 3.** G5's text names the
    override, but no stage-3 list adds the flag. Options: (a) add the flag
    and G11 now; (b) G5 is a plain refusal in stage 3 (no override line).
    Recommendation: (a), the note's G5 as written.
~~~~

new:
~~~~text
## 12. Rulings on the author's STOPs

The architect ruled each STOP (`design/agent-reports/architect-w14s3-spec-stops.md`);
the texts and rows above carry the rulings.

1. **The "together" expected set (MD11 (a)): not built in stage 3.**
   Expected seats are per root only (section 2). The together set would
   refuse a creator's own independent seed given by `--keys` alone at a
   letter no plate names (CARD2's seat C, the second creator seat of one
   quorum, MD44 (a)) with T20c's "is root 1's child C", and "When create
   refuses a root" would then send the holder to replace a good root. A
   root child loaded with a passphrase at an unnamed letter is minted as
   an independent seed; the closing checklist's `verify` line, given the
   words `mr child` printed, fails before any deposit. FOLLOWUPS
   `w14s3-spec-4`.
2. **`--letters` given, an unnamed walked letter**: matched and
   unfingerprinted print nothing (their per-seat lines say it); mixed
   prints the failure line and the run exits 1.
3. **T23's condition**: over all walked seats (some fails, none matches).
4. **A `--letters` letter whose only seat is the hot seat**: that seat is
   checked as any seat `--letters` names (master's walk skips no seat);
   T17 would say the letter is on no seat, which the card contradicts.
5. **AT26's "; it makes no other card"**: kept (true while the own-root
   form is deferred); it goes with that form (section 1a).
6. **Line orders**: (a) the hint lines after the per-letter lines; (b)
   the G1 lines right before "root <n> makes seats …"; (c) the no-card
   usage refusal right after the root is read, before the passphrase;
   (d) the heading addition as its own line right after the heading; (e)
   the later-card index line right before the later-card line; (f) the
   T11m warning prints even when the same root then meets the no-seat
   refusal.
7. **G10b**: root runs only, once per letter-A seed a `creator` role
   lists (never the hot seat), beside master's stdout letter-A line,
   which the saved report keeps. Only a creator's kit labels that plate
   "seed A (your own seed, not a root)" (`crates/mr-codec/src/kits.rs@e329ab29:L2260-2270` "k.role == Role::Creator"),
   so G10b never prints for another letter-A seed.
8. **A named letter grown on the first card**: "(index <i>, named on the
   plate)".
9. **A when-create-refuses row for G5**: added (section 11 item 19), and
   step 4's sentence "No refusal asks a co-signer to change a seed (…)"
   is deleted whole, since that row asks for one.
10. **A seat whose letter two plates name and whose key is neither's
    child**: expected of the lower-numbered root.
11. **`--accept-grown-cosigner` and G11**: added in stage 3, G5 as the
    note writes it (D4; MD18 (b)).
~~~~

### Edit 30: design/SPEC_ERRATA_mr_v0_1.md

old:
~~~~text
seat in a root run (its placement is STOP 7 of the stage-3 spec).
~~~~

new:
~~~~text
seat a `creator` role lists in a root run, beside master's letter-A line.
~~~~

### Edit 31: design/SPEC_ERRATA_mr_v0_1.md

old:
~~~~text
co-signer's root-made seat (override per STOP 11), G6 warns for an
~~~~

new:
~~~~text
co-signer's root-made seat (override `--accept-grown-cosigner`; G11
when no co-signer's seat is grown), G6 warns for an
~~~~

### Edit 32: scripts/w14s3-spec-gate.sh

old:
~~~~text
# behaviour a STOP (section 12) leaves open beyond its recommendation (rows
# marked PROVISIONAL run the recommendation).
~~~~

new:
~~~~text
# behaviour beyond section 12's rulings that no row exercises.
~~~~

### Edit 33: design/FOLLOWUPS.md

old:
~~~~text
  - **(9)** G1, G5, G6, G10b (and G11 with `--accept-grown-cosigner` per STOP 11): `owed-to-build`.
~~~~

new:
~~~~text
  - **(9)** G1, G5, G6, G10b, G11 and `--accept-grown-cosigner`: `owed-to-build`.
~~~~

### Step T: append FOLLOWUPS `w14s3-spec-4` to design/FOLLOWUPS.md

(A shell step, because the parser splits sections at any line starting "### ", so the entry's
heading cannot sit in a text fence.)

~~~~sh
{ printf '\n%s %s\n' '###' '`w14s3-spec-4` — MD11 (a)'\''s "together" expected set is not built in stage 3'; cat <<'EOF'

- **Surfaced:** 2026-11-07, architect ruling on the W-14 stage 3 spec's STOP 1 (`design/agent-reports/architect-w14s3-spec-stops.md`).
- **What:** stage 3 checks only per-root expected seats. A root's child at a letter no plate names, loaded on a signer with a passphrase, is minted as an independent seed (no index entry, no regrow line); the closing checklist's `verify` line, given the words `mr child` printed, fails before any deposit. The note's together set (§4.5) would instead refuse the creator's own independent seed given by `--keys` alone (spec section 9 CARD2) with a remedy that cannot work. Decide a catch that tells the two apart with the own-root form's MD46 (d) set.
- **Owning phase:** the W-14 own-root form stage
- **Status:** `deferred-minor`
EOF
} >> design/FOLLOWUPS.md
~~~~

Counts: 11 STOPs answered (STOP 1 answered (b) against the recommendation; STOP 4 and STOP 7 changed; 8 as recommended); 1 prior ruling changed; Appendix A: 33 edits + 1 Step T; Critical 0, Important 0; open questions 0.
