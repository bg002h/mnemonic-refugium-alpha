# JOURNEY-mr1-r2 — stress-test step 2, second journey walk

- **Target:** `design/SPEC_refugium_mr1.md` at `5522c0d`.
- **Date:** 2026-09-26.
- **Method:** the 8 journeys of `STRESS_TEST_PLAN_refugium_mr1.md` step 2 walked again against the current spec, plus journeys 9–12 from the brief. At each step: what the user holds exactly / what the spec does / what else they might reasonably do. Each divergence is classified as refusal / warning / default / not our concern / docs only. A change is proposed only where the wrong outcome is worse than telling the user nothing. r1 findings (`JOURNEY-mr1-r1.md`) are not repeated unless the fix does not work.
- **Who stood in:** an agent (Claude Opus), not the operator. Rulings in 0af1987, 654d765, 08d7cc0, f116d77, 980df2c and 5522c0d are treated as fixed.
- **Grounding (measured, reproducible):** installed `md`/`mk`. Keys were derived with a throwaway pure-Python BIP32 script: seeds `sha256("alice"|"bob"|"carol")`, paths `m/48'/0'/i'/2'`. They were used for role-distinct accounts (i = 0, 1, 2; fingerprints e2eaf4f1, 7a91fb2b, f335a93a) and for a shared account (i = 0 for all three). The scratch directory was deleted afterwards. Observed:
  - **O1.** `md inspect` of the keyless role-distinct 3-key card `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(4320)),and_v(v:pkh(@2),after(952560)))))` prints `wallet-descriptor-template-id: ddbe217f…` and `wallet-policy-id: cfb2fd27…` (with `wallet-policy-id-fingerprint: 0xcfb2fd27`). These are two different ids.
  - **O2.** `mk encode --keys … --from-md1 <that keyless md1>` mints stub `ddbe217f`, i.e. the **template** id. mk-cli `derive_stub_from_md1_card` is form-aware: a keyless md1 gets the template-id stub, and a keyed wallet-policy md1 gets the WalletPolicyId stub.
  - **O3.** `md descriptor <md1> --from-mk1-file <plates>`. Plates stubbed `ddbe217f` produce no warning ("composed wallet id 366f3382 · policy shape id ddbe217f"). Plates stubbed `cfb2fd27` (the WalletPolicyId) produce, for every card, "stub matches neither this policy's shape id nor the composed wallet id … verify address 0 before trusting".
  - **O4.** `mk encode --policy-id-stub 0xcfb2fd27` is refused ("invalid hex"). The full 16-byte id is refused too ("expected 4 bytes").
  - **O5.** For the same key, `md descriptor` renders the xpub with parent fingerprint `00000000` (`xpub6DXuQW1Q2JpZ…`), while the original record and `mk decode` show the real parent fingerprint (`xpub6EZeCcWX…`). The same key has two different xpub strings.
  - **O6.** `md encode "wsh(or_d(pk(@1/<0;1>/*),and_v(v:pkh(@0/<0;1>/*),after(952560))))" --path bip48` silently renumbers the placeholders to first-occurrence order. `md decode` returns `pk(@0…)…pkh(@1…)`, and no note is printed. With `md descriptor --template "wsh(or_i(and_v(v:pkh(@1…),after(952560)),pk(@0…)))" --key @0=K0 --key @1=K1`, md binds **in the numbering the user typed**: K0 (e2eaf4f1) lands at the `pk` position where the typed `@0` stood.
  - **O7.** `md encode` of the shared-account keyless template warns "slots cannot be told apart — @0, @1, @2 all declare m/48'/0'/0'/2' … Pass one --fingerprint @N=HEX per slot … changes no path, no key and no policy".
  - **O8.** mk1 cards for these keys come out chunked: 3 chunks with an origin fingerprint, each string about 110 characters. A 3-key set therefore means 9 mk1 strings on every owner command line.

**Counts: 1C / 4I / 13M / 4N**

---

## Journey 1 — create a first set from scratch (re-walk)

1. **Hand:** a template, xpub records, the tip (height, MTP). **Does:** `create` now requires `--height/--time`, explicit `@i=` bindings and the sibling question, and checks the first receivable epoch's deadlines. The r1 fixes for J1-1, J1-2 (binding, see J2-9-1 for the id itself) and J1-4 work. **Else:** the template is typed with placeholders out of first-occurrence order. See J2-9-2, which applies to every create.
2. **Hand:** `create` output. **Does:** prints the set id, the (0, 0) id for minting, and "the first receivable epoch" computed at the default `--lead` of 30 days. **Else:** the user takes that printed epoch as their receiving epoch rather than running `mr current --lead 2y` (J2-1-1).

