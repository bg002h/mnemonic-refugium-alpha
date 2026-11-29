r1: 1C/11I/18M/2N

# Fold J slice J1 spec, review r1 (independent, adversarial)

Reviewed: branch `spec/fold-j1` at `6c66b23d`, the whole J1 diff
`8f6c9148..HEAD` of `design/SPEC_refugium_mr1.md` (§3 *Shapes* edits, §4, §5a,
§5d L19774-21013, §7 later-card paragraphs, §9), the 160 `fj1_` TRACE rows
(`design/TRACE_mr_v0_1.md` L6062-6311), and the J1 FOLLOWUPS entries.
Reviewer: Opus, high effort. Read-only; nothing committed.

Checked by running: `cargo build --locked` (OK); `mr --help`, `mr create --help`,
`member`, `address`, `verify`, `decode`, `current`, `export` and `child --help`
(flag tables below); `mr verify --digest 0123456789abcdef` (exit 2: `<mr1>...`
required); BIP-39 English ranges 128·L … 128·L+127 from `vendor/bip39`
(AT16's list in `fj1_add_letter_used_refused` matches all 13 ranges);
`export`'s `"active": false` in `crates/mr-codec/src/export.rs:95` (matches
AT75); Bitcoin Core `importdescriptors` `active` (default false, "Set this
descriptor to be the active descriptor for the corresponding output
type/externality") and `getnewaddress`/`getrawchangeaddress` drawing only from
active descriptors: AT75's citation is correct. Hot paths in TRACE
(`m/270028'/1'/34'` for @2 at round 1, `/32'` for @0 at round 1, `/2'` for
@2 at round 0) match `(32·r + i)'`. The chain-index arithmetic of
`fj1_add_member_chain_formula` (4, 40, 38) and the room numbers (16, 15, 14)
are correct.

Origin tags: **[J1-author]** = `355f6377` / `8322db90`; **[fold]** = `6b00d5dc`
/ `49b9ba7a` / `6c66b23d` (`git blame` on each cited line).

Fold accounting: this is r1, so no finding comes from a previous round's fix
commit. Of this round's findings, 1 I (I-10) and 1 M (M-12) come from the
open-question fold (`6b00d5dc`/`49b9ba7a`, Opus high); the rest come from the
J1 author (`355f6377`/`8322db90`, Opus high).

---

## Critical

### C-1 [J1-author]. A kit first set up by a later card holds no mk1 plate for the chain's other seats, so its holder, an heir included, cannot derive any address of a shape that uses a parent seat

- **Where:** SPEC L20920-20930 (*Kit sheets of a later card*: "a sheet lists
  only the plates of the new card's **new seats** (an addendum) or **changed
  seats** (a successor …) … every other plate a kit holds stays in it");
  TRACE L6239 `fj1_add_kit_sheets_new_seats_only` ("each kit lists mk1 plates
  for seat @3 only …, G's ms1 plate in Dan's kit"); L6236 `fj1_add_at5_runs`.
- **Failure:** §5c *Kits by role*'s one rule (SPEC L15006-15010) is "a kit
  holds the ms1 plates of the letters its `--role` lists, the card, and one
  mk1 plate for every other seat", because "an address needs **every** xpub
  of the script". J1 overrides it for later cards with "only the new seats'
  plates", on the stated assumption that "every other plate a kit holds stays
  in it". That assumption fails for every kit the later card **creates**:
  `--role` is typed afresh on every `create` (§5d "`--role`"), and a new
  person comes in on an addendum with a new seat (fixture A: `--role
  dan=cosigner:G`). Dan's kit then holds G's ms1 plate and nothing else: no mk1
  plate for @0, which A's only shape `wsh(multi(2,@0,@3))` needs, and §5d never
  gives him N's card either ("Put this addendum and its plates in every kit"
  covers only kits that already exist). Dan cannot run `member --as policy`
  (AT5), `address` or `export` on A. Give the same addendum `--role
  erin=heir:G` instead and the heir's kit cannot find A's funds at all. That
  is the unrecoverable-funds harm §4 exists to prevent, and it is reachable in
  the J1 build. `fj1_add_at5_runs` cannot pass against the spec as written.
- **Fix (fold text, *Kit sheets of a later card*, after "keeps passing the
  stub check across a chain"):** "A kit whose role name no card given to the
  run's kits held before is not known to `mr`; so each sheet also lists,
  under the heading "if this kit is new to this set", an mk1 plate for every
  other seat of the chain that its role does not hold and that a shape of the
  live chain uses (as §5c's rule gives it, minted with the stubs of every card
  given whose shapes use the seat), and a copy of every card given to the
  run; a kit that already holds this set's plates sets those aside." Add a
  TRACE row: Dan's kit sheet lists @0's plate under that heading, and
  `fj1_add_at5_runs` runs with it. (If the owner prefers "a new person always
  comes in by a room successor", that is a design change: refuse a `--role`
  whose letters are only new seats' letters on `--addendum-to`, and route it
  to J2.)

---

## Important

### I-1 [J1-author]. AT4 and AT5 cannot run at the kit they are printed for: no `--seeds` and no own-seat record, and no key for the hot seat

- **Where:** SPEC L20566-20583 (AT4: `--keys KIT_PLATES KIT_SEAT_CHECKS`,
  "KIT_PLATES this kit's mk1 plates") and L20584-20594 (AT5: `--keys
  KIT_PLATES <chain cards>`); TRACE L6234 `fj1_add_at4_runs` ("KIT_PLATES
  Alice's kit's plates … exit 0"), L6236 `fj1_add_at5_runs`.
- **Failure (followed literally):** a kit holds no mk1 plate for the seats
  whose seeds it holds (§5c, L15006-15010), and a seed never comes from
  `--keys`. (1) AT4 is printed by `create`, to the creator. Alice
  (`creator:B`) runs `mr address A … --keys <C, F, G plates> --seat-check …`,
  and seat @0 (B), which shape 0 uses, has no key, so `address` refuses.
  `fj1_add_at4_runs` cannot reach exit 0. A creator who holds every seed has no
  mk1 plate at all, so the printed `--keys --seat-check …` is a clap usage
  error. (2) AT5's whole point is "the signer holding seat @<i>", which is
  exactly the seat that kit has no plate for, so every AT5 line fails at its
  own kit. (3) On a successor of a hot-seat card, AT4 for the shape that uses
  @<h> has no hot key: §5c gives no kit an mk1 plate for the hot seat, and
  AT4 prints no device record and no `--seeds`. Today's kit commands carry
  `--seeds "THEIR_OWN_SEED"` or `"THEIR_DEVICE_RECORD"` (SPEC L14917-14937;
  `kits.rs:2635`). AT4 and AT5 dropped them.
- **Fix:** AT4: "… `--index I --seeds "KIT_SEEDS" --keys KIT_PLATES
  "HOT_RECORD" KIT_SEAT_CHECKS --kits-updated <d> …`, … KIT_SEEDS this kit's
  seeds (words or ms1 plates, one quoted value each), HOT_RECORD, printed only
  when shape <k> uses the hot seat, the `[fingerprint/path]xpub` record the hot
  device exports at <hot path>, …, leaving `--keys` out when this kit holds no
  plate and no record". AT5: "… `--for-spend --as policy --height H --time T
  --keys KIT_PLATES "SEAT_RECORD" <chain cards>`, … SEAT_RECORD the
  `[fingerprint/path]xpub` record this signer exports at <path>, seat @<i>'s
  path …". Re-pin both TRACE rows with the fixture's real kit contents.

### I-2 [J1-author]. Printed commands put a chunked card's strings unquoted into one-value flags, and the extra strings then parse as positionals

- **Where:** SPEC L20578-20581 (AT4/AT5 `<chain cards>` "`--card <strings>`"),
  L20655-20660 (<card strings>, <chain flags>), L20684 (part 1 "`mr create
  --supersedes <card strings> <chain flags>`").
- **Failure:** `--card`, `--supersedes`, `--addendum-to` (and `export --card`,
  `export.rs:37`) take one value per occurrence. A chunked card is several
  strings, and §3 notes that two shapes are already 2 chunks (journey J4's
  card). Printed unquoted, `--card mr1aaa mr1bbb`: in `mr address`, `mr1bbb`
  joins the variadic positional `<mr1>...`, so the positional card gains a
  chunk of another card and the run fails. In `mr create --supersedes mr1aaa
  mr1bbb …`, `mr1bbb` binds to `[template]` (`mr create [OPTIONS]
  [template]`), which J1 refuses with `--supersedes`. §7 says "a chunked card
  in one quoted value" is split (L22548), but no J1 text says that mr quotes
  what it prints.
- **Fix (after §5d's opening conventions, L19789-19793):** "A card's strings
  printed as one flag's value (`--card`, `--supersedes`, `--addendum-to`) are
  printed in one double-quoted value, separated by spaces, when the card has
  more than one string; as a positional they print bare." Add the same gloss
  to AT53 and the co-signer page for `MR1_CARD` ("one quoted value each, a
  chunked card's strings together"). Add a TRACE row that runs AT4 on a
  2-chunk card.

### I-3 [J1-author]. The <chain flags> rule omits `--no-other-addenda` when every other card given is retired, so the composed command is refused

- **Where:** SPEC L20657-20660 ("`--card` with each other card the run was
  given, retired cards included, or `--no-other-addenda` when it was given
  none") against step 4 L20952-20959 ("unless a card given with `--card` is
  an addendum of the live base card, `--no-other-addenda` is required").
- **Failure:** take a run given S (live) and N (retired). <chain flags> is
  `--card N`, so the command prints `mr create --supersedes S --card N …`,
  and step 4 refuses it (usage, exit 2). J1 decides this rule (r8 I-3 parts 1
  to 3) and J2's AT18/AT21 and J3's AT47 print it as a whole command. TRACE
  `fj1_succ_rounds_computed` (L6248) writes the same command and leaves the
  flag to "…".
- **Fix:** "<chain flags> is `--card` with each other card the run was given,
  retired cards included, then `--no-other-addenda` when none of them is an
  addendum of the live base card." Spell out `--no-other-addenda` in L6248.

### I-4 [J1-author]. A successor's kind is not on the card, yet `decode`, `export` and `verify` must apply the kind's matching rule; a carry-over read without an absorbed addendum is also undecided

- **Where:** SPEC L20437-20454 (*Reports*: "A carry-over successor's shape k
  replaces the chain's shape k in σ order … A room successor's shape replaces
  the chain shape with its display id"), L20508-20517 (`export`'s "for each
  carried shape of a given carry-over successor"); TRACE L6191, L6205.
- **Failure:** both kinds set the same successor flag, and R (a room
  successor with N's shapes) has the same S_total as N (18), so `decode SUCC
  --card PRED` and `export` cannot tell which rule applies. The two rules
  disagree once a room successor reorders, adds or drops shapes. Read R2
  (L6192) by the σ-order rule and its new shape 1 is "replaces shape 1 of card
  N". Take a room successor whose added shape uses only a new seat, which is
  on no predecessor card and so is "not changed" by the carried test: it reads
  as "carried over, same addresses". That `export` line then tells an heir
  that funds still at the old card's addresses are "scanned on both cards".
  Also undecided: `decode SA --card N` without A (SA has 3 shapes, the chain
  given has 2), where shape 2 has no "chain shape k".
- **Fix:** add to *Reports*: "A reader (`decode`, `export`, `verify`) takes a
  successor as a carry-over when its S_total equals its predecessor's and its
  first Σ S_k slots hold, in σ order, a shape for every chain shape given,
  each with the same σ range; otherwise as a room successor. A carry-over
  shape whose chain shape is on a card not given prints "shape <k> (id <id>):
  its chain card was not given" and no AT8 or AT9." Or put the kind in the
  wire (a bit in the successor link). That is a wire decision, J1's by R-Q1.
  Add a row: R2 and a reordered room successor read by `decode`/`export`.

### I-5 [J1-author]. `--seat-check` in a chain run is undecided, and AT53 depends on it

- **Where:** SPEC L20502-20506 (*Seating in a chain run*, silent on
  `--seat-check`); §7 L22617-22619 ("A value without `<set-id>` is accepted
  only on a run given one card … on a run given several cards it is a usage
  error"); AT53 L20826-20833; TRACE L6289 `fj1_kit_at53_runs` (exit 0).
- **Failure:** AT53 runs `mr verify NEW_CARD --card MR1_CARD … THEIR_KIT_SEAT_CHECKS`
  with the old kit's values, which name the old set (`--seat-check
  <idN>:@0=…`, `kits.rs:3262`), so they name a `--card` card and not the
  positional one. Nothing says whether such a value is checked (at which
  card's seats and rounds), ignored, or refused. It is also unclear whether a
  chain run is "several cards", which would make an unprefixed value a usage
  error on `verify`, `member` and `address` with `--card`. Different readings
  give different exit codes for the row.
- **Fix (append to *Seating in a chain run*, and to `member`/`address`):**
  "In a chain run a `--seat-check` value is checked against the card its set
  id names, at that card's seats, rounds and keys, as a one-card run of that
  card checks it; a value naming no card given is ignored with today's
  warning; a value without `<set-id>` names the positional card." Pin it in
  `fj1_kit_at53_runs`.

### I-6 [J1-author]. An addendum's seat-check values need every seat's key, but `create --addendum-to` takes keys only for the seats its shapes use

- **Where:** SPEC L20039-20041 ("`create --addendum-to` takes a key for every
  seat its shapes use"), L19851-19854 (the seat map covers 0 … m_a − 1),
  L20788-20789 and L20929 (A's kit sheets carry `--seat-check <idA>:@<i>=…`);
  §7 `member` L26822-26823 ("Every seat of the card counts in the wallet
  half, keyed or not").
- **Failure:** A covers seats 0 … 3, and its shape uses @0 and @3. Seats @1
  and @2 are on A's seat map but no `--keys` is taken for them, so `create`
  cannot compute A's wallet halves. If it computes them over the used seats
  only, every later run on A that gives keys only for @0 and @3 meets the
  wallet-half definition over all four seats, and §7's rule then says "checks
  nothing: seat @<j> has no key in this run". The seat tie is silently gone on
  every addendum that leaves a parent seat out.
- **Fix:** "On an addendum, a seat check's wallet half counts the seats its
  shapes use, in ascending card-seat order, each with the key that fills it
  in the run; a seat no shape of the card uses is not a seat of the check."
  Add it in §5d *The addendum* and in §7 `member`'s wallet-half sentence. Add a
  row: A's value computed by `create` equals `verify A --card N --keys <@0,
  @3 plates>`'s value.

### I-7 [J1-author]. Pubkeys TLV on later cards is undecided, and chain-wide check 6 then refuses any addendum of a Pubkeys card

- **Where:** SPEC L20402-20408 (check 6, "each card seat's Fingerprints and
  Pubkeys entries present in every shape of the chain that uses the seat");
  L21009-21013 (the later-card rule covers the Fingerprints TLV only, [fold]);
  L20714 ("unless the predecessor's Pubkeys TLV keys it (a card `create`
  made has none)").
- **Failure:** an `upgrade` card with the path convention and `--room` > 0
  (allowed, AT19) may carry a Pubkeys TLV. `create --addendum-to U` has no
  rule saying it writes Pubkeys entries for the parent seats its shapes use.
  If it writes none, check 6 ("entry is in shape j of card U but not in shape
  k of card A") refuses every addendum of U at step 10. It is also unsaid
  whether a carry-over successor of U writes the replaced seat's new key into
  the Pubkeys TLV, keeps the old entry (a wrong key on the card), or drops it
  (check 6 then fails against the absorbed shapes).
- **Fix (after the Fingerprints sentence at L21009):** "When the card a later
  card follows carries a Pubkeys TLV, the later card writes, in each shape, the
  Pubkeys entry of every seat that shape uses: a kept seat's as the chain has
  it, a changed or new seat's from its key in the run; it writes none
  otherwise." Add rows on an `upgrade --room 4` card with Pubkeys.

### I-8 [J1-author]. An addendum's m has two definitions, and "m > 16 refused" now covers every addendum

- **Where:** SPEC L10603-10605 ("m under seat = letter and K ≥ 2, **or on an
  addendum,** is 1 + the highest card seat any shape maps …; m > 16
  refused") against §5d L19846-19848 ("m_a is the addendum's m: written in its
  seat map, or under seat = letter 1 + the highest card seat …") and check 2
  ("at most 32 card seats", L20389).
- **Failure:** rule 5's first clause covers only the new seats on an addendum
  (L10612-10614), so a written seat map can cover parent seats above every
  seat its shapes use. Two encodings of one addendum (m = 3 or m = 1 for a
  shape on @0 of a 3-seat parent) then get two set ids, unless decode pins m
  to 1 + the highest mapped seat. §3's sentence pins it, but §5d says m is
  written. And "m > 16 refused", which made sense only under seat = letter, now
  reads as applying to every addendum, which contradicts the 32-card-seat
  chain limit.
- **Fix (§3, L10603):** "**m under seat = letter and K ≥ 2** is 1 + the highest
  card seat any shape maps …; m > 16 refused. **On an addendum**, m (written,
  or computed under seat = letter) must equal 1 + the highest card seat any of
  its shapes maps, canonical rule 5 ("malformed: …"), so its seat map never
  lists a parent seat above every seat its shapes use; m > 16 is refused only
  under seat = letter." Align §5d L19846-19848, and add a decode row.

### I-9 [J1-author]. The round of a room successor of a card without the path convention is undecided

- **Where:** SPEC L19899-19905 (such a predecessor has only room successors)
  and L19983-19988 ("1 + the highest round that seat … has on any card given
  …; a seat on no card given … gets round 0"); TRACE L6252
  `fj1_succ_no_path_convention_then_runs` ("a room successor with the path
  convention", round unstated).
- **Failure:** an `upgrade` card at explicit (BIP 48) paths has no rounds
  field, since rounds need the convention (`m4_hdr_rounds_without_convention_refused`).
  Its seats are on a card given but have no round, so the computed round is
  either 0 (path `m/Pr'/coin'/i'`) or 1 (`(32 + i)'`). Each choice gives a
  different card, paths, AT76 text and kit sheets.
- **Fix (append to *Changed seats and rounds*):** "A seat on a card without the
  path convention has no round; it counts as round −1, so its seat on a
  successor gets round 0." Or the owner picks 1. Pin the expected AT76 paths
  in L6252.

### I-10 [fold]. Q3's `--compromised` input is unbuildable for the chain's own cards and is not covered by any row (author gap (c))

- **Where:** SPEC L20136-20141 (Q3 B: "the child of a card given with
  `--compromised` (another set's included)"), L20232-20233 (AT85's <input>
  "set <id>, given with `--compromised`"); §5c L17439-17442 ("The card must
  also be given as `--sibling` or `--bundle-card`; `create` refuses the flag
  otherwise"); §5d L20025-20027 (a `--sibling` equal to a chain card "is read
  as that card, not as a sibling"); `--bundle-card` is refused with
  `--supersedes` (L19921-19922).
- **Failure:** "another set's included" implies the chain's own cards count
  too. But the only way to give the predecessor (a lost hot device's card)
  with `--compromised` is `--sibling`, and that `--sibling` is read as the
  chain card. Whether `--compromised <idHN>` is then accepted or refused by
  §5c's rule is undecided, and on a room successor that keeps the child, that
  decision is the difference between AT85 and keeping the thief's child at a
  new round. No TRACE row runs the `--compromised` form of AT85's <input>, for
  any set (author gap (c)). Grade: Important.
- **Fix:** "On a `--supersedes` run, `--compromised` may name the
  `--supersedes` card or a `--card`, which need not also be given as
  `--sibling`; a card of another set it names must be a `--sibling`, as §5c
  says." Add rows to `fj1_hot_at85_then_runs`: (i) `--compromised <idHN>` on
  HN's room successor gives AT85's first form "retired by set <idHN>, given
  with `--compromised`"; (ii) a sibling X2 whose child entry names B/24/3,
  given `--sibling X2 --compromised <idX2>`, gives the second form.

### I-11 [J1-author]. The room successor's positional-template refusal has no text, and it collides with the carry-over custom text

- **Where:** SPEC L19931-19934 ("a positional template and
  `--template-preset` are refused with `--supersedes`, usage, exit 2", no
  text); L19943-19950 (carry-over: "`<flag>`: a carry-over successor takes …",
  "<flag> the first such flag"); step 1 L20933-20943 (clap conflicts first);
  TRACE L6253 expects the custom text for a positional template and for
  `--template-preset`.
- **Failure:** written as a clap conflict (step 1), the refusal pre-empts
  L6253's custom text. Written as a custom check, it needs a room-successor
  text that the spec does not give. And `<flag>` for a positional template
  has no defined spelling: the template text itself, or "a positional
  template"?
- **Fix:** "With `--supersedes`, a positional template and `--template-preset`
  are refused after argument parsing, usage, exit 2: without `--room`, with
  the carry-over text, <flag> "`--template-preset`" or "a positional template"
  (printed unquoted); with `--room`, "`<flag>`: a room successor takes every
  shape from `--shapes <file>`, in card seats"." Add the room-successor case
  to L6253's sibling row.

---

## Minor (one line each)

- M-1 [J1-author] SPEC L20786, L20797: the orders say "run `mr verify --digest <d>`", which as printed is a usage error (`<mr1>...` required, checked); TRACE L6213 and L6238 run `mr verify A --network testnet --digest <dA>` instead. Print "`mr verify <card strings> --network <net> --digest <d>`".
- M-2 [J1-author] SPEC L20180-20186 vs L20631-20642: AT80's seatless form ends with AT16's list even when no letter is fresh (the list is empty); say so, or print AT17's sentence there.
- M-3 [J1-author] SPEC L20253-20256: AT2 on a **retired** addendum names its retired parent's set id as the one "an additional addendum card … names"; use the live base card's set id.
- M-4 [J1-author] SPEC L10612-10621: on an addendum with the convention flag cleared, canonical rule 1 and rule 2 both trigger at bit 5, and the precedence is unstated; TRACE L6158 assumes rule 1.
- M-5 [J1-author] TRACE L6084-6088: the "Files" list has no file for `fj1_decode_*`, `fj1_verify_*`, `fj1_export_*`, `fj1_stub_*`, `fj1_child_*`, `fj1_proc_*`, `fj1_later_card_*`, `fj1_current_*` or the flag rows; `fj1_chain_*` mixes codec rows and CLI (`mr verify`) rows, but `fj1_chain.rs` is listed as codec. Test names are `<file>::<row>`, so the gate filter needs the file.
- M-6 [J1-author] TRACE "Counts per phase": no FJ1 row, and the Total is not updated for the 160 rows.
- M-7 [J1-author] TRACE fixtures under-specified: L6275 replaces B with J but keeps `alice=creator:B,D` (a role refusal blocks the "exit 0" run); L6282 replaces D with K while `bob=heir:D`; L6248 leaves `--no-other-addenda` to "…"; L6224 does not give the six distinct addendum templates (chain check 5); L6198 says "N's four plates" (N has three seats).
- M-8 [J1-author] Text-only pins of runnable commands: L6271 `fj1_succ_at4_at5` (S's AT4/AT5 never run), L6264 `fj1_succ_order_and_at14` (the order's commands), L6276 (AT80 seatless H-N branch with LETTER), the `--room` line's remedy (L19953-19959), the carry-over flags refusal's remedy, and AT30's remedy.
- M-9 [J1-author] SPEC L19903-19905: "give `--room` (16 keeps the default room)" followed literally leads to the room-without-`--shapes` refusal; AT84's `--room` remedy (L20221-20222) likewise. Name `--shapes <file>` in both; TRACE L6282's "each remedy run: exit 0" needs inputs the remedies don't name.
- M-10 [J1-author] Author gap (a), TRACE L6284: plausible by §5c (floor 3 from `--retire-child B/24/3`, the search takes the first free index above 3); the row should state the expected new child (e.g. "B/24/<first free ≥ 4>") rather than just exit 0.
- M-11 [J1-author] Author gap (b), TRACE L6229: buildable within J1's limits (HS has 2 shapes, so up to 6 addenda; 12 new seats fit 16 letters and ≤ 16 seats per card), but the construction ("built as `fj1_add_no_free_letter_refused`'s chain, over HS's seats") is left to the implementer; give the addenda and their templates. L6227 has the same problem ("hand-built" over X and three addenda: CLI-made or codec-built?).
- M-12 [fold] FOLLOWUPS `mr-fold-j-design-r7-must-decide` disposition still lists r4 M-9 and M-12 as "open, J1-OPEN … Q3 and Q4"; `49b9ba7a` resolved them but did not update this entry.
- M-13 [J1-author] SPEC L20431-20435: AT10 fires when "stubs are all another card's", which `mr` cannot know; a foreign set's plate on an addendum read alone gets "minted for the parent card"; `export`'s AT10 policy (refuse or warn) is unstated.
- M-14 [J1-author] SPEC L20195-20200: AT81's trigger excludes `--hot-child <P>:<len>` given with no source; say it falls to today's §5c refusal (H-K says AT80 explicitly).
- M-15 [J1-author] SPEC L20273-20277: on a forked chain, an addendum whose `parent_set_id` is the pred_set_id of two given successors links to which? Undecided (AT7 warns in recovery verbs and goes on).
- M-16 [J1-author] SPEC L20066-20068: `@<p>` is "the seat `<P>` fills", but a hot parent can fill two seats under `--same-seed`; the parent's fate when one of them is replaced is undecided.
- M-17 [J1-author] SPEC L20046-20051: the chain-run no-key text follows the spec's first-card form, but the code prints a different first-card form (`create.rs:1207`, "--keys @j=KEY … (KEY: an mk1 plate or …)"). This drift predates J1, but J1 pins one form for chain runs only.
- M-18 [J1-author] SPEC L19842-19846: an addendum file that skips seat numbers (new seats starting @5 when the next is @3) could be refused by chain check 3 or by canonical rule 5's new-seat clause; which `create` prints is undecided.

## Nits

- N-1 SPEC L19899: "(`--room`, default 16)": `--room` takes a value and is what makes a room successor, so "default" reads as optional. Say "`--room n`, 16 keeping the default room".
- N-2 TRACE L6197 `fj1_verify_at11_addendum_parent_seats` and L6198 quote the same line number (L20433) for two different quotes.

---

## Mandatory check 1: create-input and flag table (real CLI at `6c66b23d`)

| printed command (spec) | flags today (`--help`) | J1-new flags | missing required / parse problem |
|---|---|---|---|
| AT4 `mr address <card strings> --network --shape --epoch --slot --index --keys … --kits-updated --height --time <chain cards>` | all exist but `--kits-updated`, `--card` | `--kits-updated`, `--card` (listed) | no `--seeds`/own record or hot record (I-1); chunked `--card` unquoted (I-2) |
| AT5 `mr member … --shape --epoch 0 --slot 0 --for-spend --as policy --height --time --keys KIT_PLATES <chain cards>` | all exist but `--card` | `--card` | own seat has no key (I-1); empty KIT_PLATES leaves a bare `--keys` (usage); I-2 |
| AT53 / co-signer page `mr verify NEW_CARD --card MR1_CARD --network --seeds --keys … --seat-check …` | exist but `--card` | `--card` | `--seat-check` semantics in a chain run (I-5); MR1_CARD quoting (I-2) |
| AT3 / AT4 / orders `mr verify --digest <d>` | exist | — | `<mr1>` missing, exit 2 (M-1) |
| AT6 remedy `--kits-updated <d'>` on `address`/`member` | — | listed | runs (L6185) |
| Successor command part 1 `mr create --supersedes <card strings> <chain flags> [--network]` | `--network` global | `--supersedes`, `--card`, `--no-other-addenda` | <chain flags> without `--no-other-addenda` (I-3); unquoted chunked card binds to `[template]` (I-2) |
| part 4 `--replace @i --keys @i=KEY --word1 @i=WORD1` | `--keys` (multi), `--word1` (Vec, repeatable) | `--replace` | parses |
| H-K/H-S/H-N/H-R `--hot-child X:len [--first-hot-child X]`, sources `--seeds`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase yes\|no`, `--hot-parent-fp` | all exist (create) | — | parses; `<fp>` printed raw by design |
| `mr child --check … --card` | `--check`, `--letters`, positional | `--card` | parses |
| `mr procedure [<name>]` | verb absent | listed (new verb) | — |
| `--retire-child`, `--compromised` on successor runs | exist | — | `--compromised` needs `--sibling` today (I-10) |

## Mandatory check 2: case table, undecided cells only (decided cells omitted)

| rule | case | status |
|---|---|---|
| kit sheets of a later card | a kit the later card creates (new role) | undecided, C-1 |
| AT4/AT5 | run at a seed-holding kit; shape with the hot seat | unrunnable, I-1 |
| successor reports | kind of a given successor; absorbed addendum not given | undecided, I-4 |
| seat check | value naming a `--card` card; unprefixed value in a chain run | undecided, I-5 |
| seat check | addendum with parent seats no shape uses | undecided, I-6 |
| Pubkeys TLV | addendum or carry-over of a Pubkeys card | undecided, I-7 |
| addendum m | written m > 1 + highest mapped; m > 16 | conflicting, I-8 |
| rounds | room successor of a no-convention card | undecided, I-9 |
| hot seat, room successor keeps child | `--compromised` naming the predecessor | undecided, I-10 |
| room successor | positional template or preset text | undecided, I-11 |
| forked chain | addendum linked through two successors | undecided, M-15 |
| decode | precedence of canonical rules 1 and 2 at bit 5 | undecided, M-4 |
| AT80 seatless | no fresh letter, `--hot-child` absent | empty list, M-2 |

All other cells checked (addendum σ_base, room, AT1/AT2, links, live and
retired, AT6, AT7 refuse/warn per verb, AT74 by verb and by kind, chain checks
1 to 7, AT10, AT11, AT12, gate and `--for-spend`, fresh letters and AT15/16/17,
AT76/77/88/89, AT80 to AT85 order, Q1 to Q8) are decided by the quoted text.

## Mandatory check 5: external facts

BIP-39 ranges: correct (computed). Core `importdescriptors` `active` and
active-only address draws: correct. BIP-32 hardened `(32·r + i)'`: within
2^31. BIP-85 child notation `<P>/<len>/<j>`: consistent with §5c. No new
codex32 or BIP-388 claim in J1.

## Design concern (ungraded)

A room successor given `--hot-child <P>:<len>` with no `--retire-child` and no
`--compromised` keeps the predecessor's child at a new round silently. AT81
(printed only when `--hot-child` is missing) does not mention theft as AT84
does. A user who rolls over after losing the hot device, without J3's verb,
puts the thief's child on the new card.

1 / 11 / 18 / 2
