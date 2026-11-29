# FOLD: build errata E50 to E52 into `SPEC_refugium_mr1.md`

Date 2026-10-04. Spec base: master `3c2331b`. Errata: build branch
`claude/project-thread-o0042a` at `65f45c0`, `SPEC_ERRATA_mr_v0_1.md`
sections E50, E51, E52 (copy at
`/mnt/project-files/spec-thread/e50-e53/SPEC_ERRATA_at_65f45c0.md`,
L3781-8247). Worklists: `WORKLIST-E50.md`, `WORKLIST-E51a.md`,
`WORKLIST-E51b.md`, `WORKLIST-E52a.md`, `WORKLIST-E52b.md` in the same
folder; `NOTES-from-fix-thread.md`; the coordinator's owner-ruling
facts and two PR 24 build-review readings (2026-10-04). Status entry:
"Build errata E50 to E52 fold, reviewed at r89 and on" (status block,
after the journeys round 3 entry). Reviews: r89a
(`REVIEW-mr1-r89a.md`, status and §1 to §6: 0C/1I/7M/7N) and r89b
(`REVIEW-mr1-r89b.md`, §7 to §10: 0C/2I/10M/7N), all folded (below,
"Review r89 dispositions"); r90 (`REVIEW-mr1-r90.md`, 0C/0I/6M/6N),
all folded (below, "Review r90 dispositions"); r91 next.

Fold rules applied: final text once (later amendments folded in, never
an intermediate text); every change marked with its erratum; owner
rulings only where quoted words and a time exist; every other owner
choice as *default*, "kept by the owner (reported as choices for the
owner, not objected to)" in the status entry only.

Locations are by section and the anchor text; line numbers move.

## Dispositions

### WORKLIST-E50

