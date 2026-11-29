# FIX: printed `mr current` commands carry the set's other cards (xhigh review s5 I-1 + s6 I-3, with s6 M-2)

Decision source: coordinator report `agent-reports/xr-grade-mr.md` (refugium-coordinator), §1 (the
grades of s5 I-1 + s6 I-3, counted once, **Important**; s6 M-2), §2 *FIX-xr-4*, §4 (s5 Q-1 and
s6-verify OQ: **carry them**, not a note; s5-verify OQ-2: the spec changes). Base: mr
`fe4e09b8fb08da7f902b0bb88944c34a12882e0b`; every line number below is at that commit. Toolkit
manual: `docs/manual/src/40-cli-reference/45-mr.md` at toolkit origin/master `3982c148`.
Gate: `scripts/xr-current-chain-fix-gate.sh` (section 10).

**Open before the build: STOP P-1 (section 12).** Rulings (a) and (b) place the `--card` values
differently. This document's blocks are option A (the `--card` values last, as both executed
patches and `export`'s spend lines print them); the gate runs option A. The coordinator rules A
or B before the build; B needs a fold of the blocks marked [P-1].

## 0. Items

1. **s5 I-1 + s6 I-3 (Important, one defect).** On a set with an addendum among the cards given,
   `address`, `member` and `current` answer from one set-wide e_hi over the cards given (spec §7
   *Recovery*), and `create --addendum-to` chooses its first epoch the same way, but the `mr
   current` command each prints names its own card only, so, run as printed, it answers at that
   card's own e_hi: an earlier epoch (RED rows R1-R4: 23 for 34, 12 for 17, 23 for 34, 18 for 29).
   Fix: every such command ends with `--card <strings>` for every other card of that set given,
   in run order, as `export`'s spend lines already do (spec §5d *`export` on a chain*).
2. **s6 M-2, rides this FIX as an Important.** `current --min-lead 36h` prints its row commands
   with `--min-lead 1` (the lead cut to whole days). Row R5 shows the rerun gets a
   different epoch: at height 1,259,800, row 2's command with `L` = `1d` answers epoch 0 ("lead
   achieved 1 day"), where the run's own floor of 36 hours answers epoch 1. The brief's rule (a
   differing epoch makes it Important) applies. Fix: `current`'s row commands carry `--min-lead`
   as given (`36h`); `address`'s and `member`'s, whose `--min-lead` is whole days, are unchanged.

No flag, type or command is added. `CardCall` (mr-codec `handout`) gains the field `chain`, and
its field `min_lead_days: Option<u32>` becomes `min_lead: Option<&str>` (the run's text). One
function is added, `mr_codec::chain::set_peers`, holding the one copy of the peer-picking rule
(`export` loses its inline copy and calls it), and one helper, `app::common::set_peer_strings`,
that `address`, `current` and `member` call.

## 1. What the holder sees

Only on a set with an addendum among the cards given (items 1) and on `current` with a
`--min-lead` that is not whole days (item 2). Every other printed line is unchanged: a card given
alone, or a set whose cards given hold no addendum, prints as today (probed: `address` on NTD
alone prints the old line).

Fixtures are the rows' (section 5). Each pair is one line, before then after.

**`address` and `member`**, deadline refusal on NTD (positional) with AQD as `--card`, tip
1,259,000 (rows R1, R3; the two lines are the same text):

```text
to hand out a member of this slot, take its epoch from `mr current mr1ll6fzqsqnjsg330yd2rzqywuzzqqgqgsj2zpg840veqpqsgqpsfsxppznxj5mqqfnncqqdzylsaeedfd2v mr1ll6fzqsd7vgmrx43fk5fqxdaspzh99jqssqrqnq5fnf2uqqqv65qtcfrvv6k9d4zgpnwqzx83qhcz642gj --shape 0 --network testnet --height 1259000 --time 2055400000 --lead L --slot 0`
to hand out a member of this slot, take its epoch from `mr current mr1ll6fzqsqnjsg330yd2rzqywuzzqqgqgsj2zpg840veqpqsgqpsfsxppznxj5mqqfnncqqdzylsaeedfd2v mr1ll6fzqsd7vgmrx43fk5fqxdaspzh99jqssqrqnq5fnf2uqqqv65qtcfrvv6k9d4zgpnwqzx83qhcz642gj --shape 0 --network testnet --height 1259000 --time 2055400000 --lead L --slot 0 --card mr1z62yrma8augrgkg4qyzq340rx4rasfq0ggqzqxxyjk74anyqyppqqxppsg2z7zgmrx4322376rysal8ex7utf96tz`
```

**`current`**, open row 1 of the base card with its addendum as `--card` (row R4); the row line
(the `if you are migrating: …` line above it is unchanged):

```text
shape 0:   row 2: `mr current mr1l642hqsqnjsgns0yd2rzzean3pv0vug3msggqpqpzzfgg9q74anypqsgqpsfsxppznxj5mqqfn3ecc2yw8xkqz mr1l642hqsvu7qzlxyd3n2c5m2ysrx7cq3tjjeqggqpsfs2ye54wqqqxd2q9uy3kxdtzk63yqehqwyskp3t9j7v6h --shape 0 --network testnet --height 1000000 --time 1900000000 --lead L --slot 2`
shape 0:   row 2: `mr current mr1l642hqsqnjsgns0yd2rzzean3pv0vug3msggqpqpzzfgg9q74anypqsgqpsfsxppznxj5mqqfn3ecc2yw8xkqz mr1l642hqsvu7qzlxyd3n2c5m2ysrx7cq3tjjeqggqpsfs2ye54wqqqxd2q9uy3kxdtzk63yqehqwyskp3t9j7v6h --shape 0 --network testnet --height 1000000 --time 1900000000 --lead L --slot 2 --card mr1z62zl6ky80sse8j6qgzqn40rx4rasfq0ggqzqxxyjk74anyqyppqqxppsg2z7zgmrx4322376rys6wcgnvesdn8rk`
```

**`create --addendum-to`** (NT's addendum AQ; row R2 uses AQ2, Δ doubled, and prints the same
form). A card of two or more strings is one double-quoted value, as `export` prints it
(`chain_text::card_value`):

```text
choose your receiving epoch with `mr current MR1_CARD --network testnet --height HEIGHT --time TIME --lead LEAD`, HEIGHT and TIME the chain tip's and LEAD your lead
choose your receiving epoch with `mr current MR1_CARD --network testnet --height HEIGHT --time TIME --lead LEAD --card "mr1lvmysqsqnjsg340yd2r7cys85yq3vqggqpqpzzfgg9q74anypqsgqpsgvzyxp0nzx5nn3zxp6sce5e mr1lvmysqswxdtzndgjqvmmqz9w2typpqqxpxpgnxj4cqqqe4gqhsjxce4v2m2ysrxuqecvdr52qm00jc"`, HEIGHT and TIME the chain tip's and LEAD your lead
```

A base card's own `create` line (no chain) is unchanged, e.g. NT's: "choose your receiving epoch
with `mr current MR1_CARD --shape 0 --network testnet --height HEIGHT --time TIME --lead LEAD`,
HEIGHT and TIME the chain tip's and LEAD your lead".

**`current --min-lead 36h`** (item 2; row R5, base card alone, height 1,259,800):

```text
shape 0:   row 2: `mr current mr1l642hqsqnjsgns0yd2rzzean3pv0vug3msggqpqpzzfgg9q74anypqsgqpsfsxppznxj5mqqfn3ecc2yw8xkqz mr1l642hqsvu7qzlxyd3n2c5m2ysrx7cq3tjjeqggqpsfs2ye54wqqqxd2q9uy3kxdtzk63yqehqwyskp3t9j7v6h --shape 0 --network testnet --height 1259800 --time 2055880000 --lead L --slot 2 --min-lead 1`
shape 0:   row 2: `mr current mr1l642hqsqnjsgns0yd2rzzean3pv0vug3msggqpqpzzfgg9q74anypqsgqpsfsxppznxj5mqqfn3ecc2yw8xkqz mr1l642hqsvu7qzlxyd3n2c5m2ysrx7cq3tjjeqggqpsfs2ye54wqqqxd2q9uy3kxdtzk63yqehqwyskp3t9j7v6h --shape 0 --network testnet --height 1259800 --time 2055880000 --lead L --slot 2 --min-lead 36h`
```

**Which cards.** The other cards of the set are picked as `export` picks them (spec §5d
*`export` on a chain*; `export.rs:791-812` at the base): every card given whose set key
(`chain::set_key`: an addendum's parent set id, any other card's own set id) is the printed
card's, in run order, each digest once and none with the printed card's digest, and none at all
unless the printed card or one of them is an addendum. For `create --addendum-to` the printed
card is the new addendum: its other cards are the `--addendum-to` card and that card's set peers
among the run's `--card` values. Each is printed by its canonical strings (separators dropped,
lower case), as `export` prints them. A card of another set given (a retired predecessor, say) is
not printed.

## 2. Spec delta (`design/SPEC_refugium_mr1.md`)

