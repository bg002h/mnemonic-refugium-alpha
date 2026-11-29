# Whole-diff review, JF8 final, reviewer A, round 2 (code correctness and advice lens)

- Branch: `claude/project-thread-o0042a`, head `36f0d122`.
- Diff: `origin/master...HEAD`, focused on `d8d97828..HEAD -- crates`. That range is the spec PR 70 and PR 71 build: the refusals only, under the owner's "Simplify first" ruling.
- Normative text: `design/SPEC_refugium_mr1.md` on master `cac9fa0b`, which includes PRs 70 and 71.
- Scope rule: Critical and Important only.
- Not reported: missing PR 70/71 remedy texts, which are `superseded-by-fold-H` by the ruling.

## Counts

- Critical: 0
- Important: 1

## How this was checked

**Code read.** I read every source hunk of `d8d97828..HEAD`:
- `uprun::seed_check`;
- its call in `create.rs` `run_numbered`;
- `CreateLetters::by_seed`;
- the `00000000` skip in `create_letters`' letter loop;
- `Error::SeedDisprovesMd1Fingerprint`.

I also re-read the advice texts that `upgrade` still prints and that lead to a rerun:
- the `Md1FingerprintsMixed` refusal and `upgrade::md_route`;
- the keyed-seat binding refusal (`uprun.rs` L269-L306);
- `check_satisfies_in`'s "bind it `@j=`";
- `SeedKeyOtherPath`'s two causes;
- check (f) in `hotrecord.rs`.

**Build and probes.**
- Built `mr` with `cargo build --locked -p mr-cli` (dev profile, `target/` in the repo, not under `/tmp`).
- md, mk and ms are **not installed** on this host, so no md or mk command was run. The re-encoded md1s below were built in-process, through the fixtures' `md1_with`, exactly as `md encode` would build them with the printed `--key`/`--fingerprint` values.
- `cargo-nextest` is not installed here, so the probes ran with `cargo test --test cli_tests`.
- The probes ran in a scratch worktree at `/home/claude/mr-a2-probe`, off `/tmp`, using the `jf8_e_pr69` and `jf8_f_pr70` fixtures. The worktree has been removed and nothing was committed.

## Critical

None.

## Important

### I-1. The mixed-md1 refusal's printed route, followed literally at a keyed seat whose key is mixed up, issues a card declaring the believed holder's fingerprint for another seed's key, exit 0

**Where.**
- `crates/mr-codec/src/upgrade.rs:331-357`: `admit`'s mixed refusal and its `gloss`: "FP_<i> seat @<i>'s master fingerprint, from its device record's `[fingerprint/…]`".
- `crates/mr-codec/src/upgrade.rs:378-401`: `md_route`, which prints `--key @i=<md1's xpub>` for each keyed seat.
- `crates/mr-codec/src/error.rs:3392-3401`: `Md1FingerprintsMixed`.
- On the rerun, nothing checks a keyed seat that has no seed and no binding (`crates/mr-cli/src/create/uprun.rs` `seat_keys`; r262 M-1).

**Failure scenario (run, real binary).** The fixture is FULL (owner-heir, both seats keyed). Its @1 key is seed A's key at @1's path `m/48'/1'/1'/2'`: Bob's key was exported from Alice's device, the PR 70 check's C-2 mix-up. The Fingerprints TLV declares `472e815c` at @0 and nothing at @1 (a mixed md1). The user gives `--seat-map A,B` and no seeds.

