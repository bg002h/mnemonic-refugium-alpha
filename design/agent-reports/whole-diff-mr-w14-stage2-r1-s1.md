r1-s1: 0C/2I/2M/3N

# Whole-diff review r1, slice S1 (design, advice lens, threat model): W-14 stage 2 mr build

Reviewer: slice S1, Opus xhigh. Scope: mr `build/w14-stage2` at `ba372114` (code head `b163ce71`), base `d2c23a56`; toolkit PR #120 at `4948653c`. Brief: coordinator `briefs/w14-stage2-whole-diff-r1.md`.
Every case below was run with the shared built binary `/scratch/cache/w14s2-wd/target/debug/mr` (`mr 0.1.0-dev (ba372114)`), regtest, Q's tip (973,352 at 1,793,000,000) unless said. Nothing tracked was edited; no worktree, no mutants (mutants are S2's check 5).

Fixtures (all signet/regtest test material):
- Q's seeds A (`abandon … about`) and H (`legal winner … yellow`), Q's K0/K1, and records re-derived at other paths by a 60-line pure-Python BIP-32 script (it reproduces K0 and K1 byte for byte).
- 16 throwaway 24-word mnemonics, one per letter A … P (entropy from `sha256("signet-test-<n>")` with the first 11 bits forced into the letter's block), with their records at `m/270028'/1'/i'`. Script, seeds and keys: `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/56deaa02-204c-42f1-9085-b4cfe8f84d9a/scratchpad/bip32rec.py` and `…/scratchpad/r/seeds24.txt`, `keys16.txt`.

## Answer to the one question

No Critical. The build implements §11.2 items 1 to 10, 12, 15 and the late-unlock ruling faithfully on every case I ran, with two Importants:

- **I-1 [build]**: past the signing-set cap, the refuges block and the alone-spend table say the opposite of the truth: a person who can spend a path alone is shown as needing every other holder. The CLARITY RULE's "needs <m> keys, yet <name> alone can spend it" line is not printed, and `<m>` is wrong. This is a builder CHOICE (GREEN 3) that changes what a holder sees. It should have been a STOP.
- **I-2 [toolkit]**: the chapter says G16 is repeated in the creator's kit notes. Neither the spec nor the build does that.

**Does the framing hide a C-class gap?** The question names five failure classes: a wrong card, seat binding, address, unlock date or height, or a command that fails as printed. Stage 2 adds a sixth, which it does not name: **a false statement of who can spend**. That covers the alone-spend cells, `<m>`, the "needs <m> keys" lines, G17, W-REGROW and W-LOUD. I-1 is in that class. I checked the class directly: QOH, the gift presets, two named refuges with G17 and FIXED, a template typed out of order, a 1-of-2 lockless path, and the 16-seat over-the-cap card. I found no Critical in it.

The class has one more spec-level edge, M-1: the tables describe slot 0 only and do not say so. It stays Minor because a hand-out to any row that opens earlier fails closed without consent.

## Findings

### I-1 [build] Past the signing-set cap (`Quorum::Over`), the alone-spend table, `<m>` and the "needs" lines claim every key must sign

**Where.** `crates/mr-codec/src/kits/refuges.rs`:
- `Signs::Over` (L29);
- `SpendPath::satisfied_by`, L53: `Signs::Over => self.keys.is_subset(held)`;
- `SpendPath::fewest`, L64: `Signs::Over => self.keys.len()`;
- `to_card`, L268.

The builder's GREEN 3 CHOICE (`1dbde73e`, build report §8): "a Quorum::Over path … is taken to need every key of the path to sign for the alone-spend test and its `<m>`".

**What the spec decides (§5c *The refuges in the kit notes*, *The alone-spend table*, L16268-L16348).**
- `<m>` is "the fewest of its seats that sign it by §6's counting reading".
- A cell is "alone, <when>" when "S(p)'s seats satisfy path j".
- The "needs <m> keys, yet <name> alone can spend it" line prints for each such person.
- The spec defers the "a quorum over …" reading explicitly to the table: "(the alone-spend table below gives who signs it with whom)".

The repo already has a precedent for this exact case. The role table's r1 fold (FOLLOWUPS item 13) ruled "never 'with'" past the cap, and the `--same-seed` check there "asks the tree (`Evaluator::min_signers_within`)". The refuges code does the reverse: it reads "with everyone".

**Failure (run).** A 16-seat card: an 8-of-15 council in a `thresh` with the holder of `@15` and a relative lock. Q's tip and flags, the 16 test seeds in `--seeds` and their records in `--keys`, then:

`mr create "wsh(thresh(2,multi(8,@0,@1,@2,@3,@4,@5,@6,@7,@8,@9,@10,@11,@12,@13,@14),a:pk(@15),sln:older(1000)))" --network regtest --height 973352 --time 1793000000 --preset none --no-other-cards-on-these-paths --seeds "<A>,…,<P>" --keys "@0=<rec A>" … "@15=<rec P>" --role alice=creator:A,B,C,D,E,F,G,H,P --role ivan=heir:I --role judy=cosigner:J --role ken=cosigner:K --role lee=cosigner:L --role mia=cosigner:M --role ned=cosigner:N --role olga=cosigner:O --hot-cold-seed`

The run exits 0. Its stdout and every kit's block print:

```text
      spending path 1: @0 (alice), … and @15 (alice), at least 16 of them as its script requires (the alone-spend table below gives who signs it with whom), any time
      spending path 2: @0 (alice), … and @15 (alice), at least 16 of them as its script requires (…), 6 days after each deposit
    alice | with ivan, judy, ken, lee, mia, ned and olga, any time | with ivan, judy, ken, lee, mia, ned and olga, 6 days after each deposit
```

There is no "needs … yet alice alone can spend it" line. In fact:
- Path 1 (multi plus `pk(@15)`) needs 9 keys, and alice holds 9 of them (A … H and P). **Alice spends it alone, any time.**
- Path 2 (`pk(@15)` plus older, or multi plus older) needs 1 key. Alice alone, or **whoever holds P**, spends it 6 days after each deposit.

The kit tells every holder (heirs, co-signers) that the creator cannot spend without all seven others. The CLARITY RULE line, which exists to say exactly this, is suppressed. The same template with P given to a co-signer instead shows that co-signer "with alice, …" on path 2, which they spend alone after 6 days.

This is not a fail-closed path: the card is made and the false lines are engraved into every kit's notes. A wrong statement stays I however rare (RULES likelihood test). It needs a template whose path has more than 4,096 minimal signing sets (a `multi` of 15 or more keys, or a `thresh` of single keys that big) inside a `thresh` with a non-key child. No TRACE row reaches `Over` (rows `w14s2_refuges_block_who_forms` and `w14s2_alone_spend_table` use small quorums).

**Exact fix (code-level, refuges.rs).** Answer the questions from the tree, as the `--same-seed` check already does:
- `Signs::Over` becomes `Signs::Tree { ev: &'c Evaluator, view: View<'c>, path: Path }`. `View` derives `Clone, Copy`; its fields are references and a `usize`. `SpendPath` and `Refuge` take the lifetime `'c` of `card`.
- `to_card` gains `p: &Path`. Its `Quorum::Over` arm returns `Signs::Tree { ev: v.ev, view: *v, path: p.clone() }`.
- `satisfied_by(held)`: `Signs::Tree { ev, view, path } => ev.min_signers_within(0, path, &view.local(held)).ok().flatten().is_some()`.
- `fewest()`: `Signs::Tree { ev, path, .. } => ev.min_signers_within(0, path, &path.keys).ok().flatten().unwrap_or(path.keys.len())`. Here `path.keys` is the shape's `@j`.
- `min_signers_within` returns `None` only past `MAX_PATHS` lock sets. In that case `<m>` and the cells have no reading the spec decides, so that sub-case is a STOP to the architect for its text. Do not fall back to "every key signs".
- Add a test that can fail: the fixture above (24-word seeds, so no `--accept-12-word`) expects:
  - alice's cells "alone, any time" and "alone, 6 days after each deposit";
  - path 1's "at least 9 of them" and path 2's "at least 1 of them";
  - the line "  spending path 1 of refuge 0 needs 9 keys, yet alice alone can spend it: alice holds seeds A, B, C, D, E, F, G, H and P";
  - ivan's path 1 cell "with alice, any time".

  Use a TRACE row in "W-14, stage 2", or a follow-up row with an owning phase if the coordinator routes it there.

### I-2 [toolkit] The chapter says G16 is repeated in the creator's kit notes; it is printed on stderr only

**Where.** `mnemonic-toolkit` `docs/manual/src/40-cli-reference/45-mr.md` L3684-L3685 (#120, `4948653c`): "`create` warns once per such refuge (G16, without its ``warning:`` prefix in the creator's kit notes), …".

**Spec.** §7 *The gift presets* (L28327-L28328): "`gift-solo` and `gift-solo-tr` print on stderr **G16**". L27843 lists G16 among "`create`'s refuge texts", not kit-notes texts. TRACE `w14s2_gift_presets` pins stderr only.

**Run.** `create --template-preset gift-solo-tr` with Q's tip and flags, H's record at `/0'`, `--seeds "<H>" --accept-12-word 1 --role alice=creator --role bob=gift:H --accept-creator-cannot-spend`:
- exit 0;
- stderr holds "warning: refuge 0 is a single-key gift with no executor path: if bob's seed is lost before the date, nobody can spend it";
- stdout holds no "single-key gift" text: count 0, alice's kit included.

A reader of the manual expects G16 in the creator's kit and will not find it there. The claim is false on every gift-solo run, so it cannot be a Minor (brief, check 6).

**Exact fix (toolkit).** Replace "`create` warns once per such refuge (G16, without its ``warning:``\nprefix in the creator's kit notes), \<recipient\>" with "`create` warns once per such refuge, on stderr only (G16), \<recipient\>".

### M-1 [spec] The refuges block and its tables describe slot 0 only, and their text does not say so

§5c (L16241-L16243, L16262, L16318-L16320) defines a refuge's spending paths as "slot 0's signer paths at E". The block's first line, however, says "the spending paths listed under a refuge are alternatives inside that one wallet", and the alone-spend header says "who can spend refuge <k> alone … (epoch <E>)".

Run: QOH with `--preset classic` (slots 15 and 16 are `keep open`, "locks at epoch 0: after(1)").
- bob's cell reads "alone, estimated to open between 2031-12-30 and 2032-07-16 (block 1,260,000)".
- A deposit at slot 15 or 16 is bob's at once.
- A `keep shift:-1` row opens bob's path about 11 months earlier than the table says.

It stays Minor because the tool fails closed: `member` and `address` refuse a hand-out to any such row without `--open-slot` or the row's consent bit. Both runs print "slot 1: open at epoch 0 … `member` and `address` refuse it without `--open-slot`". No printed command fails. The path needs two conditions:
1. a row whose openings differ from slot 0's (the default classic table has two);
2. the owner's consented hand-out to it.

**Fix text (a later spec PR; §11.2 is frozen):**
- L16318: "who can spend refuge <k><q> alone, counting every seed …" becomes "who can spend refuge <k><q> alone at slot 0, counting every seed …".
- L16241: the "this card holds <K> refuges" line gains "; the paths are each refuge's slot 0's: a row of its slot table may open them earlier or later, and a hand-out to a row that opens earlier needs `--open-slot`".

### M-2 [spec] G17's trigger (and W-REGROW's and W-LOUD's) reads "every seat in S(creator)", not "S(creator) satisfies"

§5c, open point (c) (L16251-L16253): G17 fires for "a spending path that has no lock and whose seats are all in S(creator)". The build follows that literally (refuges.rs L382-L397, `p.keys.is_subset(&s_creator)`).

Run: template `wsh(or_d(multi(1,@0,@1),and_v(v:pkh(@2),after(1260000))))`, alice=creator:A, carol=cosigner:I, bob=gift:H.
- exit 0;
- path 1 reads "1 of @0 (alice) and @1 (carol), any time" and alice's cell reads "alone, any time";
- **no G17 line**, although the giver can spend the gift's refuge at any time.

W-REGROW and W-LOUD (refuges.rs L751ff, the same `is_subset`) read the same way. Example: a creator-free refuge whose path is `multi(1, <root-made seat>, <recipient seat>)`. It gets W-LOUD's "can never spend it or take it back", which is false, though pessimistic and refused unless the flag is given. I did not run this example; I read it from the code.

It stays Minor:
- no printed statement is false for G17, since the alone-spend table right below says "alone, any time";
- W-LOUD fails closed;
- it needs (1) a lockless or creator path that is a k-of-n shared with a non-creator seat, and (2) a gift role or a creator-free refuge.

**Fix text (later spec PR).** In G17, "whose seats are all in S(creator)" becomes "that S(creator) satisfies (§6's counting reading)". For W-REGROW and W-LOUD, the same change alters which letters `<L,…>` and the `mr child` commands name. That needs a ruling (a minimal satisfying set, E39's dropping order?), so I give no exact text: must-decide for the architect.

### N-1 [build] "with <names>" is joined as a list, not with " and "

§5c L16331-L16333: "<names> the fewest other persons …, joined with " and "". `alone_table` (refuges.rs L483) uses `list()`, which prints "with ivan, judy, ken, lee, mia, ned and olga". It differs only for three or more names, and the meaning is the same.

Fix: in `alone_table`, replace `list(&names.iter().map(|&n| ps[n].name.to_owned()).collect::<Vec<_>>())` with `names.iter().map(|&n| ps[n].name).collect::<Vec<_>>().join(" and ")`. Alternatively, leave the code and have a later spec PR say "joined as a list".

### N-2 [build] `mr units --help` still lists six presets, though `units` takes the four gift presets

This is the builder's GREEN 5 choice. `crates/mr-cli/src/main.rs` L98-L99 reads "A template preset instead of a template (as in `create`): owner-heir, 2of3-heir, 3of5-2heirs, or any of them with `-tr`". Yet `mr units --template-preset gift` and `gift-solo-tr` both exit 0 with their units.

Fix: make the doc comment read "owner-heir, 2of3-heir, 3of5-2heirs, gift, gift-solo, or any of them with `-tr`". This touches no corpus, and the toolkit `mr units` row changes in lockstep.

### N-3 [build] A gift role's `hot` refusal is raised as `Error::RoleDuplicate`

This is the builder's GREEN 2 choice (`kits.rs` L2519). Its text and exit 1 are right. When the typed-results PR (Build impact (14), FOLLOWUPS `w14-stage2-typed-results`) maps `FailureKind` from `Error` variants, it will classify this as a duplicate.

Fix: one line under `w14-stage2-typed-results`: "a gift role's `hot` refusal is raised as `Error::RoleDuplicate` (W-14 stage 2 GREEN 2); give it its own kind".

## Case tables (run; `✓` = output equals the spec line cited)

Unless a cell says otherwise, each case ran on QOH: `create --template-preset owner-heir`, Q's tip, K0/K1, `--seeds "<A>,<H>"`, `--preset none --no-other-cards-on-these-paths --accept-12-word 1 --accept-12-word 2`, plus the roles shown.

### Item 1: tokens `executor` and `gift` (§5c *Kits by role*, *Role grammar and refusal order*)

| Case | Built `mr` | Spec |
|---|---|---|
| `bob=gift`, `bob=gift:` (gift preset) | exit 1 "role bob=gift lists no seed: its letters are mandatory (`bob=gift:LETTERS`)" | L16043 ✓ |
| `carol=executor:` | exit 1 "`--role` value 3: a trailing `:` with no letters (an executor without letters lists none: write `carol=executor`); write `--role NAME=ROLE[:LETTERS]`" | L16985-L16988 ✓ |
| `bob=Gift:H` | exit 1 "`--role` value 2: unknown role (creator, heir, cosigner, executor, gift or helper); …" | L16980 ✓ |
| `bob=gift:H,hot`, `bob=gift:hot` | exit 1 "role bob=gift lists `hot`: a gift recipient's kit holds no hot child" | L16084 ✓ (exit 1, the same as a helper's letters) |
| `alice=creator:H --role bob=gift:A` | exit 1 G12 "gift bob's kit spends today: … at epoch 0 (@0): a gift's spending paths open at its date" | L16075-L16078 ✓ |
| `alice=creator:H --role bob=executor:A` | exit 0 (no heir check) | L16035 ✓ |
| `bob=gift:A,H` / `bob=heir:A,H` | G12 / "heir bob's kit would hold every seat" | no every-seat refusal for a gift, L16083 ✓ |
| gift preset, `carol=executor:A`: the closing checklist's line, then run literally (carol's mk1 plate minted with the printed `mk encode`, her `--seat-check`) | "each co-signer, each executor with letters, and each heir and gift recipient whose card is open, runs …"; the run ends "verify: passed", exit 0 | §6 L26393-L26396 ✓ |

### Item 2: one person, several roles (§5c L16092-L16115)

| Case | Built `mr` | Spec |
|---|---|---|
| `bob=gift:H --role bob=gift:A` | "two `--role` values for bob as gift: list every letter in one value" | ✓ |
| `alice=creator --role alice=gift:H` | "role alice=gift: alice is the creator, and the creator holds no other role: give alice one `--role` value, …" | ✓ |
| `alice=creator:A --role carol=creator --role alice=gift:H` | "two creators, alice and carol: one role is the creator" (first) | refusal order L16993 ✓ |
| `alice=creator --role bob=gift:H --role bob=gift:H --role alice=heir:H` | the creator-and-another-token text first | ✓ |
| `bob=gift:H --role bob=heir:H` (sealed) | kits "kit bob (gift):", "kit bob (heir):"; labels "for gift recipient bob (gift)", "for heir bob (heir)"; plate lines "kit bob (gift), ms1 plate of seed H"; "seed H is in two kits" | ✓ |
| `bob=heir:H --role bob=executor --heir-card bob=executor:bob` | exit 0; "(kit bob (executor))", "executor for heir bob (heir)"; checklist "heir bob (heir)'s cardless …" | ✓ (as the rule writes it) |

### Item 3: `--heir-card` for a gift role (§5c L16722-L16740)

| Case | Built `mr` | Spec |
|---|---|---|
| gift `bob=open`; `bob=executor:carol` with `carol=executor` / `carol=helper` | exit 0 | ✓ |
| `carol=executor:A` or `carol=cosigner:A` as the target | "…: the executor names no helper role and no executor role without letters (the run declares no helper role and no executor role without letters)" | ✓ |
| `bob=cosigner:H --heir-card bob=open` / `--heir-card alice=open` | "…: names no heir or gift role (the run declares no heir or gift role)" / "(heir or gift roles: bob)" | ✓ |
| `bob=open` twice | "`--heir-card` value 2: bob already has a card mode" | ✓ |
| gift+heir of one name, `bob=open` | exit 0 (one mode per name) | ✓ |
| gift-solo-tr, bare creator, sealed: the bag label, then run literally (`mr verify … --digest`, then `mr export MR1_CARD --network regtest --seeds "<H>" --height … --time …`; the sheet holds no seat check, since bob holds every seat) | label has no "and 0 mk1 plates" and no `--keys`; both commands exit 0, `export` lists the epochs with the band | L16665-L16686 ✓ |

### Item 4: a refuge the creator holds no seat of (§5c L16117-L16229)

| Case | Built `mr` | Spec |
|---|---|---|
| gift preset, `alice=creator`, `bob=gift:H`, `carol=executor:A` | exit 1, W-LOUD's three lines | ✓ |
| the same plus `--accept-creator-cannot-spend` | exit 0; stderr has the W-LOUD warning; alice's kit has it right after refuge 0's table; alice's row "signs nothing" | ✓ |
| `alice=creator:A …` plus the flag | the "flag changes nothing" warning | ✓ |
| QOH `alice=creator --role bob=heir:H --role carol=cosigner:A` | W-LOUD | ✓ |
| `alice=creator:` / no creator | the trailing-colon text / the no-creator text | ✓ |
| two named refuges, refuge 1 creator-free | "mr: refuge 1 \"Bob's gift\" has no seat of creator alice's, …" | ✓ |
| bare creator's checklist first line, run literally with the two records | prints `--set-id <id> --keys "KEY_1" "KEY_2"` with no `--seeds`; the run ends "verify: passed, but seats @0, @1 are only filled …", exit 0 | L16209-L16215 ✓ |
| W-REGROW and its `mr child` command | not re-run by me; rows `w14s2_wregrow_one_root_runs`, `_two_roots_runs` and `_addendum` run the printed command with FX5 and FX1 | — |

### Items 5 and 6: names, FIXED, the refuges block and tables

| Case | Built `mr` | Spec |
|---|---|---|
| `--shapes`: `name Family` (owner-heir) / `name Bob's gift` + `fixed` (`pk(@1)` after), alice=creator:A, bob=gift:H, flag | refuge 0 "Family" prints G17; refuge 1 "Bob's gift" prints "refuge 1 is fixed: …"; W-LOUD names it; the kit lists the shapes file verbatim | L16251-L16261 ✓ |
| QOH tables | @i rows "alice \| creator \| A (own) \| @0 \| 1"; cells "alone, any time \| never" | ✓ |
| typed out of order, `wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))` | holders bound by stored seat: "@0 (typed @1, alice) alone, any time"; bob's path at the band | ✓ (right seat binding) |
| `multi(1,@0,@1)` lockless, alice and carol | "1 of @0 (alice) and @1 (carol), any time"; both cells "alone, any time"; no G17 (M-2) | `<who>` ✓ |
| over the cap (I-1) | "with ivan, …" for alice, who spends alone | ✗ I-1 |

### Items 7 and 8: the default Δ and the band

| Case | Built `mr` | Spec |
|---|---|---|
| QOH, no `--delta-blocks` | "delta: 52,560 blocks", "1 epoch ≈ 347 … 383 days", "Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from the preset"; re-mint lists `--delta-blocks 52560` | ✓ |
| `--delta-blocks 16384` / `65536` / `52560` | the suggestion line / the suggestion line / none | ✓ |
| band sites | QOH and gift: "slot 0: the @1 path is estimated to open between 2031-12-30 and 2032-07-16 (block 1,260,000)"; the gift executor's 2032-12-11 … 2033-08-03. Every remaining `height_date` call (`current.rs` L388 and L451, `handout.rs` L1361, `guard.rs` L2577, L2679 and L2746, `kits.rs` L4797 and L5249) is on a reached-height branch only (read) | §11.2 site table ✓ |
| pre-stage-2 kits | re-mint notes recorded `--delta-blocks 65536` at `d2c23a56` (`kits.rs` L4127), so they re-mint the same card | ✓ |

### Item 9: gift presets, G16

| Case | Built `mr` | Spec |
|---|---|---|
| `--template-preset gift` | lines 1 and 2 are the template and the privacy note; the executor at 1,312,560 | ✓ |
| `gift-solo-tr` | G16 on stderr; Jade's tap-leaf warning; no G16 in any kit (I-2 is the chapter's claim) | L28328 ✓ |
| `mr units --template-preset gift` | exit 0; its help still lists six (N-2) | — |

### Item 12: late unlocks (§6 L25962-L25988)

| Case (`create --template-preset owner-heir`, Q, `--slots <file>`) | Built `mr` | Spec |
|---|---|---|
| `keep shift:200` without `--far-slot` | the hard refusal first (before the far-lock): head, "`--slots` line 1 (slot 1): the @1 path is estimated to open between 2221-11-14 and 2242-05-27 (block 11,772,000)", the why, no override | first, no flag ✓ |
| the same with `--far-slot --accept-late-unlock` | the same refusal, exit 1 | no override ✓ |
| `keep shift:25` | the far-lock first; with `--far-slot`, the soft refusal last; with both flags, exit 0, and the re-mint item lists "(`--far-slot`, `--accept-late-unlock`)" | ✓ |
| `upgrade` | wired (`crates/mr-cli/src/upgrade.rs` L154, L311); rows `w14s2_late_unlock_upgrade` | ✓ |

## Threat model (the brief's questions)

- **Can a role spend earlier or later than the kit says?** At slot 0 and E, no. Each `<when>` I ran equals `create`'s per-slot opening line, and the band's early edge is the one the late-unlock rule measures. There are two exceptions: I-1, past the cap, which says "with others" for a person who spends alone; and M-1, rows that differ from slot 0, where a hand-out refuses without consent.
- **One person in several roles.** The checks read each (name, role) alone, as MD45 (a) rules. So `bob=heir:H --role bob=cosigner:A` passes the heir test while bob spends today. That is by the spec, and the alone-spend table shows it ("alone, any time"). I found no wrong seat binding: plates, bags and kits are per (name, role); holders are per name.
- **A creator-free refuge.** W-LOUD cannot be passed without the flag (runs above). W-REGROW is taken only when every seat of a path is root-made. On a later card that reading rests on the typed `--root-letters` (stage 1's trust model). A wrong value gives a W-REGROW whose printed `mr child` refuses at rehearsal: it fails closed.
- **name / fixed / gift preset.** Names are not on the card: the named and fixed QMS run and the same file with `name` and `fixed` stripped both give set id 85a1f858a1609aec and digest b52e3de99162f8a2 (run; row `w14s2_shapes_name_not_on_card` pins it too). G16's `<recipient>` follows the rule. The gift executor's lag is 52,560 blocks at any Δ, and both of its dates printed in band.
- **`--accept-late-unlock`.** It cannot be bypassed: the hard tier runs first and ignores the flag. The soft tier measures every row at E. A `--slots` run names the file line. It is never demanded for a path with no lock or a reached lock.

## Advice lens (check 3)

Each item below was followed literally and run:
- the role refusals' remedies: gift letters, the executor's and creator's trailing colons, the no-creator text, the creator's other token, the duplicate;
- the `--heir-card` refusals;
- W-LOUD's override;
- the unneeded-flag warning (the re-mint does not list the flag; row `w14s2_wloud_flag_unneeded`);
- the late-unlock override;
- the gift-solo bag label's `verify` and `export`;
- the executor-with-letters checklist line;
- the bare creator's first checklist line.

Each led to a passing run, or to the next refusal the spec orders. Two remedies are pre-existing and unchanged: "no kit holds seed A: add it to the role that keeps it, as `--role NAME=heir:A` …" still names no `gift` or `executor` form, but it is runnable.

The toolkit chapter's prose was checked against these runs:
- the privacy note is stdout line 2 ✓;
- the suggestion line rule ✓;
- the `--heir-card` refusals ✓;
- W-REGROW, W-LOUD and the flag ✓;
- the date convention ✓;
- the G16 kit-notes claim ✗ (I-2).

## Builder CHOICES (report §8) that change what a holder sees

- GREEN 3, `Quorum::Over` taken as every key: **I-1**. It should have been a STOP; the repo's own precedent was `min_signers_within`.
- GREEN 5, `mr units` help kept at six: N-2. G16 printed first in the W-LOUD refusal's stderr: fine; the spec orders only W-REGROW before the refusal.
- GREEN 2, the gift `hot` refusal as `Error::RoleDuplicate`: N-3. Its text and exit are right.
- GREEN 7, a name keeps its trailing whitespace (then the spec's begins-or-ends refusal applies), and a tab splits the key as for other keys: no holder harm. The duplicate-name check is per file, as the spec says.
- GREEN 8, the preset's Δ line read from shape 0's block: plan §3, as built (settled).
- The first builder's five: confirmed by the architect (stop-1 Q2), or test-only.

## Deferred minors in touched text (check 6)

`w14-stage2-fold-f-review-deferred-minors`, re-graded against the built code:
- M-5 (mixed soft and hard tiers across shapes give two runs): still Minor, fail closed.
- M-6 (a pre-rule card can no longer be re-minted): still Minor; no card was made for real.
- r1 M-1 (a later shape's late path prints "slot <s>: " with no file line): still Minor; the text is not wrong, only less specific, and it fails closed.

None is now C or I. The other open deferred minors whose text the build touched are TRACE and spec wording only (M-1 to M-4, N-1, r1 N-1): unchanged.

## Outside W-14 stage 2 (ungraded)

- FIXED prints "no migration" while the same kit's closing checklist still says "migrate on spend …" and the deadline lines urge moving funds. A FIXED gift refuge migrated by those lines moves the gift a whole Δ later. MD6 (a) ruled FIXED to be the kit-notes line only; a later stage should make the migration advice skip FIXED refuges.
