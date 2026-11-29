r1-api: 0C/3I/3M/2N

# mr-codec API spec, review r1, slice `api` (§0-§3)

Reviewer: independent, Opus, medium effort. Worktree
`/scratch/code/shibboleth/mr-spec-codec-api`, head `f912ead3`, code read at
`f8f8b786` (no `crates/` diff between them). Read-only; nothing built.
All findings are [pre-existing] (r0 author Opus medium; the only fold,
f912ead3, is the rulings header).

## What was checked and held

- **Io prompt inventory (§3.3).** Grepped every `ask(`, `ask_secret(`,
  `ask_until_empty(`, `Sink::`, `crate::out::`, `stdin`, `is_terminal`,
  `std::env`, `std::process` in every moving file (`create.rs`,
  `create/*.rs`, `verify.rs`, `verify/parentage.rs`, `export.rs`,
  `address.rs`, `keys.rs`, `seat.rs`, `handout.rs`, `vocab.rs`, `root.rs`'s
  `ask_root_passphrase`, `common.rs`), and every print and stdin read in
  `mr-codec/src`. The table's sites are complete: hotrun L479/L565/L632/L908,
  rootrun L240/L246/L253, create.rs L2662, parentage L302/L306/L319,
  root.rs L84/L85/L90, export L1827/L1844/L1929/L3629. `mr-codec` prints
  nothing and reads no stdin. No other direct stderr write on these paths,
  so "mr's stderr = `io.stderr()` then `outcome.stderr()`" holds.
- **ScriptedIo vs `common::ask*` on a pipe.** `out::prompt` prints
  `"{q} "`. `ask` prints `\n` only after a non-empty read, `ask_until_empty`
  always, and `ask_secret` on a non-tty is `Echo::NotTerminal` (no warning,
  no extra line). The stub matches each, and T1-T4 match.
- **Report order (§3.2, B4).** `Report::printed` gives the same order as
  `Report::write` at L945-L963 (seed prints, notes, `warning: `, stdout,
  trailer). `Outcome::stderr` then appends `mr: {message}`, as `main`
  L401-L413 does. `drop_usage_quiet` on code 2 is the same as `main`.
  `verify`'s `Ok(FAILURE)` (L967) is covered by `code()`.
- **Record points.** `run_numbered` L3792/L3862 is the one mint point for
  `run`, `run_upgrade`, root mode and chain runs. `list_descs(&descs, …)`
  L1947 is the only listing of the run's descriptors; L1969 is the heir
  file's. `descs` = `all_descs` less discovery under `--history` (L1805);
  `--next` windows change calls, not `descs`. `Desc::desc` carries its
  checksum (`mr_codec::export::h_form`). The change chain's label is empty
  (L3158). The address line is at L323. MintedCard's `strings` are the
  printed `card:` strings (L4492-L4498).
- **§2.4.** `network_given()` defaults to true, `min_lead_given()` to false,
  and `seat_check_usage` falls back to the index (L442, L452, L802), as
  stated.
- **§3.5 names.** `mr_codec::Network::Signet` and
  `mr_codec::seatcheck::parse -> Result<SeatCheckArg, &'static str>`
  exist. `ExportRequest` derives `Default`.
- **Entropy.** No RNG in the design. `getrandom` reaches `mr-codec` only
  through `ms-codec`'s `shares`/`hashlock::preimage_random`, which no
  `crates/*/src` code calls.
- **Field mirror.** Names and types are already compiled by
  `api-stub-check.sh` (exhaustive destructuring), so not re-checked. The
  findings below are about values the clap layer produces, which the
  compile check cannot see.

## Important

### I-1: request values are not normalised: `api::verify` refuses a matching upper-case `digest` or `set_id`

**Location.** §3.6 (and §8.2's last paragraph, the only place the
precondition is stated, and only for the tests). §6.2 keeps every clap value
parser in `mr-cli`.

