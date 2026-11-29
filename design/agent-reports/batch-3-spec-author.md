batch-3 spec: +462/−23 spec lines, 16 TRACE rows, 1 must-decide

# mr-batch-3 spec author report (spec PR 118, branch `spec/batch-3`)

Author: Opus, xhigh, 2026-10-28. Base `origin/master` `dd7cf5c7` (mr-batch-2 merged).
Worktree `/scratch/code/shibboleth/mr-spec-batch-3`; builds `CARGO_TARGET_DIR=/scratch/cache/batch-3-spec-target`.
Binding: coordinator `agent-reports/architect-2026-10-28-batch2-wd-r1.md` (items 5-7) and
`-batch3-grade.md` (items 1, 3a, 4; its (2), (3b), (8), "Also").
Commits: `9266412a` FOLLOWUPS (5)-(7), `1be8c442` spec and E61, `37d25a03` TRACE and lint lists,
`52aea211` FOLLOWUPS and WORDING_REVIEW, then this report. No STOP.

## Reproductions (installed `mr 0.1.0-dev (dd7cf5c7)`, `mk 0.13.0`; fixtures dumped by a
## throwaway test, reverted; ids match the report: CO a8d0b1af514afae4/7efe56fbbb11dd61,
## COA e10cd16a10e650a3/215dbd4dca37b663, COn 81424ee4…, COnA 7b1fd6f07d4aa732/c6dbd5c1b76aea2d)

**(1)**, tip `--height 1000000 --time 1900000000`, L = `a8d0b1af514afae4:@0=sc:1151-04f8-2aa8-6c82-89b0-12da-f715-2b42`:
- `mr address <COA> --network testnet --epoch 0 --slot 0 --index 0 --seeds "<C>" "<F>" --keys "<XP0>" --seat-check L --kits-updated 215dbd4dca37b663 <tip> --card <CO>`
  → exit 1, `mr: seat @0: filled by plate 1, but nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes give for set e10cd16a10e650a3, seat @0 (for an extra plate, the value on its label); …`
- `mr member` (hand-out, same inputs) → exit 1, the same line.
- `mr verify <COA> --network testnet --card <CO> --seeds … --keys XP0 --seat-check L` → exit 0, last line `verify: passed, but seat @0 is only filled: …`.
- Control on CO → exit 0, `address (receive, index 0, shape 0 (id 58417149)): tb1qjsu3…`.
- Guards today: (d) XP0′ → exit 1 untied line (verify: `plate 1 has sc:793b-8bc2-…, not `--seat-check` value 1: its key half differs`);
  (e) "-2b43" → exit 1 untied line (verify: `this run's keys give sc:1151-…-2b42, … the key half matches`); (f) no `--card` → warning, then `seat @0's plate carries no stub of this addendum's shapes: …`.

**(3a)**, COnA's seat @2 AT5 command, KIT_SEEDS C F, `--keys "@0=<RB′>"`, tip as above:
- → exit 1, `mk encode --xpub tpubDDaabg389XZyR68yxPvKFRJGPxJ3kx25g8yE7issMEx16FsmH49VLgdUtLMUcLXdVEriwoeotgHyd3x5kCB3He2SwCziUpxojHEGw3kbUiu --privacy-preserving --origin-path "m/270028'/1'/0'" --policy-id-stub a235ee75`
- that plate (minted by `mk`) → **exit 0**, `policy (for registration on a signer holding seat @2):`, `policy key @0: tpubDDaabg389…` (wrong key); stderr `seat 0: plate 1 carries no master fingerprint: a signer holding it cannot register this policy; give its seed`.
- Kept record RB instead → exit 1 with `--xpub tpubDCnNZtA1…YphLN`; its plate → exit 0, `policy key @0: tpubDCnNZtA1GoJkgADUpHPpeazBYpftbNpte4wJUF9WSnLNQVuqjENzbFtrMfxCgEyNXtKQ7VbsXhXa7rcz4p1rwBW4WsQKDS5NdwVTZvYphLN`.

