**⚠ 1 Important (STOP 1): CI's FIXED-inventory step goes red on this spec PR's head; a second STOP is an undecided test name.**

# Spec author report: gift excision (W23, W24)

Branch `spec/gift-excision` from fb3fbfcc; worktree
`/scratch/code/shibboleth/mr-gift-excision-spec`; spec PR 138. Spec text only.
Rulings applied verbatim: walk log W23/W24 and the architect's
`agent-reports/architect-2026-11-03-gift-excision.md` (D1, D2, D3, D5, V1-V8).

## What changed (by commit)

- `SPEC_refugium_mr1.md`: gift role, the four gift presets, G16/G17's gift parts
  and the gift-only guards and fields removed; D1/D2/D3/D5 texts in; shared rules
  reworded to "heir". §11.2 gets a void marker on its gift parts. New §14 "Gift
  excision (W23)" holds the numbered Build impact list (12 items), every code
  cite in FILE@COMMIT:Lnnnn form.
- `SPEC_w14_stage2_fixed_advice.md`: amendment marker, gift fixtures dropped, three
  rows renamed (V2).
- `SPEC_w14_stage2_plan_analysis.md`: gift catalogue and role removed (V1).
- TRACE: gift-only rows deleted, the rest requoted or renamed; no allowlist entry
  added (V8).
- `SPEC_ERRATA_mr_v0_1.md`: E63, which names E62's gift parts (items 1, 3, 4, 7
  and 9) void or amended.
- FOLLOWUPS: `gift-excision-build-impact` has one `owed-to-build` line for each
  of §14's items 1-12. `gift-excision-runs-owed` holds the three renamed
  printed-command rows. Every gift line the recon listed is marked
  `Void (E63 …)` or is in a void or closed block.
- WORDING_REVIEW: GX-W1..GX-W12 appended. 26 W14S2 marks are retired (V6).
- Manual (45-mr.md): §14 lists it as a Build-impact item only; it is not edited here.

## STOP 1 (Important): CI fixed-inventory fails on this head

V2 renames `w14s2_fixed_gift_destination_runs` and
`w14s2_fixed_recipient_gift_runs` in the note and TRACE. The tests are still
compiled under their old names, because the rename happens at build. Run on the
committed head, using CI's exact invocation (`.github/workflows/ci.yml` L183-191):

```
scripts/test_w14s2_fixed_inventory.py        -> OK (rc=0)
cargo nextest list ... -E "$(… --filter)"    -> rc=0
scripts/w14s2-fixed-inventory.py --nextest-json -> rc=1
FAIL: w14s2_fixed_epoch0_destination_runs: expected 1 compiled test, got 0
```

The rulings do not decide among these, so I did not choose:
- (a) rename the three test functions in this PR (code in a spec PR);
- (b) keep the old row names until the build PR renames them, which departs from V2;
- (c) teach the inventory script an owed-alias list (this touches the scripts the CI step runs);
- (d) accept a red check on the draft until the build PR lands.

## STOP 2: the third rename's name is undecided

V2 names two renames. The birthday row (`w14s2_fixed_birthday_destination_runs`)
also needs a new name, because "birthday" goes. I wrote
`w14s2_fixed_epoch1_destination_runs` as a placeholder, in the note, TRACE, §14
and FOLLOWUPS `gift-excision-runs-owed` (3). Neither the rulings nor fb3fbfcc
name it. The architect should confirm it or give the name.

## Machine checks (run on the committed head)

- `python3 scripts/trace-quote-check.py`, rc=0:
  `4392 rows with a Quote column: 3765 quote spec text, 627 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`
- `python3 scripts/test_trace_quote_check.py`: `Ran 22 tests … OK`
- Cite resolver (a scratch script) takes every `FILE@COMMIT:Lx[-y]` and its
  `:Lx` continuations from the lines `git diff fb3fbfcc -- design` adds. It
  resolves each in the mr, coordinator or toolkit repo and checks the cited line
  is no greater than the file's length: `cites 126 resolved 126 distinct files 19`, rc=0.
  Its content pass flags every cited range that holds neither "gift" nor
  "birthday": 0 flagged.
- Earlier on this branch: the api and fixed-inventory script tests passed (38),
  and `cargo nextest run --locked` gave 4500 passed and 34 skipped. No
  production code has changed since.
