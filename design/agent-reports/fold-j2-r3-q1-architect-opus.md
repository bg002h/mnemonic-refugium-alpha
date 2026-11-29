# J2-OPEN-R3 Q1: architect report (Opus, high)

Worktree `spec/fold-j2` at `33b2f6bb`, read-only for SPEC, TRACE and FOLLOWUPS. Question: which consent flags "…" stands for in AT18's line 4 and AT21's option (2).

**Pick: D, a variant of B.** "…" takes the consent flags that the refused run was given and those that a card it was given was made with. The printed clause then says plainly that the successor may still refuse, naming a flag no card needed, and that the user adds it and runs the command again. Under the likelihood test D raises no finding, Minor at worst. Both runs of the printed text are pinned in TRACE, so nothing printed fails in a way the text does not predict. **A and B are both Important**: on three of J2's own fixtures, a typical holder who follows either text runs a printed command that fails. **C is out of reach for J2.** It costs a large build, it is still not complete, and it cuts against §6's consent design. File it for J3 or later if the owner wants it.

## 1. Grading A and B against the likelihood test

**The fact that settles it.** An addendum's guardrails run only on its own card's shapes (§5d step 10, "the guardrails per shape … on the new card"). No chain-wide check covers hot/cold: the chain-wide checks at SPEC:20886-20923 are 8 shapes, 32 seats, contiguity, rule 8, rule 10, rule 11 and repeats. A successor puts every shape on one card, and `--hot-cold-seed` applies to the whole card (§6 *Per shape*). So the successor can need a flag that no earlier card and no addendum run needed or was given. On top of that, the refused run stopped at step 7 (AT21, AT18), before any guardrail, so it never told the user.

**The moment (Gina, RS2A).** RS2 is a carry-over successor of RN with RN's shape `wsh(or_d(pk(@0),…older(52560)))`, so @0 can spend alone right away. Gina's addendum RS2A adds `wsh(multi(2,@0,@2))` and is refused with AT21. She follows option (2). RS2A's run, RS2 and RN were each given no consent flag, so:
- Under **A** ("the first card's flags") she adds none.
- Under **B** ("… or that this addendum's shapes need") she also adds none. Her addendum's shape alone needs nothing, because a quorum-only shape on its own card passes (run 4 below). She could even make that addendum through option (1) with no flag. "What this addendum's shapes need" either cannot be computed or, read literally, is false.
- Either way the successor, once she has typed the new root, refuses with exit 1: "seat @0's seed alone spends now, … pass `--hot-cold-seed` to accept" (runs 2 and 5 below). That makes the printed command fail as printed, which fails condition (2) of the test, so the grade is **Important** whatever the likelihood.

The same holds for **RH's addendum** (`root_fixtures::j4()` plus `wsh(multi(2,@0,@3))`; j4 takes no consent flag) and for **AHN0** (HN0 is J1's HN with `--room 0`, made without a flag, and A.shapes is `wsh(multi(2,@0,@3))`). AN0 and AN8 pass under both A and B, because N0 and N8 were made with `--hot-cold-seed`. RBA→RBR needs no flag. The case is typical, not rare: an owner-heir set adding a person in a 2-of-2 with the owner is J2's own main fixture. Under B the TRACE rows pass only because the row author already knows the answer.

**A has a second defect.** "The first card's" leaves out consents of later live cards (an addendum, or a carry-over successor such as RS2), whose shapes the successor carries.

## 2. Machine checks (real `mr`, built from this worktree)

`cargo build --locked -p mr-cli` succeeded. `mr --version` prints `mr 0.1.0-dev (33b2f6bb)`. target/ is in the worktree on /scratch. The keys are root_fixtures' FX1.B (@0) and FX1.D (@1) and the own-seed C (@2). They were printed by a throwaway example, which I deleted afterwards (`git status` is clean). J1's `--supersedes`, `--addendum-to` and `--replace` are not built at head, so I modelled the successor's card as a first card holding the same shapes.

