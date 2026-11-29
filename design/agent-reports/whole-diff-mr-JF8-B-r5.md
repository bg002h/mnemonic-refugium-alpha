C=0 I=0 M=1 N=3

# Whole-diff review JF8 Part B r5: the r4 fold (425db60b..db09c766, toolkit e7ac64e9)

Under review: refugium `ad829355` (code), `db09c766` (docs and report) and toolkit `e7ac64e9` (manual). It folds `whole-diff-mr-JF8-B-r4.md` (C=0 I=0 M=3 N=3).
I worked in `/scratch/code/shibboleth/mnemonic-refugium-recheck-jf8b-r5` at `db09c766`, with mk 0.13.0 from `/scratch/cache/ci-tools/bin`. The probes were appended to `jf8_b_advice.rs`, then truncated away; `git status` is clean and the target dir is deleted.

## Critical

None.

## Important

None.

## Minor

**M-1. FOLLOWUPS `mr-jf8-b-advice-thread-items` still carries the retracted wording.**
`design/FOLLOWUPS.md` L1229, item (ST-B6), reads "asks for the key of each seat the printed md1 keys with no fingerprint while the card carries one". The fold corrected the E58 copy of ST-B6 and the TRACE row, and added ST-B8, but left this line.
It is the text the spec thread will pick up, and the card does not carry that fingerprint at that seat (`mr decode` prints "@0 none"). The fold's own grep for "while the card carries one" would have found it. Fix: use the E58 form, "…with no fingerprint, whose fingerprint the run took from its record or seed".

## Nit

**N-1. Bare `<…>` hits in earlier-branch lines, though none in the r4 fold's lines.**
I scanned the lines added by `git diff 0a15ce37..db09c766` in E58, TRACE and FOLLOWUPS, and by `75bfdba3..e7ac64e9` in the manual. The scan was paragraph-aware and skipped code spans of any backtick-run length. It found 21 bare tokens, all in text added by `17566d44` and `0afdc58f`, before r4:
- E58 L12593 `<path>`, L12596 `<M>` `<N>`, L12609 `<network>`, L12615 `<id>`, L12624 `<len>` `<i>` `<X>`, L12626, L12705 and L12716 `<L>`, L12719 `<network>`;
- TRACE L4847 `<j>`, L4850 `<path>`, L4854 `<N>`, L4860 `<id>` x2, L4863 `<L>`, L4865 `<len>` `<i>` `<X>`.

Restricted to the r4 fold (`425db60b..db09c766`, `73566ead..e7ac64e9`) the same script gives 0 hits. So the fold's N-1 fix holds. Only the wider claim in the fold report and E58 ("lines this branch added") is untrue as worded; the file's base convention is bare tokens, so say "lines the r4 fold added" or escape these too.

**N-2. The new clause says "record or seed", but a plate can also give the fingerprint.**
Probe `mixed_plate_given` passes the @0 key as an mk1 plate that carries its fingerprint. `mr upgrade` accepts it and the same clause prints. The fingerprint then came from the plate, not a record or seed. The clause's own parenthetical ("its mk1 plate where one was minted, else its key record") covers it, and the re-mint is unaffected.

**N-3. The plural clause is untested and reads loosely.**
On a 3-seat md1 with @0 and @1 unfingered, the sheet says "of seats @0 and @1, which that md1 keys but declares no fingerprint for, whose fingerprint this run took from its record or seed" ("fingerprint" singular after two seats). No test covers `seats`. The re-mint is unaffected.

## Advice table (Q1, standing advice lens: the changed clause followed literally)

For each row: re-mint from the printed md1, the sheet's records and the plate of the seat the clause names (minted from the kit plate line, STUB filled in), then `mr verify --digest` of the re-minted card against its own digest. "Sheet only" is the clause's records without the plate.

| Fixture | Clause names | Fingerprint source | Card TLV (`mr decode`) | Sheet only | With the named seat's plate: set id / digest | verify --digest |
|---|---|---|---|---|---|---|
| mixed | @0 | record (given with `--keys`) | @0 none, @1 bb5fc9ca | refused, "seat 0: no master fingerprint known" | `34d0e390a6e4676a` / `f5698981c207e2a1`, same as the original | exit 0 |
| mixed_seed | @0 | seed A (`--seeds`, dropped at the re-mint) | @0 none, @1 bb5fc9ca | refused, as above | same as mixed | exit 0 |
| partly_mixed (md1 keys @1 only, none declared there) | @1 | record | @0 472e815c, @1 none | refused at seat 1 | `4d8ebe4387a8ff9f` / `46e07a88823d8c07`, same as the original | exit 0 |
| main_mixed (mainnet, `--accept-tip`) | @0 | record | @0 none, @1 bb5fc9ca | refused, as above | same as mixed | exit 0 |
| mixed_plate_given (extra: the @0 key is an mk1 plate with a fingerprint) | @0 | the plate | @0 none, @1 bb5fc9ca | refused | same as mixed | exit 0 |

