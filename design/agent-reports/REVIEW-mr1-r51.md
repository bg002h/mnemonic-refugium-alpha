# REVIEW-mr1-r51: adversarial re-review of the r50 fold (ef84ad7 vs a6b7d3d)

Scope: `design/SPEC_refugium_mr1.md` at `ef84ad7`, diff against `a6b7d3d`
(the fold of `REVIEW-mr1-r50.md` into the E35–E37 errata fold). Line
numbers are at `ef84ad7`. Whole spec scanned for "already past",
"within `--min-lead`", "closer than", "less than `--min-lead`", "at least
`--min-lead`", the first receivable epoch, the deadline guardrail, last
hand-out tip, far-lock t*, `current`'s lead rule, and every kit-note
placement.

**Counts: 0 Critical, 0 Important, 2 Minor, 6 Nit.**

## Per-finding verification of r50

- **I-1 (fixed).** The lead-0 seam is closed and every lead rule now
  agrees on "a lock at least `--min-lead` after the tip passes":
  - first receivable epoch, L3715–3718 ("at least `--min-lead` after the
    tip");
  - deadline guardrail, L6664–6666 ("already past or closer than
    `--min-lead`"): at lead 0 a lock at the tip is neither (not before the
    tip; distance 0 is not < 0), so it passes;
  - *Ranges and bounds*, L6963–6967 (new rule); last hand-out tip,
    L6955–6957 and L6521–6523 ("earliest lock less `--min-lead`" / "at
    least `--min-lead` after t");
  - far-lock t*, L6622–6630: "e − 1 is not receivable at the tip, so some
    `D_k(e − 1) − L` lies before it" is still strict under "at least",
    and the "supremum never reached" remark still holds;
  - `current`, L8144 ("at least L away"); §7 r22 N5, L7164 ("less than
    `--min-lead` after the tip").
  - `--min-lead 0` is admitted (L6544–6545).
  E36 heir-vector reachability: at `--time 1787000000`, Δ 87,000,000,
  lead 0, D(0) = 1.7e9 is before the tip, D(1) = 1,787,000,000 = tip
  ≥ tip + 0, so epoch 1 is first receivable, the guardrail passes, no
  `--accept-deadline` is needed. The reorder/open range at epoch 1
  collapses to the single deposit at the tip (slot 0's last hand-out tip
  = D(1) − 0 = tip), so the `older()` alone decides: `older(2400)`
  (2400·660 = 1,584,000 > 1,330,560) passes, `older(2000)` (1,320,000)
  and `older(2016)` (tie, closed) are refused. D(5) = 2,135,000,000 ≥
  tip + 10 y = 2,102,576,000 and ≤ 0x7FFF_FFFF, so no `--accept-set-end`.
  The §6 2016·ρ block-cancel vector (L6503–6509) reaches the same way.
- **I-2 (fixed).** §5a L3957–3961 no longer implies every removal is
  safe; the example is right by miniscript typing (`or_i` is d only
  through its d child `pk(A)`; the survivor `and_v(v:pk(B),pk(C))` is not
  d; `or_d`'s X needs Bdu). The refused-removal vector is restored in the
  list (L4067–4073), parentheses balance (the list's "(including" closes
  at "`m3_walk_vec_c_andor_x`)"), and build impact (6) records it as a
  divergence from the build default. `mr units` marking is backed by
  L3972–3973.
- **M-1 (fixed).** L6259–6264 now says the hot/cold `after()` is past at
  the tip because the one-template test reads the template.
- **M-2 (fixed by explicit statement).** L4626–4633 keeps the 660 s
  choice and says the printed date is that path's own. Acceptable as a
  *default*; the understatement is bounded (the other path reads earlier
  only when its 540 s reading is under the chosen one's), and it errs
  toward a later date in an heir's kit note, which is low risk. See N-4
  for the rationale wording.
- **M-3 (partly fixed).** See M-2 below.
- **N-1…N-4 (fixed).** N-3's print is L6673–6674; N-4 at L1888 and L4850.

**Upgrade sweep at L6678 ("past or within `--min-lead`"), the question
asked:** it is a boundary contradiction, graded Minor (M-1 below), not
Important: it changes an informational `upgrade` message only (the card
is issued either way), and the guardrail it disagrees with is stated
correctly.

---

## Minor

### M-1 (L6676–6683): the upgrade sweep's trigger disagrees with the guardrail at the boundary, and its "spendable now" is false inside the lead

The spec defines "within" as **closed** (L6240–6246: "within the
threshold" is "at most the threshold"). Read that way, "when any (0, 0)
deadline is past or within `--min-lead`" fires for a deadline exactly
`--min-lead` after the tip, and under `--min-lead 0` for a deadline
exactly at the tip. Both of these pass the deadline guardrail by
L6963–6967. The fold aligned §7's r22 N5 sentence (L7164, "less than
`--min-lead` after the tip") but left this one.

The message also says "every coin at (0, 0) is spendable by the heir path
now". That is untrue for any deadline still ahead of the tip, and at
least 1 day ahead at the default lead. This predates the fold, but the
sentence is the one being touched. Even a time lock exactly at the tip is
not yet final (L8755–8756: `nLockTime` must be below the tip's median
time past).

**Fix.** Replace "so when any (0, 0) deadline is past or within
`--min-lead`, `upgrade` says plainly that every coin at (0, 0) is
spendable by the heir path now" with:

> so when any (0, 0) deadline is before the tip or less than
> `--min-lead` after it (§6 *Ranges and bounds*), `upgrade` says plainly
> that every coin at (0, 0) is spendable by the heir path now, or from
> <date> for a deadline not yet past

### M-2 (L7653–7665): the placement rule's exclusion clause is not exhaustive, so many kit-note lines are neither ordered nor excluded

The clause "Kit-note lines placed elsewhere (§5c's hot-child, heir and
hot-device lines, and this section's `--retire-child`, `--hot-on` and
device lines) are not ordered by this rule" reads as a closed list. It
omits kit-note lines the spec defines elsewhere:

- §3's two lines, "set id <id>" and the card-digest line (L3197–3199);
- §1a's seed-language lines for every kit that holds the seed
  (L2103–2108, L2155–2157) and the passphrase-test line (L2207–2211);
- §5c's non-English 128-word block print (L4225–4226) and the
  extra-plate lines in the creator's kit (L4757–4762);
- the bundle-list "cannot restore" lines (§5c L4861–4864, and this
  section's own L7413–7415);
- the spending-cost and migrate-on-spend items, which sit in the same
  list after the sibling lines (L7652–7653) with no stated kit or place.

A port cannot tell whether any of these must sit before or after the block
table, or between the ordered lines. Two smaller gaps in the same clause:

- "the §1a lines" does not say which lines it means. The list has two
  §1a-tagged groups: the language consent, plate-check and rehearsal
  lines (L7610–7612) and the secrets/stored-apart lines (L7622–7623).
  Only the second follows the cap.
- Build impact (8) (L1920–1927) inherits the same scope.

**Fix.** Replace the last sentence with:

> Every other kit-note line, wherever it is defined (e.g. §3's set-id
> and digest lines, §1a's seed-language and passphrase lines, §5c's
> word-block, extra-plate, bundle-list, hot-child, heir and hot-device
> lines, and this section's spending-cost, migrate-on-spend,
> `--retire-child`, `--hot-on` and device lines), is not ordered by this
> rule, except that none is placed between two lines it orders.

Then change "and the §1a lines" to "and the §1a lines (the secrets on no
plate and the plates stored apart)".

---

## Nit

- **N-1 (L1904–1906 vs L1909–1912):** build impact (5) repeats (3) ("a lock exactly at the tip under `--min-lead 0` passes the guardrail"). Merge (5) into (3), keeping the "a build that refuses 'at or before the tip' differs" clause.
- **N-2 (L6965–6966):** "(it opens for a deposit at the tip, not before it)" is loose for a time lock. An `after(T)` with T equal to the tip's median time past is not yet final (BIP 113, L8755–8756). Write "(it is not yet past at the tip)" or drop the parenthetical.
- **N-3 (L6673–6674):** "(≥ <lead>)" does not give the unit or form. Say "<lead> being the `--min-lead` in force, in days (e.g. "(≥ 30 days)", "(≥ 0 days)")".
- **N-4 (L4629–4632):** "so the note names the path those tests measured" overstates the link. The rerun and the hot-path warning decide whether the branch is open; they do not pick a path. Write "so the choice uses the one rate the slot-0 tests use".
- **N-5 (L3826–3827):** "restoring the split's own type" still says what I-2 now qualifies at L3957. Add "(its basic type; a property the parent needs, such as d, can be lost, and the row check then refuses, below)".
- **N-6 (L1929–1930):** the r50 fold paragraph says "all folded, not re-reviewed". Update it to "reviewed at r51" when this report is folded.

## Whole-spec contradiction scan

Other than M-1, no contradiction was found between the lead rules. The
lock-up window at lead 0 (L6589–6592, "at least `--min-lead` before") and
the far-lock worst phase (L6622–6630) stay consistent with "at least".
The E35 status sentence (L1854–1855: every-kit lines after the consent
lines and before the block table) remains true under the new placement
rule. No owner ruling is contradicted.