| Entry | Disposition |
|---|---|
| Reading 1, §5c (a) | Folded: §5c precedence (a), "every given seed of the seat's letter whose fingerprint is no seat's"; record case. |
| Reading 1, "Two seeds with the same letter" | Folded (the plate fills it; a seed must still agree). |
| Reading 1, "Nothing on the card checks a seed" | Folded: refusal in `verify`/`member`/`address`, texts with "record <k>"; warning texts. |
| Reading 1, §7 `verify` (two sites) | Folded. |
| Reading 2, extra seed definition, (b), end of "Two seeds" bullet | Folded. |
| Reading 2, new §5c bullet "A given seed must fill a seat or agree with what fills it" | Folded as **owner ruling** (Brian 2026-10-01 10:28, option A), with E52 R2-48's `export` limit and E52 R2-7's passphrase tails folded in; "Cold seed" cross-reference made "below". |
| Reading 2, §7 `verify`, §7 `member` sentences | Folded; `address` covered by "`address` seats as `member` does" in §7 `member`. |
| Reading 2 last paragraph, §6 "Unengraved sets" narrowing | Folded in §6 (with E51 item 9's command form). |
| Reading 3, §5c (e) | Folded. Optional (a0) sentence folded (after the R2-6 tail in §5c). |
| Reading 3, §7 `verify` | Folded; **the (e) quote corrected to the build's `FingerprintOverLetter` text** (no earlier erratum recorded the old wording). |
| Reading 4, §7 `verify` lines | Folded with E52 R2-16. |
| Reading 5, §5c (d) ordering | Folded (with M1 r3 N-2, R2-48). |
| Reading 6, §5c "Checking the letters at `create`" | Folded. |
| Reading 7, §7 `create` letter-reuse | Folded. |
| Review r1 M3 | Folded (§5c "Nothing on the card checks a seed"). |
| No-change items (option B, r1 M4, M5, N1, N3, r2 items, tests) | Skipped: no spec text (option B and the "What went wrong" holding now recorded in the status entry). |
| Draft status entry | Used as input for the combined entry. |

### WORKLIST-E51a

| # | Disposition |
|---|---|
| 0 header | Skipped (provenance; cited in status entry). |
| 1 item 3 | Folded: §5c r26 M1 vector; §7 `export` (undecided group sentence; new paragraph "A run that emits no member of a card is refused", with E52 R2-18, R2-19, M2 r1 N-2 folded); Recovery "on every run that scans"; heir-file sentence reconciled ("a card with no member to emit" now means no valid member). |
| 2 item 4 | Folded as **owner ruling** ("Use -stdin", 2026-10-01 14:28), printf form *default* under it; calls note (r3-M-1, r4-M-1, R2-33); fact correction in "Batches by script count" (≈45 MB, split by bytes). The "never printed a network flag" sentence not folded (superseded by R2-1). L10830 "far under" kept (true for the default scan). |
| 3 item 5 | Folded (§7 `export` kind-2 entry). |
| 4 item 2 | Folded (§5c, §7 `create` kits sentence, new *Kit plates* bullet). |
| 5 item 6 | Folded (§5c `--compromised` texts, §7 `create`); withdrawn erratum not folded. |
| 6 item 13 | Folded (§4 role table; §5c same-seed guardrail). |
| 7 item 14 | Folded (§4 records line with R2-2; §7 `create` after the path sentence). |
| 8 item 7 | Folded (§7 `current`). |
| 9 item 8 | Folded (§7 tip check; `export` warning). |
| 10 item 17 | Folded (§6 lock-up window). |
| 11 r2 Nits | Folded via 6, 7. |
| 12 item 9 | Folded: §7 "Input and output" variadic rule; §6, §5c, §7 `create` printed commands. |
| 13 item 10 | Folded: §7 `--network` (default, `NetworkNotGiven`, plate set-aside texts, "every command names `--network`"); §6 sweep and §7 `address` "off mainnet" replaced; journeys r3 (e) left as a dated record, superseded in the new status entry. Coin-type warning from E51b W8. |
| 14 item 11 | Folded (§5c `--seeds`, with R2-9). |
| 15 r1 | Folded via 8-10. |
| 16 wallet placeholder | Folded (§7 `export` Core rescan, with E51b W12 and R2-1). |

### WORKLIST-E51b

| W | Disposition |
|---|---|
| W1, W17 | Folded (§3 string layer; §7 `repair` synopsis). |
| W2, W14 | Folded (§7 `member`, path list, with R2-23, R2-36, R2-49). |
| W3, W19 | Folded (§7 `member`; §6 readings). |
| W4 | Skipped (erratum withdrawn). |
| W5, W15, W16, W18, W29, W30 | Folded (§7 `upgrade`, as prose, not a list). The pre-existing fragment "beside the rule's. issues the card" repaired to "`upgrade` issues the card". |
| W6, W20 | Folded (§7 `upgrade` collision advice). |
| W7 | Folded through E51 item 9's sentence. |
| W8 | Folded (§7 `--network` paragraph). |
| W9 | Folded: items 1-5, 7-9; item 6 folded at §7 `create` *Siblings* (order of a move); §4's prose L4764 left (not a printed command). |
| W10 | Folded with item 11. |
| W11, W21, W24, W27, W34, W36, W37, W38, W40, W56, W57, W63, W68, W70 | Skipped: no spec change. |
| W12 | Folded (rescan calls). |
| W13, W31 | Folded (§7 `member`, heir line). E53 R3-3 not folded here. |
| W22, W32, W66 | Folded: capitals rule in §7 "Input and output"; quoted forms changed (at r89, r89a M-3: §5c's two `--seed-language <n>=<lang>` quotes made `<n>=LANGUAGE`, as the build prints them; r89a M-4: §5c's `--child <n>=A/24/i` made `N=A/24/i`). §1a's two `--seed-language <n>=<language>` remedies **skipped**: the build fills them with the seed's number and language (`error.rs` L281, `seeds.rs` L1397), so they are not placeholders. `--accept-12-word <n>` at §5c/§3 skipped: spec prose, not a printed remedy (rule covers it). §2/§4 `--funded-address <addr>` skipped: prose. |
| W23 | Folded with E51 item 4. |
| W25 | Owner go-ahead cited in status entry; no spec text. |
| W26 | Folded with E51 item 10 (once). |
| W28 | Folded (§6 sweep, `MK1_PLATES`). |
| W33 | Folded (§7 `export` stem). |
| W35 | Folded in §7 `verify` (with R2-55). |
| W39 | Already in spec; no change. |
| W41 | Folded (closed usage-error list, with R2-54's limit). |
| W42 | **Deferred**: optional, no exact build text checked; not folded. |
| W43 | Folded (§1a kit note); build checked: LANGUAGE is filled with the seed's language, PLATE and N stay capitals, ", N being its position in `--seeds`". |
| W44, W45 | Folded (§7 `member --as descriptor`). |
| W46, W61, W69 | Folded (§7 `export` `--heir-file`). |
| W47, W64 | Folded (Recovery, new `--epochs` bullet). |
| W48 | Folded (§3). |
| W49 | Folded (§3 chunked form). |
| W50, W62 | Folded (§3 chunked form). |
| W51, W67 | Folded (§7 "Input and output", `units` synopsis with R2-29). |
| W52 | Folded (§7 `create` kit consents), with the §7a distinction stated inline; §7a unchanged. |
| W53, W54, W55 | Folded (§7 `create`). |
| W58 | Folded: Jade line (condition checked in `create.rs` L2446: omitted after a "Jade cannot register/sign" warning), §9 capacity refusal, §5c passphrase price. |
| W59 | Folded (§7 `current`). |
| W60 | Folded via W22 (`SAME_ARGUMENTS`). |
| W65 | r1-N-1 folded via W55; r1-N-2 skipped. |

### WORKLIST-E52a

| # | Disposition |
|---|---|
| 1 intro | Skipped (provenance). |
| 2a, 2b, 2c, 2d, 2e, 2f | Folded (§7 `export`); 2b as **owner ruling** ("-testnet plus note", 2026-10-02 05:35 UTC). R2-1's "no other verb prints a `bitcoin-cli` command" not folded (superseded by R2-S5). |
| 2g, 2h | Skipped (no spec change). |
| 2i | Folded once with E51 item 10 / W9 / W26. |
| 3a | Folded (§4, with E51 item 14). |
| 3b | Folded (§7 preamble). |
| 3c | Folded (§2 records, with R2-3's amendment). |
| 3d | Skipped. |
| 4a, 4b | Folded (§2 records; §7 `create`). |
| 4c | Folded (§7 `create`). |
| 4d | Folded (§7 `upgrade` *Keys*). |
| 5a | Folded (§3 error correction). |
| 5b | Folded (§7 `--keys-file`). |
| 5c, 6, 8 | Skipped / folded via 2e. |
| 7a, 7b | Folded (§7 spending cost). |
| 9a | Folded (§5c (a0) "keyed seat still needs its fingerprint", with R2-55 `@` form; §7 `verify`). |
| 9b | Folded (§5c seat map). |
| 10a | Folded in §5c's new bullet (interim note, marked to go with the prompt), and §7 `verify`'s passphrase remark. |
| 10b | Folded (§6 "Unengraved sets"). |
| 11 | Folded (optional refusal text, §7 preamble). |
| 12 | Folded (§5c `--seeds`). |
| 13 | Folded (§7 `verify` `--against`, final r3 state; r2's "cannot be resolved" not folded). |
| 14 | Folded (§7 `verify`). |
| 15 | Folded (§7 `verify` lines). |
| 16 | Folded (§2 stub mismatch; §7 `verify`). |
| 17, 18, 19 | Owner-choice index / dispositions; status entry. |

### WORKLIST-E52b

| # | Disposition |
|---|---|
| 1 R2-10 | Folded (§7 `create` rows file, with the `#`/blank-line clause). |
| 2 R2-11 | Folded (§6 *Paths*). |
| 3 R2-12 | Folded for `create` only (§5b), matching the build; `upgrade` gap noted. |
| 4 R2-13 | Folded (§5c hot/cold guardrail, both forms, with E51's `--retire-child` tail; checked in `error.rs` L638-720, `hotrun.rs`). |
| 5 R2-18/19 | Folded in E51 item 3's paragraph. |
| 6 R2-20 | Folded as **owner ruling** ("I accept your R2-20 recommendation", 2026-10-02 18:21 UTC) at §5c; general rule at §7 `member`. |
| 7 R2-21 | Folded (§7 `export`; §5c vector). |
| 8 R2-22 | Folded (§7a step (4); fact correction). |
| 9, 10, 20, 24, 26, 27, 29, 30, 32, 35, 42, 43, 46, 47, 48, 50, 54 | Skipped: no spec change (R2-48 limit carried in E50's bullet). |
| 11 M1 r3 | Folded via E52a 13. |
| 12 R2-25 | Folded (§7 `upgrade`). |
| 13 R2-26 | Folded (§7 `upgrade`). |
| 14 R2-27 | Folded (§7 tip check) **without** the unverified "signet blocks are on time". |
| 15 R2-28 | Folded. |
| 16 R2-29 | Folded with W51 into one `units` synopsis. |
| 17 R2-S1 | Folded (§7 `decode`; §7a). |
| 18 R2-S2 | Folded (§4), with the recorded erratum (M3 r1 N-3) for §4's bare `md … --seat` quote. |
| 19 R2-S3 | Folded (§7 `current`), and §7a's "prints no lead achieved" reworded to the cap line. |
| 21, 22, 36, 37, 55, 56, 57 | Dispositions / owner-choice indexes; status entry. |
| 23 R2-30 | Folded (§6 deadlines, `upgrade`; §7 `member`). |
| 25 R2-32 | Folded (§6 *e_hi, scan time*). |
| 28 R2-35 | Folded (§7 `--exhaustive`). |
| 31 R2-38 | Folded (§7 spending cost). |
| 33 R2-40 | Folded (§7 `verify`, erratum). |
| 34 R2-41 | Folded (§7 `member`). |
| 38 R2-43 | Folded (§3). |
| 39 R2-44 | Folded (§7 `create` bundle list). |
| 40 R2-45 | Folded (§7 tip check). |
| 41 R2-47 | Folded (§7 `create` *Hot child*). |
| 44 R2-50 | Folded (§6 `upgrade` prints; "sweep message and that (0, 0) line only"). |
| 45 R2-51 | Folded (§7 preamble). |
| 49 R2-55 | Folded at every "seat N, letter L" quote (§5c ×5, §7 `verify` ×2, §7 `--network` new text); bare "seat N" texts left (recorded residual). |
| 51 R2-S5 | Folded (§7a). E53 R3-3 not folded. |
| 52 R2-S7 | Folded (§3). |
| 53 R2-S8 | Folded (§7 `decode`). |

### Coordinator additions

| Item | Disposition |
|---|---|
| Keyed-card stub-mismatch message names "<p> (the `WalletPolicyId`) or <t> (the template id)" | Folded (§2 "mk1 binding"; §9 Q40), *default* (build note of 2026-10-04). Not in the build at `65f45c0` (one expected stub in `plates.rs`): a build change, the check and the message being built after `65f45c0` (status Build impact (3); r89b M-10). |
| §7 `address` per-row `mr current`: `--accept-tip`, `--min-lead` carried; canonical strings | Folded (*default*, PR 24 build review). **Not at `65f45c0`** (r89a I-1: `handout.rs` still prints `mr current --slot <it>`): a build change, being built now as *default*, still open with the journeys round 3 fold's Build impact (5) (status Build impact (8), §7 `address`). `upgrade`'s sweep `mr current` carries `--lead`/`--min-lead` (the run's) and `--slot 0`, stated in §6; it carries no `--accept-tip`. |

## Counts

- Folded (entries proposing text, counting merged entries once): about
  150 worklist entries folded or folded through another entry.
- Skipped as no spec change / provenance / withdrawn: about 55.
- Skipped as inaccurate for the build: W32's §1a `--seed-language`
  remedies (filled values), and the prose quotes of `--accept-12-word
  <n>` and `--funded-address <addr>`.
- Deferred: W42 (horizon refusal's `export` range sentence), W9 item
  6's optional §4 prose.

## Review r89 dispositions

Reviews: `REVIEW-mr1-r89a.md` (0C/1I/7M/7N), `REVIEW-mr1-r89b.md`
(0C/2I/10M/7N). "Fixed" uses the report's proposed fix; "changed fix"
departs from it as said.

| Finding | Disposition |
|---|---|
| r89a I-1 | Changed fix: Build impact (1) no longer claims the `address` command; new (8): the per-row `mr current` command is a build change still open at `65f45c0`, being built now as *default*, with the journeys r3 fold's (5); §7 `address` says so. |
| r89a M-1 | Changed fix (author decision): "What option A gives up" is labelled *default* text, the build's review r2 m2 analysis written after the 10:28 ruling and not part of it; new §9 Q41 "re-show the residual to the owner". Reworded at r90 M-5 ("recorded after"). |
| r89a M-2 | Changed fix: quote kept, now sourced ("Brian, 2026-10-02 18:19 UTC, in the "Journey fix list" thread"; verified by the coordinator). |
| r89a M-3 | Fixed: both §5c quotes `--seed-language <n>=LANGUAGE`, tagged capitals; W32 row updated. |
| r89a M-4 | Fixed: `--child N=A/24/i` (i filled by `mr`). |
| r89a M-5 | Fixed (§5c (b): one of a seat's letter must agree or is refused; one of a letter no seat uses is named or warned of, never refused). |
| r89a M-6 | Fixed with r89b I-1: §7 `--network` states `MainnetUntilPr`; §5c's "the spec states no such refusal" replaced; the older status entry's (p) marked superseded. |
| r89a M-7 | Fixed: Build impact (7) says the manual follows the build at `65f45c0` and changes in lockstep with build changes (2), (3), (8) and (10). |
| r89a N-1 | Fixed ("E51 items 9 to 11's choice (c)"). |
| r89a N-2 | Fixed (the full printed line). |
| r89a N-3 | Fixed. |
| r89a N-4 | Fixed. |
| r89a N-5 | Fixed at both sites ((a) and the disagreement sentence). |
| r89a N-6 | Fixed: the shared prefix quoted; every refusing verb's tail, `upgrade`'s `--funded-address` addition. |
| r89a N-7 | Fixed (parenthetical moved after "a loud warning"). |
| r89b I-1 | Fixed (author decision): §7 `--network` states, as *default* (plan D7, `MainnetUntilPr`, the build's text, exit 1, before anything else), that `create` and `upgrade` refuse to mint a mainnet card while Pr is unregistered, as §9 Q35 requires; every "the spec states no such refusal" struck or marked superseded; the vector sentences in §7 now cite the rule. |
| r89b I-2 | Fixed: §7 `member` uses `verify`'s wording, with the run refusal scoped off `--for-spend` (build: `NoSeedChecked` only in `verify`, `member`, `address`). |
| r89b M-1 | Fixed: card strings, MR1_CARD (checklists, receiving-epoch lines, `--try-seatings` stems) and SAME_ARGUMENTS (`--next` stems) listed apart; `create`'s receiving-epoch line added (build `policy.rs` prints MR1_CARD). |
| r89b M-2 | Changed fix (author decision): the refusal scoped "wherever the tip check runs (not `member --for-spend`)"; `--for-spend` not refusing follows from "recovery is never blocked"; whether it should warn and date nothing is left open, a build follow-up (status Build impact (9)). Scope restated at r90 M-1. |
| r89b M-3 | Fixed. |
| r89b M-4 | Fixed: §7a says the printed step (3) leads in prose with `walletcreatefundedpsbt` and prints `sendall` per path as the only command; which leads is §9 Q42 (open question 10 kept). |
| r89b M-5 | Changed fix (author decision): no recipe change; §7a notes the missing fee rate and Core's error; §9 Q42 asks for a fee rate (`"fee_rate":FEE_RATE` as an example), to be confirmed on the M15 signet rehearsal; a build follow-up (Build impact (9)). |
| r89b M-6 | Fixed (`<the card's strings> --network <net> --epoch <e> …`, filled by `mr`). |
| r89b M-7 | Fixed: testnet's and signet's anchors are their genesis blocks; release refresh is mainnet's; signet's anchor-age advice reads as a rough-date warning only; §7a "signet's anchor, its genesis block". No build change proposed. |
| r89b M-8 | Changed fix (author decision): the heir file refuses any existing non-regular file (FIFO, device, socket), whoever owns it, *default*, with a *default* text; a build change (Build impact (10)); `/dev/null` and `/dev/stdout` refused too. **Revised at r90 M-3** (below). |
| r89b M-9 | Fixed (no `--keys` at all vs a seat with no key; the list omits the hot seat). |
| r89b M-10 | Fixed: Q40's message tagged *default* (build note) and a build change after `65f45c0`; same in the status entry and §2. |
| r89b N-1 | Fixed. |
| r89b N-2 | Fixed. |
| r89b N-3 | Fixed. |
| r89b N-4 | Fixed as a residual note at the set-aside quote, pointing to Build impact (2). |
| r89b N-5 | Fixed ("not hex", also for an empty value, `verify.rs` `parse_id`). |
| r89b N-6 | Fixed ("header and pad bytes"). |
| r89b N-7 | Fixed (exception added in `verify`, and in `member`). |
| r89b out-of-scope note | Same as r89a M-1. |

## Review r90 dispositions

Review: `REVIEW-mr1-r90.md` (0C/0I/6M/6N), a re-check of the r89 fold.
Every finding folded with its proposed fix, except where an author
decision is noted. Build checked at `65f45c0`.

| Finding | Disposition |
|---|---|
| r90 M-1 | Fixed: §7's refusal of a tip no chain can have names the verbs that refuse on the tip check (`create`, `upgrade`, `current`, `address`, `member` without `--for-spend`); `export` warns, `member --for-spend` runs no check. |
| r90 M-2 | Fixed: "(other than the hot entry's parent letter)" added in §5c (b), §7 `verify` and §7 `member`. |
| r90 M-3 | Author decision: reverted to r89b M-8's original fix, *default*. Refused: another user's FIFO, with the regular-file text ("… a file of another user …"; no new message needed), and every socket (the build's text, as before). The user's own FIFO and any device stay written through, never chmod'ed or truncated (e.g. `--heir-file >(gpg -e -r HEIR > heir.gpg)`, a printer), with the pre-r89 "a FIFO with no reader waits" sentence restored. `/dev/stdout` behaves as its target. The four-way "not a regular file, a FIFO, a device or a socket" list and the author-written "is a FIFO, a device or a socket, not a file" message are gone. The folder and link-to-nothing cases now quote the build's own texts (`export.rs`), which the shared "no folder that exists" quote had misattributed. Build impact (10): "refuse another user's FIFO or socket" (every socket already refused, so the change is another user's FIFO). |
| r90 M-4 | Fixed, author decision: §7 `--network` says `upgrade`'s and `address`'s lines name the canonical strings and `member`'s commands should too; the build at `65f45c0` echoes the arguments as typed (`member.rs` `a.card.join(" ")`), a build change, new Build impact (11), added to (7)'s lockstep list. |
| r90 M-5 | Fixed, author decision: Q41 says only that the residual was recorded in the errata after the ruling, and that what the card showed is not recorded; §5c and the status say "recorded after the 10:28 ruling". |
| r90 M-6 | Fixed: §7a step (4) "every value shown filled in by `mr`, the `…` being the run's consent flags and, as in (1), `--keys MK1_PLATES` or `--seeds SEEDS`" (`member.rs` `RecipeCall`). |
| r90 N-1 | Fixed, author decision: the status header reads "… all folded; r90 (`REVIEW-mr1-r90.md`): 0 / 0 / 6 / 6, all folded; r91 below". |
| r90 N-2 | Fixed: the headline carries "(`export`'s `--next` stems: whenever the run did, below)". |
| r90 N-3 | Fixed, author decision, checked against the build: `main.rs` L43 `default_value = "main"`, and `create.rs` `run_numbered` calls `check_mint_allowed` first, so `create`/`upgrade` with no `--network` get `MainnetUntilPr`. §7 `--network` states this, and its opening "(mainnet by default once Pr is registered)" now reads "mainnet by default, and while Pr is unregistered a run that relies on the default is refused". |
| r90 N-4 | Fixed, author decision: `MainnetUntilPr` is *default*, "the build's way of enforcing §9 Q35's rule that no mainnet card may be engraved", not "required" by it (§7 and the status). |
| r90 N-5 | Fixed: all three bullets ("therefore … exactly when the run did"; "So `member --for-spend` does not refuse … either; whether it should warn and date nothing from it"; the R2-20 exceptions moved to right after "tries each seed of that letter there"). |
| r90 N-6 | Fixed: §7a and §9 Q42 say the `walletcreatefundedpsbt` route in prose fails the same way with no `fee_rate`/`conf_target`. |

## Open questions for the owner

1. E50 option A's residual (13 in 16 for a wholly wrong seed of a
   3-letter card; about 0.4% for a mis-engraved 12-word first word)
   was written into the errata after the 10:28 ruling; re-show it to
   the owner (now spec §9 Q41; the spec labels it *default* text, not
   part of the ruling).
2. E50 reading 6: `create`/`upgrade` refuse an unnamed seed of a letter
   no seat takes, while the read verbs only warn (option A). Keep the
   asymmetry?
3. The `printf` pipe form departs from the heredoc shown on the
   "Use -stdin" card (fish has no heredoc). Confirm.
4. (Resolved at r89, author decision.) §7 `--network` now states
   D7's mainnet minting refusal (`MainnetUntilPr`) as *default*, the
   premise of `NetworkNotGiven`; §5c's "the spec states no such
   refusal" is gone. The owner may still confirm it.
5. Should `upgrade --preset classic` warn of repeated rows as `create`
   does (R2-12)? A build change if so.
6. Should `upgrade`'s sweep `mr current` line carry `--accept-tip` when
   the run was given it, as `address`'s does now?
7. R2-S3: rename the build's "lead achieved N days" so it never shares
   words with the cap line (a build change), or keep §7a's rewording?
8. R2-20: printed descriptors now show a seed's real fingerprint where
   the card declares `00000000` (outside the 2026-10-01 01:17 ruling's
   scope, but visible).
9. R2-32: two estimators of one scan time (the corpus formula and
   `export`'s printed estimate); unify?
10. R2-S5: the printed step (3) leads in prose with
    `walletcreatefundedpsbt` but prints only `sendall` as commands;
    which leads? (spec §9 Q42.)
11. The remaining "choices for the owner" (E51 items 3-17, fix-list
    1-11, heir-file choices, E52 R2-2 M-2, R2-6, R2-7, R2-8, R2-14,
    R2-15, R2-17, batch M3 1-4, nits A 1-5, nits B 1-5) are folded as
    *default*; a decision card could turn any into a ruling.
12. (r89b M-5, r90 N-6) The printed `sendall`, and the
    `walletcreatefundedpsbt` route in prose, name no fee rate, so Core
    refuses them on a node with no fee estimates ("Fee estimation failed. …").
    Should the printed options name one (e.g. `"fee_rate":FEE_RATE`,
    sat/vB)? To be confirmed on the M15 signet rehearsal; a build
    change if so (spec §9 Q42).
13. (r89b M-2) `member --for-spend` runs no tip check: should it warn
    of a tip no chain can have and date nothing from it, as `export`
    does? A build follow-up.
14. (r89b M-8, revised at r90 M-3) The heir file refuses another
    user's FIFO (and, as before, every socket), *default*; the user's
    own FIFO and devices stay written through. Confirm; a build change
    (another user's FIFO).
15. (r90 M-4) `member`'s printed commands should name the card's
    canonical strings, as `address`'s do; a build change.

## Unsure

- E51b W9's `<net>` is written `<net>` in spec quotes (a value `mr`
  fills), not NETWORK; the capitals rule says so explicitly.
- `--network` refusal scope: "not `units`, nor `create`'s `--sibling`
  cards" from W26; `upgrade` reads an md1 and is governed by
  `MainnetUntilPr`, now stated (r89).
- The R2-6 tail's last clause says "give seat @<i>'s mk1 plate" (R2-55
  review r1 M-4's `@` form), where WORKLIST-E52a quoted "seat <i>'s".

## r91 dispositions (0 / 0 / 1 / 3)

- M-1: §7a step (4) now prints `--for-spend [the run's --compromised and consent flags] --as policy --height <h> --time <t> [--keys MK1_PLATES] [--seeds SEEDS]`, the build's member.rs order; status entry updated.
- N-1: status header carries r91's counts.
- N-2: "with no refusal" reworded: once Pr is registered, a read with no `--network` is a mainnet read, neither refused nor read as "not given".
- N-3: kept. A FIFO is a file in POSIX terms, and one refusal text for both keeps the build's message set small; the reviewer marked it optional.

## r92 dispositions (0 / 0 / 0 / 1)

- N-1: the status header's dangling "r92 below" now gives r92's counts. All r91 fixes verified.
