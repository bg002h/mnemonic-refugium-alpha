# Fold J §7.2: the owner's five approval-page text changes (author report)

Author: Opus subagent, 2026-10-12. Worktree `/scratch/code/shibboleth/mr-fold-j`,
branch `spec/fold-j`, base head 3c924e60. File `design/DESIGN_fold_J.md`.
Not committed. Line count: 1573 before, 1573 after (`wc -l`). `git diff --stat`:
5 insertions, 5 deletions, all in §7.2 rows AT1, AT2, AT3, AT4 and AT19.
`grep -c 'owner 2026-10-12 (approval page)'` = 5. Every changed row still splits
into 4 cells on " | ", like the rows around it.

Body text that quotes these rows verbatim: none found. Searched for
"slots of room", "names set <", "no address is printed", "take addresses with",
"register this card on a signer", "Keep the default", "unless you have a reason"
and "slots kept for later". Lines 226, 239-240, 264, 574, 627-631 and 1129 name
the rows by id only, so they are unchanged.

## AT1

Old: "this set may have addenda: <r> slots of room are free; an addendum card
names set <set id>; keep every card of this set together in every kit and give
each to `mr` with `--card`"

New: "this set may have addenda: <r> slots of room are free; an addendum card,
if one exists, names set <set id>; keep every card of this set together in every
kit and give each to `mr` with `--card`"

Source: `O12 (§2.2); owner 2026-10-12 (approval page)`.

## AT2

Old: "this set may have more addenda: <r> slots of room are free; an addendum
card names set <parent set id>; keep every card …"

New: "this set may have more addenda: <r> slots of room are free; an additional
addendum card, if one exists, names set <parent set id>; keep every card …"
(the rest is unchanged). This uses the owner's wording: "an additional addendum
card, if one exists".

Source: `O12 (§2.2); owner 2026-10-12 (approval page)`.

## AT3

Old (kept verbatim; it ends): "… To register this card on a signer to sign, run
`mr member` with `--for-spend --as policy` instead: it needs no
`--kits-updated`"

Appended: ". To watch this card's funds, import into a watch-only wallet the
descriptors that `mr export` prints, given every card of this set with `--card`:
that needs no `--kits-updated` either, but take no address from that wallet
until every holder has told you their check passed"

Evidence:
- Watch-only route. `sed -n 25753,25770p` of the SPEC gives the `mr export`
  synopsis with `--card <mr1> …` for the other cards. `sed -n 26250,26295p` says
  `export` prints the prerequisites for "a **watch-only descriptor wallet**"
  (`createwallet … disable_private_keys=true blank=true descriptors=true`) and
  the import calls. Design note §2.4 (line 451) says the same: "`export` …
  prints watch-only descriptors". The phrase "given every card of this set with
  `--card`" follows the approved AT56 ("given every card in this kit with
  `--card`") and AT1's "keep every card of this set together".
