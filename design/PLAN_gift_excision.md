# PLAN: excise gift (W23)

Build plan for spec §14 "Excise gift" (spec PR 138, head be372d16 and later on
master). Slim: step order, RED rows, coverage map, tests that change, a gate.
The spec decides every text; where plan and spec disagree the plan is the
defect. Nothing changes in the wire, any card's bytes, Δ's default (52,560
blocks) or the seedless creator.

Inputs: spec §14 (items 1-8, Tests that change, Build impact 1-12); FOLLOWUPS
`gift-excision-build-impact` (12 lines, `owed-to-build`, each closed by its GREEN
commit), `gift-excision-runs-owed` (1)-(3) and the minors `gift-excision-r1-*`,
`-r2-*`, `-r3-*`; errata E63 items 1-8 (mirror of §14 items 1-8; item 7 is void
text, spec-only); rulings W23, W24 and the architect's D1, D2, D3, D5, V1-V8.
The coverage map is `design/PLAN_gift_excision-coverage.tsv` (every line a quote
from SPEC, FOLLOWUPS or TRACE, checked verbatim by the gate).

Gate: `scripts/plan-gift-excision-gate.sh plan|red|implementation`, helper
`scripts/plan-gift-excision-check.py`. Run it once per phase to a file and grep.
Toolchain: `$HOME/.cargo/bin` first in PATH (cargo 1.85.0), `cargo nextest run
--locked`, never `--release`, target dir under /scratch, worktree not under /tmp.

## 1. Phases and step order (one implementer)

P0. Before any edit: `bash scripts/plan-gift-excision-gate.sh plan` is PASS on
the starting head (fixed inventory, trace-quote, trace-runs, plan inventory 127
rows, coverage). A FAIL here means the inputs moved: stop and report.

P1, the RED commit (tests and data only, no production edit):
1. Move every fixture and helper that names a gift role or preset (70, listed in
   section 5) to heir, cosigner or executor roles and the six presets. The three
   renamed tests (`w14s2_fixed_epoch0_destination_runs`,
   `w14s2_fixed_seatless_creator_runs`, `w14s2_fixed_epoch1_destination_runs`)
   already carry their new names; give them their new bodies (executor or
   heir roles, no birthday clause in the FIXED const at
   `w14s2_fixed_advice.rs:18`). They are GREEN controls both before and after (E65, section 9).
2. Rewrite the 32 tests of section 3 to the new texts of their TRACE rows
   (29 of §14 plus the three of r1-M1): 13 are `red`, 19 `fixture` (section 3a).
3. Add the three new rows `w23_role_value_refused`, `w23_preset_value_refused`,
   `w23_help_text_clean` (section 3). Their TRACE rows are in this plan PR
   (after `w14s2_role_unknown_text`; quotes from spec §14 *Build impact* items
   at L36611, L36607 and L36596; the third is class O, listed "not printed" in
   `scripts/trace-runs-rows.txt`); the build copies the section 3 texts into
   the tests.
4. Delete the 18 tests of section 4 in this commit (their helpers move in
   step 1); their `body_sha256` rows go in P2 step 8. Do not touch
   `design/w14s2-plan-existing-tests.json` yet.
5. Run `gate red` once. Expected: the 13 `red` and 3 new rows FAIL; the 5
   control and 19 `fixture` rows PASS (section 3a: they pass on the old code);
   counts 0, 5, 13, 19, 3 compile (delete, control, red, fixture, new). A
   `red` row that passes here is reported (a STOP), never edited to fail. Also expected to fail at this point, outside the gate's filters and not a STOP, because they assert the FIXED item text that production (`create.rs` L4820) stops printing the birthday clause for only in P2: `w14s2_fixed_all_fixed`, `w14s2_fixed_mixed`, `w14s2_fixed_epochless`, `w14s2_fixed_card_current_unchanged`, `w14s2_fixed_later_metadata`, `w14s2_fixed_typed_parity` (mr-codec `api.rs`) and `api_parity::fixed_advice_cli_parity`. They pass again at P2; any other failure outside the 13 `red` and 3 new rows is a STOP. A
   control or `fixture` row that FAILS is reported (a STOP, not a fix). The gate's last line
   is `GATE red: PASS` (its plan-inventory step prints SKIP: the body hashes
   are recomputed in P2 step 8).

P2, the GREEN commit (production, data, inventory):
6. Production, in the order of Build impact 1-8 (section 6). Each Build impact
   item closes its FOLLOWUPS `owed-to-build` line in this commit.
