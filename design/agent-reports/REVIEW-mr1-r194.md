# REVIEW-mr1-r194: Journeys round 5 spec items, errata E55 (r193 fold)

Scope: `git diff 3b37b232 HEAD -- design/SPEC_refugium_mr1.md`
(status entry L4832-4944 and the folded items), with the r193 fold
`git diff HEAD~1 HEAD`. Build checked at `/home/claude/mr-build`
`df51398`.

Counts: 0 / 2 / 6 / 2

## r193 findings

| r193 | Fix in spec | Verdict |
|---|---|---|
| I-1 clamp scope | L15758-15761 parenthetical; L15765-15773 "on a slot still valid at e_hi … when e_hi's lead meets `--min-lead`"; Build impact L4934-4939 with the slot-ends-early test. Matches `current.rs` L237/L264-298 (the `None` branch already refuses `ENDS_WITHIN_SCAN` when `lead(top) < min_lead`, so the clamp sits after it) | Fixed; residue M-1 |
| I-2 "every flag that takes a seat" | L13544-13549 "`--accept-typed-letter` or `--hot` … nothing else"; `create.rs` `typed_j` L547 is reached bare only via `stored()` from `--hot` L1640 and `--accept-typed-letter` L1935 (`--round`/`--word1`/`--keys` pass the j after "@") | Fixed; M-6 |
| I-3 exit-0 rationale | L14147-14158; warning L14137-14146 now names the unguarded child | Fixed in substance; M-4 on the new reason |
| M-1 §5c "stop" | L10705-10712 new tail; Build impact `hotrun.rs` | Fixed; M-2, M-3, I-2 |
| M-2 fingerprint "checks" | L13557-13561 | Fixed |
| M-3 `upgrade` row-consent | L13566-13567 | Fixed |
| M-4 where the md1 comes from | L6043-6046, L4875-4877; `--as md1` exists (L5931, L6072) | Fixed |
| M-5 terms and reason | L8820-8834 ("heir's shape (§7 `member`)", "heir's line", DESTINATION both routes, reason) | Fixed |
| M-6 bare seat vs seed position | L13549-13553 note + reason; Build impact L4931-4933 | Fixed; M-6, N-1 |
| N-1 "the other exception" | L5879 | Fixed |
| N-2 "errata E54 R4-3" | L5410, L4896; errata E54 R4-3 does count `verify`'s plates ("re-mint that plate"/"those plates", `error.rs` L1044) | Fixed |
| N-3 file for row consents | L4932-4933 | Fixed |
| N-4 Q2 choice 3 | item (8) L4914-4918, L11811-11815, L12915-12918 | Fixed; M-5 |
| N-5 seed numbering | L16103-16105 | Fixed |

## Lost-text check

Every `-` line of `git diff 3b37b232 HEAD` was matched against its `+`
replacement. Outside the status entry (pure addition after L4831, the
previous entry intact through "No wire change." L4830) every deletion
is an intended edit or a rewrap that keeps the words: L5408 (append),
L5878 ("the one exception" -> "the other exception", N-1), L6024
(rewrap of "The number is frozen per version, like the formula"),
L8820 (";" -> "." before the new note), L10705 (the §5c tail, item 6),
L11811, L11993, L12915, L13540 (rewrap, words kept), L14136, L15758,
L15766, L16102 (quoted `--seeds`, item 4), L16113-16125 (item 1).
One deletion is not explained by the fold: L16110 "PR 43 at
`00719e574`," (I-1). No other text was lost or corrupted; all added
lines are at most 74 bytes; backticks and quotes balance per
paragraph; no gendered pronoun.

The toolkit manual `45-mr.md` is not on this machine; lockstep for (6)
and (7) could not be checked beyond the Build impact's naming of it.

## Findings

### Important

**I-1 (L16109-16111): unexplained deletion of the build provenance.**
"As built (build branch `claude/project-thread-o0042a`, PR 43 at
`00719e574`, …)" became "… `claude/project-thread-o0042a` at
`df51398`, …". The new pin is right for the passphrase clause, but the
PR 43 / `00719e574` origin of the rest of the header (R5-1) is dropped,
and the status entry's item (1) does not say so; L14071-14072 and
L4448-4449 still cite PR 43 at `00719e574` for the same branch.
Fix: "As built (build branch `claude/project-thread-o0042a`, PR 43 at
`00719e574`; the passphrase clause at `df51398`, …", or add to item
(1) of the status entry: "the provenance pin moves from PR 43 at
`00719e574` to `df51398`".

