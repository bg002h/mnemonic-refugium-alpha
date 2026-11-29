C=0 I=1 M=1 N=4

# Whole-diff review: JF8 Part A review r1 fold, round 2

Scope: refugium a7305fdd..0b40c24c (RED 102bbacf, GREEN 9b19243c, docs 66bd59a8; RED fc82f612, GREEN 0f350a8c, docs 25fbd2c8; report 0b40c24c) and toolkit cf6284af..612f9ffd (`45-mr.md`). Reviewed in worktree `mnemonic-refugium-review-jf8a-r2`, detached at 0b40c24c; `git status` 0 lines at the end. Every probe, mutant, RED tree and the J2 fixtures ran under `/scratch/code/shibboleth/review-target-jf8a-r2`, which has been deleted.

**Bottom line on funds.** I ran 3,945 follow-the-text paths on J2's out-of-order template. No reading `mr` prints, followed literally, gave a card that `mr verify --digest <honest digest>` passes. Every followed **true** reading gave the honest card (set 6acf48552f68b4cd, digest 356f904fdf2fe04e), or a refusal whose remedy leads there. A wrong pick often gives a swapped card that `mr verify` passes with all five seeds. That is inherent, and the fold accepts it: the safety net is `--digest`. But the binary tells the user to run `--digest` on only one of the readings (I-1).

## Critical

None.

## Important

### I-1. The `mr verify --digest` step is printed for only one cause. A wrong pick of the kit reading or the tie reading mints a swap that passes `verify --seeds`, and nothing on that path names `--digest`.

- **Where:**
  - `crates/mr-cli/src/create/platelead.rs:85-88`, `text::remedies`. The digest clause is attached only to "if each holder minted their plate at their own typed number's path, re-mint each …, and check the new card with `mr verify --digest` …".
  - `platelead.rs:161-166` (`kit_reading`) and `:177-183` (`tie_reading`, the N-1 replacement "re-mint it at P and bind it `@k=`"). Neither carries a digest step.
- **The docs claim more than the binary prints:**
  - E58 L12752 (rule 4: "(all four forms of the lead): a reading followed wrongly mints a card with another digest");
  - E58 L12763 ("the digest check catches a wrong choice");
  - the manual (612f9ffd, `45-mr.md:2570`: "pick the reading by the seat you gave that holder in the template, and check the new card's digest").
- **Scenario, reproduced end to end:**
  - **Input.** `mr`'s kit plates are bound by their stored number. All five seeds are given, plus `--seat-map C,I,E,A,J`. That map is written in typed order, which is the r248 mistake.
  - **The lead.** It carries the TIED note.
  - **The co-signers' lines.** Each gets a third, marked reading, for example: "it is the plate of alice (letter C), whose seed is given, and `--seat-map` gives letter C stored @0 (typed @1): if alice's seat is typed @2 (…), re-mint it at m/270028'/1'/1'; if it is typed @0 (`mr`'s kit plate, …), bind it `@0=`; if it is typed @1 (as `--seat-map` reads), re-mint it at m/270028'/1'/0' and bind it `@1=`".
  - **The heirs' lines.** The marked reading is the re-mint where bound.
  - **Following the map.** A creator who trusts their map follows every "as `--seat-map` reads" reading. `create` exits 0 with set 84aed43b1f3e4d2c, digest 3b5b2b3590217551. heidi (A) is "alone after `older(52560)`" and victor (J) holds `after(1300000)`.
  - **Verification.** `mr verify <card> --network testnet --seeds <all five>` exits 0 with "verify: passed". `--digest 356f904fdf2fe04e` exits 1 ("this is not that engraving").
  - **No warning.** "verify --digest" appears nowhere in that run's stdout or stderr. The only digest instruction sits in the lead under the holder-minted cause, which this creator has just ruled out.
- **The mirror case.** Holder-minted plates, all seeds, no map. Following every kit reading "bind it `@j=`" mints the same swap (84aed43b…), which passes `verify --seeds`. The kit condition ("each kit line reading …") does protect a user with no kit here. The same plates re-minted after a loss, with a kit in hand, are not protected.
- **Why Important and not Critical.**
  - Each reading is a condition on the creator's own template ("if alice's seat is typed @1"). The creator can check that, as rules 1 and 2 intend.
  - `--digest` does flag the card. In all 3,945 paths, no wrong card passes `--digest`.
  - What is missing is the told safety net on two of the three reading kinds. Rule 4 is met only for the holder re-mint, and E58 claims all of it.
  - If "a swapped card passing `verify`" is read literally under this round's severity rule, this is Critical. I rate it Important because the fold's accepted design already makes every wrong pick pass `verify --seeds`.
