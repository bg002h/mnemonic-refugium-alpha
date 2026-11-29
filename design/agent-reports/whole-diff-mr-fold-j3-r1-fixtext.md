# J3 build whole-diff r1: exact fix text (0 C / 2 I)

Author: fix-text agent (Opus, medium), per the coordinator brief
`coordinator/briefs/whole-diff-fold-j3-r1-fixtext.md`. Base: `build/fold-j3`
at `e4afc680` (code head `ca507a41`); toolkit `build/mr-fold-j3-manual` at
`4c14df16`. Inputs: `whole-diff-mr-fold-j3-r1-s4.md` I-1 and
`whole-diff-mr-fold-j3-r1-s3.md` I-1, read in full; nothing else re-reviewed.

Every old/new pair below was extracted mechanically from the measured
worktree's `git diff -U3` against `e4afc680` (toolkit: against `4c14df16`);
each `old` occurs exactly once in the file as it stands at the base, and
applying the pairs in the order given reproduces the measured tree byte for
byte (checked). Apply each pair as an exact string replacement (the Edit
tool), in order. Do not reformat: the Rust is already `cargo fmt` output.

## Decided

- Decided: the reviewer's wording, with one addition: after "each other
  card in the kit with `--card OTHER_CARD`" the page adds "(its strings in
  one quoted value)", the same gloss step 1 of the same page gives
  OTHER_CARD. The KIT_PLATES gloss is the reviewer's text verbatim.
- Decided: the erratum is recorded in the J3 spec's usual form for
  plan-owned errata (an inline "(plan-owned erratum, <source>)" note, as
  J3-PLAN-OPEN Q1 to Q9 and the J3 plan review r1 errata are), placed
  outside the quoted page body so the printed page is unchanged by it: in
  the page's heading parenthetical (the generator and `spec_page_of` read
  the heading up to the line ending "body:", measured) and in Build impact
  (6). No new numbered E-entry: J3's plan-owned errata carry none.
- Decided: a single-card kit (the RV leg) fills the page's command with
  `--card OTHER_CARD` left out ("each other card" with none is no flag);
  the row's helper drops the pair through `p_fill`'s `drop`.
- Decided: s3 I-1 gets a new row, `fj3_od_at43_older_epoch_above_e_s`
  (class O), not a leg of `fj3_od_at43_reads_e_s`, so the mutation names
  exactly one row. TRACE's FJ3 count goes 188 to 189 (O 125 to 126), the
  Total 3,517 to 3,518 (O 878 to 879), with a count paragraph after the J3
  build's, as the J2 whole-diff r1 fold did.
- Decided: the two `mr-fold-j3-build` lines are added and closed in the fix
  commit itself, as "`resolved` (the commit `fix: J3 whole-diff r1 (0 C / 2
  I)`)" (a commit cannot name its own hash).

Every chain shape the page reaches, measured with step 3's new command
(fixtures N, S, A, SA; seed C's words; E = 0, S = 0; the tip H = 1,000,000,
T = 1,900,000,000):

| CARD | `--card` | KIT_PLATES | result |
|---|---|---|---|
| N (retired base, kit N+S) | S | N@0, N@2 (K=1) | exit 0, "path @1: your seeds sign it; opens 328 days after each UTXO confirms" |
| N (kit N+S) | S | N@0, N@2 (K=0) | exit 0, "path 2 of @0, @1, @2: … open now" |
| N (kit N+S) | S | N@0, N@2, S@2 (K=1) | exit 0, warning "plate at m/270028'/1'/34': no seat of this card" |
| N (kit N+S) | S | RV@0, N@2 (K=1) | exit 1, "mr: the mk1 plates are not bound to this card…" (unchanged) |
| A (retired addendum, kit N+A+SA) | N, SA | N@0, A@3 | exit 0, "path @0, @3: nothing you gave signs it: it needs @0, @3; open now" |
| A | N, SA | N@0, N@2, A@3 (the reviewer's failing run, now with `--card`) | exit 0 |
| A | N, SA | N@0, N@2, A@3, SA@2 (every kit plate) | exit 0, surplus set aside with a warning |
| A | SA, N (order swapped) | N@0, A@3 | exit 0 |
| A | none (the page before the fix) | N@0, A@3 | exit 1, AT10 "give the parent card with `--card`" |
| N (kit N+A+SA) | A, SA | N@0, N@2 (K=1 / K=0) | exit 0 both; with every kit plate also exit 0 |
| RV (one card) | none | RV@0, RV@2 (K=0, H 600000000) | exit 0 (unchanged leg) |

## I-1 (s4): the heir page's step 3 command

Edits, in order:

**S4-1 Build impact (6) note** — file `design/SPEC_refugium_mr1.md`

old:

````text
> `scripts/fold-i-clean-procedures.py`, extended to read §5f), the list
> of 27 lines, the test `fi_help_prints_the_thirteen_procedures_word_for_word`
> extended to them (the heir page's `mr member` command, review r3
> I-3); rows `fj3_proc_*`;
> (7) mr-cli `mr procedure replacing-a-seat`: the first paragraph's
> clause (*What J3 changes*, item 2); row
> `fj3_proc_replacing_a_seat_clause`;
````

new:

````text
> `scripts/fold-i-clean-procedures.py`, extended to read §5f), the list
> of 27 lines, the test `fi_help_prints_the_thirteen_procedures_word_for_word`
> extended to them (the heir page's `mr member` command, review r3
> I-3; its `--card OTHER_CARD` and KIT_PLATES gloss, plan-owned
> erratum, J3 build whole-diff review r1 s4 I-1); rows `fj3_proc_*`;
> (7) mr-cli `mr procedure replacing-a-seat`: the first paragraph's
> clause (*What J3 changes*, item 2); row
> `fj3_proc_replacing_a_seat_clause`;
````

**S4-2 page heading (the erratum note)** — file `design/SPEC_refugium_mr1.md`

old:

````text
  still be spent, by whom and by which path, from which height, or never;
  sweep each shape it lists, then make the successor it prints. In the
  journal write the item, your reason and the route you took."
- **An heir finds a chain in the kit** (procedure 7; AT56; walk J-G3),
  body:
  "An heir finds a chain in the kit: several cards of one set, one live
  and others retired. 1. Run `mr export MR1_CARD --card OTHER_CARD
  --network NET --seeds \"YOUR_SEED\" --keys KIT_PLATES --height H --time
````

new:

````text
  still be spent, by whom and by which path, from which height, or never;
  sweep each shape it lists, then make the successor it prints. In the
  journal write the item, your reason and the route you took."
