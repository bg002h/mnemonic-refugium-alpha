# Whole-diff review, JF8 final, reviewer A (code correctness and advice lens)

Branch `claude/project-thread-o0042a`, head `d8d97828`. Diff `origin/master...HEAD`, with the focus on `346587bd..HEAD` (spec PR 67 and PR 69 build: `50d8f5a9` and its records). Normative text: `design/SPEC_refugium_mr1.md` at head.

Scope rule (owner): Critical and Important only. Minors and Nits are not reported.

## Counts

- Critical: 0
- Important: 2 (both are spec-first: the build does what the spec says, and the spec text has the gap)

## How this was checked

- I read every source hunk of `346587bd..HEAD`: `upgrade.rs` (`admit`'s mixed refusal, `md_route`), `uprun.rs` (the "has no key" forms, the keyed-seat fingerprint refusal), `plates.rs` (`check_satisfies_in`'s `zero_remedy`), `seating.rs` (`create_letters`' `00000000` rule, the consent texts, `zero_record_keys`), `kits.rs` (`unverified_keys`, the own-seat line, `bag_step`'s FP and stub, `closing_zero_seats`, `zero_seats_of`, the re-mint consents), `guard.rs`, `error.rs` (`Md1FingerprintsMixed`, the `word1` and `tail` fields, `hot_parent_check`, the hot seat's plate), `current.rs`, `handout.rs`, `seat.rs` (the rerun tail for every verb), `parentage.rs` and `create.rs`.
- I built `mr` (`cargo build --locked -p mr-cli`, debug, `target/` in the repo, not under `/tmp`). md-cli, mk-cli and ms-cli are **not installed** on this host, so I ran no md or mk command through the real tools. The md and mk steps below are taken from the in-process models and from the build report's record of md-cli 0.20.3 and mk-cli 0.13.0 runs.
- I ran my own scenarios through the real binary: a temporary probe test, in a scratch worktree off `/tmp` that has since been removed, built with the fixtures of `jf8_e_pr69.rs`. Nothing was committed and the main working tree is unchanged.
- Each new or changed advice text was followed in every case it can reach (the "Advice followed" section below). In two places the advice either stops with no remedy, or the run issues a card that `mr`'s own `verify` then refuses. Both places come from the fingerprint comparisons that PR 69 (4) built for keyed seats only.

## Critical

None.

## Important

### I-1. `upgrade` issues, exit 0, a card whose declared fingerprint a given seed disproves; `mr verify` then refuses that card

**Where.**
- `crates/mr-codec/src/seating.rs:5245-5256`: the `upgrade` branch only warns, "typed @j: master fingerprint F is declared for its key (the md1's, or its key record's), but seed n, which derives that key, has FP: the declared fingerprint was mistyped; signers match keys by master fingerprint". The warning gives no remedy.
- `crates/mr-cli/src/create.rs:2432-2436`: `card_fps` keeps the md1's fingerprint.
- `crates/mr-cli/src/create/uprun.rs:269-306`: the new keyed-seat refusal covers a *binding* only.
- Spec: §5c *A seed that disproves a declared fingerprint*, L10356-L10358 ("and `upgrade` [warns] when the md1's or a record's declared fingerprint differs from the seed's").

**Failure scenario (run).** Take the DEAD fixture of `jf8_e_pr69.rs`: FULL re-encoded with `--fingerprint @0=deadbeef`, so seat @0's true master fingerprint is `472e815c`.

- With seat @0's true record bound, PR 69 (4) refuses the run and prints the md route, as intended.
- Run the same `upgrade` with seat @0's **seed** in `--seeds` and no binding:
  - The run exits 0 with the warning above. Set id `c3e6d0c6…`, digest `b8ada3c4…`.
  - The card declares `deadbeef` for @0.
  - The "from now on" `--keys` line prints `@0=[deadbeef/48'/1'/0'/2']…`.
  - Bob's kit plate line prints `mk encode … --origin-fingerprint deadbeef …`.
- `mr verify <that card> --network testnet --seeds <seed 0>` refuses: "seat @0: seed 1 derives its key, but its master fingerprint is 472e815c, not the deadbeef declared for it: … signers … would refuse this policy or not sign: re-mint the card and plates … before any deposit".
- `mr verify … --keys @0=<true record>` refuses too: "carries fingerprint 472e815c, but the card declares deadbeef".

The same holds at an **unkeyed** seat: the md1 declares `deadbeef` for @1, and the user binds the record written `[deadbeef/…]` with @1's seed given. The run exits 0 with the same warning, on a wrong card.

So `mr` holds proof that the declared fingerprint is wrong (a seed that derives the seat's key), yet it issues the card, prints kit plate commands that mint plates with the wrong fingerprint, and leaves the fix to a later `verify`. This is the class that spec PR 69 (4) / prescription check of PR 67 I-4 closed for a record: "issued a card declaring the wrong one, exit 0, and every plate minted for that seat later fails". The seed form of that same input was left open. The PR 69 (4) sibling sweep in `jf8-E-build.md` ruled out only `create` and the read verbs, not `upgrade`'s seed path.

Advice-wise, the warning names no remedy. The remedy `verify` gives later ("re-mint … with the seat's key record [472e815c/…]") does reach PR 69 (4)'s refusal and its md route, so there is no loop. But it arrives only after a wrong card and its kit plates have been made.

**Proposed fix (spec first).**
- In §5c and §7 `upgrade`: when a given seed derives a seat's key and its master fingerprint differs from the md1's declared fingerprint (not `00000000`), `upgrade` **refuses** before printing anything, keyed or unkeyed seat alike.
- Use PR 69 (4)'s tail, with "this seed has F" in place of "this key carries F": "the md1 was encoded with a wrong one … re-encode it, giving F for seat @i and every other seat its declared fingerprint: <md route>".
- Here the seed proves F, so the "copied wrong" branch drops.
- In the build: refuse in `create_letters` when `inputs.upgrade`, where it now warns, or in `uprun::seat_keys` once the letters are known. Route through `upgrade::md_route` with `fps[i] = F`.
- Add a row that runs the printed route and re-issues with the same seed.

### I-2. At an unkeyed seat, the binding refusal for a non-`00000000` fingerprint mismatch names no remedy, though the mixed-md1 route relies on it to catch a mistyped FP_i

**Where.**
- `crates/mr-codec/src/plates.rs:1146-1153`: `check_satisfies_in` adds a `tail` only when the slot declares `00000000`.
- `crates/mr-cli/src/create/uprun.rs:257`: the call for every unkeyed seat.
- Spec: §5c's mixed-md1 text L13892 ("a wrong fingerprint given there is refused at the seat's binding, §7 `upgrade`"), and §7 `upgrade` *Keys* L19818-L19826, which gives a tail for `00000000` and for keyed seats only.

**Failure scenario (run).**
1. A user meets the new `Md1FingerprintsMixed` refusal. Its route asks them to type each missing seat's FP_i "from its device record's `[fingerprint/…]`".
2. A one-character slip at an **unkeyed** seat gives an md1 that declares, for example, `deadbeef` for @1.
3. `upgrade` with @1's true record bound then refuses, ending: `` mr: `@1=record 2`: its key does not satisfy seat @1 (the card declares fingerprint deadbeef for it) ``. Probe U1, exit 1.
4. Adding @1's seed changes nothing (U2: the same text).

The text names no remedy and does not say that the md1 is the source: it says "the card", and no card exists yet. The user's record matches their signer, so they cannot tell from this text how to proceed. The one input that "satisfies" it, the record rewritten with `deadbeef`, issues a wrong card, exit 0 (I-1's unkeyed case; with no seed given, not even a warning). The keyed-seat form of the same mismatch got the full tail and md route in PR 69 (4). The unkeyed form, the one the mixed route's own fallback depends on, is a dead end.

**Proposed fix (spec first).**
- In §7 `upgrade`, give the unkeyed-seat binding refusal, at a seat the md1 declares C for (not `00000000`) and whose key carries F (present, not `00000000`, path the seat's), PR 69 (4)'s tail.
- Name the md1 as the source: "(the md1 card declares fingerprint C for it, and this key carries F): if F is the master fingerprint seat @i's signer shows, the md1 was encoded with a wrong one: re-encode it, giving F for seat @i and every other seat its declared fingerprint: <md route>; if it is not, the record was copied wrong: give it as the signer exports it".
- In the build: in `check_satisfies_in` with `zero_remedy` (the `upgrade` path), when the path matches and both fingerprints are real and differ, build that tail with `upgrade::md_route`. This needs the md1's keyed xpubs and network, so pass them in or build the tail in `uprun.rs` around the call at L257.
- Add a row that follows the route after a typo'd FP_i and issues.

## Checked and sound

- **The mixed-md1 refusal** (`upgrade.rs:331-358`). It is only in `admit`. `parentage.rs`'s `--against` reads a refused md1 as keying no seat; I found no live input that reaches that, since no card can now be minted from a mixed md1.
- **`md_route`'s quoting.** TEMPLATE is double-quoted, and miniscript templates hold no `$`, `` ` ``, `\` or `!`. md's network word is used (`mainnet` for main). No `--key` is printed for an unkeyed seat. FP_i is a placeholder only where the TLV leaves the seat out. The "none" form leads to `upgrade` adding the TLV. Without a keyed seat's record it refuses with "seat i: no master fingerprint known: give its device record or seed, …", which is runnable and does not loop.
- **The keyed-seat refusal** (`uprun.rs:269-306`):
  - It skips `00000000` on either side, a key with no fingerprint, an equal fingerprint, and a different xpub (refused by the xpub check below), and it excludes the hot seat.
  - Following the route converges: a second wrong seat is refused next with the first one already fixed.
  - Probe S1: an unbound key is refused earlier with "upgrade takes every key as `@i=KEY`", so a bare record cannot get past this refusal.
  - Probe S3: a real-fingerprint mk1 plate bound there gets the same refusal and route.
- **`00000000` seats.**
  - "has no key" names the `[00000000/<path>]XPUB` record.
  - The binding remedy for it was probed (S4: real record plus seed at Z1's @1). It is refused with the `00000000` form, which issues once followed (build row).
  - The typed-letter refusal at such a seat (S5) names the seed or `--accept-typed-letter @1`, not `--word1`, and does not loop.
  - The `create` `00000000` warning is skipped at an md1-declared `00000000` seat.
  - The re-mint consent is listed exactly where `create_letters` would refuse a re-mint without the seed. `needs_consent` matches `zero_unkeyed`, and it is in stored numbering for `upgrade`.
- **The rerun tail for every verb** (`seat.rs`). `network_note` is printed by `seat::run` for `verify`, `member` (both forms) and `address`. Every stripped note and refusal goes to stderr beside it, and `Report` prints warnings on a failing run too, so nothing loses the rerun instruction.
- **The parentage comparison for a passphrase parent.** It is built as the spec words it. The warning stays conditional, and the "do not add it" line is tied to it.
- **The bag step.** The stub is filled from `kc.stub`. Only `create.rs` builds a CLI `KitCard`. The corpus path has no sealed heir, and the vectors are unchanged per the build report. FP is the card's fingerprint for each creator seat, `00000000` included.
- **Error wiring.** `Md1FingerprintsMixed` and the new `tail`/`word1` fields are wired: `m9_guard` `every_error`, and `rule_on_card` carries `tail`.
- **`within_scan_refusal`**: every non-"less than" N it prints can be given back to `--min-lead`, and "none" still covers N ≤ 0.
- **The test fallback.** `run_md_encode` fails a row when md-cli and the model disagree, and `MR_REQUIRE_TOOLS` and `MR_REQUIRE_SHELLS` turn a missing tool or shell into a failure. CI does not set `MR_REQUIRE_TOOLS` and has no md-cli, so CI runs the model only. That was accepted with the fold of round r1 B I-1, and the build report records real md-cli 0.20.3 runs. I found no row where the model accepts a command that the spec says md refuses.

## Advice followed (probe runs, real `mr` binary; md and mk not installed)

| Probe | Input | Result |
|---|---|---|
| S1 | DEAD, true record unbound | refused, "upgrade takes every key as `@i=KEY`" (correct) |
| S2 | DEAD, seat @0's seed, no binding | **exit 0, card declares deadbeef** (I-1) |
| V2 | `verify` S2's card with seed 0 | refused, "re-mint … before any deposit" (I-1) |
| V3 | `verify` S2's card with the true record | refused, "conflicting fingerprint" (I-1) |
| S3 | DEAD, real mk1 plate bound | refused with the PR 69 (4) tail and md route (correct) |
| S4 | Z1, @1 real record and seed | refused with the `00000000` remedy (correct) |
| S5 | Z1, `00000000` record, no seed | typed-letter refusal, seed or consent (correct) |
| U1 | md1 declares deadbeef at unkeyed @1, true record | **refused, no remedy** (I-2) |
| U2 | U1 plus @1's seed | same dead end (I-2) |
| U3 | U1, record rewritten `[deadbeef/…]`, seed | **exit 0, wrong card, warning only** (I-1) |

I could not run any md or mk command here (the tools are not installed).
