# REVIEW mr1 r90: re-check of the r89 fix round (E50 to E52 fold)

**Counts: 0 Critical / 0 Important / 6 Minor / 6 Nit**

Reviewer: independent adversarial reviewer (r90). Date 2026-10-04.

**Subject.** The uncommitted `design/SPEC_refugium_mr1.md`, diffed against the pre-fix-round text
(`scratchpad/r89/pre-r89.md`, 652 diff lines). Line numbers are the working tree's.

**Checked against:**
- `REVIEW-mr1-r89a.md` and `REVIEW-mr1-r89b.md`;
- `FOLD-e50-e52.md`, its "Review r89 dispositions" and "Open questions";
- errata E50 to E52 (`/mnt/project-files/spec-thread/e50-e53/SPEC_ERRATA_at_65f45c0.md`);
- the build at `origin/claude/project-thread-o0042a` = `65f45c0`, extracted with `git archive` and grepped. The files used: `network.rs`, `error.rs`, `create.rs`, `upgrade.rs`, `seating.rs`, `plates.rs`, `guard.rs`, `create/policy.rs`, `member.rs`, `common.rs`, `verify.rs`, `tip.rs`, `handout.rs` and `export.rs`.

## Summary verdict

All 34 r89 findings are addressed, and the three Importants are correctly fixed:

- **r89a I-1.** Build impact (1) no longer claims the `address` command. The new (8) is accurate: `handout.rs` at `65f45c0` still prints `mr current --slot <it>`. §7 `address` (L11452-11456) states that this is a build change.
- **r89b I-1.** `MainnetUntilPr` is now normative in §7 `--network` (L9309-9316). Its quoted text matches `error.rs` L16-20 word for word.
  - "Before anything else" matches the build: `create.rs` L1315-1316 is the first statement of `run_numbered`, and `upgrade::run` reaches it directly.
  - Exit code 1 is correct.
  - Every "the spec states no such refusal" is gone or marked superseded (L2760-2763, L8057-8059, L9286-9288, L10937-10939).
  - It is consistent with Q35 (L13305-13307) and with the `NetworkNotGiven` text, whose premise "this release issues no mainnet card" is now stated.
- **r89b I-2.** §7 `member` (L11139-11146) now matches §5c's bullet (L6976-7027) and the build:
  - `Seater::no_seed_checked` runs only where `hands_out()` holds, so `--for-spend` is exempt from the run refusal.
  - The run-refusal exception is right.

No new funds-safety or secret-handling regression was found. Every new printed text names only public values. The new refusals (`MainnetUntilPr` stated, the heir-file non-regular refusal) fail closed. Neither can block recovery, since `export` and `member --for-spend` are untouched by them, apart from the heir-file use cost in M-3.

The findings below are new imprecisions introduced by the fixes themselves, plus one judgment call on the heir-file change.

---

## Minor

### M-1. The r89b M-2 fix's "wherever the tip check runs" now positively includes `export`, which does not refuse

L9413-9415:

> A tip **no chain can have** is refused, wherever the tip check runs (not in `member --for-spend`, below), on **every** network, regtest included, with no override

`export` runs the tip check (L9443-9452: "`export` runs the same check **as a warning only** … on a tip no chain can have it prints the same text as a warning, goes on with the same scan range"). The new qualifier says the refusal applies wherever the check runs, and excludes only `member --for-spend`. Read literally, that makes `export`, the heir's recovery verb, refuse a swapped `--height`/`--time`.

The old text ("refused on **every** network") was loose too. The fix narrows it to the wrong set. A port following the sentence would block recovery on a typo, against "recovery is never blocked by it" (L9453-9454).

**Fix:** "A tip **no chain can have** is refused by the verbs that refuse on the tip check above (`create`, `upgrade`, `current`, `address`, and `member` without `--for-spend`; `export` warns, below; `member --for-spend` runs no check), on **every** network, …".

### M-2. §5c (b)'s new clause exempts a hot-parent-letter seed that the bullet below refuses

