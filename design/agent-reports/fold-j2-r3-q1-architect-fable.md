# J2-OPEN-R3 Q1: which consent flags "…" stands for (architect report, Fable)

Architect: Fable, high effort. Read-only on `spec/fold-j2` at `33b2f6bb`
(SPEC, TRACE, FOLLOWUPS untouched; nothing committed). Inputs:
`design/agent-reports/fold-j2-spec-r3.md` (I1), `fold-j2-r3-fold.md`,
SPEC §5d *The successor command* / *What "…" stands for* (L21260-21345),
§5e items 8-9 and the Q1 paragraph (L21823-21870), AT21 (L22110-22208),
AT18 (L22349-22392), the J2 steps (L22550-22580), §6 *Per shape*
(L22614-22623), §5d *Chain-wide checks* (L20886-20920), §7 kit notes'
re-mint line (L26244-26258); TRACE fixtures (L6088-6170, 6440-6530) and
the nine gated rows (L6569-6617); `crates/mr-cli/src/create.rs`,
`create/policy.rs`, `create/kitrun.rs`, `mr-codec/src/guard.rs`, `hot.rs`,
`kits.rs`, `error.rs`; the real `mr` built from this worktree
(`cargo build --locked -p mr-cli`, `target/` in the worktree;
`mr 0.1.0-dev (33b2f6bb)`).

## 1. Pick

**D: option B's substance, reworded.** "…" stands for every consent
flag *the successor needs*; the user types the flags a card of this set
was made with (its kit notes list them, verbatim, in the re-mint line)
and any flag the successor's refusal names; the printed clause itself
says that a flag left out is refused by name before anything is made,
and to add it and run the command again. `mr` computes nothing at print
time in J2; computing the list at print time (C) is filed for J3, and
even C keeps the run-again sentence (§4: the successor's tip is not
known when AT18 or AT21 prints).

Grade under the owner's likelihood test: under D no printed command
fails as printed (the print defines "…" by the kit notes and the
refusal, and says what the second run is); every divergence fails
closed, exit 1, naming the flag, with no card made; no wrong card, seat
binding or data. Residual r4 risk, stated in §3.

## 2. Machine-settled facts

**2a. Every flag item 9 lists exists in clap with that spelling.**
`./target/debug/mr create --help | grep -c -- "--<flag>\b"` printed `1`
for each of `--hot-cold-seed`, `--accept-deadline`, `--small-delta`,
`--same-seed`, `--lockup-slot`, `--lockup-no-window`, `--reorder-slot`,
`--far-slot`, `--open-slot`, `--accept-set-end`, `--accept-anchor`,
`--heir-holds-hot-path`. Item 9's twelve are `REMINT_CONSENT_FLAGS`
(`kits.rs:874-892`, 17 flags) minus the five input-acceptance flags
(`--accept-tip`, `--accept-typed-letter`, `--accept-12-word`,
`--accept-seed-language`, `--accept-stub-mismatch`), which no shape
needs. The list is right.

**2b. An unneeded consent flag is never refused by today's `create`.**
Run 1, every one of the twelve given on a card that needs none
(`wsh(multi(2,@0,@1))`, two testnet records from the tests' literals,
tip 1000000/1900000000):

```
mr create --network testnet --shapes unneeded.shapes --height 1000000 --time 1900000000 \
  --keys "@0=[5bd0c5f2/270028'/1'/0']tpubDCeW…" "@1=[59ead534/270028'/1'/1']tpubDCBg…" \
  --seat-map B,C --role alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths \
  --hot-cold-seed --reorder-slot --far-slot --open-slot --accept-deadline --small-delta \
  --same-seed --lockup-slot --lockup-no-window --accept-set-end --accept-anchor --heir-holds-hot-path
exit 0
stderr:
warning: `--hot-cold-seed`: no seed sits both at a seat that alone spends within the short-delay threshold and in a multi-key quorum; the flag changes nothing
warning: `--reorder-slot`: no row of this card needs it at `create`; the flag changes nothing
warning: `--far-slot`: no row of this card needs it at `create`; the flag changes nothing
warning: `--open-slot`: no row of this card needs it at `create`; the flag changes nothing
warning: one epoch (no delta): this set never ends, and funds sent to it are found by scanning its 1 slot
warning: `--heir-holds-hot-path` is not needed here
```

