# J1 build plan: the review r1 fold

Fold author's report. Branch `plan/fold-j1`, base `568a5266`, fold commit
`587108a9`, deferred minors `aea9c1f7`. Inputs: the seven r1 slice reports
(`plan-fold-j1-r1-{front,s1-3,s4-6,s7-8,s9-10,s11-13,edits-r}.md`), the r1
brief's settled list, and the owner rulings of 2026-10-15 (R1 Q6 = C, R2
AT53 must-decide, R3 AT84 runnable).

**Outcome.** 1 Critical and 29 Importants (31 report entries; two
duplicate pairs) are folded; none failed to reproduce. Three points need
the owner (STOP, below); each is marked in the plan and the rest of its
finding is folded. Counts are unchanged: FJ1 rows 193, TRACE Total 3247,
edit blocks L1 D31 R43 E8 U1 W31 C10 A18 S1 H9 V16 K4 P15 B43 M2 T13. The
gate is green, and CI's `cargo doc` job now passes too (it failed with 98
errors before).

## Per finding

"Reproduced" means re-measured where it can run, otherwise re-traced in
the code at `53113fef` with every edit block applied (scratch worktree
`/scratch/code/shibboleth/scratch-j1-r1-fold`, removed).

| Finding | Reproduced? (evidence) | Resolution |
|---|---|---|
| **s4-6 C-1 = edits-r C-1** (the hot child reuses a chain letter) | Yes. Probe, `own_seed('B',0,"")` 24-word children 0…7: `J F N J G A P G`; E@31: `G P B B G A B E`; A@0: `E N H G …`. Today's `taken_letters` holds only cold seats and lettered entries (`hotrun.rs:388`); `hot.rs:243-248` never skips a sibling's letters. So HN's carry-over `--replace @2 --hot-child B:24 --seeds B --retire-child B/24/1 --retire-child B/24/2` mints B/24/3, letter J, which HN's seat @2 names. | Step H **H5b**: `TakenBy::Card(CardDigest)` ("card <d>'s"), `HotInput.chain_taken` filled on `NewChild` only, appended by `taken_letters`, so the seed search, the record route's `check_tried` and `check_letter` all skip them. `SameChild`, `Kept`, `Dropped` and every other run pass `Vec::new()`. The repro is a new leg of `fj1_hot_replace_next_child` (TRACE text and cell): exit 0, the skip line for 24/3 (J), entry B/24/4, letter G. Compiled with every block applied. |
| **front I-1 = s7-8 I-7** (step 8's `plan-edits --step X`) | Yes: `plan-edits: no edit of step X`, exit 2. | Step 8's run says there is no block and not to run it. |
| **front I-2** (§6.4 vs P.6) | Yes, by reading (§6.4 says steps 9 and 10; P.6 runs at V, X, K and P). | §6.4: "the re-pins of steps 7 to 10 (procedure P.6)". |
| **front I-3** (AT84's `--room` fails as printed) | Yes: `room: Option<u16>` (value required); `ROOM_WITHOUT_SHAPES` without `--shapes`. | **R3.** Spec AT84 now reads "or `--room 16 --shapes <file>` for a room successor (<file> every shape you keep, in card seats, keys at the new round's paths)". The same text is in `chain_text::at84` and R51's WITH, R51 says "each remedy run as printed", and step H's leg (c) says it runs that text. `--room` (`value_name = "n"`, u16) and `--shapes` (`value_name = "file"`, PathBuf) were checked against `create.rs`. Branch and RED quote checks show 0 new / 0 stale, so the allowlist is unchanged. A §3.3 row records the re-grade. |
| **s1-3 I-1** (step 3 keeps a superseded design) | Yes: no `golden_cards` or `base_first_cards.txt` anywhere else; E104's `guard_cards()` exists (PLAN:14633). | The reviewer's text: the row cell, the guard paragraph, "the step's edit blocks" and Not covered are aligned to E104/step 1, and "Machine checks" is marked historical. |
| **s4-6 I-1** (`--epochs`'s default is indexed) | Yes. Probe on `mr create --network testnet --room 3`: `shape_flag_order` = `["epochs"]`, `epochs index=Some(7) source=Some(DefaultValue)`. With the fix: `[]`. With `--epochs --slots x`: slots and epochs listed. | A4 filters on `ValueSource::CommandLine` (reviewer's fix; compiled and fmt-clean in the block). Row cell: S's command as written exits 0. |
| **s4-6 I-2** (new seed J on HN, whose X0 is J) | Yes (X0 = B/24/0 = J, measured; HN's seat map is `B,D,hot`). | J → A (`own_seed('A',0,"")`; its child 24/0 is E, fresh on HN) in the three TRACE rows (edited directly; no R edit FINDs them), their three step H cells and the author note. `hot_children()` (R1) asserts X0's letter is not A or K, and Y0's is not J. That is per base; the reviewer's set-wide version would fail on X0 = J against HS's J. |
| **s4-6 I-3** (a retired addendum counted as live) | Yes. Spec *Live and retired* (SPEC:21010-21015) and step 4 (SPEC:21913). | A-2 step 3: `addenda` counts only cards whose `parent_set_id` is `cards[0]`'s set id (the reviewer's text). |
| **s4-6 I-4** (chain cards not `Given`s) | Yes. `resolve_id` reads only `given` (siblings and bundle cards; `ChainRun.given`), and `check_flag_ids` needs the card in `h.cards`. H3 assumed `Given`s that A and S never make. | `ChainCard.given` (edit A12's struct and A-2 step 1). `resolve_id` takes `impl IntoIterator<Item = &'a Given>`. `hotrun::history(a, &given, &chain_givens)` resolves the chain cards first and adds the `--supersedes` card (`owner_own`) and compromised `--card`s to `h.cards`. Its **three** call sites are named: the reviewer's two plus `verify/parentage.rs:172` (`&[]`), which the compile found. `collision_check`, `set_id_check`, the sibling question and the order of a move read `given` alone. Compiled. |
| **s4-6 I-5** (how step 10 runs a carry-over's shapes) | Yes. `ShapeSpec.slots` is `Preset`/`File` only, and `run_numbered` builds the axis, rows and marks from the spec. Also found: `room` defaults to 16 on a carry-over, so `s_total` would not be the predecessor's. | A simpler route than the reviewer's: S-3 item 9 makes each carried shape a faithful `ShapeSpec` (`chainrun::carried_spec`: the axis fields, a preset by name or a new `Slots::Rows(Vec<Row>)`, the own-wallet rows, `epochs: true`). Today's flow then runs on it unchanged (`writer_table`'s canonical table reproduces the carried one). A carry-over's `s_total` is `ch.s_total`. The row asserts the fields equal the chain shape's. All compiled and fmt-clean. **STOP 1** covers the `slot table (<source>)` text for a rows table. |
| **s7-8 I-1** (plate alone reads "confirmed") | Yes. Every plate/record fill carries its own `Confirmation::Plate/Record` (`seating.rs:968-975`, `:3360-3368`), and `retie` (skipped on unused seats by X1.2) is what makes such a seat untied today. | The reviewer's rule, with exact `Filler`/`seed_seats` conditions. |
| **s7-8 I-2** (`verify` still refuses at an unused seat) | Yes (`verify.rs:799` calls `seat::unconfirmed_seed_seats`, which X1 does not touch). | An X1.2 bullet: the filter skips `seating.unused`. |
| **s7-8 I-3** (index lookups after the removal) | Yes (`seat.rs:971, 995, 1004, 1047` index `keys[pos-1]`; `KeyInput.position` keeps the typed position). | Lookup by position. My change to the reviewer's fix: `check_bindings` uses `.expect` (bound keys are never removed), not a new "there is no key" text that could never print. Compiled in `seat.rs`. Regression leg added to `fj1_verify_at12_replaced`. |
| **s7-8 I-4** (branch test and X4 read the reduced inputs) | Yes (`verify.rs:726` reads the reduced keys). | `inputs_given`, `keys_given: Vec<KeyInput>` and `seeds_given: Option<Vec<Seed>>`. My change: the reviewer's `keys.clone()` does not compile, since `Keys` and `SeedSet` are not `Clone`; `KeyInput` and `Seed` are. X4 filters from these, and `inputs_c.seeds` is built as `SeedSet { seeds, ..Default }`. |
| **s7-8 I-5** (a second AT10 variant) | Yes (`AddendumPlateNoStub` at `error.rs:3321`, fixture at `m9_guard.rs:5372`). | X1.4 returns `AddendumPlateNoStub(seat)` and adds no variant. |
| **s7-8 I-6** (a V-homed leg needs X1.2) | Yes by trace (step 4 builds X1.1/X1.3 only). | Taking the reviewer's alternative: the leg pins exit ≠ 2 and no `KITS_UPDATED_USAGE`, and the home stays V. TRACE says only "accepted", so this changes no count site. |
| **s9-10 I-1** (K.4 shadows `chain`) | Yes by reading (`Chain` has no `as_ref`); the fixed block compiled. | The reviewer's block (`kit_ch`), compiled, with clippy and fmt clean on those lines. |
| **s9-10 I-2** (kits read `!a.no_fingerprints`) | Yes (`create.rs:3360` at base; `kits.rs` NOFP condition). | `kc.fingerprints = run.fingerprints` on a chain run; `needs_consent` reads `card_has_fps` (fmt form compiled); NOFP leg added. **STOP 2** covers the other `a.no_fingerprints` readers. |
| **s9-10 I-3** (Q4 leg also catches origin-path lines) | Yes (`kits.rs` prints "seat @{i} (letter …): origin path" for every seat). | The reviewer's text. |
| **s9-10 I-4** (today's re-mint note holds `--seeds`) | Yes (`kits.rs:952`). | The reviewer's text. |
| **s9-10 I-5** (`Made` has no `Output`) | Yes (`Made { args, stdout, stderr, strings, digest, set_id, … }`). | Helpers take `stdout: &str` (compiled in `fj1_common`); every call site is changed; the fixture names are given (S is `fj1_common::s_(&n)`). |
| **s9-10 I-6** (`--card` "or" `--no-other-addenda`) | Yes by reading. | Both print when both are given (the reviewer's text, citing SPEC step 4 and L23526-23529). |
| **s9-10 I-7** (AT53 after a move) | Yes (SPEC:13248-13257 keeps the old card in every kit; `verify --card` is `mr1_only`). | **R2.** FOLLOWUPS `mr-fold-j1-at53-other-set-card` (AT81's form: `open`, `v0.1-blocker`, owning phase the next spec round). The §3.3 row and the step K bullet are re-graded. J1 builds AT53 as written. |
| **s11-13 I-1** (B lines close too early) | Yes. A script over §4.3 found 13 lines whose rows are homed later: B2, B5, B8, B10, B11, B18, B20, B22, B29, B30, B34, B36, B38. | The letters are set to the latest homes (the reviewer's list). §2's column now agrees with every B line (script: no mismatch). The rule sentence is replaced, and `--subst GC/GA` is dropped (B applies with eight substs). |
| **s11-13 I-2** (re-pin Expected order) | Yes (`fold-j1-repin-check.py` prints `repin-check:` last). | The reviewer's text. |
| **s11-13 I-3** (CI's `cargo doc` and the toolkit job are not in the gate) | Yes: CI's command exited 101 with 98 errors (5 in `chain.rs`, 93 in `chain_text.rs`), all unescaped `<placeholder>` text in doc comments. | A script escaped 70 doc-comment lines in the `.rs` edit blocks as `\<…\>` (the `history.rs` convention), outside backticks and doc fences, in FIND and WITH alike. After that, CI's exact command (with `--all-features`, which the reviewer's omitted) exits 0. The rustdoc line is added to the RED, W…P and step 11 gates with their Expected lines. Step 12 now runs the manual job locally: guard self-test, `cargo build --bin mnemonic` as CI does, `make audit`, the flag-lint test, `make pdf`. Step 13.2b runs `gh pr checks --watch --fail-fast` on both PRs (flags checked on gh 2.102.0). |
| **s11-13 I-4** (rows by prefix) | Yes by reading. | Step 11 runs §4.2's script (verbatim) into `filters.txt` and nextest on its third line. Expected `10 193` (measured: P 10, every step's counts W 17, C 3, A 20, S 40, H 22, V 31, X 42, K 8, P 10) and `193 passed, <n> skipped`. |
| **s11-13 I-5** (commit before checks; message files unwritten) | Yes by reading. | Step 11 has the message written first, then `test -s` and the commit/push chain. Step 12 is split: checks, then the message, then a commit block guarded by `test -s`. |
| **edits-r I-1** (Q6 = B's premise false) | Yes: with every letter named, H5b leaves no child letter, so H-K's remedy fails. | **R1, Q6 = C.** Marker `ANSWERED: C (…; was B)`, the answer paragraph, `NoLetterFor::HotChild` ("the hot seat's new child"), and step H item 5's seatless branch: all letters named → `at17_first(HotChild, A…P)` alone. Also the `at80_seatless` doc, `SuccessorHotIn.free_list` doc, R52 (edits-r's exact text; quote "with AT17's first sentence alone", in the spec), the row cell, the author note and the two FOLLOWUPS lines. |
| **edits-r I-2** (Q14's `--sibling` sentence never run) | Yes by trace (R50 (ii) stops at the text). | R50's WITH and the step H cell run (ii)'s remedy: exit 0, entry B/24/4 (letter G; X2's B/24/3 is the floor). |

Not reproduced: **none**.

## Counts (by command)

- Step 0: `3`, `1`, `17` (ANSWERED markers; Q6's now reads `C`); §2 `37 True`; 31 citation greps all `1`.
- Edit blocks per letter: unchanged (the apply output below).
- FJ1 rows: 193; TRACE Total 3247; §4.2 per step W 17, C 3, A 20, S 40, H 22, V 31, X 42, K 8, P 10.
- B lines whose rows close later than their letter: 13 before, 0 after; §2/B mismatches: 0.
- Deferred minors: 88 M/N items → 84 FOLLOWUPS lines (four duplicates merged: s1-3 N-2 = front N-3, edits-r N-1 = s4-6 N-2, edits-r N-3 = s9-10 N-2, s11-13 M-1 = front M-3's second half). Two are marked closed by this fold: front M-1 (by s11-13 I-1) and s11-13 N-2 (by I-4).

## Gate output (scratch worktree, removed; toolchain 1.85.0 first on PATH)

```
step 0: 3 / 1 / 17; §2 37 True; 31 citation greps all 1; L --check applies
apply: L 1, header total 20, D 31, R 43, E 8, U 1, identity (6 cards), 1.6 Total 3247 and 193;
  W 31, C 10, A 18, S 1, H 9, V 16, X: "no edit of step X" (not run by the plan now), K 4, P 15,
  pages exit 0, B 43 (RED GW GS GH GV GX GK GP), M 2
trace-quote-check after D,R,E,U,B,M: 4048 rows, 0 new, 194 allowlisted, 0 stale, 0 unparsed
trace-quote-check (branch): 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed
test_trace_quote_check.py OK; test_plan_edits.py OK
cargo build --locked --all-targets (blocks only): exit 0
cargo fmt --check: exit 0 (after the hot_children assert was put in rustfmt's form)
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features: exit 0 (unfolded: 101, 98 errors)
cargo clippy --locked -p mr-codec --lib -- -D warnings (0.1.85): exit 0
prose snippets inserted (S-3 item 9: Slots::Rows, slots_of arm, carried_spec, S_total; H5b: TakenBy::Card,
  chain_taken, taken_letters, the literal; K.4 + kc.fingerprints + needs_consent with chain_cards/at5_lines
  stood in; kit_notes/kit_values; H3: resolve_id generic, history(chain_givens) at 3 sites; X5.1 seat.rs
  lookups): cargo build --all-targets exit 0; clippy mr-cli: dead-code warnings only (carried_spec,
  Slots::Rows, whose callers are prose; the skeleton's); fmt: the snippets' own text clean (diffs only in
  the probe's insertion whitespace and the stand-ins)
non-J1 nextest (MR_REQUIRE_TOOLS=1, -E 'not test(/fj1_/)'): 3736 run, 3725 passed, 11 failed, 64 skipped:
  gs_create_height31, pe_create_height_table, eight m13a_fold_r5 (P.6's ten) + m1_cli::corpus_drift_gate
  (step W's `mr vectors` refresh, not run in a blocks-only apply): the same 11 as the previous folds
probes: BIP-85 letters (above); clap default-value index (s4-6 I-1)
```

## What the gate does not cover

- Any leg needing `--addendum-to`, `--supersedes` or `--replace` (unbuilt). That includes the C-1 leg (B/24/4, G), R50 (ii)'s remedy run, the HN rows with seed A, and AT84's third remedy. Their expected values come from the BIP-85 probe and the spec, not from a run.
- Step X's X1.2 bullets (s7-8 I-1, I-2) and X5.1's `inputs_given`/`keys_given` (I-4). They need X1's `Seating.unused` and step X's code, so they were not compiled. The `seat.rs` lookups (I-3) were compiled.
- Step 12's toolkit commands (`make audit`, `make pdf`, the guard test) and step 13's `gh pr checks`. Their flags and targets were read from `manual.yml`, the Makefile and `gh --help`; none was run.
- CI's macOS and regtest jobs.
- The prose bodies of steps A, S, H, V, X, K beyond the snippets listed.

## STOP — needs owner

1. **The table line of a carried rows table** (s4-6 I-5). On a carry-over, `create` prints `slot table (<source>): …` for each shape (`policy::table_lines`). For a carried preset, `<source>` is today's "preset classic" / "preset none". For a carried rows table nothing decides the text: today's "the `--slots` rows file" would be false, since no file is given. The plan marks it "stop and ask (fold r1 STOP item 1)" at `slots_of`'s new `Slots::Rows` arm. The rest of I-5 is folded.
2. **Other `a.no_fingerprints` readers on a later card** (s9-10 I-2's out-of-slice line, ungraded). On a later card of a chain without the Fingerprints TLV, run without `--no-fingerprints`, these still read the flag, not the card: `LetterInputs.fingerprints` (`create.rs:2730` at `53113fef`), the `00000000` warnings (:2786, :2838), the mk1 plate fingerprints (:3489), the closing `--no-fingerprints` lines (:3694) and the passphrase line (:3736); also :2580 (the hot input), :2980, :3030 and :3192, not traced. The plan doesn't decide which should follow the card. That matters most for the letter rule (typed letters and `--accept-typed-letter`). Not folded beyond `kc.fingerprints` and `needs_consent`.
3. **AT17's hot-child form beyond the seatless case** (an extension of R1). Q6 = C covers a seatless hot parent with `--hot-child` absent or naming it. With every letter named, a `NewChild` run whose parent fills a seat (AT80's H-K remedy), or one that gives a source, reaches the search instead. With H5b the search finds no free letter and refuses with today's reserved-child text ("index 16 on …"), whose remedy does not fit a chain. Should AT17 `HotChild` replace it there too? Not folded; J1 builds today's refusal there.

## Observations for r2 (not folded; not in any r1 report)

- **The in-run evaluators' chain layout on an addendum.** `run_numbered` builds `ev`/`more_evs` with `with_chain(s_total, base)` from `Σ S_k + room` (`room` defaults to 16; `--room` conflicts with `--addendum-to`) and base 0. An addendum's real layout is the parent's S_total and σ_base. A-4 sets only the header's `room`. What reads the in-run layout in `create` (`index_limit_epoch`, any address or descriptor count printed) was not traced. This fold sets a carry-over's `s_total` (S-3 item 9) but leaves the addendum case alone.
- **AT80's seatless list when every fresh letter is the run's own.** If the chain leaves a fresh letter but this run's `--seeds`/`--word1` give it, `free_list` is empty and AT80 seatless prints an empty last line. The run fails closed, and it needs a seatless hot parent, 15 named letters and a seed replacement taking the 16th.
