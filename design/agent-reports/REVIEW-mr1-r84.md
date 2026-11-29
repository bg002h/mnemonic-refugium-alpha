# REVIEW-mr1-r84: journeys round 3 spec fold (uncommitted diff)

**Counts: 0 Critical / 3 Important / 5 Minor / 5 Nit**

Scope: `git diff` of `design/SPEC_refugium_mr1.md` (5 items from
`/mnt/project-files/journeys/FIXLIST-r3.md` "Spec items", R3-6, M-r;
reports-r3 J1, J4, J5, J6). Reviewer: independent adversarial, 2026-10-04.

## Verified, no finding

- **Template id ignores keys.** `descriptor-mnemonic/crates/md-codec/src/identity.rs`
  `compute_wallet_descriptor_template_id` hashes only use-site-path-decl,
  tree bits (`write_node` with `key_index_width()` and `wire_version()`,
  both functions of n and the tree only) and the `UseSitePathOverrides`
  entry. Header, origin paths, Fingerprints TLV and Pubkeys TLV are not
  hashed. So a keyed md1 and the keyless md1 of the same wallet share it.
  The spec claim holds.
- **mk's `--from-md1` stub** (`mnemonic-key/crates/mk-cli/src/cmd/mod.rs`
  `decode_md1_card`): `is_wallet_policy()` (a non-empty Pubkeys TLV) gives the
  `WalletPolicyId` stub, otherwise the template id. This matches §2's first
  sentence. Accepting both forms on a keyed card therefore admits every
  plate a holder could have minted.
- **BIP-85 path.** BIP-85 gives `m/83696968'/39'/{language}'/{words}'/{index}'`,
  with English = 0 (fetched from bitcoin/bips master). The new text,
  `m/83696968'/39'/0'/<len>'/<i>'`, matches it and matches L3684 and L9598.
  The parent's passphrase enters the derivation, as the text says.
- **Coldcard line** (d). The line is quoted in `create`'s checklist
  (L9614-9620). `member` prints it on stderr, so stdout output forms are
  unaffected. This is consistent with §9 Q4.
- **`current` signature** (e). `--height`, `--time` and `--lead` are its
  required flags, and `--slot S` is optional. The printed command has all of
  them. (`--network` is the exception: see I-3.)
- **(c) on funds.** At epoch 0 of an upgrade, the open, reorder, far-lock and
  lock-up tests compare a row with slot 0 of the same epoch. Slot 0's
  deadline has often already passed there. J5's `keep shift:-1` row has a
  past deadline, so no coin can be handed out at it. Dropping these tests
  for slot >= 1 at epoch 0 protects nothing that `create` protects. Migration
  moves (0, 0) funds to slot 0 of a new epoch (§7a), and the (0, 0) sweep,
  the heir-test warning and the hot rerun all stay on slot 0. The change is
  sound. The text has problems (I-1, M-1, M-2).

## Important

**I-1. §6 still runs `upgrade`'s epoch-0 checks on every row, against the new §5 text.**
New §5: "Rows of slot 1 and up hold no funds at epoch 0, so their checks run
at the first receivable epoch only". §6 still says the opposite in five
places, none of them touched:
- L7886-7887 (marked-row open test): "E_s (and, for `upgrade`, at epoch 0 as
  well, r11 N3)";
- L7967-7971: "`create` and `upgrade` run the open test **for every row**,
  at the first receivable epoch (and, for `upgrade`, epoch 0) … which for
  `upgrade` includes epoch 0 too (above, r10 M4, r11 N3)";
- L8006-8007 (reorder): "the row's last valid epoch E_s (§5) (and, for
  `upgrade`, epoch 0)";
- L8018: "(`upgrade`'s epoch 0, or a hand-out under `--accept-deadline`)";
- L8110-8111 (far lock): "measured at the first receivable epoch (and, for
  `upgrade`, at epoch 0)".

Every one of these tests compares a row with slot 0, so at slot 0 it is
vacuous. The old "for `upgrade`, epoch 0" clause only ever had force on rows
s >= 1, and those are exactly what §5 now drops. A build reading §6 keeps
J5's spurious `--open-slot`/`--accept-deadline` demand. The status entry
cites only "(§5)" for (c).

