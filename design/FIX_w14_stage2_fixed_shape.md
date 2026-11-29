# FIX: FIXED shape in the destination text, the step (3) ".;" join and the run-what-you-print forms

Small-fix track (RULES.md "Token diet and risk-matched review", item 4). Branch `fix/w14-stage2-fixed-shape`, from
`origin/master` `11b851a6` (PR127 merged). Toolkit manual (lockstep): `mnemonic-toolkit`
`docs/manual/src/40-cli-reference/45-mr.md` at `origin/master` `c0a99dfb`. The spec delta, code delta and manual delta
below are exact; every other file of the repository is untouched by the three findings.

Sources, all persisted in the coordinator repo under `coordinator/agent-reports/`:

- `whole-diff-w14-stage2-fixed-claude-r1.md` I-1 "Exact correction" items 1 to 4 (`c715439c`).
- `architect-w14-fixed-epochless-destination.md` § "Fix text for the `.;` join" and § "FOLLOWUPS entries" (`9a160564`).
- `whole-diff-w14-stage2-typed-fixed-tests-claude-r1.md` I-1 "Exact fix", with the patch
  `forms-assertion-fix.patch` (`59ea8f1a`; the patch applies unchanged to `11b851a6`, whose `crates/` equals `5b9a17bb`'s).

How this document was checked: every edit was applied to a scratch state of the worktree by a script that asserts the
occurrence count of each old text, the build, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the
static specification gates (`scripts/test_w14s2_fixed_spec.py`, `scripts/check-w14s2-fixed-spec.py`,
`scripts/trace-quote-check.py`, `scripts/trace-runs-check.py`, `scripts/w14s2-fixed-inventory.py`, `ci/code-docs-check.sh`)
and the toolkit manual lint were run on that state, and the scratch state was then reverted: this commit adds this document only.

## 1. Summary

1. **FIXED destination omits the shape** (Important, executed advice review r1, I-1; source
   `whole-diff-w14-stage2-fixed-claude-r1.md`). On a card of two or more shapes the choice line,
   the owner/unknown DESTINATION clauses and the deadline FIXED branch name epoch and policy
   but not the shape; a holder who follows them with `mr address` and no `--shape` gets shape
   0's address. Three text replacements in `handout.rs` with matching spec, coverage-map and
   manual edits, plus one new case in `w14s2_fixed_owner_destination_runs`.
2. **Step (3) prints ".;"** (Nit, architect ruling M entry B,
   `architect-w14-fixed-epochless-destination.md`, scheduled for the next spec PR touching §7a,
   which this is). One spec §7a sentence, the `spend_recipe` joiner, a `.;` assertion and the
   test and snapshot edits that follow.
3. **Run-what-you-print helpers never assert the two forms** (Important, tests only, tests-can-fail
   review r1, I-1; source `whole-diff-w14-stage2-typed-fixed-tests-claude-r1.md`).
   `printed_members` and `execute_recipe` pass when the recipe prints no descriptor rerun or no
   policy rerun. Two assertions (patch `forms-assertion-fix.patch`, with rustfmt's reflow).

## 2. Spec delta

Line numbers are those of `11b851a6`. Both files are edited by replacing the quoted old text with the new text; the normative file's line breaks are cosmetic (the checkers compare whitespace-normalised text) but the new lines below are the exact lines to write. Nothing else in either file changes.

### 2.1 `design/SPEC_w14_stage2_fixed_advice.md` (four blockquote lines, each one line in the file)

**2.1.1** line 113: §5, the destination-choice line (blockquote after "add this line after the recipe heading/network configuration notes and before step (1)").

Old:

~~~text
> destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch <e>, slot <s>, and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

New:

~~~text
> destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch <e>, slot <s>, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

**2.1.2** line 117: §5, the owner/co-signer DESTINATION clause (blockquote after "The owner/co-signer DESTINATION clause becomes:").

Old:

~~~text
> the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

New:

~~~text
> the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

**2.1.3** line 122: §5, the unknown-holder DESTINATION clause (blockquote after "The unknown-holder clause first retains its heir alternative, then the ordinary-spend rule:").

Old:

~~~text
> if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

New:

~~~text
> if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

**2.1.4** line 150: §5a, the non-ended branch of `handout::deadline_current_line` (blockquote after "becomes this line:").

Old:

~~~text
> FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from <current command>. For FIXED funds, keep the intended epoch and policy; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).
~~~

New:

~~~text
> FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from <current command>. For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).
~~~

### 2.2 `design/SPEC_refugium_mr1.md` §7 `address` and §7a "Sweep on stock Core"

The four reflowed quotes carry the same words as 2.1.1 to 2.1.4 (the checker `scripts/check-w14s2-fixed-spec.py` requires each of the seven exact texts of 2.1 to appear in this file); 2.2.5 is the architect's sentence, inserted verbatim.

**2.2.1** lines 32109-32113: §7 `address`, the conditional deadline advice (anchor: "print this conditional deadline advice (W-14 stage-2 FIXED correction), as one logical line:").

Old lines:

~~~text
  "FIXED or ETERNAL is not stored on this card: confirm the choice from the kit
  notes. For ETERNAL receiving or rollover, take the epoch for this slot from
  <current command>. For FIXED funds, keep the intended epoch and policy;
  `--accept-deadline`, if intentionally chosen, retries that same member, and other
  guardrails still apply (§7a).".
~~~

New lines:

~~~text
  "FIXED or ETERNAL is not stored on this card: confirm the choice from the kit
  notes. For ETERNAL receiving or rollover, take the epoch for this slot from
  <current command>. For FIXED funds, keep the intended shape, epoch and policy:
  check that this run's `--shape` (shape 0 without it) is the source member's
  shape, or, on a live card that replaces the source's card, the shape that
  replaces it; `--accept-deadline`, if intentionally chosen, retries that same
  member, and other guardrails still apply (§7a).".
~~~

**2.2.2** lines 33547-33553: §7a, the destination-choice line (anchor: "The printed recipe gains the following destination-choice line").

Old lines:

~~~text
  "destination choice: FIXED or ETERNAL is not stored on this card. Before returning
  funds to this refuge, check its kit notes: FIXED keeps epoch <e>, slot <s>, and the
  same spending policy; ETERNAL may use the current epoch. If the choice is unknown,
  stop and confirm it. An address refusal is not permission to choose a later epoch
  or a different policy (§7a). For an ordinary owner/co-signer spend from a retired
  source card, §5f's live-card recovery destination takes precedence; never return
  funds to that retired card.".
~~~

New lines:

~~~text
  "destination choice: FIXED or ETERNAL is not stored on this card. Before returning
  funds to this refuge, check its kit notes: FIXED keeps epoch <e>, slot <s>, this
  run's shape (on a card of two or more shapes, give `mr address` this run's
  `--shape` on this card; without it, `mr address` gives shape 0; on a live card
  that replaces a retired source card, give the live card's shape that replaces this
  run's, whatever its number) and the same spending policy; ETERNAL may use the
  current epoch. If the choice is unknown, stop and confirm it. An address refusal
  is not permission to choose a later epoch or a different policy (§7a). For an
  ordinary owner/co-signer spend from a retired source card, §5f's live-card
  recovery destination takes precedence; never return funds to that retired card.".
~~~

**2.2.3** lines 33574-33579: §7a, the owner/co-signer `<destination>` (anchor: "<destination> follows the run").

Old lines:

