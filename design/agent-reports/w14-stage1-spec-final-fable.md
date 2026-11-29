final: 0C/0I/1M/0N

# W-14 stage 1 spec, FINAL review (Fable, max): mr PR #112, head `07f0fa90`

Reviewer: Fable 5.1, max effort, independent. Brief: coordinator
`briefs/w14-stage1-spec-final-fable.md`. Read-only in
`/scratch/code/shibboleth/mr-spec-w14-stage1` (`spec/w14-stage1`, `07f0fa90`; `git status`
clean for tracked files after every step; `crates/` is byte-identical to `0e99b034`).
Builds: the head (`CARGO_TARGET_DIR=/scratch/cache/w14s1-final-target`, `mr 0.1.0-dev
(07f0fa90)`); scratch under `/scratch/cache/w14s1-final/`: `head-a` and `head-b` (shared
clones of `07f0fa90` patched by `stage1probe.py a` and `b`, targets `-target-ha`, `-target-hb`),
`at-4fc748a6`, `at-77f65997`, `at-9f1fdba0` (the re-capture clones, targets `-target-a1..a3`),
`indep.py` (my own derivation), `recap.sh`, `horizon.sh`, `childruns.sh`, logs `*.log`,
`indep.out`. Python as `python3 -I`. Settled points were not reopened; the note was not audited.

**Answer to the one question.** No Critical and no Important is left. The derivation and the
wire bit are right: every one of the 138 "letter index fingerprint" triples §5c publishes
re-derives from my own stdlib implementation (secp256k1, RIPEMD-160, BIP-32 hardened CKD,
BIP-39, BIP-85; grounded on BIP-85's own 12- and 24-word vectors; `stage1vectors.py` not
reused), and so do the fixture pins the TRACE rows carry; the 6-bit horizon field round-trips
11 … 63 in the ruled bit order on a probe-b build, keeps every card of 31 or less byte-identical,
keeps the set id and changes the digest. Fold r4's re-capture procedure runs exactly as the spec
prints it, reproduces all four pinned SHA-256s from fresh clones, and with `stage1rebase.py`'s
18 values the four guards pass. Every printed command runs with its flags at the head (the
stage-1 flags marked as such), and every advice text I followed reaches a runnable command or
a closed refusal, on stage-1 kits and on kits made before stage 1. One Minor: a measured test
list in §11.1 and TRACE is short by one test (M1); Build impact (6)'s own step fixes that test
without any decision, so a Sonnet implementer is not stopped by it.

## Minor

### M1 [spec] §11.1 *Vectors and tests that change* and TRACE *Rows stage 1 changes* omit `fj3_proc_page_kept_as_lost`, which the stage-1 text fails

- **Where.** Spec §11.1, the paragraph "(measured, never counted by hand: … 21, 7 and 74 tests
  fail, 98 distinct, 95 of them TRACE rows)" and its list "The tests that pin a text of items 3
  to 6 (74, probe `c`)"; TRACE *Rows stage 1 changes*, its intro and list (c) "(73 rows)";
  `design/w14-tools/stage1probe.py` L12-13 and its "What it does not cover".
