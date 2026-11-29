stage 2 spec: +994/−89 spec lines (34,751 → 35,656), 62 TRACE rows (57 + 5 typed results), 14 must-decides

# W-14 stage 2 spec: author report (Opus)

Brief `refugium-coordinator/coordinator/briefs/w14-stage2-spec.md` and the coordinator's amendment (from
architect batch3-grade (8)). Branch `spec/w14-stage2` from `origin/master` `dd7cf5c7`, worktree
`/scratch/code/shibboleth/mr-spec-w14-stage2`. Draft **PR #119**, "spec: W-14 stage 2 (roles, refuges and
timelocks)". Commits: `a107f458` probe script + its report (a Sonnet measurement agent's), `b95c08e6` spec +
errata E61, `fe07ab47` API spec §3.7 + `lib_stub.rs`, `3217029c` `api-stub-check.sh` (tooling), `2f3bcf6c`
TRACE + allowlists + runs lists, `a6587243` FOLLOWUPS + WORDING_REVIEW, `eb9f49d6` and `efc1211f` the PR
number and the red-by-design measurement, `f0eb1784` a clean E61 renumber, `121f79d7` two TRACE row fixes. No code change, no review, no merge. RF read to L239.

## What I covered

Every section of the note's §10 stage-2 row, written into the spec section it belongs to and recorded in the
new **§11.2** (L34834). Items (each errata E61's item of the same number):
1. **`executor`, `gift`** (§5c *Kits by role* bullets, *Role grammar and refusal order*; T6; AT52; the closing
   checklist; the move's step (2); the synopses; §7's example). Open points (b) G12, (d) trailing colons, (j).
2. **One person, several roles** (§5c new paragraph); open point (i): the creator's name holds no other role.
3. **`--heir-card` for a gift role**, one mode per name; open point (f) (executor target and texts).
4. **A refuge the creator holds no seat of** (§5c new paragraph): bare `--role NAME=creator`, S(creator),
   W-REGROW, W-LOUD, `--accept-creator-cannot-spend`, the no-creator remedy and `creator:` text (architect
   (2), (4), (6), verbatim), order of the run, re-mint consents, §5e J2 item 9's "…" list. Open point (a).
5. **Refuge names and FIXED** (§7 `create` new paragraph): `name`/`fixed` keys and their refusals.
6. **The refuges in the kit notes** (§5c new paragraph): the refuges block, the @i table, the alone-spend
   table, the needs lines, G17 (open point (c)), stdout; §5f's order.
7. **Default Δ 52,560 / 31,536,000** (§4 P, §6 example, §7 presets, privacy, §9 Q3 record).
8. **The date band and Δ's band** (§6; §11.2 *The date band, site by site*: 20 code sites, old → new text).
9. **Gift presets** (`gift`, `gift-solo`, `-tr`), G16; open point (h) (the lag is 52,560 blocks, said so).
10. **`upgrade`** (open point (g)). 11. **Stage 1's prose minors** (no printed change).
Open point (e) is cut (`--pin-epoch`, RF L233 (3)). Also: §11.2 *Help lines*, *Deferred items this stage
owns*, *Tests that change* (148), *Red by design* (none), *Landing*, Build impact (1)-(14).
**API spec §3.7** (typed results: `KitView`, `RefugeView`, `PathView`, `Opens`, `SeatView`, `SeedForm`,
`AloneRow`, `AloneCell`, `NeedsLine`, `CreatorVerdict`, `FailureKind`; `api::create_typed`, `TypedOutcome`;
`Io::record_kits`/`record_failure`; a mapping table and the GUI-screen coverage table), normative in
`scripts/api-stub/lib_stub.rs`. **TRACE** "W-14, stage 2" (L7471): 57 rows + 5 *Typed results* rows.
**FOLLOWUPS**: `w14-stage2-build-impact`, `w14s2-runs-owed`, `w14-stage2-typed-results`,
`w14-stage2-gui-spec`, `w14-stage2-spec-must-decides`; dispositions on every deferred item stage 2 owns.
**WORDING_REVIEW**: W14S2-W1 … W54. **Tooling**: `api-stub-check.sh` checks the lib stub alone (closes
`api-stub-check-cli-stub-duplicates`, which this PR owned).

## Rulings (the brief's and the coordinator's amendment)

- Architect report binds; its texts copied verbatim (W-REGROW, W-LOUD's three lines, the warning with the
  flag, the unneeded-flag warning, the help line, the no-creator remedy, `creator:`'s text).
- Amendment 1: **AT4 and AT5 not edited** (grep: no hunk in L21607-L21735's texts). Rows only RUN today's AT4
  (`w14s2_at4_bare_creator_runs`, `w14s2_at4_creator_other_refuge_runs`). **Held for batch 3 merge: none**
  (stage 2 needs no AT4/AT5 text change; architect (6)).
- Amendment 2: errata numbered **E61 provisionally**, cited by number only, and every self-reference
  to batch 3's number reworded so the renumber is one mechanical sed of "E61" in three files. Every site:
  `design/SPEC_refugium_mr1.md` L10326, 11442, 12652, 12678, 15766, 16030, 16056, 16081, 16177, 16296, 16635,
  16874, 22895, 24939, 24947, 26010, 26213, 26317, 27555, 28002, 28024, 28052, 29339, 29568, 34497, 34870 (26);
  `design/SPEC_ERRATA_mr_v0_1.md` L14967 (the heading); `design/FOLLOWUPS.md` L5367, 5425, 5611, 5794.
  TRACE, WORDING_REVIEW and the API spec name none.
- Amendment 3: stage 2 writes **no new "rerun with `--network …`" text**.
- Amendment 4: the seatless-creator clause **cites mr-batch-3 item (3a)** for a seat with no declared
  fingerprint (§5c, "with mr-batch-3's rule … the device record the kit keeps, never a new export").
- Amendment 5: the preamble pointer, TRACE and FOLLOWUPS appends will conflict mechanically with batch 3.

**Differences from the brief or the architect, named:**
- W-REGROW's text uses `<L,…>` twice; with two roots they differ. The spec keeps every word and names the
  command's placeholder `<root n's letters>` (the parenthesis lists all of path j's letters). MD13.
- The architect's "D exit 1 (fixture predates walk 2b)" (M2) does not reproduce at dd7cf5c7: j1's D matches
  at 274131 (stage 1 re-captured `fj2_base/runs.json`); RG3's run is pinned on that.
- The architect's "§5d item 9's '…' list" is §5e's J2 item 9 ("What '…' stands for" in §5d lists no consent
  flag); the flag joins that list.
- W-LOUD with the flag: the architect names stderr; the spec also puts the line in the creator's kit notes
  (MD11).

## Machine-check output

```
python3 -I scripts/trace-quote-check.py      4316 rows …; 199 pieces: 0 new, 199 allowlisted; 0 stale; 0 unparsed
python3 -I scripts/test_trace_quote_check.py Ran 22 tests … OK
git diff dd7cf5c7 -- scripts/trace-quote-allowlist.txt   +10 / −0, 10 rows, none a w14s2 row
  (fi_create_root_t6_no_role_form, fi_shapes_file_template_or_preset_blocks, m10a_kit_helper_all_mk1,
   m13a_create_flag_role, m13a_create_preset_default_delta, m13a_create_suggest_delta_default,
   m9_guard_dates_9min, p13s_move_step2_helper_runs, pr43_remint_heir_card_modes, w14s1_hdr_horizon_vectors)
python3 -I scripts/trace-runs-check.py       806 printed rows …; 11 name a test not found (10 mine, owed);
                                             0 new; 0 stale; advisory 0 not listed; 0 unparsed (exit 0)
python3 -I scripts/test_trace_runs_check.py  OK
bash scripts/api-stub-check.sh               at dd7cf5c7: exit 101 (cli stub, 61 errors: the open FOLLOWUP)
                                             at head:   "cargo check, clippy -D warnings and doc -D warnings (1.85.0) passed", exit 0
bash ci/code-docs-check.sh                   code-docs check: ok (414 files scanned, 1167 docs files)
python3 -I design/w14-tools/counts.py        exit 0
python3 -I design/w14-tools/rootletters.py   exit 0 (spec 103 lines from §1, TRACE 105 rows; code unchanged)
python3 -I design/w14-tools/sites.py         exit 1 at base dd7cf5c7 too (171 uncovered there): its rows hold
                                             the frozen note's 6b210222 line numbers, which master has moved past;
                                             it cannot exit 0 on any branch now without editing the frozen note
```

Citations (one script over the branch): §11.2's 148 tests-that-change names are 148 `fn`s in 45 test files
(0 missing); 18 paths in §11.2, 0 missing but the two new test files by design; 27 code identifiers cited
(`height_when`, `opening_lines`, `run_lines`, `opens_text`, `sweep_00`, `earliest_deadline_date`,
`delta_duration`, `role_why`, `parse_role`, `heir_card_modes`, `order_of_move`, `member_paths`,
`TEMPLATE_PRESETS`, `PRESET_PRIVACY`, `lock_words`, `axis_date`, …): 0 missing; TRACE fixture helpers (`fx_stdin`,
`fxkey`, `rn`, `ra`, `j3b`, `hs`, `record_of`, `md_encode_in_process`): 0 missing; 62 new row names distinct,
none an existing `fn`; TRACE Line cells filled by script from each quote (62/62). WORDING_REVIEW: 54 lines,
every piece found in the spec (0 missing). External facts: the band is arithmetic (570/630 s per block,
recomputed: 52,560 → 346.75/383.25 days; the note's §6.8 table reproduced: 1,000,000 → 2027-04-20/05-08;
1,260,000 → 2031-12-30/2032-07-16; 2,812,952 → 2060-01-17/2063-07-18); no BIP text is newly relied on (the
gift templates' sanity is checked by `create` itself, below; `after`/`older` encodings unchanged).

Printed commands today's `mr` runs (`mr 0.1.0-dev (dd7cf5c7)`, `CARGO_TARGET_DIR=/scratch/cache/w14-stage2-spec-target`):

```
mr child --network testnet --letters B MR1_CARD   j1,  FX1, empty pp   exit 0  "seat @0 letter B: … index 274147: matches"
                                                  j1,  FX1, pp "oops"  exit 1  "letter B (seat @0): not a child of this root as read: no words printed"
mr child --network testnet --letters D MR1_CARD   j1,  FX1             exit 0  "seat @1 letter D: … index 274131: matches"
mr child --network testnet --letters H MR1_CARD   j3b, FX3             exit 0  "seat @5 letter H: … index 274125: matches"
mr child --network testnet --letters F MR1_CARD   j3b, FX4             exit 0  "seat @4 letter F: … index 274152: matches"
mr child --network testnet --letters H MR1_CARD   j3b, FX4 (wrong root) exit 2 "mr: this root's mask does not list H: …"  (MD1)
create … --root-letters 0:none | :none | x:None | "1 :none" | none   exit 2, the `none` reason each (S3 M1's pin)
create <4 gift templates> --delta-blocks 52560                         exit 0 each (admitted: sane, sanity_check)
create owner-heir / gift / gift-solo / two-shape (Q fixtures, --delta-blocks 52560) set ids 991a8997f190336a,
  93948954d41b850e, 5842e27a293e9313, 85a1f858a1609aec (TRACE's fixtures)
role refusals today (exit 1 each): "`--role` value 3: unknown role (creator, heir, cosigner or helper); …",
  "role alice=creator lists no seed: its letters are mandatory (…)", "no role is the creator: add …",
  "create needs a --role per participant: NAME=creator|heir|cosigner:SEEDS or NAME=helper"
```

Proposed (new tokens, flag, keys; checked against the spec's own grammar, not runnable today): `--role
X=executor[:L]`, `X=gift:L`, bare `X=creator`, `--accept-creator-cannot-spend`, `--template-preset gift…`,
`--shapes` `name`/`fixed`.

## Tests that change, red by design

- **Tests that change:** spec §11.2 *Tests that change* (L35074 on): 148 tests in 45 files, each tagged d/b/k/t2/c2
  with the rule for its new value; measured by `design/w14-tools/stage2probe.py` probes d, b, k, t2, c2 (and c3,
  the full W-LOUD rule: the same 24 as c2) on the whole suite, 4,336 tests each, base 0 failing
  (`design/agent-reports/w14-stage2-probe.md`; probe t, which over-marked texts stage 2 keeps, is recorded and not
  used). Supplementary grep (moves step (2), T6 no-role): every hit is in t2's list.
- **Red by design at the head: none.** `cargo nextest run --locked --workspace` at the head: 4,336 run, 4,335
  pass; the one failure, `version_stamp::audit_a_version_line_matches_this_checkout`, is the run's artefact
  (built before the PR's commits) and passes rebuilt, with all 300 tests of the six spec-reading files.

## Must-decide (the spec is written to each recommendation)

- **W14S2-MD1** W-REGROW says "refuses, exit 1, on a wrong plate"; in stage 2 another root's plate exits 2
  (AT20, measured): (a) reword to "and refuses, printing no words, on a wrong plate or passphrase" (rec: true
  in stages 2 and 3); (b) keep, true after stage 3. Spec keeps the architect's text; TRACE leg gated MD1.
- **W14S2-MD2** AT22's and AT29's role-keyed texts with `gift`/`executor` until stage 3 (AT22's <replaced
  seats> omits a gift seat; no AT29 for a gift's root-made seat): (a) carry to stage 3 per the stage map (rec:
  both fail closed); (b) extend now with design note §2.9's texts.
- **W14S2-MD3** (i) the creator's name holds no other role: (a) refuse, text in §5c (rec); (b) allow
  creator + heir/gift on one name.
- **W14S2-MD4** (j) an executor with letters prints `executor` and is read as a co-signer by kind (rec) or
  is labelled "co-signer".
- **W14S2-MD5** (h) gift lag: (a) fixed `after(1312560)`, said in the table (rec); (b) 1,260,000 + Δ
  computed; (c) refuse another `--delta-blocks` with `gift`.
- **W14S2-MD6** the closing checklist's subjects change only on a run with an executor with letters or a
  gift role (rec: no churn elsewhere) or always.
- **W14S2-MD7** band forms: "≈ <d>" → "estimated between <e> and <l>" in place, "block <H> (estimated …)"
  where the line named no height, Q18's form for path openings (rec) vs the note's "block <H>, estimated
  between …" restructure everywhere; a height the tip reached keeps today's text.
- **W14S2-MD8** a carry-over successor (no `--shapes`) prints no name or `fixed` (rec) vs a `--shapes` of
  `name`/`fixed` lines only on carry-over successors.
- **W14S2-MD9** a gift role lists no `hot` (refused when read) (rec) vs the heir's `hot` rules for gifts.
- **W14S2-MD10** alone-spend cells read "alone, <when>", "with <names>, <when>", "never" (rec: one form)
  vs the note's mixed "alone: …"/"alone from …" and "with <name>" without <when>.
- **W14S2-MD11** W-LOUD with the flag also writes its line in the creator's kit notes (rec) or stderr only.
- **W14S2-MD12** T14 unchanged: names are not on the card, so Q17's "T14" cannot reach it (rec).
- **W14S2-MD13** W-REGROW's repeated `<L,…>`: the parenthesis lists all of path j's letters, each command
  its own root's (rec).
- **W14S2-MD14** stage 1 whole-diff M1, M2, M3 carried to stage 3 (it removes AT20, rewrites AT29, deletes
  AT21) (rec) vs fixed now in stage-1 terms.

Decided by the author (one reading fits; named so none is silent): a shape with no receivable epoch reads
epoch 0 in its tables; the block's lines carry no "shape <k>: " tag; a name of two or more roles is written
"<name> (<role>)" wherever a kit is named; a seat no role lists reads "(no role lists it) | - | …"; spending
paths are §6's signer paths of slot 0 at E in the "member (E, 0)" line's order, `<m>` the fewest signing seats;
the needs line's reason splits held seeds from root-regrown ones (the creator's root-made seats by root);
`name`'s text is read after `name` and one space, leading whitespace of the line dropped, trailing kept;
`<recipient>` of G16 is the name of the role listing the seat; a gift's hot-parent refusal reads "that gift
recipient …"; `synopses.txt` (stale since fold J) is not edited; the fold J guards' bases are edited in place.

## STOP

None.

## What the checks do not cover

- No code is built: no row is GREEN. The probes are markers: they find tests that pin a marked text, not
  tests that change only once the real blocks, band forms or W-texts exist (the 57 rows cover those), and
  probe c's warning showed no test pins stderr whole (`w14-stage2-probe.md` *Not covered*).
- Values the build must print are named, not given: the set ids of cards no stage-1 build makes (RG1, RG3,
  QSGA, QOHA), FX5's testnet B index, lead days, display ids of X/RN.
- The typed results are signatures (the stub compiles), not behaviour; their rows are owed to their PR.
- `sites.py` cannot measure this PR (frozen line numbers); a reviewer reads the "Change" sites by hand.
- No builder re-check of stage 2's sections against master was dispatched; every code and spec cite in the
  new text was re-read at `dd7cf5c7` instead.
- Left for the coordinator (not removed): `/scratch/code/shibboleth/w14s2-scratch/` (my scratch),
  `/scratch/cache/w14s2-probe-*` (nine clones) and `/scratch/cache/w14s2-probe-target-*`,
  `/scratch/cache/w14-stage2-spec-target`, and `target/api-stub-pinned` in the worktree.