**I-2 (L4920-4925, Build impact (6)): a pinned test is missing and a
test is called re-pinned that does not exist.**
(a) `crates/mr-cli/tests/jf3_items.rs` L1080 pins "this child is
derived from seed A with no passphrase: if seed A has one, stop and
give it with `--passphrase`", which the new §5c tail breaks; Build
impact names only `m13a_create_hot`'s line. (b) `jf5_items.rs` has one
R5-7 row (L647, the fingerprint form); there is no identified-key row
to "re-pin".
Fix: "tests: the `jf5_7_*` row re-pinned (fingerprint form) and a new
row for the identified-key form ("and a key seed <n> does not
derive"); `m13a_create_hot` L680 and `jf3_items` L1080 re-pinned to
the §5c tail; each asserting the new tail, no \"stop\", exit 0".

### Minor

**M-1 (L15754-15761, `current`): the lead sentence and the new
parenthetical overstate.** "Refuses when no valid member of the slot
meets the lead" is still unqualified, though the clamp now answers such
a lead. And "on a slot still valid at e_hi this refusal is printed only
under `--beyond-horizon`, the cap line below answering otherwise" is
false when e_hi's lead is below `--min-lead`: the build's `None` branch
then refuses "this slot ends within the heir's scan" (`current.rs`
`ENDS_WITHIN_SCAN`), not the cap line (the spec's own L15773-15775).
Fix: "Refuses when no valid member of the slot meets the lead, but for
the clamp to e_hi below." and "… the cap line below answering
otherwise, or, when e_hi's lead is below `--min-lead`, \"this slot ends
within the heir's scan\" …".

**M-2 (L10705-10708, §5c): "rerun with `--passphrase` to keep it
guarded".** "it" is "this child", which no rerun guards: a rerun gives
another child (the line's own next clause). "seed <L>'s plate" also
omits the seed's words. Fix: "if seed <L> has one, anyone holding seed
<L>'s words or plate can derive this child without it: rerun with
`--passphrase` for the child of seed <L> with its passphrase, which it
guards; the same seed …"; the same "words or plate" at L14143 and in
the status entry L4884.

**M-3 (L10711-10712 vs L13856-13859): "no \"stop\" in a run that exits
0".** The `--hot-parent-passphrase no` line, also in a run that exits
0, keeps "stop and make the child again"; the status entry's reason (a
run with no words) is not in either body. Fix at L10711: "no \"stop\"
where a rerun of this command gives the guarded child (§7's
`--hot-parent-passphrase no` line keeps \"stop and make the child
again\": there the child is remade on the signer, not by a rerun)".

**M-4 (L14151-14153, L4881-4883): the exit-0 reason.** "typed into the
online computer by design" uses no term of the spec: the hot child's
words go into the hot wallet (a phone, §5c L10536-10665; "online
computer" at L10937 is the minting computer that holds no cold seed).
And "so the parent's passphrase adds little guard to the hot path" does
not follow: online exposure of the child is independent of a finder of
seed <n>'s plate, which is the one exposure the passphrase guards and
the warning names. Fix: "and the hot child's words live in an online
hot wallet by design (§5c), so the parent's passphrase guards the hot
path only against a finder of seed <n>'s words or plate, which the
warning names".

**M-5 (L12915-12918, item (8) L4915-4917): "a refused tip check" is
broader than as built.** `tip.rs` rotates the tip line to the end only
in the anchor-disagreement refusal (L271-274, `refuse && lines.len()
> 1`); the below-anchor and impossible-tip refusals return an `Error`
with no tip line, and a warned check (`--accept-tip`, off mainnet)
keeps the tip line first. Fix: "a tip refused for disagreeing with the
release's anchor prints its disagreement first, then its remedy, the
tip line last (a warned tip keeps the tip line first)".

**M-6 (L13544-13553): `upgrade` reads a bare value too.** `upgrade.rs`
L255 forwards `--accept-typed-letter` into `create`'s arguments, so the
same `typed_j` reads `upgrade --accept-typed-letter 1` as @1, and §7
`upgrade`'s synopsis (L14477, "@i") says nothing; the spec has only
"`create` prints". Fix: "`create` (and `upgrade`, which reads the flag
as `create` does) prints …"; Build impact: the note test also in
`upgrade`.

### Nit

**N-1 (L13550-13551, L4900-4901):** the note is quoted with a literal
1 while Build impact says "read as @<j>". Fix: "note:
`--accept-typed-letter <j>` read as @<j>: seat @<j>, not seed <j>"
(the `1` example kept as "e.g.").

**N-2 (L4926-4928, Build impact (7)):** `upgrade`'s stub remedy is a
separate hard-coded "to use them, or confirm the keys …" (`plates.rs`
L897); the tests name `member` and `create` only. Fix: "(tests: one
plate \"to use it\", two \"to use them\", in `member`, `create` and
`upgrade`)".

## Other checks (no finding)

- J5 N3 against `--beyond-horizon` (top = last, refusal kept), the
  horizon cap (`e_hi_less`, top = min(last, hi)) and r31 M-2: consistent
  after M-1.
- Item (8): reorder lines end "(checked to epoch <C>)" when
  `capped_row` is `Some` (`guard.rs` L1611-1614), test
  `jf5_n_reorder_refusal_names_the_check_cap`; tip order per
  `jf5_n_tip_refusal_leads_with_the_disagreement`. Both orders as built.
- J2 far lock: build pushes `opening_lines` first (`guard.rs` L2053);
  the change is listed.
- (1), (4), (5) quotes byte-exact against `export.rs` L429/L434,
  `mr-cli/src/export.rs` L2330, `error.rs` L3323/L3328.
- "No wire change.": true.