- **Failure scenario.** Probe c marks each stage-1 text where the code prints it, so a test
  fails only where the frozen code text held a phrase to mark. The page "A lost item, kept as
  lost" had no such phrase: its frozen command line `mr lost-or-stolen MR1_CARD --destroyed root
  --root-letters LETTERS …` carried no gloss, and stage 1 adds one (W14S1-W45). `fj3_proc_page_kept_as_lost`
  (`crates/mr-cli/tests/fj3_pages.rs:181`) compares that page's five paragraphs with the spec
  text read at test time, so it passes under probe c on `0e99b034` and fails on this PR's text.
  A plan that takes the lists as the complete set of tests the build touches is short by one;
  the first RED run of the build shows an unlisted failure.
- **Reproduced.** One run of the whole suite at the unpatched head (`cargo nextest run --locked
  --workspace --no-fail-fast`, log `head-plain-run.log`): 4,229 run, 12 failed, all twelve the
  page and help tests that read the spec; eleven are in list (c), `fj3_proc_page_kept_as_lost`
  is in none of (a), (b), (c). The same twelve fail on `head-a` (probe a) beside the 17
  non-guard tests of list (a) (29 in all). In `head-a`, Build impact (6)'s regeneration alone
  (`python3 -I scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md
  crates/mr-codec/src/fold_j_pages.in`, 41 lines changed) makes it and the other seven page
  tests pass (8/8).
- **Why Minor.** It fails closed (a red test at RED, green after a step the spec already
  prescribes, with no decision between two outcomes); no printed command fails as printed; and
  the path needs (1) the lists read as exhaustive before item 6 is applied and (2) a reader who
  then treats the unlisted failure as a defect of their own build. The runs-lint counts are
  unaffected: the row is "printed" in `scripts/trace-runs-rows.txt` (L267) with no allowlist
  entry (its test already runs its printed command), so FOLLOWUP
  `w14s1-runs-changed-allowlisted-rows`' 29 stands.
- **Fix text.** In §11.1's measured paragraph, after "21, 7 and 74 tests fail": ", and one more
  test, `fj3_pages`'s `fj3_proc_page_kept_as_lost`, fails on the stage-1 text alone (its page's
  frozen text held no phrase for probe c to mark, and it reads the spec at test time; measured by
  one run of the suite at this PR's head: 12 fail, the 11 page and help tests of list (c) and
  this one)"; "98 distinct, 95 of them TRACE rows" reads "99 distinct, 96 of them TRACE rows";
  in list (c) add "`fj3_proc_page_kept_as_lost`" to `fj3_pages`'s names and "(74, probe `c`)"
  reads "(75: 74 by probe `c`, and `fj3_proc_page_kept_as_lost`)". TRACE's intro and list (c)
  the same ("(73 rows)" → "(74 rows)"). `stage1probe.py` L12-13 and its "What it does not
  cover": "(c) marks only phrases the frozen code text holds; a page whose frozen text had no
  such phrase (`a-lost-item-kept-as-lost`) is found by running the suite at the spec's head". No
  Build impact item changes: item 6 regenerates the page, item 11's "the tests listed above"
  then names it.

## 1. The irreversible parts

**Walk 2b (own derivation, `indep.py`, 6.3 s).** Grounding: BIP-85's 12-word vector
(`6250b68d…`) and 24-word vector (`ae131e23…`, "puppy ocean match …") reproduce; the test xprv's
fingerprint is `627ef3a6`. Every root rebuilt from its §5c definition (mask bits 4-18, tail bits
19-255; coins `01`×118+`0`; dice SHA-256 of `123456`×16+`123` >> 19; pills the list's first 22
words >> 5; the published entropy prefixes `0a000aaa`, `0a000ab1…`, `0a000000…` and the words'
first and last word checked) gives the published master fingerprints `5436d724`, `e99e4776`,
`35086045`, `919d98ca`, `67db4865`, `432124d8`, `a80f1dc9`, `7a39df0e`, `128017c0`. Then, for
each root, coin and letter, the first index from BASE(coin) whose child has the letter and a
valid master: **138 triples, every one found verbatim in §5c's text, 0 mismatches** (xprv 30,
art 30, {B,D} 4, {B…H} 14, {B…P} 30, coins 4, dice 4, pills 4, pills {B…H} 14, TREZOR 4).
Also: the zero-tail {B,D} root's D is 270094 by fold I's chain (search after B's 270081) and
270045 by walk 2b, as §5c's example says; its next D after 270045 is 270058; dice's chain values
equal walk 2b's on both coins (B 270035, D 270052; 274127, 274162); xprv coin 0's last index is
K 270076 (row 5's windows 49/48) and index 274124 has letter A (coin 1, window 1 refuses B);
the fixture roots: FX1 D 274131 `fef1645d` (chain 274161), FX3 B 274144, C 274195 (unchanged),
D 274127, G 274138, H 274125 (chain 274201, 274218, 274231), FX4 E 274128, F 274152 (unchanged):
each as TRACE row 21 pins. Index range: BASE(0) 270,028 … 274,123, BASE(1) 274,124 … 278,219,
disjoint, below 2³¹ hardened, outside 0 … 15 and 16 … 4,111. Coins: `root::coin` is
`Network::coin_type()`, 0 or 1 for the four networks; G18 is codec-only and its text is W2.
Collision: one index has one letter, so two letters of one root never share a child; two roots
have disjoint masks (T11m's "two roots never make one letter"). The pseudo-code's miss order (k
invalid, letter, master invalid) is `chain_probe`'s (`bip85.rs:213-247`), run with a one-letter
mask, as the note says. Cost and (15/16)^4096 = 2^−381.4 hold.

**The high bit (probe b, `head-b`; `w14probe.rs` run with `--no-capture`, and `horizon.sh`).**
Encode y = 11 … 63 writes, after the 8 card flags, `y & 31` in 5 bits then `y >> 5` in 1 bit
(every y checked), and decodes back to y; y = 64 is refused "cannot write the header: horizon 64
does not fit 6 bits"; y = 10 `HorizonTooSmall`. Decode: (low 20, high 1) → 52, (10, 1) → 42,
(31, 1) → 63, (0, 1) → 32, (11, 0) → 11, (31, 0) → 31; (10, 0) and (0, 0) refused with the
"absent means 10" text (probe b keeps its "11 to 31" tail). Row 15's named inputs: a 3-symbol
header with only the horizon flag set gives "the card header ends inside its horizon field" for
each of 4-bit contents 0, 5, 10, 15; a 4-symbol header, 5 low bits 10, next four bits 0, gives
"a horizon of 10 years is refused: …" (and with the high bit 1, horizon 42 then "ends inside its
shape flags field": the next field, as the rule says). `create` on a block axis
(`mrc.sh … --delta-blocks 52560`): `--horizon 10` exit 1 (today's text); 31, 32, 42, 63 exit 0,
"horizon: <y> years: the heir's default scan covers epochs 0 … 35/36/47/71", one set id
`2e3921da3f4fce84` for all four, digests `3f462e8c…`, `490a1ed7…`, `58e4e5ce…`, and `mr decode`
reads 31, 32, 63 back; `--horizon 64` exit 1 "mr: `--horizon 64`: the horizon field holds 11 … 63
years (§3)" (W4); a card with no epoch axis and `--horizon 32`: exit 1, the no-axis text.
Downstream arithmetic (`guard.rs` `horizon_blocks`/`horizon_seconds`, i128; `u32::from(u8)`
everywhere) holds 63. Cards made before stage 1 (horizon ≤ 31, flag 0) have the same bits; the
old build refuses a card of 32 … 63 (fails closed). The set id omits the whole field
(`SET_ID_CLEARED_FLAGS`, `h.horizon.filter(|_| card)`), so "set ids unchanged" (Q4) holds.

## 2. Fold r4's new text and tool (run as printed)

Per base, exactly §11.1's lines (`recap.sh`): `git clone --shared --no-checkout <this repo>
<dir>` (from the worktree: works), `checkout --detach <commit>`, `stage1probe.py a` ("probe a
applied"), `<VAR>=1 CARGO_TARGET_DIR=… cargo nextest run --locked -p mr-cli --run-ignored all -E
'test(/(^|::)<test>$/)'` ("1 test run: 1 passed" each). The files written: at `4fc748a6`
`fj1_base/runs.json` `6a276545…4879` and `cards.json` `df7dda22…ebe`; at `77f65997`
`fj2_base/runs.json` `b7225955…994a`; at `9f1fdba0` `fj3_base/kits.json` `d06519e5…9786`: each
equal to the spec's and `stage1rebase.py`'s pin. At the head the four files are the fold J
bases, and `fj1_guard.rs` holds each old value exactly as often as `VALUES` lists (18 values,
new ones 0 times). Copied into `head-a`, `python3 -I design/w14-tools/stage1rebase.py` prints
"stage1rebase: 4 bases match; fj1_guard.rs: 18 values walk 2b's" (32 lines changed), and a
second run prints the same and changes nothing. One run of the whole suite on `head-a`: 4,229
run, 29 failed, 4,200 passed; **the four guards pass**
(`fj1_first_card_bytes_unchanged`, `fj1_first_card_outputs_gain_only_j1_lines`,
`fj2_root_outputs_gain_only_j2_lines`, `fj3_kit_outputs_gain_only_j3_lines`); the 29 are the 17
other tests of list (a), all of them, plus the 12 spec-reading tests of M1.

## 3. Run what you print (head `mr`, `--help` and clap; stage-1 flags marked)

| Printed command (where) | At the head | Stage 1 adds | Measured |
|---|---|---|---|
| T8, root rehearsal line, "First sitting" 7, Rehearsing 1, Restoring (two plates): `mr child --check --network N --letters L,… MR1_CARD` | `--check` (requires a card), `--network`, `--letters <L,…>` (A … P, either case, one comma value), positional | text only | j1/FX1 `B,D` exit 0; j3b/FX3 `B,C,D,G,H` exit 0; j3b/FX4 `E,F` exit 0; FX4 with `B,C,D,G,H` exit 2 AT20 "does not list B"; FX3 with `B,C,D,E,F,G,H` exit 2 "does not list E"; j3b/FX1 `B,D` exit 1 (T23); `--check` without a card: clap, exit 2 |
| AT28 per root: `… --letters <root n's> <new card> --card <chain>` | `--card <mr1>` requires `--check` and a card | one command per root | j1/FX1 `--letters B,D --card <j1>`: exit 0, "letter B: matched", "letter D: matched" |
| successor rehearsal line per root (no `--card`) | as T8 | per root | as T8's runs |
| "has no key" tail, "First sitting" 3, step 2.2: `mr child --network N --letters L` | as above, no card | text only | FX1 `--letters D`: exit 0, D's block only under the no-card heading; `mr root --letters <L,…>` takes the same comma list (step 3's "LETTERS as at step 2") |
| J11 / Restoring 2: `mr child --network N --letters <own> MR1_CARD` | as above | text only | j1/FX1 `--letters B`: exit 0, B's words only |
| later-card line → `create`: `--root-letters <v>` ×N `--grown none` | `--root-letters <L,…>` once (`1:B,D` → parser text; twice → "cannot be used multiple times"), `requires` the later-card group (a first card: "required arguments … <--addendum-to <mr1>\|--supersedes <mr1>>", exit 2); `--grown` unknown | repeatable `[N:]L,…`; `--grown <none>` | ok after build (r2/r3's clap probe) |
| later-card line → `mr lost-or-stolen` | `--root-letters` once; `--grown` unknown | both | `<j1> root --held @0 --root-letters B,D --network testnet --height … --time …`: exit 0; `+ --grown none`: exit 2 "unexpected argument" (new); `1:B,D`: parser text (new) |
| part 1b, AT21 (1), AT47 part 1b and root line | `--root-letters` once; `--root - --root-first-card --seat-map` exist | per value | ok |
| pages: `mr lost-or-stolen MR1_CARD [--destroyed] root --root-letters … --card … --held … --network … --height H --time T` | all exist | per-root values | ok (`--held` stops at the next flag) |
| `create`/`upgrade --horizon 32 … 63` | `--horizon <years>` (help "11 … 31") | range, text, help | probe b above |
| `mr procedure <page>` for the ten pages the rows name | all ten exist | text | each exit 0 |

No missing required input, no flag that does not exist and is not marked new, no placeholder
that cannot be parsed. `--letters` restricts the check (j1/FX1 `--letters B`: exit 0 with D
unchecked), so T8's "exits 0 only when every letter of `--letters` matches its seat" is exactly
today's rule, and every printed `--letters` lists all of its root's seats' letters.

**Case tables** (every cell decided; the texts W1-W46 verified in the spec by the author's
check, and the ones I ran above are today's). Value parser: taken `B,D`, `b,d`, ` B , D `,
`B,B,D`, `1:B,D`, `1: B`, `15:P`; general reason `A`, `B,Q`, `B,`, `,B`, `""`, `0:B`, `01:B`,
`+1:B`, `16:B`, ` 1:B`, `1 :B`, `:B`, `1:`, `x:B`, `1:B:D`, `none:B`; none reason `none`,
`NONE`, ` none `, `1:none`, `2:None`, `16:none`. Cross-value: rule 1 (bare twice or bare beside
`<n>:`), 2 (one <n> twice, lowest), 3 (a letter in two values: lowest letter, two lowest roots),
4 (a skipped number: lowest missing, highest given), the first that applies; placement after
T25/T14/T16 and the required refusal, before T2, on every run (D2 of fold r1, confirmed against
`rootrun::step1`'s early return); on `lost-or-stolen` between the parser and step 2; then the
`--grown` repeat. Later-card line: a `--root` run (each root's mask letters), a later run given
values (one root per value; a lone `1:` bare), no other run; after the block table, before the
successor's rehearsal line. G31: every later-card run, after AT87c and AT26b, both forms. `--grown`:
`none` in any case, spaces ignored; any other value the parser's; twice the usage text; on
`create` only with the group. Horizon: as section 1.

## 4. Advice lens (each new or changed text followed literally)

On stage-1 kits (RN, RA, RS, RNR, R3, R3A, R3S as TRACE defines them): T8 and the root
rehearsal line (per root; the hot seat's letter is never a mask letter, so "other than the hot
seat" cannot change `--letters`); the "has no key" tail; "The first sitting" 3 and 7 (two roots:
each plate with its own T8 line's LETTERS; the wrong plate exits 2 before the passphrase
prompt); 2.2; Restoring (own letters only; two plates; exit 2 and exit 1 branches; *Later
cards*); Rehearsing (LETTERS from the first card's or the successor's rehearsal line; an
addendum's kit has none, as fold J); the parser's two reasons; rules 1-4; the required refusal;
AT87c (after R3S, E and F are found only with R3 given, which "Adding a person" step 3 and
`--no-other-retired-cards` give); AT26b; G31 (both forms); the later-card line (R3S keeps
`2:E,F`); `--grown`; AT28 (a root with no letter on the new card is not named: R3S); the
successor's rehearsal line (R3S root 1; RS `--letters B`); AT21 (1) and (2); part 1b and AT47's
root line (after the last value); AT34, AT87, the gone seat's <why>, line 10; the five pages and
the journal's setup page; the horizon texts. Each reaches a runnable command or a closed
refusal; the deferred paths (r1 M1 "leave <L> out", M2 swapped plates, M7 bare union, M8 a
newest card without the line) each fail closed. **Kits made before stage 1** (none real, RF
L97): a one-letter root's card is valid under walk 2b and its bare T8 and rehearsal lines still
run (no `--letters` = every mask letter); a root of two or more letters fails `mr child --check`
on its later letters with exit 1 and prints no words for them (never a wrong seed silently;
without a card the words print under the "not checked against any card" heading, as today); the
old later-card line `--root-letters <list>` runs on `create` and `lost-or-stolen` in stage 1
(`--grown` optional); a two-root union is r1 M7; a horizon ≥ 32 card cannot exist. No text can
give a wrong card, a wrong seat binding or an unrunnable command.

## 5. Sonnet-proof

Checked every point the brief names: mechanism (walk 2b's loop, the header's two reads under
"horizon", the re-capture clones and `stage1rebase.py`, the RPI copy in place, the pages'
regeneration), files and names (`grown`, `grown_probe`, `GROWN_BASE`, `GROWN_WINDOW`,
`GrownWindowExhausted { root, last, letter }`, `GrownCoin`, `RootLetters`, `root_letters()`,
`GrownValue`, `parse_grown`, the vector ids, the RPI header lines), order (step 1, step 6, the
kit lines), messages (W1-W46), edge cases (a lone `1:`, `none` in any case, the empty value's
position, a 3-symbol header, horizon 32 … 42 whose low bits are 0 … 10). Nothing new is left to
the implementer beyond the deferred minors the FOLLOWUPS already own (S1 M4 `at26b`'s
signature, S2 M5's identifiers, r3 M1's vector metadata, r1 M6's row-18 mechanism), each of
which fails closed and none of which a fold since changed. Build impact (2)'s "the 21 walk 2b
tests above rewritten" and "Every other snapshot or literal … rewritten" agree with what I
measured (17 rewritten, 4 guards by bases and values).

## 6. Deferred minors in text fold r4 touched (re-graded; none now C or I)

Fold r4 (`53bcf4c8`) touched spec L11401-11414 (§3 *Horizon*), L33835-33883 (the re-capture
bullet), L33938-33950 (Build impact (2), (3)); TRACE L7147-7152 (*Fixtures*) and L7196-7197
(row 15); FOLLOWUPS L5267, L5279, L5350 and the r4 list; `stage1probe.py` L14-15;
`stage1rebase.py` new. r1 M3 is closed by it (both parts read under "horizon", verified in (3)).
S1 M1 (the *Fixtures* sentence; its quoted clause stands) stays Minor. r3 N1 (Build impact
(3)'s doc-comment list) stays a Nit. r1 N1, N2 (§3 *Reserved flags*, untouched), r1 M6, r3 M1,
S2 M3-M5, N1-N5, S3 M1, N1-N5 cite no text the fold changed. Fold r4's D1-D6 each hold: D1 (the
3-symbol cut is reachable and is today's text), D2 (row 15's exact symbols: both pins measured),
D3 (`SEAT_CHECK_LINES` holds 15 walk 2b values: the guard passes only with all 18), D4 (the tool
is the right place for 111-character xpubs; it states what it does not cover), D5 (the SHA-256s:
a third independent capture agrees), D6 (the r4 list, owners as named).

## 7. External protocol facts

Checked by implementation rather than by citation: BIP-85 L56 (HMAC-SHA512 key
"bip-entropy-from-k", msg k), L115 (24 words: the first 256 bits), L117
(`m/83696968'/39'/0'/24'/i'`), BIP-32 L81 (an invalid child: the next i), L152 (an invalid
master), BIP-39 L44-49 (11-bit groups: the letter is `ent[0] >> 4`), the English list by its
SHA-256 `2f5eed53…dbda` (the vendored `bip39` crate's); my code written from these alone
reproduces BIP-85's own vectors and every value the spec prints. Hardened indexes up to 278,219
are below 2³¹. RF L97, L99, L138, L161, L177, L184, L216, L223, L232, L233 and W14S1-MD1/MD2's
rulings say what §11.1 and E59 cite them for.

## Ungraded, outside the stage-1 text (one line each)

- The spec PR's head fails 12 suite tests that read the spec (section M1); CI's docs-only skip
  never runs them on this PR, so they surface only at the build's RED, as fold J's spec PRs did.
- A time-axis card refuses every horizon at today's tip ("use heights", the 2038 cap:
  `--horizon 31` and `63` on `after(1800000000) --delta-seconds 31536000` both exit 1 before
  the range check), so 32 … 63 is reachable on block axes only; pre-existing, stage 2's.
- GUI `refugium-wallet` destructures `CreateRequest::root_letters` (S2's line); stage 1 is mr
  only and its next mr-codec bump meets the new types.
- No CI job runs `scripts/api-spec-check.py`, `api-coverage` or `api-provenance.py`, so Build
  impact (9)'s "the API spec's table is a record, not edited here" meets no gate; the broken
  `api-stub-check.sh` is the filed FOLLOWUP.
