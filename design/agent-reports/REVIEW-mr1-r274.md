# REVIEW-mr1-r274: spec fold "Seat advice simplified"

- Diff reviewed: `git diff cac9fa0b 7a2c450a` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md, scripts/trace-quote-allowlist.txt), branch
  `claude/spec-thread-4-vlz8ap`.
- Inventory: `/mnt/project-files/handoffs/r8/seat-advice-inventory.md`
  (60 texts, 24 REPLACE, 36 KEEP).
- Build read at `d5e3616f` (code `e85efe53`) with `git show`; md-cli 0.20.3
  read in `/home/claude/descriptor-mnemonic/crates/md-cli` (the version the
  spec cites).
- Owner ruling 2026-10-06 21:25 UTC: Critical and Important only.
- Line numbers below are of the spec at `7a2c450a` unless marked.

## Checks that passed (no finding)

- **Lens 1, safety.** For every replaced text (A2-A7, A9-A12, A14, A15,
  B1-B8, B10, B11, C1, C2) the refusal's condition, place in the order of
  the run and exit code are unchanged in the new text. Only the advice
  tails changed. Nothing that refused before passes now. That covers the
  letter refusal L12775, the mixed md1 L14483 (still at admission), check
  (f) L16180-L16207, *Keys* L20591-L20671, the hot seat L20700-L20731,
  §4's off-path keys, ties and plates L10981, L11114-L11130 and
  L11229-L11285.