**Failure.** `mr`'s value parsers normalise, not only validate:
`verify.rs:parse_id` (L138-L149, `--set-id` and `--digest`) returns
`s.to_ascii_lowercase()`; `common.rs:parse_kits_updated` (L472) lower-cases;
`create.rs:parse_hot_parent_fp` (L415) returns the lower-case form;
`parse_index` caps at 2,147,483,647. The moved code compares against
lower-case values: `verify.rs` L686-L713 `if *want != digest`.

So `api::verify` with `digest: Some("688C769B7ED82CEE")` (the restore
set's own digest, upper-cased) exits 1 with `the card digest is
688c769b7ed82cee, not 688C769B7ED82CEE: this is not that engraving`. With
the same typed value, `mr verify --digest 688C769B7ED82CEE` passes. The
same happens with `set_id` ("this card is not that set") and with
`address`'s `kits_updated`. That is a wrong verdict on the restore
journey's own check, telling a holder that a correct engraving is wrong.
It takes one condition (the GUI passes what the holder typed, in either
case, which `mr` accepts), so it stays Important under the likelihood
test.

The spec also does not say what the caller must do. The parsers are
private to `mr-cli` and stay there, so the GUI cannot call them, and §3.6
never states the precondition. A Sonnet GUI implementer has to guess.

**Fix text** (§3.6, new paragraph after the table):

> **What a field holds.** A request field holds what `mr`'s parser hands
> the verb, not raw text; the API does not re-run the parser. Before the
> call, `api::verify` lower-cases `set_id` and `digest` and `api::address`
> lower-cases `kits_updated` (`to_ascii_lowercase`, the value
> `verify.rs:parse_id` and `common.rs:parse_kits_updated` return), so a
> value in either case gives `mr`'s outcome. For every other field the
> caller passes a value its flag's parser accepts and returns unchanged:
> `seat_check` through `mr_codec::seatcheck::parse`; `hot_parent_fp` as
> `mr_codec::hotrecord::parse_parent_fp(s)?.to_string()`; `index` at most
> 2,147,483,647; card fields beginning `mr1`; and the combinations the
> twin's `requires`/`conflicts_with`/`required` rules admit. A request
> outside these has no defined outcome.

Add a test to §8.1, `api_verify_digest_upper_case` (PAR-2's request with
`digest: Some("688C769B7ED82CEE")`: code 0, stdout has
`card digest: matches`). The lower-casing is two lines in `api.rs` and
changes nothing `mr` prints, since `mr`'s values are already lower case.

### I-2: "an empty one means what it means today" is false for `key_owner` and `shape_flag_order`

**Location.** §3.6, the `#[arg(skip)]` paragraph.

**Failure.** Only `card_order` has a library meaning when empty
(`create/sibling.rs` L885-L893: "Not recorded (a library caller)"). The
other two do not:

- `key_owner` empty with `sibling_keys` set: `sibling.rs` L896-L901 zips
  `sibling_keys` with `key_owner`, so every `--sibling-keys` value is
  silently dropped. The siblings are then read keyless (`read_one`,
  `keys.is_empty()`). The run then either refuses with "pass the sibling's
  keys with `--sibling-keys`" (L1055), which the caller did, or goes on with
  the warning "the cross-card hot/cold check was not possible …"
  (create.rs L5162). That is a check skipped for keys that were given.
  `mr` never reaches this state: `record_order` always fills one owner per
  value. The same applies to `VerifyRequest::key_owner` (parentage,
  L165-L166).
- `shape_flag_order` empty: `create/chainrun.rs` L1094-L1111 refuses a
  carry-over successor's shape flags, and a room successor's `--template`,
  only through `shape_flag_order`. A `CreateRequest` with `supersedes` and
  `template` set but `shape_flag_order` empty skips that refusal, so the
  run goes on with flags `mr` always refuses. That is a card `mr` cannot
  mint. (Fold J fields, so the GUI does not reach it this round. The spec
  still states a meaning that is wrong.)

**Fix text** (replace the sentence "an empty one means what it means today
(…)"):

> `card_order` may be empty: every `--sibling`, then every
> `--bundle-card` (`create/sibling.rs` L885-L893). `key_owner` has exactly
> one entry per `sibling_keys` value, `Some(i)` its card's index in the
> card order (with `card_order` empty, the siblings are indices
> `0..sibling.len()` and the bundle cards follow); an empty `key_owner`
> with `sibling_keys` set has no defined outcome. `shape_flag_order` lists,
> in the order a command line would give them, the `CARRY_OVER_FLAGS` ids
> of every such field the request sets (`create.rs:shape_flag_order`); a
> request that sets one and leaves it empty has no defined outcome.

### I-3: T12's `compile_fail` doctest cannot fail as written

**Location.** §8.1 T12 (it guards §3.1's "no network-less call"; the
`tests` slice may report it too).

**Failure.** The text given, `mr_codec::api::create(&req, &mut io)`,
names `req` and `io` without defining them. The doctest fails to compile
with E0425 whatever `create`'s signature is, so it would still pass if
`network` became optional. It is a test that reports PASS without testing
anything. The guarantee itself holds today only through the stub text
being copied verbatim.

**Fix text:**

> T12, a `compile_fail` doc test in `api.rs`'s module doc, whose only error
> is the missing argument:
> ```text
> let req = mr_codec::api::CreateRequest::default();
> let mut io = mr_codec::api::ScriptedIo::new("");
> let _ = mr_codec::api::create(&req, &mut io);
> ```
> plus a plain doctest beside it (the same three lines with
> `mr_codec::api::Network::Signet` inserted as the second argument, marked
> `no_run`), which must compile, so that the `compile_fail` one can fail
> only on the arity.

## Minor

- M-1 §2.4: `min_lead_given()` stays false under the API, so an
  `api::address` request with `guards.min_lead` ≠ 30 that hits the
  deadline refusal prints "…(the default)…" for a lead the caller set
  (`mr_codec::current::within_scan_refusal`, via `address.rs` L230). No
  `mr` run gives that text. Fails closed. Conditions: (1) the GUI sets a
  non-default lead, (2) the member fails its deadline lead. Fix: state it
  in §2.4, or have the API treat `min_lead != 30` as given.
- M-2 §3.1/§2.5: what an internal-error panic does under the API is not
  decided. `mr` prints `mr: internal error (a bug) at …` through its panic
  hook; `api::*` unwinds into the caller. Fails closed. Conditions: (1) a
  bug in moved code, (2) a caller that does not join its worker thread's
  panic. Fix: one sentence in `api.rs`'s module doc saying a panic is an
  internal error and the caller's thread join sees it.
- M-3 §3.5: the example calls `api::export` on the calling thread, which
  §2.5 says not to do (`STACK_BYTES` is 64 MiB; the main thread has 8 MiB on
  Linux and 1 MiB on Windows). A GUI copying it can overflow its stack.
  Fails closed (abort). Conditions: (1) the example copied verbatim, (2) a
  deep run or Windows. Fix: wrap it in
  `std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES)`.

## Nits

- N-1 §3.6: "no other twin field has a clap `default_value`" is true, but
  `ExportArgs::try_seatings` has `default_missing_value = "4"` (export.rs
  L78): a bare `--try-seatings` is `Some(4)`. Say so.
- N-2 §5.4 B1-3: `verify/parentage.rs` L161's `CreateArgs::default()` has
  `min_lead` 0 (derived `Default`); `CreateRequest::default()` has 30. This
  is harmless, since nothing on the parentage path reads `min_lead`
  (grepped), but it is a value change the "rename" does not mention.

## Design concerns (ungraded)

- Restore's address check needs an (epoch, slot) to ask for. Choosing it is
  `mr current`'s job, which is out of scope, so the GUI must parse the
  deadline refusal's text or default to (0, 0).
- Validation that lives only in the clap layer (value parsers and
  cross-flag rules) is not in the library. A later round may want the
  parsers moved into `app` so a library caller gets `mr`'s exit-2 refusals.
