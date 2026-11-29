# REVIEW-mr1-r169 — fold of "Four build readings" and review r168

C / I / M / N = 0 / 3 / 7 / 3

Scope: `git diff origin/master -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` @ 0a7980860 (status entry L4162-4237; §2
L4735-4747; §5a L6794-6839, L6892-6935; §6 L11180-11187; §7 `--keys`
L11410-11420, L11460, L11485-11489; §7 `decode` L13727-13734; §7
`member` L14027-14037; §7 `address` L14092; §7 `export` L14557-14591).
Build claims were checked against `origin/claude/project-thread-o0042a`
@ faf495957, the remote tip by `git ls-remote`. The local tracking ref
was stale at 4b3ab6819.

External facts were checked against source text, not the draft:
- Bitcoin Core master: `src/script/descriptor.cpp`, `src/rpc/util.cpp`,
  `src/wallet/rpc/backup.cpp`.
- Bitcoin Core v28.0: `src/wallet/rpc/backup.cpp`.
- rust-miniscript 13.0.0 as the build vendors it (pin ff4732e):
  `miniscript/mod.rs`, `astelem.rs`, `context.rs`.
- md-codec as the build vendors it: `to_miniscript.rs`.

## Status of r168's findings

- **C-1: adopted, with gaps.** Members are kept out of the batch and
  scanned as `addr()`. That much is sound against Core. See I-1 to I-3
  and M-1 to M-5 below for the gaps.
- **I-1: fixed.** `member`, with or without `--for-spend`, and `address`
  refuse, as `member.rs` L142 and `address.rs` L127 do.
- **I-2: fixed.** One clash with "named only" remains (M-2).
- **I-3: fixed.**
- **M-1: fixed.**
- **M-2: fixed.** One residue remains (M-6).
- **M-3: fixed.**
- **M-4: fixed.** The marks over-generalise (N-2).
- **M-5: fixed for the items r168 named.** The new design adds more
  (M-7).
- **M-6: addressed** by the §6 sentence.
- **M-7: fixed.** The build prints "`{what}: key {position}: …`"
  (`keys.rs` L80, `plates.rs` L197), which is the spec's
  "<position>: key <k>:". r168's claim about the order was mistaken.
- **N-1: fixed.** Two new lines are over 74 characters (N-1 below).
- **N-2: fixed.**

## What the C-1 redesign gets right (verified)

- **One refused object fails the whole `scantxoutset` call.** Each
  scan object goes through `EvalDescriptorStringOrObject`, which throws
  `RPC_INVALID_ADDRESS_OR_KEY` on a parse failure (`rpc/util.cpp`
  L1356-1360). Keeping such members out of the main and probe calls is
  necessary.
- **Core refuses exactly these members.** `descriptor.cpp` L2745-2765
  refuses a miniscript that is not sane or not satisfiable, with the
  texts "is invalid", "is not sane: malleable witnesses exist", "…
  contains mixes of timelocks …" and "… needs witnesses that may exceed
  resource limits". This is the build's own test case
  (`m11_cli_rowcheck_fail_skip_named`, height `after()` beside time
  `after()`).
- **`addr()` takes no range, and the spec says so correctly.**
  - `scantxoutset` sets the range to 0..0 for an unranged descriptor,
    whatever range it is given (`rpc/util.cpp` L1361-1364).
  - `importdescriptors` refuses `"range"` on an unranged descriptor
    ("Range should not be specified for an un-ranged descriptor") and
    refuses `"active"` true on it ("Active descriptors must be ranged",
    v28 `backup.cpp` L1464, L1488).
  - Core's `Parse` does not require a checksum for scans, and the
    imports carry one.
- **The well-typed cases can be rendered as the build renders today.**
  md-codec builds through `Miniscript::from_ast`. That call
  type-checks and runs only `check_global_validity`, not the sanity
  checks, so a mixing, malleable or over-ops member still renders and
  its addresses can be computed (`render.rs` `render_member` →
  `address`).

## Important

