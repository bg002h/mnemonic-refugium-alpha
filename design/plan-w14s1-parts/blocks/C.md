#### Edit C1: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
        out.push(mr_codec::error::t8_line(r.n, &net));
````

````
        out.push(mr_codec::error::t8_line(
            r.n,
            &net,
            &mr_codec::chain_text::letters_csv(&r.letters()),
        ));
````

#### Edit C2: `crates/mr-codec/src/error.rs` (replace)

````
/// `path`.
pub fn has_no_key_root_tail(network: &str, root: usize, letter: char, path: &str) -> String {
    format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network {network}`, root {root} typed at its prompt, prints root {root}'s child {letter}'s words; load them on this seat's signer with no passphrase and export the key at {path}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
````

````
/// `path`: its `mr child` names `--letters <L>` (W-14 stage 1).
pub fn has_no_key_root_tail(network: &str, root: usize, letter: char, path: &str) -> String {
    format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network {network} --letters {letter}`, root {root} typed at its prompt, prints root {root}'s child {letter}'s words; load them on this seat's signer with no passphrase and export the key at {path}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
````

#### Edit C3: `crates/mr-codec/src/error.rs` (replace)

````
/// ended by <the procedure pointer "When a day-0 check fails">; also the
/// kit notes' T8 line.
pub fn t8_line(n: usize, net: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

````
/// `letters` root `n`'s mask letters as `mr child --letters` takes them
/// ("B,D": `chain_text::letters_csv`; W-14 stage 1), ended by <the procedure
/// pointer "When a day-0 check fails">; also the kit notes' T8 line.
pub fn t8_line(n: usize, net: &str, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

#### Edit C4: `crates/mr-codec/src/error.rs` (replace)

````
/// The root rehearsal line of root `n` (spec §7 `create` *Root mode: kits*).
pub fn root_rehearsal_line(n: usize, net: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

````
/// The root rehearsal line of root `n` (spec §7 `create` *Root mode: kits*),
/// `letters` as [`t8_line`]'s (W-14 stage 1).
pub fn root_rehearsal_line(n: usize, net: &str, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

#### Edit C5: `crates/mr-codec/src/kits.rs` (replace)

````
    for x in &card.roots {
        out.push(error::t8_line(x.n, &net));
    }
    for x in &card.roots {
        out.push(error::root_rehearsal_line(x.n, &net));
````

````
    // Each root's T8 line and rehearsal line name its mask letters (spec §7
    // `create` *Root mode: day-0 checks*, *Root mode: kits*; W-14 stage 1).
    let letters = |x: &KitRoot| {
        crate::chain_text::letters_csv(&x.letters.iter().map(|(l, _)| *l).collect::<Vec<u8>>())
    };
    for x in &card.roots {
        out.push(error::t8_line(x.n, &net, &letters(x)));
    }
    for x in &card.roots {
        out.push(error::root_rehearsal_line(x.n, &net, &letters(x)));
````

#### Edit C6: `crates/mr-codec/src/root_procedures.in` (replace)

````
// forgotten passphrase"; plan design/PLAN_build_fold-j3.md step P): do not edit.
````

````
// forgotten passphrase"; plan design/PLAN_build_fold-j3.md step P), then W-14 stage
// 1's four sections copied whole from spec §5c (spec §11.1 Build impact (5)): do not edit.
````

#### Edit C7: `crates/mr-codec/src/root_procedures.in` (replace)

````
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
````

````
3. **Print the children's words.** `mr child --network NET --letters
   LETTERS`, LETTERS as at step 2, the root's words typed at its prompt,
   then the same passphrase. Check that the
````

#### Edit C8: `crates/mr-codec/src/root_procedures.in` (replace)

````
7. **Check the plate.** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
````

````
7. **Check the plate.** `mr child --check --network NET --letters LETTERS
   MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS
   the `--letters` of the root's T8 line there, the plate's ms1 string
````

#### Edit C9: `crates/mr-codec/src/root_procedures.in` (replace)

````
   and run the root check (`mr child --check`) on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
````

````
   and run the root check (`mr child --check`) on each just after engraving it, with that root's LETTERS (its own T8 line); it
   must exit 0, and it prints "this root makes letters …", which must be the letters the
````

#### Edit C10: `crates/mr-codec/src/root_procedures.in` (replace)

````
      `mr child --network NET`, load its words, export again, and run
      `create` again.
````

````
      `mr child --network NET --letters LETTERS` (LETTERS as in "The first
      sitting" step 3), load its words, export again, and run `create`
      again.
````

#### Edit C11: `crates/mr-codec/src/root_procedures.in` (replace)

````
   no heir's words are printed (the chain still walks the whole mask). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
````

````
   no heir's words are printed (`mr child` prints the words of `--letters` alone). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To tell the plates apart, run `mr child --check
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
   `--letters` your notes' rehearsal line gives for the root you want:
   that root's plate exits 0 and prints "this root makes letters …" and
   no words; another root's plate exits 2. A plate whose letters are not the ones your
````

#### Edit C12: `crates/mr-codec/src/root_procedures.in` (replace)

````
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used."####),
````

````
give `create` on each the flags of the line "later cards …" in the kit
notes of this set's newest card, as printed (`--root-letters …` and
`--grown none`). Root-made seeds are then ordinary seeds, given by their
words (steps 1 to 2) or by their keys; wipe as step 5 once the words are
used."####),
````

#### Edit C13: `crates/mr-codec/src/root_procedures.in` (replace)

````
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
````

````
   --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your
   kit notes' rehearsal line gives for root N, typing root N's plate (its
   ms1 string) at its prompt and its passphrase from memory (none if it
   has none).
````

