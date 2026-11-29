architect claude-opus-5-5: 2 answered; 0 prior rulings changed
Claude Opus 5.5 (claude-opus-5-5), Refugium architect. Brief: coordinator `briefs/architect-refugium-os-freeze-walk.md`.
Note `design/DESIGN_refugium_os.md` @e46308fe (FROZEN). Nothing committed; no file changed but this report.

## Checks run (machine, not read)
- `mr --version` = `mr 0.1.0-alpha.1 (4e927cc7)`. `mr create --network signet --template-preset owner-heir --height 1
  --time 1 --root-label-set-id` -> "mr: `--root-label-set-id` labels a root plate: give it with `--root -`", rc=2
  (r2 I-3 confirmed; refusal at `rootrun.rs:169-172`).
- Re-run determinism (for I-3): `git archive e46308fe2` copy at `/scratch/cache/arch-freeze-walk`, added test
  `fi7_kits::arch_freeze_walk_set_id_flag_changes_no_card_byte` (fixture j1 run twice, flag off/on), `cargo nextest run
  --locked -p mr-cli --test cli_tests` (cargo 1.85.0 = pin): "stdout lines 319 vs 319; differing 2 / 2",
  "lines containing mr1: 9 vs 9" (equal), same set id; the 2 lines are `kit alice: label root 1's plate "…"` and the
  offline-guessing note. PASS 2/2 (with `fi_kits_root_plate_plain_label_with_set_id`). A characterisation, not a RED row;
  its control is `assert!(!only_b.is_empty())` (the flag must change output), which held.
- UI spec (rw 02fa78a) `SPEC_ui_refugium_wallet.md` L4066-4067: "A cheap-wallet-only setup (the default)"; L4219 step 7
  "Closing sitting … on the offline computer"; L1348 `hot_child` "the closing sitting's parentage check".
- Spec L14510-14513: the letter is "the top 4 bits of its entropy" for "Every BIP-39 seed" (any length);
  L14627-14640: `create` refuses a given 12-word seed without `--accept-12-word <n>`.
- `error.rs:625-628` root_passphrase_line "heirs' plates carry no passphrase" (M-4 confirmed); `hotrun.rs:110,124`
  push `--compromised` and `--supersedes` history (M-1 confirmed); `history.rs:683-692` floor 15 ->
  `HotChildExhaustedAll`, floor 0..14 -> `HotChildExhaustedFloor`, no floor and no free letter -> `HotChildNoFreeLetter`.
- `unshare -rnm true` rc 0 here. mr CI Linux jobs run `["self-hosted","Linux"]` or `ubuntu-latest` (ci.yml `runs-on`).

## Q1. Must-decides for the W1 spec author (P = product point for Brian; T = technical)

