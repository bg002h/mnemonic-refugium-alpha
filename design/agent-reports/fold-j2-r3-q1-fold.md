# J2-OPEN-R3 Q1 fold: option D (owner 2026-10-14)

Fold author: Opus, high. Worktree `spec/fold-j2`, base `42eb3ca0`.
Commits: `d0a6d47f` (SPEC and TRACE), `50b995df` (FOLLOWUPS), then this
report. Inputs: the two architect reports
(`fold-j2-r3-q1-architect-opus.md`, `fold-j2-r3-q1-architect-fable.md`)
and the owner's ruling "Approved" (option D, consensus rounds skipped).

**Stops: 0.** No `J2-OPEN-R3 Q2` marker was needed (see "The merge").

## The merge: the flag source

- Opus: the flags the refused run was given, plus those a card given to
  it (`--addendum-to`, `--card`) was made with.
- Fable: the flags any card of this set was made with (its kit notes'
  re-mint line), plus any the successor's refusal names.
- **Merged: the union.** "…" holds every consent flag the refused run was
  given, every flag a card of this set was made with, and each flag the
  successor's refusal names (the run-again). Item 9 defines "a card of
  this set" as each card of this set's chain and each card the refused
  run was given, retired cards included, so it covers both architects'
  card sets.

**Why the union is a safe superset, not a choice between them.** Adding a
consent flag can never produce a different card or a refusal, so the
union's outcome is the same as either source's or better: the same card,
and at most as many runs. Machine-checked on the real `mr` (built here,
`mr 0.1.0-dev (42eb3ca0)`; the code has not changed since the architects'
`33b2f6bb`, `git diff --stat 33b2f6bb 42eb3ca0` touches only their two
reports):

