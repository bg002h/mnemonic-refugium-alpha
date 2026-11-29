# Whole-diff review r2: JF items 12, 15, 16 (r1 fold) and the capital placeholders

Reviewer: independent adversarial reviewer (Opus 5.5). Branch
`claude/project-thread-o0042a` at `ba3c44e`. Diff under review: RED
`5edcdd4`, GREEN `cac902f`, docs `ba3c44e`, and toolkit `a49f9fa`
(`45-mr.md`). Inputs: r1 report `whole-diff-mr-JF-items-12-15-16-r1.md`
(RED 0C/1I/3M/5N), E51 "items 12, 15, 16: review r1" and "printed
placeholders in capitals". Normative: `design/SPEC_refugium_mr1.md`.

## Full suite

`cargo test --locked --workspace --no-fail-fast`, run once at `ba3c44e`
with `CARGO_INCREMENTAL=0` and captured to
`scratchpad/full-b5r2.log`. It exited 0 across 102 test-result lines:

**1817 passed, 0 failed, 30 ignored.**

This closes the gap in the TRACE gate note, where the full suite was not
rerun after the last test-side fixes.

## Method

- I read the whole source and test diff (`b163763..ba3c44e`), the E51 and
  TRACE additions, the toolkit diff, and the spec lines cited (§5c
  L5614-5641, §6 L8110-8131, §7 L9610, L9636, L9826, L9973, L9997,
  L10003-10004, §7a L10987-10990, L11186-11188).
- I probed the built `target/debug/mr` with a scratch test crate outside
  the repo. It includes the repo's `tests/*_common` helpers by `#[path]`
  and nothing in the repo was edited.
- `member --for-spend` probes:
  - owner+heir: each seed;
  - 2-of-3+heir: @0, @1, @2, @3, @0+@3, @1+@2;
  - 3-of-5+2 heirs: @0 to @6 each, @5+@6, @0+@5, @0+@1;
  - `tr` with a `multi_a` 2-of-3 and an heir leaf;
  - an `older(52560)` heir;
  - a `thresh(2,…)` 2-of-3 heir set;
  - `--min-lead` 0, 10, 15, 16 and 30, against both a far deadline and a
    deadline 1,000 blocks after the tip;
  - plates alone.
- `upgrade` probes:
  - a permuted witness with a shared path and no md1 fingerprints, with
    the md1 keying no seat, seat @0, or seat @1;
  - following the printed rebinding advice;
  - a 3-seat 1↔2 swap;
  - 7 seats at the rule's seating on the change chain.
- I collected every printed backquoted `mr …` command, every `stem: mr …`
  and every `mr export …` line from `create` (2-of-3 multi), `verify`
  (seeds alone), `export --try-seatings`/`--history` and `upgrade`
  (keyed and unkeyed sweep), plus the `m12_golden` try-seatings snapshot.
  Each was parse-checked with `bash -n -c` and `dash -n -c`. **zsh and
  fish are not installed on this host**, so neither was run. A capitals
  placeholder is a plain word in both, so only the angle-bracket cases
  below would differ.

## Verdict: GREEN (0 Critical, 0 Important, 2 Minor, 5 Nit)

## r1 findings: status

- **r1-I-1 (fixed).**
  - `member.rs:352-357` prints `MIGRATE_ON_SPEND` on every non-compromised
    run, then `HEIR_SWEEP` when `heir_run` holds.
  - Every co-signer probed gets the advice and no heir line:
    - 2-of-3+heir: @0, @1, @2, @1+@2;
    - 3-of-5+2 heirs: @0, @1, @2, @3, @4, @0+@1;
    - `tr` `multi_a`: @1.
  - The owner gets no heir line. That covers owner+heir @0 and the `tr`
    internal-key holder.
  - Every heir gets both lines:
    - owner+heir @1;
    - the 2-of-3's @3;
    - 3-of-5+2 heirs: @5, @6 and @5+@6;
    - the `tr` heir @4;
    - the `older()` heir;
    - one heir of a `thresh(2,…)` heir set.
  - A run that holds both a co-signer seed and an heir seed (@0+@3,
    @0+@5) gets no heir line, which is right: it is a co-signer run.
  - Plates alone get no heir line.
  - The rule is sound:
    - it is read at slot 0 of the first receivable epoch;
    - "open today" uses `within_threshold` (`paths.rs:701`, ≤ 2016 ×
      `Rate::Slow` = 660 s);
    - a relative lock is counted from a deposit at the tip;
    - a mixed path is put on the time axis with blocks converted at
      660 s.

    This is §5c L5630-5636's own conversion ("the single rate 660 s per
    block … for the path and the threshold alike"). The rule is
    documented in `handout.rs:434-448`, in E51 r1-I-1 and in the manual.
    The one caveat is r2-N-1.
