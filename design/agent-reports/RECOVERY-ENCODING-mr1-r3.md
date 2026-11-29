# RECOVERY-ENCODING-mr1-r3: recovery completeness + encoding/determinism, round 3

Target: `design/SPEC_refugium_mr1.md` at `0bbb787` (card-carried slot table, §5, §5a–§5c; §3, §4, §6, §7, §10 updated). Diff reviewed: `git diff 8859307 0bbb787`. Whole spec read. Source checked:
`descriptor-mnemonic/crates/md-codec/src/{varint.rs,identity.rs,canonicalize.rs,origin_path.rs,use_site_path.rs,tag.rs,nums.rs,to_miniscript.rs,encode.rs}` and `agent-reports/FACTCHECK-mr1.md`.

Counts: **Critical 1, Important 12, Minor 10.**

What holds (verified, not re-flagged):
- Branch index limit. `c = 2·(S·e + s)` with `c + 1 ≤ 2²⁹ − 1` gives `e ≤ ⌊2²⁸/S⌋ − 1`, and this also holds for an S that does not divide 2²⁸ (S = 3: e = 89,478,484, s = 2 → 268,435,454). Member (8388607, 31) → `<536870910;536870911>` is correct. md-codec's `write_varint` refuses above 2²⁹ − 1 (`varint.rs`).
- Scan arithmetic in §7. Tip 900,000, A = 952,560, Δ = 26,280, horizon 584,400 gives e_k = 21, so 22 epochs; ×32×2 = 1,408; ×6×2 = 264. The exhaustive count is 18,990 epochs and 1,215,360 descriptors. The §4 floor is 30,460 epochs and 1.95 B scripts. All of these assume S = 32.
- Recovery case (a), plates plus mr1. The heir's scan covers every slot of every epoch in 0…e_hi. No slot can put a deadline *later* than slot 0's earliest deadline of that kind: shift and to-absolute only move deadlines earlier, and to-absolute with j = 0 lands on D_k(e) = the smallest template lock. So scanning by epoch, not by deadline, covers every slot the owner may fund under the §6 horizon guardrail, provided owner and heir compute e_hi identically (see I6).
- Recovery case (d), the old md1 only, gives member (0, 0) only. This is by design and the upgrade guardrails say so.
- The keyed `WalletPolicyId` is well suited to be a key check. It hashes the canonical tree plus one record per `@N` in index order. Each record holds the origin (overrides resolved), the use-site path, and fp and xpub with presence bits. The xpub is 65 bytes (chain code ‖ pubkey), so no network or version bytes enter the hash (`identity.rs:191`, `canonicalize.rs:341`).

---

## Critical

### RE3-C1: The header cannot be parsed. Rows and the seat map need counts that only the md1 payload supplies, and the payload's position is unknown until the header is parsed.

§3 puts the header first, then the md1 payload "verbatim". The header holds "S, then a preset id or the S − 1 encoded rows", where each row is "one operation per unit, in unit order". Operations carry variable-length arguments (4-bit k, varints, a swap bit). The seat map is "one label per `@i` … ⌈log₂ m⌉ bits each for m placeholders". The number of units U and the placeholder count m exist only after decoding the md1 tree and path declaration, and those sit *after* the header. The header is padded only to a 5-bit boundary, so the decoder cannot find where the payload starts without parsing the rows, and it cannot parse the rows without U.

The obvious fallback of moving the table to a trailer also fails. md1's TLV section "ends when codex32 total-length is exhausted" (`encode.rs:130`), so nothing can follow a verbatim md1 payload.

Scenario: a Go decoder given a card with 8 custom rows has no way to learn how many operations each row contains. A Rust implementation that "peeks" by trial-decoding md1 at every 5-bit offset would be non-normative and could accept ambiguous parses.

Fix: write U explicitly (4 bits, since there are at most 16 units) before the rows, and m (5 bits, n − 1 as md1 does) before the seat map. Add D rules requiring U to equal the walk's unit count and m to equal md1's `n`. Alternatively, write the header's total bit length as a leading varint. Either way, the header must be self-delimiting. Record this in §3 and Q1/Q11.

---

## Important

### RE3-I1: The shift operation clamps before the epoch shift, which contradicts "exactly j epochs earlier". Intermediate values can be negative, and j·Δ can overflow 32 bits.

