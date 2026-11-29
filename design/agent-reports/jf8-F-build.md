# JF8 Part F build: spec PR 70 and PR 71

This is the implementer's report. It covers branch `jf8m` (worktree `mnemonic-refugium-jf8m`), base `17c9a9ce` (the JF8 build through spec PRs 67 and 69, with master's spec PRs 70 and 71 merged). Nothing was pushed.

**Scope.** The brief scoped the build to Importants and numbered Build impact items, with no Minors or Nits. Partway through, the coordinator passed on a binding owner ruling: "Simplify first" (2026-10-07 01:37 UTC), with only the refusals approved at 01:52 UTC. Spec fold H will replace `mr`'s case-by-case key-to-seat advice with one plain refusal and one documented procedure. Under that ruling:

- every new or changed refusal, check and exit code is built;
- a new refusal gets a plain message: the seat and the reason;
- items that are only remedy text are not built and are recorded as `superseded-by-fold-H`. This covers md routes, two-branch texts, "bind it" hints, the "names the readings" text, and binding sentences.

By then the full texts had already been built (RED `3be2dfc7`, GREEN `0a22d953`). The scope change reverted them: RED `1307d5de`, GREEN `d8afc2e7`. The source at `d8afc2e7` is `17c9a9ce`'s plus 81 lines in four files.

## Commits

Refugium (`jf8m`):

| sha | what |
|---|---|
| `3be2dfc7` | RED (full texts): `jf8_f_pr70.rs` (24 rows), `jf8_f_pr71.rs` (16 rows) |
| `0a22d953` | GREEN (full texts), superseded by the next two |
| `a5c76f41` | records: rule 4 `owed-to-build` lines (`mr-spec-pr70-build-items`, `mr-spec-pr71-build-items`); the PR 71 check's M-1 to M-4, N-1, N-2 and the PR 70 check's M-1 to M-3, N-1 filed |
| `1307d5de` | scope change RED: rows rewritten to pin refusals (13 + 7); the `jf8_e_pr69_5` lead re-pin undone |
| `d8afc2e7` | scope change GREEN: the texts reverted; the plain seed refusal and the `00000000` letter rule |
| `48764a98` | docs: TRACE "JF8 Part F", errata E58 "Part F: spec PR 70 build" and "Part F: spec PR 71 build" |
| `e15525b6` | records: the rule 4 lines closed (GREEN `d8afc2e7`, or superseded); the FOLLOWUPS closures |
| this report's commit | the report |

Toolkit (`claude/project-thread-o0042a`, worktree `tk-worktrees/jf7i`): `a84e8538`, the `45-mr.md` lockstep for the two refusals (base `b850c76d`).

## Counts

- Final gate (`mr-gate`, at `e15525b6`): fmt 0, nextest 0 (3434 run, 3434 passed, 31 skipped), doctest 0, clippy 0, rustdoc 0, vendor 0.
- Full no-tools run (`MR_TEST_MD_BIN=/nonexistent/md MR_TEST_MK_BIN=/nonexistent/mk cargo nextest run --locked --workspace`): 3434 run, 3434 passed, 31 skipped.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): 31 run, 31 passed. This held at `0a22d953`, at `d8afc2e7` and at `e15525b6`.
- `python3 scripts/trace-quote-check.py`:
  - 3373 rows with a Quote column: 2758 quote spec text, 615 cite none;
  - 188 pieces allowlisted, 0 new, 0 stale, 0 unparsed;
  - the allowlist is unchanged.
- TRACE:
  - 20 new rows (all CLI, P 20), none renamed or removed;
  - JF8 261 to 281, Total 2,733 to 2,753 (P 1,129 to 1,149), re-summed by script;
  - 290 `jf8_` test fns, each a TRACE row;
  - the Part F rows run by exact name: 20 run, 20 passed.
- Vectors: `mr vectors --out DIR` then `diff -r` gives 438 files, no difference. Nothing was re-pinned.
- Snapshots: none moved.
- Toolkit `make lint` (MR_BIN refugium `e15525b6`, md 0.20.3, ms 0.20.1, mk 0.13.0): exit 0, OK.

