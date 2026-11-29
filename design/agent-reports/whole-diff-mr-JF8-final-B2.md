# Whole-diff review: journey round 8, final review round 2, lens B

- **Reviewer:** independent adversarial whole-diff reviewer (lens B: spec conformance, tests, TRACE, FOLLOWUPS, the manual).
- **Refugium:** `claude/project-thread-o0042a` at `36f0d122`. Whole diff `origin/master...HEAD`; new since round 1: `d8d97828..HEAD` (JF8 Part F: RED `1307d5de`, GREEN `d8afc2e7`, docs `48764a98`, records `e15525b6`, report `36f0d122`).
- **Toolkit:** `claude/project-thread-o0042a` at `a84e8538`, `docs/manual/src/40-cli-reference/45-mr.md` against `origin/master` (Part F's change: `b850c76d..a84e8538`).
- **Spec:** `design/SPEC_refugium_mr1.md` at `origin/master` `cac9fa0b` (spec PRs 70 and 71). HEAD's copy is identical.
- **Scope rule applied:** under the owner's "Simplify first" ruling, missing remedy text is not a finding. Only refusals, checks and exit codes were held to the spec.

**Result: 0 Critical / 1 Important.**

## What was checked

1. **Refusals, checks and exit codes of PR 70 and PR 71, against the spec text** (§5c *A seed that disproves a declared fingerprint*, L10796-10867; §7 `upgrade`, L20586-20592 and the hot seat, L20593-20640; §5c *Checking the letters*).
   - **PR 70 (1) I-1 / r265 I-1, built.** `uprun::seed_check` runs after `create_letters`, before any card line. It uses `CreateLetters::by_seed`: seeds that derive the seat's key (same key and chain code), with derived children excluded. It covers keyed and unkeyed seats, skips `00000000` on either side and skips the hot seat (left to `hot_seat_check`, which already refuses a keyed hot seat's wrong declared F, `uprun.rs` L580-585). It refuses at the lowest stored seat with exit 1. Seat indices are in stored order: `seats` is built in stored order and `md1.fingerprint(i)` is stored. A fingerprint the md1 declares for another seat is compared too. The new `Error::SeedDisprovesMd1Fingerprint` is listed in `m9_guard` `every_error`.
   - **r269 I-1, built.** The `create_letters` pair loop never compares `00000000`. The loop is shared by `create`, `upgrade` and the record pre-pass.
   - **The other refusals PR 70 and PR 71 touch already exist as built.** These are r265 I-2 and r266 I-2 (hot seat), r266 I-1 (`SeedKeyOtherPath`), r268 I-1 (letter), r268 I-2, r269 I-2 and r270 I-1 (check (f)), PR 70 (2) (unkeyed binding), and PR 71 (1)-(6) (the xpub check and the mixed-md1 admission). Every new text in them is remedy text. Each is recorded `superseded-by-fold-H`, item by item, in `mr-spec-pr70-build-items` and `mr-spec-pr71-build-items`, and in errata E58 Part F. PR 70 (3) and PR 71 (7) are confirmed as needing no build. **No item was dropped silently.**
2. **Tests and mutation.** Each mutation was run on `cli_tests -- jf8_f_pr7`, and the tree was restored afterwards:
   - M1 (the `seed_check` call removed) killed all 6 seed rows.
   - M2 (the `00000000` skip in the letter loop removed) killed both `zero` letter rows, `create` and `upgrade`.
   - M3 (`c == zero` dropped from `seed_check`) killed `jf8_f_pr70_1_zero_declared_seat_with_its_seed_issues`.
   - Base: 20/20 pass.
   - The PR 71 rows are guards. They pin that the C-1, C-2, M-4 and r272 inputs are refused as given and as bound. This matches their stated purpose.
3. **TRACE.**
   - All 20 rows name existing functions, each exactly once, and all 20 `jf8_f_pr7*` functions have a row.
   - The phase columns and the Total sum: 2753 / 99 / 1149 / 125 / 524 / 226 / 215 / 415, checked by script.
   - `python3 scripts/trace-quote-check.py`: rc 0, 0 new, 0 stale, 0 unparsed. The allowlist is unchanged.
   - The section preamble marks the section as "no remedy text … which fold H supersedes". The row that pins the plain text says so.