- **Fix:**
  - Move the digest step out of the holder-cause clause into the lead's common tail. For example: "whichever reading you follow, check the new card with `mr verify --digest` against the kit notes' "card digest" line". Or append it to every reading.
  - Correct E58 L12752 to match.
  - Add a row: kit plates by stored number, all seeds, typed-order `--seat-map`, every "as `--seat-map` reads" reading followed. It should assert that the swap mints, that `--digest` refuses it, and that the lead's digest step applies to that reading.

## Minor

### M-1. After a wrong pick, the tie refusals offer the creator's **right** tie, re-read, as a ready-to-paste value. Following it mints the swap.

- **Where:**
  - `crates/mr-codec/src/seating.rs:5326-5343` (`map_mistake`: "so read, it is `--seat-map X` in the stored numbering");
  - `:5347-5362` (`word1_causes`: "either `--word1 @j=` was written in the stored numbering, or …");
  - the retyped-map gate in `create_letters` (seating.rs:~5017-5040).
- **Scenario (reproduced).**
  - Kit plates bound by stored number, all seeds, the **right** `--seat-map I,E,C,J,A`. The creator wrongly follows the re-mint reading on all five lines.
  - The seat-map check catches it: "seat 0 (typed @1): `--seat-map` says letter I, but seed 2 … has letter E; … so either the map was written in the typed numbering (so read, it is `--seat-map E,C,I,A,J` in the stored numbering), or the key bound there is another holder's (bind each key by its holder's typed number)".
  - Pasting the offered map mints 98a34f2dc5d21836 (a swap). `verify --seeds` passes and `--digest` refuses.
  - `--word1` has the same shape. With the right typed `--word1` and the wrong re-mint, the refusal suggests renumbering, and the renumbered run mints the same swap.
- **Why it happens.** The offer's gate, "every seed agrees with it", holds exactly when the keys were permuted by the same map permutation. So the concrete value appears precisely when the creator's map was right and the keys were wrong.
- **Why it is only Minor:**
  - Rule 3 is met: both causes are named.
  - The path into this state went through the holder re-mint reading, which does print the digest step.
  - Since `mr` cannot tell the two causes apart, giving a concrete value for only one of them tilts the creator toward it.
- **Fix:** give the binding cause equal weight, for example "… or the key bound there is another holder's: if you followed a re-mint reading, check it was the right one (`mr verify --digest`)". Alternatively, add the I-1 digest tail here.

## Nit

- **N-1.** `crates/mr-cli/src/create.rs:1965-1967`. The comment says "a seed-named plate seated outright only by `--word1`". That is the superseded fc82f612 rule; since r249 `--word1` decides nothing.
- **N-2.** `45-mr.md:2570` (612f9ffd). Two new double-backtick spans end in a backtick before the closing pad: ``… bind it `@4=` `` (twice). They render, as r1 noted for the earlier one, but they break this round's literal "no span ends in a backtick" rule. There is no bare `<x>` in the added manual or E58 text, and no E58 span ends in a backtick.
- **N-3.** The texts live in three places, not one: `platelead.rs` `text`, `seating::map_mistake` / `word1_causes`, and the refusal heads in `error.rs:284-286` / `:1563-1564`. E58 names all of them, so re-pinning is still a grep.
- **N-4.** On a first mint there are no kit notes, so the re-mint step's "against the kit notes' "card digest" line" cannot be followed. J2 N1 itself is that case: holder plates, no kit yet. The true reading still gives the honest card, but the told check does not exist there. One clause would cover it: "(on a first mint, there is no digest to check: pick by the template)".

## Case table (question 1)

- **Template and holders.** J2's template is `wsh(or_d(multi(2,@1,@2,@0),or_i(and_v(v:pkh(@4),older(52560)),and_v(v:pkh(@3),after(1300000)))))`. By typed number: alice C @0, bob I @1, carol E @2, heidi A @3, victor J @4. Stored order is typed @1, @2, @0, @4, @3. The honest card is set 6acf48552f68b4cd, digest 356f904fdf2fe04e.
- **Fixtures.** xpubs were derived from J2's `seedsc.txt` with `Seed::xpub_at` and plates minted with `mk` 0.13.0 on stub 4e50fe02.
- **How the harness followed the text.** It parsed every line of every refusal and followed every combination of the printed readings (up to 3 rounds). Where a refusal offered a concrete next step, it followed that too: the SeatMapDisagreesSeed `--seat-map` it offers, and renumbering `--word1` from stored to typed. Every mint was then run through `mr verify --seeds <all five>` and `mr verify --digest 356f904fdf2fe04e`.
- **Plate kinds:**
  - `kit-by-stored`: `mr`'s kit plates bound by their stored number (R7-18 / C-1);
  - `kit-by-typed`: the honest binding;
  - `holder-typed`: holder plates at their typed paths (J2 N1).
