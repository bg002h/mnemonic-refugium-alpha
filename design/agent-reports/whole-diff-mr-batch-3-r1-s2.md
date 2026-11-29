r1-s2: 0C/0I/1M/1N

# Whole-diff review r1, slice S2: mr-batch-3 build (mr #122 head `1450a152`, toolkit #119 head `7d5e9699`)

Reviewer: Opus 5.5, slice S2 (steps 5 to 8). Brief:
`coordinator/briefs/batch-3-whole-diff-r1.md` at `d8387330`. Nothing tracked was edited
in any repo; nothing committed. Mutants and probes ran in my own detached worktree
`/scratch/cache/b3-wd/s2-mut` at `1450a152` with target `/scratch/cache/b3-wd/s2-target`
(both removed at the end; logs kept as `/scratch/cache/b3-wd/s2-*.log`).

## Verdict

0 Critical, 0 Important in S2. Item (6) and item (7) are built as spec §13 and §7
`--network` *The tip in a rerun* say, in every verb. Every rerun I printed and followed
ran (exit 0), and every bare form is printed only where the spec says bare.
`6a90181b` and `433ad0f9` each stay byte-for-byte inside the ruling that made them.
Toolkit #119 matches what the built `mr` prints. The bookkeeping is consistent.

There is one coverage gap. Text (a) in its tip form in `address`, `member` and
`export` is pinned by no B3 row at two of its three sites: mutants m2 and m4 survive the
whole suite. This gap is already filed as `mr-batch-3-plan-r1-deferred-minors` M-6. I
re-graded it below and it stays Minor, because the code is right today (probe output
below).

Framing question: in S2 I found no hidden C-class gap. Item (7) is about advice, so the
only C/I path would be a printed rerun that fails as printed. I followed every (a) to (d)
site in every tip verb with the built `mr`, and each one ran. The one framing caveat is
the M-6 gap above. If the code regressed to the bare form at m2's or m4's site, the
printed rerun would fail as printed (refused on the tip, exit 1), and no test would
notice.

## Findings

### M-1 [toolkit] Two new manual sentences use the spec's change-relative words, which a manual reader cannot resolve

- **Where:** `docs/manual/src/40-cli-reference/45-mr.md` at `7d5e9699`.
  - L4407 (item (5)): "with every seat's key the md1's or the hot child's, its remedy is
    today's two texts."
  - L1701 (item (1)): "…ties nothing; `export` is unchanged."
- **Why it is a finding:** these are not style issues. They are ambiguous. In the spec,
  "today" means `dd7cf5c7` and "unchanged" means "as before batch 3". A manual has no
  such baseline. A holder reading L4407 cannot learn which two texts they will see, and
  the next sentence describes only part of them. A holder reading L1701 cannot learn
  what `export` does with such a value. In fact `export` prints the positional card's seat
  still untied, "seat @0: filled by plate 1, sc:… (nothing on this card ties this key to
  this wallet: …" (plan row `b3_extra_plate_later_card_export_unchanged`).
- **Likelihood:** the text is documentation only. It prints no command and gives no
  wrong card, binding or address. `mr` itself states each remedy when it refuses.
