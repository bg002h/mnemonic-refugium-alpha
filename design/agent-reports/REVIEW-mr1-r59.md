# REVIEW-mr1-r59: adversarial review of the E45 fold

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md`
(status entry "Build errata E45 fold, not re-reviewed", §4 seating
`#k`, §5c keyed-card vector, §7 intro `--keys`/bindings, new §7 "Input
and output" paragraph, §7 `current`), with
`design/agent-reports/FOLD-e45.md` and the E45 erratum text (scratchpad
`errata.md`, "## E45" to end). Build read at
`origin/claude/project-thread-o0042a` (`9313f4d`): `crates/mr-cli/src/`
(`common.rs` `CardString`, `seed_like`, `secret_kind`,
`scrub_clap_error`; `main.rs` write-error handling; `current.rs`;
`units.rs`; `repair.rs`; `handout.rs`; `exit_codes.rs`),
`crates/mr-codec/src/current.rs`, tests `m11_member.rs`,
`m11_cross.rs`, `m11_fold.rs`, and `design/FOLLOWUPS.md`. md-cli's
`order_and_seat` and `directive.rs` read at descriptor-mnemonic
`6cf6599`.

**Totals: 0 Critical / 2 Important / 7 Minor / 7 Nit.**

## What checks out

- **Defect (1), the §5c keyed-card vector.** Correct and sufficient.
  The upgrade in the vector (`--role alice=creator:A,B,C`, keyed for
  `@0` only) mints extra plates for `@1` and `@2`, so "seat @2's extra
  plate" exists. With seeds A, B: `@0` is filled by the Pubkeys TLV
  (a0) and confirmed by A; `@1` by B (fingerprint); `@2` needs exactly
  one more key, and the plate supplies it (its origin fingerprint
  confirms letter C on this fingerprinted card). Nothing else is
  missing (`--for-spend` runs no tip check). The wording matches §5c's
  other vector (L5435, "`--keys <seat @2's extra plate>`"), and the
  build test `m11_member_vec_a0_keyed_card` passes `fx.plate(2)` per
  network, testnet and signet, exit 0. The r34 record at L894 is
  rightly left as a record.
- **Defect (2), §7 intro.** `decode` is dropped. The synopsis
  (L8456) takes no `--keys`, and `m11_cross.rs:186` asserts
  `decode --keys` exits 2. But see I-1: §2 still says it.
- **`verify`'s `@i=` stored numbering** matches
  `m11_cli_keys_binding_numbering` (swapped bindings exit 1).
- **`current`'s `--lead`/`--min-lead`.** `parse_duration` matches the
  syntax text (y = 31,557,600 s, w, d, h, bare = days, comma groups of
  three in the whole part only). `lead_of` counts a block at 540 s, so
  "meets L when at least ⌈L / 540 s⌉ blocks past the tip" is exact. The
  hand-out verbs' `--min-lead` is whole days (`parse_days`, u32), so
  §7a step (1)'s "M your `--min-lead`" is accepted by `current`.
  Against the owner rulings: E28 §1's common rate ρ (L6735) governs
  the open, reorder and far-lock tests (and the consented hand-out
  print), not `current`, whose 540 s predates the fold. §7a step (1)
  (r33 N-5, r34 N-7) needs one conversion inside `current`. With 540 s
  for `--lead` and 600 s for `--min-lead`, `--lead M --min-lead M` could
  print "a lead of at most L′" with L′ ≥ M, which is what r34 ruled
  impossible. So the reading is required, and no owner ruling is
  contradicted. The residual gap with `address` is M-1.
- **`current`'s texts** match `mr-codec/src/current.rs`: answer and
  wallet forms, the branch-only note, `days_count`, `years_down`,
  `nearest(last)` for "ends at", `migration_line`. The I1 line
  (`open_at_tip` at the answered epoch, consent only for
  `Marked { open_consent: true }`) matches §7a's S′ = S ruling.
- **`older()` heir form.** `older_lines` always prefixes "if this is
  an heir's path: ".
- **`#k`.** `order_and_seat` sorts by
  `mk_codec::bytecode::encode_bytecode` ascending, and `directive.rs`
  numbers `#k` from 1. The §4 text is right.
