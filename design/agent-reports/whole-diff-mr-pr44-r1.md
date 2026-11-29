# Whole-diff review r1: spec PR 44 build (`1117b87..HEAD`, `claude/project-thread-o0042a`) + toolkit `51bafa3`

Reviewer: independent adversarial execution review (opus). Scope: `crates/mr-codec`, `crates/mr-cli`, `design/TRACE_mr_v0_1.md` ("Spec PR 44 build log" and the counts table), and the toolkit manual `docs/manual/src/40-cli-reference/45-mr.md` (`51bafa3^..51bafa3`). Judged against `design/SPEC_refugium_mr1.md` §4 status entry "Four build readings: …" (L4167-4310, Build impact (2) and (4)), §2 (L4812-4845), §5a (L6886-6930), §7 `--keys` paragraph (L11490-11580), §7 SAME_ARGUMENTS (L11665), §7 `--heir-file` privacy (L14966-14975), §7 `export` (L15100-15275).

## What was checked, and how

- **Build and tests.** `cargo test --locked --workspace --no-fail-fast` with the given env: 132 test binaries ran. The only failures are the 20 known pre-existing `jf5_*` rows in `mr-cli --test jf5_items`. All 39 `pr44_*` rows and every changed row pass.
- **RED really failed.** I checked out `2699583` (the RED commit) in a scratch worktree and ran both `pr44_build` binaries. 37 of 39 rows fail. The 2 that pass are `pr44_policy_warning_no_path_ending` and `pr44_member_address_refuse_rowcheck_member`, and the TRACE marks both "passes at RED by design". The worktree has been removed.
- **TRACE.**
  - All 39 row names match exactly one `fn` in `crates/` and none is duplicated in TRACE.
  - Per-phase and per-kind deltas from the build log: M3 A+1; M9 W+3, O+1, A+2; M10a P+4, W+1; M11 P+2, W+1; M12 P+1, W+3, O+16; M13a P+3, W+1. These match the table edits.
  - Every phase row's D…A columns sum to its Rows. The columns sum to the Total: 99+469+101+472+202+205+402 = **1,950**.
  - Each cited spec line (L6920, L4269, L15182, L11551, L4830, L4844, …) holds the quoted text.
- **Printed texts.** Each new literal was grepped against the spec, and each matches word for word:
  - the skip line, full and short;
  - the four target heads and the three `<reason>` phrases;
  - the `"card <c>: no member the `--next` targets name is emitted: …"` line and its four causes;
  - "nothing to scan: …";
  - the empty-scan cause line;
  - the privacy variant;
  - the three §4 endings;
  - `Error::RowScriptSize`;
  - the `<flag>` key texts and both `--keys-file` line forms;
  - the SAME_ARGUMENTS help sentence.
- **Funds safety (Build impact (2)).** Members the row check refuses are left out of `count_members` (`crates/mr-cli/src/export.rs:1775-1780`) and `member_descs` (`:2500-2522`). `member_descs` is the only source of member descriptors for the main, probe, import, address-index (`history_calls(&descs…)`), heir-file (`list_descs`) and spend outputs. A skipped target prints its descriptors only through `target_lines` and is never pushed to `descs`. `pr44_export_rowcheck_members_in_no_call` asserts this for the main/probe JSON objects and for `--history`.
- **Size-error detection.** The vendored rust-miniscript is `vendor/miniscript` at rev `ff4732e`. `ScriptContextError` is `#[derive(Clone, PartialEq, Eq, Debug)]` (`vendor/miniscript/src/miniscript/context.rs:21`). It is reached only through `pub(crate) mod context` (`miniscript/mod.rs:29`), so the type cannot be named outside the crate. `MaxWitnessScriptSizeExceeded { max, got }` (`context.rs:47`) is raised at parse time by `check_global_validity` (`miniscript/mod.rs:336, 579, 1072`). That covers both the 10,000-byte consensus limit (`context.rs:508`) and the 3,600-byte policy limit (`context.rs:539`). The derived Debug starts with the variant name, so `format!("{e:?}").starts_with("MaxWitnessScriptSizeExceeded")` is correct for this vendored version. A future bump that renamed or re-wrapped the variant would be caught by `pr44_size_is_its_own_cause`, which asserts `size_error.is_some()` on a real 3,601+-byte member.
- **Probe of an edge case.** I wrote a temporary test (since deleted) on INSANE with the row `keep off shift:-1` and ran `--epochs 30440..30440` and `--epochs 5..5`. Each run printed the skip line on stdout and stderr, gave no slot-1 descriptor, printed the footer cause line and exited 0.
- **Secrets.** No new text echoes key, seed or passphrase input. `KeyFlag` holds no data. Every refusal names only the flag and the position. Causes come from rust-miniscript run over synthetic keys (`K0…`). The render-error fallback line quotes only public descriptor or md-codec text.
- **CRLF.** The one file-reading test (`pr44_export_heir_file_short_skip_line`, `crates/mr-cli/tests/pr44_build.rs:198-200`) applies `.replace("\r\n", "\n")`. The stdout line helpers do too (`out_lines`).
- **Manual lockstep.** Every changed text and flag is mirrored:
  - `--next` help (L2172);
  - the SAME_ARGUMENTS definition (L2197);
  - the privacy variant (L2226-2229);
  - the cause-naming paragraph (L2284-2295);
  - the "Members the row check refuses" paragraph (L2297-2343);
  - the `<flag>` key texts and file-line forms (L60, L61, L64).
  No stale "derives every other member and names this one" text remains for row-check rows. Both copies (L2303) belong to the no-path row, as built.

