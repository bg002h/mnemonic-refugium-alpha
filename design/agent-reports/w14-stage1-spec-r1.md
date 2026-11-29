r1: 0C/1I/8M/5N

# W-14 stage 1 spec, review r1 (mr PR #112, head `108b70ed`)

Reviewer: Opus, xhigh, independent. Read-only in `/scratch/code/shibboleth/mr-spec-w14-stage1`;
scratch `/scratch/cache/w14s1-r1/`, build `CARGO_TARGET_DIR=/scratch/cache/w14s1-r1-target`
(`cargo build --locked`, `mr 0.1.0-dev (108b70ed)`). Brief:
`refugium-coordinator/coordinator/briefs/w14-stage1-spec-r1.md`. Settled points were not reopened.

**Answer to the one question.** The derivation (walk 2b) and the wire bit are correct: every vector the
spec prints re-derives exactly from an independent implementation, and the header rule keeps every card
of horizon 31 or less unchanged. I found no wrong card, wrong seat binding or printed command that fails
as printed for the inputs the kits print. Sonnet cannot build the spec as written without judgement in
one place (I1): the request types Build impact (6) and (9) give cannot hold what step 1's refusals read,
in the order §5e and two TRACE rows fix.

## Important

### I1 [spec] The request types of Build impact (6) and (9) contradict step 1's refusal order and the API twin rule

