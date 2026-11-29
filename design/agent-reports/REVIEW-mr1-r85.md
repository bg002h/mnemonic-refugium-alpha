# REVIEW-mr1-r85: re-check of the journeys round 3 fold (r84 findings)

**Counts: 0 Critical / 0 Important / 4 Minor / 6 Nit**

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md` and
`design/DRAFT_refugium_rotation.md`, folding `REVIEW-mr1-r84.md`
(0 / 3 / 5 / 5). Reviewer: independent adversarial, 2026-10-04. Line
numbers are those of the working tree.

## r84 findings: disposition

- **I-1 (§6 still ran `upgrade`'s epoch 0 on every row): fixed.** All five
  places now exclude epoch 0. They are L7907 (marked-row open test), L7987-7992
  (open test for every row), L8028 (reorder), L8039 (the "never empty" list,
  where `upgrade`'s epoch 0 is dropped) and L8132-8133 (far lock). The status
  entry's (c) cites §5, §6 and §3, and says that r11 N3's epoch-0 run is
  retired. The lock-up window test runs "at any epoch of the same range as the
  reorder test" (L8110-8111), so it follows without its own edit. Residual
  stale text: N-3.
- **I-2 (keyed-card stub): resolved by the change of direction.** The printed
  stub stays the operator's `WalletPolicyId` (§2 L3406-3408, "Stub form is
  pinned" L3487-3490, L9777-9779). Accepting the template id on a keyed card is
  labelled *default*, and §9 Q40 now records it as an open owner question. The
  attribution conflict r84 found is settled at L3411: a keyless card's form is
  the default, the keyed `WalletPolicyId` and the (0, 0) binding are the
  operator's, and the extra accepted form is the default. This agrees with
  L9777. The status entry no longer says "as Q19 pins it".
- **I-3 (`mr current` command): fixed.** The command is filled in with the
  card, `--network` off mainnet, `--height`/`--time` and `--slot`, and only L
  is left open (L10359-10364). This matches `current`'s synopsis at
  L10367-10368, where `--height`, `--time` and `--lead` are required and
  `--slot` is optional. Residual: N-4.
- **M-1: fixed** (L4928: "§5a's validity refusal still covers every member,
  epoch 0 included"; status (c) says the same).
- **M-2: fixed.** "hold no funds" is replaced by "a member no upgraded coin
  sits at" and "`upgrade`'s coins sit at (0, 0); a row of slot 1 and up
  receives only by a hand-out", which is accurate. But see M-2 below for the
  new scope wording.
- **M-3: fixed in substance** (`<p>`, `<a>`, seed entry and child entry
  texts). New problems in the same text: M-1, N-1, N-2.
- **M-4: mostly fixed.** (i) §2 now says the template id also matches. (iii)
  The umbrella sentence at L3404-3406 ("Wherever this spec tests a plate
  against 'the card's stub' or 'the (0, 0) stub' … either form matches on a
  keyed card") covers `verify` and the set-aside. (ii) is not fully fixed:
  N-5.
- **M-5: fixed** with an inline note in the draft (L119-122). Style: N-6.
- **N-1: fixed** (counts filled in; "r85 and r86 below" is the expected
  placeholder).
- **N-2: fixed** (the mk/md skew moved to the status entry).
- **N-3: fixed in wording**, but the new parenthetical misleads: M-3.
- **N-4: addressed** ("a command line never holds `<…>`"), but the rule is
  broken elsewhere: N-4.
- **N-5: fixed** (L3401-3404, and Q40's "The cost").

## Verified, no finding

- **md-codec `identity.rs`.** `compute_wallet_descriptor_template_id` (L76-118)
  hashes only use-site-path-decl, tree bits and the `UseSitePathOverrides`
  entry, and its doc comment excludes "the header, origin-path-decl,
  `Fingerprints` TLV". `compute_wallet_policy_id` (L191-) hashes per-`@N`
  origins, and fingerprint and xpub presence and values (L236-273). So §2's
  "computed from the template alone (not the origin paths, Fingerprints TLV or
  Pubkeys TLV)" is correct. "upgrade adds fingerprints … changes its
  `WalletPolicyId`; its template id … does not change" is also correct (test
  `wdt_id_invariant_to_fingerprint_addition`, L404-410).
- **BIP-85** (bitcoin/bips master, fetched). The path is
  `m/83696968'/39'/{language}'/{words}'/{index}'`, English is `0'`, and the
  example `m/83696968'/39'/0'/12'/0'` is given. The new text
  `m/83696968'/39'/0'/<len>'/<i>'` matches, since `<len>` is the word count
  (12/24) in the `A/24/i` text form.
