# REVIEW-mr1-r116 — how far create checks (guard horizon)

Scope: `git diff 384a9a1d..HEAD -- design/SPEC_refugium_mr1.md` (commits
667ed60d, 1b97f4d8). Read against `/mnt/project-files/perf/PROPOSAL_guard_horizon.md`,
the recon (`scratchpad/guard/RECON.md`) and the build at
`origin/claude/project-thread-o0042a` (c80fde74). Line numbers are HEAD's.

Counts: C / I / M / N = 0 / 3 / 6 / 5

## Verdict in brief

The fold follows the owner's "Two horizons" ruling. e₂ is e_hi at the run's
tip with 2H, which covers every epoch an owner can fund without
`--beyond-horizon` through hand-out tips up to the create tip + H + 180 d. The
cap is well defined for every axis and kind:

- `max(e_f, …)` closes the recon's large `--min-lead` gap.
- On an epoch-less card it gives 0.
- On an anchor-only card e₂ may be 0, and the max handles that.
- Per-row `min(E_s, …)` handles rows that end at different epochs.
- A negative or positive j changes the row's deadlines, not the epoch index. The cap and hand-out's e_hi are both epoch indexes, so they agree.

The marked open test and the consent-bit warning keep their full range, and
§5c's heir "other rows" test follows the marked open test, so it is unchanged.
I found no epoch that reaches a deposit without a re-test, so there is no
Critical finding.

The problems are in how the change to hand-out reorder fits around the rest of
the spec:

- a stale "warning" clause;
- §7a has no path for a reorder refusal that the creator never saw;
- the at-tip alarm is lost for rows that need `--reorder-slot` anyway;
- the build-impact list and the printed line have gaps.

## Important

**I-1. §6 readings still say a later-deposit inversion is a warning (L9904-9907).**
"*Prints.* … An unmarked row's inversion only for later deposits is a warning,
"deposit before <date> or the order inverts", dated at the earliest such
deposit." At `create` any inversion in the range already refuses, so this
sentence can only mean hand-out. It now contradicts L9318-9327, where hand-out
refuses unless given `--reorder-slot`, with "the order of paths inverts for a
deposit after <date>: give `--reorder-slot` to hand it out".
*Fix:* "An unmarked row's inversion only for later deposits is refused at
hand-out with "the order of paths inverts for a deposit after <date>: …", and
under `--reorder-slot` warns "deposit before <date> or the order inverts", both
dated at the earliest such deposit (§6, r116)."

