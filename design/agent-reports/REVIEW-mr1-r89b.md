# REVIEW mr1 r89b: E50 to E52 fold, §7 to §10

**Counts: Critical 0, Important 2, Minor 10, Nit 7**

- Scope: `design/SPEC_refugium_mr1.md` §7 to §10 (L9199 to the end), uncommitted diff on `claude/project-thread-4lxmv5` over `3c2331b`.
- Inputs: errata E50 to E52 (`SPEC_ERRATA_at_65f45c0.md` L3781-8247), the worklists, `FOLD-e50-e52.md`, `NOTES-from-fix-thread.md`.
- Build checked: `origin/claude/project-thread-o0042a` at `65f45c0`. Printed texts were grepped from `crates/*/src` with Rust `\`-continuations joined.
- External facts checked against Bitcoin Core source at tags v31.0, v30.0, v24.0 and v23.0, from raw.githubusercontent.com:
  - `GetChainArg` and its refusal text;
  - the `-testnet`, `-testnet4`, `-signet` and `-regtest` help texts;
  - `evhttp_set_max_body_size(http, MAX_SIZE)`;
  - `bitcoin-cli -stdin`, which appends one argument per line;
  - the genesis `nTime` values;
  - `LOCKTIME_THRESHOLD`;
  - `sendall`'s fee-estimation failure;
  - `DEFAULT_WALLET_RBF`.

**Verified correct (no finding).** I checked these against the build or Core and they hold:

- **Quoted build texts.** These match the build word for word, or as a faithful template:
  - the `NetworkNotGiven` refusal, the plate and seat set-aside texts, and the coin-type warnings;
  - the impossible-tip refusals, the anchor-before-time text and the `export` undated warning;
  - `create`'s key refusals and `upgrade`'s witness remedies (`upgrade.rs` L583-697, `funded_elsewhere`);
  - the `--sibling` set-aside and the md1 copy-collision text;
  - `verify`'s seed lines, confirmation, missing-seat and `--against` texts;
  - the `--digest` parser text;
  - the (e) `FingerprintOverLetter` quote (`error.rs` L1143);
  - `decode`'s network and dating lines, and the hot-seat line;
  - the `units` md1 refusal;
  - `current`'s floored-lead warning, its "deadline …; lead achieved" line and the epoch-0 migrate line;
  - `export`'s child-omission text, the hot-seat-words label, the testnet note, the three bitcoin.conf lines, the calls-as-script note, the parse-error footer and the WALLET_NAME note;
  - the spending-cost grouping, the kit-plate and *Siblings* lines and the kit-notes network line.
- **Bitcoin Core facts.** The chain options and their order, the "Invalid combination …" text, 32 MiB − 4,096 = 33,550,336, the four genesis times and 500,000,000 all hold.
- **Weight vectors.** I recomputed the E52 R2-4 vectors by hand: 569, 1,241, 497, 601, 559 and 1,266 WU all match. So does the "+1 − k" convention, with `max_weight_to_satisfy` excluding the empty witness's 1-WU stack count and counting a Schnorr signature as 66 bytes.
- **Owner-ruling labels in scope.** They are correct:
  - L11784, "Use -stdin", 2026-10-01 14:28: errata L4334 gives this time;
  - L11825, "-testnet plus note", 2026-10-02 05:35 UTC;
  - L10939 and L11056, E50 reading 2 option A;
  - L11281's R2-20 fingerprint replacement is correctly *default*. The owner accepted only the export-candidate part, errata L7374 and L7633-7646.
  - The `printf` form is correctly *default* under the stdin ruling.

---

## Important

### I-1. §7 L9250-9262: the read-side `--network` refusal rests on a minting refusal the spec says it does not state

Spec L9250-9262:

> **While Pr is provisional** (§9 Q35; the build's plan D7, under which `create` and `upgrade` mint no mainnet card) no card is mainnet's, so a verb that reads a card … refuses a card read with `--network` not given … "no --network given, and this release issues no mainnet card …"

§5c L8003 still says "the build refuses mainnet minting while Pr is unregistered, plan D7, §9 Q35; **the spec states no such refusal**". The status entry at L2761 says the same.

**Problem.**

- The new normative refusal, and its printed claim "this release issues no mainnet card", depend on a premise the spec explicitly does not require.
- A port that follows the spec may mint mainnet cards. Its read verbs would then tell a user that a funded mainnet card "is for a test network". The "(or `--network main` …)" tail mitigates this but does not remove it.
- FOLD open question 4 raises this but leaves it unresolved.

**Fix.** State D7's minting refusal normatively in §7 `create`/`upgrade` as *default*, with the build's `MainnetUntilPr` text: "no mainnet card until the Refugium purpose number is allocated (spec §9 Q35); use --network signet|testnet|regtest". Then strike "the spec states no such refusal" at L8003 and L2761. The alternative is to make §7's refusal conditional on that minting refusal.

### I-2. §7 `member` L11053-11057 misstates the owner's E50 ruling it cites

Spec:

> A given seed that fills no seat and agrees with none is refused, or with `--for-spend` warned of, as §5c "A given seed must fill a seat or agree with what fills it" says (owner ruling, E50 reading 2); `address` seats as `member` does.

Option A, the owner ruling, and §5c L6925-6979 say otherwise:

- A seed of **a letter no seat of this card uses is never refused**: it is printed or warned of.
- The refusals are only for a seed of a seat's letter or of the hot entry's parent letter.
- The whole-run refusal does not fire when only bundle-named seeds of an unused letter are given.

As written, the §7 sentence would refuse a sibling card's seed in `member`/`address`, which contradicts the ruling's "Warn" half. §7 `verify` (L10936-10940) gets this right ("a seed of a letter no seat uses is named, never refused").

**Fix.** Use `verify`'s wording: "A given seed that fills no seat and agrees with none is refused when it is of a seat's letter or of the hot entry's parent letter (with `--for-spend` warned of), and a run in which no given seed fills or agrees with a seat is refused, as §5c … says (owner ruling, E50 reading 2); a seed of a letter no seat uses is named, never refused; `address` seats as `member` does."

---

## Minor

### M-1. §7 L9269-9278: the "names the card" rule contradicts the build and the spec's own quotes

Spec:

> **Every `mr` command `mr` prints names `--network`** … and names the card (its strings when `mr` has them, else the placeholder MR1_CARD …): `create`'s and `upgrade`'s checklist and sweep lines, `address`'s `mr current` lines, `export`'s `--next` and `--try-seatings` stems, the recipes

Where this goes wrong:

- **`create`/`upgrade`'s checklist.** These lines have the card yet print MR1_CARD (build `guard.rs` L2091-2103: "… MR1_CARD being this card's strings"). The spec's own quotes at L10214 and L10387-10389 also say `mr verify MR1_CARD --network <net> …`.
- **`export --try-seatings` stems.** These print `mr member MR1_CARD …` (`export.rs` L1571), the form L11738 quotes.
- **`export --next` stems.** These print `mr export SAME_ARGUMENTS --next k` (`mr-codec/src/export.rs` L400, L422, L953). They name `--network` only through the run's own arguments. After Pr is registered, a run without `--network` would get a stem that never names it.

**Fix.** Replace the parenthetical: "its strings in `upgrade`'s sweep lines and `address`'s and `member`'s commands, the placeholder MR1_CARD in `create`'s and `upgrade`'s checklists and `export`'s `--try-seatings` stems ('MR1_CARD being this card's strings'), and SAME_ARGUMENTS, the run's own arguments with its `--network`, in `export`'s `--next` stems".

### M-2. §7 L9339-9355 and L9376-9380: scope of the impossible-tip refusal

L9339 says a tip no chain can have "is refused on **every** network … with no override". L9379-9380 then says "`decode`, `verify` and `member --for-spend` never run it, so recovery is never blocked by it".

The build's `member --for-spend` (member.rs L109-116) runs neither check, the impossible-tip one included. So a swapped `--height`/`--time` there is not refused. Its "paths of member" lines then date from a height of about 1.7e9: every height lock reads "open now". No funds are lost, since broadcast fails, but the heir is misled.

**Fix.** Say "refused, wherever the tip check runs (not `member --for-spend`, below), on every network". Also either have `--for-spend` print `export`'s "heights are printed without dates: this tip is not one a chain can have" warning and date nothing, or say that it does not.

### M-3. §7 `--heir-file` L12077-12081: "always carries the testnet note and the bitcoin.conf lines" is false on mainnet

Spec:

> its head always carries the testnet note and the bitcoin.conf lines after it

The testnet note prints only on testnet. Per L11829-11832 the bitcoin.conf lines print "on every network but mainnet".

**Fix.** "… so its head always carries, after the network line, the testnet note (on testnet) and the bitcoin.conf lines (off mainnet)".

### M-4. §7a L12464-12467: "rather than `walletcreatefundedpsbt`" misdescribes the printed recipe

The build's printed step (3) (`handout.rs` L801) still **leads** with "build the spend with `walletcreatefundedpsbt`, …; `sendall` is a simpler no-change sweep, one command per path below". It gives both, and only the `sendall` lines are commands. FOLD open question 10 asks which should lead, but the spec states one answer as fact.

**Fix.** "So the printed recipe gives step (3)'s `walletcreatefundedpsbt` reading in prose and, per path, a ready `sendall` command with `inputs` …". The alternative is to record the choice as open.

### M-5. §7a L12455-12462: the printed `sendall` names no fee rate (I am less sure how much this bites in practice)

Core v31.0 `wallet/rpc/spend.cpp` L1433-1442: `sendall` with no `fee_rate`/`conf_target` uses fee estimation, and with no estimate it throws "Fee estimation failed. Fallbackfee is disabled. Wait a few blocks or enable -fallbackfee." `DEFAULT_FALLBACK_FEE` is 0.

This will hit an heir who has just synced a node, and the §7a signet/regtest rehearsal. No funds are lost, but the recipe printed "as commands that paste" fails as printed.

**Fix.** Add `"fee_rate":FEE_RATE` (sat/vB, a capital placeholder) to the printed options, or a note naming the error and the `fee_rate` option. This is a build change.

### M-6. §7a L12460-12461: step (4)'s quoted command uses bare capitals the build fills in

Spec:

> (4) the `mr member CARD --network N --epoch E --slot S --for-spend --as policy --height H --time T …` run

By the new capitals rule (L9321-9341), capitals in a printed command are placeholders for the reader. But the build fills in all of these (`member.rs` L421-429, L413: the card's strings, the network, epoch, slot and tip). CARD and N are also not the rule's names (MR1_CARD, NETWORK).

**Fix.** Use the rule's own form for values `mr` fills: "`mr member <the card's strings> --network <net> --epoch <e> --slot <s> --for-spend --as policy --height <h> --time <t> …`". Step (1)'s `--keys MK1_PLATES`/`--seeds SEEDS` stay capitals.

