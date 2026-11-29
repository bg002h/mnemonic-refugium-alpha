# Whole-diff review, fold I build: lens A (spec fidelity and funds safety)

- **HEAD:** `214ea649` (branch `claude/fold-i-build`), diff `origin/master...HEAD` (base `11b3cdde`).
- **Scope:** the built `mr` binary against `design/SPEC_refugium_mr1.md` fold I: §4's entry with Build impact (1)–(14) and (12a), §3 *Shapes*, §5c *Root mode*, §6 per-shape guardrails and "Unengraved sets", and §7 `create`, `mr root`, `mr child`, kits, re-mint, the ms1 restore note and recipe step (4).
- **Reviewer:** independent, read-only. Nothing was committed. Builds went to `target-reviewA/` (no `--release`).
- **Suite:** `cargo nextest run --locked --no-fail-fast` ran 3699 tests and all passed (32 skipped).

## Counts

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 1 | 1 | 3 | 1 |

## How I probed

I built the binary and drove it on the fixture roots (FX1 to FX8, FC237, FD92 and FP22). Keys came from a helper outside the tree. It calls the same `mr_codec` functions as `root_fixtures::child_seed`, `own_seed` and `record`: the root's child, then a `[fp/path]xpub` record at the convention path. Each repro below can be rebuilt with those fixture helpers. Values were checked independently in Python (stdlib HMAC and PBKDF2, hardened-only BIP-32):

- The `chain()` search for FX1 gives B 270074 and D 270076 on mainnet, and B 274147 and D 274161 on signet. Base 274124 is used for signet, testnet and regtest. The search agrees with `create`'s index line and with `mr child`.
- The BIP-85 words of each child, and of the hot child 24/0 of the root-made B, match `mr`'s prints.
- The coins, dice and pills tails of FC237, FD92 and FP22 match the fixtures.
- Every printed ms1 string decodes (`ms decode -`) to the right root or child entropy.

## Checked and found correct

Each item below was checked by a run, not by reading. None is a finding.

**Published roots.**
- The published-tail refusal fires on main, signet, testnet and regtest, for words and for the ms1 form, in `create --root` and `mr child`.
- It also fires when a published tail is re-masked with other masks (0x4000, 0x7fff, 0x0001, 0x0100), using the dice vector, the zero tail, the pills vector and the coins vector.
- `mr root` refuses the raw published coins, dice and pills inputs under other `--letters`.

**Refusals.**
- T4 (letter B), T4m (empty mask) and the root-form refusal (a 12-word root).
- T5, with the root's passphrase or bare.
- T6, T11m, the disjoint-mask refusal, and `--seeds` with a mask letter. The child's own words pass and give the same digest.
- T16, T2, T7, `--root foo`, `--root-label-set-id` without `--root`, and `--passphrase` on a root.

**T20c and T20r.**
- Swapped signers give T20r with both fact lines.
- One signer with a passphrase gives T20c beside the matching seat.
- A wrong root passphrase gives T20r.
- A `00000000` record goes through `zero_replaced_root_child`, and the card it mints is byte-equal to J1's.

**Streams and passphrases.**
- No stdout of J1, J3, J4, J3b or `--root-label-set-id` carries a root word, a child word, an ms1 string or the root fingerprint.
- A passphrase never appears in any output.
- J1 with root passphrase `pw` against none: stdout is identical once the values (ids, xpubs, indexes, seat checks, cards) are normalised. Only stderr differs: T22, the fingerprint line and the ms1 strings.

**`mr child` and re-mints.**
- `--check` exits 0 on J1, J3b root 1 and J3b root 2 (passphrase `x`).
- A wrong passphrase, or the wrong network, exits 1 with T23.
- `--letters D` gives D at B's successor index. `--letters C` is a usage error, exit 2.
- A re-mint without `--root` gives the first run's digest, for J1 (`addc0008abff0846`) and for J4 (`12d3b2339a5409cd`, with the hot child and the shapes file, B in `--seeds` and D from its key).

**Shapes.**
- Shape k's descriptors use the right card seats and `c = 2·(S_total·e + σ)`. With room 16 and S_total 18, shape 0 gives 0, 36 and 72, and shape 1 gives 2, 38 and 74, across epochs 0, 1 and 2.
- `address --shape k` gives three different addresses.
- T14 lists each shape's id and seats.
- `export` scans every shape.

