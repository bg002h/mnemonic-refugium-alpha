r1 s1: 0C/3I/13M/6N

# W-14 stage 2 spec, review r1, slice S1 (roles and the seatless creator)

Reviewer: independent, Opus xhigh, read-only on `/scratch/code/shibboleth/mr-spec-w14-stage2`
(branch `spec/w14-stage2`, head `118141da`, base `dd7cf5c7`). Brief
`refugium-coordinator/coordinator/briefs/w14-stage2-spec-r1.md`. Slice: §11.2 items 1-4 and 10
(errata E61 items 1-4, 10), their TRACE rows (block "W-14, stage 2", L7471-7660) and WORDING_REVIEW
lines W14S2-W1 to W22, W38-W42, W49-W51. Sources read: RF L233, L238, L239; architect
`w14s2-md` (2), (4), (6), (7); architect `w14s2-spec-md` MD1-MD14 (fold `18e4d9ad`); batch3-grade
(8); design note §2.2, §10. Measurements use the built `mr 0.1.0-dev (118141da)`
(`CARGO_TARGET_DIR=/scratch/cache/w14-stage2-spec-target`; the code equals `dd7cf5c7`), regtest
test seeds only. Scratch `/scratch/cache/w14s2-r1-s1/` (removed). No mutated tree was needed.

**No C anywhere** in what I read (slice or outside it).

## C and I findings

### I-1 [author] A gift kit's reading of the heir-keyed texts outside *Heir card modes* is undecided

**Location.** §5c *Kits by role*, gift bullet, L16035-16036: "Its kit is an heir's: a card mode
(*Heir card modes*, below; `sealed` by default), seat-key lines, the bag." §5c *Heir card modes*,
L16301-16303: "every text below that names an heir's kit names a gift recipient's kit the same way".
Build impact (1) and (3) (L35205-35222), which list only G12's texts, the bag label, the executor's
note and the re-mint item.

**Failure.** "Below" may mean the mode bullets that follow the colon, the rest of §5c, or the rest of
the spec. Build impact (3), the builder's work list, names three texts. No TRACE row pins any of the
sites below for a gift kit. The design note's rule was wider (§2.2, L348-L349: "Every text that keys a
card mode on an `heir` role reads "heir or gift""); the spec narrowed it. Each site is keyed on
`Role::Heir` in today's code, and stage 2 reaches each one with a fixture TRACE already defines:

- (a) The root-mode heir plate check and its re-run branch: §7 `create` *Root mode: day-0 checks*,
  L27935-27951: "for every heir seat whose words this run printed: … "before sealing <name>'s bag:
  `mr verify …`"" (`rootrun::checklist_lines`, rootrun.rs:935). **RG1** (`dana=gift:B`, root-made,
  sealed by default): the creator seals dana's bag without the check that every heir's bag gets.
- (b) The root-mode child-plate line: §7 *Root mode: kits*, L27806-27809: "An heir's kit holds the
  heir's child's own ms1 plate (…; its line "for <name>'s kit: letter <L>, no passphrase" …)"
  (kits.rs:2072). **RG1.**
- (c) The heir plate check on a later card: §5e, L23523-23528, "whose letter a role `heir:` lists"
  (chainrun.rs:2413). **QSGA** (`erin=gift:H` is a new seat, sealed).
- (d) `upgrade`'s md1-copy lines: §6 *Upgrade and old md1 copies*, L26162-26178: "heir <name>'s card
  is sealed: take the md1 copy and any mk1 plate loose in that heir's kit into your keeping at once;
  …" and the executor form (create.rs:4231). **U1** (`dana=gift:H`, sealed by default). Without the
  line, a sealed gift recipient keeps a loose md1 copy that finds member (0, 0), where every
  pre-upgrade deposit sits. That breaks the sealed mode's guarantee ("nothing outside the bag finds a
  member of the set", L16313-16314). This is create-advice M5's `upgrade` part, which §11.2 calls
  decided.
- (e) AT53's kit forms: §5d, L22359-22375 ("the creator's, each co-signer's and each open heir's";
  "a sealed or executor-mode heir's kit … carries AT1 or AT2 and AT54 only"). This holds only
  indirectly, through `card_mode` (kits.rs:1199, 3113).
