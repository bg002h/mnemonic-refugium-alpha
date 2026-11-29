# RECOVERY-mr1-r2: recovery-completeness lens, round 2

**Target:** `design/SPEC_refugium_mr1.md` at commit `5522c0d`
**Lens:** can an heir holding only the engraved plates (mk1 + mr1), decades
later, with a future re-implementation, find and spend every member that ever
held funds?
**Counts: 0C / 4I / 3M / 2N**

Not re-derived (settled): FACTCHECK-mr1.md; measured scan timings. Checked
inline: the §4/§7 scan-size arithmetic (37 epochs → 2.368 M scripts ≈ 7 min;
30,460 epochs → ≈ 95 h ≈ 4 days; e_hi = 21 example) all reproduce. md's
seating satisfaction table was read from source
(`descriptor-mnemonic/crates/md-cli/src/seat/satisfy.rs`, `directive.rs`).

## Heir's path, as specified

1. Holds: N mk1 plates (xpub + origin path, fingerprint optional, stub = (0,0)
   policy id) and one mr1 card. Has a Core node.
2. Runs `mr export <mr1> --keys <mk1…> --height H --time T` (tip from
   `getblockchaininfo`). mr decodes the card (§4 admission runs on decode),
   seats the plates by the §4 rule, prints the `@i=` list, set id and epoch
   range 0 … e_hi, and emits batched `scantxoutset` objects.
3. Runs each batch. On a hit at (e, s), runs `mr member --for-spend` to get a
   descriptor/policy, registers with a signer, spends.
4. If the rule fails: `export --try-seatings`, then explicit `@i=` bindings.

Where this path can block or silently miss funds is below.

## Important

### RC2-1: Important. `member` and `address` never check explicit bindings against the seating rule, so the owner can fund a seating the heir's default scan never looks at

**Section:** §4 "Owner side: bindings are explicit" / "`create` and `upgrade`
apply the heir's rule…"; §7 `member`, `address`, Recovery.

**Scenario.** A template with distinct roles, e.g. primary key A and heir key
B, both at `m/48'/0'/0'/2'` (the common case: every cosigner uses account 0).
At `create` the owner binds `@0=A @1=B`, which matches rule (3), so `create`
issues the card. A year later the owner runs
`mr member --epoch 3 --slot 0 --keys @0=B @1=A …` (swapped by hand, or pasted
from a different note) and funds the resulting descriptor. §4 requires the
rule comparison only in `create` and `upgrade`. `member` and `address` take
`@i=` bindings but run no comparison, and §4 cannot require one without an
exception, because the `--try-seatings` flow feeds non-rule seatings into
`member`/`address`. The heir's default `export` seats `@0=A @1=B`, succeeds,
scans scripts that never held funds, and reports nothing found. The "not
proof of absence" message names `--exhaustive` and `--beyond-horizon`, not
`--try-seatings`. §7 also presents `--try-seatings` as the escape "when the
rule fails". Here the rule succeeds, so nothing points the heir at it.

The same gap covers satisfaction. The spec never says `member`/`address`
check that an explicit `@i=` key's origin path (and declared fingerprint)
satisfies slot `@i`. md's `--seat` does check it ("can never place a card
the engine would not").

**Fix.** In `member` (without `--for-spend`) and `address`, run the §4 rule
on the given keys and refuse when an explicit binding differs from it. Offer
an override (e.g. `--seating <label>`) that the `--try-seatings` labels
supply, and require satisfaction in every verb. Make the default `export`
"not proof of absence" text also name `--try-seatings`, and state that it
runs whether or not the rule succeeds.

### RC2-2: Important. A card that declares fingerprints, plus plates that lack them (or carry a wrong one), leaves the heir with no specified path, although the scripts are fully computable