- **r1-M-1 (fixed).** `share_text` and `alternatives_text` print the
  following on 2-of-3+heir, 3-of-5+2 heirs and `tr`:
  - "give 1 of the 2 …; the rest: @0 or @2";
  - "any 2 of @1, @2, @3, @4";
  - "give 2 of the 3 …; the rest: @2 or @3 or @4";
  - "nothing you gave signs it: it needs any 3 of @0, @1, @2, @3, @4";
  - "…; the rest: @6" for one heir of the 2-of-2.

  The C(|union|, d) test that prints "any d of" is exact: distinct
  d-subsets of the union whose count equals C(|union|, d) are all of
  them.
- **r1-M-2 (fixed, one hole: r2-M-2).**
  - `rebindable` gates the binding remedy.
  - `m13b_upgrade_seating.rs` is byte-identical to its pre-item-16 state
    (`git diff bb375b2^ ba3c44e` is empty), so the m13b row is restored.
  - `jf16_upgrade_genuine_seating_new_account` covers per-seat paths, and
    a shared path with md1 fingerprints, each with a descriptor witness
    and a funded witness.
- **r1-M-3 (fixed).**
  - `witnessed` reads "not searched (more than 6 seats)".
  - Both remedies say only what was searched.
  - At 6 seats or fewer, the address text names the given index and
    chain.

  The "check `@i=` bindings" part is not gated the way r1-M-2's fix is.
  See r2-N-2.
- **r1-N-1 (owner choice recorded)** in E51, and FOLLOWUPS names it.
- **r1-N-2 (fixed):** `jf16_upgrade_witness_md1_other_template`.
- **r1-N-3 (fixed):** labelled an erratum (E51 item 15, L5191-5193).
- **r1-N-4 (fixed):** `sibling.rs:950` says "but not every seat's xpub".
  Row `jf16_upgrade_partly_keyed_copy_named`.
- **r1-N-5 (fixed):** `funded_elsewhere` runs only in the `(None,
  Funded)` arm, and its scan skips `(!change, index)`, which it checks
  just before.

## Minor

### r2-M-1: `upgrade`'s sweep still prints `--keys <mk1…>` in two pasteable commands, and that text does not parse in bash or dash

`crates/mr-cli/src/create/uprun.rs:512`;
`crates/mr-cli/tests/m13b_fold_r2.rs:370,376`;
`crates/mr-cli/tests/jf_items.rs:2711`; toolkit
`docs/manual/src/40-cli-reference/45-mr.md:649,906`.

On a minted card with an unkeyed seat, `upgrade` (and `create`'s
upgrade path) prints these steps:

