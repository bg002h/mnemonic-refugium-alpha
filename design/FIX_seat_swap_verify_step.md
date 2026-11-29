# FIX: every `create` and `upgrade` run prints the card check (seat-swap exposure, errata E101)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Track: small-fix (one FIX document; coordinator
`briefs/fix-doc-seat-swap-exposure.md`, `briefs/author-brief-template.md`). Base: mr `origin/master`
3c13a0ff50544407d0a9fd61a3639d4b775120d6 (Rust 1.85.0). Toolkit manual: `origin/master` 2ed2f08d61600837889f09de8c6342ca9ffcc42d.
Line numbers are as they stand there. Texts are matched ignoring line breaks and runs of white space.

Unit: coordinator `reports/security-sweep/grade/routing.md` row `seat-swap-exposure` (I); grade report
`agent-reports/grade-security-sweep-mr-2.md` rows `mr1-seatbind-accepted-exposure` and
`b017-swapped-card-accepted-exposure`. Ruling (binding, Brian 2026-11-23, product point P6, coordinator
`status/sweep-product-rulings.md` line 3): option (b), "print the `mr verify --digest` step on every first `create`
and re-mint, not only in the move text". It contradicts no spec sentence but adds a printed item, so it gets a spec
delta and an erratum (E101, the next free number: `design/SPEC_ERRATA_mr_v0_1.md` ends at E100; the open mr PRs #190,
#203 and #225 add none).

New printed text, one closing-checklist item in two forms (section 3). No new flag, verb, refusal, exit code or type.

## 0. What changes for the holder

Every `mr create` run (plain, `--sibling`, `--addendum-to`, `--supersedes`, `--root`, from a hot record) and every
`mr upgrade` run that mints a card prints one more closing-checklist item, on stdout, as the item just before the
existing "record the set id <id> and the card digest <d> in every kit …" item. Outside `--root` it reads (signet,
the F1 card of section 6):

> `` `mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before engraving: if this run re-mints a lost card, check it with `mr verify MR1_CARD --network signet --digest KIT_DIGEST`, KIT_DIGEST the card digest your kit notes give, never 3a137b0da8c64994, the one this run prints, and if that check fails, engrave nothing, record nothing and correct the input that differs; otherwise, read the role table this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them ``

A `--root` run (never a re-mint, §7 re-mint lines, `error::REMINT_NO_ROOT`) prints the role-table half only (section
3). Exit codes, every other line and the card are unchanged.

Why both halves on every run: `mr` cannot tell a first run from a re-mint (a re-mint is a `create` or `upgrade` with
the first run's inputs; no flag marks it), so "every first `create` and every re-mint" is every run.

## 1. The exposure, and what master prints (measured at 3c13a0ff5, signet, debug build)

Spec §4 *Bindings*, "Accepted exposure" (`design/SPEC_refugium_mr1.md` L13213-13221): `mr` cannot tell which seat a
holder belongs at; a wrong plan or seat map, or a `--role` swap, passes every automatic check; the checks are step 5
of "If a seat's key is in doubt", the role table read against the plan in a first `create`, and in a re-mint `mr
verify --digest` with the kit notes' digest.

Measured, by shell, F1 (section 6) minted twice, the second with `--seat-map D,B`:

- both exit 0; same set id `9f349e1a60008f00`; card digests `3a137b0da8c64994` (B,D) and `58889210415a26ac` (D,B).
- `mr verify <D,B card> --network signet --digest 3a137b0da8c64994` exits 1: "mr: the card digest is 58889210415a26ac,
  not 3a137b0da8c64994: this is not that engraving". With the B,D card it exits 0, "card digest: matches",
  "verify: passed".
- a `--role` swap (`wsh(multi(2,@0,@1))`, `alice=creator:B` and `bob=cosigner:D`, then `alice=creator:D` and
  `bob=cosigner:B`) gives the same card both times (digest `c9d4dd16782ea2fb`): the role is not on the card, so the
  digest check never sees a role swap; only the role table's "who holds each key" rows do.

What master prints today, per path (all through one code path, `crates/mr-codec/src/app/create.rs` `run`/`run_upgrade`
-> the report's closing checklist, L5036-5137, built from `guard::Unengraved::lines_on_chain`, `crates/mr-codec/src/guard.rs`
L3200-3380):

| Path | Card check today |
|---|---|
| first `create` (any mode but `--root`) | none. The closing checklist's record item (guard.rs L3324-3340) says "check each kit's card with `mr verify MR1_CARD --network <net> --digest <this run's digest>`", which proves an engraving is this run's card, not that the seats are right |
| re-mint (`create` or `upgrade` from the re-mint note) | the same record item, naming the re-mint's own digest: on the D,B re-mint above it reads "record the set id 9f349e1a60008f00 and the card digest 58889210415a26ac in every kit … check each kit's card with `mr verify MR1_CARD --network signet --digest 58889210415a26ac` before the first deposit", the digest the spec says never to use. The right check is only in the first run's kit notes ("to re-mint this card if it is lost (… check the re-minted card with `mr verify MR1_CARD --network <net> --digest <d>` before you use it: <d> is this kit's digest, never the one the re-mint itself prints) …", kits.rs) and the re-mint sheet's first line (`error::REMINT_FIRST_OTHER`) |
| `create --root` | none |
| `upgrade` | as first `create` |
| a move (`--sibling` sharing paths) | the order-of-a-move lines (sibling.rs L1293-1297, L1431) name `verify --digest` for the kits, after the engraving |
| a two-reading lead or a tie refusal | "whichever reading you follow, check the card it mints: …" (platelead.rs), only on those runs |

The grade report's "digest step only in the move text and the re-mint note" leaves out the record item; that item
names the run's own digest, so it is no seat check.

## 2. Decisions (all by this FIX under the ruling; no STOP left open)

| # | Point | Decided | Why |
|---|---|---|---|
| D1 | Which runs | every `create` and every `upgrade` that reaches its closing checklist | `mr` cannot tell a first run from a re-mint; both verbs mint through `create.rs` |
| D2 | Where | stdout, closing checklist, one "  - " item, just before the "record the set id" item | the check comes before recording the digest in every kit; that item is printed on every run (guard.rs L3324), so the position always exists |
| D3 | Built where | `guard::unengraved_lines_chain` (§6 *Unengraved sets*' lines), so the library's `unengraved_lines` and `api::TypedOutcome::closing_checklist` carry it | the spec lists it among §6's lines (S2) |
| D4 | Text | section 3, two forms | the spec's own words ("`mr` cannot tell which seat a holder belongs at", "never the one the re-mint prints", "the role table read against the creator's own plan") |
| D5 | `--root` | the role-table half only | a root run is never a re-mint (`REMINT_NO_ROOT`); naming the re-mint check there would point at a run that cannot happen |
| D6 | The digest in the item | the run's own digest, after "never": the holder compares and sees which value not to use | spec: "never the one the re-mint prints" |
| D7 | The command's placeholders | MR1_CARD (the run's network named, as every printed `mr verify`), KIT_DIGEST (new) | spec §7 "Input and output": printed placeholders in capitals; KIT_DIGEST names where the value comes from |
| D8 | `--role` swaps | named as minting kits, not a card; no digest check for it | measured (section 1): the role is not on the card |
| D9 | The record item | unchanged | the ruling adds a step; it changes no existing text |
| D10 | mr-gui | no rw change in this FIX; the row appears when rw's mr-codec pin moves (section 10) | rw reads mr's closing checklist verbatim |

## 3. The exact texts (one line each, `<net>` the run's network as `mr` prints it, `<digest>` the run's card digest)

Head (both forms): "`mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a
`--role` that swaps two letters mints kits, that pass every other check. So, before engraving"

Plan clause (both forms): "read the role table this run prints against your own plan: each seat's letter, and each
holder's seeds, as you planned them"

- **N (every run but `--root`)**: "<head>: if this run re-mints a lost card, check it with `mr verify MR1_CARD
  --network <net> --digest KIT_DIGEST`, KIT_DIGEST the card digest your kit notes give, never <digest>, the one this
  run prints, and if that check fails, engrave nothing, record nothing and correct the input that differs; otherwise,
  <plan clause>"
- **R (`--root`)**: "<head>, <plan clause>"

Printed as "  - " + the text, like every closing-checklist item. On a template typed out of order the line passes
through `nb.line` like every item (it holds no `@`, so it is unchanged).

The command as printed, run (F1, section 6; MR1_CARD the card's one string, KIT_DIGEST the first run's digest):

    $ mr verify mr1q2qyyter2scsqzyl40veqyppqqxpxpgnxjakqqn88sqhsjxce4v2jhr3wlck20sycrq7da25 --network signet --digest 3a137b0da8c64994
    set id: 9f349e1a60008f00
    card digest: 3a137b0da8c64994
    … (4 lines)
    card digest: matches
    verify: passed                                   (exit 0)
    $ mr verify mr1q2qyyter2scsqzv040veqyppqqxpxpgnxjakqqn88sqhsjxce4v2jhr3wlc3kzvxjhysdgmh --network signet --digest 3a137b0da8c64994
    …
    mr: the card digest is 58889210415a26ac, not 3a137b0da8c64994: this is not that engraving   (exit 1)

## 4. Spec delta (`design/SPEC_refugium_mr1.md`, `design/SPEC_ERRATA_mr_v0_1.md`)

- **S1, §4 *Bindings*, "Accepted exposure" (L13218-13221).** Old: "and in a re-mint `mr verify --digest` with the digest
  the kit notes give (§7 kit notes). `member". New: "and in a re-mint `mr verify --digest` with the digest the kit
  notes give (§7 kit notes); a `--role` that swaps two letters changes the kits, not the card, so the digest never
  shows it; and since `mr` cannot tell a first run from a re-mint, every `create` and `upgrade` run prints both checks
  as its closing checklist's card check (§6 *Unengraved sets*; owner ruling 2026-11-23, errata E101). `member".
- **S2, §6 *Unengraved sets* (L26556-26557).** Old: "§7a "Rehearse before mainnet"); record the set id and the **card
  digest**". New: "§7a "Rehearse before mainnet"); just before the record item, the **card check** (owner ruling
  2026-11-23, product point P6 option (b), errata E101: `mr` cannot tell a first run from a re-mint, so every run
  prints both checks of §4's accepted exposure): "`mr` cannot tell which seat a holder belongs at: a wrong plan or
  seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before
  engraving: if this run re-mints a lost card, check it with `mr verify MR1_CARD --network <net> --digest
  KIT_DIGEST`, KIT_DIGEST the card digest your kit notes give, never <digest>, the one this run prints, and if that
  check fails, engrave nothing, record nothing and correct the input that differs; otherwise, read the role table
  this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them", <digest>
  the run's own card digest; a `--root` run, which is never a re-mint (§7 re-mint lines), prints "`mr` cannot tell
  which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints
  kits, that pass every other check. So, before engraving, read the role table this run prints against your own plan:
  each seat's letter, and each holder's seeds, as you planned them"; record the set id and the **card digest**".
  (§7 "The closing checklist" L29701-29703 already orders §6's lines first; no change there.)
- **S3, errata: new entry after E100** (a blank line, the heading, a blank line, the body as one paragraph wrapped as
  the file wraps). Heading: "## E101 (erratum): every `create` and `upgrade` run prints the card check (owner ruling
  2026-11-23)". Body: "§4 *Bindings* (Accepted exposure), §6 *Unengraved sets*. A wrong plan or seat map mints a card
  that passes every automatic check, with the set id of the right one (security sweep mr-2,
  `mr1-seatbind-accepted-exposure`, `b017-swapped-card-accepted-exposure`; FIX run 2026-11-23, signet, master
  3c13a0ff5: seat map B,D and D,B, the same records, set id 9f349e1a60008f00 both times, digests 3a137b0da8c64994 and
  58889210415a26ac). The checks were printed only in the kit notes' re-mint note, the re-mint sheet and the move and
  two-reading texts; a re-mint's own closing checklist named its own digest. Owner ruling 2026-11-23 (product point
  P6, option (b)): print the `mr verify --digest` step on every first `create` and every re-mint. Since `mr` cannot
  tell the two apart, every `create` and `upgrade` run prints the card check just before the record item: the re-mint
  check with the kit notes' digest, never the run's own, and the role table read against the creator's plan; a
  `--root` run, never a re-mint, prints the role-table half. A `--role` that swaps two letters changes the kits, not
  the card (measured: the same digest), so only the role table shows it. No exit code or other text changes."

The TRACE rows' quotes are checked by `trace-quote-check.py` after S1-S3; no existing row quotes the changed spans
(grep of TRACE for "record the set id", "Accepted exposure", "the checks are the procedure": none).

## 5. Code delta (for the build; no production code in this commit)

- **F1, `crates/mr-codec/src/guard.rs`.** Two `pub const`s, `CARD_CHECK_HEAD` and `CARD_CHECK_PLAN` (section 3's head
  and plan clause), and `pub fn card_check_line(network: crate::Network, digest: &str, root: bool) -> String`
  returning form R when `root`, else form N with `{CARD_PLACEHOLDER}` and `network`'s `Display` (`main`, `signet`,
  `testnet`, `regtest`), doc comment citing §6 *Unengraved sets* and E101.