The verdicts on the 9 build readings follow under the findings.

## Critical

None.

## Important

None.

## Minor

**M-1.** `crates/mr-cli/src/export.rs:1268-1322`: a range run whose valid members are all skipped by the row check is named "no member is valid in epochs <lo> … <hi>".
- **Spec.** §7 `export` L15101-15103 gives "card <c>: no member is valid in epochs <lo> … <hi>" only for "a card whose range … hold[s] no valid member". The cause-naming form (L15133-15140) covers `--next` targets only, so the spec has no wording for a range run.
- **Failure scenario.**
  - The run is not narrowed and `--epochs a..b` lies past slot 0's E_0 but inside an rc slot's E_s. That needs a template whose larger lock leaves its range before the set's last existing epoch, plus a row the row check refuses that removes that lock. It is contrived and I did not reproduce it (in my probe the epoch-existence cap made E_1 = E_0).
  - `members == 0` and `card_emitted == 0`, and `skipped_kind` is false because `narrowed` is false.
  - The card is then named "no member is valid in epochs a … b", and an empty run is refused "nothing to export: no descriptor … derives from the keys and seeds given (each card's cause is named above)", exit 1. Every one of those members is in fact valid, and the keys and seeds are fine.
  - Funds stay safe because the skip line ("keep this card: its skipped members may hold funds") still prints, but the named cause is false.
- **Suggested fix.** Take this to the spec thread as a reading. For example, name such a card "card <c>: every member in epochs <lo> … <hi> is skipped (above)", or extend the cause-naming rule to range runs by keying `skipped_kind` on `rc_epochs` being non-empty instead of on `narrowed`.

**M-2.** `crates/mr-cli/tests/pr44_build.rs`: two cases in the Build impact's test list have no CLI test.
- **Spec.** Build impact (2) L4297-4301 asks for tests of "a `--next` target's descriptor lines, no-descriptor and missing-seat heads …, the targets-only run's exit 0, a targets-plus-account run's calls".
- **Gap 1, the account case.** `pr44_export_target_descriptor_lines` covers a target plus a *member* target. No test pairs a skipped target with a bundle or discovery *account* (`--next 0:held:84:0` or `--next 0:A/24/0:86:0`). The early-return guard at `export.rs:1432` depends on `descs` already holding the accounts (they are added at `:1332-1348`), and nothing pins that.
- **Gap 2, the per-seating head.** The "seat @<i> missing" head, printed while the target is emitted under another seating (`TargetHead::Missing`, `export.rs:1204-1214`), is only text-tested in the library (`pr44_target_head_texts`). The CLI's "only while emitted" gating is untested.
- **Failure scenario.** A later refactor moves the account derivation below the early return. A run with a skipped target plus an account target then prints "nothing to scan" and exits 0 without scanning the account, and every test stays green.
- **Suggested fix.** Add (a) a skipped target plus an entry target, asserting the entry's call prints and "nothing to scan" does not. Add (b) a `--try-seatings` run with one seat unfilled in some seatings, asserting one "seat @i missing" head per such seating beside the receive and change lines of the filled seating.

**M-3.** `crates/mr-codec/src/eval.rs:1580-1595` (`is_size_error`): the size error is told apart by its Debug variant name. That is correct for the vendored `ff4732e` (see above), but it is a silent coupling: on a bump that renames the variant or nests it (for example inside a parse-error wrapper), the size case falls back to `type_error` and is named "not well-typed", which the spec forbids (§5a L6919-6922). Only `pr44_size_is_its_own_cause` guards it.
- **Failure scenario.** `ci/repro/vendor-freshness.sh` bumps miniscript. If that row were ever skipped or filtered, the regression would ship.
- **Suggested fix.**
  - Add a doc line on `is_size_error` naming `pr44_size_is_its_own_cause` as its guard, and add a vendor-bump checklist note.
  - Alternatively, check the size directly in `member_analysis`: compile the miniscript under a context-free parse, or compare the Display text "The Miniscript corresponding Script cannot be larger than" together with the `wsh` context. The Display string is equally version-bound, so the guard test stays essential.