- (f) The no-fingerprint letter note, keyed on `Cosigner | Heir` (kits.rs:2831). Also §6's per-holder
  passphrase clause and the seat-line letters (`held_only_by_closed_heirs`, `seed_holder_kinds`,
  kits.rs:463-512; create.rs:2614, 4584).
- (g) The J11 line's "her role's root-made letters less every heir's" (L27858; kits.rs:3267) and
  `no_cold_owner_key`'s heir exclusion (kits.rs:4858), both for a creator who lists a gift's letter.

At each site a Sonnet builder must either stop or guess, and no row fails either way. Sites (a) and (c)
are funds-safety checks: they confirm an engraved plate before its bag is sealed. Site (d) is the
sealed mode's own guarantee.

**Fix text.** Replace L16035-16036's "Its kit is an heir's: a card mode (*Heir card modes*, below;
`sealed` by default), seat-key lines, the bag." with:

> Its kit is an heir's, and every text that keys on an heir's kit, its card mode, its bag or its seat
> reads a gift recipient's the same way, "heir <name>" reading "gift recipient <name>" (design note
> §2.2): the card mode (*Heir card modes*, below; `sealed` by default), the seat-key lines and the
> bag; AT53's kit forms (§5d *Kit notes and pages*); the no-fingerprint letter note; §6's per-holder
> passphrase clause and *Upgrade and old md1 copies* ("gift recipient <name>'s card is sealed: take
> the md1 copy …", "gift recipient <name>'s card is with executor <helper>: …"); in a `--root -` run,
> the line "for <name>'s kit: letter <L>, no passphrase", the heir plate check and its re-run branch
> (§7 `create` *Root mode: day-0 checks*); and on a later card, the heir plate check (§5e), for each
> gift seat as for an heir seat. Only these read the `heir` token alone: AT52's <heir>, the
> every-seat refusal, `hot` and its rerun, the J11 line's "less every heir's" and the owner-cold
> paths of the hot-path warnings (a creator who lists a gift's letter holds that seed), and AT21,
> AT22 and AT29 (stage 3).

(The J11 and owner-cold choice is the recommendation; the architect may rule the other way.) Add
"and every heir-kit reader the gift bullet names" to Build impact (1). Add these TRACE rows:

- `w14s2_gift_root_plate_check`: RG1's stderr holds "for dana's kit: letter B, no passphrase". Its
  closing checklist holds "before sealing dana's bag: `mr verify MR1_CARD --network testnet --set-id
  <RG1's id> --seeds \"DANA_PLATES\"`…", in I-3's form for a bag with no mk1 plate. Filled with
  dana's plate B: exit 0.
- `w14s2_gift_later_plate_check`: QSGA's closing checklist holds the later-card plate check for erin.
  Filled with erin's plate H, her bag's mk1 plates and the chain cards: exit 0.
- `w14s2_gift_upgrade_md1_copy`: U1 plus `--accept-creator-cannot-spend`: stdout holds "gift
  recipient dana's card is sealed: take the md1 copy and any mk1 plate loose in that gift recipient's
  kit into your keeping at once; …".

### I-2 [author] A creator given as `<name>=creator` meets printed `--seeds` commands that have no seedless form

**Location.**
- §5c *A refuge the creator holds no seat of*, L16158-16167. Only AT4's seedless clause is named.
- §5d AT53, L22303-22362. Its seedless form is "a helper's kit, which holds no seed"
  (`chain_text::at53(network, r.role == Role::Helper)`).
- §6 *Unengraved sets*, L26198-26201. This is the closing checklist's first line, `--seeds
  SEEDS_YOU_HOLD`, which is unglossed off `--root`.
- §5c's seat-check step, L17706-17709 (`--seeds …`; create.rs:4725 prints `--seeds "SEEDS"`).
- Build impact (4).

**Failure.** On QSGF, QGF and RG1, kit alice is a bare creator on a card with room 16. Her notes print
AT53's creator form, "`mr verify NEW_CARD --card MR1_CARD --network <net> --seeds "THEIR_SEEDS" --keys
…`", with THEIR_SEEDS glossed "your seeds, … those this kit holds and any new seed of yours … that came
with the new card". Her kit holds no seed. It holds the card, the mk1 plates and, in RG1, root plates,
which no read verb takes. So THEIR_SEEDS fills as `""`.

Measured with `mr verify <QOH's card> --network regtest --set-id 991a8997f190336a --seeds "" --keys
<K0> <K1>`: exit 1, "mr: seed 1 is empty: a stray comma? remove it, or give the seed's words". With
`--seeds` left out: exit 0, "verify: passed, but seats @0, @1 are only filled …".

The closing checklist's first line on QGF and QSGF fails the same way for a creator who holds no seed:
"this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network regtest
--set-id <id> --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes". This matters for sealing: the
gift's sealed line says "seal each bag only after your own run above passes with that bag's mk1 plates
in `--keys`" (TRACE `w14s2_closing_checklist_new_roles`, QGF), so sealing dana's bag waits on a
command that fails as printed. The seat-check step's `--seeds "SEEDS"` fails the same way on a
keys-only run.

No TRACE row runs any of these at a bare creator: `w14s2_closing_checklist_runs` runs erin's and
dana's lines only. This is create-advice M9's gap ("TRACE … runs every one").

**Fix text.** In §5c, after "…stage 2 adds no AT4 or AT5 text." insert:

> Every other printed command of a creator's kit notes or closing checklist that takes the creator's
> seeds reads a creator role with no letters as it reads a helper's kit. AT53 prints its helper form
> (`--seeds THEIR_SEEDS` and its "THEIR_SEEDS your seeds, …," clause left out, §5d). Off `--root`, the
> closing checklist's first line (§6 *Unengraved sets*) and the seat-check step (above) leave out
> `--seeds "SEEDS_YOU_HOLD"` (`--seeds …`). Each gift recipient's and executor's own
> closing-checklist line checks their seats.

Add the same sentence to Build impact (4). Add these TRACE rows:

- `w14s2_at53_bare_creator_runs`: QSGF's kit alice holds AT53 with no `--seeds`. Filled with
  NEW_CARD QSGA, `--card` QSGF, her mk1 plate of @0 and her values: exit 0.
- `w14s2_closing_first_line_bare_creator_runs`: QGF's first line holds no `--seeds`. Filled with K0
  and K1: exit 0, "verify: passed, but …".

### I-3 [author] A gift kit that holds every seat has no mk1 plate, and its recovery command gives `--keys` no value

**Location.**
- §5c *Kits by role*, gift bullet, L16045-16047: "It does not take the every-seat refusal (a
  single-key gift with no executor holds its shape's only seat)".
- §5c *Heir card modes*: the sealed bag's label, L16316-16336, and the open mode's note,
  L16578-16587 (kits.rs:3928 `bag_label`, kits.rs:2980).

**Failure.** On QSGF (`gift-solo`, `dana=gift:A`, sealed by default) and on RG1, dana's kit holds the
card's only seat, so by the one rule her bag holds no mk1 plate. The label prints:

> sealed: the mr1 card of set 5842e27a293e9313 (digest 941f11a60e10e61c) and 0 mk1 plates, for gift
> recipient dana: …; once open, run `mr verify … --digest …` first, then `mr export MR1_CARD
> --network regtest --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS
> --height HEIGHT --time TIME`

With no plate to fill THEIR_KIT_MK1_PLATES, `--keys` gets no value. Measured on QSG's card (set id
5842e27a293e9313, made today from the gift-solo template, `--delta-blocks 52560`): `mr export <card>
--network regtest --seeds "<A>" --keys --height 973352 --time 1793000000` exits 2, "error: a value is
required for '--keys <mk1…|records>...' but none was supplied". With `--keys` left out it exits 0.
With `--heir-card dana=open`, her notes print the same command.

This is the command the recipient runs when they open the bag. No heir could reach this case: the
every-seat refusal kept an heir's bag at one mk1 plate or more. §6's closing checklist already has the
missing clause ("leaving `--keys` and THEIR_KIT_MK1_PLATES out when their kit holds no mk1 plate",
guard.rs:3036), and AT53 has its own ("leaving `--keys` out when there is none"). The heir plate
check, once it applies to a gift (I-1 (a), (c)), has the same gap.

**Fix text.** In §5c *Heir card modes*, after the bag label's quote, add:

> In a kit that holds no mk1 plate (a gift kit that holds every seat of the card, W-14 stage 2), the
> label reads "sealed: the mr1 card of set <id> (digest <d>), for gift recipient <name>: …" (no "and
> <m> mk1 plates"). Its `mr export` leaves `--keys THEIR_KIT_MK1_PLATES` and that placeholder's gloss
> out, as the open mode's note does, and the heir plate check leaves out `--keys` and its
> <NAME>_BAG_MK1_PLATE placeholders.

Add TRACE row `w14s2_gift_every_seat_recovery_runs`. QSGF's dana bag label reads exactly that text.
Its `mr export`, filled with seed A, QSGF's strings and the Q tip, exits 0. QSGF plus `--heir-card
dana=open`: dana's note holds no `--keys`, and filled it exits 0.

## 1. Create-input table

The commands are checked against `mr <verb> --help` of the built tree. `mr child` takes `[--check]
[--network] [--letters A…P] [--card <mr1>…] [MR1_CARD]...` and requires no flag. `mr verify` takes
`--seeds --keys --seat-check --seat-lines --set-id --digest --card …`. `--accept-creator-cannot-spend`
has 0 matches in `create --help` today, as expected.

| # | Command (where printed) | Flags vs the verb | Stage 2 adds | Verdict |
|---|---|---|---|---|
| 1 | W-REGROW `mr child --network <net> --letters <root n's letters> MR1_CARD` (stderr; creator's kit) | all exist; no `--check`, so it prints words; MR1_CARD positional | none on `mr child` | runs on a first card (j1, j3b measured); the addendum form (RG3) reads the positional card's own Fingerprints (child.rs:180-190); owed by its row |
| 2 | W-REGROW's bracketed second command | same | none | runs (j3b F, index 274152) |
| 3 | W-LOUD's "override: --accept-creator-cannot-spend" | absent today | bare flag on `create` and `upgrade` | per spec; flag rows present |
| 4 | no-creator remedy `--role NAME=creator:LETTERS` / `--role NAME=creator` | `--role` exists | the bare `creator` form | per spec |
| 5 | trailing-colon remedies (`<name>=executor`; `<name>=creator:LETTERS` or `<name>=creator`; `<name>=gift:LETTERS`) | `--role` | the tokens | per spec |
| 6 | creator-other-token remedy (both forms) | `--role` | — | per spec |
| 7 | closing checklist, open line ("each executor with letters, … gift recipient whose card is open") | exists | — | runs (row `w14s2_closing_checklist_runs`, erin); an open gift kit that holds every seat needs `keys_may_be_empty` to count gift kits (I-1, I-3) |
| 8 | closing checklist, sealed line `mr verify --network --seeds --seat-lines` | exists | — | runs (row, dana) |
| 9 | closing checklist, first line `--seeds "SEEDS_YOU_HOLD"`, at a bare creator | `--seeds ""`: exit 1 | — | **fails as printed (I-2)** |
| 10 | seat-check step `--seeds "SEEDS"`, keys-only bare creator | same | — | **fails (I-2)** |
| 11 | AT53, creator form, in a bare creator's kit | same | — | **fails (I-2)** |
| 12 | AT4 at a bare creator (seedless) and at a creator for its creator-free refuge | `mr address` | — | runs (rows; architect's M4) |
| 13 | the move's step (2), both forms, at the executor's kits | `mr verify` | — | runs (row `w14s2_move_step2_executor_runs`) |
| 14 | bag label and open note `mr export … --keys THEIR_KIT_MK1_PLATES …` at a gift kit that holds every seat | `--keys` needs a value: exit 2 | — | **fails as printed (I-3)** |
| 15 | heir plate check at a gift's bag (root first card; later card) | `mr verify` | — | **undecided (I-1)**; the 0-plate form is I-3's |
| 16 | `upgrade`'s md1-copy line for a sealed or executor-mode gift | not a command | — | **undecided (I-1)** |
| 17 | re-mint item with `--role alice=creator` and the flag | `create` | — | no row re-runs a re-mint (M-list) |

## 2. Case table (each rule's input cases; a cell marked ✗ is undecided)

**A refuge the creator holds no seat of (item 4).**

| Case | Decided output | Row |
|---|---|---|
| creator seated in every refuge, no flag | nothing (L16089: "For a refuge that has none") | X |
| same, with the flag | unneeded-flag warning, exit 0, flag not in the re-mint item (L16145-16148) | `w14s2_wloud_flag_unneeded` |
| seatless, no root, no flag | W-LOUD refusal, exit 1 (L16126-16135) | `w14s2_wloud_refused` (QMS, QMS3, QSG) |
| seatless, no root, flag | W-LOUD warning on stderr and in the creator's kit notes | `w14s2_wloud_flag` (QMSF) |
| seatless, one root, a path all root-made | W-REGROW (L16100-16125) | RG1 |
| seatless, two roots on path j | two commands, root order | RG2 |
| later card given `--root-letters` | W-REGROW, later-card clause (L16094-16095) | RG3 |
| later card of a root set without `--root-letters` | W-LOUD (nothing is root-made as read) | RG3 control (advice: M-10) |
| root run, path with a root-made seat and an own seat, no other path | W-LOUD (by the rule) | none (fine) |
| new-root successor (`--supersedes … --root -`) | ✗ the first-card or later-card clause (M-2) | none |
| carry-over or room successor keeping root-made seats | W-REGROW (later-card clause) | **none runs it (M-3)** |
| hot seat in the refuge, not the creator's | not in S(creator) (L16095-16098) | none |
| two or more W-LOUD refuges | lowest named, "(refuges <list> too)" | QMS3 |
| a W-REGROW refuge and a W-LOUD refuge, no flag | refusal; ✗ whether W-REGROW's warning prints first (M-1) | none |
| same, with the flag | both warnings; ✗ stderr order (M-1) | none |
| addendum | its own shapes only (L16086-16087) | QSGA, QOHA, RG3 |
| `upgrade` | always W-LOUD (L16149-16150) | U1 |
| order vs role refusals, vs the root's checks | last role check, after the root (L16151-16153) | `w14s2_wloud_order` (roles); none for a `--root -` run |

**The bare creator (item 4).**

| Case | Output | Row |
|---|---|---|
| `alice=creator` / `alice=creator:` / no creator / two creators | taken / own text / new remedy / kept | `w14s2_role_trailing_colons`, `w14s2_role_no_creator_text` |
| creator plus another token | refused, first other token named | `w14s2_role_creator_other_token` |
| kit contents (with and without a root) | card + every mk1 (+ root plates) | `w14s2_bare_creator_kit` |
| AT4 | seedless clause | `w14s2_at4_bare_creator_runs` |
| AT53; closing checklist first line; seat-check step | ✗ (I-2) | none |
| J11 | no own letter, no line (L27865) | none (fine) |
| `--heir-card X=executor:alice` | refused (a creator) | none (fine) |

**`executor` (item 1).** Without letters it is read as a helper by every reader; with letters as a
co-signer. The header prints `executor`, T6 has its executor form, and AT52, the closing checklist and
the move's step (2) are decided and run by rows. One cell is undecided: the label a kind-keyed text
prints when it names the role word, e.g. "co-signer <name> holds seed <L>, the hot child's parent …"
(kits.rs:4806) ✗ (M-7).

**`gift` (item 1).** Decided and pinned by rows: mandatory letters, the bare form and the trailing
colon, `hot`, the parent, G12 at `create` and `upgrade`, no every-seat refusal, card modes, the bag
label, the executor's note, the cardless line, the re-mint item, T6. AT52's <heir> is kept heir-only.
AT22 and AT29 are carried. Undecided ✗: the sites of I-1 (a)-(g) and the 0-mk1-plate kit (I-3).

**Several roles (item 2).** Decided: kits per (name, role), the duplicate text, per-pair checks,
"<name> (<role>)", per-name tables and `--heir-card` per name. Cells needing a decision: AT52's
<heir> includes the kit's own holder (M-8); the <NAME>_PLATES placeholder of two bags for one name
(M-9); `co-signer` vs `cosigner` in the duplicate text (N-3).

**`--heir-card` (item 3).** Every refusal and order cell is decided: form, mode, no heir or gift, the
executor target (helper, executor without letters; an executor with letters, a creator or a co-signer
refused; "(the run declares …)" forms), and two values for one name. The names list's
de-duplication is in TRACE only (M-13).

**`upgrade` (item 10).** Decided: the tokens, several roles, `--heir-card` for a gift, the flag,
W-LOUD only, the tables and the bands. Undecided: the md1-copy line for a gift (I-1 (d)).

## 3. Advice lens

- W-REGROW, followed in each set shape: its commands run (first card and two roots measured;
  addendum owed). "Refuses, printing no words, on a wrong plate" holds for every wrong plate MD1
  measured. It names no history-off shell, wipe line or procedure pointer, unlike J11 and T8 (M-12,
  secret-handling). Beside it, G16 says "nobody can spend it" (M-4).
- W-LOUD's override, followed literally after a missing `--root-letters`, gives a kit whose line says
  the creator "can never spend it" for seats her root regrows (M-10).
- The no-creator, trailing-colon, creator-other-token and duplicate remedies, followed literally, each
  lead to a run that is taken or to the next rule's own refusal. None gives a wrong card or binding.
- G12's tail keeps "give the heir no path that spends today" (M-5).
- AT52 in a co-signer kit of a name that is also an heir says "tell bob" in bob's own kit (M-8).
- Kits made before this stage: no earlier kit holds a bare creator, a gift or an executor, so no
  earlier advice changes meaning. The exception is the addendum `hot`-only creator text (M-11).
- The closing checklist's first line, AT53 and the gift's recovery command fail as printed (I-2,
  I-3).

## 4. Run what you print

Printed-command rows that pin text only, each with an owed run in `w14s2-runs-owed`:
`w14s2_wregrow_one_root` (run by `_one_root_runs`), `w14s2_wregrow_two_roots` (by `_two_roots_runs`)
and `w14s2_closing_checklist_new_roles` (by `_closing_checklist_runs`). The other S1 printed rows
(`_wregrow_addendum`, `_move_step2_executor_runs`, `_at4_bare_creator_runs`,
`_at4_creator_other_refuge_runs`) run their commands. All ten hold owed lines.

Owed and missing: AT53, the first line and the seat-check step at a bare creator (I-2); the gift
recovery command with no mk1 plate (I-3); the heir plate check and md1-copy line for a gift (I-1);
W-REGROW on a successor (M-3); a re-mint of a bare-creator card with the flag (M-list, owed by
create-advice M9).

## 5. Deferred minors in touched text, re-graded

- `w14-design-r1-deferred-minors` create-advice M9 ("decided for stage 2's printed commands (TRACE …
  runs each)"): **now I**. Commands at a bare creator and at a gift kit fail as printed and are run by
  no row; folded into I-2 and I-3.
- create-advice M5 (`upgrade`, "decided for its stage-2 part"): **now I** for the md1-copy line of a
  gift; folded into I-1 (d).
- create-advice M3 and M10: decided as stated; nothing new.
- `w14-stage1-build-r1-deferred-minors` M1 (another root's plate exits 2): W-REGROW's two-command form
  invites it. After MD1 the text is true ("printing no words"), so it stays M.
- `mr-plan-fir-r1-m5` (T6 rows use root 1 only): T6's no-role text changed and `w14s2_t6_new_tokens`
  also uses root 1 only (RG1E). It stays M.

## 6. External protocol facts

Slice S1 relies on no new BIP or Core text. `mr child`'s BIP-85 derivation and walk 2b are unchanged.
No miniscript `after`/`older` encodings or BIP-68/112/113 facts are newly cited here.

## The author's known gaps, graded (S1's part)

The set ids of RG1, RG3, QSGA and QOHA, FX5's testnet B index and the display ids of X and RN are
fully determined: each comes from a deterministic `create` on a fully given command, or from walk 2b
on FX5. No choice is left, apart from N-5 (QSGA and QOHA never name `--network regtest`).

## Minor (to FOLLOWUPS, `deferred-minor`)

- **M-1** [author] Mixed card, one W-REGROW refuge and one W-LOUD refuge: without the flag, whether
  W-REGROW's warning prints before the refusal is undecided; with the flag, the stderr order of the
  two warnings is undecided. The run fails closed. Conditions: a two-refuge card with one of each kind.
- **M-2** [author] S(creator)'s "on a first card … ; on a later card …" (L16091-16095) does not name a
  new-root successor, which §5e calls "that root's first card" (L22817-22830). Read as a later card,
  nothing is root-made, so the run gets W-LOUD, and with the flag a false "can never spend" kit line.
  It fails closed. Conditions: a new-root successor, plus a seatless creator refuge. Fix: "a
  `--supersedes … --root -` run reads the first-card clause".
- **M-3** [author] No row runs W-REGROW on a successor, a set shape the rule reaches ("every shape of
  a first card or a successor"). W-LOUD on a successor is reached only by S2's
  `w14s2_carry_over_no_names`, whose "the same roles" must change bob's letter to the replaced seat's
  fresh one.
- **M-4** [author, S2 overlap] G16's "if <recipient>'s seed is lost before the date, nobody can spend
  it" is false when W-REGROW applies: RG1 prints both, and alice regrows B. Fix: G16 adds ", unless
  creator <c> regrows it (above)" when the refuge has W-REGROW.
- **M-5** [author] G12's `--seat-map` tail (L16040-16042) changes only "heir <name>'s", so a gift's
  refusal ends "give the heir no path that spends today". Fix: also "give the gift no path that spends
  today".
- **M-6** [author] AT21's "A new root would make no seed here: a root makes only the creator's and the
  heirs' seeds" (L23206-23207) and `root_fills` (creator or heir, chainrun.rs:2004) were not updated,
  though T6's same phrase was. For an added gift seat they hide option (2). It fails closed, and stage
  3 deletes AT21.
- **M-7** [author] An executor with letters in a kind-keyed text that prints the role word: "co-signer
  <name> holds seed <L>, the hot child's parent, …" (L19071; kits.rs:4806). "co-signer" vs "executor"
  is undecided. Conditions: a hot child, plus an executor with letters listing its parent.
- **M-8** [author] AT52 in the co-signer kit of a name that is also an heir: "If you cannot reach
  alice, tell bob" in bob's own kit. Fix: <heir> leaves out the kit's own name.
- **M-9** [author] One name with two bags (heir and gift) whose seeds are root-made or new on a later
  card gets two "before sealing bob's bag" lines with the same BOB_PLATES placeholders. The
  "<name> (<role>)" rule does not say how a placeholder carries it. Conditions: two roles, plus both
  plates checked.
- **M-10** [author] W-LOUD on a later card of a root set run without `--root-letters`: the override
  admits the card with a kit line saying the creator "can never spend it", and the later-card line is
  lost. Fix: the refusal adds "(if this set was made with a root, give the `--root-letters` values its
  later-card line prints)" when the run had no `--root-letters`. Conditions: a later card, plus the
  info line ignored.
- **M-11** [pre-existing] The addendum `hot`-only creator text ("when `hot` is all the creator lists,
  make creator a participant who holds a seed of this card …", kits.rs:2269; FOLLOWUPS
  `mr-fold-j1-addendum-r2-creator-hot-only`) predates the bare creator. Under MD3 it now means turning
  an heir or co-signer into the creator. Stage 2's remedy is "write `<name>=creator`".
- **M-12** [author, secret-handling: never C/I, logged] W-REGROW prints seed words but names no
  history-off shell, no wipe line and no "Restoring from the root plate" pointer, as J11 and T8 do.
- **M-13** [author] "(heir or gift roles: <names>)": "each name once, in `--role` order" is in TRACE
  (`w14s2_heir_card_gift_modes`) but not in the spec.

## Nit

- **N-1** [author] TRACE `w14s2_wloud_flag_unneeded`'s quote "the flag changes nothing" is not unique
  (Line cell L4917, a preamble line), so the row pins nothing of §5c. Use "every refuge of this card
  has a seat of creator <c>'s".
- **N-2** [author] "MR1_CARD … glossed as the root rehearsal line glosses it" (L16120): that line has
  no gloss.
- **N-3** [author] "two `--role` values for <name> as <role>": the spelling of <role> for co-signers
  is undecided (`token()` "cosigner" or `text()` "co-signer"). One name given creator twice reads "two
  creators, alice and alice".
- **N-4** [fold] F8's "an executor's seat is never root-made, T6" holds in `--root -` runs only. On a
  later card given `--root-letters`, an executor (co-signer kind) may list a root-made letter. The
  AT29 outcome is the same.
- **N-5** [author] QSGA and QOHA give "Q's tip and sibling answer" but not `--network regtest`.
- **N-6** [pre-existing] L16643's "`executor:`, naming no helper, gets "…: the executor names no
  helper role"" quotes the pre-stage-2 prefix.

## Fold accounting

From fold `18e4d9ad` (Opus xhigh, transcribing architect w14s2-spec-md F1-F11): 0 C, 0 I, 0 M, 1 N
(N-4). The fold's MD1 and MD3 texts (W-REGROW "printing no words"; the creator-other-token remedy)
were followed literally and hold.

## Design concern (ungraded)

MD48 (a)'s one mode per name covers heir and gift kits only. A name that also holds a co-signer,
helper or executor role holds the card openly in that kit, so its sealed bag "protects nothing" (the
note's own reason, §2.2). An executor target may also hold a seed role.
