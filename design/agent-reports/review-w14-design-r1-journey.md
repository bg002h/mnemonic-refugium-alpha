r1 journey: 0C/8I/11M/1N

# W-14 design r4, review r1, journey lens

Reviewer: Opus (xhigh brief), read-only. Design `design/DESIGN_w14_refugium_roles_seeds.md` at
89b52fd7 (draft r4). Spec, code and TRACE are origin/master 6b210222. The `mr` binary is
`/scratch/code/shibboleth/w14-regtest-probe/target/debug/mr` (`mr 0.1.0-dev (b79a7883)`). The GUI
spec is refugium-wallet f081c7b, read from the builder's extract. One run was made, with
`design/w14-tools/mrc.sh` (J3). Fold tags come from `git blame` on the design.

Journeys walked:
1. Guided first sitting with grown heirs and a gift.
2. Advanced creator growing an heir from their own seat seed (MD29).
3. Executor with letters and without.
4. An addendum grandchild whose parent sits on an earlier card or on a sibling addendum (MD36).
5. Successors: with the own root, with a new root, and after a theft.
6. j3b (two roots) through T8, AT28, the rehearsal lines and "Restoring".
7. A root that grows no seat (MD35).
8. Recovering from plates years later, a grandchild included, with mr and without it.
9. The yearly rehearsal.
10. `mr lost-or-stolen --grown` after a stolen parent.

## Known items: grades

| Item | Grade | Why |
|---|---|---|
| builder 2.6 | N | A Bases sentence names §6.6 for runs that sit in §5.2. No holder or implementer step changes. |
| builder 2.10 | M | A CLI holder reads the `--role` help (`create.rs:216`) and the refusal "needs a --role per participant" (`app/create.rs:1808`), and the example tokens of the SeatUnlisted refusal (`error.rs:2787`, "as `--role NAME=heir:{0}` … or `creator:{0}`"). None of them names `executor` or `gift`. Every such path fails closed. |
| builder 2.11 | M | Implementer-facing (doc comments, what the vector means). No journey reaches it. |
| builder 2.12 | I | L188 opens a CLI journey: grow a fresh letter on a later card. That journey has no permitted source of the words. With a card, the letter is on no seat (exit 1, no words). Without a card, "Words printed without a card" says never to use them. No text says that the own-root form's T20c/T20r key match at `create` is the check. |
| builder 5.2 | N | Pending marks only. |
| builder 6.5 | M | Worse than "fails to a note". The omitted root's index line is missing from that card's notes. Every W-14 text copies from the newest card (ROOTLINES), so the line is then gone from all later notes. A later own-root run with that root meets the G21 no-match text. `lost-or-stolen root` still marks the root's seats only through the grown-from line's `--grown @<i>=root` values, and only if the holder gives them. It fails closed, and needs a two-root set plus a copying slip. |
| builder 6.7 | M | Step 3's new text claims it "runs for any plate, a `--letters none` root's included". That is false: an empty LETTERS exits 2. Step 3 needs step 7's MD35 skip sentence. The path needs a reserve root and step 3 run for it. Nothing is lost. |
| builder 6.8 | I | Under MD39 (a) the line prints on every addendum of a root set. An addendum repeats every parent seat (spec L22682-22683), so the root's letters are always on its card. With MR1_CARD alone, the unused root seats have no fingerprint, so the line exits 1 every year. Its own text then says "deposit nothing more to this card's shapes". The line needs AT28's `<chain cards>` (`--card` per other card). |
| builder 6.9 | I | Worse than the builder says: see J6. |
| builder 6.10 | I | The page's grown route exits 1 with no words for every free letter. Those are exactly the seeds the route exists to make. Fix it together with 2.12: use the no-card form, and add the T20c/T20r note. |
| builder 6.11 | I | A new root is made in the flow that follows a root theft. The next card's holder then has two "root 1" lines. MD38 (a) refuses copying both. Copying only the old line leaves the new root's seats out of `--root-letters`, so a second `lost-or-stolen root` rests on the grown-from line alone. Fix: a new-root successor prints no index line for an old root, since AT22 replaces every seat the old root grew. It prints only its new root's "root 1" line. See also J8. |
| §9 MD38 | M | Under (a) and (b) alike, each of the three items fails closed. Rec (a) fits the walked journeys. Item 1's refusal is what 6.11's holder meets, so 6.11's fix must land with it. |
| §9 MD39 | I | Rec (a) aims right: without it, seats a root grows on an addendum get no yearly check. As written it prints 6.8's failing command. Adopt (a) with the chain added to the line. |