~~~text
  co-signer's run, "the address chosen for this spend; when returning funds to a
  refuge with epochs, keep FIXED funds at the source member's epoch and policy, or
  use the current epoch for ETERNAL rollover; confirm this choice from the kit notes
  before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend
  from a retired source card, §5f's live-card recovery destination takes precedence;
  never return funds to that retired card."; on a run with the
~~~

New lines:

~~~text
  co-signer's run, "the address chosen for this spend; when returning funds to a
  refuge with epochs, keep FIXED funds at the source member's shape, epoch and
  policy, or use the current epoch for ETERNAL rollover; confirm this choice from the
  kit notes before selecting a rollover destination (§7a). For an ordinary
  owner/co-signer spend from a retired source card, §5f's live-card recovery
  destination takes precedence; never return funds to that retired card."; on a run
  with the
~~~

**2.2.4** lines 33586-33592: §7a, the unknown-holder `<destination>` (anchor: "on a run that cannot be told").

Old lines:

~~~text
  §7 `member`), "if you are an heir spending after the owner, an address of a wallet
  of your own, never this card's; otherwise, the address chosen for this spend; when
  returning funds to a refuge with epochs, keep FIXED funds at the source member's
  epoch and policy and use the current epoch only for ETERNAL rollover confirmed by
  the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source
  card, §5f's live-card recovery destination takes precedence; never return funds to
  that retired card."
~~~

New lines:

~~~text
  §7 `member`), "if you are an heir spending after the owner, an address of a wallet
  of your own, never this card's; otherwise, the address chosen for this spend; when
  returning funds to a refuge with epochs, keep FIXED funds at the source member's
  shape, epoch and policy and use the current epoch only for ETERNAL rollover
  confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a
  retired source card, §5f's live-card recovery destination takes precedence; never
  return funds to that retired card."
~~~

**2.2.5** lines 33595-33596: §7a, the `.;` sentence (anchor: "and with `--compromised`, \"a place the destination rule below names,"; inserted after "(*default*, the same choice)." and before "The heir's line after the migrate-on-spend advice").

Old lines:

~~~text
  never an address of this card" (*default*, the same choice). The
  heir's line after the migrate-on-spend advice (§7 `member`) is kept.
~~~

New lines:

~~~text
  never an address of this card" (*default*, the same choice). Where
  <destination> ends with a full stop, as the owner's or co-signer's
  text and the text for a run that cannot be told do, the "; the wallet
  only watches" after it is printed " The wallet only watches" instead,
  so step (3) never reads ".;" (W-14 stage-2 follow-up). The heir's line
  after the migrate-on-spend advice (§7 `member`) is kept.
~~~

## 3. Code delta (`crates/mr-codec/src/handout.rs`, the only production file)

Five edits, in file order. Old lines are those of `11b851a6`; each new line is the old line with the one replacement shown (edit 5 adds two lines and changes two). All other text of each line is unchanged. Sources: in the executed review's I-1 "Exact correction", 3.1 is item 3, 3.2 and 3.3 are item 2 and 3.4 is item 1; 3.5 is the architect's "Code" text.

**3.1** `deadline_current_line`, non-ended branch (line 281). Replace `For FIXED funds, keep the intended epoch and policy; ` with `For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; ` (once).

Old line:

~~~rust
            "FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from {}. For FIXED funds, keep the intended epoch and policy; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).",
~~~

New line:

~~~rust
            "FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from {}. For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).",
~~~

**3.2** `SweepTo::destination`, arm `SweepTo::Current` (line 1113). Replace `keep FIXED funds at the source member's epoch and policy` with `keep FIXED funds at the source member's shape, epoch and policy` (once).

Old line:

~~~rust
                "the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."
~~~

New line:

~~~rust
                "the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."
~~~

**3.3** `SweepTo::destination`, arm `SweepTo::Unknown` (line 1119). The same replacement (once).

Old line:

~~~rust
                "if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."
~~~

New line:

~~~rust
                "if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."
~~~

**3.4** `spend_recipe`, the destination choice line (line 1212). Replace `FIXED keeps epoch {e}, slot {s}, and the same spending policy;` with `FIXED keeps epoch {e}, slot {s}, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy;` (once; `{e}` and `{s}` stay format placeholders).

Old line:

~~~rust
        out.push(format!("destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch {e}, slot {s}, and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."));
~~~

New line:

~~~rust
        out.push(format!("destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch {e}, slot {s}, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card."));
~~~

