# Section S: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_s`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`c54b294f`, and every TRACE anchor is a line of this section's own rows,
so no other wave-2 part touches it). It adds eight TRACE rows to section
"Fold J, slice J3" (every new row of section S: also in `S-red.md`, R617
to R624, and in `S-green.md`'s *Rows homed here*, all homed S, file
`fj3_at47.rs`, author S), and one disposition line to each of the three
deferred-minor entries this section was given. The row-text fixes of
`fj3_at47_root_line_runs` and of the fixture line it reads (TRACE's
`root_with_letters("C,E")`, which the helper refuses: it takes the
letters without commas, measured) are E601 and E602 in `S-red.md`, not
here. Machine-checked by this section's author on a scratch copy of
`c54b294f` (*Check*, below).

```python
def part_s():
    # ---- TRACE rows (section S): after `fj3_at47_check3_form`.
    rep(TRACE,
        "| fj3_at47_check3_form | |\n",
        "| fj3_at47_check3_form | |\n"
        "| §5f | L23630 | \"every seat AT41 lists (the compromised seats) and every seat AT43 lists (the gone seats of the live chain), each once, ascending\" | (plan step S, lesson (a): <R>'s two sources apart and both) N, `ms1@2 --held @0` (AT41's list only): the command line is \"then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): `mr create --supersedes <N's strings> --no-other-addenda --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …`\" and the consent clause; N, `--destroyed ms1@0 --destroyed signer@0 --held @1` (AT43's list only): after \"next:\" exactly \"seat @0: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest\", line 5, \"seat @0 (letter A): export its key at m/270028'/1'/32'\", the command line with `--replace @0 --keys @0=KEY --word1 @0=WORD1` and line 10; N, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1` (both): exactly the @0 line, \"seat @2: fresh letter D: choose word 1 from D's words (copy … divide), and dice or pills for the rest\", line 5, \"seat @0 (letter A): export its key at m/270028'/1'/32'\", \"seat @2 (letter D): export its key at m/270028'/1'/34'\", the command line with `--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1` and line 10 | O | FJ3 | fj3_at47_r_sources | |\n"
        "| §5f | L23641 | \"*replaced* when `@<p>` is in <R>, or the parent fills no seat and is named plain by a letter item or both its carriers are destroyed; *kept* otherwise\" | (plan step S, lesson (a): each trigger of the parent's fate) HN, `--destroyed ms1@0 --destroyed signer@0 --held @1` (`@<p>` in <R> through AT43): a line starting \"seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of A, seat @0's new seed, never another child of B, \" and the command line \"then run this, KEY …: `mr create --supersedes <HN's strings> --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`\" and the consent clause; HS, `--destroyed ms1@E --destroyed signer@E --held @0,@1` (both carriers): the first line after \"next:\" is \"the hot seat's new parent seed, which fills no seat: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest; list it in your creator role\" and a line starts \"seat @2 is the hot seat and its parent E, which fills no seat, is replaced: \"; HS, `hot --held @0,@1` (kept, a parent filling no seat): after \"next:\" exactly H-K's hot line \"seat @2 is the hot seat: the successor takes the next hot child of E, above index 0, the stolen child's, with seed E in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes\\|no`; give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too; `--retire-child E/24/I` below names one other child of E, I its index: …\" (no `--hot-parent-fp`), \"then run this: `mr create --supersedes <HS's strings> --no-other-addenda --network testnet --replace @2 --hot-child E:24 --retire-child E/24/I …`\" with the consent clause, and line 10; HN, `--destroyed hot --held @0,@1` and HS, `--destroyed ms1@E --held @0,@1`: exit 0, no line \"next:\" | O | FJ3 | fj3_at47_fate_triggers | |\n"
        "| §5f | L23655 | \"if B … P then cannot give every letter the step needs, it takes A as usual and the root line does not print (condition (iii))\" | (plan step S, lessons (a) and (b): the A skip against conditions (ii) and (iii)) RN, `--destroyed root --destroyed signer@0 --root-letters B,D --held @1` (<R> = @0 lacks the root-made @1: condition (ii) fails): after \"next:\" exactly \"seat @0: fresh letter A: …\", line 5, \"seat @0 (letter A): export its key at m/270028'/1'/32'\" and the command line `mr create --supersedes <RN's strings> --no-other-addenda --network testnet --root-letters B,D --replace @0 --keys @0=KEY --word1 @0=WORD1 …` with the consent clause, no root line and no line 10; RN with three addenda whose new seats @2 … @13 take C, E, F, G, H, I, J, K, L, M, N and O (only A and P free), each as `--card`, `root --root-letters B,D --held @0` (condition (iii) fails): exactly \"seat @0: fresh letter A: …\", \"seat @1: fresh letter P: choose word 1 from P's words (useless … zoo), and dice or pills for the rest\", line 5, AT76 for @0 (A, m/270028'/1'/32') and @1 (P, m/270028'/1'/33'), and the command line `mr create --supersedes <RN's strings> --card <the first addendum's strings> --card <the second's> --card <the third's> --network testnet --root-letters B,D --replace @0 … --replace @1 … …` (no `--no-other-addenda`) with the consent clause; no root line, no line 10 | O | FJ3 | fj3_at47_root_line_conditions | |\n"
        "| §5f | L23646 | \"the positional card included when it is not the live base card, in the order given; then `--no-other-addenda` when none of them is an addendum of the live base card\" | (plan step S, lesson (a): <card strings> and <chain flags>) HN positional with `--card <HN1's strings>` (HN retired), `ms1@1 --held @0`: after \"next:\" exactly \"seat @1: fresh letter A: …\", line 5, \"seat @1 (letter A): export its key at m/270028'/1'/33'\", \"then run this, KEY …: `mr create --supersedes <HN1's strings> --card <HN's strings> --no-other-addenda --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …`\" with the consent clause, and line 10; N with `--card <A's strings>`, `ms1@2 --held @0`: the command `mr create --supersedes <N's strings> --card <A's strings> --network testnet --replace @2 --keys @2=KEY --word1 @2=WORD1 …` (no `--no-other-addenda`); (run what you print) it with KEY = A2r1, WORD1 = A1 and \"…\" = `--keys @0=B0r0 @1=C1r0 @3=G3r0 --role alice=creator:B --role bob=heir:C --role carol=cosigner:A --role dan=cosigner:G --hot-cold-seed --no-other-cards-on-these-paths --height H --time T`: exit 0, \"seat @2: letter A replaces F, round 1: a new seed (seed replacement)\"; N with `--card <N's strings>` (a card given twice is read once), `ms1@2 --held @0`: the command line of `fj3_at47_text_carry_over`, no `--card` | P | FJ3 | fj3_at47_chain_flags | |\n"
        "| §5f | L23685 | \"`--retire-child <P>/<len>/I` below names one other child of <P>, I its index\" | (plan step S; FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors` M-8, AT47's part; run what you print) `fj3_at47_hk_text`'s command with `--retire-child B/24/I` filled as `--retire-child B/24/1` and \"…\" as `fj3_at47_hk_runs`': exit 0; stdout holds \"seat @2 (hot): child 24/2 of B (letter <X2>) replaces child 24/0 of B (letter X0), round 1: a new child of the same parent\" (<X2> the letter of child 24/2 of B) | P | FJ3 | fj3_at47_hk_runs_retire_child | |\n"
        "| §5f | L23661 | \"and \\\"the hot seat's new parent seed\\\" when H-N's <P'> got none\" | (plan step S, lesson (a): AT17's <what> for H-N) HS with three addenda whose new seats @3 … @14 take every letter HS does not name, each as `--card`, `signer@E --held @0,@1`: exit 0; after \"next:\" exactly one line, \"no letter is free for the hot seat's new parent seed: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys\"; no command | O | FJ3 | fj3_at47_letters_short_new_parent | |\n"
        "| §5f | L23761 | \"a successor replaces its base card's seats too\" | (plan step S: the addendum form at step S, before steps O and G print the lines rows `fj3_addendum_needs_base` and `fj3_addendum_alone_gone_seat` check first) AH alone, `ms1@3 --held @0`: exit 0; after \"next:\" exactly \"card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command\", and nothing else of AT47; AH alone, `mk1@2 --held @0`: exit 0, no line \"next:\" | O | FJ3 | fj3_at47_addendum_form | |\n"
        "| §5f | L23744 | \"then, when `@<p>` is in <list>, \\\"; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it\\\"\" | (plan step S, lesson (a): the root line's hot clause and <map>'s `hot`) RH (root FX1 {B, D}; hot seat @2 a child of B), `root --root-letters B,D --held @1`: <R> = @0, @1 and @2; <P'> and <L1> the two lowest letters but A that RH does not name (B, D and the hot child's are named); a line starts \"seat @2 is the hot seat and its parent B (seat @0) is replaced: the successor takes a first hot child of <P'>, seat @0's new seed, never another child of B, \"; the command line holds \"--replace @2 --hot-child <P'>:24 --first-hot-child <P'> …`\"; AT47's last line is \"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <P'> and <L1>, and run the same command with `--root - --root-first-card --seat-map <P'>,<L1>,hot` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it\"; (run what you print) the command with KEY and WORD1 from `own_seed(<P'>, 0, \"\")` and `own_seed(<L1>, 1, \"\")` at round 1 and \"…\" = `--seeds \"<seed <P'>'s words>\" --role alice=creator:<P'>,<L1> --role bob=heir:<L1> --no-other-cards-on-these-paths --height H --time T`: exit 0; the root line's form (its backticked flags added after `--root-letters B,D`), KEY and WORD1 from `root_with_letters(\"<P'><L1>\")`'s children at round 1, \"…\" the roles, the sibling answer and the tip, stdin that root's words: exit 0 | P | FJ3 | fj3_at47_root_line_hot_parent | |\n")
    # ---- FOLLOWUPS: the deferred minors section S was given.
    rep_in_entry(
        "mr-fold-j3-spec-r1-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step S:** M-8's AT47 part decided with row "
        "`fj3_at47_hk_runs_retire_child` (H-K's command run with "
        "`--retire-child B/24/1`: exit 0, the new child above index 1); its "
        "other parts (AT48's second-form command, `ms encode --phrase -`) "
        "are steps H's and G's.\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-asides",
        "- **Owning phase:** per line, above.",
        "- **J3 plan, step S:** A2 built as written and asked: candidate "
        "question S-Q1 (`design/PLAN_build_fold-j3.md`, step S): §5f's "
        "letters rule counts only the cards given to the run, and `mr "
        "lost-or-stolen` takes no `--sibling`, so a letter a sibling set "
        "names reaches the printed command, which `create` then refuses with "
        "AT15 and its free letters (fails closed; measured).\n"
        "- **Owning phase:** per line, above.")
    rep_in_entry(
        "mr-fold-j3-spec-r3-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step S:** M-4's `hot`-line half left Minor: AT47 reads "
        "the live chain's hot entry only after step 7, and a retired "
        "positional card with no hot seat never reaches it with `hot` (AT79 "
        "refuses first: V's row `fj3_retired_hot_no_line`, measured at step "
        "S); AT47's hot line names the live entry's index (row "
        "`fj3_retired_hot_warning`, its HN1 leg).\n"
        "- **Why deferred:**")
```

## Check

On `/scratch/code/shibboleth/mr-j3-sec-S` (a scratch worktree of
`c54b294f`), measured by this section's author: see `S-green.md`
*Machine checks* (the part applied through `planowned.py`'s `rep` and
`rep_in_entry`, the FJ3 row count, and `scripts/trace-quote-check.py`).
