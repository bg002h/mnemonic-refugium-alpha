# Fold J, slice J1 spec: author report

Branch `spec/fold-j1`, pushed. Base `8f6c9148`. Commits:
- `355f6377`: spec, TRACE, DRAFT marked superseded, quote allowlist;
- `8322db90`: FOLLOWUPS.

Author: Opus 5.5, high effort. No PR is open.

## 1. What J1 specifies

**Wire** (§3 *Shapes*):
- The successor and addendum flags are defined within version 0, with
  their link fields, read straight after the horizon field:
  - successor: `pred_digest` (64 bits), `pred_set_id` (64 bits);
  - addendum: `parent_set_id` (64), `σ_base` (8), `n_new` (5), plus shape
    0's mapping.
- Canonical rules 1, 2, 4, 5 and 9 are extended. The original phrasing
  is kept where it could be, so that only five old TRACE quotes strand.
- Eight new decode texts.
- Identity: the link fields are in the set-id preimage B and in the
  digest's H, with no formula change.
- The floor flag stays reserved.
- The freeze list is updated.
- First cards are byte-identical to before.

**Elsewhere in the spec:**
- §4: "One live chain per seed set".
- §5a: the slot table is fixed for the chain, with `create`'s new
  slot-table line.
- §9: Q28 and Q21 are closed, and the Mandatory follow-ups line is
  updated.