- **Map inputs:**
  - `map-stored` = `--seat-map I,E,C,J,A`, `map-typed` = `C,I,E,A,J`;
  - `w1-typed` / `w1-stored` = heirs' `--word1` numbered typed or stored;
  - `ms`/`mt`+`w1t`/`w1s` combine the two;
  - `w1-heidi-only-typed` gives heidi's `--word1` only.

| plates as bound | map input | seeds: none / all / heirs / heidi / co-signers / victor+alice — paths followed | honest | wrong keys | wrong letters only | wrong passing `verify --seeds` | wrong passing `verify --digest` |
|---|---|---|---|---|---|---|---|
| kit-by-stored | nomap | 32/32/32/32/32/32 | 1 | 3 | 0 | 3 | 0 |
| kit-by-stored | map-stored | 32/33/34/34/34/33 | 6 | 14 | 0 | 5 | 0 |
| kit-by-stored | map-typed | 32/109/34/34/110/49 | 5 | 14 | 1 | 2 | 0 |
| kit-by-stored | w1-typed | 32/34/34/34/32/34 | 2 | 6 | 0 | 4 | 0 |
| kit-by-stored | w1-stored | 32/34/34/34/32/34 | 1 | 6 | 1 | 5 | 0 |
| kit-by-typed | nomap | 1/1/1/1/1/1 | 1 | 0 | 0 | 0 | 0 |
| kit-by-typed | map-stored | 1/1/1/1/1/1 | 6 | 0 | 0 | 0 | 0 |
| kit-by-typed | map-typed | 1/2/2/2/2/2 | 5 | 0 | 1 | 0 | 0 |
| kit-by-typed | w1-typed | 1/1/1/1/1/1 | 2 | 0 | 0 | 0 | 0 |
| kit-by-typed | w1-stored | 1/2/2/2/1/2 | 1 | 0 | 1 | 0 | 0 |
| holder-typed | nomap | 32/32/32/32/32/32 | 1 | 3 | 0 | 3 | 0 |
| holder-typed | map-stored | 32/32/34/34/32/32 | 6 | 10 | 0 | 0 | 0 |
| holder-typed | map-typed | 32/33/34/34/34/33 | 5 | 14 | 1 | 6 | 0 |
| holder-typed | w1-typed | 32/34/34/34/32/34 | 2 | 6 | 0 | 4 | 0 |
| holder-typed | w1-stored | 32/34/34/34/32/34 | 1 | 6 | 1 | 5 | 0 |
| kit-by-stored | ms+w1t | 32/34/34/34/34/34 | 6 | 6 | 0 | 0 | 0 |
| kit-by-stored | mt+w1t | 32/108/32/32/108/48 | 0 | 0 | 0 | 0 | 0 |
| kit-by-stored | ms+w1s | 32/32/32/32/32/32 | 0 | 0 | 0 | 0 | 0 |
| kit-by-stored | w1-heidi-only-typed | 32/34/34/32/32/34 | 1 | 3 | 0 | 3 | 0 |
| kit-by-typed | ms+w1t | 1/1/1/1/1/1 | 6 | 0 | 0 | 0 | 0 |
| kit-by-typed | mt+w1t | 1/1/1/1/1/1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | ms+w1s | 1/1/1/1/1/1 | 0 | 0 | 0 | 0 | 0 |
| kit-by-typed | w1-heidi-only-typed | 1/1/1/1/1/1 | 1 | 0 | 0 | 0 | 0 |
| holder-typed | ms+w1t | 32/34/34/34/32/34 | 6 | 6 | 0 | 0 | 0 |
| holder-typed | mt+w1t | 32/32/32/32/32/32 | 0 | 0 | 0 | 0 | 0 |
| holder-typed | ms+w1s | 32/32/32/32/32/32 | 0 | 0 | 0 | 0 | 0 |
| holder-typed | w1-heidi-only-typed | 32/34/34/32/32/34 | 1 | 3 | 0 | 3 | 0 |

