# Whole-diff review r1: the spec PR 40 build and the spec PR 39 review's Minors/Nits fold

- Branch `pr39-build`, worktree `/home/claude/refugium-pr3435`.
- Diff: `git diff 393a69dc2 HEAD` (RED `b07289ed5`, GREEN `b914132cb`).
- Spec: `design/SPEC_refugium_mr1.md` at `14bed8c` (merged at `393a69dc2`). The spec change is
  `git diff 076b2efa4 393a69dc2 -- design/SPEC_refugium_mr1.md`.
- Folded review: `design/agent-reports/whole-diff-mr-pr39-r1.md`.
- Toolkit manual: `f9152f2` (`docs/manual/src/40-cli-reference/45-mr.md`).
- Reviewer: independent adversarial whole-diff reviewer. I only read code; the one exception is this
  report.

## Verdict: GREEN (0 Critical / 0 Important / 4 Minor / 6 Nit)

## What I checked, and how

- **Spec PR 40 (1), the bare-constant warning (L6635-6651).**
  - `describe::bare_constant_warnings` (`describe.rs:50-75`) emits one line per constant, in
    `tree::bare_constants`'s pre-order (`tree.rs:722-743`, a recursive pre-order).
  - The unit is the branch whose alternative holds the constant. A template's whole-script root
    unit counts only when the template has no branch. Every other case is "outside every branch",
    whether or not there is a `RootLocks` unit.
  - `<n>` is `u.index`, the same number `unit_lines` prints (`describe.rs:289/295`).
  - Both texts match spec L6638-6646 word for word. The CLI adds the "warning: " prefix (checked in
    `crates/mr-cli/tests/pr40_build.rs`).
  - `upgrade` goes through the same `run_numbered` (`create.rs:1343-1360`), so it warns as well.
    `wpkh`, `pkh`, `sh(wpkh)` and `tr(K)` never warn.
- **`Report::warn_each` / `map_warnings` regression check (`common.rs:313-344`).**
  - Before `map_warnings`, the list holds a repeated text only through `warn_each`, because `warn`
    de-duplicates.
  - The new loop pushes a repeat only when the *pre-map* text occurred earlier. Every other warning
    still goes through `warn`, which de-duplicates on the mapped text as before.
  - `map_warnings` has one caller (`create.rs:1365`) and `warn_each` has one (`create.rs:1491`).
  - Result: no change for other warnings.
- **Spec PR 40 (2), leaves-up lowering (L6470-6496).**
  - `lower.rs` code is unchanged; only its module doc changed.
  - `pr40_lower_vec_nested_and_v_composite` pins the spec's composite in both `wsh` and `tr`.
  - `pr39_vec_nested_checked_needs` and `pr39_vec_and_n_thresh_child` are relabelled as
    lowering-pass unit tests, as L6559-6572 asks.
  - No order-free lowering test exists, so there is nothing to narrow.
- **Spec PR 40 (3), the assertion text (L6500-6508).**
  - The `#[error]` string (`error.rs`) matches the spec text minus "mr: ". `main` adds that prefix,
    and `Failure::from` gives exit 1 (`pr40_written_form_error_cli_text`).
  - `Evaluator::member` re-stamps the epoch asked for (`eval.rs:735-743`).
  - `row_check` stamps its own epoch (`guard.rs:447-451`).
  - Recovery prints `note: <same>` from `guard::written_form_notes`:
    - `decode.rs:25`
    - `verify.rs:315`
    - `member.rs:121` (`--for-spend` only)
    - `export.rs:2097-2116` (stderr note, plus a stdout `skipped:` line)
  - The verb list matches spec L5513 (`decode`, `verify`, `export`, `member --for-spend`). No verb
    is missing and none is extra. `address` and plain `member` are hand-out verbs and exit 1.
