# Fold J design r2 fold (author report)

Branch `spec/fold-j`. Fold commit `31e5e566`; FOLLOWUPS commit `a3581f6f`;
head `a3581f6f`, pushed. Inputs: `fold-j-design-r2.md` (0C/3I/8M/2N); the
reviewer's advice in `-advice.md`, `-advice-2.md` and `-advice-3.md`; the
author's stop reports `-fold-stop.md` and `-fold-stop-2.md`; and the owner
rulings of 2026-10-13 (each a "Yes" to the advice as written).

## Per finding

**I-A (a replaced hot seat).**
- §2.1 "Which replacement `create` read" now ends "This letter rule skips
  the hot seat".
- New §2.1 bullet "A replaced hot seat":
  - It holds the Fix's carve-out: a new child of the same parent at the
    next free index and the computed round. The parent seed is not
    replaced.
  - From advice-2: `--replace @<hot>` is always a new child. There is no
    privacy replacement of the hot seat; a round-only change comes only
    from a room successor.
  - "The stolen child" (stop 1): the `--supersedes` card is a history
    input (J1 spec item). Its child is retired, as a `--compromised`
    card's is, if and only if the hot seat is in `--replace`.
    `--retire-child` covers the device's other children, and
    `--hot-record` keeps its meaning.
  - "Its letter" (stop 2): the new child's own letter, with the child
    search counting every letter any given card names (O11).
  - "Its refusal": AT80.
  - The Q3 text from advice-3, verbatim: `--hot`/`--hot-on` are refused
    with `--supersedes`, and it states when `--hot-child` is given.
- §7.2 rows:
  - AT77: gains the third (hot) form.
  - AT47: the existing text now prints only when a seat other than the hot
    seat is replaced. The hot addition (advice-3 Q2, synced devices
    included) and the `hot`-only command are added.
  - AT61: advice-3 Q1 text.
  - AT80: new, advice-3 Q4 text.
- Mirrors (advice-3 Q1, Q6):
  - §3.2: "Both are `--replace @i`" gets the hot clause, and "Keys for a
    replaced seat" gets "The hot seat's key is derived from its new child,
    never given (§2.1)".
  - §4.2 procedure 2: the hot bullet and step 4 ("for the hot seat, AT47's
    hot line in their place").
- AT41 is unchanged. It has no fresh-letter line, so the Fix's "no 'fresh
  letter' line for the hot seat" reaches only AT47.

**I-B (round for a seat on no given card).**
- §2.1 "Rounds are computed": a seat on no card given to the run gets
  round 0, and the addendum rule is the same (§2.3).
- §2.3 "Addendum semantics": an addendum's new seats get round 0, and
  `--round` is refused with `--addendum-to` (exit 2), as ruled.

**I-C (AT21 option 2).**
- AT21 (2) and §3.1 (2) use the advice-3 Q5 texts verbatim: a room
  successor (`--room 16 --root - --root-first-card --replace … --shapes
  <file> …`) whose `--shapes` file adds the new person's seat, filled by a
  child of the new root.

**Minors and Nits.**
- Not folded. They are filed as FU `mr-fold-j-design-r2-deferred-minors`
  (deferred-minor, owning phase J1 spec).
- In `mr-fold-j-design-r1-deferred-minors`, r1 M9 and M10 are marked closed
  (N-A).

## Changed and new AT ids

- Changed, marked in §7.2 for re-approval: AT21, AT47, AT61, AT77.
- New: AT80.
- AT count: 80, contiguous 1..80.

## Choices beyond the ruling texts

- Bookkeeping only:
  - A header status sentence recording the r2 fold, in the r1 form.
  - The §7.2 "Commands checked" paragraph extended with the r2 re-run.
  - Source-column citations ("review r2 I-x (owner 2026-10-13)").
  - FU N-A recorded as closed in the new entry.
- Neither changes a rule or a printed text. No other choice was made.

## Checks

The full output is in the fold commit message.
- **Build:** `cargo clean -p mr-cli`, then `cargo build --locked`, finished.
  `mr --version` printed `mr 0.1.0-dev (e5b8caad-dirty)`; "dirty" is the
  uncommitted doc edit.
- **Flags:** `create --help` lists every flag the touched rows print except
  the J-added `--supersedes`, `--replace`, `--root-first-card` and
  `--addendum-to`, which §7.2 lists.
- **AT47/AT80 record form:** with `--retire-child` and a real tpub record,
  the run parses and stops at the tip refusal. Without
  `--hot-parent-passphrase`, clap prints "required arguments were not
  provided: --hot-parent-passphrase".
- **AT21 form:** `--room 16 --root - --shapes` is refused naming
  `--seat-map` (T16). The row's trailing "…" covers it.
- **AT ids:** the regex count gives 80, contiguous, with no duplicates.
  Rows marked "fold r2": AT21, AT47, AT61, AT77, AT80.
- **SPEC citations:** every line the fold cites was re-read at this head
  (SPEC unchanged since `cd0d2087`): 14036-14043, 17105, 17136-17211,
  17284-17285, 17296-17300, 17438-17448, 17650, 17692-17693, 18166-18170,
  22773-22776.
- **Repo hygiene:** no model id or email in the added lines.

## Stop questions

None.

C / I / M / N: n/a (author report)