Each old text is replaced by the new text exactly. S1 and S2 are the report's rulings (a) and (b);
S2's place is STOP P-1's option A. S3 is the `create` sentence that lists the printed command's
arguments: it is in §6 (a grep of §7 `create` finds none there, nor in §7 `member`; §7 `current`
L31949-31951 points at `address`'s lines and lists no arguments, so S1 and S2 reach it). S4 is
item 2.

### S1, §5d *`export` on a chain*, L21883-21885 (ruling (a))

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
recovery. A spend line of a card whose set has an addendum among the
cards given ends with `--card <strings>` for every other card of that
set given, in run order.
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
recovery. A spend line of a card whose set has an addendum among the
cards given ends with `--card <strings>` for every other card of that
set given, in run order. So does every `mr current` command that
`address`, `member` and `current` print, and the one `create
--addendum-to` prints.
```

### S2, §7 `address`, L31762-31768 (ruling (b), placed per P-1 option A) [P-1]

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  replaces read as a shell redirection), then the run's `--min-lead`
  when it is not the default 30 days and `--accept-tip` when the run
  was given it, so `mr current` answers at the run's lead and passes the
  same tip check (*default*, PR 24 build review r1 M-4), in `mr
  current`'s synopsis order: "`mr current <strings> --network <net>
  --height <h> --time <t> --lead L --slot <S>[ --min-lead <d>][
  --accept-tip]`" (built, the PR 24 build's review r1 M-4; FOLLOWUPS
  `mr-spec-pr24-current-command-flags`). `current` prints the same
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  replaces read as a shell redirection), then the run's `--min-lead`
  when it is not the default 30 days and `--accept-tip` when the run
  was given it, so `mr current` answers at the run's lead and passes the
  same tip check (*default*, PR 24 build review r1 M-4), then, on a set
  with an addendum among the cards given, `--card` with each other card
  of that set given (§5d), in `mr current`'s synopsis order but for the
  `--card` values, which come last: "`mr current <strings> --network
  <net> --height <h> --time <t> --lead L --slot <S>[ --min-lead <d>][
  --accept-tip][ --card <strings> …]`" (built, the PR 24 build's review
  r1 M-4; the `--card` values, xhigh review s5 I-1, s6 I-3; FOLLOWUPS
  `mr-spec-pr24-current-command-flags`). `current` prints the same
```

### S3, §6, `create`'s receiving-epoch line, L25921-25924

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  beside it, "choose your receiving epoch with `mr current MR1_CARD
  --network <net> --height HEIGHT --time TIME --lead LEAD`, HEIGHT and
  TIME the chain tip's and LEAD your lead" (E51 items 9 to 11 review r1
  M-1, printed placeholders in capitals). On an epoch-less card neither
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  beside it, "choose your receiving epoch with `mr current MR1_CARD
  --network <net> --height HEIGHT --time TIME --lead LEAD`, HEIGHT and
  TIME the chain tip's and LEAD your lead" (E51 items 9 to 11 review r1
  M-1, printed placeholders in capitals); on `create --addendum-to` the
  command ends with `--card <strings>` for every other card of the new
  card's set given (its `--addendum-to` card and each `--card` of that
  set), in run order (§5d). On an epoch-less card neither
```

### S4, §7 `current`, open row, L31949-31951 (item 2)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  an open row (its "if you are migrating: …" line, the rows that qualify
and each one's `mr current` command, §7 `address`, none past E_0), in
`address`'s order; an open row that locks no path open
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  an open row (its "if you are migrating: …" line, the rows that qualify
and each one's `mr current` command, §7 `address`, none past E_0), in
`address`'s order, each command's `--min-lead` being `current`'s own
as given (one that is not whole days, `36h`, is printed as given, never
cut to whole days: xhigh review s6 M-2); an open row that locks no path open
```

### S5, `design/SPEC_ERRATA_mr_v0_1.md`: new entry E78 after E77 (the file's last, ends L15628)

<!-- gate:old design/SPEC_ERRATA_mr_v0_1.md -->
```text
Justification: the pages print the refusals and lines E70-E76 change.
```
<!-- gate:new design/SPEC_ERRATA_mr_v0_1.md -->
```text
Justification: the pages print the refusals and lines E70-E76 change.

## E78 (erratum): printed `mr current` commands carry the set's other cards; `current`'s `--min-lead` as given

On a set with an addendum among the cards given, the `mr current`
commands `address`, `member` and `current` print, and the one `create
--addendum-to` prints, end with `--card <strings>` for every other card
of that set given, in run order, as `export`'s spend lines do (§5d,
§6, §7 `address`); `current`'s row commands carry its own `--min-lead`
as given (§7 `current`). Justification: without the cards, the command
run as printed answers at its card's own e_hi, an earlier epoch than the
run that printed it (xhigh review s5 I-1, s6 I-3, one defect); cut to
whole days, a `--min-lead` of `36h` became `1` and the rerun answered an
epoch with a one-day lead (s6 M-2). Source: coordinator
`agent-reports/xr-grade-mr.md` FIX-xr-4; `design/FIX_xr_current_chain.md`.
```

## 3. Code delta

Nine production files; `git apply` from the repository root at the base. The rule lives once, in
`chain::set_peers`; `export` keeps its behaviour (its `has_addendum && !peers.is_empty()` is the
function's empty result). [P-1]: option B would move the `--card` values in `current_command` and
in `policy::guards`' line.

### 3.1 `crates/mr-codec/src/chain.rs`: the one copy of the rule

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/chain.rs b/crates/mr-codec/src/chain.rs
index 7b74a5ca..6ab5bfa2 100644
--- a/crates/mr-codec/src/chain.rs
+++ b/crates/mr-codec/src/chain.rs
@@ -1064,6 +1064,33 @@ pub fn set_key(card: &Card) -> [u8; 8] {
     }
 }

+/// The other cards of card `i`'s set among `cards` (spec §5d *`export` on a
+/// chain*): the index of every card with card `i`'s [`set_key`], in the
+/// order given, each digest once and none with card `i`'s digest, when card
+/// `i` or one of them is an addendum; otherwise none. A printed command of
+/// card `i` (`export`'s spend lines, the `mr current` commands of `address`,
+/// `member`, `current` and `create --addendum-to`) ends with `--card
+/// <strings>` for each, so it reads the set-wide e_hi the run read (spec §7
+/// *Recovery*).
+pub fn set_peers<C: core::borrow::Borrow<Card>>(cards: &[C], i: usize) -> Vec<usize> {
+    let card = cards[i].borrow();
+    let key = set_key(card);
+    let peers: Vec<usize> = (0..cards.len())
+        .filter(|&j| {
+            let c = cards[j].borrow();
+            j != i
+                && set_key(c) == key
+                && c.digest() != card.digest()
+                && (0..j).all(|e| cards[e].borrow().digest() != c.digest())
+        })
+        .collect();
+    let has_addendum = card.header.is_addendum()
+        || peers
+            .iter()
+            .any(|&j| cards[j].borrow().header.is_addendum());
+    if has_addendum { peers } else { Vec::new() }
+}
+
 /// Every shape of every card among `cards` whose [`set_key`] is `key`, in the
 /// order given, shapes ascending (J1 plan Q15: a new addendum's set peers in
 /// `create`).
```

### 3.2 `crates/mr-codec/src/app/common.rs`: the strings helper `address`, `current` and `member` call

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/common.rs b/crates/mr-codec/src/app/common.rs
index 2a0091f4..e09d4d3b 100644
--- a/crates/mr-codec/src/app/common.rs
+++ b/crates/mr-codec/src/app/common.rs
@@ -425,6 +425,19 @@ pub fn canonical_card_strings(strings: &[String]) -> Vec<String> {
         .collect()
 }

+/// The canonical strings of every other card of the positional card's set
+/// among a run's cards ([`mr_codec::chain::set_peers`] of card 0), in run
+/// order: `cards[0]` is the positional card and `cards[j]`, `j` ≥ 1, the
+/// run's `--card` value `more[j - 1]`, as [`read_chain_cards`] reads them.
+/// A printed `mr current` command ends with each as `--card` (spec §5d
+/// *`export` on a chain*), so it runs as printed.
+pub fn set_peer_strings(cards: &[mr_codec::card::Card], more: &[String]) -> Vec<Vec<String>> {
+    mr_codec::chain::set_peers(cards, 0)
+        .into_iter()
+        .map(|j| canonical_card_strings(&card_value_strings(&more[j - 1])))
+        .collect()
+}
+
 /// Whether `--network` was typed (set once, by `main` when it parses the
 /// command line); unset, as in a unit test, it counts as typed. A run with
 /// no `--network` is a mainnet run (spec PR 35); this is kept for the
```

### 3.3 `crates/mr-codec/src/handout.rs`: `CardCall.chain`, `CardCall.min_lead` and `current_command`'s tail [P-1]

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/handout.rs b/crates/mr-codec/src/handout.rs
index ff7e4c3d..56418449 100644
--- a/crates/mr-codec/src/handout.rs
+++ b/crates/mr-codec/src/handout.rs
@@ -1817,15 +1817,24 @@ pub struct CardCall<'a> {
     pub strings: &'a [String],
     /// The run's network.
     pub network: Network,
-    /// The run's `--min-lead` in days, when other than `mr current`'s
-    /// default of 30 (spec PR 24 review r1 M-4).
-    pub min_lead_days: Option<u32>,
+    /// The run's `--min-lead` as given, when other than `mr current`'s
+    /// default of 30 days (spec PR 24 review r1 M-4): `address`'s and
+    /// `member`'s whole days, `current`'s own text (`36h` stays `36h`, so
+    /// the printed command never offers a lead below it; xhigh review s6
+    /// M-2).
+    pub min_lead: Option<&'a str>,
     /// Whether the run was given `--accept-tip` (`mr current` runs the same
     /// tip check; review r1 M-4).
     pub accept_tip: bool,
     /// The run's shape on a card with two or more shapes (plan D9 (a): the
     /// printed command carries `--shape k`); `None` on a one-shape card.
     pub shape: Option<usize>,
+    /// The canonical strings of every other card of this card's set the run
+    /// was given ([`crate::chain::set_peers`]), in run order; empty unless
+    /// that set has an addendum among the cards given. `current` reads one
+    /// set-wide e_hi from them (spec §7 *Recovery*), so the printed command
+    /// ends with each as `--card` (spec §5d *`export` on a chain*).
+    pub chain: &'a [Vec<String>],
 }

 /// The `mr current` command of row `slot` (spec §7 `address`, journeys r3
