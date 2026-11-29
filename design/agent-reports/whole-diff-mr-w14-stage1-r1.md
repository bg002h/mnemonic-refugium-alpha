r1: 0C/0I/4M/1N

# Whole-diff review r1: W-14 stage 1 build + fold J11 (mr #114 `039eb1ef..c28c8ca6`, toolkit #117 `f21714c3`)

Reviewer: Opus, adversarial, read-only (brief
`refugium-coordinator/coordinator/briefs/w14-stage1-whole-diff-r1.md`). Built `mr 0.1.0-dev (c28c8ca6)`
in a detached worktree `/scratch/cache/w14s1-wd-r1` (target `/scratch/cache/w14s1-wd-r1-target`,
`--locked`, no `--release`). Fixtures RN, RA, RS, RNR, R3, R3A, R3S and three new ones (below) were
made by a throw-away probe test in a non-git copy of the tree (`git archive c28c8ca6`), then every
printed command named below was run by hand with the built `mr`. Worktree, targets, probe copy and
outputs are removed (`worktree remove --force` and `rm -r` exited 0; `git worktree list` holds no
`w14s1-wd-r1`). Nothing in any repo was edited or committed but this file.

**Answer to the one question.** Yes. The code implements §11.1 items 1-8 and E59 items 1-8 as the
spec words them; I found no wrong card, no wrong seat binding and no printed command that fails as
printed. The four Minors are pre-existing spec texts that stage 1's per-root `--letters` exposes or
leaves (each fails closed), and one documentation gap. No C or I.

New fixtures (testnet, the TRACE tip):
- **R3SA**: an addendum of R3S adding co-signer Kay at @7 (ordinary K), R3A's form, with R3S's
  later-card flags (`--root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none`).
- **R3NR**: R3's new-root carry-over successor, the AT47 root line followed literally: one new root
  `root_with_letters("IJKLMNO")`, `--root - --root-first-card --seat-map I,J,K,L,M,N,O`, both old
  values, every seat replaced at round 1, Alice `creator:I…O`, Bob `heir:L`, Carol `heir:O`.
- **R3+AT21**: R3A's command with `--root -` added.

## Critical and Important

None.

## Minor

