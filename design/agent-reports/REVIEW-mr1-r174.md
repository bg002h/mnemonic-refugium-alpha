# REVIEW-mr1-r174 — Q43 fold (mint from the hot child's public record)

C / I / M / N = 1 / 4 / 8 / 4

Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` at a281c58 on
`claude/project-thread-4ymwbf`, read in full: status entry L4320-4386,
§3 L5194-5199, §5c L9555-9572 and the new block L10277-10441, §7
`create` synopsis L12336-12338, record paragraph L12871-12893, usage
errors L12928-12937, closing checklist L13380-13391, `upgrade`
synopsis L13465-13467, `verify` parentage form L14076-14133, §7a
L16053-16058, §9 Q43 L16792-16822. Sites read against it: §3 bundle
list and decode rules (L5176-5290), §5c hot seat, guardrail,
`--hot-on`, search, floor, history, `--compromised`, `--retire-child`,
`--first-hot-child`, parent confirmation, one device one child,
passphrase and stdin rules (L9220-10275), §7 usage-error list
(L12037-12100), cheap-wallet step (L12900-12925), `verify` card form
(L13833-13870), `upgrade` hot seat check (L13651-13675), §9 Q25 and
Q44. External facts checked against FACTCHECK-mr1-q43-bip85.md (BIP
85 path `m/83696968'/39'/0'/{words}'/{index}'`, all hardened; HMAC
then PBKDF2 into a new master; signer menus) and RECON-mr1-q43.md;
UI spec §4.6.1, §4.6.4, §4.6.5; build `mr-codec/src/history.rs`
`hot_on_plan` (L842-960). Line lengths and pronouns of the added text
pass; brackets in both synopses balance; "No wire change." holds (the
sharing form writes §3's existing 23-bit child entry).

## Critical

**C-1. "i above the online floor" refuses every `--hot-on` and every
sharing-form record run, and the sitting refuses them again.**
L10322 ("and i above the online floor (below), else …"), L12880-12881
("the record's index must pass the letter test and lie above the
online floor"), L10412 ("refuses when that plan … puts i at or below
its floor") and `verify` step (4) L14113-14118 apply to every record
run. But `--hot-on` takes the child **at** the history floor, never
above it (§5c L9504-9509; build `hot_on_plan` asserts
`history_floor == Some(c.index)`), and the record run's online floor
counts every given card naming L (L10333-10337), the named card
included, so the online floor is at least i. Every `--hot-on` record
run (L10351-10362), and every sharing-form run (L10387-10404), is
therefore refused online; and were one minted, the sitting's step (4)
would tell the owner to "mint again with a child above index <f>",
breaking the one shared child the app depends on (UI §4.6.1). The
same rule is in the status entry (L4334) and in Q43's summary.
Fix: in all four sites, state the `--hot-on` case apart: with
`--hot-on` (either form), the record's L/len/i and child letter must
equal the named card's entry, i must equal the online **history**
floor, and no other history input, nor a retired child, may sit at
or above i other than this same child (§5c's `--hot-on` rules, read
with the record run's history inputs); the online-floor test applies
only without `--hot-on`. At the sitting, step (4) for a `--hot-on`
mint is the seed-L plan's `--hot-on` checks (step (3)), not "above the
floor". Add a vector: S minted by record, then V by record with
`--hot-on S`, passing online and at the sitting.

## Important

**I-1. The sharing form admits a `--hot-on` card by letter or by the
owner's answer, against §5c's one rule, and leaves "no" undefined.**
L10393-10397: with a cheap-wallet-only named card, the child is
checked "by parent letter, length, index and child letter alone …,
that card then counting as history only when the owner's own". §5c
L9500-9505 says the r22 M6 check refuses a `--hot-on` card whose child
cannot be confirmed, "so an owner's-own answer never admits one, and
the two read as one rule" (r30 N-6), and `hot_on_plan` returns
`HotOnCannotConfirm` for any unconfirmed card. The fold neither
carves the sharing form out of that sentence nor says what happens
when the owner answers no (the named card must be a history input,
L9500, so is the run refused, and with which text?). A builder will
either keep the refusal (the form never works for its main case) or
drop it for every `--hot-on`. Fix: amend L9500-9505 and §7 L12846-12849
to name the exception (sharing form, named card with no hot seat:
admitted only as the owner's own, the letter and, with seed L, the
derived letter matching); give the refusal text for a "no" ("set <id>
is not counted as your own card: the sharing form needs it as seed
<L>'s history"); state that with seed L given the sitting-free run
still derives the letter.

**I-2. The sitting does not bind the record to the card, and the
record it checks is retyped.** `verify` step (2) L14093-14099 derives
"child <len>/<i>" (from the record) and compares the letter with the
record and the entry's child letter, the fingerprint with the TLV on a
hot-seat card, and the key and four accounts with the **record** only.
Nothing checks that the record's L/len/i equal the card's child entry,
and nothing compares the hot seat's key with the card's own evidence
(its Pubkeys TLV key, or the hot seat's mk1 plate given in `--keys`).
The closing checklist (L13387-13390) has the user type HOT_RECORD
again "as given here". So on a `--no-fingerprints` card, or a
cheap-wallet-only card (4-bit letter only, risk (3) L10424-10427), a
correct record typed at the sitting passes while the card and the hot
device were minted from a wrong one: the cheap wallet and hot seat are
then not seed L's child, and nothing restores them (risk (1)). Fix:
step (2) refuses unless the record's L/len/i equal the card's child
entry, and compares the derived key at the hot seat with the card's
Pubkeys TLV key or the hot seat's given plate when either exists;
`create` prints the sitting command with the record's values filled
in (each `--hot-key` value single-quoted), not a HOT_RECORD
placeholder, and prints the child's fingerprint and BIP 86 first
address on the checklist line, which the sitting's pass line repeats.

**I-3. A stolen or retired child given under another index passes
online, though an online check exists.** Risk (4) L10427-10429 says
reuse of a retired or stolen child is caught "online, the floor of
every card naming L, `--retire-child` and `--compromised`". The floor
tests only the index the record claims; the words of A/24/2 (stolen)
given as A/24/5 pass every online check when their letter is free,
and the hot seat then holds the thief's key until a sitting that
nothing enforces in a CLI run. Yet the record's fingerprint can be
compared online with every given card's hot-seat Fingerprints TLV
entry (and its identified key with the record at that path): a match
with a card whose entry is not the record's L/len/i, or with a card
given with `--compromised`, proves the words are that card's child.
The fold uses this match only to count a card as history (L10340).
Fix: add the refusal ("hot child <len>/<i>'s record is set <id>'s hot
child <len′>/<i′> by fingerprint: these are that child's words, not
child <len>/<i>"; for a compromised card, the thief's-key text), and
correct risk (4) to say a mislabelled stolen child with no such card
given is caught only by the sitting. Consider adding the child's
fingerprint to the device line so §7a's `--retire-child` lists can be
matched too.

**I-4. The required sitting cannot run for a passphrase parent in the
build or the app as specified.** The parentage form needs seed L and
its passphrase (`--passphrase <n>=…` or the prompt, L14080, step (1)
L14085-14090). §9 Q44 records that `verify`'s `--passphrase` and
prompt are a build gap (`mr-m11-passphrase-prompt`), and UI §4.6.5's
fallback gives "a hot child's parent with a passphrase … as the hot
child's own words", which step (1) refuses ("seed <L> … must be given
once in `--seeds`"). UI §4.6.4 also runs parentage as a library
`hot_child` comparison, without the history rerun or the seed-L routes
that the parentage form now requires. A `--hot-parent-passphrase yes`
record run thus prints a required step no tool can perform. Fix: name
the dependency in Build impact (the parentage form ships with, or
after, `mr-m11-passphrase-prompt`; until then a record run with
`--hot-parent-passphrase yes` is refused or says the step needs that
build), and add to the companion note that the app's closing sitting
must run the parentage form, not only `hot_child`.

## Minor

**M-1. A tried child at or below the online floor is refused.**
L10373-10376 refuses a tried child "whose letter is free on this card,
… so its letter did not pass it over"; one at or below the floor was
passed over by the floor, not its letter. With risk (5)'s "the app
gives every child typed into it" (L10430-10431), a child typed before
the floor was known blocks the run with a misleading remedy. Fix:
apply the letter test only to tried children above the online floor.

**M-2. Which value is the hot child is under-specified.** L10366-10369:
"the value at the highest index, at `--hot-child`'s length". Not
said: that value's parent letter must be `--hot-child`'s (only tried
values are checked for "another parent"); what happens with no value
at that length; that "above the hot child's index" (L10370) can only
be the other length; and that a same-length typo above i silently
becomes the hot child, caught only at the sitting. Fix: state each,
or mark tried values explicitly (`--hot-record-tried`).

**M-3. Shared paths among the `--hot-key` records.** "No path twice
and none missing" (L10314) does not say what to give when the hot seat
path equals an account path (an `upgrade` md1 whose hot seat is at
`m/84'/0'/0'`) or a `--hot-on` card's hot-seat path equals this
card's; nor the exact required set ("where that card needs it",
L10301, means: no Fingerprints TLV entry at its hot seat). Fix: one
record per distinct path, serving every role at it; list the required
set.

**M-4. Check order, exit codes and usage-error wording.** L10311-10327
lists the online checks with the index syntax after the letter test,
which needs i; the order and whether a malformed `--hot-record` is
exit 2 (parser) or 1 are not given, nor the refusal when the hot
value's L/len differ from `--hot-child`. L12931-12932 "without
`--hot-key` and `--hot-parent-passphrase`" reads as "without both".
Fix: syntax first (exit 2, as for `--retire-child`'s form, or say 1),
then L/len against `--hot-child`, paths, fingerprint, letter, floor;
"without either `--hot-key` or `--hot-parent-passphrase`".

**M-5. `--keys @j=` for the hot seat in a record run.** §5c L9238-9244
compares a given hot-seat key with the derived child's key. The fold
does not say a record run compares it with the record's hot-seat key
(or refuses it). Fix: one clause in the record paragraph.

**M-6. The checklist placeholders.** HOT_RECORD (L13387) stands for
`--hot-key` records whose paths carry `'`, which unquoted opens a
shell quote (the reason THEIR_DEVICE_RECORD is quoted, L3926-3933);
"KEY_1, KEY_2 … of each seat" (L13385-13386) includes the hot seat,
whose key is in HOT_RECORD. Fix: fill the values in (I-2), or quote
each; say "each cold seat".

**M-7. "Used up anyway" overstates.** L10337: indexes a record run
passes over because of another seed's card of letter L (a co-signer's
`--sibling`) would not be passed over with seed L given; they are used
up only by this run, and such a card can push the floor to 15. Fix:
say so, and that giving seed L at the mint avoids it.

**M-8. Sharing-form edges.** (a) The letter-free test must be explicit
for the sharing form: a cold seat of the child's letter would be read
by decode as the hot seat (§3 L5199-5201) or refused (§3 L5262).
(b) The "pass `--hot-on <id>`" hint (§5c L9871-9879) prints only when
the new card has a hot seat, so the form's main case, a later
cheap-wallet-only card, never gets it. Fix: say "checked as `--hot-on`
is, the letter-free test included"; extend the hint.

## Nit

**N-1.** L10319: a printed text ends "as tried (below)", a spec
cross-reference inside `mr`'s output. Drop "(below)".

**N-2.** L10346: the record-run own-card question ends "[yes/no]:";
§5c's derived text (L9845-9848) has neither. Make them one form.

**N-3.** L10363-10364: "takes the index and the word count as free
entries"; FACTCHECK §2: the word count is a menu choice, and Passport
pre-fills the next index. "takes the index as a free entry and the
word count from a menu".

**N-4.** Status L4374-4376: the byte-identity test needs the parent
run's search to take the same i, not only the floors to agree.
