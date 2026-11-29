# Fold J r6 consensus round C: errata (the Fable side answers the ratification)

Branch `spec/fold-j`, head `faf205af`. Inputs: `fold-j-r6-consensus-c-text.md`
(= C, the consensus text) and `fold-j-r6-consensus-c-ratify.md` (= R, the
Opus ratification). `DESIGN_fold_J.md` is unchanged since `0d6e66fd`, so R's
line numbers hold. No tracked file is edited.

**Verdict: ACCEPT 6, OBJECT 0** (OBJ-1, G1, G2, G3, G4, G5). **DISPUTED: 0.**
Nothing goes to the owner beyond C §7's two confirmations. The fold author
applies C §5 plus the errata in §2 below, with no choices.

**Machine checks run** (at head, read-only): every find-string in §2
matches C exactly once after whitespace normalisation (a line break counts
as one space; 11 of 11). `<list>` in `DESIGN_fold_J.md`: AT17 (1602, the
used letters), AT41 (1626, "replacing seats <list>"), AT11, AT12, AT20,
AT37, AT43, AT46, and §7.2's generic rule at 1541 ("a `<list>` is joined
with ", ""); none defines it for another row. §7.2 lines: (d)'s find at
1551, (a)'s at 1552-1553, (c)'s at 1573.

## 1. Each item answered

**OBJ-1 (global `<list>`): ACCEPT.** R's cells stand: under C §5.3 (a),
AT41's "replacing seats <list>" in R1 would name @0 and @1 and drop @2,
whose child comes from the stolen root's child (TK for an AT48 runner), and
AT17's "have used <list>" in X5 would name the root line's seats, which do
not exist when the step runs short (CH). The §2.1 meaning is needed only
inside AT47's root line, where C already scopes it ("Here <list> and <map>
are §2.1's"). Final wording of (a): O-B's, that is C's sentence without
"and `<list>`" (E1). Two companions, so the local scope is literal: C §4
item 8's narrative drops `<list>` too (E2), and AT47's "Here" clause is
pinned to the root line (E3), because AT47's cell also hands off to AT17,
whose own `<list>` must not read as the root line's.

