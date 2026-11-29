w14 r5 decisions: 4 points (MD46-MD49; 3 ruling conflicts, 1 of them recommended), 13 text fixes, 0 unplaced

# W-14 design r5, builder r5: decision memo

Author: Opus (xhigh brief). Read-only except this file (uncommitted). Inputs: design r5
`design/DESIGN_w14_refugium_roles_seeds.md` (dbd357a1, "note Ln"), builder r5
`builder-check-design-w14-r5.md` (884c9a43), the rulings "RF" (225 lines today; L224 and L225
are status lines), the r1 memo (ee4189b1, shape only), FOLLOWUPS `w14-design-r1-deferred-minors`.
`mr` is the existing branch build `/scratch/code/shibboleth/w14-regtest-probe/target/debug/mr`
(`mr 0.1.0-dev (b79a7883)`); `git diff --stat b79a7883 HEAD -- crates` prints nothing, so its
`crates/` equal this branch's. I did not rebuild: my scratchpad is under /tmp, which the brief
also forbids. Toolkit manual read with `git show origin/master:…` at 4091d6f8.

Scope: builder r5's non-OK rows (WRONG 6.9; MISSING 2.10, 2.11, 6.8, 6.10, 6.11; WEAKENED 4.17;
CHOSEN 5.3; NIT 1.22, 5.2, 5.4, 6.12, 6.13; OPEN 6.7 and r4 2.10; INFO 4.18) and §9's MD46.
Following the option texts literally (advice lens) found six more defects; each is placed in
the point or row whose text it touches (marked **new**). One side finding (TX13) is outside
the builder rows; the panel should grade it.

## Summary for the owner

| ID | The question, in plain words | Options | Rec | Closes | Later stage alone? |
|---|---|---|---|---|---|
| **MD46** | A root grows a fresh letter on a later card. How does `create` know to check that seat against the root? | (a) the GUI compares; (b) the holder adds the letter to the root's `--root-letters` value; (c) nothing; (d) **new**: in the own-root form, every new seat of a creator, heir or gift role is expected of the root, unless its seed is in `--seeds` or a `--grown` value names it | **(d)** | MD46, 5.2 | no: it is the own-root form's check, and moves only with that form |
| **MD47** (conflict in (b)) | A later card replaces a seat that the copied grown-from line names. Refuse the copied value, or drop it? | (a) refuse, and teach holders to edit the line (and `--grown none` when nothing is left); (b) drop it and say so: holders always copy the line whole | **(b)** | 6.8; **new**: AT47's part 1c can print a value the successor refuses | no: G30 and every later-card command need one rule |
| **MD48** | One person is both an heir and a gift recipient. Which kit does `--heir-card <name>=…` set? | (a) both: one card mode per person; (b) one per kit, `<name>:<role>=…`; (c) gift kits are always sealed (conflict) | **(a)** | 5.3 | yes: it moves with `gift` or with MD45's several roles |
| **MD49** (conflict in (b)) | `--no-plate` is lost on later cards: the H1 heir's next kit lists a plate that does not exist. | (a) the later-card line prints the `--no-plate` flags, and `--no-plate` takes a root-made carried seat; (b) drop `--no-plate` from `mr` (conflict) | **(a)** | 6.11 (re-graded journey M4); **new**: a copied `--no-plate` for a root-made seat is refused | yes: it moves with `--no-plate` (H1, Advanced) |

The three conflicts: MD47 (b) amends the MD40 (b) option text of L223 ("a copied value for a
replaced seat is refused"; it matches the I9 text fix of L223, "a value whose letter is on no
seat of the cards given"). MD48 (c) narrows L210's 5.1 (a), whose `gift` kit is "as heir".
MD49 (b) reverses Q15 (L148). The recommended options change no ruling except MD47 (b).

Grades (RULES likelihood test): MD46's gap I (an unmet guarantee: a new grown seat taken
unchecked, silently); MD47's 6.8 alone M (fails closed; needs a successor replacing a grown
child, and that child the set's only seat-seed child), its AT47 case I (a printed command can
fail); MD48 is a decision; MD49 I (silent wrong kit; the r5 fold rewrote the line, so journey
M4 is re-graded from M).

## Text fixes (no owner choice)

"Stage" says whether the row could move to a later stage without changing the others.

