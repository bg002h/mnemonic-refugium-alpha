final: 0C/0I/4M/2N (stage 1); stages 5

# W-14 design: final review, staging first (Fable, max effort)

Brief `coordinator/briefs/w14-final-review-fable.md`. Head 97019092 (branch `design/w14-roles-seeds`,
`git rev-parse HEAD` matched). Note `design/DESIGN_w14_refugium_roles_seeds.md`, 2,858 lines, read whole.
`mr 0.1.0-dev (97019092)` built with `cargo build --locked`, `CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-final-review-target`
(exit 0, 1m41s). Nothing edited but this file; nothing committed. RF read to L231.

## Part 1: the stage cut

**Principle.** Three things in the note bind every later card and kit and cannot be changed once a card is
minted: the derivation (walk 2b), the one wire change (the horizon's sixth bit) and the grammar of what a
kit prints for a later `create` or `mr lost-or-stolen` to take as typed (the later-card line's flags, the
printed `mr child --check` lines). Those go first, alone, in a small mechanical stage, so the irreversible
part is reviewed by itself. The user-facing material follows in the order its rulings settled: roles,
refuges and timelocks (stable since r2) before the root-mode rework (churn r3-r4) before grown seat seeds
(the r1 review's 2 C and most of its I, r5-r6b). The Sitting build is its own stage (another repo).

### 1. Stages, in order

| # | Stage | Note sections (line ranges) | Rules, G-ids, MDs | What a holder can do when it ships | Size (note lines / spec lines / code lines / new TRACE rows) | Rounds |
|---|---|---|---|---|---|---|
| 1 | **Foundation: derivation and record grammar** (mr only, CLI; no GUI) | §4.1-4.3 (L887-957); §6.4 code part + §8.1 (L2082-2130, L2428-2435); §4.4's printed-checks table only (L1025-1114: T8, root rehearsal line, first-sitting step 7, Rehearsing step 1, Restoring, the remedies); §4.8 *The per-root `--root-letters`* forms, usage refusals, union, part 1b (L1563-1619) and *AT28 and the successor's rehearsal line* per root (L1624-1690, minus MD35/MD39 clauses); §4.6 later-card line (L1211-1235) in its stage-1 form; §4.9 `--root-letters` on `lost-or-stolen` (L1775-1786); §8.11 (L2777-2849); the matching §8.2, §8.3, §8.6, §8.8, §8.9 rows | walk 2b (RF L99, L177, Q5/G18, T3g); Q4 horizon 6 bits, MD26 (b); MD33 (c), MD37 (a), MD38 item 1 (a); I3's later-card line on every card (MD24 (a) read-only part); builder r2 6.1 (`--letters` on every printed check) | Nothing new to do. Root-mode cards and kits minted from here on stay valid under every later stage: root children at walk-2b indexes, printed checks that keep their guarantee, a later-card line every later `create` takes as printed | ~440 / ~320 (mostly §8.11's 36 rows + §5c vectors) / ~1,300 (re-records: 5 chain + 3 mask + 3 source vectors, 5 test files with indexes, j1/j3/j3b and both `runs.json`, 13 horizon + 5 floor-flag rows, ~20 of 61 `--root-letters` rows re-quoted) / ~15 | 2 |
| 2 | **Roles, refuges and timelocks** (mr + mr-gui online) | §2.1-2.2 (L297-388), §2.9 AT52/AT72/AT73 rows (L645-650); §5 (L1848-2012); §6 minus the wire part (L2015-2081, L2131-2319); §7.2 screens 1, 2, 4, 5, 7 (public flags), 8-12, §7.4-7.7 (L2341-2354, L2367-2425); §8.3 `create`/`current` rows, §8.4 online, §8.7, §8.9 | Q8, MD9, MD10, MD45, MD48, builder r2 5.1; Q1, Q17/MD15, MD6 + r3 5.4, CHOSEN-2, RF L96/L108 tables, Q7/MD14, Q10, Q12; D5/Q9/MD5, Q4's GUI field MD22, D8/CHOSEN-1 (I12), D1/D6, D9/MD3/MD21, Q11/Q18/MD4/MD32/4.21, MD17; G12, G16, G17 | Multi-refuge cards with names and FIXED gifts; `gift` presets; executor and gift kits; one person in several roles; date bands; pinned epochs; per-refuge @i and alone-spend tables; the GUI's Create flow (people, refuges, dates, who-can-spend, kits, Refugium page) | ~640 / ~550 mr + ~450 GUI / ~2,500 mr (30 snapshots + 15 test files re-recorded for the band, 25 + 9 for Δ) + GUI / ~45 | 3 (mr) + 2-3 (GUI) |
| 3 | **Root mode under C'-0 and the own-root form** (mr CLI) | §3.3-3.4 (L720-783); §4.4 rest (L958-1024: C3, AT20 deleted, MD12 exit codes, hint lines, no-card heading; MD30/MD36 excluded); §4.5 (L1116-1159, MD46 (d) in its root-only reading); §4.6 root index line (L1169-1191); §2.7 (L568-592); §4.8 rest (L1301-1562, L1620-1623, L1691-1746 minus part 1c and MD49); §4.9 G27 sentence (L1836-1842); §3.7 root route (L862-868) | C1, C2, C3, C4, C5/MD43 (root part), C6, R2, R4, R5; MD1 (a)/L188, MD2, MD11, MD12, MD23 (c) root part, MD25, MD27, MD28, MD31 items 2, 3, 6, 15, MD35 (b), MD38 items 2-3, MD39 (a), MD46 (d), I4, I8; G10a, G10b, G14, G20 (root form), G21-G24, G27 | A root that grows fresh letters on addenda and successors; the mask as a hint; `mr root --letters none`; two roots told apart by their letters | ~650 / ~600 (AT21's 130 lines deleted; §5e rewritten) / ~2,000 / −16 +25 | 3-4 |
| 4 | **Seed making and the Sitting build** (mr-gui + toolkit; mr: one procedure page) | §3.1-3.2, §3.5-3.6 (L656-719, L784-853); §3.7 ordinary-seed steps (L856-859, L877-881); §7.1, §7.3 S1-S3, S5, S6 (L2322-2340, L2359-2361, L2364-2365); §8.4 sitting, §8.5 | Q2, Q3, Q13, Q19, MD8, MD13 (c), MD16, MD20, RF L100-103; G14's Sitting reuse | Guided seeds and roots made by coin flips and pills on the offline build, letters planned, no remake loop; the final-word crate | ~200 / ~400 GUI + crate split / ~1,500 GUI / GUI rows | 2-3 |
| 5 | **Grown seat seeds, nesting, no-plate, theft** (mr + mr-gui S4/S5m) | §2.3-2.6, §2.8 (L389-567, L593-634); §4.4 `--parent -`, two-level walk, MD36 (L973-1024 rows); §4.6 seat index line, grown-from line, regrow line, journal (L1192-1259); §4.7 (L1267-1300); §4.8 MD41/G29, G20, part 1c, MD47, MD49, AT29 grandchild (L1349-1359, L1725-1746); §4.9 rest (L1751-1835); §7.2 row 3 grown options, row 7 `--grown`/`--no-plate`, §7.3 S4/S5m; §2.5 guardrail; §8.2 regrower/`SeatKey` | D3, D4, D7, R6, MD7/MD44, MD18, MD19, MD24, MD29, MD30, MD31 items 4, 5, 7, 8, 13, MD34, MD36, MD40-MD43 (seat part), MD47, MD49, builder 5.2, 5.3, RF L231, CHOSEN-3; G1-G9, G11, G13, G15, G19, G26, G28-G32 | Heirs and gifts grown from the creator's seat seeds, grandchildren, device-only heirs (`--no-plate`), theft handled over the regrow closure, the Sitting mints grown cards | ~560 / ~700 / ~3,000 / ~55 | 4-5; split **5a** depth 1 (detection, `--grown`, lines, `--no-plate`, theft) and **5b** nesting (two-level walk, MD36, G19, grandchild forms, S4 twice) |

