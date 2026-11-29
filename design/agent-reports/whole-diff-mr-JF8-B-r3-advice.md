C=0 I=1 M=3 N=1

# Whole-diff review JF8 Part B r3: advice followed literally (0a15ce37..860ef823)

Lens: every advice text the diff adds or changes, followed literally in every case it can reach.
I worked in the review worktree at 860ef823 with the mr build from that tree, mk 0.13.0, md 0.20.3, and bash, zsh, fish and dash (dash 0.5.13.5 from /nix/store; /bin/sh is bash here).
Fixtures came from a throwaway probe appended to `jf8_pr63.rs`, built on the row helpers (`nofp_kits`, `OH2`, `OH2_TYPED`, `c13::MULTI`, `m13b_common::Up` fp/nofp/mixed, `first_card`, `oh_hot`, `rec`, `sharing`, `Fx::new(OH)`, `shifted(12)`).
The probe dumped args, stdin, stdout and stderr. I then ran every printed command by hand. The probe has been reverted and `git status` is clean.

## Critical

None.

## Important

**I-1. The bag step's `--from-md1` clause gives a command that cannot run, in both its forms.**
Location: `crates/mr-codec/src/kits.rs:2469-2490` (`from_md1_clause`); the toolkit manual repeats it (85b96273, `45-mr.md` bag step).
The text is "`mk encode --xpub XPUB --origin-path \"PATH\" --origin-fingerprint FP --from-md1 MD1`" or "`… --privacy-preserving --from-md1 MD1`", with "(XPUB, PATH [and FP] the seat's, as `md decode` of the md1 shows them)".
Scenario: run `m13b_common::Up::new(OH).fully_keyed()` (and the `md1_fps = false` and mixed variants), then follow alice's bag step for heir bob.
Followed literally, it fails at three points:
1. **`md decode` shows no XPUB.** Plain `md decode` prints only the template and `[fp/path]` origins. `md decode --json` gives each key as 65-byte hex, chain code then point, which `mk encode --xpub` cannot take. Only `md descriptor --network testnet` prints the tpubs, and the text never names it.
2. **mk cannot read the md1.** I got the XPUB from `md descriptor` and gave each md1 string as its own `--from-md1`, which is how mk-cli `group_md1_cards` expects a chunked card. mk 0.13.0 then refuses every keyed (0, 0) md1 that `mr upgrade` prints: `error: md1 input rejected: wire-format version mismatch: got 9, expected 4` (exit 2). It refuses a chunked md1 made by `md encode … --key @0=… --key @1=…` (md 0.20.3) in the same way. So this is toolchain skew, not something peculiar to mr's md1:
   - mk-cli pins md-codec 0.42.0, in both the 0.13.0 binary and mnemonic-key master at 0.14.0-dev;
   - refugium and md 0.20.3 use md-codec 0.48.4.

   An md1 that keys any seat is chunked, so the clause fails in every case where it is printed.
3. **One `--from-md1 MD1`, as printed, cannot carry a multi-string card.** Passing the whole card as one quoted value gives `codex32 decode error: character '1' not in codex32 alphabet`.

Not silent: mk exits 2. Other routes in the same sentence still work (the signer-record route, or copying a plate from a helper's or co-signer's kit). It is still an unrunnable command.
The substance predates this diff (R7-21). This diff re-issues the text and adds the `--privacy-preserving` form. Reviews r241 and r242 approved that form by reading the mk-cli 0.12.1 source and never ran it on a real md1.
Fix direction:
- name `md descriptor --network <net>` as the XPUB source;
- say "one `--from-md1` per md1 string";
- and either make mk read md-codec 0.48 md1 strings, or replace `--from-md1 MD1` with `--policy-id-stub STUB` (STUB the (0, 0) stub `mr decode` prints).

  I checked the `--policy-id-stub` substitute: it mints plates that `mr verify` passes on the up_nofp card at both seats, "confirmed by the Pubkeys TLV".

## Minor

