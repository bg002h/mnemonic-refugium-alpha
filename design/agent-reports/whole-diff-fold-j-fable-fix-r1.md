fable-fix r1: 0C/1I/1M/0N

# Fold J Fable fix (create I-1), fold-only review r1

Reviewer: Opus, medium. Scope: mr `git diff cae95c26 d1eda94e`, toolkit
`git diff 21011a9a 897a1ce5`. Binary `target/debug/mr` = `mr 0.1.0-dev
(d1eda94e)`. Probes ran from a throwaway test file (`tests/zz_probe.rs`,
listed in `all.rs`), deleted afterwards; nothing of it is committed.

Answer to the brief's question: on every `create` chain shape probed, the
fix closes I-1 (usage exit 2 without the flag, AT90 exit 1 with it, AT15
once the predecessor is given). It breaks one printed command: AT47 in
`mr lost-or-stolen` (I-1 below).

## Probe table

| # | Probe | Result |
| --- | --- | --- |
| 1 | `lost-or-stolen` HN1 alone (`ms1@1 --held @0`), HN not given | exit 0; AT47 prints `mr create --supersedes <HN1> --no-other-addenda --no-other-retired-cards --network testnet --replace @1 …` with no `--card <HN>`; run as printed: exit 1, AT90. **I-1** |
| 2 | `lost-or-stolen` RD alone (room successor of N, @2 dropped) | exit 0; same shape of command, no `--card N`. **I-1** |
| 3 | `lost-or-stolen` RD + N | command holds `--card N … --no-other-retired-cards`. PASS |
| 4 | Retired addendum left out: N, A (adds @3 G); R room successor of N with `--card A` keeping @0..@2; addendum of R re-adding @3 with G r0, `--card N --no-other-retired-cards`, A not given | exit 0; the addendum's @3 key is A's @3 key (G, m/270028'/1'/3'). The documented residual (step 4b: "A retired addendum left out cannot be seen: `--no-other-retired-cards` attests it"). User-typed false attestation; see Q1 below |
| 5 | Same with `--card A` | exit 1, AT15 names A. PASS |
| 6 | `lost-or-stolen` R + N, A not given | AT47 prints `--card N --no-other-retired-cards` (false: A is retired and not given). See Q1 |
| 7 | Addendum of an addendum of RD: RDA2 with `--card RDA`, N not given, no flag | exit 2, step 4b usage text. PASS |
| 8 | Same with the flag | exit 1, AT90 (RD replaced N). PASS |
| 9 | Same with `--card N` and F (N's dropped letter) at @3 | exit 1, AT15 names N. PASS |
| 10 | Room successor of RD (with `--card RDA`) adding @3 with F, N not given | exit 1, AT90. PASS |
| 11 | Successor of a successor; room successor of RD adding a seat | covered by `fjf_create_every_predecessor_given` / `fjf_create_dropped_seat_readded_refused` (settled) |
| 12 | Addendum on a first-card chain with the flag | same card as without (settled row `fjf_create_flag_no_other_retired_cards`); without it unchanged (suite green) |

## Important

### I-1 [build + spec defect; introduced by this fix] AT47 prints `--no-other-retired-cards` without the retired cards, so its command fails as printed

`mr lost-or-stolen` takes the chain's other cards as optional `--card`
and never requires the retired ones. `succ.rs` sets
`no_other_retired_cards: matches!(live.header.link, Some(CardLink::Successor { .. }))`
whatever cards were given, and the spec's composition rule says the same.
So when the live base card is a successor and its predecessor is not
given, AT47 prints a command that step 4b refuses (AT90, exit 1). Before
the fix the same command ran exit 0. The likelihood test does not apply:
a printed command fails as printed (condition 2). The path is common: a
holder runs `lost-or-stolen` on the live card alone.

Executed (probe 1; HN, HN1 the `fj1_common` fixtures):

```
mr lost-or-stolen <HN1 strings> ms1@1 --held @0 --network testnet --height 1000000 --time 1900000000
exit 0
…
seat @1: fresh letter A: choose word 1 from A's words (abandon … avocado), and dice or pills for the rest
…
then run this, …: `mr create --supersedes "<HN1 strings>" --no-other-addenda --no-other-retired-cards --network testnet --replace @1 --keys @1=KEY --word1 @1=WORD1 …` …
```

That command's words as printed (AT90 is step 4b, before any key or seed
is read, so filling KEY/WORD1/"…" does not change the result):

```
exit 1
mr: card ed37cca53cc4a300 replaced card 8c0ee14407a62551, which is not given: give card 8c0ee14407a62551 with `--card`, and each addendum of it; `--no-other-retired-cards` says every retired card of this chain is given
```

The same happens on RD alone (probe 2). A second effect: AT47's fresh
letters and AT76 rounds are computed over the cards given, so with the
predecessor missing it can name a letter the retired card holds. The
holder then makes and engraves a seed that AT15 later refuses. That is
the same root cause as create I-1. The fix below removes it too.

Fix (minimal: AT47 refuses to print the command, as its other no-command
forms do):

Spec §5f *AT47*, *When no command can be printed*:

- old: `successor's command", and nothing else (review r1 I-4).`
- new: `successor's command", and nothing else (review r1 I-4). When the live base card is a successor and, following the predecessor links from it, a card names a predecessor no card given is (plan-owned erratum, fold J Fable fix r1 I-1; §5d step 4b, AT90), AT47 prints "next:" and then "card <d> replaced card <p>, which is not given: give card <p>, each addendum of it and every other card of this set with \`--card\`, and run again for the successor's command", <d> that card, <p> the predecessor digest it names, and nothing else.`

Spec §5d composition rule, <card strings> and <chain flags>:

- old: `When the cards given do not name one live base card, the row prints no command; it prints AT12's not-linked text or AT7 in its place.`
- new: `When the cards given do not name one live base card, the row prints no command; it prints AT12's not-linked text or AT7 in its place. When a predecessor of the live base card is not given (§5d step 4b), the row prints no command (AT47: §5f *When no command can be printed*).`

Build, `crates/mr-codec/src/lost_text.rs` (after `at47_addendum_alone`):

```rust
/// §5f *AT47*, *When no command can be printed*: card `d` on the live
/// base card's predecessor links names predecessor `p`, not given
/// (fold J Fable fix r1 I-1).
pub fn at47_retired_missing(d: &str, p: &str) -> String {
    format!(
        "card {d} replaced card {p}, which is not given: give card {p}, each addendum of it and every other card of this set with `--card`, and run again for the successor's command"
    )
}
```

Build, `crates/mr-cli/src/lost_or_stolen/succ.rs`, in `at47`:

- old: `    let input = run.input();
    let cards = &run.cards;
    let live = &cards[base];`
- new: `    let cards = &run.cards;
    let mut i = base;
    for _ in 0..cards.len() {
        let Some(CardLink::Successor { pred_digest, .. }) = cards[i].header.link else {
            break;
        };
        match run.chain.link_of(i) {
            Some(j) => i = j,
            None => {
                out.push(lost_text::at47_retired_missing(
                    &cards[i].digest().to_hex(),
                    &bitcoin::hex::DisplayHex::to_lower_hex_string(&pred_digest[..]),
                ));
                return;
            }
        }
    }
    let input = run.input();
    let live = &cards[base];`

TRACE row (new, slice FJF): `fjf_at47_retired_missing` — `los_on(&[&hn1], "ms1@1 --held @0")`:
exit 0; after "next:" exactly one line, the text above with
<d> = HN1's digest, <p> = HN's; no "mr create" on stdout; then
`los_on(&[&hn1, &hn], …)` prints the command with `--card <HN>` and it
runs past step 4b. The existing `fj3_at47_*` rows that give a successor
live card give its predecessor (e.g. `fj3_at47_chain_flags`), so they
keep passing. Manual: the `lost-or-stolen` chapter's AT47
no-command list gains the same sentence, in lockstep.

## Minor

### M-1 Re-mint notes printed by the master build before this fix now fail exit 2

Kits made by master since PR #100 (cae95c26), for a card whose live base
card is a successor, list the re-mint inputs without
`--no-other-retired-cards`. Re-minting from that list is now refused as
usage, exit 2, with the step 4b text, which names the flag and the cards
to add. The refusal fails closed. Conditions: (a) a kit made with the
pre-fix master build in that window; (b) on a chain with a successor
live base card. Pre-v1, test seeds are signet only, and no real holder
has such a kit. No fix. A release-notes line can cover it if wanted.

## Brief Q1: can a printed command attest falsely and reproduce I-1?

Yes, it can attest falsely, but following it literally cannot reproduce
the key reuse. AT47 (probe 6) derives `--no-other-retired-cards` from
the cards given, as it derives `--no-other-addenda`, so a run without a
retired addendum prints a false attestation that the holder never typed.
Re-mint lines, kit sheets and AT18/AT21 copy a `create` run that had
already passed step 4b, so they inherit the holder's own attestation.
Key reuse needs a dropped seat re-added with the old seed, and no
printed command adds a seat with a named old seed: AT47 only replaces
seats, with new seeds. The literal worst case is AT47 picking a fresh
letter that only the omitted retired addendum names. That gives a new
seed and a plate-letter collision, not key reuse. It existed before the
fix and has the same shape as the `--no-other-addenda` precedent, so it
is no worse. The user-typed false attestation does reproduce the key
reuse (probe 4, exit 0). That is the residual step 4b documents. No
minimal fix exists without carrying dropped seats on the successor (the
create I-1 report's second option). Not graded.

## Brief Q2, Q3

Q2: all three unprobed shapes refuse correctly (probes 7 to 10). Q3:
first-card chains are unchanged (probe 12, suite green). Previously
printed re-mint commands are M-1. No other ordinary path changed exit
code in the probes.