| Row | Closes | Where | Old text | New text | Stage |
|---|---|---|---|---|---|
| TX1 | 1.22 (N) | note L362 | "(`mr create --help` line 103)" | "(`mr create --help` line 104)" (line 103 is the option header; run today) | yes, with §2.2 |
| TX2 | 2.10 (M), r4 2.10 OPEN | §2.2 site table, after L366; §8.6 two new rows; `sites.py` one pattern per line | spec L16447: "the role is `creator`, `heir`, `cosigner` (or `co-signer`) or `helper`"; L16450-16451: "Also refused: … `hot` without `--hot-child`, two roles with one name, and two creators"; L27577-27578: "`--role` is mandatory, one per participant (§5c, kits by role, §9 Q26), with letters for every role but helper" | L16447: "the role is `creator`, `heir`, `cosigner` (or `co-signer`), `executor`, `gift` or `helper`"; L16450-16451: "Also refused: … `hot` without `--hot-child`, `gift:` and `executor:` with no letters (as `creator:` is; an executor without letters is written `executor`), two `--role` values with one name and one role token (a name takes one value per token, W-14 MD45 (a)), and two creators"; L27577-27578: "`--role` is mandatory, one per participant and role (§5c, kits by role, §9 Q26; W-14 MD45 (a)), with letters for every role but helper and an executor without letters" | yes, with §2.2 |
| TX3 | 2.11 (M) | §2.2 help row L362 and manual row L370; §8.9 L2637-2638 | §2.2 gives one "Today" and one "New" help text for `create.rs:216-217`, `upgrade.rs:159-160` and `request.rs:133-134`; §8.9 names manual L2786 and L3230 only | §2.2: `upgrade.rs:159-161` today ends "one per participant (a shared letter's seeds as `<letter>#<fingerprint>`)" and keeps that tail after the new text. §8.9 adds: manual `45-mr.md:2818` (create's `--role` row) and `:4241` (upgrade's, with its tail) take §2.2's new help; `:2826` and `:4249` (`--horizon`, "(11 … 31; 10 is the default, …)") read "(11 … 63; …)" | yes, with §2.2 and §6.4 |
| TX4 | 6.9 (I); **new**: part 4a seats; AT47's `none` guess | spec §5d *The successor command* L21603-21649, part 1b L22404-22408, AT18 line 4 L22735-22738; note §2.4 L415-416, §4.9 L1728-1731, §8.2 L2409-2411, §8.11 L2685; §8.6 new row "§5d *The successor command* \| L21603-21649" | parts 1-7 have no `--grown`; AT47 alone gains part 1c (note L1728-1731); §8.11 L2685: "unchanged: \"the run given `--root-letters`\" is any value; part 1b echoes the values"; note L415-416: "a seat of a first card, a seat an addendum adds, or a seat a successor replaces"; §8.2: "the successor command's part 1b (`:1475-1508`) echoes the values" | (i) Part **1c** (W-14), after part 1b, in every composed successor command: per MD47's ruling, (b): " `--grown <L>=<P>`" for each `--grown` value of the run, as given, ascending by <L>, or " `--grown none`" when the run was given `--grown none`; (a): only values whose <L> is on a seat of the live chain not in <R>, else " `--grown none`". A `mr lost-or-stolen` run given no `--grown` prints " `--grown GROWN_FROM`", and the text after the command adds "GROWN_FROM the flags of the line \"grown-from: …\" in the kit notes of this set's newest card, as printed" (today's part 1c prints `--grown none` then, asserting what the run was never told). (ii) Part 1b adds, when the run was given `--root -` without `--root-first-card` (the own-root form: an addendum run, so AT18 only), " `--root -`" after its values. (iii) "What \"…\" stands for" adds, before "Never a `--replace`": "for each seat part 4a adds that a `--grown` value names, its parent seed in `--seeds` (G28)". (iv) AT18 line 4: "part 1b when the run was given `--root-letters`, part 4a" → "part 1b when the run was given `--root-letters`, part 1c, part 4a". (v) note L415-416: "a seat of a first card, a seat an addendum adds, a seat a successor adds (AT18's part 4a), or a seat a successor replaces" (an AT18 addendum ends at step 7, before any grown seat is checked, so a part 4a seat taken as carried would be G2's "not checked again" while nothing ever checked it; and without ` --root -` a seat the root grew would be minted as an ordinary seed, outside the root's closure). (vi) §4.9 L1728-1731: "The command prints part 1c (§5d, as W-14 amends it)". (vii) §8.11 L2685: "part 1b echoes the values, with ` --root -` in the own-root form; line 4 prints part 1c (G30)". (viii) §8.2: "`ChainCmdHead` (`:1459-1504`) gains the run's `--grown` values and its own-root flag: part 1b echoes the values (and ` --root -`), part 1c the `--grown` flags; both `successor_command` callers get them (AT18 `:1697`, AT47 `:2195`)" | no: G30 refuses every printed successor without it |
| TX5 | 6.10 (M) | §8.8, a row after L2621; §8.9 | none | §8.8: \| later-card `create` runs that G30 now refuses: test `.rs` files / their lines / TRACE rows (upper bounds) \| `grep -rlE -e '--addendum-to\|--supersedes' crates/*/tests --include='*.rs' \| wc -l; grep -rhE -e '--addendum-to\|--supersedes' crates/*/tests --include='*.rs' \| wc -l; grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cE -e '--addendum-to\|--supersedes'` \| 20 / 165 / 80 \| every `create` run with `--addendum-to` or `--supersedes` gains `--grown none` (or its set's values); TRACE rows that quote a whole later-card command are re-quoted; new rows: G30 and its `none` form \|. Run here: `20/165/80`. §8.9 adds "the 13 lines naming a later-card command (`git show origin/master:docs/manual/src/40-cli-reference/45-mr.md \| grep -cE -e 'create --(supersedes\|addendum-to)'` = 13) take `--grown`". `counts.py` re-run after | no, with G30 |
| TX6 | 5.4 (M); **new**: the first-steps page | note §2.4 L459, §2.6 L539, §4.9 L1676-1677, L1733-1735 | "`--grown none` (taken alone)"; page: "its `--grown` flags, as printed, from the notes of every card of this set you hold (each value once)" | `none` with another value is a usage refusal (exit 2, before any prompt), on `create` and `mr lost-or-stolen` alike: "`--grown none` names no seed: give it alone" (the form of `--root-letters none`'s, L1511). Page: "(each value once; give `--grown none` only when no card's line names a seed)": an older card's line with values and a newer one with `none` otherwise give both | no, with `--grown` |
| TX7 | 6.12 (M), 6.7 OPEN | note §4.4 L1015 (New cell), §8.6 L2510 | "; a root whose notes say it has grown no letter yet has no children to grow: skip it" | "; a root that step 1 plans no letter for (made with `mr root --letters none` at step 2) has no children to grow yet: skip it". At step 3 no notes exist; step 1's plan does (`mr procedure the-first-sitting`, run today: step 1 "Settle the seat map", step 2 `mr root --letters LETTERS`) | yes, with MD35 (b)'s no-letter roots |
| TX8 | 6.13 (I: silent narrowing of `T_c`, the I3 class; builder marked N) | note §4.9 L1676-1680; §8.8 new-row estimate | "the same grammar as `create --grown` (§2.4 step 3; `none` is taken alone …)" | adds: "G32's four refusals apply (usage, exit 2), the first reading \"`--grown <L>=<P>`: no seat of the cards given has letter <L>: give the `--grown` flags of the grown-from line in your kit notes, as printed\", and so does <P> on no seat of the cards given: \"`--grown <L>=<P>`: no seat of the cards given has letter <P>: …\" (the same tail)". The first form is the r1 memo's I9 text ("no seat of the cards given"). New-row estimate +2 | yes: it adds refusals only |
| TX9 | 4.17 (I) | note §7.2 row 7 L2254 | "`--grown` (one per carried seat grown from a seat seed, or `none`, §2.4)" | "`--grown` (one per seat grown from a seat seed, carried or new; a new seat's value cross-checks its parent in `seeds`, G3, builder r2 5.2 (a), L210; or `none` when the set has none, §2.4)". S5m's "every public flag of §7.2 row 7" then carries them | yes, GUI only |
| TX10 | 5.2 (N) | note L395, L474-477, L845-847 (and L840-842, L988 that point to it), L1305, L2266 | "§4.5 and MD46"; "…; how such a seat is made expected is MD46 (§9), and the own-root value lists this run's new letters (per MD46, pending)"; L1305 "the root's value listing this run's new letters so they are expected (per MD46, pending)"; L2266 "MD46" | Under MD46 (d): L395 "§4.5, MD46 (d)"; L474-477: "On a later card in the own-root form, a new seat of a creator, heir or gift role is expected of the roots given (§4.5, MD46 (d))."; L1305: "each new seat of a creator, heir or gift role expected of the roots given (§4.5, MD46 (d))"; L845-847's "(the own-root form's T20c/T20r with `--root -`, …)" → "(for a seat of a creator, heir or gift role, the own-root form's T20c/T20r with `--root -`; …)"; L2266 "§4.5". Under MD46 (b): the marks at §3.7, L988, G24 (L1411-1416) and ROOTLINES (L1273, L2664-2667), as builder 5.2 lists | with MD46 |
| TX11 | 4.18 (N) | note Bases L35; §0 L153 | "223 lines, read 2026-10-27"; "L181, L182, L208, L209, L211-L215 and L217-L222 are status lines and rule nothing (L222 records the r1 decision memo's commit)"; §0: "\| L217-L222 \| status (L222: the r1 decision memo's commit) \| — \|" | the fold states RF's line count on its own read; "… L211-L215, L218-L222 and L224-L225 are status lines and rule nothing (L221 records the owner's choice of fold r5's author, L222 the r1 memo's commit); L217 is a status line that also records the coordinator's decision on builder r3 row 5.4, told to the owner: a `--shapes` `fixed` line with a value is refused (§5.2 L1788, §6.6 L2115)"; §0: "\| L217 \| the coordinator's decision on builder r3 row 5.4: a `fixed` line with a value is refused (told to the owner) \| §5.2, §6.6 \|" and "\| L218-L222, L224, L225 \| status \| — \|". If the owner wants it as a ruling, his ruling on this memo can say so | n/a |
| TX12 | owner-ruled `O<n>` rename | note L1674, L2337 | "Cards record no seed's parent (O29)"; "(D3, O29, Q17, D1/D6, MD6 (a))" | **Rename nothing**: no `O<n>` in the note is W-14's own (table below; RF has none but O26 at L205, which is fold J's). The O29 at L1674 is fold J's O29 (spec L22248-22249: "No card records which letters a root made (design note O29)"), widened by the note to every seed's parent, which is D3 (L84: "no parent letter on the card"). New: "Cards record no seed's parent (D3, L84; fold J's O29 for a root's letters)" and "(D3, fold J's O29, Q17, D1/D6, MD6 (a))" | n/a |
| TX13 | side finding (not a builder row) | note §7.3 S5m L2266 | "`seeds` (each seat-seed parent)" | "`seeds` (each seat-seed parent, and every seed made at this sitting, S2)". Why: §4.5's creator clause (L1093-1097) expects of the roots a letter a `creator` role lists that no `--seeds` seed has. A Guided creator's independent co-required seat (MD44 (a), §2.3 L376) is in no `seeds` on an S5m mint, so T20c/T20r would refuse it, whenever a Guided shape gives the creator two seats in one quorum. MD46 (d) needs the same clause. Grade for the panel (fails closed; likely I if a Guided shape does this) | no, with S5m |