**I-2. §7a migration has no step for a reorder refusal at an epoch past the cap (L13375-13383; also "Moving to a new set").**
Step (2) has the destination repeat only the row's create-time consents:
"`--reorder-slot` for an unmarked row created with it". Before this change, a
row created without `--reorder-slot` had no inversion anywhere up to E_s, so
`address` never refused it for reorder. Under the cap, an unmarked row created
without the flag can be refused at an epoch past `create`'s last checked epoch.
This is exactly the case of an owner migrating 10 to 20 years after `create`.
Neither step (2) nor the kit note says what to do: the kit note's ", checked to
epoch <c>; a later epoch is checked at hand-out" names the check, not the
response. §7a does cover the parallel lock-up-window case ("When `address`
refuses for a short lock-up window … at a row created without that flag …").
*Fix:* add to step (2): "When `address` refuses for reorder at a row created
without `--reorder-slot` (an epoch past the one `create` checked to, its kit
note's "checked to epoch <c>"), read its inversions: give `--reorder-slot` to
consent now, as `create` would have asked, or move the funds to slot 0 (or by
"Moving to a new set") when the new order is not acceptable." Mirror one clause
in the kit note at L11155-11157, for example "…; a later epoch is checked at
hand-out, which may then need `--reorder-slot`".

**I-3. The hand-out refusal for later deposits removes the at-tip alarm for rows that always need `--reorder-slot` (L9318-9327, L11147-11154, §10 L14495-14506).**
Before this change the hand-out flag was needed only once the tip entered the
inverted interval. E53's kit note said "a hand-out only warns of that until it
has changed at the tip, when it needs `--reorder-slot`". The build pins the same
behaviour: `m9_guard.rs` ~1917 has "At a tip inside the interval an unmarked
row is refused". That refusal was the owner's signal that a deposit **now**
lands in the inverted zone.

Under the new rule, every hand-out of a row that inverts for later deposits at
any epoch needs `--reorder-slot` from the first day. That covers §10's
long-sleep positive-shift row ("a positive heir shift reorders paths for
deposits near the deadline … so the row needs `--reorder-slot`") and the
`3of5-2heirs` preset rows. The kit note then tells the owner to pass the flag
on every hand-out, so when the tip enters the interval nothing new stops them.
Only the inversion lines print, the same as on every earlier hand-out.

The change trades the at-tip gate for coverage past the cap. The pending
decision card's text ("keeps today's protection past the cap") does not
disclose that trade. The fix cannot be "refuse only past the cap", because the
card does not record `create`'s tip.
*Fix (pick one; put it on the pending card):*
(a) keep the refusal, and when an inversion holds **at the given tip** under
`--reorder-slot`, print first a distinct line, e.g. "the order is already
inverted for a deposit now (<keys> path opens before <keys>)", so the alarm
survives the routine flag; or
(b) give the at-tip case its own gate, as before, and gate the later-deposit
case with `--reorder-slot`.
Whichever is chosen, update §10 L14502-14506 to say every hand-out from such a
row needs `--reorder-slot`. Also state in §6, "How far `create` checks", that
the safety sentence at L9386-9389 depends on the pending card. If the owner
picks "Warn only", an inversion past the cap that holds only for later deposits
is never refused anywhere.

## Minor

**M-1. Build impact is incomplete (status L3505-3515).**
(a) Hand-out tests that pin the old warning will flip to a refusal and are not
listed:
- `crates/mr-cli/tests/m11_member.rs` `m11_member_print_deposit_before` (~L468-475), which runs without `--reorder-slot` and expects exit 0;
- `crates/mr-codec/tests/m9_guard.rs` ~L1905-1916 and ~L3830-3837, which assert `Outcome::Warn` from `reorder_handout`;
- the kit-note tests of the old "only warns … until it has changed at the tip" wording.

(b) The build raises the 100,000-epoch refusal (`Error::GuardRangeTooLarge`)
inside `guard::row_epochs` (guard.rs:660-683), the sweep itself. If the build
caps `row_epochs`, an unmarked row silently stops being refused. That
contradicts L9384-9385 ("looks at E_s, not the cap").
*Fix:* add "(3a) the hand-out tests above become refusals without
`--reorder-slot`; (1a) keep the 100,000-epoch refusal on E_s, apart from the
capped sweep". Note too that L9963's parenthetical is the only normative
statement of that refusal. Consider giving it a sentence of its own in §6 or
§5, with its message.

**M-2. The printed line overstates what was checked and leaves terms undefined (L9392-9396).**
- "guardrails checked each row to epoch <c>": only the reorder and lock-up window tests stop at <c>. The marked open test runs further, and the one-epoch tests run once.
- "(<2H> years past the tip, …)" is wrong when c = e_f > e₂, under a large `--min-lead`. It also omits §7's 180-day margin: e₂ is the first epoch beyond tip + 2H + 180 d.
- "<date>" is not defined: whose date is it, and of which kind on a mixed card?

The same "20 years by default" approximation appears at L9373.
*Fix:* "the reorder and lock-up window tests checked each row to epoch <c>
(its earliest deadline <date>, about <2H> years past the tip); …", with <date>
defined as the earliest D_k(c) over the card's kinds, dated as §6 dates
heights. Drop the years clause when c = e_f.

**M-3. The r36 vector's hand-out sentence is stale (L9070-9072).**
"At hand-out, the deposit bound is t > T + 60,006.4, so "deposit before"
prints the tip's time plus 60,006 s". Under L9318-9327 that hand-out (the
order holds at T and inverts later) now refuses without `--reorder-slot`.
*Fix:* "At hand-out the deposit bound is t > T + 60,006.4: without
`--reorder-slot` the refusal's "after <date>", and with it "deposit before",
print the tip's time plus 60,006 s (rounded down)."

**M-4. The fold neither caps nor explicitly keeps the full-range sweep behind `create`'s printed slot table.**
In the build, `create`'s table goes `table_lines` → `describe::slot_lines` →
`open_somewhere` over 0…E_s for every slot, which is about 26% of `create`'s
time per the evaluation. It is decode's "whether it is open or a lock-up (§6)"
column (L12008-12009). The new §6 paragraph lists what keeps its range and
leaves this sweep out. The recon flagged it, and `export`'s labels share the
function.
*Fix:* one clause in "How far `create` checks". Either keep it: "the slot
table `create` prints shares `decode`'s open column, over 0 … E_s"; or cap it
for `create`'s print and list it in Build impact. Also make decode's "open"
column range explicit at L12008.

**M-5. The kit-note "from epoch <e> the order of paths changes" implies the inversions continue at every later epoch (L11151-11153).**
The reorder verdict merges inverting epochs into ranges ("epochs 0-19"), and
those need not be a suffix of the checked range. With to-deadline j per unit,
an inversion can hold at some epochs and not at later ones.
*Fix:* "at epochs <ranges> the order of paths changes, and a hand-out there
needs `--reorder-slot`", using the refusal's merged ranges. Alternatively keep
"from epoch <e>" and add "(and at some later epochs)".

**M-6. The time-axis claim is imprecise (L9398-9400).**
By §7's rule (L9917-9921, L13250), a kind none of whose epochs lies beyond the
target counts as E_k. From today, tip + 2H + 180 d (≥ 20.5 years) lies past
2038, so e₂ ≥ E_time on every card with a time kind. The cap therefore
**never** binds on a time row, which is stronger than "rarely". On a mixed card
it also lifts the height rows' cap to at least E_time. That costs speed, not
safety, and with a small time Δ under `--small-delta`, E_time can be thousands
of epochs.
*Fix:* "never binds on a time row (tip + 2H + 180 days lies past 2038), and on
a card with a time kind the cap is at least that kind's last epoch (§7)".

## Nit

**N-1 (L9365).** "7,608 epochs at Δ = 65,536, 30,440 at Δ = 16,384" mixes two
bases. 7,608 is the evaluation workload's range. At anchor 1,260,000, E_s is
7,610 and 30,440 respectively.
*Fix:* "about 7,600 … about 30,400", or name the anchor.

**N-2 (L9369-9370).** "the row's first receivable epoch e_f": the first
receivable epoch is the card's, set by tip and lead, not the row's.
*Fix:* "the first receivable epoch e_f".

**N-3 (L9381-9384).** The list of one-epoch tests does not mention §5c's heir
"other rows" test at a marked row (L6641-6643), which keeps the open test's full
range.
*Fix:* add "and §5c's heir test at a marked row, which follows its open test".

**N-4.** `--check-all-epochs` on a run where the cap stops no row is a silent
no-op. Elsewhere the spec warns on an unneeded flag, as with
"`--heir-holds-hot-path` is not needed here".
*Fix (optional):* "`--check-all-epochs` is not needed here".

**N-5. Wrap.** Short lines left by the rewrap:
- L3488 "evaluation" proposed";
- L9251 "deposit time";
- L9381 "tests that";
- L11154 "for a later deposit, §6),";
- L11157 "row early (*default*), the".

Reflow these paragraphs.

## Checked and found sound

- **Faithfulness.** "Two horizons", e₂ at 2H and "one more horizon", plus the *default* markers for the flag name and for not recording `--reorder-slot`, all match the ruling. The pending card is marked *default*, recommended, pending.
- **Funds.** An epoch past the cap, including one handed out under `--beyond-horizon`, meets the hand-out reorder test (now refusing for later deposits) and the window test at the hand-out tip. Both are at least as strict for the deposits that remain possible as `create`'s were. The window test is stricter at a later tip. `--for-spend` and `export` do not receive.
- **Marked rows.** Their open test, consent bit and hand-out reorder warning are unchanged and consistent.
- **Upgrade.** It takes the flag through "`create`'s flags less …" (L11464-11468) and is listed in synopsis L11457.
- **`current`.** It runs no reorder test, so nothing changes there.
- **Remaining text.** I found no other place in the spec that still says `create` checks the reorder test or the window to E_s. The status entries at L56-62 concern the marked open test, which is unchanged.
