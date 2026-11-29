# Review r2: spec PR 138 "excise gift" fold commits 9766ca48..514405c1 (Sonnet, medium)

Worktree mr-gift-excision-r2, branch review/gift-excision-r2, head 8ca2392b.
Fold under review: authored by Haiku, high (fold accounting).

Verdict: the fold applies architect Q1 fixes 1-8, Q2, and r1 I-1, I-2, I-3 faithfully. 0C / 0I.

## What I checked
- Q1 fixes 1-3: diff shows the three fn renames (w14s2_fixed_advice.rs L408, L427, L762), six JSON strings with body_sha256 unchanged, and the six allowlist lines deleted (comment included). No old name remains outside closed FOLLOWUPS history, FIX_w14_stage2_fixed_shape.md (historical) and the spec's rename list.
- Q1 fixes 4-8: SPEC L36514, L36581-36583, §14 item 9, FOLLOWUPS L6354, `gift-excision-runs-owed` heading, Surfaced line and items (1)/(3): each matches the architect text.
- Q2: epoch1 name used consistently.
- I-1: TRACE L7706 now `erin=heir:H` with the T6 clause. Other `erin=cosigner:H` hits (TRACE L7650, L7654) are the QSGA fixture, not j3b; unaffected.
- I-2: spec §14 item 6 and FOLLOWUPS (6) carry the same text. Cited fb3fbfcc lines resolve (kits.rs 1616-1619, 2233, 2219, 3288-3296, 4252-4271; error.rs 751-777; chainrun 2430-2437; rootrun 943-949). Reachability claim holds: every_seat is read only at chainrun.rs:2435 and rootrun.rs:948; the open-mode branch is `is_heir_kind()` only; Heir with `hot` is refused by the every-seat rule first (m10a_kit_hot_rerun_every_seat_first).
- I-3: text matches §5c L16891-16896 and TRACE row w14s2_role_unknown_text (value 2 for the second --role).
- Run here on 8ca2392b: trace-quote-check (189 pieces, 0 new, 0 stale), trace-runs-check (616 misses, 0 new, 0 stale; the one "test not found" row is pre-existing jf2_m3r1...), check-w14s2-fixed-spec PASS.
- Advice lens: no new advice text in the fold; the I-3 text prints the positional refusal that §5c decides and that `--role alice=creator:A --role bob=gift:B` reaches.

## Findings

### M-1 [fold; architect fix 4 text, applied verbatim] "the fixture named above" dangles for two of three renames
SPEC L36514 ("the build moves its body to the fixture named above"). Only the seatless_creator entry names a fixture (`--role bob=cosigner:A`). The epoch0 and epoch1 entries say "the epoch-0 destination, no gift preset" and "the epoch-1 destination" and name no role. `bob=heir:H` is named only in FOLLOWUPS items (1)/(3) and in TRACE L7818 (epoch0 row); the epoch1 row (TRACE L7819) names no role. A builder reading the spec alone must infer the fixture. FOLLOWUPS decides it, so Minor. Fix: SPEC L36514 "...the build moves its body to the fixture named above (for the epoch-0 and epoch-1 entries, `--role bob=heir:H`, as FOLLOWUPS `gift-excision-runs-owed` items (1) and (3) say)."

### M-2 [fold; r1 I-2 fix text] "with its callers" omits a third caller of `heir_plate_check_chain`
SPEC §14 item 6 and FOLLOWUPS (6) list chainrun.rs:2430-2437 and rootrun.rs:943-949, but `error.rs:738` (`heir_plate_check`, wrapper) also calls `heir_plate_check_chain(..., true)` at fb3fbfcc. Dropping the parameter breaks it at compile time, so a builder recovers; Minor. Fix: add "and the wrapper at `crates/mr-codec/src/error.rs@fb3fbfcc:L738`, which passes `true`" after the rootrun cite.

### N-1 [fold] Inserted lines are not wrapped
SPEC L36514 and TRACE L7706 (and §14 item 9's first line) run well past the surrounding wrap width. Style only.

Provenance: M-1, M-2, N-1 all came from the previous round's fold commits (Haiku, high); M-1 originates in the architect's fix text, M-2 in r1's.

Not run: full workspace suite (bodies unchanged but names); I could not run the I-3 text post-excision (the binary at this head still has the gift role).

0 C / 0 I / 2 M / 1 N
