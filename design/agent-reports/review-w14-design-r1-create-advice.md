r1 create-advice: 1C/11I/10M/1N

# W-14 design r4, review r1, lens create-advice

Reviewer: Opus, adversarial, read-only. Design `design/DESIGN_w14_refugium_roles_seeds.md` at 89b52fd7 (r4, d3d893d1). Line numbers are the design's (`Lnnn`) unless marked "spec". `mr` = `/scratch/code/shibboleth/w14-regtest-probe/target/debug/mr` (built from this branch; not rebuilt). The counts above cover the new findings A1-A12, M1-M10 and N1 only. The known items are graded in the next section and are not counted, except 6.5, which is worse than the builder says and is reported again as A10.

Runs made for this review, on this branch's `mr`:
- `bash design/w14-tools/mrc.sh '<2-key template>' --delta-blocks 52560 --role bob=cosigner:H` (bob is already `heir:H` in the script). Prints `mr: two \`--role\` values for bob: one per participant`, exit 1.
- `mrc.sh 'wsh(or_d(pk(@1/**),and_v(v:pkh(@0/**),after(1000000))))' …` prints `numbering: stored @0 = typed @1, stored @1 = typed @0`.
- `mr lost-or-stolen <j1 strings> root @1=root --root-letters B,D --network testnet --height 2800000 --time 1793000000` prints "mr: `@1=root` is not an item: …", exit 2.
- `mr create/child/root/lost-or-stolen/current/upgrade --help`, and the clap definitions in `crates/mr-cli/src/{child,create,lost_or_stolen}.rs`, `crates/mr-codec/src/kits.rs:224-300, 383-450, 2277-2305`, `chain_text.rs:2138-2155`.
- GUI spec at refugium-wallet origin/main f081c7b: §8.3 (L4290-4302) and L4812-4813 leave `root`, `seeds` and `passphrase` empty, so the online app gives `create` no secret.

## Known items: grades (lens: create-advice)

| Item | Grade | Why (one line) |
|---|---|---|
| builder r4 2.6 | N | Outside this lens: the Bases sentence names a section wrongly (§6.6 for §5.2). |
| builder r4 2.10 | M | The `--role` help and the "needs a --role per participant" refusal still list four tokens. Nothing fails, but the new tokens can be found only in the manual. |
| builder r4 2.11 | M | Outside this lens: one test vector's expected outcome is undecided. That fails a test, not a holder. |
| builder r4 2.12 | I | The no-card heading says never to use the words "as printed", yet on a later card a fresh grown letter's words come only from a no-card run, because the card does not exist yet. With 6.10, the CLI has no route it can follow for R-Q3/R-Q9 as amended. It fails closed, but the printed procedure cannot be followed. |
| builder r4 5.2 | N | Process: the pending marks are incomplete. |
| builder r4 6.5 | I (**worse than NIT: finding A10**) | On a later card made without the root, a left-out root value is silent. The root drops out of the newest notes, and a later `lost-or-stolen root` then keeps that root's children. |
| builder r4 6.7 | I | Step 3's printed command fails as printed (exit 2) for a `none` root. It fails closed, but the brief keeps any printed command that fails at C or I. Fix: step 7's skip sentence. |
| builder r4 6.8 | I | Under MD39 (a), the yearly line on an own-root addendum exits 1 as printed with the right plate whenever the addendum's shapes leave a root seat unused, which is the usual addendum. Under today's exit rule it would instead pass with that seat unchecked. |
| builder r4 6.9 | I | The regrow line of a level-1 seed listed again on an addendum fails as printed (exit 1). `--card` cannot fix it in a words run (`child.rs:53`). |
| builder r4 6.10 | I | `making-a-lettered-seed`'s grown-route command prints no words for a free letter (exit 1). |
| builder r4 6.11 | I | After a new-root successor, the root numbering is undecided. The next card's copied values then meet MD38 item 1's refusal, or a merge. |
| §9 MD38 (items 1-3) | M | Every option of every item fails closed or warns, and none seats a wrong key. |
| §9 MD39 | I | Option (a), as recommended, is 6.8: a printed yearly command that fails on addenda. Option (b) is an M: seats a root grows on an addendum get no yearly check. |

## Findings

### A1 (C): `--no-plate` is accepted on a grown seat that no run checks, so G15's only backup can be wrong unnoticed

