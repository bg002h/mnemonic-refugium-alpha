# Fold J design note: addenda, successors, replacement, loss and theft

**Status:** DRAFT design note (2026-10-12), on branch `spec/fold-j`. It
is the decision-level design that the J1, J2 and J3 specs will be written
from. The journey walk with the owner (§8) was done on 2026-10-12 in two
sessions, and its findings are folded here. Next steps: the owner approves
the text table (§7.2) and the new open items (§7.3), then the one
pre-spec review on the highest review tier (owner's typed go at
dispatch), then the J1 spec. Nothing here is normative until a slice's
spec carries it. **Pre-spec review r1**
(`design/agent-reports/fold-j-design-r1.md`, 1C/11I/11M/5N) is folded (owner 2026-10-13: "Accept all fixes"; C1 and
I1-I11 folded, the export gate ruled out, Minors and Nits filed as FU
`mr-fold-j-design-r1-deferred-minors`). Every §7.2 row the fold changed
or added is marked there for the owner's re-approval. **Pre-spec review
r2** (`design/agent-reports/fold-j-design-r2.md`, 0C/3I/8M/2N) is folded
(owner 2026-10-13: I-A, I-B and I-C as the reviewer's advice files
`fold-j-design-r2-advice.md`, `-advice-2.md` and `-advice-3.md` give
them; Minors and Nits filed as FU `mr-fold-j-design-r2-deferred-minors`).
Every §7.2 row the r2 fold changed or added is marked there likewise.
**Pre-spec review r3** (`design/agent-reports/fold-j-design-r3.md`,
1C/1I/8M/3N) is folded (owner 2026-10-13, "Accept all": C-1, I-1, the
five further cases and the nine entangled Minors and Nits as the adviser's
`fold-j-design-r3-advice.md` writes them; M-4 and N-3 filed as FU
`mr-fold-j-design-r3-deferred-minors`; the adjacent root-seats gap is
open item O31). Every §7.2 row the r3 fold changed or added is marked
there likewise. **Pre-spec review r4**
(`design/agent-reports/fold-j-design-r4.md`, 0C/2I/12M/4N) is folded
(owner 2026-10-13: I-1, I-2, M-1, M-2, M-3, M-4, M-5, M-6, M-8, M-10,
N-1 and N-4 with the reviewer's fix texts; N-2 and AT77's seatless ending (the fold's re-walk) with the texts the owner accepted 2026-10-13; M-7, M-9, M-11, M-12 and N-3 filed as
FU `mr-fold-j-design-r4-deferred-minors`). Every §7.2 row the r4 fold
changed is marked there likewise. **Pre-spec review r5** (`design/agent-reports/fold-j-design-r5.md`,
0C/3I/5M/5N) is folded (owner 2026-10-13: I-1, I-2 and I-3 with the
reviewer's fix texts; M-1 to M-5 and N-1 to N-5 filed as FU `mr-fold-j-design-r5-deferred-minors`; and stop-question item S-2, filed there too). Every §7.2 row the r5 fold
changed is marked there likewise. **Pre-spec review r6**
(`design/agent-reports/fold-j-design-r6.md`, 0C/2I/4M/3N) is folded
(owner 2026-10-13: I-1 and I-2 by one composition rule, §2.1 "The
successor command", written through the owner's consensus process
(rounds A to C, two independent sides) and approved by the owner with
its errata, `design/agent-reports/fold-j-r6-consensus-c-text.md` and
`fold-j-r6-consensus-c-errata.md` E1-E11; AT21 (2)'s new seat `@<s>`
confirmed; review r6's fix texts I-1 (a), I-1 (b) and I-2 are not
folded, since the rule supersedes them (the consensus text's §6 cell K1 and the round-A and round-B drafts' cells S3, R1b, N3 and K2 show the result); M-3 and N-3 closed by the
rule; M-4 folded in AT84 with its fix text; M-1, M-2, N-1 and N-2 filed
as FU `mr-fold-j-design-r6-deferred-minors`). Every §7.2 row the r6 fold changed is marked there likewise. **Pre-spec review r7**
(`design/agent-reports/fold-j-design-r7.md`, 0C/4I/2M/2N) is folded
(owner 2026-10-13: I-1, I-2, I-3 (a), I-3 (b) and I-4 with the
reviewer's fix texts), together with the audit of the deferred Minors
and Nits of r1-r7 (`design/agent-reports/fold-j-minors-audit.md`;
owner 2026-10-13: its 15 fold-now items with its fix texts, r1 M3 and
M11, r2 M-D and M-E (option B: the text, and `create` refuses a
replaced seat with no letter source, AT88), r3 M-4, r4 M-11, r5 M-2,
N-1 and N-3, r6 N-1 and N-2, and r7 M-1, M-2, N-1 and N-2, so new rows
AT87 and AT88 and the owner's rulings O28 = B, O29 = A and O30 = B are
recorded; its two FU annotations applied; the other 29 deferred items
filed as FU `mr-fold-j-design-r7-must-decide`, every one of which the
J1 spec brief must decide). Every §7.2 row the r7 fold changed or added is
marked there likewise. **Pre-spec review r8**
(`design/agent-reports/fold-j-design-r8.md`, whole
note, 0C/6I/9M/2N): I-1 completed (owner 2026-10-13); I-2 to I-6 and
every r8 Minor and Nit filed as J1 must-decide (FU
`mr-fold-j-design-r8-must-decide`). **This design note is frozen (owner
2026-10-13):** its decisions stand; remaining text defects are decided
in the J1 spec, where every printed command becomes an executed test.

**Labels.** Every decision carries one label:
- **R-Qn**: the owner's brainstorm ruling (coordinator
  `status/mr-fold-j-spec.md`, section "Brainstorm rulings").
- **D**: a coordinator default that the owner did not object to (same
  file, lines "J1 defaults" and "Defaults offered").
- **C**: a consequence that follows from a ruling plus the current spec,
  with no free choice left.
- **Owner 2026-10-12 (On)**: the owner's ruling on this note's open item
  On (coordinator `status/mr-fold-j-spec.md`). O1 = A; O2-O11 and O13-O18
  approved as recommended. These are decided rules.
- **P**: this note's proposal. Every P that the first draft listed as an
  open item has been ruled (above). The P items left are wording or
  procedure detail that follows from rulings; they are reviewed in the
  pre-spec review. Every user-facing text is in §7.2, for the owner's
  approval.
- **Walk J-xn**: a finding of the 2026-10-12 journey walk with the owner
  (`W1` = `design/agent-reports/fold-j-journey-walk-1.md`, J-A and J-B;
  `W2` = `fold-j-journey-walk-2.md`, J-C to J-H). One marked APPROVED or
  ruled A/B there is an owner ruling, written here "owner, walk J-xn".
  One unmarked was put to the owner without objection; it is a P here,
  written "walk J-xn".

**Citations.** `SPEC` = `design/SPEC_refugium_mr1.md`, `PROC` =
`design/PROCEDURES_refugium_root_mode.md`, `DRAFT` =
`design/DRAFT_refugium_rotation.md`, `FU` = `design/FOLLOWUPS.md`,
`RECON` = `design/agent-reports/fold-j-recon.md`, `RPI` =
`crates/mr-codec/src/root_procedures.in`, `MAN` = mnemonic-toolkit
`docs/manual/src/40-cli-reference/45-mr.md` at `origin/master`
`1b788d7b`. `F3` = `fold-I-design-F3.md`, `F3-calls` =
`fold-I-owner-calls-F3.md`, `decisions.md` and `B6` =
`fold-I-binary-B6.md`, all from mnemonic-refugium PR #87 (branch
`origin/claude/b6-handoff-file-6ivv5l`), read from their `/tmp`
extracts. Line numbers are at `b3950a26`.

**Recon corrections** (claims in `RECON` found wrong or incomplete):
1. RECON §0 and its Q16 say "the waypoint" is known only second-hand.
   It is in the spec: the hot-device recipe's destination (c), "a plain
   cold single-sig wallet of yours, outside every card, as a waypoint"
   (SPEC:27184-27211).
2. RECON §2 and §3 put the set-id and digest preimages at SPEC:10336-10344.
   They are at SPEC:10330-10337 (set id 10331-10336, digest 10336-10337);
   the plate stubs follow at SPEC:10342.
3. RECON §3 quotes the report line as "root <n> makes no other card". The
   text is "root <n> has now made letters <list>; it makes no other card"
   (SPEC:21867-21868; `crates/mr-cli/src/create/rootrun.rs:747-751`).
4. RECON §3 lists MAN only as mirroring `mr --help`. MAN also says "fold
   J" in four `--room` texts (MAN:2700, 3433, 4085, 4105) and in "Rotation,
   replacement and loss are fold J's" (MAN:3516). Code comments that name
   fold J but are not printed: `crates/mr-codec/src/header.rs:436`,
   `crates/mr-cli/src/create.rs:2322`.

---

## 1. Scope and slicing

**R-Q1:** one design now, in three slices. Each slice has its own
implementer-proof spec, plan and build.

| slice | content | depends on |
|---|---|---|
| **J1: mechanism and wire** | addendum card, successor card, link fields, the room signal, the `--kits-updated` gate, chain reading (live card, retired cards), the identity preimages, the rewritten admission and version rules; registering a later card to sign (§2.2, walk J-C5); `verify`'s seat-and-shape lines (§2.4, walk J-C2) | nothing |
| **J2: changes after the first card** | addendum new seats and seeds; replacing a seat (fresh letter, seat map, round); letters exhausted; no room; `--root-first-card`; root stays first-card-only; the heir check on a replacement plate; the grind-tag note | J1 |
| **J3: loss and theft** | the threat table; "lost is urged as stolen, user decides"; the compromised-seed definition; the `mr lost-or-stolen` verb (§4.5; owner, walk J-A2, J-E8); the procedures; the lost root passphrase; the journal template | J1, J2 |

**Binding rule (R-Q1):** every wire bit is decided in J1. If J2 or J3
finds that it needs a bit, a field or a flag meaning that J1 did not
define, work stops and goes back to design. J2 and J3 change only
`create` refusals and texts, verb texts, kit notes and procedures, plus
J3's one new verb, `mr lost-or-stolen`, which reads cards and writes
nothing (owner, walk J-A2). Kit notes, `--help` procedure pages and the
toolkit manual are written by the slice that first prints them (§5.1).

**Topic map** (the seven topic lines of `mr-fold-j-rotation-loss`,
FU:2176-2182):

| # | topic line (FU) | slice | settled by |
|---|---|---|---|
| 1 | Key rotation and successor/addendum cards (reserved flags, floor, room, link id; the "may have addenda" bit; no addendum address until every kit holds it); whether an addendum may take a root | J1 (mechanism, wire); J2 (no root on an addendum) | R-Q2, R-Q4, R-Q6, R-Q8, D (floor stays reserved, links); R-Q9 (no root) |
| 2 | New seeds after the first card; a new or the same root on a later card; second seed sets from a root; letters shared or reused across cards and sets (T9) | J2 | R-Q3, R-Q9 (ordinary seeds; root first card only), R-Q10 (fresh letters) |
| 3 | Moves that change keys or seeds; the move order's root clauses (T21); the later-card fingerprints note (T12) | J1 (successor = move with back-link); J2 (T21, T12 texts) | R-Q2, R-Q7; T12 is F3:145-146 (§3.3); T21 owner 2026-10-12, O24; T12 owner 2026-10-12, O25 |
| 4 | Replacing a stolen or departed seat; the heir check on a replacement plate; renumbering across cards | J2 | R-Q7, R-Q10; no renumbering (C, §3.2) |
| 5 | Lost or stolen seed plates; a creator's stolen signer | J3 | R-Q12, R-Q13 revised, "treat all losses the same" |
| 6 | Lost or stolen root plate: compromised-seed definition, the waypoint, the sweep, the lost-plate route | J3 | R-Q12, "treat all losses the same" |
| 7 | `--root-first-card` attestation (T10); residual risk of "first card only" | J2 | R-Q11 |

Also closed by J1: SPEC §9 Q28 "Successor mode is a must-have before
v1.0" (SPEC:27821-27827) and its Mandatory follow-ups line
(SPEC:28113-28115). `DRAFT` is retired when the J1 spec supersedes it
(D); its r17 findings (DRAFT:22-46) become moot, except two lessons kept
in §2.6.

Outside fold J: the ground seat tag (SPEC §9 Q30, SPEC:27835-27840) stays
a separate spec after J (D); Q48 (SPEC:28087-28103) is untouched;
`mr-root-kofn-shares` (FU:2286-2294) is untouched. Out of fold J by
owner ruling, cross-reference only:
- walk J-C6 (verbs that say what they export): FU `mr-cli-verb-clarity`;
- walk J-H1, J-H2 (copy a card's shapes into a new set; anchor travel):
  FU `mr-create-shapes-from-card`.

**B6 §8's id table, mapped to slices.** B6 = `fold-I-binary-B6.md`
(the copy at `/tmp/fold-I-binary-B6.md`, from mnemonic-refugium branch
`origin/claude/b6-handoff-file-6ivv5l`, PR #87). Its §8 (B6:3226-3272)
has the seven topic lines that FU:2176-2182 copies, and a table of
the out-of-scope fold I review ids by topic (B6:3256-3270). The table has
100 entries: J6-I4 is listed in two rows, and SF3-M1 is a Minor. That
leaves the 98 distinct Critical and Important ids that B6:3250 counts.
B6 §8 holds names and ids only, not the findings' text.

| B6 §8 row (B6 line) | ids | slice | where this note settles it |
|---|---|---|---|
| Root question / `--new-root` / signet rehearsal answering it, moot (3257) | R4-C2, S4-C1, S4-C3, S4-I1, W4-I2 | none (moot) | the root never goes on a later card (§3.3) |
| Dropped or departed seat's seed reissued at its number; moves that renumber or drop seats (3258) | S4-C2, W4-C1, R4-I1, J8-I1, S8-I3, W8-I3 | J2 (J1 for successor kinds) | §3.2: seat number kept, fresh letter, round bump (O2); dropping a seat or shape is a room successor (O10) |
| Stolen-child / stolen-seed replacement and its heir check; a move to a new root's heir check (3259) | J4-I4, J5-C2, R4-C1, R5-I4, S6-I3, S7-I1, S7-I2, J7-I3, J8-I2, S8-I1 | J2 (replacement, heir check), J3 (theft procedures) | §3.2, §4.2 procedures 2 and 3 |
| A later `create` given `--root` (texts 12/25/33/35); later-card lineage checks (3260) | J5-I3, S5-C2, W5-C1, J7-I1, R8-I1, S8-I2, W8-I4 | J2 (root refusals), J1 (lineage = chain reading) | §3.3; §2.4 |
| Root record, index lines, `--backup-plate`, strike lines, moot (3261) | J5-I2, S5-C1, J6-I1, J6-I4, J6-I5, J6-I7, R6-I1, R6-I5, S6-I1, S6-I4, S6-I5, W6-I1, W6-I2, R7-I3, R7-I5, J7-I2, W7-I1, S7-I3, W7-I2, J8-I3, J8-I4, W8-I1 | none (moot) | no new mechanism revives them |
| Later cards' kit plate list, root backup on later cards, fingerprints later (T12) (3262) | R5-I1, S5-I2, W5-I1, W5-I2, WF1-I7 | J2 | §3.1 (new seeds are ordinary, each with its own ms1 plate; kits by role); T12: §3.3 (O25) |
| Second seed set from the same root; letters across sets; T9; T10 attestation reach (3263) | S5-I1, SF1-C1, SF1-I4, WF1-I3, WF1-I4, JF1-I9, RF1-I2, RF1-I4, RF1-I5, WF2-I1, RF2-I2, RF2-I3, SF2-I2, RF3-I1, RF3-I2 | J2 | §3.3 (root first card only, `--root-first-card`); §3.2 (fresh letters within a chain, O11) |
| A root-mode move: root out, `mr child` step, T21 and its branches, class S warning, seat-map swap on a later card (T19) (3264) | R6-I3, J6-I4, S5-I3, W8-I2, JF1-I5, WF2-I3, WF2-I4, JF3-I2, JF3-I3 (T21 half), JF3-I4, WF3-I1, WF3-I3, RF3-I4, SF3-M1 | J1 (successor), J2 (T21, `child --check`) | §2.1, §2.6; §3.3 (T21, O13); the seat-map swap is the successor's seat map (§3.2) |
| Stolen root: compromised seeds, waypoint, sweep, letters running out (3265) | J6-I6, J7-I4, S8-C1, SF1-C2, SF1-I1, SF2-C1, SF3-I1, SF3-I2 | J3 (J2 for letters exhausted) | §4.1 definition, §4.2 procedure 3; §3.2 letters exhausted |
| Lost root plate (3266) | R8-I3, SF1-I7, JF1-I6 | J3 | §4.1 (urged as stolen), §4.2 procedures 3 and 5 |
| Later-card extras placement and the first card's later-card rule (3267) | SF2-I4, JF2-I3 | J2 | §3.3 (the later-card line); extra plates for new seats follow today's §5c placement, which the J2 spec confirms |
| Later-card heir seeds on a move; moved heirs' bags (3268) | S7-I4, J6-I2 (move half) | J2 (J1 for the order of a move) | §3.1-§3.2 (heir seeds are ordinary seeds with the heir-plate check); §2.6 step 2 (every kit, sealed bags included) |
| Order-of-the-run changes for lineage checks, R8-I2's later-card half (3269) | R8-I2 | J1 (chain checks), J2 (`--root-first-card` in the run's order) | §2.4; §3.3 |

The findings' own texts are not in B6, so the J1-J3 spec authors read
each id's report where it exists in the repo, or treat the row as
settled by this note.

---

## 2. J1: mechanism and wire

### 2.1 The three card kinds

A **chain** is a seed set's cards: one **base card** (the first card, or
a successor), the base card's **addenda**, and every **retired** base
card, with its addenda, that the kits still keep.

| kind | successor flag | addendum flag | what it is |
|---|---|---|---|
| first card | 0 | 0 | today's card, bytes unchanged |
| **addendum** | 0 | 1 | adds shapes and seats to its parent; funds stay where they are (R-Q2, R-Q3) |
| **successor** | 1 | 0 | replaces a base card: absorbs it and all its addenda; only replaced seats change (R-Q2, R-Q7, R-Q8) |
| (both set) | 1 | 1 | refused at decode (owner 2026-10-12, O4: §2.3 as written) |

**Addendum** (R-Q2, R-Q3, R-Q4, R-Q9, D):
- It names its parent by the parent's **set id** (D). The parent is always
  the live base card (the first card or the live successor), never
  another addendum (owner 2026-10-12, O4).
- It has its own set id and its own digest. The digest is the value typed
  for `--kits-updated` (D).
- Its shapes use **room slots** of the parent: chain slots σ in
  [σ_base, σ_base + Σ S_k), inside [Σ parent S_k, S_total). It writes the
  parent's S_total, so every member of every shape keeps
  `c = 2·(S_total·e + σ)` (SPEC:10239-10242, 12470-12474) and no parent
  member moves (C).
- **σ_base is the chain's next free slot** (review r1 C1; owner
  2026-10-13): σ_base = Σ S_k over every shape of the parent and of every
  existing addendum of it, the ones given to the run with `--card` (none
  under `--no-other-addenda`). `create --addendum-to` computes it; the
  user never types it. So a chain's σ ranges are contiguous from 0, and
  the 8-bit field is a check, not a choice. Any other value is refused
  chain-wide (§2.3, AT74).
- It may add new **seats**, filled by **ordinary seeds**: own entropy and
  own ms1 plate (R-Q3, R-Q9). New seats take the next card seat numbers
  after the chain's highest. Since path = seat (SPEC:10761-10779), each
  new seat gets a new origin path, and no existing seat is renumbered (C).
- It never takes a root (R-Q9; the root stays "first card only").

**Successor** (R-Q2, R-Q5, R-Q7, R-Q8, D):
- It is today's "Moving to a new set" (SPEC:12388-12416, 26927-26954)
  plus a **back-link** to the predecessor by its **digest** (D), plus the
  **retirement rule** (§2.6).
- It **absorbs** the predecessor and all its addenda into one card
  (R-Q8). Shapes are listed in σ order, so each absorbed shape keeps its
  σ (owner 2026-10-12, O1 = A). This holds *because* chains are
  contiguous (σ_base is the next free slot, above; review r1 C1): a base
  card's shape k sits at base_k = Σ_{j<k} S_j (SPEC:10240-10241), which
  equals its σ on the chain only when no addendum left a gap. A
  successor refuses to absorb a chain whose σ ranges are not contiguous
  from 0 (AT74).
- **Only the replaced seats change** (R-Q7). A replaced seat gets a new
  seed (stolen or departed holder) or a new round (the same seed, a fresh
  xpub). A new seed always gets a **fresh letter** (R-Q10). Every other
  seat keeps its letter, round and path.
