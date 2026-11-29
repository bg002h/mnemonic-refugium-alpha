# Whole-diff review: JF8 final re-check A3 (C/I only), head 94b98e16

Scope: refugium eb105d8b..94b98e16 (BRIEF 19: final review A2 I-1 fold and B2 I-1 records); toolkit a84e8538..5fe12489 (manual lockstep).
Rule: C/I only; the loop stops at 0 Critical / 0 Important (owner ruling 2026-10-06 21:25 UTC). Minors filed as `mr-jf8-final-a3-minors` (deferred-minor).

Verbatim report:

C0 I0

**Critical**

None.

**Important**

None.

**What I checked**

1. **A2 I-1 is fixed.** Grepped `crates/mr-codec/src` and `crates/mr-cli/src` at 94b98e16 (case-insensitive) for `md encode`, `--fingerprint @`, `FP_`, `XPUB_`, `md inspect`, `re-encod`, `device record`, `md_route`, `keeps an md1's fingerprints`. No printed route remains. The only hits are `FP_COST` / `nofp_consequences` identifiers (seedrun.rs:25/58), unrelated `xpub_at` calls, and pre-existing device-record wording in verify/common/seedrun. `Md1FingerprintsMixed` (error.rs:3393-3403) now prints seats + reason only; the keyed-seat binding refusal (uprun.rs:286-295) has an empty `tail`. Neither refusal tells the user to re-encode or drop the `@j=` binding, so no text leads to the accepted r262 M-1 residue. Manual (`docs/` at 5fe12489) has no route text left either.
2. **Checks and exit codes intact.** The mixed check is unchanged in substance (`partition` in upgrade.rs:340-346 produces the same `missing` set; the error is raised at the same admission point). The binding check's guard conditions (uprun.rs:266-285) are untouched; only `tail`/`route` changed. Removing `md_route` (formerly upgrade.rs:378-401) lost nothing else: no callers beyond those two refusals. The removed test `jf8_e_pr69_5_a_changed_md_command_is_refused_with_or_without_md` tested only the route's shell/md-cli fidelity, now moot.
3. **Tests pin the new behaviour; TRACE matches.** New rows in `crates/mr-cli/tests/jf8_f_a2.rs` assert exit 1, exact head text with left-out and declared seats, absence of every route token, and no card printed; non-tautological across the 9 mixed fixtures plus the DEAD and C-2 binding fixtures. Re-pinned rows (jf8_e_pr69 (4)/(5), jf8_pr63_2, jf8_e_pr67_10, m9_guard `every_error`) still assert the refusal and that full/TLV-less md1s still issue. The 3 new and 6 renamed rows are in TRACE (lines 5452-5460, 5517-5522); `all.rs` lists `jf8_f_a2`. Ran at 94b98e16 in a worktree under /home/claude (removed): `cargo test --locked` (nextest not installed in the cloud) cli_tests filtered to jf8_f_a2, jf8_e_pr69, jf8_pr63_2, jf8_e_pr67_10, m13b_fold_r10, jf6_, jf8_f_pr71, jf8_b_advice: 254 passed, 0 failed; codec_tests m9_guard: 89 passed.
4. **B2 I-1 is fixed.** `design/FOLLOWUPS.md` has `mr-fold-h-seat-advice-simplified` (about line 1539), Status `open`, Tier `v0.1-blocker`, recording the ruling, the r262 M-1 residue, and the spec thread's fold H as Companion. Every cited ID resolves (`mr-jf8-final-a-spec-items`, `mr-pr70-prescription-spec-items`, `mr-spec-pr69/70/71-build-items`, `mr-pr70-prescription-m1..n1`, `mr-pr71-prescription-m1..n2`); superseded entries point back; A2/B2 report files exist.
5. **Manual matches.** Toolkit `docs/manual/src/40-cli-reference/45-mr.md:3021-3031` quotes both refusals word for word against the new `#[error]` / `why` texts (minus the `mr: ` prefix, as elsewhere); the FP_0 gloss is gone.
6. **No regression found.** The `Fingerprint`/`Xpub` imports in upgrade.rs remain used; clippy reported clean.

5 Minor items (not raised): misplaced doc comment (error.rs:3661, `seats_list` doc now on `declared_list`); wording in the unreachable empty-`declared` branch; stale "branch followed" comment in `jf8_e_pr69_4_mistyped_record…`; Status line on `mr-spec-pr69-build-items` not updated for (4)/(5); m1-m3 entries listed as superseded but still marked open.
