addendum-author: U1-U8 applied; gate PASS; 2 STOPs (not decided)

# J1 build addendum, author report (Opus)

Branch `plan/fold-j1-addendum` off `95ff47c6`. Commit 1 `dc2535c5` (plan, spec, TRACE,
FOLLOWUPS); commit 2 this report and `design/PLAN_build_fold-j1-addendum.md`.

## Gate (scratch worktree off `53113fef`, toolchain 1.85.0, removed after)
```
L 1; Header total 20; D 31 (16), R 44 (11), E 8 (5), U 1; identity: 6 cards
1.6: 3054 -> 3248; FJ1 rows 194; tqc after D,R,E,U: 4049 rows, 0 new, 194 allowlisted, 0 stale
W 31, C 10, identity --check matches, A 20 (10 files; was 18 (8)), S 1, H 9, V 16, K 4, P 15
pages exit 0; root_procedures.in unchanged; B 43, TRACE sed grep 1, M 2; tqc final: same line
blocks only: build 0, fmt 0, rustdoc 0, clippy -p mr-codec --lib 0
+ A-4 item 6 check_roles snippets (U7 change (1) as printed): build 0, fmt 0,
  clippy -p mr-codec --all-targets 0, rustdoc 0
nextest 'not test(/fj1_/)': 3736 run, 3725 passed, 11 failed, 64 skipped (the same 11)
test_trace_quote_check.py OK; test_plan_edits.py OK
branch tqc: 4042 rows, 0 new, 199 allowlisted, 0 stale (allowlist unchanged)
step 0 greps on the branch: 3 / 1 / 17
```
A first run without edit A20 failed `m9_guard_separators_error_display` ("no fixture for
RoleChildLetterAddendum"): every `Error` variant needs a fixture, so U7 got edits A19 (the
variant) and A20 (the fixture), as edit H10 does for `HotOnKeptUnconfirmed`.

Probes (scratch tests, not kept): U7, `build_kits` on m10a's r21 card with `hot` moved to
`chain_hot`: the exact new text; `bob=heir:H` (K left out) Ok; the first-card text unchanged.
U6, `oh().fully_keyed()`: <u> from `mr verify` stdout; `--seat-check <u>` exit 0; last char
changed exit 1. Clap on the scratch build: `--room --shapes f` exit 2 (old NO_REPLACE);
`--room 16 --shapes f` passes; `--delta-blocks 52560 --horizon 20 --room 16 --shapes f` exit 2
(old carry_over_flag with one flag replaced); `--horizon 20 --room 16 --shapes f` passes;
`--card` twice passes; `--addendum-to` with `--hot-child` exit 2.

## Not run
Every leg needing `--supersedes`/`--addendum-to` past clap (bodies `todo!()`): the U1, U3, U4
remedies' exit 0 and `strings`/`horizon` asserts, the U7 role leg on AH, the U8 leg.

## Beyond the rulings (author choices, each the smallest that runs as printed)
- U3+U4 composed into one `carry_over_flag` text, `--horizon` out of the replace clause.
- U1 row: the refused command takes N's roles (`carol=cosigner:F`), else its room remedy hits
  the role check on H (s4-6 I-1 named this a fixture artifact).
- U7: a new `Error` variant; the text names child and parent like today's; s4-6's "(this kit
  keeps child …)" dropped (unverified claim); the leg uses `eve=cosigner:G,J`, since a role
  whose only letter is J, followed literally, meets `RoleLettersMandatory`'s own refusal.
- U8 and U3/U4 legs added to existing rows (no new row).
- Not adopted: s4-6 I-3's "with this flag's value in <file>" (outside the U4 ruling).
- Untouched: deferred minor r2 M-4 (`fj1_succ_no_path_convention_then_runs`'s "…").

## STOP (for Brian; not decided, plan text left as ruled)
1. U2 residual: spec step 7 checks the no-convention refusal before the flag refusal, so a
   carry-over of a no-convention card typed with a shape or field flag (not `--horizon`),
   following "give `--room 16 --shapes <file>`", meets clap's `--shapes` conflict, exit 2.
   Option: append "in place of every shape or field flag given but `--horizon`".
2. U7's other half (s4-6 I-4): the `Listed::Hot` refusal on an addendum ("`hot` names no hot
   child: this run has no `--hot-child`") still points at `--hot-child`, a clap conflict there.
   The ruling covers `RoleChildLetter` only; reviewer's option: "leave `hot` out of this role".

## STOP 1-2 fold (owner rulings 2026-10-15; commit `1881b84d`)
- STOP 1: `no_path_convention` adds "in place of every shape or field flag given but
  `--horizon`" (R41, SPEC §5d, §3.3 row, TRACE); leg on `fj1_succ_no_path_convention_then_runs`
  (`--delta-blocks 65536 --horizon 20`: exit 1; remedy exit 0, horizon 20).
- STOP 2: `check_roles` change (4): on an addendum (`addendum_seats` set) `hot` gets "`hot`
  names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this
  role" through `RoleGrammar` (keeps its "; write `--role NAME=ROLE[:LETTERS]`" suffix; no new
  variant, so no fixture). Leg on `fj1_add_hot_and_bundle_flags_usage` (`eve=cosigner:G,hot`).
- Gate re-run: every count as above (A 20); blocks and snippets (changes (1), (4)) build, fmt,
  rustdoc, clippy 0; non-J1 nextest 3736 run, 3725 passed, the same 11 failed; script tests OK;
  tqc 0 new / 0 stale; FJ1 194, Total 3248. Probe: change (4)'s exact text on an addendum with
  and without a base hot entry, remedy Ok, first-card text unchanged. Clap: old text followed
  (`--delta-blocks … --room 16 --shapes f`) exit 2; new remedy passes clap.
- Not run: the legs past clap on `--supersedes`/`--addendum-to` (`todo!()` bodies).
- Choice within the rulings: the addendum test is `addendum_seats.is_some()` (covers an
  addendum of a base with no hot entry, where `chain_hot` is `None`); its doc says so.

## Review r1 fold (I-1, I-2; owner rulings 2026-10-15; commit `b0902216`)
- I-1: change (4)'s `why` starts "`<name>`: " (the owner's form), so the CLI line names the
  role; PLAN cell, TRACE row and record pin `public_text`'s form: "mr: `--role`: `eve`: `hot`
  names no hot child on an addendum, …; write `--role NAME=ROLE[:LETTERS]`".
- I-2: both texts end ", or the role out when `hot`/{letter} is all it lists" (change (4),
  edit A19); new leg on `fj1_add_hot_and_bundle_flags_usage`: `eve=cosigner:hot` exit 1, the
  line; the role out (AH's command) exit 0, AH's strings. A20 unchanged (m9 passes).
- M-1, M-2, N-1, N-2: FOLLOWUPS `mr-fold-j1-addendum-r1-deferred-minors`, unfixed.
- Gate re-run: counts as before (A 20, FJ1 194, Total 3248, tqc 0 new / 0 stale); build, fmt,
  rustdoc, clippy 0 with blocks and snippets; non-J1 nextest 3736 run, 3725 passed, the same
  11 failed; script tests OK. Probe (mr-cli unit test through `Failure::from`, scratch only):
  both `mr:` lines exactly as pinned, for `G,hot`/`hot` and `H,K`/`K`. With the probe in
  `src/` the two `single_writer_source_scan` tests also fail; the gate suite ran without it.
- Not run: the AH legs themselves (`--addendum-to` bodies are `todo!()`).
