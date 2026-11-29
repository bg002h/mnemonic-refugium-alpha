plan-r1-s3: 0C/0I/2M/1N

# W-14 stage 1 build plan, review r1, slice S3: Steps 4-6 (GREEN C, P, L)

Reviewer: Opus, slice S3 of `coordinator/briefs/w14-stage1-plan-r1-slices.md`.
Plan `design/PLAN_build_w14-stage1.md` at `81f866a3` (plan `1e4eb8b4`,
plan-owned edits `497d8f43`); spec §11.1 at `96fcc847`. Probed on the
controller's replay (`/scratch/code/shibboleth/mr-w14s1-ctl-replay`, its
built `mr` at `/scratch/cache/w14s1-plan-target/debug/mr`) and on my own
detached worktree at GREEN L `d72d8a5f` (target
`/scratch/cache/w14s1-plan-r1-s3-target`, a reflink copy of the replay's).
Nothing tracked was edited; nothing was committed.

**Verdict.** Steps 4-6 build what §11.1 items 3-6 say. Every printed
command in my slice that I could reach runs as printed on the replay's
fixtures, every `--root-letters` / `--grown` case gives §5e's output or
refusal in §5e's order, and the advice texts give no wrong card, seat
binding or unrunnable command beyond the spec's own settled r1 M7. Two
Minors: a test gap on refusals 2 and 3's "lowest" pick, and a wrong
checker path in §5's preamble. One Nit.

## 1. Create-input table (printed command vs the built `mr`, run on fixtures)

Help checked: `mr create --help` shows `--root-letters <[N:]L,…>` and
`--grown <none>`, each with §5e's help text; `mr lost-or-stolen --help`
shows its own `--root-letters` help (§5f) and `--grown <none>`; `mr child
--help` shows `--letters <L,…>`. Clap: `create --grown none` and
`create --root-letters B` without a later-card flag give clap's
"required arguments … <--addendum-to <mr1>|--supersedes <mr1>>" (usage,
exit 2), as §5e says.

| Printed text (step) | Form | Run by | Result |
|---|---|---|---|
| T8, stdout checklist and kit notes (C) | `mr child --check --network N --letters L,… MR1_CARD` | `w14s1_t8_line_names_letters` (RN; R3 roots 1 and 2; root 2's plate on root 1's line exits 2), `w14s1_t8_letters_rule` (J4, hot seat) | exit 0, letters matched, no words |
| Root rehearsal line (C) | same form | `w14s1_root_rehearsal_line_names_letters` (RN, R3 x2) | exit 0 |
| "has no key" root tail (C) | `mr child --network N --letters L` | `w14s1_has_no_key_root_tail_letters` | exit 0, D's words only |
| RPI "The first sitting" 3 and 7, "When create refuses a root" 2.2, "Restoring" (two plates), "Rehearsing the root" 1 (C) | §5c's forms | `w14s1_proc_*` rows; RPI equals §5c (`fi_help_prints_the_thirteen_procedures_word_for_word` passes at C) | as §5c |
| AT28, one command per root (P) | `with root n's plate, mr child --check … --letters … <strings> --card …` | `w14s1_at28_per_root` (R3A x2, RA), `fj2_t21_two_roots` (RJS x2), my probe R3S2 x2 | exit 0 each |
| Successor rehearsal line (P) | `… --letters … MR1_CARD` per root | `w14s1_successor_rehearsal_line_per_root` (one root), `fj2_t21_two_roots` (two roots), probe R3S2 (two roots; swapped plates exit 2) | exit 0 |
| AT21 option (1), part 1b per value (P) | `create --addendum-to … --root-letters 1:… --root-letters 2:… …` | `w14s1_at21_per_value` | exit 0, R3A's card |
| AT47 part 1b, line 10, root line (P) | `create --supersedes … --root-letters …` | `w14s1_part1b_per_value` (R3, two values), `w14s1_at47_line10_root_letters`, `w14s1_at47_root_line_last_value` | exit 0 |
| Pages: root plate stolen 1, kept as lost, first steps (P) | `mr lost-or-stolen MR1_CARD … --root-letters …` | `w14s1_page_*` (R3's two values; RN) | exit 0 |
| Later-card line, `create` (L) | `<root values> --grown none` | `w14s1_later_card_line_root_run` (R3 → R3A), `w14s1_later_card_line_later_card` (RS → RSA, RA, R3A), `w14s1_at26b_values` (RN → RNR), probe (R3S2 → addendum, with retired R3) | exit 0, the same cards |
| Later-card line, `mr lost-or-stolen` (L) | `… --root-letters … --grown none` | `w14s1_later_card_line_root_run` (one root); two roots with `--grown none` only by my probe (R3S2 + `--card R3`: exit 0; without R3: AT87 for C, exit 1, its advice "give every card … retired cards included" followed: exit 0) | as §5f |
| G31, both clauses (L) | "run `create` again with its flags/values as printed" | `w14s1_g31_printed_back` (RA, R3A with the lines' flags) | exit 0, G31 echoes |

## 2. Case tables

**Parser** (each value probed on the built `mr` via `mr lost-or-stolen
--height 1 --time 1 --root-letters <v>`). Taken: `B,D`, `b, d`,
` B , D `, `B,B` (one B), `1:B,D`, `1: B`, `15:B` (then refusal 4, root 1
of 1 … 15). Refused with the `none` reason: `none`, ` NONE `, `1:none`,
`x:none` (letters part is `none`: §5e literally). Refused with the
other reason: `16:B`, `0:B`, `01:B`, `+1:B`, ` 1:B`, `1 :B`, `1:`, ``,
`A`, `Q`, `B,,D`, `B,D,`, `B;D`, `1:B:D`, `1:B,D,none`, `1:B D`,
full-width `１:B` and `1:Ｂ`. `-1:B` is clap's "unexpected argument". All
match §5e.

**The four refusals and their order** (probed): `B C` and `B 1:C` and
`1:C B` → rule 1; `1:B 1:C` → rule 2 root 1; `2:B 2:C 1:D 1:E` → rule 2
root 1; `1:B 2:B` → rule 3 B, 1 and 2; `1:B,C 2:C 3:B` → B, 1 and 3;
`1:D 2:B,D 3:B` → B, 2 and 3; `1:B 3:C` → rule 4 root 2, 1 … 3; `2:B` →
root 1, 1 … 2; `B 1:C 1:D` → rule 1 before 2; `1:B 3:B` → rule 3 before
4; `3:B 1:C 2:D` → taken. `create`: the required refusal before rules
1-4, rules 1-4 before the `--grown` repeat (probed); `mr lost-or-stolen`:
rules 1-4 and the repeat before step 2 (`lost_or_stolen.rs` `run`, and
`w14s1_lost_root_letters_refusal_order`). All match §5e/§5f. Gap: M1.

**Union.** Every reader takes `RootLetters::union()` (create
`chainrun.rs:618` feeds AT87c, root-made seats, AT26b's <seats>, AT22,
the new-root map; `lost.rs:383`, `lost_or_stolen.rs:518`); only AT28, the
successor rehearsal line, G31 and the later-card line read `roots()`.
Probed end to end on two roots: a new-root successor of R3 keeping root
2's @2 and @4 prints AT26b "root-made seats @0, @1, @2, @3, @4, @5 and
@6", then G31 "this set has 2 roots", then AT22 for @2 and @4, exit 1.

**Later-card line.** First card one root → bare (RN); two roots → `n:`
(R3); new-root successor → the new root's mask only (RNR); addendum or
successor without `--root -`: bare → bare (RA, RS), two values → `n:`
(R3A; probe R3S2, root 1's replaced C kept in its value), lone `1:` →
bare (probe; N1), none given → no line (A; probe RS without it, also no
rehearsal line); only the creator's kit; right after the block table,
before the rehearsal line and AT72/AT73. All as §5e.

**G31.** Bare and per-root values; lone `1:` prints `--root-letters
1:B,D`, "1 root" (probe; N1); none → the "none" form; first card → none;
after AT26b on a `--supersedes --root -` run; refuses nothing (runs exit
0). As §5e.

## 3. Advice lens

Followed literally: AT87c (`create`) and AT87 (`mr lost-or-stolen`)
"copy the values again / give every card … with `--card`" (run, above);
AT26b and G31 "run `create` again with its values/flags as printed" (the
tests run them); AT34 and the gone seat's <why> "add the `--root-letters`
values" (rows run them); AT47 line 10 "after `--no-other-addenda`" (row
runs it); RPI "Restoring" two plates "another root's plate exits 2"
(probed: exit 2, AT20's text, the parked r1 M2); RPI "Later cards" and
the journal page's FLAGS (rows). No wrong card or seat binding.

Kits made before stage 1: a no-root kit has no later-card line, so G31's
"none" form is right for it; a one-root kit of a one-letter root (walk 2b
gives the same child) gives `--root-letters B`, read as one root, and its
old T8/rehearsal `mr child --check` without `--letters` still checks the
whole mask. A root of two or more letters is "re-make it" (spec §5c,
L14689, RF L97). The remaining case is outside the plan: see the last
section.

## 4. Findings

### M1 [plan] Refusals 2 and 3: no leg can fail on the "lowest" pick

Location: §8.2, `w14s1_root_letters_root_twice_refused` (plan L9311) and
`w14s1_root_letters_letter_in_two_roots_refused` (L9323); §4.5 P.5/P.6
(L749-L750). §5e: rule 2's <n> is "the lowest such number"; rule 3's <L>
is "the lowest such letter". Each row's legs have only one repeated root
(root 1) and one shared letter, so no leg tells the lowest from any other.

Shown: at GREEN L, `twice.first()` → `twice.last()`
(`chain_text.rs:2332`) and, separately, `for letter in 1..=15u8` →
`for letter in (1..=15u8).rev()` (`:2339`). Each run the whole suite
(nextest, 4303 = 4301 + 2 probes): **4303 passed** each time. The mutants
print `root 2 is given twice` for `1:B 1:C 2:D 2:E` and `letter C` for
`1:B,C 2:B,C`; §5e requires root 1 and letter B.

Minor, not Important (RULES likelihood test): (1) it fails closed: a
usage refusal, exit 2, its text still naming a true repeat; (2) no
command prints wrong; (3) it needs two copying slips in one command
(two roots each given twice, or two letters each in two roots' values).

Fix: in §8.2 add the legs `for vals in [["2:B", "2:C", "1:D", "1:E"]]
{ … p_usage(&o, &p_rule2(1)); }` and `let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &["1:B,C", "2:B,C"]), ""); p_usage(&o, &p_rule3('B', 1, 2));`;
in §3.4's plan-owned TRACE edits add to rows L7223/L7224 "; with `2:B
--root-letters 2:C --root-letters 1:D --root-letters 1:E`: root 1" and
"; with `1:B,C --root-letters 2:B,C`: letter B, roots 1 and 2"; in §4.5
add "**P.5b** chain_text.rs:2332: `twice.first()` -> `twice.last()`" and
"**P.6b** chain_text.rs:2339: `for letter in 1..=15u8 {` -> `for letter in (1..=15u8).rev() {`".

### M2 [plan] §5's preamble names a checker step 1 never writes

Location: plan L865 (`python3 design/plan-w14s1-check.py $S
target/gate/$S.log`) and L869 ("`design/plan-w14s1-check.py` (written by
step 1, edit R1)"). Step 1 writes `design/w14-tools/stage1steps.py` (edit
R209, L13099; RED commit `2d328db4`'s stat); every step block, Steps 4-6
included (L2035, L2290, L3650), runs that path, and §4.2 (L466) names it.
`design/plan-w14s1-check.py` does not exist at any step. Minor: the
blocks are right, and a Sonnet that runs the preamble's line gets "can't
open file" and stops (fails closed); it costs a stop-and-ask round, not
a wrong build. Fix: L865 → `python3 design/w14-tools/stage1steps.py $S
target/gate/$S.log`; L869 → "`design/w14-tools/stage1steps.py` (written
by step 1, edit R209)".

### N1 [plan] A lone `1:` value's later-card line and G31 are unpinned

§5e: a lone `1:` value is a one-root set's (the later-card line prints it
bare) and G31 prints it "as part 1b prints them" (keeping `1:`).
`w14s1_flag_root_letters_values` gives RA `1:B,D` but compares only card
strings. Probed correct (line `--root-letters B,D --grown none`, G31
`` `--root-letters 1:B,D` ``; this set has 1 root). Today no code branch
separates a lone `1:` from the bare list (both go through `roots()`), so
nothing can fail yet. Fix (optional): in `w14s1_later_card_line_later_card`
add RA's command with `1:B,D`: `k_note(…) == k_later_card_line(1,
"--root-letters B,D")` and `has_line(stdout, k_g31("--root-letters 1:B,D", 1))`.

## 5. Settled facts relied on, not re-derived

The replay's step outputs (brief); RPI and the J2/J3 pages equal the spec
(their word-for-word rows pass at C/P); §11.1's settled spec text,
including AT21's "root 1", AT22's "your old root" and AT20's swapped-plate
text (r1 M2, parked to stage 3).

## Outside this slice (ungraded)

- Pre-stage-1 kits of a multi-root set whose roots each have one letter
  (walk 2b leaves those children unchanged, and §5c's "re-make it",
  L14689, covers only roots of two or more letters): such a kit's
  later-card line is the bare union, which stage 1 reads as one root, so
  AT28 prints `with root 1's plate, … --letters <both roots' letters>`,
  which exits 2 with every plate. That is the spec's settled r1 M7 (RF
  L97: no real card), but plan §3.3 (L360-L365) says r1 M7 leaves "no
  printed command fails as printed", and the plan's own
  `w14s1_at28_root_off_card_not_named` pins that command's exit 2.
  This is for S1, who covers §3.
- Cleanup owed: the `rm -rf` hook blocked removing
  `/scratch/cache/w14s1-plan-r1-s3-target` (a reflink copy, about 8 GB
  apparent) and `/scratch/cache/w14s1-plan-r1-s3/` (probe and mutation
  logs). The worktree itself was removed with `git worktree remove`.