## Findings, C and I

### J1 (I): the Guided first card is minted without the root, so it gets no root check, rehearsal line or root records

- **Location:** §7.2 rows 6-7 (L2076-2077), §2.4 step 3 (L403-405), §4.6 (L1056-1057).
- **Fold tags:** §7.2 r0 bae22626, so "r1 8ad7d480 or earlier"; §2.4's GUI sentence r3 e488eafa.

**Claim.** The Guided default grows every heir's seed and every creator seat seed from the root (R6, MD7 (a)). Under D13 the GUI mints online: §7.2 row 7, after §7.3's offline steps S2-S4. The online mint never has the root, so it passes `--grown @i=root` for each seat (§2.4), and each one prints G2, "not checked: the parent is not given". The design never says what such a first card prints or checks:
- T8 and the root rehearsal line are root-run outputs (`rootrun.rs:933-935`, `kits.rs:3176-3181`). A Guided Refugium therefore gets no key check before deposit and no yearly root rehearsal.
- No root index line and no later-card line are printed. Later texts all copy `--root-letters` from these lines (AT34, the theft pages, "Adding a person"), so they have no source.
- The regrow line's "index <i>" is unknown to the run (J4).

**Failure.**
1. alice (creator), bob (heir) and eve (gift) are planned Guided. The Sitting's S3 makes root 1 naming B, D and G, and S4 grows B, D and G.
2. At the export phase bob sets a passphrase on his signer, as the GUI's step 3 allows (GUI L3437-3438: "A passphrase, if any, is set on the signer first").
3. The online mint gets `--grown @0=root --grown @1=root --grown @2=root`. It prints G2 three times and mints. No kit holds a T8 line or a rehearsal line.
4. Years later bob's signer is lost. The creator follows bob's regrow line: `mr child --network signet --letters D MR1_CARD` with the root plate. The result is "letter D: not grown from this plate", exit 1. The kit's claim that plate A regrows seed D was never true, and nothing checked it.
5. If the root plate is stolen instead, `mr lost-or-stolen MR1_CARD root …` gets AT34: "give one `--root-letters <n>:<letters>` per line \"root <n>: …\" in the kit notes of this set's newest card". No such line exists.

**Fix (decide; recommended text).** Add to §2.4 after step 4:

> **A first card whose seats are declared grown from `root` and that is given no `--root -`** (the GUI's Guided mint, D13). The run treats "root 1" as the one regrower (MD19 (a)). It prints:
> - T8 and the root rehearsal line for root 1, where <letters> is every letter `--grown` declares grown from `root`, plus every letter declared grown from one of those, ascending.
> - The later-card line, with `--root-letters <those letters>`.
> - Root 1's index line in its declared form: "root 1: it has grown letters <L> (declared; this run was not given the root: its mask and indexes are on the plan sheet), …".

Add §7.3 row **S5a**:

> Root check: before any plate is engraved, the Sitting runs T8's check for each root of the plan. It compares `bip85::grown` for each planned letter with the minted card's fingerprints from the plan stick, and refuses to engrave on a mismatch with T8's remedy, "export it again with no passphrase".

Add to §7.2 row 7: "on a first card, these `--grown …=root` values are the only record `mr` gets of the root (§2.4)".

### J2 (I): Guided grows a creator's own quorum seats from one root, which the new guardrail refuses

- **Location:** §2.3 creator row (L358), §7.7 "How many independent seeds" (L2135), §2.5 (L436-438).
- **Fold tag:** r2 f5f4fdd6.

**Claim.** MD7 (a) grows every creator seat seed from the root. RF L104's multi-shape Refugium includes the creator's own "2-of-3 with independent seeds kept under different backup strategies". §2.5 makes seats with one regrower a single signer inside a `thresh`, and refuses that (G8). The design does not say what Guided's seed plan does when two creator seats share a quorum. As written, the default plan ends in a refusal. The only override, `--same-seed`, would let the root plate alone sign 2 of 3.

**Failure.**
1. Guided plan: refuge "2of3-heir" with alice on @0 and @1 (her own two keys), carol on @2 and bob (heir) on @3.
2. Screen 3 plans @0 as B and @1 as C, both grown from the root (MD7 (a), §7.7).
3. The mint passes `--grown @0=root --grown @1=root`. Seats @0 and @1 now have one regrower inside `thresh(2,pk(@0),s:pk(@1),s:pk(@2))`, so the same-seed guardrail refuses with "(grown from one plate root)". Screen 5 shows the user a refusal that their own Guided plan created.

**Fix.** Decide this with the owner, since MD7 (a) and L104 meet here. Recommended text for §2.3's creator row, Guided cell:

> seat seeds grown from the root (MD7 (a), L196: one plate backs all), except a seat that shares a `thresh`/multi or a conjunction with another of the creator's seats (§2.5's scope). The first such seat is grown from the root; every other one gets an independent seed with its own backup strategy (RF L104).

