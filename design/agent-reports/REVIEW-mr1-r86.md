# REVIEW-mr1-r86: re-check of the r85 fold

**Counts: 0 Critical / 0 Important / 1 Minor / 4 Nit**

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md` and
`design/DRAFT_refugium_rotation.md` against REVIEW-mr1-r85 (0/0/4/6).

## r85 dispositions

- **M-1 fixed.** Restore text now says a line per purpose printed; a child
  entry gets four lines, written purpose first (§3); "`export` never sees a
  scan's result, so the user restores at the purpose whose descriptors found
  funds". Consistent with §3 and the §7 `export` offline rule.
- **M-2 fixed.** §5 restores "every check ... also runs at epoch 0, except"
  the open, reorder, far-lock and lock-up window tests on rows of slot 1 and
  up. Survivability, BIP-85 warning, hot-path and opening-date checks again run
  at epoch 0. Consistent with §6 (open test L7912, L7996, reorder L8033, far
  lock L8137; the lock-up window test follows the reorder range, L8110). See N-2.
- **M-3 fixed in §2.** The parenthetical now says plates minted from the keyed
  md1 are re-minted and template-id plates keep matching. Optional second half
  (adding "and their stub" to `upgrade`'s re-mint print, L9744) was not taken;
  not required.
- **M-4 fixed** by dropping `verify` from Build impact (2); §7 `verify` text
  unchanged and agrees. The umbrella sentence in §2 still makes `verify`
  accept both forms, which is a different matter and consistent.
- **N-1 fixed** (cites §3). **N-2 mostly fixed** (see N-1 below).
  **N-3 fixed** (L62 annotated; §3 consent-bit clause reworded; see N-3 below).
  **N-4 fixed in substance**: `address` now says one `mr current` command per
  qualifying row, `--slot` that row, `--lead L`; the global "never `<…>`"
  rule is gone, so L8206 and L8249 no longer contradict anything. Residual:
  N-4. **N-5 fixed** (`decode` added, keyless scope stated). **N-6 mostly
  fixed**: Q40 alternatives are now two distinct alternatives with the build
  pointer. The draft's split note is now its own paragraph and the "whole"
  paragraph is untouched. Residual: M-1.

## Minor

**M-1. The rotation draft's new split note is vague and does not name the cases it flags.**
DRAFT L140-143: "a keyed card's stub check also accepts the template id, which
none of the keyed-card changes in the accepted-stub paragraph above moves ...;
this draft's keyed-card cases are not yet re-read against that." The first
clause is unclear (the template id is not a "keyed-card change" and the verb
"moves" has no sensible object), and r85 N-6 asked that the keyed-card cases
(L216-222, L501-536, L607) be named. *Fix:* "a keyed card's stub check also
accepts the template id (SPEC §2 "mk1 binding", §9 Q40), so a plate carrying
it is neither set aside nor flagged as a mismatch there; the keyed-card cases
at §5d (the "keyed to the stub itself" rule, the `--from-md1` case and the
P1 to P2 keyed case) are not yet re-read against that." Also rewrap the long
line (L142).

## Nit

**N-1.** SPEC child-entry restore text: "(those of child <len>/<i> of seed
<letter>, which have no passphrase of their own)": "which" can attach to
"seed <letter>", which does have a passphrase. Use "(the words of child
<len>/<i> of seed <letter>; they have no passphrase of their own)".

**N-2.** Status (c) and Build impact (3) list "open, reorder and far-lock
tests" while §5 also names the lock-up window test. Add "(and, over the
reorder range, the lock-up window test)" to (c) and (3), or drop it from §5
where it follows from "same range as the reorder test". Also §6 L7996 says
"`upgrade` neither runs at epoch 0" without "on rows of slot 1 and up"; the
§5 qualifier is the controlling one, but a one-clause repeat would remove
doubt for slot 0's own checks.

**N-3.** §3 consent-bit warning: "including an epoch 0 `upgrade` tested before
journeys r3 (§5)" reads as a noun phrase. Simply drop the "including ..."
clause (r85 N-3's first fix), since a superset stays a superset.

**N-4.** `address` text: "`--slot` that row" and "(as `upgrade`'s sweep
commands are filled in ...)": `upgrade`'s sweep leaves `E`, `I` and possibly
`--keys <mk1…>` as placeholders (L8246-8249), so it is a precedent for what is
filled in, not for the lead being left open in this way. Say "as `upgrade`'s
sweep commands are, apart from the placeholders named there", or drop the
parenthetical; write "`--slot` set to that row".
