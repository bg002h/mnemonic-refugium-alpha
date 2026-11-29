r3: 0C/0I/2M/0N

# Narrow review r3: toolkit PR #116 fold r2 (lint.sh l.195) + mr PR #111

Brief `coordinator/briefs/review-ci-manual-mr-lint-r3.md` (narrow, per Brian 2026-10-27). Scope:
toolkit `git diff c83d115e..52865b62` and whether r2's I-1 is closed; mr #111 at `ecfb6c09`.
Read-only: nothing tracked was edited or committed. Scratch `/scratch/cache/review-ci-manual-r3-scratch/`
(git-archive copies), target `/scratch/cache/review-ci-manual-r3-target`. Fold author: Sonnet xhigh.

## The one question, answered

**I-1 is closed.** For `mr`, l.195 now yields `--help --network --version`, which is the root
help's Options block. Before, it yielded 11 names: those three plus the eight procedure-list names.
On the real `mr`, all six verb-flag pairs r2 named are checked per verb again. The four sibling
CLIs' global sets are byte-identical. There is no new false green. Two Minors are below; neither is
live today.

## Machine checks (all run by me; nothing taken from the fold report)

The binaries: `mr` built from `ecfb6c09` (its crates equal mr `origin/master` 6b210222) and
`mnemonic` from `52865b62`. md 0.20.3, ms 0.20.1 and mk 0.13.0 were `cargo install`ed from
manual.yml's own tags. My `~/.cargo/bin/mk` also reports 0.13.0, but it is a newer build: it failed
baseline and R4 with stale-marker errors, so it was not used. "manual-mr" below means ci.yml
l.356-373 run as written (the list cut to the 14 mr lines, the four other `*_BIN=true`), with
markdownlint, cspell and lychee off PATH, as in CI. The old lint is the 52865b62 tree with only l.195
taken from c83d115e.

| Check | Old l.195 | New l.195 |
|---|---|---|
| `doc-flag-lint.test.sh` (same script; only l.195 differs) | 13 passed, 2 failed (G1, G3) | 15 passed, 0 failed |
| manual-mr, real mr, base chapter | rc 0 `[lint] OK` | rc 0 `[lint] OK` |
| manual-mr, g1b (real mr; `mr child --help` minus its `--letters` line) | rc 0 `[lint] OK` | rc 1 `flag --letters is documented for 'mr child' ... does not define it` |
| manual-mr, g3 (chapter: `mr child` table gains `--root <ROOT>`) | rc 0 `[lint] OK` | rc 1 `flag --root is documented for 'mr child' ...` |
| manual-mr, new lint, each r2 pair dropped from the real verb help (`child --check`, `child --letters`, `root --letters`, `root --from`, `member --for-spend`, `create --root`) | | each rc 1, exactly `flag <f> is documented for 'mr <v>' ...` (2 FAIL lines: that flag + `[lint] FAILED`) |
| CI `manual` run 40620564894 (headSha 52865b62, pull_request) | | step "Mutation-test the flag lint" success; the log has `ok G0`, `ok G1`, `ok G3`, `15 passed, 0 failed` |

The g1b and drop wrappers filter only `--help` text. The lint reads nothing else from the binary,
so for the lint this is the same as removing the arg (r2 did that with a rebuild).

## Sub-questions

**(1) Can `/^Options:/,/^$/` miss a real global for any of the five CLIs?** Not today. Measured:
- Old vs new sets are identical for mnemonic (`--allow-argv-secret --help --no-auto-repair
  --version`), md, ms and mk (`--help --version`).
- Every root has exactly one `Options:` heading and no other heading besides `Commands:`.
- `-h` and `--help` print the same text at every root, so no root is in clap's long-help mode.
- `COLUMNS` = 40, 80 or 300 changes no root's `--help`: no wrapping, so no wrapped line.
- `-h, --help` and `-V, --version` match the grep's `(-[a-zA-Z], )?` prefix.

Narrowing GLOBALS can only make the forward check and the reverse `known` check stricter. The one
exception is the stale-marker test, which is moot while the four siblings' sets are unchanged. Two
future shapes would break the range; both are M-2.

**(2) Do the new cases fail on the old l.195, pass on the new, and run in CI?** Yes, all three
(table). G0 also fails if the lint skipped the mr lines (`MR_BIN unset`). G1 and G3 each match the
exact reverse-check message for that flag and verb, so neither can pass on an unrelated failure. If
the stub cannot be built, or a mutation anchor is missing, the run fails rather than passing.

