# W-14 stage 3 survivor hardening (base 0e7cc089)

Survivors from /scratch/cache/mutation-gate/build-w14s3-0e7cc089/mutants.out/missed.txt.
Scratch-mutant runs: /scratch/cache/w14s3-harden-logs/{g,m553,m1079,m1107}.txt (each run is the 3 new tests).

1. rootrun.rs:514:32 `||`->`&&` in assign_seats: EQUIVALENT. The `hot_seat` operand is dead: the hot seat's
   `keys` entry is None (create.rs `seat_keys`: `if Some(i) == hot { out.push(None) ...}`), except a kept hot seat
   of a carry-over, whose letter is HOT_LETTER or the hot child's, and whose key (the hot child's) is never a root
   child's xpub, so `child_key_is` is false. The `*l == 0` operand is dead: root children are letters 1..=15
   (`RootRun::child`, `grown`), so letter 0 (A) matches nothing and `child_key_is(0, ..)` is false.
2. rootrun.rs:553:42 `&&`->`||` in expected_seats: KILLED by unit test
   `app::create::rootrun::tests::expected_seats_are_keyed_non_hot_seats` (private-field RootRun; the CLI route needs a
   chain successor with an unkeyed unused seat). Pins spec section 2 "Expected seat of root n ... a non-hot keyed
   seat whose letter root n's plate names". Passes on 0e7cc089; FAILS with the mutant (m553.txt).
3. rootrun.rs:1067:38 guard `kit.role != Role::Creator`->true in plate_lines: EQUIVALENT. kits.rs (the kit builder,
   `Listed::Seed(s) if r.role == Role::Creator && card.root_made.contains(&s.letter) => {}`) never puts a root-made
   Seed plate into a creator's kit, and `card.root_made` is `rootrun::root_made` = the union of every `made_letters`
   (create.rs:2240, rootrun.rs:786), so for a creator-kit Seed plate the `find_map` over `made_letters` is None and
   the arm `continue`s either way.
4. rootrun.rs:1079:24 guard `...made_letters.contains(parent)`->true in plate_lines: KILLED by CLI test
   `w14s3_create_hot_child_of_own_seed_has_no_root_plate_line` (RHK's root first card, hot parent the ordinary seed C,
   plus `bob=heir:hot --heir-holds-hot-path`). Pins spec 4.3 item 9: "the hot child's plate only when the hot parent's
   letter is root-made". Passes on 0e7cc089; FAILS with the mutant (m1079.txt).
5. rootrun.rs:1107:5 prints_words -> true: KILLED by CLI test `w14s3_create_heir_own_seed_gets_no_day0_plate_check`
   (root 1 made B and D; bob=heir:D gets the day-0 heir plate check, gina=heir:C, C an ordinary seed, gets none).
   Pins spec 4.3 item 9 (`prints_words`) and section 7 `create` Root mode day-0 checks ("every heir seat whose words
   this run printed"). Passes on 0e7cc089; FAILS with the mutant (m1107.txt).

Notes: new test names are mine (the brief names none). The brief's `--missed-from` argument is a missed.txt path, but
mutation-gate.sh's usage takes the prior out dir; the re-run uses /scratch/cache/mutation-gate/build-w14s3-0e7cc089.

Re-run (head 66cc5c6b, pushed to origin/build/w14s3): "mutation-gate 66cc5c6b vs origin/master: caught 4, MISSED 2, timeout 0, unviable 0 (pass 1 exit 2)"
(6 tested: the 5 plus one ambiguous twin; 553 and 1079 and 1107 caught; the 2 still missed are exactly the two equivalents above, 514 and 1067).
Out: /scratch/cache/mutation-gate/w14s3-harden. Full nextest 4547/4547 pass, plan-w14s3-gate green G8 PASS (logs /scratch/cache/w14s3-harden-logs).

STOP count 0, killed 3, equivalent 2
