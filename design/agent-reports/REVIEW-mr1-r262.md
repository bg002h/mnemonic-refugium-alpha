# REVIEW-mr1-r262 — spec fold "Journeys round 8 build: Parts C and D"

- Diff: `git diff c7be00c5 d3c34879` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md), branch `claude/spec-thread-4-vlz8ap`, head
  `d3c34879`.
- Build checked: `claude/project-thread-o0042a` at `8dfd13b4` (head
  `ad22e804`), read with `git show`; md-cli at descriptor-mnemonic
  `9ec3610` (0.20.3).
- Lenses: run what you print, the I-4 refusal's safety, the parentage
  passphrase warning, consistency, citations, house style.
- The prescription check report (`prescription-check-spec-pr67.md`) is
  not on a ref, so its repros were not re-read. Nothing was run; the
  findings come from reading the spec and the build source.

## Important

### I-1 — At a `00000000` seat, the record is printed only where the kit gives no value, but a value fills no seat (I-2, ST-C8, item 16)

Location: L12284 to L12299 (I-2's record: "printed where the holder's
kit notes give no value"), L12246 to L12258 (ST-C8: `--keys` printed
only where a kit "holds an mk1 plate or needs the device record",
otherwise `mr verify MR1_CARD --network <net> --seeds "THEIR_SEED"
THEIR_KIT_SEAT_CHECKS`). Status entry items (2) and (8), L7779 to L7788,
L7843 to L7854.

Problem: a seed never fills a seat that declares `00000000`. Only a
plate or record carrying `00000000` does (§4 step (1), L10270 to L10273;
§9 Q38). A `--seat-check` value fills nothing either: it only confirms a
seat that something already fills. Take the holder of the seed at a
`00000000` seat whose kit notes give values and whose kit holds no mk1
plate (their own seat's plate is never in their kit). They get the
`--seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS` form, with no `--keys` and
no record. Followed, it fails:

- build `seating.rs` `no_fingerprint_seed` (L4097 to L4103) raises
  `SeatZeroFingerprint`: "seat @j, letter L: the card declares master
  fingerprint 00000000 for it, which matches no seed (§4): give the
  seat's mk1 plate minted from its key record, which carries 00000000,
  with `--keys`" (`error.rs` L1258 to L1266; test
  `jfm_msg_zero_fingerprint_seat`, `jf_items.rs` L3383 to L3398);
- `apply_seat_checks` (`seating.rs` L1560 to L1580) prints "seat @j:
  nothing fills it, so `--seat-check` value <p> checks nothing" for a
  value at an unfilled seat.

So the fold's reason, "the kit values, where the notes give them,
confirm the seat instead" (L12294 to L12295, and L7787 to L7788), is
false at a `00000000` seat. The line dead-ends for the right holder,
which is the fault I-2 exists to fix. The move's new step (2) (item 16,
L19475 to L19485) has the same gap: at a kit that holds every seed, on
an `upgrade` card that declares `00000000`, its `--seeds`-only form is
refused the same way.

