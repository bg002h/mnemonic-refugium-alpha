**⚠ 1 Important: the frozen note has W6 engrave a 99-char root label that no shipped engrave path can cut (see Findings).**
Claude Opus 5.5 (claude-opus-5-5), Refugium architect (plate-catalog workflow). Read-only; uncommitted. 2026-11-15.
# Plate labeling + verify scheme: MINIMAL-CHANGE angle
Scratch: /scratch/cache/plate-catalog/minimal-change/. Cites: mr=mnemonic-refugium@4e927cc7, sh=seedhammer@a41e9195, N=design/DESIGN_refugium_os.md (frozen, wt-mr-refugium-os).

## Working notes (appended as found)
- RUN `mr verify <c1 card> --network signet --digest 0c066fbb321c19f9` rc 0 `card digest: matches` / `verify: passed`; digest ...f0 rc 1 `mr: the card digest is 0c066fbb321c19f9, not 0c066fbb321c19f0: this is not that engraving`; `--set-id 0d4f4472703a2d29` rc 0.
- RUN cardless heir check (shipped): `mr verify --network signet --seeds <D plate> --seat-lines bobkit.txt` rc 0 `seed 1 → seat @1 (agrees with its seat-key line)` / `verify: passed for the seeds these lines name`; seed A instead rc 1 `mr: seat @1, letter D: no given seed has this letter; give this kit's own seed for this letter (its ms1 plate is labelled D)`. => a kit holder can verify a handed-out plate with no I1/I2.
- RUN `ms verify --in d.txt` rc 0 `OK: valid v0.1 entr (24 words, 75 chars)`; one char changed rc 1 `error: BCH checksum invalid (short code); engraving error or transcription typo`. (`ms verify <ms1>` on argv is refused before parsing: guard works.)
- READ sh:backup/backup.go:76 `MaxTitleLen = 18`; sh:gui/unlock_session.go:352-360 the payload ms1 plate's title is the codex32 id (`entr` for every single seed); sh:gui/unlock_platelist.go:44-66 payload records carry no label field (md1/mk1 grouped, else `record N`). `git grep mr1` in sh@a41e9195 and me@88298859 crates: 0 hits => no shipped path engraves an mr1 card or a label.
- READ mr:crates/mr-codec/src/error.rs:393 DEFAULT_LABEL (99 chars, python len); error.rs:672-676 plain_label (~600 chars, names `mr child`); kits.rs:2219 `engrave letter {} as a plain label`; rootrun.rs:169-172 refusal of `--root-label-set-id` without `--root -`.
- mr-gui spawns a TERMINAL that runs mr-sitting (N:94 I6, N:213): an exit status through a terminal emulator is not a shipped, tested channel, so "mr-gui reads the verify exit code" is not relied on below.

## Scheme in one paragraph
Reuse what ships. (1) Steel carries only the string the tools already print plus, on ms1 plates only, an engraved
title of at most 18 characters (sh MaxTitleLen): the seed's LETTER on every lettered ms1 plate (the shipped kit line
"engrave letter D as a plain label"), and a short fixed title on root plates. (2) Every longer label stays the
kit-note line `create` already prints, unchanged (paper/tag kept with the plate). (3) No new id: set id, card digest,
stub, seat check, letter, plan-id, plan-sha256 are enough. (4) Verify = the commands that already exist: in the
session, mr-sitting's §2.8 step against I2; after `create`, the closing-checklist `mr verify` lines `create` already
prints (card digest, mk1 plates, kit seeds, cardless `--seat-lines` for sealed heirs) and `mr-sitting child --check`
(today `mr child --check`) for root plates. Nothing new in `create`'s kit notes.

