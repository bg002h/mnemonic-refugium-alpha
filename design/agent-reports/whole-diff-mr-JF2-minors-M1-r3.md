# Whole-diff review: JF2 Minors batch M1, round 3

Scope: the r2 fold `df1c4e2..42184ff` (RED `1c0f947`, GREEN `881f149`, docs
`42184ff`), toolkit `d82bd9f` (`45-mr.md`), and a re-read of the batch
`8760098..42184ff`. Independent adversarial review, shared checkout.

## Gates (run once, captured)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`
  (`target/tmp/jf2m1-r3.txt`): **1,928 passed, 0 failed, 30 ignored**.
- `cargo fmt --check` clean; `cargo clippy --locked --all-targets -- -D warnings` exit 0.
- The 4 rows by exact name (`-- --exact`; nextest not installed): **4 of 4**
  (`jf2_6_hot_parent_never_named`, `jf2_6_used_seed_never_named`,
  `jf2_6_no_card_fingerprint_no_tail` in mr-codec; `jf2_14_against_fingerprint_seat_compares_path` in mr-cli).
- CI for `55f16ee`: run 37008069495 **success**.
- Probes were temporary tests (CLI, public test seeds), removed; tree clean.

## Critical

None.

## Important

None.

I-1 (r2) is closed. I probed `verify` and `member` through the CLI on the
reviewer's shape `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144))))`
(hot child of `A13`, parent P letter A, wrong seed W, second wrong W2), for
keyed sets `[0]`, `[]`, `[0,3]`, `[3]`, with seeds `P,b,c`, `P,W,b,c`,
`W,b,c`, `W,P,b,c`, `W,W2,P,b,c`, `a,b,c,P`, `a,b,c`, `a,b,P`:

- P is never named. `[0]`/`[0,3]` with `P,b,c`: text ends at
  `… has its fingerprint`; `[]`/`[3]` give `no seed and no plate given`.
- W is named whenever given (`P,W,b,c` names seed 2; `W,P,b,c`, `W,W2,P,b,c`
  name seed 1, the first wrong one), in all four keyed sets, both verbs.
- Successful runs (`a,b,c,P`, `[0,3]`/`[3]` with the hot seed missing) exit 0
  and are unchanged. `no_fingerprint_seed`/`seat_fillers`/`kids()` run only
  on the way to `return Err(...)` (`seating.rs:1867`, `:2428`), so a
  successful run never reaches them; `&mut self` mutation (`kids` cache,
  warnings) is confined to a run that is already refusing.
- Side effect, as E52 states: a refusal at an early keyed seat can now carry
  `kids()`'s "seed n … is not this card's parent" warning for a wrong seed
  (e.g. W). It is accurate. See N-2.
- Export never refuses here (unchanged). Create path shares the same code.

I found no setup where a seed that fills a seat is named. Cases tried beyond
the above: shared-letter seats (r1 rows pass unchanged), seed that fills a
seat by declared fingerprint, by the card's Pubkeys xpub, by a `--keys`
plate. The one acknowledged hole (a seed that fills only a sibling card's
seat) is documented in E52 and is a wrong seed on this card.

## Minor

**M-1. `--against`: a seat with neither xpub nor a (nonzero) fingerprint on
either side still passes with a different origin path.**
`crates/mr-cli/src/verify.rs` `against_mixed`, the final `_ => {}` arm
(path comparison lives only in the `(Some(_), Some(_))` fingerprint arm).
Repro (temporary test): `wsh(sortedmulti(2,@0,@1,@2))`, card keyed `[0]`;
md1 from the same fixture keyed `[1]` with seat 2's fingerprint removed and
its @2 path moved (`OriginPathOverrides` entry, last component +1000).
`verify card --against md1` exits **0**, "(0, 0) matches the md1 card".
Both descriptors carry the paths, so the paths could be compared on that arm
too. Narrow: needs a hand-built md1 lacking a fingerprint at the seat, and
it is the same limit as the both-unkeyed template-id rule (spec §7). Suggest
comparing `resolved_paths` for every seat in `against_mixed`, or noting the
limit in E52 R2-14.

The fold's own claim holds: no false refusal of the same wallet. I ran
`verify --against` for card keyed `[0]` and `[]` against an md1 keyed `[1]`
or unkeyed, over fixtures default, `shared_path`, and non-zero rounds,
templates sortedmulti(3) and the 4-seat hot-shaped one, with the md1 written
as plain, `OriginPathOverrides` over a shared base, and divergent
declaration: **all 48 exit 0** with the expected text. Multipath/use-site is
not an origin path and is not compared. `card.descriptor()` is P+ (explicit
convention paths), so a convention-form mr1 card compares correctly against
a written-out md1.

## Nit

**N-1. The "cannot be resolved" branch is unreachable in practice.**
`verify.rs` (the `let (Some(a), Some(b)) = … else` arm). `tid(d)`/`tid(md1)`
(template id) already propagate md-codec's `MissingExplicitOrigin` from the
same `expand_per_at_n`, and decode validates origins, so `resolved_paths`
cannot fail after the template-id compare, and it returns n entries. The
branch is defensive and untested; harmless. E52 and the manual describe it
as a live refusal.

**N-2. `kids()` warnings now appear in (a0) refusals**, including one naming
the card's own right seat-0 seed as "not this card's parent" when the refusal
is for another reason (seen in `a,b,P` with `c` missing). True but noisy;
already a pre-existing warning in successful `member` runs.

r2's N-1 (empty `card_fp`) is fixed: `seat_no_fp_seed_tail` returns "" for an
empty `card_fp`, and `no_fingerprint_seed` names no seed when `seat_fp[i]`
is `None`. Row passes.

## Also checked

- No secret echo: new text carries only positions, letters, fingerprints,
  seat numbers and origin paths (public).
- Exit codes: `--against` mismatch and refusals exit 1; usage errors exit 2.
- E52 "Minors M1: review r2 fold" and toolkit `45-mr.md` (`d82bd9f`) match
  the code (the filter list, the no-tail rule, the `--against` path text and
  the unresolvable-path text; the latter is only the defensive branch, N-1).

## Verdict

**GREEN: 0 Critical / 0 Important / 1 Minor / 2 Nit** (1,928 passed, 0 failed,
30 ignored; 4 of 4 rows; fmt and clippy clean; CI green on `55f16ee`).