Fix (L12284 ff., replacing "printed where the holder's kit notes give
no value, but in the form the card declares"):

> printed at such a seat whatever the kit's values, since no seed and
> no value fills a seat that declares `00000000` (§4 step (1)), in the
> form the card declares, …

At L12246 ff., add after "holds an mk1 plate or needs the device
record": "(at a seat the card declares `00000000` for, every such kit
needs the record)". In the move's step (2), add: "and, at a seat the
card declares `00000000` for that the kit's seed fills, the record
`"[00000000/<path>]XPUB"` in `--keys`". Add a build-impact test: the
I-2 line followed at a kit that gives values and holds no plate, exit 0.

### I-2 — md's route quotes TEMPLATE in single quotes, but TEMPLATE holds `'` (M-1)

Location: L13890 to L13896 (§5c mixed-md1 refusal), status entry item
(5) L7809 to L7815, build impact (5) L7969 to L7971, FOLLOWUPS
`mr-jf8-cd-spec-items` (5).

Problem: the printed command is `md encode 'TEMPLATE' --key @0=XPUB_0
…`, and TEMPLATE writes each `@i` with its origin path, as in the
fold's own example `@0/48'/0'/0'/2'/<0;1>/*`. md-cli 0.20.3 `inspect.rs`
`fmt_origin_path` (L165 to L175) prints hardened steps as `'`. A `'`
inside a single-quoted word ends the quote. The shell then reads the
template's `<`, `;` and `*` unquoted: `<0` becomes an input redirect,
`;` ends the command, and `1>/*…` becomes an output redirect. As
printed, the command cannot run.

§7 *Input and output* already double-quotes a record for this reason
("double-quoted since an unquoted `'` in its path opens a shell quote",
L12237 to L12238), so the route contradicts the spec's own quoting
rule. "Reproduced byte for byte" cannot be true of this text as written:
the check must have typed it some other way.

A second gap: "each `@i` followed by its origin path as `md inspect`
prints it". md inspect prints `@0: [deadbeef/48'/0'/0'/2']` for a seat
with a fingerprint and `@1: m/48'/0'/0'/2'` for one without
(`inspect.rs` L120 to L134). Neither form is the one TEMPLATE needs.

Fix:

> `md encode "TEMPLATE" --key @0=XPUB_0 --fingerprint @0=FP_0 …
> --network <md-net>` re-encodes it, … TEMPLATE that template with each
> `@i` followed by its origin path, written as `md inspect` prints it
> without its `m/` and without a bracketed fingerprint
> (`@0/48'/0'/0'/2'/<0;1>/*`), in double quotes since `'` would end a
> single-quoted one

Apply the same change to the status entry, the build impact and the
FOLLOWUPS entry. Make build impact (5)'s test run the printed line
through a shell (`sh -c`), not as an argv vector.

### I-3 — The I-4 refusal is undefined for a key with no fingerprint or with `00000000` at a keyed seat, and the mechanism the build impact prescribes refuses both

Location: L19902 to L19910 (§7 `upgrade` *Keys*, "at a keyed seat whose
declared fingerprint is another, ends '(the md1 card declares
fingerprint <C> for it, and this key carries <F>)…'"); build impact (4),
L7963 to L7967.

Problem: the build impact says `uprun.rs` "checks every bound seat, the
keyed ones too", through `check_satisfies_in`. That calls `satisfies`
(`plates.rs` L1096 to L1098):
`slot.fingerprint.is_none_or(|f| key.fingerprint == Some(f))`. At a
keyed seat whose md1 declares C, this also refuses two keys whose xpub
already equals the md1's (the keyed-seat key check runs first):

- (a) an mk1 plate or record with no origin fingerprint. The text has
  no <F> to print.
- (b) a privacy record `[00000000/…]xpub`. §2's ruling (L8673 to
  L8681, §9 Q38) says a carried `00000000` decides nothing in `mr`'s
  own tests, and `upgrade`'s binding check is one of those. A refusal
  here contradicts it.

The remedy also turns dangerous in (b): "re-encode it … with <F> for
seat @i" with F = `00000000` replaces the md1's real fingerprint with
`00000000`. The new card can then no longer seat that seat's seed
(§9 Q38), and the plates minted with the real fingerprint fail §4
step (1) on it. Only the conditional "if <F> is the seat's master
fingerprint" stands between the user and that card.

Fix (L19902 ff.):

> and at a keyed seat whose declared fingerprint <C> differs from a
> fingerprint <F> the key carries, <F> neither absent nor `00000000`,
> ends "…"; a key at a keyed seat that carries no fingerprint or
> `00000000` is checked by its xpub alone, as before (§2: a carried
> `00000000` decides nothing)

In build impact (4), replace "`check_satisfies_in` gives the keyed
seat's text" with "a keyed seat's binding is compared by its carried
fingerprint only when it carries one other than `00000000`, not through
`satisfies`". Add tests: a fingerprint-less plate and a `00000000`
record bound at a keyed seat, each issued.

