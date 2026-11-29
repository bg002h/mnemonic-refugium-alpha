# R0 review, fold I implementation plan, round 6, lens A (spec fidelity)

- **Artifact:** `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `b76262da`. The fold is `git diff d1c72d0d b76262da -- design/IMPLEMENTATION_PLAN_mr_fold_I.md`.
- **Spec:** `design/SPEC_refugium_mr1.md` (normative). Plan, spec and code lines are at `b76262da`.
- **Inputs:** `R0-mr-fold-I-r5-spec.md` (RA5), `R0-mr-fold-I-r5-build.md` (RB5); plan §11 "R0 r5".
- **Question:** are RB5-I1, RB5-I2, RB5-I3, RA5-M2 and RA5-M4 resolved, and did the fold add a spec misreading or contradiction?
- **Settled, not reopened:** O2, verify per shape, O5, "Every card", O3; every Minor/Nit already in plan §10 or FOLLOWUPS.
- **Reviewer:** independent and read-only. Nothing was built.

**Machine checks run:**
- `corpus_m4.rs`: `B::start` is at L69–77 and reads `header::FLAG_COUNT`. `grep -cE '^\s+raw\($'` gives 26, and there are 27 `B::start`/`B::default` call sites. Both match the plan.
- The printers match the code:
  - `call.head` is printed at `handout.rs:1129` and `:1203` only.
  - `current_command` (L1384–1398) is reached from `deadline_current_line` (L214, called at `address.rs:188` and `member.rs:192`) and from `migrating_lines` (L1457, called at `address.rs:178` and `current.rs:233`).
  - `DEADLINE_SPEND` is pushed only at `handout.rs:145`, and only when the deadline refuses, without `--for-spend` and without `--accept-deadline`.
  - The spend-line tag is built at mr-cli `export.rs:1218–1222` and `spend_header_for` is at codec `export.rs:400`.
  - `SPEND_LINE_HOW` is printed once per export, at mr-cli `export.rs:3481`.
- `export.rs:2654` is `stem()`. It is printed as `  stem: mr member MR1_CARD …`, once per seating (`export.rs:2513–2516`; snapshot `m12_golden__export_try_seatings.snap:17`, `:19`).
- `member.rs:337` is `md1 card:` and `:446` is the policy heading (`policy (for display only: …)` or the plain one). Both are human-readable text.

## Finding → resolved?

| Finding | Resolved? | Why |
|---|---|---|
| RB5-I1 | **yes** | "Old-layout oracles" now lists `corpus_m4.rs` `B::start` (L69–77) and its 26 raw vectors (L209–345). They are placed first, ahead of `corpus_m5.rs`, are written from the spec grammar with their own flag positions, and each vector is kept refused for its named reason. "Recomputed" was dropped in FI-1 Files (L460), A10's result and §3a. |
| RB5-I2 | **yes** | Row L750 now says "every other human-readable line (D9 (b))". `member --as descriptor` is named, with its `receive:`/`change:` lines bare, so it agrees with row L752 and D9 (b). |
| RB5-I3 | **yes, with residue** | A definition is added (L287–292), and the row (L753–760) has exact per-source counts, `--shape` matched to the shape, kit sheets asserted at 0, and one re-run per verb. Residue: RA6-M1 (the `stem` line), RA6-M2 (the definition's token rule), RA6-M3 (the `migrating_lines` route is not counted). None of these is a false PASS on the funds path (the recipe, export spend lines, and the deadline `mr current`). |
| RA5-M2 | **yes** | D9 (a) L311–318: the tag gains `, shape <k> (id <x>)` on K ≥ 2, and `SPEND_LINE_HOW` names the shape. The new row `fi_shapes_export_spend_header_names_the_shape` checks both and checks that K = 1 is byte-unchanged. This matches spec L10125 (the id form) and L10155 (export per shape). Nit RA6-N2 covers a mixed-K export. |
| RA5-M4 | **yes** | D9 (a) L304–307: `DEADLINE_SPEND` names `--shape <k>` on K ≥ 2, and the new row `fi_shapes_deadline_spend_names_the_shape` covers it. Under the definition it stays prose: the span is `` `mr member` `` with no trailing space. |

Machine-readable lines stay bare (spec L10154, "Every card"). The JSON, `receive:`/`change:`, md1 strings, `md` lines and `policy template:`/`policy key` lines are unchanged and bare. The address line keeps its id inside the parenthesis, with the address as its last token. The fold adds bare headings, which is RA6-M4.

Can a printed re-run for a shape-k member still reach another shape's descriptors? On the paths the row counts, no: the recipe (×2), export spend lines, the deadline `mr current` line, and `create`'s `mr current` lines all carry `--shape`. Two printed command templates are outside the counted set: `export`'s `stem:` line (RA6-M1) and the `migrating_lines` per-row `mr current` (RA6-M3). Neither is the spend path, and `address` re-checks per-shape guardrails before a hand-out, so neither reaches a wrong spend. Both are Minor.

## Counts of NEW findings

**Critical 0 / Important 0 / Minor 4 / Nit 2**

---

## Minor

### RA6-M1: `export.rs:2654` is listed as a printer, but it is the per-seating `stem:` line, which the new definition excludes and no row counts

- **Plan:** L295 ("`export.rs:2654` and `:2774` (the spend lines, …)"); definition L287–292; row L753–760 (export: "one spend line per `spend line of` header").
- **Spec:** L10040–10041, L10155.
- **Problem:** `stem()` prints `  stem: mr member MR1_CARD --network … --for-spend --epoch EPOCH --slot SLOT …` once per seating (`export.rs:2513–2516`). It is not a spend line. Its prefix `stem: ` is neither indentation nor an `(n) ` step marker, so under the definition it is not a runnable command and the row never checks it. On K ≥ 2 the plan also does not say which `--shape` a card-wide seating stem carries.
- **Fix:** either name `stem:` in the definition's allowed prefixes and say the stem is printed per shape with its `--shape <k>` (and count it in the row), or move `export.rs:2654` to "Not printers" as a template the heir is not told to run.

### RA6-M2: the definition's "next token is a card string" rejects a correct line that puts `--shape <k>` right after the verb

- **Plan:** L287–292 (definition). The row runs `mr address --shape 1 <J4> --index 0` (L750), with the flag placed first.
- **Spec:** L10153 (`--shape k` is an ordinary flag; position not fixed).
- **Problem:** if the implementer emits `mr member --shape 1 mr1… …`, the line stops matching the definition. The exact counts in L753–760 then fail on a correct implementation, and the row gets edited at GREEN without review. This is a false FAIL, not a false PASS.
- **Fix:** let the definition skip an optional `--shape <k>` before the card token, or prescribe where `--shape <k>` goes (after the card strings).

### RA6-M3: `current_command`'s `migrating_lines` route is named as a printer but is in no counted source

- **Plan:** L299–301 ("…and per row at `handout.rs:1457`"); A11 L1509; row L753–760, whose sources are `create`, `member --for-spend`, `export`, the deadline-refused `address`/`member`, and the kit sheets.
- **Spec:** L10040–10041, L10153.
- **Problem:** `migrating_lines` prints `row r: `mr current … --slot r`` for each qualifying row. It is called from `address`'s open refusal at a row ≠ 0 (`address.rs:178`) and from `current` (`current.rs:233`). The plan does not prescribe adding `--shape` inside `current_command` rather than at its callers. A fix applied only on the deadline path passes the row, and a shape-k migrating operator would then be pointed at shape 0's rows.
- **Fix:** add `address --shape 1` (open refusal at a row ≠ 0) and `current --shape 1 --slot <r>` (migrating rows) to the row's sources with exact counts, or state that `--shape` is added in `current_command` itself (`CardCall` gains the shape).

### RA6-M4: D9 (b) now keeps two human-readable headings bare, which contradicts its own opening rule and goes further than the filed spec-thread note

- **Plan:** L319–330. The rule opens with "every human-readable stdout line … begins `shape <k>: `", then L327–330 say "its `md1 card:` heading at L337 stays bare too" and "its heading at L446 stays bare too". The §10 note for RA5-M3 covers only machine-readable stdout.
- **Spec:** L10153–10154 ("printed on every line of a K ≥ 2 card").
- **Problem:** `md1 card:` and `policy (for display only: …)` are human-readable and are not parsed. Exempting them contradicts (b)'s first sentence. It also narrows L10154 beyond the machine-output exemption the spec thread is being told about. No wrong result follows, because the `member (…)` heading names the shape.
- **Fix:** prefix both headings `shape <k>: ` like every other human-readable line. Or keep them bare, add them as a named exception to (b)'s opening sentence, and extend the §10 spec-thread note.

## Nit

### RA6-N1: "the spend lines, one per member, seating and shape" (L295–296)

Spend lines are one per card × seating (snapshots `export_try_seatings.snap:47`, `:49`), and per shape on K ≥ 2. They are not per member, since EPOCH and SLOT are placeholders. **Fix:** read "one per card, seating and shape".

### RA6-N2: "on such a card" (L317) is undefined for an export of mixed K

`SPEND_LINE_HOW` is printed once per export (`export.rs:3481`), and an export can take several cards (`HIT_TO_MEMBER`: "several cards or seatings"). **Fix:** use the shape wording when any card in the export has K ≥ 2.
