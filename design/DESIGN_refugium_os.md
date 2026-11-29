# refugium-os: the offline system (umbrella) and W1, `mr-sitting`

Status: design note, draft 2, 2026-11-15. Author: Claude Opus 5.5 (claude-opus-5-5); draft 2 folds
Brian's rulings B28-B34 and M1-M17 (fold by Claude Sonnet 5.5, claude-sonnet-5-5). The fold of
review r1 records B35-B39: B35 confirms the TUI form (§2.2); B36 rules O4, `ID=mr-sitting-stick` in
`/etc/os-release` and the kernel release suffix `-mr-sitting` (§1.5, §2.9 and §3 O4 do not carry the
values yet: FOLLOWUPS `os-note-r1-n1`); B37 puts `hot-parent-passphrase` in I2 (§2.6, §2.12); B38
adds `mr-sitting verify` (§2.3, §2.8); B39 offers the root plate's set-id label after `create`
(§2.13).
Branch `design/refugium-os` from mr master 4e927cc7. Next: an optional single critique, then
the W1 spec (Sonnet-proof) from chapter 2 of this note.

Rulings are cited "B<n>" and notes "N<n>" (coordinator `status/brainstorm-seed-utility.md`,
B1-B39, N1-N5; the must-decides of draft 1 are "M1"-"M17", all decided there). Recon reports (coordinator `agent-reports/`): "RS" =
`recon-setup-workflow-secret-entry.md` (its Q1-Q6, C1-C9, O1-O10), "RD" = `recon-offline-distro.md`,
"RU" = `recon-distro-satellite-usb.md`. "Spec" = `design/SPEC_refugium_mr1.md` at 4e927cc7,
"DN" = `design/DESIGN_w14_refugium_roles_seeds.md`. Installed `mr 0.1.0-alpha.1 (4e927cc7)` was run
for every claim about current `mr` behaviour. Brian decided every draft-1 must-decide (M1-M17;
"approved" means draft 1's recommendation as written); the body states each as decided and cites
"M<n>" or "B<n>". §3 now lists only the points the rulings themselves raise, marked **[O<n>]**
where they arise.

---

## 1. Umbrella

### 1.1 What refugium-os is

refugium-os (B26) is the offline half of Refugium: the tools and the boot medium on which a
holder makes seeds, engraves plates, and (later) watches the chain without a network. It is
planned as a whole now and built item by item (B12); before v1 nothing has to be restricted to
offline mode, because no mainnet funds exist yet (B12). At v1, mr-gui runs on the `mr-sitting-stick` during
setup (N1, settled 2026-11-15 14:39).

There are TWO images (B32, B33). The **`mr-sitting-stick`** holds secrets: seed making, verify,
engraving by BOOTSEL, and mr-gui to build the plan; it has no Bitcoin Core, no satellite, and its
kernel drops network and DVB drivers. The **node image** holds no seed: pruned Core (B11), the
satellite on all three inputs (B9), blk sneakernet import, and PSBT signing through a hardware
signer such as a Coldcard, attached directly or via SD card. mr-sitting is Linux only (M13): it
runs on the stick and on Linux test machines.

### 1.2 Work items

| Item | What | Order | Depends on |
|---|---|---|---|
| W1 | `mr-sitting`: the offline helper binary in the mr workspace, Linux only (B14, B24, B27; M13) | 1st | mr_codec |
| W2 | mr-gui side: build the plan, export it, spawn W1, read the hand-back; remove the Sitting build's secret screens (B5) | 2nd | W1's formats (I1, I2) |
| W3 | Distro base, two images (B32, B33): the `mr-sitting-stick` (W1, mr-gui, engraving; no Core, no satellite, no network or DVB drivers) and the secret-free node image (the node tools of W4, W5, W7) | 3rd | W1, W2 |
| W6 | SeedHammer engraving from the `mr-sitting-stick` over USB BOOTSEL (B7, B10) | 4th | W3, I3 |
| W4 | Pruned Bitcoin Core on the node image, blocks by sneakernet (B9, B11) | 5th | W3, I4, I5 |
| W5 | Bitcoin Satellite on the node image, all three inputs (B9) | 6th | W4, N3 |
| W7 | PSBT signing on the node image through a hardware signer (B33); label and order [O1] | after W4 [O1] | W3, W4 |

Order W1 -> W2 -> W3 -> W6 -> W4 -> W5 (coordinator breakdown, per B12); W7's place is [O1].

### 1.3 Shared constraints (bind every item)

- **S1 Entropy rule.** Refugium never generates seed randomness: the holder supplies every draw
  (spec L28963-28968, L14870-14872 "`mr` never draws randomness"). W1 only arranges draws with
  chosen bits and derives BIP-85 children. Test fixtures are fixed strings in the repo, never
  generated at run time.
- **S2 mr-gui holds no secret** but the hot wallet's seed (B5; UI D13). No seed, draw or
  passphrase crosses I1 or I2.
- **S3 mr receives no secret from the GUI flow.** The hand-back drives `mr create --keys-file`
  with no secret input (B17). Removing `create`'s `--seeds`, `--root`, `--passphrase` is decided
  later, at W1 parity (B17).
- **S4 One seed per role** (B13): the key set lists one key per (person, role). Roles are
  Creator, Co-signer, Heir, Executor (B23); an executor may hold no key.
- **S5 Secrets live in RAM and on screen only** (B21), wiped at session end; nothing secret
  persists. Every seed is recorded or engraved, then verified, before the session ends (B21, B22).
- **S6 Secret input on stdin or the TUI, never argv**; secret files only in the RAM session
  directory (Brian 2026-10-19, FOLLOWUPS `mr-create-seeds-from-file`; S5).
- **S7 Network rule for W1 only** (B2, B34, M3): on the `mr-sitting-stick` no network test runs;
  off the stick, mainnet is refused with B2's typed override, and signet, testnet and regtest warn
  and proceed. Elsewhere the 11-07 rule (warn, assume offline, proceed) stands. Detail in §2.9.
- **S8 The `mr-sitting-stick` is offline by construction at v1**: its only network device is
  `lo`, and its kernel has no network and no DVB drivers (B33; RD Q4; RU Q2), asserted in CI (W3).
  The node image is exempt: the satellite inputs may need other netdevs there (RU Q2, Q3).
- **S10 The node image holds no secret** (B33): no seed, draw or passphrase is ever typed into or
  stored on it. Signing runs on the hardware signer, never on the node image.
- **S9 Signet only for every test seed and every example.** Examples in this note use
  placeholders, never real words, flips or keys (the toolkit manual's root lint, spec L14899ff,
  refuses root-shaped text; this note follows the same discipline).

### 1.4 Interfaces between items

| Id | Interface | Producer | Consumers | Defined in |
|---|---|---|---|---|
| I1 | **Key-set plan file** (public) | W2 mr-gui | W1 `mr-sitting sit` | §2.11 |
| I2 | **Hand-back file** (public, mode 0600 for privacy) | W1 | W2 mr-gui; `mr create` (via mr-gui's command); W3 (location) | §2.12 |
| I3 | **Plate payload file** (secret, RAM only, on the stick) | W1 | W6 engraving tool; W1's own screens | §2.13 |
| I4 | **Block import file set** (public, untrusted) | W4's online export script (macOS, Linux, Windows) | W4 Core on the node image (`-loadblock`) | W4 stub |
| I5 | **Mount rules** for removable media | W3 | W4 (block drive, node image), W7 (SD card, node image), W6 (BOOTSEL UF2 drive, stick), W2/W1 (plan/hand-back by USB drive, stick) | W3 stub |
| I6 | **Spawn contract** mr-gui -> mr-sitting (argv of public paths only, cleaned environment, terminal) | W2 | W1 | §2.3 |
| I7 | **Satellite block feed** over `lo` (node image) | W5 | W4 Core | W5 stub |

### 1.5 Stubs W2-W6

**W2 mr-gui side.** Scope: build the key-set plan (people, roles, letters, which keys grow from
which root, seat paths), write I1, spawn W1 (I6), read I2 back, compose `mr create` with
`--keys-file`, `--seat-map`, `--role` from it; delete the Sitting build's secret screens (B5;
rw `crates/mr-gui/src/sitting/`). Binding: B3, B5, B13, B17, S2. Open points: RS C3 (tr in Build
my own), C4 (decision order), C6/C9 (minor wording); pre-v1, which terminal it spawns on a Linux
machine it does not control (fallback: show the command to run; on other systems mr-sitting does
not run, M13). Decided: the hot seed is shown on `mr-sitting`'s screen and typed once into mr-gui's
hot wallet, never in I2 (M12); mr-gui may mint with a `verified no` key, with a per-key warning
(M6); the signer-vs-card check is made at signer registration, before the first address (M9; §2.10).
Open: how a hot child's own passphrase reaches mr-gui's hot wallet ([O3]).

**W3 distro base, two images (B32, B33).** Common base: an own kernel built with no network
drivers (`CONFIG_NETDEVICES=n`, `CONFIG_MODULES=n`; RD Q4 inference, to be checked against the chosen
LTS Kconfig), no swap, `/run` and `$XDG_RUNTIME_DIR` on tmpfs (S5), and the I5 mount rules:
removable media mounted only on request, read-only for untrusted media, `nosuid,nodev,noexec`, no
automount; USB serial only as CDC-ACM, never CDC-ECM or RNDIS (N5).

- **`mr-sitting-stick`** (holds secrets): W1 + mr-gui (to build the plan) + the engraving tools;
  no Core, no satellite, no network or DVB drivers; no networking at all (plan and hand-back move by
  USB drive, SeedHammer jobs by BOOTSEL, B34). A terminal emulator with scrollback off and no
  accessibility bridge for W1 (§2.2). It carries the markers §2.9 detects: the `/etc/os-release` ID
  and the `uname -r` suffix (values [O4]). CI asserts `/sys/class/net` = {`lo`} (RD Q7) and no
  network or DVB driver module is present (S8).
- **Node image** (no secret, S10): pruned Core with an encrypted persistence partition of 32-64 GB
  (B11), the satellite stack (W5), the blk import (W4) and PSBT signing (W7). Its kernel carries
  whatever network and DVB drivers the satellite inputs need (RU Q2, Q3); how far its network
  device set is otherwise constrained is [O2].

Binding: B6 (idea, base not ruled), B8, B11, B12, B32, B33, B34, N1, N5. Recommendation (technical,
after RU Q6): Debian live-build plus an own kernel, because the satellite stack is packaged there and
the kernel stays ours; do not fork Bails (RD Q1/Q7, RU Q6). Open: base choice confirmation (B6 says
"idea, not decided"); hardware generations to support (RU Q5 item 4).

**W6 engraving.** Scope: from the `mr-sitting-stick`, turn I3 (ms1 seed plates) and `create`'s public plates
(mr1, mk1, md1) into SeedHammer jobs delivered as a BOOTSEL flash blob via picotool over usbfs,
one button-held replug per job (B7, B10; RU Q1, from mnemonic-engrave
`design/MNEMONIC-INTEGRATION.md:38-46` and `SPEC_encrypted_payload_delivery.md:22-30`). NFC is
low priority (B7). Binding: B7, B10, I3, I5. Open: whether the encrypted USB delivery may carry
ms1 entropy at all (`me` refuses ms1 for NFC, "seed entropy never travels over RF", RD Q5; a cable
is not RF, but the fork's rule must be read before W6 is specified); the SeedQR on ms1 plates (UI
D15) is rendered from the ms1 string, so I3 carries no separate words.

**W4 pruned Core.** Scope: on the node image, Core pruned on the persistence partition (B11), coins found with
`scantxoutset` (a UTXO-set scan; Core master `src/rpc/blockchain.cpp` L2272-2273 "Scans the unspent
transaction output set for entries that match certain output descriptors"), and a prompt "fetch
every block since height H" answered by sneakernet (B9). **Method (N4, checked):** `-loadblock=<file>`
"Imports blocks from external file on startup" (Core master 64a7c7cbb9 `src/init.cpp` L503), but
it calls `LoadExternalBlockFile(file)` with no unknown-parent map (`src/node/blockstorage.cpp`
L1256), so a block whose parent is not yet known is skipped, not kept (`src/validation.cpp`
L5081-5086, L5150). Raw `blk*.dat` copied from an online node are in arrival order and may hold
out-of-order blocks, and a fresh blocksdir is XOR-obfuscated (`-blocksxor`, `src/init.cpp` L483-486;
`xor.dat`). So the export script writes **height-ordered** files, as Core's own
`contrib/linearize` does (`linearize-hashes.py` then `linearize-data.py`, which reads `xor.dat`,
L79-84), covering heights H+1 to the online tip; the node image imports them with `-loadblock` and
validates every block. **Constraint: the import files MUST be height-ordered** (I4 finding; a script
that copies raw `blk*.dat` imports a partial chain silently). Binding: B9, B11, N4, N5, I4, I5. Open: Core release cadence on an offline
image (RU Q5 item 1); whether a pruned node's import needs `-prune` tuning (inference, unchecked).

**W5 satellite.** Scope: Bitcoin Satellite on the node image, on all three inputs, Novra S400, TBS
USB and RTL-SDR (B9, B33). The S400 and TBS conflict with `lo`-only no longer: the stick has none
of this and the node image is exempt from S8. Facts (RU Q2, Q3): only the SDR path keeps netdevs =
{`lo`} (UDP from tsduck stays on 127.0.0.1); TBS needs a `dvb0_0` netdev and out-of-tree drivers;
the S400 needs Ethernet; bitcoinsatellite is frozen at
v25 (2023-06-13). Technical lean: current Core as validator, bitcoinsatellite as a loopback-only
block receiver peered over `lo` (RU Q3, untested). Binding: B9, B33, S10, I7. Open: licence review of the fork's non-MIT files (RU Q3); SDR signal margin.

**W7 PSBT signing (label provisional [O1]).** Scope: on the node image, hand a PSBT to a hardware
signing device such as a Coldcard, attached directly or through an SD card, and take the signed PSBT
back (B33). The node image holds no seed (S10); the signer holds the key. Binding: B33, S10, I5. Open:
where the PSBT is built, which signers, the SD-card file names, and W7's order ([O1]).

---

## 2. W1: `mr-sitting`

### 2.1 Scope and what it replaces

`mr-sitting` (B24) is a separate package and binary in the mr Cargo workspace, sharing `mr_codec`
by path (B14, B27). It is a v1 product for real holders (B1). It:

1. reads a key-set plan (I1) and, per key, takes the holder's draws or existing seed, or grows the
   key from a root; derives each seat's public key; shows each secret on screen and writes plate
   payloads to a RAM file (I3);
2. runs the verify step (B21, B22) and writes the public hand-back (I2);
3. carries the functions of `mr root` and both modes of `mr child` (B15, B16), so those verbs can
   be removed at parity (§2.14).

It replaces the Sitting build's secret screens of mr-gui (B5) and the S5 "run these commands in a
terminal" steps (RS Q3). It is not an `mr` verb, so "No new mr verb" (DN §3.7) stands; it
overrules S5's U6 ("no draw-entry helper") with B1/B3 (B14).

All mr_codec calls follow the codec's calling convention: an explicit network on every call, on a
thread with at least `par::STACK_BYTES` (64 MiB, `crates/mr-codec/src/par.rs` L31) of stack
(mr CLAUDE.md hazard).

### 2.2 Form: a full-screen terminal program, not a windowed GUI (N2)

**Decision: a full-screen TUI on the terminal's alternate screen, with a line mode when stdin or
stderr is not a terminal.** B3 allows a separate windowed GUI "only if that is more secure". It is
not:

- **Clipboard.** The Slint problem was clipboard handling (B4). A windowed toolkit's text inputs
  implement copy and paste and talk to the compositor's clipboard; a TUI calls no clipboard API.
  A terminal still lets the holder select text; the TUI turns on mouse reporting so a plain drag
  selects nothing (terminals keep a modifier-drag override, so this is friction, not a lock).
- **Copies in memory.** Slint `SharedString` copies of draws, passphrase and words cannot be
  zeroized (rw FOLLOWUPS `w14s4-m-slint-secrets`). A TUI owns its buffers and zeroizes them.
- **Accessibility export.** GUI toolkits export widget text to the session's accessibility bus
  (inference: Slint through AccessKit/AT-SPI; GTK and Qt likewise; to verify in W3). A terminal
  emulator may too (VTE does, inference), so W3 ships a terminal with none, chosen and checked there.
- **Scrollback.** A line program leaves words in scrollback (today `mr root` does). The alternate
  screen keeps no scrollback in common emulators, and the TUI clears it before leaving. Line mode
  (pipes, tests) is for tests and scripts; when it runs on a terminal it prints the history-off
  line first, as `mr root` does (spec L15053ff).
- **Spawn environment (I6).** mr-gui spawns the terminal with an emptied environment plus `PATH`,
  `TERM`, `LANG`, `XDG_RUNTIME_DIR`, so no `LD_PRELOAD` or similar is inherited; argv carries only
  public paths. On the stick the terminal is W3's; pre-v1 mr-gui uses a configured terminal or
  shows the command for the holder to run.
- **Logging terminals.** `tmux`, `screen` and `script` record output. The TUI detects `$TMUX`,
  `$STY` and a parent `script` where it can and warns (M14; warning text in the spec); it cannot detect every
  logger, which is one more reason for W3.
- **Testability.** Line mode reads stdin with the grammar `mr root` and `mr child` use (one answer
  per line; draws until an empty line), so parity tests (§2.14) pipe the same input to both.

### 2.3 Invocation and inputs (M1 approved; M2 file names §2.11-2.13)

- `mr-sitting sit --plan <file> --hand-back <file>`: the plan-driven session (W2 spawns this).
- `mr-sitting root --network <net> --letters <L,…|none> --from coins|dice|pills`: `mr root`'s job,
  same flags, same stdin grammar, plus `--from dice-hand` (§2.5) (M1). In `root` and `child`, `--from dice` means the hashed method,
for byte parity with `mr root --from dice`; the plan session defaults to hand-checkable (M1).
- `mr-sitting child [--check] --network <net> [--letters <L,…>] [MR1_CARD]... [--card <mr1> …]`:
  `mr child`'s job, same flags and texts (B16).
- `mr-sitting verify --plan <file> --hand-back <file>`: the §2.8 verify step alone, for a plate the
  hand-back marks `verified no`; writes nothing (B38).

Secrets come only from the TUI or stdin (S6). The plan and hand-back paths are public. Every
subcommand runs the network test (§2.9) before it reads any secret.

### 2.4 Seed kinds

| Kind | Plan `make` | Entropy | Plate |
|---|---|---|---|
| **Root** | `root <n>` block | letter A (4 bits) ‖ mask (15) ‖ 237 holder bits (spec L14816-14819) | the root's ms1 plate, with the default root label (spec L15173-15174, verbatim), never a letter or number |
| **Grown** | `grown root <n>` | none: walk 2b child of root n at the key's letter (spec L14724-14742) | creator: none (the root plate stands in, spec L27973-27976); every other role: its own ms1 plate |
| **Drawn** (ordinary lettered seed) | `draws` | letter L (4 bits) ‖ 252 holder bits | its ms1 plate, label L |
| **Existing** | `existing` | none: the holder types the seed's 12 or 24 words or ms1 string | its existing plate; re-engraving offered, not required |
| **Hot child** | plan `hot` line (`hot ?` for a brought parent) | none: BIP-85 child of parent L at the first index above the parent's hot-child floor, through 15, whose letter is not L's and not taken on the card (`hot::hot_child_search`, spec §5c 'One floor per parent'), or, for a brought parent, the child its holder brings, its index found in the sitting | where a role lists `hot` (spec L27966-27967) |

A drawn seed's 252 bits fill entropy bits 4-255 in order, which is exactly the hand procedure
(word 1 = 7 coin bits inside block L, words 2-23 = 22 words, word 24's top 3 bits; DN §3.1, RS Q2
item 4), so a seed made here equals one made by hand from the same bits. BIP-39: ENT = 256, CS =
ENT/32 = 8, 24 words of 11 bits (BIP-39 L42-59). Grown seeds follow BIP-85: path
`m/83696968'/39'/{language}'/{words}'/{index}'`, entropy `HMAC-SHA512(key="bip-entropy-from-k",
msg=k)` truncated to 256 bits for 24 words (BIP-85 L56, L113-117). ms1 plates are codex32 secrets:
threshold 0, share index `s` (BIP-93 L74, L165), id `entr` (spec L14610-14613).

Existing seeds (M8, amended): a brought seed may be 12 or 24 English BIP-39 words, or ms1 (the spec
keeps ms1; not ruled further); non-English is refused (v1 Create refuses it, UI L3435). `mr-sitting`
itself CREATES only 24-word seeds. The seed's letter is read from its entropy (top 4 bits) and
reported, since the holder does not choose it; it is refused at entry when another key of the plan
has that letter (3 random seeds share a letter 18% of the time, above), and the holder then re-plans
in mr-gui. For a 12-word seed how the letter and `create` apply is [O5]. Erratum owed to UI D15
("24 words only") for brought seeds (§4).

### 2.5 Entropy sources and their arithmetic (B18, B19)

All figures below are the output of `python3 -I design/refugium-os-tools/entropy_arith.py`
(committed with this note):

```
== bits needed: root 237 ordinary lettered seed 252
ordinary seed layout check: 7 + 22*11 + 3 = 252
hashed dice: 237 bits need >= 92 rolls (237.8 bits); 99 rolls = 255.9 bits; 92 rolls = 237.8 bits
hashed dice: 252 bits need >= 98 rolls (253.3 bits); 99 rolls = 255.9 bits; 92 rolls = 237.8 bits
hand dice: mean bits per roll = 5/3 = 1.6667
  rolls emitting 1 bit(s): bit 0 is 1 in 1/2
  rolls emitting 2 bit(s): bit 0 is 1 in 2/4
  rolls emitting 2 bit(s): bit 1 is 1 in 2/4
hand dice 237 bits: min 119 max 237 mean 142.44 median 142 p99 151 p99.9999 160
hand dice 252 bits: min 126 max 252 mean 151.44 median 151 p99 160 p99.9999 169
hand dice 237 bits: P(last roll gives one bit too many) = 0.4000
hand dice 252 bits: P(last roll gives one bit too many) = 0.4000
biased die (P6=0.25): Shannon entropy per roll 2.553 bits; hand method takes 1.600 bits per roll; P(next 1-bit roll emits 1) = 0.625
pills: root 22 draws = 242 bits, first 237 kept; ordinary seed: 7 flips + 22 draws + 3 flips = 252
coins: root 237 flips; ordinary seed 252 flips
2 random-letter seeds share a letter: 0.0625
3 random-letter seeds share a letter: 0.1797
4 random-letter seeds share a letter: 0.3335
5 random-letter seeds share a letter: 0.5001
6 random-letter seeds share a letter: 0.6563
walk 2b: P(no letter L in 4096 tries) = (15/16)^4096 = 2^-381.4
```

Rules, per source (N = 237 for a root, 252 for a drawn seed):

- **coins**: exactly N characters H/T (or 1/0), whitespace ignored, H = 1, in order (as `mr root`,
  spec L14872-14874).
- **dice, hand-checkable (default, B18/B19)**: digits 1-6, whitespace ignored; each roll in order
  maps 1 -> `00`, 2 -> `01`, 3 -> `10`, 4 -> `11`, 5 -> `0`, 6 -> `1` (the digit order B18 assumed,
  stated here); rolls are read until N bits are reached; when the last roll gives one bit more than
  needed (40% of runs), its second bit is dropped, which keeps a fair bit (the high bit of a uniform
  2-bit value). The bit count a roll emits does not depend on the bit values, so every bit is fair
  and independent for a fair die (output above). Too few rolls is refused naming the count reached;
  rolls after the Nth bit are refused, not ignored (they show the holder miscounted). Expected
  about 142 rolls for a root, 151 for a drawn seed; the prompt says "until it says stop" in the TUI,
  which counts bits live. Hand-checkable means the screen can show each word's 11 bits and the rolls
  that made them, so a holder with a printed word list can check any word.
- **dice, hashed (option, B19)**: `mr root`'s method: canonical string = the digits as ASCII, in
  order; bits = the first N bits of SHA-256(string) (spec L14874-14877). Minimum 92 rolls for a root
  (as `mr root`), 98 for a drawn seed; 99 recommended for both (255.9 bits).
- **pills**: root, exactly 22 words of the BIP-39 English list, 11 bits each MSB first, first 237
  bits kept (spec L14877-14882); drawn seed, 7 coin flips, then 22 pill words, then 3 coin flips
  (DN §3.6's `word1`/`draws`/`word24` split), so words 2-23 are literally the pill words (M17: 7 coin flips, 22 pills, 3 coin flips, in that order on screen).
  ONE DRAW = ONE PILL TOSSED (spec L14880).
- **refusals on every source** (as `mr root`, spec L14882-14895): empty input; N bits all equal; dice
  all one digit (raw rolls); 22 equal pill draws; a published input: for a root, `PUBLISHED_TEST_TAILS` as `mr root` applies it (raw input and bits 19-255); for a drawn seed, the same list compared on the raw input and on entropy bits 19-255, and also every 24-word test vector the spec or TRACE prints (a new list `PUBLISHED_TEST_SEEDS`, compared on the whole 256-bit entropy).

Why the hand-checkable method keeps the hashed one as an option: a biased die passes its bias
straight into the bits (above: a die with P(6) = 0.25 makes 62.5% of the one-bit rolls a 1), while
hashing spreads the die's full entropy (2.55 bits per roll there) over the output. The default
follows B19; the TUI's dice screen says which method is in use.

### 2.6 Passphrases (B20)

- Optional on every seed (root, drawn, existing, grown, hot child), asked twice, never shown, empty = none (as `mr
  root`, spec L30316ff). Asked for every seed, so the prompt's presence reveals nothing.
- **Grown seeds and hot children MAY carry their own passphrase** (B29, M7 denied; the spec's "these
  words carry no passphrase: load them with none", L30433, and DN §2.8 "a grown seed carries no
  passphrase" are superseded). The prompt shows a WARNING that a passphrase on a grown seed at least
  partly defeats growing: it can no longer be regrown from the parent's plate and passphrase alone.
  Warning text: spec. How the verify step, the creator's root-plate stand-in and the kit notes treat
  such a seed is [O3].
- The stored check is the fingerprint: each key's master fingerprint *with* its passphrase is in
  its records in I2 and, through `create`, in the card's Fingerprints TLV (B20). A root's own
  fingerprint is shown on screen only and never written (spec L15115-15122: a saved root
  fingerprint beside a plate shows whether a passphrase exists); a root's passphrase is checked
  through its children's fingerprints (T23's logic, spec L30418-30423).
- I2 carries no 'has a passphrase' flag, except `hot-parent-passphrase` (§2.12).

### 2.7 Secret output and the session (B21)

- **Screen**: each seed's words (and ms1 string) are shown once made, on the alternate screen,
  until the holder confirms "recorded"; then cleared.
- **RAM file (I3)**: `$XDG_RUNTIME_DIR/refugium-sitting/` (0700), file `plates` (0600), written
  atomically (temp file, then rename). Before writing, `mr-sitting` checks the directory's
  filesystem is tmpfs or ramfs (Linux `statfs` magic); otherwise (no RAM directory found) it writes no I3 file and the
  plates come from the screen only, with a warning (M13).
- **Hardening**: core dumps off (`RLIMIT_CORE` 0; `PR_SET_DUMPABLE` 0, which also blocks
  ptrace by the same user), memory locked where permitted (`mlockall`), zeroized buffers; a
  failure of any of these is a warning, never a stop (standing rule: secret-handling defects never
  gate, RS Q5). Closes rw FOLLOWUPS `w14s4-r1-m6-sitting-core-dumps` for the new tool.
- **Wipe**: at session end (after I2 is written and the holder confirms the session is over, so W6
  can read I3 while engraving), and on SIGINT/SIGTERM/SIGHUP: each file overwritten with zeros in
  place (tmpfs writes its own pages), then unlinked, then the directory. A run that finds a stale
  `refugium-sitting/` (a killed session) wipes it before anything else and says so. A wiped
  session cannot be resumed: an unfinished plan is run again with new draws.
- The hand-back is public and never in the RAM directory.

### 2.8 Verify step and its override (B21, B22)

- **Unit = plate.** Each plate the kits keep is verified once: each root plate (re-derives, by walk 2b, every child the plan grows from that root: its mask letters, or for `letters none` the letters of the plan's `grown root <n>` keys; compares each child's fingerprint and every seat xpub of those keys), each drawn or existing
  seed's plate, each non-creator grown key's plate, the hot child's plate where kept. A plate covers
  the keys it regrows.
- **How**: the holder types the plate as recorded (12 or 24 words or ms1 string, from paper or the
  engraved plate) and its passphrase (asked for every plate a passphrase can apply to); the tool
  compares fingerprint and xpub at each seat path; nothing typed is echoed on mismatch. A mismatch
  names the plate and offers another try; T23's passphrase clause applies to roots.
- **Required** before I2 is written or the session wiped (B22). **Override**: skipping a plate
  needs a typed acknowledgement (M6; text in the spec); I2 then marks every key that plate covers
  `verified no`.
- A plate marked `verified no` is verified later with `mr-sitting verify --plan <I1> --hand-back <I2>` (new subcommand: the §2.8 verify step alone, reading the public I1/I2 and the typed plate and passphrase, comparing fingerprint and every seat xpub; writes nothing; exit 0 on match, 1 on mismatch). For a root plate `mr-sitting child --check --network <net> MR1_CARD` also serves. mr-gui's per-key warning names the first command; the kit notes name both, by plate kind.
- **Order of the session**: make every key (the hot child is derived after every `existing` key's
  letter is read, with those letters in `taken`: `hot-taken` plus the letters read, §2.11) -> record each (paper or engrave from I3) -> verify each
  plate -> write I2 -> end (wipe). Engraving from I3 before `create` runs departs from the spec's
  "engrave the root plate only after `create` accepts" (L15135-15136); `mr-sitting` runs the root
  mask checks itself (§2.10), which is what that order protected. Engraving happens during the
  session from I3 once those checks pass, and each plate is then verified from the steel (B31, B22;
  M11).

### 2.9 Stick detection and the network test (B2, B34)

- **Stick detection (B34).** `mr-sitting` decides whether it runs on the `mr-sitting-stick` by two
  checks that must both pass: the markers (the `/etc/os-release` ID and the `uname -r` suffix, values
  [O4]) AND the property (only `lo` in `/sys/class/net`, and no network driver modules loaded). It is
  a mistake guard, not an attacker guard.
- **On the stick:** no network test.
- **Off the stick** (any Linux machine, M13) the network test runs: any entry in `/sys/class/net`
  other than `lo` (up or down, physical or virtual: a `docker0` or `wg0` also means this computer is
  not offline); unreadable = networked (fail closed). No network found: no text.
- **When**: at start of every subcommand, before any secret is read; again before each secret is
  shown (M4, off the stick only).
- **Signet, testnet, regtest**: a warning, then proceed (M3, B34; wording M5, spec).
- **Mainnet**: a refusal; the override is (1) the typed acknowledgement, B2's sentence ("I
  understand creating private key material on a networked computer is unwise and has an
  unnecessarily high probability of causing loss of funds", verbatim; match rule: exact,
  case-insensitive, runs of spaces collapsed, M5), then (2) a final "are you sure" that names the
  `mr-sitting-stick` or an offline computer with its network hardware removed (M5, B34). A new
  network appearing mid-session on mainnet stops the session at that point with the same refusal and
  override (M4). Declining exits with the refusal's code.

### 2.10 What the hand-back can and cannot drive (B17)

From I2, mr-gui composes `mr create --keys-file <keys> --seat-map <letters> --role
<name>=<role>:<letters> …` with no secret: the keys file is I2's `record` values, one per line
(each is a keys-file line as spec L26829ff reads it: `@j=[fp/path]xpub`, `h` for hardened steps
as spec L10945ff advises); the seat map and roles come from the plan and the letters I2 reports.
For a set with no root this reaches parity.

**For a root-made set it does not.** `create` learns that seats are a root's children only from
`--root -` (the root's words on stdin). Without it, the root-mode report lines, the kit rule "the
root plate stands in for the ms1 plates of every letter the creator lists" (spec L27973-27976), the
mask checks T11m (L27915ff) and the "later cards … `--root-letters`" kit line are lost, and the
creator's kit would list an ms1 plate per child instead of the root plate. Parity therefore needs a
**public root input to `create`**: per root, its letters and each child's index and fingerprint,
taken from I2's `root` block (B30, M10: a new public `create` input, working name
`--root-record <file>`, name fixed in the spec with the manual in lockstep). With it `create` can run T11m, print the report and kits, and
check each seat's key fingerprint against the declared child; it cannot re-derive children (no
secret), so that re-derivation moves into `mr-sitting`'s verify step (§2.8), which regrows every
child from the plate. Until that input exists, `create --root -` stays and B17 holds for sets
without a root.

**The signer check moves (M9).** The spec takes seat keys from signers the child words are loaded
on and checks them against the root (T20c/T20r, L27854ff; "`mr child`'s words are never given to
`create` as a seat's key", L30441-30442). `mr-sitting` derives the xpubs itself (B3: it returns the
required pubkeys), so a seed mis-loaded on a signer is no longer caught at `create`. It is caught
where the signer's exported key is compared with the card: at signer registration (preset entry
step 8, UI §8.3; mr-gui, or the node image's signing flow), required before the first address is
shown, hence before any deposit (M9).

### 2.11 Plan file (I1)

UTF-8, LF line ends, no BOM, no tabs. Line 1 is the magic and major version; then blocks separated
by one empty line; each line `key value` (one space). Every key below is required unless marked;
an unknown key, a repeated key, an unknown block or a later major version is refused naming the
line. Strict, because a silently ignored line in a key plan could drop a seat. Example (signet,
placeholder keys):

```
refugium-plan 1
network signet
plan-id 3f9a0c1e

root 1
letters B,D

key B
person alice
role creator
make grown root 1
seat @0 m/270028h/1h/0h
seat @3 m/270028h/1h/3h

key D
person carol
role heir
make grown root 1
seat @2 m/270028h/1h/2h

key C
person bob
role cosigner
make draws
seat @1 m/270028h/1h/1h

key ?
person dave
role heir
make existing
seat @4 m/270028h/1h/4h

hot B 12
hot-seat @<j>
hot-floor <none|0..15>
hot-taken <L,…>
hot-path m/86h/1h/0h
hot-path m/84h/1h/0h
hot-path m/49h/1h/0h
hot-path m/44h/1h/0h
hot-path m/270028h/1h/5h
```

- `network`: `main`, `signet`, `testnet`, `regtest` (mr's names). Every seat path's coin step must
  agree (1 except mainnet 0), else refused.
- `plan-id`: 8 hex digits mr-gui chooses per export; copied into I2 so mr-gui matches a hand-back
  to its plan. Plus I2 carries the plan's SHA-256 (§2.12).
- `root <n>` block: `letters` = the mask letters B-P comma-separated, or `none` (as `mr root
  --letters`). Every `grown root <n>` key's letter must be in it when it is not `none`, and every
  mask letter must be some key's (T11m's rule, applied here so a root is never made that `create`
  would refuse).
- `key <L>`: the key's letter A-P, or `?` for an `existing` key (its letter is read from the seed).
  Letters distinct in the plan; A only for roots by convention (spec G10a/G10b warn, so the plan
  warns too).
- `person`: create's role-name grammar (no space, `,`, `:`, `#`, `=`; spec L27656-27657).
  `role`: `creator`, `cosigner`, `heir`, `executor` (B23). One block per (person, role) (B13).
- `make`: `draws`, `existing`, `grown root <n>`; `grown seed <L>` is reserved for stage 5a and
  refused before it (§2.15).
- `seat @<j> <path>`: the binding exactly as `create` takes it and the full origin path mr-gui
  computed (`m/Pr'/coin'/(32·r + i)'`, Pr = 270028, spec L11735); one line per seat the key fills. `mr-sitting`
  derives at the path given and never computes seat numbers (one source of seat logic: mr_codec in
  mr-gui).
- `hot <letter> <12|24>` (optional): the hot child's parent and length; `hot-path` lines are the
  BIP 86, 84, 49, 44 accounts and the hot seat's path, as `create --hot-key` wants them. A `hot`
  line requires the three lines below, except that a brought parent has no `hot-floor` line (§2.11).
- `hot-seat @<j>`: the seat the hot child fills, as `create --hot @j` takes it (mr-gui computes it,
  as it does every seat); `mr-sitting` copies it unchanged into I2's `hot` block (§2.12).
- `hot-floor <none|0..15>`: the parent's floor (spec §5c 'One floor per parent', L18543-18561),
  which mr-gui computes from the history input it will give `create`, and then gives `create` that
  same input: the highest index, at either length, that the child entry of a `--sibling` or
  `--bundle-card` card names for this parent, or that a `--retire-child <letter>/<len>/<i>` names;
  `none` when no input names one (as with `--first-hot-child` and no other card naming the
  parent). mr-gui cannot confirm or disprove a card (that needs seed <letter>), so it counts every
  card whose child entry names this parent; a card `create` disproves then only raises this floor
  above `create`'s, which skips indexes and never yields one that `create`'s floor check (spec
  L19495-19500) refuses.
  A brought parent has no floor: its plan carries no `hot-floor` line (not `hot-floor none`), and the sitting finds the index from the child its holder brings (spec §4.2 `hot ?`, §8.5).
- `hot-taken <L,…>`: the letters the search counts as taken on this card (spec L18505-18515), comma
  separated: every seat letter of the plan and every lettered bundle entry's letter (on a
  successor, also every letter a card given to the run names, spec L21405-21406). The parent's own
  letter is never free and is not listed; an `existing` key's letter, unknown at export, is added
  once read (§2.8). For a lettered parent, `mr-sitting` takes the first index above `hot-floor`, through 15, whose child's
  letter is neither the parent's nor taken (the search of `hot::hot_child_search`, which is
  `history::search_above` given the floor), and records it in I2.

