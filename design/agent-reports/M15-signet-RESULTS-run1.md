# M15 private-signet software-signer run 1 (2026-10-03)

Node /scratch/bitcoin-privsignet (Core 31.1, challenge 51, no peers). Signer:
/scratch/m15-sw/sw-hwi (public seeds bacon 9a6a2580, zebra 5d388376, gas
0586b1ce; signing by Core descriptorprocesspsbt). Script: run.sh at
m15-privsignet (459ae11 + SEQUENCE). WORK=/scratch/m15-sw/run1; raw logs
run1-a.log, run1-b.log, run1-heir.log, run1-q13.log; results.tsv in WORK.

| step | result |
|---|---|
| main create/plates/addresses (0,0) (0,1) (1,0) | ok; (0,0) and (1,0) receive = m15_offline goldens |
| watch | importdescriptors 6/6 true; mr = Core for all 3 |
| fund | 3 members funded from m15-fund, tip 122 |
| spend (0,1) -> DEST | b135ccd2… conf; change to (0,1) change chain |
| migrate (0,0) -> (1,0) | 14df8ddf… conf; one output to (1,0), no change |
| heir card after(143) | heir-only spend at tip 124: -26 non-final; at tip 143: a75841c0… accepted |
| q13 pruned (0,1) | card/watch/display ok (= golden); owner-only spend beb441e1… accepted |
| q13 addwait (0,1) older(3) | 1 conf: -26 non-BIP68-final; 3 conf: 866fe1ea… accepted (SEQUENCE=3) |
| q13 twoseat (0,1) bacon@0,@1 | 2-of-3 spend 24497c5d… accepted, bacon signing both seats |

Script notes for review: a signer with no key in the member (zebra on
pruned) gets signed=false and drops to the manual-file prompt; the run set
SIGNERS to the member's own signer.
