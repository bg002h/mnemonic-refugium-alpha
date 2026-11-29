# FIX: a refuge its creator can never spend is warned, not refused (W-LOUD; owner 2026-11-05)

Decision sources:

- The owner, Brian, 2026-11-05, verbatim: "a creator can never open refuge shouldn't be categorically excluded, just warned about." It reverses his 2026-11-03 W54 ruling (errata E67).
- The architect's answer R2 (B2), `/scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-s4-r2.md` ("## R2 (B2): warned, not refused", L119-210) and its grep of the files W54's refusal reached, `architect-s4-r2-scratch/wloud.txt`. Every text in sections 1.1 to 1.6 and 2 below is the architect's, transcribed; the places marked **[P]** are consequences the architect's list did not name (section 8 lists them; they await the coordinator's confirmation).

Base: mr `origin/master` c364ccc9 (Rust 1.85.0). Line numbers are in the files as they stand there. Texts below are matched ignoring line breaks and runs of white space (the gate does the same).

Small-fix track: a few spec sentences change; no flag, type or command is added (one enum variant is removed); one repo plus the toolkit manual. The mechanical test churn is the nine tests of section 5.

## 0. What changes for the holder

W-LOUD (no spending path of a refuge has every seat in S(creator)) stops refusing. `create` and `upgrade` go on, exit 0, a card is made, and the W-LOUD text prints once per such refuge, on stderr behind "warning: " and, without the prefix, in the creator's kit notes, at W-REGROW's place, in refuge order. The "why:" line and the "(refuges <list> too)" bracket go. There is **no override flag**: `--accept-creator-cannot-spend` stays an unknown argument (exit 2, "error: unexpected argument at position <p> (not echoed)").

W-LOUD's text, `<text>` below, is its main line unchanged and without its bracket:

~~~text
refuge <k><q> has no seat of creator <c>'s, and no spending path of it has only seeds <c> can regrow from a plate in <c>'s kit: once it is funded, <c> can never spend it or take it back
~~~

Ordering (architect): refugium-wallet's S4 sign-off gate and its pin bump come at or after this FIX's merge and an `mr` reinstalled from it (S4-13 item 2). The toolkit manual PR (section 1.7) merges first, then `ci/toolkit-manual.rev` is bumped to toolkit master (the lockstep rule).

## 1. Spec delta

### 1.1 `design/SPEC_refugium_mr1.md` §5c, the W-LOUD bullet (L16111-16128)

Replace the bullet from "- **W-LOUD**, when" to "argument parser's errors*)." (L16111-16128, ending `(§7, *The argument parser's errors*).`) with:

> - **W-LOUD**, when no spending path of the refuge has every seat in S(creator): on stderr "warning: <text>", and the same text without "warning: " in the creator's kit notes, at W-REGROW's place, <text> being "refuge <k><q> has no seat of creator <c>'s, and no spending path of it has only seeds <c> can regrow from a plate in <c>'s kit: once it is funded, <c> can never spend it or take it back", <k>, <q> and <c> as above. `create` and `upgrade` go on: the owner's ruling of 2026-11-05, "a creator can never open refuge shouldn't be categorically excluded, just warned about" (errata E69, reversing E67 item 3 and item 5's `upgrade` sentence). No flag is taken: `create` and `upgrade` take no `--accept-creator-cannot-spend` and the typed request has no `accept_creator_cannot_spend` field, and a run given it is refused by the argument parser as any unknown flag is, exit 2, "unexpected argument at position <p> (not echoed)" (§7, *The argument parser's errors*).

### 1.2 Same section, L16129-16130 (the architect gives L16128; the sentence starts on L16129)

Old: `` `upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge is refused. ``
New: `` `upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge prints W-LOUD. ``

Only the first occurrence changes (L16129); the same words at L36659 are in §15, a history record that stays.

### 1.3 L16196-16197

Old: `creator's kit, its W-REGROW text when it has one (*A refuge the` / `creator holds no seat of*, above; W-LOUD refuses the run, §15).`
New: `creator's kit, its W-REGROW or W-LOUD text when it has one (*A refuge` / `the creator holds no seat of*, above).`

### 1.4 L16908-16909

Old: `order of the roles (*default*, E37); then the refuges the creator` / `holds no seat of (W-LOUD, above), the last role check.`
New: `order of the roles (*default*, E37), the last role check.`

### 1.5 L29309-29311

Old: `the last role check is W-14` / `stage 2's refuges the creator holds no seat of, W-LOUD's refusal and` / `W-REGROW's warning, §5c);`
New: `W-14 stage 2's refuges the` / `creator holds no seat of print W-LOUD's or W-REGROW's warning, §5c);`

No change (architect): L27735, L29704. §11.2, §14 and §15 (L35042-36987) are history and stay; E69 records the reversal.

### 1.6 `design/SPEC_ERRATA_mr_v0_1.md`: new entry E69 after E68 (the file's last entry, ends L15517)

Title: `## E69 (erratum): W-LOUD warns (owner 2026-11-05)`. E67 stays as history. Body **[P]** (the architect fixed the title and that E67 item 4 stands; the sentences below are built from the architect's decided facts only):

> Owner ruling 2026-11-05, "a creator can never open refuge shouldn't be categorically excluded, just warned about" (architect answer R2 (B2), coordinator `agent-reports/architect-s4-r2.md@6157ba06`). It reverses E67 item 3 (W-LOUD refuses with no override), item 5's `upgrade` sentence, item 7's `CreatorVerdict::Never` doc and item 9's `FailureKind::CreatorCannotSpend` clause. W-LOUD is a warning in `create` and `upgrade`, exit 0: once per such refuge, on stderr as "warning: <text>" and without the prefix in the creator's kit notes, in W-REGROW's place (§5c); the "why:" line and the "(refuges <list> too)" bracket are gone. No override flag is added: E67 item 4 (the flag's removal) stands, and a run given `--accept-creator-cannot-spend` still exits 2 as an unknown argument. E67 item 5's bare-creator remedies stand. `FailureKind::CreatorCannotSpend` is removed from the typed API (`SPEC_mr_codec_api.md`), `CreatorVerdict::Never`'s doc reads "W-LOUD: the creator can never spend it; the run warns.", and `SPEC_w14_stage2_plan_analysis.md` drops its no-override sentence. Sections 11.2, 14 and 15 are history and keep their text.

### 1.7 Toolkit manual, `docs/manual/src/40-cli-reference/45-mr.md` (toolkit origin/master 3d92e9bf; not edited by this FIX)

Replace L3601-3607, from "Otherwise W-LOUD." to the end of its code fence (L3601 "Otherwise W-LOUD. It refuses (exit 1) with no override, the lowest such refuge first", L3602 "and the others in a bracket, after every W-REGROW warning of the run:", the `text` fence L3603-3607 holding the two lines "mr: refuge …" and "why: …"), with:

> Otherwise W-LOUD, a warning: `create` and `upgrade` go on. It prints on stderr behind the prefix ``warning:`` and without it in the creator's kit notes, at W-REGROW's place, once per such refuge:
>
> ~~~text
> refuge <k><q> has no seat of creator <c>'s, and no spending path of it has only seeds <c> can regrow from a plate in <c>'s kit: once it is funded, <c> can never spend it or take it back
> ~~~

(In the manual the fence is the manual's usual three backticks, as the lines it replaces use.) Nothing else in 45-mr.md names W-LOUD (checked: `grep -n -i 'W-LOUD' 45-mr.md` gives L3601, L3605, L3606 and L3756, the last "W-LOUD) and in `create`'s refuge texts" which stays true). The manual lint does not check printed text (CI note in `.github/workflows/ci.yml`), so the lockstep is checked by review of this text against §1.1.

### 1.8 `design/SPEC_mr_codec_api.md`

- L411: delete the clause: "and the GUI must read W-LOUD's refusal by its kind, not its text" **[P]** (the architect says "delete the W-LOUD clause"; the line is the end of the sentence "…drops (memory `typed-results-after-w14`), and the GUI / must read W-LOUD's refusal by its kind, not its text."). New end of the sentence: "…drops (memory `typed-results-after-w14`)."
- L421: delete the sentence "In particular, / the W-LOUD refusal returns no kits." (L420-421).
- L497: **[P]** in the `creator` row, old `` `Never` (the run is refused, so no returned view holds it; mr spec §15, errata E67) ``, new `` `Never` (W-LOUD: the creator can never spend it; the run warns; mr spec §5c, errata E69) ``.
- L499: delete the whole `CreatorCannotSpend` row. The next row, `ShapesLine`, becomes the first `FailureKind` row and its first cell reads `FailureKind` (it is blank today): `| `FailureKind` | `ShapesLine { line, block }` | a `--shapes` `name` refusal |`. **[P]**
- L523 (row "5 Who can spend"): "W-REGROW's line, W-LOUD's refusal" becomes "W-REGROW's line, W-LOUD's line", and the clause " and `TypedOutcome::failure_kind` (`CreatorCannotSpend`)" goes, leaving "`RefugeView::creator` (`Regrow`)".
- L553: delete the clause "the W-LOUD refusal, which no consent overrides (mr spec §15), is the codec's and stays out of the GUI's consent"; the sentence ends after "the final-success gate".

### 1.9 TRACE (`design/TRACE_mr_v0_1.md`)

Test function names do not change (rows keep their ids). The Quote cell of a changed row quotes the new spec sentence; the Rule cell is the new expected output. Rows below are named by line and test.

- Fixture notes L7647 and L7658: "refused by W-LOUD" becomes "warned by W-LOUD" (L7658: "warned by W-LOUD (refuge 1, row `w14s2_wloud_refused`)").
- L7757 `w14s2_wregrow_addendum`: in the Rule cell, "RG3 without `--root-letters`: exit 1, W-LOUD's refusal (no seat of it is root-made as the run reads it)" becomes "RG3 without `--root-letters`: exit 0, W-LOUD's warning for refuge 0 once on stderr and once in alice's kit notes (no seat of it is root-made as the run reads it)"; and "exit 1, stderr's last two lines W-LOUD's refusal for refuge 0 and its why, no override line, and no line holds" becomes "exit 0, W-LOUD's warning for refuge 0 once on stderr, and no line holds". **[P]** (row not in the architect's list).
- L7758 `w14s2_wloud_refused`: Quote cell `"once it is funded, <c> can never spend it or take it back"`. Rule cell: `QMS: exit 0, stderr holds once the line "warning: refuge 1 \"Bob's\" has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back", alice's kit notes hold the same text without "warning: " once, stdout holds the card, and no stderr line starts "why:" or "mr: refuge"; QMS3: exit 0, that line, then once "warning: refuge 2 has no seat of creator alice's, …" (refuge 2 has no name), and no "(refuges 2 too)"; QSG: exit 0, "warning: refuge 0 has no seat of creator alice's, …" once`.
- L7759 `w14s2_wloud_flag`: Quote cell `"No flag is taken"`. Rule cell: `QMS plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly "error: unexpected argument at position 24 (not echoed)" (the flag after QMS's roles), no card; QMS: exit 0, W-LOUD's warning, and no stderr line holds "override"`.
- L7761 `w14s2_wloud_upgrade`: Quote cell `` "`upgrade` takes no root, so an `upgrade` whose creator holds no seat of a refuge prints W-LOUD" ``. Rule cell: `U1's `upgrade`: exit 0, stderr holds once "warning: refuge 0 has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back", alice's kit notes hold it once without the prefix, no "why:" line; plus `--accept-creator-cannot-spend`: exit 2, stderr's first line exactly "error: unexpected argument at position 22 (not echoed)" (the flag after U1's roles), no card`.
- L7793 `w14s2_wloud_wregrow_mixed_order`: the sentence "No flag: exit 1, no card on stdout, stderr's last three lines exactly:" … up to the second quoted line of the refusal and its why line, becomes "No flag: exit 0, a card on stdout, three consecutive stderr lines exactly, in refuge order: "warning: refuge 0 has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back"; the W-REGROW line for refuge 1 (unchanged text); "warning: refuge 2 has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back"; no "why:" line. With `--accept-creator-cannot-spend`: exit 2, …" (the rest of the cell unchanged). **[P]** (row not in the architect's list). The row's test keeps running the printed W-REGROW command (it is in `scripts/trace-runs-rows.txt` as "printed").
- L7795 `w14s2_wloud_flag_two_refuges`: Quote cell `"W-LOUD, when no spending path of the refuge has every seat in S(creator)"`. Rule cell: `Plan row: QMS3: exit 0, stderr holds once each "warning: refuge 1 \"Bob's\" has no seat of creator alice's, … or take it back" then "warning: refuge 2 has no seat of creator alice's, … or take it back", the first before the second, no "(refuges 2 too)" and no "why:" line; plus `--accept-creator-cannot-spend`: exit 2, the parser's line, no card`.
- L7808 `w14s2_typed_failure_kind`: Quote cell `` "`create` and `upgrade` go on" ``. Rule cell: ``api::create_typed` on QMS's request (signet): `failure_kind` is `None`, `outcome.code()` 0, `kits` non-empty, no failure callback recorded, and `outcome.stderr()` the stderr `api::create` returns for the same request, holding the W-LOUD line for refuge 1 exactly once and no "why:" line. Also run signet QMS3: the same, with the lines for refuge 1 and refuge 2 once each. QMSF's request, its control, has failure_kind == None`. The mutation sentence of the old cell (a typed-only truncation of the refuge vector) goes: no vector remains. **[P]**
- L7810 `w14s2_typed_matches_print`: in "QMS (refused)" drop "(refused)"; replace "`failure_kind` is `Some(CreatorCannotSpend { refuges: vec![1] })` and `Some(ShapesLine { line: 1, block: 0 })` for the QMS and 41-character runs, each with `kits` empty, and `None` for every other run" with "`failure_kind` is `Some(ShapesLine { line: 1, block: 0 })` for the 41-character run, with `kits` empty, and `None` for every other run (QMS included)"; and two more edits in the same Rule cell: "`RefugeView::creator` from stderr's W-REGROW line for that refuge, `Holds` when it has neither" becomes "`RefugeView::creator` from stderr's W-REGROW or W-LOUD line for that refuge, `Holds` when it has neither"; "`CreatorVerdict` Holds (X), Regrow (RG1, RG2);" becomes "`CreatorVerdict` Holds (X), Regrow (RG1, RG2), Never (QMS);".. **[P]**
- L7811 `w14s2_typed_callback_order`: "early W-LOUD and invalid-role refusals call no kits/plate/checklist hooks" becomes "early invalid-role refusals call no kits/plate/checklist hooks"; the test's QMS block (api.rs L1545-1551) is removed (QMS no longer refuses; the invalid-role case after it stays). **[P]** (row and test not in the architect's list).
- Stay (the flag stays unknown): L7751, L7752, L7760, and the rows of `w14s2_create_flag_accept_creator_cannot_spend` / `w14s2_upgrade_flag_accept_creator_cannot_spend`. L7762 `w14s2_wloud_order` stays (a role refusal still prints no W-LOUD line).

`python3 scripts/trace-quote-check.py` must pass with no new allowlist entry: the three misses the spec change strands (L7758, L7795, L7808; checked by applying §1.1-1.5 to a copy of the spec) are the rows whose Quote cells are replaced above.

### 1.10 Spec L16154-16155 (A1)

Old: ``off `--root` (since W54, only on a later card whose `--root-letters` let the creator regrow a spending path of every refuge it checks), the``
New: ``off `--root`, the``

The remedy texts at L16052-16054, L16137-16139 and L16172-16173 stay.

### 1.11 `design/SPEC_w14_stage2_plan_analysis.md` L478-481 (A2)

Old: ``Actual create_typed runs on fully supplied frozen inputs. Its CreatorCannotSpend refusal (W-LOUD) has no override, so no consent permits a retry of the same inputs (W54; mr spec §15, errata E67). Other refusals retain their normal gates.``
New: ``Actual create_typed runs on fully supplied frozen inputs. Its refusals retain their normal gates.``

L19 and L352-357 stay as they are.

## 2. Code delta (what the build writes; the architect's list, file:line on master)

- `crates/mr-codec/src/kits/refuges.rs`: in `creator_refuges`, the `tv::CreatorVerdict::Never` arm (L706, comment "W-LOUD refuses the run (`creator_refusal`): no text is printed") returns `(false, <text>)` with `<text>` as in section 0 (`refuge {k}{q} has no seat of creator {c}'s, …`; `q` is `refuge_q(card, r.k)`, already computed). `CreatorRefuge::text` doc (L646-648): "W-REGROW's or W-LOUD's text, without "warning: "". The comment at L632 already reads "or W-LOUD's warning text". Delete `pub fn creator_refusal` and its doc (L842-866).
- `crates/mr-codec/src/kits.rs`: delete the field `creator_refusal` and its doc (L1734-1736), the struct `CreatorRefusal` and its doc (L1739-), and the refusal branch (L2421-2437): the comment above it goes, and `warnings.extend(creator_refuges.iter().map(|x| x.text.clone()))` runs unconditionally (refuge order, W-REGROW and W-LOUD interleaved as `creator_refuges` returns them).
- `crates/mr-codec/src/app/create.rs`: delete the `if let Some(rf) = &kits.creator_refusal { … }` block and its comment (L3892-3902).
- `crates/mr-codec/src/api/typed.rs`: delete the variant `CreatorCannotSpend` and its doc (L257-262); `Never` doc (L250) reads exactly "W-LOUD: the creator can never spend it; the run warns." L94 stays (still true). rw uses no `CreatorCannotSpend` (0 grep hits, architect).
- `crates/mr-codec/src/api.rs` L108-109 **[P]**: "empty before that boundary, including the creator-cannot-spend refusal" becomes "empty before that boundary" (the sentence ends there).
- `scripts/api-stub/lib_stub.rs` (3 hits, mirrors typed.rs/api.rs): L1356 **[P]** "the run fails before that boundary, including unacknowledged W-LOUD." becomes "the run fails before that boundary."; L1640-1645 delete the `CreatorCannotSpend` variant and its doc; the stub's `Never` doc (`/// "never".`, L1633) stays. (L1477, the `creator` doc, stays.)
- `design/SPEC_mr_codec_api.md` edits are section 1.8.

## 3. RED rows

All rows run against master c364ccc9 (an `mr` built with `cargo build --locked --bin mr`) and fail there as printed; `bash scripts/creator-warn-fix-gate.sh c` runs them. Fixtures (exactly those of the existing tests, signet/testnet/regtest test seeds only): `A` and `H` the Q seeds ("abandon … about", "legal winner … yellow"), `K0`, `K1` fixture Q's keys, `KD` the FX1 D key `@1=[fef1645d/270028'/1'/1']tpubDC6d…`, `KG` gina's `@2=[726e9201/270028'/1'/2']tpubDDDp…`, `RN` the RN card `mr1q2qyqggqpz06hkvsyppqqxpxpgnxjacqqqe4gqhsjecmvvmlautyt5he0cl8ja2ql29`, `QF` = `--network regtest --height 973352 --time 1793000000`. The full strings are in the gate script's stage c. `W(<k><q>)` is section 0's text with `<c>` = alice. Shapes files: `qms.shapes` (blocks "name Family / template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000)))) / slots none / delta-blocks 52560" and "name Bob's / template wsh(and_v(v:pk(@1),after(1260000))) / slots none / delta-blocks 52560"), `qms3.shapes` (qms plus a third block "template wsh(and_v(v:pk(@1),after(1312560))) / slots none / delta-blocks 52560"), `rg3.shapes`, `rgm.shapes`, `gina.shapes` (the blocks of the tests with those names, printed in the gate).

| Row (test) | Command | Expected after the fix | On master (RED) |
|---|---|---|---|
| R1 `w14s2_wloud_refused` | `mr create --shapes qms.shapes QF --no-other-cards-on-these-paths --accept-12-word 1 --accept-12-word 2 --keys K0 K1 --seeds "A,H" --role alice=creator:A --role bob=cosigner:H` (QMS) | exit 0; stderr holds `warning: ` + W(1 "Bob's") once; stdout holds `    ` + W(1 "Bob's") once (alice's kit notes) and `card (2 chunks):`; no stderr line starts `why:` or `mr: refuge` | exit 1; stderr ends `mr: refuge 1 "Bob's" has no seat … take it back` then `why: there is no legitimate use … when their path unlocks`; no card |
| R1b | QMS with `qms3.shapes` (QMS3) | exit 0; `warning: ` + W(1 "Bob's") once, `warning: ` + W(2) once, in that order; no `(refuges 2 too)` | exit 1; first line ends `… or take it back (refuges 2 too)`, then the why line |
| R1c | `mr create 'wsh(and_v(v:pk(@0),after(1260000)))' --delta-blocks 52560 QF --preset none --no-other-cards-on-these-paths --accept-12-word 1 --keys K0 --seeds A --role alice=creator --role dana=cosigner:A` (QSG) | exit 0; `warning: ` + W(0) once | exit 1; `mr: refuge 0 has no seat …` and the why line |
| R2 `w14s2_wloud_flag` | R1 plus `--accept-creator-cannot-spend` | exit 2; stderr's first line exactly `error: unexpected argument at position 24 (not echoed)` (control: passes on master); QMS stderr has no line containing `override` | the flag half passes; QMS stderr has the why line (`… this refusal has no override …`) |
| R3 `w14s2_wloud_flag_two_refuges` | R1b | the refuge-1 line comes before the refuge-2 line | exit 1, no such lines |
| R4 `w14s2_wloud_upgrade` | `mr upgrade U1A U1B U1C --network signet --height 323000 --time 1793000000 --no-other-cards-on-these-paths --preset none --delta-blocks 52560 --seat-map H --role alice=creator --role dana=cosigner:H` (U1; the md1 strings are in the gate) | exit 0; `warning: ` + W(0) once on stderr, `    ` + W(0) once on stdout; no `why:` | exit 1; `mr: refuge 0 …` and the why line |
| R4b | R4 plus `--accept-creator-cannot-spend` | exit 2; first line `error: unexpected argument at position 22 (not echoed)` (control) | same (passes) |
| R5 `w14s2_wloud_wregrow_mixed_order` | `mr create --network testnet --addendum-to RN --no-other-addenda --shapes rgm.shapes --keys KD KG --role alice=creator:B --role bob=cosigner:D --role gina=cosigner:G --root-letters B,D --no-other-cards-on-these-paths --word1 @2=grief --height 1000000 --time 1900000000` (RGM) | exit 0; three consecutive stderr lines in refuge order: `warning: ` + W(0); the W-REGROW line of refuge 1 (text unchanged); `warning: ` + W(2); no `why:` line | exit 1; stderr's last three lines are the W-REGROW line, `mr: refuge 0 … (refuges 2 too)`, the why line |
| R6 `w14s2_wregrow_addendum` (control) | `mr create --network testnet --addendum-to RN --no-other-addenda --shapes rg3.shapes --keys KD --role alice=creator:B --role bob=cosigner:D --root-letters B,D --no-other-cards-on-these-paths --height 1000000 --time 1900000000` (RG3) | exit 0, W-REGROW for refuge 0 (passes on master) | same (passes) |
| R6b | R6 without `--root-letters B,D` | exit 0; `warning: ` + W(0) once on stderr and `    ` + W(0) once on stdout | exit 1; `mr: refuge 0 …` and the why line |
| R6c | R5's command with `gina.shapes` (one block `template wsh(and_v(v:pk(@1),and_v(v:pk(@2),after(1260000))))`) | exit 0; `warning: ` + W(0) once; no line holds `alice cannot spend it with a seed of their own` | exit 1; `mr: refuge 0 …` and the why line (the W-REGROW absence passes) |
| R7 `w14s2_wloud_order` (control) | `mr create 'wsh(pk(@0/**))' QF --preset none --no-other-cards-on-these-paths --accept-12-word 1 --keys K0 --seeds A --role alice=creator --role dana=heir:A` | exit 1; last line `mr: heir dana's kit would hold every seat: the heir never holds every seed`; no line holds `can never spend it` | same (passes) |
| R8 `w14s2_typed_failure_kind` | library: `api::create_typed` on QMS's request and on QMS3's (signet) | `outcome.code()` 0, `failure_kind` None, no recorded failure, `kits` non-empty, `outcome.stderr()` holds the `warning: …` line(s) once each and no `why: there is no legitimate use`; QMSF unchanged | the test as rewritten fails at `assert_eq!(o.outcome.code(), 0)`: `left: 1`, `right: 0` |
| R8b `w14s2_typed_matches_print` | library: case QMS | `code: 0`, `failure: None` | fails at `assert_eq!` `QMS: …` `left: 1`, `right: 0` |

How the RED runs were made (recorded in the author's report): R1 to R7 by `MR=<master mr> bash scripts/creator-warn-fix-gate.sh c`: 27 rows FAIL and 10 pass (the 10 are the controls above: the two flag rows R2/R4b with their parser lines, R6's two, R7's three, and the gina leg's "no W-REGROW text"). R8 and R8b by editing the two tests as section 5 says, in a scratch copy of master (not committed), and running `cargo nextest run --locked -p mr-codec -E 'test(/w14s2_typed_failure_kind|w14s2_typed_matches_print/)'`: both FAIL on master, both PASS on a scratch tree with section 2's `kits.rs`, `refuges.rs` and `create.rs` edits (that scratch tree's full suite, 4519 tests, fails exactly the nine tests of section 5).

## 4. Spec-sentence to row coverage map

| Spec sentence (new text) | Rows |
|---|---|
| §5c W-LOUD bullet: "on stderr "warning: <text>"" / "create and upgrade go on" | R1, R1b, R1c, R4, R5, R6b, R6c, R8 |
| "the same text without "warning: " in the creator's kit notes, at W-REGROW's place" | R1, R4, R6b (stdout line), R5 (order beside W-REGROW) |
| "No flag is taken … exit 2" | R2, R4b |
| `upgrade` "prints W-LOUD" | R4 |
| §5c kit notes "its W-REGROW or W-LOUD text when it has one" | R1, R4 |
| §16-order sentence "the last role check" (no W-LOUD check) | R7 |
| §7 "print W-LOUD's or W-REGROW's warning" | R1, R5 |
| E69 | gate stage b (title present; spec text names it) |
| API spec: no `CreatorCannotSpend`, no refusal clause | R8, R8b; gate stage b (code and spec grep) |
| Spec L16154-16155 (§1.10): "off `--root`, the" | gate stage b |
| Plan-analysis L478-481 (§1.11): "Its refusals retain their normal gates." | gate stage b |
| Manual 45-mr.md | no gate row: toolkit PR review (the lint does not check printed text) |

## 5. Tests that change (the nine that fail on a tree with section 2 applied; names unchanged)

`crates/mr-cli/tests/w14s2_cli.rs`:

- `w14s2_wloud_refused` (L3295): R1, R1b, R1c; the `last2` helper and the `W_LOUD_WHY` pairs go. The build adds one line directly above `fn w14s2_wloud_refused` in crates/mr-cli/tests/w14s2_cli.rs: `// Named before errata E69: W-LOUD now warns (exit 0); the name stays as its TRACE id.`
- `w14s2_wloud_flag` (L3334): R2; `no_override_line` (L1492-1499) is no longer used by it.
- `w14s2_wloud_flag_two_refuges` (L3349): R3 plus the flag half unchanged.
- `w14s2_wloud_upgrade` (L1917): R4, R4b (the flag half unchanged).
- `w14s2_wloud_wregrow_mixed_order` (L1987): R5 (the run-what-is-printed part, `regrow_command` on RG3B's card, unchanged; the flag half unchanged).
- `w14s2_wregrow_addendum` (L1771): R6b and R6c replace its two `exit(&o, 1)` legs.
- Helpers: `W_LOUD_WHY` (L1512), `no_override_line` (L1492), `w_loud_head` (L3288, the line without "mr: " and its refuge argument, used for the `warning: ` and kit-notes forms) are rewritten or deleted by the build as the tests need; `flag_refused` and `C2` stay.

`crates/mr-codec/tests/api.rs`:

- `w14s2_typed_failure_kind` (L1170-1200): R8 (the loop over `extra` keeps QMS and QMS3; the `kind`, `Some(kind)` and `io.failures == vec![kind]` assertions go; the `accepted` QMSF half stays).
- `w14s2_typed_matches_print` (L1300): the QMS case becomes `code: 0, failure: None` (R8b).
- `w14s2_typed_callback_order` (L1545-1551) **[P]**: the QMS block (code 1, no kits/other/closing events) is deleted.

Text-only comment hits that need no change (flag stays unknown or the test is a control): `w14s2_wloud_order` (L1856), `w14s2_upgrade_flag_accept_creator_cannot_spend` (L1939), `w14s2_create_flag_accept_creator_cannot_spend` (L2567), `w14s2_wloud_flag_unneeded` (L2652), `w14s2_help_lines` (L3468), `qsg_args`/`qgfh` comments. The trace-runs lists (`scripts/trace-runs-rows.txt`, `trace-runs-allowlist.txt`) gain and lose no line: no row changes between printed and not printed.

Not changed (history, not run in CI): `scripts/prove-fixed-excision.sh`, `scripts/plan-fixed-excision-check.py`, `scripts/plan-fixed-excision-gate.sh` and the PLAN_*, FOLLOWUPS and WORDING_REVIEW records name the old refusal; they record the retired plan and the coordinator may mark them superseded.

## 6. Outside mr (the coordinator's)

- refugium-wallet staging (`origin/design/w14s2-staging` `W14S2_STAGING.md`) S1 L32-37 and U1 L157-159: append to U1 "Superseded 2026-11-05 (B2): W-LOUD warns; mr creator-warning FIX." The rw spec's S4 changes are the architect's apply.py R2a-R2k.
- `ci/toolkit-manual.rev`: bump to toolkit master after the manual PR (section 1.7) merges.

## 7. Gate

`scripts/creator-warn-fix-gate.sh` (committed; its header states what it does not cover). Stages: `pre` (the OLD texts are on master), `a` (`cargo nextest run --locked --workspace --all-targets`), `b` (NEW texts present and OLD absent in the spec, API spec, errata and TRACE; the old why line is checked absent outside spec §15 and present in it, §15 being history; no `creator_refusal`, `CreatorRefusal` or `CreatorCannotSpend` in crates/ or scripts/api-stub/), `c` (R1 to R7 against the built `mr`), `d` (`trace-quote-check.py`, `trace-runs-check.py`, `ci/code-docs-check.sh`, `scripts/w14s2-plan/inventory.py` and `test_inventory.py`), `e` (this document names the script and `ci/code-docs-exempt.txt` lists it). The build's gate is: `bash scripts/creator-warn-fix-gate.sh pre` on master (green), then `bash scripts/creator-warn-fix-gate.sh a b c d e` on the build head, plus every CI job (the mutation gate, clippy, fmt, doc, the manual job at the bumped pin).

Coverage statement (also in the script): not covered are the library half of the RED rows outside stage a, the toolkit manual change and its mutation self-test, CI jobs other than those named, the mutation gate, the whole-diff review, the wallet side, and the prose of rustdoc.

## 8. Points the architect's text did not decide (marked [P] above; the coordinator confirms or rules)

1. Errata E69's body (the architect decided its title and that E67 item 4 stands).
2. Spec L16129-16130, not L16128, is the `upgrade` sentence (line number only; text as the architect gave).
3. API spec L411, L497, L499 (the `ShapesLine` row's first cell), L553 and `api.rs` L108-109 / `lib_stub.rs` L1356: the architect named L499, L523, L411, L421, L553 and `typed.rs:250`; L497's `Never` description and the stub and `api.rs` rustdoc clauses say the run is refused, so they would be false; the new wordings here are the minimal deletions or the `Never` doc the architect gave.
4. TRACE rows L7757, L7793, L7810 and L7811 (and tests `w14s2_typed_callback_order`'s QMS block) were not in the architect's list but fail or contradict after the change; new Rule/Quote cells are written here from decided texts.
5. The order of W-LOUD and W-REGROW warnings when a card has both: refuge order, as `creator_refuges` returns them and as the plan row "one line per such refuge, in refuge order" (`PLAN_build_w14-stage2-coverage.tsv` L78) already says for W-REGROW; R5 checks it.
6. Test function names stay (`w14s2_wloud_refused`, `w14s2_wloud_flag`, …) although they now describe a warning: a rename would touch TRACE ids, the coverage tsv and `design/w14s2-plan-existing-tests.json`.