- **Fix text (toolkit, L4407):** replace "its remedy is today's two texts." with "its
  remedy names no key check: ``…: check `--keys`' `@i=` bindings, `--funded-address` and
  `--index`; if they are right, …`` (``…: check `--funded-address` and `--index`; if they
  are right, …`` where no two seats could swap keys)." This is the code's `None if
  bindings` / `None` sub-arms without `from_keys` (`upgrade.rs` `check_witness`).
- **Fix text (toolkit, L1701):** replace "`export` is unchanged." with "`export` applies
  no such tie: the positional card's seat line still reads ``seat @i: filled by plate
  <k>, sc:… (nothing on this card ties this key to this wallet: …``."

### N-1 [build] `RERUN_NAMES_TIP` lists `create` and `upgrade`, where the flag has no effect

- `crates/mr-cli/src/main.rs` `parse_cli` sets the flag for `"create" | "upgrade" |
  "address" | "member" | "current"`. The doc comments on `common::RERUN_NAMES_TIP` and
  `rerun_form()` say these verbs name the tip through it. But neither `create` nor
  `upgrade` reaches `rerun_form()` at any site that prints anything:
  - `create` passes `plates::Rerun::Tip` explicitly at its two sites
    (`app/create.rs` L1166 and L1240).
  - Both verbs read chain and sibling cards only through `read_card_any_network`
    (`sibling::read_one`), which runs no network check and no `Seater`.
  - `upgrade` prints none of (a) to (d). This matches spec §7 and plan-r1 N-1.
- Measured: mutant m6 (drop `"upgrade"` from the list) passes all 4361 tests, an
  equivalent mutant.
- This is harmless, since the behaviour is as the spec says, but there are two
  mechanisms for one verb. Fix: none needed. Optionally, a comment at `parse_cli`
  saying `create`'s texts take `Tip` directly and `upgrade` prints none of (a) to (d).

## Deferred minors in touched text, re-graded (rule "Re-grade deferred minors")

Each one was checked by running the built code (probe tests appended temporarily to
`b3_items.rs` in my worktree, then reverted).

- **`mr-batch-3-plan-r1-deferred-minors` M-6** ("(a)'s tip form in `address`/`member`
  is never pinned"): **stays Minor, with new evidence.**
  - Mutant m2 survives the whole suite (4361 passed). It sets `app/seat.rs`'s
    missing-seat refusal `plates::coin_remedy(…, rerun_form())` to `Rerun::Bare`.
  - Mutant m4 also survives the whole suite. It sets `seating.rs`'s set-aside line
    `no_seat_line(…, self.card.rerun)` and `seat_keys_in(…, self.card.rerun)` to `Bare`.
  - Mutant m3 (`seating.rs` L4636 seat note) is caught only by
    `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout`.
  - The code is right today. I measured this on XM read on signet with the signet tip,
    Bob's seed H, plates 0 and 2, and a stray plate at `m/270028'/0'/77'`, so that no
    line (c) is printed:
    - `address`, `member` and `member --for-spend` each print "…; plate 1 at
      m/270028'/0'/0' is this seat's path on mainnet: rerun with `--network main` and a
      mainnet tip in `--height` and `--time` (…)", exit 1.
    - `export` given the tip prints "warning: plate 1 at m/270028'/0'/0' is this seat's
      path on mainnet: rerun with `--network main` and a mainnet tip in `--height` and
      `--time`".
    - `export` without a tip, and `verify`, print the bare form.
    - Set-aside line (all three seeds plus plate 0 plus the stray plate): "warning: plate
      at m/270028'/0'/0': no seat of this card with `--network signet`; it is seat @0's
      path on mainnet: rerun with `--network main` and a mainnet tip in `--height` and
      `--time`" in `address`, `member`, `member --for-spend` and `export`, and the bare
      form in `verify`.
  - It stays Minor because nothing fails on any run today. The gap only makes a future
    regression invisible.
  - Fix text, if the owner wants it before ship: add to `b3_rerun_tip_read_text` the
    probe's two legs (missing-seat refusal and set-aside line), each asserting the line
    above as a whole stderr line. That kills m2 and m4.