**Texts.**
- `mr --help` prints the 13 section headings, and its (12a) text is as specified.
- T20's `verify` line passes when followed literally with fresh records, and fails on a reloaded signer that took a passphrase.
- The heir-plate check line passes when followed literally.
- The letter-block word ranges in "Recovery without mr" match the BIP-39 list.

## Findings

### WA-C1 (Critical): the heir spend-today and `--heir-holds-hot-path` refusals check shape 0 only. An heir who spends at once through shape k ≥ 1 is not refused.

**Where.**
- `crates/mr-codec/src/kits.rs:605`: `KitCard` holds a single `ev`, shape 0's evaluator.
- `kits.rs:2184`: the `HeirSpendsToday` check runs `spends_today(card, &held, first, 0)`.
- `kits.rs:2121`: `rerun_fires`, the `hot` rerun behind `HeirHotPath`, uses the same evaluator.

**Spec.**
- §6, L19209: "**Per shape** (fold I, §3 *Shapes*). Every guardrail below runs per shape, against that shape's own slot 0".
- §6, L19308–19309 names "§5c's heir spend-today test and its `hot` rerun" among these guardrails.
- §3 *Shapes*, L10024: each shape is "a complete wallet set as a one-shape card is: … guardrails run against its own slot 0".
- §5c, L14461: "the heir never holds a path that spends today".

**Repro 1 (no root).** Keys: `@0` is `own_seed('B',…)` and `@1` is `own_seed('D',…)`, each given as `record(…)` on mainnet. The common arguments are `--network main --height 900000 --time 1749571767 --keys @0=… @1=… --role alice=creator:B,D --role bob=heir:D --seat-map B,D --no-other-cards-on-these-paths`.

| Run | Observed |
|---|---|
| `create 'wsh(or_d(pk(@0),pk(@1)))' --preset none` | refused, exit 1: "heir bob's kit spends today: … (@1) …" |
| `--shapes` with shape 0 `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` and shape 1 `wsh(or_d(pk(@0),pk(@1)))`, each block with `slots none` | **exit 0**, card issued (set id `c382291f85af4dfe`) |
| The same two shapes swapped | refused |

In the issued card, heir Bob's kit spends shape 1 at once. The same happens under `--root -` with FX1 and its children's keys: exit 0, digest `dbb796a76a3be4e9`.

**Repro 2.** J4's shapes file (the hot seat `@2` only in shape 1, as `pk(@2)` on its own branch), with `--seat-map B,D,hot --hot-child B:24 --hot @2 --first-hot-child B`, `--role bob=heir:D,hot`, and no `--heir-holds-hot-path`.

| Run | Observed |
|---|---|
| Shape 1's template alone as a one-block shapes file | refused: "heir bob's kit would spend deposits at slot 0 today through the hot child: rerun with `--heir-holds-hot-path` …" |
| Both shapes | **exit 0**, refusal skipped |

**Expected.** Both refusals fire whichever shape holds the path.

**Fix.** Run the kit role tests (`spends_today`, `rerun_fires`, and the same-`ev` loops at `kits.rs:1366`, `:1462`, `:4176`) once per shape, over each shape's evaluator and its card seats. `KitCard` would carry every shape's `ev` with its seat mapping. Add a TRACE row with the shape-1 cases above.

### WA-I1 (Important): on a card with K ≥ 2 shapes, the role table and the kit notes' "first receivable" line show only shape 0's facts. Seats used only by other shapes are printed as "on no spending path".

**Where.**
- `crates/mr-cli/src/create.rs:957–1002`: `role_table` uses `ev.member_key_sets(0, 0)`, with shape 0's `ev`.
- `crates/mr-codec/src/kits.rs:3859`: "member ({e}, 0), the first receivable at this run's tip: …" is built from `card.ev`. `handout_consents` (`kits.rs:3870`) has the same pattern; I did not run it.

**Spec.**
- §3 *Shapes*, L10040: "Every `member`, `address` or `current` line `create` or a kit sheet prints on a K ≥ 2 card carries its `--shape k`".
- Each shape is a complete wallet set (L10024). The role table states the paths each seat spends on (§7 `create`, "the role table").