- **Rounds are computed, never typed** (review r1 I6; owner 2026-10-13).
  `create --supersedes` sets each changed seat's round to 1 + the highest
  round that seat (by card seat number) has on any card given to the run
  with `--supersedes` or `--card` (retired cards included). A seat on no
  card given to the run (a seat the successor adds) gets round 0; the
  addendum rule is the same (§2.3) (review r2 I-B; owner 2026-10-13).
  The changed
  seats are the `--replace` seats of a carry-over successor and every
  seat of a room successor. A key not at the path that round gives is
  refused with today's text, which names its path and the seat's
  (SPEC:21683-21684). `--round` is not taken with `--supersedes`: the
  argument parser refuses the pair (a usage error, exit 2, clap's own
  conflict text). Each holder must export at the new path *before*
  `create` runs, so three texts print, per changed seat but the hot
  seat (whose key `create` derives, SPEC:21698, 21707), AT76 ("seat @<i>
  (letter <L>): export its key at <path>") before the command: the
  no-room refusal (AT18), the "Replacing a seat" page (AT78, in its
  placeholder form) and `mr lost-or-stolen`'s AT47. `create --supersedes`
  itself prints AT76 for every changed seat whose key is missing or at
  another path, before today's no-key or path refusal (SPEC:21683-21684,
  21708-21710); that covers every other route to a successor (AT21's
  option (2) and AT22 included, whose new root's children are also
  given by `--keys`, SPEC:14041-14043).
- **Which replacement `create` read** (review r1 I6; owner 2026-10-13).
  A seat's letter on the successor is read as `create` reads any seat's
  today (SPEC:22350-22354): from `--seat-map`, from the seed given in
  `--seeds`, or from `--word1 @<i>=WORD`; a `--replace` seat that none of them names is refused after AT76 (AT88): `create` never defaults a replaced seat's letter. `--replace @i` with the
  seat's old letter is a **privacy replacement** (the same seed, a new
  round); with any other letter it is a **seed replacement** (a new seed,
  which must be fresh, AT15). `create` prints which it read, per replaced
  seat (AT77). On a card with the Fingerprints TLV, a privacy replacement
  whose key's fingerprint differs from the seat's old one is a new seed
  at a used letter and is refused with AT15. This letter rule skips the
  hot seat (next bullet).
- **A replaced hot seat** (review r2 I-A and its two stop rulings; owner
  2026-10-13; review r3 C-1). A `--replace` of the hot seat `@<h>` is
  never the same child at a new round: it is a **new hot child** at the
  next free index (SPEC:17438-17448), at the computed round. **Its parent
  is the seed that fills the hot parent's seat on the successor.** The
  predecessor's hot entry names the parent `<P>` (SPEC:17650), which fills
  seat `@<p>` (or no seat, below). When `@<p>` keeps seed `<P>` (not in
  `--replace`, or a privacy replacement), the new child is the next child
  of `<P>` (`hot`: only the phone was taken). When `@<p>` gets a new seed
  `<P'>` in the same run (a seed replacement: `<P>` is compromised, by
  `@<p>`, `ms1@<p>`, `signer@<p>`, or `root` with a root-made `<P>`), the
  new child is a child of `<P'>`, which a thief of `<P>` cannot derive;
  its history input is `--first-hot-child <P'>` (SPEC:14333-14335), and
  with `--root -` seed `<P'>` is the new root's child, which `create`
  derives (SPEC:13901-13906, 14328-14334). So `--replace @<h>` is always
  a new child; there is no privacy replacement of the hot seat, and a
  round-only change of it comes only with a room successor that does not
  `--replace` it (below).
  - **The letter `--hot-child` names.** `--hot-child <X>:<len>` is given
    with `--replace @<h>`; `create` refuses it unless `<X>` is seat
    `@<p>`'s letter on the successor (`<P>` kept, or `<P'>`), with AT82.
    When the hot parent fills no seat (SPEC:17648-17651), `<X>` is `<P>`
    (the next child) or a fresh letter (a new parent, which a role lists
    as today; AT15 refuses a used one other than `<P>`).
  - **The parent's seat replaced without the hot seat.** `create` refuses
    a `--replace @<p>` that gives seat `@<p>` a new seed while `@<h>` is
    not in `--replace`, with AT83: the hot seat's child would otherwise be
    carried (carry-over) or re-derived at a new round (room successor)
    from a seed this run replaces. The O22 check (§3.3, "every root-made
    seat") counts `@<h>` as root-made when `@<p>` is.
  - **The stolen child.** The `--supersedes` card is a hot-child history
    input for the parent its child entry names (a J1 spec item, beside
    today's inputs, SPEC:17136-17211), whose child is retired, as a
    `--compromised` card's is (SPEC:17105), when and only when the hot
    seat is in `--replace`; the creator's kit notes then get today's line
    for it, "set <id> is compromised: never pass `--hot-on <id>`"
    (SPEC:17109-17111). With `<P>` kept, the search takes an index
    strictly above it (SPEC:17284-17285), and `--retire-child
    <P>/<len>/<i>` names the stolen device's other children and those on
    the line of each device or backup synced with it (§7a step (3),
    SPEC:17296-17300). With `<P'>`, no `--retire-child` is given: every
    child of `<P>` is compromised with it (§4.1), and `<P>` feeds no
    search. `--hot-record` keeps its spec meaning (SPEC:18166-18170).
  - **Its letter.** The hot seat takes the new child's own letter, the
    hot seat's letter on the seat map (SPEC:17692-17693); the child
    search counts every letter any card given to the run names as taken
    (O11). `create` prints AT77's third form for it.
  - **Its refusal.** `create` refuses `--replace` of the hot seat when
    neither the parent seed (`--hot-child <X>:<len>` with seed `<X>` in
    `--seeds`) nor the new child's records (`--hot-child <X>:<len>` with
    `--hot-record`, `--hot-key` and `--hot-parent-passphrase`,
    SPEC:22773-22776, and `--hot-parent-fp` when seed `<X>` fills a seat
    of the card, SPEC:18056-18066) are given, with AT80 in its kept,
    replaced or seatless form.
  - `--hot` and `--hot-on` are not taken with `--supersedes` (the argument
    parser refuses the pair, exit 2, as for `--round`): the successor's hot
    seat is the predecessor's, by card seat number `@<h>`, from its hot
    entry (SPEC:17650). `--hot-child <X>:<len>` is given whenever the
    successor derives the hot seat's key: the hot seat in `--replace` (a new
    child, above, AT80) and every room successor that keeps it (the same
    child at a new round, next); with seed `<X>` in `--seeds`, or with the
    child's `--hot-record`, `--hot-key` and `--hot-parent-passphrase`
    (SPEC:22773-22776; and `--hot-parent-fp` when seed `<X>` fills a seat,
    SPEC:18056-18066), its records at the four account paths and at the
    new round's hot-seat path <path> (SPEC:17845-17848; review r4 M-10).
    A carry-over successor that keeps the hot seat carries its key as
    it carries every other seat's (from the predecessor's Pubkeys TLV or the
    `--keys` given), and `create`'s no-key refusal names @<h> as it names
    any kept seat, its signer the hot device (a first card's leaves the
    hot seat out, SPEC:21699-21708); `--hot-child` given to it is refused with AT84 (review
    r3 M-6).
    - **A room successor's hot seat** (review r3 I-1). With `--room` and
      `@<h>` not in `--replace`, `create` runs no child search: it takes the
      child the predecessor's hot entry names (parent `<P>`, length, index
      `<j>`), as `--hot-on <predecessor set id>` would (SPEC:22670-22676),
      with §5c's `--hot-on` checks run over this run's history inputs,
      except the history-floor clause and the newer-or-shared-index
      clause (SPEC:16959-16975; review r4 M-8), which a successor does
      not take: the predecessor's entry is the successor's own, and the
      run issues no child. It refuses: no `--hot-child`, AT81; a `--hot-child` whose
      letter or length differs from the entry, AT82; a child an input of
      this run retires (a `--retire-child` of `<P>` at `<j>` or above, or a
      `--compromised` card naming it), AT85, whose remedy is `--replace
      @<h>`. In the record form the record must name the entry's parent,
      length, index and child letter (SPEC:18138-18141). The key is derived
      at the hot seat's path at the computed round (SPEC:21698); the
      successor's child entry repeats the predecessor's; `create` prints
      "seat @<h> (hot): child <len>/<j> of <P> (letter <X>) kept, round <r>:
      a new key from the same child" (AT77's fourth form).
    - **The hot seat in a room successor's `--shapes`** (review r3 M-5).
      The file names card seats. When the successor's shapes (its `--shapes` or template) use @<h>, `@<h>` must pass
      the hot-seat test (SPEC:22764-22768) as `--hot @<h>` would, else
      today's refusal, unchanged. When it does not use `@<h>`, the successor
      has no hot seat and writes no child entry; `--hot-child` given then is
      today's cheap-wallet-only form (SPEC:22763); the predecessor's cheap
      hot wallet stays findable by `export` on the retired card.
    - **History** (review r3 M-8). The `--supersedes` card always satisfies
      the mandatory history input (SPEC:17136-17138), so the "history is
      missing" refusal never fires on a successor for the parent its entry
      names; a new parent `<P'>` takes `--first-hot-child <P'>`, as the
      H-S and H-N clauses of "The successor command" print (review r4
      M-1). When parent `<P>`'s
      newest child is on another set's card, give that card as `--sibling`
      too, as §7a's move does (SPEC:17293-17296); without it the search of a
      `--replace @<h>` can take an index that set's live device holds. The
      room successor's same child needs no floor and is unaffected.
- A shape that uses no replaced seat gives byte-identical members. It is
  **carried over**: its funds stay where they are, and it is reported
  unchanged (R-Q7). A shape that uses a replaced seat is **swept**.
- There is **one exception to the sibling check**, for successors only:
  `create` refuses a new set on keys another set uses (SPEC:12374-12375,
  22428-22452), except a successor on its predecessor's carried keys and
  an addendum on its parent chain's keys (R-Q7; the addendum half is C,
  because an addendum uses its parent's seats by design).
- **Room: two successor kinds** (owner 2026-10-12, O1 = A). A
  **carry-over successor** keeps S_total and every σ, so its room is
  whatever the chain had left. A **room successor**, the only kind that
  changes S_total, is a full move: new rounds on every seat, nothing
  carried over, every funded member swept, and fresh room (default 16,
  D). A successor of a card without the path convention (an `upgrade`
  card at explicit paths) is always a room successor. R-Q8's "fresh room"
  holds for the room successor. A `--supersedes` run given `--room` is a
  room successor; one without `--room` is a carry-over successor (P, walk
  J-D2, so the no-room refusal can print one exact command, AT18).
- **What each successor kind may change** (review r1 I7; owner
  2026-10-13). A **room successor** is a full move and may change
  anything an addendum or a first card may: shapes (added, dropped or
  changed), seats (added or dropped), the horizon and the room; the seats
  it keeps get new rounds (above). A **carry-over successor** changes
  only the replaced seats: it adds no shape and no seat, and changes no
  other field. An addition after a carry-over successor goes on an
  addendum of that successor (`create --addendum-to` naming it).
- **A room successor is the "roll over" the owner asked for** (walk
  J-D2): it keeps the seeds, their ms1 plates, the root plate and the
  letters, and changes the round of every seat, so the keys, the
  addresses and the mk1 plates are new and no key is reused. The
  no-room refusal leads with it (AT18).