- **Spellings.** `mr create --help` lists all 12 of item 9's flags exactly: `--accept-deadline --small-delta --same-seed --lockup-slot --lockup-no-window --reorder-slot --far-slot --open-slot --accept-set-end --accept-anchor --hot-cold-seed --heir-holds-hot-path`. Each is a bool `#[arg(long)]` in `crates/mr-cli/src/create.rs` (lines 127-186, 274, 278).
- **An unneeded consent is warned or silent, never refused.** In the code, `Verdict::apply` (`mr-codec/src/guard.rs:347`) returns an error only on `Outcome::Refuse` when the flag is absent. `policy.rs:176` reads "A row consent no row needs is warned, never refused", and `create.rs:3142` warns on an unneeded `--hot-cold-seed`.
  - Run 1 was the RN-like card (`create 'wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))' --network testnet --height 1000000 --time 1900000000 --keys @0=… @1=… --role alice=creator:B,D --role bob=heir:D --seat-map B,D --preset none --no-other-cards-on-these-paths`) plus all 12 flags. It exited 0 with these warnings:
    - "`--hot-cold-seed`: no seed sits both at a seat that alone spends within the short-delay threshold and in a multi-key quorum; the flag changes nothing"
    - "`--reorder-slot`: no row of this card needs it at `create`; the flag changes nothing"
    - the same for `--far-slot` and `--open-slot`
    - "`--heir-holds-hot-path` is not needed here"
  - The other seven flags were silent.
  - The card digest is `17d21a0d0a444b68` both with and without the 12 flags (run 0). So copying a card's flags changes no byte of the card.
- **The successor-like card refuses by name.** Run 2: `--shapes succ.shapes` (blocks `template wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` and `template wsh(multi(2,@0,@2))`, each with `slots none`), plus `--keys @0 @1 @2`, `--role alice=creator:B,D,C --role bob=heir:D --seat-map B,D,C`, and the tip and network as above. It exited 1 with exactly: `mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept`. Run 3 added `--hot-cold-seed`, exited 0 and wrote the card. The kit's re-mint note reads "the consent flags (`--hot-cold-seed`)".
- **Root mode (the AT21 (2) case).** Run 5 was run 2 with `--root -` and FX1 on stdin. It read the root, printed "root 1's fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124", then exited 1 with the same refusal line as its last line. There was no root-refusal tail (in `mr-codec/src/error.rs` the tail covers only T6, T11m, the mask refusals, T20c and T20r) and no card.
- **The added shape on its own needs no flag.** Run 4 used one block, `template wsh(multi(2,@0,@1,@2))`. It exited 0 with no consent.

## 3. Option C: what `mr` would need, and what it would cost

**What `mr` has at step 7, where AT21 and AT18 print:**
- every card it was given, decoded (shapes with their slots, letters, rounds, hot entry, TLVs, S_total, horizon)
- the run's `--shapes` (the added shapes) and σ_base
- the run's tip, network, `--min-lead` and consent flags
- the letters the text assigns (<R>'s and the added seats')

**What it lacks:**
1. In the 8-shapes form, the successor's shapes. The user picks which shapes to keep. A superset evaluation over every chain shape plus the added ones would give a superset of the flags, and the unneeded ones would only be warned. That is workable, but it is a new rule.
2. The successor's tip. The successor is a later run, and `--accept-deadline`, `--accept-set-end`, `--accept-anchor` and the lock-up window tests depend on the tip. A flag printed at this tip can be missing at the later one, so C still needs a refusal path.
3. A keyless guardrail pipeline. Today the per-shape `Evaluator`s and `hot_cold_guard_card` (whose `same_seed` takes `SeatKey`s) are built in step 10, after the keys are read. C would need a step-7 preview over a synthetic successor card, with same-seed decided by letter and the room successor's card-wide fields (§5d *A room successor's card-wide fields*).

**Build cost:** that preview pipeline, a new command part ("after part 6") with its text in both AT18 forms and in AT21, and rows for each consent family in each form.

**Against the design:** §6 says "Every refusal below names its override flag and prints why it exists". A consent pre-printed into a command is given before the user reads why.

**Verdict on C:** it cannot be specified Sonnet-proof in r4, the last spec round. Each of points 1 to 3 is a new design decision, and that is where r4 Importants would come from. It needs J3 or later.

## 4. The pick: D, with replacement text