4. **Manual.**
   - `45-mr.md` (toolkit `a84e8538`) quotes the new refusal exactly as `error.rs` prints it ("seat @\<i\>: the md1 card declares master fingerprint \<C\> for it, but seed \<n\>, which derives its key, has \<F\>"). It states exit 1, the lowest seat, keyed or not, the other seat's fingerprint compared too, and the TLV-less md1 warned, not refused.
   - It adds the `00000000` letter rule for `create` and `upgrade`.
   - None of the reverted full texts (`0a22d953`) reached the manual. A grep for "then give seat", "which the md1 declares for seat" and "two seats one letter" finds nothing. The one "re-encode it, giving" is PR 69 (4)'s keyed-binding text, which mr prints as built in Part E.
5. **FOLLOWUPS.** Closures:
   - `mr-jf8-final-a-spec-items` and `mr-spec-pr70-build-items` are closed for their refusals at `d8afc2e7` and are really built (item 1 above).
   - `mr-pr70-prescription-spec-items` and `mr-spec-pr71-build-items` (1)-(6) are superseded.
   - Four entries are closed at `50d8f5a9`, as their "close with this build" lines say.
   - `mr-jf8-d-r3-nits` N-2 is noted resolved, and N-1 stays open.
   - See I-1 for the gap.
6. **Regression run.**
   - `cargo-nextest` is not installed on this host, so the fallback `cargo test --locked --workspace --no-fail-fast` was used, debug profile (opt-level 2), with `target/` in the repo, not under `/tmp`. Output was captured once to a file.
   - Result: exit 0, 3435 passed, 0 failed, 31 ignored (the Core rows).

## Important

### I-1: no open entry owns spec fold H; two `v0.1-blocker` entries are closed into it

**Where**

- `design/FOLLOWUPS.md` L1322 (`mr-jf8-final-a-spec-items`, Tier `v0.1-blocker`, closed "every remedy text `superseded-by-fold-H`").
- L1333 (`mr-pr70-prescription-spec-items`, Tier `v0.1-blocker`, Status `superseded-by-fold-H`).
- L1516-1535 (`mr-spec-pr70-build-items`, `mr-spec-pr71-build-items`).
- Errata E58 "Part F: spec PR 71 build", last paragraph: "fold H's procedure is to state the binding".

**Problem**

- Every remedy-text item of two `v0.1-blocker` entries is closed as `superseded-by-fold-H`.
- No FOLLOWUPS entry tracks fold H itself (a grep for "fold H" finds only the superseded statuses), nor does the spec or the plan. Nothing open records that fold H, and its build, is owed before v0.1.
- The obligations that leave the tracker include more than text:
  - The known residue. E58 and the build report say a re-encoded md1 rerun without the `@1=` binding still issues the wrong card that C-1 and C-2 found, because a keyed seat with no seed and no binding is checked by nothing (r262 M-1). Their only answer is "fold H's procedure states the binding".
  - The spec's §5c and §7 texts still read "*default*, not yet built" for every superseded item.

**Failure scenario**

1. PR 66 merges.
2. A v0.1 readiness check runs over the open `v0.1-blocker` lines in FOLLOWUPS.
3. Neither the C-1/C-2 wrong-card residue nor the owed fold H appears.
4. v0.1 is cut with the spec still prescribing remedy texts mr does not print, and with no procedure documented for the unchecked keyed seat.
5. A user then reaches the C-2 wrong card by re-encoding an md1 with a fingerprint taken from the believed holder's signer and rerunning without a binding. mr issues, exit 0, a card whose fingerprint at that seat no signer holding the key matches.

**Fix**

- File one open entry, for example `mr-fold-h-key-to-seat-procedure`:
  - Tier `v0.1-blocker`, owner: the spec thread, then the fix-list build.
  - "What": spec fold H (the plain refusal and one documented procedure, replacing the superseded texts of PR 69 to PR 71 in §5c and §7 `upgrade`), and its build.
  - It must cover the residue: a keyed seat with no seed and no binding is checked by nothing (r262 M-1, E58 Part F), so the procedure states the binding.
  - It must also cover the spec's "not yet built" texts that fold H removes.
- Point the four closed or superseded entries' Status lines at it, so the `v0.1-blocker` obligation is carried, not dropped.
- This is a records-only change: no code, no TRACE, no manual.

## Counts

| Severity | Count |
|---|---|
| Critical | 0 |
| Important | 1 |
