r1 s2: 0C/6I/11M/4N

# W-14 stage 2 spec, review r1, slice S2 (refuges and timelocks)

Reviewer: Opus, adversarial, read-only, on `spec/w14-stage2` at `118141da` (base `dd7cf5c7`).
Brief: coordinator `briefs/w14-stage2-spec-r1.md`. Slice: §11.2 items 5-9 (refuge names and FIXED;
the refuges block, @i table, alone-spend table, needs lines and G17; the default Δ; the date band
site by site; the gift presets and G16), their TRACE rows and WORDING_REVIEW lines. Every C/I/M/N
below is [author] (`a107f458`..`9e2c8303`) unless tagged otherwise. None comes from the fold
`18e4d9ad`.

## What I ran (built tree `mr 0.1.0-dev (118141da)`, code identical to `dd7cf5c7`)

- QOH (`--template-preset owner-heir`, Q, K0 K1, `--delta-blocks 52560`): exit 0, set id
  991a8997f190336a, digest 14a7d95cd151ff3e (matches TRACE). Without `--delta-blocks`: the re-mint
  item and the bag sheet name `--delta-blocks 65536` (so a kit made before stage 2 re-mints the
  same card after it).
- The gift template typed (QGF's card): exit 0, 93948954d41b850e / 41b5a225627f2f92; costs 78.5 and
  86.75 vB. gift-solo typed (QSG's card): 5842e27a293e9313 / 941f11a60e10e61c, 69.75 vB. The `tr`
  forms of both: exit 0, with "Jade cannot sign this set's tap leaves". All four match §7.
- QMS's card (two blocks, no name or fixed lines, `bob=cosigner:H`): exit 0 only **without**
  `--preset none` (85a1f858a1609aec, b52e3de99162f8a2, ids c34ab4d0 and 5e0831ee). With Q's
  `--preset none` it exits 2 (M2).
- `--shapes` line numbering: the parser counts every line from 1, empty lines included (M3).
- `mr current <QOH> --network regtest --height 973352 --time 1793000000 --lead 30d`: exit 0, "slot 0
  at epoch 0: deadline height 1,260,000 (≈ 2031-09-21); lead achieved 1,791 days". `mr decode <QOH>
  --network regtest --height … --time …`: exit 2. `mr decode <QOH> --network regtest`: no date (M6).
- QOH plus `--delta-seconds 31536000 --epochs --anchor-time 1956389360`: exit 0, "1 epoch ≈ 409.6
  days (heights), ≈ 365.0 days (times)" today.
- The bands, recomputed with python3 -I: §11.2's example (1,000,000 → 2027-04-20 … 2027-05-08;
  1,260,000 → 2031-12-30 … 2032-07-16; 1,312,560 → 2032-12-11 … 2033-08-03; 2,812,952 → 2060-01-17
  … 2063-07-18), the m11 row-paths band (2034-11-27 … 2035-05-26), Δ's bands (52,560: 346.75 and
  383.25 → 347 … 383; 16,384: 108 … 119), and 2Δ = 105,120 blocks ≈ 1.8 years at 9 minutes. All
  correct.
- Every height-date call site at `dd7cf5c7`, read by hand (`height_date`, `height_when`,
  `height_time_i128`, `axis_date`/`axis_value` Height, `delta_duration`) against the 20-row table:
  20 covered, 1 missing (M1).

## Important

### I1 [author] G16 drops the refuge name that §7 says it prints
- **Where:** spec L28064-28071 (*The gift presets*, G16: "warning: refuge <k> is a single-key gift
  with no executor path: …", no <q>) against L27583-27585 (*Refuge names and FIXED*: "A name and
  FIXED print in the kit notes … and in `create`'s refuge texts (W-REGROW, W-LOUD, G16) only").
  The same text is in WORDING_REVIEW W14S2-W46. The architect's MD12 also lists G16 among the texts
  that print a name.
- **Failure:** a `--shapes` block with `name Dana's gift` and `preset gift-solo`. Should G16 read
  "refuge 0 is …" or "refuge 0 "Dana's gift" is …"? The two sentences disagree, so the builder has
  to pick one.
- **Fix:** G16 becomes "warning: refuge <k><q> is a single-key gift with no executor path: if
  <recipient>'s seed is lost before the date, nobody can spend it", with "<q> as §5c's (` "<name>"`
  when the block names the refuge, else empty)". L27583 becomes "A name prints in the kit notes
  (§5c …) and in `create`'s refuge texts (W-REGROW, W-LOUD, G16) only; FIXED prints in the kit
  notes only". W14S2-W46 changes the same way. Add a leg to TRACE `w14s2_gift_presets`: "a
  `--shapes` file whose one block is `name Dana's gift`, `preset gift-solo`, `slots none`, with
  QSGF's other inputs: stderr holds once "warning: refuge 0 \"Dana's gift\" is a single-key gift
  with no executor path: if dana's seed is lost before the date, nobody can spend it"".

### I2 [author] G16's <recipient> is undecided when two roles list the seat (re-grade: create-advice M10, now I)
- **Where:** L28068-28071: "<recipient> the name of the role that lists that refuge's one seat's
  letter, whatever its role (create-advice M10 …)".
- **Failure:** `--template-preset gift-solo … --role alice=creator:A --role dana=gift:A`. Two roles
  list A, because §5c's creator lists "normally every seed". G16 could say "if alice's seed is
  lost", "if dana's seed is lost", or name both, and the spec decides none. One ordinary condition
  reaches this, and G16 prints on a run that succeeds, so the likelihood test does not apply.
  M10's fix closed the case where no `gift` role lists the seat, but it opened this one.
- **Fix:** "<recipient> the name of the first role, in `--role` order, that lists that seat's letter
  and is not the creator role, or the creator role's name when no other role lists it
  (create-advice M10; `create` refuses a seat no role lists)". Add a TRACE leg to
  `w14s2_gift_presets`: "QSGF with `--role alice=creator:A` in place of the bare creator: G16 names
  dana".

### I3 [author] The privacy note's new text and the four gift presets' menu descriptions are not given
- **Where:** §7 *Privacy* L28121-28130 is prose. It holds a spec citation ("(W-14 stage 2; 65,536
  before)") and a parenthesis that today's printed note omits ("(any `wsh()` spend, a `-tr`
  heir-leaf spend)"). Build impact (7) says only "`PRESET_PRIVACY` (`app/create.rs`)". Build
  impact (9) adds four `TEMPLATE_PRESETS` entries, and each entry's description prints in the
  preset menu (`preset_menu`, app/create.rs:1304-1311, part of the unknown-preset refusal). The
  table's first column, L28050-28051, mixes that description with RF citations. TRACE
  `w14s2_delta_default` pins only "… plus a multiple of the preset's Δ, …".
- **Failure:** the note prints on every preset run (app/create.rs:1291 and 1771; measured as
  stdout's line 2), yet its new wording is left to the builder. Three points are open: whether it
  prints "52,560 unless `--delta-blocks` is given" or the card's own Δ, whether it names
  `after(1312560)`, and which part of each gift row is the printed description. The menu's order is
  also not given.
- **Fix:** give the texts verbatim. The note: "privacy: every preset's lock is `after(1260000)` (a
  gift preset's executor lock `after(1312560)`) plus a multiple of the preset's Δ (52,560 blocks
  unless `--delta-blocks` is given) (and heir 1's `older(65535)`), so a spend that reveals the
  script marks the wallet as a Refugium preset and gives its epoch; for no shared mark, write the
  same template with another deadline in place of the preset". The descriptions: `gift`,
  `gift-tr` "the recipient after the date, the executor 52,560 blocks later (one epoch at the
  default Δ)"; `gift-solo`, `gift-solo-tr` "the recipient alone after the date (no executor)". The
  order: today's six, then gift, gift-tr, gift-solo, gift-solo-tr. Add WORDING_REVIEW lines and a
  TRACE leg that pins the unknown-preset refusal's ten names and the note in full.

### I4 [author] The needs line's reason for a creator seat that her role lists and a root made
- **Where:** L16266-16276: "<name> holds seeds <letters>" for Q's seats p holds through a role's
  letters …, and, for the creator, "<name> holds root <n>'s plate, which regrows seeds <letters>"
  for Q's seats root <n> made, whether or not the creator's role lists them". TRACE
  `w14s2_alone_spend_needs_line` (L7627), RG2 leg.
- **Failure:** in RG2, `alice=creator:B,C,E` lists C (made by root 1) and E (made by root 2), so
  both clauses apply literally: "alice holds seeds C and E; alice holds root 1's plate, which
  regrows seed C; alice holds root 2's plate, which regrows seed E". The RED row pins only the two
  root clauses. Spec and row disagree on a kit-notes text that prints on a successful run.
- **Fix:** "… "<name> holds seeds <letters>" for Q's seats p holds through a role's letters (the
  hot seat by its child's letter; for the creator, only those no root of the run made), and, for
  the creator, "<name> holds root <n>'s plate, which regrows seeds <letters>" for Q's seats root
  <n> made, whether or not the creator's role lists them, …". The RG2 row then stands as written.

### I5 [author] `w14s2_delta_default` expects the suggestion line at the suggested Δ
- **Where:** TRACE L7631, where QOH's stdout holds "the suggested delta is 52,560 blocks (or
  31,536,000 s)". As built, the line prints only when a delta the card carries differs from the
  suggestion (app/create.rs:3967-3975 `off_suggestion`; `m13a_create_suggest_delta_default`, "Not
  with the suggested delta itself"). No spec text says when it prints (§4 P L12676-12680).
- **Failure:** after item 7, QOH's Δ is the suggestion, so the build prints no such line. The
  builder must choose between the row (a new rule: always print) and the build's rule.
  `m13a_create_suggest_delta_default` is also affected: its `oh()` leg uses `--delta-blocks 52560`
  (m13a_create_guard.rs:22-24), so after item 7 it flips from `has` to `lacks`. That is more than
  the text change §11.2's "d" tag describes ("its Δ lines take §7's and §6's texts").
- **Fix:** add to §4 P: "the line "the suggested delta is …" prints when a delta the card carries
  differs from the suggestion (a card at 52,560 blocks or 31,536,000 s prints none)". In TRACE,
  replace that clause with "no line beginning "the suggested delta is"; QOH's command with
  `--delta-blocks 65536`: stdout holds "the suggested delta is 52,560 blocks (or 31,536,000 s)"".
  In *Tests that change*, `m13a_create_suggest_delta_default`'s `oh()` leg becomes `lacks`.

### I6 [author] `w14s2_gift_presets` expects the typed-template first line on a preset run
- **Where:** TRACE L7637: "QGF's stdout's first line "template, in the stored numbering:
  wsh(or_i(…))"; QSGF's "template, in the stored numbering: …"". A preset run prints "template
  preset <name>, in the stored numbering: <template>" (app/create.rs:1769; measured on owner-heir;
  pinned by fi1_cards.rs:709). The author measured with the template typed.
- **Failure:** TRACE's preamble says "a row's new texts are the spec's, never `mr`'s", so a builder
  may read this row as asking for a new first line on gift presets (a wrong product change), or
  stop.
- **Fix:** "QGF's stdout's first line "template preset gift, in the stored numbering:
  wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))"; QSGF's "template
  preset gift-solo, in the stored numbering: wsh(and_v(v:pk(@0),after(1260000)))"; `gift-tr` and
  `gift-solo-tr` "template preset gift-tr, …" and "template preset gift-solo-tr, …" with §7's `-tr`
  strings".

