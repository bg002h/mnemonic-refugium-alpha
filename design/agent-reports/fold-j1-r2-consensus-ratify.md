# Fold J slice J1, review r2 consensus text: Fable ratification

Branch `spec/fold-j1`, head `37e953e2`, read-only; this file is the only
thing written, uncommitted. Ratified: `fold-j1-r2-consensus-text.md`
(Opus writer, round C). Spec, TRACE and FOLLOWUPS are unchanged since
`964edb15`, so the text's line numbers are current.

**Verdict: ACCEPT A, B, C and D. Three errata to the text as a fold
artifact (E1 machine-found, E2 measured, E3 a missing case). The three
residuals are deferred Minors; the depth-0 xpub is a pre-existing
Minor, not funds-relevant, filed on its own, not blocking J1.**

## How the checks were made

`cargo build --locked` at this head (`target/debug/mr`, 2 s, cached).
Re-runs live in `target/ratify/` (gitignored): `r1.sh` (mr and mk runs),
`sim.py` (a scratch copy of the spec with S1 to S5 applied, by exact-once
regex matches of each old text with whitespace and blockquote prefixes
normalised, and a scratch TRACE with the changed and new rows' quotes),
then `python3 scripts/trace-quote-check.py --spec … --trace …`. The
writer's own outputs in `target/arch/` and the earlier round's in
`target/oof/` were re-read where a re-run would only repeat them (the
cards and seeds there are the critiques' scratch fixtures). The chain
flags are not built, so every chain row stays RED; only the one-card
guards are runnable, and those were run or re-read.

## 1. The four crossed points

| point | mark | what was re-run or re-read |
|---|---|---|
| A. one passphrase clause inside AT5 | **ACCEPT** | `c_A1_records.err`: two records in `--keys`, the refusal names `record 1` only and prints one `mk encode` ("one record per run" is a fact of the code, correctly stated). `c_A2_hotrec_only` and `c_A3_rerun`: the hot device's record at m/270028'/1'/2' is refused as `record 2`, its `mk encode` mints the plate that equals HN's kit @2 plate byte for byte, and the rerun exits 0 with "…; your seed: @1):". The clause's print condition is AT4's, so no AT5p placement case opens. The no-fingerprints dead end is stated in the parenthetical and is the `mr-m11-passphrase-prompt` gap, not J1's. |
| B. the hot-child gloss in AT4 and AT5, M-5 closed | **ACCEPT** | `c_B1_erin_narrow` (exit 1, "seat @2, letter J: no seed and no plate given (record 2 at its path confirms …)"), `c_B3s_eve_narrow_emptyseeds` (clap, exit 2), `c_B2_erin_broad` and `c_B4_eve_broad` (exit 0, Alice's address). AT4 works only under the broad reading, so the AT4 gloss is part of the I-1 fold, not a Minor fixed on its own. One wording in both places is right. |
| C. Pubkeys-keyed plates kept, copy-or-mint, never filled from the entry | **ACCEPT** | Re-run (`r1.sh` step 1): the "policy key @0:" xpub of `c_k_noplate.out` (`tpubD6NzVbkrYhZ4X…`, the TLV's key and chain code at depth 0) given to `mk encode --xpub … --origin-fingerprint 5bd0c5f2 --origin-path "m/270028'/1'/0'" --policy-id-stub 9229657a`: **exit 1**, stderr "error: xpub origin-path mismatch: xpub depth 0 / child 0 vs origin_path depth 3 / last Some(Hardened { index: 0 })". The same command with the plate run's xpub (`tpubDCeWiDZt…`, depth 3): exit 0, a plate. So a line filled from the entry prints a command `mk` refuses, and `create` cannot fix it (the parent fingerprint at m/270028'/1' is not derivable from the TLV). `kits.rs:3173-3180` (`mk1_seats`) exempts no keyed seat, so old kits hold the plate and skipping would make new kits differ. The decision is the only sound one. |
| D. card order of the run, new card last; Eve's row | **ACCEPT** | `mk encode --help`: "Stub order is on the wire". Under the run's order both A's and A2's lines for B's @0 key give N0, N1, A0 (one key, one string); new-card-first gives two strings. `HN2.out` L237-239: "kit eve (co-signer): ms1 plates: hot child 24/0 of seed B / mk1 plates: seats @0, @1", so on HN1 her part lists @0, @1 and HN's @2 (child 24/0, which `hot` does not hold). The writer's corrections to both critiques' A rows (seat @1's kits "alice, carol, dan") and to Fable's SE row are right by the same rule. `--seeds` on a chain run "checks the keys' letters but supplies no key" (SPEC L20135), so the "run holds" list (`--keys`, `--hot-key`, the new card's hot child) is complete; HN1's @0 and @1 come from its `--keys @0=B0r0 @1=D1r0` (TRACE L6281-6282). |

Further pins re-run: HN, `member --shape 1 --for-spend --as policy
--seeds "<B words>" "<D words>"`: exit 0, stdout's first line exactly
"policy (for registration on a signer holding one of seats @0, @1, @2):"
(no "your seeds" suffix when every seat is the runner's), as the
`fj1_add_at5_hot_shape_runs` row pins for Alice; shape 0 gives "… @0,
@1):". The SE one-card guard: the copy-or-mint command for seat @2 with
F2r0's xpub and N's shape-0 stub (`9229657a`) mints N's kit @2 plate byte
for byte; `mr export <N> --seeds "<C words>" --keys <N's @0 plate> <that
plate>` + tip exits 0 and its 13 descriptors equal the `--seeds B C F`
run's; `mr verify` with the same exits 0. The NP/B′ seat-check guard
(`target/oof/p1_NP_alice_wrongB*`): without values, exit 0 and "seat @0:
unconfirmed"; with Alice's @1 and @2 values, exit 1 and "… no value given
here names seat @0 (seed 1): a wrong seed …". Alice's kit notes give
values only for seats she holds no seed for (`kits.rs:749`), so the
chain row's "her seat-check values" reaches that text and not the
`sc0` form.

## 2. The whole text as a fold artifact

- **Old texts.** Every old text of S1 to S5 matches the spec at
  `37e953e2` exactly once (blockquote `> ` prefixes stripped for the
  Build impact entries, which the fold editor must do too). The
  FOLLOWUPS olds (L3110, L3132, L3133, L3143) and the TRACE preamble old
  (L6093-6094) match. Fixture anchors ("after the X bullet", "after the
  HS bullet") resolve.
- **Printed commands.** Every flag in the new AT4, AT5 and the two part
  lines is real or J1-declared (r2's check 1 table still holds; nothing
  new is printed). `mk encode` requires a stub, and every printed form
  carries `<stubs>`.
- **TRACE rows.** Each row names a concrete fixture; each runnable-today
  guard carries an exit code measured by the writer or re-run here.
  Chain rows are RED. Two pins are wrong (E1, E2) and one cell is
  undecided (E3).
- **Quote gate (machine-checked).** Old TRACE against the simulated new
  spec: 3 new misses (L6237, L6240, L6241). With the text's row changes:
  **1 new miss remains, L6237** — the writer's "the quote is unchanged
  … stays a substring" is false, because the new gloss turns "one quoted
  value each)" into "one quoted value each, the hot child's …" and the
  checker strips only ` ,.;:` from a piece's ends, not `)`. With E1
  applied: 0 new, 194 allowlisted, 0 stale (the baseline). All five new
  rows' quotes are found.

### Errata

**E1 (gate-blocking as written; TRACE).** `fj1_add_at4_runs`, L6237,
the quote column. Old: `"KIT_SEEDS this kit's seeds (words or ms1 plates,
one quoted value each)"`. New: `"KIT_SEEDS this kit's seeds (words or ms1
plates, one quoted value each, the hot child's own ms1 plate among them
where this kit holds it)"`. In the text's §3 "Rows": "**L6237
`fj1_add_at4_runs`**: the quote is unchanged." becomes "the quote becomes
… (above)", and "The quotes of L6237, L6239, L6244, L6274 and L6303 stay
substrings" drops L6237.

**E2 (a pin today's code fails; TRACE).** New row
`fj1_add_at5_passphrase_route`, the hot-parent case. Old: "`--seeds "<D
words>" --keys <B's @0 plate of HN> "<X1rec>"`: exit 1, stderr begins
"mr: record 2:"". New: "…: exit 1, stderr holds "mr: record 2:"".
Measured (`c_A2_hotrec_only.err`, re-read): when words are given, the
first stderr line is "seed 1 read as English: …", and the refusal is the
second. The two Dan pins "stderr begins "mr: record 1: …"" give no seed,
so they are not refuted by this, but they are unmeasured on a chain run;
"holds" there is the safer verb (Nit, writer's call).

**E3 (missing case; SPEC S4 and four rows).** The part lists what a kit
new to the set needs, but lists no ms1 plate for a seed the kit's role
lists that the main list does not give: an unchanged seat's seed
(Erin, `heir:C` at SE, needs seed C; Erin, `cosigner:D,hot` at HN1E,
needs seed D), and the kept hot child at a `hot` kit on an addendum or
a carry-over that keeps the hot seat (that child's ms1 plate is printed
only for "a successor's new hot child"). "A role holds a chain key whose
letter it lists" presumes the kit has the seed, which only the main
list's new or changed seats supply (L21075-21080's "one change"; TRACE
L6244, L6274). The text's own rows paper over it ("Erin's kit so made
(C's words, …)"; the hot row's main list "ms1 plates: … hot child 24/1
of seed B", an ellipsis in a pinned line). Outcome without the fix: a
loud `mr verify` refusal at order step 2 ("seat @1, letter C: no seed and
no plate given"), no wrong result; it is Important by the severity table
(missing case in the part whose purpose is completeness) and cheap to
fold now, since S4 is being rewritten.

- S4, after `or "if this kit is new to this set: mk1 plates: none".`
  insert: `Where the kit's role lists a seed whose ms1 plate the main
  list does not give (a seed the new card keeps, or, when it lists
  \`hot\`, a hot child the new card keeps), the sheet prints a third
  line, "if this kit is new to this set: ms1 plates: seed <L>, …", the
  child labelled as the main list labels it, each minted from its words
  as §5c *Making a lettered seed* mints it (\`ms encode --phrase -\`), by
  a holder of those words; \`create\` prints no line for them.`
- S4, "The sheet prints two lines right after its "mk1 plates:" line"
  becomes "The sheet prints two lines, and a third where the rule below
  gives one, right after its "mk1 plates:" line"; "prints neither line"
  becomes "prints none of them".
- `fj1_add_kit_sheet_new_kit_part`: after each sheet's two lines, Alice's
  "if this kit is new to this set: ms1 plates: seed B", Bob's "… seed C",
  Carol's "… seed F"; Dan's sheet has no third line (G's ms1 plate is in
  his main list).
- `fj1_succ_kit_sheet_new_kit_retired_seat`: Erin's "… ms1 plates: seed
  C", Alice's "… seed B"; Carol's none.
- `fj1_hot_kit_sheet_new_kit_part`: Erin's and Eve's main lists read
  exactly "ms1 plates: hot child 24/1 of seed B" (no "…"); Alice's third
  line "… ms1 plates: seed B, seed D", Bob's "… seed D", Erin's "… seed
  D"; Eve's none.
- `fj1_kit_sheet_new_kit_keyed`: "the same seats as A's" becomes "the
  same seats and the same ms1 lines as A's".
- Build impact (19) and FOLLOWUPS (19): add "the third part line for a
  listed seed's ms1 plate" after "the two part lines".

Erratum count: **3** (E1, E2, E3), plus one Nit inside E2.

## 3. Grades

- **R2C-1** (AT4 lacks "leaving `--seeds` out"): **deferred Minor.** The
  outcome is clap's usage error, exit 2, naming the flag; AT4's gloss
  predates this fold. Not worse than silence.
- **R2C-2** (a sealed heir's bag count and "the mk1 plates above"):
  **deferred Minor.** A label count; no row pins it; no wrong result.
- **R2C-3, the pre-existing depth-0 xpub in `member --for-spend --as
  policy` for a Pubkeys-keyed seat with no plate or seed:** **Minor,
  pre-existing, not J1; file it on its own; does not block J1.** It is
  not funds-relevant: the TLV carries the seat's real key and chain
  code, so every child key and address the policy derives is identical;
  only depth, parent fingerprint and child number differ. A signer
  either registers it (same addresses) or refuses it at registration,
  the discoverable moment; it cannot register a *different* key. `mr`
  already says so ("seat @0's xpub text is the card's master form: it
  will not match seat @0's mk1 plate or another participant's policy,
  by design; compare its seat check", `c_k_noplate.err`), and old kits
  hold the plate. Confirmed by re-run: `mk encode` exit 1 with the
  mismatch text; the plate's depth-3 xpub, exit 0. The open item is
  whether `upgrade`'s own mint lines for keyed seats print that form,
  which the FOLLOWUP should name.

## Not re-run

HN1E, SE and AP chain rows (flags not built). `b.sh`, `a.sh` and the
`p1_*` runs were re-read, not re-executed; their scripts and outputs are
in `target/arch/` and `target/oof/`.
