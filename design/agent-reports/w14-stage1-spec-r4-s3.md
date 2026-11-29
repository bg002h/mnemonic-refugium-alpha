r4-S3: 0C/0I/1M/5N

# W-14 stage 1 spec, review r4, slice S3: rules, cases, advice, vectors, protocol (mr PR #112, head `9aa1940c`)

Reviewer: Opus, xhigh. Scope: the brief's slice S3 only
(`refugium-coordinator/coordinator/briefs/w14-stage1-spec-r4-slices.md`). Worktree
`/scratch/code/shibboleth/mr-spec-w14-stage1` read-only; build with
`CARGO_TARGET_DIR=/scratch/cache/w14s1-r4-s3-target cargo build --locked -p mr-cli`
(`mr 0.1.0-dev (9aa1940c)`); scratch and my scripts in `/scratch/cache/w14s1-r4-s3/`
(`tools/indep.py`, `tools/run.py`, `tools/cmp.py`, `tools/fx.py`; outputs `out_vectors.txt`,
`stage1vectors.out`; BIP texts in `bips/`). Line numbers are the spec's at `9aa1940c`.

No Critical, no Important. The vectors, the walk 2b rule and the BIP facts are all correct. Every
printed command uses flags that exist (or that stage 1 adds), with every required input. Every case
cell I tried is decided. One Minor: stale live text in §4. Five Nits.

## Minor

- **M1** [spec] §4 *Admission* (L12640-12643) still reads "D: The header-field rules of §3 for the
  horizon, the reserved flags (successor and floor, which must be 0 on a v1 card), …". Since stage 1
  the bit after the horizon's 5 low bits is the horizon's high bit. "No refusal reads it" (§3
  L11428), and E59 item 2 removes the floor-flag refusal. So this live decode list now names a
  refusal that §3, Build impact (3) and TRACE `w14s1_hdr_no_floor_refusal` all remove. (Its
  "successor … must be 0" has been stale since fold J.) E59 item 2's list of changed places leaves
  §4 out. It fails closed: a build that kept the refusal would refuse horizons 32 … 63 and fail the
  `w14s1_hdr_*` rows. No printed command depends on it. Likelihood conditions: (a) an implementer who
  reads §4 over §3, Build impact (3) and the TRACE pins. Fix: "the reserved flags (on a v1 card:
  none left; fold I's floor flag is the horizon's high bit since W-14 stage 1, §3), the own-wallet
  field, …", and add §4 to E59 item 2's list.

## Nits

- **N1** [spec] §9's closed records still give the old horizon: Q3 (L32858-32859) "the horizon
  field only raises it, 11 … 31"; Q23 (L33090-33096) "ranges **11 … 31 years**" and "fold J keeps
  the floor flag reserved, §3"; the layout item (L32808-32810) "horizon 5 bits (followed by the
  reserved 1-bit floor flag)". Fold J updated Q23 in place, so these are now stale. Fix: append
  "(W-14 stage 1: 11 … 63; the floor flag's bit is the horizon's high bit, §3, E59 item 2)" to each.
- **N2** [spec] A lone `1:B,D` given on a one-root set prints back two ways. Part 1b keeps its `1:`
  (L22618), so G31 and AT26b echo `--root-letters 1:B,D`. The later-card line prints the same root
  bare, `--root-letters B,D` (L22489). Read literally, G31 then says the line "gives a root value
  that is not here", so the holder stops and runs again with `B,D`: the same card, and harmless.
  Fix: G31's sentence "a root value that is not here (a lone `1:` value and the bare list are the
  same value)".
- **N3** [spec] §5e *Root-made seats* (L22383-22388): "only these read each root's own value: AT28,
  the successor's root rehearsal line, G31 and the later-card line". The list leaves out part 1b,
  AT26b's <values>, AT21 option (1)'s values and AT47's part 1b. Each of those prints one value per
  value, and each says so in its own text, so nothing is left undecided. Fix: add "and every text
  that prints the values (part 1b, AT26b, AT21's option (1), AT47's part 1b)".
