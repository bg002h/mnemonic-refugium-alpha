r1 s2: 0C/1I/2M/1N

# Whole-diff review, fold J2 build r1, slice s2 (first card and roots)

Reviewer: Opus, effort high. Scope: step F (08489d5b), i.e.
`crates/mr-cli/src/{create.rs, create/rootrun.rs, create/sibling.rs,
upgrade.rs}`, F's share of `create/chainrun.rs` (`RootMade`, `root_made`,
`later_seat_map`, `RunLetters::by_map`, the moved key/seed reads), F's
`chain_text.rs` section, and F's rows. I read the code at d5a511bd where
later steps touch the same functions. `create/hotrun.rs` has no F change
(C and N touch it). Mutations and probes ran in a detached worktree at
e3cfae17 (`/scratch/code/shibboleth/review-j2-s2`, its own `target/`,
now removed). Nothing in the build worktree was edited except this file.

## Verdict

No run in this slice prints a wrong card, seat, binding or address, and
no printed command fails. Step 1's order, T25/AT23, the two new flags,
T10, AT26, AT87c/AT26b, root-made seats and `--seat-map` on later cards
all behave as the spec says in every case I ran. One Important: a test
gap. T10's chain-card leg, the leg the spec names as T10's purpose, can
be deleted and the whole suite still passes.

## Important

### I-1 [build] T10's chain-card leg is unpinned. Deleting it leaves the whole suite green.

- **Where:** `rootrun::t10` (`crates/mr-cli/src/create/rootrun.rs`,
  `chain.iter().copied()` feeding `cards`). The row set is TRACE's one
  T10 row, `fj2_t10_old_root_on_sibling`, which covers only `--sibling`.
- **Spec:** §5e *T10*: "any card the run is given (`--addendum-to`,
  `--supersedes`, `--card`, `--sibling` and `--bundle-card` …)"; "It
  catches the usual false attestation: the old root given again on a set
  whose cards are given". §5e *Roots on a later card*: "The same old root
  is never given again … T10 (below) refuses it whenever a card it made a
  seat of is given."
- **Measured, at head (correct today):** an old root given again on a
  successor, with a false `--root-letters`. The command was `create
  --supersedes <RN> --card <RA> --root - --root-first-card --root-letters
  G --seat-map B,D,K --replace @2 --word1 @2=<K1> --keys @0=FX1.B0r0
  @1=FX1.D1r0 @2=K2r1 --role alice=creator:B,D --role bob=heir:D --role
  gina=cosigner:K --network testnet --no-other-cards-on-these-paths
  <tip>`, with stdin FX1. It exits 1, and stderr's one `mr: ` line is
  "mr: root 1 made seat @0 of set d2598dfe59bb59b9: a root makes seeds
  only at its first card; give that seat's key from its signer, or use a
  new root".
