# Whole-diff review r1: JF items 12, 15, 16 (`repair`, `member --for-spend`, `upgrade`)

Reviewer: independent adversarial reviewer (Opus 5.5). Branch
`claude/project-thread-o0042a`. Diff under review: RED `bb375b2`, GREEN
`3c1c54d`, docs `47a923f` (E51 items 12, 15, 16, TRACE, FOLLOWUPS) and
toolkit `b165dc6` (`45-mr.md`). Inputs: FIXLIST items 12, 15, 16; reports J3
F4, J5 F3/F4, J7 F3/F5. Normative: `design/SPEC_refugium_mr1.md`.

Method: read the whole diff, the spec lines cited, md-cli's `repair.rs`,
and `m14_regtest.rs`. Built `mr` at `47a923f` in a detached worktree
(`/home/claude/wt/rv-jf12`, removed afterwards) and ran probe tests against
the binary: `member --for-spend` on owner+heir, 2-of-3+heir, 3-of-5+2 heirs
(wsh), owner+heir and `multi_a` (tr), `older()` by blocks and by time, and a
`thresh`; `upgrade` with foreign, other-chain, index 999, index 1000 and
permuted witnesses on 5-, 6- and 7-seat templates (timed), swapped `@i=`
bindings on shared and per-seat paths with and without fingerprints, a
keyless copy as `--sibling` + `--sibling-keys` and as `--bundle-card`;
`repair` on a card, upper case, `--network main`/`signet`, the first, middle
and last chunk alone, a partial set, a reversed set, two single strings and
the md1-residue vector. I also ran the printed `mr verify … --digest`.

## Verdict: RED (0 Critical, 1 Important, 3 Minor, 5 Nit)

## Important

### r1-I-1: migrate-on-spend is withheld from every multisig co-signer, and they are told to sweep the shared wallet "to a wallet of your own"

`crates/mr-codec/src/handout.rs:396-414` (`owner_run`, `MIGRATE_NOT_OWNER`),
`crates/mr-cli/src/member.rs:352-355`.

`owner_run` treats a run as the owner's only when the seeds given can spend
some path of slot 0 today on their own. In any k-of-n with k ≥ 2 **no
single participant's seeds pass**, so every co-signer is classified "not the
owner's". Probe, 2-of-3+heir
`wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),after(1260000))))`, co-signer
seed @1 plus plates @0, @2, @3: exit 0, and stderr ends

> migrate on spend: not printed: the seeds given spend no path of slot 0
> today (an heir's kit never does, §5c), so this run is not the owner's;
> sweep every UTXO with no change, as step (3) says, to a wallet of your own

The 3-of-5+2 heirs co-signer (seed @2), the `tr` `multi_a(2,…)` co-signer
and a co-signer who also holds a hardware plate all get the same line. Only
a run that holds a full quorum (the creator, or a 2-seed run) gets the
advice. This is the main use of the 2-of-3 and 3-of-5 presets.

**Failure scenario.** A 3-of-5 co-signer prepares the epoch-0 spend. The
spec's advice (send the change and the member's other UTXOs to the current
epoch) is withheld, and the tool tells them the run "is not the owner's" and
to sweep every UTXO to a personal wallet. Followed, that builds a PSBT that
moves joint funds out of the multisig. The other co-signers might refuse to
sign it, but the tool would have given the wrong instruction. The UTXOs that
should be migrated are also left behind the old epoch's heir deadline.

**Against the spec.** §7a L11186-11188 is unconditional: "`create` prints
it in its closing checklist and `member --for-spend` prints it on stderr
**on every run**". §7 `member` L10003-10004 agrees: "With `--for-spend` it
prints the migrate-on-spend advice". The test the implementer uses is §5c
L5614-5641, which is a **create-time refusal of a kit declared
`--role heir`**: "So is an heir whose kit **spends today** … the seeds it
lists … satisfy a spending path of slot 0 that is **open** …". It runs one
way only: an heir never passes it. It does not say that a kit that fails it
is an heir. §5c L5587-5589 says "Only the creator holds every seed", so in
the multi-person presets every co-signer kit fails it too. `member` has no
roles (E51 item 15 says "the card records none"). The spec therefore
supports the "every run" reading, and nothing in §5c supports the
substitution.

**Is an erratum warranted?** The underlying problem is real (J3 F4): an
heir told to send change "to the current epoch at the same slot" puts it
back behind the owner's paths. Replacing a normative print with a new
instruction ("sweep … to a wallet of your own"), though, is a **spec change,
and it needs an owner ruling**. It is not a reading. E51 item 15 files it
under "Reading (interpretation, and an erratum …)", and its "Choices for the
owner" do not mention co-signers.

