r1-CF: 0C/1I/3M/3N

# J2 build plan review r1, slice CF (Step 2, Step 3, §8.2-§8.3)

Reviewer: Opus, high. Plan `design/PLAN_build_fold-j2.md` at `787b3b60`.
Scratch worktree `/scratch/code/shibboleth/scratch-j2-r1-CF` off `787b3b60`
with steps D, R, E, C, F applied (plan-edits counts 9/37/12/15/43), built.

## Progress
- Complete. Read Step 2 (1204-2683), Step 3 (2684-4464), §8.2-§8.3
  (10239-11313) in full; spec §5e whole, §5d *The successor command*, §7
  `create` kits (later-card line) and day-0 checks (heir line, Q2 form).
- Every C text (C2, C4-C6, F1) compared with the spec's wording (by eye,
  and fixed texts by script: AT17's way out, AT18 line 1, AT32, the
  consent clause, AT24, the `--root-letters` help and refusal, AT20, H-S's
  new-root line all byte-equal); composer part order checked against §5d
  parts 1-7 with §5e 1b, 3, 4a and item 8.
- F: `rootrun::step1` order, T10's order and inputs, `root_made`,
  `kept_root_seats`, `kept_root_letters`, `later_seat_map`, F36 against
  the spec; CLI probes (below); a full nextest at F; Step 3's printed
  checker run verbatim on it (I1).

## Findings

### I1 [author] Step 3's printed step checker prints `step-FAIL` on a correct step F

- **Location:** `design/PLAN_build_fold-j2.md:4271-4287` (Step 3's run, the
  `S=F; python3 - "$S" target/gate/F.log <<'PY'` block), lines 4278-4280.
- **Failure:** its `home` regex reads only `fj2_` rows
  (`` r"^\| `(fj2_[a-z0-9_]+)` …" ``) and keeps non-`fj2_` failure names
  whole (`f.split("::")[-1] if "::fj2_" in f else f`). §4.3's table also
  homes ten rewritten non-`fj2_` tests, three of them after F
  (`fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused` home A;
  `fi_mr_child_letter_outside_mask_usage` home K), and they fail at F by
  design. **Measured** (worktree `787b3b60` + D, R, E, C, F applied,
  `cargo nextest run --locked --no-fail-fast`: `4008 tests run: 3953
  passed, 55 failed, 35 skipped`), the block extracted verbatim and run:
  `other failing tests: ['mr-cli::cli_tests fi3_root_child::fi_mr_child_letter_outside_mask_usage',
  'mr-cli::cli_tests fj1_add::fj1_add_eight_shapes_refused',
  'mr-cli::cli_tests fj1_add::fj1_add_no_room_refused']`, then
  `step-FAIL`. The same log under Step 2's checker (the `f[a-z0-9_]+`
  form) prints `step-ok`. The plan then tells Sonnet "Any `step-FAIL`: fix
  this step's code" — a correct step F gets "fixed" or stalls. The brief's
  "F prints `step-ok`" came from the replay helper's own checker
  (`mr-j2-open-tools/green.sh`), not this printed block. The parenthesis
  "the lead's copy governs" names no copy a Sonnet can find.
- **Fix text:** in Step 3's run replace lines 4278-4279 with Step 2's two
  lines:
  `home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))`
  and `fails = {f.split("::")[-1] for f in fails}`; and in the Expected
  paragraph (4289-4292) delete "(the J1 checker of J1 plan §4.2 over this
  plan's §4.3 table, order C F A N K P; the lead's copy governs)".

## Minors (one line each)

