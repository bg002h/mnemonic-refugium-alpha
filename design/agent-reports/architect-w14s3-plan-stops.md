architect w14s3-plan-stops: 2 answered; 0 prior rulings changed

# Architect ruling: W-14 stage 3 plan STOPs Q1, Q2

Worktree `/scratch/cache/w14s3-plan` @ 3e298b90 (plan/w14-stage3).

## Provenance check (passed)
FOLLOWUPS `w14s3-spec-r1-m3` (L7040) and `-r1-m6` (L7061) are word for word review r1's M-3 (L116) and
M-6 (L119), and they are the two questions this brief puts. The rebuilt Q1/Q2 are the right points.

## Q1: `--accept-grown-cosigner` without `--root`: RULED (b) clap `requires = "root"`
Why: (1) house precedent: `--root-first-card` is a root-only `create` flag declared `requires = "root"`
with the parser's own text (create.rs L102-104, "deferred minor r1 M5"). (2) Fewest holder steps: clap
refuses at parse time, before any prompt. Spec 4.3 step 6 places G11 inside the root run, after the roots
are read; a non-root run has no such step, so (a) would need a new placement rule too, and a late one
would let the holder type seeds and then refuse. (3) G11 keeps one meaning (a root run where no co-signer
seat is root-made), so no vacuous reading is left. Both options exit 2; (b) adds no mr text.
Ran (master binary built from this worktree, `CARGO_TARGET_DIR=/scratch/cache/w14s3-arch-target`):
- `mr create --root-first-card --network signet </dev/null` -> stderr "error: the following required
  arguments were not provided:" / "  --root <->", exit=2 (the text (b) will print).
- `mr create --accept-grown-cosigner </dev/null` (RED on master) -> "error: unexpected argument at position
  2 (not echoed)", exit=2. So the RED row cannot check the exit code alone; it must check the text.
Edits:
- Spec 3.3 G11 bullet (L208), append: "G11 is for `--root` runs only: without `--root` the flag is a parse
  error (the argument parser's missing-requirement text naming `--root`, exit 2, before any prompt), as
  `--root-first-card`."
- Spec 4.3 step 6: after "(STOP 11)" add "; without `--root`, see 3.3". Spec §12: add item 12 "**`--accept-grown-cosigner` without `--root`**: the parser's `requires`, as
  `--root-first-card` (architect w14s3-plan-stops Q1)."
- Spec 8.1 row `w14s3_create_g5_g6_root_form` (L464), add: "`create --accept-grown-cosigner` without
  `--root`: exit 2, stderr contains 'the following required arguments were not provided' and '--root',
  no prompt."
- PLAN L158 RED column, add: "no-root run gives 'unexpected argument', not the missing-requirement text".
- Code: `#[arg(long, requires = "root", help = ...)]` on the new flag in `create.rs`.
- FOLLOWUPS `w14s3-spec-r1-m3`: Status `resolved`, "architect Q1 (b), plan fold"; coverage.tsv L201 too.
Manual lockstep: none beyond the plan's owed flag row (3.3's help text); none for `--root-first-card` either.

## Q2: walked set empty: RULED (b) a refusal line, exit 1
Why: a silent exit 1 tells the holder nothing; they repeat runs or ask for help (priority 2). No result
is wrong either way, so the exit code stays 1 (nothing was checked; never a PASS). It is not a tie: (a)
costs the holder steps; (b) costs one text and one row. The text M-6 proposed ("name letters in
`--letters`") is wrong advice with a card: a named letter on no seat prints T17 and still exits 1 (4.2
table, "on no seat" row). The text below points to the paths that work: another card, or no card (4.2
"Without a card": any letter B to P, exit 0). Letter A is never a root child (all 15 children are B-P) and
the hot child is no root's child (STOP 4), so "no root grows either" is true.
Exact text (a plain `Failure`, printed as "mr: <message>" on stderr like master's nothing-to-check refusal,
main.rs L430):
  "mr: nothing to check: every seat of this card is letter A or the hot seat, and no root grows either: bring another card of this Refugium, or run without a card and give `--letters`"
Edits:
- Spec 3.2: new bullet after "No fingerprint, default walk": "**Nothing to walk** (exit 1, a plain
  `Failure`; with a card, no `--letters`, the walked set empty): <the text above>".
- Spec 4.2 item 3: "then master's refusals:" becomes "then the nothing-to-walk refusal (3.2; walked set
  empty, exit 1; ahead of both of master's), then master's refusals:". Hint lines still print first.
- Spec §12: add item 13 "**Empty walked set**: the nothing-to-walk
  refusal (architect w14s3-plan-stops Q2)."
- Spec 8.1: new row `w14s3_child_nothing_to_walk` | CLI | "a card whose seats are letter A and the hot
  seat only, the hot seat fingerprinted, no `--letters`: stderr has the nothing-to-walk text, no
  per-seat or per-letter line, not 'nothing to check: this card carries no fingerprints', exit 1."
- PLAN step G3 row table: `w14s3_child_nothing_to_walk` | that fixture | "master walks the mask: per-letter
  lines, no nothing-to-walk text" | G3. coverage.tsv: one `Q` row for the text (3.2,
  `w14s3_child_nothing_to_walk`); L204 FU row resolved.
- FOLLOWUPS `w14s3-spec-r1-m6`: Status `resolved`, "architect Q2 (b), text replaced; plan fold".
RED evidence: `grep -rn 'no root grows either' crates` -> no match (run). The fixture card (letter-A seats
plus a hot seat) does not exist yet; its RED run and output are owed to the build's RED commit.
Manual lockstep: yes. Add the line to the `mr child` refusals list, mnemonic-toolkit
`docs/manual/src/40-cli-reference/45-mr.md` near L7421, after "nothing to check: this card carries no
fingerprints"; the list's header "(the first three are usage errors, exit 2; the others exit 1)" stays
true if appended last.

## Open points: none. Fold: yes (spec + plan + FOLLOWUPS + coverage), re-earning the plan gate.
## Essential files
- design/SPEC_w14_stage3_root.md:143-226, 292-334, 341-354, 441-464, 969-1013
- crates/mr-cli/src/create.rs:95-105
- crates/mr-cli/src/child.rs:263-280
- design/PLAN_w14s3.md:150-160, 218-226
- design/FOLLOWUPS.md:7035-7061
- mnemonic-toolkit docs/manual/src/40-cli-reference/45-mr.md:7412-7421

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit; 2 questions ruled (Q1 b, Q2 b); 0 prior rulings changed.