*Fix:* delete each "(and, for `upgrade`, epoch 0)" clause in §6, or change it
to "(§5: `upgrade`'s epoch 0 is tested on slot 0 only)". Note that r10 M4 and
r11 N3 are superseded for rows s >= 1. Add §6 to the status entry's (c)
citation.

**I-2. (b) is called a *default* that "contradicts no owner ruling", but Q19 covered keyless cards only, and an operator ruling names the keyed stub.**
- The original Q19 (git `719dbc9e`, §9 item 19) read: "Landed as planned, mk
  would mint xpub-sensitive stubs **for keyless cards** … keep template-id
  stubs for Refugium plates, or have mk mint both stubs". The owner's
  2026-09-28 close answered that question. It did not decide what a keyed
  card's plates carry. "as Q19 pins it" (status entry, and "Stub form is
  pinned" now saying "a keyed card's included") stretches the ruling's scope.
- The keyed-card form has been attributed to the operator since the first
  commit (`88593072`, L522: "its (0, 0) stub is the `WalletPolicyId`
  (operator, 2026-09-27)"), and L9755 keeps that attribution. §2 meanwhile
  says "*(default for the id's form; the binding to (0, 0) is the
  operator's.)*". The two attributions already conflict. The diff resolves
  the conflict in favour of "default" without saying so.

In substance, the fold does not overturn the 09-27 sentence: a keyed card's
`WalletPolicyId` still matches. But the stub mr prints for minting on a
keyed card changes from the ruled `WalletPolicyId` to the template id. That
changes what newly engraved plates carry and weakens their binding (N-5). The
owner should confirm this; it should not ship as a silent default.

*Fix:* either get an owner ruling (accept both; print the template id), or
reword. Status: "(b) extends Q19's template-id pin, which addressed keyless
cards, to the printed stub of a keyed card; the operator's 2026-09-27
`WalletPolicyId` still matches (§7 `upgrade`); pending owner confirmation".
In "Stub form is pinned", replace "a keyed card's included" with "and, by
extension (*default*, R2-X4), a keyed card's". Settle the §2 and L9755
attributions one way.

**I-3. (e) The printed `mr current` command omits `--network`, and fills nothing `address` already knows.**
`current` runs the tip-anchor checks (L8659-8667: it refuses "a tip whose
height is below the anchor's", and the anchor is per network, L8629). On a
signet or testnet card, the command as printed refuses the user's real tip.
Signet is where §7a's mandatory rehearsal runs. FIXLIST M-r named this
explicitly ("no card/network/tip"). The spec's own precedent, `upgrade`'s
sweep print (L8218-8221), names "the minted card's strings, `--network` off
mainnet, and the `--height` and `--time` given", leaving only the unknowns as
placeholders. `address` has the card, `--height`, `--time` and `--network`,
and it computes the qualifying rows it lists. Only the lead is unknown,
since `address` takes `--min-lead`, not `--lead`.

*Fix:* "take that row's epoch from `mr current <the card's strings>
[--network N off mainnet] --height <given> --time <given> --lead L --slot
<row>`, printed once per qualifying row with every value filled in but L
(and `--min-lead` when one was given)". Keep the capital-placeholder rule
for L alone.

## Minor

**M-1. The new §5 sentence can be read as dropping §5a's epoch-0 validity refusal for rows s >= 1.**
"their checks run at the first receivable epoch only" does not say which
checks. §5a's "Every row must leave epoch 0 valid" (L4868) and "build every
row at epoch 0, at the first receivable epoch and at E_s" (L5133) are
per-row epoch-0 checks for `create` and `upgrade` alike. A decoder refuses a
card with an invalid epoch-0 member (L4873), so dropping them would issue an
undecodable card. *Fix:* "…so the checks this sentence extends to epoch 0
(the open, reorder, far-lock, lock-up, deadline and heir tests) run on them
at the first receivable epoch only; §5a's validity checks at epoch 0 and E_s
still run on every row."

**M-2. The rationale "Rows of slot 1 and up hold no funds at epoch 0" is too broad.**
A row whose locks are later than slot 0's, or that has no absolute lock (a
`shift:+j` row, or an own-wallet row that switches the heir branch `off`),
can pass the hand-out deadline guardrail at epoch 0 while slot 0 cannot. For
a `shift:+1` row, `current --slot s` can answer epoch 0. So funds can sit at
(0, s). `create` cards have the same gap below slot 0's first receivable
epoch, and the hand-out re-tests apply, so the change is still sound. The
stated reason is false, though. *Fix:* "Rows of slot 1 and up hold none of
the upgraded wallet's funds, and are tested over the receivable range
`create` uses (§6)".

**M-3. (a) The child-entry restore text hard-codes the hot wallet, purpose 86 and account 0.**
"(the hot wallet, `A/24/i:86:0`, on a BIP-85 child; <p> is 86, or the
purpose whose descriptors found funds)". A child entry need not be the hot
wallet. §3 allows one child entry per card, e.g. its own refusal vector's
`A/12/0:84:0`, and "it names the hot seat: when the card has one". Its
written purpose may be 44, 49 or 84, and its account is a varint. The printed
text names no account, so a phone wallet restores account 0. *Fix:* "for a
child entry (such as the hot wallet's `A/24/i:86:0`; <p> is the entry's
written purpose, or the purpose whose descriptors found funds), 'restore
this wallet in any BIP <p> wallet, account <a>, from …'", with ", account
<a>" omitted when a = 0. Apply the same to the seed-entry text.

**M-4. The stub texts are now inconsistent with one another.**
(i) §2's opening sentence still defines the plates' stub as "its
`WalletPolicyId` for a keyed one", while the same paragraph now prints the
template id. Say "carry either form on a keyed card". (ii) Which verbs print
the minting stub: §2 says "`create` and `decode`", "Stub form is pinned"
says "`create` and `upgrade`", and the status entry says "`create`,
`upgrade` and `decode`". Use one list in all three places. (`create` never
issues a keyed card; only `upgrade` does.) (iii) `verify` (L9970, L9978:
"differs from the (0, 0) stub") and the surplus set-aside (L3456-3458, L9981:
"carries the card's stub") still use the singular. Add "(either form on a
keyed card, §2)" so a port does not set aside or fail a template-form plate
that has a policy-form neighbour, or the reverse.

**M-5. The rotation draft still relies on a keyed card's stub being the `WalletPolicyId`.**
`design/DRAFT_refugium_rotation.md` L114-118: "On a **keyed** card the stub
is its `WalletPolicyId` … every key rotation change its own stub and take
§5d's choose rule (r13 M2)". L496-531 follow the same rule. Plates minted
from the template id on a keyed card would now outlive a key rotation
without an accepted stub. The spec says (L3469-3470) that the draft "relies
on the template-id form", which is now true only for keyless cards. *Fix:*
add a `[split note]` to the draft. It should record that R2-X4 makes a keyed
card accept, and print, the template id, so the keyed-card rows of §5d's
stub rule must be re-derived when rotation is revived.

## Nit

**N-1. Status entry.** "reviewed at r84 and on" and "review reports
`…REVIEW-mr1-r84.md` on" are placeholders. Fill in the counts in the "Device
finding" entry's form ("`REVIEW-mr1-r84.md`: 0 Critical / 3 Important / 5
Minor / 5 Nit, …"). The rest of the entry follows the neighbouring style.

**N-2.** §2's normative paragraph cites a transient tool-version skew ("mk-codec
0.12.1 reads no keyed chunked md1 of md-codec 0.48, 'wire-format version
mismatch'"). It belongs in the status entry, or in a parenthetical marked as
of 2026-10, because it will go stale.

**N-3.** "so upgrading never invalidates a plate" (§2, pre-existing, in the
edited paragraph) is false for a keyed md1 to which `upgrade` adds a
Fingerprints TLV. Its `WalletPolicyId` changes (L9698-9699), so policy-form
plates match neither form. The re-mint print covers this in practice. Qualify
the sentence: "(except where `upgrade` adds fingerprints, §7 `upgrade`)".

**N-4.** "never `<…>`, which a shell reads as a redirection" sits next to
`<keys>` inside the same quoted message. Say that the rule applies to the
printed command, not to the message's own fill-ins.

**N-5.** Accepting the template id on a keyed card lowers the binding for
unkeyed seats to the keyless level. A plate of another wallet with the same
template at the same origin path now passes the stub check, which is r18 I1's
case. Keyed seats still come from the Pubkeys TLV. One clause in §2 would
make this explicit ("on an unkeyed seat the check is then the keyless
card's").
