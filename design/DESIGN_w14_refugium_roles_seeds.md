# W-14 joint design: people, roles, seeds, refuges and timelocks (mr + mr-gui)

Status: **draft r6**, for the final review. Nothing here is spec text yet; it is the input
to one mr spec PR and one mr-gui spec PR, then two side-by-side plans (Sonnet implements).
Author: Opus (r0-r4), Fable (r5, r6), 2026-10-27. r5 folded the owner's rulings on review
r1 (RF L223: MD38-MD45 as `design/agent-reports/w14-r1-decisions.md` (ee4189b1)
recommends, with its 13 text fixes), review r1's surviving findings and the builder
re-check r4's non-OK rows. r6 folds RF L228 ("All recs accepted" on
`design/agent-reports/w14-r5-decisions.md` (1d58dbe4)): MD46 (d), MD47 (b), MD48 (a),
MD49 (a) and its text fixes TX1-TX13, which close the builder re-check r5's non-OK rows
(§0's r6 map). Five rulings amend earlier ones (MD40: D4's fallback and GUI D13; MD42: the
`--grown` spelling, MD24 (a), MD18 (c); MD43: C5 and L188's "added <date>"; MD44: MD7 (a),
MD19 (a); MD47: MD40 (b)'s option text on a copied `--grown` value): §0 marks each amended
line, and the body carries the amended rule. The lens Minors and Nits are filed, not folded
(`design/FOLLOWUPS.md` `w14-design-r1-deferred-minors`). No point is pending (§9). No
ruling is reopened.

**MD4, MD32 and 4.21** (§6.8): aiming the first birthday's early edge moves later gifts'
early edges earlier (about 18 days a year) and their late edges later (about 18 days a
year), so from the second gift on the birthday falls inside the printed range; later gifts
print "estimated to open between <early> and <late> (block <H>): the birthday falls in this
range", the first "… (block <H>): likely after the birthday" (MD32 (a), 4.21 (a)).

## Bases (read this first)

Every "spec Ln" and every code cite below is read from these bases, not from the working
branch:

| Thing | Base | Note |
|---|---|---|
| mr spec, TRACE, FOLLOWUPS, code | mnemonic-refugium **origin/master 6b210222** (2026-10-25); spec 33,468 lines, TRACE 13,912 (`wc -l design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md`) | The working branch `claude/project-thread-91j40f` (32965805) forks from master at f46cd7d8 (2026-10-11) and is **768 commits behind** (`git log --oneline claude/project-thread-91j40f..origin/master \| wc -l`); its spec has 28,145 lines and predates fold J. Every W-14 Fable report cites the branch, so **none of their spec line numbers holds on master** (root mode sits about +983 lines later, and fold J's §5d–§5f exist only on master). The spec PR branches from master. |
| `mr` runs | installed `mr 0.1.0-dev (922027fe)`; built from this branch, `mr 0.1.0-dev (b79a7883)` (`CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-regtest-probe/target cargo build --locked -p mr-cli`, debug profile, never `--release`) | 922027fe is an ancestor of origin/master; only a33c4ddf ("tip warning names its unit (days)") touched `crates/` after it. r0-r2's pasted outputs are from 922027fe (builder r2 row 1.23: identical to the branch build); r3's new runs (§4.4, §5.2) are from 0a61cef5; r4's (§4.4, §4.8, §5.2) and r5's (§2.2, §4.8, §4.9) are from b79a7883, whose `crates/` equal 0a61cef5's (the commits between touch only `design/`), and `childcheck.sh`'s demo prints byte-identical output with all three (md5 `03b104fd71d9c28a3164697a85c9c333`); r6's (§2.2) are from `mr 0.1.0-dev (1d58dbe4)` (`CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-fold-r6-target`), whose `crates/` equal b79a7883's (`git diff --stat b79a7883 1d58dbe4 -- crates` prints nothing). |
| mr-gui spec and code | refugium-wallet **main f081c7b** (= origin/main); GUI spec 7,438 lines ("GUI Ln") | Pins mr-codec at eddde265 (`Cargo.toml:45`). |
| Toolkit | mnemonic-toolkit **origin/master 4091d6f8** | The local checkout's `master` is 905cb905 (2026-09-26), stale; read via `git archive origin/master`. |
| Rulings | `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md`, 229 lines, read 2026-10-27 by fold r6 ("RF Ln") | Binding; later lines supersede earlier ones. L1-L211 are byte-identical to the r3 read (`head -211 \| sha256sum` gives 293fe5cd2ad9). L181, L182, L208, L209, L211-L215, L218-L222 and L224-L227 are status lines and rule nothing (L221 records the owner's choice of fold r5's author, L222 the r1 decision memo's commit, L226 the owner's choice of fold r6's author and of the final reviewer, L227 the r5 memo's commit); L217 is a status line that also records the coordinator's decision on builder r3 row 5.4, told to the owner: a `--shapes` `fixed` line with a value is refused (§5.2, §6.6). L210 rules r2's open points, L216 r3's, L223 review r1's and L228 the r5 memo's; L229 rules the W-14 spec PR's form, not this note (§0). |
| This file's branch | `design/w14-roles-seeds`, from origin/master 6b210222 | `git diff --stat origin/master HEAD -- design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md crates` prints nothing: every spec, TRACE and code cite reads the same on this branch. |
| Fold J's rules | master spec §5d-§5f; `design/DESIGN_fold_J.md` | The W-14 rulings were made on reports read at f46cd7d8, before fold J. Where they amend fold J (R-Q3, R-Q9, AT20, AT21, AT26, T10, T25), §4.8 states the new text; where they meet fold J's theft rules (O26, the threat table, `mr lost-or-stolen`, AT47), §4.9. |

Machine checks run for this design live in **`design/w14-tools/`** on this branch; each
script's header says what it does and how to run it, always from the repository root:
`grown2b.py` (walk 2b vectors, pure Python: PBKDF2, HMAC-SHA512, secp256k1, with
`maskcheck.py`; it reproduces the spec's published first-link chain values, §4.3),
`giftband.py` (the gift ranges, §6.8), `mrc.sh` (`mr create` on regtest with the regtest
probe's test keys and seeds), `childcheck.sh` (`mr child --check` on the root-mode cards of
`crates/mr-cli/tests/fj2_base/runs.json`, §4.4), `counts.py` (every count of §8.8 and §2.2's,
run by `bash` from the repository root), `sites.py` (every spec line the texts W-14
changes appear on, against §8.6's and §8.11's rows) and `rootletters.py` (every site the
per-root `--root-letters` reaches, §8.11). The `mr`/`mnemonic` runs are pasted where they
are used. Commands marked **(proposed)** do not run today.

---

## 0. Ruling trace

Every ruling or fixed input in RF L44–L229 → the section that carries it. "Process" lines
bind the review, not the design. A ruling that a later line supersedes or amends is marked
so; the design follows the later line.

| RF line | Ruling (short) | Carried in |
|---|---|---|
| L47 | people → roles → keys → seeds; seeds independent or dependent (BIP-85); co-signers independent; heirs usually BIP-85 from the creator (creator backs up; may hand a preloaded locked device); executor either | §2.1, §2.3 (the locked-device handover) |
| L51-53 | creator fills @i placeholders from own seed by iterative BIP-85; hot wallet derived from the creator's seed; a person may have several refugiums (hot, ZenHODL) | §2.3, §4, §5.1 |
| L54-56 | users need help choosing people, roles, independent seeds, shapes, after() vs older(); GUI makes epoch deltas clear and visual | §7.2, §7.6, §7.7 (choosing help) |
| L57-59 | older(): wait picked by picking the wallet (ladder); after(): round spans (2y, 5y) or life dates | §6.1, §7.6 |
| L60 | age-based refugium FIXED or converts to ETERNAL, user picks | §6.6 (with D6) |
| L61 | prefunded birthday gifts = fixed age-based refugiums, one per year | §6.7, §6.8 |
| L62-63 | revocable gift = creator branch; single-key gift; race concept left out | §6.7 |
| L64, L68, L72-76, L109 | process (Fable, review strategy, UC) | — (process) |
| L65-67 | recon facts (epochs move after() only; scale 2^k on older(); GUI 3 presets) | §6.1, §7.4 |
| L69-71 | no spending condition expires; a revocable gift's creator branch stays spendable after the date | §6.7 (kit line G17) |
| L77-78 | plan mr and mr-gui together | this document; §8.10 |
| L81 | D1 fixed date: keep paying into that epoch; no sweep reminders | §6.6 |
| L82 | D2 life dates past 2038 = heights with an estimated date range | §6.2, §6.8 |
| L83-84 | D3 any seed may be a parent iff each seat letter's parent is unambiguous; no parent letter on the card; full-key match; journal "B was grown from A"; index ranges, not parity (later revised by L177) | §2.4, §2.8, §4.1, §4.6; on later cards per L188 and L205 (§4.8) |
| L85-86 | D4 heirs grown, executor either (warn), gifts grown "giver can take it back", grown co-signer = overridable refusal; auto-detect when the parent is at hand; grown ⇒ same signer. L86's fallback "`--grown @i=P` only when the parent seed is absent" is **amended** by L223: MD40 (b) (a `--grown` value carries only a seat an earlier card seated; a new grown seat's parent is always given) and MD42 (c) (spelled `--grown <L>=<P>`) | §2.3–§2.6 |
| L87-88 | D5 one shared delta; default 1 year; birthday gifts one epoch per birthday; 52,560 allowed with no override; default 65,536 → 52,560 (the D5 check lists L263 among the sites); a functional 4-year delta = fund epochs 4, 8, 12 … | §6.3, §6.7, §7.7, §8.6 (L263) |
| L89-90 | D6 ETERNAL = GUI offers the sweep to the next epoch; FIXED = nobody moves funds; graduation left out | §6.6 |
| L91 | D7 H3 both routes in the kit; Guided = heir's own plate (H2) + regrow line; device-only (H1) Advanced with the loss warning | §4.6, §4.7 |
| L92 | D8 create/current honour a pinned epoch below `--min-lead`, lead shown; GUI Advanced only | §6.5 |
| L93 | TERM: a refugium may be called a "refuge" | §1 |
| L94 | NEW SCOPE (a) help creating the seed with letters and children in mind; (b) show which @i each key fills | §3, §5.4 |
| L95 | D9 executor fallback on single-key gifts is a default, overridable | §6.7 |
| L96 | alone-spend table per person over the regrow closure, in the GUI and every kit | §5.5 |
| L97 | thorough design for both; wire changes allowed (no users) | §8.1 |
| L98 | date band 9.5/10.5 min/block on every printed block-height date | §6.8 |
| L99 | walk 2b: child(P, coin, L) = first 24-word child at index ≥ BASE whose letter is L; adding a seat never moves a child | §4.1 (the property is used on later cards, L188) |
| L100 | Entropia pills: 1024 double-sided pills = 2048 words; mr has no final-word verb; toolkit has `mnemonic final-word` | §3.1, §3.5 |
| L101-103 | SEED HELP: GUI guided flow and CLI help; REVISED: no new mr verb; mr-gui reuses the toolkit's final-word as a library | §3.5, §3.7 |
| L102 | checked: descriptor-mnemonic has no final-word verb | §3.5 (fact) |
| L104 | MULTI-SHAPE: many shapes per Refugium; @i/role/seed table spans them; backup strategy per seed is part of the plan | §5, §7.2 step 3 |
| L105 | TERMS: Refugium (capital) = the whole plan; refuge = one wallet; @i table per refuge under one people/seeds list (amended by Q1, L132) | §1, §5.1 |
| L106-107 | CLARITY RULE; "spending path" adopted | §1, §5.3, §7.5 |
| L108 | @i MAP: per-refuge table Person / Role / Seed / @i / Spending paths; Refugium-wide list above; shape fixes slot roles, GUI pre-fills, creator may reassign | §5.4, §7.2 |
| L110 | controller facts: horizon 5 bits, BASE2 collision, 8 valid 24th words | §6.4, §4.1, §3.1 |
| L113-131 | decision queue Q1-Q19 (recommendations; rulings below) | rows below |
| L132 | Q1 SHARED CARD: refuge = one shape on a K ≤ 8 card chain | §5.1 |
| L133 | Q2 offline Sitting build for word entry now; hardening later; FILE input/output for secrets | §3.6, §7.1, §7.3 |
| L134 | Q3 tiny bip39-only final-word crate split out of the toolkit | §3.5, §8.5 |
| L135 | Q6 extend `mr child --parent`; refuse `--no-fingerprints` on grown cards | §4.4, §2.6 (G9) |
| L136-137, L152, L161 | Q4 probe; RULED horizon 5 → 6 bits (11 … 63); set ids unchanged | §6.2, §6.4 (the sixth bit per MD26 (b): set ids unchanged for every card) |
| L138 | Q5 grown window for coins 0/1 only, refuse others | §4.1 |
| L139 | Q7 GUI composes the Refugium page; mr prints per-refuge @i + alone-spend tables + "one of N" | §5.6 |
| L140 | Q8 add `executor` and `gift` role tokens | §2.2, §2.9 |
| L141 | Q9 default delta 31,536,000 s beside 52,560 blocks | §6.3 |
| L142 | Q10 bundle cap stays 16 | §5.7 |
| L143 | Q11 band in printed dates only; guardrails keep 9/10/11 | §6.8, §6.9 |
| L144 | Q12 one seed at card seat @i shares its key across shapes | §5.7 |
| L145-146 | Q13 word 1 by 7 coin flips = Guided default; draw-until and pick-by-eye in Advanced | §3.1 |
| L147 | Q14 → root architect (closed by R5, L177) | §4.5 |
| L148 | Q15 `--no-plate <L>` in mr; other backup strategies GUI only | §4.7, §7.2 |
| L149 | Q17 refuge names: `name` line per `--shapes` block, kit notes and T14 only | §5.2 |
| L150 | Q18 no high-certainty words; "estimated to open between <early> and <late> (block N)"; gift picker aims the early edge at the birthday, says "likely after the birthday" | §6.8 |
| L151 | Q19 word 24 by 3 coin flips (list order) = Guided default; pick-from-list in Advanced; check the chosen-bit budget | §3.1, §3.2 |
| L153-160 | R1-R7 queue (R1, R7 replaced by C1-C7; R2-R6 confirmed at L177) | rows L171-L177 |
| L162-170 | C' report; decision queue C1-C7 | rows below |
| L171 | C1 C'-0: mask 0 allowed (names no letter); `mr root --letters` must accept none; Sitting build reuses `root_from_draws` | §3.3 |
| L172 | C2 mask-vs-card checks become warnings; full-key match (T20c/T20r) stays a refusal | §4.5 (T10, AT27 and step 10 per MD27) |
| L173 | C3 `mr child` walks card letters when a card is given (mask = 2 info lines); without a card the mask is the default; `--letters` any B..P; "mask does not list" refusal removed | §4.4 (AT20 deleted per MD28 (a)) |
| L174 | C4 keep `mr root` with coins, dice and pills | §3.3 |
| L175 | C5 every sitting's kit notes re-print the full index line ("named on the plate" / "added <date>"); **amended** by L223 (MD43 (b)): a run not given a letter's parent prints that letter with no index and no tag, pointing to the card that grew it | §4.6 |
| L176 | C6 words 1–2 layout printed as a reading aid only; roots made only by `mr root` or the Sitting build | §3.4 |
| L177 | R3 REVISED: grown window = 270,028 + 4096·coin (coins 0/1; mainnet 270,028 … 274,123, test 274,124 … 278,219); one reserved range; R2 keep "root"; R4 letter A warn both ways; R5 Q14 closed; R6 Guided heirs from a root, creator seat-seed parent Advanced | §4.1, §2.7, §2.3 |
| L178-182 | all ruled; design author; review effort XHIGH; r0 and r1 status | — (process) |
| L183 | MD1 (b) keep R-Q9 | **superseded** by L188 (MD1 (a)) |
| L184 | MD block: author's recommendations for MD2, MD5, MD11-MD14, MD16, MD18-MD20, MD24-MD28; panel tests them. **Amended** by L223: MD18 (c)'s `root` operand is dropped and MD24 (a)'s record is keyed by letter (MD42 (c)); MD19 (a)'s shared regrower is narrowed to nothing (MD44 (a): a regrower is a plate, root <n> by its value) | ruled-MD table below, in the MD1 (a) form per L188 |
| L185 | NEW IDEA: nested child seeds (a parent's seed backs a child's seed); interacts with D3/D4, MD23, the alone-spend closure | §2.8 |
| L186 | NESTED Q1 (c): per-heir choice | **superseded** by L191 (no per-heir choice) |
| L187 | controller finding: R-Q9's only stated reason was the mask fixed in the root's words; walk 2b removes it; R-Q3 was practical | §4.8 (fact) |
| L188 | NESTED Q2 (a): a seat added on a later card may be grown from any seed already on the chain (root or person seed) whose seed is present at that sitting; amend R-Q3 and R-Q9; MD1 → (a); AT21/T10/AT26/AT20 rewritten; root-letters texts include added letters; MD2 (b); C5 "added <date>" stands (**amended** by L223, MD43 (b): only the run that grew a letter prints its date); MD23 resolves the same way; MD28 follows MD1 (a) | §4.8 (and §4.4, §4.6, §3.3) |
| L189 | NESTED Q3 (a): no depth limit; walk 2b at every level; root mask on roots only, grown seeds carry none; a root's mask goes stale as letters are added (card and notes govern) | depth **superseded** by L192; the mask facts: §1, §2.8, §3.3 |
| L190 | NESTED Q4: the mask stays on roots only; person seeds carry no mask | §1, §2.8 |
| L191 | NESTED Q5 (2): nesting stays, always transitive (creator backs up all descendants); per-heir choice and family roots dropped | §2.8, §5.5 |
| L192 | NESTED Q3 REVISED: nesting limited to grandchildren (creator → heir → grandchild); deeper deferred (FOLLOWUPS `w14-deep-nesting`, `design/FOLLOWUPS.md` L5240-5245); recovery by the card's seat keys and a level-by-level walk from any plate in hand; notes' index line records "D grown from P" | §2.8 (depth in BIP-85 links: MD29 (a)), §4.4 (one run walks both levels: MD30 (a)), §4.6 (the grown-from line: 5.3 (a), L210) |
| L193 | MD3 (c): executor lag j = GUI choice, default 1 epoch; mr presets j = 1 | §6.7, §7.7 |
| L194 | MD4 (a): aim the first birthday's early edge; later gifts drift earlier; texts stay honest ("likely before" where that holds); ruler shows each band | §6.8 (labels: MD32 (a), L210) |
| L195 | MD6 (a): `fixed` line per `--shapes` block, kit notes only; `mr current` unchanged | §6.6, §5.2 |
| L196 | MD7 (a): Guided creator's own seat seeds grown from the root; **amended** by L223 (MD44 (a)): of the creator's seats that must sign together in one quorum or conjunction, Guided grows only the lowest from the root | §2.3 |
| L197 | MD8 (a): Guided seed making = mr-gui offline Sitting build; on the signer = Advanced | §3.1, §7.3 |
| L198 | MD9 (a): gift = heir's "spends today" refusal, not "every seat"; executor = no heir checks | §2.2 |
| L199 | MD10 (a): keep `helper` beside `executor` | §2.2 |
| L200 | MD15 (a): refuge names 1 … 40 printable characters, no leading or trailing space, unique per run; GUI checks across the Refugium | §5.2 |
| L201 | MD17 (a): time-kind locks in GUI Advanced only, before 2038-01-19; Guided heights with the band | §6.2, §7.7 |
| L202 | MD21 (a): presets `gift`, `gift-tr`, `gift-solo`, `gift-solo-tr` | §6.7 |
| L203 | MD22 (a): GUI horizon = whole years tip → latest funded deadline of refuges planned at the first sitting, +1, at least 11 | §6.4, §7.2 |
| L204 | MD22 AMENDED: the horizon is an editable field (11 … 63) whose default is (a)'s value | §6.4, §7.2 |
| L205 | MD23 (c): addendum seats and non-theft seed replacements on a successor may be grown from a held seed or root; after a theft O26 unchanged; `mr lost-or-stolen` reads the notes' index line to list a stolen parent's descendants, grandchildren included | §4.8, §4.9 |
| L206 | CHOSEN-3: Guided executor seed = independent; grown in Advanced with G6 | §2.3, §7.7 |
| L207 | CHOSEN 1-2: the author's `--pin-epoch` name and texts, and the spending-path numbering, accepted | §6.5, §5.3 |
| L208, L209 | status | — |
| L210 | r2 POINTS RULED, all as recommended: MD29 (a) count BIP-85 links, at most 2 (G19); MD30 (a) one `mr child` run walks both levels; MD31 (a) all 15 items as written; MD32 (a) later gifts "estimated to open between <early> and <late>: the birthday falls in this range", epoch 0 keeps "likely after the birthday"; builder 5.1 (a) `gift` needs letters, `executor` without letters = `helper`, with letters = a co-signer's kit; 5.2 (a) the GUI passes `--grown` for every grown seat (cross-check G3); 5.3 (a) a separate line, typed into `lost-or-stolen --grown`, renamed the **grown-from line** (builder NIT 5.4: master's "parentage" is `mr verify`'s hot-child check) | ruled table below; §1, §2.2, §2.4, §2.8, §4.4, §4.6, §4.9, §6.8 |
| L211-L215 | status | — |
| L216 | r3 POINTS RULED, all as recommended: MD33 (c) + MD37 (a) per-root `--root-letters <n>:<L,…>`, the bare list kept for a one-root set, one exact check per root plate; MD34 (a) W-14 grows no seed that fills no seat; MD35 (b) Omit: no check line for a root that grows no seat, the warning names the card that first checks it, `--root-letters <n>:none`; MD36 (a) Walk-through, a sibling addendum's seat included, AT29 drops <chain cards>; 4.21 (a) "(block <H>)" before the label; options as written in `design/agent-reports/w14-r3-decisions.md` (b79a7883) | ruled table below; §4.4, §4.5, §4.6, §4.8, §4.9, §2.3, §2.8, §3.7, §6.8, §7.2, §8.11 |
| L217 | the coordinator's decision on builder r3 row 5.4: a `--shapes` `fixed` line with a value is refused (told to the owner) | §5.2, §6.6 |
| L218-L222, L224-L227 | status (L222: the r1 decision memo's commit; L226: fold r6's author and the final reviewer; its "renames W-14's own `O<n>` ids" is moot, L228 TX12: the note has none) | — |
| L223 | r1 POINTS RULED, all as recommended: MD38 (a) ×3 (item 3 (ii)'s reason corrected), MD39 (a) with AT28's chain cards, MD40 (b), MD41 (b), MD42 (c), MD43 (b), MD44 (a), MD45 (a); options as written in `design/agent-reports/w14-r1-decisions.md` (ee4189b1), with its 13 text fixes. MD40 (b)'s option text "a copied value for a replaced seat is refused" is **amended** by L228 (MD47 (b): dropped and printed back) | ruled table below (one row each) |
| L228 | r5 POINTS RULED, all as recommended: MD46 (d), MD47 (b) (amends L223's MD40 (b) option text), MD48 (a), MD49 (a), and the text fixes TX1-TX13; options and fixes as written in `design/agent-reports/w14-r5-decisions.md` (1d58dbe4) | ruled table below (one row each); r6 map below |
| L229 | the W-14 spec PR's form ("Adopt both"): a one-line preamble pointer only; typed results and the §5.6 tables specified in the API spec after the W-14 mr build | — (binds the spec PR and the API spec, not this note) |

The relayed user request for r0 ("Simpler and memorable and then all 5 confirmed") matches
L177. The relayed request for r3 ("I agree with your recommendations") matches L210, r4's
("All recs") L216, r5's ("All recs accepted") L223 and this run's ("All recs accepted")
L228; each rules nothing beyond its line.

**Ruled Must-decide items** (r1, r2, r3 and r4 §9 numbering, and the decision memos';
each is now body text, not repeated in §9):

| MD | Point | Ruled (RF) | Body |
|---|---|---|---|
| MD1 | a root grows letters after its first card | (a), L188 (L183's (b) superseded) | §4.8, §3.3 (G14), §4.4, §4.6 |
| MD2 | the index line and the "added" date | (b1), L184 + L188; **amended** by MD43 (b), L223: a date prints only in the run that grew the letter | §4.6, §4.8 |
| MD3 | the executor fallback's lag | (c), L193 | §6.7, §7.7 |
| MD4 | a birthday series under one Δ | (a), L194 | §6.8 (labels: MD32) |
| MD5 | Δ's printed duration | (b), L184 | §6.3 |
| MD6 | how mr knows a refuge is FIXED | (a), L195 | §6.6, §5.2 |
| MD7 | Guided creator's own seat seeds | (a), L196, amended by MD44 (a) | §2.3 |
| MD8 | Guided seed source | (a), L197 | §3.1, §7.3 |
| MD9 | checks of `gift` and `executor` | (a), L198 | §2.2 |
| MD10 | `helper` | (a), L199 | §2.2 |
| MD11 | T20c's expected set | (a), L184 | §4.5 |
| MD12 | `mr child` exit code with a card | (a), L184 | §4.4 |
| MD13 | an mr-codec `sitting` feature | (c), L184 | §7.1 |
| MD14 | the "one of N" input | (a), L184 | §5.6 |
| MD15 | refuge name limits | (a), L200 | §5.2 |
| MD16 | the Sitting's secret-file contract | (a), L184 | §3.6 |
| MD17 | time-kind locks in the GUI | (a), L201 | §6.2, §7.7 |
| MD18 | the G5 override name; `--grown`'s root operand | (b) `--accept-grown-cosigner`, L184; (c) `root` **superseded** by MD42 (c), L223 (no `root` operand) | §2.4, §2.6 |
| MD19 | regrowers of roots not given; ties | (a), L184, **narrowed** by MD44 (a), L223 (root <n> by its `--root-letters` value; no shared regrower is left); (c) ties, L184 | §2.4, §5.5 |
| MD20 | where CLI users read the lettered-seed steps | (a), L184 | §3.7 |
| MD21 | the gift presets | (a), L202 | §6.7 |
| MD22 | how the GUI picks `--horizon` | (a), L203, amended L204 | §6.4, §7.2 |
| MD23 | grown seats on later cards | (c), L205 | §4.8, §4.9 |
| MD24 | which seats are grown, on later cards | (a), L184, in its MD1 (a) form; the record's spelling **amended** by MD42 (c), L223 | §2.4, §4.8 |
| MD25 | `mr child --parent` over master's `mr child` | (a), L184 | §4.4, §4.8 |
| MD26 | where the horizon's sixth bit goes | (b), L184 | §6.4, §8.1 |
| MD27 | master's other mask-reading rules | (a), (d), (f), L184 | §4.5, §4.4 |
| MD28 | AT20 | (a), L184 + L188 | §4.4, §4.8 |
| CHOSEN-1, -2, -3 | `--pin-epoch` texts; path numbering; Guided executor seed | as written, L206-L207 | §6.5, §5.3, §2.3 |
| MD29 | how depth is counted | (a) BIP-85 links from the regrower, at most 2 (G19), L210 | §1, §2.4, §2.8 |
| MD30 | the level-by-level walk | (a) one `mr child` run walks both levels, L210 | §2.8, §4.4, §4.6, §4.8 |
| MD31 | 15 mechanisms and texts r2 wrote to carry a ruling (items below) | (a) each as written, L210 | as each item names |
| MD32 | how a later birthday gift is labelled | (a), L210 | §6.8 |
| builder r2 5.1 | `gift` needs letters; `executor` without letters is `helper`, with letters a co-signer's kit | (a) as written, L210 | §2.2, §2.9 |
| builder r2 5.2 | the GUI passes `--grown` for every grown seat it plans (a cross-check, G3) | (a) as written, L210 | §2.4, §7.2 |
| builder r2 5.3 | a separate kit-notes line records each grown seat; `lost-or-stolen --grown` takes it | (a) as written, renamed the **grown-from line**, L210 | §1, §4.6, §4.9 |
| MD33 | which letters each root plate's printed check names, with two or more roots | (c) a per-root `--root-letters`; `mr` prints one exact check per root plate, L216 | §4.8 (AT28, the successor's rehearsal line), §8.11 |
| MD34 | a hot parent that fills no seat | (a) W-14 grows no seed that fills no seat, L216 | §2.3, §3.7, §8.6 (H-N, AT87) |
| MD35 | a root that grows no seat on its card (builder r3 6.4) | (b) Omit: no T8 or rehearsal line for it, the no-seat warning names the card that first checks it, `--root-letters <n>:none`, L216 | §4.4, §4.5, §4.6, §4.8, §7.2 |
| MD36 | a grandchild on a later card whose parent seat has no fingerprint there (builder r3 6.5, and 6.3) | (a) Walk-through, in the memo's sibling-addendum wording; AT29 drops <chain cards>, L216 | §2.8, §4.4, §4.6, §4.8 |
| MD37 | one `--root-letters` list in a set with two or more roots | (a) per root, `--root-letters <n>:<L,…>`, the bare list kept for a one-root set, L216 | §4.8, §4.9, §7.2, §8.2, §8.3, §8.11 |
| builder r3 4.21 | where "(block <H>)" goes in MD32's gift labels | (a) before the label, L216 | §6.8 |
| MD38 | three details of the per-root `--root-letters` (r4 §9) | (a) for all three: mixed and repeated values refused; `<n>:none` on every later card; the root with the most matching letters, G22 on the other, a lone `<n>:none` taken; item 3 (ii)'s reason as the memo corrects it, L223 | §4.8 |
| MD39 | which later cards print the successor's rehearsal line (r4 §9; builder r4 6.8) | (a) with AT28's chain cards: every `--addendum-to` or `--supersedes` run given `--root-letters` without `--root-first-card`, each command with `--card <each other live card>`, L223 | §4.8 |
| MD40 | a new grown seat whose parent `create` is not given (review r1 C2, I1) | (b): refused (G28); the GUI mints a card that seats a seed grown at this sitting on the Sitting build (S5m), L223; amends D4's fallback (L86) and GUI D13. Its option text's "a copied value for a replaced seat is refused" is **amended** by MD47 (b), L228 | §2.4, §4.7, §7.2, §7.3 |
| MD41 | a successor keeps a seed grown from a seat it replaces (C1) | (b): refused (G29); G26 counts live seats only, L223 | §2.4, §4.8, §4.9 |
| MD42 | `--grown` keyed by seat or by letter (I5, I9, I10) | (c) `--grown <L>=<P>`, one value per grown letter, no `root` operand, L223; amends L86, L184 (MD18 (c), MD24 (a)) | §2.4, §2.6, §4.6, §4.9 |
| MD43 | indexes and dates of letters a run did not grow (I2, I11) | (b): printed only where the run was given the parent; `--root-added` and G25 dropped, L223; amends C5 (L175) and L188 | §4.6, §4.7, §8.6 |
| MD44 | the same-seed guardrail for seats grown from roots (I7, I16) | (a): a regrower is a plate; Guided grows at most one co-required creator seat from the root, L223; amends MD7 (a) (L196), narrows MD19 (a) (L184) | §2.3, §2.4, §2.5, §7.7 |
| MD45 | one person with several roles (I6) | (a): one kit per (name, role); `--role` repeats a name once per role token, L223 | §2.2, §5.4, §5.5, §7.2 |
| MD46 | a root's fresh letter on a later card: how it is an expected child seat (r5 §9) | (d): in the own-root form, a new seat a `creator`, `heir` or `gift` role lists is expected of the roots given, unless `--seeds` holds its seed or a `--grown` value names it, L228 | §4.5, §2.4, §4.8, §7.3 |
| MD47 | a copied `--grown` value for a seat this card replaces (builder r5 6.8; AT47's part 1c) | (b): dropped and printed back (G31), never refused, L228; amends MD40 (b)'s option text (L223) | §2.4 step 3, §2.6, §4.8, §4.9 |
| MD48 | `--heir-card` for a name with an `heir` and a `gift` role (builder r5 5.3) | (a): one card mode per name, for every kit of that name whose role is `heir` or `gift`; the flag takes a gift name, L228 | §2.2, §8.2, §8.6 |
| MD49 | `--no-plate` on later cards (builder r5 6.11; journey M4, re-graded I) | (a): the later-card line prints the `--no-plate` flags; `--no-plate` takes a root-made carried seat, L228 | §4.6, §4.7, §2.6, §4.8 |

MD31's items (all (a), as written; the alternatives were r2's (b) column):

| # | Point | Body |
|---|---|---|
| 1 | refuge-name refusals besides the duplicate; "printable" = no control character | §5.2 |
| 2 | the own root told from a new root on a later card by `--root-first-card` | §4.8 |
| 3 | the own-root form requires `--root-letters` (G24) and checks it against the cards (G21, G22) | §4.8 |
| 4 | a later card's grandchild may be grown from a seat the same card adds | §2.4 (G26) |
| 5 | the grown-from line prints in every kit | §4.6 |
| 6 | a successor that grows a seed replacement prints a warning (G20) | §4.8 |
| 7 | after a theft, a grandchild seat in <R> gets an ordinary seed | §4.9 |
| 8 | a grown seed's own plate is a carrier only when an `ms1@` item names it | §4.9 |
| 9 | new tokens in fold J's role-keyed texts by §2.2's kit column | §2.9 |
| 10 | the GUI writes `--horizon` always, with its out-of-range text | §6.4 |
| 11 | status quotes of 65,536 kept, with a pointer note at L263 and L32600 | §8.6 |
| 12 | `--root-added`'s three usage checks (G25) | **superseded** by MD43 (b), L223: the flag and G25 are dropped |
| 13 | AT16's grown form: one appended clause | §2.7 |
| 14 | the Δ band in whole days, half up; "at 9.5 to 10.5 minutes per block" | §6.3 |
| 15 | AT22's added way out, appended to its first form | §4.8 |

**r6 map** (builder re-check r5's non-OK rows, and the two rows it left OPEN, → where r6
closes them; earlier rounds' maps live in the builder reports' "Closure" tables:
`builder-check-design-w14-r5.md` (884c9a43) closes review r1, 23 of 24, and builder r4, 13
of 15, with the two OPEN rows below):

| Builder r5 row | Closed by |
|---|---|
| 6.9 (WRONG) AT18's room successor, refused by G30 as printed | TX4: §4.8 *The composed successor command* (part 1b's ` --root -`, part 1c, "…", AT18 line 4), §2.4 ("new on this card"), §4.9 (AT47's part 1c), §8.2 (`ChainCmdHead`), §8.6 row L21603-21649, §8.11 row L22725-22738 |
| 2.10 (MISSING), r4 2.10 (OPEN) the role list's spec sites | TX2: §2.2's table (spec L16446-16447, L16448-16451, L27577-27578); §8.6 rows L16445-16451, L27577-27578 |
| 2.11 (MISSING) the manual's `--role` and `--horizon` rows; `upgrade`'s help tail | TX3: §2.2's help and manual rows; §8.9 |
| 6.8 (MISSING) no `--grown` value left after replacing every grown seat | MD47 (b): §2.4 step 3 (G32's first form, the drop rule); §2.6 G31; §4.8 "Replacing a seat" |
| 6.10 (MISSING) the later-card runs G30 refuses | TX5: §8.8 (the row after j3/j3b); §8.9 |
| 6.11 (MISSING; journey M4, re-graded I) `--no-plate` on later cards | MD49 (a): §4.6 (the later-card line), §4.7 (the refusal, G15's root-made form), §2.6 G31, §4.8 (ROOTLINES; "…" of the composed command) |
| 4.17 (WEAKENED) the GUI's `--grown` for new seats | TX9: §7.2 row 7 |
| 5.3 (CHOSEN) `--heir-card` for a name with `heir` and `gift` | MD48 (a): §2.2; §8.2, §8.3, §8.6, §8.8, §8.9 |
| 1.22 (NIT) the help line | TX1: §2.2 |
| 5.2 (NIT) the "(per MD46, pending)" marks | MD46 (d) with TX10: §2.3, §2.4, §3.7, §4.5, §4.8, §7.3; none left |
| 5.4 (NIT) `--grown none` beside a value | TX6: §2.4 step 3 (the refusal), §4.9 (the page) |
| 6.12 (NIT), r4 6.7 (OPEN) step 3's skip sentence | TX7: §4.4; §8.6 row L19552-19555 |
| 6.13 (NIT, re-graded I) `lost-or-stolen --grown` with a letter on no card given | TX8: §4.9 |
| 4.18 (INFO) RF L217 and L221 | TX11: Bases, §0 |
| §9 MD46 | (d): §4.5; §0's ruled table; §9 empty |
| the owner's `O<n>` rename (RF L226) | TX12: nothing to rename (every `O<n>` here is fold J's); §4.9 and §8.1 cite D3 |
| TX13 (side finding) S5m's `seeds` and a Guided creator's co-required seat | §7.3 S5m (folded with MD46 (d), whose text requires it) |

---

## 1. Terms

Used exactly this way in the specs, the GUI and every kit.

| Term | Meaning |
|---|---|
| **Refugium** (capital R) | The whole plan of one creator: every person, seed, plate and refuge, and the card chain(s) that carry the refuges (RF L105). |
| **refuge** (also *refugium*, lowercase) | One wallet: one **shape** of an mr1 card chain (Q1, RF L132): one template, one descriptor family, its own slots, deltas and anchors. A card chain holds at most 8 shapes (spec L22527; `--room` help, spec L26731). The GUI never shows the word "shape"; mr prints "refuge <k> (shape <k>, id <display id>)". |
| **spending path** | One alternative inside one refuge (an `or`-type branch, read as a §6 *signer path*, spec L15642): keys plus locks. Never called a wallet, a refuge or "path" alone in user text (CLARITY RULE, RF L106). |
| **seat** `@i` | A card seat: one key placeholder of the card's seat list, shared by every shape that maps it (§3 *Shapes*, the card grammar from spec L11098; Q12). |
| **letter** | A seed's name, A … P: the top 4 bits of its entropy = the 128-word block of word 1 (spec L14403-14417). The card's seat map maps seats to letters (spec L15335). |
| **independent** seed ("own") | A seed with no parent: made from the holder's own draws or on their device. |
| **grown** seed | A 24-word BIP-85 child found by walk 2b (§4.1) from a parent seed. Its letter is its identity: child(P, coin, L). |
| **parent** | Any seed that grows children: a **root** or a seat-holding seed (D3). |
| **root** | A parent that fills no seat and is never loaded on a signer (T5, spec L14992-14996), letter A by convention (R2, R4). Its words 1–2 carry a **birth-letters hint** (the mask, C1): the letters planned when it was made; nothing in derivation reads it. It may grow fresh letters at any later sitting of its chain (L188, §4.8); its words never change, so the hint goes stale and the card and the kit notes' index line govern (L189). Only roots carry a mask; a seat seed that grows children carries none (L190). |
| **regrower** of a seed | Follow parents to the first seed with none: a root ("root <n>") or an independent seed, each one plate (§2.4 step 4; MD44 (a)). |
| **depth** of a grown seed | The number of BIP-85 links from its regrower: 1 for a root's child, 2 for that child's child. W-14 grows to depth 2 at most (L192; counted in links, MD29 (a), L210). |
| **grown-from line** | The kit notes' line that prints, for every seat grown from a seat seed, the flag `--grown <L>=<P>` as `create` and `mr lost-or-stolen` take it (§4.6; L210, 5.3 (a); MD42 (c)). Root-made seats are not in it: `--root-letters` and the root index lines record them. Never called "parentage": master's "parentage" is `mr verify`'s hot-child check (`crates/mr-codec/src/app/verify/parentage.rs`). |
| **later-card line** | The creator kit's line, on every card, that prints every flag the next card of this set must be given, and which of them `mr lost-or-stolen` on it takes: the `--root-letters` values, the grown-from line's flags and the `--no-plate` flags (§4.6). |
| **hot child** | Unchanged: a conventional BIP-85 child at index 0 … 15 of a cold seed, only on the hot seat (spec L10716-10722). |
| **regrow closure** of a person | The seeds the person holds, plus every seed grown, directly or through a grown seed, from a plate they hold (transitive, L191; at most two levels, L192). |

---

## 2. People, roles and seeds

### 2.1 Model

People → roles → seats (keys) → seeds (RF L47). A person may hold several roles: one
`--role` value per (name, role), one kit per pair (MD45 (a), §2.2). Each
refuge's shape fixes the roles of its seats (owner, quorum member, heir, executor, gift
recipient); the GUI pre-fills people into seats and the creator may reassign (RF L108).
Seeds are independent or grown; the plan (GUI) owns letter allocation for the whole
Refugium, because letters must be distinct across every seed one holder keeps together
(spec L15347; §2.7).

### 2.2 Role tokens (`--role`)

Today: `--role <name>=creator|heir|cosigner:<seeds>` or `<name>=helper` (spec L26631;
`crates/mr-codec/src/kits.rs:91-101` `Role`, `:247-250` the parser). Run today:

```
$ bash design/w14-tools/mrc.sh 'wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1000000))))' --delta-blocks 52560 --role carol=executor:H
mr: `--role` value 3: unknown role (creator, heir, cosigner or helper); write `--role NAME=ROLE[:LETTERS]`
(exit 1; the same for carol=gift:H)
```

New (Q8; checks per MD9 (a), L198; letters and kits as builder r2 5.1 (a), L210) **(proposed)**:

| Token | Letters | Kit | Checks |
|---|---|---|---|
| `creator`, `heir`, `cosigner`, `helper` | as today | as today | as today |
| `executor` | optional | without letters: exactly `helper` (card + one mk1 plate per seat; may be named in `--heir-card <heir>=executor:<name>`); with letters: the ms1 plates of its letters, as a co-signer | none of the heir's checks; grown executor seat → warning G6 |
| `gift` | mandatory (the recipient's seed) | as heir | heir's "spends today" refusal applies (G12); heir's "every seat of a shape" refusal does **not** (a single-key gift without executor holds its shape's only seat); grown gift seat → kit line G7 |

Refusal text becomes: "`--role` value <n>: unknown role (creator, heir, cosigner, executor,
gift or helper); write `--role NAME=ROLE[:LETTERS]`". `helper` stays beside `executor`
(MD10 (a), L199; `grep '^| ' design/TRACE_mr_v0_1.md | grep -c 'helper'` = 23 TRACE rows
quote it). How fold J's role-keyed texts read the new tokens: §2.9.

**One person, several roles** (MD45 (a), L223) **(proposed)**: `--role` takes one NAME
several times, once per role token, each with its own letters, as `--role bob=heir:D
--role bob=gift:K`. Each (NAME, role) pair gets its role's kit (sealed, open or executor
mode as its role says). Two values for one name and one token stay refused, their text
(`kits.rs:2287-2293`, today "two `--role` values for <name>: one per participant")
reading "two `--role` values for <name> as <role>: list every letter in one value". The
closure S(p) (§5.5), the alone-spend rows, the @i table's Person column (§5.4) and G13 are
per NAME, over the union of its roles' letters; MD9 (a)'s checks read each pair alone, so
a seed a person's `gift` role lists is never under that person's `heir` role's every-seat
refusal. A letter is still in one role only ("seed <L> is in two kits" is unchanged);
`creator` stays one person. **`--heir-card <name>=<mode>` sets one card mode per name**
(MD48 (a), L228), for every kit of that name whose role is `heir` or `gift`: a gift kit has
a card mode as an heir kit does, `sealed` by default. The flag takes a name with an `heir`
or a `gift` role, else "`--heir-card` value <n>: names no heir or gift role (heir or gift
roles: <names>)" (exit 1; today `kits.rs:426`, below); its other refusals (`kits.rs:383-456`;
spec L16204-16215) keep their texts, "heir <name> already has a card mode" reading "<name>
already has a card mode". A mode keeps the card from the person who holds the kit: if one
of a person's kits held it openly, a sealed bag in their other kit would protect nothing.
Every text that keys a card mode on an `heir` role reads "heir or gift" (§8.2, §8.6, §8.9),
and the sealed bag's label and the executor's note name the kit's role ("for gift recipient
<name>" on a gift kit). `--heir-card <heir>=executor:<name>` takes a NAME that has a
`helper` role or an `executor` role without letters. Run today (the script's `bob` is
`heir:H`, `alice` `creator:A`):

