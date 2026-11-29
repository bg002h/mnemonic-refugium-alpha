**⚠ Important findings below (2): texts beyond the four named contradicted B29.**

# Fold: W1 spec, B49 STOP-7 texts (Claude Sonnet 5.5, claude-sonnet-5-5)

Spec commit 38f63c662 on `design/refugium-os`. Spec `design/SPEC_mr_sitting.md` §14.10, ST-C-05 .. ST-C-19,
K75-K89, rows `ms_stop7_*`, §19, §21 item 20, §22; erratum E86; FOLLOWUPS `w1-bi-20`; gate check 10.

## Every text found, and its new form (all in §14.10 and the §15 table)

Changed, every run (a later card's run and the procedures cannot tell, B44):
- AT29 (`chain_text.rs` L1630, K75) -> ST-C-05: "with no passphrase" -> the ST-C-01 form.
- AT28 (L2116, K76) -> ST-C-06: prompt clause (ST-RR-16's words) and "export it again with none" -> the ST-C-01 form;
  cause clause "with a passphrase" -> "with the wrong passphrase" (STOP-9).
- successor rehearsal line (L2126, K77) -> ST-C-07: ST-RR-15's clause.
- regrow warning (`kits/refuges.rs` L695, K78) -> ST-C-08: prompt clause (found beyond the four named).
- `root_procedures.in`: L72-73 item 4 (K79, ST-C-09, "the heirs' plates carry no passphrase" -> ST-C-02's form; beyond the
  four named); L79-82 item 5 (K80, ST-C-10); L319-321 and L333-334 day-0 (K81, K82, ST-C-11, ST-C-12);
  L545-547 and L575-576 restore (K83, K84, ST-C-13, ST-C-14); L615-622 re-mint (K85, ST-C-15, two spans);
  L712-713 recovery (K86, ST-C-16); L729-733 rehearsing the root (K87, ST-C-17); L744-747 rehearsing a seed's
  passphrase (K88, ST-C-18, STOP-10); L817-818 heir spending (K89, ST-C-19).
- Manual mirrors (toolkit 9069ad83 `45-mr.md` L622, 628, 889, 903, 1131, 1160, 1211-1212, 1311, 1337, 1358, 1444,
  3599, 7108, 7121, 7130): not edited; listed in §14.10 as lockstep owed to the build (§21 item 20).

Examined, not changed (reason in §14.10): K13, K16 (E79 did them); K44, K46, K47, K63, K66, K67, K68 in a `--root -` run;
procedure L146, L249, L291, L474-475, L799, L830; item 5's heir sentence (STOP-9); `SEAT_KEY_PROCEDURE`; manual L3831.

Tests that change (§19): `fj2_root.rs` L156/L550/L1497, `w14s1_cli.rs` L1385 and L1407, `fj2_t21.rs` L88,
`fj1_guard.rs` L206, `w14s2_cli.rs` L1685/L2020/L2242, `fi10_pointer.rs` L395 loop; `fj3_kits.rs` L355
`G_RS_REHEARSAL_BASE` is a build check (its production source was not found by grep).

## STOPs (recorded in §22, spec written to the recommendation)
- STOP-8: the brief's "runs whose sets hold no such seed print what they print today" cannot hold for texts a run cannot
  tell; written to ruling (a), every run changes; first-card `--root -` lines stay. Recommend (a).
- STOP-9: wording that is not a restatement of ST-C-01 (ST-C-06 cause clause "the wrong passphrase", ST-C-10 heading
  "A child's own passphrase.", item 5's heir sentence left). Recommend as written.
- STOP-10: how a root child's own passphrase is rehearsed (ST-C-18: by `mr child --check`, not on a signer). Recommend as written.
- STOP-6 and STOP-7 marked RULED B49 in §22.

## Gate (scripts/spec-gate-mr-sitting.sh), GREEN on the final tree
```
cites checked: 137
quotes checked: 33
symbols checked: 89
text ids: 175 defined; not named outside the table (warning only): none
TRACE rows: 131
phase 0: 18 ST-RR texts, 16 ms_rr rows, §14.6 rows 17, I2 fields read 8, not read 8, hot block 4, §5 fields 18
B48: 8 rows, 5 changed spans checked
B49: 15 texts, 17 changed spans, 6 rows checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
```

RED (ST-C-06's first-span X planted as "a passphrases"):
```
MISS: B49: ST-C-06: span 'a key was exported with a passphrases or' occurs 0 times in K76's lines, not 1
RESULT: FAIL (1 misses)
```

`python3 scripts/trace-quote-check.py` exit 0 (0 new, 0 stale).

## Not covered
The gate does not check: that the new wording is right (STOP-9, STOP-10); that every shipped text of the class was found
(my grep of mr master 4e927cc7 and of the manual at 9069ad83 is the only check); the manual lines (toolkit repo); that
`G_RS_REHEARSAL_BASE` stands for the successor line; the line wrap of a changed procedure sentence (76 columns, stated
in §14.10); the channel of each new text (`same`, the shipped text's). The scripts catalog row for the gate
(coordinator `scripts/catalog/mnemonic-refugium.tsv` L72) is in another repo and not edited here. Nothing was built or
pushed from a test run: this is a spec fold.

## Findings in existing text
- Important: the root procedures item 4 ("the heirs' plates carry no passphrase") was not changed by E79 although ST-C-02
  changed the same text in `error.rs`; now ST-C-09.
- Important: the regrow warning and the day-0, restore, re-mint, recovery and heir procedure lines also contradicted B29
  (beyond the four named); now ST-C-08 .. ST-C-19.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).
Counts: Critical 0, Important 2, Minor 0.
