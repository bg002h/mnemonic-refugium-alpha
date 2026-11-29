**⚠ r1: 0C/3I/4M/4N**

# Review r1: spec PR 138 "excise gift" (origin/master fb3fbfcc..d7dc2286)

Reviewer: independent adversarial review, round 1. Whole artifact diff (28 files).
Fold under review: the PR's 13 commits (author: the spec author agent; its model and
effort are not stated in the author report). Round 1, so every finding is [fold] unless tagged [pre-existing].

## Machine checks run by this reviewer
- Coverage of §14 Build impact cites against `git grep -n -i -E 'gift|birthday' -- crates
  ':!crates/*/tests/*'` (165 lines): a scratch script maps each hit line into a cited
  `FILE@fb3fbfcc:Lx[-y]` / `:Lx` range of §14. 0 uncovered (plant check: a planted
  kits.rs:99999 and an unknown file were both reported). So every literal gift line in
  the sources is cited.
- Paraphrase grep (`giver|recipient|revocab|take it back|1312560`), 16 hits; all are cited source lines or test files §14 names, except
  M-3's TRACE wording.

## Findings

### I-1 [fold] TRACE fixture RG2 is refused by T6: four rows cannot go GREEN as written
- Where: `design/TRACE_mr_v0_1.md:7703-7706` (W14S2 Fixtures, **RG2**: "the roles
  `alice=creator:B,C,E`, `bob=heir:D`, `carol=heir:G`, `dana=heir:F` and
  `erin=cosigner:H`: j3b's card"); rows that need RG2 to exit 0: L7744
  `w14s2_wregrow_two_roots` ("RG2: exit 0; …"), L7745 (its run-what-you-print row),
  L7766 `w14s2_alone_spend_needs_line`, L7796 `w14s2_typed_creator_verdict`, L7799
  (the typed-parity row lists RG2). §14 *Tests that change* lists the helper `rg2`
  as "moved to an heir, co-signer or executor role … keeping the behaviour it asserts".
- Failure: H is a root-1 child in j3b (mask B,C,D,G,H). T6 refuses a root letter in a
  co-signer's role. Run (probe test in a scratch worktree of d7dc2286, j3b with RG2's
  new roles): exit 1, "mr: seat @5 (letter H) is co-signer erin's, and root 1's mask
  lists H: a root makes no co-signer's seed. nothing is minted: …". The spec's own T6
  text (SPEC L15228-15230, "must be in the creator's or an heir's role") decides this, so
  the TRACE fixture contradicts the spec. A builder following TRACE gets a red row with
  no decided replacement.
- Fix: TRACE L7706, replace "`erin=cosigner:H`: j3b's card" with "`erin=heir:H`: j3b's
  card (a root letter must be in the creator's or an heir's role, T6)". Measured on the
  same probe: `erin=heir:H` exits 0, and stderr's refuge-2 W-REGROW line and refuge 0's
  "yet alice alone can spend it: alice holds root 1's plate, which regrows seed C; alice
  holds root 2's plate, which regrows seed E" line are byte-identical to the
  `erin=gift:H` run at fb3fbfcc, so L7744/L7745/L7766/L7796 hold unchanged.

### I-2 [fold] §14 leaves the gift-only "kit that holds no mk1 plate" machinery undecided: keep dead code or delete it
- Where: SPEC `design/SPEC_refugium_mr1.md` §14 *Build impact* item 6 (L36606-36625 region)
  cites `kits.rs@fb3fbfcc:L1618` and `:L4260` only as "gift arm[s] … goes". The PR deletes
  the spec paragraph that governed them (§5c *A kit that holds no mk1 plate*, old
  L16664-16686: "W-14 stage 2: a gift kit that holds every seat of its card").
- Failure: every reader of that state is heir-kind only, and after the excision no heir
  kit can hold every seat (the heir every-seat refusal, kits.rs L2814-2817, has no
  override). So these become unreachable, uncited code whose comments cite a spec section
  that no longer exists: `Kit::every_seat` (kits.rs L1616-1619, set L2233); `bag_label`'s
  `no_plate` argument and branch (L2219, L4252-4271); the open mode's no-`--keys` export
  (L3288-3296); `error::heir_plate_check_chain`'s `bag_plates` parameter and its false branch
  (error.rs L751-777) with its callers' computation (app/create/chainrun.rs L2430-2437,
  app/create/rootrun.rs L943-949). An implementer must choose between deleting the doc
  line alone, leaving behind a field described as gift-only, and deleting the field and
  branches. The brief's bar ("no gift … field") and the mutation gate decide against
  keeping them: the 18 deleted gift tests were the only ones to drive these branches, so
  every mutant in them survives.
