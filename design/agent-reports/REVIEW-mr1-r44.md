# REVIEW mr1 r44: adversarial re-review of the r43 + E32 fold (2da5b8a)

- **Scope:** `git diff d3e0b8c 2da5b8a`, which folds `design/agent-reports/REVIEW-mr1-r43.md` (4 I / 13 M / 6 N) and the owner's E32 ruling ("Refuse", Brian 2026-09-29) into `design/SPEC_refugium_mr1.md`. The whole spec was scanned for contradictions the fold introduced.
- **Line numbers** refer to the spec at 2da5b8a.
- **External check:** md-codec's decoder (`crates/md-codec/src/validate.rs` `validate_placeholder_usage`) checks only that every `@i` appears and that first occurrences are in order. It does **not** refuse a repeated placeholder; md-cli refuses to *mint* one (R-N1a, `test_vectors.rs` comments). So md1 cards with a repeated placeholder can exist as `upgrade` input (M-1 below).

## Counts

0 Critical / 1 Important / 8 Minor / 5 Nit

## r43 findings: were they fixed?

| r43 item | Status | Where / note |
|---|---|---|
| I-1 | Fixed | 7140–7148: the registrability rule and the summary now make an exception for a fingerprint-disputed seat. The display-only print "for this seat" at 7116 is left over (N-3 below). |
| I-2 | Fixed, with gaps | §6 *Signer paths* 6170–6189; the heir test cites it (3945). Two tests on the list still use wording that the new fragment reading does not define: hot/cold's "multi-key quorum" (**I-1** below) and survivability's "needs no key" (M-2 below). |
| I-3 | Fixed (option a) | 1894–1899 and 6985. One edge conflicts with the surplus-plate set-aside (M-3). |
| I-4 | Fixed | 2905–2919. A seating tried over a fingerprint mismatch leaves the "disputed" status unstated (M-7). |
| M-1 | Fixed | 6234–6238, 7333–7344. |
| M-2 | Fixed | 6241–6247; 4068 and 5489 corrected. Scope gap (M-6). |
| M-3 | Fixed | 7149–7159; vector 7176–7184. |
| M-4 | Fixed, consistent | 5601–5620, 6080–6084, 4864–4868. Every vector agrees: template warning fires at 2016 and 2015 but not 2017; hot/cold counts 2016 but not 2400; the heir test refuses 2016 and 2000 and passes 2400 (3956–3961). This is consistent with 5559 "each test errs toward refusing", and no older vector sits at the tie. |
| M-5, M-6, M-7, M-9, M-11, M-12, M-13, N-1…N-6 | Fixed | As listed in the status block. |
| M-8 | Fixed, with gaps | The fragment reading is sound for satisfaction, but leaves "multi-key quorum" undefined (I-1). The `thresh` enumeration's bound is unstated (M-4). "The spending cost" is misattributed (M-5). |
| M-10 | Fixed | 5461–5466. |
| E32 | Folded | 6484–6492. Contradiction between the lexer and "only `tr()`" (M-1a). `upgrade` and `decode` scope open (M-1b). |

---

## Important

### I-1: "inside any multi-key quorum" is undefined under the new `multi` fragment reading (4864–4868, 6177–6187)

**The change:** r43 M-8 replaced E29's k-subset split of a `multi`-family fragment with "one fragment of the path, satisfied by at least k of its keys". It also listed the hot/cold one-template test among the tests that run over signer paths (6173).

**What the test asks:** the hot/cold test (4864–4868) refuses, unless given `--hot-cold-seed`, a seed that sits "on a single-key path whose opening time is under the short-delay threshold **and inside any multi-key quorum**".

**Under E29 (the build today):** a quorum was a k-subset. `multi(1,@0,@1)` yields the single-key paths {@0} and {@1} and no multi-key quorum, so `wsh(multi(1,@0,@1))` passes.