**Why D.** Every part of D's fill can be computed by the holder: the run's own command line, plus each card's kit re-mint note. The one case no fill can foresee, a need created by putting the shapes together, becomes a predicted, printed step. It uses the same consent exchange every first `create` has: the refusal names the flag and why, nothing is made, and the user adds the flag and runs the command again. No wrong card or seat binding is possible, because the clause adds no `--replace`, `--keys`, `--word1` or `--seat-map` item, and an unneeded flag changes no byte (measured above).

**Grade under the likelihood test: no finding.** It fails closed (runs 2 and 5). The printed text's outcomes are exactly those printed, and both runs are pinned by the rows. **Residual risk, said plainly:** an r4 reviewer who counts any first-run refusal of a printed command as "fails as printed" would grade it Important. If the owner holds that reading, only C satisfies it, and Q1 then freezes to a plan or J3 must-decide under the last-round rule.

**What changes:**
- **SPEC (Appendix A):**
  - status-block sentence S1
  - §5e opening S2
  - item 9 rewritten (S3)
  - the Q1 marker and paragraph deleted (S4)
  - AT21's clause S5
  - AT21's hot-source bullet S6, whose quoted last words become "…, and run the command again)"
  - AT18 line 4, slots form (S7a) and 8-shapes form (S7b)
  - Build impact (2) and (8) are unchanged, since "consent-flag clause (r3 I1)" stays true.
- **TRACE, by row (exact text in Appendix B, rules T0 to T7):**
  - The new clause text replaces the old in `fj2_at21_text`, `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`, `fj2_at18_slots_text` and `fj2_at18_eight_shapes`.
  - `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made` and `fj2_at18_hot_line` become two runs. The first has no consent flag and gives exit 1, with stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" and stdout holding no "card digest:". The second adds `--hot-cold-seed` and gives the row's old pinned exit 0 and output.
  - The fill notes of `fj2_at18_slots_runs` and `fj2_at18_eight_shapes` now say `--hot-cold-seed` is the one consent flag N0 or N8 was made with. Both still pass on the first run.
  - `fj2_at21_option2_runs`'s note now reads "(no consent flag: RBA's run and RB were given none, and RBR's shapes need none, so it passes at once)".
  - The Gate is cleared on all nine gated rows. `fj2_flag_root_letters_values` and `fj2_at21_cosigner_seat_ordinary` inherit `fj2_at21_text`'s text and get no other change.
  - The TRACE header sentence becomes "(2026-10-14; J2-OPEN-R3 Q1 on <DATE>, option D: spec §5e, *What J2 changes in §5d*, item 9)".
- **Machine check of this text.** `apply_d.py` (Appendix B, verbatim) asserts each old string matches exactly once and writes edited copies outside the worktree. On those copies, `python3 scripts/trace-quote-check.py --spec <copy> --trace <copy>` printed "3932 rows with a Quote column: 3311 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed", exit 0. Both diffs pass `git apply --check` at `33b2f6bb`. To apply: `python3 -I apply_d.py <outdir>`, then copy the two files over.

**Points not decided here:**
1. `<DATE>`, the owner's ruling date, appears in three places.
2. I did not confirm that J1's later-card kits (addenda, successors) print the re-mint note's consent list. §7's note is confirmed on a first card (run 3). If they do not, D still fails closed: a flag the user missed hits the predicted refusal.
3. The refusal text pinned for RH's and AHN0's successors comes from the code, not from a run. In `hot_cold_guard_card`, single-spending seats are sorted by seat, so @0 comes first, and the quorum hit for @0 is @0 itself. I measured it only on the RN+RS2A shape in key mode and in root mode, because J1 is unbuilt. It is the first refusal in each of those runs: the rows already pin that the same run with `--hot-cold-seed` exits 0, and the flag changes only that test.
4. The FOLLOWUPS entry `mr-fold-j2-r3-open-questions` needs closing, and that is the controller's job.

**Out of scope, for the controller to file (not graded here).** Because no chain-wide hot/cold check exists, the chain RS2 plus an option-(1) RS2A addendum leaves @0 spending alone on RS2 and sitting in a 2-of-2 on RS2A with no `--hot-cold-seed` consent anywhere. The guardrail's risk ("whoever holds its device holds that quorum key too") goes unconsented across a chain. This sits in J1's chain-wide checks, not in Q1.

## Appendix A: SPEC diff (option D), against `33b2f6bb`

