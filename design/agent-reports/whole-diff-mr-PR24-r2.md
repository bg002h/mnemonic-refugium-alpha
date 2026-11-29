# Adversarial confirmation review r2 — spec PR 24 build fold (`27c7f0c..a3667d3`)

**Verdict: AMBER — 0C / 1I / 0M / 3N.** I-1, I-2, M-2, M-3, M-4, N-1 and N-2 are fixed and the new rows bite. M-1 is half fixed: the fold's stated reason for leaving `far_lock_verdict` unpinned ("no far-lock case fires only at epoch 0") is false. A writer-accepted counterexample exists, and reverting that call site to `first_epochs` makes it refuse while every test stays green.

## Critical
None.

## Important

**I-r2-1. A far-lock case does fire only at `upgrade`'s epoch 0; `far_lock_verdict`'s `window_first_epochs` is unpinned, and the fold documents the opposite as fact** (`crates/mr-codec/src/guard.rs:1531`; spec §5 L4925-4931, §6 L8138-8140 "never at epoch 0 unless it is the first receivable epoch"). The false claim is written in the doc comment on `m9_guard_upgrade_epoch0_open_unmarked` (`crates/mr-codec/tests/m9_guard.rs:486-495`), the TRACE M-1 row for it (§6 L7998), and the TRACE "Build review r1" paragraph ("`far_lock_verdict` is not, as no far-lock case fires only at epoch 0"). The reasoning ("at `upgrade`'s epoch 0 slot 0's absolute locks are past the tip") is not guaranteed — epoch 0 not being receivable only means *some* kind has D_k(0) < tip + L — and it ignores a deadline lock of a **different kind** from slot 0's path lock: at the first receivable epoch f, slot 0's height lock D_h(f) can lie years ahead and absorb most of a time deadline, while at epoch 0 that lock is past and the full D_t(j) − tip counts.

