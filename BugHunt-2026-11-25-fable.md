# Bug hunt 2026-11-25 (Fable): mnemonic-refugium

Report-only review of `mnemonic-refugium` at `25051a0`, part of a constellation-wide hunt across all 11 bg002h repositories. Nothing in this repository was changed by the hunt; this file is the only addition.

**How it was done.** Eight Fable reviewers each audited an area (one of them the boundaries between repositories), reproducing what they could with locally built binaries or scratch tests that were not committed. Three further Fable verifiers then tried to disprove every High and Medium finding (and several Low ones) and re-graded them. Grades below are the verifiers' final grades where they ran.

**Grades.** Critical: can lose funds or leak a seed in ordinary use. High: wrong wallet, addresses or keys, or secret exposure, plausible in normal use, or recovery broken. Medium: needs an unusual but realistic input, or fails in a way a careful user might not notice. Low: fails closed, hardening, or a small exposure. Info: context, not a bug.

**Categories.** security (secret or key exposure, injection, integrity of what is trusted), funds (wrong address, amount, descriptor or recovery that could lose or strand coins), other.

**Status.** "Confirmed (reproduced)" means a command or test showed it. "Confirmed by reading" means the code path was traced but not executed. "Reviewer-confirmed, not re-verified" means the first reviewer reproduced or read it and no verifier re-checked it.

**Totals:** 4 Low, 1 Info. No Critical findings.

## Summary

| ID | Grade | Category | Status | Finding |
|---|---|---|---|---|
| refugium#1 | Low | security | Confirmed (reproduced) | `lost-or-stolen` and `procedure` echo a typed value (possibly a seed) verbatim |
| refugium#2 | Low | security | Confirmed by reading | Root-mode ms1 plate strings and entropy pass through unscrubbed heap copies |
| X3 | Low | security | Confirmed (reproduced) | refugium-wallet pins mr-codec `2c67ceb`, behind fixes made here (E102 time-lock boundary etc.) |
| X7 | Low | other | Reviewer-confirmed, not re-verified | md-codec pin behind 0.48.6 can mint a card the decoder refuses |
| notes | Info | other | Reviewer-confirmed, not re-verified | Notes, not bugs: unbounded `export --horizon`, `--min-lead` block rates, bare `verify` |

IDs: `md#`, `mk#`, `ms#`, `toolkit#`, `G`, `refugium#`, `wallet#`, `E`, `T`, `SH#`, `M` are per-repository findings; `X` findings are at a boundary between repositories and appear in every report they touch.

## Findings

## refugium#1: `lost-or-stolen` and `procedure` echo a typed value (possibly a seed) verbatim

**Grade:** Low · **Category:** security · **Status:** Confirmed (reproduced)

**Reviewer write-up** (source: `refugium`)

### 1. `lost-or-stolen` and `procedure` echo a typed value verbatim, against the output allowlist

- **Severity:** Low
- **Status:** CONFIRMED
- **Evidence:**
  - `crates/mr-codec/src/lost_text.rs:77-81` (`not_an_item` formats `` `{value}` is not an item ``), called from `crates/mr-cli/src/lost_or_stolen.rs:232-235` for every positional ITEM and every `--destroyed` value.
  - `crates/mr-codec/src/chain_text.rs:1376-1377` (`unknown_procedure` formats `no procedure page is named "{name}"`).
  - `crates/mr-codec/src/error.rs:1044-1068` (`--root-record` texts print the path as typed; `--keys-file`, `--slots`, `--shapes` and `--seat-lines` name only the flag).
  - Rule broken: `design/SPEC_refugium_mr1.md:2662-2679`, the owner ruling "output allowlist" (2026-09-30, E47): "in every verb, on stdout and stderr, `mr` quotes user-supplied text only when it parsed as a bounded public typed value … everything else is named by its flag and position". The later fold-J text at `SPEC:24244-24248` prescribes "`<value>` is not an item", so the spec contradicts itself and the code follows the later text. The same verb already treats `--held` correctly (`lost_text.rs:60-65`, "value {k} (not echoed)").
