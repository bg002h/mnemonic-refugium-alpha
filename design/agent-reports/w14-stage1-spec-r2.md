r2: 0C/1I/1M/4N

# W-14 stage 1 spec, review r2 (mr PR #112, head `e92c35bb`)

Reviewer: Opus, xhigh, independent. Read-only in `/scratch/code/shibboleth/mr-spec-w14-stage1`;
scratch `/scratch/cache/w14s1-r2/`; build `CARGO_TARGET_DIR=/scratch/cache/w14s1-r2-target`
(`cargo build --locked`, `mr 0.1.0-dev (e92c35bb)`). A second scratch build of `0e99b034`
patched by `stage1probe.py b` (`/scratch/cache/w14s1-r2/probeb`, target
`/scratch/cache/w14s1-r2-probeb-target`) ran the stage-1 horizon range. Brief:
`refugium-coordinator/coordinator/briefs/w14-stage1-spec-r2.md`. Settled points not reopened.

**Answer to the one question.** The derivation (walk 2b) and the wire bit are correct. Every
vector the spec prints re-derives exactly from my own implementation. A horizon-31 card is
byte-identical before and after the high bit, and horizons 32 and 63 round-trip with an
unchanged set id. r1's I1 is closed, and fold r1's D1-D6 each hold. I found no wrong card, no
wrong seat binding and no user-facing command that fails as printed. Sonnet still cannot build
it without judgement in one place (I1): three of the 70 RED rows name a fixture run that cannot
produce what they pin.

## Important

### I1 [spec] Three W14S1 RED rows name a fixture run that cannot produce what they pin

In each row below, the expected output contradicts a spec rule that the named run meets, so no
correct build makes the row GREEN. Sonnet must decide whether to change the row's fixture or
the code. For row (a), changing the code to make the row pass as written would remove §3's
no-epoch-axis refusal. An existing test pins that refusal, so the build fails closed, but only
after the implementer meets an undecided point. The likelihood test does not apply: this is
not a user path, and every build hits it.

