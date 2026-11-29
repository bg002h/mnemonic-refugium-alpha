# Fold J slice J2 spec: J2-OPEN-R1 Q1 and Q2, architect (Fable, high)

Head `aabe8648` (branch `spec/fold-j2`). Line numbers are at that head
(SPEC = `design/SPEC_refugium_mr1.md`, TRACE = `design/TRACE_mr_v0_1.md`).
Independent of the Opus architect. Nothing committed.

## Summary

| Question | Pick | Why in one line |
| --- | --- | --- |
| Q1 AT22's <replaced seats> | **A**, with the empty form naming both flags to drop (`--root -` **and** `--root-first-card`) and saying why the list is empty | (C) prints blank fills; (B) prints "Giving none a new root would leave you two root plates", a false sentence, and an unrunnable way out; (A) is right in every reachable case |
| Q1's sibling: AT28's trigger "(one not in `--replace`)" | **Fix**: AT28, the rehearsal line (and AT29, same word) read "keeps" as AT22's <kept seats> | a privacy replacement keeps the old root's seed, so the plate must still be move-checked; `mr child --check` matches it (AT15 holds its fingerprint) |
| Q2 a root plate none of whose letters the card keeps | **A**, with the letters printed: "each root plate that made any of letters <kept root letters>" | `create` cannot name plates (O29: no card records which root made which letter, and `--root-letters` is one flat list), but it can print the letters, so the user needs no inference; (B) is a false PASS; (C) contradicts "each run must pass" |

Machine-settled facts used below:

- Built `mr child --check` (`crates/mr-cli/src/child.rs:196-199, 240-246`): a selected letter on no seat sets `failed` and the run exits 1; T23 prints only when some seat failed and none matched, so a plate none of whose letters is on the card exits 1 with no T23. Pinned by `fi_mr_child_t17_letter_on_no_seat` (`crates/mr-cli/tests/fi3_root_child.rs:993-1005`, `code(&o, 1)`). AT27 (successor form) is unbuilt: `grep -rln supersedes crates/*/src` hits only `header.rs`, `corpus_m4.rs`, `common.rs`; there is no `create/chainrun.rs`. So Q2's premise (exit 1, nothing checked) is the built first-card behaviour carried into AT27's text, not a guess.
- `--root-first-card` without `--root -` is an argument parser conflict, usage, exit 2 (SPEC:21925-21926). So an AT22 way out that says only "leave out `--root -`" sends the user to a run that fails as printed; the empty form below names both flags.
- A seed replacement's new letter is fresh (SPEC:21177-21185: on no card given to the run), and every `--root-letters` letter is on a card given (AT87c, SPEC:21856-21866). So no `--root-letters` letter is ever a seed replacement's new letter, and "the letters of `--root-letters` that a seat of the new card has" is exactly the kept root-made seats' letters (a privacy replacement keeps its letter, SPEC:20453-20456).
- A privacy replacement whose master fingerprint differs from the seat's old one is refused (AT15, SPEC:20457-20459), so on the successor the seat carries the old root's child's fingerprint and `mr child --check` matches it.
- `python3 scripts/trace-quote-check.py` at head: "192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed". The rows below are written so their quotes are substrings of the replacement spec text; the fold must re-run the gate and add no allowlist entry.

---

## Q1. AT22's <replaced seats> after C1

### The user moment

