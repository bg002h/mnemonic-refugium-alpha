r3 s1: 0C/0I/3M/1N

# W-14 stage 2 spec, review r3 (last round), slice S1 (roles and the seatless creator)

Reviewer: independent, Opus xhigh, read-only on `/scratch/code/shibboleth/mr-spec-w14-stage2`
(branch `spec/w14-stage2`, head `39a4e746`, base `dd7cf5c7`). Brief: coordinator
`briefs/w14-stage2-spec-r3.md`, plus the coordinator's amendment on CARGO_TARGET_DIR (I built no
mutated tree). Slice: §11.2 items 1-4 and 10 (errata E61 items 1-4 and 10), their TRACE rows, and
WORDING_REVIEW W14S2-W1 to W22, W38-W42, W49-W51 and W58-W60.

How I measured: I used the prebuilt `mr 0.1.0-dev (b5c7295c-dirty)` at
`/scratch/cache/w14-stage2-spec-target/debug/mr`. Its code is `dd7cf5c7`'s, since
`git diff dd7cf5c7..HEAD -- crates/` is empty. Key records came from a stdlib BIP-32 script, checked
against TRACE's K0 byte for byte. Signet seed words came from `mnemonic convert`, and U1's md1 from
`md encode`. Scratch was `/scratch/cache/w14s2-r3-s1/`, now removed.

I rebuilt these fixtures with today's binary, using roles a stage-1 build takes. Roles are not on
the card.
- X: 228fcfb56eafb25c.
- QGF: 93948954d41b850e, digest 41b5a225627f2f92.
- QSG: 5842e27a293e9313, digest 941f11a60e10e61c.
- QSGA: 73254c2c98416e7d.
- RN: 6f8e5cf1e2829654.
- RG3: 00438f921842a3ef, digest 2ea874f30b3ed1e1.
- RG1: b170778f28e8adb6, digest 97c2be572be2c967.
- U1's `upgrade`: 37bdfecde64b6342, digest 2d942ee22a40d726.

Each one that TRACE gives matches.

**No C anywhere** in what I read, in this slice or outside it. **No I** in this slice. So by the
last-round rule, S1 needs no fold.

## r2 and r1 Importants of this slice: each closed as folded