### 2.12 Hand-back file (I2)

Same text rules as I1. Written atomically at session end, mode 0600 (privacy: it holds public
material only, N2). Example:

```
refugium-handback 1
network signet
plan-id 3f9a0c1e
plan-sha256 <64 hex digits of the plan file's bytes>
made-by mr-sitting <version> (<commit>)
networked no

root 1
letters B,D
child B 274141 <fp>
child D 274127 <fp>
verified yes

key B
person alice
role creator
fingerprint <fp>
record @0=[<fp>/270028h/1h/0h]<tpub…>
record @3=[<fp>/270028h/1h/3h]<tpub…>
verified yes

key C
…

hot B 12 <index> <word 1>
hot-key [<fp>/86h/1h/0h]<tpub…>
…
```

- `networked yes|no`: whether the network test fired during the session (mainnet override or
  signet, testnet or regtest warning); on the `mr-sitting-stick` it is always `no` (M5, B34).
- `root` block: letters, and per letter its walk 2b index and child fingerprint (public: the index
  is kit-notes data, spec L15050-15051; child fingerprints are on the card). No root fingerprint. `letters none` is written as `letters none`, with one `child` line per letter grown.
- `key` block: `key <L>` with the real letter (an `existing` key's read letter replaces `?`);
  `fingerprint` = master fingerprint with passphrase (8 lowercase hex); one `record` per plan
  `seat` line, a valid `--keys-file` line; `verified yes|no`.
- `hot`: everything `create`'s record route needs (spec L19306-19326): `hot <L> <12|24> <i> <word 1>` (-> `--hot-child <L>:<len>`, `--hot-record <L>/<len>/<i>=<word>`), one `hot-key` line per required path (-> `--hot-key`), `hot-seat @<j>` copied from the plan (-> `--hot @j`), and `hot-parent-passphrase yes|no` (-> `--hot-parent-passphrase`, required by `create`). `--hot-parent-fp` is key <L>'s `fingerprint`. The yes/no is the one passphrase fact I2 carries, because `create` and the kit notes need it; it is written only when the plan has a `hot` line. I2's `hot` block then records the index chosen, and mr-gui passes the same history input to `create`.
- mr-gui refuses a hand-back whose `plan-id` or `plan-sha256` is not its exported plan's, or whose
  network differs.

### 2.13 Plate payload file (I3, secret)

Same text rules; in the RAM directory only; mode 0600; wiped at session end (§2.7). One block per
plate to engrave:

```
refugium-plates 1
network signet

plate root 1
label default
ms1 <ms1 string>

plate key D
label D
ms1 <ms1 string>
```

Consumers: W6 (builds the SeedHammer job; beside each ms1 plate it engraves, as a plain label, what
the plate's `label` line names: for `label default` the spec's default root label, exactly "may hold
funds at nonstandard derivation paths; keep it; never load it on a signer or online device" (spec
L15173-15174); for `label <L>` the letter, spec L14614-14617) and `mr-sitting`'s own screens. Words are not stored: they are the ms1
string's entropy, so W6 derives them for the SeedQR.