```
$ bash design/w14-tools/mrc.sh 'wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1000000))))' --delta-blocks 52560 --role bob=cosigner:A
…
mr: two `--role` values for bob: one per participant
(exit 1)
$ bash design/w14-tools/mrc.sh 'wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1000000))))' --delta-blocks 52560 --heir-card alice=open
…
mr: `--heir-card` value 1: names no heir role (heir roles: bob)
(exit 1)
```

Every site of the role list (builder r3 row 2.12 and r4 row 2.10: `grep -rn 'unknown
role\|creator|heir|cosigner' crates/*/src crates/*/tests` and the spec, wrap-matched by
`sites.py`), each read:

| Site | Today | New |
|---|---|---|
| `crates/mr-codec/src/kits.rs:246-256` (`parse_role`, `:225`) | matches `creator`, `heir`, `cosigner`/`co-signer`, `helper`; else "unknown role `{other}` (creator, heir, cosigner or helper)" | adds `"executor" => Role::Executor`, `"gift" => Role::Gift`; "unknown role `{other}` (creator, heir, cosigner, executor, gift or helper)" |
| `crates/mr-codec/src/app/create.rs:281-286` (`role_why`, `:260`; the positional form above) | `matches!(role, "creator" \| "heir" \| "cosigner" \| "co-signer" \| "helper")`; "unknown role (creator, heir, cosigner or helper)" | the two tokens added to the match; "unknown role (creator, heir, cosigner, executor, gift or helper)" |
| `crates/mr-cli/src/main.rs:570` (test `m13a_fold_r6_role_why_matches_library`) | the key "unknown role" | unchanged (a prefix) |
| the `--role` help: `crates/mr-cli/src/create.rs:216-217`, `crates/mr-cli/src/upgrade.rs:159-161`, `crates/mr-codec/src/app/request.rs:133-134` (`mr create --help` line 104; line 103 is the option header) | "A participant: `<name>=creator\|heir\|cosigner:<seeds>` or `<name>=helper`; one per participant"; `upgrade.rs:159-161` ends "one per participant (a shared letter's seeds as `<letter>#<fingerprint>`)" | "A participant: `<name>=creator\|heir\|cosigner\|executor\|gift:<seeds>`, `<name>=executor` or `<name>=helper`; one per participant and role"; `upgrade.rs` keeps its tail after it |
| the `--heir-card` help: `create.rs:220`, `upgrade.rs:164`, `app/request.rs:136` (`mr create --help` line 106) | "An heir role's card mode: `<name>=sealed\|executor:<helper>\|open` (default `sealed`: …)" | "An heir or gift role's card mode, one per name: `<name>=sealed\|executor:<helper>\|open` (default `sealed`: …)" (MD48 (a)) |
| the no-role refusal, `crates/mr-codec/src/app/create.rs:1808` | "{verb} needs a --role per participant: NAME=creator\|heir\|cosigner:SEEDS or NAME=helper" | "{verb} needs a --role per participant: NAME=creator\|heir\|cosigner\|executor\|gift:SEEDS, NAME=executor or NAME=helper" |
| spec L26489-26494, the flag-and-position example | "`` `--role` value 2: unknown role (creator, heir, cosigner or helper) ``" | "… (creator, heir, cosigner, executor, gift or helper) ``" |
| spec L26631, the `create` synopsis' `--role`; `crates/mr-cli/tests/synopses.txt:17` | "`--role (<name>=creator\|heir\|cosigner:<seeds> \| <name>=helper) …`" | "`--role (<name>=creator\|heir\|cosigner\|executor\|gift:<seeds> \| <name>=executor \| <name>=helper) …`" (§8.6) |
| spec L27126-27127, *Root mode: day-0 checks* | "**Roles** list letters as before (no new tokens). A root child's letter is in the creator's or an heir's role (T6)." | "**Roles** list letters as before, with the tokens `executor` and `gift` too (§5c *Kits by role*). A root child's letter is in the creator's, an heir's or a gift recipient's role, else T6's mask forms warn (§5c)." |
| spec L16446-16447, *Role grammar and refusal order* (builder r5 row 2.10) | "the role is `creator`, `heir`, `cosigner` (or `co-signer`) or `helper`" | "the role is `creator`, `heir`, `cosigner` (or `co-signer`), `executor`, `gift` or `helper`" |
| spec L16448-16451, the same paragraph's "Also refused" | "Also refused: … `hot` without `--hot-child`, two roles with one name, and two creators" | "Also refused: … `hot` without `--hot-child`, `gift:` and `executor:` with no letters (as `creator:` is; an executor without letters is written `executor`), two `--role` values with one name and one role token (a name takes one value per token, W-14 MD45 (a)), and two creators" |
| spec L27577-27578, §7 `create`'s `--role` | "`--role` is mandatory, one per participant (§5c, kits by role, §9 Q26), with letters for every role but helper" | "`--role` is mandatory, one per participant and role (§5c, kits by role, §9 Q26; W-14 MD45 (a)), with letters for every role but helper and an executor without letters" |
| tests `crates/mr-cli/tests/m13a_create_kits.rs:60`, `m13a_fold_r5.rs:211`, `crates/mr-codec/tests/m10a_kits.rs:199`; vector `crates/mr-codec/tests/vectors/m10a_refuse_role_grammar.json:25` | the four-token list | the six-token list (§8.8) |
| tests `crates/mr-cli/tests/m13a_create_kits.rs:73`, `m13b_upgrade_kits.rs:334` | the no-role refusal's four tokens | its new text (§8.8) |
| TRACE L2347 (`m13a_fold_r5_flag_value_positional_form`) | quotes "`` `--role` value 2: unknown role ``" only | unchanged |
| toolkit manual `45-mr.md:3230`; `:2818` and `:4241` (the `--role` help rows of `create` and `upgrade`, the latter with `upgrade.rs`'s tail); `:2819` and `:4242` (the `--heir-card` help rows) | the spec's example; the help texts | the spec's new example; the new help texts (§8.9) |

### 2.3 Seed dependence per role (D4, R6, D7)

| Role | Guided default | Advanced | `create` when the seat is grown |
|---|---|---|---|
| creator | seat seeds grown from the **root** (MD7 (a), L196: one plate backs all), except that of the creator's seats that must sign together in one `thresh`/multi or one conjunction (§2.5's scope) only the lowest is grown from the root; each other such seat gets an independent seed with its own plate (MD44 (a), L223, amending MD7 (a); RF L104's 2-of-3 with independent seeds) | an existing independent seed; or a seat seed as the parent of others | — |
| heir | grown from the creator's **root** (R6), with the heir's **own ms1 plate** (H2) and the regrow line (D7) | grown from the creator's seat seed, with G13 (R6); grown from another heir's seed (a grandchild, §2.8; a seat-seed parent, so Advanced by R6); device only (H1, `--no-plate`, §4.7) with the loss warning; independent | allowed, no warning (D4) |
| cosigner | independent | grown, by override | **refusal** G5, override `--accept-grown-cosigner` (D4; MD18 (b)); the override with no grown co-signer seat is the usage refusal G11 |
| executor | independent (CHOSEN-3, L206) | grown, with warning G6 | warning G6 (D4 "either (warn)") |
| gift recipient | grown from the root, labelled "the giver can take it back" (D4) | grown from an heir's seed (a grandchild, §2.8); independent (irrevocable but losable; the D9 executor fallback is on by default, §6.7) | kit line G7 |
| hot | conventional child 0 … 15 (unchanged) | — | — |

A hot parent that fills no seat is an ordinary seed, never grown: W-14 grows no seed that
fills no seat (MD34 (a), L216). The GUI plans an ordinary seed for it, and
`making-a-lettered-seed` says so (§3.7); `mr` checks nothing new.
A grown seed's own letter is never searched for its parent (the parent's letter is taken);
children have letters B … P only (C3's `--letters` domain), so a seat of letter A is never
a grown seat.

Grown seats are minted on any card of a chain: on its first card; on an addendum, for the
seats it adds; and on a successor, for seed replacements that do not follow a theft
(L188, L205; §4.8). After a theft every new seed is new entropy (O26, unchanged; §4.9).
**The run that seats a new grown seed is given its parent** (MD40 (b), L223): `create`
finds the seat grown (G1) and checks it before any card exists (G3 for a seat seed's child;
T20c/T20r for a root's, as an expected child seat, §4.5, MD46 (d)); a `--grown` value only
carries a seat an earlier card seated (§2.4 step 3). So the GUI mints a card
that seats a seed grown at this sitting on the Sitting build (§7.3 S5m), where the parent's
words are; the online mint stays for cards that seat no new grown seed (§7.2 row 7).

**The locked-device handover** (RF L47-50, D7 H1, Advanced): the creator grows the heir's
seed L on the Sitting build (§7.3 S4), loads it onto the heir's signer there, and hands the
signer over locked, so the heir never sees the words. The run marks L `--no-plate` (§4.7):
the heir's kit holds the regrow line and G15 in place of an ms1 plate of L. The kit's
handover checklist (§7.2 row 8) lists the device as handed over, and the GUI shows the H1
loss warning (G15) before the creator picks this route. The mint that takes `--no-plate`
is the Sitting build's (S5m): it has the root, so plate P's claim to regrow L is checked
(T20c) before the only backup of L is that claim.

### 2.4 Detecting grown seats at `create` (D4 detail)

Inputs: the card's seats (letter, fingerprint where known, xpub at the seat's path where
known), every seed given in `--seeds`, every root given with `--root -`, every `--grown`
value, and `--root-letters` on a later card (one value per root, or the bare list of a
one-root set; their union marks the root-made seats, §4.8 *The per-root `--root-letters`*).
A seat is **new on this card** when it is any seat of a first card, a seat an addendum
adds, a seat a successor adds (AT18's part 4a), or a seat a successor replaces; every other
seat is **carried** from an earlier card.

1. For each given parent P (letter L_P) and each cold seat @i (not the hot seat) whose
   letter L is in B … P and L ≠ L_P: compute g = grown(P, coin, L) (§4.1; once per (P, L)).
   Then, for each seat found grown from P (step 2), the same once more with that child as
   the parent (the second level, §2.8), over the seats not yet found.
2. A seat with no known key fact in this run (no fingerprint, or `00000000`, and no xpub
   at its path) is never found grown: it is grown only as a carried seat (`--grown`, G2)
   (I15). Otherwise @i is **grown from P** iff every one of the seat's known key facts
   matches g: its fingerprint equals g's master fingerprint, and its xpub equals g's xpub
   at the seat's path `m/270028'/coin'/(32·r + i)'`. A fingerprint match with an xpub miss
   is refused with today's E52 R2-3 text form (spec L26662-26668: "seed <n> (letter <L>, fp
   <fp>) has seat @<j>'s fingerprint, but its key at <path> is not the one given …"),
   reading "seed <P>'s grown child <L>" for "seed <n>".
3. `--grown <L>=<P>` **(proposed)**, repeatable, one value per flag: "seed <L> is grown
   from seed <P>" (D3's wording, L84; MD42 (c), L223). It is the typed record, on a later
   card, of a seat an earlier card of this chain seated grown from a seat seed (MD24 (a),
   L184); `mr lost-or-stolen --grown` takes the same values (§4.9). <L> and <P> are
   letters of seats; a root is never named (root-made seats are in `--root-letters`,
   §4.8: MD42 (c) drops MD18 (c)'s `root` operand). The GUI passes one value for every
   seat grown from a seat seed, carried or new (builder r2 5.2 (a), L210): for a new seat
   its parent is given (S5m), so the value is a cross-check (G3). Rules, in this order:
   - **G32** (usage, exit 2, before any prompt; I9): <L> on no seat of the new card and
     of no card given: "`--grown <L>=<P>`: no seat of the cards given or of the new card has
     letter <L>: give the `--grown` flags of the grown-from line of this set's newest card,
     as printed" (the I9 form: a typo is refused); <L> = A: "`--grown A=<P>`: letter A is
     the roots' letter: a grown seed has a letter B … P"; <P> = <L>: "`--grown <L>=<L>`: a
     seed is not grown from itself"; following the values reaches one letter twice:
     "`--grown`: seeds <L> and <M> are each grown, through the values given, from the
     other: one of them has another parent".
   - <L> on a seat of a card given and on no seat of the new card (its seat is replaced or
     dropped here): the value is **dropped** (MD47 (b), L228, amending MD40 (b)'s option
     text). G4, G19, G26, G28, G29 and G3 do not read it, and G31 prints it. So the
     grown-from line is copied whole, as every other text says; under MD42 (c) a replaced
     seat's new seed takes a fresh letter (AT15), so a dropped value names no seat of the
     new card (I5 stays closed).
   - <P> on no seat of the new card or of a live card of this chain given to the run →
     refusal G26 (a retired seed grows nothing more: MD41 (b)).
   - two values for <L> naming different parents → refusal G4 (D3: one parent per
     letter); an identical value given twice counts once (today's rule for a letter given
     twice in `--root-letters`).
   - <L> new on this card and <P> not given to the run → usage refusal **G28** (MD40 (b)).
   - <L> new on this card and <P> given: the value is a cross-check of detection: step 2
     does not find <L>'s seat grown from <P> → refusal G3.
   - <L> carried → printed G2, not checked again: its mint checked it.
   - A chain of links three deep → refusal G19 (§2.8; MD29 (a)).
   - `--accept-grown-cosigner` when, after detection and every `--grown`, no co-signer's
     seat is grown → usage refusal G11 (the override of G5, §2.3).
   On `--addendum-to` and `--supersedes`, `--grown` is required (**G30**, usage, exit 2,
   before any prompt; I3): one value per flag of the newest card's grown-from line, or
   `--grown none` when that line says no seed of the set is grown from a seat seed; the GUI
   passes `none` then. `none` with another value is a usage refusal (exit 2, before any
   prompt), on `create` and `mr lost-or-stolen` alike: "`--grown none` names no seed: give
   it alone" (the form of `--root-letters none`'s, §4.8; builder r5 row 5.4). A later-card
   run echoes what it was given (**G31**, stdout, after AT87c and AT26b).
4. Every grown seat (found or carried) gets a **regrower**: follow parents to the first
   seed with none: a root or an independent seed, each one plate (MD44 (a), L223). On a
   run not given the roots, a seat whose letter is in root <n>'s `--root-letters` value has
   regrower "root <n>" (the bare list's root is root 1), as when root <n> is given. A seat
   whose seed is the parent of a grown seat of this run and has no parent itself gets its
   own seed as its regrower; every other seat that is not grown has none, and today's rule
   decides for it (I14).

Every grown seat new on this card is therefore found (G1) and checked by the run that
seats it: its parent is given (`--root -`, `--seeds`), or the seat gets an ordinary seed
(G28). A seat seed's child is checked by G3 (its value is given); a root's child by
T20c/T20r when it is an expected child seat (§4.5: the plate names its letter, or the
creator clause). On a later card in the own-root form, a new seat of a creator, heir or
gift role is expected of the roots given (§4.5, MD46 (d)). A later card learns which
carried seats are grown from typed input, copied from the newest card's later-card line
(§4.6): root-made seats from `--root-letters`, seats grown from a seat seed from `--grown`
(MD24 (a) in its MD1 (a) form), printed G2, not checked again. A typed value is trusted as
typed: a value left out, or one naming a wrong parent, narrows the closure, the guardrail
and `lost-or-stolen`'s `T_c` with no refusal (T2), so a later card takes the line whole
(G30) and prints it back (G31).

Cost: at most 15 walks per parent and per level, about 16 tries each (§4.2).

### 2.5 Same-seed guardrail (grown ⇒ same signer)

Today `same_seed(a, b)` is equal fingerprints, else equal letters
(`crates/mr-codec/src/hot.rs:438-444`; spec L17570-17576), and `same_seed_guard`
(`hot.rs:551`) refuses one seed twice inside one `thresh`/multi or across one conjunction
unless `--same-seed` (spec L17566-17569). New rule: **two seats are one signer when their
regrowers are equal** (both known), else today's rule. A regrower is one plate (MD44 (a)):
two roots are two regrowers on every card, the first and the later ones alike (I16). A
parent seat and its child, two siblings, and a grandparent seat and its grandchild are one
signer (transitive, L191). The refusal's reason clause, today "(equal master fingerprints)"
(spec L17583-17584), reads "(grown from one plate <P>)" when the regrower decided it (G8),
<P> the regrower. The override stays `--same-seed`. Reuse across separate alternatives
stays allowed. Master's root-mode fixtures j3 and j3b (`crates/mr-cli/tests/root_fixtures/mod.rs:584-603`:
`multi(2,@0,@1,@2)` over one root's children B, C, E) meet G8: their runs add
`--same-seed`, and every journey built on them is re-recorded (§8.8; I7). Guided never
builds the case (§2.3's creator row, MD44 (a)).

The conventional-children rule (spec L17590-17600; `hot.rs:596` `child_on_cold_seat`) is
unchanged: indexes 0 … 15 never fill a cold seat. The grown window is allowed on cold
seats.

### 2.6 Refusals, warnings and kit lines (exact texts, ids for TRACE)

Refusals go on stderr after "mr: ", exit 1, with "why:" and "override:" lines where an
override exists, as today's refusals do. Usage refusals exit 2. The ids defined elsewhere,
where they print: G14 (§3.3), G15 (§4.7), G16 and G17 (§6.7), G18 (§4.1), G21-G24 and G27
(§4.8); G25 is dropped (MD43 (b): no `--root-added`), and its number is not reused.
Each id is named by the rule that prints it (builder r3 row 3.14): G11 by §2.3's co-signer
row and §2.4 step 3's rule; G16 stands alone because it is defined inside the one rule
that prints it, §6.7's `gift-solo` bullet (both `gift-solo` presets, MD21 (a)), and no
other text names it.

- **G1** (stdout, per detected seat): "seat @<i> (letter <L>): grown from <seed P | root <n>> at BIP-85 index <idx>".
- **G2** (stdout, per carried seat): "seat @<i> (letter <L>): grown from seed <P> on an earlier card of this set (`--grown`); not checked again".
- **G3**: "`--grown <L>=<P>`: seed <P> is given, and its grown child <L> is not seat @<i>'s key: seat @<i> is not grown from seed <P>. Remove the value, or export seat @<i>'s key again from the child's words with no passphrase".
- **G4**: "`--grown` gives two values for letter <L> (<X> and <Y>): one letter is one seed, grown from one parent".
- **G5** (overridable refusal): "seat @<i> (letter <L>) is co-signer <name>'s, and it is grown from <seed P | root <n>>: whoever holds plate <P> signs for <name> too, so the quorum is weaker than it looks" / "why: a co-signer's seed should be their own" / "override: --accept-grown-cosigner". With the override, stderr: "warning: co-signer <name>'s seat @<i> is grown from <P> (--accept-grown-cosigner): whoever holds plate <P> signs for <name> too".
- **G6** (warning): "warning: executor <name>'s seat @<i> (letter <L>) is grown from <P>: whoever holds plate <P> can sign as the executor too".
- **G7** (kit line, in the gift recipient's kit and in every kit that holds plate <P>): "<name>'s seed <L> is grown from <P>: the giver can take this gift back: whoever holds plate <P> and its passphrase can regrow seed <L> and spend it". For a grandchild, <P> is the parent and the line adds "; so can whoever holds plate <Q>", <Q> the regrower.
- **G8**: the same-seed refusal's reason clause "(grown from one plate <P>)".
- **G9** (Q6): `--no-fingerprints` on a run with any grown seat: "a card with a grown seat needs fingerprints on the card: a wrong parent passphrase gives children with the right letters and other keys" (the form of today's T2, spec L11262-11264).
- **G10a** (R4, replaces T4's refusal, spec L14804-14805): "warning: root <n> has letter <L>: a root has letter A by convention, and only a letter-A plate's words 1–2 name letters; this plate names none".
- **G10b** (R4): "warning: seed <n> (letter A) fills seat @<i>: letter A is the letter roots have by convention; its plate's label says \"seed A (your own seed, not a root)\"" (the label text of spec L19920-19921).
- **G11** (usage): "`--accept-grown-cosigner`: no co-signer's seat is grown in this run".
- **G12** (gift, the heir's open test, spec L15626-15640): "gift <name>'s kit spends today: a gift's spending paths open at its date; <the heir text's remedy>".
- **G13** (R6 Advanced and every seat-seed parent, stdout and the kit notes of each kit whose role lists the parent): "your signer <L> then holds every seed grown from it: <list of grown letters, grandchildren included>".
- **G19** (depth, §2.8): "seat @<i> (letter <L>) is grown from <P>, which is grown from <Q>, which is grown from <R>: seeds grow at most two levels deep (a creator's plate, an heir's seed, a grandchild's seed). Give seat @<i> an ordinary seed, or grow it from <Q>".
- **G20** (warning, a successor that grows a seed replacement, §4.8): "warning: seat @<i>'s new seed (letter <L>) is grown from <P>: if this successor follows a loss or theft, make it from new entropy instead (`mr procedure a-seed-plate-or-signer-is-stolen`, step 4)".
- **G21**, **G22**, **G23**, **G24**, **G27**: the own-root checks on a later card (§4.8).
- **G26**: "`--grown <L>=<P>`: no seat of the new card, or of a live card of this chain given to this run, has letter <P>: a seed is grown only from a seed that fills a live seat of this set (give the live card that has <P> with `--card`)".
- **G28** (usage; MD40 (b)): "`--grown <L>=<P>`: seat @<i> (letter <L>) is new on this card, and seed <P> is not given: give <P> to this run (`--seeds`) so `create` checks that it regrows seat @<i>'s key, or make an ordinary seed and leave the value out" (the memo's root clause is dead under MD42 (c): a value never names a root; `--seeds` exists today).
- **G29** (MD41 (b), a `--supersedes` run; §4.8): "seat @<i>'s seed <P> is replaced, and seat @<j>'s seed <K>, which this successor keeps, is grown from <P>: every plate of <P> would still regrow <K>. Replace seat @<j> too (`--replace @<j>`)".
- **G30** (usage; I3): "`create` on a later card needs `--grown`: the `--grown` flags of the line \\"grown-from: …\\" in the kit notes of this set's newest card, as printed, or `--grown none` when that line says no seed of this set is grown from a seat seed".
- **G31** (stdout, a later card, after AT87c and AT26b; I3): "grown-from given: <flags | none>[, of which dropped (their seats replaced or dropped on this card): <flags>]; no-plate given: <letters | none>[, of which dropped (their seats replaced or dropped on this card): <letters>]; root values given: <values | none>; this set has <N> root(s). If the later-card line in the kit notes of this set's newest card names a seat or a root not here, stop and run `create` again with every value: a value left out is lost from this card's notes and from every later kit's" (the first bracket when a `--grown` value was dropped, MD47 (b); the no-plate clause MD49 (a), its bracket when a `--no-plate` flag was dropped, RF L231 and §4.7).
- **G32** (usage, four texts, and the drop rule after them; I9, MD47 (b)): §2.4 step 3.

### 2.7 Letters across the Refugium; letter A; fresh letters

- Letters are allocated once per Refugium in the GUI's seed plan (§7.2 step 3) and printed
  on every person's plan sheet; mr checks only the cards it is given (spec L15397 ff.).
- Letter A (R4): the plan gives A to roots and skips A for ordinary seeds; `mr` warns both
  ways (G10a, G10b) and refuses neither. Q16 is closed by R4.
- Roots made by `mr root` always have letter A (`root.rs:132-138`: bits 0–3 stay 0).
- **Fresh letters bind grown seats unchanged** (master's *Fresh letters*, spec
  L21506-21560). A grown seat that an addendum adds, and a grown seed replacement, takes a
  fresh letter: one no card given to the run names, retired cards included (AT15). Walk 2b
  makes child(P, coin, L) the same seed at every sitting, so a fresh letter is also one no
  earlier child of P holds on the chain, and a letter once used (by any seed, grown or
  not, retired or not) is never grown again while its plates are kept. A used letter is
  refused by AT15 with AT16's list. When the refused seat is grown (found), AT16's list
  form ends, after "… and dice or pills for the rest", with **(proposed)** "; seat @<i>'s
  seed is grown from <P>: grow it again at a free letter from plate <P> and export its key
  again", <P> its parent (a root printed "root <n>").
- **Exhaustion** (AT17, spec L21538-21560) is unchanged: a chain has 16 letters, A to P,
  retired seats included; with the root at A, 15 are left for seeds. When none is free,
  AT17 refuses and its way out (a new set, `mr procedure` "A new set when letters run out")
  stands. The GUI's "letters free: N of 16" (`refugium-view/src/wizard/texts.rs:17`) counts
  the chain's used letters, retired ones included, and the seed plan never offers a used
  letter.
- AT47's letters step (the successor `mr lost-or-stolen` prints): §4.9.

### 2.8 Nested seeds: heirs' children (L185-L192)

- **Who grows whom.** A root grows children (depth 1): the creator's own seat seeds (MD7 (a)),
  heirs' and gift recipients' seeds (R6). Any seat seed grows children too: an
  independent seed's children are depth 1; a depth-1 seed's children are depth 2 (a
  **grandchild**, e.g. root 1 → bob's D → dana's K). A depth-3 seed is refused (G19);
  deeper generations are deferred (`design/FOLLOWUPS.md` L5240-5245, `w14-deep-nesting`).
  **Depth counts BIP-85 links from the regrower** (MD29 (a), L210), whoever holds the
  seeds: with MD7 (a) the creator's own seat seed is itself the root's child (depth 1), so
  an heir grown from it (R6's Advanced route) is depth 2, and that heir's child would be
  depth 3 and is refused (G19, whose way out "grow it from <Q>" names the root's child).
  Guided never builds that case (heirs grow from the root, R6). G19 counts only links the
  run knows (detection, `--grown`, `--root-letters`); the GUI passes every link.
- **Always transitive** (L191): whoever holds a plate can regrow every seed below it, so
  the creator backs up every descendant. The guardrail (§2.5) and the alone-spend closure
  (§5.5) follow every link. There is no per-heir choice and no family root: a root is
  only ever the creator's (roots sit in the creator's kit, spec L15600-15602).
- **Masks**: only roots have one (L190); walk 2b's children carry none, and `mr child
  --parent -` prints no hint (§4.4).
- **Recovery** (L192): from any plate in hand, with a card of the chain, **one** `mr child`
  run walks level by level (MD30 (a), L210): level 1, the plate's children that the card's
  seat keys match; level 2, the children of each level-1 letter whose seat matched, or has
  no fingerprint on the card (a seat of the card that no shape of it uses: a parent seat,
  or a sibling addendum's seat), a level-2 seat matching only by its own fingerprint
  (MD36 (a), L216; §4.4). Without a card, each level is one run: give the found child's
  words to `mr child --parent -`.
- **On later cards** (L188): a grandchild may be added on an addendum, grown from an
  heir's seed already on the chain (§4.8), its letter fresh (§2.7). Its parent's seat may
  carry no fingerprint on that addendum (a parent seat no shape of the addendum uses, or a
  seat a sibling addendum added: `create` copies every seat below the new ones from the
  first live card that has it, `crates/mr-codec/src/app/create/chainrun.rs:853-862`, and
  `mr child` walks every letter of the card's seat map, `crates/mr-cli/src/child.rs:182`);
  the walk-through above still reaches the grandchild from the one card, so its regrow
  line names that card alone (§4.6; decision memo's sibling check, a probe run once).
- **Records**: the kit notes' grown-from line prints `--grown <L>=<P>` for every seat
  grown from a seat seed (§4.6); `create` on later cards and `mr lost-or-stolen` take it as
  printed (§4.9); root-made seats are `--root-letters`' (§4.8).
- **Kits** of a grandchild K grown from bob's D, D grown from root 1: dana's kit holds plate
  K and the regrow line naming D and root 1 (§4.6); bob's kit holds G13 ("your signer D then
  holds every seed grown from it: K"); the creator's kit holds the root's index line, D's
  index line and the grown-from line.

### 2.9 Fold J's role-keyed texts and the new tokens (Q8)

Each fold J text that names a role token reads the new tokens by §2.2's kit column
(builder r2 5.1 (a) and MD31 item 9 (a), L210): `executor` with letters as `cosigner`,
`executor` without letters as `helper`, `gift` as `heir`:

| Text (spec) | Today keys on | With the new tokens |
|---|---|---|
| AT22's <replaced seats> (L22584-22592), and its "a co-signer's seat takes no root child" (L22597-22598) | a `creator` or `heir` role's letter | a `creator`, `heir` or `gift` role's letter; an `executor` seat is never in it and gets an ordinary seed; the clause reads "a co-signer's or an executor's seat takes no root child" |
| AT29 (L22642-22656) | "a letter that a role `heir:` of the run lists" | "a role `heir:` or `gift:`"; and "root-made" reads "root-made or grown from a root-made seed (§2.8)" |
| AT52 (L24188-24194) | each kit whose role is `cosigner`; <heir> each `heir` role | each kit whose role is `cosigner` or `executor` with letters; <heir> unchanged (`heir` roles only) |
| AT72 (L24183-24187), the rehearsal line (L22658-22679) | kits whose role is `creator` | unchanged |
| AT73 (L24195-24198) | every kit, when the run has a `creator` role | unchanged (the executor's and the gift recipient's kits included) |

New kit lines (§4.6, §5.3-§5.6) print before AT72, AT52 and AT73, which stay the last lines
of every kit's notes in master's order (spec L24179-24198).

---

## 3. Seed making

### 3.1 An ordinary 24-word seed (Guided and Advanced)

Run on the **offline Sitting build** only (Q2; §3.6). Entropia pills: 1024 pills, one BIP-39
word on each side, 2048 words (RF L100; spec L14705-14711); one draw = one pill tossed,
read face up, put back (`crates/mr-cli/src/root.rs:29` `TOSS_RULE`).

Guided (Q13, Q19), for a planned letter L (index ℓ = 0 … 15):

1. **Word 1, 7 coin flips**: H = 1, T = 0, first flip most significant; b = the 7-bit
   number; word 1 = English list index 128·ℓ + b (block L, spec L14403-14417).
2. **Words 2–23, 22 pill draws**, each by the toss rule.
3. **Word 24, 3 coin flips**: k = the 3-bit number (first flip most significant); word 24
   = the k-th (from 0) of the 8 valid completions in list order. In list order candidate k
   is the one whose top 3 bits are k, so the flips are entropy bits 253–255. Checked
   today on a published vector:

```
$ printf 'abandon …(23 times)\n' | mnemonic final-word --from phrase=-
art
diesel
false
kite
organ
ready
surface
trouble
warning: stdout carries private key material (can spend) — redirect or encrypt (e.g. '> file.txt' or '| age -e ...')
warning: candidate list is secret material — pairing the partial phrase with any candidate yields a valid seed phrase; do not paste this output into untrusted tools
(exit 0; mnemonic 0.105.1)
```

   List indexes art 102, diesel 492, false 658, kite 985, organ 1251, ready 1430, surface
   1745, trouble 1864: top 3 bits 0 … 7 in order (python over `vendor/bip39`'s English
   list).
4. The screen shows the letter (read back from the entropy, never word 1's initial) and
   the master fingerprint with no passphrase.

Advanced alternatives (Q13, Q19): word 1 **draw until** the face-up word is in block L
(about 16 draws; random) or **pick by eye** any word of the block; word 24 **pick** any of
the 8. The **signer completes word 24** route stays documented (spec L14549-14554); then
the Sitting takes no words for that seed, only the letter the SeedHammer shows (today's
GUI §4.6.3 item 4, GUI L3398-3433). Guided makes every ordinary seed on the offline
Sitting build with its planned letter (coin flips and pills, steps 1–4 above); making a
seed on the signer is Advanced (MD8 (a), L197). Planned letters remove the remake loop
(about 8.8 seeds made for 7, GUI L3432-3433).

### 3.2 Chosen-bit budget against the cap

Cap: at least 128 random bits; for 24 words at most 128 chosen bits (spec L14514-14517).

| Seed | Chosen bits | Random bits | Within cap |
|---|---|---|---|
| Guided ordinary (flips, pills, flips) | 4 (the letter) | 7 + 22·11 + 3 = 252 | yes |
| word 1 drawn until in block | 4 | 252 | yes |
| word 1 picked by eye | 4 + 7 = 11 | 245 | yes |
| picked by eye + word 24 picked | 4 + 7 + 3 = 14 | 242 | yes (worst case) |
| root (`mr root`, any source) | 4 + 15 (mask) = 19 | 237 (`root.rs:40` `TAIL_BITS`) | yes (spec L14676-14677) |
| grown child, hot child | 0 | 256 (derived) | exempt (spec L14561-14563) |

Pill draws without replacement lose about 0.33 bits over 22 draws (journey report fact 1,
recomputed: Σ_{j<22} log₂(1024/(1024−j)) ≈ 0.33); reading both sides of a pill is the real
loss and is documentation only (the toss rule). 12-word seeds stay refused for a chosen
letter (spec L14520-14540).

### 3.3 Roots: `mr root` under C'-0 (C1, C4)

`mr root` keeps its three sources (coins 237, dice ≥ 92 hashed, pills 22; spec
L14705-14738; `crates/mr-codec/src/root.rs:28-44`) and its stdin grammar, prompts and
refusals (spec L29122-29179). Changes **(proposed)**:

- `--letters` stays required and also takes **`none`** (C'-0: mask 0, "names no letter").
  `none` with any letter is a usage refusal: "`--letters none` names no letter: give it
  alone". Today:

```
$ mr root --network signet --letters '' --from pills </dev/null
error: a value is required for '--letters <L,…>' but none was supplied
  [possible values: B, C, D, E, F, G, H, I, J, K, L, M, N, O, P]
(exit 2)
```

- `root_from_draws` drops its T4m refusal (`root.rs:55-57`) and `check_root` drops T4m
  (`root.rs:193-195`); `check_root`'s T4 refusal (`root.rs:186-192`) becomes warning G10a
  at its callers.
- The print "this root makes letters <list>" (`crates/mr-cli/src/root.rs:126`; spec
  L29158) becomes **G14**: "this plate names letters <list>: the letters you plan to grow
  from it; it can grow any letter B … P later, and the card and the kit notes list every
  letter it grows" or, for `none`, "this plate names no letter: the card and the kit notes
  list every letter it grows". Both clauses hold: a root grows fresh letters at later
  sittings of its chain (MD1 (a), L188; §4.8), and its words never change, so the hint goes
  stale and the card and the index line govern (L189).
- Unchanged and still refused today, for example the published-input check:

```
$ printf '<the list's first 22 words>\n\n' | mr root --network signet --letters B,D --from pills
… ONE DRAW = ONE PILL TOSSED: …; 22 draws
type the 22 words that landed face up, …, then an empty line to end:
mr: root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws
(exit 1)
```

A mask-0 root begins `abandon` and one of `abandon ability able about above absent absorb
abstract` (word 2 index = (0 << 3) + 3 random bits, spec L14672-14673); this narrows a
letter-A plate to 1 in 32,768 of letter-A seeds (word 1 is 1 of block A's 128 words, word 2
1 of 256 groups of 8: 2^−15, the 15 mask bits; documentation only; "only the bare root
plate is deniable", spec L19961).

The Sitting build makes roots by calling `mr_codec::root::root_from_draws` (§7.3 S3).

### 3.4 Words 1–2 as a reading aid (C6)

Printed in spec §5c and on the "Recovery without mr" sheet as a **reading** aid only (no
paper making procedure; roots are made only by `mr root` or the Sitting build; spec
L14727-14732's sentence becomes "… `mr root` or the Sitting build is the way; the layout
below is for reading a plate, not for making one"):

```
A root plate (letter A) names letters in its first two words:
  n1 = word 1's place in the English list (0 … 127: block A)
  n2 = word 2's place in the list (0 … 2047), divided by 8, rounded down (0 … 255)
  write n1 as 7 binary digits:  B C D E F G H   (a 1 names that letter)
  write n2 as 8 binary digits:  I J K L M N O P
Example: anxiety (80 = 1010000) abandon (0): letters B and D.
Words 1–2 of a plate whose letter is not A name nothing.
```

(80 = `0x50` = mask `0x5000` >> 8, the spec's {B, D} vector, spec L14685-14688.)

### 3.5 The final-word crate split (Q3)

- New crate **`mnemonic-final-word`** (lib `mnemonic_final_word`) at
  `mnemonic-toolkit/crates/mnemonic-final-word/`, a member of the toolkit workspace
  (`Cargo.toml:1-3` today lists `mnemonic-toolkit`, `wc-codec`). Contents: today's
  `crates/mnemonic-toolkit/src/final_word.rs` moved verbatim (152 lines: `FinalWordLanguage`
  L35-47, `FinalWordError` L69-77, `final_word_candidates` L118-152). One dependency:
  `bip39 = { version = "2", features = ["all-languages"] }` (the toolkit's own line,
  `crates/mnemonic-toolkit/Cargo.toml:104`).
- The toolkit keeps its public path: `crates/mnemonic-toolkit/src/lib.rs:70` `pub mod
  final_word;` becomes `pub use mnemonic_final_word as final_word;`; the CLI handler
  (`src/cmd/final_word.rs`, 184 lines) is unchanged. No CLI or manual text changes.
- mr-gui depends on it by git rev (as it pins mr-codec), offline build only (an mr-gui
  `sitting` feature **(proposed)**, §7.1; none exists today); bip39 unifies with mr-codec's `=2.2.2` (refugium-wallet `Cargo.lock`
  bip39 2.2.2).
- mr does not depend on it: `mr root` computes its own checksum (`crates/mr-cli/src/root.rs:124`, `Seed::from_entropy`), and SEED
  HELP REVISED rules out a new mr verb.
- The Sitting build adds what the CLI handler adds (`cmd/final_word.rs:1-9`): the partial
  phrase and the candidates in `Zeroizing` buffers, and the advisory that the candidate
  list is secret material.

### 3.6 Where words are typed; file input and output (Q2, D13, D17)

- Words, flips, draws and passphrases are entered **only in the offline Sitting build** of
  mr-gui, on the separate offline computer (GUI D13 L1302, D17 L1306; Sitting image ships
  `mr-gui`, GUI L3078-3082). The online build has no field that takes a word. Today its
  editable fields are `GuardedField`s (`crates/mr-gui/ui/round/parts.slint:353-428`, an
  editable `TextInput` at L385), and every edit passes refugium-view's seed rule
  (`crates/mr-gui/src/round_fields.rs:43-60` calls `field_guard::check`,
  `crates/refugium-view/src/field_guard.rs`), which refuses and clears a run of 6 or more
  BIP-39 words or an `ms1` string (GUI §4.6.1 "No other field takes a seed"). Its other
  `TextInput`s are read-only (`parts.slint` L83 `SelectableText`, L142, L494, L529).
- **Secret material passes through files** (Q2), so a later hardening round can replace
  this layer. The contract (MD16 (a), L184) **(proposed)**: one directory
  `/run/refugium-sitting/` on the live image's RAM disk, mode 0700, created when the Sitting
  build starts and removed by the sitting's wipe; UTF-8, LF line ends:

| File | Holds | Written by | Read by |
|---|---|---|---|
| `in/seed-<L>.word1` | 7 characters H/T, or (Advanced) one word | entry screen | seed core |
| `in/seed-<L>.draws` | 22 words, one per line | entry screen | seed core |
| `in/seed-<L>.word24` | 3 characters H/T, or (Advanced) one word | entry screen | seed core |
| `out/seed-<L>.words` | the 24 words, one line | seed core | words view, SeedHammer payload |
| `in/root-<n>.letters` | `none` or letters `B,D` (public) | entry screen | root core |
| `in/root-<n>.draws` | coins, dice or pill words | entry screen | root core |
| `out/root-<n>.words` | the root's 24 words | root core | words view, SeedHammer payload |
| `in/parent-<P>.words` | a parent's 24 words or ms1 string | entry screen | grow core |
| `in/<seed>.passphrase` | a passphrase, one line (empty = none) | entry screen | cores |
| `out/grown-<P>-<L>.words` | a grown child's 24 words | grow core | words view, SeedHammer payload |
| `out/grown-<P>-<L>.info` | letter, BIP-85 index, master fingerprint (public) | grow core | plan stick (public half) |

  Each entry screen writes its file on "Next"; each core reads input files and writes
  output files; the words view shows an output file. Nothing secret goes to the plan stick.
  A grandchild grown at one sitting from the root's plate (§2.8) takes two grow steps: the
  child first (`out/grown-<P>-<D>.*`), then its own child, with `out/grown-<P>-<D>.words`
  as the parent (`out/grown-<D>-<K>.*`); grown seeds carry no passphrase, so the second
  step reads no `.passphrase` file. A FOLLOWUPS item (status `deferred`, secret handling,
  non-gating per the 2026-08-27 ruling) records the hardening.
- **The files stay in mr-gui** (stale-base audit §2 item 16). Master's mr-codec API takes
  secrets only through `Io` prompts or request fields (`design/SPEC_mr_codec_api.md` §1.3
  rule 3, §3.3, §3.6), and refuses `--heir-file` through the library (`NO_HEIR_FILE`,
  L265-L266, L271-L272). So the file layer is mr-gui's: its cores read the input files and
  pass their contents to mr-codec in memory: the draws to `root::root_from_draws`
  (`crates/mr-codec/src/root.rs:50`), the parent's key to `bip85::grown` (§8.2), and any
  seed `create` takes in `CreateRequest`'s fields. No mr-codec
  function reads or writes a Sitting file, and `heir_file` stays refused through the
  library. `child` and `root` are not API calls on master (they stay in mr-cli); the Sitting
  calls the codec functions they use (`root::root_from_draws`, `bip85::grown`), never the
  CLI verbs.

### 3.7 CLI users

No new mr verb (SEED HELP REVISED). CLI users read the steps (steps 1–3 of §3.1, then
`mnemonic final-word --from phrase=-` (stdin, never inline), then load on the signer) on a
new `mr procedure` page `making-a-lettered-seed` (§5d *Kit notes and pages* list)
**(proposed)** (MD20 (a), L184). It also gives the grown route, in the no-card forms,
since a fresh letter is on no seat of any card yet and a run given a card prints no words
for it (`fi_mr_child_t17_letter_on_no_seat`, `crates/mr-cli/tests/fi3_root_child.rs:991-1015`;
builder r4 rows 2.12, 6.10): "or grow the seed at the letter from a seed of this set, on
the offline computer: `mr child --network <net> --letters <L>` with the root's plate, or
`mr child --parent - --network <net> --letters <L>` with a seed's plate; load the words
with no passphrase. The `create` run that seats the letter checks these words (for a seat
of a creator, heir or gift role grown from the root, the own-root form's T20c/T20r with
`--root -`; for a seed, G3 with the parent in `--seeds`): never use them before that run
passes", and (MD34 (a), L216) "a grown seed
always fills a seat of a card of this set: a seed that fills no seat, such as a hot
wallet's parent, is an ordinary seed made as above, never grown". The same sentence, "for
a fresh letter on a later card, the `create` run that seats it checks these words (for a
seat of a creator, heir or gift role, the own-root form's T20c/T20r with `--root -`; or G3
with the parent in `--seeds`); never use them before that run passes" (MD46 (d), TX10),
goes after "Words printed without a card"'s first sentence
(spec L20032-20043; `crates/mr-codec/src/root_procedures.in:607-609`), into the no-card
heading `mr child` prints (`crates/mr-cli/src/child.rs:162`; spec L29234-29241; §4.4's
no-card row), and §8.6's rows name them. The "Adding a person (addendum)" page's step 1
("choose word 1 from a free letter's words, and dice or pills for the rest", `mr procedure
adding-a-person-addendum`, line 11) gains the pointer "(or grow it: `mr procedure
making-a-lettered-seed`)". Master's advice in AT16 stays true (an ordinary seed is still
made that way); AT20 is deleted (§4.4).

---

## 4. Grown seeds

### 4.1 The window and walk 2b (R3 revised, Q5, RF L99)

```
GROWN_BASE   = 270028                       # = mr's purpose number
GROWN_WINDOW = 4096
BASE(coin)   = 270028 + 4096·coin           # coin 0 mainnet: 270,028 … 274,123
                                            # coin 1 signet, testnet, regtest: 274,124 … 278,219
grown(P_master_key, coin, L), L in B … P (1 … 15):
    refuse unless coin is 0 or 1             # Q5 (G18)
    prefix = P / 83696968' / 39' / 0' / 24'
    for i in BASE(coin) … BASE(coin) + 4095:
        k = CKDpriv(prefix, i')              # an invalid k is a miss (BIP-32)
        ent = HMAC-SHA512("bip-entropy-from-k", k)
        if ent[0] >> 4 != L: continue
        if master(mnemonic(ent[0..32]), "") is invalid: continue   # a miss (BIP-32)
        return (L, i, mnemonic(ent[0..32]), fp(mnemonic, ""))
    refuse T3g
```

- Every letter's search starts at BASE(coin), so child(P, coin, L) depends on (P's words,
  P's passphrase, coin, L) alone: adding a seat later never moves a child (RF L99). W-14
  uses this on later cards: a root or a seat seed of the chain grows a fresh letter on an
  addendum or a non-theft successor (L188, L205; §4.8), and every child it grew before
  stays where it is. The same holds at the second level: a grandchild depends only on its
  parent's words, coin and letter (grown seeds carry no passphrase).
- It is today's chain loop (spec L14612-14633; `crates/mr-codec/src/bip85.rs:180-263`
  `chain_probe`, letter test L240, misses L228-251) run with a one-letter mask:
  **grown(P, c, L) = chain(P, c, 1 << (15 − L))[0]**. So every published first link of a
  chain vector is also a walk 2b value (checked in §4.3), and the code change is small.
- One reserved range for every seed's 24-word BIP-85 children: 270,028 … 278,219 ("grown
  seeds"); other uses keep 16 … 270,027 or above 278,219 (spec L10722-10728 keeps its
  numbers; only the name "root chains" changes to "grown seeds").
- Coin 2 and up: `grown()` refuses (**G18**, codec only; `Network` yields 0 or 1,
  `crates/mr-codec/src/root.rs:263-265` `coin`): "coin <c> has no grown window: mr grows
  seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only".
- **T3g** (replaces T3, spec L14636-14637): "<seed P's | root <n>'s> grown window passes
  index <BASE+4095> without letter <L>", exit 1. Probability per letter (15/16)^4096 ≈
  2^−381 (the bound of `bip85.rs:88-93`).
- The parent may be any seed `create`/`mr child` reads (any length); children are always
  24 words.

### 4.2 Cost

About 16 tries per letter, 2 HMAC-SHA512 per try, one PBKDF2 (2,048 rounds) per hit: all 15
letters ≈ 480 HMACs + 15 PBKDF2, well under a second (wire report §1.3, re-derived).

### 4.3 Vectors (single implementation; the spec PR needs its second independent run)

`python3 -I design/w14-tools/grown2b.py art|xprv`, mnemonic `abandon ×23 art` (fp `5436d724`)
and the BIP-85 test xprv (`xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb`, fp `627ef3a6`); "L index child-fp":

```
abandon x23 art, coin 0: B 270028 df53676e; C 270040 ec4b328e; D 270035 8ad1ba40; E 270045 f3544cdf;
  F 270031 3e09ad09; G 270041 deff01ef; H 270033 f88023e3; I 270037 755b7b5a; J 270030 48340f78;
  K 270042 dce1c97a; L 270039 140ef746; M 270034 e1de554e; N 270043 de1b4a46; O 270032 2ebcf2a0; P 270081 b4c665be
abandon x23 art, coin 1: B 274135 9a34e2e5; C 274131 4381fa74; D 274130 15bca149; E 274149 032d9212;
  F 274128 bf3a994b; G 274171 3703f98a; H 274132 bb6a5a47; I 274150 3ab465be; J 274126 30fae46a;
  K 274158 f33d7a23; L 274127 97c4d32b; M 274133 d28eb6d0; N 274134 e2506e9a; O 274151 93dcaa30; P 274125 c4cf0002
BIP-85 test xprv, coin 0: B 270052 0060911c; C 270036 2ed771e8; D 270034 e72fb294; E 270032 8c958bf0;
  F 270058 03efafa4; G 270030 7250b3cc; H 270033 38ef66be; I 270031 a0d9bb54; J 270038 3c9f2470;
  K 270076 a75fa7c0; L 270042 283cda80; M 270028 1c09d0e7; N 270075 c67542a6; O 270029 be49944c; P 270041 7b8eaf94
BIP-85 test xprv, coin 1: B 274141 e7eabea9; C 274132 892d4063; D 274127 d0f1d045; E 274145 9b2e46b9;
  F 274131 f7a4008f; G 274149 fe3a3761; H 274158 86369df5; I 274155 ed4e29e2; J 274126 ce5aaa7e;
  K 274130 5ce290d9; L 274129 df2625b0; M 274143 0b121375; N 274150 1a241143; O 274128 c9083eff; P 274166 93932358
```

Cross-check against the spec's chain vectors (spec L14641-14653): art B 270028 `df53676e`,
C 270040 `ec4b328e`, signet B 274135 `9a34e2e5`; xprv B 270052 and signet B 274141 all
agree (first links, and C where its first index ≥ BASE lies after B's). Chain D 270053 vs
walk 2b D 270035: later letters move, as expected.

### 4.4 Recovery and growing: `mr child` (Q6, C3)

Synopsis **(proposed)**: `mr child [--parent -] [--check] --network <net> [--letters <L,…>]
[MR1_CARD] [--card <mr1> …]`. Without `--parent` the input is a root (today's grammar,
spec L29188-29200); with `--parent -` it is any seed (`--seeds`'s forms: words or ms1).
Master's `mr child` already has the chain mode `--card <mr1> …` (with `--check` and a card,
§5d's chain checks run first, spec L29180-29187) and AT27 (spec L22680-22691);
`crates/mr-cli/src/child.rs` is 276 lines (`wc -l`). `--parent -` takes the same card
inputs as the root form: the positional card, the `--card` chain, `--check` with §5d's
chain checks first, and AT27 over the letters it walks (MD25 (a), L184). **AT20 is
deleted** (MD28 (a), L184, L188; spec L22693-22701; `crates/mr-cli/src/child.rs:118-132`,
`crates/mr-codec/src/chain_text.rs:2066-2068` `at20`): a root may grow any letter B … P at
a later sitting, so a letter outside the mask is no longer refused, and AT20's way out
("this root makes only letters <list>, fixed in its words …") is no longer true.

**The two-level walk** (L192; MD30 (a), L210) **(proposed)**. With a card, one `mr child`
run walks in two levels: level 1, the given plate's children at the card's letters;
level 2 (MD36 (a), L216, in the decision memo's wording): "for each level-1 letter whose
seat matched, or has no fingerprint on the cards given (a seat of the card that no shape
of it uses (a parent seat, or a sibling addendum's seat)), that letter's child's children
at the card letters not yet matched; a level-2 seat matches only by its own fingerprint"
(grown seeds carry no passphrase, so level 2 reads none). `--letters` names the letters to
print (or, with `--check`, to check); every other card letter is still walked, silently,
to find their parents. A letter of `--letters` that matches no seat fails. No printed check
needs a child's words typed back. The walk-through costs at most one more walk per such
letter, only while a card letter is still unmatched: about 15 walks, each well under a
second (§4.2). It is today's reading of a seat with no fingerprint, treated as the letter's
child and printed with a caveat (`crates/mr-cli/src/child.rs:247-256`). A wrong plate or
passphrase gives a wrong parent, so a grandchild that then fails (exit 1); a match is a
full fingerprint match on the grandchild's own seat. No printed check names, on a card
where its seat has no fingerprint, the letter that the walk passes through.

Example (memo, MD36): root 1 grows bob's D (seat @1, first card); D grows dana's K (seat @5,
an addendum, fresh letter K). On the addendum no shape uses @1, so it has no fingerprint
there (spec L20483-20516). Dana's regrow line, `mr child --network <net> --letters K
MR1_CARD` with root 1's plate and MR1_CARD the addendum: level 1 meets @1 (letter D, no
fingerprint: walked through, no line, as D is not in `--letters`), level 2 grows D's child
K and matches @5 by its fingerprint, exit 0. The same holds when D's seat was added by a
sibling addendum given to the run that made this card: `create` carries it, with no
fingerprint, into the new card's seat map (memo's probe; §2.8). No printed command
changes: the regrow line and G15's grandchild form stay as §4.6 and §4.7 print them; the
GUI's kit sheet prints the same regrow line, and the Sitting's S4 grows from the parent's
words, unaffected (memo, MD36 (a)).

| | Root form (no `--parent`) | `--parent -` |
|---|---|---|
| Prompts (stderr) | today's: "root: type its 24 words or its ms1 string, on one line or several, then an empty line to end:", "the root's passphrase (empty for none; not shown):", "the root's passphrase again:" | "parent: type its words or its ms1 string, on one line or several, then an empty line to end:", "the parent's passphrase (empty for none; not shown):", "the parent's passphrase again:" |
| Checks before the passphrase | root form, published tail; T4 → G10a; T4m removed | `--seeds`'s word and plate checks |
| First lines (stderr) | "root fingerprint with this passphrase: <fp>; network <net>, base index <b>" (unchanged form; b is 270,028 or 274,124, the same numbers as today) | "parent fingerprint with this passphrase: <fp>; letter <L_P>; network <net>, base index <b>" |
| Hint (stdout) | G14's first clause: "this plate names letters <list>" / "this plate names no letter" / for a non-A plate "this plate is not letter A: it names no letters" | none (a seat seed carries no mask, L190) |
| Letters walked, with a card | every letter of a card seat except A, the parent's own letter and the hot seat's letter, at both levels (C3: the card governs); `--letters` selects the ones printed or checked | same |
| Letters walked, no card | `--letters` if given; else the plate's named letters; none named → usage, exit 2: "this plate names no letter: give a card of this set (MR1_CARD), or `--letters` from the kit notes' index line, or `--letters B,C,D,E,F,G,H,I,J,K,L,M,N,O,P` to grow every letter and keep those a card names"; one level only | `--letters` required; without it, usage, exit 2: "`mr child --parent -` without a card needs `--letters`: the letters to grow, B … P"; one level only |
| `--letters` domain | any of B … P (C3; AT20 deleted) | any of B … P except the parent's own letter (usage: "letter <L> is the parent's own letter") |
| Per-seat lines, level 1 | today's (spec L29211-29218), each index now walk 2b's | "seat @<i> letter <L>: grown from this parent at index <n>: matches" / "seat @<i> letter <L>: not grown from this parent" / "seat @<i>: no fingerprint on the card (or `00000000`): not checked"; the parent's own seat: "seat @<i> letter <L_P>: this parent's own seat" |
| Per-seat lines, level 2 | "seat @<i> letter <L>: grown from seed <C> (this plate's child, seat @<j>) at index <n>: matches"; when seat @<j> has no fingerprint on the card (MD36 (a)): "seat @<i> letter <L>: grown from seed <C> (this plate's child, seat @<j>, which has no fingerprint on this card) at index <n>: matches"; seat @<j>'s own line is level 1's "seat @<j>: no fingerprint on the card (or `00000000`): not checked", printed only when <C> is in `--letters` | the same, "this parent's child" |
| Hint lines with a card (C3) | "letters on this card grown from this plate but not named on it: <list>" (levels 1 and 2); "letters named on this plate but on no seat of this card: <list> (planned and never seated, or seated on another card of this Refugium)"; each only when not empty | none |
| Unmatched card letter not in `--letters` | "letter <L>: not grown from this plate (an independent seed, or one grown from another parent): no words printed", information, not a failure (MD12 (a)) | same, "this parent" |
| No-card heading | today's (spec L29234-29241; `child.rs:162`) plus: "this plate names only the letters planned when it was made; letters grown later are not listed here: bring a card of this Refugium, or give `--letters` from the kit notes", and §3.7's sentence for a fresh letter on a later card ("the `create` run that seats it checks these words …"; builder r4 row 2.12) | today's heading, "this parent", with the same two additions |
| Exit codes (MD12 (a), L184) | 0 when at least one letter matched, no letter that matched one seat failed another, and every letter of `--letters` matched; else 1 | same |

Every words print stays on stderr's seed-print channel and ends "these words carry no
passphrase: load them with none" (spec L29242-29243); a level-2 print is headed "seed <L>
(grown from seed <C>, which this plate grows)". T17 and T23 stay. AT27 (MD27 (d)) reads "a
letter `mr child` walks that no seat of the card has" for "a letter of the root's mask (or
of `--letters`) that no seat of the card has"; with a card the walked letters are the
card's, so it prints only for a `--letters` letter.

**Every printed check names its letters** (builder r2 row 6.1). Under MD12 (a) a run with
a card exits 0 once one walked letter matched; a card letter outside `--letters` that
matches nothing is information. So a bare `mr child --check --network NET MR1_CARD` would
pass with one root-made seat miscut and another matching, where today it fails: today it
checks every letter of the mask, and T11m and AT20 make the mask exactly the root's seats
on a first card. Every printed `mr child --check` therefore carries `--letters`, and then
fails unless every one of them matches its seat (the exit rule above), which keeps today's
guarantee: a miscut listed seat fails. The letters are the seats the plate regrows on that
card, never the plate's mask: the mask may name a letter no seat takes (T11m is a warning,
§4.5), on which `--letters` would fail as printed, and a root may grow a letter it does not
name (MD11 (a)), which the mask would leave unchecked. Each new text is **(proposed)**; each
command in it runs today (below).

| Printed text (spec; code) | Today | New |
|---|---|---|
| **T8**, the root check, per root (spec L27093-27103; `crates/mr-codec/src/error.rs:679-684` `t8_line`, also the kit notes' T8 line) | "run `mr child --check --network <net> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words)" | "run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words)", <letters> every letter of this card that root <n> grew, and every letter grown from a seat root <n> grew (§2.8; the two-level walk checks it), ascending, comma-separated; `t8_line` takes the letters. **Not printed** for a root that grew no seat of this card (MD35 (b), L216): `rootrun.rs:933-935` (stdout) and `kits.rs:3176-3178` (the kit notes) skip it, so no `mr child` line with an empty `--letters` is printed; its no-seat warning (§4.5) says which card checks it |
| The **root rehearsal line** (spec L26941-26949; `error.rs:776-780` `root_rehearsal_line`) | "rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing root <n>'s plate … must exit 0" | the same with `--letters <letters>` before MR1_CARD, <letters> as T8's for root <n>; not printed for a root that grew no seat of this card (MD35 (b); `kits.rs:3179-3181` skips it) |
| "The first sitting" step 3 (spec L19552-19555; `root_procedures.in:139-142`) and §5c's sketch of it (spec L14961-14965) (builder r3 row 6.6, r4 row 6.7) | "`mr child --network NET`, the root's words typed at its prompt, then the same passphrase. …" | "`mr child --network NET --letters LETTERS`, LETTERS the letters step 1 plans for the root (yours and your heirs'), the root's words typed at its prompt, then the same passphrase. …; a root that step 1 plans no letter for (made with `mr root --letters none` at step 2) has no children to grow yet: skip it" (the skip sentence: at step 3 no notes exist yet, so it reads step 1's plan (builder r5 row 6.12; `mr procedure the-first-sitting`, run today: step 1 "Settle the seat map", step 2 "`mr root --letters LETTERS --from coins\|dice\|pills`"); an empty `--letters` exits 2, builder r4 row 1.20); the sketch's "`mr child --network <net>` with the root's words typed at its prompt (no card)" reads "`mr child --network <net> --letters <the letters (1) plans for the root>` with …" |
| "The first sitting" step 7 (spec L19574-19583; `crates/mr-codec/src/root_procedures.in:161-170`) | "`mr child --check --network NET MR1_CARD`, MR1_CARD the card's strings from `report.txt`, …"; with two roots, "it prints \"this root makes letters …\", which must be the letters the notes list for that root" | "`mr child --check --network NET --letters LETTERS MR1_CARD`, MR1_CARD the card's strings from `report.txt`, LETTERS the letters its T8 line gives for this root, …"; with two roots, "run the root check on each just after engraving it, with that root's LETTERS; it must exit 0, and it prints \"this plate names letters …\", which must be what the notes' line \"root N: its plate names letters …\" says for that root"; then (MD35 (b)) "a root whose notes say it has grown no letter yet has no T8 line and no rehearsal line: skip it" |
| "Rehearsing the root" step 1 (spec L20178-20180; `root_procedures.in:744-746`) | "`mr child --check --network NET MR1_CARD`, typing root N's plate …" | "`mr child --check --network NET --letters LETTERS MR1_CARD`, LETTERS the letters your kit notes' rehearsal line gives for root N, typing root N's plate …"; then (MD35 (b)) "a root whose notes say it has grown no letter yet has no T8 line and no rehearsal line: skip it" |
| The remedies' bare runs (builder r3 row 6.6): "When create refuses a root" step 2.2 (spec L19679-19683; `root_procedures.in:263-267`) and the "has no key" refusal's tail in a `--root` run (spec L26827-26834; `error.rs:411`) | "else run `mr child --network NET`, load its words, export again, and run `create` again"; "`mr` never generates a seed: on the offline computer, `mr child --network <net>`, root <n> typed at its prompt, prints root <n>'s child <L>'s words; …" | "else run `mr child --network NET --letters LETTERS` (LETTERS as in \"The first sitting\" step 3), load its words, …"; "… `mr child --network <net> --letters <L>`, root <n> typed at its prompt, prints root <n>'s child <L>'s words; …", and the tail's condition "for a seat whose letter is in a mask" (L26828) reads "for an expected child seat of a root (§4.5, MD11 (a))" |
| "Restoring from the root plate", more than one root plate (spec L19995-20004; `root_procedures.in:570-579`) | "To see which letters a plate makes, run `mr child --check --network NET MR1_CARD` with it: it prints \"this root makes letters …\" and no words. …"; "**If it exits 2** (\"this root's mask does not list L\"): …" | "To tell the plates apart, run `mr child --check --network NET --letters LETTERS MR1_CARD` with each, LETTERS the letters your notes' line \"root N: … it has grown letters …\" gives for the root you want: that root's plate exits 0 and prints no words, and its first line \"this plate names letters …\" is what that line says the plate names. …"; the exit-2 paragraph is deleted (AT20 is deleted: another root's plate now exits 1, "not a child of this root", which the next paragraph's "try the other root plate" covers) |
| AT28 and the successor's rehearsal line (spec L22613-22621, L22662-22673; `crates/mr-codec/src/chain_text.rs:2041`, `:2053`) | bare, once per root plate | §4.8: one literal command per root plate, each with that root's letters (MD33 (c) with MD37 (a), L216), e.g. "with root 1's plate, `mr child --check --network <net> --letters B,C,D,G,H …`; with root 2's plate, `mr child --check --network <net> --letters E,F …`" |

Unchanged: texts that only name the verb ("the root check (`mr child --check`)",
`root_procedures.in:47-58` and the like; T22's root form, "your kit's yearly `mr child
--check` line tests it", spec L15173; the seed rehearsal's "(never a root plate: the
root's check is `mr child --check`)", `error.rs:304`). `sites.py` lists every printed
`mr child --check --network` in the spec: 7 lines, each a row above (§8.6), and every bare
`mr child --network NET` or `<net>` with no `--letters`: 4 lines (L14961, L19552, L19682,
L26829), each in the step-3 or remedies row above.

Run today, on root-mode first cards of `crates/mr-cli/tests/fj2_base/runs.json` (`bash
design/w14-tools/childcheck.sh <mr> <run> <root> <args…>`, mr built from this branch; the
script prints the card as MR1_CARD and drops the prompts and the two wipe reminders from
stderr). Card j1 (root FX1, letters B and D): today's T8 line, then the new one. Card j3b
(root 1 FX3: B, C, D, G, H; root 2 FX4: E, F): root 2's new T8 line, then one run of root
1's plate with both roots' letters:

```
$ mr child --check --network testnet MR1_CARD      # card: j1, plate: FX1
this root makes letters B and D
seat @0 letter B: child of this root at index 274147: matches
seat @1 letter D: child of this root at index 274161: matches
letter B: matched
letter D: matched
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
(exit 0)
$ mr child --check --network testnet --letters B,D MR1_CARD      # card: j1, plate: FX1
this root makes letters B and D
seat @0 letter B: child of this root at index 274147: matches
seat @1 letter D: child of this root at index 274161: matches
letter B: matched
letter D: matched
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
(exit 0)
$ mr child --check --network testnet --letters E,F MR1_CARD      # card: j3b, plate: FX4
this root makes letters E and F
seat @2 letter E: child of this root at index 274128: matches
seat @4 letter F: child of this root at index 274152: matches
letter E: matched
letter F: matched
  stderr: root fingerprint with this passphrase: eacb304d; network testnet, base index 274124
(exit 0)
$ mr child --check --network testnet --letters B,C,D,E,F,G,H MR1_CARD      # card: j3b, plate: FX3
  stderr: mr: this root's mask does not list E: this root makes only letters B, C, D, G and H, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`
(exit 2)
$ mr child --network testnet --letters B,D      # card: -, plate: FX1
this root makes letters B and D
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
  stderr: not checked against any card: at a first card's sitting, `create --root` checks the keys exported from them before any card exists; otherwise check them, on the offline computer, before any use: see "Restoring from the root plate" in `mr --help`
  stderr: <child B's 24 words>
  stderr: these words carry no passphrase: load them with none, and export their keys with none
  stderr: <child D's 24 words>
  stderr: these words carry no passphrase: load them with none, and export their keys with none
(exit 0)
```

(The last run is `bash design/w14-tools/childcheck.sh <mr> - FX1 --network testnet
--letters B,D`, its two words lines elided here: they are a test root's children on
testnet.) Root 1's own form, `--letters B,C,D,G,H`, exits 0 with five "matched" lines (the
script's demo mode prints it). The fourth run is the r2 AT28 form with two roots: today
AT20 refuses it (exit 2); with AT20 deleted (§4.4) E and F are walked, match no child of
root 1, and, being in `--letters`, fail it (exit 1). So a check printed once per plate
with every root's letters fails as printed whenever two roots grew letters; MD33 (c)
prints one command per root plate, each with that root's letters (§4.8), and the j3b runs
above (FX3 with `--letters B,C,D,G,H`, FX4 with `--letters E,F`) are those two commands'
first-card forms, both exit 0. The last run is step 3's new form: it runs today (a root
planned with no letter is skipped, step 3's new sentence). Under W-14 each run's first
line reads G14's "this plate names letters …".

### 4.5 `create --root` under C'-0 (C2, R5)

- **Key match stays the refusal** (C2): T20c/T20r (spec L26775-26834) check every
  **expected child seat**. Expected of root n = a seat whose letter root n's plate names.
  Expected of the run's roots together (MD11 (a), L184, split per root; I8) = a letter a
  `creator` role lists that no `--seeds` seed has (the creator claims to hold it and the
  run's only source is a root), that no root's plate names, and that is not found grown
  from a seat seed (§2.4 step 2, either level): T20c/T20r refuse such a seat only when no
  root's child matches it, the text naming root 1. A seat whose letter two roots' plates
  name is expected of whichever root's child its key is (the two-roots warning below).
  **On a later card in the own-root form** (MD46 (d), L228), a seat new on this card is
  also expected of the roots given, together, when a `creator`, `heir` or `gift` role lists
  its letter, no `--seeds` seed has that letter, and no `--grown` value names it.
  T20c/T20r refuse it only when no given root's child matches it, the text naming the
  lowest root given, and add, in the own-root form, before <the root-refusal tail>: "If a
  seat's seed is an ordinary seed, not grown from a root: give its words in `--seeds` (its
  key stays in `--keys`), or add its seat on a separate addendum made without `--root -`"
  (both routes run today: `--seeds` with words beside `--keys` is every `mrc.sh` run, §6.3;
  an addendum without `--root -` is master's form). A co-signer's or an executor's new seat
  is never expected: both are independent by default (D4, CHOSEN-3), and a root child there
  is found (G1) and meets G5 or G6. So a root child exported with a passphrase on a later
  card is caught at the mint, in the CLI and the GUI alike, with no typed input; the kit
  notes and ROOTLINES stay "as printed". Other seats that match a root child are detected
  as grown (G1); other seats that do not match are independent.
- **Mask checks become warnings** (C2; spec L26835-26861; `rootrun.rs:332-464`
  `mask_checks`), each one line on stderr:
  - T11m → "warning: root <n>'s plate names <L>, which no seat of this card takes: it may be planned for a later refuge"; its no-seat form → "warning: no seat of this card is grown from root <n>, whose plate names <list | no letter>; nothing on this card checks root <n>'s plate or passphrase: the card that first grows a seat from it checks it (AT28)" (the clause after the first ";" is MD35 (b)'s, L216). Such a root is allowed (MD35 (b): Guided never makes one, R6 and MD7 (a); in Advanced it is a root kept for heirs added on later cards, RF L162, L188): it gets no T8 line and no rehearsal line (§4.4), its index line reads "it has grown no letter yet" (§4.6), and later cards give it `--root-letters <n>:none` (§4.8).
  - two roots, one letter → "warning: roots <n> and <m> both name letter <L>: the key match says whose child is seated".
  - a `--seeds` seed at a named letter that is not the child → "warning: seed <s> has letter <L>, which root <n>'s plate names, and is not root <n>'s child <L>: the plate's list is stale from here on; the card governs".
  - T6's mask form (spec L15097-15100: a named letter on a co-signer's seat) → "warning: root <n>'s plate names <L>, which is co-signer <name>'s seat @<i>"; a co-signer seat that **is** a root child by key is G5's refusal.
  - T6's no-role form (spec L15101-15104: a named letter on a seat no role lists) → "warning: root <n>'s plate names <L>, which seat @<i> has, and no role lists it" (C2: a mask-vs-card check).
  - The remedy sentence "the one remedy for a mask fixed by the root's words is a new root from new draws" (spec L26851-26855) is deleted.
- **Master's other mask readers** (MD27 (a), (f), L184): T10 compares grown(root, coin, L)
  for **every** letter B … P (at most 15 walks, §4.2), not "each mask letter's child, as
  `chain()` gives it" (spec L22342), and stays a refusal in its new-root form (§4.8);
  step 10's mask check before AT80's deferred form ("if no root's mask lists <P'>", spec
  L22428-22430) reads "if no root grows <P'> in this run" (MD11's expected set); spec
  L22360's "passes the mask checks" reads "passes the mask warnings". AT27: §4.4.
- T4m is removed (C'-0); T4 → G10a (R4); T5 stays (a root fills no seat).
- Q14 is closed (R5): one window; nothing to warn about.
- The report lines "root <n> makes seat …" (spec L26862-26892) stay; AT26's line becomes
  "root <n> has now made letters <list>", or "root <n> has made no letter" when <list> is
  empty (MD35 (b); §4.8).

### 4.6 Kit notes: the index lines, the grown-from line, the later-card line, the regrow line, the journal (C5, D3, D7, L192; MD43 (b))

**Where indexes and dates come from** (MD43 (b), L223, amending C5 (L175) and L188's
"added <date>" for runs not given the parent): an entry carries a BIP-85 index only when
the run was given that letter's parent (it computes the index: walk 2b), and a date only
when this run grew the letter (its `--time`'s UTC date, YYYY-MM-DD). No index or date is
ever typed, so none can be wrong. Every other entry points to the card that grew the
letter.

- **Root index line** (replaces spec L26934-26940's "root <n> made letters <L> (BIP-85
  BIP-39 application, English, 24 words, index <i>, …)"; code
  `crates/mr-codec/src/error.rs:656-667` `root_index_line`), in every kit whose role is
  `creator`, printed in every sitting's kit notes (first card, addendum, successor; C5 as
  amended): "root <n>: its plate names letters <list | no letter>; it has grown letters
  <entries> (BIP-85 BIP-39 application, English, 24 words, from the root's words and root
  <n>'s passphrase, typed from memory, none if it has none; it is written in no kit)".
  Each entry is one of: "<L> (index <i>, named on the plate)" (the root given; the plate's
  mask names <L>); "<L> (index <i>, added <date>)" (this run grew <L>); "<L> (index <i>,
  added on an earlier card: its date is in that card's notes)" (the root given; <L> not
  named; grown earlier); "<L> (index and date in the notes of the card that grew it)" (the
  root not given). A run given the root (`--root -`) reads the mask itself; a run without
  it leaves out "its plate names letters <list | no letter>; ". Without `--root-letters` a
  later card prints no root index line (`mr` cannot know a root exists). **One line per
  root** (MD37 (a), L216): a later card prints one index line per `--root-letters` value,
  root <n> from its `<n>:` and the bare list as root 1, each with its own letters (and,
  for the root given in the own-root form, this run's). A `--supersedes` run in the
  new-root form prints no index line for its `--root-letters` values: the roots they name
  are replaced (O22), and their letters stay only in part 1b and AT26b; it prints its new
  root's line, "root 1" (this run's `--root -` order, as master) (I4; builder r4 row
  6.11). **A root that has grown no letter** (MD35 (b), L216): its line reads "root <n>:
  its plate names letters <list | no letter>; it has grown no letter yet" (on a later card
  without the root, "root <n>: it has grown no letter yet", from a `none` value).
- **Seat parent's index line** (D3), in every kit whose role lists the parent: "seed <P>
  has grown letters <entries> (BIP-85 BIP-39 application, English, 24 words, from seed
  <P>'s words and its passphrase, none if it has none)", each entry "<L> (seat @<i>, index
  <idx>, added <date>)" (this run grew it), "<L> (seat @<i>, index <idx>, added on an
  earlier card: its date is in that card's notes)" (<P> given, grown earlier) or "<L>
  (seat @<i>; index and date in the notes of the card that grew it)" (<P> not given). A
  seat seed has no mask, so no entry is "named on the plate".
- **Grown-from line** (L192: the notes record "D grown from P"; a line of its own, typed
  into `lost-or-stolen --grown`, builder r2 5.3 (a), L210; its form MD42 (c), L223, and
  I10), in **every** kit's notes (MD31 item 5 (a); `mr lost-or-stolen` works from any
  kit, spec L23078) **(proposed)**: "grown-from: `--grown K=D --grown M=K` (K grown from
  seed D, seat @5; M grown from seed K, seat @7): give these flags, as printed, to `mr
  create` on every later card of this set and to `mr lost-or-stolen` on this set", one
  flag per seat of the new card grown from a seat seed, ascending by letter; "grown-from:
  no seed of this set is grown from a seat seed: give `--grown none`" when none is.
  Root-made seats are not in it: `--root-letters` and the root index lines record them
  (MD42 (c) names no root). A later card prints it from its `--grown` input and its own
  detection. The word "parentage" is never used for it: master's "parentage" is `mr
  verify`'s hot-child check (L210).
- **Later-card line** (I3; master's `later_card_line`, `error.rs:824-829`, spec
  L26955-26962, prints on a first card only; W-14 prints it on every card), in every kit
  whose role is `creator` **(proposed)**: "later cards are addenda or successors, with
  ordinary seeds or seeds grown from a seed of this set (this root grows one when given to
  `create` with `--root -` and without `--root-first-card`); root-made seeds are given by
  their words (…) or their keys; this set has <N> root(s): give `create` on every later
  card of this set these flags as printed: `<root values> <grown values><no-plate values>`,
  and `mr lost-or-stolen` on this set the `--root-letters` and `--grown` flags among them"
  (MD49 (a), L228: `lost-or-stolen` takes no `--no-plate`; its carriers read plates from
  `ms1@` items, §4.9). <root values> (MD37 (a), MD35 (b), MD38 (a), L216, L223): with
  one root, "`--root-letters <list>`", <list> every letter the root has grown, ascending,
  comma-separated, or `none` when it has grown none; with two or more roots, one
  "`--root-letters <n>:<list>`" per root, ascending <n>, each <list> that root's letters
  or `none`, every value on every later card (MD38 item 2 (a): a `<n>:none` value is
  printed here and taken on any later card); after a new-root successor, only its new
  root's value (above). <grown values> = the grown-from line's flags, or `--grown none`.
  <no-plate values> = " `--no-plate <L>`" per letter whose kits on this card hold no plate
  of it (this run's `--no-plate`, §4.7), ascending, or nothing (the GUI writes `--no-plate`
  from its plan on every card, §7.2 row 7). For j3b: "`--root-letters 1:B,C,D,G,H
  --root-letters 2:E,F --grown none`"; for j1: "`--root-letters B,D --grown none`". <list>
  changes from "every mask letter of every
  root of this run" to the letters each root grew: a mask letter that no seat takes (a
  warning now, §4.5) would make AT87c refuse the list on the next card, and a letter grown
  outside the mask would be left out. Every text that told users to copy 'every line
  "root … made letters …"' now points to this line (§4.8, §8.11).
- **Regrow line** (D7, H2 + H3), in every kit that lists a grown letter L: "your seed <L>
  is <root <n>'s | seed <P>'s> child (BIP-85 BIP-39 application, English, 24 words, <at
  index <i> | its index is in the notes of the card that grew it>): besides your plate
  <L>, plate <P> and its passphrase regrow it on the offline computer with `mr child
  [--parent -] --network <net> --letters <L> MR1_CARD`" (the bracket printed for a seat
  parent; the index clause by MD43 (b); the command is **(proposed)** today). For a
  grandchild (P itself grown from <Q>) it adds: "; so does plate <Q> (with its
  passphrase), through seed <P>, with the same command and plate <Q>" — the card's
  two-level walk finds P and then L in one run (§4.4; MD30 (a)), also when P's seat has no
  fingerprint on this card (a parent seat no shape of this addendum uses, or a sibling
  addendum's seat): the walk goes through it (MD36 (a), L216). **MR1_CARD** in the regrow
  line, and in G15 (§4.7), is this card only when seat @<i> (L's seat) has its fingerprint
  here. Otherwise the line reads "your seed <L>'s regrow line is in your kit notes for
  card <set id>: seat @<i> has no fingerprint on this card", where that card is the first
  of the chain, base card first, on which seat @<i> has a fingerprint (AT29's rule, §4.8;
  builder r4 row 6.9: a words run cannot name a second card, `--card` needs `--check`,
  `child.rs:53`; run in §4.8). Under MD41 (b) a parent's seat is never only on retired
  cards while its child is kept, so no retired-parent clause exists.
- **Journal** (D3 detail): the journal page (`mr procedure the-journal`, spec L21869-21890)
  gains the entry kind "seed <L> was grown from <P> at BIP-85 index <i>". Its setup page's
  "root made letters LIST", "copied from every line \"root … made letters …\" in the kit
  notes of this set's cards" (spec L24158-24160; `crates/mr-codec/src/fold_j_pages.in:399`)
  reads "the later-card line's flags, copied as printed from the kit notes of this set's
  newest card (`--root-letters …` and `--grown …`)".
- **Signer menus** cannot grow these seeds: "Signer menus do not reach index 270,028; a
  tool that takes an index is needed" (spec L20167; `mr procedure recovery-without-mr`).
  So "words from the creator's signer BIP-85 menu" (RF L40) is not a route; the Sitting
  build or `mr child` grows children. "Recovery without mr" step 3 (spec L20136-20141)
  reads index I from the notes of the card that grew L, or from the journal's entry "seed
  <L> was grown from <P> at BIP-85 index <i>" (MD43 (b); §8.6).

### 4.7 No-plate letters (Q15, D7 H1)

`create --no-plate <L>` **(proposed)**, repeatable: every kit whose role lists L holds no ms1
plate of L; it holds the regrow line and **G15**: "your seed <L> has no plate of its own
(`--no-plate <L>`): if its device is lost or broken, only plate <P> (held by <holder>) and
its passphrase regrow it, on the offline computer, with `mr child [--parent -] --network
<net> --letters <L> MR1_CARD`; if plate <P> is lost too, seed <L> is gone", MR1_CARD by
§4.6's rule (this card only when L's seat has its fingerprint here). For a grandchild
(P itself grown from <Q>), "only plate <P> (held by <holder>)" reads "only plate <P> (held
by <holder>), or plate <Q> (held by <holder'>) through seed <P>," and the last clause "if
plates <P> and <Q> are lost too, seed <L> is gone". For a root-made carried seat (a later
card not given the root; MD49 (a)), "only plate <P> (held by <holder>)" reads "only root
<n>'s plate (held by the creator)", <n> by its `--root-letters` value (the bare list's
root is root 1). Refused, exit 1, when L is not a grown letter of the run (found, carried
by `--grown`, or root-made: on a later card, in a `--root-letters` value): "`--no-plate
<L>`: seed <L> is not grown from a parent this run knows (found, carried by `--grown`, or
root-made by `--root-letters`): a seed with no parent needs its own plate" (MD49 (a),
L228: a holder who repeats the flag for a root-made H1 seed on a later card not given the
root is not refused). The later-card line prints the run's `--no-plate` flags (§4.6), so
the next card re-lists each such seat without a plate and prints G15 again; without them
an addendum re-lists every carried heir (`kits.rs:2415-2422`) with an ms1 plate that does
not exist (builder r5 row 6.11, journey M4). A `--no-plate <L>` copied for a seat this
card replaces or drops (<L> on a seat of a card given and on no seat of the new card) is
**dropped**, never refused, as a copied `--grown` value is (MD47 (b); RF L231, option (x)
of fold r6's choice), whether or not <L> is in a `--root-letters` value: the refusal
above, G15 and the later-card line do not read it, and G31 prints it back in its no-plate
clause, "no-plate given: <letters>, of which dropped (their seats replaced or dropped on
this card): <letters>" (§2.6). So the later-card line is copied whole, as every other text
says; the composed successor command leaves the flag out (§4.8). Any other <L> meets the
refusal above as written. A found seat's claim was checked by this run and a carried
seat's by the run that seated it (MD40 (b)), so G15 never names an unchecked plate (C2
cannot arise). Other backup strategies (device only for an independent seed, SD card,
other) are GUI profile data printed on the GUI's kit sheet only (Q15).

### 4.8 Later cards: growing on addenda and successors (L187-L188, L205; MD1 (a), MD23 (c))

Fold J's R-Q9 rested on one stated reason, the mask fixed in the root's words, which walk 2b
removes; R-Q3's "ordinary seeds on addenda" was practical (L187, from `DESIGN_fold_J.md`
§3.1 L961-1000). L188 amends both:

- **R-Q3 as amended.** An addendum's new seat is filled by an ordinary seed, or by a seed
  grown from any seed already on the chain, a root or a person's seat seed, at the sitting
  where that parent's plate is present (the Sitting's S4, §7.3; or a CLI run of `mr child`).
  Spec L20454-20457's "each filled by an **ordinary seed**: own entropy and its own ms1
  plate (R-Q3, R-Q9)" reads "each filled by an ordinary seed (own entropy and its own ms1
  plate) or by a seed grown from a seed of this chain (its own ms1 plate, or none with
  `--no-plate`; R-Q3 and R-Q9 as amended by W-14)". The reason clause at spec L20600-20601,
  "an addendum's new seats are ordinary seeds (R-Q3)", reads "an addendum's new seats are
  cold seats, never the hot seat (R-Q3)". `create` checks a grown new seat against its
  parent, which the run is given (MD40 (b), §2.4); the new seat's letter is fresh (§2.7).
  The other texts that say later cards take ordinary seeds read the same way:
  - §5e *New seats and replaced seats* (spec L22779-22783): "A new seat's seed (an
    addendum's) and a seed replacement's new seed are ordinary seeds: own entropy, own ms1
    plate (§5c "Making a lettered seed"); a new root's child is a root child" reads "… are
    ordinary seeds (own entropy, own ms1 plate, §5c "Making a lettered seed") or seeds grown
    from a seed of this chain (an addendum's new seat, or a seed replacement that follows
    no theft; own ms1 plate, or none with `--no-plate`); a new root's child is a root
    child".
  - The page "Adding a person (addendum)" (spec L22824-22848): "the new person gets an
    ordinary seed at a free letter and its own ms1 plate" reads "the new person gets an
    ordinary seed, or one grown from a seed of this set (`mr procedure
    making-a-lettered-seed`), at a free letter, and its own ms1 plate"; its step 3's
    "`--root-letters` with the letters from every line \"root … made letters …\" in the kit
    notes of this set's cards (the first card's, and each successor's made with `--root
    -`)" reads "the flags of the line \"later cards …\" in the kit notes of this set's
    newest card, as printed: its `--root-letters` values, its `--grown` flags (or `--grown
    none`) and its `--no-plate` flags" (MD37 (a), MD35 (b), MD49 (a); I3). ROOTLINES below
    stands for this phrase.
  - The page "Replacing a seat" (spec L22883-22890): the same step-3 sentence, plus "give
    the grown-from line's `--grown` flags whole, as printed: `create` drops the value of a
    seat you replace, and says so; add a value for the new seed only when it is grown and
    this run is given its parent (G28)" (MD47 (b); I5), and "give the `--no-plate` flags
    whole too, as printed: `create` drops the flag of a seat you replace, and says so"
    (RF L231, §4.7); "A new root may back the new seeds only when every seat your old
    root made is replaced" gains "; if this successor follows no loss or theft, your old
    root may grow them instead (`--root -` without `--root-first-card`)".
  - The later-card line and the procedures' "Later cards" paragraph: *The root plate's
    texts on later cards*, below.
- **R-Q9 as amended.** A root grows fresh letters at any sitting of its chain: its first
  card, an addendum, and a successor's seed replacements that follow no theft (L205). A new
  root still joins a set only on a successor that replaces every root-made seat (O22, AT22,
  unchanged).
- **Successor replacements** (MD23 (c), L205). A seed replacement on `create --supersedes`
  may be grown from a held seed or from this set's root. `mr` cannot tell a successor after
  a theft from another ("`mr` cannot tell a derived seed from a fresh one", spec
  L23072-23073), so every `--supersedes` run with a grown seed replacement (found: MD40 (b))
  prints G20 on stderr; after a theft O26 is unchanged (§4.9). **A replaced parent's
  children are replaced too** (MD41 (b), L223; C1): on `--supersedes`, a seat that is
  replaced or left off whose seed is the parent (found, or carried by `--grown`) of a kept
  seat's seed is refused, exit 1, no override, with **G29** (§2.6), <P> the replaced seed,
  <K> the kept child. Its remedy runs today: `--replace <@i>` is "repeatable; only with
  `--supersedes`" (`mr create --help`). So every kept grown seat's parent fills a live
  seat, and the closure (§5.5) and `T_c` (§4.9) never meet a parent that fills no seat.

**`create --root -` on a later card** has two forms, told apart by `--root-first-card`:

| | Own-root form (no `--root-first-card`) | New-root form (`--root-first-card`) |
|---|---|---|
| Taken with | `--addendum-to`; `--supersedes` | `--supersedes` only (O22), as master |
| `--root-letters` | required, else G24; one value per root of the set, or the bare list of a one-root set (*The per-root `--root-letters`*, below) | required (master, spec L22261-22266); in either form, only the union of its values is read |
| The root's identity | checked: which root it is, by key, then G21, G22 (below) | T10 over every letter B … P (§4.5), AT25 |
| Its new seats | the seats the run adds and its seed replacements, each at a fresh letter; T20c/T20r against `--keys` as on a first card, each new seat of a creator, heir or gift role expected of the roots given (§4.5, MD46 (d)) | master's rules (spec L22213-22239) |
| AT22 | does not apply | master's, with one more way out (below) |
| T25/AT23 attestation | none | master's |

The texts, in spec order; every new text and command in them is **(proposed)**:

- **"The root stays 'first card only'"** (spec L22205-22212) and **AT21** with every form of
  it (spec L22441-22571; `crates/mr-codec/src/chain_text.rs:1864`, `:1885`, `:1897`) are
  **deleted**, with their 16 TRACE rows (§8.8). The bullet becomes: "**A root grows at any
  sitting of its chain** (R-Q9 as amended by W-14). `create --addendum-to` or `create
  --supersedes` given `--root -` without `--root-first-card` is this set's own root
  growing fresh letters for the seats the run adds or replaces."
- "**The same old root is never given again**" (spec L22240-22241) reads "**An old root is
  given again only in the own-root form**: in the new-root form T10 refuses it whenever a
  card it made a seat of is given".
- **The root plate's texts on later cards** (builder r2 row 2.12). Every text that tells
  the creator never to give the root to `create` after its first card's sitting is false
  once the own-root form exists. Each reads as follows; "a re-run at the first card's
  sitting is the same first card" stays wherever it was, since a root is still given with
  `--root-first-card` only at its first card's sitting (T25/AT23, T10):
  - The **root-plate note** (spec L14853-14866; `crates/mr-codec/src/error.rs:647-652`
    `root_plate_note`), its last sentence, "Never give it to `create` after this first
    card's sitting (a re-run at that sitting, after a failed check or to print a plate's
    string again, is the same first card)", reads "Give it to `create` again only on a
    later card of this set, to grow seeds for the seats that card adds or replaces
    (`--root -` with `--root-letters`, without `--root-first-card`); never with
    `--root-first-card` after this first card's sitting (a re-run at that sitting, after a
    failed check or to print a plate's string again, is the same first card)". Its
    sentence "On the offline computer, `mr child`, the plate typed at its prompt, prints
    the words of the seeds it made, which are what you load" (spec L14857-14859;
    `error.rs:649`) reads, since a bare run prints only the plate's named letters and a
    root may grow more (builder r3 row 2.15): "On the offline computer, `mr child` with a
    card of this set, the plate typed at its prompt, prints the words of the seeds it grew
    that the card holds (without a card, give `--letters` from the line \"root <n>: … it
    has grown letters …\" in these notes), which are what you load".
  - The recipe's root-plate clause (`member --for-spend`; spec L28343-28349;
    `crates/mr-codec/src/handout.rs:1265`), "on the offline computer, `mr child`, the plate
    typed at its prompt, prints the words of the seeds it made", reads "on the offline
    computer, `mr child` with this card, the plate typed at its prompt, prints the words of
    the seeds it grew that this card holds" (builder r3 row 2.15).
  - The **default label** paragraph (spec L15013-15028): its "the procedure is to try each
    plate in turn (`mr child` prints the letters a plate makes)" (L15014-15015) reads "the
    procedure is to try each plate in turn (`mr child --check` with a card of the set and
    a root's letters exits 0 only with that root's plate, §5c \"Restoring from the root
    plate\")" (builder r3 row 2.15); and its "… never give it to `create` after
    its first card's sitting. That last clause keeps the \"first card only\" instruction,
    the sitting's re-runs inside it (a plain instruction, which `create` asks the user to
    confirm with `--root-first-card`, and which T10 checks against every card given, §5e;
    the same root is never given to a later card, design note R-Q9)", reads "… give it to
    `create` again only on a later card of this set, without `--root-first-card`. That
    last clause keeps the \"first card\" instruction for a root given as a new root, the
    sitting's re-runs inside it (a plain instruction, which `create` asks the user to
    confirm with `--root-first-card`, and which T10 checks against every card given, §5e);
    on a later card of its own set the root is given in the own-root form, whose letters
    G21 and G22 check against the cards (§5e, R-Q9 as amended by W-14)". The default
    label itself (L15008-15009) names no `mr` verb and is unchanged.
  - The **plain label** (`--root-label-set-id`; spec L15033-15043; `error.rs:628-632`
    `plain_label`), its last clause, "first card only (a re-run at the first card's
    sitting, after a failed check or to print a plate's string again, is the same first
    card): never give this to `create` again", reads "give this to `create` again only on
    a later card of this set, without `--root-first-card` (a re-run at the first card's
    sitting, after a failed check or to print a plate's string again, is the same first
    card)".
  - The page "Where each item is stored", the root plate (spec L19926-19935;
    `crates/mr-codec/src/root_procedures.in:504-513`): "The first card's kit notes (its
    root-plate note) say never to give it to `create` after its first card's sitting (a
    re-run at that sitting is the same first card, which `create` asks you to confirm with
    `--root-first-card`; a later card takes no root but a new one, on a successor that
    replaces every seat the old root made), that …" reads "The first card's kit notes (its
    root-plate note) say to give it to `create` again only on a later card of this set, to
    grow seeds for the seats that card adds or replaces (`--root -` without
    `--root-first-card`; a re-run at the first card's sitting is the same first card, which
    `create` asks you to confirm with `--root-first-card`; a new root joins a set only on a
    successor that replaces every seat the old root made), that …".
  - §5c *Root mode*'s later-card sentence (spec L14583-14589): "later cards are addenda or
    successors (§5d), with ordinary seeds; root-made seeds stay ordinary seeds given by
    their words or keys; a root is given to `create` only at its first card, or, as a new
    root, at a successor that replaces every seat the old roots made (§5e)" reads "later
    cards are addenda or successors (§5d), with ordinary seeds or seeds grown from a seed of
    the set; root-made seeds are given by their words or keys; a root is given to `create`
    at its first card, on a later card of its own set to grow fresh letters (the own-root
    form, §5e), or, as a new root, at a successor that replaces every seat the old roots
    made (§5e)".
  - The **later-card line** of the creator's notes (spec L26955-26962; `error.rs:824-829`
    `later_card_line`; master prints it on the first card only): §4.6's text, on every
    card, with every flag the next card takes (I3).
  - The procedures' **"Later cards"** paragraph ("Restoring from the root plate"; spec
    L20050-20054; `root_procedures.in:625-629`): "**Later cards** are addenda or
    successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure
    replacing-a-seat`); give `create` `--root-letters` with your root letters on each.
    Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their
    keys; …" reads "**Later cards** are addenda or successors, with ordinary seeds or seeds
    grown from a seed of this set (`mr procedure adding-a-person-addendum`, `mr procedure
    replacing-a-seat`, `mr procedure making-a-lettered-seed`); give `create` ROOTLINES, and
    `--root -` without `--root-first-card` when the root grows a seed there. Root-made
    seeds are then given by their words (steps 1 to 2) or by their keys; …".
  - Kept, each read: the page "A new set when letters run out" (spec L22908-22909: "A seed
    a root made carries only as an ordinary seed, given by its key: never give the old
    root to `create`"; a new set is not the root's own chain), and §7 *Root mode: day-0
    checks*' definition of **the first card** (spec L27104-27125: the run in which a root
    is first given on a network, or its re-runs; the own-root form is never a root's first
    card).
- **G23** (usage, exit 2, before any prompt): `--root-first-card` with `--addendum-to`:
  "`--root-first-card`: an addendum is never a root's first card. To grow seeds here from
  this set's root, leave the flag out and give `--root-letters`; a new root joins a set
  only on a successor (`--supersedes --root - --root-first-card --replace …`)".
- **G24** (usage, exit 2, before any prompt): `--root -` in the own-root form without
  `--root-letters`: "`--root` on a later card needs `--root-letters`: the `--root-letters`
  values of the line \"later cards …\" in the kit notes of this set's newest card, as
  printed (one value per root; `none` for a root that has grown no letter yet), and its
  `--grown` flags. A new root on a successor takes `--root-first-card` too" (MD37 (a),
  MD35 (b), L216; I3). A `none` value satisfies it.
- **T25/AT23** (spec L22308-22332): `--root -` without `--root-first-card` stays a usage
  refusal on a first card (no `--addendum-to`, no `--supersedes`). AT23's sentence "To add
  to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a
  set only on a successor that replaces every seat the old root made (`--supersedes --root
  - --root-first-card --replace …`)" reads "To add to an existing set use `mr create
  --addendum-to`, with ordinary seeds or with seeds this set's root grows (`--root -
  --root-letters …`, without `--root-first-card`); a new root joins a set only on a
  successor that replaces every seat the old root made (`--supersedes --root -
  --root-first-card --replace …`)". AT24's help adds: "Leave it out when the root is this
  set's own root on a later card (`--addendum-to`, or `--supersedes` growing seed
  replacements from it)".
- **The own-root check**, in T10's place in *Root mode: order of the run* (right after the
  chain, before the "has no key" refusal). With c_L = grown(root, coin, L) for every L in
  B … P (at most 15 walks, §4.2). "A listed letter matches" below means: a seat of the
  **live chain** (the live base card and each addendum of it given; never a seat only a
  retired card has) has it with a fingerprint (not `00000000`), and c_L's master
  fingerprint equals it (I4). Per root (MD37 (a), L216; MD38 (a), L223):
  - **Which root it is.** The given root is root <n> when a letter of root <n>'s value
    matches; the bare list is root 1's. When letters of two values match, it is the root
    with the most matching letters, the lowest <n> on a tie, and G22 below then refuses on
    the other value's matching letter; when no value matches and exactly one `<n>:none`
    value is given, it is root <n> (the `none` warning below); with two or more `<n>:none`
    values and no match, the no-match G21 below gains "; roots <n> and <m> have grown no
    letter: on this run give `none` for only the root whose plate you type" (MD38 item 3
    (a)). In (ii) a passphrase slip is caught by AT28; a wrong plate typed for the `none`
    root at both runs is not: from that card on, it is root <n>, and the notes' "root <n>"
    names it (MD35 (b) accepted the unchecked first growth; the memo's corrected reason).
  - **G27**, exit 1, no override (I4; builder r4 row 6.11): root <n>'s value is not `none`
    and no letter of it is on a seat of the live chain: "root <n> fills no seat of the live
    chain: every seat it grew has been replaced, as `mr lost-or-stolen` does when a root
    plate is stolen; a replaced root never grows a seed again (O22; after a loss or theft,
    O26). Type the root plate the newest card's notes name, or grow from another seed of
    this set, or make an ordinary seed". So a root whose seats were all replaced (a
    stolen root, O22) is never taken again, retired cards given or not.
  - **G21**, exit 1, no override, some letters of root <n>'s value match and one does not,
    or the run gives a single value (the bare list, or one `<n>:` value) and a letter of it
    does not match: "root <n> did not make letter <L>
    with this passphrase: seat @<i> of card <d> has fingerprint <fp>, and root <n>'s child
    <L> has <fp'>. Check root <n>'s plate and passphrase, and the letters of
    `--root-letters`; a new root joins a set only on a successor, with
    `--root-first-card`". The first such letter, ascending; for it, the first card in the
    run's order and the lowest seat.
  - **G21**, exit 1, no override, two or more values and no letter of any value matches
    (the memo's text): "the root given made none of the letters of `--root-letters` with
    this passphrase: check its plate and passphrase, and each `--root-letters <n>:…`
    against the lines \"root <n>: … it has grown letters …\" in the newest card's notes".
  - **The `none` warning** (MD35 (b)), in G21's place when the given root's value is
    `none` (the bare `none`, or `<n>:none`): it has no letter to compare, so stderr:
    "warning: `--root-letters <n>:none`: no card of this set was grown from root <n>, so
    this run cannot check its plate or passphrase; this card's root check (AT28) is the
    first" (with the bare `none`: "`--root-letters none`" and root 1). Nothing was grown
    under the day-0 passphrase, so no seed is lost to a misremembered one; from this run on
    the rehearsal line tests the passphrase the seeds are grown with (memo, MD35 (b) item 4).
  - **G22**, exit 1, no override: a seat of a chain card given whose fingerprint is c_L's
    for an L not in root <n>'s value: "seat @<i> (letter <L>) of card <d> is root <n>'s
    child, and `--root-letters` leaves <L> out of root <n>'s letters: copy the letters
    again from the line \"root <n>: … it has grown letters …\" in the kit notes of this
    set's newest card". The lowest such letter. It runs unchanged after the `none` warning:
    it still refuses another root's plate whose children sit on the chain.
  - Passing both, the typed root letters are checked against the cards, which master's
    typed `--root-letters` alone never is (O31's limit, spec L22295-22296). Every seat of
    a chain with a grown seat has a fingerprint (G9, T12), except a `00000000` record
    (warned, not refused, spec L2866-2870) and a seat no shape of the card uses (spec
    L20483-20516); neither matches, and neither is found grown (§2.4 step 2; I15). A
    wrong plate or passphrase matches no value (G21, exit 1), and every printed check is
    literal (AT28 below), so no hand-filled list can leave a seat out (memo, MD37 advice
    lens).
- **AT26** (spec L22333-22337; `crates/mr-codec/src/app/create/rootrun.rs:833`): "root <n>
  has now made letters <list>; it makes no other card" reads "root <n> has now made letters
  <list>", <list> the letters of root <n>'s `--root-letters` value and the letters this
  run's root fills, ascending; when <list> is empty, "root <n> has made no letter" (MD35
  (b)); "root <n>: you attested this is its first card on <network>" prints only with
  `--root-first-card`.
- **`--root-letters` help and usage, AT87c, AT26b** (spec L22247-22306;
  `chain_text.rs:2005`, `:2021`, `:2127`, `:2132`): each 'every line "root … made letters
  …" in the kit notes of this set's cards (the first card's, and each successor's made with
  `--root -`)' reads ROOTLINES (MD37 (a); I3: the later-card line of the newest card, which
  prints every value on every card, §4.6). AT26b also prints in the own-root form, its
  <list> the run's values as part 1b prints them, and its condition names a root with no
  value too ("… names a letter not in root <n>'s value, or a root <n> that has no value
  here"). So do the procedure pages that quote the line
  (`crates/mr-codec/src/fold_j_pages.in:198`, `:290`, `:339`, `:399`) and AT21's former
  option text in AT47 line 10 (spec L23805-23811). Each full new text: §8.11.
- **The per-root `--root-letters`** (MD33 (c) with MD37 (a), MD35 (b)'s `none`; L216)
  **(proposed)**, on `create` and `mr lost-or-stolen` alike:
  - **Forms.** The bare `--root-letters <L>,<L>…` stays (today's grammar) and means a
    one-root set, its root 1; the bare `--root-letters none` is that root with no letter
    grown yet (MD35 (b): taken alone, as `mr root --letters none` is, C1). A set with two
    or more roots gives `--root-letters <n>:<L>,<L>…`, repeatable, one value per root of
    the set, <n> the root's number in the notes' line "root <n>: …" (a whole number from
    1), and `<n>:none` for a root that has grown no letter. Letters B … P, either case, a
    letter twice in one value counted once (today's rule). The GUI passes one value per
    root (the bare list for a one-root set, which every Guided set is: R6, MD7 (a)).
  - **Usage refusals** (exit 2, before any card is read or any prompt): `none` with a
    letter in one value, "`--root-letters none` names no letter: give it alone" (MD35 (b);
    for `<n>:none,…`, "`--root-letters <n>:none` names no letter: give it alone"); a
    letter in two values, "`--root-letters`: letter <L> is in the lists of roots <n> and
    <m>: one letter is one seed" (MD37 (a)); any other value, the parser's text "invalid
    value for '--root-letters <[N:]L,…>' at position <k> (not echoed): give root letters B
    to P, comma-separated, or `none`; with two or more roots, one `--root-letters
    <n>:<letters>` per root" (the value name and reason widen today's `<L,…>` and
    `ROOT_LETTERS_VALUE`, `chain_text.rs:2155`); the bare list given twice, or with an
    `<n>:` value, "`--root-letters`: give one bare list (a set with one root) or one
    `<n>:<letters>` per root, not both", and one <n> given twice, "`--root-letters`: root
    <n> is given twice: give one value per root" (MD38 item 1 (a): a repeat is a copying
    slip, refused, never merged); values that skip a root number (an `<m>:` value with no
    `<n>:` value for some n < m), "`--root-letters`: root <n> has no value: give one value
    per root, 1 … <N> (`<n>:none` for a root that has grown no letter yet)" (I3; builder
    r4 row 6.5: leaving out the highest-numbered root stays detectable only by the
    later-card line's root count and G31's echo).
  - **What reads the union, what reads each root.** The union of every value's letters is
    master's `--root-letters`: root-made seats, AT87c, AT26b's <seats>, AT29, AT22, the
    new-root form, the closure (§5.5) and `mr lost-or-stolen` (`T_c`, carriers, AT87; so
    naming `root` stolen still marks every root's letters, and nothing narrows) read it
    unchanged; a `none` value adds no letter. Each root's own value is read by the own-root
    check (G21, G22, G27), AT26, the index lines and the later-card line (§4.6), the
    regrowers (§2.4 step 4), AT28 and the successor's rehearsal line (below).
  - **Part 1b** (§5e *The new-root form of the successor command*, L22404-22408; AT47's
    part 1b, L23812-23813): it echoes the run's values as given, " `--root-letters
    <value>`" per value, the bare form bare, `<n>:` values in ascending <n>, each list in
    capitals, ascending, comma-separated, or `none` (memo: "AT47's printed successor
    command echoes the per-root values"); in the own-root form (an addendum run, so
    AT18's) " `--root -`" follows the values (*The composed successor command*, below).
  - **Today** (mr built from this branch; j1 and j3b as in §4.4, their strings from `bash
    design/w14-tools/childcheck.sh card <run>`):

```
$ mr create --network testnet --addendum-to "<j1 strings>" --root-letters none
error: invalid value for '--root-letters <L,…>' at position 7 (not echoed): give root letters B to P, comma-separated
(exit 2)
$ mr create --network testnet --addendum-to "<j3b strings>" --root-letters 1:B,C,D,G,H --root-letters 2:E,F
error: invalid value for '--root-letters <L,…>' at position 7 (not echoed): give root letters B to P, comma-separated
(exit 2)
$ mr create --network testnet --addendum-to "<j1 strings>" --root-letters B --root-letters D
error: the argument '--root-letters <L,…>' cannot be used multiple times
(exit 2)
```

  (clap's "For more information, try '--help'." and usage lines omitted.) So every new
  form is **(proposed)**; the bare list runs as today.
- **AT22** (spec L22572-22603): unchanged in the new-root form; its first form gains, at
  its end: ", or, if this successor follows no loss or theft, grow <replaced seats> from
  your old root instead: run again with your old root's plate and without
  `--root-first-card`". Its role-keyed parts: §2.9.
- **AT28 and the successor's rehearsal line** (spec L22605-22641, L22658-22679;
  `chain_text.rs:2041`, `:2053`; MD33 (c) with MD37 (a), L216): one literal command per
  root plate, each with that root's letters, so no printed command fails as printed and
  no hand-filled list can leave a seat out (memo, MD37 advice lens).
  - **<root n's letters>**: every letter of the new card that is in root <n>'s
    `--root-letters` value or that this run's root <n> grows (the own-root form), and
    every letter that the run's `--grown` values or detection grow from a seat of one of
    those letters (the grown-from line's letters, §2.8; the root's two-level walk checks
    them), in capitals, ascending, comma-separated (the bare list's root is root 1).
  - **When they print** (master's conditions, read per root): AT28 prints when the run is
    given `--root-letters` (a `none` value counts: MD35 (b), so the run that first grows a
    seat from such a root prints its check) and the new card has a seat other than `@<h>`
    whose letter is in some <root n's letters>; a root whose <root n's letters> is empty
    is not named (master's rule, spec L22626-22630: its run would check no seat).
  - **AT28's text**: "before you engrave this card or deposit anything: take out each root
    plate below in turn and run its command, typing that plate at its prompt: <root
    commands>; each run must pass. If a run fails, a key was exported with a passphrase or
    from another seed: export it again with none and run `create` again. Then put each
    root plate back", <root commands> one per named root, ascending <n>, joined by "; ":
    "with root <n>'s plate, `mr child --check --network <net> --letters <root n's
    letters> <new card strings> <chain cards>`". For j3b's two roots (the memo's example):
    "with root 1's plate, `mr child --check --network <net> --letters B,C,D,G,H <new card
    strings> <chain cards>`; with root 2's plate, `mr child --check --network <net>
    --letters E,F <new card strings> <chain cards>`". With the bare list: "with root 1's
    plate, …".
  - **The successor's rehearsal line**: "rehearse yearly, on the offline computer, each
    root plate named here in turn, its ms1 string at the prompt and that root's passphrase
    from memory (none if it has none): <root commands>; each run must exit 0 (it prints no
    words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none
    of them and deposit nothing more to this card's shapes; <the procedure pointer
    \"Rehearsing the root\">. Then wipe the offline computer: <the wipe line>", <root
    commands> as AT28's with MR1_CARD for "<new card strings>" and, as AT28, "`--card
    <each other live card of the chain>`" for <chain cards> (MD39 (a) with AT28's chain
    cards, L223; builder r4 row 6.8: a root seat the addendum's shapes do not use has no
    fingerprint on the addendum alone, and takes it from the chain, spec L20483-20516).
    Master's clause 'a letter this card replaced prints "letter <L>: replaced on this
    card"' is dropped: each command names only letters on this card, so AT27 never prints
    in it (§4.4). It prints, as the last line of each `creator` kit's notes, on every
    `--addendum-to` or `--supersedes` run given `--root-letters` and without
    `--root-first-card` whose card has a seat other than `@<h>` in some <root n's
    letters>, so the seats a root grows on an addendum or in the own-root form are
    rehearsed yearly too (master prints it only on a `--supersedes` run without `--root -`,
    spec L22658-22661). A new-root successor prints the first-card line for its new root
    instead, as master. The chain form runs today (j1 as both the card and its own chain
    card; an addendum fixture is owed to the spec PR):

```
$ mr child --check --network testnet --letters B,D --card <j1> MR1_CARD      # card: j1, plate: FX1
this root makes letters B and D
seat @0 letter B: child of this root at index 274147: matches
seat @1 letter D: child of this root at index 274161: matches
letter B: matched
letter D: matched
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
(exit 0)
```
  - **A regrower that is a seat seed** (r3's text, MD25 (a)): for each independent seat
    seed that is the regrower of a grown seat of the new card, one more command, "with
    seed <P>'s plate, `mr child --check --parent - --network <net> --letters <its grown
    letters> <new card strings> <chain cards>`" (MR1_CARD in the rehearsal line), <its
    grown letters> the new card's letters whose regrower it is. A root-made seed that grew
    a grandchild needs no command of its own: the root's two-level walk checks the
    grandchild (§4.4; MD30 (a)).
  - The parenthesis 'the lines "root … made letters …" in the kit notes of the first card
    and of each successor made with `--root -` say which root made which' is dropped: each
    command names its root. Run today: §4.4's j3b runs are these two commands' first-card
    forms (FX3 `--letters B,C,D,G,H`, FX4 `--letters E,F`), both exit 0.
- **AT29** (spec L22642-22656): as §2.9; for a grandchild seat (MD36 (a), L216: <chain
  cards> dropped), "`mr child --network <net> --letters <L> <card strings>`", <card
  strings> the strings of the first card in the run's order (the `--supersedes` or
  `--addendum-to` card, then each `--card`) on which seat @<i> has a fingerprint, bare (a
  positional). AT29 prints with AT76, before the new card exists (spec L21685-21695,
  L22725-22731), so it names a card the run was given; the grandchild matches there by
  its own fingerprint, and its parent's seat on that card (an addendum repeats every seat
  of its parent, spec L22682-22683; a sibling addendum's seat is carried, §2.8) either
  matches or has no fingerprint and is walked through (MD36 (a)). So it runs as printed: no
  `--card` (which `mr child` takes only with `--check`, `child.rs:53`, builder r3 row 6.3),
  and §5d's <card strings> (the live base card, spec L21570-21572) would lack a seat an
  addendum added. A depth-1 root-made seat keeps master's form, `mr child --network <net>
  --letters <L>`, with no card. The form runs today (the grandchild walk through it is
  proposed), `bash design/w14-tools/childcheck.sh <mr> j1 FX1 --network testnet
  --letters B`, words line elided:

```
$ mr child --network testnet --letters B MR1_CARD      # card: j1, plate: FX1
this root makes letters B and D
seat @0 letter B: child of this root at index 274147: matches
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
  stderr: <child B's 24 words>
  stderr: these words carry no passphrase: load them with none, and export their keys with none
(exit 0)
$ mr child --network testnet --letters D --card <j1> MR1_CARD      # card: j1, plate: FX1
  stderr: error: the following required arguments were not provided:
  stderr:   --check
(exit 2)
```

  (The second run, `--card` in a words run, is why the regrow line and G15 name the first
  chain card that has the seat's fingerprint instead of this card, §4.6; builder r4 row
  6.9.)
- **AT27**: §4.4. **AT20**: deleted (§4.4). **T12/AT31** (spec L22703-22708): unchanged.
- **The composed successor command** (spec §5d *The successor command*, L21603-21649, the
  one command every row prints, AT18 line 4 and AT47 included, spec L21559-21562; builder
  r5 row 6.9: as printed, AT18's room successor carried no `--grown` and G30 refused it).
  Part 1b adds " `--root -`" after its values when the run was given `--root -` without
  `--root-first-card` (the own-root form: an addendum run, so AT18 only). A new **part 1c**
  follows part 1b in every composed command: " `--grown <L>=<P>`" for each `--grown` value
  of the run, as given, ascending by <L>, or " `--grown none`" when the run was given
  `--grown none` (G30 is met; a value for a seat in <R> is dropped by the successor run and
  printed back, MD47 (b)); `mr lost-or-stolen`'s form, §4.9. "What \"…\" stands for" adds,
  before "Never a `--replace`": "for each seat part 4a adds that a `--grown` value names,
  its parent seed in `--seeds` (G28); the `--no-plate` flags of the line \"later cards …\"
  in the kit notes of this set's newest card, as printed, but for a letter whose seat is in
  <R>" (MD49 (a)). AT18 line 4 (spec L22735-22738) reads "part 1b when the run was given
  `--root-letters`, part 1c, part 4a". The seats part 4a adds are new on this card (§2.4),
  so with " `--root -`" the room successor checks them as §4.5's expected set and mints
  the root's child as grown, inside the root's closure; without it a seat the root grew
  would be minted as an ordinary seed, and an AT18 addendum ends at step 7, before any
  grown seat is checked.
- **Kit sheets of a later card** (spec L21895-21902): a grown new seat is a new seat; its
  ms1 plate is listed, or none with `--no-plate` (§4.7).
- **`mr procedure adding-a-person-addendum`**: step 1's pointer to the grown route (§3.7).

### 4.9 Loss and theft with grown seeds (L205; O26; stale-base audit §2 items 9, 10, 13)

Every new text, flag and command in this section is **(proposed)**.

- **O26 unchanged** (spec L23069-23073): every seed made after a theft is new entropy. The
  successor `mr lost-or-stolen` prints (AT47) grows nothing: its new seeds are ordinary
  seeds, or a new root's children (O22), as today.
- **Compromise is transitive** (spec L23053-23064 already makes every BIP-85 child of a
  compromised seed compromised): a stolen seat seed compromises its grown children and
  grandchildren; a stolen root, its children and theirs. Cards record no seed's parent (D3,
  L84; fold J's O29 for a root's letters), so `mr lost-or-stolen` reads which seats are
  grown from the kit notes' grown-from line (§4.6; L205, L210): `--grown <L>=<P>`
  **(proposed)**, repeatable, one value per flag, the same grammar as `create --grown`
  (§2.4 step 3; `none` is taken alone, with §2.4's refusal beside a value, and names no
  seat, so a later-card line is copied whole). A value applies, by letter, to every seat of
  letter <L> on every card given, live or retired: a letter is one seed in a chain (AT15;
  MD42 (c)). G32's four refusals apply (usage, exit 2; builder r5 row 6.13), the first
  reading "`--grown <L>=<P>`: no seat of the cards given has letter <L>: give the `--grown`
  flags of the grown-from line in your kit notes, as printed", and so does <P> on no seat
  of the cards given: "`--grown <L>=<P>`: no seat of the cards given has letter <P>: give
  the `--grown` flags of the grown-from line in your kit notes, as printed" (a mistyped
  letter would otherwise apply to no seat and narrow `T_c` with no refusal, the I3 class;
  no value is dropped here: this verb has no new card). The invocation (spec L23079-23085)
  gains `[--grown <L>=<P> …]`. Today a second
  value without its own flag is a positional item and fails: `mr lost-or-stolen <j1> root
  @1=root --root-letters B,D --network testnet --height 2800000 --time 1793000000` prints
  "mr: `@1=root` is not an item: name `root`, `@<i>`, …" and exits 2 (I10; hence "one
  value per flag", and the grown-from line prints the flags).
- **`--root-letters` on `mr lost-or-stolen`** (MD37 (a), L216): the same forms as
  `create`'s (§4.8 *The per-root `--root-letters`*), read as their union, as today, so
  naming `root` stolen still marks every root's letters and nothing narrows. AT34 (spec
  L23301-23306; `crates/mr-codec/src/lost_text.rs:101`) reads "`root` needs
  `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the
  kit notes of this set's newest card, as printed (one value per root, as `--root-letters
  B,C,D` for one root), or copy them from the journal's setup page; without them `mr`
  cannot tell which seats the root made". AT87's quote (spec
  L23349-23356; `lost_text.rs:185`) and the gone seat's <why> (L23561-23564;
  `lost_text.rs:602`) take the same phrase; AT47's part 1b echoes the run's values (§4.8)
  and its root line's "added after `--root-letters <rl>`" (L23833-23836) reads "added after
  part 1b's `--root-letters` values". Full texts: §8.11.
- **The thief's keys** `T_c` (spec L23365-23373): after today's seats, add every seat of
  `c` whose letter a `--grown` value names as grown from a letter already in `T_c` (a
  plain item's letter, or any letter of `--root-letters` when `root` is named plain); then
  once more over the letters just added (the second level, L192). Under MD41 (b) every
  kept grown seat's parent fills a live seat, so following letters seat by seat on `c`
  reaches every descendant (C1).
- **Carriers** (spec L23376-23393): a seed `--grown` names grown from seed <P> has, as
  plates, its own ms1 plate only when an `ms1@` item names it (as a root-made seed has
  today) and every plate of <P> (it regrows from them) (MD31 item 8 (a)).
- **AT41** (spec L23597-23606): its <list> includes the grown seats `T_c` adds; text
  unchanged. **AT42** (spec L23607-23624): the `signer@<i>` form's "or, if a root made <L>
  (your kit notes' line \"root <n> made letters …\" lists <L>), from the root plate on the
  offline computer" reads "or, if <L> is grown (your kit notes' grown-from line names it),
  from its parent's plate, or its regrower's plate through its parent, on the offline
  computer"; the other forms are unchanged.
- **The threat table** (spec L23031-23041), three rows:
  - "an ms1 seed plate", stolen: "an urgent successor replacing that seat and every seat
    grown from its seed (the kit notes' grown-from line); sweep the shapes that use them";
    lost and declined: "…; a successor when convenient replacing that seat and every seat
    grown from its seed" (MD41 (b)).
  - "a signer holding a seed", stolen: as the plate row; lost and declined: "restore a
    signer from the seed's ms1 plate, or, for a grown seed, from its parent's plate (for a
    seed a root made, the root plate) on the offline computer".
  - "the root plate" (L23040), stolen: "an urgent successor replacing every root-made seat
    and every seat grown from a root-made seed (in effect a new seed set), with ordinary
    seeds or a new root (O22)".
- **AT47** (spec L23700-23830): <R> includes the grown seats `T_c` adds. The **letters step**
  (L23726-23745) is unchanged: each seat of <R> takes the lowest fresh letter, and since no
  seed after a theft is grown (O26) it needs no notion of parents; it still skips A when
  the root line's conditions hold. The **root line** (L23823 ff.): <list> stays the
  root-made seats of <R>; a grandchild seat in <R> is not root-made, so it gets an ordinary
  seed (MD31 item 7 (a)). The command prints **part 1c** (§5d *The successor command*, as
  §4.8 amends it; builder r5 row 6.9): the run's `--grown` values as given, " `--grown
  none`" when it was given `none`, or " `--grown GROWN_FROM`" when it was given no
  `--grown`, the text after the command then adding "GROWN_FROM the flags of the line
  \"grown-from: …\" in the kit notes of this set's newest card, as printed" (today's part
  1c printed `--grown none` then, asserting what the run was never told). A value whose
  letter an earlier successor replaced (a retired card the run was given) is printed and
  dropped by the successor run (MD47 (b)), so the command runs as printed, and the
  successor run's guardrail and closure see the kept grown seats (MD24 (a)) and G30 is met.
- **Pages** (spec §5f procedures): `something-is-lost-or-stolen-first-steps` (L23944 ff.):
  after "with every card in your kit (…)", it adds "and, if your kit notes have a line
  \"grown-from: …\", its `--grown` flags, as printed, from the notes of every card of this
  set you hold (each value once; give `--grown none` only when no card's line names a
  seed)" (I3: an older card's line names seeds since replaced; TX6: an older card's values
  and a newer card's `none` would otherwise both be given);
  `a-seed-plate-or-signer-is-stolen` (L23980 ff.): "Every seat that seed fills is
  compromised" adds ", and every seat grown from it (the grown-from line)"; its step 4
  ("from new entropy, never derived from a seed you hold") is unchanged;
  `the-root-plate-is-stolen` (L24042-24068): step 1's command gains " `--grown
  GROWN_FROM`", "GROWN_FROM the `--grown` flags of the grown-from line in your kit notes,
  as printed, if it has one"; its "Do not give it to `--root` (T10 refuses it)"
  (L24066-24068) reads "Do not give it to `--root` (`create` refuses it: T10 as a new
  root, G27 as this set's own root)", and the page adds "a root stolen while it has grown
  no letter leaves no trace `mr` can read: on later cards, never type that root at
  `--root`" (I4).

---

## 5. Refuges and cards

### 5.1 A refuge is a shape on a shared card chain (Q1)

One Refugium = one card chain (base card + addenda, fold J, spec §5d L20385 ff.) holding up
to 8 shapes over one seat list (spec L22527). Each shape is one refuge. A second chain only
when a seed set is kept apart on purpose, or past 8 refuges, 16 letters per holder or 32
seats. The TERMS wording becomes "one refuge = one shape (its descriptor) on a card"
(RF L132).

### 5.2 Refuge names (Q17)

A `--shapes` block **(proposed)** takes a line `name <text>` (MD15 (a), L200): <text> is 1
… 40 characters, none a control character, with no leading or trailing space, and no two
blocks of one run share a name. Refusals, exit 1, in the `--shapes` file's own form,
"`--shapes` line <n> (block <k>): <why>" (`crates/mr-codec/src/app/create/shapes.rs:119-120`
`at_line`; <n> the file's line, counted from 1, `:87`; <k> the block, counted from 0), at
the block's `name` line (MD15 (a), L200; the first three texts MD31 item 1 (a), L210):
- empty or longer than 40: "`--shapes` line <n> (block <k>): refuge name \"<text>\" has <c> characters: a name has 1 … 40";
- a control character: "`--shapes` line <n> (block <k>): refuge name holds a control character: use letters, digits, spaces and punctuation";
- a leading or trailing space: "`--shapes` line <n> (block <k>): refuge name \"<text>\" begins or ends with a space";
- a duplicate: "`--shapes` line <n> (block <k>): refuge name \"<text>\" is also block <j>'s", <n> and <k> the later block's.

Today's form, from a file whose block 0 gives `template` twice, and from one with a line
`fixed yes`, which today's parser reads as an unknown key (mr built from this branch):

```
$ printf 'template wsh(pk(@0/**))\ntemplate x\n' > shapes.txt
$ mr create --shapes shapes.txt --network regtest --height 973352 --time 1793000000
mr: `--shapes` line 2 (block 0): `template` is given twice in the block
(exit 1)
$ printf 'template wsh(pk(@0/**))\nfixed yes\n' > shapes.txt
$ mr create --shapes shapes.txt --network regtest --height 973352 --time 1793000000
mr: `--shapes` line 2 (block 0): `fixed` is not a block key: template, preset, slots, epochs, delta-blocks, delta-seconds, anchor-height, anchor-time, own-wallet
(exit 1)
```

The parser trims each line (`shapes.rs:77`) and each value (`:118`), so the space check
reads the file's line before both trims; `name` and `fixed` join the block keys (`KEYS`,
`shapes.rs:62`). **`fixed` takes no value** (MD6 (a); builder r3 row 5.4): a `fixed` line
with a value (`fixed yes`, anything after `fixed` and a space that is not blank once the
value is trimmed, `shapes.rs:117-118`) is refused at that line, in the file's own form,
"`--shapes` line <n> (block <k>): `fixed` takes no value: write the line `fixed` alone"
**(proposed)**. It exits 1, as every refusal of a `--shapes` line does (`Failure::fail`,
`shapes.rs:119-120`; the two runs above): a usage error of the file, not of the argument
line. (The key `epochs`, which also takes no value, ignores one today, `shapes.rs:146`;
W-14 leaves it so.)
Printed in T14's shape lines and the kit notes only; never on the card, never hashed. The
GUI writes it from the refuge card's name and refuses a name another refuge of the
Refugium has (it sees every card; `create` sees only its own run). A block also takes a
line `fixed` (MD6 (a), L195; §6.6) **(proposed)**, kit notes only.

### 5.3 Spending paths and the refuges block (CLARITY RULE)

A refuge's spending paths are its slot-0 signer paths at the epoch the kit names (§5.5),
numbered 1, 2, … in the order their first key appears in the template's stored numbering
(the author's rule, accepted, L207). Every kit's notes **(proposed)** carry, after the
lines today's rules print and before AT72, AT52 and AT73 (§2.9):

```
this card holds <K> refuge(s): each refuge is a separate wallet with its own addresses;
the spending paths listed under a refuge are alternatives inside that one wallet
refuge <k> "<name>" (shape <k>, id <display id>): <n> spending path(s)
  spending path <j>: <who, by seat and person> <condition>
```

e.g. "spending path 2: @1 (bob) alone, estimated to open between 2031-12-30 and 2032-07-16
(block 1,260,000)". A refuge without a name prints `refuge <k> (shape <k>, id …)`.

### 5.4 The @i table (RF L108)

Per refuge, in every kit's notes and on `create`'s stdout **(proposed)**:

```
who holds each key of refuge <k> "<name>":
  person | role | seed | @i | spending paths it signs
  alice | creator | B (grown from root 1, index 270,059) | @0 | 1
  bob | heir | D (grown from root 1, index 270,094) | @1 | 2
  carol | cosigner | H (own) | @2 | 1
```

Seed column: "<L> (own)", "<L> (grown from root <n>, index <i>)", "<L> (grown from seed
<P>, index <i>)", "<L> (grown from <root <n> | seed <P>> on an earlier card)" (a carried
seat, MD43 (b): no index here), or "hot (seed <P>'s hot child <len>/<i>)". Person column:
the NAME whose role lists the seat's letter, with that role (a person with several roles
is one name on several rows, MD45 (a)); "(no role lists it)" otherwise. The roles column
comes from `--role`; the card holds no roles. Values in this example are illustrative.

### 5.5 The alone-spend table (RF L96)

**Inputs**: the card (each shape's evaluator), the roles (`--role`), the parent map and
regrowers (§2.4: detection, `--grown`, `--root-letters`), the run's tip, the epoch per
refuge (its first receivable epoch at the tip, or its pinned epoch, §6.5).

**Closure**: S(p), per person p = one NAME, over every role of that name (MD45 (a)) =
every seat whose letter one of p's roles lists; plus every seat grown from a seed p lists,
and every seat grown from one of those (transitive, L191; two levels at most, L192); plus,
when one of p's roles is `creator`, every root-made seat (a root given, or `--root-letters`;
every root's plates are in the creator's kit, spec L15600-15602) and every seat grown from
a root-made seat; plus the hot seat when p lists its parent or `hot`. Under MD41 (b) every
parent of a kept grown seat fills a live seat, so following seats of this card reaches
every descendant (C1).

**Per refuge k, path j, person p**, using today's machinery (`crates/mr-codec/src/paths.rs:809`
`member_count`, `:595` `Count::value`, `:603` `reading`; the path's own locks for the date):

| Cell | When |
|---|---|
| "alone, any time" | keys(j) ⊆ S(p), no lock |
| "alone: estimated to open between <early> and <late> (block <H>)" | keys(j) ⊆ S(p), a height `after()` |
| "alone from <YYYY-MM-DD> (time lock)" | keys(j) ⊆ S(p), a time `after()` |
| "alone, <N days> after each deposit" | keys(j) ⊆ S(p), an `older()` (the "after N days" family, 9 minutes, rounded down) |
| both, joined by ", and " | an `after()` and an `older()` |
| "with <name>[, <name>…]" | keys(j) ⊄ S(p) but S(p) meets keys(j): one fewest set of other persons that completes it; of several such sets, the first in `--role` order (MD19 (c), L184) |
| "never" | S(p) ∩ keys(j) = ∅ |

Then, per path whose quorum needs two or more keys and that one person meets alone:
"spending path <j> of refuge <k> needs <m> keys, yet <name> alone can spend it: <reason>",
reason "seeds <L>, <M> are grown from plate <P>, which <name> holds" or "<name> holds
seeds <L>, <M>"; for a grandchild, "seed <K> is grown from seed <D>, which is grown from
plate <P>, which <name> holds". A person whose S(p) is empty prints one row "signs
nothing".

Format, per refuge, in every kit's notes and on stdout **(proposed)**:

```
who can spend refuge <k> "<name>" alone, counting every seed a person holds or can regrow
from a plate they hold (epoch <e>):
  person | spending path 1 | spending path 2
  alice | alone, any time | alone: estimated to open between … (block …)
  bob | never | alone: estimated to open between … (block …)
```

Today mr prints only the per-seat form, in `create`'s stdout role table; from the §6.3 run
(whose output §6.3 elides with "…"):

```
role table (stored @i, typed @j, letter, fingerprint, pubkey, path, spending paths at (0, 0)):
  @0 (typed @0): letter A, fingerprint 73c5da0a, pubkey 034711d242cd…, path m/270028'/1'/0': alone
  @1 (typed @1): letter H, fingerprint b8688df1, pubkey 0340ddaef8c1…, path m/270028'/1'/1': alone after `after(1000000)`
```

### 5.6 The Refugium page (GUI) and mr's tables (Q7)

- **mr** prints, per refuge, the refuges block (§5.3), the @i table (§5.4) and the
  alone-spend table (§5.5), and, when told the Refugium's card count N, the line "this card
  is one of <N> cards of your Refugium: the Refugium page in this kit lists them all" in
  every kit's notes **(proposed)**. `create --refugium-of <N>` **(proposed)** tells it N,
  N ≥ 2; `--refugium-of 1` is a usage refusal, exit 2: "a Refugium of one card needs no
  `--refugium-of`" (MD14 (a), L184). The GUI passes it whenever the Refugium has two or
  more cards.
- **mr-gui** composes the **Refugium page** and prints it into every kit: People (name,
  roles); Seeds (letter, holder, own / grown from whom, backup strategy, plate or no plate);
  Refuges (card set id and digest, shape k, display id, name, template in words, spending
  paths with date bands, FIXED/ETERNAL, pinned epoch); the alone-spend union (rows: people;
  columns: every spending path of every refuge); the tip and date it was printed.

### 5.7 Bundle cap; one key per seat across shapes

- The bundle list keeps at most 16 entries (Q10; spec L11444, L27672-27674); past 17 cards
  the Refugium page is the index.
- A seed at card seat @i has one key, at `m/270028'/coin'/(32·r + i)'`, in every shape that
  maps @i (Q12); shapes differ by their chain branch `c = 2·(S_total·e + σ)` (spec §5), so
  addresses differ and the shared xpub links them only for whoever holds the card.

---

## 6. Timelocks

### 6.1 after() and older()

- `after()` is the date lock: epochs move every `after()` of a kind by e·Δ (spec §5
  L13359 ff., D_k(e) = A_k + e·Δ_k); a round span (2 y, 5 y) or a life date is its anchor
  (RF L57-59).
- `older()` is the wait after each deposit; it never moves with the epoch. Its ladder is a
  slot table: the `classic` preset's `scale` rows halve it per slot (recon §3; spec §5a/§5b);
  "the wallet you pay into" is the slot. Cap 65,535 blocks or 65,535 × 512 s; a wait longer
  than about 13 months is an `after()` in the next epoch (spec L33382 area, §10).

### 6.2 Heights past 2038 (D2; Q4 probe, 06df03dc)

Time-kind `after()` stops at 2,147,483,647 (2038-01-19) in rust-miniscript, mr and Core
25; height `after(2812952)` was non-final at tip H−1 and accepted and mined at tip H on
regtest (probe report §2-§3). Life dates past 2038 are heights with a date band (§6.8).
The GUI offers time-kind locks only in Advanced and only for dates before 2038-01-19;
Guided uses heights with the band (MD17 (a), L201). The mr CLI takes both, as today.

### 6.3 Defaults (D5, Q9)

`crates/mr-codec/src/guard.rs:66` `SUGGESTED_DELTA_BLOCKS` 65,536 → **52,560**; `:69`
`SUGGESTED_DELTA_SECONDS` 39,321,600 → **31,536,000** (365 days); the floor 16,384 /
9,830,400 stays (`guard.rs:59`, `:63`). The suggestion text is hard-coded separately at
`crates/mr-codec/src/app/create/policy.rs:241`. A preset writes `delta_blocks` = 52,560
(spec L27155-27158). Run today:

```
$ bash design/w14-tools/mrc.sh 'wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1000000))))' --delta-blocks 52560
delta: 52,560 blocks
1 epoch ≈ 328.5 days
the suggested delta is 65,536 blocks (or 39,321,600 s)
…
the heir's default scan (horizon 10 years): epochs 0 … 12, 26 descriptors for 1 slot, about 65 s
(exit 0: 52,560 needs no --small-delta)
```

New suggestion line: "the suggested delta is 52,560 blocks (or 31,536,000 s)". The
`--delta-blocks` help, "The height delta Δ in blocks (a preset's default: 65,536)"
(`crates/mr-cli/src/create.rs:114`, and its library twin
`crates/mr-codec/src/app/request.rs:61`; `mr create --help` prints it), reads "(a preset's
default: 52,560)" (builder r3 row 2.13). `grep -rn '65,536\|65536\|65_536' crates/*/src`
finds 18 lines: these two; §8.2's three (`guard.rs:66`, `policy.rs:241`,
`app/create.rs:1287`) and their doc comments `guard.rs:65` and `policy.rs:238`, which
change with them; and 11 in `corpus_m5.rs`, `corpus_m6.rs` and `corpus_m10a.rs`, whose
65,536 is a vector's own input (a wait, a deadline, a given Δ), unchanged. The privacy
note (spec L27225-27231) reads "every preset's lock is `after(1260000)` plus a multiple of
52,560". One Δ for the whole Refugium: the GUI writes the same `delta-blocks` into every
`--shapes` block (the wire keeps one Δ per shape).

