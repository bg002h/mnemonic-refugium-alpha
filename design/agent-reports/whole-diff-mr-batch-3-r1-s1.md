r1-s1: 0C/0I/3M/3N

# Whole-diff review r1, slice S1: mr-batch-3 build (steps 1 to 4)

Reviewer: Opus, slice S1 of brief `coordinator/briefs/batch-3-whole-diff-r1.md`
(`d8387330`). Head `1450a152` (build/batch-3), plan `d5b8920b`, spec `532a6354`.
Scope: item (3a) (AT5, the Critical), item (4) (AT4), item (1) (ties), item (5)
(`upgrade`), golden `387f6bfe`, RED construction, the owner's stored-check rule.

**Verdict: no Critical, no Important.** The code prints §13's texts byte for
byte, the golden is the spec's, every passphrase route the build adds or
changes checks against a stored value or stops, and every changed text's
printed commands run as printed on concrete fixtures. Three Minors are test
coverage gaps (the code is right in each); three Nits.

How measured: probes and mutants in my own worktree
(`/scratch/cache/b3-wd/s1-mut` at `1450a152`, own target, both removed after);
logs kept at `/scratch/cache/b3-wd/s1-*.log`. Fixtures are TRACE's (CO, COA,
COn, COnA, RB, RB′, F2r0, XP0, L, HNQ1, U5*), built by the repo's helpers.

## Machine checks I ran (not re-derived from the gate)

- **AT4 and AT5 clauses against the spec.** Extracted §5d AT4's passphrase
  clause ("a seed with a passphrase cannot be given here" … "`mr member` run,")
  and AT5's clause ("; the seats whose master fingerprint this card declares
  are" … "until `mr` takes passphrases") from the spec, whitespace-normalized,
  placeholders mapped, and compared with `chain_text::at4`/`at5`'s format
  strings: **both equal**. The tests' `S2_AT4`, `AT4_CLAUSE` and `AT5_CLAUSE`
  are literals, not library calls, so the text rows are not circular.
- **Golden `387f6bfe`.** The four (old → new) pairs parsed out of spec §13
  match the commit's before/after exactly; the commit changes only `run/a`,
  `run/ah`, `run/s`, `run/s0`; `kits.json` at `1450a152` equals the golden
  commit (no later step moved it).
