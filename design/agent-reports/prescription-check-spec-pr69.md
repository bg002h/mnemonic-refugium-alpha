C=0 I=0 M=3 N=3

# Prescription check: spec PR 69 ("Journeys round 8 build: Parts C and D")

- Spec at a6e27fdb: §4 entry L7759 to L8019. Cited texts were read at their current lines: §5c L12245 to L12275 and L13845 to L13900, §2 L8678 to L8686, §6 L16975 to L17000, §7 `upgrade` L19645 to L19660 and L19815 to L19864, §7 `verify` parentage L20590 to L20712, and §5c kit note L15218 to L15236.
- Build impact: `design/agent-reports/journeys-r8/spec-pr69-build-impact.md`.
- `mr`: built from a6e27fdb (`mr 0.1.0-dev (a6e27fdb)`), dev profile. CI tools: md 0.20.3, mk 0.13.0.
- Fixtures: m13b `Up` seeds, testnet, OH `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`.
  - Seat @0 is seed A: fp 472e815c, path 48'/1'/0'/2'.
  - Seat @1 is seed B: fp bb5fc9ca, path 48'/1'/1'/2'.
  - The seeds, xpubs and md1 were dumped by a throwaway test probe, since deleted.
- md1 inputs made with md 0.20.3 `md encode`:
  - FULL: byte-equal to the fixture.
  - MIXED: `--fingerprint @1=bb5fc9ca` only. Inspect: policy-id fp 0x21b2400b, the same as PR 67's.
  - DEAD: `@0=deadbeef`.
  - Z1: keys @0 only, `--fingerprint @0=472e815c --fingerprint @1=00000000`.
  - ZK1: Z1 with both seats keyed.
- Everything below was run unless it is marked "reasoned" (not yet built).

## Critical / Important

None.

PR 67's I-1 to I-4 and M-1 are each closed by PR 69's amended text, followed literally:

- **I-1, item (1):** closed, reasoned plus run.
  - On the Z1 card (unkeyed @1, declares `00000000`), `--seeds "<seed B>"` with the `[00000000/…]` record confirms seat 1. Only seat 0's typed line remains.
  - `--accept-typed-letter @1` issues, exit 0.
  - So both remedies the new text names ("give its seed, or pass `--accept-typed-letter @<j>`") work. `--word1` is no longer named, so the loop is gone.
- **I-2, item (2):** closed, run.
  - Bob followed the new form on the card issued from Z1 (set 074e985c53a013fc): `mr verify MR1 --network testnet --seeds "<B>" --keys <@0 plate minted by mk 0.13.0 from his kit line> "[00000000/48'/1'/1'/2']<xpub his signer exports>"`. Result: `verify: passed`, exit 0.
  - It also passes at a kit that holds no plate and gives a `--seat-check` value ("whatever the kit's values"): seed plus record plus value, exit 0.
  - A wrong xpub in that record is refused.
- **I-3, item (3):** closed, run.
  - The "has no key" remedy's record `@1=[00000000/48'/1'/1'/2']X1` on Z1 issues, exit 0.
  - The real record is refused "(the card declares fingerprint 00000000 for it)". PR 69 adds the remedy to that refusal, so the user is sent to the record that issues. The ping-pong is gone.
  - `create.rs`'s warning, which pointed back to the real record, is the (3) build change (still printed as built).
- **I-4, item (4):** closed, reasoned plus run.
  - As built, DEAD with `--keys "@0=[472e815c/…]"` still issues, exit 0. Item (4) refuses this (not yet built).
  - The refusal's md route, filled in as the spec prints it (TEMPLATE double-quoted, @0's FP <F>=472e815c, @1's declared bb5fc9ca, XPUB_i as md1-carried xpubs for testnet), was run under bash, fish and zsh with md 0.20.3. All three outputs are identical and **byte-equal to FULL**.
  - `mr upgrade` of that md1 with the same binding issues, exit 0: set cbbd4ae3c097d43c, digest a4fbb701f0a0b482, the PR 67 check's every-fingerprint card.
  - The mixed refusal now names the fingerprint's source (the device record's `[fingerprint/…]`).
- **M-1, item (5):** closed, run.
  - Every-fingerprint form: the same command, byte-equal to FULL, issued with or without `--keys`.
  - None form (no `--fingerprint`): the same in all three shells. With both records it issues the same card (cbbd…/a4fb…). With `--no-fingerprints` it reaches the typed-letter consent refusal, as PR 67 found.
  - Mainnet: the filled command with xpubs and `--network mainnet` gives identical md1s in bash, fish and zsh. `mr upgrade --network main` issued it, exit 0, set 442fcae64e147054.
  - md accepts tpubs for signet and regtest too.
  - The route also re-encodes a `tr(UNSPENDABLE(liana),…)` template: `md inspect` prints it, and `md encode` takes it.

**(4) "Can a wrong key at a `00000000` or missing-fp seat pass?" No.**
- **Keyed seat:** the binding is compared by xpub whatever its fingerprint. Run on the build:
  - `@0=[472e815c/…]<X1>` on FULL is refused;
  - `@1=[00000000/…]<X0>` on ZK1 is refused.
  - The (4) carve-out keeps that xpub comparison, so the only thing it skips is the fingerprint, and the key itself must be the md1's. A right key with real fp bb5fc9ca at ZK1's keyed `00000000` seat issues with the card keeping `00000000`. The "from now on" `--keys` line then prints `@1=[00000000/…]`, which is consistent.