**3.5** `spend_recipe`, the step (3) join (architect's code text). Three changes:

(a) Immediately before the `out.extend([` that opens with the step (1) `format!(` (line 1214, after the `if ev.axis().has_axis() && …` block), add these two lines:

~~~rust
    let dest = to.destination();
    let join = if dest.ends_with('.') { " The" } else { "; the" };
~~~

(b) In the step (3) `format!` string (line 1240), replace the text `(DESTINATION is {}; the wallet only watches, so ` with `(DESTINATION is {}{} wallet only watches, so ` (the first `{}` now takes `dest`, the second `join`).

Old line:

~~~rust
             under that path's lock fields (DESTINATION is {}; the wallet only watches, so `psbt` \
~~~

New line:

~~~rust
             under that path's lock fields (DESTINATION is {}{} wallet only watches, so `psbt` \
~~~

(c) In the same `format!` call (line 1250), replace the argument `to.destination()` with `dest, join`.

Old line:

~~~rust
            to.destination()
~~~

New line:

~~~rust
            dest, join
~~~

**3.6** The composed result: the printed step (3) text from `(DESTINATION is` to `so \`psbt\``, for the four `SweepTo` variants (edits 3.2, 3.3 and 3.5 together). `Heir` and `Compromised` are byte-identical to `11b851a6`.

`SweepTo::Current`:

~~~text
(DESTINATION is the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card. The wallet only watches, so `psbt` makes it return a PSBT to sign;
~~~

`SweepTo::Heir`:

~~~text
(DESTINATION is an address of a wallet of your own, never this card's: as an heir spending after the owner, sweep with no change out of the card, not to the current epoch, whose paths open to the other keys before yours (§7a); the wallet only watches, so `psbt` makes it return a PSBT to sign;
~~~

`SweepTo::Unknown`:

~~~text
(DESTINATION is if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card. The wallet only watches, so `psbt` makes it return a PSBT to sign;
~~~

`SweepTo::Compromised`:

~~~text
(DESTINATION is a place the destination rule below names, never an address of this card; the wallet only watches, so `psbt` makes it return a PSBT to sign;
~~~

Not changed, checked: the `create`-time FIXED checklist item (`crates/mr-codec/src/app/create.rs` line 4811 and `crates/mr-codec/tests/api.rs` line 1017) also reads "stays at the source member's epoch and policy"; it is not a destination text, is in neither source's correction, and stays as it is. `export.rs`, `fold_j_pages.in` and `member.rs` print no text this fix changes.

## 4. Manual delta (`mnemonic-toolkit` `docs/manual/src/40-cli-reference/45-mr.md` at `c0a99dfb`)

Four blockquotes change; line numbers are those of `c0a99dfb`. The words are those of 2.1.1 to 2.1.4 with the manual's `\<e\>` escaping; the line breaks below are the exact lines to write (reflowed to about 88 columns, inside the blockquote). No other line of the file changes: the flag tables, the refusal paragraph after the deadline quote (which is the filed Nit N-1) and the prose around each quote stay. The toolkit PR merges first; then `ci/toolkit-manual.rev` in this repo is bumped (Build impact 4). The toolkit lint (`docs/manual/tests/lint.sh`, as `scripts/plan-gate-w14-stage2.sh` step 14 runs it) passes on the edited file.

**4.1** lines 2251-2257: the destination-choice line (the blockquote after "epoch and slot for \<e\> and \<s\>:" (as the file spells it)).

Old lines:

~~~markdown
> destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds
> to this refuge, check its kit notes: FIXED keeps epoch \<e\>, slot \<s\>, and the same
> spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and
> confirm it. An address refusal is not permission to choose a later epoch or a different
> policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's
> live-card recovery destination takes precedence; never return funds to that retired
> card.
~~~

New lines:

~~~markdown
> destination choice: FIXED or ETERNAL is not stored on this card. Before returning
> funds to this refuge, check its kit notes: FIXED keeps epoch \<e\>, slot \<s\>, this
> run's shape (on a card of two or more shapes, give `mr address` this run's `--shape`
> on this card; without it, `mr address` gives shape 0; on a live card that replaces a
> retired source card, give the live card's shape that replaces this run's, whatever its
> number) and the same spending policy; ETERNAL may use the current epoch. If the choice
> is unknown, stop and confirm it. An address refusal is not permission to choose a
> later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a
> retired source card, §5f's live-card recovery destination takes precedence; never
> return funds to that retired card.
~~~

**4.2** lines 2286-2291: the owner/co-signer DESTINATION (the blockquote after "DESTINATION is selected by who runs it. For an owner/co-signer:").

Old lines:

~~~markdown
> the address chosen for this spend; when returning funds to a refuge with epochs, keep
> FIXED funds at the source member's epoch and policy, or use the current epoch for
> ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover
> destination (§7a). For an ordinary owner/co-signer spend from a retired source card,
> §5f's live-card recovery destination takes precedence; never return funds to that
> retired card.
~~~

New lines:

~~~markdown
> the address chosen for this spend; when returning funds to a refuge with epochs,
> keep FIXED funds at the source member's shape, epoch and policy, or use the current
> epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting
> a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired
> source card, §5f's live-card recovery destination takes precedence; never return
> funds to that retired card.
~~~

**4.3** lines 2300-2305: the unknown-holder DESTINATION (the blockquote after "the heir alternative comes first:").

Old lines:

~~~markdown
> if you are an heir spending after the owner, an address of a wallet of your own, never
> this card's; otherwise, the address chosen for this spend; when returning funds to a
> refuge with epochs, keep FIXED funds at the source member's epoch and policy and use the
> current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an
> ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery
> destination takes precedence; never return funds to that retired card.
~~~

New lines:

~~~markdown
> if you are an heir spending after the owner, an address of a wallet of your own,
> never this card's; otherwise, the address chosen for this spend; when returning
> funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch
> and policy and use the current epoch only for ETERNAL rollover confirmed by the kit
> notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's
> live-card recovery destination takes precedence; never return funds to that retired
> card.
~~~

**4.4** lines 2533-2536: the deadline conditional (FIXED branch) (the blockquote after "qualifies the receiving-current remedy:").

Old lines:

~~~markdown
> FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For
> ETERNAL receiving or rollover, take the epoch for this slot from \<current command\>.
> For FIXED funds, keep the intended epoch and policy; `--accept-deadline`, if
> intentionally chosen, retries that same member, and other guardrails still apply (§7a).
~~~

New lines:

~~~markdown
> FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes.
> For ETERNAL receiving or rollover, take the epoch for this slot from \<current
> command\>. For FIXED funds, keep the intended shape, epoch and policy: check that this
> run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card
> that replaces the source's card, the shape that replaces it; `--accept-deadline`, if
> intentionally chosen, retries that same member, and other guardrails still apply
> (§7a).
~~~

## 5. RED rows

Five rows, one per behaviour. R1 to R4 fail on `11b851a6` and pass after the build; R5 is a control on `11b851a6` and must fail under the two named substitutions. **How the expected outputs were derived:** the `mr` built from this worktree at `11b851a6` (Rust 1.85.0, `--locked`, no `--release`, signet, published test seeds only) was run on each scenario, then the same scenario on the `mr` built after applying every edit of this document; the expected text below is the second run's, checked word for word against the old and new strings of sections 2 to 4 by a script (base: new text absent; after: present exactly once; `.;` present on base, absent after). The addresses are real runs, not the reviews' elided forms.

Common notation. `Q_A`, `Q_H`, `Q_K0`, `Q_K1` are the constants at the top of `crates/mr-cli/tests/w14s2_fixed_advice.rs`. `CARD` is the card's strings (the lines `  mr1…` after `card:` in `create` stdout, as `m13a_common::card_strings` takes them), one argv word each. `PLATE_n` is the strings printed by the `mk encode …` command on the stdout line `kit mk1 plate for seat @n:` (as `Fixture::plate` builds it), joined by single spaces into one argv word. `SEATCHECK_1` is the first `--seat-check` value of the form `<set id>:@1=sc:…` printed in the create output (as `Fixture::seat_check`).

### R1 `w14s2_fixed_owner_destination_runs`, new last case: a card of two shapes, the shape-1 owner run

Setup (a new block at the end of the test function, after `assert_retired_page(&page);`): `create` with the arguments of `create_args` and `--shapes SHAPES_FILE`, where SHAPES_FILE holds these two blocks (`absolute(1_260_000, true)`, `absolute(1_280_000, true)`, joined by one empty line):

~~~text
template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))
slots none
delta-blocks 52560
fixed

template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1280000))))
slots none
delta-blocks 52560
fixed
~~~

Commands (exact argv; tip `(1_100_000, 1_870_000_000)`; each exits 0):

~~~text
create --network signet --height 973352 --time 1793000000 --no-other-cards-on-these-paths --shapes SHAPES_FILE --accept-12-word 1 --accept-12-word 2 --keys Q_K0 Q_K1 --seeds "Q_A,Q_H" --role alice=creator:A --role bob=gift:H
member CARD --network signet --epoch 0 --slot 0 --shape 1 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --for-spend
member CARD --network signet --epoch 0 --slot 0 --shape 0 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --for-spend
address CARD --network signet --epoch 0 --slot 0 --shape 1 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --seat-check SEATCHECK_1 --index 0
address CARD --network signet --epoch 0 --slot 0 --shape 1 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --seat-check SEATCHECK_1 --index 0 --change
address CARD --network signet --epoch 0 --slot 0 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --seat-check SEATCHECK_1 --index 0
address CARD --network signet --epoch 0 --slot 0 --height 1100000 --time 1870000000 --accept-tip --seeds Q_A --keys PLATE_1 --seat-check SEATCHECK_1 --index 0 --change
~~~

(The member commands are in the order shape 1 then shape 0; the last two `address` commands are the shape-1 commands with `--shape 1` removed.) The build gives the test two helpers for this: `held_member_at(fixture, epoch, shape, holder, tip)` (`held_member` calls it with shape 0) and `held_address(fixture, shape: Option<usize>, holder, tip, change)` (epoch 0, slot 0, index 0, no `--accept-deadline`), whose `None` leaves `--shape` out; both take their argv from `Fixture::call` and `held_args`, as the existing helpers do.

Asserts, with the expected output after the fix:

