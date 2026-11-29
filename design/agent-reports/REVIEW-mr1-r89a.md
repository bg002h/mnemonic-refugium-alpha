# REVIEW mr1 r89a: build errata E50 to E52 fold, status entries and §1 to §6

**Counts: 0 Critical / 1 Important / 7 Minor / 7 Nit**

Reviewer: independent adversarial reviewer (r89a). Date 2026-10-04.
Subject: the uncommitted diff of `design/SPEC_refugium_mr1.md` (master
`3c2331b` plus the fold). Scope: the status entries (L1-3191, mainly the new
"Build errata E50 to E52 fold" entry, L3051-3183) and §1 to §6 (L3192-9198).
Line numbers are the working tree's.

Checked against: errata E50 to E52
(`/mnt/project-files/spec-thread/e50-e53/SPEC_ERRATA_at_65f45c0.md`
L3781-8247); the five worklists; `design/agent-reports/FOLD-e50-e52.md`;
`NOTES-from-fix-thread.md`; the build at
`origin/claude/project-thread-o0042a` = `65f45c0` (sources extracted with
`git archive` and grepped); and Bitcoin Core v28.0 source, which confirms
`MAX_SIZE = 0x02000000` (`src/serialize.h` L32), the HTTP body cap
(`evhttp_set_max_body_size(http, MAX_SIZE)`, `src/httpserver.cpp` L455) and
`-testnet4` (`src/chainparamsbase.cpp` L21; absent in v27.0).

