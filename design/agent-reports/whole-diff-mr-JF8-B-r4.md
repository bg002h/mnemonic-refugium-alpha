C=0 I=0 M=3 N=3

# Whole-diff review JF8 Part B r4: the advice-lens fold (3b462c33..e0f00577, toolkit 73566ead)

Under review: refugium `8f61d224` (code), `69ebabcf` (docs) and `e0f00577` (the implementer's report), plus toolkit `73566ead` (manual).
It folds `whole-diff-mr-JF8-B-r3-advice.md`.
Rulings: spec PR 64 item (9) and spec PR 65 (origin/master `ee692025`, fetched for this review).
I worked in `/scratch/code/shibboleth/mnemonic-refugium-review-jf8b-r4` at `e0f00577`. Tools: mr from that tree, mk 0.13.0, and bash, zsh, fish and dash 0.5.13.5.
Fixtures came from a throwaway probe test built on the row helpers (`up_fp`, `up_nofp`, `up_mixed`, `up_added`, `up_zero`, `Fx`, `handout`, `current_at`). I added these variants of my own:

- `zero_noseed`: md1 declares `00000000` at @0, no seed given.
- `mixed_seed`: @0's fingerprint comes from seed A, not a record.
- `partly`: the md1 keys @1 only.
- `partly_mixed`: the md1 keys @1 only and declares no fingerprint there; @1's record is given.
- `main` and `main_mixed`: mainnet, with `--accept-tip`.

The probe was reverted, the tree is clean, and the probe dir and target dir are deleted.

## Critical

None.

## Important

None.

## Minor

**M-1. The new re-mint clause (M-3's fix) says the card carries a fingerprint that the card does not carry.**
Location: `kits.rs` `remint_upgrade_keys`; manual `45-mr.md` L2649-2653.
The clause reads "and of seat @0, which that md1 keys but declares no fingerprint for while the card carries one".
On the mixed fixture, `mr decode` of the minted card prints "seat fingerprints (the Fingerprints TLV): @0 none, @1 bb5fc9ca". The card keeps the md1's sparse TLV:
- `create.rs:2351-2357`, `card_fps = u.md1.fingerprint(i)` when the md1 has the TLV;
- `upgrade --no-fingerprints` on such an md1 refuses because the TLV feeds member (0, 0)'s policy id.
`472e815c` comes from the run's record. It appears only in the kit lines and the role table.
Following the note still works: the md1, the sheet's `@1` record and the @0 plate from bob's bag re-mint `34d0e390a6e4676a` / `f5698981c207e2a1`. The same holds on `mixed_seed`, `main_mixed` and `partly_mixed`, where @1 is named. So no wrong card results.
But a reader who checks the card against the note finds "@0 none".
Suggested wording: "…declares no fingerprint for, whose fingerprint this run took from its record or seed".
For the spec thread: spec PR 65's default says "a mixed md1 … leaves out one the card carries". §7 (spec L13040-13052) says `upgrade` writes "one master fingerprint per seat … so the TLV is never sparse". On a mixed md1, both conflict with the built card. The built behaviour predates this fold and looks forced by policy-id identity, so this is spec text to settle, not a build change.

**M-2. In `address` and `member`, the scan refusal says "no epoch … can be handed out" at a `--min-lead` the verb itself accepts.**
The fold changed this text's spelling; the defect predates the fold.
Fixture: `Fx::new(OH)`, slot 0.
- `address --epoch 2 --min-lead 4000` prints "no epoch of slot 0 can be handed out: … `--min-lead` 4000d (the longest is 3924d) …".
- `address --epoch 7 --min-lead 4000d` exits 0 and hands out `tb1qzq5k…`. `member --epoch 7 --min-lead 4000d` also exits 0.
- At epoch 7, `4400d` is refused by the verb's own guardrail.

Cause: the two checks measure blocks differently.
- The refusal comes from `current::answer`, which measures height locks at `DATE_SECONDS_PER_BLOCK` = 540 s (`current.rs:200`), giving 3,924 days.
- The hand-out guardrail uses `Lead.blocks = ceil(seconds / 600)` (`guard.rs:105`), giving about 4,360 days.

So the printed "longest" is 436 days short of what the verb accepts, and "no epoch can be handed out" is false between those two values.
Following the advice errs on the safe side (move to a new set, or lower `--min-lead`), so it is Minor.
Fix direction: a spec-thread item to state which measure the hand-out verbs' refusal uses, or say "no epoch `mr current` offers".

**M-3. Some `current` refusals still give a "longest" lead that cannot be given back.**
On the `shifted(12)` fixture (tip 1,256,000), `current --lead 1d --slot 1 --min-lead 1y` prints "`--min-lead` 1.0y (the longest is less than 0.1 years)".
- The real longest is 25 days, and `--min-lead 25d` (or `2d`) answers epoch 12.
- The "less than 0.1 years" form cannot be given back, and it mixes two spellings ("1.0y" next to "years").
- "less than 1 day" has the same problem in `current`, which takes hours (`5h`).

The fold kept the "less than …" forms as the spec words them. Its manual text, though, says the leads are "spelled as `--min-lead` takes it so either can be given back".
Fix direction (spec thread, beside ST-B4): when \<N\> rounds to 0 in \<M\>'s unit, print it in the next smaller unit (`25d`, `5h`).

## Nit

**N-1. Bare `<x>` in new prose:**
- FOLLOWUPS `mr-jf8-b-advice-thread-items` "What" ("prints <M> and <N> as …").
- E58 advice fold: "seat(s) <seats>," and "for seat @<i>" (outside the code span), ST-B4 "says <M> and <N>", and ST-B5 "[, and <L>/<len′>/<j>, …".
- TRACE, two new Rule cells ("<N> given back").

The same E58 section escapes them as `\<M\>` in its M-2 bullet. No new double-backtick span ends in a backtick: I checked the manual's changed paragraphs by CommonMark span parsing, and the hits are all pre-existing `` `--flag` `` spans.

**N-2. The manual's edits break two sentences.**
- L2354 ends "…so the commands take the stub, never `--from-md1`. and the sheet "; and on an `upgrade` set …".
- At L2649-2653, the new clause was spliced in before "and no rounds (the md1's paths give them)", which now reads "since the md1 alone cannot re-mint that seat's fingerprint and no rounds (…)".

**N-3. The RED claim "12 of 13 failed, each on its own text" is stronger than the evidence.**
At base `3b462c33`:
- five `jf8_pr64_9_*` rows (keyed, nofp, mixed, added, zero) all panic at one harness line, `jf8_b_advice.rs:132`, parsing the old placeholder `XPUB`;
- `…_mixed_md1_declarations_form_is_refused` panics at `:413` and is an evidence row: it builds its own bare command, so it cannot fail for M-1's defect.

The assertions themselves bind. In a scratch revert of only M-1's choice (the md1-declaration form, the base's `md1_no_fingerprint` filter), these rows fail at their own assertions:
- `mixed_md1_takes_the_cards_fingerprint`;
- `fps_added_card_takes_the_cards_fingerprints` (`--privacy-preserving` vs `--origin-fingerprint 472e815c`);
- `printed_commands_followed_literally_pass_verify` (mixed: verify exit 1);
- `jf8_pr63_2_upgrade_mixed_md1_names_each_form`;
- the M-3 control.

Swapping FP to `fingerprint.or(card_fingerprint)` fails the `00000000` row and the literal row. The M-2 and M-3 rows failed at base on their own texts. This is documentation only.

## Every advice text followed

Unless noted, each `mk encode` command ran with STUB taken from `mr decode`'s "(0, 0) stub:" line, in bash, zsh, fish and dash: all exit 0, with byte-identical plates across the four shells. Each plate then went to `mr verify --keys`, and to `mr verify --digest`.

| Advice text | Fixture | Result | Verdict |
|---|---|---|---|
| Bag step `upgrade` clause, `mk encode --xpub … --origin-fingerprint FP --origin-path "PATH" --policy-id-stub STUB` for each seat | fp | `472e815c` and `bb5fc9ca`, the same as the kit plate lines. Verify passed, both seats "confirmed by the Pubkeys TLV". Digest `a4fbb701f0a0b482` matches | OK |
| Same | nofp (`--no-fingerprints`, md1 without the TLV) | `--privacy-preserving` at both seats. Verify passed; `0c43fb7ebaa221d4` matches | OK |
| Same | mixed (no md1 fingerprint at @0; record `472e815c`) | @0 gets `--origin-fingerprint 472e815c`. Verify passed; `f5698981c207e2a1` matches | OK |
| Same | added (md1 without the TLV, records give it; spec PR 65 (a)) | `472e815c` / `bb5fc9ca`. Verify passed; same card as fp | OK |
| Same | zero (md1 declares `00000000` at @0, seed A given; spec PR 65 (b)) | `--origin-fingerprint 00000000` at @0. Verify passed; `c66d8c37cf8347bd` matches | OK |
| Same | zero_noseed, mixed_seed | Same commands and results as zero and mixed | OK |
| Same | partly (md1 keys @1 only) | One command, for @1. @0's plate came from the clause's signer-record route. Verify passed, with @0 "only filled" (the existing seat-check advice); digest matches | OK |
| Same | partly_mixed | @1 gets its record's `bb5fc9ca`. The full bag passed verify with `--digest` | OK |
| Same | main, main_mixed (mainnet) | `xpub…` commands. Verify on `--network main` passed; digests match | OK |
| Own-seed route at a `00000000` seat (not built; FOLLOWUPS `mr-bag-own-seed-zero-fingerprint`, on origin/master L1214, not yet on this branch) | zero | Seed A's record route mints `472e815c`. Verify refuses: "carries fingerprint 472e815c, but the card declares 00000000". Caught, and the clause's `00000000` command works instead | known gap |
| `upgrade --no-fingerprints` on an md1 that has the TLV (so the privacy form arises only without the TLV) | fp args + `--no-fingerprints` | Refused: "`upgrade` keeps the md1's fingerprints" | OK |
| M-2: `current … --min-lead 4000` → "11.0y (the longest is 10.7y)" | `Fx::new(OH)` | `10.7y` and `3924d` answer epoch 7. `11.0y` is refused again, as expected | OK |
| M-2: default → "30d (the default) (the longest is 25d)" | shifted(12) | `25d` answers epoch 12; `26d` refused | OK |
| M-2: `--min-lead 1y` → "1.0y (the longest is less than 0.1 years)" | shifted(12) | Cannot be given back; `25d` and `2d` answer | **M-3** |
| M-2: `address` / `member --epoch 2 --min-lead 4000` → "4000d (the longest is 3924d)" | `Fx::new(OH)` | Given back as `3924d` or `3924`: the `mr current … --min-lead 3924` line. With L filled, epoch 7, which both verbs hand out (exit 0) | OK |
| Same refusal: "no epoch … can be handed out" | `Fx::new(OH)` | `--epoch 7 --min-lead 4000d` hands out (exit 0) in both verbs | **M-2** |
| M-3: bob's sheet, "the key of every cold seat that md1 does not key and of seat @0, …" | mixed, mixed_seed, main_mixed | Sheet record alone: "seat 0: no master fingerprint known". Adding the @0 plate from bob's bag gives the same set id and digest (`34d0e390a6e4676a` / `f5698981c207e2a1`). "while the card carries one" contradicts `mr decode` | OK, text **M-1** |
| Same | partly_mixed (names @1) | Sheet record @1 plus the @0 plate from the bag give the same `4d8ebe4387a8ff9f` / `46e07a88823d8c07` | OK |
| Same, no seat named | fp, nofp, added, zero, zero_noseed | The sheet record alone re-mints the same set id and digest | OK |
| N-1: "…, and add `; tried, not used: A/12/0` to it" | row `jf8_pr63_10b_…_tried_children` | Applying both edits gives exactly the `device_line_tried` form ("…; sets X, S; tried, not used: A/12/0"). Prose only | OK |
| Manual 73566ead texts (bag step example, scan refusal, re-mint clause, `--hot-on` tail) | as above | Match the binary's output | sentences: **N-2** |

## Rulings met exactly (lens 2)

- `bag_step` (`kits.rs:2467`) is called only from `kit_notes` (`:2401`).
  - It reads `card.fingerprints`, and each seat's `keyed`, `xpub`, `card_fingerprint.or(fingerprint)` and `seat_path`. It reads no md1 field.
  - It picks the form only on `card.fingerprints`, so there is no md1-declaration fallback.
- `card_fingerprint` (`create.rs:2731`, from `card_fps`) is the md1's declared value when the md1 has the TLV. That is the card's own value: decode shows the card keeps the md1's TLV.
  - The ruling names this field, and the form is never chosen by it, so it is not a fallback the ruling forbids.
  - Where the md1 declares none (mixed @0), it is `None`, and FP falls to `fingerprint` (record or seed).
- `KitCard::md1_no_fingerprint` is read once, at `kits.rs:2868` (`remint_note`), and is filtered to `card.fingerprints`. It is never read by `bag_step`. Confirmed.

## Verified

- Full suite, one run: `cargo nextest run --locked --workspace` gave 3188 passed, 31 skipped. `cargo clippy --locked --all-targets -- -D warnings` exits 0.
- RED at base, run by scratch revert of the source with the tests kept: 12 fail and 1 passes (the M-3 control). The reasons are as in N-3.
- TRACE re-summed by script:
  - every phase row's columns sum to its Rows, and the columns sum to the Total (2510; D99 P906 W125 O524 F226 V215 A415);
  - the advice section has 13 rows;
  - all 47 `jf8_` fns are TRACE rows, and every `jf8_` TRACE row is a fn.
- E58, FOLLOWUPS and the manual quote the binary's texts as printed: the filled-in clause, `11.0y` / `30d` / `4000d (the longest is 3924d)`, the M-3 clause, and the N-1 tail.
- The scan-refusal spelling reaches only its two callers, `current` (`min_lead_days: false`) and `handout::deadline_current_line` (`true`).
- `SECONDS_PER_YEAR` (31,557,600) equals the parser's `y`, so a rounded-down \<N\> in years can always be given back.