- **An heir finds a chain in the kit** (procedure 7; AT56; walk J-G3;
  step 3's `--card OTHER_CARD` and its KIT_PLATES gloss: plan-owned
  erratum, J3 build whole-diff review r1 s4 I-1), body:
  "An heir finds a chain in the kit: several cards of one set, one live
  and others retired. 1. Run `mr export MR1_CARD --card OTHER_CARD
  --network NET --seeds \"YOUR_SEED\" --keys KIT_PLATES --height H --time
````

**S4-3 page body, step 3** — file `design/SPEC_refugium_mr1.md`

old:

````text
  mk1 plates (one quoted value each). 2. Read which card is live, which
  are retired, and which shapes were carried: `export` names each. 3.
  Run its scans. A late deposit can sit on a retired card: sweep it off
  that card: run `mr member CARD --network NET --shape K --epoch E
  --slot S --for-spend --seeds \"YOUR_SEED\" --keys KIT_PLATES --height
  H --time T`, CARD the strings of the card that holds it, E, S and K
  the epoch, slot and shape where `export` found it (`--shape K` only on
  a card with two or more shapes), KIT_PLATES here the mk1 plates your
  kit holds for that card (`member` refuses a plate of another card),
  and send it where that run's step (3) says DESTINATION is: when it
  names a wallet of your own (you sign by an heir's path, after the
  owner), or offers one \"if you are an heir spending after the
````

new:

````text
  mk1 plates (one quoted value each). 2. Read which card is live, which
  are retired, and which shapes were carried: `export` names each. 3.
  Run its scans. A late deposit can sit on a retired card: sweep it off
  that card: run `mr member CARD --card OTHER_CARD --network NET
  --shape K --epoch E --slot S --for-spend --seeds \"YOUR_SEED\" --keys
  KIT_PLATES --height H --time T`, CARD the strings of the card that
  holds it, each other card in the kit with `--card OTHER_CARD` (its
  strings in one quoted value), E, S and K the epoch, slot and shape
  where `export` found it (`--shape K` only on a card with two or more
  shapes), KIT_PLATES here the mk1 plates your kit holds for that
  card's seats (with the other cards given, `member` takes a base
  card's plate for an addendum's seat),
  and send it where that run's step (3) says DESTINATION is: when it
  names a wallet of your own (you sign by an heir's path, after the
  owner), or offers one \"if you are an heir spending after the
````

**S4-4 regenerate** `crates/mr-codec/src/fold_j_pages.in` (never hand-edit it):

```sh
python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > /dev/null
git diff --stat -- crates/mr-codec/src/fold_j_pages.in
```

Expected: ` crates/mr-codec/src/fold_j_pages.in | 15 +++++++++------` and
`git diff -- crates/mr-codec/src/fold_j_pages.in` exactly:

````diff
diff --git c/crates/mr-codec/src/fold_j_pages.in w/crates/mr-codec/src/fold_j_pages.in
index 25beb002..f377e27a 100644
--- c/crates/mr-codec/src/fold_j_pages.in
+++ w/crates/mr-codec/src/fold_j_pages.in
@@ -368,12 +368,15 @@ YOUR_SEED your seed's words or its ms1 plate and KIT_PLATES the kit's
 mk1 plates (one quoted value each). 2. Read which card is live, which
 are retired, and which shapes were carried: `export` names each. 3.
 Run its scans. A late deposit can sit on a retired card: sweep it off
-that card: run `mr member CARD --network NET --shape K --epoch E
---slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height
-H --time T`, CARD the strings of the card that holds it, E, S and K
-the epoch, slot and shape where `export` found it (`--shape K` only on
-a card with two or more shapes), KIT_PLATES here the mk1 plates your
-kit holds for that card (`member` refuses a plate of another card),
+that card: run `mr member CARD --card OTHER_CARD --network NET
+--shape K --epoch E --slot S --for-spend --seeds "YOUR_SEED" --keys
+KIT_PLATES --height H --time T`, CARD the strings of the card that
+holds it, each other card in the kit with `--card OTHER_CARD` (its
+strings in one quoted value), E, S and K the epoch, slot and shape
+where `export` found it (`--shape K` only on a card with two or more
+shapes), KIT_PLATES here the mk1 plates your kit holds for that
+card's seats (with the other cards given, `member` takes a base
+card's plate for an addendum's seat),
 and send it where that run's step (3) says DESTINATION is: when it
 names a wallet of your own (you sign by an heir's path, after the
 owner), or offers one "if you are an heir spending after the
````

**S4-5 fj3_proc_page_heir_chain, hunk 1 of 5** — file `crates/mr-cli/tests/fj3_pages.rs`

old:

````text
        "{t}"
    );
    // Run what you print (review r3 I-3): step 3's `mr member` for Bob's
    // kit, CARD = N's strings, E = 0, S = 0, YOUR_SEED seed C's words,
    // KIT_PLATES the B-plate and the F-plate (one value each), the tip.
    let cmd = backticked_command(&p, "mr member CARD");
    assert_eq!(
        shell_words(&cmd),
````

new:

````text
        "{t}"
    );
    // Run what you print (review r3 I-3): step 3's `mr member` for Bob's
    // kit, CARD = N's strings, OTHER_CARD S's strings, E = 0, S = 0,
    // YOUR_SEED seed C's words, KIT_PLATES the B-plate and the F-plate
    // (one value each), the tip.
    let cmd = backticked_command(&p, "mr member CARD");
    assert_eq!(
        shell_words(&cmd),
````

**S4-6 fj3_proc_page_heir_chain, hunk 2 of 5** — file `crates/mr-cli/tests/fj3_pages.rs`

old:

````text
            "mr",
            "member",
            "CARD",
            "--network",
            "NET",
            "--shape",
````

new:

````text
            "mr",
            "member",
            "CARD",
            "--card",
            "OTHER_CARD",
            "--network",
            "NET",
            "--shape",
````

**S4-7 fj3_proc_page_heir_chain, hunk 3 of 5** — file `crates/mr-cli/tests/fj3_pages.rs`

old:

````text
            "T",
        ])
    );
    let member =
        |card: &Made, k: &str, plates: Vec<String>, tip: Vec<(&'static str, Vec<String>)>| {
            let mut fill = vec![
                ("CARD", card.strings.clone()),
                ("NET", s(&["testnet"])),
                ("K", s(&[k])),
                ("E", s(&["0"])),
                ("S", s(&["0"])),
                ("YOUR_SEED", vec![words('C', 1)]),
                ("KIT_PLATES", plates),
            ];
            fill.extend(tip);
            run(&p_fill(&cmd, &fill, &[]))
        };
    // K = 1: exit 0, the path list holds the heir's path; its step (3)'s
    // DESTINATION is a wallet of the heir's own.
````

new:

````text
            "T",
        ])
    );
    // `others`: each other card of the kit, filled as "--card OTHER_CARD"
    // once per card (the page's "each other card in the kit with `--card
    // OTHER_CARD`"); none drops the flag. `k`: `None` drops `--shape K`
    // (a card with one shape).
    let member_on = |card: &Made,
                     others: &[&Made],
                     k: Option<&str>,
                     plates: Vec<String>,
                     tip: Vec<(&'static str, Vec<String>)>| {
        let mut other = Vec::new();
        for (i, c) in others.iter().enumerate() {
            if i > 0 {
                other.push("--card".to_owned());
            }
            other.push(c.value());
        }
        let mut fill = vec![
            ("CARD", card.strings.clone()),
            ("NET", s(&["testnet"])),
            ("E", s(&["0"])),
            ("S", s(&["0"])),
            ("YOUR_SEED", vec![words('C', 1)]),
            ("KIT_PLATES", plates),
        ];
        let mut drop = Vec::new();
        if others.is_empty() {
            drop.push("--card");
        } else {
            fill.push(("OTHER_CARD", other));
        }
        match k {
            Some(k) => fill.push(("K", s(&[k]))),
            None => drop.push("--shape"),
        }
        fill.extend(tip);
        run(&p_fill(&cmd, &fill, &drop))
    };
    let member =
        |card: &Made, k: &str, plates: Vec<String>, tip: Vec<(&'static str, Vec<String>)>| {
            member_on(card, &[&s_card], Some(k), plates, tip)
        };
    // K = 1: exit 0, the path list holds the heir's path; its step (3)'s
    // DESTINATION is a wallet of the heir's own.
````

**S4-8 fj3_proc_page_heir_chain, hunk 4 of 5** — file `crates/mr-cli/tests/fj3_pages.rs`

old:

````text
    // The page's command on RV (Q1's fixture) with K = 0, KIT_PLATES RV's
    // @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0,
    // the both-destinations form.
    let o = member(
        &rv,
        "0",
        vec![rv.plate(0), rv.plate(2)],
        vec![("H", s(&["600000000"])), ("T", s(&["1900000000"]))],
    );
````

new:

````text
    // The page's command on RV (Q1's fixture) with K = 0, KIT_PLATES RV's
    // @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0,
    // the both-destinations form.
    // (RV is a kit of one card: `--card OTHER_CARD` left out.)
    let o = member_on(
        &rv,
        &[],
        Some("0"),
        vec![rv.plate(0), rv.plate(2)],
        vec![("H", s(&["600000000"])), ("T", s(&["1900000000"]))],
    );
````

**S4-9 fj3_proc_page_heir_chain, hunk 5 of 5** — file `crates/mr-cli/tests/fj3_pages.rs`

old:

````text
        &err(&o),
        "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own",
    );
}

#[test]
````

new:

