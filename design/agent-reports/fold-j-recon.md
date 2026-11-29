# Fold J recon: starting position

Recon only (Sonnet 5.5, high), 2026-10-12, worktree `mr-fold-j` at 779c1384. Read-only; nothing committed. Citations are `file:line` in that worktree (`FU` = `design/FOLLOWUPS.md`, `SPEC` = `design/SPEC_refugium_mr1.md`, `DRAFT` = `design/DRAFT_refugium_rotation.md`, `PROC` = `design/PROCEDURES_refugium_root_mode.md`, `PLAN-I` = `design/IMPLEMENTATION_PLAN_mr_fold_I.md`).

**Not readable from this worktree:** `handoffs/seed-set-card/fold-I-binary-B6.md` (its §8 is the 98-id table that FU:2173 says places every out-of-scope id by topic), `decisions.md` item 2, and the F3 owner calls and §2.5/§3.6/§3.7. They live in the shared project folder (`/mnt/project-files/...` does not exist here). Everything below that cites F3, T9, T10, T12, T21 or "waypoint" is therefore second-hand through FOLLOWUPS and the spec.

## 1. Scope as recorded

| slug | status | gist | file:line |
|---|---|---|---|
| `mr-fold-j-rotation-loss` | `open`, tier `v0.2` | The one entry that defines fold J. Seven topic lines (see below). Cut from fold I by the owner's 2026-10-07 15:54 UTC ruling ("Let's separate key rotation and new seeds from backup work. Our iterations are all about lost or stolen plates and that's a much harder problem that we don't have to tackle now."). "Fold J's own spec PR." | FU:2171-2185 |
| `mr-fold-i-root-mode` | `resolved` | Companion; lists `mr-fold-j-rotation-loss` | FU:2128, 2157 |
| `mr-fold-i-deferred-minors` | open (Minors and Nits) | Fold I's F4-B6 and P2-P6 Minors/Nits; "none changes a rule". Several mention fold J topics (J11, "first card only", two-root branches) but they are fold I review residue, not fold J scope. | FU:2187-2209 |
| `mr-root-kofn-shares` | `open`, `cross-repo` (target v0.2) | No share placement rule for a root plate; waits on ms1 K-of-N. Adjacent to root-plate loss, not owned by J. | FU:2286-2294 |
| `mr-root-non-english` | `deferred` (Brian 2026-10-11) | Roots English-only (language `0'`). Relevant only if new roots/seeds later reopen languages. | FU:2268-2275 |
| `mr-batch-1` | `open` (plan unblock PR #85 offered) | Shape summary, shape-0 notices, root lint, no-role row, `--compromised` on later shape. Touches shapes, not J scope. | FU:2323-2336 |
| `mr-address-compromised-shape-seats` | `owed-to-build` (batch 1 item 5) | `address --compromised` on shape k>=1 names wrong letters. Only existing "compromised" code path J extends. | FU:2338-2346 |

`mr-fold-j-rotation-loss` topic lines, verbatim headings (FU:2176-2182):

1. Key rotation and successor/addendum cards (reserved flags, floor, room, link id; `decisions.md` item 2's mitigations: the "may have addenda" bit and no addendum address until every kit holds it); whether an addendum may take a root.
2. New seeds after the first card; a new or the same root on a later card (F3 owner calls 2 and 3); second seed sets from a root; letters shared or reused across cards and sets (F3 §2.5, T9).
3. Moves that change keys or seeds; the move order's root clauses (T21); the later-card fingerprints note (T12).
4. Replacing a stolen or departed seat; the heir check on a replacement plate; renumbering across cards.
5. Lost or stolen seed plates; a creator's stolen signer.
6. Lost or stolen root plate: the compromised-seed definition, the waypoint, the sweep, the lost-plate route (F3 §3.6 to §3.7).
7. The `--root-first-card` attestation (F3 owner call 4) and T10. Residual risk of "first card only": nothing in `mr` refuses a root given again; a departed or stolen holder's letter could be re-minted to a new person with exit 0, and a second set could share seeds with the first. Until fold J the kit notes and the report line "root <n> makes no other card" carry this.

FU:2174 names the spec homes: SPEC §3 (reserved successor/addendum flags), §5c *Root mode* ("first card only" label clause), §9.

Other roadmap entries (not FOLLOWUPS slugs): SPEC §9 Q28 "Successor mode is a must-have before v1.0" (SPEC:27821-27827, 28113-28115); Q30 ground seat tag, "later separate spec", mandatory list (SPEC:27835-27840, 28122); Q48 plate-to-keyless-card tie "deferred to a later card version" (SPEC:28087-28103). HANDOFF §6.2 (coordinator): Brian 2026-10-12 "prepare for fold J"; brainstorm with Brian first, then Sonnet-proof spec.

Entries grepped and found NOT to be fold J: the many `superseded-by-fold-H` seat-advice entries (FU:1991-2045, 2057), `--retire-child`/hot-device entries (pre-existing machinery, see section 3).

## 2. DRAFT_refugium_rotation.md

File is 1442 lines, last edited 2026-10-04 (`git log`: b6d9970e, Q40 stub ruling). It was split out of the spec 2026-09-28 (DRAFT:1-30) after new Importants in every review round r9-r17. Its own banner: "OPEN DESIGN, not part of mr1 v1"; "must land before mr1 v1.0 (SPEC §9 Q28)". Whole file is pre-fold-I (before the seed-letter fold removed the key check, before shapes, root mode and the 8-flag regroup).

| section (DRAFT line) | proposes | stale against current spec? |
|---|---|---|
| Banner + r17 open findings I1, I2, M1-M4, N1-N3 (1-58) | Unfolded findings on the retirement rule (verify --seeds per bundle, migration exception, "old key check" marking, deposit trigger). | Stale in framing: "one card per key set" is now per seed set (SPEC:12365); I1/M2 lean on `verify --seeds` and key-check semantics that the seed-letter fold removed (SPEC:78-84). |
| How v1 leaves room (61-73) | Flag order unchanged; successor fields "between the horizon field and U"; set id keeps successor flag as 0 bit; chains `c = 2(S e + s)` is b=0 case. | Stale. Header is now 8 card flags + shape blocks (SPEC:10265-10272); U lives in each shape block field (f) (SPEC:10285-10288); set id is `SHA-256("mr1/set" ‖ B)` over all shapes (SPEC:10336-10342); chain is `c = 2·(S_total·e + σ)` (SPEC:12470-12474). No place is defined for successor fields. |
| §2 accepted predecessor stub (75-155) | Successor with a new template carries a 32-bit accepted stub; stub mismatch downgrade via "card's key check" or `--supersedes`; `--accept-stub*`, `--drop-accepted-stub`. | Stale. Key check no longer exists (SPEC:82-84). Stubs are now per shape, a plate carries 1-255 stubs, check passes any shape's stub (SPEC:10345-10350). Draft itself flags the keyed-card cases as "not yet re-read" against Q40 (DRAFT:130-136). Template-id stub pin (Q19) still holds and J depends on it (SPEC:10187; DRAFT:137-146). |
| §3 successor fields, floor, set id (156-305) | b varint, 64-bit predecessor id, stub flag/accepted stub; horizon floor flag (5 bits); set id preimage with b and predecessor id; digest; "set id names a set, not an engraving"; in-place re-engraving by horizon/stub/marks changes. | Stale in layout and preimages (shape blocks, new digest `SHA-256("mr1/card"…)` SPEC:10342-10344). Concepts (floor, outside-set-id fields, re-engraving in place) partly survive; the floor flag is still reserved at SPEC:10496-10500. |
| §4 one live set per key set, lineages (307-327) | Lineage = chain of supersedes; exactly one live; two lineages sharing a key refused. | Stale: v1 rule is "one card per seed set", exceptions (successor, addendum) not defined (SPEC:12365-12369; "addendum cards are fold J's"). |
| §5 chain base b (329-378) | `c = b + 2(S e + s)`; b = smallest even above predecessor's highest chain; epoch-less successor vectors. | Stale: formula is now `c = 2·(S_total·e + σ)` with room slots (SPEC:12470-12476); last epoch ⌊2²⁸/S_total⌋-1. Draft uses 2²⁹ and S, not S_total. Disjointness arithmetic must be redone. |
| §5b sizes of rotation fields (380-394) | 71-102 bits successor fields, 32 bits stub, 4 flag bits. | Stale (8 flags; key check gone). |
| §5d successor sets and rotation (396-855): rotation in place vs disjoint-chain successor; stub rule; "chains stay disjoint"; **retirement rule** (steps 1-3, `--kits-updated`, "old key check" marking); heir's scan; stale-predecessor kit. | The core design. | Partly survives as ideas; mechanics stale. In particular "rotation in place: only keys changed, each new key at its old key's origin path" conflicts with the current path=seat convention: new seeds with the same letters at the same paths give a card **byte-identical** to the old one (SPEC:12379-12386); v1's answer is "a new round for every seat" (SPEC:12376-12378, 10773-10779). The draft's `export --seeds` selection by key check is gone. |
| §6 floor gate and supersede guardrails (857-966) | `member`/`address` refuse beyond the floor's e_hi until `--kits-updated <digest>`; unengraved-sets text; `upgrade` + md1 copies. | Concept intact; needs per-shape e_hi and the new digest. |
| §7 tool options (968-1183) | `create --supersedes`, `--accept-stub`, `--drop-accepted-stub`, `--kits-updated`; sibling check text. | Stale: `create` synopsis now has `--shapes`, `--room`, `--root`, `--root-label-set-id` (SPEC:21672); sibling/collision rules changed. |
| §7a migration during rotation (1185-1205) | Migrate each member before its own earliest opening; per-UTXO deadlines. | Largely generic and likely still valid; spec's §7a already carries it (SPEC:26830 on). |
| Open questions moved from SPEC §9: Q1, Q19, Q21, Q23 (1207-1266) | Layout, stub form, successor details defaults, horizon floor. | Q1 closed with different layout; Q19 pin stands; Q21 and Q23 defaults stale with the key check and stub model. |
| History (1268-1442) | Spec status block for the bundle to r16 folds. | History only. |

**Not in the draft at all:** shapes/room, root mode, letter mask, addendum cards, new seeds, replacing seats, lost or stolen plates and signers, a stolen root. The draft covers one topic of seven (the first half of FU topic 1 and part of 3).

## 3. Spec hooks

**Reserved bits and wire (fold J must honour or change):**

- Card flag order: SPEC:10265-10266 `card flags 8 bits: horizon, successor(0), addendum(0), shape-table, bundle, path-convention, rounds, seat=letter`. All 8 bits are assigned; a "may have addenda" bit (FU:2176) has no free position and is not in the spec (the spec has an *addendum* flag, not a *may-have-addenda* flag; whether they are the same bit is open, Q3). Code: `crates/mr-codec/src/header.rs:75-79` (`SUCCESSOR`=1, `ADDENDUM`=2), refusals at `header.rs:1096-1118`, text `header.rs:112` and `error.rs:3207-3211`.
- Horizon floor flag: SPEC:10496-10500 "the **floor flag** (the bit after the horizon, present only when the horizon flag is set…). Each **must be 0** in this version, and `create` and `upgrade` always write 0."
- Version rule: SPEC:10500-10503 "**A later version that defines either flag writes a new version value** (r18 M1): a v1 decoder refuses that card as an unknown version before reading any flag". And SPEC:10505-10507 "The fields such a flag would introduce are defined only by the later version, **in an order that version defines**".
- Version stays 0 for fold I: SPEC:10275-10283 `"Keep 0"`; "No pre-release card exists outside the signet test set… The signet test cards are re-made".
- Canonical rule 1: SPEC:10307-10309 "1 successor, addendum or floor flag set" refused at decode (`fi_card_canon_1_successor_addendum_floor_refused`, PLAN-I:508; `m4_hdr_reserved_successor_flag`, PLAN-I:549).
- Frozen per version: SPEC:10948-10975 (Versioning) lists "the two reserved presence flags, which must be 0" and the chain formula among things frozen per `mr` version.
- Room: SPEC:10243-10244 "Slots in [Σ S_k, S_total) are **room** for fold J (`create` reserves 16 by default, *default*; `upgrade` 0; `--room n`)"; SPEC:12475 "are room, reserved for fold J"; SPEC:12481-12484 "The slot table is fixed for the life of the set… A new slot needs a new set… (A successor on the same accounts is deferred to `design/DRAFT_refugium_rotation.md`.)". Code: `create.rs:77`, `upgrade.rs:36` doc comments say "(fold J)" and are `clap` help text, so `mr create --help` and `mr upgrade --help` name fold J today (manual lockstep applies).
- Bundle list is fixed for a set's life: SPEC:27818-27820 "naming a card or account made later costs a move of the whole set to new rounds (§4, §7a)". This is what the "may have addenda" bit and deposit gate were meant to relieve (FU:2176).
- Stub pin: SPEC:10187-10188 "the deferred design that keeps plates across cards (`design/DRAFT_refugium_rotation.md`) relies on the template-id form"; SPEC:28104-28106 "A plate-side value reopens Q19's pinned template-id stub and `design/DRAFT_refugium_rotation.md`'s reliance on it".

**Admission and deferral text:**

- SPEC:12365-12369 `P: **One mr1 card per seed set** (fold I… addendum cards are fold J's). The harm is funds nobody can recover: a second set on keys already backed up tempts the user to skip engraving its card, and an heir holding the plates then never learns that set exists`.
- SPEC:12370-12375 "A card is fixed for the life of its set: a change to **any card byte, or any key**… makes a **new set**, and `create` refuses a new set on keys that another set uses".
- SPEC:12441-12442 "Re-engraving a live set in place and successor cards on the same keys are deferred to `design/DRAFT_refugium_rotation.md`".
- SPEC:19433-19442 §5d (deferred): "a v1 card with the reserved successor or floor flag set is refused at decode as malformed (§3). Successor mode is a must-have before v1.0 (§9 Q28)."
- SPEC:74 "addendum cards are fold J's"; SPEC:13661-13666 "later cards follow today's rules; root-made seeds are ordinary seeds given by their words or keys; anything about rotation, replacement or loss is fold J".
- SPEC:14400-14401 "Fold I's earlier drafts' T1, T4b, T9, T10, T11, T12, T15, T18, T19 and T21 are not in this spec (version 0 stays; their topics are fold J's or the rules above)".

**Refusals/texts that point at the deferral (all will need rewording when J lands):**

- "first card only" label clause: SPEC:14092-14097 "never give it to `create` after its first card's sitting. That last clause keeps the 'first card only' instruction… (a plain instruction; its residual risk is fold J's; the interim answer to the parked same-root question)". Owner note: SPEC:9079 `"first card only" is a label clause, not a check (fold J)`.
- Root-plate note: SPEC:18996-18998 "anything later is a later version of `mr`'s".
- Restore-from-root-plate: SPEC:19047-19048 "(a stolen signer is not this route: a later version of `mr`)"; SPEC:19116 "Rotation, replacement and loss are a later version of `mr`'s"; SPEC:19283-19284 "New seeds and a new seed set are a later version of `mr`'s: this release has no designed route for that new backup" (lost root passphrase); SPEC:19290-19291 "a move to a new seed set is a later version of `mr`'s" (seed with own passphrase).
- J11 line: SPEC:21977-21978 "a stolen signer is fold J's".
- Printed copies: `crates/mr-codec/src/root_procedures.in:504, 552, 620, 772, 780` (the `mr --help` procedures) carry the "later version of `mr`'s" wording; `PROC` carries "fold J" at 647, 700-701, 769, 951, 959. The toolkit manual `45-mr.md` mirrors `mr --help`.
- Report line "root <n> makes no other card": FU:2182.

**Existing machinery J builds on (pre-existing, not new):**

- "Moving to a new set" (r18 I2): SPEC:26927 on and SPEC:12388-12416 "Order of a move"; new rounds for every seat (SPEC:12376-12378; key round `r`, SPEC:10773-10779). This is the v1 substitute for rotation.
- Hot device lost/stolen: SPEC:27108 on (`--compromised`, `--retire-child`, `--hot-on`, retired-index rule); the only lost/stolen route that exists. Rule that a compromised card is retired: SPEC:27160.
- Replacing a seed: SPEC:12399-12403 (replaced seed's ms1 plate kept; a new seed reusing its letter puts two seeds of one letter in those kits, which `create` warns of).

## 4. Left by fold I

- **Wire placeholders in the build:** successor/addendum/floor flags exist and are refused (above); room 16/0 written (PLAN-I:278-280, D8); `upgrade --room` (FU:2259 `mr-upgrade-room-text`, closed in spec). A fold J layout change is a wire change: every card, set id and digest changes again unless J keeps version 0 and the same layout (Q3).
- **Signet test cards:** re-made once already for fold I (FU:2134 item (1) and the Status line at FU:2159, owner 2026-10-11, five m15 cards, set ids listed there; Mk5 A/B wallets re-registered). A J wire change repeats that.
- **Root "first card only":** by design only an instruction (FU:2182; SPEC:9079, 14092-14097). Nothing in `mr` refuses a root given again at a later `create`; `--root-first-card` attestation and T10 were dropped to J.
- **Later cards:** SPEC:13661-13666 and the later-card line (SPEC:21938). Root-made seeds on later cards are ordinary seeds; `--root` on a later card is only a default/instruction, not a refusal (coordinator memory: "later cards take no --root" was a summary default, "later-card new-letter minting = owner call (default no)").
- **No route for a new backup** after a lost root passphrase or a lost root plate (SPEC:19283-19284; PROC:951-952), nor to move a root-made card's coins to a new seed set (SPEC:19290-19291).
- **Stolen signer / lost signer** (PROC:700-701; SPEC:19047-19048, 21977-21978): J11 covers lost or broken only.
- **Dropped fold I texts:** T1, T4b, T9, T10, T11, T12, T15, T18, T19, T21 (SPEC:14400-14401). Meaning, as far as the sources say: T9 letters shared/reused across cards, T10 first-card attestation, T12 later-card fingerprints note, T21 move-order root clauses (FU:2177-2178, 2182). T1/T4b/T11/T15/T18/T19 have no recorded topic in this worktree.
- **Procedures doc** has no J-only sections; the "fold J" mentions are the pointers above. Its deferred Minors (JP2-6..JP5-7) are in FU:2189 and `PROC` end matter; none gates J.
- **Plan inheritance:** PLAN-I has no fold J item. Its decode fuzz and oracle lists name the old successor bit position (PLAN-I:1268 RB5-M3; FU:2200 RB5-M3), so a flag-position change touches `m4_props.rs:61-70`.
- **Process note recorded in coordinator memory:** reviewer deferrals of owner-requested features were once dropped; J must be recorded in FOLLOWUPS (done: `mr-fold-j-rotation-loss`).

## 5. Open questions for Brian

Blockers are marked **[BLOCKS ALL]** (nothing else can be specified until answered) or **[BLOCKS x]**.

1. **[BLOCKS ALL] One fold J or several?** The sources group seven topics (section 1) and the owner called lost/stolen plates "a much harder problem" (FU:2173). Options the sources name: a single fold J spec PR with an own plan (FU:2174 "fold J's own spec PR"; HANDOFF §6.2), versus the topic lines as separable pieces (successor/addenda wire; new seeds and roots; replace/loss procedures). Also: "one PR per fold" is the standing rule (RULES.md), so splitting means naming J1, J2, ….
2. **[BLOCKS ALL] One mechanism or two for "change after the first card": successor (chain base b, draft §5d), addendum (named parent, free slots in the room), or both?** FU:2176 says addenda are "designed with successor mode" (coordinator memory, 2026-10-07 04:28 UTC "1, 2, and 4"). The draft's two successor forms (in place, disjoint chains) and the v1 "Moving to a new set" interim (new rounds for every seat) are the options on file. An addendum on room slots keeps the parent's chain family; a successor needs a chain base b above the predecessor's highest chain (DRAFT:615-631), now with S_total. Unanswered in the sources: whether the addendum card has its own set id and digest and how the heir finds it.
3. **[BLOCKS wire] Version value and flag budget.** Options named: keep version 0 (fold I's "Keep 0" reasoning: no real cards exist; re-make the signet cards again) or write a new version (SPEC:10500-10503 says a later version that defines the flags writes a new version value; Q48 also waits on "a later card version"). Separate sub-question: the 8 card-flag bits are all assigned, so a distinct "may have addenda" bit (FU:2176) needs a regroup or a field inside a flagged section. Is the "may have addenda" bit the existing `addendum(0)` flag or a third bit?
4. **[BLOCKS successor] Does "rotation in place" survive the path=seat convention?** New keys at the old paths give a byte-identical card (SPEC:12379-12386); v1 answers with a new round per seat. Options on file: draft's rotation in place (needs a different identity story), disjoint-chain successor, or "new rounds" only. The retirement rule, `--kits-updated`, horizon floor and `--supersedes`/`--accept-stub*` family (DRAFT:632-760) are all downstream; the floor flag is a reserved bit (SPEC:10496) so keeping or dropping it is a wire choice.
5. **[BLOCKS addenda] What an addendum may add and how it is gated.** Sources name: names its parent set id; "may have addenda" bit; no addendum address until every kit holds it (typed confirmation precedent: draft `--kits-updated`, DRAFT:857-960, "a typed confirmation, not a check"); free slot numbers; whether an addendum may take a root (FU:2176). Not named: a new shape only, or new seats too (the seat list is shared and fixed per card, SPEC:10236-10238); interplay with the fixed bundle list (SPEC:27818).
6. **[BLOCKS loss track] Threat model and guarantee for lost or stolen plates.** FU:2180-2181 lists seed plates, a creator's stolen signer, and the root plate with "the compromised-seed definition, the waypoint, the sweep, the lost-plate route (F3 §3.6 to §3.7)". Those F3 sections are not in the repo. Existing precedent: hot-device lost/stolen (`--compromised`, `--retire-child`, SPEC:27108) and "Moving to a new set" sweep. Need: which plate classes (ms1 seed plate, mk1 plate, mr1/md1 card copy, root plate, signer) are in scope, and whether a thief with a root plate or a seed plate is assumed to have a passphrase.
7. **[BLOCKS new-seeds track] New seeds and roots on later cards.** Options on file: no `--root` on later cards and no new letters (today's default, SPEC:13661-13666); a new root on a later card; the same root on a later card (F3 owner calls 2 and 3); a second seed set from the same root; letters reused across cards (T9). Constraint from fold I: the root phrase carries a 15-bit letter mask fixed when the root is made (coordinator memory 16:11 ruling; SPEC *Root mode*), and letter A is the root's own, so any later-card letter minting must be reconciled with that. Also whether the `--root-first-card` attestation (F3 owner call 4, T10) is wanted or the label clause stays an instruction.
8. **[BLOCKS replace track] Replacing a seat (stolen or departed holder).** FU:2179: replacement of a stolen or departed seat; heir check on a replacement plate; renumbering across cards. v1 has only "replace the seed and move to a new set" (SPEC:12399-12403) and the hot-device recipe. Question: replace-in-place (same card, a bumped round for that seat) versus always a new set; and whether the SPEC:14400 T-item topics (T9, T12, T21) come back in some form.
9. **[BLOCKS loss track] Stolen or lost root plate and "compromised seed" definition.** Owner note: one root plate spends everything it made (SPEC:9078 "one plate spends everything it made"). What `mr` does for a root whose plate is gone but signers work, and for a stolen root plate, is entirely open; the root plate carries no label saying what it is (SPEC:14078-14090 neutral label ruling), so the "lost-plate route" cannot rely on telling the thief's plate apart.
10. **No route today after a lost root passphrase** ("make a new backup before a signer fails… no designed route", SPEC:19283-19284). Does fold J supply that route (it overlaps Q7: new seed set from existing signers) or stay out? Not blocking.
11. **Admission rules.** The "one card per seed set" refusal (P) and the sibling check (SPEC:12365-12375; draft §4 lineage rules) need exceptions for successors and addenda; "two lineages that share a key are refused" (DRAFT:324-326) is on file. Follows Q2.
12. **Per-shape stubs, accepted predecessor stub, digest and horizon floor.** The draft's single accepted stub (DRAFT:90-130) meets fold I's per-shape stub set (SPEC:10345-10350). Q19 template-id pin holds. Follows Q2 and Q4.
13. **Room.** Is 16 reserved slots (SPEC:10243-10244) the right size, and what happens at exhaustion (successor, per the draft)? Follows Q2.
14. **Texts to retire in the same fold.** The "later version of `mr`'s" and "fold J" lines in section 3 (spec, `root_procedures.in`, `PROC`, `create`/`upgrade --help`, toolkit manual `45-mr.md`) change wording together; `PROC` is "frozen at P6". Needs a rule for when the pointers change (with the spec PR or with the build). Not blocking.
15. **Ground seat tag (Q30) ordering.** Mandatory before v1.0, "a later separate spec" (SPEC:27835-27840; coordinator memory `refugium-seed-tags-ids`: every rotation must redo the grind). Before, after or inside J? Not blocking, but sequencing matters if the tag touches the card or key rounds.
16. **Access to the shared-folder sources** (`fold-I-binary-B6.md` §8 and §2.5/§3.6/§3.7 equivalents, `decisions.md` item 2, F3 owner calls). The brainstorm needs at least the B6 §8 id table and the "waypoint" definition; the recon could not read them. **[BLOCKS Q6, Q7, Q9 detail]**
17. **Process.** (a) Disposition of the draft's r17 open findings (DRAFT:23-58): fold into J's spec, or retire the draft once J supersedes it. (b) Whether to use UC for the brainstorm (consent needed, per `~/.claude/CLAUDE.md`). (c) The journey walk with Brian on a concrete lost-plate or departed-seat journey (RULES / CLAUDE.md "Walk the journey WITH the user") as part of the brainstorm, since the sources say "nothing is wrong, a step is silent" is the failure class here.

## 6. Dependencies

- **Batch 1 (`mr-batch-1`, PR #85 plan-unblock offered, build not started):** touches shapes, `address --shape`, the no-role row of "When create refuses a root", and the toolkit manual `45-mr.md`; J must be rebased on it and uses the same manual chapter (FU:2323-2336; coordinator `status/mr-batch-1.md`).
- **create-speed (`mr-guard-sweep-speed`, deferred by Brian 2026-10-12):** `create` cost grows with every shape and epoch sweep; successors/addenda add `create` runs and guard sweeps over S_total (FU:1144; `status/mr-create-speed-build.md`). Not a gate for the J spec.
- **Seat/letter grinding tags (Q30):** separate mandatory spec before v1.0 (SPEC:28122); touches key rounds and letters, which J's replacement and rotation rely on.
- **mr-gui (`bg002h/refugium-wallet`):** milestone 2 uses the real `mr` library; a J wire/library change (header flags, version, decode) lands in its decode path. Waits for Brian's go anyway (HANDOFF §6.6).
- **mnemonic-engrave / SeedHammer fork:** F2/F3/F4/F6 wait on `refugium-codes` (A7), which parses the card format; a J wire change should land (or be fixed) before those start (HANDOFF §6.7; coordinator memory `refugium-fork-lane-f`).
- **mnemonic-toolkit manual `45-mr.md`:** every `mr` flag or printed-text change updates it in lockstep (CLAUDE.md "Process gates"); J rewrites several printed procedure texts (section 3).
- **mnemonic-secret (ms1):** `mr-root-kofn-shares` waits on ms1 K-of-N (v0.2 across the family); root-plate loss design may want it.
- **Signet test cards and Coldcard registrations:** re-made once for fold I (FU:2134, 2159); a J wire change repeats it (owner's job).