## A. One creation timeline (shipped = S, proposed = P; "creator" = the person setting up the wallet)
| # | Who acts | What happens | Plate/artifact that appears | Who holds it after |
|---|---|---|---|---|
| 1 | creator in mr-gui (P) | lists persons, roles, one key per (person, role) (B13), roots, hot wallet | plan file I1 (public) | creator's mr-gui machine |
| 2 | mr-gui (P) | spawns a terminal running `mr-sitting sit` on the mr-sitting-stick (B3, B33) | - | - |
| 3 | creator (P) | per root: draws + passphrase twice; mr-sitting makes the root | root plate payload in I3 (RAM) | nobody yet |
| 4 | each person present (P) | per key: draws / brought words / grown from a root / hot child | ms1 payloads in I3; words on screen | nobody yet |
| 5 | creator at SeedHammer (P, W6) | engraves each ms1 from I3 by BOOTSEL; title = letter, or root title | ROOT plate; DRAWN / GROWN / BROUGHT / HOT ms1 plates | root: creator (own place); others: their person |
| 6 | each holder (P) | types each plate back from steel; mr-sitting compares fingerprint + seat xpubs with what it made; skip needs typed ack -> `verified no` | - | - |
| 7 | mr-sitting (P) | writes hand-back I2 (public), wipes RAM | hand-back I2 | creator's mr-gui machine |
| 8 | mr-gui (P) / creator (S: `mr create`) | `mr create --keys-file I2 --root-record I2` (S today: `--seeds`/`--root -`) | mr1 CARD, set id, digest, kit notes per kit, mk1 `mk encode` commands, extra-plate labels, bag label + sheets, closing checklist | report file: creator |
| 9 | creator (S) | runs the printed `mk encode` lines; engraves CARD (every kit) and mk1 plates (W6, P) | mr1 CARD plates; KIT mk1 plates (seat @0's goes to the other party's kit); EXTRA mk1 plates (root runs) | each kit; extras at the extras' place |
| 10 | creator (S, printed checklist) | `mr verify CARD --digest D` per card copy; `mr verify CARD --keys <mk1 plates>`; root: `mr-sitting child --check CARD` (S: `mr child --check`) | - | - |
| 11 | creator (P, B39, optional) | after `create` accepts: mr-gui offers the set-id label; on yes re-runs `create` with `--root-label-set-id` | set-id paper label beside root plate | creator |
| 12 | each co-signer / heir (S, checklist) | at their kit: `mr verify CARD --seeds OWN --keys KIT_MK1` (open card) or `mr verify --seeds OWN --seat-lines KIT` (sealed heir, no card) | - | - |
| 13 | creator (S) | seals heir bag, writes its serial; prints kit notes; destroys paper; hot device: first address compare (+ P: parentage check while session waits, AW 16) | heir BAG (card + mk1 + sheets), KIT NOTES, journal, hot wallet | heir; each kit; hot device |
| 14 | hand-out (S, outside the tools) | creator gives each kit to its person | - | as above |
| 15 | later, anyone with their kit (S) | re-check: same `mr verify` lines; lost card: re-mint (`create` deterministic) and `mr verify --digest`; root re-check `mr-sitting child --check` | heir file (`mr export --heir-file`), journal lines | as above |
| 16 | recovery (S) | heir opens bag: card + own seed + mk1 -> `mr member`/heir file scan | - | heir |
Order facts: plates are engraved in step 5, BEFORE the card exists (B31); the card, its ids and every kit label exist only
from step 8. So in-session plates can carry only what the session knows: the letter (or the root title). That is why
the set id can never be on an in-session plate (B39) and why every set-bound label is a kit-note line.

