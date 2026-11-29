# Whole-diff review: JF2 Minors batch M3, r1

Scope: `34e7dff..84b88aa` on `claude/project-thread-o0042a` of mnemonic-refugium
(036832b RED, dce9628 GREEN, 84b88aa docs; confirmed with `git log`; the
implementer's "descriptor-mnemonic" naming in its hand-back is a slip, the
commits are on this branch) plus toolkit `4457aa8` (`45-mr.md`). Items: R2-25,
R2-26, R2-27, R2-28, R2-29, R2-S1, R2-S2, R2-S3, R2-S6, M2 r1 leftovers N-1,
N-2, N-3, Minor 1.

Gates (one run, captured to `target/tmp/jf2m3-r1.txt`):
`CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`:
**1,966 passed, 0 failed, 30 ignored** (matches the implementer's count).
`cargo fmt --check` clean; `cargo clippy --locked --all-targets -- -D warnings`
clean. All 22 new TRACE rows are present and passed by exact name
(`jf2_n2_remedy_lines_once_on_terminal` runs as
`export::remedy_tests::jf2_n2_...`, a unit row in the bin crate).
Disk was 3.3 GB at start; the prune the brief allows was refused by the
permission layer, so none was done and the build fit anyway (3.0 GB left).

## Verdict: GREEN (0 Critical, 0 Important, 4 Minor, 4 Nit)

## Critical
None.

## Important
None.

## Minor

**M-1. R2-27: on testnet3 the "one line" is printed on essentially every run, and
the 180-day pass window is dead code for any real card.**
`crates/mr-codec/src/tip.rs` `check_test_chain` (the branch added in
`check_tip`). Only `Network::Testnet` reaches it (`Network` has no testnet4:
`--network testnet4` is a clap usage error, checked; regtest has no anchor and
never entered the extrapolation; signet and main keep `check_tip_against`).
The anchor is the 2011 genesis (height 0), so any 2024+ testnet tip is years
off and always draws the note; a tip "within 180 days of the anchor" is only
a 2011-era tip, which no card minted by this release can carry. So the testnet3
check is now, in effect, an unconditional advisory line, and carries no signal
that distinguishes a dropped-digit height from an honest tip. This does not
weaken any refusal: off mainnet the old check was `Warn` only (spec §7
L8548-8550 "off mainnet the height/time check only warns (test chains do not
keep 10-minute blocks)"; the refusal at L8568-8583 is mainnet), and the
impossible-tip refusals (`impossible_tip`, height >= 500,000,000, time before
genesis) run before the branch on every network, so a swapped `--height`/`--time`
is still refused on testnet. The reading is within the spec; the E52 text and
the manual describe the line as shown "when the tip would have disagreed",
which is true but reads as a rare event. Suggest the E52 "Owner choice" say
plainly that every real testnet3 run prints it.

**M-2. R2-27: `--accept-tip` and the `on_override` caution are silently dropped on
testnet.** `check_test_chain` returns a `Verdict` with no `on_override`, so
`--accept-tip` on testnet no longer prints "an heir's default scan may not
reach members funded with this tip" (it did before, as a `Warn` with
`on_override`). Harmless on a test chain (the flag has nothing to accept) and
the manual says so; noting it because the flag is still accepted without
comment. Optional: a one-line "`--accept-tip` has no effect on testnet" or
leave.

**M-3. R2-S2: `#k` ordinal can name a carrier the printed command does not
contain.** `crates/mr-cli/src/member.rs` `md_command` / `seat_directives`.
The `#k` ordinal is ranked over every given key sharing the chunk-set id
(`same` is built from all `keys.inputs`), while `--from-mk1` carries only the
plates that filled a seat. If two distinct plates share a 20-bit chunk-set id
and only one fills a seat (the other is surplus), the command says `#2` over a
one-carrier id and `md` refuses it. Needs a chunk-set-id collision plus a
surplus plate, so very rare; the old per-line output had the same ranking but
assumed the user passed all plates, the new "runnable as printed" claim does
not. Fix: rank `same` among the plates that appear in the command, or include
every plate sharing a seated id.

**M-4. R2-S2: a member seated partly by seeds prints a command that seats only
the plate-filled slots.** `md_command` returns `None` only when no plate
filled a key; with one plate and one seed it prints a runnable command whose
descriptor leaves the seed-filled slot keyless (as the old `--seat` lines
did). Not wrong, but the manual's "runnable as printed" does not say the result
is partial. Doc nit-level, listed Minor because of the "paste and trust"
reading.

## Nit

**N-1.** `design/TRACE_mr_v0_1.md` row for R2-S3 cites spec `L10917` with the
quote "prints the lead achieved"; that string is not at L10915-10919 (the
text there is "the lead achieved (§7)" in a different sentence). The E52 text
correctly calls S3 a build default beyond the spec's list. Re-quote or cite
the E52 section.

**N-2.** `jf2_n2_remedy_lines_once_on_terminal` and
`remedy_copy_on_stderr` test `!x` on a bool; the wiring to
`out::stdout_is_terminal()` (the actual N-2 behaviour on a tty) has no test.
Acceptable (a pty is not available in the suite) but the TRACE row calls it
the terminal check. `stdout_is_terminal` uses `std::io::IsTerminal`, which is
cross-platform (Windows included), and `std::io::stdout()` stays confined to
`out.rs` (the existing source-scan tests `m13a_fold_r4`/`r5` still pass;
`repair.rs` and `common.rs` go through `Sink::stdout()`).