## Minor

- **M1 [author] The site table misses the reorder hand-out refusal line.**
  - The line is `reorder_handout`'s `refusal_only`, guard.rs:1774-1777: "the order of paths inverts
    for a deposit after <d>: give `--reorder-slot` to hand it out". Its <d> is the same `first`
    (guard.rs:1758-1761, `axis_date`) as site 5's "deposit before <d> or the order inverts".
  - §6 (L26010-26016) says a height's date is never printed as one date. Build impact (8)
    (L35253-35254) keeps `height_date` for "any reader the table does not name". The table as
    written therefore makes the refusal say "after 2056-04-17" while its own override says "before
    block <H> (estimated between …)".
  - Likelihood test: it fails closed (exit 1, names `--reorder-slot`) and prints no command.
    Conditions: (1) an unmarked row s ≥ 1 whose path order inverts only for a later deposit; (2) a
    `member`/`address` hand-out at such an epoch.
  - Fix: add row 5b, "`guard.rs` `reorder_handout`'s refusal line | "the order of paths inverts for
    a deposit after <d>: …" | "the order of paths inverts for a deposit after block <H> (estimated
    between <e> and <l>): give `--reorder-slot` to hand it out"", and make the count 21.
  - No test list changes: m11_member.rs:492 and the pr32 CLI rows pin the prefix only. The codec
    test `pr32_guard_handout_refuses_past_cap` is on the time axis (LATE template) and keeps its
    date.