1. The shape-1 member's descriptors (stdout JSON) each hold one `after(` and it is `after(1280000)`, with origins `[73c5da0a/270028h/1h/0h]` and `[b8688df1/270028h/1h/1h]`, receive keys at `/2/*` and change keys at `/3/*` (the printed line is `member (0, 0): chain 2, keys at /2/* (receive) and /3/* (change); shape 1 (id b24ac52a)`); `descriptor_addresses(&source, 1_280_000, 2)`. The shape-0 member's are `after(1260000)` with `/0/*` and `/1/*` (`descriptor_addresses(…, 1_260_000, 0)`). The two address pairs differ.
2. `source_choice(&source, 0)` returns `(0, 0)`: stderr holds exactly one line starting `destination choice:`, before the line starting `(1) `, and it is `choice_line(0, 0)`, which after the build is exactly:

~~~text
destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch 0, slot 0, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

3. stderr contains `DESTINATION is {OWNER} The`, where `OWNER` is the test constant (the new `SweepTo::Current` destination, ending `…never return funds to that retired card.`); the printed words are those of 3.6's `SweepTo::Current`.
4. Following the advice (`--shape 1`) gives the addresses derived from the shape-1 descriptors; leaving `--shape` out gives shape 0's, which differ from them (this half documents why the instruction exists and passes on `11b851a6` too):

~~~text
--shape 1, receive: address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39
--shape 1, change:  address (change, index 0, shape 1 (id b24ac52a)): tb1q4qv4hm76ehtkqpdc3v76lvnsegly08fcsytcff24wntww46qw2mszs2emg
(no --shape), receive: address (receive, index 0, shape 0 (id c34ab4d0)): tb1qu6m7mz9rxfwxyhu9t72hj0ega4lv504y9cg9lp6ynp9f96p5wunqsjch8k
(no --shape), change:  address (change, index 0, shape 0 (id c34ab4d0)): tb1qflshleryduukc8dgr7p7ap4qzyzgj0cslquuqjkfs38e0ajar7ysfc6l6y
~~~

On `11b851a6`: the shape-1 member's `destination choice:` line is the old one,

