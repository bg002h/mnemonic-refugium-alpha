wd-api: 0C/0I/1M/2N

# Whole-diff review, mr-codec API build, slice `api` (B1 to B3, P5)

Reviewer: Opus, medium effort. Branch `build/mr-codec-api`, head ba1d2bf0, base
030b2747. Read-only on the worktree; mutations ran on a `git archive HEAD` copy
(`/scratch/code/shibboleth/review-apibuild-api-copy`, target dir
`/scratch/code/shibboleth/review-apibuild-api-target`, both removed at the end),
on the pinned 1.85.0 toolchain.

## Spec vs code (sections 3 and 4), checked mechanically

- `crates/mr-codec/src/api.rs` vs `scripts/api-stub/lib_stub.rs` module `api`
  (indent removed, `stub::` read as `crate::`, `use super::stub;` dropped):
  `diff` shows only rustfmt line wrapping. Re-exports, `Outcome`, `Capture`,
  `lower`, `finish` and the four calls match the stub. The signatures match
  section 3.1, and the network is required.
- `app/io.rs` vs the stub's `app::io`: the only differences are the `//!` header
  (B2 step 1) and `super::` becoming `crate::app::` (C1). `ScriptedIo` field names
  are `stdin`, `at`, `said`, `terminal_out`, as section 3.3 says.
- `app/request.rs` vs the stub's `app::request`: identical except the header,
  the `use` paths and one doc comment (N1). The derives, the hand-written
  `Default` (`min_lead: 30` on `CreateRequest` and `GuardRequest`) and the `Drop`
  scrub sets match the section 3.6 table. The only clap defaults on the twins
  are `min_lead` "30" (create.rs, handout.rs) and export's
  `default_missing_value = "4"` on an `Option`, whose absent value is `None`. So
  the type defaults are right.
- `app/root.rs` `ask_root_passphrase`: the body is the stub's text. Against the
  base, the only change is `ask_secret` → `io.ask_secret` and
  `Sink::stderr().line(T22)` → `io.stderr_line(T22)`.
- `app/common.rs` `Stream`/`Printed`/`Report::printed`: same order and texts as
  base `Report::write` (seed prints, notes, `warning: …`, out, trailer). The
  `mr-cli` `ReportWrite::write` follows section 4.3 exactly. `secret_line` and
  `line` write the same bytes.
- `mr-cli/src/terminal.rs` is the same as section 4.2. The
  `cannot write the heir file (`--heir-file`): {e}` text and the `Refused(m)`
  mapping are unchanged from base export.rs L1984-L1990.
- Twins (B1): a script compared each `impl crate::<file>::<XArgs>` block in
  mr-cli with `cli_stub.rs`. The differences are only rustfmt wrapping, the
  `ExportArgs` `child: take(child),` change the spec allows, and the section 4.1
  wrapper text. Every `take_request` destructures with no `..`, so the compiler
  enforces the field counts.
- `run_args` in the four verbs is in its P5 form (section 4.3). `main.rs`
  arms take `mut a`. The two `#[allow(dead_code)]` lines are gone.
- The `record_*` call sites (create.rs L3495, export.rs L1329, before
  `list_descs(&descs, false, r)`, and address.rs L267, before the
  `address (…)` line) are where section 3.3 puts them, one each. `descriptors:`
  is printed only by `list_descs`.
- `mr` behaviour: `api::verify` and `api::address` lower-case values that `mr`'s
  parsers (`parse_id`, `parse_kits_updated`) have already lower-cased, so
  nothing changes. `finish`'s `drop_usage_quiet` is the same as `main`'s and
  runs before it. Only `member` uses `trailer_unless_usage`, so for the four
  API verbs it is a no-op. `*r = o.report` replaces a report that is still
  empty.
- Moved code has no stdin, stdout, stderr or `IsTerminal` access, and no
  `print!`/`eprintln!` (grep of `app/` and `api.rs`).

## Randomness

Grep of api.rs, app/io.rs, app/request.rs, app/root.rs and terminal.rs for
rand/getrandom/OsRng/SystemTime/Instant/nonce/salt/env found nothing. No
dependency or Cargo.lock change. None.

## False PASS (mutations)

Run on the scratch copy (`api::` and `api_parity::` filters, 21 tests):
- Removing `lower(&mut req.digest)` makes T13 `api_verify_digest_upper_case`
  fail. It bites.
- Removing ScriptedIo::ask's `said.push('\n')` together with Capture's
  `self.minted = Some(..)` makes T1, T4, T8, PAR-1 and PAR-5 fail (5 of 21).
- Removing `lower(&mut req.set_id)` and `lower(&mut req.kits_updated)` leaves
  all 21 passing. See M1.

A named mutation that each remaining test catches (not run): T2, ask_until_empty
not stopping at the blank line. T3, the `\n` pushed only when a line was read.
T5, `heir_file_check` returning `Ok`. T6, notes and warnings swapped in
`printed()`. T7, the `mr: ` prefix dropped in `Outcome::stderr`. T9,
`record_descriptors` storing nothing. T10, `record_address` storing nothing.
T11, the `heir_file_check` call removed from export (the run then exits 0).
T12, the network parameter dropped from `create` (the `no_run` doc test then
fails, verified by the spec author). `cargo test --doc -p mr-codec` runs both
api doc tests (compile and compile fail, both ok).

## Findings

- **M1** [build; spec gap] MD-13 (a)'s lower-casing of `VerifyRequest::set_id`
  and `AddressRequest::kits_updated` is untested. Deleting both `lower(...)`
  lines leaves every `api::` and `api_parity::` test green. Only `digest` is
  pinned (T13). Today's code is correct. Fix: add a T13 twin for `set_id`
  (verify) and one for `kits_updated` (address).
- **N1** [build] `app/request.rs` doc of `CreateRequest::card_order` says
  `` `crate::app::create::CreateArgs::card_order` ``. C1's R-PATH rewrote the
  stub's `crate::create::CreateArgs` inside a comment, and `CreateArgs` stays
  in mr-cli, so the named path does not exist. It is not a link, so rustdoc is
  silent.
- **N2** [build] `TerminalIo::stderr_line` makes a fresh `Sink` for each line.
  At the base, rootrun's fingerprint line and T24 line shared one `Sink`, so
  after a stderr write error the second line is now tried again. The bytes are
  the same on a closed stderr. This is the spec's text.
