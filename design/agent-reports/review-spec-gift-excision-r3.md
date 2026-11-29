# Review r3 (FINAL): spec PR 138 "excise gift", head c618bbba (Sonnet, medium)

Worktree mr-gift-excision-r3, branch review/gift-excision-r3, range fb3fbfcc..c618bbba.
Binary: `mr` built from this head with `cargo build --locked -p mr-cli` (own CARGO_TARGET_DIR;
crates/*/src is byte-identical to fb3fbfcc, only a test file differs), so every run below is
the pre-excision behaviour.

**Verdict: the excision is complete and correct in the spec text; one Important in Build impact
(the build cannot meet items 8 and 10 as written).**

## Machine checks run (all as printed)
- Every gift/birthday/recipient/giver hit in `crates/*/src` (not tests; handout.rs/render.rs hits
  are unrelated words) lies inside a line cite of §14 Build impact: script over all citations, 0 misses.
- Every gift/birthday hit in `crates/*/tests` lies in a function named in *Tests that change*
  (deleted 18, rewritten 29, fixtures 68 names + 2 file-level items = 70); file-level hits
  (w14s2_fixed_advice.rs:18, api.rs:22) are the "file-level items". All 18+29+68 names exist as
  `fn` at this head; the 3 renamed old names are gone, as intended.
- Toolkit manual 45-mr.md at 368ec33a: every gift/birthday line (32-33, 2871 ... 7559) is inside a
  line cite of Build impact (11).
- refugium-wallet (main, pin eddde265): no gift use; no downstream break.
- CI `trace` workflow steps run locally: test_trace_quote_check, test_trace_runs_check,
  test_w14s2_fixed_spec, check-w14s2-fixed-spec, test_w14s2_fixed_inventory, w14s2-fixed-inventory,
  trace-quote-check, trace-runs-check: all exit 0; `bash -n scripts/gate-w14s2-fixed.sh` ok;
  `w14s2-plan/check.py --self-test`, `w14s2-plan/inventory.py`, `test_inventory.py` (20 tests) ok.
- Fixtures the spec prints (create-input table, post-excision-equivalent, signet Q seeds):
  - `bob=heir:H` on the FIXED `or_d` fixture: exit 0 (card bytes do not depend on the role token).
  - Seatless creator: `--role alice=creator --role bob=cosigner:A --accept-creator-cannot-spend`
    on `wsh(and_v(v:pk(@0),after(1260000)))` with `--seeds A`: exit 0, then `mr member ... --for-spend`
    exit 0 and prints the same "DESTINATION is an address of a wallet of your own ... as an heir
    spending after the owner" text as the `bob=gift:A` run (the renamed row's assertion holds).
  - Same card with `bob=heir:A`: exit 1 "heir bob's kit would hold every seat" (D2 reachability
    confirmed: no override; spec L16006 says the flag admits no such role).
  - Heir plus cosigner for one person (`--role bob=heir:H --role bob=cosigner:A`): exit 0 (the
    §5c example).
  - `w14s2_plan_timing`'s `wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))`
    with `--delta-blocks 52560 --preset none`, `bob=heir:H`: exit 0.
  - Unknown role (`bob=bogus:B`): last stderr line is the positional form; unknown-role refusal
    precedes the tip/slot checks. The post-excision wording (no "gift") could not be run here.
- `bash scripts/gate-w14s2-plan-spec.sh`: prints rows 17 / catalogue 6 / build_items 4, trace
  checks 0 new, then exits 1 at line 13 (see M-2).

## Findings

### I-1 [original PR text, Build impact 8 and 10] the build cannot make `scripts/w14s2-plan/` pass as specified
SPEC L36678-36684 (item 8: "`scripts/gate-w14s2-plan.sh` and `scripts/w14s2-plan/` pass as at this
PR's head") and L36689-36693 (item 10: the json "hold[s] this section's texts"); FOLLOWUPS
`gift-excision-build-impact` (8) and (10).
`design/w14s2-plan-existing-tests.json` has 127 "preserve" rows, each pinned by `body_sha256`,
and holds 17 of the 18 deleted tests (all but `w14s2_plan_gift_never`) and about 99 of the
rewritten/fixture tests. `scripts/w14s2-plan/inventory.py` requires `len(records) == 127` (L226),
`len(wanted) == 127` (L286, L359), and `test_inventory.py` asserts 127 (L74, L187, L188, L220);
L240 fails "preserved test body changed" for any edited body and "missing/ambiguous existing test"
for a deleted one. Failure, reproduced in a scratch worktree: deleting the 17 rows (110 remain) and
running `python3 -I scripts/w14s2-plan/inventory.py` prints `FAIL: expected127 preservation owners`.
So a builder who deletes the tests and edits the bodies as §14 orders gets a red gate that item 8
says must pass "as at this PR's head" (i.e. with these scripts unchanged), and the spec does not
say whether to delete rows, recompute hashes, or change the constant. That is an "implementer
must choose" gap. Not a design question: the answer is mechanical.
Fix text (verified in the scratch worktree: with the 17 rows removed and 127 -> 110 at the six
places, `inventory.py` prints preserved_tests 110 and `test_inventory.py` runs 20 tests OK; the
hash recompute was not run):
> Replace Build impact 8's clause "`scripts/gate-w14s2-plan.sh` and `scripts/w14s2-plan/` pass as
> at this PR's head" with "`scripts/gate-w14s2-plan.sh` passes after item 10's inventory edit".
> Append to item 10: "`design/w14s2-plan-existing-tests.json`: delete the 17 rows of the
> deleted tests (127 rows become 110) and recompute `body_sha256` of every remaining row whose
> test body the build changed (the sha256 of the function text `scripts/w14s2-plan/inventory.py`
> reads); `scripts/w14s2-plan/inventory.py` L226, L286 and L359 and
> `scripts/w14s2-plan/test_inventory.py` L74, L187, L188 and L220 read 110 for 127;
> `python3 -I scripts/w14s2-plan/inventory.py` and `python3 -I scripts/w14s2-plan/test_inventory.py`
> exit 0."
Mirror it in FOLLOWUPS (8) and (10). Not run: `gate-w14s2-plan.sh` itself (needs nextest and a
build of the whole plan suite).

### M-1 "G12's heir form" has no live definition
SPEC L36470, L36618 and L36441 name "G12" and "G12's heir form", but this PR deletes the only
place that labelled the text (the gift bullet's "**G12**"); the label survives only in the void
§11.2 (L35154, L35209, L35547). The heir text is still in §5c (the spends-today text), so a
builder can find it, but the label is dangling. Fix: at L36618 write "maps `HeirSpendsToday` to
§5c's heir spends-today text only (formerly G12's heir form)".

### M-2 `scripts/gate-w14s2-plan-spec.sh` fails at line 13, before and after this PR
`git diff --quiet 5b9a17bb... -- crates ...` is non-empty at fb3fbfcc already (the plan build
merged after that base), so the "committed specification gate" that SPEC_w14_stage2_plan_analysis.md
cites ("It checks 17 row bindings/6 catalogue variants ...") exits 1 on master. Pre-existing, not
caused by PR 138; the 17/6 counts the PR edits do print before the failure. File against the plan
stage owner; no fold needed here.

### N-1 Leftover gift names in tooling and plan notes
`design/w14-tools/giftband.py`, `counts.py`, `stage2probe.py`, `design/PLAN_build_w14-stage2*.md`,
`design/PLAN_build_w14-stage2-coverage.tsv` (read by `scripts/plan-gate-w14-stage2.sh`), `design/HANDOFF_w14.md`
still name gift. Item 7 voids the design note, E62 and WORDING_REVIEW but not these. No CI step
runs them; historical. A one-line "void (E63)" note in item 7 would close the grep.

## Advice lens
New or changed advice texts: W-LOUD why, `--accept-creator-cannot-spend` help, privacy note, the
unknown-role text, `--heir-card` refusals, FIXED item and its §7a sentence, the closing-checklist
opening. Followed literally in each reachable case (creator seatless with `cosigner:A`, heir with
the every-seat refusal, one name in heir + cosigner roles): none names a gift, a wrong seat
binding or an unrunnable command. The `--role` synopsis `executor:<seeds>` matches the grammar
(`NAME=executor` stays listed separately).

## Provenance
Previous round's fix commits (r2's FOLLOWUPS lines by the controller, Opus; r1 fold by Haiku, high):
0 of these findings came from them. I-1 and M-1 come from the original author's §14 text; M-2 and
N-1 are pre-existing.

Not run: full workspace suite, `gate-w14s2-plan.sh`, any post-excision binary.

0 C / 1 I / 2 M / 1 N
