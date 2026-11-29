# Fold J1 build, stop 6: recommendations (Q1-Q6)

Reviewer: independent, read-only on `build/fold-j1` at `1386670d`. I ran one
test by exact name (`fj1_add_at5_runs`) and read the code. I edited nothing
except this file.

| Q | Defect in | Option | FYI / ruling | If left unfixed |
|---|---|---|---|---|
| Q1 | code (mr-codec, dates from fold I; J1 makes it hit every addendum) | 3, extended | NEEDS RULING (one text case) | **Critical** |
| Q2 | spec too broad (the plan copies it) | 1 | NEEDS RULING (spec erratum) | Minor as a product issue; the red test blocks the gate |
| Q3 | test (a negative assertion that is too broad) | 1 | FYI | Minor; blocks the gate |
| Q4 | TRACE text and test | (a) stdout, (b) non-zero exit | FYI | Minor; blocks the gate |
| Q5 | test (asserts what TRACE does not claim) | 1 | FYI | Minor; blocks the gate |
| Q6 | test (Eve's @1 plate taken from the wrong fixture) | new option 4: `hne.plate(1)` | FYI | Minor; blocks the gate |

## Q1: the member policy prints shape-local seat numbers and seat checks

**Evidence.** I ran `fj1_add_at5_runs` and it prints `policy (for
registration on a signer holding one of seats @0, @1; your seed: @1):`. TRACE
and spec §3 *Shapes* ("A shape's template is typed in card seats … seats =
card seats") require `@0, @3; your seed: @3`. `Seating::bip388_policy_shape`
(seating.rs:1362) passes the shape-local seat list to
`render::bip388_policy_in`, which numbers everything locally (render.rs:808-930).

There is a second wrong value the stop file does not name: the seat check.
`check_of(i)` (render.rs ~869) runs `seat_check_over(set_id, i, all_keys)`
over the **shape's** keys at the **local** index. The spec defines a seat check
over every seat's key at the card seat number (render.rs:640-668
`seat_checks_used`; spec "a seat check covers every seat's key"). So on
addendum A, the note "seat @1: xpub text …; seat check sc:…" names the wrong
seat and prints a value that matches none of the holder's `KIT_SEAT_CHECKS`.

Every non-identity shape takes this path, including shape 0 of any K ≥ 2
card whose m > n₀. The same code is on the pre-J1 base (`4fc748a6~1`
member.rs:376-437), so it dates from fold I. J1 makes it reach every
addendum's AT5 run, because an addendum's shape never covers the parent's
unused seats.

**Can the current WIP print wrong seat numbers to a holder?** Yes. Dan
(seat @3) is told "your seed: @1", and seat @1 is a parent seat that no shape
of A uses. Each other print site does the same: the "seat @{}: xpub text"
note, "policy key @k = seat @c", `registration_note`, `NotRegistrable`'s
lists, and `seeds.contains(..)` compared against local numbers, which gives a
wrong "(your seed)" mark. This is a wrong seat binding in a kit-printed run
and it does not fail closed, so it is **Critical**.

**Options ruled out.**
- Option 4 contradicts the spec.
- Option 2 leaves the notes and the seat checks wrong.
- Option 1 cannot fix the seat check (mr-codec computes it), `registration_note`
  or the error lists.
- Option 3 as written also leaves the seat check wrong.

**Instruction (option 3, extended).**
1. `crates/mr-codec/src/render.rs`, inside `impl Bip388Policy`, add:
   ```rust
   /// A shape's policy renumbered to card seats (spec §3 *Shapes*: the
   /// shape's `@j` sits at card seat `seats[j]`), with the card's seat
   /// checks (`checks`, indexed by card seat; none, or an empty entry,
   /// leaves a seat's check empty) and the card's seat map.
   pub fn into_card_seats(mut self, seats: &[u8], checks: Option<&[String]>, letters: &[u8]) -> Self {
       let to = |j: u8| seats.get(usize::from(j)).copied().unwrap_or(j);
       for k in &mut self.map {
           if let PolicyKey::Card(j) = k { *k = PolicyKey::Card(to(*j)); }
       }
       for s in &mut self.seats {
           s.card = to(s.card);
           s.seat_check = checks.and_then(|c| c.get(usize::from(s.card))).cloned().unwrap_or_default();
       }
       self.seats.sort_by_key(|s| s.card);
       for v in [&mut self.card_only, &mut self.disputed] {
           for c in v.iter_mut() { *c = to(*c); }
           v.sort_unstable();
       }
       self.letters = letters.to_vec();
       self
   }
   ```
2. `seating.rs` `bip388_policy_shape`, in the non-identity branch: delete the
   local `letters` vector and end with
   `.map(|p| p.into_card_seats(seats, self.seat_checks().as_deref(), &self.letters))`.
   Leave the identity branch unchanged.
3. `member.rs` needs no number mapping, since every site now receives card
   seats. **The one ruling**: when `p.seat_check.is_empty()` (this run lacks
   a used seat's key), print `seat @{c}: xpub text {xpub}` with no seat-check
   clause. For a card-only seat in that case, print `seat @{c}'s xpub text is
   the card's master form: it will not match seat @{c}'s mk1 plate or another
   participant's policy, by design`, which drops "; compare its seat check
   …". Removing the clause adds no new claim. The alternative is plates.rs's
   "needs every seat's key" wording.
4. Gate: `fj1_add_at5_runs` and `fj1_add_at5_passphrase_route` pass. If any
   existing test pinned a policy seat check or seat number on a K ≥ 2 card
   and now fails, STOP: that test pinned the old wrong value.
5. Left as is (Minor): the `SeatedXpubMismatch { key }` in
   `CardKey::check(i, …)` stays local. The seating has already checked these
   keys, so it is unreachable in practice.

## Q2: `export` of two unrelated cards

**Evidence.**
- Plan V7.1: "export refuses nothing on the chain; not-linked groups are read
  as they are".
- Plan V1 doc and X6 pass `&all`.
- Spec §5d L21148: "any card given". Spec L20348: a chain run is any run
  given `--card`.

The spec text assumed linked cards. Since `verify`, `member` and `address`
refuse unlinked cards, `export` is the only verb where the difference shows.

**Does X1.4 regress `export` of two unrelated cards?** Yes.
`jf6_s50_1_export_two_cards_values_by_set_id` exits 0 on the base and exits 1
at the WIP with "plate 1 and plate 4 carry the same key". It fails closed,
and following "drop one" (drop plate 4) works, because plate 1 then passes
B's check across cards.

To reach it you need two unrelated cards that put one key at one path (with
`--sibling`, `create`'s `collision_check` refuses this), and both cards'
plates given to one export. No kit command is known to do that. It is still
a regression of shipped behaviour, which rules out options 2 and 3.

`chain_seating_card`'s unused-seat fingerprint lookup can also borrow an
unrelated card's fingerprint (common.rs:736-746). Option 1 closes that too.

**Instruction (option 1).** In `crates/mr-cli/src/common.rs`
`chain_seating_card`, first:
```rust
let group: Vec<usize> = mr_codec::chain::Chain::read_all(cards)
    .groups().into_iter().find(|g| g.contains(&i)).unwrap_or_default();
let linked = |j: usize| j != i && group.contains(&j);
```
Then make three replacements:
- `.filter(|(j, _)| *j != i)` becomes `.filter(|(j, _)| linked(*j))`.
- In `parent_missing`, `j != i &&` becomes `linked(j) &&`.
- In the fingerprint lookup, `if j == i ||` becomes `if !linked(j) ||`.

In the doc comment, replace "every other card `c` given" and "the first card
`c` given" with "… given in card `i`'s linked group
(`Chain::read_all(cards).groups()`)".

Effects:
- A one-card run, or an unlinked card, gets an empty `other_stubs`, which is
  exactly the pre-J1 behaviour.
- A duplicate card shares its first copy's group.
- `verify`, `member` and `address` see no change, because they already
  refuse unlinked cards.

Spec erratum for Brian: §5d "any shape of any card given" should read "any
shape of any card given that is linked with it".

## Q3: `m11_verify_vec_swapped_map`

AT11 is printed on every `verify --seeds` run (spec, plan X5.3), and its
lines name each letter correctly. The test's `lacks(&o, "letter")` means
"no letter complaint", so the assertion is too broad. Option 1 follows P.6's
rule ("the J1 lines and nothing else").

**Instruction.** At m11_verify.rs:366, replace `lacks(&o, "letter");` with:
```rust
let rest: Vec<&str> = all(&o).lines().filter(|l| !l.contains("): sits in ")).collect();
assert!(!rest.join("\n").contains("letter"), "unexpected \"letter\" in:\n{}", rest.join("\n"));
```
(`all` comes from `m11_common::*`; both AT11 forms, `sits in shape…` and
`sits in no shape…`, contain `"): sits in "`.) Log it in
`target/gate/repins.txt`.

## Q4: `fj1_kit_sheet_new_kit_keyed`

- **(a)** `verify` prints `confirmation_report()` through `r.lines` (stdout;
  verify.rs:847, common.rs:844). TRACE's "stderr holds" is the error.
  Instruction: at fj1_kits.rs:681 use
  `holds(&out(&o), "seat @0: confirmed by the Pubkeys TLV");`.
- **(b)** The exit code depends on the mk version:
  - mnemonic-key `crates/mk-cli/src/error.rs` (0.14.0-dev, commit `2e31e9d`
    "invalid artifact 2 -> 1") maps a codec error to 1.
  - The installed `/scratch/cache/ci-tools/bin/mk` is 0.13.0 and exits 2.
  - CI installs no mk, so this leg runs only on 13764k.

  Instruction: at fj1_kits.rs:751, replace `assert_eq!(rc, 1);` with
  `assert_ne!(rc, 0, "{e}");`, and keep the stderr prefix assertion.
- **TRACE L6379, same PR:**
  - "stderr holds \"seat @0: confirmed…\"" becomes "stdout holds …".
  - "exit 1, stderr begins" becomes "exits non-zero (mk 0.13.0: 2; mk 0.14:
    1), stderr begins".

  These are not quote-column edits, so `trace-quote-check` is unaffected.

## Q5: `fj1_add_kit_sheet_new_kit_part`

TRACE L6313 claims byte equality only for seats @1 and @2. Seat @0's printed
command adds `--policy-id-stub <A0>`, so `p0 == n.plate(0)` can never hold.
The leg further down already uses p0 (Dan's AT5 and `verify --card N`, each
exit 0), so p0 is tested. **Instruction:** delete fj1_add.rs:1459
`assert_eq!(p0, n.plate(0));` and add nothing.

## Q6: `fj1_add_at4_runs`, Eve's leg

Eve exists only in the HNE and HN1E roles (`HNE_ROLES`, fj1_common:617).
HN's roles (alice B,D; bob D) give no kit a seat @1 plate, so HN prints only
the "extra mk1 plate for seat @1" line. Eve's kit is an HNE kit, and HNE
prints "kit mk1 plate for seat @1:" for her. The HNE leg of this same row
already seats with `hne.plate(1)` (fj1_add.rs:~739). HNE's strings equal
HN's, so the plate carries HN's stubs, which pass HN1E's run because HN is
given with `--card` (Erin's leg proves this for `hn.plate(0)` and
`hn.plate(2)`). This matches TRACE ("Eve's kit … the @0, @1 and HN's @2
plates").

The implementer's options do not fit:
- Option 1 is a detour that yields the same plate.
- Option 2 uses a successor's plates, which TRACE does not name.
- Option 3 drops a TRACE leg.

**Instruction:**
1. Move `let hne = hne(&hn);` from just before the "One-card guard: at HNE"
   comment to just before `let eve_checks = …`, and delete the original line.
2. In Eve's `kit_fills`, replace `hn.plate(1)` with `hne.plate(1)` and leave
   `hn.plate(0)` and `hn.plate(2)` as they are.
3. Run the row by exact name. If Eve's run does not exit 0, STOP.

## Applied without asking: verdicts

- X1-X6 as written: mechanical.
- `for_chain(cards, leave_out, r)`: mechanical. The plan's own "passes
  `leave_out = true`" requires the parameter.
- `seat::other_cards_checks` shared, with `verify`'s thin wrapper: mechanical.
- `no_seat_check_line` skips unused seats, and `verify`'s no-keys arm warns
  `seat_check_unused_seat`: mechanical. Spec §5d (the paragraph at L9870)
  says such a value "is ignored with" that warning on every run. The plan
  named only `apply_seat_checks`.
- `position`-based key lookup in `seat.rs`: mechanical (X5.1 text).
- `jf7_r72.rs` `positional = false`: mechanical (signature only).
- `fj1_common` `Cmd::seeds(&[])` and the `mk_cmd_of` needle: mechanical
  (test-helper bugs).
- `create.rs` successor AT4 `hot_path`: mechanical. Plan S-6 (L4442) states
  it, and step S's `None` was the defect.
- P.6 re-pins (`verify_oh_seeds.snap` AT11 +2, the `fi4_shapes` inline +2
  logged): mechanical and P.6-compliant.

1 / 0 / 5 / 0
