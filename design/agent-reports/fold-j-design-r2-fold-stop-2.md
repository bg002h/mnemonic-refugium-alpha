# Fold J design r2 fold: second stop (author report)

Branch `spec/fold-j`, head `8da441ce` (pulled; unchanged). Inputs: r2
report, advice, advice-2, owner rulings 2026-10-13 (stops 1 and 2 accepted;
`--round`/`--addendum-to`, "a child of the new root" and AT21's trailing
"…" accepted) and the controller's new standing rule: any choice beyond the
literal text of the rulings and the r2 Fix paragraphs is a stop.

**Outcome: no edit, no commit.** Folding the rulings literally needs the
six choices below. Each has a recommended exact text, so a "yes" per item
lets the fold run with no further choice. I-B and the FOLLOWUPS commit need
nothing; they wait only so the fold is one commit.

## Q1. AT61 contradicts itself after the literal fold (I-A)

AT61 today: "Your new phone wallet: let the phone make its own new seed for
now. Never take another child of <L> (such as its next BIP-85 index). After
the successor, make it a child of <L>'s replacement". The Fix only appends
"or, when only the phone was taken (`hot`), the next child of <L>, which
the successor makes". The result tells a `hot`-only user "Never take
another child of <L>" and then to use the next child of <L>.

**Recommended AT61:** "Your new phone wallet: let the phone make its own
new seed for now. If seed <L> itself may have been taken, never take
another child of <L> (such as its next BIP-85 index): after the successor,
make it a child of <L>'s replacement. If only the phone was taken, after
the successor make it the next child of <L>, which the successor makes".

**Mirror, §4.2 procedure 2's hot bullet** (it restates AT61): "after the
successor, a child of the replacement seed" becomes "after the successor,
a child of the replacement seed when the hot parent was taken, or, when
only the phone was taken (`hot`), the next child of the same parent, which
the successor makes (review r2 I-A)".

## Q2. AT47's hot line, as accepted, gives an incomplete command (I-A, stop 1)

The accepted line reads "give `--hot-child <L>:<len>` with <L> in
`--seeds`, or the new child's `--hot-record` and `--hot-key` records, and
`--retire-child …`". The build refuses `--hot-record` without
`--hot-child`, `--hot-key` and `--hot-parent-passphrase`. A run of `mr
create --network signet --hot-record B/24/1=apple 'wsh(pk(@0))'` prints
"the following required arguments were not provided: --hot-child …
--hot-key … --hot-parent-passphrase …" (SPEC:22773-22776). The comma reads
as if the record form takes no `--hot-child`. Also, the rest of AT47 (fresh
letter, clean signer, AT76, `--keys`/`--seeds`/`--word1`) concerns new cold
seeds and is wrong for a `hot`-only run.

**Recommended:** AT47's existing text covers the replaced seats other than
the hot seat, and prints only when there is one. When the hot seat is
replaced, AT47 adds: "the successor takes the next hot child of <L> for
seat @<h>: give `--hot-child <L>:<len>`, with seed <L> in `--seeds` or with
the new child's `--hot-record`, `--hot-key` and `--hot-parent-passphrase`,
and `--retire-child <L>/<len>/<i>` for every other child your kit notes
list on the stolen device's line". For a `hot`-only run the command is "`mr
create --supersedes <card strings> <chain flags> --replace @<h> --hot-child
<L>:<len> …`".

## Q3. Whether a successor run takes `--hot @<h>` (I-A)

Today `--hot-child` alone makes only the cheap hot wallet, and `--hot @j`
is what fills the hot seat (SPEC:22763-22765). Neither the rulings nor the
note says whether `--replace @<h>` replaces the need for `--hot @<h>`.
AT47's command and the I-A refusal depend on it, so as written an
implementer would have to choose.

**Recommended:** with `--supersedes`, the hot seat is the predecessor's
(its hot entry). `--replace @<h>` names it, and `--hot` is not taken with
`--supersedes` (clap conflict, exit 2), like `--round`. The alternative is
that `--hot @<h>` is required and must name the predecessor's hot seat;
AT47 would then print it.

## Q4. The exact text of the I-A refusal (I-A Fix: "naming them")

The Fix says `create` refuses `--replace` of the hot seat without the
parent seed or the new child's records, "naming them", but gives no text.
§7.2 is meant to hold every user-facing text.

**Recommended new row AT80** (create `--supersedes`, `--replace` of the hot
seat with neither source): "`--replace @<h>`: seat @<h> is the hot seat,
and the successor takes the next hot child of seed <L>: give `--hot-child
<L>:<len>`, with seed <L> in `--seeds` or with the new child's
`--hot-record`, `--hot-key` and `--hot-parent-passphrase`".

## Q5. AT21 (2)'s lead and §3.1 describe a carry-over cost (I-C)

The Fix replaces only AT21 (2)'s ending. Its lead still says "with new
seeds and plates for each of their holders and every shape that uses them
swept". A room successor sweeps every shape, and every other holder
exports at a new path (advice I-C: "a shape that uses ordinary seeds only
is swept instead of carried, and each ordinary-seed holder exports once at
a new path"). §3.1's "after which the new person is added by an addendum
of that successor, since a carry-over successor adds no seat" also contradicts
the ruling.

**Recommended AT21 (2):** "or (2) a new root for the whole set: a room
successor (a full move) that replaces every seat root <n> made (<seats>)
with a new root's children, gives every other seat a new round, and sweeps
every shape: new seeds and plates for each holder of those seats, a new
key export for every other holder: `mr create --supersedes <card strings>
<chain flags> --room 16 --root - --root-first-card --replace @<i> …
--replace @<j> --shapes <file> …`, with the new person's seat added in
<file> and filled by a child of the new root".

**Recommended §3.1:** "(2) a new root via a room successor (§2.1, a full
move) that replaces every root-made seat with the new root's children
(O22), gives every other seat a new round and sweeps every shape; its
`--shapes` file adds the new person's seat, filled by a child of the new
root, since `--root-first-card` makes the successor the new root's first
card (SPEC:14036-14043; review r2 I-C)".

## Q6. Mirrors of the hot-seat rule in §3.2 and §4.2 (I-A)

The new rule (`--replace @<hot>` is always a new child; the letter rule
skips the hot seat) contradicts three places that restate the rule for
every seat:
- §3.2 "Both are `--replace @i`; `create` tells them apart by the seat's
  letter": add "(the hot seat is always a new child of its parent, §2.1)".
- §3.2 "Keys for a replaced seat": add "The hot seat's key is derived from
  its new child, never given (§2.1)".
- §4.2 procedure 2 step 4 ("The verb prints the fresh letter's word range,
  per replaced seat … AT76"): add "; for the hot seat, AT47's hot line in
  their place".

**Recommended:** make these three additions as worded.

## Checks run

- Pulled `8da441ce`. I re-read advice-2.
- With the build `mr 0.1.0-dev (cd0d2087)` (no code change since), I ran
  the `--hot-record` runs quoted in Q2.
- I re-read SPEC:22762-22790 (the `--hot`/`--hot-child` usage rules).
- Not run (nothing edited): AT regex count, per-row command check.

C / I / M / N: n/a (author report; stopped before folding)