- M1 [author] Step 3's run (4262-4287) omits `cargo test --locked --doc` and `python3 scripts/trace-quote-check.py`, which Step 2's run has and the replay ran; add both lines and their "exit 0" to F's Expected.
- M2 [author] AT26b (F22) goes into the buffered `Report`, written after the run (`main.rs` `report.write()`), so on a terminal it shows after the root prompt and after the card is made, not "before any prompt" (§5e *Printed back*); `fj2_root_letters_printed_back`'s "before any prompt" leg (an empty-stdin run) pins only that the line was queued before the prompt. Minor: no wrong card (the text and its "stop and run `create` again" are the same; nothing is engraved at that point); wording or a stderr echo is the spec's call.
- M3 [author] Rules with no row that can fail for them (acknowledged in F's *Not covered*, not filed): T10's `--sibling-keys` branch and `key_order` (a mutation skipping it passes every row, measured by the author) and `--seat-map` as a letter source at a changed seat (`RunLetters::by_map`); file both as `deferred-minor` lines so the whole-diff review reads them.

## Nits (one line each)

- N1 [author] Step 3 leftovers addressed to "the lead": "The lead may rehome `fj2_at26_report_line` and `fj2_root_letters_printed_back` to F" (2986) and *Not covered* (4412-4414)'s "Step C needs a like re-pin of `j1_line` (and F40's FIND … may then need re-anchoring)" (stale: C14/C15 do it, F40 applies).
- N2 [author] `fj2_flag_root_letters_required_with_new_root`'s fixture cannot run its own remedy: adding `--root-letters B` gives "root 1's mask lists F, which no seat of this card takes" (FX4's mask {E, F}, a carry-over with no F seat; measured). The remedy is run on RBR (F's machine check 5), so text-only row, no printed command fails.
- N3 [author] Step 2's and Step 3's Expected quote the section authors' tree counts (3940/3939, 3953/3951) that the assembled build does not print (measured at F: `4008 tests run: 3953 passed, 55 failed, 35 skipped`); say they are not compared.

## Checks behind the verdict (not findings)

- Create-input table (commands this slice prints): AT29's `mr child --network <net> --letters <L>` runs without a card (probed: prompts for the root); AT28's and the rehearsal line's `mr child --check --network <net> …` with `--card` (taken with `--check`, `mr child --help`); `--network main` parses (`Network` Display is `as_str`); the heir line's and T20's `mr verify … --keys "…_1" "…_2" --card …` (`--keys` takes several values, `--card` exists); `--root-letters` values probed: `A`, `B,,D`, `B,`, `Q`, empty refused with "invalid value for '--root-letters <L,…>' at position 5 (not echoed): give root letters B to P, comma-separated"; `b, d` and `b,d,d` accepted; `--root-first-card` alone and `--root-letters` alone give clap's missing-requirement text, exit 2; AT23's parenthesis flags parse (r1 M4, author's measurement); AT87c's two remedies and the kept-seat refusal's remedy are run by rows.
- Probes at step F (scratch test, removed): RBR without `--root-first-card` gives AT23 "root 1 on testnet"; RBR with `--seat-map E,C,K,F` the kept-seat refusal for item 3, seat @2, K and D; with `E,hot,D,F` today's `hot` refusal, exit 2.
- Case tables (each cell decided by a block): step 1 (first card / successor / addendum × `--root-first-card`, `--seat-map`, `--root-letters`, `--no-fingerprints`, a bad `--root` value); root-made seats (no letters; a letter on no chain card, only a retired card, only a `--sibling`, only the new card; `@<h>` with its parent on a live seat or on none); `later_seat_map` (no map; wrong length; `hot` at a non-hot seat, at `@<h>` used or unused; a letter at a kept, replaced, added, kept-`@<h>`, replaced-`@<h>` seat); the composer (main or not, part 1b, kind, part 3, H-K/H-S/H-N/H-R). No undecided cell.
- Deferred minors whose text this PR changed, in this slice: r1 M13 (closed by Q2 = B, built by C5); r1 M9 (the heir check's place) untouched by the `--keys` rewording: stays Minor.
- External facts: T10's child fingerprints are each mask letter's BIP-85 child with no passphrase of its own (`rootrun::mask_checks` builds `chain()` over the whole mask).

## Design concern (ungraded)

- The later-card line in a new-root successor's kit names only the new root's letters, the first card's kit the old root's; a later card given both lists without the retired first card meets AT87c (fails closed, names the fix). Spec text.
