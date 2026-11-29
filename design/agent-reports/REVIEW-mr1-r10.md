# REVIEW mr1 r10 — fold of r9 (commit 124207f)

Status: complete. **0 Critical, 3 Important, 6 Minor, 2 Nit.**

Scope: `git show 124207f` on `design/SPEC_refugium_mr1.md`, read in
context (§1a, §2, §3 header/identity, §5 no-epoch axis, §5c seeds-only,
§5d rotation and successors, §6 own-wallet rows / open / deadline /
horizon guardrails, §7 `create`, `verify`, `decode`, `current`,
`export` and the default scan, §7a, §9 Q1/Q21/Q25, §10).

## Part 1 — r9 findings

| r9 | Verdict | Note |
|----|---------|------|
| I1 successor loses mk1 plates to set-aside | **Fixed, with new problems** | Accepted stub added to §2, §3, §5d, §7 `verify`. But it is written only from plates given to `create --supersedes`, and it enters the set id: see r10 I2, I3. |
| I2 epoch-less chains `c = 2s` | **Fixed** | `c = b + 2s`; vector S = 4, b = 8: (0,0) `<8;9>`, (0,3) `<14;15>`, predecessor highest chain 0 + 2·3 + 1 = 7, b = 8. Checks. |
| I3 in-place rotation drops old card | **Fixed** | Old engraving is the predecessor, stays in every kit until swept; `create --supersedes` prints it. The optional "other assignments exist" hint was not adopted (acceptable). See M5 below on `export` with two same-id cards. |
| I4 seeds-only turns k-of-n into n-of-n | **Fixed** | mk1 per seat kept when a seed loss is survivable, stored with another seed's ms1; `--no-mk1` opt-in with the threshold-worded price; §1a corrected. But the kept plates are exactly the ones r10 I2 sets aside after a template change. |
| I5 own-wallet mark waives open refusal | **Fixed** | Open test at `create` for every row; marked open row refused without `--open-slot`; consent bit on card; hand-out skips only with the bit and prints keys on stderr; deadline exclusion rests on the bit. Transposed-unit and `set-wait:1008` vectors added. See M4. |
| I6 BIP-85 hot wallet not reached | **Fixed for `held`** | `held` covers the 32 conventional children and `export --seeds` derives them. Labelled entries do not (M1); 8-seed cap (M3). |
| M1 owner dead end | **Fixed** | Only the direct predecessor required. A stale `--supersedes` with the live card passed as sibling is still caught by "already superseded by a card it is given". |
| M2 reorder consent bundled | **Fixed (warn variant)** | Hand-out re-test against slot 0, warns with keys; mark still the consent, and `create` prints per-row verdicts. |
| M3 guardrail bits in set id | **Fixed, with a new problem** | Moved out; see r10 I1. |
| M4 per-UTXO relative deadline | **Fixed** | |
| M5 stale predecessor | **Fixed** (by practice, as inherent) | |
| M6 `verify --keys` verdict | **Fixed** | Warn on accepted stub, fail on neither. |
| N1 size range | **Fixed** | 64 + 1 + 6…37 = 71…102 bits; b + id alone 70…101; +32 for the stub. Own-wallet field ≤ 31 + 31 = 62. |
| N2 kind-2 without seat map | **Fixed** | §3 and §7 `create`. |

Verified, no finding:

- **Header parse.** The own-wallet field is S − 1 mark bits then
  popcount(marks) consent bits; S precedes it, so its width is known when
  read. Successor fields are varint b, 64-bit id, 1-bit stub flag, then 32
  bits iff set: self-delimiting. One-pass parse still works. The
  own-stub-equality refusal needs the template card's md template id, a
  post-parse check like the existing ones, not a width input. Set-id
  preimage: flags cleared and fields omitted is well defined for both new
  omissions.
- **Chains vs the fields now outside the set id.** The highest chain uses
  E, the set's last valid epoch (largest E_s, from the deadline range and
  index limit, §5), not the horizon; the own-wallet field touches no
  script, chain or seating. So two engravings with the same set id and
  different horizons or marks derive identical members and give an
  identical successor b. The only divergence is the heir's default scan
  range (I1) and owner-side guardrails (M4, M6).

## Part 2 — new findings

### Important

