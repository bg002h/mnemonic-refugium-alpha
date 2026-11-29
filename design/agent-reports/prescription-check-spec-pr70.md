C=2 I=0 M=4 N=1

# Prescription check, spec PR 70 (fold F: "Journeys round 8 build: final review A")

Worktree `mnemonic-refugium-presc70` at `e85efe53`. The `mr` binary was built
there (debug, opt-level 2). It implements PR 67/69 but not PR 70, so each PR 70
text was built from the spec's words. The md route was built with
`mr_codec::upgrade::md_route`, the function the Build impact names, with the
fills PR 70 prescribes. TEMPLATE and the placeholders were filled as a user
would fill them, from `md inspect`.

Every route was run through md-cli 0.20.3 (`/scratch/cache/ci-tools/bin/md`)
under sh, bash (`--norc --noprofile`), zsh (`-f`) and fish (`--no-config`), via
`jf8_e_pr69::run_md_encode`. It asserts rc 0 in each shell and agreement with
the in-process model. The item 1 route was also run by hand in bash, zsh and
fish, and gave identical strings. The rerun used each re-encoded md1 with the
current `mr upgrade`. In every rerun, no PR 70 text could refuse the input,
so the current build stands in for the PR 70 build.

The probes were a throwaway test file and a one-line `all.rs` registration.
Both are removed and `all.rs` is restored. The target dir is deleted.

## Critical

### C-1. Check (f)'s md1 forms: in the guardrail's own case, branch 1 re-encodes a hot child on a cold seat into an issued card

**Spec.** §7 `create` check (f), L15899-L15942. This covers the keyed-hot form at
L15900-L15915 (items (9) and (11)) and the unkeyed-hot branch at L15918-L15928
(item (12)).

**Who uses it.** Item 7 (check (f)'s two-branch forms, with the guardrail kept).

**What the spec assumes.** The guardrail stays only "where the records give a
key at seat @<j>'s path and it is the md1's key for @<j>" (r269 I-2).

**Why that tie almost never exists.** Records can only be at the four account
paths (`m/86'|84'|49'|44'/coin'/0'`), the hot seat's path and `--hot-on` paths.
`hotrecord::check_paths` refuses any other path: "a path the record does not
use". So a cold seat at its own BIP-48 path (the normal case) never gets the
tie. Instead the two-branch form is printed, and its only discriminator is
"if seat @<j>'s signer shows another master fingerprint".

**Scenario: the BIP-85 temporary-seed mix-up.** The child was loaded to export
the hot records, then Bob's cold key was exported from the same device. The md1
therefore keys cold @1 with the child's key at `m/48'/1'/1'/2'` and declares G
(`0b99c50a`) there. The user runs `upgrade` from the child's records (the four
accounts plus the hot path, the `pr45_build::up_record` shape).

**PR 70's text.** It prints "seat @1: the md1 card declares master fingerprint
0b99c50a for it, which the records of hot child … carry …: if seat @1's signer
shows another master fingerprint, the md1 was encoded with a wrong one for seat
@1: re-encode it, giving seat @1 … (FP_1) …".

**Following it.**
1. The user asks seat @1's holder, Bob. Bob's signer shows `bb5fc9ca`, so they
   take branch 1 with FP_1 = `bb5fc9ca`.
2. The route runs in all four shells.
3. The rerun **exits 0**. The card declares `bb5fc9ca` for the child's key at @1.
   Bob's kit plate is minted with the child's xpub. There is no guardrail text.

The run was repeated with the hot seat unkeyed: the record route, with a
witness of the true wallet. It also **exits 0**.

**What catches it, and when.** Only a later `mr verify --seeds <B>`: "seat 1:
the card carries its xpub and seed 1 derives another". By then the hot device
can spend the cold branch. That is risk (7), the exact hazard the guardrail's
"move this md1's funds with `create`" exists for.

**Why the branch test fails.** "Seat @j's signer" is read as the believed
holder's device, and the test cannot tell a mistyped fingerprint from a
wrong key. A fingerprint check cannot prove a key.

