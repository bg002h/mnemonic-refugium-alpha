architect w1-b29: 14 answered; 1 prior rulings changed; 1 for Brian

# Architect: W1 spec r1, the B29 cluster and the open design points (2026-11-15)

Architect: Claude Opus 5.5 (claude-opus-5-5), agent type analyst. Question file
`coordinator/briefs/architect-w1-b29-cluster.md`; standing brief `architect-standing.md`.
Inputs read: SPEC_mr_sitting.md @8e208e387 (spec text = bd84900e6, `git diff` empty);
review-w1-phase0-r1.md, review-w1-sitting-r1.md (every Important read in full); rulings
B29/B45/B48-B50 and W-walk-12 (status/brainstorm-seed-utility.md L86, L147, L161-175, L292-297);
mr master 4e927cc7 for every shipped line cited. Probes ran in /scratch/cache/arch-w1-b29-probe.
Line cites are `SPEC` = design/SPEC_mr_sitting.md@bd84900e6 and `@4e927cc7` for shipped code.

## Q1. The B29 cascade (Brian's fork; B29 stands until he rules, B45)

**The cause, checked.** Every shipped check that walks a grown or hot child derives it bare:
`parentage.rs@4e927cc7:L460-461` (`parent.bip85_child(..)`, then `master_fingerprint()`, no
passphrase); `mr verify --seeds` takes no seed passphrase (`verify.rs@4e927cc7:L66-73`, `--passphrase`
`requires = "hot_record"`). B48 fixed `mr child` by asking on a failed letter, but the root's
yearly checks are run by the creator alone ("A heir never rehearses the root", root_procedures.in
L723-725), and W-walk-12 makes a seed's own passphrase known only to its holder. So the findings
are one defect: a passphrase on a seed whose root-wide checks someone else runs, or that a tool
cannot be told. I found one more instance neither reviewer lists (N-1, Important under (a) only):
`mr-sitting verify` of a root plate asks every grown key's own passphrase and requires each child
to match (SPEC L644-646, §12.3); ST-RR-07 (SPEC L1154) sends the creator there for a `verified no`
root. Alone, she answers an heir's prompt empty and gets ST-V-04 "does not match" for a good plate.

**Options.**