- `DRAFT_refugium_rotation.md` is marked superseded.
- The SPEC:21135 export parenthesis is corrected ("imports, inactive, to
  watch").

**Mechanism** (the new §5d, "Chains: addendum and successor cards", which
replaces the deferred §5d):
- **The two card kinds:**
  - an addendum, with σ_base computed as the chain's next free slot,
    new seats, and repeated parent values;
  - a successor, either carry-over or room.
- **What each successor kind may change**, and dropping a seat (AT89).
- **Rounds:** computed. **Letters:** which replacement `create` read
  (AT88, AT77).
- **The hot seat on a successor:**
  - the new child, the kept child, the stolen child, history;
  - AT80 to AT85;
  - AT77's hot forms.
- **Keys on a chain run**, and the kept-seat fingerprint check.
- **The room signal** (AT1, AT2).
- **Reading a chain:**
  - `--card` on decode, verify, member, address, current and
    `child --check`;
  - links and the not-linked texts (AT12), live and retired cards;
  - AT6 (including its `create` forms), AT7;
  - the contiguity check AT74, by verb;
  - seven chain-wide checks, with texts;
  - the stub check across a chain, AT10.
- **Reports** AT8 and AT9, including a dropped form and a new form.
- **Verify's seat-and-shape lines** AT11 and AT12.
- **`export` on a chain:** live, retired and carried lines, AT13, AT75.
  There is no export gate (the Core RPC fact is re-checked, §5).
- **The `--kits-updated` gate** (AT3, AT4) and registering to sign
  (AT5).
- **Fresh letters** (AT15, AT16).
- **The successor command's composition rule:**
  - inputs: `<card strings>` and `<chain flags>` (r8 I-3);
  - parts 1 to 7, where part 6 is `--shapes` for every room successor;
  - hot clauses and source lines with `yes|no`;
  - the exact meaning of "…". In J1, only AT80, AT81 and AT83 print
    its pieces.
- **AT76.**
- **The order of an addition and of a successor**, with AT14.
- **Kit sheets of a later card:** only new or changed seats' plates.
- **Kit notes:** AT1 or AT2, AT53, AT54; AT5 in co-signer kits.
- **`mr procedure`** (O30 = B): the name rule, the list, and the pages
  "For a co-signer" (AT55) and "For an heir" (AT56). `mr --help`
  appends them; fold I's pointers are unchanged.
- **The `--room` help** AT19.
- **`create`'s check order**, steps 1 to 10.

The §7 verbs get short later-card paragraphs that point to §5d, and the
synopses get the new flags.

**Status entry and TRACE:**
- The status entry "Fold J, slice J1" records every decision and holds
  18 numbered Build impact items.
- The TRACE section "Fold J, slice J1" has 154 RED rows (phase FJ1),
  with fixtures N, A, A2, AX, AY, S, SA, R, X, HN and HS defined
  exactly.
- Every J1 printed command and remedy has a row that runs it ("run what
  you print"): AT4, AT5, AT53, the order steps, AT6, AT10, AT12, AT74,
  AT80 to AT85, AT88, AT89, AT15 to AT16, r1 M6, the `--room` line and
  the no-key texts.

**Scope cut** (by the design note's section split: §2 = J1, §3 = J2,
§4 = J3):
- J1 writes these AT rows: AT1 to AT16, AT19, AT53 to AT56, AT74 to
  AT77, AT80 to AT85, AT88, and the new AT89.
- AT15/AT16 are taken into J1, for the successor and for addendum or
  room-added seats, because §2.1 itself refuses with AT15.
- AT17, AT18 and AT30 appear in J1 only as J1-OPEN Q1's interim texts.

## 2. Must-decide disposition table

There are 46 items: 29 (r7) + 16 (r8) + 1 (successor-role).
- Decided in J1: 30.
- J1-OPEN: 2.
- Moved to J2: 6.
- Moved to J3: 8.

Three r8 items are split, with part of each decided in J1 and part
moved.

| item | disposition | where / reason |
|---|---|---|
| r1 M1 | J1 | AT15 "given to this run" (§5d *Fresh letters*) |
| r1 M2 | → J2 | AT59 is the J2 page "Adding a person"; the owner rules (FU annotation: do not fold the fix verbatim) |
| r1 M4 | J1 | AT1/AT2's <r> is the chain's room over the cards given (*The room signal*); the reason is consequence C, since AT18 counts chain room |
| r1 M5 | → J3 | AT50 is lost-or-stolen |
| r1 M6 | J1 | refused with "give `--room`", never a carry-over and never promoted (*The successor*, the bullet on predecessors without the path convention); uses the reviewer's fix |
| r1 M7 | J1 | the order steps name the `--seat-check <set id>:@<i>=…` lines (*The order …*) |
| r1 M8 | J1 | the `--room` line leads the key refusal (*`--room` on `--supersedes`*) |
| r1 N1 | → J3 | AT48 |
| r1 N2 | J1 | *Reports*: "Display ids across a chain". This corrects N2's premise: P_k holds the Fingerprints TLV, so a seed replacement changes display ids, and the AT9 forms are designed for that |
| r1 N3 | → J3 | AT68 |
| r1 N4 | J1 | AT3 kept as written (reviewer: conservative) |
| r1 N5 | → J2 | T21 is J2 |
| r2 M-A | J1 | AT4 "each with its flag" |
| r2 M-B | J1 | AT74 x>y "; if you have none more, ask the sender" |
| r2 M-F | J1 | AT12's link line is keyed on the newer card of each link, whichever card is positional |
| r2 M-G | J1 | the room successor's x<y warning without its remedy clause |
| r2 M-H | → J2 | AT78 is J2's page |
| r2 N-B | J1 (moot) | design-note layout only |
| r3 N-3 | J1 (moot) | design-note layout only |
| r4 M-7 | → J3 | `--held` (the owner rules) |
| r4 M-9 | **J1-OPEN Q3** | needs a ruling (AT85's trigger) |
| r4 M-12 | **J1-OPEN Q4** | needs a ruling; `--hot` and `--hot-on` are refused under any option (consequence C: R-Q3 plus chain-wide rule 8) |
| r4 N-3 | → J3 | AT40 |
| r5 M-3 | → J3 | AT86 |
| r5 M-4 | J1 | AT15's seatless form spelled out |
| r5 N-2 | J1 | AT77's seatless ending cites the r4 fold's re-walk (cell 12), in §5d |
| r5 S-2 | J1 | AT16's list in `create` leaves out letters the run's `--seeds`/`--word1` give (fix candidate adopted) |
| r6 M-1 | J1 | AT15's seatless trigger needs `--replace @<h>` |
| r6 M-2 | J1 | AT15's second form in place of AT80 |
| r8 I-2 | J1 / → J2, J3 | parts (1) and (2) in J1 (part 6 for every room successor; <file> in card seats; the "…" clause dropped). Part (3), AT18, goes to J2; part (4), AT47, to J3 |
| r8 I-3 | J1 / → J3 | parts (1) to (3) in J1 (<card strings>, <chain flags>, AT6's `create` forms, also for `--addendum-to`). Part (4) (AT57, AT66, AT68) goes to J3 |
| r8 I-4 | J1 | dropping a seat (AT89), plus a kept seat's key. The fingerprint sentence is applied to **both** successor kinds, because the carried test compares only letters and rounds |
| r8 I-5 | → J2 | AT21's <seats> need O31's input |
| r8 I-6 | → J2 | AT29 `--network` |
| r8 M-1 | → J2 | §3.2's O28 text |
| r8 M-2 | J1 | `--hot-parent-passphrase yes\|no` in every source line |
| r8 M-3 | J1 / → J3 | AT5's <chain cards> in J1; AT48's half to J3 |
| r8 M-4 | J1 | superseded by I-4 (3) |
| r8 M-5 | J1 | a privacy replacement's letter is named by `--word1` or `--seeds` |
| r8 M-6 | J1 | "…" covers the hot device or one set up again from <P>'s same child |
| r8 M-7 | J1 | an addendum's new seat is never an existing seed (AT15) |
| r8 M-8 | J1 | `@<i>` is a card seat on every chain run |
| r8 M-9 | J1 (moot) | design-note text; §5d states `create`'s inputs and check order |
| r8 N-1 | → J3 | §4.5 |
| r8 N-2 | → J3 | AT47's root line |
| successor-role | J1 | the card holds no roles; `--role` is typed and today's refusals apply, with no remap (consequence C of "`--role`, typed as for any `create`"). Flagged for review |

FOLLOWUPS: the three source entries carry a Disposition bullet and are
`resolved 355f6377`. The moved items are listed in
`mr-fold-j2-spec-carried` and `mr-fold-j3-spec-carried`.

## 3. Open questions (J1-OPEN, each marked in the spec)

The spec writes each one as option A (recommended), pending the owner.

- **Q1. What J1's `create` does where the approved text is J2's.** The
  cases are:
  - no room (AT18);
  - no free letter (AT17);
  - `--root` or `--seat-map` with `--addendum-to` or `--supersedes`;
  - `--no-fingerprints` on a later card (AT30).

  Options:
  - **A (rec.)**: interim texts. AT18's and AT17's first sentences
    alone; AT30 whole; `--root` and `--seat-map` as parser conflicts.
    J2 completes them.
  - **B**: pull AT17, AT18 and AT30 whole into J1. AT17's page pointer
    then needs J2's page.
  - **C**: leave J1 unguarded. Not safe.
- **Q2. The journal template.** J1's order steps say "write the date in
  your journal", and design §5 says the first slice that prints such an
  instruction ships the template. Options:
  - **A (rec.)**: a `mr procedure` page "The journal" in J1 (entry
    fields, the never-hold list, J1's events). J3 adds pages 1, setup
    and retired material.
  - **B**: manual only.
  - **C**: drop the journal sentence from J1's texts and defer the
    template to J3.
- **Q3 (r4 M-9). AT85's trigger.** Options:
  - **A**: narrow (`--retire-child` of <P> at <j> or above, or a
    `--compromised` card naming the child).
  - **B (rec.)**: §5c's existing "at or above" retired check, another
    set's compromised children included. This is one code path and is
    strictly safer.
- **Q4 (r4 M-12 and the wire). An addendum's bundle list and hot
  flags.** Options:
  - **A (rec.)**: no bundle list on an addendum (decode refuses the
    bundle flag; the hot, retire, compromised and bundle flags are
    parser conflicts with `--addendum-to`).
  - **B**: the addendum repeats the parent's list exactly.
  - **C**: its own list, which allows a cheap hot wallet.
- **Q5. A room successor's horizon and bundle list.** The composed
  command prints no bundle or horizon flags. Options:
  - **A (rec.)**: inherit both; `--horizon` replaces; `--bundle-*` is a
    parser conflict.
  - **B**: take both from flags only, as a first card does. The printed
    command would then drop them.
- **Q6. A carry-over successor with no `--replace`.** Options:
  - **A (rec.)**: refuse, usage, with a remedy text.
  - **B**: allow it (a link-only card).
- **Q7. AT7 in the recovery verbs.** The AT7 row says "every verb …
  refusal", while recovery never blocks (SPEC; and AT74's split).
  Options:
  - **A (rec.)**: `export`, `member --for-spend`, `decode` and `current`
    warn and go on.
  - **B**: every verb refuses.
- **Q8. A room successor of two overlapping addenda that each add a
  seat.** This is found while writing: chain check 3 refuses, so the
  design note's "way out" fails here. Options:
  - **A (rec.)**: refuse, and the text ends "; a room successor cannot
    absorb both: start a new seed set …".
  - **B**: design a renumbering exemption.

## 4. Gate output

- `python3 scripts/trace-quote-check.py`: "3830 rows with a Quote
  column: 3209 quote spec text, 621 cite none; 192 rows with a quote the
  spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale
  allowlist entries; 0 unparsed". Exit 0.
  - The allowlist gains exactly 5 entries, all stranded by the grammar
    or canonical rule 1: `m4_hdr_flag_bit11_position`,
    `m4_hdr_reserved_successor_flag`, `m4_hdr_writer_reserved_zero`,
    `m4_hdr_rounds_without_convention_refused` and
    `fi_card_canon_1_successor_addendum_floor_refused`.
  - The TRACE intro lists them as rows that J1's build rewrites.
- `python3 scripts/test_trace_quote_check.py`: "Ran 22 tests … OK".
- `cargo build --locked`: Finished, exit 0. `mr 0.1.0-dev (8f6c9148)`
  before the commits; the spec commits do not touch code.
- **Flags.** Each J1-printed command's flags were checked against that
  verb's `--help` at this build. Result: OK.
  - Resolved per verb: address 9/11, member 10/12, verify 5/6, export
    6/6, decode 1/2, current 4/5, child 3/4, upgrade 1/1, create 38/43.
  - Expected-absent (new in J1):
    - address and member: `--card`, `--kits-updated`;
    - verify, decode, current and child: `--card`;
    - create: `--addendum-to`, `--supersedes`, `--replace`, `--card`,
      `--no-other-addenda`;
    - the verb `procedure` (`mr procedure` → "unrecognized
      subcommand").
  - Mentioned but not a J1 verb's flag: `--held` (J3) and
    `--root-first-card` (J2), in disposition and "never" lists.
- **Row names.** All 154 `fj1_*` rows are unique, and none clashes with
  an existing row.
- **External facts:**
  - Bitcoin Core `importdescriptors` `active` text and its default
    false: re-checked on `bitcoin/bitcoin` master
    `src/wallet/rpc/backup.cpp`.
  - BIP-39 letter word ranges (A abandon…avocado … P useless…zoo):
    checked against the bip39 2.2.2 crate's English list, a copy of
    BIP-39 `english.txt`; the upstream file was not fetched.
- Spec numstat: +1575/−94. TRACE: +244.

## 5. What a reviewer should focus on

1. **The scope cut.** J1 includes AT15 and AT16, applied to addendum
   and room-added seats too, along with the full composition rule. J2
   and J3 rows and insertions were moved. Check that the J1 build is
   safe on its own given Q1.
2. **Author decisions beyond fix texts** (each a consequence argued in
   the text; the reviewer should check that none is really a design
   choice):
   - AT89's fingerprint check applied to carry-over kept seats;
   - verify's chain-run seating (seeds or plates that fill only another
     card's seat are not refused, and AT12 reports them);
   - AT11's "sits in no shape of this card" form;
   - AT9's "new on this card" form;
   - the `export` chain lines;
   - the decode link lines;
   - `current`'s later-card line;
   - `--kits-updated` on a first card must equal its digest;
   - kit sheets list only new or changed seats' plates (from design
     §2.6);
   - AT53 only in kits that print today's check line (helper: no
     `--seeds`; sealed/executor kits: AT1/AT54 only);
   - the `mr procedure` name rule;
   - AT80's quoted "In every form, <len> …" sentence read as a filling
     rule, not a printed line;
   - a dropped top seat's number may be reused by a later addendum at
     round 0 (with a fresh letter);
   - the role ruling.
3. **The successor and hot-seat texts** in §5d against design §2.1 and
   §7.2: AT77, AT80 to AT85, the source lines, and the check order
   (steps 8 and 9: letters before the hot checks, because AT82 needs
   @p's successor letter).
4. **The new chain-wide check texts and their order** (check 3,
   new-seat numbering, now runs before the TLV checks; see Q8).
5. **The TRACE fixtures.** Can a Sonnet implementer build N, A, S, R,
   HN and HS from them? Are the expected texts exact? Rows that need
   computed values (X0, X1, digests) say so.
6. **Line-level:** §3's canonical rules now append addendum clauses
   while keeping the old phrases. The §7 verb paragraphs use a
   "**later cards** … Otherwise —" lead-in.
