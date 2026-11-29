**⚠** r1: 0C/8I/11M/5N

# Review r1: refugium-os design note (umbrella + W1 mr-sitting)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), agent type reviewer. Head aca0452a, base 4e927cc7.
Tags: [draft-1] = Opus 5.5 medium, 7d390668; [fold] = Sonnet 5.5 medium, fa3a828e.

## Findings

### I-1 [draft-1] I2's hot block cannot drive `mr create`: `--hot-parent-passphrase` is required and I2 is barred from carrying it
- Location: DESIGN_refugium_os.md L521-522 (I2 `hot` lines), L533-534 (`hot` bullet), L329 ("I2 carries no 'has a passphrase' flag"), L393-397 (§2.10 composes `create` from I2 with no hot flags).
- Failure: installed `mr` 4e927cc7, `crates/mr-cli/src/create.rs:285` has `--hot-record` `requires_all = ["hot_child", "hot_key", "hot_parent_passphrase"]`. Run:
  `mr create --network signet --template-preset owner-heir --hot-child B:12 --hot-record B/12/0=abandon`
  -> exit 2, "the following required arguments were not provided: --hot-key <record>... --hot-parent-passphrase <yes|no>". Spec L19314-19319 says the kit notes need that yes/no, and `--hot-parent-fp` is required "when this card has a seat of letter L but a hot seat" (the note's own example: hot parent B fills @0 and @3). The note's I2 gives `--hot-record` and `--hot-key` only, and §2.6 forbids the yes/no. mr-gui cannot compose a runnable hot mint from I2, and an implementer must choose between breaking the deniability rule and dropping the hot child. It also omits `--hot-child <L>:<len>` and `--hot <@j>` (the plan's `hot` block has no seat binding; only a `hot-path`).
- Fix text (§2.12 `hot` bullet, replace): "`hot`: everything `create`'s record route needs (spec L19306-19326): `hot <L> <12|24> <i> <word 1>` (-> `--hot-child <L>:<len>`, `--hot-record <L>/<len>/<i>=<word>`), one `hot-key` line per required path (-> `--hot-key`), `hot-seat @<j>` copied from the plan (-> `--hot @j`), and `hot-parent-passphrase yes|no` (-> `--hot-parent-passphrase`, required by `create`). `--hot-parent-fp` is key <L>'s `fingerprint`. The yes/no is the one passphrase fact I2 carries, because `create` and the kit notes need it; it is written only when the plan has a `hot` line." Then amend §2.6 L329 to "I2 carries no 'has a passphrase' flag, except `hot-parent-passphrase` (above)", and add `hot-seat @<j>` to I1's `hot` block (L461-466, L488-489). If Brian's deniability rule must win instead, record that the hot child stays on `--seeds` and say so in §2.10; either way it is a product point to rule, not for the spec author.

### I-2 [draft-1] Hot child: the note names the wrong codec search (indexes 16+, not the hot seat's 0-15) and gives mr-sitting no hot-child history floor
- Location: L238 (§2.4 table, "Hot child | ... BIP-85 child index 0-15, first free letter (`bip85::first_free_from_16`)"); I1 `hot <letter> <12|24>` L461, L488-489; I2 L521.
- Failure: `crates/mr-codec/src/bip85.rs:95-128` `first_free_from_16` searches `for index in HOT_RESERVED..FREE_SEARCH_LIMIT` (HOT_RESERVED = 16, L38-40 "Indexes 0 ... HOT_RESERVED - 1 ... are the hot seat's"): it returns index >= 16, the lettered-bundle-entry rule, never a hot child. A spec author who copies the cited function makes a "hot" child at index >= 16; `create --hot-record` then refuses it at syntax (spec L19359-19363, "i one of 0 ... 15", exit 2), after the child was shown, recorded and possibly engraved. The right search is `hot::hot_child_search(parent, length, taken, history)` (`crates/mr-codec/src/hot.rs:256`), which starts above the parent's hot-child floor from `history`. I1 carries no history (no sibling cards, no retired children, no first-child attestation), so mr-sitting cannot compute the floor: with a parent that already issued a hot child on another set, a search from 0 re-issues that child (the reuse the floor exists to stop; spec L18611-18613 "The history input is mandatory") and `create` then refuses at its floor check (spec L19495-19500) only if mr-gui passes the sibling card. The `taken` set is also undefined for a plan with a `?` existing key whose letter is not yet read (§2.4 L250-252 refuses a clash with "another key of the plan" but the session order of hot child vs existing key is not stated).
- Fix text: §2.4 table row -> "Hot child | none: BIP-85 child of parent L at the first index above the parent's hot-child floor, through 15, whose letter is not L's and not taken on the card (`hot::hot_child_search`, spec §5c 'One floor per parent') | ...". I1 `hot` block gains `hot-floor <none|0..15>` (mr-gui computes it from the history input it will give `create`: `--first-hot-child` -> `none`, else the sibling/retired floor) and `hot-taken <L,…>` (every seat letter of the card and every lettered bundle entry); §2.7 order: "the hot child is derived after every `existing` key's letter is read, with those letters in `taken`". I2's `hot` block then records the index chosen, and mr-gui passes the same history input to `create`.

### I-3 [draft-1] Verify of a `letters none` root regrows nothing, so its grown keys are marked verified with no comparison (false PASS)
- Location: L352-355 (§2.8 "each root plate (re-derives every child in its mask, compares every child's fingerprint and every seat xpub) ... A plate covers the keys it regrows"); I1 allows `letters none` (L473-476); creator grown key has no plate of its own (L235).
- Failure: a `none` root has mask 0 (`mr root --letters none`, `crates/mr-codec/src/app/root.rs:7` NONE_WARNING: "this plate will name no letter ... `mr child` grows only the letters typed in `--letters`"). Followed literally, verifying that plate re-derives "every child in its mask" = no child, compares nothing, and the plate "covers" the creator's grown key B, so I2 writes `verified yes` for B with no fingerprint or xpub compared. A mistyped root plate (or wrong root passphrase) then passes the required verify step. The plan rule at L474 ("when it is not `none`") shows the author knew `none` exists, but §2.8 does not cover it.
- Fix text (§2.8 first bullet): "each root plate (re-derives, by walk 2b, every child the plan grows from that root: its mask letters, or for `letters none` the letters of the plan's `grown root <n>` keys; compares each child's fingerprint and every seat xpub of those keys)". Add to §2.12's `root` bullet: "`letters none` is written as `letters none`, with one `child` line per letter grown."

### I-4 [draft-1] Root plates engraved with "label A" (and a root number), against the owner's ruled root-plate label
- Location: L234 (§2.4 "the root's ms1 plate, label A"); L547-548 (I3 `plate root 1` / `label A`); L556-557 (W6 engraves "the letter ... as a plain label beside the ms1 plate").
- Failure: spec L15165-15180 (owner rulings 2026-10-07 21:09 and 21:43 UTC): a root plate's default label is exactly "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device", and "carries no root number, letter or set id ... so two roots' plates carry the same label". The "engrave letter <L> as a plain label" rule (spec L14614-14617) is for seed plates. Following I3 literally, W6 engraves "A" beside a root plate (and I3 numbers it "root 1"), marking it as a root on the steel, the one thing the owner ruled must stay ambiguous. The plain label (`--root-label-set-id`, spec L15196-15206) needs the card's set id, which does not exist yet when B31 engraves in-session before `create`; the note does not say that option is gone or deferred.
- Fix text: §2.4 table Root row Plate cell -> "the root's ms1 plate, with the default root label (spec L15173-15174, verbatim), never a letter or number"; I3 root block -> `plate root 1` / `label default` (W6 engraves the spec's default label text for `label default`, the letter for `label <L>`); add to §2.8 or §2.13: "The set-id plain label (`--root-label-set-id`) cannot be engraved in-session, since the set id is known only after `create`; it is offered after `create` as a separate label, or dropped (Brian)". The last clause is a product point to put to Brian.

### I-5 [draft-1] The parity test demands byte-equal stderr and exit codes, but `mr-sitting` adds a network test `mr root`/`mr child` do not have; no test seam is decided
- Location: L570-575 (§2.14 parity test: "byte-equal stdout, byte-equal stderr ... and equal exit codes over ... networks {signet, regtest, mainnet derivation only}"); L372-392 (§2.9 network test on every subcommand, off the stick).
- Failure: installed `mr` has no network test (`crates/mr-cli/src/root.rs:53` ignores `_network`; no `/sys/class/net` read anywhere in `crates/`). Any CI runner or dev machine has a non-`lo` netdev, so `mr-sitting root --network signet` prints the M5 warning on stderr (stderr differs) and `--network main` refuses unless the B2 sentence and the "are you sure" answer are typed (stdin and exit code differ). As written the gate cannot pass; to make it pass, an implementer must invent a bypass of the network test (env var, hidden flag, cfg), which, if it ships, defeats B2/B34's refusal. That choice is design, not implementation.
- Fix text (§2.14, after "equal exit codes over:"): "Both binaries run inside a fresh network namespace with sysfs remounted, so `/sys/class/net` holds only `lo` and the network test prints nothing: `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec <binary> <args>'` (Linux, unprivileged user namespaces; a bare `unshare -rn` still shows the host's interfaces in `/sys/class/net`). The shipped binary has no switch, env var or cfg that skips the network test. Separate rows, outside the parity suite, run `mr-sitting` with real netdevs and check the signet warning and the mainnet refusal." Reviewer ran both forms on this machine: `unshare -rn ls /sys/class/net` listed 8 interfaces; `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && ls /sys/class/net'` printed only `lo`, exit 0. CI runners must permit unprivileged user namespaces (GitHub ubuntu runners: to confirm in the spec, else the spec names the fallback).

### I-6 [fold] M6's "verify later" route was dropped in the fold, and M6's text as approved names a check that cannot verify a non-root plate
- Location: L101-102 (§1.5 W2 "mr-gui may mint with a `verified no` key, with a per-key warning (M6)"); L360-362 (§2.8 Override). Draft 1 (2923bfb9) M6, approved as written: "mint allowed, mr-gui shows a per-key warning and the kit-notes step to verify later with `mr-sitting child --check` or a plate check." The fold kept the warning and dropped the verify-later step, so a `verified no` key has no route to verification after the session is wiped (§2.7: "A wiped session cannot be resumed"), and `mr-sitting` has no verb that verifies a plate outside `sit`.
- Failure (advice lens on M6 as approved): `mr-sitting child --check` is `mr child --check`, which reads the plate as a ROOT. Run on a lettered non-root seed: `printf '%s\n\n\n' "$(printf 'zoo %.0s' $(seq 23))vote" | mr child --network signet --letters B` -> exit 0, "warning: root 1 has letter P: a root has letter A by convention ...", then prints the words of a "child B" that seed never made. So for a drawn, existing or non-creator grown plate marked `verified no`, the approved remedy either verifies nothing or (with `--check` and the card) reports a mismatch for a correct plate. "A plate check" names no command; the only current one, `mr verify --seeds`, takes the seed on argv (S6).
- Fix text (§2.8, after the Override bullet): "A plate marked `verified no` is verified later with `mr-sitting verify --plan <I1> --hand-back <I2>` (new subcommand: the §2.8 verify step alone, reading the public I1/I2 and the typed plate and passphrase, comparing fingerprint and every seat xpub; writes nothing; exit 0 on match, 1 on mismatch). For a root plate `mr-sitting child --check --network <net> MR1_CARD` also serves. mr-gui's per-key warning names the first command; the kit notes name both, by plate kind." This adds a subcommand, so it is Brian's to rule (M6 as approved named only the `child --check` route, which does not cover non-root plates).

### I-7 [fold] Parity requires `mr-sitting child` to print "these words carry no passphrase: load them with none", which B29 makes wrong advice
- Location: L570-575 (§2.14 parity: byte-equal stderr, "secret channel included"); L318-323 (§2.6, B29: grown seeds MAY carry their own passphrase; spec L30433 "superseded"); L639 (§4 erratum for L30433); L582-587 (kit notes name `mr-sitting child` for heirs regrowing).
- Failure: every `mr child` words print ends with `crates/mr-codec/src/error.rs:357` "these words carry no passphrase: load them with none, and export their keys with none" (run above: `mr child --network signet --letters B` printed it, exit 0). Parity forces `mr-sitting child` to print it byte for byte. An heir whose grown seed was given its own passphrase under B29 regrows with `mr-sitting child`, follows the line literally, loads the words with no passphrase and gets a wallet with none of the seat's keys. The note both supersedes the line (§2.6, §4) and requires it (§2.14); O3 leaves the kit-note wording open but does not resolve which the binary prints, so the spec author must choose.
- Fix text (§2.14, after the parity list): "Exception to byte parity: the words print's last line. `mr-sitting child` prints instead 'load these words with the passphrase this seed was given when it was made, or with none if it was given none' (text final in the spec under O3), and the parity suite compares stderr with that one line substituted on both sides." Add the matching erratum to §4: "`mr_codec::error` L357's line, printed by `mr child`, changes with B29".

### I-8 [draft-1] "A published test tail" is undefined for a drawn (252-bit) seed
- Location: L306-307 (§2.5 "refusals on every source (as `mr root`, ...): ... a published test tail (`PUBLISHED_TEST_TAILS`)").
- Failure: `crates/mr-codec/src/bip85.rs:294-303`: each `PublishedTail` is a 237-bit root tail (bits 19-255, 60 hex digits) plus an optional raw root input; "`mr root` compares the raw input and the tail". A drawn seed has 252 holder bits (4-255) and no tail in that sense, and the spec's published lettered seeds (e.g. its 24-word test vectors) are not in that list at all. The spec author must choose which bits of a drawn seed are compared with which list; one choice (compare nothing) fails open and lets a holder make a funds seed from a published vector's flips or rolls.
- Fix text (§2.5 refusals bullet, replace the last item): "a published input: for a root, `PUBLISHED_TEST_TAILS` as `mr root` applies it (raw input and bits 19-255); for a drawn seed, the same list compared on the raw input and on entropy bits 19-255, and also every 24-word test vector the spec or TRACE prints (a new list `PUBLISHED_TEST_SEEDS`, compared on the whole 256-bit entropy)."

## Create-input table (check 1)

| Command / flag as the note uses it | Real `--help` (mr 0.1.0-alpha.1 4e927cc7) | Verdict |
|---|---|---|
| `mr create --keys-file <keys>` | "A file of keys: one key per line (a plate or a record, with its `@i=` binding)" | OK |
| `--seat-map <letters>` | "One seed letter per stored seat" (stored numbering; `@j` in records is typed) | OK; mr-gui translates (Minor M-6) |
| `--role <name>=<role>:<letters>` | `<name>=creator\|heir\|cosigner\|executor:<seeds>` | OK |
| `--hot-record <letter>/<12\|24>/<i>=<word>` | same | OK, but requires `--hot-child`, `--hot-key`, `--hot-parent-passphrase` (I-1) |
| `--hot-key` | `[fingerprint/path]xpub`, one per path | OK |
| (absent) `--hot-child`, `--hot`, `--hot-parent-passphrase`, `--hot-parent-fp`, history input | required or conditionally required | MISSING (I-1, I-2) |
| (absent) `--same-seed` | "Accept two seats of the template filled by one seed" | needed by the note's own example (key B at @0 and @3) (Minor M-7) |
| `--root -`, `--root-letters` | present | OK |
| `--root-record <file>` | new | internally consistent with B30; omits `--root-first-card`/T21/T24 mapping (Minor M-8) |
| `mr root --network --letters <L,…\|none> --from coins\|dice\|pills` | `--network` defaults to `main`; `--letters` takes `none` alone | OK; note shows `--network` as if required (Nit) |
| `mr child [--check] --network [--letters] [MR1_CARD] [--card <mr1> …]` | `[MR1_CARD]...` (several strings) | synopsis shows one (Nit) |
| `-loadblock=<file>` | Core 64a7c7cbb9 `src/init.cpp` L503 "Imports blocks from external file on startup" | OK |
| `scantxoutset` | `src/rpc/blockchain.cpp` L2272 | OK |
| `-blocksxor`, `xor.dat`, `linearize-data.py` L79-84 | as cited | OK |
| `picotool` BOOTSEL | picotool README L3 "interacting with RP2040/RP2350 devices when they are in BOOTSEL mode" | OK |
| `mk`, `me` | not printed as commands by the note | n/a |

## Protocol facts (check 4)
- BIP-39 L42-59 (raw bips master): CS = ENT/32, 11-bit groups: matches. BIP-85 L56 HMAC-SHA512(key="bip-entropy-from-k", msg=k), L113-117 path `m/83696968'/39'/{language}'/{words}'/{index}'` and truncation to 256 bits for 24 words: matches. BIP-93 L74 (threshold "0" -> share index "s"), L165 (codex32 secret): matches.
- Core 64a7c7cbb9: init.cpp L483-486 `-blocksxor`, L503 `-loadblock`; blockstorage.cpp L1256 `LoadExternalBlockFile(file)` with no unknown-parent map; validation.cpp L5081-5088 skips an out-of-order block (`continue`) unless a map is passed, L5150 `if (!blocks_with_unknown_parent) continue;`: all as the note says.
- Linux: `drivers/net/Makefile` L23 `obj-$(CONFIG_NET) += loopback.o`, so `lo` survives `CONFIG_NETDEVICES=n` (W3's inference holds for loopback).
- Codec: `par::STACK_BYTES = 64 << 20` (par.rs L31), `root::root_from_draws`, `root::read_root`, `bip85::grown` (L164, takes any `&Xpriv`) exist as cited; `bip85::first_free_from_16` is the wrong function for a hot child (I-2).
- Script model: the hand-dice DP, fairness enumeration, overshoot (0.4) and biased-die figures are correct for the stated map. The collision figures model only random letters among brought seeds; the note applies them to a clash with "another key of the plan", whose letters are fixed (Minor M-9).

## Case table (check 2; only rows with an undecided or wrong cell are findings)

| Rule | Input case | Decided output (note line) |
|---|---|---|
| coins | N chars H/T/1/0, ws ignored | accept (L287-288) |
| coins | other count / other char / all equal | refused as `mr root` (L287, L306) |
| hand dice | under N bits | refused naming count (L294) |
| hand dice | last roll overshoots by 1 | second bit dropped (L291-292) |
| hand dice | rolls after Nth bit | refused (L295) |
| hashed dice | root <92 / drawn <98 | refused (L300-301) |
| pills root | 22 words, 237 kept | (L302-303) |
| pills drawn | 7 flips, 22 words, 3 flips | (L303-305) |
| any source | published input, drawn seed | UNDECIDED (I-8) |
| letter, drawn | plan `key L` | chosen bits (L236) |
| letter, existing | read top 4 bits; clash with plan key -> refused | (L250-252); clash with hot child: UNDECIDED (I-2); read letter A: UNDECIDED (Minor M-2) |
| letter, grown | walk 2b at key letter | (L235) |
| letter, hot | first free | WRONG function, no floor (I-2) |
| passphrase | every seed, twice, empty = none | (L316-317) |
| passphrase on grown/hot | warned; verify/kits [O3] | parity forces "load them with none" (I-7) |
| verify | match / mismatch / skip with typed ack | (L357-362) |
| verify | `letters none` root | false PASS (I-3) |
| verify later | `verified no` key after wipe | no route (I-6) |
| network | on stick | no test (L376) |
| network | off stick, only `lo` | no text (L379) |
| network | off stick, other netdev, signet/testnet/regtest | warn, proceed (L382) |
| network | off stick, other netdev, mainnet | refuse; typed override + are-you-sure (L383-389) |
| network | `/sys/class/net` unreadable | networked (L379) |
| network | declined | "exits with the refusal's code" (code value: spec) |
| RAM dir | tmpfs/ramfs | I3 written (L335-337) |
| RAM dir | absent / not tmpfs | no I3, screen only, warning (L337-338) |
| RAM dir | stale dir found | wiped first (L346); live dir of a concurrent run: UNDECIDED (Minor M-3) |
| I1 parse | unknown key/block, repeated key, later major | refused naming line (L424-425); `seat`/`hot-path` repeat by design (Minor M-4) |
| I1 parse | coin step disagrees with network | refused (L469-470) |
| I1 parse | two `key ?` blocks | "Letters distinct" ambiguous (Minor M-4) |
| I2 parse (mr-gui) | plan-id / sha / network mismatch | refused (L535-536); `networked yes` consumer action: UNDECIDED (Minor M-5) |

## Minor
- M-1 [draft-1] `$XDG_RUNTIME_DIR/refugium-sitting/plates` and I2 on a vfat USB drive: mode 0600 cannot be set on vfat (I5's USB drive); say the mode applies where the filesystem supports it (privacy only, N2). Secret-handling class, never gating.
- M-2 [draft-1] An `existing` seed whose read letter is A (a root-shaped seed; spec T5/G10a) has no decided outcome (warn as G10a, or refuse); L242-246.
- M-3 [draft-1] "A run that finds a stale `refugium-sitting/` wipes it" (L346) cannot tell a stale dir from a live one: `mr-sitting child` run in a second terminal during `sit` wipes the live I3 that W6 is engraving from. Fails closed (W6 finds no file); needs a lock or pid file. Two conditions: concurrent run, during engraving.
- M-4 [draft-1] I1/I2 "a repeated key ... is refused" (L424) contradicts `seat`, `hot-path`, `record`, `child`, `hot-key` lines, which repeat by design; and "Letters distinct in the plan" (L478) does not say two `key ?` blocks are allowed. List the repeatable keys and say `?` may repeat.
- M-5 [draft-1] What mr-gui does with `networked yes` (M5: "shown by mr-gui") and with `verified no` beyond the warning is not in §2.12's consumer rules.
- M-6 [draft-1] §2.10 does not say that `--seat-map` is by stored seat while `@j` in records and `seat` lines is typed numbering (help: "One seed letter per stored seat"); mr-gui must translate.
- M-7 [draft-1] The note's own I1 example (key B at @0 and @3) needs `create --same-seed`; §2.10's composition omits it. Also a grown co-signer needs `--accept-grown-cosigner`.
- M-8 [draft-1] §2.10's list of what `--root -` gives that `--root-record` must replace omits `--root-first-card` (T25), T21 move checks and T24 labels (B17 names "T21 root move checks and root plate labels").
- M-9 [draft-1] L251 justifies the letter-clash refusal with "3 random seeds share a letter 18%", but the refusal is about a brought seed vs fixed plan letters: with k other letters fixed the clash odds are k/16 (5 keys: 31%). Wording of the figure, not the rule.
- M-10 [fold] O3's list does not include the `--root-record` fingerprint check: under B29 a grown key's seat fingerprint (with its own passphrase) differs from the root block's `child <L> <index> <fp>` (walk 2b's fp with "" , spec L14741), so the check §2.10 promises would refuse it.
- M-11 [draft-1] Stick detection's "no network driver modules loaded" (L374) has no defined test (the stick has `CONFIG_MODULES=n`, so `/proc/modules` is absent); say absent = none loaded.

## Nit
- N-1 [fold] Header and §3 still say "B1-B34" and "values [O4]" (L9, L115, L374); B35/B36 have since ruled O4 (`ID=mr-sitting-stick`, `-mr-sitting`).
- N-2 [draft-1] §2.3 `child` synopsis shows `[MR1_CARD]`; `mr child` takes `[MR1_CARD]...`.
- N-3 [draft-1] §2.3 says "In `root` and `child`, `--from dice` means the hashed method"; `child` has no `--from`.
- N-4 [draft-1] entropy_arith.py prints "99 rolls = 255.9 bits; 92 rolls = 237.8 bits" on both hashed-dice lines, including the 252-bit line, where 92 is irrelevant.
- N-5 [fold] S10 is listed before S9 in §1.3.

## Design concerns (ungraded)
- With mr-gui on the stick at v1 (N1), plan and hand-back need not cross a USB drive at all; I5's "read-only for untrusted media" would block writing I2 to the plan's drive if it does.

## Provenance
All 8 Important and the Minors/Nits are first-round findings on draft 2 (head aca0452a). Of them, I-6, I-7, M-10, N-1 and N-5 came from the fold commit fa3a828e (Claude Sonnet 5.5, claude-sonnet-5-5, medium); the rest from draft 1, 7d390668 (Claude Opus 5.5, claude-opus-5-5, medium).

r1: 0C/8I/11M/5N