The table defines shift as `after → max(min_k, value − j·Δ_k)` on the template value, in step (1). Step (2) then adds e·Δ, and the prose says "a shifted lock is always exactly j epochs earlier than the same lock at slot 0". These disagree whenever `H − jΔ < min_k`.

Example: template `after(900000)`, Δ = 52,560, j = 20, e = 20.
- Table reading: step 1 gives `max(1, −151,200) = 1`; step 2 gives 1 + 1,051,200 = **1,051,201**.
- Prose reading: H + (e − j)Δ = **900,000**.

These are different scripts, so a Go port that follows the prose would scan scripts that never held the owner's funds. The same problem affects any u32 implementation: `H − jΔ` underflows, and `j·Δ` alone can reach 2⁵⁸ because j and Δ are each varints up to 2²⁹ − 1. Rust debug builds panic on that overflow and release builds wrap.

Fix:
- Drop the `max` from the shift row. Define shift as an offset of −j·Δ_k applied in step (2), with the only clamp in step (3).
- State that all lock arithmetic is done in signed 64-bit integers.
- Bound j with a D rule: j ≤ the last valid epoch, and a larger j refuses. Otherwise a card can carry j = 2²⁹ − 1, which means nothing and invites overflow.

### RE3-I2: `open` and the epoch shift are ambiguous.

Step (2) shifts "template `after()`s by e·Δ_k". After an `open`, a lock that was a template `after()` holds `after(1)`. Is it still "a template `after()`" in step (2)?
- Reading 1: yes, so it becomes 1 + e·Δ, which is not open at all.
- Reading 2: no, so it stays `after(1)`.

§6 ("Locks an open slot sets to their minimum are excluded") implies reading 2, but §5a never says so. The classic preset's rows 15 and 16+k are all `open`, so every classic card depends on this answer.

Fix: say that step (2) shifts only `after()`s that step (1) left as template values or shifted. Locks set by `open` (and by to-absolute) are final before step (3). Add a test vector: an `open` of a height `after` at e = 5.

### RE3-I3: The add-wait insertion point is under-specified, and it is undefined on an `andor` (X, Y) alternative.

"Inside any single-child wrappers the branch already carries" has two defensible readings, because md1 carries `c:` explicitly: `pk(A)` arrives as `Check(PkK)` (`tag.rs`).
- On the branch `c:pk_k(A)`, one reading gives `c:and_v(v:older(v),pk_k(A))` and the other gives `and_v(v:older(v),c:pk_k(A))`. The script is the same, but the md1 bytes, the BIP 388 policy text and the `WalletPolicyId` differ. So `member --as md1|policy` differs between ports, and so does signer registration.
- On `d:` and `j:`, the placement changes the script itself. `d:and_v(v:older,X)` gives `DUP IF <v> CSV VERIFY X ENDIF`, while `and_v(v:older,d:X)` puts the CSV check outside the IF.

Separately, when the branch is the `(X, Y)` alternative of an `andor`, there is no single node to wrap. Wrapping X breaks X's Bdu requirement. Wrapping Y works. Neither is stated.

Fix: define the insertion point exactly.
- Descend through the wrappers `a:`, `s:`, `n:`, `v:` only.
- Never descend through `c:` (whose child is `pk_k`/`pk_h`), `d:` or `j:`.
- On an `andor` (X, Y) alternative, wrap Y.

Add vectors for `c:`, `v:c:`, `j:` and `andor`.

### RE3-I4: The Liana internal key's chain code is ambiguous once a row removes a tap leaf.

`liana_unspendable_xpub` hashes "the tree's own leaf keys, in wire order, per occurrence" (`nums.rs:37–55`). §4 says the chain code "uses the account xpubs' pubkeys, which are the same for every member". That is only true if the list comes from the card as written. A row that removes a leaf (`off`) changes the member's leaf-key sequence. A port that calls md's recipe on the *member* tree gets a different internal key, and so different addresses for every member of that slot.

