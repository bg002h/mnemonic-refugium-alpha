# FIX: a bad `--held` value is named by its position, never quoted (`lost-or-stolen`, spec section 5f step 2; report FIX mr-10)

Track: small-fix. Base: mr PR 172's head `499b6fff1a7393a79e9d8c70019cbfb03163fe62` (it changes the same
`--held` code and spec section 5f, and lands first). Branch of the build: from the base, named by the
coordinator. Source: coordinator `briefs/xr-followups-mr-entries.md` entry `xr-s6-m4-held-value-echo`;
`agent-reports/xr-grade-mr.md` section 5 question 1 (the owner's ruling of 2026-11-11, yes);
`agent-reports/xr-2026-11-11-s6-mr-cli.md` M-4 and OQ-1. Reproduction on the base:
`bash /scratch/cache/xr-s6/tools/held-echo.sh` (BIP-93 test vector 1 after `--held`: the string
reaches stderr). The builder decides nothing: every text, order and exit code is below. Points that
only the coordinator can settle are marked **P-n (proposed)** and gathered in section 9; the
builder builds the proposed text unless the coordinator answers otherwise.

Build order: section 3's tests first (blocks `H-tests`, `H-update`), the section 4 RED run on the
base code, then the code (block `H-code`), the spec (`H-spec`), the TRACE rows (`H-trace`), the
master wording list (`H-wording`), the FOLLOWUPS edit (`H-followups`), then
`bash scripts/xr-held-value-position-fix-gate.sh apply red green suite`.

## 1. The item and what the holder sees

`mr lost-or-stolen` takes `--held` values up to the next flag. A value that is neither `none` nor a
list of `@<i>` is refused (usage, exit 2) with the value quoted in the line. The value may be a
secret the holder meant for another flag: an ms1 string, or a seed word. The ruling: name such a
value by its position, "`--held` value <k> (not echoed)", in the spec and the code, and print the
value nowhere.

### 1.1 Before and after

N is the fixture card (TRACE fixture N). `MS1` is BIP-93 test vector 1,
`ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw` (public). Every line is on stderr after "mr: ",
exit 2, stdout empty.

| Command (after N's strings) | Today | After this FIX |
|---|---|---|
| `ms1@2 --held MS1` | "`--held MS1`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it" | "`--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it" |
| `ms1@2 --held @0 @1 abandon` | "`--held abandon`: give …" | "`--held` value 3 (not echoed): give …" |
| `ms1@2 --held @0,zq7x` | "`--held @0,zq7x`: give …" | "`--held` value 1 (not echoed): give …" |
| `--held @0 ms1@2` (an ITEM after it) | "`--held ms1@2`: give …" | "`--held` value 2 (not echoed): give …" |
| `ms1@2 --held @0 <N's mr1 strings>` | "`--held mr1…`: give …" | "`--held` value 2 (not echoed): give …" |

The text after "(not echoed): " is today's, word for word (the unchanged tail is **P-1**, section 9).

### 1.2 The decisions

- **What <k> counts.** The `--held` values as typed, from 1, over every `--held` flag in the order
  given. The code can count them so: clap appends every `--held` flag's values into the one list
  `LostOrStolenArgs::held` (`num_args(1..)`, `ArgAction::Append`), in the order typed; <k> is the
  index of the first bad entry plus 1. The counting from 1 is **P-2**, as the `sibling <k>:` prefix
  of step 3 counts (`lost_or_stolen.rs:561`, `k + 1`).
- **Which value.** The first bad one, as today ("the first such value in the order given").
- **A list with a bad element** (`@0,zq7x`): <k> is the value, not the element. The ruling says
  "value <k>", and the code holds the value as one entry of `held`, so no element count exists
  or is added. No element, and no part of the value, is printed (**P-4**).
- **An empty value** (`--held ""`): it reaches step 2 (today it prints "`--held `: give …") and is a
  bad value like any other: "`--held` value <k> (not echoed): …". The spec says so in a clause,
  "(an empty value is one)" (**P-5**).
- **The `mr1…` special case is removed.** Every bad value is named by position, so the rule "one
  whose first three characters are `mr1`, either case, is printed as `mr1…`" goes from the spec and
  the code. A card string typed after `--held` is value <k> like any other (**P-6**).
- **A value that is an ITEM** (`--held @0 ms1@2`): it is neither `none` nor an `@` list, so it is
  named by position. Today's quoting of it is the case the ruling covers (**P-6**).
- **A seat that is well-formed but not on the card** (`--held @9`): not a step 2 refusal; step 7
  names it by the seat, "`@9`: card <d> has no seat @9; its seats are …". Unchanged: a seat number is
  no secret, and the line is not a quotation of what was typed after `--held`.
- **`none` with other values**: unchanged text, "`--held none` names no seat: give it alone, or only
  the seats you hold". A bad value is refused before the `none` rule (as today): `--held none zq7x`
  is value 2.

### 1.3 Case table (a row of section 3 per cell)

Exit 2 and the same tail unless the cell says otherwise. "line" is the whole stderr line after "mr: ".

| # | Case | Arguments after N's strings and `ms1@2` | The line | Row |
|---|---|---|---|---|
| 1 | one bad value | `--held zq7x` | `--held` value 1 (not echoed): … | `held_position_one_bad_value` |
| 2 | one bad value, a secret | `--held MS1`; `--held abandon` | value 1, both; neither text in stdout or stderr | `held_position_secret_string_not_echoed` |
| 3 | several values, bad first | `--held zq7x @0` | value 1 | `held_position_bad_first` |
| 4 | several values, bad last | `--held @0 @1 zq7x` | value 3 | `held_position_bad_last` |
| 5 | repeated flag | `--held @0 --held zq7x`; `--held @0 @1 --held @2 zq7x` | value 2; value 4 | `held_position_counts_across_flags` |
| 6 | two bad values | `--held @0 zq7x zq7y` | value 2; neither text printed | `held_position_first_bad_of_several` |
| 7 | list with a bad element | `--held @0,zq7x`; `--held @0 @1,zq7x` | value 1; value 2 (the value, not the element); no "zq7x" | `held_position_list_bad_element` |
| 8 | empty value | `--held ""`; `--held @0 ""` | value 1; value 2 | `held_position_empty_value` |
| 9 | a seat number the card lacks (control) | `--held @9` | exit 1, "`@9`: card <d> has no seat @9; its seats are @0, @1 and @2" (<d> N's digest); no "(not echoed)" | `held_position_seat_out_of_range_unchanged` |
| 10 | `none` mixed with seats (control) | `--held none @0`; `--held @0 none` | "`--held none` names no seat: give it alone, or only the seats you hold" | `held_position_none_with_seats_unchanged` |
| 11 | `none` mixed with a bad value | `--held none zq7x`; `--held zq7x none` | value 2; value 1 (the bad-value refusal first) | `held_position_bad_value_before_none_rule` |
| 12 | a card string after `--held` | `ms1@2 --held @0 <N's mr1 strings>` | value 2; none of N's strings and no "mr1…" in stderr | `held_position_card_string_after_held` |
| 13 | an ITEM after `--held` | `--held @0 ms1@2` (no other item) | value 2; no "ms1@2" in stdout or stderr; no "name what is lost" | `held_position_item_after_held` |

Rows 1 to 8 and 11 to 13 each assert the whole line (`v_refused`: exit 2, a stderr line equal to
"mr: " plus the text, stdout empty), and that the bad value's text appears nowhere in stdout or
stderr. Row 8 has no text to look for; its line is the whole assertion.

## 2. Spec delta (spec section 5f, *What `mr lost-or-stolen` checks, in order*, step 2)

Old (L24055-24061 at the base):

~~~text
2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):
   first, a `--held` value that is neither `none` nor a list of `@<i>`:
   "`--held <value>`: give the seats whose seeds you hold, as `--held
   @0,@2`, or `--held none`; `--held` reads every value up to the next
   flag, so give the card's strings and the items before it", <value>
   the first such value in the order given (one whose first three
   characters are `mr1`, either case, is printed as "mr1…"); then `none`
~~~

New:

~~~text
2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):
   first, a `--held` value that is neither `none` nor a list of `@<i>`
   (an empty value is one):
   "`--held` value <k> (not echoed): give the seats whose seeds you hold,
   as `--held @0,@2`, or `--held none`; `--held` reads every value up to
   the next flag, so give the card's strings and the items before it",
   <k> the position of the first such value among the `--held` values as
   typed, counting from 1 over every `--held` flag in the order given;
   the value itself is never printed, whole or in part; then `none`
~~~

**Block `H-spec`** (`git apply`):

```diff
diff --git a/design/SPEC_refugium_mr1.md b/design/SPEC_refugium_mr1.md
--- a/design/SPEC_refugium_mr1.md
+++ b/design/SPEC_refugium_mr1.md
@@ -24053,12 +24053,14 @@ the next runs):
    repeated `--grown none` refusal, usage, exit 2, each on stderr after
    "mr: ".
 2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):
