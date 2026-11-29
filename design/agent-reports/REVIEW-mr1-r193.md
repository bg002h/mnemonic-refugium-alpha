# REVIEW-mr1-r193: Journeys round 5 spec items, errata E55

Scope: `git diff 3b37b232 HEAD -- design/SPEC_refugium_mr1.md` (status
entry L4832-4917 and the seven folded items). Build checked at
`/home/claude/mr-build` `df51398`.

Counts: 0 / 3 / 6 / 5

## Per-item verification

| Item | Spec lines | Check against df51398 | Verdict |
|---|---|---|---|
| (1) no-seed spend-line headers | 16050-16069, 4839-4846 | `export.rs` L429 `NO_SEED_NO_PLATE_ON_LINE`, L434 `NO_SEED_ON_LINE`: both quotes are byte-exact | OK |
| (2) passphrased executor heir's recipe | 8789-8801 | `handout.rs` `SweepTo::Unknown` (no-seed run) prints the both-destinations gloss and no `HEIR_SWEEP` line: matches "prints no heir-after-owner line" | OK in substance; terms and reason (M-5) |
| (3) §3 Canonical (D), purpose non-minimal varint | 5844-5851 | `error.rs` L2176 `NonMinimalVarint` + L3328 `non_minimal_why`; `header.rs` L134 `PURPOSE_FIELD = "purpose number"`: text "the header's purpose number varint is not minimal; " + `PRE_RELEASE_REMINT` matches | OK; N-1 |
| (4) `--seeds "GIVEN_SEED_1"` quoted | 16041-16046 | `mr-cli/src/export.rs` L2330 `given_seeds_flag`: ` --seeds "…"`, comma-joined | OK; N-5 |
| (5) `PRE_RELEASE_REMINT` | 5996-6016 | `error.rs` L3323: quote byte-exact; L2171 `PurposeNumber` "purpose number {0}: this version's cards carry 270028; {why}" matches "goes on" | Exact. `upgrade` claims hold: §7 `upgrade` L14504-14510 (proves member (0, 0) same descriptor; embeds explicit origin paths) and §3 L6083-6085 (an md1 at the provisional 499' keeps its explicit paths), so (0, 0) addresses are kept. M-4 (where the md1 comes from) |
| (6) R5-7 hot-parent passphrase, exit 0 | 14084-14101, 4871-4879 | `create/sibling.rs` L1416-1429: condition (parent, no passphrase, `Some(true)` by fp else identified key), placement before the E50 line, "with fingerprint {b}" / "and a key seed {n} does not derive" forms all match; build ends "…another seed's: stop and give `--passphrase {n}=…`" (change listed in Build impact); test `jf5_items.rs` L646 | No Critical: see I-3 trace. Rationale wrong (I-3); §5c "stop" line survives (M-1) |
| (7) J2 far-lock order | 11952-11958 | `guard.rs` L2049 `far_lock_verdict`: `opening_lines` pushed first, far lines after; far text "the {keys} path opens {years} years later than at slot 0 (≈ {date}), epoch {e}" matches | OK |
| (7) J4 N2 "to use it" | 5380-5382 | `plates.rs` L889 `stub_advice` takes no count today (change listed) | OK; N-2 |
| (7) J4 N7 bare seat value | 13500-13504 | `create.rs` L547 `typed_j` strips an optional "@" for `stored()` (`--accept-typed-letter`, `--hot`); but `--round` (L551-573) reads a bare value as one round for every seat, and `--keys` (`keys.rs` L52) as an unbound key; `--word1` needs `@j=WORD` | I-2 |
| (7) J4 N7 typed-letter warning | 13504-13509 | `seating.rs` L4108-4115: "…checked by a given seed, or the card carries fingerprints; the flag changes nothing", as the spec says | M-2 on the new text |
| (7) J4 N7 row-consent warnings | 13509-13515 | not built (listed) | M-3 (upgrade's text) |
| (7) J5 N3 clamp | 15705-15713 | `current.rs` L237 `top = last.min(hi)`; `None` branch L264-298 | I-1 |
| Build impact | 4893-4916 | each change has tests; files named except the row-consent warnings | N-3 |
| Manual lockstep | 4915-4916 | (6), (7) named; (1)-(5) as built | OK |
| "No wire change." | 4916 | (3) only re-words a refusal; no field changes | True |
| Style | all added lines | every added line at most 74 bytes; no gendered pronoun; code spans balanced across wrapped lines | OK |

### Item 6 funds trace

The run given seed <n> (the hot child's parent, filling no seat) with no
passphrase derives the hot child from seed <n>'s master key with the
empty passphrase (§1a L5205-5209). The card's hot seat is that child's
key; every other seat is unaffected (the parent fills none). What is
written:

- the card: hot seat = child of (seed <n>, no passphrase). Its hot path
  receives deposits and is spendable by that child's words, which the
  run prints, and re-derivable from seed <n>'s words with the empty
  passphrase. Not unspendable.
- the hot child's label and the hot wallet's kit note read "(with no
  passphrase, as it was given when this card was made)" (R4-17, L8422,
  L13668), so a restorer from seed <n>'s ms1 plate is told the right
  passphrase.
- no other seat, plate or address changes.

So no deposit becomes unspendable and no foreign seed spends it:
no Critical. But the parent's passphrase no longer protects the hot
seat (I-3).

## Findings

### Important

**I-1 (L15705-15713, J5 N3): the clamp answers "e_hi" also on a slot
that ends before e_hi, with a false cap line, and leaves r31 M-2's
refusal dead without saying so.**
The build's `current.rs` searches up to `top = min(last, e_hi)` (L237).
Today a lead no epoch meets reaches the `None` branch (L264), which
refuses with "no epoch of slot S meets lead L; a lead of at most <L'>
still reaches epoch <E>". The new text clamps "when e_hi's lead meets
`--min-lead`", for every lead no epoch of the slot meets. Two problems:
(a) on a slot whose last valid epoch E_s is before e_hi, the slot has
no epoch e_hi; an implementer clamping in the `None` branch answers
`top` = E_s and prints "lead N years: the most the heir's default scan
covers", false there (it is the most the slot allows), and drops the
informative refusal; J5 N3 was about a slot valid past e_hi (11y to
1000y clamp, 9999y refuse). (b) With the clamp, the `None` branch's
"no epoch of slot S meets lead L; …" (L15700-15703, r31 M-2) can then
fire only under `--beyond-horizon`, but L15699-15703 still say
"Refuses when no valid member of the slot meets the lead … while a
receivable epoch of the slot remains".
Fix: replace "and so it does for a lead that no epoch of the slot
meets at all when e_hi's lead meets `--min-lead`" with "and so it does,
on a slot still valid at e_hi, for a lead no epoch of the slot meets at
all, when e_hi's lead meets `--min-lead`"; and add after "the longest
lead the slot allows, never below `--min-lead` (default 30 days, r32
N-3)": "(on a slot still valid at e_hi this refusal is printed only
under `--beyond-horizon`, the cap line answering otherwise, journeys
r5 J5 N3)". Build impact: "`current.rs` clamps in its no-epoch branch
when the slot's last valid epoch is at or past e_hi (tests: … ; a slot
ending before e_hi still refuses with \"no epoch of slot S meets
lead\")".

**I-2 (L13500-13504, J4 N7): "as in every flag that takes a seat
(`--hot`, `--round`)" is false as built.**
`create.rs` `typed_j` (L547) makes the "@" optional only where the
whole value is one seat (`--accept-typed-letter`, `--hot`, and the j
after "@" in `--round @j=`). A bare `--round 1` is one round for every
seat (L566-572, §7 synopsis L13209 `--round <r>`), `--keys` without
"@" is an unbound key (`keys.rs` L52), and `--word1` needs `@j=WORD`
(L13038 "expected @j=WORD"). An implementer told "every flag that takes
a seat" would break `--round R`.
Fix: "is read as `@1`, as `--hot` reads its value (as built for every
flag whose value is one seat, nothing else: `--round 1` stays one round
for every seat, and a binding, `--keys`, `--round` or `--word1`, keeps
its `@j=`), and the texts print it `@1`".