- Fix (§14 Build impact item 6, append): "`Kit::every_seat`
  (`crates/mr-codec/src/kits.rs@fb3fbfcc:L1616-1619`, set at `:L2233`) is deleted, with every
  branch that served an heir-kind kit holding every seat, which the every-seat refusal (D2)
  makes unreachable: `bag_label`'s `no_plate` parameter and branch (`:L2219`,
  `:L4252-4271`), the open mode's no-`--keys` form (`:L3288-3296`), and
  `heir_plate_check_chain`'s `bag_plates` parameter and false branch
  (`crates/mr-codec/src/error.rs@fb3fbfcc:L751-777`) with its callers
  (`crates/mr-codec/src/app/create/chainrun.rs@fb3fbfcc:L2430-2437`,
  `crates/mr-codec/src/app/create/rootrun.rs@fb3fbfcc:L943-949`). The co-signer form of §6's
  closing line (`closing_keys_may_be_empty`) stays." Name the same in the matching FOLLOWUPS
  `gift-excision-build-impact` (6) line.

### I-3 [fold] §14 Build impact item 3 gives the wrong unknown-role text for a `create` run
- Where: SPEC L36590-36593 (§14 *Build impact* 3): "`mr create … --role bob=gift:B` exits 1
  with "unknown role `gift` (creator, heir, cosigner, executor or helper)"".
- Failure: §5c *Role grammar and refusal order* (L16891-16896) says `create` and `upgrade` print
  the positional form, "`--role` value <n>: unknown role (creator, heir, cosigner, executor or
  helper); write `--role NAME=ROLE[:LETTERS]`". That form never names the token. TRACE
  `w14s2_role_unknown_text` pins it, and so does today's binary: `mr create --template-preset
  owner-heir` (Q, K0 K1, seeds A,H) with `--role alice=creator:A --role bob=boss:H` exits 1 with
  "mr: `--role` value 2: unknown role (creator, heir, cosigner, executor, gift or helper); write
  `--role NAME=ROLE[:LETTERS]`" (run on mr d7dc2286). The build list says its texts are "the
  spec's, copied from the section the item names", so it contradicts §5c. A GREEN check
  written from item 3 (stderr holds "unknown role `gift` (") fails. A builder who "fixes" the
  code to match it prints a text the spec forbids.
- Fix: replace the parenthesis with "(`mr create … --role alice=creator:A --role bob=gift:B`
  exits 1, stderr's last line "mr: `--role` value 2: unknown role (creator, heir, cosigner,
  executor or helper); write `--role NAME=ROLE[:LETTERS]`", §5c's positional form; the codec's
  `parse_role` text, "unknown role `gift` (creator, heir, cosigner, executor or helper)", is
  `w14s2_role_parse_codec`'s)".

## Minors
- M-1 [fold] §14 "Rewritten to the new texts, 29" omits tests whose TRACE rows the PR changed and whose bodies must change: `w14s2_wregrow_one_root` (asserts G16_DANA), `w14s2_bare_creator_kit` (RG1 now gives mk1 @0 and @1), `w14s2_delta_default` (PRIVACY plus QGF; TRACE now uses QOH `--delta-blocks 26280`); TRACE decides their outputs, so a builder can recover. Fix: add these three to the "Rewritten" list (29 becomes 32).
- M-2 [fold] §14 says renamed/kept fixtures keep "the behaviour it asserts", but `w14s2_plan_root_hot` (w14s2_plan.rs L1725-1750, Gift holding HotChild -> InvalidHot) and `w14s2_plan_invalid` (L1014-1019, Gift in the nonempty-holdings loop) hold gift-only sub-cases that cannot survive. Fix: add "their gift-only sub-cases are deleted" to the item naming them.
- M-3 [fold] TRACE L7847 (`w14s2_plan_regrow`, changed by this PR) still reads "creator Alone and recipient holds B"; the holder is an heir (`PlanRoleKind::Heir`). Fix: "heir holds B".
- M-4 [fold] Row `w14s2_fixed_seatless_creator_runs` names no shapes block (the test uses `template wsh(and_v(v:pk(@0),after(1260000)))`), and "co-signer/heir classification" misleads: `mr member` classifies by path (DESTINATION is HEIR). Fix: name the template and say "path classification".

## Nits
- N-1 [fold] §14 cites create.rs L114-132 for the four gift tuples; they run to L134 (L133 is "the recipient alone after the date").
- N-2 [fold] The `--heir-card` help keeps "one per name" while §7's text dropped it.
- N-3 [fold] WORDING_REVIEW retirement marks are appended onto existing entries, against V6's "do not edit earlier entries".
- N-4 [fold] Toolkit manual heading "Roles, refuges and gifts (W-14 stage 2)" (45-mr.md L3598) has no decided new title in §14 item 11.

## Design concern (ungraded)
With `bob=heir:H` and `bob=cosigner:I` on a 2-of-3, bob alone holds a quorum and his co-signer kit holds his card openly, so his sealed heir bag protects nothing; the removed "mode per name" rationale applied to gift only (pre-existing MD45 behaviour).

## Fold accounting
Round 1: all 3 I, 4 M and 4 N are from this PR's commits (author model and effort not stated in the author report); none from an earlier fix commit.

C / I / M / N: 0 / 3 / 4 / 4
