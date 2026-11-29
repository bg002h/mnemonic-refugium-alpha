C=0 I=0 M=1 N=3

# Whole-diff review: journeys r5 Importants R5-1 and R5-2, r1

Reviewer: independent adversarial reviewer (Claude Opus 5.5), 2026-10-05.

**Scope.** `f213845..00719e574` on `pr39-build` (worktree `/home/claude/review-imp`, read-only). The R5-1 and R5-2 code is in:
- `e4ec85d`: spec PR 43 GREEN, including R5-1 and R5-2.
- `7b22b1d` and `fa42101`: the r1 fold, which handles the Pubkeys-TLV seat.

R5-2 shipped as spec PR 43 item (1), in `crates/mr-cli/src/verify.rs`. It has no separate commit. `f68871e` and the M15 merge do not touch either code path.

**Sources:**
- Spec `design/SPEC_refugium_mr1.md` at `00719e5`: status entry L3975-3998, §7 `verify --against` L13432-13471, §7 `export` stem L14352-14357.
- Errata E55.
- FIXLIST-r5 R5-1 and R5-2; J3 I1, J7 I-1 and J4 I1.
- Earlier reviews `whole-diff-mr-pr43-r1.md` and `whole-diff-mr-pr43-r2.md`.

**Verdict: GREEN.**
- Both fixes hold on every route I could build: executor, sealed and card-keyed heirs; plate-filled, card-keyed and hot-child seats; one seed and two; wsh and tr; one seating and several.
- Every new R5-1/R5-2 row fails on `f213845`'s code, each on the behaviour it asserts.
- The one Minor is a test gap.

## Critical

None.

## Important

None.

## Minor

### M-1. The R5-1 rows check only the "your seeds sign it" line, not the two failures R5-1 was filed for

- **Where:** `crates/mr-cli/tests/pr43_journeys_r5.rs:934-982` (`r5_1_export_spend_line_keeps_seed_beside_plate`) and `:1042-1061` (`..._card_keyed_seat`).
- **What the fix list names:** R5-1's harm is threefold:
  - every path reads "the devices of your plates sign it";
  - the owner/quorum `sendall` comes first, undoing R4-15;
  - both destinations are offered, undoing R3-3 (FIXLIST-r5 L37-38; J3 I1; J7 I-1).
- **What the rows check:**
  - Both rows assert `your seeds sign it`.
  - The card-keyed row also asserts that `the devices of your plates sign it` is absent.
  - Neither row checks that the heir's path's `sendall` comes first in step (3).
  - Neither checks that DESTINATION reads "an address of a wallet of your own …", or that the "if you are an heir spending after the owner" line is printed.
- **Why it matters:** today the recipe derives all three from the same heir-shape decision, so the proxy holds. I confirmed this by running the lines (below). A later change to `member`'s ordering or destination logic would not be caught by the R5-1 rows, even though those are the R4-15/R3-3 regressions R5-1 exists to prevent.
- **Fix:**
  - In both rows, after `run_spend`, assert that the `the @1 path:` line comes before `the @0 path:`.
  - Assert that the step (3) text contains "DESTINATION is an address of a wallet of your own".
  - Use `run_spend` in the first row too (see N-2).

## Nits

### N-1. A heir seat left undecided between two plates puts her agreeing seed on neither spend line

- **Where:** `export.rs:1988-2021` (`stem_inputs`), with `seating.seed_seats` taken from the base seating.
- **Repro:**
  - Card: owner-heir, `--no-fingerprints`.
  - Run: `export --seeds <heir's seed> --keys <plate @0> <plate @1> <foreign plate at m/270028'/1'/1'> --try-seatings`.
  - Result: two seatings. Both spend headers say "this line gives no seed: an heir who spends adds their own …", although the given seed agrees with plate 2. The base seating leaves @1 unfilled, so no `SeedSeat` is recorded for it.
- **Impact:**
  - Following the header's advice works. Seating 1 with her seed added gives "path @1: your seeds sign it".
  - Seating 2 with the seed added makes `member` warn "seed 1 and plate 2 give different keys … seed 1 signs nothing here".
  - So nothing unsafe happens. The header just does not say which seating her seed fits.
- **Realism:** low. It needs a foreign plate at the heir's exact origin path.
- **Suggestion:** none needed now. Optionally, name in the seating label the plate that each given seed agrees with.

### N-2. Dead code and duplicated helper in the first R5-1 row

`pr43_journeys_r5.rs:952-981`:
- The row tokenises the command by hand, duplicating `run_spend` (`:1004`).
- It binds `let card = fx.strings();` only to `let _ = card;`.

Use `run_spend(cmd, &[("GIVEN_SEED_1", &ms1)])` and drop `card`.

### N-3. The spec's stem form shows `--seeds GIVEN_SEED_1` unquoted; the build quotes it

