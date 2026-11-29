# JOURNEY-mr1-r1 — stress-test step 2 (journey walk)

- **Target:** `design/SPEC_refugium_mr1.md` at `800ebbf` (unchanged at repo HEAD `787f024`).
- **Date:** 2026-09-26.
- **Method:** the 8 journeys of `STRESS_TEST_PLAN_refugium_mr1.md` step 2. At each step: what the user holds exactly / what the spec does / what else they might reasonably do. Each divergence is classified as refusal / warning / default / not our concern / docs only. A spec change is proposed only where the wrong outcome is worse than telling the user nothing.
- **Who stood in:** an agent (Claude Opus) standing in for the operator. **It is not the operator.** Divergences whose answer depends on operator intent are listed at the end rather than guessed.
- **Grounding:** installed `md`/`mk` CLIs, run in a scratch dir that was deleted afterwards. The observed behaviour quoted below is reproducible with the commands shown:
  - `mk encode` refuses without a stub: "at least one of --policy-id-stub or --from-md1 is required".
  - `md descriptor <md1 at <2;3>, after(1026280)> --from-mk1 <cards bound to the <0;1> card>` prints, for each card: "stub matches neither this policy's shape id nor the composed wallet id … verify address 0 before trusting".
  - `md descriptor` on a keyless card with no fingerprints, where both slots declare `m/48'/0'/0'/2'`, refuses with "seating refused: … 2 complete candidate assignments … seating it would be a guess".
  - `md descriptor`'s coordinator table for an `after()` wsh policy: "Liana 8.0-15.0: refuses (an absolute lock)", "Bitcoin Core 24.2-28.4: refuses (the <0;1> multipath spelling …)", "Bitcoin Core 29.4-31.1: unproven".
  - `md` normalises `/**` to `/<0;1>/*`, and accepts height and time `after()` in different `or_i` branches.
- **Settled, cited only:** FACTCHECK D1–D4.

**Counts: 2C / 9I / 9M / 1N**

---

## Journey 1 — create a first set from scratch

1. **Hand:** a template written by the user with `/<0;1>/*`. Signer xpubs, or mk1 cards not yet minted. No current block height inside the offline tool. **Does:** `mr create <template> --delta-blocks N` checks admission (§4) and emits `mr1`. **Else:** the user writes `/**`, which md normalises to `<0;1>`, so this is fine. The user writes an `after(H)` copied from an example, or an H they believe is "a year out" that is actually already near or past (see J1-1).
2. **Hand:** the `mr1` string and the xpubs. **Does:** nothing more. §7 has no step that mints the mk1 plates. **Else:** the user runs `mk encode --from-md1 <mr1>`. mk refuses anything that is not md1, and it *requires* a stub. The user improvises: `mr member … 0 0 --as md1`, then binds to that (see J1-2).
3. **Hand:** a card and keys, wanting a first receive address. **Does:** §7 has no address verb. The natural reading is `mr member <mr1> 0 0 --as descriptor` into a coordinator, because member (0,0) is "the ordinary md1 wallet" (§5). **Else:** they run `mr current` first (nothing tells them to), or they pick (0,0) whose deadline is near or past (J1-1). They load the member into Liana, which refuses `after()`, or into Core 24–28, which refuses `<0;1>`, per md's own table (J3-3).

**J1-1 — Important — warning.** *Moment:* J1 step 3; the same moment recurs in J2 at `mr upgrade`, where funds already sit at (0,0). No verb that yields a receivable member knows the chain height. The spec's own framing ("an ordinary md1 wallet is exactly member (0,0)") makes (0,0) the default first address. If the epoch-0 `after(H)` is already past or inside the intended lead, the first deposit is spendable by a single heir key now or soon, and nothing said so. *Spec:* §5 (Branch), §7 (`create`, `upgrade`, `member`). *Proposal:* `create`, `upgrade` and `member` accept `--height`, and warn when the member's earliest absolute deadline is past or less than the lead away. `create` and `upgrade` output tells the user to choose the first receiving epoch with `mr current`, not to default to (0,0).

**J1-2 — Important — default.** *Moment:* J1 step 2, again in J5 step 2. The spec never says what mk1 plates bind to for a set. `mk encode` requires a stub and will not take an `mr1`. The only workable binding is the (0,0) policy id, and that is also what an upgraded md1's plates already carry. But every other member has a different policy id (literal `after()` values), so md's stub check warns on **every** member except (0,0). That warning ("verify address 0 before trusting") names a reference the heir does not have. It also makes a genuinely foreign mk1 card look exactly like a correct one: the check can no longer fail meaningfully. *Spec:* §2, §3 Identity, §7 ("keys from mk1 cards as md does"). *Proposal:* specify that mk1 stubs for a set bind to the epoch-0 slot-0 policy id, which keeps upgrade compatible. `mr` seats keys against member (0,0) and checks the stub there, then derives the member, so it never runs md's per-member stub check on members ≠ (0,0).