Stages 1 and 2 could be one spec PR pair if the owner wants fewer PRs; the cost is one review that
mixes the irreversible derivation with role texts. Stage 4 touches other repos and can run beside 3.

### 2. Dependencies and the compatibility constraint

Order: 1 → 2 → 3 → 5; 4 after 1 (S3 wants stage 3's `--letters none`, else S3 requires letters until
then); 5 after all. 2 needs 1 for a horizon above 31 and for walk-2b root-made seats in its tables; 3 needs
2 only for the `gift`/`executor` tokens in AT22/AT29's role-keyed texts (§2.9); 5 needs 4's Sitting (S5m,
MD40 (b)), 2's tokens (G5/G6/G7) and 3's own-root form (MD46 (d)'s `--grown` clause).

**Fixed in stage 1 although the feature comes later** (each verified against the built `mr`):

1. **Walk 2b** (§4.1). Root FX1 (letters B, D) on today's card j1 has D at index 274161 (`mr child`
   output, §4.4) and B at 274147; walk 2b gives B 274147, D **274131** (recomputed here, pure Python over
   `maskcheck.py`). Any root-made card minted before walk 2b has different seeds at every letter after its
   first, so a later `mr child` regrows other words (fails closed only with a card). Forced.
2. **`--letters` on every printed `mr child --check`** (T8, root rehearsal, AT28, successor rehearsal,
   steps 7 and Rehearsing 1, Restoring). Stage 3's exit rule (MD12 (a): exit 0 once one walked letter
   matched, unmatched letters outside `--letters` informational) turns a bare line printed earlier into a
   false PASS for a miscut root-made seat (the note's own builder r2 6.1 argument). Runs today: j1
   `--letters B,D` exit 0; j3b FX4 `--letters E,F` exit 0, FX3 `--letters B,C,D,G,H` exit 0. Forced.
3. **The per-root `--root-letters` grammar** (parse on `create` and `lost-or-stolen`, union read, part
   1b echo) **and the later-card line on every card, one value per root.** A two-root kit printing the
   bare union (`B,C,D,E,F,G,H`) fails stage 3's own-root check as printed (G21: the bare list is root 1's;
   E does not match). Forced for two-root sets (Advanced, CLI); Guided sets have one root and the bare
   form stays valid.
