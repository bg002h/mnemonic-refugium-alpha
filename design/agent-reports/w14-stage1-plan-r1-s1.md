plan-r1-s1: 0C/0I/5M/3N

# W-14 stage 1 build plan, review r1, slice S1 (§1-4, Steps 0-1, §8)

Reviewer: Opus, slice S1 of `briefs/w14-stage1-plan-r1-slices.md`.
Artifact: `design/PLAN_build_w14-stage1.md` at `81f866a3` (plan `1e4eb8b4`,
plan-owned edits `497d8f43`), branch `plan/w14-stage1`. Read-only; nothing
tracked edited or committed. No replay: probed the controller's replay
(`/scratch/code/shibboleth/mr-w14s1-ctl-replay`, commits RED `2d328db4` …
L `d72d8a5f`, B `db819150`; B changes only `design/`, so `crates/` at L is
the final tree) and two scratch worktrees of `d72d8a5f` (now removed, with
their targets). Mutation results: `/scratch/cache/w14s1-plan-r1-s1/mut/res{1,2,3,4}.jsonl`.

## Verdict

No Critical, no Important. The RED commit is sound: every one of §4.3's
178 rows has its test at RED (exactly one `fn <row>()` in the named file,
checked by script against `2d328db4`); every W14S1 row and every changed
row the spec lists is in §4.3; every named mutation I applied kills every
row that names it. The gaps are rows that §11.1/§5e state but no test
pins (orders, two "lowest" selectors, the "no sign" input): each, if the
code regressed, still refuses, so each is Minor under RULES' likelihood
test.

## Item 1: named mutations (sampled 39 of §4.5's, ~100 rows)

Applied one at a time at `d72d8a5f` (line and text asserted on the named
line), the rows naming it run by exact name, then reverted. All FAIL:

- walk 2b: A.M2, A.M3, A.M4, A.M5, A.M11, G.1 (incl. the three
  `*_gain_only_*` guards); horizon: A.M6, A.M7, A.M8, A.M9, A.M10.
- `--letters`: C.A (7 rows), C.B (5), C.C, C.D (5), C.L.
- `--root-letters` / `--grown`: P.1, P.3, P.4, P.5, P.6, P.7, P.8, P.9
  (incl. `w14s1_lost_root_letters_values`), P.13, P.15, P.16, P.17, V.2,
  V.12 (9 rows).
- later-card line / G31 / AT28 / AT47: K.1, K.2, K.3, K.4, K.5, S.C (10).
- RED-passing and spec-reading rows: X.12 (`fj2_t21_hot_seat_only_kept`),
  X.8 (`fj3_proc_page_kept_as_lost`), X.10 (`fh_1_…`, `fi_help_…`,
  `fj3_proc_rpi_restoring_when`).

My own extra mutations, killed: `GROWN_WINDOW * coin` -> `* 0`
(bip85.rs:200; 4 rows incl. `fj1_first_card_bytes_unchanged`), the
later-card line's `rs.len() == 1` -> `<= 2` (error.rs:844; both
`w14s1_later_card_line_*`), G31's "none:" -> "none;" (chain_text.rs:2028).
Survivors are M1-M3 below.

## Item 3: re-capture, the 12, Fable M1

