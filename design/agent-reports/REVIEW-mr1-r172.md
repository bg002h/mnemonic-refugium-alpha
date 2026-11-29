# REVIEW-mr1-r172 — fold of r171 (emitted members, keep the card)

C / I / M / N = 0 / 0 / 5 / 5

Scope: `git diff origin/master -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` @ 05cbb9a11, with the r171 fold
(`git diff ed5f09116 05cbb9a11`) read in full. Sites: status entry
"Four build readings…" L4170-4295; the M11 / PR 41 marks (L2332-2337,
L2372-2376, L3919-3923); §2 L4804-4820; §5a L6866-6899; §7 SAME_ARGUMENTS
L11635-11638; `export` K! L14587-14596, privacy line L14935-14943, heir
file L14949-14953, the empty-run rules L15019-15097, *Members the row
check refuses* L15098-15141, the "finds nothing" definition
L15142-15147, the empty-scan causes L15198-15213; every "finds nothing"
site (L758, L6424-6448, L8155-8178, L8265, L9585, L12379-12388,
L15383-15387, L16214).

Build claims were checked against `origin/claude/project-thread-o0042a`
at fd427786c (fetched for this review): `mr-cli/src/export.rs`,
`mr-codec/src/{export,guard,eval,plates}.rs`, `mr-cli/tests/*`
(SAME_ARGUMENTS uses), `Cargo.lock` (clap 4.6.7).

## Status of r171 findings

- **I-1: fixed.** "Emitted" is defined once (§7 L15074-15079): a
  `--next` target the row check refuses counts when its descriptor
  lines print; they are produced before the refusal checks and print
  with the descriptor list. A targets-only run prints them, no call,
  "nothing to scan: …", exit 0. K! points at the definition. Three
  edge cases are left open (M-1 to M-3).
- **M-1: fixed.** SAME_ARGUMENTS is "the run's arguments less its
  `--next` and `--heir-file` values" (L11637), and the skip line gets
  the heir-file caveat. The caveat is now redundant (N-1). `--history`
  is not dropped (M-4).
- **M-2: fixed.** The reason is reworded ("The row check, not a seat,
  keeps such a member from every call"). The missing-seat lines print
  without the refusal. The head names every missing seat.
- **M-3: fixed.** All three marks now say "per card and slot, with
  descriptors only for a `--next` target".
- **M-4: fixed** in §7 and Build impact (2) (`check_member_tree`,
  `member_analysis`). §5a's warning paragraph does not say it (N-3).
- **M-5: fixed.** Both texts are given in full (§2 L4812-4820). The
  refusal's file-line text drops "if the path should be hardened",
  which is right, as the xpub shows it is.
- **M-6: fixed, with a contradiction** (M-5 below). There is a
  "keep this card" clause, a definition of "finds nothing", a
  pointer at each site, and an empty-scan cause line.
- **N-1, N-2, N-4: fixed.** `guard.rs` `written_form_member` (L720-727)
  and `export.rs` `member_skips` (L1465-1469) exist at fd427786c with
  the quoted text.
- **N-3: fixed.** One cause form "(owner policy, which `create`
  refuses: <cause>)", every head spelled whole, and no repeated
  seating.
- **N-5: fixed.** The privacy line has a variant, and "not for Core or
  a signer" is gone ("which Core may then take" for the lowered
  corner).

## Minor

**M-1. Whether a no-descriptor target is "emitted" is stated two ways.
In a refused run its <reason> may never print.**

- §7 (L15074-15077): a member is emitted "when the run prints its
  descriptors … in that member's descriptor lines". The card cause
  "the row check refuses it (owner policy; no descriptor can be
  written for it)" (L15090-15091) only makes sense if a no-descriptor
  target is *not* emitted.
- Status (2) (L4206-4207): "emitted when its descriptors are printed,
  these lines included". "These lines" can be read as every head,
  the no-descriptor heads among them.
- K! (L14590-14591): "a `--next` target the row check refuses counts",
  with no exception for one that has no descriptor.

The readings give different exit codes. Take
`--next 0:<d8>:E/s` for an ill-typed member, the common case for a
card of another release. Read one way, the run is "nothing to scan",
exit 0. Read the other way, it is "nothing to export: …", exit 1.