7. Delete everything only the deleted tests used.
8. Re-bless the two snapshots and the m10a vector (the data rows of section 5);
   the two `runs.json` files: hand-edit, never recapture: replace each `an heir
   or gift role not named is sealed` with `an heir role not named is sealed` (§5c,
   D5) and each `, a gift preset's executor lock \`after(1312560)\` plus the same,
   and heir 1` with `, and heir 1` (§7 *Privacy*'s E63 text). Re-bless `fj3_base/kits.json` the same way: 18 hashes, as §5 says (E66). Recompute `body_sha256` for every changed row of
   `design/w14s2-plan-existing-tests.json`; delete its 17 rows of deleted tests
   (127 rows become 110; `w14s2_plan_gift_never` is the 18th test but its row
   count follows the file, which the gate checks).
9. Edit the inventory scripts (item 10): `scripts/w14s2-plan/inventory.py`
   L226, L286, L359 and `test_inventory.py` L74, L187, L188, L220.
10. Run `gate implementation` once to a file. Every check PASS, including
    `w14s2-plan-live` (section 9, Q2), which closes Build impact 8. Quote the
    gate's `count red`, `count new` and `count control` lines (`matched 13`,
    `matched 19`, `matched 3`, `matched 5`) and its `redgreen:` line in the GREEN commit
    message; that commit sets FOLLOWUPS `gift-excision-build-impact` (12) closed.

P3, the docs commit: apply the spec and FOLLOWUPS minors of section 7, then
run `gate implementation` once to a file; every check PASS (the P3 docs edits
can move quotes).

