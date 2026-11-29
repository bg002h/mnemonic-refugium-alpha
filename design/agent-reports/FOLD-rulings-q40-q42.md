# Fold: owner rulings on Q40, Q41 and Q42 (2026-10-04)

Rulings:
- Q40: Brian tapped "Accept both" on the spec thread's decision card (14:43 UTC).
- Q41 and Q42: Brian typed "I accept your picks" (14:47 UTC). The reply he answered offered Q41 "Keep A" (recommended), with the 13-in-16 figure, or "Move to B". It offered Q42 "Add a fee-rate placeholder" (recommended) or "Add a note only". Q42's lead-command half was not asked.

## r94 dispositions (0 / 1 / 5 / 6)

- I-1: fixed. Q40 is built on the build branch at `8617ef9` (`plates.rs` `card_stubs`, checked); the status entry and Q40 now say so, and note that the build's doc comment still says *default*.
- M-1: fixed. Only the printed `sendall` `fee_rate` is the owner's; the prose `walletcreatefundedpsbt` route's `fee_rate` is marked *default*.
- M-2: partly. The 13-in-16 figure was in the reply Brian answered, so "shown" stands; the text now says so explicitly.
- M-3: fixed. The new status entry names the older wording it supersedes.
- M-4: fixed. Q42's body is in the past tense for the pre-ruling state.
- M-5: fixed. The general spend recipe's step (3) and its `sendall` sentence name `fee_rate` (*default*).
- N-1, N-2, N-3, N-4, N-5: fixed (one blank line, review-state header, reflow, "cost" repeated once, UTC already on the new times; older times left as recorded).
- N-6: kept. The fee rate is now ruled, so the M15 signet check for it is no longer needed.

## r95 dispositions (0 / 0 / 1 / 5)

- M-1: fixed. The two-stub message is built at `8617ef9` (`CardStubs::shown`); §2, Q40 and the status entry say so, and the status entry names the E50-E52 Build impact (3) and journeys r3 Build impact (2) as closed by it.
- N-1: fixed. The header says "folded or dispositioned" and names this file.
- N-2: fixed (the 88-column line rewrapped; the ragged lines in Q41 and Q42 joined). The §5c ragged line was rewritten with N-3.
- N-3: fixed. The §5c parenthetical names the owner as the subject.
- N-4: fixed. The regtest sentence is restored, and a separate clause says `sendall` takes a `fee_rate` (*default*).
- N-5: fixed. The prose parenthetical lists `"fee_rate"`, and the clause has its verbs.

## r96 dispositions (0 / 0 / 0 / 2)

- N-1 (two 73-column lines) and N-2 (short ragged lines): kept. They are layout only, and the spec already has hundreds of lines over 72 columns. The status header records the counts.
