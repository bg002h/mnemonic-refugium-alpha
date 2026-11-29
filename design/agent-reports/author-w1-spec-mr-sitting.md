# W1 spec author report: `design/SPEC_mr_sitting.md`

Author: Claude Opus 5.5 (claude-opus-5-5). Brief: coordinator `briefs/author-w1-spec-mr-sitting.md`.
Worktree `/scratch/cache/wt-mr-refugium-os`, branch `design/refugium-os`, base 4b20ad5b7; mr master 4e927cc7.

B45 (Brian 2026-11-15, quoted): "future spec/build writers may discover better solutions and can raise an
issue with me and coordinator".

## Work log (appended as I go)
- Read: note §2-§5 (L172-707), architect items 1-16, plate synthesis (C)/(E), rulings B1-B45 + M1-M17,
  walk rows W-walk-1..22, shipped spec L14508-14642, L14814-14897, L15040-15210, L15314-15324,
  L19300-19330, L19745-19775, L30316-30442, L30857-30880; code root.rs, hot.rs, history.rs L599-680,
  error.rs L326-360, L620-630, L1380-1420, app/request.rs VerifyRequest; rw UI spec @02fa78a L1304, L3400-3437.
- Spec text at HEAD == 4e927cc7 for design/SPEC_refugium_mr1.md, SPEC_ERRATA and crates/ (git diff --quiet: SAME).
- Vectors: committed `design/refugium-os-tools/sitting_vectors.py` (stdlib, reads vendor/bip39 English list);
  output pasted into spec §9.6 (drawn seed C by coins = hand dice = pills; dice-hand small vectors; fixtures).