Fix: state that the chain code is computed once, over the leaf-key occurrences of the template as written (member (0, 0)'s tap tree in wire order), and is reused unchanged for every row. Add a vector with a leaf-removing row under `UNSPENDABLE(liana)`.

### RE3-I5: Seeds-only recovery (§5c) has no bound, an unpinned key check, and undefined edge cases.

1. **Bound and collisions.** md1 allows up to 32 placeholders (`origin_path.rs`: n is 5 bits), so a seat map can have up to 32 labels. The search is n! assignments, each with a 2⁻³² false-match chance:

   | labels | assignments | chance of a false match |
   |---|---|---|
   | 8 | 40,320 | 9.4·10⁻⁶ |
   | 10 | 3.6 M | ≈ 8·10⁻⁴ |
   | 12 | 479 M | ≈ 0.11 (and minutes of hashing) |
   | ≥ 14 | — | infeasible, and false matches are nearly certain |

   "More than one match is reported" then strands the heir.

   Fix: `create` refuses (P) a seat map with more than 8 labels. Alternatively, replace the single key check with a per-label tag (e.g. 8 bits of H(label's first xpub)), which turns the search into near-linear matching. Put the collision budget in the spec.

2. **Key-check construction.** "Keyed `WalletPolicyId` of member (0, 0)" does not say which fingerprint records enter the hash, and `WalletPolicyId` is presence-significant on fp (`identity.rs:263–275`). An owner using `--seat-map-from-fingerprints` without `--fingerprints` has fingerprints in hand; if `create` hashes them, a seeds heir might reproduce the check but a plates heir cannot.

   Fix: define the key check as `compute_wallet_policy_id` of the embedded (0, 0) descriptor with a Pubkeys entry (65-byte chain code ‖ pubkey) for every `@i`, and with fingerprints exactly as the card's Fingerprints TLV declares them, no more and no fewer. Add this construction to §3's frozen list.

3. **Shared path declaration with a repeated label.** A card with one shared origin path and a seat map that repeats a label (e.g. `A,B,A`) derives the same xpub twice from seed A. That is a duplicate key, refused by BIP 388, so no release can issue such a card.

   Fix: add a D rule: placeholders with the same label must have distinct resolved origins, counting `OriginPathOverrides` (the spec says "the origin path md1 declares"; overrides win in `expand_per_at_n`). The same applies to Divergent declarations with equal paths.

4. **Seed count differs from label count.** Only n seeds to n labels is defined. With more seeds than labels (an extra, unrelated seed), the search should cover injections into subsets. With fewer, and plates for the rest, the search is over injective partial assignments, and the plate-filled slots follow §4 among the remaining slots. That is consistent, because restricting a monotone matching keeps it monotone, but the spec should say so. It should also say what happens when a seed and a plate both supply the same key: dedupe it, rather than failing with "key used twice".

5. **Unresolved origin.** A card with an "unspecified / supply on restore" origin cannot carry a seat map. Make that a D rule.

### RE3-I6: e_hi is undefined for a kind that comes only from an anchor.

§7 defines e_k "for each absolute-lock kind the template has", from "the smallest one in the template". Consider a template with no `after()` at all, whose deadlines come from an `anchor_height` via a to-absolute swap. §4 D admits such a card: it has an anchor. Its e_hi is then a maximum over an empty set.
- One reading yields 0 (the heir scans epoch 0 only, and the owner's guardrail lets them fund epoch 0 only).
- The other yields "every valid epoch": up to 268 M epochs at S = 1, so an unbounded default scan.

The same ambiguity covers a height template plus a time anchor: is the time kind counted?

Fix: define e_k over the set's deadline functions D_k (anchor or smallest template lock) for every *present delta*, not over the template's kinds. Owner and heir use that same frozen function.

### RE3-I7: The default horizon margin makes `current --lead 10y` (the §10 long-sleep flow) cross e_hi routinely, pushing owners onto `--beyond-horizon`.

- The owner's e_hi is computed at tip − 28,800 blocks: first e with `A + eΔ > T − 28,800 + 584,400`.
- `current --lead 10y` at tip T returns the first e with `A + eΔ ≥ T + 584,400`.

The second can be e_hi + 1 whenever `A + e_hi·Δ` falls in `(T + 555,600, T + 584,400)`. That happens with probability ≈ 28,800/Δ: about 55 % at Δ = 52,560, and always at the 16,384 floor. For a slot with shift or to-absolute j ≥ 1, `current --slot S` needs roughly j more epochs, so it is refused essentially always.

The refusal is safe, but the documented use case steers the owner into the one override that creates a recovery hole.

Fix, either of:
- make e_hi's horizon the default horizon plus 180 days (the heir scans slightly more);
- or have `current` cap its answer at e_hi and print the achieved lead ("lead 9.4 y, the most the heir's default scan covers").

Also compute e_hi per slot, as the maximum over slots of the first epoch where *that slot's* earliest deadline passes the horizon. Then shifted slots get their own reach. The heir's scan grows by at most max j epochs.

### RE3-I8: The D rule "lockless member" contradicts §10's pruning, and the §4 open question contradicts the header rules.

§4 D refuses "a row that fails §5a (… an invalid or lockless member)". §5a requires only "at least one spending path". §10's "no heir-alone path" pruning row usually removes the only lock. For example, `or_d(pk(A),and_v(v:pk(H),older(N)))` with the heir branch removed leaves `pk(A)`: a lockless, valid member that §10 endorses. A decoder applying §4 literally refuses a card that `create` issues, violating "a decoder never refuses what a release can issue".

Separately, §4's *Open* question ("an `older()`-only template with an anchor, but no to-absolute swap") describes a card the §3 flag rules make undecodable. The anchor is present only when its delta is present, and the delta only when a swap produces that kind.

Fix: delete "lockless" (or define it exactly and make it P). Restate the open question as "should the anchor/delta flag rules admit a producer-less anchor".

### RE3-I9: Row validity is a D rule defined by "rust-miniscript's sane check", which is not frozen.

§5a makes validity a decode rule: "types, non-malleability, no height/time mixing, … rust-miniscript's sane check". rust-miniscript's `sanity_check` also covers `requires_sig`, resource limits and repeated keys, and its behaviour changes across versions. The Go port has no rust-miniscript. So a later Rust release, or the Go port, can refuse a card an earlier release issued. For example, a `--lockup-slot` row whose member fails a newly tightened check makes the heir's `export` refuse the whole card.

Fix:
- Freeze an explicit predicate list per `mr` version: type B at the root, non-malleable, no timelock mixing on a path, a specific script-size/ops limit per context, and at least one spending path.
- Test the list by vectors, not by library.
- Consider making anything beyond typing P-only for the decoder, with a loud warning. Per-member failure then disables that member, not the card.

### RE3-I10: The deadline guardrail may skip shifted and to-absolute locks.

§6 refuses a member "any of whose deadlines, among the locks still at their epoch values, is already past". A lock that was shifted, or created by a to-absolute swap with j > 0, is arguably not "at its epoch value".
- A to-absolute swap is also not listed as making a member *open* unless it clamps.

So a long-sleep row `after(D(e) − 3Δ)`, funded at an epoch where `D(e) − 3Δ` is already past but unclamped, is not refused, and the heir or co-signer path is live immediately.

Fix: check every absolute lock of the evaluated member except those an `open` set to the minimum. Count a to-absolute lock that is past or within `--min-lead` as open.

### RE3-I11: `upgrade` has no slot-table, seat-map or anchor options.

`create` requires `--slots | --preset` ("no silent default") and has `--seat-map`, `--anchor-*`, `--lockup-slot`, `--open-slot` and `--same-seed`. The §7 synopsis of `upgrade` has none of them. So what `upgrade` issues is unspecified. An implementation will pick something (probably `none`), and the md-cli-style manual flag-coverage lint has nothing to mirror.

Fix: give `upgrade` the same slot-table, seat-map, anchor and row-override flags, with the same mandatory choice.

### RE3-I12: Set-id coverage and card-byte canonicality are undefined.

1. **What the set id covers.** A preset and its explicit expansion yield identical members but, if hashed over bytes, different set ids and different card bytes. `S = 1` with zero rows and preset `none` is another such pair.
2. **The seat map in the set id.** If the seat map and key check are in the "header" that the set id hashes, the key check (32 bits of an xpub-bearing hash) makes the set id user-specific. That contradicts §3: "names a template and its deltas, not a user".
3. **Non-minimal varints.** md-codec's `read_varint` accepts non-minimal encodings: value 5 with L = 14, or any value in extension form (`varint.rs:48–58`). So one card has many byte strings, and a set id over raw bits is not a function of the card's meaning.

Fix:
- Define the set id over a canonical re-encoding: expanded rows (or preset id; pick one and D-refuse the other form), with the seat map and key check either explicitly included (and the §3 claim amended) or explicitly excluded.
- Make non-minimal varints, non-zero padding bits and redundant preset/S encodings D refusals. No release issues them.

---

## Minor

### RE3-M1: The size estimate is in bytes, but engraving cost is in symbols. The "~20 bytes" is an understatement.

- **Structure only.** 8 rows × 4 units × 3 bits = 96 bits (12 bytes).
- **With arguments.** Each row might carry a halve (4 bits) and a set-wait of 1008 (varint 4 + 10 = 14 bits). That adds 144 bits, for a total of about 30 bytes ≈ **48 symbols**.
- **The stated figure.** "20 bytes" means about 6 arguments in total. It is still 32 symbols, 40 % of a single string.
- **Effect on real cards.** FACTCHECK card A (33 symbols as mr1) goes to about 65. Card E (61) is chunked.
- **Other bits not counted.** The seat map plus key check add m·⌈log₂ m⌉ + 32 bits (about 8 symbols for 3 keys). S, the preset flag and U (RE3-C1) add more.
- **Stale figure.** §3's "6-symbol header" is now stale.

Fix: state sizes in symbols, including the seat map. Consider a per-row U-bit non-keep mask plus opcodes only for non-keep units. At U = 16 with 1–2 active units per row, that costs 22 bits versus 48.

### RE3-M2: Argument ranges need explicit D refusals.

Name each out-of-range value and make it a D refusal:
- halve k = 0 (the field allows it);
- set-wait or add-wait v = 0, or v > 65,535;
- to-relative swap v outside 1…65,535;
- shift j = 0;
- S = 0, or S > 32;
- S that disagrees with the preset's own S (classic: 16 + L);
- seat labels that are not a restricted-growth string (label(@0) = 0, and each label ≤ max so far + 1).

A decoder that silently accepts any of these would give two ports different members.

### RE3-M3: `open` on a unit without a lock, and constant-`0` units, are unaddressed.

The missing-target list omits `open`. The classic preset's row 15 applies `open` to every unit, including lockless ones, so this must be allowed. Say so explicitly, so a Go port does not refuse every classic card.

`l:` and `u:` arrive as `or_i(0,X)` and `or_i(X,0)`, so each yields a constant-`0` branch unit. Such units count toward the 16-unit cap. `off` on the sibling of a `0` leaves an unsatisfiable `0`. Extend the "keep only" rule for `and_n` to every constant-`0` branch, and make it D.

### RE3-M4: The key check could also resolve seating from plates.

When a card has a key check, `export --try-seatings` can select the right seating offline instead of emitting K! scans. `verify --keys` can check it too, which would also catch an owner who engraved the wrong plates. Neither use is specified.

### RE3-M5: The seeds path does not cover passphrases or non-master ms1.

A BIP-39 passphrase, or an ms1 card carrying an account-level xpriv, makes every assignment fail. The spec should say:
- "no match" suggests a passphrase;
- a passphrase can be given per seed;
- an xpriv at a depth that cannot derive the declared origin is refused by name.

### RE3-M6: `current --slot S` is vacuous for a slot with no absolute locks.

A row that swaps or removes every `after()` leaves a member with no deadlines. "Every absolute deadline ≥ L" then holds at every epoch. State the answer: the current tip's epoch, with a note that the epoch changes only the branch.

### RE3-M7: The slot table is immutable for the life of the set.

Reissuing a card with a different S remaps every member at e ≥ 1, because `c = 2(S·e + s)`. Funded members then sit at chains that the new card scans with different rows and lock values, so an heir holding only the new card misses them. The sibling check blocks this only if the owner answers it truthfully.

Say explicitly in §5 and in `create` output that the slot table can never be extended, and that a new slot needs a new account.

### RE3-M8: Classic preset indexing needs pinning.

State that "the k-th unit that holds a lock" is 0-based over the unit order, counting root and branch units that hold any `after` or `older` in the template as written. So row 16 opens the first such unit. State that rows 1–14 on a template with no `older()` are all keep, and are exempt from the duplicate-row P rule.

### RE3-M9: `older()` bits outside the value and the type flag are unaddressed.

md1 stores `older` as a 32-bit literal. halve and set-wait act "on its 16-bit value, time flag kept". Say whether consensus-ignored bits (16–21, 23–30) are preserved, or refused at `create` and at decode. Otherwise ports may differ on a card that carries them.

### RE3-M10: The seat map and key check are missing from the frozen list.

§3's frozen-per-version list covers what decides members and seating. It omits the seat-map semantics, the key-check construction (RE3-I5.2) and the seeds search rule, which decide the seeds-only heir's result. Add them.