**Δ's duration line as a band** (MD5 (b), L184). `guard::delta_duration`
(`crates/mr-codec/src/guard.rs:2654-2669`) prints a height Δ as a band at 9.5 and 10.5
minutes per block, whole days rounded half up: "1 epoch ≈ 347 … 383 days" for 52,560 blocks
(52,560 × 570 s = 346.75 days, × 630 s = 383.25 days); a time Δ keeps "≈ N.n days"; both
together read "1 epoch ≈ 347 … 383 days (heights), ≈ 365.0 days (times)". The preset line
that reuses it (`crates/mr-codec/src/app/create.rs:3927-3937`) reads "Δ = 52,560 blocks ≈
347 … 383 days at 9.5 to 10.5 minutes per block, from the preset" **(proposed)**. Spec
L25528-25530 ("Every refusal and summary that shows Δ also shows it as a duration ("1 epoch
≈ 102.4 days" for 16,384 blocks, at 9 minutes per block …)") and L27156-27158 change with
it. This one line is the exception to Q11's "durations stay 9 minutes"; "after N days"
waits are unchanged.

A creator who wants a functional 4-year delta keeps the one-year Δ and funds only epochs 4,
8, 12, … (RF L87). The GUI's Dates and waits screen (§7.2 row 4) says so beside the Δ line:
"for a gap of 4 years between deadlines, fund only epochs 4, 8, 12, …" (§7.7).