**M-1. On a mixed md1, the `--privacy-preserving` form is chosen by the md1's declaration, not the card's, so the plate it mints is refused.**
Location: `crates/mr-cli/src/create.rs:2739-2740` (`u.md1.fingerprint(i).is_none()`) and `kits.rs:2465-2490`.
Scenario: the up_mixed fixture (row `jf8_pr63_2_upgrade_mixed_md1_names_each_form`). The md1 declares no fingerprint for seat @0, and seat @0's record gave `472e815c`, so the card declares fingerprints.
The clause prints `--privacy-preserving` for @0. Because of I-1, I minted with `--policy-id-stub 21b2400b` (the `mr decode` stub) and the XPUB from `md descriptor`. `mr verify` then refuses the plate: "plate 1 carries no origin fingerprint, and this card declares fingerprints: md cannot seat it …".
The correct form needs `--origin-fingerprint 472e815c`. `md decode` of the md1 does not show that fingerprint (it prints `@0: m/48'/1'/0'/2'`); the card's role table does.
The refusal catches it, which makes it Minor. The bare form is right only when the card itself declares no fingerprint for the seat (`card.fingerprints == false` or no Fingerprints entry), not merely the md1.
Reverse case, checked and fine: on a `--no-fingerprints` card whose md1 has fingerprints, the FP form mints a plate that `verify` passes.

**M-2. The scan refusal names the lead in units that `--min-lead` does not accept, and in `address` and `member` in a unit it cannot take at all.**
Location: `crates/mr-codec/src/current.rs:49-97`, reached through `handout.rs` `deadline_current_line` in `address.rs:193` and `member.rs:197`.
Scenario: `Fx::new(OH)`, testnet, tip (1,000,000, 1,900,000,000).
In `current … --lead 30 --min-lead 4000 --slot 0`, the refusal reads "no lead of `--min-lead` 11.0 years (the longest is 10.7 years) … or give the `--min-lead` you meant". Giving each value back:
- `--min-lead "10.7 years"` and `"10.7years"`: usage error (caught).
- `--min-lead 10.7y`: works, giving epoch 7 with a lead of 3,924 days. Rounding is consistent: N is rounded down, so feeding N back always passes. For days, `--min-lead 25d` on `shifted(12)` passes and `26d` refuses.
- `--min-lead 10.7`: silently read as 10.7 days, answering epoch 0. The guardrail drops by 365 times. No card, binding or plate changes, so this is not in the Critical or Important class.

In `address` and `member` (`--min-lead 4000`), the same text appears after "no epoch of slot 0 can be handed out: …". There `--min-lead` is "a number of days (e.g. 30)": `10.7y` and `10y` are refused with a usage error, so the reader must convert years to days.
Fix direction: print M and N in the flag's own spelling (`11.0y`, `25d`; whole days for `address` and `member`), or append "(`--min-lead` takes …)".

**M-3. A re-mint that follows a sealed heir's sheet on an `upgrade` card fails when a cold seat's fingerprint came from its record.**
Location: `kits.rs` `remint_upgrade_keys` (the signature changed in this diff); the sheet clause is `remint_sheet_keys`, `kits.rs:792`.
Scenario: up_mixed, re-minting from bob's sheet: the printed (0, 0) md1, `--keys "@1=[bb5fc9ca/48'/1'/1'/2']<xpub>"`, and the listed flags.
The run refuses: "seat 0: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint, or pass `--no-fingerprints`". The note asks to keep only "the key of every cold seat that md1 does not key". Seat @0 is md1-keyed, and its fingerprint came from a record, not from a seed (the §2 clause covers only "came from its seed").
The refusal catches it. Its own `--no-fingerprints` remedy would mint a different card, but the note names the set id to compare against, so it is not silent.
This is pre-existing text. I list it because it sits in a note this diff edits.

Control runs with the sheet's records filled in all reproduce the original set id and digest:
- up_fp: `cbbd4ae3c097d43c` / `a4fbb701f0a0b482`;
- up_nofp, with `[00000000/…]`: `31bd8cacaad70cad` / `0c43fb7ebaa221d4`.

## Nit

**N-1. The tried-children tail of the `--hot-on` note is ambiguous about where the tried children go.**
Location: `crates/mr-codec/src/history.rs:1925-1938`.
The text reads "add set S to each device line in your kit notes that lists child 24/0 of seed A, and A/12/0 as its tried, not used children".
It can be read as "add A/12/0 as …" (correct), or as "lines that list … and A/12/0" (a filter no line matches). The device-line form it must match is "; tried, not used: A/12/0" (`device_line_tried`).
Suggested wording: "…; add set S to each device line … that lists child 24/0 of seed A, and add `; tried, not used: A/12/0` to it". mr parses no device line, so this is prose only.