Alice holds RB (root FX5 made B at @0; Carol C and Dan D are co-signers'
ordinary seeds). She wants a privacy change of @0 and believes a root
seat needs a new root for it. She runs (TRACE:6569's command)

```
mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,C,D --replace @0 --word1 @0=FX5.B1 --keys @0=FX5.B0r1 @1=C1r0 @2=D2r0 --role alice=creator:B --role carol=cosigner:C --role dan=cosigner:D --no-other-cards-on-these-paths <tip>
```

Step 8 reads @0's letter: B, the old letter, so a privacy replacement
(SPEC:20453-20456), which C1 counts as kept. AT22 fires with
<kept seats> = @0, <all root seats> = @0, and under each option:

- **(C)** r1's text: <replaced seats> = "its `--replace` seats" = @0, so
  "A new root cannot back seats @0 … Giving @0 a new root would leave you
  two root plates to guard … Give @0 an ordinary seed with its own plate,
  or replace every seat your old root made (@0)". @0 is named as kept and
  as replaced in one sentence; the way out tells her to give an ordinary
  seed to the seat she is keeping. And in the no-`--replace` case
  (I13 (b)'s room successor adding only a co-signer's seat, or a
  carry-over with `--root -` and nothing replaced) the list is empty and
  the text prints "Giving  a new root … Give  an ordinary seed": blank
  fills.
- **(B)** "Giving none a new root would leave you two root plates to
  guard, each backing part of the set. Give none an ordinary seed with
  its own plate, or replace every seat your old root made (@0)": the
  first sentence is false (there is no second plate), the second is not
  an instruction, and the third she believes she has done.
- **(A)** "A new root cannot back seats @0: they come from your old
  root's words, and this run gives the new root no seat (a seat replaced
  at its old letter keeps its seed; a co-signer's seat takes no root
  child). Leave out `--root -` and `--root-first-card`, or replace every
  seat your old root made (@0) at a new letter each to have one new root
  back them all". She drops the two flags and the same command runs:
  a carry-over successor, AT77 "seat @0: letter B kept, round 1: a new
  key from the same seed (privacy replacement)", and (with the trigger
  fix below) AT28 naming letter B. Or she gives @0 letter E and the new
  root, which is RBR-shaped and allowed.

Every case the empty list can reach, all with a root-made seat kept
(else AT22 does not fire):

| case | `--replace` / added seats | new root fills | AT22 form under (A) |
| --- | --- | --- | --- |
| privacy replacement only (C1's row) | @0 at its old letter | nothing | empty form |
| seed replacement at a co-signer's letter | @1 C → X, `carol=cosigner:X` | nothing (T6: a root makes no co-signer's seed) | empty form |
| room successor adding a co-signer's seat only | @3 added, `gina=cosigner:G` | nothing | empty form |
| `--root -` with no `--replace` and no added seat | none | nothing | empty form |
| seed replacement at a creator's or heir's letter beside a kept root seat (TRACE:6568) | @1 D → E, `alice=creator:B,E` | may fill @1 | r1's text, "Giving @1 … Give @1 …" (unchanged) |
| room successor adding an heir's seat (TRACE:6570) | @3 added, `gina=heir:E` | may fill @3 | r1's text, "Giving @3 …" (unchanged) |

The list says "may fill": at step 8 the root is not yet read (AT22 is
before any prompt), so `create` cannot know the mask; "a seat whose
letter a `creator` or `heir` role lists" is the set the root could fill,
which is what I13 (b) already chose. Kept as is.

### Grades (likelihood test, RULES.md)