Five are warned; the other seven (`--accept-deadline`, `--small-delta`,
`--same-seed`, `--lockup-slot`, `--lockup-no-window`, `--accept-set-end`,
`--accept-anchor`) are taken in silence: `Verdict::apply`
(`guard.rs:347-362`) refuses only `(Refuse, flag, !given)` and otherwise
returns its lines, and `same_seed_guard` (`hot.rs:546-582`) reads
`accept` only on a matching pair. So the fold report's "warned, never
refused" is right for `--hot-cold-seed` and the row consents and
over-states the rest: silent, never refused. Copying a card's flags is
safe either way. The same run's kit notes list every flag given but the
unneeded `--heir-holds-hot-path` ("the consent flags (`--open-slot`,
`--accept-deadline`, `--small-delta`, `--same-seed`, `--lockup-slot`,
`--lockup-no-window`, `--reorder-slot`, `--far-slot`, `--accept-set-end`,
`--accept-anchor`, `--hot-cold-seed`)"), so a user who copies a card's
kit-notes line can carry unneeded flags into the successor: harmless, as
above.

**2c. The RS2A / AHN0 successor moment, reproduced with today's `create`.**
Run 2, J1's template beside a quorum holding @0 on one card (what the
room successor's <file> holds), no consent flag:

```
mr create --network testnet --shapes successor.shapes … (same keys, seat map, roles, tip, sibling answer)
exit 1
stderr: mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept
```