## RED evidence

**The final rows.** The final rows (`1307d5de`) were run against the base source `17c9a9ce`, in a scratch worktree with its own `CARGO_TARGET_DIR`; both were removed afterwards. 20 rows ran:

- **8 failed, each for its own reason:**
  - the 6 seed rows: the base issued, exit 0, the wrong card (`code(o, 1)`, line 212);
  - the 2 `00000000` letter rows: the base refused (`code(o, 0)`).
- **12 passed**, as guards of refusals and issues already true:
  - the C-1, C-2, M-4 and r272 inputs, refused as given and as bound;
  - the honest bound reruns;
  - a declared `00000000` with its seed;
  - the TLV-less md1;
  - real equal fingerprints still refused;
  - U1 and U2.

**The same rows against the full-text GREEN `0a22d953`.** 7 failed: 6 on the plain message's words, and `jf8_e_pr69_5` on the lead.

**The first RED `3be2dfc7`.** 41 run: 37 failed for their own reasons and 4 passed as guards. Those rows are superseded by the rewrite.

## Items

### Spec PR 70

| Item | Status | Where |
|---|---|---|
| (1) I-1: `upgrade` refuses a seed that disproves the md1's fingerprint | **built** `d8afc2e7`, plain message | `uprun.rs` `seed_check` (from new `CreateLetters::by_seed`), called in `create.rs` after `create_letters`; new `Error::SeedDisprovesMd1Fingerprint` (in `m9_guard` `every_error`): "seat @\<i\>: the md1 card declares master fingerprint \<C\> for it, but seed \<n\>, which derives its key, has \<F\>", exit 1, at the lowest seat, keyed or not, the r265 I-1 cases included |
| (1) r269 I-1: the letter check never compares `00000000` | **built** `d8afc2e7` | `seating.rs` `create_letters`, in `create` and `upgrade` |
| (1) md route, binding ending, TLV-less warning in `create`'s text | superseded-by-fold-H | the warning keeps its text as built |
| (1) r265 I-2 / r266 I-2 hot-seat texts | superseded-by-fold-H | refusal as built |
| (1) r266 I-1 `SeedKeyOtherPath` two branches | superseded-by-fold-H | refusal as built |
| (1) r268 I-1 letter md1 form | superseded-by-fold-H | refusal as built |
| (1) r268 I-2, r269 I-2, r270 I-1 check (f) md1 forms | superseded-by-fold-H | refusals as built |
| (2) I-2, r267 I-1: the unkeyed binding's tail and the swap text | superseded-by-fold-H | the binding check as built (rows U1, U2) |
| (3) | none: confirmed | |

### Spec PR 71

| Item | Status |
|---|---|
| (1) the "… is another key" readings | superseded-by-fold-H; the xpub check refusal is as built and pinned by the C-1/C-2 rows |
| (2) check (f)'s binding sentence | superseded-by-fold-H |
| (3) the letter form's binding sentence | superseded-by-fold-H |
| (4) `SeedKeyOtherPath`'s binding sentence | superseded-by-fold-H |
| (5) the swap text's binding | superseded-by-fold-H |
| (6) the mixed-md1 sentence and lead | superseded-by-fold-H; the refusal and its text as built |
| (7) R7-21 "Keyed seats only" | none, as built: confirmed (`jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats` passes at `e15525b6`) |

## Printed commands run, and their outcomes

The new refusal prints no command, so there is nothing new to run. Each row pins the exit code and the seat and reason words.

**C-1, C-2 and the related prescription-check cases** (all exit 1, no card):

- **C-1**: the hot child's key on cold @1 at `m/48'/1'/1'/2'`, G `0b99c50a` declared at both seats, a record run in the `up_record` shape. Tested with the hot seat keyed and unkeyed (the unkeyed run with the wallet's witness).
  - As given: refused by check (f), naming `0b99c50a` and seat @1.
  - Re-encoded with Bob's `bb5fc9ca`, Bob's record bound `@1=`: refused, "`@1`: the md1 card carries this seat's xpub, and record 1 is another key".