**J2-1-1 — Nit — docs.** "First receivable epoch" at a 30-day lead is the *earliest allowed* epoch, not a recommended one. Its deadline may be 31 days out. *Proposal:* label it "earliest epoch the tool will hand out (≥ 30 days)" and repeat "choose your receiving epoch with `mr current --lead <your lead>`" beside it.

---

## Journey 2 — upgrade an existing md1 wallet (re-walk)

The r1 fixes work (J2-1 via `mr verify`; J6-1 via the copy list). The upgrade-specific problems found this round are under J10, the harder instance.

---

## Journey 3 — `mr current`; migrate from a relict (re-walk)

1. **Hand:** card, plates, tip, a lead. **Does:** `current --height --time --lead 2y`. Units are now defined (J3-1 fixed). **Else:** the user carries `--lead 2y` over to `member`/`address`, where `--lead` means the refusal floor (default 30 days) rather than a target (J2-3-1).
2. **Hand:** a relict to empty. **Does:** §7a says to empty the whole epoch, send change to the current epoch, and rehearse on signet (J3-2 and J3-3 docs fixed). **Else:** the user derives the *destination* member with `--for-spend` too, because "migration is a spend" (J2-12-1).

**J2-3-1 — Nit — docs.** One flag name, two meanings: `current --lead` is the target lead (required), while `create/member/address --lead` is the refusal floor (default 30 d). This is harmless, because a larger floor only refuses more, but the confusion is real. *Proposal:* rename the floor to `--min-lead`, or say so in the help text.

---

## Journey 4 — travel presign (re-walk)

`mr address` now exists, §10 says to verify the destination with it, open destinations need `--open-slot`, and §7a covers lapse and the deadline. J4-1 and J4-2 are fixed. No new findings.

---

## Journey 5 — heir with plates only, stock Core (re-walk)

1. **Hand:** mr1 and mk1 plates, `mr`, Core. **Does:** `export --keys … --height H --time T` seats the keys by the §4 rule, computes e_hi from the tip, and prints split-chain `scantxoutset` batches labelled with (e, s) and unlock dates. J5-1, J5-2 (for rule-conformant cards), J5-3 and J5-4 are fixed.
2. **Hand:** a height read off `getblockchaininfo` and typed by hand. **Does:** `export` never runs the tip check (§7: "so recovery is never blocked by it"). **Else:** the heir drops a digit (90000 for 900000). e_hi shrinks, the scan misses the funded epochs, and nothing looks wrong. The per-epoch dates are computed relative to the typed tip, so they still look like plausible future dates. "Not proof of absence" is printed on every run, so it carries no signal (J2-5-1).

**J2-5-1 — Important — warning.** *Moment:* J5 step 2. The tip check was built to catch the transposed or dropped digit, and it is switched off for the least practised user at the one step where an understated tip silently shrinks the scan. Refusing would block recovery. A warning blocks nothing. *Spec:* §7 tip-check paragraph, `export`. *Proposal:* `export` (and `member --for-spend`) run the same anchor comparison as a **warning only**: "your tip looks like <date>; if that is not about today, your scan range is wrong, rerun with the right height". The warning should say explicitly that an understated tip scans fewer epochs.

---

## Journey 6 — heir holding only the old md1

Unchanged by ruling (copy list in `upgrade`; the md-side hint is an md follow-up). No new findings.

---

## Journey 7 — second card on the same keys (re-walk)

1. **Hand:** a new template and existing wallets on the same accounts. **Does:** `create` requires `--sibling …` or `--no-existing-sets` (J7-1 fixed). **Else:** the old wallet is an *ordinary* md1 multisig, and the user reads `--no-existing-sets` as "no Refugium sets" (J2-7-2).
2. **Hand:** the sibling md1 and its keys. **Does:** "compared by xpub when the sibling's keys are given". **Else:** one side arrives as records and the other as mk1 cards. By O5 the same key has two xpub strings depending on the tool, so a string comparison says "no collision" (J2-7-1).

**J2-7-1 — Minor — default.** *Spec:* §7 `create` sibling comparison. A string or serialised-xpub comparison misses a real collision (O5): a refusal that does not refuse, reachable only on one implementation reading. *Proposal:* say "compared by (chain code, 33-byte public key)", as the seating rule already does for pubkeys.