No card on stdout (2 lines, the template echo). Run 3, the same with
`--hot-cold-seed`: exit 0, stderr "warning: `--hot-cold-seed`: seat @0's
seed alone spends now, and the same seed sits in a multi-key quorum at
seat @0: whoever holds its device holds that quorum key too", and the
kit notes' re-mint line reads "… the consent flags (`--hot-cold-seed`),
and `--sibling` …". So (i) the refusal names the flag, (ii) nothing is
made, (iii) the kit notes record the flag a card was made with (spec §7
kit notes L26248-26258: "the consent flags the run was given, of
`--open-slot` … `--hot-cold-seed` and `--heir-holds-hot-path`").

**2d. Every guardrail refusal names its flag.** `Verdict::refusal_text`
(`guard.rs`) ends "override: <flag>" (the spec's own wording, L5828);
`Error::SameSeed` ends "pass `--same-seed` to accept" (`error.rs:1705`),
`Error::HotColdSeed` "pass `--hot-cold-seed` to accept" (`error.rs:1753`),
the heir hot-path refusal "rerun with `--heir-holds-hot-path` to hand it
the hot path, or drop `hot`" (`error.rs:2742`).

**2e. The need is joint, not the addendum's.** `--hot-cold-seed` "stays
card-wide" (§6 *Per shape*, L22622); the chain-wide checks 1-7
(L20886-20920) carry no hot/cold test. So RS2A's card alone
(`multi(2,@0,@2)`) would not have needed the flag; the successor needs
it because <file> puts that quorum on one card with RS2's
`or_d(pk(@0),…)`. The fold's clause "that this addendum's shapes need"
is therefore imprecise (a reviewer can call it false), and the fold's
rationale "the refused addendum run stopped before them" is half of it.
D says "the successor needs".

**2f. The tip is required and the root is read before the guardrails.**
`create` without `--height --time`: "mr: create needs the tip: --height
H --time T …" (exit 1), so an addendum run always holds a tip when it
prints AT18 or AT21. In `create.rs`, `rootrun::read_roots` is at line
2149 and `policy::guards` at 2380 (the hot/cold test at 3130), so a
`--root -` successor refused by a guardrail has already read the root at
its prompt: under B/D the run-again in AT21 (2)'s path types the root
again. Closed, nothing made, but a cost worth saying in item 9.

**2g. Which fixtures' first cards took a consent flag.** TRACE L6094-6098:
N, X, S, SA and R take `--hot-cold-seed` (N.shapes block 1's `pk(@0)`
spends alone beside block 0's quorum); N8 takes it (L6521-6523); RN is
`root_fixtures::j1()` and RH `j4()`, whose `extra_args` carry no consent
flag (`root_fixtures/mod.rs:449-458, 637-655`); HN takes none
(L6156-6161). So AN0's and AN8's successors inherit the flag from their
first card, and RS2A's, RH's and AHN0's successors need a flag no card
of their set was made with.

## 3. Grading A, B, C, D against the likelihood test

The test (RULES.md): a printed command that fails as printed stays C or
I however rare; a clean refusal is Minor only when it fails closed, no
printed command fails as printed, and the path needs two or more
unusual conditions.

**A (reviewer's text: the first card's flags).** Fails the test. On
RS2A, RH and AHN0 the fill is empty (2g), and the successor is refused,
exit 1, with 2c's text: the command fails as printed, with no unusual
condition. The moment is the typical one, not a corner: the first card
is the owner-heir template (`or_d(pk(@0), heir after a delay)`, J1's and
every root journey's), and "adding a person" most naturally adds "me and
them" (`multi(2,@0,@<s>)`), which is exactly the hot/cold pattern. Three
of the five run-what-you-print rows contradict the clause they test.
Under the last-round rule an Important in r4 freezes J2, so A is out.

**B as written.** Fails closed; no wrong card. Two reviewer handles: (i)
"that this addendum's shapes need" is imprecise (2e); (ii) the fill
names a need the user cannot evaluate before running, and nothing in
the print says what happens then, so a reviewer can grade the first run
as a command that fails as printed. Both are text defects of the kind
the thrash breaker freezes on.

**C (`mr` computes the flags at print time).** The only option whose
first run passes in most cases, but not all (§4: the tip), so it keeps
D's run-again sentence anyway; and it is new mechanism text plus a
build in the last round. J3.

**D.** The print defines "…" by two things the user can read (the kit
notes' re-mint line; the refusal) and states the second run. Followed
literally: she copies the cards' flags (possibly unneeded ones, warned
or silent, 2b), runs; either it passes, or it is refused by name with
nothing made, she adds the flag and runs again, and it passes (2c; rows
in §5 pin both runs). No wrong card, seat binding or data; every path
closed. Grade: not a fail-as-printed, because the printed fill rule
includes the refusal's flag and the run-again; the divergence class is
*documented default*, printed where it happens. Residual risk: an r4
reviewer may still read "add it and run the command again" as a printed
command that needs two runs. Answer in the brief: the owner rules this
question now (the fold's STOP), C cannot remove the second run either
(§4), and the cost of the second run is one more root prompt (2f), not a
card.

## 4. C: what `mr` would need at print time, and the cost

At step 7 of the `--addendum-to` run (where AT21 and AT18 print) `mr`
holds: the chain's shapes (each card carries its templates and slot
tables; the Evaluators are rebuilt from them as for `address`), the
addendum's `--shapes` (just read), hence <file>'s content; the hot seat,
every kept seat's letter and, on a card with the TLV, fingerprint (the
chain); the added seats' letters and keys (argv); the tip, lead, horizon,
`--own-wallet` marks and roles (argv; the tip is required, 2f). So a dry
run of step 10's consent guardrails is buildable: build the successor's
Evaluators as `create.rs:2362-2374` does (`Evaluator::from_walk(…)
.with_chain(s_total, base)` per shape, room 16), then loop
`policy::guards` + `hot_cold_guard_card` + `same_seed_guard` + the kits'
hot-path decision with all consents false, adding each flag an
`Error::Guardrail{flag}` / `SameSeed` / `HotColdSeed` / heir hot-path
refusal names and re-running until it passes (at most twelve passes) or
a non-consent error stops it (then print no part and fall back to D's
clause). Build: roughly 150-300 lines in mr-cli on top of J1/J2's
unbuilt chain code, plus a new part "6b" in §5d's composition (REMINT
order), its fallback, and rows.

What `mr` cannot have: **the successor's tip.** The successor runs days
later (after every holder exports a key at its new path, AT18 line 2);
the deadline, small-delta, anchor, set-end and per-slot tests run at the
first receivable epoch of *that* tip (`policy.rs:122-174`,
`try_first_receivable_epoch(tip, lead)`), so a flag C computes today can
be short tomorrow, and the print still needs "a flag left out is refused
by name: add it and run again". C buys fewer second runs (nearly all of
them for `--hot-cold-seed`, the typical case), not a whole command.
Sonnet-proof text for C is writable, but it is new mechanism in the
last spec round, and its own r4 Importants would freeze J2. File it for
J3 (text in §5, FOLLOWUPS).

## 5. Replacement text (ready to paste)

Conventions: the printed clause sits outside the command's one backtick
pair (§5e item 8); `--hot-cold-seed` inside it keeps its own pair, as
now.

### 5a. §5e item 9 (replaces L21832-21840 whole)

```
9. *The successor command*, *What "…" stands for* (review r3 I1;
   J2-OPEN-R3 Q1, owner 2026-10-14): in a command a §5e row prints
   (AT18's line 4, AT21's option (2)), "…" also stands for every consent
   flag the successor run needs, of `--hot-cold-seed`,
   `--accept-deadline`, `--small-delta`, `--same-seed`, `--lockup-slot`,
   `--lockup-no-window`, `--reorder-slot`, `--far-slot`, `--open-slot`,
   `--accept-set-end`, `--accept-anchor` and `--heir-holds-hot-path`,
   typed as for any `create`. `mr` does not compute them when it prints
   the command (a print-time dry run is J3's: FOLLOWUPS
   `mr-fold-j3-successor-consent-flags`); the line says what to type, in
   the clause AT18 and AT21 give, and this is why: a room successor runs
   §6's guardrails over every shape <file> holds, on one card and at the
   successor's own tip, so it can need a flag no card of this set
   needed (`--hot-cold-seed` when a seat that spends alone in one shape
   sits in a quorum of another, as RS2A's and AHN0's successors do;
   `--hot-cold-seed` is card-wide, §6 *Per shape*, and no chain-wide
   check tests it), and the refused addendum run stopped at step 7,
   before its own guardrails. The user types each flag a card of this
   set was made with (each card's kit notes' re-mint line lists them, §7
   `create` kit notes, "the consent flags (…)") and each flag the
   successor's refusal names. A flag the successor does not need is
   warned (`--hot-cold-seed`, `--reorder-slot`, `--far-slot`,
   `--open-slot`: "the flag changes nothing"; `--heir-holds-hot-path`:
   "is not needed here") or taken in silence (the other seven), never
   refused; a flag left out is refused by name before anything is made
   (§6's "override: <flag>" line; §5c's "pass `--hot-cold-seed` to
   accept" and "pass `--same-seed` to accept"; the hot-path refusal's
   "rerun with `--heir-holds-hot-path`"), exit 1, in step 10 after the
   seeds, roles and sibling answer are read and, in a `--root -` run,
   after the root is read at its prompt, so the run again types the root
   again.
```

Then delete the `<!-- J2-OPEN-R3: Q1 -->` marker and its paragraph
(L21842-21870).

### 5b. The printed clause (AT21's line and AT18's line 4, both forms)

Replace, in each of the three places, the text from " (… also takes
every consent flag, such as `--hot-cold-seed`, that a card of this set
was made with or that this addendum's shapes need)" with:

```
 (… also takes every consent flag the successor needs: each a card of this set was made with, as its kit notes list them, and any its refusal names, `--hot-cold-seed` when a seat that spends alone in one shape sits in a quorum of another; a flag left out is refused by name before anything is made: add it and run the command again)
```

- AT21 (L22130-22132): the line then ends there, as now (the hot source
  line, when it prints, follows with "; ").
- AT18 line 4, slots form (L22379-22381) and 8-shapes form
  (L22385-22387): the clause then "." as now.

### 5c. Other spec sentences

- AT21, *The hot source line* bullet (L22202-22205): the quoted last
  words become `("… add it and run the command again)")`.
- §5e opening (L21795-21797): replace "Every question J2 left open is
  ruled (owner, 2026-10-14; the status block gives each ruling) but
  J2-OPEN-R3 Q1 (*What J2 changes in §5d*, after item 9), open for the
  owner." with "Every question J2 left open is ruled (owner, 2026-10-14;
  the status block gives each ruling, J2-OPEN-R3 Q1's in item 9 of
  *What J2 changes in §5d*)."
- Status block (L9996-9998): replace "Open for the owner: J2-OPEN-R3 Q1
  (which consent flags "…" stands for; written as the recommended
  option B), marked `<!-- J2-OPEN-R3: Q1 -->` at its spot in §5e." with
  "J2-OPEN-R3 Q1 (which consent flags "…" stands for) ruled (owner,
  2026-10-14): the flags the successor needs, those a card of this set
  was made with, as its kit notes list them, and those its refusal
  names, with a run-again sentence in each clause (§5e item 9; rows
  `fj2_at21_consent_flag_refused_by_name`,
  `fj2_at18_consent_flag_refused_by_name`); a print-time dry run is
  J3's (FOLLOWUPS `mr-fold-j3-successor-consent-flags`)."
