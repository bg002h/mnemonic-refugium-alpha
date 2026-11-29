r2: 0C/4I/7M/3N

# Fold J slice J3 spec, review r2 (independent, adversarial)

Branch `spec/fold-j3`, head `2e88f1e0`, base `0d0dea9b`. Scope: the whole J3
text (`git diff 0d0dea9b..HEAD` of SPEC, TRACE, FOLLOWUPS, PROCEDURES,
allowlist) and the pre-J3 lines it changes in place. Reviewer: Opus, high.
Read-only; this file is the only edit. Line numbers are at `2e88f1e0`.

**Verdict.** Not yet Sonnet-proof: four Importants, no Critical. One gives a
wrong verdict by following a page literally (I-1). Two are the held items
(a) and (b), both graded Important (I-2, I-3). One is an empty-list text
that no rule decides, on the most common loss there is (I-4). All four are
[design]. None is [row-text].

**Fold accounting (r2).** Of the 4 I, 2 come from the r1 fold
(`0576add1`/`1042b75a`, Opus high): I-2 and I-3, both from I-5's fix. The
J3-OPEN-R1 fold (`7e33a219`/`cdb6107c`, Opus high) adds none: its reached
rule and placement rule only shape I-3 and I-2. The other 2 (I-1, I-4) are
[author] (`aa2e3d04`, Opus high). Of the Minors and Nits, M-2 and N-2 come
from the J3-OPEN-R1 fold, M-4 from the consensus fold, and the rest are
[author].

**r1 Importants, closure (10 of 10 closed):**
- I-1: closed. *Carriers* L23114-23117 adds "`@<h>` is not in `--held`", the
  gone hot seat gets its own line (L23268-23273), and rows
  `fj3_carriers_held_hot_seat` and `fj3_hot_counted_as_gone_line` run it,
  the re-run included. (The <R> clause for a seatless parent is M-1.)
- I-2: closed. AT44 L23280-23285 and AT42 L23316-23322 (Q1 A). Row
  `fj3_at42_hot_successor_child` covers all three cases. AT44's gloss
  "its parent seed has a carrier left" holds whenever `@<h>` is not in
  <R>, since <R>'s L23406-23409 puts `@<h>` in it whenever the parent has
  no carrier left.
- I-3: closed (AT41 L23304-23308, AT43 L23252-23254, AT46 L23350-23351).
  The same gap in AT46's <ids> is new (I-4).
- I-4: closed (L23178-23181, L23533-23538, Q2 A; rows
  `fj3_addendum_needs_base` and `fj3_addendum_alone_gone_seat`).
- I-5: closed as specified. Its residue is (a) and (b), which become I-2
  and I-3.
- I-6: closed (page L23625-23629, clause L23263-23266, rows `…_clause`
  and `…_rerun`).
- I-7: closed. The row uses mk1 plates, and the fold measured exit 0.
- I-8: closed by Q5 B (`--seeds` B and D, no `--keys`). The fold measured
  exit 0.
- I-9: closed (L22959-22964, row `fj3_flag_tip_line_no_check`).
- I-10: closed (row `fj3_kit_at72`).

