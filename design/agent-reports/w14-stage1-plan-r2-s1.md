plan-r2-s1: 0C/1I/1M/1N

# W-14 stage 1 build plan, review r2, slice S1 (§1-4, Steps 0-1, §8)

Reviewer: Opus, slice S1 of `briefs/w14-stage1-plan-r2-slices.md`.
Artifact: `design/PLAN_build_w14-stage1.md` at `8af937ce` (plan
`1e4eb8b4`, plan-owned edits `497d8f43`, fold r1 `d72f6799`, author
Opus xhigh), branch `plan/w14-stage1`. Read-only: nothing tracked was
edited or committed. No replay. I probed the controller replay's GREEN L
`d72d8a5f` (Steps 1-6 are unchanged by the fold, so its `crates/` is the
build's) in two detached scratch worktrees under
`/scratch/cache/w14s1-plan-r2-s1/`. Both worktrees are removed.
**Cleanup owed:** the `rm -rf` hook blocked removing
`/scratch/cache/w14s1-plan-r2-s1` (4 MB) and the targets
`/scratch/cache/w14s1-plan-r2-s1-target` and `…-target2` (4.8 GB each).

## Verdict

One Important, the brief's open point (item 4): r1 M7's Minor grade
rests on a false sentence. Under the bare union AT28 prints a command
that exits 2 as printed, so r1 M7 fails RULES' likelihood condition (2).
Otherwise the RED commit is sound: all 53 named mutations applied kill
every row naming them, and the input-comparing tools
(`stage1rebase.py`, `stage1steps.py`, the corpus hash, the guards) each
fail when their inputs disagree.

## Important

**I-1 [plan] (and [plan-owned edit] in its FOLLOWUPS disposition): §3.2
and §3.3 say r1 M7 leaves "no printed command fails as printed"; AT28
prints one that exits 2.**

Location: §3.2 L347-351 ("**None.** … met no point where the frozen
spec is silent or contradicts itself"); §3.3 L363-369 ("… AT28's
"never" under the bare union (r1 M7) … each fail closed: … and no
printed command fails as printed (RULES' likelihood test)"); §3.3 row
`| r1 | M7 |` (L376); FOLLOWUPS `w14-stage1-spec-r1-deferred-minors`
**Dispositions** "M7 stays Minor" (`497d8f43`).

Scenario: two-root set R3 (root 1 B,C,D,G,H; root 2 E,F); an addendum
run given the bare union `--root-letters B,C,D,E,F,G,H`, either typed
by the holder instead of the line's two values, or copied as printed
from a pre-stage-1 kit's later-card line (fold J printed the union, and
walk 2b keeps one-letter roots' children, so such a kit stays valid; S3
r1; RF L97 says none exists for real). `create` reads it as root 1
(§5e) and prints AT28: "… with root 1's plate, `mr child --check
--network testnet --letters B,C,D,E,F,G,H <card> --card "<R3>"`; each
run must pass. If a run fails, a key was exported with a passphrase or
from another seed: export it again with none and run `create` again …".

Shown with the built `mr` (L; row `w14s1_at28_root_off_card_not_named`
run with its AT28 line, command, exit code and stderr printed): the
command, run as printed with root 1's plate (FX3), exits **2**: "mr:
this root's mask does not list E: this root makes only letters B, C, D,
G and H, fixed in its words. For a new person, make an ordinary seed at
a letter no card of this set uses … add it with `mr create
--addendum-to`"; with root 2's plate (FX4) also exit 2 ("… does not
list B"). The row itself pins `exit(&o, 2)`. G31 ("…; this set has 1
root. If the line …") catches the first way in only; on the second the
line matches G31.

Grade: RULES' likelihood test needs all three conditions, and (2) "no
command the spec or a kit prints fails as printed" fails; "a printed
command that fails stays C or I however rare". The advice lens fails
too: AT28's remedy (re-export, run `create` again with the same values)
loops, and `mr child`'s tells the holder to make a new person's seed.
The new card's later-card line records one root, so every later card
copying it as printed and keeping a root-made seat meets the same AT28. It fails closed (no wrong card, binding
or address): I, not C. The spec contradicts itself here (§5e L22845
"so AT28 never names a run that fails as printed" against L22848 and
TRACE's row, "exits 2 … the documented limit"), which §3.2 says the
plan never met; and the build cannot detect the case (no card records
a root's letters, O29). So the plan owes a W14S1-PLAN-OPEN question,
not a re-park.

Fix text:
1. §3.2: replace "**None.** The plan's authors met no point … `0` is
   expected." with: "**W14S1-PLAN-OPEN Q1** (r1 M7; plan review r2 S1
   I-1). Spec §5e says AT28 \"never names a run that fails as printed\"
   (L22845). But when the bare list is given for a set of two or more
   roots, AT28 names root 1 alone with every root's letters, and that
   command exits 2 with either plate (row
   `w14s1_at28_root_off_card_not_named`, measured). AT28's remedy and
   `mr child`'s exit-2 text then misdirect. The build cannot tell this
   case apart (no card records a root's letters, O29). Options: (a) a
   spec erratum, built in stage 1: when `--root-letters` is the bare
   list, AT28 and the successor's root rehearsal line end with \"(this
   run read `--root-letters` as one root: if the line \"later cards …\"
   in the kit notes of this set's newest card gives `<n>:` values, stop
   and run `create` again with them as printed)\", and §5e's \"never\"
   reads \"never, for the values the later-card line prints\"; or (b) an
   architect ruling that a check refusing a holder's own miscopied value
   is not \"fails as printed\" under RULES' condition (2), so r1 M7 stays
   Minor and the W-14 stage 2 spec qualifies \"never\". The build does
   not start until Q1 is answered. Step 0 counts the answered markers:
   `1` is expected." In step 0's Expected (L916), change "`0` (each
   answered question's marker line" to "`1` (each answered question's
   marker line".
2. §3.3 L363-369: drop "AT28's "never" under the bare union (r1 M7)," from
   the list, and append: "r1 M7 does not pass that test: under the bare
   union, AT28's printed command exits 2 as printed (plan review r2 S1
   I-1). It is W14S1-PLAN-OPEN Q1 (§3.2)."
3. §3.3 row `| r1 | M7 |` and the FOLLOWUPS disposition: "per
   W14S1-PLAN-OPEN Q1 (§3.2): (a) built here with its erratum, or (b)
   re-parked to the W-14 stage 2 spec".

## Item 1: named mutations (53 applied, 110 rows run, 95 not sampled in r1)

Each applied alone at L (old text asserted on the named line), the rows
naming it in §4.3 run by exact name (`--no-fail-fast`), then reverted.
Every row FAILED under every one, no compile error, no row missing:
walk 2b A.M1 (all 26 rows naming it: the codec vectors, the two
`w14s1_child_*` rows, `fi4`, the 5 `fx_export_*`); horizon X.11 (2 corpus gates) and A-F1
(one byte appended to `m10a_c1_vec_creator_ABH.json`:
`w14s1_hdr_cards_unchanged_at_31_or_less` fails); `--letters` C.E-C.K
(with X.10's row), P.28, X.1; `create --root-letters` P.2, P.10/P.19,
P.11/P.22, P.12/P.23, P.14, P.18, P.20/P.21, P.24/P.25, P.26/P.27, P.29,
K.6/K.19, K.7/K.15, K.8-K.11/K.16, K.13/S.F, K.14, K.17, K.18, S.A, S.B,
S.D, S.E; `mr lost-or-stolen` and the pages V.3-V.10 (with V.11,
V.15-V.18), V.13/V.14, X.2, X.3, X.4, X.7, X.9; the later-card line and
the guards K.12, K.20, G.2-G.4's text leg (`error.rs:682`, 3/3). With
r1's, every one of §4.3's 178 rows has run under a named mutation (r1
ran `w14s1_lost_root_letters_values` under P.9, V.1's change).

My own, aimed at each rule's defect: `bip85.rs:231` `ent[0] >> 4` ->
`ent[0] & 15` kills 32 of 33 W rows (survivor G18's coin row, refused
before the loop); `header.rs:1267` `y <` -> `low < HORIZON_MIN` kills
`w14s1_hdr_horizon_too_small_after_high_bit` and 8 more H rows; G31's
count (`chain_text.rs:2021`) -> `1` kills `w14s1_g31_printed_back`; the
later-card line's count (`error.rs:848`) -> `1` kills
`w14s1_later_card_line_root_run` and `…_later_card` (the three one-root
rows survive, as they should).

## Item 2: inputs, orders, agreement legs

- **Inputs:** every input the rules name has a leg (the `--root-letters`
  parser's taken and refused forms, `none` in each case and place,
  `15:`; `--grown`'s three `none` forms, three refused values, the
  repeat, a first card; the horizon 11 … 63 both ways, 64 on writing,
  `create` and `upgrade`, 0/10 refused, 32/42 through the high bit, the
  cut headers), except r1 M3's "no sign" (deferred).
- **Orders:** each adjacent pair of refusals 1 > 2 > 3 > 4; T25 before
  rule 1 (CLI and library); the required refusal before the `--grown`
  repeat; `mr lost-or-stolen`'s rule 1 before the repeat before `--held
  x` and AT33. r1 M1's two unpinned orders stay deferred. Probed with
  the built `mr`, "before any card is read": with an unreadable
  `--addendum-to` card, rule 1, rule 2 and the repeat each print their
  text (exit 2), the card's error only without them (exit 1); built
  right, unpinned, r1 M1's class.
- **Agreement checks, each disagreeing leg fails:** AT87c (`2:E,F,J`,
  exit 1); the lone `1:` value in `mr lost-or-stolen`; `mr child`'s
  "its fingerprint is this root's child <M>" (`fi_mr_child_per_seat_lines`'
  swapped leg); the guards' text legs; X.11, A-F1; `stage1rebase.py`
  (one byte appended to `fj2_base/runs.json`: exit 1, the file and both
  SHA-256s named); `stage1steps.py` on synthetic logs (a W row failing
  at W, an outside test failing, a missing row: `step-FAIL`; an L row
  failing at W: `step-ok`; its regex reads all 178 rows).

## Item 3: re-capture and the 12

Step 1.3 is still §11.1's recipe word for word (r1; unchanged by the
fold). It is one block that sets `B` and `W` and runs its clones in
subshells, so the fold's fresh-shell `set -u` rule changes nothing.
`stage1rebase.py` prints "stage1rebase: 4 bases match; fj1_guard.rs: 18
values walk 2b's" (exit 0 at L). No R block edits the 12; their homes
C/P match §11.1 items (5)/(6). All 74 W14S1 TRACE rows are in §4.3, and
each of the 178 rows has exactly one `fn` at L.

## Item 4: §3

D1-D16 unchanged since r1 (checked against the spec there); the
card-read probe agrees with D9. §3.3's dispositions each name an owner.
The open point is I-1.

## Re-grades (RULES)

The fold changed S1 text at §1 L96-99 (S4 N-2's sentence) and §3.4
L424-431. **S4 N-2** stays a Nit (step 9 L4921 puts the rev move in the
coordinator's landing; no step has the implementer bump it). The
duplicate groups **S1 M4** and **S1 M5** stay Minor: their text (L883,
L887, L76) is unchanged; the fold's §5 sentence (L856-864) runs `sh`
blocks and the template is `text`; every step's block names
`design/w14-tools/stage1steps.py`, and step 8 uses
`build/w14-stage1-manual`. **S1 M2 = S3 M1** is unchanged. None becomes
C or I.

## Minor

**M-1 [fold r1] FOLLOWUPS `w14-stage1-plan-r1-deferred-minors` is owned
by "the W-14 stage 1 build", but no step of the plan acts on it.**
`grep -n plan-r1-deferred design/PLAN_build_w14-stage1.md` prints
nothing. So §3.3's "Every open deferred-minor the stage 1 build owns,
decided … (none left ownerless)" no longer holds. The entry's 24 items
would be overdue when the build closes (per-phase burndown), and most
of them name plan text that the build only follows. Fails nothing: no
output or command depends on it. Fix: change the entry's **Owning
phase** to "the W-14 stage 2 plan (its authors re-read each item; the
stage 1 build does not act on it)", and add §3.3 row `| plan r1 | all |
re-parked: the W-14 stage 2 plan (FOLLOWUPS
w14-stage1-plan-r1-deferred-minors) |`.

## Nit

**N-1 [plan]** §4.5 **V.12** reads only "lost_text.rs:606". That line
carries two different named mutations, V.5's ("run this again adding
the") and S.E's ("newest card"), so the entry does not say which one
its seven rows were measured under. Fix: "V.12 lost_text.rs:606 (as
V.5)", or the text.

## Out of slice (ungraded)

- `mr lost-or-stolen root` given a dropped root value (a lone `1:` for a
  two-root set) marks fewer seats compromised, and that path has no
  catch: `create` prints G31, `mr lost-or-stolen` prints nothing like
  it. The spec settles this (§5e, "not detectable"; the row's
  disagreeing leg pins it); S3/S4's case table.
