# Fold: journeys round 3 spec items (2026-10-04)

Source: /mnt/project-files/journeys/FIXLIST-r3.md "Spec items" and reports-r3 J1, J4, J5, J6 (build ac7faa4), relayed by the project coordinator.

- (a) R3-6: §7 `export` restore lines, one per purpose; a child entry names the BIP-85 child's words or the BIP-85 path.
- (b) R2-X4: on a keyed card, the stub check also accepts the template id; the printed stub stays the `WalletPolicyId` (§2, §7 `upgrade`, §9 Q40, which is open for the owner's confirmation). The rotation draft gets a split note.
- (c) §5/§6/§3: `upgrade` no longer runs the open, reorder, far-lock and lock-up window tests at epoch 0 on rows of slot 1 and up.
- (d) §7 `member` prints the Coldcard line on stderr.
- (e) §7 `address` migrating line: one filled-in `mr current` command per qualifying row, replacing `<it>`.

Reviews: r84 (0/3/5/5), r85 (0/0/4/6), r86 (0/0/1/4), r87 (0/0/0/1), all folded.