- **r2 I-1** (a gift kit's cheap hot wallet note suggested `<name>=gift:…,hot`): closed.
  - F1 is at L28646. It also covers an executor without letters.
  - F2 is in the gift bullet, F4 in Build impact (1) and U1 in FOLLOWUPS.
  - T13 (`w14s2_gift_hot_child_note`) can fail: a build that keeps the clause prints `bob=gift:H,hot`,
    which the row forbids.
  - One remainder is M-2: the executor half has no row.
- **r2 I-2** (T5's stream): closed. The row now reads stdout.
- **r2 I-3** (T6's placeholders): closed. The row has both placeholders and leaves PLATE_2 out at
  run.
- **r2 I-4** (the control legs of `w14s2_role_gift_spends_today`): closed. Both controls follow the
  refusal order (every-seat before spends-today).
  - The gift leg's `(@0)` follows E39's dropping rule: dropping @0 leaves {@1}, whose path is not
    open, so @0 stays.
- **r1 I-1 to I-3**: closed, as r2 found. The rows T5 and T6 that pin them are now right (above).

## 1. Create-input table

I checked each flag against `mr <verb> --help` of the built tree.
- `mr child` takes `--check`, `--network` (main, mainnet, signet, testnet, regtest), `--letters`,
  `--card` and the positional card.
- `mr verify` takes `--set-id`, `--seeds`, `--keys`, `--seat-check`, `--seat-lines`, `--card` and
  `--digest`.
- `mr export` takes `--seeds`, `--keys`, `--seat-check`, `--height` and `--time`.
- Only `create` and `upgrade` take `--role` and `--heir-card`.

| # | Printed command or value (where) | Stage 2 adds | Verdict |
|---|---|---|---|
| 1 | W-REGROW `mr child --network <net> --letters <L> MR1_CARD`, and the bracketed second-root command | — | Runs. RG1 analog: exit 0, "seat @0 letter B: child of this root at index 274153: matches". RG3 analog, an addendum with no `--card`: exit 0, "seat @1 letter D: … index 274131: matches", as the row expects. A wrong passphrase gives exit 1, "letter D (seat @1): not a child of this root as read: no words printed", and prints no words. `--network main` is accepted. |
| 2 | W-LOUD's "override: --accept-creator-cannot-spend" | the flag on `create` and `upgrade` | Per spec. A repeated bare flag is clap's exit 2, the same pattern as `--heir-holds-hot-path` (measured). |
| 3 | The remedies: no creator (`--role NAME=creator:LETTERS` or `--role NAME=creator`); the trailing colons (`<name>=creator…`, `<name>=executor`, `<name>=gift:LETTERS`); the creator with another token; the duplicate | the bare creator; the tokens | Each value parses under the stage-2 grammar. Each leads to a run that is taken, or to the next rule's own refusal. |
| 4 | The bare creator's first line, `mr verify MR1_CARD --network <net> --set-id <id> --keys …` | — | Runs. r2 measured it at QGF; I measured the `--keys`-only form at RG1: exit 0, "passed, but … only filled". |
| 5 | The bare creator's seat-check step, `mr verify MR1_CARD --network <net> --keys …` | — | Runs. It prints "record 1 → seat @0, sc:…" for each plate, which is what the step compares. |
| 6 | The no-mk1-plate heir plate check, `mr verify MR1_CARD --network testnet --set-id <id> --seeds "<B>"` | — | Runs. At the RG1 analog: exit 0, "verify: passed". |
| 7 | The no-mk1-plate `mr export …` (no `--keys`), AT53's helper form, the closing checklist's new-role lines, the move's step (2) | — | Runs. Rows run each; the flags exist. |
| 8 | The cheap hot wallet suggestion for an executor with letters, `<name>=executor:…,hot` | — | Taken: a co-signer-kind role may list `hot`. |
| 9 | The re-mint item with `--role alice=creator`, `--role dana=gift:A` and `--accept-creator-cannot-spend` | tokens, flag | Every value parses. No row re-runs a re-mint; this was deferred in r2 as M-6 and stays M. |
| 10 | U1's base `upgrade` command | — | Its inputs are enough. Today, with `alice=creator:H` alone, it exits 0. |

## 2. Case table

**Tokens (item 1).** Every cell below is decided by the gift bullet, its listed exceptions, or
reading by kind:
- `executor` without letters, `executor:`, `executor:<L>` and `executor:hot` (co-signer kind);
- `gift` and `gift:` (letters mandatory), `gift:…,hot` (refused when read), and the hot parent;
- G12 at `create`, and its `upgrade` epoch-0 form;
- no every-seat refusal for a gift;
- T6 in both new forms, AT52, the closing checklist, the move's step (2), and the `--heir-card` target.

Two texts are decided but have no row: G12's `upgrade` epoch-0 form and the gift's other-rows note
(M-1).

**Several roles (item 2).** These cells are decided:
- one value per (name, role token);
- the duplicate;
- a creator with another token (the first other token in `--role` order);
- the refusal order, which moves the name check after the creator count, unlike today's code, and is
  stated as such;
- one kit per pair, and "<name> (<role>)";
- tables per name;
- one card mode per name.

The co-signer spelling in "<name> (<role>)" is N-1.

**`--heir-card` (item 3).** These cells are decided: the form, the mode, "no heir or gift role"
with and without such roles, the executor target (a helper or a letterless executor; an executor
with letters, a creator or a co-signer is refused), two values for one name, and the no-mk1-plate
forms. "(the run declares no heir or gift role)" has no row (M-1).

**A refuge the creator holds no seat of (item 4).** These cells are decided:
- seated, with and without the flag (the unneeded warning);
- seatless with no root, with and without the flag;
- one root, two roots;
- an addendum given `--root-letters`, and one without it (W-LOUD);
- a hot seat that is not the creator's;
- two or more W-LOUD refuges;
- `upgrade` (always W-LOUD);
- the order after the role refusals and the root's checks;
- the kit contents, AT4, AT53, the first line off `--root`, the seat-check step in every run, and T20
  (unchanged; at the RG1 analog SEEDS_YOU_HOLD is the words `mr child` printed).

Still deferred, and not re-graded because no fold touched them: r1 M-1, M-2, M-3 and M-10. One new
cell is open: the stderr order of the unneeded-flag warning beside W-REGROW lines (M-3).

**`upgrade` (item 10).** Decided: the tokens, several roles, `--heir-card` for a gift, the flag,
W-LOUD only, the md1-copy lines, the no-plate label, and G12's epoch-0 form (no row, M-1).

## 3. Advice lens

- W-REGROW, W-LOUD and the override were followed literally in each set shape.
  - The two commands not measured before at their own card (RG1's and the addendum RG3's) run and
    refuse as the text says.
  - "Refuses, printing no words" holds for a wrong passphrase. For a wrong plate it holds by r2's
    measurements.
- Kits made before this stage:
  - A pre-stage-2 card can already hold a creator-free shape (multi-shape `--shapes`), so its printed
    successor command or re-mint inputs lack the new flag. At a stage-2 build that run is refused by
    W-LOUD, which names its override. J2 item 9's "…" explicitly covers the flags the successor's
    refusal names, and the re-mint note already warns that a later release may refuse. So it fails
    closed and points to the fix.
  - A pre-stage-2 re-mint note names `--delta-blocks 65536`, so the re-mint makes the same card
    (r2's measurement).
- The bare creator's own cheap hot wallet note suggests `alice=creator:hot`, which is taken. Its
  "the creator restores it from seed <P>" is r2 M-4: it stays M, and the architect re-graded it for
  r3.
- I found no new advice text that gives a wrong card, a wrong seat binding or an unrunnable command.

## 4. Run what you print

- The printed-command rows of this slice that only pin text are `w14s2_wregrow_one_root`,
  `w14s2_wregrow_two_roots` and `w14s2_closing_checklist_new_roles`. Each has a `_runs` sibling, and
  `w14s2-runs-owed` lists all of them. The other S1 printed rows run their commands.
- Rows I checked that can fail and whose fixtures and commands hold:
  - T5 and T6 as folded;
  - T13;
  - `w14s2_wregrow_addendum` (re-run above at the real addendum shape);
  - `w14s2_role_no_role_refusal` and `_unknown_text`: both refusals come before the `--heir-card`
    check (create.rs L1810 and L1821, before L1838);
  - `w14s2_role_creator_other_token` and `w14s2_role_multi_duplicate` follow the stated order.
- No row runs these commands, all today's forms, deferred in r2 as M-6: the gift executor note, T10's
  `upgrade` export, and a re-mint with the flag.

## 5. Deferred minors in touched text, re-graded

Fold r2 touched three texts in this slice: F1 (the cheap hot wallet paragraph), F2 (the gift
bullet's exceptions parenthesis) and F4 (Build impact (1)).
- r2 S1 M-4 sits in F1's paragraph. It stays M: no command, two conditions, and its sentence is
  unchanged.
- r1 S1 M-5 (G12's tail "give the heir no path that spends today") is in the gift bullet, but F2 did
  not change that sentence. It stays M.
- r1 M-6 and M-8 (the AT21 and AT52 exceptions): their text is unchanged. They stay M.
- create-advice M9 (run every printed command): what remains is the M-6 set above. It stays M.

## 6. External protocol facts

S1 cites no new BIP or Core text. `mr child` (BIP-85, walk 2b) is unchanged. The BIP-32 records I
derived match TRACE's K0 and the fixture fingerprints (5436d724, 0d9250da, b38db19b).

## The author's known gaps (S1 part), graded

Each one is fully determined; no choice is left. Measured with today's binary:
- RG1's set id: b170778f28e8adb6.
- FX5's testnet B index: 274153.
- RG3's set id: 00438f921842a3ef.
- QSGA's set id: 73254c2c98416e7d, as given.
- U1's set id: 37bdfecde64b6342.

The builder only computes these.

## Minor (to FOLLOWUPS, `deferred-minor`)

- **M-1** [author]. No RED row pins three decided stage-2 texts of items 1 and 3. A build that prints
  the heir's words at any of them passes every row:
  - G12's `upgrade` epoch-0 form, "gift <name>: the gift's kit spends the funds at (0, 0) today:
    sweep them, §6" (W14S2-W8, §5c L16075);
  - the gift kit's other-rows note, "as of tip <height>, this kit spends deposits at slots <s…>
    today" (the gift bullet: "the other rows' note is the heir's");
  - `--heir-card`'s "(the run declares no heir or gift role)" (L16725).

  None prints a command, and none gives a wrong card or seat binding. Fix (rows):
  - U1's `upgrade` with `--role alice=creator:H --role dana=gift:H`, on an md1 whose heir lock is
    reached at the tip: stderr holds "warning: gift dana: the gift's kit spends the funds at (0, 0)
    today: sweep them, §6" and no "heir dana".
  - X with `--role alice=creator:A,B,…` and no heir or gift role, plus `--heir-card bob=open`:
    "mr: `--heir-card` value 1: names no heir or gift role (the run declares no heir or gift role)".
- **M-2** [fold-r2]. F1's second half, "and so does the note of an executor without letters", has no
  row: T13 covers the gift only. If a build misses it, a letterless executor's kit suggests
  `dave=executor:hot`. `create` takes that value (co-signer kind), so it fails nothing, but the spec
  drops it. Fix: T13 gains a leg. QOH plus `--hot-child A:24 --first-hot-child A --role
  dave=executor`: dave's note equals the helper form the architect measured (QOH plus `--role
  dave=helper`), and no line holds "`dave=executor:hot`".
- **M-3** [author]. Item 4 does not say where the unneeded-flag warning goes on stderr relative to
  W-REGROW's lines. Both print on, for example, RG1 plus the flag. `w14s2_wloud_flag_unneeded`
  checks "holds once" only. The run is taken and nothing is wrong. Conditions: the flag given though
  unneeded, plus a W-REGROW refuge. Fix: "…the run warns … after every refuge's W-REGROW line".

## Nit

- **N-1** [author]. §5c *One person, several roles*: "<name> (<role>)" for a name that is a
  co-signer and something else. It does not say whether <role> is written as the kit header writes it
  ("co-signer", `Role::text`) or as the token ("cosigner"). The header's form is the natural reading.

## Fold accounting

- From fold r2 `67638bbb` (Opus xhigh, transcribing architect w14s2-r2): 0 C, 0 I, 1 M (M-2), 0 N.
- From fold r1, fold-md and pre-existing text: nothing.
- The rest is [author]: M-1, M-3 and N-1.

## Outside the slice (ungraded, for routing)

- **For S3, *Tests that change*.** The t2 marker probe appends "~S2" after each text, so a `has`
  substring of the old text still matches it. The real stage-2 texts break these tests, and none of
  them is in the list:
  - `jf5_items::jf5_n_heir_card_refusals_list_the_role_names`;
  - `pr31_heir_cards::pr31_create_heir_card_refusals_in_order`;
  - `pr31_heir_cards::m13b_upgrade_flag_heir_card`;
  - `m13a_create_kits::m13a_create_role_mandatory` (its "alice=creator:A,B" plus "alice=heir:C" leg
    now gets the creator-other-token text);
  - `m13b_upgrade_kits::m13b_upgrade_flag_role`;
  - `m13a_fold_r5::m13a_fold_r5_flag_value_positional_form`.
- **[pre-existing] §5c *Extra plates*.** On a one-seed card whose creator lists that seed, the
  extra-plate check prints `--seeds ""` (from EVERY_SEED_BUT_L). `mr verify` refuses it: exit 1,
  "mr: seed 1 is empty: a stray comma? …" (measured on QSG with `alice=creator:A`). The same happens
  at RG1 with `alice=creator:B`, which is a leg of this slice's T5 row, though that row does not run
  the check. This is a printed command that fails as printed, on master too (e.g. `wsh(pk(@0))` with
  `creator:A`). It belongs in FOLLOWUPS.

## Design concern (ungraded)

On `gift-solo`, W-REGROW says the creator "can" spend the refuge by regrowing the recipient's seed.
That path opens only at the gift date, so she cannot take the gift back before it opens. The table
right above says so; this is the ruled behaviour (RF L239 (1)).