### Every `O<n>` in the note (TX12)

`grep -noP '(?<![A-Za-z0-9_])O[0-9]+[a-z]?(?![A-Za-z0-9_])'` over the note: 22 hits on 21 lines (O22 7, O26 10, O29 4, O31 1).

| Id | Note lines | Whose | Meaning there |
|---|---|---|---|
| O22 | 1148, 1284, 1302, 1447, 1450, 1671, 1722 | fold J's (spec L22203, L22213) | a new root joins only on a successor replacing every root-made seat |
| O26 | 37, 146 (quoting RF L205, which cites fold J's), 392, 1290, 1448, 1665, 1669, 1725, 2532, 2535 | fold J's (spec L23072) | seeds after a theft are new entropy |
| O29 | 1674, 2337, 2689 (twice: spec L23183's "(O29 = A)" and its new text) | fold J's (DESIGN_fold_J.md L1890, "how `mr lost-or-stolen root` learns the root's letters", ruled A) | typed letters, no wire field |
| O31 | 1477 | fold J's (spec L22295) | typed `--root-letters` cannot be checked |

---

## Group A: root children on later cards

### MD46: a root's fresh letter on a later card (§9; closes MD46 and 5.2)

**Root cause.** MD40 (b) (L223) promises that the run that seats a new grown seed checks it
(note L393-395). For a root's child the check is T20c/T20r, which runs only on an expected
child seat (§4.5 L1091-1100): a letter the plate names, or the creator clause. On a later
card in the own-root form the plate cannot name a fresh letter, and an heir's or a gift's
letter is in no creator clause. So a child exported with a passphrase is minted as an
independent seed, silently: an unmet guarantee (grade I).

**(a) The GUI compares** (§9's text). S5m compares `create`'s G1 lines with its plan and
refuses to engrave a planned root child that was not found, with the remedy "export seat
@<i>'s key again from the child's words with no passphrase". CLI holders read the G1 lines.
Touches §7.3 S5m and GUI spec §4.6; no `mr` change. Adds GUI mechanism. The CLI case stays
unchecked, so note L393-395 and L470-477 must say the guarantee is the GUI's only.

**(b) The holder lists the fresh letter in the root's value** (§9's text, corrected). As
written it fails as printed. A "listed letter matches" only on a seat of the live chain
(note L1430-1433), so `--root-letters B,D,K` with K new meets G21's first form (L1451-1458)
on every run (b) is for. A root that has grown no letter would need `--root-letters K`, since
`none` with a letter is refused (L1510-1512), and then G27 refuses it (L1444-1450: "no letter
of it is on a seat of the live chain"). The fold would write:
- AT87c (spec L22273-22291, §8.11 L2677) excepts, in the own-root form, a letter on a seat
  new on this card.
- The own-root check (which root, G21, G22, G27) reads only the value's letters on the live
  chain. A value all of whose letters are new on this card counts as `none` there (the
  `none` warning, L1463-1469).
- T20c/T20r check each new-card letter of root <n>'s value as an expected child of root <n>.
- G24 (L1411-1416), ROOTLINES (L1273, L2664-2667) and the pages "Adding a person" and
  "Replacing a seat" (L1265-1279) add "and, in the value of the root you give, the letters
  this run grows from it". The value is then no longer "as printed".
- The GUI passes them from its plan.

Advice lens: a CLI holder who copies the line "as printed", as G24 tells them to, leaves K
out, and K is again unchecked. Adds mechanism at six sites.

**(c) Nothing** (§9's text). Narrow MD40 (b)'s claim at L393-395 and L470-477 to "except a
root's child at a later card's fresh letter, found only when its key matches". The kit claims
no regrow route it did not check, but a plate engraved from S4's words may not restore a seat
whose key was exported with a passphrase, until a seed rehearsal finds it. Removes nothing
and states a weaker guarantee.

**(d) The role decides (new; recommended).** In the own-root form, a new seat that a
creator, heir or gift role lists is expected of the roots given, unless `--seeds` holds its
seed or a `--grown` value names it. Co-signers and executors are independent by default
(D4 L85, CHOSEN-3 L206). If one of them is grown from the root, G1 finds it and G5 or G6 fires.
- §4.5, after L1098's "(the two-roots warning below).", insert: "**On a later card in the
  own-root form** (MD46 (d)), a seat new on this card is also expected of the roots given,
  together, when a `creator`, `heir` or `gift` role lists its letter, no `--seeds` seed has
  that letter, and no `--grown` value names it. T20c/T20r refuse it only when no given root's
  child matches it, the text naming the lowest root given. A co-signer's or an executor's
  new seat is never expected: both are independent by default (D4, CHOSEN-3), and a root
  child there is found (G1) and meets G5 or G6."
- Spec T20c and T20r (L26775-26834; §8.6's row L26775-27013) add, in the own-root form,
  before <the root-refusal tail>: "If a seat's seed is an ordinary seed, not grown from a
  root: give its words in `--seeds` (its key stays in `--keys`), or add its seat on an
  addendum made without `--root -`".
- §5c *Which seats are root children* (spec L15093-15112, §8.6 L2504) reads §4.5's set, so
  it takes (d) with no new text.
- S5m passes every seed made at this sitting in `seeds` (TX13).
- TX10 replaces the "(per MD46, pending)" marks. §9's MD46 moves to §0's ruled table.

Mechanism: one clause and one sentence. Removed: §9's AT87c exception and every change to
`--root-letters`. ROOTLINES and G24 stay "as printed". `--root-letters` keeps fold J's
meaning: the letters a root has grown on cards.

Commands and advice lens. Nothing new is printed but the remedy sentence. Both of its routes
run today. `--seeds` with words and `--keys` is every `mrc.sh` run (exit 0, builder r5 rows
1.6 and 1.10). An addendum without `--root -` is master's form. A wrong plate or passphrase
on a `none` root's first growth is now caught at the mint (T20r), unless both runs used the
same wrong plate, which MD38 item 3 (ii) already accepts. The AT18 room successor of TX4
carries `--root -`, so its part 4a seats are checked the same way.

Cost (likelihood test: Minor). A false refusal needs a run given the root that also adds a
creator, heir or gift seat whose ordinary seed is given by key only. It fails closed and
names the seat, and no printed command fails. In the GUI, Guided heirs and gifts are root
children (R6, D4), and S5m has every seed made at the sitting. An Advanced seed made
elsewhere on such a card is refused, and screen 5 can say so before the sitting.

**Recommendation: (d).** It checks CLI and GUI alike with no typed input. It keeps "copy as
printed" true. (b) as written refuses its own runs, and corrected it adds six sites and still
misses a holder who copies as printed.

---

## Group B: typed records copied to later cards

### MD47: a copied `--grown` value for a seat this card replaces (closes 6.8; new AT47 case)

**Root cause.** The r5 fold wrote G32's first form as "no seat of the **new card** has letter
<L>: leave out the value of a seat this card replaces or drops" (L438-440). The r1 memo's I9
text, which L223 accepted, read "no seat of the **cards given**". So the holder must edit a
line that every other text says to copy "as printed". 6.8 is where the edit leaves nothing:
G30 offers `--grown none` only "when that line says no seed of this set is grown" (L539).

**New, from the same root.** AT47's part 1c (L1728-1731) prints a value "whose letter <L> the
successor keeps (not in <R>)". The first-steps page (L1733-1735) has the holder give values
"from the notes of every card of this set you hold", so a value can name a letter that an
earlier successor replaced (a retired card only). Read literally, it is "not in <R>" and is
printed, and the successor's G32 refuses it (exit 2): a printed command that fails (grade I).

**(a) Refuse, and teach the edit.**
- G30 (L539) adds ", or when every value it gives is for a seat this run replaces or drops".
- G32's first form (L439-440) adds "(`--grown none` when no value is left)".
- "Replacing a seat" (L1274-1277) adds "; if no value is left, give `--grown none`".
- Part 1c (TX4 (i), option (a) text) prints only values whose <L> is on a live seat not in
  <R>, else ` --grown none`.

Fails closed; adds a holder edit and a composer filter.

**(b) Drop it and say so (RULING-CONFLICT: L223's MD40 (b) option text, "a copied value for
a replaced seat is refused"; recommended).**
- G32's first form (L438-440) reads: <L> on no seat of the new card and of no card given:
  "`--grown <L>=<P>`: no seat of the cards given or of the new card has letter <L>: give the
  `--grown` flags of the grown-from line of this set's newest card, as printed". That is the
  I9 form; a typo is still refused.
- A new rule follows it: "<L> on a seat of a card given and on no seat of the new card (its
  seat is replaced or dropped here): the value is dropped. G4, G19, G26, G28, G29 and G3 do
  not read it, and G31 prints it."
- G31 (L540): "grown-from given: <flags | none>;" → "grown-from given: <flags | none>[, of
  which dropped (their seats replaced or dropped on this card): <flags>];".
- "Replacing a seat" (L1274-1277): "leave out the `--grown` value of a seat you replace: its
  letter is on no seat of the new card (`create` refuses it, G32); give the new seed's value
  only when this run is given its parent (G28)" → "give the grown-from line's `--grown` flags
  whole, as printed: `create` drops the value of a seat you replace, and says so; add a
  value for the new seed only when it is grown and this run is given its parent (G28)".
- Part 1c echoes the run's values (TX4 (i), option (b) text).

Why the conflict is safe. Under MD42 (c) a replaced seat's new seed takes a fresh letter
(AT15), so a dropped value names no seat of the new card. I5's wrong-data case stays closed
without the refusal.

**Advice lens.**
- 6.8's holder (G29's remedy, `--replace @<j>`, on a set whose only seat-seed child is that
  seat) copies `--grown K=D` whole. K is on the predecessor, which is given, and on no seat of
  the new card, so the value is dropped and printed back. G30 is met.
- AT47's retired-letter case: the lost-or-stolen run gave that card (TX8 refuses a letter on
  no card given), and part 1c's command gives the same cards (<chain flags>). So the value is
  dropped, and the command runs as printed.
- Under (a), the same holder must edit the line, and AT47 depends on its filter.

**Recommendation: (b).** "Copy the line whole" becomes true everywhere. The holder edit, the
`none`-when-empty rule and the composer's filter go.

### MD49: `--no-plate` on later cards (closes 6.11 = journey M4, re-graded I)

**Root cause.** The later-card line (L1172-1191) and G30/G31 carry `--root-letters` and
`--grown` only. An addendum must re-list every carried heir (`kits.rs:2415-2422`,
`SeatUnlisted`). So the H1 heir's next kit lists an ms1 plate that does not exist and drops
G15, and nothing tells the holder to repeat `--no-plate`. **New:** a holder who does repeat
it, for a root-made H1 seed on a later card not given the root, is refused. §4.7 (L1233-1236)
accepts only a letter "found, or carried by `--grown`", and a root-made carried seat is in
`--root-letters`. The silently wrong kit makes this I.

**(a) The line carries it (recommended).**
- Later-card line (L1177-1179): "give `create` on every later card of this set, and `mr
  lost-or-stolen` on this set, these flags as printed: `<root values> <grown values>`" → "give
  `create` on every later card of this set these flags as printed: `<root values> <grown
  values><no-plate values>`, and `mr lost-or-stolen` on this set the `--root-letters` and
  `--grown` flags among them". <no-plate values> is " `--no-plate <L>`" per letter whose
  kits on this card hold no plate of it (this run's `--no-plate`), ascending, or nothing.
- §4.7's refusal (L1233-1236): "(found, or carried from an earlier card by `--grown`)" →
  "(found, carried by `--grown`, or root-made: on a later card, in a `--root-letters` value)".
  Its text: "seed <L> is not grown from a parent this run knows (found, carried by
  `--grown`, or root-made by `--root-letters`): a seed with no parent needs its own plate".
- G15 for a root-made carried seat: "only plate <P> (held by <holder>)" reads "only root
  <n>'s plate (held by the creator)", <n> by its value (the bare list's root 1).
- G31 (L540) adds "no-plate given: <letters | none>; " after the grown-from clause.
- The composer's "What \"…\" stands for" (spec L21629-21649) adds: "the `--no-plate` flags of
  the line \"later cards …\" in the kit notes of this set's newest card, as printed, but for
  a letter whose seat is in <R>".
- ROOTLINES at L1272-1273 ("its `--root-letters` values and its `--grown` flags (or `--grown
  none`)") adds "and its `--no-plate` flags".
- §8.8 new-row estimate +1. FOLLOWUPS: journey M4 leaves the deferred list as folded.

Advice lens. `lost-or-stolen` takes no `--no-plate`, and its carriers read plates from
`ms1@` items (spec L23376-23393), hence "among them". The GUI already writes `--no-plate`
from its plan on every card (§7.2 row 7).

**(b) Drop `--no-plate` from `mr` (RULING-CONFLICT: Q15, L148).** H1 becomes a GUI backup
strategy only. Removes the flag, G15, the refusal and the carry. But `mr`'s kit would list an
ms1 plate of L for every H1 heir, on every card: the wrong kit 6.11 reports, made permanent.

**Recommendation: (a).** It reuses the line the holder already copies, and it fixes the
root-made refusal that (a)'s own instruction would otherwise hit.

---

## Group C: one person, several roles

### MD48: `--heir-card` for a name with both an `heir` and a `gift` role (closes 5.3)

**Root cause.** `--heir-card <name>=sealed|executor:<helper>|open` is keyed by name (spec
§5c *Heir card modes*, L15871-15884). `heir_card_modes` (`kits.rs:383-456`) accepts only a
name with an `heir` role. MD45 (a) (L223) gives one kit per (name, role), and a `gift` kit is
"as heir" (§2.2 L325). So nothing says which of bob's kits `--heir-card bob=open` sets, or
whether a gift-only name may take a mode. Today:

```
$ bash design/w14-tools/mrc.sh '<the §2.2 template>' --delta-blocks 52560 --heir-card alice=open
mr: `--heir-card` value 1: names no heir role (heir roles: bob)
(exit 1)
```

**(a) One mode per person (recommended).**
- §2.2, before L342's "`--heir-card <heir>=executor:<name>` takes a NAME …", add:
  "`--heir-card <name>=<mode>` sets one card mode per name, for every kit of that name whose
  role is `heir` or `gift`. A gift kit has a card mode as an heir kit does, `sealed` by
  default. The flag takes a name with an `heir` or a `gift` role, else \"`--heir-card` value
  <n>: names no heir or gift role (heir or gift roles: <names>)\" (exit 1; today `kits.rs:426`)."
- Sites: `kits.rs:383-456` (the role test reads `Heir` or `Gift`; `role_names` prints "heir
  or gift roles"); the help at `create.rs:220`, `upgrade.rs:164`, `request.rs:136`, "An heir
  role's card mode: …" → "An heir or gift role's card mode, one per name: …"; spec §5c *Heir
  card modes* ("so each heir role has a **card mode**" → "so each heir and gift role has a
  **card mode**, one per name"); the sealed bag label's "for heir <name>" names the kit's
  role ("for gift recipient <name>" on a gift kit).
- Reach for the fold to enumerate: 53 spec lines from L10329 name `--heir-card` or "card
  mode"; 17 `src` lines; 10 TRACE rows; 8 manual lines (§8.9). New-row estimate +2.

Why: a mode keeps the card from the person who holds the kit. If one of a person's kits holds
it openly, they see the whole set, so a sealed bag in their other kit protects nothing.

**(b) One mode per kit.** `--heir-card <name>:<role>=<mode>` **(proposed)**, required for a
name with both roles; the bare form stays for a name with one. Adds grammar and a refusal:
"`--heir-card` value <n>: <name> has an heir and a gift role: write `<name>:heir=<mode>` or
`<name>:gift=<mode>`". Today the form is refused, `mrc.sh … --heir-card bob:gift=open` →
"mr: `--heir-card` value 1: names no heir role (heir roles: bob)", exit 1.

**(c) Gift kits are always sealed (RULING-CONFLICT: narrows L210's 5.1 (a), whose gift kit is
"as heir").** `--heir-card` keeps heir roles only. Removes the question, but a giver cannot
hand a teen an open gift card.

**Recommendation: (a).** No new grammar. The mode follows the person it protects against.

---

## Placement of every item

| Builder r5 row (verdict) | Closed by |
|---|---|
| 6.9 (WRONG) | TX4 (part 1c's content per MD47) |
| 2.10 (MISSING), r4 2.10 (OPEN) | TX2, TX3 |
| 2.11 (MISSING) | TX3 |
| 6.8 (MISSING) | MD47 |
| 6.10 (MISSING) | TX5 |
| 6.11 (MISSING) | MD49 |
| 4.17 (WEAKENED) | TX9 |
| 5.3 (CHOSEN) | MD48 |
| 1.22 (NIT) | TX1 |
| 5.2 (NIT) | TX10, with MD46 |
| 5.4 (NIT) | TX6 |
| 6.12 (NIT), 6.7 (OPEN, r1 and r4 closure) | TX7 |
| 6.13 (NIT) | TX8 |
| 4.18 (INFO) | TX11 |
| §9 MD46 | MD46 (TX10 for its marks) |
| Owner-ruled `O<n>` rename | TX12 |
| **New** while following option texts | part 4a seats and the own-root room successor (TX4 (ii), (iii), (v)); AT47's `none` guess (TX4 (i)); AT47's retired-letter value (MD47); the first-steps page's `none` beside values (TX6); `upgrade`'s `--role` help tail (TX3); `--no-plate` refused for a root-made carried seat (MD49); §9's MD46 (b) refused by G21/G27 as written (MD46) |
| Side finding | TX13 (S5m `seeds` and the creator clause) |

Unplaced: none. Not covered: design merit beyond these rows; the other deferred minors'
re-grade (the panel's); whether any Guided preset gives the creator two seats in one quorum
(TX13's condition); `counts.py` and `sites.py` after the fold (the fold re-runs them).