**G1 (empty <list> in the root line): ACCEPT.** The cell is C's own N7r
with C dropped from `--root-letters`: card N (root made C at @1; B the
seatless hot parent), `root --root-letters B`. §4.5 puts @2 in the thief's
keys, so <R> = {@2}, H-N; (i) holds, (ii) holds vacuously, (iii) holds
(A was skipped), and the root line prints "seats  … letters  …
`--seat-map A,C,hot`", unrunnable as printed. With "and <list> is not
empty" in (ii), the root line does not print, the Letters bullet's
"conditions (i) and (ii)" no longer skips A for that run, and the ordinary
command prints alone (<P'> = D, A being used on card N). No other cell
changes: wherever (ii) held non-vacuously, <list> is non-empty. (E4.)

**G2 (AT17's <what> under H-S): ACCEPT.** Under H-S, <P'> is the letter
seat @<p> took, so "<P'> got none" is already "seat @<p>" in <what>; the
extra phrase would print twice for one letter, against C's own X5 cell.
Final wording: "when the hot clause is H-N and <P'> got none". (E5.)

**G3 (joiner between hot flags and source line): ACCEPT.** AT81's printed
text today is "give `--hot-child <P>:<len>`, with seed <P> …", so the
joiner is ", ". The rule is bound to the shape AT80's four forms and AT81
share (a clause's hot flags followed directly by its source line) and does
not touch AT83, AT18 or AT47, whose own text already sits between the two
(", <P'> the new seed's letter, "; "give `--hot-child <P>:<len>`, ";
"the stolen child's, "). (E6.) One precision beside it: H-R's source line
reads "in `--seeds`, or with that child's", and AT81 today reads "in
`--seeds` or with that child's"; C's "The printed text is unchanged" is
true but for that comma, and says so (E7).

**G4 (AT21 separator): ACCEPT.** AT47 joins the same source line with
"; "; AT21 does the same. Final wording: "H-S's new-root source line
follows after "; "". Printed, cell M3: "…filled by the new root's child
at D; seed C is the new root's child: `create` derives it; give no seed
and no records for it". (E8.)

**G5 (line citations): ACCEPT.** (a) 1552-1553, (c) 1573, (d) 1551, as R
measured and I re-measured at head. Informational, since every find-string
is unique; corrected in §5.3 so the fold author's first grep lands (E9,
E10, E11). C's preamble "Anchors" line (1549-1550, 1570-1574) is narrative
and is left as it is.

R's observation (the B1 fallback counting H-N's <P'>) names no failing
cell and is left alone: the ordinary command is correct there.

## 2. ERRATA against `fold-j-r6-consensus-c-text.md`

Apply C §5 with these replacements. Find-strings are quoted exactly; a
line break in C equals one space. Each matches once.

**E1 (OBJ-1), §5.3 (a).**
Find: `` `<map>`, `<L+>`, `<s>` and `<list>` are §2.1's ("The successor command"). ``
Replace: `` `<map>`, `<L+>` and `<s>` are §2.1's ("The successor command"). ``

**E2 (OBJ-1), §4 item 8 (narrative, kept consistent).**
Find: `` `<map>`, `<L+>`, `<s>`, `<list>` are §2.1's; ``
Replace: `` `<map>`, `<L+>`, `<s>` are §2.1's (`<list>` is AT47's, in its root line only); ``

**E3 (OBJ-1), §5.2 AT47.**
Find: `Here <list> and <map> are §2.1's, and <letters> is`
Replace: `In the root line, <list> and <map> are §2.1's (AT17's <list> is AT17's own), and <letters> is`

**E4 (G1), §5.1 "The root line".**
Find: `` (ii) <R> holds every seat whose letter `--root-letters` names (§3.3: a new root backs every root-made seat or none); and (iii) ``
Replace: `` (ii) <R> holds every seat whose letter `--root-letters` names (§3.3: a new root backs every root-made seat or none) and <list> is not empty; and (iii) ``

**E5 (G2), §5.1 "Letters".**
Find: `"the hot seat's new parent seed" when <P'> got none;`
Replace: `"the hot seat's new parent seed" when the hot clause is H-N and <P'> got none;`

**E6 (G3), §5.1 "The command", part 5.**
Find: `` H-R prints its hot flags alone. A `create` refusal cites a clause's hot flags. ``
Replace: `` H-R prints its hot flags alone. A `create` refusal cites a clause's hot flags; where a row prints a clause's hot flags and then its source line with nothing of its own between them (AT80, AT81), ", " joins them. ``

**E7 (G3), §5.2 AT81.**
Find: `The rest of the row stays. The printed text is unchanged.`
Replace: `` The rest of the row stays. The printed text is unchanged but for the comma H-R's source line puts after `--seeds`. ``

**E8 (G4), §5.2 AT21.**
Find: `When @<h> is in <seats>, H-S's new-root source line follows.`
Replace: `When @<h> is in <seats>, H-S's new-root source line follows after "; ".`

**E9 (G5), §5.3 (a).**
Find: `(a) §7.2 conventions (lines 1549-1551).`
Replace: `(a) §7.2 conventions (lines 1552-1553).`

**E10 (G5), §5.3 (c).**
Find: `(c) §7.2 J1 flag list (line 1572).`
Replace: `(c) §7.2 J1 flag list (line 1573).`

**E11 (G5), §5.3 (d).**
Find: `(d) §7.2 conventions (lines 1549-1550).`
Replace: `(d) §7.2 conventions (line 1551).`

## 3. Cells added to C §6 by this round

| # | card, input | <R>, clause, letters | result under C + errata | WC | WB | UR | TK | CH |
|---|---|---|---|---|---|---|---|---|
| G1 | N (root made C), `root --root-letters B` (B mistyped for C) | {@2}; H-N; (ii) fails on <list> = ∅, so A is not skipped: P' = D | `--replace @2 --hot-child D:24 --first-hot-child D` …; H-N lead and source line; no root line. Under C alone: root line with empty <list> and <letters> (UR). | no | no | no | no | no |
| R1 (AT41) | R, `root --root-letters B,C`, runner cannot make the successor (AT48) | {@0, @1, @2} | AT41 "replacing seats @0, @1 and @2" (AT41's own <list>). Under C's (a): "@0, @1" (TK). | no | no | no | no | no |
| X5 (AT17) | S, letters short | AT17 list form | "have used <list>" lists the used letters (AT17's own <list>); under C's (a): CH. | — | — | refusal | — | no |

Totals with C §6 and R §5: WC 0, WB 0, UR 0, TK 0 beside the owner-ruled
V4 residual and the deferred K1', CH 0 beside the owner-confirmed `@<s>`.
