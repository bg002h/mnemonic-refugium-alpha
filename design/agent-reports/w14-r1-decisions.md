w14 r1 decisions: 8 decisions (MD38, MD39, MD40-MD45; 4 ruling conflicts), 13 text fixes, 0 unplaced

# W-14 design r4, review r1: decision memo

Author: Opus (xhigh brief). Read-only except this file (uncommitted). Inputs: design r4
`design/DESIGN_w14_refugium_roles_seeds.md` (d3d893d1), the review r1 reports (aa898635:
refute §2-§3, the four lens reports, claims), and the rulings "RF" from L80 ("Rulings on
Fable's 9 decisions") to the end. Later RF lines supersede earlier ones. `mr` is
`/scratch/code/shibboleth/w14-regtest-probe/target/debug/mr` (`mr 0.1.0-dev (b79a7883)`). The
runs below are today's forms, made from the repository root with `design/w14-tools/`. Claims
row 84 (J1's quoted `mr` output) and row 115 (J8's location) are FALSE, and nothing here rests
on them.

Scope: every surviving C and I (refute §3: C1, C2, I1-I16); every known item graded I (6.8
with MD39, 6.9, 2.12 with 6.10, 6.7; 6.5 sits in I3 and 6.11 in I4); and MD38, which is
graded M but is still unruled. The lens Minors, A6 (downgraded) and the refute's Minor
residue are out of scope.

## Summary for the owner

| ID | The question, in plain words | Options | Rec | Closes |
|---|---|---|---|---|
| **MD40** (conflict) | May `create` take a new grown seat on trust when it is not given the seat's parent? The GUI's online mint never has a parent. | (a) yes, and the sitting runs printed checks; (b) no: the run that seats a new grown seed is given its parent, and the GUI mints such a card on the Sitting build | **(b)** | C2, I1; also I5's wrong-data case, and the growing card's half of I2, I9 and I11 |
| **MD41** | A successor replaces a parent's seat but keeps the seed grown from it. Track the parent by letter, or refuse? | (a) track the parent by letter, and warn; (b) refuse: replace the children too | **(b)** | C1 |
| **MD42** (conflict) | Is a `--grown` record keyed by seat number or by letter? | (a) seat `@i=P`; (b) seat and letter `@i:L=P`; (c) letter `L=P` | **(c)** | I5, I9; sets the form for I10 |
| **MD43** (conflict) | Where does a letter's BIP-85 index and "added" date come from on a card whose run did not grow that letter? | (a) the holder types them (`--grown-index`, `--root-added`); (b) only the run that grew the letter prints them | **(b)** | I2, I11 |
| **MD44** (conflict) | Does the same-seed guardrail count plates or people for seats grown from roots? | (a) per plate: Guided gives each further quorum seat its own seed; (b) per creator: `--same-seed` | **(a)** | I7, I16 |
| **MD45** | One person with several roles: one kit per role, or one kit per person? | (a) one kit per (name, role); (b) one kit per name; (c) two names | **(a)** | I6 |
| **MD38** | Three details of the per-root `--root-letters` (§9) | (a) or (b) for each item | **(a)** for all three; correct item 3 (ii)'s reason | MD38 |
| **MD39** | Which later cards print the yearly root line, and which cards it names | (a) every own-root later card, with AT28's chain cards; (b) master's rule; (c) as (a), but only letters with a fingerprint on this card | **(a)** with the chain cards | 6.8, MD39 |

The four conflicts and the rulings each would amend: MD40 amends D4's fallback (L86). MD42
amends the `--grown` spelling of L86 and MD24 (a) (L184). MD43 amends C5 (L175) and L188's
"C5 'added <date>' stands" for runs not given the parent. MD44 amends MD7 (a) (L196) and
narrows MD19 (a) (L184). Every other ruling binds as written.

## Text fixes (no owner choice)

| Item | Fix |
|---|---|
| I3 = T2 (+W4, A9, A10, builder 6.5) | Apply refute §3 I3 as written: replace "can only widen a closure"; add <new id a>, a usage refusal when a later card gets no `--grown` (or `--grown none`); add <new id b>, an echo of the values given; refuse root values that skip a root number, and print the root-count line; print one literal next-card line in every creator kit, and point every later-card text to it. The flag forms follow MD42 and MD43. |
| I4 = T6 (+J8, builder 6.11) | Apply refute §3 I4 as written: a new-root successor prints only its new root's index line; the own-root match counts only seats of the live chain, and G27 (exit 1, no override) refuses a root with no live seat; spec L24066-24068 names G27; the theft page adds "never type at `--root` a root that was stolen while it had grown no letter". Lands with MD38 item 1. |
| I7, fixture part | §8.8 gains: under §2.5, j3 and j3b (`root_fixtures/mod.rs:584-603`) are G8 refusals. Their runs add `--same-seed` (the seats stay root children), and every journey built on them is re-recorded. |
| I8 = W2 | Replace §4.5's "Expected = …" with W2's split: what root n is expected to match = the seats whose letters root n's plate names; the creator clause is expected of all the roots together, and is refused only when no root's child matches. Drop the "`--grown` … `root`" clause if MD42 drops that operand. |
| I9 = A4, the four bad values | Usage refusals, exit 2, run before G4 and G19: a value whose letter is on no seat of the cards given (G26's form); letter A; the seed's own letter; a cycle. Use the refute's texts, written in MD42's form. |
| I10 = A7 | The grown-from line prints flags literally: "grown-from: `--grown K=D` (K grown from seed D): give these flags, as printed, to `mr create` and `mr lost-or-stolen` on this set". `--grown` takes one value per flag. The pages read "the `--grown` flags of the grown-from line, as printed". |
| I12 = A12 | `create --pin-epoch <k>:<e>` **(proposed)**, one per pinned shape. The bare `<e>` form is taken only on a one-shape card; otherwise usage, exit 2. `current --pin-epoch` conflicts with `--lead` (required today). A pinned epoch past e_hi needs `--beyond-horizon`. Past the deadline, `current` prints "lead: none, the deadline has passed …" and exits 0. |
| I13 = J7 | §6.6 FIXED: deposits go to the refuge's fixed epoch, which is epoch 0 for a single gift and the birthday's epoch for a series (D1 L81, D5 L87). The Guided Receive asks "for which date?" and lists the epochs whose lead is at least the minimum (`mr address --epoch <e>`, no pin). A closer epoch needs Advanced's pin (D8 L92). §7.6: one flag per funded epoch. |
| I14 = T3 | §2.4 step 4: a seat whose seed is the parent of a grown seat, and which has no parent itself, gets its own seed as regrower. §8.2: `regrower` is `Some` for every grown seat and every parent seat. |
| I15 = T5 | §2.4 step 2: a seat with no known key fact (no fingerprint, or `00000000`, and no xpub) is never found grown. Correct L1356 to except `00000000` and seats that no shape uses. |
| builder 6.9 (+J6) | §4.6 and §4.7: MR1_CARD in the regrow line and G15 is this card only when seat @i has its fingerprint here. Otherwise the line reads "your seed <L>'s regrow line is in your kit notes for card <set id>", naming the first chain card that has the fingerprint (AT29's rule). `--card` cannot fix this: today `mr child --network testnet --letters D <j1> --card <j1>` exits 2, because `--check` is required. Under MD41 (b), the retired-parent clause cannot be reached. |
| builder 2.12 + 6.10 | §3.7's grown route uses the no-card forms: `mr child --network <net> --letters <L>`, and `mr child --parent - --network <net> --letters <L>`. Spec L20032-20043, `root_procedures.in:607`, `child.rs:162` and the no-card heading gain: "for a fresh letter on a later card, the `create` run that seats it checks these words (T20c/T20r with `--root -`, G3 with the parent in `--seeds`); never use them before that run passes". Add the §8.6 rows and a `sites.py` pattern. |
| builder 6.7 | "The first sitting" step 3 gains step 7's sentence: "a root whose notes say it has grown no letter yet has no children to grow: skip it". Delete "It runs for any plate, a `--letters none` root's included" (§4.4 row; L1006-1008). The claim is false today: an empty `--letters` exits 2. |

---

## Group A: grown seats minted without their parent

### MD40: a new grown seat with no parent at `create` (RULING-CONFLICT)

**Root cause.** A grown seed's backup claim ("plate P regrows seed L") is true only if a
run that has P compares grown(P, L) with seat L's key. Master does this at the mint: the
root is given to `create`, and T20c compares. D4's fallback (L86) lets a seat be declared
instead (G2, not checked). The GUI declares every grown seat (5.2 (a), L210), because its
online mint never has a parent (GUI D13; GUI L1396-1398; Q2, L133). So every Guided first
card has no root check and prints no T8, rehearsal, index or later-card line (I1). An H1
seat's only backup can then be false (C2).

**Colliding rulings.** D4's fallback (L86) and 5.2 (a) (L210), together with Q2 (L133) and
GUI D13, make every Guided grown seat declared-only (R6 L177, MD7 (a) L196). That clashes
with D7 (L91: the regrow line is a recovery route; H1 is device-only), Q15 (L148,
`--no-plate`) and MD7 (a)'s "one plate backs all": none of these backup claims is ever
checked.

**(a) Keep the fallback; check at the sitting.**
- mr: for each parent not given to a run that declares seats grown from it, the run
  prints a check in AT28's form ("before you engrave this card or deposit anything: …
  each run must pass"). The same command is that parent's yearly line:
  - for a root: "with root <n>'s plate, `mr child --check --network <net> --letters
    <its letters> MR1_CARD`";
  - for a seat seed: "with seed <P>'s plate, `mr child --check --parent - …`"
    **(proposed)**.
  - The root number <n> needs `--root-letters <n>:…` on first cards too. Today
    `--root-letters` requires a later card (`create.rs:109`, `requires = "later_card"`).
  - Indexes and dates follow MD43.
  - `--no-plate` on a declared-only seat is refused, exit 1 (refute C2's text).
- GUI: S4 takes each parent's passphrase twice. The closing sitting (GUI §4.6.5, before
  First address) runs each printed check. H1 ("parent plate only") can never be minted,
  because the online mint never has the parent. Advanced loses the locked-device
  handover, which amends D7's H1 (L91) for the GUI.
- Closes I1. C2 is closed by the refusal, which removes GUI H1.
- Commands: the new check lines. Today's root form runs: on j1, `mr child --check
  --network testnet --letters B,D MR1_CARD` with FX1 exits 0. One list for two roots
  fails as printed (§4.4's FX3 run on j3b), hence the per-root numbering above.
- Holder steps: the closing sitting types each parent plate once more. A CLI holder must
  run the printed check before depositing; nothing enforces it, as with master's AT28.

**(b) A new grown seat is minted only by a run given its parent.**
- mr: `--grown` only carries a seat that an earlier card of the chain seated. "New on this
  card" means every seat of a first card, a seat an addendum adds, or a seat a successor
  replaces. A value for a new seat whose parent is not given is refused, usage, exit 2:
  "`--grown <L>=<P>`: seat @<i> (letter <L>) is new on this card, and <P> is not given:
  give <P> to this run so `create` checks that it regrows seat @<i>'s key (the root:
  `--root - --root-first-card` on a first card, `--root -` with `--root-letters` on a
  later card; a seed: `--seeds`), or make an ordinary seed and leave the value out"
  **(proposed)**.
  - G2 then prints only for carried seats: "seat @<i> (letter <L>): grown from <P> on an
    earlier card of this set (`--grown`); not checked again".
  - §4.7's refusal reads "(found, or carried from an earlier card by `--grown`)".
  - Every new grown seat is therefore found (G1) and checked (T20c/T20r, G3). T8, the
    rehearsal line, the index line and the later-card line are master's root-run
    outputs, in r4's per-root texts.
- GUI: a card that seats a seed grown at this sitting is minted on the Sitting build, in
  a new row S5m before S5 engraves.
  - The `create` request sets `root` (each root) and `seeds` (each seat-seed parent) from
    `in/`, takes each parent's passphrase typed again, and reads the seat keys from the
    plan stick.
  - The card strings and kit notes go back on the plan stick.
  - Row 7's online mint stays for cards that seat no new grown seed.
  - GUI L1396-1398 reads "no request of the online build sets `root` …"; D13's "no cold
    seed online" stands.
  - S4 takes each passphrase twice. 5.2 (a) stands: G3 cross-checks each value.
- Closes C2 (it cannot arise) and I1. With MD42, it also closes I5's wrong-data case (a
  copied value for a replaced seat is refused). It removes I9's first-card numbering (no
  first-card value without the parent), and it closes the growing card's half of I2 and
  I11, since that run computes the index and the date.
- Commands: the refusal **(proposed)**. Its first-card remedy runs as printed. Today,
  `bash design/w14-tools/mrc.sh '<tpl>' --delta-blocks 52560 --root -` exits 2 with
  "`--root` makes the first card of a new seed set, … Type `--root-first-card` …". So the
  remedy names `--root-first-card`. No new check line is printed.
- Holder steps: GUI users make one more plan-stick trip at each sitting that grows a seed
  (keys in, card out), and type the root passphrase again at the mint. CLI users give the
  root, or the parent seed, on the run that seats a grown seed; master's root mode already
  does this on first cards.
- Amends D4's fallback (L86) to "a seat seated on an earlier card", and GUI D13's split
  for cards that grow a seed.

**Advice lens.** (a) passes only with per-root numbering, and a skipped printed check
deposits on an unchecked backup. (b) checks every new grown seat before any card exists,
and adds no printed command.

**Recommendation: (b).** One refusal replaces I1's new print rules and C2's sub-decision. It
keeps H1 in the GUI, and it is master's own root-mode guarantee.

---

## Group B: records copied to later cards

### MD41: a kept seed whose parent's seat a successor replaces (MUST-DECIDE; C1)

**Root cause.** MD23 (c) (L205) lets a non-theft successor replace a seat. §4.9's `T_c` and
§5.5's closure follow parents through the seats of the card being read. So a kept seed K,
whose parent D's seat was replaced, is in nobody's closure but its holder's and is outside
`T_c`, although the root and every plate of D still regrow K. That breaks L191 (always
transitive) and the threat-table row "every seat grown from a root-made seed".

**(a) Follow the parent by letter** (refute C1 fix, as written).
- `T_c` and the closure follow a parent letter whether or not it fills a seat. A retired
  parent is named by giving its card positionally.
- Each kit prints "seed <K> (seat @<j>) is grown from seed <P>, which fills no seat of
  this card: whoever still holds a plate of <P> can regrow <K> …".
- A new successor warning suggests `--replace @<j>`.
- Holder: keep D's plates as safe as K's; theft triage gives the retired cards.

**(b) Refuse the orphan.**
- On `--supersedes`, a seat that is replaced or left off, whose seed is the parent (found
  or `--grown`) of a kept seat's seed, is refused, exit 1, no override: "seat @<i>'s seed
  <P> is replaced, and seat @<j>'s seed <K>, which this successor keeps, is grown from
  <P>: every plate of <P> would still regrow <K>. Replace seat @<j> too (`--replace
  @<j>`)" **(proposed)**.
- G26 counts only seats of the live chain (I4's rule for roots, applied to seed parents),
  so no new seat grows from a retired seed.
- So every kept grown seat's parent fills a live seat, and §4.9 and §5.5 stand as
  written.
- The threat-table row "ms1 seed plate", lost and declined, adds "…; a successor when
  convenient replacing that seat and every seat grown from its seed".
- Holder: a new seed and plate for each child of a replaced parent.

**Commands.** (a) adds no command. (b)'s remedy runs today: `--replace <@i>` is
"repeatable; only with `--supersedes`" (`mr create --help`). **Advice lens.** Both give a
correct `T_c` and alone-spend table. (a) relies on holders giving retired cards at triage.

**Recommendation: (b).** One refusal replaces a closure rewrite, a kit line and a warning,
and the closure never meets a parent that fills no live seat.

### MD42: `--grown` keyed by seat or by letter (RULING-CONFLICT)

**Root cause.** The value is keyed by seat (`@i`). But a successor's seed replacement keeps
the seat and takes a fresh letter (AT15), and the record is copied to every later card
(MD24 (a)). One value then names two seeds (I5). On a first card typed out of order, `@i`
also has two numberings (I9).

**Colliding rulings.** D4's spelling `--grown @i=P` (L86), MD24 (a)'s typed record copied to
later cards (L184) and 5.3 (a) (L210), against MD23 (c)'s seed replacements on a
successor (L205).

**(a) Seat key, as ruled.**
- A value for a replaced seat is refused unless its parent is given (A5's text; MD40 (b)
  already does this). The grown-from line drops replaced seats' entries.
- `@i` is card seats on later cards and in `mr lost-or-stolen`, and typed numbering on a
  first card (spec L12731-12736). The line prints card seats, with "(typed @<j>)".

**(b) Seat and letter, `--grown @<i>:<L>=<P>`** (J5).
- A value applies only where seat @i has letter L. Stdout notes a retired seat's value.
- `lost-or-stolen` applies it to a card only where @i has L. Numbering as in (a).

**(c) Letter key, `--grown <L>=<P>`** **(proposed)**: "seed L is grown from P".
- This is D3's own wording ("B was grown from A", L84) and L192's ("D grown from P").
- There is one value per grown letter. It applies to every seat of letter L on every card
  given, live or retired, since a letter is one seed in a chain (AT15).
- There is no numbering and no retired-seat rule. `lost-or-stolen` reads the value by
  letter. G4 reads "two values for letter <L>".
- Under MD40 (b) the `root` operand has no use left: new root-grown seats are found, and
  carried ones are in `--root-letters`. Drop it, which amends MD18 (c) (L184). Under MD40
  (a) it stays, and `--root-letters <n>:` gives its number.

**Closes.** I5 and I9 under every option. I10's line is shortest under (c).
**Commands.** Every form is **(proposed)**: `mr lost-or-stolen --help` lists no `--grown`
today. One flag must carry one value. `mr lost-or-stolen <j1> root @1=root --root-letters
B,D --network testnet --height 2800000 --time 1793000000` exits 2 with "`@1=root` is not an
item", so a second value with no flag of its own fails.
**Holder steps.** None beyond copying the line. **Advice lens.** All three are sound once
the line prints flags (I10). Under (a) and (b), the numbering exception to spec
L12731-12736 has to be learned.

**Recommendation: (c).** It removes the seat numbering, the retired-seat rule and the
`root` operand, and it says what the rulings say. Not offered: putting the grown map on the
card, because that reopens D3's "no parent letter on the card" (L84), which no ruling
collides with.

### MD43: indexes and dates of letters a run did not grow (RULING-CONFLICT)

**Root cause.** C5 (L175) re-prints the full index line, "(index <i>, named on the plate |
added <date>)", at every sitting, and L188 keeps "added <date>". A run not given a letter's
parent cannot compute that letter's index or read the root's mask. It knows a date only
from typed `--root-added` (MD24 (a), L184). This covers every later card without `--root
-`, and every GUI mint under MD40 (a). So the run prints a guessed tag (I11), has no index
(I2), and "Recovery without mr" reads the newest notes.

**Colliding rulings.** C5 (L175), L188's "C5 'added <date>' stands" and MD31 item 12 (L210,
G25), against MD24 (a) (L184).

**(a) Type them.**
- Add `--grown-index <L>=<i>` **(proposed)**: repeatable, public, beside `--root-added`.
  Both go into the next-card line (I3).
- A grown letter with no index, on a run without its parent: usage, exit 2 (W1's text).
  With the parent given, a different index: exit 1.
- Without the root, a letter gets no tag unless `--root-added` gives a date (A8).
- G25 points to "the card that grew <L>, or this set's newest card".
- The GUI passes both from its plan. Holder: a longer line to copy.
- Advice lens: a mistyped index, on a card made without the parent, is never checked. It
  sends "Recovery without mr" to other words, and that procedure's letter check misses
  about 1 in 16 such cases.

**(b) Print them only where they are known.**
- An entry carries an index and a tag only when the run was given that letter's parent.
  A date belongs to the run that grew the letter, and only that run prints it.
- Other entries, and the regrow line's index, read "<L> (index and date in the notes of
  the card that grew it)".
- `--root-added` and G25's three texts are dropped. That flag is unbuilt today: `mr create
  --help` lists no `--root-added`, `--grown`, `--no-plate` or `--pin-epoch`.
- "Recovery without mr" step 3 reads index I from the card that grew L, or from the
  journal entry "seed <L> was grown from <P> at BIP-85 index <i>" (§4.6).
- Holder: at recovery without mr, look up the notes of the growing card.
- Advice lens: every printed index was computed, never typed.

**Closes.** I2 and I11 under either option. **Amends.** (b) amends C5 and L188 for runs not
given the parent, and MD2 (b1). (a) amends nothing.

**Recommendation: (b).** It removes one flag and three refusals, and it adds none. No index
is ever typed, so none can be wrong. (a) is the choice if the newest notes must stand
alone.

---

## Group C: one signer per plate or per creator

### MD44: the same-seed guardrail for seats grown from roots (RULING-CONFLICT)

**Root cause.** D4 makes a grown seed one signer with its regrower (L86). Two kinds of seat
then meet G8 by default:
- Guided's creator seats, all grown from one root (MD7 (a)), when two of them sit in one
  quorum, as in L104's own 2-of-3 (I7).
- On later cards, two roots' children. MD19 (a) merges them into one regrower, which the
  first card kept apart. So AT47's successor fails as printed, because `create` re-runs
  the guardrail (`app/create.rs:3244`) (I16).

**Colliding rulings.** MD7 (a) (L196) against D4's "grown ⇒ same signer" (L86) and L104's
"2-of-3 with independent seeds". MD19 (a) (L184) against MD37 (a) (L216), whose per-root
values give later cards the root number that MD19 (a) assumed was unknown.

**(a) Per plate.**
- A regrower is a plate. On later cards, a seat in root <n>'s `--root-letters` value has
  regrower "root <n>"; the bare list's root is root 1. MD19 (a)'s shared regrower is left
  only for a `root` value with no number, which never occurs under MD42 (c).
- Guided grows from the root at most one of the seats that must sign together in a quorum
  or conjunction: the lowest seat. Each other such seat gets an independent seed with its
  own plate. This amends MD7 (a) and matches L104.
- §7.7's default adds "and one for each further key of yours in one quorum". Its help line
  adds "two of your seats that must sign together never grow from one plate: that plate
  alone would sign for both".
- The CLI keeps G8 and `--same-seed`.
- Holder: one more seed and plate for each further co-required creator key.

**(b) Per creator.**
- Every root of a set is one regrower on every card, the first card included (MD19 (a)
  widened). A quorum over two roots' children needs `--same-seed` from day 0.
- AT47's successor command carries `--same-seed` when the superseded run took it.
- Guided grows co-required creator seats from the root, shows G8, and passes
  `--same-seed`, which exists today.
- This amends L104: that 2-of-3's seeds become one plate. Holder: no extra steps.

**Closes.** I7 and I16 under either option. **Advice lens.** Both alone-spend tables are
right. (b) knowingly lets one plate sign the whole quorum.

**Recommendation: (a).** Distinct plates in distinct places are what L104 asks for, and the
guardrail stays one rule.

---

## Group D: one person, several roles

### MD45: one person with several roles (MUST-DECIDE; I6)

**Root cause.** §2.1 and GUI row 1 let a person hold several roles, and RF L96 rules the
alone-spend table per person. But `mr` takes one `--role` per name. Today, `bash
design/w14-tools/mrc.sh '<tpl>' --delta-blocks 52560 --role bob=cosigner:A` (bob is
already `heir:H`) exits 1 with "two `--role` values for bob: one per participant".
`gift` is also unknown today ("unknown role (creator, heir, cosigner or helper)").

**(a) One kit per (name, role)** (J3's text).
- `--role` takes one name several times, once per role token, each with its own letters.
  The refusal reads "two `--role` values for <name> as <role>: list every letter in one
  value".
- Each pair gets its role's kit.
- S(p), the alone-spend rows, the @i table's Person column and G13 are per name, over the
  union of the name's letters.
- MD9 (a)'s checks read each pair alone. A letter is in one role only. `creator` stays one
  person.
- `--heir-card <heir>=executor:<name>` takes a name with a `helper` role, or an
  `executor` role without letters.

**(b) One kit per name.** As (a), but one kit holds all of a name's roles. A sealed heir
card and an open gift sheet then share one envelope.

**(c) Two names** (no `mr` change). This fails the advice lens: the table splits the person
and misses a spending path that both roles' keys meet together, which is a wrong
alone-spend result.

**Commands.** `--role bob=heir:D --role bob=gift:K` **(proposed)**. **Holder steps.** None
under (a). Under (b), kits are regrouped.

**Recommendation: (a).** Kits keep their role's shape (sealed, open, executor mode). Only
the tables join the roles.

---

## Group E: the per-root `--root-letters` and the yearly line (existing §9 items)

### MD38: three details of the per-root `--root-letters` (MUST-DECIDE; graded M)

Options as in §9 (L2528-2569). All lenses agree that every option of every item fails
closed. Today, every `<n>:` form exits 2 (§4.8's runs).

**Recommendation: (a) for items 1, 2 and 3.** Item 1's refusal ("root <n> is given twice")
must land with I4's fix, because builder 6.11's two "root 1" lines otherwise meet it.

Item 3 (ii)'s reason sentence is too strong (trust lens). Replace "a wrong plate or
passphrase taken as the `none` root is caught by AT28's run with that root's plate" with:
"a passphrase slip is caught by AT28; a wrong plate typed for the `none` root at both runs
is not: from that card on, it is root <n>, and the notes' 'root <n>' names it (MD35 (b)
accepted the unchecked first growth)".

### MD39: the successor's rehearsal line on later cards (MUST-DECIDE; closes 6.8)

**Root cause.** Under (a) as written, the line uses MR1_CARD alone. A root seat that the
addendum's shapes do not use has no fingerprint there. The line then fails as printed under
the design's exit rule (L910), or passes with the seat unchecked under today's rule (claims
row 34). Either way the yearly check is lost on the usual addendum.

**Options.**
- **(a) as amended.** The line prints on every `--addendum-to` or `--supersedes` run given
  `--root-letters` and without `--root-first-card`, with AT28's operands: "`mr child
  --check --network <net> --letters <root n's letters> MR1_CARD --card <each other live
  card of the chain>`". §9's MD39 (a) text adds "with the chain cards, as AT28".
- **(b) Master's condition.** Seats a root grows on an addendum get no yearly check (M).
- **(c) As (a), with MR1_CARD alone.** <root n's letters> keeps only the letters that have
  a fingerprint on this card. The base card's line rehearses the rest.

**Commands.** Today, `mr child --check --network testnet --letters B,D <j1> --card <j1>`
with FX1 exits 0 ("letter B: matched", "letter D: matched"), so the grammar runs. An
addendum fixture is owed to the spec PR (create-advice §4 item 5).
**Holder steps.** Under (a), the holder types each other chain card's strings yearly.

**Recommendation: (a) with the chain cards.** It gives every root-grown seat one yearly
check, with the per-root command AT28 already prints.

---

## Placement of every item

- **Decisions:** C1 → MD41; C2, I1 → MD40; I2, I11 → MD43; I5, I9 (numbering) → MD42; I6
  → MD45; I7, I16 → MD44; 6.8 → MD39; MD38 → MD38.
- **Text fixes:** I3 (with 6.5), I4 (with 6.11), I7's fixture row, I8, I9's bad values,
  I10, I12, I13, I14, I15, 6.9, 2.12 with 6.10, and 6.7.
- **Unplaced:** none.
- **Checked, not assumed:** the coordinator's suggested cluster "epochs for pinned and
  FIXED gifts" (I12, I13) needs no decision. D1 (L81), D5 (L87), D8 (L92) and CHOSEN-1
  (L207) decide both, and the missing pieces (the per-shape arity, and the Guided Receive
  rule) have one reading each.