**J2-7-2 — Minor — docs.** `--no-existing-sets` reads as "no Refugium sets", while §7 means any mr1 **or md1** card on these accounts. *Proposal:* rename it (`--no-other-wallets-on-these-keys`) or have the attestation's help text name md1 wallets.

---

## Journey 8 — slot 15 / 16–31 by mistake (re-walk)

Named `--epoch/--slot`, the `--open-slot` refusal in `member` and `address`, the export not-for-receiving marks and `"active": false` cover J8-1, J8-2 and J8-3. No new findings.

---

## Journey 9 — 3-key set, role-distinct accounts, mk1 plates minted after create

1. **Hand:** three signers. Each exports `[fp/48'/0'/i'/2']xpub` for its role index i. **Does:** nothing yet. **Else:** the owner exported everything at account 0 before reading that `create` "proposes" role-distinct paths. The recommendation arrives after the device work (J2-9-8).
2. **Hand:** a template the owner wrote, e.g. with the heir branch first: `wsh(or_i(and_v(v:pkh(@1/<0;1>/*),after(H)),pk(@0/<0;1>/*)))`, where `@0` is meant as the owner. **Does:** md-codec renumbers to first-occurrence order (O6), so stored `@0` is now the heir position. `create` takes `@i=` in **stored** numbering. **Else:** the owner binds `@0=<owner record> @1=<heir record>` in the numbering they typed, which is exactly how `md --key` binds (O6). The owner key lands in the heir branch and the heir key in the unconditional `pk` (J2-9-2).
3. **Hand:** the create output with the (0, 0) id. **Does:** prints "the (0, 0) policy id" (§3: the `WalletPolicyId`). **Else:** the owner pastes it into `mk encode --policy-id-stub`. md's own display (`0x…`) or the full id is refused (O4). If they pass the first 8 hex digits of the WalletPolicyId, stock `md` warns on every card even at (0, 0) (O3). If they later mint or re-mint with `mk --from-md1 <(0,0) md1>`, mk binds the template id instead (O2) and `mr` refuses its own plates (J2-9-1).
4. **Hand:** the engraved mr1, 3 mk1 plates, 9 strings (O8). **Does:** `verify --set-id --keys` checks the stubs and the rule. It cannot check that the plates carry the same xpubs as the records `create` used (J2-9-6). **Else:** a plate minted from a record exported under a mistyped passphrase passes every check.
5. **Hand:** the plates, wanting a first receive. **Does:** `mr current`, then `mr address`/`member --as descriptor` with `--keys @0=<3 chunks> @1=<3 chunks> @2=<3 chunks> --height --time`. **Else:** the owner types two plates' strings under swapped `@i`. On a shared-origin, fingerprint-free card nothing refuses: `member`/`address` do not re-run the seating rule, so the coordinator receives at a member the heir's default rule-seated scan never derives (J2-9-3). With role-distinct accounts, as here, the origin check refuses the swap loudly. The chunked-card `@i=` syntax and file input are unspecified (J2-9-4). The descriptor form for Core 24–28 (multipath or split) is unspecified for `member` (J2-9-5).

**J2-9-1 — Important — default.** *Moment:* J9 step 3 and J10 step 2. §2/§3 bind mk1 plates to "the epoch-0 slot-0 policy id … the ordinary md1 `WalletPolicyId`". The ruling's stated intent is "the same id an upgraded md1 wallet's plates already carry". For a keyless card, which is the normal case, those are different ids (O1/O2). As specified:
- (a) every keyless md1 whose plates were minted the documented way (`mk --from-md1`) fails `mr`'s (0, 0) stub check. `upgrade`, `member` and `address` refuse, and the owner is trained to pass `--accept-stub-mismatch` on every call, after which a foreign plate also passes.
- (b) plates minted from `create`'s printed WalletPolicyId warn in stock `md` at (0, 0) (O3), the one member where the spec promises they don't.
- (c) md prints the id with a `0x` prefix and as 16 bytes, and mk refuses both (O4).

*Spec:* §2 mk1 binding, §3 Identity, §7 `create`/`decode`/`verify`. *Proposal:* define the binding as **the stub `mk encode --from-md1` derives from member (0, 0)'s md1** (form-aware: the template id for a keyless card, the WalletPolicyId for a keyed one). `create`/`decode` print it as the literal `--policy-id-stub xxxxxxxx` argument (8 lowercase hex digits), or as the whole `mk encode --keys <records> --policy-id-stub …` line. Keep the WalletPolicyId only as a displayed identity if wanted. Needs Operator Q-2 to confirm the ruling's reading.

