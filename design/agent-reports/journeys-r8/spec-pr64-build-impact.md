> **Build impact** (the fix-list thread's build, branch
> `claude/project-thread-o0042a` at `5a05b450`; line numbers at that
> commit): (1) `mr-cli/src/create.rs`, the `typed_path_plates` branch
> (L1273 to L1293), gets the qualified lead and each key's text, and the
> seeds, read after the off-path refusal (`seedrun::read`, L1894), are
> read before it, with `--seat-map` and `--word1` and their passphrase
> prompts, as §7 `create`'s order of the run now says (review r248 I-2,
> r249 N-1), to name each plate's seed and show its tie; every line names
> both readings, and `error.rs` `SeatMapDisagreesSeed` (L1553) and §5c's
> `--word1` refusal gain both numberings and both causes; `kits.rs`
> `remint_note` (L2722) gains the `mr verify --digest` step with the kit's
> current digest filled in; tests: J2's `repro8.sh N1`, holder-minted
> plates, with both readings named; the JF8 repro, R7-18's kit plates with
> every seed given and no seat map, both readings named and no rebind
> forbidden; each of review r249's four residual paths, (a) a typed-order
> map followed, (b) a stored-order `--word1` in a re-mint without the
> kit's map, (c) no tie, (d) a correct kit map after a refusal, printing
> both readings, with the tie in both numberings where one is given;
> records and a mixed set under the record lead, each line naming its seed
> and both readings; each tie's refusal naming both numberings and both
> causes, the `--word1` refusal in its own form; the re-mint note's digest
> step, the digest filled in, and on a moved kit the current set's; a
> swapped `--role` pair printing the name beside the right letter (review
> r251 M-2); and the row of `jf7_items.rs` L121 re-pinned; (2)
> `mr-codec/src/kits.rs`, the bag label (L2651), the open note (L2311),
> the executor-mode heir's line (L2292) and the executor's note (L2322),
> `seating.rs`, the untied report line (L1391), and `export.rs`
> `nothing_found_lines` (L634); tests: J3's `wrong.plate0` run given the
> sheet's values, refused at the key half, every recovery line carrying
> `--seat-check`, and the new placeholders in R8-27's placeholder test;
> (3) `seating.rs` `value_check` (L1715; the key half L1753, the wallet
> half L1758); tests: J4's repros 1 and 2, J8 N5's one-digit typo, and
> J1's value given under `@1`; (4) `value_check` returns the values
> matched in full and `apply_seat_checks` (L1508) confirms the seed and
> child fillers they cover, `confirmation_report` (L1357) naming the
> value, `mr-cli/src/seat.rs` `unconfirmed_seed_seats` (L906) and
> `verify.rs` (L712) following, `error.rs` `SeatsUnconfirmed` (L1499)
> naming the values, and `verify.rs`'s remedies (L715, L735) naming them
> too; tests: J4's cNF run with bob's seed, plates and values passing and
> handing out, bob2 still refused at the wallet half, no value still
> refused (Q31), a value matching only its key half confirming nothing,
> and the `m10a`-era row of a matching value at an unconfirmed seed's seat
> re-pinned; (5) `kits.rs` `ExtraPlate::label` (L1143) and `placement`
> (L1152), with `seat_checks` (L925), `mr-cli/src/seat.rs` (L788) and
> `verify.rs` (L829 to L833); tests: J7's creator-only `cardm` with seed C
> lost, `address` given the label's value handing out; the label's
> `sc:<x>` equal to the kit-note value; the placement ending present only
> where seed <M>'s seats and the extras stored with it are every seat, and
> absent on a one-seed card (review r251 M-2); (6) `verify.rs`
> `check_against` (L381) takes the run's seating, with `against_mixed`
> (L214), its calls (L522, L612), the texts (L351 to L354) and the "cannot
> be compared" refusal (L302) skipping a seat the run seats; tests: J8's
> `repro_new.py N1`, N1a refused naming the seats and N1b passing by xpub;
> (7) `mr-codec/src/guard.rs`, slot 0's paths at e with no range check in
> place of `member_paths(e, 0)?` at `reorder_at` (L1500), `lockup_window`
> (L1909), `far_delays` (L2090), `open_test` (L3560) and `early_lines`
> (L3616), and `mr-codec/src/handout.rs` `migrating_lines` (L1379)
> returning none past E_0 before `locked_here` (L1306 to L1309) reads slot
> 0; tests: J2's `repro8.sh N2` minting with `--check-all-epochs`, the
> time card of (7) minting with "open: no", `address --epoch 7613 --slot 1
> --beyond-horizon` handing out `--slot 0` there still refused as invalid,
> and a member past E_0 refused as open with no migrating lines; and
> `mr-codec/src/current.rs`'s open line (L491) past E_0; test: `current`
> at an open row past E_0 printing the new set line; (8)
> `mr-cli/src/member.rs` `md_command` (L643), printing only on a card that
> keys no seat, and `partial_md_note` (L684), with the keyed card's note
> in place of the keyed-seat skip (L700); tests: J1 M-1's run, no command
> and the note, a partly keyed `upgrade` card, no command and the keyed
> note, and a fully keyed card, the plain command run under md-cli 0.20.3;
> (9) `kits.rs` `bag_step` (L2420, its md1 clause L2440), the command
> filled in for every keyed seat; tests: J5's `cardK` keyed upgrade, its
> printed line run under mk 0.12.1 and the plate passing `mr verify`, and
> a keyed card with no fingerprint at a seat, printing
> `--privacy-preserving`; (10) `error.rs` `plate_checksum_tail` (L3391)
> and `mr-cli/src/common.rs` `key_reason` (L108), as `refused_length`
> (L214) does for mr1; tests: J7 F4's two runs, a character left out and a
> string cut short, and a plate's last string typed first; (11)
> `guard.rs`, the checklist line (L2931), the executor's line (L2955) and
> the passphrase holder's (L3064), `seating.rs`'s "seat map unverified"
> line (L5175 to L5184) and `mr-cli/src/create/sibling.rs`'s step (2)
> (L1226); tests: the line on a card with fingerprints and on a
> `--no-fingerprints` card, with and without kit values, and each sibling
> line carrying THEIR_KIT_SEAT_CHECKS; (12) (a) `kits.rs` (L3142); test:
> J6's `--heir-holds-hot-path` run; (b) `history.rs` `confirm` (L414),
> with the own-card question in `mr-cli/src/create/sibling.rs`; test: J6's
> `--hot-on 0c246bd9` run asking nothing; (13) `seat.rs`, the untied
> refusal (L761, L775) merged with the seeds' refusal, and `create.rs`
> `remint_inputs` (L3499; the consents, L3526 to L3560) with `kits.rs`
> `remint_note` (L2722); tests: J1's `address` on its `--no-fingerprints`
> card with no values, one refusal, and with them, handed out, and its
> re-mint from the note giving the recorded digest; (14)
> `mr-cli/src/verify/parentage.rs`, the pass line (L651) gated by the
> warning (L368 to L384), with "do not add it", and the refusal's lead,
> and `mr-codec/src/hotrecord.rs` (L250 to L256) with
> `plates::other_coin_path`; tests: J6's R8-14 and R8-15(b) repros, a
> parent with no passphrase, and a testnet record on a mainnet run; (15)
> none, as built (`plates.rs` `pre_release_tail`, L1447, put on at
> `seating.rs` L2897, L2913 and L4436; the rows of
> `mr-cli/tests/b3n_nits.rs`, L56 to L128), B3N review r1 N-1 staying not
> done; (16) none, as built (`guard.rs` `open_somewhere`, L1425 to L1461),
> which with (7) decides each epoch of a row that outlives slot 0, where
> it now prints "open: not decided (member (E, 0) is invalid …)". The
> toolkit manual `45-mr.md` in lockstep, each when built: the plate lead
> (the manual's L2564), the recovery lines' values, the `--seat-check`
> refusals and the confirmed-seat line, the extra plate's label,
> `--against`, the `md descriptor` notes (L1206 to L1209), the bag step's
> md1 clause (L2320), the mk1 count, the checklist and verify lines with
> the kit values, the unconfirmed seeds' remedies and the parentage texts
> (bg002h/mnemonic-toolkit, not checked out here, so not read for this
> fold; its lines are FIXLIST-r8's). FOLLOWUPS `mr-guard-sweep-speed`'s
> Status records the open scan's ruling (review r248 M-4), and
> `mr-r7-spec-thread-items` is updated: R7-18's lead is now stated, its
> re-mint note clause stays open, the new placeholders join R7-11's list,
> and the R7-21 build notes carry over to R8-13's form.
> Reviews `design/agent-reports/REVIEW-mr1-r245.md`: 0 / 1 / 8 / 6,
> folded; `design/agent-reports/REVIEW-mr1-r246.md`: 0 / 0 / 4 / 3,
> folded; `design/agent-reports/REVIEW-mr1-r247.md`: 0 / 0 / 2 / 2,
> folded; `design/agent-reports/REVIEW-mr1-r248.md`: 0 / 2 / 4 / 4,
> folded; `design/agent-reports/REVIEW-mr1-r249.md`: 0 / 1 / 3 / 1,
> folded; `design/agent-reports/REVIEW-mr1-r250.md`: 0 / 0 / 2 / 1,
> folded; `design/agent-reports/REVIEW-mr1-r251.md`: 0 / 0 / 2 / 2,
> folded; `design/agent-reports/REVIEW-mr1-r252.md`: 0 / 0 / 1 / 0,
> folded. No wire change.
>
> Design from the 2026-09-26 brainstorm
> with the operator, stress-tested on 2026-09-27: fact-check, two journey
> walks (agent stand-in), rounds of lens reviews and scoped
> re-reviews after every fold, all in `design/agent-reports/`. Builds on `IDEA_refugium.md` (F-682). Decisions are the
> operator's unless marked *default* (chosen by Claude in a fold, pending the
> operator) or *open*.