- **(d) Coldcard line.** L10127-10130 quotes the checklist line at
  L9636-9642 by reference, prints it on stderr (stdout forms unaffected) and
  cites §9 Q4. Status (d) and Build impact (4) match.
- **Q40** states the operator rule, Q19's keyless scope, the default
  adopted, its cost and the alternatives, in the "(Open, …)" form of earlier
  open items.
- **Child-entry purposes.** §3 L3712-3717 and L4047-4048 say that a child
  entry covers its account "at all four purposes", the written purpose
  printed first. The new restore text's "each purpose `export` derives it at"
  is consistent with this (but see M-1 and N-1).

## Minor

**M-1. The restore line's `<p>` cannot be "the one whose descriptors found funds": `export` never sees a scan's result.**
L10589-10592: "in which <p> and <a> are the purpose and account of the
descriptors printed (for a child entry, each purpose `export` derives it
at, §5c, or the one whose descriptors found funds)". `export` is the offline
print step, and L10571 says so: "`export` never sees a scan's result, so it
prints … the hit text below and that command". The old text left the choice to
the reader, inside the message: "(… for a child entry the purpose whose
descriptors found funds)". The new text makes it a fill rule that the tool
cannot carry out. It also does not say how many lines a child entry gets:
"each purpose … or the one" reads either as four lines or as one.
*Fix:* "(for a child entry, one line per purpose `export` derives it at (§3),
the written purpose first; the user restores at the purpose whose
descriptors found funds)". Alternatively, keep a single line whose text reads
"in any BIP <p> wallet (or BIP 44, 49 or 84, whichever found funds)".

**M-2. §5's new slot-0 wording silently drops every other per-row epoch-0 check, not only the three the status entry names.**
The old sentence was "every check that §5a and §6 run at the first receivable
epoch also runs at epoch 0". The new one is (L4919-4921) "every check that §5a
and §6 run **on slot 0** at the first receivable epoch also runs **on slot 0**
at epoch 0". The next sentence then names only "§6's open, reorder and
far-lock tests" for rows of slot 1 and up. §6 runs other per-row or any-row
checks at the first receivable epoch, which the old text also ran at epoch 0:
- the per-slot hot-path warning and the no-cold-owner-key test "per row where
  the hot path is not `off`" (L7579-7590);
- the BIP-85-root warning, "in any row at the first receivable epoch"
  (L7507, L8466);
- survivability, "holds when v(S) is finite in some row at the first
  receivable epoch" (L8471-8473);
- the per-row opening-date print (L8170-8171).

Under the new wording, these checks are either dropped at epoch 0 for rows of
slot 1 and up, or, for the "any/some row" checks, narrowed to slot 0. That
narrowing makes survivability stricter at epoch 0. Status (c), by contrast,
says only that the open, reorder and far-lock tests change. Whatever the
intent, a port cannot tell what happens.
*Fix:* restore the old sentence and carve out the exception: "every check
that §5a and §6 run at the first receivable epoch also runs at epoch 0, except
that §6's open, reorder and far-lock tests (and the lock-up window test, over
the reorder test's range) run on rows of slot 1 and up only from the first
receivable epoch on, …". If the other per-row checks are meant to change too,
name them in §5 and in status (c).

**M-3. §2's new parenthetical implies that plates survive a fingerprint-adding upgrade of a keyed md1. They do not.**
L3391-3394: "so upgrading never invalidates a plate (unless the upgrade adds
fingerprints to a keyed md1, which changes its `WalletPolicyId`; its template
id, which also matches, below, does not change)". Plates minted from a keyed
md1 carry that md1's old `WalletPolicyId`, not its template id (mk's
`--from-md1` takes the policy-id form for a wallet policy, as §2's first
sentence says). After the upgrade they match neither accepted form. Only
§7 `upgrade`'s re-mint print (L9744-9746) saves them, and that print gives the
fingerprint as its reason, not the stub. The clause about the unchanged
template id suggests a rescue that does not apply to these plates.
*Fix:* "(unless the upgrade adds fingerprints to a keyed md1: its
`WalletPolicyId` changes, so plates minted from it match neither form and are
re-minted, §7 `upgrade`; plates carrying the template id still match)". Also
consider adding "and their stub" to the re-mint print's reason at L9744 for a
keyed md1.

