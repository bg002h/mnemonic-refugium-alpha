# W-14 stage 2 build, stop 1: a stage 1 test pins the corpus bytes that step 1's corpus re-derive changes

Implementer: Sonnet 5.5, xhigh. Branch `build/w14-stage2`, head at the stop:
GREEN 1 `71b20944` (RED 1 `3c7e4695`, golden 1 `d8ac5732`).

## Step and rule

Step 1 (items 7 and 8), the golden 1 commit and GREEN 1. Plan §11 (L1785):
"A test outside §6's step list fails after a GREEN"; the brief's stop rule
("a row that fails for a reason the plan does not give").

## What fails

`mr-codec::codec_tests w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less`
(`crates/mr-codec/tests/w14s1_codec.rs` L718-L770, stage 1's test). Its text:
every file of `crates/mr-codec/tests/vectors/` but the 8 names in its `EXCEPT`
list (the four horizon vectors, the floor-flag vector, `manifest.json`,
`fold_i_identity.json`, `fold_j1_identity.json`) is "byte-identical to its file
at the base `96fcc847`": 435 files, hashed as `name + "\n" + bytes`, one
SHA-256 `BASE = 1cf99298a4d45e3d769c4802db383509488255c52ac04f18676ebfb04d23aadb`.

Measured at GREEN 1 (`cargo nextest run --workspace --all-targets --all-features`,
4,367 run, 4,366 passed, 1 failed):

    thread 'w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less' panicked at
    crates/mr-codec/tests/w14s1_codec.rs:757:5:
      left: "18c4b3c356620554ffd8276edd800d17743a2a9d5144c0992bb9881d2cdc7ec1"
     right: "1cf99298a4d45e3d769c4802db383509488255c52ac04f18676ebfb04d23aadb"

It passes at RED 1 (`3c7e4695`) and at the master base, fails from golden 1
(`d8ac5732`) on. Cause: golden 1 runs `mr vectors --out
crates/mr-codec/tests/vectors` (plan D5, L172-L176: "the committed corpus ... is
re-derived with `mr vectors --out` from the GREEN's code ... at steps 1, 2, 3
and 4 only"; spec §11.2 *Tests that change* L35401: the three corpus tests "pass
once the committed corpus is re-derived (`mr vectors --out`)"). At step 1 five
corpus files change, each only by a date band (tag b) or the suggested-delta
text (tag d), all verified in golden 1's message:
`m10a_kit_vec_hot_branch_after1300000.json`,
`m9_guard_vec_ownwallet_exact_decision.json`,
`m9_guard_vec_ownwallet_narrow_interval.json`,
`m9_guard_vec_separator_fixtures.json`, `m9_guard_vec_transposed_units.json`
(`git diff --stat 3c7e4695 d8ac5732 -- crates/mr-codec/tests/vectors`: 5 files,
10 insertions, 10 deletions). Those five are in the test's 435.

## Why nobody saw it

The test is not in plan §6's table (182 tests) nor the batch-3 list, nor in
the spec's §11.2 list, and the `stage2probe.py` probes do not re-derive the
corpus, so step 0's re-measure (probes d, b2, k, t2, c2, p: 24, 95, 42, 22, 24,
4, as the plan says) cannot reach it. It will fail again at every step whose
golden re-derives the corpus (plan D5: steps 1, 2, 3 and 4), each time with the
files that step changes.

## The question

How does the build keep `w14s1_hdr_cards_unchanged_at_31_or_less` true while
the corpus is re-derived at steps 1 to 4 (and what does the plan do about the
other tests of that kind, if the architect finds one: this is the only one the
full suite shows at GREEN 1)?

## Options

- **(A) Extend `EXCEPT`** with each corpus file stage 2 changes (5 files at step
  1; the m10a refusal vectors at steps 2 and 4, the kit vectors at step 3), keep
  the "no card made before changes" claim for every file still in the set,
  re-measure `BASE` over the remaining files with `git show 96fcc847:<path>`
  (the test's own recipe), and move its `assert_eq!(names.len(), 435)` with it
  (430 at step 1). The test changes at each of steps 1 to 4, and joins §6's list
  (183 tests).
- **(B) Re-pin `BASE`** to the hash of all 435 files at the build head, step by
  step. Simplest to apply, but it no longer says "unchanged since the base".
- **(C) Hash only the card bytes** of each vector (the `strings`/`set_id`/
  `digest` fields) instead of whole files, so a text-only change does not move
  it. A rewrite of the test and a new `BASE`.
- **(D) Retire the test** (stage 1's claim, "a value of 31 or less writes the
  same 6 bits", is kept by `fj1_first_card_bytes_unchanged` and the identity
  vectors).

I recommend (A): it changes the test least, keeps its meaning for every file
that stage 2 does not touch, and each step's list is exactly the list of
changed vectors the golden commit's message already explains.

## State left

GREEN 1 is committed and pushed with this one test failing (stated in its
message). Nothing else is pending for step 1 except the answer. Resume at step
2 (RED 2) after applying the answer to this test and re-running the suite.