```diff
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -9993,9 +9993,10 @@
 > `--replace @<p>` is a seed replacement, else AT80 fires at step 9 in
 > its parent-kept form (I2); its row-text Important (I3) is owed to the
 > build (FOLLOWUPS `mr-fold-j2-build`, not folded, the J2 last-round
-> rule). Open for the owner: J2-OPEN-R3 Q1 (which consent flags "…"
-> stands for; written as the recommended option B), marked `<!--
-> J2-OPEN-R3: Q1 -->` at its spot in §5e.
+> rule). J2-OPEN-R3 Q1 ruled (owner, <DATE>): option D, "…" takes
+> the consent flags the refused run was given and those a card it was
+> given was made with, and the printed clause says the successor may
+> still refuse by name for a flag no card needed (§5e item 9).
 > **Build
 > impact** (one `owed-to-build` line each in FOLLOWUPS
 > `mr-fold-j2-build`):
@@ -21793,8 +21794,8 @@
 §5d applies (`<x>` filled by `mr`, CAPITALS by the user, lists, seats,
 digests and set ids, quoted card strings). Rows keep the design note's
 names (AT15 … AT89). Every question J2 left open is ruled (owner,
-2026-10-14; the status block gives each ruling) but J2-OPEN-R3 Q1
-(*What J2 changes in §5d*, after item 9), open for the owner.
+2026-10-14, and J2-OPEN-R3 Q1 on <DATE>; the status block gives each
+ruling).
 
 **What J2 changes in §5d.** §5d is J1's text and stays as written; a
 build of J2 follows this section where it names a §5d sentence:
@@ -21829,45 +21830,32 @@
    backticks; a hot flag printed outside a whole command (AT18's line 3;
    §5d's AT80, AT81 and AT83) keeps its own pair. J3's AT47 follows this
    item.
-9. *The successor command*, *What "…" stands for* (review r3 I1): in a
-   command a §5e row prints (AT18's line 4, AT21's option (2)), "…" also
-   stands for each consent flag (`--hot-cold-seed`, `--accept-deadline`,
-   `--small-delta`, `--same-seed`, `--lockup-slot`, `--lockup-no-window`,
+9. *The successor command*, *What "…" stands for* (review r3 I1;
+   J2-OPEN-R3 Q1, option D): in a command a §5e row prints (AT18's line
+   4, AT21's option (2)), "…" also stands for each consent flag
+   (`--hot-cold-seed`, `--accept-deadline`, `--small-delta`,
+   `--same-seed`, `--lockup-slot`, `--lockup-no-window`,
    `--reorder-slot`, `--far-slot`, `--open-slot`, `--accept-set-end`,
-   `--accept-anchor`, `--heir-holds-hot-path`) that a card of this set
-   was made with or that the shapes this addendum was to add need, typed
-   as for any `create`: a successor runs the guardrails on every shape,
-   and the refused addendum run stopped before them.
-
-<!-- J2-OPEN-R3: Q1 -->
-**J2-OPEN-R3 Q1** (review r3 I1; not decided here). Item 9 above and
-the clause it adds to AT18's line 4 and AT21's option (2) are written
-as option B. Review r3's fix text (option A) has "…" stand for "each
-consent flag this set's first card was made with" and the clause read
-"(… also takes every consent flag, such as `--hot-cold-seed`, that this
-set's first card was made with)". User moment: Gina's addendum RS2A
-(TRACE; its shape `wsh(multi(2,@0,@2))`) is refused with AT21; its
-first card RN (`root_fixtures::j1()`) was made with no consent flag, so
-under A she adds none, and the successor AT21 (2) prints is refused,
-exit 1, "… pass `--hot-cold-seed` to accept": the added shape puts @0,
-which spends alone in RN's shape, in a quorum. RH's addendum (first
-card `j4()`) and AHN0 (first card HN) are the same, so under A three of
-the five run fills review r3 rewords ("`--hot-cold-seed` among them")
-are false. Options: (A) review r3's text, the first card's consent
-flags: those three rows add `--hot-cold-seed` as the run asks, and on
-such a set the command still fails as printed (closed: the refusal
-names the flag, nothing is made). (B) as written: the flags any card
-of this set was made with, and those the added shapes need; a user who
-cannot tell what the added shapes need learns it from the successor's
-refusal, which names the flag; copying a card's flags is safe, since
-an unneeded row consent or `--hot-cold-seed` is warned, never refused
-(today's `create`). (C) `mr` runs the consent guardrails over the
-successor's shapes before it prints AT18 or AT21 and prints each flag
-they need in the command (a new part after part 6), so the command
-runs as printed, at a build cost (step 7 would need the successor's
-seats and tip). Recommendation: B for J2 (every row decided; no wrong
-card: a missing flag is refused by name before anything is made), C
-filed for J3 if the owner wants the command whole.
+   `--accept-anchor`, `--heir-holds-hot-path`) that the refused run was
+   given or that a card it was given was made with (the kit notes'
+   re-mint note lists the consent flags each card's run was given, §7),
+   typed as for any `create`, and for no other consent flag. A flag the
+   successor does not need is warned ("… the flag changes nothing", "…
+   is not needed here") or taken in silence, never refused, and changes
+   no byte of the card (today's `create`). A successor holds every shape
+   on one card and runs the guardrails on them together (§6 *Per
+   shape*: `--hot-cold-seed` is card-wide), and the refused run stopped
+   at step 7, before its guardrails, so the successor may need a flag
+   that neither the run nor any card was given (as when an added shape
+   puts a seat that spends alone in another shape in a quorum). It then
+   refuses with that guardrail's own refusal (§6: it names the flag and
+   why), exit 1, in step 10 after the keys and any root are read, and
+   makes nothing; the printed clause says so, and says to add the flag
+   if the user accepts it and run the command again. `mr` prints no such
+   flag in the command: at step 7 it has not run the successor's
+   guardrails, the 8-shapes form's kept shapes are the user's choice,
+   and the successor runs at its own tip; and a consent is given after
+   its refusal has said why (§6).
 
 **Roots on a later card** (R-Q9, R-Q11; owner 2026-10-12, O22, O23;
 design note §3.3).
@@ -22128,8 +22116,12 @@
 predecessor's and each addendum's, in card seats) with the new person's
 seat added as seat @<s>, filled by the new root's child at <L+>; a room
 successor takes every shape from <file>, and one left out is dropped (…
-also takes every consent flag, such as `--hot-cold-seed`, that a card of
-this set was made with or that this addendum's shapes need)".
+also takes every consent flag, such as `--hot-cold-seed`, that this run
+was given or that a card it was given was made with, as each card's kit
+notes list them; the successor holds every shape on one card and checks
+them together, so it may still refuse for a flag no card needed: that
+refusal names the flag and why and makes nothing; add the flag if you
+accept it, and run the command again)".
 - <n> is 1 (the first `--root -`); <card strings> and <chain flags> are
   §5d's (*The successor command*, Inputs), and option (1)'s command
   gains " `--network <net>`" when the run's network is not main and,
@@ -22200,8 +22192,8 @@
   letters*), AT17 for the first seat the addendum run adds prints in
   place of AT21 (an addendum then cannot add a seat either way).
 - **The hot source line.** When `@<h>` is in <seats>, "; " and H-S's
-  source line in its new-root form follow the line's last words ("… or
-  that this addendum's shapes need)"); when the command carries H-R,
+  source line in its new-root form follow the line's last words ("…, and
+  run the command again)"); when the command carries H-R,
   AT18's hot line has given H-R's source line already.
 - Option (2)'s command's "…" is §5d's, with item 9 of *What J2 changes
   in §5d*.
@@ -22377,14 +22369,22 @@
    addendum's, in card seats) and the shapes this addendum was to add; a
    room successor takes every shape from <file>, and one left out is
    dropped (… also takes every consent flag, such as `--hot-cold-seed`,
-   that a card of this set was made with or that this addendum's shapes
-   need).", or, in the 8-shapes form, ", <file> holding at most 8
+   that this run was given or that a card it was given was made with, as
+   each card's kit notes list them; the successor holds every shape on
+   one card and checks them together, so it may still refuse for a flag
+   no card needed: that refusal names the flag and why and makes
+   nothing; add the flag if you accept it, and run the command again).",
+   or, in the 8-shapes form, ", <file> holding at most 8
    shapes, in card seats: the shapes of this set's chain you keep (the
    predecessor's and each addendum's) and the shapes this addendum was
    to add; a room successor takes every shape from <file>, and one left
    out is dropped (… also takes every consent flag, such as
-   `--hot-cold-seed`, that a card of this set was made with or that this
-   addendum's shapes need)."
+   `--hot-cold-seed`, that this run was given or that a card it was
+   given was made with, as each card's kit notes list them; the
+   successor holds every shape on one card and checks them together, so
+   it may still refuse for a flag no card needed: that refusal names the
+   flag and why and makes nothing; add the flag if you accept it, and
+   run the command again)."
 5. "Or start a new seed set with new seeds, giving every card of this set
    as `--sibling`. Never make a new first card from these seeds at round
    0: it repeats this set's keys".
```