- **M-1 (L6455-6461).**
  - `apply_row` lowers only when `checked_passes(&tree)` holds (`eval.rs:913-926, 1521-1524`).
  - I traced whether judging at typing values (every `after()` at its kind's minimum) can disagree
    with judging at the epoch's values:
    - Typing does not depend on values.
    - The kinds are preserved: the height minimum is 1 and the time minimum is 500,000,000, so
      rust-miniscript's heightlock/timelock combination check sees the same kinds.
    - `older()` values are fixed.
    - Key names are synthetic per placeholder.
  - The only value-dependent part of `sanity_check` is the P2WSH resource limit on script size.
    Push widths only grow with the value, so "fails at typing values" implies "fails at every
    epoch". The other direction is Minor m-4.
  - `pr39m_checked_fail_not_lowered` passes (more than 100 failing members, none lowered).
- **Export scans what create/address hand out.**
  - For a create-able card every member's checked form passes, and `export`'s `ev.member(e,s).script`
    is the written form, the same one `address` renders.
  - Only cross-release failing members differ, and they now keep their checked script. That is
    what M-1 asked for.
- **N-4: `member_valid` against `member()` (`eval.rs:780-800` against `720-778`).**
  - Slot out of range: false in both.
  - No axis and e ≥ 1: false in both.
  - Epoch does not exist: false in both.
  - Errored shape, including `WrittenFormInvalid`: false in both.
  - Otherwise both read `collect_after_locks(shape.written())` → `all(in_range)`.
  - After those refusals, `member()` fails only in `to_md1` / `render_plain`, and both refuse only
    a `LockOutOfRange`, which `valid` already excludes. The checked tree has the same locks
    (lowering moves an inserted lock within its site).
  - So the two agree in every case, including written-form failure. This is not a funds-safety
    divergence.
- **M-2.**
  - `policy_warnings` drops `WrittenFormInvalid` (`guard.rs:667-669`).
  - `duplicate_rows` skips errored slots (`guard.rs:468-471`), so the internal error cannot come
    back with the owner-policy suffix that way either.
  - `op_mark` → `op_mark_lowered` is equivalent to the old `Evaluator::new` path (`unit_walk` +
    strict build with `lower_member`).
- **Vector `m3_walk_vec_add_deadline_mixing.json`.**
  - The add-deadline-height member's checked form fails sanity ("Contains a combination of
    heightlock and timelock"), so its `script` is now the checked
    `…andor(pk(@0),tv:after(900000),pk(@1))…` and `checked_script` is gone.
  - The add-deadline-time member's checked form passes and is still lowered.
  - Both are correct per L6455-6461. The manifest has no digest to update.
- **TRACE.**
  - The 14 new rows each name exactly one `fn`, and each is `ok` in `logs/pr40-gate.txt`.
  - Each per-phase row's columns sum to its Rows, and the columns sum to the Total: 1,860; D 99,
    P 457, W 90, O 409, F 202, V 205, A 398.
  - The deltas match the kinds of the 14 rows.
  - All 52 quotes in the PR 40, PR 39 minors and PR 39 build logs start on their cited line at
    `14bed8c`; multi-line quotes were checked across the joined lines. So M-3 is folded.
- **After-gate edits.** See m-1. I re-ran on HEAD:
  - `cargo fmt --check`: exit 0.
  - `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
  - mr-codec `pr40_build` (9 ok), `pr39_cheapest_form` (27 ok) and `m3_walk` (12 ok, the corpus
    gates).
  - mr-cli `pr40_build` (4 ok) and `pr40_written_form_error_cli_text` (ok).
- **Secrets.**
  - The `WrittenFormInvalid` `reason` is rust-miniscript's message on `typing_text_valued` text,
    with synthetic `K<i>` keys, or a `RowCheck` display built the same way.
  - It carries no key material beyond placeholders and lock values, and it is not printed.
  - The vectors and tests use synthetic keys or public test seeds.
- **Manual `f9152f2`.**
  - Both warning texts and both assertion lines (`mr: …` / `note: …`) match the printed text
    character for character.
  - The recovery verb list matches.

## Critical

None.

## Important

None.

## Minor

**m-1. The committed `guard.rs` and `describe.rs` were edited after the gate. The clippy run quoted
in the commit was a cached no-op that saw neither edit.**
- Where: `crates/mr-codec/src/guard.rs` (mtime 08:17:20) and `crates/mr-codec/src/describe.rs`
  (08:17:35).
- `logs/pr40-gate.txt` was written at 08:16:42. `logs/pr40-clippy.txt` (08:17:04) is one line,
  "Finished … in 0.20s", so nothing was rebuilt. Only `pr40-doc.txt` (08:17:44) post-dates the
  edits.
- The GREEN message says the gate, including "clippy --all-targets -D warnings", exits 0 for the
  committed state. Strictly, that is not what the logs show.
- Plan §6 / CLAUDE.md: a GREEN expires when its inputs move.
- I re-ran fmt, clippy and every test touching those files on HEAD, and all are green. So this is a
  process gap, not a defect.
- Fix: make "edit, then re-run the gate" the rule for the next phase close, or re-run at least
  clippy and the touched binaries and quote that log.

**m-2. The recovery wiring of spec PR 40 (3) has no test at all.**
- Where:
  - `decode.rs:25`
  - `verify.rs:315`
  - `member.rs:121`
  - `export.rs:1460`, `export.rs:2093-2117`: the note, the `skipped: slot <s>: no members (…)` line
    built with `strip_prefix("note: ")`, and the `internal` filter in `count_members` and the scan
  - Spec L6506-6508; Build impact (3) at L3893-3896.
- Only the library helper is tested (`pr40_recovery_note_written_form`).
- Failure scenario: delete any of these four call sites, or break export's `strip_prefix` /
  `internal` filter, and the 2,454-test gate stays green. The spec's word-for-word recovery line
  would then be untested until a real lowering bug ships, which is exactly when the text matters.
- A CLI test needs an injected lowering, which the binary does not have. But export's skip and
  count logic could take the `Evaluator` (it is already `card.evaluator()`), and a helper fed
  `from_walk_lowered(…, faulty)` could be unit-tested in `mr-cli` the way
  `pr40_written_form_error_cli_text` is.
- Fix: add one such test. Otherwise, record in TRACE that recovery's CLI wiring is untestable
  without an injection hook.

**m-3. `export` skips the whole slot when the written-form finding is member-level, but the spec
says recovery "derives the others".**
- Where: `guard.rs:640-655` (`recovery_finding` → `row_check(ev, s, &[0, E_s])`), which can return
  `WrittenFormInvalid { epoch: E_s, .. }` from `guard.rs:447-451` while the slot's shape is `Ok`.
  `export.rs:1460` and `2093-2117` then drop **every** member of the slot.
- Spec L6506-6507: "a recovery verb treats it as a member failing the row check (it derives the
  others and names it …)".
- A row-check-failing member (owner policy) is *not* dropped by `export`. Only invalid members and
  `slot_refusal` slots are.
- Failure scenario: a written form that passes the slot-level typing check but fails
  `check_member_tree` at E_s's real values. Then:
  - `export` prints `skipped: slot s: no members (… the member at epoch E_s, slot s …)` on stdout;
    "no members" contradicts the named single member;
  - it derives none of the slot's other members, so any funds at those members' addresses are
    left out of the heir's scan.
- This is unreachable with today's `lower_member`:
  - The written form keeps the checked form's paths and locks, so `RowCreatesMix` and the sorted
    rule agree.
  - The written form is never larger, so resource limits agree.
  - That is why it is Minor, not Important.
- Fix:
  - for a member-level finding, skip only the members that fail; or
  - state in `written_form_note`'s doc that a member-level finding is treated as slot-wide, and why
    that is safe.

**m-4. M-1's "checked form passes" is judged once per slot, on type and sanity at typing values. The
spec's test is the per-member row check.**
- Where: `eval.rs:913-926` (`checked_passes`, `eval.rs:1521-1524`). The `error.rs:2797` doc says
  "typing and sanity read a lock's kind, not its value".
- Spec L6455-6461: "A member whose checked form passes is then **written** …; A member whose
  checked form fails is refused as before". The row check is `check_member_tree`: no path,
  `RowCreatesMix` from `tree_paths`, the misplaced sorted fragment, type, and sanity.
- Two gaps:
  - `sanity_check` includes the P2WSH script-size limit, which depends on push widths and so on
    `after()` values.
  - `checked_passes` skips `RowCreatesMix` and the sorted rule.
- Failure scenario: a cross-release card whose wsh checked form is just under 3,600 bytes at
  typing values (for example, many `sha256()` leaves). At a late epoch the add-deadline `after()`
  pushes widen it past the limit. Its checked form fails the row check at that epoch, yet
  `apply_row` lowers it.
  - `export` then derives a lowered script for a member that should have kept its checked script.
    That is the M-1 symptom, now limited to this corner.
- Not reachable from `create`:
  - Push widths are monotone in e, so any epoch ≤ E_s that fails also fails at E_s, which
    `create`'s row check judges.
  - The sorted rule is enforced structurally (`check_op_structure`).
- So every script a row makes is unaffected.
- Fix: correct the doc ("typing and the sanity checks other than resource limits …") and note the
  corner, or judge `checked_passes` at E_s's values as well.

## Nit

- **n-1.** A slot-wide failure is named "the member at epoch 0, slot s" in every recovery note and in
  `export`'s `skipped: slot s: no members (…epoch 0…)`. Every member of the slot fails, so naming
  epoch 0 alone under-reports. The text is defensible (it is the spec's line, and epoch 0 is a real
  failing member), but the doc on `written_form_notes` could say "every member; epoch 0 named".
- **n-2.** `member --for-spend --slot s` on the failing slot prints `note: internal error …` and then
  `mr: internal error …` (exit 1), the same text twice (`member.rs:121` then `ev.member(e, s)?` at
  `member.rs:138`). Spec L6503 and L6506 read either way, but one line would be cleaner.
- **n-3.** `export` with several cards, or with `--next` targets, calls `member_descs` once per pair
  and pushes the note each time (`export.rs:2097-2101`; `Report::note` does not de-duplicate). The
  note carries no card number, so with two cards "slot 3" is ambiguous on stderr. The stdout
  `skipped:` line sits under its `card N:` header and is clear.
- **n-4.** `mr units` (and `decode`'s marks) print `OpMark::InternalError` as the bare assertion text,
  which names "slot 1" of the one-row probe card (`describe.rs:153`, `op_mark_lowered`). On a real
  card's listing, that reads as the card's slot 1. The manual does not mention this mark.
- **n-5.** TRACE's PR 40 build log says the RED run had library `pr40_build` "7 of 8 fail". The RED
  file indeed has 8 tests. The ninth row, `pr39m_member_valid_agrees_with_member` (N-4), was written
  at GREEN, which the log does not say. The RED commit was also not rustfmt-clean (GREEN
  reformatted `crates/mr-cli/tests/pr40_build.rs`).
- **n-6.** Manual `45-mr.md`, the Miniscript-text row: "a member whose checked form fails them [the
  guardrails] is not rewritten, and keeps the script an earlier release funded". The build judges
  only type and sanity (m-4), not "the guardrails". The "earlier release funded" claim also holds
  only for a release that wrote checked forms. Suggested wording: "a member whose checked form
  fails its type or sanity check is not rewritten".