**I-1. Funds found by the address calls cannot be spent from anything
`mr` prints, though the spec says they "need a hand-built spend".**
A hand-built spend needs three things for each found output:
- the member's witness script, or its tap leaf and control block;
- the keys' derivation at that chain and index;
- which member (e, s), chain and index the address is.

`mr` prints none of them for such a member:
- `export` prints only bare `addr(<address>)#<checksum>` objects, plus
  one generic line. Nothing labels an address with its member and
  index.
- Core's result `desc` for an `addr()` match is the address again.
  §7's claim that the result "names the member and the index" (key
  origins in `desc`) does not hold for these objects.
- `member` and `address` refuse the member (§5a, as built), so neither
  `member --for-spend --as descriptor` nor §7a's "Sweep on stock Core"
  can produce it.
- Under `--try-seatings`, each seating's label still prints the
  `member --for-spend … --epoch EPOCH --slot SLOT` stem. For this member
  that stem leads only to a refusal.

The heir therefore learns that funds exist but has no way to take
them. The spec should say what `export` prints for such a member:
- its script text, labelled as not for Core and not for a signer;
- each address object's (e, s), chain and index, on a note line beside
  the call;
- or a `member --for-spend` form that prints the script for a
  row-check-failing member, with no descriptor.

The status entry, the §5a and §7 texts, the warning ending ("their
funds need a hand-built spend") and Build impact (2) all need the same
change.

**I-2. Address calls break the heir file's window rule and the Core
rescan's completeness, and the spec gives the user no remedy or text.**
- **Heir file (§7 `--heir-file`).** The file "states the window rule in
  a form that needs no tool": "copy window 0's main and probe calls for
  the next window k: … replace every `[0, 999]` … the descriptors are
  ranged, so nothing else changes". An address call has no `[0, 999]`
  to replace. Its objects are window 0's addresses, and window k needs
  new addresses that only `mr` can derive. The rule as stated is false
  for these calls. An heir working from the file alone cannot scan such
  a member past index 999, and nothing tells them so.
- **Core rescan (`--history`).** The rescan is called "the complete
  `--history` path" and "needs no `--next`". The address imports are
  fixed at indexes 0 … 999 on both chains, and the spec itself says no
  pass extends them. So neither the rescan nor its `--next`, which
  emits the rescan only at k = 0, reaches index 1000 or above for these
  members.
- **No wording or remedy.** "`export` says so beside them" gives no
  text, unlike every other printed line in §7. No remedy is named
  either. The quick scan's `--next`, or the address-index output's gap
  rule, are the routes that do extend.

Fixes needed:
- give the heir file's rule an exception for address calls, or make
  the heir file carry more windows of addresses and say it is bounded;
- give the rescan note's wording, and name the extending route;
- correct "complete" for the case.

**I-3. Batching, count and cost of the address objects are left to
"batched as below", whose caps were set for ranged descriptors.** §7's
caps are:
- a main call holds "at most 1,000 descriptors";
- a Core import "at most 1,000 descriptors";
- each `importdescriptors` call is its own timestamp-0 rescan, which
  takes "hours without a block filter index".

A member's window is 2,000 `addr()` objects (1,000 indexes × 2 chains),
each one script. Read literally, the caps give:
- **The worked example (23 epochs).** One failing slot is about 46,000
  objects per window and seating. That is about 46 main calls of 1,000
  objects at ≥ 30 s a pass, for 46,000 scripts.
- **The Core rescan.** It needs about 46 imports, so about 46 genesis
  rescans (days), where one import of 46,000 unranged scripts would
  do.
- **`--exhaustive` (18,990 epochs).** The objects for one slot reach
  about 38 M per window, several GB of output. No count or time line
  covers this.

What the spec leaves unsaid:
- whether the script cap or the descriptor cap governs `addr()` objects;
- whether the run's printed "script count and time" includes them (the
  145 µs/script figure is key-derivation cost, which an `addr()` object
  does not have);