> (2) \`mr address MR1… --network testnet --epoch E --slot 0 --index I
> --height 1000000 --time 1900000000 --keys <mk1…>\`
>
> (3) \`mr member MR1… … --for-spend --as descriptor … --keys <mk1…>\`

Probe: `Up::new(OH@900000).run()`. Both commands fail `bash -n -c` and
`dash -n -c` with exit 2, a syntax error at the bare `>`. They are the
only two printed commands of the 49 distinct forms collected that fail.

The placeholder change missed them for two reasons:
- `angled_commands` runs only on `create`, `verify` and `export`, never
  on `upgrade`;
- `m13b_fold_r2_sweep_keys_for_unkeyed_only` still pins `<mk1…>`.

E51's list of departures does not name the source, spec §6 L8128 ("and
`--keys <mk1…>` only on a minted card with a seat its Pubkeys TLV does
not key"). The manual now claims "Every placeholder is in capitals …
never `<…>`" (L649), but L906 still documents "the keys `<mk1…>`".

**Failure scenario.** The owner of an upgraded card with a past (0, 0)
deadline pastes step (3) without filling in the keys. bash refuses the
whole line. If only `>` is removed, `<mk1…` reads a file named `mk1…`.
The steps are labelled "the sweep (§7a)", and the spend under a deadline
is the most time-critical paste the tool prints.

**Fix.**
- In `uprun.rs:512`, print ` --keys MK1_PLATES` (or `KEYS`).
- Update `m13b_fold_r2_sweep_keys_for_unkeyed_only` to the new form.
- Add `upgrade`'s unkeyed sweep output to
  `jf9_printed_commands_capital_placeholders`.
- List §6 L8128 among E51's departures, and fix manual L906.

### r2-M-2: `rebindable` ignores md1-keyed seats, so the binding remedy is offered where `upgrade` refuses the rebinding

`crates/mr-codec/src/upgrade.rs:701-707` (`rebindable`), `:662`.

`rebindable` compares only origin paths and declared fingerprints. A
seat that the md1's Pubkeys TLV keys cannot be rebound at all:
`uprun::seat_keys` fails with "`@0`: the md1 card carries this seat's
xpub, and … is another key: `upgrade` keeps the md1's keys".

The probe used a shared path, no md1 fingerprints, the md1 keying @0
(`keyed = [0]`, `keys_for_keyed = [0]`), and a funded witness under the
swapped seating. It printed "the witness fits these keys bound
otherwise: if `--keys`' `@i=` bindings are mistyped, bind each key as
the witnessed seating does; …". Following that advice
(`@0=record 2 @1=record 1`) exits 1 with the "keeps the md1's keys"
refusal. The same holds with the md1 keying @1.

**Failure scenario.** An owner upgrading a partly keyed md1 whose wallet
was genuinely funded under the other seating takes a detour of two
refusals before reaching the real fix (a new md1 card or a new account).
This is the same class of failure as r1-M-2.

**Fix.** In `rebindable`, also require that no moved seat (`i != perm[i]`)
is keyed by the md1 (`md1.keyed_xpub(i).is_none()` for both `i` and
`perm[i]`). The hot seat, if it can be moved, needs the same check. Add
a row: shared path, no md1 fingerprints, `keyed = [0]`, swapped witness,
expecting `NEW_ACCOUNT` and no "bound otherwise".

## Nits

- **r2-N-1** (`handout.rs:449-479`, `member.rs:354`). The heir line
  depends on `--min-lead`. The probe used owner+heir with `after(1001000)`
  (1,000 blocks after the tip) and gave the heir seed @1:
  - `--min-lead 30`: the heir line is printed (first receivable epoch 1);
  - `--min-lead 0`: no heir line, because epoch 0 is receivable and its
    heir path opens within 2016 blocks, so `now` is true.

  Same seeds, same member; only the lead flag differs. This is rare, since
  it needs a deadline less than about 15.4 days past the lead, but it is
  silent. E51 says "for the tip and `--min-lead`" without the
  consequence. Either evaluate `heir_run` at a lead of at least the
  short-delay threshold, or state the dependence in E51 and the manual.
- **r2-N-2** (`upgrade.rs:671-680`; row
  `jf16_upgrade_unsearched_seatings_said`). Past 6 seats, both remedies
  say "check `--keys`' `@i=` bindings" unconditionally. The row's own
  shape, `Up::new(THREE_OF_FIVE_HEIRS)` with per-seat BIP 48 paths and
  md1 fingerprints, is one where a swapped binding is refused before the
  witness is read. That is r1-M-2's reasoning: the hint cannot be the
  cause there. Gate the hint the way r1-M-2's fix gates the binding
  remedy: print it only when some pair of seats is interchangeable (same
  path, same or no declared fingerprint, neither md1-keyed). This also
  answers r2-M-2.
- **r2-N-3** (placeholder consistency).
  - Two index spaces share one name:
    - `export` stems name a seed `SEED_1`, its position (`export.rs`
      `stem`);
    - the kits' line names it `SEED_B`, its letter (`kits.rs:997`).
  - `seating.rs:2540` still prints `` `mr verify … --seeds … --keys …` ``
    with `…` placeholders.
  - Flag fragments in remedies keep `<…>`. Each is a fragment to paste
    into a command, not a synopsis:
    - `--seed-language 1=<lang>` (`error.rs:98,111,126`);
    - `--funded-address <addr> --index I` (`plates.rs:230`,
      `error.rs:2518`);
    - `--keys @1=<key>` (`create.rs:958`, `uprun.rs:150`);
    - `--round @j=<r>` (`sibling.rs:962`);
    - `--accept-12-word <n>`.

  E51's "syntax descriptions … keep `<…>`" should name this class
  explicitly, or convert it to capitals.
- **r2-N-4** (`export.rs` `stem`, snapshot
  `m12_golden__export_try_seatings.snap:14`). The `stem: mr member
  MR1_CARD --for-spend …` lines name no `--network`, although the run is
  on testnet (tpubs). E51 items 9, 10, 11 r1-M-1 says every `mr` command
  that the read verbs print for a card names the run's network.
  Completed and run as printed, the stem reads the card on main. Item 10
  turns that into a coin-type warning, not a refusal. This predates the
  diff, but the placeholder change rewrote this line without adding the
  flag.
- **r2-N-5** (E51 item 16 "Reading", `SPEC_ERRATA_mr_v0_1.md:5239-5253`).
  The bullets still quote the superseded texts:
  - "no seating of the given keys derives this address at indexes 0 to
    999 of either chain";
  - "but no xpubs".

  They carry no "superseded by r1-M-3 / r1-N-4" marker, while item 15's
  reading is marked "Withdrawn by review r1-I-1". A reader of item 16
  alone gets the old texts.

## Checked and sound

- **No regression.**
  - Snapshot and vector diffs from `b163763` to `ba3c44e` are only the
    `<…>` → capitals rewrites of the lines E51 lists. They were tallied
    by unique line: letter lines, checklist verify lines, kits lines and
    the export next line.
  - The heir run's line order is unchanged: the Core recipe, then the
    advice, then the heir line. "as step (3) above" points at the
    recipe's step (3), the `subtractFeeFromOutputs` no-change build.
  - Old rows were not weakened:
    - `jf15_member_forspend_migrate_every_run` asserts the advice
      positively on the heir's run;
    - `jf16_upgrade_swapped_bindings_remedy` moved to the shape where the
      remedy is right;
    - the genuine case is pinned by its own row.
- **Placeholders.** The 47 other distinct printed command forms parse
  cleanly in bash and dash:
  - the checklist's four verify lines;
  - `EVERY_SEED_BUT_L`, `SEED_A,SEED_B`, `THEIR_SEED`, `MS1_PLATE`;
  - `verify`'s `--keys RECORDS_OR_PLATES`;
  - `mr export SAME_ARGUMENTS --next 1` and `--history --next 1`;
  - the `--digest` lines;
  - `mr current MR1_CARD … HEIGHT TIME LEAD`;
  - the keyed sweep.

  `placeholder()` maps every non-alphanumeric to `_`, so a stem's
  `@i=PLATE_1` carries no shell metacharacter.
- **Synopses keep `<…>`.** `mr export <mr1>` in module docs, clap
  `value_name`s, target grammars, and the manual's `--next <k + 1>` are
  not paste targets.
- **E51.** Every cited spec line was checked: L8226, L9610, L9636,
  L9826, L9973, L10003-10004, L10987-10990 and L11186-11188. The TRACE
  rows' quotes match the spec text.
- **Allowlist and CRLF.** The new lines carry only seat numbers, dates
  and fixed text, with no secret material. `after_migrate` and
  `angled_commands` normalise `\r\n`.
- **Not vacuous.** `jf15_member_forspend_cosigner_no_heir_line` asserts
  the advice positively, and lacks both the heir line and "to a wallet of
  your own". `angled_commands` would catch the r2-M-1 lines if `upgrade`
  were in its scope; I checked this on the probe output.
