# Section P: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_p`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`c54b294f`). It adds 2 TRACE rows to section "Fold J, slice J3" (the new
rows of section P, also in `P-red.md` and in `P-green.md`'s *Rows homed
here*, both homed P: `fj3_proc_ms_encode_runs`, r1 M-8's `ms encode`
part; `fj3_proc_first_steps_live_card`, r3 M-3), and one disposition line
to each of the three FOLLOWUPS entries whose deferred minors this section
was given (`mr-fold-j3-spec-r1-deferred-minors` M-8's `ms encode` part
and M-9; `mr-fold-j3-spec-r3-deferred-minors` M-3 and M-6;
`mr-fold-j3-spec-asides` A1 and A3). The row-text fix of
`fj3_proc_page_heir_chain` is E800 in `P-red.md`, not here. No spec edit.

```python
def part_p():
    # ---- TRACE rows (section P): after `fj3_proc_rpi_forgotten_and_later_cards`.
    rep(TRACE,
        "| fj3_proc_rpi_forgotten_and_later_cards | |\n",
        "| fj3_proc_rpi_forgotten_and_later_cards | |\n"
        "| §5f | L24004 | \"engrave an ordinary ms1 plate of each root-made seed from its signer (`ms encode --phrase -`)\" | (r1 M-8, run what you print) `mr procedure a-lost-item-kept-as-lost` and `mr procedure a-forgotten-passphrase` each hold route (a)'s sentence and print the command `ms encode --phrase -`; run as printed (ms-cli: `MR_TEST_MS_BIN`, else `/scratch/cache/ci-tools/bin/ms`; required under `MR_REQUIRE_TOOLS`) with the words of each root-made seed of RN on stdin (FX1's children B and D on testnet, no passphrase): exit 0, its first stdout line that seed's ms1 plate (ms-codec, in process); `mr verify <RN's strings> --network testnet --seeds <B's ms1 plate> <D's ms1 plate>`: exit 0 | O | FJ3 | fj3_proc_ms_encode_runs | |\n"
        "| §5f | L23846 | \"which `mr export` with every card names live\" | (r3 M-3, run what you print) Bob's kit after S, N given first: `mr export <N's strings> --card <S's strings> --network testnet` + tip: exit 1, stderr's line \"mr: export needs the keys: --keys MK1_PLATES or --seeds SEEDS\", nothing on stdout; with the refusal's `--seeds`, \"<seed C's words>\": exit 1, a stderr line starting \"mr: nothing to export for cards 1, 2: no member of them derives from the keys and seeds given\", and a warning for each missing seat (card 1's @0 letter B and @2 letter F, card 2's @0 letter B and @2 letter H) holding \"give its mk1 plate with `--keys`\"; with `--keys <B-plate> <F-plate> <H-plate>` added: exit 0, stdout's line \"live card: <dS> (set <idS>)\"; then the first command of `mr procedure something-is-lost-or-stolen-first-steps` with MR1_CARD = S's strings, ITEM = `ms1@2`, OTHER_CARD = N's strings, SEATS = `@0`, NET = testnet, the tip: exit 0, no stderr line holds \"is retired\" | P | FJ3 | fj3_proc_first_steps_live_card | |\n")
    # ---- FOLLOWUPS: the deferred minors section P was given.
    rep_in_entry(
        "mr-fold-j3-spec-r1-deferred-minors",
        "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC",
        "- **J3 plan, step P:** M-8's `ms encode --phrase -` part decided (row `fj3_proc_ms_encode_runs`: route (a)'s command, printed on the pages \"A lost item, kept as lost\" and \"A forgotten passphrase\", run as printed under ms-cli with each root-made seed of RN; its plate is the seed's, and `mr verify` restores RN from the two plates; M-8's `--retire-child` and AT48 second-form parts are steps S's and H's); M-9 left Minor (spec text only: T10 refuses the old root on every card made with fingerprints, the default, rows `fj2_t10_old_root_on_sibling` and `fj2_t10_old_root_on_chain_card`; on a card made with `--no-fingerprints` T10 compares nothing and \"(T10 refuses it)\" is false, but the page's own instruction, \"Do not give it to `--root`\", is right, and a wrong card needs the holder to act against it on such a card; owning phase the wording review).\n"
        "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC")
    rep_in_entry(
        "mr-fold-j3-spec-r3-deferred-minors",
        "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC",
        "- **J3 plan, step P:** M-3 decided within the spec (row `fj3_proc_first_steps_live_card`: `mr export` with every card, completed by its two refusals' remedies, names the live card, and the first-steps command runs with it as MR1_CARD); M-6 left Minor (procedure 2, step 2, names `mr member … --for-spend` with §5d's \"…\" for the rest of the command, which the heir page and §7a give; `member --for-spend` prints the line it quotes, measured on RV as \"warning: key @1 alone spends now\"; no printed command fails and no card is wrong; owning phase the wording review).\n"
        "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC")
    rep_in_entry(
        "mr-fold-j3-spec-asides",
        "- **Owning phase:** per line, above.",
        "- **J3 plan, step P:** A1 left as frozen (Minor): RPI is the spec's §5c text, which row `fi_help_prints_the_thirteen_procedures_word_for_word` (un-ignored by step P) pins section by section, so `mr procedure restoring-from-the-root-plate` prints \"a move to a new seed set is fold J's\" in step 2 as §5c gives it; the route exists (`mr procedure replacing-a-seat`), and the sentence prints no command and changes no card; a §5c text fix for the wording review. A3 decided by J3-OPEN Q2 (option C′): AT48's lead is \"you cannot sweep <shape> now with the seeds you hold.\" (WORDING_REVIEW J3-WI1, \"as written\"), built by step H; no page prints the design note's lead.\n"
        "- **Owning phase:** per line, above.")
```

## Check (run by this section's author)

On a scratch copy of `c54b294f` (the lead's `planowned.py` with `part_p`
appended and run alone): every anchor once; `python3
scripts/trace-quote-check.py` after it: see `P-green.md` *Machine
checks* (0 new, 0 stale).