**Under the fragment reading:** the fragment is one path with keys {@0, @1}. Its own example (6186–6187) says each of @0 and @1 "alone spends" there. Nothing says whether that same fragment is also a "multi-key quorum" that @0 sits inside. A port that reads "a path with two or more keys" refuses `wsh(multi(1,@0,@1))`, and any `thresh(1,…)` or `multi(1,…)` spending path, without `--hot-cold-seed`. A port that reads "a quorum needs two signers" passes it. The same ambiguity hits `multi(2,@0,@1,@2)` beside a short `pk(@0)`: whether @0 is "inside" is intended to be yes, but the text never defines the term.

This is a refusal that two ports decide differently. The spec's own rationale ("every 2-of-3 becomes 1-of-2") needs quorums that take two or more signers.

**Fix:** at 4868, replace "and inside any multi-key quorum" with:

> and inside any **multi-key quorum**: a signer path (§6 *Paths*) that no single key satisfies, with a seat of that seed among its keys (for a `multi`-family fragment, among the fragment's keys), so a `multi(1,…)` or `thresh(1,…)` alternative is single-key paths, never a quorum (*default*, r44 I-1)

In §6 *Signer paths* (after 6187), add:

> A signer path is **multi-key** when no set of one key satisfies it.

---

## Minor

- **M-1 (E32, 6484–6492).**
  - **(a) Order contradiction.** "As `mr`'s template lexer already refuses a repeated `@j`" puts the refusal before rust-miniscript's parse. "Only `tr()` reaches this refusal: in `wsh()` rust-miniscript's sanity check already refuses a repeated key" puts miniscript first. A `wsh()` template with a repeated `@0` then gets a different message depending on the port.
    - Fix: "`mr`'s template lexer refuses it with this text before any miniscript parse, in `wsh()` and `tr()` alike (r44 M-1)".
    - Drop the N-4 sentence, or reword it as "rust-miniscript alone would refuse it only in `wsh()`".
  - **(b) Scope.** The ruling text covers `create` only. `upgrade` takes a binary md1 tree, not lexer text, and md-codec's decoder admits a repeated placeholder (see External check above). `decode` of an mr1 from a foreign encoder has no step for it either.
    - Fix: "`upgrade` refuses an md1 card whose template repeats a placeholder, with the same text, and `decode` refuses it at step (4) (*default*, r44)".
    - At 2713, add "a repeated placeholder" to step (4)'s list.
- **M-2 (4366–4369). Survivability still says "some spending path … needs no key of that seed".** Under the fragment reading "needs" is not defined for a `multi`'s keys. With `--same-seed`, `multi(2,@0,@1,@2)` with @0 and @1 of seed A literally "needs no key of A" (no key outside the fragment), yet losing A leaves one of two.
  - Fix: "some signer path (§6 *Paths*; …) is satisfied by the seats of the other seeds, and every seat's xpub …".
- **M-3 (6985 vs 1922–1926). `verify` "fails when a stub differs" contradicts the surplus set-aside.** A mismatched plate beside a plate that carries the card's stub is set aside "before seating", so an old set's plate given with the new set's plates should not make the minting check fail (r18 M3's intent).
  - Fix: "…a stub differs from the (0, 0) stub, except a surplus plate §2 sets aside, which is printed as set aside".
- **M-4 (6175–6176). `thresh` signer-path enumeration has no stated bound.** E29's bound covered only `multi`. The §6 4,096 bound counts lock-set paths, and a key-only `thresh(8,…16 keys)` is one lock-set path but 12,870 signer paths. Today only the cost's per-subset bound (6886) catches it, and that is by accident of order.
  - Fix, either:
    - (a) "Signer paths count toward the 4,096-path bound, with its refusal"; or
    - (b), preferred: a counting reading needing no enumeration. For a key set S, evaluate the tree bottom-up at 660 s: a key gives 0 if in S, else ∞; a lock gives its opening; an `and` gives the max; an `or` or alternative gives the min; `thresh(k)` gives the k-th smallest of its subs; a `multi` gives 0 if it holds ≥ k keys of S, else ∞. S satisfies an open signer path iff the result is within the threshold. With at most 16 seats, the quorum test of I-1 is a scan of ≤ 2¹⁶ key sets.