Root plates engraved in the session carry the default label (B39). The set-id plain label
(`create --root-label-set-id`, spec L15196-15206, with T24's warning) names the card's set id, which
exists only after `create`; it is therefore offered after `create` accepts the card, by mr-gui, as a
separate optional label beside the root plate, never in place of the default label (B39). The spec
prints it in place of the default label and only with `--root -`: an erratum (§4).

### 2.14 `mr root` and `mr child`: what they hand over, and the parity test (B15, B16)

What moves (from `mr root --help`, `mr child --help`, spec L30316-30437): `root`'s draws grammar,
prompts, refusals (counts, characters, all-equal, published tail), passphrase-twice, G14 letters
line, words to the secret channel, root fingerprint (screen only), destroy line, exit codes 0/1/2;
`child`'s root reading, T4/T4m, walk 2b per letter, per-seat verdict lines, `--check` with `--card`
chain checks (fold J), T17, T23, exit codes, history-off and procedure-end wipe clauses. The code
stays in mr_codec (B15: "the library code stays"); `mr-sitting` calls `root::root_from_draws`,
`root::read_root`, `bip85::grown` as the Sitting build did (DN §3.6).

**Parity test** (all signet, fixed fixture strings not in `PUBLISHED_TEST_TAILS`): a differential
suite pipes identical stdin to the installed-build `mr root`/`mr child` and to `mr-sitting
root`/`child` (line mode) and requires byte-equal stdout, byte-equal stderr (secret channel
included) and equal exit codes over: every source (coins, dice hashed, pills) × masks {one letter,
several, all fifteen, `none`} × networks {signet, regtest, mainnet derivation only}; every refusal
row of the two verbs' TRACE rows; `child` with and without a card, with `--check`, with `--card`
chains. Plus the spec's walk 2b and mask-reading vectors through `mr-sitting`. Then the **caller
check** (B15): every mention in the spec (33 `mr root`, 134 `mr child`), PROCEDURES (8, 46), the
toolkit manual, the README, and the printed texts in mr_codec (`root_procedures.in` 48 `mr child`
hits, `kits/refuges.rs` L688, `chain_text.rs`, `error.rs`) is rewritten to `mr-sitting`. Counts are
`grep -c` at 4e927cc7.

In the parity suite both binaries run inside a fresh network namespace with sysfs remounted, so
`/sys/class/net` holds only `lo` and the network test prints nothing:
`unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec <binary> <args>'`
(Linux, unprivileged user namespaces; a bare `unshare -rn` still shows the host's interfaces in
`/sys/class/net`). The shipped binary has no switch, env var or cfg that skips the network test. Separate rows, outside the parity suite, run `mr-sitting`
with real netdevs and check the signet warning and the mainnet refusal.

Exception to byte parity: the words print's last line. `mr-sitting child` prints instead 'load these words with the passphrase this seed was given when it was made, or with none if it was given none' (text final in the spec under O3), and the parity suite compares stderr with that one line substituted on both sides.

**Kit notes carry these commands.** Root-mode kits print `mr child --network … --letters …`
lines for heirs and for recovery (`kits/refuges.rs` L688). Removing `mr child` therefore changes
printed kit text and the procedure pages, and every holder who recovers needs `mr-sitting`
wherever `mr` is: it ships in the same release archive; kit notes and procedure pages name
`mr-sitting child`, and `mr child` is removed only after both (M15). Heirs regrowing need the stick
or a Linux machine, and the kit notes say so (M13, M15).

### 2.15 Growth depth (W-14 staging)

`mr-sitting` grows only what `create` can seat, stage by stage:

- **Now (stages 1-3, built)**: roots and their walk 2b children (depth 1), masks or `none`.
- **Stage 5a** (spec branch `spec/w14s5a-mr`, unmerged; RS Q2 grown item 7): a seat seed as parent,
  one level; plan `make grown seed <L>` turns on with it. The codec's `bip85::grown` already takes
  any parent key (`crates/mr-codec/src/bip85.rs` L164).
- **Stage 5b**: depth 2 (grandchildren, DN §2.8; G19 refuses depth 3).
Each step lands in `mr-sitting` in the same release as `create`'s matching stage, never before.

### 2.16 Where the code goes

- The three file formats' reader and writer live in mr_codec (one module), so mr-gui, which pins
  mr_codec by git rev (mr CLAUDE.md hazard), parses exactly what `mr-sitting` writes.
- `mr-sitting` is its own package `crates/mr-sitting` with its own TRACE rows and tests, in the
  workspace's gates. Its printed texts go in the toolkit manual with `mr`'s, in lockstep.

---

## 3. Open points raised by the rulings

Every draft-1 must-decide (M1-M17) is decided and stated in the body. These points are raised by the
rulings themselves and are NOT decided here; each needs Brian or the spec author.

- **O1 W7 and the signing flow.** B33 adds PSBT signing on the node image through a hardware signer.
  The label "W7" and its order in the build are provisional. Undecided: where the PSBT is built and
  by what, which signers beyond "e.g. Coldcard", direct USB versus SD card file names.
- **O2 Node image network posture.** B33 exempts the node image from `lo`-only (S8 now covers the
  stick). Whether the node image has any network beyond the three satellite inputs is not ruled
  (blocks arrive by sneakernet, B9).
- **O3 Passphrase on grown seeds and hot children (B29).** Undecided: the warning's text (spec); how
  a grown seed's passphrase is verified given its fingerprint is then not derivable from the parent
  plate alone; what the creator's "root plate stands in" kit rule does when the creator's grown key
  has its own passphrase; whether kit notes must say a passphrase exists (I2 carries no
  such flag for a key, for deniability, except the hot parent's `hot-parent-passphrase`, which
  `create` and the kit notes need, B37, §2.12); how a hot child's passphrase reaches mr-gui's hot wallet (M12).
- **O4 Stick markers.** B34 names `/etc/os-release` ID and `uname -r` suffix but not their values.
- **O5 12-word brought seeds (M8 amended).** The letter rule (top 4 bits of entropy) is defined for
  24-word seeds; whether it, the walk and `create`'s keys-file path apply unchanged to a 12-word seed
  (128-bit entropy), and whether a 12-word ms1 exists, is for the spec.

## 4. Errata owed

- UI §4.6.3 item 3 and step 2's text ("one seed may fill several seats", rw UI L3402-3410, L4214),
  and S4C L150 ("A person keeps one seed whatever their roles"): one seed per role (B13).
- UI D15 ("24 words only") for brought seeds: 12 or 24 English words (M8 amended); `mr-sitting`
  creates only 24-word seeds.
- DN's gift text (DN L2344 role chips, L380 gift token): gift excised (B23).
- Spec §5c *Order of the sitting* (L15123-15140), `mr root`'s "engrave only after `create`
  accepts" line (L30355-30357) and the T20 keys rule (M9, M11; B31).
- Spec and DN §2.8 "a grown seed carries no passphrase" (L30433): superseded by B29.
- Spec L15196-15206, `create --root-label-set-id` (prints the plain label in place of the default,
  with `--root -` only): under B39 it is a separate optional label beside a root plate that keeps
  the default label, offered after `create` (§2.13).
- DN §3.6's Sitting file contract (proposed) is superseded by §2.7/§2.13; S4R's Sitting build plan
  (rw) by B5.
- Every `mr root`/`mr child` caller (§2.14) at removal.
- `mr_codec::error` L357's line, printed by `mr child`, changes with B29

## 5. Open risks

- The tmpfs pages of I3 can be swapped; W3 ships no swap, pre-v1 machines may have it.
- A terminal or compositor W1 cannot see may still log or capture the screen; W3 is the control.
- Hand-checkable dice carry die bias straight into seed bits (§2.5); the TUI should say so.
- `mr-sitting` derives seat keys from words, so a mis-loaded signer is found later than today:
  at signer registration (M9), not at `create`.
- The B17 parity claim rests on the public root input (B30) existing; until then, root mode keeps
  `--root -`, a secret input to `create`.
- Stick detection (B34) is a mistake guard; a networked machine made to look like the stick would
  skip the network test.
- `-loadblock` skips out-of-order blocks: a W4 script that copies raw `blk*.dat` would import a
  partial chain silently.
