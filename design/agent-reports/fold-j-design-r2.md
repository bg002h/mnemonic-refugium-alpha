# Fold J design note: pre-spec review r2 (scoped to the r1 fold)

Artifact: `design/DESIGN_fold_J.md` at `2bd7899c` (fold `29bb2bba`, FOLLOWUPS
`2bd7899c`; branch `spec/fold-j`, head `36eb221b`). Diff reviewed: `git diff
471e5ad6 2bd7899c`. Inputs: `fold-j-design-r1.md`, `fold-j-design-r1-fold.md`.
Normative: `design/SPEC_refugium_mr1.md` (line numbers at this head). The
build's `mr <verb> --help` was re-read for `address`, `current`, `verify`,
`child` and `create`. Settled rulings (O28 = B, O29 = A, O30 = B, J-A..J-H, no
export gate, AT3 reworded, SPEC:21135 corrected in J1) were not relitigated;
r1 Minors and Nits were not re-raised.

**Counts: 0 Critical / 3 Important / 8 Minor / 2 Nit.**

The one question: the fold closes C1 and I1-I11 and the export ruling as the
owner ruled, and the 13 changed and 6 new AT texts run as printed. Three
defects come from the fold's own choices, all in the I6/I7/I11 area: the new
"which replacement `create` read" rule gives the hot seat a reading that
leaves a stolen phone's key with the thief (I-A), the new "rounds are
computed, never typed" rule has no value for a seat on no given card (I-B),
and AT21 option (2) as re-routed cannot give the new person the root-made
seat that is its stated purpose (I-C). Each needs one owner ruling.

---

## Important

### I-A. A `--replace` of the hot seat reads as a privacy replacement, which keeps a stolen phone's key with the thief (from 29bb2bba)

