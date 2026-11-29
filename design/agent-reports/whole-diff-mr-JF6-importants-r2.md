C=0 I=1 M=2 N=2

# Whole-diff review: JF6 Importants, round 2 (review r1 fold)

**Scope:**
- `git diff caea188 c9bca3e`: RED `8c5a990`, GREEN `c80b0c8`, docs `c9bca3e`.
- Toolkit `56b8110..0c22da5 -- docs/manual/src/40-cli-reference/45-mr.md`, read only.

**Verdict:**
- **I1 is half fixed.** The predicate is now per seat. The template-id stub plate, the record, the `00000000` seat and the no-entry seat are all reported correctly.
- **The new keyed-stub exemption is unsound.** On a partly keyed card without fingerprints, the policy-id stub is not unique to the wallet, so the original R6-1 bug comes back by that route.
- **M2, M3, M4, N1, N2 and N3 hold.** Two residual Minors and two Nits remain.

## Important

### I1. A plate carrying the keyed card's `WalletPolicyId` stub is "tied", but that stub does not identify the wallet: another wallet's plate is still "confirmed by plate 2", `verify: passed`, and `address` gives a foreign address with no caveat

**Where:**
- `crates/mr-codec/src/seating.rs`, `Seater::untied`: the `tied_stub` block (`s.template.is_some() && ps.contains(&s.printed)` → `continue`).
- The same claim appears in errata E56 "Review r1 fold" I1 (third bullet), TRACE row `jf6_r1_i1_partly_keyed_nofp_template_stub_plate_not_confirmed_by_verify` ("a plate carrying the card's `WalletPolicyId` stub stays 'confirmed'"), and manual 45-mr.md ("…as does one filled by a plate carrying a keyed card's own `WalletPolicyId` stub").

**Mechanism.** `md_codec::identity::compute_wallet_policy_id` (vendor/md-codec/src/identity.rs:191ff) hashes:
- the template tree;
- each `@N`'s origin path and use-site path;
- an fp or xpub only where one is present.

For a seat the card neither keys nor fingerprints, the policy id therefore carries only that seat's path. Under the path convention (round 0), every card of the template shares that path. Two partly keyed cards without fingerprints that share the template and the keyed xpubs have the same policy id, and so the same printed stub, whatever their unkeyed seats hold. That is the ordinary case of one creator keying their own seat in two wallets of the same template, which is J4 M3's two-wallet shelf.

