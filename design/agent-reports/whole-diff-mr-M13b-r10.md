# Whole-diff review r10: M13b `mr upgrade`, the r9 fold (`58c1d53..4cd501a`, toolkit `d65bb12`)

## Verdict: RED

**0 Critical, 1 Important.** There are also 2 Minor findings and 1 Nit.

**The fold is correct as far as it goes.** r9 I-1 (P7, the TLV-keyed mirror md1, and P8, swapped bound keys), r9 m-1 and r9 n-1 are fixed. So is the implementer's extra fix: undecided keys are no longer trusted on another payload. Every mutation of those fixes fails a row. The full workspace passes: 1,652 passed, 0 failed. The TRACE recount is exact.

**The Important finding is the residual the implementer left open.** It is the same class as r6–r9 I-1. Two inputs are byte-identical: the user giving their own md1 back, and the mirror wallet's card. The build assumes "this is the md1 being upgraded" and issues the card. The no-override refusals in §7 (collision) and §5c (hot/cold guardrail) are skipped. §7 `upgrade` says instead that "**Upgrade works only when it is unambiguous, and refuses otherwise** … never a guess".

## Critical

None.

## Important

### I-1 (r10): a keyless, fingerprint-less md1 given back with its keys unbound at a shared path is set aside, though it is byte for byte the mirror wallet's card with the hot child on a cold seat

**Where.**
- `crates/mr-cli/src/create/sibling.rs:612-635` (`upgraded_md1`):
  - `same_payload` (L619) holds, because a keyless md1 with no Fingerprints TLV is only template plus paths.
  - `keys_agree` (L643-675) compares the undecided keys as a multiset, so it is true for any permutation of them.
  - L623 lets undecided keys through because `same_payload` holds.
  - The result is `Upgraded::Is`.
- `create.rs:1433` drops the card before `collision_check` and before `md1_history` (L1498).
- E48 (6) documents this as open for the spec thread (`SPEC_ERRATA_mr_v0_1.md:3422`).
- A row asserts the current behaviour: `m13b_fold_r9.rs:176` `m13b_fold_r9_same_payload_unbound_set_aside`.

**Probe.** File deleted; copy at `/home/claude/scratch-m13b-r10/zz_probe_r10.rs`, output in `probe1.txt` and `probe3.txt`.
- **The run.** `upgrade` of the OH md1 with both seats at `m/48'/1'/7'/2'`, `md1_fps=false`, keyless.
- **The mirror wallet.** Same template and path. Its @0 is the heir's key and its @1 is hot child 24/0 of seed A. Its md1 is also keyless and fingerprint-less.
  - The test asserts `m.md1() == u.md1()`: the cards are byte-identical.
  - The mirror's records equal the upgraded md1's records, swapped.
- **Results:**

| Input | Hot seat | Flag | Outcome |
|---|---|---|---|
| Mirror's md1, its own keys unbound | @0 and @1 | `--sibling` and `--bundle-card` | **exit 0**: "md1 0aeaa2ea: it is the md1 card being upgraded, not its own sibling (§7): set aside"; card issued |
| Mirror's md1, keys bound `@0=`/`@1=` | @0 and @1 | both | refused "collides with md1 0aeaa2ea's seat @1", as the r9 fold intends |
| Mirror's md1, no keys | @0 and @1 | `--sibling` | SamePayload, set aside. Consistent with E47's no-evidence case: another md1 with no keys is also issued silently |

- **What the build would do without the set-aside.** I added an experimental early return for undecided keys and reverted it (`fixexp.txt`). The same input is then refused: "this card's seat @0 collides with md1 0aeaa2ea's seat @0 or @1 (the same xpub): one key on two cards …" (exit 1). `md1_forward` would also read the card.

**Classification: Important, the r6–r9 class.**
- **The evidence is in hand.** The hot child's key is among the card's keys, at a seat nothing identifies, on a card the build cannot tell from another wallet.
- **Every other card in this state is refused.** For any other md1 the build refuses ("fills one of md1 …'s seats", "collides … @0 or @1"). For an `mr1` card in the same position, the library refuses `HotChildSeatUndecided` ("… do not tell which: bind each with `@i=`").
- **Only the set-aside resolves the ambiguity by guessing**, and it guesses in favour of issuing. The note then says "it **is** the md1 card being upgraded" (`Is`), which claims more than the build knows.
- **The configuration is realistic.** It is the same mirror owner/heir family pattern as r9 I-1. Legacy md1s often have no Fingerprints TLV (upgrade adds one by default). Unbound records are the natural form at a shared path.
- **A collision-only variant of the same hole exists.** In a template where two **cold** seats share a path, a mirror that swaps them is another wallet sharing keys, and its §7 collision refusal is also skipped. This is the same root cause.