**Repro.** Run J3 on mainnet: FX2, `--shapes` with J3's three blocks, its roles, `--seat-map B,C,E,D,F,H,G`, and the keys from the children.

- **Role table.** It prints `@4 … letter F …: on no spending path`, and the same for `@5` (H) and `@6` (G). But `mr member --shape 1` shows `multi(3,@0,@1,@2,@4,@5)` and `pkh(@6)`, and shape 2 shows `multi(2,@4,@5)`. Seat `@0`'s entry reads "2 of @0, @1, @2" and omits shape 1's 3-of-5.
- **Kit notes.** Carol's kit (heir G, whose only seat `@6` is in shape 1) says "member (0, 0), the first receivable at this run's tip: @0, @1, @2 any time; @3 each UTXO's confirmation + 52,560 blocks". That is shape 0's member, it carries no shape tag, and it says nothing about her own path.

**Expected.** One entry or line per shape, each tagged "shape k (id x)", or a per-shape spending-paths column.

**Fix.** Build both lines over every shape's evaluator, mapping local seats to card seats, and prefix them "shape k: " as the K ≥ 2 cost lines already are.

### WA-M1 (Minor): the seat-map/seed refusal names a root child as "seed 0"

**Where:** `crates/mr-cli/src/create.rs`, the `SeatMapDisagreesSeed` path, in a `--root` run.

**Spec:** §5c *Root mode*. A root child is named "root <n>'s child <L>", for example in T20c and in the `zero_replaced` line. Seeds are numbered from 1.

**Repro.** FX1 {B, D}, template `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, `--seat-map B,D,C`, `--role alice=creator:B,C,D --role bob=heir:D`, keys `@0` = child B, `@1` = child D, and `@2` = child B exported at `@2`'s path.

- Observed: "mr: seat 2: `--seat-map` says letter C, but seed 0, which derives its key, has letter B; …"
- Expected: "… but root 1's child B, which derives its key, …"

The refusal itself is correct.

**Fix:** name a root child by root and letter in that text.

### WA-M2 (Minor): with no `--keys` at all, the "has no key" refusal of a `--root` run lacks the root tail

**Where:** `create`'s "create needs a key for every seat …" form.

**Spec:** §7 `create` *Root mode: keys*: "The 'has no key' refusal (above) in a `--root` run has, for a seat whose letter is in a mask, its tail '`mr` never generates a seed: on the offline computer, `mr child --network <net>` … do not wipe the offline computer yet …'". Order of the run: "so a dry run with no `--keys` prints every seat's path".

**Repro:** J1 with `--root -` and no `--keys`.

- Observed: the all-seats form ends "…; `mr` never generates a seed", with no `mr child` route and no sitting-wipe clause.
- With one key given, the per-seat form does carry the tail.

**Fix:** in a `--root` run, append the root tail for the mask seats to the all-seats form as well.

### WA-M3 (Minor): in a `--root` run, the hot-path storage line tells the user to store "seed B's plate", which does not exist

**Where:** `crates/mr-codec/src/kits.rs:2677`, the kit note "seed <L>'s plate alone spends the hot path …".

**Spec:** §7 `create` *Root mode: kits*: "Wherever a print **in the creator's kit** names a creator's seed **as a key source** it says (the key-source gloss) 'the ms1 plate of <L>, or the plate of the root that made it …'". The root plate stands in for root-made ms1 plates.

**Repro:** J4 (FX1, hot child `B:24`, hot seat `@2`).

- Observed, creator notes: "seed B's plate alone spends the hot path (child 24/0): store it at least as safely as the hot device, …". Alice's kit has no plate of B; the line meant is the root plate.
- Separately, kit line 280 correctly says "root 1's plate restores it (seed B is its child)".

**Fix:** in a `--root` run, when the parent is root-made, name root <n>'s plate here, or apply the key-source gloss.

### WA-N1 (Nit): recipe step (4) drops the spec's "…" after the plain label's opening

**Where:** `crates/mr-codec/src/handout.rs:1207`, recipe step (4).

**Spec:** §7, L23046–23049: "(labelled 'may hold funds … online device', or 'root <n>, letter A …')".

**Repro:** `mr member <J1 card> --network main --epoch 0 --slot 0 --for-spend …`.

- Observed: "… or 'root <n>, letter A'): …"
- Expected: the label quoted with its "…".

**Fix:** add " …" inside the quote.
