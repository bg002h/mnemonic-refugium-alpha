# REVIEW mr1 r76 (Minor-only re-check of the r75 fold)

Diff: `git diff 14182e9 -- design/SPEC_refugium_mr1.md`.

Result: 0 Critical / 0 Important / 0 Minor / 0 Nit.

Verified:
- E47 fold entry (p) (L2597-2599) and Build impact (11) (L2629-2630) carry the supersession annotations; both point to Q39 and Build impact (4), matching the r73 precedent.
- E47 amendment status (f) (L2880-2893): per-seat wording, as-built reading kept; n-1 wording present once ("which has no hot child" dropped). Build impact (1) exception "its trigger, its selection (per seat) and its text (4)" matches (4).
- Consistent with §5c print paragraph (L7469-7479): trigger (--hot-child, create/upgrade), one line per md1 card, text naming seats @i, 00000000 as no fingerprint, Pubkeys TLV-keyed seat not listed, upgrade-set-aside md1 not listed. L6655 cross-reference also agrees.
- §9 Q39 uses the "(Closed as *default* ...)" form; n-1 wording present; content of the old recommendation carried into the adopted text; "Until it is decided" correctly dropped.
- No '-' line lost content: all replaced text is re-expressed in the '+' lines (old condition and old text are named as dropped/as built).
- Status header reads "reviewed at r68 to r76"; E47 amendment "r73 to r76"; r76 counts TBD to be filled. No stale "r74" ranges remain. No added line over 83 columns.