- Residue: `git grep -n -i -E 'gift|birthday' -- 'design/SPEC*.md' 'design/TRACE*.md' design/FOLLOWUPS.md`
  gives 181 hits, with 0 in TRACE and 0 in the plan-analysis note. Each is
  listed below, bucketed by a script (closed/void is read from the line itself
  or from its block's Status):

- FOLLOWUPS line marked Void (E63) (19): L5627, 5632, 6020, 6022, 6028, 6093, 6097, 6101, 6117, 6139, 6144, 6145, 6187, 6221, 6279, 6280, 6282, 6289, 6455
- FOLLOWUPS block status closed (4): L6042, 6310, 6312, 6354
- FOLLOWUPS block status void (4): L6074, 6078, 6079, 6080
- FOLLOWUPS new owed-to-build lines (brief job 4) (14): L6536, 6538, 6541, 6542, 6543, 6544, 6545, 6552, 6555, 6557, 6559, 6560, 6561, 6562
- SPEC_ERRATA E62 parts E63 names void/amended (items 1, 3, 4, 7, 9) (8): L15092, 15108, 15110, 15150, 15170, 15177, 15184, 15185
- SPEC_ERRATA E63 (25): L15202, 15204, 15205, 15207, 15211, 15215, 15217, 15223, 15225, 15226, 15227, 15230, 15238, 15239, 15240, 15242, 15250, 15257, 15260, 15261, 15264, 15270, 15272, 15275, 15276
- SPEC_refugium_mr1.md, unrelated sense ("wallet birthdays", Core rescan) (2): L10449, 10451
- SPEC_refugium_mr1.md §11.2 under its void marker (L35120) (34): L35120, 35122, 35123, 35124, 35125, 35132, 35149, 35150, 35158, 35176, 35177, 35198, 35209, 35211, 35213, 35215, 35223, 35226, 35328, 35377, 35403, 35424, 35425, 35426, 35539, 35546, 35552, 35554, 35560, 35564, 35606, 35608, 35609, 35621
- SPEC_refugium_mr1.md §14 (E63 build impact) (67): L36434, 36436, 36441, 36442, 36447, 36451, 36453, 36460, 36465, 36467, 36470, 36471, 36481, 36482, 36483, 36486, 36488, 36489, 36495, 36497, 36498, 36499, 36500, 36501, 36502, 36503, 36504, 36505, 36506, 36507, 36509, 36512, 36514, 36532, 36568, 36580, 36583, 36586, 36595, 36596, 36599, 36603, 36606, 36609, 36610, 36617, 36619, 36621, 36625, 36626, 36628, 36629, 36631, 36634, 36636, 36637, 36642, 36648, 36655, 36656, 36658, 36668, 36675, 36681, 36689, 36692, 36693
- SPEC_w14_stage2_fixed_advice.md amendment marker (L11) (4): L11, 12, 13, 14

Total 181.

Three buckets are outside the brief's three categories:
- `wallet birthdays` (L10449, L10451) is Core's rescan-height sense, not the
  gift refuge. I kept it.
- E62's hits sit in an older erratum. E63 names them void or amended; I did not
  add an inline marker.
- The 14 new `owed-to-build` lines name gift, because the build deletes it there.
  The brief requires them (job 4).

## What these checks do NOT cover

- Cites are checked for existence, line range and the presence of gift text.
  Nothing checks that a cite points at the right construct, or that the Build
  impact list is complete.
- trace-quote-check matches quotes only. It does not check TRACE line numbers,
  or whether a row's test exists or passes.
- No build-time test runs under the new names. The renamed rows exist only as
  `owed-to-build` lines (and STOP 1 shows CI notices).
- The residue grep catches only the two words. It misses paraphrases ("recipient",
  "a refuge its creator cannot spend") and leftover executor-without-gift logic.
- The toolkit manual is not edited or checked, beyond its cites resolving at 368ec33a.
- The wordings are not reviewed for tone. They are copied from the architect's D-texts.

## Notes for the coordinator

- `scripts/gate-w14s2-plan-spec.sh` already fails on master (fb3fbfcc). This PR
  did not cause that.
- The recon missed these, and §14 now covers them:
  - `kits.rs` L1618, L2037, L4260, L5038;
  - `typed.rs` L25, L53;
  - the manual's 45-mr.md L32-33 and L4325;
  - `refuges.rs` L936;
  - `guard.rs` `closed_gift`.
- The recon's coverage tsv was stale.
- The architect's AT21/AT22/AT29 cites (DESIGN_w14 L1374, L1620, L1691) hold no
  gift text. E63 item 7 cites L643-644 only.
- Snapshots are `.txt` files (`m13a_fold_r5__3of5_create.txt`,
  `m13a_fold_r5__oh_tr_create.txt`), not insta `.snap`.

Counts: Critical 0, Important 1 (STOP 1), Minor 0, Nit 0; must-decide 1 (STOP 2).