**Where.** §2.1 "Which replacement `create` read" (design 220-229): "`--replace
@i` with the seat's old letter is a privacy replacement (the same seed, a new
round)"; "a `--replace` seat that none of them names keeps the predecessor's
letter". §2.1 "Rounds are computed" (211-212) and AT76 (1499): "per changed
seat but the hot seat (whose key `create` derives)". §4.5 ITEM table `hot`
(1139): "the hot seat is compromised; its parent is not". AT41 (unchanged):
"then make a successor replacing seats <list>". AT77 (1500).

**Literal failing case.** Alice's phone is stolen; the hot seat is @3, a child
of B. She runs `mr lost-or-stolen CARD hot --held …`. AT40 fires ("sweep it
first"), AT41 says "make a successor replacing seats @3", AT47 prints the
command with `--replace @3`. She runs `mr create --supersedes CARD … --replace
@3 …`. The hot seat's letter is B (its parent's, SPEC:17650) and cannot be
"fresh"; she gives no `--seeds`/`--word1` for it (the hot seat's key is
derived, so AT76 never asked her for anything), so §2.1 reads "the seat's old
letter": a **privacy replacement, the same seed at a new round**, and AT77
prints "seat @3: letter B kept, round 1: a new key from the same seed
(privacy replacement)". The "same seed" is the hot child whose words are on
the stolen phone. SPEC:27119-27121: for a hot child X on a lost device, "its
key at every round of every card on which it fills a seat … are the thief's".
The successor's shape that uses @3 is "swept" into a card the thief still
holds a key to; AT8/AT9 and the kit say the move is done. The pre-existing
text points the same way: AT61 (1484) "After the successor, make it a child of
<L>'s replacement" presumes the parent L is replaced, which under the fold's
own `hot` semantics ("its parent is not") it is not, so a user following AT61
after a plain `hot` has no replacement of L to make a child of.

The successor's hot-seat mechanism was deferred before the fold (§4.3, O14:
"J3 rewrites it … a successor (J2) replaces the hot seat"); what the fold adds
is a classification rule that resolves the deferred case the wrong way, plus
an item (`hot`) whose printed remedy reaches it.

**Fix.** In §2.1 "Which replacement `create` read", carve the hot seat out of
the letter rule: a `--replace` of the hot seat is never the same child at a
new round; it is a **new hot child of the same parent** at the next free index
(SPEC:17440-17448: indexes 0 … floor are used by earlier or retired children;
the stolen child is listed as tried with `--hot-record <L>/<len>/<i>=<word>`,
`create --help`), at the computed round; `create` refuses `--replace` of the
hot seat when the parent seed or the new child's records (`--hot-child
<L>:<len>` with the parent in `--seeds`, or `--hot-record` plus `--hot-key`)
are not given, naming them. AT77 gains a third form: "seat @<i> (hot): child
<len>/<j> of <L> replaces child <len>/<j'>, round <r>: the phone's old seed
spends nothing here". AT41/AT47 after a plain `hot`: no "fresh letter" line for
the hot seat; AT47 says "the successor takes the next hot child of <L>: give
`--hot-child <L>:<len>` with <L> in `--seeds` (or the new child's record and
keys), and list the stolen child with `--hot-record <L>/<len>/<i>=<word>`".
AT61: add "or, when only the phone was taken (`hot`), the next child of <L>,
which the successor makes". **Owner to rule** that a stolen phone is answered
by the next child of the same parent (not a replacement of the parent); the
alternative, treating `hot` as compromising the parent, contradicts the fold's
`hot` row and SPEC:27108-27121.

### I-B. "Rounds are computed, never typed" gives no round to a seat on no given card, and `--round` is now refused (from 29bb2bba)

**Where.** §2.1 "Rounds are computed, never typed" (201-209): "1 + the
highest round that seat (by card seat number) has on any card given to the
run with `--supersedes` or `--card`"; "`--round` is not taken with
`--supersedes`: the argument parser refuses the pair". §2.1 "What each
successor kind may change" (250-256): a room successor may add seats.

**Literal failing case.** Alice makes a room successor (I7's full move) that
adds Gina at seat @5, which no card of the chain carries. The rule's maximum
is over an empty set, so the seat's round is undefined; `--round @5=0` is a
usage error (exit 2, clap's conflict text), and nothing else sets it. An
implementer must choose between 0 and 1, and `create`'s path refusal
("a key at any other path is refused, naming its path and the seat's",
SPEC:21683-21684) then refuses Gina's key at whichever path her signer did
not export. The same hole exists for an addendum's new seats (pre-existing:
§2.3 "the addendum's … rounds field … cover every card seat" says nothing of
the new seats' value), but there `--round` is still typable.

**Fix.** Add to the bullet: "A seat on no card given to the run (a seat the
successor adds) gets round 0; the addendum rule is the same (§2.3)". Then AT76
prints `m/Pr'/coin'/(32·0 + i)'` for it, and AT78's "each changed seat" covers
it. (Alternative, if the owner prefers: allow `--round @j=r` only for such
seats, refusing it for any seat a given card carries.)

### I-C. AT21 option (2) cannot give the new person the root-made seat that is its reason to exist (from 29bb2bba, the I7 reading)

**Where.** AT21 (1444): "(2) a new root for the whole set: a successor that
replaces every seat root <n> made … `mr create --supersedes <card strings>
<chain flags> --root - --root-first-card --replace @<i> … --replace @<j>`, then
add the new person with `mr create --addendum-to` on the successor". §3.1
(677-680): "after which the new person is added by an addendum of that
successor, since a carry-over successor adds no seat". §2.1 (250-256): a room
successor may add seats.

**Literal failing case.** AT21 fires because Alice typed `--root` on
`--addendum-to`: she wants Gina on a root-made seed. Option (2) as folded is a
**carry-over** successor (no `--room`) followed by an addendum. "A root makes
seeds at its first card only" (AT21's own first sentence); the addendum is a
later card of the new root, so Gina's seat on it is an ordinary seed, exactly
what option (1) gives her without a full move. Alice who picks (2) "for the
whole set" makes new seeds and plates for every holder of a root-made seat and
sweeps every shape that uses them, and Gina is still not root-backed. The
remedy costs a full move and buys nothing its lead promises.