-   first, a `--held` value that is neither `none` nor a list of `@<i>`:
-   "`--held <value>`: give the seats whose seeds you hold, as `--held
-   @0,@2`, or `--held none`; `--held` reads every value up to the next
-   flag, so give the card's strings and the items before it", <value>
-   the first such value in the order given (one whose first three
-   characters are `mr1`, either case, is printed as "mr1…"); then `none`
+   first, a `--held` value that is neither `none` nor a list of `@<i>`
+   (an empty value is one):
+   "`--held` value <k> (not echoed): give the seats whose seeds you hold,
+   as `--held @0,@2`, or `--held none`; `--held` reads every value up to
+   the next flag, so give the card's strings and the items before it",
+   <k> the position of the first such value among the `--held` values as
+   typed, counting from 1 over every `--held` flag in the order given;
+   the value itself is never printed, whole or in part; then `none`
    with another `--held` value, a second `none` included: "`--held none`
    names no seat: give it alone, or only the seats you hold"; then no
    value beginning `mr1`:
```

No other spec sentence quotes the old text (grep of `design/SPEC_refugium_mr1.md` for "give the
seats whose seeds", "reads every value up to" and "held <value>" finds only this clause). The plan
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen and is not edited.

## 3. Code delta, new rows, tests that change

### 3.1 Every site that echoes a `--held` value (grep, base)

`grep -rn "held_value\|HELD_NONE_ALONE" crates/*/src`, and `grep -n "Held" crates/mr-codec/src/api.rs`:

| Site | What it does | This FIX |
|---|---|---|
| `crates/mr-cli/src/lost_or_stolen.rs:186` `fn held_value` | parses one value; returns `None` for a bad one; prints nothing | unchanged |
| `crates/mr-cli/src/lost_or_stolen.rs:217-221` (`step2`) | picks the first bad value, picks "mr1…" or the value, calls `lost_text::held_value(shown)` | calls `lost_text::held_value(at + 1)`; the `mr1…` choice goes |
| `crates/mr-codec/src/lost_text.rs:36` `pub fn held_value(value: &str)` | builds the line with `{value}` | `pub fn held_value(k: usize)`; builds "`--held` value {k} (not echoed): …" |
| `crates/mr-codec/src/lost_text.rs:44` `HELD_NONE_ALONE` | the `none` line; no value in it | unchanged |
| `crates/mr-cli/src/lost_or_stolen.rs:425` | `format!("--held @{i}")` for a retired-card warning: a parsed seat number, never a typed string | unchanged |
| `crates/mr-codec/src/api.rs` and `api/` | no `Held` and no `--held` text: the `api` path takes the parsed `Held` of `mr_codec::lost`, so it carries no typed value | unchanged |
| clap's own usage errors for `--held` (a flag with no value) | clap's text, step 1; names no value | unchanged |

`lost_text::held_value` is a `pub fn` of mr-codec whose signature changes (`&str` to `usize`).
mr-codec has one caller (the line above); `rg held_value` over `/scratch/code/shibboleth/refugium-wallet`
finds none. refugium-wallet pins mr-codec by git rev in its own `Cargo.lock`: nothing there breaks
until it bumps, and the bump needs no source change (**P-7**, section 9; the build adds nothing to
`FOLLOWUPS` for it beyond the line in section 8).

### 3.2 The code

**Block `H-code`** (`git apply`):

```diff
diff --git a/crates/mr-cli/src/lost_or_stolen.rs b/crates/mr-cli/src/lost_or_stolen.rs
--- a/crates/mr-cli/src/lost_or_stolen.rs
+++ b/crates/mr-cli/src/lost_or_stolen.rs
@@ -216,9 +216,7 @@ fn once(items: Vec<Item>) -> Vec<Item> {
 fn step2(a: &LostOrStolenArgs) -> Result<Values, String> {
     let read: Vec<Option<Option<BTreeSet<u8>>>> = a.held.iter().map(|v| held_value(v)).collect();
     if let Some(at) = read.iter().position(Option::is_none) {
-        let v = &a.held[at];
-        let shown = if is_mr1(v) { "mr1…" } else { v.as_str() };
-        return Err(lost_text::held_value(shown));
+        return Err(lost_text::held_value(at + 1));
     }
     if a.held.len() > 1 && read.iter().any(|r| matches!(r, Some(None))) {
         return Err(lost_text::HELD_NONE_ALONE.to_owned());
diff --git a/crates/mr-codec/src/lost_text.rs b/crates/mr-codec/src/lost_text.rs
--- a/crates/mr-codec/src/lost_text.rs
+++ b/crates/mr-codec/src/lost_text.rs
@@ -31,11 +31,12 @@ pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]
 // ---- step V: the verb's refusals, the retired-card warnings, AT36, AT37 ----
 
 /// §5f *What `mr lost-or-stolen` checks, in order*, step 2: a `--held`
-/// value that is neither `none` nor a list of `@<i>`; `value` as printed
-/// (one whose first three characters are `mr1`, either case, as "mr1…").
-pub fn held_value(value: &str) -> String {
+/// value that is neither `none` nor a list of `@<i>`; `k` its position
+/// among the `--held` values as typed, from 1, over every `--held` flag. The
+/// value is never printed.
+pub fn held_value(k: usize) -> String {
     format!(
-        "`--held {value}`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
+        "`--held` value {k} (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
     )
 }
 
```

`is_mr1` stays (the positional split uses it).

### 3.3 New rows

New file `crates/mr-cli/tests/held_position.rs` (thirteen rows, section 1.3), installed in
`crates/mr-cli/tests/all.rs` after `gs_items`, before `jf2_items` (sorted). The rows run `mr` on
fixture N (`n()`), with the BIP-93 vector 1 string as the secret (public; signet and testnet only).

**Block `H-tests`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/all.rs b/crates/mr-cli/tests/all.rs
--- a/crates/mr-cli/tests/all.rs
+++ b/crates/mr-cli/tests/all.rs
@@ -114,6 +114,8 @@ mod flag_coverage;
 mod fx_export_epoch_axis;
 #[path = "gs_items.rs"]
 mod gs_items;
+#[path = "held_position.rs"]
+mod held_position;
 #[path = "jf2_items.rs"]
 mod jf2_items;
 #[path = "jf3_items.rs"]
diff --git a/crates/mr-cli/tests/held_position.rs b/crates/mr-cli/tests/held_position.rs
new file mode 100644
--- /dev/null
+++ b/crates/mr-cli/tests/held_position.rs
@@ -0,0 +1,148 @@
+//! FIX_xr_held_value_position: a `--held` value that is neither `none` nor
+//! a list of `@<i>` is named by its position ("`--held` value <k> (not
+//! echoed)"), never quoted (spec §5f *What `mr lost-or-stolen` checks, in
+//! order*, step 2). <k> counts the `--held` values as typed, from 1, over
+//! every `--held` flag in the order given.
+
+#[allow(unused_imports)]
+use crate::fj1_common::*;
+#[allow(unused_imports)]
+use crate::fj2_common::*;
+#[allow(unused_imports)]
+use crate::fj3_common::*;
+
+/// BIP-93 test vector 1 (public): an ms1 string a holder could mistype
+/// after `--held`.
+const MS1: &str = "ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw";
+
+/// The refusal's whole line for value `k`.
+fn line(k: usize) -> String {
+    format!(
+        "`--held` value {k} (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
+    )
+}
+
+/// Asserts `o` is the usage refusal for value `k`, on its own line, and
+/// that none of `gone` (the bad value's text) is in stdout or stderr.
+fn named(o: &std::process::Output, k: usize, gone: &[&str]) {
+    v_refused(o, 2, &line(k));
+    for g in gone {
+        lacks(&out(o), g);
+        lacks(&err(o), g);
+    }
+}
+
+/// `mr lost-or-stolen` over fixture N with `ms1@2` and `held` as the
+/// `--held` arguments, exactly as given (an empty value stays one).
+fn on_n(held: &[&str]) -> std::process::Output {
+    let n = n();
+    let mut a = n.strings.clone();
+    a.push("ms1@2".to_owned());
+    a.extend(held.iter().map(|x| (*x).to_owned()));
+    los(&a)
+}
+
+#[test]
+fn held_position_one_bad_value() {
+    named(&on_n(&["--held", "zq7x"]), 1, &["zq7x"]);
+}
+
+#[test]
+fn held_position_secret_string_not_echoed() {
+    named(&on_n(&["--held", MS1]), 1, &[MS1, "ms10tests"]);
+    named(&on_n(&["--held", "abandon"]), 1, &["abandon"]);
+}
+
+#[test]
+fn held_position_bad_first() {
+    named(&on_n(&["--held", "zq7x", "@0"]), 1, &["zq7x"]);
+}
+
+#[test]
+fn held_position_bad_last() {
+    named(&on_n(&["--held", "@0", "@1", "zq7x"]), 3, &["zq7x"]);
+}
+
+#[test]
+fn held_position_counts_across_flags() {
+    named(&on_n(&["--held", "@0", "--held", "zq7x"]), 2, &["zq7x"]);
+    named(
+        &on_n(&["--held", "@0", "@1", "--held", "@2", "zq7x"]),
+        4,
+        &["zq7x"],
+    );
+}
+
+#[test]
+fn held_position_first_bad_of_several() {
+    named(
+        &on_n(&["--held", "@0", "zq7x", "zq7y"]),
+        2,
+        &["zq7x", "zq7y"],
+    );
+}
+
+#[test]
+fn held_position_list_bad_element() {
+    named(&on_n(&["--held", "@0,zq7x"]), 1, &["zq7x"]);
+    named(&on_n(&["--held", "@0", "@1,zq7x"]), 2, &["zq7x"]);
+}
+
+#[test]
+fn held_position_empty_value() {
+    named(&on_n(&["--held", ""]), 1, &[]);
+    named(&on_n(&["--held", "@0", ""]), 2, &[]);
+}
+
+#[test]
+fn held_position_seat_out_of_range_unchanged() {
+    // A well-formed seat the card lacks is named by the seat (step 7), as
+    // before: no position, and no change to the text.
+    let n = n();
+    let mut a = n.strings.clone();
+    a.extend(s(&["ms1@2", "--held", "@9"]));
+    let o = los(&a);
+    v_refused(
+        &o,
+        1,
+        &format!(
+            "`@9`: card {} has no seat @9; its seats are @0, @1 and @2",
+            n.digest
+        ),
+    );
+    lacks(&err(&o), "(not echoed)");
+}
+
+#[test]
+fn held_position_none_with_seats_unchanged() {
+    let none = "`--held none` names no seat: give it alone, or only the seats you hold";
+    v_refused(&on_n(&["--held", "none", "@0"]), 2, none);
+    v_refused(&on_n(&["--held", "@0", "none"]), 2, none);
+}
+
+#[test]
+fn held_position_bad_value_before_none_rule() {
+    named(&on_n(&["--held", "none", "zq7x"]), 2, &["zq7x"]);
+    named(&on_n(&["--held", "zq7x", "none"]), 1, &["zq7x"]);
+}
+
+#[test]
+fn held_position_card_string_after_held() {
+    let n = n();
+    let mut a = s(&["ms1@2", "--held", "@0"]);
+    a.extend(n.strings.iter().cloned());
+    let o = los(&a);
+    named(&o, 2, &[]);
+    for x in &n.strings {
+        lacks(&err(&o), x);
+        lacks(&err(&o), "mr1…");
+    }
+}
+
+#[test]
+fn held_position_item_after_held() {
+    let n = n();
+    let o = los_on(&[&n], "--held @0 ms1@2");
+    named(&o, 2, &["ms1@2"]);
+    lacks(&err(&o), "name what is lost");
+}
```

### 3.4 Tests that change

Found by the whole suite under `H-code` and `H-spec`, `H-tests` and `H-trace`, without `H-update`:

~~~text
$ cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8
     Summary [1388.854s] 4635 tests run: 4629 passed (9 slow), 6 failed, 34 skipped
        FAIL mr-cli::cli_tests fj3_at47::fj3_held_hot_seat
        FAIL mr-cli::cli_tests fj3_los::fj3_held_takes_item
        FAIL mr-cli::cli_tests fj3_los::fj3_refuse_held_value
        FAIL mr-cli::cli_tests fj3_los::fj3_refuse_remedies_run
        FAIL mr-cli::cli_tests fj3_los::fj3_refuse_step2_order
        FAIL mr-cli::cli_tests fj3_los::fj3_refuse_steps_order
~~~

Six existing tests: `fj3_refuse_held_value`, `fj3_held_takes_item`, `fj3_refuse_step2_order`,
`fj3_refuse_steps_order`, `fj3_refuse_remedies_run` (all in `crates/mr-cli/tests/fj3_los.rs`) and
`fj3_held_hot_seat` (`crates/mr-cli/tests/fj3_at47.rs`). Every other test passes (the base
suite is 4622 tests, the thirteen new rows make 4635). With `H-update` applied as well, the same run
passes every test (the gate's `suite` stage: `4635 tests run: 4635 passed, 34 skipped`).

Block `H-update` re-states their expected texts (the whole line, as before; the closure of
`fj3_refuse_step2_order` takes the position instead of the text):

**Block `H-update`** (`git apply`):

```diff
diff --git a/crates/mr-cli/tests/fj3_at47.rs b/crates/mr-cli/tests/fj3_at47.rs
--- a/crates/mr-cli/tests/fj3_at47.rs
+++ b/crates/mr-cli/tests/fj3_at47.rs
@@ -1400,7 +1400,7 @@ fn fj3_held_hot_seat() {
     v_refused(
         &o,
         2,
-        "`--held E`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
     // `--held @<h>` counts only on a card whose hot entry is the positional
     // card's child (J3 plan review r1 L I-2, row 2): HN with `--card <HN1>`,
diff --git a/crates/mr-cli/tests/fj3_los.rs b/crates/mr-cli/tests/fj3_los.rs
--- a/crates/mr-cli/tests/fj3_los.rs
+++ b/crates/mr-cli/tests/fj3_los.rs
@@ -264,7 +264,7 @@ fn fj3_refuse_held_value() {
     v_refused(
         &los_on(&[&n], "ms1@2 --held 0,2"),
         2,
-        "`--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
 }
 
@@ -275,7 +275,7 @@ fn fj3_held_takes_item() {
     v_refused(
         &o,
         2,
-        "`--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 2 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
     lacks(&err(&o), "name what is lost");
     let mut v = s(&["ms1@2", "--held", "@0"]);
@@ -284,7 +284,7 @@ fn fj3_held_takes_item() {
     v_refused(
         &o,
         2,
-        "`--held mr1…`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 2 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
     for x in &n.strings {
         lacks(&err(&o), x);
@@ -555,9 +555,9 @@ fn fj3_item_letter_either_case() {
 
 #[test]
 fn fj3_refuse_step2_order() {
-    let held = |v: &str| {
+    let held = |k: usize| {
         format!(
-            "`--held {v}`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
+            "`--held` value {k} (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
         )
     };
     let none = "`--held none` names no seat: give it alone, or only the seats you hold";
@@ -569,14 +569,14 @@ fn fj3_refuse_step2_order() {
     };
     // The `--held` value refusal, then the `none` refusal, before "give the
     // card's strings".
-    v_refused(&los(&s(&["ms1@2", "--held", "0,2"])), 2, &held("0,2"));
+    v_refused(&los(&s(&["ms1@2", "--held", "0,2"])), 2, &held(1));
     v_refused(&los(&s(&["ms1@2", "--held", "none", "@0"])), 2, none);
     let n = n();
-    v_refused(&los_on(&[&n], "ms1@2 --held none 0,2"), 2, &held("0,2"));
-    v_refused(&los_on(&[&n], "ms1@2 --held @B"), 2, &held("@B"));
+    v_refused(&los_on(&[&n], "ms1@2 --held none 0,2"), 2, &held(2));
+    v_refused(&los_on(&[&n], "ms1@2 --held @B"), 2, &held(1));
     // `--held`'s grammar (plan step V, decision V-D3).
-    v_refused(&los_on(&[&n], "ms1@2 --held NONE"), 2, &held("NONE"));
-    v_refused(&los_on(&[&n], "ms1@2 --held @0,"), 2, &held("@0,"));
+    v_refused(&los_on(&[&n], "ms1@2 --held NONE"), 2, &held(1));
+    v_refused(&los_on(&[&n], "ms1@2 --held @0,"), 2, &held(1));
     // "give the card's strings" before the not-an-item refusal.
     v_refused(&los(&s(&["stolen", "--held", "@0"])), 2, no_card);
     // Not an item before AT35; plain values before `--destroyed` values
@@ -606,7 +606,7 @@ fn fj3_refuse_steps_order() {
     v_refused(
         &los(&s(&["mr1qqqq", "ms1@2", "--held", "0,2"])),
         2,
-        "`--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
     // Step 3 before step 4: the card's refusal (exit 1), not AT33.
     let o = los(&s(&["mr1qqqq", "ms1@2"]));
@@ -868,7 +868,7 @@ fn fj3_refuse_remedies_run() {
     v_refused(
         &los_on(&[&n], "--held @0 ms1@2"),
         2,
-        "`--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
+        "`--held` value 2 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
     );
     exit(&los_on(&[&n], "ms1@2 --held @0"), 0);
     // AT35: each carrier it names, with `--destroyed`.
```

No other test names a `--held` refusal text (`w14s1_cli.rs` lines 2598 and 2605 assert only that
"`--held x`" is absent, which stays true).

## 4. RED rows

Each row's command is run as printed. "Base" is the base code with the two test-only blocks
(`H-tests`, `H-update`) applied; a FAIL row's output then holds the text in the fifth column, which is
the stated reason (the base's old quoted line); a PASS row is a control the fix leaves as it is. "With
the FIX" is every block applied: every row passes.
`bash scripts/xr-held-value-position-fix-gate.sh red green` runs this table as printed.

| # | Row (test) | Command | On the base | Base output holds | With the FIX |
|---|---|---|---|---|---|
| 1 | `held_position_one_bad_value` | `cargo nextest run --locked --workspace -E 'test(/::held_position_one_bad_value$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 2 | `held_position_secret_string_not_echoed` | `cargo nextest run --locked --workspace -E 'test(/::held_position_secret_string_not_echoed$/)'` | FAIL | "mr: `--held ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw`: give" | PASS |
| 3 | `held_position_bad_first` | `cargo nextest run --locked --workspace -E 'test(/::held_position_bad_first$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 4 | `held_position_bad_last` | `cargo nextest run --locked --workspace -E 'test(/::held_position_bad_last$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 5 | `held_position_counts_across_flags` | `cargo nextest run --locked --workspace -E 'test(/::held_position_counts_across_flags$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 6 | `held_position_first_bad_of_several` | `cargo nextest run --locked --workspace -E 'test(/::held_position_first_bad_of_several$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 7 | `held_position_list_bad_element` | `cargo nextest run --locked --workspace -E 'test(/::held_position_list_bad_element$/)'` | FAIL | "mr: `--held @0,zq7x`: give the seats" | PASS |
| 8 | `held_position_empty_value` | `cargo nextest run --locked --workspace -E 'test(/::held_position_empty_value$/)'` | FAIL | "mr: `--held `: give the seats" | PASS |
| 9 | `held_position_seat_out_of_range_unchanged` | `cargo nextest run --locked --workspace -E 'test(/::held_position_seat_out_of_range_unchanged$/)'` | PASS | — | PASS |
| 10 | `held_position_none_with_seats_unchanged` | `cargo nextest run --locked --workspace -E 'test(/::held_position_none_with_seats_unchanged$/)'` | PASS | — | PASS |
| 11 | `held_position_bad_value_before_none_rule` | `cargo nextest run --locked --workspace -E 'test(/::held_position_bad_value_before_none_rule$/)'` | FAIL | "mr: `--held zq7x`: give the seats" | PASS |
| 12 | `held_position_card_string_after_held` | `cargo nextest run --locked --workspace -E 'test(/::held_position_card_string_after_held$/)'` | FAIL | "mr: `--held mr1…`: give the seats" | PASS |
| 13 | `held_position_item_after_held` | `cargo nextest run --locked --workspace -E 'test(/::held_position_item_after_held$/)'` | FAIL | "mr: `--held ms1@2`: give the seats" | PASS |
| 14 | `fj3_refuse_held_value` | `cargo nextest run --locked --workspace -E 'test(/::fj3_refuse_held_value$/)'` | FAIL | "mr: `--held 0,2`: give the seats" | PASS |
| 15 | `fj3_held_takes_item` | `cargo nextest run --locked --workspace -E 'test(/::fj3_held_takes_item$/)'` | FAIL | "mr: `--held ms1@2`: give the seats" | PASS |
| 16 | `fj3_refuse_step2_order` | `cargo nextest run --locked --workspace -E 'test(/::fj3_refuse_step2_order$/)'` | FAIL | "mr: `--held 0,2`: give the seats" | PASS |
| 17 | `fj3_refuse_steps_order` | `cargo nextest run --locked --workspace -E 'test(/::fj3_refuse_steps_order$/)'` | FAIL | "mr: `--held 0,2`: give the seats" | PASS |
| 18 | `fj3_refuse_remedies_run` | `cargo nextest run --locked --workspace -E 'test(/::fj3_refuse_remedies_run$/)'` | FAIL | "mr: `--held ms1@2`: give the seats" | PASS |
| 19 | `fj3_held_hot_seat` | `cargo nextest run --locked --workspace -E 'test(/::fj3_held_hot_seat$/)'` | FAIL | "mr: `--held E`: give the seats" | PASS |

Measured on the base (the gate's `red` stage, as printed): 17 rows FAIL, each with its stated text in the output, and the two controls PASS:

~~~text
red row  1 held_position_one_bad_value: ok (fail)
red row  2 held_position_secret_string_not_echoed: ok (fail)
red row  3 held_position_bad_first: ok (fail)
red row  4 held_position_bad_last: ok (fail)
red row  5 held_position_counts_across_flags: ok (fail)
red row  6 held_position_first_bad_of_several: ok (fail)
red row  7 held_position_list_bad_element: ok (fail)
red row  8 held_position_empty_value: ok (fail)
red row  9 held_position_seat_out_of_range_unchanged: ok (pass)
red row 10 held_position_none_with_seats_unchanged: ok (pass)
red row 11 held_position_bad_value_before_none_rule: ok (fail)
red row 12 held_position_card_string_after_held: ok (fail)
red row 13 held_position_item_after_held: ok (fail)
red row 14 fj3_refuse_held_value: ok (fail)
red row 15 fj3_held_takes_item: ok (fail)
red row 16 fj3_refuse_step2_order: ok (fail)
red row 17 fj3_refuse_steps_order: ok (fail)
red row 18 fj3_refuse_remedies_run: ok (fail)
red row 19 fj3_held_hot_seat: ok (fail)
~~~

## 5. Spec-sentence to row coverage map

| Spec sentence (after the FIX) | Rows (section 4 #) |
|---|---|
| step 2: "a `--held` value that is neither `none` nor a list of `@<i>`" then "`--held` value <k> (not echoed): give the seats …" | 1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17, 18, 19 |
| step 2: "(an empty value is one)" | 8 |
| step 2: "<k> the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | 3, 4, 5, 6, 7, 11 |
| step 2: "the value itself is never printed, whole or in part" | 1, 2, 7, 12, 13 |
| step 2 (unchanged): "then `none` with another `--held` value, a second `none` included" | 10, 11 |
| step 7 (unchanged): a seat the card lacks is named by the seat | 9 |
| step 2, removed: "(one whose first three characters are `mr1`, either case, is printed as "mr1…")" | 12 (no "mr1…" in stderr) |

## 6. TRACE

Thirteen new rows (Phase `XRHV`, **[P]**), one per row of section 1.3, each named as its test, placed
after `fj3_held_repeated_merges`; two existing rows are re-quoted in their description cell
(`fj3_refuse_held_value`, `fj3_held_takes_item`: the line they print is the new one). All other
cells of those two rows are as they were.

**Block `H-trace`** (`git apply`):

```diff
diff --git a/design/TRACE_mr_v0_1.md b/design/TRACE_mr_v0_1.md
--- a/design/TRACE_mr_v0_1.md
+++ b/design/TRACE_mr_v0_1.md
@@ -6904,11 +6904,24 @@ rewritten by the J3 build): `m11_address_compromised_hot_off_row_refused`,
 | §5f | L22950 | "name what was destroyed: `ms1@<i>` (its seed plate) or `signer@<i>` (a signer holding it)" | (AT35) N, `--destroyed @1 --held @0`: exit 2, stderr "mr: `--destroyed @1`: name what was destroyed: `ms1@1` (its seed plate) or `signer@1` (a signer holding it); seat @1 lives on while any plate or signer of it survives"; HS, `--destroyed @E --held @0`: exit 2, the letter form with E | P | FJ3 | fj3_refuse_at35 | |
 | §5f | L22956 | "is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed" | N, `ms1@2 --destroyed ms1@2 --held @0`: exit 2, the text with `ms1@2`; N, `ms1@2 ms1@2 --held @0`: exit 0, one item (AT41 and AT45 print once) | P | FJ3 | fj3_refuse_both_forms | |
 | §5f | L22958 | "name what is lost, stolen, compromised or destroyed: one or more of" | N with no ITEM, `--held @0`: exit 2, the text | P | FJ3 | fj3_refuse_no_item | |
-| §5f | L22962 | "give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`" | N, `ms1@2 --held 0,2`: exit 2, "mr: `--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it" | P | FJ3 | fj3_refuse_held_value | |
+| §5f | L22962 | "give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`" | N, `ms1@2 --held 0,2`: exit 2, "mr: `--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it" | P | FJ3 | fj3_refuse_held_value | |
 | §5f | L22847 | "`--held` takes one or more values, up to the next flag" | (Q5 option B) N, `ms1@2 --held @0 @1`: exit 0; "you hold seats @0 and @1"; "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone."; no line names seed C (`@1` is `--held`'s value, not an ITEM) | O | FJ3 | fj3_held_values | |
-| §5f | L22942 | "`--held` reads every value up to the next flag, so give the card's strings and the items before it" | (Q5 option B, step 2's order) N, `--held @0 ms1@2` (no other item): exit 2, "mr: `--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it", and stderr holds no "name what is lost"; `mr lost-or-stolen ms1@2 --held @0 <N's strings> --network testnet --height H --time T`: exit 2, that text with `--held mr1…` in place of `--held ms1@2`, and stderr holds none of N's strings | P | FJ3 | fj3_held_takes_item | |
+| §5f | L22942 | "`--held` reads every value up to the next flag, so give the card's strings and the items before it" | (Q5 option B, step 2's order) N, `--held @0 ms1@2` (no other item): exit 2, "mr: `--held` value 2 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it", and stderr holds no "name what is lost"; `mr lost-or-stolen ms1@2 --held @0 <N's strings> --network testnet --height H --time T`: exit 2, the same text, and stderr holds none of N's strings | P | FJ3 | fj3_held_takes_item | |
 | §5f | L22942 | "`--held none` names no seat: give it alone, or only the seats you hold" | (Q5 option B, the `none` rule) N, `ms1@2 --held none @0`: exit 2, "mr: `--held none` names no seat: give it alone, or only the seats you hold"; N, `ms1@2 --held none none`: exit 2, the same | P | FJ3 | fj3_held_none_alone | |
 | §5f | L22847 | "`--held @0 --held @2` read as `--held @0,@2`" | (Q5 option B, a repeated `--held` merged) N, `ms1@2 --held @0 --held @1`: exit 0, stdout as `fj3_held_values`'s ("you hold seats @0 and @1"); N, `ms1@2 --held none --held @0`: exit 2, "mr: `--held none` names no seat: give it alone, or only the seats you hold" | P | FJ3 | fj3_held_repeated_merges | |
+| §5f | L24063 | "the value itself is never printed, whole or in part" | (FIX_xr_held_value_position) N, `ms1@2 --held zq7x`: exit 2, "mr: `--held` value 1 (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it", stdout empty, no "zq7x" in stdout or stderr | P | XRHV | held_position_one_bad_value | |
+| §5f | L24063 | "the value itself is never printed, whole or in part" | (FIX_xr_held_value_position) N, `ms1@2 --held <BIP-93 test vector 1 ms1 string>`: exit 2, the value-1 line, no part of the string (nor "ms10tests") in stdout or stderr; `--held abandon`: the value-1 line, no "abandon" | P | XRHV | held_position_secret_string_not_echoed | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held zq7x @0`: the value-1 line | P | XRHV | held_position_bad_first | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held @0 @1 zq7x`: the value-3 line | P | XRHV | held_position_bad_last | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held @0 --held zq7x`: the value-2 line; `--held @0 @1 --held @2 zq7x`: the value-4 line | P | XRHV | held_position_counts_across_flags | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held @0 zq7x zq7y`: the value-2 line (the first bad one), neither "zq7x" nor "zq7y" printed | P | XRHV | held_position_first_bad_of_several | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held @0,zq7x`: the value-1 line (the value, not the element), no "zq7x"; `--held @0 @1,zq7x`: the value-2 line | P | XRHV | held_position_list_bad_element | |
+| §5f | L24057 | "(an empty value is one)" | (FIX_xr_held_value_position) N, `ms1@2 --held ''` (an empty argument): the value-1 line; `--held @0 ''`: the value-2 line | P | XRHV | held_position_empty_value | |
+| §5f | L24056 | "a `--held` value that is neither `none` nor a list of `@<i>`" | (FIX_xr_held_value_position) (control, unchanged) N, `ms1@2 --held @9`: exit 1, "mr: `@9`: card <N's digest> has no seat @9; its seats are @0, @1 and @2", stdout empty, no "(not echoed)" | P | XRHV | held_position_seat_out_of_range_unchanged | |
+| §5f | L24064 | "`--held none` names no seat: give it alone, or only the seats you hold" | (FIX_xr_held_value_position) (control, unchanged) N, `ms1@2 --held none @0` and `ms1@2 --held @0 none`: exit 2, that text | P | XRHV | held_position_none_with_seats_unchanged | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held none zq7x`: the value-2 line; `--held zq7x none`: the value-1 line (the bad-value refusal comes before the `none` rule) | P | XRHV | held_position_bad_value_before_none_rule | |
+| §5f | L24061 | "the position of the first such value among the `--held` values as typed, counting from 1 over every `--held` flag in the order given" | (FIX_xr_held_value_position) N, `ms1@2 --held @0 <N's mr1 strings>`: exit 2, the value-2 line, none of N's strings and no "mr1…" in stderr | P | XRHV | held_position_card_string_after_held | |
+| §5f | L24063 | "the value itself is never printed, whole or in part" | (FIX_xr_held_value_position) N, `--held @0 ms1@2` (no other item): the value-2 line, no "ms1@2" in stdout or stderr, and stderr holds no "name what is lost" | P | XRHV | held_position_item_after_held | |
 | §5f | L22967 | "say which seats' seeds you hold now, as a plate or on a signer of yours" | (AT33) N, `ms1@2` without `--held`: exit 2, "mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter C and @2 letter F), or `--held none`"; HN: the list "@0 letter B, @1 letter D and @2 hot (its device, its own ms1 plate, or its parent seed)"; the AT33 run with `--held @0` added: exit 0 | P | FJ3 | fj3_refuse_at33 | |
 | §5f | L23543 | "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card" | (AT34) RN, `root --held @0`: exit 2, the text; RN, `--destroyed root --held @0`: exit 2, the same; with `--root-letters B,D` added: exit 0 | P | FJ3 | fj3_refuse_at34 | |
 | §5f | L22919 | "the not-linked refusal (AT12's texts) refuses, exit 1" | N with `--card <X's strings>`, `ms1@2 --held @0`: exit 1, AT12's not-linked text naming N, the first card given linked to no other (§5d *Not linked*: N and X are both first cards; measured by the J3 plan) ("card <dN> names no card given: it is not a later card of this set; ask the sender"); nothing on stdout | P | FJ3 | fj3_refuse_not_linked | |
```

`python3 scripts/trace-quote-check.py`: 0 new misses. `python3 scripts/trace-runs-check.py`: 0 new
misses (the rows are not flagged). Both are run by the gate's `apply` stage.

Every spec change appends its wordings to the master list `design/WORDING_REVIEW.md` (the rule is at the head of that
file); this block appends the one wording, after the section "W-14 stage 2 S6".

**Block `H-wording`** (`git apply`):

```diff
diff --git a/design/WORDING_REVIEW.md b/design/WORDING_REVIEW.md
--- a/design/WORDING_REVIEW.md
+++ b/design/WORDING_REVIEW.md
@@ -2356,6 +2356,10 @@ refugium-wallet `design/SPEC_w14s2_s6_kits.md` (rw origin/main 9565dc06), §S6-1
 - **S6-W4** (Create step 6, per-kit Save's button, S6-T6, Brian's words, walk K5): > Save this kit's notes (S6 spec §S6-6); it opens a dialog yet carries no "…", unlike "Save as text file…"
 - **S6-W5** (Create step 6, the two-kit no-card line; PROVISIONAL): > … in <the Executor row's title>'s kit (Executor). (S6 spec §S6-3, S6-E7; the full line reads "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).")
 
+### FIX_xr_held_value_position (1 wording, XRHV-W1; one line each)
+
+- **XRHV-W1** (`lost-or-stolen` step 2, a bad `--held` value, usage, exit 2; replaces J3-W8's successor at L1556, whose "mr1…" rule is removed; the owner's ruling, `agent-reports/xr-grade-mr.md` §5 Q1; auto-approved): > `--held` value <k> (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it (spec §5f step 2)
+
 ## Part B. Wording issues from the J1 and J2 review rounds (open)
 
 Open or deferred items about wording (wrong, ambiguous, unclear, inconsistent, or a suggested rewording) from the J1 and J2 spec reviews, consensus/architect rounds and folds. Already folded or closed items, TRACE-row text, and behaviour issues are not listed; they stay in their FOLLOWUPS entries, whose statuses are unchanged. Reviewer text is quoted verbatim; "none" means the reviewer gave no replacement text. Locations are SPEC lines at head. Source slugs are FOLLOWUPS entries, `rN` reports are in `design/agent-reports/`.
```

## 7. Toolkit manual delta (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md` at origin/master f42e686d; not applied by this FIX's build)

A printed text changes, so a toolkit PR in lockstep is merged first; then the mr build sets
`ci/toolkit-manual.rev` to the toolkit master commit that holds it (one full 40-hex sha; the
`manual-mr` job refuses a pin off master's first-parent history). Texts are matched ignoring line
breaks. The only place that quotes the old refusal is *Step 2, the positional values and
`--held`'s* (L5491-5497 at f42e686d). `grep -n "give the seats whose seeds you hold"` finds that one
line in the whole manual; the `--held` paragraph at L5443-5447 ("A card string or an ITEM after it
is read as its value and refused, so give them before it") stays true and is not edited.

1. Old (L5491-5497): "**Step 2, the positional values and `--held`'s** (usage, exit 2), in this order. A `--held`
   value that is neither `none` nor a list of `@<i>` (\<value\> the first such value in the
   order given; one whose first three characters are `mr1`, either case, is printed as "mr1…"):"
   followed by the code block
   "`--held <value>`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it".

   New: "**Step 2, the positional values and `--held`'s** (usage, exit 2), in this order. A `--held`
   value that is neither `none` nor a list of `@<i>` (an empty value is one; \<k\> the position of
   the first such value among the `--held` values as typed, counting from 1 over every `--held`
   flag in the order given; the value itself is never printed, whole or in part):"
   followed by the code block
   "`--held` value <k> (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it".

No flag changes, so the doc-flag-lint needs no new entry; the toolkit's `ci/doc-flag-lint.test.sh`
mutation self-test is part of that PR's CI.

## 8. FOLLOWUPS edits and the gate

Block `H-followups` closes the entry `xr-s6-m4-held-value-echo`: its Status line becomes
`resolved -- shipped by this PR` (as `xr-s3-m1-lost-fills-fp-row` reads), with this document named.
Two entries are added: `xr-held-not-an-item-echo`, under which Q-1 (section 9) is filed, by ruling, and
`xr-held-position-r1-nits` (the review's Nits, unfixed). (The refugium-wallet pin bump that carries the new `lost_text::held_value` is
the existing pin-bump entry's: no new line.)

**Block `H-followups`** (`git apply`):

```diff
diff --git a/design/FOLLOWUPS.md b/design/FOLLOWUPS.md
--- a/design/FOLLOWUPS.md
+++ b/design/FOLLOWUPS.md
@@ -7650,12 +7650,33 @@ W14-S2 step (3) ".;": the owner/co-signer and unknown-holder DESTINATION texts e
 
 ### `xr-s6-m4-held-value-echo`
 
-- **Status:** `deferred-minor` (secret handling, never gates; the owner ruled yes on 2026-11-11: name the value by position, `agent-reports/xr-grade-mr.md` §5 Q1)
+- **Status:** `resolved -- shipped by this PR` (secret handling, never gates; the owner ruled yes on 2026-11-11: name the value by position, `agent-reports/xr-grade-mr.md` §5 Q1; `design/FIX_xr_held_value_position.md`)
 - **Owning phase:** mr WORDING_REVIEW (next wording pass)
 - **Source:** coordinator `agent-reports/xr-2026-11-11-s6-mr-cli.md@bd0622d4` M-4 and OQ-1
 - **Tier:** mr (spec + mr-cli)
 - **Owed:** `--held` quotes a value that is neither `none` nor an `@` list (`crates/mr-cli/src/lost_or_stolen.rs:217-221`, `crates/mr-codec/src/lost_text.rs:36`, as spec §5f step 2 L24035-24041 prescribes), so an ms1 string or a seed word reaches stderr. Reproduction: `bash /scratch/cache/xr-s6/tools/held-echo.sh` (BIP-93 test vector 1). Ruled yes: name such a value by position ("`--held` value <k> (not echoed)") in the spec and the code.
 
+### `xr-held-not-an-item-echo`
+
+- **Status:** `deferred-minor` (secret handling, never gates; Q-1 of `design/FIX_xr_held_value_position.md`, filed by ruling)
+- **Owning phase:** mr WORDING_REVIEW (next wording pass)
+- **Source:** `design/FIX_xr_held_value_position.md` section 9 Q-1; review r1 M-1
+- **Tier:** mr (spec + mr-cli) + toolkit (manual)
+- **Owed:** a plain positional value, or a `--destroyed` value, that is no ITEM is refused quoting it ("`<value>` is not an item: …", `crates/mr-codec/src/lost_text.rs` `not_an_item`, `crates/mr-cli/src/lost_or_stolen.rs:236`, spec §5f step 2), so an ms1 string or seed words typed there, or after an attached `--held=VALUE` or after `--`, reach stderr. Reproduction (fixture N): `mr lost-or-stolen <N's strings> ms1@2 --network testnet --height 1000000 --time 1900000000 --held @0 -- ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw`, and `mr lost-or-stolen <N's strings> ms1@2 --held=@0 ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw --network testnet --height 1000000 --time 1900000000`: exit 2, stderr "mr: `ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw` is not an item: …". The toolkit manual's Secrets row (`45-mr.md` L47, "A usage error never echoes a value at all") is false for this refusal until it is fixed.
+
+### `xr-held-position-r1-nits`
+
+- **Status:** `deferred-minor`
+- **Owning phase:** mr minors batch
+- **Source:** `design/FIX_xr_held_value_position.md` review r1 N-1, N-3, N-4, N-5, N-6
+- **Tier:** mr
+- **Owed:** (one line per Nit, in the review's words)
+  - N-1: New spec words "the value itself is never printed, whole or in part": a value such as `@0,` or `none,` shares characters with the fixed tail ("`--held @0,@2`, or `--held none`"); read literally the clause is false. No change asked.
+  - N-3: Cells no row pins (all measured correct): a bad middle value, a bad element mid-list, `--held=VALUE` (value 1; across `--held=` flags value 2; `--held=` empty), a flag between two `--held`s, a quoted phrase, spaced 12 words, `@0,MS1`, upper-case card strings, `@300`.
+  - N-4: Rows assert "has the line" (`v_refused`), not "the only stderr line"; an extra stderr line carrying an empty value is not caught (plant p3 leaves `held_position_empty_value` green). The FIX says so.
+  - N-5: The FIX's "Texts are matched ignoring line breaks" leaves the manual prose's re-wrap to the toolkit PR's author; harmless.
+  - N-6: Gate `need_clean_built() { :; }` is defined and never called.
+
 ### `xr-s6-n1-n7-help-vs-manual`
 
 - **Status:** `deferred-minor`
```

Gate: `scripts/xr-held-value-position-fix-gate.sh` (stages `apply`, `red`, `green`, `suite`, `built`;
`XR_GATE_BREAK=1` is the self-test: with it `green` must FAIL). Its header states what it does not
cover. Results on the base `499b6fff`, pasted from the run (stages `apply red green`, run again on the folded
document; self-test `XR_GATE_BREAK=1 ... green` below was run again and fails as stated):

~~~text
$ bash scripts/xr-held-value-position-fix-gate.sh apply red green
cargo: cargo 1.85.0 (d73d2caf9 2024-12-31)
extracted 7 blocks, 19 RED rows (17 FAIL on the base, 2 PASS)
apply: H-spec applies alone
apply: H-code applies alone
apply: H-tests applies alone
apply: H-update applies alone
apply: H-trace applies alone
apply: H-wording applies alone
apply: H-followups applies alone
4536 rows with a Quote column: 3865 quote spec text, 671 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
854 printed-command rows (listed "printed"): 224 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 66 rows listed 
apply: cargo fmt clean
red row  1 held_position_one_bad_value: ok (fail)
red row  2 held_position_secret_string_not_echoed: ok (fail)
red row  3 held_position_bad_first: ok (fail)
red row  4 held_position_bad_last: ok (fail)
red row  5 held_position_counts_across_flags: ok (fail)
red row  6 held_position_first_bad_of_several: ok (fail)
red row  7 held_position_list_bad_element: ok (fail)
red row  8 held_position_empty_value: ok (fail)
red row  9 held_position_seat_out_of_range_unchanged: ok (pass)
red row 10 held_position_none_with_seats_unchanged: ok (pass)
red row 11 held_position_bad_value_before_none_rule: ok (fail)
red row 12 held_position_card_string_after_held: ok (fail)
red row 13 held_position_item_after_held: ok (fail)
red row 14 fj3_refuse_held_value: ok (fail)
red row 15 fj3_held_takes_item: ok (fail)
red row 16 fj3_refuse_step2_order: ok (fail)
red row 17 fj3_refuse_steps_order: ok (fail)
red row 18 fj3_refuse_remedies_run: ok (fail)
red row 19 fj3_held_hot_seat: ok (fail)
green row  1 held_position_one_bad_value: ok (pass)
green row  2 held_position_secret_string_not_echoed: ok (pass)
green row  3 held_position_bad_first: ok (pass)
green row  4 held_position_bad_last: ok (pass)
green row  5 held_position_counts_across_flags: ok (pass)
green row  6 held_position_first_bad_of_several: ok (pass)
green row  7 held_position_list_bad_element: ok (pass)
green row  8 held_position_empty_value: ok (pass)
green row  9 held_position_seat_out_of_range_unchanged: ok (pass)
green row 10 held_position_none_with_seats_unchanged: ok (pass)
green row 11 held_position_bad_value_before_none_rule: ok (pass)
green row 12 held_position_card_string_after_held: ok (pass)
green row 13 held_position_item_after_held: ok (pass)
green row 14 fj3_refuse_held_value: ok (pass)
green row 15 fj3_held_takes_item: ok (pass)
green row 16 fj3_refuse_step2_order: ok (pass)
green row 17 fj3_refuse_steps_order: ok (pass)
green row 18 fj3_refuse_remedies_run: ok (pass)
green row 19 fj3_held_hot_seat: ok (pass)
[the `suite` stage was not re-run in the fold of review r1: no code or test block changed; its result below is the
earlier run of the six-block document on the base 499b6fff]
     Summary [ 522.621s] 4635 tests run: 4635 passed, 34 skipped
suite: no test failed
GATE: PASS (apply red green)
exit 0

$ XR_GATE_BREAK=1 bash scripts/xr-held-value-position-fix-gate.sh green
XR_GATE_BREAK: held_position_one_bad_value expects position 9
green row  1 held_position_one_bad_value: BAD: failed but was expected to pass (fail)
GATE: FAIL (green)
~~~

## 9. Not in this FIX, and the points for the coordinator

Not in this FIX:

- Other places a typed value reaches stderr. Seen while reading the code, not changed: a plain
  positional value that is no ITEM, or a `--destroyed` value that is none, is refused as
  "`<value>` is not an item: …" with the value quoted (`lost_text::not_an_item`,
  `lost_or_stolen.rs:236`), so an ms1 string typed there reaches stderr the same way. The ruling
  is on `--held` only; whether the same position naming applies is filed, by ruling, under the
  FOLLOWUPS entry `xr-held-not-an-item-echo` (**Q-1**). Nothing in this FIX touches it.
- The toolkit manual PR itself and the `ci/toolkit-manual.rev` bump (section 7): built with the code.
- The refugium-wallet pin bump (section 3.1).
- Grading: nothing here is graded Critical or Important for the secret handling, as the brief says.

Points the ruling does not decide (the text or choice proposed is what the build carries):

- **P-1 (proposed).** The full line: "`--held` value <k> (not echoed): " followed by today's tail
  unchanged ("give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held`
  reads every value up to the next flag, so give the card's strings and the items before it"). The
  ruling gives the phrase "`--held` value <k> (not echoed)" as the replacement of
  "`--held <value>`"; the colon and the tail are carried over.
- **P-2 (proposed).** <k> counts from 1 (as `sibling <k>:` and `position <p>` do).
- **P-3.** <k> counts over every `--held` flag in the order typed (a repeated flag continues the
  count). Not a proposal: it is what the code's single appended list holds; stated so a row pins it
  (row 5).
- **P-4 (proposed).** A list with a bad element is named by its value's position, never by the
  element's.
- **P-5 (proposed).** An empty value is a bad value, named by position; the spec clause "(an empty
  value is one)" is new words in the spec only (no holder sees it).
- **P-6 (proposed).** The `mr1…` special case goes; a card string or an ITEM typed after `--held` is
  named by position.
- **P-7 (proposed).** `lost_text::held_value` changes its parameter from the value's text to its
  position, a signature change of a public mr-codec function with no other caller in this repo.
- **Q-1.** Whether `not_an_item` (and the `--destroyed` value's use of it) is to name its value by
  position too, as above.

Counts: 0 STOPs.