**(a) `w14s1_create_horizon_range` (TRACE L7201).** The row reads "N's command with
`--horizon 32` and with `--horizon 63`: exit 0, "horizon: 32 years: the heir's default scan
covers" (63 likewise)". N (`fj1_common::n_args`) has the shapes `wsh(multi(2,@0,@1,@2))` and
`…older(52560)…` with `slots none` and no delta, so it has no epoch axis. §3 *Horizon*
(L11407-11408) refuses the flag "on a card with no epoch axis, where there is no e_hi to
move". `app/create.rs:2273-2280` does this after the range check, and
`fj1_succ::fj1_succ_room_takes_fields` (L1383-1388) pins it:
`create_output(&n_args(&["--horizon", "20"]))` exits 1 with "mr: `--horizon`: this card has no
epoch axis, so no e_hi to move (§3)". I measured it on the probe-b build (high bit and range
11 … 63 built):
`mrc.sh 'wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))' --horizon 32` exits 1 with that text.
`mrc.sh '…after(1000000)…' --delta-blocks 52560 --horizon 32` / `63` exit 0, with "horizon: 32
years: the heir's default scan covers epochs 0 … 36" / "… 63 years … 0 … 71". `--horizon 64`
exits 1 with §7's new text. The row's `--horizon 64` and `--horizon 10` legs on N pass, because
both range checks run before the axis check. Its `upgrade` leg names no fixture.
Fix text (the Rule cell): "`m13a_common::Cr::new(m13a_common::OH)` with `--delta-blocks 52560`
(`m13a_create_core`'s `oh()`, a first card with an epoch axis) and `--horizon 32`, and with
`--horizon 63`: exit 0, "horizon: 32 years: the heir's default scan covers" (63 likewise), the
card decoding with that horizon and the same set id as with `--horizon 31`; with `--horizon
64`: exit 1, stderr "mr: `--horizon 64`: the horizon field holds 11 … 63 years (§3)"; with
`--horizon 10`: today's text, exit 1; N's command (no epoch axis) with `--horizon 32`: exit 1,
"mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)";
`m13b_upgrade_flag_horizon`'s `upgrade` run with `--horizon 64` in place of `12`: exit 1, the
same range text".

**(b) `w14s1_gone_seat_why_root_letters` (TRACE L7240).** The row reads
"`fj3_destroyed_root_letters_rerun`'s run: the gone seat's <why> ends so". That run is
`fj3_destroyed_root_letters_clause`'s command *with `--root-letters B,D` appended* (TRACE L7008),
and it pins "no line holds "counted as gone"". The run leaves no gone seat, so it prints no
<why>. The clause also prints only "when this run was given no `--root-letters`" (spec L23795).
Fix text: "`fj3_destroyed_root_letters_clause`'s run (RN, `--destroyed ms1@1 --destroyed
signer@1 --held none`, no `--root-letters`): the gone seat's <why> ends so. Run what you print:
that run with RN's later-card values (`--root-letters B,D`) added: exit 0, no line holds
"counted as gone" (as `fj3_destroyed_root_letters_rerun`)".

**(c) `w14s1_at47_line10_root_letters` (TRACE L7241).** The row reads
"`fj3_at47_part1b_without_root`'s run: line 10 prints so". That run is "RN, `@0 --root-letters
B,D --held @0`" (TRACE L6972). Line 10 prints only "when this run was not given
`--root-letters`" (spec L24038). The test asserts that line 10 is absent: `fj3_at47.rs:373`
("No line 10 (the run was given `--root-letters`)") and `:391` `lacks(&out(&o), S_HINT_LIT)`.
Fix text: "`fj3_at47_text_carry_over`'s run (N, `ms1@2 --held @0`, no `--root-letters`) and RN,
`@0 --held @0` (no `--root-letters`): line 10 prints so. Run what you print: RN's command with
RN's later-card values (`--root-letters B,D`) added after `--no-other-addenda`, filled as
`fj3_at47_part1b_without_root` fills its own: exit 0, stdout holds AT28".

## Minor

- **M1** [spec] Many refusal and flag rows say "<fixture>'s command with X" where X must *replace*
  the fixture's own `--root-letters` values, and the block does not say so. The fixtures' helpers
  append extras after their own `--root-letters` (`fj2_common::ra_args` L238-264 appends `extra`
  after `--root-letters B,D`). Read as an append, `w14s1_flag_root_letters_values` "RA's command
  with `1:B,D`" gives rule 1, not exit 0. `w14s1_grown_twice_refused`'s CLI leg "with
  `--root-letters 1:B --root-letters 1:B` as well" gives rule 1, not rule 2.
  `w14s1_root_letters_letter_in_two_roots_refused` "R3A's command with `1:B,C,D,G,H
  --root-letters 2:E,F,G`" gives rule 2, not rule 3. The expected outputs disambiguate, and a
  wrong reading fails the row, so the build fails closed. Conditions: an implementer reuses the
  appending helpers, and does not infer the replacement from the expected text. Fix (block
  preamble, after the fixtures): "In a row, "<fixture>'s command with `--root-letters` X" (or
  "with X" in a row about `--root-letters` values) gives X *in place of* the fixture's own
  `--root-letters` values; any other flag a row names is added."

## Nits

- **N1** [spec] Build impact (1) (spec L33893) lists the test helpers that call `chain` and omits
  `crates/mr-cli/tests/fi3_root_child.rs`. Its `links()` (L159-166) calls `chain`, which (1)
  removes. The compile catches it.
- **N2** [spec] `w14s1_at47_root_line_last_value` (TRACE L7242) says "filled as
  `fj3_at47_root_line` fills it". That row only pins text. The fill is
  `fj3_at47_root_line_runs`'s (TRACE L6971: KEY R.C0r1/R.E1r1, stdin `root_with_letters("CE")`).
- **N3** [spec] `w14s1_hdr_no_floor_refusal` (TRACE L7198) says "canonical rule 1 refuses only both
  link flags". Rule 1 still refuses three other flag pairs (spec L11191-11195). Read "canonical
  rule 1 no longer names the floor flag".
- **N4** [spec] "The first sitting"'s *Worked example* (spec L19708) still prints a bare `mr child
  --network mainnet`, next to step 3's new `--letters LETTERS` form. It is not a check, so it
  passes nothing falsely. It reads as the old form.

## r1 I1: closed

Build impact (6) and (9) (L33925-33956, L33974-33982) now type `CreateArgs`/`CreateRequest`
as parsed: `root_letters: Vec<(Option<usize>, BTreeSet<u8>)>` and `grown: Vec<GrownValue>`.
The required refusal runs on `is_empty()`. Refusals 1-4 and then the `--grown` repeat run in
`rootrun::step1` after T25 and before T2. `RootLetters` is built only for the readers, and
`lost-or-stolen` runs the same function in mr-cli. Both TRACE rows gain library legs. A
**clap 4.6.7 re-check** (`/scratch/cache/w14s1-r2/clapprobe`, my own probe, offline) gave:
- `--root-letters B,D --root-letters B,D --root-letters 1:E` → 3 entries
  `[(None,{1,3}),(None,{1,3}),(Some(1),{4})]`.
- `--grown none --grown " NONE "` → `[None, None]`.
- Either flag without `--addendum-to`/`--supersedes` → `MissingRequiredArgument`.
- `--grown K=D`, `--grown ""`, `--root-letters ""` and `1:none` → `ValueValidation`. `mr`'s
  `arg_position` finds an empty value after its flag, so "at position <p>" prints.
- Help prints `--root-letters <[N:]L,…>` and `--grown <none>`.

`step1` is the first call of `app::create::run` (`create.rs:1505`), so `api::create` with
`ScriptedIo::new("")` reaches the refusals. `CreateRequest` has a hand `Default`
(`request.rs:200`).

## Fold r1's D1-D6 (each the one reading the sources allow; none breaks anything)

- D1 yes. `chain_text` already holds `parse_root_letters` and the texts, and one function stops
  two verbs drifting. (Prose nit: (6) says `RootLetters` is built "only after" the `--grown`
  repeat, while `chain_text::root_letters` builds it with refusals 1-4. Building is pure, so
  nothing observable differs.)
- D2 yes. §5e step 1 is "(usage)" and T2 exits 1. `step1`'s `if !first { return Ok(()) }`
  (`rootrun.rs:155`) would skip addendum runs otherwise. The T25 and required-refusal
  conditions are unchanged.
- D3 yes. `prelude` (`chainrun.rs:611`) is the only codec reader of `a.root_letters` besides
  `rootrun.rs:164`, grepped.
- D4 yes. Today's `lost.rs:168` already borrows.
- D5 yes (`upgrade.rs:272`).
- D6 yes. The block stays at 70 rows (counted: 70, none duplicated).

## Author's D1-D12

D1-D10 yes, as r1 graded (each is written into the spec text). D11 was superseded by fold r1
(now `Vec<GrownValue>`). D12 is forced by "the bare … means a one-root set" and is r1 M7,
deferred.

## Check 1: create-input table (`mr … --help`, clap definitions at `e92c35bb`)

| Printed command or flags | Flags today | Stage 1 adds | Required inputs | Verdict |
|---|---|---|---|---|
| T8, root rehearsal, steps 7 and 2.2, Rehearsing 1, Restoring (two plates): `mr child --check --network N --letters L,… MR1_CARD` | `--check`, `--network`, `--letters <L,…>` (A-P), positional | none | root and passphrase on stdin; `--check` needs a card | runs: j3b FX3 `B,C,D,G,H` exit 0, FX4 with it exit 2 (AT20); j1 FX1 `B,D` exit 0 |
| AT28: `… --letters <root n's> <new card> --card <chain>` | `--card` (needs `--check`) | none | as above | ok |
| has-no-key tail, step 3: `mr child --network N --letters L` (no card) | as above | none | root on stdin | ok: FX1 `--letters D` exit 0, one block |
| later-card line → `create`: `--root-letters <v>` ×N `--grown none` | `--root-letters` once; `--grown` unknown | repeatable `[N:]L,…`; `--grown <none>` | `--addendum-to`/`--supersedes` (group) | ok after build (clap probe) |
| later-card line → `mr lost-or-stolen` | `--root-letters` once | both | positional, `--height`, `--time` | ok after build |
| AT21 (1), part 1b (AT18, AT47): one `--root-letters <value>` per value | once | repeatable | — | ok |
| AT47 root line: `--root - --root-first-card --seat-map <map>` after the last value | exist | none | new root on stdin | ok |
| pages: `mr lost-or-stolen MR1_CARD [--destroyed] root --root-letters … --card … --held … --network … --height … --time …` | exist | per-root values | — | ok |
| `create`/`upgrade --horizon 32 … 63` | `--horizon <years>` | range 11 … 63 | an epoch axis on a first card | ok (probe-b: after() card exit 0; I1(a) is the TRACE side) |

No missing required input, no flag that does not exist, and no placeholder that does not parse
in any printed text.

## Check 2: case tables (decided cells; undecided ones are findings)

- **Value parser.** Taken: `B,D`, `b,d`, ` B , D `, `B,B,D`, `1:B,D`, `15:P`, `1: B,D`. Reason
  "give root letters B to P…": `A`, `B,Q`, `0:B`, `01:B`, `16:B`, `+1:B`, `1 :B`, ` 1:B`, `:B`,
  `1:`, `1:B:D`, `B,,D`, `""`. Reason "a root that made no seat…": `none`, `NONE`, ` none `,
  `1:none`, `2:None`, `x:none` (letters part `none`). L22341-22359.
- **Refusals, in order** (L22361-22377). Bare + bare or bare + `<n>:` → 1. Equal or unequal
  repeated `<n>` → 2 (lowest). Shared letter → 3 (lowest letter, two lowest roots). Gap → 4
  (lowest missing, highest given). Mixed cases fall to the first rule that applies (checked
  against the TRACE rows' three mixes). A dropped highest root is undetectable (G31, by
  design).
- **Placement.** Usage, step 1, after T25/T14/T16 and the required refusal, before T2. Then the
  `--grown` repeat (Build impact (6)). On `lost-or-stolen`: between the parser and step 2.
- **High bit.** y = low5 + 32·h. 0 … 10 with h = 0 → HorizonTooSmall(y) after both parts. 32 …
  42 → valid. A header that ends after low5 → "ends inside its horizon field" (r1 M3, deferred).
  Write 64 → "does not fit 6 bits". `--horizon 64` → exit 1, §7 text. ≤ 31 is byte-identical
  (measured: set id `b544c2cf5cc2b75f`, digest `0ec917d8bab349ab` on both builds). 32/63 set id
  is unchanged.
- **Walk 2b.** Every letter starts at BASE(coin). A miss spends its index. T3g reads
  <b+window−1> under the probe. G18 is codec-only. `--letters D` gives the same D as the full
  mask. A letter outside B…P is r1 N4.
- **Later-card line.** A `--root` run → each root's mask letters. A later run given values → one
  root per value; a lone `1:` prints bare. Otherwise no line. Position is decided (D5).
- **G31.** Every later-card run, after AT87c and AT26b. <N> = number of values (bare counts 1).
  Without values → "none" text. It changes no exit code.
- **`--grown`.** `none` in any case and with spaces → taken. Anything else → parser. Twice →
  repeat text. On `create` without a later card → clap.

## Check 3: advice lens

I followed every new or changed text literally: T8, the rehearsal lines, AT28, steps 3, 7 and
2.2, Restoring (two plates, *Later cards*), Rehearsing, AT26b, both G31 forms, AT87c, the
required refusal, AT34, AT87, the gone seat's <why>, AT47 line 10 and its root line, the pages,
and the journal setup page. On stage-1 kits each one reaches a runnable command, except r1's
deferred M1, M2, M7 and M8 paths, and each of those fails closed. On kits made before stage 1,
I agree with r1: the fold J one-root line runs as printed, a two-root union is M7, and walk 2b
re-makes multi-letter roots anyway (RF L97). A new path I walked: `--root-letters` copied onto a
set made without a root. AT28 now asks for a root plate the holder lacks, so it fails closed.
The new card's later-card line then records "1 root", which widens
`mr-fold-j2-spec-r2-deferred-minors` M7 (Check 6).

## Check 4: run what you print

Rows that run their command with a fixture and an exit code: the 20 r1 listed, plus the two
rows fold r1 extended with library legs. Rows that only pin text: r1 M4's four, of which two
also name the wrong run (I1 (b), (c)). Also text-only: `_page_adding_a_person_step_3`,
`_page_replacing_a_seat_flags`, `_page_first_steps_root_letters`,
`_page_kept_as_lost_root_letters` and `_page_journal_setup_flags`. Their flags are run by
`_proc_restoring_later_cards`, `_later_card_line_root_run` and
`_page_root_plate_stolen_step_1`. `_create_horizon_range` runs, but on the wrong fixture (I1 (a)).

## Check 5: vectors (independent of `stage1vectors.py`, which I read only afterwards)

My own stdlib Python (`/scratch/cache/w14s1-r2/tools/w2b.py`, `vectors.py`) has its own
secp256k1, BIP-32 hardened CKD, BIP-39 and BIP-85. The English list is fetched from
bitcoin/bips and checked as sha256 `2f5eed53…dbda`. I grounded it on BIP-85's 24-word vector
(entropy `ae131e23…f37f`, "puppy ocean …"). It reproduces today's `mr child` (FX1 fp `6e47ee8e`,
the D words at 274161).
- **FX1 D: 274161 → 274131** (`fef1645d`). **FX3: D 274201 → 274127, G 274218 → 274138, H 274231 →
  274125.** FX3 B 274144 and C 274195 are unchanged, as are FX4 E 274128 and F 274152. Each
  matches `w14s1_child_walk2b_indexes`.