**J2-9-2 — Critical — refusal.** *Moment:* J9 step 2 (also any `create` whose template is not typed in first-occurrence order). md binds `@i=` in typed numbering (O6), while `mr` binds in stored numbering (§4). The same flag syntax has opposite meanings across two tools of one constellation. md-codec renumbers silently, and `create` "prints the stored template first", which comes after the bindings are already on its command line. The rule check does not catch it: when origins come from the bound records, the heir's rule reproduces the inverted seating (every slot is satisfied by exactly one key), and on a shared-origin card the inverted binding passes whenever it is the canonical one. *Outcome:* the heir key sits in the unconditional path and can spend alone from the first deposit. The owner key sits behind the heir's lock, so the owner cannot even migrate. This is the §6 "single heir key spends early" outcome that r1 rated Critical at J8-1, here with no flag involved. *Spec:* §4 key seating, §7 `create`. *Proposal:* `create` **refuses** a template whose placeholders are not already in first-occurrence order and prints the renumbered template to retype. Then typed and stored numbering coincide and the md convention holds. Also, `create`/`upgrade`/`member` print a role table: `@i` → fingerprint/pubkey prefix → each path it signs in, with that path's lock ("spends alone now", "spends after <date>").

**J2-9-3 — Important — refusal.** *Moment:* J9 step 5, on a shared-origin card without fingerprints (admissible when canonical, per f116d77). `member` and `address` take explicit bindings but, unlike `create`/`upgrade`, never compare them to the §4 rule. Two swapped plates derive a valid member whose addresses the heir's default export (rule seating) never scans. The owner's coordinator, fed the same wrong descriptor, shows the funds as normal. Only `--try-seatings` finds them, and the heir has no reason to try it after finding the correctly seated coins. *Spec:* §4 owner side, §7 `member`/`address`. *Proposal:* `member`/`address` apply the same check as `create` and refuse bindings that differ from the rule. The override is for the try-seatings case (e.g. `--seating-from-scan`, printed in each try-seatings label). Alternatively, make owner-side bindings optional and default them to the rule (Operator Q-3).

