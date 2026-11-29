# Section T report: toolkit manual `mr` chapter, mr-batch-2 (spec §12 Build impact (13))

- Toolkit worktree `/scratch/code/shibboleth/mt-b2-sec-t`, local branch `author/mr-batch-2-manual` (not pushed), commit `2f776879` on `c6563779`. One file: `docs/manual/src/40-cli-reference/45-mr.md` (+60 −20).
- mr built from `e005fd1a` (GREEN C), `mr 0.1.0-dev (e005fd1a)`, at `/scratch/cache/batch2-sec-t-target/debug/mr`; old texts from `53b68195` (D) build and `git diff 53b68195 e005fd1a -- crates/*/src`.
- `ci/doc-flag-lint.test.sh` unchanged: `mr --help` differs from D's only inside the step-3 procedure and the co-signer page, its last line is unchanged; no verb's `--help` changed (all 9 verbs compared). No flag changes.

## Passages changed (9)

1. `### If a seat's key is in doubt` (item 6): the ```text copy replaced by `mr procedure if-a-seat-s-key-is-in-doubt` (equal to `mr --help`'s copy, checked). Old lines "TEMPLATE the template `md inspect MD1_STRINGS` prints with each / `@i` followed by its origin path without `m/`" → "NETWORK `mainnet`, `testnet`, `signet` or `regtest` (md's names: / md refuses `mr`'s `main`), TEMPLATE the template / `md inspect MD1_STRINGS` prints with each `@i` followed by its / origin path without `m/`".
2. `### For a co-signer` page (item 5, AT53): replaced by `mr procedure for-a-co-signer`: "with every card in your kit as `--card` (… a chunked card's strings together)" → the AT53 exceptions text ("with every mr1 card in your kit as `--card` except one a move marked … never an md1 card)"); "THEIR_KIT_MK1_PLATES your kit's mk1 plates and those that came with" → "…your kit's mk1 plates, except those a move marked "old …: keep until …" and those kept with a card left out above, and those that came with".
3. `mr create`, the order of a move step (2) (item 1): "and run `mr verify MR1_CARD --network <net> --digest <d>` and `mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at each kit, THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give" → `sibling.rs`'s new text with {v}=`mr verify MR1_CARD --network <net>`, {digest}=`<d>`.
4. `mr create`, closing-checklist prose (item 2, "seat map unverified"): after "A typed letter held only by such heirs names the seat-line check" added "; one held by an open holder's kit (…) and by such heirs keeps its command and ends ``; heir <name>, whose card is sealed or with an executor, checks this seat instead with the seat-key lines their kit notes give`` (for two or more, ``; heirs <names>, whose cards are sealed or with an executor, check this seat instead …``, the names in `--role` order, ``heirs carol and erin``)." (the chapter quoted no form of this line before; added as the new clause).
5. `mr create`, coin-type paragraph (item 8): "the refusal leads ``every key is at its seat's path on a test network: rerun with …``" → the full test-network lead of `plates::create_coin_lead` ending "…; if not, export each key again at the seat's path this line names for it; …", plus the mainnet form in parentheses. The Conventions "Network" row's ``every key is at its seat's path on mainnet: …`` is still a true prefix: left. The `--hot-key` record text (B2-MD1) is not quoted anywhere in the chapter.
6. `mr upgrade`, KEY at a `00000000` seat (item 7): ``its mk1 plate or the record its signer exports at m/48'/1'/1'/2', written `[00000000/48'/1'/1'/2']XPUB` with 00000000 in place of its fingerprint, as the md1 declares`` → ``its mk1 plate minted with `--origin-fingerprint 00000000`, or the record `[00000000/48'/1'/1'/2']XPUB`, XPUB the xpub its signer exports at m/48'/1'/1'/2' or its mk1 plate carries, written with 00000000 in place of its fingerprint, as the md1 declares``.
7. `mr upgrade`, witness remedies (item 9): after "since the wallet was funded under another seating." added a sentence: with a seat's key from `--keys`, a `--witness-md1`/`--witness-descriptor` remedy reads ``check that `--keys` holds this wallet's keys (an export made without the wallet's passphrase, or with a wrong one, is another key: see "If a seat's key is in doubt" in `mr --help`); if it does, `upgrade` works only when … (§4)``, and past the searched seats ``other seatings of these keys were not searched (more than 6 seats): check that `--keys` holds this wallet's keys (…) and its `@i=` bindings; if they are right, …``. The existing texts (still printed when no key came from `--keys`) kept.
8. `mr create` *Heir card modes*, NOFP note (item 12): "who mints the card again with the right `--seat-map` and replaces it in every kit;" → "who mints this set's cards again in order from its first card, with the right letter in `--seat-map` and in its holder's `--role`, each later card from its own inputs with the cards minted before it in place of the old ones, and replaces every card in every kit with its new digest line (the set id, plates and seat checks stay the same);".
9. `## Later cards (fold J, slice J1)`, AT4 block (item 4, with plan-owned r3 I-1): the ```text AT4 line replaced by `chain_text::at4`'s format string rendered with the chapter's placeholders (`<card strings>`, `<net>`, `--shape <k> `, `<d>`, `<hot path>`, `<chain cards>`, `<FP_SEATS>`): method checked by rendering D's source the same way, which equals the old chapter line exactly; the new rendering equals spec §5d AT4 (lines 21608-21645 joined) exactly. The note under it gains: "the passphrase clause, from "a seed with a passphrase", is printed on every shape, its hot-seat parts included. `<FP_SEATS>` is the new card's seats whose Fingerprints entry is a fingerprint other than `00000000`, in order (`@0`, `@0 and @2`, `@0, @1 and @2`), or `none`."

Total: 9 passages (items 1, 2, 4, 5, 6, 7, 8, 9, 12).

Not quoted in the chapter (grepped for each old text; nothing to change): the orders of an addition and of a successor step 2 (item 3; the J1 section quotes neither, the pages that name them equal `mr procedure`), AT53 outside the co-signer page (the kit-notes line only points to it), AT81 (item 11; the chapter's AT81-like line at J2 is a different text), the row-paths line (item 10), the `--hot-key` record text (B2-MD1).

Every new quoted segment was checked present in e005fd1a's `crates/mr-codec/src` (string continuations joined): 13 of 13 found. Printed remedies: all are mr's own texts; no new command line of my own.

## CI checks (logs in `/scratch/cache/batch2-sec-t-gate/`)

As W-14 stage 1 step 8, with MRB the e005fd1a mr, CLIS `/scratch/cache/w14s1-sec-t-clis/bin` (md 0.20.3, ms 0.20.1, mk 0.13.0 = manual.yml's pins), mnemonic built from the worktree (`mnemonic-build exit 0`):
- flags diff, 14 verbs: no `<` line, `flags-checked`
- pages: `pages: 26 checked, 0 differ`; step-3 block equal to `mr --help` and to `mr procedure if-a-seat-s-key-is-in-doubt`
- manual-mr lint (mr ci.yml's `manual-mr`): `manual-mr exit 0`, `0` (MR_BIN not skipped), `[lint] OK`
- `guard-test exit 0`
- `audit exit 0`: `[lint] OK`, `[verify-examples] OK (62 transcripts pass)`, `OK anchor-check: 9 danglers in current run match baseline (no new, no shrunk)`
- doc-flag-lint mutation test: `flag-lint-test exit 0`, `15 passed, 0 failed`
- `pdf exit 0`, `html exit 0`
- `git status --short` before commit: ` M docs/manual/src/40-cli-reference/45-mr.md` only

## STOPs

None.

## Scratch

mr worktrees `/scratch/code/shibboleth/mr-b2-sec-t` (e005fd1a) and `/scratch/code/shibboleth/mr-b2-sec-t-old` (53b68195, for the old texts), both detached; targets `/scratch/cache/batch2-sec-t-target`, `/scratch/cache/batch2-sec-t-old-target`, `/scratch/cache/batch2-sec-t-mt-target`; scripts `/scratch/cache/batch2-sec-t-{pages,help,at4,repl}.py` and `batch2-sec-t-edits.json` (the prose edits, re-applicable).