- A two-shape card (J1_TEMPLATE plus `wsh(multi(2,@0,@2))`, testnet
  records from the tests' literals, seat map B,D,C) with no consent flag:
  exit 1, stderr exactly `mr: seat @0's seed alone spends now, and the
  same seed sits in a multi-key quorum at seat @0: whoever holds its device
  holds that quorum key too; pass `--hot-cold-seed` to accept`, stdout 2
  lines, 0 "card digest" and 0 "mr1".
- The same card with `--hot-cold-seed`: exit 0, `card digest:
  127cd1f376e1df28`, and the kit notes read "the consent flags
  (`--hot-cold-seed`)".
- The same card with all 12 of item 9's flags: exit 0, **the same
  `card digest: 127cd1f376e1df28`**. The extra flags were warned
  (`--reorder-slot`, `--far-slot`, `--open-slot` "…; the flag changes
  nothing", `--heir-holds-hot-path` "is not needed here") or silent.
- In code, `create/policy.rs:139` sets an `--open-slot` consent bit only
  when the row would refuse without it, so an unneeded `--open-slot`
  changes no card byte. The other consents only gate a refusal
  (`Verdict::apply`, `hot_cold_guard_card`, `same_seed_guard`, the kits'
  hot-path decision).
- Run what you print: each of the 12 is a plain `#[arg(long)]` bool in
  `crates/mr-cli/src/create.rs`, with no `conflicts_with` or `requires`,
  and none is read by a usage check. They are read only in the guard and
  kit stages (`create.rs:3049`, `3066`, `3130`, `3138`, `3380`, and
  `remint_inputs`). T16 is about `--seat-map` only. So adding a copied
  flag or the refusal's flag to any printed command cannot hit a usage
  refusal.

**Walks, following the printed clause literally**:

- **RS2A**, AT21 (2).
  - What she copies: the run was given no consent flag, and RS2 and RN
    were made with none, so none.
  - Run: the root is read, then refused with the line above (@0 spends
    alone in RS2's shape and sits in the added quorum), and nothing is
    made.
  - She adds `--hot-cold-seed` and runs again: the root prompt again, and
    exit 0 (the row's old pin).
  - The clause adds no `--replace`, `--keys`, `--word1` or `--seat-map`,
    so it cannot cause a wrong card or a wrong seat binding.
- **RH's addendum**, AT21 (2) with the hot source line after "…, and run
  the command again)".
  - Same as RS2A. In `hot_cold_guard_card` the first single seat is @0.
    The quorum seats with @0's seed other than @0 are none (@3 is G, and
    J4_SHAPE_1 has no quorum), so the hit is @0 itself: "seat @0 … at
    seat @0".
- **AHN0**, AT18 line 4, not in root mode.
  - Same as RS2A. HN0 was made with no flag and AHN0's run was given none.
  - The hot seat @2 (child of B) is in no quorum, so the line is "@0 …
    at seat @0".
- **A set made with a row consent flag**: no J1 or J2 fixture has one, so
  I built one.
  - First card X: `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1100000))))`,
    `slots classic`, `delta-blocks 10000`. Without `--small-delta`:
    exit 1, last line "override: --small-delta". With it: exit 0, digest
    `c9c1b04afc4cdb06`, and the kit notes read "the consent flags
    (`--small-delta`)".
  - A successor-like card holding that shape plus `wsh(multi(2,@1,@2))`,
    with the copied `--small-delta`: exit 0 at once (digest
    `b106afa649d79764`). Without it: exit 1, "override: --small-delta".
  - Both architects' sources include this flag, so the union gives the
    same command.
- **AN0 and AN8**: their runs were given none, and N0 and N8 were made
  with `--hot-cold-seed`, so both pass at once.
- **RBA to RBR**: needs none (quorum-only shapes) and passes at once.

**TRACE structure (a choice between the architects' texts, stated).** I
took Opus's form: each of the three rows whose successor needs a flag no
card was given now pins both runs, the literal first run (exit 1, the
refusal line exactly, as stderr's last line, since a `--root -` run
prints the root's lines first) and the run-again (exit 0, the old pin).
I did not add Fable's two new rows
(`fj2_at21_consent_flag_refused_by_name`,
`fj2_at18_consent_flag_refused_by_name`), because they would duplicate
those two-run rows. The refusal line is the one reproduced above on the
same shape layout.

## Changes (line numbers at `d0a6d47f`)

**SPEC** `design/SPEC_refugium_mr1.md`
- 9996-10001, status block: Q1 is now ruled (option D) and C is filed
  for J3.
- 10018-10019, Build impact (2), and 10042-10044, Build impact (8): "…
  consent-flag clause and its run-again sentence (r3 I1, J2-OPEN-R3 Q1)".
- 21800-21802, §5e opening: "… the status block gives each ruling,
  J2-OPEN-R3 Q1's in item 9 of *What J2 changes in §5d*)."
- 21837-21872, item 9 rewritten. The `<!-- J2-OPEN-R3: Q1 -->` marker
  and its paragraph are deleted.
- 22131-22136, AT21's clause.
- 22207-22208, AT21's *hot source line* bullet: the last words quoted are
  now "…, and run the command again)".
- 22383-22388, AT18 line 4, slots form. 22392-22397, 8-shapes form.

**TRACE** `design/TRACE_mr_v0_1.md`
- 6400-6403, header: "The owner ruled every J2 open question
  (2026-10-14), J2-OPEN-R3 Q1 last (option D: spec §5e, *What J2 changes
  in §5d*, item 9: which consent flags "…" stands for in AT18's line 4
  and AT21's option (2)); no row is gated on an open question."
- Rows changed (Gate "J2-OPEN-R3 Q1" cleared on all nine that had it):
  - `fj2_flag_root_letters_values` (6568): Gate only.
  - `fj2_at21_text` (6575): new clause in the pinned line.
  - `fj2_at21_option2_runs` (6577, not gated): fill note now reads "(no
    consent flag: RBA's run was given none and RB was made with none; RBR
    needs none, since no seat spends alone in RB's or RBA's shape, and
    passes at once)".
  - `fj2_at21_cosigner_seat_ordinary` (6578): Gate only. It inherits
    `fj2_at21_text`.
  - `fj2_at21_no_live_root_seat` (6580): new clause. The fill now has no
    consent flag ("since RS2A's run was given none and RS2 and RN were
    made with none"). First run: exit 1, stderr's last line exactly the
    hot/cold line, stdout with no "card digest:". Then "(the clause's
    run-again) the same command with `--hot-cold-seed` added, stdin
    `root_with_letters("E")`: exit 0", with AT26b as before.
  - `fj2_at21_hot_parent_root_made` (6583): new clause. The fill has no
    consent flag ("the addendum run was given none and RH was made with
    none"). Exit 1 with the line, then the run-again with
    `--hot-cold-seed`: exit 0.
  - `fj2_at18_slots_text` (6613): new clause.
  - `fj2_at18_slots_runs` (6614): "`--hot-cold-seed`, which N0 was made
    with, as its kit notes list it; AN0's run was given no consent flag;
    it passes at once".
  - `fj2_at18_eight_shapes` (6615): new clause. Fill: "(N8 was made with
    it, as its kit notes list it; AN8's run was given no consent flag; it
    passes at once)".
  - `fj2_at18_hot_line` (6616): the fill has no consent flag ("AHN0's run
    was given none and HN0 was made with none"). Exit 1 with the line,
    then the run-again with `--hot-cold-seed`: exit 0 and AT77 as before.
- The refusal line pinned in the three two-run rows: "mr: seat @0's seed
  alone spends now, and the same seed sits in a multi-key quorum at seat
  @0: whoever holds its device holds that quorum key too; pass
  `--hot-cold-seed` to accept".

**FOLLOWUPS** `design/FOLLOWUPS.md` (`50b995df`)
- 3408, `mr-fold-j2-build` "(2), (8) r3": the new clause, the two-run
  rows, `fj2_at21_option2_runs` added. Still `owed-to-build`.
- 3527, the r2 ungraded consent-flag concern now notes Q1's ruling.
- 3533-3541, `mr-fold-j2-r3-open-questions`: Disposition added, status
  `resolved d0a6d47f`.
- 3543-3551, new entry `mr-fold-j3-successor-consent-flags` (option C;
  `deferred`; owning phase: fold J J3 spec).

## Checks (gate output, in `d0a6d47f`'s message)

- `python3 scripts/trace-quote-check.py`: "3932 rows with a Quote column:
  3311 quote spec text, 621 cite none; 192 rows with a quote the spec
  does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist
  entries; 0 unparsed", exit 0. No allowlist entry was added.
- `python3 scripts/test_trace_quote_check.py`: "Ran 22 tests … OK".
- `grep -n 'J2-OPEN-R3'` finds no open marker. Six lines remain, and each
  records the ruling: SPEC 9996 (status), 10019 and 10043 (Build impact
  (2), (8)), 21801 (§5e opening), 21838 (item 9's heading), and TRACE
  6401 (header).
- `git diff --stat 42eb3ca0 -- scripts/ design/DESIGN_fold_J.md`: empty.
- The edits were applied by a script that asserts each old text occurs
  exactly once (five occurrences for the TRACE clause, nine for the
  Gate).

## New user-visible wording, verbatim (for the owner's wording pass)

The printed clause is the same in AT21 (2) and in both of AT18's line 4
forms. It follows "a room successor takes every shape from <file>, and
one left out is dropped ":

> (… also takes every consent flag, such as `--hot-cold-seed`, that this
> run was given or that a card of this set was made with, as its kit
> notes list them; the successor holds every shape on one card and checks
> them together, so it may still refuse, naming a flag and why, before
> anything is made: add the flag if you accept it, and run the command
> again)

In AT21, when the hot source line prints, "; seed <P'> is the new root's
child: …" follows it. In AT18 a "." follows it.

The wording takes Opus's sentence frame ("the successor holds every shape
on one card and checks them together", "add the flag if you accept it")
and states the union source in the words of the old clause ("that this
run was given or that a card of this set was made with") plus Fable's
"as its kit notes list them". The refusal the user then meets is
today's, unchanged (the line above).

## Not decided here (for the controller)

- Opus's out-of-scope note: no chain-wide hot/cold check exists. RS2
  plus an option-(1) RS2A addendum leaves @0 spending alone on one card
  and in a 2-of-2 on the other, with no `--hot-cold-seed` consent
  anywhere. That is J1's chain-wide checks, not Q1. Not filed by this
  fold.
- Opus's point 2: the re-mint note's consent list is confirmed only on a
  first card's kit, because J1's later-card kits are unbuilt. If a
  later-card kit leaves the list out, the user misses that flag, and it
  is caught by the predicted refusal (fails closed).

author: Opus, high