## B. Plate table (every catalog entry; merges stated in column 1; [S]=shipped catalog §, [P]=proposed catalog §, [F]=formats §, [E]=engrave §)
Rule for "label": ENGRAVED = the plate's title row (<=18 chars, sh backup.go:76); KIT LINE = the exact line `create` prints today, kept on paper with the plate (no budget). "unchanged" = byte-identical to today's output.
| Plate | Proposed label (exact) | Ids that appear, why | Verify: command; against; match / mismatch; who, with what |
|---|---|---|---|
| mr1 CARD [S1.1] | ENGRAVED: none (sh text plates have no title). KIT LINE unchanged: `card digest <D>: this kit must hold the engraving with this digest; card length: <n> characters, ...` | none on steel; set id + digest recomputed from the string; digest in kit notes names THE engraving | `mr verify CARD --network N --digest D`; vs kit notes' digest; `card digest: matches` / `verify: passed` (rc 0) / `mr: the card digest is X, not Y: this is not that engraving` (rc 1) (RUN). Anyone with card + kit notes; public, mr-gui may run it |
| md1 "(0,0) md1 card" [S1.2] | not a plate: no kit holds it today; `mr decode CARD` reprints it. W6 does not engrave it (N:133 lists md1: drop, P3) | template id / policy id: derived from card | `mr decode CARD` regenerates; nothing to keep |
| KIT mk1 plate [S1.3] | ENGRAVED: none. KIT LINE unchanged: `kit mk1 plate for seat @j: `mk encode ...` (kit <name>)` | origin fp, path, stub (stub binds plate to this card's template) | `mr verify CARD --keys <plates> [--seeds ...]`; vs card stub + seats; `plate 1 -> seat @0, sc:...` `verify: passed` / `mr: verify fails: the mk1 plates are not bound to this card: its (0, 0) stub is 0aeaa2ea; plate 1 carries 00000000: re-mint that plate before engraving` ([S] run). Anyone with card + plate |
| EXTRA mk1 plate [S1.4] | ENGRAVED: none. KIT LINE (paper label) unchanged: `extra plate, set <id>, seat @j, seed <L> (root <n>'s child), sc:<32 hex>: keep away from root <n>'s plate` | set id + seat check: set-bound, so the label names its set | `mr verify CARD --seeds EVERY_SEED_BUT_L --keys EXTRA...` (printed checklist) then compare `sc:` with label (or `--seat-check`). Creator at extras' place |
| DRAWN seed ms1 [S1.5, P5]; merges F1/E2 when made in Refugium | ENGRAVED: `D` (the letter). KIT LINE unchanged: `kit <name>, ms1 plate of seed D: engrave letter D as a plain label next to this ms1 plate` | letter only: it is in the payload (top 4 bits) and on the card's seat map; no set id (exists only after step 8) | Session: §2.8 vs I2 fp + seat xpubs. Later: `mr verify CARD --network N --seeds - --keys <other seats' mk1>` (`seed 1 -> seat @1 ...` / `verify: passed`) or sealed heir `mr verify --network N --seeds - --seat-lines KIT` (`seed 1 → seat @1 (agrees with its seat-key line)` / `mr: seat @1, letter D: no given seed has this letter; ...`) (RUN). String only: `ms verify --in F` `OK: valid v0.1 entr (24 words, 75 chars)` / `error: BCH checksum invalid (short code); engraving error or transcription typo` (RUN). Holder with plate + kit, offline |
| BROUGHT (existing) seed [P6] 12 or 24 words | holder's own plate kept as is; if re-engraved: ENGRAVED `<letter read at entry>` | letter (same rule for 12 words, spec L14510) | as DRAWN; a 12-word seed also needs the `--accept-12-word` consent text (AW 13) |
| ROOT-GROWN seed (heir/co-signer) [S1.6, P7] | ENGRAVED: `D`. KIT LINES unchanged (`ms1 plate of seed D: engrave letter D ...`, `for bob's kit: letter D, ...` (passphrase wording per O3/AW 12)) | letter; BIP-85 index only in kit notes | as DRAWN; plus root-side regrow (ROOT row) |
| SEAT-SEED-GROWN (5a) [P8], incl. `--no-plate` | ENGRAVED: `<L>`; `--no-plate`: no plate (5a G15 kit line says so) | letter; parent letter + index in kit lines (5a texts) | as DRAWN; regrow `mr child --parent - --check` (5a spec) |
| ROOT plate [S1.7, P4] | ENGRAVED: P2 (rec. unchanged `ENTR`, the device's shipped title for every single ms1). KIT LINE unchanged: `kit <name>: label root <n>'s plate "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device"` | none on steel (deniability); mask inside the payload; root number only in kit notes | Session: §2.8 regrows every child, compares fps + xpubs with I2. Later: `mr-sitting child --check --network N --letters B,D CARD` (= shipped `mr child --check`, B16): `seat @0 letter B: child of this root at index 274127: matches` ... `letter B: matched` (rc 0) / `seat @0 letter B: not a child of this root` + `mr: the root words or passphrase given differ from those used for `mr child` at the sitting, or the network: ...` (rc 1) ([S],[P] runs). Creator only: root plate + passphrase + card, on the stick. Never `mr verify --seeds <root>` (refuses, prints root fp: [P] G7) |
| SET-ID label (B39) [P10] | PAPER only (~600 chars, cannot be engraved as a title): `plain_label(n, set_id)` text verbatim (error.rs:672), placed beside the root plate | set id: names the set (destroys deniability, T24 warning shown) | `mr verify CARD --network N --set-id <id on label>`: rc 0 / `mr: the set id is X, not Y: this card is not that set` rc 1 (RUN rc 0). Creator |
| HOT child plate + cheap hot wallet lines [S1.8, P9] | ENGRAVED: `<its own letter>` (e.g. `P`). KIT LINE unchanged: `kit <name>: label the plate "hot child 24/0 of seed A: also restorable from seed A ..."` | own letter; parent/len/index (`A/24/0`) in kit line | Session: §2.8 vs I2 `hot-key` (+ new `verified yes|no`, I-1). After create: parentage form `mr verify CARD --hot-record A/24/0=<w> --hot-key ... --seeds -` (AW 16) and the checklist's first-receive-address compare. Creator / hot device holder |
| KIT NOTES incl. 5a new lines [S1.9, P12] | unchanged print (`kit alice (creator):` ...); 5a lines as 5a specifies | set id, digest, seat checks, letters, indexes: the only place they are recorded | none of its own; its numbers feed `--digest/--set-id/--seat-check/--letters` |
| HEIR BAG label + bag sheet + re-mint sheet + Recovery-without-mr sheet + journal [S1.10] (merged: all paper kit sheets) | unchanged; bag serial handwritten in `(________)` | set id, digest, heir seat check, tip | heir: `mr verify --seeds OWN --seat-lines BAG_SHEET` without opening (RUN form) |
| PAPER words from `mr root`/`mr child` [S1.11] | none (screen only in mr-sitting, B15/B16); destroyed at close | - | step 6 of the session |
| SEAT CHECK `sc:` / seat lines [S1.12] | unchanged string | set-bound key check | `--seat-check SET:@I=sc:HEX` or by eye |
| HEIR FILE `mr export --heir-file` [S1.13] | unchanged first line `mr export heir file: a pre-exported fallback: ...` | card ids, descriptors | none (consumer is a Core scan) |
| `mr member` / `mr lost-or-stolen` outputs [S1.13] | unchanged | seat keys / journal line | none |
| GUI save file v0 + hidden tiers [S1.13, P13] | no label (by design) | salt, item ids, slot | open with password; HT questions stay Brian's |
| mr-gui Sitting files `in/`, `out/` [S1.13] | removed with the Sitting secret screens (B5) | - | - |
| Plan I1 [S1.14, P1] | header `refugium-plan 1` | plan-id (links I1 to I2) | mr-gui refuses an I2 whose plan-id / plan-sha256 is not its plan's (N:564-565) |
| Hand-back I2 [S1.14, P2] | header `refugium-handback 1` | plan-id, plan-sha256, fps, records | as I1; I2's `hot` block gains `verified yes|no` (I-1) |
| Plates file I3 [S1.14, P3] | `label default|<L>` lines become the ENGRAVED title (`<L>`, or the root title for `default`) | - | RAM only; checked via the plates it produces |
| `verify code` [P11] | NOT ADOPTED (I-1) | - | - |
| ms1 single seed card `entr` outside Refugium [F1, E2, E2b] (merged) | unchanged: device title `ENTR`; bundle path untitled | tag `entr` (constant) | `ms verify` / device hand-type compare |
| ms1 K-of-N share [F2] | unchanged (device title = share id) | share-set id, index | `ms combine`; `ms verify` refuses a share |
| ms1 hashlock preimage + `hash:` sidecar record [F3, F11, E6] (merged) | unchanged `HASHLOCK PREIMAGE` / `NOT A SEED` + locator rows | digest first8..last8, mk1 stub | `ms decode` digest compare |
| hashlock phrase plate [F12 named, E7] (merged) | unchanged `HASHLOCK PHRASE` / `NOT A SEED` | as above | none |
| mk1 outside Refugium [F4, E4] (merged) | unchanged (no title; toolkit `# mk1: 444be`) | fp, stub, chunk id | `mk verify`, `mnemonic verify-bundle` |
| md1 keyless [F5] | unchanged | template ids | `md verify --template` |
| md1 keyed + toolkit engraving-card block [F6, E3] (merged) | unchanged `# === Wallet bundle: ...` block | policy id prefixes | `mnemonic verify-bundle` |
| BIP-39 word plate + seed words/passphrase/account-xpub artifacts [E1, F10] (merged) | unchanged: MFP 8 hex over words, no title | MFP | device `Verify Plate` |
| Word Card [F7, E12] (merged) | unchanged `# solo plate [0] (mk1, 88 words)` | none | `mnemonic word-card --decode` |
| mt1 set + TX text plates [F8, E9] (merged) | unchanged `TX XXXXXXXX n/m` / `SET XXXXX n/m` + legend | txid8 / set id | `mt verify` |
| `tx:` QR record + QR plates [F8, E10] (merged) | unchanged | txid8 | scan + `mt inspect` |
| SLIP-39 shares [F9, E8] (merged) | unchanged `<id> #<m>/<t>` | identifier | `slip39 combine` |
| Seed XOR shares, SeedQR digits [F9] | unchanged (none) | none | combine / decode |
| BIP-39 passphrase plate [E5] | unchanged; hidden in the Refugium build | SEED FP, COMB FP | none |
| Free-text plate [E11] | user's | none | test pattern only |
| me manifest/checklist, `me hash`, restore doc/census, sealed payload [E non-plate] | unchanged | chunk ids, pubhash | `me bundle`; eye compare of hash |
Count: 39 rows cover every section of the four catalogs (S1.1-S1.14, P1-P13, F1-F12, E1-E12 + E2b + E non-plate); merges stated in column 1; 0 dropped.

## C. Must-decides as they fall out of the scheme
**I-1 (verify selector / result / hot).** `mr-sitting verify --plan I1 --hand-back I2 --key <L> | --root <n> | --hot`:
selector REQUIRED (exit 2 lists the plan's blocks), one plate per run, exit 0 match / 1 mismatch, writes nothing (B38).
I2's `hot` block gains `verified yes|no` (B22 already demands it for every key). NO result code and no mr-gui record:
mr-gui's per-key text states a fact that stays true ("plate D was not checked during the session"), and points to the
check. Why: zero new id, zero holder typing, and no record that can say "verified" for a check mr-gui never saw (the
spawn goes through a terminal: its exit status is not a shipped channel, N:213). Rejected: AW's 8-hex verify code (new
id + formula + mr-gui field; P4 keeps it as Brian's alternative); a result file (B38).
**I-2 (verify-later for kit holders).** Use what `create` already prints. The closing checklist's `mr verify` lines
check a handed-out plate at its own kit with no I1/I2: open card `mr verify CARD --seeds OWN --keys KIT_MK1`, sealed
heir `mr verify --seeds OWN --seat-lines KIT` (RUN: rc 0 / rc 1 texts in B). The root plate: `mr-sitting child --check
CARD` (B16 parity). Change: N:369 drops "the kit notes name both, by plate kind" and "`child --check` also serves"
(AW 10) and says instead: `mr-sitting verify` is for the creator before `create`; after `create`, the checklist's
`verify` lines are the check, at each kit. `create` and kit notes unchanged. Rejected: I1+I2 in kits (names every
person; not runnable on paper); AW (b) "bring the plate back" (more holder travel than the shipped kit line).
**I-3 (B39 set-id label producer).** B39 stands. As AW 3: `create` accepts `--root-label-set-id` with `--root-record`
(remove the refusal at mr rootrun.rs:169-172 for that route); mr-gui re-runs the same `create` with the flag after the
first run accepts, requires the same set id and byte-equal card strings, shows T24's warning, keeps the second run's
kits. Kit keeps the default-label line and ADDS the plain-label line (spec L15196-15206 "in place of" -> "beside").
The label is PAPER (its ~600 chars cannot be a title). Its text's "by `mr child`" becomes "`mr-sitting child`" when
B16 removes `mr child` (Minor erratum, same manual page).
**M-5 (hot parent = a brought seed).** T half: `hot-seat @j`'s path must equal the last `hot-path`; refuse otherwise.
P half: AW's (b), `hot ? <len>` + `hot-parent <person> <role>` + `hot-floor-by-letter` table in I1; mr-sitting picks
the row once it reads the brought seed's letter. Holder: one session, no retype. Rejected: (a) second hot-only
session (a 24-word retype, against "fewest holder steps"); (c) mr-gui asks the holder to pick the letter from a
word-1 range table (one more holder step and a typed-letter mismatch path).

## D. Product points for Brian (terms: *plate* = any kept backup; *ms1 plate* = a seed's 75-char steel string;
*title* = the one line of free text SeedHammer cuts on a plate, max 18 characters; *kit line* = the sentence `create`
prints for a kit today; *letter* = A..P, read from the seed's first word, shown on the card's seat map)
**P1. Where does a seed's letter physically go?** Today `create` says "engrave letter D as a plain label next to this
ms1 plate", but SeedHammer's payload route has no label field: every Refugium ms1 plate comes out titled `ENTR`
(sh unlock_session.go:352-360). Ordinary case: a BIP-39 SeedHammer plate carries the fingerprint and no title; plain
`mr create` leaves it to the holder (marker, stamp). Options: (a) W6 sends the letter as the plate's title (new
optional title on sealed ms1 records, me + sh); (b) holder hand-stamps it; (c) a second free-text plate per seed.
**Recommend (a)**: one plate per seed, the letter on steel, no holder step; cost in E. (b) adds a step per seed and a
label that a fire can erase; (c) doubles plates.
**P2. What is cut on a ROOT plate?** The root's kit line (99 chars) cannot be a title. Ordinary case: an ordinary
codex32 seed plate is titled `ENTR`. Options: (a) `ENTR` (shipped device title; the root looks like any codex32 seed:
deniable) + the kit line on paper as today; (b) a short cut warning, e.g. `KEEP NONSTD PATHS` (17 chars; wording is
yours) + paper kit line; (c) a second plate carrying the full 99-char sentence. **Recommend (b)** if you accept a
wording: the plate then tells a finder "keep it" after the paper is lost (fire), at no extra plate; (a) if deniability
must be total. Holder: no extra step either way; (c) one more plate per root.
**P3. The md1 card `create` prints: a plate or not?** No kit line assigns it today and `mr decode CARD` reprints it;
N:133 lists md1 among W6's plates. Ordinary case: a toolkit bundle engraves md1 because it IS the wallet record there;
in Refugium the mr1 card carries it. **Recommend: not a plate** (drop md1 from W6's list). Holder: one fewer plate.
**P4. After a later `mr-sitting verify` passes, does mr-gui remember it?** Ordinary case: `mr verify` prints pass/fail
and records nothing. Options: (a) nothing recorded, mr-gui's text states the true fact "not checked in the session";
(b) AW's 8-hex code typed into mr-gui. **Recommend (a)** (no new id, no typing, cannot record a check that did not
run). Holder: with (a) the note stays in mr-gui; with (b) one 8-char typing per late-checked plate clears it.
**P5. Hot child plate's cut title.** Options: (a) its own letter like every seed (one rule); (b) `HOT CHILD A/24/0`
(16-17 chars). Ordinary case: `create --hot-child` prints a long kit line naming parent and index. **Recommend (a)**:
one rule; the kit line already says "hot child 24/0 of seed A". (b) helps a finder but links the plate to seed A.
**P6. M-5** as in C (recommend (b)). Holder: one session instead of two.

## E. What changes where (cost: S = under a day, M = days, L = a week+; every row also owes a review round)
| # | Repo / file | Change | Shipped text touched | Cost |
|---|---|---|---|---|
| 1 | mr wt-mr-refugium-os `design/DESIGN_refugium_os.md` (frozen: §4 errata list) | §2.13 L585-589: W6 cuts the I3 `label` as the plate TITLE (`<L>`, or the root title per P2), not the 99-char sentence beside it (no such slot: Important finding 1); N:133 drop md1 (P3); N:369 per I-2; I2 `hot` `verified` (N:563); I-1 selector; M-5 grammar | none shipped | S |
| 2 | mnemonic-engrave `SPEC_encrypted_payload_delivery.md`, `crates/me-cli/src/seal/record.rs` | optional per-record title for an ms1 record (<=18, refuse if `TitleString` would drop a character); admit `mr1` card records for W6 | none (new field) | M |
| 3 | seedhammer fork `gui/unlock_session.go:352-360`, `gui/unlock_platelist.go:44-66`, payload classifier | use the record title when present (else `id`, today's behaviour); classify/engrave `mr1`; refugium build tests | device titles unchanged when no title is sent | M |
| 4 | mr `crates/mr-codec/src/app/create/rootrun.rs:169-172`, `kits.rs` (~3490), `error.rs:672-676`; spec L15196-15206; toolkit manual `45-mr.md` | `--root-label-set-id` with `--root-record`; kit keeps default line + adds plain label "beside"; `mr child` -> `mr-sitting child` in the label at B16 parity | the flag's kit line (2 stdout lines change, AW run) | S-M |
| 5 | mr `mr-sitting` (W1 spec, new) | `verify` selector required; hot `verified`; M-5 table read | new binary | S inside W1 |
| 6 | rw mr-gui (W2) | fact-text per `verified no` key (P4a); B39 re-run of `create`; M-5 table; no md1 job | none shipped (mr-gui texts are new) | S-M |
| 7 | toolkit manual `docs/manual/src/40-cli-reference/45-mr.md` | rows 4 (flag text) and the `mr child` -> `mr-sitting child` move (owed by B16 anyway) | yes, lockstep | S |
Unchanged by this scheme: every `create` kit line except row 4's, every `mr verify` text, ms/mk/md/mt/toolkit texts, device titles of non-Refugium plates, all ids.

## Findings
- **Important 1**: N §2.13 (L585-589) has W6 engrave the 99-char default root label "beside each ms1 plate", but the shipped engrave path has no label slot (payload records carry strings only, sh unlock_platelist.go:44-66; ms1 title = codex32 id, unlock_session.go:352-360; title max 18 and silently filtered, backup.go:76,116-127). The note promises a cut it cannot make; fix = E1-E3 + P1/P2.
- Minor 1: `plain_label` (error.rs:672-676) tells the holder to use `mr child`, which B16 removes at parity.
- Secret-handling follow-up (never gates): `mr verify --seeds <wrong seed> --seat-lines` echoes all 24 words on stderr on mismatch ("seed 1 read as English: abandon ... art"; /scratch/cache/plate-catalog/minimal-change/sl_bad.err).
- Open (needs Brian): P1-P6 above; wording of P2(b).

## Essential files
- /scratch/cache/wt-mr-refugium-os/design/DESIGN_refugium_os.md:132-139, 223-247, 357-376, 521-596
- mr crates/mr-codec/src/error.rs:393, 672-680; kits.rs:1667-1700, 2210-2235; app/create/rootrun.rs:166-173 @4e927cc7
- seedhammer backup/backup.go:76, 116-127; gui/unlock_session.go:296-365; gui/unlock_platelist.go:28-66 @a41e9195
- /scratch/cache/plate-catalog/refugium-shipped/r1.out:423-520 (kit lines, closing checklist)
- /scratch/cache/wt-mr-refugium-os/design/agent-reports/architect-refugium-os-freeze-walk.md:24-118

Counts: plate rows 39 (all catalog sections covered, 0 dropped); must-decides answered 4 (I-1, I-2, I-3, M-5); product points 6; changes 7 rows; Critical 0, Important 1, Minor 1, secret-handling follow-ups 1.