### I-4 — The I-4 refusal sends the user to "the mixed-md1 refusal", a text they never see

Location: L19902 to L19906 ("re-encode it as the mixed-md1 refusal says
(§5c *Fingerprints on every card*), with <F> for seat @i"); status entry
item (4) L7796 to L7799.

Problem: this is a printed refusal, and the user who meets it has an
md1 with a fingerprint for every seat. `mr` never printed the mixed-md1
refusal to them, and a § reference in printed text is not a route.
Followed as printed, the user does not know the `md inspect` then
`md encode` steps or the quoting (I-2 above). Run what you print fails.

Fix:

> … the md1 was encoded with a wrong one: re-encode it, giving <F> for
> seat @i and every other seat its declared fingerprint: <the md
> route>

<the md route> is the mixed-md1 refusal's text from "`md inspect
MD1_STRINGS` prints …" to "… moves no funds", with I-2's quoting, the
same placeholders and FP_i filled in from the md1. In build impact (4),
add: "the text carries the route (shared with (5))". In the test, add:
"the printed route, run with md 0.20.3, gives an md1 that `upgrade`
issues with the same binding".

### I-5 — The move's new step (2) dead-ends at a kit whose seed has a passphrase (item 16)

Location: L19475 to L19485 (§7 `create`, the order of a move);
status entry item (16) L7882 to L7888.

Problem: THEIR_OWN_SEED is "the kit's seeds that have no passphrase".
At a kit that holds a seed with a passphrase:

- the seed is left out of `--seeds`;
- the kit holds no mk1 plate for that seed's seat (§5c: each kit holds
  one mk1 plate for every seat whose seed it does *not* list);
- `verify`'s card form takes no passphrase (§6, L17067 to L17072).

So that seat has nothing to fill it, and the step is refused "no seed
and no plate given". That is the dead end item (16) cites as its reason
(L19483 to L19484), moved from the kit's other seeds to its passphrase
seed. §6's closing checklist gives that holder `"THEIR_DEVICE_RECORD"`
in `--keys` (L17069 to L17072). Step (2) gives nothing.

Fix (L19475 ff.):

> `--seeds "THEIR_OWN_SEED" --keys THEIR_KIT_PLATES
> "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS` …, THEIR_DEVICE_RECORD
> the record of each seat a kit's seed with a passphrase fills, as §6's
> closing checklist gives it (`"[00000000/<path>]XPUB"` at a seat the
> card declares `00000000` for, §5c), left out at a kit that holds no
> such seed

The leaving-out clause then reads "`--keys` out at one that holds no
mk1 plate and no such seed". Add a build-impact test: the step followed
at a kit holding a passphrase seed, exit 0.

## Minor

### M-1 — The I-4 refusal is bypassed by dropping the binding, and has no branch for a mistyped <F>

Location: L19902 to L19910; L7792 to L7808.

At a keyed seat the binding is optional ("a `--keys @i=` given for it
must be the same key"). A user refused by I-4 can leave the binding out
and get the card declaring <C> issued, exit 0. That is the outcome I-4
calls wrong ("every plate minted for that seat later fails"). The fold
cannot check a seat it is given nothing for, but the refusal should not
make dropping the binding look like a fix.

The text also covers only one branch: <F> is the seat's real
fingerprint. When <F> was mistyped into a hand-written record, the
user gets no advice, and "re-encode with <F>" would put the typo into
the md1, where the binding then agrees and passes.

Fix: append to the I-4 text

> ; if <F> is not what seat @i's signer shows as its master
> fingerprint, the record was copied wrong: give it as the signer
> exports it. Do not leave this binding out to pass: the card would
> declare <C>

and replace "if <F> is the seat's master fingerprint, its device
record's" with "if <F> is the master fingerprint seat @i's signer
shows".

### M-2 — The passphrase warnings loop, and the kit-note line is lost, when the given card's seat of letter <L> is another seed's

Location: L20757 to L20771 (parentage form), L19261 to L19274
(R8-15(a)), L15269 to L15277 (the creator's kit note).

Each warning admits that "that seat may be another seed's of letter
<L>", which is why it is a warning and not a refusal. In that case the
passphrase is right, and the remedies cannot resolve it:

- "run this check again and type seed <L>'s passphrase again" and
  "rerun with the right passphrase" warn again every time;
- "do not add it … until the warning above is resolved" never lifts;
- L15274 to L15276, "the rerun … with the right passphrase, prints
  it", is false here: the kit-note line is never printed.

No fund loss, but the advice loops, and a correct fingerprint is kept
off paper with no way back.

Fix: end both warnings with

> ; if it is another seed of letter <L>, the passphrase is right:
> compare <fp> with the master fingerprint seed <L>'s signer shows
> with that passphrase, and add the line by hand if they match

and qualify L15274 to L15276: "prints it, unless that seat is another
seed's, where the warning's comparison decides".

### M-3 — The hot-seat sentence's "which a kit that lists neither seed <L> nor `hot` holds" omits the exception the fold's own reason names

Location: L10441 to L10443 (§4, item 22). The reason (L10446 to
L10448) says the plate is in every kit that lists neither "an
executor-mode heir's excepted", but the printed text drops that
exception. An executor-mode heir who follows it looks for a plate their
kit does not hold.

Fix: "…, which a kit that lists neither seed <L> nor `hot` holds (an
executor-mode heir's executor holds it)".

### M-4 — Item 18's fix goes through the shared `coin_remedy`, and `create`'s own keys keep the cause it fixes

Location: L15580 to L15588; build impact (18) L8015 to L8017.

`plates.rs` `coin_remedy` (L1750 to L1758) is shared. It is also called
by:

- `seat.rs` L691 (recovery verbs, where "rerun with `--network …`" is
  right);
- `plates.rs` L1429;
- `create.rs` L1191, L1286 and L1292 (`create`'s `--keys` at the other
  coin type).

Changing it as the build impact says alters texts the fold does not
touch. Item 18's reason, "in `create` the run's `--network` makes the
card, so the rerun alone led a testnet run into mainnet-only refusals",
applies equally to `create`'s plate and record texts at the other coin
type (`create.rs` L1191 to L1192, "it is this seat's path on mainnet:
rerun with `--network main`"). They keep the bare rerun.

Fix: in build impact (18), have `hotrecord.rs` build its own tail and
leave `coin_remedy` alone. Then either extend the re-export-first
wording to `create`'s keys at the other coin type (§7 `--network`'s
plate text in `create`) or record it as a follow-up.

### M-5 — `upgrade`'s "has no key" text at a `00000000` seat still offers "its mk1 plate" unqualified

Location: L19718 to L19724.

At a seat the md1 declares `00000000` for, the text reads "KEY its mk1
plate or the record its signer exports at <path>, written
`[00000000/<path>]XPUB`". A co-signer's mk1 plate with its real origin
fingerprint fails the binding check there. That is the I-3 loop again,
for plates.

The binding refusal's remedy (L19893 to L19895) names only "the record
its signer exports". The creator often has the co-signer's plate, not
their signer.

Fix: "KEY its mk1 plate minted with `--origin-fingerprint 00000000`, or
the record …, written `[00000000/<path>]XPUB`, XPUB the xpub its signer
exports at <path> or its mk1 plate carries".

### M-6 — "beside such a kit" in the closed heirs' clause has no clear antecedent

Location: L12259 to L12261. "such a kit" can be read as "a kit that
holds an mk1 plate or needs the device record", the last-named kind.
That would drop the clause where the open holder's kit holds every
seed. FOLLOWUPS and the reason say "beside an open holder's".

Fix: "when a sealed or executor-mode heir's kit holds that seed beside
an open holder's kit (the creator's, a co-signer's or an open
heir's), …".

### M-7 — The mixed-md1 route both prints a `--key` per seat and none for a keyless md1

Location: L13895 to L13899: "one `--key` and one `--fingerprint`
printed per seat" against "(… no `--key` for a keyless md1)". A
partially keyed md1 fits neither form.

Fix: "one `--key` per seat the md1 keys and one `--fingerprint` per
seat".

## Nit

### N-1 — One line over 74 characters

L12291 is 93 characters ("(*default*, not yet built, prescription
check of spec PR 67 I-2: …"). Rewrap.

### N-2 — Ragged rewraps left by the inserts

L8700 ("Engrave those same cards: the stub binds the"), L13916 to L13917,
L15274 to L15275 ("(*default*, not"), L17593 to L17594 ("value of"),
L18020 to L18021, L19909 to L19911 ("every card"). Rewrap the
paragraphs.

### N-3 — Off-target citations

- §4 "L10440 to L10472": the clause starts at L10439 ("place "the hot
  seat is …").
- Build `sibling.rs` `order_of_move` "(L1226)": the fn is at L1202;
  L1226 is its step (2) text.
- `error.rs` `LetterTypedUnconfirmed` "(L1615)": the variant is at
  L1617; L1615 is its `#[error]` text.
- `kits.rs` L2330 to L2336 prints `h.parent_fingerprint`, the card's
  field. Note that leaving the kit line out does not change what the
  card carries.

### N-4 — The R8-15(a) "never echoed" rule is missing from the parentage warning; two defaults lack a reason

- The parentage form's new warning (L20759 to L20765) does not say "the
  passphrase never echoed", as R8-15(a)'s does (L19271).
- Item (14)'s "(*default*, reading 3)" (L7874 to L7875) gives no reason.
  The normative text does, so the status entry could say "(*default*,
  reading 3: the plural names each heir)".
- Build impact (4)'s "(`ruled`, L195, …)" uses the house word "ruled"
  as a code identifier. Write "the `ruled` list" to keep it apart from
  owner rulings.

## Checked and found sound

- Every § and line citation in "Cited by § and line" and the items
  points at the text it names at `d3c34879`; the item (15) erratum
  target L7272 holds "bob2 still refused at the wallet half".
- Build citations at `8dfd13b4` hold, apart from N-3:
  - `uprun.rs` L195 `ruled`, L208 to L210 "has no key", L233 to L241;
  - `plates.rs` L1109 `check_satisfies_in`, L1119 to L1123;
  - `create.rs` L2458 warning, L2941 to L2950;
  - `upgrade.rs` L279 `admit`;
  - `parentage.rs` L368 to L385, L676 to L691;
  - `sibling.rs` L1510, L1534 to L1536;
  - `guard.rs` L2867;
  - `error.rs` L3599, L3779, L1704;
  - `seating.rs` L4937, L5168, L5550;
  - `seatcheck.rs` L13, L62;
  - `hot.rs` L817; `kits.rs` L2697, L3606; `policy.rs` L431;
  - the test lines in `m13a_create_sibling.rs` and
    `pr37_build_readings.rs`.
- md-cli 0.20.3 has `--key @i=XPUB`, `--fingerprint @i=HEX` and
  `--network mainnet|testnet|signet|regtest`; `md inspect` prints origins
  per `@N` (F-219).
- The I-3 "has no key" record and binding remedy agree with §4 step (1)
  and with §2's carve-out for the `create` warning (L8696 to L8699).
  `upgrade`'s required witness still checks a hand-written
  `[00000000/…]` xpub.
- I-1 (no `--word1` at a `00000000` seat) agrees with review r258 M-5,
  R8-1 and PR 67 build impact (10).
- The parentage passphrase comparison goes by fingerprint, so the
  passphrase is never printed. A `00000000` seat is skipped by the
  built `sibling::real` and by §2's ruling.
- Brackets, backticks and quotes are balanced across the diff, and the
  FOLLOWUPS entry lists exactly the not-yet-built items.

r262: C/I/M/N = 0/5/7/4
