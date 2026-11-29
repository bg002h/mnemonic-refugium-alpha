# J3-OPEN architect reports: mechanical replay and comparison (Sonnet)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `6f39356d`. Nothing in the
worktree was edited (`git status` clean). `cargo build --locked -p mr-cli`:
Finished; `target/debug/mr --version` = `mr 0.1.0-dev (6f39356d)` (the
reports saw `7095b3f4`; the commits between are spec-only).

## Result

**Task 1: 19 MATCH, 0 MISMATCH, 2 UNREPRODUCIBLE.** Load-bearing claims
(a)-(g): all hold; none failed.

## Task 1: replay

### Fixtures (reconstructed; neither report kept its fixtures)

- Built by a throwaway test in a COPY of the repo
  (`/scratch/code/shibboleth/mr-check-scratch`, `crates/mr-cli/tests/zz_dump.rs`,
  plus `replay.sh` there), using the repo's own `root_fixtures::own_seed`
  and `record`, then `mr create --shapes …` (the real CLI). Seeds are
  hashed-label test seeds, so every id, digest and seat check differs from
  the reports' values. Only exit codes and printed sentences are compared.
- N′: testnet; shape 0 `wsh(multi(2,@0,@1,@2))`, shape 1
  `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))`; `--seat-map B,C,F`;
  `--role alice=creator:B --role bob=heir:C --role carol=cosigner:F`;
  `--hot-cold-seed`; tip 1000000 / 1900000000. Roles are my guess (the
  report gives none); create exit 0.
- HS′: `--seat-map B,D,hot --hot @2 --hot-child E:24 --first-hot-child E`,
  shapes J1_TEMPLATE and J4_SHAPE_1, `--seeds <E words>`, roles
  `alice=creator:B,E` and `bob=heir:D` (see O-F2 below).
- Plates: `member --for-spend` refuses `[fp/path]xpub` records as keys, so
  each plate was minted with `mk encode`, using the `--policy-id-stub`
  values the refusal itself prints. Opus did the same via `mk encode`.
- HOT: the golden card is the snapshot's `mr1l9mu7qs…` pair (copied from
  `tests/snapshots/cli_tests__m11_golden__member_hot_compromised_for_spend.snap`
  line 65, the same strings Fable quotes); seeds A = `SeedSpec::tag(0,"A13")`
  and B = `Fx` default seed 1, as `m11_golden.rs::hot()` / `hot_run()` use.
  Seeds were passed as words, as Fable's `<A words>,<B words>`.

### Opus (§4, L354 on)