- I extracted every "L index `fp`" triple from spec L14590-15340 by script: **138 triples, 0
  mismatches**. That is xprv 30, art 30, {B,D} 4, {B…H} 14, {B…P} 30, coins 4, dice 4, pills 4,
  pills {B…H} 14 and TREZOR 4. The roots' words and fps match too: `e99e4776`, `35086045`,
  `919d98ca`, `67db4865`, `432124d8`, `a80f1dc9`, `7a39df0e`, `128017c0`.
- The zero-tail {B,D} D: chain 270094, walk 2b 270045. Dice D equals the chain value on both
  coins. The deniability sentence (B 270036, D 270028 with TREZOR) holds.
- T3g row: xprv coin 0, the max index is K 270076, so a window of 49 finds all and 48 refuses K
  at 270075. Coin 1 B is at 274141, so a window of 1 refuses B. (15/16)^4096 = 2^−381.4.

## Check 6: deferred minors in touched text (re-graded; none now C or I)

- `w14-stage1-spec-r1-deferred-minors` M1-M8, N1-N5: fold r1 changed none of their texts (its
  diff touches Build impact (6), (9) and two TRACE rows only). They stay as filed.
- r1's six re-grades stand: `mr-fold-j2-r1-open` m2, `-spec-r3` M6, `-spec-r2` M6, `-spec-r1`
  M10/M16, `-plan-r1-CF` M2 and `-build-r1` s4 M2 are all Minor.
