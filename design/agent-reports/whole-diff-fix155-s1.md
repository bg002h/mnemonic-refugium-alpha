**⚠ 2 Important: I-1 (w14s2-plan inventory stale, its checker and tests fail on head) and I-2 (spec L29303 garbled, contradicts the refusal order).**

# Whole-diff review: mr FIX #155 (W-LOUD warns) + toolkit#145, slice s1 (design/threat, executed probes and advice)

Reviewer: Opus, medium. Head mr 2d5e4b2e (base c364ccc9), toolkit 486bbadf (base origin/master 3d92e9bf).
First-round whole-diff review of this build (not a re-review).

Binaries built for the probes (own targets under /scratch/cache/whole-diff-fix155/s1/):
`head` = mr at 2d5e4b2e (`mr 0.1.0-alpha.1 (2d5e4b2e)`); `old` = mr at d864c2b9^ (0a62932d,
the last tree with `--accept-creator-cannot-spend`, the "old --flag path"); `base` = c364ccc9.
Fixtures are the gate's stage-c fixtures (signet/testnet/regtest test seeds only).

## Probes run (as printed) and their results

P1. Never-spend creators, every refuge shape the warning reaches, on `head`, as the gate's stage c prints them
(QMS one named refuge; QMS3 two refuges, one unnamed; QSG one-shape template; U1 `upgrade`; RGM W-LOUD, W-REGROW,
W-LOUD mixed on an addendum; RG3 without `--root-letters`; gina two-key shape): all exit 0, a card on stdout, the
W-LOUD line once per refuge on stderr behind `warning: `, once without the prefix in alice's (the creator's) kit
notes only, right after that refuge's alone-spend table (RGM: alice's kit lines 195/206/217, refuges 0, 1, 2 in order;
stderr lines 3-5 consecutive, in refuge order). No `why:`, no `mr: refuge`, no `(refuges … too)`.
`MR=<head> bash scripts/creator-warn-fix-gate.sh c b d e`: 37 rows ok, `GATE: PASS`.

P2. Can-spend controls (no warning): QSG with `--role alice=creator:A` and QMS with `--role alice=creator:A,H`:
exit 0, 0 lines holding "never spend" on stdout or stderr.

P3. Byte identity with the old `--accept-creator-cannot-spend` path (`old` binary, same inputs plus the flag), for
QMS, QMS3, QSG, U1, RGM, RG3-no-root-letters, gina and RG3: every `set id:` and `card digest:` line identical (8/8
"same"). The only stdout differences: (a) the W-LOUD kit-notes line (old flag-era text -> the decided text);
(b) each re-mint note: "the consent flags (`--accept-creator-cannot-spend`)," gone (correct: the flag is now unknown)
and the release string `0.1.0-dev` -> `0.1.0-alpha.1`; (c) the "migrate on spend" checklist item (FIXED excision,
d864c2b9, not this diff). Nothing else in any kit moved.

P4. Advice lens, the kit's own printed commands on the QMS card, as printed: the re-mint note's inputs
(`mr create --network regtest --shapes qms.shapes --keys K0 K1 --role alice=creator:A --role bob=cosigner:H
--seat-map A,H --height 973352 --time 1793000000 --no-other-cards-on-these-paths`) -> exit 0, the same set id
85a1f858a1609aec and digest b52e3de99162f8a2, the W-LOUD warning again once; then
`mr verify <card> --network regtest --digest b52e3de99162f8a2` -> exit 0. The W-LOUD text itself prints no command.
`mr create --help` / `mr upgrade --help`: no creator-cannot-spend text.

P5. No caller still treats the case as a refusal: no `CreatorCannotSpend` / `creator_refusal` / `CreatorRefusal` in
crates/ or scripts/api-stub/; the remaining `io.record_failure` callers are Past2140, LateUnlock and ShapesLine; no
mr-cli code maps a creator condition to an exit code; refugium-wallet (f081c7b) has no hit for
`CreatorCannotSpend`, `CreatorVerdict::Never`, `creator_refusal` or `accept_creator_cannot_spend`. PR CI: mr #155 and
toolkit #145 green on their heads (`gh pr checks`).