**What I ran.** I built `cargo build --locked -p mr-cli` in the worktree
(target on /scratch), giving `mr 0.1.0-dev (2e88f1e0)`. I ran `--help` for
`mr`, `member`, `export`, `address`, `create` and `upgrade`, and `ms
encode --help`. `mr decode` on OD's string (from the r1-open fold report)
with no `--network` printed "network: main, coin type 0" and "seat origin
paths: @0 m/270028'/0'/0'", so a card does not carry its network. `mr
lost-or-stolen`, `mr procedure`, `member --card`, `create --supersedes`
and `address --kits-updated` are not built at this head (the verb is J3's
own; the others are J1/J2's, listed new).

## Critical

None.

## Important

### I-1 [design] [author]: the pages let any card be MR1_CARD, and a retired card silently rebinds seat items and `--held` to the old seed

**Where.** First-steps page, SPEC L23611-23613: "with every card in your kit
(one as MR1_CARD, its strings bare, each other with `--card OTHER_CARD` …)".
The same "one as the card" appears in AT57 (L23846-23848), AT66 (L23860-23862
and §5c L20129-20131), journal page 1 (L23799-23800) and §7a L31915 ("Run
`mr lost-or-stolen MR1_CARD hot`", with no word on which card). These meet
*Seats and seeds of an ITEM* L22913-22923: "A seat ITEM names card seat @<i>
of the positional card … its letter (the positional card's seat map) … To
name a seed only a retired card carries (a replaced seat's), give that card
positionally". `--held` seats are "card seats of the positional card"
(L22932-22933).

**Failure.** Take the TRACE chain: N is retired, and S is live, having
replaced seat @2 (F → H). Months later, H's ms1 plate is stolen. The holder
follows the first-steps page and gives N, the first card in the bag, as
MR1_CARD: `mr lost-or-stolen <N> ms1@2 --card "<S>" --held @0 …`. This is
exactly row `fj3_at48_r_empty`'s run (TRACE L6809). `ms1@2` names F, not H.
`T_c` on S is empty, so no shape of S is compromised and no EMERGENCY is
checked against the live card. AT41 prints "no seat of the live chain uses
the ms1 plate of F, so no successor is needed", and no line names H. A seed
that really is stolen is reported as needing no action. On a live card where
H alone signs a path, a real EMERGENCY is missed. Nothing warns that the
positional card is retired. This is not fail-closed. The path needs only a
chain with one seed replacement and the page's own "one as MR1_CARD".

**Fix.**
(a) First-steps page L23611-23613: replace "(one as MR1_CARD, its strings
bare, each other with `--card OTHER_CARD`, its strings in one quoted value)"
with "(the live card as MR1_CARD, its strings bare: the card no other card
in your kit replaces, which `mr export` with every card names live; for a
seat that only an addendum has, that addendum; each other card with `--card
OTHER_CARD`, its strings in one quoted value)".
(b) In AT57, AT66 (both copies) and journal page 1, replace "(one as the
card, each other with `--card`)" with "(the live card as the card, each
other with `--card`)". In §7a L31915, write "Run `mr lost-or-stolen
MR1_CARD hot` (§5f; MR1_CARD the live card, with every other card …".
(c) §5f *The chain*, new last sentence: "When the positional card is
retired, after the chain's warnings and before step 7, for each seat ITEM
and each `--held` seat @<i> whose letter on the live chain differs from
the positional card's, one line on stderr: \"warning: card <d> is retired:
`<item>` names its seat @<i>'s seed, <L>; the live chain's seat @<i> is
now <L′>: if what you name is <L′>'s, run this again with the live card
<d′> as the card and this one with `--card`\", <item> the item, or `--held
@<i>` for a held seat, <d′> the live base card's digest; the run goes on."
(d) Extend `fj3_at48_r_empty`: its stderr holds "warning: card <dN> is
retired: `ms1@2` names its seat @2's seed, F; the live chain's seat @2 is
now H: if what you name is H's, run this again with the live card <dS> as
the card and this one with `--card`". Add a case that runs the printed
re-run, S positional with `--card <N's strings>`, `ms1@2 --held @0`: exit
0, and AT41 ends "… then make a successor replacing seats @2".

### I-2 [design] [r1-fold]: the older-epoch line prints `mr member … --for-spend`, which cannot run, and leaves undecided whether "E and S" follows it (held item (a))

**Where.** *Paths* L23136-23142: "a deposit still at an older epoch may open
sooner: `mr member … --for-spend` on its member gives its paths". AT48's
gloss L23577: "After the first line that printed the `mr member` command,
one line: \"E and S: …\"". Rows `fj3_od_at48_reads_e_s` (L6817) and
`fj3_od_at43_reads_e_s` (L6818) pin the line and never run it.