**I-3 (L14093-14101, L4875-4877, item 6): the exit-0 rationale states
two false facts.**
"whose words go on its own ms1 plate": the child's own ms1 plate exists
only in a kit whose role lists `hot` (L8417-8420, L13661-13663); without
one, the hot seat's only engraved backup is seed <n>'s ms1 plate.
"no fund is at risk": nothing becomes unspendable (trace above), but
the run silently drops a protection the owner set: the hot child now
re-derives from seed <n>'s words with no passphrase, so a finder of
seed <n>'s ms1 plate (in the creator's kit, beside the card) spends the
hot path, open today, without the passphrase the owner relies on. The
warning does not say so, and the rationale tells the next reader there
is nothing to weigh. Not Critical (the warning fires and the funds stay
the owner's), but an implementer or owner reading "no fund is at risk"
would not reconsider the exit.
Fix: rationale "(*default*, …, as built for the exit: the hot seat is
the printed child's, which its printed words, or seed <n>'s with no
passphrase, spend, so no deposit is unspendable; but seed <n>'s
passphrase then guards none of the hot seat, which the warning says)";
and in the warning, after "which its words, as printed, spend": ",
as do seed <n>'s words with no passphrase". (Or make it a refusal with
an override if the owner prefers; the fold's reason "a refusal would
refuse a re-mint note's own flags" does not apply to this one.)

### Minor