4. **`--grown none` in the later-card line** (accepted on `create`/`lost-or-stolen`, no other value in
   stage 1; G30 inactive until stage 5; G31's root clause prints). Else stage 5's G30 refuses every
   earlier kit's addendum command as printed. Alternative: G30 reads a missing `--grown` as `none`
   (weakens I3's protection; the owner's call). Recommend printing `none` from stage 1.
5. **The horizon's sixth bit** (§6.4, §8.1). Not forced (cards ≤ 31 are byte-identical either way) but
   it is the only wire change and stage 2's life dates want 32 … 63: fix it first. The vector
   `m4_hdr_vec_floor_flag_refused` (`corpus_m4.rs:271-276`: 5 bits = 20, flag 1) becomes horizon 52 as
   the note says.

Not forced (human-read records; the later text says both forms): the root index line's new form (stage
3), the grown-from line with values and the regrow line (stage 5), refuge names (stage 2). Stage-1
wordings drop the later clauses: the later-card line reads "later cards are addenda or successors, with
ordinary seeds; root-made seeds are given by their words (…) or their keys; this set has <N> root(s):
give `create` on every later card of this set these flags as printed: `<root values> --grown none`, and
`mr lost-or-stolen` on this set the same flags"; ROOTLINES drops "`<n>:none` for a root that has grown
no letter yet"; AT28 and the rehearsal line keep master's print conditions.

### 3. Typed results and mr-gui per stage

