J3-PLAN-OPEN fable: Q1 A (premise unreachable, one spec sentence), Q7 C (`--sibling` on the verb, measured), Q9 B

# J3-PLAN-OPEN questions, Fable architect (Q1, Q7, Q9)

Plan worktree head `4434d924`; replay build `/scratch/code/shibboleth/mr-j3-replay`
(`b97cf64d`). Every command below ran on a scratch worktree of `b97cf64d`
(`mr-j3-arch-fable`, toolchain 1.85.0, `MR_REQUIRE_TOOLS=1`, removed after);
probes were test functions calling the fixtures, their output pasted.

## Q1 — an addendum given with `--card`: which hot seat and entry it takes

**Options.** A every addendum given takes its live base card's (built); B only
the positional addendum does; C the card it links to. **Pick: A, no code
change**, and the question's premise is recorded as unreachable: **no shape of
any addendum can use the hot seat**, so a `--card` addendum's hot seat and
entry change nothing the verb prints.

**Why (measured).** The only route to an addendum shape on the hot seat is
refused by `create`:

```
create --addendum-to <HN> --no-other-addenda --shapes wsh(multi(2,@2,@3)) --word1 @3=<G1> --keys @2=<X0's record at m/270028'/1'/2'> @3=G3r0 --role alice=creator:B,D --role bob=heir:D --role dan=cosigner:G
exit 1
mr: seat @2, the hot seat, is in shape 1 of card 8c0ee14407a62551 and in shape 0 of card 22c4c362fc3da982: the hot seat is in one shape of a chain
```

and a base card whose shapes leave the hot seat free cannot exist either
(HN's arguments with `--shapes` J1's template alone):

```
exit 1
mr: `--hot @2`: the template has no placeholder `@2`
```

Spec: §3 *Shapes* "The hot seat is in exactly one shape"; §5d *An addendum's
bundle list and hot flags* "the chain's hot seat already sits in one shape of
the base card (chain-wide rule 8)"; §5d chain-wide check 4. In `lost.rs` a
card's hot seat reaches output only through its shapes (`T_c`, the runner's
seats, the gone seats: AT41/AT43 take the union over the live chain, and the
base card holds `@<h>` in every case the addendum would), so A, B and C print
the same lines on every reachable input. B would still be the wrong rule to
write down (it reads as "never compromised"), and C differs from A only on a
retired addendum, equally unobservable. No row can pin the choice (nothing
observable); the premise's refusal is already J1's
`fj1_add_chain_checks_on_new_card`.

**Exact change.** Spec, plan-owned erratum, §5f *Seats and seeds of an ITEM*,
L23096, after "J3-OPEN Q6)." and before "A seat is **named**": insert

