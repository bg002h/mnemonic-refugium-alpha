C=0 I=0 M=0 N=3

# Whole-diff review: JF8-D, round 3 (re-review of the r2 fold)

Reviewer: independent adversarial re-review. Tree: worktree
`mnemonic-refugium-recheck-jf8d-r3`, detached at `9b636db3`. Range
`92926b63..9b636db3` (code `89fbc7b4`, docs `fa1b76be`, reports `16b88271`,
`9b636db3`), plus toolkit `3de40aa2` (`45-mr.md`). Probes ran in throwaway
scratch copies (a fixture-dumping test appended to `jf8_d_items.rs`, the
repo's own `hotr_wrong()`, `oh_hot()`, `child_of`, `hot_keys`). The probes,
scratch copies and all three target dirs are deleted; the worktree is clean.
Settled, so not re-run: gate 3258/3258, Core 31/31.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

**N-1. `export` on HOTR_wrong never points to the parentage check.**
- Where: `seating.rs` ~4823 and the `export` per-entry text. This is outside
  R8-10's named scope (`verify` and `member`), and the fold did not touch it.
- `export CARD --seeds A,B` prints "a wrong parent or a wrong passphrase?" and
  advises "give the child's own words with `--seeds` and `--child N=A/24/0`".
- Followed literally, with child 24/0's words as seed 1 and `--child 1=A/24/0`,
  `export` exits 1: "seed 1 is not the hot child of set fb86eb703339a1dd (a
  child derived without the parent's passphrase, or with a wrong one, is
  another seed: re-derive child 24/0 …)".
- No loop and no request for something no kit holds. It just stops without
  "mint again". Not worse than telling nothing, so a Nit. Owning phase: none.

**N-2. The checklist command's `…` hides two flags the user must add.**
- `mr verify MR1_CARD … --hot-record A/24/0 --hot-key …` run as written:
  - `--hot-parent-passphrase <yes|no>` is missing: clap exits 2 and names it.
  - On an honest card the check also needs `--first-hot-child A`: exit 1,
    "seed A's hot-child history is missing: … pass `--first-hot-child A`".
  - On a card whose child does not match, the check reaches "mint again"
    before the history check, so it needs neither.
- Both refusals name the fix, so every path ends in a determination. Doc-only.

**N-3. The fold report says "four" re-pins, but five rows were re-pinned.**
- `jf8-D-r2-fold.md` "Re-pins" says "The first gate run failed exactly these
  four plus the two new rows (6 failed)" while it lists five rows.
- Errata E58 and TRACE list the same five. Counting error only; nothing
  changes for the code.

## Advice table

Text followed literally on HOTR_wrong (rebuilt per r2: the card is minted
from child 24/0's record, with child 24/1's keys). Seed A is a seed with no
passphrase. All rows are one run of the binary.

| Item | Text followed | Result |
|---|---|---|
| `member --for-spend`, seeds A, B | the lead | exit 1; lead lists "another seed of letter A in seed 1's place … or a card minted from another child's record"; the way out names "the hot child's records (the hot device's, or child 24/0's from seed A's signer; the mint's transcript has them too, where it was kept)"; no "no kit holds" |
| same, step 1: child 24/0's words in seed 1's place | "give the hot child's own words" | exit 1, "a wrong seed or a wrong passphrase? … give seat @0's mk1 plate" (the lead's "when the child's words are refused too" applies) |
| same, step 2: the parentage check, seed A, child 24/0's five records from seed A's signer (no transcript) | the way out | exit 1, "hot child 24/0 of seed A does not match this card and its record … mint again and engrave again": determination |
| same check with seeds A, B | the way out | the same determination |
| same check with the hot device's records (child 24/1, the card's key) | "the hot device's" | the same determination |
| `verify`, seeds A, B | `SeedNotHotParent` (new) | exit 1; causes now include "or a card minted from another child's record?"; tail names the check with the same records text |
| `verify`, child 24/0's words in seed 1's place | "give the hot child's own words" | exit 1, "no given seed has its fingerprint … a wrong seed or a wrong passphrase?"; the new tail's "or when the child's words are refused too" applies |
| `verify`, step 2 | the tail's check | determination, "mint again" (as above) |
| `address`, seeds A, B and with child 24/0's words | same as `verify` | the same texts, the same determinations |
| literal check without `--hot-parent-passphrase` | as printed | exit 2, the flag named (N-2) |
| check without seed A in `--seeds` | as printed | exit 1, "seed A, the hot child's parent, must be given once in `--seeds`" |
| honest card (`--first-hot-child A`), seeds A, B: `member --for-spend`, `verify`, `address` | none to follow | exit 0 each; none of the new text appears |
| honest card, a different seed of letter A (wrong seed): `member`, `verify`, `address` | the new causes | exit 1; the record-card cause is listed as a "?" among the causes, never asserted |
| same, then the check with seed A and the true child 24/0's records | the tail | refused without `--first-hot-child A` (N-2); with it, exit 0 "verify: passed for hot child 24/0's parentage" |
| same, the check with the wrong seed A' | the tail | exit 1, "does not match … first check seed A and its passphrase as typed here; if they are right … mint again": hedged, no false claim |
| `export` on HOTR_wrong | the per-entry text | N-1 |

