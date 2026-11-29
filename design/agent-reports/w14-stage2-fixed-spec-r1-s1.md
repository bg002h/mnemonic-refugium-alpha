r1: 1C/1I/1M/0N

Independent W14S2FIX specification review, round 1, Slice 1: policy, authority and holder/advice journeys. **Not accepted: C-1 and I-1 block this specification gate.**

Reviewed candidate `7d83143a3b418b47d3c903ee460dffeeb394362f`, branch `spec/w14-stage2-fixed-advice`, Git root `/scratch/code/shibboleth/mr-w14s2-fixed-advice`, against merged PR124 base `8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`. HEAD matched and the worktree was clean on entry. References below use candidate line numbers unless another revision is named. This report is the sole file written by this reviewer and is left uncommitted.

The brief was `/scratch/code/shibboleth/refugium-coordinator/coordinator/briefs/w14-stage2-fixed-spec-r1.md`. I read the ancestor/worktree guidance, coordinator RULES/standing architect brief, Refugium architecture guide/workflow/source routes and delivery receipt, complete focused specification, normative amendment and dependent rules, new TRACE block, named FOLLOWUPS, frozen design §6.6/stage map, original D1/D6/MD6, architect disposition `044904fa`, and supplied baseline evidence. I read the scripts/CI changes for their declared scope; I did not perform Slice 2's checker, build, compiled discovery, mutation or test-fixture feasibility review. No checker or test suite was rerun. The user’s later toolkit mapping was checked against the local Git object `a1813bfe` without changing that repository.

**C-1 [inherited]: the correction still leaves a second unconditional route for rolling FIXED funds forward.**

The new block is correct in isolation, but it does not reconcile the instructions a holder reaches through its §7a references and the same-epoch address operation:

- `design/SPEC_refugium_mr1.md:33288–33382`, “Migration, step by step,” still applies to **each funded relict member**, obtains E' from `current`, sends to E', and says never to reuse the relict receive address. There is no FIXED qualification at that entry point. Its prohibition on `--accept-deadline` also needs to remain explicitly confined to routine ETERNAL migration, rather than contradicting the new same-epoch FIXED consent route.
- `design/SPEC_refugium_mr1.md:33732–33753` still imposes a migration duty on **every funded member** of a relict epoch, says **any other spend** from a relict sends its change to the current epoch, and instructs migration before the earliest opening. The immediately following new block, `:33761–33771`, instead requires FIXED change to retain the source member’s epoch/policy. These are opposite instructions for the same ordinary spend. The amendment’s statement that it replaces the old migrate-on-spend instruction does not explicitly limit these separately retained duties.
- `crates/mr-codec/src/handout.rs:228–290`, `deadline_current_line`, still tells a holder refused a source-epoch address to “take its epoch from” a printed `mr current` command. `crates/mr-codec/src/app/address.rs:163–185` adds that advice on the actual refusal path. The focused spec §8.1 (`:191–194`) restricts the build to create, ordinary migration/destination text and the recipe choice-line site, leaving this advice unchanged. Its §2 says card-only rollover advice must be conditional on kit choice, but the refusal encountered while following that policy is not conditional.

The original architect explicitly rejected leaving the holder to resolve conflicting instructions as an adequate implementation of FIXED. These remaining conflicts reproduce that defect after the proposed five text replacements. They are not merely the expected absence of the later implementation.

**Reachable failure and independent check.** I verified the installed executable reports `mr 0.1.0-dev (8bd88d90)` and that `git diff 8bd88d90 7d83143a -- crates` is empty. Using only the published signet baseline card and test seeds from coordinator `evidence/w14-fixed-advice-baseline/`, I freshly ran the source-member and address journeys. At height 1,260,000, epoch 0’s receive address without deadline consent exits 1 and prints the unconditional current-epoch remedy. Following that printed command with its lead placeholder filled as `30d` exits 0 and answers epoch 1. Its existing output includes “funds at slot 0 migrate to slot 0 of epoch 1”. An epoch-1 address succeeds. Independent descriptor extraction gives `after(1260000)` on both epoch-0 chains and `after(1312560)` on both epoch-1 chains. The giver’s unlocked path remains present. Following the retained duty/remedy for an ordinary FIXED revocable-gift spend therefore postpones the recipient’s access by 52,560 blocks. This is a derivation/advice proof, not a signed spend or a claim that money moved.

The same-epoch route works: the same epoch-0 address request with intentional `--accept-deadline` exits 0, and its receive/change addresses are distinct addresses of the original policy. The correction should direct the holder consistently to that route, rather than retain a contradictory general instruction and rely on the holder remembering which paragraph wins.

