# Whole-diff review r2: spec PRs 51 and 52 build, I-1 fold (`ca9f60a..be216a4`)

Reviewer: independent adversarial execution review (Claude Opus 5.5), 2026-10-05.

Scope: the r1 I-1 fold, refugium `be216a4` (`create/policy.rs`, four
re-pinned rows, three new rows in `tests/pr52_build.rs`, TRACE), toolkit
`0f3afed` (`docs/manual/src/40-cli-reference/45-mr.md`), and a short
re-scan of the whole PR 51/52 build (`bb1d6b8..be216a4`). Spec:
`design/SPEC_refugium_mr1.md` at HEAD, §6 L13020-13050, §4 PR 52 item (7)
L5450-5455 and its Build impact (7) L5554-5556, §7 `create`
L14660-14700, §7 *How `upgrade` runs* L15858-15862.

## What was verified

- **I-1 is resolved against the spec text.** §6 L13031-13038 excludes a
  lock `open` set only "where their opening has been consented to: by
  `--open-slot` at this hand-out, or, for a marked row, by its
  open-consent bit"; L13038-13047 replaces that condition "for
  `create`'s own check" only. PR 52 item (7) (L5450-5455) speaks of "the
  deadline guardrail's refusal of a lock that `open` set, which the
  `--open-slot` exclusion lifts (§6)" at `upgrade`, and Build impact (7)
  (L5554-5556) asks for "an `upgrade` whose `--open-slot` only lifts the
  deadline guardrail, not warned; one where it lifts nothing, warned".
  §7 `create` L14689-14694 counts such a row as one the run would
  refuse. `policy.rs` L161-201 now passes `open_excluded = !upgrade ||
  c.open_slot || consented` to `deadline_verdict`. That is `true` at
  `create` on every row, as before (E47). At `upgrade` it is the flag or
  the bit this run sets. All three required cases are pinned:
  - refused without the flag:
    `pr52_upgrade_open_lock_deadline_refused_without_open_slot` and the
    re-pinned `pr49_upgrade_open_slot_needed_for_open_lock_deadline`;
  - lifted and not warned: `pr52_upgrade_open_slot_lifts_open_lock_deadline`;
  - lifts nothing, warned: the "keep shift:1" half of the `pr49` row and
    `pr49_unneeded_row_consent_upgrade_text`.
- **`create` is unchanged.** At `create`, `open_excluded` is always true
  and `need_open` is still set only under `upgrade`. The early-return
  branch needs `!open_excluded`, so it cannot fire at `create`. The full
  suite passes with no `create` row re-pinned.
- **The "taken in silence" warning at `upgrade`.** `need_open` is set when
  `!consented && open_lock_refused` (an unmarked open row, or a marked row
  the open test did not refuse) or when the open test refuses a marked
  row. A given `--open-slot` is therefore either needed, and changes
  something (the exclusion, or the bit), or it is warned. No path takes
  the flag in silence. An `open` lock is height 1 or time 0, so it is
  always past. So at `upgrade` any unmarked open row makes the flag
  needed, and a card with no open row warns it.
- **`--accept-deadline` path.** Without `--open-slot`, `!c.accept_deadline`
  skips the early return, and `p.take(…, true)` accepts the verdict and
  prints its lines, exit 0, as §6's "unless given `--accept-deadline`"
  requires. This is pinned in the new refused row.
- **Multiple refused locks.** The early return fires only when the same
  slot's verdict with the exclusion does not refuse, so the refused lock
  is the open one alone. When another lock of that slot is also past or
  close, the run falls through to `p.take` and the usual `override:
  --accept-deadline`. With `--open-slot` given, only the other lock
  remains and it names `--accept-deadline`. Refusals across slots stay
  first-wins, which is `Policy::take`'s existing behaviour (an `Err` from
  `Verdict::apply`). The early return does not change the E47 order.
