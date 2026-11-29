# Fold J design r2: reviewer's answer to the fold author's six beyond-ruling questions

For the owner's ruling. Input: `fold-j-design-r2-fold-stop-2.md` (persisted
at `859a45cb`). Checked at this head: SPEC:22762-22790 (`--hot`/`--hot-child`
usage rules), SPEC:17296-17300 (§7a step (3)), `mr create --help` (flags
`--hot`, `--hot-child`, `--hot-record`, `--hot-key`,
`--hot-parent-passphrase`, `--retire-child`, `--compromised` all exist), and
the author's Q2 run (`--hot-record` alone is refused naming `--hot-child`,
`--hot-key`, `--hot-parent-passphrase`: reproduced). Each item below ends in
the exact final text; "approve as is" means the author's text, unchanged.

## Q1. AT61 — approve as is

Final AT61: "Your new phone wallet: let the phone make its own new seed for
now. If seed <L> itself may have been taken, never take another child of <L>
(such as its next BIP-85 index): after the successor, make it a child of
<L>'s replacement. If only the phone was taken, after the successor make it
the next child of <L>, which the successor makes".

Final §4.2 procedure 2 hot bullet: "… after the successor, a child of the
replacement seed when the hot parent was taken, or, when only the phone was
taken (`hot`), the next child of the same parent, which the successor makes
(review r2 I-A)".

Reason: the two cases are the J-F parent theft (`signer@<i>`) and the fold's
`hot`; the text names the condition that separates them (whether <L> may
have been taken), which is what the user knows.

## Q2. AT47's hot line — approve with one clause added (synced devices)

The author's reading is right: the record form needs `--hot-child`,
`--hot-key` and `--hot-parent-passphrase` (SPEC:22773-22776; the build
refuses otherwise), and the rest of AT47 is for cold seeds. One addition:
§7a step (3) retires the children on the lost device's line **and on the
line of each device or backup synced with it** (SPEC:17296-17300), and the
`hot` row itself names "any device or cloud backup synced with it", so the
printed `--retire-child` instruction must say so or a synced backup's child
stays issuable.

Final AT47 hot addition (printed when the hot seat is replaced; AT47's
existing text prints only when a seat other than the hot seat is replaced):
"the successor takes the next hot child of <L> for seat @<h>: give
`--hot-child <L>:<len>`, with seed <L> in `--seeds` or with the new child's
`--hot-record`, `--hot-key` and `--hot-parent-passphrase`, and
`--retire-child <L>/<len>/<i>` for every other child your kit notes list on
the stolen device's line and on the line of each device or backup synced
with it".

Final `hot`-only command: "`mr create --supersedes <card strings> <chain
flags> --replace @<h> --hot-child <L>:<len> …`".

## Q3. `--hot` with `--supersedes` — recommend: refused, read from the predecessor

`--hot @j` names a **typed placeholder of the template** (SPEC:22764-22768,
"typed placeholder `@j` must pass the hot-seat test"). A successor types no
template: a carry-over takes its shapes from the cards it absorbs, a room
successor's `--shapes` file is in card seats. So `--hot` has nothing to
name, and requiring it would make the user re-type a fact the predecessor's
hot entry already carries, with one more way to be refused. Reading it from
the card is also what `--replace @<h>` already does.

Final §2.1 text (in "Which replacement `create` read", after the hot-seat
carve-out): "`--hot` and `--hot-on` are not taken with `--supersedes` (the
argument parser refuses the pair, exit 2, as for `--round`): the successor's
hot seat is the predecessor's, by card seat number, from its hot entry
(SPEC:17650). `--hot-child <L>:<len>` is given as today whenever the
successor derives the hot seat's key: the hot seat in `--replace` (a new
child, AT80) and every room successor (the same child at a new round);
with seed <L> in `--seeds`, or with the child's `--hot-record`, `--hot-key`
and `--hot-parent-passphrase` (SPEC:22773-22776). A carry-over successor
that keeps the hot seat carries its key as it carries every other seat's
(from the predecessor's Pubkeys TLV or the `--keys` given), and
`--hot-child` is not needed for it."

Reason for the last sentence: it is the minimal consequence of "only the
replaced seats change" (R-Q7) and leaves no implementer choice; a carried
hot seat's key is byte-identical, so nothing is derived.

## Q4. AT80 — approve as is

Final AT80 (create `--supersedes`, `--replace` of the hot seat with neither
source: refusal): "`--replace @<h>`: seat @<h> is the hot seat, and the
successor takes the next hot child of seed <L>: give `--hot-child
<L>:<len>`, with seed <L> in `--seeds` or with the new child's
`--hot-record`, `--hot-key` and `--hot-parent-passphrase`".

Reason: both forms it names are runnable today (Q2's check); the
`--retire-child` clause belongs to AT47, which prints before this run, not
to the refusal.

## Q5. AT21 (2) and §3.1 — approve as is

Final AT21 (2): "or (2) a new root for the whole set: a room successor (a
full move) that replaces every seat root <n> made (<seats>) with a new
root's children, gives every other seat a new round, and sweeps every
shape: new seeds and plates for each holder of those seats, a new key
export for every other holder: `mr create --supersedes <card strings>
<chain flags> --room 16 --root - --root-first-card --replace @<i> …
--replace @<j> --shapes <file> …`, with the new person's seat added in
<file> and filled by a child of the new root".

Final §3.1 (2): "(2) a new root via a room successor (§2.1, a full move)
that replaces every root-made seat with the new root's children (O22),
gives every other seat a new round and sweeps every shape; its `--shapes`
file adds the new person's seat, filled by a child of the new root, since
`--root-first-card` makes the successor the new root's first card
(SPEC:14036-14043; review r2 I-C)".

Reason: the lead now states the room-successor cost the I-C advice named
(every shape swept, every other holder exports once), so the user chooses
(2) knowing it; the command's flags all exist (`--room`, `--root -`,
`--root-first-card` is J2's, `--replace`/`--supersedes` J1's, `--shapes`
today's), and "…" stands for `--seat-map` and the tip as the row convention
says.

## Q6. The three mirrors — approve as is

- §3.2 "Both are `--replace @i`; `create` tells them apart by the seat's
  letter (the hot seat is always a new child of its parent, §2.1)".
- §3.2 "Keys for a replaced seat": add "The hot seat's key is derived from
  its new child, never given (§2.1)".
- §4.2 procedure 2 step 4: add "; for the hot seat, AT47's hot line in
  their place".

Reason: each restates the per-seat rule for every seat; without the
addition the three places contradict §2.1's carve-out.