> An addendum given with `--card` takes them the same way (plan-owned
> erratum, J3-PLAN-OPEN Q1, option A); no shape of an addendum uses the hot
> seat (§3 *Shapes*, rule 8; §5d *An addendum's bundle list and hot flags*),
> so nothing the verb prints depends on it.

Plan: §3.2 row Q1's consequence column reads "unobservable: no shape of an
addendum uses the hot seat (measured, Fable architect); no row"; L-Q1's block
gets "J3-PLAN-OPEN Q1 ANSWERED: A" and the two refusals above. TRACE: no row,
no quote change (the inserted sentence follows the quoted text). Built option
matches: **no plan change** to code.

## Q7 — AT47's letter can be one a `--sibling` set uses (re-graded Important)

**Options.** A as written (built); B one warning sentence after line 5; C the
verb takes `--sibling`. **Pick: C**, with one hint line (line 11) for a run
given no `--sibling`. A and B both leave a printed command that fails as
printed; the brief rules that out however rare. C makes the command run as
printed whenever the user gives the verb the cards `create`'s sibling answer
will take, and line 11 tells a user who did not.

**Why (measured, built A).** SB = a first card of another set on N's paths,
letters A and K, made with `--sibling N` (fixture below). N, `ms1@2 --held
@0`: "seat @2: fresh letter A: …". Its command with KEY = A2r1, WORD1 = A1
and "…" = `--keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C
--role carol=cosigner:A --hot-cold-seed --sibling "<SB's strings>" --height H
--time T`:

```
exit 1
mr: seed letter A at seat @2 is already used by card 4c6b69ea1e8a375e given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. free letters: D = words copy … divide; E = …
```

With option C applied (diff below), N, `ms1@2 --held @0 --sibling "<SB's
strings>"`: exit 0, "seat @2: fresh letter D: choose word 1 from D's words
(copy … divide), and dice or pills for the rest", "seat @2 (letter D): export
its key at m/270028'/1'/34'", no line 11; its command with KEY = D2r1, WORD1 =
D1, `carol=cosigner:D` and the same "…": **exit 0**, "seat @2: letter D
replaces F, round 1: a new seed (seed replacement)". Without `--sibling` the
block ends "…root's move check, which runs before the card is engraved" then
line 11. `--sibling foo`: exit 2 "error: a card argument is not an mr1 string
(not echoed); …"; `--sibling mr1xyz`: exit 1 "mr: sibling 1: the string has 3
symbols after mr1; …"; `--sibling "<N's strings>"` (a chain card): exit 0,
letter A, no line 11; HN `hot --held none` (H-K, no line 3 or 4): no line 11.
Gate on the worktree with everything below: `cargo fmt --check` 0, `cargo
clippy --locked --all-targets -- -D warnings` 0, `cargo nextest run --locked
-p mr-cli -E 'test(/(^|::)fj3_/)'`: `185 tests run: 185 passed`.

**Consequence.** A flag change: spec, verb, three rows, ten rows' exact
blocks, the manual (step T). No page body changes (the first-steps page's
"each other with `--card`" stays true; line 11 does the page's work, as line
10 does for `--root-letters`).

**Exact change — spec (plan-owned errata).**
1. *Invocation* L23034-L23036: `[--card <mr1> …]` → `[--card <mr1> …] [--sibling <mr1> …]`.
2. After the `--root-letters` bullet (L23137 "…for AT50 and AT47's part 1b).") a bullet:
   > **`--sibling <mr1>`** (plan-owned erratum, J3-PLAN-OPEN Q7, option C): an `mr1` card of another set of yours on these origin paths, one card per value as `--card` gives one (a chunked card's strings in that one value); it may be repeated. The verb reads it only for the letters it names (AT47's letters step): it is not a card of this chain, is not analysed, is not in <chain flags>, and no check of steps 6 and 7 reads it; a card of this chain given as `--sibling` changes nothing. Give it the cards the command's "…" will take as `--sibling` (§5d *What "…" stands for*), so that `create` finds every letter fresh (§5d *Fresh letters* counts a `--sibling` card's letters); an md1 card names no letter and goes to `create` only.
3. *What it checks* step 1 (L23191): "…an invalid `--root-letters` value." → "…an invalid `--root-letters` value, a `--sibling` value that is no `mr1` string (the card-argument text, usage, exit 2)." Step 3 (L23221): "Read every card: the positional card, then each `--card`; each refused as today when it does not decode, naming its value position (exit 1)." → add ", then each `--sibling` value, refused as a `--card` value is, with "sibling <k>: " in place of "card <n>: ", <k> its place among the `--sibling` values from 1".
4. *AT47*, Letters L23650: "that no card given to this run names (in a seat map or a bundle-list entry)" → "that no card given to this run, `--sibling` cards included, names (in a seat map or a bundle-list entry)".
5. *AT47*, *The lines*, after item 10 (L23718 "…its design concern)."): 
   > 11. when line 3 or 4 printed and this run was given no `--sibling` (plan-owned erratum, J3-PLAN-OPEN Q7, option C): "if another set of yours has a card on these origin paths (a card the command's `--sibling` takes), run this again with each such card as `--sibling`, one card per value: the letters above are then fresh of them too, as `create` requires".

**Exact change — code** (step V: `lost_or_stolen.rs`; step S: `succ.rs`, `lost_text.rs`; fmt-clean, clippy-clean, measured):