@@ -1838,15 +1847,21 @@ pub struct CardCall<'a> {
 /// The spec PR 24 erratum adds,
 /// after `--slot` in the synopsis order, the run's `--min-lead` when it is
 /// not the default and its `--accept-tip`, so `mr current` answers at the
-/// run's lead and passes the same tip check (spec PR 24 review r1 M-4).
+/// run's lead and passes the same tip check (spec PR 24 review r1 M-4);
+/// then, on a set with an addendum among the cards given, `--card` with
+/// each other card of that set given ([`CardCall::chain`], spec §5d).
 pub fn current_command(call: &CardCall<'_>, tip: Tip, slot: usize) -> String {
     let mut tail = String::new();
-    if let Some(d) = call.min_lead_days {
-        tail.push_str(&format!(" --min-lead {d}"));
+    if let Some(m) = call.min_lead {
+        tail.push_str(&format!(" --min-lead {m}"));
     }
     if call.accept_tip {
         tail.push_str(" --accept-tip");
     }
+    if !call.chain.is_empty() {
+        tail.push(' ');
+        tail.push_str(&crate::chain_text::chain_cards(call.chain));
+    }
     format!(
         "`mr current {}{} --network {} --height {} --time {} --lead L --slot {slot}{tail}`",
         call.strings.join(" "),
```

### 3.4 `crates/mr-codec/src/app/address.rs`: `address`

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/address.rs b/crates/mr-codec/src/app/address.rs
index ab34697f..6c446006 100644
--- a/crates/mr-codec/src/app/address.rs
+++ b/crates/mr-codec/src/app/address.rs
@@ -136,6 +136,10 @@ pub fn run(
         printed_shape,
     )?;
     if !checks.refusals.is_empty() {
+        // The set's other cards given, which each printed `mr current`
+        // command ends with (spec §5d *`export` on a chain*).
+        let chain = crate::app::common::set_peer_strings(&cards, &a.chain.card);
+        let min_lead = a.guards.min_lead.to_string();
         let mut text = Vec::new();
         // Each text names the shape's paths by their card seats (J3 Build
         // impact (14)), as `create`'s do.
@@ -146,9 +150,10 @@ pub fn run(
                 let call = handout::CardCall {
                     strings: &strings,
                     network,
-                    min_lead_days: (a.guards.min_lead != 30).then_some(a.guards.min_lead),
+                    min_lead: (a.guards.min_lead != 30).then_some(min_lead.as_str()),
                     accept_tip: a.tip.accept_tip,
                     shape: printed_shape,
+                    chain: &chain,
                 };
                 text.extend(
                     handout::migrating_lines(ev, e, s, tip, &call)?
@@ -161,9 +166,10 @@ pub fn run(
         let call = handout::CardCall {
             strings: &strings,
             network,
-            min_lead_days: (a.guards.min_lead != 30).then_some(a.guards.min_lead),
+            min_lead: (a.guards.min_lead != 30).then_some(min_lead.as_str()),
             accept_tip: a.tip.accept_tip,
             shape: printed_shape,
+            chain: &chain,
         };
         text.extend(handout::deadline_current_line(
             &checks.refusals,
```

### 3.5 `crates/mr-cli/src/current.rs`: `current` (and item 2)

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-cli/src/current.rs b/crates/mr-cli/src/current.rs
index 85825baf..256b5568 100644
--- a/crates/mr-cli/src/current.rs
+++ b/crates/mr-cli/src/current.rs
@@ -253,14 +253,15 @@ pub fn run(a: &CurrentArgs, network: Network, r: &mut Report) -> Result<u8, Fail
                 // (errata E53 M-v; spec §7a): the same lines follow.
                 if open_row {
                     let strings = crate::common::canonical_card_strings(&a.card);
+                    let chain = crate::common::set_peer_strings(&cards, &a.chain.card);
                     let call = mr_codec::handout::CardCall {
                         strings: &strings,
                         network,
-                        min_lead_days: (a.min_lead.seconds != 30 * 86_400).then(|| {
-                            u32::try_from(a.min_lead.seconds / 86_400).unwrap_or(u32::MAX)
-                        }),
+                        min_lead: (a.min_lead.seconds != 30 * 86_400)
+                            .then_some(a.min_lead.text.as_str()),
                         accept_tip: a.tip.accept_tip,
                         shape: printed_shape,
+                        chain: &chain,
                     };
                     r.lines(
                         mr_codec::handout::migrating_lines(ev, ans.epoch, s, tip, &call)?
```

### 3.6 `crates/mr-cli/src/member.rs`: `member`

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-cli/src/member.rs b/crates/mr-cli/src/member.rs
index 290f7a71..35962478 100644
--- a/crates/mr-cli/src/member.rs
+++ b/crates/mr-cli/src/member.rs
@@ -237,12 +237,15 @@ pub fn run(a: &MemberArgs, network: Network, r: &mut Report) -> Result<u8, Failu
     // Build impact (14)), as `create`'s do.
     if let Some(mut text) = checks.refusal().map(|t| shape.in_card_seats(&t)) {
         let strings = crate::common::canonical_card_strings(&a.card);
+        let chain = crate::common::set_peer_strings(&cards, &a.chain.card);
+        let min_lead = a.guards.min_lead.to_string();
         let call = handout::CardCall {
             strings: &strings,
             network,
-            min_lead_days: (a.guards.min_lead != 30).then_some(a.guards.min_lead),
+            min_lead: (a.guards.min_lead != 30).then_some(min_lead.as_str()),
             accept_tip: a.tip.accept_tip,
             shape: printed_shape,
+            chain: &chain,
         };
         if let Some(l) = handout::deadline_current_line(
             &checks.refusals,
```

### 3.7 `crates/mr-codec/src/app/export.rs`: `export` calls the rule (no behaviour change)

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/export.rs b/crates/mr-codec/src/app/export.rs
index 541a9b35..34ef0175 100644
--- a/crates/mr-codec/src/app/export.rs
+++ b/crates/mr-codec/src/app/export.rs
@@ -788,18 +788,9 @@ pub fn run(
             // <strings>` for every other card of that set given, in run
             // order, so it runs as printed (`member` reads the set's e_hi
             // from them; whole-diff r1 b1 I-2).
-            let key = mr_codec::chain::set_key(card);
-            let peers: Vec<usize> = (0..runs.len())
-                .filter(|&j| {
-                    j != ci
-                        && mr_codec::chain::set_key(&runs[j].card) == key
-                        && runs[j].card.digest() != card.digest()
-                        && (0..j).all(|e| runs[e].card.digest() != runs[j].card.digest())
-                })
-                .collect();
-            let has_addendum = card.header.is_addendum()
-                || peers.iter().any(|&j| runs[j].card.header.is_addendum());
-            let chain_flag = if has_addendum && !peers.is_empty() {
+            let given: Vec<&mr_codec::card::Card> = runs.iter().map(|x| &x.card).collect();
+            let peers = mr_codec::chain::set_peers(&given, ci);
+            let chain_flag = if !peers.is_empty() {
                 format!(
                     " {}",
                     mr_codec::chain_text::chain_cards(
```

### 3.8 `crates/mr-codec/src/app/create.rs`: `create --addendum-to`: the `--addendum-to` card and its set peers

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index 9b942c7d..a2b423ce 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -2483,6 +2483,19 @@ fn run_numbered(
     let first = ev
         .try_first_receivable_epoch(tip, ctx.lead)?
         .ok_or(mr_codec::Error::NoReceivableEpoch)?;
+    // An addendum's receiving-epoch line ends with `--card` for each other
+    // card of its set given (spec §5d *`export` on a chain*): the
+    // `--addendum-to` card and its own set peers among the chain cards.
+    let chain_peers: Vec<Vec<String>> = match &chain {
+        Some(ch) if ch.kind == chainrun::Kind::Addendum => {
+            let given: Vec<&Card> = ch.cards.iter().map(|x| &x.card).collect();
+            std::iter::once(0)
+                .chain(mr_codec::chain::set_peers(&given, 0))
+                .map(|j| crate::app::common::canonical_card_strings(&ch.cards[j].strings))
+                .collect()
+        }
+        _ => Vec::new(),
+    };

     // The guardrails (spec §4, §5, §6), before anything is minted.
     let marks = policy::own_wallet(spec0.map_or(&a.own_wallet, |x| &x.own_wallet), s_count)?;
@@ -2498,6 +2511,7 @@ fn run_numbered(
         &nb,
         network,
         printed(0),
+        &chain_peers,
         io,
     )
     .map_err(at_line)
@@ -2522,6 +2536,7 @@ fn run_numbered(
             &nb,
             network,
             printed(x.k),
+            &chain_peers,
             io,
         )
         .map_err(|f| Failure {
```

### 3.9 `crates/mr-codec/src/app/create/policy.rs`: the receiving-epoch line [P-1]

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create/policy.rs b/crates/mr-codec/src/app/create/policy.rs
index 4d112818..d563dc58 100644
--- a/crates/mr-codec/src/app/create/policy.rs
+++ b/crates/mr-codec/src/app/create/policy.rs
@@ -103,6 +103,7 @@ pub fn guards(
     nb: &Numbering,
     network: Network,
     shape: Option<usize>,
+    chain: &[Vec<String>],
     io: &mut dyn crate::app::io::Io,
 ) -> Result<Policy, Failure> {
     let mut p = Policy {
@@ -246,11 +247,18 @@ pub fn guards(
         ));
         // A command that runs as printed once its placeholders are filled
         // (review r1-M-1): the card, the network, the tip and the lead.
-        // On a card with two or more shapes, the shape's (plan D9 (a)).
+        // On a card with two or more shapes, the shape's (plan D9 (a)). On
+        // an addendum, `--card` with each other card of its set given (spec
+        // §5d *`export` on a chain*), so `current` reads the set-wide e_hi.
         p.lines.push(format!(
-            "choose your receiving epoch with `mr current {}{} --network {network} --height HEIGHT --time TIME --lead LEAD`, HEIGHT and TIME the chain tip's and LEAD your lead",
+            "choose your receiving epoch with `mr current {}{} --network {network} --height HEIGHT --time TIME --lead LEAD{}`, HEIGHT and TIME the chain tip's and LEAD your lead",
             mr_codec::guard::CARD_PLACEHOLDER,
-            shape.map_or(String::new(), |k| format!(" --shape {k}"))
+            shape.map_or(String::new(), |k| format!(" --shape {k}")),
+            if chain.is_empty() {
+                String::new()
+            } else {
+                format!(" {}", mr_codec::chain_text::chain_cards(chain))
+            }
         ));
     }

```

## 4. New rows

Two new files in `crates/mr-cli/tests/`, installed in `tests/all.rs` in sorted order (after
`b3n_nits`). File one is the s5 verifier's shell-split rows
(`/scratch/cache/xr-s5/verify/xr5_address_current_chain.shellsplit.rs`), renamed to the suite's
naming; file two is the s6 rows (`/scratch/cache/xr-s6/red/xr_s6_red_chain_current.rs`) using
file one's shell-like split (the s6 file's `split_whitespace` breaks on a quoted card) and its
answer helper, plus row R5 for item 2. Each row's printing run sits in a helper that runs it
through `run` (`address_on_set`, `member_on_set`, `current_on_set`, `current_min_lead_36h`) and
`printed_current` takes the command with `.split('`')`, so `scripts/trace-runs-check.py`
(definition 2) finds each row running the printed command: with the `Cmd::new("<verb>")` run in
the test body, it read the printed command as retyped and reported "runs nothing printed".

Rows R7 to R10 (the whole-diff s2 fold, section 5) are appended to file one, after R6. R7 (`member`
run in the helper `member_with_flags`), R8 (`create`) and R9 (`export`) read the text of a printed
line and run no printed command, so their TRACE rows are listed "not printed" (R7, R8, which the
advisory check flags) or need no list line (R9, not flagged); R10 runs the printed command as R2
does and is listed "printed" (section 8).

<!-- gate:diff tests -->
```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
index 2adc304a..9b2110ba 100644
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -32,6 +32,10 @@ mod b1_items;
 mod b3_items;
 #[path = "b3n_nits.rs"]
 mod b3n_nits;
+#[path = "current_chain_address.rs"]
+mod current_chain_address;
+#[path = "current_chain_current.rs"]
+mod current_chain_current;
 #[path = "fh_items.rs"]
 mod fh_items;
 #[path = "fi10_pointer.rs"]
diff --git a/crates/mr-cli/tests/current_chain_address.rs b/crates/mr-cli/tests/current_chain_address.rs
new file mode 100644
index 00000000..d1d8e095
--- /dev/null
+++ b/crates/mr-cli/tests/current_chain_address.rs
@@ -0,0 +1,335 @@
+//! FIX xr current chain (`design/FIX_xr_current_chain.md`; xhigh review
+//! s5 I-1 + s6 I-3): on a set with an addendum among the cards given, the
+//! `mr current` command `address` prints, and the one `create
+//! --addendum-to` prints, carry `--card` with each other card of that set
+//! given (spec §5d *`export` on a chain*), so, run as printed, they answer
+//! at the set-wide e_hi the run itself read (spec §7 *Recovery*), not at
+//! the positional card's own.
+
+use crate::fj1_common::*;
+
+/// NT with an absolute deadline in shape 0 (so `address` has a deadline
+/// guardrail that prints a `mr current` command).
+pub(crate) const NTD_BLOCK: &str = "template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),after(1260000))))\nslots none\ndelta-blocks 52560";
+
+/// A's block with Δ = 105,120 blocks, twice NT's.
+const AQ2_BLOCK: &str = "wsh(multi(2,@0,@3))\nepochs\ndelta-blocks 105120\nanchor-height 1000000";
+
+/// A tip 1,000 blocks before epoch 0's deadline (testnet: the tip check only
+/// warns).
+pub(crate) const H: &str = "1259000";
+pub(crate) const T: &str = "2055400000";
+
+/// The first printed `` `mr current …` `` command of `text`, as argv
+/// without `mr`, `L` replaced by `lead`, split as a shell splits it: a
+/// double-quoted value (`--card "mr1… mr1…"`, a card of two or more
+/// strings) is one word.
+pub(crate) fn printed_current(text: &str, lead: &str) -> Vec<String> {
+    let at = text
+        .find("`mr current ")
+        .unwrap_or_else(|| panic!("no printed `mr current` command in:\n{text}"));
+    let cmd = text[at..].split('`').nth(1).expect("a command");
+    let mut words: Vec<String> = Vec::new();
+    let mut cur = String::new();
+    let mut quoted = false;
+    let mut have = false;
+    for ch in cmd.chars() {
+        if ch == '"' {
+            quoted = !quoted;
+            have = true;
+        } else if ch.is_whitespace() && !quoted {
+            if have {
+                words.push(std::mem::take(&mut cur));
+                have = false;
+            }
+        } else {
+            cur.push(ch);
+            have = true;
+        }
+    }
+    if have {
+        words.push(cur);
+    }
+    words
+        .into_iter()
+        .skip(1)
+        .map(|w| if w == "L" { lead.to_owned() } else { w })
+        .collect()
+}
+
+/// The `slot <slot>: epoch` answer line of a `current` run.
+pub(crate) fn answer(o: &std::process::Output, slot: usize) -> String {
+    out(o)
+        .lines()
+        .find(|l| l.contains(&format!("slot {slot}: epoch")))
+        .unwrap_or_else(|| panic!("no slot {slot} answer:\n{}", all(o)))
+        .to_owned()
+}
+
+/// `address` on the set (positional NTD, `--card` AQD) at epoch 0, slot 0,
+/// index 0, at the tip [`H`]/[`T`].
+fn address_on_set(ntd: &Made, aqd: &Made) -> std::process::Output {
+    let c = Cmd::new("address")
+        .card(ntd)
+        .net()
+        .flag_card(aqd)
+        .with(&["--epoch", "0", "--slot", "0", "--index", "0"])
+        .with(&["--height", H, "--time", T])
+        .seeds(&[words('B', 0), words('C', 1), words('F', 2)]);
+    run(&c.0)
+}
+
+/// `address`'s deadline refusal on the set (positional NTD, `--card` AQD)
+/// prints a `mr current` command that, run as printed, answers as the run
+/// with AQD given does.
+#[test]
+fn current_chain_address_command_answers_as_the_set() {
+    let ntd = create(&with_shapes(nt_args(&[]), &[NTD_BLOCK, NT_BLOCKS[1]]));
+    let aqd = create(&with_shapes(a_args(&ntd, &[]), &[AQ_BLOCK]));
+    let o = address_on_set(&ntd, &aqd);
+    exit(&o, 1);
+    let e = err(&o);
+    holds(&e, "take its epoch from `mr current ");
+    let argv = printed_current(&e, "30y");
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with_card = argv.clone();
+    with_card.extend(["--card".to_owned(), aqd.value()]);
+    let set = mr(&with_card);
+    exit(&set, 0);
+    assert_eq!(
+        answer(&printed, 0),
+        answer(&set, 0),
+        "the printed `mr current` command does not answer as the set does:\n{e}"
+    );
+}
+
+/// `create --addendum-to`'s "choose your receiving epoch with `mr current
+/// MR1_CARD …`" line: with MR1_CARD the new card and the placeholders
+/// filled, it answers as the run with the parent given does.
+#[test]
+fn current_chain_create_addendum_command_answers_as_the_set() {
+    let nt = nt();
+    // An addendum whose Δ is twice NT's: its own e_hi is below NT's, so the
+    // set-wide e_hi is above the addendum's own.
+    let aq = create(&with_shapes(a_args(&nt, &[]), &[AQ2_BLOCK]));
+    let line = aq
+        .stdout
+        .lines()
+        .find(|l| l.contains("choose your receiving epoch with `mr current "))
+        .unwrap_or_else(|| panic!("no choose line:\n{}", aq.stdout))
+        .to_owned();
+    let tip = tip();
+    let mut argv: Vec<String> = Vec::new();
+    for w in printed_current(&line, "30y") {
+        match w.as_str() {
+            "MR1_CARD" => argv.extend(aq.strings.iter().cloned()),
+            "HEIGHT" => argv.push(tip[1].clone()),
+            "TIME" => argv.push(tip[3].clone()),
+            "LEAD" => argv.push("30y".to_owned()),
+            _ => argv.push(w),
+        }
+    }
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with_card = argv.clone();
+    with_card.extend(["--card".to_owned(), nt.value()]);
+    let set = mr(&with_card);
+    exit(&set, 0);
+    assert_eq!(
+        answer(&printed, 0),
+        answer(&set, 0),
+        "create's printed `mr current` command does not answer as the set does:\n{line}"
+    );
+}
+
+/// `address --shape 0 --epoch 0 --slot 1 --index 0` on the set (positional
+/// base with an open row, `--card` its addendum), at the fixture tip: its
+/// open refusal prints the qualifying rows' `mr current` commands.
+fn address_open_row_on_set(base: &Made, add: &Made) -> std::process::Output {
+    let c = Cmd::new("address")
+        .card(base)
+        .net()
+        .flag_card(add)
+        .with(&[
+            "--shape", "0", "--epoch", "0", "--slot", "1", "--index", "0",
+        ])
+        .tip()
+        .seeds(&[words('B', 0), words('C', 1), words('F', 2)]);
+    run(&c.0)
+}
+
+/// `address`'s open refusal on the set (positional base with an open row,
+/// `--card` its addendum) at slot 1: the first qualifying row's `mr current`
+/// command, run as printed, answers as that command with the addendum added.
+#[test]
+fn current_chain_address_open_row_command_answers_as_the_set() {
+    let rows = crate::root_fixtures::write_shapes_file("add-wait:5000 open\nadd-wait:5000 keep\n");
+    let b0 = format!(
+        "template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),after(1260000))))\nslots {rows}\ndelta-blocks 52560"
+    );
+    let mut args = with_shapes(nt_args(&[]), &[b0.as_str(), NT_BLOCKS[1]]);
+    args.extend(s(&["--open-slot", "--reorder-slot", "--lockup-slot"]));
+    let base = create(&args);
+    let add = create(&with_shapes(a_args(&base, &[]), &[AQ_BLOCK]));
+    let o = address_open_row_on_set(&base, &add);
+    exit(&o, 1);
+    let t = all(&o);
+    let line = t
+        .lines()
+        .find(|l| l.contains("`mr current ") && l.contains("--lead L --slot"))
+        .unwrap_or_else(|| panic!("no row command in:\n{t}"))
+        .to_owned();
+    let argv = printed_current(&line, "30y");
+    let slot: usize = argv
+        .iter()
+        .position(|w| w == "--slot")
+        .and_then(|i| argv.get(i + 1))
+        .and_then(|v| v.parse().ok())
+        .expect("a slot");
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with_card = argv.clone();
+    with_card.extend(["--card".to_owned(), add.value()]);
+    let set = mr(&with_card);
+    exit(&set, 0);
+    assert_eq!(answer(&printed, slot), answer(&set, slot), "{line}");
+}
+
+/// `member` on the deadline fixture NTD (shape 0, epoch 0, slot 0) at the
+/// tip [`H`]/[`T`], with `extra` flags: its deadline refusal prints a `mr
+/// current` command.
+fn member_with_flags(ntd: &Made, extra: &[&str]) -> std::process::Output {
+    let c = Cmd::new("member")
+        .card(ntd)
+        .net()
+        .with(&["--epoch", "0", "--slot", "0"])
+        .with(&["--height", H, "--time", T])
+        .with(extra)
+        .seeds(&[words('B', 0), words('C', 1), words('F', 2)]);
+    run(&c.0)
+}
+
+/// `member`'s deadline refusal prints the run's `--min-lead` in its `mr
+/// current` command when it is not the default, and none when it is.
+#[test]
+fn current_chain_member_min_lead_printed_as_given() {
+    let ntd = create(&with_shapes(nt_args(&[]), &[NTD_BLOCK, NT_BLOCKS[1]]));
+    for (extra, want) in [(&["--min-lead", "7"][..], true), (&[][..], false)] {
+        let o = member_with_flags(&ntd, extra);
+        exit(&o, 1);
+        let e = err(&o);
+        let line = e
+            .lines()
+            .find(|l| l.contains("take its epoch from `mr current "))
+            .unwrap_or_else(|| panic!("no line:\n{e}"))
+            .to_owned();
+        let argv = printed_current(&line, "30y");
+        assert_eq!(argv.iter().any(|w| w == "--min-lead"), want, "{line}");
+        if want {
+            let at = argv.iter().position(|w| w == "--min-lead").unwrap();
+            assert_eq!(argv[at + 1], "7", "{line}");
+        }
+    }
+}
+
+/// `create --supersedes --room` (a new set): the receiving-epoch line
+/// carries no `--card` (spec §6: only `create --addendum-to` does).
+#[test]
+fn current_chain_create_successor_line_has_no_card() {
+    let n = nt();
+    let s_ = create(&s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &[]));
+    let line = s_
+        .stdout
+        .lines()
+        .find(|l| l.contains("choose your receiving epoch with `mr current "));
+    if let Some(line) = line {
+        assert!(!line.contains("--card"), "{line}");
+    } else {
+        panic!("no choose line:\n{}", s_.stdout);
+    }
+}
+
+/// `export` of A, with its parent N and a card of another set: A's spend
+/// line carries N only.
+#[test]
+fn current_chain_export_spend_line_carries_only_its_set() {
+    let n = n();
+    let a_ = a(&n);
+    let other = np();
+    let o = Cmd::new("export")
+        .card(&a_)
+        .net()
+        .flag_card(&n)
+        .flag_card(&other)
+        .seeds(&[words('B', 0), words('G', 3)])
+        .keys(&[n.plate(1), n.plate(2)])
+        .tip()
+        .go();
+    exit(&o, 0);
+    let ls = lines(&out(&o));
+    let mut seen = false;
+    for (i, l) in ls.iter().enumerate() {
+        if l.starts_with(&format!("spend line of [card {}", &a_.digest[..8])) {
+            holds(&ls[i + 1], &format!("--card \"{}\"", n.value()));
+            assert!(!ls[i + 1].contains(&other.value()), "{}", ls[i + 1]);
+            seen = true;
+        }
+    }
+    assert!(seen, "{}", out(&o));
+}
+
+/// `create --addendum-to A1 --card N` (N, A1, A2 of one set): A2's
+/// receiving-epoch line carries `--card` for N and for A1 (the
+/// `--addendum-to` card's set peers), so, run as printed, it answers as the
+/// run with every card given does.
+#[test]
+fn current_chain_create_addendum_line_carries_the_set_peers() {
+    let blocks = [
+        "template wsh(multi(2,@0,@1,@2))\nslots none\nepochs\ndelta-blocks 105120\nanchor-height 1000000",
+        NT_BLOCKS[1],
+    ];
+    let nt = create(&with_shapes(nt_args(&[]), &blocks));
+    let a1 = create(&with_shapes(
+        a_args(&nt, &[]),
+        &["wsh(multi(2,@0,@3))\nepochs\ndelta-blocks 52560\nanchor-height 1000000"],
+    ));
+    let a2 = create(&with_shapes(
+        a2_args(&nt, &a1, &[]),
+        &["wsh(multi(2,@1,@3))\nepochs\ndelta-blocks 105120\nanchor-height 1000000"],
+    ));
+    let line = a2
+        .stdout
+        .lines()
+        .find(|l| l.contains("choose your receiving epoch with `mr current "))
+        .unwrap_or_else(|| panic!("no choose line:\n{}", a2.stdout))
+        .to_owned();
+    let tip = tip();
+    let mut argv: Vec<String> = Vec::new();
+    for w in printed_current(&line, "30y") {
+        match w.as_str() {
+            "MR1_CARD" => argv.extend(a2.strings.iter().cloned()),
+            "HEIGHT" => argv.push(tip[1].clone()),
+            "TIME" => argv.push(tip[3].clone()),
+            "LEAD" => argv.push("30y".to_owned()),
+            _ => argv.push(w),
+        }
+    }
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with = argv.clone();
+    with.truncate(
+        argv.iter()
+            .position(|w| w == "--card")
+            .unwrap_or(argv.len()),
+    );
+    with.extend([
+        "--card".to_owned(),
+        nt.value(),
+        "--card".to_owned(),
+        a1.value(),
+    ]);
+    let set = mr(&with);
+    exit(&set, 0);
+    assert_eq!(answer(&printed, 0), answer(&set, 0), "{line}");
+}
diff --git a/crates/mr-cli/tests/current_chain_current.rs b/crates/mr-cli/tests/current_chain_current.rs
new file mode 100644
index 00000000..1a367ac2
--- /dev/null
+++ b/crates/mr-cli/tests/current_chain_current.rs
@@ -0,0 +1,153 @@
+//! FIX xr current chain (`design/FIX_xr_current_chain.md`; xhigh review
+//! s6 I-3 + s5 I-1): on a set with an addendum among the cards given, the
+//! `mr current` commands `current` prints for an open row's qualifying rows,
+//! and the one `member`'s deadline refusal prints, carry `--card` with each
+//! other card of that set given (spec §5d *`export` on a chain*), so, run as
+//! printed, they answer at the set-wide e_hi the run itself read (spec §7
+//! *Recovery*).
+
+use crate::current_chain_address::{H, NTD_BLOCK, T, answer, printed_current};
+use crate::fj1_common::*;
+
+/// `current --shape 0 --slot 1 --lead 30d` on the base card with `add` as
+/// `--card`, at the fixture tip.
+fn current_on_set(base: &Made, add: &Made) -> std::process::Output {
+    let c = Cmd::new("current")
+        .card(base)
+        .net()
+        .flag_card(add)
+        .with(&["--shape", "0", "--slot", "1", "--lead", "30d"])
+        .tip();
+    run(&c.0)
+}
+
+/// `member` on the set (positional NTD, `--card` AQD) at epoch 0, slot 0,
+/// at the tip [`H`]/[`T`].
+fn member_on_set(ntd: &Made, aqd: &Made) -> std::process::Output {
+    let c = Cmd::new("member")
+        .card(ntd)
+        .net()
+        .flag_card(aqd)
+        .with(&["--epoch", "0", "--slot", "0"])
+        .with(&["--height", H, "--time", T])
+        .seeds(&[words('B', 0), words('C', 1), words('F', 2)]);
+    run(&c.0)
+}
+
+/// `current --shape 0 --slot 1 --lead 30d --min-lead 36h` on the base card
+/// alone, at height 1,259,800: 200 blocks before epoch 0's deadline, more
+/// than a day's lead (160 blocks at 540 s), less than 36 hours' (240).
+fn current_min_lead_36h(base: &Made) -> std::process::Output {
+    let c = Cmd::new("current")
+        .card(base)
+        .net()
+        .with(&["--shape", "0", "--slot", "1", "--lead", "30d"])
+        .with(&["--min-lead", "36h"])
+        .with(&["--height", "1259800", "--time", "2055880000"]);
+    run(&c.0)
+}
+
+/// `current` on the set (positional base with an open row, `--card` its
+/// addendum), asked for the open row: the first qualifying row's `mr
+/// current` command, run as printed, answers as the run with the addendum
+/// given does.
+#[test]
+fn current_chain_current_row_command_answers_as_the_set() {
+    let rows = crate::root_fixtures::write_shapes_file("add-wait:5000 open\nadd-wait:5000 keep\n");
+    let b0 = format!(
+        "template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),after(1260000))))\nslots {rows}\ndelta-blocks 52560"
+    );
+    let mut args = with_shapes(nt_args(&[]), &[b0.as_str(), NT_BLOCKS[1]]);
+    args.extend(s(&["--open-slot", "--reorder-slot", "--lockup-slot"]));
+    let base = create(&args);
+    let add = create(&with_shapes(a_args(&base, &[]), &[AQ_BLOCK]));
+    let o = current_on_set(&base, &add);
+    exit(&o, 0);
+    let t = all(&o);
+    let line = t
+        .lines()
+        .find(|l| l.contains("`mr current ") && l.contains("--lead L --slot"))
+        .unwrap_or_else(|| panic!("no row command in:\n{t}"))
+        .to_owned();
+    let argv = printed_current(&line, "30y");
+    let slot: usize = argv
+        .iter()
+        .position(|w| w == "--slot")
+        .and_then(|i| argv.get(i + 1))
+        .and_then(|v| v.parse().ok())
+        .expect("a slot");
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with_card = argv.clone();
+    with_card.extend(["--card".to_owned(), add.value()]);
+    let set = mr(&with_card);
+    exit(&set, 0);
+    assert_eq!(answer(&printed, slot), answer(&set, slot), "{line}");
+}
+
+/// `member`'s deadline refusal on the set (positional NTD, `--card` AQD):
+/// "to hand out a member of this slot, take its epoch from `mr current …`",
+/// run as printed, answers as the run with AQD given does.
+#[test]
+fn current_chain_member_deadline_command_answers_as_the_set() {
+    let ntd = create(&with_shapes(nt_args(&[]), &[NTD_BLOCK, NT_BLOCKS[1]]));
+    let aqd = create(&with_shapes(a_args(&ntd, &[]), &[AQ_BLOCK]));
+    let o = member_on_set(&ntd, &aqd);
+    exit(&o, 1);
+    let e = err(&o);
+    let line = e
+        .lines()
+        .find(|l| l.contains("take its epoch from `mr current "))
+        .unwrap_or_else(|| panic!("no `mr current` line in:\n{e}"))
+        .to_owned();
+    let argv = printed_current(&line, "30y");
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut with_card = argv.clone();
+    with_card.extend(["--card".to_owned(), aqd.value()]);
+    let set = mr(&with_card);
+    exit(&set, 0);
+    assert_eq!(answer(&printed, 0), answer(&set, 0), "{line}");
+}
+
+/// `current --min-lead 36h` on a card with an open row (xhigh review s6
+/// M-2): the qualifying row's `mr current` command carries `--min-lead` as
+/// given, so, run as printed with a lead below it (`1d`), it answers as the
+/// run's own floor does (epoch 1 here, where `--min-lead 1` answered epoch
+/// 0, a lead of one day): `current` never offers a lead below `--min-lead`.
+#[test]
+fn current_chain_current_row_command_keeps_min_lead() {
+    let rows = crate::root_fixtures::write_shapes_file("add-wait:5000 open\nadd-wait:5000 keep\n");
+    let b0 = format!(
+        "template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),after(1260000))))\nslots {rows}\ndelta-blocks 52560"
+    );
+    let mut args = with_shapes(nt_args(&[]), &[b0.as_str(), NT_BLOCKS[1]]);
+    args.extend(s(&["--open-slot", "--reorder-slot", "--lockup-slot"]));
+    let base = create(&args);
+    let o = current_min_lead_36h(&base);
+    exit(&o, 0);
+    let t = all(&o);
+    let line = t
+        .lines()
+        .find(|l| l.contains("`mr current ") && l.contains("--lead L --slot"))
+        .unwrap_or_else(|| panic!("no row command in:\n{t}"))
+        .to_owned();
+    let argv = printed_current(&line, "1d");
+    let slot: usize = argv
+        .iter()
+        .position(|w| w == "--slot")
+        .and_then(|i| argv.get(i + 1))
+        .and_then(|v| v.parse().ok())
+        .expect("a slot");
+    let printed = mr(&argv);
+    exit(&printed, 0);
+    let mut floor = argv.clone();
+    let at = floor
+        .iter()
+        .position(|w| w == "--min-lead")
+        .unwrap_or_else(|| panic!("no --min-lead in {line}"));
+    floor[at + 1] = "36h".to_owned();
+    let with_floor = mr(&floor);
+    exit(&with_floor, 0);
+    assert_eq!(answer(&printed, slot), answer(&with_floor, slot), "{line}");
+}
```

## 5. RED rows

Each command is run from the repository root at the base with section 4 applied and section 3
not; it fails for the stated reason. With section 3 applied, each passes ("1 test run: 1
passed"). Results pasted from the gate's run (section 10).

### R1 `current_chain_address_command_answers_as_the_set`

`address` on NTD with AQD as `--card`, tip 1,259,000: the deadline refusal's printed `mr current`
command, `L` = `30y`, run as printed, against the same command plus `--card` AQD. RED: the
printed command answers at NTD's own e_hi.

<!-- gate:red R1 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_command_answers_as_the_set$/)'
```
<!-- gate:expect R1 -->
```text
  left: "shape 0: slot 0: epoch 23"
 right: "shape 0: slot 0: epoch 34"
```

### R2 `current_chain_create_addendum_command_answers_as_the_set`

`create --addendum-to` NT with AQ2 (Δ 105,120): the receiving-epoch line with `MR1_CARD` the new
card, `HEIGHT`/`TIME` the fixture tip, `LEAD` = `30y`, run as printed, against the same plus
`--card` NT. RED: the printed command answers at the addendum's own e_hi.

<!-- gate:red R2 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_create_addendum_command_answers_as_the_set$/)'
```
<!-- gate:expect R2 -->
```text
  left: "slot 0: epoch 12"
 right: "slot 0: epoch 17"
```

### R3 `current_chain_member_deadline_command_answers_as_the_set`

`member` on NTD with AQD as `--card`, tip 1,259,000: as R1, on `member`'s line.

<!-- gate:red R3 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_member_deadline_command_answers_as_the_set$/)'
```
<!-- gate:expect R3 -->
```text
  left: "shape 0: slot 0: epoch 23"
 right: "shape 0: slot 0: epoch 34"
```

### R4 `current_chain_current_row_command_answers_as_the_set`

`current --slot 1 --lead 30d` on the base card (rows `add-wait:5000 open`, `add-wait:5000 keep`)
with its addendum as `--card`: row 2's printed command, `L` = `30y`, run as printed, against the
same plus `--card` the addendum.

<!-- gate:red R4 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_answers_as_the_set$/)'
```
<!-- gate:expect R4 -->
```text
  left: "shape 0: slot 2: epoch 18"
 right: "shape 0: slot 2: epoch 29"
```

### R5 `current_chain_current_row_command_keeps_min_lead`

`current --slot 1 --lead 30d --min-lead 36h` on R4's base card alone, tip 1,259,800 (200 blocks
before epoch 0's deadline: more than a day at 540 s a block, less than 36 hours): row 2's printed
command run with `L` = `1d`, against the same with `--min-lead 36h`. RED: the printed `--min-lead
1` lets a one-day lead through.

<!-- gate:red R5 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_keeps_min_lead$/)'
```
<!-- gate:expect R5 -->
```text
  left: "shape 0: slot 2: epoch 0"
 right: "shape 0: slot 2: epoch 1"
```

### R6 `current_chain_address_open_row_command_answers_as_the_set`

`address --shape 0 --epoch 0 --slot 1 --index 0` on R4's base card (rows `add-wait:5000 open`,
`add-wait:5000 keep`; `--open-slot --reorder-slot --lockup-slot`) with its addendum as `--card`,
the fixture tip, `--seeds` B, C, F, exit 1: the first qualifying row's printed command, `L` =
`30y`, run as printed, against the same plus `--card` the addendum. RED: the printed command
answers at the base's own e_hi. (A build that leaves `chain: &[]` at `address.rs`'s open-row
site passes R1-R5 and fails only here: review r1 M-1.)

<!-- gate:red R6 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_open_row_command_answers_as_the_set$/)'
```
<!-- gate:expect R6 -->
```text
  left: "shape 0: slot 2: epoch 18"
 right: "shape 0: slot 2: epoch 29"
```

### Rows added by the whole-diff s2 fold (R7 to R10)

Slice 2 of the whole-diff review (`agent-reports/whole-diff-xr-current-chain-s2.md`, I-1 to I-4)
found four lines of the code delta that rows R1 to R6 leave unpinned (each was a mutation-gate
survivor or a plant that passes). The four rows below are in `current_chain_address.rs`
(section 4). Only R10 is RED at the base, because only the code delta (3.8) makes `create
--addendum-to` print the set's peers at all; R7 to R9 pin a rule that the base and the delta
both hold, so they are GREEN at the base and at the head and have no RED row; each was shown to
fail under the mutant it kills (table below, and the fold's report).

| Row | Test | Kills | Fails as |
|---|---|---|---|
| R7 | `current_chain_member_min_lead_printed_as_given` | `member.rs:245:42` `!=` to `==` (I-2) | `member --min-lead 7`'s printed line has no `--min-lead` (`left: false`, `right: true`) |
| R8 | `current_chain_create_successor_line_has_no_card` | `create.rs:2490:21` guard to `true` (I-4) | a `--supersedes` successor's line ends with its predecessor's `--card` |
| R9 | `current_chain_export_spend_line_carries_only_its_set` | `chain.rs:1082:17` and `1083:17` `&&` to `\|\|` (I-3) | A's spend line carries the card of another set |
| R10 | `current_chain_create_addendum_line_carries_the_set_peers` | `create.rs:2493` `set_peers(&given, 0)` deleted (I-1) | the printed command answers epoch 12, the full set epoch 17 |

<!-- gate:red R10 -->
```sh
cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_create_addendum_line_carries_the_set_peers$/)'
```
<!-- gate:expect R10 -->
```text
  left: "slot 0: epoch 12"
 right: "slot 0: epoch 17"
```

## 6. Tests that change

None. The whole suite of both crates (`cargo nextest run --locked --workspace -j 8
--no-fail-fast`) with sections 3 and 4 applied: "4559 tests run: 4559 passed, 34 skipped" (4555 before the whole-diff s2 fold added R7 to R10). No
existing row pins the one-card text on a set with an addendum, nor `current`'s `--min-lead`
printed in days. (`m11_address.rs`'s helper `current_command_main` pins the ending "--lead L
--slot 2`" on a card alone, which does not change.)

## 7. Spec sentence to row coverage map

| Spec sentence | Rows |
|---|---|
| S1 "So does every `mr current` command that `address`, `member` and `current` print" | R1 and R6 (`address`), R3 (`member`), R4 (`current`) |
| S1 "and the one `create --addendum-to` prints" | R2 |
| S2 "`--card` with each other card of that set given (§5d)" | R6 (`address`), R4 (`current`) |
| S3 "on `create --addendum-to` the command ends with `--card <strings>`" | R2 |
| S4 "each command's `--min-lead` being `current`'s own as given" | R5 |
| S1 "a spend line of a card whose set has an addendum among the cards given ends with `--card <strings>` for every other card of that set given" (a card of another set left out) | R9 |
| S1 / S3 "for every other card of the new card's set given (its `--addendum-to` card and each `--card` of that set)" | R10 (the `--addendum-to` card's set peers) |
| S3 "on `create --addendum-to` the command ends with `--card <strings>`" (and on no other `create`) | R8 (a `--supersedes` successor), R2 and R10 (`--addendum-to`) |
| S2 "then the run's `--min-lead` when it is not the default 30 days" (for `member`'s line) | R7 |
| §5d "each digest once", "in run order", "none unless an addendum" (the shared rule) | the existing `export` rows, unchanged and green (section 6), now run through `chain::set_peers` |

Not covered by a row: the position of the `--card` tail relative to `--min-lead` in the printed
command (the whole-diff s2 minor M-2). A card of another set among the cards given is
covered by R9 and a set of three cards by R10 (fold of the whole-diff s2).

## 8. TRACE rows (`design/TRACE_mr_v0_1.md`) and the runs list

A new section before "## Counts per phase", phase **XR4**, six rows. The Counts table is not
changed (as for W14S3 and W14S4, the last two sections). Line numbers are after section 2.

<!-- gate:old design/TRACE_mr_v0_1.md -->
```text
| S4-3 | L0 | (SPEC_w14s4_root.md S4-3 app root texts public) | spec row `w14s4_app_root_texts_public` (plan `design/PLAN_w14s4.md`): its command and checks as the spec or plan row prints them | O | W14S4 | w14s4_app_root_texts_public | |

## Counts per phase
```
<!-- gate:new design/TRACE_mr_v0_1.md -->
```text
| S4-3 | L0 | (SPEC_w14s4_root.md S4-3 app root texts public) | spec row `w14s4_app_root_texts_public` (plan `design/PLAN_w14s4.md`): its command and checks as the spec or plan row prints them | O | W14S4 | w14s4_app_root_texts_public | |

## FIX xr current chain: printed `mr current` commands carry the set's other cards

FIX `design/FIX_xr_current_chain.md` (xhigh review s5 I-1 + s6 I-3, s6 M-2; errata E78). Phase **XR4**; the rows are in `crates/mr-cli/tests/current_chain_address.rs` and `crates/mr-cli/tests/current_chain_current.rs`. One row per test; R1 to R6 and R10 run the printed command; R7 to R9 (added by the whole-diff s2 fold, each a survivor of the mutation gate) read the text of a printed line and run none.

| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §5d | L21885 | "So does every `mr current` command that" | `address` on NTD with AQD as `--card`, tip 1,259,000, exit 1: its "take its epoch from `mr current …`" command, `L` = `30y`, run as printed, exit 0, answers the same "slot 0: epoch" line as that command with `--card` AQD added (epoch 34) | O | XR4 | current_chain_address_command_answers_as_the_set | |
| §5d | L21886 | "and the one `create" | `create --addendum-to` NT (AQ2, Δ 105,120): its "choose your receiving epoch with `mr current MR1_CARD …`" line, placeholders filled (`LEAD` = `30y`), run as printed, exit 0, answers as that command with `--card` NT added (epoch 17) | O | XR4 | current_chain_create_addendum_command_answers_as_the_set | |
| §5d | L21886 | "`address`, `member` and `current` print" | `member` on NTD with AQD as `--card`, tip 1,259,000, exit 1: its "take its epoch from `mr current …`" command, run as printed, answers as that command with `--card` AQD added (epoch 34) | O | XR4 | current_chain_member_deadline_command_answers_as_the_set | |
| §7 address | L31771 | "with an addendum among the cards given, `--card` with each other card" | `current --slot 1 --lead 30d` on the base card (open row 1) with its addendum as `--card`: row 2's printed command, `L` = `30y`, run as printed, answers as that command with `--card` the addendum added (epoch 29) | O | XR4 | current_chain_current_row_command_answers_as_the_set | |
| §7 address | L31771 | "with an addendum among the cards given, `--card` with each other card" | `address --slot 1` on the base card (open row 1) with its addendum as `--card`, exit 1: the first qualifying row's printed command, `L` = `30y`, run as printed, answers as that command with `--card` the addendum added (epoch 29) | O | XR4 | current_chain_address_open_row_command_answers_as_the_set | |
| §7 current | L31959 | "each command's `--min-lead` being `current`'s own" | `current --slot 1 --lead 30d --min-lead 36h` on the base card alone, tip 1,259,800: row 2's printed command, run with `L` = `1d`, answers as that command with `--min-lead 36h` (epoch 1, not 0) | O | XR4 | current_chain_current_row_command_keeps_min_lead | |
| §7 address | L31767 | "then the run's `--min-lead` when it is not the default 30 days" | `member --epoch 0 --slot 0` on NTD, tip 1,259,000, exit 1, with `--min-lead 7` given: the refusal's "take its epoch from `mr current …`" line holds `--min-lead 7`; with the default `--min-lead` it holds none | O | XR4 | current_chain_member_min_lead_printed_as_given | |
| §6 | L25926 | "on `create --addendum-to` the command ends with `--card <strings>`" | `create --supersedes --room` of the epoched NT (a new set), `--no-other-addenda`: the "choose your receiving epoch with `mr current …`" line holds no `--card` | O | XR4 | current_chain_create_successor_line_has_no_card | |
| §5d | L21884 | "for every other card of that set given" | `export` of A with its parent N and NP, a card of another set, as `--card`, exit 0: A's spend line holds `--card` N and not NP | O | XR4 | current_chain_export_spend_line_carries_only_its_set | |
| §6 | L25927 | "for every other card of the new card's set given" | `create --addendum-to` A1 `--card` N (N, A1, A2 of one set): A2's "choose your receiving epoch with `mr current MR1_CARD …`" line, placeholders filled (`LEAD` = `30y`), run as printed, exit 0, answers as that command with `--card` N and A1 added (epoch 17, not 12) | O | XR4 | current_chain_create_addendum_line_carries_the_set_peers | |

## Counts per phase
```

`scripts/trace-runs-rows.txt` lists each row "printed" (each test runs the printed command), at
the end of the file:

<!-- gate:old scripts/trace-runs-rows.txt -->
```text
["w14s3_child_no_card_every_letter", "printed"]
```
<!-- gate:new scripts/trace-runs-rows.txt -->
```text
["w14s3_child_no_card_every_letter", "printed"]
["current_chain_address_command_answers_as_the_set", "printed"]
["current_chain_create_addendum_command_answers_as_the_set", "printed"]
["current_chain_member_deadline_command_answers_as_the_set", "printed"]
["current_chain_current_row_command_answers_as_the_set", "printed"]
["current_chain_address_open_row_command_answers_as_the_set", "printed"]
["current_chain_current_row_command_keeps_min_lead", "printed"]
["current_chain_member_min_lead_printed_as_given", "not printed"]
["current_chain_create_successor_line_has_no_card", "not printed"]
["current_chain_create_addendum_line_carries_the_set_peers", "printed"]
```

## 9. Toolkit manual delta (`docs/manual/src/40-cli-reference/45-mr.md` at `3982c148`; not edited here)

Owed in lockstep (printed text changes): a toolkit PR with these four edits merges first, then the
mr build bumps `ci/toolkit-manual.rev` to toolkit master (CLAUDE.md "Process gates"). L2435's
`row 2: mr current …` example is on a card alone and stays as it is.

M1, `address`'s qualifying rows, L2433-2436 [P-1]:

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
`--min-lead` when it is not the default 30 days, and `--accept-tip` when
you gave it, so `mr current` answers at the same minimum lead and tip
check: ``row 2: `mr current mr1… --network testnet --height 1000000
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
`--min-lead` when it is not the default 30 days, and `--accept-tip` when
you gave it, so `mr current` answers at the same minimum lead and tip
check; and last, on a set with an addendum among the cards you gave,
`--card` with each other card of that set you gave, so `mr current`
answers over the same set: ``row 2: `mr current mr1… --network testnet --height 1000000
```

M2, the deadline refusal's line, L2459-2460 (the report's text):

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
--slot S` `` (with `--min-lead` and `--accept-tip` when given).
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
--slot S` `` (with `--min-lead` and `--accept-tip` when given, and `--card` with each other card of the set given, on a set with an addendum).
```

M3, `current`'s open row, L2556-2557 (item 2):

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
funds off slot 0``, ``rows that qualify: N`` and each row's `mr current …`
command), none when the open row locks no path that is open at slot 0.
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
funds off slot 0``, ``rows that qualify: N`` and each row's `mr current …`
command, with your `--min-lead` as you gave it, `36h` staying `36h`),
none when the open row locks no path that is open at slot 0.
```

M4, `create`'s receiving-epoch line, L3123-3124:

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
word in every shell, where `<mr1>` would read a file) and the run's
`--network`, so it runs as printed once its placeholders are filled in.
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
word in every shell, where `<mr1>` would read a file) and the run's
`--network`, so it runs as printed once its placeholders are filled in.
On `create --addendum-to` the receiving-epoch line also ends with
`--card` and each other card of the new card's set you gave (the
`--addendum-to` card and any `--card` of that set), so `mr current`
answers over the whole set.
```

## 10. Gate

`bash scripts/xr-current-chain-fix-gate.sh` (stages `text`, `red`, `green`; `suite` and
`self-test` by name). It extracts the marked blocks of this document, checks every old text at
the base (the manual's at `3982c148`), applies section 4 in a scratch worktree at the base and
runs R1-R6 and R10 as printed (each must fail and print its expected lines; R7 to R9 are GREEN at the base, section 5), applies section 3 and the mr
text deltas and runs them again (each must pass), then runs `trace-quote-check.py` and
`trace-runs-check.py`; `suite` runs the whole workspace, `cargo fmt --check` and clippy and
checks the failing set is section 6's list; `self-test` shows the gate red on a broken row. What
it does not cover is in the script's header (the manual edit itself, option B of P-1, the doc,
Windows, macOS, regtest and mutation jobs, the review). The build's own gate is the full CI.

The run on this document (`GATE_DIR=/scratch/cache/wt-xr4-gate`):

```text
$ bash scripts/xr-current-chain-fix-gate.sh
== text: every old text once at the base, the manual's at MANUAL_REV
text: PASS
== red: tests blocks applied at FIX_BASE, each RED row run as printed
-- red R1: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_command_answers_as_the_set$/)'
         left: "shape 0: slot 0: epoch 23"
        right: "shape 0: slot 0: epoch 34"