- **M2 [author]** QMS (TRACE L7535) is "`create --shapes <file>`, Q, …", and Q (L7504) includes
  `--preset none`. `--shapes` conflicts with it: exit 2, "the argument '--shapes <file>' cannot be
  used with '--preset <none|classic>'" (measured). QMS, QMSF and QMS3 feed seven rows. Fix: "Q less
  `--preset none`".
- **M3 [author]** In `w14s2_shapes_name_refusals` ("line 7 (block 1)") and `w14s2_shapes_fixed`
  ("line 8 (block 1)"), QMS's file as given puts block 1's `name` at line 6 and its `fixed` at line
  7 (four lines, one empty line, counted from 1; measured). Fix: 6 and 7.
- **M4 [author]** `w14s2_carry_over_no_names` replaces @1 with a seed of a fresh letter L′ but keeps
  "the same roles". `bob=gift:H` then lists a letter no seat uses (the unused-letter refusal), and
  seat @1 (L′) is in no role. Fix: "`--role alice=creator:A --role bob=gift:<L′>`".
- **M5 [author]** `w14s2_refuges_block_text` says "right before AT73 (and AT52 in bob's)". X has
  the default room 16, so alice's creator kit prints AT72 before AT73 (measured on QOH: "Yearly:
  run `mr export` …" then the journal line), and the block sits right before AT72 there. Fix:
  "right before the first of AT72, AT52 and AT73 the kit prints".
