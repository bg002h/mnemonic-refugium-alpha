# Fold J r5 stop-question rulings: fold report

Branch `spec/fold-j`, base `82538ba4`, fold commit `0d6e66fd` (pushed).
Owner ruling 2026-10-13, "Accept all three". Sources:
`fold-j-r5-stops-architect-opus.md`, `fold-j-r5-stops-architect-fable.md`.

## Edits

1. `design/FOLLOWUPS.md`, `mr-fold-j-design-r5-deferred-minors`: the M-5
   bullet is replaced by the Opus architect's Q1 bullet, verbatim. The bullet
   cites SPEC:21817-21822 only; it has no SPEC:14322-14324 cite, so the cite
   correction did not apply and nothing else changed.
2. Same entry: the S-2 bullet is added after N-5. It is the Opus Q2 text
   verbatim up to "Fix candidate for J1". The rest of the sentence is now
   `Fix candidate for J1 (§3.2, "Choosing the fresh letter", after the AT16
   sentence): "<Fable sentence>"`. The Fable sentence is quoted exactly. The
   label "Fix candidate for J1" is kept and the placement replaces "one §3.2
   sentence". This framing is the one assembly choice the fold made.
3. `design/DESIGN_fold_J.md` Status paragraph: the Opus Q3 block is inserted
   verbatim after "changed is marked there likewise." on line 31. Its
   leading space continues line 31, and four new lines follow.

## Gate

- AT row ids, regex `^\|\s*AT(\d+)\s*\|`: 86, contiguous 1..86.
- `git diff --stat`: only `design/DESIGN_fold_J.md` (+4) and
  `design/FOLLOWUPS.md` (+2/-1).
- Added lines: no model ids, no email.
- Verbatim checks by script (substring match against the sources): Opus M-5
  bullet, S-2 prefix, Fable sentence and Opus Q3 block all matched.

## Stop questions

None.