**N-3.** `crates/mr-codec/src/plates.rs:1257` doc-comment and spec §4 L4611 still
quote the bare `md … --seat` form; the E52 R2-S2 section covers the change, but
the spec text itself was not amended (per the "plan is the defect" rule this
is the errata route, which is fine).

**N-4.** Signet keeps the full tip check on the stated ground that "its blocks
are on time" (E52 R2-27). That is an unverified plausible-but-possibly-wrong
protocol fact (CLAUDE.md asks for authoritative source text); real signet may
lag the 600-s extrapolation from genesis by more than 180 days by now, in
which case signet draws the old false alarm. I could not check a live signet
tip offline. The decode wording for signet ("dates are rough") is honest.

## Hunt results (no finding unless listed above)

1. **R2-27.** Only `Network::Testnet` enters `check_test_chain`. Spec L8548-8550
   and L8583 say off mainnet the check only warns and (L8583) that the refusal
   names the anchor's age for old binaries; the new function warns, never
   refuses, and mainnet/signet/regtest are byte-for-byte unchanged
   (`jf2_27_signet_and_mainnet_keep_the_check`, `jf2_27_signet_still_checked`,
   `jfn_accept_tip_not_suggested_when_given` re-pinned to signet, where the
   suggestion still exists). The impossible-tip guard precedes it. See M-1/M-2.
2. **R2-25.** `set_aside_remint` removes a given card only when its flag is
   `--sibling`, `g.set_id` equals the minted card's set id AND its digest
   equals the minted digest, both computed from the same `build_card()` the
   run emits (re-encoded and re-decoded). Different keys/slots change the
   set id or digest, so another wallet is never set aside
   (`jf2_25_upgrade_other_card_on_same_keys_still_collides`: a `classic`
   table on the same keys still exits 1 with the unchanged remedy). Identical
   set id and digest is the identical card, so a real collision cannot be
   hidden: a collision with itself is the re-mint. The set-aside prints a
   note. `build_card` failure is swallowed (`if let Ok`), which falls through
   to the ordinary collision test, the safe direction. `create` is unchanged.
3. **R2-S2.** md-cli sources at the pinned rev (`/home/claude/descriptor-mnemonic`
   HEAD 6cf6599 = the pinned md-codec rev): `md descriptor` takes positional
   md1 phrases, `--from-mk1` (num_args 1.., conflicts only with `--template`),
   `--seat` (repeatable, `@i=CHUNK-SET-ID[#K]`), `--network`
   (`mainnet|testnet|signet|regtest`, matching `md_network`). The printed line
   is one line, single-quoted `--seat` values only, no heredoc or `$(`, so
   fish-safe; the md1/mk1 strings are bech32. `Keys.texts` stores only
   `parts` of keys the caller supplied; the command prints only plates
   (`is_plate`), never a seed (seeds are not in `Keys`), and an xpub record
   is not printed unless it is a plate. No secret reaches stdout. See M-3, M-4.
4. **R2-S1/S3 dates.** `decode` prints `network: N, coin type C`; mainnet
   dated from its anchor; signet dated at 9 min/block from genesis with an
   explicit "rough" line; testnet/regtest undated with a line saying why, so no
   wrong date is presented as fact. `current` S3: `slot.nearest(epoch)?` uses
   the same `locks(e)` the answer already used (no new error path);
   `days_count` clamps a negative lead to 0; dates use the given tip.
   Snapshots (5 content changes) show exactly the added line.
5. **R2-S6.** Static text, no plate echoed (`jf2_s6_...` asserts a slice of
   the plate is absent); only `InvalidChecksum { .. }` maps to it, other
   `ms_codec` errors keep their text. `ms repair` exists in the toolkit manual
   (`43-ms.md` "## ms repair"). Vector `m10a_refuse_ms1_corrupted.json`: only the
   `refusal` string changed (from `seed 1: invalid short checksum (input
   withheld)`), as intended.
6. **Minor 1.** The `candidate:` note carries seat letter, seed *position* and
   the seed's 4-byte master fingerprint plus the card's declared fingerprint
   (public-grade, already in the candidate's descriptor and the stderr
   warning); no seed words, ms1 text or entropy. It does not start with
   `printf `, so the `grep '^printf '` CALLS_AS_SCRIPT recipe is unaffected;
   it is emitted via `r.lines` beside `confirmation_report()` like the other
   stdout prose, and the heir-file head carries it (accepted as `note` or
   `# note` by the test).
7. **N-2.** See Nit N-2; no Windows issue.
8. **Re-pins.** `jf_items.rs` (coin-type `lacks` narrowed to the warning text,
   the new network line contains "coin type"; the warning is still absent),
   `m11_fold.rs` (`md … --seat` prefix dropped), `m10a_seeds.rs` (new reason),
   `jfn_accept_tip...` (testnet -> signet): all follow from the intended
   changes and none loosens an unrelated assertion. Three snapshots lose only
   insta's `assertion_line:` header (N-1, `jf2_n1_...` enforces).
   `crates/mr-cli/tests/m14_regtest.rs` `#[ignore]` rows: no assertions on the
   changed texts (grep: no tip-note, `md … --seat`, or decode network text);
   unchanged.
9. **Manual.** Toolkit `4457aa8` matches the code: Tip row (testnet line,
   negative-age line), decode network/dating, `--as md1` command, `current`
   deadline line, candidate marker, ms1 reason, all verbatim from the source
   strings. (Not re-run `docs/manual/tests/lint.sh`: the units
   `--template-preset` flag row is in the diff; spot-check shows it.)
10. **Exit codes.** Unchanged: R2-29 unknown preset exits 1, template beside the
    preset or neither exits 2 (clap `conflicts_with`/`required_unless_present`),
    R2-S6 stays exit 1.
