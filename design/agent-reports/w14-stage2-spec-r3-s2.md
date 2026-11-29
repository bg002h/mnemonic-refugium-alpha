r3 s2: 0C/1I/5M/2N

# W-14 stage 2 spec, review r3 (the last round), slice S2 (refuges and timelocks)

Reviewer: Opus xhigh, adversarial, read-only, on `spec/w14-stage2` at `39a4e746` (base `dd7cf5c7`). Brief:
coordinator `briefs/w14-stage2-spec-r3.md`. Slice: §11.2 items 5-9, their TRACE rows (L7646-L7666) and
WORDING_REVIEW lines. Built tree: `/scratch/cache/w14-stage2-spec-target/debug/mr` (`mr 0.1.0-dev
(b5c7295c-dirty)`). `git diff --stat dd7cf5c7 39a4e746 -- crates/` is empty, so its code is `dd7cf5c7`'s.
Signet records were derived with a stdlib BIP-32 script, checked against K0 (`[73c5da0a/270028'/1'/0']tpubDCmd3…`)
and against X's set id. Scratch `/scratch/cache/w14s2-r3-s2/` was removed when done. No worktree was made.

**Fold accounting:** none of the 8 findings (0 C, 1 I, 5 M, 2 N) comes from fold r2. I-1 and M-1, M-2, M-3, M-5,
N-1 and N-2 are [author]. M-4 is [pre-existing].

