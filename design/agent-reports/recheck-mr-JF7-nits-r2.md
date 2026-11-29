C=0 I=0 M=0 N=2

Review of 3e00f3e7..8e2b1f94 (RED 0afe848c, GREEN 485db823, docs 8e2b1f94) and toolkit 84257353. Read-only; builds ran in my own target dir and a `git archive` copy, both deleted.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

**N1. The new `subcommand` doc comment swallowed `card_in_variadic_flag`'s.** `crates/mr-cli/src/common.rs` L1660-1675: `subcommand` was inserted between the three-line "The flag that takes values ([`crate::VARIADIC`]) …" comment and `fn card_in_variadic_flag`. Rustdoc now gives `subcommand` both comments joined, and `card_in_variadic_flag` none. Move `subcommand` (with its doc) above that comment. Cosmetic.

**N2. The manual's seat-check example prefix is a real set id, but not the example card's.** `45-mr.md` L2987 now reads `17df92c5…` (`17df92c526428c7b` is the set id of the BIP 32 test-vectors card at L475). The `--for-spend` example above it is `[card 01a0adbd]`, whose set id is `0bcbf7c84ecc9a8b` (L3306: "set id 0bcbf7c84ecc9a8b, card digest 01a0adbdf3d19c6e"). The prefix is no longer the digest, which was the finding, but a reader who compares it with that card's set id will see a mismatch. `0bcbf7c8…` would fit the card shown.

## Verified

**`subcommand` and global flags**
- `main.rs`: the only global flag is `--network` (`global = true`, takes a value). Nothing else takes a value before the verb. `--help` and `--version` take none.
- `--network=testnet` is one token starting with `-`, so it is skipped and the verb is still found.
- `--network testnet verify …` skips the value. The row's `--network testnet` before `verify` case passes.
- `card_out_of_variadics` (`main.rs`) scans the line the same way (skips args[0], `--network` plus its value, first non-`-` word is the verb), so the two agree. There are no subcommand aliases and no `infer_subcommands`.
- `clap_message` receives the original line (`main.rs` L336), so args[0] is the program, as `skip(1)` assumes.

**The original J7 N-1 note**
- The condition only gained `subcommand(args) == Some("verify")`. `--passphrase` in args and a `--hot-record` entry in the missing list are unchanged. Every `verify` form it covered still gets the note.
- `jf7_n_j7n1_verify_card_form_passphrase_gets_the_note` passes at GREEN, as do the other 8 `jf7_nits` rows.
- At GREEN the `upgrade` row prints clap's list with no note and no `hunter2`.

**RED**
- `git archive 0afe848c` in a scratch dir, with source mtimes touched. Without the touch cargo reported the earlier GREEN build as fresh and all 9 passed, so a RED check needs the touch.
- After the touch the row fails at its own assertion, `jf7_nits.rs:216` (`lacks(&o, "takes no passphrase")`): the output is clap's list followed by "note: `verify`'s card form takes no passphrase …". The earlier `has(&o, "--hot-record")` and `code(&o, 2)` passed. The other 8 rows pass at RED.
- The `--network testnet` half is a guard that already held at RED. That is declared in neither TRACE nor E57, which is fine because the row's reason to fail is the `upgrade` half.

**M1 text against `seating.rs` `finish`** (L4252-4325)
- The first loop acts on a `Seed` or `Child` filler's key with no condition, so the seed half holds on every card.
- The second loop acts only on a record in `skipped_records`, not met, and not already confirming a seat. It then calls `fingerprint_differs` when the record is a seat's key at its path. A record reaches `skipped_records` only through a keyed seat at its path.
- So the E57 row, the FOLLOWUPS entry and the manual ("on a card that keys a seat at that path"; "a record that only repeats a plate's key is passed without a word, since the plate already fills the seat") match the code. The manual sentence is also internally consistent with the seed half, which is stated without the condition.

**Manual 84257353**
- It changes only the `--keys` record row and the `--for-spend` example paragraph, and the diff is as the commit message says.
- `[card …]` is the digest prefix (L583-585, 2956, 3306), so the note in the example is right.

**TRACE counts**
- Script over the "Counts per phase" table: per-row D/P/W/O/F/V/A sum to each row's Rows. The column sums are 2441, 99, 840, 125, 521, 226, 215, 415, which equal the Total row.
- JF7 is 100 rows (P 98), up by one P row, and the Total row is 2441 (P 840).
- `jf7_n_r1_upgrade_passphrase_gets_no_verify_note` appears once as a fn and twice in TRACE (the new row and the counts paragraph). `jf7_nits.rs` has 9 `fn jf7_n_`: 8 plus the one added.

**Errata and FOLLOWUPS**
- E57 "Nits re-check r1 fold" matches the code and the manual on M1, M2 and N1.
- N2 has no code to check.
- FOLLOWUPS carries the same three lines.

**Not run**
- The full suite (the brief settles it as green with 3117 passed). I ran `jf7_nits` at GREEN and RED only.