**1. r2 I-1, `verify` has no plate selector, no result record, no hot `verified` (note L231-232, L369, L563). P.**
What it does: after the session, a holder types one plate (the ms1 string or words on paper or steel) and its
passphrase, and mr-sitting checks it against the key records the session wrote. Terms: *plate* = the recorded backup of
one seed; *`verified no`* = the session skipped that plate's check by typed acknowledgement (M6). Nearest ordinary case:
in the session every plate is checked before the hand-back is written (§2.8). Options: (a) selector optional, compare
with every block; (b) selector required `--key <L> | --root <n> | --hot`, one plate per run; (c) as (b) plus a printed
result code. **Recommend (c).** Selector required (exit 2 without it, listing the plan's blocks), any block may be
checked (yes or no), exit 0 match / 1 mismatch; on a match it prints `verify code <8 hex>` = first 8 hex of SHA-256 of
`refugium-verify 1`, the I2 `plan-sha256`, the block id and the block's fingerprint; mr-gui recomputes it and, when the
holder types it, clears that key's warning in mr-gui's own file. B38 ("writes nothing") holds; I2 keeps its `no`. The
`hot` block gains `verified yes|no` (T sub-point). Why: (a) makes exit codes ambiguous over several blocks; a plain
"I verified" click records a check that may not have run (a false PASS in mr-gui's record); the typed code follows the
UI's closing-sitting precedent (UI L4219 "the user types each run's result code"). For the holder: one 8-character
code typed into mr-gui per later-verified plate. Rejected: a result file (contradicts B38).

**2. r2 I-2, verify-later needs I1/I2 that kit holders lack (note L369). P.** Today the note has the kit notes print
the command, but `create` prints the kits, never learns `verified no`, and the command needs two files only mr-gui
holds: a printed command that fails as printed for an heir at home. Options: (a) ship I1+I2 with each such kit (r2);
(b) verify-later only where mr-gui and the files are; kit notes print nothing; (c) a card-based form. **Recommend
(b).** mr-gui's per-key warning carries a "Verify this plate" action that spawns `mr-sitting verify --plan <I1>
--hand-back <I2> --key <L>` (I6 spawn rules) on the machine holding the set's files; the kit notes and `create` are
unchanged; drop "the kit notes name both, by plate kind" from L369. Why: no `create` change, no new kit files (I1 names
every person and role, I2 every xpub), and the plates are with the creator until handed out. For the holder: a plate
already given away is verified only by bringing it back to the creator's machine, or the warning stays (M6 lets the
set mint anyway). Rejected (a): files in a paper kit are not runnable; (c): a new verify form for a rare case.

**3. r2 I-3, B39's set-id label has no producer (note L591-595, L687-689). T. B39 STANDS as ruled.** Recommend:
`create` accepts `--root-label-set-id` with the public root input (`--root-record`, B30) as with `--root -`. After
`create` accepts the card, mr-gui offers the label (B39); on yes it runs the same `create` command again with the flag
added, requires the same set id and byte-equal card strings (shown above: only 2 stdout lines change), shows T24's
warning, and uses the second run's kits. Under the flag the kit keeps the default-label line and adds the plain label as
a separate line "beside root <n>'s plate" (B39; the spec's "in place of" text at L15196-15206 changes, the §4 erratum
already owed). Rejected: mr-gui composing the label from `error::plain_label` alone, because the kits `create` already
printed would then omit "this run put the set id on root <n>'s label: the labelled plate is not deniable either"
(`kits.rs:3490-3491`, `error.rs:882-893`): wrong kit notes.

**4. r2 M-1 (L506-508). T.** Accept r2's text: the floor also counts the `--supersedes` card and each card a
`--compromised` value names (`hotrun.rs:110,124`).
**5. r2 M-2 (L373, L559). T.** Accept: a `letters none` root that no `grown root <n>` key uses is refused at export.
**6. r2 M-3 (L314). T.** Accept: `PUBLISHED_TEST_SEEDS` compares entropy bits 4-255 (holder bits), not all 256.
**7. r2 M-4 (L693). T.** Accept: the erratum names `error.rs` L357's line and `root_passphrase_line` (L625-628).
**8. r2 M-5 (L497-503). P (second half).** T half: `hot-seat @<j>`'s path must equal the last `hot-path`; mr-sitting
refuses otherwise. P half, "may the cheap phone wallet grow from a seed the holder brings?": a *hot child* is a seed
derived (BIP-85) from one cold seed L, loaded on a phone for small spends; a *brought* seed is one the holder already
had, whose letter is unknown until it is typed in the session. Nearest ordinary case: plain `create --hot-child L:12`
needs L's letter, which the holder of a brought seed does not know. Options: (a) refuse at export; holder runs a second,
hot-only session after the first reveals the letter (retypes the brought seed); (b) I1 names the parent by person and
role (`hot ? <len>`, `hot-parent <person> <role>`) and carries a per-letter floor table `hot-floor-by-letter` that mr-gui
computes from the same history input; mr-sitting picks the row once the letter is read. **Recommend (b)**: one session,
no 24-word retype; build cost is one table, computed by the function mr-gui already runs per letter.
**9. r2 M-6 (L622). T.** CI preflight `unshare -rnm true` as the parity job's first step, failing the job (never a
skip). Fallback where it fails: `sudo unshare -nm` on GitHub-hosted runners. Any sysctl or sudo change on the
self-hosted Linux runner is **Brian's alone**.
**10. r2 M-7 (L369). T.** Drop "For a root plate `mr-sitting child --check` … also serves": with item 1 the one
command is `mr-sitting verify --root <n>`, which checks xpubs, not fingerprints only. Smaller text; tie-break.
**11. r2 N-1 (L508-510). T.** Accept: mr-gui writes a `hot` line only when it will give `create` a history input
(`--first-hot-child` or a card); `hot-floor none` then means only "no input names one".

**12. O3, passphrase on a grown seed or hot child (note L666-671, B29). P (kit wording only).** T parts: the verify
step regrows the child from the root plate, then asks that key's own passphrase (asked for every grown key, empty =
none) and compares with I2's fingerprint, which is with passphrase; I2 `root` `child` fingerprints are the seat
fingerprints (with passphrase), as the card's; the creator's root-plate stand-in is unchanged (the plate still
regrows the words; the passphrase is kept as any passphrase). Hot child's passphrase: the holder types it into mr-gui's
hot wallet with the words (M12), checked against I2's `hot-key` fingerprint. P part: do kit notes ever say a grown seed
has a passphrase? Nearest ordinary case: a drawn seed's kit says "seed <L>, with its passphrase, has master fingerprint
<fp>" whether or not it has one (spec L15316-15322). **Recommend the same for grown seeds** plus the parity line
"load these words with the passphrase this seed was given when it was made, or with none if it was given none" (L626).
For the holder: notes never reveal whether one exists; an heir regrowing must remember whether one was set. B29's
warning text: the spec author's, Sonnet-proof.
**13. O5, 12-word brought seeds (note L673-675). P.** The letter rule applies unchanged (spec L14510-14513, any
BIP-39 seed); `create --keys-file` never sees the length. Nearest ordinary case: `create --seeds` refuses a 12-word seed
without `--accept-12-word <n>` and prints "only for a seed whose word 1 came at random; a chosen word 1 leaves 117
random bits: make a 24-word seed instead" (L14634-14638). **Recommend:** mr-sitting asks the same consent per 12-word
brought seed, with that text, once (y/n), refusing the seed on no. For the holder: one question per 12-word seed.
T: a 12-word ms1 is accepted iff `ms_codec` reads a 16-byte entropy payload (`seeds.rs:414ff` delegates); spec states it.

**14. r1-STOP: hot child with no hot seat. T.** The UI's default setup is cheap-wallet-only (UI L4066-4067), which
note L501 ("A `hot` line requires the three lines below") cannot express. Recommend: `hot-seat` optional; absent, the
`hot-path` lines are the four accounts only, I2's `hot` block has no `hot-seat`, mr-gui omits `--hot`.
**15. r1-STOP: hot-floor 15. P.** *Floor* = the highest child index seed L has already used (16 indexes, 0-15);
*hot-taken* letters = letters already on the card. Floor 15 is known at export: mr-gui refuses to export and shows
`HotChildExhaustedAll`'s text (pick another cold seed). Floor 0..14 with no free letter is found only in the session
(`HotChildExhaustedFloor`). Nearest ordinary case: `create` prints the same refusal and stops. **Recommend:** mr-sitting
asks once "try <other length> words?" (same floor, other letters; the error text's own advice); yes -> I2 records the
length used and mr-gui takes the length from I2; no or exhausted again -> the cold keys finish, I2 has no `hot` block,
and mr-gui asks for another parent and a hot-only session. Grammar becomes `hot-floor <none|0..14>`.
**16. r1-STOP: who runs the closing sitting. P.** The record route makes `create`'s checklist require a parentage
check with seed L before the first deposit (spec L19749-19773, `mr verify` parentage form; UI step 7). Options: (a)
the open session runs it; (b) a later run where the holder types plate L again; (c) skip (unsound: it is the only proof
the hot child descends from L). **Recommend (a), fallback (b).** After writing I2, mr-sitting waits (it already waits for
engraving before the wipe, §2.7) when the plan has a `hot` line; mr-gui runs `create` and writes a public file (card,
hot record, history inputs as given); mr-sitting runs `mr_codec::app::verify`'s parentage form with seed L from RAM,
shows pass/fail and writes a public `closing` file mr-gui reads; then the holder ends the session. If the session ended
first, the holder runs the command `create`'s checklist prints, typing plate L. For the holder: no retype in the normal
path; the session stays open until `create` is done. With no `hot` line, nothing waits.

## Q2. Walk script: "walk refugium-os" (signet, people Alice creator, Bob cosigner, Carol heir, Dave heir)
1. Alice in mr-gui on the stick: root 1 grows B (Alice) and D (Carol); Bob draws C; Dave brings his own words; phone
   wallet from B, default (no hot seat). Probe: Alice picks Dave's brought seed as the phone wallet's parent -> **item 8**.
   Probe: B already made 15 phone wallets -> export refused, **item 15** (export half). Seatless default -> item 14 (T).
2. Alice clicks Export; a terminal opens with mr-sitting. Probe: she runs it on a networked signet laptop instead
   (warning, proceeds); on mainnet (refusal, B2 sentence). Settled; watch only.
3. Root 1: Alice rolls a die about 142 times, hand method. Probe: she rolls 3 extra -> refused, names count.
4. Passphrase prompts for root 1, then for grown B and D (B29 warning shown). Probe: Carol wants one on D -> what her
   kit says -> **item 12**.
5. Bob tosses 252 coins for C. Probe: he types a published test vector -> refused (item 6, T).
6. Dave types his 12 words -> **item 13** consent question. Probe: his letter is B -> refused, re-plan in mr-gui.
7. Phone wallet derived from B. Probe: no free letter at this length -> **item 15** (session half).
8. Engrave from the RAM file: root plate (default label), C, D, Dave's optional. Probe: SeedHammer jams on D.
9. Verify each plate from steel. Probe: Carol has left; Alice skips D with the typed acknowledgement -> `verified no`;
   Alice skips the phone wallet's plate -> hot `verified` line (item 1 T).
10. Hand-back written; mr-gui reads it, shows D's warning, runs `create`; card accepted.
11. mr-gui offers the set-id label (B39, item 3). Probe: yes -> T24 warning, kits show both labels; no -> nothing.
12. Closing check in the still-open session -> **item 16**. Probe: Alice closed the terminal at step 10 -> fallback.
    Then the session ends and wipes.
13. Next day Carol brings plate D: Alice clicks "Verify this plate" -> types D and its passphrase -> types the code into
    mr-gui -> **item 1**. Probe: Carol is 500 km away with her kit only -> **item 2**. Probe: wrong passphrase -> exit 1.
14. Alice types the phone wallet's words and passphrase into mr-gui's hot wallet (item 12, hot half). Probe: a typo in
    the passphrase -> fingerprint mismatch against I2's `hot-key`.

## Essential files
- `/scratch/cache/wt-mr-refugium-os/design/DESIGN_refugium_os.md`: L225-232, L357-376, L428-519, L521-565, L585-595
- `/scratch/cache/wt-mr-refugium-os/design/agent-reports/review-refugium-os-note-r2.md`: L1-46
- `/scratch/cache/wt-mr-refugium-os/design/SPEC_refugium_mr1.md`: L14510-14513, L14627-14640, L15196-15215, L19294-19330, L19749-19773
- `/scratch/cache/wt-mr-refugium-os/crates/mr-codec/src/kits.rs`: L2285-2297, L3484-3492; `error.rs`: L625-636, L672-684, L882-893; `history.rs`: L666-692
- `/scratch/code/shibboleth/refugium-wallet/design/SPEC_ui_refugium_wallet.md`: L4066-4067, L4219

product points: 7; technical: 9