#### I1. A horizon raised in place leaves shorter-horizon engravings that the owner may already be funding past
§3 (why the horizon is outside the set id) says a horizon change is a
re-engraving in place, "the card replaced in every kit", and names only a
**shorter** new horizon as harmful (refused by §5d). But §5d says that when
"only the horizon or the own-wallet field changed ... the old engraving may
be removed once the new card passes `mr verify`". No rule sets **when**
every kit must hold the new card, and none says the old engraving must be
destroyed rather than kept. Raising the horizon makes the **old**
engravings the shorter ones. The §7 coverage argument ("the owner and heir
use the same horizon") now holds only per engraving, and `verify --set-id`
passes on either engraving, so nothing tells them apart.
**Scenario.** A card has no horizon field (10 years). The owner runs
`create --supersedes <card> --horizon 25`, which is a rotation in place with
the same set id. The owner engraves the new card, verifies it and swaps it
into the home kit, then hands out from it `current --lead 20y` (allowed,
since e_hi is now computed at 25 years). The lawyer's kit still holds the
old engraving. Nothing required replacing it before that deposit, and it
"may be removed" at leisure. The heir receives the lawyer's kit and runs
`export`. The default scan stops at the 10-year e_hi, finds nothing and
lists causes. The 20-year deposit is outside the scan. The heir finds it
only with `--exhaustive` or a guessed `--horizon`, and only after reading
a cause line saying that some other engraving might have had a longer
horizon.
**Fix.**
(a) In §5d, treat a horizon raise like the successor retirement steps.
The new card must be in **every** kit before the first hand-out at an
epoch above the old card's e_hi. The old engraving is then **destroyed**,
not kept, because it is the harmful one. `create --supersedes` prints this.
(b) Give the owner a way to tell engravings apart. Add a **card digest**
over all card bytes, including the horizon and own-wallet field. `create`
prints it beside the set id, and `verify --card-digest` checks it. Also
state in §3 that the set id no longer identifies an engraving.
(c) Restate the §7 coverage claim as holding "for the engraving the owner
handed out from".
(d) Optionally, when a hand-out verb emits an epoch above the e_hi that
the default 10-year horizon would give, it prints "every kit must hold the
card with horizon ≥ N years".

#### I2. The accepted stub is written only from plates given to `create --supersedes`, so a seeds- or record-driven template change sets aside every kept mk1 plate
§5d: "`create --supersedes` writes it from the plates it is given: when
they bear the predecessor's (0, 0) stub ...". §3 says the same: "exactly
when the kept plates' stub differs". Neither says what happens when no
plates are given. `create` also accepts `[fingerprint/path]xpub` records
(§2) and `--seeds` (§5c, §7). The r9 I4 fold makes one mk1 plate per seat
the default for a single-owner threshold card, and those plates carry the
predecessor's stub.
**Scenario.** A single-owner 2-of-3 (+ heir) keeps seeds A, B, C and one
mk1 plate per seat (the new default). The owner changes the template and
runs `create --supersedes <old> --single-owner --seeds A,B,C`, which is
natural for a seeds-first owner. No plates are given, so no accepted stub
is written, and the successor's own stub differs from the stub the kept
plates bear. Later seed A's location burns. The heir runs
`export --seeds B,C --keys <mk1 for A, B, C>`. Every plate matches neither
stub and is set aside before seating (§2). A has no seed and no plate, so
no member can be derived. The survivable-loss case that r9 I4 restored is
lost again, silently. `verify --keys` at minting would have failed, but
only if the owner re-verified the old plates against the successor, and
the §7 "unengraved sets" line asks for `--keys <the minted plates>`, which
are none.
**Fix.** Make the rule not depend on which inputs `create` was given.
When the template (P) changes and any key is kept, `create --supersedes`
writes the predecessor's (0, 0) stub as the accepted stub. When the
predecessor itself carries an accepted stub and no plates are given, it
refuses and asks for the kept plates (`--keys`), or for
`--accept-stub predecessor|inherited|none`, because it cannot tell which
group of plates survives. When mk1 plates per seat exist (§5c), it also
requires `verify --keys <kept plates>` in the retirement steps.

#### I3. The accepted stub is inside the set id, so the "rotation in place" test depends on the plates given and two implementations disagree on set id and chains
§3: "the successor fields, including an accepted stub, enter it [the set
id]". §5d classifies a supersede as a rotation in place exactly when the
new set id equals the predecessor's. The accepted stub is computed from
the given plates (I2).
**Scenario.** Card P2 is a template-change successor that carries accepted
stub X. The owner swaps seed A for A', keeping every other key at its path.
That should be a rotation in place: same P, same b, same members. The owner
gives `create --supersedes P2` the new plate for A' (minted with P2's own
stub Y) and seeds for the rest.
- Implementation 1 copies P2's header, successor fields included. It
  keeps X, gets the same set id and reports a rotation in place.