§7.7's default becomes "one per co-signer, and one per further creator seat in one quorum". Its help line gains: "two of your seats that must sign together never grow from one plate: that plate alone would sign for both".

### J3 (I): a person with several roles cannot be passed to `mr`

- **Location:** §2.1 (L309-311), §7.2 row 1 (L2071), §5.5 closure (L1683-1688), §2.2.
- **Fold tag:** r0 bae22626, so "r1 8ad7d480 or earlier".

**Claim.** §2.1 and §7.2 let one person hold several roles. `mr` takes one `--role` per name. Run today (branch build):

```
bash design/w14-tools/mrc.sh '<owner-heir>' --delta-blocks 52560 --role bob=cosigner:A
mr: two `--role` values for bob: one per participant
```

It exits 1. The design never says how the GUI passes such a person. Each workaround is wrong:
- Two names split the person's rows in §5.5. The alone-spend table is ruled "per person" (RF L96) but is computed per role name.
- One role listing every letter puts a gift seed under the heir checks.
- An estate executor who also signs a gift's fallback needs `executor` both with and without letters. `--heir-card <heir>=executor:<name>` refuses a name with letters ("the executor names no helper role", spec L16204-16210).

**Failure.** eve is an heir on refuge 1 (seat @2, seed G) and receives birthday gifts on refuge 2 (`gift-solo`, seat @3, seed K). This is RF L61's typical child.
- `--role eve=heir:G --role eve=gift:K` is refused, exit 1, as above.
- `--role eve=heir:G,K` fails with "heir eve's kit would hold every seat: the heir never holds every seed" (`kits.rs:2526-2527`, no override). This is the check MD9 (a) exempts gifts from.
- The names `eve` and `eve-gift` give two kits and two alone-spend rows for one person.

**Fix.** Add to §2.2 and §7.2 row 1:

> One person, several roles: `--role` takes one NAME several times, once per role token, each with its own letters. The refusal "two `--role` values for <name>" becomes "two `--role` values for <name> with role <role>". Each (NAME, role) pair gets its role's kit, as today. The closure S(p) (§5.5), the alone-spend rows, the @i table's Person column and G13 are per NAME, over the union of its roles' letters. §2.2's per-role checks (MD9 (a)) read each (NAME, role) pair alone, so a seed that a person's `gift` role lists is never under the every-seat refusal of that person's `heir` role. A letter is still in one role only ("seed <L> is in two kits" is unchanged). `--heir-card <heir>=executor:<name>` takes a NAME that has a `helper` role or an `executor` role without letters.

The GUI passes one `--role` per (person, role chip).

### J4 (I): a run without the parent cannot know the BIP-85 index its lines print

- **Location:** §4.6 root index line, seat-parent index line and regrow line (L1041-1063, L1066-1069, L1079-1083); §8.6 "Recovery without mr" row (L2317).
- **Fold tags:** r2 f5f4fdd6 and r4 d3d893d1 (§4.6); r3 e488eafa (§8.6 row).

**Claim.** C5 re-prints the root index line, "(index <i>, named on the plate | added <date>)" for each letter, in every sitting's notes. The regrow line prints "child at BIP-85 index <i>". Both print in runs not given the parent:
- every later card without `--root -`;
- every seat known only from `--grown` or `--root-letters`;
- every GUI mint (J1).

Such a run cannot compute <i>. §4.6 decides what such a run leaves out ("its plate names letters …") but not the index. §8.6 rewrites "Recovery without mr" step 3 to read the index from "the newest card's notes", and signer menus cannot reach index 270,028 (spec L20167). So recovery without `mr` sends the holder to a line that a rootless run cannot fill.

