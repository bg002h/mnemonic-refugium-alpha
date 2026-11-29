# REVIEW-mr1-r248: journeys round 8 spec fold, fresh adversarial review

Scope: `git diff edf39a2e 9d45727f -- design/SPEC_refugium_mr1.md
design/FOLLOWUPS.md` on branch `claude/spec-thread-4-vlz8ap`, head
`9d45727f`. The review covers the round-8 entry (L7003 to L7306) and its
edits across §1a to §7a, with the R8-1 correction `9d45727f` read most
closely. Sources read: the build branch `claude/project-thread-o0042a` at
`3d30e1e3` (FIXLIST-r8, errata E57, `error.rs`, `seating.rs`,
`plates.rs`); md-cli 0.20.3 at `descriptor-mnemonic` `1bc2331`; mk-cli
0.12.1 and mk-codec 0.4.2 and 0.5.0 from crates.io, each unpacked into
an empty scratch directory. The fix list's review
`whole-diff-mr-JF8-A-r1` is on no branch of `origin`
(`git ls-remote` lists none that carries it), so its Critical is taken
from the spec's own account of it (see N-2).

Tally (C / I / M / N): 0 / 2 / 4 / 4

## R8-1: the rule and where it is stated

The rule is now "a seed shows whose key a plate is, never whose seat".
It is stated consistently in §4 (L9786 to L9827), in the entry's item
(1) (L7013 to L7038), in Build impact (1) (L7206 to L7216) and in
FOLLOWUPS `mr-r7-spec-thread-items` (L1218). No other text lets seed
evidence alone pick a seat:

- §5c's letter rule (L11277 to L11278) gives each seat the letter of the
  seed that derives its key. That is the key's letter and claims no
  holder.
- §5c's `verify --keys` sentence (L11393 to L11398) is about a seat map
  that swaps letters, not holders, so it does not contradict this.
- r245 M-5's "re-mint reading alone" is gone everywhere (grep: one
  mention left, in the entry, which records that it was dropped).
- r246 M-2's exposure statement survives in its corrected form at L9818
  to L9827.

**Refuse and ask for `--seat-map` instead?** No. `--seat-map` is written
in the stored numbering (§7 `create`, L17388 to L17389), the very
numbering this case comes from. A creator whose holders minted at their
typed numbers' paths is likely to write the map in the typed order, and
I-1 shows that such a map then gives the swap with `mr`'s own authority.
Naming both readings in typed numbers asks a question the creator can
answer from the template they typed, so it is the safer default for a
non-expert. One improvement is in M-1: name the holder by `--role`.

## Important

**I-1. A `--seat-map` written in the typed order brings back the
Critical: it picks the swap and refuses the right re-mint.**