- Does watching need `--kits-updated`? **No.** The gate covers only `member`
  and `address` in their hand-out forms (design §2.2, lines 228-231: "`member`
  and `address`, in every hand-out form (everything but `--for-spend`), refuse
  …"). `export` is not gated anywhere in the note: every `kits-updated` hit in
  `grep -n` names `member`, `address` or `create`.
- **The brief's premise is half wrong, so the clause adds a caution.** The
  brief says watching hands out no address. But SPEC, `sed -n 21134,21137p`,
  reads: "`export` (whose descriptors a watch-only wallet imports and hands out
  from; *default*, build review M-4 …, Q47)". A watch-only wallet built from
  `export`'s descriptors can therefore hand out receive addresses with no
  `--kits-updated`, which is the same funds-loss the gate exists to prevent
  (AT3's own first sentence). An unqualified "watching needs no
  `--kits-updated`" hint would point users around the gate. That is why the
  clause ends "but take no address from that wallet until every holder has told
  you their check passed". This matches the cost already accepted in §2.2 for
  `--for-spend --as policy` ("a signer so registered can show the card's
  receive addresses"). **For the coordinator:** the gate does not stop this
  route. Whether `export` on an addendum or successor should warn when no
  `--kits-updated` is given is a design question this fold did not ask, and is
  not decided here.

Source: `O12 (§2.2); walk J-B5; owner, walk J-C5; owner 2026-10-12 (approval page)`.

## AT4

Old: "no address is printed for this card yet. Once every holder has told you
that `mr verify --digest <d>` passed at their kit (mailing the card is not
enough), take addresses with `mr address <card strings> --network <net> --shape
<k> --kits-updated <d> --height H --time T`"

New: the same text, followed by ", where H and T are the tip's block height and
median time past when you run it (`blocks` and `mediantime` in your node's
`bitcoin-cli getblockchaininfo`)"

Notes cell (appended to the source cell, not printed): "Filled example
(illustrative values; the spec author keeps it out of the printed text):
`mr address mr1… --network main --shape 1 --kits-updated 4c1e9b07d2a85f36
--height 972000 --time 1791760000`, where `mr1…` is the card's strings,
`--shape 1` appears only on a card with two or more shapes, and the user
replaced H and T"

Evidence:
- Wording. `crates/mr-cli/src/create.rs:98` says "The tip's block height
  (`blocks` in your node's `bitcoin-cli getblockchaininfo`)", and :101 says
  "The tip's median time past, unix seconds (any u32) (`mediantime` in your
  node's `bitcoin-cli getblockchaininfo`)". `address` itself uses the same help
  (`crates/mr-cli/src/handout.rs:16,19`, `TipArgs`). The combined form follows
  `mr`'s existing refusals: `create.rs:1901` "(…; they are `blocks` and
  `mediantime` in your node's `bitcoin-cli getblockchaininfo`)" and
  `export.rs:816` "(--height H --time T: `blocks` and `mediantime` in your
  node's `bitcoin-cli getblockchaininfo`)".
- "When you run it" was added because AT4 prints at `create` time but is run
  later, after the confirmations. The tip must be the current tip at the
  `address` run (handout.rs:39-40: "this must be the current tip"), so a user
  who copies `create`'s own H and T gives a stale tip.
- Conventions (§7.2 header, line 1233): `<x>` is filled by `mr`, and CAPITALS
  are filled by the user. So `<net>`, `<k>`, `<d>` and `<card strings>` reach
  the user as real values, and H and T are typed by the user.
- Example values. The digest is 16 hex digits, the width `card digest: …`
  prints (`create.rs:3662`, `to_hex()`; snapshots such as
  `cli_tests__m11_golden__address_oh.snap:9` "card digest: 96421ad0eb85870f").
  The value 4c1e9b07d2a85f36 is made up. 1791763200 is 2026-10-12 00:00 UTC
  (`date -u -d 2026-10-12 +%s`), and 1791760000 is a plausible MTP just before
  it. Height 972000 is an estimate for mainnet in October 2026, so the spec
  author should treat it as illustrative only.

Source: `§2.2 (O8); walk J-B5; owner 2026-10-12 (approval page)` plus the
example above.

## AT19

Old: "… At 0 no addendum can be made: any later shape or seat needs a full move
(a room successor). Keep the default unless you have a reason"

New: "… At 0 no addendum can be made: any later shape or seat needs a full move
(a room successor). Keep the default unless you have a reason to change it,
such as: on `create`, 0 when no later shape or person will ever be added to this
set (no \"may have addenda\" line, no later cards to keep); more than 16 when you
expect later shapes to need more (a shape takes up to 32 slots, a card at most
256 in all, its own shapes' slots included, and a chain at most 8 shapes); on
`upgrade`, more than 0 when you may add a shape or person later (refused unless
the md1 card uses the Refugium path convention)"

Evidence for each reason. Nothing beyond these sources was added.
- 0 means "never addenda", and the room > 0 signal is what prints "may have
  addenda" and asks kits to keep later cards: design §2.2 lines 220-227 (R-Q4:
  "`--room 0` means \"never addenda\"") and AT19's own second sentence. A new
  person always needs room. An addendum's new seats must sit in a shape
  (canonical rule 5 on new seats, design line 355-356), and a new shape takes
  slots.
- Larger room and its ceiling. SPEC `sed -n 10236,10244p`: "S_k ≤ 32,
  S_total ≤ 256 …; Slots in [Σ S_k, S_total) are **room** … (`create` reserves
  16 by default …; `upgrade` 0; `--room n`)". The same appears at SPEC
  12470-12474. The writer enforces it: `crates/mr-codec/src/header.rs:511`
  ("the writer refuses S_total > 256"). The room ceiling is therefore 256 minus
  the card's own slots. The shape cap is O5, design line 357: "the live chain
  is capped at 8 shapes, 32 card seats and 16 letters".
- `upgrade`'s 0 default and its condition. SPEC `sed -n 10372,10377p`:
  "`upgrade` reserves no room unless given `--room <n>` …; `--room` on an md1
  card without the path convention is refused". The code refuses it at
  `crates/mr-cli/src/create.rs:1746-1748`, and the help is at
  `crates/mr-cli/src/upgrade.rs:36` ("default 0").
- Not added: a larger S_total shortens the epoch range (last epoch ⌊2²⁸/S_total⌋
  − 1, SPEC 12473-12474). At the ceiling that is still 1,048,575 epochs, so it
  is not a practical reason and was left out.

Source: `walk J-D4, J-D3; owner 2026-10-12 (approval page)`.

## Observation (not changed)

§3.2 lines 625-629 say the J-D3 warning ("never make a new first card from
these seeds at round 0") is also said by "the `--room` help (AT19)". AT19's text,
before and after this change, does not say it. Its nearest content is "any later
shape or seat needs a full move (a room successor)". This edit leaves both
unchanged. The coordinator may want the body line or AT19 to agree.
