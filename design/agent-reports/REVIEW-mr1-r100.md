# REVIEW-mr1-r100: re-check of the r99 folds (Q1 closure)

Scope: the uncommitted diff to `design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` (base `df70a578`), against
`REVIEW-mr1-r99.md` and `FOLD-q1-close.md`. The spec was not edited.

Critical / Important / Minor / Nit: 0 / 0 / 0 / 2

## r99 findings verified

| r99 | Result | Evidence |
|---|---|---|
| m1 | Fixed | The status entry (3299-3327) says it supersedes the older entries calling the vectors pending Q1, the hash *open*, r47 m6's width question open, or the layout provisional, "among them the E24, r47 m6 and E38 entries". All three exist and say it: E24 (965-967) "the hash stays *open* (Q1)"; r47 m6 (1783-1786) "left to the owner at §9 Q1" on the width caveat; E38 (1996-2007) "at the provisional layout (the 3-bit version, twelve flags and the 5-bit U)". The "vectors pending Q1" entry (438) is covered by the generic clause, though not named. |
| m2 | Fixed | (a) The false "Q1 retired as Q11's were" is gone. It now reads "five constants lose their `PROVISIONAL_` prefix, as Q11's did", with `Question::Q1` going "once nothing carries it". Five constants are named in the entry (hash, tag, bytes, version bits, version). (b) The doc comments (`layout.rs`, `header.rs`, `identity.rs`, `card.rs`, `corpus_m4.rs`) and "the plan's Q1 lines" are named. The plan file is not in this repo, so "plan §4 allows none in the v0.1.0 corpus" could not be checked here; it is carried over from the earlier fold. |
| m3 | Fixed | §3 header fields (3862-3865): "**3 bits**, this release writing **version 0**, the value of the format this spec calls v1". The status entry says "The format this spec calls v1 is written as version value 0." The *Versioning* section (4343 on) has no contradicting text. |
| m4 | Fixed | 4533-4537: "Vectors on the header layout (closed, §9 Q1) ... (their strings are pinned with the follow-ups' vectors, §9)". The follow-ups bullet (13566-13568) lists the vectors. Wording says "pinned with" rather than "to be pinned", which is acceptable. |
| n1 | Fixed | A single empty `>` line before the new entry (3298-3299). |
| n2 | Mostly fixed | The two named ragged spots are reflowed. See N1. |
| n3 | Kept, accepted | Q1's closing paragraph quotes "Keep both" with the time; the head says "keep both" in bold. Acceptable. |
| n4 | Fixed | "their vectors tagged Q1" (12983). |
| n5 | Fixed | 13129-13130: "estimates, computed at the header layout Q1 has since made final". |

## Status-entry re-wrap

The entry is a pure addition in the diff, with no removed text of its
own, so there is nothing to lose or duplicate against. Read in full: no
doubled or dropped words, every line (3299-3327) starts with `> ` or is
a bare `>` separator, and the entry is followed by a single `>` and the
prior "Design from the 2026-09-26 brainstorm" entry. Its content agrees
with the r99 text and with the folded §3 and §9 Q1 passages.

## Widths

All added lines are 74 bytes or fewer (checked with `awk length` in both
UTF-8 and C locales). No model names appear in the added lines.

## New contradictions

None found. The remaining "provisional" mentions (1692 for Q11, 4647 for
chunk version 0) are about other items. The E38 and E24 history entries
keep their old wording, and the new entry supersedes them explicitly.

## Nits

- **N1:** the folds left a few short ragged lines: 3866-3867 (header
  fields, "owner ruling 2026-09-29); a" then "presence flag for each"),
  4596-4597 ("20 bits: the version, the twelve") and 4691-4692 ("digits
  (owner 2026-10-04," / "closing §9 Q1)."). Cosmetic only.
- **N2:** the entry's "Owner ruling closing Q1, reviewed at r99 and on"
  heading is accurate, but the supersedes clause does not name the
  stress-2 I8 (438) entry. The generic wording covers it.
