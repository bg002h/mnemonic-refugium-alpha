# Build fold J slice J1: stop 1 (step A, row home)

Written by the implementer at step 4 (GREEN A), WIP head `318d21c9`.

## The question

Row `fj1_add_at4_text` is homed at step A, but its second leg runs
`create --supersedes`, which step S builds. After step A every other A row
passes; this one cannot.

## The plan line

- §4.3 row table: `| fj1_add_at4_text | fj1_add.rs | A |`.
- §4.2: "A row homed at or before the current step that fails only because
  something a later step builds is missing: stop and ask (this plan homed it
  wrongly)." §6 item 2 says the same.
- TRACE row text (the Rule column): "A's run: stdout has no address line, and
  holds exactly AT4 once (K = 1: no `--shape`), with <card strings> A's
  strings, <net> testnet, <d> <dA> and <chain cards> `--card <N's strings>`;
  SA's run: AT4 three times, `--shape 0`, `--shape 1`, `--shape 2`".
- Compare `fj1_add_at5_text`, which also uses SA and is homed at S.

## What I observed

Command: `cargo nextest run --locked --no-fail-fast -E 'test(/fj1_add_at4_text$/)'`.

A's leg passes (the AT4 line is `chain_text::at4(A's strings, "testnet", None,
dA, None, [N's strings])`, once, no address line). The SA leg builds SA with
`create --supersedes N --card A …` and stops at step S's `todo!()` in
`crates/mr-cli/src/create/chainrun.rs` ("mr: internal error (a bug) at
chainrun.rs:306", exit 101). The step-A gate prints `rows homed at or before
A that fail: ['fj1_add_at4_text']` and `step-FAIL`.

Gate at the WIP head (target/gate/A.log): `3930 tests run: 3782 passed, 148
failed, 34 skipped` before the creator-hot fix below was counted; build, fmt,
clippy and rustdoc exit 0.

## Options (no choice made)

1. Re-home `fj1_add_at4_text` to step S (its test already exists and is
   unchanged); step A then closes with 19 of its 20 rows, and the gate's
   "homed at or before A" list does not name it.
2. Keep it homed at A and accept `step-FAIL` for it at A's commit (S makes it
   pass).
3. Split the row's SA leg into a row homed at S (a TRACE and plan change).

## Not a question (applied, for the record)

FOLLOWUPS `mr-fold-j1-addendum-r2-creator-hot-only` (§6 item 8) is applied.
Its leg ("AH's vector with `alice=creator:B,D` replaced by
`alice=creator:hot` and `carol=creator:B,D` added: exit 1 and that line;
dropping alice: exit 0") gave `mr: two creators, alice and carol: one role is
the creator`, because `kits::check_roles` counts creators before it reads any
role's `hot`. So that the decided leg reaches the decided line, `check_roles`
now refuses a role that lists `hot` on an addendum first (only when
`card.addendum_seats.is_some()`; no first card's order changes). The leg is
in `fj1_add_hot_and_bundle_flags_usage` and passes.

One more deviation of a plan edit: clap's `requires = "supersedes"` on
`--replace` (edit A1) does not refuse `--replace @0` beside `--addendum-to`
(measured: exit 0 with the full A command; the same flag alone is refused), so
`--replace` also carries `conflicts_with = "addendum_to"`, which makes
`fj1_add_conflicts_usage`'s `--replace @0` leg exit 2 with clap's conflict
text.