- Build impact (2) (L10014-10015): "option (2)'s consent-flag clause
  (r3 I1)" becomes "option (2)'s consent-flag clause and its run-again
  sentence (r3 I1, J2-OPEN-R3 Q1)". Build impact (8) (L10038-10039):
  "line 4's consent-flag clause (r3 I1)" becomes "line 4's consent-flag
  clause and its run-again sentence (r3 I1, J2-OPEN-R3 Q1)". The row
  globs `fj2_at21_*`, `fj2_at18_*` already cover the two new rows.
- AT18's "The "…" is §5d's, with item 9 of *What J2 changes in §5d*"
  (L22391) and AT21's "Option (2)'s command's "…" is §5d's, with item 9"
  (L22206-22207): unchanged.

### 5d. TRACE header (L6400-6404)

Replace "The owner ruled every J2 open question (2026-10-14) but
J2-OPEN-R3 Q1 (spec §5e, *What J2 changes in §5d*, after item 9: which
consent flags "…" stands for in AT18's line 4 and AT21's option (2)),
open for the owner; the rows it touches name it in their Gate, and are
written as its option B." with "The owner ruled every J2 open question
(2026-10-14), J2-OPEN-R3 Q1 (spec §5e item 9 of *What J2 changes in
§5d*: which consent flags "…" stands for in AT18's line 4 and AT21's
option (2)) last; no row names it in its Gate."