The wording is true of the card in every case: the card's TLV holds nothing for the named seat (so "declares no fingerprint for" is right and "while the card carries one" was wrong), and the run's fingerprint came from a record, a seed or (N-2) a plate. The old text's defect is gone. The mixed row repeats what the committed row `jf8_badv_m3_mixed_note_names_the_seat_and_its_plate_remints` asserts.

## Verified

- **Q1:** the table above. The probes ran through a throwaway test built on `up_mixed`, `up_fp`, `printed_md1`, `follow` and the sheet's own clause text. The mk1 plates were minted by `mk` 0.13.0 through `sh -c` (the harness's `follow` asserts mk-cli and mk-codec agree).
- **Q2:** the manual now says "the years, days and hours forms can be given back (the "none" and "less than …" forms below cannot)". I fed back every form, on `current` (shifted-12 fixture and `Fx::new(OH)`):
  - years: `10.7y` answers epoch 7, as the committed row does;
  - days: `25d`, `18d`, `12d`, `6d`, `3d` and `1d` each answer epoch 12 (exit 0);
  - hours, with `--min-lead 20h`: `15h`, `7h` and `1h` each answer epoch 12 (exit 0);
  - "less than 1 day", "less than 1 hour" and "none" are refused as `--min-lead` values (exit 2);
  - "less than 0.1 years" is not a `--min-lead` value either; the tip-1,256,000 `--min-lead 1y` probe prints it.

  So the claim is true of the binary. The hours form only arises when `--min-lead` is under a day, as the unit follows `<M>`. The committed row covers `address`/`member` days (`3924d`). No other "given back" sentence in the manual concerns these leads.
- **Q3:** the bare scan is N-1. For double-backtick spans I parsed spans by the CommonMark run-length rule, checking whether any span with 2 or more backticks ends in a backtick and whether any backtick run is left unmatched, over all added lines in the four files: 0 hits.
- **Q4, N-2 sentences:**
  - Manual L2354 now reads "…never `--from-md1`, and the sheet "; and on an `upgrade` set the (0, 0) md1"; with no value for that heir the sheet is "a new re-mint sheet" alone." The stray period is gone. It is grammatical though elliptical ("the sheet" has no verb of its own); that is the pre-existing shape.
  - The re-mint paragraph now reads "…with `upgrade` for `create` in its quoted texts and no rounds (the md1's paths give them); on a card with fingerprints whose md1 keys a seat it declares no fingerprint for (the run took that seat's fingerprint from its record or seed), the keys clause adds ``…``, since the md1 alone cannot re-mint that seat's fingerprint." It is repaired and grammatical. Its quoted clause is byte-equal to the binary's.
- **Q4, N-3:** E58 and TRACE say 12 of 13 failed: five at the harness line, one evidence row, six on their own texts, plus one control. The arithmetic is consistent: 8 `jf8_pr64_9_*` plus 5 `jf8_badv_*` is 13; of the 8, five at the harness plus the evidence row plus the two (`followed_literally`, `no_text_names_from_md1`) is 8; of the 5 `jf8_badv_*`, one is the control (`fps_added`), leaving 4. Together that is 6 on their own texts. The row names and the scratch-revert wording match the r4 report's measurements, which I did not re-run (that needs the base's source, see below). Accurate as written.
- **Q5:** `jf8_badv_m3_mixed_note_names_the_seat_and_its_plate_remints` fails at 425db60b for its own reason, established statically, not by a run. `git show 425db60b:crates/mr-codec/src/kits.rs` contains the old clause ("while the card carries one", 1 hit) and not the new one ("whose fingerprint this run took", 0 hits). The re-pinned row's first assertion, `sheet.contains(clause)` with the new clause, therefore fails at 425db60b, and the added `!sheet.contains("while the card carries one")` would too. I tried to run it by checking out the old `kits.rs` into the worktree; the permission system denied that checkout, so I did not run it, and did not look for another way to overwrite tracked files.
- The code diff is exactly the one clause string, its doc comment, and the re-pinned row's string plus one added assertion. The manual and docs match the binary's output (checked above).
