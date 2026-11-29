# Review: mr#161 docs F (head faa7159b), class D, Sonnet, medium

Method: every cite opened at its commit (rw 9565dc06, coordinator d9c61eba / e0dc4f01 / f4ad9bbb, mnemonic-refugium e329ab29); `bash ci/code-docs-check.sh` on the head: ok (459 files, 2829 docs files).

Result: all five FOLLOWUPS entries and all five WORDING_REVIEW lines are faithful to source text, status and owner; every cited line resolves at its commit (rw FOLLOWUPS L3646 and L2775 are the two headings; architect-preset-spec-stops L90-L93 is the Minor bullet; architect-redo L100 is O4; s5-walk-notes L18 is the fact-check line; factcheck L1 is the Important banner, L167 the Counts line; to_miniscript 852 is the SortedMulti guard arm, descriptor_route 438 the wsh_to_node comment). S6-W1..W5 text matches S6-T5/T7/T6, §S6-6 file names and §S6-3/E7 line; PROVISIONAL marks only on W1, W2, W5 (plus K3 placement, spec L165). Heading and field style match neighbouring entries.

## Critical / Important
None.

## Minor
- M1 FOLLOWUPS `nested-sortedmulti-core-refuses` Grade line: "controller's likelihood-test grading" is not in the cited source (s5-walk-notes L18 says only "controller grades Minor (fails closed)"); drop the phrase or cite the rule.
- M2 same entry, Owed: the md-codec line ranges (to_miniscript.rs:852-881, descriptor_route.rs:438-476) carry no commit; the factcheck gives mnemonic-refugium e329ab29. Fix text: "(at mnemonic-refugium e329ab29)". They resolve there.
- M3 same entry, Owed ends "FOLLOWUP owed", copied verbatim from the walk note; inside the filed entry it is self-referential. Suggest: "... fails closed)."
- M4 `s6-emergency-key-own-kit` Source cites `agent-reports/s6-walk-notes.md` K3 with no commit (the others have one); the copied K3 text is at coordinator HEAD line 5-6.

## Nit
- N1 `preset-mr-heir-check-per-kit` Source drops the rw FOLLOWUPS "Tier/Status" order (Tier moved below Source); matches mr's field style, no action.

C / I / M / N: 0 / 0 / 4 / 1