- **M6 [author] `w14s2_band_readers`' decode leg cannot run.**
  - `mr decode … --height … --time …` exits 2: decode takes no tip.
  - Decode dates heights only on main and signet, from the release anchor (decode.rs:264-269;
    tip.rs:43-61). On regtest it prints "heights are not dated on this network" and "deadline
    height 1,260,000" bare (measured).
  - Fix: "`mr decode` of a signet card with QOH's template and Δ (`--network signet`): "… deadline
    height 1,260,000 (estimated between 2043-06-05 and 2045-10-27)" (the band from the signet
    anchor, 0 at 1,598,918,400); QOH's own decode on regtest prints no date, as today".
- **M7 [author]** §6 (L26019-26021) gives "block <H>, estimated between <early> and <late>" as the
  form for any other height. Only site 7 uses that form. Sites 1, 8-10, 12 and 16 print "height <H>
  (estimated between …)", and sites 5, 6, 11, 15 and 17-19 print "block <H> (estimated between …)".
  MD7 settled the table. Fix: "any other height: its site's text (§11.2's table): "≈ <d>" becomes
  "estimated between <early> and <late>" in place, and a line that names no height gains "block
  <H> (…)"".
- **M8 [author]** The name check uses `char::is_control` (L27565), which refuses only general
  category Cc. MD15 (a) (RF L200) says "printable". U+202E (right-to-left override), U+2028 (line
  separator), U+200B and U+FEFF all pass, and U+202E reverses the rest of a kit-notes line on most
  terminals. No card changes, since names are never on the card. Conditions: (1) the creator types
  such a character into their own file; (2) nobody else writes the file. Fix: "none a control,
  format or separator character (`char::is_control`, or Unicode category Cf, Zl or Zp)".