- **Impact:** `lost-or-stolen` is the verb a user runs under stress about a lost seed plate, and its item grammar is `ms1@<i>`. A user who pastes the plate's ms1 string, or the seed words, as the item gets the secret printed back on stderr (terminal scrollback, a `2>` log, a screen share). The value was already on argv, so this adds exposure rather than creating it; every other verb I tried names such a value by kind and never prints it.
- **Reproduction** (`. work-mr/env.sh` first; `$CARD` is a signet owner-heir card):

  ```
  $ mr lost-or-stolen $CARD --network signet ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq --height 324700 --time 1790985704
  mr: `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq` is not an item: name `root`, `@<i>`, `ms1@<i>`, …
  exit 2
  $ mr lost-or-stolen $CARD --network signet --destroyed "zoo zoo vote" --height 324700 --time 1790985704
  mr: `zoo zoo vote` is not an item: name `root`, …
  exit 2
  $ mr procedure "zoo zoo zoo … zoo vote"          (24 words)
  mr: no procedure page is named "zoo zoo zoo … zoo vote": run `mr procedure` for the list
  $ mr create … --root-record "zoo zoo vote"
  mr: `--root-record` zoo zoo vote: cannot read the file: No such file or directory (os error 2)
  ```

  Control: the same 24 words given to `decode`, `repair`, `units`, `create` (template), `verify --keys/--seeds/--digest/--set-id/--keys-file`, `child`, `root`, and to every value flag of `create`, `export`, `member` and `verify` are not echoed (only `--word1`'s nearest words appear, a stated exception).
- **Fix direction:** name the value by position ("item 2 (not echoed)"), or echo it only when it is short and matches the item alphabet; run the existing secret-shape detector (`seeds.rs`, "looks like an ms1 string / seed words") first. Same for the procedure name and the `--root-record` path. Reconcile `SPEC:24244` with the allowlist ruling, and add the two verbs to whatever test pins the allowlist routes.
- **Cross-repo:** the texts live in `mr-codec` (`lost_text`, `chain_text`, `error`), so refugium-wallet's `mr-gui` inherits them if it surfaces these refusals.

**Verifier re-check** (source: `verify-2`)

### refugium#1: `lost-or-stolen` and `procedure` echo a typed value

**Verdict: CONFIRMED. Grade: Low. Category: security.**

```
$ mr lost-or-stolen $CARD --network signet ms10entrsqqqq…qqqq --height 324700 --time 1790985704
mr: `ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq` is not an item: name `root`, …   rc=2
$ mr lost-or-stolen … --destroyed "zoo zoo vote" …      -> mr: `zoo zoo vote` is not an item: …
$ mr procedure "zoo zoo … vote"                         -> mr: no procedure page is named "zoo zoo … vote": …   rc=2
$ mr lost-or-stolen … --held "zoo zoo vote" …           -> mr: `--held` value 1 (not echoed): …      (control)
```

`lost_text.rs:77-81` formats the value as typed; the `--held` control in the same verb does not. It breaks
the owner's output-allowlist ruling (`SPEC_refugium_mr1.md:2662-2679`). The value was already on argv and the
verb refuses, so the added exposure is stderr only.

## refugium#2: Root-mode ms1 plate strings and entropy pass through unscrubbed heap copies

**Grade:** Low · **Category:** security · **Status:** Confirmed by reading

**Reviewer write-up** (source: `refugium`)

### 2. Root-mode ms1 plate strings and their entropy pass through unscrubbed heap copies

- **Severity:** Low
- **Status:** CONFIRMED by reading (the copies exist); impact SUSPECTED (no memory dump taken)
- **Evidence:**
  - `crates/mr-codec/src/root.rs:241-247`: `entropy_plate_string` builds `ms_codec::Payload::Entr(entropy.to_vec())`, a plain `Vec<u8>` copy of a root's, root child's or hot child's entropy, dropped without zeroizing, and returns the ms1 string (the seed itself) as a plain `String`.
  - `crates/mr-codec/src/app/create/rootrun.rs:1129-1158`: `plate_lines` holds that `String` in a local, formats it into a new line (`error.rs:660-662`, `format!`), and drops the local unscrubbed. Only the outer `Vec<String>` is `Zeroizing`.
  - This is the hazard mnemonic-secret's CLAUDE.md names: "The Entr and Mnem byte buffers are plain `Vec<u8>` … callers wrap the buffers in `Zeroizing`". The rest of `seeds.rs`/`root.rs`/`bip85.rs` is careful about it (pre-sized buffers, `non_secure_erase`).
- **Impact:** in `mr create --root …` (and any `mr-gui` path that reaches root mode) freed heap blocks keep a root child's entropy and ms1 string until overwritten. `mr-sitting` is not affected in the same way: its `Valve` global allocator zeroes every block on free (`crates/mr-sitting/src/valve.rs:7-10`); `mr` has no such allocator (`grep global_allocator` finds only mr-sitting).
- **Reproduction:** none run; the lines above are the path.
- **Fix direction:** return `Zeroizing<String>` from `entropy_plate_string`, wrap the `Vec` handed to `Payload::Entr` and zeroize it after `encode` (the payload type is ms-codec's, so take it back out or build it in a scope that scrubs), and build the printed line in a pre-sized `Zeroizing<String>` as `seeds.rs:1067-1071` already does for the seed-print line.

**Verifier re-check** (source: `verify-2`)

### refugium#2: root-mode unscrubbed heap copies

**Verdict: CONFIRMED by reading. Grade: Low (hardening). Category: security.**

`entropy_plate_string` (`mr-codec/src/root.rs:241-247`) copies entropy into `Payload::Entr(entropy.to_vec())`
and returns a plain `String`; `plate_lines` (`app/create/rootrun.rs:1129-1158`) holds that string in a local
and drops it unscrubbed, with only the outer `Vec<String>` in `Zeroizing`. `#[global_allocator]` exists only
in `mr-sitting/src/main.rs:220`, so `mr` has no zero-on-free. No memory dump was taken. The same plate strings
are printed on purpose in this mode, so the residue adds little over what the run already shows; it matters
only against a later reader of the process's freed memory.

## X3: refugium-wallet pins mr-codec `2c67ceb`, behind fixes made here (E102 time-lock boundary etc.)

**Grade:** Low · **Category:** security · **Status:** Confirmed (reproduced)

**Reviewer write-up** (source: `cross`)

### X3. refugium-wallet's mr-codec pin (`2c67ceb`, 2026-11-21) is behind four security fixes in mr-codec

- **Severity:** Medium
- **Status:** SUSPECTED for behaviour (wallet not built: no vendored sources offline); the missing commits are
  CONFIRMED by `git -C mnemonic-refugium log 2c67ceb..HEAD -- crates/mr-codec/src`
- **Repos:** refugium-wallet, mnemonic-refugium
- **Evidence:** `refugium-wallet/Cargo.toml:45` pins `2c67cebf`. Missing, with the wallet's use of the code:
  - `7ec17c9` (2026-11-23) `api::record_plates` refuses a record whose fingerprint no seat at its path declares,
    and a misbound record ("never puts the card's fingerprint on a record"). The wallet calls `api::record_plates`
    in Create's finish and Restore (`crates/mr-gui/src/create_round.rs:1113`, `restore_round.rs:107`).
  - `34abe18` (2026-11-23, sec-timelock-mtp-strict, E102): a time lock equal to the tip's median time was reported
    reached (`plan_analysis/paths.rs`: `value <= tip.median_time` became `<`; `spending.rs`, `handout.rs`). Consensus
    needs lock time < MTP. The wallet uses `mr_codec::eval`, `hot`, `tip`, `guard` for its dashboard.
  - `6a13158` (2026-11-23, sec-export-next-shape0-seats): `export --next` put another seed's key at shape 0's `@j`
    in the printed descriptors of an addendum. The wallet calls `api::export` (17 call sites).
  - `4c13e3a` root-record-check-excluded-seats, `a4cc2cc` two-kits same-seed rule, `875441d` index-`s` ms1 refusal,
    `6e584a2`/`3344f8a` lost-or-stolen and card-check texts (E101, E103).
- **Impact:** the GUI wallet gives answers the CLI built from the same repository no longer gives: plates made for
  a record of another wallet, descriptors with a wrong seat key on an addendum `--next`, a lock shown open one
  second early.
- **Not in the wallet's FOLLOWUPS** as a pin item (only `rw-mrgui-card-check-row` for E101 is filed).
- **Fix direction:** bump the pin to mr master, then re-run the wallet's parity rows.

**Verifier re-check** (source: `verify-3`)

### X3 — refugium-wallet's mr-codec pin `2c67ceb` misses security fixes

- Verdict: **CONFIRMED-but-downgraded**. Grade: **Low**. Category: **security**. (Same as wallet.md #2, graded Low there.)
- Pin: `refugium-wallet/Cargo.lock:2982-2984`. All eight named commits are after it
  (`git merge-base --is-ancestor 2c67ceb <c>` true for each). Per commit, with the wallet's reach:
  - `7ec17c9` record_plates: reproduced at the pin (`zz_bughunt_pin_record_plates_foreign_fingerprint` returns
    `Ok(["@0=mk1qp2c9hp…"])`, `work-v3/rw-run.log`). But the wallet only passes the Mint's own pinned keys
    (`create/finish.rs:17-18,58`, `create/late.rs:31`), from which that card was minted, and Restore runs
    `api::verify` before `api::export` (`restore/check.rs:182-190`). No route to a wrong plate found.
  - `34abe18` (E102): reached (`handout.rs`, `plan_analysis/paths.rs`, `spending.rs`: `<=` became `<`). A time lock
    equal to the tip's median time shows open one block early; a spend then is refused by the node. Low.
  - `6a13158` export `--next`: **not reached**. The wallet builds `ExportRequest` with `..ExportRequest::default()`
    (`restore/check.rs:103-112`); `next` is never set. cross.md's "17 call sites" overstates this.
  - `4c13e3a` (`create --root`), `6e584a2` (lost verdict text): no wallet call found.
  - `3344f8a` (E101 card check), `a4cc2cc` (two-kits line): printed text of `api::create`, reached; E101 is already
    filed in the wallet (`rw-mrgui-card-check-row`).
  - `875441d`: only the refusal's wording changed (the index-`s` share was refused before as `SeedMs1Share`).
- Net: one user-visible wrong answer (E102, one block), the rest missing first refusals or texts. Bump the pin.

## X7: md-codec pin behind 0.48.6 can mint a card the decoder refuses

**Grade:** Low · **Category:** other · **Status:** Reviewer-confirmed, not re-verified

**Reviewer write-up** (source: `cross`)

### X7. md-codec pins behind 0.48.6/0.48.7: a template numbered out of first-occurrence order can still mint a card the decoder refuses

- **Severity:** Low
- **Status:** SUSPECTED (0.48.5 read from `mnemonic-refugium/vendor/md-codec/src/canonicalize.rs:217-251`; not executed)
- **Repos:** mnemonic-refugium and mnemonic-engrave (0.48.5), refugium-wallet (0.48.4), seedhammer Go port
  (`md/bits.go:6`, tracks 0.47.0), descriptor-mnemonic
- **Evidence:** in 0.48.5 `canonicalize_placeholder_indices` remaps use-site overrides but keeps the old `@0`
  baseline, so `wsh(multi(2,@1/<2;3>/*,@0/<0;1>/*))` mints a card with an override keyed on `@0`, which decode
  refuses (0.48.6 CHANGELOG, bughunt-1119 C2). 0.48.7 makes `encode_payload` decode its own output. The failure
  is fail-closed at decode, so the risk is an engraved card that cannot be read back, not a wrong wallet.
  mr-codec mints through `encode_payload_unadmitted` and its own templates (`render.rs`), which set one use-site
  for all keys, so `mr` is unlikely to reach it; `me` does not mint md1. The Go port's `md/canonicalize.go`
  (364 lines) should be checked against the 0.48.6 rule under the Rust-primary rule.
- **Fix direction:** move the pins to the next md-codec release (see X2); port the 0.48.6 vector to Go.

## notes: Notes, not bugs: unbounded `export --horizon`, `--min-lead` block rates, bare `verify`

**Grade:** Info · **Category:** other · **Status:** Reviewer-confirmed, not re-verified

**Reviewer write-up** (source: `refugium`)

### Notes (not findings)

- **`mr export --horizon` is unbounded.** `create` admits 11…63 years; `export --horizon 4294967295` is accepted, runs 9 s and writes 188 MB of descriptors (`work-mr`: `mr export $C3 … --height 1380000 --time 2423000000 --horizon 4294967295`). Self-inflicted and harmless, but a bound would match `create`.
- **`address` and `current` use different block rates for the same `--min-lead`** (600 s vs 540 s). Measured on the owner-heir card: `address` hands out epoch 0 until 4,320 blocks before the deadline, `current --lead 30d` leaves epoch 0 at 4,800. This is stated in the spec (`SPEC:32105-32122`, "the verdict errs toward moving early"), so it is by design; I mention it only because it looks like an off-by-rate until the spec is read.
- **Bare `mr verify CARD` prints "verify: passed"** with nothing compared (no `--digest`, keys or seeds). Spec'd (§7 `verify`: "re-reads an engraved card"), and a signet card verifies under the default mainnet `--network` with a different (0, 0) policy id and no remark, since the card records no network. Both are design, both are worth knowing when reading a user's transcript.

---

_Generated by [Claude Code](https://claude.ai/code) on 2026-11-25. Findings were not fixed; each fix needs its own review under this repository's gates._

---

## Addendum: the 2026-11-25 bug hunt compared with the 2026-11-19 bug hunt

_Written 2026-11-26 for the coordinator that holds the 2026-11-19 fix queue. Read-only comparison: nothing here was merged or pushed to a default branch._

### Why this exists, and how to use it

Two hunts ran a week apart:

- **2026-11-19** (OpenAI Codex, gpt-6). It covered 7 repos: descriptor-mnemonic (md), mnemonic-engrave (me), mnemonic-key (mk), mnemonic-secret (ms), mnemonic-toolkit (tk), mnemonic-transaction (mt) and seedhammer (sh). The reports are `design/agent-reports/bug-hunt-2026-11-19.md` on each default branch. The keys are `bh-<repo>-<id>`.
- **2026-11-25** (Fable). It covered all 11 repos. Each repo has a `BugHunt-2026-11-25-fable.md` report in an open, add-only PR on branch `claude/project-thread-ly86x4`. The fixes are in a second set of open PRs on branch `claude/project-thread-utm1aa`, one per repo.

Before you run any queued 11-19 item:

1. Look the key up in the per-repo tables below. Each table says where the fix is (the merged PR on the default branch), whether the 11-25 hunt found that bug again or a related one, and what is still left to do.
2. If a row's last column says "nothing", the item is done. Don't redo it.
3. Every 11-25 fix branch starts from the current default branch (checked 2026-11-26: 0 commits behind in all 10 repos). So every 11-19 fix merged so far is already underneath the 11-25 fix PRs, and the 11-25 PRs do not undo any of them.

#### The 11-25 PRs

| Repo | Report PR (11-25 findings) | Fix PR (11-25 fixes) |
|---|---|---|
| descriptor-mnemonic | #75 | #76 |
| mnemonic-engrave | #67 | #68 |
| mnemonic-key | #42 | #43 |
| mnemonic-secret | #47 | #48 |
| mnemonic-toolkit | #226 | #227 |
| mnemonic-transaction | #31 | #32 |
| seedhammer | #28 | #29 |
| mnemonic-refugium | #247 | #248 |
| mnemonic-gui | #57 | #58 |
| refugium-wallet | #228 | #229 |
| rust-miniscript | #1 | none (it has only Info findings) |

All of these PRs were open and unmerged when this addendum was written.

#### How the 11-19 fix status was worked out (and its limits)

- The starting point is the closure record `coordinator/agent-reports/recon-bughunt-1119-closure.md` in mnemonic-refugium (2026-11-24). It maps 125 Critical/Important keys to 58 FIX rows and found 27 of them open and 6 unrouted.
- After that record was written, more PRs merged on 11-24 and 11-25. I matched them to keys by the key names their commit titles cite: md#70, #71, #74; mk#37, #38, #39; ms#41, #42; tk#211, #212, #214, #220; mt#26, #27, #29; me#64; sh#25. With those, **every 11-19 Critical/Important key that had a FIX row is now merged.** What is still open are keys that were graded Minor and filed as FOLLOWUPS lines.
- "Merged" means the PR that names the key is on the default branch. I did not re-run each key's reproduction against the merged code.
- The closure record lists ms "I5" as the stdin-alias bug, but that bug is ms M5 in the source report. Source I5 is "verify calls a Japanese Mnem card v0.1 entr". Both are open FOLLOWUPS lines (see the ms table).

### Summary of the overlap

The 11-25 hunt has 50 distinct findings. Compared with the 11-19 hunt:

- **6 are the same bug as an 11-19 finding.** In every case the 11-19 fix merged, but only in one place: one repo, or Rust and not the Go port. The 11-25 hunt found the same bug somewhere else.
- **5 are related, and I'm not sure whether they count as the same bug** (marked UNCERTAIN).
- **About 39 are new.** That includes all 16 findings from the four repos the 11-19 hunt did not cover: mnemonic-gui, mnemonic-refugium, refugium-wallet and rust-miniscript.
- **None of the 11-19 bugs that are still open was found again on 11-25.**

| 11-25 finding | 11-19 key | Match | 11-19 fix (merged) | Where the bug was still present on 11-25 | 11-25 fix PR (open) |
|---|---|---|---|---|---|
| X7 (md-codec pin before 0.48.6 can mint a card the decoder refuses) | bh-md-C2 | SAME | md#59, released in md-codec 0.48.6/0.48.7 | consumers' md-codec pins (engrave, refugium) | engrave#68 `fc5f7c5`, refugium#248 `f8a0d9b`: both pin descriptor-mnemonic `c8cde23` |
| E5 (engrave's mt-codec pin) | bh-mt-I18 | SAME | mt#21 | engrave's mt-codec pin `eec7910b` | engrave#68 `67c3f1c`: pins mt `9b094e0b` |
| X4 (WIF slot writes a depth-0, zero-chain-code xpub onto cards) | bh-mk-C1 | SAME | mk#30 (mk-cli; not released yet) | toolkit mints these cards; md and the Go port derive from them; GUI and installer pin mk-cli 0.17.0 | tk#227 `59057e10` (refuses a WIF slot in template mode), md#76 `59c158e` (md refuses it). Still to do: release mk-cli and move the GUI/installer pins (gui#58 records that no release exists yet) |
| SH#6 (Go: change list equals receive list) | bh-md-I6 | SAME, Go port | md#64 (Rust) | seedhammer `address/`, `gui/` | seedhammer#29 `c2326a3` |
| SH#4 (Go `mk.Encode` lacks the origin refusals) | bh-mk-I9 (same function as bh-sh-I10) | SAME, Go port | mk#29 (Rust, mk-codec 0.6.0); sh#13 fixed only the network check | seedhammer `mk/encode.go` | seedhammer#29 `19b6075` |
| md#3 (placeholder with no wildcard minted as `/*`) | bh-md-C1 | SAME root (same lexer line, `parse/template.rs:345`) | md#60 fixed only the `md decompose` route | md template lexer (encode/address/descriptor) | md#76 `59c158e` and `6604c88` (bare `@N` refused at mint) |
| toolkit#3 (Word Card parity budget below what is stated) | bh-tk-I6 | UNCERTAIN: same weakness (one wrong word loses the card), different positions (header and checkpoint words today; the stop-sign word on 11-19) | tk#212 (stop-sign recovery) | header and checkpoint words | tk#227 `e6fd50c8`, `573dc14f`: the help and manual now state the budget the decoder really has. The decoder itself is unchanged |
| md#4 (`c:` over a non-key child mints a card md cannot restore) | bh-md-I5 | UNCERTAIN: same class (the encoder accepts what restore refuses); md#62 added the mint-time self-decode, but that check does not type-check | md#62 | md-codec mint check | md#76 `f8b4a67`, `ca48a05`, `5ad5a9b`, `fcefa83` (type rule at mint; address/descriptor refuse invalid miniscript unless `--allow-invalid-miniscript`) |
| SH#3 (Go `md.Decode` accepts four shapes Rust refuses) | bh-md-C2 | UNCERTAIN: one of the four shapes (an override keyed on baseline `@0`) is the card C2 used to mint | md#59 (Rust encoder) | Go decoder | seedhammer#29 `216a8af` |
| mk#2 (`mk verify --from-md1` passes a non-cosigner) | bh-mk-I2, I15 | RELATED: encode got the membership check, verify did not | mk#31 | `mk verify` | mk#43 `015d106` |
| toolkit#6 (`--account` >= 2^31 panics in six commands) | toolkit FOLLOWUP `xpub-search-account-window-2p31-panic` (listed as "previously filed" in the 11-19 tk report) | RELATED: same panic class; the earlier fix covered xpub-search only | tk#214 | bundle, verify-bundle, export-wallet, addresses, restore, convert | tk#227 `2d0057e8` |

Not an 11-19 match, but worth knowing:

- X6 (non-ASCII characters read as codex32 symbols by older ms/mk codec pins) repeats a bug from the **October 31** hunt that was fixed in the codecs. mk#43 `34c69b8` covers mk-cli's own md1 input. The consumer pins are tracked by the 11-25 X6/X8 entries.
- toolkit#7 (legacy `sh(sortedmulti)` defaults to BIP-48 `1'`) sits next to the 11-19 "previously filed" toolkit line `xpub-search-sh-wsh-default-origin-notice`, but it is a different wrapper and a different bug. It is fixed by tk#227 `6c99456c` plus the BIP-defaults follow-ups.
- engrave E3 (`--as md1` accepts a contradictory origin) is the md1 route of the ruling in `FIX_sec_canonical_keeps_xpub_depth` (me#54, 11-23). That ruling was not an 11-19 key. engrave#68 `094979e` fixes it.

### Work that the 11-25 PRs create for later

These items follow from the 11-25 fixes. Check the coordinator's queue against them so nothing is done twice:

- **md-codec 0.49.0 re-pins.** md#76 changes minting (explicit origins on keyed cards, the bare `@N` refusal, the type rule, thresh "any k of n"). After it merges, mnemonic-refugium, mnemonic-engrave (their md-codec pins must stay equal), mnemonic-toolkit, refugium-wallet and the seedhammer port each need a re-pin or a check. engrave#68 and refugium#248 pin `c8cde23` (0.48.7), not 0.49.0.
- **mk-cli release.** The bh-mk-C1 fix (mk#30) is still unreleased. gui#58 and the toolkit installer still pin `mk-cli-v0.17.0` (11-25 X4, G5).
- **seedhammer provenance pins.** seedhammer#29 `dde21fe` re-pins md, mk and mt to what the ports converge to (SH#5). Re-check them after md#76 merges.

### descriptor-mnemonic (md): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `main`. Overlap: 11-25 re-found or related = see column. 11-25 fix PR = md#76 unless stated.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | Concrete descriptor conversion moves post-key derivation into the origin | md#60 | **md#3 SAME root** (template lexer still collapses an absent wildcard) | md#76 merge |
| C2 | Renumbering placeholders puts an override on the reserved baseline slot | md#59 | **X7 SAME** (consumer pins); SH#3 UNCERTAIN (Go decodes the shape) | engrave#68, refugium#248, seedhammer#29 merge |
| C3 | Two keys for one slot select a wallet by argument order | md#63 | none | nothing |
| C4 | A failed file replacement destroys the previous backup | md#71 (io-lib) | none | nothing |
| I1 | JSON encode silently skips the requested output file | md#71 | none | nothing |
| I2 | A template and its own new backup compare as different wallets | md#59 | none | nothing |
| I3 | Repair emits a card its own decoder rejects | md#65 | none | nothing |
| I4 | Raw-byte inspector rewrites wire data / applies mint rules | md#65 | none | nothing |
| I5 | Public encoder returns success on structures the decoder rejects | md#62 | **md#4 UNCERTAIN** (self-decode does not type-check) | md#76 merge |
| I6 | Change on a single-chain wallet returns its receive descriptor | md#64 | **SH#6 SAME, Go port** | seedhammer#29 merge |
| I7 | A failed fingerprint request overwrites a backup | md#71 | none | nothing |
| I8 | Signature-free timelock described as preimage-protected (graded M) | md#70 | none | nothing |
| I9 | Master-xpub descriptor receives a mint command that fails | md#60 | none | nothing |
| I10 | Two long-help examples fail in a shell | md#66 | none | nothing |
| I11 | Library quickstart cannot compile | md#66 | none | nothing |
| I12 | Retrying the canonicalizer after an error changes the wallet | md#59 | none | nothing |
| M1-M7 | Minors (M5 fixed with I8 in md#70) | FOLLOWUPS lines filed 2026-11-24 (`21cf144`) | none re-found | as FOLLOWUPS say |

Also merged after the 11-24 closure record: md#74 (an output that is one of md's inputs is refused).

### mnemonic-engrave (me): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `master` (20 headed findings; the 3 Minors in its title are not headed). 11-25 fix PR = engrave#68.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | Partially keyed wallet gets a checklist that omits missing cosigners | me#39 | none | nothing |
| I1 | `--expect mnemonic` seed unrecognizable on the device | me#53 | none | nothing |
| I2 | One JSON export selects different quorums on host and device | me#46 | none | nothing |
| I3 | An option before the subcommand switches input or destination | me#50 | none | nothing |
| I4 | Raw stdout delivery reports success after every byte is rejected | me#64 | none | nothing |
| I5 | A failed named-file replacement destroys a valid backup | me#41 (io-lib), me#60 (io-lib 0.1.3) | none | nothing |
| I6 | Public packer turns one document into unusable records | me#53 | none | nothing |
| I7 | Region-image builder pads a truncated container | me#48 | none | nothing |
| I8 | Inspection reports success for an unreadable public section | me#48 | none | nothing |
| I9 | Record admission accepts non-UTF-8 text/passphrase bodies | me#53 | none | nothing |
| I10 | Manifest can overwrite a reported preview | me#64 | none | nothing |
| I11 | Printed digest command fails for a filename with spaces | me#50 | none | nothing |
| I12 | mt1 vector generator certifies itself without its corpus | me#49 | none | nothing |
| I13 | Documented vector command overwrites both goldens | me#49 | none | nothing |
| I14 | Demo build publishes a stale emulator | me#49 | none | nothing |
| I15 | Out-of-range unhardened origin silently becomes hardened | me#46 | none (11-25 E3 is a different origin check) | nothing |
| I16 | Install blocks install stale md/ms releases | fixed at head before the closure record | none | nothing |
| I17 | Trimmed card validated, original written | me#53 | none | nothing |
| I18 | Standalone renderer ignores an extra operand | me#50 | none | nothing |
| I19 | Sidecar accepted after a failed version command | me#49 | none | nothing |

11-25 findings here with an 11-19 link: **E5 = bh-mt-I18 SAME** (engrave's mt-codec pin; engrave#68 `67c3f1c`), **X7 = bh-md-C2 SAME** (engrave#68 `fc5f7c5`). E1-E4 are new.

### mnemonic-key (mk): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `main`. 11-25 fix PR = mk#43.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | A fixed WIF key card produces HD child addresses | mk#30 (unreleased) | **X4 SAME** (toolkit still mints, md and Go derive, GUI pins mk-cli 0.17.0) | release mk-cli; move GUI/installer pins; tk#227, md#76 merge |
| I1 | A failed output replacement destroys the previous card | mk#39 | none | nothing |
| I2 | A cosigner minted with an origin its md1 contradicts | mk#31 | **mk#2 RELATED** (verify lacks the check) | mk#43 merge |
| I3 | Mixed line endings drop a cosigner | mk#33 | none | nothing |
| I4 | A policy import removes the first binding | mk#33 | none | nothing |
| I5 | Documented recovery check computes the wrong identity | mk#37 | none | nothing |
| I6 | A backup can overwrite its own source | mk#39 | none | nothing |
| I7 | Piped decode selects a file named dash (graded M) | open: FOLLOWUPS `bh-mk-i7-in-dash` | none | as FOLLOWUPS says (waits on Q3) |
| I8 | CLI mints an invalid BIP-32 master xpub | mk#29 | none | nothing |
| I9 | Library mints master cards with a false origin fingerprint | mk#29 | **SH#4 SAME, Go port** | seedhammer#29 merge |
| I10 | Normal child round-trips into a hardened child | mk#29 | none | nothing |
| I11 | CI matrix tests the same compiler under two labels | mk#32 | none | nothing |
| I12 | Release job succeeds without a release | mk#32 | none | nothing |
| I13 | AArch64 recipe can produce an empty archive | mk#32 | none | nothing |
| I14 | Integration guide requests a nonexistent tag | mk#37 | none | nothing |
| I15 | Membership warnings untested | mk#31 | **mk#2 RELATED** | mk#43 merge |
| I16 | Vector generator overwrites its corpus (graded M) | mk#38 | none | nothing |
| I17 | Locked fuzz workspace fails (graded M) | open: FOLLOWUPS `bh-mk-i17-fuzz-lock-stale` | none | as FOLLOWUPS says |
| I18 | Empty child path returns the parent | mk#30 | none | nothing |
| M1-M11 | Minors | FOLLOWUPS lines filed 2026-11-24 (`58701fb`) | none re-found | as FOLLOWUPS say |

11-25 findings here with no 11-19 link: mk#1, mk#3, mk#4 (all fixed in mk#43).

### mnemonic-secret (ms): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `master`. 11-25 fix PR = ms#48. No 11-25 ms finding matches an 11-19 key.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | argv override rewrites input and output filenames | ms#32 | none | nothing |
| C2 | The equals spelling hashes a different phrase | ms#32 | none | nothing |
| I1 | Report/digest stream overwrites a named backup | ms#42 | none | nothing |
| I2 | Checksum constructor returns an unreadable card | ms#35 | none | nothing |
| I3 | Raw seed constructor accepts what its reader refuses | ms#35 | none | nothing |
| I4 | A requested hashlock record can disappear | ms#34 | none | nothing |
| I5 | Verify calls a Japanese Mnem card "v0.1 entr" (graded M) | open: FOLLOWUPS `ms-verify-mnem-labelled-entr` | none | as FOLLOWUPS says |
| I6 | File-input error prints an unusable command | ms#41 | none | nothing |
| I7 | Cargo cannot package for the advertised route | ms#37 | none | nothing |
| I8 | Repair instructions give the wrong status | ms#37 | none | nothing |
| I9 | manpath example points at the filesystem root | ms#41 | none | nothing |
| I10 | Reproducibility proof points at missing scripts | ms#37 | none | nothing |
| I11 | aarch64 recipe can package the wrong archive | ms#37 | none | nothing |
| I12 | Inspect approves impossible share lengths | ms#36 | none | nothing |
| I13 | A failed replacement destroys the previous backup | ms#42 | none | nothing |
| M5 | Verify's single-stdin check misses a file alias (the closure record calls it "I5") | open: FOLLOWUPS `ms-verify-stdin-alias-slips-guard` | none | as FOLLOWUPS says |
| M1-M4, R1-R13 | Minors and reproduced prior filings (R11 fixed in ms#41) | FOLLOWUPS lines filed 2026-11-24 (`08ea22c`) | none re-found | as FOLLOWUPS say |

11-25 findings here (ms#1-#3, X6, X8) have no 11-19 link.

### mnemonic-toolkit (tk): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `master`. 11-25 fix PR = tk#227.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | SeedQR writes the seed to a world-readable file | tk#211 | none | nothing |
| I1 | Conflicting Coldcard header changes the quorum | tk#190 | none | nothing |
| I2 | Failed writes of derived secrets return success | tk#186 | none | nothing |
| I3 | Failed SeedQR replacement destroys the backup | tk#220 | none | nothing |
| I4 | BIP-85 accepts a non-master xprv | tk#189 | none | nothing |
| I5 | An env value switches the source to stdin | tk#191 | none | nothing |
| I6 | One stop-sign word error makes a Word Card unreadable | tk#212 | **toolkit#3 UNCERTAIN** (header/checkpoint words; tk#227 corrects the stated budget only) | decide whether the decoder should also recover a single header/checkpoint error (11-25 toolkit#3 "fix direction") |
| I7 | Mixed Word Card input drops positional words | tk#192 | none | nothing |
| I8 | Address range check allocates 8 GiB (graded M) | tk#214 | none | nothing |
| I9 | compare-cost help example fails | tk#193 | none | nothing |
| I10 | derive-child help names the wrong path | tk#193 | none | nothing |
| I11 | CompactSeedQR manual examples refuse their input | tk#193 | none | nothing |
| M1-M5, N1-N2 | Minors and Nits | FOLLOWUPS lines filed 2026-11-24 (`7e87e067`) | none re-found | as FOLLOWUPS say |
| prior table | 18 "previously filed" FOLLOWUPS lines | as FOLLOWUPS say; `xpub-search-account-window-2p31-panic` fixed in tk#214 | **toolkit#6 RELATED** (same panic in six other commands, tk#227 `2d0057e8`); `xpub-search-sh-wsh-default-origin-notice` sits next to toolkit#7 but is a different bug | tk#227 merge |

11-25 findings here with an 11-19 link: X4 (= bh-mk-C1, toolkit side, tk#227 `59057e10`). toolkit#1, #2, #4, #5, #7, #8, X2, X6, X8 are new.

### mnemonic-transaction (mt): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `main`. 11-25 fix PR = mt#32. No 11-25 mt finding (T1, T2) matches an 11-19 key; the one overlap is in engrave (E5 = I18).

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | RPC error becomes a "scrap" verdict | mt#17 | none | nothing |
| C2 | Failed artifact/report writes return success | mt#29 | none | nothing |
| C3 | Failed replacement destroys the backup | mt#29 | none | nothing |
| I1 | Trailing raw tx bytes dropped | mt#20 | none | nothing |
| I2 | PSBT intake accepts a second record | mt#20 | none | nothing |
| I3 | Inspect reports the template txid | mt#23 | none | nothing |
| I4 | Encoding to the input path overwrites the source | mt#29 | none | nothing |
| I5 | Inspect rejects a binary PSBT before sniffing | mt#23 | none | nothing |
| I6 | Inspect misroutes grouped plate input | mt#23 | none | nothing |
| I7 | Repaired prefix copied onto undamaged plates | mt#19 | none | nothing |
| I8 | Recovery report gives an absent prefix | mt#19 | none | nothing |
| I9 | Grouping separator makes an unreadable backup | mt#26 | none | nothing |
| I10 | Quiet recovery hides a correction | mt#22 | none | nothing |
| I11 | Decode/inspect accept a comparison they skip | mt#26 | none | nothing |
| I12 | stdin and a file silently selects the file | mt#26 | none | nothing |
| I13 | Node JSON formatting flips pending to confirmed | mt#17 | none | nothing |
| I14 | Testnet4 output shown as mainnet | mt#17 | none | nothing |
| I15 | Scientific notation scales a value by 1e8 | mt#17 | none | nothing |
| I16 | Encode mints txs Core can reject | mt#18 | none | nothing |
| I17 | A value makes a nonexistent outpoint engravable | mt#18 | none | nothing |
| I18 | Reordered chunks give different bytes | mt#21 | **E5 SAME** (engrave's pin) | engrave#68 merge |
| I19 | Nonzero padding passes verification | mt#21 | none | nothing |
| I20 | A PSBT global key breaks the base64 export | mt#20 | none | nothing |
| I21 | Cut counts include elided prefix characters | mt#19 | none | nothing |
| I22 | Printed finalization remedy is refused by mt | mt#27 | none | nothing |
| I23 | Verify prints OK before its comparison | mt#22 | none | nothing |
| I24 | A non-UTF-8 path panics the CLI | mt#26 | none | nothing |
| I25 | Live smoke test fails under an ordinary umask | mt#27 | none | nothing |
| M1-M8, N1 | Minors and Nit | FOLLOWUPS lines filed 2026-11-24 (`f3f7eea`) | none re-found | as FOLLOWUPS say |

### seedhammer (sh): 11-19 keys

Source: `design/agent-reports/bug-hunt-2026-11-19.md` on `main`. Review notes and FOLLOWUPS for this fork live in mnemonic-engrave `design/`. 11-25 fix PR = seedhammer#29.

| Key | 11-19 finding | Fixed by (merged) | 11-25 overlap | Left to do |
|---|---|---|---|---|
| C1 | A surplus CODEX32 share changes the seed | sh#12 | none | nothing |
| C2 | xpub with a hardened suffix derives another address | sh#8 | none (11-25 md#5 is the Rust mint side of hardened wildcards, a different bug) | nothing |
| I1 | Ambiguous mnemonic prefix selects one of two wallets | sh#25 | none | nothing |
| I2 | A three-word fragment admitted as a seed | sh#25 | none | nothing |
| I3 | Misplaced derivation option returns the master xpub | sh#11 | none | nothing |
| I4 | BIP-39 export adds entropy | sh#11 | none | nothing |
| I5 | biptool reports success on a failed write | sh#9 | none | nothing |
| I6 | picosign loses output errors | sh#9 | none | nothing |
| I7 | Truncated UF2 reads as complete | sh#14 | none | nothing |
| I8 | NDEF URI depends on the read buffer | sh#17 | none | nothing |
| I9 | Data-plus-EOF read exposes a skipped TLV | sh#17 | none | nothing |
| I10 | mk1 encoder accepts contradictory network | sh#13 | **SH#4 SAME function** (`mk.Encode`; the origin checks were missing) | seedhammer#29 merge |
| I11 | Live-oracle runner omits the digest compare | sh#15 | none | nothing |
| I12 | Image placeholders are shell redirections | sh#16 | none | nothing |
| I13 | Equivalent passphrases derive different seeds | sh#18 | none | nothing |
| I14-I26 | Reproduced prior filings | fixed at head (closure record) | none | nothing |
| M1-M7 | Minors (M6 fixed in sh#26) | as the engrave FOLLOWUPS say | none re-found | as FOLLOWUPS say |

11-25 findings here with an 11-19 link: **SH#6 = bh-md-I6 SAME, Go port** (seedhammer#29 `c2326a3`); **SH#4 = bh-mk-I9 SAME, Go port** (`19b6075`); **SH#3 UNCERTAIN vs bh-md-C2** (`216a8af`). SH#1, SH#2 and SH#5 are new.

### Repos the 11-19 hunt did not cover

mnemonic-gui, mnemonic-refugium, refugium-wallet and rust-miniscript have no 11-19 report, so their 11-25 findings are new by definition. Cross-repo entries that appear in these reports are covered above: X7 in refugium (= bh-md-C2, refugium#248 `f8a0d9b`), and X4 / G5 in gui (= bh-mk-C1; the mk-cli release is still owed).