- **Refusal text (fold reading 19) and the allowlist.** The text is the
  verdict's lines, then `OPEN_LOCK_NOTE`, then `why: <Guard::Deadline
  why>`, then `override: --open-slot`, carried as `Error::Guardrail { flag:
  "--open-slot" }`, which matches the error's doc contract. The named
  flag lifts this lock alone, because the guard condition is "the
  verdict with the exclusion does not refuse". It is not stray either:
  `--open-slot` is then counted as needed, so it is not warned. The text
  quotes no user value (errata E47 allowlist). The re-mint note
  (`create.rs` `remint_inputs`, L3301-3345) echoes a given `--open-slot`,
  so a re-mint run from the note is not refused.
- **Manual mirror.** The `0f3afed` block reproduces the pinned text word
  for word:
  - "`--slots` line 1 (slot 1), epoch 0: deadline: height 1 (any time,
    an open row): already past" (the test's `OPEN_LOCK_PAST` with `mr: `);
  - the note, matching `handout::OPEN_LOCK_NOTE`;
  - "why: a deadline already past or this close protects nothing"
    (`guard.rs` L242);
  - "override: --open-slot".

  The surrounding prose is accurate on `--accept-deadline`, on the flag
  counting as needed, and on `create`'s difference. No other manual
  passage says that `upgrade` passes an open row without the flag. The
  old sentence ("the run itself passes with or without it") was
  replaced.
- **TRACE.**
  - Each of the three new rows has its test fn exactly once in `crates/`
    and its name exactly once in TRACE.
  - The quotes are on their cited lines: L13033, L13037 and L5556.
  - Counts table (script): every phase row's D..A columns sum to its
    Rows. Columns sum to the Total (99, 558, 123, 518, 222, 213, 415 =
    2,148), and phase Rows sum to 2,148.
  - M13b is 225 to 228 (P +2, W +1), which matches the rows' kinds
    (P, W, P).
- **Gates run** (`CARGO_TARGET_DIR=/home/claude/cargo-target`, debug
  profile at `opt-level = 2`, no `--release`):
  - `cargo test --locked --workspace --no-fail-fast` at `be216a4`:
    2,825 passed, 0 failed, 31 ignored, exit 0. That is r1's 2,822 plus
    3. The run was captured once and grepped.
  - The 14 targeted rows (new, re-pinned and neighbouring) pass.
  - `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D
    warnings` are clean.
  - `cargo-nextest` is not installed in this container, so `cargo test`
    was used, as CLAUDE.md allows.
- **Re-scan of `bb1d6b8..be216a4`.** No new Critical or Important. The
  r1 verifications still stand:
  - cost figures against the vendored miniscript;
  - the bare `sh()` rule's position and texts;
  - passphrase hygiene (`Zeroizing`, no Debug, no echo);
  - prompt placement;
  - Q6's text order.

  The only other `deadline_verdict` call sites are `uprun.rs` L571
  (slot 0, which has no open lock), `handout.rs` (unchanged) and the
  corpus. None needs the fold.

## Critical

None.

## Important

None. (r1 I-1: **resolved**, see above.)

## Minor

**M-4. A live TRACE row still describes the behaviour the fold removed.**
TRACE L5551, the row `pr49_upgrade_open_slot_needed_for_open_lock_deadline`,
says "the run passes with or without it (the exclusion is unconditional,
as built)". The fold re-pinned that test to exit 1 without `--open-slot`
(`pr49_build.rs` L349-351), and the fold log (L5302) records the
re-pin, but the row text was not edited. The trace is "one spec rule =
one test row", so a row whose description contradicts its test misleads
anyone reading the trace. Its anchor is also the §6 "**At `create`**"
sentence at a stale line, L12038. Fix: rewrite the row to "refused
without `--open-slot` (`override: --open-slot`), passes with it, not
warned; no open lock, or at `create`, warned", and re-anchor it to the
§6 consent sentence at its current line. Leave reading 16 (L5625-5636)
as history; reading 6 already corrects it.

**M-5. The spec-internal tension behind I-1 and its user-visible
consequence are not in the log's Spec gaps.** §7 *How `upgrade` runs*
(L15858-15862) says "every other rule, refusal and print is `create`'s,
except where this entry or a reading below says otherwise". §6's own
reason for the `create` carve-out ("for an unmarked row the open test
meets it again at each hand-out, where `--open-slot` consents to it")
applies to `upgrade` equally.

The fold follows §6's explicit "for `create`'s own check" and PR 52
(7). I agree: (7) is meaningless if the flag lifts nothing at `upgrade`.
But the result is an asymmetry the spec never states. `create --preset
classic` passes without the flag, while every `upgrade --preset
classic` (slot 15 is `open`) is now refused without `--open-slot` or
`--accept-deadline`. r1 named this consequence for the spec thread. The
fold's Spec gaps addition covers only the refusal's text (reading 19).

Fix: add to Spec gaps "the `upgrade`/`create` asymmetry of §6's open-lock
exclusion (How `upgrade` runs vs §6 'At `create`'), so every `upgrade
--preset classic` needs `--open-slot`: confirm, or extend 'At `create`'
to `upgrade`".

**Carried from r1, unchanged by the fold:** M-1 (the position-form
`--passphrase` for another seat is refused after step (1)'s `--hot-key`
checks), M-2 (PR 52 Build impact (4) not attempted and no FOLLOWUP),
M-3 (no rows for a seated seed L given by `--passphrase`, for
`PassphraseTwice`, or for `--passphrase` with `--hot-parent-passphrase
no`).

## Nit

**N-8. Fold reading 20 cites "§6 'At `create`', which `upgrade` runs".**
The fold's premise is that the "At `create`" paragraph does *not* govern
`upgrade`'s check. Cite §6's bit-setting sentence together with *How
`upgrade` runs* instead.

**N-9. The new `upgrade` refusal and the hand-out's E52 R2-24 refusal
differ in shape.** The `upgrade` refusal ends `override: --open-slot`.
The hand-out one has no override line and puts the note before its last
line, because there the open guardrail's own refusal already names the
flag. The `upgrade` shape is the better one under §6's "every refusal
names its override flag", since at `upgrade` no open-test refusal names
it for an unmarked row. Noted only.

**N-10. The new TRACE rows bundle rules.**
- Row `pr52_upgrade_open_lock_deadline_refused_without_open_slot` pins
  §6's refusal, the fold reading 19 text and the `--accept-deadline`
  pass in one row.
- Row `pr52_upgrade_marked_open_row_without_bit_refused` pins the refusal
  and the bit-set pass in one row.
- The first one also largely repeats the re-pinned `pr49` row.
- "§7 create L5556" labels a §4 status line, the same class as r1 N-1.

**N-11. `upgrade --open-slot`'s help text is now incomplete.** It reads
"Accept an open own-wallet row (sets its open-consent bit)" (`upgrade.rs`
L137, mirrored in manual L2281), but at `upgrade` the flag now also
lifts an *unmarked* open row's deadline refusal. The spec gives no help
text. Any change must move with the manual (verbatim mirror).

**Carried from r1, unchanged:** N-1 … N-7.

## Verdict

**GREEN** (0 Critical / 0 Important / 2 new Minor / 4 new Nit, plus
r1's M-1…M-3 and N-1…N-7 carried). r1's I-1 is resolved: `upgrade` now
builds §6 as written. `create` is unchanged, the unneeded-flag warning
cannot take `--open-slot` in silence, `--accept-deadline` still passes
the refusal, and the refusal names the one flag that lifts that lock
alone. The manual mirrors the printed text word for word, and the
counts table is consistent.

0 / 0 / 2 / 4 (new); carried 3 Minor, 7 Nit.