- **Location**: §4.7 L1103-1112 ("Refused, exit 1, when L is not a grown letter of the run: … (found or `--grown`)"), with §2.3 L376-381 (the locked-device handover) and §7.2 row 3. Text from r1 8ad7d480 or earlier (bae22626; G15's grandchild form f5f4fdd6, r2).
- **Failure**:
  - Guided GUI, Advanced H1. At S4 the creator grows heir bob's seed D from `in/root-1.words` and `in/root-1.passphrase`. The passphrase file is one line, typed once (§3.6), and in this case it holds a slip ("hunter3" for "hunter2"). A wrong network in S4 (coin 1 for a mainnet card) has the same effect.
  - D is loaded onto bob's signer and its key exported. The online mint writes `create --shapes … --role bob=heir:D --grown @1=root --no-plate D`, with no `--root -`, because the online build takes no words (§7.1; GUI spec §8.3).
  - `create` prints G2 ("not checked: the parent is not given") and accepts `--no-plate D`, because the `--grown` declaration makes D "a grown letter of the run".
  - Bob's kit prints G15: "only plate <root> … and its passphrase regrow it". The run has no root, so no T8 line and no rehearsal line exist (see A2). No command ever compares grown(root, "hunter2", D) with seat @1.
  - Years later bob's signer fails. `mr child --network main --letters D MR1_CARD`, with the root plate and "hunter2", prints "seat @1 letter D: not a child of this root" and exits 1. Seed D is gone, and the heir path's coins cannot be spent.
  - The CLI has the same hole when a seat-seed parent is declared but not given (`--grown @5=D --no-plate K`).
- **Fix** (§4.7, after the existing refusal): "Also refused, exit 1, when seat <L> is grown only by declaration (`--grown`, its parent not given to this run, G2): "`--no-plate <L>`: seed <L> is declared grown from <P>, and <P> is not given, so this run cannot check that plate <P> regrows seat <L>'s key: give <P> to this run (`--root -` or `--seeds`), or keep an ms1 plate of <L>"." §2.3 and §7.2 row 3 gain: "the GUI offers 'parent plate only' (H1) only when the mint is given the parent: the Sitting build's `create` call with `root` (or `seeds`) set".

### A2 (I): a grown seat that is only declared gets no printed check, and on every GUI mint the root's lines are undecided

- **Location**: §2.4 L404-407 ("The GUI passes one `--grown` for every grown seat it plans, so each is checked wherever its parent is given"; "P not given → accepted, printed G2, not checked"), L422-427; §4.4 T8 row L934; §4.8 AT28 <root n's letters> L1444-1448; §4.5 L1021 (MD35 (b)'s "the card that first grows a seat from it checks it (AT28)"). Tag: r3 e488eafa (L404-405), on rules from r1 or earlier (bae22626).
- **Failure**:
  - Every Guided GUI mint is in this case. Root 1 grows alice's B (@0) and bob's D (@1) at S4. The online mint writes `--grown @0=root --grown @1=root` and no `--root -` (§7.2 row 7; the online build takes no words). The GUI never gives a parent, so "checked wherever its parent is given" checks nothing.
  - The design does not decide what this run prints for the root. Master prints the root index line, the root-plate note, T8, the root rehearsal line and the later-card line only in a `--root` run. The design also does not decide what the regrow line's "root <n>'s child at BIP-85 index <i>" prints, since the run knows neither n nor i.
  - Whatever the implementer picks, no printed command ever runs `mr child --check` with the root plate against B and D. A root-passphrase slip at S4 therefore stays hidden until a signer fails. The regrow route is the backup named in D7 (H2+H3) and MD7 (a) ("one plate backs all"), so that backup is unchecked by default.
  - Later GUI cards: a new seat declared `--grown @5=root` without `--root -` is not in AT28's <root n's letters>. That set holds only letters of a value, letters "this run's root <n> grows (the own-root form)", and seats grown from those. So MD35 (b)'s promise, "the card that first grows a seat from it checks it (AT28)", never comes true in the GUI.
  - A theft makes it worse. The first card has no "root N: …" line, so `lost-or-stolen root` hits AT34 ("give one `--root-letters` … per line \"root <n>: …\"") with no such line in any kit.
- **Fix** (§2.4, new paragraph after step 4): "**A grown seat known only by declaration** (G2) gets a printed check at the sitting.
  - For seats declared grown from `root`: the run prints T8's line once, 'with the root plate' (the run cannot tell roots apart), with `--letters` set to every seat declared grown from `root` and every letter grown from those seats. The root rehearsal line is printed in the same way.
  - For a seat declared grown from a seed <P>: 'with seed <P>'s plate, `mr child --check --parent - --network <net> --letters <its grown letters> MR1_CARD`', in stdout and in the rehearsal line of each kit whose role lists <P>.
  - AT28's <root n's letters> also takes every seat the run declares grown from `root`, named 'with the root plate' when no value names its root.
  - The root index line and the root-plate note print as on a later card without the root (§4.6). The regrow line's index follows A3.
  - The GUI's closing sitting (S6) runs each such line, and opens step 12 (First address) only after every one exits 0."

### A3 (I): a run not given a grown letter's parent has no source for its BIP-85 index, its root number or a seat seed's dates