Under the exit-1 reading there is a second problem. A refused run
"prints the network line alone" before the refusal (L14929-14931). The
no-descriptor head is not one of the lines a refused run is said to
print (missing-seat, undecided, set-aside, card-cause). So the user who
followed the skip line's command never sees the <reason>: the
card-cause line says only "no descriptor can be written for it".

A no-descriptor head is also printed per seating but is not counted
under K!. Under `--try-seatings`, a seating-independent line could
repeat for every seating with no bound.

Fix:
- Say in §7, K! and status alike that a target with no descriptor
  under any seating is not emitted.
- Say that its heads print in a refused run too, before the refusal,
  as the missing-seat lines do.
- Print a seating-independent <reason> head once per target, not per
  seating.

**M-2. "A run whose only emitted members are such targets … prints no
call" ignores bundle and discovery descriptors.**

L15079-15083 keys the "nothing to scan" close to *members*. A run of
`--next 0:<d8>:E/s --next 0:A/24/0:86:0` has the skipped target as its
only emitted member, but it also has a bundle account to scan. Read as
written, it prints no call and closes "nothing to scan", which drops
the account's scan. The empty-run rule it replaces counts "members,
bundle accounts and discovery accounts together" (L15025-15027).

Fix: "a run whose only emitted descriptors are such targets' lines
(no other member, bundle or discovery account)".

**M-3. A skipped target now lets a card escape the missing-seat
refusal, and the two rules on it disagree.**

Take a card with two targets:
- a skipped member whose descriptors print (now emitted);
- an ordinary member missing a seat in every seating.

The rules disagree on that card:
- **The refusal rule** (L15019-15024) refuses a card "which emits none
  of them for want of a seat". This card emits one, so it is not
  refused.
- **The closing sentence** (L15095-15097) says "A card whose targets
  lack a seat for any member they could emit gets the missing-seat
  lines and refusal above". That refuses it.

The outcome under the first rule is wrong too. With no other
descriptors, the run closes "nothing to scan: the members the `--next`
targets name are skipped (above)", exit 0. That is false of the
seatless member, which is not skipped. Before r171 the skipped target
was not emitted, so the card was refused.

Fix: say that a skipped target's lines never stand in for a member the
card lacks a seat for: the refusal is judged over the targets the row
check does not refuse. Or narrow the close to runs whose every member
target is skipped.

**M-4. SAME_ARGUMENTS keeps `--history`, so the build's `--history`
next-window command repeats it.**

The new definition removes only `--next` and `--heir-file` (L11637).
In a `--history` run the build prints the gap rule's continuation as
"`mr export SAME_ARGUMENTS --history --next <k+1>…`":
- `mr-codec/src/export.rs` `gap_continuation`, L1003-1010;
- pinned in `m12_export_history.rs` L34, `m12_export_fold.rs` L274 and
  L298, and the `export_oh_history` snapshot.

Filled in by the definition, that is `--history … --history`. `export`
declares `history` as a plain `#[arg(long)] bool` (`mr-cli/src/export.rs`
L66-67) under clap 4.6.7, which by default refuses a flag given twice
(a usage error).

The spec's own discovery-hit stem (L14479) is printed only on quick
runs, so it is unaffected. The `--history` next-window command is
implied by "Every next-window command `export` prints, quick or
`--history`, carries the run's targets" (L14903-14904) and L14780.

The fold took up r171's "say it once, for every `export` stem" and
missed this stem. Build impact does not mention it.

Fix: add `--history` to what SAME_ARGUMENTS leaves out. Or have the
`--history` continuation omit `--history`. Then name the build site and
its tests in Build impact (2).

**M-5. "Never finds nothing" and "check by hand before taking this run
as empty" give two different retirement rules.**

- **The definition** (L15142-15147): "a card with a skipped slot never
  finds nothing, as its skipped members may hold funds that only a
  recovery by hand … can check". The old card is kept forever, even
  after a check by hand.
- **The empty-scan cause line** (L15209-15212), which the user actually
  sees: "check its members' descriptors by hand before taking this run
  as empty". That implies a check by hand *does* let the run count as
  empty, so the card can be retired.
- **The skip line** says "keep this card", unconditionally.

The definition also mixes a run property with a card property. It
opens "it skips no slot", which is the run's. It closes "a card with a
skipped slot never…", which is the card's. A run with a narrower
`--epochs` (the size case skips only epochs at or past the threshold)
skips nothing, and by the first wording it "finds nothing".