~~~text
destination choice: FIXED or ETERNAL is not stored on this card. Before returning funds to this refuge, check its kit notes: FIXED keeps epoch 0, slot 0, and the same spending policy; ETERNAL may use the current epoch. If the choice is unknown, stop and confirm it. An address refusal is not permission to choose a later epoch or a different policy (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.
~~~

so the test fails at `source_choice`'s assertion `complete independent choice text` (RED run: `w14s2_fixed_advice.rs:230`, `left` the line above, `right` the new line). Per assertion on the base binary: the new choice line matches 0 times, `DESTINATION is {OWNER} The` 0 times; the four addresses above are identical on `11b851a6`.

**Fold r1 (FIX review r1 I-1): the deadline check names the run's shape.** Add a RED case to R1's block: the R1 two-shape card, tip `(1_265_000, 1_930_000_000)`, owner (`--seeds Q_A
--keys PLATE_1`). Both outputs below were executed here.

1. Without `--shape`, two commands: `address … --epoch 0 --slot 0 --index 0 --seat-check SEATCHECK_1` and
   `member … --epoch 0 --slot 0 --as descriptor --seat-check SEATCHECK_1`. Each exits 1, stderr holds the new
   line, and stdout holds no `address (` and no `receive: `.
2. The same two commands with `--shape 1` (the `member` command keeps its `--seat-check SEATCHECK_1`)
   and no `--accept-deadline` each exit 0.
   - `address` prints
     `address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39`.
   - `member` prints only `after(1280000)` descriptors and the line `member (0, 0): chain 2, keys at /2/*
     (receive) and /3/* (change); shape 1 (id b24ac52a)`. On `11b851a6` each command of step 1 exits 1 with R3's old line in stderr, so the assertion that stderr holds R3's new line fails.

**Fold r1 (FIX review r1 I-2): the retired owner run.** Add RED assertions to the retired journey already in `w14s2_fixed_owner_destination_runs`:

1. The retired owner run's choice line equals the new `choice_line(0, 0)`.
2. `check_mapped_live_destination`'s live shape 0 addresses stay as expected.
3. The live card at `--shape 1` (the retired run's number), in the same call, gives a different address. This
   documents why the clause exists. On `11b851a6` assertion 1 fails: the retired run prints the old choice line.

### R2 the owner and unknown-holder DESTINATION name the shape

Tests: `w14s2_fixed_gift_destination_runs` (the `DESTINATION is {OWNER} The` assertion), `w14s2_fixed_owner_destination_runs` (its two `{OWNER}` assertions, lines 832 and 838), `w14s2_fixed_unknown_destination_runs` (the `{UNKNOWN} The` assertions and the negative `{OWNER}` assertion), and the codec test `jf3_3_spend_recipe_destination_texts` (`SweepTo::Current` and `SweepTo::Unknown`). Commands (one-shape card made with the first block of R1's file; tip `(1_312_560, 1_988_400_000)`; epoch 1; each exits 0):

~~~text
member CARD --network signet --epoch 1 --slot 0 --shape 0 --height 1312560 --time 1988400000 --accept-tip --seeds Q_A --keys PLATE_1 --for-spend    (owner)
member CARD --network signet --epoch 1 --slot 0 --shape 0 --height 1312560 --time 1988400000 --accept-tip --keys PLATE_0 PLATE_1 --for-spend    (unknown holder)
~~~

Expected after the fix: in the owner run's stderr, the step (3) line holds exactly

~~~text
(DESTINATION is the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy, or use the current epoch for ETERNAL rollover; confirm this choice from the kit notes before selecting a rollover destination (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card. The wallet only watches, so `psbt`
~~~

and in the unknown-holder run's:

~~~text
(DESTINATION is if you are an heir spending after the owner, an address of a wallet of your own, never this card's; otherwise, the address chosen for this spend; when returning funds to a refuge with epochs, keep FIXED funds at the source member's shape, epoch and policy and use the current epoch only for ETERNAL rollover confirmed by the kit notes (§7a). For an ordinary owner/co-signer spend from a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card. The wallet only watches, so `psbt`
~~~

On `11b851a6` each reads `…keep FIXED funds at the source member's epoch and policy…never return funds to that retired card.; the wallet only watches, so `psbt``; the expected text above matches 0 times on the base binary and once on the built one. RED run: the four tests fail (the first three at the choice-line assertion that precedes, `jf3_3_spend_recipe_destination_texts` at `jf3_items.rs:164`).

### R3 the deadline refusal's FIXED branch names the shape

Tests: `w14s2_fixed_address_refusal` and `jf4_22_deadline_refusal_names_mr_current`. Command (one-shape card; exit 1, nothing on stdout that starts `address (`):

~~~text
address CARD --network signet --epoch 0 --slot 0 --shape 0 --height 1260000 --time 1960000000 --accept-tip --seeds "Q_A,Q_H" --index 0
~~~

Expected after the fix: stderr holds this line, where `CURRENT_COMMAND` is the printed `mr current …` command exactly as before (card strings, `--shape 0 --network signet --height 1260000 --time 1960000000 --lead L --slot 0 --accept-tip`):

~~~text
FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from `CURRENT_COMMAND`. For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `--accept-deadline`, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).
~~~

On `11b851a6` the line has `For FIXED funds, keep the intended epoch and policy; ` where the new text has `For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `; RED run: `w14s2_fixed_address_refusal` fails at `complete conditional refusal` (`w14s2_fixed_advice.rs:1028`), `jf4_22_…` at `jf4_items.rs:1882`.

### R4 step (3) never prints `.;`

Test: `jf3_3_spend_recipe_destination_texts` (`crates/mr-codec/tests/jf3_items.rs`), inside the existing `for (to, want) in [...]` loop, immediately after `assert!(s.contains(want), "{to:?}: {s}");`, the architect's assertion, verbatim:

~~~rust
assert!(!s.contains(".;"), "{to:?}: {s}");
~~~

It covers `SweepTo::Current`, `Heir`, `Unknown` and `Compromised`. Expected after the fix: all four pass; the `want` text of `Current` and `Unknown` ends `…never return funds to that retired card. The wallet only watches` and that of `Heir` and `Compromised` is unchanged (`…; the wallet only watches`). On `11b851a6`: `Current` and `Unknown` print `…retired card.; the wallet only watches`, so the loop fails at the first variant (`jf3_items.rs:164`, the new `want` is absent) and, independent of `want`, the new assertion fails on `Current` and `Unknown` because their step (3) holds `.;`. End to end: the `.; the wallet only watches` string occurs in the owner, unknown-holder and shape-1 member outputs of R1 and R2 on `11b851a6` and in none after.

### R5 the run-what-you-print helpers assert the two forms (tests only)

Tests: `printed_members` (`crates/mr-cli/tests/advice_runs/mod.rs`) and `execute_recipe` (`w14s2_fixed_advice.rs`). The reviewer's patch adds `let mut forms = Vec::new();` before each loop, `forms.push(form.clone());` (`format.clone()` in `execute_recipe`) after the line that reads the `--as` value, and, after the loop, `assert_eq!(forms, ["descriptor", "policy"], "recipe reruns, in step order");`. `cargo fmt` reflows that line to the multi-line `assert_eq!(` form (arguments on separate lines) in both helpers; the build applies the patch, then `cargo fmt`.

Expected after the fix: every test that uses a helper passes (a control on `11b851a6`: the recipe prints step (1) `--as descriptor` and step (4) `--as policy`, in that order, in every case, even for a run that printed a policy). The assertions must fail under these substitutions in `crates/mr-codec/src/handout.rs` (applied one at a time, reverted afterwards):

- **G2**: line 1223, step (1): `--as descriptor` becomes `--as policy`, so the recipe prints `--as policy` twice.
- **H2**: line 1302, step (4): `--as policy` becomes `--as descriptor`, so the recipe prints `--as descriptor` twice.

Results, measured on the tree with every edit of this document (nextest, `--locked`; selection
`test(/(w14s2_fixed_|fixed_advice_cli_parity|jf15_member_forspend_|m11_member_migrate_on_spend_text|m11_member_print_migration_deadline|fj3_member_renumbered_shape_paths)/)`,
25 tests; each substitution built and run alone, then reverted):

| run | passed | failed | the assertion that fails (`left` is the forms the recipe printed, `right` the expected) |
| --- | --- | --- | --- |
| no substitution (control; also inside the full run of section 6) | 25 | 0 | |
| G2 | 12 | 13 | `recipe reruns, in step order`: left `["policy", "policy"]`, right `["descriptor", "policy"]` |
| H2 | 12 | 13 | `recipe reruns, in step order`: left `["descriptor", "descriptor"]`, right `["descriptor", "policy"]` |

The 13 failures are the same set in both runs. Seven reach the assertion in `printed_members` (`advice_runs/mod.rs`, the line
after the loop): `m11_member_migrate_on_spend_text`, `m11_member_print_migration_deadline`, `jf15_member_forspend_migrate_every_run`,
`jf15_member_forspend_heir_sweep_line`, `jf15_member_forspend_heir_line_any_min_lead`, `jf15_member_forspend_cosigner_no_heir_line`,
`fj3_member_renumbered_shape_paths`. Six reach the one in `execute_recipe`: `w14s2_fixed_gift_destination_runs`,
`w14s2_fixed_birthday_destination_runs`, `w14s2_fixed_recipient_gift_runs`, `w14s2_fixed_owner_destination_runs`,
`w14s2_fixed_unknown_destination_runs`, `w14s2_fixed_compromised_runs`. The 12 that pass under both do not call a helper
(`w14s2_fixed_all_fixed`, `_eternal`, `_mixed`, `_epochless`, `_address_refusal`, `_card_current_unchanged`, `_later_metadata`,
`w14s2_fixed_typed_parity`, `fixed_advice_cli_parity` and the three `jf15_member_forspend_*` rows `alone_spends_given_only`,
`partial_signer_named`, `paths_by_given`). Without the patch, the reviewer measured no failure under these substitutions (probe G2: the 22 legacy runners that
call `printed_members`, 22 pass, 0 fail; probes H1 and H2: the 14 `w14s2_fixed_*` rows and `fixed_advice_cli_parity`, 14 pass, 0 fail),
which is the defect.

## 6. Tests that change

**Found with `rg` over `crates/` on the unedited tree (`11b851a6`); line counts:**

| command | lines |
| --- | --- |
| `rg -n -F -e "keep FIXED funds at the source member's epoch and policy" crates --glob '!vendor'` | 14 (8 files) |
| `rg -n -F -e "FIXED keeps epoch" crates --glob '!vendor'` | 4 (3 files) |
| `rg -n -F -e "For FIXED funds, keep the intended epoch and policy; " crates --glob '!vendor'` | 5 (4 files) |
| `rg -n -F -e "card.;" crates --glob '!vendor'` | 10 (6 files) |
| `rg -n -F -e '{OWNER};' -e '{UNKNOWN};' crates --glob '!vendor'` | 6 (1 file) |
| `rg -n -F -e 'gave;"' -e '(§7a);"' -e '"DESTINATION is {};"' crates/mr-cli/tests/fj1_guard.rs` | 4 |

Excluded on purpose (architect): the Heir and Compromised pins (both `jf3_items.rs`, `w14s2_fixed_advice.rs` lines 744, 751, 757, 889, `fj3_pages.rs` 394, `fj3_member.rs` 58, `pr43_journeys_r5.rs` 955, `…member_hot_compromised_for_spend.snap`), `fj1_base/runs.json` (historical base output; the `fj1_guard` map below turns its old text into the new), `crates/mr-codec/tests/api.rs` 1017, `w14s2_fixed_advice.rs` 18 and `create.rs` 4811 (the create-time FIXED item, see section 3), and the archived logs under `design/agent-reports/`. The architect's "10 test/snapshot edits" is the 10 `card.;` lines; the 10 `{OWNER};`, `{UNKNOWN};` and `fj1_guard` lines make 20 edited lines.

**Completeness checks that were run** (worktree `mr-w14s2-fixed-shape-fix`, nextest, `--locked`): with every test and snapshot edit of this section but the production edit of section 3, the selection of 364 tests that mention these strings (`w14s2_fixed_`, `fixed_advice_cli_parity`, `jf3_3_`, `pr34_`, `pr3435m`, `fj3_proc`, `fj3_member_`, `fj1_first_card`, `jf4_22`, `m11_golden`, `jf15_member_forspend`, `m11_member_`, `jf6_`) ran with 19 failures and 345 passes: `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`, `fj3_member::fj3_member_renumbered_shape_paths`, `fj3_pages::fj3_proc_page_heir_chain`, `jf3_items::jf3_3_owner_recipe_destination_current`, `jf3_items::jf3_3_plates_only_recipe_destination_both`, `jf4_items::jf4_22_deadline_refusal_names_mr_current`, `jf6_items::jf6_s50r1_i1_for_spend_bindings_are_filled_never_confirmed`, `jf6_items::jf6_s50r1_i1_seat_check_at_a_bound_seat_ties_or_refuses`, `m11_golden::m11_golden_member`, `pr34_journeys_r4::pr3435m_heir_shape_parent_and_child_words_counts_child`, `pr34_journeys_r4::pr34_heir_shape_hot_child_alone_not_heir`, `pr34_journeys_r4::pr34_heir_shape_hot_child_words_set_aside`, `pr34_journeys_r4::pr34_heir_shape_parent_counts_child`, `w14s2_fixed_advice::w14s2_fixed_address_refusal`, `w14s2_fixed_advice::w14s2_fixed_birthday_destination_runs`, `w14s2_fixed_advice::w14s2_fixed_gift_destination_runs`, `w14s2_fixed_advice::w14s2_fixed_owner_destination_runs`, `w14s2_fixed_advice::w14s2_fixed_unknown_destination_runs`, `jf3_items::jf3_3_spend_recipe_destination_texts`.. With every edit of this document, the whole workspace ran: 4476 tests run, 4476 passed, 34 skipped (the `#[ignore]`d Bitcoin Core rows, which need `MR_BITCOIN_BIN`); `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` clean. Not run here: the 34 Core rows and the toolkit's own CI beyond the manual lint.

**Substitution rules** (exact; the file table says where each applies and how many times):

- **A** (choice line), with `X`, `Y` spelled as the file spells epoch and slot: `FIXED keeps epoch X, slot Y, and the same spending policy;` becomes `FIXED keeps epoch X, slot Y, this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy;`.
- **B** (owner and unknown clauses): `keep FIXED funds at the source member's epoch and policy` becomes `keep FIXED funds at the source member's shape, epoch and policy`.
- **C** (deadline FIXED branch): `For FIXED funds, keep the intended epoch and policy; ` becomes `For FIXED funds, keep the intended shape, epoch and policy: check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `.
- **D1** (full-text literal): `never return funds to that retired card.; the wallet only watches` becomes `never return funds to that retired card. The wallet only watches`.
- **D2** (literal that ends at the join): `never return funds to that retired card.;",` becomes `never return funds to that retired card. The",`.
- **D3** (`format!` prefix of a join): `"DESTINATION is {OWNER};"` becomes `"DESTINATION is {OWNER} The"`; `"DESTINATION is {UNKNOWN};"` becomes `"DESTINATION is {UNKNOWN} The"`.

**Files, with the test function or constant, line of `11b851a6`, rule and count:**

| file | location | rules (count) |
| --- | --- | --- |
| `crates/mr-codec/tests/jf3_items.rs` | `jf3_3_spend_recipe_destination_texts`: `Current` literal line 148, `Unknown` literal line 156; new assertion after line 164 (R4) | B (2), D1 (2) |
| `crates/mr-cli/tests/jf3_items.rs` | consts `OWNER_DEST` line 415, `EITHER_DEST` line 418; read by `jf3_3_owner_recipe_destination_current` (line 499) and `jf3_3_plates_only_recipe_destination_both` (line 513) | B (2), D1 (2) |
| `crates/mr-cli/tests/pr34_journeys_r4.rs` | consts `EITHER_DEST` line 279, `OWNER_DEST` line 282; read by `pr34_heir_shape_hot_child_words_set_aside`, `pr34_heir_shape_parent_counts_child`, `pr3435m_heir_shape_parent_and_child_words_counts_child`, `pr34_heir_shape_hot_child_alone_not_heir` | B (2), D1 (2) |
| `crates/mr-cli/tests/fj3_pages.rs` | `fj3_proc_page_heir_chain`: lines 407 and 456 | B (2), D2 (2) |
| `crates/mr-cli/tests/fj3_member.rs` | `fj3_member_renumbered_shape_paths`: line 74 | B (1), D2 (1) |
| `crates/mr-cli/tests/w14s2_fixed_advice.rs` | consts `OWNER` line 19 and `UNKNOWN` line 20; fn `choice_line` line 214 (`X` is `{epoch}`, `Y` is `{slot}`); `w14s2_fixed_gift_destination_runs` line 422; `w14s2_fixed_owner_destination_runs` lines 832 and 838; `w14s2_fixed_unknown_destination_runs` lines 855 and 868; `w14s2_fixed_address_refusal` line 949; see also the two notes below | B (2), A (1), D3 (5: three `{OWNER}`, two `{UNKNOWN}`), C (1) |
| `crates/mr-cli/tests/fj1_guard.rs` | fn `was` line 95; `fj1_first_card_outputs_gain_only_j1_lines` lines 876-882, the four literals of the base-to-head map, see the note below | C (1), then the four edits below |
| `crates/mr-cli/tests/jf4_items.rs` | `jf4_22_deadline_refusal_names_mr_current`: lines 1885 and 1903 | C (2) |
| `crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_oh_for_spend_slot1.snap` (test `m11_golden_member`) | line 60 (`X` is `0`, `Y` is `1`) and line 66, edited in place | A (1), B (1), D1 (1) |
| `crates/mr-cli/tests/advice_runs/mod.rs` | helper `printed_members` (R5) | the patch |
| `design/w14s2-fixed-coverage.tsv` | rows C021 (line 22, `X` is `<e>`, `Y` is `<s>`), C023 (line 24), C025 (line 26), C030 (line 31): the `quote` cell is the spec paragraph, so it takes the same replacement as 2.1.1 to 2.1.4; `python3 -I scripts/w14s2-fixed-inventory.py` requires the match | A (1), B (2), C (1) |
| `design/TRACE_mr_v0_1.md` | line 7052, the prose of the row for `fj3_member_renumbered_shape_paths` quotes the owner clause up to `…epoch and policy`; not checked by a script, kept true | B (1) |

Notes on the `w14s2_fixed_advice.rs` rows:

- Line 874, `assert!(!err(&retired).contains(&format!("DESTINATION is {OWNER};")));`, becomes `assert!(!err(&retired).contains(&format!("DESTINATION is {OWNER}")));`, so the negative assertion does not depend on the joiner (architect; leaving the `;` would make it pass vacuously). It is the only line of the file that takes neither D3 nor a count above.
- The R1 case and its two helpers are added to `w14s2_fixed_owner_destination_runs` (section 5); `held_member` keeps its signature.
- The R5 patch adds the `forms` assertion to `execute_recipe` (line 553).

Notes on `fj1_guard.rs` lines 876-882 (the map from the historical base output to the head; the old strings must take in the following ` the`, or the head line would read "The the"):

- line 876, old string: `"DESTINATION is the address `mr address` gave;",` becomes `"DESTINATION is the address `mr address` gave; the",`.
- line 877, new string: `format!("DESTINATION is {};", crate::w14s2_fixed_advice::OWNER),` becomes `format!("DESTINATION is {} The", crate::w14s2_fixed_advice::OWNER),` (`cargo fmt` breaks it over four lines).
- line 880, old string: the one ending `never this card's (§7a);",` becomes the same text ending `never this card's (§7a); the",`.
- line 882, new string: `"DESTINATION is {};",` becomes `"DESTINATION is {} The",`.

Tests that move with no edit of their own (they read the changed constant, the printed choice line or the snapshot): `w14s2_fixed_birthday_destination_runs` (through `choice_line`), `jf6_s50r1_i1_for_spend_bindings_are_filled_never_confirmed` and `jf6_s50r1_i1_seat_check_at_a_bound_seat_ties_or_refuses` (they strip the `UNKNOWN` text from the output and fail on the old text), and the legacy runners that call `printed_members` (R5; they gain the forms assertion and stay green). `w14s2_fixed_recipient_gift_runs`, `w14s2_fixed_compromised_runs`, `fixed_advice_cli_parity` and the Heir/Compromised pins pass unchanged.

**Count:** of the 19 test functions that fail on `11b851a6` once their expectations are edited, 16 have an expectation edited (15 in test sources, `m11_golden_member` through its snapshot) and 3 move with no edit (`w14s2_fixed_birthday_destination_runs` and the two `jf6_s50r1_i1_*`). Files: 11 under `crates/` (one production file, ten test and snapshot files), 4 under `design/` plus `design/FOLLOWUPS.md` (section 8), and in the toolkit repo `45-mr.md` (section 4).

## 7. Build impact

1. `crates/mr-codec/src/handout.rs`: the five edits of section 3 (3.1 to 3.5), leaving `cargo fmt --check` clean.
2. `design/SPEC_w14_stage2_fixed_advice.md`: the four blockquote lines of 2.1, and in `design/w14s2-fixed-coverage.tsv` the `quote` cells of rows C021, C023, C025 and C030 (section 6); `python3 -I scripts/check-w14s2-fixed-spec.py` and `python3 -I scripts/w14s2-fixed-inventory.py` pass.
3. `design/SPEC_refugium_mr1.md`: the five edits of 2.2 (four reflowed quotes and the `.;` sentence); `python3 -I scripts/trace-quote-check.py` reports 0 new misses and 0 stale allowlist entries.
4. Toolkit manual: the four blockquotes of section 4 in `docs/manual/src/40-cli-reference/45-mr.md`, in the `mnemonic-toolkit` repo, its own PR first (`docs/manual/tests/lint.sh` passes); then, here, `ci/toolkit-manual.rev` is set to the toolkit master merge commit (a full 40-hex sha on toolkit master's first-parent history).
5. Existing tests and the snapshot: every row of section 6 (rules A, B, C, D1 to D3, the `fj1_guard` map, line 874 of `w14s2_fixed_advice.rs`), and the architect's `.;` assertion in `jf3_3_spend_recipe_destination_texts` (R4).
6. The R1 case at the end of `w14s2_fixed_owner_destination_runs`, with the helpers `held_member_at` and `held_address` (section 5), and fold r1's two R1 additions (FIX review r1 I-1's RED case and I-2's RED assertions).
7. R5: the forms assertion in `printed_members` and `execute_recipe`, as the reviewer's patch, then `cargo fmt`; the build shows that G2 and H2 each fail the tests of section 5's R5 table and records the counts in the GREEN commit message.
8. `design/TRACE_mr_v0_1.md` line 7052: in the prose of the row for `fj3_member_renumbered_shape_paths`, `…at the source member's epoch and policy` becomes `…at the source member's shape, epoch and policy` (rule B, once).

Gate, not a change (CLAUDE.md phase close and RULES "Token diet"): `cargo nextest run --locked`, `cargo test --locked --doc`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `bash ci/repro/vendor-freshness.sh`, `bash scripts/gate-w14s2-fixed-spec.sh`, the toolkit lint of 4, then `coordinator/scripts/mutation-gate.sh <worktree> 11b851a6` before any review. Review class A (holder-facing text): the executed advice slice runs the printed commands of R1 to R3 on real signet kits.

## 8. FOLLOWUPS lines

Append this block to `design/FOLLOWUPS.md`, in this order, exactly as written (the closed and owed entries take their GREEN commit when the build closes them, as the existing entries do). The title quotes were machine-checked to be verbatim substrings of the two reports; the two architect texts are the report's own, entry B with its status replaced.

~~~markdown
### `w14-s2-epochless-destination-pointer` — epoch-less owner/co-signer and unknown-holder step (3) no longer names `mr address`

W14-S2 epochless DESTINATION pointer: since PR127 the owner/co-signer and unknown-holder step (3) DESTINATION no longer names `mr address`; on a card without epochs it reads "the address chosen for this spend" (spec W-14 §5 L129, intended). Architect ruling (agent-reports/architect-w14-fixed-epochless-destination.md): Minor, documentation only. Every reachable route returns funds to the same member/policy or to an address the holder chose, and `mr address` keeps its guards. No text change. Status: `deferred-minor`. Owner: none (ownerless residue).

### `w14-s2-step3-dot-semicolon` — step (3) prints ".;" before "the wallet only watches"

W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts end with a full stop, so step (3) prints "…that retired card.; the wallet only watches". Nit. The fix text (one spec §7a sentence, the `spend_recipe` joiner, a `.;` assertion and 10 test/snapshot edits) is in agent-reports/architect-w14-fixed-epochless-destination.md. No manual change. Status: `closed` by the PR of branch `fix/w14-stage2-fixed-shape` (FIX `design/FIX_w14_stage2_fixed_shape.md`, Build impact (1), (3) and (5)), the next spec PR touching §7a "Sweep on stock Core"; its GREEN commit closes the lines of `w14-stage2-fixed-shape-fix`.

### `w14-stage2-fixed-shape-fix` — FIXED shape in the destination text, the `.;` join and the run-what-you-print forms: build obligations

- **Surfaced:** 2026-11-01, small-fix track (RULES "Token diet and risk-matched review" item 4). FIX `design/FIX_w14_stage2_fixed_shape.md`, branch `fix/w14-stage2-fixed-shape`, from master `11b851a6`. Sources (coordinator repo, `agent-reports/`): `whole-diff-w14-stage2-fixed-claude-r1.md` I-1 (`c715439c`, Important), `architect-w14-fixed-epochless-destination.md` entry B (`9a160564`, Nit), `whole-diff-w14-stage2-typed-fixed-tests-claude-r1.md` I-1 (`59ea8f1a`, Important, tests only).
- **Grade:** Important (wrong refuge's address on a card of two or more shapes when `--shape` is left out). Following the old text with `mr address` and no `--shape` gives shape 0's address.
- **Owning phase:** the build of this branch; each line below is closed by its GREEN commit.
- **Companions:** toolkit manual PR (Build impact 4) merges first; this repo's `ci/toolkit-manual.rev` follows.
- **Build impact (1):** production text and joiner: `owed-to-build`.
- **Build impact (2):** focused spec and its coverage map: `owed-to-build`.
- **Build impact (3):** normative spec: `owed-to-build`.
- **Build impact (4):** manual lockstep and the pin: `owed-to-build`.
- **Build impact (5):** expected texts that move: `owed-to-build`.
- **Build impact (6):** the two-shape case: `owed-to-build`.
- **Build impact (7):** run-what-you-print forms: `owed-to-build`.
- **Build impact (8):** TRACE prose: `owed-to-build`.
- **Status:** `open`; owed to the build.
- **Tier:** `v0.1-blocker`

### `w14-stage2-fixed-shape-fix-review-deferred-minors` — PR127 executed advice review and PR124+PR127 tests-can-fail review: the Minors and Nits, deferred

- **Surfaced:** 2026-11-01, `whole-diff-w14-stage2-fixed-claude-r1.md` (executed advice review r1, Claude, 0 C / 1 I / 1 M / 2 N; persisted in the coordinator repo at `c715439c`) and `whole-diff-w14-stage2-typed-fixed-tests-claude-r1.md` (tests-can-fail review r1, Sonnet xhigh, 0 C / 1 I / 8 M / 2 N; persisted at `59ea8f1a`). Each report's Important is folded by the FIX above; no Nit of either report is fixed by it.
- **Items** (titles quoted from the reports; not fixed, RULES "Minors and Nits go to FOLLOWUPS"):
  - Executed review, section "Minor":
    - **M-1** "[PR127 page text]: the retired-card page's ordinary branch does not give the live-card epoch or shape for FIXED funds"
  - Executed review, section "Nits":
    - **N-1** "(manual `45-mr.md`, address refusal paragraph): it lists the printed `mr current` argv as "card, network, tip and slot, and `--lead L` … (`--min-lead` and `--accept-tip` remain when given)"."
    - **N-2** "[pre-existing behavior; new text depends on it]: `member --for-spend` on a retired card given its successor via `--card` prints nothing saying the card is retired, while `address` with the same chain refuses it as retired."
  - Tests review, section "Minor":
    - **M-1** "[fold: PR124 b1699d21] The typed suite's "independent oracle" is circular for fields whose printed text is rendered from the same value (`refuges.rs`: `reason_text`, `seed_text`, `when_text`, `alone_table` all format the typed structs)."
    - **M-2** "[fold: PR124] `SeatView.holder == None` ("(no role lists it)") is reached by no typed fixture: probe A24 (drop the holderless row in `refuge_views`) keeps 11/11 green."
    - **M-3** "[fold: PR124] `FailureKind::CreatorCannotSpend.refuges` is pinned only for all-W-LOUD cards (QMS `[1]`, QMS3 `[1,2]`)."
    - **M-4** "[fold: PR124] The `GiftSpendsToday` discriminator is untested for the ordinary heir."
    - **M-5** "[fold: PR124] `w14s2_typed_shapes_errors` has one negative control (`unknown option`, api.rs:1853), which takes the "not a block key" path."
    - **M-6** "[fold: PR124] `kitrun::plate_lines` re-assembles the plate block (`kitrun.rs:481-498`) and its `k.admitted` (`--heir-holds-hot-path`) line is reached by no typed fixture: probe B-admitted-dropped (L492) keeps 11/11 green."
    - **M-7** "[fold: PR124 + PR127] Gate-script self-tests leave guards unkilled."
    - **M-8** "[fold: PR124] `w14s2_typed_callback_order`'s TRACE row claims "a later failure does not retract an already-recorded callback", but no integration run records a callback and then fails; the claim is carried only by the unit test `api::capture_tests::typed_capture_retains_callbacks_after_later_failure`, which does kill B-cap-clear-on-err (sole killer, 11/12 pass otherwise)."
  - Tests review, section "Nit":
    - **N-1** "Equivalent mutant: B-cap-failure-always (`failure_kind = self.failure` without the `result.is_err()` gate, api.rs `finish_typed`) keeps 12/12 green."
    - **N-2** "`fi_final_checklist_migrate_on_spend_any_shape` now uses the full `MIGRATE` text as its NEGATIVE needle (`!contains(want)` for the epoch-less card); a reworded stray line would slip past it."
- **Owning phase:** none (ownerless residue); re-grade an item if its text is touched.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `w14-stage2-fixed-shape-fix-r1-deferred-minors` — FIX review r1: the Minor, the Nits and the ungraded design concern, deferred

- **Surfaced:** 2026-11-01, `design/agent-reports/fix-w14-stage2-fixed-shape-r1.md` (FIX review r1, Claude, 0 C / 2 I / 1 M / 3 N; persisted on branch `fix/w14-stage2-fixed-shape` at `ea04a1d1`). Both Importants were folded into this document (fold r1).
- **Items** (titles quoted from the report; not fixed, RULES "Minors and Nits go to FOLLOWUPS"):
  - Section "Minor":
    - **M-1** "[fix-doc] (mixed card, epoch-less refuge at k ≥ 1)." The report suggests an architect line extending architect entry A to mixed cards.
  - Section "Nits":
    - **N-1** "[fix-doc] R3 describes `CURRENT_COMMAND` as "card strings, `--shape 0 --network signet …`"."
    - **N-2** "[fix-doc] R5's G2 and H2 cite lines 1223 and 1302."
    - **N-3** "[fix-doc] Two omissions:"
  - Section "Design concern (ungraded)":
    - "The shape id is template-derived, so a successor that changes a replacing shape's template breaks id matching."
- **Owning phase:** none (ownerless residue).
- **Status:** `deferred-minor`.
- **Tier:** `v0.1-nice-to-have`

### `w14-stage2-fixed-shape-fix-r2-deferred-minors` — FIX fold r1 scoped review (r2): the Minor, the Nits and the ungraded design concerns, deferred

- **Surfaced:** 2026-11-01, `design/agent-reports/fix-w14-stage2-fixed-shape-r2-scoped.md` (scoped review of fold r1, Sonnet, 0 C / 1 I / 1 M / 3 N; persisted on branch `fix/w14-stage2-fixed-shape` at `7d1b4918`). The Important was folded into this document (fold r2).
- **Items** (quoted from the report; not fixed, RULES "Minors and Nits go to FOLLOWUPS"):
  - Section "Findings":
    - **M-1** "I-2 assertion 3 gives no argv, tip or expected address". The report lists the executed live shape 1 and shape 0 addresses an assertion could pin.
    - **N-1** "sits at the end of item 2's `member` bullet, but it describes step 1"
    - **N-2** "Section 9 observation 1 keeps its old reasoning"
    - **N-3** "The new texts put single backticks around `--shape` inside code spans that already exist"
  - Section "Ungraded design concerns":
    - "Clause 3 reading."
    - "Dropped shapes."
- **Owning phase:** none (ownerless residue).
- **Status:** `deferred-minor`.
- **Tier:** `v0.1-nice-to-have`
~~~

## 9. STOPs

None. The sources compose without a clash: the architect's edits touch only the text after `{OWNER}`, `{UNKNOWN}` and the
`fj1_guard` base strings (the join), the reviewer's only words inside the destination strings, the choice line and the
deadline line, so the composed strings of 3.6 are fully decided.

Observations for the review (not STOPs; the wording is the sources' and is applied as written):

1. **"the member line above" in edit 3.1.** `mr address`'s deadline refusal prints the line `member (E, S): …; shape k (id …)`
   on stdout, so the cue exists there. `mr member`'s non-spending deadline refusal prints nothing on stdout (exit 1; command:
   `member CARD --network signet --epoch 0 --slot 0 --shape 0 --height 1265000 --time 1930000000 --accept-tip --seeds Q_A --as descriptor`,
   run on a two-shape card), so on that path there is no member line above; the only shape cue there is the refusal's own line
   "to spend from this member rather than hand it out, run `mr member` with `--for-spend` and `--shape 0`". Journey class:
   documentation only (the sentence asks for a check, hands out no address and runs nothing). Naming the cue would be a wording
   the sources do not decide, so it is left as decided. Fold r1 replaced this wording with FIX review r1 I-1's exact fix (`design/agent-reports/fix-w14-stage2-fixed-shape-r1.md`).
2. **Files beyond the spec, code and manual files the sources name.** The coverage map (`design/w14s2-fixed-coverage.tsv`, compared paragraph for paragraph with the
   focused spec by `scripts/w14s2-fixed-inventory.py`), the TRACE prose line 7052 and the pin `ci/toolkit-manual.rev` are in
   sections 6 and 7 with exact edits; the first fails a repository gate if left, the other two keep a statement true.
3. **"Citing this PR" in section 8** cites the branch and this document, since the PR number does not exist yet.