P6. Toolkit manual 45-mr.md L3601-3605: matches FIX §1.7 word for word; the code block equals the string in
refuges.rs L709 with <k><q>/<c>; "at W-REGROW's place", "once per such refuge" and the `warning:` prefix match what
`head` prints (P1). `grep -i 'W-LOUD\|can never spend\|accept-creator\|no override'` over the manual finds no other
text that still says W-LOUD refuses.

## Findings

### I-1 (Important) The w14s2-plan inventory is left stale: `inventory.py` and its test suite pass on base, fail on head

`design/w14s2-plan-coverage.tsv:78` (row C077) still quotes the old plan-analysis paragraph ("Its CreatorCannotSpend
refusal (W-LOUD) has no override …") that FIX §1.11 replaced in `design/SPEC_w14_stage2_plan_analysis.md:478`, and
`design/w14s2-plan-existing-tests.json` pins `body_sha256` for all nine tests FIX §5 rewrote (they are among its 95
preserved owners). Observed:

- base c364ccc9 (archive copy): `python3 -I scripts/w14s2-plan/inventory.py` exit 0; `python3 -I
  scripts/w14s2-plan/test_inventory.py` exit 0 (`OK`).
- head 2d5e4b2e: `inventory.py` exit 1, `FAIL: coverage missing/stale/duplicated/reordered`; `test_inventory.py`
  exit 1, `FAILED (errors=2)`: `ValueError: preserved test body changed: w14s2_typed_failure_kind` and
  `ValueError: coverage missing/stale/duplicated/reordered`.

These are maintained checkers (scripts/README.md L69/L72; run by `scripts/plan-gift-excision-gate.sh` L42-47), and
the previous funds-path change on this same code, d864c2b9, recomputed exactly these body hashes ("the plan inventory
110 -> 95 with body_sha256 recomputed"). FIX §5's "Not changed (history, not run in CI)" list does not name them, so
the FIX leaves this an implementer-must-choose gap and the build chose silently. The gate (stage b/d) does not run
them.

Fix (run in an archive copy of head; both commands then exit 0, and `inventory.py --require-legs` and
`test_evidence.py` exit 0):
1. In `design/w14s2-plan-coverage.tsv` row C077, replace the quote cell with
   `Actual create_typed runs on fully supplied frozen inputs. Its refusals retain their normal gates.`
2. In `design/w14s2-plan-existing-tests.json`, recompute `body_sha256` for the nine changed tests (values computed
   with inventory.py's own `RUNS.rust_fns` parser):
   - w14s2_typed_failure_kind 1d283771… -> a44c3841c7bfc6b58d670a4cc64b0e1e175030690a96238330348f45e87eac9d
   - w14s2_typed_matches_print c7f3b3ed… -> ca8c0a481e5852eb232c908e4a1945049af95a855813173e2eb728bd6373c4a4
   - w14s2_typed_callback_order b0f46448… -> 793e516fbd57745fc3e65800aadeb40a806c43f3adcddd9944cf96418183ca7e
   - w14s2_wregrow_addendum 59c065ba… -> 2c0a961db0b7ef5170c80ab30def098f4d8250580fefd2c25b223768abb769e3
   - w14s2_wloud_upgrade 2c89504d… -> 5471d95a2f604eeed629a588eaa886090383345fbe1f8e424468fa331c5eb927
   - w14s2_wloud_wregrow_mixed_order fa5d5774… -> 67733230915ce807960e299393fcf44eb6f683d79340acfe4b81400285517a98
   - w14s2_wloud_refused 480b07c3… -> d59cd98fe040590e7d1f3d5f8a2d14c8de49b696e38671ad5cded901fd0e79e9
   - w14s2_wloud_flag d73d5a3e… -> db8d4545ebc2b2f08309048da42f8759fe9a03c646d806a80e13c8acad8efb0f
   - w14s2_wloud_flag_two_refuges 8e73b776… -> 45e2908585db383661d11899dda7e628b18ef588fa3ba08119695cb834a997d4
3. Add `python3 -I scripts/w14s2-plan/inventory.py` and `python3 -I scripts/w14s2-plan/test_inventory.py` to the
   gate's stage d and FIX §7, so the gate fails on this (RED as printed: both exit 1 on head 2d5e4b2e today).
   (The helper I used, `/scratch/cache/whole-diff-fix155/s1/tools/rehash.py <root> [--write]`, prints and rewrites the
   nine hashes; it is not in the repo.)

### I-2 (Important) Spec §7 L29303-29304: FIX §1.5 applied half, leaving a garbled sentence that contradicts §5c's refusal order

FIX §1.5's old text starts "the last role check is W-14"; its new text starts "W-14 stage 2's refuges the". The build
kept "the last role check is", so `design/SPEC_refugium_mr1.md:29303-29304` reads: "the kits (a role refusal prints
no card; the last role check is W-14 stage 2's refuges the creator holds no seat of print W-LOUD's or W-REGROW's
warning, §5c);". That is ungrammatical and still names the creator-refuge check as "the last role check", which
§1.4's new L16908 text ("order of the roles (*default*, E37), the last role check.") removed: the normative spec now
names two different last role checks. Gate stage b cannot see it: its NEW entry "W-14 stage 2's refuges the creator
holds no seat of print …" is a substring of the wrong sentence, and its OLD entry needs ", W-LOUD's refusal and".

Fix: at L29303 delete "the last role check is " so the clause reads "the kits (a role refusal prints no card; W-14
stage 2's refuges the creator holds no seat of print W-LOUD's or W-REGROW's warning, §5c);" (rewrap). Tighten the
gate's NEW entry "spec 7 create" (scripts/creator-warn-fix-gate.sh, NEW list) to
`"a role refusal prints no card; W-14 stage 2's refuges the creator holds no seat of print W-LOUD's or W-REGROW's warning, §5c);"`.
RED as run: that gate edit on an archive copy of head 2d5e4b2e, `bash scripts/creator-warn-fix-gate.sh b` ->
`NEW MISSING spec 7 create -> a role refusal prints no card; W-14 stage 2's refuges the creator hold`,
`FAIL (b)`. GREEN: with the spec edit too, `PASS (b)`; `trace-quote-check.py` "0 new, 189 allowlisted; 0 stale";
`trace-runs-check.py` "0 new, 630 allowlisted; 0 stale" (no TRACE quote holds this sentence).

### Minors and Nits

- M-1 (undecided product point, Minor): on a later card of a root-made set run without `--root-letters` (gate's
  RG3-no-root-letters run), W-LOUD tells the creator "once it is funded, alice can never spend it", while the same
  inputs with `--root-letters B,D` give the same card (set id 00438f921842a3ef, digest 2ea874f30b3ed1e1) and W-REGROW's
  regrow command: before E69 this run refused; now it mints a kit whose only text about that refuge is false, with no
  hint to add `--root-letters`. Behaviour is per spec ("The check reads the roles as given"); fails toward warning, no
  printed command fails; conditions: (1) a later card of a set with a root, (2) `--root-letters` omitted, (3) the
  creator holds no seat of the refuge. Whether W-LOUD on a later card should name `--root-letters` is a wording point
  for the coordinator/Brian. FOLLOWUPS `fix155-wd-1`.
- M-2: FOLLOWUPS `creator-warn-fix-r1-m1` (API spec L520 row 5, "W-LOUD's line" maps to `RefugeView::creator`
  (`Regrow`) only) is still open with owning phase "creator-warning FIX build", i.e. this build; either write
  "(`Regrow`, `Never`)" now or move the owning phase (rw S4 computes Warning D itself, architect-s4-r2 L122, so no GUI
  loses the warning). FOLLOWUPS `fix155-wd-2`.
- N-1: toolkit 45-mr.md L3601 is one 190-character prose line, where the surrounding prose wraps near 88 columns.
  FOLLOWUPS `fix155-wd-3`.
- N-2: `ci/toolkit-manual.rev` is not yet bumped (FIX §6, after toolkit#145 merges); the PR must not be offered for
  merge before it. FOLLOWUPS `fix155-wd-4` (sequencing only).

Not covered by s1: the tests-can-fail lens (s2), Windows/macOS CI, the toolkit make audit at pinned binaries.

0C/2I/2M/2N