- what the address *probe* call holds. "In a main and a probe call of
  their own" does not say indexes k·1000 + 900 … + 999.

Ports will diverge, and the literal reading makes the heir's rescan
cost explode. The spec should give a cap per `addr()` object (by
scripts and bytes), the probe's contents, and the count/time rule.

## Minor

**M-1. "a `sortedmulti` or `sortedmulti_a` out of place, which no
miniscript library encodes" is false, and it contradicts §5a.**
- rust-miniscript 13 at the build's pin parses `sortedmulti` and
  `sortedmulti_a` as typed fragments anywhere (`miniscript/mod.rs`
  L1016-1027, `Terminal::SortedMulti` and `Terminal::SortedMultiA`).
  It encodes them with a BIP 67 sort per index (`astelem.rs`
  L155-178).
- §5a's own *Sorted multisig takes no added lock (D)* (L6726-6733) says
  rust-miniscript at ff4732e parses `and_n(sortedmulti(2,A,B,C),
  tv:older(144))` as sane, and that md-codec's `to_miniscript.rs`
  refuses it by choice (L852-857: "a place md-codec must NOT follow the
  implementation").
- The script is computable, so "named only" would hide findable funds
  if a recovery verb ever met such a row. It never does from row
  operations, because that D rule refuses the card at decode. The case
  is therefore a backstop.
- **Ill-typed members.** "Named only" is defensible, but not for the
  stated reason. BIP 379's fragment-to-script encoding does not depend
  on type, and rust-miniscript's `from_components_unchecked`
  (`mod.rs` L345) encodes an unchecked node. The real reason is that no
  release built on `from_ast` or Core can have issued an address for an
  ill-typed member.
- **Wording to fix.** Reword the parenthesis and the "`mr` cannot write
  this row's script" ending. Use "which the standards (BIP 379, 383,
  386, 388) do not define and md-codec refuses to write", and say that
  the misplaced case is unreachable past §4's D rule.

**M-2. The I-2 text still says an ill-typed member is derived.** §5a
L6817-6822 and the status entry say "the script derived is the
member's checked form, unlowered, when that form fails its type or
sanity checks". A few lines earlier, an ill-typed member "names the
slot only" and has no script. Say "fails its sanity checks (a
well-typed member)".

**M-3. A member over the script-size limit is not "well-typed" in the
build, and md-codec cannot compute its address.** The status entry
and §5a list "the script limits" among the cases `mr` can compute and
scan by address. For `wsh()`, rust-miniscript's `from_ast` runs
`Segwitv0::check_global_policy_validity`, which refuses a script over
`MAX_STANDARD_P2WSH_SCRIPT_SIZE`, 3,600 bytes (`context.rs` L535-540).
This has two effects:
- md-codec's `render_member` cannot produce the address.
- The build's `member_analysis` reports the failure from
  `Descriptor::from_str` as `type_error` ("not well-typed: …"), so the
  build would put this member in the ill-typed, named-only class.

The ops limit is checked only by `sanity_check` and does render. So
the spec should either:
- split "the script limits": the ops and stack limits are scanned, the
  script size is named only, or computed by an encoder that skips
  policy checks;
- or state that a port must compute the script without the size
  policy.

The well-typed versus ill-typed split also needs a Build impact line
(M-7).