- Implementation 2 follows the letter of §5d. No given plate bears X, so
  it writes no stub. The set id differs, so it makes a successor on
  disjoint chains with a new b and new successor fields.

The same inputs give two different cards and two different address sets.
The owner's recorded set id, a later `--supersedes` and the heir's scan
then follow whichever card was engraved. The two readings are equally
defensible, and that is the divergence.
**Fix.** Take the accepted stub out of the set id, as M3's own argument
applies: it changes no script, branch, chain or seating, only which plates
are accepted. It still needs to be covered by the card digest of I1(b).
Also state that a rotation in place copies the predecessor's accepted
stub unless the owner passes `--drop-accepted-stub` after re-minting.
Failing that, at least define the in-place test as "same P, deltas,
anchors, b, predecessor id and table", ignoring the stub.

### Minor

- **M1. A labelled bundle-account entry does not cover the seed's BIP-85
  children, only `held` does.** An owner with a seat map who writes
  `--bundle-account A:84:0` for a hot wallet on child 0 of A gets an
  entry the heir scans on A itself, and misses the child. §10 says to use
  `held`, but the label form is the obvious spelling. **Fix:** define every
  kind-2 seed value (label or `held`) as covering that seed and its 32
  conventional children. This is cheap, and freezes one rule instead of
  two. Alternatively, `create --seeds` could warn when a labelled entry's
  account is empty on the parent but the child matches (it cannot know
  about funds, so the redefinition is better).
- **M2. The children `held` covers are passphrase-less 12/24-word
  children.** A hot-wallet app that puts a BIP-39 passphrase on the child
  mnemonic, or an 18-word child, is outside the convention and the scan.
  **Fix:** say in §1a and in the checklist line that a child carries no
  passphrase of its own, and have `create` print this beside `held`.
- **M3. The seeds search's 8-seed cap vs `held`.** §5c refuses more than 8
  seeds, while `held` wants "every seed the heir holds", which includes a
  hot-wallet seed, a Lightning seed and co-signers' seeds that the card's
  labels do not use. An heir with 9 or more seeds cannot give them all to
  one `export`. **Fix:** apply the cap to the injective search only, which
  can ignore seeds whose fingerprints no label or key check needs, and
  derive `held` accounts from every seed given. Or say to run `export` once
  per group of seeds.
- **M4. Consent is recorded per row, but the create-time test covers only
  the first receivable epoch.** `create` runs the open test "at the first
  receivable epoch ... for a deposit at the tip". The consent bit then
  skips the whole hand-out open test at **every** epoch. A marked row
  whose opened set grows at later epochs, for example a to-wait/set-wait
  path against a slot-0 deadline that moves further out each epoch, meets
  no refusal for the new path, only the stderr line. **Fix:** at hand-out
  with the bit set, re-run the open test and refuse, naming the path,
  when it finds an opened path that the create-time test at the card's
  first receivable epoch did not. That test can be recomputed from the
  card alone.
- **M5. `export` given two engravings with the same set id is
  underspecified.** After an in-place rotation, the kit holds two cards
  with the same set id and different key checks (r9 I3 fold). §5d
  "scans each", but its lineage check keys on set-id prefixes. The bundle
  checklist names both by the same 32-bit prefix, so an implementation that
  dedupes cards by set id scans only one key check. That silently skips
  the old key set's funds. **Fix:** state that cards with equal set ids are
  scanned separately, labelled by key check (or by card digest, I1(b)),
  and are never deduplicated. Add a test vector.
- **M6. Marks and consent bits can differ between engravings with the same
  set id.** Removing a consent bit after an error, by re-engraving in
  place, leaves older engravings that still skip the open test when
  handed out from. `verify --set-id` cannot tell them apart. **Fix:** the
  card digest of I1(b), and §5d's retirement text for an own-wallet change
  saying "destroy the old engraving" rather than "may be removed".

### Nit

- **N1.** §2's downgrade list names only "the superseded card's (0, 0)
  stub" for `create --supersedes`. After two template changes, the kept
  plates bear the predecessor's **accepted** stub, which §5d says `create`
  accepts. The "everywhere this section tests a stub" sentence arguably
  covers it. Name it explicitly.
- **N2.** Consent bits are "any values", yet "written only then". Say
  whether `verify` or `decode` warns on a consent bit set on a row the
  create-time open test does not find open. That encoding is harmless but
  unintended.