- **F2, same file, `unengraved_lines_chain` (L3324).** Push `card_check_line(u.network, &u.digest, u.root)`
  immediately before the `out.push(format!("record the set id {id} …` statement. `create.rs` needs no change (it keeps
  every line `lines_on_chain` returns but the set id and the last).
- **F3, `CHANGELOG.md`, "Unreleased", a new first bullet:** "- Every `mr create` and `mr upgrade` run's closing
  checklist prints the card check before its record item: `mr` cannot tell which seat a holder belongs at, so a re-mint
  is checked with `mr verify MR1_CARD --digest KIT_DIGEST`, the kit notes' digest, never the run's own, and a first run
  by its role table against the plan; a `--root` run prints the role-table half (erratum E101)."

Prototype: F1 and F2 were applied in this worktree (not committed); section 7 is measured on it.

## 6. Rows (sidecar `design/FIX_seat_swap_verify_step_rows.rs`, copied byte for byte to `crates/mr-cli/tests/ssv_items.rs`, with `#[path = "ssv_items.rs"]` and `mod ssv_items;` appended to `tests/all.rs` after `sw1122c_items`)

Fixture F1: `create 'wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))' --preset none --delta-blocks 52560 --network
signet --seat-map B,D --keys @0=<B's record at @0> @1=<D's record at @1> --role alice=creator:B,D
--no-other-cards-on-these-paths --height 1000000 --time 1900000000` (fj1_common's public test seeds; `create_output`).

| Row | Fixture and decisive expected output | RED on master (as run) | Wrong build it catches |
|---|---|---|---|
| `ssv_card_check_first_create` | F1: form N with `signet` and F1's digest exactly once in the closing checklist, and the next item starts "  - record the set id "; the printed command run, KIT_DIGEST F1's digest: exit 0, "verify: passed" | FAIL at the count, `left: 0 right: 1` | no item; item after the record item; item missing its re-mint or plan half |
| `ssv_card_check_runs_on_remint` | runs the printed command (the card check's backticked `mr verify …` span, MR1_CARD and KIT_DIGEST filled): F1 again, kit digest F1's: exit 0, "card digest: matches", "verify: passed"; F1 with `--seat-map D,B`: same set id, other digest, its item names its own digest after "never", and the command with F1's digest exits 1, last stderr line "mr: the card digest is 58889210415a26ac, not 3a137b0da8c64994: this is not that engraving" | FAIL, "a card check in the closing checklist" (no item) | the run's own digest printed in place of KIT_DIGEST (the `KIT_DIGEST` assert), a command that does not run as printed |
| `ssv_card_check_root` | `root_fixtures::j1()` with `keys_from_children(Signet, "")`, `--root -`: form R exactly once, just before the record item; no "if this run re-mints a lost card" | FAIL at the count, `left: 0 right: 1` | form N on a root run; nothing on a root run |
| `ssv_card_check_upgrade` | `m13b_common::Up::new(OH)` on signet: form N with the minted card's digest once, just before the record item; the printed command run with that digest: exit 0, "verify: passed" | FAIL at the count, `left: 0 right: 1` | the item built in `create`'s branch only |

RED as run (sidecar in a scratch copy of master 3c13a0ff5, `cargo nextest run --locked -p mr-cli --no-fail-fast -E
'test(/^ssv_items::ssv_/)'`): "4 tests run: 0 passed, 4 failed"; panics at `ssv_items.rs:75:5` (`left: 0`, `right:
1`) for first_create, upgrade and root, and at `ssv_items.rs:97:10` "a card check in the closing checklist" for the
re-mint row. GREEN on the prototype (F1, F2): the same four, "PASS" each, inside the full run of section 7.

## 7. Tests that change (measured: full `cargo nextest run --locked --workspace --no-fail-fast` on the prototype)

Two full runs, each once to a file: (1) F2 placed in `create.rs` (an earlier prototype), nothing re-blessed: "5274
tests run: 5261 passed, 13 failed"; (2) F1-F2 as section 5 says, goldens and bases re-blessed, L210 narrowed: "5274
tests run: 5271 passed, 3 failed" (the three library and hash tests below); with those three changed, they and the
four rows pass ("7 tests run: 7 passed"). Final prototype full run (every change of this section and sections 5, 6 and 8 applied): "5274 tests run: 5274
passed, 35 skipped"; `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --check` exit 0; the prototype
diff is kept outside the repo, `/scratch/cache/ssv-prototype.diff`.

| File | Test(s) | Change |
|---|---|---|
| `tests/snapshots/m13a_fold_r5__{3of5_create,block_table_seeds,decaying_create,nums_create,oh_create,oh_tr_create,older12_create,role_vault,stress_create,word1_abandon}.txt` | `m13a_fold_r5_golden_create_unchanged`, `_block_table_not_masked`, `_older12_template_unchanged`, `_role_beside_phrase_word`, `_nums_template_unchanged`, `_word1_block_line_kept`, `_decaying_units_unchanged`, `_stress_template_unchanged` | re-bless: +1 line each (the card check) |
| `tests/snapshots/gs__create_height31_out.txt` | `gs_items::gs_create_height31_output_unchanged` | re-bless: +1 line |
| `tests/snapshots/pe__create_height8_out.txt` | `pe_items::pe_create_height_table_output_unchanged` | re-bless: +1 line |
| `tests/fj1_base/runs.json` | `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines` | re-bless: the item in 11 runs' stdout (form N, or R on a root run, by the rule below) |
| `tests/fj2_base/runs.json` | `fj2_guard::fj2_root_outputs_gain_only_j2_lines` | re-bless: form R in 9 runs' stdout |
| `crates/mr-cli/tests/fj3_kits.rs` | `fj3_kit_outputs_gain_only_j3_lines` | a new `g_unstage_e101` (drops each line starting "  - `mr` cannot tell which seat a holder belongs at: "), applied innermost (`g_unstage_e88(&g_unstage_e101(stripped))`, L620), and its doc comment adds "errata E101: the card check is taken out first" to the list of unstage steps; the base `fj3_base/kits.json` is unchanged |
| `crates/mr-cli/tests/m13b_fold_r4.rs` | `m13b_fold_r4_shared_genuine_copy_set_aside` | L210 `lacks(&o, "cannot tell")` -> `lacks(&o, "cannot tell whether these share keys")` |
| `crates/mr-codec/tests/m9_guard.rs` | `m9_guard_unengraved_text` | the expected vector gains form N (`testnet`, digest `0011223344556677`) just before the record line |
| `crates/mr-codec/tests/jf_items.rs` | `jf9_unengraved_verify_lines_name_card` | L622 `verify.len()` 4 -> 5 (the card check names `mr verify MR1_CARD --network signet --`, which the loop's asserts hold) |
| `crates/mr-cli/tests/all.rs` | `every_test_file_is_listed` | the `ssv_items` pair |

Rules: the goldens are re-blessed in their own commit after GREEN, and each may gain only card-check items (the gate
cannot see this; the reviewer checks `git diff` holds only `+` lines starting "  - `mr` cannot tell which seat", in
the runs.json files one string per changed run). The three snapshot families re-bless with their baseline variables
(`MR_R5_BASELINE_BIN`, `MR_GS_BASELINE_BIN`, `MR_PE_BASELINE_BIN` set to the built `mr`); `fj1_base` and `fj2_base`
`runs.json` are not re-captured (`FJ1_CAPTURE`/`FJ2_CAPTURE` would rewrite the J1/J2 base): the item is inserted
before each run's "  - record the set id " line, form R on a stdout that starts "root mode:", else form N with the
run's `--network` and its "card digest: " value (measured: 11 runs in fj1_base, 9 in fj2_base; both guard tests pass
after). `m13b_fold_r4_shared_genuine_copy_set_aside` (L210) narrows `lacks(&o, "cannot tell")` to `lacks(&o, "cannot
tell whether these share keys")`, the sibling text it guards (sibling.rs L1061); its refusal helper at L66 is on
exit-1 runs with no checklist and stays.

## 8. TRACE and the runs list

New section at the end of the FIX sections of `design/TRACE_mr_v0_1.md` (after "## FIX sec-mr-twokits-fp-spelling",
before "## Phase close notes"): heading "## FIX seat-swap-verify (errata E101)", the line "Spec §4 *Bindings*, §6
*Unengraved sets* (errata E101). Rows in `crates/mr-cli/tests/ssv_items.rs`.", and the usual header row, then:

| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §6 | L26557 | "`mr` cannot tell a first run from a re-mint, so every run prints both checks" | F1: form N with `signet` and the run's digest exactly once, the next item "  - record the set id …"; the printed command, KIT_DIGEST the run's digest, exits 0 with "verify: passed" | O | E101 | ssv_card_check_first_create | GREEN |
| §6 | L26557 | "if this run re-mints a lost card, check it with `mr verify MR1_CARD --network <net> --digest KIT_DIGEST`" | the printed command run: F1 re-minted, F1's digest: exit 0, "card digest: matches", "verify: passed"; F1 with `--seat-map D,B`, F1's digest: exit 1, last stderr "mr: the card digest is 58889210415a26ac, not 3a137b0da8c64994: this is not that engraving" | O | E101 | ssv_card_check_runs_on_remint | GREEN |
| §6 | L26557 | "a `--root` run, which is never a re-mint (§7 re-mint lines), prints" | J1 `--root` on signet: form R exactly once, before the record item; no "if this run re-mints a lost card" | O | E101 | ssv_card_check_root | GREEN |
| §4 | L13219 | "every `create` and `upgrade` run prints both checks as its closing checklist's card check" | `upgrade` of OH's md1 on signet: form N with the minted digest once, before the record item; the printed command, KIT_DIGEST that digest, exits 0 with "verify: passed" | O | E101 | ssv_card_check_upgrade | GREEN |

`scripts/trace-runs-rows.txt` gains three lines, in this order at its end: `["ssv_card_check_runs_on_remint",
"printed"]`, `["ssv_card_check_first_create", "printed"]`, `["ssv_card_check_upgrade", "printed"]`. Each test takes
the command from the printed item with `.split('`')` and runs it (`run_card_check`); measured on the prototype,
`trace-runs-check.py` exits 0, "0 new" misses, the three rows among those that run a printed command (the advisory
check flags the first-create and upgrade rows by their tests; the root row quotes no command and is not flagged). No
allowlist line is added.

## 9. Toolkit manual (`mnemonic-toolkit` `docs/manual/src/40-cli-reference/45-mr.md`, at 2ed2f08d6)

- **T1, `mr create`, L3017.** Old: "signer notes and, last, a closing checklist (the `mr verify` steps, the". New:
  "signer notes and, last, a closing checklist (the `mr verify` steps, among them, just before the record item, the
  card check: `` `mr` cannot tell which seat a holder belongs at: … So, before engraving: if this run re-mints a lost
  card, check it with `mr verify MR1_CARD --network testnet --digest KIT_DIGEST`, KIT_DIGEST the card digest your kit
  notes give, never …, the one this run prints, and if that check fails, engrave nothing, record nothing and correct
  the input that differs; otherwise, read the role table this run prints against your own plan: … ``, a `--root`
  run printing only its role-table half, since a root run is never a re-mint; the".
- No flag changes, so `cli-subcommands.list` is unchanged. Lockstep (repo CLAUDE.md): the toolkit PR merges first,
  then the build bumps `ci/toolkit-manual.rev` (now 7145d3a0) to toolkit master.

## 10. mr-gui (refugium-wallet) and the wording record

mr-gui shows the row with no change to `closing_rows`, but its plan half reads mr's role table, which mr-gui does not show today (step 5 starts at the first `kit ` line): rw shows mr's role-table lines (from the line starting "role table (" up to, not including, the line starting "from now on, in the stored numbering") verbatim under the row, and the closing sitting either runs the row's re-mint check (`mr verify MR1_CARD --network <net> --digest KIT_DIGEST`, KIT_DIGEST typed from the kit sheet) or the row says it runs on the offline computer. That is an rw change, filed below.

WORDING_REVIEW rows (proposed for `design/WORDING_REVIEW.md`, a new section at the end; direct-pushed after the build
merges; wording decided by this FIX under the mr-gui path speed ruling):

    ### FIX seat-swap-verify (errata E101; 2 wordings, SSV-W1 and SSV-W2; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-11-23)

    - **SSV-W1** (`mr create`/`mr upgrade` closing checklist, every run but `--root`, just before the record item; mr-gui create step 7 Part 2 row; spec §6 *Unengraved sets*, errata E101; Brian 2026-11-23 P6 option (b); wording decided by the FIX author; status: PROPOSED): > `mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before engraving: if this run re-mints a lost card, check it with `mr verify MR1_CARD --network <net> --digest KIT_DIGEST`, KIT_DIGEST the card digest your kit notes give, never <digest>, the one this run prints, and if that check fails, engrave nothing, record nothing and correct the input that differs; otherwise, read the role table this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them
    - **SSV-W2** (the same item in a `--root` run; same source and status): > `mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before engraving, read the role table this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them

## 11. Gate (committed: `scripts/seat-swap-verify-fix-gate.sh`)

Stages: `anchors` (at the base: S1, S2 and T1's OLD once, E101 free, no NEW text), `red` (the sidecar on a scratch
worktree at the base: 4 run, 4 fail, each at its expected point), `green` (the build's tree: sidecar identical, 4 run 4
pass, S1/S2 NEW once, S1 OLD gone, E101 once, the TRACE section and its four rows, `trace-quote-check.py`,
`trace-runs-check.py`), `self-test` (`green` on the unbuilt base must fail). Its header states what it does not cover:
the full suite, fmt, clippy, doc, vendor freshness and other CI jobs (the builder's phase close); the goldens' content
(section 7's rule); mr-gui and its pin; the toolkit manual's NEW text; anchors after later master commits.

Measured at 3c13a0ff5 (gate sha256 `509629cccb3d0031ea468ae4dc67c6ad0c0c6b88ec6011851a152a7ca38c021b`, sidecar sha256 `77b0fd4d8cc078e61dc4271bfb69240d2177c6b3d7e44aba98ed4033e588974e`):

    $ bash scripts/seat-swap-verify-fix-gate.sh
    anchors: PASS (S1, S2, T1 once; E101 free; no NEW text at 3c13a0ff50544407d0a9fd61a3639d4b775120d6)
    red: PASS (4 run, 4 fail at 3c13a0ff50544407d0a9fd61a3639d4b775120d6, each at its expected point)
    $ bash scripts/seat-swap-verify-fix-gate.sh self-test
    self-test: PASS (green fails on the unbuilt base: 12 failed checks)

The self-test is the gate shown going RED: `green` on the unbuilt base exits 1 with "green: FAIL" and twelve failed
checks (the rows file missing, nextest exit 4 with 0 rows run, S1/S2 NEW absent, S1 OLD present, E101 absent, the
TRACE section and its four rows absent). `green` on the prototype tree (section 7): "green: PASS (4 run, 4 pass; S1,
S2, E101, TRACE; quote and runs checks)".

The build then runs the repo's phase close (CLAUDE.md "Process gates") once, to a file.

## 12. Spec-sentence to row coverage

| Spec sentence (after the delta) | Row |
|---|---|
| S2, form N printed, just before the record item | ssv_card_check_first_create |
| S2, the re-mint command, with the kit notes' digest, never the run's own | ssv_card_check_runs_on_remint |
| S2, "if that check fails, engrave nothing, record nothing …" | covered by ssv_card_check_runs_on_remint (the failing leg's exit 1 and text); the advice itself is text, pinned by the first row |
| S2, form R on `--root` | ssv_card_check_root |
| S1, every `create` and `upgrade` run | ssv_card_check_first_create, ssv_card_check_upgrade; `--sibling`/chain runs share `unengraved_lines_chain` (no row: one code path, F2) |
| S1, a `--role` swap changes the kits, not the card | no row: a fact of the card format, measured in section 1 (same digest); no `mr` output asserts it |
| S3 (E101) | gate `green` |

## 13. FOLLOWUPS (not appended in the repo; for the coordinator after merge)

    - [rw-mrgui-card-check-row] status=open grade=I kind=funds owner=none filed=2026-11-23 src=mnemonic-refugium:design/FIX_seat_swap_verify_step.md repo=refugium-wallet :: mr-gui create step 7 Part 2 gains mr's card-check row (errata E101) once rw pins mr-codec at the seat-swap-verify build; mr-gui shows mr's role table (the lines from "role table (" up to the "from now on, in the stored numbering" line, verbatim) beside that row, since the row's first-create check reads it and step 5 shows only the lines from the first "kit " line on, and the closing sitting either runs the row's re-mint check (`mr verify MR1_CARD --network <net> --digest KIT_DIGEST`, KIT_DIGEST typed from the kit sheet) or says it runs on the offline computer; re-bless the closing-row tests that list rows.

## 14. Not in this FIX

The record item's text (D9); the kit notes' re-mint note and the re-mint sheet (they already name the check); a
check `mr` could run itself (none without the holders' seeds, P6 option (c)); mr-sitting (it reads only the card from
`api::create`'s stdout, `practice_gen.rs` L308-323); mr-gui code.