**M-4. Build impact (2) says "`verify` print[s] both forms"; no spec text says so.**
Status L3038-3040: "`--accept-stub-mismatch` and `verify` print both forms".
§2 gives this only for `--accept-stub-mismatch` (L3416-3417, "(both forms on a
keyed card)"). `verify` (L9988-10006) prints the set id, the digest and the
"(0, 0) policy id", and on a failure says "a stub differs from the (0, 0)
stub", with no form list. A build that follows the spec text would not print
the template id in `verify`. *Fix:* in `verify`, add "(on a keyed card it
prints both accepted forms, the policy id and the template id, §2)", or drop
`verify` from Build impact (2).

## Nit

**N-1.** L10591, "each purpose `export` derives it at, §5c": the
four-purpose rule is §3's (L3712-3717, L4047-4048). §5c only cites §3 for it
(L6749). Cite §3.

**N-2.** L10595-10597, "from its BIP-85 child's words (child <len>/<i> of seed
<letter>, which have no passphrase of their own)": "which have" now attaches
to the singular "child … of seed <letter>". Use "from the words of its BIP-85
child, child <len>/<i> of seed <letter> (the words have no passphrase of their
own), or …".

**N-3.** Stale epoch-0 references to the retired r11 N3 run:
- L3680-3681 (§3 consent-bit warning): "a superset of every range `create`
  or `upgrade` tests at any tip and lead, including `upgrade`'s epoch 0 at a
  tip past its deadlines". This is still true, since a superset stays a
  superset, but it now names a range that `upgrade` no longer tests on a
  marked row. Drop the "including …" clause.
- L62 (status, r11 entry): "`upgrade`'s whole-range test covers epoch 0
  (r11 N3, §6)". Earlier entries annotate retired readings in place, as at
  L1045 "(*superseded by r36 I-1*: …)" and L1114. Add "(*superseded for rows
  of slot 1 and up by the journeys r3 fold*)".

**N-4.** The new rule "a command line never holds `<…>`, which a shell reads
as a redirection" (L10363-10364) is stated only in `address`. Two other
printed commands break it:
- `create`/`upgrade` print "choose your receiving epoch with `mr current
  --lead <your lead>`" (L8201);
- `upgrade`'s sweep, the precedent cited at L10362 ("as `upgrade`'s sweep
  commands are"), prints `--keys <mk1…>` (L8244), unless that means the
  actual strings.

Either make the rule global (§7's printing conventions) and fix L8201 to
`--lead L`, or scope it to this command. In the same message, the printed
"take that row's epoch from `mr current …`" followed by "lists every row … The
command is printed once per qualifying row" leaves unsaid whether the row list
and the command list are one list. Say "and prints, under it, one `mr current`
command per qualifying row". "that row as S" would read better as "`--slot`
set to that row", since S is also the card's row count.

**N-5.** M-4(ii) residual. §2 L3406-3407 says that "`create`, `upgrade` and
`decode` print the (0, 0) stub for minting", but "Stub form is pinned"
L3487-3488 says "`create` and `upgrade` print the template-id stub for minting
on a keyless card". Add `decode` there, or say "(§2 above)" in place of the
list.

**N-6.** Q40 L11951-11952, "Alternatives: print the template id as well (one
form for every Refugium plate)". "as well" means both forms, but "one form for
every plate" means printing the template id instead. Pick one, and if two
alternatives are meant, list both. Q40 also lacks the closing build pointer of
its neighbours (Q39: "A build change (status, … Build impact (4))"). Add "A
build change (status, the journeys r3 fold's Build impact (2))". In the
rotation draft, the note is spliced into the paragraph presented as standing
"whole" (L103: "*[split note]* The accepted-stub paragraph, whole"). Put it in
its own `*[split note]*` after the paragraph so that the moved text stays
as it stood, and name the keyed-card cases at L496-531 that it flags.