**Failure.**
1. On j1 (root 1 grew B at @0 and D at @1), the creator adds a refuge on a plain CLI addendum with `--root-letters B,D` and no `--root -`.
2. Its notes, now the newest card's, must print "root 1: it has grown letters B (index ?, …), D (index ?, …)", and bob's regrow line "child at BIP-85 index ?".
3. Years later, with no `mr`, the holder follows "Recovery without mr" step 3 as rewritten and finds no index.

**Fix.** Add to §4.6 under the root index line, and the same for the seat-parent index line:

> A run not given a grown letter's parent cannot know its index. Each such entry reads "<L> (index in the notes of the card that grew it, named on the plate | added <date>)". The regrow line then reads "your seed <L> is <root <n>'s | seed <P>'s> child (BIP-85 BIP-39 application, English, 24 words; its index is in the notes of the card that grew it)".

§8.6 "Recovery without mr" step 3 reads:

> index I: the index that the line "root N: … it has grown letters …" gives for L in the notes of the card on which L was grown (the first card, or the later card whose run grew it with `--root -`).

### J5 (I): `--grown @<i>` is keyed by seat index, but a successor puts a new seed at that index

- **Location:** §2.4 step 3 (L400-410), §4.6 grown-from line (L1070-1078), §4.8 "Replacing a seat" (L1150-1153), §4.9 `T_c` (L1548-1552).
- **Fold tags:** r3 e488eafa (grown-from line, the page), r4 d3d893d1.

**Claim.** The grown-from line records "<L> grown from <P> (seat @<i>)" and tells the holder to give `--grown @<i>=<root | P>` on every later `create` and `lost-or-stolen` run. A seed replacement keeps the seat index and takes a fresh letter (AT15), so one value then names two different seeds on one chain:
- "Replacing a seat" copies every value, including the replaced seat's. The new ordinary seed is then declared grown (G2, unchecked).
- `lost-or-stolen` applies `@<i>` to every card given, retired cards included.
- Whether the line keeps a retired seat's entry is undecided. If it keeps both, the next copy gives two values for @<i>, and G4 refuses, naming two parents for one letter.
- Combined with AT87c's printed "or leave <L> out" (M2), a retired root-made seat can drop out of both records that `lost-or-stolen root` reads.

**Failure.**
1. Base card C0: alice's B at @0 and bob's D at @1, both grown from root 1. Bob's signer is lost, not stolen.
2. Following "Replacing a seat": `mr create --supersedes <C0> --replace @1 --root-letters B,D --grown @0=root --grown @1=root …`, with bob's new ordinary seed E at @1 and no `--root -`.
3. The run prints G2, "seat @1 (letter E): declared grown from a root of this set". The @i table shows "E (declared grown from root)". §5.5 gives alice "alone" on refuge 1's heir path. The new grown-from line says "E grown from root (seat @1)", and every later card copies it.
4. Every later `lost-or-stolen root` puts E in `T_c` and orders an urgent replacement of a seed the thief cannot derive. If the holder instead drops `@1=root`, the record no longer says that C0's retired @1 (D) is root-grown.

**Fix.** Write the letter into each value: `--grown @<i>:<L>=<root | P>`. The grown-from line prints that form and keeps the entries of retired seats (a letter is one seed in a chain, AT15).
- `create` applies a value only when the new card's seat @<i> has letter <L>. Otherwise it leaves the value out with the stdout line: "`--grown @<i>:<L>`: seat @<i> of this card has letter <M>: a retired seat's value, read only by `mr lost-or-stolen`".
- `mr lost-or-stolen` applies a value to card c only when c's seat @<i> has letter <L>.
- "Replacing a seat" adds: "for a seat you replace, give its new seed's value only if you grew it".
- Delete AT87c's tail "or leave <L> out". This card's root line is built from `--root-letters`, and later cards copy it.

### J6 (I), builder 6.9, worse than reported: the regrow line names "this card alone", which fails wherever the card lacks the path

- **Location:** §4.6 regrow line (L1079-1088), §4.7 G15 (L1103-1110), §2.8 (L533-534).
- **Fold tags:** r0 bae22626, so "r1 8ad7d480 or earlier"; r2 f5f4fdd6; r4 d3d893d1 (the "names this card alone" sentence).

**Claim.** The builder shows the failure on fixture RA, with "bob=heir:D … as fixture RA does". It is not a fixture choice. On every addendum, every carried seat must be listed by a role: spec L20794-20797, and `kits.rs:2415-2422` loops over all seats with SeatUnlisted, no override. So every addendum of a set with a grown heir re-lists that heir. When the addendum's shapes do not use that heir's seat, the seat has no fingerprint there (spec L20483-20516). The heir's kit on that addendum then prints a regrow line that exits 1 as printed (builder probe: "not checked", words with a caveat, exit 1). For an H1 heir (`--no-plate`), G15 prints the same command as the only route after device loss.

