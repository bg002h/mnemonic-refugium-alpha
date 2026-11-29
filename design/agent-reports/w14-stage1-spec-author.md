stage 1 spec: +790/−289 spec lines (33,468 → 33,969), 70 TRACE rows, 2 must-decides

# W-14 stage 1 spec: author report (Opus, xhigh)

Brief `refugium-coordinator/coordinator/briefs/w14-stage1-spec.md`. Branch `spec/w14-stage1` from
`design/w14-roles-seeds` at `0e99b034` (contains `origin/master` 6b210222, checked with `git merge-base
--is-ancestor`), worktree `/scratch/code/shibboleth/mr-spec-w14-stage1`. Draft PR **#112**, "spec: W-14
design note + stage 1 (derivation and record grammar)". Commits: `e7f5bf24` tools, `b3f1287e` spec +
errata E59, `722401e0` TRACE + allowlist, `13ee980c` FOLLOWUPS + WORDING_REVIEW; this report alone after
them. RF read to L233. No code change, no review, no merge.

## What I covered

Every stage-1 section of the note's §10 row, in its stage-1 form (final review Part 1 §2), written into
the spec section it belongs to and recorded in the new **§11.1** (L33739: status, what binds it, where
each rule lives, the cuts, what is left to later stages, the vectors and tests that change, Build impact
(1)-(11)). One pointer line in the frozen preamble (L10322, plus its `>` paragraph separator).

1. **Walk 2b** (§5c *Walk 2b*, L14627; §1a; §5c *How many roots*, *Passphrases*, same-seed guardrail,
   *Root mode's texts*; §5e T10; §7 `mr child`): the pseudo-code, T3g (exit 1), G18 (codec only), the
   pre-W-14 card sentence (final review M1, published example), and **every published vector**
   re-derived: the two unit vectors (30 values each, now with fingerprints), the three mask-reading
   vectors (full lists), coins, dice (values unchanged: no D before B), pills (both masks, full),
   `TREZOR`, and the deniability sentence's indexes.
2. **The horizon's high bit** (§3 grammar L11110, decode texts, canonical rule 1, *Horizon* L11392,
   *Reserved flags* L11423, P⁺ list, set-id preimage L12292; §5c length; §7 `create` range, refusal
   and help). Settled in the spec, not a must-decide: RF L232 adopts the stage cut, whose row 1 holds
   Q4/MD26 (b), and RF L161 rules it. Wire facts (read at `0e99b034`): `header.rs:745-753` writes the
   5 bits then `write_bits(0, 1)` (the floor flag) and `:1256-1263` reads 5 bits then refuses the flag
   set; so y ≤ 31 writes the same 6 bits under the new rule (high bit 0) and no card, set id or digest
   changes; the set id omits the whole horizon field (spec §3 *Identity*); `corpus_m4.rs:271-276`'s
   floor vector is 5 bits 20 + flag 1, i.e. horizon 52. New decode rules decided: HorizonTooSmall after
   both parts ("11 to 63"), truncation after the 5 bits names the horizon field, vectors renamed/added
   (`m4_hdr_vec_horizon_52_high_bit`, `_42_high_bit`, `_63`).
3. **`--letters` on every printed `mr child`**: T8 (+ the <letters> rule, L27349), the root rehearsal
   line, the "has no key" tail, the sketch's (3), "The first sitting" steps 3 (L19632) and 7 (L19655),
   "When create refuses a root" 2.2, "Restoring" (two plates L20079; its step 2 gloss; *Later cards*),
   "Rehearsing the root" 1. Stage 1 keeps AT20, so "Restoring" keeps its exit-2 paragraph.
4. **Per-root `--root-letters`** (§5e L22336; §5f): values, the parser's two reasons (`none`/`<n>:none`
   refused: the cut, with its own reason), four cross-value refusals in a fixed order, union vs per-root
   readers, help, the required refusal, AT87c, AT26b, AT21 (option (1), the no-letters form), part 1b,
   AT28 (L22826) and the successor's rehearsal line per root plate, the pages, §5f's AT34, AT87, gone
   seat, AT47 line 10/part 1b/root line, three pages, the journal's setup page, both synopses.