Counterexample (temporary test file, deleted; table accepted by the writer): template `wsh(and_v(v:after(1000000),or_d(pk(@0),pkh(@1))))`, row `keep add-deadline-time:4 to-wait:10`, axis Δ_h 157,680, Δ_t 31,557,600, anchor_time 1,763,115,200, tip (1,001,000, 1,700,000,000), L30; first receivable epoch 1. (`to-wait` strips the root's height `after`, so relative height + absolute time is a legal mix.) `far_delays(e=0, s=1, upgrade_zero=true)`: the @1 path's delay is 189,345,600 s (6 y), far; at `e=1`: 136,296,000 s, not far. As built, `far_lock_verdict` passes for both `create` and `upgrade` (correct). Mutating `guard.rs:1531` back to `first_epochs` makes `upgrade` refuse ("the @1 path opens 6.0 years later than at slot 0 (≈ 2029-11-14), epoch 0") while `m9_guard` (86) and every `m13b_*` binary in mr-cli (15 binaries, 186 tests) stay green (log `/home/claude/refugium-build/r2-mut-far.txt`). Fix: add a library row (and a CLI `upgrade` row if wanted) for this case asserting Pass for `upgrade` with no "epoch 0" line; correct the doc comment, the TRACE M-1 row and the r1 build-log paragraph; recount TRACE.

## Minor
None.

## Nit

**N-r2-1.** Spec L8155-8157 ("For `upgrade`'s epoch 0, … the given tip is used") is now dead text, as `upgrade_zero` is in code: after PR 24 the far-lock test runs at epoch 0 on a slot-≥1 row only when epoch 0 is the first receivable epoch, where the code uses t* (`upgrade_zero` requires `first > 0`, `guard.rs:1532`), not the given tip. Pre-existing and outside the fold; worth adding to the spec-thread erratum (`mr-spec-pr24-current-command-flags` or a sibling) so the sentence is retired or made explicit.

**N-r2-2.** No printed-command row uses a chunked card (several strings). `canonical_card_strings` preserves argument order and splits a quoted multi-string value via `card_strings`, so it is correct by construction, but the OH fixture is single-string and the run-as-printed rows never exercise more than one string.

**N-r2-3.** Outside the fold's scope: the manual's "prints on stderr, after its output" for `member` still reads slightly off on a refused run, where the Coldcard line precedes the final `mr: <refusal>` line (r1 N-2's ordering, left as built); the new usage-error parenthetical is accurate. Also `address --beyond-horizon` is not carried into the printed command — defensible, since it concerns the given `--epoch`, not the epoch `current` answers. Noted only.

## The r1 findings, one by one
- **I-1 — fixed.** `kits.rs:1694` uses `guard::window_first_epochs(card.ev, s, &card.ctx)`. Every remaining `first_epochs` caller is one the spec allows at epoch 0: `hot.rs:735` (slot-0 hot-path singles/quorum, §5c), `hot.rs:816` (per-slot hot-key warnings, §5c, not a §6 window test), `kits.rs:724` (§5c survivability), `kits.rs:1246` (the slot-0 heir/hot rerun, "epoch 0 included", r39 I-1). Window-test sites use `row_epochs`/`window_first_epochs` (`guard.rs` 787, 808, 1115, 1342, 1531). The structural `lockup_verdict` and `kits::first_epoch` run at the first receivable epoch only, as in `create`; the (0, 0) heir warning is the explicit epoch-0 check. Mutation `kits.rs:1694` → `first_epochs`: `m13b_upgrade_kitnote_open_epoch0_skipped` fails.
- **I-2 — fixed.** `canonical_card_strings` splits like `card_strings` (the same function `read_card` uses), strips whitespace and `-` with codex32's own `strip_separators`, and lower-cases — matching what the decoder accepts (mixed case is refused before printing; the bech32 alphabet has no `1`, so a data group can never start `mr1`; a typo'd card never reaches printing, decode does not auto-correct). A decoded `Card` has no `strings` field (`uprun.rs:564` uses a freshly minted card's); re-encoding a decoded card could pick a different chunk count, so canonicalising the given strings is right. `m11_address_migrating_current_canonical_strings` feeds one quoted value of upper-case strings grouped in fours, asserts the canonical command line, then runs the printed command through `mr current` (split on whitespace, as a shell would for this metacharacter-free text) and asserts exit 0 plus "slot 2: epoch "; `m11_address_migrating_current_commands` now also runs rows 2 and 3 back through `mr current`.
- **M-1 — half fixed.** The unmarked-open row bites (`guard.rs:787` → `first_epochs` fails `m9_guard_upgrade_epoch0_open_unmarked`); far-lock: see I-r2-1.
- **M-2 — fixed.** Both jf5 rows at L10496 (where "every given seed with the entry's" starts). Spot-checked anchors L4925, L4927, L4930, L4936, L7998, L10134, L10363, L10366, L10367, L10374: all quote-correct; spec unchanged against `ed29323`.
- **M-3 — fixed.** FOLLOWUPS entry `mr-spec-pr24-current-command-flags` in the file's format (Surfaced/Where/What/Why deferred/Status/Tier).
- **M-4 — fixed.** `mr current`'s synopsis (spec L10373-10374) is `--lead L [--slot S] [--min-lead L] [--beyond-horizon] [--accept-tip]`; the printed order `--slot`, `--min-lead`, `--accept-tip` matches. `address` has both (`GuardArgs::min_lead`, days via `parse_days`, default 30; `TipArgs::accept_tip`). `current`'s `--min-lead` defaults to 30 and reads a bare number as days, so printing only when ≠ 30 is equivalent; `0` also parses. The one difference — `current` converts at 540 s/block against the hand-out verbs' 600 s — is spec E45, and the manual does not overclaim. Both new rows run the printed command and get exit 0.
- **N-1 — handled.** `far_delays`' doc marks `upgrade_zero` vestigial; reasoning holds.
- **N-2 — handled.** The manual's "every run that reaches `member` … (a usage error prints none)" is accurate.
- **N-3** — no change asked.
- **Manual (`85fc42a`):** canonical strings, `--min-lead` and `--accept-tip` text match the code; "same minimum lead" holds in days.

## What I checked
- `git diff 27c7f0c HEAD` in full (code, tests, TRACE, FOLLOWUPS), r1's report, toolkit `git show 85fc42a`, spec §5 L4915-4936, §6 L8120-8185, §7 `address`/`current` L10360-10400, §3 L3669.
- Every `first_epochs` / `window_first_epochs` / `row_epochs` / `try_first_receivable_epoch` use across `crates/`, each classified.
- The far-lock counterexample, derived from `far_delays` and `worst_tip` (shift and relative delays are epoch-independent; the same-kind deadline delay at epoch 0 is ≤ its value at f; the cross-kind case breaks that) and confirmed numerically with a temporary test.
- Mutations (each reverted): `guard.rs:1531` (survives `m9_guard` + all `m13b_*`), `guard.rs:787` (caught), `kits.rs:1694` (caught). Temporary test file deleted; `git status` clean at HEAD `a3667d3`.
- Gate evidence `/home/claude/refugium-build/pr24-full4.txt`: summed test-result lines give 2048 passed, 0 failed, 31 ignored, no FAILED/panicked lines; all six new/changed rows `ok`.
- TRACE recount (8-column rows, RETIRED excluded): M9 110, M11 241 (O 81), M13b 180 — matches the table and r1's base (109/238/179); no duplicate test names.
- Runs: `CARGO_TARGET_DIR=/home/claude/refugium-build/target`, `CARGO_INCREMENTAL=0`, no `--release`, nothing under /tmp. Scratch logs `/home/claude/refugium-build/r2-mut-far.txt`, `r2-mut-open.txt`, `r2-mut-kit.txt`.
