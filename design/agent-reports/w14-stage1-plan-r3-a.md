plan-r3-a: 0C/0I/1M/4N

# W-14 stage 1 plan, review r3 part A (LAST round): fold r2's diff and the text it touches

Reviewer: Opus, part A of the hybrid r3 (brief `coordinator/briefs/w14-stage1-plan-r3-hybrid.md`,
Common and A only). Read-only at `8569551e`, scope `git diff ba2f198a f550e730`. Fold r2 author:
Opus xhigh. The probes ran in a detached scratch worktree of the controller's GREEN L `1599e6e9`
under `/scratch/cache/w14s1-plan-r3-a/` (one throwaway probe test file, then the mutants), target
`/scratch/cache/w14s1-plan-r3-a-target`. Both were removed afterwards. Nothing tracked was edited.

**No Critical and no Important.** The clause is right as written and built. Followed literally,
it sends no stage-1 holder round a loop. Each of the fold's test changes fails under a one-line
mutant. The counts agree with the replay.

## 1. Erratum E59 item 7 and the §5c/§5e text it changes

- **Spec §5e** L22833-22878: the "never" sentence (L22850-22851) now reads "never names a run that
  fails as printed by checking no seat". This is true as scoped: `t21_letters` names only roots
  with a letter on the new card (`chainrun.rs`, row `w14s1_at28_root_off_card_not_named`'s R3S leg
  and mutant K.6). The clause (L22853-22861) matches `chain_text::AT28_ONE_ROOT` byte for byte.
  It also matches WORDING_REVIEW W14S1-W47 and the toolkit chapter's T33 block (checked by script).
  The next sentence (exit 2 with root 1's plate, AT20) is what the built `mr` does (§2 below).
- **Spec §5c** L14692-14697: the "re-make" sentence is accurate. The base's `error.rs:824-829`
  later-card line printed one `--root-letters <list>` with no root count. Stage 1 reads that list
  as root 1's (§2, case 5).
- **§11.1 item 7** (L33815-33820) and **Build impact (6)** (L34068-34073) agree with the code
  (`at28(roots, one_root, …)`; `create.rs:4370-4373` uses `roots().len() == 1`).
- **No contradiction left.** I searched every AT28 mention in the spec (L9916-10054 is the frozen
  preamble history; L14696, 15420, 22398, 22434, 22835-22911, 23206, 26977, 33803, 33815) and every
  bare-list or lone `1:` mention (L22351-22402, 22407, 22424, 22463, 22498, 22626, 23440, 26970,
  34040). "fails as printed" and "never names" occur once each, both in the scoped sentence. L22391,
  "A lone `1:<letters>` value is a one-root set's value, as the bare list is", is the same keying
  the clause uses. No statement claims AT28 handles a set made before stage 1.

## 2. Advice lens: the one-root clause, followed literally (built `mr`, GREEN L)

Each row shows the run, what the newest card's later-card line says, the holder's next step under
the clause, and the exit of each printed `mr child --check` with each plate.

| Case | Run | AT28 / G31 | Clause, followed | Commands |
|---|---|---|---|---|
| One root, bare | RA (RN, `B,D`) | clause; G31 "1 root" | RN: "this set has 1 root" -> otherwise | `--letters B,D` FX1: 0 |
| One root, lone `1:` | RA with `1:B,D` | clause; G31 echoes `1:B,D` | 1 root -> otherwise | FX1: 0; new card's line prints bare `B,D` |
| Two roots, bare union | R3A `B,C,D,E,F,G,H` | clause; G31 "1 root" | R3: "this set has 2 roots" -> stop, rerun `1:B,C,D,G,H 2:E,F` | ignored: one command, FX3 2, FX4 2. Rerun: no clause, 2 commands, own plate 0 (other plate 2) |
| Two roots, lone `1:` union | R3A `1:B,C,D,E,F,G,H` | clause | as above | as above |
| Two roots, root 1's letters only | R3A `B,C,D,G,H` | clause | stop, rerun per root | ignored: FX3 0 (root 2 silently dropped; the clause and G31 are the only catches) |
| Successor, one root | RS (`B,D`) | clause | otherwise | AT28 FX1 0; rehearsal FX1 0 |
| Successor, two roots, E/F kept | R3S1 (R3, `--replace @1` by ordinary seed I), bare union | clause | stop, rerun per root | ignored: AT28 `--letters B,D,E,F,G,H` FX3 2, FX4 2; its rehearsal line also 2 and 2. Rerun: AT28 and rehearsal 2 commands each, own plate 0 |
| Successor, root 2 all replaced | RJS2 bare (`fj2_t21_unused_root_plate`) | clause | stop, rerun per root | command passes either way; per-root run has no clause |
| Addendum on that successor | RJS2 (made per root) -> RJS2A, bare union, or lone `1:` with root 2 left out | clause | RJS2: "2 roots" -> rerun per root | 0; per root (with `--card RJ --no-other-retired-cards`): exit 0, no clause, root 1 only named |
| Kit made before stage 1, union line | same runs as row 3 | clause | old line has no root count -> otherwise | exit 2 with either plate; AT28's remedy repeats the run: **a loop** |

- **No stage-1 path loops.** The only loop is the kit made before stage 1 (last row). The spec's
  way out is §5c's re-make (L14692), and no printed text names it. The architect's A+ (point 4)
  settled this, under RF L97: no such kit exists. Not graded.
- **AT87c's "leave <L> out" (spec r1 M1) causes no loop here.** An addendum on a successor must
  give the retired card. Without `--card RJ --no-other-retired-cards`, `create` refuses (exit 2,
  shown), and with it E and F pass AT87c. So a holder sent back by the clause gets an exit-0 run.
- The successor's rehearsal line (left unchanged) fails only in a run the clause already stopped
  (R3S1 bare), which is what the architect reasoned.

## 3. Tests fail on their defect; the moved row and the counts

Each mutant is one line at GREEN L. The full suite ran each time (`--no-fail-fast`, probes
excluded; 4301 run each time).

- **m1, clause dropped** (`chain_text.rs:2084` -> `if one_root { "" } else { "" }`): 4290 passed,
  **11 failed**. They are exactly the 11 of §3.2: `w14s1_at47_line10_root_letters`,
  `w14s1_at28_root_off_card_not_named`, `w14s1_at28_per_root`, `fj2_at21_option1_runs`,
  `fj2_at22_privacy_replacement_runs`, `fj2_root_letters_no_seat`, `fj2_t21_at28_successor_runs`,
  `fj2_t21_at28_privacy_only`, `fj2_t21_at28_addendum`, `fj3_at47_part1b_without_root`,
  `fj2_t21_unused_root_plate`.
- **m2, clause on every AT28, per-root runs included**: **4 failed**: `w14s1_at28_per_root`,
  `w14s1_at28_root_off_card_not_named`, `fj2_t21_unused_root_plate`, `fj2_t21_two_roots`.
- **m3, keyed on the bare list instead of one root** (`create.rs:4373` ->
  `matches!(v, RootLetters::One(_))`): **1 failed**: `w14s1_at28_root_off_card_not_named`, through
  its lone `1:` leg. It is the only row that pins that keying.
- **Moved row and counts.**
  - §4.3 Home column: P 85, L 23. Both step lists (L2351 and L3740) equal the §4.3 sets (diffed).
  - Replay `/scratch/cache/w14s1-r3-ctl-replay.log` L581-597: P applied 72 edits, `4301 tests run:
    4278 passed, 23 failed`, `later rows failing: 23`, `step-ok`.
  - L613-627: L, 4301 passed, `step-ok`.
  - The moved row fails at P on `holds(…, "this set has 2 roots:")` (`target/gate/P.log`), the
    step-L leg, as decision 5 says. B2 (19) closes at `<GL>`.
  - No stale count is left in the plan: `86`, `4279`, `P1-P71`, `71 edit` and `W46` were each
    searched; none is left.

## 4. The fold's 9 decisions

All 9 are sound.

- **(1)** No step, script or CI job reads `design/plan-w14s1-parts/`:
  - `stage1steps.py` (`design/w14-tools`) reads the plan's §4.3;
  - `replay_plan.py` reads the plan;
  - CI only exempts the directory (`ci/code-docs-exempt.txt:10`).

  The stale `homes.json` and `fails-*.txt` there are read by nothing. (N3 covers the §3.4 lead-in.)
- **(2)** E39 does not alter the two AT28 rows: the built TRACE rows equal `f550e730`'s (diffed).
- **(4)** `s_at28` has two callers, both bare `B,D`, one root.
- **(5)** See §3.
- **(6)** The leg reads R3's printed line through `k_flags` (run what you print).
- **(7)** Every §4.5 `path:line: old` entry the fold moved holds `old` at that line of the final
  tree (script; the C-section entries checked by hand).
- **(8)** Whitespace only: the quote check shows 0 new.
- **(9)** Matches §5 below.

## 5. Re-grades (RULES)

None is now C or I.

- **r1 S4 M-5** (B2's open *Also* item): bookkeeping. Fold r2 only moved B2 (19) to `<GL>`. Stays
  Minor.
- **r1 S4 M-6** (B3 closes M5 at step 7): M5's disposition is untouched. M7, now "built", closes
  with its GREEN L, which comes before step 7, so the defect does not grow. Stays Minor.
- **r1 S1 N3** (WORDING_REVIEW "No wording issue is open (Part B unchanged)"): W47 changes Part A
  only. Stays a Nit.
- **spec r1 M2** (a swapped plate exits 2): the remedy is unchanged and AT20 names the plate's
  letters. The case fails closed, and no command fails with the plate it names. Stays Minor.
- **spec r1 M8** (the newest card's pointer, now also the clause's): the path needs
  1. a stage-1 later card made against G31's "none" stop, so the newest card has no line, and
  2. then a one-value miscopy for a set of two or more roots.

  It fails closed (exit 2 with AT20's letters). The input is not "as printed", unlike r2 S1 I-1,
  where the kit printed the union. Stays Minor, as the architect graded it.
- No other open `deferred-minor` quotes text the fold changed (scripted search of FOLLOWUPS for
  the changed sentences). Spec r4 S3 N2 and N3, and plan r1 S3 N1, are about the lone `1:` value
  but quote unchanged text.

## Findings

### M1 [fold r2] TRACE `fj2_t21_two_roots` now points at an AT28 text that carries the one-root clause

- **Where:** plan Edit E20's WITH, L13628 (built TRACE L6637).
- **What:** the row still says "its AT28 is `fj2_t21_at28_addendum`'s text with two root
  commands". Fold r2 made that text, Edit E19's WITH (L13608), carry the one-root clause. Read literally,
  the row says a two-root, per-root run prints the clause. The spec forbids that (L22853) and the
  test refutes it (`k_at28`; killed by m2). The fold fixed the sibling row
  `fj2_t21_unused_root_plate` ("that text without its one-root clause") but not this one.
- **Why Minor:** the plan gives the test verbatim, so the build is unaffected and Sonnet decides
  nothing. No printed command is involved. It is a wrong rule text in TRACE only.
- **Fix:** in Edit E20's WITH (L13628), replace "its AT28 is `fj2_t21_at28_addendum`'s text with
  two root commands" with "its AT28 is `fj2_t21_at28_addendum`'s text without its one-root
  clause, with two root commands".

### N1 [fold r2] §4.3 and §4.5 do not record the clause's mutants

The fold measured its own mutants (report "Checks besides the replay") but wrote none into §4.5.
The Kills cell of `w14s1_at28_root_off_card_not_named` still reads K.6 alone, though that row is
now the only one that kills m3.

### N2 [fold r2] The lead-ins do not name the post-freeze item 7

None of these mentions item 7 or W47, which the plan added after the freeze:

- spec §11.1 *Status* (L33764-33765, "frozen at `96fcc847`");
- E59's lead ("Spec PR 112 … changes text …");
- WORDING_REVIEW's stage-1 lead ("Spec PR 112 …, auto-approved …").

### N3 [fold r2] Plan lead-ins left stale

- §3.4's lead-in, "Written by `design/plan-w14s1-parts/planowned.py` … (this PR's first
  commit)", now heads the Q1 bullet, which fold r2 wrote by hand in its own commit.
- §1 L104 and step 8's Items (L4253) still say "§11.1 items 3 to 6", though the build also prints
  item 7's clause and T33 carries it.

### N4 [fold r2] The architect's named residue is recorded nowhere in the repo

The architect's answer calls this residue "Minor, documented in §5e": "a stage-1 card kept
against both G31's stop and the clause records one root. Its later card's clause cannot fire."

Neither §5e, E59 nor FOLLOWUPS holds it (searched). Measured: a bare-union card kept anyway
records "this set has 1 root: `--root-letters B,C,D,E,F,G,H`".

For its later card's AT28 to then fail, the holder must ignore three stops on the earlier card:
G31, the clause, and AT28's own failed check. The grade is the architect's (settled).

**Fix:** one line in `w14-stage1-plan-r2-deferred-minors`.

## Ungraded

- A kit made before stage 1 with two or more roots loops at AT28 (§2, last row), and no printed
  text points to §5c's re-make. This is settled by A+ point 4 under RF L97.
- Keying the clause on "a line with no root count" would not fix it: it would loop a genuine
  one-root kit made before stage 1.