L6747-6752 (r89a M-5 fix):

> one of a seat's letter must still agree with what fills that seat ((a)), or `verify`, `member` and `address` refuse it, while one of a letter no seat uses is named or warned of, never refused

The hot entry's parent letter can be a letter that no seat uses. The errata's own probe Q1 is such a case: bundle `[A:84:0, A/24/0→K:84:0]`, where the hot seat is K and no seat is A. §5c's bullet "A given seed must fill a seat or agree with what fills it" refuses such a seed ("the parent's letter … never exempt below", L6985-6996). So does the build (`SeedNotHotParent`, and `no_seed_checked` counts the hot parent's letter as unnamed, `seating.rs` L3035-3042).

The new (b) clause reads as "never refused" for that seed. The same unqualified phrase now also appears in §7 `member` (L11144-11145, "a seed of a letter no seat uses is named or warned of, never refused"). There it follows the hot-parent refusal, so order rescues it, but only by inference. The same applies to `verify` L11023.

**Fix:** in (b), "while one of a letter no seat uses, other than the hot entry's parent letter, is named or warned of, never refused". Add the same "(other than the hot entry's parent letter)" in §7 `member` and `verify`.

### M-3. The heir file's refusal of every FIFO and device (r89b M-8, changed fix) removes legitimate uses, and its threat model reaches only FIFOs owned by another user

L12197-12209 refuse "any existing file that is not a regular file, a FIFO, a device or a socket, whoever owns it", so `/dev/null` and `/dev/stdout` are refused.

The stated justification is "a FIFO another user planted at the path would receive every descriptor of the set". That covers only a FIFO owned by someone else.

- **Devices.** A device node cannot be planted by an ordinary user, since `mknod` needs root.
- **The user's own FIFOs.** These cover:
  - process substitution, `--heir-file >(gpg -e -r HEIR > heir.gpg)`, where `/dev/fd/N` is the user's own pipe;
  - a printer device, writing the heir file straight to paper on an air-gapped machine.

  Both are the *more* private ways to use a file whose own warning says "whoever reads it can watch all these funds forever". They avoid leaving plaintext descriptors on disk.

The pre-r89 spec described FIFO and device write-through as intended behaviour. The build implemented it as a reviewed choice (errata E51 fix-list review r1-I-1, with the test row `jfm_export_heir_file_fifo_mode_kept`). The author's fix overrides that reviewed choice, and its *default* label is correct. However:

- the cost appears only in FOLD open question 14, and no §9 question records it;
- the rationale given ("what reads it is out of `mr`'s hands") is equally true of a regular file the user later copies.

Two prose defects are in the same passage:

- "any existing file that is not a regular file, a FIFO, a device or a socket" reads as a list of four exclusions. A folder is also "not a regular file", yet a folder gets a different text two clauses later ("its path is in no folder that exists").
- "`/dev/stdout` [is] refused" holds only when stdout is a terminal or a pipe. When stdout is redirected to the user's own file, `/dev/stdout` resolves through `/proc/self/fd/1` to a regular file. That file is accepted, made 0600 and truncated.

**Fix (preferred):** r89b M-8's original fix. Refuse a FIFO or socket not owned by the effective user, using the new text. Keep the user's own FIFO and every device writable as before. Drop "so `/dev/null` and `/dev/stdout` are refused too". Then Build impact (10) becomes "refuses another user's FIFO".

**Fix (alternative):** keep the rule, and add a §9 question that names the lost uses (encrypting or printing without a plaintext file) for the owner. In either case, write "an existing FIFO, device or socket (a folder: below)".

### M-4. "names the card by its strings in … `member`'s commands, the recipes among them": the build echoes the arguments as typed

L9334-9337 (r89b M-1 fix) puts `member`'s commands in the "by its strings" class, beside `address`'s.

`address`'s rule insists on the card's **canonical** strings, "not the arguments as typed: a grouped string typed in quotes would split in a shell if echoed back" (L11442-11445). The build's `member` recipe instead prints `a.card.join(" ")` (`member.rs` L424). `a.card` holds the raw arguments: `CardString` (`common.rs` L421-422) returns `s.to_owned()`, unnormalised.

