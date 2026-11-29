# Section O: the verdict and the plain-item lines

Read `briefs/common.md`, then `briefs/wave2-common.md`; both bind. You
write GREEN step **O** (plan step 5; order M, L, V, O, G, S, H, K, P)
and your rows' RED blocks. Worktree:
`/scratch/code/shibboleth/mr-j3-sec-O`. RED range: R400-R499,
E400-E499. Files: `O-red.md`, `O-green.md`, `O-planowned.md`,
`O-progress.md`, `O-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Your code: `crates/mr-cli/src/lost_or_stolen/verdict.rs` (the stubs
`verdict`, `at40`, `sweep_order`, `at41_at42`, `at45_at46`, `at49`,
`at51`) and your section of `lost_text.rs`.

## Items

Build impact (4) of spec "Fold J, slice J3", these parts: AT38 and AT39
(J3-OPEN Q3 option D, the oldest deposit's case: AT38's <spend>, no
old-deposit clause), AT40, the sweep order line, AT41 (r1 I-3: its
empty-<list> form), AT42 (r1 I-2; J3-OPEN-R1 Q1 option A: the `hot`
same-child form only when <P>'s seed has a carrier left and is not
compromised, else the successor's-new-hot-child form), the privacy
form, AT45, AT46's plain line (r1 I-3: its seats clause left out for an
empty <list>; r2 I-4: its empty-<ids> form), AT49 and AT51. Spec §5f
*The triage, in this order* items 4, 6, 7, 8, 9 (AT45, AT46's plain
line), 11 and 12's AT51, with its <shape>, <what>, <ids>, <letters> and
<spend> conventions; Q1's *Paths* sentence (every seat and letter
printed is a card seat's).

## Your rows (row table)

Homed at O: `fj3_verdict_at39_no_opening`, `fj3_verdict_at38_one_letter`,
`fj3_verdict_at38_two_items`, `fj3_verdict_relative_clause`,
`fj3_verdict_relative_before_absolute`, `fj3_verdict_sweep_order_now_first`,
`fj3_verdict_at40`, `fj3_verdict_root`, `fj3_held_values`,
`fj3_out_at41_at42`, `fj3_out_at42_forms`, `fj3_out_privacy_only`,
`fj3_out_at45_at46`, `fj3_compute_same_seed_across_cards`,
`fj3_compute_hot_child_match`, `fj3_at42_hot_successor_child`. Homed at
G (AT50 is G's): `fj3_out_at49_at50_at51`. All in `fj3_los.rs`.
V's `fj3_refuse_both_forms` homes at O ("AT41 and AT45 print once"):
your lines must make it pass.

Add rows where lesson (a), (b) or (c) finds no row, at least: <what>'s
"or" join in AT38/AT39 and its list join elsewhere with three items;
AT41's <list> and AT45 with two compromised seats (r2 N-1: "@0 and @2"
by §5d's join); AT38's <letters> tie (the lowest seat numbers) and
"together" with two letters; the sweep order's tie on the card's order
(two cards) and on the shape number; AT40's two triggers apart (the
parent compromised; `hot` plain) and its silence when neither holds;
the privacy form's <exposed> for `card` on a card carrying Pubkeys and
its "Optionally" sentence for that card; AT45's <ids> across two cards
(same seed); AT46's three clause rules each with its leg.

## Deferred minors assigned to you

`mr-fold-j3-spec-r1-deferred-minors` M-5 (AT42 `root`'s "run again with
`--destroyed root`" appended hits the both-forms refusal: run what you
print), M-14, N-5, and its ungraded design concern (AT50's "assumed
safe" on a `root` run: the owner's; say so); `mr-fold-j3-spec-r2-deferred-minors`
N-1; `mr-fold-j3-at46-as-counted` (owned by the wording review: confirm
nothing to do).
