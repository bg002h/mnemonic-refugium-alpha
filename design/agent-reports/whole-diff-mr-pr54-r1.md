# Whole-diff review: spec PR 54 build (r1)

Reviewer: independent adversarial whole-diff review (Claude Opus 5.5).
Diff: `git diff 3f36852e fd55c670` (RED `366822d9`, GREEN `fd55c670`; base
`3f36852e`, a merge of master `ccbdfd60` carrying spec PR 54). Toolkit
manual: `mnemonic-toolkit` `9d88120`
(`docs/manual/src/40-cli-reference/45-mr.md`). Spec read at `ccbdfd60`:
§4 status entry "Build readings of PRs 51 and 52" (L5766 to L5947) and the
§4 (L7657-7669), §5 (L8348-8360), §6 (L13385-13447), §7 (L14370-14378),
§7 `create` (L15105-15130) texts it amends.

## What was verified

- **Item 5 (`crates/mr-codec/src/handout.rs`).** `open_refused =
  open.refuses() && !consents.open_slot` is taken before the open verdict
  is consumed. Inside the only-`open`-locks branch (entered only with no
  `--open-slot`, no open-consent bit, no `--accept-deadline`, no
  `--for-spend`, and the check with `open` locks excluded passing) the
  note is `OPEN_LOCK_NOTE` ("(the open row's lock: `--open-slot` lifts
  this too)") when the open test refused and `OPEN_LOCK_NOTE_PASSED`
  ("(a lock that `open` set: `--open-slot` lifts this)") when it passed.
  Both match the spec at L13412-13414 word for word. The note goes in at
  `len - 1`. The branch requires `!for_spend && !accept_deadline`, so the
  spend line `DEADLINE_SPEND` is always pushed and is the last line, which
  puts the note "just before the spend line". After that come "why:" and,
  only when the open test did not refuse, "override: --open-slot". That
  is the spec's conditional. A refusal with any other lock past or near
  goes through `take` (the usual `--accept-deadline` override).
  `--accept-deadline` alone still passes the only-`open` case through
  `take`. `deadline_current_line` filters on `flag != "--open-slot"`, so
  both notes still suppress the `mr current` pointer, as before. The
  `Guardrail` Display is `{text}`, so there is no double override line.
- **Item 6 (`crates/mr-cli/src/create/policy.rs`, `guard.rs`).** The r1
  I-1 fold is reverted. `deadline_verdict(..., true)` now runs on every
  row at both verbs. The `open_lock_refused` need is dropped, as item 6
  requires: the pre-fold code also had that need, and the spec drops it,
  so this is not a literal revert. The `upgrade` copy of the open-lock
  refusal is deleted. `guard::open_lock_refused` is removed, and grep
  finds no remaining caller in `crates/`. The open-consent bit is still
  set only for `marked && open_verdict.refuses() && --open-slot`.
  `need_open` now comes only from the open test, so an `--open-slot` that
  would lift only an `open` lock is warned "`--open-slot`: no row of this
  card needs it at `upgrade`; the flag changes nothing". `create`'s
  behaviour is unchanged: `open_excluded` was already true there.
- **Item 4 (`crates/mr-cli/src/export.rs`).** Every `card.warnings`
  entry, `Warning::CoinType` included, now takes `card_tag`. That tag is
  "card <c> [<d8>]: " only when `runs.len() > 1`, so one-card runs stay
  untagged. The other verbs that print `card.warnings` (`verify`,
  `decode`, `current`, `address`, `create`/`upgrade`) read one card, and
  the spec has them untagged.
- **Item 3 (`seating.rs`).** A comment-only change. The four texts are
  checked in the spec's order (seed, fingerprints, `--word1`,
  `--hot-record`), and the texts are verbatim.
- **Item 1.** No code change. The three new rows run `mr` with stdin from
  a file and check the file offset. The once-more row is a positive
  control: its offset is above 0.
- **Item 2.** `pr52_export_no_seating_head_one_undecided_seat`
  (`pr48_build.rs` L377) reaches the singular "(seat @1 undecided)" form,
  as TRACE records.