Fix: choose one rule. Either "until a run on it skips no slot and finds
nothing, or its skipped members' descriptors, checked by hand, hold
nothing", and make the cause line and skip line agree. Or keep "never",
and reword the cause line to "do not take this run as empty". Also tie
the definition to a run over the card's whole range.

## Nit

**N-1. The heir-file caveat on the skip line is now redundant, and
where it goes is unclear.** SAME_ARGUMENTS already leaves out
`--heir-file`, so the printed command runs as printed. The appended
", without `--heir-file`, which covers the whole run" (L15110-15111)
lands after "EPOCH one of those epochs". The `--next 0:ENTRY` precedent
(L15061) needs the caveat because it has no SAME_ARGUMENTS. Drop it
here, or say where it is inserted.

**N-2. Missing-seat wording, two small gaps.**
- **One seat.** "seats @<i>, @<j> missing" (L15136) reads "seats @3
  missing" when one seat is missing. Say "seat @<i> missing" for one.
- **Which parenthetical.** Take a targets-only run whose skipped target
  lacks a seat in every seating. It gets both the card-cause line and
  the missing-seat lines, then the empty-run refusal. The spec does not
  say whether that refusal ends "(each card's cause is named above)"
  or "(each card's missing seats are named above)" (L15057-15060,
  L15073-15074).

**N-3. The size phrase is defined only in §7 `export`.**
- §5a's warning paragraph (L6892-6895) still says only "<refusal> (the
  row check's … own text)". The status entry says the warning names the
  size "as such". Add the phrase to §5a, where the warning is defined.
- In the size case the no-descriptor head prints the same phrase twice,
  as <cause> and as <reason>. This is harmless.

**N-4. The privacy line's variant leaves "and so every address".** It
reads "every descriptor but the skipped members' (named in the file),
and so every address, of these sets" (L14940-14943). That still claims
every address, including the skipped members'. Consider "and so every
address of those descriptors".

**N-5. Smaller gaps.**
- **The skip line in its own run.** The skip line prints in the very
  `--next 0:<d8>:E/s` run its command prescribes, and offers that
  command again. Consider leaving out the tail for a slot whose skipped
  members are all targets of the run.
- **Tests in Build impact (2).** The test list omits:
  - the empty-scan cause line;
  - the privacy-line variant;
  - the heir file's truncated skip line;
  - the `--heir-file` caveat.

## Checked, no finding

- **Line length and pronouns.** Every added line in the full diff is
  ≤ 74 characters (checked by script). There are no gendered pronouns.
- **Balance.** Parentheses, double quotes and backticks balance in:
  - the status entry (L4163-4300);
  - §2's two refusal texts;
  - the privacy line;
  - the empty-run block;
  - *Members the row check refuses*;
  - the empty-scan causes;
  - the SAME_ARGUMENTS sentence.
- **Printed "keep until `mr export` on it finds nothing" texts.** The
  kit note (L8170), checklist and order-of-a-move prints (L6424, L9585,
  L12388) and §7a (L15383) are still correct under the definition. The
  run that would "find nothing" prints "keep this card: its skipped
  members may hold funds" itself. The definition's section list (§4,
  §5c, §7 `create`, §7a) matches every prose site (L6428, L8155, L8265,
  L12379, L15387).
- **The heir file.** It carries the skip line up to "may hold funds"
  (L15112-15113), and the "leaves out" list matches (L14952-14953).
  `--heir-file` with `--next` is still refused, so a targets-only run
  never writes one.
- **The §2 refusal texts against the build.** `plates.rs` L182
  `STRIPPED_RECORD_HINT` and L683 (`"the record's path has no hardened
  step, but its xpub's last step is hardened: {HINT}"`) match the
  `--keys` form with `<flag>` = `--keys`. Build impact (4) correctly
  says each site needs its own file-line text.
- **The next-window stems against the build.** `next_args` re-appends
  the run's targets (`--next k:<t>` each), which is consistent with
  SAME_ARGUMENTS leaving out `--next` and with "carries the run's
  targets".
- **The superseded marks** (L2335-2337, L2375-2376, L3922-3923) now
  match the design.
- **The K! text** points at the single definition. r170's "per
  seating" counting is kept.