### 5e. TRACE rows that change (nine gated rows: Gate "J2-OPEN-R3 Q1" becomes empty in each)

Text anchors, full rows:

`fj2_at21_text` (L6576), whole row:

```
| §5e | L21929 | "a root makes seeds at its first card only, so root <n> cannot back a new seat here" | (produced by §5e *AT21*, after the `--shapes` file is read, its bullets <n>, <free letters>, option (1)'s "…", <seats>, Letters and part 1b, 3, 4, 4a, 6, one backtick pair by §5e item 8, its consent-flag clause by §5e item 9) RBA: exit 1, stderr exactly one line: "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <RB's strings> --no-other-addenda --network testnet --root-letters B …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E and F, then run `mr create --supersedes <RB's strings> --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag the successor needs: each a card of this set was made with, as its kit notes list them, and any its refusal names, `--hot-cold-seed` when a seat that spends alone in one shape sits in a quorum of another; a flag left out is refused by name before anything is made: add it and run the command again)"; nothing read from stdin | P | FJ2 | fj2_at21_text | |
```

`fj2_at18_slots_text` (L6614), whole row:

```
| §5e | L22100 | "Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's." | (produced by §5e *No room*, lines 1 to 5) AN0: exit 1, stderr exactly these lines: "mr: no room for this addendum: its shapes need 1 slots and this set has 0 left. Room is the spare slots … First each holder exports their seat's key at its new path:"; "seat @0 (letter B): export its key at m/270028'/1'/32'"; "seat @1 (letter C): export its key at m/270028'/1'/33'"; "seat @2 (letter F): export its key at m/270028'/1'/34'"; "seat @3 (letter G): export its key at m/270028'/1'/3'"; "Then run `mr create --supersedes <N0's strings> --no-other-addenda --network testnet --room 16 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag the successor needs: each a card of this set was made with, as its kit notes list them, and any its refusal names, `--hot-cold-seed` when a seat that spends alone in one shape sits in a quorum of another; a flag left out is refused by name before anything is made: add it and run the command again)."; "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys" | P | FJ2 | fj2_at18_slots_text | |
```

The other seven, exact edits (everything else in each row unchanged):

- `fj2_flag_root_letters_values` (L6569): Gate only (it pins "AT21
  exactly as `fj2_at21_text`'s").
- `fj2_at21_cosigner_seat_ordinary` (L6579): Gate only (inherits
  `fj2_at21_text`).
- `fj2_at21_no_live_root_seat` (L6581): the quoted clause after
  "followed at once by " becomes 5b's clause verbatim (still "the line
  ending there"); the fill's last clause ""…" as §5d and §5e item 9 list
  it, `--hot-cold-seed` among them: the tip, `--role alice=creator:C
  --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the
  sibling answer, and `--hot-cold-seed`, which RS2A's shape needs: it
  puts @0, which spends alone in RN's shape, in a quorum)" becomes
  ""…" as §5d and §5e item 9 list it: the tip, `--role alice=creator:C
  --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the
  sibling answer, and `--hot-cold-seed`, which the successor needs (no
  card of this set was made with it: RS2A's shape puts @0, which spends
  alone in RN's shape carried by RS2, in a quorum on one card))".
- `fj2_at21_hot_parent_root_made` (L6584): in "the line ends "…, and
  one left out is dropped (… also takes … shapes need); seed <P'> is
  …"" the parenthesis becomes 5b's clause verbatim; the fill "and "…"
  as §5d and §5e item 9 list it, `--hot-cold-seed` among them (the added
  shape puts @0, which spends alone in J1_TEMPLATE, in a quorum)"
  becomes "and "…" as §5d and §5e item 9 list it, `--hot-cold-seed`
  among them (the successor needs it, no card of this set was made with
  it: the added shape puts @0, which spends alone in J1_TEMPLATE, in a
  quorum on one card)".
- `fj2_at18_slots_runs` (L6615): "`--hot-cold-seed`, which N0 was made
  with)" becomes "`--hot-cold-seed`, which N0 was made with, as its kit
  notes list it)".
