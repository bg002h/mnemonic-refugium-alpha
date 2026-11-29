# REVIEW-mr1-r115 — heir card modes, r114 re-check

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 0

Scope: `git diff 380350dd..1403981b -- design/SPEC_refugium_mr1.md`
(commits ec386bf6, 1403981b), read against REVIEW-mr1-r114.md, §1a's
language search (3650-3680), §1a "Passphrases" and its Exception
(3764-3815), the status entry (3415-3485) and §7 `verify --seat-lines`
(11885-11905).

## Verdicts

| Item | Verdict | Reason |
|---|---|---|
| r114 M-1 tests missing in Build impact (7) | resolved | (7) now lists the xpub match of a `--no-fingerprints` line, both note wordings (sealed no-count; open/creator none) and the print's heir clause. |
| r114 M-2 §1a vs §7 on when the search runs | resolved | 3673-3676 adds the seat-line search to §1a (fingerprint counts as known; xpub at origin path otherwise), matching §7 (11898-11900); cites r113 M-2, r114 M-2. |
| r114 N-1 "a seat it fills" | resolved | 3770 now reads "a seat that seed fills". |
| r114 N-2 seat-key line missing from the 4-byte clause | resolved | 3783-3784 now ends "or a seat-key line". |
| r113 M-2 (partly) | resolved | §1a text and the (7) test both exist now; §7 and §1a agree. |
| r113 M-4 (partly) | resolved | (7) lists seat-key-only wording and the no-note case, which the Exception (3797-3807) states. |

## New findings

### Critical
None.

### Important
None. Status entry counts for r114 (0 / 0 / 2 / 2) match the report;
no contradiction with the owner rulings.

### Minor

**M-1. Unwrapped line, line 3786 (100 characters).** The
Exception's reflow left "arrive, and the passphrase's strength, not
the storage, must carry that load. The mk1 part of the" on one line.
Fix: rewrap the paragraph from "v1 **accepts this**" to the end of
the sentence at 76 characters, e.g. "arrive, and the passphrase's
strength, not the storage, must carry / that load. The mk1 part of
the rule stays and holds by construction".

### Nit
None.
