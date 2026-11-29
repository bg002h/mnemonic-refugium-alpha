# REVIEW mr1 r43: adversarial review of the E29–E34 errata fold (d3e0b8c)

- **Scope:** `git diff 6901ff0 d3e0b8c`, which folds build errata E29–E34 (and the M3/M4/M6 "other readings") into `design/SPEC_refugium_mr1.md`.
- **Errata source** (read-only): the build's `SPEC_ERRATA_mr_v0_1.md` (E29 at `a3897e5`, E30–E34 at `5a12acd`).
- **Line numbers** refer to the spec at d3e0b8c.
- **Checked against:**
  - the owner rulings: the status block, the §9 Q-rulings, Q25 (165), C1 (1512, 4027), I1, E28 §1 (972–977) and "Require a flag" (1274–1305);
  - §3 bundle list and entry order (2097–2170);
  - §4 decode order (2632–2646) and the heir's seating rule (2776–2847);
  - §5 invalid members (3017–3024);
  - §5c: letters (3580–3607), the heir test (3850–3905), the hot-child note (3930–3960), extra plates (4027–4070), kits (4138–4160), passphrases (4310–4320), precedence (a0) (4336–4365), the hot-path warnings (4714–4730), hot/cold (4783–4787), the no-cold-owner-key text (5375–5384);
  - §6: opening times (5456–5560), the paths and readings (6072–6130), the template `older()` warning (5991–5998);
  - §7: stubs (1825–1845), `verify` (6853–6920), `member` and `--as policy` (6940–7060), `current` (7184–7203).

## Counts

0 Critical / 4 Important / 13 Minor / 6 Nit

## Summary

- **Faithfulness.** Every folded erratum carries the build default as the errata state it. I found no contradiction of an owner ruling:
  - **C1:** the extra-plate trigger for a `--hot-child` parent without `--hot` follows the ruling's literal text, since such a card has no hot seat whose parent must be listed.
  - **"Require a flag":** the role refusal order keeps the every-seat rule ahead of spend-today and the rerun.
  - **Q25:** the bounded search is for indexes from 16 on and does not touch the 0 … 15 hot-child search.
  - **E28 §1:** the one-sided tests stay at the single rate of 660 s.
- **Consistency.** The problems are internal consistency between the new defaults and older text:
  - the display-only rule for a disputed seat against the registrability rule (I-1);
  - the new "signer path" against §6's lock-set paths (I-2);
  - the stub check against `verify`'s role as the minting gate (I-3);
  - the fingerprint dispute on a shared origin path (I-4).

---

## Important

### I-1: the disputed-seat display-only rule contradicts the registrability rule (6984–6995 vs 7019–7035)

**Two rules disagree:**

- 6987–6995 (E29) says that in `member --for-spend`, when the member uses a disputed seat, "the policy is offered **for display only**, not for registration".
- 7021–7035 still says `member --as policy` "offers the policy for registration whenever **at least one** seat that the member's policy carries … comes from a given seed or plate with a known master fingerprint". The summary at 7019–7021 says the same: "a policy registers on a device whose own seat it carries … whatever the other seats are".

**The conflict:** a member that carries one clean seeded seat and one disputed plated seat qualifies for registration under the second rule. The E29 default (`Bip388Policy::disputed`, where `for_registration` refuses with `NotRegistrableFingerprint`) makes it display-only. Two ports reading §7 would diverge.

**Fix:** at 7022, after "…with a known master fingerprint (E34)", insert:

> , and no seat it carries is **disputed** (§4; a disputed seat makes the whole policy display-only, *default*, E29),

At 7019–7021, add after "whatever the other seats are":

> (except a disputed seat, below)

### I-2: the "signer path" is defined for the heir test only; the other key-set tests still use §6's lock-set paths (3865–3871 vs 6073–6076)

**The two path notions:**

- §6 *Paths* (6073–6075) makes "a `thresh` path … one per distinct lock set of its satisfying subsets, **with the union of their keys**", and gives `multi` no rule.
- E29 (3865–3871) makes the heir spend-today test run over **signer paths**, one per satisfying subset or k-subset.

**The contradiction:** the same template now has two different path sets. Every other test that asks which keys satisfy a path stays on the union reading:

