architect claude-opus-5-5: 5 answered; 0 prior rulings changed

# Architect: W1 phase-0 plan STOPs 1-5
Model: Claude Opus 5.5 (claude-opus-5-5), agent type analyst, 2026-11-16. Inputs read at mr b6a380c7e (worktree
`/scratch/cache/wt-mr-refugium-os`, read-only), shipped code = head's `crates/` (controller-verified equal to 4e927cc7),
toolkit manual at 9069ad83. Question file: `coordinator/briefs/architect-w1-phase0-plan-stops.md`.

All old strings below were grepped at b6a380c7e and occur exactly once (`grep -c` = 1 each).

## 1. STOP 1, manual `mr create` synopsis: (a) no synopsis change; §21 item 16's words are corrected
Why: the manual's synopsis is the verb's clap `Usage:` line (45-mr.md:62 "A usage error's `Usage:` line is the verb's
own, as `--help` prints it"; :2784 `mr create [OPTIONS] [template]`). `--root-record` is optional and its group
`root_source` is not required (§14.1), so clap's usage line does not change; writing Q30's form there would make the
manual disagree with `--help`. Q30 / E84 (SPEC_ERRATA :15718-15722) amend the design spec's §7 synopsis
(SPEC_refugium_mr1.md@4e927cc7:L27687), which the erratum already does. §21 item 16 conflated the two. Spec fix
(combined with STOP 3; one fold edit), `design/SPEC_mr_sitting.md` :1658:
- old: `with ST-RR-14 and its synopsis line Q30's form of E84, and`
- new: `with ST-RR-14 (its synopsis, clap's `mr create [OPTIONS] [template]`, is unchanged; Q30's form is E84's, in the spec), and a last subsection of its "Root-mode texts", "`create --root-record` texts", lists ST-RR-01 … ST-RR-13 and ST-RR-15 … ST-RR-19 once each, a replacing text under the bold name of the shipped text it replaces, and`
Fold: yes (spec). FOLLOWUPS: none (no program output changes; `w1-bi-16` already owes the manual).

## 2. STOP 2, ST-FILE-09 `<rule>` wording for I2 keys: (b) the build writes them; §5 gains the three missing value rules
Why: §15 ST-FILE-09 (:1071) already delegates the words: "`<rule>` the value's rule of §4.2 or §5 in words, e.g. ...";
the two examples are I1's and every other I1 key's words are equally the build's. Fixing I2's words only would be
inconsistent and grows printed text; the words carry no correctness (the refusal, its line and exit are what a caller
acts on). Tie on correctness, smaller spec wins. What IS a correctness gap: §5 (:338-374) gives no rule for `<index>`,
`hot`'s `<i>`, `made-by`'s `<version>`/`<commit8>` or `<word 1>`, so a parser could accept `0270028` and break
`write(parse(b)) == b` (row `ms_rr_handback_reader`). Index range: walk 2b's index is a `u32` from `GROWN_BASE`
270028 (bip85.rs:131,141), a hardened BIP-85 index, so 0 … 2^31-1 as §4.2's `<k>`. Spec fix, `design/SPEC_mr_sitting.md` :369:
- old: ``- `record`: a valid `--keys-file` line (Q13),``
- new: ``- `<index>` (`child`) and `<i>` (`hot`): decimal 0 … 2^31-1, no leading zero. `made-by`: `mr-sitting`, a `<version>` (non-empty, no space) and `(<commit8>)` (8 lowercase hex). `<word 1>`: a word of the BIP-39 English list. Every bad value is ST-FILE-09, its `<rule>` written by the build in §15's form.``
  then a newline and the old text unchanged.
Plan fix, `design/PLAN_w1_phase0.md` :186 (row `ms_rr_handback_strict`):
- old: `a bad `network` value ST-FILE-09: the line number and `Err` only (reason wording: STOP-2).`
- new: `` `network mainnet`: ST-FILE-09 at line 2, reason starting `network mainnet: network is ` and equal to the build's one constant for that key; `child B 0<B's index> <fp>` (a leading zero): ST-FILE-09 at line 10, reason starting `child B 0`. ``
  and plan §10 STOP-2 bullet: append ` Ruled (b) plus §5's value rules: design/agent-reports/architect-w1-phase0-plan-stops.md Q2.`
Run what you rule: not runnable at head. `grep -rn handback crates/ | wc -l` -> `0` (no `mr_codec::sitting` module);
the case is RED by non-existence until C2 and GREEN only with the C2 parser. The plan's C1/C2 RED-GREEN shows it.
Fold: yes (spec, plan). FOLLOWUPS: none new (`w1-bi-01a` owns the parser, closed at C2).

## 3. STOP 3, where `45-mr.md` lists ST-RR texts: (a) one new subsection
Why: ST-RR-01 … ST-RR-06 and ST-RR-19 are refusals with no shipped counterpart, so a new subsection is needed anyway;
(b) would split them from ST-RR-07 … ST-RR-18 and add 12 scattered edits to the five places m4 names (L7566, L7693,
L7726, L7756, L7760) and more. "## Root-mode texts" (45-mr.md:7279) runs to the file's end (:7760, `wc -l`), so the
subsection is appended there. ST-RR-14 stays only in the flag table (it is help text). Text: folded into Q1's fix above.
Closes the root-mode half of `w1-spec-r1p-m4` at C10 (its K13 half is item 19's, also C10). Fold: yes (with Q1).

## 4. STOP 4, build branch base and PR shape: (a) cut from `design/refugium-os`; ONE PR to master
Ruling: the implementer cuts the build branch from `design/refugium-os` at the commit that carries this report's
folds (Q1, Q2, Q5); branch name is the coordinator's. The build branch merges (never rebases) later
`design/refugium-os` heads in when a fold lands there. One PR, build branch -> master, carries spec + plan + gate +
build (the design commits ride as ancestors); it is opened only when `plan-w1-phase0-gate.sh --built --full` passes,
and lands by the normal merge rule; master stays 4e927cc7 until then. Pushes: the build branch by
`git push origin HEAD:refs/heads/<build branch>`; design folds only by `git push origin HEAD:refs/heads/design/refugium-os`.
After the PR lands, `design/refugium-os` merges master back. Why: §21's header (:1624) makes each FOLLOWUPS
`owed-to-build` line "closed by its GREEN commit", and the lines, spec, plan and gate exist only on the design branch;
`git merge-base --is-ancestor 4e927cc7 HEAD` -> true and `git diff --stat 4e927cc7 HEAD -- . ':!design' ':!scripts'`
-> empty (45 files, 8615 insertions, all design/scripts), so the base differs from master in no code. The PR's
code review reads `git diff <design head>..<build head> -- crates`. Rejected: (b) master cut, GREEN commits cannot
close their lines. Rejected: a design-only PR first, an extra review and merge cycle for no correctness gain.
Fold: no file change (plan §1 already says base is the coordinator's); coordinator records the ruling in the build brief.

## 5. STOP 5, `<i>` in ST-C-04: (a) the first seat, in card order, that fails the re-check
Why: a letter is asked only when every checked seat of it failed the bare walk (§14.9 item 2(a), :933-934), so under
(b) `<i>` is always the letter line's own seat and, in this case, names a seat that MATCHES with the typed
passphrase: ST-C-04 would say "not a child of this root with the passphrase typed for seed <L> either" of a seat that
is. That is a wrong printed fact (Brian's first priority). Shipped child.rs: seats are pushed in card order
(:216-252), the letter line's `@i` is `of.iter().find(|s| s.2 == Seat::Fails)` (:263), the first bare-walk failure, so
(a)'s seat may differ from the letter line's and that is intended. E85 (SPEC_ERRATA, E85 :15) does not define `<i>`:
no erratum. Spec fix, `design/SPEC_mr_sitting.md` :963:
- old: ``` `<i>` the first seat of `<L>` that fails; `<L>` stays failed.```
- new: ``` `<i>` the first checked seat of `<L>`, in card order, whose key's fingerprint is not the re-check's (it may differ from the letter line's seat, the first that failed the bare walk); `<L>` stays failed.```
Plan fix, `design/PLAN_w1_phase0.md` :218:
- old: `` `own-pass-D` in no output; ST-C-04's `<i>` is asserted only after STOP-5 is ruled.``
- new: `` `own-pass-D` in no output; with `@<a>` < `@<b>` the first and second D seats: D's letter line is `letter D (seat @<a>): not a child of this root as read: no words printed`, the next stdout line is exactly `letter D (seat @<b>): not a child of this root with the passphrase typed for seed D either; a mistyped passphrase gives another fingerprint: run again and type it`, and no line is ST-C-04 with `@<a>`. Second case, the two seats' keys swapped (@<a> another seed's key, @<b> D's own-pass key): the same, ST-C-04 naming `@<a>` (kills "the seat after the letter line's").``
  and plan §10 STOP-5 bullet: append ` Ruled (a): design/agent-reports/architect-w1-phase0-plan-stops.md Q5.`
Run what you rule: not runnable at head. `grep -rn "own passphrase, if it was given one\|passphrase typed for seed" crates/ | wc -l`
-> `0`: no ST-C-03/ST-C-04 exists, so the row is RED (no ST-C-03 for D) at C5 as the plan states and GREEN only with C6.
The card's construction remains the plan's existing build STOP condition (:218-219).
Fold: yes (spec, plan). FOLLOWUPS: none new (`w1-bi-19` owes ST-C-04, closed at C6).

## Open question (not decided here)
- None product-level. Caveat for the coordinator: the standing brief's "run what you rule" cannot be met at head
  for Q2 and Q5 (the code under test does not exist); their RED/GREEN is the plan's C1/C2 and C5/C6 steps.

## Essential files
- /scratch/cache/wt-mr-refugium-os/design/SPEC_mr_sitting.md:332-374, 920-975, 1071, 1624-1674
- /scratch/cache/wt-mr-refugium-os/design/PLAN_w1_phase0.md:14-34, 175-219, 418-445
- /scratch/cache/wt-mr-refugium-os/crates/mr-cli/src/child.rs:205-300
- /scratch/code/shibboleth/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:62, 2781-2786, 7279-7760

Counts: Critical 0, Important 0, Minor 0, answered 5, prior rulings changed 0