- **Closed pipe and write errors** match `main.rs`: a closed pipe
  (BrokenPipe) is quiet and keeps the code. Any other write error
  prints "mr: cannot write the output: …" and turns 0 or 5 into 1,
  while a failing code is kept. `>&-` is not caught.
- **The passphrase item is handled right.** It is a build gap, not a
  reading. §5c L5463 keeps `--passphrase <n>=…` "or a prompt per seed"
  (r19 M3). The build has neither (FOLLOWUPS `mr-m11-passphrase-prompt`,
  tier v0.1-blocker), and Build impact (11) says "differs" with the
  right direction.
- **Build impact test names.** All 16 cited tests exist on the
  branch, and both FOLLOWUPS ids exist.
- **'-' lines.** All 7 are intentional: each is replaced by an edited
  or reflowed line, and no text is lost. No added or removed line
  exceeds 80 characters.

## Findings

### I-1 (Important): §2 still says `decode` takes records as keys

The E45 defect (2) is the sentence "records … accepted by … `decode`".
Its twin in §2 "Records and surplus plates" (L2715–L2717) is unchanged:
"`[fingerprint/path]xpub` records carry no stub and prove nothing about
the plates, so they are accepted only by `create`, `upgrade`, `decode`
and `verify` as keys". Six lines above (L2703), §2 itself says
"`decode`, which takes no plates". The task's check "no other text
still says decode takes keys" fails here.

**Fix (L2716–L2717):** "…so they are accepted only by `create`,
`upgrade` and `verify` as keys (`decode` takes no keys, E45); `member`
and `address` require mk1 cards, …". Add "and §2's twin sentence" to
status (2): "`decode` is dropped from it and from §2's 'Records and
surplus plates'".

### I-2 (Important): "Input and output" misstates which verbs refuse a non-`mr1` card argument, with which code, and naming what

The new paragraph (L7682–L7687) says: "A card argument without the
`mr1` prefix is refused (exit 2) and never echoed: `mr` names only what
it looks like, e.g. [seed words] (a single word too), an ms1, mk1 or md1
string, an extended private key, a WIF or base58 key or hex, and quotes
only a bare integer". The build (`common.rs` `CardString`, `units.rs`
`template_failure`) does something narrower:

- **Every verb** refuses, with exit 2, only a value that is seed words
  (a single word too), an ms1 string, an mk1 string or an md1 string.
- **`member`, `address` and `current`** (`mr1_only: true`) also refuse
  any other non-`mr1` value with exit 2. They say generically "a card
  argument is not an mr1 string (not echoed); …" and quote only a bare
  integer. They do **not** name an extended private key, a WIF key or
  hex.
- **`decode` and `verify`** pass any other value to the card decoder.
  It refuses with **exit 1**, unechoed. **`repair`** gets its own code
  **2**. `m11_fold_card_arg_never_echoed` asserts only "not 0" and "not
  leaked" for these.
- **`units`** reads the value as a template. A value with no `(` exits
  **1** with "not a template or an mr1 string: the argument looks like
  <kind>". This is the only place the kinds "an extended private key",
  "a WIF or base58 key", "hex of <n> chars" and "a bare word" are named
  for an argument. The usage-error scrubber also uses them.

So "(exit 2)" is wrong for decode, verify and units. The list of named
kinds belongs to `units` and the scrubber, not to the card-argument
refusal. Status (d), "a card argument without the `mr1` prefix is
refused unechoed", inherits the over-generalisation. So does Build
impact (6), "match the build default".

**Fix (replace the paragraph's first two sentences):** "**Input and
output** (*default*, E45). A card argument that does not start `mr1` is
never echoed. Every verb refuses one that is seed words (a single word
too), an ms1, an mk1 or an md1 string (exit 2), naming only what it
looks like, e.g. "a card argument looks like seed words (<n> words, not
echoed): seeds go in --seeds, and a card is its mr1 strings".
`member`, `address` and `current` refuse any other such value too (exit
2), quoting only a bare integer ("`5` is not an mr1 string; epoch and
slot are named flags"). `decode`, `verify` and `repair` refuse it as a
card, unquoted, with their own failure code. `units` reads it as a
template: a value with no `(` is refused (exit 1) naming its kind, "an
extended private key", "a WIF or base58 key", "hex of <n> chars", seed
words or "a bare word", each "not echoed", and a template's parse
error replaces any part of those kinds by its kind." In status (d),
write "a card argument without the `mr1` prefix is never echoed (every
verb refuses a seed-, ms1-, mk1- or md1-like one with exit 2)".

