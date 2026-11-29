# REVIEW-mr1-r255

Scope: `git diff 25e8bd8c 184da846` (the fold of review r254) against
`design/agent-reports/REVIEW-mr1-r254.md`. Files:
`design/SPEC_refugium_mr1.md`, `design/FOLLOWUPS.md`.

Tally: C / I / M / N = 0 / 0 / 0 / 2

## Summary of checks

- **M-1 (range end): folded.** L11904 is the line "card without
  fingerprints, whose md1 declares none, §7 `upgrade`); a". L6780 reads
  "L11897 to L11904", L6923 "L11889 to L11904, L11907", and the new
  entry (L7363 to L7364, L7380) "L11898 to L11904". L11905 is the
  re-mint sheet and is left out.
- **M-2 (§5c reasons): folded.** L11943 to L11945 now read "an md1
  without the Fingerprints TLV, which `upgrade` adds, or a mixed md1
  can leave out a fingerprint the card carries for a seat". The
  reasons run L11938 to L11946 and the entry, L6780 and L6923 cite
  them so (L11934 to L11949 in the wider ranges).
- **M-3 (FOLLOWUPS cite): folded.** `mr-r7-spec-thread-items` now cites
  `design/agent-reports/whole-diff-mr-JF8-B-r3-advice.md` and "errata
  E58, to be written by the fix-list thread".
- **M-4: folded and accurate.**
  - The entry now reads "as the kit and extra plates are chosen".
  - New FOLLOWUPS `mr-bag-own-seed-zero-fingerprint` matches the
    spec. The own-seed clause (L11889 to L11897) takes XPUB, FP and
    PATH from the signer's `[fingerprint/path]xpub` record. §2
    (L8030 to L8032) says `upgrade` keeps an md1's declared
    `00000000`. §4 step (1) (L9610 to L9612) fills a `00000000` slot
    only with a plate that carries it.
  - The entry's *default* names the follow-up and review r254 M-4.
- **N-1, N-2, N-3: folded.** ", not by the md1's declaration" is
  gone. The source reads "not yet on a ref here, reaching ...". Build
  impact (1) now says `card_fingerprint`'s doc comment (L520 to L522)
  names `bag_step`.
- **Citations: all point at the same text.** A difflib line map of
  `25e8bd8c` against `184da846` (lines normalised to `L#`) paired 543
  citations of L7000 or higher. 541 point at text identical to the
  old line. The other 2 (L6780, L6923) are the intended M-1 change
  from "new re-mint sheet" to the clause end. Only three regions
  changed: the entry (L7361 to L7390), its tally (L7404) and the
  reasons (L11943 to L11945). Every citation in the new entry was
  checked by hand against the current text: L11898 to L11904, L11938
  to L11946 and the build lines, which are unchanged from r254.
- **House style: clean.**
  - The new lines (the entry, L7361 to L7405, and L11938 to L11946)
    are all 74 characters or fewer. Total lines over 74: 901 before,
    900 after, and the only longer ones are citation remaps.
  - Backticks (82) and parentheses (19 and 19) balance in the entry.
  - Each *default* gives its reason. "ruled" appears in no new spec
    line.
  - FOLLOWUPS lines are unwrapped, as their neighbours are.

## Findings

### N-1 — The entry's closing sentence does not name the new FOLLOWUPS entry

- **Location:** `design/SPEC_refugium_mr1.md`:7402.
- **Problem:** The closing note says only "FOLLOWUPS
  `mr-r7-spec-thread-items` states the card's rule". The fold added
  `mr-bag-own-seed-zero-fingerprint`, which appears only inside the
  *default* parenthesis.
- **Evidence:** L7402, against L7388 to L7390.
- **Fix:** After "states the card's rule" add "; FOLLOWUPS
  `mr-bag-own-seed-zero-fingerprint` holds the own-seed gap" and
  re-wrap L7402 to L7404. This adds no lines if it fits within the
  existing wrap. Otherwise remap the later citations again, which is
  not worth it for a Nit, so leave it.

### N-2 — The `00000000` test does not say which clause prints the line

- **Location:** `design/SPEC_refugium_mr1.md`:7394 to 7395.
- **Problem:** The test reads "a keyed seat whose md1 declares
  `00000000`, its seed given, printing `--origin-fingerprint
  00000000`". With a seed given for that seat, the creator's own-seed
  clause also prints a command there, and it takes the signer's
  fingerprint (the open gap in `mr-bag-own-seed-zero-fingerprint`).
  The test is right only for the `upgrade` clause's line.
- **Fix:** Add "in the `upgrade` clause's line for that seat" after
  "`--origin-fingerprint 00000000`", and re-wrap L7394 to L7396 within
  the same line count.
