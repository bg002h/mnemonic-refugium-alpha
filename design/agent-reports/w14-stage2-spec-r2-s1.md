r2 s1: 0C/4I/6M/1N

# W-14 stage 2 spec, review r2, slice S1 (roles and the seatless creator)

Reviewer: independent, Opus xhigh, read-only on `/scratch/code/shibboleth/mr-spec-w14-stage2`
(branch `spec/w14-stage2`, head `8a433df8`, base `dd7cf5c7`). Brief
`refugium-coordinator/coordinator/briefs/w14-stage2-spec-r2.md`. Slice: §11.2 items 1-4 and 10
(errata E61 items 1-4, 10), their TRACE rows, WORDING_REVIEW W14S2-W1 to W22, W38-W42, W49-W51,
W58-W60. Measurements use the built `mr 0.1.0-dev (b08d6c64-dirty)` (code = `dd7cf5c7`, no
`crates/` diff to the head), `CARGO_TARGET_DIR=/scratch/cache/w14-stage2-spec-target`, regtest test
seeds A and H and keys K0, K1 of the TRACE block's Q only. Scratch `/scratch/cache/w14s2-r2-s1/`
(removed). No mutated tree was needed.

**No C anywhere** in what I read (slice or outside it).

## C and I findings

### I-1 [author] A gift kit's cheap-hot-wallet note suggests `<name>=gift:…,hot`, which `create` refuses