(a) **Carry B29 everywhere.** Changes: `mr verify --seeds` asks on a bare-failing seed (new ST-C-24,
new §14.11, `api` request field); `mr verify`'s parentage form asks the hot child's own passphrase
on a bare mismatch (ST-C-25, `VerifyRequest` field, `sit` answers from RAM: sitting I-11's STOP-11
(a)); §14.9 item 4/5 gain an "unchecked" outcome for an empty answer in a `--check` run (ST-C-26
`letter <L>: not checked: its own passphrase was not typed`, counted neither matched nor failed;
changes B48's exit rule); ST-RR-15, ST-C-07, ST-C-13, ST-C-17 gain "type it if you hold it, else
leave it empty (that seed's holder rehearses it)"; ST-C-18 = phase-0 reviewer's option (1)
(reopens B50 STOP-10); ST-C-08 = phase-0 I-6's text; ST-C-20..23 = the four hot texts of phase-0
I-7 (kits.rs L1569, kitrun.rs L214, hotrun.rs L1099, codec export.rs L1120, all found at
4e927cc7); §12.3 root form: an empty ST-PL-16 leaves that child unchecked (N-1); manual lockstep for
all of them (§21 items 16, 19, 20); rows `ms_verify_seed_pass`, `ms_child_pass_empty_check_unheld`,
`ms_sit_hot_passphrase_closing`, `ms_verify_root_unheld`, `ms_stop7_*` for ST-C-20..23,
`ms_rr_remint_grown_passphrase`. Holder steps added: heir types the passphrase at every plate
check of that seed; heir rehearses it yearly on the signer (a new procedure step); creator presses
Enter once per such seed in every rehearsal, restore and regrow, and cannot regrow a lost heir
plate alone (J11 needs the heir present); phone holder types the hot passphrase for a `later`
closing check and on every phone restore. Build: two new `mr verify` prompts, one changed `mr child`
exit rule, ~9 new texts, manual. Kills all six findings and N-1.

(b) **Narrow B29.** Two independent cuts:
- (b1) *Own passphrase only on a grown key whose role is `creator` and whose person is its root's
  person* (heirs, co-signers and executors bring or draw a seed if they want one). That key has no
  plate of its own (ST-PL-13, SPEC L599-600) and its root's holder is the only person who runs the
  root-wide checks, so she knows every passphrase they ask. Kills phase-0 I-1, I-2, I-6 and N-1;
  makes B50 STOP-10 (a) and ST-C-18 true as written; matches the shipped item 5 sentence kept by
  STOP-9 ("An heir who wants a passphrase brings an independent seed of their own",
  root_procedures.in L80-82). Loses: an heir's or co-signer's passphrase on a root-grown seed (their
  alternative: a drawn seed with a passphrase, which loses regrowth from the root plate).
- (b2) *No own passphrase on the phone wallet seed.* Kills phase-0 I-7 and sitting I-11 (the four
  shipped texts become true again; `api::verify`'s bare derivation is right). Loses: a BIP-39
  passphrase on the phone wallet; a `HOT SEED` plate (hot-plate yes) alone then spends the phone
  wallet. The parent's holder can regrow it anyway (BIP-85), so it only ever guarded the plate.
- Both cuts: only phase-0 I-8 remains (a row; the creator's own grown seed still re-mints with
  `--passphrase`).

(c) Rejected in one line each: the creator also learns every heir's passphrase (secret in two
heads, creator memory burden, contradicts W-walk-12); full M7 reversal (no grown passphrase at
all: reverts B48-B50 already written and drops the creator's signer passphrase, which (b1) keeps at
no further cost).

**Recommendation: (b1) + (b2) ("b3").** Both (a) and (b3) give correct results; (b3) adds no holder
step, adds no `mr verify` or `mr child` change and removes nine texts, while (a) adds four recurring
holder steps and a changed B48 exit rule. What (b3) gives up is a feature the shipped design already
steers heirs away from, and a passphrase on the smallest wallet of the set.

**What changes under (b3)** (fold; no shipped text changes beyond what B48-B50 already wrote):
- SPEC §8.4 L483, "Before its passphrase: ST-PP-05 (B29). Its fingerprint and xpubs use its own
  passphrase." reads "A grown key whose role is `creator` and whose person is its root's `person`:
  ST-PP-05, then its passphrase (§10); its fingerprint and xpubs use it. Any other grown key is asked
  no passphrase and has none (B29 as narrowed by Brian <date>)."
- §8.5 L494, "Found: ST-HOT-04; its own passphrase (§10, with ST-PP-05 first)." reads "Found:
  ST-HOT-04. The phone wallet seed is asked no passphrase and has none."
- §10 L585-587: first bullet ends "…, but the seeds the second bullet exempts"; second bullet reads
  "A grown seed whose role is `creator` and whose person is its root's `person`: ST-PP-05 first
  (B29). Every other grown seed and the phone wallet seed: no passphrase is asked (none)."
- §5 L369-370 "`hot-key` fingerprint = the child's master fingerprint with the child's own
  passphrase" reads "… the child's master fingerprint (the child has no passphrase, §8.5)".
- §11.2 step 3 and §12.3: ST-PL-16 "for each of its grown keys" reads "for each of its grown keys
  that §10 asks a passphrase"; §12.3 "Hot: the child with its passphrase" reads "Hot: the child".
- ST-PP-05 (SPEC L1093): "from <root <n> or seed <P>>'s plate" reads "from root <n>'s plate".
- Row `ms_sit_grown_passphrase` (L1427) moves to key B: "as above, key B passphrase `x` | ST-PP-05
  before B's prompt; I2 key B fingerprint with `x`; `child B` the same; no passphrase prompt for D
  or for the phone wallet seed". plan-full stdin loses D's and the phone seed's passphrase lines.
- Phase-0 I-8's row in every option (EXACT as the reviewer wrote it). J1p's fixture (D, heir,
  `own-pass-D`) stays: `create` and `mr child` cannot tell roles from a passphrase, so their rows
  test the mechanism; a fixture the sitting never writes is still a valid `create` input.
- §22: STOP-11 records Brian's ruling; STOP-10 stands as written (now true).
- W2 (mr-gui) note: the planning screen offers no passphrase choice for those keys (it has none
  today; passphrases are typed in `sit`). No other spec or shipped text changes.

**Run evidence.** None of these rows can run before the build: `create --root-record`, `mr-sitting`
and the new prompts do not exist at 4e927cc7 (each row fails there by an unknown flag or a missing
binary). What I ran: the bare derivation and the missing seed passphrase are at the lines quoted.

### Who said what (lesson 38)

| Finding | Phase-0 reviewer's fix | Sitting reviewer's fix | Fold STOP text (B48 / B49 / B50) | This report |
|---|---|---|---|---|
| P0 I-1 heir plate check | ST-RR-19: span "ms1 plates of every seed given no passphrase of its own …"; §22 STOP for an empty `--seeds`; row | not raised | STOP-5 (B48 source, fold-phase0 L99-105) was `mr child` only; §14.6 kept the heir check "unchanged (B41)" | (b3): moot (heir seeds have none). (a): `mr verify --seeds` asks on fail (ST-C-24), printed line unchanged |
| P0 I-2 root rehearsal / heir passphrase | (1) ST-C-18 "rehearsed by its holder … on the signer"; (2) empty answer = "not checked", B48 exit rule changed: a STOP | not raised | STOP-10 (B50): "(a) the yearly root rehearsal already types it and fails on a wrong one" | (b3): STOP-10 (a) becomes true. (a): both (1) and (2), plus ST-C-13 and §12.3 (N-1) |
| P0 I-6 regrow promise (ST-C-08) | text: "a grown seed whose holder gave it a passphrase you do not know cannot be regrown by you …"; W-LOUD a product call | not raised | STOP-7 (B49, stop5 fold L105-107) put K78 in §14.10 as ST-C-08 | (b3): moot. (a): reviewer's text, EXACT |
| P0 I-7 four hot "no passphrase" texts | ST-C-20..23 in B44 form, or a STOP against B29's "(and hot children)" | (as I-11) STOP-11 (b) "asked no passphrase in W1" | none: §14.10's examined list names no hot text | (b3): texts true, no change. (a): ST-C-20..23 as the reviewer wrote |
| P0 I-8 re-mint never run | row `ms_rr_remint_grown_passphrase` | not raised | STOP-5: re-mint "these words carry none" is wrong: text only | every option: the reviewer's row, EXACT |
| S I-11 hot passphrase fails closing check | (I-7's alternative: STOP against hot passphrase) | STOP-11 (a) `mr verify` asks the hot child passphrase; (b) no hot passphrase; row | none | (b3) = STOP-11 (b). (a) = STOP-11 (a) (ST-C-25) |
| N-1 `mr-sitting verify` root form (new) | not raised | not raised | none | (b3): moot. (a): empty ST-PL-16 = child unchecked |

## Q2. The other Importants

EXACT = a Sonnet folder transcribes the reviewer's fix with no choice. Q1-independent unless said.

**Phase-0 I-3 (hot search, root-made parent): ruling.** Refuse (create's plate lines for that child
are suppressed in this run, §14.6 L831, so allowing it mints an unengraved hot seat). §14.4 new
row after "the rest of the run": "hot search (`--hot-child <L>:<len>` without `--hot-record`) where
`<L>` has a `child <L>` line in the hand-back | refused after the record check, exit 1, ST-RR-19, no
card". §15 ST-RR-19 | E | ``` `--root-record` <path>: seed <L> is root <r>'s child: this run makes
no hot child of it; give the one the sitting made, from the hand-back's `hot` block, with
`--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp` ``` (exit 1). §14.7
adds ST-RR-19 to the exit-1 list; §14.8 maps it; row `ms_rr_hot_search_refused` as the reviewer
wrote it. Same in (a) and (b3) (in (a), I-1's text takes ST-C-24, not ST-RR-19).

**Phase-0 I-4 (ST-RR-05 tie): EXACT.** Append "; on a tie, the lowest-numbered item below" at L745;
the tie case as the reviewer wrote it (items 2 and 4 both name the `child C` line; (b) wins).

**Phase-0 I-5 (§19 `G_RS_REHEARSAL_BASE`): EXACT.** Checked: `fj3_kits.rs@4e927cc7:L388-394` asserts
the line equals `g_successor_rehearsal_head` then puts `G_RS_REHEARSAL_BASE` in its place, and
L588-597 compares the result's SHA-256 with the frozen base; editing the constant fails that row.

**Sitting I-1 (`PUBLISHED_TEST_SEEDS`): ruling (changes AW 6's new-list clause).** Ran: a
whitespace-run extractor over SPEC_refugium_mr1.md and TRACE_mr_v0_1.md @4e927cc7 with the BIP-39
checksum (vendored english list, 2048 words) finds exactly two whole 24-word mnemonics, spec
L14945 (`anxiety able … joy`) and L14956 (`anxiety abandon … bind`); TRACE prints none whole
(its others are abbreviated, `abandon ×23 art`). Their bits 19-255 are
`0ab11a6c…88bb` and `0000008020…0500`, both in K10 (`spec dice vector`, `spec pills vector`;
`in TAILS: True` for each). A match on bits 4-255 implies one on 19-255, so the new list refuses
nothing K10 does not: drop it. §9.5 L552-554 reads "drawn, the input or entropy bits 19-255 in
`PUBLISHED_TEST_TAILS` (K10): ST-D-17." Row L1417 reads "drawn coins: 15 `T`, then the 237 flips of
K10's `spec coins vector` input | ST-D-17" (bits 19-255 = its tail `0aaa…`, §9 L516). L1467 drops
"or `PUBLISHED_TEST_SEEDS`"; §21 item 2 is deleted (renumber not needed: mark "withdrawn").
Widening to BIP-39's reference vectors rejected: a typed input is caught by K10's raw-input check.

**Sitting I-2 (root draws screens): EXACT.** Checked `root.rs@4e927cc7:L64-80`: the three prompts
and TOSS_RULE are as the reviewer quotes; `DICE_MIN` gives "at least 92".

**Sitting I-3 (dice-hand root): EXACT.** `root_from_draws` reads only its `source` and string
(`mr-codec/src/root.rs@4e927cc7:L50-64`) and Coins accepts `H`/`T`/`1`/`0` (L87), so the
reviewer's `run_with_input` split and `1`->`H`, `0`->`T` string are well-formed.

**Sitting I-4 (I8 parsing): EXACT.** Checked: `--network` is `global = true` (main.rs L59) and
`parse_cli` (L202-247) does the pre-processing and `record_order`. New Minor for the fold: `parse_cli`
sets process-wide `OnceLock`s (L207, L214, L221, L231, `let _ = …set`), so a second I8 read after
an ST-CI refusal keeps the first one's values; harmless for K14's form (no `--seat-check`), wrong
only if mr-gui writes one: record it, no ruling.

**Sitting I-5 (ST-CL-01/02 plate that does not exist): EXACT.** Same in both Q1 options.

**Sitting I-6 (hot child letter A): EXACT.** Checked `history.rs@4e927cc7:L672-677`: only the
parent's own letter and `taken` are skipped.

**Sitting I-7 (mlockall vs the 64 MiB worker): EXACT, probe re-run.** C probe (pthread 64 MiB
stack, host `ulimit -l` 8192): mlockall first: `ok`, then `spawn 64M after: Resource temporarily
unavailable`, `malloc16M: NULL`; worker first: `spawn ok`, `mlockall on worker: Cannot allocate
memory`, malloc ok; `MCL_ONFAULT` first: same failure as mlockall first (no escape). `prlimit
--memlock=8388608 true` rc 0. Worker-first plus ST-HARD-01 stripped in parity is the only order
that cannot abort. FYI, not a ruling: the mr-sitting-stick image (B32) owns raising
`RLIMIT_MEMLOCK` so the stick does lock; the image spec should carry it.

**Sitting I-8 (TUI vs line mode for `root`/`child`): ruling** (the reviewer's text says `mr_cli`'s
run "prints the history line"; only `mr root` does, root.rs L64; `mr child` prints none: grep of
mr-cli/src at 4e927cc7). §3.3 step 7 reads "`sit` and `verify` only: **Mode** (§3.7); …". §13.1
and §13.2 each add: "`root` and `child` never use the TUI and print no ST-START-05: their stdin,
stdout and stderr are `mr_cli`'s run's (`mr root` prints K17 itself; `mr child` prints none)."

**Sitting I-9 (ST-V-07 selector): EXACT.** **Sitting I-10 (key A grown): EXACT** (checked
`bip85.rs@4e927cc7:L197`, "a grown letter is B to P …").

**Sitting I-11: Q1-dependent**: (b3) moot, STOP-11 (b) as ruled, §5/§8.5 text above; (a) STOP-11
(a) as the sitting reviewer wrote it, prompt ST-C-25 ``` the hot child's own passphrase, if it was
given one (empty for none; not shown): ```.

## For Brian (1)
1. The Q1 fork, B45-style STOP: (a) carry B29 everywhere, or (b3) narrow it to the creator's own
   grown key (no own passphrase on heir/co-signer/executor grown seeds or the phone wallet seed).
   Recommend (b3). Under (a), B48's empty-answer exit rule and B50 STOP-10 change too (in the fork).

## What changes and fold needed
Fold needed (Sonnet can do every EXACT item and every ruled text above; the Q1 block waits for
Brian). Prior ruling changed by me: AW 6's `PUBLISHED_TEST_SEEDS` clause (subsumed by K10, run
above). B29, B48, B50 unchanged until Brian rules.

## Essential files
- design/SPEC_mr_sitting.md L369-371, L480-500, L548-556, L583-601, L626-647, L777-801, L817-855,
  L889-944, L1093, L1154, L1176, L1417, L1427, L1631-1695
- design/agent-reports/review-w1-phase0-r1.md L10-60; review-w1-sitting-r1.md L11-160
- coordinator/status/brainstorm-seed-utility.md L86-88, L147-175, L292-297
- crates/mr-codec/src/app/verify/parentage.rs@4e927cc7 L450-470; crates/mr-cli/src/verify.rs@4e927cc7 L60-75
- crates/mr-codec/src/root_procedures.in@4e927cc7 L76-82, L720-747
- crates/mr-cli/src/main.rs@4e927cc7 L200-247; crates/mr-cli/src/root.rs@4e927cc7 L53-110
- crates/mr-cli/tests/fj3_kits.rs@4e927cc7 L353-397, L588-598

Counts: 14 answered (Q1; phase-0 I-3, I-4, I-5; sitting I-1..I-10), 1 prior ruling changed, 1 for
Brian; new findings 0C / 1I (N-1, under Q1 (a) only) / 1M (I8 `OnceLock`s).
