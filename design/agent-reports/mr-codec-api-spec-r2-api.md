r2-api: 0C/0I/2M/3N

# mr-codec API spec, review r2, slice `api` (§0-§3)

Reviewer: independent, Opus, medium effort. Spec worktree
`/scratch/code/shibboleth/mr-spec-codec-api`, head `7e9e9391`; code read at
`f8f8b786`; replay probed at `/scratch/code/shibboleth/mr-api-r1fold-replay`
(P5 `d12baed7`, P6 `fd21864f`). Read-only: nothing built, nothing edited in
either worktree, so no target dir to remove.

## r1 C/I of this slice: fixed?

- **api I-1** [fold 8516fbdb + 56ece33b]: fixed. §3.6 "What a field holds"
  states the precondition for every normalising parser; MD-13 (a) is in the
  stub (`lower()` on `set_id`, `digest`, `kits_updated`, requests by value).
  The replay's `api.rs` (fd21864f) is the stub's `api` body verbatim, modulo
  rustfmt (diffed). T13 in the replay sets `digest` to `688C769B7ED82CEE`
  and asserts code 0 and `verify: passed`. Checked at the base that the
  three lower-cased fields are the only ones whose parser changes case on
  the four verbs: `parse_hot_parent_fp`'s value is re-parsed into a
  `Fingerprint` by the moved code (`parentage.rs` L398-L402, `create.rs`
  L3007-L3011), so its case cannot change a verdict. `CardString`,
  `SiblingCard`, `parse_hot_record` and `parse_hot_key` return the value
  unchanged. The rest are typed.
- **api I-2** [fold 8516fbdb]: fixed. `shape_flag_order` is read only at
  `chainrun.rs` L1094-L1111, and only for a carry-over or room successor.
  The successor scoping is right: PAR-1 and T8 stay defined. `key_owner`
  and `card_order` match `sibling.rs` L880-L901.
- **api I-3** [fold 8516fbdb]: fixed. Both doc tests now carry the same
  `use` line and setup, so the `compile_fail` one fails only on the arity
  (E0061). The replay shows 3 doc tests.

## What was checked and held (r2)

- §3.3's prompt and stderr inventory, re-grepped over every moving file at
  the base. All of these are covered: the `ask*` sites (hotrun L479, L565,
  L632, L908; rootrun L240; parentage L302, L306, L319), the stderr writes
  (create.rs L2662, rootrun L253) and `stdout_is_terminal` (export L1827,
  L1844, L1929, L3629). `common.rs`'s only other `Sink` use is
  `Report::write` (B4). `ask_root_passphrase`'s new body matches the base
  (root.rs L78-L93), with T22 now going through `stderr_line`. ScriptedIo
  matches `common::ask`/`ask_until_empty` on a pipe line for line, and the
  replay's `app/io.rs` is the stub verbatim.
- Values. `create`: `run_numbered` is called once (`run_mapped`). After
  L3862 every exit is `?` or `Ok(SUCCESS)` (L5034), so a run can never give
  `Some(card)` with code 1. `export`: the one non-error early return (L1832)
  lists no descriptors, and `list_descs` L1947 is the only stdout listing.
  `address`: every fallible step (including `shape_summary_line`'s `?`)
  comes before the record point.
- `Outcome::stderr` against `run_main` (main.rs L395-L429): the report
  first, then `mr: {message}`. `Failure::keep` is only debug-asserted there,
  never printed. `Sink::secret_line` writes `text\n`, the same bytes as
  `line`.
- MD-9 mirror: the field counts (71/23/16/17/2/3/1/1/3/8) match the stub,
  and `cli_stub.rs` destructures the real twins with no `..`. The only clap
  defaults are `min_lead` (`default_value = "30"`) and `try_seatings`
  (`default_missing_value`, deferred N-1). No `value_delimiter` field is a
  string. `Cli`'s only global flag is `--network`.
- §2.4: `network_given()` true, `min_lead_given()` false, and
  `seat_check_usage` falling back to the index all hold (common.rs L442,
  L452, L801-L808).
- Entropy: the new code has no RNG. Root text comes in only through
  `Io::ask_until_empty` (`--root` takes only `-`).
- §3.5: `ExportRequest` does not implement `Drop`, so its
  `..Default::default()` is legal. The example's `Seat…`/`KeyRequest`
  literals type-check by reading.

## Minor

- **M-1** [fold 56ece33b] §8.1 T13 tests only `digest`. Deleting `lower(&mut
  req.set_id)` or `lower(&mut req.kits_updated)` from `api.rs` leaves every
  listed test green, so two of MD-13's three lower-casings are unguarded.
  Fix: add T13's `set_id: Some("2137A84B584E5429")` twin. `kits_updated`
  needs an addendum card, which the restore set has none of: say so, or add
  a row when one exists.
- **M-2** [fold 56ece33b] §12's STOP "a step would add an inline secret (not
  a heap-held `Zeroizing` type) to a request" literally covers B1's
  `Vec<String>` and `Option<String>` secret fields. §3.6 and the coordinator
  ruling allow those fields, so a literal Sonnet implementer can STOP at B1.
  This fails closed: it stops and asks. Conditions: (1) the parenthetical is
  read as the definition. It is secret-handling class, so it does not gate.
  Fix: "an inline secret (an array or other non-heap secret field)".

## Nits

- N-1 [pre-existing] §3 says the build "drops the stand-ins (`Failure`,
  `Report`, the `todo!()` functions)". The stub has other stand-ins the list
  omits: `ChildArg`, the `exit_codes` constants, `Failure::fail`/`From`,
  `drop_usage_quiet` and the Debug impl. The step texts make this moot.
- N-2 [pre-existing] The stub's `MintedCard` docs say "16 hex digits", but
  §3.4 says lower case. The doc should say lower case too.
- N-3 [pre-existing] §3.6 requires card fields "beginning `mr1`". `mr`'s
  `CardString` accepts any case and leading spaces (`common.rs:starts`) and
  passes the value through unchanged. The precondition is stricter than
  `mr`, which is harmless.

## Deferred minors re-graded (text the fold touched)

- api M-3 (§3.5 is still on the calling thread; touched by MD-13): still
  Minor. It fails closed with a stack-overflow abort.
- api N-1 (§3.6 touched): still a Nit.
- api N-2 (B1 step 3 now states it): effectively closed.
- None is now C or I.

## Design concerns (ungraded)

- `slots`, `shapes`, `keys_file` and `seat_lines` are paths (MD-9 mirror),
  so a GUI with a custom slot table must write a file for `api::create`.
- Validation that lives only in clap (for example `--digest`'s 16-digit
  length) is the caller's job. A GUI that skips it and passes `export`'s
  8-digit `[card …]` prefix gets "this is not that engraving" where `mr`
  gives a usage error.