### M-7. §7 tip-check L9304-9311 and §7a L12680-12686: signet's anchor is not stated

L9358-9360 says "each tool release refreshes [the anchor] to a recent block". In the build, signet's anchor, like testnet's, is its **genesis block** (`tip.rs` L50-58). The fold states that for testnet only (L9304).

Meanwhile:

- L9311: "Signet prints mainnet's texts, as warnings". This includes "this release's anchor is N days old …: use a current release or `--accept-tip`", which means nothing against a genesis anchor.
- §7a L12681 says "from signet's anchor", while the quoted text says "from signet's genesis block".

**Fix.** At L9304: "On testnet and signet, whose anchors are their genesis blocks (2011, 2020), …". For signet, either drop the release advice from the warning (a build change) or say that it reads as a rough-date warning only.

### M-8. §7 `--heir-file` L12095-12106: another user's FIFO is written through, against the stated privacy rationale

Another user's regular file is refused because "the heir file is private to whoever runs `mr`". Yet "a FIFO or a device the user can write is written through untouched", whoever owns it (build `export.rs` L145-158).

In a shared directory, a FIFO pre-planted at the expected path receives every descriptor of the set. This is privacy only, the same as a shell's `>`, but it contradicts the reason the spec gives one sentence later.

**Fix.** Refuse a FIFO not owned by the effective user, with the regular-file text. Keep devices, so that `/dev/null` and `/dev/stdout` keep working. The alternative is to state the exception and why it is accepted.