## Appendix B: apply_d.py (verbatim; the TRACE replacement text, machine-checked)

```python
"""Apply option D's text to scratch copies of SPEC and TRACE (never the worktree).

Every replacement asserts its old text occurs exactly once.
"""
import pathlib
import sys

WT = pathlib.Path("/scratch/code/shibboleth/mr-fold-j2/design")
OUT = pathlib.Path(sys.argv[1])
spec = (WT / "SPEC_refugium_mr1.md").read_text()
trace = (WT / "TRACE_mr_v0_1.md").read_text()


def rep(text, old, new, what):
    n = text.count(old)
    assert n == 1, f"{what}: old text found {n} times"
    return text.replace(old, new)


# ---- SPEC ----------------------------------------------------------------
spec = rep(spec,
    """rule). Open for the owner: J2-OPEN-R3 Q1 (which consent flags "…"
> stands for; written as the recommended option B), marked `<!--
> J2-OPEN-R3: Q1 -->` at its spot in §5e.
""",
    """rule). J2-OPEN-R3 Q1 ruled (owner, <DATE>): option D, "…" takes
> the consent flags the refused run was given and those a card it was
> given was made with, and the printed clause says the successor may
> still refuse by name for a flag no card needed (§5e item 9).
""", "S1 status block")

spec = rep(spec,
    """Every question J2 left open is ruled (owner,
2026-10-14; the status block gives each ruling) but J2-OPEN-R3 Q1
(*What J2 changes in §5d*, after item 9), open for the owner.
""",
    """Every question J2 left open is ruled (owner,
2026-10-14, and J2-OPEN-R3 Q1 on <DATE>; the status block gives each
ruling).
""", "S2 section opening")

i9_start = spec.index("9. *The successor command*, *What \"…\" stands for* (review r3 I1)")
i9_end = spec.index("**Roots on a later card**")
old_i9 = spec[i9_start:i9_end]
assert "<!-- J2-OPEN-R3: Q1 -->" in old_i9 and old_i9.count("\n\n") == 2, "S3/S4 span"
new_i9 = """9. *The successor command*, *What "…" stands for* (review r3 I1;
   J2-OPEN-R3 Q1, option D): in a command a §5e row prints (AT18's line
   4, AT21's option (2)), "…" also stands for each consent flag
   (`--hot-cold-seed`, `--accept-deadline`, `--small-delta`,
   `--same-seed`, `--lockup-slot`, `--lockup-no-window`,
   `--reorder-slot`, `--far-slot`, `--open-slot`, `--accept-set-end`,
   `--accept-anchor`, `--heir-holds-hot-path`) that the refused run was
   given or that a card it was given was made with (the kit notes'
   re-mint note lists the consent flags each card's run was given, §7),
   typed as for any `create`, and for no other consent flag. A flag the
   successor does not need is warned ("… the flag changes nothing", "…
   is not needed here") or taken in silence, never refused, and changes
   no byte of the card (today's `create`). A successor holds every shape
   on one card and runs the guardrails on them together (§6 *Per
   shape*: `--hot-cold-seed` is card-wide), and the refused run stopped
   at step 7, before its guardrails, so the successor may need a flag
   that neither the run nor any card was given (as when an added shape
   puts a seat that spends alone in another shape in a quorum). It then
   refuses with that guardrail's own refusal (§6: it names the flag and
   why), exit 1, in step 10 after the keys and any root are read, and
   makes nothing; the printed clause says so, and says to add the flag
   if the user accepts it and run the command again. `mr` prints no such
   flag in the command: at step 7 it has not run the successor's
   guardrails, the 8-shapes form's kept shapes are the user's choice,
   and the successor runs at its own tip; and a consent is given after
   its refusal has said why (§6).

"""
spec = spec[:i9_start] + new_i9 + spec[i9_end:]

CL_OLD_AT21 = """and one left out is dropped (…
also takes every consent flag, such as `--hot-cold-seed`, that a card of
this set was made with or that this addendum's shapes need)"."""
CL_NEW_AT21 = """and one left out is dropped (…
also takes every consent flag, such as `--hot-cold-seed`, that this run
was given or that a card it was given was made with, as each card's kit
notes list them; the successor holds every shape on one card and checks
them together, so it may still refuse for a flag no card needed: that
refusal names the flag and why and makes nothing; add the flag if you
accept it, and run the command again)"."""
spec = rep(spec, CL_OLD_AT21, CL_NEW_AT21, "S5 AT21 clause")

spec = rep(spec,
    """follow the line's last words ("… or
  that this addendum's shapes need)"); when""",
    """follow the line's last words ("…, and
  run the command again)"); when""", "S6 hot source bullet")

spec = rep(spec,
    """   dropped (… also takes every consent flag, such as `--hot-cold-seed`,
   that a card of this set was made with or that this addendum's shapes
   need).", or, in the 8-shapes form,""",
    """   dropped (… also takes every consent flag, such as `--hot-cold-seed`,
   that this run was given or that a card it was given was made with, as
   each card's kit notes list them; the successor holds every shape on
   one card and checks them together, so it may still refuse for a flag
   no card needed: that refusal names the flag and why and makes
   nothing; add the flag if you accept it, and run the command again).",
   or, in the 8-shapes form,""", "S7a AT18 slots form")

spec = rep(spec,
    """   out is dropped (… also takes every consent flag, such as
   `--hot-cold-seed`, that a card of this set was made with or that this
   addendum's shapes need).\"""",
    """   out is dropped (… also takes every consent flag, such as
   `--hot-cold-seed`, that this run was given or that a card it was
   given was made with, as each card's kit notes list them; the
   successor holds every shape on one card and checks them together, so
   it may still refuse for a flag no card needed: that refusal names the
   flag and why and makes nothing; add the flag if you accept it, and
   run the command again).\"""", "S7b AT18 8-shapes form")

assert "J2-OPEN-R3" not in spec.replace("J2-OPEN-R3 Q1 ruled", "").replace(
    "J2-OPEN-R3 Q1 on <DATE>", "").replace("J2-OPEN-R3 Q1, option D", ""), "leftover J2-OPEN-R3"

# ---- TRACE ---------------------------------------------------------------
CL_OLD = ("(… also takes every consent flag, such as `--hot-cold-seed`, that a card "
          "of this set was made with or that this addendum's shapes need)")
CL_NEW = ("(… also takes every consent flag, such as `--hot-cold-seed`, that this run "
          "was given or that a card it was given was made with, as each card's kit notes "
          "list them; the successor holds every shape on one card and checks them together, "
          "so it may still refuse for a flag no card needed: that refusal names the flag and "
          "why and makes nothing; add the flag if you accept it, and run the command again)")
assert trace.count(CL_OLD) == 5, trace.count(CL_OLD)
trace = trace.replace(CL_OLD, CL_NEW)

HC = ("\"mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum "
      "at seat @0: whoever holds its device holds that quorum key too; pass "
      "`--hot-cold-seed` to accept\"")

trace = rep(trace,
    "the line ending there; RS2A without `--card RN`",
    "the line ending there; RS2A without `--card RN`", "T0 anchor")

trace = rep(trace,
    "\"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` among them: the tip, "
    "`--role alice=creator:C --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 "
    "@1=H1r2`, the sibling answer, and `--hot-cold-seed`, which RS2A's shape needs: it "
    "puts @0, which spends alone in RN's shape, in a quorum), stdin "
    "`root_with_letters(\"E\")`: exit 0;",
    "\"…\" as §5d and §5e item 9 list it: the tip, `--role alice=creator:C --role "
    "bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the sibling answer, and "
    "no consent flag, since RS2A's run, RS2 and RN were given none), stdin "
    "`root_with_letters(\"E\")`: exit 1, stderr's last line exactly " + HC +
    " (the clause's refusal: RS2A's shape puts @0, which spends alone in RS2's shape, in "
    "a quorum), stdout holds no \"card digest:\"; then (the clause: add the flag and run "
    "the command again) the same with `--hot-cold-seed` added, stdin "
    "`root_with_letters(\"E\")`: exit 0;", "T1 fj2_at21_no_live_root_seat")