- **M-5 (6188–6189 vs 6874–6887).** "The lock-set paths … serve only the comparisons … and the spending cost". But §7 costs a `thresh` "per satisfying subset", which is not a lock-set path.
  - Fix: "…and the spending cost's paths, whose `thresh` paths §7 costs per satisfying subset".
- **M-6 (6241–6247). The thousands-separators rule covers heights, block counts and amounts only.** Printed Unix times are left unpinned: deposit bounds on the time axis (6192–6196, "opens for t > …") and a time lock value in a refusal. Word indexes ("indexes 1024–1151", 3637) and child indexes are also silent, where labels must not change.
  - Fix: add "Unix times printed as numbers take them too. Indexes (word, child, address) and labels never do."
- **M-7 (2917–2919). A fingerprint mismatch placed by a candidate seating or an `@i=` binding has no stated status.** On a shared path, a plate "left to the candidate seatings" may be seated, by one seating or by `member --for-spend`'s binding, at a seat whose declared fingerprint differs. Whether that seat is fingerprint-disputed (display-only) is unstated.
  - Fix: "a seating or binding that places such a plate records its seat as fingerprint-disputed, as above".
- **M-8 (6176).** "Each satisfying subset of a `thresh`" should say exactly k subs, and recursively. Miniscript's `thresh` needs exactly k satisfied subs, and a chosen sub that is itself a `thresh` or has alternatives splits again. A port that takes supersets as paths manufactures two-key paths from `thresh(1,…)`.
  - Fix: "each choice of exactly k of its subs, each chosen sub split in turn, is its own path".

## Nit

- **N-1 (6176).** "(a `thresh` over a `multi` keeps each subset its own path)" is left over from E29's split. Now it reads as if the `multi` were split. Change it to "(a `multi` under a `thresh` stays one fragment in each subset that chooses it)".
- **N-2 (1532–1535).** Build impact (2) files `m10a_hotcold_vec_time_older2400_passes` under "E31 'within'". Hot/cold is an "under" test; the vector is unchanged because 2400 exceeds the threshold under either reading.
- **N-3 (7116).** "The policy is offered for display only **for this seat**" contradicts I-1's "the whole policy display-only". Change it to "seat s is fingerprint-disputed: the policy is offered for display only".
- **N-4 (7343–7344).** The hour form gives "refresh each UTXO within less than 1 hour". Give that clause its own wording under one hour ("refresh each UTXO at once").
- **N-5 (5601–5615).** "Within" and "under" are now the same test. Say so in one clause ("both mean at most the threshold") so a port does not look for a difference.

## Checks that came back clean

- **Deliberate choices:**
  - I-3's no-override `verify` failure agrees with the §6 minting-check text (6152–6155) and needs no `--accept-stub-mismatch` in `verify`'s synopsis.
  - M-4 is consistent everywhere, including E31's history note (1407–1410, amended in place) and the build-impact list (b).
  - E32 has no override, and no preset or spec vector repeats a placeholder (scripted scan of every quoted `tr(`/`wsh(` template).
- **Other tests on the I-2 list** read correctly over signer paths:
  - heir test and rerun (3945–3947);
  - hot-path warning (structural rule 3 forbids `thresh` and `multi`, so it is unaffected);
  - "key @i alone spends" (6185–6187, 7089);
  - single-sig root (5374–5377);
  - no-cold-owner-key ("keys of owner cold seeds alone satisfy it", 5442).
- **Thousands separators:** no printed height or block count without separators remains in quoted output (scripted scan). Flag values and script text are correctly left without separators.
