plan-r3-b: 0C/0I/3M/1N

# W-14 stage 1 build plan, review r3 part B: run what you print

Reviewer: Opus, part B of the last (hybrid) round, brief
`coordinator/briefs/w14-stage1-plan-r3-hybrid.md` ("Common" and "B").
Plan `design/PLAN_build_w14-stage1.md` at `8569551e` (fold r2 `f550e730`).
Read-only in the plan worktree and the replay tree
`mr-w14s1-r3-ctl` (`d8378e54`, built `mr 0.1.0-dev (1599e6e9-dirty)`);
not replayed. Probes ran in a scratch worktree at `d8378e54`
(`/scratch/cache/w14s1-plan-r3-b/wt`, its own target), since removed.

**Result: 0 Critical, 0 Important.** Every command the built `mr` prints
for the stage-1 surfaces runs as printed with the right plate; every
step's Expected lines (steps 0 to 8) match the controller's replay log;
step 9's four blocks run as printed and keep the landing ruling. Three
Minors (text that disagrees with a run block or the log) and one Nit.

## B.1 Create-input table

Method. (a) Every backticked `mr <verb> …` span in `mr --help`, every
`mr <verb> --help` and all 27 `mr procedure` pages, flags checked against
the built clap (`--help` of that verb): **310 spans, 0 unknown flags**.
The same on the toolkit chapter after step 8
(`mt-w14s1-r3-ctl` `863b6513`, `45-mr.md`): **390 spans, 0 unknown
flags**; its AT28 carries the one-root clause verbatim (1 match).
(b) A scratch test (`zzb_probe`) built the fixtures RN, RA, RS, RNR, R3,
R3A, R3S, and the variants below, swept every `mr child …` span of their
stdout and stderr (132 spans), filled `MR1_CARD` with the card's strings,
and ran each with every root plate of the fixture.