-- red R2: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_create_addendum_command_answers_as_the_set$/)'
         left: "slot 0: epoch 12"
        right: "slot 0: epoch 17"
-- red R3: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_member_deadline_command_answers_as_the_set$/)'
         left: "shape 0: slot 0: epoch 23"
        right: "shape 0: slot 0: epoch 34"
-- red R4: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_answers_as_the_set$/)'
         left: "shape 0: slot 2: epoch 18"
        right: "shape 0: slot 2: epoch 29"
-- red R5: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_keeps_min_lead$/)'
         left: "shape 0: slot 2: epoch 0"
        right: "shape 0: slot 2: epoch 1"
-- red R6: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_open_row_command_answers_as_the_set$/)'
         left: "shape 0: slot 2: epoch 18"
        right: "shape 0: slot 2: epoch 29"
red: PASS (every row RED for its stated reason)
== green: code blocks and mr text deltas applied, each row run again
-- green R1: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_command_answers_as_the_set$/)'
           PASS [   0.323s] (1/1) mr-cli::cli_tests current_chain_address::current_chain_address_command_answers_as_the_set
-- green R2: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_create_addendum_command_answers_as_the_set$/)'
           PASS [   0.235s] (1/1) mr-cli::cli_tests current_chain_address::current_chain_create_addendum_command_answers_as_the_set