```diff
--- crates/mr-cli/src/lost_or_stolen.rs
@@ pub struct LostOrStolenArgs {  (after `pub root_letters`)
+    /// A card of another set of yours on these origin paths (one card per
+    /// value, as `--card`; repeat for each): the successor command's new
+    /// letters are then fresh of it too, as `create --sibling` requires.
+    /// It is not a card of this chain and is not analysed.
+    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false })]
+    pub sibling: Vec<String>,
@@ pub(crate) struct Run {  (after `pub(crate) root_letters`)
+    /// Each `--sibling` card, in the order given (read for its letters
+    /// only: AT47's letters step).
+    pub(crate) siblings: Vec<Card>,
@@ pub fn run(  (after `let cards = crate::common::read_chain_cards(…)?;`)
+    // Step 3, each `--sibling` value (spec §5f *`--sibling`*): read as a
+    // `--card` value is, "sibling <k>: " in place of "card <n>: ".
+    let siblings: Vec<Card> = a
+        .sibling
+        .iter()
+        .enumerate()
+        .map(|(k, x)| {
+            crate::common::read_card(&crate::common::card_value_strings(x), network).map_err(
+                |mut f| {
+                    f.message = format!("sibling {}: {}", k + 1, f.message);
+                    f
+                },
+            )
+        })
+        .collect::<Result<_, _>>()?;
@@ let run = Run {  (after `root_letters: a.root_letters.clone(),`)
+        siblings,
--- crates/mr-cli/src/lost_or_stolen/succ.rs
-    let used: BTreeSet<u8> = cards.iter().flat_map(letters_named).collect();
+    let used: BTreeSet<u8> = cards
+        .iter()
+        .chain(run.siblings.iter())
+        .flat_map(letters_named)
+        .collect();
@@ (after line 10's `if run.root_letters.is_none() { … }`)
+    // Line 11 (J3-PLAN-OPEN Q7, option C): line 3 or 4 printed, no
+    // `--sibling` given.
+    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {
+        out.push(lost_text::AT47_SIBLING_HINT);
+    }
--- crates/mr-codec/src/lost_text.rs  (after AT47_ROOT_LETTERS_HINT)
+/// §5f *AT47*, line 11: line 3 or 4 printed and the run was given no
+/// `--sibling` (J3-PLAN-OPEN Q7, option C).
+pub const AT47_SIBLING_HINT: &str = "if another set of yours has a card on these origin paths (a card the command's `--sibling` takes), run this again with each such card as `--sibling`, one card per value: the letters above are then fresh of them too, as `create` requires";
```

**Exact change — tests** (step 1 RED / step S edit blocks).
`fj3_common/mod.rs`: `s_is_at47_line`'s `STARTS` becomes `[&str; 11]` with
`"if another set of yours has a card on these origin paths",` inserted after
`"next:",`; after `S_HINT_LIT` add
`pub const S_SIBLING_HINT_LIT: &str = "<line 11's text, verbatim as AT47_SIBLING_HINT>";`
(doc: "Rows `fj3_at47_*` (section S): AT47's line 11, literal"); before the
"section M" banner add fixture SB:

```rust
/// Fixture SB (J3-PLAN-OPEN Q7, option C): a first card of another set on
/// N's origin paths, letters A and K (`--seat-map A,K` over J1's template,
/// keys A0r0 and K1r0, role alice=creator:A,K), made with `--sibling N`.
pub fn sb(n: &Made) -> Made {
    let mut v = s(&[
        "--shapes",
        &shapes(&[crate::root_fixtures::J1_TEMPLATE]),
        "--seat-map",
        "A,K",
        "--keys",
    ]);
    v.extend([key('A', 0, 0), key('K', 1, 0)]);
    v.extend(roles(&["alice=creator:A,K"]));
    v.extend(s(&["--sibling", &n.value()]));
    create(&v)
}
```

`fj3_at47.rs`: in these ten tests, every `s_block_is(…, &[ … ])` want slice
gets `S_SIBLING_HINT_LIT.to_owned(),` as its last element (11 slices):
`fj3_at47_text_carry_over`, `fj3_at47_hs_text`, `fj3_at47_hn_text`,
`fj3_at47_root_line`, `fj3_at47_part1b_without_root`,
`fj3_at47_room_successor`, `fj3_at47_r_sources` (two), `fj3_at47_root_line_conditions`
(two), `fj3_at47_chain_flags`; and in `fj3_at47_root_line_conditions`'s last
leg and `fj3_at47_root_line_hot_parent` the root-line assertion
`assert_eq!(b.last(), Some(&<root line>), "the root line…")` becomes
`assert_eq!(b.get(b.len().wrapping_sub(2)), Some(&<root line>), "the root line, before line 11:\n{}", out(&o));`
followed by `assert_eq!(b.last(), Some(&S_SIBLING_HINT_LIT.to_owned()), "line 11 last:\n{}", out(&o));`.
Measured: exactly these rows fail without the edit (10), all pass with it.
Their TRACE Rule columns (L6943, 6947, 6949, 6951, 6953, 6954, 6958, 6960,
6961, 6965) gain ", then line 11" after their last block line ("line 10", the
root line, or the command/consent clause); L6951 and L6960 "no line 10" keep
it and add "; line 11 last".