| option | grade | reason |
| --- | --- | --- |
| (C) | **Important** | fails closed, no printed command fails, but one condition only (a privacy replacement with `--root -`, the moment the owner's walk J-F4 reaches) and a refusal with blank fills that Sonnet must invent |
| (B) | **Important** by the advice lens | a refusal whose text is false ("two root plates") and whose way out is "Give none an ordinary seed"; the user who followed it has no runnable next step |
| (A) | **accept** | every printed way out runs: dropping both flags yields the carry-over successor (`--seat-map` and `--root-letters` are taken without `--root -`, SPEC:21967-21970, 21841-21842); replacing at a new letter yields RBR's shape. Residual: none found |

Nit, not folded: in the non-empty form, "replace every seat your old root
made (<all root seats>)" could be read by a user whose only replacement
was a privacy one as already done. It fails closed and needs a privacy
replacement plus a creator's or heir's seed replacement or added seat in
the same new-root run (two unusual choices): Minor. The approved AT22
text (design note §7.2) stays byte-identical in the non-empty form.

### Spec replacement text (anchored at AT22, SPEC:22125-22155)

Replace from "<all root seats> is every root-made seat, ascending;"
(SPEC:22125) through the end of the Q1 block (SPEC:22155, "Recommendation:
(A).") with:

```
<all root seats> is every root-made seat, ascending; <kept seats> those
of them the successor keeps (on its shapes or below its highest card
seat, and not in `--replace`, or in `--replace` as a privacy
replacement, or, for `@<h>`, whose `@<p>` keeps its seed); <replaced
seats> the seats this run may give the new root's children (review r1
I13 (b); J2-OPEN-R1 Q1 = A): its seed-replaced seats (a `--replace`
seat that takes a new letter, §5d *Which replacement `create` read*)
and the seats it adds, each whose letter a `creator` or `heir` role of
the run lists, and `@<h>` when `@<p>` is one of them; ascending; each
joined as a list. A privacy replacement is never in <replaced seats>
(it keeps the old root's seed), nor is a seat at a co-signer's letter
(a root makes no co-signer's seed, T6). ", the hot seat included when
your old root made its parent" prints only on a card with a hot seat.
- **<replaced seats> empty** (J2-OPEN-R1 Q1 = A; review r1 C1's own
  row): when every `--replace` seat is a privacy replacement or takes
  a letter no `creator` or `heir` role lists, and the run adds no seat
  at a `creator`'s or `heir`'s letter, the new root would fill no seat,
  and AT22 reads instead: "A new root cannot back seats <kept seats>:
  they come from your old root's words, and this run gives the new
  root no seat (a seat replaced at its old letter keeps its seed; a
  co-signer's seat takes no root child). Leave out `--root -` and
  `--root-first-card`, or replace every seat your old root made (<all
  root seats>, the hot seat included when your old root made its
  parent) at a new letter each to have one new root back them all",
  its fills as above (`--root-first-card` without `--root -` is an
  argument parser conflict, so both flags are named).
```

Remove the `<!-- J2-OPEN-R1: Q1 -->` marker and the Q1 block. In the
status block (SPEC:9968-9970) replace "Open for the owner: J2-OPEN-R1 Q1
(AT22's <replaced seats> after C1) and Q2 (a root plate none of whose
letters the card keeps), each marked `<!-- J2-OPEN-R1: Qn -->` at its
spot." with "J2-OPEN-R1 Q1 (AT22's <replaced seats> after C1) = A and Q2
(a root plate none of whose letters the card keeps) = A, ruled <date>
(`design/agent-reports/fold-j2-r1-open-architect-fable.md`,
`…-opus.md`); AT28's trigger reads a privacy replacement as kept (Q1's
sibling)." Also update the Build impact note (3): "AT22 in step 8 with
a privacy replacement counted as kept" gains ", its empty form".

### TRACE rows for Q1

Row `fj2_at22_privacy_replacement` (TRACE:6569) becomes (Gate column
cleared):

```
| §5e | L22117 | "Leave out `--root -` and `--root-first-card`" | (produced by §5e *A new root at a successor* and *AT22*, its empty form, step 8; review r1 C1; J2-OPEN-R1 Q1 = A) RB, `--supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,C,D --replace @0 --word1 @0=FX5.B1 --keys @0=FX5.B0r1 @1=C1r0 @2=D2r0` (roles as RB), stdin `root_with_letters("E")`: exit 1, stderr exactly "mr: A new root cannot back seats @0: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (@0) at a new letter each to have one new root back them all" (no hot clause: RB has no hot seat); nothing read from stdin; no card made. (run what you print) the same command without `--root -` and `--root-first-card`, no stdin: exit 0, a carry-over successor; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and AT28 as `fj2_t21_at28_privacy_replacement` gives it for one letter, "letter B" | P | FJ2 | fj2_at22_privacy_replacement | |
```

New row after it:

```
| §5e | L22117 | "a co-signer's seat takes no root child" | (produced by §5e *AT22*, its empty form, a seed replacement at a co-signer's letter; J2-OPEN-R1 Q1 = A) RB, `--supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,X,D --replace @1 --word1 @1=X1 --keys @0=FX5.B0r0 @1=X1r1 @2=D2r0 --role alice=creator:B --role carol=cosigner:X --role dan=cosigner:D`, stdin `root_with_letters("E")`: exit 1, stderr exactly `fj2_at22_privacy_replacement`'s text (<kept seats> and <all root seats> both "@0"); nothing read from stdin; no card made | P | FJ2 | fj2_at22_cosigner_seed_replacement | |
```

Row `fj2_at22_new_root_added_seats_only` (TRACE:6570): only its quote
changes, to "and the seats it adds, each whose letter a `creator` or
`heir` role of the run lists"; its expectation (r1's non-empty text,
"Giving @3 …") is unchanged. Row `fj2_at22_kept_root_seat` (TRACE:6568)
is unchanged.

---

## Q1's sibling: AT28's trigger skips a privacy-replaced root seat

### The moment

Alice, on RN (FX1 made B at @0 and Bob's heir seat D at @1), makes a
privacy move of both seats: `--supersedes RN --replace @0 --replace @1
--word1 @0=FX1.B1 --word1 @1=FX1.D1 --keys @0=FX1.B0r1 @1=FX1.D1r1
--root-letters B,D`. Both seats are "in `--replace`", so under
SPEC:22160's "(one not in `--replace`)" the card "keeps no root-made
seat": no AT28, no rehearsal line in Alice's kit. Yet both seats are
still FX1's children at round 1, so T21's reason (a key exported with a
passphrase or from another seed passes `create` and fails the root)
holds in full, and `mr child --check` with FX1 on the new card would
match both letters. This is C1's gap in the move check, as the fold
author said. It is silent (no text is wrong, a step is missing) and
needs one condition (a privacy replacement of every root-made seat, the
owner's "privacy change" moment): **Important**, fold it now rather than
wait for r2.

### Spec replacement text

SPEC:22159-22161, replace "and the new card keeps a root-made seat (one
not in `--replace`), it prints" with:

```
and the new card keeps a root-made seat (AT22's <kept seats>: one not
in `--replace`, or in `--replace` as a privacy replacement, or, for
`@<h>`, whose `@<p>` keeps its seed; review r1 C1), it prints
```

After the AT28 paragraph's "A new-root successor keeps no root-made seat
(AT22), so it prints no AT28: its new root's check is T8, as on any
first card." add:

```
A privacy replacement keeps the old root's seed at a new round, so the
plate that made it is still checked: `mr child --check` matches its
letter on the new card (AT15 holds its fingerprint).
```

SPEC:22195-22196, the rehearsal line's trigger "whose card keeps a
root-made seat, prints" becomes "whose card keeps a root-made seat (as
AT28 reads it), prints". AT29 (SPEC:22181-22182) uses the same word:
"for each seat `@<i>` it keeps that is root-made" becomes "for each seat
`@<i>` it keeps (as AT28 reads it) that is root-made"; a privacy-replaced
heir seat on a room successor needs its key at the new path from the
root plate or the heir exactly as a kept one does. Recommended, same
gap; the owner may hold it to r2.

### TRACE row (new, after `fj2_t21_at28_successor_runs`, TRACE:6580)

Fixture **RSp** (every root-made seat of RN privacy-replaced): `mr
create --network testnet --supersedes RN --no-other-addenda --replace @0
--replace @1 --word1 @0=FX1.B1 --word1 @1=FX1.D1 --keys @0=FX1.B0r1
@1=FX1.D1r1 --role alice=creator:B,D --role bob=heir:D --root-letters B,D
--no-other-cards-on-these-paths`.

```
| §5e | L22159 | "A privacy replacement keeps the old root's seed at a new round, so the plate that made it is still checked" | (produced by §5e *The move check T21 on a later card*, its trigger; review r1 C1's sibling, fold r1 observation) RSp: exit 0, stdout holds AT77's privacy form for @0 and @1, and AT28 exactly `fj2_t21_at28_addendum`'s text with `<RSp's strings> --card <RN's strings>` and letters "B and D"; (run what you print) that command with stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes end with the rehearsal line (`fj2_t21_rehearsal_line_successor`'s form) holding "any of letters B and D"; run with MR1_CARD RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_replacement | |
```

Row `fj2_t21_at28_successor_runs` (TRACE:6580): its quote "the new card
keeps a root-made seat (one not in `--replace`)" is stranded by this
change; it becomes "the new card keeps a root-made seat (AT22's <kept
seats>"; its expectation changes only as Q2 changes AT28's text (below:
RS's AT28 names "letter B"; RRm's "letters B and D").

---

## Q2. A root plate none of whose letters the card keeps

### The user moment

Alice holds RJ (J3b on testnet: FX3 made B, C, D, G, H at @0, @1, @3,
@6, @5; FX4 made E, F at @2, @4; roles `alice=creator:…`, `bob=heir:D`,
`carol=heir:G`). FX4's plate was damaged, so she gives @2 and @4 ordinary
seeds L and M (fixture **RJS2** below). The run keeps five FX3 seats, so
AT28 prints, and `--root-letters` still holds E and F (their seats are
on RJ, given as the predecessor, so AT87c passes; SPEC:21856-21866). Under
r1's text (SPEC:22162-22168) she reads "with each root plate of this set
out in turn, run `mr child --check …` once per root plate … each run
must pass", takes FX4's plate out second, and gets

```
this root makes letters E and F
letter E: replaced on this card
letter F: replaced on this card
```

exit 1 (AT27, SPEC:22241-22243: nothing checked). The next sentence she
reads is "If a run fails, a key was exported with a passphrase or from
another seed: export it again with none and run `create` again". She
re-exports L's and M's keys, which were right, re-runs `create`, and is
back at the same line: a loop that fails closed but never ends. The
printed command, run as printed with a plate the text names, fails:
**Important** (RULES.md: "a printed command that fails … stays C or I
however rare"), as r1 I3 and the fold author graded it. Two roots and a
successor retiring all of one root's seats are both unusual, so the
residual after the fix is Minor.

Under each option, the same moment:

- **(A)** AT28 reads "with each root plate that made any of letters B,
  C, D, G and H out in turn (the lines \"root … made letters …\" in the
  kit notes say which), run … once per such plate". Alice reads RJ's
  kit notes: "root 1 made letters B, C, D, G and H …", "root 2 made
  letters E and F …" (SPEC:25047-25050, one line per root). She takes
  FX3 out, runs once, exit 0, puts it back. FX4 is never typed. The
  letters are printed because `create` cannot name the plates: no card
  records which root made which letter (O29, SPEC:21836-21837) and
  `--root-letters` is one flat list; but `create` does know which of
  those letters the new card keeps, and the kit lines map letters to
  plates.
- **(B)** AT27 exits 0 with "root <n> made no seat of this card" when
  every mask letter is replaced. `mr child` never learns the root's
  number (SPEC:27316-27317: "the plate carries no number"), so the line
  cannot print as written. Worse: the mask is fixed in the words, not in
  the passphrase (AT20, SPEC:22247-22256), so an all-replaced plate exits
  0 whatever passphrase is typed; the rehearsal line's "it tests the
  passphrase too" becomes false for that plate while FX4's seeds still
  guard funds on retired RJ until swept (SPEC:21828-21831: the plate is
  kept while any card of the chain uses a seed it made). And a stranger's
  plate, none of whose letters is on any seat, exits 0 too. A check that
  cannot fail: **Critical** class (CLAUDE.md severity: "a gate that cannot
  fail").
- **(C)** AT28 gains "a run that prints only \"replaced on this card\"
  lines is a root this card no longer uses: put that plate back". Alice
  still takes FX4 out, types its passphrase, reads exit 1, and must
  decide from the output that "each run must pass" does not apply to
  this one. Two sentences of one line now contradict each other, and the
  plate is handled for nothing. Fails closed; nothing wrong is printed;
  but it is the worse way to say what (A) says by naming the letters.
  Acceptable, not recommended.

The first-card rehearsal of FX4 against retired RJ (RJ's own kit notes
carry it, and kits keep the whole chain, R-Q5) is unchanged by every
option and is the right place to rehearse a retired root's passphrase:
documentation only, no text added.

### Grades

| option | grade | reason |
| --- | --- | --- |
| r1 text (status quo) | **Important** | the printed command fails as printed with a plate the text names; the next sentence misdirects to a re-export loop |
| (A) with the letters printed | **accept** | each named plate's run passes as printed (every named letter is on a kept seat with a fingerprint, so AT27 matches it); an unnamed plate is never asked for. Residual: a user who types an unnamed plate anyway gets exit 1 and the misdirecting sentence: fails closed, no printed instruction was followed, three conditions (two roots, one root fully retired, the named letters ignored): Minor |
| (B) | **Critical** class | a `--check` run that exits 0 without checking anything; passphrase untested; stranger's plate passes; "root <n>" is unknowable to `mr child` |
| (C) | Minor residual, not recommended | contradicts "each run must pass" in the same line; the plate is typed for nothing |

### Spec replacement text

**AT28** (SPEC:22162-22168), replace the quoted text and its fills
through "printed even when it is main." (SPEC:22172) with:

```
**AT28**: "before you engrave this card or deposit anything: with each
root plate that made any of letters <kept root letters> out in turn
(the lines \"root … made letters …\" in the kit notes say which), run
`mr child --check --network <net> <new card strings> <chain cards>`
once per such plate, typing that plate at its prompt; each run must
pass. If a run fails, a key was exported with a passphrase or from
another seed: export it again with none and run `create` again. Then
put each root plate back". <kept root letters> is every letter of
`--root-letters` that a seat of the new card has (a kept root-made
seat's letter; a seed replacement's new letter is fresh, so never one
of them), ascending, joined as a list; it is never empty when AT28
prints; with one letter, "any of letters <L>" reads "letter <L>". A
root plate none of whose letters is among them is not named: `mr child
--check` with it would check nothing and exit 1 (AT27), so AT28 never
names a run that fails as printed (J2-OPEN-R1 Q2 = A; review r1 I3).
<new card strings> is the new card's strings, bare (a positional);
<chain cards> is AT4's (§5d: `--card <strings>` for the
`--addendum-to` or `--supersedes` card and each `--card`, in that
order); <net> is the run's network, printed even when it is main.
```

**The successor's root rehearsal line** (SPEC:22197-22210), replace the
quoted text and "<letters> the run's `--root-letters` joined as a list,"
with:

```
"rehearse yearly, on the offline computer: `mr child --check --network
<net> MR1_CARD`, typing each root plate that made any of letters <kept
root letters> in turn (the lines \"root … made letters …\" in the kit
notes say which; one run per plate, each its ms1 string at the prompt
and that root's passphrase from memory, none if it has none), each run
must exit 0 (it prints no words); a letter this card replaced prints
\"letter <L>: replaced on this card\". If a run fails, or you cannot
recall a passphrase: keep every signer, wipe none of them and deposit
nothing more to this card's shapes; <the procedure pointer
\"Rehearsing the root\">. Then wipe the offline computer: <the wipe
line>", <kept root letters> as AT28 fills it (with one letter, "any of
letters <L>" reads "letter <L>"),
```

Remove the `<!-- J2-OPEN-R1: Q2 -->` marker and the Q2 block
(SPEC:22211-22233).

### TRACE rows for Q2

Fixture **RJS2** (add after RJS, TRACE:6494): "**RJS2** (carry-over
successor of RJ retiring root 2: @2 and @4 given ordinary seeds L and
M): `mr create --network testnet --supersedes RJ --no-other-addenda
--replace @2 --replace @4 --word1 @2=L1 --word1 @4=M1 --keys @0=FX3.B0r0
@1=FX3.C1r0 @2=L2r1 @3=FX3.D3r0 @4=M4r1 @5=FX3.H5r0 @6=FX3.G6r0 --role
alice=creator:B,C,D,G,H,L,M --role bob=heir:D --role carol=heir:G
--root-letters B,C,D,E,F,G,H --no-other-cards-on-these-paths`."

Row `fj2_t21_at28_addendum` (TRACE:6578), Gate cleared:

```
| §5e | L22162 | "before you engrave this card or deposit anything: with each root plate that made any of letters <kept root letters> out in turn" | (produced by §5e *The move check T21 on a later card*; J2-OPEN-R1 Q2 = A) RA: exit 0; its stdout's line right before "1. Engrave this addendum …" is exactly "before you engrave this card or deposit anything: with each root plate that made any of letters B and D out in turn (the lines \"root … made letters …\" in the kit notes say which), run `mr child --check --network testnet <RA's strings> --card <RN's strings>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back" | O | FJ2 | fj2_t21_at28_addendum | |
```

Row `fj2_t21_at28_successor_runs` (TRACE:6580): quote "the new card
keeps a root-made seat (AT22's <kept seats>"; expectation: "RS: exit 0,
AT28 as `fj2_t21_at28_addendum`'s with <RS's strings>, `--card <RN's
strings>` and "that made letter B out in turn" (D is replaced), before
"1. Engrave this successor …"; run with FX1: exit 0, "letter B: matched"
and "letter D: replaced on this card". RRm: exit 0, its AT28 with "any of
letters B and D"; run: exit 0. RBR, J1's A and J1's S: no line beginning
"before you engrave this card"".

Row `fj2_t21_rehearsal_line_successor` (TRACE:6586), Gate cleared:

```
| §5e | L22197 | "typing each root plate that made any of letters <kept root letters> in turn" | (produced by §5e *The successor's root rehearsal line*; J2-OPEN-R1 Q2 = A) RS: Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing each root plate that made letter B in turn (the lines \"root … made letters …\" in the kit notes say which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, …"; Bob's kit (heir:H) has no such line; RA's and RBR's kits have none of this form (RBR prints today's first-card line for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_rehearsal_line_successor | |
```

Row `fj2_t21_two_roots` (TRACE:6587), Gate cleared:

```
| §5e | L22162 | "once per such plate, typing that plate at its prompt; each run must pass" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, two roots both kept; review r1 I3) RJS: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with `<RJS's strings> --card <RJ's strings>` and "any of letters C, D, E, F, G and H" (B is replaced); (run what you print) that command with stdin FX3: exit 0, "letter B: replaced on this card", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; with stdin FX4: exit 0, "letter E: matched", "letter F: matched"; Alice's kit notes end with the rehearsal line holding "typing each root plate that made any of letters C, D, E, F, G and H in turn"; run with MR1_CARD RJS's strings, once with stdin FX3 and once with stdin FX4: each exit 0 | O | FJ2 | fj2_t21_two_roots | |
```

New row after it (Q2's moment):

```
| §5e | L22162 | "A root plate none of whose letters is among them is not named" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, one root retired; J2-OPEN-R1 Q2 = A) RJS2: exit 0; its AT28 is exactly `fj2_t21_at28_addendum`'s text with `<RJS2's strings> --card <RJ's strings>` and "any of letters B, C, D, G and H" (E and F are replaced, so root 2's plate is not named); (run what you print) that command with stdin FX3: exit 0, "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched", "letter H: matched"; (why root 2 is not named) the same command with stdin FX4: exit 1, "letter E: replaced on this card", "letter F: replaced on this card", no T23 and no "is on no seat of this card"; Alice's kit notes end with the rehearsal line holding "typing each root plate that made any of letters B, C, D, G and H in turn"; run with MR1_CARD RJS2's strings, stdin FX3: exit 0 | O | FJ2 | fj2_t21_one_root_retired | |
```

Row `fj2_at21_option1_runs` (TRACE:6559) references
`fj2_t21_at28_addendum`'s form "with <RBA'> and RB": unchanged (RBA keeps
@0, letter B: "that made letter B out in turn").

---

## Gate notes for the fold

- Six TRACE quotes change (rows 6569, 6570, 6578, 6580, 6586, 6587) and
  three rows are added. Machine-checked: with the replacement spec text
  appended to a scratch copy of the spec and the nine quotes inserted
  after TRACE:6587 in a scratch copy of TRACE, `python3
  scripts/trace-quote-check.py --trace … --spec …` reports "3934 rows
  with a Quote column: 3313 quote spec text … (203 pieces: 0 new, 194
  allowlisted); 0 stale allowlist entries; 0 unparsed"; the same TRACE
  copy against the head spec reports "9 new" (the control). So the fold
  adds no allowlist entry. The fixture list (TRACE:6411-6500) gains RSp
  and RJS2.
- Design note §7.2's AT28 row ("with the root plate out …", one plate)
  was already superseded by r1 I3's fold; AT22's row says "re-approve":
  both are the owner's at the status-block ruling.
- Nothing here needs a wire bit, reopens O22/O24/O13 or J1's frozen
  text, or touches a built binary.
