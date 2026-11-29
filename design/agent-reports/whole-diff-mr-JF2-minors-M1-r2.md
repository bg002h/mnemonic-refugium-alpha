# Whole-diff review: JF2 Minors batch M1, round 2

Scope: the r1 fold `b4a4558..c7ed8f0` (RED `0745e99`, GREEN `4ff8ed8`, docs
`c7ed8f0`), toolkit `698d8d4` (`docs/manual/src/40-cli-reference/45-mr.md`),
and a re-read of the whole batch `8760098..c7ed8f0` for anything the fold
broke. Reviewer: an independent adversarial whole-diff review (one agent,
shared checkout).

## Gates (run once, captured)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`
  (`target/tmp/jf2m1-r2.txt`): **1,924 passed, 0 failed, 30 ignored**, exit 0.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- The 9 new TRACE rows by exact name (`cargo test --test jf2_items -- --exact …`;
  nextest is not installed here): **9 of 9** (3 library, 6 CLI), matching
  TRACE. Each also appears as `test <row> ... ok` in the full run.
- CI: `c7ed8f0` run 37003519391 **success**. `4ff8ed8` was cancelled
  (superseded) and `0745e99` (RED) failed, as expected.
- The fold changed no vector file. The 4 regenerated `m10a_*` vectors from
  the batch still pass, so the new seed selection does not change their texts.

## Critical

None.

## Important

**I-1 (r1 I-1 residual). The tail still names a right seed: a hot child's
parent of the same letter, at (a0)'s keyed-seat check.**
`crates/mr-codec/src/seating.rs:2604-2617` (`no_fingerprint_seed`), reached
from `:1867`.

The fold filters out seeds whose master fingerprint some seat declares. The
hot child's parent has a fingerprint that **no** seat declares: the hot seat
declares the child's fingerprint, not the parent's. (a0) walks the seats in
order. A keyed cold seat of the parent's letter is checked before the hot
seat, and at that point the parent is not yet in `used`, so the "unused
first" preference does not skip it. The parent therefore passes the filter.
It is named as "a wrong seed or a wrong passphrase", and the user is told to
leave it out. That is the case I-1 was about, and the fold's errata, code
comment and manual all claim it cannot happen: "a seed that fills another
seat of the same letter is never named".

Repro: a temporary probe in `crates/mr-codec/tests/`, since removed. Template
`wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144))))`. Owners are
`tag(0,"a")`, `tag(1,"b")`, `tag(2,"c")` and `child(0,"A13",24,0)`, with
`HotEntry{parent:0 (A), Words24, index 0, child_letter 10}`. The keyed seat
is @0, the verb is Verify or Member, and P = `tag(0,"A13")` (fp 9024692e) is
the hot child's right parent.