**M1 [pre-existing: spec §5c "Rehearsing the root", §5e AT28 and the successor's rehearsal line,
frozen at `96fcc847`; exposed by stage 1]. A root plate taken for the wrong root now exits 2, and
only "Restoring from the root plate" routes exit 2.** Two root plates carry identical labels (R3's
kit: `label root 1's plate "may hold funds…"`, the same for root 2). Before stage 1 a bare
`mr child --check … MR1_CARD` passed with either plate (each checked its own mask). Now each command
names its root's `--letters`, so the other plate gives exit 2 with AT20. Measured on R3: the
rehearsal line's `mr child --check --network testnet --letters B,C,D,G,H MR1_CARD` with root 2's plate
gives exit 2 and `mr: this root's mask does not list B: this root makes only letters E and F, fixed in
its words. For a new person, make an ordinary seed at a letter no card of this set uses …, and add it
with `mr create --addendum-to``. The same happens for AT28 on R3A (root 1's command with plate 2: exit
2; root 2's with plate 1: exit 2) and for the successor's rehearsal line on R3S (plate 2: exit 2).
Followed literally:
- "Rehearsing the root" *If it fails* says to retype the passphrase and the string and check the
  network, then "go to 'A forgotten passphrase'". That page says to run `mr lost-or-stolen …
  --destroyed root` and then do a successor plus a sweep, or engrave ms1 plates of every root-made
  seed. That is costly, but safe.
- AT28's remedy, "a key was exported with a passphrase or from another seed: export it again with
  none and run `create` again", sends the holder round the same loop.
- AT20's "For a new person …" sentence does not apply on any of these paths.

Likelihood test:
1. It fails closed: exit 2, nothing engraved, and AT20 names the plate's letters.
2. Each printed command passes with the plate it names.
3. It needs two unusual conditions: (a) a set of two or more roots; (b) the holder takes the wrong
   plate, against "The first sitting" step 7 ("keep the plates apart, each at its own place, in the
   order the notes list the roots").

Hence Minor. Fix for the stage-2 spec: give "Rehearsing the root" *If it fails*, AT28 and the
successor's rehearsal line the restore page's branch: "If it exits 2 ("this root's mask does not
list L"): this plate is another root's; take the other root plate".

**M2 [pre-existing: AT29, `chain_text.rs:1600`, unchanged by this build]. "take the root plate out"
does not say which root (the brief asked for a grade; architect Q2 left it ungraded).** On a set of
two roots, AT29's `mr child --network testnet --letters E` gives exit 2 with root 1's plate (AT20:
"…does not list E: this root makes only letters B, C, D, G and H…"). With root 2's plate it gives
exit 0 and E's words, marked "not checked against any card". The key the holder then exports is
checked by `create --keys` against the card seat's fingerprint, so a wrong seed cannot get through.
Likelihood test:
1. It fails closed.
2. The command passes with the right plate.
3. It needs a set of two or more roots, plus AT29's own condition (a kept root-made heir or
   hot-parent seat on no signer of the holder's), plus the wrong plate taken first.

Hence Minor. Fix (stage 2): "take out the plate of the root that made {l} (`mr child --check` with
that root's `--letters` tells the plates apart)".

**M3 [pre-existing: AT21, spec §5e; `chain_text.rs` `at21` "root 1" fixed by spec].** On a set of two
old roots, AT21 option (2) says "replaces every seat root 1 made (@0, @1, @2, @3, @4, @5 and @6)". The
list includes @2 and @4, which old root 2 made. Measured: R3A's command plus `--root -` exits 1 with
that text. "root 1" is the run's typed root, but the list is the union of both old roots' seats. The
list and the command are right (every root-made seat is replaced, as AT22 requires), so the card is
right; only the noun is wrong. Fails closed (AT21 refuses, exit 1); needs two old roots plus an
addendum given `--root -`. Fix (stage 2): "replaces every seat this set's roots made (…)".

**M4 [pre-existing: spec §11.1 Build impact (10)'s lockstep list; toolkit #117].** The toolkit
chapter quotes AT87c, AT26b, `ROOT_LETTERS_NEEDED`, AT28, the one-root clause, the J11 forms and the
later-card line word for word. It does not quote several texts this build newly prints:
- G31, both forms (stdout line 1 of every later-card run);
- refusals 1 to 4 of the values read together;
- the parser's `none` reason;
- `--grown none`'s parser reason and its repeat text ("`--grown none` names no seed: give it
  alone").

grep of `45-mr.md` at `f21714c3`: 0 hits for "root values given", "give one bare list", "is given
twice: give one value", "has no value: give one value" and "names no seed". It is documentation only,
and it meets Build impact (10) as written. Fix: add them to "Later cards and roots (fold J, slice J2)"
in the stage-2 lockstep.

## Nit

**N1 [pre-existing: E59 item 3's heading versus its list].** §11.1 item 3's heading reads "Every
printed `mr child` names `--letters`". RPI still prints two bare forms. Neither is a `--check` run and
both run as printed (no card: every mask letter's words, exit 0); architect Q2c classes such bare
mentions as pointers:
- "The first sitting" worked example: "`mr child --network mainnet` prints B's and D's words";
- "When create refuses a root" step 2.1: "run `mr child` again on the offline computer".

## 1. Create-input table

Clap at `c28c8ca6`:
- `mr child [--check] [--network] [--letters <L,…>] [--card <mr1>] [MR1_CARD]...`;
- `create --root-letters <[N:]L,…>` (repeatable, `requires = later_card`), `--grown <none>`
  (repeatable, `requires = later_card`), `--horizon <years>`;
- `lost-or-stolen --root-letters <[N:]L,…>`, `--grown <none>`.

| Printed text (where) | Command / flags | Required inputs present | Run (measured) |
|---|---|---|---|
| T8, kit note and checklist (`error::t8_line`, `rootrun::checklist_lines`) | `mr child --check --network <net> --letters <mask> MR1_CARD` | yes | R3 root 1 `B,C,D,G,H` and root 2 `E,F`, both places; TRACE `w14s1_t8_line_names_letters` runs it |
| Root rehearsal line | same | yes | R3 per root; `w14s1_root_rehearsal_line_names_letters` |
| Has-no-key root tail | `mr child --network <net> --letters <L>` | yes (no card: words "not checked") | `w14s1_has_no_key_root_tail_letters` |
| J11, one root / two or more | `mr child --network <net> --letters <own> MR1_CARD`, per root | yes | R3: each command with its own plate exit 0, with the other exit 2; R3NR one-root form `--letters I,J,K,M,N` |
| Later-card line | `<root values> --grown none` for `create` and `lost-or-stolen` | both verbs take both | R3's flags on R3A, R3S, R3SA (exit 0); `mr lost-or-stolen <R3> root --root-letters 1:… --root-letters 2:E,F --grown none --held @0 …` exit 0 |
| AT28, per root | `mr child --check --network <net> --letters <ls> <new card> --card "<chain>"` | yes | R3A: plate 1 then plate 2 each exit 0, swapped each exit 2; R3SA: root 1 only (root 2 has no letter on the card), exit 0 |
| Successor's rehearsal line | `… --letters <ls> MR1_CARD` per root | yes | R3S with R3S's strings: plate 1 exit 0 (B, C, D, G, H matched); plate 2 exit 2 |
| AT21 (1) and (2), AT18 | part 1b one `--root-letters` per value, then `…` | `…` is the documented placeholder | R3A + `--root -`: (1) `… --root-letters 1:B,C,D,G,H --root-letters 2:E,F …`; `w14s1_at21_per_value` runs (1) |
| AT47 command and root line (`lost-or-stolen`) | part 1b per value; "added after the command's last `--root-letters` value" | yes | followed literally as R3NR: exit 0 |
| AT26b, G31, AT87c, AT87, AT34, gone-seat why, AT47 line 10, `ROOT_LETTERS_NEEDED`, the two helps | point at "the `--root-letters` values of the line "later cards …" … as printed" | the line exists on every card of a root set (RA, RS, RNR, R3, R3A, R3S, R3SA, R3NR: one each) | the (P) rows below; R3SA |
| Pages (first sitting 3 and 7, refuses 2.2, restoring, rehearsing 1, adding a person 3, replacing, first steps, root stolen 1, kept as lost, journal setup) | as RPI and `fold_j_pages.in` | yes | TRACE rows run each; toolkit "pages: 26 checked, 0 differ" (gate) |
| Parser errors | "invalid value for '--grown <none>' at position 5 (not echoed): give `none`, …" | n/a | `create --addendum-to <RN> --grown nonee`: exit 2, position 5 = argv index, as spec |

No missing input, no nonexistent flag, and no placeholder that does not parse.

## 2. Case table

| Rule | Input | Output (measured or pinned) | Spec |
|---|---|---|---|
| Walk 2b | each letter from BASE(coin) | `grown()` matches the pseudo-code line for line (refuse G18 when coin > 1; miss spends its index; `hmac[0]>>4`; T3g) | §5c *Walk 2b* L14631-14676 |
| | `mr child` | all mask letters via `grown`, one at a time; AT20 before the passphrase prompt | §7 `mr child` |
| Horizon high bit | y 11…63 | `y&31` in 5 bits, then `y>>5`; decode adds 32 × bit, then refuses y < 11 | §3 *Horizon* |
| | 5 bits 0 or 10, high 1 | 32 / 42, valid | same |
| | cut inside the 5 bits | "the card header ends inside its horizon field" | same |
| | `create --horizon 64` | exit 1, "11 … 63" | §7 |
| | former floor vector | horizon 52, same set id as 20 | §3 *Reserved flags* |
| Per-root `--root-letters` | `none`, `0:none`, `:none`, `x:None`, `1 :none` | the `none` reason (letters part checked first), exit 2 | §5e L22356-22359 |
| | bad `<n>` or list | the value reason | same |
| | refusals 1→4 in order, before T2 | `chain_text::root_letters` in `rootrun::step1` and before `lost-or-stolen` step 2. Measured: `lost-or-stolen … --grown none --grown NONE --root-letters 1:B --root-letters 1:D` gives rule 2 first | §5e 1-4, *`--grown none`* |
| | lone `1:` | one root: AT28 clause, bare form in the later-card line | §5e "A lone `1:<letters>` value" |
| `--grown none` | `none` any case | taken; changes nothing | §5e |
| | other value | parser reason, exit 2 | same |
| | twice | after the root-letters refusals, exit 2 | same |
| | first card | clap conflict | same |
| Every printed `mr child --check` names `--letters` | T8, root rehearsal, AT28, successor rehearsal, page steps | all name it | E59 3; bare forms N1 |
| Later-card line | `--root` run | roots given, mask letters (R3: "2 roots: `--root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none`") | §5e L22472 |
| | later card + values | the run's values (R3A, R3S, R3SA: 2 roots) | same |
| | new-root successor from 2 roots | new root only (R3NR: "1 root: `--root-letters I,J,K,L,M,N,O --grown none`") | same ("the roots given") |
| | no `--root-letters`, no root | no line | same |
| G31 | every later-card run, after AT26b | R3NR: AT26b line 2, G31 line 3; R3A, R3S, R3SA: line 1 | §5e L22451 |
| AT28 per root | union-kept, per root, roots with none left out | R3SA names root 1 only | §5e *T21* |
| | one root | `AT28_ONE_ROOT` after "deposit anything: " | E59 7 |
| J11 | one root | unchanged form | §7 L27268 |
| | 2+ roots | one command per root with own letters, ascending | same |
| | root with none of her letters | not named, still the 2+ form (`card.roots.len()`) | same |
| | no own letter | no line | same |

No undecided or divergent cell.

## 3. Advice lens

Each new or changed text was followed literally.
- **J11 and P1/P2, "which plate is root 1".**
  - Root 1's command with root 2's plate gives exit 2 with AT20.
  - The page's exit-2 branch ("this plate is another root's; check as just said and try the other
    root plate") then routes to exit 0.
  - "To tell the plates apart" runs `mr child --check … --letters <root's rehearsal letters>`: the
    right plate exits 0, the other exits 2 (TRACE `w14s1_proc_restoring_two_root_plates`, and my
    runs).
  - Graded: no finding for J11 or the page. AT20's irrelevant "For a new person" sentence is in M1.
- **AT29.** M2.
- **Rehearsing the root, AT28 and the successor's rehearsal line with a swapped plate.** M1.
- **Later-card line → next later card on R3S (R3SA).**
  - With R3S's flags and `--no-other-retired-cards` but no retired card: exit 1, "replaced card
    74b1…, which is not given: give card … with `--card`". This is the chain refusal, and "Adding a
    person" step 3 already says to give every other card.
  - With `--card <R3> --no-other-retired-cards`: exit 0; G31 says 2 roots; AT28 names root 1 only.
    Running it: plate 1 exit 0, plate 2 exit 2.
- **AT47 root line on R3, both values ("added after the command's last `--root-letters`
  value").** R3NR exits 0. AT26b prints `--root-letters 1:B,C,D,G,H --root-letters 2:E,F`: root-made
  seats @0 … @6. T8 is `--letters I,J,K,L,M,N,O`, and the J11 line is the one-root form.
- **AT21 on two old roots.** M3.
- **AT87c's "or leave <L> out" on R3S's chain.** The card is right either way: E and F are on no
  live card, so no seat changes. G31 then says to stop. The way out AT87c also gives (the retired
  card with `--card`) resolves it. No finding.

## 4. Run what you print

- **W14S1 printed-command rows.** All run a printed command, except the nine (P) rows held as "runs
  nothing printed": `w14s1_at26b_values`, `w14s1_at34_text`, `w14s1_at87_text`, `w14s1_at87c_text`,
  `w14s1_g31_printed_back`, `w14s1_gone_seat_why_root_letters`, `w14s1_later_card_line_later_card`,
  `w14s1_proc_restoring_later_cards`, `w14s1_root_letters_needed_text`. I read three of them
  (g31, later_card_line_later_card, at26b): each takes the flags out of the printed line, runs its own
  command with them, and asserts exit 0 and the card's strings. This is the documented limit of
  definition 2, not a gap.
- **Pre-existing rows still allowlisted "runs nothing printed" whose pinned text this build
  rewrote (18):**
  - `fj2_at21_without_root_letters`
  - `fj2_flag_root_letters_values`
  - `fj2_flag_root_with_later_card`
  - `fj2_proc_list_and_help`
  - `fj2_proc_page_replacing_a_seat`
  - `fj2_root_letters_every_kit_line`
  - `fj2_root_letters_printed_back`
  - `fj3_at47_fate_triggers`
  - `fj3_at47_hk_text`
  - `fj3_at47_hn_text`
  - `fj3_at47_hs_text`
  - `fj3_at47_root_line`
  - `fj3_at47_root_line_conditions`
  - `fj3_at47_r_sources`
  - `fj3_at47_text_carry_over`
  - `fj3_od_at43_compromised_older_epoch`
  - `fj3_od_at43_reads_e_s`
  - `fj3_proc_list_and_help`

  The changed command forms in them are run by W14S1 rows: part 1b (`w14s1_part1b_per_value`), the
  root line (`w14s1_at47_root_line_last_value`), AT21 (1) (`w14s1_at21_per_value`), the replacing
  page (`w14s1_page_replacing_a_seat_flags`) and AT26b. AT21 (2)'s "run this command again with the
  values … and it prints that successor's command" has no row that runs the re-run and then its
  successor command. I measured the re-run on R3A; its new-root form ran as R3NR. Not graded:
  pre-existing allowlist.
- The build removed 10 pre-existing allowlist lines (`fi_checklist_t8_line`, `fi_kits_*`,
  `fj2_t21_at28_addendum`, …), whose tests now run the printed `mr child` (e.g. `fi7_kits.rs`
  `run_check`).

## 5. Tests can fail (spot checks)

- **No vacuous patterns.** In `w14s1_cli.rs` and `w14s1_codec.rs` there is no `contains("")`, no
  `return;` skip and no `#[ignore]`.
- **`w14s1_j11_line_per_root`.**
  - It asserts the whole line, and that Bob's and Carol's kits have no J11 line.
  - It runs each command with both plates and asserts exit codes 0 and 2, AT20's letter, and the
    words present and absent.
- **`w14s1_j11_line_root_without_own_letters`** asserts the 2+ form with root 1 alone. The
  architect's mutant `own.len()==1` was killed.
- **`w14s1_proc_restoring_one_command_per_plate`** asserts P1 and P2, the absence of "names letters
  of two roots", and exit 2 then 0.
- **`w14s1_hdr_horizon_too_small_after_high_bit`** and **`w14s1_hdr_no_floor_refusal`** use exact
  `Error` values and texts for every low4, and 32/42/52.
- **`w14s1_g31_printed_back`, `w14s1_later_card_line_*`, `w14s1_at21_per_value`, `w14s1_at26b_values`
  and `fj2_t21_two_roots`** use exact lines plus `made_from(...).strings ==` the fixture's.
- **The `fj2_guard` j3b pair** is asserted once in the base and once in the head (`g_once`), so a
  missing or doubled J11 line fails.

No assertion on a value the code never writes.

## 6. Deferred minors in touched text (re-graded)

- **`w14-stage1-plan-r2-deferred-minors`:**
  - S2 N1: `header.rs` L49 still says decode refuses "reserved flags set". No decode path returns
    `ReservedFlag` now (grep: only its definition). Stays N.
  - S3 M1: the `none` reason's precedence over a bad `<n>` is still unpinned. Measured behaviour
    matches the spec (`0:none`, `:none`, `x:None` and `1 :none` give the `none` reason). Stays M.
  - The rest are plan text: moot.
- **`w14-stage1-plan-r3-deferred-minors`:** A M1 (`fj2_t21_two_roots`) is moot. The test pins a
  two-root AT28 without the clause, which is right for two values. The rest are plan text: moot.
- **`w14-design-r1-deferred-minors`:** create-advice M5 (`upgrade` and `--grown`) is touched: upgrade
  passes `grown: Vec::new()` and has no flag, consistent with `--grown` being for later cards only.
  It stays M, for stage 2. No other item's text was touched.

None is now C or I.

## Out of scope (ungraded)

The successor commands `mr` prints (AT47, AT21 (2), AT18) carry part 1b but not `--grown none`. That
is spec-correct for stage 1, but stage 5's G30, which makes `--grown` required, will need them to
carry it, or they will fail as printed then.
