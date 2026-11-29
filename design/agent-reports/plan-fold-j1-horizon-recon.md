# J1 horizon recon (fact-finding, no recommendations)

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, branch `plan/fold-j1`, HEAD bdffa48a. Spec line numbers are `design/SPEC_refugium_mr1.md` (lines starting `>` in 5xxx-9xxx are history blockquotes; 11xxx onward is normative text). `mr --version` of the built binary: `mr 0.1.0-dev (e66ab6f1)`.

## 1. Where the horizon is stored; which card kinds carry it

- Field: card header, 5 bits, whole years 11 … 31, present iff card-flag bit 0 ("horizon") is set, followed by a 1-bit reserved floor flag (must be 0). Spec L11040-11042 (grammar): `card flags 8 bits: horizon(0), successor(1), addendum(2), ...` and `horizon 5 bits + floor flag(0)        iff horizon flag`. L11238-11239: "when flagged, the **horizon** (5 bits, whole years, 11 … 31, below), then the reserved floor flag (1 bit, 0, below)".
- It sits before the link fields: L11057-11059 "the successor and addendum flags are defined, with the link fields above, read straight after the horizon field".
- Card kinds (spec makes the header grammar identical for every kind; the horizon is a card-wide header field, not per shape):
  - Main (first) card: `create --horizon <11..31>`; L27366-27372.
  - Addendum: carries the parent's horizon or none. L20395-20396 "A horizon on the addendum equals the parent's, and is absent when the parent's is." L20520-20524 "`create --addendum-to` writes the parent's horizon (none when the parent has none) and the parent's S_total; `--horizon` and `--room` are argument parser conflicts with `--addendum-to`".
  - Room successor: takes the predecessor's horizon; `--horizon` replaces it. L20562-20567 "A room successor takes the predecessor's bundle list ... and horizon; `--horizon` given to it replaces the horizon".
  - Carry-over successor: horizon is the predecessor's, unchangeable. L20556-20558 "changes no other field (its horizon, purpose number, bundle list and every shape's own-wallet field are the predecessor's".
  - Sibling: SILENT as a kind with a horizon. "sibling" in the spec is only the `--sibling CARD` / same-origin-paths question (L109, L572 etc.), not a card kind with header fields.
- Not in the set id: L12192-12194 and L12409-12413 ("Why the horizon and the own-wallet field are outside the set id"). It is in the card digest (L12417-12418 "`verify --digest` does").
- Code: field `Header.horizon: Option<u8>`; `header::HORIZON_BITS`, `header::HORIZON_MIN` (11); corpus `crates/mr-codec/src/corpus_m4.rs:124,269-277`.

## 2. The decode rule refusing a horizon with no epoch axis