**Repro** (scratch probe on `m11_common`, since removed):
1. Build A = `Fx::new(MULTI).no_fingerprints().keyed(&[0])` and B = A with `owners[1]`/`owners[2]` replaced by `other(1|2, "r2-wallet-b")`.
2. `A.stub() == B.stub() == 1ee32daf` (the template stub is 9229657a).
3. Run `mr verify <A> --network testnet --keys <A @0 plate> <B's own @1 plate, B's default stub> <A @2 plate>`. It prints:
   - "plate 2 → seat @1, sc:af58-…" (the stranger's seat check);
   - "seat @1: confirmed by plate 2";
   - "verify: passed", exit 0.
4. `mr address <A> … --epoch 0 --slot 0 --index 0` with the same keys prints `tb1qwrasnyyg8…pgnv8`, with no warning. A's own @1 plate gives `tb1q9az8fa4x…rnxwgy`.

**Why Important:** this is the same class as R6-1 and r1-I1. A wrong key passes `verify`, and `address` hands out an address that is not the wallet's. It happens on the card type the fold set out to cover, minted by a shipped verb (`upgrade --no-fingerprints` from a partly keyed md1, or any partly keyed card without fingerprints).

**Fix:**
- Drop the `tied_stub` exemption. A seat the card neither keys nor fingerprints (a non-zero fp) is untied whatever stub its plate carries, because no stub's preimage covers that seat's key.
- Re-pin `jf6_r1_i1_partly_keyed_nofp_template_stub_plate_not_confirmed_by_verify`. Its "seat @2: confirmed by plate 3" pins the unsound case: seat @2 becomes "filled by", and the last line goes to the plural form.
- Add a RED row with the A/B pair above, covering `verify`, `address` and `member`.
- Correct the errata I1 bullet, the TRACE row text and the manual sentence.
- The r1 report's "can stay confirmed" suggestion was the source of this. Record it as withdrawn.

## Minor

### M1. Owner choice 9's premise is false: `upgrade` mints a fingerprinted card with no entry (or `00000000`) for a seat from an md1 that declares so, silently for the no-entry case. Its closing gate then still says "passes", which a record- or plate-filled run can no longer meet

**Where:**
- `crates/mr-cli/src/create/uprun.rs:315` (`if up.md1.fingerprints.is_some() { return Some(up.md1.fingerprint(i)); }`). It keeps the md1's per-seat value, `None` included. See also `pr34_j7_md1_declared_zero_kept`.
- Errata E56 r1 choice 9: "No shipped verb mints one".
- Choice 10: "minted with the Q38 warning".
- `guard.rs` `OR_READS` is applied only when `--no-fingerprints` is set.

**Repro** (probe on `m13b_common::Up`):
1. `Up::new(MULTI).with(&["--accept-tip"])` with `fp_over {1: None}` exits 0.
2. No 00000000/fingerprint warning is printed, and the closing line reads "…`--keys "KEY_1" "KEY_2"` passes, MR1_CARD being…".
3. `mr verify <card> --keys <own records @0 @1 @2>` then prints "seat @1: filled by record 2 … (this card carries no fingerprint and no xpub for seat @1 …)" and "verify: read, but seat @1 is not confirmed …".
4. With `fp_over {1: Some(00000000)}` the Q38 warning does print (from the record's 00000000), but the gate is the same plain "passes".

The demotion itself is correct: nothing ties those seats. But the creator's printed gate cannot be met for a seat they verify by key rather than by seed.

**Fix:**
- Set `Unengraved::no_fingerprints` (or rename it, e.g. `untied_possible`) when any seat of the minted card has neither an xpub nor a non-zero fingerprint, not only on `--no-fingerprints`.
- Correct choices 9 and 10 in the errata, and the manual's "(on a card made with `--no-fingerprints` …)".

### M2. The qualified numbering lead's alternative is not actionable as written: "otherwise bind each key to the typed number whose path it is at" reads back as the key's current typed number, and the explicit `@j=` hint is stripped

**Where:** `crates/mr-cli/src/create.rs`, the `typed_path.len() == off_path.len()` branch (both the singular and plural texts).

**Repro:** `Cr::new("wsh(multi(2,@1,@0,@2))")` with typed @0's and typed @1's keys at each other's paths (test `jf6_r1_m2_…`). The refusal:
- opens "each of these keys is at the path of its typed number, …";
- then says "otherwise bind each key to the typed number whose path it is at";
- then gives per-key lines ("typed @0 (stored @1): record 1 is at m/270028'/1'/0', …") with no `@j=`.

Read literally, "the typed number whose path it is at" is the key's own typed number, because the sentence just said so. The intended number is that of the stored seat whose convention path the key is at (here typed @1 for the key at …/0'). Before the lead it was named ("bind it `@1=`"); now the reader must compute it from the map. A literal reader reruns unchanged and is refused again, so nothing is minted wrong.

**Fix:** name the number per key, for example by keeping a short "(otherwise `@1=`)" on each key line. Or say "otherwise bind each key to the typed number of the stored seat whose path it is at (the map above)". Mirror the change in the manual.

## Nits

- **N1.** With one off-path key (N3's singular lead), the "otherwise bind it to the typed number whose path it is at" alternative points at a seat whose own key is already correct (`jf6_r1_n3` case: typed @0's key is at its path). Following it gives a two-keys-one-seat refusal. Consider dropping the alternative when the target seat's own key is on its path.
- **N2.** Manual 45-mr.md, the new N3 quote: "``this key is at the path of its typed number, … : export it …``" has a stray space before the colon. The `--no-fingerprints` gate sentence nests double quotes: `read "passes (or reads, each seat it reports as "filled by" having …)"`.

## Checked and fine

**Per-seat predicate:**
- A keyed seat (`keyed_xpub`), a seat with a non-zero fingerprint, a seed-filled seat (`Filler::Seed`/`Child`, or a seat in `seed_seats`) and a witnessed seat are never demoted:
  - fingerprinted keyless card, own plates or own records: "confirmed", `verify: passed`;
  - keyed fingerprinted card: passes;
  - fully keyed card without fingerprints: Pubkeys TLV.
- Untied, with the right reason, in each of these:
  - a template-stub foreign plate on a partly keyed card without fingerprints;
  - a foreign record there ("nothing … ties this record"), with the plural last line "records";
  - a `00000000` seat;
  - a seat with no entry in a Fingerprints TLV;
  - a keyless card without fingerprints.
- Records always lack a stub.
- `--accept-stub-mismatch` plates are untied.
- A fully keyless card's stub has `template == None`, so it is never tied.

**Verbs:**
- `verify`, `member` (default, `--as descriptor`), `member --for-spend` and `export` show the "filled by … with seat check sc:…" line.
- `address`, `member` and `export` warn on stderr with the seat's reason.
- The `--try-seatings` labels never say "confirmed".
- `--against` compares only the template.
- `verify`'s last line takes the whole-card or per-seat form correctly; N1's "plate or record" works.

**Other fixes:**
- **M3:** `upgrade` passes `no_fingerprints` through `upgrade.rs:291` into `run_numbered`. The texts match the test.
- **N2:** the same-key hint survives and brings no lead.
- **Seat checks are public:** the seat check is a hash of the chain code and public key. No seed words, no `$(`, heredocs or `<placeholder>` were added.

**Manual:** in step with every new runtime text (except the I1 sentence above). No added double-backtick span ends in "```".

**RED-ness:** `git archive 8c5a990` with sources touched gives 11 failed and 8 passed. Each new row fails at its own assertion:
- I1 rows at 288, 325, 353 and 398 ("confirmed by" present, or the warning missing);
- M1 at 437;
- M2 at 457;
- M3 at 483;
- M4 at 509;
- N1 at 530;
- N2 at 548;
- N3 at 563.

The three re-pins were made in GREEN only, each for its intended text. The four `Unengraved` literal additions are field-only.

**Vectors:** `mr vectors --out` plus `diff -r` against `crates/mr-codec/tests/vectors` is empty.

**Ignored rows:**
- `m14_regtest.rs` / `m15_offline.rs` compile, and their non-ignored rows pass.
- The only `verify: passed` pin (m14 L2206) is on a fingerprinted card verified with a seed and a record.
- The 00000000 rows there are `decode` only.

## What I ran

All in worktree `/home/claude/review-jf6b` at `c9bca3e`, target `/home/claude/review-target-jf6b` (dev profile, opt-level 2, debug info off).
- `cargo build --locked -p mr-cli`.
- `cargo test --locked --workspace --no-run`, then all 133 test binaries run once in parallel (xargs -P 20, output captured once): **2714 passed, 0 failed, 31 ignored**.
- `cargo test --locked --doc`: ok.
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `mr vectors --out` plus `diff -r`: empty.
- RED check: `git archive 8c5a990` into `/home/claude/rv-jf6b`, same target, `cargo test --test jf6_items`.
- Scratch probe tests (`crates/mr-cli/tests/probe_r2.rs`, removed before the full run) drove the `mr` binary through:
  - the policy-stub collision pair (`verify`, `address`);
  - a foreign record on a partly keyed card;
  - `export`, `member --for-spend` and `member --as descriptor` with a template-stub plate;
  - no-demotion controls (fingerprinted, keyed, fully keyed, seeds);
  - the `create` leads (M2, N2, N3);
  - `upgrade` from an md1 with a `00000000` / no-entry seat, then `verify`.
- `vendor-freshness.sh` was not run: no dependency changed.

**Cleanup:** removed `/home/claude/rv-jf6b`, `/home/claude/review-target-jf6b`, `/home/claude/vec-jf6b`, the probe file and logs, and the worktree (`git worktree remove --force`). Nothing was edited or committed in `/home/claude/mnemonic-refugium`; its status is clean.