**M-1 (L10670-10674 vs L14096-14100): the fold removes "stop" from the
R5-7 warning on the ground that it "told the reader to stop a run that
exits 0", but §5c's line printed beside the same child's words in the
same run still reads "this child is derived from seed <L> with no
passphrase: if seed <L> has one, stop and give it with
`--passphrase`" (as built, `m13a_create_hot.rs` L680), and L13806 has
"stop and make the child again". The reader gets "stop" and "rerun"
for the one child.
Fix: either give the §5c line the same tail ("if seed <L> has one, this
child is the child of seed <L> with no passphrase: for the child with
its passphrase, rerun with `--passphrase`"), with its own build change
and test, or narrow the R5-7 rationale to "the R5-7 warning adds the
child's status; §5c's line keeps 'stop', which a rerun satisfies".

**M-2 (L13506-13508): "is checked by the card's fingerprints" names a
check that does not exist.** L13516 says "a fingerprint does not give a
letter". A fingerprint cannot check a typed letter; the consent is
unneeded on such a card because a wrong letter can be corrected at
recovery (the refusal's tail, "on this card a wrong letter cannot be
corrected at recovery", is only for a card without fingerprints,
`seating.rs` L4099).
Fix: "… or \"`--accept-typed-letter @j`: this card carries fingerprints,
so a wrong letter of seat @j can be corrected at recovery; the flag
changes nothing\" when no given seed checks it".

**M-3 (L13505, L13512-13513): `upgrade`'s row-consent warning.** "(and
`upgrade`, naming itself)" sits in the typed-letter sentence, whose
text names no verb; the row-consent text, which does ("at `create`"),
gets no `upgrade` form.
Fix: "…, \"<flag>: no row of this card needs it at `create`; the flag
changes nothing\" (\"at `upgrade`\" in `upgrade`)", and drop "naming
itself" from the first sentence.

**M-4 (L5999-6004, item 5): the re-mint sentence's route is true but
not runnable from this release.** "`mr upgrade` of its (0, 0) md1"
needs the pre-release card's (0, 0) md1, which this release cannot
print (it refuses the card at the purpose number). The claims hold
(§3 L6083-6085, §7 L14504-14510), but the spec should say the md1 comes
from the old build.
Fix (spec gloss, no build change): after "every claim holds" in the
status and after "says)" at L6015 add: "the (0, 0) md1 is the old
build's (`mr member … --epoch 0 --slot 0 --as md1` there, or the kit's
md1 card where one was kept), since this release refuses the card".

**M-5 (L8789-8801, item 2): terms and reason.** (a) "own-seed shape"
and "heir-after-owner line" are not §7 `member`'s terms; it calls them
"the heir's shape" (L15299) and the heir's line (L15292-15298, built as
`HEIR_SWEEP`). (b) The *default* has no reason in the body (the status
entry's "the reader is told what the recipe cannot know" is not
carried). (c) The heir is in fact told: the no-seed run prints
DESTINATION's both-routes gloss (`SweepTo::Unknown`, "…or, if you are
an heir spending after the owner, an address of a wallet of your own").
Fix: "lacks the heir's shape (§7 `member`) for that seed's seats: on a
line with no seed it counts every plate as a signer, names no path the
heir's seeds sign and prints no heir's line, its DESTINATION reading
both routes; …" and end the *default* with "reason: the recipe cannot
know the heir's seed, so the spec says what the heir reads off".

**M-6 (L13500-13504, J4 N7): a bare seat number beside seed-position
flags.** `--accept-12-word N`, `--accept-seed-language N` and
`--passphrase n=` take `--seeds` positions; `--accept-typed-letter 1`
now silently takes typed seat @1. A user who means "seed 1's seat"
consents for another seat, and a needed consent prints nothing, so
"the printed `@1` showing it" holds only when the flag is unneeded or
refused.
Fix: either print each consent taken ("`--accept-typed-letter @1`:
seat @1's typed letter <L> is taken unchecked"), or add to the
rationale "(a bare number is a seat, never a seed position as in
`--accept-12-word N`; a needed consent's seat is named in the seat's
own line, L13486-13490)" if that line names it.

### Nit

**N-1 (L5844-5851):** the inserted parenthetical precedes "the one
exception", which is now a second exception to "no release writes
them". Fix: "…; the other exception, the physical form …".

**N-2 (L5380-5382, L4886):** "since R4-3" names no erratum; R4-3 is
errata E54's (the build's E54 batch P1). Fix: "since errata E54 R4-3".

**N-3 (L4909-4912):** Build impact names `seating.rs` for the typed
letter but no file for "`create` and `upgrade` warn of each unneeded
row consent". Fix: name it ("`create.rs` and `upgrade.rs`, beside the
guardrail verdicts").

**N-4 (L4882):** errata E55 Q2 "Choices for the owner" 3 (J5 N6 and N4
reorder the tip refusal's lines and add a suffix to reorder lines; "the
spec states neither order") is not folded or deferred here. Fix: add
"(J5 N6, N4: as built, or a FOLLOWUPS note)".

**N-5 (L16044):** "GIVEN_SEED_1,GIVEN_SEED_2 for two" reads as
sequential; as built the numbers are the seeds' `--seeds` positions,
two-digit from ten seeds (`export.rs` L372 `given_seed_name`). Fix:
"…for seeds 1 and 2, each named by its `--seeds` position".
