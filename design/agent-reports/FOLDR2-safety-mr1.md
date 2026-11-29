# FOLDR2-safety-mr1 — scoped safety re-review of the round-2 fold

- **Target:** `design/SPEC_refugium_mr1.md` at `bbc1bcf` (fold of FUNDS-, RECOVERY-, JOURNEY-mr1-r2).
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), not the fold's author.
- **Two questions only:** (1) does the fold close each listed C/I; (2) did it add a funds-safety or recovery defect.
- **Checked against source:**
  - `md-codec/src/validate.rs::validate_placeholder_usage` runs on every md1 decode (`decode.rs:118`) and refuses first occurrences out of ascending order. So every md1 that `upgrade` can read is already in first-appearance order, and the new out-of-order refusal cannot block an upgrade.
  - `mk-cli/src/cmd/mod.rs::decode_md1_card` mints the stub from `compute_wallet_descriptor_template_id` for a keyless card (no `pubkeys` TLV, `encode.rs:88`) and from `compute_wallet_policy_id` for a keyed one. That matches the fold's §2 wording.
  - `md-codec/src/identity.rs:76` hashes only the use-site path, the tree and the UseSitePathOverrides TLV. The template id therefore ignores origin paths and fingerprints: `--fingerprints` does not change the stub, and two sets with the same tree share one stub.
  - `md-cli/src/seat/disposition.rs` accepts a template-id stub as SHAPE-CONFIRMED (no warning) and a composed-WalletPolicyId stub as WALLET-CONFIRMED. So md accepts the stub the fold now mandates.
- **Arithmetic re-computed:** 180 d at 9 min = 28,800 blocks. 180 d at 10 min = 25,920 blocks, so the margin covers the silent (below 180 d) band of the tip check.

**Counts (new findings): 1C / 2I / 4M / 1N**

## Verdicts on prior Critical / Important

| ID | Verdict | Note |
|---|---|---|
| FS2-1 | closed | The fold refuses a tip below the anchor and prints the tip with its date. A staleness smaller than the anchor's age is still possible, but the printed date exposes it. |
| FS2-2 | closed | `member`/`address` seat by the rule and refuse a binding that differs or does not satisfy its slot. |
| FS2-3 | **partly** | The margin is 180 d, which is the tip check's *warn* threshold. The check still accepts tips up to 365 d off, with a warning. `export`'s "owner could only have funded beyond the horizon with `--beyond-horizon`" (§7 Recovery) is unchanged, and it is false in the case §6 now admits: a consistent future tip. See FR2S-6. |
| FS2-4 | closed | `--as descriptor` output now uses `active:false`. §7a step 5 retires the relict wallet, and step 2 derives the destination without `--for-spend`. |
| FS2-5 | closed | The fold excludes locks that the open slot lowered. |
| RC2-1 | closed | Same mechanism as FS2-2. |
| RC2-2 | **partly** | The heir now has a path, but "seat as if the card declared none" gives a wrong seating in one reachable case. See FR2S-2. |
| RC2-3 | closed | The D/P split is correct for every listed rule. P rules are `--small-delta`, out-of-order placeholders (which can never occur on a decoded card), seating, and one card per key set. All other rules are D, and each D rule makes a member undefined or malformed. The frozen list covers the D rules and the header-flag check. |
| RC2-4 | closed | The frozen list now includes the seating rule, sort key, stored numbering, N = 1000 and the chain convention. |
| J2-9-1 | closed | Verified against mk and md source (above). |
| J2-9-2 | **partly** | Refusing out-of-order placeholders makes typed and stored numbering agree, but the natural next step reproduces the Critical. See FR2S-1. It does not block upgrade (see the source check above). |
| J2-9-3 | closed | Same mechanism as FS2-2. |
| J2-5-1 | closed | `export` runs the check as a warning only. `member --for-spend` does not, which is acceptable because it computes no range. |
| J2-12-1 | closed | Part (a) is done. Parts (b) and (c) were not taken; see FR2S-7. |