**Fix.** Make branch 1 bind the key, not just the fingerprint: "…re-encode it,
giving seat @<j> the master fingerprint its signer shows (FP_<j>), and give
seat @<j>'s key as the record that signer exports at <path>, `@<j>=`, in the
rerun". At a keyed seat, `upgrade`'s xpub check then refuses a mix-up ("the
md1 card carries this seat's xpub, and <key> is another key"). That refusal
should name the guardrail when the run holds the hot child's records. At an
unkeyed seat the witness already ties the key.

### C-2. The letter refusal's md1 form: branch 1 launders a key mix-up into a wrong card

**Spec.** §5c *Checking the letters at `create`*, L12470-L12483 (item (8)).

**Who uses it.** Item 6, and the letter check generally.

**Scenario.** Bob's key was exported from Alice's device at @1's path. So the
md1 keys @1 with seed A's key at `m/48'/1'/1'/2'` and honestly declares A's
fingerprint `472e815c` at both seats. It is fully keyed, the input is
`--seat-map A,B`, and no seeds are given.

**Before PR 70.** The current build prints "equal master fingerprints need one
letter". Following it gives an accurate card: one seed at two seats.

**PR 70's text.** "…if their signers show different master fingerprints, the
md1 was encoded with a wrong one: re-encode it, giving each of the two seats the
master fingerprint its signer shows (FP_0, FP_1) …".

**Following it.** Alice's and Bob's signers do show different fingerprints. The
route runs with FP_0 = `472e815c` and FP_1 = `bb5fc9ca`. The rerun **exits 0**,
and the card declares `bb5fc9ca` for seed A's key. A later `verify --seeds <B>`
refuses ("the card carries its xpub and seed 1 derives another").

**Why it gets through.** A keyed seat with no seed and no binding is checked by
nothing (§7 `upgrade` L20250, r262 M-1).

**Note.** The root and the fix are the same as C-1. It is a separate text and a
separate scenario.

The same exposure exists in principle in item (5)'s FP_<i> (`SeedKeyOtherPath`),
but only for an md1 key made from seed A at a path other than the one declared
(see M-4).

## Important

None.

## Minor / Nit (filed, not fixed)

- **M-1 (items 1 and 2: a wrong seed and its own record at an unkeyed seat).**
  In a probe, a wrong seed of letter B was bound with its own record. The I-2
  text's branch 1 fits it ("the signer" shows FX). Re-encoding the md1 with FX
  is caught by the witness, which runs after `create_letters` (`create.rs` L2736,
  after L2377). But the witness text's remedy is "a new md1 card or `create` on
  a new account", which moves funds for a wrong binding. Caught, but
  misleading. The I-1 text can give the same wrong F where that record is
  rewritten with <C>.
