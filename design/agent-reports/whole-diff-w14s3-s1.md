**⚠ 1 Important (I-1): a second root silently disables the day-0 key check for a seat its plate does not name.**

# Whole-diff review W-14 stage 3, slice s1 (executed advice + design/threat)

Targets: mnemonic-refugium #160 at 35b70cab (worktree /scratch/cache/wd-w14s3-s1),
toolkit #147 at 1dded0b4. mr built at 35b70cab (`mr 0.1.0-alpha.1 (35b70cab)`),
CARGO_TARGET_DIR /scratch/cache/target-w14s3-s1. Spec gate `--built` on that
binary: 25 rows run, 0 not as expected. Probes: signet roots from the gate's
flip derivation, harness /scratch/cache/s1-gate/probe/fx.py.

## Findings (appended as found)

### I-1 A seat whose letter only root 1's plate names, keyed with root 2's child, escapes the day-0 key check (spec section 2 / 4.3 item 5)

`crates/mr-codec/src/app/create/rootrun.rs:560` (`expected_seats`):
`match roots.iter().find(|r| r.made.contains(&i)) { Some(owner) => owner.n == n, … }`
gives the seat to its key's root even when that root's plate does not name
the letter. Spec section 2 makes the seat an expected seat of every root
whose plate names its letter; the "whose child its key is" tie-break
(4.3 item 5, STOP 10) is only for a letter two plates name. Result: the
seat is expected of no root, T20c/T20r never check it, and the card mints.