**Fix.** Until the owner rules, keep `MIGRATE_ON_SPEND` on every run, as
§7a says. If a runtime hint is wanted, **add** a conditional line and do not
replace the advice, for example: "if you are an heir spending after the
owner, skip this: sweep with no change to a wallet of your own (step 3)".
Alternatively, use a discriminator that cannot catch co-signers, such as an
explicit `--heir` flag. Seeds that satisfy some path of the member alone
but none of slot 0 today would also work, but that still misses 2-of-2 heir
sets, which then fall back to the spec default. Add rows for a 2-of-3
co-signer and a 3-of-5 co-signer, and put the question to the owner in E51
item 15.

## Minor

### r1-M-1: the path list says "nothing you gave signs it" to a partial signer, and names one alternative as if it were required

`crates/mr-codec/src/handout.rs:326-348` (`spend_path_lines`).

Probes:
- 2-of-3 co-signer @1 gets "path @0, @1, @2: nothing you gave signs it: it
  needs @0". Seed @1 does sign (one of two signatures), and @2 serves as well
  as @0: `min_by_key` returns the first of several equal-size differences.
- 3-of-5 co-signer @2 gets "… it needs @0, @1"; the heir @3 of the 2-of-3
  gets "… it needs @0, @1". Both lists are one arbitrary pick among several.

**Failure scenario.** A co-signer reads that the paths need @0 specifically
and contacts the wrong participant, or concludes that their own key is
useless on this path.

**Fix.** When the signers meet some set partially, write for example "your
seeds give 1 of 2 signatures: it also needs 1 of @0, @2". Name the shortfall
as "k more of {the seats not held}" instead of a single set. Add a 2-of-3
co-signer row.

### r1-M-2: the swapped-bindings remedy is offered where bindings cannot be the cause, and the changed M13b row now pins it

`crates/mr-codec/src/upgrade.rs:653-655`;
`crates/mr-cli/tests/m13b_upgrade_seating.rs:113-117`.

The `(None, Some(_))` arm ("the witness fits these keys bound otherwise: if
`--keys`' `@i=` bindings are mistyped, bind each key as the witnessed
seating does …") fires whenever a permutation fits. When the md1 declares
fingerprints, or the seats have distinct origin paths, a swapped binding is
refused **before** the witness check is reached. Probes: per-seat paths gave
"`@0=record 1`: its key does not satisfy seat @0 (its path is
m/48'/1'/1'/2', …)"; shared path with fingerprints gave "… (the card
declares fingerprint 472e815c for it)". In those cases a permuted witness is
the spec's genuine case: "funded under another seating", and the fix is a
new md1 card (L9625-9637). `m13b_upgrade_witness_seating_refused` uses the
default `oh()`, which has md1 fingerprints and per-seat BIP 48 paths. The
row now asserts the binding advice for exactly that genuine case. The spec
fix survives only as the tail of a conditional, and the spec's own sentence
"`upgrade` works only when the funded seating is the one the rule gives" was
dropped from this row.

**Failure scenario.** The owner follows the advice and rebinds. `upgrade`
then refuses on fingerprint or path, which is a detour before the real fix.

**Fix.** Give the binding remedy only when the bindings could have chosen
the seating: the permuted seats share an origin path and neither carries a
distinguishing declared fingerprint. That is the shape probed as "shared,
no fps", where it is correct. Otherwise keep `NEW_ACCOUNT`. Restore
`m13b_upgrade_witness_seating_refused`'s original remedy text, and keep the
binding remedy on a shared-path, no-fingerprint row.

### r1-M-3: on more than 6 seats, the remedy says no seating derives the address when permutations were never searched (3-of-5+2 heirs preset)

`crates/mr-codec/src/upgrade.rs:643`, `:656-658`.

The permutation search runs only for at most 6 seats
(`WITNESS_SEARCH_SEATS`), and only at the given index and chain.
`funded_elsewhere` searches indexes 0-999 under the **rule's** seating only.
The final arm still states "no seating of the given keys derives this
address at indexes 0 to 999 of either chain". Probe: on the 7-seat
`wsh(or_d(multi(3,@0..@4),and_v(v:multi(2,@5,@6),after(1260000))))` with a
witness funded under the reversed seating at index 5, the output was exactly
that sentence, plus "check `--funded-address`, `--index` and that `--keys`
holds this wallet's keys". It is false (a seating of these keys does derive
it at index 5) and does not mention the binding cause J5 F3 was about.

**Failure scenario.** A 3-of-5+2 heirs owner with a binding typo is told the
keys may be wrong and is sent to the new-account fix.