5. **The later-card line on every card of a set with a root** (L22462) and **G31's root clause** on every
   later-card run (L22441).
6. **`--grown none`** on `create` (later cards) and `mr lost-or-stolen` (L22497).

**Errata** E59 (`design/SPEC_ERRATA_mr_v0_1.md` L14667; next free after E58, grepped: no E59+ anywhere),
items 1-6, each with ruling (RF line) and justification. **TRACE**: block "W-14, stage 1" (TRACE L7119):
70 rows, phase W14S1, files `w14s1_codec.rs`/`w14s1_cli.rs`/`w14s1_common`, fixtures RN/RA/RS/RNR (fj2),
N/A (fj1), new R3/R3A/R3S (two roots); every printed command run by its row; *Rows stage 1 changes*:
the measured lists; two filter rows retired. **FOLLOWUPS**: `w14-final-review-stage1-minors` resolved
(M1, M2, M3, N1, N2 decided; M4 superseded by RF L233 (2)); `w14-design-r1-deferred-minors` W5, W6 closed
out (= M1, M2; nothing else of that list is stage 1's); new `w14-stage1-build-impact` (11 lines,
`owed-to-build`) and `w14-stage1-spec-must-decides`. **WORDING_REVIEW**: W14S1-W1 … W46, one line each.
**Tools** (committed): `design/w14-tools/stage1vectors.py`, `stage1probe.py`.

## Machine-check output

```
$ python3 -I scripts/trace-quote-check.py
4215 rows with a Quote column: 3594 quote spec text, 621 cite none; 211 rows with a quote the spec
does not hold (214 pieces: 0 new, 214 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 -I scripts/test_trace_quote_check.py            -> OK
$ git diff 0e99b034 -- scripts/trace-quote-allowlist.txt   -> +25 / -0 lines, 24 rows, none a w14s1_ row
  (before --write-allowlist: "25 new", every one an old row; the 70 new rows: 0 misses)
$ python3 -I design/w14-tools/stage1vectors.py             (exit 0, 5.2 s)
  every root rebuilt: no ROOT/ENTROPY/FP MISMATCH line; "run 2 (toolkit) agrees with run 1 on every value"
  e.g. "mask {B, D} (zero tail) (master fp e99e4776)  coin 0: B 270081 c8ebb7a4; D 270045 aad17b2f"
  xprv and art lines equal the note's §4.3 value for value
```

The note's tools, `python3 -I`, from the repository root:

```
at base 0e99b034 (clean scratch worktree):  counts.py exit 0 (47 rows, 0 differ from note §8.8)
                                            sites.py exit 0 ("242 hit lines: 242 in a §8.6 or §8.11 row, 0 uncovered")
                                            rootletters.py exit 0 (57 / 61 / 62,43,15 / 195,12 / 0 / 3 / 36: §8.11's)
on spec/w14-stage1:                         counts.py exit 0 (11 of 47 rows grow, by the new rows only)
                                            rootletters.py exit 0 (spec 95 lines from §1, TRACE 91 rows; code unchanged)
                                            sites.py exit 1: 167 uncovered = 51 lines this PR wrote + 116 unchanged
                                            lines it moved, each covered at its base line (diff-mapped, 116/116)
```

`sites.py` cannot exit 0 on a branch that edits the spec: it maps hits to the frozen note's master line
numbers. The measure it was built for (the note's cites hold on current master, `origin/master` still
6b210222) passes at base.