## New findings

### FR2S-1 — Critical — the out-of-order refusal prints a renumbered template but not the renumbered bindings, so paste-and-rerun puts the heir key on the unconditional path

**Section:** §4 P rule "Placeholders out of first-appearance order"; §7 `create`.

**Scenario (J2-9-2 journey, next step):**
1. The owner types `wsh(or_i(and_v(v:pkh(@1/<0;1>/*),after(H)),pk(@0/<0;1>/*)))` with `--keys @0=<owner> @1=<heir>`.
2. `create` refuses and prints the template renumbered: `…pkh(@0…)…pk(@1…)`.
3. The owner does what the message invites: pastes the new template and reruns the same command line. `@0=<owner>` now lands in the `pkh` branch behind `after(H)`, and `@1=<heir>` lands in the bare `pk`.

No check catches it:
- The rule check reproduces the binding whenever the card's origins come from the bound records, or when the inverted binding happens to be canonical.
- The only role table (`@i` → fingerprint/pubkey prefix) is printed for keyless `upgrade`, not for `create`, and it shows no paths or locks.

The outcome is the one J2-9-2 rated Critical: the heir key alone spends from the first deposit.

**Fix:**
- The refusal prints the typed→stored mapping and the rewritten `--keys @i=…` list ("your @1 is now @0").
- `create` always prints the role table the journey proposed: `@i` → key fingerprint/prefix → each path it signs in, with that path's lock ("spends alone now", "spends after <date>").
- Alternatively, `create` accepts typed order and translates the bindings itself, printing the same table.

### FR2S-2 — Important — recovery verbs that ignore fingerprints fall back to canonical order, but `create --fingerprints` admits non-canonical shared-origin bindings

**Section:** §4 seating rule (step 1, and "seat as if the card declared none"); §7 `create --fingerprints`.

**Scenario:**
1. The owner creates a shared-origin set (all keys at `m/48'/0'/0'/2'`) with `--fingerprints`.
2. Rule step (1) seats every fingerprinted slot, so the rule reproduces any binding, including a non-canonical one, and `create` issues the card.
3. The plates are later minted or re-minted privacy-preserving (the RC2-2 case).
4. The heir's `export` hits the fold's new clause: a loud warning, then seating "as if the card declared none", which is step (3) canonical order.

Canonical order differs from the funded seating, and the rule *succeeds*. The default scan derives scripts that never held funds and reports nothing. Only `--try-seatings` would find the funds, and only for K ≤ 4 shared slots by default. The warning does not name it.

Before the fold, the same case failed loudly (every declared slot unsatisfied), which pointed toward `--try-seatings`.

**Fix (either):**
- (a) `create` and `upgrade` require canonical order within each shared-origin group even when fingerprints are declared. Fingerprints then only confirm the seating, and ignoring them is safe.
- (b) When a recovery verb ignores declared fingerprints on a card with any shared-origin group, it treats the rule as failed and runs, or names, `--try-seatings`.

Option (a) is simpler and keeps the heir's default scan complete.

### FR2S-3 — Important — the new tip-below-anchor refusal has no stated override, and `mr` has no network mode, so the §7a signet rehearsal cannot run

**Section:** §7 tip-check paragraph; §7a "Rehearse before mainnet".

**What the spec says:**
- §7a makes a signet receive → migrate → spend rehearsal, at a member other than (0, 0), a precondition of the first mainnet deposit.
- The fold adds an unconditional refusal of any tip below the (mainnet) anchor in `create`, `upgrade`, `current`, `address` and `member`. A signet tip, around 10⁵ blocks, is always below it.
- `--accept-tip` is named only for the tolerance refusal.
- No verb takes a network, so address encoding and the anchor are both mainnet-only.

**Outcome:** a literal implementation cannot run the mandated rehearsal. The user skips it or rehearses on mainnet. The cause is partly older than this fold (no network mode), but the fold turned an overridable refusal into a hard block.