**Is "refuse until bound with `@i=`" the right fix? Yes, narrowed.**
- **The rule.** Do not set a card aside when an undecided group (keys filling ≥2 seats at one path) covers seats whose payload does not tell them apart: no declared fingerprint, or equal ones. Refuse it instead, preferably with a dedicated exit-1 text in the `HotChildSeatUndecided` style. For example: "`--sibling` md1 <prefix> has the md1's payload, but its keys at one origin path are unbound, so nothing tells it from another wallet with those keys in other seats: bind each with `@i=`, or leave the card out". The generic "collides … @0 or @1" text would confuse the genuine user.
- **Fingerprint-declaring md1s should stay set aside.** A mirror of such an md1 has a different Fingerprints TLV, so it is a different payload and is already read by the r9 fold.
- **What the blunt version (any undecided key) refuses** — three legitimate rows:
  - `m13b_fold_r4_shared_genuine_copy_set_aside` (its unbound, `fps=false` orders);
  - `m13b_fold_r5_zero_fingerprint_decides_nothing` (fingerprints declared, `00000000` records);
  - `m13b_fold_r9_same_payload_unbound_set_aside`.
- **The narrowed rule spares r5.** It refuses only:
  - r4's unbound `fps=false` orders;
  - the r9 `same_payload_unbound` row (to be inverted into a refusal row).
