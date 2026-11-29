# Fold of whole-diff s2 into mr#178 (implementer)

Branch fix/xr-create-shapes, base head 2a619bf9. No STOP. No file under crates/*/src changed.

## Rows (GREEN on the head, then FAIL on a plant in a scratch worktree, one plant at a time)
- I-1 `fj1_hot_record_run_no_fp_known_names_no_refused_flag`: head `1 test run: 1 passed, 3396 skipped`; plant p02 (create.rs:2812 `.map_err(no_fp_unlever)?` back to `?`): `1 test run: 0 passed, 1 failed, 3396 skipped`.
- I-2 `m13a_create_seat_fp_required`: head `1 test run: 1 passed, 3396 skipped`; plant p29 (`is_none_or(` to `is_some_and(`): `1 test run: 0 passed, 1 failed, 3396 skipped`.
- I-3 `fj1_room_successor_after_*` (2 rows): head `2 tests run: 2 passed, 3395 skipped`.
  - `&& !ch.cards[0]` to `&& ch.cards[0]` (1698:24): `2 tests run: 0 passed, 2 failed, 3395 skipped`
  - `ch.kind == Room` to `!=` (1697:25): `2 tests run: 1 passed, 1 failed, 3395 skipped`
  - `&& !ch.cards[0]` to `|| !ch.cards[0]` (1698:21): `2 tests run: 1 passed, 1 failed, 3395 skipped`
  (The report at L146 names the 1698:24 plant explicitly; I ran the other two survivors it lists as well.)
- Test texts are the report's blocks (L32-64, L72-75, L87-144); `cargo fmt --all` changed nothing in them.

## Checks
- `cargo fmt --all --check`: clean. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: rc 0.
- trace-quote-check: 0 new, 0 stale. trace-runs-check: 630 misses: 0 new, 0 stale. No TRACE or runs-list line added (checkers ask for none).
- `FIX_BASE=0bc4d99e bash scripts/xr-create-shapes-fix-gate.sh text`: `text: PASS`.
- `git diff 2a619bf9..HEAD --stat`: fj1_hot.rs, fj1_succ.rs, m13a_create_core.rs, design/FOLLOWUPS.md only.

## Filings
Six deferred-minor entries in design/FOLLOWUPS.md: xr-create-shapes-s2-m1, -m2, -n1, -n2, xr-create-shapes-s1-m1, -m2. The brief names no ids; I chose these. Owning phase "xr follow-ups" as in 679d94a5.

Counts: 0 Critical, 0 Important, 0 Minor.