## Nit

**N-1.** `crates/mr-codec/src/describe.rs:219-231` (`row_check_mark`): `Error::RowScriptSize` now reaches the `other => OpMark::RowCheck(other.to_string())` arm. A `units`/`decode` op mark for the size case would read "slot <s>, epoch <e>: its P2WSH script is over 3,600 bytes, which is not standard". Every other arm gives a mark without the "slot, epoch" head, as `RowCreatesMix`'s fixed phrase shows. Before this change the mark read "not well-typed: …", so this is a behaviour change the Build impact did not list. It is barely reachable (reading 2). Fix: add an arm `Error::RowScriptSize { .. } => OpMark::RowCheck("its P2WSH script would be over 3,600 bytes, which is not standard".into())`.

**N-2.** `crates/mr-cli/src/export.rs:1432-1438`: in the targets-only early return, `seat_notes` lines are always copied to stderr (`r.warn`). The normal path (`:1525-1531`) and the refusal path (`:1445-1453`) copy them only when `remedy_copy_on_stderr(stdout_is_terminal())`. On a terminal the missing-seat remedy then prints twice. Fix: gate the copy as the other two paths do.

**N-3.** `crates/mr-cli/src/export.rs:948-952` with `crates/mr-cli/src/common.rs:325-329`: `Report::warn` drops repeated texts. Two cards in one run with the same template and the same refused row (two sets on one policy) therefore print §4's warning once, and the line names no card. The skip lines carry `<d8>` and stay distinct. Fix: prefix the warning with "card <n>: " when `runs.len() > 1`, or use `warn_each`.

**N-4.** `crates/mr-cli/src/export.rs:2141-2147` (`seatings`): `emitted` (`members + writable`) now opens the K! path, but `scan()` still uses `members`. A targets-only run over the bound is refused "…; the scan would take <0 s> per window", and its seatings line reads "0 descriptors" (reading 7). Defensible, but the over-bound time text is meaningless there. Fix: omit the time clause when `members == 0`.

**N-5.** `crates/mr-cli/src/export.rs:1308-1313`: the per-target cause list is built from `pairs` without dedup, while `skipped_targets` (`:1048-1054`) dedups. A target given twice (`--next 0:1/1 --next 0:1/1`) is listed twice in "(1, 1) …; (1, 1) …". Fix: dedup the `(e, s)` pairs before mapping.

**N-6.** `design/TRACE_mr_v0_1.md:648`: row `m11_cli_rowcheck_fail_skip_named` keeps its rule text "recovery derives others and names skipped member", which the test it names no longer asserts. The build log's "Changed rows" paragraph records the change, but the row itself is stale. Fix: reword the rule to "recovery skips the row's members that fail the row check, derives the rest, and names the row (§4's warning)".

## The 9 build readings, judged

1. **`export` prints §4's warning.** Agree. §4 L5950 lists `export` among the recovery verbs, and the empty-scan line cites "§4's 'owner policy' warning above", which would be dangling otherwise.
2. **The size threshold above epoch 0 cannot be reached.** Agree with the argument: the op count does not depend on lock values, and more than 3,600 bytes with at most 32 keys and no hash fragments means more than 201 ops. The search is built and unit-tested as the Build impact asks. Because the size error is detected at parse time, before sanity, a member over 3,600 bytes is named by its size, as the spec wants.
3. **The singular "seat @1 missing" in the no-seating head.** Agree. It follows the per-seating head's singular form (L15187-15188).
4. **An epoch-0-invalid slot keeps the old ending.** Agree. That is neither the row check's ending nor the duplicate rule's. It is a spec gap worth one line in the spec thread.
5. **`RowScriptSize` has no "the member is not valid miniscript policy:" prefix.** Agree. The spec quotes the size text bare (L6919-6921, L15167-15169).
6. **A key-path-only unspendable `tr()` at some epochs is not the row check's.** Agree. It keeps the existing handling: `render_member` refuses `UnspendableKeyPathOnly` and names it.
7. **Target lines print after the descriptor list; the seatings line counts scanned members only.** Agree with the placement (L15115-15117). The count is defensible; see N-4.
8. **The merged-records hint keeps `--keys` for a `--keys-file` line.** Agree. §7 L11497-11510 applies the hint "in `--keys`, `--keys-file` and `--sibling-keys` alike", and `<flag>` is `--keys` for a file line. Only the warning and the stripped refusal take the file form (L4829-4831, L4841-4845).
9. **Undecided seats with no `--try-seatings` are named in the no-seating head.** Agree. "naming every seat some seating lacks" covers it, and the card already prints its undecided line.

Verdict: 0 C / 0 I / 3 M / 6 N: GREEN