-- green R3: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_member_deadline_command_answers_as_the_set$/)'
           PASS [   0.296s] (1/1) mr-cli::cli_tests current_chain_current::current_chain_member_deadline_command_answers_as_the_set
-- green R4: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_answers_as_the_set$/)'
           PASS [   0.353s] (1/1) mr-cli::cli_tests current_chain_current::current_chain_current_row_command_answers_as_the_set
-- green R5: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_current_row_command_keeps_min_lead$/)'
           PASS [   0.174s] (1/1) mr-cli::cli_tests current_chain_current::current_chain_current_row_command_keeps_min_lead
-- green R6: cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)current_chain_address_open_row_command_answers_as_the_set$/)'
           PASS [   0.241s] (1/1) mr-cli::cli_tests current_chain_address::current_chain_address_open_row_command_answers_as_the_set
4456 rows with a Quote column: 3801 quote spec text, 655 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
851 printed-command rows (listed "printed"): 221 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 62 rows listed "not printed"; 0 stale rows entries; advisory check: 887 rows flagged (144 by their quote, 267 by a run note, 471 by a hint, 550 by their test), 0 not listed; 0 unparsed
green: PASS

$ bash scripts/xr-current-chain-fix-gate.sh suite   (run on the same blocks; the TRACE Line cells were corrected after it, which no check reads)
== suite: full workspace on the applied tree
     Summary [ 225.114s] 4555 tests run: 4555 passed, 34 skipped