**M-4. The `importdescriptors` half of the C-1 rationale is false.**
§5a says that one refused descriptor fails "its whole call", listing
"the `importdescriptors` calls" with the scans. Core handles
`importdescriptors` requests one by one:
- master `backup.cpp` L246-256 catches each parse failure and returns
  `"success": false` for that request ("Malformed inputs … are returned
  as per-item failures");
- v28 does the same (`ProcessDescriptorImport`, catch at L1570).

The other requests are imported. §7 already tells the user to read
"the entries' `success` fields". Keeping these members out of the
import batch is still right, because `addr()` is how they are found.
The stated reason should be limited to `scantxoutset`, or replaced
with "and an import Core refuses finds nothing".

**M-5. §7's parse-error text can be reached from an address call, and
"reaches no other member" overstates.**
- **The parse-error text can be reached.** Core parses `addr(X)` with
  `DecodeDestination` and fails with "Address is not valid" when the
  node is on another network (`descriptor.cpp` L2566-2570). That is the
  same `RPC_INVALID_ADDRESS_OR_KEY` parse failure, so "§7's
  parse-error text below is never reached by these members" is false.
  The text's diagnosis (another network) is then correct, so the fix is
  to drop the clause rather than change the text.
- **A fault does reach other members.** An address call batches many
  such members' addresses, so a fault in it reaches the others in it.
  Say "reaches no member of the main or probe calls".

**M-6. The (3) check order leaves out two refusals the build places
inside it.** Both make "as built" inexact for a port's tests:
- `address --compromised` refuses after the invalid-member check and
  before the row check (`address.rs` L101-127).
- `Evaluator::member` returns any slot refusal at the written-form
  position (`eval.rs` L738-751, `Err(e) => return Err(e.clone())`),
  including a removal that leaves no spending path.

Either list both, or call the order "of the member checks, other
refusals aside".

**M-7. Build impact (2) is incomplete for the new design.** It names
the main, probe and import exclusion, the address calls, the printed
line and no spend line. It omits:
- the address-index output's addresses;
- the rescan's `addr()` import requests and the "says so" note;
- the heir file;
- the batching, count and time rules (I-3);
- the per-address labels or script text that I-1 needs;
- the `--try-seatings` stem;
- the classification itself. `guard::recovery_finding` returns
  `Error::RowCheck { reason }` strings, and `member_analysis` lumps
  every rust-miniscript parse failure, size included, into
  `type_error`, so splitting well-typed from ill-typed is new code
  (M-3);
- the `--next <e>/<s>` case below.

**`--next <e>/<s>` on a named-only member.** A target naming only an
ill-typed member emits no descriptor. The run is then refused with
"nothing to export for card <c>: no member of it derives from the keys
and seeds given (each missing seat is named above)". That text is
false here: no seat is missing. Name this case in §7 and in Build
impact.

## Nit

**N-1. Two added status-entry lines are 75 characters, over the 74
that recent entries keep:**
- "> every member's funds behind §7's parse-error text: a well-typed
  member's"
- "> M-7); the missing-strings refusal's "; in `--keys-file`, …" clause
  only"

**N-2. The superseded marks over-generalise.** The M11 entry (L2333)
says "`export` derives a row-check-failing member and scans it by
address". The PR 41 entry (L3917) says "and `export` derives the
member". An ill-typed member is named only. Add "a well-typed".

**N-3. The no-hardened-step warning for a `--keys-file` line still
says "if a shell stripped its `'`s"**, with a `--keys "…"` quoting
example. r168 M-7 flagged that this is moot for a file line, which no
shell reads. The fold settles <flag> but not this. Give a file line
the h-form advice alone, or say why the example stays.

## Checked, no finding
- Quote, backtick and parenthesis balance in every added text.
- No gendered pronouns.
- Warning endings:
  - The well-typed ending is true wherever it is printed, as
    hedged ("may not accept").
  - The duplicate ending is true: the rows are sane, and Core accepts
    duplicates in a call.
  - The no-spending-path ending is true: a key-path-only NUMS member
    has nothing to spend.
  - The ill-typed ending is true only as a policy choice (M-1).
- §6's new sentence is consistent with §7 `member`. That verb's heir
  test runs at slot 0 only.
- The closing checklist and kit notes concern cards `create` issued,
  which pass the row check, so nothing there conflicts.
- The doc comments and tests named in Build impact (2) exist at
  faf495957. This covers `guard.rs` L636-640, `eval.rs` L458,
  `decode.rs` L19, `member.rs` L114, `m5_fold.rs` L49-50,
  `m11_cross.rs` L143-160 and `m9_guard.rs` L115-116. No other test
  pins the old suffix.
- (1) `decode` prints `written_form_notes` (`decode.rs` L26), as
  stated.