Where: §4 L9808 to L9818 ("Where `--seat-map` or `--word1` ties <L> to a
seat, the seeds decide …"); the entry's (1), L7023 to L7026; Build
impact (1), L7213 to L7215.

Case: J2's holder-minted plates, every seed given, in a fresh `create`
on an out-of-order template. The creator adds `--seat-map` and lists the
letters in typed order (heidi's A fourth, since heidi is typed @3),
where §7 wants stored order. Let σ map typed to stored and ℓ(t) be the
letter of typed @t's holder. The map then gives stored @t the letter
ℓ(t).

Holder typed @t minted at path t′, the path of stored @t, and the plate
is bound `@t=`. Its seed has letter ℓ(t). The map ties ℓ(t) to stored
@t, the seat whose path the plate is at. So the line keeps one remedy,
"the rebind `@<j′>=`" with j′ = σ⁻¹(t), and the lead keeps that reading.

Following it puts each plate on its own path's seat. That seat's letter
agrees with the map, so `SeatMapDisagreesSeed` is silent, and the card
mints with exit 0 and the holders swapped. On J2's template, heidi ends
up alone after `older(52560)`. The right re-mint keeps the plate at `@t`
(stored σ(t)), where the map says ℓ(σ(t)) ≠ ℓ(t), so it is refused,
"seat <σ(t)>: `--seat-map` says letter …". This is
whole-diff-mr-JF8-A-r1's outcome, reached through one hand-typed flag in
place of none. `verify --seeds` passes, and a fresh card has no recorded
digest.

The reason given (L9802 to L9808, "a kit's re-mint note gives the map
already") covers a machine-written map only. `--word1 @j=WORD` does not
have this flaw: it takes the typed numbering, as `--keys` does, so its
tie is in the bindings' own numbering.

Fix: let `--word1` decide as written. For `--seat-map`, have the line
name the map's reading with the tie shown in both numberings, and keep
the other reading conditional. For example: "`--seat-map` gives letter
<L> to stored @<s>, typed @<j′>: bind it `@<j′>=`; if your map lists
seats in the typed order, <L>'s holder is typed @<j>: re-mint it at
<path> and give the map in the stored order (`mr units` prints both)".

Also have create's `SeatMapDisagreesSeed` name the typed number on an
out-of-order template ("seat <i> (typed @<j>)"), so that a refused
re-mint shows which numbering the map was read in. If the map is to
keep deciding alone, state this residual as an accepted exposure beside
r246 M-2's, with its reason.

**I-2. The order of `create`'s run still reads the seeds and the
letters' inputs after the off-path refusal that now needs them.**

Where: §7 `create` *Order of the run*, L18140 to L18146 ("… rounds and
keys; the seeds; the letters' inputs (`--seat-map`, `--word1`); …"),
untouched; against §4 L9797 to L9818 and Build impact (1), L7207 to
L7209.

The binding refusal belongs to "rounds and keys". R8-1's lines now name
"(seed <n>'s key, letter <L>)" and choose their remedy from `--seat-map`
or `--word1`. Build impact (1) moves only the seeds' read ahead of the
refusal (`seedrun::read`), but the map and `--word1` are needed there
too. A build that follows L18145 as written cannot name seeds or decide
by a map in that refusal.

Fix: in *Order of the run*, say that the off-path refusal of keys at
their typed numbers' paths comes after the seeds and the letters'
inputs are read (their passphrase prompts included). Add the map and
`--word1` read to Build impact (1).

## Minor

**M-1. It is unclear whether the seed-named line replaces the per-key
text, and it drops the "fills no seat twice" condition.**

Where: §4 L9768 to L9772 (each key's line: "re-mint it at <path> …",
ending "; if it is `mr`'s kit plate, bind it `@<j′>=`" only "where the
record lead's line names its rebind"), and L9797 to L9803 (the seed line
"names both … 'if seed <L>'s holder's seat is typed @<j′>, bind it
`@<j′>=`; if it is typed @<j>, re-mint it at <path>'").

The text says "has its line add" for the seed tag but does not say
whether the two-reading sentence replaces the base line or follows it.
It also names the bind with no condition, whereas the base form names a
rebind only where it fills no seat twice (L9741 to L9745, L9758). Its
order (bind, then re-mint) also reverses the lead's order (re-mint
first, L9762 to L9765), and the lead's reason for that order is given
at L9783 to L9786.

Fix: "in place of the line's remedy, it names both …", with the re-mint
first as in the lead. Name the bind only where the base line would;
otherwise give the re-mint and "(bind it `@<j′>=` only once seat @<j′>'s
own key is moved)". Optionally, name the holder by the run's `--role`,
"if heidi (seed A) is typed @3", which is the fact the creator knows.

**M-2. The check cited for a rebind against the tie is not in §5c, and
a `--word1` tie has its own check.**

Where: §4 L9814 to L9818 ("refused by §5c's check of the map against
the seeds"); the entry's (1), L7023 to L7026 ("only where a map ties
letters to seats … a rebind against the map being refused by the check
of the map against the seeds").

§5c's list of `create` refusals (L11303 to L11306) has only the map
against the keys' fingerprints. The map against the seeds is stated in
§7 `create` (L17641 to L17642). The quoted text matches the build
(`error.rs` L1553). For a `--word1` tie, a contrary rebind is refused by
§5c's `--word1` check against the seat's seed (L11289 to L11292), not by
`SeatMapDisagreesSeed`. The entry says "a map" where §4 says "`--seat-map`
or `--word1`".

Fix: cite "§7 `create`'s check of the map against the seeds" and add
"or, for a `--word1` tie, §5c's check of `--word1` against the seat's
seed, naming both letters". In the entry, read "a map or `--word1`".

**M-3. "An out-of-range lock opening at its value, which no deposit
reaches" is false for time locks, R8-11's own case.**

Where: §6 *Opening times*, L14947 to L14949.

A time lock leaves its range above 2³¹ − 1, which is 2038-01-19 (§5
L10071 to L10072). The cited example, `after(1950000000)` with a yearly
Δ, has slot 0 leave its range in 2038, and a deposit then reaches such a
value within the year. The argument that follows ("an out-of-range lock
only makes a slot-0 path later") holds without the clause. The clause,
though, invites an implementer to treat that path as never opening.

Fix: drop ", which no deposit reaches", or read "a value no script can
carry, so the path is later than at E_0".

**M-4. FOLLOWUPS still leaves the open scan's cap to the owner.**

Where: `design/FOLLOWUPS.md` L1117, `mr-guard-sweep-speed` ("capping it
would be a spec change (§3/§7), for the owner"); against the entry's
(16), L7178 to L7182, and §6 L15461 to L15468 ("ruled, owner,
2026-10-06 12:57 UTC").

The fold records Brian's "Keep uncapped" ruling in the spec only.

Fix: append to that entry's Status "the cap ruled out by the owner,
2026-10-06 12:57 UTC, decision card 'Keep uncapped', spec fold 'Journeys
round 8 …' (16)". It may then close, if (3) is all that remains.

## Nits

**N-1. `current`'s new line nests double quotes.** §7 `current`, L20280
to L20282: "… move this row's funds by "Moving to a new set" (§7a)".
r245 N-5 single-quoted the same kind of nesting. The sibling lines say
"move to a new set" unquoted (L20204, L20217). Fix: "… move this row's
funds to a new set (§7a 'Moving to a new set')".

**N-2. The Critical's report cannot be checked from here.** §4 L9791 to
L9797 and the entry's (1) cite "the fix list's review
whole-diff-mr-JF8-A-r1", but no `origin` branch carries it, and the
entry's sources name `o0042a` at `5a05b450` only. Fix: cite the commit
or the path once it is pushed, as the other build reports are cited.

**N-3. The round-7 entry's (7) still spans R8-1's text.** L6854 to L6855
and L6921 to L6922 cite "L9725 to L9827" for E56's qualification and
numbering lead. That text ends at L9758 ("… fills no seat twice)."). The
rest is R8-1's plate case, which that entry defers to FOLLOWUPS. Fix:
"L9725 to L9758" in both places.

**N-4. The round-6 entry's test list is not marked like its rule.**
L5151, "a matching value at an unconfirmed seed's seat (Q31 still
refusing)", is the row that Build impact (4) re-pins (L7232 to L7233).
The rule at L5001 is marked "*superseded by journeys r8 R8-5*"; this
row is not. Fix: add the same mark.

## Other checks (no finding)

- r245 to r247: all findings stay fixed. r245 M-5 is reversed on
  purpose by `9d45727f`. r246 N-3's trailing empty line is gone (the
  file ends "Q27).\n").
- R8-5: sound. Every value's wallet half hashes every seat's key, so a
  match in both halves proves each seed-filled seat's key. Q31 (L22400)
  fixes no list of confirmers. §5c L12849 to L12853 agrees with
  `--seat-check` L16508 to L16521, `verify`, `member` and `address`.
- R8-11: §5 L10081 to L10084, §6, `address` L20102 to L20107, `current`
  L20278 to L20285 and §7a L21457 to L21461 agree. Past E_0 there are no
  migrating lines, and the funds move to a new set.
- R8-6: marked pending the owner's card in §1a (L7598 to L7600) and §5c
  (L12096 to L12097). The exposure condition ("every seat") is right,
  since a value's wallet half needs every seat's key.
- R8-12 and R8-13 tool claims, checked in source. md-cli 0.20.3:
  `seat/complete.rs` L87, `seat/mod.rs` L140 to L143, md-codec
  `error.rs` L440. mk-cli 0.12.1: `encode.rs` L67 to L71;
  `derive_stub_from_md1` decodes one string; the md-codec requirement
  is 0.34.0. mk-codec 0.4.2 and 0.5.0: `CHUNKED_FRAGMENT_LONG_BYTES =
  53` (85 + 8 + 15 + 3 = 111, for R8-19).
- The 499' tail matches `plates.rs` `pre_release_tail` (L1447 to L1487)
  and errata E57 "B3N" and its review fold M-1, M-2, N-1.
- The open scan is recorded as ruled, in house form, at §6 and in the
  entry's (16).
- Citations: every L#### of the round-8 entry and of both round-7
  entries was resolved by script. Each start and end line falls on the
  text named, except N-3.
- Style: every added line is 74 characters or fewer. No added line
  starts with a list marker or contains a gendered pronoun. Parentheses,
  quotes and backticks balance per item. §7 placeholders are in
  capitals. The review line is in house form.