A chunked card typed as a quoted grouped string therefore yields recipe step (1) and step (4) commands that split when pasted. That is exactly the hazard M-r fixed for `address`. The pasted command is refused (`GroupsSplit`), so no funds are at risk, but "a printed command runs as printed" (L9343-9344) is false for it.

**Fix:** "by its strings in `upgrade`'s sweep lines and `address`'s `mr current` lines (canonical), and in `member`'s commands (as typed: a build change to canonical strings, as `address`)". Add the build change to the status's Build impact list.

### M-5. §9 Q41 asserts as fact that the residual "was not on the card"

L13382-13385:

> The owner's ruling (2026-10-01 10:28, "Warn, refuse if none checked") was given on the decision card; the residual measured after it … was not on the card

The sources establish only that the residual was **written into the errata** after the ruling (errata L4088-4100, under review r2 m2; FOLD open question 1 says exactly that). Neither shows what the decision card displayed. The errata's review r1 I3 already records option A as the owner's decision with option B beside it, and a card offering A against B may well have stated what A gives up.

This is the same class as r89a M-1: an unverified statement about what the owner saw, now in normative §9 text. The §5c label (L7033-7036, "written after the 10:28 ruling and not part of it") makes a milder version of the same claim.

**Fix:** "the residual was recorded in the errata only after it (the build's review r2 m2 and probe Na); whether the card showed it is not recorded", and in §5c "recorded after the 10:28 ruling".

### M-6. §7a step (4): "every value filled in by `mr`" is false for the elided tail

L12561-12564 (r89b M-6 fix):

> (4) the `mr member <the card's strings> --network <net> --epoch <e> --slot <s> --for-spend --as policy --height <h> --time <t> …` run for the signers, every value filled in by `mr`

The `…` the build prints includes `--keys MK1_PLATES` and/or `--seeds SEEDS` (`member.rs` L413-419, `RecipeCall.tail`). Those are capitals for the reader, which r89b M-6 itself said "stay capitals". As written, a port would fill these values too, and that is impossible: the keys are the reader's.

**Fix:** "every value shown filled in by `mr`; the `…` being the run's consent flags and, as in (1), `--keys MK1_PLATES` or `--seeds SEEDS`".

---

## Nit

### N-1. A dangling forward reference in the status entry

L3056: "all folded; r90 below;". There is no r90 below. **Fix:** drop it until r90 is folded, or write "r90 pending".

### N-2. The headline "Every `mr` command that `mr` prints names `--network`" is no longer true as stated

L9333-9343 now concede that `export`'s `--next` stems "so name `--network` as the run did". After Pr is registered, a run without `--network` gets a stem without it. **Fix:** add "(`--next` stems: whenever the run did)" to the bold headline, or "except `--next` stems, below".

### N-3. Before registration, `create`'s and `upgrade`'s default network is unstated

L9299 says "mainnet by default once Pr is registered". The read verbs' no-flag behaviour before registration is specified (`NetworkNotGiven`). `create`'s and `upgrade`'s is not.

The build's default is `main` (`main.rs` L43), so `create` with no `--network` gets `MainnetUntilPr`. **Fix:** "`create` or `upgrade` run without `--network` is a mainnet run and is refused so".

### N-4. "*default*" and "as §9 Q35's rule … requires" pull against each other

L9312-9315: the refusal is labelled *default*, then said to be what Q35 "requires". Q35 (L13306-13307) forbids **engraving** a mainnet card, not minting one. **Fix:** "as the build's way of enforcing §9 Q35's rule that no mainnet card may be engraved while Pr is a placeholder".

### N-5. Prose

