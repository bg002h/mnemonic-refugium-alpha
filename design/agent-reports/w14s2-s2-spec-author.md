**⚠ One Important (U9 anchor reads as 0 in mr; held as STOP S1, not built).**

# W14S2 S2 spec author report (unlock order and epoch rules in mr)

Brief: coordinator `briefs/w14s2-s2-spec.md`. Worktree
`/scratch/cache/w14s2-s2-spec`, branch `spec/w14s2-s2` from
`origin/build/fixed-excision` (afac5572). Inputs read: rw
`design/W14S2_STAGING.md@7c44cb7` (S2, U9, U11-U14, U18), the ledger rows
W80, W81, W86-W100 and the walk's lines L801-L822.

## Findings as I go

- Built `mr` at afac5572 (`cargo build --locked -p mr-cli`, toolchain 1.85.0 as pinned).
- Probed today's `mr` (afac5572) on the Vault refuge V (U11 defaults: E older 26,280, Bob older 56,940, Carol after(tip+105,120) and older(65,535)), on VL (V without Carol's older), VT (Carol older 56,940, a tie) and VA (Alice's own older 13,140): all exit 0 with no order warning; VL is the order-breaking case U12 must warn on. `older(65536)` is refused today ("sets bits outside the 16-bit value field ..."). `upgrade` of VL's md1 with `--funded-address` exits 0, no warning.
- U9's "anchor" (finding, STOP S1): mr's anchor A_k is the template's smallest after() (§5 *Epoch axis*); on V the only after() is Carol's, so "after() minus anchor" is 0 on every such refuge and U9 would always fire. The ruling's intent (W81 "455 days from Finish") is the tip; the word and value need a ruling.
- Protocol facts checked against the BIP text (bitcoin/bips master, fetched 2026-11-04): BIP-68 mask 0x0000ffff (16-bit value), type flag 1<<22 (512-s units), disable flag 1<<31; a block older(n) on a coin confirmed at height c is first valid in block c+n (nMinHeight = c+n-1, last invalid); BIP-65 nLockTime < 500,000,000 is a height and an after(H) spend is first valid in block H+1; BIP-379 "Timelock Type Mixing": after() and older() may always mix on one path, heights and times of one kind may not inside and/thresh(k>=2); older/after take 1 <= n < 2^31.
- Derived the order rule from mr's opening model (§6 *Opening times*): a path P with largest height after() A_P (absent = none) and largest block older() O_P opens for a coin deposited at d at t_P(d) = max(A_P, d + O_P). For i strictly first at the tip, j opens strictly before i for a deposit d iff A_j is present, O_j < O_i, A_i is absent or A_i < A_j, and d ≥ h = A_j − O_i + 1; giving j older() ≥ b = O_i keeps the order for every d. The A/O part does not depend on the epoch (both A move by e·Δ only when both are of kind k); whether i is strictly first at the tip at E does (STOP S9). Checked by the probes: VL at tip 323,000 gives h = 428,120 − 56,940 + 1 = 371,181, b = 56,940; VT (O_j = O_i) and V (O_j = 65,535 > 56,940) are silent; VA's Alice path (O = 13,140, no after()) is before every heir and silent.
- Wrote §16 of `design/SPEC_refugium_mr1.md` (items 1-5, fixtures, six rows, coverage map, Build impact 1-6, STOPs S1-S9), errata E68, and the FOLLOWUPS block `w14s2-s2-build-impact` (items 1-6 `owed-to-build`).
- Wrote `scripts/w14s2-s2-spec-gate.sh` (extracts §16's fixtures and rows, runs them against `target/debug/mr`; modes default / `--built` / `--self-test`; header lists what it does not cover).

## Severity

- **Important (held as STOP S1, not fixed here):** U9 as ruled (staging `@7c44cb7:L184-192`) measures a heir's after() "minus the anchor"; mr's anchor A_k is the template's smallest after() of kind k (§5 *Epoch axis*), which on every U11 refuge is Carol's own after(), so the measured value is 0 and the warning, built as written, fires on every Vault refuge (a wrong printed result). The walk's words (W81, "455 days from Finish") point at the tip. Needs an architect ruling before item 3 is built.

## Gate results (run once each, logs in scratchpad)

- Default mode (today's mr at afac5572): rc=0; `gate: 6 rows, 16 fixtures, 0 not as expected (mode today)`; the two RED rows fail as expected (no warning on stderr), the four GREEN guard rows pass. Re-run after E68/FOLLOWUPS: same line.
- `--built` mode on today's mr: rc=1, 2 rows not as expected (the two RED rows), which is RED shown on the real input.
- `--self-test` (broken inputs): 2 of 2 plants caught (a green row's stdout text changed 82→83 days; a red row's `stderr-has` flipped), rc=0.
- Light CI jobs on the head: trace-quote-check (0 new, allowlist unchanged), trace-runs-check pass, code-docs-check ok (455 files), code-docs-check test 41 passed, run-decision-test 52 passed, shared-ci sha256 OK. No Rust changed; cargo jobs run on the PR's CI.

## Toolkit manual lockstep list (not edited; Build impact 5)

`mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md` (toolkit `origin/master` bb1f924a):
1. *Roles, refuges and timelocks (W-14 stage 2)* (L3597): add one paragraph, "**Unlock order per coin.** `create` and `upgrade` warn, on stderr and with the exit status unchanged, when a later deposit would let a spending path open before one the tip shows first: ``warning: refuge <k><q>: spending path <j> opens before spending path <i> for a coin deposited at height <h> or later: give path <j> an older() of at least <b> blocks to keep the order for every coin``." (text from §16 item 2, verbatim.)
2. `mr upgrade` (L4487-L4870), its warnings paragraph near L4495: name the same warning as one `upgrade` prints.
3. `ci/toolkit-manual.rev` moved to the toolkit commit; `cli-subcommands.list` unchanged (no flag).
Items 3-5 of §16 (U9 warning, boundary, next-epoch default) add manual text only after STOPs S1, S2, S6, S7.

## STOP list (options; no choice made)

- **S1, U9's anchor.** (a) Measure from the tip at Finish (create's `--height`): text "after the tip"; (b) keep "anchor" and redefine it for U9 only; (c) measure from the header's epoch anchor plus E·Δ. Recommend (a): it is W81's words.
- **S2, U9's "heir role".** (a) any path whose signers include a `--role` heir; (b) only a path whose signers are all heirs; (c) any path with an after(), roles ignored.
- **S3, time locks.** (a) item 2 covers time after()/older() too, with seconds and dates in the text; (b) heights only, time locks silent; (c) a time lock beside a height lock gets a separate "order not checked" note.
- **S4, hand-out.** (a) `member`/`address` also print item 2; (b) only `create`/`upgrade` (as §16 now decides); (c) `address --epoch` warns for its own epoch only.
- **S5, which pairs print.** (a) one line per inverting pair, ordered by (i, j); (b) one line per j naming the binding i (largest O_i); (c) one line per refuge. And where: (x) before the card text; (y) after it.
- **S6, the boundary.** Definition: (a) Carol's date minus Bob's wait as U13 says, for the U11 shape only; (b) generic, min over pairs (i, j) with j a height after() and i a block older() of A_j(e) − O_i. Report: (x) a line in `create`/`current`/`address`; (y) a typed JSON field; (z) both.
- **S7, next-epoch default and override.** (a) `current` raises its answer past the boundary and `address --epoch` is the override; (b) a new flag (name to decide) on `address`; (c) mr only reports the boundary and refugium-wallet chooses the epoch.
- **S8, role-order check.** (a) none, only item 2's tip order; (b) refuse/warn when the emergency key, Bob, Carol are not in that order at the tip.
- **S9, a pair already inverted at the tip at E.** (a) silent (the tip order is the holder's order); (b) a distinct warning text; (c) item 2's text with h = the tip.

## Counts

Spec sentences added 67 (counted by script over §16's prose, fences excluded), changed 0 (diff has 0 removed lines); errata E68 added; RED rows 2 (plus 4 GREEN guard rows); STOPs 9; gate RED 2 / GREEN 4, `--built` RED 2, self-test 2/2 caught.