### M-9. §7 `create` L9646-9655: "Without a key for every seat" conflates two refusals

The build (`create.rs` L961-981 and L1018-1021) prints "create needs a key for every seat: …" only when **no** `--keys` is given at all (and not only the hot seat). A missing seat with some keys given gets "typed @j (stored @i) has no key …".

The quoted list also omits the hot seat, whose key is derived. That contradicts "every seat" read literally.

**Fix.** "With no `--keys` given, `create` refuses "create needs a key for every seat: …" (listing every seat but the hot one), and, with keys given, a seat with no key "typed @j (stored @i) has no key: …"".

### M-10. §9 Q40 L13256-13258 (and status L3157): the both-stubs message has an unclear provenance and is unmarked as a build change

Spec:

> a stub-mismatch message on a keyed card names both accepted stubs, "<p> (the `WalletPolicyId`) or <t> (the template id)" (E50 to E52 fold)

This is the coordinator's build note. FOLD's "Coordinator additions" says it is not in the build at `65f45c0` (`plates.rs` names one expected stub). The sentence is neither *default* nor flagged as a build change. The trailing "A build change (status, the journeys round 3 fold's Build impact (2))" refers to the earlier adoption.

**Fix.** "(*default*, build note of 2026-10-04 at the E50 to E52 fold; a build change: the build at `65f45c0` names only the expected stub)", and the same at L3157.