- L9342: "which so name `--network` as the run did" should read "which therefore name `--network` exactly when the run did".
- L9456-9459: "`member --for-spend` so does not refuse … whether it should print `export`'s warning and date nothing from that tip, as `export` does" is redundant. It should read "So `member --for-spend` does not refuse a tip no chain can have either; whether it should warn and date nothing from it, as `export` does, is open …".
- L6917-6923: the moved R2-20 parenthetical is now followed by a second one, "(not at a keyed seat, which (a0) filled)". The "except …" clause after "since recovery never blocks on a fingerprint" reads as an exception to "never blocks". **Fix:** move "except a seed whose fingerprint equals another seat's and any seat that (e) filled (r26 M1)" to right after "tries each seed of that letter there".

### N-6. §9 Q42 and §7a: `walletcreatefundedpsbt` fails the same way

L12574-12578 and L13396-13401 name the missing fee rate for `sendall` only. Step (3)'s prose route, `walletcreatefundedpsbt` with no `fee_rate`/`conf_target`, uses the same estimator and fails the same way on a node with no estimates. **Fix:** "the printed `sendall`, and the `walletcreatefundedpsbt` route in prose, name no fee rate".

---

## Re-check of each r89 finding

| Finding | Verdict |
|---|---|
| r89a I-1 | Correct. (1) is scoped with "except the items below". (8) quotes the build's text exactly (`handout.rs`). §7 `address` says it is a build change. |
| r89a M-1 (changed fix) | Acceptable: labelled *default*, with new Q41. See M-5 for the unverified "not on the card". |
| r89a M-2 (changed fix) | The quote is now attributed to the "Journey fix list" thread. `journeys/PROGRESS.md` L39-41 confirms a GO given at 18:19-18:21 UTC. The exact words appear in no file I can read except the fold patch. I am relying on the coordinator's verification; not raised. |
| r89a M-3, M-4 | Correct (`error.rs` L115/L128; `export.rs` L1914). |
| r89a M-5 | Fixed, but it introduces M-2. |
| r89a M-6 | Correct (with r89b I-1). |
| r89a M-7 | Correct. |
| r89a N-1 to N-7 | Correct. N-2's line matches `guard.rs` L2121-2123. N-6's `upgrade` tail matches `plates.rs` L507. The prefix matches `error.rs` L2879-2881. For N-7, see N-5's third bullet. |
| r89b I-1 | Correct (see summary). The old status (p) is marked superseded. Nits N-3 and N-4 apply. |
| r89b I-2 | Correct; see M-2 for the hot-parent caveat shared with `verify`. |
| r89b M-1 | Mostly correct. The receiving-epoch line's MR1_CARD matches `create/policy.rs` L174. See M-4 and N-2. |
| r89b M-2 (changed fix) | Leaving `--for-spend` open is acceptable and recorded in Build impact (9). The new qualifier introduces M-1. |
| r89b M-3 | Correct. |
| r89b M-4 | Correct; the text matches `handout.rs` L813-821. |
| r89b M-5 (changed fix) | Acceptable as an open Q42 plus a §7a note; see N-6. |
| r89b M-6 | Fixed for the head; see M-6 for the tail. |
| r89b M-7 | Correct: `tip.rs` anchors signet 1,598,918,400 (2020-09-01) and testnet3 1,296,688,602 (2011). Side note, not raised: mainnet's build anchor is block 840,000 (2024-04-20), so "mainnet's a recent block" depends on the release refresh the text describes. |
| r89b M-8 (changed fix) | See M-3: it overreaches its threat model and removes uses the spec formerly described. |
| r89b M-9 | Correct: the condition and the list match `create.rs` L961-979. |
| r89b M-10 | Correct at §2, §9 Q40 and the status. |
| r89b N-1 to N-7 | Correct. N-5's "not hex" for an empty value matches `verify.rs` L48-49. |

## New cross-references checked

- §9 Q41 is cited from §5c L7035 and the status L3175.
- §9 Q42 is cited from §7a L12572 and L12578 and the status L3178 and L3218.
- Both numbers are unique, and no earlier text used Q41 or Q42.
- Build impact (8), (9) and (10) are cited correctly from §7 `address`, the §7 tip check and the heir file.
