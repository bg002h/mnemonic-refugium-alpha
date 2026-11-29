# Section G: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_g`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`c54b294f`, and no earlier part of wave 2 is expected to change it). It
adds 11 TRACE rows to section "Fold J, slice J3" (every new row of
section G: also in `G-red.md` and in `G-green.md`'s *Rows homed here*,
all homed G), fixtures GT and GW to TRACE's fixture list, and one
disposition line to each of the three deferred-minor entries this
section was given. Machine-checked by this section's author on a scratch
copy of `c54b294f` (*Check*, below). No E block: no TRACE row of this
section is false as written.

```python
def part_g():
    # ---- TRACE fixtures: GT and GW (plan step G), before SK, RVR and OL.
    rep(TRACE,
        "- SK, RVR and OL (the J3 plan's cross-verb audit, FOLLOWUPS\n",
        "- GT (plan step G, AT43's forms): `mr create --network testnet --shapes\n"
        "  GT.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role\n"
        "  alice=creator:B --role bob=heir:C --accept-set-end\n"
        "  --no-other-cards-on-these-paths` with the tip, `GT.shapes` three\n"
        "  blocks: `template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))`,\n"
        "  `slots none`, `delta-seconds 31536000`; `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(4255054))))`\n"
        "  (a time lock of 60,750 units of 512 s, 360 days); and `template\n"
        "  wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1001000),older(52560)))))`,\n"
        "  `slots none`, `delta-blocks 52560` (`--accept-set-end`: shape 0's\n"
        "  time delta ends before the tip plus the horizon). The fixture\n"
        "  asserts that `create` prints \"slot 0: the @1 path opens at time\n"
        "  1,950,000,000 (≈ 2031-10-17)\".\n"
        "- GW (plan step G, AT43's <path>): `mr create --network testnet\n"
        "  --shapes GW.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0 @2=F2r0\n"
        "  --role alice=creator:B --role bob=heir:C --role carol=cosigner:F\n"
        "  --no-other-cards-on-these-paths` with the tip, `GW.shapes` four\n"
        "  blocks: `wsh(or_i(and_v(v:pk(@0),pk(@1)),and_v(v:pkh(@2),older(52560))))`,\n"
        "  `wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2)))`,\n"
        "  `wsh(and_v(v:pk(@0),multi(1,@1,@2)))` and\n"
        "  `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))`.\n"
        "- SK, RVR and OL (the J3 plan's cross-verb audit, FOLLOWUPS\n")
    # ---- TRACE rows (section G): after `fj3_destroyed_root_letters_rerun`.
    gone_b = (r'''"seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; '''
              r'''if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters '''
              r'''from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, '''
              r'''on a signer or its own ms1 plate, runs this again ''')
    rows = [
        r'''| §5f | L23464 | "frozen until time <t> (≈ <date>)" | (plan step G, lesson (a): AT43's time-axis, relative-time and both forms) GT, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; in this order "shape 0: frozen until time 1,950,000,000 (≈ 2031-10-17), then spendable by C (its C path)", "shape 1: spendable by C 360 days after each deposit (its C path)" (60,750 units of 512 s, rounded down to days), "shape 2: frozen until height 1,001,000, then spendable by C 52560 blocks after each deposit (its C path)", "then make a successor replacing seats @0"; no line starts "sweep shape "; OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; "shape 0: frozen until height 1,051,560, then spendable by C (its C path)" (read at (e_0, 0), e_0 = 1, not at (0, 0)) | O | FJ3 | fj3_destroyed_at43_time_forms | |''',
        r'''| §5f | L23486 | "for a root-made seed whose own ms1 plate no `ms1@` item named, else" | (plan step G, lesson (a): <why>'s two forms and its `--root-letters` clause, each against its own trigger) RN, `--destroyed root --destroyed ms1@0 --destroyed signer@0 --root-letters B,D --held @1`: exit 0; the line "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone" (B is root-made, but an `ms1@` item names its ms1 plate; the run has `--root-letters`: no clause); RN, `--destroyed ms1@1 --destroyed signer@1 --root-letters B --held none`: exit 0; the line "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone" (D is not root-made on a run that has `--root-letters`: no clause) | O | FJ3 | fj3_destroyed_gone_why_forms | |''',
        r'''| §5f | L23317 | "the hot seat is gone when its parent seed has no carrier left, `hot` is given with `--destroyed`, and `@<h>` is not in `--held`" | (plan step G, lesson (a): each condition failing alone; `@<h>` in `--held` is `fj3_carriers_held_hot_seat`, all three holding `fj3_hot_counted_as_gone_line`) HS, `--destroyed ms1@E --destroyed hot --held none` (E keeps its signer): exit 0; in this order "no seat is left without a plate or signer: every shape spends as before", "the hot device is gone: set up the hot wallet again on a new device from E's same child", "E now exists only on its holder's signer: tell them to engrave a plate now" (AT50, at the hot seat, the lowest seat E fills); no line starts "seat @2 (hot): counted as gone"; HS, `--destroyed ms1@E --destroyed signer@E --held none` (`hot` not destroyed): exit 0; "no seat is left without a plate or signer: every shape spends as before"; no line starts "seat @2 (hot): counted as gone", "shape 0:", "shape 1:" or "then make a successor" (FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` M-1: the successor line is AT43's, which prints only when a seat is gone; AT47 still replaces `@2`); no line starts "E now exists only" (E has no carrier left: J3 plan candidate question G-Q1, option A) | O | FJ3 | fj3_hot_gone_three_conditions | |''',
        r'''| §5f | L23617 | "Each seed's line prints once, at the lowest seat it fills." | (plan step G, lessons (a) and (b): a seed filling two seats, and the order of AT50's forms) HN, `--destroyed ms1@0 --held @1` (B fills @0 and, as the hot parent, @2): exit 0; the line "B now exists only on its holder's signer: tell them to engrave a plate now" exactly once, before "seat @1 (letter D): assumed safe, since you did not name it"; no line starts "seat @2 (hot)"; N, `signer@0 --destroyed ms1@0 --held @1` (@0 named plain, its seed with no plate left): exit 0; "seat @1 (letter C): assumed safe, since you did not name it"; no line starts "B now exists" or "seat @0 (letter B)" (AT50's forms only: AT47's AT76 line starts "seat @0 (letter "); RN, `--destroyed root --destroyed ms1@1 --root-letters B,D --held @0`: exit 0; in this order "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now", "D now exists only on its holder's signer: tell them to engrave a plate now" (D is root-made, but an `ms1@` item names its ms1 plate: the plain form); no line holds "whose role lists D does" | O | FJ3 | fj3_at50_forms_order | |''',
        r'''| §5f | L23579 | "the seats of the positional card whose seed has no plate left but a signer" | (plan step G, lesson (a): AT44's <what> with three items, the `mk1@<i>` line, AT46's "none", its gone clause both ways, the hot seat left out) N, `--destroyed ms1@0 --destroyed signer@0 --destroyed card --held @1`: exit 0; in this order "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B and a card copy before it was destroyed, run again without `--destroyed`", "`card`: make a copy from another kit", "journal: DATE: the ms1 plate of B, the signer holding B and a card copy destroyed; seats none left only on signers; seats @0 left with no plate or signer"; N, `--destroyed card --held @0`: exit 0; "no seat is left without a plate or signer: every shape spends as before", then "journal: DATE: a card copy destroyed; seats none left only on signers"; HN, `--destroyed ms1@0 --held @1`: exit 0; "journal: DATE: the ms1 plate of B destroyed; seats @0 left only on signers" (the hot seat @2, which B also fills, is not listed: plan decision G-D6); N, `--destroyed mk1@1 --held @0`: exit 0; in this order "`--destroyed`: if anyone could have reached an mk1 plate of seat @1 before it was destroyed, run again without `--destroyed`", "`mk1@1`: make a copy from another kit" | O | FJ3 | fj3_destroyed_at44_at46_forms | |''',
        r'''| §5f | L23582 | "Both print when both kinds are given, the plain line first." | (plan step G, lesson (b)) N, `ms1@2 --destroyed card --held @0`: exit 0; the line starting "journal: DATE: the ms1 plate of F reported missing or taken" before the line "journal: DATE: a card copy destroyed; seats none left only on signers" | O | FJ3 | fj3_at46_both_kinds_order | |''',
        r'''| §5f | L23493 | "A gone hot seat prints, after the gone card seats' lines" | (plan step G, lesson (b): the shapes in order, the successor line, the counted-as-gone lines ascending with the hot seat's last, AT44, the item lines, AT46) HN, `--destroyed ms1@0 --destroyed signer@0 --destroyed ms1@1 --destroyed signer@1 --destroyed hot --held none`: exit 0; in this order "shape 0: never spendable again: its funds are lost", "shape 1: never spendable again: its funds are lost", "then make a successor replacing seats @0, @1 and @2", ''' + gone_b + r'''with `--held @0` in place of `--held none`, and B is not gone", the same line for seat @1 (letter D, `--held @1`), "seat @2 (hot): counted as gone: its parent B's plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again with `--held @2` in place of `--held none`, and the hot seat is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device before it was destroyed, run again without `--destroyed`", "the hot device is gone: the successor's new hot child replaces it (below)", "journal: DATE: the ms1 plate of B, the signer holding B, the ms1 plate of D, the signer holding D and the hot device destroyed; seats none left only on signers; seats @0, @1 and @2 left with no plate or signer"; N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; `fj3_destroyed_at43`'s lines from "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)" to its AT44 line, in that row's order | O | FJ3 | fj3_destroyed_lines_order | |''',
        r'''| §5f | L23460 | "in the cards' order then shape order" | (plan step G, lesson (a): <shape>'s form on a run given several cards, and the cards' order) HN positional with `--card <AH's strings>`, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; in this order "shape 0 of card <dHN>: spendable by D 52560 blocks after each deposit (its D path)", "shape 1 of card <dHN>: still spendable now by X0 (its X0 path)", "shape 0 of card <dAH>: never spendable again: its funds are lost", "sweep shape 1 of card <dHN> now by its X0 path", "then make a successor replacing seats @0 and @2" (`@2`: B, the hot parent, has no carrier left), ''' + gone_b + r'''adding `--held @0`, and B is not gone"; no line starts "shape 0:" or "seat @2 (hot): counted as gone" (`hot` is not destroyed) | O | FJ3 | fj3_destroyed_at43_several_cards | |''',
        r'''| §5f | L23503 | "run again without `--destroyed`" | (run what you print; FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` M-5, its step G part) RN, `--destroyed signer@0 --root-letters B,D --held @0`: AT50's <source> command `mr procedure restoring-from-the-root-plate`, taken from its line and run: exit 0, stdout not empty; N, `--destroyed ms1@2 --held @0`: AT44's re-run, the same command with each `--destroyed` left out (`ms1@2` then plain): exit 0; "seat @0 (letter B): assumed safe, since you did not name it", then "seat @1 (letter C): assumed safe, since you did not name it"; no line starts "`--destroyed`:"; no line holds "F now exists only"; no line starting "journal: DATE: " holds " destroyed;" | O | FJ3 | fj3_destroyed_remedies_run | |''',
        r'''| §5f | L23470 | "that path's keys in the shape summary's words" | (plan step G, lesson (a): <path> for an `and`, a `thresh`, a key and a `multi`, and a `thresh` with a lock; plan decision G-D3) GW, `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0: still spendable now by B and C (its B and C path)", "shape 1: still spendable now by B and C (its 2 of {B, C, F} path)", "shape 2: still spendable now by B and C (its B and 1 of {C, F} path)", "sweep shape 0 now by its B and C path", "sweep shape 1 now by its 2 of {B, C, F} path", "sweep shape 2 now by its B and 1 of {C, F} path", "then make a successor replacing seats @2"; no line starts "shape 3:"; GW, `--destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "shape 0: spendable by F 52560 blocks after each deposit (its F path)", then "shape 3: spendable by B 52560 blocks after each deposit (its 1 of {B, C} path)" | O | FJ3 | fj3_destroyed_at43_path_words | |''',
        r'''| §5f | L23478 | "prints only when <list> is not empty (review r1 I-3)" | (plan step G, lesson (a): AT43's successor line with an empty <list>) N positional with `--card <S's strings>` (N retired; S replaced seat @2), `--destroyed ms1@2 --destroyed signer@2 --held @0`: exit 0; in this order "shape 0 of card <dN>: still spendable now by B and C (its 2 of {B, C, F} path)", "sweep shape 0 of card <dN> now by its 2 of {B, C, F} path", "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone"; no line starts "then make a successor" (F fills no seat of the live chain, S); no line starts "shape 1 of card <dN>" or "shape 0 of card <dS>" | O | FJ3 | fj3_destroyed_successor_line_empty | |''',
    ]
    rep(TRACE,
        "| fj3_destroyed_root_letters_rerun | |\n",
        "| fj3_destroyed_root_letters_rerun | |\n" + "".join(r + "\n" for r in rows))
    # ---- FOLLOWUPS: the deferred minors section G was given.
    why = "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC"
    rep_in_entry("mr-fold-j3-spec-r1-deferred-minors", why,
        "- **J3 plan, step G:** M-10's printing half: AT50 (`gone::at50`) reads "
        "`Analysis::named` and gives a seat named plain no line, so a plain item naming "
        "the hot parent prints no line for the hot seat (step L's decision); O's leg of "
        "`fj3_out_at49_at50_at51` (homed G) pins it.\n" + why)
    rep_in_entry("mr-fold-j3-spec-r2-deferred-minors", why,
        "- **J3 plan, step G:** M-1 decided within the spec: AT43's successor line "
        "belongs to item 5's AT43 block, which prints only when a `--destroyed` item "
        "leaves a seat gone; with no seat gone (HS, `--destroyed ms1@E --destroyed "
        "signer@E`, with or without `--destroyed hot` and `--held @2`) the run prints "
        "\"no seat is left …\" and AT47 still replaces `@2` (plan decision G-D1; rows "
        "`fj3_hot_gone_three_conditions`, `fj3_carriers_held_hot_seat`); it stays "
        "Minor. M-5's step G part decided with row `fj3_destroyed_remedies_run` "
        "(AT44's \"run again without `--destroyed`\" re-run, AT50's `mr procedure "
        "restoring-from-the-root-plate`); the counted-as-gone line's re-runs are run "
        "by `fj3_destroyed_rerun_adding_held`, `fj3_carriers_held_signer`, "
        "`fj3_destroyed_root_letters_rerun` and `fj3_hot_counted_as_gone_line`.\n" + why)
    rep_in_entry("mr-fold-j3-spec-r4-deferred-minors", why,
        "- **J3 plan, step G:** M-2 stays Minor: step G calls step H's older-epoch "
        "line after the first AT43 line a member at another epoch could change "
        "(plan decision G-D4), and the line's flags are step H's; the conditions "
        "M-2 lists all still hold (an owner seat gone on an epoch card, a deposit "
        "at an older epoch, the generic migrate line followed over the run's two "
        "specific lines), and no funds reach a thief's key.\n" + why)
```

#### Check

Run by this section's author on a scratch copy of the repo at
`c54b294f` (`planowned.py` with only this part, then the quote check):

```sh
python3 - <<'EOF'   # in a scratch copy at c54b294f
exec(open("/scratch/code/shibboleth/mr-j3-parts/planowned.py").read().split("PARTS = {")[0])
exec("\n".join(__import__("re").findall(r"^```python\n(.*?)^```$", open("/scratch/code/shibboleth/mr-j3-parts/G-planowned.md").read(), __import__("re").S | __import__("re").M)))
part_g()
for p, t in TEXT.items(): p.write_text(t)
EOF
python3 scripts/trace-quote-check.py
```

Measured: see `G-green.md` *Machine checks* (the part applies; the quote
check reports 0 new and 0 stale misses with the 11 rows in).
