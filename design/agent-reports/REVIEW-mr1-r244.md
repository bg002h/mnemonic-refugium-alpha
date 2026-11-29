# REVIEW-mr1-r244: re-check of the r243 fold (journeys round 7, the other spec items)

Scope: `git diff b3aa5810 050d818c -- design/SPEC_refugium_mr1.md`
(fold `050d818c` on branch `claude/spec-thread-4-vlz8ap`, on top of
review r243 at `b3aa5810`). This review re-checks r243's 6 findings
and reviews adversarially what the fold changed. Line numbers are at
`050d818c`; build line numbers at `5a05b450`.

Tally (C / I / M / N): 0 / 0 / 0 / 3

## Re-check of r243

| r243 | Status | Where |
|---|---|---|
| M-1 pin of the replaced line | Resolved | Build impact (10)(b), L6981 to L6983: `jfn_hot_on_device_line` re-pinned to the note. Verified at `5a05b450`: the test asserts the old line at `jf_items.rs` L4114 to L4119. See N-1 on the cited range |
| M-2 merge print under `--hot-on` | Resolved | L13468 to L13470: "`create`, unless `--hot-on` is given (review r243 M-2), prints ...". Agrees with Build impact (10)(b) (`device_merge_print` left out) and with L13465 "(a `--hot-on` create prints none, above)". `grep` finds no other place that has a `--hot-on` create print the merge line |
| N-1 range end | Resolved | "L20879 to L20885" in the entry and its Cited-by; L20885 is "by its letter), and", where the parenthesis closes |
| N-2 E51 wording | Resolved | L13446 to L13449 and entry (10)(b): errata E51 "fix-list Minors and Nits", its `--hot-on` device-line item, pinned by `jfn_hot_on_device_line` |
| N-3 "tried, not used children" | Resolved | L13453 and L6897 |
| N-4 "the sets, and the tried children, of every note" | Resolved in substance | L20967 to L20969. See N-2 below |

## Verified

- **Citations, scripted.** Every L#### in the "wrong keys" entry's
  Cited-by list (L6644 to L6651, 25 ranges) was compared with its
  old range at `b3aa5810`: the text at the shifted lines is
  identical for all 25. Every L#### in the "other spec items" entry
  (inline and Cited-by, 58 old, 61 new) was paired by order with its old
  range: all are identical text at the shifted lines except the
  seven that the fold re-ranged on purpose, L13438 to L13461 (x2), L13465 to L13470 (x2), L20879 to L20885
  (x2) and L20967 to L20971. Each of those was printed
  with its neighbours: each starts and ends on the text it claims
  (L13461 ends the tried-children bracket's sentence and starts the
  next; L13470 ends the merge print; L20885 closes the parenthesis;
  L20971 ends on "review r242 M-4), and treat **every hot child whose").
  Every Cited-by range appears inline and the reverse.
- **Style, scripted.** All changed lines are 74 characters or fewer
  (counted in characters, not bytes); no gendered pronoun; no
  list-marker line start. Parentheses, brackets, backticks and
  quotes balance in the entry (134/134 to 136/136 pairs, brackets
  3/3), the §5c paragraph and the §7a paragraph. The tally line
  "0 / 0 / 2 / 4, folded;" is whole and in house form, and the
  r244 line reads "pending".
- **Consistency.** The name question, the note and the merge print
  agree across §5c (L13438 to L13470, L13667 to L13671, L14199 to
  L14203), §7 `create` (L17082 to L17088), the label bound (L16449),
  the order of questions (L17519), §7a (L20967 to L20971) and §9
  (L21587 to L21589). The note's bracket text matches in the entry
  and in §5c.

## Nit

**N-1.** Build impact (10)(b), L6981: "`jfn_hot_on_device_line` (L4102 to
L4117)". At `5a05b450` L4102 is the first run's `lacks(...)`, which
the change leaves alone, and L4117 is the string inside the `has(`
call, not its end. The assertion to re-pin is L4114 to L4119.
Fix: "(L4114 to L4119)".

**N-2.** §7a, L20967 to L20971: "of every note "..." that names one of
its children (review r243 N-4), which a `--hot-on` create asked the
owner to add to it". The relative "which" now follows "children" and
the review tag, so it reads as the children being added, and the tag
breaks the sentence. Fix: move the tag to the end of the clause and
write "..., all of which a `--hot-on` create asked the owner to add to
it (§5c, journeys r7 J6 §4, review r242 M-4, r243 N-4)".

**N-3.** The merge-print citation "L13465 to L13470" (entry (10)(b) and
Cited-by) starts mid-sentence: the sentence "A `create` knows only the
sets it is given, so its line ... replaces ..." starts at L13464.
Pre-existing (the old range L13460 to L13461 did the same). Fix, if
wanted: "L13464 to L13470".
