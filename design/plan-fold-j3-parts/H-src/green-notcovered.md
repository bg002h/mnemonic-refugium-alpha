#### Not covered

- **A time lock's absolute part** ("at time <t> (≈ <date>)", H-D6): no
  fixture has one (`create` refuses a time `after()` without
  `--delta-seconds`, measured), so no row pins <t>'s separators.
- **<letters> with several alternatives of two or more seats** (H-Q1): no
  fixture reaches it.
- **<path> past the simple forms** (a `thresh` of sub-policies, a `tr()`
  key path, a mixed `and`/`or` within a `thresh`): built by H-D2's walk, not
  reached by a row; every row's <path> is a key or a `multi`.
- **"With <letters>": a seat of <U> in the draw.** The draw leaves <U> out
  (`at48_draw`), but the shortfall subtracts <U> from every set first
  (`fewest_with`), so including <U> in the draw changes no output: an
  equivalent mutation, not a missing pin.
- **The search order of `could_change`** (e_s − 1 down, then up): only its
  cost depends on it; mutations M28 and M29 (each half of the search
  dropped) are killed, the order itself is not observable.
- **Multi-slot shapes.** Every fixture's shape has one slot (`slots none`);
  the per-slot pieces and the "lower slot" ties are built, not reached.
- **The measured runs of rows that print other steps' lines** were measured
  on an integration worktree (`c54b294f` + the O, G and S drafts at their
  scratch commits named in *Machine checks* + section H): the lead's replay
  is the authoritative measurement once O, G and S are final.