## Every advice text followed

| Text (abbrev.) | file:line | Inputs | What following it produced | Verdict |
|---|---|---|---|---|
| "`@1 has no key: give it as --keys @1=KEY`, KEY its mk1 plate or the record its signer exports at m/270028'/1'/1'" | create.rs:1156 | `c13::Cr::new(OH)`, no_key @1 | Added `@1=[4b79d969/270028'/1'/1']tpub…`: create exit 0, set id b9b9e6475fee1662, @1 fp 4b79d969 at the printed path | OK |
| Same, "typed @1 (stored @0) … `--keys @1=KEY` … at m/270028'/1'/0'" | create.rs:1156 | `OH_SWAPPED`, no_key typed @1 | Added `@1=<record at m/270028'/1'/0'>`: exit 0, role table "@0 (typed @1) … path m/270028'/1'/0'" with that key; the typed number and stored path agree | OK |
| Bag-step route `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH" --policy-id-stub STUB`, from the signer record, STUB from `mr decode` | kits.rs:2496 | MULTI with fingerprints, seat @2 record `[6d4a0b8f/270028'/1'/2']…` | `mr decode` prints "(0, 0) stub: 9229657a". With PATH as in the record (`270028'/1'/2'`, no `m/`), the plate is byte-identical to `m/…` and to the kit's plate line in bash, fish and dash. `mr verify` with it: plate 1 → seat @2, passed | OK |
| Same, `--privacy-preserving` form on a card without fingerprints | kits.rs:2499 | nofp_kits | Plates for @0 and @1 minted (stub 9229657a) and used in the re-mint below; set id reproduced | OK |
| Route "(the hot seat's from the hot child's record at that path, as `--hot-key` takes it)" | kits.rs:2516 | first_card (hot @0, child A/24/0) | The child record `[10f7771b/270028'/1'/0']tpubDDgVF4…` matches the kit line for seat @0 (`--origin-fingerprint 10f7771b`, the same xpub and path) | OK |
| `--from-md1` clause, FP form | kits.rs:2469 | up_fp | `md decode` shows no XPUB. mk 0.13.0: "wire-format version mismatch: got 9, expected 4" | **I-1** |
| `--from-md1` clause, `--privacy-preserving` form | kits.rs:2469 | up_nofp, up_mixed | Same mk refusal. With a `--policy-id-stub` substitute: passes on up_nofp; refused on up_mixed @0 | **I-1, M-1** |
| Sheet records `"@2=[00000000/270028'/1'/2']XPUB"` + "(`00000000` stands for …)" | kits.rs:792, 2772 | nofp_kits, carol's sheet | Re-mint with the plates for @0 and @1, `@2=[00000000/…]<xpub from carol's seat-key line>` and the sheet's flags: exit 0, set id cce9c44d82493937 (same) | OK |
| Sheet records, typed numbering `"@0=[f422b5bc/270028'/1'/1']XPUB"` | kits.rs:2799 | OH2_TYPED, carol=A,C | Re-mint with `@1=<plate of stored 0>`, `@0=…/1'/1'`, `@2=…`: set id fdf7e9fdac3fbe80 (same). The record text prints identically in bash, zsh, fish and dash | OK |
| Sheet records on `upgrade` (stored numbering) | kits.rs:792 | up_fp, up_nofp | Re-mint with the printed md1 + the sheet's record: set id and digest the same (also the same without the record, since the md1 keys @1) | OK |
| Re-mint note on `upgrade` with a seat's fingerprint from its record | kits.rs (remint_upgrade_keys) | up_mixed | Re-mint refused: "seat 0: no master fingerprint known …" | **M-3** |
| Scan refusal "… `--min-lead` 11.0 years (the longest is 10.7 years): … or give the `--min-lead` you meant" | current.rs:49 | Fx OH, `--lead 30 --min-lead 4000 --slot 0` | `10.7y` → epoch 7 (3,924 days). `"10.7 years"` → usage error. `10.7` → 10.7 days, epoch 0 | **M-2** |
| Same, default "30 days (the default) (the longest is 25 days): move to a new set" | current.rs:49 | shifted(12) at 1,256,000 | `--min-lead 25d` → epoch 12, lead 25 days. `26d` refused, with the tail | OK |
| `address` / `member` repeat "no epoch of slot 0 can be handed out: …" | handout.rs:203; address.rs:193; member.rs:197 | Fx OH, `--epoch 2 --min-lead 4000` | Both print the years text. `--min-lead 10.7y` is refused ("a number of days"). `3900` gives the pre-existing `mr current … --min-lead 3900` line | **M-2** |
| Rerun line "these plates are for a test network; rerun with `--network signet`, `--network testnet` or `--network regtest`" (seat notes without their tail) | seat.rs:546-620; export.rs:2298-2360; plates.rs:1758 | Fx OH on mainnet: testnet plate @0, seed B | verify, export and member each failed on mainnet. Rerunning with `--network testnet`: verify passed, export exit 0, member exit 0. The stdout copy in export keeps the tail | OK |
| Set-aside line folded into the seat's note ("plate 1 at m/270028'/1'/0' is this seat's path on a test network") | seating.rs:4409 | same | The note names the plate, path and network. Following the rerun line clears it | OK |
| Member recipe `--seeds "GIVEN_SEED_1,GIVEN_SEED_2"`, (1) and (4) | member.rs:485 | Fx OH, `--for-spend`, seeds A and B (ms1) | Substituted in order and run in bash, zsh, fish and dash: four identical `import.json` files (descriptors with fps 5bd0c5f2 and 59ead534) | OK |
| `--hot-on` note "child 24/0 of seed A is already on a device: load nothing; add set S to each device line … that lists child 24/0 of seed A" | history.rs:1925; hotrun.rs:1028 | first_card, then round_1 `--hot-on` | No name asked, no words, no device line or merge line. The first card's kit has "device Alice's phone: child 24/0 of seed A; sets 6c264f4d63107214", so the note's target exists. The hot_on output has no empty `device :` text | OK |
| Same, "…, and A/12/0 as its tried, not used children" | history.rs:1932 | record run with `--hot-on` and a tried 12/0 | Printed as quoted. Ambiguous phrasing | **N-1** |
| "set X is compromised" alone (no child entry) | history.rs:1911 | cold card X as `--compromised` | Kit line "set b9b9e6475fee1662 is compromised". `--hot-on X` is refused (exit 1, "seed A's hot-child history is missing …"), so dropping "never pass `--hot-on`" loses nothing | OK |
| "hot child 24/0's letter C comes from the word given in `--hot-record` alone …: the closing sitting's `mr verify --hot-record` with seed A checks it" | hotrun.rs:1009 | rec10c (`A/24/0=cash`) and the same run with `=dash` | Closing-checklist command with seeds A and B and the hot and B records: `cash` → "verify: passed for hot child 24/0's parentage". `dash` minted a card with letter D (exit 0), and the closing verify refused: "its letter differs …" (exit 1). The advice catches the wrong letter | OK |
| "hot child: … for the hot device" without the stderr tail under `--hot-on` | hotrun.rs:983 | hoton | The line ends "for the hot device", and no words are on stderr | OK |
| Manual (85b96273) example texts: "has no key", scan refusal, sheet records, GIVEN_SEED, hot texts | toolkit `45-mr.md` | as above | Each matches the binary's output for the matching fixture, character for character, where I compared them (`typed @1 (stored @0) …`, `11.0 years … 10.7 years`, `GIVEN_SEED_1,GIVEN_SEED_2`). The bag-step text carries I-1 | I-1 only |

## Verified

- Worktree at 860ef823 is clean after the probe was reverted (`git status --short` is empty). The target dir `/scratch/code/shibboleth/review-target-jf8b-adv` and the probe outputs are deleted.
- The mk / md version skew behind I-1 was reproduced independently of mr: `md encode` (0.20.3), keyed with two tpubs, makes a chunked md1, and `mk encode --from-md1 <each chunk>` (0.13.0) refuses it with "got 9, expected 4". Lock files: mnemonic-key `md-codec 0.42.0`; refugium `md-codec 0.48.4` (git rev 6cf6599a).
- Every re-mint control reproduced its original set id: nofp cce9c44d82493937, OH2_TYPED fdf7e9fdac3fbe80, up_fp cbbd4ae3c097d43c, up_nofp 31bd8cacaad70cad.
- I found no advice text that, followed literally, gives a wrong card, a wrong seat binding, or a plate or record for the wrong key or path that mr then accepts.