Verified as correct and not reported below: the owner-ruling times and words
(E50 10:28 "Warn, refuse if none checked"; "Use -stdin" 14:28; "-testnet plus
note" 05:35 UTC; R2-20 18:21 UTC); the four fix-list choices approved by
reaction (errata L5917-5933, items 1-4); the E50/E51/E52 build commit ranges
(all ancestors of `65f45c0`); Build impact (2) (`plates.rs` L1134 prints
`--network mainnet`, an accepted alias, `network.rs` L88); Build impact (3)
(`check_stubs_on` takes one expected stub); Build impact (5) (`uprun.rs`
L573); and these printed texts against the build: the kit note for
`--seed-language` (`seeds.rs` L1360), the plate-check line (`seedrun.rs`
L53), the stub "another card's" texts (`plates.rs` L559, `error.rs`
L938/L960), the record depth and foreign-key refusals and the stripped-record
warning (`plates.rs` L188, L442, L452), the mk1 checksum texts (`error.rs`
L2824-2829), `repair`'s note, card-check, lone-chunk and not-a-card lines
(`repair.rs`), `NotAChunk`, `GroupsSplit`, `LoneChunk`, `Uncorrectable`, the
R2-9 one-word-run refusal, the ms1 mixed-case refusal, `SeedFillsNoSeat` and
its three tails, `SeatNoFingerprintSeed`'s tail with the R2-7 note,
`SeedPlateDisagree`, `FingerprintOverLetter`, the unnamed-seed refusal of
`create`/`upgrade` (`create.rs` L1219, shared with `upgrade`), the role
table's records line (`create.rs` L861), the same-seed quorum line
(`create.rs` L933), the `--retire-child` and `--first-hot-child` tails
(`error.rs` L638-720, `hotrun.rs` L187), the `--compromised` texts
(`error.rs` L448, `create.rs` L2352), the lock-up window line (`guard.rs`
L1349), `(reached)`/`any time, an open row` (`tip.rs` L330-333), the 4,096
path refusal (`error.rs` L2578), the classic repeat warning (`policy.rs`
L278-292), the `md descriptor` command and partial note (`member.rs`
L537, L573), and the closing checklist incl. the R2-7 passphrase step
(`guard.rs` L2111-2210). No secret-handling or funds-safety regression was
found in scope: every new text names only positions, letters, fingerprints,
stubs and paths, and every new behaviour fails closed in the read verbs
except where an owner ruling (E50 option A, R2-20) says otherwise and the
spec says so.

---

## Important

### I-1. Build impact (1) says the `address` command matches the build at `65f45c0`. It does not.

L3166-3170: "**Build impact** (at `65f45c0`): (1) every reading and erratum
above matches the build (…), including the `address` command's flags and
canonical strings".

At `65f45c0`, `address`'s migrating line still ends with the bare
placeholder (`crates/mr-codec/src/handout.rs` L999-1004): "take that row's
epoch from `mr current --slot <it>`". The line has no per-row command: no
card strings, no `--network`, no `--height`/`--time`, no `--accept-tip`, no
`--min-lead`. `grep accept-tip` over `handout.rs` and `address.rs` finds
nothing, and no `mr current` text exists anywhere in the build except
`uprun.rs` L573 and `policy.rs` L174.

So the journeys round 3 fold's own Build impact (5) (L3045, "`codec/handout.rs`'s
migrating line (M-r)") is still open. The new entry contradicts it, and it
hides a build change that has three parts:
- the journeys r3 (e) command;
- `--accept-tip`/`--min-lead` when given (the PR 24 build review's
  *default*);
- canonical strings.

The `<it>` the build prints is also exactly the redirection that the
capitals rule (§7 L9424-9427) forbids. The build note this review was given
("§7 `address`'s per-row `mr current` command carries …") may describe work
in progress on another branch, but the entry pins the claim to `65f45c0`.

**Fix:** remove "including the `address` command's flags and canonical
strings" from (1). Add a Build impact item: "(8) `address`'s per-row `mr
current` command (journeys r3 (e), with `--accept-tip` and `--min-lead` when
given and the card's canonical strings, §7 `address`) is not at `65f45c0`,
which still prints `mr current --slot <it>`: a build change, with the
journeys round 3 fold's Build impact (5)". If a later build commit has it,
cite that commit in place of `65f45c0`.

---

## Minor

### M-1. "What option A gives up (owner ruling)" labels as ruled a residual written after the ruling.

L6981-6982: "**What option A gives up** (owner ruling): a wrong seed whose
letter is outside the seat map passes beside any one checked seed with only
the warning (… on a 3-letter card a wholly wrong seed's letter is outside the
seat map 13 times in 16) …".

The fold's own open question 1 (FOLD-e50-e52.md) says this residual "was
written into the errata after the 10:28 ruling". The errata (L4088-4100)
records it under the ruling's heading as the review r2 m2 / probe Na
analysis, not as words the owner saw. The parenthetical "(owner ruling)"
next to the residual tells a reader that the owner explicitly accepted the
13-in-16 exposure. The arithmetic itself is right: 13 of 16 letters are
outside a 3-letter map.

**Fix:** "**What option A gives up** (the cost of the owner's ruling, as the
build's review r2 m2 measured it after the ruling; to be re-shown to the
owner, §9): …". Alternatively, drop "(owner ruling)" and keep the bullet's
header label as the only ruling mark.

### M-2. The CI go-ahead is quoted with words that no input contains.

L3078-3079: '(5) The CI shells go-ahead, "You are go for installing fish and
zsh in CI" (2026-10-02 18:19 UTC), backs the "every shell" texts'.

None of the following contains these words: the errata (L8244 records only
"owner go-ahead 2026-10-02 18:19 UTC"), the worklists (WORKLIST-E51b W25:
"Owner ruling recorded … owner go-ahead"), the NOTES file, or the build
branch (`git grep` finds no match). The brief for this review also lists
only four rulings with words, and this is not one of them. The only other
occurrence is the fold patch itself (`e50-e52-fold.patch` L36). The status
entry also lists the go-ahead as owner ruling "(5)", beside rulings that
carry quoted words.

**Fix:** cite the source of the quote (the coordinator's owner-facts
message, by id or date). If no source exists, drop the quote marks:
"(5) The owner's go-ahead for fish and zsh in CI (2026-10-02 18:19 UTC,
errata "E52 owner rulings recorded after nits batches A+B" item 2) backs the
"every shell" texts; no spec text."

### M-3. Two §5c remedies still quote `--seed-language <n>=<lang>`, where the build prints `--seed-language <n>=LANGUAGE`.

L5748: "letters <K> and <L>: add `--seed-language <n>=<lang>`", r43
M-11". L5757-5759: "these words are valid in <lists>, which give different
seeds: add `--seed-language <n>=<lang>`".

The build fills only the number. `mr-codec/src/error.rs` L115 prints
"… which give different seeds: add `--seed-language {n}=LANGUAGE`" and L128
prints "… one seed, but letters {letters}: add `--seed-language
{n}=LANGUAGE`", with the texts prefixed "seed {n}: ".

WORKLIST-E51b W32 lists exactly these two (as old L5477/L5488) to become
capitals. The fold's disposition skips only §1a's two remedies, on the
ground that they are filled; these §5c ones were dropped silently. Under the
spec's own rule (L9433-9435), `<lang>` here says "a value `mr` fills", which
is false.

**Fix:** "add `--seed-language <n>=LANGUAGE`" in both quotes, `<n>` being
the seed's number, which `mr` fills; or `N=LANGUAGE` if the spec prefers
the rule's example form. Add "(capitals, E51 r2-N-3)", and note it in the
FOLD table under W32.

### M-4. §5c L6491 keeps `--child <n>=A/24/i` in a sentence the fold rewrote; the build prints `--child N=A/24/i`.

L6489-6491: 'on the `--no-fingerprints` card it prints for the entry "seed A
not given: if you hold this child's own plate, rerun with `--child
<n>=A/24/i`"'.

`mr-cli/src/export.rs` L1914 prints "rerun with `--child
N={l}/{}/{index}`". The capitals rule names this exact fragment as capitals
(L9431, "`--child N=A/24/0`").

**Fix:** "rerun with `--child N=A/24/i`" (i the child's index, which `mr`
fills).

### M-5. §5c (b)'s new clause reads as refusing every extra seed, including one of a letter no seat uses.

L6697-6701: "a given seed that matches no seat's fingerprint is an **extra
seed**, which must still agree with what fills a seat of its letter (a), or
is refused in `verify`, `member` and `address`".

Under the owner's ruling, a seed of a letter no seat uses is "never refused"
(L6955). The words "or is refused" attach to every extra seed. Read
literally, the clause refuses one with no seat of its letter, because it
agrees with nothing. That contradicts the ruling text 260 lines later.

**Fix:** "… is an **extra seed**; one of a seat's letter must still agree
with what fills that seat ((a)), or `verify`, `member` and `address` refuse
it, while one of a letter no seat uses is only named (below, "A given seed
must fill a seat or agree with what fills it")."

### M-6. §5c's "the spec states no such refusal" now sits beside §7 stating plan D7 and a refusal built on it.

L8001-8003 (untouched): "as the build runs it: the build refuses mainnet
minting while Pr is unregistered, plan D7, §9 Q35; the spec states no such
refusal".

The fold's §7 `--network` text (L9250-9252) now says "the build's plan D7,
under which `create` and `upgrade` mint no mainnet card". It then specifies
`NetworkNotGiven` *because* "this release issues no mainnet card". The spec
therefore relies on D7 as a premise of a specified refusal but still
disowns D7 in §5c. FOLD open question 4 notes this but leaves the text
contradictory.

**Fix:** either state D7's `MainnetUntilPr` minting refusal in §7 `create`
and `upgrade` and drop "the spec states no such refusal", or reword L8003 to
"the spec states that refusal only as the premise of §7's
`NetworkNotGiven`; its minting text is the build's (§9 Q35)".

### M-7. Build impact (7) says the fold rewords no printed text, but the fold specifies new printed texts that are not in the build.

L3180-3183: "(7) the toolkit manual `45-mr.md` already follows these texts
…; the fold rewords no printed text, so it needs no manual change."

Two items in the same entry contradict this:
- Build impact (3): the keyed-card stub message "<p> (the `WalletPolicyId`)
  or <t> (the template id)" is a new printed text, specified in §2 L3561-3563.
- I-1 above: `address`'s per-row command is also a new printed text.

The manual follows the build, so it cannot already follow texts the build
does not print. CLAUDE.md's manual-lockstep rule applies when those build
changes land.

**Fix:** "(7) the manual `45-mr.md` follows the build's texts at `65f45c0`;
the build changes (2), (3) and the `address` command (I-1 above) need it in
lockstep when they land."

---

## Nit

### N-1. "E51 item 10's choice (c)" is items 9, 10, 11's.

L3085: "among them E51 item 10's choice (c), `--network` on every printed
command". The errata (L5388-5399) lists that choice under "items 9, 10, 11
review r1 fold", and the §7 body cites "E51 items 9, 10 and their review r1
… choice (c)" (L9277-9278).

**Fix:** "E51 items 9 to 11's choice (c)".

### N-2. A placeholder that no text prints.

L6001-6002: 'the "unrecoverable until" line (§6) names `mr verify MR1_CARD
--network <net> --seeds … --keys RECORDS_OR_PLATES…`'. The line as printed
(§6 L8885-8887; `guard.rs` L2121) is `--set-id <id> --seeds SEEDS_YOU_HOLD
--keys RECORDS_OR_PLATES_FOR_EVERY_SEAT`.

**Fix:** quote it, or write "names `mr verify MR1_CARD --network <net>
--set-id <id> --seeds SEEDS_YOU_HOLD --keys
RECORDS_OR_PLATES_FOR_EVERY_SEAT`".

### N-3. Prose: "takes the seeds seed 1 first".

L6574: "`--seeds` takes the seeds seed 1 first, separated by commas".

**Fix:** "`--seeds` takes the seeds in order, seed 1 first, separated by
commas".

### N-4. "One line of single-quoted words" overstates the quoting.

L4978-4979: "on one line of single-quoted words that pastes in bash, zsh,
dash and fish". `member.rs` L536-546 quotes only the `--seat '…'`
directives. The md1 and mk1 strings are bare bech32 words, which are safe
unquoted.

**Fix:** "on one line, its `--seat` directives single-quoted, that pastes in
bash, zsh, dash and fish".

### N-5. "When a device record fills the seat" applies only to `verify`.

L7050-7054: refused "in `verify`, `member` and `address` (… "record <k>" and
"a wrong record" when a device record fills the seat …)". In `member` and
`address`, a record never fills a seat: it only confirms one
(`plates::keys_for`, `plates.rs` L1359-1380; §7's role-table line L4813-4815,
"take a record only to confirm a seed"). A disagreeing record there leaves
the seat unconfirmed.

**Fix:** "… when a device record fills the seat (`verify`; in `member` and
`address` a record only confirms, and one that disagrees leaves the seat
unconfirmed)". Make the same scoping in (a)'s "The same holds for a seat a
device record fills" (L6693-6694).

### N-6. §2's "another card's" texts give the tail for `member` and `address` only.

L3569-3574 gives `verify`'s tail and "`member` and `address`" "; if it is
this card's, pass `--accept-stub-mismatch` to `mr <verb>` to use them". In
the build:
- `create` and `member --for-spend` print the same tail.
- `upgrade`'s tail ends "…, or confirm the keys with `--funded-address
  ADDRESS --index I`" (`plates.rs` L503-517).
- Every refusal puts "a plate of another card, or minted wrong: " before
  the per-plate text (`error.rs` L2879-2881).

**Fix:** "every refusing verb ends "; if it is this card's, <its
`--accept-stub-mismatch` advice>"". Optionally quote the shared prefix.

### N-7. The R2-20 ruling's parenthetical is attached to the r26 M1 exceptions.

L6868-6872: "… except a seed whose fingerprint equals another seat's and any
seat that (e) filled (r26 M1) (**owner ruling, Brian, 2026-10-02 18:21
UTC**, "I accept your R2-20 recommendation", …)". Placed there, the ruling
appears to cover the exceptions, which are r26 M1's. The ruling is about
keeping the candidate.

**Fix:** move the parenthetical after "as a labelled candidate with a loud
warning" (L6866).

---

## Not raised (checked, sound)

- Two items are *default* in the body and owner rulings only where words and
  times exist:
  - R2-20's own-fingerprint rendering is labelled *default* (L6881), which
    is conservative.
  - The E50 bullet's header ruling and its *default* "Known limits" and
    R2-7 notes are distinguished.
- The 32 MiB fact correction (status L3109-3110) is right against Core
  v28.0. `-testnet4` exists from v28.0, as the testnet4 note says.
- `upgrade`'s sweep `mr current` (§6 L8783-8784) matches `uprun.rs` L573
  exactly: `--lead` and `--min-lead` are both the run's `--min-lead`, with
  `--slot 0` and no `--accept-tip`.
- The R2-50 tie text "past (spends in the next block)" is consistent with
  nLockTime semantics: a height lock H is final in block H+1.
- The bare "seat N" texts left in the r34 M-1 vector (L6365) are the
  recorded residual (NOTES), not a misfold.