**Fix:** add `--network` with a per-network anchor, or no anchor off mainnet, and state which override, if any, covers the below-anchor refusal on mainnet.

### FR2S-4 — Minor — an heir can no longer get `--as md1` for a try-seatings seating or for fingerprint-less plates

**Section:** §4 owner side; §6 `--for-spend` refuses `--as md1`.

RC2-7 said the heir reaches `--as md1` only through `member` without `--for-spend`. The fold made that verb refuse any binding that differs from the rule, or whose plate lacks a declared fingerprint. So an heir whose funds were found by `--try-seatings`, or who holds privacy-preserving plates for a fingerprinted card, has no route to an md1 card for signer registration. `--as policy` remains.

**Fix:** allow `--for-spend --as md1` with a "not for receiving" banner, or accept the try-seatings label as an override in `member --as md1`.

### FR2S-5 — Minor — `mr` accepts only the form-aware stub, while md also accepts the composed WalletPolicyId; §3 still calls the WalletPolicyId "the (0, 0) policy id"

**Section:** §2, §3 Identity, §7 `verify`/`decode`.

**Stub acceptance:** plates minted from a keyed md1 of the same wallet (a toolkit bundle, or the `--witness-md1` card) carry the WalletPolicyId stub. md shows them as WALLET-CONFIRMED, but `mr` refuses them at (0, 0) unless given `--accept-stub-mismatch`. That flag is exactly the habituation J2-9-1 set out to remove.

**Display:** §3 and `verify` print "(0, 0) policy id" (the WalletPolicyId) beside a stub that, for a keyless card, is the template id. A user comparing the two will see a mismatch.

**Template-id scope:** the template id ignores origins, so "set aside by stub" (§2) does not separate plates of two sets with the same tree. The failure is loud (extra plate), not silent.

**Fix:**
- At (0, 0), accept either the template id or the WalletPolicyId composed from the seated keys, as md does.
- Print the stub explicitly labelled as such.
- Say that the stub distinguishes templates, not sets.

### FR2S-6 — Minor — FS2-3 residue: the horizon margin covers only the silent band, and `export`'s absence note is still false

**Section:** §6 horizon margin; §7 Recovery "not proof of absence".

A tip 180–365 days ahead passes the check with a warning, and a consistent future tip passes with nothing. Either lets the owner fund beyond the heir's default e_hi. §6 admits this, but `export` still tells the heir the owner "could only have funded beyond the horizon with `--beyond-horizon`".

**Fix:** reword the note to name owner tip error, `--try-seatings` and `--range` as causes. Optionally, refuse (with `--accept-tip`) rather than only warn beyond 180 days in the funding verbs.

### FR2S-7 — Minor — `--for-spend` residue: `--as policy` output is receivable, and the `importdescriptors` fields are unspecified

**Section:** §6 `--for-spend`; §7a.

- **Receivable output:** a mistyped *future* epoch with `--for-spend --as policy` still yields a registrable wallet with no deadline or horizon check. J2-12-1 (b), keeping the horizon refusal under `--for-spend`, and (c), the "SOURCE of a spend only" text, were not taken. The mistake is documented against in §7a step 2, so this is Minor.
- **Missing fields:** the `active:false` JSON's `timestamp` and `range` are not specified. `"now"` would show a relict's funds as absent, and a default range would miss indices at or above N. `export` specifies `"timestamp": 0`.

**Fix:** specify `"timestamp": 0` and the range, and keep the horizon refusal under `--for-spend`.

### FR2S-8 — Nit — the frozen D rules include two items still marked open or default

**Section:** §3 Versioning; §4 (the `older()`-only template, Liana-unspendable, Q9).

The D rules are frozen per version with "a decoder never refuses a card any release of the same version could issue". Admitting `older()`-only templates, or defining Liana internal keys, therefore needs a new version. Say so, or settle both before the version freezes.