**Totals: 3,945 paths. 66 honest mints, 100 wrong-key mints, 6 wrong-letter-only mints. 43 wrong mints pass `verify --seeds`; 0 pass `--digest`.** The other paths are refusals.

**What the refusals were.** Most are the letter refusal ("seat @0 (typed @1) has no letter …") with partial seeds, or "typed @j has no key" from mixed combinations that leave a seat empty. The rest are the tie refusals (rule 3).

**Truth trail.** Following only the true reading, for every seeds × map pair, ends in one of these:
- the honest card;
- a tie refusal whose offered map or `--word1` renumbering mints the honest card;
- the letter refusal (no seed or tie for a seat);
- for `mt+w1t` / `ms+w1s`, the `--word1`-vs-`--seat-map` refusal, "either may be written in the other numbering". Fixing the map gives `ms+w1t`, which mints the honest card.

**No correct run is refused without a correct reading offered.**

**"Wrong letters only" is pre-existing and out of this diff's scope.** These six mints have the honest keys, set id 6acf48552f68b4cd and another digest. Each comes from a typed-order map, or a stored-numbered heir `--word1`, where no seed exists to check it (for example `none`/`map-typed` and `co-signers`/`w1-stored`). `--digest` flags all six.

**N-1's tie reading is right when it is the truth.** Holder plates minted at a third seat's path were bound (4 permutations, `--seat-map I,E,C,J,A`). There, the combination of "(as `--seat-map` reads), re-mint it at P and bind it `@k=`" readings mints the honest card in every case.

## Advice texts followed (the added lens)

All commands below are plain words, `@j=` and comma lists, with no quoting hazards. Each ran as a single argv in bash; nothing in them is special to fish, zsh or dash.

| Advice text (this diff) | Followed when true | Followed when false |
|---|---|---|
| Lead, holder cause: "re-mint each at its stored seat's path, as below, and check the new card with `mr verify --digest` against the kit notes' "card digest" line" | honest card; `mr verify CARD --digest 356f904fdf2fe04e` runs and passes (no `--network` needed) | swap; `--digest` refuses ("this is not that engraving") |
| Lead, kit cause: "bind each by the typed number its line names" | honest card | swap that passes `verify --seeds`; no digest step on this branch (I-1) |
| Line: "if X's seat is typed @j (minted at its own typed number's path[; as `--seat-map`/`--word1` reads]), re-mint it at W" | honest | swap; `--digest` refuses |
| Line: "if it is typed @j (`mr`'s kit plate, bound by its stored number[; as … reads]), bind it `@j=`" | honest | swap that passes `verify --seeds`; no digest step (I-1) |
| Line (N-1 replacement): "if it is typed @k (as `--seat-map` reads), re-mint it at P and bind it `@k=`" | honest (4 permutations) | swap 84aed43b… that passes `verify --seeds`; no digest step (I-1) |
| Unseeded line: "re-mint it at W; if it is `mr`'s kit plate, bind it `@j=`" | honest | swap; `--digest` refuses |
| SeatMapDisagreesSeed: "so read, it is `--seat-map X` in the stored numbering" | honest (all `map-typed` truth trails) | swap 98a34f2d… that passes `verify --seeds` (M-1) |
| SeatMapDisagreesSeed / Word1Disagrees: "or the key bound there is another holder's (bind each key by its holder's typed number)" | honest | — (generic; it names no value) |
| Word1Disagrees: "either `--word1 @j=` was written in the stored numbering" (renumbered to typed) | honest | swap that passes `verify --seeds` (M-1) |
| Word1 vs seat map: "either may be written in the other numbering" (map re-written stored) | honest | — |
| M-3 manual wording: "no rebind is named as wrong" | true: no line in 3,945 paths names a rebind as wrong (no "; not `@" in any refusal) | — |
| Manual: "pick the reading by the seat you gave that holder in the template, and check the new card's digest" | correct advice; the binary prints the digest half on one branch only (I-1) | — |

## Verified

