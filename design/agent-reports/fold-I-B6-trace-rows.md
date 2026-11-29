# fold-I-binary-B6.md §6, lines 2474–2896: "New TRACE rows owed" through "B6's rows"

> Copied verbatim from `handoffs/seed-set-card/fold-I-binary-B6.md` in the
> project's shared folder, as relayed by the coordinator session on
> 2026-10-07 23:09 UTC (HTML entities of the relay decoded: `&lt;` → `<`,
> `&gt;` → `>`). ~~Struck~~ text is superseded by the "(B1: …)" or "re-pin"
> text right after it; build to the unstruck form. Where B6 and the merged
> spec (11b3cdde) disagree, the spec wins.

-----
- **New TRACE rows owed**: `chain()` rows for §2.1 (1), (2); the three mask
  vectors with signet fingerprints; mask reading; T4m; disjoint masks; a
  `--seeds` letter in a mask (refused unless the child); T11m; T6; T20c (other
  words, a passphrase, a `00000000` record right and wrong, a co-signer's seed
  at a mask letter); `mr child` without `--letters` (on a fixture root); the
  `--letters` filter giving D at B's successor index, **codec level** (`chain()`
  with the filter over §2.1a's zero-tail {B, D} root: D 270094; WF6-I2), its
  CLI counterpart on a fixture root of mask {B, D}; **`mr root`**: each source's vector (codec level; second run done),
  236/237/238 flips, 91/92 rolls, 21/22/23 draws (each accepted count on a
  fixture input), a non-list word refused by position, its text not containing
  the typed word (SF6-I6), empty stdin,
  an all-equal tail, 99 equal rolls, 22 equal draws, the pills toss rule in the
  first print; the published-tail refusal with another mask (the dice vector's
  rolls with `--letters B,C`) in `mr root`, `create --root` and `mr child`, on
  mainnet and signet; the scan test (a letter-A phrase in a test source whose
  tail is in neither list fails it; a `TEST_FIXTURE_TAILS` tail found outside
  `crates/*/tests/**`, in `src`, the spec or TRACE, fails it), and a fixture
  root accepted by the ordinary binary like any fresh root (WF7-I4: no
  feature, so no row is compiled out of the gate's run); **every CLI row that needs an accepted root
  names its fixture root** (J1, J1x, J2, J3, J3b, J3c, J4, J12, T8, T20, T20r,
  the accepted `mr root` counts; WF6-I2); the destroy line in `mr root`, in a
  `--root` checklist **after the `verify` lines and the per-shape screen lines,
  on a no-heir card too**, and T8's pass branch naming the checklist, not the
  destroy (SF6-I1); the root fingerprint, network and base index in `mr child`
  and `create`, the fingerprint in `mr root`; T20r: steps 3 and 5 with
  different passphrases (cause (a)), `mr child` on signet against `create` on
  mainnet (cause (b)), the same signer passphrase on both of J1's signers
  (cause (c)) (WF6-I4, RF6-I2, SF6-I4, JF6-I2); **a mask {B} root (one child
  seat) gets T20r for each cause**: `mr child --network signet` against a
  mainnet `create` (cause (b)), different passphrases at steps 3 and 5 (cause
  (a)), a signer passphrase (cause (c)); T20c only beside a matching seat (J1
  with B right and D's signer holding a passphrase: T20c for @1, its (a)/(b)
  ruled-out line naming @0) (JF7-I1, SF7-I3); `create` with no `--keys` printing
  every path, not T20r (JF6-M3); `mr child --check` (no words; usage without a
  card); the root on stdin, refused as an argument; **the root form**: T8
  (`mr child --check`) from J1's root as its ms1 string and as 24 words, both
  exit 0, `create --root -` given the ms1 string, a `0x02` ms1 refused, a
  mistyped ms1 string refused by its checksum (WF6-I1, JF6-I1); **`create
  --root WORDS` refused as an argument, and `--passphrase root=…` refused, in
  `create` and `mr child`** (RF6-I3, SF6-I3); the history-off line first in
  `mr root`, the wipe line's text (pinned) and the "root mode: run this only on
  the offline computer" first line; the no-card print's two cases (B1: and
  its pointer "Restoring from the root plate"); the "on
  the offline computer" prefix ~~and wipe line~~ on every printed `mr child` text:
  the yearly rehearsal, the re-mint sheet's source and mismatch lines, the
  no-card print, ~~T20r,~~ the "has no key" tail, the creator's key-source gloss
  and the later-card line (B2 re-pin, RB1-I4, on the B2 forms: also T20's
  `verify` line and the J11 line; the mismatch line
  and T20's line hold it in their `mr child` clause, the no-card print
  in "check them, on the offline computer"; T20r leaves the row: its only
  step is this `create --root` run again, and it holds "the offline
  computer" in its sitting wipe clause only) (SF6-I2, RF6-M4; from F9, T20r and the "has no
  key" tail end with the sitting wipe clause and `mr child`'s own prints with
  the two-branch clause instead, JF8-I1; B1: the wipe line itself only on
  the yearly rehearsal line; the re-mint lines, the key-source gloss and
  the later-card line carry their pointer instead and no wipe line); **T20 with `00000000`**: a right
  key exported without a fingerprint and written with `create`'s printed <fp>,
  exit 0; left at `00000000`, exit 1; `create`'s `zero_replaced` line naming
  root <n>'s child (WF6-I3); J3's three signer-screen lines; J1 Bob's bag
  sheet (mk1 plate, no `mr child`); J12's re-mint sheet carrying "a re-mint
  replaces only the card …" first (RF6-I4); **re-quoted TRACE rows** (the spec
  PR re-quotes them, or adds their allowlist entries as the quote check's
  rule says, RF6-I1): `jf6_s50_1_checklist_step_heir_line_signer_last`
  (TRACE L4303, whose quote column is "(the seat-check step)" and does not
  change: its expectation and test change, "§6's signer-screen line once,
  last" → once per shape, last but the destroy line in a `--root` run, with a
  new row for the `--root` order; no allowlist entry, WF7-N1), `m11_address_print_check_signer` (L862) and
  `m11_fold_address_trailer_every_run` (L2499) ("to this set" → "to this
  shape");
  the two miss rules; rules 1–11, text 30; T2–T8, T11m, T13, T14 (listing
  shapes), T16, T17; `mr child` exits and the no-card form; **T20: J1 one word
  wrong (exit 1, the seating-rule line) and right (exit 0, a line beginning
  `record 1 → seat @0`)**; the passphrase line outside L9260's list; J1 heir
  plate check; J3b T8 per root; J4 re-mint without `--root`, same digest; extras
  in a `--root` run with a letter-A seed (J2); the letter-A line; room 0 vs 16:
  equal (0, s), different (1, s); J3 re-minted from the printed sheet, same
  digest. **F8's rows** (§13): **WF7-I1** a wrong signer (a passphrase taken
  on reload) whose fresh record carries `create`'s printed fingerprint by
  hand: T20 exits 1 with the `same_fp` line and its new clause; **WF7-I2,
  SF7-I1** J1's creator kit carries the root-plate note and no
  `MS1_RESTORE_NOTE`; Bob's kit keeps `MS1_RESTORE_NOTE`; a creator who also
  lists a seed no root made carries both; **WF7-I3** `mr root --from coins`
  with 237 flips over three lines then an empty line, accepted; the
  passphrase never taken from a draws line (only the lines after the empty
  line are read as the passphrase and its repeat); a
  refused count asks no passphrase (no prompt on stderr); `create --root -`
  and `mr child` with the root over two lines then an empty line; a refused
  root (T4) asks no passphrase; two roots read in command-line order before
  the own-card and device questions; **JF7-I2** `--seat-map B,D,hot` accepted
  with and without `--root` at the hot seat's position, refused elsewhere and
  in a run with no hot seat; J4's printed re-mint sheet contains `--seat-map
  B,D,hot` and no `*`, `?` or `[` in any `--seat-map`, and its re-mint
  without `--root` gives the same digest; **JF7-I3** in a `--root` run the
  printed checklist's T20, extras and heir-check lines each follow the words
  prefix, the signer-screen lines do not; **RF7-I1** a root-child seat given a
  `00000000` record: the card declares the child's fingerprint for it, the
  `zero_replaced` line in its `--root` form with the `mk encode` clause, and
  T8 reports the seat "matches", not "not checked"; **SF7-I2** the J11 kit
  line (`--letters` the creator's own letters only, no heir's words printed,
  ~~the destroy clause, the wipe line~~ B1: "never an heir's" and the pointer
  "Restoring from the root plate"), the re-mint sheet's source and mismatch
  lines ~~carrying the destroy clause~~ (B1: carrying the pointer "Re-minting
  a lost card"; the destroy clause is P1 §8's); a non-creator sheet's first line lacks
  "the root plate" (WF7-M2). **F9's rows** (§14): **WF8-I1** `create --root`
  on a fixture root prints "root 1's plate: engrave this ms1 string: …" once
  T20c passes, the string decodes (ms-codec) to the root's entropy in the
  `0x00` form, and T8 given it exits 0; a run refused by T20r prints none;
  `mr root`'s output holds no ms1 string; no text names `ms encode` for a
  root plate or a root-made plate (F10, narrowed: WF9-I2, RF9-I2; the
  non-root mint line keeps it, TRACE L4062); **WF8-I2, JF8-I2, SF8-I1** J1's
  creator kit (no other ms1 plate) carries the root-plate note ~~with `ms decode
  -` and "Ctrl-D" and no `ms decode "` (F10: WF9-I1), the by-hand steps ("ignore spaces and hyphens"), the codex32
  import warning, root 1's passphrase clause and "English, 24 words, index"~~
  (B1: with the codex32 import warning, "never decode it into a signer",
  the pointers "Restoring from the root plate" and "Recovery without mr",
  and no `ms decode "`; the `ms decode -` and by-hand route is P1 §9's,
  checked by its journey walk); §3.2's index line names "English, 24
  words, index" and the passphrase; **JF8-I3, RF8-I1**
  `jf3_mc_record_other_path_blames_the_record` (TRACE L3844) passes with its
  quote and substring unchanged; the record form gains the closing sentence
  after "… and give it with `--keys`", a plate's `same_fp` text does not; ~~on a
  non-root card whose seed carries a passphrase the sentence reads "with the
  passphrase it was made with, or none if it has none"~~ (B1: on every card,
  root or not, the sentence ends with fold H's seat-key pointer, "see "If a
  seat's key is in doubt" in `mr --help`", and contains no "wipe"); **JF8-I1** T8's pass
  output and the step-3 no-card print give "at a first card's sitting: do not
  wipe yet" before the wipe line; T20r and the "has no key" tail end with the
  sitting wipe clause and lack the wipe line; ~~the J11, re-mint and
  rehearsal lines keep the wipe line~~ (B1: the root rehearsal line keeps
  it; the J11 and re-mint lines carry their pointer; `mr child`'s clause
  names the first card's sitting first, "at a first card's sitting it is
  wiped once, at its end"); **JF8-I4** each prompt text on stderr (coins,
  dice, pills, `create`'s root, `mr child`'s root), and the passphrase prompts
  on stderr only after the input's empty line and its checks pass;
  **SF8-I2** a mask {D} root with an heir's own key at D gets T20r, ~~whose (c)
  names the someone-else's-seed branch before any "wipe", and (F10, JF9-I3)
  the only-letter remedy: `create` without `--root`, and no `mr root
  --letters` with an empty list~~ (B1: with the root-refusal tail, "never
  wipe a signer that holds someone else's seed", and no "wipe each", "make a
  new root", `mr root --letters` or "without `--root`"; the branch order is
  P1 §4's). **F10's rows** (§15): **WF9-I1, SF9-I1**
  ~~the root-plate note's no-`mr` route starts with the history-off line and
  contains `ms decode -` and "Ctrl-D", never `ms decode "`~~ (B1: the
  root-plate note contains the pointer "Recovery without mr" and never `ms
  decode "`); `MS1_RESTORE_NOTE` contains `ms decode -` and "Ctrl-D", never
  `ms decode "` (TRACE L4325 re-quoted); **WF9-I2, RF9-I2** a `--root` run's J1
  report: "kit bob, ms1 plate of D: engrave this ms1 string: ms10entrs…" on
  stderr, the string decoding (ms-codec) to D's child's entropy, and no
  `ms encode` line for that plate; a creator's seed given in `--seeds` keeps
  its `ms encode --phrase -` line, now ending in "Ctrl-D"; **RF9-I1,
  SF9-I2** stdout of `create --root` (J1 on a fixture root), `mr root` and
  `mr child` holds no ms1 string and no root's or child's words, and stderr
  holds them; **JF9-I2, SF9-I3** `mr child` without `--check` never ends
  with an unconditional wipe (its last text is the procedure-end clause);
  `mr child --check` adds the "after this check on its own … now" branch;
  the re-mint mismatch line ~~wipes only "once the re-mint's digest
  matches"~~ (B1: says "wipe nothing before the digest matches" and holds no
  wipe line); **JF9-I1** ~~T8's not-read branch names `create`'s print and
  `create --root -` again, and contains neither "from the paper root" nor
  `ms encode`~~ (B1: T8 contains "keep the paper root" and the pointer "When
  a day-0 check fails", and neither `ms encode` nor "from the paper root";
  the not-read route is P1 §5's); **JF9-I3** T6 and T11m with a one-letter
  root (mask {D}) print ~~the only-letter remedy~~ (B1: T6 "D is root 1's
  only letter." and the tail; T11m its no-seat form and the tail; neither
  prints `mr root --letters` with an empty list); **RF9-I3** J3c's T20c
  text ~~names the someone-else's branch ("never wipe that person's
  signer") before any "load" or "wipe"~~ (B1: carries "never wipe a signer
  that holds someone else's seed" and no "load" or "wipe it");
  **RF9-I4** J8: an heir's own passphrase seed re-exported without it at
  T20: ~~the printed branch for someone's own seed has no "wipe"~~ (B1: T20's
  line carries "never wipe a signer that holds someone else's seed" and no
  other "wipe"); **18:21
  (2)** no kit note, label, bag sheet or report of a `--root` run on a
  fixture root with a passphrase contains the passphrase, and the
  passphrase lines say "keep it apart from every plate and every kit";
  **18:21 (3)** T22 on stderr after a non-empty passphrase in `mr root`, `mr
  child`, `create --root -` and `create`/`upgrade` with `--passphrase`,
  and not after an empty one; the yearly rehearsal line says it tests the
  passphrase; **18:27** T23 in `mr child`'s no-seat-matched exit-1 text
  (so T8's), T20r ~~(a)~~, T20's ~~`--seeds` branch~~ line and the
  re-mint mismatch line, T20c's ruled-out form (B1: the same five texts,
  in their B1 forms); the root's words and the card carry no
  passphrase bit (the layout is unchanged: no new field); the codec vector
  of §2.3 (the dice root with `TREZOR`: fp `a80f1dc9`; mainnet B 270036
  `73577dbe`, D 270041 `5862ffdd`; signet B 274145 `c65831a8`, D 274185
  `e8ee5bce`), its second independent run done (F11: three F10 reviewers'
  runs). **F11's rows** (§16): **RF10-I1, WF10-I3, SF10-I5, JF10-I4** the
  same fixture root through `create --root -` with and without a passphrase:
  ~~stdout and every kit file byte-identical once fingerprints, set id,
  digest, card strings and indexes are masked~~ (F12: replaced by the
  named-lines comparison of §2.3, since those values move with the
  passphrase); neither stdout holds the
  root fingerprint; `mr root`, `mr child` and `create` print their
  root-fingerprint line on stderr only; the layout note says "with the
  passphrase itself, never in a kit"; **RF10-I2, WF10-I1, SF10-I2,
  JF10-I3** T22's root form in `mr root`, `mr child`, `create --root -`
  ("your kit's yearly `mr child --check` line"), its seed form in `create`
  and `upgrade` with `--passphrase 1=…` naming no "yearly rehearsal" and no
  `mr child`; neither says "every coin on them"; the seed rehearsal line in
  every kit holding an ms1 plate, identical with and without a seed
  passphrase; the root rehearsal line's failure branch says "keep every
  signer", "wipe none of them" and "deposit nothing more" (B1: and the
  pointer "Rehearsing the root"); **RF10-I3, WF10-I2, SF10-I1** no printed
  `MS1_RESTORE_NOTE`, root-plate note or `member --for-spend` recipe
  contains `ms decode "`, or `ms decode --language LANGUAGE` without a
  `-` after it;
  the recipe step (4) contains `ms decode -`, "Ctrl-D" and "never a root
  plate"; **WF10-I4, SF10-I3** ~~T8's not-read branch contains "destroy the
  plate that did not read", and the destroy line names "every root plate
  but the one that passed T8"~~ (B1: the destroy line names "every root or
  heir plate but the ones that passed their checks" and "grind or cut
  through every character"; ~~B2 re-pin, SB1-I1: it names "until T8 has
  passed on every root plate" before "then destroy", and "every root
  plate but the one that passed T8"~~ B3 re-pin, WB2-I1, keeping SB1-I1's
  gate: it names "until T8 has passed on each root's kept plate" before
  "then destroy", and "for each root every plate of it but the one that
  passed T8") and "any copy of an ms1 string"; **SF10-I4**
  a mask {B} root with `--seat-map C,…` gets T11m~~'s typo branch ("correct
  it and run again") and the wipe clause before any "destroy"~~ (B1: in its
  no-seat form, with the tail, "keep this root's paper, destroy nothing");
  **JF10-I1**
  J1's checklist carries the heir-plate re-run branch after Bob's check, and
  a re-run of J1's command line on the same fixture root prints the same
  ms1 string for kit bob; **JF10-I2** ~~the root-plate note contains "load"
  before "destroy" and before the wipe line~~ (B1: retired with the route
  it pinned, now P1 §9, whose load-before-destroy-before-wipe order its
  journey walk checks). **F12's rows** (§17):
  **19:14 ruling, RF11-I1, WF11-I1, JF11-I3, SF11-I1** J1's root plate
  label holds no set id (no 16-hex id, no "seed set <"); with
  `--root-label-set-id` it holds the card's set id and `create` prints T24
  on stderr (not on stdout), and the offline-guessing note gains its
  labelled-plate sentence; `--root-label-set-id` without `--root -` is
  usage (exit 2); the offline-guessing note names "these notes", "a saved
  `create` report", the extra plates and "only the bare root plate is
  deniable"; the root-plate storage line and the one-root report line name
  the first card's notes and "a card copy"; the same fixture root with and
  without a passphrase gives byte-identical passphrase line, layout note,
  offline-guessing note, root-plate note, root yearly rehearsal line and
  root-plate label (B1: in their B1 forms), and the index line differs (the comparison names each
  line; no masked whole-stdout compare); **RF11-I2, SF11-I3** J1's creator
  kit (its only ms1 plate the root plate) has no seed rehearsal line; a J1
  creator who also lists a seed no root made has it with "never a root
  plate: the root's check is `mr child --check`"; J8 Carol's sealed kit has
  the seat-key-line form ("this kit's seat-key line", "never the card in
  the bag") and no `mr decode MR1_CARD`; an executor-mode heir's kit the
  same with "with the executor"; on a card without fingerprints, the
  seat-key-lines form (F13: in a sealed or executor-mode heir's kit only;
  WF12-I1's rows below); **JF11-I4** T22's seed form ~~and the seed rehearsal
  line~~ contains "can no longer sign" and "other paths", and neither "when
  the signers holding it are", "before it fails" nor "load the seed with
  it" (B1: the seed rehearsal line, which no longer carries the failure
  branches, contains "never power off or update" and the pointer
  "Rehearsing a seed's passphrase", and none of those three phrases);
  **JF11-I1, SF11-I2** (B1 re-pin; F13's form of each row is in F13 §6):
  J1 with `--seat-map B,E` (meant `B,D`): T11m's general form ends with the
  root-refusal tail ("keep this root's paper", "destroy nothing", the
  pointer "When create refuses a root") and contains no "make a new root"
  and no "wipe every signer"; J2 with `--seat-map B,D,<Eve>,C` typed for
  `B,C,<Eve>,D` (`dan=cosigner:C`; D lands on Dan's seat; F13, WF12-I2:
  seats belong to roles by letter, `kits.rs:976–986`, so T6 cannot fire):
  T20c for @1, with no "is root 1's child" fact line, ending with the tail;
  a mask {B} root with `--role alice=creator:B --role dan=cosigner:B`: T6's
  only-letter form ("B is root 1's only letter.") ends with the tail; T20c
  and T20r with a co-signer's key at a mask letter end with the tail and
  contain "never wipe a signer that holds someone else's seed";
  **JF11-I2** J3 with `--seat-map B,C,E,G,F,H,D` (D and G swapped): T20c
  for @3 and @6 states "seat @3's key is root 1's child D's", naming each
  seat's path and roles, and ends with the tail; a mask {B, D} root with
  `--seat-map D,B` gets T20r with the same fact line. **F13's rows** (§18;
  B1 re-pin): **SF12-I4, JF12-I1, RF12-I1** (J3's plan map
  `B,C,E,D,F,H,G`): J3 with the map typed `B,C,E,G,F,H,D` (map typo), J3
  with the map right and D's and G's words loaded on each other's sitting
  signers (crossed signers), and J3 with the map and signers right and
  `--keys @3=` and `@6=` swapped: each gets T20c for @3 and @6 whose fact
  line names each seat's path and "bob (heir)" or "carol (heir)", byte-
  identical across the three (the printed text cannot tell them apart, so
  it gives no remedy), ending with the tail; none contains "make a new
  root", "wipe each", "fix `--seat-map`" or "the wrong order"; the three
  cases and the step-1 comparison's order ("settled at step 1" before
  "nothing to wipe", "never change it to fit the keys" before the `--keys`
  branch, the `--keys` branch before "wipe each") are P1 §4's, checked by
  its journey walk; **SF12-I2** a mask {B} root, Dan's seed letter B at his
  seat, Alice's seat C (`--seat-map C,B --role alice=creator:C --role
  dan=cosigner:B`, no typo): T6's only-letter form ends with the tail and
  contains no "no root is needed" (P1 §4 has "wipe every signer you
  loaded" before any "destroy" and "if a seat of yours has none, make a
  new root"); **WF12-I1, JF12-I2, RF12-I2** on a `--no-fingerprints` card
  (no `--root`) whose creator's seed B carries `--passphrase 1=…`: the
  creator's kit and an open heir's kit each carry the seed rehearsal
  line's device-record reference ("origin path", "`mr verify`", "`--keys`")
  and no "seat-key line"; a sealed heir's kit on the same card carries
  the seat-key-lines reference; T22's seed form, printed after that
  `--passphrase`, ~~names both forms~~ (B1: names "your kit's yearly line"
  and the pointer "Rehearsing a seed's passphrase"); **SF12-I3, JF12-I3**
  the seed rehearsal line ~~contains "while that signer still signs, spend
  or move this card's coins with it" and "today's spending procedure"~~
  (B1: contains "never power off or update a signer that still has it"
  and "deposit nothing more"; the still-signing branch is P1 §12's), and no
  "keep that signer on"; **SF12-I1** a creator-only `--root` run
  (`wsh(multi(2,@0,@1,@2))`, `--role alice=creator:B,D,E`, `--seat-map
  B,D,E`, no heir or co-signer): its kit lines put a second card copy at
  the extras' place, apart from the card kept with the notes and from the
  root plate. **B1's rows** (§19): **the pointer names**: `mr --help`
  prints each of the thirteen section names of §3.5 as a heading, and
  every `see "…" in `mr --help`` any text of this fold prints names one of
  them (a scan over the build's text constants and the J1, J2, J3, J3b,
  J3c, J4, J8, J11 and J12 outputs); **the root-refusal tail**: T6 (both
  forms), T11m (both forms), the disjoint-mask and `--seeds`-in-mask
  refusals, T20c and T20r each end with it, byte for byte, and none
  contains "make a new root", "wipe each", "wipe it", "run `create`
  without", "re-engrave" or `mr root --letters`; **no remedy branches in a
  shortened text**: none of §19's texts contains "Otherwise", "First:",
  "Next:" or "(c)"; **the safety one-liners**: the root-plate note
  contains "never decode it into a signer" and "codex32 import"; T20,
  T8 and every heir plate check's re-run branch contain "deposit nothing"
  or "destroy nothing"; every text that names a signer to wipe in F13
  (T20, T20c, T20r, the root-refusal tail) contains "never wipe a signer
  that holds someone else's seed"; the destroy line contains "grind or cut
  through every character" and "any copy of an ms1 string"; the J11 line
  contains "never an heir's"; the seed rehearsal line contains "never
  power off or update"; the root rehearsal line contains "keep every
  signer, wipe none of them"; **T23 kept**: T20, T20r and the re-mint
  mismatch line contain T23 verbatim, T20c its ruled-out form ("a
  mistyped passphrase gives these same letters with other keys on every
  seat"); (B2 re-pin, JB1-2, WB1-I1:) in T20's line and the mismatch
  line T23 follows "`mr child`, on the offline computer, and its prompt
  are where the root's passphrase is typed", and neither contains T23
  without it; a non-root run's checklist contains no "if this root was
  made"; **the `same_fp` sentence** ends with fold H's seat-key pointer
  on a root and a non-root card. **B2's rows** (§20): **the no-`mr`
  sheet** (SB1-I2, JB1-1, RB1-I1, WB1-I2): J1's creator kit notes carry
  P2 §9 "Recovery without mr" word for word after the root-plate note,
  byte-identical with `mr --help`'s section and with and without a root
  passphrase, and no kit of a run without `--root`, nor Bob's, carries
  it; the root-plate note's no-`mr` pointer names "the sheet printed in
  these notes" and the toolkit manual's `mr` chapter and not `mr --help`
  alone; the sheet holds no "§", no T-number, no review id and no value
  of the card (no index, fingerprint, set id or digest). **B3's rows**
  (§21): **WB2-I1** J3b (two roots, masks {B, C, D, G, H} and {E, F}) on
  fixture roots: the checklist's destroy line contains "each root's kept
  plate" and "for each root every plate of it but the one that passed
  T8", and no "every root plate but the one"; **JB2-1** the no-`mr`
  sheet contains, before its load step, the word-1 block check (each
  letter's alphabetical range of the English list, B "`avoid` to
  `cable`" … P "`useless` to `zoo`", checked against the list) and "if
  this root was made with a passphrase", and is still byte-identical
  with and without a root passphrase and with `mr --help`'s section;
  **JP2-5** a `--root` run's closing checklist contains "this set is
  unrecoverable until this card is engraved" before T20's line, and a
  run without `--root` keeps today's line (TRACE's rows on it,
  `m9_guard_unengraved_text`, `m9_guard_unrecoverable_line_keys`,
  unchanged) (B4 re-pin, RB3-I1: and T20's line in that run contains
  `--set-id ` followed by the run's set id, after `--network`).
  **B4's rows** (§22): **SB3-I1** J1's and J3b's checklist destroy line
  and `mr root`'s contain "any copy of an ms1 string `create` printed
  that is written on paper, photographed or saved in a file" and "never
  a plate this line keeps" (the WF10-I4/SF10-I3 row's "any copy of an
  ms1 string" still matches); **RB3-I1** as the JP2-5 re-pin above, on
  J1 and on a no-heir `--root` card.
  **B5's rows** (§23): **SB4-I1, RB4-I1** a J1 creator with a seed no
  root made (a J1 variant whose template adds seat @2, letter C, `--role alice=creator:B,C,D`,
  seed C with no passphrase of its own given by `--keys @2=` only):
  T20's line in the closing checklist names C in its `--seeds`
  placeholder ("every other seed your role lists that has no passphrase
  of its own"); probe: C's signer loaded with a passphrase before its key
  was first exported, so the card declares that signer's fingerprint,
  then T20 on a fresh export with C's ms1 plate (or words) in `--seeds`
  exits 1, with the same exit and failure text today's line gives for
  that run made without `--root`, and without C in `--seeds` exits 0 (the
  gap B4 had); **JB4-1** J4's checklist destroy line (a role lists
  `hot`) and `mr root`'s contain "and the hot child's plate where a role
  lists `hot`" inside "never a plate this line keeps"; **R 21:09** J1's
  root plate label equals §3.5's default label byte for byte, with and
  without a root passphrase and on mainnet and signet, and contains no
  "root", "seed set", "letter A", "set id" and no 16-hex id; J3b's two
  root plates carry the same label; with `--root-label-set-id` the label
  equals §3.5's plain label with the card's set id ("a seed-set root",
  "holds no coins itself") and T24, on stderr, contains "says plainly"
  and "may hold funds at nonstandard derivation paths"; ~~`member
  --for-spend`'s recipe step (4) contains both labels' openings beside
  "never a root plate"~~ (B6, RB5-I1: re-pinned in "B6's rows").
  **B6's rows** (§24): **WB5-I1, JB5-I1, RB5-I3, JP5-2** T20's line in a
  `--root` run's closing checklist contains "leave a seed out of
  `--seeds` to make this line pass" (case-insensitive, after "Deposit
  nothing until it passes"); and on B5's SB4-I1 variant (seed C, no root
  made it, its signer's passphrase slip before its first export), after
  T20 exits 1: the card, the heir plate and the extras destroyed, `create
  --root -` re-run on the same fixture root and passphrase with the same
  command line but `--keys @2=` a record of C exported with no passphrase
  is accepted, prints the same "root 1's plate" and "kit bob" ms1
  strings as the first run, T8 exits 0 on the kept root plate, and T20
  with C's plate in `--seeds` exits 0 with a line beginning `record`
  for seat @2 (the re-run is the same first card, §3.3); **RB5-I1** (R
  21:43, §0) J1's root plate label equals
  §3.5's default label byte for byte ("may hold funds at nonstandard
  derivation paths; keep it; never load it on a signer or online
  device"), with and without a root passphrase and on mainnet and
  signet, and contains no "root", "seed set", "letter A", "set id", no
  16-hex id, no `mr` and no `create`; J1's root-plate note contains "at
  standard paths shows nothing" and "never give it to `create` after
  this first card's sitting", byte-identical with and without a root
  passphrase and with and without `--root-label-set-id`; `member
  --for-spend`'s recipe step (4) contains the whole default label and
  "root <n>, letter A" beside "never a root plate", and no "read it only
  with"; T24 contains the whole default label in its
  last sentence.
-----
