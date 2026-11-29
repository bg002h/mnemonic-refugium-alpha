Section M done: Build impact (13) built, cross-verb audit found 24 wrong readers (all fixed, each pinned) + 2 unreached; step-ok.
Files: /scratch/code/shibboleth/mr-j3-parts/M-red.md (7 edits R100-R106), M-green.md (42 edits M1-M42, 10 files), M-planowned.md (part_m()).
Rows: the TRACE row fj3_member_renumbered_shape_paths + 13 new (fj3_member.rs, home M; add to rows.md; Kind O 11, P 2).
New rows: fj3_member_renumbered_{recipe_lines,single_key_line,cost_lines,guard_texts,member_lines}, fj3_address_renumbered_{single_key_line,guard_texts,member_lines},
  fj3_decode_renumbered_shape_lines, fj3_decode_addendum_seat_lines, fj3_current_renumbered_lines, fj3_export_renumbered_member_labels, fj3_create_addendum_shape0_lines.
Existing test rewritten at RED: fj1_first_card_outputs_gain_only_j1_lines (j3/decode, j3/export: 4 lines re-pinned). No other golden changes.
Plan-owned: Build impact (14) (spec), fixture bullet SK/RVR/OL + 13 TRACE rows + Rows-J3-changes clause, FOLLOWUPS (14) line, audit disposition, new deferred-minor mr-fold-j3-audit-unreached-readers.
RED measured: 4026 tests run: 4011 passed, 15 failed, 35 skipped (14 rows + guard row, each on its first literal).
GREEN measured: Summary [ 83.551s] 4026 tests run: 4026 passed, 35 skipped; quote check 0 new/0 stale (4077 rows with part_m); sec-check M: step-ok.
Mutations: 32 one-line mutations run, 31 killed; survivor = checks.lines map (no passing verdict names a seat; Not covered).
Fix shape: comparing readers take `map: &CardSeatMap` (handout, export::member_unlocks); finished lines mapped at the verb by CardShape::in_card_seats, as create does.
Candidate questions: M-Q1 member's `script:` line on a k>=1 row that drops a key (rec A: unchanged per (13)); M-Q2 create's "template, in the stored numbering" on an addendum (rec A: unchanged);
  M-Q3 two unreached readers on an addendum's shape 0 (rec A: defer as deferred-minor).
Deferred minors: r4 M-1 and r3 M-6 stay Minor (text unchanged; M-1's I-2 half now true). No re-grade, no ⚠.
Defect in the lead's area: skeleton crates/mr-codec/src/lost_text.rs:4 "`<X>`" fails rustdoc -D warnings (exit 101); my code is rustdoc-clean with that line fixed.
Defects found out of scope (pre-existing, not mine): create's role-table pubkey column on an addendum repeats one prefix for different seats (A: @1, @2 03745aa0bb9a…);
  on an addendum, member --slot 0 says "card @2 is dropped by this row" for a seat in no shape (audit report §3).
Audit report and fixtures (persisted by the agent): /scratch/code/shibboleth/mr-j3-parts/M-audit-agent.md, M-audit-fixtures/.