- **M9 [author] (secret-handling class, never C/I)** The length and space refusals quote the
  rejected name: "refuge name \"<text>\" has <c> characters" and "… begins or ends with a space".
  §7 *What `mr` quotes* (owner ruling E47, L27270-27292) quotes only a bounded typed value that
  passed its bound, and refuge names are not on its list. So a `name` line of any length, a pasted
  phrase for example, is echoed whole. Fix: add "a refuge name that passed its bound" to the
  allowlist, and name a rejected one by its line: "refuge name has <c> characters: a name has 1 …
  40", "refuge name begins or ends with a space". Log it in FOLLOWUPS.
- **M10 [author]** An alone-spend cell has no value when no set of persons can satisfy path j
  (L16258-16262: "<names> the fewest other persons whose sets with S(p) satisfy path j"). A seat
  that no role holds causes it: a chain hot seat used by a later card's shape whose parent no role
  of the run lists (kits.rs:2424-2426 skips `chain_hot` in SeatUnlisted, and HotParentUnlisted
  reads `card.hot` only). This is the @i table's "(no role lists it)" row. Conditions: (1) a later
  card of a hot-seat set whose shape uses that seat; (2) roles that list neither its parent nor
  `hot`. Fix: "…, "with <names>, <when>" when some such set exists; else "never"".
