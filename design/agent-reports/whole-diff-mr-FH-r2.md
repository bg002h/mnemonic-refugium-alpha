# Whole-diff re-check mr fold H r2 — C 0 / I 0

Scope: toolkit `0306904..5d92fe1` `docs/manual/src/40-cli-reference/45-mr.md`; refugium `3f104b1..69eb88f` (FOLLOWUPS only; code unchanged since `55f9f5a`, binary `mr 0.1.0-dev (55f9f5aa)`).

1. **I-1 is fixed.**
   - The `mr create` section (L2116–2123) now quotes `SeedDisprovesMd1Fingerprint` (`error.rs` L1651) word for word up to `{route}`: "seat @<i>: seed <n>, which derives its key, has master fingerprint <F>, but the md1 card declares <C> for it: … re-encode it, giving <F> for seat @<i> and every other seat its declared fingerprint: `md inspect MD1_STRINGS` …".
   - `md_route` (`upgrade.rs` L380) does begin with `` `md inspect MD1_STRINGS` ``. `giving` is "<F> for seat @<i>" (`uprun.rs` `seed_check`). The `upgrade` section (L3192–3204) quotes the same text with values filled in, so the chapter no longer gives two texts for one refusal. The pointer "as `mr upgrade` describes below" resolves to that section.
   - The added derives-form paragraph matches `#[error("seed {seed} (letter {letter}, fp {fingerprint}) has seat @{seat}'s fingerprint, but {}")]` plus `seed_key_other_path_cause` arm `(true, Some(k))` exactly, `SEAT_KEY_POINTER` included.
   - The paragraph is scoped correctly. The form needs `md1_key`, so it is reached only in `upgrade` at a seat the md1 keys, and the manual places it under "In `upgrade`, for a seat whose xpub the md1 carries".
   - It agrees with the `upgrade` section's filled-in example at L3185–3187.
2. **Advice lens.** Read literally, neither changed passage leads to a wrong card, a wrong seat binding or a command that cannot run:
   - The seed-refusal quote gives the proven fingerprint and md's route. The run itself fills in that route, so no value is copied from the manual.
   - The derives form sends the user to the procedure without telling them to rebind.
3. **Chapter sweep.** I grepped for the pre-fold phrases: "bind it `@", "otherwise bind", "rerun with seat", "with the seat holder's", "other order", "declares master fingerprint", "but seed <n>", "ask the holder", "never copy", "each of these keys", "belongs at", "bind each", "only if that key", "re-mint only if", "halves' reading", "numbering". Every hit is either a text `mr` still prints or a phrase that is not a refusal:
   - L316–317: matches `seating.rs` L858 and L2651, and `uprun.rs` L343.
   - L319 (path hint): matches `plates.rs` L2417.
   - L103 and L298 ("needs every seat's key: rerun with seat @j's plate or seed"): matches `plates.rs` L2244.
   - L2261: matches `seating.rs` L5285.
   - L3245 and L3255: match `uprun.rs` L636 and L650, and `hotrecord.rs` L491.
   - L404 and L501: the procedure's own text.
   - L3146: kept by the spec.
   - "with the seat holder's" (seat-check texts) and "other order" (the `--reorder-slot` flag): not refusals.
   - "numbering": flag and refusal texts the spec keeps.

   No pre-fold refusal text is left.
4. **FOLLOWUPS (`69eb88f`).**
   - It adds 8 entries, each with a unique id, status `open (deferred-minor)` and companion `mr-fold-h-seat-advice-simplified`. That companion exists (L1546).
   - Each entry cites r1-A or r1-B, and both reports exist.
   - No existing entry's status is changed, so nothing is reopened or closed.
   - A-M-1 and B-M-4 are merged into one entry, correctly. B-M-1, M-2, M-3 and N-1 are all filed.

Deferred: Nit: the `create` quote of the derives form uses @<i> for the seat, while the `SeedKeyOtherPath` quote just before it uses @<j>. The placeholders differ but the text is correct.