Executed probe (signet, `/scratch/cache/s1-gate/probe/p7.py`): ROOT1
(`--letters B,D`), ROOT4 (`--letters E`), `create J2 --root - --root -
--role alice=creator:B,D --role bob=heir:E --seat-map B,D,E`, seat @0's key
ROOT4's child B (the holder ran `mr child --letters B` with the wrong plate;
two root plates "read the same"). Exit 0, no warning; stdout
"seat @0 (letter B): grown from root 2 at BIP-85 index 274199" and the role
table "alice | creator | B (grown from root 2, …)". The same key with ROOT1
alone (control run) is refused by T20c ("seat @0 (letter B) is root 1's
child B, but the key given is not its key …"). So adding a second root turns
off the day-0 check for every seat of root 1 that root 2 also derives:
alice's seat B is bound to root 2's plate (the heir's root here), whose
holder now signs for alice's B, and the kit notes record that binding as
the plan ("B (index 274199, added …)"). Wrong seat binding accepted: an
unmet guarantee of the day-0 check (T20c), Important.

Fix (one line, run as printed below):
`match roots.iter().find(|r| r.made.contains(&i) && named_by(r)) {`
in place of line 560, so a seat whose key's root does not name its letter
falls to the lowest root that names it (then T20c refuses it). Add a
w14s3_cli row: the probe's run exits 1 with T20c for seat @0 and root 1.

Fix run as printed: applied to a `git archive 35b70cab` copy
(/scratch/cache/s1-fix/src, one-line diff at rootrun.rs:560), built, and the
probe re-run on that binary: exit 1, "mr: seat @0 (letter B) is root 1's
child B, but the key given is not its key at m/270028'/1'/0'. Seat @1
(letter D) matched with this root …" (the same T20c as the one-root
control). nextest --workspace on that copy: 4547 tests run, 4547 passed, 34
skipped (/scratch/cache/s1-fix/nextest2.log): no existing row pins the
defect, so the fix needs the new row above.

### Minors and nits

- M-1 `root_procedures.in` "When create refuses a root" table, G5 row ("3; if the seat map is right, 5, then …"): step 5 wipes every signer loaded with this root's children, the creator's own still-valid seats included; only the co-signer's signer needs wiping (recoverable: the paper words are kept).
- M-2 Same page, step 7 reads "(from step 4)", but the no-seat row is "3, then 2, then 7" and step 4 says the other refusals go straight to step 5: the back-reference dangles for the no-seat refusal.
- M-3 `crates/mr-cli/src/child.rs:286` (default walk, spec 4.2 table): with a wrong passphrase every card letter prints "not grown from this plate (an independent seed, or one grown from another parent)" before T23 corrects it (probe: CARD5, passphrase "wrongpass", exit 1). Spec-ruled; the per-letter claim is wrong for that case; consider T23-first wording in a later stage.
- M-4 "Restoring from the root plate", "If it exits 1" names two failure texts; AT27 (now exit 1 on a later card when a first-card restore line names a replaced letter) is not among them. The AT27 line carries its own remedy, so the holder is not misled if they read it.

## Q1 executed advice (what was run, all signet, mr at 35b70cab)

- `mr root --letters none` (ROOT5): warning first, G14 "this plate names no letter: …", exit 0; words 1-2 `abandon above`. `none,none`, `NONE` accepted; `B,none`, `None,b`: "mr: `--letters none` names no letter: give it alone", exit 2.
- C6 reading aid checked against BIP-39 english.txt (curl'd from bitcoin/bips): ROOT1 (`B,D`) words 1-2 `anxiety about` (80 = 1010000, 3/8 = 0): B and D; a `--letters I,P` root: `abandon license` (0; 1033/8 = 129 = 10000001): I and P. The page's example "anxiety (80) abandon (0)" is right.
- CARD5 (seat C grown, not named): G1 "seat @1 (letter C): grown from root 1 at BIP-85 index 274130" before "root 1 makes seats …"; AT26 "B, C and D"; index line "C (index 274130, added 2030-03-17)" (`--time 1900000000` = 2030-03-17 UTC); T8 and rehearsal `--letters B,C,D` run as printed with the ms1 plate typed: exit 0, hint "letters on this card grown from this plate but not named on it: C"; restore line `--letters B,D` run: exit 0, words of B and D only; later-cards flags `--root-letters B,C,D --grown none` include C; bob's kit gets "ms1 plate of C".
- Two roots both naming B,D (ROOT1, ROOT2): both shared-letter warnings; each root's T8 line exits 0 with its own plate and 1 with the other's ("letter X (seat @i): not a child of this root as read"), as "Restoring from the root plate" and first-sitting step 7 say.
- Plate naming no letter: `mr child` without card or `--letters`: the usage refusal (exit 2, before the passphrase); each of its three remedies run: with the card (exit 0, hint "B and D"), with `--letters B,D` from the index line (exit 0), with the 15-letter value (15 word sets). Its first card's index line "its plate names no letter; … B (index 274127, added …), D (…, added …)", T8 `--letters B,D` exit 0.
- G10a: a letter-B "plate" in `mr child`: the warning, then the no-card refusal; with `--letters C`: "this plate is not letter A: it names no letters", exit 0.
- No-seat refusal (ROOT1 `B,D`, seats C,E keyed elsewhere): both T11m warnings, then the refusal (and its "(its plate names no letter)" form with ROOT5). Followed "When create refuses a root" row 3/2/7/5,6: the line `root 1's fingerprint with this passphrase: 38398a12; network signet, base index 274124` is on stderr as step 2 says; the no-seat remedy run as printed (same argv without `--root -` and `--root-first-card`): exit 0.
- G5 refusal (why/override lines), override warning exit 0, G11 exit 2, G6 warning exit 0; `--accept-grown-cosigner` without `--root`: the parser's "required arguments were not provided: --root <->", exit 2.
- Wrong passphrase, default walk: T23, exit 1 (M-3).
- Not run: a later card (addendum/successor) by hand (the index line without the root and AT27 are pinned by `w14s3_index_line_later_card`, `fj2_child_at27_*`); a hot-seat card.
- Spec gate `scripts/w14s3-spec-gate.sh --built` on this binary: 25 rows run, 0 not as expected.

## Q2 design/threat

I-1 above. Otherwise the seat→root map, the per-root expected set and its exclusions (an executor with letters counts as a co-signer through `RoleDecl::kind`, matching section 2 (a)), the has-no-key tail, G5/G6/G11 order, plate_lines and the T8 letters follow 4.3 items 3-9 in the probes.

## Q3 manual lockstep (toolkit 1dded0b4 vs mr 35b70cab)

- All 27 `mr procedure` pages, run at 35b70cab, equal the manual's text blocks of the same title (whitespace-normalised; /scratch/cache/s1-gate/cmp.py): none differs.
- Flag help: `mr root --letters`, `mr child --letters`, `create --accept-grown-cosigner` help texts appear verbatim in the manual's flag tables (45-mr.md:5309, 5382, 2802).
- Every new printed text of the spec's section 3 (G14, the `none` warning and refusal, G10a, child first lines, heading addition, no-card refusal, not-grown, no-fingerprint, nothing-to-walk, AT27, both hint lines, the mask warnings, no-seat refusal, G1, G5/G11/G6/G10b, the index line forms) is present in 45-mr.md. The shared-letter fold 0e7cc089 changes no printed text (it changes which seat G5/G6 name), so the manual needs nothing for it.
- `ci/toolkit-manual.rev` still pins 21241e0a: owed at the plan's step B (after toolkit #147 merges), not a defect of this draft.

## Papercut

Two concurrent `cargo nextest` runs of one tree collide in `jf2_items` (5 false FAILs, export heir file at a shared tmp path); a single run is green.

**C / I / M / N: 0 / 1 / 4 / 0**
