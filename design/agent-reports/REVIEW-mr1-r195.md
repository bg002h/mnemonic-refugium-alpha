# REVIEW-mr1-r195: Journeys round 5 spec items, errata E55 (r194 fold)

Scope: `git diff 3b37b232 HEAD -- design/SPEC_refugium_mr1.md`
(status entry L4832-4954 and the folded items), with the r194 fold
`git diff HEAD~1 HEAD`. Build checked at `/home/claude/mr-build`
`df51398`.

Counts: 0 / 0 / 1 / 3

## r194 findings

| r194 | Fix in spec | Verdict |
|---|---|---|
| I-1 provenance | L16132-16134 "PR 43 at `00719e574`; the passphrase clause as built at `df51398`"; status item (1) L4846-4848 | Fixed |
| I-2 tests | L4929-4934: `jf5_7_*` (L647, fingerprint form) re-pinned, new identified-key row, `m13a_create_hot` L680 and `jf3_items` L1080 re-pinned. All three pins hold "stop and give" at `df51398`; no other test or snapshot pins either text (`git grep`) | Fixed; N-1 |
| M-1 `current` lead sentence | L15774-15784; matches `current.rs` L264-298 (`None` branch: "has ended", then `ENDS_WITHIN_SCAN` when `lead(top) < min_lead`; under `--beyond-horizon` top = last, so only the "no epoch" refusal) | Fixed |
| M-2 "keep it guarded" | L10715-10719, L14162-14164, status L4886-4889: "words or plate", "for the child of seed <L> with its passphrase, which it guards" | Fixed; N-2 |
| M-3 "no stop in a run that exits 0" | L10720-10724, status L4890-4893; L13876-13878 keeps "stop and make the child again" | Fixed; N-3 |
| M-4 exit-0 reason | L14170-14173, status L4883-4884 | Fixed in substance; M-1 |
| M-5 tip order | L12929-12934, status L4920-4923; `tip.rs` L271-274 rotates only when `refuse` (anchor disagreement), a warned tip keeps the echo first | Fixed |
| M-6 `upgrade` bare value | L13566-13570, status L4903-4905, Build impact L4943-4945; `upgrade.rs` L255 forwards the flag | Fixed |
| N-1 `<j>` form | L13567-13569 with the `1` example as "e.g." | Fixed |
| N-2 `upgrade` stub remedy | L4939-4940; `plates.rs` L897 | Fixed |

## Lost-text check

Every `-` line of `git diff 3b37b232 HEAD` matches an intended edit or
a rewrap that keeps its words: L5418 (append), L5885 (pre-release
varint, "the other exception"), L6034 (rewrap), L8830 (new note), L10715
(§5c tail), L11825, L12007, L12929, L13556 (rewrap), L14155 (R5-7),
L15774, L15781, L15786, L16125 (quoted `--seeds`), L16132-16153
(provenance kept, clause folded). The r194 I-1 deletion is restored.
Added lines all at most 74 bytes; backticks and quotes balance; no
gendered pronoun. "No wire change." is true: every item is a text,
an order or a CLI answer.

The toolkit manual `45-mr.md` is not on this machine (no
`mnemonic-toolkit` checkout); lockstep for (6) and (7) unchecked
beyond the Build impact's naming of it.

Checked and holding: the R5-7 kit-side consequence (a child made from
seed <n> without the passphrase it has) is already handled by R4-17's
"(with no passphrase, as it was given when this card was made)" in
the hot child's label and kit note (L8462-8465), so "the one added
exposure" is fair. The fingerprint/identified-key texts match
`sibling.rs` L1423-1428 (`proof`). `jf5_7_*` asserts exit 0 (`ok`).

## Findings

### Minor

**M-1 (L14170, status L4883): "online by design (§5c)".** §5c never
says the hot device is online; in this spec "online" names the
checks `create` makes without seed L (§5c "online floor", "online
checks", L11060-11363, L13867), so "the hot child is the hot device's,
online by design" reads as a claim about those checks and cites §5c
for a fact it does not state. §5c's term is the hot wallet (L9877
"Hot seat and hot wallet", the cheap hot wallet on a phone, L9963).
Fix at L14170: "spend; the hot child's words live on the hot device,
a hot wallet by design (§5c), and the one added exposure, …"; at
L4883: "seat; the hot child's words live on the hot device, a hot
wallet by design, §5c, and the warning names …".

### Nit

**N-1 (L4932, Build impact (6)): "`jf3_items` L1080" names two
files.** `df51398` has `crates/mr-cli/tests/jf3_items.rs` and
`crates/mr-codec/tests/jf3_items.rs`; the pin is in the first. Fix:
"`mr-cli`'s `jf3_items` L1080".

**N-2 (L10718-10719, L14164, status L4889): "with its passphrase,
which it guards".** "which" can take "its passphrase" as antecedent
("the passphrase, which the child guards"). Fix: "… the child of seed
<L> with its passphrase, a child the passphrase guards" (and the same
for seed <n> at L14164 and L4889).

**N-3 (L10720-10724 vs L10698-10699): the reason's scope.** §5c's
reservation line in the same run keeps "stop and give another
parent", where a rerun also gives the right child; the new reason
("no \"stop\" where a rerun of this command gives the guarded child")
covers it only through "guarded". A reader comparing the two lines
may ask why one stops. Fix (optional) at L10724, after "not by a
rerun": "; the reservation line above keeps \"stop\", its child being
another wallet's, never to be used".