- "key @i alone spends" (4725–4729, 6967);
- the hot/cold "single-key path" (4785);
- the no-cold-owner-key test (5375);
- survivability's "some spending path needs no key of that seed" (4291).

**Example:** in `wsh(or_d(multi(1,@0,@1),…))` the union path has keys {@0, @1}. Under that reading:

- "key @0 alone spends" never fires;
- a seed on `thresh(1,…)` evades the hot/cold refusal;
- survivability of a 2-of-3 wrongly fails, because the one union path needs every key.

The single-sig-root warning was fixed to say "signer path" (5294), which makes the split explicit. These are funds-safety warnings, so a port that reads "path" as §6 defines it under-warns.

**Fix:** in §6 *Paths* (after 6076), add:

> **Signer paths** (*default*, E29): every test that asks which keys satisfy a path (§5c's heir spend-today test, its `hot` rerun and other rows, the hot-path warning, "key @i alone spends", the hot/cold one-template test, the BIP-85-root and no-cold-owner-key warnings, and survivability) runs over signer paths: each satisfying subset of a `thresh` and each k-subset of a `multi`/`sortedmulti`/`multi_a`/`sortedmulti_a` is its own path, with only its own keys; a key set satisfies a path when the path's keys are a subset of it. The lock-set paths above serve only the comparisons of a member with slot 0 (open, reorder, far-lock, lock-up) and the spending cost.

Then at 3865, replace the definition with "A spending path here is a **signer path** (§6 *Paths*)".

### I-3: a stub mismatch is only a warning in `verify`, which is the minting gate (1828–1830 vs 6064–6066, 6857)

**The conflict:**

- E29 (1829–1830) makes a stub mismatch "only a warning in `decode` and `verify`, which hand out nothing".
- 6064–6066 makes `verify --keys` "part of minting for every card … the step that checks the plates against the card (**stubs** and seating)".
- The §7 `verify` "fails when" list (6865–6867) has no stub failure.

**Consequence:** a plate minted from the wrong md1 card passes the minting check. Nothing else catches it until the owner's first `member`/`address`, which refuses (overridable), or the heir's `export`, which warns. "Hand out nothing" is the wrong criterion here: `verify` is the one step whose job is to fail on exactly this.

**Fix, option (a), recommended:** replace 1829–1830 "and only a warning in `decode` and `verify`, which hand out nothing (*default*, E29; …)" with:

> `verify` **fails** on it (a mismatched plate must be re-minted before engraving, §7 minting check), and `decode`, which takes no plates, has none (*default*, E29 amended; `member --for-spend` is `member` and refuses)

Add "a stub differs from the (0, 0) stub" to `verify`'s "fails when" list at 6865. This changes the build default, so list it as a build-impact item.

**Fix, option (b):** keep the warning, and add to 6064–6066: "a stub warning from `verify` is a minting failure: re-mint that plate".

### I-4: the fingerprint dispute is undefined on a shared origin path, and "a plate the rule would seat" is circular (2817–2847)

**The circularity:** 2833 says "A plate the rule would seat, or a plate with the card's key at a keyed seat, whose fingerprint differs from the one the card declares". §4's own definition (2790–2792) says a key *satisfies* a slot only if "the key's plate carries that same fingerprint". So the rule never seats such a plate, and a literal port never applies the dispute at an unkeyed seat.

**The shared-path gap:** "seat it by origin path" says nothing about which slot gets the plate when several seats share the path. The unchanged text two sentences earlier (2817–2825) says the recovery verbs "seat what fingerprints and origins do decide, and try every seating of the slots left undecided". That text also lists `--try-seatings` among the recovery verbs, and the new text omits it. The errata's source reading is "a plate the §4 rule seats in (a)", which only makes sense at a unique path.

**Fix:** replace 2833–2837's opening with:

> A plate at the origin path of **exactly one** seat, which the rule would seat there but for its fingerprint, or a plate with the card's key at a keyed seat, whose fingerprint differs from the one the card declares: the recovery verbs (`export`, `--try-seatings`, `member --for-spend`) seat it there with the **card's** fingerprint …

After "…conflicting fingerprint")", add:

> On an origin path several seats share, such a plate decides no seat and is left to the candidate seatings above.

---

## Minor