- Step 1.3 follows §11.1's recipe word for word (clone `--shared
  --no-checkout`, `checkout --detach`, `stage1probe.py a` in the clone,
  `<VAR>=1 CARGO_TARGET_DIR=… cargo nextest … --run-ignored all -E
  'test(/(^|::)<test>$/)'`, copy unchanged, then `stage1rebase.py` from the
  tree's root); SHA-256 order matches the `sha256sum` argument order.
  At RED `fj1_guard.rs` holds `172aeef0`/`1dfd4ae0`/`2ba4d2da` and none of
  `51b62c5e`/`f73e2a07`/`4bf89142`. R24-R32 add the stage-1 text pairs to
  the guards (each base line once in the base, each head line once in the
  head; G.2's text leg fails at `g_once`), which list (c) requires.
- The 12 spec-reading tests: no R block edits them (diffed `81f866a3`..
  `d72d8a5f`: the `fj2_pages`/`fj3_pages`/`fi10_pointer` hunks are in other
  functions); homes C/P match §11.1 item (5)/(6).
- Fable M1 is closed: §11.1 (both places), TRACE *Rows stage 1 changes*,
  `stage1probe.py`, FOLLOWUPS `resolved`, §1's list of 12 and §4.3 (home P,
  X.8 measured above).

## Item 4: §3

D1-D16 are each "Decided" and agree with §11.1 (D9's order checked against
`rootrun::step1`; D2/D7 identifiers against the code). §3.3 matches the
FOLLOWUPS dispositions item for item (r1 M3 closed by fold r4); every
re-parked item names an owner (stage 2 spec, stage 3 spec, or
WORDING_REVIEW W14S1-WI1..5); step 7 sets "each re-parked item
`deferred-minor` with the owner its disposition names".

## Minor

**M1 [plan] Two stated orders have no row** (§4.3; TRACE
`w14s1_root_letters_refusal_order`, L1094 of the RED test file). §11.1
Build impact (6): "Refusals 1 to 4 and the `--grown` repeat run on every
run, before T2 and the report's first line"; §5e step 1: T16 before the
`--root-letters` refusals. No leg puts a `--root -` run (RNR, which has
`--root-first-card` and `--seat-map`) together with a refusal 1-4 and
either `--no-fingerprints` or a missing `--seat-map`. Shown: at
`rootrun.rs:172` prefixing `if first && a.no_fingerprints { return
Err(Failure::fail(text::T2_NO_FINGERPRINTS)); }` (T2 before the rules),
and at `rootrun.rs:161` adding `&& mr_codec::chain_text::root_letters(&a.root_letters).is_ok()`
(T16 after them): each passes the whole suite, `4301 tests run: 4301
passed`. Likelihood: fails closed (a refusal either way, no card); no
printed command fails; needs a new-root successor run AND a malformed
value set or repeated `--grown` AND `--no-fingerprints` or no
`--seat-map`. Fix: add to the row's Rule "RNR's command with `B
--root-letters 1:C` and `--no-fingerprints`: exit 2, rule 1's text,
nothing on stdout (before T2 and the report's first line); RNR's with `B
--root-letters 1:C` and `--seat-map` dropped: exit 2, T16's text, not
rule 1's", and to the test `p_usage(&o, P_RULE1)` / `p_usage(&o, P_T16)`
legs (`P_T16` = T16's text as `rootrun.rs` prints it); name the two
mutations above in §4.5.

**M2 [plan] Rule 2's and rule 3's "lowest" have no leg with two
candidates** (§5e: "<n> the lowest such number"; "<L> the lowest such
letter"). Every leg of `w14s1_root_letters_root_twice_refused`,
`…_letter_in_two_roots_refused` and `…_refusal_order` has one repeated
root or one shared letter. Shown: `twice.first()` -> `twice.last()`
(chain_text.rs:2332) and `for letter in 1..=15u8` -> `(1..=15u8).rev()`
(:2339) each pass all 338 `w14s1_`/`fj2_`/`fj3_` tests. Likelihood: fails
closed (the refusal names a real repeat or shared letter, not the
lowest); no printed command fails; needs two repeats in one command AND a
build regression. Fix: add legs "R3A's command with `1:B --root-letters
2:C --root-letters 2:D --root-letters 1:E`: root 1 is given twice" and
"with `1:B,C,D,G,H --root-letters 2:C,D`: letter C is in the lists of
roots 1 and 2".

**M3 [plan] The "no sign" input has no leg** (§5e: "<n> … in decimal
digits with no sign, no space and no leading zero"; TRACE
`w14s1_root_letters_value_refused` lists `0:B`, `01:B`, `1 :B` but no
sign). The build refuses `+1:B,D` (probed: the replay's `mr create
--root-letters +1:B,D --addendum-to x` prints the parser's reason), but
nothing pins it: dropping `digits &&` at chain_text.rs:2192 (Rust's
`usize::from_str` takes `+1`) passes all 39 `root_letters|grown` tests.
Likelihood: a regression accepts `+1:B,D` as root 1's value, the same
card; no wrong result. Fix: add `+1:B` to the row's refused list.

**M4 [plan] §5's run template names a checker that does not exist**
(L865 `python3 design/plan-w14s1-check.py $S …`; L869 "The checker
`design/plan-w14s1-check.py` (written by step 1, edit R1)"). The checker
is `design/w14-tools/stage1steps.py`, written by edit R209 (R1 edits
`all.rs`); L466, L964 and every step block use the right path. Fails
closed (§6: two sentences disagree, or the file is missing: stop). Fix:
L865 `python3 design/w14-tools/stage1steps.py $S target/gate/$S.log`;
L869 "`design/w14-tools/stage1steps.py` (written by step 1, edit R209)".

**M5 [plan] §1's toolkit branch disagrees with step 8, and the name is
taken** (L76 `build/mr-w14-stage1-manual`; step 8 L4175/L4246/L4830
`build/w14-stage1-manual`). `build/mr-w14-stage1-manual` is the toolkit
author's local branch, checked out at
`/scratch/code/shibboleth/mt-w14s1-sec-t` (the author's report says the
plan's branch is the other name "so the two never meet"). Following §1,
`git worktree add -b` fails. Fails closed. Fix: L76
"`build/w14-stage1-manual`".

## Nit

**N1 [plan]** §4.3's "One line per test the build writes or changes
(178)" and D9's "it is the one test the build changes that §11.1's lists
do not hold" are inaccurate. Nine more test bodies change with no row:
`fi_no_mr_sheet_holds_no_ids_or_card_values` (D3's loop),
`fi_root_published_list_holds_every_spec_root` (a comment),
`fj3_at47_{addendum_form,at7_form,check3_form,letters_short,letters_short_hot_child,letters_short_new_parent,sibling_hint}`
(`s_block_is` -> `s_w14_block_is`, the same equality). None is weakened.
§11.1's lists also miss `m3_frozen_list_corpus_gate`,
`m4_hdr_horizon_field`, `fi_chain_two_miss_rules_count_toward_window`,
`fi_root_source_dice_vector`, `fj2_t21_hot_seat_only_kept`,
`fj3_destroyed_root_letters_rerun`, as the author's report lists. "The
two rewritten tests that pass there": one of them,
`w14s1_hdr_cards_unchanged_at_31_or_less`, is new.

**N2 [plan]** D8's second error, "a window of <w> indexes passes 2^31"
(bip85.rs:204), has no leg (`w14s1_grown_g18_coin_refused` covers letter
0/16 and window 0 only). Codec probe only, never reached by `mr`.

**N3 [plan-owned edit]** `design/WORDING_REVIEW.md` L2146 still says "No
wording issue is open (Part B unchanged)" for spec PR 112, while
`497d8f43` adds Part B section "W14S1" (WI1-WI5).

## Out of slice (ungraded)

- Whether a later card's later-card line (R3S, a root whose seats were
  all replaced; `chainrun.rs:2333`'s filter) prints that root's value or
  drops it, and so turns `1:`/`2:` into a bare list for the next card: S3's
  case table.
