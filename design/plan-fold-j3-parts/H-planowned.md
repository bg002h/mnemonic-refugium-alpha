# Section H: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_h`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`c54b294f`, checked by running it on a scratch copy, *Check* below). It adds
four TRACE rows to section "Fold J, slice J3" (every new row of section H:
also in `H-red.md` as R916 to R919 and in `H-green.md`'s *Rows homed
here*, all homed H) and one disposition line to each of the four
deferred-minor entries this section was given. No spec edit; no TRACE row
text of an existing row changes (no E block: section H measured none of
its rows false).

```python
def part_h():
    # ---- TRACE rows (section H): after `fj3_compute_renumbered_shape`.
    rep(TRACE,
        "| fj3_compute_renumbered_shape | |\n",
        "| fj3_compute_renumbered_shape | |\n"
        "| §5f | L23780 | \"once it is <d> days old\" | (plan step H, lesson (a): AT48's first form on a time lock, its second form's opening with both parts, and the older-epoch line after the first line it could change; J3-OPEN-R1 Q4, option A) TL (`mr create --network testnet --shapes TL.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths` with the tip; `TL.shapes` two blocks: `wsh(or_d(pk(@0),and_v(v:pk(@1),older(4211179))))`, C's path a relative time lock of 16,875 units of 512 s, 100 days; and `template wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1001000),older(52560)))))`, `slots none`, `delta-blocks 52560`), `signer@0 --held @1`: exit 0; these four lines, next to each other in this order: \"you can sweep every deposit to shape 0 older than 100 days now with the seeds you hold, by its C path, and each younger deposit once it is 100 days old: sweep with `mr member <TL's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`.\", the \"E and S\" line exactly as §5f *AT48* gives it (from \"E and S: the epoch and slot of a member that holds funds\" to \"never to a card this run names in its sweep order\"), \"you cannot sweep shape 1 now with the seeds you hold. Its C path opens to you at height 1,001,000, and 52560 blocks after each deposit; then sweep it with `mr member <TL's strings> --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`.\" and \"a deposit at another epoch may open sooner or later: run `mr member <TL's strings> --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths\" (shape 0 has one epoch; shape 1's lock moves with e); exactly one line starts \"E and S: \" and one \"a deposit at another epoch\"; (run what you print) each AT48 command with E = 0, S = 0, THEIR_SEEDS \"<seed C's words>\", KIT_PLATES TL's kit plate for seat @0 and no KIT_SEAT_CHECKS: exit 0, the destination line \"destination (§7a): never a member of a compromised card\" and no line starting \"migrate on spend\"; shape 0's path list holds \"path @1: your seeds sign it; opens 100 days after each UTXO confirms\", shape 1's \"path @1: your seeds sign it; opens 2030-03-23 (6 days), then 328 days after each UTXO confirms\" | O | FJ3 | fj3_at48_time_and_both_forms | |\n"
        "| §5f | L23799 | \"<chain cards> is `--card <strings>` for each other card this run was given, in the order given\" | (plan step H, r1 M-2; lessons (a), (b): <chain cards> for a card that is not the positional one, and AT48's order) N positional with `--card <A's strings> --card <SA's strings>`, `signer@0 --held @1`: exit 0; AT48's six lines, in this order, start \"you can sweep every deposit to shape 1 of card <dN> \", \"you can sweep every deposit to shape 1 of card <dSA> \", \"you cannot sweep shape 0 of card <dN> \", \"you cannot sweep shape 0 of card <dA> \", \"you cannot sweep shape 0 of card <dSA> \" and \"you cannot sweep shape 2 of card <dSA> \" (the sweep order: the shapes `T_c` opens now, by card; then the others, by card, then shape); N's line is \"you can sweep every deposit to shape 1 of card <dN> older than 52560 blocks now with the seeds you hold, by its C path, and each younger deposit once it is 52560 blocks old: sweep with `mr member <N's strings> --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS --card <A's strings> --card <SA's strings>`.\" and SA's the same with <dSA>, `mr member <SA's strings>` and `--card <N's strings> --card <A's strings>` (the positional card included, in the order given; each flag value as §5d prints one); (run what you print) SA's command with E = 0, S = 0, THEIR_SEEDS \"<seed C's words>\", KIT_PLATES B-plate, SA's kit plate for seat @2 and A's kit plate for seat @3 (a successor prints plates for its new seats only) and no KIT_SEAT_CHECKS: exit 0, \"path @1: your seeds sign it; opens 328 days after each UTXO confirms\", the destination line and no line starting \"migrate on spend\" | P | FJ3 | fj3_at48_chain_cards_order | |\n"
        "| §5f | L23349 | \"print once, right after that line\" | (plan step H, lesson (a): two AT48 lines a member at another epoch could change; r3 M-1) OM, `signer@0 --held @1`: exit 0; four lines, next to each other in this order: \"you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OM's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`.\", \"a deposit at another epoch may open sooner or later: run `mr member <OM's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths\", the line starting \"E and S: \", and \"you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.\" (at member (0, 0) shape 1's F path is open and F, not in `T_c`, not gone, could sign it, so that line could change too); exactly one line starts \"a deposit at another epoch\"; OM, `signer@0 --held none` (only member (0, 0) changes shape 0's line: C's path open, C able to sign it; and the line prints no command): exit 0; \"you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.\", then the same older-epoch line as above, then the line starting \"E and S: \" (the older-epoch line included); exactly one line starts \"a deposit at another epoch\" | O | FJ3 | fj3_at48_older_epoch_once | |\n"
        "| §5f | L23161 | \"run this again with the live card <d′> as the card and this one with `--card`\" | (plan step H, r3 M-5's `fj3_at48_r_empty` half: run what you print) the re-run `fj3_at48_r_empty`'s `--destroyed` warnings print, S positional with `--card <N's strings>`, `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; no stderr line holds \"is retired\"; stdout has the line \"then make a successor replacing seats @2\" (H's plate and signer destroyed: seat @2 of the live chain is gone) | P | FJ3 | fj3_at48_r_empty_destroyed_rerun | |\n")
    # ---- FOLLOWUPS: the deferred minors given to section H.
    rep_in_entry(
        "mr-fold-j3-spec-r1-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step H:** M-2 decided within the spec (*AT48*'s <chain "
        "cards> is every other card the run was given, the positional card "
        "included, in the order given; plan decision H-D4; row "
        "`fj3_at48_chain_cards_order`, which runs SA's command); M-8's AT48 "
        "part decided by rows (the second form's command run at E = 1 and E "
        "= 0, `fj3_od_at48_reads_e_s`; the first form's on a time lock and "
        "the second form's both-parts form, `fj3_at48_time_and_both_forms`); "
        "M-11 left Minor (measured: the command with the hot seat in neither "
        "THEIR_SEEDS nor KIT_PLATES exits 1 naming the hot seat and its "
        "remedies; the gloss's KIT_PLATES covers the hot seat's mk1 plate).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r2-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step H:** M-4 left Minor, the row as written (measured: "
        "with `--held @0,@1,@2` <U> signs shape 1's B path now and no AT48 "
        "line prints, so the proposed fix leaves no command to run; "
        "THEIR_SEEDS fills the printed command whatever `--held` names).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r3-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step H:** M-1 left Minor, built as §5f writes it "
        "(J3-OPEN-R1 Q4, option A, \"print once\"; rows "
        "`fj3_at48_older_epoch_once`, `fj3_at48_time_and_both_forms`); M-2 "
        "left Minor (under `--held none` AT48 prints no command; `--seeds` "
        "with no value is clap's usage refusal, exit 2); M-5's "
        "`fj3_at48_r_empty` half decided with row "
        "`fj3_at48_r_empty_destroyed_rerun` (the re-run the `--destroyed` "
        "warnings print).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r4-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step H:** N-1 left a Nit, no row change (the rows give "
        "OD's two-string plate as one quoted value, as they say; measured: "
        "its first string alone exits 1, naming the plate's other strings; "
        "`fj3_od_at43_compromised_older_epoch` asserts two strings); M-4 "
        "left Minor (J3-OPEN-R3 Q1, option B binds; row "
        "`fj3_om_at43_not_compromised_older_epoch` pins the plain form).\n"
        "- **Why deferred:**")
```

## Check (run by this section's author)

`part_h` was run on a scratch copy of `c54b294f`'s `design/` with
`planowned.py`'s `rep` and `rep_in_entry`, then the quote check on the
result; output under *Machine checks* in `H-green.md` (the four quotes are
found; no new miss).