**J2-9-4 — Minor — default.** *Moment:* J9 step 5, J11 step 3. A 3-key set means 9 chunk strings of about 110 characters on every owner command (O8), and `@i=<mk1>` does not say how a multi-chunk card is grouped. There is no file input (md has `--from-mk1-file`). Errors fail BCH loudly, so the outcome is friction, not a silent miss. *Proposal:* `--keys-file` taking mk1 strings, and `@i=<chunk-set-id>[#k]` naming a card inside it (md's `--seat` grammar). Say that the id is the 5-hex label the tool prints, since the plate shows bech32 characters, not hex.

**J2-9-5 — Minor — default.** *Moment:* J9 step 5. `member --as descriptor`'s form is unstated. `export` is split-chain, but md's own table says Core 24–28 refuses multipath. *Proposal:* `member --as descriptor` takes `--chain 0|1`, as md does, or states its default.

**J2-9-6 — Minor — docs/default.** *Moment:* J9 step 4. §2 says "engrave those same cards", but nothing checks it: `verify` takes records *or* plates, not both. *Proposal:* `create` prints address 0 of the first receivable epoch derived from the records, and `verify --keys <plates>` prints the same address for comparison. Alternatively, `verify` accepts both and compares the keys.

**J2-9-7 — Minor — docs.** Whether `create` puts the records' fingerprints on the card is unstated, and there is no flag for it. The choice decides whether plates must carry fingerprints (§4) and the card's size. *Proposal:* state the default (keyless and fingerprint-free unless `--fingerprints`) and its seating consequence.

**J2-9-8 — Nit — docs.** The role-distinct recommendation comes from `create`, after keys are exported. It belongs in the pre-create instructions (IDEA/README), with `mr create --dry-run`, or `create` without `--keys`, proposing the paths.

---

## Journey 10 — upgrade a live keyless md1 whose three slots share bip48 account 0

1. **Hand:** a keyless md1 made despite md's "cannot be told apart" warning (O7). Three mk1 plates, typically minted with `mk --from-md1` and so carrying the template-id stub. A coordinator wallet (Sparrow or Core) holding the descriptor with fingerprints. Live funds at `<0;1>`. **Does:** `upgrade … --keys @0=… @1=… @2=… --no-existing-sets --witness-descriptor <desc>`. **Else:** they paste Core's `listdescriptors` output, which is two single-chain descriptors (`/0/*`, `/1/*`), not one multipath one (J2-10-2).
2. **Does:** the stub check at (0, 0). **Else:** by J2-9-1 as specified, it refuses their genuine plates. The upgrade synopsis does not list `--accept-stub-mismatch` (J2-12-3).
3. **Does:** seating. The live wallet's real seating was set when the wallet was built. The canonical rule matches it with probability 1/6 (3! orders). Otherwise `upgrade` refuses, per ruling 08d7cc0, with "the fix is a new md1 card or `create` on a new account". **Else:** the user re-encodes the *same* keyless md1, which refuses again, or takes the expensive route: new accounts, three signers re-exporting, new plates, and moving every coin. The cheap, no-funds-move fix is not named: re-encode the same template with the witness's per-slot fingerprints (md's own O7 advice, "changes no path, no key and no policy"). The template id, and so the correctly defined plate stub, is unchanged. Rule step (1) then seats unambiguously, and the plates need only already carry their origin fingerprint, which is mk's default (J2-10-1). Also, the tool knows the funded seating from the witness but does not say whether the user's bindings or the rule are the thing that is off.
4. **Hand:** a passing upgrade. **Does:** checks and prints the deadlines of the *first receivable epoch*, not (0, 0) (§6). **Else:** the coordinator the user already has keeps handing out (0, 0) addresses, which is where all current funds sit, and (0, 0)'s own deadline, the one that matters today, is never printed by `upgrade` (J2-10-3).

**J2-10-1 — Minor — docs (refusal text).** *Spec:* §4 upgrade bullet, §7 `upgrade`. *Proposal:* when a witness is given, the refusal reports the funded seating it found against the rule's seating. If the slots' fingerprints are distinct, it names the no-move fix ("re-encode this md1 with `--fingerprint @i=…` for each slot, then upgrade that card; plates must carry origin fingerprints"). Confirm with Operator Q-5 that this counts as the ruling's "new md1 card".

**J2-10-2 — Minor — default.** `--witness-descriptor` should accept either chain of a split-chain pair (checking `/0/*` against the receive chain and `/1/*` against change), since that is what Core exports.

**J2-10-3 — Minor — warning.** `upgrade` also prints (0, 0)'s deadlines with dates, and says that the existing coordinator wallet still receives at (0, 0) and should stop, with funds migrated before that date.

---

## Journey 11 — heir finds funds with `--try-seatings`, then must spend

1. **Hand:** plates and the rule's failure message (for example, an old md1-derived card). **Does:** `export --try-seatings` emits up to 24 labelled seatings per descriptor. **Else:** the template has a `sortedmulti`, whose permutations yield identical scripts, so several labels "have history" and the heir cannot tell which is right. Any of them works, but that is not said (J2-11-2). The scan cost is multiplied by up to 24. At the Δ floor's exhaustive range that becomes months, and the create/export cost lines do not say so (J2-11-3).
2. **Hand:** a `scantxoutset` hit labelled (e, s) with unlock dates, and a seating label. **Does:** the label is "the `@i=` binding list to pass to `member`, `address` and `export`". **Else:** the label is 5-hex chunk-set ids, while the heir's plates show bech32 characters, so they cannot see which physical plate is `0d8f7`. If `@i=` requires full card strings, the heir retypes 9 strings under the right `@i` by hand (J2-11-1).
3. **Hand:** the seating. **Does:** `member --epoch e --slot s --keys @i=… --height --time --for-spend [--open-slot] --as descriptor|policy`, then a coordinator and the signer's BIP 388 registration. **Else:** Liana refuses `after()`, Core 29+ is unproven, and signer acceptance of `<c;c+1>` is open. This is the open, plan-gating Q4/Q5 (§7a), not new. Under the J2-9-3 proposal, a non-rule seating needs an explicit override here too, so the try-seatings label should carry it.

**J2-11-1 — Minor — default.** *Proposal:* each try-seatings label prints the ready command stem (`mr member <mr1> --keys-file <f> --keys @0=<id> … --for-spend --epoch E --slot S`), with ids that resolve against the card file. This shares its fix with J2-9-4.

**J2-11-2 — Minor — default.** Deduplicate seatings that differ only by permutation within one `sortedmulti`/`sortedmulti_a` (they produce no new script), or label them "equivalent".

**J2-11-3 — Minor — docs.** `export --try-seatings` prints its multiplied script count and time before emitting, alongside the default and exhaustive figures.

---

## Journey 12 — each override flag once: would a plausible user reach for it wrongly?

| flag | refusal that suggests it | plausible wrong reach | verdict |
|---|---|---|---|
| `--open-slot` | open member in `member`/`address` | Travel destination at ladder slot ≥ ~10: the right reach. A "slot 16 = epoch 16" slip is blocked by named flags, and the refusal prints the effective locks. | OK |
| `--accept-deadline` | deadline past or < lead | The owner is told the date and chooses. The only odd case is `create` on a set that has already ended, which also warns "every set ends". | OK |
| `--beyond-horizon` | e > e_hi in `current`/`member`/`address` | `current --lead` > about 10 y. The message tells the owner to tell the heirs, and the card cannot carry it. Ruled horizon. | OK (by ruling) |
| `--for-spend` | none: it is volunteered | **Migration destination.** See J2-12-1. | finding |
| `--accept-stub-mismatch` | stub ≠ (0, 0) | **Habitual use**, forced by J2-9-1 on every genuine upgraded plate. | fixed by J2-9-1 |
| `--accept-tip` | tip vs anchor | An air-gapped old binary: the tolerance grows 20 d/yr against ≤ 16 d/yr of real drift, so it is rarely reached. | OK |
| `--small-delta` | Δ < 16,384 blocks / 9,830,400 s | **Units slip:** `--delta-seconds 26280` meant as blocks is 7.3 hours per epoch. The printed scan times look harmless, so the user overrides. See J2-12-2. | finding |

**J2-12-1 — Important — default / docs.** *Moment:* J3 step 2, every Δ, for every owner. §7a says migration is a spend and gives no command sequence. `--for-spend` is the only flag named for spending, and it removes three guards at once: tip, deadline and horizon. An owner deriving the **destination** with `member --for-spend` loses exactly the checks that catch a mistyped destination epoch. That epoch can be past its deadline (early heir access) or beyond e_hi (the heir's default scan misses it). The stderr "not for receiving" is the only signal, and it sits on a command the user believes is part of the spend. *Spec:* §6 `--for-spend`, §7a. *Proposal:*
- (a) §7a spells out the two commands: source `member --for-spend --epoch <relict>`; destination `mr current` then `address`/`member` **without** `--for-spend`.
- (b) `--for-spend` keeps the horizon refusal. A relict is never beyond e_hi, and a heir spending a `--beyond-horizon` member adds that flag. So misuse can at worst reach a near-deadline member, not an unfindable one.
- (c) The stderr text reads "SOURCE of a spend only: derive the destination without --for-spend".

**J2-12-2 — Minor — warning.** The `--small-delta` refusal, and every `create`/`upgrade` summary, prints Δ as a duration ("1 epoch ≈ 7.3 hours"). That makes a blocks/seconds slip visible before the override is typed.

**J2-12-3 — Nit.** The `create` and `upgrade` synopses omit `--accept-stub-mismatch`, which §2 says applies to them.

---

## Questions only the operator can answer

- **Q-1 (J2-9-2).** Should `mr`'s `@i=` follow md's convention (typed numbering)? The proposal gets that by refusing out-of-order templates. Or should `mr` keep stored numbering and accept that the same syntax means different things in `md` and `mr`?
- **Q-2 (J2-9-1).** Ruling Q-G says plates bind to "the (0, 0) policy id … the same id an upgraded md1 wallet's plates already carry". For keyless cards those are different ids. Which is meant: mk's form-aware stub (the template id for keyless), or the WalletPolicyId (which breaks every existing plate)?
- **Q-3 (J2-9-3).** Once `create` has proven the explicit bindings equal the rule, should owner-side `member`/`address` still require explicit bindings, or default to the rule and refuse any binding that differs?
- **Q-4.** Is a **keyed** md1 (wallet-policy mode) upgradable, producing a keyed mr1 whose members need no plates? The spec never says, and it bears on stubs (keyed → WalletPolicyId) and on card size.
- **Q-5 (J2-10-1).** Does re-encoding a live keyless md1 with per-slot fingerprints, then upgrading that card, count as the ruling's "new md1 card"? It moves no funds and needs no new accounts, but the plates must carry fingerprints.
