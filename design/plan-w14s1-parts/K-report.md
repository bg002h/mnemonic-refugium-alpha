# W-14 stage 1 plan, section K: report

Section K: the per-root texts of `create` (AT26b, G31, the later-card line,
AT28, the successor's rehearsal line, AT21, the J2 pages). Branch
`sec/w14s1-k` on `af5fc21b`. Commits: `sec K: tests`, `sec K: TRACE and
lint lists`, `sec K: report`.

Shared helpers (section K block of `crates/mr-cli/tests/w14s1_cli.rs`, all
`pub(crate)`, prefix `k_`; `fj2_t21.rs` uses them): `k_later_card_line`,
`K_LATER_CARD_HEAD`, `k_g31`, `K_G31_NONE`, `k_at26b`, `k_root_command`,
`k_at28_tail`, `k_at28`, `k_rehearsal`, `K_REHEARSAL_HEAD` (expected texts,
literals of the spec); `k_note`, `k_no_note`, `k_flags`,
`k_child_commands`, `k_line_los_command` (take commands and flags out of
printed text); `k_without_grown`, `k_with_flags`, `k_ra_addendum_args`,
`k_r3a_addendum_args` (fixtures).

## (a) Rows

Mutations: each applied alone, the row run alone, FAIL seen, reverted with
`git checkout -- <file>` (script run once; every listed row FAILed, none
failed to build).

| row | file | new/rewritten/deleted | mutation killed | runs lint |
|---|---|---|---|---|
| w14s1_at26b_values | w14s1_cli.rs | new | `crates/mr-codec/src/chain_text.rs:2009: root-made seats {s}; -> root-made seats {s}:` | runs nothing printed (P, allowlisted) |
| w14s1_g31_printed_back | w14s1_cli.rs | new | `crates/mr-codec/src/chain_text.rs:2022: if n == 1 -> if n <= 2` | runs nothing printed (P, allowlisted) |
| w14s1_later_card_line_root_run | w14s1_cli.rs | new | `crates/mr-codec/src/kits.rs:3278: out.push(error::later_card_line(&roots)); -> // out.push(error::later_card_line(&roots));` | runs (owed line dropped) |
| w14s1_later_card_line_later_card | w14s1_cli.rs | new | `crates/mr-codec/src/kits.rs:3137: if r.role == Role::Creator && !card.later_card_roots.is_empty() -> if !card.later_card_roots.is_empty()` | runs nothing printed (P, allowlisted) |
| w14s1_at28_per_root | w14s1_cli.rs | new | `crates/mr-codec/src/chain_text.rs:2061: .join("; ") -> .join(", ")` | runs |
| w14s1_at28_root_off_card_not_named | w14s1_cli.rs | new | `crates/mr-codec/src/app/create/chainrun.rs:2333: .filter(\|(_, l)\| !l.is_empty()) -> .filter(\|(_, _l)\| true)` | runs |
| w14s1_successor_rehearsal_line_per_root | w14s1_cli.rs | new | `crates/mr-codec/src/chain_text.rs:2088: root_commands(roots, network, "MR1_CARD") -> root_commands(roots, network, "MR1_CARD ")` | runs |
| w14s1_at21_per_value | w14s1_cli.rs | new | `crates/mr-codec/src/chain_text.rs:1487: v.push(rl.flags()); -> v.push(rl.values().join(","));` | runs |
| w14s1_page_adding_a_person_step_3 | w14s1_cli.rs | new | `crates/mr-codec/src/fold_j_pages.in:90: (`--root-letters …` and `--grown none`) -> (`--root-letters …`)` | runs |
| w14s1_page_replacing_a_seat_flags | w14s1_cli.rs | new | `crates/mr-codec/src/fold_j_pages.in:135: (`--root-letters …` and `--grown none`) -> (`--root-letters …`)` | runs |
| fj2_child_at27_addendum | fj2_t21.rs | rewritten | `crates/mr-codec/src/app/create/chainrun.rs:2328: kept_root_letters(&letters, &card.seat_letters) -> letters.clone()` | runs |
| fj2_kit_later_card_line_and_at31 | fj2_t21.rs | rewritten | `crates/mr-codec/src/error.rs:846: as printed: `{} --grown none` -> as printed: `{}`` (also kits.rs:3278 above) | runs (newly listed "printed") |
| fj2_t21_at28_addendum | fj2_t21.rs | rewritten | `crates/mr-codec/src/chain_text.rs:2077: take out each root plate below in turn -> take out each root plate in turn` | runs (allowlist line dropped) |
| fj2_t21_at28_addendum_runs | fj2_t21.rs | rewritten | `crates/mr-codec/src/chain_text.rs:2056: `mr child --check --network {network} --letters -> `mr child --network {network} --check --letters` | runs |
| fj2_t21_at28_privacy_only | fj2_t21.rs | rewritten | `crates/mr-codec/src/chain_text.rs:2088: (as successor_rehearsal_line_per_root)` | runs |
| fj2_t21_at28_successor_runs | fj2_t21.rs | rewritten | `crates/mr-codec/src/app/create/chainrun.rs:2328: (as fj2_child_at27_addendum)` | runs |
| fj2_t21_rehearsal_line_successor | fj2_t21.rs | rewritten | `crates/mr-codec/src/chain_text.rs:2087: each root plate named here in turn -> each root plate in turn` | runs |
| fj2_t21_two_roots | fj2_t21.rs | rewritten | `crates/mr-codec/src/chain_text.rs:2061: (as at28_per_root)` | runs |
| fj2_t21_unused_root_plate | fj2_t21.rs | rewritten | `crates/mr-codec/src/app/create/chainrun.rs:2333: (as at28_root_off_card_not_named)` | runs |
| fj2_proc_later_cards_text | fj2_pages.rs | rewritten | `crates/mr-codec/src/root_procedures.in:633: give `create` on each the flags of the line -> … of the lines` | runs (allowlist line dropped) |

`fj2_t21_at28_addendum_runs`: it passed on the final code, and would have
passed on the base's text too (it ran whatever command AT28 printed), so
it is rewritten: it now pins the command, `--letters B,D` included, before
running it.

No row was deleted. No row added (rule 7): the inputs, orders and
disagreeing legs found went into the rows as extra legs (AT26b on RA and
RS: none; AT26b's empty `<seats>` "none" through the codec; G31 on a
successor without a root (J1's S) and with one (RS), none on a first card;
the later-card line in no heir's or co-signer's kit; AT28's and the
rehearsal line's root 2 run). One order not covered: G31 "before any
prompt" (stdout against the prompt on stderr: not measurable by line
order); left.

## (b) STOPs

None. Every text the program prints matched the spec's text.

## (c) TRACE row-text changes

- `fj2_t21_at28_addendum`: Line L22832, Quote "take out each root plate
  below in turn and run its command, typing that plate at its prompt"
  (stranded); Rule: AT28's stage-1 text naming root 1 with `--letters
  B,D`, and a run of its command with FX1.
- `fj2_t21_at28_addendum_runs`: Rule: the command is pinned with
  `--letters B,D` (see above).
- `fj2_t21_at28_successor_runs`: Rule: RS names root 1 with `--letters B`;
  the run prints no "replaced on this card" (AT27 cannot print in it,
  §5e); RRm `--letters B,D`.
- `fj2_t21_at28_privacy_only`: Rule: AT28 and the rehearsal line name root
  1 with `--letters B,D`.
- `fj2_child_at27_addendum`: Rule: RSA's AT28 command carries `--letters
  B`, prints no "replaced"; the addendum clause (AT27 "letter D: replaced
  on this card") is now checked on that command without `--letters B` and
  on the bare check.
- `fj2_t21_rehearsal_line_successor`: Line L22881, Quote "rehearse
  yearly, on the offline computer, each root plate named here in turn, its
  ms1 string at the prompt" (stranded); Rule: the stage-1 line in full.
- `fj2_t21_two_roots`: Line L22834, Quote "<root commands> one per named
  root, ascending <n>, joined by" (stranded); Rule: RJS's command with
  RJ's per-root values (with the bare union RJS's AT28 now names root 1
  with E and F, which exits 2 with FX3: the documented limit, pinned by
  `w14s1_at28_root_off_card_not_named`); two root commands, each run with
  its plate; the rehearsal line with both.
- `fj2_t21_unused_root_plate`: Line L22844, Quote "with its plate would
  check no seat and exit 1 (AT27), so AT28 never names a run that fails as
  printed" (stranded); Rule: RJS2 bare and per-root, root 1 alone; the
  "why" leg is root 2's command (`--letters E,F`) with FX4: exit 1.
- `fj2_kit_later_card_line_and_at31`: Line L27208, Quote "give `create` on
  every later card of this set these flags, as printed" (stranded); Rule:
  the stage-1 line, then AT31; a run of the line's `mr lost-or-stolen`.
- `fj2_proc_later_cards_text`: Line L20139, Quote "give `create` on each
  the flags of the line "later cards …" in the kit notes of this set's
  newest card, as printed" (not stranded; changed because the row now pins
  the reworded paragraph); Rule: the paragraph word for word, no "with your
  root letters on each"; runs its two `mr procedure` commands.
- New rows, Rule cells extended (the runs the plan writes, FOLLOWUPS
  `w14s1-runs-owed`): `w14s1_at26b_values` (14, plus the RA/RS and codec
  legs), `w14s1_g31_printed_back` (15, plus the RS, S and RN legs),
  `w14s1_later_card_line_root_run` (its `mr lost-or-stolen` taken from the
  line), `w14s1_later_card_line_later_card` (17: RSA's command with RS's
  flags; an addendum of RN with `--card <RA>`, co-signer Jo at @3, seed J;
  an addendum of R3 with `--card <R3A>`, co-signer Jo at @8, seed J),
  `w14s1_page_adding_a_person_step_3` (28), `w14s1_page_replacing_a_seat_flags`
  (29: the page's `mr create --supersedes` stem, then RS's other flags and
  RN's flags), `w14s1_at21_per_value` (the fill names R3A's `--grown
  none`).

Quote allowlist: the five entries of the stranded rows dropped.

## (d) Added rows

None.

## (e) Deferred minors

- r1 **M7** (D12 and AT28's "never"): stays Minor. The bare union on a
  two-root set makes AT28 name root 1 with root 2's letters, and the run
  exits 2 ("this root's mask does not list E"): it fails closed, no card
  or binding is wrong, and it needs the holder to drop the per-root values
  the later-card line prints; G31's "this set has 1 root" is the catch.
  Built here as a pin: `w14s1_at28_root_off_card_not_named` (second leg).
  The spec's "never" sentence stays a spec text item.
- r1 **M4** (run what you print, names `w14s1_later_card_line_later_card`):
  built here: three later-card runs (see (c)); judged (P) by the lint.
- r1 **M8** (every pointer names only the newest card's line; my pages and
  texts carry it): stays Minor; text only, unchanged by this build.
- r4 S1 **M4** (`at26b`'s signature): built with `w14s1_at26b_values`'s
  codec leg, `at26b(&RootLetters, &[u8])`, letters 1 … 15.
- r4 S3 **N3** (§5e lists only AT28, the rehearsal line, G31 and the
  later-card line as reading each root's own value): stays Nit. AT26b and
  AT21 option (1) print the values per value by their own rules, and the
  build does so (pinned by `w14s1_at26b_values` and `w14s1_at21_per_value`),
  so the list's omission changes no output.
- r4 S3 **N5** (AT31 also opens "later cards"): stays Nit. AT31 holds no
  flags, so a holder copying from it gets nothing runnable; the tests find
  the line by "later cards are addenda or successors" and take exactly one
  `--root-letters` span (`k_flags`), and `fj2_kit_later_card_line_and_at31`
  pins AT31 right after the line.
- final-review **M3** (stage-3/5 clauses): resolved in the spec; none of
  my texts carries one (no `<n>:none`, grown-from or `--no-plate` clause),
  pinned by the exact texts of the later-card line, AT26b, AT28 and the
  rehearsal line.

## (f) Allowlisted "runs nothing printed" rows

- `fj2_proc_later_cards_text`: dropped (runs its two `mr procedure`
  commands).
- `fj2_t21_at28_addendum`: dropped (runs AT28's command).
- (P) rows given the line in place of their owed line:
  `w14s1_at26b_values`, `w14s1_g31_printed_back`,
  `w14s1_later_card_line_later_card`. `w14s1_later_card_line_root_run`
  (P in FOLLOWUPS) is judged a run, so it gets no line; `w14s1_page_replacing_a_seat_flags`
  (P) likewise. Every other owed line of section K is dropped.
- `scripts/trace-runs-rows.txt`: `["fj2_kit_later_card_line_and_at31",
  "printed"]` added: its re-quote holds "as printed", so the advisory
  check flagged it; its test now runs the line's `mr lost-or-stolen`, so it
  is judged a run and needs no allowlist line.

## Notes for the lead

- `fj2_t21::fj2_t21_hot_seat_only_kept` (not in my list) asserts no line
  begins fold J's old rehearsal head ("… `mr child --check --network
  testnet MR1_CARD`, typing in turn"), which stage 1 can no longer print:
  that leg is vacuous now. Its stage-1 head is `K_REHEARSAL_HEAD`.
- `fj2_common`'s `at28_text`, `rehearsal_text`, `REHEARSAL_HEAD` and
  `new_later_card_line` still hold fold J's texts; my rows no longer use
  them (`fj2_at21_option1_runs`, another section's, still pins the old
  AT28).
- Workspace clippy fails at the base `af5fc21b` in mr-codec's
  `codec_tests` (`tests/fi2_root.rs`, 37 errors: `bip85::chain` gone, the
  walk 2b rows of another section); `-p mr-cli` is clean.

## (g) Commands and results

- `cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(<the 20 rows>)$/)'
  --no-fail-fast`: `20 tests run: 20 passed, 3063 skipped`.
- `cargo nextest run --locked -p mr-cli -E 'test(/fj2_t21|fj2_pages/)'`:
  `23 tests run: 23 passed, 3060 skipped`.
- Before the rewrite, the same files at `af5fc21b`: `21 tests run: 12
  passed, 9 failed` (the eight rewritten `fj2_t21.rs` rows other than
  `fj2_t21_at28_addendum_runs`, and `fj2_proc_later_cards_text`).
- `python3 scripts/trace-runs-check.py`: `763 printed-command rows (listed
  "printed"): 138 run a printed command, 602 run nothing printed, 23 name a
  test not found; 625 misses: 0 new, 625 allowlisted; 0 stale allowlist
  entries; 24 rows listed "not printed"; 0 stale rows entries; …, 0 not
  listed; 0 unparsed`.
- `python3 scripts/trace-quote-check.py`: `4215 rows with a Quote column:
  3594 quote spec text, 621 cite none; 206 rows with a quote the spec does
  not hold (209 pieces: 0 new, 209 allowlisted); 0 stale allowlist
  entries; 0 unparsed`. `python3 scripts/test_trace_quote_check.py`: `OK`.
- `cargo fmt --check`: clean.
- `cargo clippy --locked -p mr-cli --all-targets -- -D warnings`: exit 0
  (workspace: see Notes).
- Mutations: 16 one-line mutations, 21 row runs, every one FAIL.