- `--seeds P,b,c` (seat @0's seed not held):
  `seat 0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 9024692e, not the card's d4f2f9fd: a wrong seed or a wrong passphrase? (… if seed 1 has one, leave it out and give seat 0's mk1 plate with `--keys`)`.
  Seed 1 is the right parent of hot seat @3.
- `--seeds P,W,b,c`, where W = `tag(0,"a-wrong")` is the real wrong seed:
  this run also names **seed 1 (P)**, not seed 2 (W).
- The same happens with keyed `[0,3]`. With `@0` unkeyed (the
  `fp_candidates` path) the right seed W is named, and `[P,b,c]` gives
  "no seed and no plate given", because by then P is in `used`.

The fallback `.or_else(|| of_letter.first())` (`:2616`) has the same flaw in
another form. When every candidate is in `used`, it names a used seed, and
a used seed fills something by definition. No row reaches it today with a
truly wrong seed.

Suggested fix: also leave out of `of_letter` any live seed that is the hot
entry's parent. That means a seed of `HotEntry.parent`'s letter whose child
(`length`, `index`) gives the hot seat's declared fingerprint or xpub,
which is what `kids()` computes. Drop the used-seed fallback, so that no
candidate means no tail. Add a row with the hot shape above, covering both
`[P,b,c]` (no tail) and `[P,W,b,c]` (seed 2 named).

## Minor

**M-1. With the fold's wider routing, `--against` passes seats compared by
fingerprint alone without comparing their origin paths.**
`crates/mr-cli/src/verify.rs:253-268` and `against_mixed` (`:112-195`).

`against_mixed` compares the template id, then each seat by xpub, else by
declared fingerprint. md-codec's template id (`vendor/md-codec/src/identity.rs:76-116`)
hashes only the use-site path declaration, the tree and the
UseSitePathOverrides TLV: no origin paths, fingerprints or xpubs. Before the
fold, "keys at different seats" went to a policy-id compare, which hashes
origin paths. Such cases therefore failed closed, a false "does not match".

They now go to `against_mixed`. Take a card keyed at @0 against an md1 keyed
at @1 whose @0 sits at another account path, for example `m/48'/1'/1'/2'`,
with the same seed. That is a different xpub and a different wallet, yet it
reports "matches" (the @0 seat is compared by fingerprint only). The same
gap already existed in R2-14's one-side-keyed case, and the both-unkeyed
template-id rule ignores paths by spec. So this is consistent with §7's
identity choice, but it is still a false "matches".

Suggest also comparing each seat's resolved origin path in `against_mixed`.
Both descriptors carry their path declaration, and the `n` is equal once the
template ids match. Alternatively, record the limit in E52 next to R2-14.

## Nit

**N-1. An empty `card_fp` gives "not the card's :".** `error.rs`
`seat_no_fp_seed_tail` with `seat_fp[i] == None`. The probe used a card
whose Fingerprints TLV omits the keyed seat @0 (hand-built: `create` and
`upgrade` write the TLV for every seat, spec r20 I4), with that seat's
right seed given. The output was
`seat 0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp d4f2f9fd, not the card's : a wrong seed …`,
and seed 1 is the seat's right seed. The cause is an older (a0) behaviour on
a partial TLV, not this fold. Suggest emitting no tail when `card_fp` is
empty.

## r1 findings: status

- **I-1:** fixed for the declared-fingerprint case. Three seats of one letter
  with the wrong seed last or first, two wrong seeds, the wrong seed given
  first, a missing seed of a shared letter and a duplicated right seed all
  name only an undeclared seed or give no tail. This holds keyed and unkeyed,
  in Verify, Member and Create. Export never refuses here, as designed.
  A declared `00000000` still gives `SeatZeroFingerprint`, and the selection
  cannot reach it (`:2598`). **Not fixed for the hot-parent shape: see I-1
  above.**
- **M-1:** fixed as specified. `presence()` matches md-codec's per-`@N`
  presence bytes. I checked owner choice 1 against the vendored
  `compute_wallet_descriptor_template_id`, which hashes no fingerprints and
  no xpubs, so the "neither side keyed" template-id compare is unaffected
  when fingerprint presence differs. A declared `00000000` counts as present
  in `presence()` and as absent in `against_mixed`'s `fp`. Both readings are
  sound: equal presence goes to a policy-id compare of the same bytes. New
  exposure: see M-1 above.
- **N-1:** fixed. `StubMismatch.foreign` is filled from the same `foreign`
  list as `StubMismatchVerify`, and the shared words live in
  `foreign_plate_text`. `every_error` has both forms. The texts carry only
  the stub hex and a fingerprint (public, E47). The E52 claim that "`export`'s
  warning is the same per-plate text" holds (`plates.rs:493`).
- **N-2:** fixed (`parse_set_id` / `parse_digest`). Exit 2, value not quoted.
- **N-3:** fixed. The general arm appends the hot clause whenever `hot_seat`
  is set.
- **N-4:** fixed structurally. `Unengraved` has one construction site in
  `src` (`create.rs:2416`, through which `upgrade` also closes) plus two test
  literals. It has no `Default`, so any new construction path must supply
  `passphrase_seeds`, and the compiler enforces it. The step comes after the
  heir line and the `EVERY_SEED_BUT_<L>` lines. After it come only
  `--digest` and keys-only lines, with no `--seeds` run below (I checked the
  hot `check` line and `order_of_move`).
- **N-5:** left as filed. I agree.
- **N-6:** fixed. The form lists the seats the md1 does not key, leaving
  out the hot seat. When the list is empty there is no form. Only
  `k.label()` is quoted, never the key.

## Also checked

- **Secret echo:** no new text carries words, entropy or a passphrase. The
  only values printed are positions, seat numbers, letters, fingerprints,
  stub hex, template ids and `@i=KEY` placeholders.
- **Exit codes:** `--against` mismatches and the refusals exit 1, and the
  `--set-id`/`--digest` parse errors exit 2, matching §7.
- **Snapshots and vectors:** no vector changed in the fold. The batch's 4
  vectors differ in refusal text only, as r1 found.
- **E52** "Minors M1: review r1 fold" matches the code for every item, apart
  from the "never named" claim, which I-1 above disproves for the hot
  parent.
- **The manual (`698d8d4`)** matches the code, including the `--against`
  routing, the `member`/`address` wording, the `--digest`-only note, the
  placement and hot clause, and `upgrade`'s form. It shares E52's "never
  named" sentence, which needs the same correction.

## Verdict

**NOT GREEN: 0 Critical / 1 Important / 1 Minor / 1 Nit** (1,924 passed, 0
failed, 30 ignored; 9 of 9 rows; fmt and clippy clean; CI green on
`c7ed8f0`). Every r1 finding is folded, but I-1 is only partly fixed: a hot
child's parent of a keyed cold seat's letter is still named as a wrong seed,
even over a truly wrong seed that was also given. Fold I-1 (exclude the hot
parent, drop the used-seed fallback, add a row), and preferably M-1, then
re-review.