- **M-2 (item 5: "bind it `@<j>=`", as built and kept by PR 70).** Two unkeyed
  seats at one path, the md1's fingerprints swapped, the bindings and seat map
  right. On the owner-heir template the witness refuses the rebind. On
  `wsh(sortedmulti(2,@0,@1))` the rebind **issues** a card whose letters
  contradict its keys (@0 letter A with B's key). `verify --seeds` catches it
  ("card letter A for seat 0 is wrong … re-engrave before any deposit"), and
  `upgrade` prints "letter A typed, not checked … run `mr verify` before the
  first deposit". There is no branch swap, since the script is the same.
  Out-of-order templates do not arise in `upgrade`: md 0.20.3 renumbers the
  template on encode (`pk(@1…),pkh(@0…)` is stored as `@0`-first), so the
  route's `@i` and `upgrade`'s stored numbering agree.
- **M-3 (item 6: `00000000` not compared).** In the run with a `[00000000/…]`
  record at @0 (truly seed A), `--accept-typed-letter @0` and `--seat-map B,B`,
  the current build refuses ("two different seeds with letter B"). PR 70 lets it
  pass. That trades a Q38-violating false refusal (when @0 really is seed B) for
  a missed wrong letter. The pass needs explicit consent, and the "typed, not
  checked" line plus `verify --seeds` catch it.
- **M-4 (item 3, `SeedKeyOtherPath` branch 1).** It has the same structure as
  C-1 and C-2: FP_<i> comes from the believed holder's signer at a keyed seat
  with no binding. A mix-up survives it only when the md1's @<i> key is seed A's
  at an undeclared path, which is implausible. It takes the same fix.
- **N-1.** The build-impact test "an md1 whose keyed cold seat is the hot
  child's key at that path, a record run, refused with the guardrail" (r269 I-2)
  can only be built with a cold seat at a path the records carry, for example
  a shared path with the hot seat. The row should say so, or it will be built
  on the only geometry where the guardrail still fires.

## Table

| Text | How followed | Result | Verdict |
|---|---|---|---|
| (1) I-1 seed refusal, keyed (DEAD + seed @0, no binding) | route F=472e815c @0, bb5fc9ca @1; md 0.20.3 in sh/bash/zsh/fish; rerun same seed | md1 = FULL byte for byte; issued; card 472e815c; `verify --seeds` passes | SAFE |
| (1) seed given with a passphrase | F = bb68a9fd (the seed's fingerprint with the passphrase) | issued, card bb68a9fd, what the signer with the passphrase shows | SAFE |
| (1) two seeds, keyed swap | route F per seed | issued | SAFE |
| (1) unkeyed @1, record rewritten deadbeef, seed @1 | route plus ending (the record as exported) | issued, card bb5fc9ca; route without the ending gives the I-2 branch, then copied-wrong | SAFE |
| (1) F from a wrong seed of the letter | keyed: impossible (the seed must derive the md1 xpub); unkeyed: wrong seed's own record | witness refuses, with a move-funds remedy | M-1 |
| (2) I-2, U1 / U2 (deadbeef at unkeyed @1) | route F=bb5fc9ca @1, true record kept | issued both | SAFE |
| (2) swap text (keyed @0, unkeyed @1, shared path, swapped) | F=bb5fc9ca @1, FP_0=472e815c from A's signer | issued | SAFE |
| (2) swap text, record copied wrong, branch 1 wrongly | re-encode FA at both | letter refusal (item 8), loops back | SAFE |
| (3) SeedKeyOtherPath, swap and copy, seed A only | branch 1, FP_1 = bb5fc9ca from B's record | issued both; branch 2 prints no command | SAFE (M-4) |
| (4) keyed hot seat, md1 wrong F, `--hot-child` | route G=0b99c50a | issued with the same `--hot-child` inputs | SAFE |
| (4) keyed hot, from records, md1 wrong | branch 1 G from records | issued | SAFE |
| (4) keyed hot, records mistyped, md1 right | branch 2, records exported again | issued | SAFE |
| (4) unkeyed hot, re-encode branch | the witness and (0, 0) proof check the child's key | a wrong child is still refused | SAFE |
| (5) unkeyed "bind it `@j=`" | owner-heir rebind / sortedmulti rebind | witness refuses / issued, `verify` catches the letters | SAFE / M-2 |
| (6) letter check skips 00000000 (create, consent, B,B) | reasoning (current build refuses) | passes with consent; `verify` catches | M-3 |
| (6) item (8) letter md1 form, key mix-up | branch 1, FP_0/FP_1 from the believed holders' signers | **exit 0, wrong card** | **DEFECT C-2** |
| (7) check (f) keyed-hot form, child on cold @1 | branch 1, FP_1 from Bob's signer | **exit 0, wrong card, guardrail bypassed** | **DEFECT C-1** |
| (7) check (f) unkeyed-hot branch, same md1 | branch 1, FP_1 from Bob's signer | **exit 0, wrong card** | **DEFECT C-1** |
| (7) check (f), G copied or swapped (r268/r270 cases) | branch 1 with FP_1 = the true holder's | issued (the spec's intended path) | SAFE |
