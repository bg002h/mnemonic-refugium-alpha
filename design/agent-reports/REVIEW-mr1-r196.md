# REVIEW-mr1-r196: r195 fold re-check (Sonnet re-check)

Scope: `git diff HEAD~1 HEAD --word-diff -- design/SPEC_refugium_mr1.md`
(commit cc14c72e, "spec: fold review r195").

Counts: 0 / 0 / 0 / 0

## Verification

| r195 | Where | Verdict |
|---|---|---|
| M-1 "online by design (§5c)" | status L4883, §7 L14170: now "the hot child's words live on the hot device, a hot wallet by design, §5c" / "(§5c)", as r195 proposed | Fixed |
| N-1 `jf3_items` | status L4932: "`mr-cli`'s `jf3_items` L1080"; file exists at `mr-build/crates/mr-cli/tests/jf3_items.rs` | Fixed |
| N-2 "which it guards" | L4889, L10718-10719, L14166: "a child the passphrase guards" in all three places | Fixed |
| N-3 reason scope | L10723-10724: "the reservation line above keeps \"stop\", its child being another wallet's, never to be used"; matches the reservation line L10698-10699 ("stop and give another parent") | Fixed |
| Reviews list | L4951-4953 adds r195 and "0 / 0 / 1 / 3" | Correct |

## Lost-text check

Every `-` word-diff fragment is an intended edit or a rewrap keeping
its words: "the hot child is the hot device's, online" replaced
(M-1); "which it" replaced (N-2); "re-pinned" and "(rerun)." moved by
rewrap; `REVIEW` list re-wrapped. Backtick counts (+20 / -16) and
quote counts (+20 / -18) differ only by the added `mr-cli`'s pair,
the r195 report reference pair, and the N-3 quoted "stop".

## Style on added lines

No added line over 74 characters; no gendered pronouns; backticks and
quotes balance; no list marker at the start of any added blockquote
prose line.

## Findings

None.