- **C-2**: @1 keyed with seed A's key, `472e815c` at both seats, `--seat-map A,B`, no seeds.
  - As given: refused by the letter check (seats @0 and @1).
  - Re-encoded with `bb5fc9ca`, both records bound: refused at @1, "… record 2 is another key".
- **M-4 shape**: seed A's key at `m/48'/1'/5'/2'`, seed A given.
  - As given: refused, "has seat @1's fingerprint".
  - Re-encoded and bound: refused, "… is another key".
- **r272 I-1** (C-2 on a mixed 2-of-3):
  - As given: refused at admission, naming seat @2.
  - With `bb5fc9ca` typed over @1's fingerprint, Bob's and Carol's records bound: refused, "… record 1 is another key".

**Guards, exit 0:**

- a right md1 with the holders' records bound (both shapes);
- the honest md1 with seed A.

**Known residue.** A re-encoded md1 rerun without the `@1=` binding still issues the wrong card, because a keyed seat with no seed and no binding is checked by nothing (r262 M-1). No printed text now leads there, and fold H's procedure states the binding.

Under the first, full-text GREEN (`0a22d953`, reverted), every printed md route was also run with md-cli 0.20.3 through sh, bash, zsh and fish, and in-process. Each re-encoded md1 issued, or the bound rerun was refused, as PR 71 intended.

## Sibling sweep

**The seed refusal.**
- Changed: `upgrade` only.
- Ruled out: `verify`, `member`, `address` and `export`, which keep §5c's own text, since the spec is unchanged there; and `create`, which has no md1 and keeps its warning.

**The `00000000` letter rule.**
- Changed: `create_letters`, shared by `create`, `upgrade` and the record run's pre-pass.
- Ruled out: the read verbs, which take letters from the card and run no such check.

**The xpub check, the binding check, check (f), the hot-seat check, `SeedKeyOtherPath` and the mixed refusal.** Unchanged: as built, with their texts superseded.

## FOLLOWUPS

- **Rule 4 lines** (`a5c76f41` opened them as `owed-to-build`; `e15525b6` closed them):
  - `mr-spec-pr70-build-items`: (1)'s refusals are `resolved d8afc2e7` and its texts superseded; (2) is superseded; (3) has no build.
  - `mr-spec-pr71-build-items`: (1) to (6) are superseded; (7) is confirmed.
- **Closed:**
  - `mr-jf8-final-a-spec-items`: resolved `d8afc2e7` for its refusals, its texts superseded;
  - `mr-pr70-prescription-spec-items`: superseded;
  - `mr-jf8-b-spec-pr63-thread-items`, `mr-jf8-b-advice-thread-items`, `mr-jf8-c-spec-pr64-thread-items` and `mr-pr67-prescription-m1`: resolved `50d8f5a9`, as their "close with this build" entries say;
  - `mr-jf8-d-r3-nits`: N-2 noted as resolved; N-1 stays open (carried).
- **Filed:**
  - the PR 71 check's M-1 to M-4, N-1 and N-2, as `superseded-by-fold-H` (they concern text this build does not print);
  - the PR 70 check's M-1 to M-3 as open deferred-minor, and its N-1 as superseded. That entry had deferred these inside itself, so they were split out before it closed.
- Every other deferred-minor or deferred-nit entry is left open.

## Not done

- Every remedy-text item of PR 70 and PR 71, by the owner's ruling. It is `superseded-by-fold-H` in FOLLOWUPS and E58.
- No whole-diff review of Part F was run; the brief did not ask for one.
- dash is not installed on this host. Under the reverted full-text build the md routes ran under sh (bash), bash, zsh and fish. The final build prints no command.
- The second RED scratch worktree was removed with `git worktree remove --force`, because its tree held the base source checked out over the RED tests.
