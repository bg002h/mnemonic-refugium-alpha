# Fold J, O29: does an mr1 card carry anything that says which seats a root made?

Branch `spec/fold-j`, HEAD 4d04c5e2, `mr 0.1.0-dev (4d04c5e2)` built with `cargo build --locked -p mr-cli` into the worktree's `target/`. Read-only on tracked files; scratch files in the session scratchpad only.

## Verdict: NO

No field, flag, fingerprint or marker on an mr1 card says which seats a root made, on a first card (`create --root -`) or on any later card. A root-run card and an ordinary-key card of the same seats are byte-identical. The owner's premise (no card records the root's letters) holds, so a required `--root-letters` is correct for a verb that is not given the root's words.

One caveat for the design: the root's letter mask is carried by the root's own 24 words (SPEC:13730-13759), not by the card. A verb that is handed the root can read the mask itself. `--root-letters` is needed only when the root's words are unavailable, as with a lost or stolen root.

## 1. Spec

The normative layout is SPEC §3 "The card" (SPEC:10199). Every field, and whether it can encode root membership:

| Field | SPEC | Can encode root membership? |
| --- | --- | --- |
| version, 3 bits, written 0 | 10264, 10378-10382 | No |
| card flags, 8 bits: horizon, successor(0), addendum(0), shape-table, bundle, path-convention, rounds, seat=letter | 10265-10266 | No. Successor and addendum are reserved, 0, and decode refuses them. |
| horizon 5 bits + floor flag | 10267 | No |
| K-1, S_total-1 | 10268 | No |
| shape block fields (a)-(l): shape flags, deltas, anchors, U, S, preset or rows, own-wallet marks, n_k, seat mapping, total_bits_k | 10285-10300 | No. None is keyed by a seed's origin. |
| seat map, 4 bits per seat (or implied under seat=letter) | 10269 | No. It holds letters, not their source. A BIP-85 child's letter is `hmac[0]>>4` (13682), the same kind of 4-bit value an ordinary seed's word 1 gives. |
| bundle list, purpose number, rounds field | 10270, 10378-10425 (bundle list 10419) | No. The bundle list names a hot parent seed's letter (17650 as cited by DESIGN_fold_J.md:1003), not whether a root made it. |
| payload P: md1 template, path declarations, TLVs (Fingerprints, Pubkeys) | 10199-10206 | The Fingerprints TLV holds each seat's master fingerprint (the child's), which carries no root link. |
| set id, digest | 10331-10340 (Identity) | Derived hashes of the above. |

What the spec says about root mode and the card:
- SPEC:10359 "**Root mode writes no field** (*default*; §5c *Root mode*): the letters and fingerprints the card already carries are what `mr child` checks against." Restated at SPEC:9272 ("the version stays 0 and root mode writes no field").
- SPEC:10315-10316, canonical-form rule 7: "(none: the card carries no root data)".
- SPEC:23320: "the card carries no root field and `member` cannot tell a root card".
- SPEC:13663-13666: later cards "follow today's rules; root-made seeds are ordinary seeds given by their words or keys".
- SPEC:14265-14266: neither the root's words nor the card carry a bit saying a passphrase exists.
- SPEC:13756-13758: "the root plate alone tells `mr child` which children to re-derive, without the card or the kit notes". The mask lives in the root's entropy (SPEC:13730-13754), and "nothing is written anywhere but the root's own words" (SPEC:13709-13711).
- Root mode's only effect on card content is that it forces the Fingerprints TLV on (T2, SPEC:10361-10365), and the seat map is usually written because `@0` is usually B. Both are ordinary fields.

Later cards: the successor and addendum flags are reserved 0 and refused at decode (SPEC:10307, SPEC:19433-19442 "5d ... deferred"; code in section 2). No later-card field exists that could carry root data. Anything added by fold J would be new wire.

## 2. Code

- `crates/mr-codec/src/header.rs:409-439`, `struct Header`: the fields are axis, horizon, units, slots, table, own_wallet, seat_map, bundle, path_convention, rounds, more_shapes and room. There is no root field. `ShapeHeader` (header.rs:443-459) has none either.
- `header.rs:557-566`, `card_flags()`: the only flags written are horizon, shape_table, bundle, path_convention, rounds and seat_letter. Successor and addendum are never written.
- `header.rs:594-700`, `encode_form`: writes version, flags, horizon, K and S_total, shape blocks, the seat map and the bundle list. Nothing is conditional on root mode.
- `header.rs:1097-1102`: decode returns `ReservedFlag("successor")` or `ReservedFlag("addendum")` if those bits are set.
- `crates/mr-codec/src/card.rs:955-974`, `struct Card`: the decoded card holds header, payload, seat_letters, warnings, evaluator, set_id, digest, card_seats, display_id and shapes. There is no root data. `encode_card` (card.rs:2030-2037) takes only `(&Header, &Descriptor, Network)`.
- `crates/mr-cli/src/create.rs:2927-2960`: the `Header` literal that `create` builds does not read `root_mode`, `roots` or `seat_child`. The only places `root_mode` touches card content are:
  - create.rs:3192: `None => !a.no_fingerprints && !root_mode`, a capacity lever that only drops the `--no-fingerprints` suggestion from a refusal.
  - The Fingerprints TLV is written from `letters.fingerprints` (create.rs:2896-2907) in both modes.