**(4)**, COnA, Alice's kit:
- COnA's AT4 holds `are none; … : if it is not among them, take no address here with that seed, …`.
- `mr verify <COnA> --network testnet --card <COn> --seeds "<C>" "<F>" --keys "@0=<RB>" "@2=<F2r0>"` → exit 0, `record 1 → seat @0, sc:152b-f288-07eb-111a-2a23-ff71-4218-a928`, `record 2 → seat @2, sc:d37f-8abc-bee9-bf43-2f8f-21ea-3595-ddc4`, last line begins `verify: passed`.
- `mr address` with both records and both values → exit 1, `mr: seat @0, letter B: no seed and no plate given (record 1 at its path confirms a seat a seed fills, and never supplies its key here): …` and its `mk encode`.
- the plate in place of `@0=<RB>` → exit 0, `address (receive, index 0, shape 0 (id f25a3090)): tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw`.

Also re-measured, matching batch2-wd-r1:
- **(5)**, `THREE_OF_FIVE_HEIRS`, @3 = seed 3 with "stray", funded index 0, exit 1:
  - per-seat no-fp: `…: check `--funded-address` and `--index`; if they are right, …`;
  - Shared no-fp: `…: check `--keys`' `@i=` bindings, `--funded-address` and `--index`; …`;
  - per-seat fp with the true fp: the first form. Controls: exit 0.
- **(6)**, `parentage_fixture(false)`:
  - testnet, rec 1 at coin 0 → exit 1, `…: rerun with `--network main``;
  - followed (`main`) → exit 1, record 2, `…: rerun with `--network signet`, …` (loop).
  - The mainnet twin (main, rec 1 at coin 1) loops the same way.
  - All at coin 1 on testnet, and all at coin 0 on main → exit 0, `verify: passed for hot child 24/0's parentage`.
- **(7)**:
  - X-based `create` odd and per-key hints (bare); followed with the signet tip → exit 1 `tip height 323,000 is below this release's anchor height 840,000, …`; with the mainnet tip → exit 0.
  - XM (X minted on main) at Bob's kit, read `--network signet`: `address`/`member`/`--for-spend` → `warning: these plates are for mainnet; rerun with `--network main``.
    - Followed with the signet tip: `address`, `member` exit 1 (anchor); `--for-spend` exit 0.
    - With the mainnet tip: exit 0, `address (… (id 0242cc0f)): bc1qsq5x8ryk89pu2flws3zxdad3c6njyw4fczrpmwfqa5ts9gq36v3q767nws`.
  - `pr54` coin-0 card: the coin-type warning in `address`, `member`, `current`. Followed with the signet tip: exit 1 (anchor). With the mainnet tip: exit 0.
  - `lost-or-stolen` and `export` reruns with the run's tip: exit 0 (no tip check; export warns). `export --epochs 0..0 --height …` → exit 2.

## Coverage per item (spec §13; errata E61 items 1-6)