- **Real `mk`.** COnA's printed `mk encode --xpub tpubDCnNZ… --privacy-preserving
  --origin-path "m/270028'/1'/0'" --policy-id-stub a235ee75` run with
  `~/.cargo/bin/mk` 0.13.0: exit 0, its plate equals `fj1_common::plate_of`'s,
  and that plate in AT5's command: exit 0, "policy (for registration on a
  signer holding seat @2):".

## Create-input table (printed commands of steps 1 to 4)

No step adds a new command form: items (3a) and (4) add clauses to AT5/AT4
lines whose commands are unchanged, item (1) prints nothing new, item (5)'s
remedy names no command (it points at `mr --help`, whose "If a seat's key is in
doubt" section exists, line 27 of `mr --help` at `1450a152`).

| Printed command | Where | Run, fixture | Result |
|---|---|---|---|
| AT5 `mr member … --for-spend --as policy --height H --time T --seeds … --keys … --card <CO>` | COnA @2 | row `b3_at5_unchecked_runs`, and me | exit 1 then 0 |
| same | COA @2, @0 (FP seats) | me (probe1/2) | RB: exit 1, mint, exit 0 registration; RB′: see M-3 |
| same, hot shape | HNQ1 shape 1, @0 and @1, KIT_SEEDS D, `@0=RB`, `@2=HR` | me (probe8) | two refusals, two mints, exit 0 "policy (for registration on a signer holding one of seats @0, @1, @2; your seed: @1):" |
| AT4 clause's `mr verify <card> --network testnet --card <COn>` | COnA | row `b3_at4_kept_record_runs` | exit 0 |
| AT4 `mr address …` | COnA, COA | rows `b3_at4_kept_record_runs`, `b3_extra_plate_later_card_runs` | exit 1 (mint), exit 0 |
| `mk encode …` from the record refusal | COnA | rows in process; me with real mk | exit 0, same plate |

## Case tables

**Item (3a), AT5** (spec §5d AT5, §13 item (3a)).

| Case | Output (measured) | Spec |
|---|---|---|
| COnA (no fingerprints) | both lines "… are none; …", clause once after "give the plate it prints in the record's place" | AT5 clause, <FP_SEATS> "none" |
| COA (fps @0, @2) | "… are @0 and @2; …" | as AT4 fills it |
| HNQ1 hot shape | clause after "exports at the hot seat's path", AT4 too | "printed whole on every AT5 line" |
| fold J1 A, SA, S | `fj1_add_at5_text`/`fj1_succ_at4_at5` pass with `&[0, 3]`, `&[0,1,2,3]`, `&[0,1,2]` (CLI list = library list) | Tests that change |
| COnA record route, kept RB | exit 1 `mk encode … --privacy-preserving …`; plate: exit 0 for registration, "seat 0: plate 1 carries no master fingerprint: …" | "take that record only from the device record this kit keeps" |
| COnA, new export RB′ | exit 0, policy with RB′'s key (the Critical's reproduction, pinned) | why "never from a new export" |
| COA, new export RB′ at FP seat @0 | exit 1 `mk encode … --origin-fingerprint de385011 …`; plate: exit 0, "policy (for display only: never register it on a signer):", "warning: seat 0: plate 1 carries fingerprint de385011, but the card declares 1b2d827a: the card's fingerprint is used", "warning: seat 0 is fingerprint-disputed: the policy is offered for display only" | the check the clause names; no row (M-3) |
| kits' notes | golden hashes = spec's | Tests that change |
| `mr member` itself | unchanged except item (1)'s reorder | "`mr member` itself is unchanged" |

**Item (4), AT4.**

| Case | Output (measured) | Spec |
|---|---|---|
| among <FP_SEATS> (COA, RB′ at @0) | verify exit 1 "record 1 at seat @0's path … carries fingerprint de385011, but the card declares 1b2d827a …" | today's route |
| not among, kit keeps records (COnA: @0=RB, @2=F2r0) | verify exit 0 with both record lines; address exit 1 for @0 with `mk encode`; plate: exit 0 `tb1qw3ut…` | row |
| same, @1's kept record added too (literal "every other seat … this kit's seeds fill") | verify exit 0, "record 2 → seat @1" (no sc); address refuses @0, mint, exit 0, same address | spec-r1 M-1 stays Minor |
| COA2 (B, C with passphrases; C's seat @1 unused) with "@1=RC" added | verify exit 0, "record 2 → seat @1" | batch-2 spec-r3 M-2 stays Minor |
| no kept record | text stop "take no address here with that seed" | row (text); why: `p13s_at4_passphrase_unchecked_runs` |
| last instruction | "except each device record this kit kept before this run …" | row |

**Item (1), ties.**

| Case | Output | Spec |
|---|---|---|
| (i) address, member, verify, member --for-spend on COA with XP0 + L + `--card <CO>` | exit 0; "seat @0: filled by plate 1, tied by `--seat-check`"; verify last "verify: passed" | rows |
| (i) on COnA (no fingerprints), XP0n + Ln | @0 tied ("seat @0: filled by plate 1, tied by `--seat-check`") but seed F at @2 stays unconfirmed: exit 1 "mr: seat @2 is unconfirmed: … give its plate or device records, … or pass `--accept-unconfirmed-seeds`"; with the kept "@2=F2r0" (create's `--no-fingerprints` text: bring them to every `mr address`): exit 0 | pre-existing no-fp property, not batch 3's; no finding |
| (ii) another key at P than at C | unreachable in hand-out (two plates at one path: "surplus plate"; same key twice: "drop one"); guard untested (M-1) | coverage map claims `_guards` |
| (iii) differing value refused by its half first | rows (d), (e) through address, member, verify | rows |
| (iv) value naming no card given | warning, then the stub refusal | row (f) |
| export | unchanged | row |
| side effect | record refusal's `mk encode` takes the named card's stubs (N-1) | not decided; harmless |

**Item (5).**

| Case | Output | Spec |
|---|---|---|
| unsearched funded, record key, no bindings (U5P, U5F) | exact §13 text | row |
| same with bindings (U5S) | exact §13 text with "`--keys`' `@i=` bindings, " | row |
| plate key ("plate …" label) | right by code reading; no row (M-2) | "its label "record …" or "plate …"" |
| md1 keys only (U5K, U5KS) | today's text | row |
| searched form, other arms | unchanged; full suite passes | — |

## Advice lens

Each new or changed lead in steps 1 to 4, followed literally and run:
AT5's clause on COnA (kept record route, real `mk`), on COA (FP seats: right
export registers, wrong export display-only), on HNQ1's hot shape (both
seats); AT4's kept-record clause on COnA, also with the extra literal
"@1=<kept record>" reading; item (1)'s kit-note route on COA and COnA;
item (5)'s remedy (`mr --help` section present; the control with the right
record exits 0). None gives a wrong card, a wrong seat binding, an
unchecked passphrase or an unrunnable command. The owner's rule holds: at
FP seats the declared fingerprint checks a new export (display-only on a
mismatch); at other seats the route takes only the kept device record (the
stored key) or stops ("register no policy here with that seed", "take no
address here with that seed").

## Run what you print: rows that pin a printed command's text without running it

- `b3_at4_at5_hot_seat_text` pins HNQ1's hot-shape AT5 commands; no row runs
  that AT5 route with the new clause (I ran it: exit 0, table above).
- `b3_at5_unchecked_text` pins COA's two AT5 commands; no row runs them
  (I ran both exports: M-3).
- `b3_upgrade_funded_unsearched_key_text` and `_md1_keys_text`: remedy text,
  no command.

## Tests can fail: my mutants (own, not the implementer's)

| # | Mutant | Rows run | Result |
|---|---|---|---|
| M1 | `apply_ties`: `.is_some_and(\|f\| same_xpub(&f.xpub, &t.xpub))` → `.is_some()` (tie whatever key fills P's seat) | whole suite | **survives**, 4365 run / 4365 passed (`s1-m1.log`); see M-1 |
| M6 | `at5`: item (3a)'s clause printed only when `!hot` | `b3_at4_at5_hot_seat_text`, `b3_at5_unchecked_text`, `fj1_add_at5_text`, `fj1_succ_at4_at5`, `fj3_kit_outputs_gain_only_j3_lines` | killed by `b3_at4_at5_hot_seat_text` only (the fj1 tests compare CLI with library, and fj3's four kits hold no hot AT5 line) |
| M8 | `upgrade.rs` `from_keys` counts "record " labels only | upgrade/witness/jf16/m13b (321) | killed by batch 2's `p13s_upgrade_witness_wrong_key_text` |
| M8b | the same narrowing in item (5)'s `funded_checks` only | upgrade/witness/jf16/m13b (326) | **survives** (`s1-m8b.log`); see M-2 |
| M10 | `verify.rs`: `other?;` → `let _ = other;` (drop the deferred other-cards refusal) | `_guards`, `_runs` | killed by `b3_extra_plate_later_card_guards` |

No vacuous assertion found in steps 1 to 4's rows; no skip-on-missing
(`plate_of` mints in process; the rows need no `mk` or `md` binary).

## RED construction

- REDs 1 to 4 fail where the plan says (commit messages; RED 1's
  `fp_seats` unused per D3; golden between RED 1 and GREEN 1 per D5).
- Two GREENs edit a RED row, both disclosed in the commit message: GREEN 3
  replaces `_runs`' CO control assertion (CO's address is shape 58417149,
  not COA's line; TRACE asks exit 0 only); GREEN 4 rebuilds U5S/U5F (RED 4
  computed U5S's stray record at the per-seat path, a record-path refusal
  rather than the witness). In both the RED's first failing leg masked the
  defect, so U5S's and U5F's RED reason was never shown (N-2). Mutant
  "only the `None` sub-arm gains <k>" kills U5S at GREEN, so the leg can fail.

## Deferred minors in touched text (re-graded)

- `mr-batch-3-grade-deferred-minors` (2) (AT5 at a fingerprint seat never says
  "export it again"): measured at `1450a152` as the architect did (display
  only, exit 0, the dispute named). The new clause names <FP_SEATS> as where
  the passphrase is checked and says nothing of the display-only outcome.
  Stays Minor (architect's grade; not re-litigated). Its "Also"
  (`render.rs` "give its seed"): pinned by `b3_at5_unchecked_runs`; stays Minor.
- `mr-batch-3-spec-r1-deferred-minors` M-1: literal follow with @1's kept
  record runs (table); stays Minor. M-3 (kits printed before the build):
  unchanged; stays Minor.
- `mr-batch-3-spec-r2-deferred-minors` M-2: secret handling, never gating.
- `mr-batch-2-build-r1-deferred-minors` S1 M-2 (the `00000000` filter, no
  row): the same list now feeds AT5 too. At a seat whose TLV holds `00000000`
  both clauses route to the kept device record, which `mr verify` refuses
  there ("… which only a plate carrying 00000000 satisfies", spec L7798), so
  the route dead-ends closed. Conditions: a chain whose card declares
  `00000000` at a seat (an md1 that does) and the creator's own passphrase
  seed at that seat. Fails closed. Stays Minor (not measured).
- `mr-batch-2-spec-r3-deferred-minors` M-1 (rows accept "verify: passed, but
  …"): unchanged. M-2 (an unused seat): the text changed to "where this kit
  keeps no record of such a seat, take no address here with that seed";
  literal follow on COA2 runs (table). Stays Minor.

## Minor

**M-1 [build] Item (1) (ii) "or filled with another key" has no test that
can fail: `apply_ties`' xpub guard survives the whole suite.**
Mutant M1 (tie a seat whatever key fills it) passes 4365 of 4365. The
coverage map (`design/PLAN_build_batch-3-coverage.tsv` line 22) gives (ii)
to `b3_extra_plate_later_card_guards` "(another key …)", but `_guards`' (d)
is refused at C's key half inside `other_cards_checks` and never reaches
`apply_ties`. Not reachable to a wrong result as far as I can find: in
`member`/`address` hand-out a binding is checked, not applied, so P's
seating and C's Export seating place the same keys (two plates at one path:
"surplus plate"; the same key twice: "drop one", measured). The one
divergence is `member --for-spend` with `@i=` bindings (P's seating applies
them, `other_cards_checks`' does not get them), where tied status changes
only the report line. Conditions: a future change to the guard, plus that
path. Fix (code-level test, `crates/mr-codec/tests/`, or a leg of `_guards`):
build a `Seating` whose seat @0 holds an xpub other than a `Tie`'s, call
`seat::apply_ties`, and assert seat @0 stays in `untied`; and correct the
coverage-map cell to name that test.

**M-2 [build] Item (5)'s "plate …" half has no row.** §13 item (5): "some
seat's key from `--keys` (its label "record …" or "plate …")". U5P, U5S and
U5F each put a record at @3. Mutant M8b (`funded_checks` keyed on "record "
labels only) survives 326 upgrade/witness/jf16/m13b tests. The code is
right (`from_keys` counts both). Fails closed either way (`upgrade` refuses,
exit 1; only the remedy would lose the key check). Fix: in
`b3_upgrade_funded_unsearched_key_text`, add a U5P leg with @3's key the
plate `mk encode` mints from the stray record (label "plate …") and assert
the same line.

**M-3 [plan] The fingerprint-seat check that item (3a)'s clause now names
("the seats whose master fingerprint this card declares are @0 and @2") is
run by no row.** Measured at `1450a152`: COA's seat @2 AT5 command,
KIT_SEEDS <C> <F>, KIT_PLATES "@0=<RB′>": exit 1 `mk encode --xpub tpubDDaab…
--origin-fingerprint de385011 --origin-path "m/270028'/1'/0'" --policy-id-stub
a235ee75`; its plate in the record's place: exit 0, "policy (for display only:
never register it on a signer):", "warning: seat 0: plate 1 carries fingerprint
de385011, but the card declares 1b2d827a: the card's fingerprint is used",
"warning: seat 0 is fingerprint-disputed: the policy is offered for display
only". The check works; it is the stored-value check the owner rule needs at
those seats, and `b3_at5_unchecked_text` pins COA's lines without running
them. Conditions for harm: a regression in the dispute check, plus a wrong
export at a fingerprint seat. Fix: add to `b3_at5_unchecked_runs` a COA leg,
"@0=<RB>": exit 1, its plate exit 0 holding "policy (for registration on a
signer holding one of seats @0, @2; your seed: @2):"; "@0=<RB′>": its plate
exit 0 holding "policy (for display only: never register it on a signer):"
and "warning: seat 0 is fingerprint-disputed: the policy is offered for
display only".

## Nit

**N-1 [build] Item (1)'s reorder changes which card's stubs the record
refusal's `mk encode` carries.** With `other_cards_checks` before `seat::run`,
a record given with a value naming another chain card is refused by that
card's seating. COA seat @2 AT5, "@0=<RB>", `--seat-check
a8d0b1af514afae4:@0=sc:1151-…`: `--policy-id-stub 9229657a --policy-id-stub
205fd1f3` (CO's), where without the value it is `a235ee75` (COA's). The plate
works (exit 0, for registration) and needs `--card <CO>` afterwards, which
every AT4/AT5 command carries. No fix needed; note it if a later spec pins
the stub.

**N-2 [build] RED 4 never showed U5S's and U5F's failure reason, and RED 3
never showed `_runs`' control.** Each RED stopped at its first failing leg;
GREEN 3 and GREEN 4 then edited those legs (disclosed). A RED that asserts
every leg before failing (collect, then assert) would have shown both
fixture defects at RED.

**N-3 [pre-existing] AT5's hot-parent clause and item (3a)'s clause pull two
ways at a hot seat not among <FP_SEATS>.** The hot-parent clause mints "from
the record the hot device exports at the hot seat's path" (a new export,
which carries no passphrase: the device holds the child's words), and the
clause after it says at such a seat "take that record only from the device
record this kit keeps … never from a new export". Read literally it is only
stricter (a kit without the kept record stops). Fails closed.

## One design concern outside batch 3 (ungraded)

`verify`'s "only filled" closing line still offers "the value `mr verify` with
that seat's seed prints … on its device record's line" without "kept": on a
card without fingerprints, a new export made with a wrong passphrase gives a
self-consistent value, the same unchecked-passphrase shape as the Critical,
by a route this batch does not touch.