- Spec L11319-11326 (§3 "Horizon (optional)"): "Decode rules (D): a value of 0 … 10 is refused (absent means 10, so a present value must raise it), and the flag is refused on a card with no epoch axis, where there is no e_hi to move."
- Also listed in the decode order, L12462-12465: "then the presence rules the header alone decides (a horizon with no epoch axis, an anchor without its delta)".
- Code: `crates/mr-codec/src/card.rs:1266-1272` `check_header_flags`: builds `axes` from shape 0 plus `h.more_shapes` of THAT CARD ONLY, then `if h.horizon.is_some() && !axes.iter().any(|a| a.has_axis()) { return Err(Error::HorizonNoEpochAxis); }`. Called at decode: `card.rs:1319` (`decode_card_bits`, step 1, right after header decode). Error text `error.rs:3593`: "the horizon field is refused on a card with no epoch axis: there is no e_hi to move".
- It is BOTH a decode refusal and a create refusal:
  - Create: `crates/mr-cli/src/create.rs:2262-2265`: `Some(_) if !any_axis => Failure::fail("`--horizon`: this card has no epoch axis, so no e_hi to move (§3)")` (any_axis = shape 0 or any later shape has an axis, L2248). Spec L27366-27372 states the create range 11 … 31 but does not itself quote the no-axis create text (SILENT on that exact create message; the text is the build's).
  - Create self-decode: `create.rs:3173` `card::check_header_flags(&h)?` on the card about to be made.
- Applies to addenda: yes by construction. An addendum is an ordinary card for decode (the rule reads only its own shapes); the spec has no addendum exception. Whether the rule applies to an addendum that repeats the parent's horizon: spec SILENT on any exemption, and SILENT on a case "parent has a horizon, addendum's shapes have no axis". Spec L20395-20396 requires the addendum's horizon to equal the parent's (so present when the parent's is), and L11324 refuses it on an addendum whose shapes have no axis. The two rules together make that addendum impossible; no spec text names or resolves this.

## 3. Can a horizon be added or changed after the main card exists?

- Addendum: no. L20395-20396 equal to the parent's, absent when the parent's is; chain check 7 L21085-21096: "every value an addendum repeats equal to the card that set it (... the purpose number, S_total and the horizon as the live base card has them): "card <d> repeats <what> differently: ... <what> ... "the horizon" (... an absent horizon as "none")". `create --addendum-to` refuses `--horizon` (L20522-20524).
- Carry-over successor: no (L20556-20558).
- Room successor: yes, the only route. L20551-20556 "A room successor may change anything an addendum or a first card may: shapes ..., seats ..., the horizon and the room; every seat it keeps gets a new round"; L20564-20567 "`--horizon` given to it replaces the horizon". It can raise, change or (by carrying the predecessor's when `--horizon` absent) keep it; absent-to-present is therefore possible on a room successor. Spec text for removing a horizon on a room successor: SILENT (it says "replaces", `--horizon` only takes 11 … 31).
- Re-mint / new seed set: L12421-12425 "In this version a change of either field on a live set's keys needs a new card on new origin paths (§4): a room successor (§5d) or a new seed set."
- Anything else (e.g. `upgrade`): `upgrade` takes `--horizon` (`crates/mr-cli/src/upgrade.rs:180-183,299`) when it re-issues an md1 card as an mr1 card; that makes a new first card, not a change to a live set. Spec on `upgrade` changing an existing mr1 card's horizon: SILENT.

## 4. Horizon/epoch consistency between a main card and its addenda

- Must match, inherit by writing the parent's value, conflict refused:
  - Writing: addendum horizon "equals the parent's, and is absent when the parent's is" (L20395-20396); `create --addendum-to` writes it itself (L20520-20522).
  - Chain check 7 (L21085-21096) refuses a differing value with "card <d> repeats the horizon differently: <its value> where card <d'> has <value>" (absent shown as "none"). Chain checks run in `create --addendum-to` and `--supersedes` over the chain with the new card in it (L21097-21100).
  - No override and no "addendum overrides" rule: SILENT beyond the above; the spec has no text letting an addendum differ.
- Epoch axes between main and addendum: each card's shapes carry their own epoch axis (epochs/delta/anchor per shape, §3). Spec text relating the main card's epoch axes to the addendum's axes: SILENT (chain checks listed L21040-21096 contain only the horizon equality for horizon/epoch consistency; nothing compares deltas or anchors across cards in the text I read at these lines).
- Which shapes the horizon applies to: it is card-wide, not per shape. `e_hi` (§7) takes each kind k whose delta the header carries, e_k is the first epoch beyond tip + horizon + 180 days, "e_hi is the largest e_k, capped at the set's last valid epoch" (L31580-31592; "The horizon is the card's horizon field when present (§3), and 10 years otherwise", L31584-31585). Shapes with no epoch axis contribute epoch 0 only (create output "the heir's default scan: epoch 0 only (this card has no epoch axis)", `create/policy.rs:370`). `create` prints "horizon: N years: the heir's default scan covers epochs 0 … X" for shape 0 and for each later shape that has an epoch axis (`create.rs:3606,3652`; spec L9469 "the horizon line in each later shape's block that has an epoch axis"). How a chain-wide e_hi is computed across a main card and its addenda (whether an addendum's own axes or only the live base card's are used): SILENT in the text I read; not traced in code (`--addendum-to` is not built).

## 5. What `mr` does today when given `--horizon` on a card with no epoch axis

- `--addendum-to` is NOT built at this head: `mr create --addendum-to x` -> "error: unexpected argument", and `grep -n "addendum" crates/mr-cli/src/*.rs` finds nothing. (The addendum flag/fields exist in mr-codec `header.rs`/`corpus_m4.rs` only.)
- Measured (a temporary `#[test]` in `crates/mr-cli/tests/m13a_create_core.rs` using `Cr::new("wsh(multi(2,@0,@1))").with(&["--horizon","20"])`, run with nextest, then the file restored; `git status` clean afterwards):
  - exit status 1
  - stdout: `template, in the stored numbering: wsh(multi(2,@0,@1))` and `tip = 1,000,000, ≈ 2030-03-17; this must be the current tip`
  - stderr: ``mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)``
  - Nothing is minted; it is a create-time refusal at `create.rs:2262-2265`, before encoding.
- Decode of a card that carries the field with no axis: `Error::HorizonNoEpochAxis` ("the horizon field is refused on a card with no epoch axis: there is no e_hi to move"); pinned by `crates/mr-codec/tests/m6_payload.rs:1968,2154,2389,2561` and `m9_guard.rs:5449`.
