# RECOVERY-mr1-r1: recovery-completeness lens

- **Target:** `design/SPEC_refugium_mr1.md` at `454cfb1` (fold 1).
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), recovery-completeness lens only.
- **Question:** can an heir holding only the engraved plates (mk1 + mr1), years or decades later, with a future re-implementation of the format, find and spend every member that ever held funds?
- **Settled, not re-derived:** FACTCHECK-mr1 (ladder, max epoch, miniscript bounds, BIP 65/68, verbatim payload, 80-symbol cap). Operator rulings taken as given: mainnet funds, heir chooses depth (default + exhaustive), one mr1 per key set.
- **Checked against code:** md-codec `tag.rs` has no `l:`/`u:`/`t:` tags, so `l:X`/`u:X` reach the md1 bytes as `or_i(0,X)`/`or_i(X,0)` and `t:X` as `and_v(X,1)` (bears on RC-3). A NUMS internal key is the fixed BIP-341 H point (`nums.rs`), the same for every member, so NUMS templates rebuild from card bytes alone. The §7 example arithmetic was recomputed: e_hi = 19, 18,990 epochs, 1,215,360 descriptors.

**Counts: 0C / 6I / 6M / 1N**

---

## Important

### RC-1: Important. `--lead` is uncapped, so the default `--horizon` scan can miss the funded epoch
*Section:* §7 `current`, §7 Recovery (default), §6.
*Scenario:* the default scan is complete only while every deposit went to an epoch whose earliest deadline was at most `--horizon` (10 y) past the tip. Nothing enforces that. The product is sold as deep storage "for years", so an owner runs `mr current --height 900000 --lead 15y` and deposits at the epoch it returns. The owner dies soon after. The heir runs `mr export` with the default horizon at nearly the same tip, and e_hi is the first epoch past tip + 10 y. The funded epoch lies past tip + 15 y, beyond e_hi, so `scantxoutset` returns nothing. The same happens when the owner picks `mr member --epoch E` directly, or passes a wrong `--height` such as a typo or a testnet height. The operator's "exhaustive on request" does not rescue this reliably. The heir has no reason to suspect that the default missed anything. For a small Δ, exhaustive is also impractical (RC-9). The fold dropped J5-1's L_max cap (Q-C) without replacing it, so this gap is new in the fold.
*Fix:* `current`, `member` and `address` refuse, unless an explicit flag is given, any member whose earliest absolute deadline lies beyond tip + the default horizon, and say that "an heir's default scan will not see this". `export` prints on every run, and loudly on zero hits, that funds beyond e_hi need `--exhaustive`.

### RC-2: Important. `export`'s default mode has no tip input, and e_hi is undefined for mixed-kind sets
*Section:* §7 `export`, §7 Recovery.
*Scenario:* the default range is "anchored on the current tip", but the `export` signature takes no `--height`/`--time`. The spec also says (for `current`) that the tool never reads the clock. One implementation reads the clock, another uses the card's creation height, and a third requires a flag. The heir gets different ranges from each, and a stale anchor shrinks e_hi (RC-1). A template with both a height `after()` and a time `after()` in different branches (which §4 allows) has no defined "earliest absolute deadline", because the two are in different units.
*Fix:* `export` requires `--height`, plus `--time` when the template has a time `after()`, whenever the range is not given explicitly. For mixed sets, e_hi is the maximum of the per-kind e_hi values, each in its own units as `current` does. The tool prints the tip, the horizon, e_hi and the index range it used.

### RC-3: Important. The locked-branch index (slots 16–31) is ambiguous across implementations
*Section:* §5 Locked branches.
*Scenario:* two conforming re-implementations index different branches, so slot 16+k opens different locks. An heir's tool then scans scripts that never held funds, and misses a deposit the owner made at a slot ≥ 16 with `--open-slot`. The prose leaves at least four cases open:
(a) Disjunctions under a conjunction, e.g. `and_v(v:or_d(A,B), or_i(C,D))`. This could give {A,B,C,D}, a cross product, or no split at all, because the root is not a disjunction.
(b) A lock above an **inner** split. For example, branch `and_v(v:older(n), or_i(X,Y))` under a root `or_d`: does `older(n)` belong to the outer branch, which slot 16+k then opens, or to "no branch", as it would at the root?
(c) Whether leaf-only splitting or nested branches are indexed, and so how locks in a parent and its child branches are counted.
(d) `l:`/`u:` arrive as `or_i(0,X)`/`or_i(X,0)` (md-codec has no separate tag), and `t:` arrives as `and_v(X,1)`. Whether these count as disjunctions is unstated.
"md1's canonical tree order" also does not name the traversal (pre-order, left to right?). FACTCHECK lists this rule as not machine-checked. Because md1 decode→encode preserves the tree, the rule can be made exact.
*Fix:* state the index as a normative algorithm over md1 tree tags. Cover conjunction-over-disjunction, locks above inner splits, `or_i` with a `0` child, the traversal order and ties. Ship test vectors (template → ordered branch list → per-slot lock values) that a Go port must reproduce.