**Exact fix text and scope.** Preserve `current`’s computation, output and identity/admission behavior, as D1/D6/MD6 and the focused spec require. Qualify its callers and the migration rules; do not infer a FIXED bit or silently change `current`.

1. Immediately after the `### 7a. Spending and migrating without the app` heading, add:

   > Routine migration in this section applies only to ETERNAL refuges whose choice has been confirmed from their kit notes. FIXED deposits and change kept in the refuge retain their intended/source epoch and spending policy as specified under FIXED and ETERNAL advice below. The routine migration duties, deadline schedule, destination-epoch selection, slot fallback and prohibition on reusing relict addresses do not apply to FIXED funds. An opening date remains a fact about when a path can spend; it is not an instruction to postpone a FIXED gift. Ordinary payments and the separate heir, retired-card and compromised-card recovery rules remain applicable.

2. Change the three affected bullet leads to “Migration, step by step, for each funded ETERNAL relict member …”, “ETERNAL migration duty is per funded member (e, s) …”, and “Migrate each ETERNAL member before its own earliest opening, not slot 0’s.” Change the internal sentence to “Any other spend from an ETERNAL relict sends its change explicitly to the current epoch …”. Qualify the “Migration inside the old set … may proceed” sentence at `:33408–33411` with “For ETERNAL refuges,”. This preserves the existing compromised-card prohibition.

3. Specify a replacement for `deadline_current_line`’s non-ended-arm advice, keeping its existing generated command and all existing admission/ended-slot logic:

   > FIXED or ETERNAL is not stored on this card: confirm the choice from the kit notes. For ETERNAL receiving or rollover, take the epoch for this slot from <the existing printed current command>. For FIXED funds, keep the intended epoch and policy; --accept-deadline, if intentionally chosen, retries that same member, and other guardrails still apply (§7a).

   Here `<the existing printed current command>` means the same concrete, backticked command currently produced by `current_command`, not a new literal placeholder in CLI output. Keep the override flag backticked in the emitted prose. This is an advice-only change to the existing helper, with no new public signature or card metadata. Cover both `address` and non-spending `member` consumers. Clarify that the card-only conditional-advice requirement governs these instructions; the explicitly preserved `current` query is not evidence of the holder’s policy.

4. Extend the focused spec, main normative deadline-handout rule, §8 ownership and FOLLOWUPS to include that helper. Extend `w14s2_fixed_address_refusal` and its TRACE obligation: assert the full conditional refusal advice, execute its retained current command for the ETERNAL option, and execute the intentional same-epoch address route for FIXED. Assert independently that epoch 0/1 retain the measured distinct lock heights and that removing the FIXED qualification fails the test. Do not make a helper’s automatic retry stand in for a holder’s explicit consent. No new test-row count is intrinsically needed; the existing row can own these cases.

This is one inherited Critical, the unresolved unconditional-rollover defect across dependent advice surfaces, rather than one finding per occurrence. The existing report’s Critical grade remains appropriate: successful destination derivation can give the wrong funds policy. The failure is not secret handling and is not made Minor by the initial address refusal, because the prescribed follow-on path succeeds with the wrong epoch.

**I-1 [draft]: replacing the ordinary DESTINATION text strands the retired-card procedure’s owner/co-signer branch and leaves its precedence unclear.**

Focused §5 (`design/SPEC_w14_stage2_fixed_advice.md:106–126`) and main spec `:33518–33567` replace the owner DESTINATION with “the address chosen for this spend …” and put the unknown-holder heir alternative first. However, main spec §5f, `:25047–25055`, still tells the reader to select the live-card route **when step (3) names only “the address `mr address` gave”**. The executable procedure contains the same selector at `crates/mr-codec/src/fold_j_pages.in:390–398`. The selector will no longer match either new ordinary destination clause. The page separately requires the live card, never the retired source, whereas the new general choice line says to keep the source epoch/slot/policy without naming this recovery exception.

**Reachable failure.** An heir-page reader who also signs an open owner/co-signer quorum on a retired card follows the page’s printed `member --for-spend` operation. That operation succeeds; it is not an heir-only run. The revised recipe now names neither the known-heir external route nor the owner text the page tells the reader to recognize. The holder must invent how to reconcile the new FIXED source instruction with the page’s live-card-only recovery instruction. A later-card create/upgrade metadata test alone does not traverse this journey. Replacing old expected substrings in `fj3_pages.rs`, as §8.3 currently requests, can preserve this gap.