- **`mr-batch-3-plan-r1-deferred-minors` M-5** and **`mr-batch-3-spec-r1-deferred-minors`
  M-2** ("(a) followed to a pass: no row", "reruns never followed"): **stay Minor.**
  - I followed the probe's (a) rerun with `--network main --height 972000 --time
    1793000000`. `address`, `member`, `member --for-spend` and `export` each exited 0,
    printing only "warning: plate at m/270028'/0'/77': no seat of this card".
  - Every other item-(7) text has a following row (see "Run what you print").
- **`mr-batch-3-plan-r1-deferred-minors` M-3** ("`member --for-spend`'s (d): no row"):
  **stays Minor.**
  - On COIN0 on signet with the signet tip, `member --for-spend`, `--as policy`, `--as
    md1` and `--for-spend --as policy` each print "warning: this card's origin paths
    carry coin type 0' (mainnet), but --network is signet: …; if the wallet is on
    mainnet, rerun with `--network main` and a mainnet tip in `--height` and `--time`",
    exit 0.
  - Each one, followed with `--network main` and the mainnet tip, exits 0.
- **`mr-batch-3-plan-r2-deferred-minors` N-4** ("AT5's last clause" goes stale): **stays
  a Nit.**
  - Toolkit #119 keeps "AT5's last clause from "where that seed is the hot child's
    parent"", which is no longer AT5's last clause.
  - It adds a sentence in the same paragraph saying the FP_SEATS clause is printed whole
    on every AT5 line, so a reader is not misled about what prints.
- **`mr-batch-3-plan-r1-deferred-minors` N-1** ("neither `create` nor `upgrade` prints
  (d)"): confirmed by code reading. See N-1 above.
- **`mr-batch-2-build-r1-deferred-minors` S3 M-1**: closed by `b3_verify_hot_key_coin_runs`,
  which drives `verify`. I confirmed it with mutant m16 (below).

## Mandatory checks

### 1. Create-input table (every new or changed printed command in S2, against the built `mr`'s clap and `--help`)

| Printed by | Command words | Inputs it needs | Result |
|---|---|---|---|
| `create` (a)/(b) | `--network main\|signet\|testnet\|regtest`, `--height`, `--time` | `create --height/--time` are `Option<u32>`, no conflicts; a missing tip is a usage error ("{verb} needs the tip") | OK; XO's (b) followed: exit 0, set id 228fcfb56eafb25c (row) |
| `address` (a)–(d) | same | `TipArgs` (required u32s) | OK; followed: exit 0 (rows plus probe) |
| `member` every form, `--for-spend` (a)–(d) | same | `TipArgs` (required); `--for-spend` runs no tip check | OK; followed in all 4 forms: exit 0 (probe) |
| `current` (d) | same | `--height`, `--time` | OK (row) |
| `export` given `--height` (a)–(d) | same | `--height` requires `--time` and conflicts with `--epochs`/`--exhaustive`; the run that prints the tip form has no `--epochs` | OK; followed: exit 0 (rows plus probe) |
| `export` without `--height`, `verify`, `lost-or-stolen`, `decode` | `--network …` only | global `--network` | OK (rows); `verify` has no `--height`, so the bare form is the only runnable one |
| `verify` item (6) | `--network main` / `--network signet\|testnet\|regtest` after re-export | `verify --hot-key`, global `--network` | OK; all four branches followed: exit 0 (row) |
| toolkit #119 quotes | the same texts | — | match the code (below) |

No placeholder, no nonexistent flag, and no `conflicts_with` hit.

### 2. Case tables

**Item (6)** (spec §13 item (6), §5c (d) L18990-19010; `hotrecord::check_paths`,
`plates::verify_hot_key_coin_remedy`):

| Input | Output | Spec |
|---|---|---|
| `verify` HP, testnet run, record 1 at coin 0 | "…: m/86'/0'/0' is this record's path on mainnet: export the hot child's records again at the paths this line names for them; if this card is for mainnet instead, export every `--hot-key` record again on mainnet and rerun with `--network main`", exit 1 | §5c (d) `verify`, coin 0 (byte-equal to spec, row) |
| `verify` HP, main run, record 1 at coin 1 | the test-network text, exit 1 | §5c (d), coin 1 (row) |
| `verify` with `--network` not given | same code path (default main) | as above |
| `create` (the `create == true` branch) | `hot_key_coin_remedy`, unchanged | "`create`'s text … today's" (control row) |
| path no network uses; two records at one path | unchanged | controls (gate rows) |
| `coin` = `None` | test-network text | unreachable: the branch needs `other_coin_path` to hit a required path, so `coin` is always `Some(0\|1)` |

**Item (7)** (`plates::Rerun`, `RERUN_NAMES_TIP`; I read every caller of `coin_remedy`,
`coin_rerun_alternative`, `network_note`, `no_seat_line`, `seat_keys[_in]` and
`check_card_network`):

| Verb | (a) | (b) | (c) | (d) | Spec |
|---|---|---|---|---|---|
| `create` | Tip (explicit) | Tip (explicit) | not printed | not printed | §4 *Admission*, §7 |
| `upgrade` | not printed | not printed | not printed | not printed | §7 "upgrade's own key and md1 checks print none of (a) to (c)" |
| `address` | Tip (probe) | Tip (row) | Tip (row) | Tip (row) | B3-MD1 |
| `member`, every form | Tip (probe) | Tip (row) | Tip (row) | Tip (row; probe for `--as`, `--for-spend`) | B3-MD1 |
| `current` | — | — | — | Tip (row) | B3-MD1 (a) |
| `export` given `--height` | Tip (9a; probe) | Tip (row) | Tip (row) | Tip (row) | B3-MD1 (c) |
| `export` without `--height` | Bare (probe) | Bare (row) | Bare (row) | Bare (row) | B3-MD1 (c) |
| `verify` | Bare (probe) | Bare (row) | Bare (row) | Bare (row) | §7 |
| `lost-or-stolen`, `decode` | — | — | — | Bare (row) | §7, B3-MD1 |
| `child`, `units` (every other verb) | Bare by code (not in the list) | | | `units` prints no (d) (probe) | Build impact (6) "today's text in every other verb" |
| TLV refusal (`--network` not given) | unchanged (controls) | | | | B3-MD1 |
| `without_rerun` | strips Tip before Bare (mutant m1 caught) | | | | Build impact (6) |
| `is_rerun_note` | matches (c)'s tip form ("; rerun with") | | | | Build impact (6) |

`RERUN_NAMES_TIP` is set once, in `parse_cli`, from the subcommand name, and for
`export` from `value_source("height") == CommandLine`. `export --height` requires
`--time`, so this equals "given `--height` and `--time`". It is read through
`common::rerun_form()` by `read_card` (d), `seat::run` (c) and its seat sites,
`seating_card`/`chain_seating_card` (`SeatingCard.rerun`, the `Seater`'s sites) and
`sibling::read_one`. The only `SeatingCard::of` callers that keep `Bare` (`history.rs`,
`decode.rs`, `corpus_m10a`) print no rerun. No cell is undecided or divergent.

### 3. Advice lens (every new or changed lead, hint or remedy, followed and run with the built `mr`)

- Item (6), both lines and both branches each: exit 0 (row `b3_verify_hot_key_coin_runs`;
  I checked it is not vacuous with mutant m16).
- (a): followed in `address`, `member`, `member --for-spend` and `export`: exit 0
  (probe, above).
- (b): XO in `create` (row) and CO in `export` (row): exit 0.
  - In `address`/`member`, CO's second remedy followed with M0 M1 M2, `--network main`
    and the mainnet tip is refused "seat @0: filled by plate 1, but nothing on this card
    ties this key to this wallet: give the `--seat-check` value …", exit 1.
  - `member --for-spend` exits 0.
  - This is a fixture artifact, not a finding. TRACE's CO odd form gives no
    `--seat-check`, and CO is a testnet set, so its kit values cannot tie mainnet
    re-exports. A real mainnet wallet's kit gives values that do. The refusal fails
    closed and names its remedy.
- (c): XM in `address`, `member`, `member --for-spend` (row) and AX in `export` (row):
  exit 0.
- (d): COIN0 in `address`, `member` and `current` (row), every `member` form (probe),
  and COIN0 in `export` (row); COIN1's test-network form (row): exit 0.
- Bare forms: `lost-or-stolen` (row), `export --epochs 0..0` (row): exit 0.

### 4. Run what you print: rows that pin a printed command's text without running it

- `b3_rerun_tip_create_text`: XK's (a) "rerun with `--network main` and a mainnet tip
  in `--height` and `--time`" is never followed. `b3_rerun_tip_create_runs` runs XK only
  with the old bare rerun. This is deferred (spec-r1 M-2, plan-r1 M-5). Followed alone,
  it still leaves @1/@2 off their paths, as the same line says.
- `b3_rerun_tip_read_text`: CO's (b) in `address`/`member` is not followed. It is
  followed in `export` (`b3_rerun_tip_export_mixed_text`), and in `address`/`member` it
  needs the kit's values (above).
- `b3_rerun_tip_test_network_forms_text`: (b)'s test-network form is not followed; (d)'s
  is (plan-r1 M-6's "some test-network forms").
- `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` (changed
  test): it pins export's (c) and stdout (a) tip forms without following them. They are
  equal in shape to `b3_rerun_tip_export_runs`, which does follow them.
- `b3_rerun_tip_bare_verbs_text`: `decode`'s bare rerun is not followed. That text is
  unchanged.

None of these fails when run. I ran (a) in every read verb (above).

### 5. Tests can fail (my own mutants; whole suite, `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`, one capture each)

| # | Mutant (plausible wrong implementation) | Result |
|---|---|---|
| m1 | `without_rerun` strips Bare before Tip (`for rerun in [Rerun::Bare, Rerun::Tip]`) | FAIL: `b3_rerun_tip_read_text`, `jf8_pr63_9a_member_refusal_drops_its_tail`, `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` |
| m2 | `app/seat.rs` missing-seat refusal `coin_remedy(…, Rerun::Bare)` | **survives** (4361 passed): M-6 above |
| m3 | `seating.rs` L4636 seat note `coin_remedy(…, Rerun::Bare)` | FAIL: only `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` |
| m4 | `seating.rs` `no_seat_line(…, Bare)` and `seat_keys_in(…, Bare)` | **survives** (4361 passed): M-6 above |
| m6 | `"upgrade"` dropped from `RERUN_NAMES_TIP` | survives: equivalent (N-1) |
| m7 | `export` Tip whenever `--epochs` was not typed (in place of `--height` typed) | FAIL: `b3_rerun_tip_export_mixed_text`, `b3_rerun_tip_export_coin_warning_text` |
| m8 | `common::seating_card` no longer sets `sc.rerun` | FAIL (10): `b3_rerun_tip_read_text`, `_export_runs`, `_export_mixed_text`, `_test_network_forms_text`, `jf8_pr63_9a_*` (2), `jf8_e_pr67_4_*` (3), `jf6_r6_4_for_spend_names_the_network_not_an_earlier_set` |
| m14 | `network_note`'s mixed branch `coin_rerun_alternative(network, Rerun::Bare)` | FAIL: `b3_rerun_tip_test_network_forms_text`, `_export_mixed_text`, `_read_text` |
| m15 | `app/seat.rs` missing-seat `coin_rerun_alternative(…, Rerun::Bare)` | FAIL: `b3_rerun_tip_test_network_forms_text`, `_read_text` |
| m16 | `verify_hot_key_coin_remedy`'s test-network text names only `--network testnet` (rows by exact name) | FAIL: `b3_verify_hot_key_coin_text`, `b3_verify_hot_key_coin_runs` (its spans `assert_eq`) |

I found no vacuous assertion in S2's rows:
- `has_line` is whole-line equality.
- Every `_runs` row asserts the spans it takes from the printed line (`assert_eq!(spans, …)`)
  before it follows them.
- Every exit is asserted.
- No S2 row skips on a missing tool.

TRACE Rule cells L7567-L7583 (S2's rows) are each asserted by their test, item by item,
including every RED leg the cell names.

### 6. Deferred minors

See "re-graded" above. None is now C or I.

## Non-code commits

- **`6a90181b` [plan-edit]: inside architect batch3-build-stop1.**
  - Its diff is exactly the ruling's anchor replaced by the ruling's new text: 4 lines of
    step 5, and "…" is U+2026 (checked).
  - `git diff 6a90181b 1450a152 -- design/PLAN_build_batch-3.md` is empty, and
    `d5b8920b..1450a152` changes no other plan, addendum or spec file.
  - The message carries the gate summary and the broken-quote run the ruling asked for.
- **`433ad0f9` [process]: inside architect batch3-plan-stop1.**
  - `CLAUDE.md` gets exactly fold-list item 1's text (three exceptions; "the build commit
    that writes a row's test"; the third exception).
  - FOLLOWUPS L5335 gets exactly item 2's text. Nothing else changed.
  - The commit title differs in wording from the prescribed one (style, not a finding).
  - The build followed the new rule. Each of the 14 `["<row>", "runs nothing printed"]`
    lines was added by the RED commit that wrote its row. I checked 6 with `git log -S`:
    the four plan rows in `b1bcd113`/`e2f22cba`, and `b3_verify_hot_key_coin_text` and
    `b3_rerun_tip_create_runs` in their REDs.
  - All 14 are (P) items of `mr-batch-3-runs-owed`, and the 16 owed "test not found"
    lines are gone.

## Toolkit #119 [toolkit] (item (8))

- The PR is a draft, base `master`, head `7d5e9699`, with one file (`45-mr.md`) (`gh pr
  view`).
- AT4 and AT5 text blocks: byte-equal to `chain_text::at4`/`at5`'s format strings with
  the placeholders filled. This was scripted: the format string was extracted from
  source, `{…}` replaced by `<d>`, `<card strings>`, `<net>`, `--shape <k> `,
  `"HOT_RECORD" `, the hot clauses, `<FP_SEATS>` and `<chain cards>`. 1 exact block
  match each.
- These texts match the code literals:
  - `create`'s coin paragraph (L4141-L4145) matches `coin_remedy`'s Tip forms.
  - Item (5) (L4397-L4407) matches `check_witness`'s `funded_checks` with
    `SEAT_KEY_POINTER` and `NEW_ACCOUNT`.
  - The Network row's (a) to (d) tip forms, "for another network" form and bare-form
    note match `card.rs`/`plates.rs`.
  - The item (1) paragraph's "seat @i: filled by plate <k>, tied by `--seat-check`"
    matches `seating.rs` L1629.
- No backslash appears in any added line.
- No old text §13 changes remains: I scripted a grep, over the chapter joined to one
  line, for each old (b) tail, the old item (5) remedy, AT4's old "nothing checks its
  passphrase" and the bare (c) quotes.
- Only M-1 is a finding.

## Bookkeeping `39679a52` [build]

- TRACE: 25 B3 rows (O 14, P 6, W 5, counted by script from the Kind/Phase columns).
  - The phase row and the Total row are 3,629 → 3,654: P 1,440, W 149, O 944, and the
    columns sum.
  - The "B3 re-pinned test files" list equals the 14 existing test files the build diff
    touches (`b3_items.rs` is new).
  - `p13s_hot_key_coin_text`'s rule now names `b3_verify_hot_key_coin_text`. The 2
    re-quoted rows and the D1 COIN0 fix are as plan steps 5 and 6b say.
- FOLLOWUPS: every `closed (GREEN <n>, <sha>)` matches the commit list. GREENs 1 to 6c
  are `5138ae48`, `8b05791f`, `82d287b4`, `ecaba353`, `692a31af`, `34081813`, `fa266925`
  and `1740a29f`.
  - The six item entries, runs-owed (1)-(20), Build impact (1)-(7) and (9), spec-r2 M-1
    and B2 S3 M-1 are closed.
  - Build impact (8) and the entry's Status stay `owed-to-build` until the landing, as
    plan §7 says.
- Allowlists: the quote allowlist drops exactly the 2 entries. The runs allowlist drops
  the 16 owed lines and adds 14 (P) lines (628 allowlisted = 630 − 16 + 14).

## Not graded (outside batch 3)

- On a run that succeeds (all seats filled by seeds on signet), the set-aside line of a
  mainnet plate still advises "rerun with `--network main` …". This is pre-existing
  advice whose only batch-3 change is the tip clause. A design question for a later
  journey walk.