### RC-4: Important. The scanned address-index range is unspecified
*Section:* §7 `export`, §7 Recovery.
*Scenario:* `scantxoutset` has no gap logic, so it scans exactly the range it is given. The spec says "an explicit range" and uses "range 100" only in the size example. Over several years, an owner's current epoch (with its change chain c+1) can hand out more than 100 addresses, and a coordinator's change counter can advance on every spend. A UTXO at index 140 is invisible to a range-100 scan, and nothing tells the heir to widen it.
*Fix:* fix a default range (e.g. 0–999, affordable at 1,280 descriptors) with a `--range` flag. Specify that any hit in the top part of the range triggers a warning to rescan that member wider.

### RC-5: Important. The default range is undefined once every epoch of a time set is within the horizon
*Section:* §7 Recovery (default), §5 Epoch axis.
*Scenario:* the lens is "years or decades later". Take `after(1800000000)` with a one-year Δ: epochs 0–11 end on 2038-01-19. For any heir scanning after about 2028, every valid epoch's deadline is earlier than tip + 10 y, so "the first epoch whose earliest deadline lies beyond tip + horizon" does not exist. Read literally, an implementation scans nothing, errors out, or has undefined behaviour. The same happens for any set whose last valid epoch is within the horizon of the tip. This is fold-introduced, because the horizon rule arrived with J5-1.
*Fix:* define e_hi = min(that epoch, last valid epoch). When no epoch lies beyond the horizon, the default scans every valid epoch.

### RC-6: Important. No version or frozen-semantics rule, so a newer card read by an older tool can silently misparse
*Section:* §3 Header fields, §5, §9 Q1.
*Scenario:* a later version adds a header field (for example a hashlock delta, since hashlocks are deferred) or changes a slot rule. A v1 tool found by an heir decades later parses the v2 card as v1, derives the wrong deltas, branches or locks, and scans scripts that never held funds. Nothing refuses. The converse holds too: a future re-implementation needs to know that the slot table, the minimums, the stride of 32, the branch formula and the locked-branch algorithm are part of version 1 and never change under it. The spec does not say so.
*Fix:* decoders refuse an unknown mr version, and an unknown md1 payload version. Everything that decides a member's script or branch is frozen per mr version, and any change bumps the version. Say both in §3.

## Minor

### RC-7: Minor. Delta presence must be explicit in the header
*Section:* §3 Header fields.
*Scenario:* the deltas are "present iff" the template has that `after()` kind, but the template follows the header. A decoder that infers presence from the template cannot find where the payload starts. Two implementations may also choose different ways to signal presence.
*Fix:* make the presence flags normative (the trial layout already has two), and refuse on decode when a flag disagrees with the template's lock kinds.

### RC-8: Minor. Stub mismatch at (0,0) and the order in which mk1 cards are minted are unspecified
*Section:* §2 mk1 binding, §7 `create`.
*Scenario:* `create` requires `--keys <mk1…>`, but the mk1 stub must be the (0,0) policy id of a template that has not yet become a card, and the spec gives no order. An owner who improvises (J1's `mr member … --as md1`, then `mk encode --from-md1`) binds the plates to another member. When the heir's `mr` checks stubs at (0,0) and they mismatch, the spec does not say whether it refuses, which would block correct keys, or warns.
*Fix:* `mr decode` (or a keyless `create`) prints the (0,0) policy id to mint mk1 from. A stub mismatch at (0,0) warns and names the member it does match, if any, and never refuses keys that seat.

### RC-9: Minor. `--exhaustive` can be infeasible for small Δ and is not batched
*Section:* §7 Recovery (`--exhaustive`), §4.
*Scenario:* §4 bounds Δ only below by zero. With Δ = 144 blocks and `after(900000)`, exhaustive covers about 3.47M epochs, or about 2.2 × 10⁸ descriptors, beyond any single `scantxoutset` request or memory budget. The heir's fallback for RC-1 is then not usable in practice.
*Fix:* set a minimum Δ at `create`, or print the exhaustive size at `create`. Specify that exhaustive output is emitted in batches sized for one `scantxoutset` call each.

### RC-10: Minor. The `importdescriptors` form does not specify `timestamp`
*Section:* §7 `export`.
*Scenario:* if the export emits `"timestamp": "now"`, Core skips the rescan. The heir's watch-only wallet then shows a zero balance and the heir concludes the set is empty.
*Fix:* emit `"timestamp": 0`, or the set's creation time if one is ever recorded, on every entry.

### RC-11: Minor. The scan range is undefined for `older()`-only templates, if Q2 admits them
*Section:* §4 (open), §7 Recovery.
*Scenario:* with no absolute deadline, e_hi is undefined and "every valid epoch" means 8,388,608 epochs.
*Fix:* if Q2 admits these templates, the spec must give them a finite, complete bound (such as an engraved epoch cap). Otherwise refuse them. This becomes Important the moment Q2 says "admit".

### RC-12: Minor. The heir cannot tell that a found UTXO is in a slot whose rule has since been disputed
*Section:* §7 `export` labels.
*Scenario:* when a hit is labelled only (e, s) plus unlock heights, a slot ≥ 16 hit that disagrees across tools (RC-3) cannot be cross-checked.
*Fix:* for slots 15–31, the labels also list which locks were opened. This is the same text `member` already prints.

## Nit

### RC-13: Nit. The §7 Recovery example does not state its range or chain assumptions
"1,280 descriptors, one `scantxoutset` pass" leaves the per-descriptor range unstated. Add "at range N" so it matches the exhaustive line.
