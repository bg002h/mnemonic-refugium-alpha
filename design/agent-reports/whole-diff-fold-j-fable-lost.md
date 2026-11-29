fable lost: 0C/0I/2M/1N

# Fable whole-diff review, fold J (J1+J2+J3), slice `lost`

Reviewer: Fable (independent, adversarial), effort medium. Diff: `git diff
29d99ab8 cae95c26`. Binary: `target/debug/mr` (`mr 0.1.0-dev (cae95c26)`).
Brief: `coordinator/briefs/whole-diff-fold-j-fable.md`. The one question: on
every chain shape from J1/J2, is the verdict and each recipe right for both a
lost device and a stolen seed, and never worse than saying nothing?

## Progress
- [x] read `crates/mr-codec/src/{lost.rs,lost_text.rs}`,
  `crates/mr-cli/src/lost_or_stolen.rs` and `lost_or_stolen/{triage,verdict,
  gone,succ,sweep}.rs` in full, against spec §5f (lines 22954-23885).
- [x] measured: 36 `mr lost-or-stolen` runs over the chains N/S/A/SA/R/RD
  (J1 carry-over, absorbed addendum, room successor, dropped seat),
  HN/HN1/AH and HS/HSN (J1 hot: H-K and H-N successors, live and retired
  addendum), N1P/S1P (no Fingerprints TLV), RN/RS/RH (J2 root cards, root-mode
  hot), each with the positional card live, retired, or an addendum, with
  plain items, `--destroyed` items and both; 11 printed AT47 `mr create
  --supersedes` commands and 4 printed AT48 `mr member … --compromised`
  commands run as printed (filling KEY/WORD1/E/S/THEIR_SEEDS/KIT_PLATES as
  TRACE's run-what-you-print rows do), plus a card given twice.
- [x] dumps: `target/review-lost/{cross,hot,root,more,copy,hsn}.txt`; probe
  source `crates/mr-cli/tests/zz_probe_lost.rs` in the (removed) worktree
  `review-fj-lost`, not committed.
- [x] findings below.

## Verdict on the one question

No wrong card, wrong seat or seat binding, wrong address, harmful advice or
failing printed command was found in the `lost` slice, on any chain shape
tried, for a stolen seed, a stolen root plate, a stolen or destroyed hot
device, or destroyed carriers. Every printed AT47 command ran and produced
the seat bindings the verb announced (letter, round and hot clause), on
chains that mix the slices:

| run | chain | result |
|---|---|---|
| S pos + N retired, `@0` | J1 carry-over | AT47 `--replace @0`, round 1; create: "letter A replaces B, round 1" |
| S pos + N, `@2` (H, round 1 on S) | J1 | AT76 at round 2 (`…/66'`); create: "letter A replaces H, round 2" |
| R pos + N, `@0` | J1 room successor (round 1) | AT76 round 2 (`…/64'`); create agrees |
| RD pos + N, `@0` | J1 dropped seat | create agrees (round 2); retired F named on N: no successor, no warning for the dropped seat |
| A pos (live) + N, `@0 @3` | J1 addendum positional | command `--supersedes N --card A` (no `--no-other-addenda`), two replacements; create agrees |
| SA pos + N + A (retired) | J1 absorbed addendum | `--card N --card A --no-other-addenda`; create agrees |
| S pos + N, `--destroyed ms1@0 signer@0` | J3 gone seat on two cards | AT43 per shape on both cards, successor line `@0`; create agrees |
| HN1 pos + HN, `hot` | J1 H-K successor | "above index 1", `--retire-child B/24/I`; create: "child 24/1 … replaces child 24/0" (with the flag dropped, as TRACE does) |
| HN1 pos + HN, `signer@0` | parent stolen | H-S: `--replace @0 … --replace @2 --hot-child A:24 --first-hot-child A`; create agrees |
| HN1 pos + HN, `--destroyed ms1@0 signer@0 hot` | parent and device gone | hot seat gone, H-S; create agrees |
| AH pos (live addendum) + HN, `hot` | H-K with a live addendum | create agrees once the `--hot-cold-seed` consent the "…" clause names is added (its refusal names the flag) |
| HSN pos + HS, `@A`; `--destroyed ms1@A signer@A hot` | J1 H-N (parent fills no seat) | H-N with new parent C both times |
| RS pos + RN, `root --root-letters B,D` | J2 root, successor keeps root-made B | `--root-letters B,D --replace @0`, root line `--seat-map C,H`; create agrees |
| RS pos + RN, `@1` (ordinary H) | J2 | root-made B kept, `--replace @1`, round 2; create agrees |
| RH, `root`; `hot`; `--destroyed root signer@0 hot` | J2 root-mode hot | H-S with root line's hot-parent tail; H-K; gone hot seat + H-S |
| AT48 `mr member … --compromised --card …` | S shape 1, N shape 1 (retired), N given twice | exit 0, destination rule printed, no "migrate on spend" |

Cross-slice properties checked and holding: a seed named on a retired card
compromises the live chain only through the same letter (and fingerprint
where both cards give one), so a replaced seat yields "no seat of the live
chain uses …, so no successor is needed" with the retired-card warning; the
hot seat is in `T_c` of another card only when that card's hot entry is the
same child (H-K predecessor and successor never cross-contaminate; the
retired `hot` warning names both children); `--held @<p>` holds the hot seat
on every card whose hot parent is `<p>`, `--held @<h>` holds only the same
child; copies of a card are analysed once and the AT47 command lists them
once (the AT48 command repeats the `--card`, which `mr member` accepts).
Deferred minors re-graded in touched text: none is now C or I.

## Findings

No Critical. No Important.

**M-1 [cross J1/J3]** `verdict.rs` `at42_form` (`Item::Hot`) and `at40`:
on a retired positional card whose live chain took another hot child (an
H-K or H-N successor), `hot` plain prints AT42 "set up the hot wallet again
on a new device from <P>'s same child" and AT40 "your hot wallet's seed is a
child of <P>: sweep it first" for the *retired* child (measured: `pos HN
--card HN1 hot`, `pos HS --card HSN hot`, `hot.txt` H2/H6, `hsn.txt` X4).
Both are spec §5f's texts, and the retired-card `hot` warning on stderr
names the live child, so the user is told; but "same child" re-creates a
retired wallet and "your hot wallet" may read as the live one. Unusual
conditions: a retired card given positionally; a successor that changed the
hot child; the old device named. Fail-closed (no wrong key, no failing
command). Suggested fix (spec text): on a retired positional card, AT42's
`hot` form reads "the stolen device held <P>'s child <X>, which this set no
longer uses: set up nothing from it; sweep its hot wallet" and AT40 names the
child ("the stolen device's hot wallet, child <X> of <P>: sweep it first").

**M-2 [cross J1/J3]** `lost_or_stolen.rs` `retired_warnings`: the
retired-card warning prints for seat ITEMs and `--held` seats, and for `hot`,
but not for a letter ITEM naming the retired card's hot parent when the live
chain's hot parent is another letter (H-N successor). Measured: `pos HS
--card HSN @E --held @0,@1` (`hsn.txt` X1, X2): the verdict is right (E
compromises only HS's shape 1; "no successor is needed"), and no AT40 prints
for the retired child G's hot wallet, which E's thief can derive. The spec
scopes the warning to seat ITEMs, so this is a spec gap, not a code defect:
add the `hot`-style line for a letter ITEM ("`@<L>` names the hot parent
<L> of this retired card; the live chain's hot parent is now <L′>: …").
Unusual conditions: retired card positional; H-N successor exists; the old
parent is the item. Fail-closed.

**N-1 [J3]** `sweep.rs` `could_change` recomputes `piece` (openings and
shortfall) at every epoch of every slot, `e_s − 1 … 0` then `e_s + 1 … E_s`,
where `gone.rs`'s `could_change` tries the range ends first (plan decision
G-D4, monotone lock values). Correct, only slower on many-epoch slots.

## What this review did not reach

Fixtures with more than two epochs per slot (OD/OM's e_s logic is covered by
the J3 rows `fj3_od_*`, `fj3_om_*`; not re-measured here), Taproot shapes,
`Quorum::Groups`/`Over` paths (brute-force `smallest_within`/`fewest_with`
read only), and a real `--sibling` card in the letters step (row
`fj3_at47_sibling_letter` covers it).