| id | claim (report line) | observed | verdict |
|---|---|---|---|
| O-B | build Finished; `--version` shows `(7095b3f4)` (L356-357) | Finished; `(6f39356d)` | MATCH (head moved, spec-only) |
| O-F1 | N′ `create --hot-cold-seed` exit 0 (L360-361) | exit 0 | MATCH |
| O-F1d | N′ digest `f42c267949160733` (L361) | mine `dfff4792e30fd574`; seed labels not given | UNREPRODUCIBLE (needs the hashed labels) |
| O-F2 | HS′ with `--seat-map B,D,hot --hot @2 --hot-child E:24 --first-hot-child E`, `--role alice=creator:B,E`, exit 0 (L362-363) | as printed: exit 1 "no kit holds seed D: add it to the role that keeps it, as `--role NAME=heir:D`"; with `--role bob=heir:D` added: exit 0 | UNREPRODUCIBLE as printed (missing: a role for seat @1's letter D, and `--seeds`) |
| O-1 (a) | N′ shape 1, seed C + plates @0, @2: exit 0; "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; "the @1 path: that input's `sequence` 52560 …; send once the UTXO has at least 52560 confirmations" (L365-370) | exit 0; both lines printed verbatim ("send once the UTXO has at least 52560 confirmations, counting the block that confirmed it") | MATCH |
| O-2 (c) | same command without seeds, plates @0 @2 only (heir kit): exit 1, "seat @1, letter C: no seed and no plate given" (L371-374) | exit 1, "mr: seat @1, letter C: no seed and no plate given: give seat @1's seed with `--seeds` or its mk1 plate with `--keys`; …" (a `warning: seat @1, letter C: missing` precedes it) | MATCH |
| O-3 (b) | `--seeds "<B>" "<C>" "<F>" --keys` exit 2, "a value is required for '--keys <mk1…|records>...' but none was supplied"; `--keys --seat-check …` same (L375-378) | both exit 2, that exact clap text (seat-check value `@0=sc:00000000`, the report gave none) | MATCH |
| O-4 | HS′ shape 1, `--seeds "<E words>" --keys "@0=<plate>" "@1=<plate>"`: exit 0, "seat @2: confirmed by the Fingerprints TLV", "path @2: your seeds sign it; open now" (L379-382) | exit 0; both lines printed; also "warning: key @2 alone spends now" | MATCH |
| O-5 | N′ shape 0, seed B: "path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @1 or @2; open now" (L383-385) | identical line (keys given: plates @1, @2; the report names none) | MATCH |
| O-6 | `--height 600000000`: exit 0, "tip = 600,000,000, ≈ 2030-03-17; this must be the current tip" (L386-388) | identical (`--time 1900000000`) | MATCH |
| O-7 | `upgrade --help` has no `--root` (L389) | 0 matches; `--hot --hot-child --hot-cold-seed --hot-key --hot-on --hot-parent-fp --hot-parent-passphrase --hot-record` present | MATCH |
| O-8 (d) | `mr member <N′> --network testnet --shape 1 --epoch 0 @2 --slot 0 --for-spend …`: exit 2, "a card argument is not an mr1 string …" (L390-393) | exit 2, "error: a card argument is not an mr1 string (not echoed); a card is its mr1 strings, and epoch and slot are named flags …" | MATCH |

(d): the verb used is `member` (single-value `--epoch <E>` plus the variadic
positional `<mr1>...`, the same clap shape as the J3 verb's `--held` plus
ITEM positionals). `address` (`--index 0 @2`) gives the identical exit 2 and
text. The message is `mr`'s own positional check, so `@2` reached the
positionals rather than clap rejecting it.

### Fable (§4, L294 on)

| id | claim (report line) | observed | verdict |
|---|---|---|---|
| F-B | build Finished; `--version` `(7095b3f4)` (L296-297) | Finished; `(6f39356d)` | MATCH |
| F-1 | `mr --help` lists `create upgrade verify decode repair member address current units export root child help`; `lost-or-stolen` and `procedure` absent; `member --help` has `--network`, `--for-spend`, `--shape <k>`, `--epoch`, `--slot`, `--seeds`, `--keys`, `--seat-check`, `--height`, `--time`, `--accept-tip`, `--compromised`, no `--card`; `export --help` has `--card <mr1>`; `create --help` has `--hot-child --first-hot-child --retire-child --seat-map --word1 --room --root <-> --role` and none of `--supersedes --replace --root-letters --root-first-card --no-other-addenda` (L298-310) | all as claimed. The Commands list has exactly those 13 entries; `mr lost-or-stolen` and `mr procedure` give "unrecognized subcommand". The word "procedure" appears in `mr --help` prose only (6 lines), never as a verb | MATCH |
| F-2 (e) | AT48's `member` form on golden HOT, `--network testnet` after the verb, 2 seeds: exit 0; "path @0: your seeds sign it; open now", "path @1: … opens 2034-08-28 (4.4 years)", "path @2: … opens 21 hours after each UTXO confirms", "warning: key @0 alone spends now", "warning: key @2 alone spends after 21 hours" (L312-325) | exit 0; all five lines verbatim | MATCH |
| F-2b | `mr --network testnet member …` before the verb: exit 0 (L326-327) | exit 0, same three path lines | MATCH |
| F-3 (e) | same command plus `--shape 0` on the one-shape card: exit 0, same three lines (L328-331) | exit 0, same three lines | MATCH |
| F-4 (f) | seed B only: exit 1, "seat @0, letter A: no seed and no plate given … (seat @2 (letter K) is missing too)"; seed A only: exit 1 naming seat @1 only (L332-343) | B only: exit 1, text as quoted ending "(seat @2 (letter K) is missing too)". A only: exit 1, "seat @1, letter B: no seed and no plate given …", no mention of @2 | MATCH |
| F-5 (g) | `mr upgrade --help \| grep -- --root` empty; the hot flags present (L344-348) | 0 matches; `--hot-child --hot --hot-on --hot-record --hot-key --hot-parent-passphrase --hot-parent-fp --hot-cold-seed` each present | MATCH |
| F-6 | `member` without seeds or keys: exit 2, "mr: member needs the keys: --keys MK1_PLATES or --seeds SEEDS" (L349-351) | identical | MATCH |
| F-7 (g) | `create` with seeds alone (signet, `--template-preset owner-heir --hot @0 --hot-child A:24 --first-hot-child A --seeds A,H --role alice=creator:A,H --role bob=heir:H`): exit 1, "create needs a key for every seat: --keys @j=KEY … typed @1 at m/270028'/1'/1'; `--seeds` checks the keys' letters but supplies no key (§5c)" (L352-358) | exit 1, that text (I added `--height/--time/--preset none/--no-other-cards-on-these-paths`, and A/H as real seed words) | MATCH |

Not replayed (both reports mark them unbuilt or not machine-checked): the J3
verb's parser, `member --card`, `create --supersedes`, the hot child's own
ms1 plate in `--seeds` (Opus relied on `fj1_add_at5_hot_shape_runs`, which
is not in this tree).

## Task 2: comparison (no judgement on merits)

Opus = `fold-j3-open-architect-opus.md`; Fable = `fold-j3-open-architect-fable.md`.

| Question | Opus position | Fable position | Class |
|---|---|---|---|
| Q1 pick | B; `@<h>` in `--held` speaks for the hot seat only, not the parent seed (L21-61) | B as written; one sentence: `@<h>` does not count as holding its parent's seat (L17-56) | SAME |
| Q1 Carriers clause | also edits *Carriers* (L23033-23035): "no seat it fills, other than the hot seat, is in `--held`", so `--held @2` does not uncount a root-made parent's own ms1 plate (L52-60) | no Carriers edit; optional AT33 gloss only (L50-55) | SUBSTANCE DIFFERENCE (AT50's advice for `--held @2` on a root-made parent can differ) |
| Q1 AT33 gloss | none | optional "@<h> hot (its device, its own ms1 plate, or its parent seed)" (L53-55) | TEXT-ONLY DIFFERENCE |
| Q2 | C′: AT47 whenever <R> is not empty; AT48 per shape, not gated on <R>; AT48 prints a "you can sweep every deposit … older than <n> blocks now" form; `--keys` left out of the printed command when the kit holds no plate; new TRACE row (L62-167) | C as written; one clause: <letters> exclude seats whose seed is gone (L57-106) | SUBSTANCE DIFFERENCE (different AT48 sentence, different printed `member` command when KIT_PLATES is empty, AT48 printed with <R> empty) |
| Q3 | D (new): relative lock counts as waited out; AT38 EMERGENCY with "every deposit to <shape> older than <n> blocks" in place of "<shape>"; sweep order ties changed; delete the AT39 relative-only form and the "Old deposits" bullet; AT48 reads the same wait rule (L168-270) | D, a variant of B: EMERGENCY with "now, from every deposit older than <n> blocks"; wait 0 when absolute locks reached; AT39 only with an absolute part; AT48 gets only the parenthetical "(a deposit older than a relative lock you can sweep now)" after <opening> (L107-205) | SUBSTANCE DIFFERENCE (AT48 verdict text for the runner differs; qualifier wording and position differ; the sweep-order tie rule differs) |
| Q4 (carriers, from §4 #8) | recommends C: three changes; seat in `--held` always has a carrier; uncertain own plate prefixes AT43's forms with "if no kit holds an own ms1 plate of <L> …" and AT50 gets a conditional line; AT50 "signer and plate" form checked after the signer-gone form; also covers a seed on two signers with one destroyed (L296-334) | recommends C: keep the author's default, add under AT43 a line "counted as still on its holder's own ms1 plate …; if its holder has none, run again with `--destroyed ms1@<i>`" (L230-267) | SUBSTANCE DIFFERENCE (conditional verdict text vs. re-run line; Opus's two-signer case is not in Fable) |
| Q5 (Opus) | `--held @0 @2`: clap sends `@2` to the positionals, so a valid ITEM is silently read; recommends B: `--held` takes values up to the next flag, other values refused (L335-352) | not raised; its §4 notes only that `--held` is not clap-required (L289-292) | SUBSTANCE DIFFERENCE (only Opus; the verb's parse and refusal differ) |
| Q5 (Fable) | not raised; bullet 2 FOLLOWS (L276) | `hot` on an addendum given without its base card: recommends B, a new step-7 refusal text "card <d> is an addendum and carries no hot entry …" (L269-293) | SUBSTANCE DIFFERENCE (only Fable; a new refusal text) |
| §4 #1 members (0, s) | FOLLOWS (L275) | CHOICE (L210) | TEXT-ONLY DIFFERENCE (both: safe, over-alarm only) |
| §4 #2 ITEM fill, addendum hot entry | FOLLOWS (L276) | FOLLOWS for the fill rule, CHOICE for the positional anchor and addendum rule, with a wrong-result path through AT79 (L211) | SUBSTANCE DIFFERENCE (same difference as the Q5 (Fable) row; one difference, two rows) |
| §4 #3 exit codes | FOLLOWS; build must keep `--held` out of clap `required` (L277) | CHOICE, order choice only (L212) | TEXT-ONLY DIFFERENCE |
| §4 #5 not-linked, AT7, AT74, chain checks | not-linked and AT74 FOLLOW; AT7 and the chain-wide checks as warnings CHOICE (L279) | all FOLLOWS (L214) | TEXT-ONLY DIFFERENCE (both accept the author's warnings) |
| §4 #6 AT36, no AT1/AT2 | FOLLOWS (L280) | AT36 FOLLOWS; "over the cards given" and no AT1/AT2 CHOICE (L215) | TEXT-ONLY DIFFERENCE |
| §4 #8 carriers | CHOICE, can give a wrong verdict (L282) | CHOICE, wrong result possible (L217) | SAME (the remedies are in the Q4 row) |
| §4 #4, #7, #9-#13, §5 | same calls: #4 FOLLOWS, #7 FOLLOWS, #9 CHOICE, #10 FOLLOWS, #11 CHOICE, #12 CHOICE, #13 FOLLOWS, §5 FOLLOWS/none (Opus L278, L281, L283-288; Fable L213, L216, L218-224) | | SAME |

**SUBSTANCE DIFFERENCE rows: 7** (6 distinct differences; the §4 #2 row
and the Q5 (Fable) row are the same one). The rest: 5 TEXT-ONLY rows
(the Q1 AT33 gloss and §4 #1, #3, #5, #6); SAME on the Q1 pick, §4 #8 and
the unchanged bullets.

Counts for the caller: 19 MATCH, 0 MISMATCH, 2 UNREPRODUCIBLE; (a)-(g) none
failed; 7 SUBSTANCE DIFFERENCE rows.