**Independent check.** I freshly ran installed `mr procedure an-heir-finds-a-chain-in-the-kit`: exit 0, with the old owner selector and live-card prohibition still present. I compared that emitted page, the candidate normative text and the candidate’s two exact new destination strings. The selector is absent from the new strings. The source establishes the reachable holder classification: `crates/mr-cli/src/member.rs:679–706` selects the owner variant for `HeirShape::NotHeir`; `handout.rs:736–788` includes a co-signer in an open quorum. Existing `crates/mr-cli/tests/fj3_pages.rs:395–409` explicitly exercises the successful retired-card/open-quorum leg with one of two required signatures. I inspected that regression; I did not rerun its suite or claim fresh execution of that fixture.

Grade Important: this is a new break in a concrete recovery instruction caused by the draft’s wording replacement. I am not claiming the chain-aware address guards allow a retired deposit, or that the preserved heir route itself became unsafe. A successful recovery recipe with an unmatched instruction branch is nevertheless an unmet holder-journey obligation, and needs no pair of unusual conditions to reach beyond a supported retired-card recovery.

**Exact fix text and obligations.**

Replace the main spec §5f page’s segment beginning “when it names only the address …” through “does not apply” with:

> when it gives the ordinary owner/co-signer destination without the heir alternative (you sign on the owner's path, with the other keys), send it to an address `mr address` gives on the live card, never to the retired card that held it. This retired-card recovery rule takes precedence over the ordinary FIXED/ETERNAL return-funds and migrate-on-spend advice; those instructions do not authorize returning funds to the retired card.

Keep the preceding known-heir and “if you are an heir” alternatives intact. Add this exact sentence to the end of the new destination-choice line and both new ordinary DESTINATION clauses, in both specifications:

> For a retired source card, §5f's live-card recovery destination takes precedence; never return funds to that retired card.

Add `crates/mr-codec/src/fold_j_pages.in` to the build-impact ownership instead of limiting the implementation to the current three advice sites. Require the corresponding page/manual update, and extend the existing retired-card page journey with independent assertions for the ordinary, known-heir and unknown-holder alternatives. The ordinary branch must recognize the new clause and preserve the live-card destination; the two heir branches must still select an external wallet with no change. Include a FIXED source case and prove the concrete source-epoch line cannot override the retired-card recovery rule. Keep chain completeness, successor admission and kit-distribution guards; do not equate source/live shape numbers or assume a missing metadata flag survives on the successor. This requires reconciling the procedure, not merely changing old destination expectations.

**M-1 [draft]: the create grammar still says FIXED is printed only in kit notes.**

`design/SPEC_refugium_mr1.md:27835–27846` still says “nobody moves its funds” and “FIXED in the kit notes only.” The new normative checklist at `:33790–33815` expressly prints FIXED-specific items outside the kit-notes block. The focused correction also permits ordinary payments and recovery. The detailed new rule is sufficient to implement safely, so this is a non-gating consistency defect, not a second authority violation or Critical. It is more than a stylistic preference: “only” now misstates the output contract.

Defer under the standing Minor policy, with owning phase the correction’s dependent specification/manual wording upkeep. Suggested replacement: “the refuge does not undergo routine rollover; ordinary payments and recovery remain possible (§7a)” and “FIXED prints in the kit notes and the §7a checklist advice; neither it nor the name is stored on the card or hashed.” Preserve the unchanged parser, identity and `current` rules. The toolkit counterpart at `a1813bfe:docs/manual/src/40-cli-reference/45-mr.md:3729–3734` needs the matching qualification when its already-owed manual update is authored.

**Policy case table — creation and metadata.**

“Specified” below means coherent candidate policy on inspection; it does not claim that the not-yet-written W14S2FIX implementation/tests passed. Axis membership is each shape’s own evaluator axis, not an axis borrowed from another shape. F = current-run FIXED metadata; U = unmarked/unknown historical choice.

| Case | Required candidate behavior | Policy assessment / evidence |
| --- | --- | --- |
| One F axis-bearing shape | Its FIXED item; no ordinary rollover item | Specified in §4 and `w14s2_fixed_all_fixed`; C-1 remains in dependent directions. |
| Several F axis-bearing shapes | One item per shape, ascending | Specified; no merging of policy because seats are shared. |
| One U axis-bearing shape | One unprefixed ETERNAL-conditional ordinary item | Specified; U is not proof of an earlier ETERNAL choice. |
| Several U axis-bearing shapes | One such ordinary item | Specified; the kit-choice qualification survives. |
| F0 + U1, both with axes | FIXED-0 item, then ordinary item prefixed `refuge 1: ` | Specified, including shared-seat shapes. |
| F0 + U1 + U2 with axes | FIXED-0 item, then `refuges 1, 2: ` ordinary item | Specified; no inherited FIXED classification from shared identity. |
| Epoch-less F0 + axis-bearing U1 | Retained F0 kit note; no F0 advice item; U1 is explicitly numbered | Specified by §4 and mixed row. |
| Epoch-less U0 + axis-bearing F1 | Only the new F1 item | Specified; U0 receives no new migration item. |
| Epoch-less U0 + axis-bearing U1 | One ordinary item with its older-epoch/ETERNAL condition | No obligation to roll U0: an epoch-less member has no older epoch. No new choice line on U0. |
| Entirely epoch-less card, F/U combinations | Existing FIXED notes remain; no new advice-block items | Specified; ordinary receiving/spending remains possible. |
| Later card lacks old FIXED metadata | No inferred FIXED item; ordinary item remains conditional | Correct metadata boundary in §4 and later-metadata row; a retained kit’s explicit choice governs the holder. |
| Later card has explicit current metadata | Use that card’s actual shape metadata, independently of old names/IDs | Correct; source contains no serialized FIXED property to recover. |
| Upgrade lacks earlier metadata | Same conditional treatment, with existing identity/admission checks | Specified; no inferred FIXED based on the md1/card identity. |
| Same creation inputs with FIXED toggled | Different notes/checklist, byte-identical card/set ID/digest; identical current result | Correct authority and acceptance requirement. Product source has no changes in this candidate; runtime proof remains owed. |

**Policy case table — holders, destinations and refusals.**

| Reachable journey | Correct destination / condition | Assessment |
| --- | --- | --- |
| Revocable FIXED gift; giver holds always-open path; source e0 | Ordinary payment allowed; retained gift change stays at e0, same shape/slot/policy | Fresh source/address probes demonstrate the safe route and e1 postponement. New local wording is sound; C-1 prevents overall acceptance. |
| FIXED birthday series; intended/source e1 while e2 is current | Keep e1, not e0 and not e2 | Fresh descriptors/address probes establish all three distinct policies; §4’s birthday clarification is correct. |
| Recipient-only FIXED gift | Preserve its actual opening and inherited holder classification; known-heir recovery selects an external wallet | No forced routine “graduation” is introduced: the rule concerns a holder already asking to spend. Recipient-role metadata is not signer evidence. |
| Revocable gift, only recipient’s seed held | Known-heir branch retains the external, no-change route | Source `heir_shape` uses a future receivable member for classification, not merely “this old output has reached its date.” New §5 adds no ordinary choice line on a known-heir run. |
| Ordinary owner / open-path co-signer | FIXED source policy or kit-confirmed ETERNAL rollover; a payment may go to its intended payee | New choice line precedes step (1); no public signature/classification change is needed. C-1’s global duty must not override it. |
| Public plates only, no seeded holder identity | Unknown-holder clause: heir alternative first; ordinary option conditional on kit choice | Correct; a public plate does not establish the holder’s role or FIXED/ETERNAL choice. |
| Unknown because no epoch is receivable | Same unknown-holder branch, subject to actual address admission | Does not authorize choosing a different policy to force a successful address. No accepted address is promised. |
| Hot child set-aside ambiguity | Unknown-holder route plus existing conditional heir-sweep line | Preserved classification from `heir_shape_hot`; not silently treated as owner. |
| Compromised source, any holder | Existing safe external/new-card destination rule; no ordinary migration/choice item | Correct explicit exception. FIXED never requires leaving funds with an exposed key. No change to lock fields or commands is proposed. |
| Retired source, open owner/co-signer path | Procedure’s live-card destination, never the retired source | I-1: the page selects a removed phrase, and the new return-funds wording does not state this precedence. |
| Retired source, known heir / unknown heir-page reader | External own wallet with no change | Existing page alternatives still apply; preserve them in I-1’s repair. |
| Source address at/past fixed deadline | Refuse without consent; intentional consent can admit the same requested member | Fresh epoch-0 probe proves this. C-1: refusal still prints an unqualified current-epoch remedy. |
| Distinct open/lock-up/invalid-member refusal | Do not silently substitute epoch, shape or slot for FIXED | §2/§5 and row `w14s2_fixed_address_refusal` decide this correctly. Actual receive guards remain; §7a’s retained ETERNAL fallback needs explicit scope. |
| Absolute-lock receive versus change | Same source epoch/shape/slot keeps the script’s recipient lock on both chains | Fresh extraction verified e0/e1/e2 locks independently of the proposed advice helper. |
| Relative or mixed absolute/relative policy | Keep the script policy; a new output starts its own relative wait | Correct limitation in §2; preserving epoch does not preserve the age of an already-existing UTXO. |
| Old kit with explicit FIXED note | Use that choice, despite card-only or later-run metadata absence | Correct conditional-advice design. Removing/renaming a flag or changing a display ID cannot convert it to ETERNAL. |
| Lost/absent choice in old kit | Confirm choice before routine rollover; ordinary external payment/recovery remains available | Correct limited stop. It is not a new card-admission refusal or a ban on spending. |
| Card-only `current` explicitly requested | Preserve existing answer/output | Authority binds; do not “fix” this by reading nonexistent metadata. Qualify the advice that directs FIXED holders into this query. |

**Fresh execution receipt and limits.**

All commands used `/home/bcg/.cargo/bin/mr`, version `8bd88d90`, and the public signet card in coordinator `evidence/w14-fixed-advice-baseline/addresses-v2.json`. The complete baseline argv arrays are in that file and `members-v2.json`; no wallet inputs were discovered or read. Commands captured stdout/stderr in memory only. No create call wrote kits, no node was started/contacted, and no transaction or PSBT was made.

| Fresh operation | Changes to retained public command | Observed result |
| --- | --- | --- |
| Member e0 | Baseline `members-v2.json` e0 command | Exit 0; receive/change `after(1260000)`. |
| Member e1 | Set epoch 1 and height 1312560 | Exit 0; receive/change `after(1312560)`. |
| Member e2 | Set epoch 2 and height 1312560 | Exit 0; receive/change `after(1365120)`. |
| Address e0, no deadline consent | Remove `--accept-deadline` from baseline e0 address argv | Exit 1; no address; prints deadline refusal, override, and unconditional current remedy. |
| Address e0 receive/change | Baseline e0 argv; append `--change` for change | Both exit 0, preserving source policy. Receive `tb1qu6m7mz9rxfwxyhu9t72hj0ega4lv504y9cg9lp6ynp9f96p5wunqsjch8k`; change `tb1qflshleryduukc8dgr7p7ap4qzyzgj0cslquuqjkfs38e0ajar7ysfc6l6y`. |
| Address e1 receive/change | Set epoch 1, height 1312560; retain deadline consent; append `--change` for change | Both exit 0. Receive `tb1qvs48wvxqx7tyqryap59p3prfk2e0nvzkc6ua9epvlt7fjacwlwwquq4hcu`; change `tb1q9vews7e3s8f5p3zje40s5tda8ms8upr0e08cjnthardjtyj0jw6s5r4nqm`. |
| Address e2 | Set epoch 2, height 1312560; remove deadline consent | Exit 0; `tb1q2f44mmfc85f3upunrc9hlsmncatnv0rjenggexu46px8rek68pnqg3easq`. |
| Follow printed deadline current remedy | Same card/network/tip, `--lead 30d --slot 0 --accept-tip`; current takes no seeds | Exit 0; epoch 1, deadline 1312560, lead 328 days, existing migrate-to-e1 line. |
| Retired-card procedure page | `procedure an-heir-finds-a-chain-in-the-kit` | Exit 0; old owner selector and live-card-only rule present. |

Arithmetic is independently grounded in `crates/mr-codec/src/eval.rs:1334–1341`: a template height evaluates as its original height plus epoch times delta (with any encoded shift). Here that is `1260000 + e * 52560`, not a number obtained from the new advice helper. Member e1/e2 and address e1/e2 were intentionally queried at the later public test tip. As in the supplied baseline, `--accept-tip` permits its synthetic signet height/time pair; that is not a current-chain measurement.

I checked the relative-age claim against the primary [BIP 68 specification](https://github.com/bitcoin/bips/blob/master/bip-0068.mediawiki#specification). Its sequence-lock semantics depend on the spent output’s age. Thus a newly created change output can have a later relative opening even with the same epoch and script policy. The candidate explicitly avoids claiming otherwise. This review adds no external claim about a real payment’s finality.

**Authority, manual mapping and dependent obligations.**

D1 (`coordinator/status/design-q-cold-seat-derivation.md:81`) prohibits next-epoch encouragement for fixed-date refuges; D6 (`:89–90`) distinguishes routine ETERNAL rollover and leaves graduation out; MD6 (`:195`) chooses shapes/kit metadata and unchanged `current`. The stage cuts at `:232–233` remove pin-epoch and retain the same-epoch `address --accept-deadline` route. Frozen design §6.6 remains a historical decision record, not a file to fold. Architect `044904fa` permits correcting the unsafe advice without changing any owner product ruling, and requires this correction/manual integration before the stage-2 GUI specification. The candidate preserves that dependency and keeps the inherited Critical open. These are sound boundaries.

| Toolkit passage at `a1813bfe`, `45-mr.md` | Candidate normative counterpart | Required disposition |
| --- | --- | --- |
| L2265–2274, owner = current-epoch address and old unknown clause | §7a `:33518–33567` | The candidate supplies replacement destination wording; the already-owed manual must carry it and the I-1 retired exception. Current manual mismatch alone is not a new spec-before-build defect. |
| L2299, migration on every run | §7 member `:31321–31355`; new §7a `:33817–33823` | Manual must state non-compromised, axis-bearing member scope and conditional ETERNAL meaning; preserve separate known-heir guidance. Epoch-less and compromised exceptions already matter. |
| L3729/L3734, nobody moves / kit notes only | §7 create `:27835–27846` | M-1; explain no routine rollover and both metadata-aware output locations without adding a wire field. |
| L6678–6685, retired owner phrase / heir alternative / live card | §5f `:25047–25055`; `fold_j_pages.in:390–398` | I-1 needs a normative and executable-page correction now, with its manual mirror owned by this correction’s build. |
| General migration/deadline advice | §7a `:33288–33382`, `:33732–33753`; deadline helper | C-1’s ETERNAL scope must carry through the manual, including any changed emitted refusal advice. |

The toolkit-first merge and MR manual-pin order in focused §7/§8 and FOLLOWUPS is appropriate. Manual/static alignment is not policy acceptance. The later GUI must retain FIXED per refuge in saved kits and suppress routine reminders/actions; absence of FIXED in a consumed card remains unknown, not ETERNAL. No GUI consumer repin or public analysis API work was undertaken here.

**Deferred-item re-grading and scope notes.**

I checked the relevant open deferred entries in FOLLOWUPS against the touched advice and dependent recovery text. `mr-fold-j3-spec-r4-deferred-minors` M-2 (destroyed-seat/older-epoch generic advice versus heir destination) and M-4 (non-compromised carried shape versus compromised-card instructions) retain their narrower recorded recovery scope. C-1 covers the confirmed FIXED postponement route; I did not revive unrelated loss-workflow changes. The existing compromised destination header and safe-destination order are retained, so the old hot-loss-versus-seed-theft wording history is not newly re-graded by this draft. W14 whole-diff deferred M-1’s relative-time/join test gap remains a test-coverage item on unchanged refuge text, not evidence that this amendment promises unchanged relative opening dates. Gift G16/W-REGROW, root/gift stage-3 tokens, kit seating labels and unrelated printed-command debt are outside the changed dependent instructions and are not folded into this review. No deferred Minor is independently promoted beyond the inherited Critical already assigned to this correction.

The `create`/`upgrade` “earliest epoch” facts and `choose your receiving epoch with current` guidance at main spec `:26056–26060` are another integration-sensitive surface. The earliest-epoch fact may remain; it must not be interpreted by the later GUI/manual as choosing a birthday’s intended epoch. This is recorded as a scope note rather than a separate finding: this draft states the intended-epoch policy, and the confirmed current-epoch contradiction for an existing spend is C-1. Similarly, unchanged `NOT_FOR_RECEIVING` applies to descriptors produced through the spending bypass; deriving a separately guarded same-epoch address is not a violation of that warning.

The six new missing-test exceptions and five stranded legacy quote exceptions are explicitly spec-phase debt, not new failures merely because tests are absent. Their executable/test-checker sufficiency belongs to Slice 2. I make no checker/mutant/build PASS claim, and no claim that a text-equality test proves the destination policy. The required independent holder assertions must survive through the slim plan and build.

Finding provenance: C-1 is inherited and incompletely removed; I-1 is caused by the candidate’s new destination strings; M-1 is stale dependent text made inaccurate by the new checklist contract. This is round 1, so no prior review-response fold or fold-author attribution applies. Parent should persist this report verbatim before a separate response fold, then obtain re-review of the complete corrected artifact. No product files, commits, pushes or long-lived jobs were created by this reviewer.