- **M-1** (6126–6127, 7190–7203). `current`'s N under one day is left *open*, although E33's default lists `current` in the family.
  - At N = 0 the warning prints "opens 0 days … refresh each UTXO within 0 days", which is the case E33 exists to prevent.
  - "N is below L" compares a rounded-down N.
  - Fix: adopt the family rule ("opens about N hours …", "less than 1 hour"), make the "below L" test compare the exact duration in seconds at 540 s per block, and drop "(*open*)".
- **M-2** (3902 vs 3990, 1470–1471). Thousands separators are inconsistent.
  - "as of tip <height>" takes separators (E29), but the r41 vector prints "for a deposit at tip 1250000".
  - Proposed rule, for §6 readings: in every printed message (warnings, refusals, notes, kit notes, checklists), heights, block counts and amounts carry comma thousands separators, fixed and never locale-dependent ("tip 1,250,000"). Script, descriptor or template text, command lines and flag values never carry them (`after(1260000)`, `--height 1250000`, `after(<out of range: height 500042560>)`).
  - Then change 3990 to "tip 1,250,000" and close build-impact item (6).
- **M-3** (7019–7046). E34 has three gaps:
  - a seeded or plated seat with no known fingerprint is not named in the registration note, which names only card-only seats; add "seat <i>: plate k carries no master fingerprint: a signer holding it cannot register this policy; give its seed";
  - the refusal at 7033–7035 should name such seats too;
  - the spec has no E34 vector; add the build's `m3_render_policy_no_fingerprint_card` case.
- **M-4** (5518–5533 vs 5475–5476). E31's tie split ("within" closed, "under" strict) produces a mismatch at `older(2016)`.
  - The heir test refuses it and the hot-path warning fires, but the template `older()` warning is silent and a seed on that path in a quorum passes the hot/cold test.
  - This contradicts §6's own principle that "each test errs toward refusing".
  - Recommend making "under" closed for the template warning and the hot/cold test, which is a build change, or mark E31's strict "under" as *owner to confirm*.
- **M-5** (6069, 6264 vs 6117–6130). E33 reaffirms that every other duration prints "in days to one decimal", but two quoted prints round differently.
  - "1 epoch ≈ 102 days" should read ≈ 102.4 days.
  - "Δ = 65,536 blocks ≈ 410 days" should read ≈ 409.6 days.
  - Fix the quotes, or put Δ durations in a named whole-day family.
- **M-6** (4216, 3862–3864). The `upgrade` vector's expected output reads "heir <name>: …"; it should be the concrete "heir bob: …". There is also no tie vector for "within": add "the same heir path with `older(2016)` is refused (the tie is within, E31)".
- **M-7** (2111–2115, 2170–2172 vs 2641–2646). §3 now says the bundle hot-seat rule "runs later, in §4's layer order", but no step of §4's decode order names it. Add "a bundle child letter on a seat that fails the hot-seat test" to step (4), after the template walk.
- **M-8** (3869–3871). The signer-path enumeration refuses any `multi` with C(n, k) > 4,096 (for example 8-of-16), which is a new `create` refusal whenever roles are given. It is avoidable: a kit satisfies a `multi` path when it holds at least k of its keys, so count instead of enumerating (enumerate only `thresh` subsets), or list the refusal among §7 `create`'s refusals.
- **M-9** (4340–4344). The (a0) shared-path text cites "§4 step (1)" for both plates. Step (1) places only the declared-fingerprint plate; the card's-key plate is placed by (a0) itself. Fix: "the one carrying the card's key (by (a0)) and the one §4 step (1) places by the seat's declared fingerprint".
- **M-10** (5378–5384). In the softer no-cold-owner-key text, "the first owner-cold path" is undefined (template order or earliest opening?). Describing it "by its block wait, else its time wait, else its latest absolute lock" misstates a path whose binding lock is a later absolute one. Fix: "the owner-cold path that opens first (at 600 s, as the lock-up window), described by its binding lock".
- **M-11** (3590–3607). The new letter-ambiguity refusal has no text, and the following "when the readings differ, … 'which give different seeds'" is now ambiguous and wrong for this case, where the seed is one. Add the text "these words are valid in <lists>: one seed, but letters <K> and <L>: add `--seed-language <n>=<lang>`", and change the next clause to "when the readings give different sentences".
- **M-12** (1393–1398). The status block says the fold was checked against the owner rulings, but I-1 to I-4 are inconsistencies with standing spec text. Mention that the fold changed normative text in §4 seating and §7 `--as policy`, so the re-review scope includes them.
- **M-13** (3020–3024). The invalid-member print gives only the height form, `after(<out of range: height N>)`. Add the time form (`… time N>`) and mark it *default*, M3 reading.