- **Mutation:** I changed `cards` to drop the chain cards
  (`.filter(|_| false)` after `chain.iter().copied()`). Full `cargo
  nextest run --locked --workspace`: 4018 passed, 0 failed. Under that
  mutation the probe above passes T10 and goes on to the guardrails. It
  stopped only at the `--hot-cold-seed` refusal, so with that flag added
  it would build a card that reuses the old root's seeds. Neither T5
  (N's T5 over the chain compares the root's own fingerprint, not its
  children's) nor any other check catches it.
- **Why I, not M:** this is a funds-safety refusal. A departed or stolen
  holder's seed would stay a key to the "new" set. The one row for this
  rule cannot fail when the spec's main case breaks. The code is right
  today, so this is a missing test, not wrong output.
- **Fix:** add a leg to `fj2_t10_old_root_on_sibling`, or a new FJ2 row
  `fj2_t10_old_root_on_chain_card`, with TRACE text for it. Run the
  command above (fixtures `rn()`, `ra(&rn)`, `fxkey(FX_1,'B',0,0)`,
  `fxkey(FX_1,'D',1,0)`, `key('K',2,1)`, `word1('K',2)`, stdin
  `fx_stdin(FX_1)`). Expect exit 1, with stderr's `mr: ` lines exactly
  `["mr: root 1 made seat @0 of set <RN.set_id>: a root makes seeds only
  at its first card; give that seat's key from its signer, or use a new
  root"]` and no `card digest:` on stdout. The mutation above then fails
  it.

## Minor

- **M-1 [build] The `--sibling-keys` leg of T10 is unpinned.**
  Removing the key loop in `t10` (mutation M2) leaves the suite green.
  Probe at head: a first card with no Fingerprints TLV holding FX1.B at
  @0, made with `--no-fingerprints --accept-typed-letter @0 @1`, given to
  RN's command as `--sibling <it> --sibling-keys <FX1.B0r0>`. It exits 1
  with "mr: root 1 made seat @0 of key record: …", which is correct.
  Under M2 the same run is refused instead by the sibling collision test.
  That fails closed in this probe, but only because the paths coincide.
  Suggest one more leg in the I-1 row. T10's "first match" order across
  several matches is also unpinned (code read correct: chain cards, then
  every `--sibling`, then every `--bundle-card`, then keys in command-line
  order).
- **M-2 [build] No row checks that a later card's `--seat-map` letter
  must agree with `--word1` or `--seeds`.** Spec: "they must agree as
  today". At head, J1's S with `--seat-map B,C,K` (`--word1 @2` gives H)
  exits 1 with "seat 2: `--word1 @2` gives letter H, but `--seat-map`
  gives letter K; …". A with `B,C,F,K` refuses the same way. S, A, RBR
  and RNR with their `--word1` removed and the map as the only letter
  source exit 0, and S, A and RBR make byte-identical cards. Mutations M3
  (`of_seat` ignores `by_map`) and M7 (the addendum's `new_letters` empty
  again) together leave the suite green. Under them, S with `B,C,K`
  exits 0 and silently ignores the map. The card is still the one the
  seeds give, so nothing is wrong today. `fj2_seat_map_later_card_accepted`
  checks only the case where the letters agree. Suggest adding the
  disagreement leg to it.

## Nit

- **N-1 [build]** Two step-1 orders are unpinned: T16 before the
  `--root-letters` refusal, both usage refusals (measured: `--supersedes
  --root - --root-first-card` with neither flag gives T16), and AT87c's
  "lowest letter" when several are missing. Both are read correct in the
  code.

## Mandatory checks

**1. Create-input table.** This slice prints no whole command. These are
the flag fragments it prints, each checked against `mr create --help` at
`target/debug/mr`:

| Text | Flags | In clap | Run |
|---|---|---|---|
| AT23 | `mr create --addendum-to`; `--supersedes --root - --root-first-card --replace …` | all present | `--root-first-card` added as advised: RN and RBR exit 0 (rows) |
| ROOT_LETTERS_NEEDED | `--root-letters` | `--root-letters <L,…>` | RBR/RNR with it: exit 0 |
| AT87c | `--card`, leave `<L>` out | present | RSA with `--card RN`, and with `B` alone: exit 0 (row) |
| kept-seat refusal | "give `<L>` there" | `--seat-map` | HN carry-over with `B,H,J` (the advised letter) passes the map and reaches the key check; `B,H,K` is refused |
| AT26b | "run `create` again with every letter" | n/a | — |

**2. Case table.**

| Input | Output (spec) | Measured |
|---|---|---|
| `--root -`, no `--addendum-to`, no `--root-first-card` | T25 AT23, usage 2, nothing read | RN, two roots ("roots 1 and 2"), S (row); RB successor: AT23 |
| `--root-first-card` without `--root` | clap missing-requirement, 2 | row |
| `--root-letters` without a later-card flag | clap, 2 | row |
| `--root-letters A`, `B,Q`, `B,`, `BD`, `""` | parser refusal, 2 | each: "invalid value for '--root-letters <L,…>' at position 6 (not echoed): give root letters B to P, comma-separated" |
| `--supersedes --root -`, no `--seat-map` | T16 (before the `--root-letters` refusal) | T16 |
| `--supersedes --root -`, no `--root-letters` | ROOT_LETTERS_NEEDED, 2 | row |
| `--supersedes --root - --no-fingerprints` | T2, exit 1, step 1 | T2 |
| `--addendum-to --root -` | none of T25, T16, T2; AT21 at step 7 | rows (s3) |
| root child is a seat on `--sibling`, the chain, or `--sibling-keys` | AT25 | all three refused (I-1, M-1) |
| own `--keys`/`--seeds` hold a root child | T20c / SeatMapDisagreesSeed, never AT25 | rows |
| later-card `--seat-map`, kept seat with another letter | kept-seat refusal, 1 | rows; HN carry-over kept `@2`: `B,H,K` refused naming J |
| `hot` on an addendum | usage refusal | row |
| successor `@<h>` replaced: `hot`, the new child's letter, another letter | search / accepted / held to the child | HN1: `B,D,hot` and `B,D,F` make HN1's card; `B,D,J` and `B,D,K` are refused, "child 24/1 … has letter F" |
| `--seat-map` disagrees with `--word1` | refused at step 10 | M-2 |
| `--seat-map` as the only letter source | accepted | S, A, RBR, RNR exit 0 |
| AT26 | after each root's "has now made" line | rows; the guard checks once per root, two-root journey j3b included |

**3. Advice lens.** I followed AT23, ROOT_LETTERS_NEEDED, AT87c (both
branches), the kept-seat refusal and AT25 literally. None leads to a
wrong card, a wrong seat binding or an unrunnable command. AT25's "give
that seat's key from its signer" drops `--root` for ordinary keys, and
"use a new root" leads into the AT22 rule.

**4. False-PASS hunt.** Each mutation ran the full suite:
- M1 (T10 drops chain cards): survives. This is I-1.
- M2 (T10 drops `--sibling-keys`): survives. This is M-1.
- M3 + M7 (later-card map not a letter source): survive. This is M-2.
- M4 (`root_made` drops the hot-seat clause): killed by
  `fj2_at21_hot_parent_root_made` and
  `fj2_at80_new_root_lacks_hot_parent`.

By reading, these rows can each fail: `fj2_t25_*`,
`fj2_flag_root_first_card_needs_root`, `fj2_at24_help_text`,
`fj2_flag_root_letters_help`,
`fj2_flag_root_letters_required_with_new_root`, `fj2_t10_own_*`,
`fj2_seat_map_kept_seat_refused`, `fj2_seat_map_hot_on_addendum` and
`fj2_at26_report_line`. Each asserts exact text or an exact exit code,
on an input that reaches the check.

**5. External facts.** T10 compares BIP-32 master fingerprints
(`Seed::master_fingerprint`) of each child, built with the root's
passphrase, against the Fingerprints TLV entries and record
fingerprints. `00000000` and absent entries are skipped
(`sibling::real`). `Network` `Display` prints "main", "testnet",
"signet" and "regtest", as AT23 and AT26 require.

**Regressions.** `rootrun::usage` moved from `run_numbered` to
`create::run` (step 1). On master nothing printed to stdout before it in
a `create` run, so a first card's report order is unchanged. The guard's
base capture confirms it: `fj2_root_outputs_gain_only_j2_lines` differs
from master only by AT26, AT31, the later-card line and the heir check.
`upgrade` never called the root checks with a root, and its literal
gains the two false/None fields. In `addendum()` and `successor()` the
keys and seeds are now read after `later_seat_map`. The only refusal
moved ahead of them is the map's own, as the spec orders.