New rows (TRACE "Fold J, slice J3", Kind F / P / O, FJ3 182 → 185; §4.3
rows: `fj3_flag_sibling_values` `fj3_los.rs` home V, kills "`--sibling`
without its `value_parser` (foo exits 1, not 2) or the "sibling <k>: " prefix
dropped"; `fj3_at47_sibling_letter` `fj3_at47.rs` home S, kills "`used` from
`cards` alone (`.chain(run.siblings.iter())` removed): letter A, AT15 on the
printed command"; `fj3_at47_sibling_hint` `fj3_at47.rs` home S, kills "line
11's condition `true` (prints with `--sibling`, and on HN `hot`)"). TRACE
Fixtures paragraph adds "SB (J3-PLAN-OPEN Q7): a first card of another set on
N's origin paths, `mr create --shapes <J1's template> --seat-map A,K --keys
@0=A0r0 @1=K1r0 --role alice=creator:A,K --sibling "<N's strings>"`, `<dSB>`
its digest". `fj3_flag_verb_listed` (L6859): its flag list and the test's
array gain `--sibling <mr1>` between `--root-letters` and `--held`. Row
texts, verbatim the tests' TRACE comments:

- `fj3_flag_sibling_values` (quote: step 1's new clause): N, `ms1@2 --held @0 --sibling foo`: exit 2, stderr holds "a card argument is not an mr1 string"; `--sibling mr1xyz`: exit 1, a line beginning "mr: sibling 1: ".
- `fj3_at47_sibling_letter` (quote: "`--sibling` cards included"): N, `ms1@2 --held @0 --sibling "<SB's strings>"`: exit 0; "seat @2: fresh letter D: choose word 1 from D's words (copy … divide), and dice or pills for the rest", "seat @2 (letter D): export its key at m/270028'/1'/34'", no line 11; (run what you print) its command with KEY = D2r1, WORD1 = D1 and "…" = `--keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C --role carol=cosigner:D --hot-cold-seed --sibling "<SB's strings>" --height H --time T`: exit 0, "seat @2: letter D replaces F, round 1: a new seed (seed replacement)"; N, `ms1@2 --held @0` (no `--sibling`): letter A, and its command with KEY = A2r1, WORD1 = A1, carol=cosigner:A and the same `--sibling`: exit 1, "mr: seed letter A at seat @2 is already used by card <dSB> given to this run: ", no "card digest:".
- `fj3_at47_sibling_hint` (quote: line 11's text): N, `ms1@2 --held @0`: line 11 is AT47's last line, right after line 10; N, `ms1@2 --held @0 --sibling "<N's strings>"`: letter A, no line 11; HN, `hot --held none`: "next:", no line 11.

Test code (fmt output; `fj3_los.rs` and `fj3_at47.rs` use the three
`common` globs):

```rust
#[test]
fn fj3_flag_sibling_values() {
    let n = n();
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", "foo"]));
    let o = los(&a);
    exit(&o, 2);
    holds(&err(&o), "a card argument is not an mr1 string");
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", "mr1xyz"]));
    let o = los(&a);
    exit(&o, 1);
    assert!(
        err(&o).lines().any(|l| l.starts_with("mr: sibling 1: ")),
        "sibling 1:\n{}",
        err(&o)
    );
}

#[test]
fn fj3_at47_sibling_letter() {
    let n = n();
    let sb = sb(&n);
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", &sb.value()]));
    let o = los(&a);
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'D', "copy", "divide"));
    has_line(&out(&o), &s_export(2, 'D', "m/270028'/1'/34'"));
    lacks(&out(&o), S_SIBLING_HINT_LIT);
    let pre = vec!["--keys".to_owned(), key('B', 0, 0), key('C', 1, 0)];
    let post = ["--hot-cold-seed", "--sibling", &sb.value()];
    let rest = |carol: &str| {
        let mut r = s_rest(&pre, &["alice=creator:B", "bob=heir:C", carol], &post);
        r.retain(|x| x != "--no-other-cards-on-these-paths");
        r
    };
    let w = s_command(&o);
    let made = s_run(
        &s_fill(&w, &[(2, rec('D', 2, 1))], &[(2, word1('D', 2))], "", &rest("carol=cosigner:D")),
        DEVICE,
    );
    exit(&made, 0);
    has_line(&out(&made), "seat @2: letter D replaces F, round 1: a new seed (seed replacement)");
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'A', "abandon", "avocado"));
    let w = s_command(&o);
    let refused = s_run(
        &s_fill(&w, &[(2, arec(2, 1))], &[(2, aword1(2))], "", &rest("carol=cosigner:A")),
        DEVICE,
    );
    exit(&refused, 1);
    holds(
        &err(&refused),
        &format!("mr: seed letter A at seat @2 is already used by card {} given to this run: ", sb.digest),
    );
    lacks(&out(&refused), "card digest:");
}