## Nit

- **N-1** (4716, 4728, 6970). The placeholders `<now|after N days>` should read `<now|after N days|after N hours|after less than 1 hour>`. Also say "1 day" and "1 hour" are singular.
- **N-2** (1829). `decode` takes no plates (synopsis at 6921), so "only a warning in `decode`" is vacuous.
- **N-3** (2839, 6988 vs 247). "Disputed" reuses r22 M2's historical term with a new meaning. Consider "fingerprint-disputed".
- **N-4** (6366–6369). E32's sentence could add that only `tr()` reaches a repeated placeholder, since rust-miniscript's sanity check refuses a repeated key in `wsh()`.
- **N-5** (6122). "the kit notes' N and M" should name the hot-child note (§5c).
- **N-6** (1751). "16 + 4,096 indexes" would read better as "indexes 16 … 4,111".

---

## Existing vectors whose expected outputs changed

| Vector | Line | Change |
|---|---|---|
| `upgrade` epoch-0 warning | 4216 | Now prefixed "heir <name>:". The vector should say "heir bob:" (M-6). |
| Template `older()` warning | 5530, 5996 | New: silent at `older(2016)`, fires at `older(2015)`. No earlier vector was at the tie. |
| Hot/cold test | 5531–5533 | New: `older(2016)` and `older(2400)` not counted. |
| Hot-path and hot/cold prints of `older(144)` | build only | Build vectors print "after 21 hours", not "after 1 day". No spec vector quoted the old form. |
| Extra-plate totals | 4060 | "+ 0 extra plates" is now always printed. No spec vector prints a total without extras, so none changes. |
| r41 hot-child note | 3990 | "tip 1250000" should become "tip 1,250,000" under M-2's rule. |
| E30 bundle refusal vectors | 2111–2115 | Unchanged: the two-child vector fails the per-entry second-child rule whether written in order or not. |
| Heir test `older(2400)` / `older(2000)` | 3879–3884 | Unchanged. |

## Items marked "owner to confirm" (and opens)

| Item | Where | Needs the owner? |
|---|---|---|
| E29: one-sentence reading with two letters refused; the merge refusal; English-first language when the letters agree | 3590–3604 | **No, a clear default.** Refusing is the only reading under which a seed's letter never depends on the reading or input order. `--seed-language` is the remedy. Drop the tag, and add the refusal text (M-11). |
| E29: `--passphrase <letter>=` counted by derived seed | 4314–4319 | **No, a clear default.** Counting inputs would refuse the plate-plus-words case that the r33 M-4 merge was built to admit. The merge depends on the passphrase, so no other order exists. |
| E29: extra-plate trigger without the parent of a `--hot-child` that fills no seat | 4030–4032 | **No, a clear default.** It is the literal scope of the C1 ruling: on a card without `--hot` there is no hot seat, and so no "hot seat's parent". Owner notice is optional, since it scopes an owner ruling. |
| E32: refuse or warn on a repeated placeholder | 6366–6369 | **Yes.** The spec reserved this for the owner. Only the build waits on it (RA stage E). |
| E33: whether `current`'s N prints hours under one day (*open*) | 6126–6127 | **No.** Adopt the family rule (M-1). |
| E29 build impact (6): thousands separators in the hot note | 1470–1471 | **No.** One rule (M-2). |
| Not tagged, but should be: E31's strict "under" | 5518–5533 | **Owner, or change it** (M-4). The literal reading goes against §6's "err toward refusing". |
| Not tagged: I-3's `verify` stub default | 1829–1830 | This is a reviewer recommendation that changes a build default, so flag it to the build thread. It is not an owner question. |

Pre-existing tagged items the fold did not touch: "Other rows" scope (3890–3892) and E28 §1 (972). This fold does not change either.