**(3) Is the stub close enough to the real `mr --help`?** Yes, for what the cases test. Its root help
has the real layout: `Commands:`, then `Options:` with the same three lines, a blank line, then a
column-0 after_help whose eight flag-led lines are the eight names r2 measured (I checked the real
help: same names, same layout). Its verbs are the 14 `mr` lines, all single-level, each with its own
section (no shared or nested sections), so the stub's simplified `section()` matches `section_of`.
The stub cannot detect a future layout change in the real help; manual-mr covers that once the pin
moves. On the real path, new l.195 at 52865b62 is green on the real mr's base chapter and red on g1b
and g3 (table).

## Findings

### M-1 [fold r2]: G0's stub defines flags that an unreleased marker lists, so a marked `mr` row turns toolkit CI red
- **Where:** `ci/doc-flag-lint.test.sh` `make_mr_stub`, l.77. For each verb, `flags` takes every
  first-column flag, including any flag a row's `(unreleased: mr-cli after 0.1.0: --x)` marker lists.
- **Measured:** I added `| \`--frob\` | (unreleased: mr-cli after 0.1.0: --frob) … |` to the
  `mr child` table. The real path (manual-mr, real mr) gives rc 0, `exempt: --frob … unreleased after
  mr-cli 0.1.0`. The self-test gives `FAIL G0` with `stale marker in 45-mr.md (mr child): --frob is
  defined by the pinned mr-cli 0.1.0`, `14 passed, 1 failed`. The "pinned binary" there is the stub.
- **Why Minor (likelihood test):** It fails closed and prints no command. It needs two unusual
  conditions: (a) an mr PR bumps the pin past a toolkit chapter commit for a different mr PR's flag
  that has not merged yet; (b) the holder answers with a marker in the toolkit rather than reordering
  the merges.
- **Fix (verified: 15 passed, 0 failed on the marked chapter; real-path base, g1b and g3 unchanged):**
  replace l.77 with
  `listed = {f for m in re.findall(r"\(unreleased: [a-z-]+ after [0-9.]+: ([^)]*)\)", l) for f in re.findall(r"--[a-z][a-z0-9-]+", m)}`
  `flags.update(set(re.findall(r"--[a-z][a-z0-9-]+", l.split("|")[1])) - listed)`

### M-2 [fold r2; r2's recommended text]: the new range still depends on the root help's layout
- **Where:** `docs/manual/tests/lint.sh` l.195.
- **(a) Long-help mode.** If any root arg gains a long help (a two-paragraph doc comment, or a
  ValueEnum with documented variants), `--help` puts a blank line between options. I measured this on
  `mnemonic final-word --help`. GLOBALS would then hold only the first option: mnemonic would lose
  `--allow-argv-secret`, which every verb's help lists. Result: false reds (fail closed). The
  stale-marker check would also loosen for a root-only option.
- **(b) Range restart.** sed restarts the range at any later `^Options:` line. A column-0 line
  beginning `Options:` in mr's after_help would bring back the I-1 class.
- **Why Minor:** no current input reaches either case (measured above). Each needs a future help-text
  change, and (a) fails closed.
- **Fix (verified: same five sets; self-test 15/0; real-path base green, g1b and g3 red):**
  `GLOBALS[$bin]=$(eval $binv -h 2>&1 | awk '/^Options:/ && !d {f=1} f && /^$/ {f=0; d=1} f' | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u || true)`.
  `-h` forces short help, which has no blank line between args, and the awk keeps only the first
  block. The awk reads all its input, so there is no SIGPIPE.

## Deferred minors re-graded

`mr-batch-1-toolkit-lint-fix-deferred-minors` M-2 (`step4` slice runs to EOF) is in the touched file,
but the fold did not change its text. G0 reuses `step4` and fails closed there too, so it stays
Minor. No other open deferred-minor names l.195 or the new cases.

## Fold accounting

From fold r2 (Sonnet xhigh): 0 C, 0 I, 2 M (M-1, M-2), 0 N. Per RULES, M-1 and M-2 go to FOLLOWUPS
as `deferred-minor`, with no re-review round. Both fixes above are measured, if wanted later.