## Verified

- **Q1.** The table above. Every path reaches a determination. None loops or
  asks for something no kit holds. Both the hot device's records and child
  24/0's records from seed A's signer, the two sources the text now names,
  reach "mint again". The honest card never prints the record-card text.
- **Q2 (the implementer did not check).** The `export` and `member
  --for-spend` warning does **not** reuse `SeedNotHotParent`. It is a separate
  hand-written string at `seating.rs` ~4823 ("… gives no seat's key: a wrong
  parent or a wrong passphrase?"), with no tail. The error text still appears
  only at hand-out (`verify`, `address`), where `hands_out()` returns it. In
  `member --for-spend` the warning comes with the refusal, and that refusal
  carries the new tail (`hot_parent_way`). Nothing to fix in the fold. In
  `export` the warning stands with the entry text (N-1).
- **Q3.** The five re-pinned rows (the four listed plus the r1 I-2 row) were
  compared by word diff. Each is a pure insertion of the new cause or tail
  text, plus the swap of the I-2 way-out clause. No assertion was removed,
  loosened or changed from `contains`/`==`. The r1 I-2 row's `!contains("no kit
  holds …")` is kept. All 15 rows I ran pass: `jf8_d_r[12]_*` and the four
  `jf_*` re-pins.
- **Q4 (RED).** `92926b63`'s source with the new `jf8_d_items.rs` (built in a
  separate dir): 2 run, 0 passed, 2 failed.
  - `jf8_d_r2_m1_...` fails at `jf8_d_items.rs:1463`, `t.contains(PARENTAGE_WAY)`
    on the `member` lead (old text "with the mint's records, as `mr create`
    printed it").
  - `jf8_d_r2_m2_...` fails at `:1501`, the new-cause assertion in `verify`
    (the old text had no such cause).
  - Each fails for its own reason. The in-row follow-through is not what trips.
- **Q5.** N-1's recording is accurate. Reproduced on `Fx::new(MULTI)`: the two
  plates on one `--keys-file` line exit 0 "verify: passed, but seats @1, @2 are
  only filled"; the same two in one `--keys` value exit 1, "its strings belong
  to 2 plates: give each plate as its own quoted value". The manual (3de40aa2)
  says "strings that all verify and belong to two plates are read as two
  keys", under `--keys-file`. The FOLLOWUPS entry matches (owning phase none,
  cross-cutting Nit, status line updated). The claim that a fix either undoes
  r1's N-1 or changes a pinned refusal is a judgment; it is consistent with
  r1's row.
- **Q6.**
  - TRACE: every phase row's columns sum to its Rows; the Rows sum to the Total
    2,580 (D 99, P 976, W 125, O 524, F 226, V 215, A 415), by script,
    including the P0 row. JF8 is 108. All 117 `jf8_` test fns appear in TRACE;
    none missing. The Counts paragraphs for r1 (97 to 106, 2,569 to 2,578) and
    r2 (106 to 108, 2,578 to 2,580) are present.
  - Manual versus binary: the manual's `SeedNotHotParent` quote, with `<n>`,
    `<L>`, `<len>/<i>` filled in, equals the binary's text on `verify`,
    character for character after whitespace normalisation (script). The
    member lead's quote is a prefix match of the binary's text.
  - No bare `<x>` in prose: stripping fenced blocks and code spans leaves 0
    angle-bracket tokens in `45-mr.md`, both before and after `3de40aa2`.
  - N-3 of r2 (the manual's own voice): the manual now says the pinned form is
    "the spec's pinned form, whose 'no kit holds an mk1 plate for it' §5c's
    kit rule contradicts". The prose no longer asserts it.
- `hot_parent_check` builds its text from `hot_parts` on a string it formats
  itself (`child {len}/{i} of seed {L}`), so its `unwrap_or(("24","0","A"))`
  fallback is unreachable from `SeedNotHotParent`. Only the 24/0 text is
  pinned by rows.