- **What the refused user loses: nothing.** The card is set aside and never listed anyway. Binding the keys with `@i=` (r4's bound orders stay green) or leaving the card out gives the same result.
- **Lockstep updates:** E48 (6) (drop the "stays open" paragraph), the manual `45-mr.md:469` ("given back, is set aside and not checked"), the TRACE rows, and a probe row for both hot seats @0 and @1 and both flags.

## Minor

### m-1 (r10): `guard_failure`'s `HotChildOnSiblingSeats` arm has no row

- **Mutation ME** removed `E::HotChildOnSiblingSeats` from the forward list (`hotrun.rs:158`). **0 tests fail** (`mut/ME_drop_sib_seats.txt`).
- **The gap.** No `mr-cli` row produces "fills one of set <id>'s seats …, none of them its hot seat" in `upgrade`; only the library row `mr-codec/tests/m13b_fold_r6.rs` covers the text. The plural `mr1` upgrade remedy is therefore unpinned.
- **Fix.** Add an upgrade row: an `mr1` sibling whose two cold seats share a path, its keys unbound, the hot child among them and the hot seat elsewhere. Expect the `UPGRADE_REMEDY` tail.

### m-2 (r10): the set-aside note claims identity it cannot know

For the I-1 input the note says "it is the md1 card being upgraded", the `Is` wording, although the build cannot tell this card from the mirror. This goes away with the I-1 fix. If the spec thread keeps the set-aside instead, the note should at least use the `SamePayload` wording ("nothing tells it apart").

## Nit

- **n-1 (r10, predates the fold; reachability not probed).** `HotOnNewerChild` and `HotOnSharesIndex` (`mr-codec/src/error.rs` L460 and L479) end "let the search take a new child". `upgrade` accepts `--hot-on` (`upgrade.rs:184`), and there the child is fixed. The remedy is therefore as wrong as the one r9 n-1 fixed. `guard_failure` covers only the four forward guardrail variants, so these pass through unchanged. If they are reachable in `upgrade`, give them the upgrade tail too.

## Status of the r9 findings

| Finding | Status | Evidence (mutations: tests failing) |
|---|---|---|
| r9 I-1: a mirror md1 set aside (TLV / bound) | **Fixed** | MA (identified keys compared as a multiset): `mirror_md1_tlv_refused` and `mirror_md1_bound_refused` fail |
| Implementer's extra fix: undecided keys on another payload | **Fixed** | MB (L623 removed): `bare_md1_unbound_not_set_aside` fails |
| r9 I-1 residual: keyless md1 + unbound keys | **Open → r10 I-1** | Probe P1: exit 0, set aside, at both hot seats and both flags |
| r9 m-1: matrix gaps M4, M5, M11, M12 | **Fixed** | M4 → `md1_holder_second`; M5 → `md1_holder_seat_0`; M11 and M12 → `md1_partial_fps_fill` |
| r9 n-1: upgrade remedy | **Fixed**, except the plural `mr1` arm, which has no row (m-1) | MC (no swap): `forward_md1`, `forward_mr1`, `upgrade_remedy`. MD (`Md1Seats`): `forward_md1`. MF (`SiblingSeat`): 2 tests. MG (`Md1Seat`): 2 tests. ME (`SiblingSeats`): **0** |

## Fresh-eyes pass over the set-aside, collision and guardrail family

Probes P2 and P3:
- **The same card twice** (`--sibling` and `--bundle-card`, both the genuine md1): both set aside, card issued. Correct.
- **A keyed copy plus a keyless copy:** both set aside (`Is`, `SamePayload`). Correct.
- **A keyed copy plus the TLV-keyed mirror:** the copy is set aside and the mirror refused (collision). Correct.
- **A fingerprint-declaring mirror (swapped Fingerprints TLV), keys unbound:** another payload; the keys are placed by fingerprint and refused (collision). Correct.
- **Hot seat @1** (with `--heir-holds-hot-path`): the TLV mirror and the bound mirror are refused; the I-1 residual reproduces. `keys_agree` is symmetric in seat.
- **No other route found.** The only gap is a `SamePayload` card whose undecided group the payload does not distinguish (I-1, including its cold-seat collision variant).

## Adversarial checks on the whole fold

- **`guard_failure`** (`hotrun.rs:153`):
  - It swaps only the tail, and only for `upgrade` and the four forward variants.
  - The head is `public_text` (`quiet_chars`) of library text with bounded public values: words, index, parent letter, set id or 8-hex md1 prefix, seats. The appended tail is a constant.
  - It exits 1 via `Failure::fail` (FAILURE). There is no new `Failure::usage`, so the exit-2 closed list is untouched.
  - Output goes through the existing `Failure` → `out.rs` path. No key text, user fingerprint or secret is printed.
  - The other guardrail refusals pass through unchanged. Their remedies are "bind each with `@i=`", or none for the reverse order. That is correct, apart from n-1.
- **Windows line endings.** The new texts are single lines, and `check()` normalises them.
- **Full suite.** `cargo test --locked --workspace` gives 1,652 passed, 0 failed (`/home/claude/scratch-m13b-r10/full.txt`). `cargo-nextest` is not installed on this box.
- **TRACE recount, by independent parse** (8-cell rows, escaped pipes, 13 RETIRED rows excluded):
  - Total **1,585**: D 95, P 370, W 66, O 299, F 196, V 192, A 367;
  - M13a 302 (P 117); M13b 160 (P 50, O 21, A 26);
  - no row name is duplicated;
  - every row matched by exact name against the run's passing tests: M13a 302/302, M13b 160/160.
- **E47, E48 (6), FOLLOWUPS e47/e48 and the manual `d65bb12`** agree with the code and with each other. The exception is the I-1 residual: E48 records it honestly as open, while the manual (L469) states the set-aside unconditionally.
- **Clean-up.**
  - The probe file and its `zz_probe_r10` fingerprints are removed. Stale `zz_probe_r8` and `zz_probe_r9` fingerprint files from earlier reviewers remain under `target/debug/.fingerprint/`.
  - The tracked tree is clean, with no `git status` output.
  - No background processes remain.
  - Mutation logs are in `/home/claude/scratch-m13b-r10/mut/`.

## For the spec thread

- **Equivalent inputs (I-1).** When the md1's own payload and its keys cannot be told from another wallet's identical card, the build reads §7's "refuses otherwise … never a guess" as: refuse until the keys are bound with `@i=`. This matches `HotChildSeatUndecided`. The spec should say so beside "The md1 being upgraded is not its own sibling".
- **The `upgrade` remedy (E48 (6)).** §5c quotes only `create`'s remedy text. The spec should carry the `upgrade` wording, and decide whether the `--hot-on` texts (n-1) follow it.
