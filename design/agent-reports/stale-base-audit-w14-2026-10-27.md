# Stale-base audit: W-14 rulings against origin/master (2026-10-27)

Question: the W-14 recon, the Fable reports (options, wire, journey, root-vs-grown, C') and the regtest probe read mnemonic-refugium at old base `f46cd7d881` (2026-10-11). `origin/master` = `6b210222`, 768 commits later (fold J slices J1-J3, export epoch-scan fix FX, the mr-codec API move). The rulings are in `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md`, from "Rulings on Fable's 9 decisions" to the end. Which rulings rest on a premise that master changed?

Scope: facts only. No ruling is judged on its merits or reopened.

Method: `git show f46cd7d881:design/SPEC_refugium_mr1.md` (28,145 lines, the same file the wire report cites as 28,145 lines) against `git show origin/master:design/SPEC_refugium_mr1.md` (33,468 lines), plus `crates/` at both revisions, `design/DESIGN_fold_J.md` and `design/SPEC_mr_codec_api.md` (both new on master). "M Ln" = line in the master spec; "old Ln" = line at f46cd7d881, which is also the numbering every W-14 report and ruling cites. Every value below was read or grepped from the file, not recalled.

## 0. Unchanged facts the rulings use (checked)

- BIP-85 reserved ranges (§1a): hot 0 … 15, other uses 16 … 270,027 or above 278,219, root chains 270,028 … 278,219. Text unchanged (M L10716-10731).
- `HORIZON_BITS = 5`, `HORIZON_MIN = 11` (`header.rs` L118-121 on master); the grammar is still "horizon 5 bits + floor flag(0)" (M L11107). The floor flag is still reserved and 0.
- Delta constants are unchanged in `guard.rs` L59-69 at both revisions: 16,384 / 9,830,400 floor and 65,536 / 39,321,600 suggested. Spec text is unchanged; it has only moved (old L11652-11653 → M L12623-12624; old L11666-11668 → M L12637-12639; old L12467 → M L13450; old L19889 → M L24918; old L22053 → M L27156; old L22350 → M L27453; M9 stays at L263).
- `DATE_SECONDS_PER_BLOCK = 540` (`tip.rs:39`). `enum Rate` now sits at `paths.rs:1596` (the wire report cites L1504-1520).
- The `--role` tokens are still `creator|heir|cosigner:<seeds>` and `helper` (M L26631). No `--grown`, `--parent`, `--no-plate`, `--pin-epoch` or `--refugium-of` exists on master.
- The same-seed guardrail and the conventional-child-on-cold-seat refusal are textually identical (old L16559-16600 = M L17564-17605).
- `mr root` (old L24018-24075 = M L29122-29179) is byte-identical. `mr_codec::root` (331 lines) and `bip85.rs` (390 lines) are the same size, and `root_from_draws`, `coin` and `base` are still public.
- `current` has no `--epoch` or `--pin` (M L30700). It now takes `--card`.
- The heir-scan e_hi text (horizon, 180-day margin, 9-minute conversion) is unchanged apart from fold J's link-field sentence (M L11880-11890). The probe's "horizon 31 at 52,560 scans epochs 0 … 35" therefore still describes master's rule.
- Set-id preimage B still omits the horizon field (M L11222-11226).
- The no-cargo-feature rule predates the old base (old L13766).

## 1. Ruling by ruling

Verdicts: **SH** = STILL-HOLDS, **CP** = CHANGED-PREMISE, **CM** = CONFLICT-WITH-MASTER-RULE.

| Ruling | Premise it relies on (report) | What master says now | Verdict | Effect |
|---|---|---|---|---|
| D1 fixed date, no sweep reminders | Epoch deadline `D_k(e)=A_k+e·Δ_k` is constant per epoch (options §exec 1; old L12424-12430) | Unchanged (M L13407 ff.). Fold J's sweeps concern compromised shapes (§5f), not epoch roll-over | SH | — |
| D2 heights past 2038 | `after()` time < 2³¹ (old L12458-12466); probe §2 | Unchanged; probe still valid (header and anchor rules unchanged) | SH | — |
| D3 any seed may be a parent, with the unambiguous-parent rule | Grown seats need zero card bits; a seat's seed may be a BIP-85 child of any seed (options §1b, §2) | **R-Q3/R-Q9** (owner): seats an addendum adds are "filled by an **ordinary seed**: own entropy and its own ms1 plate" (M L20454-20457; design note `DESIGN_fold_J.md` §3.1 L961-995: "in practice every new seat gets a new seed"). Seed replacements on a successor are ordinary seeds or a new root's children (M L22578, L22780). J3 **O26**: "Every seed made after a theft … is **new entropy**: never a BIP-85 child of a seed the user holds" (M L23069-23073) | CM | Holds at a first card only. A grown seat on any addendum, or as a replacement on a successor, contradicts R-Q3/R-Q9/O26 |
| D3 detail: no parent letter on card; full-key match; journal line; index ranges | Card records nothing about parentage (options §2) | Consistent with O29: "No card records which letters a root made" (M L22248-22249). The journal now has fixed text (M L21869-21890, first pages M L24151-24176): a setup-page line "root made letters LIST" and no grown-from entry. The ranges part was superseded by R3 revised | SH | A "B was grown from A" entry must be added to master's journal text |
| D4 per-role defaults; grown co-signer = overridable refusal | `create` sees every seat's seed relation at mint (options §1) | First-card guardrails unchanged (M L17564 ff.) | SH | Later cards: see D3 |
| D4 detail: auto-detect when the parent seed is at hand; `--grown @i=P` fallback | The parent seed can be given to `create` (wire §6 G2; root-vs-grown §3.5) | On a later card a root is never given again: AT21 refuses `--root -` with `--addendum-to`, with no override (M L22203-22213); T10 refuses an old root given again (M L22339-22371). Root-made seats on later cards are known only from typed `--root-letters` (M L22247-22303). There is no master mechanism to declare that a seat seed is a parent | CP | Root-grown seats cannot be auto-detected on any later card. Detection there is typed input, as `--root-letters` already is |
| D5 one shared Δ, default 1 year | 52,560 is above the 16,384 floor; the default is 65,536 | Values unchanged (`guard.rs` L59-69) | SH | Spec line cites moved (§0) |
| D5 check (L11652-11653, L12467, L19889, L11666-11668, L22053, L22350, M9 L263) | Lines at the old base | Same text at M L12623-12624, L13450, L24918, L12637-12639, L27156, L27453, L263 | SH | Re-cite at master lines |
| D6 ETERNAL = GUI offers a sweep; FIXED = nobody moves funds | Epoch model | Unchanged | SH | — |
| D6 detail: graduation left out | — | — | SH | — |
| D7 H3 both routes; Guided = heir's own ms1 plate plus regrow line | Per-seed kit plates (options §2 H) | Compatible. For a root-made seed, the threat table's "signer stolen/lost" row restores from the root plate (M L23037-23039) | SH | — |
| D8 pinned deposit epoch below `--min-lead` | `current` has no epoch pin (wire §3) | Still none (M L30700). `current` now takes `--card` (chain) | SH | A pin needs a chain or shape form |
| TERM refuge | — | — | SH | — |
| NEW SCOPE (a) seed help, (b) @i map | Seat path = seat (old L10700-10716) | Unchanged. An addendum numbers new seats on from the chain's highest seat and repeats the parent's seats (M L20454-20470) | SH | @i tables on a chain span base and addenda seats |
| D9 executor fallback default on single-key gifts | Template-level path | Unchanged | SH | — |
| IDEA alone-spend table over the regrow closure | Closure computed from card plus seeds or declarations (wire §5) | Unchanged as a computation. Master adds a second closure: §5f "compromised seeds, seats and shapes" (M L23053-23068), which `mr lost-or-stolen` computes from cards alone by letter, hot entry and `root` (M L23129-23160) | SH | See interaction 10 |
| SCOPE wire changes allowed | No users | Fold J defined the link fields; R-Q6 keeps a first card's bytes unchanged by fold J (M L20428-20436) | SH | Any wire change now also touches link-field cards (see Q4) |
| IDEA date band 9.5/10.5 | `DATE_SECONDS_PER_BLOCK = 540` | Unchanged | SH | Master adds printed-date sites in §5d-§5f texts |
| IDEA letter identity / walk 2b: "adding a seat later never moves an existing child" | Seats will be grown from a parent at later sittings (options "new ideas"; root-vs-grown §3.1: "This is what fold J (rotation, new seeds) will need") | Fold J ruled the opposite. New seats are ordinary seeds (R-Q3); "A root cannot make the new person's seed (owner, walk J-B1 = A; Q9 stands) … Reserving spare mask letters at `mr root` (option B) was declined" (`DESIGN_fold_J.md` L967-982); "May the SAME root make new letters on a later card? … no … R-Q9" (L1693) | CM | The stated later-seat benefit has no master use. Walk 2b's other properties are unaffected |
| ENTROPIA / spec L13566-13571 | Signer completes word 24 | Same text at M L14549-14554 | SH | Re-cite |
| SEED HELP; SEED HELP REVISED (no mr verb; toolkit final-word); "Checked: md has none" | mr has no final-word verb | Still none on master | SH | — |
| MULTI-SHAPE | K ≤ 8 shapes per card (fold I) | 8 shapes per **chain**: "this set's chain has 8 shapes, the most one chain holds" (AT18, M L22714-22718). Room must be reserved at the first card (`--room`). Fresh letters are chain-wide and include retired letters (M L21506-21520) | SH | More than 8 refuges, or letter exhaustion, means a new seed set (AT18 line 5, M L22760-22762) |
| TERMS; CLARITY / "spending path" | — | — | SH | — |
| @i MAP accepted | — | As NEW SCOPE (b) | SH | — |
| Q1 shared card: refuge = one shape on a K ≤ 8 card chain | Fold I shapes; "more refuges later are addendum cards" (journey step 6, 14) | Matches master's chain-wide 8-shape cap (AT18). An addendum takes room slots, carries no bundle list (M L20589-20604), and its horizon equals the parent's (M L20603-20609) | SH | Journey step 6(a) "start a second card for the ninth" is not available on master |
| Q2 offline Sitting build; FILE input/output for secrets | No `sitting` feature exists; online build has no word field (journey fact 8) | Unchanged. Master's mr-codec API (`SPEC_mr_codec_api.md` §1.3-§3.3) takes secrets via `Io` prompts or request fields. `heir_file` is refused through the library (`NO_HEIR_FILE`, L271). No cargo features (§1.3 rule 4). "M0d's sittings" are OUT of that round (L83) | SH | Interaction: file I/O for secrets is not in the master library API |
| Q3 bip39-only final-word crate | Toolkit facts | Not in this repo; not affected | SH | — |
| Q4 horizon 5 → 6 bits; "set ids unchanged; horizon vectors redone" | The set-id preimage omits the horizon; cost is the horizon vectors (wire §4 item 1) | Preimage still omits it, so **first-card and addendum set ids stay unchanged**. On master, (a) the link fields are read "straight after the horizon field" (M L11108-11114, L11123, L20428), so widening it shifts every chain card's link-field offset; (b) a successor's set-id preimage B keeps its link fields, `pred_digest` among them (M L11234-11238), and the digest covers the horizon. So **every successor of a card with a horizon gets a new set id**; (c) `create --addendum-to` writes the parent's horizon (M L20603-20609) | CP | Cost and identity scope widen to successor/addendum fixtures in `crates/mr-cli/tests/fj*`. Vector files with "horizon": 79 → 80, none fold J |
| Q5 grown window for coins 0/1 only | `root::coin` yields 0 or 1 | Unchanged (`root.rs:263`) | SH | — |
| Q6 extend `mr child --parent`; refuse `--no-fingerprints` on grown cards | `mr child` = root-only, 252 lines (wire §1.4) | `mr child` gained a chain mode `--card <mr1> …` with §5d chain checks (M L29180-29187). It also gained AT27, where letters on a successor or addendum print "replaced on this card" (M L22678-22691), and AT20's way out (M L22693-22701). `child.rs` is now 276 lines. T12/AT31 "later cards keep fingerprints" (M L22703-22708) matches the second half | CP | `--parent` must be designed over master's `--card`, AT27 and AT20 texts |
| Q7 GUI composes the Refugium page; mr prints per-refuge tables plus "one of N" | Kit notes as at the old base | Master appends AT52, AT72 and AT73 to kit notes (M L24183-24197) and adds the journal pages | SH | Ordering of new lines against AT52/AT72/AT73 |
| Q8 add `executor`, `gift` role tokens | Four tokens today | Still four. Fold J texts key on them: AT29 "a role `heir:`" (M L22647), AT22 "a co-signer's seat takes no root child" / "only a `cosigner` role" (M L22597-22599), AT52/AT73 `creator`/`cosigner`/`heir` (M L24188-24197) | SH | Each fold J role-keyed rule needs a decision for the new tokens |
| Q9 default 31,536,000 s | 39,321,600 today | Unchanged | SH | — |
| Q10 bundle list cap 16 | `BUNDLE_COUNT_BITS = 4` | Unchanged (`header.rs:145`). An addendum carries no bundle list; the chain's is the live base card's (M L20589-20592) | SH | — |
| Q11 band in printed dates only; guardrails keep `Rate` | — | `Rate` moved to `paths.rs:1596` | SH | Re-cite |
| Q12 a seed at card seat @i shares its key across shapes | Fold I | On a chain an addendum's shapes reuse the parent's seats; a new seat's letter is fresh (M L20454-20470) | SH | Sharing extends across the chain |
| Q13 coin flips for word 1 (Guided) | GUI flow | Master prints its own advice: AT16 "Choose word 1 from a free letter's words, and dice or pills for the rest" (M L21534-21537); AT20 the same | SH | mr's printed advice differs from the Guided method |
| Q15 `--no-plate <L>` | Kit-by-role plate rule | No flag of that name. A later card's new seats need their own ms1 plate (R-Q3; M L21895-21900) | SH | Applies to first-card grown seeds only |
| Q17 refuge names per `--shapes` block | — | — | SH | — |
| Q18 no high-certainty words; full range | — | — | SH | — |
| Q19 word 24 by 3 flips | BIP-39 | — | SH | — |
| C1 C'-0: mask = birth-letters hint, mask 0 allowed; "walk 2b may grow other letters later" | Mask read only by `mr child` defaults, info lines and kit notes (C' R4: "Only three places"); letters can be grown from a root at later sittings (R1 note, C' §1) | R-Q9 "**The root stays 'first card only'**" (M L22204), with AT21 (no override). AT26 prints "root <n> has now made letters <list>; it makes no other card" (M L22334-22336). AT20: "this root makes only letters <list>, fixed in its words. For a new person, make an ordinary seed …" (M L22696-22701). The mask is also read by T10 ("each mask letter's child, as `chain()` gives it", M L22342), AT27 (M L22684) and step 10's mask checks for AT80's deferred form (M L22428-22430) | CM | Growing letters later conflicts with R-Q9/AT20/AT21/AT26. Under mask 0, T10 as written compares no child |
| C2 mask-vs-card checks become warnings; T20c/T20r stay refusals | The set of mask checks is T4m, T11m and siblings (old L21743-21769) | Master adds mask-dependent rules: T10 (M L22339-22371, a refusal with no override), AT27, step 10 mask checks before AT80 (M L22428), and L22360 "passes the mask checks" | CP | The list of checks to demote is incomplete; T10 needs a rule |
| C3 `mr child --parent` walks card letters; `--letters` any B..P; "mask does not list" refusal removed | The refusal is a fold I usage line (`child.rs:106-110`) | J2 rewrote that refusal as **AT20** with a way out that encodes R-Q9 (M L22693-22701; `child.rs:125-126` "AT20"; tests `fj2_*`). AT27 keys "replaced on this card" on the root's mask letters (M L22678-22691) | CM | Removing it deletes a J2 owner-ruled text and its rows |
| C4 keep `mr root` (coins, dice, pills) | `mr root` exists | Identical on master | SH | — |
| C5 every sitting's notes re-print the full index line ("named on the plate" / "added <date>") | Later sittings grow new letters from the root | Root makes letters at its first card only (AT21, AT26). The "root … made letters …" lines are master's **input**: `--root-letters` help (M L22255-22261), AT87c (M L22279-22291), AT26b (M L22295-22303), AT28 (M L22613-22617), the rehearsal line (M L22659-22666) and the journal setup page (M L24158-24160) | CM | An "added <date>" letter contradicts "it makes no other card", and it changes the text those rules tell users to copy |
| C6 words 1-2 layout as reading aid only | — | — | SH | — |
| R3 revised: grown window 270,028 + 4096·coin; one reserved range | No root chain uses the window after the merge | §1a is unchanged (M L10724-10727). Master's T10 and the J2/J3 root texts derive the old root chain in that window via `chain()` | SH | T10 and every `mr child --check` text (AT28, AT29, rehearsal) must be restated on walk 2b |
| R2 keep "root" | ~800 lines of renames saved | Uses of "root" grew 912 → 1412 (`grep -ciw root`) | SH | The saving is larger |
| R4 letter A: warn both ways | T4 is the only A rule | AT47's letters step "skips A when the root line's conditions … hold, since a root's mask holds only B … P" (M L23729-23735) | SH | One more A-dependent text |
| R5 Q14 closed | — | — | SH | — |
| R6 Guided heirs grown from a root | Heirs are grown at the first card | First card: unchanged. An heir added later must be an ordinary seed via `--addendum-to` (AT20 text; AT21 option (1)) or a new root's child on a room successor that replaces every root-made seat (AT21 option (2), AT22, M L22214-22240) | SH | A later heir can never be the original root's child |

Counts: SH 45, CP 4 (D4 detail, Q4, Q6, C2), CM 5 (D3, IDEA walk 2b, C1, C3, C5).

## 2. Master rules the W-14 rulings never considered

1. **R-Q9 "root first card only"**: AT21 (`--addendum-to` with `--root -` refused, no override; M L22204-22213), AT22 (new root only at a successor replacing every root-made seat; M L22214-22240, L22572 ff.), T25/AT23/AT24 `--root-first-card` attestation (M L22308-22332), and AT26 "it makes no other card" (M L22333-22337).
2. **R-Q3**: an addendum's new seats are ordinary seeds with their own ms1 plate (M L20454-20457). Later-card kit sheets list only new or changed seats' plates (M L21895-21900).
3. **Fresh letters AT15/AT16/AT17** (M L21506-21560): a letter is never reused within a chain while its plates are kept, retired seats included. AT17 refuses when none is free. This bounds walk 2b's per-letter identity and the Refugium-wide letter allocation (wire §1.5).
4. **T10** (M L22339-22371): refuses a root whose `chain()` children (mask letters) are on any given card or `--sibling-keys`. It is defined over the derivation and mask that R1/C' replace.
5. **AT20** (M L22693-22701) and **AT27** (M L22678-22691): `mr child`'s mask refusal with its ordinary-seed way out, and "replaced on this card" on successors and addenda.
6. **`--root-letters` / root-made seats / AT87c / AT26b** (M L22247-22303): on later cards, root parentage is typed input copied from kit-note lines. Seat-seed parents (D3, R6 Advanced) have no equivalent.
7. **T21 move check AT28, AT29, the successor rehearsal line** (M L22605-22676): all run `mr child --check` once per root plate.
8. **T12/AT31** later cards keep fingerprints (M L22703-22708). This aligns with Q6.
9. **J3 compromised seeds and O26** (M L23053-23073): every BIP-85 child of a compromised seed is compromised, and every seed made after a theft must be new entropy. `mr lost-or-stolen` names seats by letter, hot entry and `root` only (M L23129-23160). On a card whose heirs were grown from a seat seed (D3; R6 Advanced), stealing the parent's plate or signer compromises the grown seats too. That card records no parentage, so the triage's "an urgent successor replacing that seat" (threat table, M L23035-23036) leaves the grown children out.
10. **Threat table, root plate row** (M L23040): an urgent successor replacing every root-made seat, with ordinary seeds or a new root.
11. **Chain limits**: 8 shapes per chain (AT18, M L22714-22762); room reserved at the first card. An addendum has no bundle list, `--horizon`/`--room` conflict with it, and its horizon equals the parent's (M L20589-20609).
12. **Fold J identity**: a successor's set id covers `pred_digest`, and the digest covers the horizon field (M L11234-11241). See Q4.
13. **AT47 letters step** (M L23725-23745) skips A for the root line, and it takes every new seat's letter as the lowest fresh one. It hands out letters with no notion of grown children.
14. **The journal** (M L21869-21890, L24151-24176) is fixed text, with "root made letters LIST" on its setup page.
15. **Role-keyed fold J texts**: AT22, AT29, AT52, AT72, AT73 and the rehearsal line key on `creator`/`cosigner`/`heir` (Q8's new tokens are not covered).
16. **mr-codec API** (`design/SPEC_mr_codec_api.md`): `create`, `verify`, `export` and `address` moved into `mr_codec::app` (e.g. `crates/mr-cli/src/create/rootrun.rs` → `crates/mr-codec/src/app/create/rootrun.rs`). `child` and `root` are not API calls (`child.rs`, `root.rs` stay in mr-cli). Secrets come via `Io`/request fields, and `heir_file` is refused through the library. This bears on Q2 (file I/O for secrets), C4 (Sitting reuse) and Q6 (a GUI Grow screen calling the same function).

## 3. Not checked

- The GUI repo (`refugium-wallet`) and the toolkit at their current heads: out of scope.
- `design/FOLLOWUPS.md` on master was grepped only for "W-14", "grown" and "cold seat". The hits are unrelated (E51 item 14, PR 70/71 md1 routes).
- The controller's design r0 (`DESIGN_w14_refugium_roles_seeds.md`, bae22626) was not read.