**Section:** §4 seating rule ("a card that declares fingerprints can only be
seated from plates that carry them"); §6 "Unengraved sets"; §7 `verify`,
`export --try-seatings`.

**Scenario.** The owner types a template with `[fp/path]` origins, so the
card carries a fingerprints TLV. The plates are minted with
`mk encode --privacy-preserving`, or later re-minted that way from a record
file that lacked fingerprints. `create` said to mint with fingerprints, but
the check that would catch this, `verify --keys`, is optional. §6's
end-of-create instruction is only "`mr verify --set-id` passes". Decades
later the heir runs `export`. Every declared slot is unsatisfiable (md's
satisfy table: declared `Some(f)` against plate `None` is "never"), so the
rule fails. `--try-seatings` is defined as permuting "the shared-origin
slots". The spec does not say whether it, or explicit `@i=` bindings in
`export`, ignore the fingerprint test. Stock md cannot help:
`md --seat` refuses a plate that fails a declared fingerprint
(`seat/directive.rs`). Fingerprints never enter a scriptPubKey, so the heir
holds every byte needed to derive the funded scripts, and the spec still
gives them no command that does it. A literal re-implementation of §4 would
refuse.

**Fix.** On the recovery verbs (`export`, `--try-seatings`,
`member --for-spend`), make a declared-fingerprint mismatch or absence a loud
warning. Seat by origin path and canonical order, treating declared
fingerprints as absent, because they cannot change a script. On the owner
side, make `verify --keys` part of the §6 "this set is unrecoverable until…"
line when the card declares fingerprints.

### RC2-3: Important. Admission runs on decode, so a card created with `--small-delta` can be refused at the heir's `export`

**Section:** §4 heading "Admission (refuse on create and on decode)"; §4
minimum-Δ bullet (`--small-delta`); §7 `decode`, `verify`, `export`,
`member` synopses.

**Scenario.** The owner creates a set with Δ = 8,064 blocks using
`--small-delta`. `create` prints "the heir's resulting default and exhaustive
scan times", which implies the heir can scan it. But §4 says admission
refuses on decode, and no recovery verb (`decode`, `verify`, `export`,
`member --for-spend`) lists `--small-delta`. The heir's `export` refuses the
engraved card. An heir who doesn't know the owner's override, or a
re-implementation that follows §4, cannot read the set at all. The same risk
applies to any admission rule that a later release of the same `mr` version
tightens: admission bounds are not on §3's frozen list, so a floor or cap
changed in a later release would refuse previously valid engraved cards at
decode.

**Fix.** Split §4 into rules that make a card undecodable (malformed,
structurally unsafe to derive: flag/lock-kind disagreement, use-site path,
mixed kinds, more than 16 branches) and owner-policy rules (the Δ floor,
Liana-unspendable if that stays a *default*). Decode and every recovery verb
accept owner-policy violations with a warning that prints the scan cost.
Either freeze the decode-time rules per version or state that a decoder
never refuses a card that an earlier release of the same version could
issue.

### RC2-4: Important. The frozen-per-version list omits the seating rule and the default index range

**Section:** §3 Versioning; §4 seating rule; §7 `export` `--range`,
`address` range warning.

**Scenario.** §3 freezes "everything that decides a member's branch or
script" and "everything the owner's guardrails and the heir's default scan
must agree on", then lists stride, branch formula, slot table, minimums,
ladder, locked-branch algorithm, e_hi, horizon and 9-minute conversion. The
§4 seating rule is missing. It decides which xpub sits in which `@i`, so it
decides every script. That covers the satisfaction test, the 33-byte
compressed-pubkey bytewise order, lowest key to lowest `@i`, the
within-origin grouping, and sortedmulti members still ordered. Suppose a
future re-implementation sorts by xpub string, or by fingerprint, or orders
per stored-vs-typed numbering. The rule then *succeeds* with a different
seating, the heir scans the wrong scripts, and (per RC2-1) nothing prompts
`--try-seatings`. Also missing: the default range N = 1000. The owner's
`address` warns against "export's default range", so owner and heir must
agree on it. So is the receive = `c`, change = `c+1` assignment of the
split-chain output, if the branch formula is not read as covering it.

**Fix.** Add to §3's frozen list: the §4 seating rule (satisfaction test,
steps 1–3, sort key and direction, stored numbering), the default range N,
and the receive/change chain assignment. Ship seating test vectors next to
the locked-branch vectors (§5).

## Minor

### RC2-5: Minor. Index use beyond 999 is missed silently when the low indices are spent

**Section:** §7 Recovery ("top 10 % of the range" warning), `address`.

**Scenario.** The owner's coordinator, not `mr address`, hands out receive
addresses and change. A busy epoch that lives for a year or more (Δ ≥ 16,384
blocks) walks the change chain past index 999 while consolidating everything
below it. No UTXO is left in 900–999, so the top-10 % warning never fires,
and the default scan finds nothing on that member. The only owner-side
guard, `address` warning outside the range, never sees coordinator-issued
indices.

**Fix.** Have the "not proof of absence" text name `--range` alongside
`--exhaustive`. §7a's "track deadlines by hand" should also record each
funded member's highest used index.

### RC2-6: Minor. An heir's bag of plates with extras fails seating instead of being filtered by stub

**Section:** §4 rule "every key is used once … names the gap (extra
plate)".

**Scenario.** The heir holds plates for two sets, or an old account, and
passes them all to `export`. The rule fails with "extra plate". Every plate
already names the set it belongs to: its stub is the (0, 0) policy id. mr
could pre-select the plates whose stub matches and warn about the rest,
instead of sending the heir into `--try-seatings` combinatorics.

**Fix.** In `export`, first drop plates whose stubs do not match the card's
(0, 0) policy id and list them. Seat the rest.

### RC2-7: Minor. An heir who needs an md1 card for a relict member must take the receive path and its overrides

**Section:** §6 `member --for-spend` ("It refuses `--as md1`"); §7 tip
check.

**Scenario.** The heir's hardware signer registers from an md1 card (the
SeedHammer path). The relict member's deadline is past, so
`member --as md1` without `--for-spend` needs the tip check (or
`--accept-tip`), `--accept-deadline`, possibly `--beyond-horizon` and
`--open-slot`. Each prints a funding-oriented refusal at the heir. The funds
are not blocked, but the path is a gauntlet the spec never documents for
heirs.

**Fix.** Either allow `--for-spend --as md1` with a stderr "not for
receiving" banner (the card is only registered, never handed out), or
document the heir's exact override set in §7a.

## Nit

### RC2-8: Nit. `--try-seatings [K]` semantics at the edge

K counts "shared slots", but the spec does not say what happens when a
shared-origin group exceeds K: refuse and name the K needed, or truncate
silently. Say it refuses and names K, and state the seating count, e.g.
7 shared slots means 5,040 seatings, times the scan.

### RC2-9: Nit. Status banner is stale

The header still reads "DRAFT, fold 2 … Not yet re-reviewed". The spec has
since taken folds through seating r4 and the operator rulings up to
`5522c0d`.