- **Unkeyed `00000000` seat:** `@1=[00000000/…]<X0>` (wrong xpub, right path) on Z1 is refused by the required seating witness, exit 1. Without a witness, `upgrade` refuses because it needs one.
- **Unkeyed seat with no declared fp:** filled by the binding and checked by the witness, as built, unchanged.

## Minor (filed, not fixed)

- **M-1, item (5), §5c L13856 to L13862.**
  - The mixed-md1 route has mr fill in XPUB_i only. FP_i is retyped even for seats whose fingerprint the md1 already declares.
  - A typo'd FP at a keyed seat, run with no binding (a keyed seat needs none), issues a card declaring the typo, exit 0. This was run as DEAD with no `--keys`.
  - So the rationale's "a wrong fingerprint given there is refused at the seat's binding" holds only when a binding is given.
  - It is caught: the holder's prescribed pre-deposit `mr verify MR1 --seeds "<A>"` refuses, exit 1 ("…the fingerprint was mistyped … re-mint the card and plates with fingerprint 472e815c"). Run.
  - Suggestion: fill FP_i for the declared seats as (4) does.
- **M-2, item (5), §5c L13858 to L13862.** "one `--key` and one `--fingerprint` printed per seat" sits beside "(no `--key` for a seat the md1 does not key)". The build impact (5) repeats "one `--key` and `--fingerprint` per seat". Built literally, an unkeyed seat would print a `--key @i=` with nothing to fill.
- **M-3, item (6), §7 `verify` L20693 to L20709 and §5c L15228 to L15232.**
  - Where the given card's seat of letter <L> really is another seed's, the passphrase warning recurs on every rerun.
  - So "do not add it … until the warning above is resolved" never clears, and `create`'s "the rerun … with the right passphrase, prints it" is false there: the kit-note line is never printed.
  - The warning is conditional ("if that is seed <L>"), so no wrong card results. Only an optional check is lost.

## Nits

- N-1, item (4): the copied-wrong branch says "the record was copied wrong" when the binding is an mk1 plate.
- N-2, item (4): the refusal names one seat per run. An md1 with several wrong fingerprints at keyed seats takes one re-encode per seat. It converges, since every other seat keeps its declared fingerprint.
- N-3, items (3)/(4): a real-fp record is accepted at a keyed `00000000` seat (the card keeps `00000000`) but refused at an unkeyed one, where it must be hand-rewritten with `00000000`. This is consistent with §4 and harmless, but asymmetric.

## Table

| Text | How followed | Result | Verdict |
|---|---|---|---|
| (1) typed-letter remedy at unkeyed `00000000` seat, no `--word1` | Z1 upgrade with `--seeds B`; with `--accept-typed-letter @1` | Seat confirmed; issued exit 0 | SAFE |
| (2) §5c check line and §6 per-seat line, `"[00000000/<path>]XPUB"` | Bob's `mr verify` with plate and record; kit with value and no plate; wrong xpub | passed ×2; wrong xpub refused | SAFE |
| (3) "has no key" names `[00000000/<path>]XPUB`; binding refusal gives that remedy | Z1 with the real record (refused), then the `00000000` record | issued exit 0 | SAFE |
| (4) keyed-seat fp refusal, md route, carve-out | DEAD with the 472e815c record (as built exit 0, reasoned refusal); route filled in, bash/fish/zsh, then upgrade; wrong keys at keyed and `00000000` seats | Route byte-equal to FULL, issued with the same binding; wrong keys refused (xpub or witness) | SAFE (N-1, N-2, N-3) |
| (5) mixed refusal: source plus md route, double-quoted TEMPLATE | MIXED: every-fp and none forms, three shells, testnet and mainnet; liana template | All run; md1 accepted; same card | SAFE (M-1, M-2) |
| (6) parentage passphrase comparison plus kit-note rule | Reasoned (not built); read `parentage.rs` L368 to L384 (`!parent.has_passphrase()` gate) and `kits.rs` L2330 to L2336 | Text closes the typo-passphrase pass | SAFE (M-3) |
| (7) THEIR_KIT_SEAT_CHECKS always printed | `guard.rs` placeholder text; o3 checklist line | Printed | SAFE, as built |
| (8) `--keys` only where needed, "leaving `--keys` out…" | `kits.rs` `unverified_keys` L2697; `create.rs` L2947 | Present | SAFE, as built |
| (9) "; or leave the value out…" | `seating.rs` L1803 to L1850 | Present | SAFE, as built |
| (10) merged refusal order | `seat.rs` `untied_refusal` | Present | SAFE, as built |
| (11) md1 read first, `--against` after seating | `verify.rs` L712 to L725: `seat::run` before `check_against` | Holds | SAFE, as built |
| (12) sharing form without the own-card question | `history.rs` L1310 to L1332 | Holds | SAFE, as built |
| (13) plurals | `kits.rs` L3478, `member.rs` L730 | Present | SAFE, as built |
| (14) erratum test wording | `jf8_pr64.rs` L793 (bob2) | Present | SAFE |

Cleanup: the probe test and its `all.rs` line were removed (`git status` clean apart from this report). The target dir and scratch files were deleted.