- **Tests.** I read each new or re-pinned row against its claim:
  - `refused_open_lock_only` pins the line order: note, spend, `why:`,
    `override: --open-slot`, with exactly one override line, no "too"
    note and no `--accept-deadline`. It would fail against `3f36852e`,
    which printed the "too" note and no override line.
  - The nested row checks S = 19 and that every absolute lock of member
    (0, 18) is `open`'s, with `older()` 4000/5000 as written.
  - The export row asserts a tagged line for each card and no untagged
    line, and the reverse for a one-card run.
  - The `pr52` rewrite is a negative test at `upgrade` and a positive one
    at `address`. Its third row now also asserts the bit on the minted
    header.
  - The `pr49` flip asserts the exact unneeded warning.
  - Each test fn is named exactly as its TRACE row, and each name appears
    in exactly one TRACE table row.
- **Quotes.** A script checked all 11 TRACE rows written or rewritten by
  this build (7 new, 4 rewritten) against `ccbdfd60`'s spec: each quote
  is on its cited line. The three restored rows (`m13b_upgrade_flag_preset`,
  `pr30_…`, `jf2_25_…`) keep their earlier citations, which this build
  did not change.
- **Counts.** A script parsed the TRACE phase table. All 21 phase rows sum
  their D..A columns to their Rows. Column totals are 99/676/125/521/
  226/213/415, which equal the Total row, and the Rows sum is 2,275. The
  deltas (+5 M11: P+4, O+1; +1 M12 W; +1 M13a W) match the 7 rows' Kind
  and Phase.
- **Manual (`9d88120`).** The upgrade paragraph that `0f3afed` added (the
  refusal, its example block, "`--accept-deadline` also passes it",
  "counts as needed") is gone. It is replaced by item 6's text, which
  quotes the unneeded warning verbatim. That is correctly not a revert to
  the pre-`0f3afed` text, which said "counts as needed". Also checked:
  - The hand-out paragraph quotes both notes, the spend line and
    "override: --open-slot" verbatim.
  - The example block's last four lines match the order the test pins.
  - The export paragraph gives the tagged coin-type form.
  - The item 1 behaviour (no stdin read with `no`, and the empty value)
    is described.
  - The fourth `--accept-typed-letter` text was already present (L1879).
- **Secrets.** No changed code path prints a passphrase or seed. The item
  1 rows assert that `PW` is absent from both streams.
- **Gates run.** `cargo test --locked --workspace --no-fail-fast` gave
  2,952 passed, 0 failed, 31 ignored. `cargo-nextest` is not installed in
  this container, so `cargo test` was the fallback. All 7 new and 7
  re-pinned rows passed, as did `jf2_24_open_row_refusal_no_accept_deadline`
  and `m11_golden_address`, whose snapshot is unchanged. `cargo fmt
  --check` and `cargo clippy --locked --all-targets -- -D warnings` are
  clean.

## Critical

None.

## Important

None.

## Minor

- **M-1.** No row pins §6's "'override: --accept-deadline', which still
  passes it" at hand-out for the new open-test-passed case. In that case
  `--accept-deadline` alone should hand the member out through `take`.
  The code does this, but the only row that pinned `--accept-deadline` on
  an only-`open`-lock refusal was the old `pr52` `upgrade` half, which
  item 6 rightly removed. Suggest adding `code(&address(&fx, 15,
  &["--accept-deadline"]), 0)` to
  `pr54_address_open_lock_deadline_open_test_passed_after_only`. That is
  an assertion inside the same rule, not a new row. The Build impact did
  not list this test, so it does not block.

## Nit

- **N-1.** `pr54_build.rs` `refused_open_lock_only`:
  `lacks(o, "guardrail: open")` is vacuous, because `mr` never prints that
  string. The open refusal reads "slot s, epoch e: open … why: in an open
  member …". The property still holds through the `NOTE_PASSED` lookup
  and the single-override count. `lacks(o, "why: in an open member")`
  would say what it means.
- **N-2.** In the manual, the `--network` row (L32) describes the
  coin-type warning without saying it is tagged in a multi-card `export`.
  The `export` paragraph (L2996) does say so, so a reader finds it, but
  §7 L14376 attaches the tag clause at the point where the warning is
  defined.
- **N-3.** The manual example block (L1060) starts
  "mr: deadline: height 1 (any time, an open row): already past". This
  matches the line format in the `m11_golden__address_open_refused`
  snapshot. No test pins that first line for the open-test-passed case,
  so it is only checked by inference.

## Verdict

**GREEN**: 0 Critical, 0 Important, 1 Minor, 3 Nit.
