# Fold J design note: fold of pre-spec review r1 (author report)

Review folded: `design/agent-reports/fold-j-design-r1.md` (1C/11I/11M/5N),
persisted at `471e5ad6`. Artifact: `design/DESIGN_fold_J.md`.
Owner rulings 2026-10-13: "Accept all fixes" (C1, I1-I11); no export gate;
Minors and Nits filed, not folded.

Commits on `spec/fold-j` (pushed):
- `29bb2bba` fold commit (DESIGN_fold_J.md only), command check in message.
- `2bd7899c` FOLLOWUPS entry `mr-fold-j-design-r1-deferred-minors`
  (status `deferred-minor`, owning phase fold J J1 spec).

This report is uncommitted.

## Counts

- AT rows: **79** (was 73; 6 added, AT74-AT79), ids contiguous 1-79
  (counted by regex over `^| AT<n> |`).
- Changed AT rows, marked "**Changed by fold r1 (2026-10-13): re-approve.**":
  **AT3, AT4, AT12, AT18, AT19, AT21, AT23, AT38, AT40, AT42, AT47, AT51, AT53** (13).
- New AT rows, marked "**New in fold r1 (2026-10-13): approve.**":
  **AT74, AT75, AT76, AT77, AT78, AT79** (6).

## Per finding