trace = rep(trace,
    "and \"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` among them (the added "
    "shape puts @0, which spends alone in J1_TEMPLATE, in a quorum), and neither seed "
    "<P'> nor the new child's records: exit 0",
    "and \"…\" as §5d and §5e item 9 list it (no consent flag: the addendum run and RH "
    "were given none), and neither seed <P'> nor the new child's records: exit 1, "
    "stderr's last line exactly " + HC + " (the clause's refusal: the added shape puts "
    "@0, which spends alone in J1_TEMPLATE, in a quorum), stdout holds no \"card "
    "digest:\"; then the same with `--hot-cold-seed` added: exit 0", "T2 fj2_at21_hot_parent_root_made")

trace = rep(trace,
    "(no consent flag: RB was made with none and RBA's shape needs none)",
    "(no consent flag: RBA's run and RB were given none, and RBR's shapes need none, "
    "so it passes at once)", "T3 fj2_at21_option2_runs")

trace = rep(trace,
    "\"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` among them (the tip, N's "
    "roles with `--role dan=cosigner:G`, `--no-other-cards-on-these-paths`, `--keys "
    "@0=B0r1 @1=C1r1 @2=F2r1` as line 2 asked, `--hot-cold-seed`, which N0 was made with)",
    "\"…\" as §5d and §5e item 9 list it (the tip, N's roles with `--role "
    "dan=cosigner:G`, `--no-other-cards-on-these-paths`, `--keys @0=B0r1 @1=C1r1 "
    "@2=F2r1` as line 2 asked, and `--hot-cold-seed`, the one consent flag N0 was made "
    "with; AN0's run was given none)", "T4 fj2_at18_slots_runs")