**Fix.** Owner to rule between: (a) option (2) is a **room successor**
(`--room <n>`, I7's bullet lets it add seats) with `--root - --root-first-card`,
whose `--shapes` seats the new person as the new root's child, since
`--root-first-card` makes the successor the new root's first card
(SPEC:14036-14043: the root's children are made at that `create`), so AT21 (2)
ends "… `--room 16 --shapes <file>` with the new person's seat as a child of
the new root"; or (b) keep the folded route and state in AT21 (2) that the new
person's seat is an ordinary seed either way, so (2) is for a new root over
the existing holders, not for the new person. (a) is what the lead sentence
says; (b) is honest about the fold's text.

---

## Per-r1-finding closure

| r1 | status | note |
|---|---|---|
| C1 | **closed** | σ_base computed as the next free slot; contiguity check replaces the overlap rule; carry-over refuses a gapped chain; AT74 per case. Verified: with S_0 = 4 and the first addendum at σ_base = 4, a successor's base_1 = 4 (SPEC:10240-10241), so "carried" is byte-true. 8-bit range holds (room > 0 ⇒ σ_base ≤ 255). |
| I1 | **closed** | AT4 full form runs (`address --help`: `--epoch --slot --index --height --time` required; `--seat-check <[SET_ID:]@I=sc:HEX>` matches the example). Drops "each with its flag" (M-A). |
| I2 | **closed** | AT47, §3.2, procedure 2 step 4: key from a clean signer, `--keys @<i>=KEY`, letter by `--seeds` or `--word1 @<i>=WORD1` (both `create` flags). |
| I3 | **closed** | AT42, §4.1 row, procedure 5 hedged on the root plate; "Restoring from the root plate" is SPEC:19045-19049 as the fold re-cited. |
| I4 | **closed** | AT53 prints kits.rs:2635's form; `verify --help` takes `--seeds`, `--keys`, `--seat-check`; §2.4 states the seat must be filled. |
| I5 | **closed** | §2.4 "Linked" is reachability over the cards given; AT12 refusal split; AT53 "every card in this kit". See M-B, M-F. |
| I6 | **partly** | rounds computed, key-path refusal, AT76/AT77/AT78, privacy vs seed by letter: closed. Opens I-B (seat on no card) and, with I11, I-A (hot seat). |
| I7 | **closed as written** | the two kinds are stated; AT21 (2) takes the r1 text. The route chosen defeats (2)'s purpose: I-C, owner's ruling. |
| I8 | **closed** | §2.5 "any shape of any card given to the run, retired cards included"; surplus-plate test likewise; SPEC:10175-10177 cited correctly. |
| I9 | **closed** | AT19 carries the clause; §3.2 now true. |
| I10 | **closed** | AT23 ends with the r1 text. |
| I11 | **closed as item** | `hot` row, AT38/AT40/AT42/AT51, AT79, "What it computes". Its successor lands on I-A. |
| Export | **closed** | no gate; AT75 after AT13; AT3 reworded as ruled; `export.rs:91-99` writes `"active": false`; Core `importdescriptors` `active` "Set this descriptor to be the active descriptor for the corresponding output type/externality", default false, and `getnewaddress`/`getrawchangeaddress` draw from active descriptors only: the protocol fact holds. SPEC:21135-21136 correction recorded as a J1 item. |

## Lens 4: AT74's refuse-vs-warn split against "recovery never blocking"

Sound. The refusing verbs (`create`, hand-out `member`/`address`, `verify`,
`child --check`) are all pre-deposit or pre-engraving checks; every verb a
recovery or a sweep runs (`export`, `member --for-spend`, `decode`, `current`,
`lost-or-stolen`) warns and reads every card given, which is the SPEC:24966-
24968 rule. The way out of x < y (a room successor, which warns and goes on)
is consistent with the gate: after it the overlapping addenda's base is
retired, so "each live base card's addenda" finds nothing to check and
`verify --digest` at every kit can pass. `verify` refusing on x > y reaches a
co-signer who cannot act on the remedy (M-B), which is a wording cost, not a
block. Plain `mr child` (words printed) is in neither list but takes no
`--card` (§2.4 list, design 532), so the check cannot reach it.

## The author's nine beyond-the-fix choices

| # | choice | verdict |
|---|---|---|
| 1 | letter by `--seeds` or `--word1`, not "a letter in `--seeds`" | sound; `create --help` has both; M-C on AT47's wording |
| 2 | AT78 gets paths by a dry `create --supersedes` run; `create` prints AT76 before the no-key refusal | sound; M-H |
| 3 | `--round` conflicts with `--supersedes`; given cards = `--supersedes`/`--card`; no letter source keeps the letter; Fingerprints mismatch → AT15; no AT76 for the hot seat | **not sound as a set**: I-A (hot seat), I-B (new seat), M-E (`--no-fingerprints` guard is today's consent, unstated) |
| 4 | AT74 per case; the refuse/warn split; room successor refuses x > y only | sound (lens 4); M-B, M-G |
| 5 | `<chain cards>` on AT4 | sound and needed (AT10 refuses a parent-seat plate without the parent) |
| 6 | AT12 "if you did, it is not a later card: ask the sender" | sound |
| 7 | "if a root made <L>" with the kit-notes line, since `mr` cannot fill <n> | sound (O29) |
| 8 | `hot` consequences across AT38/AT40/AT42/AT51/AT79 | sound as triage; the successor it recommends is I-A |
| 9 | AT75 text; SPEC:21135 J1 wording | sound |

**Choices needing the owner's ruling:** I-A (a stolen phone → the next hot
child of the same parent on the successor), I-B (round 0 for a seat on no
given card), I-C (AT21 option (2): room successor seating the new person as
the new root's child, or state that the new person is ordinary either way).

---

## Minors (recorded, not gating)

- M-A (from 29bb2bba). AT4 "KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give" drops kits.rs:2635's "each with its flag", which AT53 keeps; a creator who pastes the values bare puts them into `--keys`. Add the four words.
- M-B (from 29bb2bba). AT74's x > y remedy "give every card of this set with `--card`" reaches a co-signer in `verify` (AT53 step 1) who has no more cards; add "; if you have none more, ask the sender". AT53 then promises "it must say the new card belongs to your set", which the AT74 refusal does not say.
- M-C (from 29bb2bba). AT47 "`--word1 @<i>=WORD1` when its holder keeps the words" is ambiguous (keeps from you, or still has them); and AT47 prints one "fresh letter <L>" while AT76 is per replaced seat: with several seats lost together (J-A6) each needs its own letter, so AT47 takes AT16's list form there.
- M-D (from 29bb2bba). `create`'s AT76 for a seat with no letter source prints the predecessor's letter (the privacy default) although the user means a new seed; the path is right, the letter wrong. Print the path only in `create`'s form, or "(letter as read, see the next line)".
- M-E (from 29bb2bba). §2.1 "a `--replace` seat that none of them names keeps the predecessor's letter": on a `--no-fingerprints` chain (O25 allows it when the predecessor has no TLV) the only guard against a new seed silently recorded under the old letter is today's `--accept-typed-letter @j` consent (SPEC:22355-22357); say so, since the bullet states only the Fingerprints case.
- M-F (from 29bb2bba). §2.4 "Linked … in either direction": `verify OLD --card NEW` is linked, and AT12's success line ("card <d new> is the successor of card <d old>") has no form for a NEW that is the older card.
- M-G (from 29bb2bba). AT74's x < y remedy ("a room successor … moves both") is printed as a warning by the room successor itself; drop the remedy clause in the warning form.
- M-H (from 29bb2bba). AT78 "run `mr create --supersedes` once without those keys": the run still needs the tip, the cards and the unchanged seats' keys; say "with everything else the command takes".

## Nits

- N-A (from 2bd7899c). FOLLOWUPS M9 and M10 are listed under `deferred-minor` as "folded; listed for completeness"; mark them closed in the entry so the burndown does not count them.
- N-B (from 29bb2bba). The header paragraph (design 10-14) has one over-long line; cosmetic.

---

C / I / M / N: 0 / 3 / 8 / 2
