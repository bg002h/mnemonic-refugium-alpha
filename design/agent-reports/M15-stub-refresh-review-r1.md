# M15 stub refresh review r1 (b0c23bca, branch m15-cc-name-hash)

Question: does b0c23bca refresh the selftest stubs and the coldcard_file comment to match mr's current output after spec PR 39, without weakening any test or adding a Critical or Important defect?

**Verdict: yes, with one false claim in the comments (0 Critical / 0 Important / 2 Minor / 2 Nit).**

## What I verified (proof run)

- **The new `addwait` stub matches real mr output.** I compared it with mr at HEAD (`/scratch/cargo-target/mr-head/debug/mr`) on q13-addwait (card.mr1, plates.txt, signet, `--height 193 --time 1791172651 --epoch 1 --slot 1 --lockup-slot --beyond-horizon`). I normalised fingerprints, xpubs and checksums and ran `diff` on the `policy template:`, `receive:` and `change:` lines: they are identical. The real output reads `wsh(andor(pk(@0/<6;7>/*),older(3),and_v(v:pkh(@1/<6;7>/*),after(1325536))))`, and the descriptor text has the same form with `/6/*` and `/7/*`. The `policy key` lines use the `'` form in both the stub and mr, and the descriptor uses `h` in both.
- **The rename did not change any test's meaning.** All 8 sites that moved to `tsugar` previously ran on the old `addwait` stub, which printed `and_v(v:older(3),1)` and `tv:older(3)`. Each one still asserts the same thing about the same text, because the `tsugar` stub output is byte-identical to the old `addwait` stub. No test that was about mr's real added wait was moved onto the legacy form. The one test whose name mentions the added wait is covered under m-2.
- **Mutation testing of `t_cc_file_added_wait_current_form`.** Each mutation ran on its own copy under `/scratch/m15-offline/rev-stub/m-*`, with a full selftest run each time. Script: `/scratch/m15-offline/rev-stub/mut-r1.sh`.

  | Mutation | Result | Notes |
  |---|---|---|
  | `desc_tv`: stub descriptor reverts to `tv:older(3)` | killed | 85/86 |
  | `card_keys`: `sugared_desc` keeps the card-form key, unswapped | killed | |
  | `drop_older`: the written file's `older(3)` becomes `older(1)` | killed | |
  | `use_policy_text`: `coldcard_file` writes the policy text in place of the sugared text | survives this test | Expected: the two texts are equivalent for this template. Three other tests kill it. |
  | `pol_and_v`: stub policy text reverts to `and_v(v:older(3),1)` | survives | 86/86. The output comes from the descriptor text, so the test does not see this. Acceptable. |
  | `wrong_after`: the written file's `after(1325536)` becomes `after(1)` | **survives** | 86/86. See n-1. |

  The test can fail, and it catches the regressions it targets.

## Minor

### m-1: two comments claim that mr can still print a typed template's `t:`/`l:`/`u:` as `and_v(X,1)`. At HEAD it cannot.

**Where:**
- `scripts/signet-rehearsal/run.sh:309-311`: "a policy text that spells a wrapper as and_v(X,1) (a typed template's t:/l:/u:) is refused"
- `scripts/signet-rehearsal/selftest.sh:59-61`: "a template whose policy text spells a wrapper with a bare 1 ... as a typed template with t:/l:/u: still can be"
- The commit message says the same.

**Why it is false:**
- Spec §5a "No bare `0` or `1` in any text `mr` writes" applies to every text mr writes. The renderer (`crates/mr-codec/src/tree.rs:465-472`, `wrapper_form` at 685-712) writes `and_v(X,1)` as `t:X` and `or_i(0,X)` as `l:X`.
- `crates/mr-cli/tests/pr39_no_bare.rs` `pr39_member_as_policy_sugared` asserts that `member --as policy` keeps `sln:older(144)`.

**Proof:** I created a signet card from the typed template `wsh(andor(pk(@0),tv:older(3),and_v(v:pkh(@1),after(1325536))))` with the q13 keys, `--preset none` and `--delta-blocks 65536`. The run script is `scratchpad/tv/run.sh`. `mr member --as policy` printed `policy template: wsh(andor(pk(@0/<0;1>/*),tv:older(3),and_v(v:pkh(@1/<0;1>/*),after(1325536))))` and `--as descriptor` printed the same `tv:older(3)`. No mr text at HEAD spells `and_v(X,1)`. The only bare constant mr can still write is one outside the sugared positions, such as `andor(X,0,Z)` or `u:0`, and that appears in both texts.

**Impact:**
- `tsugar` does not represent any output of mr at HEAD. It represents pre-PR-39 mr, or a synthetic defensive case.
- The comment tells a maintainer that the policy and descriptor texts can diverge on a typed template. That is the stated reason the descriptor-text path exists, so the comment misstates why the path is there.
- No result is wrong, and the tests stay valid as defensive tests of `coldcard_file`'s fallback and warning paths.

**Fix:** Describe `tsugar` as pre-PR-39 mr output, or as a synthetic case where the policy text has a bare 1 and the descriptor text is sugared, kept to exercise `coldcard_file`'s defensive paths. In `run.sh`, say that since PR 39 mr writes both texts sugared and with no bare `0`/`1` in the `t:`/`l:`/`u:`/`and_n` positions. Drop "(a typed template's t:/l:/u:)" and "still can be".

### m-2: `t_cc_file_added_wait_has_no_bare_01` no longer tests mr's added wait

**Where:** `scripts/signet-rehearsal/selftest.sh:635`, and the stale helper comment at `:676` (`cc_sugar_inputs() { # addwait policy and descriptor files`).

**Issue:** The test now runs on `tsugar` and asserts `tv:older(3)`. Its name still says "added wait", while the test that covers the real added wait is `t_cc_file_added_wait_current_form`. A reader of the results would think the first one covers mr's added wait.

**Fix:** Rename it to something like `t_cc_file_sugared_wrapper_has_no_bare_01`, and change the `:676` comment to say "tsugar".

## Nit

### n-1: the new test's assertion stops before `after(...)`

**Where:** `selftest.sh:758`. The `grep -qF` string ends at `tpubDB/<6;7>/*)`, so a wrong or missing deadline in the written file passes. The `wrong_after` mutation survives at 86/86.

**Fix:** Extend the string to `...tpubDB/<6;7>/*),after(1325536))))#`, or compare the whole line.

### n-2: "passes through unchanged" overstates

**Where:** `run.sh:312`. The keys are still swapped for their device-form records. Only the script structure is unchanged.

**Fix:** "passes through with only its keys swapped".

## Out of scope / not re-derived

bash -n; the selftest 86/86 baseline; the rename count of 8; the 270028 regeneration; the q13 Core idx0 match.