- Scope finding: `create --root-record` (B30) is an `mr create` change; a root set whose grown key has its own
  passphrase (B29) cannot be minted by `create --root -` (the seat key is then not the root's child). -> STOP-1.
- Spec committed 7909689c9 (spec, gate script, vectors script, errata E79-E83, FOLLOWUPS) on design/refugium-os.

## Where each source item is decided (spec section)

Architect items (AW, `architect-refugium-os-freeze-walk.md` L26-121):
- AW 1 (verify selector/result/hot verified): §12 (selector optional per B40, code §12.4, I2 hot `verified` §5).
- AW 2 (verify-later for kit holders): B41 rules it; `verify` runs where I1/I2 are (§12); kit checks are create's
  checklist lines; no kit-note change in W1.
- AW 3 (B39 set-id producer): §14 + E81 (create side: follow-on spec, STOP-1).
- AW 4 (floor counts --supersedes/--compromised): mr-gui computes `hot-floor` (W2's); §4.2 carries the value.
- AW 5 (`letters none` root unused refused): §4.3 item 2, ST-PLAN-13.
- AW 6 (PUBLISHED_TEST_SEEDS on bits 4-255): §9.5.
- AW 7 (erratum names error.rs L357 and root_passphrase_line): E79, ST-C-01, ST-C-02.
- AW 8 T half (hot-seat path = last hot-path): §4.2, ST-PLAN-24; P half overridden by B42: §4.2 `hot ?`,
  `hot-parent`, `hot-floor-by-letter`; §8.5.
- AW 9 (unshare preflight): §13.3; Build impact 11.
- AW 10 (drop child --check alternative): §12 (`verify` is the one command); the note's L369 "kit notes name both"
  not carried.
- AW 11 (hot line only with a history input): W2's (mr-gui writes I1); §4 does not need it.
- AW 12 (O3, B44): §5 (child fp with own passphrase), §11.2 step 3 (ST-PL-16), E79 (kit wording neutral).
- AW 13 (O5, B44): §8.2, ST-BR-08 (create's text Q4), §6 (16-byte ms1).
- AW 14 (hot-seat optional): §4.2.
- AW 15 (B44 hot-floor): §4.2 `hot-floor <none|0..14>`, §4.3 item 6, §8.5 (other length once; ST-HOT-03).
- AW 16 (B44 closing check): §7 (I8/I9), §8.7, ST-CL-*.

Plate synthesis (PS) (C) must-decides: I-1 -> §12 (B40); I-2 -> B41 (no W1 text beyond §12); I-3 -> §14, E81;
M-5 -> §4.2 (T half), §8.5 (B42 replaces the P half). (E) change list, W1's share: E1 (note) -> superseded by this
spec §6 (`title`, not the 99-char sentence) and §12; E7 (W1 spec) -> §6, §12, §5 hot verified, §4.3/§8.5 (brought
parent allowed per B42, not refused), §4.2 (hot-seat path); E2/E5/E6/E8/E9 are not W1 -> E82, Build impact 18,
STOP-1.

Note §4 errata owed -> UI §4.6.3/step 2/S4C: E-UI-2 (spec §20); UI D15: E-UI-1; DN gift: E-DN-1; spec order of the
sitting / engrave line / T20: E80; L30433 grown passphrase: E79; L15196-15206 set-id: E81; DN §3.6 contract: E-DN-1;
callers at removal: §13.4 (W1-R); error.rs L357: E79.

## Walk rows

- W-walk-1 (W1): doc; ST-HOT-01 names the floor as the holder's declaration (§8.5).
- W-walk-2: not our concern; one phone wallet per sitting (§4.2 one `hot` block). No spec text affected.
- W-walk-3 (W2): planning screen; W1 format carries 0 or 1 `hot` block (§4.2). No mr spec text affected.
- W-walk-4 (W2; W1 format): `hot-holder` line + re-check ST-PLAN-20 (§4.3 item 5): decided that mr-sitting re-checks.
- W-walk-5 (W1): I1 carries no length for `existing`; §8.2 accepts 12 or 24. No spec text affected.
- W-walk-6 (W2): role required in I1 grammar (ST-FILE-06); letter always mr-gui's. W2's for the export refusal.
- W-walk-7 (W2): warning at planning; no W1 text. W2's.
- W-walk-8 (W1): ST-NAME-01..05 on every screen (§3.7).
- W-walk-9 (W1): §8.3, ST-M-01/02.
- W-walk-10 (W1): §9.2, ST-D-03 (TUI), ST-D-16 (line).
- W-walk-11 (W1): §9.2, ST-D-02, Backspace; no repeat detection.
- W-walk-12 (W1): ST-PP-01/02 name the holder; mismatch surfaces at the plate check (ST-PL-08) and kit check.
- W-walk-13 (W1): §8.1 step 2, §8.2; ST-BR-07/09 end the session before any draw.
- W-walk-14 (W1/W6): §6 (one payload at a time), §11.2 (ST-PL-02, "no" re-sends).
- W-walk-15 (W1): §11.2 step 4, ST-PL-05/06.
- W-walk-16 (W2): Receive warning: W2's. W1 supplies `verified no` (§5).
- W-walk-17 (W1 text): §13.4 and E81 (plain label "by `mr-sitting child`" at W1-R).
- W-walk-18 (W2): label action any time: W2's. No W1 text.
- W-walk-19 (W2/W6): plate count: W2's/W6's. No W1 text.
- W-walk-20 (W2): typed acknowledgement in mr-gui: W2's. STOP-4 notes the code path.
- W-walk-21 (W1 texts): ST-V-04 forms; STOP-2 for drawn/brought wording.
- W-walk-22 (W1 half): ST-HOT-05. W2 half (watch-only choice): W2's.

## Rulings vs shipped spec text (one line each)

- B1 v1 product: no spec text affected. B2 network refusal/override: no mr spec text (new binary); texts ST-NET-01..06.
- B3 plan/hand-back flow: no spec text affected. B4 clipboard reason: no spec text affected.
- B5 replace Sitting screens: rw S4R superseded (spec §20 E-DN-1 note; rw owner W2). B6 distro idea: none.
- B7-B12 distro/satellite/SH/order: no mr spec text affected.
- B13 one seed per role: rw UI §4.6.3 item 3/step 2, S4C L150 -> E-UI-2.
- B14 separate binary: none (no new mr verb). B15/B16 remove root/child at parity: E83.
- B17 hand-back drives --keys-file: none now; --root-record STOP-1. B18/B19 dice: none (new binary texts).
- B20 passphrases + stored check: none (spec L15316-15322 already "with its passphrase").
- B21 screen + RAM file: none (new binary). B22 verify required: none.
- B23 gift excised: mr spec already (E64-E66); DN text -> E-DN-1.
- B24 name: none. B25/B26 note/umbrella: none. B27 lives in mr workspace: none.
- B28 process: none. B29 grown passphrase: E79. B30 --root-record: E81 (flag accepted with it); create side STOP-1.
- B31 engrave in session: E80. B32/B33 images: none. B34 stick detection: none (new binary).
- B35 TUI: none. B36 markers: none. B37 hot-parent-passphrase in I2: none (create already requires it).
- B38 verify subcommand: none. B39 set-id label beside: E81. B40 content-identified verify: none (new binary).
- B41 kit holders check with create's lines: none. B42 brought hot parent allowed: none (create allows any seat seed).
- B43 plate titles: E82. B44: O3 -> E79; O5 -> none in mr spec (create already asks), UI D15 -> E-UI-1; floor/closing
  -> none. B45 standing: none.
- M1-M7, M9-M17: none beyond the errata above (M7 -> B29/E79; M9/M11 -> E80; M10 -> B30). M8 amended -> E-UI-1.

## Machine checks run

GREEN (`scripts/spec-gate-mr-sitting.sh`, final tree):
```
cites checked: 60
quotes checked: 23
symbols checked: 27
text ids: 140 defined; not named outside the table (warning only): none
TRACE rows: 102
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
```
RED (planted: K8's cite moved to L99999 and ST-UI-02's table id renamed, in a scratch copy):
```
MISS: cite crates/mr-codec/src/history.rs@4e927cc7:L99999: range outside 1-2077
MISS: text id ST-UI-02 used but not defined in §15
RESULT: FAIL (3 misses)   (rc=1; the cite miss is counted twice: once as a cite, once as K8's symbol)
```
`python3 scripts/trace-quote-check.py`: rc 0, "0 new, 193 allowlisted; 0 stale" (no shipped spec text edited).
`python3 -I design/refugium-os-tools/sitting_vectors.py`: output pasted in spec §9.6 (gate re-runs and compares).

## STOPs (B45 form: ruling, problem, proposal; the spec follows the standing ruling)

- STOP-1 (B30 + B29): `create --root-record` is a `create` change outside this spec; until it ships mr-gui cannot
  mint a root-made set and a grown key with its own passphrase is not seen by `--root -` as the root's child.
  Proposal: a separate `create --root-record` spec before the W1 build, shipped in the same release.
  RULED 2026-11-15, B46: phase 0 of this spec ("Let's make it phase 0 of w1 spec"); SPEC_mr_sitting §14.
- STOP-2 (W-walk-21): next-step wording for a failed drawn/brought plate (only the grown case is in the row).
  Proposal: as written ("does not restore seed <L>, and no other plate rebuilds it") until Fold J.
- STOP-3 (B42 x B44 x W-walk-4): a phone-wallet-only sitting's parent is a `make existing` key, so B42's warning
  fires for a Refugium-made seed. Proposal: keep (wording is true for any typed-in seed).
- STOP-4 (B43 P9): the verify code is printed by `mr-sitting verify` only, not in-session. Proposal: as written.

## Not covered / owed elsewhere

- The coordinator scripts catalog (`coordinator/scripts/catalog/mnemonic-refugium.tsv`) needs two rows I did not
  write (other repo): `spec-gate-mr-sitting.sh  scripts/spec-gate-mr-sitting.sh  Machine gate for
  design/SPEC_mr_sitting.md (cites, quotes, symbols, text ids, TRACE cells, vectors)  bash
  scripts/spec-gate-mr-sitting.sh [SPEC] [ERRATA]` and `sitting_vectors.py  design/refugium-os-tools/
  sitting_vectors.py  W1 entropy vectors (coins = hand dice = pills, fixtures)  python3 -I
  design/refugium-os-tools/sitting_vectors.py`.
- The gate does not judge wording or decisions, TRACE achievability, or coordinator-status cites (rulings by number).
- No spec review has run on this draft; no code was built (spec only).
- Frozen-note minors n1, n4, n5 (FOLLOWUPS) are the note's, left open.

Counts: 0 Critical, 0 Important, 4 STOPs, 1 deferred-minor filed (`w1-spec-m1`). Claude Opus 5.5 (claude-opus-5-5).