The same holds after a non-theft successor replaces a grandchild's parent seat. The "through seed <P>" clause then names a card on which P is not seated, so the root route cannot reach the grandchild.

**Failure.**
1. j1: root 1 grew bob's D at @1.
2. An addendum adds dana's K at @5, grown from D. Its shapes use @0 and @5, and `--role bob=heir:D` is required.
3. bob's addendum kit prints `mr child --network <net> --letters D MR1_CARD`, with MR1_CARD the addendum. The run prints "seat @1: no fingerprint on the card (or `00000000`): not checked" and D's words under a caveat, then exits 1.

**Fix.** Add to §4.6 and §4.7:

> MR1_CARD in the regrow line and in G15 is this card only when seat @<i> has its fingerprint here. Otherwise the line reads "your seed <L>'s regrow line is in your kit notes for card <set id>: seat @<i> has no fingerprint on this card", where that card is the first of the chain, base card first, on which seat @<i> has a fingerprint (AT29's rule, §4.8). When seed <P>'s seat is only on retired cards, the "through seed <P>" clause reads "; so does plate <Q> (with its passphrase): regrow seed <P> first, with retired card <set id>, then <L> from <P> with the command above".

### J7 (I): FIXED refuges and birthday series have no epoch rule in Guided

- **Location:** §6.6 FIXED (L1931-1932), §6.7 birthday series (L1972-1973), §6.5, §7.2 row 4 (L2074), §7.6 (L2116-2118).
- **Fold tags:** r0 bae22626, so "r1 8ad7d480 or earlier"; r2 f5f4fdd6.

**Claim.** FIXED says "deposits keep going to the pinned epoch", but pinning is Advanced only (§6.5, §7.2 row 4). A birthday series is "FIXED per epoch", with one epoch per birthday (D5), and §7.6 draws FIXED as one flag. RF L61 rules prefunded birthday gifts. The design never says which epoch a Guided deposit into a gift or a series goes to. Today's default is the first receivable epoch (§6.5: only the Advanced Receive pins), and it gives the wrong opening date in two cases:
- a prefunded later birthday lands in birthday 1's epoch;
- a top-up within `--min-lead` of a birthday lands in the next year's epoch.

**Failure.**
1. Guided series for eve: Δ = 52,560, first birthday 2027-10-26, H₀ = 1,028,631 (§6.8 table).
2. The creator prefunds birthdays 1 to 5 in 2026. Each Receive hands out epoch 0, so all five open between 2027-10-26 and 2027-12-03.
3. Two weeks before birthday 1, a top-up gets epoch 1 (between 2028-10-06 and 2028-12-20).

**Fix.** §6.6 FIXED reads:

> deposits keep going to the refuge's fixed epoch: for a single gift its epoch 0, for a birthday series the epoch of the birthday the deposit is for. A FIXED refuge's Receive asks "for which date?" and lists its epochs whose lead is at least the minimum lead. No pin is needed: `mr address --epoch <e>` hands them out today. An epoch below the minimum lead needs D8's pin, which is Advanced only. Guided then says "too close to <date>: this deposit would open with the next gift (epoch <e+1>); Advanced can still pin epoch <e>".

§7.6: "FIXED shows one flag per funded epoch (a series has one per birthday)".

### J8 (I): a root plate treated as stolen can grow new seeds through the own-root form

- **Location:** §4.8 "An old root is given again only in the own-root form" (L1185-1187) and the own-root check; §8.6 pages row (L2337), which stops at spec L24063, before the sentence at L24066-24068.
- **Fold tags:** r2 f5f4fdd6 (§4.8); r3 e488eafa (§8.6 row).

**Claim.** Master's guard is T10, which refuses an old root on any later card ("the same old root is never given again"). W-14 runs T10 only in the new-root form. The own-root check (G21, G22) accepts any root whose listed letters match chain seats, retired cards included. After a root theft:
- AT47's successor still re-prints the root's line from part 1b's `--root-letters`.
- "Adding a person (addendum)" says to give `--root -` without `--root-first-card` "when the root grows a seed there".
- The unchanged spec sentence still promises "A root plate found again is still treated as stolen … Do not give it to `--root` (T10 refuses it)".

Nothing refuses it now.

**Failure.**
1. Root 1's plate is lost and treated as stolen: `mr lost-or-stolen … root --root-letters B,D`.
2. The AT47 successor S1 replaces B and D with ordinary seeds E and F. Its notes still print "root 1: … it has grown letters B (…), D (…)".
3. The plate is found again.
4. Later: `mr create --addendum-to <S1> --card <C0> --root - --root-letters B,D …` with that plate. B and D match on retired card C0, AT87c passes, G21 and G22 pass, AT28 passes.
5. The new heir's seed K is grown from a plate whose words may have been copied.

**Fix.** Add to §4.8, after the key match in the own-root check:

> **G27**, exit 1, no override, when root <n>'s value is not `none` and no letter of it is on a seat of the live chain: "root <n> fills no seat of the live chain: every seat it grew has been replaced, as `mr lost-or-stolen` does when a root plate is stolen; a root plate treated as stolen is never given to `create` again (`mr procedure the-root-plate-is-stolen`). Grow the new seed from another seed of this set, or make an ordinary seed".

Widen §8.6's pages row to L24042-24068: "Do not give it to `--root` (T10 refuses it)" becomes "Do not give it to `--root` (`create` refuses it: T10 as a new root, G27 as this set's own root)".