- **M11 [author]** WORDING_REVIEW W14S2-W1…W54 lacks several texts this slice adds:
  - the @i seed forms ("<L> (own)", "(grown from root <n>, index <idx>)", "(grown from root <n> on
    an earlier card)", "hot (seed <P>'s hot child <len>/<i>)", "(no role lists it)");
  - the cells ("alone, <when>", "with <names>, <when>", "never", "signs nothing");
  - <who> and <when> ("… alone", "… together", "<m> of …", "from <YYYY-MM-DD> (time lock)", "<N>
    after each deposit", "any time");
  - "<name> holds seeds <letters>";
  - after I3, the privacy note and the gift descriptions.

  Fix: add one line each.

## Nits

- **N1 [pre-existing]** L16958, "the delta is `--delta-blocks 65536` (the suggested Δ, …)": since
  this PR the suggested Δ is 52,560. Fix: "(above the 16,384-block minimum, so no `--small-delta`;
  the suggested Δ before W-14 stage 2)".
- **N2 [author]** Site 9's "the per-slot end of the horizon guardrail" is `set_end_warning`
  (guard.rs:2525-2531), the "slot <s> ends at epoch …" warning that create, upgrade, decode and
  current always print. Name it so.
- **N3 [author]** L35023's exception names "a time lock's date"; MD7 relies on a wider one. A path
  or deposit on the time axis (`paths::axis_of`: any time lock) keeps its date even when the date
  is a height after() converted at 540 s (`lock_opening`; the codec's LATE row: "deposit before
  2056-04-17 or the order inverts"). Fix: add "and every date on the time axis, even one converted
  from a height".
- **N4 [author]** `w14s2_gift_preset_lag` leaves "<e> and <l>" where the values are fixed: 2032-12-11
  and 2033-08-03.

## Mandatory checks

1. **Create-input table.** S2 prints no new holder command: help lines, warnings, tables and dates
   only. The fixture commands the slice's rows run were checked against `mr <verb> --help` and the
   built tree:
   - QOH, QGF (template typed), QSG, the `-tr` forms, and QOH plus `--delta-seconds`: exit 0.
   - QMS with Q: exit 2 (M2).
   - `mr current`'s leg: runs.
   - `mr decode` with a tip: exit 2 (M6).
   - The carry-over leg: refused by its own roles (M4).
   - No stage-2 flag in S2 but `name`/`fixed` (file keys) and the four preset names. Their parser
     forms are in `shapes.rs`: KEYS at :62, the "given twice" text at :125, exit 1, as §7 states.
2. **Case tables (decided, except as cited).**
   - Names: valid, empty, `name` alone, 41 characters, a control character, a leading or trailing
     space (the parser keeps trailing whitespace on a `name` line, unlike `shapes.rs`'s `trim`),
     another block's name, given twice; on a first card, an addendum and a room successor; none on
     a carry-over successor or `upgrade`. Decided (M8, M9).
   - FIXED: alone, with a value, twice, a carry-over successor (no line). Decided.
   - The refuges block:
     - one refuge or several, named or not, fixed or not, G17 or not;
     - seed forms: own, grown this run, grown on an earlier card, hot;
     - <when>: a band, a time lock, a relative lock, a reached lock, any time.
     Decided.
   - The alone-spend table: alone, with, never, signs nothing. Decided, except a path no person can
     satisfy (M10).
   - The needs lines: a seat a role lists; a root-made seat of the creator's; both (I4, undecided).
   - Default Δ:
     - a preset without the flag gives 52,560;
     - with the flag, that value;
     - a typed template and `upgrade` are unchanged;
     - the suggestion line: undecided at the default (I5).
   - The band:
     - H above the tip: a band;
     - H at or below the tip: today's text;
     - one edge or both past 9999;
     - the time axis, an open row, and regtest decode: unchanged.
     Decided (M1 and M7 apart).
   - Δ's band: heights, times, both. Decided.
   - Gift presets:
     - the default Δ, another Δ (the lag stays 52,560, MD5), `upgrade` (none);
     - G16 with `--template-preset` or a block, one role or two listing the seat, named or not
       (I1, I2).
3. **Advice lens.**
   - G16's "nobody can spend it" is true for gift-solo.
   - G17 is true for owner-heir with a gift seat, and is not printed for QGF (no lockless path).
   - The fixed line coexists with the closing checklist's "migrate on spend" (MD6 (a); a design
     line below).
   - The privacy note's advice (another deadline) still holds.
   - Kits made before stage 2 name `--delta-blocks 65536` in their re-mint item (measured), so no
     re-mint changes a card.
4. **Run what you print.** No S2 row pins a printed command: trace-runs-rows lists S2's rows "not
   printed", and `w14s2-runs-owed` correctly holds none of them.
5. **Deferred minors in touched text.**
   - create-advice M10 is now I (I2).
   - wire W7 is decided correctly (the fixed `after(1312560)`; the lag is 52,560 at Δ 26,280, as
     MD5 measured).
   - journey N1 is decided; its edge is M10.
   - create-advice M4 is decided, per MD8.
6. **Protocol facts.**
   - `after(1260000)` and `after(1312560)` are below LOCKTIME_THRESHOLD 500,000,000, so they are
     heights (BIP 65; tip.rs:66).
   - 31,536,000 s is 365.0 days.
   - Every band and cost above was recomputed or run.

## Design concern (ungraded)

G17's trigger reads the giver's branch as "no lock" only, while RF L62 says "earlier/no lock": a
creator branch with an earlier lock is just as revocable after it opens and gets no G17. Also, a
FIXED refuge's kits still carry the "migrate on spend" advice next to "no migration" (MD6 (a)).
