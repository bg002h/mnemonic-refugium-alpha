C=0 I=0 M=1 N=2

## Findings

**M1 (Minor): the toolkit manual's re-wrapped paragraph (toolkit `6ff594e`) breaks CommonMark rendering for the rest of that paragraph.**
- Location: `/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:2153-2155`.
- The new text is ``` ``leave such a seed out and give its seat's mk1 plate with `--keys```) ```.
- Why it breaks:
  - The span opens with a double backtick.
  - It ends with `` `--keys``` ``, where a single-backtick run is followed by a triple-backtick run.
  - In CommonMark, a closer must be the same length as the opener, so the double-backtick span never closes. The `` `` `` is printed as literal text.
  - The single backticks after it then pair up wrongly. Every code span after it is inverted, through the end of the paragraph at `` (`GIVEN_SEED_01`) ``.
- I rendered the paragraph with markdown-it-py in CommonMark mode. The output is: `` ``leave … mk1 plate with <code>--keys```), flags a seating that uses a seed </code>--child<code> declared (</code>mr member<code>takes no</code>--child … ``.
- mdBook uses pulldown-cmark, which follows CommonMark for code spans.
- The old text (`with the same parenthesis`) had no such span and rendered correctly.
- Fix: end the span with a space before the closer, `` `--keys` `` ``, or rephrase so that `--keys` is not the last thing inside the double-backtick span.
- The same pattern already exists, and is already broken, at `45-mr.md:249`, `:336` and `:338`. Line 336 renders as `` <code>seat @1 … `--keys``` (</code>seats @0 … ``. Those are outside this diff but have the same cause and could be fixed together.

**N1 (Nit, pre-existing): the `--passphrase` note is printed by more verbs than it names.**
- `crates/mr-cli/src/common.rs:1474` fires for any verb whose grammar lacks `--passphrase`.
- I ran the built binary: `decode`, `repair`, `current` and `units` also print it, each with exit 2. The note names only `verify`, `member`, `address` and `export`, and its "give … with `--keys`" advice means nothing in `decode`, `repair`, `current` or `units`, which take no `--keys`.
- Nothing it says is false. It is just not addressed to the verb that printed it.
- The new errata sentence repeats the narrow scope: `design/SPEC_ERRATA_mr_v0_1.md` "E55 Review r4 fold" I1 says "printed when `verify`, `member`, `address` or `export` is given `--passphrase`".

**N2 (Nit): `NO_SEED_ON_LINE` now has two colons inside one parenthesis.**
- The text is "(`member` and `export` take no passphrase: leave such a seed out: its seat's mk1 plate, on this line or given with `--keys`, stands for it)" at `crates/mr-codec/src/export.rs:434`.
- It is correct (see below), just stacked. r4's suggested wording with an inner parenthesis, or "; its seat's mk1 plate …", would read more easily. This is cosmetic only.

## Checked and fine
- **The `NO_SEED_ON_LINE` "on this line or given with `--keys`" wording is true on every line that prints it.**
  - There is a single source: `spend_header_for` (`crates/mr-codec/src/export.rs:400-409`), called only at `crates/mr-cli/src/export.rs:1162`. The same `spend` vector feeds stdout (`spend_block`, :1567) and the heir file (`quick_calls`, :1586). Executor, sealed and open kits all reach export through this path, and no other code builds this header.
  - `NO_SEED_ON_LINE` is chosen when `notes` is empty and `bound` is not empty.
    - `notes` is built from `stem_inputs`' seeds, so empty `notes` means no `Filler::Seed` and no `Filler::Child` on the line.
    - Seatings with missing seats are skipped (:1144).
    - So every seat on the line is filled either by `Filler::Key` (a plate on this line) or by `Filler::PubkeysTlv` (keyed by the card, not on the line).
  - A line can carry plates for some seats while the heir's seat is keyed by the card. In that case "on this line" is false for her, but "or given with `--keys`" is true: r4 showed a plate for a card-keyed seat is accepted by `member --for-spend` and counted as a signer.
  - If her seat is plated on the line, "on this line" is true and no duplicate is invited.
  - The disjunction therefore holds in both cases.
  - `--try-seatings`: each seating's line binds plates per that seating. The claim is about the true seating, and the wrong ones show nothing anyway, as `HIT_TO_MEMBER` says.
  - Export refuses records, so `bound` holds plates only.
- **`NO_SEED_NO_PLATE_ON_LINE` is unchanged and still correct.** Every seat on such a line is keyed by the card, so "give its seat's mk1 plate with `--keys`" is right (r4's probe gave exit 0).
- **"(in `verify`, also its device record)" is true.**
  - `plates.rs` `records_are_keys` is true for Create, Upgrade, Decode and Verify only.
  - `export` and `--for-spend` refuse a record (`RecordNotAKey`).
  - Plain `member` and `address` use a record only to confirm a seat.
  - This matches manual `45-mr.md:260`.
- **Every pinned copy of the old texts is updated.**
  - `grep` for "plate or device record" and "leave such a seed out and give" across `crates/` finds only:
    - the `NO_SEED_NO_PLATE_ON_LINE` constant;
    - its two pins (`jf5_items.rs:1423`, `pr43_journeys_r5.rs:1075`);
    - the unrelated "give its plate or device records" message (`jf_items.rs:3945`).
  - The "take no passphrase yet" refusal texts in the m10a vectors, `jf_seating.rs` and `jf_wrong_seed.rs` are a different message, plate-only, and correct.
  - `m14_regtest.rs` and `m15_offline.rs` carry no copy; the `m15` "device record" hits are fixture comments.
  - The three `m12_golden` export snapshots are updated.
  - The manual carries no copy of the clap note.
- **The RED commit is genuine.** At `d010872` exactly the three named rows fail, each on its text assertion:
  - `jf3_nit_passphrase_flag_in_read_verbs_is_explained` (jf3_items.rs:3031);
  - `jf5_q3_no_seed_header_does_not_advise_a_passphrased_seed` (jf5_items.rs:1412);
  - `r5_1_export_spend_line_no_seed_says_add_seeds` (pr43_journeys_r5.rs:993).
  - Everything else passes: jf3 110/1, jf5 56/1, pr43 29/1, m12_golden 5/0. The tightened N2 assertion in `r5_1_export_no_seed_header_without_plates` passes at RED, as it should, since it only strengthens a check that already held.
- **Head `fc27661` passes.** jf3_items 111, jf5_items 57, m12_golden 5 and pr43_journeys_r5 30 all passed, 0 failed. `cargo fmt --check` is clean.
- **Spec agreement.** `design/SPEC_refugium_mr1.md:9211-9218` is plate-only ("leave it out and give its seat's mk1 plate with `--keys`" / "leave it out, and <plate|record> <k> fills the seat"). The new header ("its seat's mk1 plate … stands for it") is consistent with it and remains a *default*. The spec is unchanged in this diff.
- **Errata, TRACE and FOLLOWUPS.**
  - The E55 "Review r4 fold" entry matches the diff for I1, M1, M2, N1 and N2, apart from N1 above.
  - The corrected r3 I1 sentence is accurate.
  - TRACE has 0 new rows and 3 re-pinned, which matches the rows changed.
  - The FOLLOWUPS r4 bullet's SHAs (`d010872` / `258a00f`) and tallies (C=0 I=1 M=2 N=2) match the r4 report.

## What I ran
- Read `CLAUDE.md`, the r4 report (r3 as cited in it and in the errata), `git diff 2c31e26 fc27661` in full, and toolkit `git show 6ff594e`.
- Read `export.rs` (codec :340-440; cli :1040-1185, `stem_inputs` :2285, `spend_command` :2478), `plates.rs` `records_are_keys`, `common.rs:1460-1480`, and spec :9205-9222.
- Grepped crates, vectors, snapshots, m14/m15 and the manual for the old and new texts.
- Scratch clone at `/home/claude/review-r5-src` with `CARGO_TARGET_DIR=/home/claude/review-target-r5`, debug info off:
  - `cargo test --locked -p mr-cli` on the four affected test binaries, at `fc27661` and at `d010872` (results above). nextest is not installed in this environment, so I used `cargo test`.
  - The built `mr` binary: `--passphrase` given to each of decode, verify, member, address, export, repair, current and units.
  - A full `cargo test -p mr-codec -p mr-cli` timed out at the 590 s cap: 1243 passed, 0 failed before the cutoff. So I did not reproduce the errata's full totals.
  - `cargo fmt --check` passed.
- Rendered the manual paragraph, before and after `6ff594e`, and lines 336-338 with markdown-it-py (CommonMark mode).
- Afterwards I deleted the clone, the target dir, the Python package dir and the logs. The repo was not edited (`git status` clean).
