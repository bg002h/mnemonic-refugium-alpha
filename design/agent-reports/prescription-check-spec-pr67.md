C=0 I=4 M=1 N=2

# Prescription check: spec PR 67 (E58 fold, "Journeys round 8 build: the build's spec items")

Spec at c7be00c5 (lines = the entry's "at this fold" numbers). The §4 entry is L7410 to about L7620; its item (10) starts at L7492. Build impact: `design/agent-reports/journeys-r8/spec-pr67-build-impact.md` (fd6194f7). The `mr` used was built from the build branch at fd6194f7 (8dfd13b4 plus the build-impact report), debug profile. CI tools: md 0.20.3, mk 0.13.0. The fixtures are m13b `Up` test seeds, testnet, OH template `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`, BIP 48 paths per seat (seat @0 fp 472e815c, seat @1 fp bb5fc9ca). Every run below was really executed unless it is marked "reasoned" (behaviour not yet built).

## Important

**I-1. Item (10), the typed-letter refusal at an unkeyed `00000000` seat names `--word1`, which the same item says lifts nothing there (spec L11928 to L11934; build impact (10), "a typed letter at an unkeyed seat declaring `00000000` refused … `--word1 @j` given or not").**
- The spec gives no new refusal wording for these seats. The build's refusal is `error.rs` `LetterTypedUnconfirmed` / `LettersTypedUnconfirmed`, and the item does not touch it. It reads: "…: on this card a wrong letter cannot be corrected at recovery; give its seed or `--word1`, or pass `--accept-typed-letter @j`".
- Scenario (reasoned from the spec and the build's text): on a card with the TLV, seat @1 is unkeyed and declares `00000000`. That happens when `upgrade` is given an md1 that declares `00000000` there, or when `create` takes a `[00000000/…]` record with no seed.
  1. The creator follows the refusal with `--word1 @1=<word>`.
  2. Under item (10), `--word1` lifts nothing at that seat, so the same refusal comes back, again advising `--word1`.
- This is a remedy that cannot work, and following it loops.
- Fix: at such a seat, print the refusal without "or `--word1`" (only "give its seed, or pass `--accept-typed-letter @j`"), and pin that text in (10)'s test.

**I-2. Item (10), the check command "in its device-record form" at an unkeyed `00000000` seat fails for the right holder (spec L11930 to L11932; build impact (10), "its check command in the device-record form").**
- The form is `mr verify MR1_CARD --network <net> --seeds "THEIR_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`.
- Reproduced:
  1. md 0.20.3 `md encode` produced an md1 that keys @0 only, with `--fingerprint @0=472e815c --fingerprint @1=00000000`.
  2. `mr upgrade` was run with `--role alice=creator:A --role bob=cosigner:B --keys "@1=[00000000/48'/1'/1'/2']<xpub>" --witness-descriptor …`. It exited 0 and issued set 074e985c53a013fc. Bob's kit holds the plate of @0 and no `--seat-check`, so his form includes THEIR_DEVICE_RECORD.
  3. Bob followed it literally with his seed B, the @0 plate (minted by `mk encode` from the kit line) and his signer's record `[bb5fc9ca/48'/1'/1'/2']…`. `mr verify` refused: "the seating rule fails: record 2 at seat @1's path m/48'/1'/1'/2' carries fingerprint bb5fc9ca, and the card declares master fingerprint 00000000 for seat @1, which only a plate carrying 00000000 satisfies (§4)".
  4. With the seed and the plate alone, verify also refuses: "the card declares master fingerprint 00000000 for it, which matches no seed".
- Only two inputs pass:
  - a hand-edited record `[00000000/48'/1'/1'/2']<xpub>`;
  - the `00000000` plate that is in **alice's** kit.
- So the prescribed check has no route that works from the holder's own kit. This is a dead end.
- Fix: at such a seat, the check must name the seat's `00000000` plate from the kit that holds it, or a record written with `00000000`, or a kit `--seat-check` value. The device record is not one of these.

**I-3. Item (13), the "has no key" remedy's record is refused at a seat the md1 declares `00000000` for, and that refusal names no remedy (spec L19218 to L19222).**
- Ran the build with the md1 from I-2 (`@1` unkeyed, declares `00000000`):
  - With no key: "@1 has no key: …". Under (13) this will name "the `[fingerprint/path]xpub` record its signer exports at <path>".
  - Following that with the signer's real record `@1=[bb5fc9ca/48'/1'/1'/2']…`, with or without `--seeds`, is refused: "`@1=record 1`: its key does not satisfy seat @1 (the card declares fingerprint 00000000 for it)". That text has no remedy.
  - The only accepted record is a hand-written `[00000000/…]` record. Giving it draws `create.rs`'s warning "…give the seed, or a record with the seed's real fingerprint", and that real record is the one just refused. The two texts send the user back and forth.
- Fix: at such a seat, (13)'s text should name the record with `00000000` in place of its fingerprint (as the re-mint sheet's records do, "`00000000` stands for the fingerprint this card does not carry"). Alternatively, give the "does not satisfy" refusal that remedy.

**I-4. Item (10), the remedy "re-encode it with every seat's master fingerprint" names no source for the fingerprints, and `upgrade` takes a wrong one silently, even when a record given in the same run contradicts it (spec L13507 to L13513).**
- Reproduced:
  1. Re-encoded the md1 with md 0.20.3 and a wrong `--fingerprint @0=deadbeef`.
  2. `mr upgrade … --keys "@0=[472e815c/48'/1'/0'/2']…"` exited 0 with no warning. The card declares `deadbeef` for @0: the role table shows "@0: … fingerprint deadbeef", and the kit-plate line has `--origin-fingerprint deadbeef`.
  3. Only `--seeds` gives a warning ("the declared fingerprint was mistyped"), and even then the run exits 0.
- A plausible literal misreading: `md inspect` prints "wallet-policy-id-fingerprint: 0x21b2400b" next to the origins it shows.
- §4 "Foreign plates" (around L10080) says a record whose fingerprint no seat at its path declares "is refused outside the recovery verbs". The build does not do this for a record given at a seat the md1 keys.
- The remedy makes hand-typing fingerprints the main route, so this gap is now on that route.
- Fix:
  - The text should say "each seat's master fingerprint from its device record's `[fingerprint/…]`".
  - The build should refuse, or at least warn, when a given record's fingerprint differs from the md1's declared one at a keyed seat, as §4 says.

## Minor

**M-1. Item (10), the remedy names no tool, and md's own descriptor route loses the unfingerprinted seat's path. `mr` catches this, but its advice misleads (spec L13509 to L13513).**
- `md descriptor <mixed md1>` drops @0's whole origin, since BIP 380 needs a fingerprint to write one: `pk(tpub…/<0;1>/*)`.
- `md decompose` of that descriptor gives the template `pk(@0/<0;1>/*)` and refuses `--emit commands`.
- `md encode` of that template, with or without `--fingerprint`, gives an md1 whose origin is "unspecified — supply on restore".
- `mr upgrade` then refuses: "the md1 card leaves @0's origin path unspecified …: the fix is a new md1 card or `create` on a new account, never a guess". That is wrong advice for this user, who only needs the path back.
- The working route: read the origins with `md inspect`, then `md encode '<template with @i/<path>/<0;1>/*>' --key @i=… --fingerprint @i=…`. That route reproduced the fixture's md1 byte for byte, and also the full and TLV-free variants.
- Suggest that the refusal name it, for example "(`md inspect` prints each seat's origin path; `md encode` with the template's `@i/<path>` and a `--fingerprint @i=` per seat)".

## Nits

- **N-1. Item (11), spec L7533 to L7540.** `address --epoch 0 --min-lead 4000d` repeats "…offers no epoch of slot 0 … (the longest is 3673d): move to a new set", but `address --epoch 5 --min-lead 4000d` hands out an address (600 s measure). The new prefix "`mr current` offers…" is true, and the conservative advice is the spec's stated choice. Recorded only.
- **N-2. Item (10).** The remedy says "re-encoding changes no script and moves no funds", which was checked as true. It does not say that the md1's policy id, and so the card, changes. Measured:
  - mixed md1 card (as built): set 34d0e390a6e4676a, digest f5698981c207e2a1;
  - every-fingerprint md1: set cbbd4ae3c097d43c, digest a4fbb701f0a0b482;
  - TLV-free md1 with both records given: the same card as every-fingerprint, cbbd…/a4fb…;
  - TLV-free md1 with `--no-fingerprints`: set 31bd8cacaad70cad, digest 0c43fb7ebaa221d4.

  The epoch-1 addresses are identical on the mixed card and the remedied one, and the (0, 0) check passes on each. A first `upgrade` has no earlier card, so this is harmless. One caveat: a kit made by the current build from a mixed md1 keeps the mixed md1 as its re-mint input. After (10), that re-mint is refused, and the remedy mints a card whose digest differs from the kit's. That affects pre-release kits only.

## Per-item table

| Item | Text (abbrev.) | How followed | Result | Verdict |
|---|---|---|---|---|
| 1 | "whichever reading you follow, check the card it mints: re-mint `mr verify --digest` … kit notes; first `create` role table" | Rows `jf8_a_r2_kit_plates_with_typed_order_map_carry_the_digest_check`, `jf8_a_r3_*` run (pass). The kit notes' `mr verify MR1_CARD --network testnet --digest D` was run against the right and wrong digests. | Right digest passes; wrong one is refused "this is not that engraving". The first-`create` role-table check is the spec's accepted exposure. | SAFE |
| 2 | Tie marks, "(bind it `@<j′>=` only once typed …)", fallbacks, `--word1` / `--seat-map` forms | The 48 JF8-A/B rows pass on the build. Not re-walked end to end: R8-1's walk was done by JF8-A r1–r4. | Texts as built | SAFE |
| 3 | `--hot-on` line ends "for the hot device" | Read; no action prescribed | — | SAFE |
| 4 | `member`/`address` drop ": rerun with …" tail | Read `seat.rs` | The run's rerun line is warned on stderr before seating, so before any refusal. The dropped tail is always preceded by it on the same stream. | SAFE |
| 5 | Gloss "XPUB and PATH" in the `--privacy-preserving` form | `--no-fingerprints` upgrade card; ran its `mk encode --privacy-preserving …`, then `mr verify` | passed | SAFE |
| 6 | <M>/<N> as `--min-lead` takes them (`11.0y`, `3673d`, `5h`; `4000d` in `address`) | `current --min-lead 11.0y` refusal "(the longest is 10.0y)"; gave back `10.0y` and `3673d`; `address --min-lead 4000d` | Given-back values answer (N rounds down, M up); `address` parses `4000d` | SAFE |
| 7 | "add `; tried, not used: <L>/<len′>/<j>, …` to it" | Compared with `history.rs` device line (L1912) | Same tail | SAFE |
| 8 | Re-mint note's `unfingered` clause goes | Read `create.rs` `md1_no_fingerprint` | Set only when `md1.fingerprints.is_some()` and a seat is missing, which only a mixed md1 does | SAFE |
| 9 | `upgrade` clause, each keyed seat's command whole | Ran each printed `mk encode` (stub per 14) on full-TLV, TLV-added and `--no-fingerprints` cards, then `mr verify` | passed ×3 | SAFE |
| 10 refusal | "the md1's Fingerprints TLV declares no fingerprint for <list>: … re-encode it with every seat's master fingerprint, or with none …" | Made a mixed md1 with `md encode … --fingerprint @1=bb5fc9ca` (byte-equal to the fixture). Re-encoded it all-fps and no-TLV with md 0.20.3, then ran `mr upgrade`. | All-fps: issued. No-TLV + both records: issued, same card. No-TLV + one record: chained refusal "seat 1: no master fingerprint known: … or pass `--no-fingerprints`". No-TLV + `--no-fingerprints` (+ consents): issued, card without fingerprints. Same keys, paths and addresses throughout. | SAFE with true values; I-4, M-1, N-2 |
| 10 kept: typed-letter refusal at unkeyed `00000000` seat | "give its seed or `--word1`…" with `--word1` lifting nothing | Reasoned (not built) | Loop | I-1 |
| 10 kept: check in device-record form | `mr verify … --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` | Run on the build | Refused for the right holder | I-2 |
| 10 kept: consent texts | "the card carries seat @j's xpub, … changes nothing" (keyed `00000000`, TLV only); no "this card carries fingerprints" at `00000000` | Reasoned against the (a0) and (e) rules | True where printed | SAFE |
| 10 kept: own-seat check line + THEIR_KIT_SEAT_CHECKS (no-fp card) | — | Reasoned: records are accepted on a no-fp card | — | SAFE |
| 11 | "`mr current` offers no epoch of slot <S>: …" | `address --epoch 0 --min-lead 4000d`, then `--epoch 5` | Old prefix false (epoch 5 is handed out), new prefix true | SAFE (N-1) |
| 12 | "less than 0.1 years" falls to days, then hours | Read `within_scan_refusal`; reasoned | Values in the smaller unit round down, so they can be given back | SAFE |
| 13 | "KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at <path>" | Normal seat: the record is accepted. Seat the md1 declares `00000000` for: run on the build. | Refused, no remedy | I-3 |
| 14 | `--policy-id-stub <stub>` filled with the kit-plate S | Ran the commands with S filled in on 4 cards, then `mr verify` | passed | SAFE |
| 15 | Own-seed route "FP <fp> for seat @<i> …", card's fp; "; or the plates copied …" | Keyed md1 declaring `00000000` at alice's seat, her seed given. `mk encode` with the record's xpub and path, `--origin-fingerprint 00000000`. | `verify: passed`. With the record's real fp: refused "conflicting fingerprint", which confirms why the rule exists. | SAFE |
| 16 | `member` words past E_0; migrating lines not added | Read; no action | — | SAFE |

## Sibling notes

- **(10) refusal.** Other places read a mixed md1 only for keys: `--witness-md1`, and `--sibling`/`--bundle-card` md1s. The collision advice's "every seat's fingerprint declared" case is FOLLOWUPS `mr-mixed-md1-copy-collision-advice`. A card the current build already minted from a mixed md1 is pre-release only (N-2). Not covered, and nothing more is needed.
- **I-2's form elsewhere.**
  - §6's closing checklist co-signer line already prints the device-record form on cards with the TLV ("each co-signer … runs `mr verify … --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`"; seen on the issued set 074e985c…). It fails the same way at an unkeyed `00000000` seat. Not covered by (10).
  - The kit's own "your check" line on `--no-fingerprints` cards is unaffected (no declared fingerprint).
- **I-3's ping-pong.** `create.rs` L2458 warning "…give the seed, or a record with the seed's real fingerprint" is printed by `create` and `upgrade`. On `upgrade`, at a seat the md1 declares `00000000` for, it points to a record that the run refuses. Not covered.
- **(13).** `create`'s "has no key" text (§7 L17788 to L17793, built) has no `00000000` conflict, since `create` takes the fingerprint from the record. Only `upgrade` keeps the md1's.
- **(14).** `STUB` appears only in `kits.rs` `bag_step` (L2516 to L2585); the item covers each place.
- **(4).** `export` and `verify` already drop the tail; `member`, `member --for-spend` and `address` are covered.
- **(11).** `member` and `address` both use `deadline_current_line`; covered.