**J1-3 — Minor — docs only.** *Moment:* J1 step 1, once the suggested default template (§9 Q3) exists. A keyless, fingerprintless card made from the default template and default Δ is byte-identical across users, so its set id is too. *Spec:* §3 Identity. *Proposal:* say the set id identifies a template and deltas, not a user's set, and do not present it as unique.

**J1-4 — Nit.** §7 shows `--delta-blocks N` as mandatory, but §3 makes it present iff a height `after()` exists. A time-only template cannot satisfy the signature as written.

---

## Journey 2 — upgrade an existing md1 wallet

1. **Hand:** the old md1 plate (possibly chunked, often keyless), mk1 plates bound to its policy id, and live funds at `<0;1>`. **Does:** `mr upgrade <md1> --delta-…` issues `mr1` and proves member (0,0) has the same policy id. **Else:** the wallet is older()-only (open Q2), or Liana-shape (D3; Liana also refuses `after()`, so a Liana wallet is older()-only anyway). The epoch-0 deadline is already near or past, which is exactly J1-1: upgrade has no height either.
2. **Hand:** the new `mr1` string, not yet engraved. **Does:** §6 tells the user to retire the old plate "once the new card is verified". **Else:** they wonder how to verify. §7 has no `verify`, and the Go engrave/verify port comes later (J2-1). They retire the one plate in the safe but forget the copy given to an heir or executor. That is J6-1.

**J2-1 — Minor — docs only.** *Moment:* J2 step 2. "Once the new card is verified" names no procedure, so the user may destroy the md1 plate on the strength of an unverified engraving. *Spec:* §6, §7. *Proposal:* define verification: re-read the engraved `mr1` with `mr decode` and check that it reproduces the set id and the epoch-0 policy id equal to the md1's. Retire only after that check, and add `mr verify` or name the command.