**Failure.** On OD with `--destroyed ms1@0 --destroyed signer@0 --held @1`,
the line comes from AT43 alone. No AT48 command prints, so nothing in the
output gives `member`'s required `--epoch`, `--slot`, `--height`, `--time`
and seeds or plates. Typed as printed, "…" goes to `member` as a card
string and is refused (exit 1). Sonnet also has to decide whether this line
"printed the `mr member` command", that is, whether "E and S" follows it.
By the likelihood test this stays Important: a printed command fails as
printed. All the information needed to print the full command (card,
network, shape) is already in hand, as AT48's own command shows.

**Fix.** L23138-23140: replace the quoted text with "a deposit still at an
older epoch may open sooner: run `mr member <c's strings> --network <net>
--shape <k> --epoch E --slot S --for-spend --height H --time T --seeds
THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member
for its paths", with <c's strings>, `--shape <k>` and <chain cards> as in
AT48, for the shape of the line it follows. L23577: "After the first line
that printed the `mr member` command (the older-epoch line included), one
line: …". In `fj3_od_at43_reads_e_s`, pin the filled line and then the "E
and S" line, and add (run what you print) that command with E = 0, S = 0,
THEIR_SEEDS "<seed C's words>" and KIT_PLATES OD's kit plate for seat @0:
exit 0, "path @1: your seeds sign it; open now". In
`fj3_od_at48_reads_e_s`, pin the filled line.

### I-3 [design] [r1-fold]: e_s is undefined once a slot's valid epochs all have a reached lock, and gives too early an opening for a deposit at an epoch above e_s (held item (b))

**Where.** *Paths* L23126-23135: "e_s the lowest epoch at which every
absolute lock of member (e, s) is unreached at the tip". The older-epoch
line covers only "older" members (L23136-23142).

**Failure.** (1) Undefined. §5 L13328-13336 bounds a time lock at 2³¹ − 1
(January 2038), so a time-locked slot runs out of valid epochs in about 12
years. That is within a card's 10-year default horizon and within an heir's
lifetime. Once the tip is past that point, no valid member has an
unreached lock. e_s is then either nonexistent or an invalid member, which
"has no script" (L13341-13343), so `member_key_sets` cannot be read. Sonnet
must choose. (2) Too early. `current` hands out epochs at least
`--min-lead` (30 days) ahead, so deposits often sit at e_s + 1 or above. For
them, AT43's "frozen until height <h>, then spendable by C" and AT48's "Its
C path opens to you at height <h>" are early by up to one Δ (OD measured
1,051,560 at e = 1 and 1,104,120 at e = 2). This is a wrong date, and no
line says the date may come later. No funds are lost, because the thief's
side reads epoch 0 and the `member` command shows the real opening. It is
still a wrong result on the common path.

**Fix.** L23128-23129, after "is unreached at the tip": "; e ranges over
the slot's valid members (§5 *Member (e, s) is valid*), and when none has
every absolute lock unreached, e_s is the slot's last valid epoch E_s".
L23136-23142: replace "A deposit at an older epoch opens sooner" and "a
member (e, s) below e_s" with "A deposit at another epoch opens at another
time" and "a valid member (e, s), e ≠ e_s". Replace the line's text "a
deposit still at an older epoch may open sooner" with "a deposit at another
epoch may open sooner or later". Update `fj3_od_*`'s pins to match. Add a
row: OD, `--destroyed ms1@0 --destroyed signer@0 --held @1 --height
499951080` (slot 0's last epoch, 9,493, has its lock reached): exit 0,
"shape 0: still spendable now by C (its C path)".

### I-4 [design] [author]: AT46's plain line on a privacy-only run prints "shapes  stopped" (empty <ids>)

**Where.** AT46, L23346-23351: "journal: DATE: <what> reported missing or
taken; treated as stolen (or: …); seats <list> compromised; shapes <ids>
stopped". r1 I-3's fix drops the seats clause for an empty <list>, but
nothing covers an empty <ids>. The privacy-only paragraph (L23327-23339)
replaces only AT41. Row `fj3_out_privacy_only` (L6774) pins "no AT41,
AT45, AT47 or AT48", so AT46 prints.

**Failure.** `card --held @0` on N, the most common loss there is (a card
copy), has no compromised shape. The line the user copies into the journal
is then "journal: DATE: a card copy reported missing or taken; treated as
stolen (or: not treated as stolen, because REASON); shapes  stopped". It
records that shapes were stopped when none were. §5d's list convention
defines no empty form, so Sonnet must choose.

**Fix.** L23350-23351, after "left out when <list> is empty, review r1 I-3":
"; and the clause \"; shapes <ids> stopped\" is left out when <ids> is
empty (every plain item `mk1@<i>`, `card` or `journal`)". Extend
`fj3_out_privacy_only`: N, `card --held @0` prints "journal: DATE: a card
copy reported missing or taken; treated as stolen (or: not treated as
stolen, because REASON)", and no line holds "shapes  stopped".

## Minor (one line each)

- M-1 [author] AT43's successor line, L23250-23254 ("with `@<h>` … also when it fills no seat"), against its block condition L23233 ("when a `--destroyed` item leaves a seat gone"). On HS, `--destroyed ms1@E --destroyed signer@E --held none` (no seat gone) or the I-1 re-run with `--held @2`, it is undecided whether "then make a successor replacing seats @2" prints. <R>'s L23406-23409 still prints AT47 (H-N). Only a line is extra or missing; no verdict changes. Fix: "the successor line also prints when no seat is gone and <list> holds `@<h>`, after the 'no seat is left …' line". The re-graded r1 M-12 stays Minor.
- M-2 [r1-open-fold] L23130-23132: "a lock equal to the tip is reached" is true for heights but not for time. Core's `IsFinalTx` needs nLockTime < the previous block's median time past (BIP-113), and CLTV needs nLockTime ≥ n, so `after(n)` with n = `mediantime` is not yet spendable. The error is one block at the boundary. This follows `member --for-spend` (pre-J3).
- M-3 [author] §7a L31915: "Run `mr lost-or-stolen MR1_CARD hot` (… `--held` and the tip)" leaves out `--network`. The card carries no network (measured), so on a signet or testnet set AT47 prints coin-type-0 paths and `--network main`. Conditions: a non-main set, and following §7a rather than the first-steps page.
- M-4 [consensus-fold] `fj3_at48_member_no_plates` (L6811), first case: THEIR_SEEDS includes B's words, but the run says `--held @1,@2` and B is the stolen seed. The gloss never yields that fill. Use `--held @0,@1,@2` for that case.
- M-5 [author] Run what you print: no row re-runs the remedy texts AT35 (`ms1@1`), step 2's "give the card's strings and the items before it", AT44's "run again without `--destroyed`", AT86's and the hot-seat refusal's named forms, or the destination rule's `mr address` on the successor.
- M-6 [author] Destination rule (b), L23876-23881: "(take it with `mr address` on the successor)" leaves out the "`--kits-updated` its digest" that §7a's own (b) gives. `address` refuses and names the flag, so it fails closed.
- M-7 [author] Step 7, L23051-23053: for a `--held` seat out of range, <item> is undefined (`@7` or `--held @7`). Row `fj3_refuse_seat_out_of_range` (L6753) says "the same form for `@7`". It fails closed.

## Nit

- N-1 [author] Held item (c): the join is decided. §5f L22787-22788 applies §5d's conventions, "lists" included, and §5d (L20310) joins a <list> with ", " and " and ", so this is "@0 and @2". A row with two seats would pin it.
- N-2 [r1-open-fold] L23138: "(and so before AT48's \"E and S\" line)" is false when an earlier AT48 line already printed the command. The main rule ("right after that line") still decides the order. Held item (d)'s other three choices are right: Fable's AT43 "ends" pin and its "no line starts 'seat @'" pin were both false against the spec (AT50 prints "seat @0 (letter B): assumed safe …"), and `<idOD0>` is used by no row.
- N-3 [author] Procedure 2 L23697-23698: "`create` prints it as hot child LEN/I of seed X", but J1's successor line reads "child 24/1 of B (letter X1)".

## Deferred minors in touched text, re-graded (`git diff 9579433c..HEAD`)

- `mr-fold-j3-spec-r1-deferred-minors` M-12 and `mr-fold-j3-root-made-hot-only-parent` (*Carriers* touched by I-1): they stay Minor. With `--held @2` the hot seat is no longer counted gone. <R> still takes `@<h>` because the parent cannot re-derive the child, which fails toward a needless H-N successor (see M-1).
- M-5 (AT42 touched by Q1): stays Minor. The both-forms refusal names the fix.
- `mr-fold-j3-at46-as-counted` and N-5 (AT46 touched by I-3): stay Minor and Nit. AT46's empty <ids> is new (I-4).
- `mr-fold-j3-held-merge-other-holder` (r1 adds three re-run lines): stays Minor. The re-runs still merge another holder's seats, and fail closed.
- M-1, M-2, M-3, M-6, M-10, M-11, M-13, M-14 and N-3/N-4: their text was not changed by the r1 folds. M-8's AT48 second-form command is now run (by `fj3_od_at48_reads_e_s`); its H-K `--retire-child` and `ms encode` halves stay open. None is now C or I.

## Create-input table (every command J3 prints or tells the user to run)

| command (where) | flags against the binary at `2e88f1e0` | required inputs | result |
|---|---|---|---|
| `mr lost-or-stolen MR1_CARD ITEM --card OTHER_CARD --held SEATS --network NET --height H --time T` (page 1; pages 3 and 5 with `root --root-letters` / `--destroyed root`) | unbuilt. Its shape is consistent: positionals never required, `--card` one value (M-13), `--destroyed` one value, `--held` `num_args(1..)` appended, `--height` and `--time` required, `--network` global (`member --help` lists it, so it is accepted after the verb) | complete | runs (rows `fj3_proc_page_*`). Which card is MR1_CARD: I-1 |
| AT57, AT66, journal page 1: "with every card … (one as the card …)" | partial by design | tip (clap), `--held` (AT33), `--root-letters` (AT34) supplied by refusals | `fj3_at66_completed_by_refusals`. Card choice: I-1 |
| §7a `mr lost-or-stolen MR1_CARD hot` + `--card`, `--held`, tip | as above | no `--network` (M-3) | `fj3_recipe_hot_command` |
| AT48 `mr member <c> --network --shape --epoch E --slot S --for-spend --height H --time T --seeds … --keys … KIT_SEAT_CHECKS --card …` | all exist except `--card` (J1, listed new); `--keys` takes values up to `--seat-check` | `<mr1>`, `--epoch`, `--slot`, `--height`, `--time` | runs with mk1 plates (`fj3_at48_member_runs`, `fj3_od_at48_reads_e_s` at E = 0 and 1, `…_no_plates`) |
| older-epoch line `mr member … --for-spend` | "…" is not an argument | none given | **fails as printed (I-2)** |
| AT47 `mr create --supersedes … --replace --keys --word1 --hot-child --retire-child --first-hot-child --root-letters --root - --root-first-card --seat-map --room 16 --shapes` | `--network --keys --word1 --hot-child --retire-child --first-hot-child --root --seat-map --room --shapes --hot-record --hot-key --hot-parent-passphrase --hot-parent-fp --sibling --role` exist; `--supersedes --card --no-other-addenda --replace --root-letters --root-first-card` are J1/J2, listed new | "…" defined (L23498-23501) | rows `fj3_at47_*_runs` |
| heir page `mr export MR1_CARD --card --network --seeds --keys --height --time` | all exist (`export --card` is built) | complete | `fj3_proc_page_heir_chain` |
| `mr member --compromised --for-spend --seeds B D` (destination rule) | exist | complete | measured exit 0 (r1-open fold) |
| destination (b) `mr address` on the successor | `--kits-updated` is J1, listed new; the printed line leaves it out (M-6) | — | fails closed |
| `ms encode --phrase -` | exists, `-` reads stdin (measured) | — | run by no row (deferred M-8) |
| `mr procedure <name>` (7 new pages + the existing ones they name) | J1 verb, unbuilt; each name is a §5c/§5d/§5e/§5f page | — | OK |
| re-runs: "adding `--held @<i>`", "with `--held @<i>` in place of `--held none`", "adding `--root-letters …`", "run again without `--destroyed`", AT42 root "with `--destroyed root`" | clap: an appended `--held` merges (Q5 B), `--root-letters` takes one value, `--destroyed` is a flag | — | the first three are run by rows; the AT44 re-run is not run (M-5); the AT42 root one fails closed (deferred M-5) |
| `bitcoin-cli getblockchaininfo` `blocks`, `mediantime` | Core RPC fields exist | — | OK (time boundary M-2) |

No early usage check pre-empts an intended refusal. Step 2 runs before step 3
(decode), and AT33/AT34 are steps 4/5, after decode, exactly as the exit-code
list says.

## Case table (decided output per input; undecided cells in bold)

- **Step order 1-7.** clap → step 2 `--held` value → `none` mix → no `mr1` → bad item → AT35 → both forms → no item → decode → AT33 → AT34 → chain → addendum, seat range, AT79, hot-seat item, AT86, AT87. Decided. The <item> text for a `--held` seat out of range is M-7.
- **ITEM kinds × plain/`--destroyed`.** Decided by the L22892 table. `@<i>`/`@<L>` destroyed → AT35. A hot-seat seat item or the child letter → refused naming `hot`.
- **`--held`.** One value or several, repeated, `none` alone, `@<h>`, `@<h>` not counting for the parent, an `@<i>` after it silently held (deferred M-1). Decided. **Its seats on a retired positional card bind to the old seed with no warning (I-1).**
- **Carriers.** Ordinary seed; root-made seed with or without `ms1@`; seat in `--held`; hot seat with `--destroyed hot`, with or without `--held @<h>`. Decided. **A seatless parent with no carrier while the hot seat is not gone: the successor line is undecided (M-1).**
- **Verdict AT36-AT39.** Wait 0 with no relative lock → AT38 "now"; wait 0 with a relative lock → "every deposit … older than <n>"; a positive wait → AT39 with an absolute part; no opening → AT39's second form. The thief's side is read at (0, s). Decided.
- **e_s.** A lock equal to the tip counts as reached (height: right; time: M-2). **Past a slot's last valid epoch: undefined (I-3).** **A deposit above e_s: the opening printed is too early (I-3).**
- **AT41.** Non-empty <list> → successor clause; empty → "no successor is needed". Decided. Privacy only → replaced. Decided.
- **AT42.** Per item kind; `hot` gets the same-child form or the successor form (Q1 A). Decided.
- **AT43.** Gone seats → per-shape forms, sweep lines, successor line, counted-as-gone lines (with the `--root-letters` clause when the run has none), and the hot line. No seat gone → "no seat is left …". Decided, except M-1.
- **AT44.** `hot` with `@<h>` in <R> or not; `mk1@`/`card`/`journal`. Decided.
- **AT45.** One line per compromised seat (none for privacy). Decided.
- **AT46.** Empty <list> → its clause left out. Decided. **Empty <ids> (privacy only) → "shapes  stopped" (I-4).**
- **AT47.** <R> empty → nothing; AT7 form; check-3 form; addendum alone; letters short → AT17; root line (i)-(iii); H-K/H-S/H-N/H-R. Decided.
- **AT48.** <U> open now → no line; now to old deposits → first form; later → second form with its command; no opening → "No path …". "With <letters>" leaves out `T_c` and gone seats. Decided. The older-epoch line is I-2.
- **AT50.** Five forms, first that applies, once per seed. Decided.
- **Chain.** Not linked → exit 1; AT7, AT74 and the chain-wide checks → warnings and the run goes on. Decided. **A retired positional card → no warning (I-1).**
- **An addendum alone.** `mk1@`/`card`/`journal`/its new seats → run; anything else → the Q6 refusal; its live chain is itself; AT47 → the addendum form. Decided.

## Advice lens (each new or changed advice text, followed literally)

- First-steps page "one as MR1_CARD" and the texts that copy it: give the retired card and you get a wrong seed binding (I-1).
- Older-epoch line: cannot run (I-2), and its date runs one way only (I-3).
- Counted-as-gone re-runs, cold and hot: appended per Q5 B, they run and turn the seat not gone (`fj3_destroyed_rerun_adding_held`, `fj3_carriers_held_signer`, `fj3_carriers_held_hot_seat`). The hot re-run still gets an H-N successor (M-1, M-12).
- r1 I-6 `--root-letters` re-run: runs (`fj3_destroyed_root_letters_rerun`). On a non-root set the clause is noise only, and is harmless.
- AT44 `hot` lines and AT42 `hot` forms: never "same child" when the parent is compromised or has no carrier left. Correct.
- AT41 empty form and AT47 addendum form: correct, and run.
- AT48 commands: run with plates. Correct.
- Destination rule (b)/(c): (b) leaves out `--kits-updated` (M-6).
- §7a recipe line: no `--network` (M-3). Its H-K `--retire-child` and per-set successors agree with AT47's H-K source line ("give every card of another set … as `--sibling`").
- AT66 / forgotten passphrase: the run completes through refusals. AT44's "if anyone could have reached the root plate before it was destroyed" reads oddly for a plate that is still there; this is documentation only.

## Run what you print

These rows run their printed commands: `fj3_at48_member_runs`,
`fj3_at48_member_no_plates` (see M-4), `fj3_od_at48_reads_e_s` (E = 0 and 1,
as measured), `fj3_at47_runs_carry_over`, `fj3_at47_hk_runs`,
`fj3_at47_hs_runs`, `fj3_at47_hn_runs`, `fj3_at47_root_line_runs`,
`fj3_at47_part1b_without_root`, `fj3_at47_room_successor`,
`fj3_destroyed_rerun_adding_held`, `fj3_carriers_held_signer`,
`fj3_carriers_held_hot_seat` (`fj3_hot_counted_as_gone_line`'s re-run),
`fj3_destroyed_root_letters_rerun`, `fj3_proc_page_first_steps`,
`fj3_proc_page_root_stolen`, `fj3_proc_page_kept_as_lost`,
`fj3_proc_page_heir_chain`, `fj3_at66_completed_by_refusals`,
`fj3_recipe_hot_command` and `fj3_destination_rule_lines`.

These pin text only: `fj3_od_at48_reads_e_s`'s and `fj3_od_at43_reads_e_s`'s
older-epoch line (I-2); the refusal remedies (`fj3_refuse_at35`,
`fj3_refuse_held_value`, `fj3_held_takes_item`, `fj3_refuse_at86`,
`fj3_refuse_hot_seat_item`, `fj3_refuse_at87`); AT44's re-run in
`fj3_destroyed_at43`; AT42's root re-run in `fj3_out_at42_forms`
(deferred M-5); `ms encode --phrase -` in `fj3_proc_page_kept_as_lost`;
and the destination rule's `mr address`.

## External facts checked

- BIP-85 `m/83696968'/{app}'/{index}'` from the master key: correct.
- BIP-65/BIP-113 (Core `IsFinalTx`, `ContextualCheckBlock`): a height lock n is final in block tip + 1 when n ≤ tip, as written. A time lock n needs n < MTP(tip), not ≤ (M-2).
- BIP-68/112: relative locks count from each input's confirmation, in 512 s units for the time form. "older than <n> blocks" and `v · 512 s` are correct.
- BIP-379 and §5: `after(n)` needs n < 2³¹, so a time-locked slot's valid epochs end in January 2038 (I-3).
- Core `getblockchaininfo` `blocks` and `mediantime` exist.

## Held items, graded

- (a) The older-epoch line's "…": Important, I-2 [design] [r1-fold].
- (b) e_s undefined past a slot's end, and too early above e_s: Important, I-3 [design] [r1-fold].
- (c) The <list> join: decided by §5d's convention, which gives "@0 and @2". Nit N-1.
- (d) The merge fold's four choices: all right. The placement rule decides the order; its "and so" parenthetical is N-2.

## Design concerns (ungraded, one line each)

- Seat ITEMs bind to the positional card by design (L22913). A rule that binds them to the live chain, with a retired seed named only by an explicit form, would remove I-1's class rather than warn about it.

C / I / M / N: 0 / 4 / 7 / 3