- **Where:** spec L14354-14356 (`--seeds GIVEN_SEED_1 --keys @0=PLATE_1 …`) against `export.rs:2027-2039` (`given_seeds_flag` prints `--seeds "GIVEN_SEED_1"`).
- **Assessment:** this predates R5-1. R5-1 makes the seeded stem the common executor case, though. The quoted form is the safer one (§7's placeholder rule), and the toolkit manual shows it quoted. This is a spec erratum for the spec thread, not a build change.

## Still open from earlier reviews (re-checked, not raised again)

- **r1 M-1 (passphrased heir at an executor's kit).**
  - Still true. `export` takes no passphrase, so that heir's lines are keyed by plates alone.
  - The recipe then has R5-1's original shape: every path is "the devices of your plates", the owner path comes first, and both destinations are offered.
  - The header advises adding `--seeds`, which cannot work for her.
  - The spec accepts plate-only lines here (L4049-4051), and the fix needs passphrase support (`mr-m11-passphrase-prompt`). It stays Minor and deferred, but it is the one heir route where R5-1's harm remains.
- **r2 M-4 (a seed given twice).**
  - Reproduced: `--seeds "X,X"` plus plates gives `--seeds "GIVEN_SEED_1,GIVEN_SEED_2"`, with only GIVEN_SEED_1 explained in the header.
  - The line runs, and `member` still says "path @1: your seeds sign it". Harmless, as r2 said.

## Checked and fine

### R5-1 (`crates/mr-cli/src/export.rs:1988-2021`, `crates/mr-codec/src/export.rs:389-433`)

**Seeds it adds.** `stem_inputs` adds a seed only from a `SeedSeat` with `agrees_with` set at a seat filled by `Filler::Key` or `Filler::PubkeysTlv`. Every such record is made after `same_key(seed's xpub at the seat, fill.xpub)` (`seating.rs:1627-1632`, `:1641-1652`, and the (a0)/(a) sites `:1971`, `:2255`, `:2332`, `:2369`). So:
- a seed that does not derive the very key at that seat is never added;
- a passphrase cannot be involved, since `export` takes none.

**Routes I ran from the CLI.** For each, I built the card with `mr create`, minted the mk1 plates with the vendored mk-codec, ran `export`, filled in the printed spend line and ran it through `mr member --for-spend`:

| Route | Line carries | Recipe run as printed |
|---|---|---|
| owner-heir wsh, executor mode (`--heir-card bob=executor:frank`), heir seed + frank's plates for @0 and @1 (J3 I1 / J7 I-1 shape) | `--seeds "GIVEN_SEED_1"`, header "GIVEN_SEED_1 is seed 1 (letter H, fp 0d9250da)" | "path @0: nothing you gave signs it", "path @1: your seeds sign it"; @1 `sendall` first with `locktime` 1260000; heir's own-wallet DESTINATION; heir-after-owner line |
| 3of5-2heirs-tr, executor heir (seat @6) + all 7 plates | same | quorum and @5 "nothing you gave signs it", @6 "your seeds sign it"; @6 path first; heir DESTINATION |
| hot child: owner-heir with `--hot @0 --hot-child G:24`, executor kit, parent seed + both plates (with and without `--no-child-discovery`) | parent as GIVEN_SEED_1 | "path @0: your seeds sign it", owner DESTINATION |
| same card, heir seed + both plates | heir seed | heir shape, as above |
| child's own words with `--child 1=G/24/0` + both plates; and with the @1 plate only | GIVEN_SEED_1 (the child's own words, letter I) | "path @0: your seeds sign it" (`member` takes the child's words as a seed) |
| sealed heir (seed + the other seat's plate only), `--no-fingerprints` card | unchanged `Filler::Seed` path | heir shape |
| executor alone, no seed, 3of5-tr | no `--seeds` | header "this line gives no seed: … or the recipe counts every plate as a signer" |
| `--try-seatings`, two seatings (foreign plate at @0's path) + heir seed | both labelled stems and both spend lines carry `--seeds "GIVEN_SEED_1"` | consistent |

**Other R5-1 checks:**
- The card-keyed seat and the no-seed/no-plate header are covered by the r1-fold rows. r2's probes (keyed, fully keyed, MULTI, LIANA, OLDER, hot) already cover the variants. I re-ran the row set, and both pass.
- **Seed order:** placeholders keep their export positions (`GIVEN_SEED_n`), and `language_flags` renumbers by the line's own `seeds` list, so `--seed-language` stays aligned with the agreeing seeds too.
- **Heir file:** it uses the same `spend` vector (`export.rs:1299-1318`), so the heir file carries the fixed lines.
- **Shells:** printed lines contain no `$(`, no heredoc and no `<…>`. Placeholders are capitals inside double quotes, and the plates are quoted `"@i=…"`. They run in bash, and are fish-safe by construction.
- **Secrets (E47):** the spend header names seeds only by position, letter and master fingerprint, and the lines carry only placeholders. The only seed words printed are the spec-sanctioned stderr `seed n read as <language>: <words>` (spec L7214, L11725; manual "Secrets" row), which is unchanged.

### R5-2 (`crates/mr-cli/src/verify.rs:93-212`, `:373-403`)

**Which branch runs:**
- Only two keyed cards of the same presence compare `WalletPolicyId`s, which cover paths, fingerprints and xpubs.
- Two keyless cards now go through `against_mixed`. It compares the template id, then per seat:
  - the xpubs both carry;
  - else the fingerprints both declare (`00000000` filtered out);
  - then the resolved origin paths, on every seat (a keyless pair has no `same_key` seat).
- This matches spec L13432-13471 and status entry (1) L3978-3992. The check order is xpubs and fingerprints of every seat, then paths, and the first differing seat is named.
- The texts match spec L13451-13471 word for word: the mismatch texts, the "cannot be compared" refusals, the keyless pass line and the across-forms line with "and its origin path".

**Ways around the check, each ruled out:**
- **Placeholder permutation.** `compute_wallet_descriptor_template_id` canonicalises placeholder order, while the path compare is by raw index. But `decode_payload` rejects non-canonical first-occurrence order (`vendor/md-codec/src/decode.rs:118`, `validate_placeholder_usage`), so a decoded `--against` md1 is always canonical. No permuted-seat false pass is possible.
- **Network / coin type.** A mainnet md1 (same seeds, `m/270028'/0'/i'`) against the testnet card fails: "its origin path is m/270028'/1'/0', the md1 card's m/270028'/0'/0'", exit 1 (run). The matching testnet md1 passes with the keyless line, exit 0 (run).
- **Key count, use-site paths, multipath overrides.** These are in the template id (identity.rs §8.1).
- **Unresolved origins.** `read_md1` decodes strictly (`validate_explicit_origin_required`), so an empty path cannot slip past `resolved_paths`.
- **Fingerprint only one side declares.** It is not compared, and the pass line says "where both declare one", as the spec requires. A card's xpub-free md1 cannot identify its seeds, so this is inherent.
- **Other template-id uses.** `create/sibling.rs`, `plates.rs` and `upgrade.rs` use template ids for sibling/stub binding, not for an md1-equality verdict. They are outside R5-2's scope.

**Manual:** the toolkit manual on `origin/claude/project-thread-o0042a` at `a3d3602`, with `2e2903e` and `9288dfe`, carries the new `--against` prose (L341-361) and the no-seed header (L2125, L2138). My local toolkit checkout at `a94a010` predates them, so I checked via the GitHub API.

### Tests bite

- I extracted `f213845` with `git archive`, dropped in HEAD's `pr43_journeys_r5.rs` (its `m11/m12/m13a/m13b_common` helpers are byte-identical) and ran `-- r5_1 pr43_against`: **8 run, 8 FAILED**, each on its own assertion:
  - the three keyless `--against` rows on exit status or line text (`:143`, `:181`, `:214`);
  - the across-forms row on the new line (`:230`);
  - the four R5-1 rows on the missing `--seeds` (`:946`, `:1054`) and the old header (`:995`, `:1075`).
- At HEAD the whole `pr43_journeys_r5` target passes: 30 passed, 0 failed.
- TRACE rows L4836-4837, L4886-4889 and L4963-4964 name these tests.

## What I ran

- `CARGO_TARGET_DIR=/home/claude/review-target cargo build --locked -p mr-cli` at `00719e5`. I ran the built `mr` (create / export / member --for-spend / verify --against) on the scenarios above, in scratch directory `/home/claude/rv/`.
- Seeds and keys:
  - BIP-39 seeds came from deterministic entropy (SHA-256), with the English wordlist taken from `vendor/bip39`.
  - xpubs and records came from a pure-Python BIP-32 deriver, and BIP-85 children from a Python BIP-85 deriver. `mr create --hot-child` accepted that derived child key at the hot seat.
  - mk1 plates were minted by a small binary over the vendored `mk-codec` (`/home/claude/rv/mkenc`, built offline against `vendor/`).
- `CARGO_TARGET_DIR=/home/claude/review-target cargo test --locked -p mr-cli --test pr43_journeys_r5` at HEAD: 30 passed.
- The RED check at `f213845` in a `git archive` extract under `/home/claude/rv/old`, target `/home/claude/review-target-old`: 8 of 8 failed as described. Both directories were deleted afterwards.
- `gh api` read the toolkit branch head and `45-mr.md` at `a3d3602`.
- No file in `/home/claude/review-imp` or `/home/claude/mnemonic-refugium` was modified.
