**Report, Claude Opus 5.5 (claude-opus-5-5): FIX doc for xr item U written; 0C/0I/1M; 5 PROPOSED points; 0 STOPs.**

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-16. FIX-document author for xr item U (small-fix track).
Brief: coordinator `briefs/fix-doc-mr-create-key-kind.md`. Worktree /scratch/cache/wt-mr-create-key-kind,
branch fix/create-key-kind from origin/master f1373d39. cargo 1.85.0 (the pin).

## Log (appended as I go)
- Built `mr` at f1373d39 (`cargo build --locked -j 4 --bin mr` under nice 19): exit 0.
- RED reproduction at f1373d39 (signet; logs and outputs in /scratch/cache/ckk/):
  - `--keys` with @1's record re-encoded xpub (api_parity's REC1, same key): exit 0 (control exit 0); stdout differs from the
    control at 3 lines only (37 `--keys "…"` for `mr verify`, 143 seat-key line, 182 `mk encode --xpub xpub6C1F…`).
  - `--keys-file` with the same two lines: exit 0, stdout byte-equal to the `--keys` run.
  - printed seat-key line into `mr verify --network signet --seeds <zebra×24> --seat-lines …`: exit 1,
    "mr: seat @1: the line's xpub is for mainnet, but `--network` is signet: …" (control exit 0).
  - printed `--keys` line into `mr verify <card> --network signet --keys …`: exit 1, "mr: seat @1, letter P: no seed and no plate
    given: …" (control exit 0): the xpub record is set aside by `plates::xpub_gap`. A second printed command that fails.
  - `--hot-key` (pr45_build's oh_record(0) fixture moved to signet; argv dumped by a throwaway test, reverted): the hot seat
    path record re-encoded xpub: exit 0, prints `mk encode --xpub xpub6DJr…`; the m/84'/1'/0' account record re-encoded:
    exit 0, prints it inside the parentage `--hot-key "…"` command.
  - the printed `mk encode --xpub xpub6C1F…` command (xpub.out L182) run with the installed `mk`: exit 0, a two-string
    plate of mainnet kind (mk-codec keeps the version: vendor/mk-codec/src/bytecode/xpub_compact.rs L46, L56-66); that
    plate as `--keys @1=` on signet: `create` exit 0, xpub6C1F… printed 3 times. Plates are in scope.
  - control for order: @0 bound to @1's xpub-kind record and @1 to @0's record: exit 1, the existing off-path line
    "mr: seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at
    m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; see \"If a seat's key is in doubt\" in `mr --help`".
- Code read: `create` has no kind test (grep `NetworkKind|.network !=|xpub_gap` in app/create*: only chainrun.rs L793,
  which re-kinds a given card's Pubkeys entries to the run's network, and rootrun.rs L1258, the hand-back's header).
  `seatkey::check` L367-380 tests `l.xpub.network != NetworkKind::from(network.to_bitcoin())`; `plates::xpub_gap`
  L1933 the same test (heir verbs set such a key aside). `upgrade` (uprun.rs `seat_keys`) has none either.
- Prototype (not committed, scratch worktree /scratch/cache/wt-ckk-proto) to machine-check the texts and find the
  tests that change: see below.
- Prototype (scratch worktree /scratch/cache/wt-ckk-proto, detached at f1373d39, not committed; built 4m50s under load
  117): T-KEY at the end of `seat_keys`, T-HOT after `check_paths` gated `!inp.upgrade`. Its print-only rows
  (/scratch/cache/ckk/proto-rows.log, proto-r8.log) give every expected line in FIX §4 byte for byte (R1, R1 both, R2,
  R3, R5 unchanged off-path, R6 and legs, R7 upgrade exit 0, R8 `seat @0: record 1's …`, R9 record run and `--root -`).
- The same print-only rows on master (fix worktree, applied then `git checkout`; /scratch/cache/ckk/master-proto.log):
  every swapped run exit 0 (hot [4], [1], [1,4]; hot-seat `--keys`; `--root-record` with seat @1 swapped: ST-RR-06
  passes it; `--root -`), controls exit 0. RED seen for R6-R9.
- R4 (mainnet, tpub kind) not run by me: the brief limits my RED runs to signet. Left to the builder's RED.
- Gate script `scripts/create-key-kind-fix-gate.sh` written and run (/scratch/cache/ckk/gate-master.log, gate-proto.log):
  on master `pre` 7 ok, `trace` 2 ok, `cli` FAIL at R1, R1-both, R2, R3 ("exit 0, want 1"), ok at R1-control,
  R5, R1-printed-check -> "gate: FAIL", exit 1 (the gate seen RED); `spec` on master: 8 FAILs; `manual-pre` with
  toolkit 2e0e3748's 45-mr.md: 2 ok; `manual-post` on it: 2 FAILs (RED); `cli` with the prototype's mr: 7 ok, PASS.
- What the gate does NOT cover (for the review brief): R4 (mainnet) and R6-R9 outside its `rows` stage; the full
  suite, clippy, fmt, doc, Windows, macOS and regtest CI jobs; the toolkit's own CI for the manual change and
  the ci/toolkit-manual.rev bump; the mutation gate; the whole-diff review; whether the texts are the right
  product wording (PROPOSED).
- Catalog: the coordinator's scripts/catalog/mnemonic-refugium.tsv is in the coordinator repo, not this branch; its
  row for the coordinator to add (tab-separated):
  `mnemonic-refugium	create-key-kind-fix-gate.sh	scripts/create-key-kind-fix-gate.sh	Gate for design/FIX_create_key_kind.md (xr item U): spec, errata and TRACE texts, the signet RED rows against a built mr, the nine XRKK rows by name, the trace checks and the toolkit manual's texts.	bash scripts/create-key-kind-fix-gate.sh [pre|spec|cli|rows|trace|manual-pre|manual-post ...] (env MR=<mr>, TOOLKIT_MANUAL=<45-mr.md>)`
- Spec anchors checked: each OLD string occurs once in the whitespace-normalised spec (gate `pre`); the one TRACE quote
  near S1 ("a record whose xpub is not at the path it names is refused first, in every verb") stays whole.
- Minor (observation, no change proposed): `SPEC_mr_sitting.md` §14.5 says the record check passes iff "the same
  fingerprint, the same path and the same xpub", but `rootrun::record_check` (rootrun.rs L1463-1465) compares the key
  and chain code only, so a wrong-kind xpub passes it (measured: the `--root-record` run with seat @1 swapped, exit 0
  at master). After this FIX T-KEY refuses such a key first, so ST-RR-06 never sees one; the spec/code wording gap
  stays. Filed here for the coordinator.
- Full suite on the prototype started (nice 19, -j 4, load ~117): /scratch/cache/ckk/proto-suite.log.
- Prototype full suite: `Summary [546.611s] 4756 tests run: 4756 passed, 34 skipped`, exit 0
  (/scratch/cache/ckk/proto-suite.log). Tests that change: none (FIX §6).
- STOPs: none (no new flag, type, FailureKind variant or command).
- PROPOSED (architect confirms): P-1 T-KEY text, P-2 T-HOT text, P-3 scope (`upgrade` unchanged, filed; T-HOT gated
  `!inp.upgrade`), P-4 one refusal naming every such key, P-5 errata E87 and phase XRKK.
- Filed for the coordinator: `upgrade` likely has the same defect (its `--hot-key` main-kind record on testnet: exit 0,
  R7); `--sibling-keys` unmeasured; the §14.5 wording Minor above; the catalog row above.

Counts: 0 Critical, 0 Important, 1 Minor, 0 Nit; 5 PROPOSED points; 0 STOPs.