Citations resolved on the branch (grep): 16/16 spec headings and paragraph titles §11.1 and the rows
name; 44/44 paths; 33/33 code items (`rehearsal_letters`/`t21_letters` are `pub(crate)` in
`chainrun.rs`); 104 existing test names cited, all `#[test]` fns; 70 new row names distinct, none
existing; vectors: 2 existing, 3 new by design. Wordings: 46/46 found in the spec (0 pieces missing).
TRACE Line cells filled by script from each quote's position (70/70 found).

External facts, checked against the text (bitcoin/bips master, fetched 2026-10-27): BIP-85 L56 (HMAC key
"bip-entropy-from-k"), L115 (24 words: first 256 bits), L117 (path `m/83696968'/39'/{language}'/{words}'/
{index}'`); BIP-39 L44-49 (11-bit groups: word 1 = the entropy's top 11 bits, so the letter is its top 4);
BIP-32 L81 (invalid child: "proceed with the next value for i", < 2^-127) and L152 (invalid master). The
spec already cited these lines; each holds. Horizon: 6 bits hold 0 … 63; (15/16)^4096 = 2^-381.4.

Printed commands today's `mr` runs (`mr 0.1.0-dev (0e99b034)`, `CARGO_TARGET_DIR=/scratch/cache/
w14-stage1-spec-target`, debug; j1/j3b cards from `fj2_base/runs.json` via `childcheck.sh`):

```
mr child --check --network testnet --letters B,D MR1_CARD          j1,  FX1  exit 0 (D at 274161: chain)
mr child --check --network testnet --letters B,C,D,G,H MR1_CARD    j3b, FX3  exit 0
mr child --check --network testnet --letters E,F MR1_CARD          j3b, FX4  exit 0
mr child --check --network testnet --letters B,C,D,E,F,G,H MR1_CARD j3b, FX3 exit 2 (AT20, "does not list E")
mr child --check --network testnet --letters B,D --card <j1> <j1>  j1,  FX1  exit 0
mr child --network testnet --letters B,D   (no card)               FX1       exit 0, two words blocks
mr child --network testnet --letters D     (no card)               FX1       exit 0, = B,D's second block
mr lost-or-stolen <j1> root --held @0 --root-letters B,D --network testnet --height 2800000 --time 1793000000  exit 0
mrc.sh <after() template> --delta-blocks 52560 --horizon 10 / 31 / 32 / 63 / 64:  exit 1 / 0 / 1 / 1 / 1
`mr procedure`: every page name the rows use exists (the-first-sitting, when-create-refuses-a-root,
  restoring-from-the-root-plate, rehearsing-the-root, adding-a-person-addendum, replacing-a-seat,
  something-is-lost-or-stolen-first-steps, the-root-plate-is-stolen, a-lost-item-kept-as-lost,
  the-journal-first-pages)
```

Proposed forms (refused today, as marked; checked against §5e's grammar instead): `--root-letters
1:B,D` on `create --addendum-to` and `lost-or-stolen` (exit 2, today's parser text), `--root-letters B
--root-letters D` (exit 2, "cannot be used multiple times"), `--grown none` on both (exit 2, "unexpected
argument"), `--horizon 32`/`63` (exit 1 today, valid under §3).

**Measured test lists** (the brief's "measured, never hand-counted"): the whole suite (4,229 tests;
baseline 4,229 passed, 34 skipped) on three copies of `0e99b034` patched by `stage1probe.py a|b|c`:
a (walk 2b alone) 21 fail, b (the high bit alone) 7, c (every stage-1 text marked, G31's line, the
later-card line on a later card, `--grown`, the `[N:]L,…` name) 74; 98 distinct, 95 TRACE rows + 3
corpus tests. Each probe's patch was re-created by the committed script and `git diff`-compared
identical. FX1's D moves 274161 → 274131; FX3's D, G, H move (274201→274127, 274218→274138,
274231→274125); FX4's E, F and every first letter stay.

## Must-decide

- **W14S1-MD1** `--grown none` from stage 1: (a) print it in the later-card line and accept it (rec; a
  stage-1 kit's flags pass stage 5's G30 as printed, I3 kept whole) or (b) print nothing and let G30 read
  a missing `--grown` as `none` (weaker I3). Spec written to (a); rows gated W14S1-MD1.
- **W14S1-MD2** the later-card line on a set made without a root: (a) only on cards of a set with a root
  (rec; nothing to record; stage 5's grown-from line covers every set, G30's text for older kits carried
  to stage 5) or (b) on every card of every set (re-records every non-root kit golden now). Spec (a).

## Decided by the author (one reading fits the sources; listed so none is silent)

- D1 `<n>` is 1 … 15, decimal, no sign, space or leading zero; `none` refused in any case, trimmed.
- D2 the four cross-value refusals: structure before content (bare/mixed, root twice, letter twice,
  skipped root), after T25/T14/T16 and the required refusal (the note's §8.11 J2-steps order).
- D3 a lone `1:` value is a one-root value: accepted, echoed with its `1:` (part 1b, AT26b, G31), printed
  bare in the later-card line.
- D4 G31 prints on every later-card run, a set without a root included (the design's "a later card"),
  with a no-values text of my own wording.
- D5 the later-card line on a later card: right after the block table, before the successor's rehearsal
  line (so before AT72/AT52/AT73); on a `--root` run, master's place before AT31.
- D6 `--grown none` in any case; twice refused "give it alone"; on `create` only with a later card.
- D7 the successor's rehearsal line keeps fold J's print condition and no `--card` (MD39 (a) is stage 3);
  AT28 keeps master's condition, per root.
- D8 step 3, the sketch's (3) and the remedies get `--letters` in stage 1 (the stage map's L1025-1114 range;
  the remedy cites step 3's LETTERS); the cut skip sentences dropped.
- D9 AT47's root line prints "added after the command's last `--root-letters` value" (the note's "part 1b's
  values" is design shorthand, not user text).
- D10 `bip85::grown`/`grown_probe` replace `chain`/`chain_probe` (note §8.2); the error keeps stage-1
  fields `{ root, last, letter }`; G18 is `Error::GrownCoin`.
- D11 `CreateRequest` gains `grown: Option<Vec<(u8, u8)>>`; the API spec's §3.6 field count (71, PR 104's
  build) is a record and is not edited.
- D12 a bare union given for a two-root set is taken (no record says how many roots): AT28 then prints one
  command that fails closed (exit 2, AT20); G31's "this set has 1 root" is the catch (row
  `w14s1_at28_root_off_card_not_named` pins it).

## STOP

None.

## What the checks do not cover

- The new rules are text: no code is built, so no row is GREEN; the measured lists name tests that change
  but probe c builds none of the per-root logic, so a test that changes only once the per-root forms run
  is not in them (the 70 new rows cover those forms).
- TRACE's fixtures R3A and R3S are specified, not made: their exact keys and letters are the build's to
  derive from FX3/FX4 and ordinary seeds, as fj2's RA/RS are.
- The quote checker proves quotes exist, not that a row's rule is right; the wording check proves
  WORDING_REVIEW's lines exist in the spec, not that they read well (deferred to the wording review).
- `stage1vectors.py`'s run 2 does not test a child's own master key for validity (run 1 does; < 2^-127).
- PR #110's `trace-runs-check.py` has not merged, so it was not run; the rows are written to its rule
  (each printed-command row's test takes the command out of the printed text and runs it).
- No builder re-check of the stage-1 sections against current master was dispatched (RF L233 (5) puts it
  before the spec PR); at base the note's own tools pass, which is that check's mechanical part.
- Left for the coordinator (not removed: worktrees need the owner's word): scratch worktrees
  `/scratch/code/shibboleth/mr-w14s1-probe`, `-probe-a`, `-probe-b`, `-probe-c`, `-probe-v` (detached at
  `0e99b034`, a/b/c patched) and their targets `/scratch/cache/w14-stage1-*-target`.