Typed results (RF L229: `KitView`, `SeatView`, `FailureKind` and the API spec's §5.6 tables) are first
needed by stage 2's GUI (the @i and alone-spend tables, the kit lines, the new refusals): specified in
stage 2's spec step, built after stage 2's mr build, before stage 2's GUI plan. Stages 3 and 5 extend them
additively (SeatView's seed column forms "grown from root <n>" / "grown from seed <P>", a `Regrower`,
FailureKind variants for G-ids). Stage 1 has no GUI and needs none. mr-gui: 1 none; 2 online screens
1-12 (§7.2) and §7.4-7.7; 3 none (CLI only; the GUI makes no root before stage 4); 4 the Sitting build
S1-S3, S5, S6 and the `sitting` feature; 5 S4, S5m, screen 3's grown options, row 7's `--grown`/`--no-plate`.

### 4. Cut candidates (the owner decides)

| Mechanism | One line of why | Reopens |
|---|---|---|
| Nesting to depth 2 (grandchildren): two-level walk, MD36 walk-through, G19, G7/G15/regrow-line grandchild forms, `T_c`'s second pass, S4 twice | Multiplies every grown-seed rule by a second level for a case Guided never builds (R6: heirs grow from the root); a grandchild's parent is an heir's seed, Advanced only | RF L191 (Q5), L192 (Q3 revised), L210 (MD29, MD30), L216 (MD36). Recommend: stage 5b, or merge with `w14-deep-nesting` |
| Roots that grow no seat: `<n>:none`, the `none` warning, G21's two-`none` clause, skipped T8/rehearsal lines, two skip sentences, the "grown no letter yet" index line, MD38 item 3's accepted unchecked first growth | Advanced only ("Guided never makes one"); eight texts and four rows for a root kept for heirs added later | RF L216 (MD35 (b)), L223 (MD38 items 2-3), and C2's no-seat form (L172: the no-seat T11m would stay a refusal). Recommend cut |
| `--pin-epoch` on `create` (`<k>:<e>`) and `current` | `mr address --epoch <e> --accept-deadline` already hands out any epoch; the pin changes one kit line and one `current` answer, Advanced only, and its cells are the least decided text of stage 2 (below) | RF L92 (D8), L207 (CHOSEN-1), I12. Recommend cut, or `create` only |
| `--refugium-of <N>` / "one of N" | One kit line `mr` cannot check and the Refugium page already carries | RF L139 (Q7's mr part), L184 (MD14). Marginal; keep or cut |

### 5. Parking deferred material

Freeze the note at 97019092 as the W-14 design record; no further folds for text. One small commit adds a
stage map (section → stage, this table) to §0 or a §10, and tags each `w14-design-r1-deferred-minors`
item with its stage (FOLLOWUPS already owns them to "the W-14 spec": read as "the spec of its stage").
Each stage opens with a Sonnet builder re-check of its sections against then-current master (`sites.py`,
`counts.py`, `rootletters.py` re-run; cites decay per merge), then its spec PR, reviewed whole per RULES
(that stage's spec text plus the frozen earlier-stage spec sections it amends). RF stays binding; new
rulings append. G-ids and MD numbers keep their values across stages (stage 1 reserves G1-G32).

**Open points found in passing for stage 2** (ungraded here; seeds of stage 2's must-decide list):
(a) a card on which the creator holds no seat (a lone `gift-solo` card; `gift` with a third-party
executor) is refused today, "no role is the creator: add `--role NAME=creator:LETTERS`", and a seatless
creator letter by "role alice lists seed B, which no seat of this card uses and no bundle entry names"
(runs 2, 4, A, B below); the note decides nothing: require a creator seat on every card (Guided adds the
creator's own refuge; CLI stays refused, said so) or allow a seatless creator when a `gift` role is
present. The one design decision nobody made in stage 2. (b) G12's exact text: "<the heir text's
remedy>" names nothing; today's heir text ends with the rule ("the heir never holds a path that spends
today"); fix "gift <name>'s kit spends today: its seeds satisfy a path of slot 0 that is open for a
deposit at the tip at epoch <e> (@<i>): a gift's spending paths open at its date". (c) G17's trigger
(when an `owner-heir` shape is "the revocable gift"): define as the locked path's seat being a `gift`
role's letter. (d) Trailing-colon texts for `gift:` and `executor:`: today's are role-specific
(`creator:` "role alice=creator lists no seed: its letters are mandatory (`alice=creator:LETTERS`)";
`helper:` "a trailing `:` with no letters (a helper lists none: write `carol=helper`)"); give `gift:` the
creator form and `executor:` the helper form with "write `carol=executor`". (e) `create --pin-epoch
<k>:<e>` cells: k ≥ K, k twice, e past e_hi, deadline ≤ tip, and a pinned lead at or above the minimum
(the line always reads "below the minimum lead <M>"); `current`'s passed-deadline line prints a band
for a height ≤ tip against §6.8's "reached". (f) `--heir-card <heir>=executor:<name>` with an executor
who has letters: the kept text's list "(helper roles: <names>)" omits executors without letters. (g)
`upgrade` is absent from §8.3 though it shares `--role`/`--heir-card`/the kit builder (create-advice M5):
which stage-2 flags and lines it takes. (h) W7 (wire M): the `gift` presets' executor lag is 52,560
blocks, "one epoch" only at the default Δ. (i) "`creator` stays one person": whether that name may also
hold `heir`/`gift`. (j) an executor with letters is "as a co-signer": whether its labels say
"co-signer" or "executor". Stage 3 inherits deferred minors journey M2, M3, M8, M11, create-advice M1,
M6, M7, trust M4; stage 5 inherits journey M1, M5-M7, M9, M10, create-advice M8, N1, trust M1, M2, N1,
wire W8-W11, and TX13.

## Part 2: stage 1, Critical and Important

**None.** Stage 1's text (the sections in §1's row 1) decides every case I could reach; its printed
commands run; its derivation reproduces the spec's published values. Minors and Nits:

- **M1** [pre-existing; wire W5] §8.1 "Grown window" row says "child indexes after each mask's first
  letter move" but not what that does to a card made before W-14: add "a root-mode card made before walk
  2b whose root has two or more letters: re-make it (no users, RF L97)". Verified: FX1 D 274161 → 274131.
- **M2** [pre-existing; wire W6] §8.8's "root-window indexes" row counts `.rs` files (5) only;
  `crates/mr-cli/tests/fj1_base/runs.json` and `fj2_base/runs.json` hold chain indexes and chain-derived
  card strings, and `fj1_guard.rs`/`fj2_guard.rs` compare live runs against them: stage 1's plan names
  their re-capture as a RED step (j3/j3b are re-recorded again in stage 5 for `--same-seed`; accept).
- **M3** [pre-existing] The later-card line (§4.6 L1213-1219), ROOTLINES (§8.11 L2793-2796), AT26b and
  G24 carry stage-3 and stage-5 clauses ("seeds grown from a seed of this set", "`<n>:none` for a root
  that has grown no letter yet", the `--no-plate` flags): stage 1's spec prints the stage-1 wordings of
  Part 1 §2 and stage 3/5 re-quote them (their TRACE rows are re-quoted twice; accept).
- **M4** [pre-existing] The per-root grammar accepts `none` (§4.8 L1565-1567) in a stage where no
  first-card root can have grown nothing (T11m's no-seat form still refuses): a typed `none` on a set
  whose root made seats marks them ordinary to the run and propagates through the later-card line
  (today's omission behaviour, I3 class, G31's echo is the catch). Stage 1's spec says `none` is parsed
  and taken as typed; stage 3 gives it its meaning.
- **N1** [pre-existing] §6.4/§8.8 say `m4_hdr_vec_floor_flag_refused` "becomes a valid header with
  horizon 52" without renaming the vector or its manifest entry (`m4_hdr_reserved_floor_flag`); the
  stage-1 plan names the new ids.
- **N2** [pre-existing] §8.9's lockstep list is W-14-wide; stage 1's is the `--root-letters` rows (36
  manual lines, §8.11) and the `child --check` quotes only.

Fold tags: nothing in stage 1's text came from fold r6 (14f77780) or r6b (657c90b3); r6's stage-1 touches
are §8.3's and §8.11's Change cells (part 1c, the drop rule), which belong to stage 5.

## Check tables (stage 1)

### Create-input table

| Command (where printed) | Against `mr --help`/clap at 97019092 | Verdict |
|---|---|---|
| `mr child --check --network <net> --letters <letters> MR1_CARD` (T8, root rehearsal line, first-sitting step 7, Rehearsing step 1, Restoring) | `--check`, `--network`, `--letters <L,…>` exist; a positional card | runs: j1 FX1 `--letters B,D` exit 0; j3b FX4 `--letters E,F` exit 0; j3b FX3 `--letters B,C,D,G,H` exit 0 (`childcheck.sh`, §4.4's pasted runs, re-read) |
| `mr child --check --network <net> --letters <L…> <new card> --card <chain card>` (AT28 per root, successor rehearsal line) | `--card` takes effect "with --check and a card": met | runs: j1 as its own chain card, exit 0 (§4.8 L1671-1678) |
| `mr child --network NET --letters LETTERS` (first-sitting step 3, remedies, no card) | exist | runs: FX1 `--letters B,D` exit 0, prints B's and D's words (§4.4 L1092-1100) |
| `mr create --addendum-to <mr1> --root-letters <L,…>` (later-card line, one root) | `--root-letters <L,…>` exists, once | runs today (the bare form) |
| `mr create … --root-letters <n>:<L,…>` / `none` / two flags (later-card line, two+ roots) | **(proposed)**: today exit 2 "invalid value … give root letters B to P" / "cannot be used multiple times" (§4.8 L1607-1615) | proposed; grammar as the note's |
| `mr create … --grown none` (later-card line, Part 1 §2 item 4) | **(proposed)**: no `--grown` today ("unexpected argument") | proposed |
| `mr lost-or-stolen <card> root --root-letters <values> --network … --height … --time …` (AT34, pages) | `--root-letters <L,…>` exists; per-root proposed | bare runs today; per-root proposed |
| composed successor command part 1b (`--root-letters <value>` per value; AT18 line 4, AT47) | bare exists | echo per root proposed |
| `python3 -I design/w14-tools/grown2b.py art` (§4.3) | — | run: equals §4.3's four lines value for value (same script as the note's; the spec PR's second independent run is still owed, as §4.3 says) |

Flags the note proposes that do not exist today (checked against `mr create --help`): `--grown`,
`--accept-grown-cosigner`, `--no-plate`, `--pin-epoch`, `--refugium-of`; `--root-letters` repeatable and
`<n>:`; `mr child --parent`; `mr current --pin-epoch`; `mr root --letters none`. None is in stage 1 but
`--root-letters`' forms and `--grown none`.

### Case table

| Rule | Case | Decided output (line) |
|---|---|---|
| grown(P, coin, L) §4.1 | coin 0 / 1 | walk from 270,028 / 274,124 (L892-893) |
| | coin ≥ 2 | G18, codec only; `Network` never yields it (L919-921) |
| | L = A | never searched; children are B … P (L403-405) |
| | invalid k; invalid master | a miss, next index (L898, L901) |
| | 4,096 misses | T3g, exit 1, text L922-923; (15/16)^4096 ≈ 2^−381 (checked) |
| | parent length | any; children 24 words (L925-926) |
| Horizon 6 bits §6.4 | y < 11 | refused as today (`header.rs:746`; CLI "at least 11 years", run) |
| | 11 … 63 | 5 low bits, then the high bit (L2096-2098); CLI accepts (31 run exit 0; 32 and 64 refused today, (proposed) 11 … 63) |
| | y > 63 | "horizon {y} does not fit 6 bits"; CLI "holds 11 … 63 years (§3)" (L2085-2086, L2096) |
| | read: 5 bits 0 … 10 with high bit 1 | 32 … 42, valid: the `< HORIZON_MIN` test moves after the high bit (L2100-2102) |
| | the floor-flag vector | valid, horizon 52 (`corpus_m4.rs:271-276`: 20 + 32; checked) |
| | set id | unchanged: the field is omitted from the preimage (spec L12264-12267, read) |
| `--root-letters` forms §4.8 | bare list; bare `none`; `<n>:<L,…>`; `<n>:none` | taken (L1565-1572) |
| | `none` with a letter; a letter in two values; bare + `<n>:`; one <n> twice; a skipped <n>; any other value | the six usage texts, exit 2, before any prompt (L1573-1589) |
| | the highest root left out, or a phantom extra root | accepted, typed as given; G31's count is the catch (L1587-1589; a documented limit) |
| | what reads the union / each value | the two lists (L1590-1596) |
| Printed checks §4.4 | <letters> per root | every letter of the card root <n> grew; stage 1 = its mask letters on the card (L1040) |
| | a root that grew no seat of the card | cannot arise in stage 1 (T11m's no-seat refusal stays until stage 3) |
| Later-card line §4.6 | one root; two+ roots; after a new-root successor | bare value; one `<n>:` value per root ascending; the new root's value only (L1220-1226) |
| `lost-or-stolen --root-letters` §4.9 | forms; reading | `create`'s forms; the union (L1775-1778); AT34, AT87, gone seat texts given (§8.11) |

### Advice lens

AT87c "Copy the values again: ROOTLINES" and G24/AT34's "the `--root-letters` values of the line "later
cards …" in the kit notes of this set's newest card, as printed": the holder copies one line and runs
it; with one root the bare list (today's grammar), with two the per-root values (stage-1 grammar); both
run. G31 "stop and run `create` again with every value": runnable. T8 and the rehearsal lines with
`--letters`: run today and keep their guarantee under stage 3's exit rule (the reason for item 2). The
later-card line's "these flags as printed": `--root-letters … --grown none` runs once `--grown none` is
accepted (item 4). No stage-1 advice can name a wrong card or seat binding: every value is echoed.

### Run what you print

Stage 1's printed commands with a fixture and an exit: the three `mr child --check … --letters` forms
(j1, j3b; exit 0), the chain form (j1 + `--card`; exit 0), the no-card step-3 form (FX1; exit 0), the
bare `--root-letters` later-card form (today's). Text-only until the spec PR's RED rows: the per-root
forms and their six refusals, part 1b's echo, `--grown none`, G31's stage-1 line.

### Deferred minors (stage 1, touched by fold r6)

None: fold r6 touched no stage-1 text. Wire W5 and W6 fall in stage 1 and are untouched; kept Minor
(M1, M2 above, for the stage-1 spec and plan). Create-advice M3 (§2.2, r6-touched) is stage 2: two of
its three cells are now decided by MD48 (a) and TX2; the third is (f) above.

### External protocol facts

BIP-85: path `m/83696968'/39'/0'/24'/i'`, HMAC-SHA512 key "bip-entropy-from-k", 24 words from the first
32 bytes (`maskcheck.py` `bip85_ent`; spec L14641-14653's chain vectors share every first link: art B
270028 `df53676e`, signet B 274135 `9a34e2e5`, xprv B 270052, signet B 274141; read). BIP-32: hardened
CKD, an invalid child skipped (`ckdh` returns None). BIP-39: the letter is the entropy's top 4 bits (word
1's 128-word block). Horizon: 6 bits hold 0 … 63; 11 … 63 as stated. Dates (stage 2, checked in
passing): 52,560 × 570 s = 346.75 d, × 630 s = 383.25 d; the §6.8 band table recomputed to the day.

### TX13

S5m's `seeds` and a Guided creator's co-required seat (MD44 (a)): stage 5 (the Sitting mint of grown
cards). Not graded here; its fold text stands (§7.3 S5m L2363).
