r2: 0C/0I/3M/2N

# W-14 s3 plan review r2 (Sonnet), head d93fe7a2

Mandatory checks run:
- `bash scripts/plan-w14s3-gate.sh plan`: rc 0, 12 PASS lines + "GATE plan: PASS" (matches the fold claim).
- `python3 scripts/trace-runs-check.py` (the printed command of the new I-4 text): runs, "0 not listed", 0 stale.
- Re-derived by hand from the plan tables: test rows by step G1 4, G2 0, G3 9, G4 6, G5 2, G6 5, G7 1 = 27; G3 gate rows = 8. Both match the new counts.

## I-1..I-4 resolution
- I-1: applied as r1 prescribed. Checked each moved row against its spec-gate row: `w14s3_gate_create_g1`, `_unnamed_creator_letter`, `_t11m_warning` all assert the 3.4 built index line (G6); `w14s3_gate_child_hint_lines` needs only G3's 15 children and the G3 first/hint texts; CARD5 is made by `create` (script L248-249) with an independent-looking seat C, so master's create makes it (heir is not a co-signer, G5 does not refuse it: gate row `create_g1` exits 0). G10a row at G4: CARD1 command's keys come from ROOT1, so a letter-B plate as root 1 matches no seat, giving 4.3 item 7's refusal in the "(its plate names no letter)" form, exit 1; at G3 master's text differs, so it fails there. Resolved.
- I-2: spec 8.1 cell matches 4.2's run order (child.rs:146 text "root fingerprint with this passphrase:" exists; first line then hint lines then refusal, 4.2 item 3). Plan wrong-build text catches the early-return build. Resolved.
- I-3: `grep -c -- '--root' crates/mr-cli/tests/synopses.txt` = 0; flag_coverage.rs has no flag list; claim holds; no other design/script text still says the two files change. Resolved.
- I-4: instruction is now decidable; no leftover allowlist reference to item (23) in plan/FOLLOWUPS/gate. Resolved.

## Minors
- M1 [fold ff796ead] PLAN L201: "a test row whose green check fails at its step, because it passes earlier ..." A row that passes earlier fails the EARLIER step's `later-fail`, not its own step's check, so the STOP text names the wrong step. Fails closed (the gate stops either way); the implementer's report just names the wrong step. Fix wording: "...whose green check fails, because it passes at an earlier step (seen there) or needs a later step...".
- M2 [fold ff796ead] PLAN row `w14s3_child_exit_rule` "Runs" cell does not say ROOT1 is the root of the empty-walk run; only spec 8.1 does, and the new wrong-build clause ("refuses before the root prompt or the hint lines") is untestable without it. Fails closed (spec cell is the named source). Fix: append "; for the empty walk, ROOT1 is the root".
- M3 [pre-existing design] G2 has no GREEN row, so `green G2` can pass with a G2 that does nothing; the defect shows only at G4 (the g10a row). Fails closed at G4; needs a wrong G2 plus a G4 STOP to cost a round.

## Nits
- N1 [fold] PLAN g10a Runs cell: "the CARD1 command" could be read as the CARD1 fixture; spec says `w14s3_gate_create_first_card`'s command (literal `--keys @0=KEYS1.0` etc., keys from ROOT1, not from the letter-B plate). Say "`w14s3_gate_create_first_card`'s command, keys unchanged".
- N2 [fold] PLAN L86 "the eight `w14s3_gate_` rows of G3" and the counts line are not updated by the table-edit rule for moved gate rows (L199-200); a moved row leaves the prose count stale. Harmless; the gate counts test rows only.

Fold accounting: of the 5 findings, 4 (M1, M2, N1, N2) come from ff796ead (Sonnet, medium judgement fold; its text was largely r1's prescribed wording); 1 (M3) is older design. d93fe7a2 (FOLLOWUPS only): none.

0 C / 0 I / 3 M / 2 N