### M-1 (Minor): `current` at 540 s can call a row ended while `address` at 600 s still hands it out; say so

§7a step (1) sends the owner to "Moving to a new set" when `current
--slot S --lead M --min-lead M` refuses. `current` needs ⌈M / 540 s⌉
blocks, but step (2)'s `address --min-lead M` needs only ⌈M / 600 s⌉
(§6 L7088). At 30 days that is 4,800 against 4,320 blocks. A slot whose
last valid epoch has a height lock 4,320 … 4,799 blocks past the tip
is therefore "ended" to `current` but still receivable to `address`.
The error is on the safe side (moving early, never handing out short),
but r33 N-5's reason for the flag was exactly "verdicts from two
different thresholds".

**Fix (append to the new §7 `current` sentence, after "as §7a step (1)
requires"):** "Since the hand-out verbs convert at 600 s, a slot can end
here while `address --min-lead M` still hands out its last epochs, for
a height lock ⌈M / 600 s⌉ … ⌈M / 540 s⌉ − 1 blocks past the tip (4,320
… 4,799 at 30 days): the verdict errs toward moving early." Add a
clause to status (b): "…needs the one conversion, which errs toward
ending a row early against the hand-out verbs' 600 s".

### M-2 (Minor): §6's 600 s `--min-lead` sentence is not scoped, so it still reads as governing `current`

L7088 ("`--min-lead`, a number of days, 0 or more …, applies to a height
lock as that many seconds divided by 600, …") names no verb. The fold
makes the exception only in §7 `current`, so a reader of §6 finds two
conversions for one flag name.

**Fix (L7088):** "`--min-lead` of `create`, `upgrade`, `member` and
`address`, a number of days, …, divided by 600, … (`current`'s
`--min-lead` is a duration at 540 s, §7, E45)".

### M-3 (Minor): "refuses exactly when no epoch meets M" omits the e_hi refusal

Without `--beyond-horizon`, `current` also refuses with "this slot ends
within the heir's scan" when the only epochs meeting M lie beyond e_hi
(`current.rs`, `Some(_)` arm, `got < min_lead`). §7a step (1) lists
both refusals, so the new sentence (L8746–L8748) is too strong.

**Fix:** "so `current --lead M --min-lead M` refuses exactly when no
epoch it may answer (up to e_hi, unless `--beyond-horizon`) meets M, as
§7a step (1) requires".

### M-4 (Minor): `current`'s several-slot labels and the invalid-member case differ from the build

The build (`mr-cli/src/current.rs`) has three differences from the
text:

- It labels a marked row's refusal "wallet at slot <s>: " always, not
  "slot <s>: ".
- It labels whenever `--slot` is absent, even for slot 0 alone.
- An invalid (0, s) is an `Error::InvalidMember` raised with `?`. That
  **stops the run** at that slot: earlier slots' output is printed,
  later slots are not asked, and the exit is 1. It is not one of the
  refusals collected over every slot.

The fold's "labelled "slot <s>: " when its text does not name the slot"
and "a slot whose member (0, s) is invalid is refused as an invalid
member" therefore misdescribe it.

**Fix (L8808–L8813):** "Without `--slot`, every slot's refusal is
printed, a marked row's labelled "wallet at slot <s>: " and any other's
"slot <s>: " when its text does not name the slot, and the run exits
1; … a slot whose member (0, s) is invalid ends the run there with the
invalid-member refusal."

### M-5 (Minor): the `older()` condition now carries a dead branch

The fold appends "the card records no roles, so `current` always takes
that form". The preceding "by the seat letters and the kit roles when
the card's seat map gives them" can therefore never apply. A port
reading the parenthetical in order still has to wonder when the seat
map "gives" roles.

**Fix (L8759–L8763):** "…is below L in seconds (not the rounded-down N;
r43 M-1), for every such path, marked "if this is an heir's path": the
card records no kit roles, so no path is known to be all the creator's
(*default*, E45; before E45, "for a path whose keys are not all the
creator's … when the card's seat map gives them")".

### M-6 (Minor): "§3's `mr repair` codes are untouched" is not quite true

The new rule turns a `repair` run that corrected (5) or found nothing
to correct (0) into exit 1 when stdout cannot be written (`main.rs`:
`SUCCESS | REPAIR_CORRECTED → FAILURE`). §3 lists only 0/5/2, "as `md
repair` does". The fold report says so ("applies to `repair` too"), but
status (d) says "untouched".

**Fix (status (d)):** "(§3's `mr repair` codes stand, a write error
turning its 0 or 5 into 1; the spec named no exit code but
`repair`'s)". Optionally add to the paragraph: "`repair`'s 0 and 5
included".

### M-7 (Minor): the fold introduces exit codes 1 and 2 without the scheme they come from

Before E45 the spec named no exit code but `repair`'s. It now says
"exit 2" (card argument), "exits 1" (write error, several-slot
`current`), but not the rule these follow. That rule is plan D9, which
`exit_codes.rs` pins "for the Go port": 0 success, 2 a usage error, 1
any other refusal or error. A port cannot infer, for example, the
exit code of a `member` refusal.

**Fix (first sentence of "Input and output"):** "Every verb but
`repair` (§3) exits 0 on success, 2 on a usage error (the argument
parser's, or a refused argument value) and 1 on any other refusal or
error (*default*, E45, as md-cli)."

### N-1 (Nit): "the hand-out verbs" leaves out `create` and `upgrade`

`create` and `upgrade` also take `--min-lead` at 600 s (L7706, L8297),
and neither is a hand-out verb. **Fix (L8746 and status (b)):** "(not
§6's 600 s for `create`, `upgrade`, `member` and `address`)".

### N-2 (Nit): status ruling list is shorter than E44's

E44's entry lists "Q11 with "Also suggest it", Q25 with its
consequences (1) to (7)". E45's has "Q11, Q25". **Fix:** "(the status
block, the §9 rulings, Q11 with "Also suggest it", Q25, C1, I1, E28 §1,
"Require a flag", E32 "Refuse")".

### N-3 (Nit): §5c reflow leaves a stub line

L5269–L5271: "(seat `@2`, …, E45) pass, on / that card and on its /
signet twin". **Fix:** reflow to "(seat `@2`, letter C, has no TLV key
and no seed there, E45) pass, on that card and on its signet twin keyed
the same way (with the twin's own plate), with `@0` confirmed…". The
parenthetical also makes explicit which plate the signet run uses; the
build uses the twin's plate.

### N-4 (Nit): §4 `#k` wording

"the cards ranked from 1 … in any given order" reads as if every card
is ranked, and "in any given order" is ambiguous. **Fix:** "(with md's
`#k` ordinal where chunk-set ids collide: the colliding cards ranked
from 1 by ascending canonical mk1 bytecode, whatever order they are
given in, as md-cli's auto-partition numbers them, *default*, E45)".

### N-5 (Nit): §7 `current`'s L syntax hangs off "for height locks"

"converted to blocks at 9 minutes per block for height locks: a whole
or decimal number with a unit, …" attaches the syntax to the height
conversion. **Fix:** "L is a duration: a whole or decimal number with a
unit, `y` (365.25 days), `w`, `d` or `h`, a bare number being days,
commas only as thousands separators of the whole part (`2,770d`); a
height lock meets L when it is at least ⌈L / 540 s⌉ blocks (9 minutes
each) past the tip."

### N-6 (Nit): the argv sentence should name what is actually exposed

"the process's argv … are beyond its reach, one reason the passphrase
prompt (§5c) reads from the terminal". §5c does not say where the prompt
reads from, and the useful fact is what stays in argv. **Fix:** "the
process's argv, and the parser's copies of it, are beyond its reach, so
words given in `--seeds` and a `--passphrase` given on the command line
stay there; the passphrase prompt (§5c), read from the terminal, keeps a
passphrase out of it."

### N-7 (Nit): status (b)'s "E28 §1's common rate governs the open, reorder and far-lock tests only"

L6782 has the consented hand-out print use the open test's common rate
too. **Fix:** "…governs the open, reorder and far-lock tests (and the
consented hand-out print) only".

## Verdict

Not GREEN until I-1 and I-2 are folded. Both are text-only. The rest is
wording, and no reading contradicts an owner ruling.