- `fj2_at18_eight_shapes` (L6616): the quoted clause in "line 4 ends
  ", <file> holding at most 8 shapes … dropped (… also takes … shapes
  need)."" becomes 5b's clause verbatim, then "."; the fill "(N8 was
  made with it)" becomes "(N8 was made with it, as its kit notes list
  it)".
- `fj2_at18_hot_line` (L6617): "line 4 ends with `fj2_at18_slots_text`'s
  consent-flag clause" unchanged; the fill "(A.shapes puts @0, which
  spends alone in J1_TEMPLATE, in a quorum; HN was made without it)"
  becomes "(the successor needs it, HN was made without it: A.shapes
  puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card)".
- `fj2_at21_option2_runs` (L6578, not gated): its "(no consent flag:
  RB was made with none and RBA's shape needs none)" may read "(no
  consent flag, §5e item 9: RB was made with none, and no seat spends
  alone in RB's or RBA's shape)". Optional.

### 5f. New TRACE rows (run what you print, item 9's run-again sentence)

After `fj2_at21_no_live_root_seat`:

```
| §5e | L21832 | "a flag left out is refused by name before anything is made" | (run what you print; produced by §5e item 9 and AT21's clause) `fj2_at21_no_live_root_seat`'s filled command without `--hot-cold-seed`, stdin `root_with_letters("E")`: exit 1; stderr holds exactly one line beginning "mr: ", "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept"; stdout holds no card string and no kit; then the same command with `--hot-cold-seed` (that row's run): exit 0, and its creator kit notes' re-mint line holds "the consent flags (`--hot-cold-seed`)" | P | FJ2 | fj2_at21_consent_flag_refused_by_name | |
```