- **Q1 (funds).** See the table: 0 wrong cards pass `--digest`, and every true trail reaches the honest card. I-1 and M-1 are the gaps in the told net.
- **Q2 (rules 1-5).**
  - **Rule 1** is met. Every seed-named line names the re-mint first, then the kit reading when `at_off`. The kit cause is in the lead whenever any line has a kit reading (`remedies(one, kit)`).
  - **Rule 2** is met:
    - a `--seat-map` tie prints "stored @i (typed @j)" and a `--word1` tie "typed @j (stored @i)";
    - every reading stays an "if";
    - `elsewhere.dedup()` is safe, since at most two ties exist and equal ones are adjacent.
  - **Rule 3** is met in the CLI:
    - SeatMapDisagreesSeed prints "stored @i is typed @j", plus both causes.
    - Word1Disagrees gets `stored: Some(i)` from `create_letters` and prints "typed @j is stored @i", plus both causes.
    - Word1-vs-map names the numbering cause only; that is correct, since no key is involved.
    - In the m10a corpus `stored` is `None`. It is a library path with no template, so it prints one numbering.
  - **Rule 4** is met for the holder re-mint only (I-1).
  - **Rule 5** is met. `create.rs:1933-1985` reads the seeds (`seedrun::read`), then `--seat-map` (length from `stored_to_typed` while the plate refusal is pending), then `--word1`, and only then returns the plate refusal. Record off-path refusals keep their earlier place, as E58 says.
  - **Text location:** three modules (N-3).
- **Q3 (folds).**
  - **M-1 row.** I mutated `far_delays`' site (guard.rs:2090, `member_paths(e, 0)`) in a scratch copy. Only `jf8_a_r1_far_delays_…` fails, and the M-2 row and `pe_sweep_…` pass.
  - **M-2 row.** I mutated `lockup_window`'s site (guard.rs:1909): the M-2 row and `pe_sweep_…` fail. I also tried an early `return Ok(Vec::new())` past E_0: only the M-2 row fails, printing "epochs 0-1302" against the expected "0-1902", and `pe_sweep_…` survives. So the row can fail, and it catches what `pe_sweep_…` cannot.
  - **M-3.** The manual and E58 no longer say "refused by name". No rebind is named as wrong in any of the 3,945 refusals.
  - **N-1.** Replaced by `tie_reading`; followed above.
  - **N-2.** Recorded in FOLLOWUPS with owning phase "none".
- **Q4 (vectors).** `git diff a7305fdd 0b40c24c` on `crates/mr-codec/tests/vectors` shows 3 files, each with one line changed: the `"refusal"` string only. No key, address, outcome or `trace_rows` changed. `mr vectors --out DIR` plus `diff -r` against the committed corpus is identical.
- **Q5 (RED-ness).** Each RED tree was a separate `git archive` with its own target dir.
  - **102bbacf:** 4 of 25 `jf8_` rows fail, each at its own assertion:
    - heirs-only and heidi-only at jf8_items.rs:465 (`assert_no_seat_claimed`: "as bound: re-mint");
    - all-seeds at :485 (the kit cause missing from the lead);
    - the map row at :593 (the withdrawn first-ruling text).
  - **fc82f612:** 2 of 29 fail: the typed-order row at :708 ("whose path it is at: bind it", the r248 swap) and the superseded `--word1` row at :770.
  - **Final rows against the pre-addition code.** I also ran 0b40c24c's `jf8_items.rs` against fc82f612's (= 66bd59a8's) code: of the 12 `jf8_r8_1_`/`jf8_a_r1_` CLI rows, 10 fail and 2 pass. That matches the fold report.
- **Q6 (docs).**
  - **TRACE.** The 20 JF8 rows equal the 20 `jf8_r8_*`/`jf8_a_r1_*` fns (`diff` empty). Other `jf8_*` fns are older JF-phase rows in `jf_items.rs`. Both test files are in their `all.rs`.
  - **Counts.** Checked by script: every row's columns sum to its Rows, and the columns sum to the Total 2492 (P 888).
  - **E58.** Accurate except L12752/L12763 (I-1). FOLLOWUPS correctly says "pending re-review".
  - **Manual vs binary.** The lead, reading, tie and "so read" forms in 612f9ffd match the binary's output word for word on J2. The "C,I,E,J,A" map example is illustrative; J2's own stored map is I,E,C,J,A, and the manual names no co-signer letters there.
  - **Not run:** `make lint`. Scope was the text checks above.
- **Q7.** The suite ran once at 0b40c24c (`cargo nextest run --locked --no-fail-fast`): **3170 run, 3170 passed, 31 skipped**. `cargo clippy --locked --all-targets -- -D warnings` exits 0.
- **Clean-up.** All probes, mutants, RED trees and fixtures were deleted with the target dir. The worktree is clean (0 lines).