trace = rep(trace,
    "\"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` among them (N8 was made with it)",
    "\"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` its one consent flag (N8 was "
    "made with it; AN8's run was given none)", "T5 fj2_at18_eight_shapes")

trace = rep(trace,
    "\"…\" as §5d and §5e item 9 list it, `--hot-cold-seed` among them (A.shapes puts "
    "@0, which spends alone in J1_TEMPLATE, in a quorum; HN was made without it): exit 0, AT77",
    "\"…\" as §5d and §5e item 9 list it, no consent flag among them (HN0 and AHN0's run "
    "were given none): exit 1, stderr's last line exactly " + HC + " (the clause's "
    "refusal: A.shapes puts @0, which spends alone in J1_TEMPLATE, in a quorum), stdout "
    "holds no \"card digest:\"; then the same with `--hot-cold-seed` added: exit 0, AT77",
    "T6 fj2_at18_hot_line")

trace = rep(trace,
    """The owner ruled every J2 open question
(2026-10-14) but J2-OPEN-R3 Q1 (spec §5e, *What J2 changes in §5d*,
after item 9: which consent flags "…" stands for in AT18's line 4 and
AT21's option (2)), open for the owner; the rows it touches name it in
their Gate, and are written as its option B.""",
    """The owner ruled every J2 open question
(2026-10-14; J2-OPEN-R3 Q1 on <DATE>, option D: spec §5e, *What J2
changes in §5d*, item 9).""", "T7 header")

n_gate = trace.count("| J2-OPEN-R3 Q1 |")
assert n_gate == 9, n_gate
trace = trace.replace("| J2-OPEN-R3 Q1 |", "| |")
assert "J2-OPEN-R3" not in trace.replace("J2-OPEN-R3 Q1 on <DATE>", ""), "leftover in TRACE"

OUT.mkdir(parents=True, exist_ok=True)
(OUT / "SPEC_refugium_mr1.md").write_text(spec)
(OUT / "TRACE_mr_v0_1.md").write_text(trace)
print("applied: S1-S7, T0-T7, 9 gates")
```

Author: Opus, high.