A root stolen while still `none` leaves no trace that `mr` can read. The theft page should add "on later cards, never type that root at `--root`".

## Minor and Nit

- **M1:** §2.8's Kits bullet says the creator's kit holds D's index line. §4.6 prints the seat parent's index line only in kits whose role lists the parent (bob's). So the creator, who backs up every descendant (L191), lacks the grandchild's index for recovery without `mr`. Pick one.
- **M2:** AT87c keeps master's "or leave <L> out" (§8.11 row). Under C5's re-print, the next card's root line is built from `--root-letters`, so the letter, with its index and date, vanishes from every later card's notes. A later own-root run given the retired card then meets G22, whose remedy ("copy … from the newest card's notes") no longer has the letter. Fails closed; needs a replaced root seat, the leave-out, and a later own-root run. Fixed by J5's deletion.
- **M3:** "Restoring from the root plate" step 1 still uses "the first card's notes" and MR1_CARD. A creator's own letter grown on a later card in the own-root form is not restorable as written (exit 1, fails closed). Needs a later-grown own letter and every signer lost.
- **M4:** `--no-plate` is recorded in no grown-from line or later-card line. A CLI addendum must re-list an H1 heir (`kits.rs:2415-2422`), and then prints a kit that lists an ms1 plate that does not exist, and drops G15.
- **M5:** §2.4 step 2, "every one of the seat's known key facts matches g", is vacuously true for a seat with no fingerprint and no xpub. Require at least one known fact.
- **M6:** In Advanced, growing an heir from the creator's root-grown seat seed (depth 2, MD29 (a)) silently forecloses growing that heir's children: G19 refuses them later. Screen 3's help for that choice should say so.
- **M7:** AT28's seat-seed regrower command ("with seed <P>'s plate, … `--parent -` …") goes into the creator kit's rehearsal line even when <P> is an independent heir's seed whose plate the creator does not hold. On a first card, no yearly line covers that link at all.
- **M8:** "Restoring from the root plate" with two roots, and step 7, compare the run's first line with what the notes' line "says the plate names". A later card made without the root leaves out that clause (§4.6).
- **M9:** The no-card heading of `--parent -` reuses the root's text ("`create --root` checks the keys …", "see \"Restoring from the root plate\"") for a seat-seed parent.
- **M10 (secret handling, logged only):** the no-card two-level route (§2.8, §4.4) has the holder type a printed child's 24 words back into `mr child --parent -`.
- **M11:** MD38 item 3 (ii): a wrong plate taken as the `none` root fails at AT28 (good). AT28's remedy, "a key was exported with a passphrase or from another seed", does not name the likely cause, another root's plate typed into the run, so a creator can loop. Fails closed.
- **N1:** §5.4's "(no role lists it)" Person cell is unreachable except for the hot seat. SeatUnlisted refuses every other unlisted seat (`kits.rs:2415-2422`).

## Outside this lens (ungraded)

- G20, AT22's added way out and "Replacing a seat" allow a grown replacement only when the successor "follows no loss or theft". L205 says "non-theft". Whether a lost (not stolen) seed may be replaced by a grown one is a ruling-carriage question for the owner.