1. `mr upgrade` refuses with `Md1FingerprintsMixed`. The text prints `md encode "TEMPLATE" --key @0=tpub…ZRs --fingerprint @0=472e815c --key @1=tpub…xtmR --fingerprint @1=FP_1 --network testnet`, with FP_1 "seat @1's master fingerprint, from its device record's `[fingerprint/…]`". (P1a)
2. Followed literally: seat @1 is Bob's, and Bob's device record carries `bb5fc9ca`. The re-encoded md1 keeps the md1's @1 xpub, which is seed A's, and declares `bb5fc9ca`.
3. The same `upgrade` rerun, which is all the text asks for, **exits 0** (P1b):
   - set id `e5a77b880dfd11e7`;
   - role table `@1: letter B, fingerprint bb5fc9ca`, pubkey `0392cbd3…` (seed A's key);
   - the "from now on" `--keys` line prints `@1=[bb5fc9ca/48'/1'/1'/2']<seed A's xpub>`.
4. The card declares Bob's fingerprint for Alice's key. Alice's seed alone controls both branches, and Bob's signer will never sign seat @1. Nothing on the card or in the run says so; only a later `mr verify` with Bob's seed would show it.

**Why this is the "known residue", and why it is not acceptable as stated.**
- The build report (`jf8-F-build.md`, "Known residue") accepts the re-encoded-md1-without-`@j=` case because "No printed text now leads there". That holds for C-1 and C-2 on a fully declared md1, since no remedy text is printed for them any more.
- It does not hold for the mixed md1. The PR 69 mixed refusal's route, built before the ruling and still printed, leads straight there.
- This is spec PR 71 item (6) / review r272 I-1, "the same md1 whose key for @1 is seed A's, followed with seed B's record". PR 71 closed it with a binding sentence, and that sentence was marked `superseded-by-fold-H` and not built.
- So I am not reporting a missing remedy text. I am reporting a text `mr` still prints that, followed literally, gives a wrong card with exit 0.
- A plain typo in FP_<i> at any keyed seat that has no seed and no binding also issues silently. That is the r262 M-1 class, and it is less important than a literal follow-through.

**The "with none" branch of the same text is safe** (P5, the same mix-up md1 re-encoded without the TLV):
- no inputs: refused, "seat 0: no master fingerprint known: give its device record or seed, …";
- Bob's record bound `@1=`: refused, "`@1`: the md1 card carries this seat's xpub, and record 1 is another key";
- seed B alone: refused, "derives no seat's key".

Only the FP_<i> branch skips the evidence step.

**Proposed fix** (smallest, in keeping with "Simplify first"). Choose one:
- (a) In `admit`, where a seat the TLV leaves out is one the md1 keys, drop the FP_<i> branch. Point to the "with none" form only: re-encode without `--fingerprint`, and `upgrade` then takes each fingerprint from the given records and seeds. Leave the route for unkeyed left-out seats, where the binding check and the witness already tie the key.
- (b) Reduce `Md1FingerprintsMixed` to a plain refusal now: name the seats and the reason, with no route. Fold H's procedure will carry the binding.

Either way, add a row with this fixture: the mixed md1 refused; then the FP_1=`bb5fc9ca` re-encode rerun shows that the printed text no longer leads there. If fold H's spec edit is preferred over a build-side text cut, then this PR should not leave draft with the FP_<i> branch printed for a keyed seat.

## Judgement on the known residue (C-1 / C-2 re-encoded, no `@j=`, fully declared md1)

**Not blocking. Acceptable pending fold H**, once I-1 is fixed. My reasons:
- (i) No text `mr` prints at this head leads there. I checked every `md_route` caller (two of them) and every "re-encode" text:
  - Check (f) prints the guardrail or "load the child". It gives no route.
  - The letter refusal and `SeedKeyOtherPath` (md1 form) print no route.
  - The keyed-seat binding route (`uprun.rs` L289-L304) fires only when the binding is the md1's own xpub (`same_key`). Its "if it is not, the record was copied wrong" branch leads to the holder's true record, which the xpub check then refuses ("is another key").
- (ii) To reach it, the user must re-author the md1's declared fingerprint on their own initiative, with no evidence given to `mr`. A keyed seat with no seed and no binding is trusted from the md1 by design (r262 M-1). `mr` cannot distinguish this from a correct md1 without new inputs.
- (iii) The C-1 shape as exported, with G at the cold seat, is refused by check (f). A derived-child run of C-1, as exported or re-encoded with `bb5fc9ca`, was refused here (P4) before any card.
- (iv) Fold H's procedure states the binding.

## Checked and sound

- **`seed_check`** (`uprun.rs:387-410`):
  - It indexes `by_seed` in stored numbering, the same as `seats`, `md1.fingerprint(i)` and `hot_seat`.
  - It skips `00000000` on either side, an equal fingerprint, the hot seat, and BIP-85 children, which are filtered in `by_seed` via `child_of()`.
  - It is the only `upgrade` path to `create_letters` (`create.rs:2377`). The prepass at L2238 issues nothing.
  - It runs before any card line.
  - A passphrase seed is compared with its passphrase fingerprint and never echoed.
  - The warning `create_letters` also pushes ("the declared fingerprint was mistyped") is printed beside the refusal and does not mislead.
- **Wrong refusals.** I found no case where a correct input is now refused. A seed derives a seat's key only at the md1's path from its master, so its master fingerprint is the one that seat's origin must declare. A key whose origin is not the master does not derive the seat's key and is not compared.
- **The round 1 I-1 inputs.**
  - The DEAD seed, keyed or unkeyed, and the rewritten-record-beside-seed case (U3) are now refused. The rows `jf8_f_pr70_1_*` pin this.
  - Round 1's I-2 dead end (U1, U2) remains, as superseded text: a refusal with no wrong card.
- **The `00000000` letter rule** (`seating.rs:5463-5470`). It follows §9 Q38 and spec PR 70 (1) r269 I-1 in `create` and `upgrade`. A seat's `00000000` replaced by its seed's fingerprint is compared as the real one. Real equal fingerprints under two letters are still refused. The guard row passes.
- **Unkeyed-seat texts that lead to a rerun.**
  - "bind it `@j=`" and `SeedKeyOtherPath`'s non-md1 form ("export the key at <path> again"): at an unkeyed seat, `UpgradeNoWitness` makes the witness mandatory, so a wrong key bound there is caught by the witness.
  - Where "bind it" names a keyed seat, a wrong key is caught by the xpub check.
  - I found no wrong card through these texts.

## Probe table (real `mr` binary; md, mk, ms not installed)

| Probe | Input | Result |
|---|---|---|
| P1a | mixed md1, @1 keyed with seed A's key, no FP_1 | refused, prints the md route with `--fingerprint @1=FP_1` |
| P1b | P1a's route followed, FP_1 `bb5fc9ca` from Bob's record, same rerun (`--seat-map A,B`) | **exit 0, card declares `bb5fc9ca` for seed A's key** (I-1) |
| P1c | as P1b, default seat map | refused (role letter A, two fingerprints) |
| P2a/b | honest mixed md1, route followed with Bob's FP | refused, then issued correctly |
| P4 | derived child 24/0 of A on cold @1, FP_1 G or `bb5fc9ca` | refused before any card |
| P5a-d | P1's md1 re-encoded with no TLV: no inputs / Bob's record / seed B | each refused (the "none" branch is safe) |