---

## Nit

### N-1. L9269-9270: stutter

"**Every `mr` command `mr` prints names `--network`**" should read "**Every `mr` command that `mr` prints names `--network`**".

### N-2. L10369: wrong cross-reference

"(§4's typed column, E47)". There is no typed column: the status entry L2708 records "(f) no typed column in the role table". The rule is §4's " (typed @j)" form (L4824-4828). Fix: "(§4's " (typed @j)" form, E47)".

### N-3. L9237-9240: unclear phrase

"read from a string whose checksum fails too" should read "read even from a string whose checksum fails".

### N-4. L9157 rule against build `plates.rs` L1133

The build's set-aside note prints "these plates are for mainnet; rerun with `--network mainnet`" (an accepted alias). The new rule says mainnet is named "as `--network main`". Record it as a residual, or make it a build change to `main`.

### N-5. L10963-10970: the parse-error quote covers only length errors

A non-hex `--set-id`/`--digest` value gets the parser's "not hex" (`verify.rs` L48-50), not "<k> hex digits; …". Add "(a value with a non-hex character: "not hex")".

### N-6. §7 `create` L9850 against §9 L12864

§7 still says the capacity refusal prints "the **header bytes**"; §9 now quotes "header and pad H bytes, payload P bytes", and the build prints "header and pad … bytes, payload P … bytes". Align §7.

### N-7. §7 `verify` L10938-10940

"on a run in which no given seed fills or agrees with a seat" omits §5c's exception: a run given only bundle-named seeds of unused letters is not refused. It is delegated ("as §5c … says"), but adding "(unless every given seed is a bundle-named seed of a letter no seat uses)" makes it self-contained.

---

## Out-of-scope observation (for the §1 to §6 reviewer)

§5c L6981-6982 labels "**What option A gives up** (owner ruling)". FOLD open question 1 says this residual (13 in 16) was written into the errata after the 10:28 ruling. Labelling it "(owner ruling)" therefore presents post-ruling analysis as part of the ruling. Suggested fix: "(the residual of the owner's option A, written after the ruling; *default*)".