failing: 0, listed: 0
suite: PASS

$ bash scripts/xr-current-chain-fix-gate.sh self-test
== self-test: a broken expected line must turn red stage FAIL
FAIL R1: missing: THIS LINE IS NOT PRINTED   left: "shape 0: slot 0: epoch 23"
self-test: PASS (the gate went red on the broken row)
```

## 11. FOLLOWUPS edits (`design/FOLLOWUPS.md`, appended at the end)

<!-- gate:old design/FOLLOWUPS.md -->
```text
- **Companion:** mnemonic-toolkit design/FOLLOWUPS.md::vendor-freshness-shared
```
<!-- gate:new design/FOLLOWUPS.md -->
```text
- **Companion:** mnemonic-toolkit design/FOLLOWUPS.md::vendor-freshness-shared

### `xr-current-chain-fix`

- **Status:** `owed-to-build`
- **Owning phase:** XR4 (`design/FIX_xr_current_chain.md`)
- **Source:** coordinator `agent-reports/xr-grade-mr.md` FIX-xr-4 (xhigh review s5 I-1 + s6 I-3, Important; s6 M-2, Important by its row R5)
- **Tier:** mr (code, spec, TRACE) and toolkit (manual)
- **Owed:** the FIX's sections 2 to 4, 8 and 11 in one build PR (RED R1-R6 first, then GREEN); the toolkit PR with section 9's edits merged first and `ci/toolkit-manual.rev` bumped to toolkit master; refugium-wallet's mr-codec pin bump needs no rw code change for `CardCall` (no rw use of it at rw `940fe33`). Closed by the build's GREEN commit.
```

## 12. Points not decided here (STOPs)

- **P-1, the place of the `--card` values in the printed command.** Ruling (a) adds to §5d "So
  does every `mr current` command …", after a sentence saying a spend line "ends with `--card
  <strings>`": the `--card` values last, as both executed patches print them and as `export`
  does. Ruling (b) inserts "then, on a set with an addendum among the cards given, `--card` with
  each other card of that set given (§5d)," right after "this card's strings (…)," in a sentence
  that ends "in `mr current`'s synopsis order", whose synopsis is `mr current <mr1> [--card <mr1>
  …] --height H …`: the `--card` values right after the card's strings. The two rulings conflict.
  - **Option A (this document's blocks; the gate runs it):** last, after `--accept-tip`. S1 as
    ruled; S2 moves (b)'s clause to the end of the list and says "in `mr current`'s synopsis
    order but for the `--card` values, which come last". Code as section 3.
  - **Option B:** after the card's strings and `--shape k`, before `--network`. S2 takes (b)'s
    insertion where (b) puts it and its synopsis quote becomes "`mr current <strings>[ --card
    <strings> …] --network <net> …`"; S1's "So does" no longer holds for `mr current` (its
    `--card` values do not end it) and needs new words; S3 and M1-M4 move the clause the same
    way; `current_command` puts the `--card` values after `--shape` and `policy::guards` after
    `MR1_CARD`'s `--shape`; section 1's after-lines change. The rows R1-R4 pass either way
    (they compare answers).
- Wordings this document wrote where the report gives none (the report gives S1, S2's clause and
  M2): S2's "but for the `--card` values, which come last" (option A only), S3, S4, S5 (E78), M1,
  M3 and M4. The coordinator confirms them or rules others.
- E78 is the next free errata number at the base; a sibling FIX of this stream that lands first
  takes it, and this one renumbers.

## 13. Not in this FIX

- `upgrade`'s sweep line "(1) `mr current {on} {at} --lead … --slot 0 --min-lead …`"
  (`create/uprun.rs:814`): an `upgrade` card has no addendum, so no other card applies.
- `export`'s spend lines: unchanged in behaviour; only their peer-picking moves into
  `chain::set_peers`.
- The other FIX-xr items (FIX-xr-1, -2, -3, -5) and the refugium-wallet pin bump.
