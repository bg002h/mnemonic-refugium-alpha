w14 fold r6 author report: 17 of 17 closed (MD46-MD49, TX1-TX13); 2,751 -> 2,853 lines (+102); 1 choice beyond the rulings; gate green

# W-14 design fold r6: author's report

Author: Fable (xhigh brief `coordinator/briefs/w14-fold-r6.md`). Folded RF L228 into
`design/DESIGN_w14_refugium_roles_seeds.md` (from dbd357a1, 2,751 lines) with the option texts of
`design/agent-reports/w14-r5-decisions.md` (1d58dbe4). Edited only the note and `design/w14-tools/`
(`counts.py`, `sites.py`). Nothing committed. RF read at 229 lines: L228 is the ruling folded; L229
(a later ruling on the W-14 spec PR's form) is recorded in §0's trace as binding the spec PR, not
this note, and is not folded. `mr` built from this branch: `mr 0.1.0-dev (1d58dbe4)`,
`CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-fold-r6-target` (`crates/` equal b79a7883's).
Line numbers below are the note's after the fold.

## Closure table

| Item | Ruled | Where folded (sections; lines) |
|---|---|---|
| MD46 | (d) | §4.5 L1126-1139 (the own-root expected set, T20c/T20r's remedy); §2.4 L502-503 (replaces the MD46 (b) sentence); §4.8 "Its new seats" L1364; §2.3 L412; §3.7 L866-868, L873 (TX10); §7.3 S5m L2359; §0 ruled table L219; §8.6 row L2655; §9 L2846-2852 (emptied) |
| MD47 | (b) | §2.4 step 3 L456-469 (G32's first form, the drop rule); §2.6 G31 L565, G32 L566; §4.8 "Replacing a seat" L1332-1335; §4.9 part 1c L1814-1822; §0 L155 (L223 marked amended), ruled rows L213, L220; §8.3 L2528; §8.6 L2643; §8.11 L2811 |
| MD48 | (a) | §2.2 L341-352 (the rule, the refusal, the role-named labels), run block L360-363, help row L376, manual row L387; §8.2 L2452-2457; §8.3 L2528; §8.6 row L2618 (six spec ranges, each old → new text); §8.8 row L2737 (53 / 16 / 18 / 59); §8.9 L2755-2765; §0 L221 |
| MD49 | (a) | §4.6 later-card line L1217-1221, <no-plate values> L1227-1229; §4.7 L1277-1292 (G15's root form, the refusal's new condition and text); §1 L289; §4.8 ROOTLINES L1329, the composed command's "…" L1731-1733; §2.6 G31 L565; §8.2 L2505-2506; §8.3 L2528; §0 L222 |
| TX1 | help line 104 | §2.2 L375 (run: `mr create --help` line 103 is the header, 104 the text) |
| TX2 | spec role sites | §2.2 table L381-383 (spec L16446-16447, L16448-16451, L27577-27578); §8.6 rows L2619, L2659; `sites.py` three patterns |
| TX3 | help tails, manual | §2.2 L375 (`upgrade.rs:159-161` and its tail), L387; §8.2 L2448; §8.9 L2755-2759 (manual `:2818`, `:4241`, `:2826`, `:4249`) |
| TX4 | part 1c etc. | §4.8 *The composed successor command* L1721-1738 (i-iv), part 1b L1598-1599 (ii); §2.4 L433 (v); §4.9 L1814-1822 (vi); §8.11 L2810 (vii); §8.2 L2511-2515 (viii); §8.6 row L2631; §0 r6 map L249 |
| TX5 | G30's reach | §8.8 row L2736 (20 / 165 / 80, `counts.py`); §8.9 L2759-2761 (13 manual lines) |
| TX6 | `none` beside a value | §2.4 L484-487 (the refusal); §4.9 L1757, page L1826-1827 |
| TX7 | step 3's skip sentence | §4.4 L1042 (run: `mr procedure the-first-sitting` steps 1-2); §8.6 L2622 |
| TX8 | `lost-or-stolen --grown` refusals | §4.9 L1759-1765; §8.8 estimate L2740 (+2) |
| TX9 | GUI `--grown` for new seats | §7.2 row 7 L2347 |
| TX10 | the MD46 marks | L412, L502-503, L866-868, L873, L1364, L2359; `grep -c 'per MD46'` = 1 (the r6 map's row name only) |
| TX11 | RF status lines | Bases L35 (229 lines, my read; L217; L224-L227); §0 L153-L157 |
| TX12 | no `O<n>` rename | §4.9 L1753-1754; §8.1 L2430 (both cite D3, "fold J's O29"); §0 L154 (L226's rename moot) |
| TX13 | S5m `seeds` | §7.3 S5m L2359 (folded in full: MD46 (d)'s memo text requires it, and L228 rules TX1-TX13) |

Also: header L3-L16 (draft r6); Bases L32 (the r6 build); §0 L55 (L44-L229); §0 r6 map L244-267
(replaces the r5 map); §8.6 `sites.py` intro L2560-2562 and block L2584-2588; §8.8 estimate L2740
(131 → 146, the sum machine-checked); §9 L2846-2852.

## Net line change and deletions

Note 2,751 → 2,853 (+102; `git diff --numstat`: 268 insertions, 166 deletions). `counts.py` +8/-1,
`sites.py` +10/-1. Deleted or replaced as dead or superseded: §9's MD46 text (30 lines → 7); the
r5 map (30 rows → the 17-row r6 map; builder r5's closure tables hold the r5 map's content);
every "(per MD46, pending)" mark and §2.4's sentence on how a fresh letter is made expected; G32's
first form "leave out the value of a seat this card replaces" and "Replacing a seat"'s "leave out
the `--grown` value" (MD47 (b)); AT47's old part 1c ("whose letter the successor keeps"; TX4); §0's
"L217-L222 status" row (split per TX11); the header's §9 sentence. Rules are stated once and
pointed to: part 1b/1c/"…" in §4.8 only (§4.9, §8.2, §8.6, §8.11 point there); MD48's rule in §2.2
only (§8.2, §8.6, §8.9 list sites); MD46 (d) in §4.5 only.

## Choices beyond the rulings

1. **A `--no-plate <L>` copied from the later-card line for a seat the successor replaces or
   drops (<L> on no seat of the new card).** MD49 (a) filters <R> out of the composed command's
   "…" but says nothing for the typed path ("Replacing a seat" says to copy the line as printed).
   Neutral text, marked "(fold r6 choice, pending owner)": §4.7 L1288-1292 states what follows as
   written (refused when <L> is in no `--root-letters` value; otherwise accepted and re-printed by
   the later-card line); §4.8 L1334-1335 points to it. Options: (x) drop it and print it back in
   G31's no-plate clause, as MD47 (b) does for a `--grown` value (copy whole stays true everywhere);
   (y) refuse it with a text naming the replaced seat ("leave out the `--no-plate` flag of a seat
   this card replaces"); (z) accept it silently (today's reading for a root-made letter). **Rec
   (x)**: one rule for both copied kinds; (z) leaves a dangling flag on every later card and a
   refusal only for the seat-seed case; (y) adds a holder edit MD47 (b) just removed.

Derived texts, not choices (each a consequence of a ruled text; listed for the review): MD48 (a)'s
"one mode per name" makes "heir <name> already has a card mode" read "<name> already has a card
mode", the executor's note "executor for heir <name>" and the re-mint item "an heir role not named
is sealed" read the kit's role / "heir or gift" (§2.2 L344-351, §8.6 L2618, §8.2 L2456-2457);
TX10's new parenthetical for L845-847 is applied to L840-842 too (§3.7 L866-868), which the memo
names as "the same sentence"; TX11's line accounting is my read (229 lines, L224-L227 status).

Left to the review, not folded: (a) MD46 (d)'s remedy route "add its seat on an addendum made
without `--root -`" is the memo's text verbatim; read as "re-run this addendum without `--root -`"
it would mint the root-grown seats as ordinary (caught on the next own-root card by G22, fails
closed; the kit's "own" meanwhile wrong): one word, "a separate addendum", would close it. (b)
ROOTLINES names two phrases: §4.8 L1329 (the whole line's flags) and §8.11 (the `--root-letters`
values only); pre-existing, left as is. (c) FOLLOWUPS `w14-design-r1-deferred-minors` should
note journey M4 re-graded I and closed by MD49 (a) (memo's instruction); outside this fold's
limits, for the controller.

## Gate

| Command | Exit | Result |
|---|---|---|
| `python3 -I design/w14-tools/counts.py` | 0 | 47 rows, 0 ERR; equal line for line to §8.8's table (checked by script); new rows 20 / 165 / 80 and 53 / 16 / 18 / 59 |
| `python3 -I design/w14-tools/sites.py` | 0 | 242 hit lines, 242 in a §8.6 or §8.11 row, 0 uncovered (r5: 231); block pasted equals output (checked by script); the four new patterns hit L16446, L16451, L27577 and L15882, L15899, L16104, L16210-16211, L27582, L28020, L28023 |
| `python3 -I -m py_compile design/w14-tools/{counts,sites}.py` | 0 | ok |
| §8.8 estimate sum (script over the sentence) | — | 31 groups, 146 = stated |
| `mr create --help \| sed -n '103,104p'` | 0 | 103 the `--role` header, 104 the text (TX1); `--heir-card` text at 106 |
| `mr procedure the-first-sitting` | 0 | step 1 "Settle the seat map", step 2 `mr root --letters LETTERS --from coins\|dice\|pills` (TX7) |
| `bash design/w14-tools/mrc.sh '<§2.2 template>' --delta-blocks 52560 --heir-card alice=open` | 1 | "mr: `--heir-card` value 1: names no heir role (heir roles: bob)" (pasted §2.2 L360-363); `bob:gift=open` the same; `bob=open --heir-card bob=sealed`: "value 2: heir bob already has a card mode", exit 1 |
| `git -C mnemonic-toolkit show origin/master:docs/manual/src/40-cli-reference/45-mr.md \| grep -cE -e 'create --(supersedes\|addendum-to)'` (4091d6f8) | 0 | 13 (TX5); `grep -cE -e '--heir-card\|card mode'` 13; lines 2818, 2826, 4241, 4249 read as §2.2 and §8.9 quote them (TX3) |
| `head -211 RF \| sha256sum`; `wc -l RF` | 0 | 293fe5cd2ad9 (unchanged); 229 |
| `git diff --stat b79a7883 1d58dbe4 -- crates` | 0 | empty: this build's `crates/` equal b79a7883's |
| `grep -c 'per MD46' note`; `grep -c 'L217-L222' note` | — | 1 (the r6 map's row name); 0 |

Cites added this fold and read: `kits.rs:383-456`, `:426`, `:451`, `:1185-1190`, `:1440-1441`,
`:2415-2422`, `:2989`, `:3881`, `:4116-4128`; `create.rs:220`, `upgrade.rs:159-161`, `:164`,
`app/request.rs:136`; `chain_text.rs:1459-1504`, `:1697`, `:2195`; spec L15871-15884, L15896-15902,
L16102-16106, L16204-16215, L16445-16451, L21559-21562, L21603-21649, L22402-22408, L22735-22738,
L26775-26834, L27577-27584, L28019-28025. Advice lens: every new advice text followed in each
case it reaches (MD46's remedy routes both run today; MD47's "copy whole" meets G30 with every
value dropped; MD49's line copied to an addendum, to `lost-or-stolen` and to a successor, the last
being the pending choice; part 1c's GROWN_FROM gloss; TX6's and TX8's refusals): none gives a
wrong card, seat binding or unrunnable command; the one printed command that changes (AT18 line 4)
is **(proposed)** and runs today only in master's form.

## Not covered

Whether the ruled options are right (ruled); `(proposed)` texts beyond following them against
today's code and spec; the GUI; the re-grade of the other deferred minors; the FOLLOWUPS edit
(c); whether any Guided preset gives the creator two seats in one quorum (TX13's condition);
`rootletters.py` (its sites are untouched by r6); the §8.6 "Change" cells' wording (`sites.py`
checks coverage, not text).
