r2: 0C/2I/2M/2N

# mr-batch-2 spec, review r2 (Opus xhigh): mr PR #115

Reviewer: Opus, independent adversarial review, brief `coordinator/briefs/batch-2-spec-r2.md`.
Read-only on `spec/batch-2` at `96c90a77` (base `3b84e918`), the whole artifact (`git diff 3b84e918..HEAD -- design/ scripts/`).
Probes: a detached worktree `/scratch/cache/batch2-r2/wt` at `96c90a77` with one scratch test file on `fj1_common` (testnet test seeds, `own_seed(L, i, "pp-test")` for passphrase seeds), built in `/scratch/cache/batch-2-spec-target`, plus shell runs of that `mr`, ci-tools `md 0.20.3` and `mk`. The worktree was removed with `git worktree remove --force` and the scratch with `rm -r -- /scratch/cache/batch2-r2`. Nothing tracked was edited or committed.

**Fold accounting.** Of these findings, fold r1 (`99510426`, Opus xhigh, transcribing the Opus architect's batch2-r1 texts) authored 1 I, 2 M and 1 N. The author commits (`16c24107`..`e353ec81`, Opus xhigh) authored 1 I and 1 N, and fold r1 kept that I unchanged.

## Important

### I-1 [fold r1] AT4's passphrase fallback prints a `mr verify` that cannot print the seat check, and names an extra plate that a set with kits may not have

**Location.** SPEC §5d AT4 L21629-21634: "give instead that seat's extra mk1 plate and `--seat-check SEAT=sc:X`, … X from the "record K → seat SEAT, sc:X" line that `mr verify <card strings> --network <net> <chain cards> --seeds "KIT_SEEDS" --keys "SEAT=RECORD"` prints". The same text is in errata E60 item 4 (L14857), WORDING B2-W6 and TRACE `p13s_at4_passphrase_runs` (the CO leg). It is the architect's batch2-r1 I-2 text, transcribed faithfully. A decided text whose printed command fails is still a finding.

**Failure (a), measured: a creator-only set with two passphrase seeds.**
- CO2 = CO with `--passphrase 2=pp-test` added and `@1=` C's pp-test record. CO2A is its addendum `wsh(multi(3,@0,@1,@2))`.
- AT4's fallback for @0 at Alice's kit, as printed: `mr verify <CO2A> --network testnet --card <CO2> --seeds "<F>" --keys "@0=<RB>"` gives exit 1.
- It prints "no seat check printed: seat @1 has no key in this run, and a seat check covers every seat's key", then "record 1 → seat @0" with no `sc:`, then "mr: seat @1, letter C: no seed and no plate given …". So there is no X to copy.

**Failure (b), measured: the seed is shared with a co-signer.**
- SH = `alice=creator:B,C`, `bob=cosigner:B,F`, with `--passphrase 1=pp-test` on B. Its card equals OH's (7efe56fbbb11dd61), since roles are not on the card.
- SH prints "2 kit mk1 plates + 0 extra plates", so no extra plate for @0 exists.
- SHA (`wsh(multi(2,@0,@2))`, the same card as OHA) prints no "mk1 plate for seat @0" line, so the fallback applies and names a plate that does not exist.
- Its `mr verify` at Alice's kit, as printed (`--seeds "<C>" --keys "@0=<RB>"`), gives exit 1: "no seat check printed: seat @2 has no key in this run …". Alice's kit plate for @2 is not in the printed `--keys`.

**What runs (measured).**
- (a) `--keys "@0=<RB>" "@1=<RC>"` in one run gives exit 0, "record 1 → seat @0, sc:8567-…" and "record 2 → seat @1, sc:c789-…". Then `mr address <CO2A> … --seeds "<F>" --keys <extra plate @0> <extra plate @1> --seat-check @0=sc:8567-… --seat-check @1=sc:c789-… --card <CO2>` gives exit 0, `tb1q2eh8t9ml0qqmn7fz2r2xylasecwr03huf0msympfjrwgrasew7hqw3rpxw`.
- (b) `--seeds "<C>" --keys "@0=<RB>" <her SH @2 plate>` gives exit 0, "record 1 → seat @0, sc:8ecd-fa30-d158-b4e6-a101-c0ec-a25e-9213".
  - Then `mr address <SHA> …` with these inputs gives exit 0, `tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw`:
    - `--seeds "<C>"`;
    - `--keys` with the @0 plate from `mk encode --xpub <RB's xpub> --origin-fingerprint 1b2d827a --origin-path "m/270028'/1'/0'" --policy-id-stub 9229657a --policy-id-stub 205fd1f3 --policy-id-stub a235ee75` (the stubs `mr decode` prints for SH and SHA) and her @2 plate;
    - `--seat-check @0=sc:8ecd-…` and her `e10cd16a10e650a3:@2=…` value.
  - `mk encode` with no stub is refused: "at least one of --policy-id-stub or --from-md1 is required".

**Grade.** Each failure is closed (exit 1, named), but the printed command fails as printed, so likelihood (2) fails and the grade is I. Each state is ordinary for this clause: the fallback exists for sets where no other kit holds the plate, and those are creator-only sets and seeds shared with another holder.

**Fix.** In §5d AT4, E60 item 4 and B2-W6, replace "give instead that seat's extra mk1 plate and `--seat-check SEAT=sc:X`, SEAT the seat (`@0`, `@1`, …) and X from the "record K → seat SEAT, sc:X" line that `mr verify <card strings> --network <net> <chain cards> --seeds "KIT_SEEDS" --keys "SEAT=RECORD"` prints, RECORD the `[fingerprint/path]xpub` record that seed's signer exports at that seat's origin path;" with:

> give instead that seat's extra mk1 plate or, where this set minted none for it, the plate `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH" --policy-id-stub STUB …` mints, XPUB, FP and PATH those of RECORD and one `--policy-id-stub` for each stub `mr decode` prints for a card of this set whose shape uses that seat, and `--seat-check SEAT=sc:X`, SEAT the seat (`@0`, `@1`, …) and X from the "record K → seat SEAT, sc:X" line that `mr verify <card strings> --network <net> <chain cards> --seeds "KIT_SEEDS" --keys KIT_PLATES "SEAT=RECORD" …` prints, one quoted `SEAT=RECORD` for each seat this clause names so, all in one run (it prints a seat check only when every seat has a key), RECORD the `[fingerprint/path]xpub` record that seat's seed's signer exports at its origin path;

TRACE `p13s_at4_passphrase_runs` gains a CO2 leg and an SH leg, each with the values above. Their RED is the command as printed today, exit 1, "no seat check printed: seat @<k> has no key in this run".

### I-2 [author] AT4's passphrase clause leaves the hot seat unfilled when the passphrase seed is the hot child's parent

**Location.** SPEC §5d AT4 L21624: "leave it out of KIT_SEEDS and, for each seat with its letter, give in `--keys` that seat's mk1 plate …". This is the architect's S4 text, which the author transcribed and fold r1 kept. The architect measured PP only, which has no hot seat. The same clause is in E60 item 4, B2-W6 and TRACE `p13s_at4_passphrase_runs`. AT5, the same kit's `member` line, already has the hot-seat sentence: "where that seed is the hot child's parent, give for the hot seat the hot child's own ms1 plate … or the hot seat's mk1 plate".

**Failure, measured.**
- HNQ = HN's command (`hn_args`, `--hot-child B:24`, roles `alice=creator:B,D`, `bob=heir:D`) with `--passphrase 1=pp-test` and `@0=` B's pp-test record.
- HNQ1 = HN1's command on HNQ with the same two changes: set id ed2581feca3fa839, digest a25802ea89b9890e, hot child 24/3 of B, letter N.
- Its shape-1 AT4 prints `"HOT_RECORD"`. Alice's kit (no `hot`, no mk1 plate) fills it as the clause says:
  - `--seeds "<D>"` (B left out);
  - `--keys` with the plate from HNQ1's "if new to this set, mk1 plate for seat @0" line and `"<the hot device's record at m/270028'/1'/34'>"`;
  - `--seat-check ed2581feca3fa839:@0=sc:cf54-…` (Bob's bag sheet), `--kits-updated a25802ea89b9890e` and `--card <HNQ>`.
- It gives exit 1: "mr: seat @2, letter N: no seed and no plate given (record 2 at its path confirms a seat a seed fills, and never supplies its key here): the hot seat is child 24/3 of seed B: give the hot child's own words, or its parent seed, if it has no passphrase (`mr` takes none here), with `--seeds`, or the hot seat's mk1 plate with `--keys`, …".
- Adding the hot seat's plate (HNQ1's "kit mk1 plate for seat @2: … (kit bob)") and Bob's bag-sheet value `ed2581feca3fa839:@2=sc:babc-dfc3-5b73-6241-995e-6fbe-323b-a465` gives exit 0, "address (receive, index 0, shape 1 (id 3b2e6b74)): tb1q9ake7shw4uv8avc0xcl65qsentzultr0m0hu3d2rd7f7u5ypr3dqp5tnt4".
- The plate without its value gives exit 1, "seat @2: filled by plate 2, but nothing on this card ties this key …".

**Grade.** The command fails as printed, so the grade is I. The conditions are ordinary: the creator's seed is the hot parent (every HN-family fixture), it has a passphrase (ordinary, per the architect), and a later card's shape uses the hot seat.

**Fix.** In §5d AT4, E60 item 4 and B2-W6, replace "and, for each seat with its letter, give in `--keys` that seat's mk1 plate," with:

> and, for each seat with its letter and, where that seed is the hot child's parent and this kit holds no hot child's ms1 plate, for the hot seat, give in `--keys` that seat's mk1 plate,

The rest of the clause then covers the hot seat's plate, value and fallback. TRACE `p13s_at4_passphrase_runs` gains an HNQ1 leg with the values above. Its RED is the fill without the hot seat's plate, exit 1.

## Minor

- **M-1 [fold r1] TRACE `p13s_at4_passphrase_runs`: the OH, EX and APP fills are not AT4's literal fill.**
  - AT4 gives `--keys KIT_PLATES` ("this kit's mk1 plates") and KIT_SEAT_CHECKS ("the `--seat-check` arguments this kit's notes give").
  - The OH fill gives Alice's OH value for @1 but leaves out her @1 plate.
  - Measured on OHA:
    - that fill gives exit 0 with "warning: seat @1: nothing fills it, so `--seat-check` value 1 checks nothing";
    - the literal fill, which adds her plate from OH's "kit mk1 plate for seat @1" line, gives exit 0, no warning and the same address `tb1qw3utdksz…`.
  - So the printed text does not lead a holder to the warning case. The warning is true, not a wrong result, so this is a run-what-you-print gap only.
  - APP's "Alice's own APP plates" leaves out her N-chain plates in the same way.
  - Fix: add Alice's OH @1 plate to the OH and EX fills, and say "Alice's kit plates (NPP's @1, @2 and APP's @3)" in the APP leg.
- **M-2 [fold r1] AT53 after a move whose `--sibling` names only the base card of a set that has an addendum.**
  - Measured: N, its addendum A, then MRX = N on round 1 with `--sibling N` only (exit 0), and MRXA its addendum.
  - MRX marks only "mark the old ones 'old set 90ecb16b70a1bf19'". A's lines are for set dc872c589994621c.
  - If Carol marks only N's lines, R1 gives A. Then `--card MRX --card A` gives exit 1, "mr: card dfb52d995e817f1e names set 90ecb16b70a1bf19, which was not given: …". `--card MRX` alone gives exit 0.
  - It fails closed. It needs two choices printed texts advise against:
    1. omitting A from `--sibling`, against `create --help` ("repeat for each card") and the letters page ("one `--sibling` for every card of this set");
    2. reading "the old ones" as only the named set's lines.
  - Fix, if wanted: in R1, after "a set this one replaced, §4)", add "with every card that names that set".
- **Deferred minors in touched text: none is now C or I.**
  - `mr-batch-2-spec-r1-deferred-minors` M-1 to M-3 and N-1 to N-3: fold r1 changed none of their cited text.
  - `mr-fold-j1-spec-r4-deferred-minors` r4 M-3 (AT4 KIT_SEEDS with a replaced seed): the fold changed the passphrase clause, not KIT_SEEDS.
  - r4 M-9: Minor, settled.
  - r5 N-2 and r6 N-1 (AT53's page wording and the helper's record clause): the fold changed neither.
  - `mr-fold-j1-r2-m1-o1-sentence` (the O1 sentence the fold extended): the passphrase `mr verify` with <chain cards> runs on an addendum and a successor alike.
  - `mr-fold-j1-r1-manual-lint-later-card-blocks`: tooling.

## Nit

- **N-1 [author] Build impact (8): `create_coin_lead(coin)`'s argument has no named source.** `create.rs:1163` keeps only the remedy string (`coin_remedy = plates::coin_remedy(plates::coin_of(&k.path))`). Fix: say "the `plates::coin_of(&k.path)` of the off-path keys, kept beside `coin_remedy`".
- **N-2 [fold r1] AT53's gloss (L22001-22003), "`create`'s "mark the old ones" line, printed for every `--sibling` on any origin paths", overstates.** A `--compromised` sibling on other paths gets neither clause (`create.rs` `if !hit`). The rule's text is unaffected.

## Mandatory checks

**1. Create-input table.** Flags were checked against `mr <verb> --help` at the build, `md 0.20.3` and `mk` (ci-tools). The batch adds no flag. ✓ means the flags exist and a run was measured.

| Item | Command printed or pointed to | Flags vs real CLI | Runs? |
|---|---|---|---|
| 1 | `mr verify MR1_CARD --network <net> --digest <d>`; the checklist lines (creator `--set-id --seeds --keys`, co-signer `--seeds --keys`, closed heir `--seeds --seat-lines`, executor `--keys`); seedless `mr verify MR1_CARD --network <net> --keys …` | ✓ | ✓ (probe a; r1) |
| 2 | the unchanged seat line; the clause prints no command | ✓ | ✓ |
| 3 | `mr verify MR1_CARD --network <net> --digest <d>` | ✓ | ✓ (probe b) |
| 4 | `mr address <card> --network --shape --epoch --slot --index [--seeds] --keys … --seat-check [SET:]@I=sc:X --kits-updated --height --time --card …`; fallback `mr verify <card> --network <chain cards> --seeds --keys "SEAT=RECORD"` | ✓ (`--seat-check` takes no set id) | OH, EX, CO and APP run. The fallback fails in two states (I-1), and the hot seat fails (I-2). |
| 5 | `mr verify NEW_CARD --card … --network --seeds --keys …` | ✓ | ✓ (4 rows; M-2 an edge) |
| 6 | `md encode "TEMPLATE" --key @i= --fingerprint @i= … --network NETWORK`; `md descriptor MD1_STRINGS --network NETWORK` | ✓ md takes `mainnet\|testnet\|signet\|regtest` only | ✓ |
| 7 | `--keys @2=KEY`, a plate minted with `mk encode --origin-fingerprint 00000000` | ✓ (mk needs `--policy-id-stub` or `--from-md1`) | ✓ (probe c) |
| 8 | rerun `mr create … --network main\|signet\|testnet\|regtest --height --time`; re-export | ✓ | ✓ (CL0, CL1, HK, HK1) |
| 9 | none (advice) | n/a | n/a |
| 10 | none | n/a | n/a |
| 11 | `mr create --supersedes … --replace @h --hot-child P:len --seeds … [--sibling …]` | ✓ | ✓ (probe b) |
| 12 | the chain re-minted with `--seat-map` and `--role` | ✓ | ✓ (probe b) |

**2. Case table.** An ✗ is a finding.

| Item | Cases and their decided output |
|---|---|
| 1 | Seed kit → its checklist line: creator, co-signer or open heir, closed heir (seat-lines), passphrase seed (checklist step), `00000000` seat (zero-seat line) ✓. No-seed kit (executor, helper) → seedless form ✓. Old set's plates out ✓. md1 sibling: the same step (2) ✓. |
| 2 | Open holder only → no clause. Plus one closed heir → singular. Plus two or more → plural, `--role` order. Closed heirs only → seat-line form, no clause. The clause comes after the `00000000` gloss and "; on this card …" ✓ (Build impact (2): appended after the rewrite). |
| 3 | Addition ✓, successor ✓, <net> filled ✓ |
| 4 | No seed → `--seeds` out ✓. No plate → `--keys` out ✓. Passphrase seed:<br>- line and value in print (sealed heir, co-signer, helper, successor) ✓;<br>- no line, one passphrase seat, creator-only ✓;<br>- no line, two passphrase seats ✗ (I-1a);<br>- no line, kit holds plates or no extra plate minted ✗ (I-1b);<br>- passphrase seed is the hot parent ✗ (I-2). |
| 5 | Current card ✓. Successor's predecessor while D given ✓. After a same-path move ✓. New-rounds move ✓. Chain then move ✓. Successor then move ✓. Move then successor ✓. md1 never ✓. Move naming the base card only, old set with an addendum: M-2. |
| 6 | NETWORK names ✓ (md help: default mainnet, the four values) |
| 7 | Zero plate ✓, zero record ✓, real-fingerprint plate refused ✓ |
| 8 | Lead coin 0 and coin 1 ✓. Mixed keys keep the per-key hint ✓. Hot-key coin 0 and coin 1 (B2-MD1) ✓. `verify` unchanged ✓. |
| 9 | A key from `--keys` (label "record "/"plate "): searched or no swap → form 1, else form 2 ✓. Every key the md1's or the hot child's → unchanged ✓. Funded unchanged ✓. (Code arms `(None, _) if searched \|\| !bindings` and `(None, _)` match.) |
| 10 | `literal_simplify` = `summary_simplify` less its Open arm. The six codec values were checked by hand against handout.rs:1481-1530 and `list_words`: B alone, B alone, anyone, nobody, D alone, "1 of {B, D}" ✓. The golden `address_hot_off_retired` snapshot ("path 1: A alone; path 2: B after 2034-08-28") is unchanged ✓. |
| 11 | Fingerprint None or 00000000 and no key → unkeepable. Otherwise AT81 ✓. `base = all[0]`, `card_seats()` fields exist ✓. |
| 12 | One note for the first and later cards ✓ |

**3. Advice lens.**
- Each new text was followed literally in the cases above. The failures are I-1 and I-2.
- The brief's OH question: the printed AT4 leads to the fuller fill, with no warning (M-1).
- Kits made before this batch carry the old AT53 and NOFP texts. v0.1 is unshipped, so no funded kit holds them, and the co-signer page is regenerated.
- The fold's two choices are right:
  - The gloss saying "<set id>" and "D" print as written is needed, since `at53(net, helper)` has no set id, and "D" is defined in the text.
  - `--seeds` one value per seed is a fixture detail. It is consistent with "one quoted value each", and the comma form is also accepted (CO's own extra-plate lines print `--seeds "SEED_C,SEED_F"`).

**4. Run what you print.**
- Rows that pin only text:
  - `p13s_move_step2_text`, `p13s_seatmap_closed_heir_text`, `p13s_at4_text`, `p13s_at53_text`;
  - `p13s_upgrade_zero_key_text`, `p13s_create_coin_lead_text`, `p13s_hot_key_coin_text`, `p13s_hot_key_coin1_text`;
  - `p13s_at81_unkeepable_text`, `p13s_nofp_note_text`, `p13s_upgrade_witness_wrong_key_text`.
- Each has a runs row. `mr-batch-2-runs-owed` lists all 28 printed rows, and `trace-runs-rows.txt` has 28 "printed", 2 "not printed" and the witness text row unlisted (it prints no command).
- Missing runs are those of I-1 (the CO2 and SH legs) and I-2 (the HNQ1 leg). M-1's fill is not literal.

**5. Deferred minors in touched text.** Listed under Minor: none is now C or I.

**6. External facts.**
- md 0.20.3 `--network` values: `mainnet, testnet, signet, regtest`, default mainnet (`md encode --help`, `md descriptor --help`).
- `mk encode` needs `--policy-id-stub` or `--from-md1`, and `--origin-fingerprint` and `--privacy-preserving` are mutually exclusive.
- Core's `getblockchaininfo` `blocks` and `mediantime` are unchanged text.
- The BIP-85 child index (24/3) is as `create` printed it.
- All checked.

## Design note (ungraded)
- AT4's passphrase clause now carries three sources (print line, extra plate, verify-printed value), plus I-1's mint and I-2's hot seat.
- A smaller design would print, in `create`'s own stdout, a "passphrase seat @i: plate … value …" line for the creator's kit, for each seat of a passphrase seed. That would remove every source search.