| finding | what changed | where |
|---|---|---|
| C1 | σ_base is the chain's next free slot, computed by `create --addendum-to`; carried σ holds *because* chains are contiguous; contiguity check replaces "overlapping σ ranges are refused"; a carry-over successor refuses a non-contiguous chain | §2.1 Addendum (new bullet), §2.1 Successor "absorbs" bullet, §2.3 grammar σ_base line, §2.3 Successor semantics, §2.3 new "Contiguity check" paragraph; new AT74 |
| I1 | AT4 prints the full `mr address` form (`--epoch E --slot S --index I --keys KIT_PLATES KIT_SEAT_CHECKS`), with E/S/I/KIT_* defined; getblockchaininfo clause kept; filled example gains the same flags | AT4 |
| I2 | AT47 no longer says "no device export is needed": load on a clean signer, export at <path>, `--keys @<i>=KEY`, "`mr` never derives a cold seat's key from words"; mirrored in §3.2 and procedure 2 step 4 | AT47; §3.2 new bullet "Keys for a replaced seat"; §4.2 procedure 2 step 4 |
| I3 | `signer@<i>` branch hedged for root-made seeds ("Restoring from the root plate") | AT42; §4.1 threat table signer row; §4.2 procedure 5 "Signer" |
| I4 | AT53 step 1 prints the co-signer form with `--seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` (kits.rs:2635's placeholders and definitions); §2.4 states AT11/AT12 per-seat lines need the seat filled | AT53; §2.4; AT12 (per-filled-seat note) |
| I5 | linkage defined as reachability over the cards given; AT12's refusal split into "names <x>, which was not given" and "names no card given"; AT53 "with every card in this kit as `--card`" | §2.4 new "Linked" bullet; AT12; AT53 |
| I6 | rounds computed (1 + highest round of that seat on any `--supersedes`/`--card` card); key at another path refused with today's text; per-seat AT76 before the command in AT18, AT78, AT47; privacy vs seed replacement read from the seat's letter, printed (AT77) | §2.1 new bullets "Rounds are computed, never typed" and "Which replacement `create` read"; §3.2; AT18, AT47; new AT76, AT77, AT78 |
| I7 | room successor may change anything an addendum or first card may; carry-over changes only replaced seats, additions go on an addendum of the successor; AT21 (2) ends "then add the new person with `mr create --addendum-to` on the successor" | §2.1 new bullet "What each successor kind may change"; §3.1 (AT21 description); AT21 |
| I8 | stub check: "any stub of any shape of any card given to the run, retired cards included"; surplus-plate test likewise | §2.5 |
| I9 | AT19 gains "; never a new first card from these seeds at round 0, which repeats this set's keys)"; §3.2's claim now true and says so | AT19; §3.2 J-D3 paragraph |
| I10 | AT23's closing sentence replaced with the report's text | AT23 |
| I11 | `hot` item added to the ITEM table; "What it computes" says `hot` adds the hot seat alone and a plain item naming the parent adds the hot seat too | §4.5 ITEM table, §4.5 text after the table, "What it computes", Output order item 4; AT38, AT40, AT42, AT51; new AT79 |
| Export (lens 3, owner) | no gate; AT75 "imported inactive" line after AT13; AT3's watch-only sentence reworded to the report's text; SPEC:21135-21136's "hands out from" recorded as a J1 spec item | §2.2 new bullet "No gate on `export`" with "J1 spec item" sub-bullet; AT3; new AT75 |

## Points decided beyond the Fix text (owner to confirm when re-approving)

No fix was ambiguous enough to stop on; every point below is marked in
§7.2 for re-approval. These are the readings I chose:

1. **I2, the letter.** The Fix text "give it as `--keys @<i>=KEY` with its
   letter in `--seeds`" cannot be followed literally: `--seeds` takes words
   or an ms1 plate, not a letter (the report's own example `--seeds G` is
   refused). Read as SPEC:22350-22354 already allows: the seed itself in
   `--seeds` where the runner holds its words, else `--word1 @<i>=WORD1`
   (a co-signer's replacement seed, which the creator never holds).
2. **I6, the "Replacing a seat" page.** A static page cannot print per-seat
   paths. AT78 prints AT76 in placeholder form and tells the user to run
   `create --supersedes` once without the changed keys; for that, `create
   --supersedes` now prints AT76 per changed seat whose key is missing or
   at another path, before today's refusal. That `create` print also covers
   AT21 option (2) and AT22 (root children are given by `--keys`,
   SPEC:14041-14043).
3. **I6, details.** `--round` with `--supersedes` is a clap conflict (no new
   text); "any given card" means the `--supersedes` and `--card` cards
   (not `--sibling`); a `--replace` seat with no letter source keeps the
   predecessor's letter (privacy); on a Fingerprints-TLV card a privacy
   replacement with a different fingerprint is refused with AT15; AT76
   never prints for the hot seat (its key is derived, SPEC:21698, 21707).
4. **C1, AT74.** The report's lead "σ_base <x> is not the chain's next slot
   <y>" kept, with a remedy per case (x > y: a card not given; x < y: two
   overlapping addenda after a false `--no-other-addenda`). Refuse in
   `create`, hand-out `member`/`address`, `verify`, `child --check`; warn and
   continue in `export`, `member --for-spend`, `decode`, `current`,
   `lost-or-stolen` (SPEC:24966-24968, recovery never blocks). A room
   successor refuses only x > y and is the way out of x < y.
5. **I1, `<chain cards>`.** AT4's command also gives `--card` for each card
   `create` was given: on an addendum, KIT_PLATES are parent-seat plates,
   which AT10 refuses without the parent card. New convention line in §7.2.
6. **I5.** The "names <x>" refusal gains "; if you did, it is not a later card
   of this set: ask the sender", so a foreign card does not loop the user.
7. **I3.** "if root <n> made <L>" written "if a root made <L> (your kit notes'
   line "root <n> made letters …" lists <L>)": `mr` cannot fill <n> (O29).
8. **I11 consequences.** AT38 `hot` = "the hot device"; AT40 also fires on
   plain `hot` (text unchanged); AT42 `hot` branch; `hot` in AT51's list;
   AT79 refuses `hot` on a card with no hot seat.
9. **Export.** AT75's text (owner asked me to decide it); the J1 correction
   of SPEC:21135-21136 proposed as "(whose descriptors a watch-only wallet
   imports, inactive, to watch; …)".

## Citations re-read and corrected

