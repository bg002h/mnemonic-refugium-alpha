### 3.4 The plan-owned edits (this PR's first commit)

The spec is frozen at `c2a004aa` (RULES "Thrash breaker": reviews r1 to r3
each yielded Importants that were text defects). Review r3
(`design/agent-reports/batch-2-spec-r3.md`, 0C/3I/3M/0N) is not folded by
a spec round: this PR's first commit applies its three Importants with
the reviewer's fix texts, each re-measured on the author's build (the
measured value wins), written by `design/plan-b2-parts/planowned.py`
(each anchor asserted once). The build reads them as part of its base.

- **r3 I-1** (AT4's `--seeds` clause): spec §5d AT4 reads "leaving
  `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no
  seed, or only seeds with a passphrase, below) and `--keys` out when it
  holds no plate and no record"; the same in WORDING B2-W6 (its citation
  gains "r3 I-1"); TRACE `p13s_at4_text` and `p13s_at4_seedless_runs`
  re-quoted; `p13s_at4_passphrase_runs` gains the PPC RED; errata E60 item
  4 records the change; Build impact (4) is unchanged (`at4` prints the
  spec's text). **Re-measured:** {{I1MEASURE}}
- **r3 I-2** (§12 *Tests that change*, item 4): `fj1_add_at4_runs` and
  `fj1_add_hot_parent_seat_unused` added, each `lacks(X, "HOT_RECORD")` on
  a line without the hot seat becoming `lacks(X, "\"HOT_RECORD\" ")` and
  `lacks(X, "HOT_RECORD the ")`. **Re-measured:** {{I2MEASURE}}
- **r3 I-3** (§12 *Tests that change*, items 5 and 9; Build impact (5) and
  (9)): `fj1_kit_helper_at53_runs` (through `at53_helper`);
  `fj3_kit_outputs_gain_only_j3_lines`, decided as the brief asks (D4: the
  recorded hashes of `fj3_base/kits.json` are test data, updated; Build
  impact (5) says so, and that no guard code changes); Build impact (9)'s
  pointer formatted from `error::SEAT_KEY_POINTER`, and *Tests that change*
  item 9 names `fi_every_printed_pointer_names_a_section` as unchanged.
  **Re-measured:** {{I3MEASURE}}
- **§12 *Status***: "review r3 (0C/3I/3M/0N): frozen at `c2a004aa` (the
  thrash breaker), its three Importants applied by the build plan's
  plan-owned edits …; built by `design/PLAN_build_batch-2.md`".
- **FOLLOWUPS**: the new entry `mr-batch-2-spec-r3-deferred-minors` (status
  `deferred-minor`; r3 M-1, M-2, M-3, each title with its id; r3's three
  Importants `closed` by that commit) and the **Dispositions** lines of
  the r1, r2 and r3 entries (§3.3).
- **`ci/code-docs-exempt.txt`** (this plan's commit, the second): two
  lines, `# Not run by CI: mr-batch-2's plan-assembly scripts.` and
  `^design/plan-b2-parts/`, as W-14 stage 1 exempted
  `design/plan-w14s1-parts/`. Without them CI's `decide` job fails its
  step "No code names a docs file" (`ci/code-docs-check.sh`) on
  `design/plan-b2-parts/planowned.py`, which names the FOLLOWUPS file; no
  CI step runs that directory. Step 7.2 runs the `decide` job's five
  checks.

Measured after the edits, on the base: `trace-quote-check.py` "{{OWNEDQUOTE}}"
and `trace-runs-check.py` "{{OWNEDRUNS}}", both exit 0.