- **Lens 5, rulings.** These stand: Q38 (`00000000` kept and never
  compared), "Refuse mixed md1", R8-1 (the procedure's preamble), R7-1
  (seat checks), "On the label", "Keyed seats only" (bag step kept), the
  hot/cold guardrail and "Keep uncapped" (untouched). E56 choices 7, 8, 13
  and 14 were build "Choices for the owner" that the owner never ruled on.
  The errata's E56 sections list them as pending, and the old spec text
  said "owner choices 7, 8, 13 and 14, pending the owner". Letting them
  lapse overrides no ruling, and the fold also lists them under FOLLOWUPS
  "Owner calls open".
- **Lens 6.** The §4 entry's spec line citations land on the cited text.
  Build citations at `e85efe53` (main.rs L39/L90/L111, plates.rs L1112,
  L1139, L1287, L1356, L1414, L2327, uprun.rs L289, L343-L362, L519,
  upgrade.rs L282, L340, L378, error.rs L290, L1182, L1550, L1568, L1597,
  L3373, L3501, seating.rs L5713-L5780, hotrecord.rs L440, create.rs L1064,
  L1159, L1390, platelead.rs L89-L190) point at the named items.
  `python3 scripts/trace-quote-check.py` at `7a2c450a`: 0 new, 196
  allowlisted, 0 stale, 0 unparsed. The 8 new allowlist entries are the 8
  rows whose quotes the fold removed ("naming the path to export it at",
  "it is the path of typed @<j>: bind it", "and compare the seat check …
  with theirs"). FOLLOWUPS: every superseded item is advice, and each
  entry keeps its non-advice items (the refusals, the `00000000` xpub-only
  check, the warning on an md1 without the TLV, R7-11/12/14/20/8). M-3 and
  N-1 are carried into `mr-seat-advice-simplified`.
- **Lens 3, KEEP list.** I found no kept text that can be followed
  literally into a wrong card, except the unlisted texts in I-4.

## Critical

### C-1. Step 3's md1 re-encode takes XPUB_i from an unnamed source, and the only source the procedure names is the export. A re-encoded keyed md1 can then carry a key that never held funds, and `upgrade` issues it with exit 0.

- **Location.** §5c *If a seat's key is in doubt*, procedure step 2
  (L16624-L16629: "in `mr upgrade` the md1's key and fingerprint for the
  seat (`md inspect MD1_STRINGS`). Compare the xpubs, not only the
  fingerprints") and step 3's second bullet (L16638-L16648: "`md encode
  "TEMPLATE" --key @i=XPUB_i … one `--key` for each seat the md1 keys,
  with its xpub, and each FP_i from that seat's holder's export … this
  changes no script and moves no funds"). The §4 entry, item (2)
  (L8541-L8544), glosses this as "the commands carry capital placeholders,
  filled in by the user from the export, `md inspect` and `mr decode`".
- **Problem.**
  1. `md inspect` prints no xpub. md-cli 0.20.3 `cmd/inspect.rs` prints
     `template:`, `n:`, the ids and `origins:` lines (`@i: [fp/path]` or
     `@i: m/…`), and nothing from the Pubkeys TLV. So step 2's xpub
     comparison cannot be done with the tool it names.
  2. Bullet 2's guard, "while its key there, if it has one, is the
     export's", therefore cannot be checked.
  3. `mr decode` reads only `mr1` (`mr-cli/src/main.rs` L204), so it is no
     source for an md1's xpubs either.
  4. Step 1 defines the export as "the seat's key", and the bullet's lead
     says "Fix what differs, from the export". A literal reader therefore
     fills "with its xpub" from the export, for the named seat and for any
     other keyed seat.
  5. The fold dropped `mr`'s filling of XPUB_i. That filling was the
     answer to review r263 I-1 (`md descriptor` prints mainnet xpubs
     unless given `--network`, and it refuses a partly keyed md1). The
     §4 entry says only r262 I-2 and PR 67 I-4 do not return. r263 I-1
     does return: on a test network the bullet dead-ends, and on any
     network it is open to the reading above.
- **Evidence (wrong card, exit 0).**
  1. Setup: a mixed md1 keys @0 and @1 with the wallet's real xpubs X0
     and X1, and declares a fingerprint for @0 only. `upgrade` refuses it
     at admission, and the refusal points to the procedure for seat @1.
  2. Seat @1's holder exports without their passphrase, giving
     `[F′/path]X1′`. Step 2 cannot compare X1′ with X1, because `md
     inspect` shows no key. The fingerprint is "missing", so bullet 2
     applies.
  3. The user runs `md encode … --key @1=X1′ --fingerprint @1=F′ …`, X1′
     taken from "the export" as step 1 and the item (2) gloss say.
  4. Step 4 reruns `upgrade` with the record `[F′/path]X1′`. It matches
     the new md1's key and fingerprint. The new md1 keys every seat, so no
     witness is required (§7 `upgrade`: "only a fully keyed md1 proves
     (0, 0) from its own addresses"). The (0, 0) proof compares the card
     with the new md1, which is self-consistent.
  5. The card is issued with exit 0 for a wallet whose @1 key never held
     the funds. The procedure's own sentence "this changes no script and
     moves no funds" told the user the re-encode was harmless.
  6. Step 5 does not catch it: the holder's `mr verify` with the same
     passphrase-less seed derives X1′, which is the card's key.
  7. The same holds at a keyed seat outside <list> whose holder's export
     differs, and it is the C-2 class (PR 70 check) by another road.
- **Fix text.** Make bullet 2 self-checking and name a tool that prints
  keys:
  - In step 2, replace "(`md inspect MD1_STRINGS`)" with "(`md inspect
    MD1_STRINGS` prints its fingerprint and origin path; `md descriptor
    MD1_STRINGS --network NETWORK` prints its xpub where the md1 keys every
    seat)".
  - In bullet 2, replace "one `--key` for each seat the md1 keys, with its
    xpub," with "one `--key` for each seat the md1 keys, with the md1's
    own xpub for that seat, never one taken from an export,".
  - Add to bullet 2 after "or no `--fingerprint` at all": "; then run `md
    inspect --json` on the old and the new md1: if their `pubkeys` differ
    in any entry, discard the new md1, since an xpub was not the md1's
    (for that seat, the next case below applies)". `md inspect --json`
    prints the Pubkeys TLV for every md1 shape and network. `json` is a
    default md-cli feature.
  - Change "this changes no script" to "this changes no script when the
    `pubkeys` match".
  - In the §4 entry's item (2), drop "the export" as a source for XPUB_i.

## Important

### I-1. The procedure sends the user to `mr units` for a seat's path, which `mr units` does not print, and forbids the path `mr`'s refusal does print. A first `create` dead-ends.

- **Location.**
  - Step 1 (L16617-L16623): "exports the key at the seat's origin path,
    which `mr units`, the role table or `md inspect` prints … Take nothing
    for the seat from another card, plate, record or note, or from `mr`'s
    messages."
  - Step 3, `create` bullet (L16655-L16661): "exported at the path `mr
    units` prints for it".
- **Problem.**
  - `mr units` lists units with their keys and locks, and both numberings
    on a template typed out of order (§7 `mr units`, L22376 ff.). It
    prints no origin path. The build's `units.rs` has no path output, and
    a template has no round or network from which to form `m/Pr'/coin'/(32·r + i)'`.
  - The role table is printed only when `create` issues. The off-path
    refusal comes before it in the order of the run (L20052-L20057).
  - `md inspect` needs an md1, which a first `create` has none of.
  - The one place that names the stored seat's path is the refusal's own
    line, "typed @<j> (stored @<i>): <key> is at <path>, not at this seat's
    path <path′>" (§4, L11239-L11240). Step 1 forbids taking anything for
    the seat from `mr`'s messages.
  - R8-1's own case is exactly this one: holder-minted plates at the paths
    of their typed numbers, a template typed out of order and a first
    `create`. The holder has no permitted source for the stored path and
    re-exports at the typed path, which `create` refuses again. The
    procedure loops.
- **Fix text.**
  - Step 1: "… exports the key at the seat's origin path: the path `mr`'s
    refusal names for the seat ("this seat's path"), the role table prints,
    or `md inspect` prints for an md1. A path decides no key. Take no key
    and no fingerprint for the seat from another card, plate, record or
    note, or from `mr`'s messages."
  - Step 3: "exported at the path `mr`'s refusal names as that seat's
    path".
  - Drop `mr units` as a path source in both places. Keep it in step 3's
    seat-map clause, for the order of the stored seats, which it does print.

### I-2. Leftover tie text in `create`'s order of the run contradicts §4.

- **Location.** §7 `create`, **Order of the run**, L20052-L20055: "then
  the off-path refusal of keys at their typed numbers' paths, whose lines
  name each plate's seed and show its tie (§4; *default*, review r248 I-2,
  r249 N-1)".
- **Problem.** §4 (L11240-L11252) now has each off-path line name the key,
  the two paths and "(seed <n>'s key, letter <L>)". It says "the refusal
  names no rebind, re-mint, export or reading". The tie marks ("the seat
  map puts seed <L> at stored @<s>, typed @<t>", "(as the tie reads)") are
  removed: inventory B6 is REPLACE, and the §4 entry's item (4) says so.
  "Show its tie" is a normative instruction that §4 no longer defines. A
  build that follows §7 keeps the tie lines that R8-1 and r249 I-1 retired.
- **Fix text.** "… then the off-path refusal of keys at their typed
  numbers' paths, whose lines name each key's seed and letter where a
  given seed derives it (§4; *default*, review r248 I-2, r249 N-1; its tie
  marks dropped, ruled, owner, 2026-10-07 01:37 UTC, decision card
  "Simplify first"), and after it …"

### I-3. Step 2's heir branch stops at a comparison that has no outcome. An heir who cannot ask the holder reaches step 3 ("from the export") with no export.

- **Location.** Step 2, L16627-L16629: "An heir who cannot ask the holder
  compares the seat check `mr verify --keys` prints for the seat with the
  `--seat-check` value the kit notes or bag sheet give." Step 3, L16630:
  "Fix what differs, from the export".
- **Problem.**
  - The replaced C2 text (*Foreign plates*, old L10873-L10902) said what
    the comparison means: "if the key halves (the first 16 hex digits)
    differ, it is not this seat's key; if the two values match, its
    fingerprint was mistyped". The procedure keeps the comparison and
    drops what it means.
  - An heir has no export, so steps 3 and 4 cannot be followed. The texts
    that point heirs here, the fingerprint-less plate in `verify --keys`
    and *Foreign plates*, are the ones heirs meet. The inventory marks C1
    and C2 safe as written; they were replaced only for uniformity
    (§4 entry item (3), *default*).
  - The heir is not told that the recovery verbs take such a plate with a
    warning (§4 L10995-L11003). So the heir is left with no way forward.
- **Fix text.** Add to step 2 after "bag sheet give": "If their key halves
  (the first 16 hex digits) differ, the plate is not this seat's key: use
  the seat's plate from another kit, or its seed. If the values match, the
  plate holds the seat's key and only its fingerprint is missing or
  wrong. `mr export` and `mr member --for-spend` take it with a warning.
  Never mint a plate with the card's fingerprint." Step 3's lead: "Fix
  what differs, from the export (an heir without one stops at step 2's
  reading), never by typing a value".

### I-4. Several "bind each with `@i=`" texts fall under the new rule but the fold neither replaces nor keeps them. One of them sits in a hot/cold guardrail check.

- **Location.**
  - §5c sibling hot-child check, L15066-L15069: "… its hot seat @j among
    them, and its `--sibling-keys` do not tell which: bind each with
    `@i=`".
  - The same paragraph, L15074-L15075: "bind each with `@i=` to confirm".
  - §7 `upgrade`, the md1 given back, L20836-L20839: "nothing tells it
    from another wallet with those keys in other seats: bind each with
    `@i=`, or leave the card out".
  - §7 `export`, L23127-L23128: "… undecided: rerun with
    `--try-seatings`, or bind each with `@i=`".
- **Problem.**
  - Each of these is a refusal or warning "where `mr` cannot prove … at
    which seat a key belongs", which is the rule's own scope (L16597-L16606).
    Each tells the user to choose a binding without evidence, which is
    R8-1's "no numbered input is evidence".
  - None of them is in the inventory or in §5c's replaced or kept lists.
    The build cannot tell whether it owes them the pointer, which makes
    the rule unbuildable as written.
  - In the first one, the user is told to bind the sibling keys that share
    the sibling card's hot-seat path. Binding the hot child's key to the
    sibling's hot seat by guess, when it is that card's cold seat, lets the
    cross-card hot/cold guardrail pass. A hot device would then hold
    another wallet's cold key. The new card would be issued with exit 0
    and the guardrail bypassed.
- **Fix text.**
  - The L15066-L15069 refusal and the L15074-L15075 warning: replace
    "bind each with `@i=`" with "<the seat-key pointer>" (the warning keeps
    "left unconfirmed"). Add both to §5c's list of texts that end with the
    pointer.
  - L20839: "… nothing tells it from another wallet with those keys in
    other seats: leave the card out, or <the seat-key pointer>". Or keep
    it with a stated reason, as the owner chooses.
  - `export`'s L23128: add to §5c's **Texts kept**, "the recovery verbs'
    "undecided: rerun with `--try-seatings`, or bind each with `@i=`"
    (§7 `export`), which mints no card and spends only what the seating's
    own addresses hold".
  - Add one row to the inventory and the §4 entry's item (9) for each
    text.

## Notes (below the reporting bar, not findings)

- The §4 entry still carries the placeholder "Reviews @REVIEWS" (L8739),
  to be filled at merge.
- The fold calls md's route "moved unchanged" (§4 entry item (6), §5c
  L16724-L16740). Its FP_i gloss lost "where the md1 declares one, as built (no
  `--fingerprint` for none)". This is harmless, because both texts that
  still print the route have every fingerprint declared, but the sentence
  is not exact.
- Bullet 2 at an unkeyed seat, with an export missing its passphrase,
  reaches the witness refusal. That refusal's remedy, "a new md1 card or
  `create` on a new account", moves funds for a wrong export. This is the
  PR 70 check's M-1, deferred as a Minor, now reached through the
  procedure. The witness still blocks the wrong card.

r274: C/I = 1/4