- **The successor command** (owner 2026-10-13, after review r6). Every
  `mr create --supersedes` command a text prints (AT18, AT21's option
  (2), AT47) is the one command this rule composes, and the hot flags a
  `create` refusal prints for one (AT80, AT81, AT83) are the hot flags
  and source line of this rule's clauses; those rows give their own lead
  lines and point here, and no row spells a flag of its own. A text
  prints one such command, never two. The `--replace` set is what keeps
  a thief's key off the successor, and `create` cannot check it: no
  refusal names a compromised seat that is not in `--replace`. So the
  command spells out every flag below, and its closing "…" stands only
  for what the "…" bullet lists.
  - **Inputs.**
    - **<R>, the replaced seats.** In `mr lost-or-stolen`: every seat
      AT41 lists and every seat AT43 lists, each once (one run may name
      plain and `--destroyed` items together; §4.5 "What it computes").
      @<h> is among them when `hot` is named plain, when the hot parent
      is among the thief's seeds, when a seat left with no carrier is
      the hot parent's, and, for a parent that fills no seat, when its
      `ms1@<P>` and `signer@<P>` are both named with `--destroyed` (the
      test §4.5 applies to a seat's carriers; `--destroyed @<P>` is
      refused, AT35, as the seat forms are). Each seat of <R> but @<h>
      gets a new seed. In AT21 (2): <seats>, every seat root <n> made,
      @<h> included when root <n> made its parent; each gets a new
      root's child. In AT18: none. In AT80, AT81 and AT83: the run's own
      `--replace` seats, with @<h> added for AT83.
    - **The kind.** AT18's and AT21 (2)'s command is a room successor.
      AT47's is a carry-over successor, except on a predecessor without
      the path convention (an `upgrade` card, above), whose successor is
      always a room successor; AT47's lead then says so.
    - **The hot entry.** On a card with a hot seat: @<h>, and, from the
      predecessor's hot entry (SPEC:17650), its parent <P>, length <len>
      and index <j>; @<p> is the seat <P> fills, when it fills one.
    - **The parent's fate.** *Replaced* when <P> fills seat @<p> and
      @<p> is in <R> with a new seed; or when <P> fills no seat and
      either <P> is among the thief's seeds (§4.5 "What it computes") or
      its `ms1@<P>` and `signer@<P>` are both named with `--destroyed`
      (as above). *Kept* otherwise. A `create` refusal reads the fate
      from its own run (AT80).
    - **The root line.** In AT47 only. It prints when (i) `root` is
      named, plain or with `--destroyed`; (ii) <R> holds every seat
      whose letter `--root-letters` names (§3.3: a new root backs every
      root-made seat or none) and <list> is not empty; and (iii) the
      letters step below gave
      that run its letters without A. <list> is the seats of <R> but
      @<h> whose letters `--root-letters` names.
  - **Letters.** In `lost-or-stolen` and AT21 (2), each seat of <R> but
    @<h>, in ascending seat order, takes a fresh letter (§3.2): the
    lowest letter that no card given to the run names and that no
    earlier seat of <R> took. When the hot clause is H-N, the new parent
    seed <P'> takes the next such letter; when it is H-S, <P'> is the
    letter seat @<p> took. In AT21 (2), the new person's seat then takes
    the next such letter, <L+>. The step skips A in AT21 (2), and in an
    AT47 run where the root line's conditions (i) and (ii) hold, because
    a root's mask holds only B … P (SPEC:13734-13742) and the root line
    reuses these letters. If, skipping A, the free letters B … P are
    fewer than the step needs in that AT47 run, the step takes A as
    usual and the root line does not print (condition (iii)). When fewer
    letters are free than the step then needs, the row prints AT17 with
    "for <what>" in place of "for seat @<i>", <what> listing, joined by
    "and": "seat @<i>" for each seat the step could not give a letter,
    in seat order; "the hot seat's new parent seed" when the hot clause
    is H-N and <P'> got none;
    and, in AT21 (2), "the new person's seat" when <L+> got none. The
    row says what AT17 replaces. In a `create` refusal, <P'> is the
    letter the run gives seat @<p>, or the fresh letter `--hot-child`
    names.
  - **The command.** Its parts, in this order, one space between parts;
    each part prints only when its condition holds:
    1. "`mr create --supersedes <card strings> <chain flags>`", then, when the
       run's network is not main, " `--network <net>`" (<net> the run's own);
    2. for a room successor, "`--room 16`";
    3. in the new-root form (AT21 (2), and AT47's root line), "`--root -
       --root-first-card --seat-map <map>`", <map> one letter per stored
       seat of the successor, in stored seat order, comma-separated: a kept seat's letter as the cards the run was given show it (the predecessor's, or, for a seat an addendum added, that addendum's), a seat of <R>'s
       letter from the letters step, `hot` at @<h>, and, in AT21 (2),
       <L+> at the new person's seat @<s>, <s> one above the highest card seat number on the cards the run was given (the predecessor and its addenda) (T16; SPEC §5c "Root mode");
    4. for each seat @<i> of <R> but @<h>, in ascending seat order,
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`", in the
       new-root form too (a root-filled seat's WORD1 is the first word
       of the root's child for it, which its holder loads to export
       KEY);
    5. the hot clause that applies, if one does. H-K, H-S and H-N print
       "`--replace @<h>`" and then the clause's **hot flags**; H-R
       prints its hot flags alone. A `create` refusal cites a clause's
       hot flags; where a row prints a clause's hot flags and then its
       source line with nothing of its own between them (AT80, AT81), ",
       " joins them.
       - **H-K**, @<h> in <R> and the parent kept: "`--hot-child
         <P>:<len>`", followed, in AT47 only, by "`--retire-child
         <P>/<len>/I`" (AT47's H-K lead defines I);
       - **H-S**, @<h> in <R> and the parent replaced, filling seat
         @<p>: "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-N**, @<h> in <R> and the parent replaced, filling no seat:
         "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-R**, a room successor with @<h> not in <R> whose shapes use
         @<h>: in AT18, AT21 (2) and AT47's room successor, on a card with a hot seat (`mr` has not seen the successor's shapes; the chain's shapes use @<h>): "`--hot-child <P>:<len>`";
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace (AT84
         refuses `--hot-child` there), and a card with no hot seat has
         no clause;
    6. in AT21 (2) only, "`--shapes <file>`";
    7. "…".
  - **What "…" stands for.** Exactly: the tip (`--height H --time T`);
    `--role`, typed as for any `create`; the sibling answer, as for any `create`: `--sibling` with each card of yours on these origin paths that the command does not already give and, under H-K, each card of another set that holds a child of <P> (the History bullet above), or else `--no-other-cards-on-these-paths`; each kept seat's `--keys @<i>=KEY` unless the predecessor's Pubkeys TLV keys it (a card `create` made has none): on a carry-over successor, its key at its unchanged path (its mk1 plate from the kit, or the record its signer exports there; for a kept hot seat, the record the hot device exports at the hot-seat path, since a kit that lists the hot parent holds no mk1 plate for it, SPEC:14671-14676); on a room successor, its key exported at its new path (the export AT76 asks for in AT18 and AT47, and "a new key export for every other holder" in AT21 (2)), and, where part 6 did not print, its template with the table flags a template takes (`--slots` or `--preset`, and its epoch, delta and anchor flags), or `--shapes`; in AT21 (2), the new person's seat's `--keys @<s>=KEY`, the new root's child at <L+> exported at seat @<s>'s path at round 0; when part 5 printed, the hot child's
    source that the clause's source line names; and, for a new ordinary
    seed whose words the runner holds, that seed in `--seeds`, which
    agrees with its `--word1`. Never a `--replace`, a replaced seat's
    `--keys` or `--word1`, a hot flag, `--retire-child`, `--room`,
    `--root`, `--root-first-card` or `--seat-map`. A room successor's template is typed in card seat order (its numbering the identity), so that the command's `@<i>` are card seats.
  - **Source lines.** The row's hot line ends with its clause's source
    line, which says where the parent seed or the new child comes from:
    - H-K: "with seed <P> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>) and
      `--hot-parent-passphrase`", ending ", and `--hot-parent-fp <fp>`,
      seed <P>'s master fingerprint" when <P> fills a seat of the card, then "; give every card of another set that holds a child of <P> as `--sibling`: the new child must sit above that set's children too";
    - H-S: "with seed <P'> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>),
      `--hot-parent-passphrase` and `--hot-parent-fp FP`, FP seed
      <P'>'s master fingerprint"; in the new-root form, when the new
      root fills @<p>, instead: "seed <P'> is the new root's child:
      `create` derives it; give no seed and no records for it";
    - H-N: "with seed <P'> in `--seeds`, listed in your creator role, or
      with the new child's `--hot-record`, `--hot-key` (its records at
      the four account paths and at the new round's hot-seat path
      <path>) and `--hot-parent-passphrase`". It never prints
      `--hot-parent-fp` (<P'> fills no seat), and <P'> is never a root's
      child, in the new-root form too (T11m, SPEC:21817-21822: a root
      makes only letters a non-hot seat takes);
    - H-R: "with seed <P> in `--seeds`, or with that child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>) and
      `--hot-parent-passphrase`", ending ", and `--hot-parent-fp <fp>`,
      seed <P>'s master fingerprint" when <P> fills a seat of the card.
  - **Why `--word1` is always printed.** A `--replace` seat whose letter nothing names is refused (AT88). `--word1 @<i>=WORD1` names the new letter whatever the
    seed's source. Beside that seat's seed in `--seeds`, a new root's
    child that derives the seat's key, or the same letter in
    `--seat-map`, it agrees and passes (`check_word1`,
    `crates/mr-codec/src/seeds.rs:1632-1660`).
  - When <R> is empty in `lost-or-stolen`, no command prints.

**Why O1 was needed.** R-Q8's "fresh room" conflicted with carrying
shapes over (R-Q7). S_total multiplies e in every member's chain
(SPEC:12470-12474), and the formula is frozen per version
(SPEC:10948-10953). If the successor gets more room by raising S_total,
every member of epoch ≥ 1 of every shape moves. Epoch 0 does not move
(c = 2σ), so a "carried" shape would be identical in epoch 0 and
different in every later epoch. The only other fix is a chain offset,
which is the draft's chain base b, and the owner dropped that (R-Q2).

### 2.2 The room signal and the gate

- **Room > 0 is the "may have addenda" signal** (R-Q4). No new flag bit
  is used. Room is S_total − Σ S_k (SPEC:10243; computed at
  `crates/mr-codec/src/header.rs:1160-1168`). It is 0 on any card without
  the shape-table flag. `--room 0` means "never addenda" (R-Q4).
- Wherever a card with room > 0 is shown (`decode`, `verify`, `member`,
  `address`, `current`, `export`, and every kit's notes), `mr` prints a
  line that begins "this set may have addenda" (R-Q4; text AT1, and AT2
  on an addendum with room left).
- **The `--kits-updated <digest>` gate** (R-Q4, R-Q5, D). `member` and
  `address`, in every hand-out form (everything but `--for-spend`),
  refuse every member of an **addendum** or a **successor** unless given
  `--kits-updated <d>`, where d equals the digest of the card being read.
  Any other value is refused, and the refusal names the card's digest.
  The gate is a typed confirmation, not a check (the same character as
  DRAFT:893-901): `mr` keeps no state, so the flag is needed on every
  hand-out. `create` prints no address for an addendum or a successor;
  it prints only the command to run once every kit holds the card, and no
  kit sheet or kit note ever prints `--kits-updated` pre-filled (owner
  2026-10-12, O8). `current` answers as usual and adds that a hand-out
  will need `--kits-updated`. The refusal is AT3 and `create`'s line is
  AT4. Both say the flag is typed only after **every holder has
  confirmed** that `verify --digest` passed at their kit, not after
  mailing (walk J-B5).
- **No gate on `export`** (owner 2026-10-13, on review r1's
  recommendation). `export` takes no `--kits-updated`, because it hands
  out nothing: every `importdescriptors` entry it prints is written with
  `"active": false` (`crates/mr-codec/src/export.rs:90-99`), and Bitcoin
  Core's `getnewaddress` and `getrawchangeaddress` draw only from active
  descriptors (RPC `importdescriptors`, field `active`: "Set this
  descriptor to be the active descriptor for the corresponding output
  type/externality", default false). It is also the heir's tool, and the
  spec's rule is that `export` and `--for-spend` never block recovery
  (SPEC:24966-24968, "recovery never blocking on it"). Instead, when any
  card given to `export` is an addendum or a successor, it prints AT75
  once, after AT13 and before its calls. AT3's watch-only sentence says
  the same.
  - **J1 spec item** (owner 2026-10-13): SPEC:21135-21136's parenthesis
    "(whose descriptors a watch-only wallet imports and hands out from;
    …)" overstates what the build does; the J1 spec corrects it to
    "(whose descriptors a watch-only wallet imports, inactive, to watch;
    …)", keeping its citations, and the J1 build-impact note carries it
    as a numbered item (its FU line `owed-to-build`).
- **Registering to sign is not a hand-out** (owner, walk J-C5 = A). A
  co-signer who must register a successor or an addendum on a signer
  runs `mr member <card> … --for-spend --as policy`, which the gate does
  not cover, so the co-signer never types back a digest they did not
  check. Funds on the new card already show that the creator passed the
  gate. The cost, accepted with A: a signer so registered can show the
  card's receive addresses. **Checked against the code (walk J-C5):**
  `member` accepts `--for-spend --as policy` today. Its only form
  refusal under `--for-spend` is `--as md1`
  (`crates/mr-cli/src/member.rs:84-88`), and the policy branch prints
  "policy (for registration on a signer holding seat @<i>):"
  (`member.rs:445-447`). Test `jf8_d_r8_23_for_spend_names_its_own_policy_map_run`
  (`crates/mr-cli/tests/jf8_d_items.rs:295-328`) runs it, exit 0, output
  containing "policy key @"; nextest run 2026-10-12: PASS. The run needs
  `--epoch`, `--slot`, `--height`, `--time` and keys (`member.rs:37-46`,
  `crates/mr-cli/src/handout.rs:15-21`); a co-signer lacks the epoch
  and slot. So J1 adds no flag. It adds: (1) the J1 spec states that the
  gate (and the retired-card refusal, §2.4) never applies to
  `--for-spend`, `--as policy` included; (2) `create` for an addendum or
  a successor prints, for each shape and each seat, the filled
  registration command (AT5), and the co-signer's kit note repeats it;
  (3) AT3 points a co-signer to it.

### 2.3 Wire sketch

**R-Q6: the version stays 0.** The flag positions do not move. Cards with
both flags at 0 keep their bytes, set ids, digests and display ids (C,
and a J1 test obligation). So the signet test cards are **not** re-made
for J1, as long as J1 keeps that property.

Current grammar (SPEC:10262-10272):

```
header: version 3 bits = 0
        card flags 8 bits: horizon, successor(0), addendum(0), shape-table, bundle,
                           path-convention, rounds, seat=letter
        horizon 5 bits + floor flag(0)        iff horizon flag
        K−1 3 bits, S_total−1 8 bits          iff shape-table flag
        shape block ×K (fields a … l)
        m−1 5 bits, seat map 4 bits × m       iff seat=letter clear
        bundle list, purpose number, rounds   as today
```

J1 grammar (owner 2026-10-12, O3, O4; new lines are marked `+`, changed lines
are marked `~`):

```
header: version 3 bits = 0                                   (unchanged)
        card flags 8 bits: horizon(0), successor(1), addendum(2), shape-table(3),
                           bundle(4), path-convention(5), rounds(6), seat=letter(7)
                                                             (positions unchanged)
        horizon 5 bits + floor flag(0)        iff horizon flag   (floor stays reserved, D)
      + successor link                        iff successor flag:
            pred_digest   64 bits             the predecessor's card digest (D)
            pred_set_id   64 bits             the predecessor's set id (O3)
      + addendum link                         iff addendum flag:
            parent_set_id 64 bits             the parent's set id (D)
            σ_base        8 bits              first chain slot this addendum uses, 1 … 255:
                                                  the chain's next free slot, computed by create (C1)
            n_new         5 bits              seats this addendum adds, 0 … 31
        K−1 3 bits, S_total−1 8 bits          iff shape-table flag
      ~                                       (the addendum flag requires the shape-table flag)
        shape block ×K
      ~   fields (j) n_k−1 and (k) mapping    iff k ≥ 1 OR addendum flag
        m−1 5 bits, seat map 4 bits × m       iff seat=letter clear
        bundle list, purpose number, rounds   as today (path convention required on both new kinds)
```

Why this placement: SPEC:10505-10507 says "v1 keeps the flag positions so
that a later decoder can share v1's parser up to them". Putting the link
fields straight after the horizon field means a decoder knows the card's
kind, and for an addendum its σ_base, before it reads any shape.

**Addendum semantics** (owner 2026-10-12, O4):
- Member (e, s) of addendum shape k uses `c = 2·(S_total·e + σ)`, with
  σ = σ_base + Σ_{j<k} S_j + s.
- The new seats are card seats m_a − n_new … m_a − 1, where m_a is the
  addendum's m: written in the seat map, or under seat = letter taken as
  1 + the highest card seat any shape maps (the K ≥ 2 rule,
  SPEC:10298-10299).
- The addendum's seat map, rounds field and purpose number cover every
  card seat 0 … m_a − 1. For the parent's seats, they repeat the parent's
  values, so the addendum alone derives every member of its own shapes.
  When the parent is given, `mr` refuses any value that differs from it.
  The addendum's new seats get round 0 (review r2 I-B; owner
  2026-10-13). `--round` is not taken with `--addendum-to` (the argument
  parser refuses the pair, exit 2): the parent's seats repeat the
  parent's rounds and the new seats are round 0, so there is nothing to
  type (owner 2026-10-13).
- A horizon on the addendum must equal the parent's (absent if the
  parent's is absent).
- Shape 0 of an addendum carries an explicit mapping, because it need not
  use seats 0 … n₀ − 1.

**Successor semantics** (owner 2026-10-12, O1, O2):
- Shapes are listed in σ order, first the base card's, then each
  addendum's, in σ_base order. Since σ_base is the chain's next free slot
  (§2.1, review r1 C1), this keeps every shape's σ.
- A carry-over successor writes the predecessor's S_total.
- A shape is **carried** when it uses no **changed seat**: a seat whose
  letter or round differs between predecessor and successor.
- A replaced seat with a new seed also gets a new round, above every
  round that seat had anywhere in the chain (O2). The reason is that
  without it, the old and new mk1 plates of that seat share an origin
  path and a template-id stub, and on a card without fingerprints nothing
  tells them apart (SPEC:10173-10178, 10342-10350).

**Canonical form rewrite** (replaces SPEC:10307-10309 rule 1, and adjusts
rules 2 and 5). Owner 2026-10-12, O4 (§2.3 as written); the exact list
is the J1 spec's:
1. Refused: the successor and addendum flags both set; the floor flag set
   (text unchanged: "malformed: reserved flag set on a v1 card"); the
   addendum flag without the shape-table flag; either new flag without
   the path-convention flag.
2. Rule 2 applies to an addendum with σ_base + Σ S_k in place of Σ S_k.
   Its "K = 1 and S_total = S_0" clause does not apply to an addendum,
   because the shape table is mandatory there. σ_base = 0 is refused.
5. On an addendum, rule 5 ("a card seat … that no shape uses") applies to
   the new seats only.

Chain-wide checks, run when `mr` is given the chain (owner 2026-10-12,
O5): the live chain is capped at 8 shapes, 32 card seats and 16 letters,
and `create --addendum-to` refuses past them; canonical rules 4, 8 (the
hot seat in exactly one shape), 10 (equal B_k) and 11 (TLV entries) apply
across every live card. A parent value that an addendum repeats
differently is also refused. `create` refuses an addendum that would
break any of these, so that a successor can always absorb (R-Q8).

**Contiguity check** (review r1 C1; owner 2026-10-13; it replaces the
first draft's "overlapping σ ranges are refused", which it covers). With
the chain given, `mr` orders each live base card's addenda by σ_base and
computes each one's expected slot y: Σ S_k of the base card for the
first, then the previous addendum's σ_base + its Σ S_k. An addendum
whose σ_base x differs from y fails it, with AT74: x > y means a card
using slots y … x − 1 was not given; x < y means two addenda were each
made without the other (a false `--no-other-addenda`). Where it applies:
- `create --addendum-to` computes σ_base as the next slot, so its own
  card always passes; it runs the check over the cards it was given and
  refuses on a failure (AT74), before anything else of the chain-wide
  checks.
- `create --supersedes` runs it over the chain given. A carry-over
  successor refuses on either failure (AT74): it never absorbs a chain
  whose σ ranges are not contiguous from 0. A room successor carries
  nothing, so it refuses only x > y (a card not given, whose funds it
  would not sweep) and, on x < y, prints AT74 prefixed "warning: " and
  goes on: it is the way out of two overlapping addenda.
- `member` and `address` in hand-out forms, `verify` and `child --check`
  refuse on a failure (AT74), exit 1.
- `export`, `member --for-spend`, `decode`, `current` and `mr
  lost-or-stolen` never refuse on it: they print AT74 prefixed
  "warning: " and go on, reading every card given (recovery never
  blocks, SPEC:24966-24968).

**Identity** (C, given the grammar above):
- **Set id.** The preimage B (SPEC:10331-10336) re-encodes the header
  with four flags cleared and their fields omitted. The successor and
  addendum flags are not among those four, so they and the new link
  fields **stay in B**. So a flags-0 card's B is bit-identical to today's;
  a successor's set id differs from its predecessor's; and an addendum's
  set id is its own.
- **Digest.** H is "every field present on the card in header order"
  (SPEC:11413-11415), so the digest covers the link fields with no change
  to its formula.
- **Display ids.** The B_k formula (SPEC:10337-10341) is unchanged. A
  carried shape keeps its display id when its P_k is unchanged (C). An
  addendum's shape 0 uses its written mapping in B_k.
- **Size.** 128 extra bits for a successor (O3) and 77 bits plus shape
  0's mapping for an addendum.
  Chunking applies as usual.

**Rewritten rules.** For each, the current text, then the replacement
(P, wording for the J1 spec):

- **Version rule.** SPEC:10492-10507 currently reads: "Two presence flags
  are reserved for card rotation, an open design deferred to
  `design/DRAFT_refugium_rotation.md` … Each **must be 0** in this
  version … **A later version that defines either flag writes a new
  version value** (r18 M1) … The fields such a flag would introduce are
  defined only by the later version, **in an order that version
  defines**". Replacement: "The successor and addendum flags are defined
  within version 0 by fold J (owner, 2026-10-12, Q6 'A': version stays
  0), with the link fields above. The floor flag (the bit after the
  horizon) stays reserved and must be 0; a card with it set is refused as
  'malformed: reserved flag set on a v1 card'. A later version that
  defines the floor flag writes a new version value." Consequence (C): a
  fold-I build reads a J1 card as "malformed: reserved flag set on a v1
  card". The owner accepted this with Q6 ("We've never made a card before
  in real life"); README "Install / update" covers reinstalling.
- **Versioning freeze list.** SPEC:10973-10974, "the two reserved
  presence flags, which must be 0", becomes "the reserved floor flag,
  which must be 0; the successor and addendum link fields, their order,
  widths and meaning".
- **Canonical rule 1.** SPEC:10307-10309, "1 successor, addendum or floor
  flag set", becomes rule 1 as listed above.
- **One card per seed set.** SPEC:12366-12375 currently reads "P: **One
  `mr1` card per seed set** (fold I … addendum cards are fold J's) … A
  card is fixed for the life of its set: a change to **any card byte, or
  any key** … makes a **new set**, and `create` refuses a new set on keys
  that another set uses". Replacement: "P: **One live chain per seed
  set**: one base card (the first card or its live successor) and that
  card's addenda. An engraved card never changes. A change to any card
  byte or key is made by an addendum (adding shapes or seats; funds stay)
  or a successor (replacing seats, or a full move), or else it makes a
  new seed set. `create` refuses a new set on keys that another set uses,
  except an addendum on its parent chain's keys and a successor on its
  predecessor's carried keys." The harm sentence stays as it is.
- **The slot table.** SPEC:12479-12484 currently reads "**The slot table
  is fixed for the life of the set.** … A new slot needs a new set on new
  origin paths … (A successor on the same accounts is deferred to
  `design/DRAFT_refugium_rotation.md`.)". Replacement: "Each shape's slot
  table, and S_total, are fixed for the life of the chain. New slots come
  from the room, through an addendum. Only a room successor (a full move,
  §4) changes S_total."
- **Deferral pointers.** SPEC:12441-12442 and §5d (SPEC:19433-19442) are
  replaced by pointers to the new successor and addendum text.

### 2.4 Reading a chain

- **Giving the chain** (owner 2026-10-12, O7): every verb that reads a card takes
  `--card <mr1>`, repeatable, for the other cards of the chain. These are
  `decode`, `verify`, `member`, `address`, `current` and `child --check`.
  `export` already takes `--card` for bundle cards (SPEC:25753-25762) and
  recognises chain links among them.
- **Live card** (R-Q5, C): among the cards given, the base card that no
  given successor names (by `pred_digest`), plus the addenda that name it
  (by `parent_set_id`).
  - **Retired**: a base card that a given successor names, and every
    addendum whose parent is retired. An addendum is matched to its
    retired parent by the successor's `pred_set_id` (owner 2026-10-12, O3), or by the
    parent card when it is given.
  - **Refused**: two given successors that name one card ("two successors
    of card <d>: …"; C, from "one live chain per seed set").
- **Linked** (review r1 I5; owner 2026-10-13). A card is linked to the
  cards given when it is reachable from a given card through
  `pred_digest` and `parent_set_id` links over the cards given, in either
  direction and over any number of links. So `verify ADD --card FIRST
  --card SUCC` links ADD (an addendum of SUCC, the successor of FIRST) to
  FIRST. It is never a check of the new card against one given card
  alone. A card
  that is not linked is refused by `verify` with AT12's refusal, in one of
  two forms: it names a card or set (its `pred_digest` or
  `parent_set_id`) that was not given; or it names none (it is a first
  card).
- **Hand-out refused on a retired card** (R-Q5). Given the chain,
  `member` and `address` (hand-out forms) on a retired card refuse
  (AT6). A card read alone cannot be known to be retired; the kit label
  carries that (§2.6 step 4). Two successors of one card: AT7.
- **Heirs** (R-Q5): `export` scans every given card, retired ones
  included, so it finds late deposits to a retired card. Its output names
  the live card and marks each retired card and each carried shape.
  `export` is the heir's tool: it prints watch-only descriptors and the
  `scantxoutset` calls that find funds. A co-signer never needs it (walk
  J-C4; the role pages, §5.1).
- **Report** (R-Q7): `decode SUCCESSOR --card PRED` and `create` for a
  successor print one line per shape, AT8 (carried) or AT9 (swept).
- **Which shapes a seat sits in** (walk J-C2). **Checked against the
  code:** `verify` does not say this today. Its seat lines are "seed <L>
  → seat @<i>" (`crates/mr-codec/src/seating.rs:428-436`) and "record <k>
  → seat @<i>, sc:…" or "seat @<i>: filled by …"; its only per-shape line
  is "shape <k>: own wallet: …" (`crates/mr-cli/src/verify.rs:646-653`).
  The literal stdout of `verify --keys` on a one-shape card,
  `VERIFY_J1_STDOUT` (`crates/mr-cli/tests/fi4_shapes.rs:1280-1289`,
  test `fi_verify_one_shape_card_output_byte_unchanged`, nextest
  2026-10-12: PASS), has no seat-to-shape line. J1 adds AT11: for each
  seat a given seed or plate fills, "seat @<i> (letter <L>): sits in
  shapes <list>". Given a successor and its predecessor (`verify NEW
  --card OLD`), it adds AT12: that NEW belongs to OLD's set, and per
  filled seat whether it is still live on NEW. A co-signer who cannot
  reach the creator asks the heir (walk J-C2; kit note AT52).
  **AT11's and AT12's per-seat lines need the seat filled** (review r1
  I4): `verify` prints them only for a seat that a seed (`--seeds`) or a
  plate or record (`--keys`) given to the run fills; a run with neither
  prints AT12's link line and no seat line. So every text that asks a
  holder to check their seat on a new card prints the co-signer form
  with `--seeds` and `--keys` (AT53, after the kit notes' check line,
  `crates/mr-codec/src/kits.rs:2635`).
- **An empty shape is not a reason to destroy anything** (walk J-C1).
  `mr` never sees a balance: `export` prints `scantxoutset` calls that
  the user runs (`crates/mr-cli/src/export.rs:3530`). So on a card with
  room > 0, and on any chain given with a successor, `export` prints
  AT13 before its calls, and every kit's notes carry AT54.

### 2.5 The stub check across a chain

A seat's mk1 plate carries the stubs of the shapes that used the seat
when it was minted (SPEC:10342-10350). A plate minted for the first card
carries none of an addendum shape's stubs, so the addendum read alone
fails the stub check for every parent seat. Ruled (owner 2026-10-12,
O6): the stub
check runs chain-wide, and a plate passes when it carries any stub of
any shape of any card given to the run, retired cards included (review
r1 I8; owner 2026-10-13: a retired card's dropped shape may still hold
funds, and its plates must still seat, as SPEC:10175-10177 does for
shapes). The surplus-plate test likewise sets aside only a plate that
carries no stub of any shape of any card given. An addendum verb given a
parent-seat plate without the parent card refuses (AT10). New seats'
plates are minted with the stubs of the shapes that use them. The
template-id stub pin (SPEC:10180-10188) still holds; its rationale
sentence, which names DRAFT, is reworded to cite fold J.

### 2.6 The retirement rule and the order of an addition

**Addendum** (R-Q4, R-Q5; steps P):
1. Engrave the addendum and mint the new seats' plates (ms1 for each new
   seed, mk1 per kits by role, SPEC:14657).
2. Put the addendum and its plates in **every** kit. At each kit, run
   `mr verify --digest <d>` and `mr verify --keys … --card <parent>`, add
   the kit's "set id"/"card digest" lines for the addendum, and write a
   journal entry (§5).
3. Only then take addresses from the addendum, with `--kits-updated <d>`.

The parent's funds are not touched.

**Successor** (R-Q2, R-Q5, R-Q7; steps P, built on SPEC:12388-12416):
1. Engrave the successor. Mint plates only for changed seats. On a chain
   with a root-made seat, the move check T21 runs first, before the
   successor (or an addendum) is engraved or anything is deposited
   (owner 2026-10-12, O24; §3.3).
2. Put the successor and the new plates in every kit, with
   `verify --digest` and `verify --keys` at each, the new lines made
   current, and a journal entry.
3. Only then hand out from the successor (`--kits-updated`). Sweep every
   funded member of each **swept** shape of the predecessor and its
   addenda into the successor's shape of the same display id, taking
   destinations from `mr address SUCC --kits-updated <d>`. Carried shapes
   are not swept. Urgent cases (theft) follow J3's destination rule
   instead (§4.3).
4. Keep the predecessor, its addenda and their plates (the replaced
   seed's plates included) in every kit, labelled with AT14.
   The usual end condition, "until `mr export` on it finds nothing"
   (SPEC:12409-12416), never ends here, because a carried shape's funds
   are the successor's and the old card finds them too (C). So the
   condition counts swept shapes only.
5. Until step 2 holds, a §7a migration of a swept shape stays inside the
   predecessor's set, never moving into the successor (C, the lesson of
   DRAFT r17 I2, DRAFT:27-29). A compromised seat follows J3 instead.

The second lesson kept from DRAFT r17: the old seat's plates stay in
kits, labelled, and `verify --keys` on the successor is given the chain,
so the old plates are not flagged as surplus (DRAFT r17 M1, DRAFT:30-32).

---

## 3. J2: changes after the first card

### 3.1 New seats and seeds on an addendum (R-Q3, R-Q9)
- New seats are filled by **ordinary seeds**: own entropy, own ms1 plate
  ("Making a lettered seed", SPEC:13592). A new heir's seed gets the
  usual heir-plate check (SPEC:18941; PROC §5.3), run at the addendum's
  sitting.
- A new seed's letter must be **fresh** (§3.2). This holds for a seed
  whose letter its holder cannot change, too: a co-signer's or heir's
  own seed at a letter the chain already names is **refused**, not
  warned, and the holder makes a new seed with a free letter (owner
  2026-10-12, O21; F3 §2.5, F3:327-365, only warned). Refusal AT15; it
  lists the free letters as word ranges (AT16, walk J-F3).
- **A root cannot make the new person's seed** (owner, walk J-B1 = A;
  Q9 stands). The owner's instinct was "get the next letter from my
  root key". The root's mask is fixed in its words (SPEC:13730-13739),
  so `mr child` cannot make a letter outside it, and today it refuses
  with only "this root's mask does not list <L>"
  (`crates/mr-cli/src/child.rs:106-110`). AT20 extends that refusal,
  and AT21 (`--root` with `--addendum-to`) names both ways out (walk
  J-B2): (1) an ordinary seed via the addendum, recommended for one
  person, funds stay; (2) a new root via a room successor (§2.1, a full
  move) that replaces every root-made seat with the new root's children
  (O22), gives every other seat a new round and sweeps every shape; its
  `--shapes` file adds the new person's seat, filled by a child of the
  new root, since `--root-first-card` makes the successor the new root's
  first card (SPEC:14036-14043; review r2 I-C). Reserving spare mask letters at `mr root`
  (option B) was declined.
- An addendum seat may also
  be filled by an existing seed only where today's `create` allows that,
  and `create` allows two seats of one seed only in `upgrade` (SPEC:21674-21675).
  So in practice every new seat gets a new seed (C).
- The new plate is recorded in the journal (R-Q9).
- `create --addendum-to <live card>` needs the keys of every seat its
  shapes use (as today, SPEC:21681-21714). It needs every existing
  addendum of the parent, given with `--card`, or the attestation
  `--no-other-addenda`. This follows the sibling question's pattern
  (SPEC:22428-22433) (owner 2026-10-12, O7).
- **After the run** (walk J-B3, J-B4, J-B5): `create --addendum-to` ends
  with AT32, a pointer to the procedure "Adding a person (addendum)"
  (§5.1, AT58). That page lists the kits to update by holder and
  letters, has `verify --digest` run at each, gives the phone call
  script (AT59) for a holder reached by mail, and the journal entries
  "mailed" and "confirmed" (AT69). `--kits-updated` is typed only after
  every holder confirmed (AT3, AT4).

### 3.2 Replacing a seat (R-Q7, R-Q10)
- `create --supersedes <live card> --card <each addendum> --replace @i …`
  (names: owner 2026-10-12, O7). A replaced seat keeps its card seat number, so nothing
  is renumbered (C). It gets:
  - for a stolen or departed holder, a **new ordinary seed with a fresh
    letter** (R-Q10), and a round above every round the seat had in the
    chain (owner 2026-10-12, O2);
  - for a privacy-only change, a **new round on the same seed** (R-Q7).
    The letter stays, because the seed is the same.

  Both are `--replace @i`; `create` tells them apart by the seat's
  letter (the hot seat is always a new child, of the seed that fills its
  parent's seat on the successor, §2.1) and
  prints which it read (§2.1, AT77), and computes the round
  (§2.1).
- **Keys for a replaced seat** (review r1 I2, I6; owner 2026-10-13).
  `create` takes every replaced seat's key at its new path; it never
  derives a cold seat's key from words (SPEC:21694-21698). A new seed is
  loaded on a clean signer (never one that was at a theft's scene), its
  key exported at the new path and given as `--keys @<i>=KEY`; its letter
  is read from the seed itself in `--seeds` where the runner holds its
  words, else from `--word1 @<i>=WORD1`, WORD1 its first word (§2.1).
  A privacy replacement's key is exported from the seat's own signer at
  the new path. The hot seat's key is derived from its new child, never
  given (§2.1). AT18, AT78 and AT47 print AT76 per changed seat before
  the command (§2.1). The **"Replacing a seat" page** (J2's procedure
  page, §5.1) opens with AT78: a static page cannot know the paths, so
  it says how to get them from `create`, which prints AT76 per changed
  seat whenever a changed seat's key is missing or at another path,
  before today's no-key or path refusal (SPEC:21683-21684, 21708-21710).
- **Fresh** means a letter that no card given to `create` names, in a
  seat map or a bundle-list entry (owner 2026-10-12, O11). Kits keep the whole chain
  (R-Q5), so the old seed's plates are still there, and a fresh letter
  keeps every plate unambiguous (R-Q10). A replacement seed brought by
  its holder with a fixed letter is refused at a used letter (owner
  2026-10-12, O21; §3.1).
- **Choosing the fresh letter** (walk J-A3, J-F3). `create` does not pick
  it: the person making the seed does, by word 1 ("Making a lettered
  seed", SPEC:13592-13594). Every text that asks for a new seed prints
  the free letters as word ranges (AT16; a letter L is BIP-39 words
  128·L … 128·L + 127, SPEC:82-83). A signer that makes its own words:
  check word 1 and generate again if it falls in a used range; a signer
  one types words into: choose word 1 from a free range (AT62). Skipping
  this loses nothing, because `create` refuses a used letter (AT15).
- Letter A is available to an ordinary seed when it is fresh. The
  successor command's letters step skips it where a new root may make
  the new seeds (AT21's option (2); AT47's root line), and in AT47 takes
  it only when B … P cannot cover them, dropping the root line (§2.1
  "The successor command", Letters). On a root
  card it is labelled "seed A (your own seed, not a root)" (PROC:636-640).
- The successor's seat map points the seat at the new letter, so the
  seat=letter flag clears whenever the map stops being the identity (C).
- A replaced heir's new seed gets the heir-plate check (FU topic 4).
- **Letters exhausted** (R-Q10, default): when no fresh letter is left
  (16 letters, A … P; SPEC:82-83), `create` refuses with AT17. It says
  that retired seats' letters stay used (walk J-E7). What may carry into
  the new set is open: O28 (§7.3).
- **No room** (walk J-D1, J-D2). `create --addendum-to` refuses when the
  new shapes need more slots than the chain has left, or would pass the
  chain's 8 shapes (O5). AT18 explains room in one line, gives the slots
  needed and left, and leads with "you do not need a new wallet": the
  room successor (§2.1) and its exact command, then the second way out,
  a new seed set.
- **A new first card from the same seeds** (walk J-D3). A new first card
  at round 0 from the seeds of an existing set repeats that set's keys.
  **Checked against the code:** `create` catches this statelessly only
  when the old card is given as `--sibling`. The sibling question is
  mandatory, but `--no-other-cards-on-these-paths` answers it with no
  check (`crates/mr-cli/src/create.rs:1908-1911`). Given the old card,
  the (letter, origin path) test refuses (SPEC:22434-22441, 22452-22454):
  tests `m13a_create_one_card_per_keyset` ("this card's seat @0 collides
  with set ") and `m13a_create_sibling_collision_test` ("(the same seed
  letter at the same origin path)") in
  `crates/mr-cli/tests/m13a_create_sibling.rs:88-154`, nextest
  2026-10-12: 3 run, 3 PASS (with `m13a_create_flag_sibling`). A false
  attestation is not caught. So the warning lives in text: AT18 and
  AT17 end with it, and the `--room` help (AT19, its "(a room successor;
  never a new first card …)" clause, added by review r1 I9) and the
  manual's new-set entry say it. No new `create` line (it would print on every
  honest first card).
- **`--room` help** (walk J-D4): AT19 states the trade-off; the owner
  would keep the default 16 "unless I had a very good reason".
- **Several seats at once** are allowed. A stolen root replaces every
  root-made seat in one successor (R-Q12), with ordinary seeds or with a
  new root's children (owner 2026-10-12, O22; §3.3).
- **Grind tags** (D): seat and letter grinding tags stay a separate spec
  after J (SPEC §9 Q30). The design records that a replaced seat redoes
  its grind, and so does each new addendum seat.

### 3.3 Roots after the first card (R-Q9, R-Q11)
- **The root stays "first card only"** (R-Q9). Combining `create --root -`
  with `--addendum-to` is refused, with no override (C, from R-Q9).
  **A new root at a successor** (owner 2026-10-12, O22; F3 owner call 2):
  `create --supersedes … --root -` is allowed **only** when the successor
  replaces **every root-made seat** of the chain (R-Q12's stolen or lost
  root, "effectively a new seed set"). It is then that new root's first
  card, so `--root-first-card` is required as usual (R-Q11), and T10
  runs (below). Its children take fresh letters (O11), never a letter the
  chain names, and the old root's letters stay retired. Every other
  `--root` with `--supersedes` is refused, with no override: a successor
  that keeps any root-made seat takes ordinary seeds. The same old root
  is never given again (R-Q9; F3 owner call 3). Refusals: AT21 on an
  addendum (with walk J-B2's two ways out); AT22 on a successor that
  keeps a root-made seat. AT22 gives the reason (owner, walk J-F4 = A;
  O22 stands): the owner's first reaction was "That would surprise me. I
  would wonder if that refusal is wise or not", so the refusal says that
  a new root for some seats leaves two root plates to guard.
- **`--root-first-card`** (R-Q11). `create --root -` refuses unless
  `--root-first-card` is typed. This is a confirmation, not a check.
  The refusal (usage class, new T-number) is AT23 and the `--help` is
  AT24. F3's own help text for the flag (F3:384-394, "I attest that no
  card made with this root on this network has ever held funds or been
  handed to anyone …") is the alternative wording (§7.2).
  - **T10 returns, beside the flag** (owner 2026-10-12, O23; F3:394-401).
    `create` refuses, with no override, a root any of whose children's
    fingerprints is a seat's on any card, md1, key or seed given to the
    run. These include every sibling card, which the mandatory sibling
    question supplies, and in a successor run the chain's cards. Fold I
    dropped it (SPEC:14399-14401); today's T5 refuses only a root that
    itself fills a seat (SPEC:14069-14072). T10 runs before the sibling
    collision test, as in F3's order of the run (F3:451). It catches the
    usual false attestation: the old root given again on a set whose
    cards are given. Refusal AT25, from F3:395-399.
  - **The attestation is printed back** in `create`'s report (owner
    2026-10-12, O23): AT26.
- The root-plate note's "never give it to `create` after this first
  card's sitting" (SPEC:13939-13942) and the label clause
  (SPEC:14092-14097) stay. Their "residual risk is fold J's" parenthesis
  becomes a pointer to `--root-first-card`.
- **The report line** "root <n> has now made letters <list>; it makes no
  other card" (SPEC:21867-21868) stays, since it is still true.
- **`mr child --check` on a successor** whose root seats were partly
  replaced (owner 2026-10-12, O13): it passes when every root letter
  still on the card matches, and prints AT27 for each mask letter that
  is not. The successor's kit notes
  carry the root rehearsal line, naming the successor.
- **The move order's root clauses (T21).** In a successor, the root plate
  is kept while any card of the chain, retired cards still holding funds
  included, uses a seed it made. This is the existing "kept while any
  card uses its seeds" (SPEC:18992) read over a chain (C). The later-card
  line (SPEC:21938-21941) becomes: "later cards are addenda or
  successors, with ordinary seeds; root-made seeds stay ordinary seeds
  given by their words or keys".
- **The move check T21** (owner 2026-10-12, O24; F3:475-508). This
  applies to every successor and every addendum on a chain where any
  live seat is root-made. Before the new card is engraved or anything is
  deposited, with the root plate out, `mr child --check --network <net>
  NEW_CARD --card <the chain>` must pass, under O13's rule for replaced
  letters. If it fails, a key was exported with a passphrase or from
  another seed: export it again with none and run `create` again. Then
  the root plate goes back. For a **room successor** (every seat on a new
  path), F3's step (1) applies as well. A root-made seat whose seed is on
  no signer of the creator's (an heir's, or the hot parent's) gets its
  key at the new path in one of two ways:
  - the creator takes the root plate out, runs `mr child --letters <L>`,
    loads the words on a signer at the sitting with no passphrase,
    exports the key, and wipes that signer;
  - or the heir exports the key from their own plate.

  `create` prints these clauses with the move order (AT28, AT29). Kit
  notes carry "export each root child's key with no passphrase", as
  today.
- **T12** (the later-card fingerprints note). **Correction:** the first
  draft of this note said T12's content is in B6 §8; the second said it
  is in no available source. Its text is in F3:
  - F3:142-147: on later cards `mr` cannot tell a root-mode set from any
    other, so today's `--no-fingerprints` warning stands, and the
    root-mode kit notes carry the print "later cards of this set keep
    fingerprints: `mr child` checks nothing without them, and the move
    check (T21) cannot pass" (F3's default, owner item 11, F3-calls:142-145).
  - B6 lists T12 as dropped from fold I to fold J (B6:1806-1807), and its
    first-card half is T2: a `--root` run always writes the Fingerprints
    TLV (SPEC:10361-10366; B6:421).
  - What fold J settles: a carry-over successor changes nothing but the
    replaced seats (O10), so the carried seats keep their Fingerprints
    entries (C). Chain-wide rule 11 (O5) holds an addendum to its live
    parent's entries for every seat they share (C).
  - **Ruled** (owner 2026-10-12, O25): `create --addendum-to` and
    `create --supersedes` refuse `--no-fingerprints` whenever the parent
    or predecessor carries the Fingerprints TLV, new seats included.
    `mr` can see this, because the chain is given. The root-mode kit
    notes carry T12's print (AT31). The reason: O13's `child --check` and
    T21 (O24) pass only on seats that carry a fingerprint, and a room
    successor would otherwise escape the live-chain check, since its
    predecessor is retired. One uniform rule also avoids partial
    Fingerprints TLVs within a shape. Refusal AT30.

---

## 4. J3: loss and theft

### 4.1 The approved threat table (R-Q12, R-Q13 revised, "treat all losses the same")

Assumption (R-Q12): **a thief can spend even when a passphrase protects
the item.**

| item | **stolen** | **lost** |
|---|---|---|
| card copy, or an mk1 plate copy | documentation only (privacy: it shows the template, and with Pubkeys or an mk1 plate, xpubs and balances); an optional successor with new rounds for the exposed seats | **urged to treat as stolen**; the user decides |
| ms1 seed plate | **urgent** successor for that seat; sweep the shapes that use it | **urged to treat as stolen**; if the user declines: a successor when convenient |
| a signer holding a seed (the creator's or anyone's) | **urgent** successor for that seat; sweep the shapes that use it | **urged to treat as stolen**; if the user declines: restore a signer from the seed's ms1 plate, or, for a seed a root made (the kit notes' line "root <n> made letters …" lists its letter), from the root plate on the offline computer ("Restoring from the root plate", SPEC:19045-19049; the J11 line, SPEC:21977-21987; review r1 I3) |
| root plate | **urgent** successor replacing **every root-made seat** (in effect a new seed set), with ordinary seeds or a new root (O22) | **urged to treat as stolen** (the owner's original ruling for the root), also when its whereabouts are unknown (owner 2026-10-12, O20; F3 §3.7 had made that case stolen with no option); if the user declines because it is known destroyed: re-back-up or move **now** (O27) |
| root passphrase, forgotten | n/a | documentation and a journal entry only (D; §4.4) |

**The rule** ("treat all losses the same"): for **every** lost item,
whether root plate, seed plate, signer, card copy or mk1 copy, the
procedure **urges** the user to treat it as stolen. The user may decline.
This is advice, not a refusal, so `mr` refuses nothing because of it. The
user's choice and its date go in the journal.

**Only "destroyed" is said differently** (owner, walk J-E8, J-E9). The
user names an item to `mr lost-or-stolen` (§4.5) plain when it is lost,
stolen, compromised or its fate is unknown, and `mr` urges it as stolen,
printing both branches with the recommended one first. Only an item the
user knows was destroyed takes `--destroyed`, and that is the table's
"declined because known destroyed" case. **Compromised** (a signer or
plate that may have been tampered with, walk J-A5) is named plain and
urged as stolen; the manual's entries and the verb's echo say "lost,
stolen or compromised". An item not named is presumed available, and
the verb's closing echo says so per seat (AT50).

**Compromised seed** (definition for J3, C): a seed is compromised when
its words, its ms1 plate, a signer holding it, or a root plate that makes
it is, or is treated as, in someone else's hands. A **compromised seat**
is a seat that a compromised seed fills, and a **compromised shape** is a
shape that uses a compromised seat. Shapes that use no compromised seat
are carried over by the successor (R-Q7).

Whoever holds a seed can derive its BIP-85 children. So every BIP-85
child of a compromised seed, at any application and index, is
compromised too (C; F3 §3.6, F3:567-575). This includes:
- a seed made with a signer's "derive seed" menu on a device that held
  it;
- the hot child and its cheap hot wallet, when the compromised seed is
  the hot parent (in root mode the hot parent is a root child, so a
  stolen root compromises the hot seat too);
- every other use at index 16 or higher, such as a Lightning node;
- a bundle-list account on such a seed.

So "replacing every root-made seat" (R-Q12) includes the hot seat whose
parent the root made, and the J3 procedures sweep those wallets as
well.

### 4.2 Procedures J3 adds

Each procedure lands in `PROC`-style text and in the spec's procedure
constants that `mr --help` prints (RPI). These are outlines; the J3 spec
writes the steps.

1. **"Something is lost or stolen: first steps"** (the journal's first
   page points here, AT68; walk J-A7, J-E2)
   1. Move nothing yet. Run `mr lost-or-stolen` with your kit's card and
      every other card of the set (§4.5). Its first line says whether
      this is an emergency.
   2. Read the urge text (AT67) and the two branches it prints.
   3. Decide, and write the journal entry it prints (AT46).
   4. Go to the procedure for that item.
2. **"A seed plate or signer is stolen"** (also used when one is lost and
   treated as stolen, and for the creator's stolen signer, one procedure
   per seed it held)
   1. At once, stop receiving on every compromised shape: hand out
      nothing, and label every copy of every card in the chain (AT45).
      There is no new tool flag: the label and a journal entry are the
      stop (owner 2026-10-12, O18). The walk did not show the label
      missed. **After a theft, everything stored with the stolen item
      is suspect** (walk J-A5): other seats' plates and signers kept at
      the same place are named too, as stolen; a signer from the scene
      is never used for a replacement seed, and is set aside powered off
      for inspection (AT49).
   2. Race check, per UTXO: is a path open now, or soon, on which the
      stolen key alone or with keys the thief may hold spends? `member`
      prints "key @i alone spends" (SPEC:26921-26925, 27161-27170).
   3. Move each UTXO at risk at once by a path the thief cannot use, to a
      destination under the hot-device destination rule
      (SPEC:27184-27211): (a) another card already in every kit, or (c) a
      waypoint. (b) applies later. Order: by how soon a holder of the
      stolen keys could spend, and the hot wallet first when its parent
      is a named seat, since its seed is a BIP-85 child that needs no
      other key (walk J-F1, AT40). The waypoint's seed, and every
      replacement seed made after a theft, is **new entropy**. It is
      never derived from a seed the user holds: never a BIP-85 child,
      and never a signer's "derive seed" menu on a device that held a
      compromised seed (owner 2026-10-12, O26; F3:576-590). This is
      procedure text only; `mr` cannot tell a derived seed from a fresh
      one. **Refined by owner, walk J-E4 = A:** the waypoint step states
      the requirement (fresh, derived from nothing held, never the
      phone) and lists the sources with manual pointers, rather than
      saying "by dice". The waypoint uses the fastest trustworthy
      source: a signer's own generator if that signer was never stored
      with the stolen item, else dice, coins or pills; "speed first;
      this seed is temporary". The successor's permanent seeds get
      careful physical entropy (AT60).
   - A stolen hot device or the hot parent: the new phone wallet is the
     phone's own new seed for now, never another child of the stolen
     seed (such as its next BIP-85 index); after the successor, the hot
     child the successor made: a child of the parent's replacement seed
     when the hot parent was taken, or the next child of the same parent
     when only the phone was taken (`hot`) (walk J-F2, AT61; review r2
     I-A; review r3 C-1).
   4. Make a successor replacing the seat (J2), and update every kit
      (§2.6 steps 1-2). The verb prints the fresh letter's word range,
      per replaced seat "seat @<i> (letter <L>): export its key at
      <path>" (AT76), then the one command §2.1's "The successor
      command" composes (AT47; walk J-A2-J-A4; review r1 I6); for the
      hot seat, its hot line in place of AT76. Load the
      new seed's words on a clean signer (never one that
      was at the scene), export its key at that path and give it as
      `--keys @<i>=KEY`: `mr` never derives a cold seat's key from words
      (review r1 I2; SPEC:21694-21698).
      Several seats lost together are replaced by one successor (walk
      J-A6). The replacement may be made on any signer not at the scene,
      checking word 1 against the free ranges (walk J-F3, AT62).
   5. Sweep the rest of the swept shapes into it, and the waypoint too.
   6. Retire and label the old cards (§2.6 step 4).
   7. Write the journal entries.
3. **"The root plate is stolen"** (also used when it is lost and treated
   as stolen)
   1. Every root-made seat is compromised.
   2. Run steps 1-3 of procedure 2 for every shape that uses any of them.
   3. Make a successor replacing every root-made seat, the hot seat whose
      parent the root made included (§4.1); the hot seat's new child
      comes from the seed that replaces its parent (§2.1 "The successor
      command", H-S). Its seeds are either
      ordinary seeds or a **new root's** children (owner 2026-10-12,
      O22), all at fresh letters and all new entropy (O26). A new root
      takes `--root-first-card`, and T10 and T21 run (§3.3). If letters
      are exhausted, make a new seed set instead, with a new root allowed
      as that set's first card.
   4. Sweep, retire, and write the journal entries.
   5. The old root plate, if found again, even mid-move, is still
      treated as stolen: continue the move, never give it to `--root`
      (T10 refuses it), label it "retired, compromised" and destroy it
      once every card that uses its seeds has been swept (owner's
      reasoning, walk J-E6: "found doesn't mean info wasn't stolen";
      AT63).
   6. Each holder of a replaced root-made seat gets a new kit: the
      successor and the old card (keep both, AT53), the new seed's ms1
      plate and mk1 plates, and the page for their role (§5.1). The old
      compromised plate (an heir's ms1 plate of a root-made seed, or any
      replaced seat's plate) is kept with the old card, labelled
      "retired, compromised", until `mr export` with the whole chain
      finds nothing in the shapes that used it, then destroyed and
      journaled (walk J-E5, proposed; AT64). The journal's "Retired
      material" page lists it (§5).
4. **"A card copy or an mk1 plate copy is lost or stolen"**
   1. This is privacy only: what it reveals is listed.
   2. Optionally, make a successor with new rounds on the exposed seats
      (for a card copy carrying Pubkeys, every seat).
   3. Write the journal entry.
5. **"A lost item, kept as lost"** (the user declined the urge)
   - Seed plate: re-back-up the seed, or make a successor when convenient
     (R-Q12).
   - Signer: restore a new signer from the seed's ms1 plate, or, for a
     seed a root made (the kit notes' line "root <n> made letters …"
     lists its letter), from the root plate on the offline computer
     ("Restoring from the root plate") (today's routes; review r1 I3).
   - Root plate: the procedure urges again (R-Q12, the owner's original
     ruling). Only a plate known destroyed (seen to burn) should be kept
     as lost. Then act **now**, not when convenient (owner 2026-10-12,
     O27; F3 §3.7), because each root-made seed is now on one signer
     only, and until then one lost signer is a lost seat. The routes are
     §4.4's: (a) re-back-up each root-made seed's words from its signer
     as an ordinary ms1 plate, or (b) a successor now (with a new root,
     O22, if it replaces every root-made seat). Heirs export their own
     keys at any new path from their own plates. Journal entry.
   - The verb's form is `mr lost-or-stolen <card> --destroyed root`
     (owner, walk J-E8), which urges nothing and prints a guard line
     (AT44). Its echo names each seed that now lives only on signers
     (AT50, walk J-E9).
   - **A signer that cannot show its words** (walk J-E10): route (a)
     gives no plate for that seed. The procedure says so up front: make
     a successor replacing that seat now, sweeping its shapes with that
     signer while it still works (AT65). The journal records at setup
     whether each signer can show its words (AT70).
   - **A signer dies before the sweep** (walk J-E11): the user runs the
     verb again with that signer named `--destroyed signer@<i>`. The
     destroyed-carrier verdict leads per shape (AT43): still spendable,
     by whom and by which path; frozen until a height; or never
     spendable. Then it lists the sweeps of every still-spendable shape
     that used the seat, by its remaining path, then the successor. It
     mirrors the theft verdict, which says who *else* can spend.
6. **"The root's passphrase is forgotten"** (§4.4). It reuses the
   destroyed-root triage (walk J-G2): a root without its passphrase
   backs nothing, like a burned one, so the page says to run `mr
   lost-or-stolen <card> --destroyed root`, which prints J-E2's output.
   The root-mode chapter and this page open with AT66 (walk J-G1: the
   owner "never understood how the password worked").
7. **"An heir finds a chain in the kit"**
   1. Give every card with `--card` to `export`.
   2. Read which card is live, which are retired, and which shapes were
      carried.
   3. Sweep any late deposits on retired cards. Retired material may
      still hold funds: check before discarding anything (walk J-G3,
      AT56).

### 4.3 What J3 changes in existing text
- **The hot-device recipe** (SPEC:27108-27249) treats a whole card as
  compromised. It predates shapes. J3 rewrites it to work per shape
  (owner 2026-10-12, O14): a successor (J2) replaces the hot seat, the
  shapes without the hot seat are carried over, and the shape that has
  the hot seat is swept by the recipe's destination rule.
- The waypoint stays as defined in that recipe (destination (c),
  SPEC:27193-27200). J3 reuses it rather than defining a new one.
- `mr-address-compromised-shape-seats` (FU:2338-2346, batch 1 item 5)
  fixes `address --compromised` on shapes k ≥ 1. J3 builds on batch 1.

### 4.4 Lost root passphrase (D: documentation and journal only)

Nothing recovers the passphrase (SPEC:19279-19284). The signers still
hold the seeds. J3 replaces the "a later version of `mr`" sentence with
two documented routes. Neither needs a new mechanism. The order is (a)
first, where the signer shows its seed's words, else (b) (owner
2026-10-12, O15):
- (a) Where a signer can show its seed's words, engrave an ordinary ms1
  plate for each root-made seed (a re-backup), and keep the root plate
  until the chain no longer needs it.
- (b) Otherwise, make a successor replacing each root-made seat (J2) and
  sweep, while the signers still work.

Both routes get a journal entry. The owner keeps the root plate apart
afterwards "in case I get funds to an associated address someday" (walk
J-G3): it goes on the journal's "Retired material" page, and the yearly
rehearsal scans the whole chain, retired cards included (§5).

### 4.5 `mr lost-or-stolen`: stateless triage (owner, walk J-A2, J-E8)

`mr` keeps no state, and `address --compromised` means the hot device
(SPEC:27108-27249), so the owner's instinct "use mr (or the GUI) to mark
Carol's seed compromised" becomes a triage verb that reads cards and
prints what to do. It writes nothing and refuses nothing because of the
urge. The GUI mirrors it (fork side; out of this repo). It works from
any kit (owner, walk J-A8).

**Invocation** (owner, walk J-E8; J-A2's `--stolen`/`--lost` flags are
superseded):

```
mr lost-or-stolen [--network <net>] <card strings> [--card <mr1>]…
                  [ITEM]… [--destroyed ITEM]…
                  [--root-letters <L>,<L>…] --held <seats>|none
                  --height H --time T
```

- Positional values beginning `mr1` are the card's strings; every other
  positional value is an ITEM, in any order. `--card` gives the chain's
  other cards (§2.4).
- **ITEM vocabulary** (walk J-E9, proposed):

  | ITEM | names | plain (lost, stolen, compromised, unknown) | with `--destroyed` |
  |---|---|---|---|
  | `@<i>` | some carrier of seat i's seed | the seed is compromised (urged) | refused (AT35): name the carrier |
  | `ms1@<i>` | seat i's ms1 plate | the seed is compromised (urged) | that carrier is gone |
  | `signer@<i>` | a signer holding seat i's seed (name one per seed it held) | the seed is compromised (urged) | that carrier is gone |
  | `hot` | the hot device, or any device or cloud backup synced with it (SPEC:27113-27118) | the hot seat is compromised; its parent is not (urged) | that carrier is gone; the hot child is re-derived from its parent |
  | `root` | the root plate | every seat it made is compromised (urged) | every seat it made loses its plate |
  | `mk1@<i>` | an mk1 plate of seat i | privacy only (§4.2 procedure 4) | make a copy from another kit |
  | `card` | a card copy | privacy only | make a copy from another kit |
  | `journal` | the journal | privacy only (it holds no secret, §5) | rewrite it from kit notes and cards |
  | `@<L>`, `ms1@<L>`, `signer@<L>` | the `@<i>` forms by letter, for the hot seat's parent when it fills no seat (the hot entry's letter) | as the seat forms | as the seat forms |

  A seat survives while any carrier of its seed survives, so
  `--destroyed` must name the carrier (walk J-E9). Walk J-E11's
  `--destroyed @1` is written `--destroyed signer@1`. `hot` (review r1
  I11; owner 2026-10-13) names the phone, not a seat: the hot seat is
  read from the card (its hot entry, SPEC:17650), and `hot` on a card
  with no hot seat is refused (AT79). A stolen phone is `hot`, never
  `signer@<i>` of the hot parent's seat, which would compromise every
  shape the parent sits in. A plain item and
  `--destroyed` items may appear in one run (walk J-E8).
- **`root` needs `--root-letters`.** The card does not record which
  letters a root made. The creator's kit notes do, in the line "root <n>
  made letters …" (`crates/mr-codec/src/error.rs:604-616`, printed by
  `root_head_notes`, `crates/mr-codec/src/kits.rs:2879-2894`). Without
  it, `root` is refused (AT34). O29 (§7.3) is ruled A. The hot seat's parent is known from the card: the hot entry names its letter (SPEC:17650). A letter in `--root-letters` that no seat of the cards given carries is refused (AT87): it is a mistyped copy, and ignoring it would leave the seat whose letter was meant off the thief's keys. A hot parent that fills no seat is never root-made (T11m, SPEC:21817-21822), so its letter is refused there too.
- **`--held`** names the seats whose seed the runner holds now, as a
  plate or on a signer of theirs, or `none`; it is required (AT33). It
  replaces "runner states seats held" (walk J-A8). It is not a secret:
  no seed or key is given to this verb.
- The tip is given as in every verb (`mr` never reads the clock). Like
  `member --for-spend`, no tip check runs; only the tip line prints.

**What it computes.** For each shape of each given card (the live chain
and retired cards with funds to chase), with the path analysis `member`
already uses (`single_key_lines_of` and `spend_path_lines`,
`crates/mr-codec/src/handout.rs:371`, `:515`):
- the thief's keys: every seat named plain and every other seat its seed fills (equal master fingerprints where the cards give both, else the same letter), every seat `root` made, and
  the hot seat when its parent is among them (its parent's seat named plain, or root-made with `root` named plain; or, for a parent that fills no seat, its letter named plain; review r4 M-5, r5 N-3); a plain `hot` adds the hot
  seat alone, never its parent; a plain item naming the parent's seed
  adds the hot seat as well (AT40) (review r1 I11);
- for each path: whether those keys alone satisfy it now, from which
  height (absolute locks) or after how many blocks from each deposit
  (relative locks), or never;
- for `--destroyed`: the seats left with no carrier, each with every other seat its seed fills, (and, when the hot
  parent fills no seat, whether its `ms1@<P>` and `signer@<P>` are both
  named), and for each shape
  whether it is still spendable now and by whom, frozen until a height,
  or never spendable.

**Output order** (each line is in §7.2):
1. On a live base card with room > 0: AT36, before any verdict (walk
   J-E3).
2. AT37: the seats the runner holds.
3. **The verdict, leading** (walk J-E1): AT38 (EMERGENCY) or AT39 (not
   an emergency today) for plain items; AT43 per shape for destroyed
   carriers (walk J-E11: "What shapes, if any, can no longer be
   spent"); AT44 under any `--destroyed`.
4. The actions, by how soon a holder could spend; AT40 first when the hot
   seat's parent is among the thief's keys, or `hot` is named plain (walk
   J-F1; review r1 I11).
5. For plain items: AT41 then AT42, recommended first (walk J-E8).
6. AT45 (the label) and AT46 (the journal entry).
7. AT47 (the successor command, §2.1) for a runner holding
   what a successor needs; else AT48, adapted to what the runner holds
   (walk J-A8: an heir without the creator's seeds cannot make a
   successor; the heir path opens at a height; if the estate yields the
   creator's seeds, sweep now and a successor becomes possible; label
   the card meanwhile).
8. After a plain item: AT49 (the scene, walk J-A5).
9. Always last: AT50 per seat not named, then AT51 (walk J-E9).

---

## 5. The journal (`mr-setup-funding-journal`, FU:2760-2770)

The creator keeps a physical, dated, handwritten "Refugium Wallet Setup
and Funding Journal", so that procedures can say "write in the journal"
instead of adding wire fields (owner ruling, FU:2762).

**Events that get a dated entry** (P; the slice that first prints the
instruction ships the template):

| event | slice |
|---|---|
| a first card made (the sitting's end), and each kit set up | J2 (first prints) / template J1 |
| each kit's `verify --digest` / `verify --keys` pass, on any card | J1 |
| an addendum engraved; each card mailed to a holder, and each holder's confirmation by `verify --digest` (AT69, walk J-B4); every kit confirmed (the moment `--kits-updated` is first typed) | J1 |
| a new seed or plate made (an addendum seat, a replacement) | J2 |
| a successor made; every kit updated; each sweep done; a card retired; a retired card removed once empty | J1 |
| a loss or theft discovered: what, when, and whether it is treated as stolen (with the user's reason when declined) | J3 |
| a label applied ("COMPROMISED SEAT …", "old set … replaced by …") | J3 |
| a forgotten passphrase (root or seed) and the route taken | J3 |
| the yearly root and seed-passphrase rehearsals and their result; the yearly late-deposit scan over the whole chain, retired cards included (AT72, walk J-G3) | J3 (rehearsal lines exist today, SPEC:21923-21935) |
| a card re-minted; a plate destroyed (what and why) | J3 |
| funding: the first deposit to each shape (date, card and shape, member; the amount optional; never addresses or txids; owner 2026-10-12, O17) | J1 |

**Pre-printed pages** (the template ships them):
- **Page 1** (owner, walk J-A7): AT68, "If I'm not here and something is
  lost or stolen: …". The owner as Bob: "I cry. I look to see if the
  answer is in the journal".
- **Setup page** (walk J-E10): per signer, which seats it holds and
  whether it can show its words (AT70), so route (a) of §4.4 is known
  before it is needed.
- **Retired material** (walk J-G3): one row per retired item: what it
  is, where it is kept, compromised or not, and which cards it spends
  (set id and digest, 8 hex digits) (AT71). The owner keeps old material
  "in case I get funds to an associated address someday … a growing
  pile of old wallet material to sweep someday".

**Entry fields** (P):
- date (UTC);
- event (from the list above);
- cards concerned, by set id and digest (the first 8 hex digits are
  enough);
- kits or places concerned, by the names the kit notes use;
- what was done: the verb names, never the secret inputs;
- result: passed, or failed and what happened next;
- next step and when it is due;
- initials.

**It must never hold:**
- seed words or any part of them, ms1 strings or root plate strings;
- any passphrase, or a hint to one;
- an xprv, or an mk1 plate's string;
- the root plate's place (it may say "root plate checked", but not
  where).

The last point keeps the bare root plate's deniability as far as the
journal is concerned (PROC:675-693). Passphrases stay apart from seeds and
bundles (SPEC:9035).

**Where it is kept** (FU:2766; owner 2026-10-12, O16): with the first
card's kit notes and a card copy, apart from the root plate, as the kit
notes already are (PROC:612-629). It never names the root plate's place
(above). So the journal is no more revealing than the kit notes it sits
with, and only the bare root plate stays deniable. **The journal must
reach the heir** (owner, walk J-A7): every kit's notes and the estate
letter say where it is kept (AT73).

### 5.1 Kit notes, procedure pages and the manual

The walk showed the owner going to the documentation at most steps
(walk J-B3, J-C3, J-E1, J-E4, J-G1). What each slice adds:

| what | where | slice | source |
|---|---|---|---|
| "tell the creator the same day" line, in every co-signer's kit | kit notes | J3 | walk J-A1 (AT52) |
| the journal's place | every kit's notes; the estate letter | J3 | owner, walk J-A7 (AT73) |
| "When a newer card for this set reaches you", on every room > 0 card's kits | kit notes; manual | J1 | walk J-C3 (AT53) |
| "If a shape shows no funds" | kit notes; manual | J1 | walk J-C1 (AT54) |
| registration command per shape (AT5), in each co-signer's kit | kit notes | J1 | owner, walk J-C5 |
| pages by role: co-signer (check, register on the signer, keep both cards) and heir (`export` with every card, what it does) | `mr --help` procedures; manual | J1 | walk J-C4 (AT55, AT56) |
| one procedure page per journey, opening with what to run: "Adding a person (addendum)" (AT58), "Replacing a seat", "A new set when letters run out", "Something is lost or stolen: first steps" and §4.2's pages | `mr --help` procedures (today's form: titled sections in `mr --help`'s after-help, `crates/mr-cli/src/main.rs:46-49`); manual | J1-J3, each its own | walk J-B3 |
| manual and FAQ entries by the thing lost: "I lost my root plate", "I lost a seed plate", "I lost a signer", "A plate or signer may have been tampered with", each opening with AT57 | manual | J3 | walk J-E2 |
| root-mode chapter and "A forgotten passphrase" opening with AT66 | manual; `mr --help` | J3 | walk J-G1, J-G2 |
| `--room` help (AT19) | `create --help`, `upgrade --help`; manual | J1 | walk J-D4 |

The printed pointer to a page is O30 (§7.3, ruled B): `mr help
procedure <name>`, as walked (walk J-B3), does not exist today: `mr help
procedure` exits with "error: unrecognized subcommand at position 2"
(run 2026-10-12 on this branch's build).

---

## 6. Texts to retire

**Rule** (D): each "fold J" or "a later version of `mr`'s" pointer is
retired in the slice that delivers its feature, together with `--help`
and the toolkit manual (lockstep, CLAUDE.md "Process gates"). A sentence
that names several features is reworded in each slice and removed in the
last one. History lines in the spec's status block (SPEC:1-9489) are
records and are not retired.

| text | where | slice |
|---|---|---|
| "addendum cards are fold J's" | SPEC:74, 12367 | J1 |
| room "for fold J" | SPEC:10243-10244, 12474-12475 | J1 |
| flag list, canonical rule 1, reserved-flags and version rule | SPEC:10265, 10307-10309, 10492-10507 | J1 |
| freeze list "two reserved presence flags" | SPEC:10973-10974 | J1 |
| "fixed for the life of its set" / "One card per seed set" | SPEC:12366-12375 | J1 |
| "Re-engraving … successor cards … deferred to DRAFT" | SPEC:12441-12442 | J1 |
| "slot table is fixed … successor deferred" | SPEC:12479-12484 | J1 |
| §5d "Successor sets and rotation (deferred)" | SPEC:19433-19442 | J1 |
| stub pin's DRAFT rationale | SPEC:10185-10188, 28104-28106 | J1 |
| §9 Q28 and the Mandatory follow-ups line | SPEC:27821-27827, 28113-28115 | J1 |
| `--room` help "(fold J)" | `crates/mr-cli/src/create.rs:77`, `crates/mr-cli/src/upgrade.rs:36`; MAN:2700, 3433, 4085, 4105 | J1 |
| code comments naming fold J | `crates/mr-codec/src/header.rs:436`, `crates/mr-cli/src/create.rs:2322` | J1 |
| "later cards follow today's rules … anything about rotation, replacement or loss is fold J" | SPEC:13661-13666 | J2 (reworded), J3 (removed) |
| "first card only" residual-risk parenthesis | SPEC:14092-14097 | J2 |
| "Fold I's earlier drafts' T1 … T21 are not in this spec" | SPEC:14399-14401 | J2 (T9, T10, T12, T21 land) |
| root plate: "anything later is a later version of `mr`'s" | SPEC:18996-18998; RPI:504; PROC:647; MAN:1073 | J2 |
| later-card line (kit notes) | SPEC:21938-21941; MAN:3512-3516 | J2 (reworded), J3 ("Rotation, replacement and loss …" removed) |
| "Later cards … Rotation, replacement and loss are a later version of `mr`'s" | SPEC:19114-19116; RPI:620; PROC:767-769; MAN:1196 | J2 (reworded), J3 (removed) |
| "a stolen signer is not this route: a later version of `mr`" | SPEC:19047-19048; RPI:552; PROC:700-701; MAN:1128 | J3 |
| J11 line "a stolen signer is fold J's" | SPEC:21977-21978 | J3 |
| lost root passphrase: "New seeds and a new seed set are a later version of `mr`'s" | SPEC:19283-19284; RPI:772; PROC:951-952; MAN:1383 | J3 |
| seed passphrase: "a move to a new seed set is a later version of `mr`'s" | SPEC:19290-19291; RPI:780; PROC:959; MAN:1391 | J3 (route exists from J2) |
| `DRAFT_refugium_rotation.md` | the file | J1 (marked superseded, D) |

`PROC` is "frozen at P6" (SPEC:8992). It is a documentation record. RPI
is what `mr --help` prints, and the spec quotes it. So each slice changes
the spec's procedure text and RPI, and adds a dated "superseded by fold J
Jn" line to PROC rather than editing its frozen body (P; this is the
answer to RECON Q14).

---

## 7. Open items

The owner ruled on O1-O19 on 2026-10-12: O1 = A, and O2-O11 and O13-O18
were approved as recommended. Each is now a decided rule in its section,
marked "owner 2026-10-12". O19 is closed in §7.1. The items the F3
sources raised, O20-O27, were approved as recommended on 2026-10-12
("Approve all") and are now decided rules in their sections. **Open:**
O12, now the approval table of every text (§7.2, as revised by the
walk), and O31 (§7.3); the walk's items O28-O30 are ruled (owner 2026-10-12): O28 = B, O29 = A, O30 = B.

### 7.1 O19 closed: the F3, T12 and decisions.md sources

Sources:
- `fold-I-design-F3.md` ("F3", 871 lines);
- `fold-I-owner-calls-F3.md` ("calls", 186 lines);
- `decisions.md` (60 lines), extracted from PR #87, branch
  `origin/claude/b6-handoff-file-6ivv5l`.

In the table, **covered** means the 2026-10-12 rulings settle the
source's point, and it is closed. **Conflict** means the source's
(earlier) position differs from a 2026-10-12 ruling: the 2026-10-12
ruling stands, and the conflict is listed for the owner to confirm.
**Undecided** means a new open item in §7.2.

| source | what it says | verdict |
|---|---|---|
| decisions.md item 2 (decisions.md:27-34, owner 2026-10-07 04:28) | an addendum card names its parent's set id and adds shapes and/or new seats (new letters) on free slots, never changing existing shapes, seeds or plates; a header bit "this set may have addenda"; `mr address` refuses an addendum shape until every kit holds it (`--kits-updated`); designed together with successor mode | **covered**: R-Q2, R-Q3; R-Q4 replaced the header bit with room > 0 ("no new flag bit"), the owner's own later ruling; the gate (§2.2); parent named by set id (D); existing plates unchanged (O6). Closed. |
| T12 (F3:142-147; calls item 11, F3-calls:142-145) | root-mode kit notes print "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass" | **covered** for carry-over successors and addenda (O10, O5, §3.3); **undecided** for room successors and new seats → O25 (ruled) |
| F3 §2.5 "Letters are used once" (F3:327-365) | a letter any card given to the run has used names that seed for ever; a replacement is a new seed with a letter no such card uses; letters shared across the owner's sets on the same paths; the T9 refusal for root children; **only a warning** for other people's seeds, whose letters they cannot change; running out → a new seed set on rounds above every card given | **covered**: R-Q10 (fresh letter; letters exhausted → refuse, new seed set) and O11 (fresh = no letter named by any card given to `create`, which includes the sibling cards on these paths). **Conflict** on fixed-letter seeds → O21 (ruled) |
| F3 §3.6 "Stolen root" (F3:567-599) | the compromised-seeds definition (root, its children, their BIP-85 descendants, the hot and cheap hot wallets, uses at index ≥ 16); stop receiving and label; the waypoint first, on a new seed derived from nothing held; sweep what compromised seeds alone open; the new card with every new seed made the same way (a new root under call 2, or independent seeds); the move order with T21 | **covered**: R-Q12 (urgent successor replacing every root-made seat; a thief spends even with a passphrase); the waypoint is the hot recipe's (c) (§4.3); the definition is adopted as C (§4.1). **Undecided**: the origin of new seeds → O26 (ruled); a new root → O22 (ruled); T21 → O24 (ruled) |
| F3 §3.7 "Lost root plate" (F3:601-614; calls item 14, F3-calls:165-168) | a root plate whose whereabouts are unknown **is** stolen; only one known destroyed is lost; then **move now**, because each creator seed is on one signer only; heirs export their own keys from their own plates | **conflict**: R-Q12 and "treat all losses the same" make it **urged, the user decides** → O20 (ruled). **Undecided**: the urgency when it is kept as lost → O27 (ruled) |
| calls 2 (F3-calls:26-43) | "May a NEW root join a later card?" recommended **yes** (it is that root's first card; T10 and T9 guard it) | **conflict** for addenda: R-Q9 (an addendum's new seeds are ordinary; the root stays first card only) stands, so no root on an addendum. **Undecided** for a successor → O22 (ruled) |
| calls 3 (F3-calls:44-56) | "May the SAME root make new letters on a later card?" recommended **no** | **covered**: R-Q9 ("root stays 'first card only'"). Closed. |
| calls 4 (F3-calls:57-79) | the `--root-first-card` attestation, recommended **yes**, with T10 still refusing a root whose children appear on any given card or key | **covered**: R-Q11 (typed, a confirmation, with a warning). **Undecided**: whether T10 and the printed-back attestation return → O23 (ruled) |

The B6 §8 rows that cited these sources (§1, B6:3234, 3240-3242) are
mapped as before. Every "undecided" and "conflict" verdict above was
ruled on 2026-10-12 ("Approve all"):
- O20: unknown whereabouts stays **urged**, the user decides (§4.1);
- O21: fixed letters are refused at a used letter (§3.1-§3.2);
- O22: a new root only at a successor that replaces every root-made seat
  (§3.3);
- O23: T10 returns, and the attestation is printed back (§3.3);
- O24: the T21 move check, and the room successor's step (1) (§3.3,
  §2.6);
- O25: later cards keep fingerprints (§3.3);
- O26: post-theft seeds are new entropy (§4.2);
- O27: a destroyed root plate means acting now (§4.2 procedure 5).

### 7.2 O12: the approval table

Every user-facing text fold J adds or changes. **Conventions** (for the
spec author): `<x>` is filled by `mr`; CAPITALS are filled by the user
(as `MR1_CARD` and `KIT_PLATES` are today); a `<list>` is joined with ", "
and its last two with " and "; seats print as `@<i>`, letters as one
capital; `--shape <k>` is printed only on a card with two or more
shapes. `<chain flags>` is the `--card` values the run was given, or
`--no-other-addenda` when it was given none. `<chain cards>` (AT4) is
`--card <strings>` for each card the `create` run was given (its
`--addendum-to` or `--supersedes` card and each `--card`). `<first>` … `<last>` are
BIP-39 English words 128·L and 128·L + 127 of letter L. In the hot rows
(review r3 fold): `<h>` is the hot seat, `<p>` its parent's seat, `<P>`
the parent's letter on the predecessor (the hot entry's, SPEC:17650),
`<P'>` the letter of the seed that replaces seat `@<p>` on the
successor, or, when the hot parent fills no seat, of the new parent seed
(§2.1 "The successor command", H-N),
`<j>` the predecessor's child index; `<k>` the index of the child the
successor takes (review r4 I-2); `<L>` stays the cold fresh letter;
`<map>`, `<L+>` and `<s>` are §2.1's ("The successor command"). In a
successor command, KEY is a seat's key exported at the path AT76 gives
(for a seat a carry-over successor keeps, its key at its unchanged path),
WORD1 that seat's new seed's first word (for a seat a new root fills,
the first word of the root's child for it), FP a new parent seed's
master fingerprint, and I a retired child's index (AT47's H-K lead); the user fills each, as KIT_PLATES. In H-K's and H-R's source lines, `<fp>` is printed as is, for the user to fill, as `create`'s `--hot-parent-fp` refusal prints it today (`crates/mr-codec/src/hotrecord.rs:399`).
A row with two
forms gives both, separated by "Or:". Where: verb name, "kit" (kit
notes), "help" (`mr --help` procedure page), "manual" (toolkit manual),
"journal" (pre-printed journal page).

**Commands checked** (review r1 fold, 2026-10-13, against this branch's
build, `mr <verb> --help` and a bare run for each verb's required
flags; re-run at the review r2 fold, 2026-10-13, for AT21, AT47 and
AT80, whose `--room`, `--root`, `--shapes`, `--seeds`, `--hot-child`,
`--hot-record`, `--hot-key`, `--hot-parent-passphrase` and
`--retire-child` exist today; `--hot-record` requires `--hot-child`,
`--hot-key` and `--hot-parent-passphrase`, else a usage error, exit 2;
re-run at the review r3 fold, 2026-10-13, for AT18, AT21, AT47, AT80-AT85,
whose `--hot-parent-fp`, `--first-hot-child` and `--compromised` also
exist today, and `--first-hot-child <P'>` beside `--retire-child <P>/…`
of another letter passes the history checks,
`crates/mr-cli/src/create/hotrun.rs:176-190`). Every flag the rows print exists today except these, which fold
J adds: in J1, `--card` on `decode`, `verify`, `member`, `address`,
`current` and `child --check` (`export` has it today), `--kits-updated`
on `member` and `address`, and `create`'s `--card`, `--addendum-to`,
`--supersedes`, `--replace` and `--no-other-addenda`; in J2, `create
--root-first-card`; in J3, the verb `mr lost-or-stolen` and its flags
(§4.5); and `mr procedure` (J1; O30 = B). `mr address`
requires `--epoch`, `--slot`, `--index`, `--height` and `--time`;
`mr member` the same without `--index`; `mr create` the tip and a
template or `--shapes` (a carry-over successor takes its shapes from
the cards it absorbs).
A row's "…" stands for flags the run's own refusals name (the tip, a key
per seat), as in today's texts. In a successor command it stands for
exactly what §2.1's "The successor command" lists under "What "…" stands
for", and never for a `--replace`, a replaced seat's `--keys` or
`--word1`, a hot flag, `--retire-child`, `--room`, `--root`,
`--root-first-card` or `--seat-map`.

| id | where | exact proposed text | source |
|---|---|---|---|
| AT1 | decode, verify, member, address, current, export; every kit | "this set may have addenda: <r> slots of room are free; an addendum card, if one exists, names set <set id>; keep every card of this set together in every kit and give each to `mr` with `--card`" | O12 (§2.2); owner 2026-10-12 (approval page) |
| AT2 | as AT1, on an addendum with room left | "this set may have more addenda: <r> slots of room are free; an additional addendum card, if one exists, names set <parent set id>; keep every card of this set together in every kit and give each to `mr` with `--card`" | O12 (§2.2); owner 2026-10-12 (approval page) |
| AT3 | member, address (hand-out forms): refusal | "every kit must hold the card with digest <d> before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated <d>` only after every holder has told you that `mr verify --digest <d>` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`" | O12 (§2.2); walk J-B5; owner, walk J-C5; owner 2026-10-12 (approval page); review r1 export ruling (lens 3, M9). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT4 | create (addendum or successor) | "no address is printed for this card yet. Once every holder has told you that `mr verify --digest <d>` passed at their kit (mailing the card is not enough), take addresses with `mr address <card strings> --network <net> --shape <k> --epoch E --slot S --index I --keys KIT_PLATES KIT_SEAT_CHECKS --kits-updated <d> --height H --time T <chain cards>`, E and S from `mr current`, I the next unused index, KIT_PLATES this kit's mk1 plates and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)" | §2.2 (O8); walk J-B5; owner 2026-10-12 (approval page). Filled example (illustrative values; the spec author keeps it out of the printed text): `mr address mr1… --network main --shape 1 --epoch 0 --slot 0 --index 0 --keys mk1… mk1… --seat-check 9a3f0c21:@2=sc:… --kits-updated 4c1e9b07d2a85f36 --height 972000 --time 1791760000 --card mr1…`, where the first `mr1…` is the card's strings, the last the parent's (`<chain cards>`), `mk1…` the kit's plates, `--shape 1` appears only on a card with two or more shapes, and the user replaced H and T; review r1 I1 (and `<chain cards>`, without which a parent-seat plate is refused by AT10). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT5 | create (addendum or successor), per shape and seat; each co-signer's kit | "to sign for shape <k> with the signer holding seat @<i> (letter <L>), register its policy: `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot 0 --for-spend --as policy --height H --time T --keys KIT_PLATES`; for another member, ask the creator for its `--epoch` and `--slot`. Registering to sign needs no `--kits-updated`" | owner, walk J-C5 |
| AT6 | member, address (hand-out), given the chain: refusal | "card <d> is retired: successor <d'> replaces it; take addresses from the successor (`--kits-updated <d'>`)" | O12 (§2.4) |
| AT7 | every verb given the chain: refusal | "two successors of card <d>: <d1> and <d2>; a set has one live chain: give only the cards of this set's chain, and ask the creator which successor is live" | §2.4 (C) |
| AT8 | decode SUCC `--card` PRED; create (successor) | "shape <k> (id <id>): carried over, same addresses as card <pred digest>" | O12 (§2.4) |
| AT9 | as AT8 | "shape <k> (id <id>): replaces shape <j> of card <pred digest>: sweep its funds". Or, a shape the successor drops: "shape <j> (id <id>) of card <pred digest>: dropped by this card: sweep its funds into a shape of this card" | O12 (§2.4); minors audit (r3 M-4). **Changed by fold r7 (2026-10-13): re-approve.** |
| AT10 | verbs on an addendum: refusal | "seat @<i>'s plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" | O6 (§2.5) |
| AT11 | verify, per seat a given seed or plate fills | "seat @<i> (letter <L>): sits in shape <k>". Or: "seat @<i> (letter <L>): sits in shapes <list>" | walk J-C2 |
| AT12 | verify NEW `--card` OLD | "card <d new> is the successor of card <d old>: it belongs to your set" (an addendum: "card <d new> is an addendum of card <d old>: it belongs to your set"); <d old> being the card NEW names (its predecessor or parent), reached over the cards given (§2.4: linkage runs over every card given); per filled seat (a seat a given seed or plate fills; none without `--seeds` or `--keys`, §2.4): "seat @<i> (letter <L>): still live on card <d new>, in shapes <list>". Or: "seat @<i> (letter <L>): replaced on card <d new>; your seed still spends card <d old>'s funds until they are swept: keep it". Refusal when not linked, when NEW names a card or set not given (<x> is "card <pred digest>" or "set <parent set id>"): "card <d new> names <x>, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender". Or, when NEW names none (a first card): "card <d new> names no card given: it is not a later card of this set; ask the sender" | walk J-C2, J-C3; review r1 I4, I5. **Changed by fold r1 (2026-10-13): re-approve.** |
| AT13 | export, on a card with room > 0 or a chain with a successor, before its calls | "if a scan below finds nothing in a shape: the shape may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal" | walk J-C1 |
| AT14 | create (successor) prints it; label on old cards and plates | "old set <set id>, replaced by <successor digest>: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes" | §2.6 step 4; minors audit (r3 M-4). **Changed by fold r7 (2026-10-13): re-approve.** |
| AT15 | create: refusal | "seed letter <L> at seat @<i> is already used by card <d> of this set's chain: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. " followed by AT16's list form. Or, printed when the hot parent fills no seat and `--hot-child` names a used letter other than <P>, the parent the predecessor's hot entry names: "seed letter <L>, the hot child's new parent's, is already used by card <d> of this set's chain: …" followed by AT16's list form | O21 (§3.1); review r4 N-2 (owner 2026-10-13); review r5 I-1. **Changed by fold r4 (2026-10-13): re-approve. Changed by fold r5 (2026-10-13): re-approve.** |
| AT16 | create, lost-or-stolen, help pages | list form: "free letters: <L> = words <first> … <last>; <L> = words <first> … <last>. Choose word 1 from a free letter's words, and dice or pills for the rest". Or, one letter: "fresh letter <L>: choose word 1 from <L>'s words (<first> … <last>), and dice or pills for the rest" | walk J-A3, J-F3 |
| AT17 | create: refusal | "no letter is free for seat @<i>: a set has 16 letters (A to P), and the cards of this set's chain have used <list>, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see \"A new set when letters run out\" in `mr --help`. Never make it at round 0 from these seeds: that repeats this set's keys" | O12 (§3.2); walk J-E7, J-D3; pointer per O30 |
| AT18 | create `--addendum-to`: refusal | "no room for this addendum: its shapes need <n> slots and this set has <r> left." Or: "no room for this addendum: this set's chain has 8 shapes, the most one chain holds." Then: "Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:" then AT76 per seat but the hot seat, then, on a card with a hot seat, the line "seat @<h> is the hot seat: the successor derives its key at the new round from the same child, <P>/<len>/<j>: give `--hot-child <P>:<len>`, " followed by H-R's source line (§2.1 "The successor command"), then: "Then run " followed by the command §2.1's "The successor command" composes (a room successor, <R> empty, with H-R exactly when the hot line above printed). "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys" | walk J-D1, J-D2, J-D3; review r1 I6; review r3 I-1; review r4 M-2, M-10; §2.1 successor command (owner 2026-10-13); minors audit (r5 M-2, r7 M-1). **Changed by fold r1 (2026-10-13): re-approve. Changed by fold r3 (2026-10-13): re-approve. Changed by fold r4 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT19 | create `--help`, upgrade `--help` (`--room`); manual | "The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints \"this set may have addenda\" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no \"may have addenda\" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention)" | walk J-D4, J-D3; owner 2026-10-12 (approval page); review r1 I9. **Changed by fold r1 (2026-10-13): re-approve.** |
| AT20 | mr child `--letters`: refusal | "this root's mask does not list <L>: this root makes only letters <list>, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`" | owner, walk J-B1 |
| AT21 | create `--addendum-to` with `--root`: refusal | "a root makes seeds at its first card only, so root <n> cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (<free letters>), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <card strings> <chain flags>` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made (<seats>, the hot seat @<h> included when root <n> made its parent) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters <letters> and <L+>, then run " followed by the command §2.1's "The successor command" composes (a room successor in its new-root form, <R> = <seats>), then ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @<s>, filled by the new root's child at <L+>; a room successor takes every shape from <file>, and one left out is dropped". When @<h> is in <seats>, H-S's new-root source line follows after "; ". Definitions: <letters> is the letters §2.1 gives <seats> but @<h>, in seat order; <L+> and <s> are §2.1's. When @<h> is not in <seats>, on a card with a hot seat, AT18's hot line, then ". ", prints after "a new key export for every other holder: " and before "make the new root" (H-R). When §2.1's letters step runs short, AT17 (as §2.1's Letters bullet adapts it) replaces everything after "a new key export for every other holder:". | O12 (§3.3); owner, walk J-B1; walk J-B2; review r1 I7; review r2 I-C (owner 2026-10-13); review r3 sweep 1; review r4 M-3, N-4; §2.1 successor command (owner 2026-10-13); review r7 I-3 (a); minors audit (r3 M-4). **Changed by fold r2 (2026-10-13): re-approve. Changed by fold r3 (2026-10-13): re-approve. Changed by fold r4 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT22 | create `--supersedes --root` keeping a root-made seat: refusal | "A new root cannot back seats <kept seats>: they come from your old root's words. Giving <replaced seats> a new root would leave you two root plates to guard, each backing part of the set. Give <replaced seats> an ordinary seed with its own plate, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) to have one new root back them all" | O22; owner, walk J-F4; review r3 sweep 1. **Changed by fold r3 (2026-10-13): re-approve.** |
| AT23 | create `--root` without `--root-first-card`: refusal (usage, new T-number) | "`--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root <n> on <network> (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root <n> made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)" | O12, R-Q11; review r1 I10. **Changed by fold r1 (2026-10-13): re-approve.** |
| AT24 | create `--help` (`--root-first-card`) | "Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set". Alternative: F3:384-394 ("I attest that no card made with this root on this network has ever held funds or been handed to anyone …") | O12, R-Q11 |
| AT25 | create: T10 refusal | "root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root" | O23 (F3:395-399) |
| AT26 | create report | "root <n>: you attested this is its first card on <network>" | O23 |
| AT27 | mr child `--check` on a successor | "letter <L>: replaced on this card" | O13 |
| AT28 | create, with the move order, on a chain with a root-made seat | "before you engrave this card or deposit anything: with the root plate out, run `mr child --check --network <net> <new card strings> --card <each card of the chain>`; it must pass. If it fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put the root plate back" | O24 |
| AT29 | create (room successor), per root-made seat on no signer of the creator's | "seat @<i> (letter <L>) is root-made and on no signer of yours: get its key at <path> in one of two ways: take the root plate out, run `mr child --letters <L>`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate" | O24 (F3 step (1)) |
| AT30 | create `--addendum-to` or `--supersedes` with `--no-fingerprints`: refusal | "the card this one follows carries fingerprints: later cards keep them (`mr child` checks nothing without them); drop `--no-fingerprints`" | O25 |
| AT31 | root-mode kit | "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass" | O25 (T12, F3:142-147) |
| AT32 | create `--addendum-to`, last line | "next: put this card in every kit; see \"Adding a person (addendum)\" in `mr --help`" (pointer form per O30) | walk J-B3 |
| AT33 | lost-or-stolen: refusal | "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: <@i letter L list>), or `--held none`" | walk J-A8 |
| AT34 | lost-or-stolen `root` without `--root-letters`: refusal | "`root` needs `--root-letters`: copy the letters from the line \"root <n> made letters …\" in the creator's kit notes, or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made" | O29 |
| AT35 | lost-or-stolen `--destroyed @<i>`: refusal | "`--destroyed @<i>`: name what was destroyed: `ms1@<i>` (its seed plate) or `signer@<i>` (a signer holding it); seat @<i> lives on while any plate or signer of it survives" | owner, walk J-E9 |
| AT36 | lost-or-stolen, first line on a room > 0 base card | "this verdict covers only the cards given; this set may have addenda: give every card with `--card`" | walk J-E3 |
| AT37 | lost-or-stolen | "you hold seats <list>". Or: "you hold no seat of this card" | owner, walk J-A8 |
| AT38 | lost-or-stolen verdict (theft, a path open now) | "EMERGENCY. Whoever holds <what> can spend shape <k> now without anyone else: <letters> together meet its threshold. Sweep shape <k> first." (one letter: "<L> alone meets its threshold"); then per other shape: "Shape <k> opens to them at height <h>." Or: "Shape <k> opens to them <n> blocks after each deposit." <what> per item: `root` "the root plate", `@<i>` "seed <L>", `ms1@<i>` "the ms1 plate of <L>", `signer@<i>` "the signer holding <L>", `hot` "the hot device", joined with " or " | walk J-E1; review r1 I11 (`hot`). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT39 | lost-or-stolen verdict (theft, nothing open now) | "Not an emergency today. Whoever holds <what> cannot spend any shape alone until height <h> (shape <k>)." Or: "… until <n> blocks after each deposit (shape <k>)." Or: "Not an emergency today. Whoever holds <what> cannot spend any shape alone." | walk J-E1 |
| AT40 | lost-or-stolen, first action when the hot seat's parent is among the thief's keys, or `hot` is named plain | "your hot wallet's seed is a child of <L>: sweep it first; it needs no other key" | walk J-F1; review r1 I11 (trigger only; text unchanged). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT41 | lost-or-stolen, plain items | "Treat as stolen (recommended): take no address from shapes <ids>, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats <list>" | owner, walk J-E8 |
| AT42 | lost-or-stolen, plain items, after AT41 | "If you are certain no one has it: " then per item: `ms1@<i>` or `@<i>`: "engrave a new ms1 plate of <L> from a signer that shows its words, or make a successor when convenient"; `signer@<i>`: "restore a new signer from <L>'s ms1 plate, or, if a root made <L> (your kit notes' line \"root <n> made letters …\" lists <L>), from the root plate on the offline computer: see \"Restoring from the root plate\""; `hot`: "set up the hot wallet again on a new device from <L>'s same child"; `root`: "keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now"; `mk1@<i>`, `card`, `journal`: "nothing moves; write it in the journal" | owner, walk J-E8; O20, O27; review r1 I3, I11 (`hot`). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT43 | lost-or-stolen verdict (`--destroyed`), per shape | "shape <k>: still spendable now by <letters> (its <path> path)". Or: "shape <k>: frozen until height <h>, then spendable by <letters> (its <path> path)". Or: "shape <k>: never spendable again: its funds are lost". Then per still-spendable shape that used a seat left with no carrier: "sweep shape <k> now by its <path> path", and last: "then make a successor replacing seats <list>" (<list> includes @<h> when a seat left with no carrier is the hot parent's, or, when the hot parent fills no seat, when its `ms1@<P>` and `signer@<P>` are both named with `--destroyed`) | walk J-E11; review r4 M-4; §2.1 successor command (owner 2026-10-13). **Changed by fold r4 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve.** |
| AT44 | lost-or-stolen, under any `--destroyed` | "`--destroyed`: if anyone could have reached <what> before it was destroyed, run again without `--destroyed`" | owner, walk J-E8 |
| AT45 | lost-or-stolen; procedure 2 (label on every card copy) | "COMPROMISED SEAT @<i> (letter <L>) <date>: take no address from shapes <ids>" | O18; owner, walk J-A2 |
| AT46 | lost-or-stolen (journal line to copy) | "journal: DATE: <what> reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats <list> compromised; shapes <ids> stopped". Or, destroyed: "journal: DATE: <what> destroyed; seats <list> left only on signers" | owner, walk J-A2 |
| AT47 | lost-or-stolen, runner able to make the successor, when §2.1's <R> is not empty | Printed in this order, each part when its condition holds, each part on its own line, its quoted pieces joined as written: "next:" Then, on a predecessor without the path convention: "this card has no path convention: its successor is a full move, every seat at a new round". Per seat @<i> of <R> but @<h>, in seat order: "seat @<i>: " followed by AT16's one-letter form for the letter §2.1 gives it. When the hot clause is H-N: "the hot seat's new parent seed, which fills no seat: " followed by AT16's one-letter form for <P'>, then "; list it in your creator role". When either of those printed: "load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words". Then AT76 per seat of <R> but @<h> (on a predecessor without the path convention, AT76 per seat but @<h>). Then the hot line. For H-K: "seat @<h> is the hot seat: the successor takes the next hot child of <P>, above index <j>, the stolen child's, " followed by H-K's source line, then "; `--retire-child <P>/<len>/I` below names one other child of <P>, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none". For H-S: "seat @<h> is the hot seat and its parent <P> (seat @<p>) is replaced: the successor takes a first hot child of <P'>, seat @<p>'s new seed, never another child of <P>, " followed by H-S's source line. For H-N: "seat @<h> is the hot seat and its parent <P>, which fills no seat, is replaced: the successor takes a first hot child of the new parent seed <P'>, never another child of <P>, " followed by H-N's source line. For H-R, reached only on a predecessor without the path convention: AT18's hot line. Then "then run this: " followed by the command §2.1's "The successor command" composes. When its part 4 printed, the prefix is instead "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): ". Last, when §2.1's root line prints: "Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see \"The root plate is stolen\" in `mr --help`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after <chain flags> (after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children". When @<p> is in <list>, this follows: "; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it". In the root line, <list> and <map> are §2.1's (AT17's <list> is AT17's own), and <letters> is the letters §2.1 gave <list>, in the same order. When §2.1's letters step runs short, AT17 (as §2.1's Letters bullet adapts it) replaces everything after "next:". | owner, walk J-A2; walk J-A3, J-A4, J-A6; review r1 I2, I6; review r2 I-A (owner 2026-10-13); review r3 C-1, M-7, N-2, sweep 2 (2026-10-13); review r4 I-1, M-4; review r5 I-2; §2.1 successor command (owner 2026-10-13); review r7 N-2. **Changed by fold r2 (2026-10-13): re-approve. Changed by fold r3 (2026-10-13): re-approve. Changed by fold r4 (2026-10-13): re-approve. Changed by fold r5 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT48 | lost-or-stolen, runner unable to make the successor | "you hold no seed of the creator's: you cannot make a successor. Shape <k>'s <path> path opens to you at height <h>; at that height, sweep it with `mr member <card strings> --network <net> --shape <k> --epoch E --slot S --for-spend --height H --time T --keys KIT_PLATES`". Then: "if the estate gives you <letters>, you can sweep shape <k> now, and a successor becomes possible". Then: "meanwhile, label your card copy:" and AT45 | owner, walk J-A8 |
| AT49 | lost-or-stolen, after any plain item | "Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there: set it aside, powered off, for inspection" | walk J-A5 |
| AT50 | lost-or-stolen, last, per seat | not named: "seat @<i> (letter <L>): assumed safe, since you did not name it". Its only plate destroyed, seat in `--held`: "<L> now exists only on your signer: engrave a plate now". Its only plate destroyed, seat not in `--held`: "<L> now exists only on its holder's signer and plate: tell them" | owner, walk J-E9 |
| AT51 | lost-or-stolen, closing line | "Was anything else stored with <what>? Name it too: plain if it is missing or may have been taken, with `--destroyed` if you know it was destroyed: `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`. Anything you do not name is assumed safe" | owner, walk J-E9; review r1 I11 (`hot`). **Changed by fold r1 (2026-10-13): re-approve.** |
| AT52 | each co-signer's kit | "If any plate or signer of yours is lost or stolen, tell <creator> the same day, even if you rarely sign. If you cannot reach <creator>, tell <heir>" | walk J-A1, J-C2 |
| AT53 | kit (room > 0 card); manual | "When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates (one quoted value each) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit" | walk J-C3; review r1 I4, I5. **Changed by fold r1 (2026-10-13): re-approve.** |
| AT54 | kit; manual | "If a shape shows no funds: it may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal" | walk J-C1 |
| AT55 | help, manual: co-signer page opening | "You are a co-signer. When a new card of this set reaches you: check it with `mr verify`, register it on your signer to sign with `mr member … --for-spend --as policy` (your kit notes give the command), and keep both cards. You never need `mr export`: it is the heir's tool for finding funds" | walk J-C4; owner, walk J-C5 |
| AT56 | help, manual: heir page opening | "You are an heir. `mr export`, given every card in this kit with `--card`, prints watch-only descriptors and the `scantxoutset` calls that find funds on every card, retired cards included. Old cards and plates may still hold funds: run it before you discard anything" | walk J-C4, J-G3 |
| AT57 | manual and FAQ: each entry by the thing lost | "Run `mr lost-or-stolen` with your kit's card; it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed" | walk J-E2, J-E9 |
| AT58 | help, manual: "Adding a person (addendum)" opening | "Adding a person: the new person gets an ordinary seed at a free letter and its own ms1 plate, and the addendum card goes into every kit: one per holder of a letter on the card, and a new kit for the new person. For each kit: mail or hand over the card and plates, have the holder run `mr verify --digest DIGEST` and tell you it passed, and write both in the journal. Give `--kits-updated` only after every holder has confirmed" | walk J-B3, J-B5 |
| AT59 | help, manual: in AT58's page | "Call each holder. They read the first 8 characters of the \"card digest: \" line that `mr verify --digest DIGEST` prints, or, without `mr`, of the set id on the card's face; you compare them with the journal, then write \"confirmed\"" | walk J-B4 |
| AT60 | help, manual: procedure 2 step 3 (waypoint) | "The waypoint seed must be fresh: made from nothing you hold, and never on your phone. Speed first; this seed is temporary. Use a signer's own generator if that signer was never stored with the stolen item; otherwise dice, coins or pills (see the manual's entropy sources). The successor's permanent seeds get careful physical entropy later" | owner, walk J-E4 (refines O26) |
| AT61 | help, manual: procedure 2 (hot) | "Your new phone wallet: let the phone make its own new seed for now. After the successor, load the hot child the successor made (`create` prints it as hot child <len>/<i> of seed <X>). If only the phone was taken, that is the next child of the same parent seed. If the parent seed itself may have been taken, it is a first child of the parent's replacement seed, and no child of the old parent is used again (such as its next BIP-85 index)" | walk J-F2; review r2 I-A (owner 2026-10-13); review r3 C-1. **Changed by fold r2 (2026-10-13): re-approve. Changed by fold r3 (2026-10-13): re-approve.** |
| AT62 | help, manual: replacement seeds | "A signer that makes its own words: check word 1 against the free letters above, and generate again if it falls in a used letter's words (about <u> times in 16, with <u> letters used). A signer you type words into: choose word 1 from a free letter's words. If you skip this, nothing is lost: `create` refuses a used letter" | walk J-F3 |
| AT63 | help, manual: procedure 3 step 5 | "A root plate found again is still treated as stolen: its words may have been copied. Continue the move. Do not give it to `--root` (T10 refuses it). Label it 'retired, compromised' and destroy it once every card that uses its seeds has been swept" | walk J-E6 |
| AT64 | help, manual: procedure 3 step 6 | "Keep the old plate of a compromised seat with the old card, labelled \"retired, compromised DATE\", until `mr export` with the whole chain finds nothing in the shapes that used it; then destroy it and write it on the journal's \"Retired material\" page" | walk J-E5 (proposed) |
| AT65 | help, manual: §4.4 route (a); procedure 5 | "If a signer cannot show its seed's words, this route gives no plate for that seed: make a successor replacing that seat now, and sweep its shapes with that signer while it still works" | walk J-E10 |
| AT66 | help, manual: root-mode chapter and "A forgotten passphrase" opening | "The root's passphrase covers every seed this root makes, together. Forget it and the root plate backs none of them; your signers still spend. If it is forgotten, run `mr lost-or-stolen` with your kit's card and `--destroyed root`: a root without its passphrase backs nothing, like a burned one" | walk J-G1, J-G2 |
| AT67 | help, manual: procedure 1 | "treat it as stolen unless you are sure no one else has it or will find it; it is your choice" | O12 (§4.2) |
| AT68 | journal, page 1 | "If I'm not here and something is lost or stolen: 1. Don't move anything yet. 2. Run `mr lost-or-stolen` with your kit's card. 3. Call HELPER" | owner, walk J-A7 |
| AT69 | journal entries | "mailed DIGEST_8 to HOLDER, DATE" and "confirmed DIGEST_8 by HOLDER, DATE" | walk J-B4 |
| AT70 | journal, setup page | per signer: "signer NAME: holds seats LIST; shows its words: yes or no"; and once: "root made letters LIST" | walk J-E10; O29 |
| AT71 | journal, "Retired material" page heading | "Retired material: item; where kept; compromised (yes or no); cards it spends (set id, digest, 8 characters each)" | walk J-G3 |
| AT72 | kit (rehearsal lines); journal | "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card" | walk J-G3 |
| AT73 | every kit; estate letter | "<creator>'s journal is kept with <creator>'s kit notes and a card copy. If something is lost or stolen, read its first page" | owner, walk J-A7 |
| AT74 | create, verify, child `--check`, member and address (hand-out forms), given the chain: refusal (§2.3 contiguity check); export, member `--for-spend`, decode, current, lost-or-stolen, and a room successor's x < y: the same text prefixed "warning: " | "σ_base <x> of card <d> is not the chain's next slot <y>: " then, x > y: "a card of this set using slots <y> … <x − 1> was not given: give every card of this set with `--card`". Or, x < y: "its slots overlap card <d'>'s: two addenda were each made without the other; keep both cards, since either may hold funds; a room successor (`--supersedes … --room`) given every card moves both" | review r1 C1. **New in fold r1 (2026-10-13): approve.** |
| AT75 | export, once, when any card given is an addendum or a successor, after AT13 and before its calls | "the descriptors below are imported inactive (\"active\": false): your node watches them and hands out no address from them. Take addresses only with `mr address`, which on an addendum or a successor needs `--kits-updated` and that card's digest" | owner 2026-10-13 (no export gate; review r1 lens 3). **New in fold r1 (2026-10-13): approve.** |
| AT76 | create `--supersedes` (per changed seat whose key is missing or at another path, before the refusal); AT18 and AT47 (per changed seat); AT78 (placeholder form). Never for the hot seat | "seat @<i> (letter <L>): export its key at <path>", <L> the seat's letter on the successor (a new seed's: the fresh letter), <path> `m/Pr'/coin'/(32·r + i)'` at the round §2.1 computes; in `create`'s form, for a `--replace` seat whose letter nothing in the run names, "seat @<i>: export its key at <path>", with no letter | review r1 I6; minors audit (r2 M-D, M-E). **New in fold r1 (2026-10-13): approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT77 | create `--supersedes`, per `--replace` seat | "seat @<i>: letter <L> kept, round <r>: a new key from the same seed (privacy replacement)". Or: "seat @<i>: letter <L'> replaces <L>, round <r>: a new seed (seed replacement)". Or, for the hot seat (§2.1): "seat @<i> (hot): child <len>/<k> of <P> (letter <X'>) replaces child <len'>/<j> of <P> (letter <X>), round <r>: a new child of the same parent". Or, its parent replaced: "seat @<i> (hot): child <len>/<k> of <P'> (letter <X'>) replaces child <len'>/<j> of <P> (letter <X>), round <r>: a child of seat @<p>'s new seed"; for a parent that fills no seat, the form ends "a child of the new parent seed". In both forms, <len'> is the predecessor's child length and <len> the new child's. Or, the hot seat kept by a room successor (§2.1): "seat @<i> (hot): child <len>/<j> of <P> (letter <X>) kept, round <r>: a new key from the same child" | review r1 I6; review r2 I-A (owner 2026-10-13); review r3 C-1, I-1, M-3, N-1; review r4 I-2. **New in fold r1, changed by fold r2 (2026-10-13): approve. Changed by fold r3 (2026-10-13): re-approve. Changed by fold r4 (2026-10-13): re-approve.** |
| AT78 | help, manual: "Replacing a seat" opening | "Replacing a seat: the seat keeps its number and gets a new round; a new seed also gets a fresh letter (choose word 1 from a free letter's words; `mr lost-or-stolen` prints them, and `create` refuses a used one). Each changed seat's key must be exported at its new path before the card is made: run `mr create --supersedes` once without those keys, and it prints for each one \"seat @<i> (letter <L>): export its key at <path>\". Export each key there, from a clean signer holding its seed (never one that was at a theft's scene), and run the command again with each as `--keys @<i>=KEY`; `mr` never derives a cold seat's key from words. Name each replaced seat's seed: a new seed by the seed in `--seeds` or its word 1 as `--word1 @<i>=WORD1`, the same seed (privacy only) by `--word1 @<i>=` its own word 1; `create` says whether it read a privacy or a seed replacement" | review r1 I2, I6; minors audit (r2 M-D, M-E). **New in fold r1 (2026-10-13): approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT79 | lost-or-stolen `hot` on a card with no hot seat: refusal | "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`" | review r1 I11. **New in fold r1 (2026-10-13): approve.** |
| AT80 | create `--supersedes`, `--replace` of the hot seat with neither source: refusal | Parent kept: "`--replace @<h>`: seat @<h> is the hot seat, and the successor takes the next hot child of seed <P>: give " followed by H-K's hot flags (without `--retire-child`) and source line (§2.1 "The successor command"). Parent replaced: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P> (seat @<p>) is replaced on this card by <P'>, so the successor takes a first hot child of <P'>: give " followed by H-S's hot flags and source line. Seatless, printed when the hot parent fills no seat and `--hot-child` is absent or names <P>: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P> fills no seat of this card. If only the hot device was taken, give " followed by H-K's hot flags and source line, then ". If seed <P> may have been taken, never take another child of it: make a new parent seed at a free letter (below), list it in your creator role, and give " followed by H-N's hot flags with LETTER in place of <P'>, then ", LETTER its letter, " and H-N's source line (with LETTER in place of <P'>); AT16's list form follows as today. Seatless, `--hot-child` naming a fresh letter <P'>: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P>, which fills no seat of this card, is replaced by <P'>, so the successor takes a first hot child of <P'>: give " followed by H-N's hot flags and source line. Last, in every form: "In every form, <len> is the length the run's `--hot-child` gives, else the predecessor's child length." No `--retire-child` in any form. | review r2 I-A (owner 2026-10-13); review r3 C-1, M-1; review r4 I-1; review r5 I-3; §2.1 successor command (owner 2026-10-13). **New in fold r2 (2026-10-13): approve. Changed by fold r3 (2026-10-13): re-approve. Changed by fold r4 (2026-10-13): re-approve. Changed by fold r5 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve.** |
| AT81 | create `--supersedes --room` on a card with a hot seat, @<h> not in `--replace` and the successor's shapes (its `--shapes` or template) use @<h>, without `--hot-child`: refusal | "seat @<h> is the hot seat: a room successor gives it a new round of the same child, <P>/<len>/<j>: give " followed by H-R's hot flags and source line (§2.1 "The successor command"); then "to give the hot seat a new child instead, add `--replace @<h>`" | review r3 I-1; review r4 M-2, M-10; §2.1 successor command (owner 2026-10-13); minors audit (r5 M-2, r7 M-1). **New in fold r3 (2026-10-13): approve. Changed by fold r4 (2026-10-13): re-approve. Changed by fold r6 (2026-10-13): re-approve. Changed by fold r7 (2026-10-13): re-approve.** |
| AT82 | create `--supersedes` with `--hot-child` naming another letter or length than the hot seat's child takes: refusal | "`--hot-child <X>:<len>`: seat @<h>'s hot child on this card is <reason>: give `--hot-child <Y>:<len'>`", <reason> one of: with `--replace @<h>` and @<p> kept, "a child of <P>, its parent, which seat @<p> keeps"; with `--replace @<h>` and @<p> seed-replaced, "a child of <P'>, which replaces its parent <P> at seat @<p>"; without `--replace @<h>` (a room successor), "the same child <P>/<len'>/<j>, as the card it supersedes names it"; <Y> the letter <reason> names; <len'> the given length in the first two forms, the entry's in the third | review r3 C-1, I-1; review r4 N-1. **New in fold r3 (2026-10-13): approve. Changed by fold r4 (2026-10-13): re-approve.** |
| AT83 | create `--supersedes`, `--replace @<p>` with a new seed (seed replacement) while @<h> is not in `--replace`: refusal | "`--replace @<p>` gives seat @<p> a new seed, and seed <P> at @<p> is the hot seat's parent: seat @<h>'s child is a child of <P> too, and a successor never keeps it. Add `--replace @<h>` and " followed by H-S's hot flags, then ", <P'> the new seed's letter, " and H-S's source line (§2.1 "The successor command") | review r3 C-1 (sweep 1); §2.1 successor command (owner 2026-10-13). **New in fold r3 (2026-10-13): approve. Changed by fold r6 (2026-10-13): re-approve.** |
| AT84 | create `--supersedes` without `--room` (carry-over), @<h> not in `--replace`, with `--hot-child`: refusal | "`--hot-child`: this successor keeps seat @<h>'s hot child and its key, as it keeps every seat not in `--replace`: add `--replace @<h>` for a new child (always, when the hot device was lost or stolen); or drop `--hot-child`; or `--room` for a room successor, which derives the same child at a new round" | review r3 M-6; review r6 M-4 (owner 2026-10-13). **New in fold r3 (2026-10-13): approve. Changed by fold r6 (2026-10-13): re-approve.** |
| AT85 | create `--supersedes --room`, @<h> not in `--replace`, the predecessor's child retired by an input of the run: refusal | "seat @<h>'s hot child <P>/<len>/<j> is retired by <input>: a room successor keeps the same child, and a retired child goes on no card: add `--replace @<h>` for a new child" (<input>: "`--retire-child <P>/<len>/<i>`" or "set <id>, given with `--compromised`") | review r3 I-1. **New in fold r3 (2026-10-13): approve.** |
| AT86 | lost-or-stolen, a letter item (`@<L>`, `ms1@<L>`, `signer@<L>`) naming any letter but a seatless hot parent's: refusal | A letter no seat has: "`<item>`: letter <L> fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`". Or, a letter a seat has: "`<item>`: letter <L> is seat @<i>'s: name it as `@<i>`, `ms1@<i>` or `signer@<i>`" (for the hot child's letter, "… or the hot device as `hot`") | review r3 sweep 2; review r4 M-6. **New in fold r3 (2026-10-13): approve. Changed by fold r4 (2026-10-13): re-approve.** |
| AT87 | lost-or-stolen, `--root-letters` naming a letter no seat of the cards given carries: refusal | "`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the letters again from the line \"root <n> made letters …\" in the creator's kit notes, or from the journal's setup page" | minors audit (r1 M11). **New in fold r7 (2026-10-13): approve.** |
| AT88 | create `--supersedes`, a `--replace` seat but the hot seat whose letter no `--seeds`, `--word1` or `--seat-map` names: refusal | "`--replace @<i>`: name the seed seat @<i> takes: for a new seed, `--word1 @<i>=WORD1` with its first word, or the seed in `--seeds`; for the same seed at a new round (a privacy change only, never after a loss, theft or departure), `--word1 @<i>=WORD1` with that seed's own first word" | minors audit (r2 M-D, M-E). **New in fold r7 (2026-10-13): approve.** |

### 7.3 New open items (from the walk)

**O28. Letters run out: what carries into the new set** (walk J-E7; ties
J-D3). The owner: "I haven't a clue. I presume migrate to new Refugium
wallet". AT17 says only "a new seed set". What is undecided is which
seeds may carry into it, and how round-0 key reuse is avoided there.
- **A. Nothing carries.** Every seat of the new set gets a new seed (or
  a new root's child); its letters start again at A … P. No key can
  repeat, even after a false `--no-other-cards-on-these-paths`. Cost:
  every holder makes a new seed and plates.
- **B. Uncompromised seeds carry, on new rounds.** A seed never
  compromised may fill a seat of the new set, keeping its letter, on a
  round above every round it had anywhere in the old chain (today's move
  rule, SPEC:12376-12388). Every card of the old chain is given as
  `--sibling`, so the collision test refuses a repeat
  (SPEC:22434-22441). New seeds take letters free in the new set; a
  letter a retired seed of the old chain used may come back, which
  today's `create` warns of (SPEC:12403-12405), and the old plates carry
  the "old set" label. A root-made seed carries only as an ordinary
  seed, given by its words or key (R-Q9). Cost: it rests on the honest
  sibling answer (J-D3's gap).
- **C. As B, but carried seeds also take new letters.** It removes the
  two-seeds-of-one-letter warning but forces new plates for carried
  seeds, which is most of A's cost.

Recommendation: **B**. It is the existing move rule applied to a chain,
keeps every plate that is still safe, and the only new risk is the one
J-D3 already documents (AT17, AT18 end with it). The J2 spec writes the
procedure "A new set when letters run out" from the ruling. **Ruled** (owner 2026-10-12).

**O29. How `mr lost-or-stolen root` learns the root's letters** (§4.5).
The owner expected `root` to "expand to every root-made seat" (walk
J-E1), but no card records which letters a root made; only the
creator's kit notes do (`crates/mr-codec/src/error.rs:604-616`).
- **A. `--root-letters <L>,<L>…`, required with `root`** (AT34), copied
  from the creator's kit notes or the journal's setup page, which gains
  the line "root made letters LIST" (AT70). Stateless; no wire change.
  An heir whose kit lacks the line asks the helper or reads the journal.
- **B. J1 writes the root's letters on the card.** A wire field, decided
  in J1 under the binding rule; first cards made before J1 lack it; and
  a card that names root letters tells a finder which plate is a root.
- **C. Assume every seat not in `--held` is root-made.** No input, but a
  co-signer's own seed would be reported compromised: a wrong verdict.

Recommendation: **A**. **Ruled** (owner 2026-10-12).

**O30. The pointer to a procedure page** (walk J-B3). The walk proposed
printing "see: mr help procedure adding-a-person"; that form does not
exist (§5.1: clap's built-in `help` takes a subcommand name, and `mr help
procedure` exits with "error: unrecognized subcommand").
- **A. Titled sections in `mr --help`**, as the thirteen procedures are
  today (`crates/mr-cli/src/main.rs:46-49`); the pointer reads "see
  \"<title>\" in `mr --help`" (AT17, AT32). No new verb. Cost: the page
  is found by searching a long help text.
- **B. A `mr procedure <name>` verb** that prints one page (and with no
  name, the list), from the same text as `mr --help`'s sections; the
  pointer reads "see `mr procedure <name>`". Cost: one more verb, outside
  the binding rule's text-only list for J2 and J3, so it lands in J1.
- **C. The walk's form, `mr help procedure <name>`,** which needs
  `help` taken over from clap.

Recommendation: **B**: a panicking user gets one page by name, the
closest to what the owner reached for, without fighting clap. AT17 and AT32 take the B form in the J1 spec, which names each page. **Ruled** (owner 2026-10-12).

**O31. How `create --supersedes --root -` knows which seats the old root
made** (§3.3; review r3 advice, sweep 1; owner 2026-10-13: not decided,
for the J2 spec). The O22 check and AT22 need the old root's seats (the
hot seat whose parent's seat is root-made included, §2.1), but no card
records which letters a root made (O29), and the old root is never given
again (R-Q9). The J2 spec must name the input. One candidate is
`--root-letters <L>,<L>…`, `mr lost-or-stolen`'s flag (AT34), taken by
`create` in that run and copied from the creator's kit notes or the
journal's setup page (AT70). Until it is decided, AT22 cannot be printed.

---

## 8. Journeys walked with the owner

All walked on 2026-10-12 (W1: J-A, J-B; W2: J-C to J-H). Each journey
names its findings; where each landed is in
`design/agent-reports/fold-j-walk-fold-author.md`. The steps below are
the journeys as drafted for the walk, corrected where a finding showed a
step wrong.

**Cast** (illustrative): Alice is the creator; her root made letters B, C
(hers) and D (heir Bob). Carol is a co-signer with her own seed, letter F,
with its own ms1 plate. The first card has shape 0, a 2-of-3 of B, C and F
with Bob's D on a timelocked heir path, and shape 1, Alice's B and C
alone. Room is 16. There are kits for Alice, Bob and Carol, and Alice
keeps a journal. At each step, ask the three questions: what the user
holds exactly, what `mr` does, and what else they might do.

**J-A. Carol's seed plate is stolen.** Walked 2026-10-12: J-A1 (§5.1,
AT52), J-A2 (§4.5, superseded in part by J-E8), J-A3 (§3.2, AT16), J-A4
(AT47), J-A5 (§4.2 procedure 2, AT49), J-A6 (§4.2, AT47), J-A7 (§5,
AT68, AT73), J-A8 (§4.5, AT37, AT48). Divergence "creator unreachable"
walked as J-A8.
1. Carol holds her kit, minus the plate. She tells Alice the same day
   (AT52). Alice runs `mr lost-or-stolen CARD ms1@2 --held @0,@1 …`
   (§4.5). The plate is stolen, so there is no urge to apply.
2. Alice holds every card copy. She labels the cards "COMPROMISED SEAT
   @2 (letter F) <date>: take no address from shape 0" and stops handing
   out from shape 0.
3. `mr member CARD --shape 0 …` for each funded member: is there a path
   on which F alone spends? (No: 2-of-3; F plus Bob's D after the lock,
   so check the deadlines.)
4. Carol makes a new ordinary seed, fresh letter G, with a new ms1 plate.
   `mr create --supersedes CARD --replace @2 …`: shape 0 is "swept",
   shape 1 is "carried over".
5. Alice engraves the successor and every kit gets it; `verify --digest`
   and `verify --keys --card CARD` at each kit; journal entries.
6. `mr address SUCC --shape 0 --kits-updated <d>` gives the sweep
   destination. Alice and Bob or Carol sign the sweep of shape 0. Shape
   1 is untouched.
7. The old card is labelled "old set …, replaced by …".

Divergences to probe: Carol only *lost* the plate and declines the urge;
Alice forgets `--card` on `verify`; a deposit arrives at shape 0 after
step 2.

**J-B. Add grandchild Gina as heir 3** (addendum). Walked 2026-10-12:
J-B1 (§3.1, AT20, AT21), J-B2 (§3.1, AT21), J-B3 (§3.1, §5.1, AT32,
AT58; pointer form O30), J-B4 (§5, AT59, AT69), J-B5 (§2.2, AT3, AT4).
1. Gina makes an ordinary seed; its letter must be fresh (say H).
2. `mr create --addendum-to CARD --card … --no-other-addenda --shapes
   gina.shapes …`. Alice holds the keys of every seat the new shape uses.
   `create` prints no address, only the command for after the kits.
3. Engrave; Gina's heir-plate check; every kit gets the addendum;
   `verify --digest`; journal.
4. `mr address ADD --kits-updated <d>`. Bob, holding only his old kit,
   sees "this set may have addenda" when he decodes the first card.

Divergences: Alice types `--kits-updated` before Bob's kit has the
addendum; Gina brings her own seed and its fixed letter is Carol's F
(refused, O21: what does Gina do next?); Alice skips `--no-other-addenda`
because she thinks there are no other addenda; Alice gives
`--no-fingerprints` (refused, O25); Alice tries `--root -` to back Gina's
seed with her root (refused on an addendum, §3.3); Alice forgets the T21
check before engraving (O24).

**J-C. Bob holds an old kit after a successor** (the predecessor only).
Walked 2026-10-12, with Bob as co-signer on shape 0: J-C1 (§2.4, AT13,
AT54), J-C2 (§2.4, AT11, AT12; checked: `verify` does not name shapes
today), J-C3 (§5.1, AT53), J-C4 (§2.4, §5.1, AT55, AT56; step 3
corrected), J-C5 (§2.2, AT3, AT5; ruled A), J-C6 (out of fold J).
1. Bob sees a zero balance on shape 0 and asks Alice whether to dispose
   of his key material. The answer is no: his seat is live on the
   successor (AT13, AT54).
2. What tells Bob a successor exists? The "may have addenda" line, the
   label on his old card, the journal, or Alice's call.
3. With the successor (corrected, walk J-C4: `export` is the heir's
   tool): Bob runs `mr verify SUCC --card OLD` (AT12: it belongs to the
   set; his seat is still live), puts SUCC in his kit and keeps OLD
   (AT53), and registers SUCC's policy on his signer with the command
   his kit notes give (`member … --for-spend --as policy`, AT5). If Alice
   is unreachable he asks the heir (AT52). As an heir, Bob would instead
   run `mr export OLD --card SUCC` (§4.2 procedure 7).

Divergences: Bob destroys the old card because "it's retired"; Bob
sweeps shape 1 from the old card (the same addresses).

**J-D. Room runs out.** Walked 2026-10-12: J-D1 (§3.2, AT18), J-D2
(§2.1, §3.2, AT18), J-D3 (§3.2; checked: the sibling check catches it
only when the old card is given; AT17-AT19), J-D4 (§3.2, AT19).
1. Alice wants a 4th shape; `create --addendum-to` refuses for lack of
   room (or for the chain's shape cap of 8, O5).
2. The way out is a room successor: a full move with new rounds on every
   seat, every funded member swept, and new mk1 plates in every kit.

Divergences: Alice makes a new first card instead (losing the chain);
she uses `--room 0` on the successor.

**J-E. The root plate is lost** (where it is, is unknown). Walked
2026-10-12: J-E1 (§4.5, AT38, AT39; `root` needs O29), J-E2 (§5.1,
AT57), J-E3 (§4.5, AT36), J-E4 (§4.2 procedure 2, AT60; ruled A), J-E5
(§4.2 procedure 3, AT64), J-E6 (§4.2 procedure 3, AT63), J-E7 (§3.2,
AT17; open O28). The owner treated the plate as stolen and replaced D
too.
1. Procedure 1 urges Alice to treat the plate as stolen, also because its
   whereabouts are unknown (O20). She decides and writes the journal
   entry.
2. If she treats it as stolen: B and C, the hot seat if B is its parent,
   and D are all compromised; only seat F survives. Procedure 2's steps
   1-3: labels, race check, and a waypoint on a seed made by dice
   (O26).
3. She chooses a **new root** at the successor (O22). She runs `mr root`
   by dice, with a mask of fresh letters (say H, J, K), then `mr create
   --supersedes CARD --root - --root-first-card --replace @0 --replace
   @1 --replace @3 …`. `create` accepts, because the successor replaces
   every root-made seat. T10 runs against CARD's seats; the attestation
   is printed back (O23). She checks Bob's new heir plate.
4. T21: with the new root plate out, `mr child --check … SUCC --card
   CARD` must pass before engraving (O24). Engrave, update every kit,
   journal entry, sweep both shapes, waypoint into the successor.

Divergences:
- she replaces only @0 and @1 and keeps D on the old root (the `--root`
  refusal, O22);
- she gives the OLD root plate, found again, with `--root` (T10 refuses);
- the plate turns up a month later, mid-move;
- letters run out (a new seed set).

**J-E2. The root plate is known destroyed** (it burned in a house fire;
Alice declines the urge). Walked 2026-10-12: J-E8 (§4.1, §4.5,
AT41-AT44; approved), J-E9 (§4.5, AT35, AT50, AT51; approved), J-E10
(§4.2 procedure 5, §5, AT65, AT70), J-E11 (§4.2 procedure 5, AT43).
1. `mr lost-or-stolen CARD --destroyed root --root-letters B,C,D --held
   @0,@1 …`, then procedure 5: act **now** (O27). Her signers still
   hold B and C; Bob's D is on his own plate.
2. Route (a): each of her signers shows its seed's words, and she
   engraves ordinary ms1 plates for B and C. Journal entry. No funds
   move.
3. Or route (b): a successor now, with a new root (O22, since it replaces
   B, C and D) or with ordinary seeds; Bob exports his key at the new
   path from his own plate.

Divergences: one signer cannot show its words; a signer fails before she
acts (that seat is lost); she waits "until convenient".

**J-F. Alice's signer is stolen** (it holds seed B). Walked 2026-10-12:
J-F1 (§4.2 procedure 2, §4.5, AT40), J-F2 (§4.2, AT61), J-F3 (§3.2,
AT16, AT62), J-F4 (§3.3, AT22; ruled A).
1. Treat it as procedure 2 for seat @0, assuming the thief has B's
   passphrase too.
2. Shape 1 (B and C) is compromised, and so is shape 0. Race check on
   shape 1: does B alone spend anywhere?
3. Successor replacing @0 with a fresh-letter ordinary seed; the root
   still backs C and D.

Divergences: the signer held two seeds; Alice's signer was also the hot
device; Alice tries to give a new root for B's replacement alone
(refused, O22: the successor keeps C and D, which the old root made).

**J-G. Alice forgets the root passphrase.** Walked 2026-10-12: J-G1
(§4.2 procedure 6, §5.1, AT66), J-G2 (§4.2 procedure 6, AT66), J-G3
(§4.4, §5, AT56, AT71, AT72).
1. Her rehearsal line fails. She follows "A forgotten passphrase".
2. Route (a) where her signers show their words, else (b) (O15). Journal
   entry.
3. The root plate is kept, or destroyed when?

Divergences: she remembers it a week later; Bob's heir plate was made by
the same root.

**J-H. Alice gives her old root again** (the T10 refusal). Walked
2026-10-12: the owner did not reach for the root; he made a new set
with different seeds, reusing the card's shapes ("this way I know her
shapes are the same as mine"), which shares nothing. J-H1, J-H2 are out
of fold J (FU `mr-create-shapes-from-card`). The root has no spare
letters (J-B1), and T10 refuses the old root.
1. Two years on, Alice's sister asks Alice to set up a second family's
   wallet. Alice holds her root plate and thinks "it has unused
   letters".
2. `mr create --root - --root-first-card --sibling CARD …`. The sibling
   question is mandatory, so CARD is given. T10 refuses: "root 1 made
   seat @0 of <CARD's id> …" (O23).
3. The way out is a new root by `mr root`, this new set's first card,
   whose letters skip those the given cards use (O11).

Divergences: Alice answers `--no-other-cards-on-these-paths` falsely, so
T10 sees nothing: only the attestation and its printed-back line stand
between her and a re-made seed (R-Q11's warning, O12); she uses a new
round to dodge the sibling question.
