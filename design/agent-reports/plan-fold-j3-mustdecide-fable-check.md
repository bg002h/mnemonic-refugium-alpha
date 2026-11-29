# J3 Fable measured-claims check

Verification only; nothing re-decided. Checks two claims of
`plan-fold-j3-mustdecide-fable.md` against today's code, re-running Fable's
commands from scratch.

- Binary: `mr --version` = `mr 0.1.0-dev (d7447993)` (master, the installed one).
- Worktree head when run: `386a4b12` (branch `plan/fold-j3`, `git pull`: up to date).
- Fixture RV as both reports build it: `mr create --network testnet --shapes RV.shapes
  --seat-map B,C,F --keys "@0=<N_REC_0>" "@1=<N_REC_1>" "@2=<N_REC_2>" --role alice=creator:B
  --role bob=heir:C --role carol=cosigner:F --hot-cold-seed --no-other-cards-on-these-paths
  --height 1000000 --time 1900000000`; exit 0, set id `bac1e49726d32cad`, digest
  `bf51a0595d812e0a` (both match r4 and both reports). `RV.shapes` is r4's two blocks
  (shape 1 template `wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`).
  Seeds and records are the `mr-check-scratch/fx/N.sh` test set (B=seat 0, C=1, F=2), the
  ones the reports use, on `--network testnet` like the reports (no mainnet material).
- Plates: `mk encode --xpub <xpub> --origin-fingerprint <fp> --origin-path "m/270028'/1'/<i>'"
  --policy-id-stub 13f4fbb7 --policy-id-stub 11c5f58d`, exit 0 for i = 0, 1, 2 (the stubs are
  the ones `member` itself prints in its "takes mk1 plates" refusal).
- Tip for Q2 runs: `--height 1000000 --time 1900000000`.

## Claim 1 (Q2): CONFIRMED

Command shape, RV shape 1, all runs exit 0:
`mr member <card chunk 1> <card chunk 2> --network testnet --shape 1 --epoch 0 --slot 0
--for-spend [--compromised] --height 1000000 --time 1900000000 --seeds "<X>" --keys <other two plates>`
(r4 I-2's three runs: B with @1,@2 plates; C with @0,@2; F with @0,@1).

### (a) With `--compromised` (the runs Opus's added TRACE sentence pins heir outcomes on)

All three: exit 0, and the heir test is skipped. Counts in each run's stderr:

| run | "DESTINATION is an address of a wallet of your own" | "DESTINATION is the address `mr address` gave" | "a place the destination rule below names" | "if you are an heir" |
|---|---|---|---|---|
| B (--seeds B) | 0 | 0 | 1 | 0 |
| C (--seeds C) | 0 | 0 | 1 | 0 |
| F (--seeds F) | 0 | 0 | 1 | 0 |

Key line (all three): `(3) sweep with sendall ... (DESTINATION is a place the destination rule below
names, never an address of this card; ...`. So Opus's sentence (the C run holds "DESTINATION is an
address of a wallet of your own, never this card's" and a line starting "if you are an heir
spending after the owner (the seeds given sign no path"; the B and F runs each hold "DESTINATION
is the address `mr address` gave") cannot pass on r4's `--compromised` runs: both strings are
absent from the C run, and the B/F string is absent from the B and F runs.

### (b) Plain `--for-spend` (no `--compromised`), same fixture

Seat lines on all: `member @0 = card @0`, `member @1 = card @2`, `member @2 = card @1`.

| run | own-wallet form | `mr address` gave form | heir line ("if you are an heir ...") | other key lines |
|---|---|---|---|---|
| B | 0 | 1 | 0 | "path @0, @1: ... the rest: @1" (card @1 = C), "path @2: nothing you gave signs it" |
| C (the heir) | 0 | 1 | 0 | "path @0, @1: ... the rest: @0", "path @2: nothing you gave signs it" |
| F (the co-signer) | 1 | 0 | 1 | "path @2: your seeds sign it", "warning: key @2 alone spends now" |

So C (heir) gets the owner's DESTINATION form and no heir line, and F (co-signer of the
open 2-of-2) gets the heir's form plus the heir line: the defect, swapped. Control, RV shape 0
(identity mapping), plain, `--seeds C --keys <@0 plate> <@2 plate>`: exit 0, own-wallet form 1,
heir line 1 (right).

## Claim 2 (Q3): CONFIRMED

The heir page's exact command (SPEC L23931-23934: `mr member CARD --network NET --shape K --epoch E
--slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height H --time T`), on RV shape 0:
`mr member <card chunks> --network testnet --shape 0 --epoch 0 --slot 0 --for-spend --seeds "<C>"
--keys <@0 plate> <@2 plate> --height 600000000 --time 1900000000`

- exit 0; "path @0: nothing you gave signs it: it needs @0; open now"; "path @1: your seeds sign it;
  open now".
- Step (3): `DESTINATION is the address `mr address` gave, or, if you are an heir spending after the
  owner, an address of a wallet of your own, never this card's (§7a)` (the both-destinations,
  "cannot be told" form; count 1).
- The "migrate on spend" line is printed; the heir line "if you are an heir ..." is absent (count 0).
- Same command at `--height 1100000`: exit 0, the heir's own-wallet form, heir line present (count 1),
  both-form count 0 (as Fable reported).

## Record

Scratch dir `/scratch/code/shibboleth/mr-j3check-scratch` (removed after this report). No repo
files other than this report touched.