- **(1)** I. Sites: §5d *`--seat-check` in a chain run* (the architect's sentence, verbatim) and §7 `--seat-check` (verbatim).
  §13 cases (i)-(iv): tie, no tie, order, value naming no card. `export` unchanged.
  Rows: `b3_extra_plate_later_card_runs`, `_guards`. FOLLOWUP graded I; What gains "addenda only".
- **(3a)** C. AT5: clause inserted after the record route and hot-parent clause, printed whole on every line; rationale replaced.
  "<chain cards> and <FP_SEATS> are AT4's". Rows: `b3_at5_unchecked_text`, `_runs` (the RB′ why-leg pinned).
  FOLLOWUP `mr-batch-3-at5-unchecked-export` (C).
- **(4)** I. AT4 passphrase clause replaced verbatim; rationale "takes only the device record … stops without one".
  Rows: `b3_at4_kept_record_text`, `_runs` (RED: no @2 record). FOLLOWUP `mr-batch-3-at4-kept-record`; r3 M-3 marked regraded.
- **(5)** I. §7 `upgrade` replacement verbatim. §13 gives both full texts.
  Rows: `b3_upgrade_funded_unsearched_key_text` ("not printed", as batch 2's like row) and `_runs`.
- **(6)** I. §5c (d): "in `create` the part after"; `verify`'s two texts written in full.
  The architect's "(the two texts above, in full)" would point at `create`'s texts in the spec, so the full texts are written out.
  §12 B2-MD1 gets a pointer. Rows: `b3_verify_hot_key_coin_text`, `_runs` (closes build-r1 S3 M-1).
- **(7)** I. §7 `--network` gains *The tip in a rerun*: texts (a)-(d) verbatim.
  §4's per-key hint names it. §12 Build impact 8 gets a pointer.
  Rows: `b3_rerun_tip_create_text`/`_runs`, `_read_text`/`_runs`, `_coin_warning_text`/`_runs`.
- **(2)**, **Also**: new `mr-batch-3-grade-deferred-minors` (deferred-minor).
- **(3b)**: appended to `mr-m11-passphrase-prompt`.
- (5)-(7) FOLLOWUPS filed in the first commit; item (9)'s residual line added to `mr-pre1013-sweep-importants`.
- Owned by others: preamble pointer (one line); E61 taken. No `--role` text touched.

## Machine-check output (this branch, each run once)

- `python3 -I scripts/trace-quote-check.py`: `4270 rows with a Quote column: 3647 quote spec text, 623 cite none; 189 rows with a quote the spec does not hold (191 pieces: 0 new, 191 allowlisted); 0 stale allowlist entries; 0 unparsed`
  - `--write-allowlist` diff adds exactly 2 entries: `p13s_at4_passphrase_unchecked_runs` and `p13s_hot_key_coin_runs`.
- `python3 -I scripts/trace-runs-check.py`: `811 printed-command rows (listed "printed"): 182 run a printed command, 613 run nothing printed, 16 name a test not found; 629 misses: 0 new, 629 allowlisted; 0 stale allowlist entries; 34 rows listed "not printed"; 0 stale rows entries; advisory check: 835 rows flagged …, 0 not listed; 0 unparsed`
  - At base the figures were 796 / 614 / 33, so this branch adds +15 printed, +15 owed and +1 "not printed".
- `test_trace_quote_check.py`: Ran 22, OK. `test_trace_runs_check.py`: Ran 65, OK.
- Resolution (grep counts):
  - 22/22 test names cited exist exactly once.
  - 18 cited src items exist, among them `seat::other_cards_checks` (app/seat.rs:320) and `seat::run` (:604).
  - `render.rs:494` holds the "give its seed" warning.
  - 18 fixture helpers exist; all cited paths exist.
  - Every B3 row's Line holds its quote (16/16).
- Flags: `--height`/`--time` exist on create, upgrade, address, member, current; not on verify.
- `cargo nextest run --locked --no-fail-fast` (once, captured to a file): `Summary [ 136.103s] 4336 tests run: 4336 passed, 34 skipped`.

## Simulation (how new texts were measured)

- **Setup.** A detached scratch worktree at `dd7cf5c7` carried the decided texts:
  - AT4/AT5 with `at5(fp_seats)`;
  - `check_witness`'s two arms;
  - `verify_hot_key_coin_remedy`;
  - item (7) for every verb, a superset.
  It ran the whole suite once: 4,336 tests, 14 fail. It was then removed.
- **The 14 failures:**
  - `fj3_kit_outputs_gain_only_j3_lines`: exactly run/a, run/ah, run/s, run/s0 change (§13 gives old → new hashes);
  - `jf6_m_ab_n1_create_…`, the two `jf8_pr64_codec` rows, the two `jf16` rows and the three `p13s_at4_*`;
  - 5 artefacts of making `verify`/`export`/library forms tip-forms: `jf6_m_ab_n1_verify_…`, `jf8_pr63_9a_…`, `pr54_export_…`, `jf10_coin_type_warns_not_refuses`, `m10a_seat_set_aside_print`.
- **Byte-identity.** The spec's AT4 clause and the whole AT5 text, filled, are byte-identical to the simulated COnA lines (checked by script).
- **Row values.** Every new expected line in TRACE was read off the simulation binary.

## Tests that change (spec §13, exact names)

- `p13s_at4_text` (S2_AT4); `s2_verify_words` anchor → "for the hot seat, add \"SEAT=RECORD\"".
- `fj1_add_at5_text` (`&[0, 3]`, `&[0, 1, 2, 3]`); `fj1_succ_at4_at5` (`&[0, 1, 2]`).
- `fj3_kit_outputs_gain_only_j3_lines` (4 hashes).
- `jf16_upgrade_unsearched_seatings_said`; `jf16_upgrade_unsearched_bindings_hint_gated`.
- `jf8_pr64_14_a_testnet_record_on_a_mainnet_run_is_named_so`; `jf8_pr64_14_a_mainnet_record_on_a_test_network_run_names_mainnet`.
- `jf6_m_ab_n1_create_names_both_remedies_when_the_network_is_in_doubt`.
- Signature-only, expected texts kept: `jf10_coin_type_warns_not_refuses`, `m10a_seat_set_aside_print`, `jf10_check_card_network_cases`.
- Item (1): none (the architect's simulation).
- Red by design at this head: **none** (the nextest run above: 0 fail; no test reads the spec text this PR changes).

## Must-decide

- **B3-MD1** (item 7): the scope past the architect's four verbs and three functions. Recommendation (a), and the spec is written to it:
  - `current` is in (its rerun fails, measured);
  - `member --for-spend` is in, as `member`;
  - `export` and `lost-or-stolen` stay bare (their reruns run, measured);
  - the TLV refusal is unchanged: it fires before the tip check (`pr35_tlv_handout_vec_partly_keyed_refused`).
- **Re-grade of deferred minors in touched text: none now C or I.** Checked:
  - `mr-batch-2-spec-r3` M-1 and M-2 (fail closed);
  - `mr-batch-2-build-r1` S1 M-2 (coverage only) and S3 M-1 (closed by `b3_verify_hot_key_coin_runs`);
  - `mr-fold-j1-spec-r4` r4 M-3 (loud, works);
  - `mr-fold-j1-build-stop9-x4-docstring-export-reason` (docstring);
  - `mr-fh-r1-coin-only-pointer` (cosmetic).

## Decisions made by measurement (not must-decides; for review)

- **Item (6).** `verify`'s texts are written in full, not "(the two texts above)".
- **Item (7)'s (b).** It reads "…, rerun with `--network main` and a mainnet tip in `--height` and `--time`, and export the other keys again there". This is the tip clause inserted with no other wording change.
- **The `upgrade` claim.** `upgrade` prints none of (a)-(c). Grep: `uprun.rs` and `upgrade.rs` call none of the four functions. An off-path key is refused by `check_satisfies_in`.
- **Stranded quotes.** These are left to the build, through the allowlist. The architect re-quotes `p13s_at4_passphrase_unchecked_runs`; that is Build impact (9).

## What the checks do not cover

- Item (1)'s new outputs are the architect's simulated values. Item (1) was not re-simulated: its code is the build's.
- (3a)/(4) runs are behaviour that is unchanged today. Only their texts were simulated.
- No review has run. The toolkit manual is not edited (it is the build's). TRACE totals are left to the build.
- Scratch (dumps, simulation worktree and target) was removed with `rm -r --` and `git worktree remove`.