- **N4** [spec] §7 `create` *Root mode: order of the run* (L27389-27390) still names a step "the
  chain;", which is fold I's term. E59 item 1 renames "the chain's other mentions in §5c, §5e T10
  and §7 `mr child`" but not this one. Fix: "the children (walk 2b, §5c);".
- **N5** [spec] AT31 (L22920-22925) also starts with "later cards" ("later cards of this set keep
  fingerprints …") and prints right after the later-card line. So in a `--root` run's creator kit,
  "the line \"later cards …\"" that every stage-1 pointer names matches two lines, and only one of
  them holds flags. This is harmless. Fix: point to "the line \"later cards are addenda or successors
  …\"", or leave it to the wording review.

## Check 1: create-input table (`--help` and clap at `9aa1940c`)

The clap definitions read: `crates/mr-cli/src/child.rs:33-55` (`--check` `requires = "card"`;
`--letters` `num_args = 1`, comma-delimited, possible values A … P, either case; positional
`MR1_CARD…`; `--card` `requires_all = ["check","card"]`); `create.rs:60-111,239` (`--root-letters`
`Option<BTreeSet<u8>>`, `requires = "later_card"`; `--horizon` `Option<u32>`, which conflicts with
`--addendum-to`); `mr lost-or-stolen --help` (`--held <seats>...` reads up to the next flag). The
global `--network` is in `main.rs:59`. I probed: a bare `--check` without a card exits 2 with clap's
missing `[MR1_CARD]...`; `--letters B,D mr1…` takes the string as the positional; a second
`--root-letters` today gives clap's "cannot be used multiple times"; `--root-letters ""`/`" "` gives
the parser's reason, so clap passes the empty value to the parser (relevant to `--grown ""`).

| Printed command (where) | Flags at head | Stage 1 adds | Required inputs |
|---|---|---|---|
| T8 / root rehearsal line `mr child --check --network <net> --letters <letters> MR1_CARD` (§7 L27339, L27180) | all exist | `--letters` in the text only | card ✓ |
| "has no key" tail `mr child --network <net> --letters <L>` (L27066) | exist | text | none (no card) ✓ |
| Sitting (3) / "The first sitting" step 3 / 2.2 `mr child --network NET --letters LETTERS` | exist | text | ✓ (LETTERS = step 2's `mr root --letters`) |
| step 7 / two-root / Restoring two plates / Rehearsing step 1 `mr child --check --network NET --letters LETTERS MR1_CARD` | exist | text | ✓ (LETTERS glossed from T8 or rehearsal line) |
| AT28 per root `mr child --check --network <net> --letters <L…> <new strings> --card <…>` | exist | one command per root | `--card` needs `--check` and a card, both given ✓ |
| successor rehearsal per root `mr child --check --network <net> --letters <L…> MR1_CARD` | exist | per root | ✓ |
| later-card line `--root-letters <v>… --grown none` for `create` (later card) | `--root-letters` single | repeatable, `<n>:` values, `--grown` | needs `--addendum-to`/`--supersedes`, which the pages give ✓ |
| same flags for `mr lost-or-stolen` | single `--root-letters` | repeatable, `--grown` | `--height`, `--time`, card: given by the pages' stems ✓ |
| part 1b / AT21 option (1) / AT47 part 1b, root line `… --root-letters <v> … [--room 16] --root - --root-first-card --seat-map <map>` | exist | per value | the new-root form gets `--root-letters` from part 1b (root named ⇒ AT34 forces it) ✓ |
| pages: root-plate-stolen, kept-as-lost `mr lost-or-stolen MR1_CARD [--destroyed] root --root-letters LETTERS --card … --held … --network … --height H --time T` | exist | repeatable | ✓ |
| AT26b / G31 / AT87c / AT34 / AT87 / gone seat / AT47 line 10 / required refusal: "run again with the values as printed" | — | text | ✓ |
| `--horizon 32 … 63` (`create`, `upgrade`) | exists, today 11 … 31 | the range, the >63 text, the help | ✓ |

No missing required input, no flag that does not exist, and no placeholder that cannot be parsed.
(Not a finding: printed successor commands carry no `--grown none`. A later-card run without it
"runs as before" in stage 1, and every kit's later-card line still prints `--grown none`. See the
out-of-scope line.)

## Check 2: case tables (every cell decided; quoted lines at HEAD)

**One value, `[N:]L,…` (§5e L22339-22360).** Accepted: `B,D`, `b,d`, ` B , D ` ("each item trimmed
of spaces"), `B,B,D` ("counts once"), `1:B,D`, `15:P`, `1: B`. Refused with the general reason:
`A`, `B,Q`, `BD`, `B,`, `,B`, `""` (empty bare list), `0:B`, `01:B`, `+1:B` ("no sign"), `16:B`
("1 … 15"), ` 1:B` and `1 :B` ("no space"), `:B`, `1:`, `x:B`, `1:B:D`, `none:B` (its letters part
is `B`; the <n> is bad). Refused with the none reason (the letters part is `none` in any case,
spaces ignored): `none`, `NONE`, ` none `, `1:none`, `2:None`, and also `16:none` and `x:none`,
because the none reason reads only "what follows its first `:`". A bad <n> with `none` therefore
gets the none reason. That is decided, if odd. `1:B,none` gets the general reason. Tabs: r1 N5
(deferred).

**The four cross-value refusals and their order (L22361-22377; step 1 L23146-23159; §5f
L23493-23496).** Rule 1: `B`+`B`, `B`+`1:C`. Rule 2: `1:B`+`1:C`, `1:B`+`1:B` (the lowest repeated
<n>). Rule 3: `1:B`+`2:B`, `1:B,C`+`2:B,C` → B; `1:C`+`2:B`+`3:B,C` → B, roots 2 and 3 (lowest
letter first, then the two lowest roots). Rule 4: `1:B`+`3:E` → root 2, "1 … 3"; `2:E` alone →
root 1, "1 … 2". Precedence: rule 1 over 2 over 3 over 4 (the TRACE combinations hold, e.g.
`1:B,C`+`2:C`+`4:E` → rule 3). Against the other refusals: clap (bad value, `--grown`/`--root-letters`
without a later card) → T25, T14, T16 (a `--root -` run without `--addendum-to`) → the required
refusal (it cannot overlap rules 1-4: they need values, it needs none) → rules 1-4 → the `--grown`
repeat; in `mr lost-or-stolen`, after its parser and before step 2, so before AT34 (step 5). A lone
`1:` value is one root (L22378). Accepted cases that the rules cannot catch: a one-root set split
into `1:B`+`2:D` gives the same union and the same card, AT28 names two commands that both pass
with the one plate, and G31's "2 roots" is the catch. Swapped numbers are r1 M2; a bare union for
two roots is r1 M7 (deferred).

**The high bit (§3 L11389-11408, L11418-11442; BI (3)).** Decode: flag clear → absent (10); low
0 … 10 and high 0 → refused, "a horizon of <y> years …"; low 0 … 10 and high 1 → 32 … 42; low
11 … 31 and high 0 → 11 … 31, the old cards' bits; low 11 … 31 and high 1 → 43 … 63; the header
ends inside the 5 bits → "ends inside its horizon field"; it ends after the 5 bits → the same text
"whatever they hold". (BI (3)'s field name "horizon high bit" disagrees: r1 M3, deferred, and TRACE
pins §3's text.) Write: `y & 31`, then `y >> 5`; y > 63 refused "does not fit 6 bits" (codec only,
because `create`/`upgrade` refuse > 63 first, exit 1, text L27913). Set id: the whole field is
outside the preimage, so a horizon of 52 has the same set id as 20, and its digest differs. The
order between the > 63 refusal and "no epoch axis" is left as today's code order, both exit 1:
not undecided in effect.

**Walk 2b (§5c L14624-14700).** Coin not 0/1 → G18 (codec only). Each index in BASE … BASE+4095:
an invalid k, the wrong letter, or an invalid child master → next index ("a miss spends its index").
The first hit is returned; exhaustion → T3g "passes index <b+4095>" (the probe prints
`b + window − 1`). Distinct letters never share an index, so they never share a child. An invalid
root master or prefix key → refused, T3g's class (unchanged). A letter outside B … P is r1 N4
(deferred, codec only). `mr child --letters D` without a card equals the full run's D (no shared
counter).

**The `[N:]L,…` name.** `--root-letters <[N:]L,…>` appears in both helps, both synopses
(L23305, L26881, L29520), the parser text (§5e) and `mr lost-or-stolen` ("its values, the
parser's refusals … are create's"). `--grown <none>` and its texts are decided (§5e L22496-22516).

**G31 (L22441-22458).** It prints on every `create --addendum-to`/`--supersedes` run (a
`--supersedes --root -` run included), in step 6, after AT87c passes and after AT26b, before AT21,
AT17, AT18 (step 7) and before AT22 (step 8). It does not print on a first card, on `upgrade`, or
when AT87c refuses. Values form: <flags> as part 1b (ascending <n>, a lone `1:` kept), <N> the
number of values, "root"/"roots". None form on every later-card run without values, a no-root set
included (MD2 (a)). Information only. Every cell is decided (N2 is wording).

## Check 3: advice lens (each new or changed text followed literally)

Followed on stage-1 kits (R3, R3A, R3S, RN, RA, RS, RNR as TRACE defines them): T8 and the
rehearsal lines (each root's mask letters = its seats' letters by T11m, and the hot seat's letter
is never in a mask); the "has no key" tail; "The first sitting" 3 and 7 (two roots: each plate
with its own T8 LETTERS; another root's plate gives AT20, exit 2, before the passphrase prompt);
2.2; Restoring (two plates: masks are disjoint, so any other plate exits 2 on its first letter);
Later cards; Rehearsing; the parser's two reasons (the none reason sends the holder to the line,
which never prints `none`, even after R3S replaced all of root 2's seats); rules 1-4; the required
refusal; AT87c (after R3S, the run on R3S must give R3 with `--card`, required by
`--no-other-retired-cards`, so E and F are found on the retired card); AT26b; G31 (both forms);
the later-card line (on R3S it keeps `2:E,F`, which is consistent with AT87c above); `--grown`;
AT28 and the successor's rehearsal line (a root with no letter on the new card is not named, R3S);
AT21 option (2); AT34; AT87; the gone seat; AT47 line 10 and the root line; the five pages; the
journal page; the horizon texts. Each reaches a runnable command or a correct stop, except the
deferred paths (r1 M1 "leave <L> out", M2 swapped plates, M7 bare union, M8 a newest card without
the line), each of which fails closed.

Kits made before stage 1: a one-letter-root fold J first card stays valid under walk 2b (its only
child is a first link). Its old line `--root-letters <list>` matches G31 and runs AT28 as printed.
Its T8 and rehearsal lines have no `--letters`, so "LETTERS the `--letters` your kit notes'
rehearsal line gives" cannot be filled literally, but the kit's own bare line still exits 0 under
stage 1's exit rule. A multi-letter root's card fails `mr child --check` with exit 1 and must be
re-made (L14685, RF L97). A two-root fold J line is r1 M7. All of these fail closed, and none
exists for real (RF L97).

## Check 4: vectors (independent of `stage1vectors.py`)

My own stdlib secp256k1, BIP-32, BIP-39 and BIP-85 (`tools/indep.py`; the wordlist is checked
against BIP-39's sha256 `2f5eed53…`) reproduces BIP-85's published 12-word and 24-word vectors
("girl mad pet …", "puppy ocean match …"). Re-derived independently (index and child master
fingerprint):

- FX1 (`root_fixtures.rs:52`, fp `6e47ee8e`): D mainnet 270036 `acbd6c37`, testnet 274131
  `fef1645d` (fold I gave 274161). It matches TRACE `w14s1_child_walk2b_indexes` "index 274131".
- FX3 (`root_fixtures.rs:70`, fp `427b33f6`): D 270038 `09029129` / 274127 `f64d36c0`; G 270030
  `c3399781` / 274138 `189ecec7`; H 270028 `0a766bcd` (the mainnet base) / 274125 `e141e8f3`. Also
  B 274144 and C 274195 (unchanged from fold I). All match TRACE's R3 pins.
- FX4: E and F are the same as fold I's on both coins (no F before E's index).

Every vector §5c prints (`tools/cmp.py`, which pulls each (letter, index, fp) from the spec text):
(1) the BIP-85 test xprv, 30 of 30, and its fp `627ef3a6`; (2) `abandon ×23 art`, 30 of 30, fp
`5436d724`; the mask-reading vectors {B, D} 4 of 4, {B … H} 14 of 14, {B … P} 30 of 30, with their
words and fps; coins 4 of 4, dice 4 of 4, pills 4 of 4, pills {B … H} 14 of 14 (words "avocado
abandon abandon absurd … beef arm", fp `128017c0`); `TREZOR` 4 of 4, fp `a80f1dc9`. Prose claims
also confirmed: the zero-tail {B, D} root's D is 270094 under fold I and 270045 under walk 2b;
dice's D equals fold I's on both coins; the passphrase line "B 270035, D 270052 bare and B 270036,
D 270028 with TREZOR"; the inclusive edges xprv M 270028, art B 270028 and {B … H} F 274124;
T3g's xprv K 270076 is the last (windows 49/48 behave as TRACE says); the next D of the zero-tail
root after 270045 is 270058; (15/16)^4096 = 2^−381.4. Mismatches: 0. Afterwards I ran
`python3 -I design/w14-tools/stage1vectors.py`: rc 0, "run 2 (toolkit) agrees with run 1 on every
value".

## Check 5: deferred minors in touched text (re-graded)

What the folds touched: fold r1 (e80125c5) spec BI (6) and (9), and TRACE `w14s1_root_letters_refusal_order`
and `w14s1_grown_twice_refused`; fold r2 (8b42ef27) TRACE's Files paragraph,
`w14s1_create_horizon_range`, `w14s1_gone_seat_why_root_letters` and
`w14s1_at47_line10_root_letters`; fold r3 (1f43af25) BI (5) and the PROCEDURES superseded line
(its seven quotes exist at L7 and in the frozen body); the runs change (1136e9be) `CLAUDE.md`, the
allowlist, the rows file and `w14s1-runs-owed`. Re-graded: r1 M4 (the four text-only rows). Two of
them now run their command (fold r2), and the other two have planned runs (`w14s1-runs-owed`
items 17 and 32). It stays Minor or less. None of r1 M1-M3, M5-M8, N1-N5, r2 M1, N1-N4, or r3 M1,
M2, N1-N3 cites text a fold changed (r3 N2 cites BI (9) as it stood after fold r1, unchanged
since). Older entries: `mr-fx-r1-n3-root-procedures-export-prose` (RPI L802) is in "A forgotten
passphrase", outside BI (5)'s four sections, and `mr-fold-j2-spec-r3-deferred-minors` N2 (the
line numbers in the J2 superseded line) was already decided and is unaffected by the new line.
None is now C or I.

## Check 6: external protocol facts (BIP master text, `bips/`)

BIP-85 L56 (`HMAC-SHA512(key="bip-entropy-from-k", msg=k)`), L115 (256 bits for 24 words), L117
(`m/83696968'/39'/{language}'/{words}'/{index}'`), English `0'` (L127-128). BIP-32 L81 (an invalid
child "lower than 1 in 2^127", proceed with the next i) and L152 (master invalid if IL is 0 or
≥ n). BIP-39 L44-49 (11-bit groups, so word 1 is the top 11 bits and the letter is `hmac[0] >> 4`).
All match the spec's citations, and my implementation reproduces the BIP-85 test vectors. Hardened
indexes up to 278,219 are below 2^31. RF L97, L99, L138, L161, L177, L184, L216, L223, L232 and L233
match the spec's quotes.

## Out of slice (ungraded, one line each)

- `mr lost-or-stolen` has no G31-like echo: a root value left out when `root` is named under-marks root-made seats (design: G31's root clause is `create`'s only).
- The J11 restore line on a two-root set (R3: `--letters B,C,E,F,H`) exits 2 with every plate as printed; this is pre-existing (fold J), and "Restoring" step 2's "or the line names letters of two roots" covers it.
- "Rehearsing the root": "any card copy of the set serves" is not true of an addendum copy alone (its unused parent seats are unchecked); pre-existing.
- Printed successor commands (part 1b, AT21 option (1), AT47) carry no `--grown none`: harmless in stage 1; stage 5's G30 must add it.