**Location.** §7 `create`, the kit notes' cheap hot wallet note, L28603-28630: "or list the hot
child in this kit's role (`<name>=<role>:…,hot`) …", dropped only "in an **heir's** kit whose rerun
… fires, **or whose role with `hot` would hold every seat**" and in "A helper's note" (L28629).
§5c gift bullet, L16077: "A gift role lists no `hot`, "role <name>=gift lists `hot`: a gift
recipient's kit holds no hot child"". The gift bullet's general rule, L16039-16066 ("its condition
counts a gift kit as an heir kit"; differences "only where this bullet says so"). Build impact (1).

**Failure.** The note prints in every kit that cannot restore the cheap hot wallet. The build
(`kits.rs` `cannot_restore`, L4698) drops the clause only for `Role::Helper` and for an heir whose
rerun fires or whose `hot` would hold every seat. A gift kit is neither, so it gets the clause, read
literally from the general rule or from today's code. Measured: QOH plus `--hot-child A:24
--first-hot-child A`, with the device's name on stdin, exits 0. Heir bob's notes hold "the cheap
hot wallet A/24/0:86:0 has no heir path and is not restorable from this kit: keep in it only what
you accept losing, or list the hot child in this kit's role (`bob=heir:H,hot`), which puts child
24/0's own ms1 plate here and spends this wallet today; …". On QOHG (bob=gift:H) with the same hot
child, the same note reads "(`bob=gift:H,hot`)". Followed literally, that value is refused at
parse, exit 1: "mr: role bob=gift lists `hot`: a gift recipient's kit holds no hot child" (the
spec's own text, row `w14s2_role_gift_hot_refused`). QGF plus `--hot-child H:24` reaches the same
point (the parent is erin's, an executor with letters): dana's gift kit then prints
`dana=gift:A,hot`. A Sonnet builder must either print an unrunnable value or decide by itself to
drop the clause. No row reaches the case. Likelihood test: condition (2) fails, because a kit
prints a role value to type that fails as printed. So it stays I, though the run fails closed.

**Fix text.** §7 `create`, after "A helper's note omits that clause too, since a helper lists
nothing (*default*, E29)." insert:

> A gift recipient's note omits it too, since a gift role lists no `hot` (W-14 stage 2, §5c *Kits
> by role*; review r2 S1 I-1), and so does an executor's without letters, whose kit is a helper's.

In the gift bullet (L16063-16064), "(G12's words, no every-seat refusal, no `hot`, its own
hot-parent words)" becomes "(G12's words, no every-seat refusal, no `hot` and so no "or list the
hot child …" clause in its cheap hot wallet note, §7 `create`, its own hot-parent words)". Build
impact (1) and FOLLOWUPS `w14-stage2-build-impact` (1) append "; a gift recipient's cheap hot
wallet note without the "or list the hot child …" clause". New TRACE row (Kind O, §7 `create` the
kit notes) `w14s2_gift_hot_child_note`: "QOHG plus `--hot-child A:24 --first-hot-child A` (the
device's name on stdin): exit 0; bob's kit notes hold "the cheap hot wallet A/24/0:86:0 has no heir
path and is not restorable from this kit: keep in it only what you accept losing; the creator
restores it from seed A (with no passphrase, as it was given when this card was made) at child
24/0" and no "`bob=gift:H,hot`"; control, QOH plus the same: bob's (heir) note holds "… or list the
hot child in this kit's role (`bob=heir:H,hot`), which puts child 24/0's own ms1 plate here and
spends this wallet today; …" (measured at `dd7cf5c7`)".

### I-2 [fold-r1] Row `w14s2_gift_root_plate_check_runs` (T5) expects the root child's plate line on stderr; it prints on stdout

**Location.** TRACE L7603: "RG1: exit 0; stderr holds "for dana's kit: letter B, no passphrase"".

**Failure.** The line is a kit plate line (`kits.rs` L2072, pushed to `prints`, emitted by
`kitrun.rs` L368 `r.line`, which is stdout). The spec gives no stream, and §7's secret-print
sentence does not cover it, because the line is not secret. The existing test
`fi7_kits::fi_kits_heir_plate_line_no_passphrase` asserts the heir form on stdout (`out(&o)`), and I
ran it: PASS. That test is not in *Tests that change*. So T5's first assertion fails on every run
of a correct build. The builder must either move the line, which breaks an unlisted test and
changes a stage-1 output, or rewrite the row. This is the same class the architect re-graded I
(S2 M2-M6): a RED row whose expected output fails on every run.

**Fix text.** In T5's Rule, replace "stderr holds "for dana's kit: letter B, no passphrase"" with
"stdout holds the line "for dana's kit: letter B, no passphrase" (a plate line after the kits, as
`fi_kits_heir_plate_line_no_passphrase` reads an heir's)".

### I-3 [fold-r1] Row `w14s2_gift_later_plate_check_runs` (T6) pins the later-card heir plate check with one mk1 placeholder; the spec form and the build print two

**Location.** TRACE L7604: "its closing checklist holds once "before sealing erin's bag: `mr verify
MR1_CARD --network regtest --set-id 73254c2c98416e7d --seeds \"ERIN_PLATES\" --keys
\"ERIN_BAG_MK1_PLATE_1\" <chain cards>`, …"". Spec §5e L23605-23611 (the form T6 instantiates):
"`--keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\" <chain cards>` … and so on".

**Failure.** `error::heir_plate_check_chain` always prints both placeholders, and the stage-1 J2 rows
pin both (TRACE L6651 `fj2_heir_check_successor`, "BOB_BAG_MK1_PLATE_2 left out" at run). F4 changes
the form only for a kit that holds no mk1 plate. Erin's QSGA kit holds one: on a later card, the
chain-key plate of seat @0 is listed "if this kit is new to this set" (measured on QSGA's card,
roles `erin=cosigner:H`: "if this kit is new to this set: mk1 plates: seat @0 (letter A, round
0)"). So T6 quotes a command the spec does not print, and the builder must stop or change a printed
form. The run itself works. Measured at QSGA's card (73254c2c98416e7d): `mr verify <QSGA> --network
regtest --set-id 73254c2c98416e7d --seeds "<H>" --keys "<@0 plate, minted by QSGA's printed mk
encode line with K0's xpub>" --card <QSGF>` exits 0, last line "verify: passed".

**Fix text.** In T6's Rule, replace "`--keys \"ERIN_BAG_MK1_PLATE_1\" <chain cards>`, …" with
"`--keys \"ERIN_BAG_MK1_PLATE_1\" \"ERIN_BAG_MK1_PLATE_2\" <chain cards>`, ERIN_PLATES that bag's
ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and
ERIN_BAG_MK1_PLATE_1, ERIN_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each".
In its run, after "ERIN_BAG_MK1_PLATE_1 the mk1 plate of seat @0 (…)", add "and
ERIN_BAG_MK1_PLATE_2 left out (the bag holds one mk1 plate)".

### I-4 [author] Row `w14s2_role_gift_spends_today`'s control leg expects the spends-today text, but the every-seat refusal fires first

**Location.** TRACE L7601: "control, `bob=heir:A,H`: today's heir text "mr: heir bob's kit spends
today: … (@0): the heir never holds a path that spends today"". The order is §5c *Role grammar and
refusal order*: "an heir that holds every seat, over every heir role, then an heir or a gift that
spends today".

**Failure.** On QOH's two-seat card, `bob=heir:A,H` holds every seat. Measured: QOH with `--role
alice=creator:A --role bob=heir:A,H` exits 1, "mr: heir bob's kit would hold every seat: the heir
never holds every seed". The leg fails at RED and at GREEN, since the heir keeps the every-seat
refusal, and the builder stops. The gift leg is right: a gift takes no every-seat refusal, so G12
fires with "(@0)".

**Fix text.** Replace the control clause with "controls: `bob=heir:A,H`: exit 1, "mr: heir bob's
kit would hold every seat: the heir never holds every seed" (the every-seat refusal comes first; a
gift takes none); QOH with `--role alice=creator:A,H --role bob=heir:A`: exit 1, "mr: heir bob's kit
spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch 0
(@0): the heir never holds a path that spends today" (both measured at `dd7cf5c7`)". With
`alice=creator:A` alone the run is refused first by "no kit holds seed H: …" (measured).

## r1 Importants (S1 I-1 to I-3), closure as folded

- **r1 I-1** (gift reads of heir texts): closed in text. F2 (L16039-16066) makes the gift's reading
  general and names its exceptions. Each site (a)-(g) checks out against the code's `Role::Heir`
  readers (33 sites, grepped). (a) and (c) are pinned by T5 and T6, (d) by T7, and the J11 leg of
  (g) by T5's second leg. Two of the rows that pin them are defective: I-2 and I-3. One heir reader
  the general rule makes wrong for a gift is I-1.
- **r1 I-2** (bare creator `--seeds` commands): closed. F3, F5, F6. T9's command was re-run on QGF's
  card: `--set-id 93948954d41b850e --keys K0 K1` exits 0, "verify: passed, but seats @0, @1 are only
  filled"; the seat-check form gives the same. T8's helper form matches today's helper AT53 at
  zed's QSGA kit, character for character. The later-card first line has no chain cards today
  either (measured on a QOHA-like addendum), so F3's one text serves both. No other creator command
  takes the creator's seeds (QSGA's creator kit and closing checklist were grepped).
- **r1 I-3** (no-mk1-plate gift kit): closed. F4 covers the label (with its `upgrade` form), the
  open note's command and gloss, the plate check in both runs, and the open line's clause. T10's
  runs were re-measured by the architect (M3); see M-6 for its `upgrade` leg.

## 1. Create-input table

Every flag was checked against `mr <verb> --help` of the built tree. `mr child`: `[--check]
[--network] [--letters] [--card] [MR1_CARD]...`. `mr verify` and `mr export` have every flag named
below. `mk encode` takes `--xpub --origin-fingerprint --origin-path --policy-id-stub` (run). Only
`create` and `upgrade` take `--role` or `--heir-card`.

| # | Printed command or value (where) | Stage 2 adds | Verdict |
|---|---|---|---|
| 1 | W-REGROW `mr child --network <net> --letters <L> MR1_CARD` and its bracket (stderr, creator kit) | none | runs (RG1, RG2, RG3 rows) |
| 2 | W-LOUD "override: --accept-creator-cannot-spend" | the flag on `create`, `upgrade` | per spec (QMSF, U1 rows) |
| 3 | no-creator, trailing-colon, creator-other-token, duplicate remedies | tokens, bare `creator` | per spec; each leads to a taken run or the next rule's refusal |
| 4 | bare creator's first line `mr verify MR1_CARD --network <net> --set-id <id> --keys "KEY_1" "KEY_2"` | — | runs (re-measured, QGF) |
| 5 | bare creator's seat-check step `mr verify MR1_CARD --network <net> --keys …[ <chain cards>]` | — | runs (QGF); chain form is today's `--card` |
| 6 | bare creator's AT53 helper form | — | runs (T8; architect M5) |
| 7 | closing open, sealed and executor lines for the new roles | — | runs (rows); the executor line at an `executor` role target is today's helper form |
| 8 | the move's step (2), both forms | — | runs (row) |
| 9 | no-mk1-plate `mr export MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" THEIR_KIT_SEAT_CHECKS --height HEIGHT --time TIME` | — | runs (T10, first card); the `upgrade` leg is not run (M-6) |
| 10 | gift heir plate check, root run, no `--keys` | — | runs (T5); T5's stream is wrong (I-2) |
| 11 | gift heir plate check, later card | — | runs (measured); T6's pin is wrong (I-3) |
| 12 | executor note for a gift (`mr verify --digest`, `mr export … --keys EXECUTOR_KIT_PLATES …`) | — | today's form; no stage-2 row runs it (M-6) |
| 13 | re-mint item with `--role alice=creator`, `--role dana=gift:A`, `--accept-creator-cannot-spend` | tokens, flag | no row re-runs a re-mint (create-advice M9 class; r1 noted) |
| 14 | **cheap hot wallet note `(<name>=gift:…,hot)` in a gift kit** | — | **fails as printed (I-1)** |
| 15 | bag-serial line's `mk encode …` route at a bare creator | — | runs, but names no seat (M-1) |

## 2. Case table (✗ = undecided or wrong)

**A refuge the creator holds no seat of (item 4).** These cells are decided, as r1 tabulated:
seated with and without the flag; seatless with no root, with and without the flag; one root; two
roots; a later card with `--root-letters`, and without it (W-LOUD, deferred M-10); the hot seat;
two W-LOUD refuges; an addendum; `upgrade`; the order against the role refusals and the root.
W-LOUD in a `--root -` run is decided too: it prints no root-refusal tail, because that tail is for
mask and key refusals only. Still deferred: a new-root successor (r1 M-2), W-REGROW on a
successor (r1 M-3), and the stderr order of a mixed card (r1 M-1). No new ✗.

**Bare creator (item 4).** These are decided: parse, `creator:`, no creator, two creators, the
other token, kit contents, AT4, AT53, the first line off `--root`, the seat-check step, J11 (none),
T20 (unchanged, F3), and `--heir-card X=executor:alice` (refused). Four cells read oddly but are
not wrong: the bag-serial line's mint route (M-1), AT72 at a W-LOUD creator (M-2), T20's "for your
seat" (M-3), and the hot note's "the creator restores it from seed <P>" (M-4).

**`gift` (item 1).** Decided, all through the general rule and its listed exceptions: the letters,
the bare form, `hot`, the parent, G12 at `create` and `upgrade`, no every-seat refusal, card modes,
the label, the executor note, plate checks, md1 copies, J11, owner-cold, the closing lines and T6.
✗: the cheap hot wallet note (I-1).

**`executor` (item 1).** Decided by kind: kits, header, AT52, AT53 form, the closing line, the move,
T6 and the `--heir-card` target. Deferred: the role word in "co-signer <name> holds seed <L>, the
hot child's parent" (r1 M-7).

**Several roles (item 2).** Decided: one kit per (name, role), the duplicate, the creator's other
token, "<name> (<role>)", the per-name tables, one mode per name, and a letter in two roles of one
name (warned "seed <L> is in two kits", design note L340). Deferred: r1 M-8, M-9, N-3.

**`--heir-card` (item 3).** Every refusal and order cell is decided. Deferred: r1 M-13.

**`upgrade` (item 10).** Decided: the tokens, several roles, `--heir-card` for a gift (T7), the
flag, W-LOUD only, the md1 copy lines, the no-plate label, G12's epoch-0 form, and the bare first
line (off `--root`). Nothing new.

## 3. Advice lens

- The cheap hot wallet note in a gift kit names a role value `create` refuses (I-1).
- W-REGROW, W-LOUD and their override were followed in each set shape. Each holds as r1 found
  (MD1's "printing no words" was re-checked through RG2's measured wrong-plate runs).
- The bare creator's bag-serial line tells her to mint "the mk1 plates of the seats your seeds fill
  … from your seeds", with an `mk encode` that names no seat. It never says that her own kit
  already holds an mk1 plate of every seat (M-1).
- AT72 tells a W-LOUD creator to "move any late deposit to the live card", which she cannot sign
  (M-2).
- In a `--root -` run, T20 says the run "passes when it exits 0 and prints, for your seat, …", and a
  bare creator has no seat (M-3).
- Kits made before this stage: the re-mint item names the Δ explicitly (measured on QOH without
  `--delta-blocks`: "`--delta-blocks 65536`"), so a stage-2 re-mint of a pre-stage-2 kit makes the
  same card. No earlier kit holds the new tokens.

## 4. Run what you print

These text rows have a `_runs` sibling, and `w14s2-runs-owed` holds all 15 printed rows with their
allowlist lines: `w14s2_wregrow_one_root`, `w14s2_wregrow_two_roots` and
`w14s2_closing_checklist_new_roles`. `trace-runs-check.py` exits 0 (0 new).

No row runs these commands:
- the cheap hot wallet suggestion at a gift (I-1);
- T10's `upgrade` label command;
- the gift executor note's commands (`w14s2_heir_card_executor_target` pins only "…");
- a re-mint with the flag.

The last three are M-6, or the r1 note for the re-mint.

## 5. Deferred minors in touched text, re-graded

- r1 S1 M-4 (G16 "nobody can spend it" beside W-REGROW): F10 rewrote G16. It stays M, because the
  warning errs to caution and W-REGROW beside it tells the truth.
- r1 S1 M-6 (AT21's "only the creator's and the heirs' seeds"): F2 now names AT21 an exception. It
  stays M and is carried to stage 3.
- r1 S1 M-8 (AT52 <heir> includes the kit's own name): F2 restates AT52 as heir-only. It stays M.
- r1 S1 M-9 (two bags of one name, one placeholder): F4 adds a no-plate form. It stays M, because
  each line's gloss says "that bag's".
- create-advice M9 ("TRACE … runs each"): it is still not met, for the gift's cheap hot wallet
  value. That gap is now I-1; the rest is unchanged.
- create-advice M5 (`upgrade`'s stage-2 part): closed by F2 and T7.

## 6. External protocol facts

S1 cites no new BIP or Core text. `mr child` (BIP-85, walk 2b) is unchanged.

## The author's known gaps (S1 part), graded

These are fully determined, with no choice left: RG1's and RG3's set ids, FX5's testnet B index,
and X's and RN's display ids. Each comes from a deterministic run. QGF's (93948954d41b850e), QSG's
(5842e27a293e9313) and QSGA's (73254c2c98416e7d) ids were re-measured and match TRACE.

## Minor (to FOLLOWUPS, `deferred-minor`)

- **M-1** [author] The bag-serial line (§5c L16420-16447) at a bare creator. `bag_step` gets no
  creator seat, so it prints "the mk1 plates of the seats your seeds fill minted again from your
  seeds … with `mk encode --xpub XPUB --origin-fingerprint FP …`" with no seat and no FP value. It
  also never names her own kit's plates, which cover every seat. The run fails closed: nothing to
  mint, and the other routes work. Conditions: a bare creator, plus a sealed bag lost or broken.
- **M-2** [author] AT72 (L25020) prints in a bare creator's kit on every room > 0 card (the default
  room is 15; QSG prints AT53). "Move any late deposit to the live card" cannot be done by a W-LOUD
  creator. Nothing wrong results: she cannot sign, and the recipient's `export` scans every card.
- **M-3** [author; F3 kept T20] T20 (L27963) says "it passes when it exits 0 and prints, for your
  seat, a line beginning `record <k> → seat @<i>`". A bare creator in a `--root -` run (RG1, the
  typical W-REGROW card) has no seat, so the pass test is vacuous for her. The run fails closed:
  "Deposit nothing until it passes". Fix: "(for a creator role with no letters, it passes when it
  exits 0)".
- **M-4** [pre-existing, reached by the bare creator] The cheap hot wallet note says "the creator
  restores it from seed <parent>" (L28610). That is false when the creator does not list the parent
  (a bare creator; also `creator:hot` today, measured). Conditions: a bare creator, plus a hot child
  whose parent another role lists.
- **M-5** [author] The build's no-kit-holds-seed remedy is "add it to the role that keeps it, as
  `--role NAME=heir:H` for an heir's seed, `--role NAME=cosigner:H` for a co-signer's, or
  `creator:H` for the creator's kit" (measured; spec L16938 quotes only its head). It names no
  `gift` or `executor`. A gift-card user who follows the heir form hits the every-seat refusal, so
  it fails closed.
- **M-6** [fold-r1] Run-what-you-print gaps:
  - T10's `upgrade` leg pins only the label's start, so its no-plate `mr export` is not run and not
    checked for "no `--keys`".
  - `w14s2_heir_card_executor_target` runs neither command of the gift executor note.
  - Both commands are today's forms, and neither row is in `trace-runs-rows.txt` as printed.

## Nit

- **N-1** [author] §7 `create` *Root mode: kits* (L27814): "The creator lists every seed she made or
  keeps, which in root mode is every root child, heirs' included (`creator:B,D`)". That is no longer
  so for a bare creator (RG1) or for RG2's alice. The sentence is unqualified, though no refusal
  rests on it.

## Fold accounting

- From fold r1 `25145c4b` (Opus xhigh, transcribing architect w14s2-r1): 0 C, 2 I (I-2 and I-3, rows
  T5 and T6), 1 M (M-6), 0 N.
- From fold-md `18e4d9ad`: none.
- The rest is [author] or [pre-existing].

## Design concern (ungraded)

MD45 (a) reads MD9's heir checks per (name, role), so one person who is an heir and a gift
recipient (TS: `bob=heir:H`, `bob=gift:I` on a 2-of-3) can spend today alone. Only the needs line
says so. The heir's "never holds a path that spends today" holds per role, not per person.