(D3's consequence here, that an upgrade proof of (0,0) passes on a Liana-shape card while later members are undefined, is already covered by FACTCHECK D3 and the admission gap it names.)

---

## Journey 3 — pick an epoch with `mr current`; migrate from a relict before its deadline

1. **Hand:** the card, keys, a block height read from somewhere, and a lead L they choose. **Does:** `mr current --height H --lead L` returns the nearest epoch whose earliest absolute deadline is at least L away. **Else:** the set is time-based, or mixes a height `after()` with a time `after()` in different branches, which md accepts. There is no `--time` input and no rule for comparing a height deadline with a time deadline. L's units are unstated (J3-1).
2. **Hand:** a relict member loaded in a coordinator, and the new epoch's member. **Does:** sweeps are deferred to the app. **Else:** the user spends from the relict with an ordinary coordinator. Change goes to the relict's own `c+1` chain, so part of the funds stays behind the old deadline (J3-2). The only measured `after()` coordinator refuses the policy, and Core 29+ is unproven (J3-3).
3. **Hand:** funds spread across relicts, no app. **Does:** nothing tracks deadlines. **Else:** the user forgets a relict (J3-4).

**J3-1 — Important — refusal.** *Moment:* J3 step 1. `mr current` cannot answer for a time-based set, or for a set with both kinds of `after()`. An offline tool that falls back to the machine's clock would silently pick a wrong epoch. *Spec:* §7 `current`. *Proposal:* take `--time` (MTP, as a unix time) when the template has a time `after()`, and require both inputs when it has both kinds. Define "earliest deadline" per kind, or as the earliest of the two. State L's units, blocks or a duration.

**J3-2 — Important — docs only (warning if the tool ever builds spends).** *Moment:* J3 step 2. Each member descriptor's change chain is its own `c+1`. A migration done with coin control, or any payment from a relict, leaves change in the relict with the old deadline. The user believes they migrated, and heir keys can later claim the remainder. *Spec:* §1 scope and §10 (sweeps deferred), silent here. *Proposal:* state that, until the app exists, a migration must spend every UTXO of the relict member with no change output (send-max to the new epoch), and that any relict spend must direct change to the current epoch explicitly.

**J3-3 — Important — docs only (severity depends on Operator Q-A).** *Moment:* J1 step 3 and J3 step 2. The spec documents a recovery path (Core `scantxoutset`) but no spending or migration path. md's own table says Liana refuses `after()` policies, Core 24–28 refuses the multipath spelling, and Core 29+ is unproven. Signer acceptance of `<M;N>` beyond `<0;1>` is open (§9 Q4/Q5). A user can deposit into members that no tool they own can spend before the deadline. *Spec:* §1, §7, §9. *Proposal:* state which coordinator and signer path spends a member in this cycle, or state that mainnet deposits wait for it. Require the IDEA's signet rehearsal of receive → migrate on the user's actual coordinator and signers before the first mainnet deposit.

**J3-4 — Minor — docs only.** *Moment:* J3 step 3. Relict tracking is deferred to the app, yet the tool ships first. *Spec:* §1. *Proposal:* `mr member` and `mr decode` print each absolute deadline as a height plus an approximate date, and the spec says deadlines must be tracked by hand until the app exists.

---

## Journey 4 — travel: presign a move to a short slot; come back; funds received after signing

1. **Hand:** coins in (e, 0), primary signers, and a chosen short slot. **Does:** the move is app-level (§10). The format supplies slots 0–14. **Else:** the signer shows the destination as an external address. The user wants to check it is really (e, s, i) of their own set, but no `mr` verb derives an address (J4-1).
2. **Hand:** a signed transaction left with a trusted person. **Does:** it covers only the coins it spends, and "funds received after signing" are not covered. That is stated in §10, so it is not a finding. **Else:** the trip crosses the epoch-e deadline, which opens the heir `after()` regardless of slot. The traveller comes back and assumes the transaction has lapsed (J4-2).

**J4-1 — Minor — docs only.** *Moment:* J4 step 1. There is no read-only way to confirm that the presigned destination belongs to (e, s). Malware that substitutes the destination turns the "harmless" move into theft. *Spec:* §7. *Proposal:* provide read-only address derivation for any (e, s, i) for verification, which is the same verb J8-1 needs, and say to verify the destination with it before signing.

**J4-2 — Minor — docs only.** *Moment:* J4 step 2. The presigned move stays broadcastable until its inputs are spent, and it does not protect coins past the epoch deadline. *Spec:* §10. *Proposal:* one sentence each: migrate to a fresh epoch before leaving, and on return treat the transaction as live until its coins are moved.

---

## Journey 5 — heir with only the plates (mk1 + mr1), no notes, stock Bitcoin Core

1. **Hand:** steel plates reading `mk1…` and `mr1…`, and Bitcoin Core. **Does:** Core reads neither format. Recovery needs the `mr` tool to export descriptors (§7). **Else:** the heir cannot find a tool. That is constellation-wide and not our concern here, but see Operator Q-F on the IDEA's pre-exported file.
2. **Hand:** the `mr` tool and the plates. **Does:** seats the mk1 cards "as md does". **Else:** the card is keyless with no per-slot fingerprints and every slot declares the same origin, the common bip48 case. md refuses the seating as a guess. The heir has no notes to supply `--seat`, and a wrong guess scans addresses that never held funds (J5-2). If the cards are bound to (0,0), every other member warns, as in J1-2.
3. **Hand:** a seated set. **Does:** `mr export --epochs a..b`, then `scantxoutset`, then continue until 5 consecutive epochs are empty. **Else:** the heir does exactly that and finds nothing, because the funded epoch lies beyond a run of empty ones (J5-1). The heir pastes multipath descriptors into Core 24–28, which refuses them (J5-3).
4. **Hand:** UTXOs found. **Does:** nothing says which member each UTXO is in, or when the heir's path opens. **Else:** the heir tries to spend too early, or gives up (J5-4).

**J5-1 — Critical — default.** *Moment:* J5 step 3, caused at J1 step 3 and J3 step 2. §7's stopping rule ("5 consecutive epochs … empty in every slot") is evaluated with `scantxoutset`, which sees only **unspent** outputs. Epoch numbers advance with the chain, not with use, and relicts are emptied by design. Worked example, with the IDEA's Δ = 26,280 (about 6 months), epoch-0 `after(H0)` at tip + 52,560, and lead L = 2 years (105,120 blocks):
- At creation, `mr current` gives e = 2.
- After 18 months of diligent migration it gives e = (78,840 + 105,120 − 52,560) / 26,280 = 5. Epochs 0–4 are then empty in the UTXO set, so the scan stops before epoch 5.

**The documented heir recovery finds nothing.** With L = 3.5 years (e = 5 at creation), the very first deposit is already invisible. The IDEA's "precompute epochs 0 through about 100" did not have this defect. *Spec:* §7 Recovery. *Proposal:* replace the occupancy gap rule with a height-anchored range. Scan every epoch from 0 through the first epoch whose earliest deadline exceeds (tip + L_max) plus a margin, where L_max is a cap that `mr current` enforces on `--lead`. L_max could be engraved in the header or fixed by the spec (Operator Q-C). Keep a gap rule only for history-aware backends, if at all.

**J5-2 — Important — refusal.** *Moment:* J5 step 2. A keyless template whose slots share an origin and carry no fingerprints cannot be seated by a heir with no notes. md itself refuses it as a guess. For a multi-role timelocked template, every wrong permutation derives different scripts, so a guess "finds nothing" rather than failing loudly. md only warns at encode time, and the spec does not say whether `mr create` does even that. *Spec:* §4 Admission, §7 `create`. *Proposal:* `mr create`/`upgrade` refuse templates whose slots cannot be told apart, and require per-slot fingerprints or role-distinct origins (the IDEA's `m/87'/0'/i'`), or at minimum carry md's warning as a hard stop behind an explicit flag.

**J5-3 — Minor — default.** *Moment:* J5 step 3. The `mr export` signature shows no key input, and the output form (multipath or split per chain, checksummed, `scantxoutset` scanobjects with a range) is unstated. md's table says Core 24–28 rejects the multipath spelling. *Spec:* §7 `export`. *Proposal:* export takes mk1 cards like `member` does, and by default emits split-chain, checksummed descriptors as ready-to-paste `scantxoutset` scanobjects with an explicit range.

**J5-4 — Minor — docs only.** *Moment:* J5 step 4. The heir cannot tell which (e, s) a found UTXO belongs to, or when their own path unlocks. *Spec:* §7. *Proposal:* have export label each descriptor with (e, s) and its per-path unlock heights or dates, so a `scantxoutset` hit maps straight to "spendable by you from X".

---

## Journey 6 — heir holding only the old md1 plate

1. **Hand:** an md1 plate, mk1 plates, and md or any md1 tool. **Does:** decodes an ordinary single wallet, member (0,0), and recovers it. **Else:** believes that is everything. Nothing on the plate or in md's output suggests later epochs exist.

**J6-1 — Important — warning and docs.** *Moment:* J6 step 1, caused at J2 step 2. §3 chose a new prefix precisely to prevent a silent single-epoch miss, and §6's "retire the old md1 plate" reintroduces that miss for every copy the owner cannot reach: one given to an heir, an executor, or a second safe. Funds in epochs ≥ 1 go unfound, and after the owner's death that is a loss. *Spec:* §6, §3 (rationale). *Proposal:* `upgrade` output names every copy (heirs, executors, other locations), not just "the plate", and tells the owner to replace them with the mr1 **before** the first deposit to any member other than (0,0). Consider having md print a generic "an `after()` wallet at `<0;1>` may be epoch 0 of a Refugium set; look for an `mr1` card" note (Operator Q-E).

---

## Journey 7 — a second card on the same keys (should be refused)

1. **Hand:** a new template and the same signer accounts (account 0, the default everywhere). The first `mr1` plate is in a vault. **Does:** refuses only "when given a sibling card". **Else:** the user never passes `--sibling`, because it is optional and they are making a new wallet. No refusal happens (J7-1).
2. **Hand:** they do pass the sibling `mr1`. **Does:** refuses if the cards "share any xpub". **Else:** both cards are keyless. An `mr1` carries origins and, optionally, fingerprints, not xpubs, so shared xpubs are undecidable. Comparing origins alone flags every pair of bip48 account-0 cards, even from different seeds. A plain md1 wallet on the same keys collides the same way, but `--sibling` takes only `mr1` (J7-2).

**J7-1 — Minor — warning.** *Moment:* J7 step 1. An offline tool cannot know about a card it is not given, so the journey's "should be refused" is met only when the user volunteers the sibling. *Spec:* §4, §7 `create`. *Proposal:* `create` prints that any existing mr1 or md1 card on these keys must be passed with `--sibling`, or states the assumption that none exist. Severity may change with Operator Q-B.

**J7-2 — Important — refusal.** *Moment:* J7 step 2. As specified, the refusal cannot be implemented correctly from keyless cards. It either refuses legitimate distinct-seed sets or passes colliding ones: a refusal that does not refuse. *Spec:* §4 last bullet, §7. *Proposal:* define the comparison as (fingerprint, origin path) when both cards declare fingerprints. Otherwise require the sibling's mk1 cards, or refuse with "cannot tell". Accept md1 cards as siblings too.

---

## Journey 8 — slot 15 / 16–31 address requested by mistake

1. **Hand:** the card and keys, wanting "epoch 17". **Does:** `mr member <mr1> <e> <s>` takes two positional integers. `mr member card 0 17` returns member (0, 17), which is branch 1 open. **Else:** see J8-2.
2. **Hand:** that member's descriptor or md1 card. **Does:** §6 requires "an explicit flag, with the reason printed" to hand out an address in slots 15–31, but no §7 verb hands out addresses. `member` (all three forms) and `export` emit these members with no flag, and `md address` or any coordinator then derives addresses freely. **Else:** the user loads it and receives. The heir `after()` branch is now `after(1)`, so a single heir key spends one block later (J8-1).
3. **Hand:** `mr export` output imported with `importdescriptors`. **Does:** the output format is unspecified. **Else:** the user marks descriptors `active` to receive. Core keeps the last one imported per type active, which can be slot 31 of the last epoch (J8-3).

**J8-1 — Critical — refusal.** *Moment:* J8 step 2. §6's guardrail has no enforcement point. Every §7 output form yields a receivable descriptor for slots 15–31 without the flag, so the guarantee is unmet and the outcome is early single-key heir access. *Spec:* §6 bullet 1, §7. *Proposal:* give the guardrail a home. Either `mr member` refuses slots ≥ 15 in every output form unless the explicit flag is given, or a read-only `mr address` verb (also needed by J4-1) carries the flag. `export` stays unflagged, because it is the heir's scan path, and J8-3 covers its hazard.

**J8-2 — Important — refusal / default.** *Moment:* J8 step 1. With `<e> <s>` both positional integers, a swap silently produces a valid, very different member. Slot 14 means 3-block locks and slots ≥ 15 mean opened branches; epoch 14 would be benign. *Spec:* §7 `member`. *Proposal:* use named `--epoch` / `--slot` (or `e:s`). Every `member` output states the slot's meaning and lists each lock's effective value, marking opened ones.

**J8-3 — Minor — default.** *Moment:* J8 step 3. *Spec:* §7 `export`. *Proposal:* when export emits importdescriptors JSON, it sets `"active": false` on every descriptor and labels slots ≥ 15 as not-for-receiving. It never marks a slot ≥ 15 active.

---

## Questions only the operator can answer

- **Q-A.** Is this cycle's offline tool meant for **mainnet deposits before the wallet app exists**? If yes, J3-2 and J3-3 stand at Important and J3-4 should rise. If signet-only until the app ships, the spec should say so and those three drop to docs.
- **Q-B.** What harm does "one `mr1` per key set" prevent? Two sets on the same xpubs walk the same branches, but with different scripts, so the addresses differ. The harm visible here is key reuse across scripts (privacy on spend). Is that the intent, or is there a recovery or signing hazard? The answer sets J7-1 and J7-2 severity. It also decides whether an existing plain md1 wallet on the same keys must be refused, which would conflict with `upgrade` reusing (0,0).
- **Q-C.** For J5-1: a **height-anchored scan range** needs a maximum lead. Should L_max be engraved in the header (a new field), fixed by the spec, or capped by `mr current`? And what value?
- **Q-D.** For J5-2: should `mr create` **refuse** indistinguishable slots, or keep md's warning? Should the spec adopt the IDEA's role-distinct origins (`m/87'/0'/i'`), which the spec dropped without comment, as the recommended way to satisfy it?
- **Q-E.** For J6-1: given that `upgrade` knowingly recreates the silent-miss for any unreachable md1 copy, is upgrade still wanted, or only when the owner confirms no copies were distributed? Should md carry a hint pointing at possible `mr1` cards?
- **Q-F.** Should the heir kit also include the IDEA's **pre-exported descriptor file** (epochs 0…N) as a fallback that needs no `mr` tool? The spec replaced it with the tool without saying why.
- **Q-G.** Which mk1 binding is canonical for a set: the epoch-0 slot-0 policy id (upgrade-compatible, as J1-2 proposes) or the set id? The set id would need `mk` to learn about `mr1`.
- **Q-H.** Time-based sets end in 2038 (D2). Should `create` refuse, or only warn, when a time set's last valid epoch is less than some horizon away, given the product is "deep storage for years"?