- **Location**: §4.6 L1041-1069 (root index line: "re-printed in full in every sitting's kit notes … (index <i>, named on the plate), <M> (index <j>, added <date>)"; seat parent's index line "(seat @<i>, index <idx>, added <date>)"); L1079-1082 (regrow line "<root <n>'s | seed <P>'s> child at BIP-85 index <i>"); §8.6 row L20136-20141 ("Recovery without mr" step 3 reads "the line \"root N: … it has grown letters L (index I, …)\" of the newest card's notes"). Tag: r2 f5f4fdd6.
- **Failure**:
  - One-root set. The first card (`--root -`) grows B and D. Addendum 1 (`--root -`) grows G. Addendum 2 adds carol's own seed and is made without the root (`--root-letters B,D,G`).
  - C5 (RF L175) and §4.6 require addendum 2's creator kit to re-print "the full index line", with "(index <i>, …)" for each letter. The run's only inputs are `--root-letters` (letters) and `--root-added` (dates), so no index can be computed.
  - The same holds for the regrow lines in every later card's kits. The root number of a `--grown @i=root` seat is also unknown, and so is a seat seed's child's "added <date>": there is no `--root-added` twin for seat seeds.
  - W-14 points "Recovery without mr" step 3 at the newest card's notes, which now lack the index. That route fails as printed, unless the implementer invents an input.
- **Fix** (§4.6): "A run not given a grown letter's parent takes:
  - its index from `--grown-index <L>=<i>` **(proposed)**, repeatable and public, copied from the index lines (the GUI passes it from S4's `out/grown-<P>-<L>.info`);
  - a seat parent's child's date from `--grown-added <L>=<YYYY-MM-DD>` **(proposed)**, in the same way.

  A letter with neither is refused, usage, exit 2, before any prompt: "letter <L> is grown, and its BIP-85 index is not given: copy `--grown-index <L>=<i>` from the line \"root <n>: … it has grown letters …\" or \"seed <P> has grown letters …\" in the kit notes of this set's newest card"." Alternative, if no flag is wanted: the index lines and the regrow line print an index only when the run grows the letter, and "Recovery without mr" step 3 reads each letter's index from the notes of the card whose sitting grew it. In that case C5's "full" must be re-ruled.

### A4 (I): the `@<i>` side of `--grown` is undecided: typed or stored numbering, and four bad-value cases

- **Location**: §2.4 step 3 L400-413. Tag: r2 f5f4fdd6 (L400), on rules from r1 or earlier.
- **Failure**:
  - A first card whose positional template is typed out of order: `wsh(or_d(pk(@1/**),and_v(v:pkh(@0/**),after(1000000))))`, for which `mr` prints "numbering: stored @0 = typed @1, stored @1 = typed @0".
  - The run takes `--grown @1=root` with no root given, so G2 accepts it unchecked.
  - Several spec rules point different ways: `--keys` and `--word1` are typed numbering (spec L12735-12748); later-card flags are card seats (spec L20684-20687); a flag value between backticks in a print is typed numbering (spec L12731-12736), which covers the grown-from line's `--grown @<i>=…`; `lost-or-stolen`'s `@<i>` is card seats.
  - Read one way, the declaration marks the other seat. If that seat is a co-signer's, G5 refuses. If an heir and the creator swap, the wrong seat is recorded as grown, and the regrow line, G13 and the closure are all wrong.
  - Four more cells are undecided:
    1. a seat that is not on the new card (dropped on a room successor, or out of range);
    2. a seat of letter A (§2.3 says such a seat "is never a grown seat", but gives no refusal);
    3. `<P>` equal to the seat's own letter (`--grown @1=D` where @1 is D);
    4. a cycle, `--grown @1=K --grown @5=D`. Step 4's walk "follow parents to the first seed with none" never ends, and G19's text names three distinct seeds.
- **Fix** (append to step 3's rules):
  - "`@<i>` is a card seat in the stored numbering, as on every later card and in `mr lost-or-stolen`. On a first card typed out of order, G1 and G2 print '(typed @<j>)' after it (spec L12722-12730).
  - `@<i>` not a seat of the new card: usage, exit 2, "`--grown @<i>`: the new card has no seat @<i>".
  - Seat @<i> has letter A: usage, exit 2, "`--grown @<i>`: seat @<i> has letter A, the roots' letter: a grown seed has a letter B … P".
  - `<P>` is seat @<i>'s own letter: usage, exit 2, "`--grown @<i>=<P>`: a seed is not grown from itself".
  - Following the parents reaches one seat twice: usage, exit 2, "`--grown`: seats @<i> and @<j> are each grown, through the values given, from the other: one of them has another parent".
  - These run before G4 and G19."

### A5 (I): a `--grown` value copied for a seat that `--replace` replaces is taken unchecked for the new seed

- **Location**: §4.8 L1146-1150. "Adding a person": "and `--grown` with each value of its grown-from line" (r4 d3d893d1). "Replacing a seat": "the same `--root-letters` and `--grown` sentence" (r3 e488eafa). With §2.4 step 3. Tag: r3 e488eafa / r4 d3d893d1.
- **Failure**:
  - One-root set, seat @1 = bob's D (grown from the root). A successor that follows no theft replaces @1 with an ordinary seed G (bob's own entropy and plate).
  - Following "Replacing a seat" literally: `create --supersedes <base> --replace @1 --root-letters B,D --grown @0=root --grown @1=root …`, with no `--root -`.
  - Seat @1 now holds G, and `--grown @1=root` names it. The parent is not given, so G2 accepts it. G20 only warns ("seat @1's new seed (letter G) is grown from root").
  - The new grown-from line records "G grown from root 1 (seat @1)". Bob's kit gets a regrow line saying the root plate regrows G, and that is false.
  - With `--no-plate G` (allowed, see A1), G has no backup at all. AT47's part 1c avoids this by leaving out the seats in <R>, but the pages do not.
- **Fix**:
  - §2.4 step 3: "On `--supersedes`, a `--grown @<i>` for a seat in `--replace`, with its parent not given, is refused, usage, exit 2: "`--grown @<i>`: seat @<i> is replaced on this card, so a grown-from value copied from earlier notes names its old seed: leave it out for an ordinary new seed, or give <P> to this run so `create` checks the new seed"."
  - §4.8, both pages: "… and `--grown` with each value of its grown-from line, except a value for a seat this run replaces".

### A6 (I): a seat found grown from one given parent and declared grown from another is undecided

- **Location**: §2.4 L390-410, L422 ("Where the parent is given, detection decides"); §4.5 L1015-1017 (the expected set). Tag: r1 8ad7d480 or earlier (bae22626).
- **Failure**:
  - CLI, Advanced. The plan says dana's K is grown from bob's D, and D is grown from the root. The holder makes K with the root form ("The first sitting" step 3 with LETTERS B,D,K, one level with no card), so seat @5 holds root 1's child K.
  - `create --root - --grown @5=D …`, with D not given. Detection finds @5 grown from root 1 (G1). The declaration says D, and "P not given → accepted" (G2).
  - G3 does not fire (its P, D, is not given), and G4 covers only two declarations. So nothing decides which parent the grown-from line, G13, the regrow line, the closure and G19 use.
  - If the declaration wins: bob's G13 claims K, dana's regrow line sends her to plate D (exit 1 when tried), and the closure gives K to bob.
  - Sub-case: K also named in the root's mask makes K an expected child seat (§4.5). A K correctly grown from D is then refused by T20c, and T20c's remedy (step 2.2, the has-no-key tail) quietly turns it into the root's child.
- **Fix**:
  - Step 3 rule: "A seat found grown from a given parent <X> (step 2) and declared grown from another <P> is refused, exit 1: "`--grown @<i>=<P>`: seat @<i>'s key is <X>'s grown child <L>, not <P>'s: remove the declaration, or grow <L> again from <P> and export its key again"."
  - §4.5's expected set gains: "a seat `--grown` declares grown from a seed is never an expected child seat of a root, whatever the plate names".

### A7 (I): the grown-from line is not in the form `--grown` takes, and `the-root-plate-is-stolen`'s `--grown GROWN_FROM` fails as printed

- **Location**: §1 L299 ("in a form `create --grown` and `mr lost-or-stolen --grown` take"); §4.6 L1070-1075 (the line prints "<L> grown from <root <n> | seed <P>> (seat @<i>); … give `--grown @<i>=<root | P>` for each"); §4.9 L1534-1535 and L1579-1586 ("each `--grown` value it gives"; "` --grown GROWN_FROM`, GROWN_FROM the `--grown` values of the grown-from line"). Tag: r3 e488eafa.
- **Failure**:
  - A Guided set prints: "grown-from: B grown from root 1 (seat @0); D grown from root 1 (seat @1) — … give `--grown @<i>=<root | P>` for each". No `--grown` value is printed, and "root 1" must be hand-translated to `root`.
  - After a root theft, step 1 of `the-root-plate-is-stolen` fills GROWN_FROM as `--grown @0=root @1=root`.
  - §2.4 makes `--grown` "repeatable", which means one value per flag. The second value is then a positional ITEM: `mr lost-or-stolen <j1> root @1=root …` exits 2 today with "mr: `@1=root` is not an item: …". This happens at the urgent step of a theft.
- **Fix**:
  - §4.6: "The grown-from line prints the flags literally: "grown-from: `--grown @0=root --grown @1=root --grown @5=D` (B grown from root 1, seat @0; D grown from root 1, seat @1; K grown from seed D, seat @5): give these flags, as printed, to `mr create` and `mr lost-or-stolen` on this set"."
  - §2.4: "`--grown` takes one value per flag".
  - §4.9 pages: "GROWN_FROM the `--grown` flags of the grown-from line, as printed", and "… its `--grown` flags, as printed".

### A8 (I): `--root-added` appears in no CLI text, and without the root an added letter is mis-tagged and loses its date

- **Location**: §4.6 L1050-1056 ("tags each letter of `--root-letters` \"added <date>\" when `--root-added` gives it, else \"named on the plate\""); the later-card line L1256-1275, "Later cards" L1276-1288, G24 L1299-1304, and the page sentences L1146-1150, none of which names `--root-added`; G25 L1359-1368. Tag: r2 f5f4fdd6.
- **Failure**:
  - One root, mask {B, D}. Addendum 1 (`--root -`) grows G, and its notes print "G (index …, added 2027-03-01)".
  - Addendum 2 (carol's own seed, no root) is made per the later-card line and the "Later cards" paragraph: `--root-letters B,D,G`, with no `--root-added`. Its index line tags G "named on the plate". That is false, and G's date disappears from the newest notes.
  - Addendum 3 grows K from the root with `--root - --root-letters B,D,G`, copied as G24 says. G25 exits 2: "letter G is not named on root 1's plate: give the date it was grown, `--root-added G=<YYYY-MM-DD>`, from the line \"root 1: … it has grown letters …\"". The line it sends the holder to says "G (… named on the plate)".
- **Fix**:
  - §4.6: "A later-card run without the root tags a letter 'added <date>' when `--root-added` gives it, and otherwise prints it with no tag. Only a run given the root prints 'named on the plate'."
  - The later-card line, the "Later cards" paragraph, G24 and both page sentences add: "and one `--root-added <L>=<date>` for each letter that line tags 'added <date>'".

### A9 (I): the later-card line, the "Later cards" paragraph and G24 leave out `--grown`, so a seed grown from a seat seed drops off the later card

- **Location**: §4.8 L1263-1265 (later-card line: "give `create` <root values> on every later card …"), L1283-1287 ("Later cards": "one `--root-letters N:LETTERS` per line … and `--root -` …"), L1300-1304 (G24); §2.4 L427 ("An unchecked declaration can only widen a closure"). Tag: r4 d3d893d1 (on r3 e488eafa text).
- **Failure**:
  - First card with `--root -`. Root 1 grows bob's D (@1), and D grows dana's K (@5, found by the two-level detection).
  - The first card's later-card line says "give `create` `--root-letters B,D` on every later card".
  - An addendum adds a 2-of-2 of @1 and @5, made per that line, with no `--grown`. K is not grown in that run (§2.4: a later card learns grown seats only from `--grown`, or from detection with the parent given). The results:
    - the guardrail (§2.5) never sees K's regrower, so G8 does not refuse a 2-of-2 that bob alone can sign;
    - the alone-spend table says bob signs "with dana";
    - the addendum's grown-from line and bob's G13 drop K.
  - Bob's plate D is then stolen. `mr lost-or-stolen` with the newest notes gives no `--grown @5=D`, so `T_c` misses @5, and the successor keeps K, which the thief regrows from D.
  - A left-out declaration narrows the closure, which §2.4's sentence does not cover.
- **Fix**:
  - Later-card line: "… give `create` <root values> and the `--grown` flags of the grown-from line, as printed, on every later card of this set …".
  - "Later cards": "… one `--root-letters N:LETTERS` per line …, the `--grown` flags of the newest card's grown-from line as printed, and `--root -` …".
  - G24: append "; give `--grown` too, the flags of the grown-from line".
  - §2.4 L427 gains: "a left-out one narrows it, so every text that tells the holder what to give a later card names `--grown`".
  - Shared fix for A7-A10: every card's creator notes print one literal line holding all of the next card's typed inputs, "for every later card of this set, give: `--root-letters …` (each value) `--grown …` `--root-added …`".

### A10 (I): a root's value left out on a later card made without the root is silent and spreads (builder 6.5, worse than NIT)

- **Location**: §4.8 *The per-root `--root-letters`* L1385-1413, AT26b L1375-1384. Tag: r4 d3d893d1.
- **Failure**:
  - j3b two-root set. A plain addendum (no root) is given only `--root-letters 2:E,F`, so root 1's value is missing.
  - Cards record no root, so `mr` cannot tell. AT26b prints only in `--root` runs, and AT28 names only root 2.
  - B, C, D, G and H are ordinary seeds to this run. The addendum's notes print only root 2's index line, and a grown-from line without root 1's seats.
  - The next card copies "one … per line … of the newest card", so root 1 is gone for good.
  - Root 1's plate is stolen. Per AT34, the holder runs `mr lost-or-stolen root --root-letters 2:E,F`. `T_c` holds only E and F, and the successor keeps B, C, D, G and H, which the thief regrows.
  - The builder's "fails to a note" holds only in the own-root form.
- **Fix** (§4.8 *The per-root `--root-letters`*):
  - "A run given `<n>:` values prints, in each `creator` kit's notes and on stdout, "this set has <N> roots: give one `--root-letters` value for each of roots 1 … <N> on every later card", where <N> is the highest <n> given or numbered by this run's `--root -`.
  - A run whose `<n>:` values leave out a number below the highest is refused, usage, exit 2, before any prompt: "`--root-letters`: root <m> has no value: give one value per root, 1 … <N> (`<m>:none` for a root that has grown no letter)"."
  - Plus the shared literal line of A9.

### A11 (I): a person with several roles (GUI) collides with "one `--role` per participant"

- **Location**: §2.1 L309 ("A person may hold several roles"); §7.2 row 1 L2071 ("several per person") and row 7; §5.5 L1683 ("S(p) = every seat whose letter p's role lists"). Tag: r1 8ad7d480 or earlier (bae22626), with r2 f5f4fdd6 (§5.5).
- **Failure**:
  - Refuge 1 is owner-heir (bob heir, seed D at @1). Refuge 2 is a gift (bob recipient, seed K at @2; carol executor). The GUI gives bob two chips.
  - If row 7 writes `--role bob=heir:D --role bob=gift:K`, today's `create` refuses: "mr: two `--role` values for bob: one per participant" (exit 1, run above).
  - Writing one of the two roles drops the gift's G12 check or the heir's checks.
  - Writing two names splits S(p), so the alone-spend table misses a path bob alone can spend, for example a 2-of-2 of @1 and @2.
  - The design decides none of these.
- **Fix** (§2.2):
  - "A person may hold several roles: `--role <name>=<role>[:<letters>]` repeats with one name, one value per role token.
  - Two values with one name and one token stay refused: "two `--role` values for <name> as <role>: list every letter in one value". `creator` stays one person.
  - One kit per name, holding each of its roles' contents. S(p) (§5.5) and the @i table's Person column read every role of the name."
  - §8.2 adds `kits.rs:2287-2293`'s text change, and §8.8 adds its row.

### A12 (I): `--pin-epoch` is one value for many refuges, and `current --pin-epoch` keeps a required `--lead` it does not use

- **Location**: §6.5 L1886-1914; §7.2 row 4 L2074 ("per refuge … pinned epoch (Advanced)") and row 7 L2077 (writes `--pin-epoch`). Tag: r2 f5f4fdd6.
- **Failure**:
  - In Advanced, refuge 1 is a FIXED gift series pinned at epoch 3, and refuge 2 is owner-heir pinned at epoch 0, on one card. Row 7 can write only one `--pin-epoch`.
  - `create --shapes … --pin-epoch 3`: which shape's "member (E, 0), the first receivable" line names epoch 3 is undecided. A kit that names the wrong member sends a CLI holder's deposits to an epoch whose locks open years off from the plan.
  - `mr current` requires `--lead <L>` (its usage line), but the pinned answer ignores it.
  - A pinned epoch past e_hi (`--beyond-horizon`), or one whose deadline is already past, is undecided.
- **Fix** (§6.5):
  - "`create --pin-epoch <k>:<e>` **(proposed)**, repeatable, one per shape <k>; the bare `--pin-epoch <e>` only on a one-shape card (otherwise usage, exit 2: "`--pin-epoch`: this card has <K> shapes: give `<k>:<e>` for each pinned shape"). The GUI writes one per pinned refuge, and each pinned shape's kit line names its member.
  - `mr current --pin-epoch <e>` conflicts with `--lead` (usage, exit 2: "`--pin-epoch` answers the pinned epoch: give no `--lead`").
  - A pinned epoch past e_hi needs `--beyond-horizon` (today's refusal otherwise).
  - A pinned epoch whose deadline is at or before the tip prints "lead: none, the deadline has passed (block <H>, estimated between <early> and <late>)" and exits 0."

### Minor and Nit (one line each)

- **M1**: with AT20 deleted, `mr child --letters A` (root form; clap still lists A, `child.rs:25-28`) has no decided refusal text. It fails closed.
- **M2**: `--refugium-of 0` is undecided. Only 1 is refused (§5.6).
- **M3**: Role-token cells are undecided:
  - `--heir-card dana=…` for a `gift` role ("kit as heir") is refused today, "names no heir role" (`kits.rs:408-422`);
  - an `executor` with letters named as an `executor:<helper>` target is refused today, "names no helper role";
  - `--role carol=executor:` (trailing colon) would get the helper-only text.
- **M4**: a carry-over successor takes no `--shapes` (spec L20691), so the refuges' `name` and `fixed` lines cannot be passed on. It is undecided whether its kit notes keep them.
- **M5**: `upgrade` shares `--role`, `--seeds` and the kit builder, but §8.3 says nothing on whether it takes `--grown` or `--no-plate`, runs grown detection, or prints the grown-from and regrow lines.
- **M6**: master's AT27 sentence, "it is neither failed nor checked" (spec §5e, kept by §8.6's AT27 row), conflicts with §4.4's exit rule, "every letter of `--letters` matched". No printed command reaches the case.
- **M7**: AT22's added way out ("run again with your old root's plate and without `--root-first-card`", L1436-1439) does not say to grow the replaced seats again from the old root and export their keys again. A re-run with the new root's children's keys is refused by T20c for the creator's seats, and leaves the heirs' seats as independent seeds whose new-root plate goes unrecorded.
- **M8**: "Recovery without mr" is not updated for a grandchild, which takes two BIP-85 steps (root → D at D's index, then D → K). Following step 3 with K's index on the root's words gives other words, which step 4's block check catches about 15 times in 16.
- **M9**: run what you print. Section 4 below lists the printed commands that have no fixture and no expected exit. §8.8's "about 116" new rows are groups and do not map to them, so the spec PR's TRACE owes one executed row per command.
- **M10**: G16's "<recipient>" is undecided when no `gift` role lists the single seat (for example, the recipient is listed as `heir`).
- **N1**: the regrow line's "plate <P> and its passphrase" also applies when <P> is a grown seed, which has no passphrase. A root <P> prints as "plate root <n>".

## 1. Create-input table (every printed or GUI-written command against today's `mr` and the listed new flags)

| Command (where) | Flags against `mr <sub> --help` / clap | Verdict |
|---|---|---|
| `mr child --check --network <net> --letters <L,…> MR1_CARD` (T8, root rehearsal line, first sitting step 7, Rehearsing step 1, Restoring) | all exist; `--check` needs a positional card (given) | runs (j1/j3b) |
| `mr child --network NET --letters LETTERS` (first sitting step 3, remedy step 2.2) | exist | fails for a `none` root (6.7) |
| `mr child --network <net> --letters <L>` (has-no-key tail; AT29 depth 1) | exist | runs (j1) |
| AT28 `… --check --network <net> --letters <root n's letters> <new card> <chain cards>` | `--card` requires `--check` and a positional card (`child.rs:53`): met | runs (builder 6.2 probe); the GUI's declared seats are missing (A2) |
| AT28 seat-seed form `--check --parent - …` | `--parent` new, listed (§8.3) | proposed; first cards have no such line (A2) |
| successor rehearsal line `… --letters … MR1_CARD` | exist | fails on addenda (6.8) |
| AT29 grandchild `mr child --network <net> --letters <L> <card strings>` | no `--card`: OK | proposed walk |
| regrow line, G15 `mr child [--parent -] … --letters <L> MR1_CARD` | `--parent` listed | MR1_CARD undefined for a seed listed again (6.9); index unknown without a parent (A3) |
| `making-a-lettered-seed` `mr child … --letters <L> MR1_CARD` | exist | free letter: exit 1 (6.10) |
| `mr root --letters none` | `none` new, listed | proposed |
| `create --root - --root-letters …` on a later card (own-root form); G23's `--supersedes --root - --root-first-card --replace …` | `--root`, `--root-first-card` exist; `--root-letters` requires a later card (`create.rs:109`) | OK |
| later-card line / "Later cards" / G24 / AT26b / AT87c (`--root-letters` only) | `--grown` and `--root-added` missing | A8, A9 |
| `create --grown @i=<L\|root>` | new, listed | numbering and arity undecided (A4, A7) |
| `create --no-plate <L>`, `--root-added <L>=<date>`, `--refugium-of <N>`, `--accept-grown-cosigner` | new, listed | A1, A8, M2 |
| `create --pin-epoch <e>` | new, listed | one value for K shapes (A12) |
| `--role NAME=executor[:L]`, `gift:L` (GUI writes several per person) | tokens new; repeating a name hits "two `--role` values … one per participant" | A11, M3 |
| `--shapes` `name`, `fixed` | new keys | M4 (carry-over successor) |
| `mr current … --pin-epoch <e>` | `--lead` required today | A12 |
| `mr lost-or-stolen … --grown @<i>=<root\|L>`, `--root-letters <[N:]L,…\|none>` | new, listed | `GROWN_FROM` fails as printed (A7) |
| GUI row 7 first card: `--grown …=root`, no `--root -` | online build gives no root (GUI spec §8.3) | outputs undecided, no check (A2, A3) |
| `upgrade` (`--role`, `--horizon`) | shares `parse_role` | M5 |

## 2. Case table (rules; undecided cells marked)

| Rule | Cases → decided output (line) | Undecided |
|---|---|---|
| G1/G2/G3 (§2.4 L406-407) | found → G1; declared, parent given and not found → G3; declared, parent not given → G2 | found from X and declared from Y (A6) |
| G4 (L409) | two declarations for one seat; one letter with two declared parents | detection against declaration (A6) |
| `--grown` key (L400-412) | hot seat → usage | stored or typed; not on the card; letter A; own letter; cycle (A4); replaced seat (A5) |
| G5/G11 (L414, L461, L468) | grown co-signer → refusal; override with none → G11 | — |
| G6, G7, G8, G9, G10a/b, G12, G13, G14, G17, G18, G20, G23, G26 | as their lines | — |
| G15 / `--no-plate` (L1103-1112) | not grown → refusal | accepted on a declaration only (A1, decided and unsafe) |
| G16 (L1970) | `gift-solo` → warning | <recipient> with no gift role (M10) |
| G19 (L413, L471) | three links → refusal | cycle (A4) |
| G21/G22/G24/G25, `none` warning (L1321-1368) | as written; MD38 item 3 pending | G25's pointer when the line has lost the date (A8) |
| T8 / root rehearsal (L934-935) | per root; skipped for a root that grew no seat | declared-root first card (A2) |
| AT28 (L1440-1464) | per root, `<chain cards>` | seat declared `=root` without `--root -` (A2) |
| successor rehearsal (L1465-1480) | MD39 pending | addendum (6.8) |
| AT29 (L1492-1503) | depth 1 bare; grandchild card | — |
| index lines (L1041-1069) | with root; without root (letters, dates) | index, root number, seat-seed dates without a parent (A3); tag without `--root-added` (A8) |
| per-root `--root-letters` (L1385-1418) | forms and refusals; union and per-root readers | value left out (A10); MD38 items 1-2 pending |
| `mr child` exit (L910) | 0 iff ≥1 matched, no split, every `--letters` matched | AT27 letter (M6); `--letters A` root form (M1) |
| roles (§2.2) | tokens, letters, checks | several roles per name (A11); `--heir-card` with gift (M3) |
| `--pin-epoch` (§6.5) | `current` pin; `create` member line | K ≥ 2 shapes, `--lead`, past e_hi or past deadline (A12) |
| `--refugium-of` (§5.6) | 1 → usage | 0 (M2) |
| `name`/`fixed` (§5.2, §6.6) | refusals in the file's form | carry-over successor (M4) |

## 3. Advice lens (each new or changed text followed literally)

- T8, the root rehearsal line, step 7, Rehearsing, Restoring (two roots), the has-no-key tail, remedy 2.2, G21 (both), the `none` warning, G22, G23, G25's three texts, AT26: each reaches no wrong card or seat binding, and each fails closed when it fails. The exceptions are 6.7, and G25's pointer in A8.
- G3, G9, G10a/b, G12, G19, G20, G26: OK.
- G15: can be wrong without anyone knowing (A1).
- Regrow line: wrong for a re-listed seed (6.9) and for a replaced seat (A5); its index cannot be filled without a parent (A3).
- Grown-from line: not runnable as printed (A7).
- Later-card line, "Later cards", G24: incomplete (A8, A9, A10).
- AT22's way out: incomplete (M7).
- `making-a-lettered-seed`: unrunnable (6.10), and the no-card heading forbids the route (2.12).
- AT28: misses declared seats (A2).
- The successor's rehearsal line on addenda: 6.8.
- G13 and the alone-spend table: wrong under A6, A9 and A11.
- No text was found that makes a check pass a miscut seat under the design's exit rule. The holes are checks that are never printed (A1, A2), not checks that pass wrongly.

## 4. Run what you print: printed commands with no fixture and no expected exit

1. `mr root --letters none`.
2. `mr child --parent - …`: every form (words; `--check`; chain mode).
3. The two-level walk:
   - T8 with a grandchild letter;
   - the regrow line's grandchild clause ("same command and plate <Q>");
   - AT29's grandchild form;
   - MD36's walk-through on an addendum.
4. AT28 per root on a later card with two roots (j3b-based), and the seat-seed `--check --parent -` command.
5. The successor's rehearsal line per root.
6. "Restoring from the root plate": another root's plate exits 1, not today's 2.
7. `create` in the own-root form: G21 (both), G22, G23, G24, G25 ×3, AT26 "has made no letter", the `none` warning.
8. `create --root-letters 1:…`, `<n>:none`, and the per-root refusals; `lost-or-stolen --root-letters` per root.
9. `create --grown` (G1-G4, G19, G26), `--no-plate`, `--accept-grown-cosigner`, `--refugium-of 1`.
10. `create`/`current --pin-epoch`.
11. `--shapes` `name`/`fixed` new refusals.
12. `mr lost-or-stolen --grown`; AT47 part 1c; `the-root-plate-is-stolen` step 1 with `--grown`.
13. AT22's way-out re-run.
14. `making-a-lettered-seed`'s two commands.
15. The first sitting step 3 with a `none` root.

Each item needs a fixture (a `fj2_base`/`root_fixtures` card or a new one) and an exit code in TRACE (M9).

## Out of lens (ungraded)

- §3.6's `in/<seed>.passphrase` is entered once, while master's `--root` prompts twice. That single entry is where A1's slip comes from, and the GUI spec should decide on a second entry at S4.