- All other `root_mode` uses (create.rs:1778, 2147-2197, 2793, 3315-3330, 3891-4165) feed the kit notes, report lines, plates and checks, which are stderr and stdout text and not the `mr1` string.

So `create --root` writes nothing to the card that an ordinary `create` with the same keys would not.

## 3. Empirical

Method: a throwaway signet root (237 random coin flips from python `secrets`, mask B,D) was made with `mr root`. `mr child --network signet` gave its children B and D. Each child's signet record `[fp/270028'/1'/<seat>']tpub…` was computed with an independent python BIP-32 script (scratchpad `rec.py`). Both runs got the same template, tip, keys, roles and seat map. Only the root differs.

```
T='wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))'
K0=@0=[8f62742d/270028'/1'/0']tpubDC4sh59L7dm...   (child B)
K1=@1=[0ed521c8/270028'/1'/1']tpubDDah4xyd6xB6...   (child D)

# ordinary: the children's words as plain --seeds
mr create "$T" --network signet --height 1000000 --time 1900000000 --accept-tip \
   --keys "$K0" "$K1" --seeds "<B words>,<D words>" \
   --role alice=creator:B,D --role bob=heir:D --seat-map B,D --preset none \
   --no-other-cards-on-these-paths                          -> rc=0

# root: same, with --root - (root words on stdin) instead of --seeds
printf '%s\n\n\n\n' "<root words>" | mr create "$T" ... --root - \
   --keys "$K0" "$K1" --role alice=creator:B,D --role bob=heir:D --seat-map B,D ... -> rc=0
```

The mr1 string from each run (`grep -oE 'mr1[a-z0-9]{20,}'` on stdout):

```
ordinary: mr1q2qyqggqpz06hkvsyppqqxpxpgnxjacqqqe4gqhsj8kyapdsa4fpeq59jacxc5z5hlt
root    : mr1q2qyqggqpz06hkvsyppqqxpxpgnxjacqqqe4gqhsj8kyapdsa4fpeq59jacxc5z5hlt
sha256 of each: 0ebb3a7bc4651496 / 0ebb3a7bc4651496
```

The strings are **byte-identical** (70 characters). So are the set id (`ceda09572ff822b0`), the card digest (`82911bcf48a93233`), the (0, 0) md1 card and the stub.

`mr decode --network signet <card>` on each: `diff` of the two outputs is empty (DECODE-IDENTICAL). The output has seat map `@0` = B, `@1` = D, fingerprints `8f62742d` and `0ed521c8`, and no root line.

Everything else that differs between the two runs is kit and report text, not the card (stdout `diff` excerpt):

```
> root mode: run this only on the offline computer, in a shell with history off, and end with the wipe line
> root 1 makes seats @0 and @1
<   ms1 plates: seed B, seed D
>   ms1 plates: none
>   root plates: root 1 (kept apart from the card and from these notes)
> seat @0 (letter B): child of root 1: words from `mr child ...
> root 1 made letters B (BIP-85 ... index 274126 ...)      <- the kit-notes line, the design's evidence
```

Not built: a pair differing in a non-root-made seat. The code reading above shows the header and payload do not depend on root mode, so such a pair would differ only in its ordinary keys.

## What a finder could infer from the card

- Fingerprints are the children's master fingerprints (`8f62742d`, `0ed521c8`), which are the same values an ordinary seed of those words would carry. A child fingerprint cannot be linked to a root without the root's words.
- A holder of the root's plate plus the card can test passphrase guesses offline (SPEC:14274-14277, "root-mode cards keep their seat fingerprints"; ruled "Keep fingerprints"). That is a root-given test, not something the card alone shows.
- Nothing on the card equals a BIP-85 index, a root fingerprint, a mask bit or a "root-made" marker. The BIP-85 indexes appear only in the kit-notes line "root <n> made letters …" (error.rs:604-616), "written in no kit" beyond those notes.
- The seat letters match the mask letters, but a letter-B ordinary seed gives the same bits, so letters do not show provenance.

## Commands run (outputs summarised above)

`cargo build --locked -p mr-cli`; `mr root --letters B,D --network signet --from coins`; `mr child --network signet`; python BIP-32 record script; the two `mr create` runs; `mr decode` on both strings; `diff` of decode, stdout and stderr; `grep -n` and `sed -n` for every SPEC line citation.