````text
        &err(&o),
        "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own",
    );
    // (Whole-diff r1 s4 I-1; plan-owned erratum) the chain N, A and SA
    // (SA supersedes N and A, so A is a retired addendum): step 3's
    // command with CARD = A's strings, `--card` N and `--card` SA, no
    // `--shape` (A has one shape), KIT_PLATES the plates the kit holds for
    // A's seats, N's @0 plate (a base card's plate for the addendum's
    // seat @0) and A's @3 plate: exit 0, its path list prints.
    let a = a(&n);
    let sa = sa(&n, &a);
    let o = member_on(
        &a,
        &[&n, &sa],
        None,
        vec![n.plate(0), a.plate(3)],
        p_tip_fill(),
    );
    exit(&o, 0);
    has_line(
        &err(&o),
        "  path @0, @3: nothing you gave signs it: it needs @0, @3; open now",
    );
    // The same without `--card OTHER_CARD` (the page before the erratum):
    // `member` refuses N's plate at A's seat @0, exit 1.
    let o = member_on(&a, &[], None, vec![n.plate(0), a.plate(3)], p_tip_fill());
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`",
    );
    // CARD = N's strings in the same chain, `--card` A and `--card` SA,
    // K = 1, KIT_PLATES the B-plate and the F-plate: exit 0, the heir's
    // path (the added cards leave a base card's run as it was).
    let o = member_on(
        &n,
        &[&a, &sa],
        Some("1"),
        vec![n.plate(0), n.plate(2)],
        p_tip_fill(),
    );
    exit(&o, 0);
    has_line(
        &err(&o),
        "  path @1: your seeds sign it; opens 328 days after each UTXO confirms",
    );
}

#[test]
````

TRACE (the heir row's text; the pairs touch rows and the count table, in file order, shared with I-2):

**T-1 TRACE hunk 1 of 4 (both Importants)** — file `design/TRACE_mr_v0_1.md`

old:

````text
| §5f | L23180 | "its gone seats its new seats that are gone" | (review r1 I-4; J3-OPEN-R1 Q2 option A) AH alone, `--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "shape 0: never spendable again: its funds are lost" (AH's shape 0, `wsh(multi(2,@0,@3))`); "then make a successor replacing seats @3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone"; AT47 is "next:" then "card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command" and nothing else | O | FJ3 | fj3_addendum_alone_gone_seat | |
| §5f | L23127 | "it is read instead at the members (e_s, s)" | (review r1 I-5; J3-OPEN-R1 Q3 option D, Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first."; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (no `--shape`: OD has one shape), the next line "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; review r2 I-2, I-3), then AT48's line starting "E and S: " and ending "never to a card this run names in its sweep order" (review r3 I-4; (run what you print) `mr procedure a-seed-plate-or-signer-is-stolen` is `fj3_proc_page_seed_stolen`'s run); no line holds "as well" (B is in `T_c`) or "No path of it opens"; the same run with `--height 1051560` (member (1, 0)'s lock equal to the tip, so reached: e_0 = 2): AT48 holds "Its C path opens to you at height 1,104,120"; (run what you print) the AT48 command with S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: with E = 1, exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; with E = 0, exit 0, "path @1: your seeds sign it; open now"; each run's stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend" (review r3 I-4) | O | FJ3 | fj3_od_at48_reads_e_s | |
| §5f | L23155 | "A deposit at another epoch opens at another time" | (review r1 I-5; J3-OPEN-R1 Q4 option A; review r2 I-2, I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: no plain item is given, so shape 0 is not compromised; review r3 I-4; J3-OPEN-R3 Q1, option B), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "sweep shape 0"; no line holds "still spendable now"; AT47 follows with <R> = @0; (run what you print, review r2 I-2) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" | O | FJ3 | fj3_od_at43_reads_e_s | |
| §5f | L23195 | "when the shape of the line it follows is a compromised shape" | (J3-OPEN-R3 Q1, option B; review r3 I-4) OD, `signer@1 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; AT37 "you hold seats @1"; AT38 "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first." (`T_c` is {@1}; member (0, 0)'s lock, 999,000, is reached at the tip); AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)" (read at (e_0, 0), e_0 = 1; @0 is gone, @1 is held), "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once, with `--compromised`: it follows an AT43 line of a compromised shape), the line starting "E and S: " and ending "never to a card this run names in its sweep order" (the older-epoch line is the first to print the `mr member` command; review r2 N-2), "then make a successor replacing seats @0", the seat @0 "counted as gone" line as `fj3_od_at43_reads_e_s`'s; "sweep order: shape 0"; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."; exactly one line starts "E and S: "; no line holds "as well" (B is gone) or "No path of it opens"; exactly one line starts "a deposit at another epoch", and every `mr member` command the run prints holds `--for-spend --compromised`; no line starts "sweep shape 0"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (its two strings in one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", its stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend"; the same with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)", the same destination line and no line starting "migrate on spend" | O | FJ3 | fj3_od_at43_compromised_older_epoch | |
| §5f | L23199 | "after an AT43 line of a shape that is not compromised, `--for-spend` alone, also on a card that has a compromised shape" | (J3-OPEN-R3 Q1, option B, not C) OM, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; AT37 "you hold seats @1"; AT38 "EMERGENCY. Whoever holds the ms1 plate of F can spend shape 1 now without anyone else: F alone meets its threshold. Sweep shape 1 first." (`T_c` is {@2}: shape 1 is compromised, shape 0 is not); AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OM's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: shape 0 uses no seat of `T_c`, so it is not compromised, though shape 1 of the same card is), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "shape 1: frozen until height 1,051,560, then spendable by F (its F path)", "then make a successor replacing seats @0"; "sweep order: shape 1"; AT48 "you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats." (<U> is {@1}; B is gone and F is in `T_c`); exactly one line starts "a deposit at another epoch"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OM's kit plates for seats @0 and @2 (one quoted value each) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" and no line holding "destination (§7a)"; with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)", a line starting "migrate on spend" and no line holding "destination (§7a)" | O | FJ3 | fj3_om_at43_not_compromised_older_epoch | |
| §5f | L23147 | "e_s is the slot's last valid epoch E_s" | (review r2 I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1` with `--height 499951080` in place of H (slot 0's last valid epoch, 9,493, has its lock, height 499,951,080, reached at this tip, so no valid member has its lock unreached and e_0 = 9,493): exit 0; "shape 0: still spendable now by C (its C path)", then "sweep shape 0 now by its C path"; no line starts "shape 0: frozen" or "a deposit at another epoch" (every valid member's lock is reached, so none changes the line); (run what you print) `mr member <OD's strings> --network testnet --epoch 9493 --slot 0 --for-spend --height 499951080 --time T --seeds "<seed C's words>" --keys <OD's kit plate for seat @0, one quoted value>`: exit 0, "path @1: your seeds sign it; open now"; the same with `--epoch 9494`: exit 1, "mr: epoch 9494 does not exist on this card: the last valid epoch is 9,493 (spec §5)" | O | FJ3 | fj3_od_e_s_past_slot_end | |
````

new:

````text
| §5f | L23180 | "its gone seats its new seats that are gone" | (review r1 I-4; J3-OPEN-R1 Q2 option A) AH alone, `--destroyed ms1@3 --destroyed signer@3 --held @0`: exit 0; "shape 0: never spendable again: its funds are lost" (AH's shape 0, `wsh(multi(2,@0,@3))`); "then make a successor replacing seats @3"; "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone"; AT47 is "next:" then "card <dAH> is an addendum of set <HN's set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command" and nothing else | O | FJ3 | fj3_addendum_alone_gone_seat | |
| §5f | L23127 | "it is read instead at the members (e_s, s)" | (review r1 I-5; J3-OPEN-R1 Q3 option D, Q4 option A) OD, `signer@0 --held @1`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first."; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (no `--shape`: OD has one shape), the next line "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; review r2 I-2, I-3), then AT48's line starting "E and S: " and ending "never to a card this run names in its sweep order" (review r3 I-4; (run what you print) `mr procedure a-seed-plate-or-signer-is-stolen` is `fj3_proc_page_seed_stolen`'s run); no line holds "as well" (B is in `T_c`) or "No path of it opens"; the same run with `--height 1051560` (member (1, 0)'s lock equal to the tip, so reached: e_0 = 2): AT48 holds "Its C path opens to you at height 1,104,120"; (run what you print) the AT48 command with S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: with E = 1, exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; with E = 0, exit 0, "path @1: your seeds sign it; open now"; each run's stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend" (review r3 I-4) | O | FJ3 | fj3_od_at48_reads_e_s | |
| §5f | L23155 | "A deposit at another epoch opens at another time" | (review r1 I-5; J3-OPEN-R1 Q4 option A; review r2 I-2, I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; no AT38 or AT39; AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: no plain item is given, so shape 0 is not compromised; review r3 I-4; J3-OPEN-R3 Q1, option B), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone"; no line starts "sweep shape 0"; no line holds "still spendable now"; AT47 follows with <R> = @0; (run what you print, review r2 I-2) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" | O | FJ3 | fj3_od_at43_reads_e_s | |
| §5f | L23386 | "after the first AT43 or AT48 line that a valid member (e, s), e ≠ e_s, could change, print once, right after that line" | (J3 whole-diff r1 s3 I-1: the upper range of `gone::could_change`, members above e_s) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1 --network testnet --height 990000 --time 1900000000` (a tip below every lock, so e_s = 0): exit 0; the line "shape 0: frozen until height 999,000, then spendable by C (its C path)", next the line "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths", next the line starting "E and S: "; exactly one line starts "a deposit at another epoch"; (run what you print) that line's command with E = 0, S = 0, H 990000, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; opens 2030-05-12 (56 days)"; the same with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-04-06 (1.1 years)" | O | FJ3 | fj3_od_at43_older_epoch_above_e_s | |
| §5f | L23195 | "when the shape of the line it follows is a compromised shape" | (J3-OPEN-R3 Q1, option B; review r3 I-4) OD, `signer@1 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; AT37 "you hold seats @1"; AT38 "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first." (`T_c` is {@1}; member (0, 0)'s lock, 999,000, is reached at the tip); AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)" (read at (e_0, 0), e_0 = 1; @0 is gone, @1 is held), "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once, with `--compromised`: it follows an AT43 line of a compromised shape), the line starting "E and S: " and ending "never to a card this run names in its sweep order" (the older-epoch line is the first to print the `mr member` command; review r2 N-2), "then make a successor replacing seats @0", the seat @0 "counted as gone" line as `fj3_od_at43_reads_e_s`'s; "sweep order: shape 0"; AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."; exactly one line starts "E and S: "; no line holds "as well" (B is gone) or "No path of it opens"; exactly one line starts "a deposit at another epoch", and every `mr member` command the run prints holds `--for-spend --compromised`; no line starts "sweep shape 0"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (its two strings in one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", its stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend"; the same with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)", the same destination line and no line starting "migrate on spend" | O | FJ3 | fj3_od_at43_compromised_older_epoch | |
| §5f | L23199 | "after an AT43 line of a shape that is not compromised, `--for-spend` alone, also on a card that has a compromised shape" | (J3-OPEN-R3 Q1, option B, not C) OM, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; AT37 "you hold seats @1"; AT38 "EMERGENCY. Whoever holds the ms1 plate of F can spend shape 1 now without anyone else: F alone meets its threshold. Sweep shape 1 first." (`T_c` is {@2}: shape 1 is compromised, shape 0 is not); AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)", "a deposit at another epoch may open sooner or later: run `mr member <OM's strings> --network testnet --shape 0 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once; no `--compromised`: shape 0 uses no seat of `T_c`, so it is not compromised, though shape 1 of the same card is), the line starting "E and S: " (the older-epoch line is the first to print the `mr member` command), "shape 1: frozen until height 1,051,560, then spendable by F (its F path)", "then make a successor replacing seats @0"; "sweep order: shape 1"; AT48 "you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats." (<U> is {@1}; B is gone and F is in `T_c`); exactly one line starts "a deposit at another epoch"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OM's kit plates for seats @0 and @2 (one quoted value each) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", and its stderr holds a line starting "migrate on spend" and no line holding "destination (§7a)"; with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)", a line starting "migrate on spend" and no line holding "destination (§7a)" | O | FJ3 | fj3_om_at43_not_compromised_older_epoch | |
| §5f | L23147 | "e_s is the slot's last valid epoch E_s" | (review r2 I-3) OD, `--destroyed ms1@0 --destroyed signer@0 --held @1` with `--height 499951080` in place of H (slot 0's last valid epoch, 9,493, has its lock, height 499,951,080, reached at this tip, so no valid member has its lock unreached and e_0 = 9,493): exit 0; "shape 0: still spendable now by C (its C path)", then "sweep shape 0 now by its C path"; no line starts "shape 0: frozen" or "a deposit at another epoch" (every valid member's lock is reached, so none changes the line); (run what you print) `mr member <OD's strings> --network testnet --epoch 9493 --slot 0 --for-spend --height 499951080 --time T --seeds "<seed C's words>" --keys <OD's kit plate for seat @0, one quoted value>`: exit 0, "path @1: your seeds sign it; open now"; the same with `--epoch 9494`: exit 1, "mr: epoch 9494 does not exist on this card: the last valid epoch is 9,493 (spec §5)" | O | FJ3 | fj3_od_e_s_past_slot_end | |
````

**T-2 TRACE hunk 2 of 4 (both Importants)** — file `design/TRACE_mr_v0_1.md`

old:

````text
| §5f | L23550 | "A root plate found again is still treated as stolen: its words may have been copied." | `mr procedure the-root-plate-is-stolen` prints its four paragraphs exactly; (run what you print) its step 1 command for RN (LETTERS = B,D, no `--card`, SEATS = `@0`): exit 0 | O | FJ3 | fj3_proc_page_root_stolen | |
| §5f | L23563 | "A card copy or an mk1 plate copy is lost or stolen: this is privacy only" | `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` prints its three paragraphs exactly | O | FJ3 | fj3_proc_page_copy | |
| §5f | L23599 | "If a signer dies before the sweep, run `mr lost-or-stolen` again with it named `--destroyed signer@I`" | `mr procedure a-lost-item-kept-as-lost` prints its five paragraphs exactly; (run what you print) its `--destroyed root` command for RN (LETTERS = B,D, SEATS = `@0`): exit 0; N with `--destroyed signer@1 --held @0`: exit 0 | O | FJ3 | fj3_proc_page_kept_as_lost | |
| §5f | L23606 | "An heir finds a chain in the kit: several cards of one set, one live and others retired." | `mr procedure an-heir-finds-a-chain-in-the-kit` prints its paragraph exactly; (run what you print) for Bob's kit after S: `mr export <S's strings> --card <N's strings> --network testnet --seeds "<seed C's words>" --keys <B-plate> <F-plate> <H-plate> --height H --time T`: exit 0; stdout names S live and N retired, and shape 1 carried; (run what you print, review r3 I-3) step 3's command for Bob's kit with CARD = N's strings, NET testnet, E = 0, S = 0, YOUR_SEED seed C's words and KIT_PLATES the B-plate and the F-plate (one quoted value each), the tip: with K = 1, exit 0, its path list holds "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; with K = 0, exit 0, "path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2; open now"; with K = 1 and the H-plate (a plate of S, at a path no seat of N has) added to KIT_PLATES, exit 0, stderr holds "warning: plate at m/270028'/1'/34': no seat of this card" and the K = 1 path line (§2's surplus-plate test sets it aside; J3 plan E800); with K = 1 and RV's @0 plate (another card's plate at seat @0's path) in the B-plate's place, exit 1, stderr starts "mr: the mk1 plates are not bound to this card"; (review r4 I-3; J3 plan must-decide `mr-fold-j3-r4-heir-page-destination`, option B) the page holds "sweep it off that card: run" and "or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set", and no line holds "sweep it to the live card"; (run what you print) the K = 1 run's stderr holds "DESTINATION is an address of a wallet of your own, never this card's", the K = 0 run's "DESTINATION is the address `mr address` gave", and the page's command on RV (Q1's fixture) with K = 0, E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0, stderr holds "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own" | O | FJ3 | fj3_proc_page_heir_chain | |
| §5f | L23620 | "Pre-print three pages at the front of the journal." | `mr procedure the-journal-first-pages` prints its five paragraphs exactly | O | FJ3 | fj3_proc_page_journal_first | |
| §5f | L22772 | "`mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace" | `mr procedure replacing-a-seat`'s first paragraph holds "(choose word 1 from a free letter's words; `mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace, and `mr create` lists the free letters when it refuses a used one)" and no longer "`mr create` lists them when it refuses a used one" | O | FJ3 | fj3_proc_replacing_a_seat_clause | |
| §5c | L20130 | "If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`" | (AT66) `mr procedure a-forgotten-passphrase` opens with AT66 and holds the two routes (AT57 and the journal's page 1 give the same partial command; with two cards, the live card as the card is `fj3_at48_r_empty`'s re-run, review r2 I-1); (run what you print, r1 N3) `mr lost-or-stolen <RN's strings> --destroyed root --network testnet --height H --time T`: exit 2, AT33; with `--held @0`: exit 2, AT34; with `--root-letters B,D`: exit 0 | P | FJ3 | fj3_at66_completed_by_refusals | |
````

new:

````text
| §5f | L23550 | "A root plate found again is still treated as stolen: its words may have been copied." | `mr procedure the-root-plate-is-stolen` prints its four paragraphs exactly; (run what you print) its step 1 command for RN (LETTERS = B,D, no `--card`, SEATS = `@0`): exit 0 | O | FJ3 | fj3_proc_page_root_stolen | |
| §5f | L23563 | "A card copy or an mk1 plate copy is lost or stolen: this is privacy only" | `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` prints its three paragraphs exactly | O | FJ3 | fj3_proc_page_copy | |
| §5f | L23599 | "If a signer dies before the sweep, run `mr lost-or-stolen` again with it named `--destroyed signer@I`" | `mr procedure a-lost-item-kept-as-lost` prints its five paragraphs exactly; (run what you print) its `--destroyed root` command for RN (LETTERS = B,D, SEATS = `@0`): exit 0; N with `--destroyed signer@1 --held @0`: exit 0 | O | FJ3 | fj3_proc_page_kept_as_lost | |
| §5f | L23606 | "An heir finds a chain in the kit: several cards of one set, one live and others retired." | `mr procedure an-heir-finds-a-chain-in-the-kit` prints its paragraph exactly; (run what you print) for Bob's kit after S: `mr export <S's strings> --card <N's strings> --network testnet --seeds "<seed C's words>" --keys <B-plate> <F-plate> <H-plate> --height H --time T`: exit 0; stdout names S live and N retired, and shape 1 carried; (run what you print, review r3 I-3) step 3's command for Bob's kit with CARD = N's strings, OTHER_CARD S's strings (J3 whole-diff r1 s4 I-1), NET testnet, E = 0, S = 0, YOUR_SEED seed C's words and KIT_PLATES the B-plate and the F-plate (one quoted value each), the tip: with K = 1, exit 0, its path list holds "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; with K = 0, exit 0, "path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2; open now"; with K = 1 and the H-plate (a plate of S, at a path no seat of N has) added to KIT_PLATES, exit 0, stderr holds "warning: plate at m/270028'/1'/34': no seat of this card" and the K = 1 path line (§2's surplus-plate test sets it aside; J3 plan E800); with K = 1 and RV's @0 plate (another card's plate at seat @0's path) in the B-plate's place, exit 1, stderr starts "mr: the mk1 plates are not bound to this card"; (review r4 I-3; J3 plan must-decide `mr-fold-j3-r4-heir-page-destination`, option B) the page holds "sweep it off that card: run" and "or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set", and no line holds "sweep it to the live card"; (run what you print) the K = 1 run's stderr holds "DESTINATION is an address of a wallet of your own, never this card's", the K = 0 run's "DESTINATION is the address `mr address` gave", and the page's command on RV (Q1's fixture; a kit of one card, so `--card OTHER_CARD` left out) with K = 0, E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0, stderr holds "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own"; (J3 whole-diff r1 s4 I-1, plan-owned erratum: step 3's `--card OTHER_CARD` and KIT_PLATES gloss) the page's step 3 command is `mr member CARD --card OTHER_CARD --network NET --shape K --epoch E --slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height H --time T`; (run what you print) on the chain N, A, SA (A a retired addendum) with CARD = A's strings, `--card <N's strings> --card <SA's strings>`, no `--shape`, E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES N's @0 plate and A's @3 plate, the tip: exit 0, stderr holds "  path @0, @3: nothing you gave signs it: it needs @0, @3; open now"; the same without `--card`: exit 1, stderr holds "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`"; CARD = N's strings with `--card <A's strings> --card <SA's strings>`, K = 1, KIT_PLATES the B-plate and the F-plate: exit 0, "  path @1: your seeds sign it; opens 328 days after each UTXO confirms" | O | FJ3 | fj3_proc_page_heir_chain | |
| §5f | L23620 | "Pre-print three pages at the front of the journal." | `mr procedure the-journal-first-pages` prints its five paragraphs exactly | O | FJ3 | fj3_proc_page_journal_first | |
| §5f | L22772 | "`mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace" | `mr procedure replacing-a-seat`'s first paragraph holds "(choose word 1 from a free letter's words; `mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace, and `mr create` lists the free letters when it refuses a used one)" and no longer "`mr create` lists them when it refuses a used one" | O | FJ3 | fj3_proc_replacing_a_seat_clause | |
| §5c | L20130 | "If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`" | (AT66) `mr procedure a-forgotten-passphrase` opens with AT66 and holds the two routes (AT57 and the journal's page 1 give the same partial command; with two cards, the live card as the card is `fj3_at48_r_empty`'s re-run, review r2 I-1); (run what you print, r1 N3) `mr lost-or-stolen <RN's strings> --destroyed root --network testnet --height H --time T`: exit 2, AT33; with `--held @0`: exit 2, AT34; with `--root-letters B,D`: exit 0 | P | FJ3 | fj3_at66_completed_by_refusals | |
````

**T-3 TRACE hunk 3 of 4 (both Importants)** — file `design/TRACE_mr_v0_1.md`

old:

````text
| **FJ1** | fold J slice J1 build: link fields, the chain, `create --addendum-to` and `--supersedes`, the hot seat on a successor, the reading verbs' chain runs, seating in a chain run, kit notes, `mr procedure` | **194** | 11 | 66 | 5 | 73 | 12 | 2 | 25 | — | 0 |
| **FX** | export per-shape epoch axis (build defect after J1) | **6** | 0 | 1 | 0 | 1 | 0 | 0 | 4 | — | 0 |
| **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |
| **FJ3** | fold J slice J3 build: `mr lost-or-stolen` (its checks, what it computes, the triage AT36 to AT51, AT47, AT48, the older-epoch line), `member --for-spend` and the audited readers in card seats, the kit lines AT52, AT72, AT73, the destination rule, J3's pages | **188** | 0 | 47 | 3 | 125 | 9 | 1 | 3 | — | 0 |
| **Total** |  | **3517** | 123 | 1399 | 144 | 878 | 250 | 229 | 494 | — | 14 |

**Fold I, phase FI-4** (spec §3 *Shapes*, §6 *Guardrails*; plan §3 FI-4, D3a, D9) adds 29 rows (P +9, W +3, O +9, A +8) in a new phase row FI-4: the Total 2,872 to **2,901**. It retires no row.

````

new:

````text
| **FJ1** | fold J slice J1 build: link fields, the chain, `create --addendum-to` and `--supersedes`, the hot seat on a successor, the reading verbs' chain runs, seating in a chain run, kit notes, `mr procedure` | **194** | 11 | 66 | 5 | 73 | 12 | 2 | 25 | — | 0 |
| **FX** | export per-shape epoch axis (build defect after J1) | **6** | 0 | 1 | 0 | 1 | 0 | 0 | 4 | — | 0 |
| **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **75** | 0 | 37 | 0 | 34 | 3 | 1 | 0 | — | 0 |
| **FJ3** | fold J slice J3 build: `mr lost-or-stolen` (its checks, what it computes, the triage AT36 to AT51, AT47, AT48, the older-epoch line), `member --for-spend` and the audited readers in card seats, the kit lines AT52, AT72, AT73, the destination rule, J3's pages | **189** | 0 | 47 | 3 | 126 | 9 | 1 | 3 | — | 0 |
| **Total** |  | **3518** | 123 | 1399 | 144 | 879 | 250 | 229 | 494 | — | 14 |

**Fold I, phase FI-4** (spec §3 *Shapes*, §6 *Guardrails*; plan §3 FI-4, D3a, D9) adds 29 rows (P +9, W +3, O +9, A +8) in a new phase row FI-4: the Total 2,872 to **2,901**. It retires no row.

````

**T-4 TRACE hunk 4 of 4 (both Importants)** — file `design/TRACE_mr_v0_1.md`

old:

````text

**Fold J, slice J3 build** (spec "Fold J, slice J3"; plan `design/PLAN_build_fold-j3.md`; RED `9f1fdba0`, last GREEN `ca507a41`) adds 188 rows (P +47, W +3, O +125, F +9, V +1, A +3) in a new phase row FJ3: the rows of section "Fold J, slice J3", the plan's among them: the Total 3,329 to **3,517**. It retires no row; it rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: 3,517 = D 123 + P 1,399 + W 144 + O 878 + F 250 + V 229 + A 494.

**FJ3 re-pinned test files** (Build impact (9), (10), (12), (13), (14)): the existing test files the J3 build changes, each for a J3 line its tests now pin: `crates/mr-cli/tests/all.rs`; `crates/mr-cli/tests/fh_items.rs`; `crates/mr-cli/tests/fi10_pointer.rs`; `crates/mr-cli/tests/fj1_guard.rs`; `crates/mr-cli/tests/fj1_proc.rs`; `crates/mr-cli/tests/fj2_guard.rs`; `crates/mr-cli/tests/fj2_pages.rs`; `crates/mr-cli/tests/fj2_t21.rs`; `crates/mr-cli/tests/m11_member.rs`; `crates/mr-cli/tests/m12_fold_e45.rs`; `crates/mr-cli/tests/m13a_create_kits.rs`; `crates/mr-cli/tests/m14_regtest.rs`; `crates/mr-codec/tests/jf2_items.rs`; `crates/mr-codec/tests/jf3_items.rs`; `crates/mr-codec/tests/m10a_kits.rs`.

**FJ1 re-pins** (Build impact (18); `scripts/fold-j1-repin-check.py` and the hand re-pins of inline literals): crates/mr-cli/tests/snapshots/cli_tests__m11_golden__verify_oh_seeds.snap: AT11 +2; crates/mr-cli/tests/snapshots/gs__create_height31_out.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/pe__create_height8_out.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; review (not checked here): crates/mr-cli/tests/b1_items.rs; review (not checked here): crates/mr-cli/tests/fh_items.rs; review (not checked here): crates/mr-cli/tests/fi10_pointer.rs; review (not checked here): crates/mr-cli/tests/fi4_shapes.rs; review (not checked here): crates/mr-cli/tests/m11_verify.rs; review (not checked here): crates/mr-cli/tests/m12_fold_e45.rs; review (not checked here): crates/mr-cli/tests/m13a_create_guard.rs; review (not checked here): crates/mr-codec/tests/jf7_r72.rs; review (not checked here): crates/mr-codec/tests/m9_guard.rs; repin-check: OK; b1_items::b1_address_compromised_* (4 rows via compromised()): AT1 first on stderr, asserted and stripped in the helper; fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged: AT1 line after card digest; fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged: AT11 lines after the per-seat report (step X); m11_verify::m11_verify_vec_swapped_map: negative "letter" assertion skips the AT11 lines ("): sits in ") (step X, STOP 6 Q3).
````

new:

````text

**Fold J, slice J3 build** (spec "Fold J, slice J3"; plan `design/PLAN_build_fold-j3.md`; RED `9f1fdba0`, last GREEN `ca507a41`) adds 188 rows (P +47, W +3, O +125, F +9, V +1, A +3) in a new phase row FJ3: the rows of section "Fold J, slice J3", the plan's among them: the Total 3,329 to **3,517**. It retires no row; it rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: 3,517 = D 123 + P 1,399 + W 144 + O 878 + F 250 + V 229 + A 494.

**Fold J, slice J3 build, whole-diff review r1 fold** (reports `whole-diff-mr-fold-j3-r1-s3.md` I-1 and `whole-diff-mr-fold-j3-r1-s4.md` I-1) adds 1 row (O +1), `fj3_od_at43_older_epoch_above_e_s`, in phase row FJ3 (188 to 189): the Total 3,517 to **3,518**. It retires no row; it rewrites the text of `fj3_proc_page_heir_chain` (s4 I-1's legs). The columns sum to the Total: 3,518 = D 123 + P 1,399 + W 144 + O 879 + F 250 + V 229 + A 494.

**FJ3 re-pinned test files** (Build impact (9), (10), (12), (13), (14)): the existing test files the J3 build changes, each for a J3 line its tests now pin: `crates/mr-cli/tests/all.rs`; `crates/mr-cli/tests/fh_items.rs`; `crates/mr-cli/tests/fi10_pointer.rs`; `crates/mr-cli/tests/fj1_guard.rs`; `crates/mr-cli/tests/fj1_proc.rs`; `crates/mr-cli/tests/fj2_guard.rs`; `crates/mr-cli/tests/fj2_pages.rs`; `crates/mr-cli/tests/fj2_t21.rs`; `crates/mr-cli/tests/m11_member.rs`; `crates/mr-cli/tests/m12_fold_e45.rs`; `crates/mr-cli/tests/m13a_create_kits.rs`; `crates/mr-cli/tests/m14_regtest.rs`; `crates/mr-codec/tests/jf2_items.rs`; `crates/mr-codec/tests/jf3_items.rs`; `crates/mr-codec/tests/m10a_kits.rs`.

**FJ1 re-pins** (Build impact (18); `scripts/fold-j1-repin-check.py` and the hand re-pins of inline literals): crates/mr-cli/tests/snapshots/cli_tests__m11_golden__verify_oh_seeds.snap: AT11 +2; crates/mr-cli/tests/snapshots/gs__create_height31_out.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; crates/mr-cli/tests/snapshots/pe__create_height8_out.txt: AT1/AT2 +1, AT53 +1, AT54 +1, slot +1; review (not checked here): crates/mr-cli/tests/b1_items.rs; review (not checked here): crates/mr-cli/tests/fh_items.rs; review (not checked here): crates/mr-cli/tests/fi10_pointer.rs; review (not checked here): crates/mr-cli/tests/fi4_shapes.rs; review (not checked here): crates/mr-cli/tests/m11_verify.rs; review (not checked here): crates/mr-cli/tests/m12_fold_e45.rs; review (not checked here): crates/mr-cli/tests/m13a_create_guard.rs; review (not checked here): crates/mr-codec/tests/jf7_r72.rs; review (not checked here): crates/mr-codec/tests/m9_guard.rs; repin-check: OK; b1_items::b1_address_compromised_* (4 rows via compromised()): AT1 first on stderr, asserted and stripped in the helper; fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged: AT1 line after card digest; fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged: AT11 lines after the per-seat report (step X); m11_verify::m11_verify_vec_swapped_map: negative "letter" assertion skips the AT11 lines ("): sits in ") (step X, STOP 6 Q3).
````

FOLLOWUPS (`mr-fold-j3-build`, both Importants' lines; the fix commit):

**F-1 `mr-fold-j3-build` lines** — file `design/FOLLOWUPS.md`

old:

````text
  - **J3 plan review r1 M I-1** (plan-owned erratum, Build impact (14)): `create`'s slot table and row echo of an addendum's shape 0 in card seats; row `fj3_create_addendum_shape0_lines` (leg 4): `resolved 7133e5ce` (RED 9f1fdba0).
  - **J3 plan review r1 L I-1** (plan-owned erratum, §5f *Seats and seeds of an ITEM*): an addendum's hot seat and hot entry its own base card's (the base card given whose set id is its `parent_set_id`), else its live base card's (`lost::hot_of`, the verb's `hot_card`); row `fj3_retired_hot_warning` (its AH leg): `resolved b7dcf36d` (RED 9f1fdba0).
  - **J3 plan review r2 HK-tail I-1** (plan decision H-D2): AT48's <path> by step G's `lost::path_key_words`, the walk AT43 uses (a `thresh` with a lock child reads its remaining quorum, "1 of {B, C}"); row `fj3_compute_renumbered_shape` (its thresh leg): `resolved 457a295d` (RED 9f1fdba0).
  - **Freeze (r4):** the J3 spec is frozen after review r4; its three Importants are J3-plan must-decides that bind these items, and item (13) (`member --for-spend` maps a shape's local seats to card seats) is added only if the plan adopts `mr-fold-j3-r4-member-renumbered-paths`: `mr-fold-j3-r4-renumbered-shape-mapping` (items (3), (5)), `mr-fold-j3-r4-member-renumbered-paths` (items (4), (5), (6), (13)), `mr-fold-j3-r4-heir-page-destination` (item (6)); and, by the owner's ruling of 2026-10-16, `mr-fold-j3-cross-verb-local-seat-audit` (the audit of every reader of `member_key_sets` on shapes k >= 1, `export`'s labels first).
  - **Un-ignore (Brian 2026-10-14):** un-ignore `fh_1_help_prints_the_procedure_word_for_word` and `fi_help_prints_the_thirteen_procedures_word_for_word` (ignored in d30c14dc so the J3 spec could merge; §5c names commands this build adds); closed by the GREEN commit that makes `mr --help` match §5c: `resolved ca507a41` (RED 9f1fdba0).
- **Why deferred:** spec first; the J3 plan and build follow once the spec is GREEN.
````

new:

````text
  - **J3 plan review r1 M I-1** (plan-owned erratum, Build impact (14)): `create`'s slot table and row echo of an addendum's shape 0 in card seats; row `fj3_create_addendum_shape0_lines` (leg 4): `resolved 7133e5ce` (RED 9f1fdba0).
  - **J3 plan review r1 L I-1** (plan-owned erratum, §5f *Seats and seeds of an ITEM*): an addendum's hot seat and hot entry its own base card's (the base card given whose set id is its `parent_set_id`), else its live base card's (`lost::hot_of`, the verb's `hot_card`); row `fj3_retired_hot_warning` (its AH leg): `resolved b7dcf36d` (RED 9f1fdba0).
  - **J3 plan review r2 HK-tail I-1** (plan decision H-D2): AT48's <path> by step G's `lost::path_key_words`, the walk AT43 uses (a `thresh` with a lock child reads its remaining quorum, "1 of {B, C}"); row `fj3_compute_renumbered_shape` (its thresh leg): `resolved 457a295d` (RED 9f1fdba0).
  - **J3 build whole-diff r1 s4 I-1** (plan-owned erratum, §5f page "An heir finds a chain in the kit", step 3; Build impact (6)): the page's `mr member` command takes `--card OTHER_CARD`, each other card in the kit with `--card OTHER_CARD` (its strings in one quoted value), and its KIT_PLATES gloss reads "the mk1 plates your kit holds for that card's seats (with the other cards given, `member` takes a base card's plate for an addendum's seat)"; `fold_j_pages.in` regenerated by `scripts/fold-i-clean-procedures.py --fold-j`; the toolkit manual's copy in lockstep (bg002h/mnemonic-toolkit PR 110); row `fj3_proc_page_heir_chain` (its N, A, SA legs): `resolved` (the commit `fix: J3 whole-diff r1 (0 C / 2 I)`).
  - **J3 build whole-diff r1 s3 I-1** (a row gap; the code is correct): the older-epoch line after an AT43 line through `gone::could_change`'s upper range (members above e_s, at a tip below every lock); row `fj3_od_at43_older_epoch_above_e_s`: `resolved` (the commit `fix: J3 whole-diff r1 (0 C / 2 I)`).
  - **Freeze (r4):** the J3 spec is frozen after review r4; its three Importants are J3-plan must-decides that bind these items, and item (13) (`member --for-spend` maps a shape's local seats to card seats) is added only if the plan adopts `mr-fold-j3-r4-member-renumbered-paths`: `mr-fold-j3-r4-renumbered-shape-mapping` (items (3), (5)), `mr-fold-j3-r4-member-renumbered-paths` (items (4), (5), (6), (13)), `mr-fold-j3-r4-heir-page-destination` (item (6)); and, by the owner's ruling of 2026-10-16, `mr-fold-j3-cross-verb-local-seat-audit` (the audit of every reader of `member_key_sets` on shapes k >= 1, `export`'s labels first).
  - **Un-ignore (Brian 2026-10-14):** un-ignore `fh_1_help_prints_the_procedure_word_for_word` and `fi_help_prints_the_thirteen_procedures_word_for_word` (ignored in d30c14dc so the J3 spec could merge; §5c names commands this build adds); closed by the GREEN commit that makes `mr --help` match §5c: `resolved ca507a41` (RED 9f1fdba0).
- **Why deferred:** spec first; the J3 plan and build follow once the spec is GREEN.
````

Toolkit (`/scratch/code/shibboleth/mt-mr-fold-j3-manual`, branch `build/mr-fold-j3-manual`), the manual's copy of the page:

**M-1 manual, `### An heir finds a chain in the kit`** — file `docs/manual/src/40-cli-reference/45-mr.md`

old:

````text
mk1 plates (one quoted value each). 2. Read which card is live, which
are retired, and which shapes were carried: `export` names each. 3.
Run its scans. A late deposit can sit on a retired card: sweep it off
that card: run `mr member CARD --network NET --shape K --epoch E
--slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height
H --time T`, CARD the strings of the card that holds it, E, S and K
the epoch, slot and shape where `export` found it (`--shape K` only on
a card with two or more shapes), KIT_PLATES here the mk1 plates your
kit holds for that card (`member` refuses a plate of another card),
and send it where that run's step (3) says DESTINATION is: when it
names a wallet of your own (you sign by an heir's path, after the
owner), or offers one "if you are an heir spending after the
````

new:

````text
mk1 plates (one quoted value each). 2. Read which card is live, which
are retired, and which shapes were carried: `export` names each. 3.
Run its scans. A late deposit can sit on a retired card: sweep it off
that card: run `mr member CARD --card OTHER_CARD --network NET
--shape K --epoch E --slot S --for-spend --seeds "YOUR_SEED" --keys
KIT_PLATES --height H --time T`, CARD the strings of the card that
holds it, each other card in the kit with `--card OTHER_CARD` (its
strings in one quoted value), E, S and K the epoch, slot and shape
where `export` found it (`--shape K` only on a card with two or more
shapes), KIT_PLATES here the mk1 plates your kit holds for that
card's seats (with the other cards given, `member` takes a base
card's plate for an addendum's seat),
and send it where that run's step (3) says DESTINATION is: when it
names a wallet of your own (you sign by an heir's path, after the
owner), or offers one "if you are an heir spending after the
````

## I-2 (s3): the older-epoch line above e_s

The row (its full source is the `new` text's added lines):

**S3-1 new row `fj3_od_at43_older_epoch_above_e_s` (inserted before `fj3_od_at43_compromised_older_epoch`)** — file `crates/mr-cli/tests/fj3_at47.rs`

old:

````text
    h_has_trimmed_prefix(&m, "migrate on spend");
}

#[test]
fn fj3_od_at43_compromised_older_epoch() {
    let od = od();
````

new:

````text
    h_has_trimmed_prefix(&m, "migrate on spend");
}

#[test]
fn fj3_od_at43_older_epoch_above_e_s() {
    // Whole-diff r1 s3 I-1: at a tip below every lock (990,000 < 999,000)
    // e_s = 0, the lower range of `gone::could_change` is empty, and only
    // its upper range (members above e_s) prints the older-epoch line.
    let od = od();
    let strings = od.strings.join(" ");
    let mut a = los_args(&[&od], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    a.extend(s(&[
        "--network",
        "testnet",
        "--height",
        "990000",
        "--time",
        &T.to_string(),
    ]));
    let o = los_raw(&a);
    exit(&o, 0);
    let frozen = h_at(
        &o,
        "shape 0: frozen until height 999,000, then spendable by C (its C path)",
    );
    let older_line = format!(
        "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
    );
    let older = h_at(&o, &older_line);
    let gloss = h_at_prefix(&o, "E and S: ");
    assert_eq!(older, frozen + 1, "{}", out(&o));
    assert_eq!(gloss, older + 1, "{}", out(&o));
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    // Run what you print: the line's command at the run's tip, E = 0 and 1.
    let plate = [od.plate(0)];
    let m = h_run(&older_line, 0, 0, 990_000, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2030-05-12 (56 days)",
    );
    let m = h_run(&older_line, 1, 0, 990_000, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2031-04-06 (1.1 years)",
    );
}

#[test]
fn fj3_od_at43_compromised_older_epoch() {
    let od = od();
````

Its TRACE row and the count edits are T-1 to T-4 above; its FOLLOWUPS line is in F-1. No new test file, so no `#[path]` line. No quote is stranded (quote check below: 0 new, 0 stale; the new row's quote is spec text).

## Mutations (measured in the scratch worktree, filter `test(/^fj3_/)`)

| Mutation | Result |
|---|---|
| s3: `gone.rs` L373 `if x.e_s < x.last {` to `if false && x.e_s < x.last {` | 1 of 190 fails: `fj3_od_at43_older_epoch_above_e_s` (its older-epoch line, "occurs 0 times") |
| s4: the page reverted (spec and `fold_j_pages.in` at `e4afc680`) | 1 of 189 fails: `fj3_proc_page_heir_chain` (the command's words) |
| s4: `seating.rs` `if card.chain.parent_missing && !failing.is_empty() {` to `if (true \|\| card.chain.parent_missing) && !failing.is_empty() {` (a run with the parent given still refused) | 1 of 189 fails: `fj3_proc_page_heir_chain`, at its A leg (`mr: seat @0's plate carries no stub …`) |

## Commands the implementer runs (build worktree `/scratch/code/shibboleth/mr-fold-j3-build`)

Environment: `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH`, `MR_REQUIRE_TOOLS=1`; never `--release`.

1. Deferral commit: apply D-1 (below) only, then
   `git add design/FOLLOWUPS.md && git commit -F <deferral message>`.
   Expected `git show --stat HEAD`: ` design/FOLLOWUPS.md | 36 ++++` (36 insertions).
2. Apply S4-1 to S4-3, run S4-4, apply S4-5 to S4-9, S3-1, T-1 to T-4, F-1.
   `git diff --stat` expected:
   ```text
    crates/mr-cli/tests/fj3_at47.rs     |  46 ++++++++++++++++
    crates/mr-cli/tests/fj3_pages.rs    | 105 ++++++++++++++++++++++++++++++------
    crates/mr-codec/src/fold_j_pages.in |  15 +++---
    design/FOLLOWUPS.md                 |   2 +
    design/SPEC_refugium_mr1.md         |  23 ++++----
    design/TRACE_mr_v0_1.md             |   9 ++--
    6 files changed, 167 insertions(+), 33 deletions(-)
   ```
3. The two rows by exact name:
   `cargo nextest run --locked -p mr-cli -E 'test(/(^|::)fj3_proc_page_heir_chain$/) | test(/(^|::)fj3_od_at43_older_epoch_above_e_s$/)' > target/gate/r1fix-rows.log 2>&1; grep -E 'Summary' target/gate/r1fix-rows.log`
   Expected: `2 tests run: 2 passed`.
4. Gate, each captured once:
   ```sh
   cargo nextest run --locked > target/gate/r1fix-nextest.log 2>&1; echo "nextest exit $?"; grep -E '^\s+Summary' target/gate/r1fix-nextest.log
   cargo fmt --check; echo "fmt exit $?"
   cargo clippy --locked --all-targets -- -D warnings > target/gate/r1fix-clippy.log 2>&1; echo "clippy exit $?"
   python3 scripts/trace-quote-check.py; echo "quote exit $?"
   ```
   Expected (measured): `nextest exit 0`, `4203 tests run: 4203 passed, 34 skipped`;
   `fmt exit 0`; `clippy exit 0`; `4141 rows with a Quote column: 3520 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`, `quote exit 0`.
   Any other result: stop and ask; commit nothing.
5. Fix commit: `git add -u && git status --short` (the six files of step 2, `M `), `git commit -F <fix message>`.
6. Toolkit: in `/scratch/code/shibboleth/mt-mr-fold-j3-manual` apply M-1, then run plan step 12's check block (`design/PLAN_build_fold-j3.md` "#### The run", from the `for v in …` flag loop through `make -C docs/manual pdf`) with `P=/scratch/code/shibboleth/mr-fold-j3-build` (its `target/debug/mr` rebuilt by step 4) and `M=/scratch/code/shibboleth/mt-mr-fold-j3-manual/target/debug/mnemonic`. Expected (measured): no line beginning `<`, `flags-checked`; `pages: 26 checked, 0 differ`; `guard-test exit 0`; `mnemonic-build exit 0`; `audit exit 0` (tail ends `OK anchor-check: 9 danglers in current run match baseline (no new, no shrunk)`); `flag-lint-test exit 0` (`12 passed, 0 failed`); `pdf exit 0`; `git status --short` lists only ` M docs/manual/src/40-cli-reference/45-mr.md`. Then `git add docs/manual/src/40-cli-reference/45-mr.md && git commit -F <toolkit message> && git push origin build/mr-fold-j3-manual`.
7. `git push origin build/fold-j3`.

## Deferral (its own commit, first)

**D-1 FOLLOWUPS: four `deferred-minor` entries appended at the end of the file** — file `design/FOLLOWUPS.md`

old:

````text
- **Owning phase:** the fold J J3 build plan (it takes the row gaps beside J3's own rows where they touch the same code, and the toolkit items in its manual step, Build impact (11)), else the J2 wording/spec pass.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`
````

new:

````text
- **Owning phase:** the fold J J3 build plan (it takes the row gaps beside J3's own rows where they touch the same code, and the toolkit items in its manual step, Build impact (11)), else the J2 wording/spec pass.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j3-build-r1-s1-deferred-minors` — fold J J3 build whole-diff review r1, slice s1 (card seats and the codec): the Minors and Nit, deferred

- **Surfaced:** 2026-10-18, the J3 build's whole-diff review r1, slice s1 (`design/agent-reports/whole-diff-mr-fold-j3-r1-s1.md`, persisted in `e4afc680`; 0 C / 0 I / 3 M / 1 N).
- **What:** by id (the report holds each fix text): M-1: `lost.rs` `form_of`'s time-lock wait rounding up and relative-time days rounding down are pinned by no row. M-2: the past-`MAX_KEY_SETS` branch (`handout::path_verdict`'s tree arm, `lost::signs_by_tree`) is pinned nowhere. M-3: three mapping sites are unpinned (`member`'s and `address`'s `checks.lines` maps, `create`'s shape-0 `policy::guards` failure-message map). N-1: `analyse`'s `if alone { …retain(new_seats) }` cannot change any output after step 7.
- **Why deferred:** Minors and Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC); each is a missing pin on code the report measured correct, or a dead guard.
- **Owning phase:** the Fable whole-diff review of J1 to J3, or later.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j3-build-r1-s2-deferred-minors` — fold J J3 build whole-diff review r1, slice s2 (the verb and the verdict): the Minor, deferred

- **Surfaced:** 2026-10-18, the J3 build's whole-diff review r1, slice s2 (`design/agent-reports/whole-diff-mr-fold-j3-r1-s2.md`, persisted in `5698dc26`; 0 C / 0 I / 1 M / 0 N).
- **What:** M1: the retired-hot warning's parent and length legs (`lost_or_stolen.rs` `retired_warnings`, the `Item::Hot` arm) are pinned by no row; the report's fix adds an H-S successor leg to `fj3_retired_hot_warning`. Also its ungraded design line (HS with `--destroyed signer@E --destroyed ms1@E`: AT43's "no seat is left …" beside AT47's "its parent E … is replaced").
- **Why deferred:** Minors are not fixed in the same PR (owner 2026-10-06 21:25 UTC); the code is correct and no printed command fails.
- **Owning phase:** the Fable whole-diff review of J1 to J3, or later.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j3-build-r1-s3-deferred-minors` — fold J J3 build whole-diff review r1, slice s3 (destroyed items and the successor): the Nit, deferred

- **Surfaced:** 2026-10-18, the J3 build's whole-diff review r1, slice s3 (`design/agent-reports/whole-diff-mr-fold-j3-r1-s3.md`, persisted in `9d93731b`; 0 C / 1 I / 0 M / 1 N). Its Important (I-1) is folded by the commit `fix: J3 whole-diff r1 (0 C / 2 I)`; this is not.
- **What:** N-1: `succ.rs` `letters_named` without `out.insert(c.child_letter)` fails no row (probably an equivalent mutation on every fixture). Also its ungraded spec-level design concern (AT43's "surviving seats" include compromised seats, so with `hot` plain on HN it names the stolen hot child's J path; a spec fold could leave `T_c` out of AT43's sweep line).
- **Why deferred:** Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC).
- **Owning phase:** the Fable whole-diff review of J1 to J3, or later.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-fold-j3-build-r1-s4-deferred-minors` — fold J J3 build whole-diff review r1, slice s4 (AT48, kits, pages, manual): the Nit, deferred

- **Surfaced:** 2026-10-18, the J3 build's whole-diff review r1, slice s4 (`design/agent-reports/whole-diff-mr-fold-j3-r1-s4.md`, persisted in `6f918510`; 0 C / 1 I / 0 M / 1 N). Its Important (I-1) is folded by the commit `fix: J3 whole-diff r1 (0 C / 2 I)`; this is not.
- **What:** N-1 (toolkit): the manual's `### The hot device, per shape` says "`member --compromised --for-spend` prints the destination rule's (b) and (c) lines"; since J3-PLAN-OPEN Q9 B+ the header and (a) are reworded too, as the chapter's own `mr member` section says ("header, (a), (b) and (c)").
- **Why deferred:** Nits are not fixed in the same PR (owner 2026-10-06 21:25 UTC); the sentence is incomplete, not wrong.
- **Owning phase:** the Fable whole-diff review of J1 to J3, or later.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`
````

## Commit messages

Deferral (first), build repo:

```text
FOLLOWUPS: defer J3 whole-diff r1's Minors and Nits

Four deferred-minor entries, one per slice report: s1 (3 M / 1 N),
s2 (1 M), s3 (1 N), s4 (1 N), owner the Fable whole-diff review of J1
to J3, or later. Text from design/agent-reports/whole-diff-mr-fold-j3-r1-fixtext.md.
Nothing folded here.
```

Fix (second), build repo:

```text
fix: J3 whole-diff r1 (0 C / 2 I)

s4 I-1 (plan-owned erratum, spec §5f "An heir finds a chain in the
kit", step 3; Build impact (6)): the page's mr member command takes
--card OTHER_CARD for every other card in the kit, and its KIT_PLATES
gloss says a base card's plate fills an addendum's seat once the other
cards are given; fold_j_pages.in regenerated by
scripts/fold-i-clean-procedures.py --fold-j; row
fj3_proc_page_heir_chain gains the N, A, SA legs (A, a retired
addendum: exit 0 with --card, exit 1 without).
s3 I-1: new row fj3_od_at43_older_epoch_above_e_s (OD at --height
990000: the older-epoch line after AT43 through could_change's upper
range). TRACE FJ3 188 to 189 rows, Total 3,518. FOLLOWUPS
mr-fold-j3-build: both lines resolved here. Toolkit manual in lockstep
(bg002h/mnemonic-toolkit PR 110).

Mutations: gone.rs upper range off kills only the new row (1/190);
the page reverted, or AT10 ignoring a given parent, kills only
fj3_proc_page_heir_chain (1/189).
Gate: nextest 4203 passed, 34 skipped; fmt, clippy -D warnings clean;
trace-quote-check 0 new, 189 allowlisted, 0 stale.
Fix text: design/agent-reports/whole-diff-mr-fold-j3-r1-fixtext.md.
```

Toolkit, `build/mr-fold-j3-manual`:

```text
manual: mr heir page, step 3 takes --card (refugium J3 whole-diff r1)

In lockstep with bg002h/mnemonic-refugium's J3 whole-diff r1 fold (s4
I-1, a plan-owned erratum to spec §5f "An heir finds a chain in the
kit"): step 3's mr member command gains --card OTHER_CARD for every
other card in the kit, and its KIT_PLATES gloss is reworded, as mr
procedure an-heir-finds-a-chain-in-the-kit now prints.
Page replay against the build's mr procedure: 26 checked, 0 differ;
make audit OK; ci/doc-flag-lint.test.sh 12 passed; doc-gate guard OK;
make pdf OK.
```

Each message ends with the implementing session's attribution lines.