### 6.4 Horizon field 5 → 6 bits (Q4)

The horizon field becomes 6 bits, values 11 … 63 (`HORIZON_MIN` 11 unchanged,
`crates/mr-codec/src/header.rs:121`); absent = 10. Spec: grammar L11107, field L11305-11306
(below) and the other sites of §8.6 (the floor flag's, builder r3 row 2.11; L14377 and
L27657-27663, row 2.14). Refusal (`crates/mr-codec/src/app/create.rs:2270`) "`--horizon
<y>`: the horizon field holds 11 … 63 years (§3)"; help "(11 … 63; 10 is the default,
written by omitting the field)": the help texts `crates/mr-cli/src/create.rs:237`,
`crates/mr-cli/src/upgrade.rs:182` and `crates/mr-codec/src/app/request.rs:149` ("11 … 31;
10 is the default, …") read "11 … 63; …", the check `app/create.rs:2268` reads `y > 63`,
and the doc comments `header.rs:117`, `:421` likewise (`grep -rn '11 … 31\|> 31'
crates/*/src` finds these 7 lines and `current.rs:41`, a year in seconds). **The code, by
MD26 (b)'s bit order** (the 5 bits first,
then the high bit; read MSB-first as one 6-bit number they would mean another value, so
`HORIZON_BITS` = 5, `header.rs:118`, stays the width of the first part):
- write (`header.rs:745-753`): `y < HORIZON_MIN` is refused as today; the fit check reads
  `y > 63`, "horizon {y} does not fit 6 bits"; then `write_bits(y & 31, HORIZON_BITS)` and,
  in place of `write_bits(0, 1); // the reserved floor flag` (`:753`), `write_bits(y >> 5,
  1); // the horizon's high bit, where the floor flag was`;
- read (`header.rs:1256-1263`): the 5 bits, then one bit read as "horizon high bit" in place
  of "floor flag", y = the 5 bits + 32 × that bit; then `y < HORIZON_MIN` →
  `Error::HorizonTooSmall(y)`, moved after the high bit (today it runs on the 5 bits
  before the flag, `:1258-1260`, and would refuse 32 … 42, whose 5 bits are 0 … 10); the
  `Error::ReservedFlag("floor")` refusal (`:1261-1263`) is removed. `Error::ReservedFlag`
  (`error.rs:3331-3332`) and `RESERVED_FLAG_REFUSAL` (`header.rs:112`) stay: tests name
  them for other bits (`crates/mr-codec/tests/m9_guard.rs:5365`, `m4_header.rs:1751`).
**The sixth bit is the reserved floor flag** (MD26 (b), L184). The floor flag, the bit after
the horizon (spec L11404-11415), becomes the horizon's high bit: the field is 6 bits, value
= the 5 bits + 32 × that bit. Grammar L11107 reads "horizon 6 bits (5 bits, then the high
bit where the floor flag was)"; L11305's "(5 bits, whole years, 11 … 31, below), then the
reserved floor flag (1 bit, 0, below)" reads "(6 bits: 5, then a high bit; whole years, 11
… 63, below)". Every card valid today (horizon ≤ 31, floor flag 0) is byte-identical: no
link-field offset, digest, set id or fixture changes, so Q4's "set ids unchanged" holds for
every card. Costs: the reserved flag is spent within version 0 (spec L11409-11411 had kept it
for a later version); the decode vector "a v1 card with a horizon and the floor flag set,
refused as malformed" (L11415-11416) becomes a valid card (its horizon + 32); a build from
before W-14 refuses a horizon ≥ 32 card as "malformed: reserved flag set on a v1 card" (it
fails closed). The option not taken, widening in place, would add one bit on every card
that carries a horizon and so shift that card's link-field offset (the link fields are read
straight after the horizon field, spec L11107-11114, L11123, L20428-20434) and change its
digest; every successor of such a card would then get a new set id (B keeps `pred_digest`,
spec L11234-11241), and so would every addendum whose parent set id is such a successor's
(B keeps `parent_set_id`). Run today:

```
$ bash design/w14-tools/mrc.sh '…' --delta-blocks 52560 --horizon 32
mr: `--horizon 32`: the horizon field holds 11 … 31 years (§3)          (exit 1)
$ bash design/w14-tools/mrc.sh '…' --delta-blocks 52560 --horizon 31
the heir's default scan (horizon 31 years): epochs 0 … 35, 72 descriptors for 1 slot, about 72 s
```

**How the GUI sets `--horizon`** (MD22 (a), L203; amended L204). An addendum takes its
parent's horizon, and `--horizon` conflicts with `--addendum-to` (spec L20603-20609), so the
value the base card gets binds every refuge added later on that chain. The GUI's Dates and
waits screen (§7.2 row 4) shows an editable **Horizon** field, whole years 11 … 63, at the
first sitting and on a room successor (which takes `--horizon`, spec L20651-20661); on an
addendum and a carry-over successor it is shown read-only. Its default is whole years from
the tip to the latest funded deadline of every refuge planned at the first sitting, plus
one, at least 11 (the later-grandchild gap is accepted, L203). The GUI writes the field's
value as `--horizon` always (it is at least 11). A value outside 11 … 63 is refused in the
field **(proposed)**: "the horizon is 11 … 63 whole years: the heir's default scan covers
this many years of epochs".

### 6.5 Pinned deposit epoch (D8; Advanced only in the GUI)

- `mr current <mr1> [--card <mr1> …] [--shape <k>] … --pin-epoch <e>` **(proposed)**
  (the flag name and texts accepted, L207): answers epoch e for the slot even when its
  lead is below `--min-lead`, printing "slot <s> at epoch <e> (pinned): deadline height <H>
  (estimated between <early> and <late>); lead <L>, below --min-lead <M>" (above the minimum
  the line ends "lead <L>"). On master `current` already takes the chain and the shape
  (stale-base audit §2 item 16; spec L30700), so the pin takes them as given:

```
$ mr current --help
…
      --shape <k>          The shape k of a card with two or more shapes (0 … K − 1; default 0)
…
      --card <mr1>         Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card
```

  A refuge on an addendum is pinned with the addendum's strings positional and each other
  card of the chain in `--card`, `--shape <k>` its shape on that card, as `current`
  answers it today. Today (deadline 1,000,000, tip 998,000):

```
$ mr current mr1q2qyyter2scsqzpl40veqyppqqxpxpgnxjakqq0gfqqhs3eutks2ms6yd7yknfz4kfxyjwdt --network regtest --height 998000 --time 1795800000 --lead 30d
slot 0: epoch 1
slot 0 at epoch 1: deadline height 1,052,560 (≈ 2027-11-03); lead achieved 341 days
```

- `create … --pin-epoch <k>:<e>` **(proposed)**, repeatable, one per pinned shape <k> (I12:
  a card holds up to 8 refuges, each pinned on its own); the bare `--pin-epoch <e>` is
  taken only on a one-shape card, otherwise usage, exit 2: "`--pin-epoch`: this card has
  <K> shapes: give `<k>:<e>` for each pinned shape". For each pinned shape the line
  "earliest epoch the tool will hand out (≥ 30 days): <e₀>" is followed by "pinned deposit
  epoch: <e> (lead <L>, below the minimum lead <M>)", and that shape's kit notes' "member
  (0, 0), the first receivable at this run's tip" line names the pinned member instead.
  The GUI writes one value per pinned refuge.
- `mr current --pin-epoch <e>` conflicts with `--lead` (required today): usage, exit 2,
  "`--pin-epoch` answers the pinned epoch: give no `--lead`". A pinned epoch past e_hi
  needs `--beyond-horizon` (today's refusal otherwise). A pinned epoch whose deadline is
  at or before the tip prints "lead: none, the deadline has passed (block <H>, estimated
  between <early> and <late>)" and exits 0.
- The hand-out keeps today's guardrail and override; today:

```
$ mr address <card> --network regtest --epoch 0 --slot 0 --index 0 --height 998000 --time 1795800000 --keys …
mr: deadline: height 1,000,000 (≈ 2026-12-10): closer than --min-lead to the tip
…
override: --accept-deadline                                              (exit 1)
```

  The GUI's Advanced pinned Receive passes `accept_deadline`.

### 6.6 FIXED and ETERNAL refuges (D1, D6)

- **ETERNAL**: the GUI offers the creator the sweep to the next epoch as the deadline nears
  (today's dashboard "Plan the move", `mr-gui/ui/dashboard/dashboard.slint:150`, and the
  epoch statuses Refresh soon / Move soon).
- **FIXED**: nobody moves funds; deposits keep going to the refuge's fixed epoch: epoch 0
  for a single gift, and for a birthday series the epoch of the birthday the deposit is
  for (D1 L81, D5 L87; I13). A FIXED refuge's Receive asks "for which date?" and lists the
  epochs whose lead is at least the minimum lead; no pin is needed (`mr address --epoch
  <e>` hands them out today). An epoch below the minimum lead needs D8's pin, Advanced
  only (§6.5): Guided then says "too close to <date>: this deposit would open with the next
  gift (epoch <e+1>); Advanced can still pin epoch <e>". After the date every path that
  has opened can spend. No sweep reminder, no Refresh soon / Move soon status, no "Plan
  the move" for that refuge (D1). Graduation is out (D6 detail).
- Not on the wire (no free shape flag; a 7th would re-hash every card). mr learns it from
  a `fixed` line in the refuge's `--shapes` block **(proposed)** (MD6 (a), L195): each kit's
  notes print "refuge <k> is fixed: its coins stay where they are; no migration" in that
  refuge's block (§5.3); `mr current` is unchanged (it answers only when asked). `fixed`
  takes no value: a `fixed` line with one gets §5.2's refusal "`--shapes` line <n> (block
  <k>): `fixed` takes no value: write the line `fixed` alone" (builder r3 row 5.4); a
  second `fixed` in one block gets the shapes file's own refusal "`--shapes` line <n>
  (block <k>): `fixed` is given twice in the block"
  (`crates/mr-codec/src/app/create/shapes.rs:124-126`; the forms are run in §5.2).

### 6.7 Gifts and the executor fallback (RF L60-63, D9)

New presets **(proposed)** in `crates/mr-codec/src/app/create.rs:82` `TEMPLATE_PRESETS`
(`[(&str, &str, &str); 6]` today) and spec L27172-27176: four, `gift`, `gift-tr`, `gift-solo`,
`gift-solo-tr` (MD21 (a), L202), the executor's lock j = 1 epoch after the recipient's
(MD3 (c), L193: mr presets j = 1; the GUI offers j as a choice, default 1, and writes the
template with j·Δ):

| name | template (`wsh`) | `-tr` form | units |
|---|---|---|---|
| `gift`: the recipient after the date, the executor one epoch later (D9 default) | `wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))` | `tr(UNSPENDABLE(liana),{and_v(v:pk(@0),after(1260000)),and_v(v:pk(@1),after(1312560))})` | 0 recipient, 1 executor |
| `gift-solo`: the recipient alone after the date (the executor removed) | `wsh(and_v(v:pk(@0),after(1260000)))` | `tr(UNSPENDABLE(liana),and_v(v:pk(@0),after(1260000)))` | 0 recipient |

1,312,560 = 1,260,000 + 52,560. Both `gift` forms are admitted by today's `mr` (with
`/**` placeholders, `--delta-blocks 52560`):

```
$ bash design/w14-tools/mrc.sh 'wsh(or_i(and_v(v:pk(@0/**),after(1260000)),and_v(v:pkh(@1/**),after(1312560))))' --delta-blocks 52560
slot 0: the @0 path opens at height 1,260,000 (≈ 2031-09-21)
slot 0: the @1 path opens at height 1,312,560 (≈ 2032-08-15)              (exit 0)
$ bash design/w14-tools/mrc.sh 'tr(UNSPENDABLE(liana),{and_v(v:pk(@0/**),after(1260000)),and_v(v:pk(@1/**),after(1312560))})' --delta-blocks 52560
warning: Jade cannot sign this set's tap leaves: use Jade only with a `wsh()` set      (exit 0)
```

The `gift-solo` forms and every new string's `sanity_check()` are checked in the spec PR.

- `gift-solo` prints **G16** (stderr): "warning: refuge <k> is a single-key gift with no executor path: if <recipient>'s seed is lost before the date, nobody can spend it".
- The **revocable** gift is the `owner-heir` shape (giver @0 any time, recipient after the date); its kit line **G17**: "the giver can spend this refuge at any time, also after the gift date: a spending condition never expires" (RF L69-71).
- A **birthday series** is one refuge with Δ = one year: epoch e = birthday e (D5); FIXED
  per epoch (D1). The picker aims the first birthday (§6.8; MD4 (a), L194).

### 6.8 Printed date ranges (date band, Q11, Q18)

- New library function **(proposed)** `mr_codec::tip::height_band(height, tip) -> (early,
  late)`: tip time + (H − tip)·570 s and ·630 s; beside `height_time` (`tip.rs:292`) and
  `height_date` (`tip.rs:333-336`, 540 s). `DATE_SECONDS_PER_BLOCK = 540` (`tip.rs:39`)
  stays for durations.
- Every printed **future block-height date** becomes a band. Path forms (Q18): "estimated
  to open between <early> and <late> (block <H>)". Other heights (deadlines, set end):
  "block <H>, estimated between <early> and <late>". `height_when` (`tip.rs:349-357`) keeps
  "reached" and "any time, an open row". Time-lock dates and the tip's own date stay exact.
  No word of certainty ("surely", "not before") anywhere (Q18).
- Example, tip 973,352 at 1,793,000,000 (2026-10-26), computed:

| Height | today (9 min) | early (9.5) | late (10.5) |
|---|---|---|---|
| 1,000,000 | 2027-04-10 | 2027-04-20 | 2027-05-08 |
| 1,260,000 | 2031-09-21 | 2031-12-30 | 2032-07-16 |
| 2,812,952 | 2058-04-18 | 2060-01-17 | 2063-07-18 |

  So "slot 0: the @1 path opens at height 1,000,000 (≈ 2027-04-10)" becomes "slot 0: the @1
  path is estimated to open between 2027-04-20 and 2027-05-08 (block 1,000,000)".
- The GUI (`refugium-view/src/dashboard/format.rs:138-143` `when`, today "about Mon YYYY"):
  "block <H>, estimated between <Mon YYYY> and <Mon YYYY>"; one month when both edges fall
  in it: "block <H>, estimated <Mon YYYY>".
- **Gift picker** (Q18; MD4 (a), L194). For a gift or a birthday series, H₀ (the first
  birthday's height) = the least height whose early edge is on or after the first
  birthday: H₀ = tip + ⌈(birthday − tip time)/570⌉, labelled "likely after the birthday".
  The late-edge choice (H₀ = tip + ⌊(birthday − tip time)/630⌋, "likely before the
  birthday") stays an Advanced choice for a single gift. Later gifts of a series sit at
  H₀ + e·Δ, so their ranges drift: computed with `python3 -I design/w14-tools/giftband.py`,
  tip 973,352 at 1,793,000,000, first birthday 2027-10-26, Δ = 52,560:

```
e= 0 H=1,028,631 birthday=2027-10-26 early=2027-10-26 (+0 d) late=2027-12-03 (+38 d)
e= 1 H=1,081,191 birthday=2028-10-26 early=2028-10-06 (-20 d) late=2028-12-20 (+55 d)
e= 2 H=1,133,751 birthday=2029-10-26 early=2029-09-18 (-38 d) late=2030-01-07 (+73 d)
e= 5 H=1,291,431 birthday=2032-10-26 early=2032-07-24 (-94 d) late=2033-03-02 (+127 d)
e=10 H=1,554,231 birthday=2037-10-26 early=2037-04-23 (-186 d) late=2038-05-31 (+217 d)
e=17 H=1,922,151 birthday=2044-10-26 early=2043-12-15 (-316 d) late=2045-10-04 (+343 d)
```

  The early edge moves about 18 days earlier per year (365.25 − 346.75) and the late edge
  about 18 days later (383.25 − 365.25), so from e = 1 on the birthday lies inside the
  range: "likely before the birthday" (MD4 (a)'s "where that holds") holds for no later
  gift's whole range. **Labels** (MD32 (a), L210; "(block <H>)" placed by 4.21 (a), L216):
  Q18's path form stays a literal prefix and the label follows ": ", so one pattern covers
  every path line, with no word of certainty (Q18):
  - the gift of epoch 0: "estimated to open between <early> and <late> (block <H>): likely
    after the birthday", e.g. "estimated to open between 2027-10-26 and 2027-12-03 (block
    1,028,631): likely after the birthday";
  - the gift of every later epoch: "estimated to open between <early> and <late> (block
    <H>): the birthday falls in this range", e.g. "estimated to open between 2028-10-06 and
    2028-12-20 (block 1,081,191): the birthday falls in this range";
  - the Advanced late-edge single gift: "estimated to open between <early> and <late>
    (block <H>): likely before the birthday".

  The examples are the e = 0 and e = 1 rows above (`giftband.py`). The labels belong to
  the GUI (picker, ruler, kit sheet): `mr` takes no birthday input (§8.3) and prints none.
  The ruler shows each gift's band (L194).
- Spec L25250-25253 ("Dates and duration conversions use 9 minutes per block …") becomes:
  "Dates of heights are printed as a band at 9.5 and 10.5 minutes per block; durations
  ("after N days") stay at 9 minutes, rounded down; the guardrails use 9, 10 and 11
  minutes (§6)".

### 6.9 Guardrails keep 9/10/11 (Q11)

`crates/mr-codec/src/paths.rs:1596-1615` `Rate` (540/600/660 s) and every §6 region test
(spec L24600-24625) are unchanged.

---

## 7. mr-gui

### 7.1 Two builds of one app (Q2, D13, D17)

- **Online build** (today's): no `sitting` feature, no field that takes a word, seed,
  passphrase or ms1 string (D13; its one exception, the hot wallet's seed, unchanged). It
  plans, mints and prints; the plan goes to the offline computer on the plan stick (GUI
  L2825-2830), public data only.
- **Sitting build** **(proposed)**: `mr-gui` built with an mr-gui feature `sitting`
  **(proposed)**, shipped in the Refugium Sitting image (GUI L3078-3082), run only on the
  separate offline computer (D17). It enables the `mnemonic-final-word` dependency. mr-codec
  has no `sitting` feature on master, and refugium-wallet's `Cargo.toml:42-44` says it
  "arrives with plan M0d"; master also forbids any cargo feature in mnemonic-refugium's
  `crates/*/src` (`design/SPEC_mr_codec_api.md` §1.3 rule 4, test
  `fi_root_no_fixture_list_or_feature_in_src`; spec L14761). **mr-codec gets no feature**
  (MD13 (c), L184): its functions stay ungated, and the word-taking screens and the
  `mnemonic-final-word` dependency sit behind mr-gui's own `sitting` feature (the rule
  covers mnemonic-refugium only). The online build stays word-free by having no word field
  (§3.6) and by its CI gate, which asserts the mr-gui feature is off (`cargo tree -e
  features -p mr-gui` shows no `sitting`).

### 7.2 Online screens, in order ("Create a Refugium")

| # | Screen | Content | Today |
|---|---|---|---|
| 1 | People | one row per person: name (encrypted file only), role chips Creator / Co-signer / Heir / Executor / Gift recipient, several per person: one `--role` per (person, chip), one kit per pair (MD45 (a)) | step 2 rows, one role each (`refugium-view/src/create/mod.rs:84-93` `Role`; no Gift) |
| 2 | Refuges | catalogue cards; each pick adds one refuge, headed "Refuge <name>: one wallet, <n> spending paths"; seats pre-filled with people (RF L108); running line "Your Refugium: <r> refuges · <p> spending paths · <s> seeds · <n> people · <c> card(s)"; refusal at a 9th refuge (8 per chain) | step 1, one preset per setup (`mod.rs:757-763` `offered_presets`; GUI L4387-4432) |
| 3 | Seeds plan | per person their seeds: own (independent) / grown from the root / grown from a seat seed, a grandchild's from an heir's (Advanced; at most two levels, G19); a seed that fills no seat, such as a hot wallet's parent, is always own (MD34 (a)); in Advanced, a root may be planned that grows no seat yet, shown as "grows no seat yet" (MD35 (b)); Guided never plans one; letter assigned (fresh across the chain, §2.7) (A for roots; ordinary seeds skip A); backup strategy (engraved ms1 plate; parent plate only = `--no-plate`; device only; SD card; other, free text); "letters free: N of 16" (`refugium-view/src/wizard/texts.rs:17`); print the plan sheets; write the plan stick | letter ticks per kit (`mod.rs:957-985`) |
| 4 | Dates and waits | one Δ line for the Refugium (default one year, 52,560 blocks) with the 4-year funding line (§6.3); per refuge the Date control, the Wait control, FIXED/ETERNAL switch (a FIXED refuge's Receive asks for the date, §6.6), pinned epoch (Advanced; one per refuge, `--pin-epoch <k>:<e>`, §6.5); the executor's lag j for a gift (default 1 epoch, MD3 (c)); the **Horizon** field, 11 … 63 years, default computed (§6.4; MD22 as amended) | read-only lines (GUI L4433-4446) |
| 5 | Who can spend | per refuge the @i table (§5.4) under the Refugium-wide people/seeds list; the alone-spend table (§5.5); refusals and D4's override shown here, before any sitting | glance card (`mod.rs:420` `Glance`) |
| 6 | Seed sitting | offline: make seeds and roots, grow children, mint a card that seats a seed grown at this sitting (S5m), engrave (§7.3); online: export keys per seat (today's export phase, GUI L3441-3446) | step 3 (GUI L3347-3502) |
| 7 | Check and mint | writes `--shapes` (with `name`, `fixed`), `--role` (with executor, gift; one per (person, role)), `--grown` (one per seat grown from a seat seed, carried or new; a new seat's value cross-checks its parent in `seeds`, G3, builder r2 5.2 (a), L210; or `none` when the set has none, §2.4), on a later card one `--root-letters <n>:<letters>` per root (the bare list for a one-root set; `none` for a root that grows no seat yet, until it grows one: MD37 (a), MD35 (b)), `--no-plate`, `--delta-blocks`, `--horizon`, `--pin-epoch <k>:<e>` per pinned refuge, `--refugium-of`. **Online only for a card that seats no seed grown at this sitting** (MD40 (b)): a card that seats one is minted by the Sitting build's S5m (§7.3), with `root` and `seeds` set, and this screen reads its strings and kit notes from the plan stick | step 4 |
| 8 | Kits and the Refugium page | per person: contents, the regrow lines, the two recovery routes (H3), the handover checklist, the Refugium page | step 5 |
| 9-12 | Engrave · Closing sitting · Register signers · First address | today's steps 6-9; the first-address text names the refuge and lists its spending paths with bands | steps 6-9 |

### 7.3 Offline Sitting screens

| # | Screen | Calls | Files (§3.6) |
|---|---|---|---|
| S1 | Plan in: read the plan stick (letters, roles, grown plan, public) | — | — |
| S2 | Make a seed (per planned letter): word 1 (7 flips; Advanced draw-until or pick), 22 draws, word 24 (3 flips; Advanced pick); shows letter and fingerprint | `mnemonic_final_word::final_word_candidates` | `in/seed-<L>.*` → `out/seed-<L>.words` |
| S3 | Make a root: names letters (checklist B … P, or "no letter"), source coins/dice/pills | `mr_codec::root::root_from_draws` | `in/root-<n>.*` → `out/root-<n>.words` |
| S4 | Grow seeds: parent (root or seat seed) and passphrase, the passphrase typed twice and a mismatch refused (MD40 (b)); per planned letter the child's words, index, fingerprint; a planned grandchild grown through its parent in the same step (§3.6) | `mr_codec::bip85::grown` (twice for a grandchild) | `in/parent-<P>.*` → `out/grown-<P>-<L>.*` |
| S5m | Mint, for a card that seats a seed grown at this sitting (MD40 (b), L223): the `create` request with `root` (each root) and `seeds` (each seat-seed parent, and every seed made at this sitting, S2: TX13, so that a Guided creator's independent co-required seat, MD44 (a), is in `--seeds` and not expected of the root, §4.5) from `in/`, each parent's passphrase typed again, the seat keys from the plan stick, and every public flag of §7.2 row 7; `create` finds each new grown seat (G1) and checks it (G3; T20c/T20r for an expected root child, §4.5), and prints T8, the rehearsal line, the index lines and the later-card line as master's root run does. The card strings and kit notes go back on the plan stick (public). GUI L1396-1398 reads "no request of the online build sets `root` …"; D13's "no cold seed online" stands | `mr_codec::api::create` | `in/root-<n>.*`, `in/parent-<P>.*`, `in/<seed>.passphrase` → plan stick |
| S5 | Engrave and check (today's SeedHammer phases, GUI §4.6.3 items 4-9) | today's | reads `out/` |
| S6 | Closing sitting (today's §4.6.5) | today's | — |

### 7.4 What exists today vs new

| Item | Today (cite) | New |
|---|---|---|
| Roles | Creator, Cosigner, Heir, Helper shown as "Executor" (`refugium-view/src/create/mod.rs:84-93`) | Gift recipient; multi-role; Executor with or without a seed |
| Refuges per setup | one preset (`mod.rs:757-763`); a second setup is a separate card (GUI L5422-5440) | up to 8 refuges on one chain |
| Letters | block table (`mod.rs:552` `letter_table`), first-word checks (`mod.rs:445` `FirstWordCheck`), "letters free: N of 16" (`wizard/texts.rs:17`) | planned letters; A skipped |
| Word entry | none: editable fields are `GuardedField`s (`crates/mr-gui/ui/round/parts.slint:353-428`) whose every edit passes the seed rule (`field_guard::check`), which refuses 6+ BIP-39 words or `ms1`; no `sitting` feature (`Cargo.toml:42-45`) | Sitting build S2-S4 |
| Dates | one 9-minute date "about Mon YYYY" (`refugium-view/src/dashboard/format.rs:4, 138-143`) | the band |
| Waits | "after N days" at 9 minutes (`format.rs:146-150` `wait_text`) | unchanged |
| Epochs screen | placeholder (`mr-gui/ui/shell.slint:120-123`) | the ruler per refuge (§7.6) |
| Dashboard epoch columns | `EpochColumn` (`mr-gui/ui/dashboard/dashboard.slint:283`), "Epoch horizon · <setup>" (`:779`) | per refuge; FIXED flag; no move statuses on FIXED |
| @i, alone-spend, Refugium page | none | §5.4-§5.6 |

### 7.5 "Spending path" vs "refuge" (CLARITY RULE)

Fixed vocabulary in every screen, sheet and kit: a **refuge** is a card on screen headed
"Refuge <name>: one wallet, <n> spending paths"; a **spending path** is a numbered line
inside it ("spending path 2 of refuge Alice-18"); never "path" alone, never "wallet" for a
path, never "shape". The Receive screen names the refuge and lists all its spending paths
("this address belongs to refuge <name>: every spending path below can spend it").

### 7.6 Epoch visuals (RF L54-59)

- **Date control** (`after()`): a calendar; beside it the band; a **ruler** per refuge with
  one tick per epoch, labelled by the band (or by age for a gift series); ETERNAL shows the
  ticks rolling with the deposit epoch, FIXED shows one flag per funded epoch (a series has
  one per birthday; §6.6, I13).
- **Wait control** (`older()`): a duration capped at 65,535 blocks (or 388 days time), drawn
  as an arc from a coin, with the ladder as a row of wallets (the `classic` slots);
  "each coin's wait starts when it arrives".
- Legend everywhere both appear: "a date line moves with the epoch; a wait arc moves with
  the coin". The two controls never share one widget.

### 7.7 Choosing help (RF L54-56)

Each decision the user makes in screens 1-4 shows the default and one line of help beside
it. Every default and reason below comes from a ruling; the GUI spec PR writes the final
sentences.

| Decision | Screen | Default offered | Help line says | Source |
|---|---|---|---|---|
| Which people | 1 | the creator; one row per person the refuges' seats need | each seat of a refuge is one person's key; one person may hold several roles | RF L47, L108 |
| Which roles | 1 | from the chosen refuges' shapes | creator spends; heir after a date; co-signer in a quorum; executor as a fallback; gift recipient after a date | RF L47, Q8, D9 |
| How many independent seeds | 3 | one per co-signer, and one for each further key of yours in one quorum; the creator's root grows the creator's other seeds and the heirs' (Guided, R6; MD7 (a) as amended by MD44 (a)) | a seed grown from a plate is signed for by whoever holds that plate: co-signers keep their own seeds, or the quorum is weaker than it looks (G5); two of your seats that must sign together never grow from one plate: that plate alone would sign for both | D4, R6, G5, G13, MD44 |
| Executor's seed | 3 | independent (CHOSEN-3, L206) | grown is allowed in Advanced; whoever holds the parent plate can then sign as the executor (G6) | D4, L206 |
| A grandchild's seed | 3 (Advanced) | grown from the heir's seed (§2.8) | the heir and the creator can both regrow it; seeds grow at most two levels deep | L191, L192 |
| Backup per seed | 3 | engraved ms1 plate (H2) | device only (`--no-plate`) loses the seed with the device unless the parent plate survives (G15) | D7, Q15 |
| Which refuges (shapes) | 2 | from the catalogue | one refuge is one wallet; several spending paths inside one refuge are alternatives in that one wallet (CLARITY RULE) | RF L104-107 |
| after() or older() | 4 | a date for "from this day on", a wait for "this long after each deposit" | a date line moves with the epoch; a wait counts from each coin's arrival and stops at about 388 days (65,535 × 512 s); longer waits are dates | RF L57-59, §6.1 |
| Date values | 4 | round spans (2 y, 5 y) or a life date (turns 18 / 21 / 35); heights with a band | dates past 2038 are block heights, estimated as a range | RF L58-59, D2, Q18 |
| Δ | 4 | one year (52,560 blocks), one for the whole Refugium | for a gap of 4 years between deadlines, fund only epochs 4, 8, 12, … | D5 |
| Executor's lag on a gift | 4 | 1 epoch (one year) | the executor can spend this long after the gift's date if the recipient has not | MD3 (c), L193 |
| Horizon | 4 | computed (§6.4) | how many years of epochs an heir's default scan covers; every refuge added later on this chain keeps it | MD22, L203-L204 |
| Time-kind lock | 4 (Advanced) | heights with a band | a time lock is exact to the day but stops at 2038-01-19 | MD17 (a), L201 |
| FIXED or ETERNAL | 4 | per refuge; the user picks | FIXED: the coins stay, no move reminders; ETERNAL: the GUI offers the move to the next epoch | RF L60, D1, D6 |

---

## 8. Change lists

### 8.1 Wire and layout

| Change | Field, bits | Where | Effect |
|---|---|---|---|
| Horizon 5 → 6 bits, 11 … 63 | the 5 bits (`HORIZON_BITS`, unchanged), then the high bit in the floor flag's place | `crates/mr-codec/src/header.rs:745-753` (write), `:1256-1263` (read; the `ReservedFlag("floor")` refusal removed), §6.4; spec L11107, L11305-11306, L11404-11416, and the floor flag's other sites L11141-11144, L11186-11189, L11879-11882, L12264-12267, L14377 (builder r3 row 2.11), L27657-27663 (§8.6) | the high bit takes the reserved floor flag's place (MD26 (b)): no card of today changes; the floor-flag decode refusal and its vector (spec L11404-11416) change (§6.4); status lines L32552-32553, L32600-32603, L32832-32839 kept (§8.6 history row) |
| Grown window | none (derivation constant) | `crates/mr-codec/src/bip85.rs:131-133` (`ROOT_CHAIN_BASE`/`ROOT_WINDOW` → `GROWN_BASE`/`GROWN_WINDOW`, same values); spec L10722-10728 | no card bit; child indexes after each mask's first letter move |
| No other wire change | parent map, refuge names, FIXED, roles: never on the card (D3, fold J's O29, Q17, D1/D6, MD6 (a)) | — | — |

### 8.2 mr-codec API

- `bip85::grown(parent: &Xpriv, coin: u32, letter: u8) -> Result<ChainLink, Error>`
  (chain_probe with a one-letter mask); `bip85::chain` removed (its callers use `grown` per
  letter); `Error::RootChainExhausted` → `GrownWindowExhausted { parent, last, letter }`
  (T3g text).
- `root::root_from_draws` and `check_root`: T4m removed; T4 returned as a warning value.
- `hot::SeatKey` (`hot.rs:426`) gains `regrower: Option<Regrower>`, `Some` for every grown
  seat and every parent seat, `None` otherwise (§2.4 step 4; I14); a `Regrower` is one
  plate: `Root(n)` or an independent seed's letter (MD44 (a)); `same_seed` (`hot.rs:438`)
  as §2.5.
- `kits::Role` (`kits.rs:91-101`) gains `Executor`, `Gift`; `parse_role` (`kits.rs:225`,
  its match and text `:246-256`) and `app::create::role_why` (`app/create.rs:260`, `:281-286`)
  take both tokens and the six-token refusal text (§2.2, builder r3 row 2.12); the
  `--role` help (`crates/mr-cli/src/create.rs:216-217`, `upgrade.rs:159-161`, which keeps
  its tail, `app/request.rs:133-134`) and the no-role refusal (`app/create.rs:1808`) list
  the six tokens (builder r4 row 2.10); the duplicate check (`kits.rs:2287-2293`,
  `RoleDuplicate`) compares (name, role) pairs and prints "two `--role` values for <name>
  as <role>: list every letter in one value" (MD45 (a)); the kit builder makes one kit per
  pair, and the closure, the @i table and G13 join a name's pairs (§5.4, §5.5).
  `kits::heir_card_modes` (`kits.rs:383-456`; MD48 (a)): the role test reads `Heir` or
  `Gift`, `role_names` prints "heir or gift roles", the duplicate text drops "heir";
  `KitCard::card_mode` (`:1185-1190`) and `Kit::mode` (`:1440-1441`) hold for a `Gift` role
  too; the bag label (`:3881`) and the executor's note (`:2989`) name the kit's role; the
  re-mint note (`:4116-4128`) reads "an heir or gift role not named is sealed"; the
  `--heir-card` help (`create.rs:220`, `upgrade.rs:164`, `app/request.rs:136`) as §2.2.
- `--root-letters`, per root (MD37 (a), §4.8 *The per-root `--root-letters`*; every site
  §8.11): `CreateRequest::root_letters` (`app/request.rs:57-58`, today
  `Option<BTreeSet<u8>>`) and `lost-or-stolen`'s twin (`crates/mr-cli/src/lost_or_stolen.rs:93-94`,
  and `crates/mr-codec/src/lost.rs:167-168`) become **(proposed)** `Option<RootLetters>`,
  `pub enum RootLetters { One(BTreeSet<u8>), PerRoot(BTreeMap<usize, BTreeSet<u8>>) }` (an
  empty set is `none`), with `RootLetters::union(&self) -> BTreeSet<u8>` for every reader of
  master's list; `chain_text::parse_root_letters` (`chain_text.rs:2138`) parses one value
  into `(Option<usize>, BTreeSet<u8>)`, the CLI collects the values and refuses the
  cross-value forms (§4.8).
- `header.rs:745-753`, `:1256-1263`: the horizon's high bit (§6.4); its doc comments
  that name the floor flag, `header.rs:5`, `:74`, `:413`, `:1067`, `identity.rs:22`,
  `error.rs:3326-3329` (`ReservedFlag`'s comment; the variant stays for other bits), and
  the vector generator `crates/mr-codec/src/corpus_m4.rs:247`, `:271-276`, `:498-501`
  (`m4_hdr_vec_floor_flag_refused`, §8.8) read "the horizon's high bit" (builder r4 row
  2.11).
- The `--delta-blocks` help: `crates/mr-cli/src/create.rs:114` and `app/request.rs:61`, "(a
  preset's default: 65,536)" → "(a preset's default: 52,560)" (§6.3, builder r3 row 2.13).
- `error.rs:411` (`has_no_key_root_tail`): `--letters {letter}` in its command (§4.4, builder
  r3 row 6.6); `handout.rs:1265`: the recipe's root-plate clause (§4.8, row 2.15).
- `kits::build_kits` (`kits.rs:1878`): `--no-plate`, the regrow line, the root and seat
  parent index lines (`error.rs:656-667` `root_index_line` gains the plate's mask and the
  per-entry forms of §4.6), the grown-from line, the later-card line on every card, the
  refuges block (with `fixed`), the @i and alone-spend tables, the "one of N" line.
- `CreateRequest` (`app/request.rs`, the twin of `CreateArgs`, design/SPEC_mr_codec_api.md
  §3.6) gains one field per new flag, with the same names and types: `grown`
  (`Vec<(u8, u8)>`, letter pairs, or `none`), `accept_grown_cosigner`, `no_plate`,
  `pin_epoch` (one per shape), `refugium_of`; the `--shapes` file's `name` and `fixed`
  lines are read by `app/create/shapes.rs` as today's keys are. Secrets keep master's
  routes (`Io` prompts, request fields), and no new field is a path to a secret file
  (§3.6). The Sitting build's S5m sets `root` and `seeds` (§7.3).
- `guard::delta_duration` (`guard.rs:2654-2669`): the height band (§6.3).
- The own-root check (G21, G22, G27), the depth check (G19) and the `--grown` checks
  (G28, G32; G29 on `--supersedes`) beside T10 (`app/create/rootrun.rs:174`); G30 and the
  per-root usage refusals in the usage step; AT21's text functions
  (`chain_text.rs:1864`, `:1885`, `:1897`) and `at20` (`chain_text.rs:2068`) removed.
- `tip::height_band`; every `height_when` caller that prints a date.
- `guard.rs:66,69`, `app/create/policy.rs:241`: the new defaults; `app/create.rs:1287`
  `PRESET_PRIVACY` ("plus a multiple of 65,536" → 52,560).
- `app/create.rs:82` `TEMPLATE_PRESETS`: 6 → 10 entries (`gift`, `gift-tr`, `gift-solo`,
  `gift-solo-tr`).
- `app/create/rootrun.rs:332` `mask_checks`: refusals → warnings (§4.5); grown detection
  (§2.4) beside it for `--seeds` parents.
- `error.rs`: `t8_line` (`:679-684`) and `root_rehearsal_line` (`:776-780`) take the
  root's letters and print `--letters` (§4.4), and their callers (`rootrun.rs:933-935`,
  `kits.rs:3176-3181`) skip a root that grew no seat of the card (MD35 (b));
  `plain_label` (`:628-632`), `root_plate_note` (`:647-652`, its `mr child` sentence too)
  take §4.8's texts, and `later_card_line` (`:824-829`) prints §4.6's line on every card
  (one `--root-letters` value per root, the `--grown` flags, the `--no-plate` flags, MD49
  (a)); `--no-plate`'s refusal takes a root-made carried seat and G15 its root form (§4.7);
  `root_procedures.in` carries
  §4.4's and §4.8's page texts (step 3 at `:139-142`, the remedy at `:263-267` and the
  no-card sentence at `:607-609` included).
- `chain_text.rs`: `at28` (`:2039`) and `successor_rehearsal_line` (`:2051`) take one
  letter list per root and print one command per root (§4.8); `ChainCmdHead` (`:1459-1504`)
  gains the run's `--grown` values and its own-root flag: part 1b echoes the `--root-letters`
  values (and " `--root -`"), part 1c the `--grown` flags, and both `successor_command`
  callers get them (AT18 `:1697`, AT47 `:2195`; §4.8 *The composed successor command*,
  builder r5 row 6.9); `at87c` (`:2002`), `at26b` (`:2013`),
  `ROOT_LETTERS_HELP` (`:2127`), `ROOT_LETTERS_NEEDED` (`:2132`), `ROOT_LETTERS_VALUE`
  (`:2155`) and `at47_root_line` (`:2246-2271`) take §8.11's texts;
  `app/create/chainrun.rs:2240-2262` (`t21_letters`) returns the letters per root; AT29's
  text (`chain_text.rs:1613`, called at `chainrun.rs:1290-1300`) takes, for a grandchild
  seat, the card where the seat has its fingerprint (§4.8).
  `lost_text.rs`: AT34 (`:101`), AT87 (`:185`), the gone seat's <why> (`:602`) and
  `AT47_ROOT_LETTERS_HINT` (`:771`) take §8.11's texts.

### 8.3 mr CLI (verbs and flags)

| Verb | Added | Changed | Removed |
|---|---|---|---|
| `create` | `--grown <L>=<P>` (or `none`; one value per flag), `--accept-grown-cosigner`, `--no-plate <L>`, `--pin-epoch <k>:<e>` (the bare `<e>` on a one-shape card), `--refugium-of <N>`; `--role` tokens `executor`, `gift`, and one name repeated once per role; presets `gift`, `gift-tr`, `gift-solo`, `gift-solo-tr`; `--shapes` lines `name`, `fixed` | `--horizon` 11 … 63; Δ text and band; grown detection (two levels); the `--grown` checks (G28, G30-G32); mask refusals → warnings; T4 → warning; `--no-fingerprints` refused with a grown seat (G9); `--root -` taken with `--addendum-to`, and on `--supersedes` without `--root-first-card` (the own-root form, §4.8); T10 over every letter; `--root-letters` per root, `<n>:<L,…>` or `<n>:none`, repeatable, the bare list (or `none`) kept for a one-root set (MD37 (a), MD35 (b), MD38 (a); §4.8, §8.11); the own-root check (G21, G22, G27); G29 on `--supersedes`; AT26, AT28 and the successor's rehearsal line (one command per root plate, MD33 (c); the rehearsal line on every own-root later card with the chain cards, MD39 (a)), AT29 (its grandchild form's card, MD36 (a)), AT22, AT23/AT24, AT87c, AT26b and the `--root-letters` help reworded (§4.8); T8 and the root rehearsal line name `--letters` and skip a root that grew no seat (§4.4); the "has no key" root tail names `--letters` (§4.4); the `--delta-blocks`, `--role` and `--heir-card` help (§6.3, §2.2); `--heir-card` takes a name with an `heir` or a `gift` role, one card mode per name (MD48 (a), §2.2); the root-plate note, both labels' last clauses (§4.8), the later-card line on every card, with the `--no-plate` flags (§4.6; MD49 (a)); `--no-plate` takes a root-made carried seat (§4.7); a copied `--grown` value or `--no-plate` flag for a replaced seat is dropped and printed back (G31; MD47 (b), RF L231); the composed successor command's part 1b (" `--root -`" in the own-root form) and part 1c (`--grown`), AT18 line 4 (§4.8); the same-seed guardrail per plate (§2.5) | T4m; AT21 |
| `root` | `--letters none` | "this plate names …" (G14) | — |
| `child` | `--parent -` (with the chain mode) | walks card letters with a card, in two levels (C3; MD30 (a)); hint lines; the no-card heading's two sentences (§4.4); exit codes (MD12 (a)); AT27 keyed on the walked letters | AT20 |
| `current` | `--pin-epoch <e>` (conflicts with `--lead`; §6.5) | band dates | — |
| `lost-or-stolen` | `--grown <L>=<P>` (or `none`, taken alone; G32's refusals in their cards-given form; §4.9) | `--root-letters` takes `create`'s forms, read as their union (MD37 (a)); AT34, AT87, the gone seat's <why> and AT47's line 10 reworded, part 1b echoes the values (§4.9, §8.11); `T_c`, carriers, AT41, AT42, AT47's part 1c (the run's `--grown` values, or `GROWN_FROM`; §4.9) | — |
| every verb that prints a height date | — | band | — |
| `procedure` | page `making-a-lettered-seed` | "Adding a person (addendum)" step 1 and its lead and step 3; "Replacing a seat" (§4.8); "The first sitting" steps 3 and 7, "Rehearsing the root" step 1, "When create refuses a root" step 2.2 and "Restoring from the root plate" (`--letters`, §4.4); "Where each item is stored" and "Later cards" (§4.8); "When create refuses a root" (mask rows deleted, §8.6); "Recovery without mr" (window text, the reading aid); the journal's setup page; the three loss and theft pages (§4.9); every page that quotes "root … made letters …" (§4.8) | — |

### 8.4 mr-gui

New `sitting` feature and screens S1-S6 with S5m (§7.3); online screens 1-12 (§7.2);
`Role::Gift`, multi-role people (one `--role` per (person, role)); refuge catalogue (owner-heir, 2of3-heir, 3of5-2heirs, gift, gift-solo,
revocable gift, ZenHODL by date `wsh(and_v(v:pk(@0),after(H)))`, ZenHODL by wait
`wsh(and_v(v:pk(@0),older(v)))`, hot wallet as today); `format::when` band; Date and Wait
controls; Epochs screen; Refugium page; kit sheet backup strategies; mr-codec rev bump after
the mr build merges; `mnemonic-final-word` dependency (sitting only).

### 8.5 Toolkit

New crate `crates/mnemonic-final-word` (§3.5); `crates/mnemonic-toolkit/src/lib.rs:70` re-export;
workspace member line; no CLI change. Manual: no change for the split.

### 8.6 mr spec sections to change (master line ranges)

Every range is explicit (no "ff."). `python3 -I design/w14-tools/sites.py` searches the spec
from §1 to its end for the texts W-14 makes false or changes (the old index line "root …
made letters", "this root makes letters", the mask refusals and checks, the root's "first
card only" texts, "ordinary seeds" on later cards, 65,536 and "the suggested Δ", every
printed `mr child --check --network`; and, from r4 (builder r3 rows 2.10-2.12, 2.14, 2.15,
6.6), every mention of AT21, the floor flag, the role list's refusal, the horizon's "11 … 31"
and 5 bits, `--root-letters`, "the seeds it made", and a bare `mr child --network` with no
`--letters`; and, from r5 (builder r4 rows 2.10, 2.12), the no-card heading "not checked
against any card" and the `--role` synopsis' token list; and, from r6 (builder r5 rows
2.10, 5.3), the role grammar's token list, "two roles with one name", "one per participant"
and the texts keying a card mode on an `heir` role), each line wrap matched, and checks that each hit's line lies in a row's
"Lines" cell below or in §8.11's spec table; it prints every hit with its row under
`--all`. Run on this branch:

```
$ python3 -I design/w14-tools/sites.py
index line "root … made letters": 23 lines
"this root makes letters" (G14): 4 lines
mask refusals and checks: 45 lines
root "first card only": 14 lines
later cards "ordinary seeds" (R-Q3): 11 lines
65,536 / 39,321,600 / "suggested Δ": 12 lines
printed `mr child --check --network`: 7 lines
AT21 (deleted) and its cross-references: 21 lines
floor flag (MD26 (b)): 15 lines
role refusal and tokens (§2.2): 2 lines
horizon 11 … 31, 5 bits: 7 lines
`--root-letters` (MD33 (c), MD37 (a)): 57 lines
"the seeds it made" / "the letters a plate makes": 6 lines
bare `mr child --network` (no `--letters`): 4 lines
"not checked against any card" (builder r4 row 2.12): 2 lines
the `--role` synopsis token list (builder r4 row 2.10): 1 lines
role grammar "the role is `creator` …" (builder r5 row 2.10): 1 lines
"two roles with one name" (MD45 (a)): 1 lines
"one per participant" (MD45 (a)): 1 lines
a card mode keyed on an `heir` role (MD48 (a)): 8 lines
242 hit lines: 242 in a §8.6 or §8.11 row, 0 uncovered
```

Its blind spot: a false text whose words match none of these patterns (a reviewer reads
the "Change" cells), and whether a change is right. Lines before §1 (L1-L10328: status,
history, errata) are not searched; the history row names the ones W-14 touches. It reads
the spec only: code, test, vector, GUI and manual sites come from `counts.py` (§8.8) and
`rootletters.py` (§8.11) and the greps cited beside each code site.

| Section | Lines | Change |
|---|---|---|
| §1a BIP-85 convention | L10716-10734 | "reserved for root chains" → "reserved for grown seeds (walk 2b, §5c)"; "a chain child fills" → "a grown child fills" |
| History and status quotes | L205, L263 (M9), L1499, L32552-32553, L32600-32603, L32832-32839 | text kept (each records what its round ruled; RF L88's D5 check lists L263); L263 and L32600, which read as the current rule, gain "(W-14 later: 52,560, §4)" (MD31 item 11 (a)); the spec PR's own status entry states the change; the horizon and floor-flag status lines L32552-32553 ("horizon 5 bits (followed by the reserved 1-bit floor flag)"), L32602 ("11 … 31, Q23") and L32832-32839 (Q23 closed, "11 … 31 years"; "fold J keeps the floor flag reserved") are kept likewise: each records what its round ruled (builder r3 row 2.14) |
| §3 grammar, horizon, floor flag, T2 | L11107, L11259-11266, L11305-11306, L11385-11400, L11404-11416 | 6 bits, the high bit in the floor flag's place (MD26 (b), §6.4); the floor-flag refusal and its decode vector; T2 extended by G9 |
| §3 the floor flag's other sites (builder r3 row 2.11) | L11141-11144, L11186-11189, L11879-11882, L12264-12267 | L11143-11144's "the floor flag set, \"malformed: reserved flag set on a v1 card\" (unchanged)" is deleted from its list (the bit is the horizon's high bit, §6.4; code `header.rs:1261-1263`); canonical form rule 1 (L11188-11189) loses "the floor flag set (\"malformed: reserved flag set on a v1 card\", unchanged);"; L11881-11882's "the reserved floor flag, which must be 0 (above)" → "the horizon field's high bit, where the floor flag was (above)"; L12267's "the horizon field (including its reserved floor flag)" → "the horizon field (including its high bit, where the floor flag was)": the set id still omits the whole field, so no set id changes |
| §4 delta suggestion | L12630, L12637-12639 | 52,560 / 31,536,000 (L12630 "Most sets will use 65,536 blocks or more") |
| §5c card length: the horizon's bits (builder r3 rows 2.11, 2.14) | L14374-14378 | "the horizon 5 bits plus the reserved floor flag bit" (L14377) → "the horizon 6 bits (5, then its high bit where the floor flag was)": the same 6 bits as today |
| §5c Making a lettered seed | L14513-14571 | coin flips, pills, word 24 flips; the budget table (§3.2); "made with `mr root` only" → "`mr root` or the Sitting build" |
| §5c Root mode: intro, chain | L14572-14653 | chain → walk 2b (§4.1), vectors §4.3; T3 → T3g; the later-card sentence L14583-14589 (§4.8, *The root plate's texts on later cards*); vector (2)'s "its mask is 0, so T4m refuses it as a root" (L14652-14653) → "its tail is published, so the published-tail refusal refuses it as a root" (`PUBLISHED_TEST_TAILS`' first entry, `crates/mr-codec/src/bip85.rs:304-309`; T4m is removed) |
| §5c letter mask | L14654-14704 | mask = birth-letters hint, roots only; T4m removed; "the root plate alone tells `mr child`" → "names"; words 1–2 reading aid (§3.4) |
| §5c entropy sources | L14705-14738 | keep; L14727-14732 sentence (§3.4); published-root list keeps the zero-tail roots as reading vectors |
| §5c the root; the root-form checks | L14802-14812, L14844 | T4 → G10a; "a non-empty mask" removed; L14844's "T4, T4m, T5 and the published-tail refusal" → "T4 (the warning G10a), T5 and the published-tail refusal" |
| §5c the root-plate note | L14853-14866 | its last sentence, and its "`mr child`, the plate typed at its prompt, prints the words of the seeds it made" (L14857-14859; builder r3 row 2.15) (§4.8, *The root plate's texts on later cards*) |
| §5c Root mode: the sitting's sketch, step (3) (builder r3 row 6.6) | L14955-14965 | "`mr child --network <net>` with the root's words typed at its prompt (no card)" → "`mr child --network <net> --letters <the letters (1) plans for the root>` with …" (§4.4) |
| §5c Label | L15013-15028, L15033-15043 | the default label paragraph's clause and the plain label's last clause (§4.8); the default label (L15008-15009) unchanged; L15014-15015's "(`mr child` prints the letters a plate makes)" (builder r3 row 2.15; §4.8) |
| §5c How many roots | L15059-15062 | "the masks must be disjoint" → "two roots' plates that name one letter print a warning (§4.5)" |
| §5c Which seats are root children; T6; the root-refusal tail | L15093-15112 | "A seat is a root child iff it is not the hot seat and its letter is in a root's mask" → "… and it is an expected child seat of a root (§4.5, MD11 (a)) or found to be one by its key (G1)"; T6's two mask forms become §4.5's warnings (C2); a co-signer's seat that is a root child by its key is G5; the tail's list (L15105-15108) keeps T20c and T20r only |
| §5c Root mode's texts | L15296-15328 | the pointer list drops T6 (both forms), T11m (both forms), the disjoint-mask and `--seeds`-in-mask refusals (warnings now, §4.5); the kept-whole list reads T3g for T3 and the warning G10a for T4, and drops T4m; "the wipe-before-destroy branches of the mask refusals" and "T11m's typo branch" leave the not-kept list (no mask refusal is left); the label, the root-plate note, T8 and the root rehearsal line keep their classes with §4.4's and §4.8's texts |
| §5c letter checks: a root child that shares a letter | L15418-15425 | "(in a `--root` run, where one of the two is a root child, the root-child side's remedy is a new root, through the mask refusals' root-refusal tail, §7 `create` *Root mode: mask checks*; fold I)" → "(in a `--root` run, where one of the two is a root child, its new seed at a free letter may be that root's child at that letter: a root grows any letter B … P, W-14; fold I)" |
| §5c Kits by role | L15589-15640 | roles `executor`, `gift`; one kit per (name, role) (MD45 (a), §2.2); `--no-plate`; regrow line; index, grown-from and later-card lines (§4.6) |
| §5c *Heir card modes*, and every text that keys a card mode on an `heir` role (MD48 (a); builder r5 row 5.3) | L15871-15884, L15896-15902, L16102-16106, L16204-16215, L27582-27584, L28019-28025 | L15881-15882's "so each heir role has a **card mode**, given by …" → "so each heir and gift role has a **card mode**, one per name, given by …" (§2.2); the bag label's "for heir <name>" (L15899) and the executor's note's "executor for heir <name>" (L16104) name the kit's role ("for gift recipient <name>" on a gift kit); the refusals (L16207-16211): "a value naming no heir role" → "no heir or gift role", "…: names no heir role" → "…: names no heir or gift role (heir or gift roles: <names>)", "…: heir <name> already has a card mode" → "…: <name> already has a card mode"; L27582-27583's "`--heir-card` gives an heir role's card mode, `sealed` by default" → "an heir or gift role's card mode, one per name, `sealed` by default"; the re-mint item (L28020-28024): "an heir role not named is sealed" → "an heir or gift role not named is sealed" (twice) |
| §5c *Role grammar and refusal order* (builder r5 row 2.10) | L16445-16451 | the token list (L16446-16447) and the "Also refused" sentence (L16448-16451): §2.2's table |
| §5c the upgrade vector | L16502-16520 | "the delta is `--delta-blocks 65536` (the suggested Δ, above the 16,384-block minimum, so no `--small-delta`, r41 N-1)" → "(above the 16,384-block minimum, so no `--small-delta`, r41 N-1; the suggested Δ before W-14)"; the vector keeps 65536 and its bytes (builder r2 row 2.14) |
| §5c Same-seed guardrail | L17566-17603 | regrower rule, one plate per regrower (MD44 (a)), G8 (reason clause L17583-17584); the j3/j3b fixtures take `--same-seed` (§2.5, §8.8) |
| §5c procedures: "The first sitting" steps 3 and 7 | L19552-19555, L19574-19583 | `--letters LETTERS`; two roots told apart by exit status and the line "this plate names letters …" (§4.4); step 3's `--letters LETTERS` (builder r3 row 6.6) and its skip sentence for a root step 1 plans no letter for (builder r5 row 6.12), step 7's skip sentence for a root that has grown no letter (MD35 (b)) (§4.4) |
| §5c procedures: "When create refuses a root" | L19679-19683, L19688-19734 | the mask refusals are warnings (§4.5): the six rows L19727-19732 (the four mask-refusal forms, disjoint masks, `--seeds` in a mask) are deleted, with their clauses in step 4 (L19694, "(the mask refusal: a root makes no co-signer's seed)") and step 6 (L19704-19707's mask, disjoint-mask and `--seeds`-in-mask remedies; L19712's "the mask refusal's only-letter form, the mask refusal's no-seat form, or"); the key-check and root-key rows and their remedies stay; step 2.2's "else run `mr child --network NET`" → "`mr child --network NET --letters LETTERS` (LETTERS as in \"The first sitting\" step 3)" (L19682; builder r3 row 6.6; §4.4) |
| §5c procedures: letter A note | L19920-19924 | the letter A note (G10b) |
| §5c procedures: "Where each item is stored", the root plate | L19926-19935 | §4.8, *The root plate's texts on later cards* |
| §5c procedures: "Restoring from the root plate" | L19987-20012, L20032-20043, L20050-20054 | L19993's "(the chain still walks the whole mask)" → "(words of letters outside `--letters` are never printed)"; more than one root plate and the exit-2 paragraph (L19995-20004): §4.4; "Words printed without a card" (L20032-20043; `root_procedures.in:607-609`) gains §3.7's sentence for a fresh letter on a later card (builder r4 rows 2.12, 6.10); "Later cards" (L20050-20054): §4.8 |
| §5c procedures: "Recovery without mr" | L20136-20141, L20167 | step 3 quotes the old index line of "the first card's notes" ("root N made letters L (BIP-85 BIP-39 application, English, 24 words, index I, …)"): it reads index I from the line "root N: … it has grown letters L (index I, …)" in the notes of the card that grew L (the first card, or the later card whose `--root -` run grew it), or from the journal's entry "seed L was grown from P at BIP-85 index I" (MD43 (b), §4.6); L20167 window text |
| §5c procedures: "Rehearsing the root" | L20173-20190 | step 1's `--letters LETTERS` and its skip sentence for a root that has grown no letter (MD35 (b)) (§4.4) |
| §5d an addendum's seats and hot flags | L20454-20457, L20600-20601 | R-Q3 as amended (§4.8) |
| §5d fresh letters | L21506-21560 | AT16's grown form (§2.7); AT15, AT17 unchanged |
| §5d *The successor command*: parts 1b and 1c, "What \"…\" stands for" (builder r5 row 6.9) | L21603-21649 | §4.8 *The composed successor command*: part 1b's " `--root -`" in the own-root form; the new part 1c (" `--grown <L>=<P>`" per value as given, or " `--grown none`"; `mr lost-or-stolen`'s `GROWN_FROM`, §4.9); "…" adds, before "Never a `--replace`", the part 4a seats' parents in `--seeds` (G28) and the `--no-plate` flags of the later-card line but for a letter whose seat is in <R> (MD49 (a)); AT18 line 4 and part 1b's spec lines: §8.11 |
| §5d-§7 AT21's cross-references (builder r3 row 2.10) | L21561-21565, L22146-22151, L22159-22161, L22167-22169, L22378-22383, L22409-22415, L22430-22439, L22942-22945, L26707-26716 | AT21 is deleted (§4.8), so each mention goes: L21563-21565 "J2 (AT18, AT21) and J3 (AT47) print whole commands" → "J2 (AT18) and J3 (AT47) …"; item 4 (L22148-22151) "J2's rows (AT18, AT21) define their <R>, kind, letters and the J2 parts below" → "J2's row AT18 defines its <R>, kind, letters and the J2 parts below"; item 8 (L22159-22161) "(AT18's line 4, AT21's option (1) and option (2) commands)" → "(AT18's line 4)"; item 9 (L22167-22169) "(AT18's line 4, AT21's option (2))" → "(AT18's line 4)"; L22382-22383 "(T16; an `--addendum-to` run given `--root -` is refused by AT21 with or without it)" → "(T16; an `--addendum-to` run given `--root -`, the own-root form, takes it as any addendum run does, not required: §5e *A root grows at any sitting*)"; part 3 (L22409) "(AT21's option (2))" → "(AT47's root line)", and its last item (L22413-22415) "and each seat the addendum run adds, `@<s>`, its letter from the letters step (*AT21*, below)" is deleted (no row prints part 3 from an addendum run now); part 4a (L22430-22439) "In AT18's and AT21's commands … (in AT18 the key the addendum run was given for it; in AT21 (2) the new seed's key …) and WORD1 its seed's first word (for a seat a new root fills, …). So the design note's AT21 (2) \"…\" item … is printed here, not in \"…\"." → "In AT18's command, for each seat `@<s>` the addendum run adds …, KEY the key the addendum run was given for it and WORD1 its seed's first word"; step 7 (L22942-22945) "then AT21 when `--root -` is given (or AT17, when no letter is fresh, or AT18, when AT21 would print neither option: *AT21*, *No room*); then no room (AT18 in full)" → "then no room (AT18 in full)"; `create`'s J2 flag text (L26707-26716): "`--root -` with `--addendum-to` is refused with AT21, and with `--supersedes` allowed only when every root-made seat is replaced (AT22)" → "`--root -` with `--addendum-to` or `--supersedes`, without `--root-first-card`, is this set's own root growing fresh letters (the own-root form, G21-G24, G27), and with `--supersedes --root-first-card` a new root, allowed only when every root-made seat is replaced (AT22)"; "`--root-letters <L,…>` (only with `--addendum-to` or `--supersedes`; required with `--supersedes --root -`) names the letters the set's roots made" → "`--root-letters` (only with `--addendum-to` or `--supersedes`; required with `--root -` there, G24 and §5e's refusal; one value `<n>:<L,…>` or `<n>:none` per root, or the bare list or `none` for a one-root set) names the letters the set's roots have grown"; "`--root-first-card` (only with `--root -`, required with it, T25, AT23)" → "`--root-first-card` (only with `--root -`; required on a first card, T25, AT23; on a later card it marks the new-root form, and G23 refuses it with `--addendum-to`)" |
| §5d the hot seat on a later card: H-N | L21664-21668 | "<P'> is never a root's child (§5c, T11m)": T11m is a warning now (§4.5), so the cite no longer holds the rule; it reads "(§5c; W-14 grows no seed that fills no seat)" (MD34 (a), L216) |
| §5d the journal; kit sheets of a later card | L21869-21890, L21895-21902 | the grown-from entry (§4.6); a grown new seat's plate or `--no-plate` |
| §5e roots on a later card, `--root-letters`, T25/AT23/AT24, AT26 | L22203-22338 | §4.8: "first card only" deleted; own-root form; G21-G24, G27; T25/AT23/AT24/AT26/AT26b/AT87c texts; L22229's "T2 to T7, T11m" → "T2, T3g, T5, T7 (T4, T6's mask forms and T11m as §4.5's warnings; T4m removed)"; L22292-22294's "(AT21's option (2) command, AT28, AT29 and the successor's rehearsal line)" → "(AT28, AT29 and the successor's rehearsal line)"; L22325-22326's "With `--addendum-to`, T25 does not fire: AT21 does (above)." → "With `--addendum-to`, T25 does not fire: `--root -` there is the own-root form, and `--root-first-card` with it is G23 (above)." (builder r3 row 2.10) |
| §5e T10 | L22339-22376 | every letter B … P (MD27 (a)); new-root form only; L22360 "mask warnings" |
| §5e step 10 before AT80 | L22428-22430 | "if no root grows <P'> in this run" (MD27 (f)) |
| §5e AT21 | L22441-22571 | deleted (§4.8) |
| §5e AT22 | L22572-22603 | role tokens (§2.9); the old-root way out (§4.8) |
| §5e AT28, AT29, the rehearsal line | L22605-22679 | one literal command per root plate, each `--letters <root n's letters>` (MD33 (c) with MD37 (a), L216); a `none` value counts as given (MD35 (b)); the seat-seed regrower's `--parent -` command (MD25 (a)); AT29's grandchild form `mr child --network <net> --letters <L> <card strings>`, its card the first in the run's order where the seat has its fingerprint (MD36 (a)); the successor line drops its "replaced on this card" clause, prints on every own-root later card and carries `--card <each other live card>` (MD39 (a), §4.8) |
| §5e AT27, AT20 | L22680-22691, L22693-22701 | AT27 on walked letters (MD27 (d)); AT20 deleted (MD28 (a)) |
| §5e New seats and replaced seats | L22779-22783 | R-Q3 as amended (§4.8) |
| §5e pages: "Adding a person (addendum)", "Replacing a seat" | L22824-22848, L22883-22890 | §4.8: grown seeds; ROOTLINES (the later-card line's flags, `--no-plate` included); the grown-from line copied whole, a replaced seat's `--grown` value and `--no-plate` flag dropped and printed back (MD47 (b), RF L231); the new seed's value only with its parent given (G28) |
| §5e step 10 of a later-card run | L22956-22962 | "AT80's deferred form right after the mask checks" → "right after the mask warnings" |
| §5f threat table; compromised seeds | L23031-23041, L23053-23073 | three rows (§4.9); O26 unchanged |
| §5f `mr lost-or-stolen` | L23079-23085, L23183-23192, L23301-23306, L23349-23357, L23365-23393, L23555-23566, L23597-23624 | `--grown`; `T_c`; carriers; AT41/AT42 (§4.9); the `--root-letters` description (L23183-23186), AT34 (L23301-23306), AT87 (L23349-23356) and the gone seat's <why> (L23561-23564): each 'every line "root … made letters …" in the kit notes of this set's cards (…)' → 'the line "root <n>: … it has grown letters …" in the kit notes of this set's newest card'; AT87's "as T11m makes such a parent never root-made" (L23350-23351) reads "as W-14 grows no seed that fills no seat" (MD34 (a), L216); the `--root-letters` texts of this section: §8.11 |
| §5f AT47 | L23700-23830 | <R> with grown seats; part 1c; line 10's quote (L23805-23811) |
| §5f pages | L23944-23979, L23980-24041, L24042-24068, L24092-24101, L24158-24160 | `--grown` in the commands, the flags as printed (§4.9); L23965-23968's "its kit notes have a line \"root … made letters …\"" and "every such line in the kit notes of this set's cards (…)", and L24050-24052's LETTERS, read the later-card line's `--root-letters` values of the newest card (ROOTLINES); L24066-24068's "Do not give it to `--root` (T10 refuses it)" names G27 too, and the page adds the sentence on a root stolen while it had grown no letter (I4, §4.9); L24098-24100's "for a seed a root made (your kit notes' line \"root … made letters …\" lists its letter), from the root plate" → "for a grown seed (your kit notes' grown-from line, or the line \"root <n>: … it has grown letters …\", names its letter), from its parent's plate, or its regrower's through its parent" (as AT42, §4.9); L24058-24060 ("Its new seeds are ordinary seeds, or a new root's children") unchanged (O26); the journal's setup page (§4.6) |
| §5f kit notes order | L24179-24198 | new lines before AT72, AT52, AT73; role tokens (§2.9) |
| §6 guardrail example | L25034 | "the suggested Δ of 65,536 blocks (2Δ is about 2.2 years …)" → 52,560 (2Δ about 1.8 years at 9 minutes) |
| §6 dates; Δ as a duration | L25250-25260, L25528-25530 | band (§6.8); the Δ band (§6.3) |
| §7 output: values named by flag and position (builder r3 row 2.12) | L26489-26494 | the example "`` `--role` value 2: unknown role (creator, heir, cosigner or helper) ``" → "… (creator, heir, cosigner, executor, gift or helper) ``" (§2.2) |
| §7 `create` synopsis | L26621-26647 | new flags (`--grown <L>=<P>|none …`, `--pin-epoch <k>:<e> …`, §8.3); L26631's `--role` reads "`--role (<name>=creator|heir|cosigner|executor|gift:<seeds> | <name>=executor | <name>=helper) …`" (§2.2; builder r4 row 2.10); L26646's "[--root-letters <L,…>]" → "[--root-letters <[N:]L,…|none> …]" (MD37 (a), §8.11) |
| §7 `create`: the root's prompts and checks | L26756-26764 | "the root-form refusal, T4, T4m, the published-tail refusal" → "the root-form refusal, T4 (the warning G10a), the published-tail refusal" |
| §7 *Root mode: keys, mask checks, report, kits* | L26775-27013 | expected-child rule (MD11 (a), split per root, I8; on a later card in the own-root form, §4.5's MD46 (d) set, and T20c/T20r's ordinary-seed remedy before <the root-refusal tail>); the mask checks become warnings (L26835-26861), and their last sentence, "With these, no card whose seats disagree with the mask is ever minted, so T8 cannot fail for a mask reason", is deleted; the index line (L26934-26940; C5 as amended by MD43 (b), §4.6); the report's "root <n> has now made letters <list>; it makes no other card" (L26885-26886) as AT26 (§4.8); the root rehearsal line (L26941-26949; `--letters`, §4.4); the later-card line (L26955-26962; §4.6: every card, every flag); the J11 line's "(… the chain still walks the whole mask)" (L27006-27008) → "(… words of other letters are never printed)"; the "has no key" root tail (L26827-26834): "for a seat whose letter is in a mask" → "for an expected child seat of a root (§4.5)", and its command "`mr child --network <net>`" → "`mr child --network <net> --letters <L>`" (builder r3 row 6.6; §4.4); the root index line one per root with MD35 (b)'s "it has grown no letter yet" (§4.6); T8 and the rehearsal line not printed for a root that grew no seat (§4.4) |
| §7 *Root mode: day-0 checks* | L27014-27129 | T8 (L27093-27103): `--letters <letters>` and "every letter of `--letters`" (§4.4); "The first card" (L27104-27125) unchanged (§4.8) (builder r2 row 2.15); L27126-27127 "**Roles** list letters as before (no new tokens). A root child's letter is in the creator's or an heir's role (T6)." → "**Roles** list letters as before, with the tokens `executor` and `gift` too (§5c *Kits by role*). A root child's letter is in the creator's, an heir's or a gift recipient's role, else T6's mask forms warn (§5c)." (builder r3 row 2.12; §2.2) |
| §7 *Root mode: order of the run* | L27130-27140 | "T4 and T4m (letter, mask)" → "T4 (the warning G10a)"; "the mask checks (disjoint masks, T11m, T6, a `--seeds` letter in a mask)" → "the mask warnings (§4.5)"; "T10" → "T10 in the new-root form, or the own-root check (G21, G22) in the own-root form (§4.8); then the depth check (G19)" (builder r2 row 2.15) |
| §7 template presets | L27144-27240, L27453 | gift presets (MD21 (a)); privacy note 52,560; default Δ and its band line (L27156-27158); L27453 "`delta_blocks` defaults to 65,536 and is printed" → 52,560 |
| §7 `create`: `--role` is mandatory (builder r5 row 2.10) | L27577-27578 | "`--role` is mandatory, one per participant (§5c, kits by role, §9 Q26), with letters for every role but helper" → "… one per participant and role (§5c, kits by role, §9 Q26; W-14 MD45 (a)), with letters for every role but helper and an executor without letters" (§2.2) |
| §7 `create`: the horizon (builder r3 row 2.14) | L27657-27663 | "takes **11 … 31** years (§3)" (L27660) → "takes **11 … 63** years (§3)"; the rest unchanged |
| §7 `member --for-spend`: the recipe's root-plate clause (builder r3 row 2.15) | L28343-28349 | "on the offline computer, `mr child`, the plate typed at its prompt, prints the words of the seeds it made" → "on the offline computer, `mr child` with this card, the plate typed at its prompt, prints the words of the seeds it grew that this card holds" (§4.8; `handout.rs:1265`) |
| §7 `mr root` | L29122-29179 | `--letters none`; G14 |
| §7 `mr child` | L29180-29253 | §4.4; the no-card heading (L29234-29241; `child.rs:162`) gains §3.7's sentence for a fresh letter on a later card (builder r4 row 2.12) |
| §7 `current` | L30700-30893 | `--pin-epoch`, which conflicts with `--lead` (§6.5) |
| Matched by `sites.py`, unchanged (each read) | L15166-15171, L15806-15821, L19470-19473, L20660, L22964-22976, L24364-24369 | L15166-15171 (T22's root form) and L19470-19473 ("Choosing a root passphrase"): "the root plate restores nothing: the seeds it made then live only on your signers", still true of every seed a root grew; L15806-15821: a test vector that gives `--delta-blocks 65536` itself (valid under W-14); L20660: "applies to a first card only" is `--horizon`'s rule; L22964-22976: *Texts J2 retires*, a record of J2's rewording (its "§7 `mr child`'s mask refusal (AT20)"); L24364-24369: a record of J3's r1 decision ("the `--root-letters` re-run (I-6)") |

Each numbered "Build impact" item of the spec PR gets a FOLLOWUPS line `owed-to-build`
(RULES).

### 8.7 GUI spec sections to change

| Section | Lines | Change |
|---|---|---|
| §2 D13, D14 | L1302, L1303 | Sitting build takes words (Q2) and mints a card that seats a seed grown at this sitting (S5m, MD40 (b): "no cold seed online" stands); "word 1 random" → planned letters (MD8 (a)) |
| §4.1.1 library API | L1364-1511 | `grown`, `root_from_draws`, final-word crate (sitting only); new create request fields; L1396-1398 reads "no request of the online build sets `root` …" (MD40 (b)) |
| §4.6.2 Sitting rules | L3069-3346 | the Sitting build; file I/O (§3.6) |
| §4.6.3 Seed sitting | L3347-3502 (L3414 "A seed is never made on a computer. Word 1 is random") | S2-S5 |
| §5.4 dates | L3895-3907 | band |
| §8 table, §8.3 | L4183-4208, L4290-5180 | screens 1-12 (§7.2) |
| §10.3 local state | L5315 ff. | backup strategies, FIXED/ETERNAL, names in the profile |
| §12 several setups | L5422-5463 | refuges on one chain; a second chain only past 8 |

### 8.8 Test vectors and TRACE rows (counts by command, master TRACE)

Every count below is the output of its command, run from the repository root on this
branch: `python3 -I design/w14-tools/counts.py` runs each with `bash -c` and printed these
rows. In the commands, `\|` stands for `|`.

| What | Command (master tree) | Count | Fate |
|---|---|---|---|
| Root-mode TRACE rows, FI-2/3/6/7/8/9/10 (data rows; the header row is `| Spec § |`) | `for r in 5630,5671 5672,5731 5813,5874 5875,5927 5928,5951 5952,5962 5963,5987; do sed -n ${r}p design/TRACE_mr_v0_1.md \| grep '^\| ' \| grep -vc '^\| Spec § \|'; done \| paste -sd/` | 23/40/41/30/17/4/18 | re-quoted; below the changed ones |
| chain vectors (`fi_chain_*`; one is also the filter row below) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -o 'fi_chain_[a-z0-9_]*' \| sort -u \| wc -l` | 5 | rewritten (walk 2b values, §4.3) |
| mask-reading vectors | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -o 'fi_mask_reading_[a-z0-9_]*' \| sort -u \| wc -l` | 3 | kept as reading vectors (words 1–2); child indexes after the first letter rewritten |
| source vectors | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -oP 'fi_root_source_(coins\|dice\|pills)_[a-z0-9_]*' \| sort -u \| wc -l` | 3 | D's index rewritten (B's stays) |
| T4m | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'fi_root_t4m_empty_mask_refused'` | 1 | deleted; new row: mask 0 accepted |
| mask refusals → warnings | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -oP 'fi_create_root_(t11m_[a-z0-9_]*\|disjoint_masks_refused\|seeds_letter_in_mask_refused_unless_child)' \| sort -u \| wc -l` | 3 | rewritten as warning rows |
| T6 rows (both mask forms; the root-refusal tail) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP '\bT6\b'` | 4 | rewritten as warning rows (§8.6, *Which seats are root children*) |
| AT20 rows (`fj2_child_at20_text`, `fi_mr_child_letter_outside_mask_usage`) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'fj2_child_at20_text\\|fi_mr_child_letter_outside_mask_usage'` | 2 | deleted (MD28 (a)); new rows: a letter outside the mask grows |
| successor-index filter rows | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -oP 'fi_(chain\|mr_child)_letters_filter_d_at_b_successor_index' \| sort -u \| wc -l` | 2 | deleted (no shared counter) |
| `mr child` default letters | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'fi_mr_child_letters_default_every_mask_letter'` | 1 | rewritten (card letters, two levels, C3) |
| rows quoting "this root makes letters" | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'this root makes letters'` | 2 | re-quoted to G14 (§3.3) |
| AT21 rows | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP '\bAT21\b'` | 16 | deleted (§4.8) |
| T25 / AT26 or AT26b / AT22 rows | `for id in T25 'AT26b?' AT22; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 4/6/10 | re-quoted (§4.8); new rows for G21-G24, G27 |
| T10 / AT27 rows | `for id in T10 AT27; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 3/1 | T10: every letter (MD27 (a)); AT27: walked letters (MD27 (d)) |
| AT28 / AT29 rows | `for id in AT28 AT29; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 11/3 | re-quoted (one command per root plate, MD33 (c); AT29's grandchild card, MD36 (a); `--parent -`) |
| rows quoting "root … made letters" | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'root … made letters'` | 17 | re-quoted to the new index line (§4.6, §4.8) |
| rows quoting "it makes no other card" | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'it makes no other card'` | 2 | re-quoted (AT26, §4.8) |
| test files quoting "made letters" | `grep -rl 'made letters' crates/*/tests --include='*.rs' \| wc -l` | 12 | texts updated |
| T8 rows quoting "every letter the plate's mask lists" / test files | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c "every letter the plate's mask lists"; grep -rl "every letter the plate's mask lists" crates/*/tests --include='*.rs' \| wc -l` | 1 / 2 | re-quoted: `--letters`, "every letter of `--letters`" (§4.4) |
| rows quoting "rehearse yearly" / test files | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'rehearse yearly'; grep -rl 'rehearse yearly' crates/*/tests --include='*.rs' \| wc -l` | 3 / 4 | re-quoted: `--letters` (§4.4; the successor's line per root, §4.8, MD33 (c)) |
| rows quoting the root plate's "first card only" texts / test files | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c "after this first card's sitting\\|first card only (a re-run\\|never give this to"; grep -rl "after this first card's sitting\\|first card only (a re-run\\|never give this to" crates/*/tests --include='*.rs' \| wc -l` | 1 / 1 | re-quoted (§4.8, *The root plate's texts on later cards*) |
| rows quoting the later-card line / test files | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'later cards are addenda or successors'; grep -rl 'later cards are addenda or successors' crates/*/tests --include='*.rs' \| wc -l` | 1 / 4 | re-quoted (§4.8) |
| AT15 / AT16 / AT17 rows | `for id in AT15 AT16 AT17; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 3/3/5 | unchanged; new row: AT16's grown form |
| AT41 or AT42 / AT47 rows | `for id in 'AT4[12]' AT47; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 15/38 | unchanged; new rows: `--grown` in `T_c`, carriers, AT42's grown form, part 1c |
| AT52 / AT72 / AT73 rows | `for id in AT52 AT72 AT73; do grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP "\b$id\b"; done \| paste -sd/` | 9/11/13 | AT52 re-quoted for `executor` (§2.9); new row: order of the new lines |
| horizon range rows | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c '31 years\\|11 …\\|… 31\\|horizon_32\\|horizon 32\\|5 bits'` | 13 | re-quoted to 11 … 63 |
| horizon vector files | `grep -rli horizon crates/mr-codec/tests/vectors \| wc -l` | 80 | unchanged bytes (MD26 (b)); one decode vector changes meaning (§6.4) |
| floor-flag rows | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -ci 'floor flag'` | 5 | re-quoted (the flag is the horizon's high bit) |
| suggested-delta rows (`suggest` / `65,536` or `39,321,600`) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'suggest'; grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c '65,536\\|39,321,600'` | 14 / 11 | re-quoted |
| test `.rs` files mentioning 65,536 | `grep -rl '65,536\\|65536\\|65_536' crates/*/tests --include='*.rs' \| wc -l` | 25 | updated where the value is the default |
| CLI snapshots mentioning 65,536, of all | `grep -l '65,536\\|65536' crates/mr-cli/tests/snapshots/* \| wc -l; ls crates/mr-cli/tests/snapshots \| wc -l` | 9 / 46 | re-recorded |
| Δ-duration rows ("1 epoch ≈") | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c '1 epoch ≈'` | 1 | re-quoted to the band (§6.3) |
| printed-date rows | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'opens at\\|≈ 20\\|9 minutes'` | 15 | re-quoted to the band |
| CLI snapshots / test `.rs` files holding a "≈ YYYY-MM-DD" date | `grep -lP '≈ \d{4}-\d\d-\d\d' crates/mr-cli/tests/snapshots/* \| wc -l; grep -rlP '≈ \d{4}-\d\d-\d\d' crates/*/tests --include='*.rs' \| wc -l` | 30 / 15 | re-recorded / updated |
| test files holding root-window indexes | `grep -rlP '\b(?!270028\b)27[0-8],?\d{3}\b' crates/*/tests --include='*.rs' \| wc -l` | 5 | rewritten (`fi2_root.rs` the root one) |
| TRACE rows quoting "helper" (§2.2) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'helper'` | 23 | unchanged (`helper` stays, MD10 (a)) |
| unknown-role refusal: test `.rs` files / vector files (§2.2; builder r3 row 2.12) | `grep -rl 'cosigner or helper' crates/*/tests --include='*.rs' \| wc -l; grep -rl 'cosigner or helper' crates/*/tests/vectors \| wc -l` | 3 / 1 | re-quoted: the six-token list (§2.2) |
| floor-flag refusal: test `.rs` files / vector files (builder r3 row 2.11) | `grep -rl 'ReservedFlag("floor")' crates/*/tests --include='*.rs' \| wc -l; grep -rl 'floor_flag\\|floor flag' crates/*/tests/vectors \| wc -l` | 3 / 2 | rewritten: the bit is the horizon's high bit (§6.4); `m4_hdr_vec_floor_flag_refused` (and its manifest entry) becomes a valid header with horizon 52 (`corpus_m4.rs:271-276` writes shape block 0 after the flag; the test's second, truncated header at `m4_header.rs:765-771` stays a refusal) |
| test `.rs` files holding "11 … 31" (builder r3 row 2.14) | `grep -rl '11 … 31' crates/*/tests --include='*.rs' \| wc -l` | 2 | re-quoted: 11 … 63 |
| `--root-letters`: TRACE rows / test `.rs` files (MD37 (a); every site §8.11) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c -- '--root-letters'; grep -rl -e '--root-letters' -e 'root_letters' crates/*/tests --include='*.rs' \| wc -l` | 61 / 12 | the bare form stays valid, so their commands run unchanged; rows quoting a changed text re-quoted (§8.11); new rows for the per-root form |
| "the seeds it made": TRACE rows / test `.rs` files / other test files (snapshots, runs.json) (builder r3 row 2.15) | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'seeds it made'; grep -rl 'seeds it made' crates/*/tests --include='*.rs' \| wc -l; grep -rl 'seeds it made' crates/*/tests \| grep -vc '\.rs$'` | 1 / 4 / 4 | re-quoted or re-recorded where they quote the root-plate note or the recipe clause (§4.8) |
| test files quoting the "has no key" root tail (builder r3 row 6.6) | `grep -rl 'never generates a seed: on the offline computer' crates/*/tests \| wc -l` | 1 | re-quoted: `--letters <L>` (§4.4) |
| test files holding the role list `creator|heir|cosigner` (the no-role refusal, the synopsis; builder r4 row 2.10) | `grep -rl 'creator\|heir\|cosigner' crates/*/tests \| wc -l` | 3 | re-quoted: the six-token help, refusal and synopsis (§2.2) |
| "two `--role` values": test `.rs` files / vector files (MD45 (a)) | `grep -rl 'two `--role` values' crates/*/tests --include='*.rs' \| wc -l; grep -rl 'two `--role` values' crates/*/tests/vectors \| wc -l` | 2 / 1 | re-quoted: "for <name> as <role>: list every letter in one value" (§2.2); new rows: one name, two roles |
| root-mode journeys built on j3 or j3b: `fj2_base/runs.json` entries / test `.rs` files naming `j3()` or `j3b()` / TRACE rows (MD44 (a), I7) | `grep -c '"j3b\?": {' crates/mr-cli/tests/fj2_base/runs.json; grep -rl 'j3()\\|j3b()' crates/mr-cli/tests --include='*.rs' \| wc -l; grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cP '\bj3b?\b'` | 2 / 12 / 7 | re-recorded with `--same-seed`: `multi(2,@0,@1,@2)` over one root's children meets G8 (§2.5) |
| later-card `create` runs that G30 now refuses: test `.rs` files / their lines / TRACE rows (upper bounds; builder r5 row 6.10) | `grep -rlE -e '--addendum-to\|--supersedes' crates/*/tests --include='*.rs' \| wc -l; grep -rhE -e '--addendum-to\|--supersedes' crates/*/tests --include='*.rs' \| wc -l; grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cE -e '--addendum-to\|--supersedes'` | 20 / 165 / 80 | every `create` run with `--addendum-to` or `--supersedes` gains `--grown none` (or its set's values); TRACE rows that quote a whole later-card command are re-quoted; new rows: G30 and its `none` form |
| `--heir-card` and "card mode" (MD48 (a)): spec lines from L10329 / TRACE rows / test `.rs` files naming `--heir-card` / `crates/*/src` lines | `awk 'NR>=10329' design/SPEC_refugium_mr1.md \| grep -cE -e '--heir-card\|card mode'; grep '^\| ' design/TRACE_mr_v0_1.md \| grep -cE -e '--heir-card\|card mode'; grep -rl -e '--heir-card' crates/*/tests --include='*.rs' \| wc -l; grep -rE -e '--heir-card\|card mode' crates/*/src \| wc -l` | 53 / 16 / 18 / 59 | the texts that key a card mode on an `heir` role read "heir or gift" (§2.2, §8.2, §8.6's row); the rest cross-reference §5c *Heir card modes*, unchanged; new rows: a gift name's mode, one mode for a name with both roles |

New rows (an estimate for the plan, by group, not a count of anything that exists):
walk 2b (30 values × 2 coins as 4 rows) 4; G1-G32, G25 excepted (G10a and G10b two rows; G32 four) 35; `--parent` (§4.4) 10; the two-level walk 4; C3 hint lines 4; roles, one name with two roles, and §2.9's role-keyed texts 8; presets 4; horizon 6 bits and the floor-flag vector 4; date band 4; Δ band 2; `--pin-epoch` per shape, and `current`'s conflict with `--lead` 3; refuges block, @i and alone-spend tables 6; refuge names and `fixed` 6; the own-root form (§4.8) 6; index, grown-from, later-card and regrow lines 5; `lost-or-stolen --grown` (§4.9) 6; printed checks naming `--letters`, one root and two (§4.4) 2; the per-root `--root-letters` (forms, refusals, per-root AT28 and successor line with the chain cards, part 1b, `lost-or-stolen`'s union) 7; a root that grows no seat (MD35 (b): no T8 or rehearsal line, its warning, index line, `none` warning) 4; the walk-through (MD36 (a), AT29's card) 2; the j3/j3b re-recording 2; a `fixed` line with a value 1; step 3's and the remedies' `--letters` 2; MD46 (d)'s own-root expected set and its remedy 2; MD47 (b)'s drop rule and G31's dropped clause 2; `--heir-card` for a gift role 2; `--no-plate` on later cards (the line, the root-made carry, G31's clause) 2; part 1b's " `--root -`" and part 1c (AT18, AT47) 3; `--grown none` beside a value 1; `lost-or-stolen --grown`'s G32 refusals 2; G30's `none` form on a later card 1: about 146.

### 8.9 Toolkit manual `mr` chapter (lockstep)

`mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md`: every flag of §8.3 (create's
five new flags, `--grown <L>=<P>`, `--accept-grown-cosigner`, `--no-plate`, `--pin-epoch
<k>:<e>`, `--refugium-of`; its two role tokens and `--role` repeated per role; the four
presets, the `--shapes` lines `name` and `fixed`, the `--horizon` range, `--root -` on later
cards; `root --letters none`; `child --parent -`; `current --pin-epoch`; `lost-or-stolen
--grown`), the new texts the chapter quotes, AT20's and AT21's removal, the band dates in
its examples, and the doc-flag-lint mutation test (RULES "Build gate = full CI"). r4 adds,
at origin/master 4091d6f8: the per-root `--root-letters` of `create` and `lost-or-stolen`,
at each of the 36 lines `python3 -I design/w14-tools/rootletters.py --list` prints for the
chapter (§8.11's manual row); the `--delta-blocks` help row (L2786, "(a preset's default:
52,560)", §6.3); the flag-and-position example (L3230, the six-token role list, §2.2). r6
adds, at the same 4091d6f8 (builder r5 rows 2.11, 6.10, 5.3): the `--role` help rows
`45-mr.md:2818` (`create`) and `:4241` (`upgrade`, with its tail) take §2.2's new help, and
`:2826` and `:4249` (`--horizon`, "(11 … 31; 10 is the default, …)") read "(11 … 63; …)";
the 13 lines naming a later-card command (`git show
origin/master:docs/manual/src/40-cli-reference/45-mr.md | grep -cE -e 'create
--(supersedes|addendum-to)'` = 13, run in the toolkit checkout) take `--grown` (TX5); of
the 13 lines naming `--heir-card` or "card mode" (`… | grep -cE -e '--heir-card|card
mode'` = 13), those that quote a text §8.6's *Heir card modes* row changes take it: `:2819`
and `:4242` (the help), `:3751-3755` (the section), `:4041-4043` (the refusals) (MD48 (a)).

### 8.10 Build order (two side-by-side plans)

1. mr spec PR (§8.6), then the mr build (codec, CLI, vectors, TRACE, manual chapter).
2. Toolkit crate split (§8.5), any time before step 4.
3. GUI spec PR (§8.7), reviewed beside the mr spec PR (shared API names).
4. GUI build: online screens first (they need only the new mr-codec API), then the Sitting
   build (`sitting` feature, final-word crate).

### 8.11 The per-root `--root-letters`: every site (MD33 (c) with MD37 (a), MD35 (b); L216)

Counted by `python3 -I design/w14-tools/rootletters.py` (its `--list` prints every line),
run on this branch:

```
spec lines naming --root-letters: 57 from §1 on (L10329), 69 in all
TRACE rows naming --root-letters: 61
code, crates/*/src: 62 lines name the flag, 43 an identifier containing root_letters, in 15 files
tests, crates/*/tests (.rs): 195 lines in 12 files
vectors, crates/*/tests/vectors: 0 lines in 0 files
GUI, refugium-wallet origin/main: 3 lines (1 spec, 2 test, 0 other)
toolkit manual 45-mr.md, mnemonic-toolkit origin/master: 36 lines
```

The 12 spec lines before §1 are status and history (kept, as §8.6's history row). In the
texts below, ROOTLINES stands for the phrase (MD37 (a); I3's literal line, §4.6): 'the
`--root-letters` values of the line "later cards …" in the kit notes of this set's newest
card, as printed (one value per root, `<n>:none` for a root that has grown no letter yet;
the bare list when the set has one root)'. Every new text is **(proposed)**. `sites.py`
reads this table's Lines cells with §8.6's: each of the 57 spec lines lies in a row of one
of them.

| Section | Lines | New text |
|---|---|---|
| §5c "Restoring from the root plate": "Later cards" | L20050-20054 | §4.8's new paragraph (`root_procedures.in:625-629`) |
| §5e *Root-made seats*: the flag and its help | L22247-22260 | "`create --root-letters <L>,<L>…` or `none` (a set with one root, its root 1), or, with two or more roots, `--root-letters <n>:<L>,<L>…` or `<n>:none`, repeatable, one value per root (<n> the root's number in the notes' line \"root <n>: …\"); letters B … P, either case; a letter given twice in one value counts once; refused, usage, exit 2: `none` with a letter, a letter in two values (§4.8's texts), any other value (the parser's text, §4.8), the repeated and mixed values (MD38 item 1 (a)), and values that skip a root number (I3)". Its help, both forms (`chain_text.rs:2127` `ROOT_LETTERS_HELP`): "The letters your set's roots have grown, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` or `<n>:none` per root, or the bare list (or `none`) when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill" |
| §5e: required with a new root | L22261-22266 | the refusal (`ROOT_LETTERS_NEEDED`, `chain_text.rs:2132`) fires on `--supersedes --root - --root-first-card` without `--root-letters`: "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (ROOTLINES): a new root must replace every seat they fill"; the own-root form's is G24 (§4.8) |
| §5e: root-made seats | L22267-22273 | "whose letter there is in `--root-letters`" → "whose letter there is in a value of `--root-letters` (their union, §4.8)"; the rest unchanged |
| §5e: AT87c | L22273-22291 | "… Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, …" → "… Copy the values again: ROOTLINES. If <L> is not in that line, …"; the rest unchanged (`chain_text.rs:2005`) |
| §5e: without `--root-letters` | L22292-22294 | §8.6 (AT21's option dropped) |
| §5e: AT26b | L22295-22306 | prints in a `--supersedes` run given `--root -` and `--root-letters`, and in the own-root form on `--addendum-to` (r3); text: "`--root-letters <values>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter not in root <n>'s value, or a root <n> that has no value here, stop and run `create` again with ROOTLINES: a letter left out keeps that seat's old-root seed on this card", <values> the run's values as part 1b prints them, joined by " --root-letters " (`chain_text.rs:2021`); G31 follows it (§2.6) |
| §5e: part 1b | L22402-22408 | " `--root-letters <list>`" → one " `--root-letters <value>`" per value, as §4.8 *The per-root `--root-letters`* prints it (`chain_text.rs:1475-1508`) |
| §5e: AT21's forms | L22462-22472, L22479-22490, L22553-22561 | deleted with AT21 (§4.8) |
| §5e: AT28 | L22605-22640 | §4.8: one command per root plate, `--letters <root n's letters>` |
| §5e: AT29 | L22642-22656 | "On a room successor given `--root-letters`" (any value) unchanged; root-made from the union; the grandchild form §4.8 |
| §5e: the successor's rehearsal line | L22658-22678 | §4.8 (per root; `kits.rs:836`, `chain_text.rs:2051`); on every own-root later card, each command with `--card <each other live card>` (MD39 (a)) |
| §5e: AT18 lines 2 and 4 | L22725-22738 | line 2 unchanged: "the run given `--root-letters`" is any value; part 1b echoes the values, with " `--root -`" in the own-root form; line 4 prints part 1c (G30; §4.8 *The composed successor command*, builder r5 row 6.9) |
| §5e pages: "Adding a person (addendum)" step 3, "Replacing a seat" | L22841-22846, L22883-22890 | §4.8 (ROOTLINES: the `--root-letters` values, the `--grown` flags and the `--no-plate` flags, as printed; a replaced seat's `--grown` value and `--no-plate` flag dropped and printed back, MD47 (b), RF L231) |
| §5e: the J2 steps of *What `create` checks* | L22927-22941 | step 1's "(T25 (AT23) when `--root -` is given without `--root-first-card`, then T14, T16) when `--root -` is given without `--addendum-to`; with `--addendum-to`, none of them; then the `--root-letters` refusal when `--supersedes` and `--root -` are given without it" → "(T25 (AT23) when `--root -` is given without `--root-first-card` and without `--supersedes`, then T14, T16) when `--root -` is given without `--addendum-to`; with `--addendum-to`, none of them; then G23; then, when `--root -` is given without `--root-letters`, G24 (no `--root-first-card`) or the `--root-letters` refusal (`--supersedes` with `--root-first-card`); then the per-root `--root-letters` refusals (§4.8)"; step 6 unchanged |
| §5f `mr lost-or-stolen`: invocation | L23079-23085 | "[--root-letters <L>,<L>…]" → "[--root-letters <[N:]L,…\|none> …]" |
| §5f `--root-letters` | L23183-23194 | "**`--root-letters <L>,<L>…`** (O29 = A): the letters the set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (…) gives them, or the journal's setup page (AT70). Its grammar is `create`'s (§5e *Root-made seats*: …)" → "**`--root-letters`** (O29 = A; per root, W-14): the letters the set's roots have grown, ROOTLINES, or the journal's setup page (AT70). Its forms and refusals are `create`'s (§5e *Root-made seats*); `mr lost-or-stolen` reads the union of the values"; "in `--root-letters`" → "in a value of `--root-letters`". Its help (`crates/mr-cli/src/lost_or_stolen.rs:44-46`): "The letters this set's roots have grown: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated, or `none`); needed when `root` is named" |
| §5f: the argument parser's refusals | L23257-23260 | "an invalid `--root-letters` value" → "an invalid `--root-letters` value, or values §5e's per-root form refuses" |
| §5f: AT34 | L23301-23306 | §4.9's text (`lost_text.rs:101`) |
| §5f: step 7's order | L23309-23324 | unchanged (`--root-letters` read as the union) |
| §5f: AT87 | L23349-23358 | "copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page" → "copy the values again (ROOTLINES), or from the journal's setup page"; its T11m clause per MD34 (a) (§8.6) (`lost_text.rs:185`) |
| §5f: the gone seat's <why> | L23555-23566 | "run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards" → "run this again adding ROOTLINES" (`lost_text.rs:602`) |
| §5f AT47: line 10, part 1b, the root line | L23805-23813, L23823-23840 | line 10: "if a root made any seed of this set, add ROOTLINES after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved" (`lost_text.rs:771`); part 1b echoes the values (§4.8; `crates/mr-cli/src/lost_or_stolen/succ.rs:210-260`); the root line's "added after `--root-letters <rl>`" → "added after part 1b's `--root-letters` values", and "<rl> part 1b's list" → "part 1b's values" (`chain_text.rs:2246-2271`) |
| §5f page `something-is-lost-or-stolen-first-steps` | L23962-23968 | "On a set made with a root (its kit notes have a line \"root … made letters …\"), always add `--root-letters` with the letters from every such line in the kit notes of this set's cards (…), or from the journal's setup page." → "On a set made with a root (its kit notes have a line \"root N: … it has grown letters …\"), always add ROOTLINES, or copy them from the journal's setup page." (`fold_j_pages.in:199`) |
| §5f page `the-root-plate-is-stolen` step 1 | L24049-24053 | "…, LETTERS from every line \"root … made letters …\" in the kit notes of this set's cards (…), the rest as …" → "…, `--root-letters LETTERS` being ROOTLINES (one value per root), the rest as …" (`fold_j_pages.in:288-290`); and §4.9's `--grown GROWN_FROM` |
| §5f page "A lost item, kept as lost": the root plate | L24102-24106 | "`--root-letters LETTERS`" gains the gloss of the row above after the command (`fold_j_pages.in:344`) |
| §5f: a record of J3's r1 decision | L24364-24369 | unchanged |
| §7 `create` synopsis; J2 flag text | L26646, L26707-26716 | §8.6 |
| §7 `create`: the later-card line | L26955-26962 | §4.8 (`error.rs:824-829`) |
| §7 `mr lost-or-stolen` synopsis | L29262-29264 | "[--root-letters <L>,<L>…]" → "[--root-letters <[N:]L,…\|none> …]" |

Code, tests, GUI and manual (the files `rootletters.py --list` prints):

| Where | Lines | Change |
|---|---|---|
| `crates/mr-cli/src/create.rs` | 106-110, 330, 403 | the flag repeatable (`Vec<…>`), value name `[N:]L,…`, `parse_root_letters` per value; the cross-value refusals; the field passed as `RootLetters` (§8.2) |
| `crates/mr-codec/src/app/request.rs` | 57-58, 217 | `root_letters: Option<RootLetters>` (§8.2) |
| `crates/mr-cli/src/lost_or_stolen.rs`, `lost_or_stolen/gone.rs`, `lost_or_stolen/succ.rs`; `crates/mr-codec/src/lost.rs` | 47-48, 93-94, 121, 430, 437, 512, 558, 564, 577, 606, 616; 76-77; 210, 223-224, 250, 260; 167-168, 257-259, 348, 382 | the same forms; every reader takes `union()`; part 1b echoes the values; the help text above |
| `crates/mr-codec/src/app/create/chainrun.rs`, `rootrun.rs`; `crates/mr-cli/src/upgrade.rs` | 115-132, 225-232, 611, 1290, 1916-1976, 2090, 2240-2271; 114-115, 164; 272 | root-made seats from `union()`; `t21_letters` per root (AT28); AT26 and the own-root check per root (§4.8); G24 and the cross-value refusals in the usage step; `upgrade.rs:272` passes `None`, unchanged |
| `crates/mr-codec/src/chain_text.rs` | 1380-1508, 1759-1761, 1897, 2000-2024, 2125-2155, 2244-2271 | part 1b; AT21's (deleted); AT87c, AT26b; help, needed, parser and its reason; AT47's root line (texts above) |
| `crates/mr-codec/src/lost_text.rs` | 100-101, 180-185, 599-602, 620, 769-771 | AT34, AT87, the gone seat's <why>, AT47 line 10 (texts above) |
| `crates/mr-codec/src/error.rs`, `kits.rs`, `fold_j_pages.in`, `root_procedures.in` | 826; 836; 89, 134, 199, 288, 344; 627 | the later-card line, the successor's rehearsal line, the pages (texts above and §4.8) |
| tests: `crates/mr-cli/tests/` `fi7_kits.rs`, `fj1_guard.rs`, `fj2_common/mod.rs`, `fj2_guard.rs`, `fj2_pages.rs`, `fj2_root.rs`, `fj2_t21.rs`, `fj3_at47.rs`, `fj3_common/mod.rs`, `fj3_los.rs`, `fj3_pages.rs`, `m12_fold_e45.rs` (12 files, 195 lines); TRACE 61 rows; vectors none | as listed | the bare form stays valid, so every command they run is unchanged; each assertion of a text above is re-quoted; new rows (§8.8): the per-root forms and refusals, AT28 with two roots (j3b), part 1b's echo, `lost-or-stolen`'s union |
| GUI, refugium-wallet f081c7b: `design/SPEC_ui_refugium_wallet.md:4813` (the request field list), `crates/refugium-view/tests/create_round.rs:4871`, `:4942` | 3 lines | the field keeps its name and takes `RootLetters` after the mr-codec rev bump (§8.4); the GUI writes one value per root (§7.2 row 7) |
| toolkit manual `45-mr.md`, mnemonic-toolkit 4091d6f8 | 1209, 2784, 3612, 5139, 5142, 5167, 5227, 5231, 5253, 5298, 5302, 5408, 5424, 5597, 5673, 5681, 5694, 5697, 5841, 6000, 6052, 6131, 6234, 6304, 6563, 6582, 6588, 6592, 6596, 6615, 6616, 6622, 6625, 6660, 6675, 7177 (36) | each quotes a spec text above (or AT21's, deleted): it takes that row's new text, in lockstep (§8.9) |

---

## 9. Must-decide

Every point of r1 to r5 (MD1-MD49, the builders' chosen points, 4.21) is ruled and is body
text (§0's ruled table; MD46-MD49 by RF L228, with the memo
`design/agent-reports/w14-r5-decisions.md`'s option texts). No point is pending. The one
case fold r6 met that no ruling decided (a `--no-plate` flag copied for a seat a successor
replaces or drops; `design/agent-reports/w14-fold-r6-author.md`) is ruled by RF L231,
option (x): the flag is dropped and printed back, as MD47 (b) does for a `--grown` value
(§4.7, §4.8, §2.6 G31).

---

## 10. Stage map (W-14 staged, Brian 2026-10-27)

This note is frozen at 97019092 as the W-14 design record (RF L233 (5)): no text is folded
into it, each stage's spec decides its own text, RF binds (new rulings append to it), and
G-ids and MD numbers keep their values across stages.

**The stages**, in order (RF L232; `design/agent-reports/w14-final-review-fable.md` Part 1
§1, its line ranges, which are this note's at 97019092). CUT marks what no stage builds
(*Cut*, below). Repos: mr is this repository, mr-gui is refugium-wallet's, toolkit is
mnemonic-toolkit.

| Stage | Name | Note sections (lines) | Rules, G-ids, MDs | Repos |
|---|---|---|---|---|
| 1 | Foundation: derivation and record grammar (CLI; no GUI) | §4.1-4.3 (L887-957); §6.4 code part + §8.1 (L2082-2130, L2428-2435); §4.4's printed-checks table only (L1025-1114: T8, root rehearsal line, first-sitting step 7, Rehearsing step 1, Restoring, the remedies); §4.8 *The per-root `--root-letters`* forms, usage refusals, union, part 1b (L1563-1619) and *AT28 and the successor's rehearsal line* per root (L1624-1690, minus MD35/MD39 clauses); §4.6 later-card line (L1211-1235) in its stage-1 form; §4.9 `--root-letters` on `lost-or-stolen` (L1775-1786); §8.11 (L2777-2849); the matching §8.2, §8.3, §8.6, §8.8, §8.9 rows. CUT inside them: the `none` values of a root that grows no seat | walk 2b (RF L99, L177, Q5/G18, T3g); Q4 horizon 6 bits, MD26 (b); MD33 (c), MD37 (a), MD38 item 1 (a); I3's later-card line on every card (MD24 (a) read-only part); builder r2 6.1 (`--letters` on every printed check) | mr |
| 2 | Roles, refuges and timelocks | §2.1-2.2 (L297-388), §2.9 AT52/AT72/AT73 rows (L645-650); §5 (L1848-2012); §6 minus the wire part (L2015-2081, L2131-2319); §7.2 screens 1, 2, 4, 5, 7 (public flags), 8-12, §7.4-7.7 (L2341-2354, L2367-2425); §8.3 `create`/`current` rows, §8.4 online, §8.7, §8.9. CUT inside them: §5.6's `--refugium-of` and its "one of N" line, §6.5's `--pin-epoch` | Q8, MD9, MD10, MD45, MD48, builder r2 5.1; Q1, Q17/MD15, MD6 + r3 5.4, CHOSEN-2, RF L96/L108 tables, Q7/MD14 (CUT: Q7's mr part, MD14), Q10, Q12; D5/Q9/MD5, Q4's GUI field MD22, D8/CHOSEN-1 (I12) (CUT), D1/D6, D9/MD3/MD21, Q11/Q18/MD4/MD32/4.21, MD17; G12, G16, G17 | mr, mr-gui (online) |
| 3 | Root mode under C'-0 and the own-root form | §3.3-3.4 (L720-783); §4.4 rest (L958-1024: C3, AT20 deleted, MD12 exit codes, hint lines, no-card heading; MD30/MD36 excluded); §4.5 (L1116-1159, MD46 (d) in its root-only reading); §4.6 root index line (L1169-1191); §2.7 (L568-592); §4.8 rest (L1301-1562, L1620-1623, L1691-1746 minus part 1c and MD49); §4.9 G27 sentence (L1836-1842); §3.7 root route (L862-868) | C1, C2 (CUT: its no-seat form), C3, C4, C5/MD43 (root part), C6, R2, R4, R5; MD1 (a)/L188, MD2, MD11, MD12, MD23 (c) root part, MD25, MD27, MD28, MD31 items 2, 3, 6, 15, MD35 (b) (CUT), MD38 items 2-3 (CUT), MD39 (a), MD46 (d), I4, I8; G10a, G10b, G14, G20 (root form), G21-G24, G27 | mr (CLI) |
| 4 | Seed making and the Sitting build | §3.1-3.2, §3.5-3.6 (L656-719, L784-853); §3.7 ordinary-seed steps (L856-859, L877-881); §7.1, §7.3 S1-S3, S5, S6 (L2322-2340, L2359-2361, L2364-2365); §8.4 sitting, §8.5 | Q2, Q3, Q13, Q19, MD8, MD13 (c), MD16, MD20, RF L100-103; G14's Sitting reuse | mr-gui, toolkit; mr: one procedure page |
| 5a | Grown seat seeds at depth 1: detection, `--grown`, the kit lines, `--no-plate`, theft | stage 5's sections at depth 1, 5b's texts excepted: §2.3-2.6, §2.8 (L389-567, L593-634); §4.4 `--parent -`, two-level walk, MD36 (L973-1024 rows); §4.6 seat index line, grown-from line, regrow line, journal (L1192-1259); §4.7 (L1267-1300); §4.8 MD41/G29, G20, part 1c, MD47, MD49, AT29 grandchild (L1349-1359, L1725-1746); §4.9 rest (L1751-1835); §7.2 row 3 grown options, row 7 `--grown`/`--no-plate`, §7.3 S4/S5m; §2.5 guardrail; §8.2 regrower/`SeatKey` | stage 5's, less 5b's: D3, D4, D7, R6, MD7/MD44, MD18, MD19, MD24, MD31 items 4, 5, 7, 8, 13, MD34, MD40-MD43 (seat part), MD47, MD49, builder 5.2, 5.3, RF L231, CHOSEN-3; G1-G9, G11, G13, G15, G26, G28-G32 | mr, mr-gui (S4, S5m, screen 3's grown options, row 7's `--grown`/`--no-plate`) |
| 5b | Nesting (grandchildren), frozen as written (RF L232 (1): no ruling reopened) | every depth-2 text of stage 5's sections; among them the two-level walk and MD36's walk-through (§4.4 L973-1000, level-2 rows L1012, L1019-1020), G19 (§2.6 L558), the grandchild forms of G7 (§2.6 L550), G13 (L557), the regrow line (§4.6 L1242-1246), G15 (§4.7 L1274-1277) and AT29 (§4.8 L1691-1702), `T_c`'s second pass (§4.9 L1787-1792) and AT47's grandchild seat (L1816-1818), §2.8's grandchild texts (L593-634), screen 3's grandchild option (§7.2 L2347) and S4 twice (§7.3 L2362) | Q5 (RF L191), Q3 revised (RF L192), MD29, MD30 (RF L210), MD36 (RF L216); G19 | mr, mr-gui (S4 twice) |

**Fixed in stage 1 although the feature comes later** (final review Part 1 §2, each
verified there against the built `mr`):

1. **Walk 2b** (§4.1): a root-made card minted before it has other seeds at every letter after its first (j1's FX1: D at 274161, walk 2b 274131), so a later `mr child` regrows other words. Forced.
2. **`--letters` on every printed `mr child --check`** (T8, root rehearsal, AT28, successor rehearsal, steps 7 and Rehearsing 1, Restoring): stage 3's exit rule (MD12 (a)) turns a bare line printed earlier into a false PASS for a miscut root-made seat. Forced.
3. **The per-root `--root-letters` grammar** (parse on `create` and `lost-or-stolen`, union read, part 1b echo) **and the later-card line on every card, one value per root**: a two-root kit printing the bare union fails stage 3's own-root check (G21) as printed. Forced for two-root sets.
4. **`--grown none` in the later-card line** (accepted on `create`/`lost-or-stolen`, no other value in stage 1; G30 inactive until stage 5; G31's root clause prints): else stage 5's G30 refuses every earlier kit's addendum command as printed. Recommended; the alternative, G30 reading a missing `--grown` as `none`, weakens I3 (the owner's call).
5. **The horizon's sixth bit** (§6.4, §8.1): not forced (cards ≤ 31 are byte-identical either way), but it is the only wire change and stage 2's life dates want 32 … 63; `m4_hdr_vec_floor_flag_refused` becomes horizon 52.

**Cut (not built in any stage)** (RF L233 (2)-(4); final review Part 1 §4):

- **`<n>:none` roots**, a root that grows no seat on its card: every root grows at least
  one seat on its card, and a no-seat root stays refused, with its refusal text written in
  its stage's spec. Cut with it: `<n>:none` (and the bare `none` of a one-root set), the
  `none` warning, G21's two-`none` clause, the skipped T8 and rehearsal lines, the skip
  sentences, the "grown no letter yet" index line, MD38 item 3's accepted unchecked first
  growth. Note sites: §4.4 L1040-1044; §4.5 L1142, L1156-1158; §4.6 L1189-1191,
  L1220-1226; §4.8 L1474-1479, L1496-1506, L1526-1537, L1547-1550, L1563-1594,
  L1630-1636; §7.2 row 7 (L2351); §8.2 L2504-2506; §8.3 `create` (L2532); §8.6 L2632,
  L2644; §8.8 L2744; §8.11 L2795, L2803, L2817-2818, L2831; §0 MD35 (L207), MD38 (L211).
  Overrides RF L216 (MD35 (b)), L223 (MD38 items 2-3), L172 (C2's no-seat form).
- **`--pin-epoch`**, on `create` (`<k>:<e>`) and on `current`: `mr address --epoch <e>
  --accept-deadline` covers it. Note sites: §6.5 (L2143-2193); §6.6 L2202-2205; §5.4
  L1938; §5.6 L2000; §7.2 rows 4 and 7 (L2348, L2351); §8.3 `create` and `current` (L2532,
  L2535); §8.6 L2657, L2668; §8.8 L2744; §8.9 L2749-2752; §0 L79, L148, L197. Overrides RF
  L92 (D8), L207 (CHOSEN-1), I12.
- **`--refugium-of <N>` and the "one of N" kit line**: mechanism `mr` cannot check (the
  GUI's Refugium page, Q7's GUI part, stays). Note sites: §5.6 L1990-1996; §7.2 row 7
  (L2351); §8.2 L2484; §8.3 `create` (L2532); §8.9 L2750; §0 L102, L182. Overrides RF L139
  (Q7's mr part), L184 (MD14).

**Typed results** (`KitView`, `SeatView`, `FailureKind` and the API spec's §5.6 tables, RF
L229): specified in stage 2's spec step, built after stage 2's mr build and before stage
2's GUI plan (RF L233 (5); final review Part 1 §3).

**Stage 2's open points** (final review Part 1 §5: found in passing, ungraded, seeds of
stage 2's must-decide list):

- (a) **Stage 2's design decision** (RF L233 (5)): a card on which the creator holds no seat (a lone `gift-solo` card; `gift` with a third-party executor) is refused today, "no role is the creator: add `--role NAME=creator:LETTERS`", and a seatless creator letter by "role alice lists seed B, which no seat of this card uses and no bundle entry names"; the note decides nothing: require a creator seat on every card (Guided adds the creator's own refuge; CLI stays refused, said so) or allow a seatless creator when a `gift` role is present.
- (b) G12's exact text: "<the heir text's remedy>" names nothing; today's heir text ends with the rule ("the heir never holds a path that spends today"); fix "gift <name>'s kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch <e> (@<i>): a gift's spending paths open at its date".
- (c) G17's trigger (when an `owner-heir` shape is "the revocable gift"): define as the locked path's seat being a `gift` role's letter.
- (d) Trailing-colon texts for `gift:` and `executor:`: today's are role-specific (`creator:` "role alice=creator lists no seed: its letters are mandatory (`alice=creator:LETTERS`)"; `helper:` "a trailing `:` with no letters (a helper lists none: write `carol=helper`)"); give `gift:` the creator form and `executor:` the helper form with "write `carol=executor`".
- (e) `create --pin-epoch <k>:<e>` cells: k ≥ K, k twice, e past e_hi, deadline ≤ tip, and a pinned lead at or above the minimum (the line always reads "below the minimum lead <M>"); `current`'s passed-deadline line prints a band for a height ≤ tip against §6.8's "reached". (`--pin-epoch` is cut, RF L233 (3).)
- (f) `--heir-card <heir>=executor:<name>` with an executor who has letters: the kept text's list "(helper roles: <names>)" omits executors without letters.
- (g) `upgrade` is absent from §8.3 though it shares `--role`/`--heir-card`/the kit builder (create-advice M5): which stage-2 flags and lines it takes.
- (h) W7 (wire M): the `gift` presets' executor lag is 52,560 blocks, "one epoch" only at the default Δ.
- (i) "`creator` stays one person": whether that name may also hold `heir`/`gift`.
- (j) An executor with letters is "as a co-signer": whether its labels say "co-signer" or "executor".