| Printed command (source) | Fixture | Ran with | Exit, first line |
|---|---|---|---|
| T8 `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD` / `--letters E,F` (one per root) | R3 | FX3 / FX4 | 0 "this root makes letters B, C, D, G and H" / 0 "… E and F"; the other plate 2 |
| T8, `--letters B,D` / `--letters E,F` | RN / RNR | FX1 / FX4 | 0 / 0 (FX1 on RNR: 2) |
| root rehearsal line, per root | RN, R3, RNR | own plate | 0 each; other plate 2 |
| AT28 per root, no clause (`1:B,C,D,G,H` + `2:E,F`) | R3A | FX3, FX4 | 0, 0 (crossed: 2, 2) |
| AT28 one root (RN's 1 root), bare `B,D` / lone `1:B,D` | RA | FX1 | 0 / 0 (clause's "otherwise" applies) |
| AT28 one root, lone `1:B,D` on a successor | RS | FX1 | 0 (`--letters B`) |
| AT28 one root, bare union / lone `1:B,C,D,E,F,G,H` | R3A | FX3, FX4 | 2, 2 by design ("this root's mask does not list E"); the clause fires (R3's line: 2 roots) |
| clause followed: re-run with R3's line values | R3A bare, lone, `1:B,C,D,G,H` alone | create | 0 each; G31 "2 roots"; AT28 two commands, each 0 with its plate |
| clause followed, successor | R3S bare / lone 1: | create, then AT28 + rehearsal | 0; root 1 `--letters B,C,D,G,H` 0 with FX3 |
| AT28 root 1 only (root 2's seats replaced) | R3S | FX3 | 0 |
| later-card line's flags on `create` | R3S → its addendum R3SA (`--card R3`) | create, then AT28 | 0; `--letters B,C,D,G,H` 0 with FX3 |
| later-card line's flags on `create` | RNR → its addendum RNRA (`--card RN`) | create, then AT28 | 0; `--letters E,F` 0 with FX4 |
| later-card line's flags on `create` (RN→RA, R3→R3A, RS→RSA, RN→RNR) | tests `w14s1_later_card_line_*`, `w14s1_at26b_values`, `w14s1_g31_printed_back` | replay step 7 rows run | 74/74 pass |
| G31 none ("run `create` again with its flags as printed") | RA, R3A without `--root-letters` | create, then re-run with RN's / R3's line flags | 0 (G31 none), then 0 (G31 "1 root" / "2 roots") |
| G31 values ("… with its values as printed") | the one-root runs above | re-run with the line's values | 0 each |
| `mr lost-or-stolen` with "the same flags" (`root`, `@0`, `card`, `@2`, `root @0`, each with `--held`) | R3, R3S, R3A, RN, RNR (25 runs) | — | 0, first line "tip = 1,000,000 …" (2 runs exit 1 only for my `@2` on 2-seat cards: "has no seat @2", my input) |
| AT47 part 1b `mr create --supersedes … --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace …` | R3 `root --held @0` | flags vs clap; filled run in `w14s1_part1b_per_value` | flags valid; row passes |
| "has no key" tail `mr child --network testnet --letters E`, "root 2 typed" / `--letters C`, "root 1" | R3 without `@2=` / `@1=` | FX4 / FX3 | 0 / 0 (crossed: 2) |
| AT34, AT87, the gone seat's \<why\> ("run this again adding the `--root-letters` values") | RN | rows `w14s1_at34_text`, `w14s1_at87_text`, `w14s1_gone_seat_why_root_letters` | pass at L (replay) |
| `--root-letters [N:]L,…` per-root and bare, `--grown none`, on `create` and `mr lost-or-stolen` | every run above | clap | accepted |

Not counted (pre-existing, untouched by stage 1, settled): the J11
restore line on a two-root set, `mr child --network testnet --letters
B,C,E,F,H MR1_CARD` (R3), exits 2 with either plate. It is the spec's
own text at `96fcc847` (§7 `create`, "the creator's own letters only"),
byte-identical at the base, filed as fold I's deferred JP6-3 / WB6-M5
(`mr-fold-i-deferred-minors`), and the stage-1 RPI page's exit-2 branch
("the line names letters of two roots … give each plate only the
letters it makes") routes the holder. The four bare "`mr child
--check`" mentions ("never a root plate: the root's check is …") are
pointers, not commands.

## B.2 Expected lines against the controller's replay log

`/scratch/cache/w14s1-r3-ctl-replay.log` (27 blocks, rc 0) against every
Expected sentence of steps 0 to 8, line by line: all match (step 0: clippy,
`1` marker, `base-ok`, `mk 0.13.0`, `11 True`, 12 × `1`, D 13 / E 56,
base Summary, the 12, both TRACE lines; step 1: 13/209/56 edits and
file counts, captures 2791/2874/3063, the four SHA-256s, `stage1rebase`,
Total old/new, `W14S1: 74 [2, 19, 0, 30, 6, 10, 7]`, RED 4301/176,
178/176, the two passing rows; steps 2 to 6: edit counts 22/19/13/72/7,
file counts, Summaries 143/128/107/23/0 failed, fold_j_pages SHA-256,
checker lines, `step-ok`; step 7: six hashes, B 7 edits, `1`,
`FOLLOWUPS.md:1` (line 3392, the J2 note, confirmed), `TRACE:0`, the 27
re-pinned files in order, every exit line, `74 74 12`, the four
Summaries, doc tests, api-stub 101/0/46/15, the nine runs-allowlist
lines; step 8: `1291015a`, T 38 edits, `pages: 26 checked, 0 differ`,
lint/audit/flag-lint lines, the two ` M` paths). Each step's "Rows homed
here" list equals §4.3's Home column (W 33, H 16, C 21, P 85, L 23;
178). `rootletters.py` prints 36 chapter lines at `1291015a`, as step 8
says. One stale claim outside the steps: M-3.

## B.3 Step 9 (not replayed)

- `gh -R bg002h/mnemonic-toolkit pr create --draft --base master --head
  build/w14-stage1-manual --title … --body-file …`: `-R` before `pr` is
  accepted (`gh -R … pr list` and `gh -R … pr create --help` exit 0, gh
  2.102.0); every flag exists. The refugium `gh pr create` resolves the
  one remote (`origin` = bg002h/mnemonic-refugium).
- Step Z: `plan-edits --step Z --subst TPR=999 --check` against the tree
  after step 7 (`d8378e54`): "all 1 edit(s) of step Z apply"; an empty
  `$TPR` is refused by plan-edits ("VALUE is empty"), so it fails closed.
- `git push` (Z) has an upstream: step 9's first block pushes with `-u`,
  replacing the `origin/plan/w14-stage1` upstream step 0's `worktree add
  -b` set.
- Status block: `/scratch/code/shibboleth/refugium-coordinator` is a
  checkout on branch `coordinator` (upstream `origin/coordinator`),
  `coordinator/status/` exists; `git commit … -- $F` commits that file
  only. Every variable read is set in its block (TPR; W, F).
- Landing ruling: both PRs `--draft`; no rebase, merge, offer or pin move.
- Preconditions checked: `build/w14-stage1` and `build/w14-stage1-manual`
  exist nowhere (local or remote-tracking, as last fetched); `/scratch/code/shibboleth/mr-w14s1-build`,
  `mt-w14s1-manual` and `/scratch/cache/w14s1-build-clones` do not exist;
  `origin/plan/w14-stage1` is `8569551e`; the Core 31.1 nix path and the
  pinned CLIs (`/scratch/cache/w14s1-sec-t-clis/bin/{mk,md,ms}`) exist.
- zsh: no unquoted glob in any of the 32 `sh` blocks (only `${x%%:*}`,
  `${x##*:}`), no word starting with `=`.

## Minors

**M-1 [plan] (`1e4eb8b4`), plan L76.** §1 names the toolkit branch
`build/mr-w14-stage1-manual`; step 8 (L4289), step 9 (L4956) and Edit Z1
use `build/w14-stage1-manual`. §6 makes "two of its sentences disagree" a
stop. `build/mr-w14-stage1-manual` already exists in the toolkit (the
author's worktree `mt-w14s1-sec-t`), so following §1 makes `worktree add
-b` fail. Likelihood: fails closed; no printed block fails as printed;
needs the implementer to prefer §1's prose over the run block. Fix: L76
`build/mr-w14-stage1-manual` → `build/w14-stage1-manual`.

**M-2 [plan] (`1e4eb8b4`), plan L943, L947.** §5's template runs
`python3 design/plan-w14s1-check.py $S target/gate/$S.log` and says the
checker is "`design/plan-w14s1-check.py` (written by step 1, edit R1)";
every step block runs `design/w14-tools/stage1steps.py`, written by edit
R209 (R1 edits `crates/mr-cli/tests/all.rs`). No such file is ever
written. Likelihood: the template is a `text` block that "each step's
block spells out", so nothing runs it; a disagreement stop at worst. Fix:
both places `design/w14-tools/stage1steps.py`, and "edit R209".

**M-3 [fold r2] (`f550e730`), plan L5068.** §7 says the replay printed
"P 22 later rows failing". Fold r2 moved `w14s1_at28_root_off_card_not_named`
to home L; step 5's Expected (L2371) and both replay logs say `later rows
failing: 23`. A stale measured claim in the gate's own description.
Likelihood: no command reads it; a disagreement stop at worst. Fix: "P 22
later rows failing" → "P 23 later rows failing".

## Nit

**N-1 [plan].** The Expected lists under "Any other output: stop and ask"
omit lines a real run prints before or around the expected ones:
plan-edits' per-edit `<ID> <path>: OK (replace)` lines (steps 1, 2 to 6,
7, 8), `git worktree add -b`'s "Preparing worktree (new branch …)" and
"branch … set up to track …" (steps 0 and 8; step 8 names only its "HEAD
is now at"), and `git fetch`/`git push` progress (steps 0, 8, 9). The
replay redirected worktree creation and pushes, so its log cannot show
them. Fix (one sentence in §5): "Lines a command prints before its
expected line (plan-edits' per-edit `OK` lines; git's `Preparing
worktree`, `set up to track`, fetch and push progress) are not output
differences."

## Ungraded design note

The J11 restore line on a two-root set exits 2 as printed (above). It is
pre-existing and spec-prescribed, outside stage 1; worth carrying into
the W-14 stage 2 or 3 spec as one restore line per root, as AT28 and the
rehearsal line now are.
