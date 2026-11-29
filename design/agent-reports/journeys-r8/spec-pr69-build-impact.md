# Spec PR 69: build impact

- Entry: §4 "Journeys round 8 build: Parts C and D"
- Merge commit: `9e0f0f87`
- Spec text read at: `83010aab`
- Header: **Build impact** (the fix-list thread's build, branch `claude/project-thread-o0042a` at `8dfd13b4`; line numbers at that commit):

## Items

- (1) `mr-codec/src/error.rs` `LetterTypedUnconfirmed` (L1617, its text L1615) drops "or `--word1`" at a seat the card declares `00000000` for and does not key, with a TLV (a field or a second variant); test: such a refusal's remedy without `--word1`, and followed, `--accept-typed-letter @j` minting

- (2) `mr-codec/src/seating.rs` (the line, L5550, and `unverified_keys`, L5168) and `mr-codec/src/kits.rs` `unverified_keys` (L2697) print `"[00000000/<path>]XPUB"` and its gloss, with `--keys`, at such a seat whatever the kit's values, and `mr-codec/src/guard.rs` `unengraved_lines` (L2948 to L2956, L3088) prints §6's line of its own for each such seat a co-signer's or open heir's seed fills, leaving the shared line's `device_record` switch (`kits.rs` `closing_record_needed`, L2778) as it is; tests: the printed line followed by the seed's holder with that record, exit 0, and followed at a kit that gives values and holds no plate, exit 0; on a card with one `00000000` co-signer seat and one co-signer seat with a real fingerprint, each holder following their own line, exit 0

- (3) `mr-cli/src/create/uprun.rs` (L208 to L210) names the `00000000` record at such a seat; `mr-codec/src/plates.rs` `check_satisfies_in` (L1109, its `why` L1119 to L1123) adds the remedy; `mr-cli/src/create.rs` (L2458) skips its warning at a seat the md1 declares `00000000` for; tests: the check's repro followed to issue, no warning

- (4) `uprun.rs` checks every bound seat, the keyed ones too (the `ruled` list, L195, leaves them out of L233 to L241), comparing a keyed seat's binding by the fingerprint it carries only when that is present and not `00000000`, at a seat whose declared fingerprint is not `00000000`, not through `plates.rs` `satisfies` (L1096), which refuses a key with no fingerprint at a seat that declares one, the text carrying the md route (shared with (5)); tests: the check's repro (md re-encoded with `--fingerprint @0=deadbeef`, `--keys "@0=[472e815c/…]"`) refused, and its printed route, run with md 0.20.3, giving an md1 that `upgrade` issues with the same binding; a plate with no origin fingerprint and a `[00000000/…]` record, each bound at a keyed seat, issued; a keyed seat the md1 declares `00000000` for, bound to the co-signer's plate with its real origin fingerprint, issued, the card keeping `00000000`; a record with a mistyped fingerprint refused with the copied-wrong branch

- (5) `mr-codec/src/upgrade.rs` `admit` (L279), the mixed-md1 refusal spec PR 67 item (10) adds, carries the source and the md route, TEMPLATE double-quoted, each XPUB_i filled in from the md1 for the run's network, one `--key` and `--fingerprint` per seat; test: its printed `md encode`, filled in from `md inspect`'s output, run through a shell (`sh -c`), not as an argument vector, with md 0.20.3, on mainnet and on testnet, giving an md1 `upgrade` takes (CI tools)

- (6) `mr-cli/src/verify/parentage.rs` (L368 to L385) runs the comparison for a parent with a passphrase too, with the new text, the pass line (L676 to L691) taking "do not add it …"; `mr-codec/src/kits.rs` (L2330 to L2336) leaves the creator's fingerprint line out when `create/sibling.rs` `hot_parent_lead` (L1510) warned (the line prints the card's `h.parent_fingerprint`, which leaving it out does not change); tests: the review's repro (J2's hot child, seed A with a typo passphrase, the cold sibling) warning and printing "do not add it …", exit 0, the right passphrase passing with "add this line …", and the kit note without the line after an R8-15(a) warning

- (7) none, as built (`guard.rs` `placeholder_text`, L2867)

- (8) none, as built (`kits.rs` `unverified_keys`, L2697; `create.rs` L2941 to L2950)

- (9) to (14) none, as built (`seating.rs` L1844; `mr-cli/src/seat.rs` `untied_refusal`, L791; `mr-cli/src/verify.rs` L722; `mr-codec/src/history.rs` L1313 to L1331; `kits.rs` L3450 to L3453, `mr-cli/src/member.rs` L726 to L730); (15) none, as built (`hot_parent_lead`, L1534 to L1536); (16) `error.rs` `hot_parent_check` (L3599 to L3604) words the flags; test: the pointer followed on an honest card with the flags it names, exit 0; (17) `error.rs` (L3779) the plate in place of "no kit holds …"; test: a `member` run missing the hot seat, followed with the hot seat's mk1 plate from a kit that holds it, handing out; (18) none.

## Manual, FOLLOWUPS, reviews

The toolkit manual `45-mr.md` in lockstep, each when built: the typed-letter remedy and the record at a `00000000` seat (the seat-map line and §6's checklist), `upgrade`'s `00000000` remedies, its keyed-seat fingerprint refusal and mixed-md1 route, the parentage form's passphrase warning and the kit note, and the hot-seat and parent texts (bg002h/mnemonic-toolkit, not checked out here, so not read for this fold). FOLLOWUPS: `mr-jf8-cd-spec-items` is new, listing the build changes above, and so are `mr-jf8-cd-deferred-minors` and `mr-r262-deferred-minors`, listing what item (16) defers; the branch's `mr-jf8-c-spec-pr64-thread-items`, the Part D spec-thread items of `mr-journeys-rerun-fixlist-r8`, `mr-jf8-c-r3-executor-shared-seed` and `mr-jf8-d-r3-nits` are answered here or deferred there, to be closed with that build or carried by the deferral. Reviews `design/agent-reports/REVIEW-mr1-r262.md`: 0 / 5 / 7 / 4, Importants folded but I-5 (deferred with ST-C9); M-1, N-1, N-3 and N-4's `ruled` point folded, the rest in `mr-r262-deferred-minors`; `design/agent-reports/REVIEW-mr1-r263.md`: 0 / 3, folded; `design/agent-reports/REVIEW-mr1-r264.md`: 0 / 0. Reviews r263 and r264 list Critical and Important only (item (18)'s ruling). No wire change.

Each numbered item is tracked by the fix-list thread as an `owed-to-build` FOLLOWUPS line until its GREEN commit.