After `fj2_at18_hot_line`:

```
| §5e | L21832 | "a flag left out is refused by name before anything is made" | (run what you print; produced by §5e item 9 and AT18's clause) `fj2_at18_hot_line`'s filled command without `--hot-cold-seed`: exit 1; stderr holds exactly one line beginning "mr: ", "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept"; stdout holds no card string and no kit; then the same command with `--hot-cold-seed` (that row's run): exit 0, and its creator kit notes' re-mint line holds "the consent flags (`--hot-cold-seed`)" | P | FJ2 | fj2_at18_consent_flag_refused_by_name | |
```

The refusal line is today's `Error::HotColdSeed` text as run 2 printed
it for the same two shapes (seat @0 spends alone in J1's template and
sits in the added quorum, so both seat numbers are @0 on each fixture);
in a `--root -` run (the AT21 row) the root was read before it, which
the row need not assert. Both quote item 9's sentence, so the
quote-check needs 5a's text to carry it verbatim.

### 5g. FOLLOWUPS (text only; not edited here)

- `mr-fold-j2-r3-open-questions`: add "- **Disposition:** owner ruling
  2026-10-14: Q1 = B's substance reworded (D): "…" stands for the
  consent flags the successor needs, those a card of this set was made
  with (its kit notes list them) and those its refusal names, with the
  run-again sentence printed in AT18's and AT21's clause; folded in
  <commit>; rows `fj2_at21_consent_flag_refused_by_name`,
  `fj2_at18_consent_flag_refused_by_name` added; the print-time dry run
  (C) is `mr-fold-j3-successor-consent-flags`." Its "(2), (8) r3" line
  (L3408): drop "written as J2-OPEN-R3 Q1's option B, open for the
  owner" and "the build re-reads them after the owner rules Q1", and
  quote 5b's clause in place of the old one.
- New entry `mr-fold-j3-successor-consent-flags` (owning phase: fold J
  J3; status `deferred`): "AT18's line 4 and AT21's option (2) print the
  consent flags the successor needs, computed at print time: a dry run
  of §6's consent guardrails over <file>'s shapes on one card at the
  addendum run's tip (a new part after part 6 of §5d's composition, in
  the re-mint note's flag order), falling back to J2's clause when a
  non-consent refusal stops the dry run; the run-again sentence stays,
  since the successor's tip can differ (J2-OPEN-R3 Q1, option C;
  `design/agent-reports/fold-j2-r3-q1-architect-fable.md` §4)."

## 6. Points not decided here

- Whether to keep the example seat-numbers claim in 5f's two rows as an
  exact line (as written) or as "a line ending `pass \`--hot-cold-seed\`
  to accept`": I pinned the exact line from run 2's output on the same
  two shapes; the J2 build confirms it on the fixtures.
- The FOLLOWUPS entry name `mr-fold-j3-successor-consent-flags` and
  whether the deferred C entry lives under an existing J3 scope entry.
- Length of the printed clause (5b, 63 words). A shorter printed form
  that keeps every element is not obvious; item 9 carries the rest.