#[test]
fn fj3_at47_sibling_hint() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b.last(), Some(&S_SIBLING_HINT_LIT.to_owned()), "line 11 last:\n{}", out(&o));
    assert_eq!(b.get(b.len().wrapping_sub(2)), Some(&S_HINT_LIT.to_owned()), "line 10 before it:\n{}", out(&o));
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", &n.value()]));
    let o = los(&a);
    exit(&o, 0);
    has_line(&out(&o), &s_seat_line(2, 'A', "abandon", "avocado"));
    lacks(&out(&o), S_SIBLING_HINT_LIT);
    let hn = hn();
    let o = los_on(&[&hn], "hot --held none");
    exit(&o, 0);
    has_line(&out(&o), "next:");
    lacks(&out(&o), S_SIBLING_HINT_LIT);
}
```

(`cargo fmt` wraps the long `s_fill`/`has_line`/`format!` calls; the
implementer runs it.) Plan counts to re-measure by replay, not hand-set: step
1's `fn fj3_` count (183 → 186), RED/GREEN totals (+1 at V, +2 at S), step
11's J3 rows `185 tests run: 185 passed`, §4.1 "182 rows" → 185, the TRACE
count row (+3), the §3.2 row Q7 "ANSWERED: C", S-Q1's block, FOLLOWUPS
`mr-fold-j3-spec-asides` A2 resolved by these rows.

**Manual (step T, lockstep).** Invocation line gains `[--sibling <mr1> …]`;
after the `--root-letters` paragraph: "**`--sibling`**: an mr1 card of another
set of yours on these origin paths, one card per value as `--card`; repeat for
each. It is read only for the letters it names, so the successor command's
new letters are fresh of it, as `create --sibling` requires; it is not a card
of this chain and is not analysed. Give it the cards you will give `create`
as `--sibling`."; Step 1's list adds "a `--sibling` value that is no mr1
string"; Step 3 adds "then each `--sibling`, refused as a `--card` is, with
"sibling <k>: "" ; after "The root-letters hint:" block, "The sibling hint
(when line 3 or 4 printed and the run was given no `--sibling`):" with line
11's text as its ```text block.

## Q9 — the destination rule's (b) on a seed theft (re-graded Important)

**Options.** A frozen text (built); B erratum "`mr lost-or-stolen`, given
every item that is lost or stolen, prints its command"; C = B plus M-6's
`--kits-updated`. **Pick: B.** Followed literally on a hot card, A's
parenthetical sends a seed-theft reader to a `hot` run whose AT47 keeps the
stolen seed's seat: a successor compromised in every shape using it, with no
refusal. B names the run the reader already made (the same `mr lost-or-stolen`
run that printed AT48's `member` command printed AT47 for its items) and is
true for a hot loss too. C's addition stays `deferred-minor` M-6 (fails
closed: `mr address` on a successor without `--kits-updated` refuses with
AT3, which names the digest). No behaviour change: five literals and the
spec sentence.

**Exact change** (the one string, everywhere it is printed or quoted):

> "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"

- Spec §5f *The hot-device recipe per shape* L24128-L24131: the printed (b)
  line, with "(plan-owned erratum, J3-PLAN-OPEN Q9, option B)" after
  "`handout::destination_rule`)". L24126 "`mr lost-or-stolen` with `hot`
  prints the successor's command (AT47)" stays (true as written).
- Plan K3 (`handout.rs`, the `"  (b) …"` string, keeping its `\` line
  breaks); R701 `fj3_destination_rule_lines`'s (b) literal; K18 and K19 (the
  two `.snap` (b) lines); R710 `m14_regtest_hot_lost_step4`'s `has(&o, "  (b)
  …")` literal; step T's manual (plan L12668 block).
- TRACE L7014 Quote column: "a member of this card's successor (`mr
  lost-or-stolen`, given every item that is lost or stolen, prints its
  command)" (the quote check then holds it; no allowlist entry).
- §3.2 row Q9 "ANSWERED: B"; K-Q1's block; FOLLOWUPS r3 I-4 note and r4 M-3
  resolved by `fj3_destination_rule_lines`.

Built option (A) does **not** match: the fold makes the six edits above.

## Beyond the questions

Nothing Critical or Important found outside Q1, Q7 and Q9. Noted, not
graded: the plan's L-Q1 reasoning ("reaches every shape the hot key spends")
rests on a shape that cannot exist; `s_is_at47_line` must learn every new
AT47 line or `s_block_is` silently stops pinning the block's tail (measured:
without the predicate edit all 182 rows passed with line 11 unpinned).