Re-read at this head: SPEC:10236-10244, 10170-10180, 12374-12390,
12466-12476, 14036-14050, 17646-17654, 19042-19050, 21130-21140,
21288-21296, 21330-21338, 21678-21716, 21722-21740, 21974-21990,
22340-22410, 24958-24968, 26924-26932, 27108-27120;
`crates/mr-codec/src/export.rs:90-99` (`"active": false` confirmed);
`crates/mr-codec/src/kits.rs:2635` (placeholders). Corrections to the
report's cites used in the note: "recovery never blocking" is
SPEC:24966-24968 (report: 24962-24965); "a seed never supplies a cold
seat's key" is SPEC:21694-21698 (report: 21698-21701); the no-key refusal
is SPEC:21708-21710 (report: 21706-21710); "Restoring from the root plate"
is SPEC:19045-19049.

Protocol fact (Core RPC): `importdescriptors`' `active` field, "Set this
descriptor to be the active descriptor for the corresponding output
type/externality", default false; `getnewaddress`/`getrawchangeaddress`
draw from active descriptors only. Matches the report.

## Command check

Build: `cargo build --locked -p mr-cli` at this branch (finished, no
errors). Each `mr` command in a touched or new AT row was parsed and every
`--flag` checked against `target/debug/mr <verb> --help`, plus the J-added
list; required flags taken from a bare run (`address`: `--epoch --slot
--index --height --time`; `member`: the same without `--index`; `create`:
the tip and a template). Output:

```
AT rows: 79 ids 1 - 79 contiguous: True
AT3 PASS: mr verify flags=1 unknown=[] missing-required=[] J-added=[]
AT3 FAIL: mr member flags=0 unknown=[] missing-required=['--epoch', '--slot', '--height', '--time'] J-added=[]
AT3 PASS: mr export flags=0 unknown=[] missing-required=[] J-added=[]
AT4 PASS: mr verify flags=1 unknown=[] missing-required=[] J-added=[]
AT4 PASS: mr address flags=9 unknown=[] missing-required=[] J-added=['--kits-updated']
AT4 PASS: mr current flags=0 unknown=[] missing-required=[] J-added=[]
AT4 PASS: mr address flags=11 unknown=[] missing-required=[] J-added=['--kits-updated', '--card']
AT18 PASS: mr create flags=2 unknown=[] missing-required=[] J-added=['--supersedes']
AT21 PASS: mr create flags=1 unknown=[] missing-required=[] J-added=['--addendum-to']
AT21 PASS: mr create flags=5 unknown=[] missing-required=[] J-added=['--supersedes', '--root-first-card', '--replace', '--replace']
AT21 PASS: mr create flags=1 unknown=[] missing-required=[] J-added=['--addendum-to']
AT23 PASS: mr create flags=1 unknown=[] missing-required=[] J-added=['--addendum-to']
AT47 PASS: mr create flags=3 unknown=[] missing-required=[] J-added=['--supersedes', '--replace']
AT53 PASS: mr verify flags=4 unknown=[] missing-required=[] J-added=['--card']
AT75 FAIL: mr address flags=0 unknown=[] missing-required=['--epoch', '--slot', '--index', '--height', '--time'] J-added=[]
AT78 PASS: mr create flags=1 unknown=[] missing-required=[] J-added=['--supersedes']
FAILS 2
```

Both FAILs are verb-name references in prose, not printed commands: AT3's
"run `mr member` with `--for-spend --as policy`" (unchanged owner text)
and AT75's "only with `mr address`". Procedure texts touched (§3.2, §4.2
procedure 2 step 4) print only `--keys @<i>=KEY` and `--word1
@<i>=WORD1`, both existing `create` flags. Flags J adds are listed in the
note's new §7.2 "Commands checked" paragraph: J1 `--card` (decode, verify,
member, address, current, child `--check`), `--kits-updated`, `create
--addendum-to/--supersedes/--replace/--no-other-addenda`; J2 `create
--root-first-card`; J3 `mr lost-or-stolen`; `mr procedure` if O30 = B.
Elided "…" in AT18/AT21/AT23/AT47 is unchanged (the tip and other seats'
keys, which `create`'s own refusals name).

Not covered by the check: whether `--keys KIT_PLATES KIT_SEAT_CHECKS`
parses as intended once placeholders are filled (it relies on clap ending
`--keys`' multi-value list at the next flag, as kits.rs:2635 already does).