- `mr-fold-j2-spec-r2-deferred-minors` **M7** (`--root-letters` typed on a set made without a
  root). Stage 1 now also prints the later-card line on that card ("this set has 1 root …"), so
  the slip propagates to later kits. It still fails closed: AT28's check cannot pass without a
  root plate, and G31 and AT87c still run. Conditions: (a) a set without a root, (b) root values
  copied from another set, (c) AT28's unpassable check engraved past. **Stays Minor.**
- `mr-codec-api-spec-r1` N-2 (`CreateRequest::default()`): untouched (the hand `Default` gains
  two empty fields). Minor.

## Check 7: external protocol facts

Checked against bitcoin/bips master, fetched 2026-10-27 to `/scratch/cache/w14s1-r2/ext/`:
- BIP-85 L56: HMAC-SHA512, key "bip-entropy-from-k", msg k.
- BIP-85 L115: 24 words take the first 256 bits.
- BIP-85 L117: `m/83696968'/39'/{language}'/{words}'/{index}'`.
- BIP-32 L81: an invalid child means "proceed with the next value for i", probability < 2^-127.
- BIP-32 L152: an invalid master.
- BIP-39 L44-49: 11-bit groups, so the letter is `ent[0] >> 4`.

Each holds as the spec cites it, and the pseudo-code (L14644-14662) matches them and my
implementation step for step.

## Not covered

I did not build the stage-1 per-root logic (nothing exists to build), and I did not run the
whole suite. Probe b was built only to measure the horizon range. Wording style was not
reviewed.

Design concern (ungraded): a TRACE row that names another row's fixture run inherits that
run's flags, and nothing checks that those flags meet the new row's precondition (given or not
given `--root-letters`, an epoch axis). A script that resolves each named run to its row and
checks those flags would have caught I1, and PR #110's `trace-runs-check.py` does not cover it.