P4, the toolkit manual lockstep PR (item 11) in mnemonic-toolkit: update
`docs/manual/src/40-cli-reference/45-mr.md` (at toolkit origin/master 368ec33a)
to the new help lines, role list, six presets and refusal texts; the manual
PR merges first, then this repo's `ci/toolkit-manual.rev` pin moves in the
landing. The section heading at 45-mr.md L3598 becomes exactly "### Roles,
refuges and timelocks (W-14 stage 2)" and the bold run-in at L3750 becomes
"**The default Δ and the date band.**" (architect gift-excision-3, Q1).
FOLLOWUPS `gift-excision-r1-n4` closes with the toolkit PR's GREEN, text
"decided by architect gift-excision-3: `### Roles, refuges and timelocks
(W-14 stage 2)`". The gate's `manual-heading` check, run with `TOOLKIT_REPO` a
checkout of the manual PR's head: exactly one line equal to the heading, no
"refuges and gifts", no "The gift presets" run-in. Run `gate implementation`
with `TOOLKIT_REPO` a checkout of the manual PR's head; `manual-lint` and
`manual-residue` both PASS before that PR merges. The manual PR's `manual` job,
including `Mutation-test the flag lint (ci/doc-flag-lint.test.sh)`, is green on
its head before it merges.

## 2. Rulings against the spec

Every holder-facing text, refusal and exit code is in the §14 items and the
TRACE rows named in section 3. This plan decides none of them. Where the spec's
sentence and its TRACE row differ (observation O1) the TRACE row is the test.

## 3. RED rows

Printed command: each row runs as its TRACE row writes it, through the public
CLI (or `mr_codec` for the codec and plan rows). To run them: the filter that
`python3 -I scripts/plan-gift-excision-check.py filter red` prints, with
`cargo nextest run --locked --workspace --all-targets --all-features -E
<filter>`; the matched count must equal 13 (a short count is a FAIL); the same with
`filter fixture` must match 19. The second column is the start of the TRACE row's own expected output (the full text
is in TRACE and in §14); the third names the wrong implementation the row
catches. Each `red` row is RED after P1 because the old code still prints the
old text or still accepts gift; each `fixture` row passes on the old code
(section 3a). All are GREEN after P2.

| row | expected (TRACE row, start) | wrong implementation caught |
|---|---|---|
| `fi_create_root_t6_no_role_form` | T6's no-role form, ended by the root-refusal tail, before `SeatUnlisted`: J1 (FX1) with `--role alice=creator:B`, `--seat-map B,D`: seat @1, letter D; FX5 {B} with `alice=creator:C`, `--seat-map C,B`: with "B is root 1's only letter."; J2's template (FX7) with `alice=creator:B`, `eve=cosigner:E`, `-... | keeps `gift` parseable or in the printed role list |
| `m13a_create_flag_role` | roles (mandatory; `letter#fp`, `hot` tokens) | keeps `gift` parseable or in the printed role list |
| `pr43_remint_heir_card_modes` | (spec PR 43 (4), R5-8(a)) the re-mint note of both verbs names the heir card modes after the roles, an heir role not named being sealed | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_at52_executor` | QGFH: erin's kit notes hold AT52 exactly once, "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell dana" (measured with `mr` at fb3fbfcc), before AT73; frank's and dana's notes hold no AT52 | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_carry_over_no_names` | a carry-over successor of QMSF (`--supersedes <QMSF> --replace @1`, bob's new seed by `--word1 @1=<word 1 of a seed of a fresh letter>` and its key, `--role alice=creator:A --role bob=cosigner:<L′>` and `--accept-creator-cannot-spend`): its kits' block reads "refuge 0 (shape 0, id …)" and "refuge 1 ... | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_closing_checklist_new_roles` | QGF's closing checklist holds "each co-signer, each executor with letters, and each heir whose card is open, runs `mr verify MR1_CARD --network regtest --seeds \"THEIR_OWN_SEED\" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` at their kit, …" and "each heir whose card is sealed or with an execut... | keeps a gift-only seat, plate or `every_seat` branch in the kit text |
| `w14s2_heir_card_executor_target` | QGFH plus `--heir-card dana=executor:frank`: exit 0, frank's kit notes hold "executor for heir dana, whose kit holds seeds and no card: their recovery starts with this kit: …" (measured with `mr` at fb3fbfcc); QGFH plus `--heir-card dana=executor:erin` (an executor with letters): exit 1, "mr: `--hei... | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_help_lines` | `mr create --help` holds each of §11.2's help lines (`--role`, `--heir-card`, `--accept-creator-cannot-spend`, `--template-preset`, `--shapes`, `--delta-blocks`) once, exactly; `mr upgrade --help` holds the `--role` line with `upgrade`'s tail, the `--heir-card` line and the `--accept-creator-cannot-... | keeps `gift` in a help line |
| `w14s2_preset_menu` | `mr create --template-preset nope` with Q, K0 and K1: exit 1, stderr's last line exactly "mr: `--template-preset`: the presets are owner-heir, owner-heir-tr, 2of3-heir, 2of3-heir-tr, 3of5-2heirs, 3of5-2heirs-tr: owner-heir (the owner spends any time, the heir after the epoch deadline); owner-heir-tr... | keeps a gift preset in the menu or the table |
| `w14s2_refuges_block_multi` | QMS's file with block 0's name line replaced, one run each: `name` and 41 × "x": exit 1, "mr: `--shapes` line 1 (block 0): refuge name \"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\" has 41 characters: a name has 1 … 40"; `name` alone: "… refuge name \"\" has 0 characters: a name has 1 … 40"; `name Fa... | keeps a gift-only seat, plate or `every_seat` branch in the kit text |
| `w14s2_role_executor_kits` | QGFH: exit 0; kit erin's header "kit erin (executor):", its ms1 plates seed H, its mk1 plates seat @0; kit frank's header "kit frank (executor):", no ms1 plate, mk1 plates seats @0 and @1, as a helper's kit lists them; kit alice (creator) no ms1 plate, mk1 plates @0 and @1; kit dana (heir) ms1 seed ... | keeps a gift-only seat, plate or `every_seat` branch in the kit text |
| `w14s2_role_multi_bag_lines` | Plan row (review r3 S1 M-1's fix): TS: exit 0; its bag label begins "sealed: the mr1 card of set 228fcfb56eafb25c (digest 6b22cefade83128f) and 2 mk1 plates, for heir bob (heir): open it only to recover this set's funds"; every kit's re-mint item holds "an heir role not named is sealed" | keeps a gift-only seat, plate or `every_seat` branch in the kit text |
| `w14s2_role_multi_kits` | TS: exit 0; two kits for bob, headed "kit bob (heir):" (ms1 plates seed H, sealed with its bag) and "kit bob (co-signer):" (ms1 plates seed I); the plate lines read "kit bob (heir), ms1 plate of seed H: …" and "kit bob (co-signer), ms1 plate of seed I: …", and the mk1 plate lines' tails read "(kits ... | keeps a gift-only seat, plate or `every_seat` branch in the kit text |
| `w14s2_role_no_role_refusal` | X's command with no `--role`: exit 1, stderr's last line exactly "mr: create needs a --role per participant: NAME=creator/heir/cosigner/executor:SEEDS, NAME=creator, NAME=executor or NAME=helper"; U1's `upgrade` with no `--role`: the same with "upgrade needs" | keeps `gift` parseable or in the printed role list |
| `w14s2_role_trailing_colons` | X's command plus `--role dave=executor:`: exit 1, "mr: `--role` value 4: a trailing `:` with no letters (an executor without letters lists none: write `dave=executor`); write `--role NAME=ROLE[:LETTERS]`"; X with `alice=creator:`: exit 1, "mr: role alice=creator: a trailing `:` with no letters: writ... | keeps `gift` parseable or in the printed role list |
| `w14s2_role_unknown_text` | X's command with `--role carol=boss:I` in place of carol's: exit 1, stderr's last line exactly "mr: `--role` value 3: unknown role (creator, heir, cosigner, executor or helper); write `--role NAME=ROLE[:LETTERS]`" | keeps `gift` parseable or in the printed role list |
| `w14s2_shapes_name_not_on_card` | QMSF's card strings, set id and digest equal those of the same run with both `name` lines and the `fixed` line removed (85a1f858a1609aec, b52e3de99162f8a2); `mr decode` of the card prints neither name; T14 (`mr member <QMSF> --network regtest --height 973352 --time 1793000000 --epoch 0 --slot 0 --se... | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_shapes_name_refusals` | QMS's file with block 0's name line replaced, one run each: `name` and 41 × "x": exit 1, "mr: `--shapes` line 1 (block 0): refuge name \"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\" has 41 characters: a name has 1 … 40"; `name` alone: "… refuge name \"\" has 0 characters: a name has 1 … 40"; `name Fa... | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_t6_new_tokens` | RG1E: exit 1, stderr's line exactly "mr: seat @0 (letter B) is executor erin's, and root 1's mask lists B: a root makes no executor's seed. B is root 1's only letter. nothing is minted: keep this root's paper, destroy nothing, and never wipe a signer that holds someone else's seed; <the procedure po... | keeps `gift` parseable or in the printed role list |
| `w14s2_upgrade_flag_accept_creator_cannot_spend` | flag row: U1's `upgrade` plus `--accept-creator-cannot-spend`: taken, exit 0 (row `w14s2_wloud_upgrade`) | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_wloud_flag` | QMSF: exit 0, set id 85a1f858a1609aec; stderr holds once "warning: refuge 1 \"Bob's\": creator alice can never spend it or take it back (--accept-creator-cannot-spend): no seat of it is alice's, and no spending path of it has only seeds alice can regrow"; alice's kit notes hold it without "warning: ... | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_wloud_flag_two_refuges` | Plan row: QMS3 plus `--accept-creator-cannot-spend`: exit 0; stderr holds, once each and in this order, "warning: refuge 1 \"Bob's\": creator alice can never spend it or take it back (--accept-creator-cannot-spend): no seat of it is alice's, and no spending path of it has only seeds alice can regrow... | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_wloud_order` | `create "wsh(pk(@0/**))"` with Q, K0, `--seeds "<A>"`, `--accept-12-word 1`, `--role alice=creator --role dana=heir:A`: exit 1, stderr's last line "mr: heir dana's kit would hold every seat: the heir never holds every seed" (measured with `mr` at fb3fbfcc), no W-LOUD line (the role refusal comes fir... | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_wloud_refused` | QMS: exit 1, stderr's last three lines exactly "mr: refuge 1 \"Bob's\" has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back", "why: funds in a refuge its creator can never s... | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_wloud_wregrow_mixed_order` | RG3: exit 0; stderr holds once W-REGROW for refuge 0 with "spending path 1 (D)" and "`mr child --network testnet --letters D MR1_CARD`", and alice's kit notes hold its text. Run what you print, MR1_CARD RG3's strings (an addendum: no `--card`), FX1's words: exit 0, "seat @1 letter D: child of this r... | keeps the gift `hot` refusal or the gift form of the why line |
| `w14s2_typed_matches_print` | For each of X, X plus `--role dave=helper`, X with `--role carol=boss:I` in place of carol's (refused), QOH, QT, QMS (refused), QMSF, QMS's file with block 0's name 41 × "x" (refused), TS, TS plus `--heir-card bob=open`, RN, RA, RG1, RG2, QGFH plus `--heir-card dana=executor:frank`, HC, XQ and XG, `... | keeps the gift spends-today form, the gift catalogue entries or the birthday clause in plan analysis |
| `w14s2_role_parse_codec` | codec: `mr_codec::kits::parse_role` on "erin=executor" gives role `Executor` with no letters, on "erin=executor:H" `Executor` with H, on "alice=creator" `Creator` with no letters; on "carol=boss:I" the error text "`--role carol=boss:I`: unknown role `boss` (creator, heir, cosigner, executor or helpe... | keeps `gift` parseable or in the printed role list |
| `w14s2_plan_catalogue` | All six catalogue choices return the pinned paths/quorums, one refuge each, layout S+16, default delta52560 and no minted output. Raw identical Custom text has no default delta; its absolute locks without explicit delta are InvalidAxis, not an epochless success. | keeps the gift spends-today form, the gift catalogue entries or the birthday clause in plan analysis |
| `w14s2_plan_timing` | Custom `wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))` with explicit delta52560 at Q: epoch0 locks1260000/1312560; at height1260000: epoch1 locks1312560/1365120. Custom after(1250100), explicit delta52560 and lead0 at Q retains height+100 and band T+57000..T+63000; at hei... | keeps the gift spends-today form, the gift catalogue entries or the birthday clause in plan analysis |
| `w14s2_wregrow_one_root` | RG1: exit 0; stderr holds once "warning: refuge 0 has no seat of creator alice's: alice cannot spend it with a seed of their own, but can by regrowing the seeds of its spending path 1 (B) on the offline computer: `mr child --network testnet --letters B MR1_CARD`, typing root 1's plate at its prompt ... | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_bare_creator_kit` | QSGF: kit alice (creator) holds no ms1 plate and seat @0's mk1 plate; RG1: kit alice holds root 1's plate (the root plate lines of a root run) and the mk1 plates of seats @0 and @1, and no ms1 plate | keeps a gift role or preset in the fixture path so the case still passes through gift code |
| `w14s2_delta_default` | QOH: exit 0, set id 991a8997f190336a, digest 14a7d95cd151ff3e; stdout holds "delta: 52,560 blocks", "1 epoch ≈ 347 … 383 days" and "Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from the preset", and no line beginning "the suggested delta is" (§4 P: 52,560 is the suggestion); ... | keeps the gift spends-today form, the gift catalogue entries or the birthday clause in plan analysis |

New rows (RED after P1: the old code accepts the value; GREEN after P2). Each
runs as printed and is run by the gate's `-E` filter for kind `new`.

| row | printed command | expected | wrong implementation caught |
|---|---|---|---|
| `w23_role_value_refused` | X's command (fixture `x_run`) with roles `alice=creator:A` and `bob=gift:B` | exit 1; stderr's last line exactly: mr: `--role` value 2: unknown role (creator, heir, cosigner, executor or helper); write `--role NAME=ROLE[:LETTERS]` | `gift` still parses, or the list still names it |
| `w23_preset_value_refused` | `mr create --template-preset gift` with the fixture keys | exit 1; the unknown-preset refusal whose menu lists exactly owner-heir, owner-heir-tr, 2of3-heir, 2of3-heir-tr, 3of5-2heirs, 3of5-2heirs-tr (the text of `w14s2_preset_menu`) | a gift preset still expands |
| `w23_help_text_clean` | `mr --help`, `mr create --help`, `mr upgrade --help` | exit 0 each; none of the three outputs contains "gift" | a help line or the about text still names gift |

Plan leg of `w14s2_role_parse_codec`: `parse_role` on "bob=gift:B" gives the
error text "unknown role `gift` (creator, heir, cosigner, executor or helper)".
The row names `w23_*` are the plan's (observation O3).

## 3a. Measured kinds (review r1 I-7)

Each of the 32 rows was measured on a scratch worktree (detached at the plan
head e3e8a6a1, deleted afterwards, nothing committed): production code
unmodified, the row's test files edited to its new TRACE fixture and assertion,
then `cargo nextest run --locked --no-fail-fast -E 'test(/(^|::)<row>$/)'`
(`PATH` with `$HOME/.cargo/bin` first, cargo 1.85). PASS means the row passes on
the old code, so its tsv kind is `fixture`; FAIL means kind `red`.
Interpretations the measurement needed, all inside the rows' TRACE text:
`w14s2_typed_matches_print` runs 19 cases (the 21 less the two gift cases) and
its TS-open check is narrowed to the Heir kit; `w14s2_bare_creator_kit`'s
RG1 line reads "  mk1 plates: seats @0, @1" (the existing multi-seat format);
`m13a_create_flag_role` decides no assertion of its own beyond the usage quote
`w14s2_help_lines` asserts, so it passes unedited. The build still updates
`m13a_create_kits.rs` L60 and L73 (they belong to `w14s2_role_unknown_text` and
`w14s2_role_no_role_refusal`) and `m13b_upgrade_kits.rs` L334.

| row | old code | kind |
|---|---|---|
| `fi_create_root_t6_no_role_form` | FAIL | red |
| `m13a_create_flag_role` | PASS | fixture |
| `pr43_remint_heir_card_modes` | FAIL | red |
| `w14s2_at52_executor` | PASS | fixture |
| `w14s2_bare_creator_kit` | PASS | fixture |
| `w14s2_carry_over_no_names` | PASS | fixture |
| `w14s2_closing_checklist_new_roles` | FAIL | red |
| `w14s2_delta_default` | FAIL | red |
| `w14s2_heir_card_executor_target` | PASS | fixture |
| `w14s2_help_lines` | FAIL | red |
| `w14s2_plan_catalogue` | PASS | fixture |
| `w14s2_plan_timing` | PASS | fixture |
| `w14s2_preset_menu` | FAIL | red |
| `w14s2_refuges_block_multi` | PASS | fixture |
| `w14s2_role_executor_kits` | PASS | fixture |
| `w14s2_role_multi_bag_lines` | FAIL | red |
| `w14s2_role_multi_kits` | PASS | fixture |
| `w14s2_role_no_role_refusal` | FAIL | red |
| `w14s2_role_parse_codec` | FAIL | red |
| `w14s2_role_trailing_colons` | PASS | fixture |
| `w14s2_role_unknown_text` | FAIL | red |
| `w14s2_shapes_name_not_on_card` | PASS | fixture |
| `w14s2_shapes_name_refusals` | PASS | fixture |
| `w14s2_t6_new_tokens` | FAIL | red |
| `w14s2_typed_matches_print` | PASS | fixture |
| `w14s2_upgrade_flag_accept_creator_cannot_spend` | PASS | fixture |
| `w14s2_wloud_flag` | PASS | fixture |
| `w14s2_wloud_flag_two_refuges` | PASS | fixture |
| `w14s2_wloud_order` | PASS | fixture |
| `w14s2_wloud_refused` | FAIL | red |
| `w14s2_wloud_wregrow_mixed_order` | FAIL | red |
| `w14s2_wregrow_one_root` | PASS | fixture |

## 4. Controls and deletions

Controls (GREEN before and after; a RED control is reported, never fixed by
editing the test): the three renamed rows of P1 step 1 (GREEN controls, E65:
spec Build impact 12 calls them RED rows, but with their new fixtures they
assert no gift text and pass on the old code), and
`w14s2_executor_hot_child_note`, `w14s2_fixed_address_refusal` (TRACE wording
changed in PR 138 but not in the spec's 29; observation O2).

Deleted (18, P1 step 4; the gate's `count` for kind `delete` is 0 in `red` and
`implementation`; the tsv keeps the 18 rows for coverage): `w14s2_g17_revocable`, `w14s2_gift_every_seat_recovery_runs`,
`w14s2_gift_hot_child_note`, `w14s2_gift_later_no_plate_check_runs`,
`w14s2_gift_later_plate_check_runs`, `w14s2_gift_preset_lag`,
`w14s2_gift_presets`, `w14s2_gift_root_plate_check_runs`,
`w14s2_gift_spends_today_seat_map_tail`, `w14s2_gift_upgrade_md1_copy`,
`w14s2_heir_card_gift_modes`, `w14s2_role_gift_hot_parent`,
`w14s2_role_gift_hot_refused`, `w14s2_role_gift_kit`,
`w14s2_role_gift_no_every_seat`, `w14s2_role_gift_spends_today`,
`w14s2_gift_kit_notes_heir_forms_codec`, `w14s2_plan_gift_never`.
Their TRACE rows are already gone on master.

## 5. Existing tests that change, by file

Rule: a test that is not in sections 3 or 4 keeps its assertions and its name (the FIXED const and `w14s2_fixed_typed_parity`'s literal lose only the birthday clause; P2 step 8 recomputes that body's `body_sha256`); if it
fails after P2 the fix is in production code or a fixture, never an assertion.
- `crates/mr-cli/tests/w14s2_cli.rs`: fixtures `x_run`, `X_ROLES`,
  `X_HEIR_CARD`, `ts_run` (holds `bob=gift:I`; becomes an heir or cosigner
  role); `w14s2_role_unknown_text` L706 and `w14s2_role_no_role_refusal` L722
  hold the old gift texts.
- `crates/mr-cli/tests/w14s2_fixed_advice.rs`: gift fixtures L70, L788, L1168;
  FIXED const L18 (birthday clause); the three renamed tests.
- `crates/mr-cli/tests/m13a_create_core.rs`: the PRESETS table L108-114 loses
  its four gift entries; `m13a_create_vec_presets_six` L118 stays GREEN
  (observation O4).
- `crates/mr-codec/tests/api.rs` L1017 (birthday), `crates/mr-codec/src/app/create.rs`
  L4820 (birthday, production side).
- Data: `crates/mr-cli/tests/fj1_base/runs.json` and `fj2_base/runs.json` (the
  two text replacements of step 8: hand-edit, never recapture);
  `crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt` and
  `m13a_fold_r5__oh_tr_create.txt` (the preset menu); `crates/mr-cli/tests/fj3_base/kits.json` (18 hashes: the 16 `run/*` golden 6 changed back to their `e538cb2c^` values, the two snapshots' new hashes; hand-edit, never recapture; E66);
  `crates/mr-codec/tests/vectors/m10a_refuse_role_grammar.json` (the
  unknown-role text); `design/w14s2-plan-existing-tests.json` (127 to 110).
- Counts, machine-checked by the gate: 18 deleted, 3 renamed, 32 rewritten (13 `red`, 19 `fixture`), 70
  fixtures and helpers, no test named `*gift*` or `*birthday*` and no "gift" in
  any snapshot at the end (the `residue-src` check; allowed test-code hits only
  inside the three `w23_*` rows and `w14s2_role_parse_codec`).
- Wire untouched (item 8): the `wire-untouched` check fails on any changed path in
  a corpus, vector or snapshot directory other than the six data files above,
  and on any change to `.github/`, `vendor/` or `Cargo.lock`.

## 6. GREEN steps (production, order of Build impact)

Sites are the spec's own cites at fb3fbfcc; line numbers move, search by name.
1. Help and doc text (item 1): remove gift from `--help` lines and docs.
2. Presets (item 2): `create.rs` L80-83, the four gift presets and their
   description lines; six remain.
3. Roles in `create` (item 3): the role parser, grammar text, no-role refusal,
   the order list; `PlanRoleKind::Gift`.
4. Errors (item 4): `error.rs` L452 and the gift variants; the wrapper at
   `error.rs@fb3fbfcc:L738` passes `true` (r2-M2).
5. Closing checklist (item 5).
6. Kits (item 6): `kits.rs` L108-145; remove `Kit::every_seat` and its dead
   branches (`bag_label`'s `no_plate`, the open mode's no-`--keys` form,
   `heir_plate_check_chain`'s `bag_plates`), `closed_gift`.
7. Public API (item 7): `api/plan.rs` L118-125; stub check
   `scripts/api-stub-check.sh` PASS.
8. Plan analysis (item 8, V1-V8): G12's gift form (`GiftSpendsToday`), G16 and
   G17 (`revocable_gift`), the gift `hot` refusal, the catalogue variants, the
   birthday clause (D3); Δ's default stays 52,560.
Items 9-12 are P1, P2 step 8-9, P4 and TRACE (rewritten rows and the three new
rows quote their spec sentences; `trace-quote` and `trace-runs` PASS).

## 7. Deferred minors (decided here)

Applied in P3 or by the rows above: r1-M1 (32 rewritten, not 29); r1-M2 (add
"their gift-only sub-cases are deleted" to `w14s2_plan_root_hot` and
`w14s2_plan_invalid`); r1-M3 (TRACE `w14s2_plan_regrow`: "heir holds B");
r1-M4 (template `wsh(and_v(v:pk(@0),after(1260000)))`; "path classification" in the
`w14s2_fixed_seatless_creator_runs` row); r1-N1 (create.rs cite L114-134); r2-M1
(spec §14 *Renamed*, after "the build moves its body to the fixture named above":
add "(for the epoch-0 and epoch-1 entries, `--role bob=heir:H`, as FOLLOWUPS
`gift-excision-runs-owed` items (1) and (3) say)", FOLLOWUPS
`gift-excision-r2-m1`'s own fix text); r2-M2 (the wrapper cite, step 4 above); r3-M1 (build impact text
"maps `HeirSpendsToday` to §5c's heir spends-today text only (formerly G12's heir
form)"). No change: r1-N2. Not applied (style only): r1-N3, r2-N1, r3-N1.
r3-M2 (`gate-w14s2-plan-spec.sh` line 13 fails on master) is pre-existing and
sits in the gate's "not covered" line.

## 8. Coverage map

Every §14 item, every Tests-that-change group, every Build impact item 1-12 and
every E63 item 1-8 is a line of `design/PLAN_gift_excision-coverage.tsv`
(source, verbatim quote, section, kind, covering rows or checks). The gate's
`coverage` check verifies each quote against its source, each row name against
TRACE, a test or this plan, each `check:` name against the gate, and the kind
counts 18 delete, 5 control, 13 red, 19 fixture, 3 new. Summary:
- items 1, 2: `w14s2_role_unknown_text`, `w14s2_role_no_role_refusal`,
  `w14s2_role_parse_codec`, `w14s2_preset_menu`, `w23_role_value_refused`,
  `w23_preset_value_refused`;
- item 3: `w14s2_wloud_order`, `w14s2_heir_card_executor_target`,
  `w14s2_closing_checklist_new_roles`;
- item 4: `w14s2_wloud_refused`, `w14s2_help_lines`,
  `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w23_help_text_clean`;
- item 5: `w14s2_fixed_epoch1_destination_runs`, the `residue-src` check;
- item 6: `w14s2_plan_catalogue`, `w14s2_plan_timing`, the deleted
  `w14s2_plan_gift_never`;
- item 7: spec-only (void text), no build row; item 8: `wire-untouched` and
  `w14s2_delta_default`;
- Build impact 11: P4, `manual-lint`, `manual-residue` and `manual-heading`; Build impact 12: `trace-quote`,
  `trace-runs`, `red-green`.

## 9. Rulings and errata carried by the build PR

No decision is open. Q1 and Q2 are architect gift-excision-3; no prior
ruling changes. E65 is the reviewer's erratum (r1 I-11).

Q1, the manual heading: see P4.

Q2, Build impact 8's gate. No mode of `scripts/gate-w14s2-plan.sh` can pass
after the W-14 stage 2 build (`implementation` audits a receipt that pins every
`crates/` file's hash; `plan` requires `crates/` unchanged since 5b9a17bb;
`baseline` requires 19 failing plan tests), so the gate runs the script's live
checks as its `w14s2-plan-live` step, in `implementation` mode after the `test`
step, Rust 1.85, `$L` the gate's log directory:
1. `inventory.py --require-legs` prints paragraphs 104, plan_legs 7,
   preserved_tests 110, schema 44, tests 22.
2. `test_inventory.py` and 3. `test_evidence.py` end with OK.
4. `check.py --self-test` prints build_items 4, catalogue 6,
   deliberate_static_failures 7, rows 17 (identical on master).
5. The full `nextest list` json, then `inventory.py --preserved-nextest-json`
   prints preserved_compiled 110.
6. With the filter from `inventory.py --phase implementation --filter`: list,
   then `--require-legs --nextest-json` prints compiled_tests 22; run, then
   `--require-legs --run-log --exit-code` prints executed_tests 22.
7. `inventory.py --preserved-run-log $L/test.log --preserved-exit-code 0`
   prints preserved_passed 110.
8. `signature.sh runtime` (`GATE_CLIENT_LOG_DIR` under `$L`) prints PASS:
   runtime external clients, 44 schema items, 1 positive, 5 intended compile
   failures; no analyzer invoked.
Each exits 0 after the build. On master steps 1-7 print the same values with
127 for 110, and step 8 exits 101 with 4 errors, all gift residue the build
removes, so `red` mode may list step 8 as an expected FAIL. The step does not
cover the archived receipt's proof and mutation evidence (historical; no later
PR can re-earn it).

Texts the build PR carries (P3), all architect gift-excision-3:
- Spec §14 Build impact 8: replace "`scripts/gate-w14s2-plan.sh` passes after
  item 10's inventory edit." with "after item 10's inventory edit the live checks
  of `scripts/gate-w14s2-plan.sh` pass, run as the gift-excision plan gate's
  `w14s2-plan-live` step: `inventory.py --require-legs`, `test_inventory.py`,
  `test_evidence.py`, `check.py --self-test`, the preserved tests compiled and
  passing (110), the 22 plan-analysis tests compiled and passing, and
  `scripts/w14s2-plan/signature.sh runtime`; the script itself is not run, as
  none of its modes can pass after the W-14 stage 2 build (E64)."
- Errata, a new entry after E63: "## E64 (erratum): gift excision, Build impact
  8's gate. §14 Build impact 8 required `scripts/gate-w14s2-plan.sh` to pass;
  none of its modes can after the W-14 stage 2 build: `implementation` audits a
  receipt that pins every `crates/` file's hash (`runtime inputs changed since
  evidence` at 4fdd5bd6), `plan` requires `crates/` unchanged since 5b9a17bb and
  the plan tests absent, `baseline` requires 19 failing plan tests. The build
  runs the script's live checks instead (Build impact 8's text). Justification:
  a gate no build can pass is not a gate; architect gift-excision-3."
- FOLLOWUPS `gift-excision-build-impact` (8): replace "`scripts/gate-w14s2-plan.sh`
  passes after item (10)'s inventory edit (r3 I-1)" with "after item (10)'s
  inventory edit (r3 I-1) the gift-excision plan gate's `w14s2-plan-live` step
  passes: the live checks of `scripts/gate-w14s2-plan.sh` (inventory and its
  self-tests, `check.py --self-test`, 110 preserved and 22 plan-analysis tests
  compiled and passing, `signature.sh runtime`), not the script itself (E64;
  architect gift-excision-3)".
- Errata, a new entry after E64 (E63 is the last erratum in the spec at
  4fdd5bd6, E64 is the architect's above, so E65 is the next free number), carried
  by the build PR exactly as E64 is: "## E65 (erratum): gift excision, Build
  impact 12's RED rows. §14 Build impact 12 calls every row this PR rewrote or
  renamed the build's RED row. The 3 renamed rows assert addresses through
  `Fixture::new`, not any gift text, so with their new fixtures they pass on the
  old code and cannot be RED. Of the 32 rows this PR rewrote, 13 fail on the old code and are the build's RED rows, with the 3 new rows `w23_*`; the other 19 keep every assertion but a gift text and pass on the old code, as do the 3 renamed rows, so those 22 are GREEN controls whose count is quoted in the GREEN commit." The plan runs the 19 `fixture` rows and the 3 renamed rows as GREEN controls citing E65. Same class as the rewritten rows that pass
  on the old code (I-7).

## 10. Observations (Minor, no STOP)

O1: spec item 3's sentence gives the `gift` parse text to
`w14s2_role_parse_codec`, but that row's TRACE text uses `carol=boss:I`; the plan
adds the `gift` leg (section 3). O2: two TRACE rows changed in PR 138
(`w14s2_executor_hot_child_note`, `w14s2_fixed_address_refusal`) are outside
the spec's 29, so they are controls. O3: the three `w23_*` row names are the
plan's choice. O4: `m13a_create_vec_presets_six` changes by fixture only.

## 11. What the gate does not cover

Assertion, advice and fixture correctness; failure causes (a RED row may fail
for another reason); mutants (the mutation gate is separate); the open mode's no-`--keys` form (kits.rs L3288-3296 at fb3fbfcc; no identifier to grep: whole-diff review); the toolkit's full
CI and the manual PR's prose or PDF; the archived receipt's proof and mutation
evidence; `gate-w14s2-plan-spec.sh` (r3-M2); Windows and macOS CI; independent review.