**Fold r2's own S2 texts were re-checked, not only placed.** F3, F5, F6, T5, T6, T10-T12, T14 and W61/W62 were each
followed through. XQ (79883c5e9074b2c1, role table "@0 + 2 of @1, @2, @3") and XG (48746c54efbf8c12, "one of @0 +
@2 or @0 + @3 or @1 + @2 or @1 + @3") were re-measured. F3's three forms match `quorum_text` and
`Quorum::Groups`/`Over` case for case:
- uniform with no required seat gives "<m> of";
- uniform with required seats, or one Groups group with `mand`, gives "<required> with <r> of";
- non-uniform, more than `MAX_ALTS`, two or more groups, or `Over` gives "at least";
- `None` gives "together".
No defect was found in them.

## Important

### I-1 [author] (R) TRACE `w14s2_shapes_name_not_on_card`'s T14 leg runs `mr member` without `--shape`, which prints no T14
- **Where:** TRACE L7648: "T14 (`mr member <QMSF> …` without `--shape`) lists "shape 0 (id c34ab4d0)" and "shape 1 (id
  5e0831ee)" with no name".
- **Failure:** T14 fires only for a `--shape` the card lacks. Without the flag, `member` takes shape 0 (spec L11277:
  "`member`, `address`, `current` and `units` take `--shape k` (default 0)"; `app/common.rs` `card_shape`:
  `card.shape(k.unwrap_or(0))`, with T14 only in its `map_err`). Stage 2 leaves T14 unchanged (§7 L27680-27682).
  Measured on QMS's card, which is QMSF's bytes (names, `fixed`, roles and the flag are on no card):
  - `mr member <card> --network regtest --height 973352 --time 1793000000 --epoch 0 --slot 0 --seeds "<A>,<H>"`
    gives exit 0 and shape 0's member ("…; shape 0 (id c34ab4d0)"). No line holds "shape 1 (id 5e0831ee)" on
    stdout or stderr.
  - The same command with `--shape 2` gives exit 2, empty stdout, and stderr's last three lines "mr: this card has 2
    shapes: give `--shape` 0 … 1", "shape 0 (id c34ab4d0): seats @0, @1" and "shape 1 (id 5e0831ee): seats @1".
  - As written, the RED row's expected output cannot occur on any run. Sonnet either asserts a line that never prints
    (the row stays red) or stops. This is the class the architect re-graded I in r1 (S2 M2-M6) and decided I in r2
    (S2 I-2, I-3).
  - The existing TRACE row at L5761 already runs T14 the right way ("for `--shape 2` on J4's card").
- **Fix (TRACE L7648):** replace "T14 (`mr member <QMSF> …` without `--shape`) lists "shape 0 (id c34ab4d0)" and "shape 1
  (id 5e0831ee)" with no name" with: "T14 (`mr member <QMSF> --network regtest --height 973352 --time 1793000000
  --epoch 0 --slot 0 --seeds "<A>,<H>" --shape 2`, a shape the card lacks): exit 2, stdout empty, stderr's last three
  lines exactly "mr: this card has 2 shapes: give `--shape` 0 … 1", "shape 0 (id c34ab4d0): seats @0, @1" and "shape 1
  (id 5e0831ee): seats @1", and no line of its output holds "Family" or "Bob's gift" (measured on the same card made
  without the `name` and `fixed` lines, `mr 0.1.0-dev (b5c7295c)`, whose code is `dd7cf5c7`'s; without `--shape` the
  run takes shape 0 and prints no T14, spec L11277)".

## Minor

- **M-1 [author] §7 says a name prints in the kit notes and W-REGROW, W-LOUD and G16 "only", but §5c prints it on stdout too.**
  - §7 L27678-27680: "A name prints in the kit notes (§5c …) and in `create`'s refuge texts (W-REGROW, W-LOUD, G16)
    only".
  - §5c L16344-16346: `create` "also print[s] every refuge's @i table, alone-spend table and their "needs <m> keys"
    lines on stdout". Both tables' headings carry <q> ("who holds each key of refuge <k><q>:", "who can spend refuge
    <k><q> alone, …").
  - So Sonnet must choose whether stdout's headings carry the name. No row decides it: `w14s2_stdout_tables` uses QOH,
    which has no name.
  - Either choice prints no wrong data. It is an information heading, the creator's own label.
  - Fix (L27679): "A name prints in the kit notes and in the stdout tables' headings (§5c *The refuges in the kit
    notes*) and in `create`'s refuge texts (W-REGROW, W-LOUD, G16) only".
- **M-2 [author] G16's place in the run is undecided.**
  - §7 L28160-28161 says only "`gift-solo` and `gift-solo-tr` print on stderr G16". It does not say:
    - where G16 prints among the template's warnings and W-REGROW's warning;
    - whether a run that W-LOUD then refuses prints it (QSG without the flag, `w14s2_wloud_refused`).
  - No row pins either point. `w14s2_wloud_refused` reads "the last three lines", and `w14s2_gift_presets` reads
    "holds once".
  - This is warning order only: nothing refuses differently and no command changes.
  - Fix: "… print on stderr G16, once per such refuge, after the role checks pass and right before the refuge texts
    of §5c (W-REGROW's warning, W-LOUD's refusal or its warning); a run that W-LOUD refuses prints it before the
    refusal".
- **M-3 [author] (R) Three decided forms of the refuges block reach no stage-2 build row.** Only
  `w14s2_typed_matches_print` reaches QT and HC, and that row is owed to the typed-results PR and is not part of this
  build's GREEN (Build impact (14)). The forms are:
  - <when>'s time-lock form "from <YYYY-MM-DD> (time lock)";
  - <when>'s joined form "…, and <N> after each deposit";
  - the @i table's hot-seat <seed> form "hot (seed <P>'s hot child <len>/<i>)", with the hot seat's holders.
  The texts are decided, so this is a coverage gap, not an undecided cell.
  - Fix: add legs to `w14s2_alone_spend_table` or `w14s2_iat_table`:
    - "QT: every kit's block holds "  spending path 2: @1 (bob) alone, from 2030-03-17 (time lock)"".
    - "QOH's command with the template `wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),and_v(v:older(4320),after(1260000)))))`
      typed in place of the preset and `--delta-blocks 52560` (set id ce15a54a0f1e806d, measured at `dd7cf5c7`'s
      code): every kit's block holds "  spending path 2: @1 (bob) alone, estimated to open between 2031-12-30 and
      2032-07-16 (block 1,260,000), and 27 days after each deposit"".
    - An HC-through-the-CLI leg naming the hot row's "hot (seed B's hot child 24/<i>)".
- **M-4 [pre-existing] The preset's Δ line prints the preset's default on a `--shapes` run whose preset block gives its
  own `delta-blocks`.**
  - The code's condition is `preset.is_some() && a.delta_blocks.is_none()` (app/create.rs:3956). `a.delta_blocks` is
    the CLI flag, which `--shapes` refuses, and `preset` is block 0's.
  - Measured: block 0 `preset owner-heir`, `slots none`, `delta-blocks 26280` prints "delta: 26,280 blocks", then "Δ =
    65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset".
  - §7 L28120-28126 ("A preset writes its template and, unless `--delta-blocks` is given, `delta_blocks` = 52,560,
    which `create` prints …") reads as printing the line only when the default is the card's.
  - Stage 2 rewrites this line (site 20; Build impact (8), (9)). The build would keep the condition, so after the build
    the run prints "Δ = 52,560 blocks ≈ 347 … 383 days …, from the preset" beside a card of Δ 26,280.
  - Graded M on the architect's r2 precedent for information lines (r2 S2 M-1). The true Δ prints two lines above it,
    and the card, the kits and the re-mint item (the file printed verbatim) are right. The two conditions: (1) a
    `--shapes` run whose block 0 is a `preset`; (2) that block's `delta-blocks` differs from 52,560.
  - Fix (L28120-28121): "unless `--delta-blocks` is given (on a `--shapes` block, its `delta-blocks` line; the line
    below then does not print)".
- **M-5 [author] §5c's hot-child note still says a height lock's date is at 9 minutes per block.**
  - L15944-15945: "N, M and a height lock's date are at 9 minutes per block, rounded down".
  - The r41 I-1 vector, L15987-15988: "<date> being the tip's date plus 50,000 blocks at 9 minutes per block (312.5
    days)".
  - Both contradict site 18 (L35138: "at slot 0 from block <H> (estimated between <e> and <l>) …"). The site table
    governs (§6 L26116-26117) and *Tests that change* tags `m10a_kit_vec_hot_branch_after1300000` (b), so Sonnet will
    likely follow it. Still, the two statements disagree.
  - Fix: L15944 "N and M are at 9 minutes per block, rounded down, and a height lock's date is the band of §6 (W-14
    stage 2, §11.2 site 18)"; L15987 "… <date> being site 18's band for height 1,300,000 from that tip".

## Nits

- **N-1 [author]** `w14s2_gift_presets`' leg "a `--shapes` block `preset gift-solo` prints G16 with its block's number"
  names no file (r2 N-1, deferred). r2's suggested fix text would be wrong if adopted:
  - A later block's preset is in card seats (shapes.rs header: "a later shape's any card seats"), so `preset
    gift-solo` as QMSF's block 1 uses seat @0 (alice's A), not bob's H.
  - G16 then names "alice", the creator, since no other role lists A. Alice also holds a seat, so W-LOUD no longer
    fires.
  - Determined text: "QMSF's file with block 1's `template` line replaced by `preset gift-solo` (roles `alice=creator:A
    --role bob=gift:H`, no flag): stderr holds once "warning: refuge 1 \"Bob's gift\" is a single-key gift with no
    executor path: if alice's seed is lost before the date, nobody can spend it"".
- **N-2 [author]** Site 7 (L35127) gives the band for "a height deadline". `earliest_deadline_date` takes the earlier of
  a height and a time deadline by their 9-minute times (guard.rs:1096-1110). On a card with both, which one is
  "earliest" under the band is unstated. This is an information line, reached only on a two-kind card whose window
  check was capped.

## Review r2's and r1's S2 Importants: each closed (followed through the case each named)

| item | text at `39a4e746` | closed? |
|---|---|---|
| r2 I-1 the "<m> of" form on a non-uniform path | §5c L16263-16279 (F3), Build impact 6 (F5), errata (F6), W61/W62, TRACE `w14s2_refuges_block_who_forms` | yes. XQ and XG re-measured; the three forms map onto `quorum_text`/`Quorum` exactly (above) |
| r2 I-2 RA's @i row for @1 | TRACE L7652 (T6) | yes. `ra_shapes()` is `wsh(multi(2,@0,@2))`, and `--root-letters B,D` makes B "on an earlier card" |
| r2 I-3 the "taken" legs | TRACE L7646 (T5) | yes. QMS still feeds the parse refusals (the parse comes before roles), and the taken leg is QMSF with 40 "x" (counted: 41 and 40) |
| r1 I1, I2 G16's <q>, <recipient> | §7 L28160-28173 | yes, unchanged by fold r2 (N-1 is a new fixture point, not a reopening) |
| r1 I3 privacy note, menu | §7 L28176-28186, L28231-28246 | yes. Re-measured today's menu refusal, substituted the four entries and the new note by script: equal to the row; the spec's note equals the row's (script) |
| r1 I4 needs-line reason | §5c L16323-16337 | yes. RG2: FX3 {B,C,D,G,H}, FX4 {E,F}, seat map B,C,E,…; Q = {@1 C, @2 E} after @0 is dropped |
| r1 I5 suggestion line | §4 P L12676-12684 | yes. Measured: the min-delta refusal also prints "the suggested delta is …" (stderr line 6), as §4 says |
| r1 I6 preset first line | TRACE `w14s2_gift_presets` | yes |
| r1 M2-M6 | QMS def L7542; line 6 and 7; carry-over roles; placement; decode leg | yes. Signet decode re-measured "(≈ 2042-03-25)" today; the band 2043-06-05 … 2045-10-27 recomputed |

## Mandatory checks

### 1. Create-input table
S2 prints no holder command: help lines, warnings, tables and dates only. Its new inputs are the file keys `name` and
`fixed` and the four preset names. The fixture commands of S2's rows, checked against `mr create/upgrade/member
--help` and runs at `dd7cf5c7`'s code:

| fixture / command | result | note |
|---|---|---|
| QOH with `--delta-blocks 52560` | exit 0, 991a8997f190336a / 14a7d95cd151ff3e | matches |
| QMS's file without `name`/`fixed`, `bob=cosigner:H` | exit 0, 85a1f858a1609aec / b52e3de99162f8a2, ids c34ab4d0, 5e0831ee | matches (QMSF's bytes) |
| a `name` line today | exit 1 "mr: `--shapes` line 1 (block 0): `name` is not a block key: …" | the prefix of the new refusals holds |
| X (signet, derived records) | exit 0, 228fcfb56eafb25c | matches |
| XQ, XG | exit 0, 79883c5e9074b2c1, 48746c54efbf8c12 | match |
| `w14s2_delta_band`'s X template with `--delta-blocks 16384` | exit 0 ("1 epoch ≈ 102.4 days" today) | runs |
| QOH (preset Δ) with `--delta-seconds 31536000 --epochs --anchor-time 1956389360` | exit 0, "1 epoch ≈ 409.6 days (heights), ≈ 365.0 days (times)" today | runs |
| QT | exit 0, 2122fba3374957bd, "@1 from 2030-03-17" | matches |
| `mr current <QOH> … --lead 30d` | exit 0, "slot 0 at epoch 0: deadline height 1,260,000 (≈ 2031-09-21); lead achieved 1,791 days" | the form matches the row |
| `mr decode` QOH (regtest), signet QOH-template card | "heights are not dated on this network"; "(≈ 2042-03-25)" | match |
| `create --template-preset nope` with Q, K0, K1 | exit 1, six-entry menu | the row's line is the exact substitution |
| `mr member <QMS card> …` without `--shape` / with `--shape 2` | exit 0 with no T14 / exit 2 with T14 | **I-1** |
| `upgrade` of a U1-like signet md1 (`alice=creator:H` stand-in) | exit 0, prints a role table, then "from now on …" | "right after the role table's last row" is defined on `upgrade` |
| `--shapes` with `--delta-blocks` | exit 2 (conflict) | so M-4's case has no flag escape |

### 2. Case tables (decided unless cited)
- **Names (item 5):**
  - valid: taken.
  - empty, or `name` alone: 0 characters.
  - longer than 40: refused.
  - a control character (a TAB inside): refused.
  - a leading space (two spaces after `name`) or a trailing space: refused. Trailing whitespace is kept by rule; the
    builder stops `parse`'s line `trim` for a name line.
  - `name` followed by spaces only: the space refusal, since the text is non-empty.
  - an earlier block's name: refused at the later block.
  - `name` twice in a block: "given twice".
  - a carry-over successor or `upgrade`: no `--shapes`, so no name.
  - a TAB after `name`: r2 N-2, deferred.
  - where it prints: kit notes and W-REGROW, W-LOUD and G16; the stdout headings are **M-1**.
- **FIXED (item 5):**
  - alone: the kit line.
  - with a value: refused.
  - twice: refused.
  - a carry-over successor: no line.
  - stdout and T14: none.
- **The refuges block (item 6):**
  - K = 1 or K ≥ 2; an addendum counts its own shapes.
  - named or not; fixed or not.
  - G17: fires on QOHG and QMSF refuge 0; silent on QOH and QGF.
  - <who>:
    - alone;
    - together (RA);
    - uniform m-of (X);
    - required-with (XQ);
    - at-least (XG; `one of`, `Over`, 2+ groups).
  - <holders>: listed; the hot seat by its parent or `hot`; "no role lists it" (a later card's chain hot seat only;
    T6 and `m10a_hot_parent_heir_or_unlisted_refused` refuse the rest).
  - <when>:
    - a band (QOH, QMSF);
    - a time lock (QT, typed row only: **M-3**);
    - relative (RN, "328 days");
    - joined (no row: **M-3**);
    - reached, not named;
    - any time.
  - E: the first receivable epoch, or 0 when there is none.
  - placement: before the first of AT72, AT52 and AT73; always defined, since every run has a creator and so AT73.
- **The @i table:**
  - own (X);
  - grown this run (RN; indices 274,147 and 274,131 confirmed in `fj2_base` j1);
  - grown on an earlier card (RA);
  - hot (no row: **M-3**);
  - no role.
- **The alone-spend table:**
  - alone; with (ties broken by `--role` positions); never; signs nothing (dave).
  - the union of two roles (TS); the creator through roots (RG2).
  - no satisfying set: r1 M10, deferred.
- **Needs lines:** seeds (TS); one clause per root (RG2); a root-made letter in the creator's role takes the root clause.
- **Default Δ (item 7):**
  - a preset without the flag, and a `--shapes` preset block without `delta-blocks`: 52,560.
  - with the flag: that value.
  - a typed template and `upgrade`: unchanged.
  - the suggestion line: printed off the suggestion; a later shape off it is r2 M-1, deferred.
  - the min-delta refusal: "suggested: …" and "the suggested delta is …" (both measured).
  - a pre-stage-2 kit's re-mint item names `--delta-blocks 65536` (measured), so it re-mints the same card.
  - the preset Δ line with a block's own `delta-blocks`: **M-4**.
- **The band (item 8):**
  - H > tip: a band. H ≤ tip: today's text.
  - the time axis: today's text.
  - both edges past 9999: "estimated after the year 9999"; one edge past 9999: the mixed form.
  - decode dates from the anchor; regtest prints none.
  - Δ: heights as a band, times "≈ N.n days", or both.
  - Recomputed: 1,000,000; 1,260,000; 1,312,560; 2,812,952; m11's 2034-11-27 … 2035-05-26; the signet decode; 347 …
    383; 108 … 119.
  - Every `height_date`, `height_when`, `axis_date`, `axis_value`, `height_time_i128` and `format_date` caller in
    mr-codec and mr-cli was mapped to sites 1-20. The only gap is r1 M1 (the reorder hand-out refusal), deferred.
    Site 7's two-kind case is N-2, and §5c's stale sentence is M-5.
- **The gift presets (item 9):**
  - the four names in menu order.
  - G16: at `--template-preset` it uses k = 0; a block uses the block's number.
  - <recipient>: the gift role; else the first non-creator role that lists the seat; else the creator. A later
    block's preset uses card seat @0 (N-1).
  - the lag: 52,560 at any Δ.
  - no G16 for a typed template, a carry-over successor or `upgrade`.
  - G16's order in the run: **M-2**.

### 3. Advice lens
- **G17:** true wherever it fires: a lockless path all in S(creator) means the creator can spend at any time, roots
  included. On RG2 refuges 1-2 it is true though the gift seat has no date there.
- **G16:** S1 M-4, deferred; unchanged by fold r2.
- **The privacy note:** its conditional "(52,560 blocks unless `--delta-blocks` is given)" is true at any Δ. The remedy
  is r2 M-3, deferred.
- **The suggestion line and the help lines:** true.
- **Kits made before this stage:** they keep their dates. A `--template-preset` kit's re-mint item names its Δ. A
  pre-stage-2 `--shapes` kit whose preset block has no `delta-blocks` would re-mint another card. That is ruled (E61
  item 7, RF L97: no card was made for real), and it fails closed at the re-mint note's own `mr verify --digest`.

### 4. Run what you print
- No S2 text prints a command. `trace-runs-rows.txt` lists S2's rows "not printed", so `w14s2-runs-owed` needs none.
- The fixture commands were run as in table 1. I-1 is the one whose expected output cannot occur.

### 5. Deferred minors in touched text
Fold r2 touched §5c's <who> (F3), Build impact 6, E61 and WORDING_REVIEW (W61, W62):
- **r1 S2 M11 (WORDING_REVIEW gaps):** still lacks the @i seed forms, the cells and the time/relative/any-time forms.
  Stays Minor.
- **r1 S2 M10:** the cell sentence was not touched. Stays Minor.
- The other open S2 minors (r1 M1, M7-M9, N1-N4; r2 M-1 to M-3, N-1, N-2) have untouched text.
- **r2 N-1:** gains N-1 above, a warning on its suggested fix.
- No re-grade to C or I.

### 6. External protocol facts
- `after(1260000)` and `after(1312560)` are below 500,000,000, so they are heights (BIP 65).
- `older(65535)` is BIP 68's 16-bit maximum, and a time `older()` is v · 512 s (BIP 68).
- `--time` is the median time past (BIP 113), the band's base.
- 31,536,000 s is 365.0 days.
- The gift templates type-check (or_i of two B and_v branches), and each typed form ran exit 0 (QGF, QSG; architect
  and r2).

## Design concern (ungraded)
§5c puts the "spending path <j>: <who>, <when>" lines in the kit notes only. The stdout copy (the @i table, the
alone-spend table and the needs lines) therefore names "spending path 1 | spending path 2" and "spending path <j> of
refuge <k>" without ever listing those paths on stdout. The creator reads stdout at creation, and the role table's
unnumbered per-seat paths do not number them.