**Fix.** Say only what was searched, for example "the rule's seating
derives this address at no index 0-999 of either chain; other seatings
(more than 6 seats) were not searched: check `--keys`' `@i=` bindings,
`--funded-address` and `--index`; if they are right, …". The same
over-claim already sits in the `witnessed` field ("no seating of the given
keys") when n > 6. That predates this diff, but the new text repeats it.
Add a 7-seat row.

## Nits

- **r1-N-1** (`crates/mr-cli/src/repair.rs:26-30`; E51 item 12). Keeping
  exit 5 for a *corrected* non-card is right: the spec vector L4044-4048
  pins it, and md-cli's `repair.rs` makes the same single-string exception
  (its module doc, lines 22-24). md repair's general route, though, exits 2
  when a clean string does not decode (its lines 100, 164: "Never the
  success path's `any_correction ? 5 : 0`"). mr exits **0** for the clean
  valid vector and for a clean lone chunk. The spec does not pin that case
  ("exits 0 when nothing was corrected"), but it does say "as `md repair`
  does". E51's owner choice talks only about the corrected vector. Name the
  clean case there too.
- **r1-N-2** (`upgrade.rs:624`). The new `--witness-md1` "another template"
  remedy ("is another wallet's md1 card: give a keyed md1 card of this
  wallet") has no row; no test reaches that text.
- **r1-N-3** (`handout.rs:239`). The "key @i alone spends" filter under
  `--for-spend` departs from §7 `member` L9997-10002 ("for every seat that
  alone spends on a signer path"). E51 item 15 lists it as a reading. Label
  it an erratum beside migrate-on-spend, so the owner sees both spec changes
  together.
- **r1-N-4** (`create/sibling.rs:950`). "… but no xpubs" is also printed for
  a *partially* keyed copy (`keyless_copy` needs only one unknown seat).
  Write "but not every seat's xpub".
- **r1-N-5** (`upgrade.rs:653`, `funded_elsewhere`). It runs its 2,000
  renderings even when a permutation already explains the witness, and
  checks `(!change, index)` twice. Measured cost at `opt-level = 2`:
  1.1-2.5 s per refusal on 5-7 seats, so this is acceptable. The TRACE gate
  note also records `cargo test --workspace` where CLAUDE.md asks for
  `cargo nextest run --locked`.

## Checked and sound

- **Item 12.**
  - The exit codes match the spec vector: the vector exits 5 with "the
    corrected string passes the checksum but is not a card (…)".
  - The card check prints only public data: the set id, the digest, the
    strings stdout already carries, and `public_text` of the refusal.
  - The next-step command is plain `[a-z0-9]` words and capitals, so it runs
    unchanged in bash, zsh, dash and fish.
  - Run with the real digest, `mr verify <card> --network testnet|main|signet
    --digest D` exits 0, including upper case and a reversed chunk set.
  - The lone-chunk text was checked on chunk 0 ("1-8"), chunk 1 ("0, 2-8")
    and chunk 8 ("0-7"). `decode_strings` guarantees count ≥ 2 and index <
    count, so the list of missing chunks is never empty.
  - An unchanged card gets the next step without "then engrave".
  - A partial set exits 2 with the missing chunk named.
- **Item 15.**
  - Paths, dates and relative locks are correct on owner+heir, 2-of-3+heir,
    3-of-5+2 heirs (wsh), and tr owner+heir and `multi_a`.
  - `older(52560)` reads "then 328 days after each UTXO confirms" (540 s a
    block, E33). `older(4194400)` (96 × 512 s) reads "13 hours".
  - "alone spends" names only held keys. A plate beside seeds counts as
    nothing, as the reading says. A plates-only run still gets every line.
  - `m11_golden` snapshots only gained lines. `m14_regtest.rs`'s
    `recipe_value` matches `"  the {path} path: "`, which the new
    `"  path @i: "` lines do not collide with, and no Core row asserts the
    changed texts.
- **Item 16.**
  - `--change`, `--index` and both together fire only on the rule's seating.
    Index 999 is found and index 1000 is not.
  - A foreign address keeps the spec's fix.
  - `keyless_copy` needs the same template id, the same origin paths, and
    every fingerprint real and equal. Same master fingerprint plus same path
    means the same key, so a genuine other wallet on these keys has another
    template id and is still refused with L9824-9827's text.
  - The `--sibling-keys` remedy works: the copy is set aside and the run
    exits 0. The `--bundle-card` wording names its flag.
  - Adding the `UpgradeWitnessMismatch::fix` field is complete: the
    `m9_guard` fixture and the single constructor site are updated.
- **Docs.**
  - The E51 spec line citations were checked: L4028, L4045, L4060, L9610,
    L9636, L9973, L9999, L11188.
  - The manual's text matches the binary. It also carries I-1's co-signer
    gap and needs the same fix.