- **Where.** §11.1 Build impact (6) (L33922) and (9) (L33949); §5e *What `create` checks: the J2
  steps*, step 1 (L23147); TRACE `w14s1_root_letters_refusal_order` (L7223) and
  `w14s1_grown_twice_refused` (L7251); `design/SPEC_mr_codec_api.md` §3.6 L318-320 ("the twin of a
  clap struct of `mr-cli`, with **the same field names and types**").
- **The conflict.** Step 1's order is T25 (AT23), T14 and T16, then the required refusal, then
  `--root-letters` refusals 1 to 4, then the repeated `--grown none` refusal. The TRACE rows pin both
  ends of that order: T25 before rule 1, and rule 2 before the `--grown` repeat. T25 and the required
  refusal run in mr-codec, in `app::create::run` → `rootrun::step1(a, …)` on the `CreateRequest`
  (`crates/mr-codec/src/app/create.rs:1505`, `rootrun.rs:120-171`). Build impact (6) makes
  `CreateRequest::root_letters` an `Option<RootLetters>` (`One(BTreeSet)` / `PerRoot(BTreeMap)`). That
  type cannot represent rule 1's input (a bare list twice, or a bare list beside an `<n>:` value) or
  rule 2's input (one <n> twice). Build impact (9) makes `grown: Option<Vec<(u8, u8)>>` with `none` →
  `Some(vec![])`, which cannot represent `none` given twice. Clap also cannot parse `none` into that
  field's `(u8, u8)` element. So rules 1-2 and the `--grown` repeat check would have to run in mr-cli
  before the request exists, which puts them before T25 and breaks both TRACE rows. Build impact (6)
  also gives `CreateArgs` a `Vec` of `(Option<usize>, BTreeSet<u8>)` and `CreateRequest` an
  `Option<RootLetters>`. That breaks the twin rule: the API stub's `take(root_letters)`
  (`scripts/api-stub/cli_stub.rs:36`, `lib_stub.rs:291`) and `create.rs:take_request` no longer
  type-check. Sonnet has to choose which of these texts to break.
- **Fix text** (Build impact (6), replacing "and `CreateRequest::root_letters` (`app/request.rs`) and
  … become `Option<RootLetters>`", and (9)): "`CreateArgs` and its twin `CreateRequest` (API spec §3.6:
  same names and types) hold the values as parsed: `root_letters: Vec<(Option<usize>, BTreeSet<u8>)>`
  (one entry per `--root-letters` value, in command-line order, `None` for the bare list; empty when
  not given) and `grown: Vec<GrownValue>` with `pub enum GrownValue { None }` (one entry per `--grown`
  value; empty when not given; stage 5 adds `Pair(u8, u8)`). `rootrun::step1` runs the required
  refusal on `root_letters.is_empty()` and then, in this order, refusals 1 to 4 and the repeated
  `--grown` refusal (`grown.len() > 1`). Only after that is `RootLetters` built (`One` for a single
  bare value, `PerRoot` otherwise) for the run's readers (`ChainRun`, `union()`). `mr lost-or-stolen`
  has no API twin: it runs the same refusals in mr-cli between its parser and its step 2, and passes
  `Option<RootLetters>` to `lost.rs`. `scripts/api-stub/lib_stub.rs` and `cli_stub.rs` follow: the new
  `root_letters` type and the new `grown` field." Add TRACE legs: `CreateRequest` built by hand with
  two bare values, and with two `GrownValue::None`, refused by `api::create` with rule 1's text and the
  repeat text, in that order relative to T25.

## Minor

- **M1** [spec] AT87c's "or leave <L> out" (L22417) can no longer be done with per-root values.
  Following it literally can empty a root's value. `2:` then gets the parser's refusal, and dropping
  the `<n>:` value of a root that is not the highest-numbered gets rule 4 ("root <n> has no value").
  Fold J's single list never met this; `<n>:none` is cut. The run fails closed (exit 2), and the other
  remedy, giving the retired card, still works. Conditions: (a) a two-root set, (b) a successor
  replaced every seat of a root that is not the last, (c) the retired card holding them is not given.
  Fix: "…, or leave <L> out; a root whose every letter is left out keeps its value: give the retired
  card instead".
- **M2** [spec] A swapped root plate now exits 2, and three remedies do not cover that exit. Stage 1
  puts `--letters` on every per-root command. On a two-root set, taking the other plate now exits 2
  with AT20 ("this root's mask does not list B: this root makes only letters E and F … For a new
  person, …"), and this happens before the passphrase prompt. Verified on j3b: FX4 with
  `--letters B,C,D,G,H` and FX3 with `--letters E,F` both exit 2. Fold J's bare commands passed with
  either plate. The Restoring page covers exit 2; these three texts do not:
  - "Rehearsing the root" *If it fails* (L20274) sends the user to "type the passphrase again", then
    to "A forgotten passphrase", whose route is new plates or a successor.
  - AT28's remedy says "export it again with none and run `create` again", which loops.
  - The successor rehearsal line points to Rehearsing.

  It fails closed and never gives a wrong card. Conditions: (a) a two-root set (not a Guided kit),
  (b) the plates taken out of the order the notes give. Fix: add "If it exits 2 ("this root's mask
  does not list <L>"), that plate is another root's: run the command again with the other root plate"
  to Rehearsing's *If it fails* and to AT28's remedy. This re-grades
  `mr-fold-j2-r1-open-deferred-minors` m2, which stays Minor.
- **M3** [spec] Build impact (3) (L33898) says to read the high bit as "horizon high bit", the note's
  §6.4 field name. With today's `read_bit(r, name)` that prints "the card header ends inside its
  horizon high bit field". §3 *Horizon* and TRACE `w14s1_hdr_horizon_too_small_after_high_bit`
  require "… ends inside its horizon field". The TRACE row would catch it, so the build fails closed.
  Fix: "then the high bit, read under the field name "horizon"".
- **M4** [spec] Run what you print. These W14S1 rows pin a printed command, or flags to run, as text
  only:
  - `w14s1_later_card_line_later_card`: the later-card lines of RA, RS and R3A are never run on a next
    card. RS's line `--root-letters B,D --grown none` needs RN as `--card`, or AT87c refuses D.
  - `w14s1_page_kept_as_lost_root_letters`: `mr lost-or-stolen … --destroyed root --root-letters …`
    with per-root values is run nowhere.
  - `w14s1_at47_line10_root_letters` and `w14s1_gone_seat_why_root_letters`: the command each one
    tells the user to build is not run.

  Fix: one run leg each. Run RS's line on an addendum of RS with `--card <RN>` (exit 0); run R3's
  kept-as-lost command with R3's later-card values (exit 0); run the AT47 and gone-seat reruns as
  filled.
- **M5** [spec] Build impact (10) (L33957) omits two item-1 texts that the toolkit manual quotes
  (mnemonic-toolkit `origin/master` `1291015a`, `45-mr.md`): T3's text at L6977 ("root \<n\>'s chain
  passes index …", now T3g with "grown window"), and "(the chain still walks the whole mask)" at
  L1150, which is false under walk 2b. Fix: add both to (10).
- **M6** [spec] TRACE `w14s1_hdr_cards_unchanged_at_31_or_less` (L7200) leaves its mechanism undecided.
  A cargo test cannot read "its file at `0e99b034`". "Exactly those four files changed" also miscounts:
  the rename removes one file and adds another, and `m4_hdr_vec_horizon_10_refused` changes. Fix: a
  committed list of the sha256 of every other vector file, taken at `0e99b034`, or a scripted gate on
  `git diff --name-status 0e99b034 -- crates/mr-codec/tests/vectors/` that expects exactly one rename
  (floor → 52), one change (horizon 10) and two additions (42, 63).
- **M7** [spec] D12 is not in the spec text, and AT28's "never" claim is false under it. The bare
  union given for a two-root set is read as root 1 (the rules force this), so AT28 prints one
  root-1 command with both roots' letters, which exits 2. TRACE `w14s1_at28_root_off_card_not_named`
  pins that result, while §5e still says "AT28 never names a run that fails as printed" (L22841).
  AT28's remedy then misdirects (M2), and the new card's later-card line records "1 root". It fails
  closed, and G31's "this set has 1 root" is the catch. Conditions: (a) a two-root set, (b) a bare
  union typed against the line (a pre-stage-1 line or journal). Fix: state in §5e that a bare list
  given for a two-root set is read as one root, with G31's count as its catch, and qualify "never"
  with "for the values the later-card line prints".
- **M8** [spec] Every stage-1 pointer names only "the line "later cards …" in the kit notes of this
  set's newest card" (AT34, AT87, AT87c, the pages, the gone seat's <why>). A newest card can lack that
  line: a later card made before stage 1, or a later card whose run left out `--root-letters` after G31
  told it to stop. The user then finds no line to copy. AT34 and AT87 also offer the journal; AT87c
  does not. It fails closed. Conditions: (a) such a newest card, (b) a set made with a root. Fix: add
  "(if that card's notes have none, the newest card's whose notes have one)" to the phrase.

## Nits

- **N1** [spec] §3 *Reserved flags* (L11431) says a pre-stage-1 build refuses a card of horizon 32 or
  more as "malformed: reserved flag set". For 32 … 42 it refuses with HorizonTooSmall on the 5 low
  bits, before it reads the flag (`header.rs:1256-1260`). The note's §6.4 records this.
- **N2** [spec] §3 (L11438) "a valid card of horizon 52": the vector is a header-corpus vector, and
  its preset-0 shape has no epoch axis (as a card it would be `HorizonNoEpochAxis`, `card.rs:1287`).
  Read "a valid header".
- **N3** [spec] §7 `mr child` (L29467) "derives each letter's child": the letters that the "its
  fingerprint is this root's child <M>" fact needs are the mask's, which only Build impact (1)
  decides. Read "each mask letter's child".
- **N4** [spec] `grown`/`grown_probe` with a letter outside B … P, or a window of 0, has no decided
  error (codec only, test probe).
- **N5** [spec] "each item trimmed of spaces": the build's `trim()` drops all whitespace.

## Check 1: create-input table (`mr … --help` and clap definitions at `108b70ed`)

| Printed command or flags (stage-1 text) | Verb's flags today | Stage 1 adds | Required inputs | Verdict |
|---|---|---|---|---|
| T8, root rehearsal line, step 7, Rehearsing 1, Restoring's two plates, successor rehearsal: `mr child --check --network N --letters L,… MR1_CARD` | `--check`, `--network`, `--letters <L,…>` (A-P), positional card: all exist | nothing (text only) | root and passphrase on stdin; `--check` needs a card, given | runs: j3b FX3 `B,C,D,G,H` exit 0, FX4 `E,F` exit 0 (swapped: exit 2, M2) |
| AT28: `… --letters L,… <new card> --card <chain cards>` | `--card` exists; requires `--check` | nothing | as above | ok (TRACE runs RA, R3A) |
| has-no-key tail, step 3, step 2.2: `mr child --network N --letters L,…` (no card) | as above | nothing | root on stdin | ok |
| later-card line → `create`: `--root-letters <v>` (repeated), `--grown none` | `--root-letters <L,…>` once (today: "cannot be used multiple times"; `1:` refused); `--grown`: unknown | repeatable `[N:]L,…`; `--grown <none>` | `--addendum-to`/`--supersedes` (clap requires): the pages give them | ok after build |
| later-card line → `mr lost-or-stolen`: the same flags | `--root-letters` once; `--grown` unknown | both, as above | positional card, `--height`, `--time` | ok after build |
| AT21 option (1), part 1b (AT18, AT47): one `--root-letters <value>` per value | as above | repeatable | — | ok after build |
| AT47's root line: `--root - --root-first-card --seat-map <map>` after the last value | all exist | nothing | — | ok |
| pages: `mr lost-or-stolen MR1_CARD [--destroyed] root --root-letters … --card … --held … --network … --height … --time …` | all exist | per-root values | — | ok (kept-as-lost not run, M4) |
| `create`/`upgrade --horizon 32 … 63` | `--horizon <years>` (today 32 → exit 1, "11 … 31") | range 11 … 63 | — | ok after build |

No missing required input, no unlisted flag, no placeholder that fails to parse. The CAPITALS and
`<[N:]L,…>` are glossed where they print.

## Check 2: case tables (decided cells; the undecided ones are findings)

- **`<n>` and value parser.** `B,D`, `b,d`, ` B , D `, `B,B,D`, `1:B,D`, `15:P` and `1: B,D` are taken.
  `A`, `B,Q`, `0:B`, `01:B`, `16:B`, `+1:B`, `1 :B`, ` 1:B`, `x:B`, `:B`, `1:`, `1:B:D`, `B,,D` and `""`
  are refused with the "give root letters B to P…" reason. `none`, `NONE`, ` none `, `1:none`, `2:None`
  and `x:none` (letters part `none`) get the "a root that made no seat…" reason. `B,none` and
  `1:none,B` get the other reason. All decided (L22341-22359; D1).
- **Cross-value refusals, in order** (L22361-22377). Bare+bare and bare+`1:` → 1. `1:B`+`1:C` and
  `1:B`+`1:B` → 2. `1:B,C`+`2:C` → 3 (lowest letter, two lowest roots). `2:E,F` alone → 4 ("root 1 …,
  1 … 2"). The mixes `B`+`1:C`+`1:D` → 1, `1:B`+`1:C`+`3:B` → 2 and `1:B,C`+`2:C`+`4:E` → 3, all
  pinned. The highest root left out is undetectable, by design (G31). The **placement** is decided
  but cannot be built with the decided types (I1).
- **High bit.** 5 bits v and bit h: y = v + 32h. v ≤ 10 with h = 0 → HorizonTooSmall(y) after both
  parts are read. v ≤ 10 with h = 1 → 32 … 42, valid. 11 … 63 valid. A header that ends after the 5
  bits → "ends inside its horizon field" (M3). Writing 64 → "does not fit 6 bits"; `--horizon 64` →
  exit 1 with §7's text. Set id unchanged, digest changes. A card ≤ 31 is identical.
- **Walk 2b.** Every letter starts at BASE(coin). A key miss and a master miss each spend their
  index. T3g gives "<b+window−1>" under the probe. G18 refuses coin ≥ 2. `--letters D` gives the same D
  as the full mask. Letter A or > 15: N4.
- **Later-card line.** `--root` run → each root's mask letters, the n-th `--root -`. A later run
  given values → those values, one root each; a lone `1:` prints bare. A later run without values,
  and every co-signer or heir kit → no line. After a new-root successor → its new roots only.
  Position: after the block table, before the rehearsal line, AT72 and AT73 (matches
  `kits.rs:3124-3149`).
- **G31.** Every later-card run, after AT87c and AT26b. With values: <N> = number of values, the bare
  list counts 1. Without values: the "none" text. A run AT87c refuses gets no G31; an AT21 run gets
  G31, then exit 1.
- **`--grown`.** `none` in any case and with spaces is taken. `K=D`, `x`, `""` and `none,` are refused
  by the parser. Twice → "names no seed" (after the `--root-letters` refusals). On `create` without a
  later card → clap. On `lost-or-stolen` → taken, no effect.

## Check 3: advice lens (each new or changed advice text followed literally)

Followed: T8, the rehearsal lines, AT28, steps 3 and 7 and 2.2, Restoring (two plates and Later cards),
Rehearsing, AT26b, G31 (both forms), AT87c, the required refusal, AT34, AT87, the gone seat's <why>, AT47
line 10 and the root line, the pages and the journal setup page. On stage-1 kits each one reaches a
runnable command, except the paths in M1 (AT87c's "leave out"), M2 (swapped plates), M7 (bare union)
and M8 (newest card without the line). On kits made before stage 1: a non-root set passes G31's "none"
form. A one-root fold J first card's line (`--root-letters <list>`) runs as printed, with `--grown`
optional in stage 1. A two-root fold J line prints the union (M7). A pre-stage-1 later card has no line
(M8). Every one of these fails closed. Walk 2b invalidates multi-letter roots anyway ("re-make it", RF
L97).

## Check 4: run what you print

Rows that run their printed command with a fixture and an exit code: `w14s1_t8_line_names_letters`,
`_root_rehearsal_line_names_letters`, `_has_no_key_root_tail_letters`, `_proc_first_sitting_step_3`,
`_step_7`, `_proc_refuses_root_step_2_2`, `_proc_restoring_two_root_plates`,
`_proc_restoring_own_letters_only`, `_proc_restoring_later_cards`, `_proc_rehearsing_root_step_1`,
`_at28_per_root`, `_at28_root_off_card_not_named`, `_successor_rehearsal_line_per_root`,
`_part1b_per_value`, `_at21_per_value`, `_later_card_line_root_run`, `_at47_root_line_last_value`,
`_page_root_plate_stolen_step_1`, `_child_walk2b_indexes`, `_create_horizon_range`, and the flag and
refusal rows. Rows that only pin text: `w14s1_later_card_line_later_card`,
`_page_kept_as_lost_root_letters`, `_at47_line10_root_letters`, `_gone_seat_why_root_letters` (M4).
`_page_adding_a_person_step_3`, `_replacing_a_seat_flags`, `_first_steps_root_letters` and
`_journal_setup_flags` pin advice whose flags `_proc_restoring_later_cards` and
`_later_card_line_root_run` run.

## Check 5: vectors

I re-derived the vectors independently with stdlib Python of my own (`/scratch/cache/w14s1-r1/tools/w2b.py`,
`vectors.py`: my own secp256k1, BIP-32 hardened CKD, BIP-39 with the English list checked against
sha256 `2f5eed53…`, BIP-85; `stage1vectors.py` was not read). First I checked it against BIP-85's own
24-word vector (index 0: entropy `ae131e23…`, "puppy ocean …"). It gives:

- FX1 D: 274161 → **274131**. FX3: D 274201 → **274127**, G 274218 → **274138**, H 274231 → **274125**.
  FX3 B, C and FX4 E, F are unchanged.
- Every value the spec prints, checked as "L index `fp`" against each paragraph's text: **0 mismatches,
  0 missing**. That covers the xprv (fp `627ef3a6`) and `abandon ×23 art` (`5436d724`) unit vectors
  (60 values), the {B, D}, {B … H} and {B … P} vectors with their words and fps, coins, dice
  (unchanged: chain = walk 2b), pills {B, D} and {B … H} (`128017c0`, "… beef arm"), `TREZOR`
  (`a80f1dc9`) and the deniability sentence.
- The zero-tail {B, D} chain D is 270094 (the spec's example).
- (15/16)^4096 = 2^−381.4.

## Check 6: deferred minors in touched text (re-graded; none now C or I)

- `mr-fold-j2-r1-open-deferred-minors` m2: AT28 and the rehearsal line are rewritten. A swapped plate
  now exits 2 → merged into M2; stays Minor.
- `mr-fold-j2-spec-r3-deferred-minors` M6: AT87c and AT26b are rewritten, and the contradiction
  remains, now with the per-root dead end → M1; stays Minor.
- `mr-fold-j2-spec-r2-deferred-minors` M6, M7 and the "looping remedy" concern: the texts are
  rewritten. G31 joins M6's stdout class. Minor.
- `mr-fold-j2-spec-r1-deferred-minors` M10/M16: G31 is now a second echo, an improvement. Minor.
- `mr-fold-j2-plan-r1-CF-deferred-minors` M2 (AT26b printed after the prompts): G31 will take the
  same path unless the build prints it first. Minor. Its design concern (the first card's line against
  a new-root successor's) is resolved by "newest card".
- `mr-fold-j2-build-r1-deferred-minors` s4 M2 (the manual's code-span backslashes): the line changed.
  Minor, toolkit.

## Check 7: external protocol facts

Against bitcoin/bips master (fetched 2026-10-27, `/scratch/cache/w14s1-r1/ext/`): BIP-85 L56 (HMAC key
"bip-entropy-from-k", msg k), L115 (24 words: 256 bits), L117 (`m/83696968'/39'/{language}'/{words}'/
{index}'`); BIP-32 L81 (invalid child: next i, < 2^-127), L152 (invalid master); BIP-39 L44-49 (11-bit
groups). Each holds as cited. The pseudo-code's prefix, hardened index, entropy slice, letter and the
order of the miss checks match them, and match my implementation's results.

## Author's D1-D12 (is each the one reading the sources allow?)

D1 yes; the bound 15 follows from disjoint, non-empty masks. D2 yes; the note fixes no order, and the
spec's order is complete but not buildable as typed (I1). D3 yes. D4 yes (note §2.6, "a later card");
the "none" text is the author's. D5 yes; it matches the code's kit order. D6 yes (note L2744: `none`
beside a value is refused). D7 yes (stage map: minus MD39). D8 yes. D9 yes. D10 yes. D11 records the
count, but the twin rule's "same types" binds: see I1. D12 is forced by the note ("the bare … means a
one-root set") but is not written into the spec: M7.

Design concern (ungraded): after a successor replaces every seat of a root, the later-card line keeps
that root's value forever. Every later card must then carry the retired card or meet AT87c. A
"retired root" record would end this (fold J's class, pre-existing).
